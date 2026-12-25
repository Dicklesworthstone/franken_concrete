#!/usr/bin/env python3
"""Tests of tools/twin/swing_table.py: which kilns and ports give way when the demand for cement changes."""

from fractions import Fraction
import importlib.util
import json
import math
from pathlib import Path
import random
import sys
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("swing_table", HERE / "swing_table.py")
s = importlib.util.module_from_spec(spec)
sys.modules["swing_table"] = s
spec.loader.exec_module(s)

DEMAND, IMPORTS = s.read(s.DEMAND), s.read(s.IMPORTS)
TABLE = json.loads(s.TABLE.read_text(encoding="utf-8"))
FITS = TABLE["checks"]["fits"]


def ports(year, *rows, columns=(2, 4, 6, 8, 10, 12)):
    """A made-up workbook with a sheet like table 18."""
    heads = [""] * (columns[-1] + 1)
    for j, name in zip(columns, ("Quantity", "Customs", "C.i.f.3") * 2):
        heads[j] = name

    def placed(name, *cells):
        row = [name, *[""] * columns[-1]]
        for j, cell in zip(columns, cells):
            row[j] = cell
        return row
    return {"T18": [["TABLE 18"], ["U.S. IMPORTS FOR CONSUMPTION OF HYDRAULIC CEMENT AND CLINKER, BY CUSTOMS DISTRICT"],
                    ["", "", str(year - 1)], heads, *(placed(*row) for row in rows)]}


def areas(year, *rows):
    return {"T9": [["TABLE 9"], ["PORTLAND CEMENT AND MASONRY CEMENT SHIPMENTS TO FINAL CUSTOMER"],
                   ["Destination and origin", "", *(c for y in (year - 1, year) * 2 for c in (str(y), ""))], *rows]}


class Workbooks(unittest.TestCase):
    def test_a_district_has_the_sum_of_its_countries_or_one_row_with_its_only_country(self):
        found = list(s.import_rows(2012, ports(
            2012, ["Tampa, FL:"], ["Canada", "1", "2", "3", "4", "5", "6"], ["Total", "7", "8", "9", "1.5", "2", "3"],
            ["Laredo, TX, Mexico", "4", "5", "6", "7", "8", "9"], ["New York City, NY: Other", *["(5)"] * 6],
            ["Grand total", "11", "13", "15", "8.5", "10", "12"])))
        self.assertEqual(found, [
            (2012, "Tampa, FL", 2011, 7000, 8000, 9000), (2012, "Tampa, FL", 2012, 1500, 2000, 3000),
            (2012, "Laredo, TX", 2011, 4000, 5000, 6000), (2012, "Laredo, TX", 2012, 7000, 8000, 9000),
            (2012, "New York, NY", 2011, 0, 0, 0), (2012, "New York, NY", 2012, 0, 0, 0),
            (2012, "all", 2011, 11000, 13000, 15000), (2012, "all", 2012, 8500, 10000, 12000)])

    def test_a_heading_stays_one_with_a_stray_number_or_on_the_next_page(self):
        found = list(s.import_rows(2006, ports(
            2006, ["Norfolk, VA:", *"000000"], ["Bulgaria", *"111111"],
            ["Norfolk, VA—Continued:", "", "", "", "", "", "5"], ["France", *"222222"],
            ["Total", *"333333"], columns=(2, 4, 6, 9, 11, 13))))
        self.assertEqual(found, [(2006, "Norfolk, VA", y, 3000, 3000, 3000) for y in (2005, 2006)])

    def test_a_sum_without_a_name_counts_only_where_it_was_looked_up(self):
        rows = [["Croatia", *"111111"], ["Total", *"222222"]]
        self.assertEqual({r[1] for r in s.import_rows(2010, ports(2010, *rows))}, {"Tampa, FL"})
        self.assertEqual(list(s.import_rows(2015, ports(2015, *rows))), [])
        with self.assertRaisesRegex(s.Refusal, "2011 has a sum of no customs district"):
            list(s.import_rows(2011, ports(2011, *rows)))

    def test_a_footnote_is_less_than_half_a_unit(self):
        self.assertEqual([s.number(c) for c in ("(5)", "-4", "--", "", "1.2345", "12")], [0, 0, 0, 0, 1235, 12000])
        with self.assertRaises(ArithmeticError):
            s.number("r")

    def test_destinations_are_read_and_origins_are_not(self):
        found = list(s.demand_rows(2012, areas(
            2012, ["Destination:"], ["Alabama", "", "1", "", "2", "", "3", "", "(4)"],
            ["Illinois, metropolitan Chicago3", "", "5", "r", "6", "", "--", "", "7"],
            ["Origin:"], ["Alabama", "", *"9 9 9 9".split(" ")])))
        self.assertEqual(found, [
            (2012, "Alabama", 2011, 1000, 3000), (2012, "Alabama", 2012, 2000, 0),
            (2012, "Illinois, metropolitan Chicago", 2011, 5000, 0),
            (2012, "Illinois, metropolitan Chicago", 2012, 6000, 7000)])
        with self.assertRaisesRegex(s.Refusal, "other years"):
            list(s.demand_rows(2013, areas(2012)))

    def test_the_extracts_are_what_the_workbooks_hold(self):
        if not all(s.sk.stored(row).exists() for row in s.sk.listed()):
            self.skipTest("the workbooks are not on this machine; stock_table.py --fetch gets them")
        demand, imports = s.usgs_years()
        self.assertEqual(s.written(s.DEMAND_HEAD, demand), s.DEMAND.read_bytes())
        self.assertEqual(s.written(s.IMPORTS_HEAD, imports), s.IMPORTS.read_bytes())

    def test_ports_and_areas_add_up_to_the_printed_sums(self):
        tons = {key: int(r["tons"]) for key, r in s.last_printed(IMPORTS, "port").items()}
        shipped = {key: int(r["portland"]) for key, r in s.last_printed(DEMAND, "area").items()}
        for year in range(2003, 2024):
            off = sum(t for (p, y), t in tons.items() if y == year and p != "all") - tons["all", year]
            self.assertLess(abs(off), 13_000, year)
            sums = "Total", "Grand total", "Puerto Rico"
            off = sum(t for (a, y), t in shipped.items() if y == year and a not in sums and "Foreign" not in a)
            off -= shipped["Total", year]
            # The sum of 2023 is printed in half millions.
            self.assertLess(abs(off), 280_000 if year == 2023 else 7_000, year)

    def test_the_one_number_at_odds_is_the_one_that_was_looked_up(self):
        self.assertEqual(TABLE["at_odds"], [
            {"port": "Nogales, AZ", "year": "2004", "printed": "546000", "used": "847000"}])
        # With the printed one the ports of 2004 miss their own sum by those 301,000 t.
        last = {r["port"]: int(r["tons"]) for r in IMPORTS if (r["yearbook"], r["year"]) == ("2005", "2004")}
        self.assertEqual(last.pop("all") - sum(last.values()), 299_000)


def world(kilns=2, freight=5, cents=((0, 1000), (500, 500), (1000, 0))):
    return s.World([list(row) for row in cents], kilns, freight)


class Rule(unittest.TestCase):
    def test_the_power_of_e(self):
        for x in range(-30_000, 20_000, 37):
            found, true = s.power(x * s.ONE // 1000) / s.ONE, math.exp(x / 1000)
            self.assertAlmostEqual(found, true, delta=max(2e-6 * true, 3e-9), msg=x)

    def test_five_dollars_nearer_sells_e_times_as_much(self):
        # Three alike sources at 0, 5 and 10 dollars from the only area.
        sent = world(cents=((0,), (500,), (1000,))).sent([s.STRONG] * 3, [1_000_000])
        parts = [math.exp(-n) for n in range(3)]
        for found, part in zip(sent, parts):
            self.assertAlmostEqual(found, 1e6 * part / sum(parts), delta=2)

    def test_the_pulls_are_those_that_made_the_supply(self):
        true = [s.STRONG, s.STRONG // 50, s.STRONG // 7]
        demand = [3_000_000, 1_000_000]
        w = world()
        found = w.pulls(w.sent(true, demand), demand)
        for a, b in zip(found, true):
            self.assertAlmostEqual(a / b, 1, delta=0.01)
        self.assertEqual(w.pulls([0, 1_000_000, 3_000_000], demand)[0], 0)

    def test_without_a_price_of_idle_kilns_all_who_sell_in_an_area_lose_the_same_share(self):
        w, demand = world(), [3_000_000, 1_000_000]
        pull = [s.STRONG, s.STRONG // 2, s.STRONG // 3]
        before = w.sent(pull, demand)
        made = before[:2], sum(before[:2]), sum(before[:2])
        after, _ = w.after(pull, [2_400_000, 800_000], made, [2_000_000] * 2, [2_000_000] * 2, 0)
        for a, b in zip(after, before):
            self.assertAlmostEqual(a / b, 0.8, delta=1e-5)

    def test_an_idle_kiln_gets_cheaper_and_takes_from_the_ports(self):
        w, demand = world(), [3_000_000, 1_000_000]
        pull = [s.STRONG, s.STRONG // 2, s.STRONG // 3]
        before = w.sent(pull, demand)
        capacity = [2 * t for t in before[:2]]
        made = [t * 9 // 10 for t in before[:2]]
        half = made, sum(made), sum(before[:2])
        after, use = w.after(pull, [1_500_000, 500_000], half, capacity, capacity, 40)
        self.assertLess(after[2] / before[2], 0.4)
        self.assertGreater(min(a / b for a, b in zip(after[:2], before)), 0.5)
        self.assertEqual(round(sum(after) / 1000), 2000)
        # The split is the one at which pull and use fit each other, worked out here another way.
        pulls = [p * math.exp(-40 * (u / s.ONE - m / c) / 5) for p, u, m, c in zip(pull, use, made, capacity)]
        pulls.append(pull[2])
        near = [[1, math.exp(-2)], [math.exp(-1), math.exp(-1)], [math.exp(-2), 1]]
        for i in range(3):
            tons = sum(d * pulls[i] * near[i][j] / sum(p * n[j] for p, n in zip(pulls, near))
                       for j, d in enumerate((1_500_000, 500_000)))
            self.assertAlmostEqual(after[i] / tons, 1, delta=1e-4)
        for t, u, c in zip(after, use, capacity):
            self.assertAlmostEqual(t * 0.9 / c, u / s.ONE, delta=1e-5)

    def test_more_capacity_sells_more_and_a_dearer_port_less(self):
        w, demand = world(), [3_000_000, 1_000_000]
        pull = [s.STRONG, s.STRONG // 2, s.STRONG // 3]
        before = w.sent(pull, demand)
        made = before[:2], sum(before[:2]), sum(before[:2])
        capacity = [t * 5 // 4 for t in before[:2]]
        bigger, _ = w.after(pull, demand, made, capacity, [2 * capacity[0], capacity[1]], 20)
        self.assertGreater(bigger[0], before[0] * 1.1)
        dearer, _ = w.after(pull, demand, made, capacity, capacity, 0, [500])
        # One area at a time: the port's pull falls by e.
        for j, d in enumerate(demand):
            only = [d if i == j else 0 for i in range(2)]
            old = w.sent(pull, only)
            new = w.sent([*pull[:2], round(pull[2] / math.e)], only)
            self.assertAlmostEqual(new[2] / new[0], old[2] / old[0] / math.e, delta=1e-4)
        self.assertAlmostEqual(dearer[2], sum(
            w.sent([*pull[:2], round(pull[2] / math.e)], [d if i == j else 0 for i in range(2)])[2]
            for j, d in enumerate(demand)), delta=30)

    def test_a_port_gets_dearer_by_what_its_price_rose_more_than_the_mills(self):
        y = s.Years.__new__(s.Years)
        # Dollars and tons of four ports in two years; the mills' price rose from 80 to 100 dollars.
        y.landed = {1: [600, 600, 0, 600], 2: [1500, 750, 900, 9000]}
        y.imports = {1: [10, 10, 0, 10], 2: [20, 10, 10, 9]}
        y.price = {1: s.Fraction(80), 2: s.Fraction(100)}
        # 75 dollars are 60 of the first year, as before; a port that opened has no rise; 40 dollars are the most.
        self.assertEqual(s.Trial(y).dearer(1, 2), [0, 0, 0, 4000])
        y.landed[2][0] = 1700
        self.assertEqual(s.Trial(y).dearer(1, 2)[0], 800)

    def test_far_more_than_the_capacity_still_settles(self):
        w = world()
        pull = [s.STRONG, s.STRONG // 2, s.STRONG // 10**6]
        before = w.sent(pull, [1_000_000, 1_000_000])
        made = before[:2], sum(before[:2]), sum(before[:2])
        _, use = w.after(pull, [1_600_000] * 2, made, before[:2], before[:2], 60)
        self.assertTrue(all(1.4 * s.ONE < u < 1.8 * s.ONE for u in use))


class Planted(s.Years):
    """Made-up years in which the sources follow the rule with numbers that are known."""

    def __init__(self, freight, use, seed=1, noise=0.0):
        rng = random.Random(seed)
        self.districts, self.ports = [f"d{i}" for i in range(5)], [f"p{i}" for i in range(4)]
        self.areas = [f"a{j}" for j in range(12)]
        at = [(rng.random() * 40, rng.random() * 40) for _ in range(9 + 12)]
        self.cents = [[round(100 * math.dist(a, b)) for b in at[9:]] for a in at[:9]]
        w = s.World(self.cents, 5, freight)
        pull = [round(s.STRONG * math.exp(-2 * rng.random())) for _ in range(9)]
        size = [rng.uniform(1e6, 4e6) for _ in self.areas]
        self.demand, self.clinker, self.imports, self.capacity = {}, {}, {}, {}
        first = w.sent(pull, [round(x) for x in size])
        capacity = [t * 5 // 4 for t in first[:5]]
        made = first[:5], sum(first[:5]), sum(first[:5])
        for y in range(s.FIRST, s.LAST + 1):
            level = 1 + 0.35 * math.sin(y * 1.3)
            self.demand[y] = [round(x * level * rng.uniform(0.85, 1.15)) for x in size]
            sent, _ = w.after(pull, self.demand[y], made, capacity, capacity, use)
            sent = [round(t * math.exp(rng.gauss(0, noise))) for t in sent]
            self.clinker[y], self.imports[y], self.capacity[y] = sent[:5], sent[5:], capacity


class Fits(unittest.TestCase):
    def test_numbers_that_were_planted_are_found_in_both_halves(self):
        for freight, use in ((8, 20), (5, 40), (12, 0)):
            trial = s.Trial(Planted(freight, use))
            for fit in s.check_fits(trial):
                self.assertEqual((fit["freight"], fit["use"]), (str(freight), str(use)))
                self.assertLess(float(fit["misplaced"]["this"]), 0.3)

    def test_where_idle_kilns_do_not_matter_no_price_is_found_for_them(self):
        trial = s.Trial(Planted(8, 0, seed=3, noise=0.05))
        for fit in s.check_fits(trial):
            self.assertIn(fit["use"], ("0", "10"))
            self.assertAlmostEqual(float(fit["misplaced"]["this"]), float(fit["misplaced"]["freight_alone"]), delta=0.5)

    def test_wrong_places_are_worse_where_places_matter(self):
        years = Planted(5, 20)
        trial = s.Trial(years)
        fits = s.check_fits(trial)
        for step in (1, 2):
            for wrong, fit in zip(s.traded(years, step, fits), fits):
                self.assertGreater(wrong, 3 * Fraction(fit["misplaced"]["this"]) + 1)

    def test_no_half_is_judged_with_its_own_numbers(self):
        early, late = ["2004", "2012"], ["2013", "2023"]
        self.assertEqual([(f["fitted_on"], f["judged_on"]) for f in FITS], [(early, late), (late, early)])
        self.assertEqual([f["questions"] for f in FITS], ["40", "30"])

    kept = None

    def trial(self, years):
        self.kept = self.kept or s.Trial(years)
        return self.kept

    def test_no_change_and_in_step_by_hand(self):
        y = s.Years()
        for fit in FITS:
            first, last = map(int, fit["judged_on"])
            asked = [(b, t) for b in range(first, last) for t in range(b + 1, min(b + 5, last) + 1)]
            wrong, moved, tons, sums, worse = 0, 0, 0, [0, 0, 0, 0], {}
            for b, t in asked:
                then, now = y.clinker[b] + y.imports[b], y.clinker[t] + y.imports[t]
                wrong += sum(abs(a - x) for a, x in zip(then, now))
                for i, (old, new) in enumerate(((y.clinker[b], y.clinker[t]), (y.imports[b], y.imports[t]))):
                    sums[i] += abs(sum(old) - sum(new))
                    sums[i + 2] += sum(new)
                told = self.trial(y).told(b, t, int(fit["freight"]), int(fit["use"]))
                mine = sum(abs(a - x) for a, x in zip(told[0] + told[1], now))
                worse[t] = worse.get(t, 0) + mine - sum(abs(a - x) for a, x in zip(then, now))
                tons += sum(now)
                rise = sum(y.demand[t]) / sum(y.demand[b])
                bigger = [new / old for new, old in zip(y.capacity[t], y.capacity[b])]
                made = [m * g for m, g in zip(y.clinker[b], bigger)]
                made = [m * rise * sum(y.clinker[b]) / sum(made) for m in made]
                moved += sum(abs(a - x) for a, x in zip(made + [p * rise for p in y.imports[b]], now))
            self.assertAlmostEqual(float(fit["misplaced"]["no_change"]), 100 * wrong / tons, delta=0.051)
            self.assertAlmostEqual(float(fit["misplaced"]["in_step"]), 100 * moved / tons, delta=0.2)
            for i, key in enumerate(("all_clinker", "all_imports")):
                self.assertAlmostEqual(float(fit[key]["no_change"]), 100 * sums[i] / sums[i + 2], delta=0.051)
            self.assertEqual(fit["years_worse"]["no_change"], [str(t) for t, more in sorted(worse.items()) if more > 0])

    def test_misses_and_swings_by_the_numbers_of_the_other_half(self):
        y = s.Years()
        late, early = FITS  # judged on the late years, and on the early ones

        def told(b, t, fit):
            return self.trial(y).told(b, t, int(fit["freight"]), int(fit["use"]))
        for swing, fit in zip(TABLE["checks"]["swings"], (early, late)):
            b, t = int(swing["from"]), int(swing["to"])
            self.assertTrue(int(fit["judged_on"][0]) <= b < t <= int(fit["judged_on"][1]))
            for i, (key, true) in enumerate((("clinker", y.clinker), ("imports", y.imports))):
                before = sum(true[b])
                for shown, tons in zip(swing[key], (told(b, t, fit)[i], true[t])):
                    self.assertAlmostEqual(int(shown), 100 * (sum(tons) / before - 1), delta=0.51)
        off, whole = [0] * len(TABLE["origins"]), [0] * len(TABLE["origins"])
        for fit in FITS:
            first, last = map(int, fit["judged_on"])
            for b in range(first, last):
                for t in range(b + 1, min(b + 5, last) + 1):
                    rows = zip(sum(told(b, t, fit), []), y.clinker[t] + y.imports[t])
                    for i, (mine, true) in enumerate(rows):
                        off[i] += abs(mine - true)
                        whole[i] += true
        for origin, wrong, tons in zip(TABLE["origins"], off, whole):
            self.assertAlmostEqual(float(origin["miss"]), 100 * wrong / tons, delta=0.51, msg=origin["name"])

    def test_the_words_follow_from_the_numbers(self):
        for fit, (least, _) in zip(FITS, TABLE["checks"]["other_places"]):
            mine = float(fit["misplaced"]["this"])
            self.assertLess(mine, min(float(x) for name, x in fit["misplaced"].items() if name != "this"))
            self.assertLess(mine, float(least))
        crash, growth = TABLE["checks"]["swings"]
        self.assertEqual((crash["demand"], crash["clinker"][1], crash["imports"][1]), ("-44", "-37", "-81"))
        # "In the crash of 2009 and in the growth until 2022 the rule has the kilns make too much."
        for swing in (crash, growth):
            self.assertGreater(int(swing["clinker"][0]), int(swing["clinker"][1]) + 5)
        # "no change at all was in the latest ones"
        self.assertEqual(FITS[0]["years_worse"]["no_change"][-2:], ["2022", "2023"])
        # "For the two sums `follow` was a little nearer since 2013 and much farther off before"
        late, early = FITS
        for key in ("all_clinker", "all_imports"):
            self.assertTrue(-2 < float(late[key]["follow"]) - float(late[key]["this"]) < 0)
            self.assertGreater(float(early[key]["follow"]), 1.4 * float(early[key]["this"]))
        near = {(f, u): float(x) for f, u, x, _ in TABLE["checks"]["near"]}
        self.assertEqual(min(near.values()), near[TABLE["freight"], TABLE["use"]])
        self.assertLessEqual(max(near.values()) - min(near.values()), 0.21)
        self.assertGreater(len(near), 2)
        checks = {k: list(map(float, v)) for k, v in TABLE["checks"]["not_asked"].items()}
        self.assertTrue(all(p > 1.5 * t for p, t in zip(checks["port_prices"], checks["this"])))
        early, late = (a - b for a, b in zip(checks["first_capacity"], checks["this"]))
        self.assertTrue(early > 0 > late)
        # Neither number lies at the end of what was tried, except that nothing cheaper than no price can be tried.
        for f in (*FITS, TABLE):
            self.assertIn(int(f["freight"]), s.FREIGHT[1:-1])
            self.assertIn(int(f["use"]), s.USE[1:-1])


class Questions(unittest.TestCase):
    def test_what_the_kilns_do_not_send_the_ports_do(self):
        for change, area in ((-20, None), (50, None), (37, None), (10, "Texas, southern"), (-50, "Florida")):
            found = s.swung(TABLE, change, area)
            before, after = map(int, found["demand"])
            cement = Fraction(int(TABLE["cement"]), int(found["clinker"]["before"]))
            moved = sum((int(found[k]["after"]) - int(found[k]["before"])) * f
                        for k, f in (("clinker", cement), ("imports", 1)))
            self.assertAlmostEqual(float(moved / (after - before)), 1, delta=0.002, msg=(change, area))
            part = 100 * (int(found["clinker"]["after"]) - int(found["clinker"]["before"])) * cement / (after - before)
            self.assertAlmostEqual(float(found["kilns_part"]), float(part), delta=0.3)

    def test_imports_swing_more_than_kilns(self):
        for change in (-50, -20, 20, 50):
            found = s.swung(TABLE, change, None)
            clinker, imports = (abs(float(found[k]["change_percent"])) for k in ("clinker", "imports"))
            self.assertLess(clinker, abs(change))
            self.assertGreater(imports, 1.5 * abs(change))

    def test_one_area_moves_its_neighbors_and_hardly_the_far_coast(self):
        found = {r["name"]: r for r in s.swung(TABLE, -50, "Florida")["origins"]}
        self.assertLess(float(found["Tampa, FL"]["change_percent"]), -50)
        self.assertLess(float(found["Florida"]["change_percent"]), -20)
        self.assertLess(abs(float(found["California"]["change_percent"])), 0.1)

    def test_use_is_the_tons_over_the_capacity(self):
        capacity = {o["name"]: o["capacity"] for o in TABLE["origins"]}
        for r in s.swung(TABLE, -20, None)["origins"]:
            if r["kind"] == "port":
                self.assertIsNone(r["use"])
                continue
            for tons, use in zip((r["before"], r["after"]), r["use"]):
                self.assertAlmostEqual(float(use), 100 * int(tons) / int(capacity[r["name"]]), delta=0.051)

    def test_the_near_pairs_have_the_answers_that_they_would_give(self):
        near = TABLE["checks"]["near"]
        cents = [list(map(int, o["cents"])) for o in TABLE["origins"]]
        tons = [int(o["tons"]) for o in TABLE["origins"]]
        made = tons[:18], sum(tons[:18]), int(TABLE["cement"])
        capacity = [int(o["capacity"]) for o in TABLE["origins"][:18]]
        demand = [int(t) for _, t in TABLE["areas"]]
        for freight, use, _, fall in (near[0], near[-1]):
            w = s.World(cents, 18, int(freight))
            pull = w.pulls([m * made[2] // made[1] for m in made[0]] + tons[18:], demand)
            sent = [w.after(pull, [t * part // 5 for t in demand], made, capacity, capacity, int(use))[0]
                    for part in (5, 4)]
            self.assertAlmostEqual(float(fall), 100 * (sum(sent[1][:18]) / sum(sent[0][:18]) - 1), delta=0.06)
        [mine] = [row for row in near if row[:2] == [TABLE["freight"], TABLE["use"]]]
        self.assertEqual(mine[3], s.swung(TABLE, -20, None)["clinker"]["change_percent"])

    def test_districts_that_would_need_more_kilns_are_named(self):
        found = s.swung(TABLE, 50, None)
        over = [r["name"] for r in found["origins"] if r["use"] and float(r["use"][1]) > 100]
        self.assertEqual(found["too_full"], over)
        self.assertIn("Kansas", over)
        self.assertEqual(s.swung(TABLE, -20, None)["too_full"], [])

    def test_every_question_settles(self):
        # The command has no answer for a question that does not settle, so the ends of all of them are asked here.
        for area in [None, *(a for a, _ in TABLE["areas"])]:
            for change in (-s.MOST, s.MOST):
                for part in ("clinker", "imports"):
                    of = s.swung(TABLE, change, area)[part]
                    self.assertEqual(int(of["after"]) < int(of["before"]), change < 0, (area, change, part))

    def test_what_cannot_be_answered_is_refused(self):
        for asked, words in (({"percent": "0"}, "from -50 to 50"), ({"percent": "51"}, "from -50 to 50"),
                             ({"percent": "-51"}, "from -50 to 50"), ({"percent": "+5"}, "from -50 to 50"),
                             ({"percent": "05"}, "from -50 to 50"), ({"percent": "1.5"}, "from -50 to 50"),
                             ({"percent": "1\u0662"}, "from -50 to 50"), ({"area": "Florida"}, "goes with --percent"),
                             ({"percent": "5", "area": "Hawaii"}, "no area is called")):
            with self.assertRaisesRegex(s.Refusal, words):
                s.answer(TABLE, **asked)
        self.assertEqual(s.answer(TABLE), {"swung": None})


class Table(unittest.TestCase):
    def test_it_is_rebuilt_byte_for_byte(self):
        table = s.build()
        self.assertEqual(s.encode(table), s.TABLE.read_bytes())
        self.assertEqual(s.answers(table), s.ANSWERS.read_bytes())

    def test_the_last_year_is_usgss(self):
        tons, used = s.last_printed(IMPORTS, "port"), s.last_printed(DEMAND, "area")
        self.assertEqual(len(TABLE["areas"]), 55)
        for area, wanted in TABLE["areas"]:
            row = used[area, 2023]
            self.assertEqual(int(wanted), int(row["portland"]) + int(row["masonry"]), area)
        prices = json.loads(s.pr.TABLE.read_text(encoding="utf-8"))["rows"]
        rows = {r["district"]: r for r in prices if r["year"] == "2023"}
        for o in TABLE["origins"]:
            true = tons[o["name"], 2023]["tons"] if o["kind"] == "port" else rows[o["name"]]["made"]
            self.assertEqual(o["tons"], true, o["name"])
            self.assertEqual(len(o["cents"]), len(TABLE["areas"]))
        self.assertEqual(len([o for o in TABLE["origins"] if o["kind"] == "kilns"]), 18)
        out = sum(int(r["tons"]) for (p, y), r in tons.items() if y >= s.FIRST and p in TABLE["left_out"])
        every = sum(int(r["tons"]) for (p, y), r in tons.items() if y >= s.FIRST and p != "all"
                    and not p.endswith((", AK", ", HI", ", PR")) and "Virgin" not in p)
        self.assertAlmostEqual(float(TABLE["left_out_percent"]), 100 * out / every, delta=0.051)

    def test_freight_to_an_area_is_that_of_its_people(self):
        # Worked out another way for a port with two towns, one that reaches a part of the area only, and one far away.
        route = json.loads(s.rt.TABLE.read_text(encoding="utf-8"))
        at = [o["id"] for o in route["origins"]]
        ways, people = s.rt.Ways(route), s.ht.counties()
        point = {row[3]: row[2] for rows in people.values() for row in rows}
        for port, towns, state, area, some in (
                ("Houston-Galveston, TX", ("Houston, TX", "Galveston, TX"), "Texas", "Texas, southern", True),
                ("Great Falls, MT", ("Great Falls, MT",), "Montana", "Montana", True),
                ("Tampa, FL", ("Tampa, FL",), "Ohio", "Ohio", False)):
            best = [{route["counties"][j][0]: way[0] for j, way in ways.best(at.index(f"port:{town}")).items()}
                    for town in towns]
            reached = {code: min(b[code] for b in best if code in b) for b in best for code in b}
            divided = s.ht.areas(people).get(state, {})
            cost = heads = beyond = 0
            for name, many, _, code in people[state]:
                if divided.get(name, area) != area:
                    continue
                away, near = min((math.dist(point[code], point[other]), other) for other in reached)
                cost += (reached[near] + away * 1.25 * 72_949 / 1e6) * many
                heads += many
                beyond += near != code
            self.assertEqual(beyond > 0, some, port)
            [row] = [o for o in TABLE["origins"] if o["name"] == port]
            cents = int(row["cents"][[a for a, _ in TABLE["areas"]].index(area)])
            self.assertAlmostEqual(cents, cost / heads / 10, delta=0.52, msg=port)


if __name__ == "__main__":
    unittest.main()
