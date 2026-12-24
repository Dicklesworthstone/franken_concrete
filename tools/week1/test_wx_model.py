#!/usr/bin/env python3
"""Tests of the rule that forecasts cement from the weather. Run with python3 -I; none uses the network.

The data are the committed snapshot of the first registration: USGS's first prints and NOAA's weather. `Again`
calculates the same forecasts a second time from the module's description, all months at once and with another solver.
It shares no function with the module.
"""

import calendar
import datetime as dt
import functools
import json
import math
from pathlib import Path
import random
import statistics
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import wx_model as m
import wx_preledger as wx

BOOK = json.loads(wx.msha.stored_bytes(
    next(r for r in wx.rows_of(wx.pl.MANIFEST) if r["sha256"] == wx.ts.FIRST_SNAPSHOT), wx.pl.ROOT))


@functools.lru_cache(maxsize=2)
def panel(lane):
    return wx.load_snapshot(wx.ts.FIRST_SNAPSHOT)[1][lane]


class Again:
    """The rule once more, from the raw snapshot, for one target."""

    def __init__(self, lane, year, number):
        self.first = self.serial(*map(int, BOOK["months"][0].split("-")))
        self.weather_first = self.serial(*map(int, BOOK["weather_months"][0].split("-")))
        self.changes = {s: {self.first + i: v / 1e6 for i, v in enumerate(p) if v is not None}
                        for s, p in BOOK["changes"][lane].items()}
        self.t = self.serial(year, number)
        end = dt.date(year, number, calendar.monthrange(year, number)[1]) + dt.timedelta(days=45)
        seen = [k for k, day in BOOK["reports"].items() if dt.date.fromisoformat(day) < end]
        self.reports = sorted(self.serial(*map(int, k.split("-"))) for k in seen)
        self.reports = [r for r in self.reports if r < self.t]
        self.last = self.reports[-1]

    @staticmethod
    def serial(year, number):
        return year * 12 + number - 1

    @functools.cached_property
    def states(self):
        return {s: self.of_row(s.split(":")[1]) for s in self.changes}

    @staticmethod
    def of_row(label):
        if label in ("U.S. total", "Total shipments"):
            return list(BOOK["rain"])
        if label == "District of Columbia":
            return ["Maryland"]
        return [s for s in BOOK["rain"] if s in [x.removeprefix("and ").strip() for part in label.split(",")
                                                 for x in part.split(" and ")]]

    @functools.lru_cache(maxsize=None)
    def met(self, series, t):
        """(working days, Saturdays, rain, cold) of the month `t` for a series."""
        work, saturdays = wx.calendar.days(f"{t // 12}-{t % 12 + 1:02}")
        where = self.states[series]
        sums = [sum(BOOK[k][s][t - self.weather_first] for s in where) / 1000 / len(where) if where else 0
                for k in ("rain", "cold")]
        return len(work), len(saturdays), *sums

    @functools.lru_cache(maxsize=None)
    def on_year(self, series, t):
        return [a - b for a, b in zip(self.met(series, t), self.met(series, t - 12))]

    @staticmethod
    def clip(v):
        return min(1, max(-1, v))

    @functools.lru_cache(maxsize=None)
    def near(self, series, start, end):
        path = self.changes[series]
        some = [self.clip(path[u]) for u in range(start, end + 1) if u in path]
        return statistics.fmean(some) if some else None

    @functools.lru_cache(maxsize=None)
    def nation(self, start, end):
        return statistics.fmean(v for s in self.changes if (v := self.near(s, start, end)) is not None)

    @functools.lru_cache(maxsize=None)
    def spreads(self, last):
        got = {}
        for s, path in self.changes.items():
            some = [self.clip(path[u]) for u in range(last - 59, last + 1) if u in path]
            if len(some) >= 12:
                got[s] = statistics.pstdev(some)
        usual = statistics.median(got.values())
        return {s: max(0.03, got.get(s, usual)) for s in self.changes}

    def looks(self, series, t, last):
        """The 23 numbers that the rule looks at, or None."""
        path = self.changes[series]
        if t - 12 not in path or any(self.near(series, last - n + 1, last) is None for n in (3, 12)):
            return None
        row = self.on_year(series, t) + self.on_year(series, t - 12)
        row += [self.clip(path[t - 12]), self.near(series, t - 15, min(t - 9, last)), 1]
        for n in (3, 12):
            past = [self.on_year(series, u) for u in range(last - n + 1, last + 1)]
            row += [self.near(series, last - n + 1, last), self.nation(last - n + 1, last)]
            row += [statistics.fmean(column) for column in zip(*past)]
        return row

    def forecast(self):
        age = self.t - self.last
        start = min(min(p) for p in self.changes.values()) + 24 + age
        rows = []  # (month, series, looks, outcome), both divided by the series' spread
        for u in range(start, self.last + 1):
            spread = self.spreads(u - age)
            for s in sorted(self.changes):
                looks = self.looks(s, u, u - age) if u in self.changes[s] else None
                if looks is not None:
                    rows.append((u, s, [x / spread[s] for x in looks], self.clip(self.changes[s][u]) / spread[s]))
        columns = list(zip(*(r[2] for r in rows)))
        size = [math.sqrt(sum(x * x for x in c) / len(rows)) + 1e-9 for c in columns]
        unit = [[x / k for x in c] for c, k in zip(columns, size)]
        ys = [r[3] for r in rows]
        square = [[sum(map(float.__mul__, a, b)) + (20 if i == j else 0) if j <= i else 0
                   for j, b in enumerate(unit)] for i, a in enumerate(unit)]
        slopes = self.cholesky(square, [sum(map(float.__mul__, a, ys)) for a in unit])
        slopes = [v / k for v, k in zip(slopes, size)]
        said = lambda looks: sum(a * b for a, b in zip(slopes, looks))
        recent = sorted({r[0] for r in rows})[-48:]
        misses = [(r[1], r[3] - said(r[2])) for r in rows if r[0] >= recent[0]]
        common = statistics.fmean(v * v for _, v in misses)
        width = {}
        for s in self.changes:
            own = [v * v for who, v in misses if who == s]
            width[s] = math.sqrt((sum(own) + 12 * common) / (len(own) + 12))
        ordered = sorted(v / width[s] for s, v in misses)
        levels = [ordered[math.ceil(len(ordered) * q / 10) - 1] for q in (1, 5, 9)]
        spread, out = self.spreads(self.last), {}
        for s in self.changes:
            looks = self.looks(s, self.t, self.last)
            if looks is not None:
                out[s] = [said(looks) + spread[s] * width[s] * z for z in levels]
        return out

    @staticmethod
    def cholesky(square, right):
        """Solves L Lᵀ x = right; `square` holds the lower half."""
        n = len(right)
        low = [[0.0] * n for _ in range(n)]
        for i in range(n):
            for j in range(i + 1):
                left = square[i][j] - sum(low[i][k] * low[j][k] for k in range(j))
                low[i][j] = math.sqrt(left) if i == j else left / low[j][j]
        y = []
        for i in range(n):
            y.append((right[i] - sum(low[i][k] * y[k] for k in range(i))) / low[i][i])
        x = [0.0] * n
        for i in range(n - 1, -1, -1):
            x[i] = (y[i] - sum(low[k][i] * x[k] for k in range(i + 1, n))) / low[i][i]
        return x

    def reference(self):
        out = {}
        for s, path in self.changes.items():
            past = sorted(path[r] for r in self.reports[-36:] if r in path)
            if len(past) >= 24:
                out[s] = [past[math.ceil(len(past) * q / 10) - 1] for q in (1, 5, 9)]
        return out


class SameByAnotherRoute(unittest.TestCase):
    def check(self, lane, year, number):
        t, again = m.index(f"{year}-{number:02}"), Again(lane, year, number)
        self.assertEqual(panel(lane).newest(t), again.last)
        for got, want in ((panel(lane).forecast(t), again.forecast()), (panel(lane).reference(t), again.reference())):
            self.assertEqual(set(got), set(want))
            self.assertGreater(len(got), 30)
            for s in want:
                for a, b in zip(got[s], want[s], strict=True):
                    self.assertAlmostEqual(a, b, places=9, msg=s)

    def test_the_first_registration_of_both_lanes(self):
        for lane in wx.BASE:
            self.check(lane, 2026, 11)

    def test_a_month_with_news_two_months_old(self):
        self.check("RL-CON-02-WX", 2015, 2)

    def test_the_month_weight(self):
        lane, t = "RL-CON-02-WX", m.index("2026-11")
        scores = {}
        for u in range(t - 60, panel(lane).newest(t) + 1):
            a = Again(lane, u // 12, u % 12 + 1)
            each = [sum(max(q * (a.changes[s][u] - v), (q - 1) * (a.changes[s][u] - v)) for q, v in
                        zip((.1, .5, .9), levels)) for s, levels in a.reference().items() if u in a.changes[s]]
            if each:
                scores[u] = statistics.fmean(each)
        same = [v for u, v in scores.items() if u % 12 == t % 12]
        self.assertAlmostEqual(panel(lane).month_weight(t), statistics.fmean(scores.values()) / statistics.fmean(same),
                               places=12)


class NoForesight(unittest.TestCase):
    def test_what_comes_after_the_cutoff_changes_nothing(self):
        lane, rng = "RL-CON-02-WX", random.Random(5)
        p, t = panel(lane), m.index("2012-08")
        last = p.newest(t)
        self.assertEqual((m.name(last), m.cutoff(t)), ("2012-07", dt.date(2012, 10, 15)))
        later = {s: {u: v + (rng.uniform(-3, 3) if u > last else 0) for u, v in path.items()}
                 for s, path in p.changes.items()}
        storms = {u: w if u <= t else (w[0] + 3, w[1], *({s: 9 * v + 1 for s, v in k.items()} for k in w[2:]))
                  for u, w in p.weather.items()}
        # Every later report is gone too, whatever it said about older months.
        blind = m.Panel(later, {at: day for at, day in p.saved.items() if at <= last}, storms)
        want = p.forecast(t)
        self.assertEqual(blind.forecast(t), want)
        self.assertEqual((blind.reference(t), blind.month_weight(t)), (p.reference(t), p.month_weight(t)))
        # The newest report and the month's own weather do matter.
        newest = {s: {u: v + (.2 if u == last else 0) for u, v in path.items()} for s, path in p.changes.items()}
        self.assertNotEqual(m.Panel(newest, blind.saved, storms).forecast(t), want)
        wet = {**storms, t: (*storms[t][:2], {s: v + 5000 for s, v in storms[t][2].items()}, storms[t][3])}
        soaked = m.Panel(later, blind.saved, wet).forecast(t)
        # 50 mm more rain on working days than otherwise: less cement in nearly every place.
        less = [s for s in want if soaked[s][1] < want[s][1]]
        self.assertGreater(len(less), .9 * sum(bool(p.where[p.series.index(s)]) for s in want))

    def test_the_order_of_the_targets_does_not_matter(self):
        lane = "RL-CON-01-WX"
        fresh = lambda: wx.read.__wrapped__(wx.msha.stored_bytes(
            next(r for r in wx.rows_of(wx.pl.MANIFEST) if r["sha256"] == wx.ts.FIRST_SNAPSHOT), wx.pl.ROOT))[1][lane]
        early, late = m.index("2009-07"), m.index("2011-05")
        one, other = fresh(), fresh()
        a, b = one.forecast(early), one.forecast(late)
        self.assertEqual((other.forecast(late), other.forecast(early)), (b, a))

    def test_news_that_is_too_old_gives_no_forecast(self):
        p = panel("RL-CON-01-WX")
        t = m.index("2026-11")
        held = m.Panel(p.changes, {at: day for at, day in p.saved.items() if at <= t - 7}, p.weather)
        self.assertEqual((held.newest(t), held.forecast(t), held.reference(t), held.month_weight(t)),
                         (None, {}, {}, None))


class Arithmetic(unittest.TestCase):
    def test_small_things(self):
        self.assertEqual(m.picks(range(1, 37)), [4, 18, 33])
        self.assertEqual(m.picks([5]), [5, 5, 5])
        self.assertAlmostEqual(m.score([0, 1, 2], 3), .1 * 3 + .5 * 2 + .9 * 1)
        self.assertAlmostEqual(m.score([0, 1, 2], -1), .9 * 1 + .5 * 2 + .1 * 3)
        self.assertEqual((m.cutoff(m.index("2026-11")), m.name(m.index("2026-12"))), (dt.date(2027, 1, 14), "2026-12"))
        x = m.solve([[4.0, 1.0], [1.0, 3.0]], [1.0, 2.0])
        self.assertAlmostEqual(x[0], 1 / 11)
        self.assertAlmostEqual(x[1], 7 / 11)

    def test_each_row_gets_the_weather_of_its_states(self):
        states = set(BOOK["rain"])
        self.assertEqual(m.places("Alabama, Kentucky, Tennessee", states), ["Alabama", "Kentucky", "Tennessee"])
        self.assertEqual(m.places("Arizona and New Mexico", states), ["Arizona", "New Mexico"])
        self.assertEqual(m.places("Puerto Rico", states), [])
        self.assertEqual(m.places("District of Columbia", states), ["Maryland"])
        self.assertEqual(len(m.places("U.S. total", states)), 48)
        without = {s.partition(":")[2] for lane in wx.BASE for s, where in zip(panel(lane).series, panel(lane).where)
                   if not where}
        self.assertEqual(without, {"Alaska", "Hawaii", "Puerto Rico"})


if __name__ == "__main__":
    unittest.main()
