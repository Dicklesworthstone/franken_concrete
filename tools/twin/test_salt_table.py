#!/usr/bin/env python3
"""Tests of tools/twin/salt_table.py: how deep the sea's salt gets into concrete."""

import importlib.util
import json
import math
from pathlib import Path
import random
import re
import sys
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("salt_table", HERE / "salt_table.py")
x = importlib.util.module_from_spec(spec)
sys.modules["salt_table"] = x
spec.loader.exec_module(x)

TABLE = json.loads(x.TABLE.read_text(encoding="utf-8"))
RULE, CHECKS = TABLE["rule"], TABLE["checks"]
KNOWN, POINTS, CORES = x.mixes(), x.points(), x.cores()
TESTED = {row["input"]: (float(row["least"]), float(row["most"])) for row in TABLE["tested"]}
NUMBERS = [float(RULE[name]) for name in x.NUMBERS]


def row(name, **which):
    found = [r for r in CHECKS[name] if all(r[key] == value for key, value in which.items())]
    assert len(found) == 1, (name, which)
    return found[0]


def ask(**args):
    return x.answer(TABLE, {key.replace("_", "-"): value for key, value in args.items()})


class Measurements(unittest.TestCase):
    def test_numbers_that_were_looked_up_by_hand(self):
        # SBUF 12684, tables 2.1 and 2.2 and appendix 3.
        found = {(r["mix"], r["years"]): (r["coefficient"], r["surface_percent"]) for r in x.rows("coefficients.csv")
                 if r["region"] == "Sweden"}
        self.assertEqual(found["1-35", "10.3"], ("1.13", "4.37"))
        self.assertEqual(found["2-50", "20.65"], ("5.43", "3.49"))
        self.assertEqual(found["H8", "20.65"], ("0.4", "4.26"))
        # H8 has 0.30 of water with a pound of ash counted as 0.3; over all pounds that is 0.30 * 0.86.
        self.assertEqual(KNOWN["Sweden", "H8"], (0.258, 0, 20, 0))
        # Materials 15, 8517, table 7; and the bridges of table 2 in Florida's report.
        zhanjiang = [r["coefficient"] for r in x.rows("coefficients.csv") if r["mix"] == "K60"]
        self.assertEqual(zhanjiang, ["1.16", "0.89"])
        self.assertEqual(KNOWN["Florida", "BLP"], (0.37, 8, 20, 0))
        self.assertEqual(KNOWN["Florida", "BSB piles"], (0.35, 10, 20, 0))
        self.assertEqual(KNOWN["Florida", "BSB cast"], (0.41, 0, 20, 0))
        self.assertEqual(KNOWN["Florida", "DPE"], (0.38, 0, 0, 70))
        # Core 727 of table 5: slice A is missing, and its last sample held 0.19 pounds 3.73 inches deep, in 658 pounds.
        core = [core for core in CORES if core["mix"] == "BSB cast" and not core["crack"]][-1]
        self.assertEqual((core["points"][0], core["points"][-1]), ((4.8, 1.588), (94.7, 0.029)))

    def test_every_core_is_read_once_and_goes_inwards(self):
        self.assertEqual(sum(len(core["points"]) for core in CORES), len(x.rows("profiles.csv")))
        for core in CORES:
            depths = [depth for depth, _ in core["points"]]
            self.assertEqual(depths, sorted(set(depths)), core)
            self.assertIn((core["region"], core["mix"]), KNOWN)
            self.assertEqual(core["faces"], 2 if core["region"] == "Sweden" else 1)
        many = {region: sum(core["region"] == region for core in CORES) for region in x.JUDGED}
        self.assertEqual(many, {"Sweden": 26, "Florida": 127})
        self.assertEqual(sum(bool(core["crack"]) for core in CORES), 41)

    def test_slabs_that_were_made_with_cracks_are_not_among_them(self):
        self.assertFalse({mix for _, mix in KNOWN} & {"94-1", "94-2", "94-3", "94-4"})

    def test_nobody_is_named_in_the_files(self):
        for path in x.DATA.iterdir():
            self.assertIsNone(re.search(r"[\w.+-]+@[\w-]+\.\w", path.read_text(encoding="utf-8")), path)

    def test_each_mix_has_a_coefficient(self):
        self.assertEqual({p[:2] for p in POINTS}, set(KNOWN))
        self.assertEqual(len(TABLE["mixes"]), 40)


class Physics(unittest.TestCase):
    def test_a_slab_that_is_wet_on_both_faces(self):
        """Against steps of finite differences, which know nothing of the series."""
        n, step = 100, 1.0  # mm
        share, theta, dt = [1.0] + [0.0] * (n - 1) + [1.0], 0.0, 0.25
        while theta < 700 - 1e-9:
            share = [1.0, *(share[i] + dt * (share[i - 1] - 2 * share[i] + share[i + 1]) for i in range(1, n)), 1.0]
            theta += dt * step
        for depth in (5, 20, 35, 50):
            self.assertAlmostEqual(x.slab(depth, theta, 2), share[depth], 3)
        # Early on the other face is not felt.
        for depth in (2, 10, 25):
            self.assertAlmostEqual(x.slab(depth, 60, 2), x.slab(depth, 60, 1), 5)
        self.assertGreater(x.slab(50, 700, 2), 1.5 * x.slab(50, 700, 1))

    def test_a_profile_gives_back_its_own_coefficient(self):
        for coefficient, percent, faces in ((0.3, 4.0, 2), (1.7, 2.5, 2), (0.8, 6.0, 1)):
            th = x.theta(coefficient, 19.0)
            core = {"years": 19.0, "faces": faces, "points": [(d, percent * x.slab(d, th, faces))
                                                              for d in (3, 8, 13, 20, 28, 37, 48)]}
            found = x.late(core)
            self.assertAlmostEqual(found[0] / coefficient, 1, 4)
            self.assertAlmostEqual(found[1] / percent, 1, 4)

    def test_the_depth_of_a_level(self):
        points = [(2.0, 1.0), (6.0, 3.0), (10.0, 2.0), (20.0, 0.5), (30.0, 0.1), (75.0, 0.02)]
        low, high = x.fallen(points, 1.0)
        self.assertEqual(low, high)
        self.assertAlmostEqual(low, 10 + 10 * 1.0 / 1.5)
        self.assertEqual(x.fallen(points, 3.5), (0, 0))
        # Between samples that are far apart only the interval is known, and beyond the last one no end.
        self.assertEqual(x.fallen(points, 0.05), (30, 75))
        self.assertEqual(x.fallen(points, 0.02), (75, math.inf))
        # The greatest depth counts, also where a sample nearer to the face had less.
        self.assertEqual(x.fallen([(4.0, 0.3), (11.0, 0.5), (18.0, 0.3)], 0.4), (14.5, 14.5))
        core = {"years": 10.0, "faces": 1}
        depth = x.reached(1.0, core, 0.4, 3.5)
        self.assertAlmostEqual(3.5 * x.slab(depth, x.theta(1.0, 10.0), 1), 0.4, 9)
        self.assertIsNone(x.reached(20.0, {"years": 20.0, "faces": 2}, 0.4, 3.5))

    def test_life_365_against_a_sum_over_the_days(self):
        # D = D28 (28/t)^m from the 28th day on; its manual gives 7.94e-12 m²/s at a water ratio of 0.40 and 20 °C.
        for mix, m in (((0.40, 0, 0, 0), 0.2), ((0.40, 0, 25, 0), 0.4), ((0.40, 0, 0, 70), 0.6)):
            first, years, n = 28 / 365.25, 12.0, 200_000
            steps = (first + years * (i + 0.5) / n for i in range(n))
            mean = 10 ** (-12.06 + 2.4 * 0.4 + 12) * sum((first / t) ** m for t in steps) / n
            self.assertAlmostEqual(x.life_365(mix, years, 20) / mean, 1, 4)


class Rule(unittest.TestCase):
    def test_the_fit_finds_a_rule_that_was_planted(self):
        planted = [0.8, 6.5, -0.6, -1.3, -1.1, 0.45]
        data = [(region, mix, years, x.told(planted, KNOWN[region, mix], years), None)
                for region, mix, years, *_ in POINTS]
        for found, want in zip(x.fit(data, KNOWN, pull=0), planted):
            self.assertAlmostEqual(found, want, 6)
        slow = [(*p[:3], p[3] * p[2] ** (-0.25 * min(KNOWN[p[:2]][2], 30) / 30), None) for p in data]
        for found, want in zip(x.fit(slow, KNOWN, x.slower(True, False), 0), [*planted, 0.25]):
            self.assertAlmostEqual(found, want, 6)

    def test_what_the_pull_towards_zero_does(self):
        """It is felt by the water ratio, and most where Sweden's wide range of ratios is missing."""
        rest = [p for p in POINTS if p[0] != "Sweden"]
        ratio = [f"{x.fit(some, KNOWN, pull=pull)[1]:.1f}" for some in (POINTS, rest) for pull in (x.PULL, 0)]
        self.assertEqual(ratio, ["8.8", "9.7", "10.1", "15.6"])
        free = x.fit(POINTS, KNOWN, pull=0)
        for i, name in ((2, "silica"), (3, "ash"), (4, "slag"), (5, "years")):
            self.assertAlmostEqual(free[i], float(RULE[name]), delta=0.05, msg=name)

    def test_a_mix_counts_once_however_many_cores_it_has(self):
        many = POINTS + [p for p in POINTS if p[1] == "SHB"] * 5
        for a, b in zip(x.fit(POINTS, KNOWN), x.fit(many, KNOWN)):
            self.assertAlmostEqual(a, b, 9)

    def test_a_region_that_is_left_out_is_not_looked_at(self):
        """If Florida's own coefficients were all ten times as great, nothing told about Florida would change."""
        other = [(r, m, y, 10 * d if r == "Florida" else d, s) for r, m, y, d, s in POINTS]
        def said(data):
            return [r for r in x.left_out(data, KNOWN, CORES) if r["region"] == "Florida"]
        self.assertEqual(said(other), said(POINTS))
        self.assertEqual(said(POINTS), [r for r in CHECKS["left_out"] if r["region"] == "Florida"])

    def test_more_water_lets_in_more_and_the_rest_keeps_it_out(self):
        for name, sign in (("water_ratio", 1), ("silica", -1), ("ash", -1), ("slag", -1), ("years", 1)):
            self.assertGreater(sign * float(RULE[name]), 0, name)

    def test_the_inverse_of_erfc(self):
        self.assertEqual(len(TABLE["erfc_inverse"]), 81)
        for level, z in zip(range(20, 101), TABLE["erfc_inverse"]):
            self.assertAlmostEqual(math.erfc(int(z) / x.ONE), level / 100 / float(RULE["surface_percent"]), 8)


class Checks(unittest.TestCase):
    def test_what_the_texts_say(self):
        by_way = {way: [row("left_out", region=region, level_percent="0.4", way=way) for region in x.JUDGED]
                  for way in ("rule", "one_for_all", "life_365")}
        self.assertEqual([r["off"] for r in by_way["rule"]], ["16.0", "31.4"])
        self.assertEqual([r["off"] for r in by_way["one_for_all"]], ["33.1", "41.2"])
        self.assertEqual([r["off"] for r in by_way["life_365"]], ["14.7", "68.0"])
        self.assertEqual([(r["right"], r["pairs"]) for r in by_way["rule"]], [("75", "77"), ("40", "51")])
        self.assertEqual([(r["right"], r["pairs"]) for r in by_way["life_365"]], [("76", "77"), ("40", "51")])
        self.assertEqual([by_way["rule"][1][key] for key in ("in_range", "outside", "cannot_tell")], ["52", "17", "16"])
        # The range of a depth holds no more cores than one number does, and the range of a ratio holds more.
        self.assertEqual([by_way["one_for_all"][1][key] for key in ("in_range", "outside")], ["55", "14"])
        for r in CHECKS["coefficients"]:
            self.assertGreater(float(r["rule"]["ratio_in_range"]), 1.3 * float(r["one_for_all"]["ratio_in_range"]))
        # Ten of Sweden's slabs had salt in the middle. The rule is not ahead in the seven others.
        self.assertEqual({way: r[0]["off_where_known"] for way, r in by_way.items()},
                         {"rule": "23.7", "one_for_all": "14.9", "life_365": "22.9"})
        self.assertEqual((by_way["rule"][0]["mixes"], by_way["rule"][0]["mixes_where_known"]), ("17", "7"))
        most = row("left_out", region="Sweden", level_percent="1.0", way="rule")
        self.assertEqual((most["off"], most["mean"]), ("35.7", "-27.6"))
        for r in CHECKS["coefficients"]:
            self.assertLess(float(r["rule"]["off"]), 0.7 * float(r["one_for_all"]["off"]))
            self.assertTrue(7 <= float(r["rule"]["ratio_in_range"]) < 9)
        held = [sum(int(r[key]) for r in CHECKS["cracks"]) for key in x.cracks(CORES)[0] if key != "concrete"]
        self.assertEqual(held, [68, 1, 41, 17])
        self.assertEqual(row("cracks", concrete="NSB")["cores_on_cracks_with_the_level"], "9")
        self.assertEqual(KNOWN["Florida", "NSB"][1:], (0, 0, 0))
        alike = row("decks", specified_water_ratio="0.45")
        self.assertTrue(14 < float(alike["most"]) / float(alike["least"]) < 15.5)

    def test_what_was_not_taken_was_no_better_over_all_three_coasts(self):
        """So the misses are not those of a rule that was written down beforehand, and the texts say so."""
        taken, *others = CHECKS["choices"]
        self.assertEqual(taken["choice"], "taken")
        for other in others:
            self.assertGreater(float(other["coefficients_off_in_all"]), float(taken["coefficients_off_in_all"]))
        self.assertEqual(taken["depths_off"], {"Sweden": "16.0", "Florida": "31.4"})
        self.assertEqual(others[0]["depths_off"]["Sweden"], "28.3")

    def test_one_number_for_all_mixes_names_no_better_one(self):
        self.assertEqual({r["right"] for r in CHECKS["left_out"] if r["way"] == "one_for_all"}, {"0"})

    def test_a_core_that_was_too_short_is_no_miss_unless_less_is_told(self):
        def miss(coefficient, points):
            core = {"region": "Florida", "mix": "NSB", "years": 10.0, "faces": 1, "points": points}
            return x.misses([core], 0.4, lambda _: coefficient, 3.5)["NSB"][0][3]
        short, coarse = [(6.0, 3.0), (30.0, 1.0)], [(6.0, 3.0), (30.0, 1.0), (80.0, 0.1)]
        self.assertEqual(miss(50.0, short), 0)
        self.assertLess(miss(0.1, short), -0.5)
        # Somewhere from 30 to 80 mm: 48 mm agree with it, 24 and 105 do not.
        self.assertEqual(miss(1.4, coarse), 0)
        self.assertLess(miss(0.35, coarse), -0.1)
        self.assertGreater(miss(6.5, coarse), 0.2)

    def test_every_core_is_counted_once_by_its_range(self):
        for r in CHECKS["left_out"] + CHECKS["splash"]:
            self.assertEqual(sum(int(r[key]) for key in ("in_range", "outside", "cannot_tell")), int(r["cores"]))


class Answers(unittest.TestCase):
    def test_the_files_are_what_the_program_makes(self):
        self.assertEqual(x.encode(x.build()), x.TABLE.read_bytes())
        self.assertEqual(x.answers(TABLE), x.ANSWERS.read_bytes())

    def test_whole_numbers_say_the_same_as_floating_point(self):
        draw = random.Random(7)
        for _ in range(400):
            total, water = draw.randint(650, 1040), draw.uniform(0.25, 0.5)
            shares = draw.choice([(0, 0, 0), (0.05, 0.2, 0), (0.1, 0, 0), (0, 0.4, 0), (0, 0, 0.8)])
            parts = [round(total * share) for share in shares]
            mix = [total - sum(parts), *parts, round(total * water)]
            months, level = draw.randint(24, 240), draw.randint(20, 100)
            real = (mix[4] / total, *(100 * part / total for part in parts))
            coefficient = x.told(NUMBERS, real, months / 12)
            share = level / 100 / float(RULE["surface_percent"])
            depth = 2 * math.sqrt(x.theta(coefficient, months / 12)) * x.inverse(share)
            mine = x.micrometres(x.logarithm(RULE, mix, months), months, int(TABLE["erfc_inverse"][level - 20]))
            self.assertAlmostEqual(mine / 1000, depth, delta=0.002, msg=(mix, months, level))

    def test_a_cover_is_reached_when_the_depth_is_there(self):
        said = ask(cement="700", water="280", level="0.4", cover_in="1.5")["mix"]
        self.assertEqual(said["reaches_cover"]["expected"], {"years": "4.4", "at_most": False})
        by_age = {r["years"]: r for r in said["by_age"]}
        self.assertLess(float(by_age["2"]["expected_in"]), 1.5)
        self.assertGreaterEqual(float(by_age["5"]["expected_in"]), 1.5)
        for r in said["by_age"]:
            ends = [None if r[key] is None else float(r[key]) for key in ("low_in", "expected_in", "high_in")]
            known = [end for end in ends if end is not None]
            self.assertEqual(known, sorted(known))
            self.assertEqual(ends[:len(known)], known)

    def test_the_better_mix_is_the_less_deep_one(self):
        said = ask(cement="700", water="280", level="0.4", new_cement="280", new_slag="420", new_water="266")
        self.assertLess(float(said["new_over_old"]["high"]), 1)
        back = ask(cement="280", slag="420", water="266", level="0.4", new_cement="700", new_slag="0", new_water="280")
        self.assertAlmostEqual(float(said["new_over_old"]["expected"]) * float(back["new_over_old"]["expected"]), 1, 1)
        ages = {r["years"]: float(r["expected_in"]) for r in said["new"]["by_age"]}
        first = {r["years"]: r["expected_in"] for r in said["mix"]["by_age"]}
        self.assertAlmostEqual(ages["2"] / float(first["2"]), float(said["new_over_old"]["expected"]), delta=0.06)

    def test_the_questions_lie_inside_of_what_was_measured(self):
        for args in x.ASKED:
            for new in ("", "new-"):
                parts = [int(args.get(new + name, args.get(name, 0))) for name in ("cement", "silica", "ash", "slag")]
                total, water = sum(parts), int(args.get(new + "water", args["water"]))
                kind = x.KINDS[tuple(int(part > 0) for part in parts[1:])]
                inside = {"binder_lb": total, "water_ratio_" + kind: water / total}
                inside.update({name: 100 * part / total for name, part in
                               zip(("silica_percent", "ash_percent", "slag_percent"), parts[1:]) if part})
                for name, value in inside.items():
                    self.assertTrue(TESTED[name][0] <= value <= TESTED[name][1], (args, name, value))


if __name__ == "__main__":
    unittest.main()
