# ── Stage 1: Build the Rust drone binary ──
FROM rust:1.90-slim-bookworm AS rust-builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    python3-dev pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /build
COPY Cargo.toml Cargo.lock* ./
COPY src/ src/

RUN cargo build --release --bin main

# ── Stage 2: Python backend + compiled Rust binary ──
FROM python:3.11-slim-bookworm

RUN apt-get update && apt-get install -y --no-install-recommends \
    gcc \
    libpq-dev \
    curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY fastapi_auth_system/requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt

COPY fastapi_auth_system/ .

# Copy the compiled Rust drone binary
COPY --from=rust-builder /build/target/release/main /usr/local/bin/aeroscript-drone

# Copy the mission script the drone binary reads at runtime
COPY mission.py /app/mission.py

EXPOSE 8000

CMD ["uvicorn", "app.main:app", "--host", "0.0.0.0", "--port", "8000"]
