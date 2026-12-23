#!/usr/bin/env python3
"""An alarm for a dispatcher that knows draws in advance: the reference for `fconc-world`'s `alarm` module (plan
§44.21, use 3; BD-108).

    python3 -I alarm.py days FIRST COUNT     a line a day: SEED, then the stake after it for nearest and for rolling

A stake starts at `START` and is bet once for each load sent and once for each pour begun. Every bet is on times that
nobody can know yet, and is fixed by what the event log shows up to that second:

- **the trip.** Was this load sent earlier than the dispatcher's loads so far, measured against the second at which the
  site can take it on mean times? Then bet that its batch, yard and drive will be slow; if later, that they will be
  fast. A dispatcher that knows the trip sends slow loads early.
- **the pour.** Is the next truck expected later than usual after this pour's mean end? Then bet that the pour will be
  slow. A dispatcher that knows the pours spaces its trucks by them.

A bet of `lean` on an outcome `slow`, each from -1 to 1, multiplies the stake by 1 + share x lean x slow. The drawn times
do not depend on anything that happened before their truck was sent or their pour began, and `slow` is 0 on average. So
the stake of a dispatcher that knows no draw does not grow on average, whatever it does, and with a chance of at most 1
in 100 it ever reaches 100 times the start (Ville's inequality). This holds because the bets are settled in the order
in which their times began, and no bet looks at anything later. Rounding only ever takes from the stake.

`share` follows what earlier bets would have won, so an honest dispatcher's stake is not eaten up and a cheat's grows
fast. The alarm sees foresight that shows in the timing of loads. It does not see one that is used in another way.
"""

import multiprocessing
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import ceiling as model  # noqa: E402
import day as world  # noqa: E402

START = 10**12
LIMIT = 100 * START  # the alarm: at most 1 honest dispatcher in 100 ever gets here
MOST = 10**24  # the stake is cut off here, which only takes from it and keeps every product below 2**127
UNIT = 10**6  # leans, gains and shares are millionths
FULL = 600  # seconds away from the usual for a lean of 1
CAUTION = 10  # bets of weight 1 that the share starts with, so that it begins small


def cut(value, most=UNIT):
    return max(-most, min(most, value))


class Alarm:
    """The stake, carried from day to day. `won` and `size` add up lean x slow and its square, in millionths."""

    def __init__(self):
        self.stake, self.won, self.size = START, 0, 0

    def bet(self, lean, slow, most):
        """`slow` of at most `most`, both in half seconds."""
        share = cut(max(0, self.won) * UNIT // (CAUTION * UNIT + self.size), UNIT // 2)
        gain = cut(lean * slow // most)  # rounded down, against the stake
        self.stake = min(MOST, self.stake * (UNIT * UNIT + share * gain) // (UNIT * UNIT))
        self.won += gain
        self.size += gain * gain // UNIT


def bets(day, log):
    """[(lean, slow, the most it could be)] of one day, in the order in which the times began."""
    orders = {o.booking: o for o in day.orders}
    state = {}  # truck: (phase, since, plant, order, volume) while it is on its way to a site or there
    pouring, found, usual, out = {}, {}, {"trip": {}, "pour": {}}, []

    def trip(plant, order):
        return world.BATCH + world.YARD + world.out_mean(day.plants[plant], orders[order].site)

    def arrives(truck, now):
        """When a truck will reach its site on mean times, never before now."""
        phase, since, plant, order, _ = state[truck]
        out = world.out_mean(day.plants[plant], orders[order].site)
        if phase == "sent":
            return now + world.BATCH + world.YARD + out
        left = {"loading": world.BATCH + world.YARD + out, "loaded": world.YARD + out, "left": out}
        return now if phase == "arrived" else max(now, since + left[phase])

    def lean(kind, order, value):
        """How far `value` is from the mean of the order's earlier ones, or of all earlier ones."""
        seen = usual[kind]
        count, total = seen.get(order) or seen.get(None) or (0, 0)
        for key in (order, None):
            n, s = seen.get(key, (0, 0))
            seen[key] = n + 1, s + value
        return cut((value * count - total) * UNIT // (FULL * count)) if count else 0

    for at, what, truck, order, load, plant, volume in log:
        if truck is None:
            continue
        key = order, load
        if what == "sent":
            on_the_way = sorted((arrives(t, at), t) for t, s in state.items() if s[3] == order)
            free = max(at, orders[order].start)
            if order in pouring:
                since, poured = pouring[order]
                free = max(free, since + world.pour_mean(poured))
            for reaches, other in on_the_way:
                free = max(free, reaches) + world.pour_mean(state[other][4])
            found[key] = [lean("trip", order, free - at - trip(plant, order)), 0, plant]
            out.append(("trip", key))
            state[truck] = "sent", at, plant, order, volume
        elif what in ("loading", "loaded", "left", "arrived"):
            legs = {"loaded": "batch", "left": "yard", "arrived": "out"}
            if what in legs:
                spent, leg = at - state[truck][1], legs[what]
                mean = {"batch": world.BATCH, "yard": world.YARD}.get(leg)
                if mean is None:
                    mean = world.out_mean(day.plants[state[truck][2]], orders[order].site)
                found[key][1] += 2 * spent - sum(model.ends(leg, mean))
            state[truck] = what, at, state[truck][2], order, volume
        elif what in ("refused", "unsent"):
            if what == "refused" and state[truck][0] == "loaded":  # cancelled while it was in the yard
                found[key][1] += 2 * (at - state[truck][1]) - sum(model.ends("yard", world.YARD))
            del state[truck]
        elif what == "pouring":
            del state[truck]
            pouring[order] = at, volume
            coming = [arrives(t, at) for t, s in state.items() if s[3] == order]
            mean = world.pour_mean(volume)
            found["pour", key] = [lean("pour", order, min(coming) - at - mean) if coming else 0, 0, volume]
            out.append(("pour", key))
        elif what == "poured":
            since, _ = pouring.pop(order)
            found["pour", key][1] = 2 * (at - since) - sum(model.ends("pour", world.pour_mean(volume)))

    def width(leg, mean):
        low, high = model.ends(leg, mean)
        return high - low

    rows = []
    for kind, key in out:
        if kind == "trip":
            leaning, slow, plant = found[key]
            most = sum(width(leg, mean) for leg, mean in (
                ("batch", world.BATCH), ("yard", world.YARD),
                ("out", world.out_mean(day.plants[plant], orders[key[0]].site))))
        else:
            leaning, slow, volume = found["pour", key]
            most = width("pour", world.pour_mean(volume))
        rows.append((leaning, slow, most))
    return rows


def one(seed):
    day = world.Day(seed)
    return seed, [bets(day, world.play(day, policy).log) for policy in world.POLICIES.values()]


def main(args):
    first, count = int(args[1]), int(args[2])
    alarms = [Alarm() for _ in world.POLICIES]
    with multiprocessing.Pool(3) as pool:
        for seed, days in pool.imap(one, range(first, first + count)):
            for alarm, rows in zip(alarms, days):
                for row in rows:
                    alarm.bet(*row)
            print(seed, *(alarm.stake for alarm in alarms), flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
