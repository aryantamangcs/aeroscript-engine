from pydantic import BaseModel, Field


class DroneLaunchRequest(BaseModel):
    drone_id: str = Field(..., min_length=1, max_length=64, description="Unique drone identifier")


class DroneResponse(BaseModel):
    drone_id: str
    pid: int
    status: str


class DroneListResponse(BaseModel):
    drones: list[DroneResponse]
