from typing import List, Union
from fastapi import Depends, HTTPException, status, Request
from fastapi.security import OAuth2PasswordBearer
from sqlalchemy.ext.asyncio import AsyncSession

from app.core.database import get_db
from app.core.security import decode_access_token
from app.models.domain.user import User, UserRole
from app.models.domain.audit import AuditStatus
from app.models.schemas.token import TokenData
from app.services.user_service import UserService
from app.services.audit_service import AuditService

oauth2_scheme = OAuth2PasswordBearer(tokenUrl="/api/v1/auth/login")


def get_client_ip(request: Request) -> str:
    """Extract client IP address from request headers or client socket."""
    forwarded = request.headers.get("X-Forwarded-For")
    if forwarded:
        return forwarded.split(",")[0].strip()
    return request.client.host if request.client else "127.0.0.1"


async def get_current_user(
    request: Request,
    token: str = Depends(oauth2_scheme),
    db: AsyncSession = Depends(get_db),
) -> User:
    """FastAPI dependency to extract and validate JWT token and return User object."""
    credentials_exception = HTTPException(
        status_code=status.HTTP_401_UNAUTHORIZED,
        detail="Could not validate credentials",
        headers={"WWW-Authenticate": "Bearer"},
    )
    
    payload = decode_access_token(token)
    if not payload:
        raise credentials_exception

    user_id_str: str = payload.get("sub")
    if user_id_str is None:
        raise credentials_exception

    try:
        user_id = int(user_id_str)
    except ValueError:
        raise credentials_exception

    user_service = UserService(db)
    user = await user_service.get_by_id(user_id)
    if user is None:
        raise credentials_exception

    if not user.is_active:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail="Inactive user account"
        )

    return user


class RequireRole:
    """Scalable Role-Based Access Control (RBAC) dependency with automated audit trail logging."""

    def __init__(self, allowed_roles: Union[UserRole, List[UserRole]]):
        if isinstance(allowed_roles, UserRole):
            self.allowed_roles = [allowed_roles]
        else:
            self.allowed_roles = allowed_roles

    async def __call__(
        self,
        request: Request,
        current_user: User = Depends(get_current_user),
        db: AsyncSession = Depends(get_db),
    ) -> User:
        if current_user.role not in self.allowed_roles:
            audit_service = AuditService(db)
            ip_address = get_client_ip(request)
            user_agent = request.headers.get("User-Agent")
            
            await audit_service.log_event(
                action="ACCESS_DENIED",
                status=AuditStatus.FAILURE,
                user_id=current_user.id,
                email=current_user.email,
                ip_address=ip_address,
                user_agent=user_agent,
                details=f"User with role '{current_user.role}' attempted to access endpoint '{request.url.path}' requiring roles {[r.value for r in self.allowed_roles]}",
            )
            
            raise HTTPException(
                status_code=status.HTTP_403_FORBIDDEN,
                detail="You do not have permission to access this resource"
            )
        return current_user
