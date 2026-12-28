#!/usr/bin/env python3
"""Tests of crates/fconc-world/reference/mill_bill.py, which `fconc mill bill` is held to (plan §44.56, BD-143)."""

from fractions import Fraction
from functools import lru_cache
import importlib.util
import json
from pathlib import Path
import random
import unittest

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("mill_bill", ROOT / "crates/fconc-world/reference/mill_bill.py")
x = importlib.util.module_from_spec(spec)
spec.loader.exec_module(x)
np = x.np
needs_numpy = unittest.skipIf(np is None, "the reference works with numpy")

EXAMPLE = json.loads((ROOT / "fixtures/mill/bill.json").read_text(encoding="utf-8"))
ANSWERS = json.loads(x.ANSWERS.read_text(encoding="utf-8"))


def exact(mill, hours, prices, fees, rule):
    """What the hours cost on average, as a fraction: each breakdown and each length of a repair by itself, and without
    a rule the cheaper of running and standing in every state."""

    @lru_cache(maxsize=None)
    def rest(h, silo, on, paid, down):
        if h == len(hours):
            return Fraction(-(silo * min(prices) // 100))
        period, month = hours[h]
        if h and hours[h - 1][1] != month:
            paid = 0

        def stands(down):
            left = silo - mill.share
            return Fraction(max(-left, 0) * mill.lost, 100) + rest(h + 1, max(left, 0), 0, paid, down)

        if down:
            return stands(down - 1)
        if silo + 100 - mill.share > mill.high:
            return stands(0)

        def runs():
            cost = prices[period] + (0 if on else mill.start) + (0 if paid >> period & 1 else fees[period])
            good = cost + rest(h + 1, silo + 100 - mill.share, 1, paid | 1 << period, 0)
            broken = sum(stands(length - 1) for length in range(1, mill.length + 1)) / mill.length
            return (good * (mill.gap - 1) + broken) / mill.gap

        if rule is None:
            return min(runs(), stands(0))
        return runs() if rule(period, on, silo) else stands(0)

    return rest(0, mill.high // 2 // mill.unit * mill.unit, 0, 0, 0)


def drawn(mill, hours, prices, fees, runs, plays, seed):
    """The same hours with luck drawn at random, many at once: the mean cost and its standard error."""
    rng = np.random.default_rng(seed)
    silo, cost = np.full(plays, mill.high // 2 // mill.unit * mill.unit), np.zeros(plays)
    on, paid, down = (np.zeros(plays, dtype=np.int64) for _ in range(3))
    for h, (period, month) in enumerate(hours):
        if h and hours[h - 1][1] != month:
            paid[:] = 0
        want = (down == 0) & runs[h][paid, on, silo // mill.unit]
        breaks = want & (rng.random(plays) < 1 / mill.gap)
        down = np.where(breaks, rng.integers(1, mill.length + 1, plays), down)
        run = want & ~breaks
        cost += run * (prices[period] + (on == 0) * mill.start + (paid >> period & 1 == 0) * fees[period])
        paid |= run << period
        silo = silo + 100 * run - mill.share
        cost += np.maximum(-silo, 0) * mill.lost / 100
        silo, on, down = np.maximum(silo, 0), run.astype(np.int64), np.maximum(down - 1, 0)
    cost -= silo * min(prices) // 100
    return cost.mean(), cost.std(ddof=1) / plays ** .5


def small(rng):
    """A mill, up to 14 hours, and a tariff in which it pays to think."""
    mill = x.Mill(rng.choice([50, 75, 80]), 1, rng.choice([0, 200]) * x.USD, rng.randint(3, 12), rng.randint(1, 3),
                  rng.choice([500, 5000]) * x.USD)
    count, month, hours = rng.randint(1, 3), 1, []
    for _ in range(rng.randint(6, 14)):
        month += rng.random() < .1
        hours.append((rng.randrange(count), month))
    prices = [rng.randint(0, 900) * x.USD for _ in range(count)]
    return mill, hours, prices, [rng.choice([0, rng.randint(100, 4000)]) * x.USD for _ in range(count)]


class Bill(unittest.TestCase):
    @needs_numpy
    def test_short_spans_cost_what_every_breakdown_by_itself_gives(self):
        rng, crossed, better = random.Random(20261227), 0, 0
        for _ in range(40):
            case = small(rng)
            mill, hours = case[:2]
            crossed += hours[-1][1] > 1
            costs = {}
            for name, rule in (("full", x.until_full(mill)), ("never", x.never_in(mill, 0)), ("best", None)):
                now, _ = x.values(*case, rule)
                found, costs[name] = int(now["cost"][0, 0, mill.high // 2 // mill.unit]), exact(*case, rule)
                # Each hour rounds down once.
                self.assertTrue(0 <= costs[name] - found <= len(hours), (name, found, float(costs[name])))
            self.assertLessEqual(costs["best"], min(costs.values()))
            better += costs["best"] < min(costs["full"], costs["never"])
        self.assertGreater(crossed, 10)
        self.assertGreater(better, 20)

    @needs_numpy
    def test_drawn_luck_comes_to_the_same(self):
        # Three weeks around the end of July on the example's tariff, played 4,000 times.
        _, hours, prices, fees, _ = x.read(EXAMPLE)
        hours = hours[24 * 200:24 * 221]
        self.assertEqual({month for _, month in hours}, {7, 8})
        mill = x.Mill(75, 1, 200 * x.USD, 40, 6, 10_000 * x.USD)
        now, runs = x.values(mill, hours, prices, fees, None)
        mean, error = drawn(mill, hours, prices, fees, runs, 4000, 1)
        found = int(now["cost"][0, 0, mill.high // 2 // mill.unit])
        self.assertLess(error, .005 * found)
        self.assertLess(abs(mean - found), 4 * error, (found, mean, error))

    @needs_numpy
    def test_a_fuller_silo_may_be_a_reason_to_run(self):
        # So no single limit is told, but every range. A mill runs for whole hours, and one that starts an hour later
        # may not have the silo full when the cheap hours end.
        self.assertEqual(x.blocks(np.array([1, 1, 0, 0, 1, 0, 1], dtype=bool)), [(0, 1), (4, 4), (6, 6)])
        self.assertEqual(x.blocks(np.zeros(4, dtype=bool)), [])
        self.assertEqual(x.blocks(np.ones(4, dtype=bool)), [(0, 3)])
        _, hours, prices, fees, _ = x.read(EXAMPLE)
        mill = x.Mill(75, 1, 200 * x.USD, 100, 6, 10_000 * x.USD)
        _, runs = x.values(mill, hours[24 * 170:24 * 215], prices, fees, None)
        found = [len(x.blocks(row)) for chosen in runs for row in chosen[:, 0]]
        self.assertGreater(found.count(1), 6 * found.count(2))
        self.assertGreater(found.count(2), 100)

    def test_the_example_has_the_hours_of_its_tariff(self):
        _, hours, _, fees, fixed = x.read(EXAMPLE)
        self.assertEqual(len(hours), 8760)
        self.assertEqual([sum(period == at for period, _ in hours) for at in range(3)], [1194, 2295, 5271])
        # $8.41, $4.20 and $2.11 a kilowatt for 6,000 of them, and $5.18 whenever the mill runs.
        self.assertEqual([fee // x.USD for fee in fees] + [fixed // x.USD], [50_460, 25_200, 12_660, 31_080])
        at = {day: hours[24 * day:24 * day + 24] for day in range(365)}
        # A Friday in January and the holiday before it, a Thursday in July, and a Sunday.
        self.assertEqual([period for period, _ in at[7]], [2] * 8 + [1] * 9 + [0] * 4 + [2] * 3)
        self.assertEqual({period for period, _ in at[0]} | {period for period, _ in at[9]}, {2})
        self.assertEqual([period for period, _ in at[188]], [2] * 8 + [1] * 4 + [0] * 6 + [1] * 5 + [2])

    @needs_numpy
    def test_a_kept_answer_is_of_this_program(self):
        # The others take a minute each: `python3 crates/fconc-world/reference/mill_bill.py --check` does them all.
        self.assertEqual(x.kept(ANSWERS[2]), ANSWERS[2]["data"])

    def test_no_way_costs_less_than_the_best(self):
        self.assertEqual([row["case"] for row in ANSWERS],
                         ["the example", "the year before", "two periods in a leap year", "four periods"])
        self.assertIsNone(ANSWERS[0]["input"])
        for row in ANSWERS:
            full, never, best = (int(way["total_usd"]) for way in row["data"]["ways"])
            self.assertLessEqual(best, min(full, never))


if __name__ == "__main__":
    unittest.main()
