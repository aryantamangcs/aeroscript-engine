import asyncio
import json
import logging
import socket
import struct
import threading
import os
from datetime import datetime, timezone

from sqlalchemy import insert
from app.core.database import AsyncSessionLocal
from app.models.domain.drone_gossip import DroneGossip

logger = logging.getLogger("gossip_listener")

GOSSIP_GROUP = os.getenv("DRONE_GOSSIP_IP", "239.255.42.99")
GOSSIP_PORT = int(os.getenv("DRONE_GOSSIP_PORT", "5007"))


def _udp_listener_loop(queue: asyncio.Queue, loop: asyncio.AbstractEventLoop, stop_event: threading.Event):
    """Blocking UDP listener that runs in a daemon thread."""
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM, socket.IPPROTO_UDP)
    sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    sock.bind(("0.0.0.0", GOSSIP_PORT))
    mreq = struct.pack(
        "4s4s",
        socket.inet_aton(GOSSIP_GROUP),
        socket.inet_aton("0.0.0.0"),
    )
    sock.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP, mreq)
    sock.settimeout(1.0)

    logger.info("Gossip listener started on %s:%d", GOSSIP_GROUP, GOSSIP_PORT)

    while not stop_event.is_set():
        try:
            data, _ = sock.recvfrom(1024)
            text = data.decode("utf-8")
            loop.call_soon_threadsafe(queue.put_nowait, text)
        except socket.timeout:
            continue
        except Exception as exc:
            if not stop_event.is_set():
                logger.warning("Gossip recv error: %s", exc)
            break

    sock.close()
    logger.info("Gossip listener stopped")


async def _db_writer(queue: asyncio.Queue):
    """Async consumer that persists gossip packets to the database."""
    while True:
        text = await queue.get()
        try:
            packet = json.loads(text)
            drone_id = packet.get("drone_id", "")
            x = float(packet.get("x", 0.0))
            y = float(packet.get("y", 0.0))
            status = str(packet.get("status", ""))

            async with AsyncSessionLocal() as session:
                stmt = insert(DroneGossip).values(
                    drone_id=drone_id,
                    x=x,
                    y=y,
                    status=status,
                    received_at=datetime.now(timezone.utc),
                )
                await session.execute(stmt)
                await session.commit()
        except json.JSONDecodeError:
            logger.debug("Ignoring non-JSON gossip: %s", text[:80])
        except Exception:
            logger.exception("Failed to persist gossip packet")


async def start_gossip_listener():
    """Start the UDP multicast listener and DB writer as background tasks."""
    loop = asyncio.get_running_loop()
    queue: asyncio.Queue = asyncio.Queue()
    stop_event = threading.Event()

    listener_thread = threading.Thread(
        target=_udp_listener_loop,
        args=(queue, loop, stop_event),
        daemon=True,
    )
    listener_thread.start()

    writer_task = asyncio.create_task(_db_writer(queue))

    return stop_event, writer_task
