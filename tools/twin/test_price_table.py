#!/usr/bin/env python3
"""Tests of tools/twin/price_table.py: what cement sold for at the mill, by district and year."""

from fractions import Fraction
import importlib.util
import json
from pathlib import Path
import random
import sys
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("price_table", HERE / "price_table.py")
p = importlib.util.module_from_spec(spec)
sys.modules["price_table"] = p
spec.loader.exec_module(p)

SOLD, KILNS = p.read(p.SOLD), p.read(p.KILNS)
TABLE = json.loads(p.TABLE.read_text(encoding="utf-8"))
DISTRICTS, YEARS = p.sk.DISTRICTS, range(p.FIRST, p.LAST + 1)


def sold(*rows, year=2011):
    """A made-up book with a sheet like table 11: name, then tons, dollars and dollars per ton for two years."""
    heads = ["District", "Quantity", "Total", "Average", "Quantity", "Total", "Average"]
    return {"T11": [["TABLE 11"], ["PORTLAND CEMENT SHIPPED IN THE UNITED STATES, BY DISTRICT"],
                    ["", str(year - 1), "", "", str(year), "", ""], heads,
                    ["Maine and New York1", "10", "700", "70", "20", "1600", "80"], *rows]}


def printed(book, row, year, tons, dollars, cents):
    return {"yearbook": str(book), "row": row, "year": str(year), "tons": str(tons), "dollars": str(dollars),
            "cents_per_ton": str(cents)}


class Workbooks(unittest.TestCase):
    def rows(self, *rows):
        return list(p.rows_of(2011, sold(*rows), ["BY DISTRICT"], "SHIPPED",
                              [("quantity", 2), ("total", 2), ("average", 2)]))

    def test_a_row_is_read_by_its_columns_and_the_total_ends_the_table(self):
        found = self.rows(["Kansas", "1", "2", "3", "4", "5", "6"], ["1See the note", "", "", "", "", "", ""],
                          ["Total or average", "9", "9", "9", "9", "9", "9"],
                          ["Puerto Rico", "1", "W", "W", "1", "W", "W"])
        # The cells come by kind: tons of both years, dollars of both, averages of both.
        self.assertEqual(found, [("Maine and New York", ["10", "20", "700", "1600", "70", "80"]),
                                 ("Kansas", ["1", "4", "2", "5", "3", "6"]), ("Total or average", ["9"] * 6)])

    def test_a_row_with_another_name_or_no_total_is_refused(self):
        with self.assertRaisesRegex(p.Refusal, "unknown row 'Guam'"):
            self.rows(["Guam", "1", "2", "3", "4", "5", "6"], ["Total", "1", "1", "1", "1", "1", "1"])
        with self.assertRaisesRegex(p.Refusal, "no total"):
            self.rows(["Kansas", "1", "2", "3", "4", "5", "6"])

    def test_a_number_is_read_in_its_unit_and_a_withheld_one_is_no_zero(self):
        self.assertEqual(p.whole("3556.2160023600004"), 3_556_216)
        self.assertEqual(p.whole(" 75.905 ", 100), 7591)
        self.assertEqual((p.whole("--"), p.whole(""), p.whole("W")), (0, 0, ""))

    def test_the_extracts_are_what_the_workbooks_hold(self):
        if not all(p.sk.stored(row).exists() for row in p.sk.listed()):
            self.skipTest("the workbooks are not on this machine; stock_table.py --fetch gets them")
        self.assertEqual(p.extracted(), [path.read_bytes() for path in (p.SOLD, p.KILNS, p.INDEX)])


class Prices(unittest.TestCase):
    def test_a_district_of_several_rows_has_their_mean_by_tons(self):
        rows = [printed(2004, "Indiana", 2004, 3_000_000, 210_000_000, 7000),
                printed(2004, "Ohio", 2004, 1_000_000, 84_712_345, 8400),
                printed(2004, "Independent importers, n.e.c.", 2004, 5_000, 400_001, 8000)]
        found = p.merged(rows, 2004)
        self.assertEqual(found["Indiana and Ohio"], (4_000_000, 294_712_345, Fraction(7350, 100), True))
        self.assertEqual(found["Importers"], (5_000, 400_001, 80, False))
        self.assertEqual(p.merged(rows, 2003), {})

    def test_a_withheld_row_leaves_its_district_to_the_next_yearbook(self):
        rows = [printed(2010, "Pennsylvania, eastern", 2010, 3_000, 300_000, 10000),
                printed(2010, "Pennsylvania, western", 2010, "", "", ""),
                printed(2010, "Maine and New York", 2010, 1_000, 90_000, 9000),
                printed(2011, "Pennsylvania", 2010, 3_000, 300_000, 10000),
                printed(2011, "Maine and New York", 2010, 1_000, 80_000, 8000)]
        name = "Maine, New York, Pennsylvania"
        self.assertNotIn(name, p.merged(rows[:3], 2010))
        last, before = p.last_and_first(rows)
        self.assertEqual((last[name, 2010][2], before), (95, {}))

    def test_what_the_next_yearbook_says_counts(self):
        rows = [printed(2005, "Kansas", 2005, 1_000, 80_000, 8000), printed(2005, "Kansas", 2004, 1_000, 60_000, 6000),
                printed(2006, "Kansas", 2005, 1_000, 84_000, 8400), printed(2006, "Kansas", 2006, 1_000, 90_000, 9000)]
        last, before = p.last_and_first(rows)
        self.assertEqual([last["Kansas", y][2] for y in (2004, 2005, 2006)], [60, 84, 90])
        self.assertEqual({k: v[2] for k, v in before.items()}, {("Kansas", 2005): 80})
        found = p.check_revised(last, before)
        self.assertEqual(found, {"prices": "1", "by_more_than_1_percent": "1", "most": ["5.0", "Kansas", "2005"]})

    def test_a_row_is_at_odds_if_its_value_is_more_than_a_dollar_off(self):
        rows = [printed(book, name, year, 1_000, dollars, 10000) for book, name, year, dollars in (
            (2008, "Kansas", 2007, 101_000), (2008, "Missouri", 2007, 101_010), (2007, "Illinois", 2007, 200_000),
            (2023, "Illinois", 2023, 98_000))]
        found = [(r["row"], r["year"], r["what"], r["printed"], r["by_the_rest"], r["used"])
                 for r in p.check_at_odds(rows, [])]
        self.assertEqual(found, [("Missouri", "2007", "price", "100.00", "101.01", "100.00"),
                                 ("Illinois", "2023", "price", "100.00", "98.00", "100.00")])

    def test_a_capacity_at_odds_with_its_percentage_is_judged_by_the_daily_capacity(self):
        # 10,000 t a day for 365 days less 30.0 of maintenance are 3,350,000 t.
        row = {"yearbook": "2011", "row": "Kansas", "kilns": "3", "daily": "10000", "maintenance": "300",
               "made": "2680000"}
        for printed_one, use, used in ((3_350_000, 800, 3_350_000), (3_300_000, 807, 3_300_000),
                                       (2_350_000, 800, 3_350_000), (3_350_000, 700, 3_350_000)):
            r = {**row, "capacity": str(printed_one), "use": str(use)}
            self.assertEqual(p.kiln_use([r])["Kansas", 2011], (3, used, 2_680_000, Fraction(2_680_000, used)))
            self.assertEqual(len(p.check_at_odds([], [r])), abs(2_680_000 / printed_one - use / 1000) > 0.01)
        # 33,500,000 t a year are nearer to the 33,200,000 of the percentage. A leap year's day more turns the choice.
        r = {**row, "daily": "100000", "made": "26560000", "capacity": "33900000", "use": "800"}
        self.assertEqual(p.kiln_use([r])["Kansas", 2011][1], 33_200_000)
        self.assertEqual(p.kiln_use([{**r, "yearbook": "2012"}])["Kansas", 2012][1], 33_900_000)
        # The nation has USGS's percentage, not one from its rounded capacity.
        r = {**row, "row": "Total", "capacity": "3350000", "use": "803"}
        self.assertEqual(p.kiln_use([r])[p.NATION, 2011][3], Fraction(803, 1000))

    def test_a_value_of_four_digits_is_not_rounded(self):
        for dollars, is_rounded in ((84_700_000, True), (84_710_000, False)):
            found = p.merged([printed(2004, "Kansas", 2004, 1_000_000, dollars, 8470)], 2004)
            self.assertEqual(found["Kansas"][3], is_rounded)

    def test_three_digits_are_a_rounded_value(self):
        self.assertEqual([p.digits(x) for x in (7_820_000_000, 81_000_000, 269_943_560, 100)], [3, 2, 8, 1])


class Checks(unittest.TestCase):
    """Effects that were planted must be found, and noise must not be taken for one."""

    def test_what_is_left_out_has_no_part_in_the_rule(self):
        # Without a year the slope is the mean of the other two: 4, 3.5 and 1.5 against 1, 2 and 6.
        rows = [(year, name, Fraction(1), Fraction(y)) for year, name, y in ((1, "a", 1), (2, "b", 2), (3, "c", 6))]
        self.assertEqual(p.left_out(rows, 0), ["369.68", "324.04"])
        # Lines through three of these points miss the fourth by 2, 3/7, 12/7 and 3; their means by 3, 5/3, 1/3 and 5.
        points = [(Fraction(x), Fraction(y)) for x, y in ((0, 0), (1, 1), (2, 2), (3, 6))]
        self.assertEqual(p.one_out(points), ["303.7", "200.8"])

    def made_up(self, seed, rise=0.0, noise=0.03):
        rng = random.Random(seed)
        price, use = {}, {}
        for d in DISTRICTS:
            price[d, YEARS[0]] = Fraction(100)
            for y in YEARS:
                use[d, y] = (1, 1000, 0, Fraction(rng.randrange(400, 1000), 1000))
            for y in YEARS[:-1]:
                change = 1 + rise * (float(use[d, y][3]) - 0.7) + rng.gauss(0, noise)
                price[d, y + 1] = Fraction(round(price[d, y] * Fraction(change) * 10**6), 10**6)
        return price, use

    def test_a_rise_that_follows_full_kilns_is_found(self):
        price, use = self.made_up(1, rise=0.2)
        one, two, three = p.check_full_kilns(price, use, YEARS)
        self.assertAlmostEqual(float(one["per_ten_points"]), 2.0, delta=0.3)
        self.assertLess(float(one["with"]), 0.8 * float(one["without"]))
        self.assertEqual([r["rows"] for r in (one, two, three)], [str(18 * n) for n in (20, 19, 18)])

    def test_the_nations_price_against_its_use(self):
        rng = random.Random(2)
        use = {(p.NATION, y): (1, 1, 1, Fraction(rng.randrange(450, 900), 1000)) for y in YEARS if y > 2003}
        for slope, better in ((0.4, True), (0.0, False)):
            price = {(p.NATION, 2003): Fraction(70), (p.NATION, 2004): Fraction(75)}
            for y in range(2004, 2023):
                change = 1.03 + slope * (float(use[p.NATION, y][3]) - 0.7) + rng.gauss(0, 0.02)
                price[p.NATION, y + 1] = price[p.NATION, y] * Fraction(round(change * 10**6), 10**6)
            found = p.check_nation(price, use, YEARS)
            self.assertAlmostEqual(float(found["per_ten_points"]), 10 * slope, delta=1.2)
            self.assertEqual((float(found["with"]) < 0.7 * float(found["without"]), found["years"]), (better, "19"))

    def test_prices_that_ignore_the_kilns_give_no_better_prediction(self):
        for seed in range(5):
            price, use = self.made_up(seed)
            one, *_ = p.check_full_kilns(price, use, YEARS)
            self.assertLess(abs(float(one["per_ten_points"])), 4 * float(one["error_by_year"]))
            self.assertGreater(float(one["with"]), 0.98 * float(one["without"]))

    def paths(self, seed, keeps, noise=0.0):
        rng, off = random.Random(seed), {}
        for d in DISTRICTS:
            level = rng.gauss(0, 0.08)
            for y in YEARS:
                off[d, y] = p.ninth(level + rng.gauss(0, noise))
                level = keeps * level + rng.gauss(0, 0.03)
        return off

    def test_a_pull_to_the_mean_is_found_and_odd_numbers_alone_are_not_one(self):
        found = {(r["years"], r["skipped"]): r for r in p.check_pull(self.paths(3, keeps=0.8), YEARS)}
        self.assertAlmostEqual(float(found["1", "1"]["shrinks"]), 0.2, delta=0.08)
        self.assertAlmostEqual(float(found["5", "0"]["shrinks"]), 1 - 0.8**5, delta=0.15)
        # Districts that wander freely, with an error in each number: only the row that skips no year is misled.
        wander = {(r["years"], r["skipped"]): r for r in p.check_pull(self.paths(4, keeps=1.0, noise=0.08), YEARS)}
        self.assertGreater(float(wander["1", "0"]["shrinks"]), 0.2)
        self.assertLess(abs(float(wander["1", "1"]["shrinks"])), 0.1)

    def test_the_link_to_the_sea_is_found_and_left_out_districts_judge_it(self):
        rng = random.Random(5)
        freight = {d: (Fraction(rng.randrange(5000, 70000), 1000), "Boston, MA") for d in DISTRICTS}
        for slope, better in ((0.003, True), (0.0, False)):
            off = {(d, y): p.ninth(slope * (float(freight[d][0]) - 35) + rng.gauss(0, 0.04)) for d in DISTRICTS
                   for y in YEARS}
            found = p.check_sea(off, YEARS, freight)
            self.assertAlmostEqual(float(found["per_ten_dollars"]), 1000 * slope, delta=0.5)
            self.assertEqual(float(found["with"]) < 0.7 * float(found["without"]), better)
        self.assertEqual([r[0] for r in found["years"]], [str(y) for y in YEARS])
        # What holds only in the later years is seen there and not before.
        off = {(d, y): p.ninth((y > 2012) * 0.003 * (float(freight[d][0]) - 35) + rng.gauss(0, 0.01))
               for d in DISTRICTS for y in YEARS}
        for year, slope, _ in p.check_sea(off, YEARS, freight)["years"]:
            self.assertAlmostEqual(float(slope), 3.0 if int(year) > 2012 else 0.0, delta=0.6)

    def test_an_index_with_a_month_missing_is_refused(self):
        price = {(p.NATION, y): Fraction(100 + y - 2003) for y in YEARS}
        index = [{"year": str(y), "index": str(100 + y - 2003)} for y in YEARS for _ in range(12)]
        found = p.check_index(price, index, YEARS)
        self.assertEqual((found["mean_apart"], found["whole_time"]), ("0.0", ["20", "20"]))
        with self.assertRaisesRegex(p.Refusal, "11 months of 2023"):
            p.check_index(price, index[:-1], YEARS)


class Table(unittest.TestCase):
    def test_it_is_what_the_archived_files_give(self):
        table = p.build()
        self.assertEqual(p.encode(table), p.TABLE.read_bytes())
        self.assertEqual(p.answers(table), p.ANSWERS.read_bytes())

    def test_every_district_has_a_price_for_every_year(self):
        self.assertEqual([(r["district"], r["year"]) for r in TABLE["rows"]],
                         [(d, str(y)) for d in p.NAMES for y in YEARS])
        self.assertEqual([r["year"] for r in TABLE["nation"]], [str(y) for y in YEARS])

    def test_the_use_of_a_district_that_is_one_row_is_what_usgs_prints(self):
        rows = {(r["district"], r["year"]): r for r in [*TABLE["rows"], *TABLE["nation"]]}
        seen = 0
        for r in KILNS:
            name = p.NATION if r["row"].startswith("Total") else p.name_of(r["row"])
            if len([x for x in KILNS if x["yearbook"] == r["yearbook"] and p.name_of(x["row"]) == name]) > 1:
                continue
            mine = float(rows[name, r["yearbook"]]["use"])
            # The one row where the printed capacity was kept against the percentage.
            odd = (r["row"], r["yearbook"]) == ("Texas, southern", "2023")
            self.assertAlmostEqual(mine, int(r["use"]) / 10, delta=2.5 if odd else 1.0, msg=(r["row"], r["yearbook"]))
            seen += 1
        self.assertGreater(seen, 280)

    def test_where_a_price_is_at_odds_the_averages_give_the_nations_and_the_values_do_not(self):
        for book, year, nation in ((2007, 2007, 101.5), (2008, 2007, 102.5)):
            rows = [r for r in SOLD if (r["yearbook"], r["year"]) == (str(book), str(year))]
            [whole] = [r for r in rows if r["row"].startswith("Total")]
            self.assertEqual(int(whole["cents_per_ton"]) / 100, nation)
            rows.remove(whole)
            tons = sum(int(r["tons"]) for r in rows)
            by_average = sum(int(r["tons"]) * int(r["cents_per_ton"]) for r in rows) / tons / 100
            self.assertAlmostEqual(by_average, nation, delta=0.1)
            self.assertGreater(sum(int(r["dollars"]) for r in rows) / tons, nation + 0.3)

    def test_the_rows_at_odds_are_the_seven_that_were_looked_up(self):
        found = [(r["row"], r["year"], r["what"], r["used"] == r["printed"]) for r in TABLE["at_odds"]]
        self.assertEqual(found, [
            ("Iowa, Nebraska, South Dakota", "2012", "capacity", False),
            ("Iowa, Nebraska, South Dakota", "2016", "capacity", False), ("Texas, northern", "2016", "capacity", False),
            ("Texas, southern", "2023", "capacity", True), ("Missouri", "2003", "price", True),
            ("Idaho, Montana, Nevada, Utah", "2007", "price", True), ("Oregon and Washington", "2007", "price", True)])
        # USGS printed this one again, and right, in the next yearbook.
        self.assertEqual(TABLE["at_odds"][0]["used"], "4880000")

    def test_a_district_that_is_one_row_has_the_price_that_usgs_prints_last(self):
        rows = {(r["district"], r["year"]): r["price"] for r in TABLE["rows"]}
        for row, year, book, cents in (("Kansas", 2023, 2023, 11086), ("Kansas", 2022, 2023, 10622),
                                       ("Florida", 2005, 2006, None), ("Missouri", 2003, 2004, 6887)):
            [r] = [r for r in SOLD if (r["row"], r["year"], r["yearbook"]) == (row, str(year), str(book))]
            if cents:
                self.assertEqual(r["cents_per_ton"], str(cents))
            self.assertEqual(rows[row, str(year)], f"{int(r['cents_per_ton']) / 100:.2f}")

    def test_the_seaports_are_no_lake_ports_or_crossings(self):
        others = {o["name"] for o in json.loads(p.rt.TABLE.read_text(encoding="utf-8"))["origins"]
                  if o["kind"] != "plant"} - set(p.SEAPORTS)
        self.assertEqual(others, {
            "Buffalo, NY", "Chicago, IL", "Cleveland, OH", "Detroit, MI", "El Paso, TX", "Great Falls, MT",
            "Laredo, TX", "Minneapolis, MN", "Nogales, AZ", "Ogdensburg, NY", "Pembina, ND", "St. Albans, VT"})

    def test_a_truck_goes_on_from_the_nearest_county_that_has_a_way(self):
        places = [["AA", "County", "1", metres, 0, 0] for metres in (0, 100_000, 300_000)]
        costs = {0: (5_000, 7), 1: (9_000, 8), 2: (1_000, 9)}
        self.assertEqual(p.to_plant([1_000, 0, 0], places, costs, 90), (5_000, 7))
        del costs[0]
        self.assertEqual(p.to_plant([1_000, 0, 0], places, costs, 90), (9_000 + 99 * 90, 8))

    def test_freight_is_least_beside_a_seaport(self):
        freight = {d["name"]: float(d["freight_from_sea"]) for d in TABLE["districts"] if d["freight_from_sea"]}
        self.assertEqual(len(freight), 18)
        # Charleston's port is an hour from South Carolina's mills; Colorado and Wyoming lie far from any.
        self.assertEqual(min(freight, key=freight.get), "South Carolina")
        self.assertGreater(freight["Colorado and Wyoming"], 3 * freight["California"])

    def test_answers(self):
        every = p.answer(TABLE)
        self.assertEqual([r["year"] for r in every["rows"]], ["2023"] * 20)
        self.assertEqual(len(p.answer(TABLE, "Kansas")["rows"]), 21)
        self.assertEqual([r["name"] for r in p.answer(TABLE, "Kansas")["districts"]], ["Kansas"])
        self.assertEqual(len(p.answer(TABLE, None, "2009")["rows"]), 20)
        for asked in ({"district": "Guam"}, {"district": p.NATION}, {"year": "2002"}, {"year": "2024"}):
            with self.assertRaises(p.Refusal):
                p.answer(TABLE, **asked)


if __name__ == "__main__":
    unittest.main()
