from datetime import datetime
from pydantic import BaseModel, ConfigDict


class DroneGossipResponse(BaseModel):
    id: int
    drone_id: str
    x: float
    y: float
    status: str
    received_at: datetime

    model_config = ConfigDict(from_attributes=True)
