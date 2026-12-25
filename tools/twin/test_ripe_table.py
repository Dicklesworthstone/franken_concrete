#!/usr/bin/env python3
"""Tests of tools/twin/ripe_table.py: how long concrete needs for a strength when it is not at 73 °F."""

import hashlib
import importlib.util
import json
import math
from pathlib import Path
import random
import re
import sys
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("ripe_table", HERE / "ripe_table.py")
x = importlib.util.module_from_spec(spec)
sys.modules["ripe_table"] = x
spec.loader.exec_module(x)

ONE = x.ONE
TABLE = json.loads(x.TABLE.read_text(encoding="utf-8"))
CHECKS = TABLE["checks"]
MIXES = x.tests()
ROWS = x.asked(MIXES)
HALF = float(TABLE["rule"]["half_width"])
TESTED = {row["input"]: (float(row["least"]), float(row["most"])) for row in TABLE["tested"]}
LAB = x.LAB


def ask(lab=LAB, need=3000, f=50, daily=None):
    args = {"lab": lab, "need-psi": str(need)}
    args.update({"daily-f": daily} if daily else {"concrete-f": str(f)})
    return x.answer(TABLE, args)


def hours(said, key):
    return int(said[key]["hours"])


def off(errors):
    return 100 * math.sqrt(sum(e * e for e in errors) / len(errors))


class Measurements(unittest.TestCase):
    def test_every_row_is_read_once(self):
        lines = x.TESTS.read_text(encoding="utf-8").splitlines()
        self.assertEqual(len(lines) - 1, sum(len(m["lab"]) + len(m["tests"]) for m in MIXES.values()))
        self.assertEqual(len(lines) - 1, 806)
        self.assertEqual({document for document, _ in MIXES}, set(TABLE["sources"]))
        self.assertIsNone(re.search(r"[\w.+-]+@[\w-]+\.\w", "\n".join(lines)))

    def test_strengths_that_were_looked_up_by_hand(self):
        # NISTIR 4819, table A.1: 40.77 MPa after 0.668 days; NBSIR 81-2244, page 86 and 89; Nixon, tables 5-6 and 5-28.
        self.assertIn((0.668, 5913), MIXES["NISTIR-4819", "w/s 0.29"]["lab"])
        mortar = MIXES["NBSIR-81-2244", "low w/c"]
        self.assertIn((33.92, 8565), mortar["lab"])
        self.assertIn((0.62, 655), [(t["days"], t["psi"]) for t in mortar["tests"]])
        cold = {t["psi"]: t for t in MIXES["NIXON", "deck, cold"]["tests"] if t["cured"] == "water tank"}
        # 1,838 °C-hours above freezing in 170.2 hours are 10.8 °C, or 51.4 °F.
        self.assertAlmostEqual(cold[3590]["f"], 51.4, 1)
        self.assertIn((28.358, 5770), MIXES["NIXON", "I-85"]["lab"])

    def test_each_curve_and_each_series_goes_on_in_time(self):
        for key, m in MIXES.items():
            days = [day for day, _ in m["lab"]]
            self.assertEqual(days, sorted(set(days)), key)
            self.assertGreaterEqual(days[-1], 27.8, key)
            self.assertTrue(m["tests"], key)
            for t in m["tests"]:
                self.assertTrue(30 < t["f"] < 130 and t["psi"] > 0, (key, t))

    def test_the_printed_equivalent_hours_agree_with_the_printed_degree_hours(self):
        # Nixon printed both from the same thermometers: concrete that was warmer has more of both.
        for t in MIXES["NIXON", "deck, cold"]["tests"]:
            by_degrees, by_energy = x.lab_days("rule", t), x.lab_days("kj_41_5", t)
            self.assertLess(abs(math.log(by_degrees / by_energy)), 0.35, t)


class Rule(unittest.TestCase):
    def test_a_day_counts_by_its_degrees_above_32(self):
        at = lambda f, first=None: {"days": 10.0, "f": f, "first_f": first, "kj40_hours": None}  # noqa: E731
        self.assertAlmostEqual(x.lab_days("rule", at(73)), 10)
        self.assertAlmostEqual(x.lab_days("rule", at(52.5)), 5)
        self.assertAlmostEqual(x.lab_days("datum_14f", at(43.5)), 5)
        self.assertAlmostEqual(x.lab_days("no_correction", at(43.5)), 10)
        self.assertAlmostEqual(x.lab_days("kj_41_5", at(73)), 10)
        # Arrhenius's rule by hand: 41,500 J/mol between 283.15 K and 295.93 K.
        self.assertAlmostEqual(x.speed(50), math.exp(-41500 / 8.314 * (1 / 283.15 - 1 / 295.9278)), 5)
        # A mortar that was kept at 41 °F until its mean is halfway to 73.4 °F was there for half of the time.
        half = x.lab_days("kj_41_5", at((41 + 73.4) / 2, 41.0))
        self.assertAlmostEqual(half, 5 * x.speed(41) + 5 * x.speed(73.4))

    def test_wades_late_temperatures_are_the_middle_of_his_tanks(self):
        # From the last test but two on, the degrees that are added are 47.5 or 98 for each day.
        seen = 0
        for (document, mix), m in MIXES.items():
            for side, middle in (("colder", 47.5), ("hotter", 98)):
                late = [t for t in m["tests"] if document == "WADE" and t["cured"] == side][-3:]
                for a, b in zip(late, late[1:]):
                    added = (b["f"] * b["days"] - a["f"] * a["days"]) / (b["days"] - a["days"])
                    self.assertAlmostEqual(added, middle, delta=0.3, msg=(mix, side))
                    seen += 1
        self.assertEqual(seen, 52)

    def test_the_curve_is_straight_against_the_logarithm_of_age(self):
        lab = [(1.0, 1000.0), (4.0, 3000.0), (28.0, 5000.0)]
        self.assertAlmostEqual(x.read(lab, 2), 2000)
        self.assertEqual((x.read(lab, 1), x.read(lab, 28)), (1000, 5000))
        self.assertEqual((x.read(lab, 0.99), x.read(lab, 28.01)), (None, None))

    def test_the_whole_number_logarithm(self):
        for n, d in ((1, 1), (2, 1), (3, 2), (28, 1), (6124, 5), (10**12, 10**9 + 7), (999_999, 500_000)):
            self.assertLess(abs(x.ln(n, d) - math.log(n / d) * ONE), 40, (n, d))


class Checks(unittest.TestCase):
    def test_every_answer_lies_in_the_range_that_is_named(self):
        for r in ROWS:
            self.assertTrue(TESTED["concrete_f"][0] <= r["f"] <= TESTED["concrete_f"][1])
            self.assertGreaterEqual(r["share"], int(TABLE["rule"]["floor_percent"]))
            self.assertFalse(r["f"] >= 80 and r["share"] > 90, r)
        self.assertEqual(int(CHECKS["tests"]), sum(r["kind"] != "in_place" for r in ROWS))

    def test_which_tests_judge(self):
        kinds = {}
        for r in ROWS:
            kinds.setdefault(r["kind"], []).append((r["document"], r["test"]["cured"]))
        self.assertEqual(set(kinds["in_place"]), {("NIXON", way) for way in
                                                  ("core", "pullout, top", "pullout, side", "pullout, bottom")})
        self.assertEqual(set(kinds["judged_on"]), {
            ("NBSIR-81-2244", "moved from 5 C"), ("NBSIR-81-2244", "moved from 32 C"),
            *(("NIXON", way) for way in ("water tank", "water tank, 4x8", "sand pit", "in the slab", "other loads"))})
        self.assertEqual(kinds["judged_on"].count(("NIXON", "other loads")), 7)
        self.assertEqual(set(kinds["chosen_on"]), {(document, side) for side in ("colder", "hotter") for document in
                                                   ("WADE", "NISTIR-4819", "NBSIR-81-2244", "NRMCA-2008")})

    def test_it_passes_what_was_written_down_before_it_was_judged(self):
        judged = [r["rule"] for r in ROWS if r["kind"] == "judged_on"]
        self.assertLessEqual(off(judged), 20)
        self.assertLessEqual(sum(e > HALF for e in judged), len(judged) / 10)
        for rule, said in CHECKS["judged_on"].items():
            self.assertEqual(said["off"], f"{off([r[rule] for r in ROWS if r['kind'] == 'judged_on']):.1f}")
            self.assertEqual(int(said["tests"]), len(judged))
        # The texts say that these tests do not speak for the rule, not even over plain days.
        self.assertLess(float(CHECKS["judged_on"]["no_correction"]["off"]), float(CHECKS["judged_on"]["rule"]["off"]))

    def test_eight_of_ten_tests_lie_in_the_range(self):
        errors = [r["rule"] for r in ROWS if r["kind"] != "in_place"]
        self.assertGreaterEqual(sum(abs(e) <= HALF for e in errors), 0.8 * len(errors))
        self.assertEqual(int(CHECKS["less_than_low_end"]), sum(e > HALF for e in errors))
        self.assertLess(int(CHECKS["less_than_low_end"]), 0.05 * len(errors))

    def test_the_rule_was_chosen_for_promising_too_much_less_often(self):
        rows = {(r["tests_of"], r["side"], r["rule"]): r for r in CHECKS["by_rule"]}
        cold = lambda rule: int(rows["chosen_on", "cold", rule]["less_than_low_end"])  # noqa: E731
        self.assertLess(cold("rule"), cold("kj_41_5"))
        self.assertLess(cold("kj_41_5"), cold("datum_14f"))
        self.assertLess(cold("datum_14f"), cold("no_correction"))
        # It is no nearer than the two others, and in the cold deck it was the farthest off; the texts say so.
        others = [float(rows["chosen_on", "cold", rule]["off"]) for rule in ("datum_14f", "kj_41_5")]
        self.assertLess(abs(float(rows["chosen_on", "cold", "rule"]["off"]) - min(others)), 2)
        # The numbers that README, the plan and the command's own words name.
        named = {rule: (rows["chosen_on", "cold", rule]["off"], cold(rule)) for rule in x.RULES}
        self.assertEqual(named, {"rule": ("14.8", 2), "datum_14f": ("16.1", 23), "kj_41_5": ("14.0", 7),
                                 "no_correction": ("25.3", 42)})
        few = rows["judged_on", "cold", "rule"]
        self.assertEqual((few["tests"], few["mean"], rows["chosen_on", "cold", "rule"]["tests"]), ("9", "-13.0", "113"))
        self.assertEqual([r["off"] for r in CHECKS["by_share"][:2]], ["42.3", "19.5"])
        late = {rule: float(rows["judged_on", "cold", rule]["off"]) for rule in x.RULES}
        self.assertEqual(max(late, key=late.get), "rule")
        self.assertLess(float(rows["judged_on", "cold", "rule"]["mean"]), 0)

    def test_what_the_limitation_says_of_mixes_warmth_and_the_decks(self):
        means = {m["mix"]: float(m["cold"]["mean"]) for m in TABLE["mixes"] if m["cold"]}
        self.assertEqual((min(means.values()), max(means.values())), (-27.6, 16.2))
        self.assertEqual(max(means, key=means.get), "35% FA-A trial 2")
        # Warm tests above the limit are left out because many of them never came up to it.
        late, less = CHECKS["warm_end"], 0
        found = []
        for (document, _), m in MIXES.items():
            for t in m["tests"]:
                if t["cured"].startswith(("core", "pullout")) or not 80 <= t["f"] <= 106:
                    continue
                told = x.read(m["lab"], min(t["days"] * (t["f"] - 32) / 41, m["lab"][-1][0]))
                at_28 = x.read(m["lab"], min(28, m["lab"][-1][0]))
                if told and told > 0.9 * at_28:
                    found.append(math.log(told / t["psi"]))
                    less += t["psi"] < 0.9 * at_28
        self.assertEqual((late["tests"], late["less_than_the_limit"], late["off"]),
                         (str(len(found)), str(less), f"{off(found):.1f}"))
        self.assertEqual((len(found), less), (46, 19))
        decks = {(r["mix"], r["way"]): float(r["mean"]) for r in CHECKS["in_place"]}
        self.assertAlmostEqual(math.exp(-decks["deck, warm", "core"] / 100), 0.75, 1)
        for way in ("top", "side", "bottom"):
            self.assertTrue(5 < decks["deck, warm", f"pullout, {way}"] < 15)
            self.assertTrue(-15 < decks["deck, cold", f"pullout, {way}"] < -5)

    def test_the_sums_agree(self):
        counted = {}
        for r in CHECKS["by_rule"]:
            counted[r["rule"]] = counted.get(r["rule"], 0) + int(r["tests"])
        self.assertEqual(set(counted.values()), {int(CHECKS["tests"])})
        self.assertEqual(sum(int(m["tests"]) for m in TABLE["mixes"]), int(CHECKS["tests"]))
        above = [r for r in CHECKS["by_share"] if int(r["told_percent_of_28_days"][0]) >= x.FLOOR]
        warm = sum(r["f"] >= 80 and r["share"] > 90 and r["kind"] != "in_place" for r in x.asked(MIXES, 0, 200))
        self.assertEqual(sum(int(r["tests"]) for r in above), int(CHECKS["tests"]) + warm)

    def test_below_the_floor_the_rule_fails(self):
        low, *_, high = CHECKS["by_share"]
        self.assertGreater(float(low["off"]), 2.5 * float(high["off"]))
        self.assertGreater(int(low["less_than_low_end"]), 0.4 * int(low["tests"]))

    def test_fewer_tests_in_the_laboratory_cost_little(self):
        for r in CHECKS["fewer_lab_tests"]:
            self.assertLess(float(r["off"]), 18, r)
        lab = [(1.0, 10.0), (2.1, 20.0), (7.1, 30.0), (14.0, 40.0), (28.1, 50.0)]
        self.assertEqual(x.thinned(lab, (1, 7, 28)), [lab[0], lab[2], lab[4]])

    def test_the_table_of_times(self):
        rows = {r["concrete_f"]: r for r in TABLE["times_as_long"]}
        self.assertEqual(rows["50"]["rule"], "2.28")
        self.assertEqual({rows["73"][rule] for rule in ("rule", "datum_14f", "kj_41_5")}, {"1.00"})
        self.assertEqual(len(TABLE["speeds"]), x.HOTTEST - x.COLDEST + 1)
        self.assertEqual(TABLE["speeds"][73 - x.COLDEST], "1000000")


class Answers(unittest.TestCase):
    def test_the_answer_is_the_sum_of_the_days(self):
        # 3,000 psi: between 3 and 7 days, 100/1130 of the way on the logarithm of age.
        days = 3 * (7 / 3) ** (100 / 1130)
        self.assertEqual(hours(ask(), "in_lab"), math.ceil(24 * days))
        for f in (41, 50, 66, 73, 88, 106):
            self.assertEqual(hours(ask(f=f), "expected"), math.ceil(24 * days * 41 / (f - 32)), f)
        said = ask(daily="70,62,55,50")
        ripe = 0
        for hour in range(1, hours(said, "expected") + 1):
            before, ripe = ripe, ripe + (70, 62, 55, 50)[min((hour - 1) // 24, 3)] - 32
        self.assertTrue(before < 24 * 41 * days <= ripe)

    def test_the_low_end_leaves_room_for_18_percent_less(self):
        said = ask(need=3000)
        same = ask(need=math.ceil(3000 * math.exp(HALF)))
        self.assertLessEqual(abs(hours(said, "low_end") - hours(same, "expected")), 1)

    def test_at_most_only_where_nothing_was_told_before(self):
        self.assertTrue(ask(need=300)["expected"]["at_most"])
        self.assertEqual(ask(need=300)["expected"], ask(need=2100)["expected"])
        self.assertFalse(ask(need=2300)["expected"]["at_most"])
        # The laboratory's own curve has no floor.
        self.assertEqual(hours(ask(need=1550), "in_lab"), 24)
        self.assertLess(hours(ask(need=2000), "in_lab"), hours(ask(need=2000, f=73), "expected"))

    def test_nothing_is_told_beyond_the_last_test(self):
        # Its own strength is reached at its age, 28 * 41 / (F - 32) days, in whatever hour that falls.
        for f in (41, 45, 50, 55, 60, 65, 70, 73):
            said = ask(need=5500, f=f)
            self.assertEqual(hours(said, "expected"), math.ceil(24 * 28 * 41 / (f - 32)), f)
            self.assertIsNone(said["low_end"])
            self.assertIsNotNone(ask(need=4503, f=f)["low_end"])
            self.assertIsNone(ask(need=4504, f=f)["low_end"])  # 18% less than 5,500 are 4,503
        self.assertEqual({r["lab_days"] for r in ask(f=73)["by_day"]}, {f"{day}.0" for day in (*range(2, 15), 21, 28)})

    def test_warm_concrete_is_told_no_more_than_nine_tenths(self):
        for warm in ({"f": 80}, {"f": 106}, {"daily": "60,80,50"}):
            self.assertIsNotNone(ask(need=4950, **warm)["expected"])
            self.assertIsNone(ask(need=4951, **warm)["expected"])
            self.assertIsNone(ask(need=4053, **warm)["low_end"])
            self.assertIsNotNone(ask(need=4052, **warm)["low_end"])
            self.assertLessEqual(max(int(r["expected_psi"]) for r in ask(need=3000, **warm)["by_day"]), 4950)
        self.assertIsNotNone(ask(need=5500, f=79)["expected"])
        self.assertEqual(ask(need=5000, f=90)["in_lab"], ask(need=5000, f=60)["in_lab"])  # the laboratory has no limit

    def test_what_the_other_rules_say(self):
        days = 3 * (7 / 3) ** (100 / 1130)
        for f in (45, 60, 95):
            others = ask(f=f)["other_rules"]
            self.assertLessEqual(abs(hours(others, "datum_14f") - 24 * days * 59 / (f - 14)), 1)
            self.assertLessEqual(abs(hours(others, "kj_41_5") - 24 * days / x.speed(f)), 1)

    def test_the_days_that_are_listed_agree_with_the_ages(self):
        chance = random.Random(43)
        for _ in range(40):
            f = chance.randrange(41, 107)
            need = chance.randrange(2300, 5400 if f < 80 else 4950)
            said = ask(need=need, f=f)
            for key, column in (("expected", "expected_psi"), ("low_end", "low_end_psi")):
                for row in said["by_day"]:
                    reached = said[key] is not None and 24 * int(row["day"]) >= hours(said, key)
                    if abs(int(row[column]) - need) > 10:
                        self.assertEqual(int(row[column]) >= need, reached, (need, f, key, row))

    def test_days_are_rounded_up(self):
        self.assertEqual(x.age(24, False)["days"], "1.0")
        self.assertEqual(x.age(25, False)["days"], "1.1")
        self.assertEqual(x.age(177, False)["days"], "7.4")

    def test_the_answers_for_the_command_are_these(self):
        told = json.loads(x.ANSWERS.read_text(encoding="utf-8"))
        self.assertEqual(len(told), len(x.ASKED))
        for one, args in zip(told, x.ASKED):
            self.assertEqual(one["data"], x.answer(TABLE, args), args)


class File(unittest.TestCase):
    def test_the_table_is_what_the_tests_give(self):
        self.assertEqual(x.encode(x.build()), x.TABLE.read_bytes())
        self.assertEqual(x.answers(TABLE), x.ANSWERS.read_bytes())

    def test_the_stored_papers_are_the_ones_that_the_table_names(self):
        papers = Path.home() / ".local/share/franken_concrete/papers"
        names = ("wade_2005_maturity", "nixon_2006_maturity_field", "nistir_4819", "nbsir_81_2244", "nrmca_hvfac_2008")
        found = {hashlib.sha256(path.read_bytes()).hexdigest()
                 for path in (papers / f"{name}.pdf" for name in names) if path.exists()}
        named = {row["sha256"] for row in TABLE["sources"].values()}
        if not found & named:
            self.skipTest("the papers are not on this machine")
        self.assertEqual(named - found, set())


if __name__ == "__main__":
    unittest.main()
