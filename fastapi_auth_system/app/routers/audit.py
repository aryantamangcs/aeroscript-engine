from typing import Annotated, List, Optional
from fastapi import APIRouter, Depends, Query
from sqlalchemy.ext.asyncio import AsyncSession

from app.core.database import get_db
from app.dependencies.auth import RequireRole
from app.models.domain.user import User, UserRole
from app.models.domain.audit import AuditStatus
from app.models.schemas.audit import AuditLogResponse
from app.services.audit_service import AuditService

router = APIRouter(prefix="/audit-logs", tags=["Audit System"])

admin_only = RequireRole(UserRole.ADMIN)


@router.get("", response_model=List[AuditLogResponse])
async def get_audit_logs(
    db: Annotated[AsyncSession, Depends(get_db)],
    current_admin: Annotated[User, Depends(admin_only)],
    user_id: Optional[int] = Query(None, description="Filter logs by user ID"),
    action: Optional[str] = Query(None, description="Filter logs by action name (e.g., USER_LOGIN, ACCESS_DENIED)"),
    status: Optional[AuditStatus] = Query(None, description="Filter logs by status (SUCCESS, FAILURE, WARNING)"),
    skip: int = Query(0, ge=0),
    limit: int = Query(100, ge=1, le=500),
):
    """Retrieve audit logs system wide (Requires ADMIN role)."""
    audit_service = AuditService(db)
    return await audit_service.get_logs(
        user_id=user_id,
        action=action,
        status=status,
        skip=skip,
        limit=limit
    )
