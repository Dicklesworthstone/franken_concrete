#!/usr/bin/env python3
"""Tests of tools/twin/strength_table.py: how often concrete tests low after a record."""

import datetime
import importlib.util
import json
import math
from pathlib import Path
import random
import statistics
import sys
import tomllib
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("strength_table", HERE / "strength_table.py")
x = importlib.util.module_from_spec(spec)
sys.modules["strength_table"] = x
spec.loader.exec_module(x)

TABLE = json.loads(x.TABLE.read_text(encoding="utf-8"))
MIXES = x.read_tests()


def made_up(count, tests, stray=0.0, seed=1):
    """Mixes of normal tests with mean 5,000 and deviation 500 psi; every ten tests the average jumps by `stray`."""
    draw = random.Random(seed)
    out = {}
    for m in range(count):
        level, rows = 0.0, []
        for i in range(tests):
            if i % 10 == 0:
                level = draw.gauss(0, stray)
            rows.append((datetime.date(2020, 1 + i % 12, 1), "C", 5000 + 500 * (level + draw.gauss(0, 1)), [0, 0]))
        out[(str(m), 3000)] = rows
    return out


def ask(**given):
    return x.answer(TABLE, {name.replace("_", "-"): str(value) for name, value in given.items()})


class Rule(unittest.TestCase):
    def test_the_aim_is_the_least_that_meets_both_expressions(self):
        self.assertEqual(ask(fc_psi=4000, sd_psi=600, tests=30)["rule"]["aim_psi"], "4898")
        for fc in (3000, 5000, 5001, 8000):
            for s in (350, 700, 1500):
                for tests, record in ((15, 15), (24, 20), (29, 25), (300, 30)):
                    told = int(ask(fc_psi=fc, sd_psi=s, tests=tests)["rule"]["aim_psi"])
                    self.assertTrue(0 <= told - x.rule_aim(fc, s, record) < 1 + 1e-9, (fc, s, tests, told))

    def test_a_mix_is_sold_for_all_that_the_rule_allows_and_no_more(self):
        for m in (3500, 5600, 6200, 9000):
            for s in (300, 600, 900):
                for record in x.RECORDS:
                    fc = x.sold_for(m, s, record)
                    self.assertLessEqual(x.rule_aim(fc, s, record), m + 1e-6)
                    self.assertGreater(x.rule_aim(fc + 1, s, record), m)

    def test_students_tail_is_right_at_known_points(self):
        # Student's t at one-sided 5% and 1%.
        for freedom, five, one in ((14, 1.7613, 2.6245), (29, 1.6991, 2.4620)):
            self.assertAlmostEqual(x.t_tail(five, freedom), 0.05, places=5)
            self.assertAlmostEqual(x.t_tail(one, freedom), 0.01, places=5)


class Counting(unittest.TestCase):
    def test_no_test_is_in_two_jobs_and_each_job_follows_its_record(self):
        found = list(x.jobs(list(range(75)), 15, 30))
        self.assertEqual([(a[0], a[-1], b[0], b[-1]) for a, b in found], [(0, 14, 15, 44), (30, 44, 45, 74)])

    def test_independent_tests_give_what_theory_gives(self):
        need = x.needs(made_up(400, 90))
        # One in 100 of a normal test, less the average of 30 others, with a deviation of 500 psi.
        for kind, variance in (("low_tests", 1 + 1 / 30), ("low_averages", 1 / 3 + 1 / 30)):
            theory = 2.3263 * 500 * math.sqrt(variance) / x.spread(500)
            self.assertAlmostEqual(need[kind]["spreads"], theory, delta=0.06)
            self.assertTrue(need[kind]["from"] <= need[kind]["spreads"] <= need[kind]["to"])

    def test_a_mix_that_wanders_needs_more(self):
        still, moving = x.margins(made_up(150, 90)), x.margins(made_up(150, 90, stray=0.8))
        self.assertGreater(moving[1], still[1] + 0.3)

    def test_the_months_take_a_season_out_whole(self):
        worth = {m: 1 + (m - 6) / 100 for m in range(1, 13)}
        days = [datetime.date(2020 + i // 12, 1 + i % 12, 1) for i in range(60)]
        mixes = {"1": [(day, "C", 5000 * worth[day.month], [0, 0]) for day in days]}
        found = lambda *more: [v for job in x.shortfalls(mixes, 15, 10, *more)["1"] for v in job[0]]  # noqa: E731
        self.assertGreater(max(map(abs, found())), 0.1)
        self.assertLess(max(map(abs, found(worth))), 1e-9)

    def test_the_line_follows_the_counts(self):
        found = x.shortfalls(MIXES, 30, 30)
        values = [v for all_jobs in found.values() for job in all_jobs for v in job[1]]
        counts = x.steps_beyond(values)
        shares = x.line(counts, len(values))
        self.assertEqual(shares, sorted(shares, reverse=True))
        for share, count in zip(shares, counts, strict=True):
            if count >= 50:
                self.assertLess(abs(math.log(share * len(values) / count)), 0.25, count)

    def test_a_planted_season_is_found(self):
        mixes = made_up(60, 60)
        for tests in mixes.values():
            tests[:] = [(d, c, p * (1.1 if d.month == 1 else 1), y) for d, c, p, y in tests]
        months = {m["month"]: m["percent"] for m in x.by_month(mixes)}
        rest = statistics.mean(months[m] for m in range(2, 13))
        self.assertAlmostEqual((1 + months[1] / 100) / (1 + rest / 100), 1.1, delta=0.01)


class Table(unittest.TestCase):
    def test_the_files_are_what_the_tests_give(self):
        table = x.build()
        self.assertEqual(x.encode(table), x.TABLE.read_bytes())
        self.assertEqual(x.answers(table), x.ANSWERS.read_bytes())

    def test_every_share_falls_with_the_margin(self):
        for seen in (TABLE["seen"], TABLE["seen_in_known_months"]):
            self.assertEqual([r["record_tests"] for r in seen], ["15", "20", "25", "30"])
            for row in seen:
                for key, value in row.items():
                    if isinstance(value, list):
                        numbers = list(map(int, value))
                        size = x.LAST - x.FIRST + 1
                        self.assertEqual((len(numbers), numbers), (size, sorted(numbers, reverse=True)), key)

    def test_after_the_rule_more_tests_are_low_than_independent_ones_would_be(self):
        for row in TABLE["rule_kept"]:
            for kind in x.KINDS:
                self.assertGreater(float(row[kind]["from_percent"]), float(row[kind]["independent_percent"]))

    def test_part_of_it_is_the_season_and_most_is_the_order_of_the_tests(self):
        real, known = (next(r for r in TABLE[key] if r["record_tests"] == "30") for key in ("needs", "needs_in_known_months"))
        dealt = TABLE["checks"]["in_random_order"]
        for kind in x.KINDS:
            self.assertLess(float(known[kind]["spreads"]), float(real[kind]["spreads"]))
            self.assertLess(float(dealt[kind]["spreads"]), float(known[kind]["from"]))
        # For averages of three no deal comes near; for single tests the most uneven one of the dozen just reaches it.
        self.assertLess(float(dealt["low_averages"]["most"]), float(known["low_averages"]["from"]))
        self.assertLessEqual(float(dealt["low_tests"]["most"]), float(known["low_tests"]["from"]))
        for row in TABLE["checks"]["by_season"]:
            self.assertLess(float(row["low_averages_with_months_known_percent"]), 1.5)

    def test_the_added_psi_tells_low_results_best_and_even_records_better_than_deviations_do(self):
        added = TABLE["checks"]["added_psi"]
        losses = {int(r["added_psi"]): float(r["loss"]) for r in added["loss"]}
        self.assertTrue(int(added["from"]) <= x.ADDED <= int(added["to"]))
        self.assertEqual((min(losses, key=losses.get), int(TABLE["added_psi"])), (x.ADDED, x.ADDED))
        off = {name: sum(int(r["jobs"]) * abs(float(r["told"][name]) - float(r["low_averages_after_the_rule_percent"]))
                         for r in TABLE["checks"]["by_deviation"]) for name in ("in_deviations", "in_spreads")}
        self.assertLess(off["in_spreads"], 0.75 * off["in_deviations"])


class Answers(unittest.TestCase):
    def test_whole_numbers_say_what_floating_point_says(self):
        percent = {int(m["month"]): 1 + float(m["percent"]) / 100 for m in TABLE["by_month"]}
        for key, more, moved in (("seen", {}, 1.0), ("seen_in_known_months", {"record_months": "3,4,4", "job_month": 7},
                                                     percent[7] / statistics.mean(percent[m] for m in (3, 4, 4)))):
            row = next(r for r in TABLE[key] if r["record_tests"] == "30")
            for aim in range(4000, 7000, 37):
                told = ask(fc_psi=4000, sd_psi=600, tests=30, mean_psi=aim, **more)["yours"]
                for kind, low in (("low_tests", 3500), ("low_averages", 4000)):
                    shares = [int(v) / 1e4 for v in row[f"{kind}_per_million"]]
                    margin = 10 * (aim * moved - low) / x.spread(600) - x.FIRST
                    step = int(margin)
                    share = shares[step] + (shares[step + 1] - shares[step]) * (margin - step)
                    self.assertAlmostEqual(float(told[f"{kind}_percent"]), share, delta=0.007)

    def test_one_in_100_is_kept_and_not_by_much(self):
        for fc, s, tests in ((3000, 400, 15), (4000, 600, 30), (6000, 900, 25), (9000, 700, 20)):
            for months in ({}, {"record_months": "5,6", "job_month": 6}):
                told = ask(fc_psi=fc, sd_psi=s, tests=tests, **months)["one_in_100"]
                most = max(float(told[f"{kind}_percent"]) for kind in x.KINDS)
                self.assertTrue(0.95 <= most <= 1.0, (fc, s, tests, most))

    def test_no_aim_is_below_the_rules_own(self):
        # A record of September and a job in November: the table alone would be content with less than the rule.
        told = ask(fc_psi=4000, sd_psi=1200, tests=30, record_months="9", job_month=11)
        self.assertEqual(told["one_in_100"], told["rule"])
        self.assertLess(float(told["rule"]["low_averages_percent"]), 1)

    def test_the_search_for_the_least_cost_says_when_it_ends_at_its_last_aim(self):
        told = ask(fc_psi=4000, sd_psi=1800, tests=30, usd_per_100_psi=0.01, yd3_per_test=1, low_test_usd="0,10000000")
        self.assertEqual([r["at_most"] for r in told["least_cost"]["by_price"]], [False, True])

    def test_the_least_cost_is_the_least(self):
        given = dict(fc_psi=4000, sd_psi=600, tests=30, usd_per_100_psi=0.97, yd3_per_test=100, low_average_usd=700)
        told = ask(**given, low_test_usd="4000,40000")["least_cost"]
        rule = int(ask(**given)["rule"]["aim_psi"])
        for row in told["by_price"]:
            def cost(aim):
                said = ask(fc_psi=4000, sd_psi=600, tests=30, mean_psi=aim)["yours"]
                low = float(said["low_tests_percent"]) * int(row["low_test_usd"]) + float(said["low_averages_percent"]) * 700
                return (aim - rule) / 100 * 0.97 + low / 100 / 100
            best = int(row["aim_psi"])
            # The shares above are rounded, which is worth up to four cents here.
            self.assertTrue(all(cost(best) <= cost(aim) + 0.045 for aim in range(rule, rule + 2500, 50)), row)
            self.assertAlmostEqual(cost(best), float(row["stronger_usd_per_yd3"]) + float(row["low_usd_per_yd3"]), delta=0.03)

    def test_the_plans_own_case_has_more_low_results_than_its_arithmetic(self):
        # §18.4: 4,000 psi, s = 512, 30 tests at the rule's margin; the plan prints 0.564 and 1.191.
        def plans(rho):
            tail = statistics.NormalDist().cdf
            return 28 * tail(-692.96 / 512 / math.sqrt(rho + (1 - rho) / 3)) + 30 * tail(-1192.96 / 512)
        self.assertEqual((round(plans(0), 3), round(plans(0.3), 3)), (0.564, 1.191))
        told = ask(fc_psi=4000, sd_psi=512, tests=30)
        single, averages = (float(told["rule"][f"{kind}_percent"]) / 100 for kind in x.KINDS)
        self.assertEqual((round(30 * single, 1), round(30 * single + 28 * averages, 1)), (2.0, 6.3))
        self.assertEqual(told["one_in_100"]["over_specified_psi"], "1523")

    def test_the_registry_asks_in_the_range_that_was_tested(self):
        with (x.ROOT / "registries/verbs.toml").open("rb") as f:
            verb = next(v for v in tomllib.load(f)["verb"] if v["name"] == "quality target")
        tested = {r["input"]: r for r in TABLE["tested"]}["record_deviation_psi"]
        for example in verb["examples"][1:]:
            words = example.split()
            self.assertTrue(int(tested["least"]) <= int(words[words.index("--sd-psi") + 1]) <= int(tested["most"]))


if __name__ == "__main__":
    unittest.main()
