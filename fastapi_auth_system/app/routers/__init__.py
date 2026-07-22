from app.routers.auth import router as auth_router
from app.routers.users import router as users_router
from app.routers.admin import router as admin_router
from app.routers.audit import router as audit_router
from app.routers.drones import router as drone_router

__all__ = ["auth_router", "users_router", "admin_router", "audit_router", "drone_router"]
