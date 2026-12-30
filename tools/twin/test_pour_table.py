#!/usr/bin/env python3
"""Tests of tools/twin/pour_table.py and pour_extract.py: how hot thick concrete gets inside."""

import csv
import datetime
import importlib.util
import json
import math
from pathlib import Path
import shutil
import sys
import unittest

HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


p, x = _load("pour_table"), _load("pour_extract")
ONE = p.ONE
TABLE = json.loads(p.TABLE.read_text(encoding="utf-8"))
CHECKS = TABLE["checks"]
FOUND, USUAL, _ = p.pours()
BY_ID = {pour.id: pour for pour in FOUND}
FIT = tuple(int(TABLE["rule"][key]) for key in ("heat", "speed", "blanket"))
BLOCK = {"shape": "formed", "thick": 600, "wide": None, "forms": "steel", "blanket": "none", "placed": 40 * 10**6,
         "air": 10 * 10**6, "soil": 10 * 10**6, "wind": 30}
MIX = {"cement": 4500, "ash": 1100, "slag": 0, "fume": 0, "water": 2600, "aggregate": 30000}


def inert(holds=2_400_000):
    """A block that has hardened already."""
    return {"rise": 0, "energy": 4000 * ONE, "time": 20 * ONE, "shape": ONE, "holds": holds}


def cooling(half, film, k, holds, hours):
    """The middle of an inert wall in still air, from 1 to 0: the exact series."""
    biot, fourier, total = film * half / k, k * hours * 3600 / holds / half**2, 0
    for n in range(12):
        low, high = n * math.pi, n * math.pi + math.pi / 2
        for _ in range(80):
            mid = (low + high) / 2
            low, high = (mid, high) if mid * math.tan(mid) < biot else (low, mid)
        total += 4 * math.sin(low) / (2 * low + math.sin(2 * low)) * math.exp(-low**2 * fourier)
    return total


class Reports(unittest.TestCase):
    def test_a_pour_has_one_weather_and_one_place_in_a_report(self):
        rows, weather = p.rows("pours.csv"), p.rows("weather.csv")
        self.assertEqual([r["id"] for r in rows], [r["id"] for r in weather])
        self.assertEqual(len({r["id"] for r in rows}), 60)
        self.assertEqual([r["station"] for r in rows], [r["station"] for r in weather])
        self.assertEqual({r["report"] for r in rows}, {k for k in p.REPORTS
                                                         if k not in ("reclamation-2016", "riding-2012", "gajda")})
        self.assertTrue(all(r["read_from"] for r in rows))
        for r in rows:
            self.assertTrue(r["analysis"] == "" or r["analysis"] in p.cements()[0], r["id"])
            self.assertEqual(r["ash"] == "0", r["ash_lime_pct"] == "", r["id"])
            self.assertIn(r["shape"], ("formed", "ground", "round"))
            self.assertIn(r["forms"], ("steel", "wood"))
            self.assertIn(r["blanket"], ("all", "top", "none"))

    def test_cells_of_the_reports(self):
        # Table 5.12 and 5.11 of the report on Iowa, table 5-23 of the thesis on Alabama.
        pier = next(r for r in p.rows("pours.csv") if r["id"] == "i80-pier5-footing")
        self.assertEqual((pier["peak_f"], pier["placed_f"], pier["ground_f"]), ("136.4", "45.2", "11"))
        self.assertEqual((pier["cement"], pier["ash"], pier["slag"], pier["water"]), ("315", "105", "207", "264"))
        self.assertEqual(BY_ID["al-brewton-cap"].measured, 1540)
        self.assertEqual([q.id for q in FOUND if not q.sure], ["al-scottsboro-pedestal"])
        self.assertEqual(sum(q.iowa for q in FOUND), 36)

    def test_the_drawn_curves_have_the_peaks_that_the_reports_print(self):
        curves = json.loads(x.CURVES.read_text(encoding="utf-8"))
        self.assertEqual(len(curves), 44)
        for name, found in curves.items():
            drawn = [None if v == "-" else int(v) for v in found.get("middle", found.get("highest")).split()]
            most = max(v for v in drawn if v is not None)
            self.assertLessEqual(abs(most - BY_ID[name].measured), 4, name)
            # A thermometer that reads whole degrees shows its highest for hours.
            near = [h for h, v in enumerate(drawn) if v is not None and v >= most - 2]
            self.assertEqual(BY_ID[name].hour, 5 * (near[0] + near[-1]), name)

    def test_daylight_saving_time(self):
        for day, summer in (("2004-04-03", False), ("2004-04-04", True), ("2003-10-25", True), ("2003-10-26", False),
                            ("2008-03-08", False), ("2008-03-09", True), ("2015-10-31", True), ("2015-11-01", False)):
            self.assertEqual(x.summer(datetime.date.fromisoformat(day)), summer, day)
        row = {"placed_on": "2008-10-20", "hour": "09:15", "utc_offset_h": "-6"}
        self.assertEqual(x.begins(row), datetime.datetime(2008, 10, 20, 14, 15))
        late = {**row, "placed_on": "2008-12-31", "hour": "20:00"}
        self.assertEqual(x.begins(late), datetime.datetime(2009, 1, 1, 2))

    def test_a_curve_between_two_drawn_points(self):
        lines = [[(10.0, 100.0), (30.0, 80.0)], [(30.0, 80.0), (30.0, 60.0), (50.0, 60.0)]]
        self.assertEqual(x.crossing(lines, 20.0), 90.0)
        self.assertIsNone(x.crossing(lines, 60.0))
        self.assertEqual(x.hourly(lines, 10.0, 10.0, lambda y: 200 - y), "1000 1100 1200 1400 1400")

    @unittest.skipUnless(shutil.which("mutool") and shutil.which("pdftotext") and x.RAW.exists()
                         and all((x.PAPERS / name).exists() for name, _ in x.PAPER.values()),
                         "the reports and NOAA's files are not on this machine")
    def test_the_archived_files_are_what_the_reports_and_noaa_give(self):
        for path, data in x.encoded().items():
            self.assertEqual(path.read_bytes(), data, path.name)


class Rule(unittest.TestCase):
    def test_an_inert_wall_cools_like_the_exact_series(self):
        film = (380 + 14 * 30) / 36
        for thick in (300, 600, 1200):
            curve, side = p.solve({**BLOCK, "thick": thick}, inert(), (100, 100, 100), hours=120)
            self.assertEqual(side, [])
            for hours in (12, 48, 120):
                exact = 10 + 30 * cooling(thick * 0.003048 / 2, film, 3.046, 2.4e6, hours)
                self.assertAlmostEqual(curve[hours] / 1e6, exact, delta=0.25, msg=(thick, hours))

    def test_forms_and_blankets_hold_the_heat_as_their_resistances_say(self):
        for forms, blanket, over in (("wood", "none", 0.0191 / 0.12), ("steel", "all", 0.17611 / 2),
                                     ("wood", "all", 0.0191 / 0.12 + 0.17611 / 2)):
            curve, _ = p.solve({**BLOCK, "forms": forms, "blanket": blanket}, inert(), (100, 100, 50), hours=96)
            film = 1 / (36 / (380 + 14 * 30) + over)
            exact = 10 + 30 * cooling(0.9144, film, 3.046, 2.4e6, 96)
            self.assertAlmostEqual(curve[96] / 1e6, exact, delta=0.25, msg=(forms, blanket))

    def test_a_square_cools_like_two_walls_at_once_and_a_round_column_like_its_square(self):
        film = (380 + 14 * 30) / 36
        curve, side = p.solve({**BLOCK, "wide": 600}, inert(), (100, 100, 100), hours=72)
        for hours in (24, 72):
            exact = 10 + 30 * cooling(0.9144, film, 3.046, 2.4e6, hours)**2
            self.assertAlmostEqual(curve[hours] / 1e6, exact, delta=0.3)
        self.assertLess(side[24], curve[24])
        # The slowest way to cool: a cylinder of diameter 1 goes with 2.4048 / 0.5, a square of side s with pi / s
        # twice.
        self.assertAlmostEqual(p.ROUND / 1000, math.pi * math.sqrt(2) / (2 * 2.4048), delta=0.001)
        round_, _ = p.solve({**BLOCK, "shape": "round"}, inert(), (100, 100, 100), hours=72)
        square, _ = p.solve({**BLOCK, "thick": 554, "wide": 554}, inert(), (100, 100, 100), hours=72)
        self.assertAlmostEqual(round_[72] / 1e6, square[72] / 1e6, delta=0.05)

    def test_what_leaves_a_footing_goes_into_the_soil(self):
        pour = {**BLOCK, "shape": "ground", "thick": 600, "wide": 1200}
        s = p.Section(pour, 2_400_000, 100, 1)
        self.assertAlmostEqual(s.out * 2_400_000 * s.dy / (s.into * p.SOIL_HOLDS * p.CELL), 1, delta=1e-6)
        warm, _ = p.solve({**pour, "soil": 20 * 10**6}, inert(), (100, 100, 100), hours=96)
        cold, _ = p.solve({**pour, "soil": 0}, inert(), (100, 100, 100), hours=96)
        self.assertLess(cold[96], warm[96])
        self.assertEqual(cold[1], warm[1])

    def test_the_middle_of_a_very_thick_wall_warms_as_if_no_heat_got_away(self):
        mixed = p.hardening(MIX, USUAL, 9 * ONE // 100)
        curve, _ = p.solve({**BLOCK, "thick": 3000, "placed": 20 * 10**6}, mixed, (110, 150, 100), hours=60)
        warm, age, step = 20.0, 1e-9, 0.02
        for n in range(1, 60 * 50 + 1):
            age += step * 1.5 * math.exp(-mixed["energy"] / ONE * (1 / (warm + 273.15) - 1 / 295.95))
            part = math.exp(-(mixed["time"] / ONE / age)**(mixed["shape"] / ONE))
            warm = 20 + 1.1 * mixed["rise"] / 1e6 * part
            if n in (600, 1200, 3000):
                self.assertAlmostEqual(curve[n // 50] / 1e6, warm, delta=0.8, msg=n)

    def test_hardening_is_the_published_equations(self):
        for mix, lime in ((MIX, 9), ({**MIX, "ash": 0, "slag": 2700}, 0), ({**MIX, "ash": 2000, "fume": 350}, 22)):
            for cement in (*p.cements()[0].values(), USUAL):
                c = {key: value / ONE for key, value in cement.items()}
                total = mix["cement"] + mix["ash"] + mix["slag"] + mix["fume"]
                pc, pf, ps, sf, w = (mix[k] / total for k in ("cement", "ash", "slag", "fume", "water"))
                cao = lime / 100
                energy = (41230 + 1416000 * (c["c3a"] + c["c4af"]) * pc * c["so3"] * pc - 347000 * c["alkali"]
                          - 19.8 * cement["blaine"] / 10 + 29600 * pf * cao + 16200 * ps)
                final = 1031 / 1000 * w / (0.194 + w) + math.exp(
                    -0.0885 - 13.7 * c["c4af"] * pc - 283 * c["alkali"] * pc - 9.9 * pf * cao)
                time = math.exp(2.92 - 0.757 * c["c3s"] * pc + 98.8 * c["na2o"] * pc + 1.44 * ps + 4.12 * pf * cao)
                shape = math.exp(-0.464 + 3.41 * c["c3a"] * pc - 0.846 * ps)
                joules = (500 * c["c3s"] + 260 * c["c2s"] + 866 * c["c3a"] + 420 * c["c4af"] + 624 * c["so3"]
                          + 1186 * c["free_lime"] + 850 * c["mgo"])
                heat = 1000 * (joules * pc + 461 * ps + 1800 * cao * pf + 330 * sf) * min(1, final)
                held = total * 800 + mix["aggregate"] * 837.4 + mix["water"] * 4187
                got = p.hardening(mix, cement, lime * ONE // 100)
                for key, exact in (("energy", energy / 8.314), ("time", time), ("shape", shape)):
                    self.assertAlmostEqual(got[key] / ONE / exact, 1, delta=1e-5, msg=key)
                self.assertAlmostEqual(got["rise"] / 1e6 / (total * heat / held), 1, delta=1e-5)
                self.assertAlmostEqual(got["holds"] / (held / 10 * 0.45359237 / 0.764554858), 1, delta=1e-5)

    def test_the_tables_of_speed_and_hardening(self):
        fast = p.speeds(4500 * ONE)
        for c in (-10, 5, 23, 60, 100):
            exact = math.exp(-4500 * (1 / (c + 273.15) - 1 / 295.95))
            self.assertAlmostEqual(fast[c - p.COLD] / ONE / exact, 1, delta=1e-5)
        done = p.hardened(18 * ONE, 700_000_000)
        for hour in (3, 12, 50, 400, 3000):
            self.assertAlmostEqual(done[hour] / ONE, math.exp(-(18 / hour)**0.7), delta=0.0008, msg=hour)
        self.assertEqual(done, sorted(done))
        self.assertEqual(p.lookup([0, 100, 300], 15, 10), 200)
        self.assertEqual((p.lookup([0, 100, 300], -5, 10), p.lookup([0, 100, 300], 99, 10)), (0, 300))

    def test_smaller_cells_and_steps_hardly_change_a_peak(self):
        # Half as large, and twice as many steps, for every pour of the table.
        for pour in FOUND:
            (coarse, a), (fine, b) = (p.peak(p.solve(pour.few, pour.few_mixed, FIT, n)[0]) for n in (1, 2))
            self.assertLessEqual(abs(coarse - fine), 4, pour.id)
            self.assertLessEqual(abs(a - b), 3, pour.id)

    def test_what_makes_a_pour_hotter(self):
        pour = {**BLOCK, "wide": 800, "placed": p.celsius(700), "air": p.celsius(600), "soil": p.celsius(600)}

        def most(change=(), mix=(), fit=FIT):
            mixed = p.hardening({**MIX, **dict(mix)}, USUAL, ONE // 11)
            return p.peak(p.solve({**pour, **dict(change)}, mixed, fit)[0])
        plain, hour = most()
        for hotter in ({"placed": p.celsius(800)}, {"thick": 750}, {"wide": 1200}, {"air": p.celsius(800)},
                       {"forms": "wood"}, {"blanket": "all"}):
            self.assertGreater(most(hotter)[0], plain, hotter)
        self.assertGreater(most(mix={"cement": 5500})[0], plain)
        slag = most(mix={"cement": 2250, "slag": 2250})
        self.assertGreater(slag[1], hour)
        self.assertEqual(most({"thick": 800, "wide": 600}), (plain, hour))
        # Beyond four times the thickness more width changes nothing.
        self.assertLessEqual(abs(most({"wide": 2400})[0] - most({"wide": None})[0]), 1)
        self.assertEqual(most({"wide": 2400})[0], most({"wide": 9000})[0])

    def test_the_section_is_what_the_curve_and_the_side_are_read_from(self):
        for name in ("tx-austin-footing", "us34-pier2-column-1", "al-harpersville-wall"):
            q, seen = BY_ID[name], []
            curve, side = p.solve(q.few, q.few_mixed, FIT, seen=seen)
            self.assertEqual((curve, side), p.solve(q.few, q.few_mixed, FIT))
            self.assertEqual(len(seen), len(curve))
            shown = p.section(q.few, q.few_mixed, FIT[2], seen)
            self.assertEqual(len(shown["cells_f"]), len(curve[::6]))
            s = p.Section(q.few, q.few_mixed["holds"], FIT[2], 1)
            thick, wide = q.few["thick"], q.few["wide"]
            if q.few["shape"] == "round":  # the square that cools as slowly
                thick = wide = 0.923 * thick
            size = {"across_ft": min(wide / 2, 2 * thick) if wide else None, "down_ft": thick / (1 if s.ground else 2)}
            for key, full in size.items():
                if full is None:
                    self.assertIsNone(shown[key])
                    continue
                at = [float(x) for x in shown[key]]
                self.assertEqual(at, sorted(at))
                # The first and the last cell lie half a cell from the two ends.
                self.assertAlmostEqual(at[0] + at[-1], full / 100, delta=0.02)
            for now, cells, hottest in zip(seen[::6], shown["cells_f"], curve[::6]):
                self.assertEqual((len(cells), len(cells[0])), (s.ny, s.nx))
                self.assertEqual(cells[0][0], p.ten(p.fahrenheit(now[0][0])))
                self.assertEqual(cells[-1][-1], p.ten(p.fahrenheit(now[-1][-1])))
                warmest = max(float(t) for row in cells for t in row)
                self.assertLessEqual(warmest, float(p.ten(p.fahrenheit(hottest))) + 0.05)
                self.assertGreater(warmest, float(p.ten(p.fahrenheit(hottest))) - 3)
            late = shown["cells_f"][-1]
            if s.nx > 1:  # every row is coolest at the side
                self.assertTrue(all(float(row[0]) == min(map(float, row)) for row in late))
            self.assertLess(float(late[0][-1]), max(float(row[-1]) for row in late))

    def test_a_curve_goes_on_for_a_day_after_the_peak(self):
        for name in ("tx-wichita-falls-cap", "i80-pier5-footing"):
            curve, _ = p.solve(BY_ID[name].asked, BY_ID[name].mixed, FIT)
            _, hour = p.peak(curve)
            self.assertEqual(len(curve) - 1, max(36, hour + 24))

    def test_the_quick_rule(self):
        bent = BY_ID["nc-oak-island-bent-2"]  # 68.5 + 0.16 (448 + 207/2 + 1.2 * 35) = 163.46
        self.assertEqual(p.quick(bent.asked), 1635)
        half = {"placed_f": 600, "lime": 22 * ONE // 100, "mix": {**MIX, "cement": 3000, "ash": 0, "slag": 3000}}
        self.assertEqual(p.quick(half), 600 + 912)  # 0.16 (300 + 0.9 * 300)
        ash = {"placed_f": 600, "lime": 22 * ONE // 100, "mix": {**MIX, "cement": 4000, "ash": 1000}}
        self.assertEqual(p.quick(ash), 600 + 768)

    def test_the_aggregate_fills_the_yard(self):
        mix = {"cement": 4500, "ash": 1000, "slag": 1000, "water": 2600}
        room = 27 * 0.95 - 450 / (3.15 * 62.4) - 100 / (2.4 * 62.4) - 100 / (2.9 * 62.4) - 260 / 62.4
        self.assertAlmostEqual(p.filled(mix) / 10, room * 2.62 * 62.4, delta=0.2)
        off = [p.filled(q.asked["mix"]) / q.asked["mix"]["aggregate"] - 1 for q in FOUND if not q.asked["mix"]["fume"]]
        self.assertLess(max(abs(v) for v in off), 0.09)

    def test_degrees(self):
        self.assertEqual((p.celsius(1600), p.celsius(320), p.celsius(-50)), (71_111_111, 0, -20_555_556))
        for tenths in (-50, 0, 320, 455, 1600, 1851):
            self.assertEqual(p.fahrenheit(p.celsius(tenths)), tenths)
        self.assertEqual((p.ten(-3), p.ten(1605)), ("-0.3", "160.5"))
        self.assertEqual((p.scaled("-0.5", 10), p.scaled("5.75", 100)), (-5, 575))
        with self.assertRaises(p.Refusal):
            p.scaled("5.755", 100)


class Table(unittest.TestCase):
    def test_it_is_what_the_archived_files_give(self):
        self.assertEqual(p.encode(p.build()), p.TABLE.read_bytes())

    def test_the_answers_are_the_programs(self):
        self.assertEqual(p.answers(TABLE), p.ANSWERS.read_bytes())

    def test_the_errors_are_those_of_the_listed_pours(self):
        listed = {row["id"]: row for row in TABLE["pours"]}
        self.assertEqual(list(listed), [q.id for q in FOUND])
        for rule in CHECKS["rules"]:
            if rule["rule"] == "told_in_full":
                continue
            for group, iowa in (("iowa", True), ("elsewhere", False)):
                off = [float(listed[q.id][rule["rule"] + "_f"]) - q.measured / 10 for q in FOUND
                       if q.sure and q.iowa == iowa]
                self.assertEqual(len(off), 36 if iowa else 23)
                self.assertAlmostEqual(float(rule[group]["off"]), sum(off) / len(off), delta=0.051)
                self.assertAlmostEqual(float(rule[group]["rms"]), math.sqrt(sum(e * e for e in off) / len(off)),
                                       delta=0.06)

    def test_a_pour_is_judged_by_numbers_that_were_not_fitted_on_it(self):
        fits = {fit["fitted_on"]: tuple(int(fit[k]) for k in ("heat", "speed", "blanket")) for fit in CHECKS["fits"]}
        self.assertEqual(fits["all"], FIT)
        listed = {row["id"]: row for row in TABLE["pours"]}
        for name, group in (("i80-pier2-cap", "elsewhere"), ("al-elba-cap", "iowa"), ("tx-dolphin-9", "iowa")):
            q = BY_ID[name]
            most, hour = p.peak(p.solve(q.few, q.few_mixed, fits[group])[0])
            self.assertEqual((listed[name]["told_f"], listed[name]["told_hour"]), (p.ten(most), str(hour)))
            self.assertEqual(listed[name]["command_f"], p.ten(p.peak(p.solve(q.few, q.few_mixed, FIT)[0])[0]))
            self.assertEqual(listed[name]["published_f"], p.ten(p.peak(p.solve(q.asked, q.mixed, p.PUBLISHED)[0])[0]))
        # The numbers of the command do not lie at an end of what was tried.
        self.assertTrue(100 < FIT[0] < 130 and 100 < FIT[1] < 200 and 0 < FIT[2] < 150)

    def test_the_hour_of_the_peak_counts_too(self):
        # By the peaks alone (120, 100, 100) fits all pours best, a little better than the numbers of the command.
        def misses(fit):
            got = [(q, *p.peak(p.solve(q.asked, q.mixed, fit)[0])) for q in FOUND if q.sure]
            return (sum((most - q.measured)**2 for q, most, _ in got),
                    sum((10 * hour - q.hour)**2 for q, _, hour in got if q.hour))
        (peaks, hours), (other, late) = misses(FIT), misses((120, 100, 100))
        self.assertLess(other, peaks)
        self.assertLess(4 * peaks + hours, 4 * other + late)

    def test_a_better_guess_than_the_equations_and_the_quick_rule(self):
        rms = {rule["rule"]: [float(rule[g]["rms"]) for g in ("iowa", "elsewhere")] for rule in CHECKS["rules"]}
        for told, published, quick in zip(rms["told"], rms["published"], rms["quick"]):
            self.assertTrue(told < 0.6 * min(published, quick))
        # What is known of the cement, the ash, the soil and the wind of a pour does not help.
        self.assertTrue(all(few <= full for few, full in zip(rms["told"], rms["told_in_full"])))

    def test_the_program_that_engineers_use(self):
        listed = {row["id"]: row for row in TABLE["pours"]}
        for name, told in (("i80-pier5-footing", "101.5"), ("i80-pier4-stem", "112.0"),
                           ("us34-pier3-column-2", "117.7"), ("tx-round-rock-column-2004", "169.9"),
                           ("al-brewton-cap", "157.0"), ("ia-ames-footing", None)):
            self.assertEqual(listed[name]["concreteworks_f"], told, name)
        groups = (["iowa-2014"], 36), (["texas-2007", "alabama-2017"], 15)
        for row, (reports, many) in zip(CHECKS["concreteworks"], groups):
            some = [r for r in listed.values()
                    if r["report"] in reports and r["concreteworks_f"] and not r["at_least"]]
            self.assertEqual((row["pours"], len(some)), (str(many), many))
            self.assertEqual(row["heat_measured"], reports != ["iowa-2014"])
            for name in ("concreteworks", "told", "command"):
                off = [float(r[f"{name}_f"]) - float(r["measured_f"]) for r in some]
                self.assertAlmostEqual(float(row[name]["rms"]), math.sqrt(sum(e * e for e in off) / many), delta=0.051)
                self.assertAlmostEqual(float(row[name]["off"]), sum(off) / many, delta=0.051)
        # The means of the report's own tables 5.16 and 5.25: -12.6 for six footings of I-80, -8.9 for those of US 34.
        for start, mean in (("i80", -12.6), ("us34", -8.9)):
            off = [float(r["concreteworks_f"]) - float(r["measured_f"]) for r in listed.values()
                   if r["id"].startswith(start) and "footing" in r["id"]]
            self.assertAlmostEqual(sum(off) / len(off), mean, delta=0.06)

    def test_a_pour_is_judged_as_a_user_would_ask(self):
        for name in ("nc-oak-island-bent-2", "tx-round-rock-pedestal", "al-birmingham-column"):
            q, row = BY_ID[name], next(r for r in p.rows("pours.csv") if r["id"] == name)
            args = {"shape": row["shape"], "thick-ft": row["thick_ft"], "wide-ft": row["wide_ft"],
                    "forms": row["forms"], "cement": str(int(row["cement"]) + int(row["fume"])), "ash": row["ash"],
                    "ash-class": "C" if q.asked["lime"] > 150_000_000 else "F", "slag": row["slag"],
                    "water": row["water"], "placed-f": str(q.asked["placed_f"] // 10), "air-f": "50"}
            if row["blanket"] == "all":
                args["blanket"] = None
            asked, mixed, _, _ = p.question(TABLE, args)
            self.assertEqual(mixed, q.few_mixed, name)
            same = [key for key in asked if key not in ("air", "soil", "placed", "placed_f")]
            self.assertEqual([asked[key] for key in same], [q.few[key] for key in same], name)

    def test_nine_mixes_that_lost_no_heat(self):
        found, rows = CHECKS["lossless"], p.rows("lossless.csv")
        self.assertEqual([row["mix"] for row in found["mixes"]], [row["mix"] for row in rows])

        def warms(mixed, fit, start, hours):
            """In °F, without the program's tables, which end at 4,000 hours at 22.8 °C."""
            first, age, step = (start - 32) / 1.8, 1e-9, 0.1
            warm = first
            for _ in range(10 * hours):
                age += step * fit[1] / 100 * math.exp(-mixed["energy"] / ONE * (1 / (warm + 273.15) - 1 / 295.95))
                warm = first + fit[0] / 100 * mixed["rise"] / 1e6 * math.exp(
                    -(mixed["time"] / ONE / min(age, p.AGES * fit[1] / 100))**(mixed["shape"] / ONE))
            return 1.8 * (warm - first)

        off = {"command": [], "published": []}
        for listed, row in zip(found["mixes"], rows):
            c, a, s, w = (int(row[key]) for key in ("cement", "ash", "slag", "water"))
            self.assertIn(c + a + s, (376, 384, 658, 659, 660, 671), "the mixes of table 5")
            mix = {"cement": 10 * c, "ash": 10 * a, "slag": 10 * s, "water": 10 * w, "fume": 0}
            mix["aggregate"] = p.filled(mix)
            mixed = p.hardening(mix, USUAL, 9 * ONE // 100 if a else 0)
            for name, fit in (("command", FIT), ("published", p.PUBLISHED)):
                said = float(listed[name + "_rise_f"])
                off[name].append(said - int(listed["measured_rise_f"]))
                for start, room in ((50, 1.5), (73, 0.3), (90, 1.5)):
                    self.assertAlmostEqual(said, warms(mixed, fit, start, 24 * int(row["days"])), delta=room,
                                           msg=(row["mix"], name, start))
        for name, misses in off.items():
            self.assertAlmostEqual(float(found[name]["off"]), sum(misses) / 9, delta=0.051)
            self.assertAlmostEqual(float(found[name]["rms"]), math.sqrt(sum(e * e for e in misses) / 9), delta=0.06)
        # Without any loss the command is too hot for every mix, and the published numbers are far better.
        self.assertGreater(min(off["command"]), 3)
        self.assertLess(2 * float(found["published"]["rms"]), float(found["command"]["rms"]))
        # Slag gives off nearly the heat of the cement that it replaces, ash much less.
        measured = {row["mix"]: int(row["rise_f"]) for row in rows}
        self.assertGreater(measured["70-percent-slag"], measured["quarter-ash"])
        self.assertGreater(measured["half-slag"], measured["7-sacks"])
        self.assertLess(measured["half-ash"], 0.75 * measured["7-sacks"])
        # Measured pours beside their own mix without loss.
        timed = [q for q in FOUND if q.sure and q.hour]
        self.assertEqual(int(found["pours"]["pours"]), len(timed))
        for name, hours in (("hotter_by_then", None), ("hotter_than_ever", 672)):
            over = [(q.measured - q.asked["placed_f"]) / 10
                    - warms(q.mixed, p.PUBLISHED, q.asked["placed_f"] / 10, hours or round(q.hour / 10)) for q in timed]
            near = sum(abs(e) < 0.5 for e in over)  # half a degree of room for the coarser steps
            self.assertAlmostEqual(int(found["pours"][name]), sum(e > 0 for e in over), delta=near, msg=name)

    def test_the_hours(self):
        off = sorted(abs(p.peak(p.solve(q.few, q.few_mixed, FIT)[0])[1] - q.hour / 10)
                     for q in FOUND if q.hour and q.sure)
        self.assertEqual(CHECKS["hour"], {"pours": str(len(off)), "median": f"{off[len(off) // 2]:.1f}",
                                          "most": f"{off[-1]:.1f}"})

    def test_the_limit(self):
        hotter = float(TABLE["spread"]["hotter_f"])
        over = [float(row["measured_f"]) > 160 for row in TABLE["pours"]]
        self.assertEqual((CHECKS["limit"]["over"], CHECKS["limit"]["under"]), (str(sum(over)), str(60 - sum(over))))
        for name, more in (("told", hotter), ("published", 0), ("quick", 0)):
            said = [float(row[name + "_f"]) + more > 160.0001 for row in TABLE["pours"]]
            self.assertEqual(CHECKS["limit"][name],
                             {"let_pass": str(sum(o and not s for o, s in zip(over, said))),
                              "held_back": str(sum(s and not o for o, s in zip(over, said)))}, name)

    def test_eight_of_ten_pours_were_within_the_spread(self):
        cooler, hotter, worst = (float(TABLE["spread"][key]) for key in ("cooler_f", "hotter_f", "worst_f"))
        above, under, most = [], [], []
        for name in ("told_f", "command_f"):
            for iowa in (True, False):
                more = [float(row["measured_f"]) - float(row[name]) for row in TABLE["pours"]
                        if not row["at_least"] and (row["report"] == "iowa-2014") == iowa]
                above.append((sum(m > hotter + 0.01 for m in more), len(more) // 10))
                under.append((sum(m < cooler - 0.01 for m in more), len(more) // 10))
                most.append(max(more))
        # At each end a tenth of one group lies outside by one of the two ways, and no more than that anywhere.
        for ends in (above, under):
            self.assertTrue(all(n <= tenth for n, tenth in ends) and any(n == tenth for n, tenth in ends), ends)
        self.assertAlmostEqual(worst, max(most))

    def test_the_side_cannot_be_told(self):
        found, seen = CHECKS["difference"], []
        for curves in json.loads(x.CURVES.read_text(encoding="utf-8")).values():
            if "side" in curves:
                pairs = zip(curves["middle"].split(), curves["side"].split())
                seen.append(max(int(a) - int(b) for a, b in pairs if a != "-" and b != "-") / 10)
        self.assertEqual((found["pours"], float(found["measured_least"]), float(found["measured_most"])),
                         (str(len(seen)), min(seen), max(seen)))
        self.assertAlmostEqual(float(found["measured_mean"]), sum(seen) / len(seen), delta=0.051)
        self.assertGreater(float(found["rms"]), float(found["rms_if_always_the_mean"]))
        self.assertLess(int(found["correlation_percent"]), 40)

    def test_the_tested_inputs(self):
        tested = {row["input"]: (float(row["least"]), float(row["most"])) for row in TABLE["tested"]}
        self.assertEqual(tested["thick_ft"], (3.25, 10.0))
        # Without the pour whose thermometers stopped at 185 °F.
        self.assertEqual(tested["placed_f"], (45.2, 87.0))
        self.assertEqual(tested["cementitious_lb"], (506, 690))
        with open(p.FOLDER / "weather.csv", encoding="utf-8", newline="") as f:
            air = [float(row["air_c"]) * 1.8 + 32 for row in csv.DictReader(f)]
        self.assertAlmostEqual(tested["air_f"][0], min(air), delta=0.06)
        self.assertAlmostEqual(tested["air_f"][1], max(air), delta=0.06)


class Answers(unittest.TestCase):
    def test_the_warmest_that_the_concrete_may_be(self):
        for args in p.ASKED[:4]:
            found, (pour, mixed, limit, _) = p.answer(TABLE, args), p.question(TABLE, args)
            hotter, warm = p.scaled(TABLE["spread"]["hotter_f"], 10), int(found["place_at_most_f"])
            for placed, passes in ((warm, True), (warm + 1, False)):
                most, _ = p.peak(p.solve({**pour, "placed": p.celsius(10 * placed)}, mixed, FIT)[0])
                self.assertEqual(most + hotter <= limit, passes, (args, placed))

    def test_what_lies_outside_of_what_was_tried_is_named(self):
        found = [p.answer(TABLE, args)["beyond"] for args in p.ASKED]
        self.assertEqual([[row["input"] for row in rows] for rows in found],
                         [[], [], ["air_f"], [], ["thick_ft", "slag_percent", "air_f"]])
        self.assertEqual(found[4][0], {"input": "thick_ft", "asked": "12.50", "least": "3.25", "most": "10.00"})

    def test_a_tight_blanket_makes_it_hotter(self):
        for args in p.ASKED:
            found = p.answer(TABLE, args)
            if "blanket" not in args:
                self.assertIsNone(found["tight_blanket_f"])
                continue
            pour, mixed, _, _ = p.question(TABLE, args)
            most, _ = p.peak(p.solve(pour, mixed, (FIT[0], FIT[1], 500))[0])
            self.assertEqual(found["tight_blanket_f"], p.ten(most))
            self.assertGreater(most, p.scaled(found["peak_f"], 10) + 20)

    def test_no_concrete_is_cold_enough_for_a_low_limit(self):
        self.assertIsNone(p.answer(TABLE, {**p.ASKED[2], "limit-f": "100"})["place_at_most_f"])
        self.assertEqual(p.answer(TABLE, {**p.ASKED[1], "limit-f": "230"})["place_at_most_f"], "110")

    def test_the_air_of_a_month_is_that_of_the_plants_station(self):
        pour, _, _, name = p.question(TABLE, p.ASKED[1])
        weather = json.loads((p.ROOT / "archive/twin/weather.json").read_text(encoding="utf-8"))
        station = next(row["station"] for row in weather["plants"] if row["msha_id"] == "1300095")
        self.assertEqual(name, station)
        march = next(row for row in weather["stations"] if row["station"] == station)["months"][2]
        self.assertEqual((pour["air"], pour["wind"]), (round(float(march["mean_c"]) * 10**6),
                                                       round(float(march["wind_m_s"]) * 10)))


if __name__ == "__main__":
    unittest.main()
