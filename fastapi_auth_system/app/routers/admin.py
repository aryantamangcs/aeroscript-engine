from typing import Annotated, List
from fastapi import APIRouter, Depends, HTTPException, status, Request
from sqlalchemy.ext.asyncio import AsyncSession

from app.core.database import get_db
from app.dependencies.auth import RequireRole, get_client_ip
from app.models.domain.user import User, UserRole
from app.models.schemas.user import UserResponse, RoleUpdate
from app.services.user_service import UserService

router = APIRouter(prefix="/admin", tags=["Admin (Authorization Required)"])

admin_only = RequireRole(UserRole.ADMIN)


@router.get("/users", response_model=List[UserResponse])
async def list_all_users(
    db: Annotated[AsyncSession, Depends(get_db)],
    current_admin: Annotated[User, Depends(admin_only)],
    skip: int = 0,
    limit: int = 100,
):
    """List all registered users (Requires ADMIN role)."""
    user_service = UserService(db)
    return await user_service.list_users(skip=skip, limit=limit)


@router.patch("/users/{user_id}/role", response_model=UserResponse)
async def update_user_role(
    request: Request,
    user_id: int,
    role_in: RoleUpdate,
    db: Annotated[AsyncSession, Depends(get_db)],
    current_admin: Annotated[User, Depends(admin_only)],
):
    """Update role of a specific user (Requires ADMIN role)."""
    user_service = UserService(db)
    target_user = await user_service.get_by_id(user_id)
    if not target_user:
        raise HTTPException(
            status_code=status.HTTP_404_NOT_FOUND,
            detail=f"User with ID {user_id} not found"
        )

    ip_address = get_client_ip(request)
    user_agent = request.headers.get("User-Agent")

    updated_user = await user_service.update_role(
        target_user=target_user,
        new_role=role_in.role,
        admin_user=current_admin,
        ip_address=ip_address,
        user_agent=user_agent
    )
    return updated_user
