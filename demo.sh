#!/usr/bin/env bash
#
# AeroScript failover demo launcher.
#
# Builds the project, starts the GCS, and launches N drone processes that
# discover each other over gossip. Drone PIDs are printed so you can `kill`
# one mid-mission and watch the swarm self-heal.
#
# Usage:
#   ./demo.sh [num_drones]      # default: 4
#
# Must be run from the repo root (the drone loads ./mission.py by relative path).

set -euo pipefail
cd "$(dirname "$0")"

NUM_DRONES="${1:-4}"
LOG_DIR="$(mktemp -d /tmp/aeroscript-demo.XXXXXX)"
DRONE_PIDS=()

cleanup() {
  echo
  echo "Shutting down drones..."
  for pid in "${DRONE_PIDS[@]:-}"; do
    kill "$pid" 2>/dev/null || true
  done
  echo "Drone logs left in: $LOG_DIR"
}
trap cleanup EXIT INT TERM

echo "==> Building (debug)…"
cargo build --bin gcs --bin main

echo "==> Launching $NUM_DRONES drones (logs in $LOG_DIR)…"
for id in $(seq 1 "$NUM_DRONES"); do
  cargo run --quiet --bin main -- "$id" >"$LOG_DIR/drone-$id.log" 2>&1 &
  DRONE_PIDS+=("$!")
  echo "    drone $id  ->  PID ${DRONE_PIDS[-1]}"
  sleep 0.3
done

cat <<EOF

----------------------------------------------------------------------
 Demo ready.  In the GCS window that opens:
   1. DRAG on the map to select a search area.
   2. Press ENTER (or click Start). Drones self-divide the area and sweep.
   3. Watch tiles turn GREEN as each drone finishes.

 To demo failover, in ANOTHER terminal kill one drone, e.g.:
       kill ${DRONE_PIDS[0]}
   A neighbouring drone adopts the dead one's tile and covers it —
   the others keep the tiles they already finished.

 Press q in the GCS to quit (this also stops the drones).
----------------------------------------------------------------------

EOF

sleep 1
echo "==> Starting GCS…"
cargo run --quiet --bin gcs
