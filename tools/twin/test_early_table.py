#!/usr/bin/env python3
"""Tests of tools/twin/early_table.py: what an early break says about the 28-day test."""

import collections
import csv
import datetime
import importlib.util
import json
import math
from pathlib import Path
import random
import sys
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("early_table", HERE / "early_table.py")
x = importlib.util.module_from_spec(spec)
sys.modules["early_table"] = x
spec.loader.exec_module(x)

TABLE = json.loads(x.TABLE.read_text(encoding="utf-8"))
PAIRS, STRONGER, ALONE, MISPRINTS = x.read_pairs()


def ask(**given):
    return x.answer(TABLE, {name.replace("_", "-"): str(value) for name, value in given.items()})


def made_up(count, level=1000, wave=0.2, noise=0.0, seed=1):
    """Samples that follow the rule, whatever their strength: broken early between 1 and 14 days, and at 28."""
    draw, out = random.Random(seed), []
    for i in range(count):
        made = datetime.date(2018, 1, 1) + datetime.timedelta(i * 2000 // count)
        age = draw.randint(1, 14)
        log = math.log(28 / age)
        factor = 1 + wave * math.cos(x.turn(made.month))
        early = draw.uniform(2000, 7000)
        late = early + level * factor * log + noise * draw.gauss(0, 1) * math.sqrt(log)
        out.append(x.Pair((made, f"mix {i % 40}", f"C{i % 17}", str(i)), 3000, age, early, 28, late))
    return out


class Rule(unittest.TestCase):
    def test_level_and_months_come_back_from_samples_made_by_the_rule(self):
        pairs = made_up(600)
        months = x.season(pairs)
        self.assertAlmostEqual(x.level(pairs, months), 1000, places=3)
        for month in range(1, 13):
            self.assertAlmostEqual(months[month - 1], 1 + 0.2 * math.cos(x.turn(month)), places=5)
        noisy = made_up(6000, noise=500)
        self.assertAlmostEqual(x.level(noisy, x.season(noisy)), 1000, delta=30)

    def test_a_forecast_uses_nothing_that_was_not_known_when_its_year_began(self):
        pairs = made_up(900, noise=300)
        before = {id(p): guess for p, guess, *_ in x.forecasts(pairs, 1)}
        for p in pairs:
            if p.known >= datetime.date(2021, 1, 1) and p.made.year < 2021:
                p.late += 5000  # Broken in January 2021: no forecast for 2021 may have seen it.
        after = {id(p): guess for p, guess, *_ in x.forecasts(pairs, 1)}
        year = {id(p): p.made.year for p in pairs}
        self.assertEqual({key for key in before if before[key] != after[key]},
                         {key for key in before if year[key] > 2021})

    def test_the_printed_curves_are_the_printed_ones(self):
        self.assertAlmostEqual(x.aci(7), 0.70352, places=5)
        self.assertAlmostEqual(x.fib(7) / x.fib(28), 0.77880, places=5)


class Table(unittest.TestCase):
    def test_the_archived_table_is_what_the_tests_give(self):
        table = x.build()
        self.assertEqual(x.TABLE.read_bytes(), x.strength.encode(table))
        self.assertEqual(x.ANSWERS.read_bytes(), x.answers(table))

    def test_every_early_break_is_paired_or_counted_as_left_out(self):
        cylinders = collections.defaultdict(list)
        with x.TESTS.open(encoding="utf-8", newline="") as f:
            for r in csv.DictReader(f):
                label = r["cylinder"]
                if label[-2:-1].isdigit() or label[-2:-1] == "-":
                    label = label.rstrip("ABCDEFGHIJKLMNOPQRSTUVWXYZ").rstrip("-") if label[-1].isalpha() else label
                if x.strength.numbered(r["mix"]):
                    key = r["made"], r["mix"], r["contract"], label, int(r["age"])
                    cylinders[key] += map(int, r["psi"].split())
        early = sum(key[-1] <= 14 for key in cylinders)
        for p in PAIRS + STRONGER + MISPRINTS:
            self.assertTrue(p.age in range(1, 15) and p.at in range(28, 32))
            for age, psi in ((p.age, p.early), (p.at, p.late)):
                broken = cylinders[(p.made.isoformat(), *p.sample[1:], age)]
                self.assertAlmostEqual(psi, sum(broken) / len(broken))
            self.assertGreater(len(broken), 1)
        self.assertEqual(len({(p.sample, p.age) for p in PAIRS}), len(PAIRS))
        self.assertTrue(all(p.required <= 5000 for p in PAIRS) and all(p.required > 5000 for p in STRONGER))
        self.assertTrue(all(p.late >= 0.8 * p.early for p in PAIRS + STRONGER))
        self.assertLess(len(MISPRINTS), 0.005 * len(PAIRS))
        # Beside them there are only early breaks of stronger concretes without a 28-day test, which are not counted.
        counted = len(PAIRS) + len(STRONGER) + len(MISPRINTS) + len(ALONE)
        self.assertLessEqual(counted, early)
        self.assertGreater(counted, 0.97 * early)
        self.assertEqual(TABLE["sources"]["pairs"], str(len(PAIRS)))
        left = TABLE["left_out"]
        for key, some in (("without_a_28_day_test", ALONE), ("more_than_a_fifth_lost", MISPRINTS),
                          ("specified_stronger", STRONGER)):
            self.assertEqual(left[key], str(len(some)))

    def test_where_the_line_for_misprints_is_drawn_does_not_matter(self):
        whole = PAIRS + MISPRINTS
        for least in (0.7, 0.75, 0.85, 0.9):
            some = [p for p in whole if p.late >= least * p.early and p.made.year == 2024]
            here = x.level(some, [float(m["factor"]) for m in TABLE["by_month"]])
            self.assertLess(abs(here - float(TABLE["rule"]["level_psi"])), 5, least)

    def test_stronger_concretes_gain_more(self):
        left = TABLE["left_out"]
        self.assertGreater(int(left["level_of_these_psi"]), 1.3 * int(left["level_of_others_then_psi"]))

    def test_what_is_still_to_come_does_not_depend_on_the_strength(self):
        gains = [int(row["gain_psi"]) for row in TABLE["by_strength"]]
        self.assertLess(max(gains) / min(gains), 1.2)
        shares = [int(row["gain_percent"]) for row in TABLE["by_strength"]]
        self.assertGreater(shares[0], 2 * shares[-1])

    def test_the_rule_beats_both_printed_curves_at_every_age_on_contracts_it_has_not_seen(self):
        for row in TABLE["checks"]["rivals"][:5]:
            self.assertEqual(row["breaks"], "all")
            for rival in ("aci_209", "fib_2010"):
                for unit in ("usual_miss_psi", "usual_miss_percent"):
                    self.assertLess(float(row["rule"][unit]), float(row[rival][unit]), row["age_days"])

    def test_chances_come_true_in_years_they_were_not_taken_from(self):
        for row in TABLE["checks"]["chances"]["all"]:
            self.assertLess(abs(float(row["told_percent"]) - float(row["seen_percent"])), 2.5, row)

    def test_the_memory_and_the_weight_are_the_ones_with_the_least_miss(self):
        tried = {row["years"]: float(row["usual_miss_psi"]) for row in TABLE["checks"]["years_back"]}
        self.assertEqual(min(tried, key=tried.get), TABLE["rule"]["years"])
        weights = {row["weight"]: float(row["usual_miss_psi"]) for row in TABLE["checks"]["own_pairs"]["weights_tried"]}
        self.assertEqual(min(weights, key=weights.get), TABLE["rule"]["own_pairs_weight"])


class Answers(unittest.TestCase):
    def test_the_whole_number_answer_is_the_one_in_fractions(self):
        draw = random.Random(5)
        level = int(TABLE["rule"]["level_psi"])
        months = [float(row["factor"]) for row in TABLE["by_month"]]
        weight = int(TABLE["rule"]["own_pairs_weight"])
        for _ in range(300):
            age, month, fc = draw.randint(1, 14), draw.randint(1, 12), draw.randint(2500, 5000)
            early = draw.randint(1500, 8000)
            own = [(draw.randint(1, 12), draw.randint(2000, 5000), draw.randint(3000, 7000))
                   for _ in range(draw.randint(0, 30))]
            log = float(TABLE["by_age"][age - 1]["log"])
            here = float(level)
            if own:
                mine = sum(late - before for _, before, late in own) / (sum(months[m - 1] for m, _, _ in own) * log)
                here = (len(own) * mine + weight * level) / (len(own) + weight)
            told = ask(age_days=age, psi=early, made_month=month, fc_psi=fc,
                       pairs=",".join(":".join(map(str, pair)) for pair in own))
            expected = early + here * months[month - 1] * log
            self.assertLessEqual(abs(int(told["expected_psi"]) - expected), 0.51)
            root = float(TABLE["by_age"][age - 1]["root"])
            counts = list(map(int, TABLE["misses"]["below_per_million"]))
            step = ((fc - expected) / root - x.LEAST) / x.STEP
            at = min(max(step, 0), len(counts) - 1)
            low = min(int(at), len(counts) - 2)
            share = counts[low] + (counts[low + 1] - counts[low]) * (at - low)
            self.assertAlmostEqual(float(told["below_specified_percent"]), share / 1e4, delta=0.0501)

    def test_the_break_needed_is_the_least_that_brings_the_chance_down(self):
        for age, month, fc in ((7, 6, 4000), (3, 1, 4000), (14, 9, 5000), (1, 12, 4500)):
            for row in ask(age_days=age, psi=3000, made_month=month, fc_psi=fc)["early_break_needed"]:
                self.assertIsNotNone(row["psi"])
                chance = float(row["below_specified_percent"])
                enough = ask(age_days=age, psi=row["psi"], made_month=month, fc_psi=fc)
                less = ask(age_days=age, psi=int(row["psi"]) - 100, made_month=month, fc_psi=fc)
                # Both ends of a step of the table are 50 psi apart, so the line between them is off by a little.
                self.assertLess(abs(float(enough["below_specified_percent"]) - chance), 0.12 * chance + 0.1, row)
                self.assertGreater(float(less["below_specified_percent"]), float(enough["below_specified_percent"]))

    def test_a_weak_break_is_told_with_how_such_chances_fared(self):
        seen = TABLE["checks"]["weak_breaks"]
        self.assertEqual(ask(age_days=7, psi=3199, made_month=6, fc_psi=4000)["weak_breaks"], seen)
        self.assertIsNone(ask(age_days=7, psi=3200, made_month=6, fc_psi=4000)["weak_breaks"])
        self.assertIsNone(ask(age_days=5, psi=2800, made_month=6, fc_psi=4000)["weak_breaks"])

    def test_no_break_is_asked_for_that_is_weaker_than_all_that_were_seen(self):
        rows = ask(age_days=1, psi=1200, made_month=1, fc_psi=2000)["early_break_needed"]
        self.assertIsNone(rows[0]["psi"])
        least = int(TABLE["by_age"][0]["least_psi"])
        self.assertTrue(all(row["psi"] is None or int(row["psi"]) >= least for row in rows))

    def test_more_strength_early_never_means_more_danger(self):
        for age in (1, 3, 7, 14):
            told = [float(ask(age_days=age, psi=psi, made_month=8, fc_psi=4000)["below_specified_percent"])
                    for psi in range(1500, 6000, 100)]
            self.assertEqual(told, sorted(told, reverse=True))

    def test_seventy_percent_at_seven_days_is_a_likely_low_test(self):
        told = ask(age_days=7, psi=2800, made_month=6, fc_psi=4000)
        self.assertEqual(told["aci_209_psi"], str(round(2800 * x.aci(28) / x.aci(7))))
        self.assertGreater(float(told["below_specified_percent"]), 50)

    def test_own_pairs_move_the_level_by_their_number_against_the_weight(self):
        weight, level = int(TABLE["rule"]["own_pairs_weight"]), int(TABLE["rule"]["level_psi"])
        for n in (1, 4, 30):
            told = ask(age_days=7, psi=3400, made_month=4, fc_psi=4000, pairs=",".join(["4:3000:5000"] * n))
            own = 2000 / (float(TABLE["by_month"][3]["factor"]) * float(TABLE["by_age"][6]["log"]))
            self.assertAlmostEqual(int(told["own_pairs"]["level_psi"]), own, delta=0.51)
            self.assertAlmostEqual(int(told["level_psi"]), (n * own + weight * level) / (n + weight), delta=0.51)


if __name__ == "__main__":
    unittest.main()
