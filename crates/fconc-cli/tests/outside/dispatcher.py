#!/usr/bin/env python3
"""A dispatcher outside the program: it plays one day through `fconc gym env` and prints the day's cents.

    python3 -I dispatcher.py FCONC SEED

It knows the rules only from the replies and from `fconc robot-docs`. It follows the same idea as the built-in
`nearest`: the plant nearest the site, orders first come first served, on the clock the customer asked for. So its day
must earn exactly what `fconc gym play --dispatcher nearest` reports.
"""
import json
import math
import subprocess
import sys

BATCH, YARD, POUR, HOLDS = 360, 660, 960, 17  # mean seconds, and half cubic yards in a full truck


def road(plant, order):
    """Metres by road: 1.3 times the straight distance."""
    east, north = int(plant["x"]) - int(order["x"]), int(plant["y"]) - int(order["y"])
    return math.isqrt(east * east + north * north) * 130 // 100


def decide(seen):
    now, closes, plants = int(seen["now"]), int(seen["closes"]), seen["plants"]
    idle = [[] for _ in plants]
    for number, truck in enumerate(seen["trucks"]):
        if truck["phase"] == "idle":
            idle[int(truck["plant"])].append((int(truck["since"]), number))
    for trucks in idle:
        trucks.sort()
    actions = []
    for order in sorted(seen["orders"], key=lambda order: (int(order["called"]), int(order["order"]))):
        roads = [road(plant, order) for plant in plants]
        plant = roads.index(min(roads))
        drive = roads[plant] * 1000 // 15020  # 14 miles in 25 minutes
        due = int(order["start"]) + int(order["sent"]) // HOLDS * POUR - BATCH - YARD - drive
        wanted = int(order["wanted"])
        while wanted > 0 and due <= now < closes and idle[plant]:
            actions.append({"load": {"truck": str(idle[plant].pop(0)[1]), "order": order["order"]}})
            wanted -= HOLDS
            due += POUR
    return actions


def main():
    fconc, seed = sys.argv[1:]
    with subprocess.Popen([fconc, "gym", "env"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as game:
        def ask(request):
            print(json.dumps(request), file=game.stdin, flush=True)
            (kind, value), = json.loads(game.stdout.readline()).items()
            return kind, value

        kind, value = ask({"reset": seed})
        while kind == "seen":
            kind, value = ask({"step": decide(value)})
        if kind != "done":
            sys.exit(f"{kind}: {value}")
        game.stdin.close()
        last = json.loads(game.stdout.read())
    day, = last["data"]["days"]
    assert day["finished"] and day["money"] == value["money"], last
    print(value["money"]["total"])


if __name__ == "__main__":
    main()
