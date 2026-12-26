#!/usr/bin/env python3
"""Plays days of archive/twin/fleet/days.csv again, with the other engine (plan §44.43, BD-130).

    python3 tools/twin/fleet_days.py COUNT    play COUNT of its rows, drawn at random, and compare them

The file holds the same simulated days with fewer and with more trucks. `crates/fconc-world/examples/fleet_days.rs`
writes it and says what its columns mean. This program works a row out with `crates/fconc-world/reference/day.py`, a
second engine in Python, so slowly that the whole file would take it many hours.
"""

import csv
import io
import multiprocessing
from pathlib import Path
import random
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "crates/fconc-world/reference"))
import day as world  # noqa: E402

DAYS = ROOT / "archive/twin/fleet/days.csv"
COLUMNS = ("dispatcher", "busy", "trucks", "seed", "cents", "crew_cents", "joint_cents", "paid_s", "road_s",
           "half_yards", "loads")
DISPATCHERS = {"punctual": world.punctual, "nearest": world.nearest, "rolling": world.rolling}
SEEDS = range(201, 401)
BUSY = 12, 20, 35, 50, 70, 85, 100, 115, 130, 150, 175, 200, 240
FEW = 85, 100  # `rolling` plays only these: it is there to show what planning does
PARTS = 60, 70, 80, 90, 100, 110, 125, 145, 170  # percent of the middle fleet
SHIFT = 8 * 3600  # a driver who comes is paid for this long at least


def middle(busy):
    """About the best fleet with `punctual`, in hundredths of a truck, so that the fleets that are tried lie on both
    sides of it. Three plants need some trucks however quiet the day is."""
    return 800 + 27 * busy


def fleets(busy):
    return sorted({(middle(busy) * part + 5000) // 10000 for part in PARTS})


def row(key):
    """One day: the cents that it earns before trucks and drivers are paid; how many of them waiting crews and cold
    joints took away, which are the costs that are only assumed; how long the drivers are paid and how long the trucks
    are out; what was poured, and how many loads."""
    dispatcher, busy, trucks, seed = key
    day = world.Day(seed, us=True, late=True, busy=busy, trucks=trucks)
    log = world.play(day, DISPATCHERS[dispatcher]).log
    money = world.score(day, log)
    cents = sum(value for name, value in money.items() if name not in ("trucks", "overtime"))
    since = {number: at for number, _, at in day.trucks}
    until, began, refused = dict(since), {}, set()
    road = poured = loads = 0
    for at, what, truck, _order, _load, _plant, volume in log:
        if what == "loading":
            began[truck], loads = at, loads + 1
        elif what == "poured":
            poured += volume
        elif what == "refused":
            refused.add(truck)
        elif what == "disposed" or what == "back" and truck not in refused:
            refused.discard(truck)  # a truck with refused concrete is empty only once that is disposed of
            until[truck], road = at, road + at - began[truck]
    paid = sum(max(SHIFT, until[truck] - at) for truck, at in since.items())
    return (dispatcher, busy, trucks, seed, cents, -money["crew waiting"], -money["cold joints"], paid, road, poured,
            loads)


def keys():
    return [(dispatcher, busy, trucks, seed) for dispatcher in DISPATCHERS
            for busy in (FEW if dispatcher == "rolling" else BUSY) for trucks in fleets(busy) for seed in SEEDS]


def read(raw):
    rows = csv.reader(io.StringIO(raw))
    if tuple(next(rows)) != COLUMNS:
        raise SystemExit(f"{DAYS}: other columns than {COLUMNS}")
    return [(row[0], *map(int, row[1:])) for row in rows]


def main(args):
    if len(args) != 1 or not args[0].isdigit():
        raise SystemExit(__doc__)
    rows = read(DAYS.read_text(encoding="utf-8"))
    if [r[:4] for r in rows] != keys():
        raise SystemExit("the file does not hold the days that this program knows")
    asked = random.sample(rows, int(args[0]))
    with multiprocessing.Pool(4) as pool:
        for old, new in zip(asked, pool.imap(row, [r[:4] for r in asked])):
            if new != old:
                raise SystemExit(f"{old[:4]}: played again it gives {new[4:]}, the file has {old[4:]}")
    print(f"{len(asked)} of {len(rows)} days played again: equal")


if __name__ == "__main__":
    main(sys.argv[1:])
