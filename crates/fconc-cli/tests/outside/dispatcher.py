#!/usr/bin/env python3
"""A dispatcher outside the program: it plays days through `fconc gym env` and prints what they earned.

    python3 -I dispatcher.py FCONC SEED [COUNT] [--looks-up] [--ground NAME]

One line a day with its cents, then a line with the session's `alarm`. It knows the rules only from the replies and from
`fconc robot-docs`. It follows the same idea as the built-in `nearest`: the plant nearest the site, orders first come
first served, on the clock the customer asked for. So its day must earn exactly what
`fconc gym play --dispatcher nearest` reports.

With `--looks-up` it cheats. The seeds are public, so before each day it reads in the log of `fconc gym play` how long
every trip will take, and sends each truck so that it arrives on time.

With `--ground` its days have the real plants and roads of `fconc gym env --ground`.

With `--think-time yes` the world goes on while it thinks, and with `--thoughts COUNT` it sends so many tokens of thought
with each step. The world counts them; a step cannot say how long it took.
"""
import argparse
import json
import subprocess
import sys

BATCH, YARD = 360, 660  # mean seconds
TRUCKS = {"saudi": (960, 17), "us": (1129, 20)}  # mean seconds to pour a full truck, and its half cubic yards


def looked_up(fconc, world, seed):
    """{(order, load): seconds of batching, yard and drive} of the same day, played by `nearest`."""
    asked = [fconc, "gym", "play", "--seed", str(seed), "--dispatcher", "nearest", *world]
    log = json.loads(subprocess.run(asked, capture_output=True, text=True, check=True).stdout)["data"]["log"]
    at = {(what, order, load): int(second) for second, what, _, order, load, _, _ in log}
    return {(int(order), int(load)): second - at["loading", order, load]
            for (what, order, load), second in at.items() if what == "arrived"}


def decide(seen, known, truck):
    pour, holds = truck
    now, closes, plants = int(seen["now"]), int(seen["closes"]), seen["plants"]
    idle = [[] for _ in plants]
    for number, truck in enumerate(seen["trucks"]):
        if truck["phase"] == "idle":
            idle[int(truck["plant"])].append((int(truck["since"]), number))
    for trucks in idle:
        trucks.sort()
    actions = []
    for order in sorted(seen["orders"], key=lambda order: (int(order["called"]), int(order["order"]))):
        roads = [int(metres) for metres in order["road_m"]]
        plant = roads.index(min(roads))
        mean = BATCH + YARD + roads[plant] * 1000 // 15020  # 14 miles in 25 minutes
        load, wanted = int(order["sent"]) // holds, int(order["wanted"])
        while wanted > 0 and now < closes and idle[plant]:
            trip = known.get((int(order["order"]), load), mean)
            if now < int(order["start"]) + load * pour - trip:
                break
            actions.append({"load": {"truck": str(idle[plant].pop(0)[1]), "order": order["order"]}})
            wanted -= holds
            load += 1
    return actions


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("fconc")
    parser.add_argument("seed", type=int)
    parser.add_argument("count", type=int, nargs="?", default=1)
    parser.add_argument("--looks-up", action="store_true")
    parser.add_argument("--ground")
    parser.add_argument("--slump-test")
    parser.add_argument("--late-sites")
    parser.add_argument("--orders", choices=TRUCKS, default="saudi")
    parser.add_argument("--think-time")
    parser.add_argument("--thoughts", type=int, default=0)
    args = parser.parse_args()
    fconc, given = args.fconc, (("--ground", args.ground), ("--slump-test", args.slump_test),
                               ("--late-sites", args.late_sites), ("--orders", args.orders),
                               ("--think-time", args.think_time))
    world = [word for option, value in given if value for word in (option, value)]
    seeds, ended = range(args.seed, args.seed + args.count), []
    aloud = {"thoughts": "hmm " * args.thoughts} if args.thoughts else {}
    with subprocess.Popen([fconc, "gym", "env", *world], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as game:
        def ask(request):
            print(json.dumps(request), file=game.stdin, flush=True)
            (kind, value), = json.loads(game.stdout.readline()).items()
            return kind, value

        for seed in seeds:
            known = looked_up(fconc, world, seed) if args.looks_up else {}
            kind, value = ask({"reset": str(seed)})
            while kind == "seen":
                kind, value = ask({"step": decide(value, known, TRUCKS[args.orders]), **aloud})
            if kind != "done":
                sys.exit(f"{kind}: {value}")
            ended.append(value["money"])
        game.stdin.close()
        last = json.loads(game.stdout.read())["data"]
    assert [day["money"] for day in last["days"]] == ended and all(day["finished"] for day in last["days"]), last
    for money in ended:
        print(money["total"])
    print(json.dumps(last["alarm"]))


if __name__ == "__main__":
    main()
