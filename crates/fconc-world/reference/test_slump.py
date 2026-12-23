#!/usr/bin/env python3
"""Tests of the sites' slump test (plan §44.29): the numbers against their sources, and the days that use them.

    python3 -I test_slump.py
"""

from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import alarm  # noqa: E402
import ceiling  # noqa: E402
import day as world  # noqa: E402
import load as model  # noqa: E402
import slump  # noqa: E402

INCH = slump.INCH_UM
SEEDS = range(1, 9)
# CTR 1117-1, figures 4.1 to 4.4: trucks whose slump was read twice with no water between. (Minutes after batching,
# inches), then the same later.
TRUCKS = (((10, 6.0), (45, 5.5)), ((11, 5.5), (45, 3.5)), ((45, 3.5), (70, 2.75)), ((15, 5.75), (55, 5.0)),
          ((55, 5.0), (75, 5.0)), ((75, 5.0), (100, 4.0)), ((48, 3.75), (84, 4.0)), ((84, 4.0), (100, 2.75)),
          ((32, 2.25), (70, 1.75)), ((51, 1.0), (70, 0.5)))


class Numbers(unittest.TestCase):
    def test_the_gains_have_the_mean_of_their_figures(self):
        """1.35 inches for a gallon in each cubic yard, at 8.345 lb a gallon. NRMCA's rule of thumb says about one."""
        per_gallon = [quarters / 4 / (pounds / 8.345) for pounds, quarters in slump.GAINS]
        self.assertEqual(len(per_gallon), 18)
        self.assertAlmostEqual(sum(per_gallon) / 18, 1.35, places=2)
        self.assertAlmostEqual(min(per_gallon), 0.35, places=2)
        self.assertAlmostEqual(max(per_gallon), 2.78, places=2)

    def test_the_curve_in_use_is_the_nearest_to_other_trucks(self):
        """The ten Texas readings were not used to choose the numbers. The curve still loses slump too fast."""
        def kept(row):
            return [slump.left(10**6, 60 * b[0], row) / slump.left(10**6, 60 * a[0], row) for a, b in TRUCKS]

        found = [b[1] / a[1] for a, b in TRUCKS]
        error = {key: sum(abs(x - y) for x, y in zip(kept(row), found)) / len(found)
                 for key, row in slump.SLUMP_MM.items() if key[0] != 15}
        self.assertEqual(min(error, key=error.get), (4, False))
        self.assertAlmostEqual(sum(found) / 10, 0.804, places=3)
        self.assertAlmostEqual(sum(kept(slump.SLUMP_MM[4, False])) / 10, 0.738, places=3)

    def test_a_plant_that_is_not_off_hits_the_ordered_slump(self):
        for way in range(300, 7200, 137):
            self.assertAlmostEqual(slump.left(slump.first(way, 0), way), slump.TARGET_UM, delta=3)

    def test_water_by_hand(self):
        """A load of 2 in after an hour wants 1.94 in more. The rule says 19.4 lb and the plant kept back 15. The truck
        that gained 1.25 in from 12 lb makes that 1.56 in."""
        first = slump.back(2 * INCH, 3600)
        which = 2 * 2**32 // 18 + 1
        self.assertEqual(slump.GAINS[which * 18 >> 32], (12, 5))
        after = slump.left(slump.after_water(first, 3600, which), 3600)
        self.assertAlmostEqual(after / INCH, 2 + 1.5625, places=3)
        # A quarter of an inch short takes 2.5 lb, by the rule.
        first = slump.back(slump.TARGET_UM - INCH // 4, 3600)
        after = slump.left(slump.after_water(first, 3600, which), 3600)
        self.assertAlmostEqual((after - slump.TARGET_UM + INCH // 4) / INCH, 2.5 * 1.25 / 12, places=3)


class Days(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.days = {}
        for name, policy in world.POLICIES.items():
            for seed in SEEDS:
                day = world.Day(seed, tests=True)
                log = world.play(day, policy).log
                cls.days[name, seed] = day, log, model.loads(day, log, model.Setting())

    def each(self):
        """(log of its order's cancellation or None, load) of every load that reached its site."""
        for (_, _), (day, log, loads) in self.days.items():
            cancelled = {order: at for at, what, _, order, _, _, _ in log if what == "cancelled"}
            for load in loads:
                if "arrived" in load.times:
                    yield cancelled.get(load.order), load

    def test_only_concrete_within_the_tolerance_is_poured(self):
        poured = [load for _, load in self.each() if "pouring" in load.times]
        self.assertGreater(len(poured), 1500)
        self.assertTrue(all(load.in_tolerance() for load in poured))

    def test_every_refusal_has_its_reason(self):
        why = {"cancelled": 0, "old": 0, "slump": 0}
        for cancelled, load in self.each():
            at = load.times.get("refused")
            if at is None:
                continue
            if cancelled is not None and cancelled <= at:
                why["cancelled"] += 1
            elif at - load.times["loading"] > world.LIMIT:
                why["old"] += 1
            else:
                self.assertGreater(abs(load.readings[-1][4] - slump.TARGET_UM), slump.TOLERANCE_UM)
                why["slump"] += 1
        self.assertTrue(all(why.values()), why)

    def test_a_stiff_load_gets_water_once_and_waits_for_it(self):
        """Unless the order is cancelled while the water is mixed in."""
        watered = 0
        for cancelled, load in self.each():
            if "watered" not in load.times:
                continue
            watered += 1
            before = next(r[4] for r in load.readings if r[1] == "watered")
            self.assertLess(0, load.water_added)
            # The design's water, but for the scale's 1% (C94, 9.3).
            self.assertLess(load.water_added, load.water_left + load.weighed[model.WATER] // 99)
            self.assertLess(before, slump.TARGET_UM - slump.TOLERANCE_UM)
            end = load.times.get("pouring", load.times.get("refused"))
            if end - load.times["watered"] < slump.TURNS_S:
                self.assertEqual(load.times.get("refused"), cancelled)
        self.assertGreater(watered, 50)
        self.assertEqual({x.water_added > 0 for _, x in self.each() if "watered" not in x.times}, {False})

    def test_the_ceiling_and_the_alarm_hold_on_these_days_too(self):
        for (name, seed), (day, log, _) in self.days.items():
            earned = ceiling.TWELFTHS * sum(world.score(day, log).values())
            self.assertLess(earned + ceiling.luck(day, log), ceiling.ceiling(day), (name, seed))
        for name in world.POLICIES:
            stake, highest = alarm.Alarm(), 0
            for seed in SEEDS:
                for bet in alarm.bets(*self.days[name, seed][:2]):
                    stake.bet(*bet)
                    highest = max(highest, stake.stake)
            self.assertLess(highest, alarm.LIMIT, name)

    def test_waiting_trucks_carry_stiffer_concrete(self):
        """`nearest` lets trucks wait more than twice as long, and more of its loads are refused for their slump."""
        def share(name):
            loads = [x for (who, _), (_, _, found) in self.days.items() if who == name for x in found
                     if "arrived" in x.times]
            bad = [x for x in loads if "refused" in x.times and x.times["refused"] - x.times["loading"] <= world.LIMIT
                   and abs(x.readings[-1][4] - slump.TARGET_UM) > slump.TOLERANCE_UM]
            return len(bad) / len(loads)

        self.assertGreater(share("nearest"), 2 * share("rolling"))
        # NRMCA's 2025 benchmark report: 0.002% to 2.0% of a company's concrete was refused at the site, for any reason.
        self.assertLess(share("rolling"), 0.02)


if __name__ == "__main__":
    unittest.main()
