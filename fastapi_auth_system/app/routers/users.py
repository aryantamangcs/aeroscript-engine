from typing import Annotated
from fastapi import APIRouter, Depends, HTTPException, status, Request
from sqlalchemy.ext.asyncio import AsyncSession

from app.core.database import get_db
from app.dependencies.auth import get_current_user, get_client_ip
from app.models.domain.user import User
from app.models.schemas.user import UserResponse, UserUpdate
from app.services.user_service import UserService

router = APIRouter(prefix="/users", tags=["Users"])


@router.get("/me", response_model=UserResponse)
async def get_my_profile(
    current_user: Annotated[User, Depends(get_current_user)],
):
    """Retrieve current authenticated user profile."""
    return current_user


@router.put("/me", response_model=UserResponse)
async def update_my_profile(
    request: Request,
    user_update: UserUpdate,
    current_user: Annotated[User, Depends(get_current_user)],
    db: Annotated[AsyncSession, Depends(get_db)],
):
    """Update current user profile (email, full_name, or password)."""
    user_service = UserService(db)
    ip_address = get_client_ip(request)
    user_agent = request.headers.get("User-Agent")

    try:
        updated_user = await user_service.update_user(
            user=current_user,
            user_update=user_update,
            ip_address=ip_address,
            user_agent=user_agent
        )
        return updated_user
    except ValueError as e:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail=str(e)
        )
