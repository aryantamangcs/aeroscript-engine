import asyncio
import logging
from contextlib import asynccontextmanager

from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware

from app.core.config import settings
from app.core.database import engine, Base
from app.routers import auth_router, users_router, admin_router, audit_router, drone_router
from app.models.domain.drone_gossip import DroneGossip  # noqa: F401 – ensure table is registered
from app.gossip_listener import start_gossip_listener

logger = logging.getLogger(__name__)


@asynccontextmanager
async def lifespan(app: FastAPI):
    for attempt in range(10):
        try:
            async with engine.begin() as conn:
                await conn.run_sync(Base.metadata.create_all)
            break
        except Exception as e:
            logger.warning(f"Database connection attempt {attempt + 1} failed: {e}")
            if attempt == 9:
                raise
            await asyncio.sleep(2)

    # Start gossip multicast listener in background
    stop_event, writer_task = await start_gossip_listener()

    yield

    # Shutdown: stop gossip listener, kill all drone processes, clean up engine
    stop_event.set()
    writer_task.cancel()
    from app.routers.drones import drone_manager
    drone_manager.shutdown_all()
    await engine.dispose()


app = FastAPI(
    title=settings.PROJECT_NAME,
    description="Scalable FastAPI Authentication, Authorization (RBAC), and Audit Logging System.",
    version="1.0.0",
    lifespan=lifespan,
    docs_url="/docs",
    redoc_url="/redoc",
)

# CORS middleware configuration
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Include API Routers under /api/v1 prefix
app.include_router(auth_router, prefix=settings.API_V1_STR)
app.include_router(users_router, prefix=settings.API_V1_STR)
app.include_router(admin_router, prefix=settings.API_V1_STR)
app.include_router(audit_router, prefix=settings.API_V1_STR)
app.include_router(drone_router, prefix=settings.API_V1_STR)


@app.get("/", tags=["Health Check"])
async def root():
    return {
        "message": "Welcome to FastAPI Authentication, Authorization & Audit Logging API",
        "docs": "/docs",
        "version": "1.0.0"
    }
