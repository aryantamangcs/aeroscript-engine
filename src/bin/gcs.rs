// src/bin/gcs.rs
use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseButton, MouseEventKind,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    symbols::Marker,
    text::{Line, Span},
    widgets::{
        canvas::{Canvas, Circle, Line as CanvasLine},
        Block, BorderType, Borders, Cell, Padding, Paragraph, Row, Table,
    },
    Terminal,
};
use serde::{Deserialize, Serialize};
use socket2::{Domain, Protocol, Socket, Type};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const AREA_MOVE_STEP: f64 = 0.5;
const AREA_SIZE_STEP: f64 = 0.5;
const MIN_AREA_SIZE: f64 = 2.0;
const MAX_TRAIL_POINTS: usize = 250;
const DEFAULT_X_BOUNDS: [f64; 2] = [-10.0, 10.0];
const DEFAULT_Y_BOUNDS: [f64; 2] = [-6.0, 6.0];
// A drone is considered live if telemetry has arrived within this window.
const DRONE_TIMEOUT: Duration = Duration::from_secs(3);

const GOSSIP_GROUP: Ipv4Addr = Ipv4Addr::new(239, 255, 42, 99);
const GOSSIP_PORT: u16 = 5007;

// ── Modern UI theme ────────────────────────────────────────────────
// A cohesive dark "command deck" palette so every panel feels like one app.
const ACCENT: Color = Color::Rgb(94, 234, 212); // teal — primary accent
const BORDER: Color = Color::Rgb(54, 60, 78); // calm slate panel borders
const TITLE_FG: Color = Color::Rgb(226, 232, 240); // near-white headings
const TEXT: Color = Color::Rgb(203, 213, 225); // body text
const TEXT_DIM: Color = Color::Rgb(120, 130, 152); // captions / separators
const SUCCESS: Color = Color::Rgb(74, 222, 128); // green
const WARNING: Color = Color::Rgb(250, 204, 21); // amber
const DANGER: Color = Color::Rgb(248, 113, 113); // red
const INFO: Color = Color::Rgb(125, 211, 252); // light blue
const GRID_MINOR: Color = Color::Rgb(38, 42, 56); // faint reference grid
const GRID_AXIS: Color = Color::Rgb(72, 80, 102); // axis centre-lines
// A finished tile drops its per-drone color and turns calm green to signal
// "this patch is fully searched".
const COVERED_FILL: Color = Color::Rgb(190, 240, 205); // soft mint fill
const COVERED_BORDER: Color = Color::Rgb(34, 160, 80); // saturated green edge

/// A rounded, softly-bordered panel with an icon + bold title — the shared
/// chrome every section uses so the whole dashboard reads as one surface.
fn panel(icon: &str, title: &str) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(BORDER))
        .padding(Padding::horizontal(1))
        .title(Line::from(vec![
            Span::styled(format!(" {icon} "), Style::default().fg(ACCENT)),
            Span::styled(
                title.to_string(),
                Style::default().fg(TITLE_FG).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
        ]))
}

/// Status -> accent color, used to tint telemetry rows and badges.
fn status_color(status: &str) -> Color {
    match status {
        "SEARCHING" => ACCENT,
        "COVERED" => SUCCESS,
        "HOVER" => WARNING,
        "RTL" => INFO,
        "LANDED" => TEXT_DIM,
        _ => TEXT_DIM,
    }
}

// Deep (saturated) + light (pastel) per-drone colors.
// Tile fill uses the light version; border/marker use deep.
#[derive(Debug, Clone, Copy)]
struct DronePalette {
    deep: Color,
    light: Color,
}

const DRONE_PALETTES: [DronePalette; 8] = [
    DronePalette { deep: Color::Rgb(200, 140, 0),   light: Color::Rgb(255, 245, 210) },
    DronePalette { deep: Color::Rgb(0, 130, 200),    light: Color::Rgb(210, 240, 255) },
    DronePalette { deep: Color::Rgb(190, 30, 30),    light: Color::Rgb(255, 215, 215) },
    DronePalette { deep: Color::Rgb(30, 170, 60),    light: Color::Rgb(215, 255, 225) },
    DronePalette { deep: Color::Rgb(150, 50, 210),   light: Color::Rgb(240, 215, 255) },
    DronePalette { deep: Color::Rgb(200, 110, 0),    light: Color::Rgb(255, 235, 205) },
    DronePalette { deep: Color::Rgb(0, 160, 160),    light: Color::Rgb(205, 248, 248) },
    DronePalette { deep: Color::Rgb(190, 70, 130),   light: Color::Rgb(255, 220, 240) },
];

fn palette_name(p: DronePalette) -> &'static str {
    match p {
        DronePalette { deep: Color::Rgb(200, 140, 0), .. } => "gold",
        DronePalette { deep: Color::Rgb(0, 130, 200), .. } => "sky",
        DronePalette { deep: Color::Rgb(190, 30, 30), .. } => "coral",
        DronePalette { deep: Color::Rgb(30, 170, 60), .. } => "emerald",
        DronePalette { deep: Color::Rgb(150, 50, 210), .. } => "lavender",
        DronePalette { deep: Color::Rgb(200, 110, 0), .. } => "orange",
        DronePalette { deep: Color::Rgb(0, 160, 160), .. } => "teal",
        DronePalette { deep: Color::Rgb(190, 70, 130), .. } => "pink",
        _ => "color",
    }
}

/// Scale an RGB color toward black by `f` (0.0 = black, 1.0 = unchanged) so
/// drone markers read as small, deep dots rather than bright blobs.
fn darken(c: Color, f: f32) -> Color {
    if let Color::Rgb(r, g, b) = c {
        Color::Rgb(
            (r as f32 * f) as u8,
            (g as f32 * f) as u8,
            (b as f32 * f) as u8,
        )
    } else {
        c
    }
}

/// True if a point lies inside a tile (with a tiny tolerance on the edges).
fn point_in_tile(px: f64, py: f64, tile: &TileBounds) -> bool {
    let eps = 1e-6;
    px >= tile.min_x - eps
        && px <= tile.max_x + eps
        && py >= tile.min_y - eps
        && py <= tile.max_y + eps
}

/// Palette per drone, keyed by position in the sorted live-id list.
fn palettes_for(ids: &[String]) -> HashMap<String, DronePalette> {
    ids.iter()
        .enumerate()
        .map(|(i, id)| (id.clone(), DRONE_PALETTES[i % DRONE_PALETTES.len()]))
        .collect()
}

/// A gossip heartbeat broadcast by a drone.
#[derive(Debug, Deserialize)]
struct GossipPacket {
    drone_id: String,
    x: f64,
    y: f64,
    status: String,
}

fn gossip_socket() -> std::io::Result<UdpSocket> {
    let sock = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
    sock.set_reuse_address(true)?;
    let bind_addr: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), GOSSIP_PORT);
    sock.bind(&bind_addr.into())?;
    sock.join_multicast_v4(&GOSSIP_GROUP, &Ipv4Addr::LOCALHOST)?;
    sock.set_multicast_if_v4(&Ipv4Addr::LOCALHOST)?;
    sock.set_multicast_loop_v4(true)?;
    sock.set_multicast_ttl_v4(1)?;
    sock.set_nonblocking(true)?;
    Ok(sock.into())
}

fn timestamp() -> String {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let s = d.as_secs();
    format!("{:02}:{:02}:{:02}", (s / 3600) % 24, (s / 60) % 60, s % 60)
}

#[derive(Debug, Deserialize, Clone)]
struct Position {
    x: f32,
    y: f32,
    #[allow(dead_code)]
    z: f32,
}

#[derive(Debug, Deserialize, Clone, Copy)]
struct TileBounds {
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
}

/// One tile a drone is responsible for, plus whether it's been fully swept.
/// A drone can own several (its own + tiles adopted from a dead teammate).
#[derive(Debug, Deserialize, Clone, Copy)]
struct OwnedTile {
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
    #[serde(default)]
    covered: bool,
}

impl OwnedTile {
    fn bounds(&self) -> TileBounds {
        TileBounds {
            min_x: self.min_x,
            max_x: self.max_x,
            min_y: self.min_y,
            max_y: self.max_y,
        }
    }
}

#[derive(Debug, Deserialize, Clone)]
struct TelemetryPacket {
    drone_id: String,
    #[allow(dead_code)]
    tick: u32,
    position: Position,
    status: String,
    #[serde(default)]
    peers: u32,
    #[serde(default)]
    tile: Option<TileBounds>,
    #[serde(default)]
    tiles: Vec<OwnedTile>,
    #[serde(default)]
    progress: f64,
    #[serde(default)]
    eta: f64,
}

#[derive(Serialize)]
struct AreaBounds {
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
}

impl From<&InspectionArea> for AreaBounds {
    fn from(area: &InspectionArea) -> Self {
        Self {
            min_x: area.min_x,
            max_x: area.max_x,
            min_y: area.min_y,
            max_y: area.max_y,
        }
    }
}

#[derive(Serialize)]
struct CommandPacket {
    action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    area: Option<AreaBounds>,
}

#[derive(Debug, Clone)]
struct TelemetryRecord {
    packet: TelemetryPacket,
    last_seen: Instant,
    addr: SocketAddr,
    trail: Vec<(f64, f64)>,
    last_command: Option<String>,
}

#[derive(Debug, Clone, Copy)]
struct InspectionArea {
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
}

impl InspectionArea {
    fn new(min_x: f64, max_x: f64, min_y: f64, max_y: f64) -> Self {
        Self {
            min_x,
            max_x,
            min_y,
            max_y,
        }
    }

    fn width(&self) -> f64 {
        self.max_x - self.min_x
    }

    fn height(&self) -> f64 {
        self.max_y - self.min_y
    }

    fn center(&self) -> (f64, f64) {
        ((self.min_x + self.max_x) / 2.0, (self.min_y + self.max_y) / 2.0)
    }

    fn move_by(&mut self, dx: f64, dy: f64) {
        self.min_x += dx;
        self.max_x += dx;
        self.min_y += dy;
        self.max_y += dy;
    }

    fn resize_by(&mut self, dw: f64, dh: f64) {
        let (cx, cy) = self.center();
        let new_width = (self.width() + dw).max(MIN_AREA_SIZE);
        let new_height = (self.height() + dh).max(MIN_AREA_SIZE);
        self.min_x = cx - new_width / 2.0;
        self.max_x = cx + new_width / 2.0;
        self.min_y = cy - new_height / 2.0;
        self.max_y = cy + new_height / 2.0;
    }
}

struct PlannerState {
    area: InspectionArea,
    running: bool,
    selecting: bool,
    selection_start: Option<(f64, f64)>,
    selection_end: Option<(f64, f64)>,
    has_selection: bool,
    active_ids: Vec<String>,
    // Drones already tasked with the current mission area.
    started: HashSet<String>,
    // Set when the operator stops/resets so the main loop can broadcast HOLD.
    pending_stop: bool,
    // Set once every tasked drone reports COVERED — the mission is finished.
    completed: bool,
}

impl PlannerState {
    fn new() -> Self {
        Self {
            area: InspectionArea::new(-5.0, 5.0, -3.0, 3.0),
            running: false,
            selecting: false,
            selection_start: None,
            selection_end: None,
            has_selection: false,
            active_ids: Vec::new(),
            started: HashSet::new(),
            pending_stop: false,
            completed: false,
        }
    }

    fn update(&mut self, active_ids: Vec<String>) {
        if self.active_ids != active_ids {
            self.active_ids = active_ids;
            if self.active_ids.is_empty() && self.running {
                self.running = false;
                self.pending_stop = true;
            }
        }
        // Drop drones that are no longer live from the tasked set. If a killed
        // drone is re-run later it will fall outside `started`, so the mission
        // loop re-sends it the area and the fleet re-divides cleanly.
        let active = &self.active_ids;
        self.started.retain(|id| active.contains(id));
    }

    fn move_area(&mut self, dx: f64, dy: f64) {
        if !self.has_selection {
            return;
        }
        self.area.move_by(dx, dy);
        self.retask();
    }

    fn resize_area(&mut self, dw: f64, dh: f64) {
        if !self.has_selection {
            return;
        }
        self.area.resize_by(dw, dh);
        self.retask();
    }

    /// The mission area changed — re-send it to every drone.
    fn retask(&mut self) {
        if self.running {
            self.started.clear();
        }
    }

    fn toggle_running(&mut self) {
        if !self.has_selection || self.active_ids.is_empty() {
            return;
        }
        self.running = !self.running;
        if self.running {
            self.started.clear();
            self.completed = false;
        } else {
            self.pending_stop = true;
        }
    }

    /// All tasked drones have finished their patch — end the mission.
    /// We leave their COVERED status untouched (no HOLD broadcast) so the
    /// finished tiles keep showing as green on the map.
    fn mark_completed(&mut self) {
        self.running = false;
        self.completed = true;
    }

    fn reset(&mut self) {
        self.area = InspectionArea::new(-5.0, 5.0, -3.0, 3.0);
        self.running = false;
        self.selecting = false;
        self.selection_start = None;
        self.selection_end = None;
        self.has_selection = false;
        self.started.clear();
        self.pending_stop = true;
        self.completed = false;
    }

    fn begin_selection(&mut self, world: (f64, f64)) {
        self.selecting = true;
        self.selection_start = Some(world);
        self.selection_end = Some(world);
        self.apply_selection();
    }

    fn update_selection(&mut self, world: (f64, f64)) {
        if !self.selecting {
            return;
        }
        self.selection_end = Some(world);
        self.apply_selection();
    }

    fn finalize_selection(&mut self, world: (f64, f64)) {
        if !self.selecting {
            return;
        }
        self.selection_end = Some(world);
        self.apply_selection();
        self.selecting = false;
    }

    fn apply_selection(&mut self) {
        let (start, end) = match (self.selection_start, self.selection_end) {
            (Some(start), Some(end)) => (start, end),
            _ => return,
        };
        let min_x = start.0.min(end.0);
        let max_x = start.0.max(end.0);
        let min_y = start.1.min(end.1);
        let max_y = start.1.max(end.1);
        self.area = InspectionArea::new(min_x, max_x, min_y, max_y);
        self.has_selection = true;
        // A new area means a new mission — clear any prior completion.
        self.completed = false;
        self.retask();
    }
}

struct AppState {
    records: HashMap<String, TelemetryRecord>,
    events: VecDeque<String>,
    gossip_messages: VecDeque<String>,
    planner: PlannerState,
}

struct UiLayout {
    header: Rect,
    controls: Rect,
    map: Rect,
    telemetry: Rect,
    logs: Rect,
    gossip: Rect,
    map_inner: Rect,
    start_button: Rect,
}

struct ControlsLayout {
    button_label: String,
    hint: String,
    start_button: Rect,
}

impl AppState {
    fn new() -> Self {
        Self {
            records: HashMap::new(),
            events: VecDeque::new(),
            gossip_messages: VecDeque::new(),
            planner: PlannerState::new(),
        }
    }

    fn push_event(&mut self, message: impl Into<String>) {
        if self.events.len() >= 200 {
            self.events.pop_front();
        }
        self.events.push_back(message.into());
    }

    /// Drone ids whose telemetry arrived within the freshness window, sorted.
    fn active_ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = self
            .records
            .iter()
            .filter(|(_, rec)| rec.last_seen.elapsed() < DRONE_TIMEOUT)
            .map(|(id, _)| id.clone())
            .collect();
        ids.sort();
        ids
    }
}

fn main() -> io::Result<()> {
    let socket = UdpSocket::bind("0.0.0.0:4000")?;
    socket.set_nonblocking(true)?;

    let gossip = gossip_socket().expect("Error: failed to bind gossip multicast socket");

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_app(&mut terminal, socket, gossip);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()?;

    result
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    socket: UdpSocket,
    gossip: UdpSocket,
) -> io::Result<()> {
    let mut state = AppState::new();
    let mut buffer = [0u8; 2048];
    let mut gossip_buf = [0u8; 1024];
    let tick_rate = Duration::from_millis(100);
    let mut last_tick = Instant::now();

    loop {
        // ── read telemetry from drones ──────────────────────────────
        loop {
            match socket.recv_from(&mut buffer) {
                Ok((bytes_read, source_address)) => {
                    let raw_json = &buffer[..bytes_read];
                    match serde_json::from_slice::<TelemetryPacket>(raw_json) {
                        Ok(packet) => {
                            let point = (packet.position.x as f64, packet.position.y as f64);
                            let entry = state.records.entry(packet.drone_id.clone()).or_insert_with(|| {
                                TelemetryRecord {
                                    packet: packet.clone(),
                                    last_seen: Instant::now(),
                                    addr: source_address,
                                    trail: vec![point],
                                    last_command: None,
                                }
                            });
                            // A drone whose telemetry lapsed past the timeout and
                            // is now back is a fresh process (re-run). Drop its
                            // stale trail so we don't draw a long jump-line, and
                            // forget its last command so it gets re-tasked.
                            if entry.last_seen.elapsed() > DRONE_TIMEOUT {
                                entry.trail.clear();
                                entry.trail.push(point);
                                entry.last_command = None;
                            }
                            entry.packet = packet.clone();
                            entry.last_seen = Instant::now();
                            entry.addr = source_address;
                            if entry.trail.last().copied() != Some(point) {
                                entry.trail.push(point);
                                if entry.trail.len() > MAX_TRAIL_POINTS {
                                    let overflow = entry.trail.len() - MAX_TRAIL_POINTS;
                                    entry.trail.drain(0..overflow);
                                }
                            }
                        }
                        Err(err) => {
                            state.push_event(format!("Parse error: {err}"));
                        }
                    }
                }
                Err(ref err) if err.kind() == io::ErrorKind::WouldBlock => break,
                Err(err) => {
                    state.push_event(format!("Socket error: {err}"));
                    break;
                }
            }
        }

        // ── eavesdrop on peer-to-peer gossip ────────────────────────
        loop {
            match gossip.recv_from(&mut gossip_buf) {
                Ok((n, _)) => {
                    if let Ok(text) = std::str::from_utf8(&gossip_buf[..n]) {
                        let display = if let Ok(pkt) = serde_json::from_str::<GossipPacket>(text) {
                            format!(
                                "D{} @ ({:.1},{:.1}) {}",
                                pkt.drone_id, pkt.x, pkt.y, pkt.status
                            )
                        } else {
                            text.to_string()
                        };
                        let line = format!("[{}] {}", timestamp(), display);
                        state.gossip_messages.push_back(line);
                        if state.gossip_messages.len() > 200 {
                            state.gossip_messages.pop_front();
                        }
                    }
                }
                Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }

        let active_ids = state.active_ids();
        state.planner.update(active_ids);

        // Broadcast HOLD when the operator stops/resets the mission.
        if state.planner.pending_stop {
            let cmd = CommandPacket {
                action: "HOLD_POSITION".to_string(),
                area: None,
            };
            if let Ok(bytes) = serde_json::to_string(&cmd) {
                let addrs: Vec<SocketAddr> = state.records.values().map(|r| r.addr).collect();
                for addr in addrs {
                    let _ = socket.send_to(bytes.as_bytes(), addr);
                }
            }
            state.planner.pending_stop = false;
            state.push_event("Stop -> HOLD_POSITION broadcast to all drones");
        }

        // While running, hand each drone the mission area. The drones divide it
        // among themselves over gossip; the GCS only supplies the area + go.
        if state.planner.running {
            let area = state.planner.area;
            let to_start: Vec<String> = state
                .planner
                .active_ids
                .iter()
                .cloned()
                .filter(|id| !state.planner.started.contains(id))
                .collect();

            for id in to_start {
                if let Some(record) = state.records.get(&id) {
                    let cmd = CommandPacket {
                        action: "START_MISSION".to_string(),
                        area: Some(AreaBounds::from(&area)),
                    };
                    let addr = record.addr;
                    if let Ok(bytes) = serde_json::to_string(&cmd) {
                        if socket.send_to(bytes.as_bytes(), addr).is_ok() {
                            state.planner.started.insert(id.clone());
                            if let Some(record) = state.records.get_mut(&id) {
                                record.last_command = Some("START_MISSION".to_string());
                            }
                            state.push_event(format!(
                                "Tasked drone #{id} — drones self-divide the area via gossip"
                            ));
                        }
                    }
                }
            }

            // Mission-complete check: every active drone has been tasked AND
            // every one reports COVERED. When so, end the mission and stop.
            let area_count = state.planner.active_ids.len();
            let all_covered = area_count > 0
                && state.planner.active_ids.iter().all(|id| {
                    state.planner.started.contains(id)
                        && state
                            .records
                            .get(id)
                            .map(|r| r.packet.status == "COVERED")
                            .unwrap_or(false)
                });
            if all_covered {
                state.planner.mark_completed();
                state.push_event(format!(
                    "Mission complete — all {area_count} area(s) covered. Drones stopped."
                ));
            }
        }

        let terminal_size = terminal.size()?;
        let terminal_area = Rect::new(0, 0, terminal_size.width, terminal_size.height);
        let layout = compute_layout(terminal_area, &state.planner);
        let bounds = compute_bounds(&state);
        terminal.draw(|f| render_ui(f, &state, &layout, &bounds))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or(Duration::from_millis(0));

        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(key) => match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Left => state.planner.move_area(-AREA_MOVE_STEP, 0.0),
                    KeyCode::Right => state.planner.move_area(AREA_MOVE_STEP, 0.0),
                    KeyCode::Up => state.planner.move_area(0.0, AREA_MOVE_STEP),
                    KeyCode::Down => state.planner.move_area(0.0, -AREA_MOVE_STEP),
                    KeyCode::Char('a') => state.planner.resize_area(-AREA_SIZE_STEP, 0.0),
                    KeyCode::Char('d') => state.planner.resize_area(AREA_SIZE_STEP, 0.0),
                    KeyCode::Char('w') => state.planner.resize_area(0.0, AREA_SIZE_STEP),
                    KeyCode::Char('s') => state.planner.resize_area(0.0, -AREA_SIZE_STEP),
                    KeyCode::Enter => state.planner.toggle_running(),
                    KeyCode::Char('r') => state.planner.reset(),
                    _ => {}
                },
                Event::Mouse(mouse) => {
                    handle_mouse_event(&mut state, &layout, &bounds, mouse);
                }
                _ => {}
            }
        }

        if last_tick.elapsed() >= tick_rate {
            last_tick = Instant::now();
        }
    }

    Ok(())
}

fn compute_layout(area: Rect, planner: &PlannerState) -> UiLayout {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(4),
            Constraint::Min(10),
            Constraint::Length(10),
        ])
        .split(area);

    let middle = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(62), Constraint::Percentage(38)])
        .split(vertical[1]);

    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(4), Constraint::Min(6)])
        .split(middle[0]);

    let bottom = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Length(5)])
        .split(vertical[2]);

    let controls = left[0];
    let map = left[1];
    let telemetry = middle[1];
    let logs = bottom[0];
    let gossip = bottom[1];
    let map_inner = map.inner(Margin {
        vertical: 1,
        horizontal: 1,
    });

    let controls_layout = compute_controls_layout(controls, planner);

    UiLayout {
        header: vertical[0],
        controls,
        map,
        telemetry,
        logs,
        gossip,
        map_inner,
        start_button: controls_layout.start_button,
    }
}

fn compute_controls_layout(rect: Rect, planner: &PlannerState) -> ControlsLayout {
    // Text inside a rounded panel starts after the border (1) + the panel's
    // horizontal padding (1), and below the top border (1).
    let text_x = rect.x.saturating_add(2);
    let text_y = rect.y.saturating_add(1);

    let button_label = if planner.running {
        " ■ Stop ".to_string()
    } else {
        " ▶ Start ".to_string()
    };

    let start_button = Rect {
        x: text_x,
        y: text_y,
        width: button_label.chars().count() as u16,
        height: 1,
    };

    let hint = if planner.completed {
        "Mission complete — all areas covered. Drag a new area or press r to reset".to_string()
    } else if !planner.has_selection {
        "Drag on the map to select a search area".to_string()
    } else if planner.active_ids.is_empty() {
        "Launch drones with  cargo run --bin main <id>  in other terminals".to_string()
    } else if planner.running {
        "Drones are dividing the area via gossip — kill one to watch them rebalance".to_string()
    } else {
        "Press Enter or click Start — drones self-divide the area".to_string()
    };

    ControlsLayout {
        button_label,
        hint,
        start_button,
    }
}

fn handle_mouse_event(
    state: &mut AppState,
    layout: &UiLayout,
    bounds: &([f64; 2], [f64; 2]),
    mouse: event::MouseEvent,
) {
    match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            if in_rect(mouse.column, mouse.row, layout.start_button) {
                state.planner.toggle_running();
                return;
            }
            if let Some(world) = screen_to_world(mouse.column, mouse.row, layout.map_inner, *bounds)
            {
                state.planner.begin_selection(world);
            }
        }
        MouseEventKind::Drag(MouseButton::Left) => {
            if let Some(world) = screen_to_world(mouse.column, mouse.row, layout.map_inner, *bounds)
            {
                state.planner.update_selection(world);
            }
        }
        MouseEventKind::Up(MouseButton::Left) => {
            if let Some(world) = screen_to_world(mouse.column, mouse.row, layout.map_inner, *bounds)
            {
                state.planner.finalize_selection(world);
            } else {
                state.planner.selecting = false;
            }
        }
        _ => {}
    }
}

fn in_rect(col: u16, row: u16, rect: Rect) -> bool {
    col >= rect.x
        && col < rect.x.saturating_add(rect.width)
        && row >= rect.y
        && row < rect.y.saturating_add(rect.height)
}

fn screen_to_world(
    col: u16,
    row: u16,
    rect: Rect,
    bounds: ([f64; 2], [f64; 2]),
) -> Option<(f64, f64)> {
    if rect.width < 2 || rect.height < 2 {
        return None;
    }
    if !in_rect(col, row, rect) {
        return None;
    }
    let (x_bounds, y_bounds) = bounds;
    let x_ratio = (col - rect.x) as f64 / (rect.width - 1) as f64;
    let y_ratio = (row - rect.y) as f64 / (rect.height - 1) as f64;

    let x = x_bounds[0] + x_ratio * (x_bounds[1] - x_bounds[0]);
    let y = y_bounds[1] - y_ratio * (y_bounds[1] - y_bounds[0]);
    Some((x, y))
}

fn render_ui(
    frame: &mut ratatui::Frame,
    state: &AppState,
    layout: &UiLayout,
    bounds: &([f64; 2], [f64; 2]),
) {
    let (x_bounds, y_bounds) = *bounds;

    let area = state.planner.area;
    let has_selection = state.planner.has_selection;
    let live = state.planner.active_ids.len();

    let sep = || Span::styled("  •  ", Style::default().fg(BORDER));
    let (live_dot, live_color) = if live > 0 {
        ("●", SUCCESS)
    } else {
        ("○", TEXT_DIM)
    };
    let status_line = Line::from(vec![
        Span::styled("◆ ", Style::default().fg(ACCENT)),
        Span::styled(
            "AeroScript",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            " Mission Control",
            Style::default().fg(TITLE_FG).add_modifier(Modifier::BOLD),
        ),
        sep(),
        Span::styled("⇄ 127.0.0.1:4000", Style::default().fg(TEXT_DIM)),
        sep(),
        Span::styled(format!("{live_dot} "), Style::default().fg(live_color)),
        Span::styled(
            format!("{live} live drone{}", if live == 1 { "" } else { "s" }),
            Style::default().fg(live_color).add_modifier(Modifier::BOLD),
        ),
        sep(),
        Span::styled("q", Style::default().fg(WARNING).add_modifier(Modifier::BOLD)),
        Span::styled(" quit", Style::default().fg(TEXT_DIM)),
    ]);

    let status_line = if state.planner.completed {
        let mut spans = status_line.spans;
        spans.push(sep());
        spans.push(Span::styled(
            " ✓ MISSION COMPLETE ",
            Style::default()
                .fg(Color::Rgb(8, 22, 16))
                .bg(SUCCESS)
                .add_modifier(Modifier::BOLD),
        ));
        Line::from(spans)
    } else {
        status_line
    };

    let inspection_line = if has_selection {
        Line::from(vec![
            Span::styled("▣ Inspection ", Style::default().fg(INFO)),
            Span::styled(
                format!("[{:.1}, {:.1}] → [{:.1}, {:.1}]", area.min_x, area.min_y, area.max_x, area.max_y),
                Style::default().fg(TEXT),
            ),
            Span::styled(
                format!("  {:.1}×{:.1}", area.max_x - area.min_x, area.max_y - area.min_y),
                Style::default().fg(TEXT_DIM),
            ),
        ])
    } else {
        Line::from(vec![
            Span::styled("▣ Inspection ", Style::default().fg(INFO)),
            Span::styled(
                "drag on map to select an area",
                Style::default().fg(TEXT),
            ),
            sep(),
            Span::styled("↑↓←→", Style::default().fg(WARNING)),
            Span::styled(" move ", Style::default().fg(TEXT_DIM)),
            Span::styled("w/a/s/d", Style::default().fg(WARNING)),
            Span::styled(" resize", Style::default().fg(TEXT_DIM)),
        ])
    };

    let header = Paragraph::new(vec![status_line, inspection_line])
        .block(panel("⬡", "Mission Control"));
    frame.render_widget(header, layout.header);

    let active = state.planner.active_ids.clone();
    let palettes = palettes_for(&active);

    let controls_layout = compute_controls_layout(layout.controls, &state.planner);
    let armed = state.planner.has_selection && !state.planner.active_ids.is_empty();
    let button_style = if state.planner.running {
        Style::default()
            .fg(Color::Rgb(28, 14, 14))
            .bg(DANGER)
            .add_modifier(Modifier::BOLD)
    } else if armed {
        Style::default()
            .fg(Color::Rgb(8, 22, 16))
            .bg(SUCCESS)
            .add_modifier(Modifier::BOLD)
    } else {
        // Not yet actionable — render as a muted, disabled-looking chip.
        Style::default().fg(TEXT_DIM).bg(BORDER)
    };

    let button_line = Line::from(vec![
        Span::styled(controls_layout.button_label.clone(), button_style),
        Span::raw("   "),
        Span::styled(
            format!("{live} drone{} connected", if live == 1 { "" } else { "s" }),
            Style::default().fg(if live > 0 { SUCCESS } else { TEXT_DIM }),
        ),
    ]);
    let hint_line = Line::from(Span::styled(
        controls_layout.hint.as_str(),
        Style::default().fg(TEXT_DIM).add_modifier(Modifier::ITALIC),
    ));

    let controls = Paragraph::new(vec![button_line, hint_line]).block(panel("⚙", "Planner"));
    frame.render_widget(controls, layout.controls);

    // Fill spacing for solid-looking tiles (finer = prettier).
    let fill_step = ((y_bounds[1] - y_bounds[0]) / 240.0).max(0.012);
    // Reference grid spacing in world units.
    let grid_step = 2.0;
    let records = &state.records;
    let canvas_active = active.clone();
    let canvas_palettes = palettes.clone();

    // No padding on the map block — screen_to_world maps against a plain
    // 1-cell border margin, so adding padding here would desync mouse picking.
    let map_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(BORDER))
        .title(Line::from(vec![
            Span::styled(" ▦ ", Style::default().fg(ACCENT)),
            Span::styled(
                "2D Map",
                Style::default().fg(TITLE_FG).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
        ]));

    let canvas = Canvas::default()
        .block(map_block)
        .marker(Marker::Braille)
        .x_bounds(x_bounds)
        .y_bounds(y_bounds)
        .paint(move |ctx| {
            // ── faint background reference grid ──────────────────────
            {
                let mut gx = (x_bounds[0] / grid_step).floor() * grid_step;
                while gx <= x_bounds[1] {
                    ctx.draw(&CanvasLine {
                        x1: gx,
                        y1: y_bounds[0],
                        x2: gx,
                        y2: y_bounds[1],
                        color: GRID_MINOR,
                    });
                    gx += grid_step;
                }
                let mut gy = (y_bounds[0] / grid_step).floor() * grid_step;
                while gy <= y_bounds[1] {
                    ctx.draw(&CanvasLine {
                        x1: x_bounds[0],
                        y1: gy,
                        x2: x_bounds[1],
                        y2: gy,
                        color: GRID_MINOR,
                    });
                    gy += grid_step;
                }
            }

            // ── axis centre-lines ────────────────────────────────────
            ctx.draw(&CanvasLine {
                x1: x_bounds[0],
                y1: 0.0,
                x2: x_bounds[1],
                y2: 0.0,
                color: GRID_AXIS,
            });
            ctx.draw(&CanvasLine {
                x1: 0.0,
                y1: y_bounds[0],
                x2: 0.0,
                y2: y_bounds[1],
                color: GRID_AXIS,
            });

            // ── coordinate labels on axes ────────────────────────────
            {
                let mut lx = (x_bounds[0] / 4.0).ceil() * 4.0;
                while lx <= x_bounds[1] {
                    ctx.print(
                        lx,
                        y_bounds[0] + 0.3,
                        Line::from(Span::styled(
                            format!("{:.0}", lx),
                            Style::default().fg(TEXT_DIM),
                        )),
                    );
                    lx += 4.0;
                }
                let mut ly = (y_bounds[0] / 4.0).ceil() * 4.0;
                while ly <= y_bounds[1] {
                    ctx.print(
                        x_bounds[0] + 0.3,
                        ly,
                        Line::from(Span::styled(
                            format!("{:.0}", ly),
                            Style::default().fg(TEXT_DIM),
                        )),
                    );
                    ly += 4.0;
                }
            }

            // ── overall selection outline (before tiles, as backdrop) ─
            let any_tile = canvas_active.iter().any(|id| {
                records
                    .get(id)
                    .map(|r| !r.packet.tiles.is_empty() || r.packet.tile.is_some())
                    .unwrap_or(false)
            });
            if has_selection && !any_tile {
                ctx.draw(&CanvasLine {
                    x1: area.min_x,
                    y1: area.min_y,
                    x2: area.max_x,
                    y2: area.min_y,
                    color: ACCENT,
                });
                ctx.draw(&CanvasLine {
                    x1: area.max_x,
                    y1: area.min_y,
                    x2: area.max_x,
                    y2: area.max_y,
                    color: ACCENT,
                });
                ctx.draw(&CanvasLine {
                    x1: area.max_x,
                    y1: area.max_y,
                    x2: area.min_x,
                    y2: area.max_y,
                    color: ACCENT,
                });
                ctx.draw(&CanvasLine {
                    x1: area.min_x,
                    y1: area.max_y,
                    x2: area.min_x,
                    y2: area.min_y,
                    color: ACCENT,
                });
            }

            // ── coverage tiles: light fill + deep border ─────────────
            // A drone can own several tiles (its own + any adopted from a dead
            // teammate). We draw each one with its own covered flag, so a
            // finished patch shows green even while the same drone is still
            // sweeping another tile.
            for id in &canvas_active {
                let Some(p) = canvas_palettes.get(id).copied() else { continue };
                let Some(record) = records.get(id) else { continue };

                // Prefer the multi-tile list; fall back to the legacy single
                // `tile` field for older telemetry.
                let owned: Vec<(TileBounds, bool)> = if !record.packet.tiles.is_empty() {
                    record.packet.tiles.iter().map(|t| (t.bounds(), t.covered)).collect()
                } else if let Some(t) = record.packet.tile {
                    vec![(t, record.packet.status == "COVERED")]
                } else {
                    continue;
                };

                for (tile, covered) in owned {
                    // Covered tiles switch to a green "done" scheme; in-progress
                    // tiles keep the drone's own pastel/deep pair.
                    let (fill, border) = if covered {
                        (COVERED_FILL, COVERED_BORDER)
                    } else {
                        (p.light, p.deep)
                    };

                    // Horizontal fill (dense).
                    let mut yy = tile.min_y;
                    while yy <= tile.max_y + 1e-9 {
                        ctx.draw(&CanvasLine {
                            x1: tile.min_x,
                            y1: yy,
                            x2: tile.max_x,
                            y2: yy,
                            color: fill,
                        });
                        yy += fill_step;
                    }

                    // Saturated border on all four edges.
                    ctx.draw(&CanvasLine {
                        x1: tile.min_x, y1: tile.min_y,
                        x2: tile.max_x, y2: tile.min_y,
                        color: border,
                    });
                    ctx.draw(&CanvasLine {
                        x1: tile.max_x, y1: tile.min_y,
                        x2: tile.max_x, y2: tile.max_y,
                        color: border,
                    });
                    ctx.draw(&CanvasLine {
                        x1: tile.max_x, y1: tile.max_y,
                        x2: tile.min_x, y2: tile.max_y,
                        color: border,
                    });
                    ctx.draw(&CanvasLine {
                        x1: tile.min_x, y1: tile.max_y,
                        x2: tile.min_x, y2: tile.min_y,
                        color: border,
                    });

                    // Tile label centered, bg = border color, text = white.
                    let cx = (tile.min_x + tile.max_x) / 2.0;
                    let cy = (tile.min_y + tile.max_y) / 2.0;
                    let label = if covered {
                        format!(" ✓ D{id} ")
                    } else {
                        format!(" D{id} ")
                    };
                    ctx.print(
                        cx, cy,
                        Line::from(Span::styled(
                            label,
                            Style::default()
                                .fg(Color::White)
                                .bg(border)
                                .add_modifier(Modifier::BOLD),
                        )),
                    );
                }
            }

            // ── drone trails, clipped to the drone's OWN tile ─────────
            // A drone often flies across other drones' tiles on its way to its
            // assignment; we only draw the part of its trail that lies inside
            // its own designated area, so no drone's color bleeds into another.
            for id in &canvas_active {
                let Some(p) = canvas_palettes.get(id).copied() else { continue };
                let Some(record) = records.get(id) else { continue };

                // Tiles this drone owns; trail is clipped to their union.
                let owned: Vec<TileBounds> = if !record.packet.tiles.is_empty() {
                    record.packet.tiles.iter().map(|t| t.bounds()).collect()
                } else {
                    record.packet.tile.into_iter().collect()
                };

                for segment in record.trail.windows(2) {
                    // If this drone has tiles, require BOTH endpoints inside one
                    // of them so its color never bleeds into another's area.
                    if !owned.is_empty() {
                        let inside = owned.iter().any(|tb| {
                            point_in_tile(segment[0].0, segment[0].1, tb)
                                && point_in_tile(segment[1].0, segment[1].1, tb)
                        });
                        if !inside {
                            continue;
                        }
                    }
                    ctx.draw(&CanvasLine {
                        x1: segment[0].0,
                        y1: segment[0].1,
                        x2: segment[1].0,
                        y2: segment[1].1,
                        color: p.deep,
                    });
                }
            }

            // ── drone markers: tiny, dark, dense dots ────────────────
            for id in &canvas_active {
                let Some(p) = canvas_palettes.get(id).copied() else { continue };
                let Some(record) = records.get(id) else { continue };

                let x = record.packet.position.x as f64;
                let y = record.packet.position.y as f64;

                // A small, very dark dot — depth over brightness. Two nested
                // rings (darkest outer, slightly less dark core) give it weight
                // without any light halo.
                ctx.draw(&Circle { x, y, radius: 0.10, color: darken(p.deep, 0.30) });
                ctx.draw(&Circle { x, y, radius: 0.05, color: darken(p.deep, 0.55) });
                // Compact ID label, kept in the drone's deep color for legibility.
                ctx.print(
                    x + 0.22, y - 0.12,
                    Line::from(Span::styled(
                        format!("D{id}"),
                        Style::default().fg(p.deep).add_modifier(Modifier::BOLD),
                    )),
                );
            }
        });
    frame.render_widget(canvas, layout.map);

    // ── telemetry table (compact, must never overflow) ────────────
    let rows = active.iter().enumerate().map(|(i, id)| {
        let record = state.records.get(id).expect("record missing");
        let packet = &record.packet;
        let age_ms = record.last_seen.elapsed().as_millis();
        let pal = palettes.get(id).copied();
        let pname = pal.map(palette_name).unwrap_or("-");
        let swatch = pal.map(|p| p.deep).unwrap_or(TEXT_DIM);
        let status = if packet.status == "COVERED" { "DONE" } else { packet.status.as_str() };
        let scolor = status_color(&packet.status);
        let prog = packet.progress;
        let eta_s = packet.eta;
        // Freshness: green when chatty, amber when slowing, red when stale.
        let age_color = if age_ms < 1000 { SUCCESS } else if age_ms < 2000 { WARNING } else { DANGER };

        let row = Row::new(vec![
            Cell::from(Span::styled(
                id.to_string(),
                Style::default().fg(TITLE_FG).add_modifier(Modifier::BOLD),
            )),
            Cell::from(Line::from(vec![
                Span::styled("● ", Style::default().fg(swatch)),
                Span::styled(pname, Style::default().fg(TEXT_DIM)),
            ])),
            Cell::from(Span::styled(packet.peers.to_string(), Style::default().fg(TEXT))),
            Cell::from(Span::styled(status, Style::default().fg(scolor).add_modifier(Modifier::BOLD))),
            Cell::from(Span::styled(
                format!("{:.0}%", prog * 100.0),
                Style::default().fg(if prog >= 1.0 { SUCCESS } else { ACCENT }),
            )),
            Cell::from(Span::styled(
                if eta_s > 0.0 && packet.status != "COVERED" { format!("{:.0}s", eta_s) } else { "–".into() },
                Style::default().fg(TEXT_DIM),
            )),
            Cell::from(Span::styled(format!("{:.1}", packet.position.x), Style::default().fg(TEXT))),
            Cell::from(Span::styled(format!("{:.1}", packet.position.y), Style::default().fg(TEXT))),
            Cell::from(Span::styled(format!("{age_ms}ms"), Style::default().fg(age_color))),
        ]);
        // Subtle zebra striping for scan-ability.
        if i % 2 == 1 {
            row.style(Style::default().bg(Color::Rgb(30, 34, 46)))
        } else {
            row
        }
    });

    let table = Table::new(
        rows,
        [
            Constraint::Length(3),    // ID
            Constraint::Min(4),       // Color
            Constraint::Length(2),    // Peers
            Constraint::Min(5),       // Status
            Constraint::Length(4),    // Prg
            Constraint::Length(4),    // ETA
            Constraint::Min(5),       // X
            Constraint::Min(5),       // Y
            Constraint::Min(5),       // Age
        ],
    )
    .column_spacing(1)
    .header(
        Row::new(vec![
            "ID", "Color", "P", "Status", "Prg", "ETA", "X", "Y", "Age",
        ])
        .style(Style::default().fg(ACCENT).add_modifier(Modifier::BOLD))
        .bottom_margin(1),
    )
    .block(panel("📡", "Telemetry"));
    frame.render_widget(table, layout.telemetry);

    // ── events log ────────────────────────────────────────────────
    // Newest line gets full-strength accent; older lines fade to dim.
    let event_count = state.events.len().min(5);
    let log_lines: Vec<Line> = state
        .events
        .iter()
        .rev()
        .take(5)
        .rev()
        .enumerate()
        .map(|(i, line)| {
            let newest = i + 1 == event_count;
            Line::from(vec![
                Span::styled("› ", Style::default().fg(if newest { ACCENT } else { BORDER })),
                Span::styled(
                    line.as_str(),
                    Style::default().fg(if newest { TEXT } else { TEXT_DIM }),
                ),
            ])
        })
        .collect();

    let logs = Paragraph::new(log_lines)
        .block(panel("≣", "Events"))
        .wrap(ratatui::widgets::Wrap { trim: true });
    frame.render_widget(logs, layout.logs);

    // ── gossip communications log ─────────────────────────────────
    let gossip_lines: Vec<Line> = state
        .gossip_messages
        .iter()
        .rev()
        .take(4)
        .rev()
        .map(|line| {
            // Split "[hh:mm:ss] rest" so the timestamp reads as a dim caption.
            if let Some(close) = line.find(']') {
                let (ts, rest) = line.split_at(close + 1);
                Line::from(vec![
                    Span::styled(ts.to_string(), Style::default().fg(TEXT_DIM)),
                    Span::styled(rest.to_string(), Style::default().fg(INFO)),
                ])
            } else {
                Line::from(Span::styled(line.as_str(), Style::default().fg(INFO)))
            }
        })
        .collect();

    let gossip_widget = Paragraph::new(gossip_lines)
        .block(panel("⇆", "Gossip Communications"))
        .wrap(ratatui::widgets::Wrap { trim: true });
    frame.render_widget(gossip_widget, layout.gossip);
}

fn compute_bounds(state: &AppState) -> ([f64; 2], [f64; 2]) {
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut has_data = false;

    for record in state.records.values() {
        let x = record.packet.position.x as f64;
        let y = record.packet.position.y as f64;
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
        has_data = true;
    }

    if state.planner.has_selection {
        let area = state.planner.area;
        min_x = min_x.min(area.min_x);
        max_x = max_x.max(area.max_x);
        min_y = min_y.min(area.min_y);
        max_y = max_y.max(area.max_y);
        has_data = true;
    }

    if !has_data {
        return (DEFAULT_X_BOUNDS, DEFAULT_Y_BOUNDS);
    }

    let padding = 1.0;
    min_x -= padding;
    max_x += padding;
    min_y -= padding;
    max_y += padding;

    if (max_x - min_x).abs() < f64::EPSILON {
        min_x -= 1.0;
        max_x += 1.0;
    }
    if (max_y - min_y).abs() < f64::EPSILON {
        min_y -= 1.0;
        max_y += 1.0;
    }

    ([min_x, max_x], [min_y, max_y])
}
