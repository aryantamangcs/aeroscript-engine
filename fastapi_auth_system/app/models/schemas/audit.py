from datetime import datetime
from typing import Optional
from pydantic import BaseModel, ConfigDict
from app.models.domain.audit import AuditStatus


class AuditLogCreate(BaseModel):
    user_id: Optional[int] = None
    email: Optional[str] = None
    action: str
    status: AuditStatus = AuditStatus.SUCCESS
    ip_address: Optional[str] = None
    user_agent: Optional[str] = None
    details: Optional[str] = None


class AuditLogResponse(BaseModel):
    id: int
    user_id: Optional[int] = None
    email: Optional[str] = None
    action: str
    status: AuditStatus
    ip_address: Optional[str] = None
    user_agent: Optional[str] = None
    details: Optional[str] = None
    timestamp: datetime

    model_config = ConfigDict(from_attributes=True)
