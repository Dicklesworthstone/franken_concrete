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
MONITOR = {"filtration": "f", "increments": "i", "budget": "0.01", "instance": "1", "restart": "r"}


def periods(held):
    """One period a row of {stratum: (held, of)}, none overlapping."""
    return [{"issued_us": str(10 * n), "resolved_us": str(10 * n + 10),
             "held": {name: [str(h), str(of)] for name, (h, of) in row.items()}} for n, row in enumerate(held)]


def asked(held, *, strata=(), least=20, monitor=None, **other):
    return {"level": "0.8", "confidence": "0.9", "independent_periods": False, "least_periods": str(least),
            "strata": [{"name": s, "least_periods": str(least)} for s in strata], "monitor": monitor,
            "periods": periods(held), **other}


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


def fires(rows, alpha):
    """Whether an alarm that settles `rows` in this order ever goes off."""
    up = down = c.START
    for bet, low, high in c.bets(rows, alpha):
        up = up * (c.UNIT**2 + bet * (low - LEVEL)) // c.UNIT**2
        down = down * (c.UNIT**2 + bet * (LEVEL - high)) // c.UNIT**2
        if (up + down) // 2 * alpha >= c.CERTAIN * c.START:
            return True
    return False


class Calibration(unittest.TestCase):
    def test_logarithms(self):
        for n in (*range(1, 300), 2_000_000, 10**9):
            self.assertLessEqual(abs(c.ln(n) - math.log(n) * 1e6), 25, n)

    def test_the_intervals_that_the_plan_prints(self):
        """Clopper and Pearson at 90% for 20 outcomes (plan P3A): 0.599 to 0.929 for 16 held, 0.656 to 0.958 for 17."""
        for held, low, high in ((16, 0.599, 0.929), (17, 0.656, 0.958)):
            row = c.report(asked([{"all": (int(n < held), 1)} for n in range(20)]))["whole"]
            self.assertEqual((row["method"], row["verdict"]), ("ClopperPearson", "Calibrated"))
            for got, printed in zip(row["interval"], (low, high)):
                self.assertLess(abs(got / 1e6 - printed), 0.0006)

    def test_every_share_that_is_left_out_is_ruled_out(self):
        rng = random.Random(3)
        for of in (1, 7):
            rows = [(10 * n, 10 * n + 10, sum(rng.random() < 0.7 for _ in range(of)), of) for n in range(60)]
            out = c.judge(rows, c.CERTAIN // 10, of == 1)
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
        self.assertEqual([s["verdict"] for s in report["strata"]], ["Miscalibrated", "Miscalibrated"])
        self.assertEqual(report["verdict"], "Miscalibrated")
        self.assertLess(report["strata"][1]["interval"][1], LEVEL)

    def test_the_whole_counts_where_each_stratum_is_too_thin(self):
        seasons = ("winter", "spring", "summer", "autumn")
        rows = [{seasons[n % 4]: (74 - n % 5, 100)} for n in range(96)]
        report = c.report(asked(rows, strata=seasons))
        self.assertEqual({s["verdict"] for s in report["strata"]}, {"Calibrated"})
        self.assertEqual((report["whole"]["verdict"], report["verdict"]), ("Miscalibrated", "Miscalibrated"))

    def test_only_what_came_before_an_open_period_counts(self):
        rows = periods([{"all": (1, 1)}] * 30)
        rows[25]["resolved_us"] = None
        with self.assertRaises(ValueError):
            c.report({**asked([]), "periods": rows})
        report = c.report({**asked([]), "periods": rows, "independent_periods": True, "monitor": MONITOR})
        self.assertEqual((report["whole"]["periods"], report["whole"]["open"]), (25, 5))
        self.assertEqual(report["monitor"]["periods"], 25)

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

    def test_the_real_replay(self):
        report = c.report(json.loads((ROOT / "archive/forecasts/replays/rl-con-08.json").read_text()))
        whole = report["whole"]
        self.assertEqual((whole["periods"], whole["held"], whole["outcomes"]), (95, 5643, 7640))
        self.assertEqual((report["verdict"], whole["interval"]), ("Miscalibrated", (694_400, 782_700)))
        self.assertIsNone(report["monitor"]["fired"])


if __name__ == "__main__":
    unittest.main()
