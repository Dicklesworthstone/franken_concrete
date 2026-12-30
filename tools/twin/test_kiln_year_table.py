#!/usr/bin/env python3
"""Tests of tools/twin/kiln_year_table.py and of crates/fconc-world/reference/kiln_year.py, which plays a plant's year."""

import importlib.util
import json
from pathlib import Path
import sys
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("kiln_year_table", HERE / "kiln_year_table.py")
x = importlib.util.module_from_spec(spec)
sys.modules["kiln_year_table"] = x
spec.loader.exec_module(x)

TABLE = json.loads(x.TABLE.read_text(encoding="utf-8"))
PLAY = x.reference()
PLANT = {"store": 10_000_000, "silos": 10_000, "mills": 10_000, "factor": 1000, "overhaul": 30}


class Record(unittest.TestCase):
    def test_the_table_is_what_its_sources_give(self):
        self.assertEqual(x.encode(x.build()), x.TABLE.read_bytes())

    def test_the_kiln_has_the_hours_of_its_record(self):
        kiln = TABLE["kiln"]
        records = [r for r in json.loads(x.STOPS.read_bytes())["records"] if r["kiln"] == "Catskill" and int(r["year"]) < 2009]
        # The overhauls ran too: their hours are the only ones that the played kiln does not have.
        away = [n for r in records for _, n in r["stops"] if int(n) >= 336]
        self.assertEqual(len(kiln["overhauls"]), len(away))
        self.assertEqual(int(kiln["ran_hours"]), sum(int(r["ran"]) for r in records))
        self.assertEqual(int(kiln["ran_hours"]) + int(kiln["stood_hours"]) + sum(map(int, away)),
                         sum(int(r["hours"]) for r in records))
        self.assertTrue(all("03-07" <= day[5:] <= "04-17" and 14 <= float(days) < 30 for day, days in kiln["overhauls"]))

    def test_a_row_of_sales_is_a_year_against_the_one_before(self):
        rows = {(r["district"], r["year"]): r["cement_shipped"] for r in json.loads(x.STOCK.read_bytes())["years"]}
        self.assertEqual(len(TABLE["sales"]), 320)
        for name, year, told in TABLE["sales"][::37]:
            now, was = rows[name, year], rows[name, str(int(year) - 1)]
            for part, a, b in zip(told.split(), now, was):
                self.assertLessEqual(abs(int(part) - 1000 * int(a) / int(b)), 0.5)

    def test_a_plant_is_held_against_its_region(self):
        # The region's 12 kt a year become 24 and 12 again. A plant that does the same has missed it by nothing, and one
        # that burned as much as before by half. Years without a report and a plant that was rebuilt make a gap.
        years = {"Kansas": {year: ([1000 * n] * 12, [1] * 12) for year, n in ((2010, 1), (2011, 2), (2012, 1), (2013, 1), (2014, 1))}}
        same = [["2010", "50"], ["2011", "100"], ["2012", "50"], ["2013", "55.5"], ["2014", "50"]]
        lazy = [["2010", "50"], ["2011", "50.0"], ["2012", "0"], ["2013", "50"], ["2014", "60"]]
        sites = {"districts": [{"district": "Kansas", "reported_by": ["1", "2"]}],
                 "plants": [{"msha_id": "1", "co2_by_year_t": same}, {"msha_id": "2", "co2_by_year_t": lazy},
                            {"msha_id": "3", "co2_by_year_t": same}, {"msha_id": "2", "co2_by_year_t": []}]}
        self.assertEqual(x.plants(sites, years), (["1000 1000 1110 901", "1200"], 1))

    def test_two_ways_tell_alike_how_far_one_plant_misses(self):
        told = TABLE["checks"]["one_plant"]
        years = [int(part) for row in TABLE["plants"] for part in row.split()]
        self.assertEqual(len(years), int(told["plant_years"]))
        self.assertTrue(all(666 <= year <= 1500 for year in years))
        low, high = map(float, told["one_plant_by_the_regions_percent"])
        self.assertTrue(low < float(told["misses_by_percent"]) < high, told)
        self.assertGreater(low, 1.5 * float(told["regions_miss_by_percent"]))

    def test_the_regions_alone_find_a_plants_misses_that_were_planted(self):
        # Regions of 1, 4 and 25 plants, each of which misses the nation by a tenth for itself, up and down in turn.
        regions = [(f"{n} plants, {k}", n, 0.1 / n ** .5 * (-1) ** k) for n in (1, 4, 25) for k in (0, 1)]
        years, sites = {}, {"districts": []}
        for name, n, off in regions:
            sold, record = 1e9, {}
            for year in range(2010, 2024):
                record[year] = ([1] * 12, [sold / 12] * 12)
                sold *= 1 + off * (-1) ** year
            years[name] = record
            sites["districts"].append({"district": name, "usgs_plants": str(n)})
        told = x.one_plant(sites, years, ["1100 900"], 3)
        self.assertEqual((told["misses_by_percent"], told["left_out"], told["regions"]), ("10.0", "3", "6"))
        for percent in told["one_plant_by_the_regions_percent"]:
            self.assertAlmostEqual(float(percent), 10, delta=0.4)

    def test_each_region_has_a_whole_season(self):
        self.assertEqual(len(TABLE["regions"]), 18)
        for region in TABLE["regions"]:
            self.assertEqual(sum(map(int, region["share_ppm"])), 1_000_000)

    def test_a_planted_overhaul_is_found_again(self):
        # Kilns that all stand in the second half of March, and sales without a season.
        made = [100.0 * days for days in x.DAYS]
        made[2] = 40.0 * 31
        years = {y: ([round(v) for v in made], [100 * days for days in x.DAYS]) for y in range(2005, 2011)}
        self.assertEqual(x.MONTHS[min(range(12), key=x.rates(years, 0, years).__getitem__)], "March")
        low = x.lowest(x.by_day(x.rates(years, 0, years)))
        self.assertLess(x.apart(low + x.LONG // 2, 59 + 15), 3)

    def test_what_the_plan_says_of_the_two_rules(self):
        checks = TABLE["checks"]
        self.assertTrue(all(int(row["always_mid_february_days_off"]) < int(row["smallest_store_days_off"]) for row in checks["dates"]))
        strong, weak = checks["stock_by_month"][:9], checks["stock_by_month"][9:]
        self.assertTrue(all(float(off) < float(flat) for _, _, off, flat in strong))
        self.assertTrue(all(float(off) > float(flat) for _, _, off, flat in weak))


class Year(unittest.TestCase):
    def even(self, made):
        return [[made] * 730], [1000] * 365

    def test_an_overhaul_by_hand(self):
        # The same numbers, with the reasons, as in crates/fconc-world/tests/kiln_year.rs.
        short, over, ends = PLAY.year(PLANT, (100,), *self.even(1_100_000))
        self.assertEqual((short, over), (10_000, 13_500_000))
        self.assertEqual([ends[m] for m in (0, 3, 4, 11)], [20_000, 0, 2100, 20_000])
        self.assertEqual(PLAY.year(PLANT, None, *self.even(1_100_000))[:2], (0, 36_500_000))
        self.assertEqual(PLAY.year({**PLANT, "store": 25_000_000}, (100,), *self.even(1_100_000))[0], 0)

    def test_two_overhauls_by_hand(self):
        # The same plant with two kilns of half the size, as in crates/fconc-world/tests/kiln_year.rs.
        two = [[550_000] * 730] * 2, [1000] * 365
        short = [PLAY.year(PLANT, starts, *two)[0] for starts in ((100, 100), (100, 130), (130, 100), (20, 202))]
        self.assertEqual(short, [10_000, 7000, 7000, 0])
        self.assertEqual(PLAY.year(PLANT, None, *two), PLAY.year(PLANT, None, *self.even(1_100_000)))

    def test_the_kiln_runs_by_its_record(self):
        stops = [(1000, 500), (2000, 100)]
        self.assertEqual(PLAY.minutes(stops, 0, 3), [1000, 1380, 1340])
        self.assertEqual(PLAY.minutes(stops, 1, 3), [1440, 1340, 940])
        self.assertEqual(PLAY.scaled([(90, 10)], None), [(5400, 600)])
        self.assertEqual(PLAY.scaled([(90, 10)], 800), [(5400, 1350)])

    def test_dates_go_there_and_back(self):
        self.assertEqual([PLAY.day_of(PLAY.date_of(day)) for day in range(365)], list(range(365)))

    def test_the_answers_are_what_the_reference_gives(self):
        # One plant is worked out again, which takes some ten seconds; `--answers` works out all of them.
        rows = json.loads(x.ANSWERS.read_text(encoding="utf-8"))
        self.assertEqual([row["file"] for row in rows], list(x.EXAMPLES))
        for row in rows:
            told = row["data"]
            self.assertEqual(len(told["starts"]), 52)
            best = min(told["starts"], key=lambda start: int(start["short_tons"]))
            self.assertEqual(int(best["short_tons"]), int(told["best"]["short_tons"]))
            self.assertIn(told["best"]["starts"], told["nearly_as_good"])
            self.assertEqual(told["stores"][1]["short_tons"], told["best"]["short_tons"])
            self.assertEqual(told["ways"] is None, "two" not in row["file"])
        for florida, michigan in [[row["data"]["ways"] for row in rows[2:]]]:
            for ways in (florida, michigan):
                self.assertEqual([way["way"] for way in ways],
                                 ["together", "in turn", "spread evenly", "each at its best", "yours"])
                short = [int(way["short_tons"]) for way in ways]
                self.assertEqual(short[3], min(short))
            # The same plant under two seasons: what is good in Florida is the worst of the four in Michigan.
            self.assertLess(int(florida[2]["short_tons"]), int(florida[0]["short_tons"]))
            self.assertEqual(max(michigan[:4], key=lambda way: int(way["short_tons"])), michigan[2])
        file = json.loads((x.ROOT / "fixtures/kiln_year" / x.EXAMPLES[1]).read_text(encoding="utf-8"))
        self.assertEqual(PLAY.supplied(file, TABLE), rows[1]["data"])


if __name__ == "__main__":
    unittest.main()
