#!/usr/bin/env python3
"""Tests of tools/twin/setting_table.py: when concrete sets that is not at 73 °F."""

import copy
import csv
import hashlib
import importlib.util
import json
import math
from pathlib import Path
import re
import sys
import tomllib
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("setting_table", HERE / "setting_table.py")
x = importlib.util.module_from_spec(spec)
sys.modules["setting_table"] = x
spec.loader.exec_module(x)

TABLE = json.loads(x.TABLE.read_text(encoding="utf-8"))
CHECKS = TABLE["checks"]
TESTS = x.tests()
PAIRS = x.pairs(TESTS)


def ask(lab="4.7:6.3", **given):
    return x.answer(TABLE, {"lab": lab, **{name.replace("_", "-"): value for name, value in given.items()}})


def initial(said):
    return float(said["initial_hours"])


class Measurements(unittest.TestCase):
    def test_every_row_is_read_once(self):
        lines = x.TESTS.read_text(encoding="utf-8").splitlines()
        self.assertEqual((len(lines) - 1, len(TESTS)), (173, 173))
        self.assertEqual({t["document"] for t in TESTS} | {"NRMCA-CIP-27"}, set(TABLE["sources"]))
        labs = [(t["document"], t["mix"]) for t in TESTS if t["made"] == "lab"]
        self.assertEqual((len(labs), len(set(labs))), (55, 55))
        self.assertIsNone(re.search(r"[\w.+-]+@[\w-]+\.\w", "\n".join(lines)))
        for t in TESTS:
            if "final" in t:
                self.assertLess(t["initial"][0], t["final"][0], t["mix"])

    def test_the_numbers_are_those_that_were_compared_with_the_documents(self):
        # A wrong digit would hardly show in the errors. After a change, compare the rows with their document again.
        for path, digest in ((x.TESTS, "98e2edc4708f7c6d3b720de970be41543455fe5c079719506d0f66c896885a2d"),
                             (x.HISTORIES, "9878e20a220a969a633d288dc6a0aafec4e38e30e373252fd8d95ed55112f900")):
            self.assertEqual(hashlib.sha256(path.read_bytes()).hexdigest(), digest, path.name)

    def test_the_temperatures_that_were_worked_back_are_those_that_the_authors_aimed_at(self):
        # Weakley mixed at about 10, 23 and 35 °C and kept the cold and hot mortar in chambers.
        middle = {"lab": (69, 79), "cold": (46, 52), "hot": (85, 94)}
        for t in TESTS:
            if t["document"] == "WEAKLEY":
                kind = "lab" if t["made"] == "lab" else "cold" if t["final"][0] > 9 else "hot"
                for name in x.SETS:
                    self.assertTrue(middle[kind][0] < t[name][1] < middle[kind][1], (t["mix"], kind, t[name]))
            if t["document"] == "TX-0-1700-2" and t["made"] == "site":
                self.assertTrue(78 < t["initial"][1] < 104, t)

    def test_carinos_hours_are_those_of_the_reports_figure(self):
        # Figure 4.1 shows ages at initial set in days, read by eye.
        days = {("high w/c", 41): .48, ("high w/c", 73.4): .235, ("high w/c", 109.4): .12, ("low w/c", 41): .38,
                ("low w/c", 73.4): .19, ("low w/c", 109.4): .10}
        found = {(t["mix"], round(t["initial"][1], 1)): t["initial"][0] / 24 for t in TESTS
                 if t["document"] == "NBSIR-81-2244"}
        for key, read in days.items():
            self.assertAlmostEqual(found[key], read, delta=0.02)

    def test_the_pavement_of_texas_is_colder_in_winter_and_starts_with_the_mixing(self):
        with open(x.TESTS, newline="", encoding="utf-8") as file:
            curves = {row["history"] for row in csv.DictReader(file)}
        self.assertEqual(curves, {"", "cold", "medium", "hot", "keith_cold", "keith_room", "keith_hot"})
        cold, medium, hot = (next(t["initial"][1] for t in TESTS if t["document"] == "TX-0-5550-1"
                                  and abs(t["initial"][0] - h) < .001) for h in (10.68, 6.0, 4.03))
        self.assertEqual({len(c) for c in (cold, medium, hot)}, {49})
        self.assertTrue(all(a < b < c for a, b, c in zip(cold, medium, hot)))


    def test_seventeen_of_keiths_mixes_have_the_mean_temperature_of_the_three_that_are_shown(self):
        shown, taken = {}, {}
        with open(x.TESTS, newline="", encoding="utf-8") as file:
            rows = [row for row in csv.DictReader(file) if row["document"] == "KEITH"]
        tests = [t for t in TESTS if t["document"] == "KEITH"]
        self.assertEqual((len(rows), len(tests)), (60, 60))
        for i, (row, test) in enumerate(zip(rows, tests)):
            self.assertEqual((row["mix"], row["made"]), (test["mix"], ("lab", "test", "test")[i % 3]))
            for name in x.SETS:
                hours, warmth = test[name]
                if isinstance(warmth, list):
                    # The mean of the straight lines between the full hours.
                    steps = [(k + .5) * hours / 200 for k in range(200)]
                    warmth = sum(warmth[int(t)] + (warmth[int(t) + 1] - warmth[int(t)]) * (t - int(t))
                                 for t in steps) / 200
                (taken if row["celsius"] else shown).setdefault((i % 3, name), []).append(warmth)
        self.assertEqual({len(v) for v in shown.values()} | {len(v) for v in taken.values()}, {3, 17})
        for key, found in shown.items():
            self.assertEqual(len(set(taken[key])), 1)
            self.assertAlmostEqual(taken[key][0], sum(found) / 3, delta=0.5)
            self.assertLess(max(found) - min(found), 5.5, key)

    def test_the_same_ten_mixes_had_both_of_keiths_cements(self):
        mixes = {t["mix"] for t in TESTS if t["document"] == "KEITH"}
        plain = lambda mark: {re.sub(f"-?{mark}-?", "", m) for m in mixes if mark in m}  # noqa: E731
        self.assertEqual(plain("LA"), plain("HA"))
        self.assertEqual(len(plain("LA")), 10)


class Rule(unittest.TestCase):
    def test_no_other_number_has_a_smaller_error(self):
        self.assertEqual(x.best(PAIRS), x.KJ)
        self.assertEqual(int(TABLE["rule"]["kj_per_mol"]), x.KJ)
        self.assertIn(f"exp(-{x.KJ},000 / 8.314", x.__doc__)
        self.assertLess(x.score("rule", PAIRS), min(x.score(rule, PAIRS) for rule in x.RULES[1:]))

    def test_a_planted_number_is_found_again(self):
        for kj in (22, 36, 41):
            planted = copy.deepcopy(PAIRS)
            for p in planted:
                p["hours"] = x.told(kj, p)
            self.assertEqual(x.best(planted), kj)
            self.assertAlmostEqual(x.score(kj, planted), 0, 9)

    def test_making_up_hours_undoes_counting_them(self):
        curve = [60.0, 52.0, 47.5, 45.0, 44.0, 50.0, 71.0, 90.0, 95.0]
        for rule in x.RULES:
            for hours in (0.4, 1.0, 3.3, 7.9):
                self.assertAlmostEqual(x.when(rule, curve, x.ripe(rule, curve, hours)), hours, 1)
                self.assertAlmostEqual(x.when(rule, 50.0, x.ripe(rule, 50.0, hours)), hours, 9)

    def test_twenty_degrees_double_the_time_by_the_rule_of_thumb_and_not_by_this_one(self):
        self.assertAlmostEqual(x.pace("double_per_20f", 53), 0.5, 12)
        self.assertAlmostEqual(1 / x.pace("rule", 53), 1.61, 2)
        self.assertAlmostEqual(x.pace("rule", 73), 1, 12)

    def test_a_document_is_judged_by_the_others(self):
        for row in CHECKS["by_document"]:
            rest = [p for p in PAIRS if p["document"] != row["document"]]
            kj = x.best(rest)
            self.assertEqual(row["left_out"]["kj_per_mol"], str(kj))
            mine = [x.error(kj, p) for p in PAIRS if p["document"] == row["document"]]
            self.assertEqual(row["left_out"]["off"], x.decimal(100 * x.root(mine)))
            self.assertIn(kj, (29, 30, 31))
            half = math.log(int(row["left_out"]["range_percent"]) / 100)
            self.assertEqual(row["left_out"]["in_range"], str(sum(abs(e) <= half for e in mine)))
        self.assertEqual(sum(int(row["tests"]) for row in CHECKS["by_document"]), len(PAIRS))

    def test_the_range_is_the_narrowest_that_holds_nine_of_ten_in_each_group(self):
        def least(width):
            groups = {}
            for p in PAIRS:
                held = abs(x.error("rule", p)) <= math.log(width / 100)
                groups.setdefault((p["set"], p["f"] < 73), []).append(held)
            self.assertEqual(len(groups), 4)
            return min(sum(held) / len(held) for held in groups.values())
        self.assertGreaterEqual(least(x.WIDTH), 0.9)
        self.assertLess(least(x.WIDTH - 5), 0.9)
        self.assertEqual(x.narrowest(x.KJ, PAIRS), x.WIDTH)
        for row in CHECKS["by_side"]:
            self.assertGreaterEqual(int(row["in_range"]) / int(row["tests"]), 0.9)

    def test_the_time_between_the_sets_leaves_its_range_once_in_twenty_at_each_end(self):
        self.assertEqual(x.gap_ends(PAIRS), x.GAP)
        for row in CHECKS["between"]:
            for end in ("shorter_than_range", "longer_than_range"):
                self.assertLessEqual(int(row[end]) / int(row["tests"]), 0.05)
        planted = copy.deepcopy(PAIRS)
        for p in planted:
            p["hours"] = x.told("rule", p)
        self.assertEqual(x.gap_ends(planted), (100, 100))

    def test_two_numbers_are_worth_less_than_a_point(self):
        for name, row in CHECKS["two_numbers"].items():
            self.assertLessEqual(float(row["off"]), float(CHECKS["all"]["rule"]["off"]), name)
            self.assertLess(float(CHECKS["left_out"]) - float(row["left_out"]), 1, name)
        # The same number twice is the one number.
        some = [p for p in PAIRS if p["document"] in ("TX-0-5550-1", "EREN")]
        for p in some:
            self.assertAlmostEqual(x.error((30, 30), p), x.error(30, p), 12)

    def test_counts_add_up(self):
        for some in [CHECKS["in_laboratories"], CHECKS["at_paving_sites"], *CHECKS["by_document"], *CHECKS["by_side"],
                     *CHECKS["keiths_cements"]]:
            self.assertEqual(int(some["tests"]),
                             sum(int(some[key]) for key in ("in_range", "sooner_than_range", "later_than_range")))
        for some in CHECKS["between"]:
            self.assertEqual(int(some["tests"]),
                             sum(int(some[key]) for key in ("in_range", "shorter_than_range", "longer_than_range")))
        self.assertEqual(int(CHECKS["in_range"]), sum(int(row["in_range"]) for row in CHECKS["by_side"]))
        self.assertEqual(int(CHECKS["left_out_in_range"]),
                         sum(int(row["left_out"]["in_range"]) for row in CHECKS["by_document"]))
        both = [int(CHECKS[key]["tests"]) for key in ("in_laboratories", "at_paving_sites")]
        self.assertEqual(sum(both), len(PAIRS))
        self.assertEqual(sum(int(row["tests"]) for row in CHECKS["by_side"]), len(PAIRS))


class Answers(unittest.TestCase):
    def test_the_files_are_what_the_documents_give(self):
        table = x.build()
        self.assertEqual(x.TABLE.read_bytes(), x.encode(table))
        self.assertEqual(x.ANSWERS.read_bytes(), x.answers(table))

    def test_whole_numbers_say_what_floating_point_says(self):
        for args in x.ASKED:
            if "concrete-f" not in args and "hourly-f" not in args:
                continue
            said = x.answer(TABLE, args)
            warmth = [int(f) for f in (args.get("concrete-f") or args["hourly-f"]).split(",")]
            for rule, row in [("rule", said["expected"]), *said["other_rules"].items()]:
                for name, lab in zip(x.SETS, args["lab"].split(":")):
                    need, hour = float(lab) * x.pace(rule, int(args.get("lab-f", 73))), 0
                    while need > x.pace(rule, warmth[min(hour, len(warmth) - 1)]):
                        need -= x.pace(rule, warmth[min(hour, len(warmth) - 1)])
                        hour += 1
                    hours = hour + need / x.pace(rule, warmth[min(hour, len(warmth) - 1)])
                    self.assertAlmostEqual(float(row[f"{name}_hours"]), hours, delta=0.0501)

    def test_colder_is_later(self):
        times = [initial(ask(concrete_f=str(f))["expected"]) for f in range(41, 122)]
        self.assertTrue(all(a >= b for a, b in zip(times, times[1:])))
        self.assertGreater(times[0], 5 * times[-1])

    def test_at_the_laboratorys_own_temperature_nothing_changes(self):
        for f in ("68", "73", "78"):
            said = ask(lab_f=f, concrete_f=f)
            for row in (said["expected"], *said["other_rules"].values()):
                self.assertEqual(list(row.values()), ["4.7", "6.3"])
            self.assertEqual(said["between_hours"]["expected"], "1.6")

    def test_the_range_encloses_what_is_expected(self):
        for args in x.ASKED[1:]:
            said = x.answer(TABLE, args)
            low, middle, high = (initial(said[key]) for key in ("earliest", "expected", "latest"))
            self.assertTrue(low < middle < high)
            if "concrete-f" in args:
                self.assertAlmostEqual(high / middle, x.WIDTH / 100, delta=0.05)
                self.assertAlmostEqual(middle / low, x.WIDTH / 100, delta=0.06)
            gap = {key: float(value) for key, value in said["between_hours"].items()}
            self.assertTrue(gap["shortest"] < gap["expected"] < gap["longest"])
            sets = [float(said["expected"][f"{name}_hours"]) for name in x.SETS]
            self.assertAlmostEqual(gap["expected"], sets[1] - sets[0], 9)

    def test_the_last_temperature_holds_on(self):
        self.assertEqual(ask(hourly_f="60,50")["expected"], ask(hourly_f="60" + ",50" * 40)["expected"])
        self.assertEqual(ask(hourly_f="50")["expected"], ask(concrete_f="50")["expected"])
        between = initial(ask(hourly_f="73,50")["expected"])
        self.assertTrue(4.7 < between < initial(ask(concrete_f="50")["expected"]))

    def test_without_a_temperature_there_is_only_the_table(self):
        said = ask()
        self.assertEqual([key for key, value in said.items() if value is None],
                         ["concrete_f", "expected", "earliest", "latest", "between_hours", "other_rules"])
        for row in said["by_temperature"]:
            same = ask(concrete_f=row["concrete_f"])["expected"]
            self.assertEqual({"concrete_f": row["concrete_f"], **same}, row)

    def test_the_words_in_the_registry_have_the_numbers_of_the_table(self):
        with open(x.ROOT / "registries/verbs.toml", "rb") as file:
            verb = next(v for v in tomllib.load(file)["verb"] if v["name"] == "mix setting")
        ends = {row["input"]: (row["least"], row["most"]) for row in TABLE["tested"]}
        lab, lab_f, one, *_ = verb["arguments"]
        self.assertIn("{} to {} and {} to {}".format(*ends["initial_hours"], *ends["final_hours"]), lab)
        self.assertIn("{} to {};".format(*ends["lab_f"]), lab_f)
        self.assertIn("{} to {};".format(*ends["concrete_f"]), one)
        # So do its warnings, and those in the program's `limitation`.
        limits = (x.ROOT / "crates/fconc-cli/src/app/setting.rs").read_text(encoding="utf-8")
        for words in (verb["mistakes"][1], limits):
            self.assertIn("about a seventh sooner", words)
        self.assertAlmostEqual(1 - math.exp(-float(CHECKS["at_paving_sites"]["mean"]) / 100), 1 / 7, delta=0.01)
        for words in (verb["mistakes"][2], limits):
            self.assertIn("1.2 to 1.4 times as long", words)
        cold = next(row for row in CHECKS["keiths_cements"] if (row["cement"][0], row["side"]) == ("1", "colder"))
        self.assertAlmostEqual(math.exp(-float(cold["mean"]) / 100), 1.4, delta=0.05)
        self.assertEqual((cold["tests"], cold["later_than_range"]), ("20", "4"))
        # The one of them whose temperature the thesis shows took 1.2 times as long.
        shown = [x.error("rule", p) for p in PAIRS if p["mix"] == "HA-50FA-1%" and p["f"] < 73]
        self.assertAlmostEqual(math.exp(-sum(shown) / 2), 1.2, delta=0.05)
        warm = CHECKS["between"][1]
        self.assertIn(f"shorter than told in {warm['shorter_than_told']} of {warm['tests']} tests", limits)


if __name__ == "__main__":
    unittest.main()
