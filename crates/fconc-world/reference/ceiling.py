#!/usr/bin/env python3
"""A ceiling on what any dispatcher can expect to earn on one day: the reference for `fconc-world`'s `ceiling` module
(plan §44.21, BD-108).

    python3 -I ceiling.py days FIRST COUNT     a line a day: SEED CEILING, then PROFIT LUCK for nearest and for rolling

CEILING and LUCK are in twelfths of a cent, because half a second of a truck costs 13/12 cents. PROFIT is in cents.

Why it is a ceiling. When a load is sent, nobody knows how long its batch, yard, drives, pour and wash will take. Each time
is drawn for that load alone, with a known mean. `luck` is what the drawn times cost beyond their means, so for a dispatcher
that knows no draw in advance it is 0 on average. Profit plus luck is the profit with every drawn time at its mean, and that
is at most `ceiling` on every day, for every dispatcher:

- a load earns its margin only if it is poured, and an order is poured in full loads and at most one part load;
- its truck needs at least the mean times with the nearest plant both ways, for waiting only adds to them;
- a load that would lose money is better left out, for the charge for concrete not delivered;
- of an order that is cancelled, only those loads pay whose pour could begin before that, each full pour taking at least
  the shortest time that can be drawn. This uses the hour of the cancellation, which no dispatcher knows;
- overtime, an idle crew, cold joints, dumped concrete, the queue at a plant and the number of trucks cost nothing here.

So the mean profit of an honest dispatcher is at most the mean ceiling. The ceiling need not be reachable.
"""

import multiprocessing
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import day as world  # noqa: E402

TWELFTHS = 12  # of a cent
PER_HALF_SECOND = world.TRUCK_CENTS_H * TWELFTHS // (2 * world.HOUR)
PHASES = (("loading", "loaded", "batch"), ("loaded", "left", "yard"), ("left", "arrived", "out"),
          ("pouring", "poured", "pour"), ("poured", "washed", "wash"), ("returning", "back", "back"))


def ends(leg, mean):
    """The shortest and the longest time that can be drawn; every whole second between them is equally likely."""
    spread = world.SPREAD[leg]
    return mean * (1_000_000 - spread) // 1_000_000, mean * (1_000_000 + spread) // 1_000_000


def ceiling(day):
    total = 0
    for order in day.orders:
        near = [min(sum(ends(leg, mean(plant, order.site))) for plant in day.plants)
                for leg, mean in (("out", world.out_mean), ("back", world.back_mean))]
        trip = sum(near) + sum(sum(ends(leg, mean)) for leg, mean in
                               (("batch", world.BATCH), ("yard", world.YARD), ("wash", world.WASH)))

        def gain(volume):
            """A load's margin less its truck. The score rounds a truck's cost down, by less than a cent a load."""
            margin = volume * (world.PRICE - world.MATERIAL) // 2 + 1
            return TWELFTHS * margin - PER_HALF_SECOND * (trip + sum(ends("pour", world.pour_mean(volume))))

        full, part = divmod(order.volume, world.CAPACITY)
        short = world.SHORT // 2 * TWELFTHS
        if order.cancelled is not None:
            short = 0
            before = order.cancelled - order.start
            full = min(full, 0 if before < 0 else 1 + before // ends("pour", world.pour_mean(world.CAPACITY))[0])
            part = 0 if before < 0 else part
        total += full * max(gain(world.CAPACITY), -short * world.CAPACITY)
        if part:
            total += max(gain(part), -short * part)
    return total


def luck(day, log):
    """What the drawn times of every truck cost beyond their means."""
    began, total = {}, 0
    orders = {o.booking: o for o in day.orders}
    start, stop = {a: leg for a, _, leg in PHASES}, {b: leg for _, b, leg in PHASES}
    for at, what, truck, order, _, plant, volume in log:
        if truck is None:
            continue
        leg = stop.get(what)
        if what == "refused" and (truck, "yard") in began:
            leg = "yard"  # the order was cancelled, which the truck learns when its whole time in the yard is over
        if leg is not None:
            since, mean = began.pop((truck, leg))
            total += PER_HALF_SECOND * (2 * (at - since) - sum(ends(leg, mean)))
        leg = start.get(what)
        if leg == "out":
            mean = world.out_mean(day.plants[plant], orders[order].site)
        elif leg == "back":
            mean = world.back_mean(day.plants[plant], orders[order].site)
        elif leg == "pour":
            mean = world.pour_mean(volume)
        elif leg is not None:
            mean = {"batch": world.BATCH, "yard": world.YARD, "wash": world.WASH}[leg]
        if leg is not None:
            began[truck, leg] = at, mean
    return total


def one(seed):
    day = world.Day(seed)
    row = [seed, ceiling(day)]
    for policy in world.POLICIES.values():
        log = world.play(day, policy).log
        row += [sum(world.score(day, log).values()), luck(day, log)]
    return " ".join(map(str, row))


def main(args):
    first, count = int(args[1]), int(args[2])
    with multiprocessing.Pool(3) as pool:
        for row in pool.imap(one, range(first, first + count)):
            print(row, flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
