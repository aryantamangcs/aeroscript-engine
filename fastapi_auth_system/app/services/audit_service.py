import logging
from typing import Optional, Sequence
from sqlalchemy import select, desc
from sqlalchemy.ext.asyncio import AsyncSession

from app.models.domain.audit import AuditLog, AuditStatus
from app.models.schemas.audit import AuditLogCreate

logger = logging.getLogger("audit_logger")


class AuditService:
    def __init__(self, db: AsyncSession):
        self.db = db

    async def log_event(
        self,
        action: str,
        status: AuditStatus = AuditStatus.SUCCESS,
        user_id: Optional[int] = None,
        email: Optional[str] = None,
        ip_address: Optional[str] = None,
        user_agent: Optional[str] = None,
        details: Optional[str] = None,
    ) -> AuditLog:
        """Create and persist an audit record in the database."""
        audit_entry = AuditLog(
            user_id=user_id,
            email=email,
            action=action,
            status=status,
            ip_address=ip_address,
            user_agent=user_agent,
            details=details,
        )
        self.db.add(audit_entry)
        await self.db.commit()
        await self.db.refresh(audit_entry)
        
        logger.info(
            f"AUDIT_EVENT: action={action} status={status.value} user_id={user_id} email={email} ip={ip_address}"
        )
        return audit_entry

    async def get_logs(
        self,
        user_id: Optional[int] = None,
        action: Optional[str] = None,
        status: Optional[AuditStatus] = None,
        skip: int = 0,
        limit: int = 100,
    ) -> Sequence[AuditLog]:
        """Fetch filtered audit logs ordered by newest first."""
        query = select(AuditLog).order_by(desc(AuditLog.timestamp))

        if user_id is not None:
            query = query.where(AuditLog.user_id == user_id)
        if action:
            query = query.where(AuditLog.action == action)
        if status:
            query = query.where(AuditLog.status == status)

        query = query.offset(skip).limit(limit)
        result = await self.db.execute(query)
        return result.scalars().all()
