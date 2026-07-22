import os
import subprocess
import sys
from pathlib import Path
from typing import Annotated, List

from fastapi import APIRouter, Depends, HTTPException, Query, status
from sqlalchemy import select, desc
from sqlalchemy.ext.asyncio import AsyncSession

from app.core.database import get_db
from app.dependencies.auth import get_current_user
from app.models.domain.drone_gossip import DroneGossip
from app.models.domain.user import User
from app.models.schemas.drone import DroneLaunchRequest, DroneResponse, DroneListResponse
from app.models.schemas.gossip import DroneGossipResponse

router = APIRouter(prefix="/drones", tags=["Drone Management"])

BINARY_PATH = Path(os.getenv("DRONE_BINARY_PATH", "/usr/local/bin/aeroscript-drone"))
MISSION_DIR = Path(os.getenv("DRONE_MISSION_DIR", "/app"))


class DroneManager:
    """In-memory registry of launched drone processes."""

    def __init__(self):
        self._processes: dict[str, subprocess.Popen] = {}

    def launch(self, drone_id: str) -> DroneResponse:
        if drone_id in self._processes:
            proc = self._processes[drone_id]
            if proc.poll() is None:
                raise ValueError(f"Drone '{drone_id}' is already running (PID {proc.pid})")
            # Process exited — clean up and relaunch
            del self._processes[drone_id]

        if not BINARY_PATH.exists():
            raise FileNotFoundError(
                f"Binary not found at {BINARY_PATH}. Run 'cargo build --bin main' first."
            )

        proc = subprocess.Popen(
            [str(BINARY_PATH), drone_id],
            cwd=str(MISSION_DIR),
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        self._processes[drone_id] = proc
        return DroneResponse(drone_id=drone_id, pid=proc.pid, status="launched")

    def terminate(self, drone_id: str) -> DroneResponse:
        proc = self._processes.get(drone_id)
        if proc is None:
            raise KeyError(f"Drone '{drone_id}' not found")

        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=3)

        del self._processes[drone_id]
        return DroneResponse(drone_id=drone_id, pid=proc.pid, status="terminated")

    def list_drones(self) -> list[DroneResponse]:
        # Prune dead processes
        dead = [did for did, proc in self._processes.items() if proc.poll() is not None]
        for did in dead:
            del self._processes[did]

        return [
            DroneResponse(drone_id=did, pid=proc.pid, status="running")
            for did, proc in self._processes.items()
        ]

    def shutdown_all(self):
        for proc in self._processes.values():
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    proc.kill()
        self._processes.clear()


# Singleton instance
drone_manager = DroneManager()


@router.post("/launch", response_model=DroneResponse, status_code=status.HTTP_201_CREATED)
async def launch_drone(
    req: DroneLaunchRequest,
    _current_user: Annotated[User, Depends(get_current_user)],
):
    try:
        return drone_manager.launch(req.drone_id)
    except ValueError as e:
        raise HTTPException(status_code=status.HTTP_409_CONFLICT, detail=str(e))
    except FileNotFoundError as e:
        raise HTTPException(status_code=status.HTTP_500_INTERNAL_SERVER_ERROR, detail=str(e))


@router.delete("/{drone_id}", response_model=DroneResponse)
async def destroy_drone(
    drone_id: str,
    _current_user: Annotated[User, Depends(get_current_user)],
):
    try:
        return drone_manager.terminate(drone_id)
    except KeyError as e:
        raise HTTPException(status_code=status.HTTP_404_NOT_FOUND, detail=str(e))


@router.get("/", response_model=DroneListResponse)
async def list_drones(
    _current_user: Annotated[User, Depends(get_current_user)],
):
    return DroneListResponse(drones=drone_manager.list_drones())


@router.get("/gossip", response_model=List[DroneGossipResponse])
async def get_gossip_feed(
    _current_user: Annotated[User, Depends(get_current_user)],
    db: Annotated[AsyncSession, Depends(get_db)],
    limit: int = Query(50, ge=1, le=200),
):
    """Recent gossip heartbeats from drone processes. Any authenticated user can view."""
    stmt = (
        select(DroneGossip)
        .order_by(desc(DroneGossip.received_at))
        .limit(limit)
    )
    result = await db.execute(stmt)
    return result.scalars().all()
