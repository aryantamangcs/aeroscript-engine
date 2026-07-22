.PHONY: all up down run logs status restart clean test help

# Default target: Start everything with one command
all: up

up:
	@echo "🚀 Starting PostgreSQL, FastAPI Backend, and Next.js Frontend..."
	docker compose up --build -d
	@echo ""
	@echo "✅ System running successfully!"
	@echo "🌐 Frontend UI:  http://localhost:3000"
	@echo "⚡ Backend API:  http://localhost:8000"
	@echo "📚 API Docs:     http://localhost:8000/docs"
	@echo "🐘 PostgreSQL:   localhost:5432 (User: postgres, DB: aeroscript_db)"

run: up

down:
	@echo "🛑 Stopping all containers..."
	docker compose down

logs:
	docker compose logs -f

status:
	docker compose ps

restart: down up

clean:
	@echo "🧹 Stopping containers and purging database volumes..."
	docker compose down -v

test:
	@echo "🧪 Running backend test suite..."
	cd fastapi_auth_system && ./venv/bin/pytest || python3 -m pytest

help:
	@echo "Distributed Coordination Platform System Makefile"
	@echo "Commands:"
	@echo "  make up       - Build and launch PostgreSQL, Backend, and Frontend containers"
	@echo "  make down     - Stop all containers"
	@echo "  make logs     - View and tail container logs"
	@echo "  make status   - Show running container status"
	@echo "  make restart  - Restart all containers"
	@echo "  make clean    - Stop containers and remove database volumes"
	@echo "  make test     - Run backend automated unit & integration tests"
