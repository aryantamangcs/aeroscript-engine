from typing import Optional
from sqlalchemy.ext.asyncio import AsyncSession

from app.core.security import verify_password, create_access_token
from app.models.domain.user import User
from app.models.domain.audit import AuditStatus
from app.models.schemas.token import Token
from app.services.user_service import UserService
from app.services.audit_service import AuditService


class AuthService:
    def __init__(self, db: AsyncSession):
        self.db = db
        self.user_service = UserService(db)
        self.audit_service = AuditService(db)

    async def authenticate(
        self,
        email: str,
        password: str,
        ip_address: Optional[str] = None,
        user_agent: Optional[str] = None,
    ) -> Optional[User]:
        """Authenticate user credentials and audit login attempts."""
        user = await self.user_service.get_by_email(email)
        
        if not user:
            await self.audit_service.log_event(
                action="USER_LOGIN",
                status=AuditStatus.FAILURE,
                email=email,
                ip_address=ip_address,
                user_agent=user_agent,
                details="Login failed: Invalid credentials (User not found)",
            )
            return None

        if not verify_password(password, user.hashed_password):
            await self.audit_service.log_event(
                action="USER_LOGIN",
                status=AuditStatus.FAILURE,
                user_id=user.id,
                email=email,
                ip_address=ip_address,
                user_agent=user_agent,
                details="Login failed: Incorrect password",
            )
            return None

        if not user.is_active:
            await self.audit_service.log_event(
                action="USER_LOGIN",
                status=AuditStatus.FAILURE,
                user_id=user.id,
                email=email,
                ip_address=ip_address,
                user_agent=user_agent,
                details="Login failed: User account is inactive",
            )
            return None

        # Success log
        await self.audit_service.log_event(
            action="USER_LOGIN",
            status=AuditStatus.SUCCESS,
            user_id=user.id,
            email=user.email,
            ip_address=ip_address,
            user_agent=user_agent,
            details="Login successful",
        )
        return user

    def create_token_for_user(self, user: User) -> Token:
        """Create JWT access token containing subject (user ID) and role claim."""
        extra_claims = {
            "email": user.email,
            "role": user.role.value
        }
        access_token = create_access_token(subject=user.id, extra_claims=extra_claims)
        return Token(access_token=access_token, token_type="bearer")
