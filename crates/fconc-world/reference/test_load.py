#!/usr/bin/env python3
"""The load model against the numbers its sources print, and against itself (GATE-TWIN-LOAD-01, FX-TWIN-LOAD-01).

    python3 -I test_load.py
"""

import itertools
import math
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import day as world  # noqa: E402
import load as model  # noqa: E402
from load import Setting, Unknown  # noqa: E402

# WA-RD 831.1, eqs. 7-1 to 7-5, pp. 270-272: slump over slump at 5 minutes = a + b exp(-c t), and the printed R², %.
FITS = {(4, False): (-44.5, 45.5, 0.000159, 99), (8, False): (-0.46, 1.54, 0.010, 99),
        (15, False): (-0.19, 1.33, 0.022, 99), (4, True): (0.053, 1.10, 0.021, 99),
        (8, True): (0.033, 1.01, 0.026, 94), (15, True): (0.0013, 1.123, 0.041, 99)}
INCHES_8_RETARDED = (4.25, 3.25, 1.50, 0.75, 0.25)
# NISTIR 6094, appendices IV to VI, pp. 54-56: specific gravity, slump in mm, and the yield stress in Pa that a
# rheometer measured (Herschel-Bulkley), for every mixture that has all three. BO7C is printed with a slump of 12 mm; it
# has a slump time, which takes at least 100 mm, so 120 is used here.
MIXTURES = """2.33 80 1804,2.33 100 1599,2.31 130 1341,2.32 165 983,2.30 225 778,2.28 55 1612,2.27 125 1162,
2.26 170 1306,2.24 35 1690,2.21 60 1460,2.19 185 949,2.29 80 2019,2.31 135 1972,2.29 185 2151,2.26 95 1234,2.26 95 1071,
2.22 160 906,2.11 55 2344,2.12 70 2163,2.10 65 2273,2.33 120 1665,2.31 155 1281,2.30 195 869,2.33 105 1841,2.33 170 1115,
2.31 205 901,2.27 105 1496,2.27 150 1137,2.26 225 771,2.17 80 1754,2.12 170 1049,2.15 210 1061,2.17 115 1263,
2.19 175 1001,2.20 230 764,2.38 215 759,2.38 180 774,2.38 205 608,2.37 235 471,2.37 150 1741,2.40 120 1457,2.25 150 863,
2.32 225 476,2.32 260 413,2.22 145 500,2.21 200 877,2.44 245 467,2.40 250 585,2.40 265 675,2.39 285 457,2.37 290 385,
2.37 275 548,2.29 270 268,2.35 285 256,2.34 280 314,2.31 285 327,2.13 290 323,2.37 290 193,2.34 290 279,2.35 295 96,
2.25 240 451,2.33 235 353,2.36 220 312,2.39 220 448,2.40 245 594,2.43 235 527,2.42 230 748,2.45 215 1068"""


def r_squared(values, fit):
    ratios = [v / values[0] for v in values]
    curve = [fit[0] + fit[1] * math.exp(-fit[2] * t) for t in model.MINUTES]
    mean = sum(ratios) / len(ratios)
    return 1 - sum((y - f) ** 2 for y, f in zip(ratios, curve)) / sum((y - mean) ** 2 for y in ratios)


class Sources(unittest.TestCase):
    def test_slump_returns_each_measured_value(self):
        for (rpm, retarder), row in model.SLUMP_MM.items():
            for minute, mm in zip(model.MINUTES, row):
                self.assertEqual(model.slump(Setting(rpm, retarder), 1000 * row[0], 60 * minute), 1000 * mm)

    def test_the_slump_table_gives_the_printed_fits(self):
        for key, fit in FITS.items():
            self.assertAlmostEqual(100 * r_squared(model.SLUMP_MM[key], fit), fit[3], delta=1.5, msg=key)
        # The row that disagrees with itself: the report's 94% comes from its millimetres.
        self.assertEqual(round(100 * r_squared(model.SLUMP_MM[8, True], FITS[8, True])), 94)
        self.assertEqual(round(100 * r_squared(INCHES_8_RETARDED, FITS[8, True])), 96)

    def test_the_cold_rule_gives_the_printed_example(self):
        # "0.25 (50 - 20) = 7.5 F": 57.5 °F at the plant is 50 °F after an hour in air of 20 °F.
        self.assertEqual(model.temperature(20_000, 57.5, 4000, 3600), 50_000)

    def test_hot_loads_warm_by_the_printed_means(self):
        for minute, rise in ((30, 1.25), (60, 3.25), (90, 6)):
            self.assertEqual(model.temperature(95_000, 86, 60 * minute, 0), 86_000 + 1000 * rise)

    def test_yield_stress_misses_nists_mixtures_by_the_printed_mean(self):
        # P. 44: "a 162 Pa average error", over the range of 100 to 2000 Pa that p. 44 states for the equation before.
        errors = []
        for row in MIXTURES.split(","):
            gravity, slump, measured = (float(x) for x in row.split())
            if 100 <= measured <= 2000:
                formula = 1000 * gravity / 347 * (300 - slump) + 212
                errors.append(abs(formula - measured))
                if slump > 100:
                    ours = model.yield_stress(int(1000 * slump), round(1_000_000 * gravity))
                    self.assertAlmostEqual(ours / 1000, formula, delta=0.002)
        self.assertEqual(len(errors), 62)
        self.assertAlmostEqual(sum(errors) / len(errors), 162, delta=5)

    def test_the_mix_adds_up_to_its_printed_total(self):
        self.assertEqual(sum(lb for _, lb, _ in model.MIX), 4042)


class NotKnown(unittest.TestCase):
    """FX-TWIN-LOAD-01, and every other edge of what was measured."""

    def test_slump_outside_the_measured_minutes(self):
        self.assertEqual(model.slump(Setting(), 98_000, 7200), 10_000)
        self.assertEqual(model.slump(Setting(), 98_000, 7201), Unknown("late"))
        self.assertEqual(model.slump(Setting(), 98_000, 299), Unknown("early"))
        self.assertEqual(model.slump(Setting(rpm=15), 98_000, 5400), 0)
        self.assertEqual(model.slump(Setting(rpm=15), 98_000, 5401), Unknown("late"))

    def test_a_drum_speed_nobody_tested(self):
        for rpm in (0, 2, 5, 12):
            self.assertEqual(model.slump(Setting(rpm=rpm), 98_000, 1800), Unknown("speed"))

    def test_the_cold_rule_in_warm_air(self):
        for air in (40_001, 41_000, 60_000, 90_000):
            self.assertEqual(model.temperature(air, 86, 3600, 3300), Unknown("air"))
        self.assertIsInstance(model.temperature(40_000, 60, 3600, 3300), int)

    def test_other_temperatures(self):
        self.assertEqual(model.temperature(None, 60, 3600, 3300), Unknown("not_given"))
        self.assertEqual(model.temperature(20_000, None, 3600, 3300), Unknown("not_given"))
        self.assertEqual(model.temperature(20_000, 19, 3600, 3300), Unknown("concrete"))
        for concrete in (80, 91):
            self.assertEqual(model.temperature(95_000, concrete, 3600, 3300), Unknown("concrete"))
        self.assertEqual(model.temperature(95_000, 86, 899, 600), Unknown("early"))
        self.assertEqual(model.temperature(95_000, 86, 5401, 5100), Unknown("late"))

    def test_yield_stress_of_stiff_or_unknown_concrete(self):
        self.assertEqual(model.yield_stress(100_000, 2_400_000), Unknown("stiff"))
        self.assertIsInstance(model.yield_stress(100_001, 2_400_000), int)
        self.assertEqual(model.yield_stress(Unknown("late"), 2_400_000), Unknown("slump"))


class Days(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.setting = Setting(air=[20_000] * 24, concrete=60)
        cls.log = {name: world.play(world.Day(3), policy).log for name, policy in world.POLICIES.items()}
        cls.days = {name: model.loads(world.Day(3), log, cls.setting) for name, log in cls.log.items()}

    def test_a_dispatcher_changes_only_the_times(self):
        days = [{(x.order, x.number, x.volume): x for x in day} for day in self.days.values()]
        for a, b in itertools.combinations(days, 2):
            both = a.keys() & b.keys()
            self.assertGreater(len(both), 40)
            self.assertTrue(any(a[k].times != b[k].times for k in both))
            for k in both:
                self.assertEqual((a[k].weighed, a[k].first, a[k].density), (b[k].weighed, b[k].first, b[k].density))

    def test_a_reading_follows_from_its_two_clocks(self):
        for x in self.days["nearest"]:
            for at, _, age, turns, um, warmth, _ in x.readings:
                turning = at - x.times["loaded"]
                self.assertEqual(age - turning, x.times["loaded"] - x.times["loading"])
                self.assertEqual(turns, 4 * 1000 * turning // 60)
                self.assertEqual(um, model.slump(self.setting, x.first, turning))
                self.assertEqual(warmth, model.temperature(20_000, 60, age, turning))

    def test_each_load_meets_the_air_of_its_hour(self):
        hours = [1000 * h for h in range(24)]
        hours[9] = None
        for x in model.loads(world.Day(3), self.log["nearest"], Setting(air=hours, concrete=60)):
            nearest = round(x.times["loaded"] / 3600 + 1e-9)
            self.assertEqual(x.air, None if nearest == 9 else 1000 * nearest)
            self.assertEqual(x.readings[0][5], Unknown("not_given") if nearest == 9 else 60_000)
        self.assertEqual(Setting.of(["air=" + ",".join("-" if h is None else str(h) for h in hours)]).air, hours)
        self.assertEqual(Setting.of(["air=-7"]).air, [-7000] * 24)

    def test_every_batched_load_is_there_and_ends(self):
        for name, day in self.days.items():
            batched = [(e[3], e[4]) for e in self.log[name] if e[1] == "loaded"]
            self.assertEqual([(x.order, x.number) for x in day], batched)
            self.assertTrue(all(x.readings[-1][1] in ("pouring", "refused") for x in day))

    def test_weights_and_slump_fill_their_tolerances(self):
        share = {k: [] for k in range(len(model.MIX))}
        first = []
        for order in range(200):
            x = model.Load(1, self.setting, order, 0, 17, 0)
            first.append((x.first - model.TARGET_UM) / model.TOLERANCE_UM)
            for k, (_, _, ppm) in enumerate(model.MIX):
                share[k].append((x.weighed[k] / x.wanted[k] - 1) * 1_000_000 / ppm)
            self.assertEqual(x.water_left, max(0, x.wanted[model.WATER] - x.weighed[model.WATER]))
        for values in (*share.values(), first):
            self.assertLessEqual(max(map(abs, values)), 1.0001)
            self.assertLess(min(values), -0.9)
            self.assertGreater(max(values), 0.9)

    def test_one_seed_gives_the_same_bytes_twice(self):
        again = model.loads(world.Day(3), self.log["nearest"], self.setting)
        self.assertEqual(model.digest(again), model.digest(self.days["nearest"]))
        self.assertNotEqual(model.digest(model.loads(world.Day(4), self.log["nearest"], self.setting)), model.digest(again))


if __name__ == "__main__":
    unittest.main()
