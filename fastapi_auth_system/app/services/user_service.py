from typing import Optional, Sequence
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from app.core.security import get_password_hash
from app.models.domain.user import User, UserRole
from app.models.domain.audit import AuditStatus
from app.models.schemas.user import UserCreate, UserUpdate
from app.services.audit_service import AuditService


class UserService:
    def __init__(self, db: AsyncSession):
        self.db = db
        self.audit_service = AuditService(db)

    async def get_by_email(self, email: str) -> Optional[User]:
        """Fetch user by email address."""
        result = await self.db.execute(select(User).where(User.email == email.lower()))
        return result.scalar_one_or_none()

    async def get_by_id(self, user_id: int) -> Optional[User]:
        """Fetch user by primary key ID."""
        result = await self.db.execute(select(User).where(User.id == user_id))
        return result.scalar_one_or_none()

    async def create_user(self, user_in: UserCreate, ip_address: Optional[str] = None, user_agent: Optional[str] = None) -> User:
        """Create a new user with hashed password and log audit event."""
        # Check if email already exists
        existing_user = await self.get_by_email(user_in.email)
        if existing_user:
            await self.audit_service.log_event(
                action="USER_REGISTER",
                status=AuditStatus.FAILURE,
                email=user_in.email,
                ip_address=ip_address,
                user_agent=user_agent,
                details="Registration failed: Email already registered",
            )
            raise ValueError("Email already registered")

        hashed_password = get_password_hash(user_in.password)
        db_user = User(
            email=user_in.email.lower(),
            full_name=user_in.full_name,
            hashed_password=hashed_password,
            role=UserRole.USER,
            is_active=True,
        )
        self.db.add(db_user)
        await self.db.commit()
        await self.db.refresh(db_user)

        # Audit registration
        await self.audit_service.log_event(
            action="USER_REGISTER",
            status=AuditStatus.SUCCESS,
            user_id=db_user.id,
            email=db_user.email,
            ip_address=ip_address,
            user_agent=user_agent,
            details=f"User registered with full_name: {db_user.full_name}",
        )
        return db_user

    async def list_users(self, skip: int = 0, limit: int = 100) -> Sequence[User]:
        """List all registered users (Paginated)."""
        result = await self.db.execute(select(User).offset(skip).limit(limit))
        return result.scalars().all()

    async def update_user(
        self,
        user: User,
        user_update: UserUpdate,
        ip_address: Optional[str] = None,
        user_agent: Optional[str] = None,
    ) -> User:
        """Update current user profile and password."""
        updated_fields = []
        
        if user_update.email is not None and user_update.email.lower() != user.email:
            existing = await self.get_by_email(user_update.email)
            if existing and existing.id != user.id:
                raise ValueError("Email already taken")
            user.email = user_update.email.lower()
            updated_fields.append("email")

        if user_update.full_name is not None:
            user.full_name = user_update.full_name
            updated_fields.append("full_name")

        if user_update.password is not None:
            user.hashed_password = get_password_hash(user_update.password)
            updated_fields.append("password")

        await self.db.commit()
        await self.db.refresh(user)

        await self.audit_service.log_event(
            action="PROFILE_UPDATE",
            status=AuditStatus.SUCCESS,
            user_id=user.id,
            email=user.email,
            ip_address=ip_address,
            user_agent=user_agent,
            details=f"Updated fields: {', '.join(updated_fields)}",
        )
        return user

    async def update_role(
        self,
        target_user: User,
        new_role: UserRole,
        admin_user: User,
        ip_address: Optional[str] = None,
        user_agent: Optional[str] = None,
    ) -> User:
        """Update target user role (Admin authorization required)."""
        old_role = target_user.role
        target_user.role = new_role
        await self.db.commit()
        await self.db.refresh(target_user)

        await self.audit_service.log_event(
            action="ROLE_UPDATE",
            status=AuditStatus.SUCCESS,
            user_id=admin_user.id,
            email=admin_user.email,
            ip_address=ip_address,
            user_agent=user_agent,
            details=f"Changed role of user {target_user.id} ({target_user.email}) from {old_role} to {new_role}",
        )
        return target_user
