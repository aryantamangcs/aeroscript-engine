use core::time::Duration;
use pyo3::ffi::c_str;
use pyo3::prelude::*;
use pyo3::types::PyModule;
use socket2::{Domain, Protocol, Socket, Type};
use std::env::args;
use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::{ffi, fs, thread};

/// Read an env var with a fallback default.
fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

/// Build the multicast socket every drone uses to gossip with its peers.
fn gossip_socket(group: Ipv4Addr, port: u16) -> std::io::Result<UdpSocket> {
    let sock = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
    sock.set_reuse_address(true)?;
    let bind_addr: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), port);
    sock.bind(&bind_addr.into())?;
    // Join the group on loopback so co-located drone processes hear each other.
    sock.join_multicast_v4(&group, &Ipv4Addr::LOCALHOST)?;
    sock.set_multicast_if_v4(&Ipv4Addr::LOCALHOST)?;
    sock.set_multicast_loop_v4(true)?;
    sock.set_multicast_ttl_v4(1)?;
    sock.set_nonblocking(true)?;
    Ok(sock.into())
}

fn parse_ipv4(s: &str) -> Ipv4Addr {
    s.parse::<Ipv4Addr>().unwrap_or_else(|_| {
        eprintln!("Warning: invalid IPv4 '{}', falling back to 0.0.0.0", s);
        Ipv4Addr::UNSPECIFIED
    })
}

fn main() -> PyResult<()> {
    let args: Vec<String> = args().collect();

    let drone_id: String = args
        .get(1)
        .expect("Error: Please provide a unique drone id")
        .clone();

    // ── Configurable via environment variables ──
    let gcs_addr = env_or("DRONE_GCS_ADDR", "127.0.0.1:4000");
    let gossip_ip = parse_ipv4(&env_or("DRONE_GOSSIP_IP", "239.255.42.99"));
    let gossip_port: u16 = env_or("DRONE_GOSSIP_PORT", "5007")
        .parse()
        .unwrap_or(5007);

    eprintln!(
        "[{}] config: gcs={}, gossip={}:{}",
        drone_id, gcs_addr, gossip_ip, gossip_port
    );

    // Telemetry / command link to the GCS.
    let socket = UdpSocket::bind("0.0.0.0:0").expect("Failed to bind the port");
    socket
        .set_nonblocking(true)
        .expect("Error: Error while setting socket non blocking");

    // Peer-to-peer gossip link shared with the other drones.
    let gossip = gossip_socket(gossip_ip, gossip_port)
        .expect("Error: failed to set up gossip multicast socket");
    let gossip_target: SocketAddr = SocketAddr::new(IpAddr::V4(gossip_ip), gossip_port);

    let script = fs::read_to_string("mission.py").expect("Error: mission.py not found in CWD");

    Python::attach(|py| {
        let code = ffi::CString::new(script).unwrap();

        let app = PyModule::from_code(py, code.as_c_str(), c_str!("mission"), c_str!("mission.py"));
        let drone_agent_class = app?.getattr("DroneAgent")?;
        let drone_agent_instance: Py<PyAny> = drone_agent_class.call1((drone_id.clone(),))?.into();

        println!(
            "Drone Node {} online. Gossiping with peers, awaiting mission from GCS...",
            drone_id
        );



        let mut buffer = [0u8; 1024];
        let mut gossip_buf = [0u8; 1024];
        let mut tick: u32 = 0;

        // One process == one drone. Runs until the operator stops it (Ctrl-C).
        loop {
            tick += 1;

            // 1) Learn about peers from the gossip bus.
            loop {
                match gossip.recv_from(&mut gossip_buf) {
                    Ok((n, _)) => {
                        if let Ok(text) = std::str::from_utf8(&gossip_buf[..n]) {
                            drone_agent_instance
                                .call_method1(py, "observe_peer", (text,))?;
                        }
                    }
                    Err(ref e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(e) => {
                        eprintln!("Gossip read error: {}", e);
                        break;
                    }
                }
            }

            // 2) Apply any ground-control commands.
            loop {
                match socket.recv_from(&mut buffer) {
                    Ok((bytes_read, _)) => {
                        let cmd_string = std::str::from_utf8(&buffer[..bytes_read]).unwrap();
                        let py_response: String = drone_agent_instance
                            .call_method1(py, "process_gcs_command", (cmd_string,))?
                            .extract(py)?;
                        println!("[Command] {} -> {}", cmd_string, py_response);
                    }
                    Err(ref e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(e) => {
                        eprintln!("Network read error: {}", e);
                        break;
                    }
                }
            }

            // 3) Advance the mission one tick and emit telemetry to the GCS.
            let json_packet: String = drone_agent_instance
                .call_method1(py, "step", (tick,))?
                .extract(py)?;
            let _ = socket.send_to(json_packet.as_bytes(), &gcs_addr);

            // 4) Broadcast our own state to peers.
            let gossip_packet: String = drone_agent_instance
                .call_method0(py, "gossip_packet")?
                .extract(py)?;
            let _ = gossip.send_to(gossip_packet.as_bytes(), gossip_target);

            thread::sleep(Duration::from_millis(200));
        }
    })
}
