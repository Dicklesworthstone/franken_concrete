#!/usr/bin/env python3
"""Tests of tools/twin/stock_table.py: the stocks of cement between USGS's yearly counts."""

import contextlib
import csv
from fractions import Fraction
import importlib.util
import io
import json
from pathlib import Path
import random
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("stock_table", HERE / "stock_table.py")
s = importlib.util.module_from_spec(spec)
sys.modules["stock_table"] = s
spec.loader.exec_module(s)

COUNTED, TOTALS = s.read_books()
CELLS = s.sh.read_archive()
SHIPPED, CLINKER = s.sh.by_district(CELLS, "1A"), s.sh.by_district(CELLS, "4")
TABLE = json.loads(s.TABLE.read_text(encoding="utf-8"))


def cement(*rows):
    """A made-up sheet of table 3: name, made and stock of the year before, made and stock."""
    return [["TABLE 3"], ["PORTLAND CEMENT PRODUCTION, CAPACITY, AND STOCKS"], ["", "2010", "", "2011", ""],
            ["District", "Production", "Stocks", "Production", "Stocks"],
            ["Maine and New York1", "10", "1", "20", "2"], *rows]


def clinker(*rows):
    return [["TABLE 5"], ["CLINKER CAPACITY AND PRODUCTION"], ["District", "Number of kilns", "Production", "Stocks"],
            ["Maine and New York", "4", "25", "3"], *rows]


def made_up(yearly, flows, year=2010):
    """`counted`, clinker and shipments of one made-up district, whose name is Kansas."""
    counted = {("Kansas", year - 1 + i): {"cement": {"made": made, "stock": a}, "clinker": {"made": 0, "stock": b}}
               for i, (made, a, b) in enumerate(yearly)}
    at = s.sh.MONTHS.index(f"{year}-01")
    series = [{"Kansas": [None] * at + list(row) + [None] * (len(s.sh.MONTHS) - at - len(row))} for row in flows]
    return counted, *series


class Workbooks(unittest.TestCase):
    def rows(self, year=2011, **sheets):
        return list(s.yearbook_rows(year, {"T3": cement(), "T5": clinker(), **sheets}))

    def test_a_row_is_read_by_its_columns(self):
        found = self.rows(T3=cement(["Kansas2", "1.5", "", "3266.3004", "7"], ["Total or average", "1", "1", "1", "1"]))
        self.assertEqual(found[0], (2011, "cement", "Maine and New York", 10_000, 20_000, 1_000, 2_000, ""))
        self.assertEqual(found[1], (2011, "cement", "Kansas", 1_500, 3_266_300, 0, 7_000, ""))
        self.assertEqual(found[-1], (2011, "clinker", "Maine and New York", "", 25_000, "", 3_000, 4))

    def test_a_withheld_number_is_never_a_zero(self):
        row = ["Kentucky, Mississippi, Tennessee", "5", "6", "W", "W"]
        self.assertIn((2011, "cement", row[0], 5_000, "", 6_000, "", ""), self.rows(T3=cement(row)))
        for year, bad in ((2012, row), (2011, ["Kansas", "5", "6", "W", "W"]), (2011, [row[0], "W", "W", "W", "W"]),
                          (2011, [row[0], "5", "6", "7", "W"])):
            with self.assertRaisesRegex(s.Refusal, "withheld"):
                self.rows(year, T3=cement(bad))
        with self.assertRaisesRegex(s.Refusal, "withheld"):
            self.rows(T5=clinker(["Kansas", "9", "W", "W"]))

    def test_an_unknown_district_or_another_table_is_refused(self):
        with self.assertRaisesRegex(s.Refusal, "unknown row 'Kansas and Nebraska'"):
            self.rows(T3=cement(["Kansas and Nebraska", "1", "1", "1", "1"]))
        beside = [[name, "1", "1", "1", "1"] for name in ("Puerto Rico", "Grand total")]
        self.assertEqual(len(self.rows(T3=cement(*beside, ["1Rounded to 3 digits."]))), 2)
        with self.assertRaisesRegex(s.Refusal, "columns are headed 'stocks'"):
            self.rows(T3=[[c.replace("Stocks", "Stores") for c in row] for row in cement()])
        with self.assertRaisesRegex(s.Refusal, "0 sheets"):
            self.rows(T3=[["TABLE 3"], ["MASONRY CEMENT PRODUCTION, CAPACITY, AND STOCKS"], *cement()[2:]])

    def test_a_count_with_stocks_of_no_district_is_not_the_districts(self):
        noted = cement([f"Stocks include inventory {s.NOTE}."])
        self.assertEqual(len(self.rows(2022, T3=noted)), 2)
        for year, sheet in ((2021, noted), (2022, cement())):
            with self.assertRaisesRegex(s.Refusal, "which counts USGS's note"):
                self.rows(year, T3=sheet)
        for year in range(s.FIRST - 1, s.LAST + 1):
            count = COUNTED["Michigan", year]["cement"]["stock"]
            self.assertEqual(count is None, year in (2022, 2023), year)
        self.assertIsNotNone(COUNTED["Kansas", 2022]["cement"]["stock"])

    def test_the_extract_has_every_yearbook_and_every_district(self):
        with s.BOOKS.open(encoding="utf-8", newline="") as f:
            rows = list(csv.DictReader(f))
        for year in range(2004, s.LAST + 1):
            for kind in ("cement", "clinker"):
                of = {s.district_of(r["row"]) for r in rows if (r["yearbook"], r["table"]) == (str(year), kind)}
                self.assertEqual(of - {None}, set(s.DISTRICTS), (year, kind))
        blank = {(int(r["yearbook"]), r["row"]) for r in rows
                 if r["table"] == "cement" and "" in (r["made"], r["stock"])}
        self.assertEqual(blank, s.WITH_NEIGHBOR)
        self.assertEqual([int(r["year"]) for r in s.listed()], list(range(2004, s.LAST + 1)))

    def test_the_stored_workbooks_give_the_extract(self):
        if not all(s.stored(row).exists() for row in s.listed()):
            self.skipTest("the workbooks are not on this machine; --fetch gets them")
        self.assertEqual(s.extracted(), s.BOOKS.read_bytes())


    def test_a_later_yearbook_revises_the_count_of_the_year_before(self):
        rows = [(2010, "cement", "Kansas", 1, 20, 3, 40, ""), (2010, "cement", "Total", 1, 20, 3, 41, ""),
                (2011, "cement", "Kansas", 21, 50, 42, 60, ""), (2011, "cement", "Total", 21, 50, 42, 60, "")]
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "yearbooks.csv"
            heads = ("yearbook", "table", "row", "made_before", "made", "stock_before", "stock", "kilns")
            path.write_text("\n".join(",".join(map(str, row)) for row in [heads, *rows]), encoding="utf-8")
            counted, totals = s.read_books(path)
        self.assertEqual([counted["Kansas", y]["cement"]["stock"] for y in (2009, 2010, 2011)], [3, 42, 60])
        self.assertEqual(totals, [(2010, "cement", 40, 41), (2011, "cement", 60, 60)])


class Account(unittest.TestCase):
    def test_a_made_up_year_is_followed_by_hand(self):
        # 100 t of clinker a month became 110 t of cement a month; 240 t of clinker were laid up over the year.
        counted, made, sent = made_up([(0, 500, 60), (1_320 - 264, 290, 300)], [[100] * 12, [90] * 11 + [540]])
        path, rest, ratio, total = s.account(counted, made, sent, "Kansas", 2010, 2010)
        self.assertEqual((ratio, total), (Fraction(11, 10), 1_530))
        self.assertEqual((path[0], path[12]), (500 + 66, 290 + 330))
        self.assertEqual(rest, (620 - 566) - (1_320 - 1_530))
        self.assertEqual(path[1], 566 + 110 - 90 + rest * Fraction(31, 365))
        self.assertEqual(path[11] - path[10], 110 - 90 + rest * Fraction(30, 365))

    def test_the_path_meets_the_counts_whatever_was_shipped(self):
        rng = random.Random(3)
        for _ in range(50):
            flows = [[rng.randrange(1, 900) for _ in range(12)] for _ in range(2)]
            yearly = [(rng.randrange(1, 9_000), rng.randrange(900), rng.randrange(300)) for _ in range(2)]
            if sum(flows[0]) - yearly[1][2] + yearly[0][2] <= 0:
                continue
            path, _, ratio, _ = s.account(*made_up(yearly, flows), "Kansas", 2010, 2010)
            self.assertEqual([path[0], path[12]], [a + ratio * b for _, a, b in yearly])

    def test_a_year_with_a_withheld_month_has_no_account(self):
        counted, made, sent = made_up([(0, 5, 6), (90, 7, 8)], [[10] * 12, [9] * 7 + [None] + [9] * 4])
        self.assertIsNone(s.account(counted, made, sent, "Kansas", 2010, 2010))
        del counted["Kansas", 2009]["clinker"]
        sent["Kansas"] = [9] * len(s.sh.MONTHS)
        self.assertIsNone(s.account(counted, made, sent, "Kansas", 2010, 2010))

    def test_a_count_that_is_not_the_districts_ends_no_account(self):
        counted, made, sent = made_up([(0, 5, 6), (90, None, 8)], [[10] * 12, [9] * 12])
        self.assertIsNone(s.account(counted, made, sent, "Kansas", 2010, 2010))

    def test_the_other_way_goes_by_shipments_and_lets_no_clinker_count_for_more(self):
        counted, made, sent = made_up([(0, 500, 60), (1_500, 443, 60)], [[100] * 12, [90] * 11 + [540]])
        path, rest, ratio, _ = s.account(counted, made, sent, "Kansas", 2010, 2010, Fraction(11, 10))
        self.assertEqual((ratio, path[0], path[12]), (Fraction(11, 10), 566, 509))
        self.assertEqual(rest, 153)
        self.assertEqual(path[1], 566 + 110 - 90 + 9)  # 90 of 1,530 t were shipped in January, and so 9 of the 153.
        self.assertEqual(s.account(counted, made, sent, "Kansas", 2010, 2010, 9)[2], Fraction(5, 4))

    def test_half_is_rounded_away_from_zero(self):
        self.assertEqual([s.rounded(Fraction(n, 20), 1) for n in (1, -1, 3, 0)], ["0.1", "-0.1", "0.2", "0.0"])
        self.assertEqual([s.rounded(Fraction(n, 5)) for n in (-2, 2, 3, -3)], ["0", "0", "1", "-1"])


class Stopped(unittest.TestCase):
    def table(self, year="2010", **row):
        row = {"district": "Kansas", "year": year, "kilns": "4", "cement_per_clinker": "1.250", "shipped": "3650",
               "stock": ["1000"] * 13, "days": ["100.0"] * 13, "clinker_made": [str(100 * m) for m in range(1, 13)],
               **row}
        return {"years": [row], "districts": [{"name": "Kansas", "least": ["75.0", "2007", "May"]}],
                "checks": {"cement_per_clinker": {"median": "1.300"}}}

    def test_a_kiln_that_stands_costs_its_share_of_each_month_and_no_more_afterwards(self):
        found = s.stopped(self.table(), "Kansas", 1, "2010-02", 2)
        # A quarter of 200 and of 300 t of clinker, each ton worth 1.25 t of cement; 10 t are a day.
        self.assertEqual((found["clinker_lost"], found["cement_lost"]), ("125", "156"))
        self.assertEqual(found["stock"], ["1000", "1000", "937"] + ["844"] * 10)
        self.assertEqual(found["days"], ["100.0", "100.0", "93.7"] + ["84.4"] * 10)
        self.assertEqual((found["under_least"], found["empty"]), (None, None))

    def test_it_says_when_the_stock_is_lower_than_ever_and_when_it_is_gone(self):
        found = s.stopped(self.table(), "Kansas", 4, "2010-01", 12)
        self.assertEqual(found["stock"][1:5], ["875", "625", "250", "-250"])
        self.assertEqual((found["under_least"], found["empty"]), ("February", "April"))
        # As low as ever is not lower.
        self.assertIsNone(s.stopped(self.table(stock=["875"] * 13), "Kansas", 4, "2010-01")["under_least"])

    def test_clinker_from_elsewhere_is_not_lost_with_the_kiln(self):
        found = s.stopped(self.table(cement_per_clinker="1.500"), "Kansas", 4, "2010-01")
        self.assertEqual((found["clinker_lost"], found["cement_lost"]), ("100", "130"))

    def test_the_least_stock_is_not_that_of_the_december_before(self):
        # That count belongs to the year before, whose shipments its days are measured by.
        years = [{"year": "2010", "days": ["3.0"] + ["9.0"] * 12}, {"year": "2011", "days": ["9.0"] * 12 + ["8.5"]}]
        self.assertEqual(s.least(years), ["8.5", "2011", "December"])

    def test_a_leap_year_has_its_days(self):
        self.assertEqual(s.stopped(self.table("2012"), "Kansas", 1, "2012-12")["days"][11], "100.3")

    def test_what_cannot_have_stood_still_is_refused(self):
        for kilns, first, months in ((0, "2010-02", 1), (5, "2010-02", 1), (1, "2010-12", 2), (1, "2010-02", 0),
                                     (1, "2011-02", 1), (1, "2010-2", 1), (1, "2010-13", 1), (1, "2010", 1)):
            with self.assertRaises(s.Refusal, msg=(kilns, first, months)):
                s.stopped(self.table(), "Kansas", kilns, first, months)

    def test_in_real_years_the_loss_is_the_kilns_share_of_the_months(self):
        for row in TABLE["years"]:
            made = sum(map(int, row["clinker_made"][5:8]))
            found = s.stopped(TABLE, row["district"], 1, row["year"] + "-06", 3)
            self.assertAlmostEqual(int(found["clinker_lost"]), made / int(row["kilns"]), delta=0.51)
            self.assertEqual(found["stock"][:6], row["stock"][:6])
            lost = [int(a) - int(b) for a, b in zip(row["stock"], found["stock"])]
            self.assertEqual(lost[8:], [int(found["cement_lost"])] * 5)
            self.assertEqual(lost, sorted(lost))


class Checks(unittest.TestCase):
    """Made-up districts in which the answer is known."""

    def world(self, rng, months):
        """All districts with the same true ratio, nothing unexplained and shipments that `months` moves."""
        counted, made, sent = {}, {}, {}
        for d in s.DISTRICTS:
            made[d] = [rng.randrange(90_000, 110_000) for _ in s.sh.MONTHS]
            sent[d] = [int(105_000 * months(rng, d, t)) for t in range(len(s.sh.MONTHS))]
            stock = 400_000
            for y in range(s.FIRST - 1, s.LAST + 1):
                if y >= s.FIRST:
                    stock += Fraction(21, 20) * sum(s.of_year(made[d], y)) - sum(s.of_year(sent[d], y))
                counted[d, y] = {"cement": {"made": Fraction(21, 20) * sum(s.of_year(made[d], y)), "stock": stock},
                                 "clinker": {"made": sum(s.of_year(made[d], y)), "stock": 50_000}}
        return counted, made, sent

    def paths(self, *world):
        return {d: {y: s.in_days(s.account(*world, d, y, y), y) for y in range(s.FIRST, s.LAST + 1)}
                for d in s.DISTRICTS}

    def test_true_flows_find_a_hidden_count(self):
        world = self.world(random.Random(1), lambda rng, d, t: rng.uniform(0.8, 1.2))
        hidden = s.check_hidden(*world)
        self.assertEqual((hidden["flows"]["rms"], hidden["counts"]), ("0.0", str(18 * (s.LAST - s.FIRST))))
        self.assertEqual(hidden["flows_nearer"], hidden["counts"])
        self.assertGreater(float(hidden["straight_line"]["rms"]), 3)
        self.assertEqual(s.check_ahead(*world)["flows"]["rms"], "0.0")

    def test_a_season_is_found_where_it_is_and_only_there(self):
        cold = s.DISTRICTS[:9]
        world = self.world(random.Random(2), lambda rng, d, t: (
            (0.6 if d in cold and t % 12 in (0, 1, 2, 11) else 1.2 if d in cold else 1) * rng.uniform(0.9, 1.1)))
        paths = self.paths(*world)
        seasons, errors = s.check_season(paths)
        self.assertTrue(all(seasons[d] >= 80 for d in cold), seasons)
        self.assertTrue(all(seasons[d] < s.HALF for d in s.DISTRICTS[9:]), seasons)
        self.assertLess(float(errors["usual"]["rms"]), float(errors["straight_line"]["rms"]))
        for d in cold:
            mine = list(paths[d].values())
            self.assertEqual(s.named(mine, mine)[1], 3)  # Shipments stay low to the end of March.

    def test_a_season_of_one_half_of_the_years_names_no_month(self):
        def turned(rng, d, t):
            low = (0, 1, 2, 11) if s.sh.MONTHS[t] < "2014" else (5, 6, 7, 8)
            return (0.6 if t % 12 in low else 1.2) * rng.uniform(0.9, 1.1)
        paths = self.paths(*self.world(random.Random(4), turned))
        for of in paths.values():
            self.assertIsNone(s.named(list(of.values()), list(of.values())))

    def test_the_other_way_can_keep_a_month_from_being_named(self):
        def years(high):
            return [[50] + [60 if m == high else 40 if m == 10 else 50 for m in range(1, 13)]] * 6
        self.assertEqual(s.named(years(3), years(4)), (10, 3))
        self.assertIsNone(s.named(years(3), years(5)))
        self.assertEqual(s.named(years(12), years(1)), (10, 12))

    def test_a_month_starts_with_the_stock_that_the_month_before_left(self):
        start = s.by_month({2010: range(13), 2011: range(12, 25)})
        january = s.sh.MONTHS.index("2010-01")
        self.assertEqual([start[january + n] for n in range(24)], list(range(24)))
        self.assertEqual(len(start), 24)

    def test_six_months_of_clinker_go_with_the_same_six_months_of_shipments(self):
        many = len(s.sh.MONTHS)
        first = s.sh.MONTHS.index("2010-03")
        clinker = [1.0] * many
        clinker[first:first + 6] = [-10.0] * 6
        sold = [0.0] * many
        sold[first:first + 6] = [-3.0] * 6
        paths = {"Kansas": {2009: [20] * 13, 2010: [20, 20, 9] + [20] * 10, 2011: [20] * 13}}
        found = s.losses({"Kansas": (sold, clinker)}, paths, {"Kansas": 2})
        self.assertIn(("2010", "Kansas", -30.0, -9.0, True), found)  # The stock is that at the end of February.
        self.assertEqual(max(found, key=lambda r: -r[2]), ("2010", "Kansas", -30.0, -9.0, True))
        self.assertEqual(len([r for r in found if r[4]]), 1)
        # The same 9 days are not low if the other years had 4 at the end of February.
        found = s.losses({"Kansas": (sold, clinker)}, {"Kansas": {**paths["Kansas"], **{
            y: [20, 20, 4] + [20] * 10 for y in (2009, 2011)}}}, {"Kansas": 2})
        self.assertIn(("2010", "Kansas", -30.0, -9.0, False), found)
        clinker[first + 5] = None
        self.assertNotIn("2010-03", {s.sh.MONTHS[first] for r in s.losses(
            {"Kansas": (sold, clinker)}, paths, {"Kansas": 2}) if r[2] == -30.0})

    def test_a_planted_cost_of_low_stock_is_measured(self):
        rng, rows = random.Random(5), []
        for year in range(2005, 2024):
            for d in s.DISTRICTS:
                for _ in range(6):
                    thin, lost = rng.random() < 0.4, -rng.random()
                    rows.append((str(year), d, lost, (0.3 if thin else 0.1) * lost + rng.gauss(0, 0.02), thin))
        found = s.lost_sales(rows)
        self.assertAlmostEqual(float(found["difference"]), 0.2, delta=0.01)
        self.assertTrue(all(0 < float(x) < 0.01 for x in found["standard_error"].values()), found)
        self.assertEqual(sum(map(int, found["months"])), len(rows))

    def test_a_cost_in_one_district_only_shows_in_the_error_by_district(self):
        rng, rows = random.Random(6), []
        for year in range(2005, 2024):
            for d in s.DISTRICTS:
                for _ in range(6):
                    thin, lost = rng.random() < 0.4, -rng.random()
                    rows.append((str(year), d, lost, (3 if thin and d == "Kansas" else 0.1) * lost, thin))
        error = s.lost_sales(rows)["standard_error"]
        self.assertGreater(float(error["by_district"]), 3 * float(error["by_year"]))


class Table(unittest.TestCase):
    def test_the_archived_files_give_the_table(self):
        with contextlib.redirect_stdout(io.StringIO()):
            sys.argv = ["stock_table.py", "--check"]
            self.assertEqual(s.main(), 0)

    def test_every_year_adds_up_from_its_own_row(self):
        for row in TABLE["years"]:
            d, y = row["district"], int(row["year"])
            ratio = Fraction(row["cement_per_clinker"])
            for end, stock in ((0, row["stock"][0]), (1, row["stock"][12])):
                self.assertAlmostEqual(int(row["cement"][end]) + ratio * int(row["clinker"][end]), int(stock),
                                       delta=int(row["clinker"][end]) / 2_000 + 1)
            self.assertEqual(int(row["shipped"]), sum(s.of_year(SHIPPED[d], y)))
            self.assertEqual([int(x) for x in row["cement_shipped"]], s.of_year(SHIPPED[d], y))
            self.assertEqual([int(x) for x in row["clinker_made"]], s.of_year(CLINKER[d], y))
            grown = int(row["stock"][12]) - int(row["stock"][0])
            made = ratio * sum(s.of_year(CLINKER[d], y))
            self.assertAlmostEqual(made - int(row["shipped"]) + int(row["unexplained"]), grown, delta=made / 1_500)
            self.assertTrue(all(int(x) > 0 for x in row["stock"]), (d, y))
            for stock, days in zip(row["stock"], row["days"]):
                self.assertAlmostEqual(int(stock) * (366 if y % 4 == 0 else 365) / int(row["shipped"]), float(days),
                                       delta=0.051)

    def test_the_years_shown_and_the_years_left_out_are_all_years(self):
        shown = [(r["district"], r["year"]) for r in TABLE["years"]]
        everything = [(d, str(y)) for d in s.DISTRICTS for y in range(s.FIRST, s.LAST + 1)]
        self.assertEqual(sorted(shown + [tuple(x[:2]) for x in TABLE["left_out"]]), sorted(everything))
        for d, y, why in TABLE["left_out"]:
            withheld = None in [s.of_year(series[d], int(y)) for series in (SHIPPED, CLINKER)]
            self.assertEqual(why, "WithheldMonth" if withheld else "StocksOfNoDistrict")
            self.assertTrue(withheld or (d, int(y)) in s.BEYOND)

    def test_the_last_counts_are_those_of_the_shock_table(self):
        # That program reads the stocks of 2023 from the same yearbook by cell addresses of its own.
        shock = {o["name"]: o for o in json.loads(s.sh.TABLE.read_text(encoding="utf-8"))["origins"]}
        last = [r for r in TABLE["years"] if r["year"] == str(s.LAST)]
        self.assertEqual(len(last), len(s.DISTRICTS) - 1)
        for row in last:
            o = shock[row["district"]]
            self.assertEqual((row["cement"][1], row["clinker"][1]), (o["cement_stock"], o["clinker_stock"]))
            self.assertEqual(int(row["kilns"]), o["kilns"])

    def test_the_least_stock_is_that_of_a_month_and_no_other_is_lower(self):
        for row in TABLE["districts"]:
            days, year, end = row["least"]
            mine = {r["year"]: r["days"][1:] for r in TABLE["years"] if r["district"] == row["name"]}
            self.assertEqual(mine[year][s.ENDS.index(end) - 1], days)
            self.assertEqual(min(float(x) for of in mine.values() for x in of), float(days))

    def test_a_month_is_named_only_where_the_season_holds(self):
        for row in TABLE["districts"]:
            middle = [float(three[1]) for three in row["usual"]]
            self.assertTrue(all(float(a) <= float(b) <= float(c) for a, b, c in row["usual"]))
            if row["lowest"] is None:
                self.assertIsNone(row["highest"])
            else:
                self.assertGreaterEqual(int(row["season"]), s.HALF)
                self.assertEqual(middle[s.ENDS.index(row["lowest"])], min(middle[1:]))
                self.assertEqual(middle[s.ENDS.index(row["highest"])], max(middle[1:]))

    def test_the_years_that_fit_worst_are_named(self):
        share = {(r["district"], r["year"]): abs(int(r["unexplained"])) / int(r["shipped"]) for r in TABLE["years"]}
        worst = TABLE["checks"]["unexplained"]["worst"]
        self.assertEqual([tuple(w[:2]) for w in worst], sorted(share, key=share.get, reverse=True)[:5])
        self.assertEqual(worst[0][2], f"{100 * max(share.values()):.1f}")

    def test_what_the_checks_say(self):
        checks = TABLE["checks"]
        # The words in the program, the README and the command's `limitation` rest on these.
        self.assertGreater(float(checks["ahead"]["flows"]["rms"]), float(checks["ahead"]["no_change"]["rms"]))
        flows, line = (float(checks["hidden"][way]["rms"]) for way in ("flows", "straight_line"))
        self.assertTrue(0 < line - flows < 2, (flows, line))
        self.assertLess(float(checks["season"]["usual"]["rms"]), float(checks["season"]["straight_line"]["rms"]))
        self.assertLess(float(checks["totals"]["worst_percent"]), 3)
        lost = checks["lost_sales"]
        self.assertLess(float(lost["difference"]), 2 * float(lost["standard_error"]["by_district"]))
        cold = ["Illinois", "Indiana and Ohio", "Michigan", "Iowa, Nebraska, South Dakota"]
        self.assertEqual([r["name"] for r in TABLE["districts"] if r["lowest"]], cold)
        self.assertLess(abs(float(checks["cement_per_clinker"]["median"]) - 1.08), 0.01)

    def test_a_question_that_has_no_answer_is_refused(self):
        self.assertEqual(len(s.answer(TABLE, "Kansas")["years"]), s.LAST - s.FIRST + 1)
        self.assertIsNone(s.answer(TABLE)["years"])
        for asked in ({"district": "Ohio"}, {"year": "2004"}, {"year": "2024"},
                      dict(zip(("district", "year"), TABLE["left_out"][0])), {"district": "Kansas", "kilns": 1},
                      {"district": "Kansas", "from": "2023-03", "months": 3}, {"kilns": 1, "from": "2023-03"},
                      {"district": "Kansas", "months": 1}, {"district": "Kansas", "kilns": 0, "from": "2023-03"},
                      {"district": "Kansas", "kilns": 1, "from": "2023-03", "year": "2023"}):
            with self.assertRaises(s.Refusal):
                s.answer(TABLE, **asked)


if __name__ == "__main__":
    unittest.main()
