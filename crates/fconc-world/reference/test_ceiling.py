#!/usr/bin/env python3
"""The ceiling against dispatchers made to break it (plan §44.21, BD-108).

    python3 -I test_ceiling.py
"""

import multiprocessing
import pathlib
import random
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import ceiling as model  # noqa: E402
import day as world  # noqa: E402

DAYS = range(1, 5)


def careless(seed):
    """Sends trucks anywhere at any time, and home by any plant: far trips, long queues, refused and part loads."""
    rng = random.Random(seed)
    haste = rng.choice((0.02, 0.1, 0.5))

    def rule(game):
        actions, left = [], {b: game.wanted(s) for b, s in game.sites.items()}
        for n, t in game.trucks.items():
            if t.phase == "leaving" and rng.random() < 0.9:
                actions.append(("return", n, rng.randrange(len(game.day.plants))))
            open_orders = [b for b, v in left.items() if v > 0]
            if t.phase == "idle" and open_orders and game.now < world.CLOSES and rng.random() < haste:
                b = rng.choice(open_orders)
                left[b] -= world.CAPACITY
                actions.append(("load", n, b))
        return actions
    return rule


def foreseeing(game):
    """Knows every time that will be drawn, and picks for each load the plant and the second that suit the drawn trip."""
    day, actions = game.day, []
    idle = {}
    for t in game.trucks.values():
        if t.phase == "idle":
            idle.setdefault(t.plant, []).append(t.number)
    for b, s in sorted(game.sites.items()):
        left, load, at = game.wanted(s), s.loads, s.order.start + s.sent // world.CAPACITY * world.POUR
        if s.order.cancelled is not None:
            continue  # it knows that too
        while left > 0:
            trips = []
            for p, plant in enumerate(day.plants):
                trip = sum(world.around(world.draw(day.seed, leg, b, load), mean, world.SPREAD[leg]) for leg, mean in
                           (("batch", world.BATCH), ("yard", world.YARD), ("out", world.out_mean(plant, s.order.site))))
                if idle.get(p):
                    trips.append((trip, p))
            if not trips or game.now >= world.CLOSES:
                break
            trip, p = min(trips)
            if game.now < at - trip - world.SWEEP:
                break
            actions.append(("load", idle[p].pop(0), b))
            left, load, at = left - world.CAPACITY, load + 1, at + world.POUR
    return actions


def outcome(seed, policy):
    day = world.Day(seed)
    log = world.play(day, policy).log
    return day, log, sum(world.score(day, log).values()), model.luck(day, log)


def room(seed):
    """[(what the ceiling leaves, refused loads, part loads poured)] of each dispatcher on one day."""
    rows = []
    for policy in (world.nearest, world.rolling, foreseeing, careless(seed), careless(-seed)):
        day, log, profit, luck = outcome(seed, policy)
        rows.append((model.ceiling(day) - model.TWELFTHS * profit - luck, sum(e[1] == "refused" for e in log),
                     sum(e[1] == "poured" and e[6] < world.CAPACITY for e in log)))
    return rows


def never_waits(volume, site, seed):
    """A day with one order, whose loads all arrive in the second when the one before is poured."""
    day = world.Day(seed)
    day.stops, day.orders = [], [world.Order(0, site, volume, 9 * world.HOUR, world.OPENS, None)]
    home = min(range(len(day.plants)), key=lambda p: world.road(day.plants[p], site))
    drawn = lambda leg, load, mean: world.around(world.draw(seed, leg, 0, load), mean, world.SPREAD[leg])
    due, sends = 9 * world.HOUR, []
    for load in range(-(-volume // world.CAPACITY)):
        sends.append(due - drawn("batch", load, world.BATCH) - drawn("yard", load, world.YARD)
                     - drawn("out", load, world.out_mean(day.plants[home], site)))
        due += drawn("pour", load, world.pour_mean(min(world.CAPACITY, volume - load * world.CAPACITY)))
    game = world.Game(day)
    for at in sends:
        game._later(at, "sweep", 0)
    while game.seen() is not None:
        idle = [n for n, t in game.trucks.items() if t.phase == "idle" and t.plant == home]
        game.act([("load", idle[0], 0)] if game.now in sends else [])
    return sends, day, game.log


class EveryDay(unittest.TestCase):
    def test_no_dispatcher_ends_a_day_above_the_ceiling(self):
        with multiprocessing.get_context("fork").Pool(3) as pool:
            days = pool.map(room, DAYS, chunksize=1)
        self.assertGreaterEqual(min(left for day in days for left, _, _ in day), 0)
        self.assertGreater(sum(refused for day in days for _, refused, _ in day), 100)
        self.assertGreater(sum(part for day in days for _, _, part in day), 50)


class Reached(unittest.TestCase):
    def test_a_day_without_any_waiting_lands_on_it_to_the_cent(self):
        found = 0
        for seed in range(12):
            loads = 4
            sends, day, log = never_waits(3 * world.CAPACITY + 9, (-9000, 4000), seed)
            if sends != sorted(sends) or min(b - a for a, b in zip(sends, sends[1:])) < 2 * world.BATCH:
                continue  # two loads would change places or meet in the bay
            found += 1
            left = model.ceiling(day) - model.TWELFTHS * sum(world.score(day, log).values()) - model.luck(day, log)
            self.assertTrue(0 <= left <= model.TWELFTHS * loads, (seed, left))
        self.assertGreater(found, 3)

    def test_an_order_worth_less_than_its_trip_is_left_out(self):
        """Half a yard of concrete far away: the ceiling is the charge for not delivering it."""
        day = world.Day(1)
        day.orders = [world.Order(0, (34000, 34000), 1, 9 * world.HOUR, world.OPENS, None)]
        self.assertEqual(model.ceiling(day), -model.TWELFTHS * world.SHORT // 2)

    def test_a_cancelled_order_pays_only_for_pours_that_could_begin(self):
        site, start = (-9000, 4000), 9 * world.HOUR

        def of(cancelled, volume=20 * world.CAPACITY + 5):
            day = world.Day(1)
            day.orders = [world.Order(0, site, volume, start, world.OPENS, cancelled)]
            return model.ceiling(day)
        one = of(None, world.CAPACITY)
        part = of(None, 5)
        self.assertEqual(of(start - 1), 0)
        self.assertEqual(of(start), one + part)
        shortest = model.ends("pour", world.POUR)[0]
        self.assertEqual(of(start + shortest - 1), one + part)
        self.assertEqual(of(start + shortest), 2 * one + part)


class Luck(unittest.TestCase):
    def test_it_is_the_drawn_times_less_their_means(self):
        """By the draws themselves and not by the log, for loads that were poured."""
        day, log, _, luck = outcome(2, world.nearest)
        plants, total, sites = {}, 0, {o.booking: o.site for o in day.orders}

        def add(leg, order, load, mean):
            spent = world.around(world.draw(day.seed, leg, order, load), mean, world.SPREAD[leg])
            low, high = model.ends(leg, mean)
            self.assertTrue(low <= spent <= high)
            return model.PER_HALF_SECOND * (2 * spent - low - high)

        for _, what, truck, order, load, plant, volume in log:
            if what == "loading":
                plants[truck] = plant
                total += add("batch", order, load, world.BATCH) + add("yard", order, load, world.YARD)
            elif what == "left":
                total += add("out", order, load, world.out_mean(day.plants[plants[truck]], sites[order]))
            elif what == "pouring":
                total += add("pour", order, load, world.pour_mean(volume))
            elif what == "poured":
                total += add("wash", order, load, world.WASH)
            elif what == "returning":
                total += add("back", order, load, world.back_mean(day.plants[plant], sites[order]))
        self.assertEqual(total, luck)


if __name__ == "__main__":
    unittest.main()
