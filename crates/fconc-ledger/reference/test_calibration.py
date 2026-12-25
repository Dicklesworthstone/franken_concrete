#!/usr/bin/env python3
"""The calibration report against numbers from outside, and its error rates on made-up forecasts whose truth is known.

    python3 -I crates/fconc-ledger/reference/test_calibration.py
"""

import json
import math
import pathlib
import random
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import calibration as c  # noqa: E402

ROOT = HERE.parents[2]
LEVEL = 800_000
LEVELS = ["0.1", "0.5", "0.9"]
RANGE = {"watches": "Range", "filtration": "f", "increments": "i", "budget": "0.01", "instance": "1", "restart": "r"}
SIDE = {**RANGE, "watches": "Side", "instance": "2"}


def periods(cells):
    """One period a row of {stratum: cell}, none overlapping."""
    return [{"issued_us": str(10 * n), "resolved_us": str(10 * n + 10), "cells": row} for n, row in enumerate(cells)]


def asked(held, *, strata=(), least=20, monitors=(), **other):
    """A document with one promised range, for rows of {stratum: (held, of)}."""
    cells = [{name: {"of": str(of), "held": str(h)} for name, (h, of) in row.items()} for row in held]
    return {"promise": {"range": "0.8"}, "confidence": "0.9", "independent_periods": False, "least_periods": str(least),
            "strata": [{"name": s, "least_periods": str(least)} for s in strata], "monitors": list(monitors),
            "baseline": None, "support": None, "periods": periods(cells), **other}


def fallen(rows, levels=LEVELS, **other):
    """A document with quantiles, for rows of how many quantiles each outcome of a period lies above."""
    cells = []
    for row in rows:
        below = [str(sum(at <= n for at in row)) for n in range(len(levels))]
        cells.append({"all": {"of": str(len(row)), "under": below, "up_to": below}})
    return {**asked([]), "promise": {"quantiles": levels}, "periods": periods(cells), **other}


def draws(rng, size, weights):
    """`size` outcomes, each in one of the parts between the quantiles."""
    return rng.choices(range(len(weights)), weights, k=size)


def shared(rng, size, truth=0.8):
    """How many of `size` outcomes were held: half the time all of them share one fate."""
    if rng.random() < 0.5:
        return size if rng.random() < truth else 0
    return sum(rng.random() < truth for _ in range(size))


def late_bad_news(rng, count):
    """Honest forecasts whose outcomes come the later, the worse they are. The worst come after all others."""
    out = []
    for n in range(count):
        size = rng.randint(3, 6)
        held = shared(rng, size)
        out.append((10 * n, 10 * n + 5 + 20 * count * (size - held) // size, held, size))
    return out


def alarm(rows, alpha):
    """The period, from 0, whose outcome sets off the range's monitor, for rows of (issued, resolved, held, of)."""
    whole = [{"issued": i, "resolved": r, "cell": {"held": h, "of": of}} for i, r, h, of in rows]
    # A program's first monitor gets half of the budget.
    spec = {"watches": "Range", "budget": c.Fraction(2 * alpha, c.CERTAIN), "instance": "1"}
    c.millionths, kept = (lambda value: value * c.UNIT), c.millionths
    try:
        found = c.monitor({"level": LEVEL, "quantiles": []}, whole, spec)
    finally:
        c.millionths = kept
    return found["fired"]


def fires(rows, alpha):
    return alarm(rows, alpha) is not None


class Calibration(unittest.TestCase):
    def test_logarithms(self):
        for n in (*range(1, 300), 2_000_000, 10**9):
            self.assertLessEqual(abs(c.ln(n) - math.log(n) * 1e6), 25, n)

    def test_the_intervals_that_the_plan_prints(self):
        """Clopper and Pearson at 90% for 20 outcomes (plan P3A): 0.599 to 0.929 for 16 held, 0.656 to 0.958 for 17."""
        for held, low, high in ((16, 0.599, 0.929), (17, 0.656, 0.958)):
            row = c.report(asked([{"all": (int(n < held), 1)} for n in range(20)]))["whole"]
            self.assertEqual((row["method"], row["verdict"]), ("ClopperPearson", "Calibrated"))
            for got, printed in zip(row["range"]["interval"], (low, high)):
                self.assertLess(abs(got / 1e6 - printed), 0.0006)

    def test_every_share_that_is_left_out_is_ruled_out(self):
        rng = random.Random(3)
        for of in (1, 7):
            held = [sum(rng.random() < 0.7 for _ in range(of)) for _ in range(60)]
            out = c.judge([(10 * n, 10 * n + 10, h, h, of) for n, h in enumerate(held)], c.CERTAIN // 10, of == 1)
            low, high = c.interval(out)
            self.assertTrue(out(low, 1) and out(high, -1) and not out(low + c.GRID, 1) and not out(high - c.GRID, -1))
            self.assertTrue(400_000 < low < 700_000 < high < 900_000, (low, high))

    def test_too_little_to_tell(self):
        few = c.report(asked([{"all": (1, 1)}] * 10))
        self.assertEqual(few["verdict"], "InsufficientEvidence")
        self.assertEqual(c.report(asked([{"all": (0, 1)}] * 5))["verdict"], "Miscalibrated")

    def test_fx_mon_strata_01_right_on_average_and_wrong_in_one_stratum(self):
        rng = random.Random(5)
        rows = [{"mild": (shared(rng, 8, 0.95), 8), "hot": (shared(rng, 8, 0.65), 8)} for _ in range(150)]
        report = c.report(asked(rows, strata=("mild", "hot")))
        self.assertEqual(report["whole"]["verdict"], "Calibrated")
        self.assertEqual([s["range"]["fault"] for s in report["strata"]], ["TooWide", "TooNarrow"])
        self.assertEqual(report["verdict"], "Miscalibrated")
        self.assertLess(report["strata"][1]["range"]["interval"][1], LEVEL)

    def test_the_whole_counts_where_each_stratum_is_too_thin(self):
        seasons = ("winter", "spring", "summer", "autumn")
        rows = [{seasons[n % 4]: ((70, 84, 66, 88, 72)[n % 5], 100)} for n in range(96)]
        report = c.report(asked(rows, strata=seasons))
        self.assertEqual({s["verdict"] for s in report["strata"]}, {"Calibrated"})
        self.assertEqual((report["whole"]["verdict"], report["verdict"]), ("Miscalibrated", "Miscalibrated"))

    def test_only_what_came_before_an_open_period_counts(self):
        data = asked([{"all": (1, 1)}] * 30, monitors=[RANGE])
        data["periods"][25]["resolved_us"] = None
        with self.assertRaises(ValueError):
            c.report(data)
        report = c.report({**data, "independent_periods": True})
        self.assertEqual((report["whole"]["periods"], report["whole"]["open"]), (25, 5))
        self.assertEqual(report["monitors"][0]["periods"], 25)

    def test_fx_mon_delay_01_late_bad_news_does_not_set_off_the_alarm(self):
        rng = random.Random(7)
        worlds = [late_bad_news(rng, 60) for _ in range(600)]
        in_order = sum(fires(rows, c.CERTAIN // 20) for rows in worlds)
        self.assertLessEqual(in_order, 30)  # 5% of 600
        # The mistake that the rule prevents: settling them as the outcomes come in.
        as_they_come = sum(fires(sorted(rows, key=lambda row: row[1]), c.CERTAIN // 20) for rows in worlds)
        self.assertGreater(as_they_come, 60)

    def test_fx_mon_multi_01_a_hundred_sound_rules_share_one_budget(self):
        rng = random.Random(11)
        shares = [c.CERTAIN // 100 // (j * (j + 1)) for j in range(1, 101)]
        self.assertTrue(0.0099 * c.CERTAIN - 100 < sum(shares) <= 0.0099 * c.CERTAIN + 100_000_000)
        programs = 0
        for _ in range(30):
            programs += any(fires([(10 * n, 10 * n + 10, shared(rng, 4), 4) for n in range(30)], share)
                            for share in shares)
        self.assertLessEqual(programs, 2)  # 3 of 30 has a chance of 0.3% if each program errs in 1 of 100

    def test_a_wrong_rule_sets_it_off(self):
        rng = random.Random(13)
        caught = sum(fires([(10 * n, 10 * n + 10, shared(rng, 8, 0.5), 8) for n in range(80)], c.CERTAIN // 100)
                     for _ in range(100))
        self.assertGreater(caught, 90)

    def test_a_fault_that_begins_late_is_found_too(self):
        """After 60 good periods the ranges hold 58% of 20 outcomes instead of 80%."""
        rng = random.Random(17)
        delays = []
        for _ in range(60):
            held = [sum(rng.random() < (0.8 if n < 60 else 0.58) for _ in range(20)) for n in range(120)]
            at = alarm([(10 * n, 10 * n + 10, h, 20) for n, h in enumerate(held)], c.CERTAIN // 100)
            delays.append(999 if at is None else at - 59)
        self.assertGreaterEqual(min(delays), 1, "an alarm before the fault")
        self.assertLessEqual(sorted(delays)[30], 20)
        self.assertLessEqual(max(delays), 40)

    def test_quantiles_show_where_forecasts_err(self):
        rng = random.Random(19)
        worlds = {  # percent of the outcomes below level 0.1, from there to 0.5, to 0.9, and above
            "right": ((10, 40, 40, 10), (None, None, None, None)),
            "too narrow": ((20, 30, 30, 20), ("TooNarrow", "TooHigh", None, "TooLow")),
            "too wide": ((2, 48, 48, 2), ("TooWide", "TooLow", None, "TooHigh")),
            "too high": ((18, 46, 34, 2), (None, "TooHigh", "TooHigh", "TooHigh")),
        }
        for name, (weights, faults) in worlds.items():
            whole = c.report(fallen([draws(rng, 40, weights) for _ in range(150)]))["whole"]
            self.assertEqual((whole["range"]["fault"], *(q["fault"] for q in whole["quantiles"])), faults, name)
            self.assertEqual(whole["verdict"], "Calibrated" if name == "right" else "Miscalibrated", name)

    def test_the_side_monitor_sees_what_the_range_hides(self):
        """All quantiles are too high, and still 80% of the outcomes lie between the outer two."""
        rng = random.Random(23)
        found = c.report(fallen([draws(rng, 40, (18, 42, 38, 2)) for _ in range(120)], monitors=[RANGE, SIDE]))
        self.assertIsNone(found["whole"]["range"]["fault"])
        self.assertIsNone(found["monitors"][0]["fired"])
        self.assertLess(found["monitors"][1]["fired"], 110)

    def test_the_range_monitor_watches_every_range_that_the_quantiles_span(self):
        """The outer range holds 80%, as promised, and the inner one all of these instead of half of the outcomes."""
        levels = ["0.1", "0.25", "0.75", "0.9"]
        found = c.report(fallen([[0] * 2 + [2] * 16 + [4] * 2] * 60, levels, monitors=[RANGE]))
        self.assertIsNone(found["whole"]["range"]["fault"])
        self.assertIsNotNone(found["monitors"][0]["fired"])

    def test_right_forecasts_are_seldom_called_wrong(self):
        rng = random.Random(29)
        monitors = [{**RANGE, "budget": "0.1"}, {**SIDE, "budget": "0.1"}]
        wrong = alarms = 0
        for _ in range(150):
            # Half of the time all outcomes of a period fall into one part.
            rows = [draws(rng, 1, (1, 4, 4, 1)) * 6 if rng.random() < 0.5 else draws(rng, 6, (1, 4, 4, 1))
                    for _ in range(60)]
            found = c.report(fallen(rows, monitors=monitors))
            wrong += found["verdict"] == "Miscalibrated"
            alarms += any(m["fired"] is not None for m in found["monitors"])
        self.assertLessEqual(wrong, 15)  # 10% of 150
        self.assertLessEqual(alarms, 10)  # 5% and 1.7% of 150

    def test_outcomes_on_a_quantile_count_for_both_sides(self):
        """Half of the outcomes hit the middle quantile, 20% lie below it and 30% above: 0.2 <= 0.5 <= 0.7."""
        cell = {"of": "10", "under": ["1", "2", "9"], "up_to": ["1", "7", "9"]}
        middle = c.report({**fallen([]), "periods": periods([{"all": cell}] * 100)})["whole"]["quantiles"][1]
        self.assertEqual((middle["verdict"], middle["fault"], middle["under"], middle["up_to"]),
                         ("Calibrated", None, 200, 700))
        low, high = middle["interval"]
        self.assertTrue(150_000 < low < 200_000 and 700_000 < high < 750_000, (low, high))

    def test_a_right_forecast_in_steps_is_not_called_too_wide(self):
        """The outcomes 0 to 9 are equally likely, and 0, 4 and 8 are the 10%, 50% and 90% quantiles.

        So 90% of the outcomes lie in the range with its ends and 70% strictly inside; 80% is between the two.
        """
        def told(under, up_to):
            cell = {"of": "10", "under": [str(v) for v in under], "up_to": [str(v) for v in up_to]}
            return c.report({**fallen([], monitors=[RANGE]), "periods": periods([{"all": cell}] * 150)})
        right = told((0, 4, 8), (1, 5, 9))
        self.assertEqual((right["verdict"], right["whole"]["range"]["held"]), ("Calibrated", 1350))
        self.assertIsNone(right["monitors"][0]["fired"])
        for under, up_to, fault in (((0, 4, 10), (1, 5, 10), "TooWide"), ((2, 4, 8), (3, 5, 9), "TooNarrow")):
            wrong = told(under, up_to)
            self.assertEqual(wrong["whole"]["range"]["fault"], fault)
            self.assertIsNotNone(wrong["monitors"][0]["fired"])
        rng, alarms = random.Random(31), 0
        for _ in range(60):
            rows = [[rng.randrange(10) for _ in range(20)] for _ in range(100)]
            cells = [{"all": {"of": "20", "under": [str(sum(v < q for v in row)) for q in (0, 4, 8)],
                              "up_to": [str(sum(v <= q for v in row)) for q in (0, 4, 8)]}} for row in rows]
            found = c.report({**fallen([], monitors=[{**RANGE, "budget": "0.1"}]), "periods": periods(cells)})
            alarms += found["verdict"] == "Miscalibrated" or found["monitors"][0]["fired"] is not None
        self.assertLessEqual(alarms, 2)  # every one of the 60 without the two counts

    def test_a_share_that_changed_fits_no_one_number(self):
        """`fault` still names the side on which the promise fails, or both."""
        for early, later, fault in ((20, 11, "TooWide"), (17, 4, "Unsteady")):
            rows = [{"all": (early if n < 120 else later, 20)} for n in range(240)]
            found = c.report(asked(rows))["whole"]["range"]
            self.assertEqual((found["verdict"], found["fault"], found["interval"]), ("Miscalibrated", fault, None))

    def test_scores_against_the_published_formula(self):
        """Newey and West with 3 lags, computed here with floats from its definition."""
        rng = random.Random(31)
        own = [rng.uniform(1, 2) for _ in range(40)]
        gains = [0.3 + rng.gauss(0, 0.2) for _ in own]
        cells = [{"all": {"of": "4", "held": "3", "width": "8", "loss": f"{4 * a:.12f}",
                          "baseline_loss": f"{4 * (a + g):.12f}"}} for a, g in zip(own, gains)]
        data = {**asked([]), "baseline": {"name": "b", "lags": "3"}, "periods": periods(cells)}
        got = c.report(data)["whole"]["score"]
        mean = sum(gains) / 40
        off = [g - mean for g in gains]
        lag = [sum(a * b for a, b in zip(off, off[k:])) / 40 for k in range(4)]
        error = math.sqrt((lag[0] + 2 * (0.75 * lag[1] + 0.5 * lag[2] + 0.25 * lag[3])) / 40)
        for key, value in (("width", 2), ("loss", sum(own) / 40), ("difference", mean), ("standard_error", error)):
            self.assertAlmostEqual(got[key] / c.CERTAIN, value, 9, key)
        self.assertIsNone(c.report({**data, "periods": data["periods"][:4]})["whole"]["score"]["standard_error"])

    def test_the_real_replay(self):
        report = c.report(json.loads((ROOT / "archive/forecasts/replays/rl-con-08.json").read_text()))
        whole = report["whole"]
        self.assertEqual((whole["periods"], whole["range"]["held"], whole["outcomes"]), (95, 5643, 7640))
        self.assertEqual((report["verdict"], whole["range"]["interval"]), ("Miscalibrated", (692_700, 760_600)))
        self.assertEqual([q["fault"] for q in whole["quantiles"]], ["TooHigh", "TooLow", "TooLow"])
        self.assertEqual([m["fired"] for m in report["monitors"]], [52, None])


if __name__ == "__main__":
    unittest.main()
