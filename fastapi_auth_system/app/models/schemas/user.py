from datetime import datetime
from typing import Optional
from pydantic import BaseModel, EmailStr, Field, ConfigDict
from app.models.domain.user import UserRole


class UserCreate(BaseModel):
    """Schema for creating a user - limited strictly to email, password, and full name as requested."""
    email: EmailStr = Field(..., description="User's unique email address")
    password: str = Field(..., min_length=8, max_length=128, description="User's plain password (min 8 chars)")
    full_name: str = Field(..., min_length=2, max_length=100, description="User's full name")


class UserLogin(BaseModel):
    """Schema for authenticating a user."""
    email: EmailStr
    password: str


class UserUpdate(BaseModel):
    """Schema for updating user details."""
    email: Optional[EmailStr] = None
    full_name: Optional[str] = Field(None, min_length=2, max_length=100)
    password: Optional[str] = Field(None, min_length=8, max_length=128)


class RoleUpdate(BaseModel):
    """Schema for updating user role (Admin only)."""
    role: UserRole


class UserResponse(BaseModel):
    """Schema for user response representation."""
    id: int
    email: EmailStr
    full_name: str
    role: UserRole
    is_active: bool
    created_at: datetime
    updated_at: datetime

    model_config = ConfigDict(from_attributes=True)
