#!/usr/bin/env python3
"""Tests of tools/twin/mix_table.py: what a changed mix does to the strength of concrete at 28 days."""

import copy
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
spec = importlib.util.spec_from_file_location("mix_table", HERE / "mix_table.py")
x = importlib.util.module_from_spec(spec)
sys.modules["mix_table"] = x
spec.loader.exec_module(x)

ONE = x.ONE
TABLE = json.loads(x.TABLE.read_text(encoding="utf-8"))
CHECKS = TABLE["checks"]
KNOWN = x.yeh()
BY_STUDY, LEFT_OUT = x.studies(KNOWN)
BOX, US = x.boxcrete(), x.reports()
RULE = tuple(int(n) for n in (TABLE["rule"]["water"].replace(".", ""), TABLE["rule"]["slag_percent"],
                              TABLE["rule"]["ash_percent"]))
WIDTH = {key: round(100 * float(part)) for key, part in TABLE["width"].items()}
BLENDS, PLAIN = ((WIDTH[key], WIDTH["of_change"]) for key in ("blends", "cement_alone"))
TESTED = {row["input"]: (float(row["least"]), float(row["most"])) for row in TABLE["tested"]}


class Measurements(unittest.TestCase):
    def test_the_archived_files_are_the_ones_that_the_table_names(self):
        for row in TABLE["sources"].values():
            raw = (x.FOLDER / row["file"]).read_bytes()
            self.assertEqual(hashlib.sha256(raw).hexdigest(), row["sha256"], row["file"])
            self.assertIsNone(re.search(rb"[\w.+-]+@[\w-]+\.\w", raw), row["file"])
        notice = (x.FOLDER / "NOTICE.md").read_text(encoding="utf-8")
        for name, row in TABLE["sources"].items():
            self.assertIn(row["sha256"], notice, name)

    def test_yehs_tests_are_all_read(self):
        rows = next(iter(x.books.xls.sheets((x.FOLDER / "yeh.xls").read_bytes()).values()))
        self.assertEqual(sum(any(row) for row in rows[1:]), 1030)
        self.assertEqual(len(KNOWN), 419)
        first = max(KNOWN, key=lambda m: m["psi"])
        self.assertAlmostEqual(first["psi"] / x.PSI, 81.75, 2)

    def test_no_study_counts_a_mix_of_yehs_or_one_with_silica_fume(self):
        rows = next(iter(x.books.mis.sheets((x.FOLDER / "studies.xlsx").read_bytes()).values()))
        fumed = {tuple(float(row[n] or 0) for n in (1, 7, 5, 2)) for row in rows[1:] if float(row[6] or 0)}
        plain = {tuple(float(row[n] or 0) for n in (1, 7, 5, 2)) for row in rows[1:] if not float(row[6] or 0)}
        for m in (m for group in BY_STUDY.values() for m in group):
            amounts = m["cement"], m["slag"], m["ash"], m["water"]
            self.assertFalse(any(x.alike(m, k) for k in KNOWN))
            self.assertIn(amounts, plain)
            self.assertGreaterEqual(m["slag"] + m["ash"], 0.1 * x.total(m))
        self.assertTrue(fumed)
        self.assertEqual((sum(map(len, BY_STUDY.values())), len(BY_STUDY)), (187, 41))
        self.assertEqual(LEFT_OUT, {"water_unknown": 9, "yehs": 122, "class_c": 10, "other_materials": 11,
                                    "copies": 19})
        self.assertEqual({key: str(n) for key, n in LEFT_OUT.items()}, CHECKS["fitted_on"]["left_out"])
        yehs_own_paper = "https://doi.org/10.1016/S0008-8846(98)00165-3"
        self.assertNotIn(yehs_own_paper, BY_STUDY)

    def test_only_mixes_of_the_same_materials_are_compared(self):
        many = {name: {m["level"] for m in group} for name, group in BY_STUDY.items()}
        told = sorted(map(sorted, (levels for levels in many.values() if levels != {""})))
        self.assertEqual(told, [["100-"], ["100-", "50-"], ["A-100-", "A-50-"], [f"PLC{n}" for n in range(1, 8)]])
        for group in BY_STUDY.values():
            for n, a in enumerate(group):
                self.assertFalse([b for b in group[n + 1:] if a["level"] == b["level"] and x.alike(a, b, 0.01)])
        a, b, c = ({**KNOWN[n], "level": level} for n, level in ((0, "p"), (1, "p"), (2, "q")))
        self.assertEqual(len(x.questions([a, b, c], RULE, RULE)), 2)

    def test_a_study_is_out_if_its_water_is_a_multiple_of_the_cement_alone(self):
        blend = lambda cement, slag, water: (x.mix("s", cement, slag, 0, water, 1), 0)  # noqa: E731
        self.assertTrue(x.water_by_cement([blend(400, 50, 160), blend(300, 150, 120), blend(225, 225, 90)]))
        self.assertFalse(x.water_by_cement([blend(400, 50, 180), blend(300, 150, 180), blend(225, 225, 180)]))
        self.assertFalse(x.water_by_cement([blend(400, 0, 160), blend(400, 100, 160), blend(400, 200, 160)]))
        self.assertFalse(x.water_by_cement([blend(400, 50, 160), blend(360, 40, 144)]))
        for name in ("https://doi.org/10.1016/j.cemconcomp.2012.01.007", "https://doi.org/10.1002/suco.202000061",
                     "https://doi.org/10.1016/j.conbuildmat.2018.03.186"):
            self.assertNotIn(name, BY_STUDY)

    def test_blends_with_less_slag_and_ash_are_not_told_better_than_by_acis_table(self):
        for least, better in ((0.05, False), (0.10, True)):
            mixes = x.studies(KNOWN, least)[0]
            share = lambda m: 1 - m["cement"] / x.total(m)  # noqa: E731
            asked = []
            for group in mixes.values():
                near = [m for m in group if share(m) < least + 0.05 - 1e-9]
                pairs = [(a, b) for a in group for b in group if a is not b and a["level"] == b["level"]
                         and (a in near or b in near)]
                if pairs:
                    rule = x.fit([KNOWN, *(g for g in mixes.values() if g is not group)])
                    asked += [x.question(a, b, rule, rule) for a, b in pairs]
            miss = {way: sum(w * q[way]**2 for w, q in zip(x.weights(asked), asked)) for way in ("rule", "aci")}
            self.assertIs(miss["rule"] < miss["aci"], better, least)

    def test_no_two_studies_are_the_same_tests(self):
        names = sorted(BY_STUDY)
        for n, one in enumerate(names):
            for other in names[n + 1:]:
                same = sum(any(x.alike(m, k) and abs(m["psi"] / k["psi"] - 1) < 0.03 for k in BY_STUDY[other])
                           for m in BY_STUDY[one])
                self.assertLess(2 * same, len(BY_STUDY[one]), (one, other))

    def test_every_blend_of_the_us_reports_has_one_mix_of_cement_alone(self):
        blends = x.from_cement(US, RULE, RULE)
        self.assertEqual(len(blends), 29)
        for kind, old, new, q in blends:
            self.assertEqual((old["slag"], old["ash"]), (0, 0))
            self.assertEqual(kind, {(True, False): "slag", (False, True): "ash", (True, True): "both"}[
                new["slag"] > 0, new["ash"] > 0])
            self.assertEqual(q["study"], new["study"])
        slag = next(m for m in US if m["name"] == "20% slag")
        self.assertAlmostEqual(slag["psi"], (6013 + 5955 + 6059 + 6021 + 5786) / 5)
        self.assertAlmostEqual(next(m for m in US if m["name"] == "60F")["psi"], 12 * x.PSI)
        self.assertEqual([m["air"] for m in US if m["study"] == "nist-2013"], [None] * 3)
        self.assertAlmostEqual(slag["air"], (1.5 + 1.2 + 1.1 + 1.1 + 1.3) / 5)

    def test_a_swap_is_alike_only_if_nothing_else_changed(self):
        rows = {row["mix"]: row for row in TABLE["swaps"]}
        for name, same in (("80TI-20F", True), ("B21", True), ("B18", True), ("20% FA", False), ("40F", False),
                           ("BB03", False), ("BB12", False)):
            self.assertIs(rows[name]["alike"], same, name)
        self.assertEqual((rows["20% FA"]["cementitious_change_percent"], rows["BB03"]["air_points"]), ("-15.5", "+4.5"))
        self.assertEqual((rows["BB12"]["water_ratio_before"], rows["BB12"]["water_ratio"]), ("0.37", "0.32"))
        ash = [row for row in TABLE["swaps"] if row["slag_percent"] == "0"]
        self.assertEqual((len(ash), sum(row["alike"] for row in ash)), (13, 2))


class Fit(unittest.TestCase):
    def test_it_finds_the_numbers_that_a_made_up_world_was_built_with(self):
        dice, groups = random.Random(5), []
        for _ in range(12):
            level, group = 9 + dice.random(), []
            for _ in range(6):
                m = x.mix("s", dice.uniform(150, 400), dice.uniform(0, 200), dice.uniform(0, 150),
                          dice.uniform(140, 200), 0)
                m["psi"] = math.exp(level - 1.75 * x.worth(m, 64, 37))
                group.append(m)
            groups.append(group)
        self.assertEqual(x.fit(groups), (175, 64, 37))
        # The same world, but each study made its mixes with two cements, one a third weaker.
        for group in groups:
            for n, m in enumerate(group):
                m["level"], m["psi"] = ("weak", m["psi"] * 2 / 3) if n % 2 else ("strong", m["psi"])
        self.assertEqual(x.fit(groups), (175, 64, 37))

    def test_no_other_weights_fit_the_real_tests_better(self):
        groups = [KNOWN, *BY_STUDY.values()]
        self.assertEqual(x.fit(groups), RULE)

        def off(slag, ash):
            xx = xy = yy = 0.0
            for group in groups:
                for level in {m["level"] for m in group}:
                    some = [m for m in group if m["level"] == level]
                    a = [-x.worth(m, slag, ash) for m in some]
                    b = [math.log(m["psi"]) for m in some]
                    a, b = ([v - sum(of) / len(of) for v in of] for of in (a, b))
                    w = len(group)**-0.5
                    xx, xy = xx + w * sum(v * v for v in a), xy + w * sum(v * u for v, u in zip(a, b))
                    yy += w * sum(v * v for v in b)
            return yy - xy**2 / xx

        best = off(*RULE[1:])
        for slag in range(0, 161, 10):
            for ash in range(0, 121, 10):
                self.assertLessEqual(best, off(slag, ash), (slag, ash))

    def test_a_study_is_judged_without_itself(self):
        plain = [name for name in sorted(BY_STUDY) if len(BY_STUDY[name]) > 1 and BY_STUDY[name][0]["level"] == ""]
        # A large one, a small one, and one of the two that share eight recipes, of which the other is changed.
        sister = "https://doi.org/10.1016/j.conbuildmat.2010.04.015"
        self.assertEqual(sum(any(x.alike(m, k) for k in BY_STUDY[sister])
                             for m in BY_STUDY["https://doi.org/10.1016/j.conbuildmat.2008.09.015"]), 8)
        for name, changed in ((max(plain, key=lambda n: len(BY_STUDY[n])), None),
                              (min(plain, key=lambda n: len(BY_STUDY[n])), None),
                              ("https://doi.org/10.1016/j.conbuildmat.2008.09.015", sister)):
            before = [q for q in x.left_out(KNOWN, BY_STUDY) if q["study"] == name]
            other = copy.deepcopy(BY_STUDY)
            for n, m in enumerate(other[changed or name]):
                m["psi"] *= 1 + n % 5
            after = [q for q in x.left_out(KNOWN, other) if q["study"] == name]
            self.assertIs([q["true"] for q in before] != [q["true"] for q in after], changed is None)
            for a, b in zip(before, after):
                self.assertAlmostEqual(a["rule"] + a["true"], b["rule"] + b["true"], 12)

    def test_each_kind_of_change_has_eight_of_ten_inside_and_no_narrower_range_does(self):
        left = x.kinds(x.left_out(KNOWN, BY_STUDY))
        box = x.kinds(x.questions(BOX, RULE, RULE), 20)
        self.assertEqual([len(some) for some in (left, box)], [6, 6])
        holds = lambda sets, wide, part: all(x.inside(some, wide) >= part - 1e-9 for some in sets)  # noqa: E731
        (number, of_change), rest = BLENDS, lambda some: [q for name, q in some.items() if name != "large"]
        self.assertTrue(holds(left.values(), BLENDS, 0.8))
        self.assertTrue(holds(box.values(), BLENDS, 0.7))
        self.assertFalse(holds(rest(left), (number - 1, 0), 0.8) and holds(rest(box), (number - 1, 0), 0.7))
        self.assertFalse(holds([left["large"]], (number, of_change - 1), 0.8) and
                         holds([box["large"]], (number, of_change - 1), 0.7))
        by = CHECKS["fitted_on"]
        self.assertEqual([by["range_by_studies"]["blends"], by["range_by_boxcrete"]["blends"]], ["0.19", "0.20"])

    def test_the_range_is_wide_enough_for_changes_from_cement_alone(self):
        ash = [q for kind, _, new, q in x.from_cement(US, RULE, RULE) if kind == "ash" and x.shares(new)[2] < 0.32]
        wisconsin, yehs, _ = x.cement_alone(KNOWN, US, RULE, RULE)
        self.assertEqual((len(ash), len(wisconsin), len(yehs)), (12, 120, 46))
        for less, enough in ((0, True), (1, False)):
            wide = PLAIN[0] - less, 0
            self.assertIs(x.inside(ash, wide) >= 0.8 and x.inside(wisconsin, wide, "aci") >= 0.8, enough)
        self.assertGreaterEqual(x.inside(yehs, PLAIN, "aci"), 0.8)

    def test_every_study_counts_the_same_however_many_pairs_it_has(self):
        asked = [{"study": "many", "rule": 0.05, "true": 0}] * 95 + [{"study": "few", "rule": 0.3, "true": 0}] * 5
        self.assertAlmostEqual(x.inside(asked, (10, 0)), 0.5)
        self.assertEqual(x.narrowest([(asked, "rule")]), 30)
        three_of_four = [{"study": str(n), "rule": 0.3 if n == 3 else 0.05, "true": 0} for n in range(4)]
        self.assertEqual([x.narrowest([(three_of_four, "rule")], part) for part in (0.7, 0.75, 0.8)], [5, 5, 30])
        self.assertEqual(x.narrowest([(three_of_four, "rule")]), 30)
        self.assertEqual(x.half_width({"rule": 0.1, "true": -0.6}, (10, 50)), 0.25 + 1e-9)


class Judges(unittest.TestCase):
    def test_the_table_says_what_the_archived_files_give(self):
        table = x.build()
        self.assertEqual(x.encode(table), x.TABLE.read_bytes())
        self.assertEqual(x.answers(table), x.ANSWERS.read_bytes())

    def test_acis_table_is_met_at_its_rows(self):
        for ratio, psi in x.ACI:
            self.assertAlmostEqual(math.exp(x.aci(float(ratio))), psi, 6)
        self.assertAlmostEqual(math.exp(x.aci(0.445)), math.sqrt(6000 * 5000), 6)
        steps = [x.aci(n / 100) for n in range(20, 100)]
        self.assertEqual(steps, sorted(steps, reverse=True))

    def test_the_same_pair_asked_the_other_way_is_as_far_off(self):
        [there] = [q for q in x.questions(BOX[:2], RULE, RULE) if q["true"] == math.log(BOX[1]["psi"] / BOX[0]["psi"])]
        [back] = [q for q in x.questions(BOX[:2], RULE, RULE) if q is not there and q["true"] != there["true"]]
        for way in ("true", *x.WAYS):
            self.assertAlmostEqual(there[way], -back[way], 12)
        self.assertEqual(there["none"], -there["true"])

    def test_the_command_answers_only_where_the_rule_beat_what_it_had_to(self):
        rivals = "aci", "water_ratio", "none"
        for judge in ("studies", "boxcrete", "cement_to_ash"):
            row = {way: float(CHECKS[judge][way]) for way in x.WAYS}
            self.assertLess(row["rule"], min(row[way] for way in rivals), judge)
            self.assertGreaterEqual(int(CHECKS[judge]["in_range"]), 75, judge)
        for judge in ("cement_alone", "cement_alone_yeh"):  # answered by ACI's table
            row = {way: float(CHECKS[judge][way]) for way in x.WAYS}
            self.assertLess(row["aci"], min(row["rule"], row["none"]), judge)
            self.assertGreaterEqual(int(CHECKS[judge]["in_range"]), 75, judge)
        for judge in ("cement_to_slag", "cement_to_both"):  # these the command refuses
            self.assertGreater(float(CHECKS[judge]["rule"]), float(CHECKS[judge]["none"]), judge)

    def test_slag_from_cement_alone_goes_either_way(self):
        found = [float(s["measured_percent"]) for s in TABLE["swaps"]
                 if s["alike"] and s["slag_percent"] != "0" and s["ash_percent"] == "0"]
        self.assertEqual((len(found), min(found), max(found)), (6, -24.2, 18.7))
        self.assertEqual([CHECKS["cement_to_slag"][key] for key in ("alike", "least_percent", "most_percent")],
                         ["6", "-24.2", "+18.7"])

    def test_what_the_limitation_says_of_weakened_us_mixes(self):
        rows = [CHECKS[judge]["weaker"] for judge in ("boxcrete", "cement_to_ash", "cement_alone")]
        self.assertEqual(max(int(row["below"]) for row in rows), 17)
        self.assertLessEqual(max(int(row["above"]) for row in rows), 1)
        self.assertGreater(min(float(row["mean"]) for row in rows), 5)
        asked = [q for q in x.questions(BOX, RULE, RULE) if q["rule"] + q["true"] <= math.log(0.95)]
        below = sum(q["rule"] > x.half_width(q, BLENDS) for q in asked)
        self.assertEqual((len(asked), round(100 * below / len(asked))), (746, 14))

    def test_the_misses_by_kind_of_change(self):
        rows = {(row["change"], row["judge"]): row for row in CHECKS["by_change"]}
        self.assertEqual(len(rows), 10)
        self.assertEqual([key for key, row in rows.items() if int(row["in_range"]) < 80], [("large", "boxcrete")])
        for (change, judge), row in rows.items():
            if change != "slag_share":
                self.assertLess(float(row["rule"]), min(float(row["aci"]), float(row["none"])), (change, judge))
        slag = rows["slag_share", "studies"]  # and so LIMITATION says that the rule is no help there
        self.assertGreater(float(slag["rule"]), float(slag["aci"]))
        q = x.question(x.mix("a", 300, 200, 0, 200, 5000), x.mix("a", 300, 0, 200, 200, 4000), RULE, RULE)
        self.assertEqual([name for name, keep in x.CHANGES.items() if keep(q)], ["slag_for_ash"])

    def test_the_swap_with_half_ash_is_told_and_not_judged(self):
        [swap] = [row for row in TABLE["swaps"] if row["mix"] == "60F"]
        self.assertEqual((swap["told_percent"], swap["measured_percent"]), ("-56.4", "-74.5"))
        self.assertGreater(float(swap["ash_percent"]), TESTED["ash_percent_from_cement_alone"][1])
        self.assertEqual(CHECKS["cement_to_ash"]["pairs"], "12")

    def test_every_mix_that_counts_lies_in_the_tested_range(self):
        mixes = [m for group in BY_STUDY.values() for m in group] + BOX + US
        seen = {row["input"]: [] for row in TABLE["tested"][:7]}
        for m, yard in ((m, m.get("yard", x.YARD)) for m in mixes):
            water, slag, ash = x.shares(m)
            rows = (("cementitious_lb", x.total(m) * yard), ("water_ratio", water), ("slag_percent", 100 * slag),
                    ("ash_percent", 100 * ash), ("cement_percent", 100 * m["cement"] / x.total(m)))
            if slag + ash == 0:
                rows = ("cement_alone_lb", x.total(m) * yard), ("cement_alone_water_ratio", water)
            for name, asked in rows:
                least, most = TESTED[name]
                seen[name].append(asked)
                self.assertTrue(least <= asked + 1e-6 and asked <= most + 1e-6, (name, asked, m))
        # And the limits are no wider than the mixes; for cement alone Yeh's judged series go further.
        for name, step in (("cementitious_lb", 10), ("water_ratio", 0.01), ("slag_percent", 1), ("ash_percent", 1),
                           ("cement_percent", 1)):
            least, most = TESTED[name]
            self.assertTrue(min(seen[name]) < least + step and max(seen[name]) > most - step, name)
        self.assertEqual((TESTED["cement_percent"][1], TESTED["cement_alone_lb"]), (90, (330, 920)))


class Answers(unittest.TestCase):
    def ask(self, **args):
        return x.answer(TABLE, {name.replace("_", "-"): str(value) for name, value in args.items()})

    def test_the_whole_numbers_of_the_answers_follow_the_rule(self):
        dice = random.Random(11)
        for _ in range(400):
            mixes = []
            for _ in range(2):
                b, slag, ash = dice.randint(420, 1050), dice.choice((0, 0.2, 0.5)), dice.choice((0, 0.1, 0.15))
                part = {"slag": round(b * slag), "ash": round(b * ash)}
                mixes.append({"cement": b - sum(part.values()), **part, "water": round(b * dice.uniform(0.25, 0.68))})
            old, new = mixes
            psi = dice.randint(2000, 12000)
            told = self.ask(psi=psi, **old, **{f"new_{key}": n for key, n in new.items()})
            change = -RULE[0] / 100 * (x.worth(new, *RULE[1:]) - x.worth(old, *RULE[1:]))
            plain = [m["cement"] == x.total(m) for m in mixes]
            self.assertEqual(told["by"], "aci_table" if all(plain) else "rule")
            if all(plain):
                change = x.aci(new["water"] / x.total(new)) - x.aci(old["water"] / x.total(old))
            half = x.half_width({"rule": 0, "true": change}, PLAIN if any(plain) else BLENDS)
            for text, side in ((told["expected_psi"], 0), (told["eight_of_ten_psi"][0], -half),
                               (told["eight_of_ten_psi"][1], half)):
                self.assertAlmostEqual(int(text), psi * math.exp(change + side), delta=5.01 + psi / 10**5)
            aci = psi * math.exp(x.aci(new["water"] / x.total(new)) - x.aci(old["water"] / x.total(old)))
            self.assertAlmostEqual(int(told["aci_table_psi"]), aci, delta=5.01 + psi / 10**5)
            self.assertAlmostEqual(float(told["change_percent"]), 100 * math.expm1(change), delta=0.051)

    def test_no_change_leaves_the_strength(self):
        told = self.ask(cement=500, water=240, psi=5000, need_psi=5000)
        self.assertEqual((told["expected_psi"], told["change_percent"], told["aci_table_psi"]), ("5000", "0.0", "5000"))
        self.assertTrue(told["need"]["expected_reaches"])
        self.assertFalse(told["need"]["low_end_reaches"])
        self.assertEqual(told["need"]["least_for_expected"]["cementitious_lb"], "500")
        self.assertIsNone(told["early"])

    def test_more_water_less_cement_and_more_ash_make_it_weaker(self):
        base = {"cement": 400, "ash": 100, "slag": 50, "water": 230, "psi": 6000}
        for change in ({"new_water": 250}, {"new_cement": 370}, {"new_cement": 350, "new_ash": 150},
                       {"new_cement": 350, "new_slag": 100}):
            self.assertLess(int(self.ask(**base, **change)["expected_psi"]), 6000, change)
        for change in ({"new_water": 210}, {"new_cement": 430}, {"new_ash": 130}):
            self.assertGreater(int(self.ask(**base, **change)["expected_psi"]), 6000, change)

    def test_the_least_cement_is_the_least(self):
        base = {"cement": 420, "slag": 100, "ash": 80, "water": 250, "psi": 6200}
        for need in (4800, 5600, 6200, 7000):
            row = self.ask(**base, need_psi=need)["need"]
            for key, end in (("least_for_expected", 0), ("least_for_low_end", 1)):
                if row[key] is None:
                    continue
                pounds = int(row[key]["cementitious_lb"])

                def reaches(b, end=end):
                    share = b / 600
                    told = self.ask(**{**base, "cement": 42000, "slag": 10000, "ash": 8000, "water": 25000},
                                    new_cement=round(42000 * share), new_slag=round(10000 * share),
                                    new_ash=round(8000 * share), need_psi=need)["need"]
                    return told[("expected_reaches", "low_end_reaches")[end]]

                self.assertTrue(reaches(pounds + 0.2), (need, key))
                if pounds > 420:
                    self.assertFalse(reaches(pounds - 1.2), (need, key))
        self.assertIsNone(self.ask(**base, need_psi=15000)["need"]["least_for_expected"])
        few = self.ask(**base, need_psi=2000)["need"]["least_for_expected"]
        self.assertEqual((few["cementitious_lb"], few["is_fewest_tried"]), ("420", True))
        # From a ratio of 0.62 the least that was tested is 0.40, though 0.24 was tested in other mixes.
        thin = {"cement": 420, "slag": 100, "ash": 80, "water": 372, "psi": 3000}
        reached = self.ask(**thin, new_water=242, need_psi=1000)["need"]
        self.assertGreater(float(reached["least_for_expected"]["water_ratio"]), 0.39)
        most = int(self.ask(**thin, new_water=242)["expected_psi"])
        self.assertIsNotNone(self.ask(**thin, need_psi=most - 50)["need"]["least_for_expected"])
        self.assertIsNone(self.ask(**thin, need_psi=most + 100)["need"]["least_for_expected"])
        wet = self.ask(**{**base, "water": 330}, need_psi=2000)["need"]["least_for_expected"]
        self.assertEqual((wet["cementitious_lb"], wet["water_ratio"], wet["is_fewest_tried"]), ("508", "0.65", True))
        self.assertIs(self.ask(**base, need_psi=6200)["need"]["least_for_expected"]["is_fewest_tried"], False)

    def test_the_early_strengths_are_those_of_mixes_with_as_much_cement(self):
        told = self.ask(cement=300, slag=200, water=210, psi=6000, new_cement=250, new_slag=250)
        self.assertEqual(told["early"]["cement_percent"], ["50", "65"])
        self.assertIsNone(self.ask(cement=375, ash=125, water=210, psi=6000, new_water=220)["early"])
        self.assertEqual(sum(int(row["mixes"]) for row in TABLE["early"]), sum(m["slag"] > 0 for m in BOX))
        some = [m for m in BOX if m["slag"] and 0.5 <= m["cement"] / x.total(m) < 0.65]
        parts = sorted(m["early"][3] / m["psi"] for m in some)
        self.assertEqual(told["early"]["day_3"][::2], [f"{100 * parts[0]:.0f}", f"{100 * parts[-1]:.0f}"])


if __name__ == "__main__":
    unittest.main()
