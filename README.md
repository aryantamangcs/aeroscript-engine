# AeroScript Engine

A Rust + Python simulation of a **self-organising drone swarm** searching an area,
with a live terminal **Ground Control Station (GCS)**.

The interesting part is that there is **no central planner deciding who covers
what**. The GCS only hands the swarm a search *area* and a *go* signal. The
drones then divide the area among themselves over a peer-to-peer **gossip** bus —
and re-divide automatically when a drone joins or dies. Identical inputs + the
same deterministic math on every drone ⇒ they all agree without a leader.

```
                         ┌──────────────────────────────────────────┐
                         │            GCS  (src/bin/gcs.rs)           │
                         │  ratatui TUI · area select · telemetry     │
                         └───────────────┬───────────────▲───────────┘
        START_MISSION{area} / HOLD       │               │  telemetry (UDP :4000)
        (UDP, unicast to each drone)     ▼               │  {pos,status,tiles[],…}
              ┌──────────────────────────┴───────────────┴───────────┐
              │                                                       │
        ┌─────┴─────┐        ┌───────────┐        ┌───────────┐  ┌────┴──────┐
        │  drone 1  │        │  drone 2  │        │  drone 3  │  │  drone 4  │
        │ main.rs + │        │ main.rs + │        │   …       │  │   …       │
        │ mission.py│        │ mission.py│        │           │  │           │
        └─────┬─────┘        └─────┬─────┘        └─────┬─────┘  └────┬──────┘
              └────────────────────┴───── gossip ───────┴────────────┘
                       multicast 239.255.42.99:5007  {id,x,y,status}
```

`main.rs` is a thin Rust host: it runs the UDP/gossip sockets and, each tick,
calls into `mission.py` (via PyO3) which holds the actual drone brain.

---

## Quick start

> Run everything from the **repo root** — each drone loads `./mission.py` by
> relative path.

The fastest path is the demo launcher (builds, starts N drones, then the GCS):

```bash
./demo.sh 4          # 4 drones (default)
```

…or do it by hand:

**Terminal 1 — GCS**
```bash
cargo run --bin gcs
```

**Terminals 2…N — one drone per terminal**
```bash
cargo run --bin main -- 1
cargo run --bin main -- 2
cargo run --bin main -- 3
```
```
Drone Node 1 online. Gossiping with peers, awaiting mission from GCS...
```

**One process = one drone.** The GCS discovers drones automatically from their
telemetry — no registration step.

---

## Driving the demo

1. **Drag** on the map to select a rectangular search area.
2. Press **Enter** (or click **Start**). The GCS sends every drone the *whole*
   area; the drones self-divide it into a near-square grid — one tile each — and
   begin a **lawnmower (boustrophedon) sweep** of their own tile.
3. Tiles fill with each drone's colour while `SEARCHING`, and turn **green** once
   a tile is fully swept (`COVERED`). When every tile is covered the mission
   auto-stops and the header shows **✓ MISSION COMPLETE**.

### Self-healing failover (the headline)

Kill a drone mid-mission (in another terminal, `kill <pid>` — `demo.sh` prints the
PIDs):

- The survivors notice it stop gossiping (after `PEER_TIMEOUT`) and re-evaluate.
- The dead drone's tile is **adopted by the single nearest surviving drone**,
  which sweeps it and turns it green.
- **Every other drone keeps the tile it already covered** — the partition is
  stable, so there's no full-swarm reshuffle or re-search.

Re-launch the killed drone and the swarm re-partitions to include it again.

### Planner controls
| Input | Action |
|-------|--------|
| Mouse drag in map | Select / reselect the search rectangle |
| Arrow keys | Move the selected area |
| `w` / `a` / `s` / `d` | Resize the selected area |
| `Enter` / click **Start** | Divide & begin sweeps |
| `Enter` / click **Stop** | Halt (broadcasts `HOLD_POSITION`) |
| `r` | Reset the plan |
| `q` | Quit |

---

## How coordination works (under the hood)

1. Every drone gossips its `{id, x, y, status}` to the multicast group each tick
   and keeps a table of live peers (a peer ages out after `PEER_TIMEOUT`).
2. On `START_MISSION`, each drone deterministically computes the **same** grid
   division of the area for the current live-id set and **locks it as a stable
   `{drone_id → tile}` map**. It claims the tile for its own id.
3. It flies a lawnmower sweep over **only its tile**, reporting `progress`, and
   flips to `COVERED` once the whole tile is swept.
4. On a **membership change**:
   - **A drone joins** → the partition is re-locked for the new, larger set.
   - **A drone dies** → the partition stays put; its tile becomes an *orphan* and
     is adopted by the nearest live drone (by tile-centre distance, ties broken
     by id — every drone computes the same answer, so no negotiation is needed).
     A drone can then own and report **multiple tiles**.

This is what keeps a single failure from rippling into a swarm-wide restart.

---

## Protocol reference

All transport is UDP on loopback.

| Link | Address | Direction | Payload |
|------|---------|-----------|---------|
| Telemetry | `127.0.0.1:4000` | drone → GCS | telemetry packet (below) |
| Commands | drone's ephemeral port | GCS → drone | command packet (below) |
| Gossip | multicast `239.255.42.99:5007` | drone ↔ drone | `{drone_id, x, y, status}` |

**Command (GCS → drone)**
```json
{ "action": "START_MISSION", "area": {"min_x":-5,"max_x":5,"min_y":-3,"max_y":3} }
{ "action": "HOLD_POSITION" }
{ "action": "RETURN_TO_BASE" }
```

**Telemetry (drone → GCS)**
```json
{
  "drone_id": 1, "tick": 42,
  "position": {"x": 1.3, "y": -0.7, "z": 15.0},
  "status": "SEARCHING",
  "peers": 3,
  "tile":  {"min_x":-5,"max_x":0,"min_y":0,"max_y":3},
  "tiles": [ {"min_x":-5,"max_x":0,"min_y":0,"max_y":3, "covered": false} ],
  "progress": 0.42, "eta": 6.4
}
```
`tiles` lists **every** tile the drone owns (its own plus any adopted from a dead
teammate), each with a `covered` flag — that's what lets the map paint a finished
patch green even while the same drone is still sweeping another tile.

**Drone statuses:** `IDLE → SEARCHING → COVERED`; `HOVER` (on stop), `RTL` /
`LANDED` (return-to-base).

---

## Testing

Behavioural tests for the coordination logic live in `tests/test_mission.py` and
lock in: full-sweep-before-COVERED, no lawnmower edge gaps, partition agreement
across drones, single-neighbour failover (no reshuffle), and the telemetry
`covered` flags.

```bash
pytest -q                  # if pytest is installed
python3 tests/test_mission.py   # standalone runner, no pytest required
```

---

## Prerequisites
- Rust toolchain (edition 2024)
- Python 3.x (PyO3 executes `mission.py`)

If you have several Pythons installed, pin one:
```bash
PYO3_PYTHON=python3 cargo run --bin main -- 1
```

---

## Project layout
| Path | Role |
|------|------|
| `src/bin/gcs.rs` | Ground control station — ratatui TUI, telemetry, commands |
| `src/bin/main.rs` | Drone host — sockets + PyO3 bridge into `mission.py` |
| `mission.py` | The drone brain: gossip, self-division, lawnmower, failover |
| `tests/test_mission.py` | Behavioural test suite |
| `demo.sh` | Launches the GCS + N drones for the failover demo |

### Roadmap / not yet wired
The `src/` library modules (`membership`, `gossip`, `allocator`,
`failure_detector`, `node`, …) and the `python/` packages (`dashboard`,
`visualizer`, `orchestration`, `analytics`) are **early scaffolding for a future
native distributed runtime**. They are **not used by the running demo** above —
the live system is `gcs.rs` + `main.rs` + `mission.py`. They're kept in-tree as a
design sketch for migrating the coordination logic into Rust.

---

## Troubleshooting
- **Python headers missing** (build error): install `python3-dev` (Debian/Ubuntu)
  or set `PYO3_PYTHON`.
- **Port 4000 already in use**: change `127.0.0.1:4000` in both `src/bin/gcs.rs`
  and `src/bin/main.rs`.
- **Drones don't appear in the GCS**: ensure they're launched from the repo root
  (so `./mission.py` resolves) and that loopback multicast isn't blocked.
