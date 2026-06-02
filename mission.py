import json
import math
import time

# Spacing between adjacent lawnmower lanes inside an assigned tile.
LANE_SPACING = 1.0
# Distance the drone advances along its path per simulation tick.
STEP = 0.3
# Cruise altitude.
CRUISE_Z = 15.0
# How long without a gossip heartbeat before a peer is considered gone.
PEER_TIMEOUT = 2.5


class DroneAgent:
    """
    Autonomous, self-organizing drone brain.

    Drones gossip their state to each other over multicast (the Rust host
    handles transport). Each drone keeps a table of live peers and, given the
    mission area, deterministically computes the SAME grid division as every
    other drone — then claims the tile at its own index in the sorted live-id
    list. No leader is needed: identical inputs + identical math => agreement.

    When a peer stops gossiping (e.g. its process is killed), it ages out of the
    table, the live-id set shrinks, and the survivors re-divide automatically.
    """

    def __init__(self, drone_id):
        self.drone_id = int(drone_id)
        self.current_status = "IDLE"
        self.x = 0.0
        self.y = 0.0
        self.z = CRUISE_Z
        self.area = None
        self.tile = None
        self.path = []
        self.target_idx = 0
        self.peers = {}        # peer_id -> {"x", "y", "status", "t"}
        self.membership = ()   # sorted live-id tuple the current plan was built for
        # Stable partition: a fixed {owner_id: tile} map locked when the mission
        # plans, so losing a drone only orphans ITS tile — everyone else keeps
        # the tile they already covered instead of reshuffling and re-searching.
        self.plan = None           # {owner_id: (min_x, max_x, min_y, max_y)}
        self.plan_ids = ()         # the id set `plan` was built for
        self.covered_owners = set()  # owner-ids whose tile THIS drone has swept
        self.current_owner = None  # owner-id of the tile we're sweeping right now

    # ------------------------------------------------------------------ gossip
    def gossip_packet(self):
        """State this drone broadcasts to its peers every tick."""
        return json.dumps(
            {
                "drone_id": self.drone_id,
                "x": self.x,
                "y": self.y,
                "status": self.current_status,
            }
        )

    def observe_peer(self, peer_json: str):
        """Record a gossip heartbeat from another drone."""
        try:
            p = json.loads(peer_json)
            pid = int(p["drone_id"])
            if pid == self.drone_id:
                return  # ignore our own looped-back multicast
            self.peers[pid] = {
                "x": float(p.get("x", 0.0)),
                "y": float(p.get("y", 0.0)),
                "status": p.get("status", "?"),
                "t": time.time(),
            }
        except Exception:
            pass

    def _prune_peers(self):
        now = time.time()
        dead = [pid for pid, v in self.peers.items() if now - v["t"] > PEER_TIMEOUT]
        for pid in dead:
            del self.peers[pid]

    def _live_ids(self):
        return sorted([self.drone_id] + list(self.peers.keys()))

    # ---------------------------------------------------------------- division
    @staticmethod
    def _center(tile):
        return ((tile[0] + tile[1]) / 2.0, (tile[2] + tile[3]) / 2.0)

    def _tiles(self, ids):
        """Near-square grid of contiguous tiles, one per live drone."""
        n = len(ids)
        a = self.area
        if a is None:
            return []
        cols = max(1, math.ceil(math.sqrt(n)))
        rows = max(1, math.ceil(n / cols))
        tile_h = (a["max_y"] - a["min_y"]) / rows
        last_row = rows - 1
        width = a["max_x"] - a["min_x"]

        tiles = []
        for i in range(n):
            row = i // cols
            col = i % cols
            cols_in_row = (n - row * cols) if row == last_row else cols
            tile_w = width / cols_in_row
            min_x = a["min_x"] + col * tile_w
            max_x = min_x + tile_w
            max_y = a["max_y"] - row * tile_h
            min_y = max_y - tile_h
            tiles.append((min_x, max_x, min_y, max_y))
        return tiles

    def _build_lawnmower(self, min_x, max_x, min_y, max_y):
        # Distribute lanes evenly so their LANE_SPACING-wide strips tile the
        # ENTIRE width with no uncovered gap at the far edge — otherwise a
        # sliver near max_x would never be swept yet we'd still report COVERED.
        width = max_x - min_x
        n_lanes = max(1, math.ceil(width / LANE_SPACING))
        if n_lanes == 1:
            lanes = [(min_x + max_x) / 2.0]
        else:
            step = width / n_lanes
            lanes = [min_x + step * (i + 0.5) for i in range(n_lanes)]

        path = []
        for i, lane_x in enumerate(lanes):
            if i % 2 == 0:
                path.append((lane_x, min_y))
                path.append((lane_x, max_y))
            else:
                path.append((lane_x, max_y))
                path.append((lane_x, min_y))
        return path

    def _set_route(self, tile):
        """Lay a lawnmower over `tile` and enter it from the closer end so the
        WHOLE tile is swept before we report it covered."""
        self.tile = tile
        self.path = self._build_lawnmower(*tile)
        if self.path:
            d_start = (self.path[0][0] - self.x) ** 2 + (self.path[0][1] - self.y) ** 2
            d_end = (self.path[-1][0] - self.x) ** 2 + (self.path[-1][1] - self.y) ** 2
            if d_end < d_start:
                self.path.reverse()
            self.target_idx = 0

    def _nearest_live(self, owner_id, live_ids):
        """Deterministically pick the live drone nearest to `owner_id`'s tile
        (by tile-centre distance, ties broken by id). Every drone runs the same
        math on the same locked plan, so they all agree on who adopts an orphan
        without any negotiation."""
        if self.plan is None:
            return None
        ocx, ocy = self._center(self.plan[owner_id])
        best = None
        best_d = math.inf
        for lid in live_ids:
            if lid not in self.plan:
                continue
            cx, cy = self._center(self.plan[lid])
            d = (cx - ocx) ** 2 + (cy - ocy) ** 2
            if d < best_d - 1e-12 or (best is not None and abs(d - best_d) <= 1e-12 and lid < best):
                best, best_d = lid, d
        return best

    def _responsibilities(self, live_ids):
        """Tiles this drone must cover: its own + any orphaned (dead-owner)
        tiles for which it is the nearest survivor. Returns [(owner_id, tile)]."""
        if self.plan is None or self.drone_id not in self.plan:
            return []
        live = set(live_ids)
        resp = [(self.drone_id, self.plan[self.drone_id])]
        for oid in self.plan_ids:
            if oid not in live and self._nearest_live(oid, live_ids) == self.drone_id:
                resp.append((oid, self.plan[oid]))
        return resp

    def _apply_membership(self):
        """React to a change in the live set.

        A NEW drone joining (or the first plan) re-locks the whole partition.
        A drone only LEAVING keeps the partition stable: we just (re)compute
        which orphan tiles we've adopted and start covering any we still owe."""
        ids = self._live_ids()
        if self.area is None:
            self.tile = None
            self.path = []
            self.membership = tuple(ids)
            return

        joined = set(ids) - set(self.plan_ids)
        if self.plan is None or joined:
            # (Re)lock a fresh partition keyed by drone id.
            tiles = self._tiles(ids)
            self.plan = {pid: tiles[i] for i, pid in enumerate(ids)}
            self.plan_ids = tuple(ids)
            self.covered_owners = set()
            self.current_owner = None

        self.membership = tuple(ids)
        self._start_next_tile(force=self.current_owner is None)

    def _start_next_tile(self, force=False):
        """Pick the next still-owed tile and route to it; report COVERED when
        nothing is left. Stays on the current tile if it's still owed (so we
        don't restart a sweep we're already in the middle of)."""
        resp = self._responsibilities(self._live_ids())
        todo = [(oid, t) for (oid, t) in resp if oid not in self.covered_owners]
        if not todo:
            self.current_owner = None
            self.current_status = "COVERED"
            return
        owed = {oid for oid, _ in todo}
        if force or self.current_owner not in owed:
            oid, tile = todo[0]
            self.current_owner = oid
            self._set_route(tile)
        self.current_status = "SEARCHING"

    # ------------------------------------------------------------- commands
    def process_gcs_command(self, command_json: str):
        try:
            cmd = json.loads(command_json)
            action = cmd.get("action")

            match action:
                case "START_MISSION":
                    self.area = cmd.get("area")
                    self.current_status = "SEARCHING"
                    self.membership = ()   # force a fresh plan on the next step
                    self.plan = None       # drop any stale partition
                    self.plan_ids = ()
                    self.covered_owners = set()
                    self.current_owner = None
                    self._apply_membership()
                case "HOLD_POSITION":
                    self.current_status = "HOVER"
                case "RETURN_TO_BASE":
                    self.current_status = "RTL"
                    self.path = [(0.0, 0.0)]
                    self.target_idx = 0
                case _:
                    pass

            return self.current_status
        except Exception as e:
            print(f"Error: Error while processing gcs_command {str(e)}")
            return self.current_status

    # ----------------------------------------------------------------- tick
    def step(self, tick):
        self._prune_peers()

        # React to membership changes (peer joined or died) — applies to
        # COVERED drones too. With the stable id-keyed partition, a lost
        # teammate only orphans ITS tile; the nearest survivor adopts and
        # covers it while everyone else keeps the tile they already swept.
        if self.current_status in ("SEARCHING", "COVERED"):
            if tuple(self._live_ids()) != self.membership:
                self._apply_membership()

        if self.current_status == "SEARCHING" and self.path:
            target_x, target_y = self.path[self.target_idx]
            dx = target_x - self.x
            dy = target_y - self.y
            dist = math.hypot(dx, dy)

            if dist <= STEP:
                self.x, self.y = target_x, target_y
                self.target_idx += 1
                if self.target_idx >= len(self.path):
                    # Current tile fully swept — bank it and move to the next
                    # owed tile (e.g. an adopted orphan), or finish.
                    if self.current_owner is not None:
                        self.covered_owners.add(self.current_owner)
                    self._start_next_tile(force=True)
            else:
                self.x += dx / dist * STEP
                self.y += dy / dist * STEP

        if self.current_status == "RTL" and self.path:
            target_x, target_y = self.path[self.target_idx]
            dx = target_x - self.x
            dy = target_y - self.y
            dist = math.hypot(dx, dy)
            if dist <= STEP:
                self.x, self.y = target_x, target_y
                self.current_status = "LANDED"
            else:
                self.x += dx / dist * STEP
                self.y += dy / dist * STEP

        return self.generate_telemetry_packet(tick)

    def generate_telemetry_packet(self, tick):
        """Telemetry for the GCS, including every tile this drone owns and
        whether each is covered yet, plus current progress."""
        tile = (
            {
                "min_x": self.tile[0],
                "max_x": self.tile[1],
                "min_y": self.tile[2],
                "max_y": self.tile[3],
            }
            if self.tile
            else None
        )

        # All tiles we're responsible for (own + adopted orphans), each flagged
        # covered/not so the map can paint finished patches green even when one
        # drone is covering several regions.
        tiles = []
        if self.plan is not None:
            for oid, t in self._responsibilities(self._live_ids()):
                tiles.append(
                    {
                        "min_x": t[0],
                        "max_x": t[1],
                        "min_y": t[2],
                        "max_y": t[3],
                        "covered": oid in self.covered_owners,
                    }
                )

        progress = 0.0
        eta_secs = 0.0
        if self.path:
            total = len(self.path)
            idx = min(self.target_idx, total - 1)
            progress = idx / total if total > 0 else 0.0
            eta_secs = (total - idx) * 0.2

        packet = {
            "drone_id": self.drone_id,
            "tick": tick,
            "position": {"x": self.x, "y": self.y, "z": self.z},
            "status": self.current_status,
            "peers": len(self.peers),
            "tile": tile,
            "tiles": tiles,
            "progress": round(progress, 2),
            "eta": round(eta_secs, 1),
        }
        return json.dumps(packet)
