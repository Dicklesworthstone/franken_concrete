#!/usr/bin/env python3
"""Tests of the RL-CON-BID-01 forecast tape (plan §33.9, §44.17; BD-106). Run with python3 -I; none uses the network.

The bids are Caltrans's own, from the committed extract. Where a test needs an earlier capture than the real ones, it
says so and plants the time. The forecasts are calculated a second time here, in floating point, from the raw rows and
without the writer's code.
"""

import collections
from fractions import Fraction
import functools
import json
import math
from pathlib import Path
import statistics
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bids_preledger as b
import settle
import tape_due
import witness

pl = b.pl
TAPE = pl.ROOT / "archive/forecasts/rl-con-bid-01.jsonl"
EXTRACT = b.bt.table_rows((b.bt.EXTRACT / "rows.csv").read_text())
CODES = sorted({p["page"][:6] for p in json.loads((b.bt.EXTRACT / "pages.json").read_text())})


def month_of(row):
    return int(row["opened"][6:]) * 12 + int(row["opened"][:2]) - 1


def day_of(row):
    return row["opened"][6:] + "-" + row["opened"][:5]


def doubled(row):
    """The same bid at twice the price."""
    twice = {key: f"${2 * float(row[key][1:]):.2f}" for key in ("unit_price", "total")}
    return {**row, **twice}


def planted(asked, before, first=2020, change=None):
    """(pages, rows) as they would have been had someone asked at `asked` and seen the bids opened before `before`."""
    last = int(asked[:4])
    pages, rows = [], []
    for code in CODES:
        name = f"{code}_{first}-{last}"
        mine = [{**r, "page": name} for r in EXTRACT if r["item"][:6] == code and first <= int(r["opened"][6:])
                and day_of(r) < before]
        rows += [list((change(r) if change else r).values()) for r in mine]
        pages.append({"page": name, "url": "planted", "captured_at": asked, "sha256": "0" * 64,
                      "rows": str(len(mine))})
    return pages, rows


# --- the same forecasts by another route ----------------------------------------------------------------------------


def table(rows):
    """{item: [(month, log of the quantity, price, row)]}."""
    out = collections.defaultdict(list)
    for r in rows:
        if r["unit"] == "CY" and float(r["quantity"]) and r["unit_price"] != "$0.00":
            out[r["item"][:6]].append((month_of(r), math.log(float(r["quantity"])), float(r["unit_price"][1:]), r))
    return out


def again(rows, t, seen=None):
    """{group: {month: outcome}} in floating point. `seen` holds the rows to compare with, by default the same."""
    past, found = table(seen or rows), collections.defaultdict(lambda: collections.defaultdict(list))
    for code, bids in table(rows).items():
        for m, size, price, r in bids:
            if not t - 60 < m <= t:
                continue
            year = [x for x in past[code] if m - 13 <= x[0] <= m - 2]
            year.sort(key=lambda x: (round(abs(x[1] - size), 11), day_of(x[3]), x[3]["contract"], x[2]))
            if len(year) >= 5:
                prices = sorted(x[2] for x in year[:9])
                group = b.bt.chapter(code, r["item"][9:])
                found[group][m].append(math.log(price / prices[(len(prices) - 1) // 2]))
    return {g: {m: sorted(v)[(len(v) - 1) // 2] for m, v in by.items() if len(v) >= 3} for g, by in found.items()}


def ranges(outcomes, t):
    """{(group, protocol): [low, middle, high]}."""
    def drift(m):
        recent = [v for by in outcomes.values() for at, v in by.items() if m - 7 <= at <= m - 2]
        return statistics.mean(recent) / 2 if len(recent) >= 3 else 0

    out = {}
    for group, by in outcomes.items():
        past = sorted(m for m in by if t - 49 <= m <= t - 2)[-19:]
        for protocol, centre in ((b.DRIFT, drift), (b.ZERO, lambda m: 0)):
            if len(past) == 19:
                miss = sorted(abs(by[m] - centre(m)) for m in past)[15]
                out[group, protocol] = [centre(t) - miss, centre(t), centre(t) + miss]
    return out


def loss(quantiles, y):
    return sum(max(q * (y - x), (q - 1) * (y - x)) for q, x in zip((.1, .5, .9), quantiles))


def by_series(rows):
    """{(group, protocol): the registered quantiles}."""
    out = {}
    for row in rows:
        p = row["registration"]
        out[p["series"].removeprefix("Caltrans:"), p["learning_protocol"]] = [q["value"] for q in p["quantiles"]]
    return out


class Same(unittest.TestCase):
    def assert_close(self, got, want):
        self.assertEqual(set(got), set(want))
        for k in want:
            for x, y in zip(got[k], want[k], strict=True):
                self.assertAlmostEqual(float(x), y, places=9, msg=str(k))


class Arithmetic(unittest.TestCase):
    def test_a_price_is_compared_with_the_nine_nearest_jobs_of_the_year(self):
        def bid(yards, price, date="2025-03-04"):
            return {"code": "510053", "group": "structures", "yards": Fraction(yards), "price": Fraction(price),
                    "date": date, "contract": "c"}

        known = [bid(10 * k, 100 * k) for k in range(1, 13)]  # a job of 10k yards cost 100k dollars
        # Nearest to 60 yards by ratio: 60, 70, 50, 80, then 40 and 90, then 100, 110, then 30 and 120 at a factor of
        # 2. The cheaper of these two comes first, so the nine are 30 to 110 yards and the middle price is $700.
        self.assertEqual(b.like(bid(60, 1), known), 700)
        self.assertEqual(b.like(bid(1, 1), known), 500)
        self.assertIsNone(b.like(bid(60, 1), known[:4]))
        self.assertEqual(b.like(bid(60, 1), known[:5]), 300)
        self.assertEqual([b.middle([1]), b.middle([1, 2]), b.middle([1, 2, 3])], [1, 1, 2])
        t = pl.month("2026-02")
        now = [bid(60, price, "2026-02-10") for price in (350, 1400, 1050)]
        got = b.outcome("structures", t, b.by_item(now), b.by_item(known))
        self.assertEqual((got.value, got.price, got.like), (Fraction(3, 2), 1050, 700))
        self.assertIsNone(b.outcome("structures", t, b.by_item(now[:2]), b.by_item(known)))
        self.assertIsNone(b.outcome("pavement", t, b.by_item(now), b.by_item(known)))
        # March 2025 is one of the months t-13 to t-2 from May 2025 to April 2026 only.
        for m, found in (("2025-04", False), ("2025-05", True), ("2026-04", True), ("2026-05", False)):
            some = b.by_item([{**x, "date": f"{m}-10"} for x in now])
            self.assertEqual(b.outcome("structures", pl.month(m), some, b.by_item(known)) is not None, found, m)

    def test_reach_is_the_oldest_month_a_forecast_looks_at(self):
        t, looked = pl.month("2027-01"), []

        class Watch(dict):
            def get(self, key, default=None):
                looked.append(key[1])
                return super().get(key, default)

        opened = b.by_item(b.bt.read_rows(b.bt.EXTRACT)[0])
        first = t - 1 - b.BACK - 1 - b.RECENT
        for group in dict.fromkeys(b.bt.CHAPTERS.values()):
            for m in range(first, first + 3):
                b.outcome(group, m, opened, Watch(opened))
        self.assertEqual(min(looked), t - b.REACH)


class History(unittest.TestCase):
    def test_the_numbers_in_the_scripts_notes(self):
        """1,077 group months since 2004: 79% inside the range, and 1.2% less loss, 1.9 standard errors."""
        known, end, seen = b.by_item(b.bt.read_rows(b.bt.EXTRACT)[0]), pl.month("2026-12"), {}
        for group in dict.fromkeys(b.bt.CHAPTERS.values()):
            got = ((m, b.outcome(group, m, known, known)) for m in range(1999 * 12, end))
            seen[group] = {m: float(b.ln(o.value)) for m, o in got if o}
        losses, inside, point = {b.DRIFT: {}, b.ZERO: {}}, [], []
        for t in range(2004 * 12, end):
            for (group, protocol), quantiles in ranges(seen, t).items():
                y = seen[group].get(t)
                if y is not None:
                    losses[protocol][group, t] = loss(quantiles, y)
                    inside.append(quantiles[0] <= y <= quantiles[2])
                    point.append(loss((0, 0, 0), y))
        drift, zero = losses[b.DRIFT], losses[b.ZERO]
        self.assertEqual(len(zero), 1077)
        self.assertAlmostEqual(statistics.mean(inside), 0.79, places=2)
        self.assertAlmostEqual(1 - statistics.mean(drift.values()) / statistics.mean(zero.values()), 0.012, places=3)
        self.assertAlmostEqual(1 - statistics.mean(zero.values()) / statistics.mean(point), 1 / 3, delta=0.03)
        months = collections.defaultdict(list)
        for k in zero:
            months[k[1]].append(zero[k] - drift[k])
        gains = [statistics.mean(v) for v in months.values()]
        error = statistics.stdev(gains) / math.sqrt(len(gains))
        self.assertAlmostEqual(statistics.mean(gains) / error, 1.9, delta=0.1)


class Life(Same):
    """September 2026, from registration to settlement. The bids are real; the capture times are planted."""

    ASKED, TARGET = "2026-08-20T17:00:00Z", "2026-09"

    @classmethod
    def setUpClass(cls):
        cls.scratch = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.scratch.cleanup)
        root = Path(cls.scratch.name)
        cls.where = {"root": root, "manifest": root / "archive/first-print/MANIFEST.jsonl"}
        cls.where["manifest"].parent.mkdir(parents=True)
        cls.where["manifest"].touch()
        cls.tape = root / "archive/forecasts/rl-con-bid-01.jsonl"
        cls.known = planted(cls.ASKED, "2026-08-07")
        cls.seen = [dict(zip(b.bt.COLUMNS, r)) for r in cls.known[1]]
        cls.input = b.publish(*cls.known, **cls.where, now=lambda: pl.instant("2026-08-20T17:10:00Z"))[0]
        cls.load = staticmethod(functools.partial(b.load_snapshot, **cls.where))
        cls.added = b.append(cls.tape, cls.input, cls.TARGET, lambda: pl.instant("2026-08-20T18:00:00Z"),
                             load=cls.load, day1=False)
        cls.rows = b.read_tape(cls.tape, cls.load)

    def test_the_forecasts_equal_a_second_calculation(self):
        self.assertEqual(self.added, len(self.rows))
        self.assertGreaterEqual(self.added, 10)
        for row in self.rows.values():
            p = row["registration"]
            self.assertEqual((p["information_cutoff"], p["counted"]), ("2026-09-01T00:00:00.000000Z", "Unwitnessed"))
        t = pl.month(self.TARGET)
        self.assert_close(by_series(self.rows.values()), ranges(again(self.seen, t), t))

        def clock():
            return pl.instant("2026-08-21T10:00:00Z")

        # A second run adds nothing, and another input for the same month is refused.
        self.assertEqual(b.append(self.tape, self.input, self.TARGET, clock, load=self.load, day1=False), 0)
        other, _ = b.publish(*planted("2026-08-21T09:00:00Z", "2026-08-01"), **self.where, now=clock)
        with self.assertRaisesRegex(pl.Refusal, "already registered"):
            b.append(self.tape, other, self.TARGET, clock, load=self.load, day1=False)

    def settle(self, now):
        states = {r["sha256"]: ("Witnessed", "2026-08-20T18:01:00Z") for r in self.rows.values()}
        return settle.settle("rl-con-bid-01", self.TARGET, pl.instant(now), forecasts=self.tape.parent,
                             rows=self.rows, states=states, **self.where)

    def test_the_first_capture_after_45_days_settles_the_month(self):
        self.assertEqual(b.readable_from(self.TARGET), pl.instant("2026-11-15T00:00:00Z"))
        self.assertEqual({r["status"] for r in self.settle("2026-11-13T00:00:00Z")[0]}, {"PendingOriginalRelease"})
        # A capture one second too early does not count, and neither does the second one after it.
        for asked, change in (("2026-11-14T23:59:59Z", doubled), ("2026-11-15T00:00:00Z", None),
                              ("2026-11-20T00:00:00Z", doubled)):
            b.publish(*planted(asked, "2026-11-01", change=change), **self.where,
                      now=functools.partial(pl.instant, asked))
        self.assertEqual({r["status"] for r in self.settle("2026-11-14T23:59:59Z")[0]}, {"PendingOriginalRelease"})
        rows, panel = self.settle("2026-12-23T00:00:00Z")
        t = pl.month(self.TARGET)
        want = again([r for r in EXTRACT if month_of(r) == t], t, self.seen)
        registered = {r["series"].removeprefix("Caltrans:"): r for r in rows}
        resolved = {g: r for g, r in registered.items() if r["status"] == "Resolved"}
        self.assertEqual(set(resolved), {g for g in registered if t in want.get(g, {})})
        self.assertGreaterEqual(len(resolved), 1)
        self.assertLessEqual({r["status"] for r in rows}, {"Resolved", "ValueUnavailable"})
        for group, r in resolved.items():
            self.assertAlmostEqual(float(r["outcome"]), want[group][t], places=9)
            [price], [like] = r["printed"]["target"], r["printed"]["base"]
            self.assertAlmostEqual(math.log(float(price) / float(like)), want[group][t], places=9)
            self.assertEqual(r["captured_at"], "2026-11-15T00:00:00.000000Z")
            self.assertGreaterEqual(r["published_at"], "2026-09-01T07:00:00")
        self.assertEqual(len(panel["pairs"]), len(rows))

    def test_a_forecast_ignores_what_came_after_the_month_before_last(self):
        t = pl.month(self.TARGET)
        bids = self.load(self.input)[1][0]

        def forecast(month=None):
            some = [{**x, "price": x["price"] * 3} if pl.month(x["date"][:7]) == month else x for x in bids]
            return b.predictions(b.histories(some, t), t)

        self.assertEqual(forecast(t - 1), forecast())
        self.assertNotEqual(forecast(t - 2), forecast())

    def test_the_capture_must_come_from_the_month_before(self):
        def register(digest, target, recorded):
            return b.registrations(b.LANE, digest, target, pl.instant(recorded), "a" * 64, self.load)

        for target in ("2026-08", "2026-10"):
            with self.assertRaisesRegex(ValueError, "month before the target|unavailable at registration"):
                register(self.input, target, "2026-08-20T18:00:00Z")
        with self.assertRaisesRegex(ValueError, "unavailable"):
            register(self.input, self.TARGET, "2026-08-20T16:59:59Z")
        late = register(self.input, self.TARGET, "2026-09-01T00:00:00Z")
        self.assertEqual({r["registration"]["counted"] for r in late}, {"Late"})
        short, _ = b.publish(*planted(self.ASKED, "2026-08-07", first=2021), **self.where)
        with self.assertRaisesRegex(ValueError, "every year it needs"):
            register(short, self.TARGET, "2026-08-20T18:00:00Z")
        with self.assertRaisesRegex(pl.Refusal, "no RL-CON-BID-01 snapshot"):
            self.load("b" * 64)

    def test_a_changed_snapshot_is_refused(self):
        pages, rows = self.known
        raw = b.encode(pages, rows)
        self.assertEqual(len(b.read(raw)[1]), sum(r[3] == "CY" and r[6] != "$0.00" for r in rows))
        name = pages[0]["page"]
        narrow = {**pages[0], "page": name.replace("2020", "2021"), "rows": "0"}
        for why, some_pages, some_rows in (
                ("every page", pages, rows[1:]),
                ("out of place", pages, rows + rows[:1]),
                ("every page", pages[1:], rows),
                ("same years", [narrow, *pages[1:]], [r for r in rows if r[0] != name]),
                ("is not", pages, [[*rows[0][:6], "$1.00", *rows[0][7:]], *rows[1:]])):
            with self.assertRaisesRegex((ValueError, b.bt.Refusal), why):
                b.read(b.encode(some_pages, some_rows))
        with self.assertRaisesRegex(ValueError, "canonical"):
            b.read(raw.replace(b",\n", b", \n", 1))


class Committed(Same):
    def test_the_tape_replays_and_equals_a_second_calculation(self):
        rows = b.read_tape(TAPE, functools.lru_cache(b.load_snapshot))
        batches = collections.defaultdict(list)
        for row in rows.values():
            batches[row["registration"]["target_period"], row["registration"]["input_snapshot_sha256"]].append(row)
        self.assertIn("2027-01", {target for target, _ in batches})
        for (target, digest), batch in batches.items():
            [row] = [r for r in b.rows_of(pl.MANIFEST) if r["sha256"] == digest]
            raw = (pl.ROOT / row["path"]).read_bytes()
            self.assertNotIn(b"@", raw)  # no e-mail address
            seen = [dict(zip(b.bt.COLUMNS, r)) for r in json.loads(raw)["rows"]]
            t = pl.month(target)
            self.assert_close(by_series(batch), ranges(again(seen, t), t))
        self.assertEqual({s for s, _ in witness.status(TAPE, rows=rows).values()}, {"Witnessed"})

    def test_the_calendar_asks_for_the_next_month_and_the_outcome(self):
        [lane] = [x for x in tape_due.LANES if x.lane == b.LANE]
        window = tuple(map(pl.instant, ("2026-12-01T00:00:00Z", "2027-01-01T00:00:00Z")))
        self.assertEqual(lane.register("2027-01"), window)
        self.assertEqual(lane.opens("2027-01"), pl.instant("2027-03-18T00:00:00Z"))

        def acts(now):
            clock = pl.instant(now)
            return {(a["act"], a["target"]): a["state"] for a in tape_due.acts(tape_due.Archive(clock), clock, [lane])}

        self.assertEqual(acts("2026-12-23T05:00:00Z"), {
            ("register", "2027-01"): "Due", ("capture", "2027-01"): "Upcoming",
            ("register", "2027-02"): "Upcoming", ("capture", "2027-02"): "Upcoming"})
        self.assertEqual(acts("2026-12-31T00:00:00Z")["register", "2027-01"], "Done")

    def test_the_primary_lanes_version_is_untouched(self):
        # witness.py is part of the digest that RL-CON-01, 02 and 03 register, so this lane joins it from outside.
        self.assertNotIn(b.LANE, (Path(__file__).parent / "witness.py").read_text())
        self.assertEqual(b.join(witness).READERS[b.LANE], "bids_preledger.py")


if __name__ == "__main__":
    unittest.main()
