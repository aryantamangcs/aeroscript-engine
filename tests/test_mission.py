"""
Behavioural tests for the autonomous drone brain (`mission.py`).

These lock in the coordination guarantees the project demos:

  * a drone sweeps its ENTIRE tile before reporting COVERED (no premature done),
  * the lawnmower tiles the full tile width with no uncovered edge sliver,
  * all drones independently agree on the same area partition,
  * losing a drone is self-healing: only the nearest survivor adopts the dead
    drone's tile, everyone else keeps the tile they already covered (no
    full-swarm reshuffle / re-search),
  * telemetry reports every owned tile with a correct `covered` flag.

Runs under pytest (`pytest -q`) OR standalone without pytest installed:
`python3 tests/test_mission.py`.
"""

import json
import math
import os
import sys

# Make `mission.py` (at the repo root) importable whether run via pytest or
# directly as a script.
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

import mission  # noqa: E402
from mission import DroneAgent  # noqa: E402

AREA = {"min_x": -6.0, "max_x": 6.0, "min_y": -4.0, "max_y": 4.0}


# --------------------------------------------------------------------------- #
# Simulation helpers — drive a swarm of in-process DroneAgents deterministically
# --------------------------------------------------------------------------- #
def make_swarm(ids, area):
    """Spawn drones at the origin and hand them all the same mission area."""
    str_ids = [str(i) for i in ids]
    ds = {sid: DroneAgent(sid) for sid in str_ids}
    for d in ds.values():
        d.x, d.y = 0.0, 0.0
        d.process_gcs_command(json.dumps({"action": "START_MISSION", "area": area}))
    return ds


def gossip_round(ds):
    """Every live drone broadcasts its state; all others observe it."""
    packets = {i: d.gossip_packet() for i, d in ds.items()}
    for i, d in ds.items():
        for j, pkt in packets.items():
            if i != j:
                d.observe_peer(pkt)


def all_covered(ds):
    return bool(ds) and all(d.current_status == "COVERED" for d in ds.values())


def run_until(ds, predicate, max_ticks=80000):
    """Step the swarm (with gossip) until `predicate(ds)` or we run out of ticks."""
    t = 0
    while t < max_ticks and not predicate(ds):
        gossip_round(ds)
        for d in ds.values():
            d.step(t)
        t += 1
    return t


def kill(ds, victim):
    """Remove a drone AND age it out of every survivor's peer table, mimicking
    the real gossip timeout (PEER_TIMEOUT seconds) elapsing in wall-clock time —
    which the fast in-process loop would otherwise never reach."""
    del ds[victim]
    for d in ds.values():
        if victim in d.peers:
            d.peers[victim]["t"] -= mission.PEER_TIMEOUT + 5.0


def covered_regions(ds):
    """All tiles currently marked covered by some live drone."""
    regions = []
    for d in ds.values():
        for owner_id, tile in d._responsibilities(d._live_ids()):
            if owner_id in d.covered_owners:
                regions.append(tile)
    return regions


def has_gap(regions, area, nx=60, ny=40):
    """True if any sampled point in `area` is not inside some covered region."""
    xs = [area["min_x"] + (area["max_x"] - area["min_x"]) * k / nx for k in range(nx + 1)]
    ys = [area["min_y"] + (area["max_y"] - area["min_y"]) * k / ny for k in range(ny + 1)]
    eps = 1e-6
    for px in xs:
        for py in ys:
            if not any(
                r[0] - eps <= px <= r[1] + eps and r[2] - eps <= py <= r[3] + eps
                for r in regions
            ):
                return True
    return False


# --------------------------------------------------------------------------- #
# Tests
# --------------------------------------------------------------------------- #
def test_single_drone_sweeps_whole_tile_before_covered():
    """A lone drone must traverse its full lawnmower, not flip to COVERED on
    arrival at the tile."""
    d = DroneAgent("1")
    d.x, d.y = 0.0, 0.0
    d.process_gcs_command(
        json.dumps({"action": "START_MISSION", "area": {"min_x": 3, "max_x": 8.5, "min_y": 1, "max_y": 4}})
    )
    t = 0
    while d.current_status == "SEARCHING" and t < 5000:
        d.step(t)
        t += 1
    assert d.current_status == "COVERED"
    assert t > 30, "covered far too fast — the sweep was skipped"


def test_drone_resuming_from_far_end_still_covers_fully():
    """Starting next to the far end of the route must reverse and sweep all of
    it, not finish in a couple of ticks."""
    d = DroneAgent("1")
    area = {"min_x": 3, "max_x": 8.5, "min_y": 1, "max_y": 4}
    d.x, d.y = 8.0, 1.0  # right next to the un-reversed route's last waypoint
    d.process_gcs_command(json.dumps({"action": "START_MISSION", "area": area}))
    t = 0
    while d.current_status == "SEARCHING" and t < 5000:
        d.step(t)
        t += 1
    assert d.current_status == "COVERED"
    assert t > 30


def test_lawnmower_tiles_full_width_no_edge_gap():
    """Lane strips must tile the entire tile width even when it isn't a clean
    multiple of LANE_SPACING."""
    d = DroneAgent("1")
    min_x, max_x = 0.0, 2.5  # not a multiple of LANE_SPACING (1.0)
    path = d._build_lawnmower(min_x, max_x, 0.0, 2.0)
    lanes = sorted({x for x, _ in path})
    n = math.ceil((max_x - min_x) / mission.LANE_SPACING)
    step = (max_x - min_x) / n
    assert len(lanes) == n
    # First/last lane centres sit half a strip in from each edge -> full coverage.
    assert abs(lanes[0] - (min_x + step / 2)) < 1e-9
    assert abs(lanes[-1] - (max_x - step / 2)) < 1e-9


def test_all_drones_agree_on_partition():
    """Decentralised division: every drone must lock the identical {id: tile}
    plan from the same inputs."""
    ds = make_swarm([1, 2, 3, 4], AREA)
    run_until(ds, all_covered)
    plans = [
        {k: tuple(round(float(v), 6) for v in t) for k, t in d.plan.items()} for d in ds.values()
    ]
    assert all(p == plans[0] for p in plans)


def test_four_drones_each_cover_own_tile():
    ds = make_swarm([1, 2, 3, 4], AREA)
    run_until(ds, all_covered)
    assert all_covered(ds)
    assert not has_gap(covered_regions(ds), AREA)
    for d in ds.values():
        # each finished drone owns exactly its own tile, marked covered
        assert d.covered_owners == {d.drone_id}


def test_kill_middle_drone_only_neighbor_resumes():
    """The regression that motivated the stable partition: killing a NON-last
    drone must NOT make finished drones re-search from scratch."""
    ds = make_swarm([1, 2, 3, 4], AREA)
    run_until(ds, all_covered)
    original = {i: d.plan[i] for i, d in ds.items()}

    kill(ds, "2")

    resumed = set()
    t = 0
    while t < 80000:
        gossip_round(ds)
        for d in ds.values():
            before = d.current_status
            d.step(t)
            if before == "COVERED" and d.current_status == "SEARCHING":
                resumed.add(d.drone_id)
        t += 1
        if all_covered(ds) and t > 50:
            break

    assert all_covered(ds), "swarm never re-converged after the kill"
    assert len(resumed) == 1, f"expected exactly one adopter, got {sorted(resumed)}"
    # survivors keep their own already-covered tiles unchanged
    for i, d in ds.items():
        assert d.plan[i] == original[i]
    # the killed drone's region is fully picked up
    assert not has_gap(covered_regions(ds), AREA)


def test_three_done_one_killed_no_full_reset():
    """3 finished + 1 still working, then kill the worker: survivors must not
    all restart."""
    ds = make_swarm([1, 2, 3, 4], AREA)
    # run until at least 3 are covered
    run_until(ds, lambda d: sum(x.current_status == "COVERED" for x in d.values()) >= 3)
    still_working = [i for i, d in ds.items() if d.current_status != "COVERED"]
    victim = still_working[0] if still_working else "4"
    covered_before = {i for i, d in ds.items() if d.current_status == "COVERED"}

    kill(ds, victim)

    resumed = set()
    t = 0
    while t < 80000:
        gossip_round(ds)
        for d in ds.values():
            before = d.current_status
            d.step(t)
            if before == "COVERED" and d.current_status == "SEARCHING":
                resumed.add(d.drone_id)
        t += 1
        if all_covered(ds) and t > 50:
            break

    assert all_covered(ds)
    # at most one already-finished drone should have had to resume
    assert len(resumed & covered_before) <= 1
    assert not has_gap(covered_regions(ds), AREA)


def test_two_drones_one_dies_survivor_covers_all():
    small = {"min_x": -4.0, "max_x": 4.0, "min_y": -2.0, "max_y": 2.0}
    ds = make_swarm([1, 2], small)
    run_until(ds, all_covered)
    kill(ds, "2")
    t = 0
    while t < 40000:
        gossip_round(ds)
        for d in ds.values():
            d.step(t)
        t += 1
        if all_covered(ds) and t > 50:
            break
    assert all_covered(ds)
    assert not has_gap(covered_regions(ds), small)


def test_telemetry_reports_owned_tiles_with_covered_flags():
    ds = make_swarm([1, 2, 3, 4], AREA)
    run_until(ds, all_covered)

    pkt = json.loads(ds["1"].generate_telemetry_packet(1))
    assert pkt["status"] == "COVERED"
    assert len(pkt["tiles"]) == 1
    assert pkt["tiles"][0]["covered"] is True

    kill(ds, "2")
    t = 0
    while t < 80000:
        gossip_round(ds)
        for d in ds.values():
            d.step(t)
        t += 1
        if all_covered(ds) and t > 50:
            break

    adopters = [d for d in ds.values() if len(d.covered_owners) > 1]
    assert len(adopters) == 1
    pkt = json.loads(adopters[0].generate_telemetry_packet(1))
    assert len(pkt["tiles"]) == 2
    assert all(t["covered"] for t in pkt["tiles"])


# --------------------------------------------------------------------------- #
# Standalone runner (works without pytest installed)
# --------------------------------------------------------------------------- #
if __name__ == "__main__":
    tests = sorted(
        (name, obj)
        for name, obj in globals().items()
        if name.startswith("test_") and callable(obj)
    )
    failures = 0
    for name, fn in tests:
        try:
            fn()
            print(f"  PASS  {name}")
        except Exception as exc:  # noqa: BLE001
            failures += 1
            print(f"  FAIL  {name}: {exc}")
    print(f"\n{len(tests) - failures}/{len(tests)} passed")
    sys.exit(1 if failures else 0)
