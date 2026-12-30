#!/usr/bin/env python3
"""Tests of tools/twin/cost_table.py: what it costs to make a ton of cement and a yard of concrete."""

import csv
from fractions import Fraction
import importlib.util
import json
from pathlib import Path
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("cost_table", HERE / "cost_table.py")
c = importlib.util.module_from_spec(spec)
sys.modules["cost_table"] = c
spec.loader.exec_module(c)

CENSUS = c.read(c.CENSUS)
TABLE = json.loads(c.TABLE.read_text(encoding="utf-8"))
CHECKS = {row["year"]: row for row in TABLE["checks"]["years"]}


def census_row(**cells):
    """A row as Census writes it: every number beside a flag, and the code for what was filled in in a flag's place."""
    row = {"GEOTYPE": "02", "ST": "48", "NAICS2022": "327310", "RCPTOT_IMP": "0", "RCPTOT_IMP_F": "4"}
    for item in c.ITEMS:
        row |= {item: "7", f"{item}_F": ""}
    return row | cells


class Files(unittest.TestCase):
    def test_the_extracts_are_what_the_files_hold(self):
        books = [row for row in c.sk.listed() if row["year"] in c.YEARS]
        if not all(c.sk.stored(row).exists() for row in [*c.listed(), *books]):
            self.skipTest("the files are not here; cost_table.py --fetch and stock_table.py --fetch get them")
        self.assertEqual(c.extracted(), tuple(path.read_bytes() for path in (c.CENSUS, c.BOUGHT, c.YARDS, c.USERS)))

    def test_a_withheld_number_or_a_range_is_no_zero(self):
        [row] = c.census_rows("2022", [census_row(CSTFU="0", CSTFU_F="D", ESTAB="0", CSTRSL="0012")])
        found = dict(zip(("year", "industry", "place", *c.ITEMS, "ESTIMATED"), row))
        self.assertEqual((found["CSTFU"], found["ESTAB"], found["CSTRSL"]), ("", "0", "12"))
        self.assertEqual((found["industry"], found["place"], found["ESTIMATED"]), ("cement", "TX", "4"))

    def test_other_industries_and_cities_are_left_out_and_odd_cells_refused(self):
        self.assertEqual(list(c.census_rows("2022", [census_row(NAICS2022="327331"), census_row(GEOTYPE="09")])), [])
        with self.assertRaisesRegex(c.Refusal, "HOURS is '1.5'"):
            list(c.census_rows("2022", [census_row(HOURS="1.5")]))
        with self.assertRaisesRegex(c.Refusal, "filled in"):
            list(c.census_rows("2022", [census_row(RCPTOT_IMP="4", RCPTOT_IMP_F="")]))

    def test_another_unit_or_material_is_refused(self):
        sold = {"GEOTYPE": "01", "NAICS2022": "327320", "NAPCS2022": c.READY_MIX, "UNITS": "490", "NAPCSQSHP": "5",
                "NAPCSQSHP_F": "", "NAPCSDOL": "6", "NAPCSDOL_F": ""}
        self.assertEqual(list(c.yard_rows("2022", [sold])), [("2022", "5", "6")])
        with self.assertRaisesRegex(c.Refusal, "unit 910"):
            list(c.yard_rows("2022", [sold | {"UNITS": "910"}]))
        with self.assertRaisesRegex(c.Refusal, "unknown material 1"):
            list(c.bought_rows("2022", [{"GEOTYPE": "01", "NAICS2022": "327320", "MATFUEL": "1"}]))

    def test_the_tons_to_ready_mix_producers_are_the_first_column_and_all_tons_the_seventh(self):
        title = "PORTLAND CEMENT SHIPMENTS IN 2022, BY DISTRICT AND TYPE OF CUSTOMER"
        book = {"T14": [["TABLE 14"], [title], ["District"],
                        ["Kansas", "1", "2", "3", "4", "5", "6", "21"],
                        ["Total4", "", "10", "20", "30", "40", "50", "60", "210", "5"]]}
        self.assertEqual(list(c.user_rows("2022", book)), [("2022", 10_000, 210_000)])


class Numbers(unittest.TestCase):
    def test_the_five_parts_add_up_to_what_census_calls_the_whole(self):
        whole = 0
        for row in CENSUS:
            parts = [row[item] for item in ("CSTMPRT", "CSTFU", "CSTELEC", "CSTCNT", "CSTRSL", "CSTMTOT")]
            if all(parts):
                whole += 1
                self.assertEqual(sum(map(int, parts[:-1])), int(parts[-1]), row)
        self.assertEqual(whole, 39)

    def test_no_state_has_more_than_the_nation(self):
        nation = {(r["year"], r["industry"]): r for r in CENSUS if r["place"] == "US"}
        self.assertEqual(len(nation), 4)
        for (year, industry), whole in nation.items():
            for item in c.ITEMS:
                some = sum(int(r[item] or 0) for r in CENSUS
                           if (r["year"], r["industry"]) == (year, industry) and r["place"] != "US")
                self.assertLessEqual(some, int(whole[item]), (year, industry, item))

    def test_the_shares_of_the_nation_make_a_whole(self):
        for name in ("cement", "concrete"):
            for key in ("share", "share_2017"):
                whole = sum(Fraction(r[key]) for r in TABLE[name]["costs"] if r["cost"] != "repairs_in_other_expenses")
                self.assertLessEqual(abs(whole - 100), Fraction(1, 2), (name, key))

    def test_what_is_withheld_is_null_and_nothing_else_is(self):
        rows = {(r["industry"], r["place"]): r for r in CENSUS if r["year"] == "2022" and r["place"] != "US"}
        self.assertEqual(len(rows), len(TABLE["states"]))
        nulls = 0
        for shown in TABLE["states"]:
            row = rows[shown["industry"], shown["state"]]
            for item, name in c.COSTS.items():
                missing = not (row[item] and row["RCPTOT"])
                nulls += missing
                self.assertEqual(shown["shares"][name] is None, missing, (shown["state"], name))
            self.assertEqual(shown["cents_per_kwh"] is None, not (row["CSTELEC"] and row["ELECPCH"]))
            self.assertEqual(shown["usd_per_hour"] is None, not (row["PAYANPW"] and row["HOURS"]))
        self.assertGreater(nulls, 100)

    def test_a_ton_not_made_loses_the_price_less_what_it_saves(self):
        cost = {r["cost"]: [Fraction(x) for x in r["usd_per_t"]] for r in TABLE["cement"]["costs"]}
        lost = TABLE["not_made"]
        for i in range(2):
            saved = sum(cost[name][i] for name in ("materials", "fuels", "electricity"))
            self.assertLessEqual(abs(saved - Fraction(lost["saves_usd_per_t"][i])), Fraction(2, 100))
            self.assertEqual(Fraction(lost["saves_usd_per_t"][i]) + Fraction(lost["loses_usd_per_t"][1 - i]),
                             Fraction(lost["price_usd_per_t"]))


class Rules(unittest.TestCase):
    def table(self, **changed):
        """The table built from extracts with one number of 2022 changed."""
        with tempfile.TemporaryDirectory() as folder:
            files = {}
            for name in ("census", "yards", "users"):
                rows = c.read(getattr(c, name.upper()))
                for (where, item), value in changed.get(name, {}).items():
                    [row] = [r for r in rows if r["year"] == "2022" and all(r[k] == v for k, v in where)]
                    row[item] = value
                files[name] = Path(folder) / f"{name}.csv"
                with files[name].open("w", encoding="utf-8", newline="") as f:
                    out = csv.DictWriter(f, rows[0], lineterminator="\n")
                    out.writeheader()
                    out.writerows(rows)
            return c.build(**files)

    def test_2022_passes_all_rules_and_2017_none(self):
        self.assertEqual([CHECKS["2022"][k] for k in ("usd_per_t", "kwh", "per_yard")], [True] * 3)
        self.assertEqual([CHECKS["2017"][k] for k in ("usd_per_t", "kwh", "per_yard")], [False] * 3)

    def test_the_table_is_what_the_extracts_give(self):
        self.assertEqual(self.table(), TABLE)

    def test_a_year_that_fails_a_rule_gives_no_dollars(self):
        cement = (("industry", "cement"), ("place", "US"))
        for name, where, item, value in (("census", cement, "RCPTOT", "10000000"),   # a sixth of the sales missing
                                         ("census", cement, "ELECPCH", "10700000"),  # a tenth of the power
                                         ("yards", (), "thousand_yards", "300000"),  # 261 kg in a yard
                                         ("yards", (), "thousand_yards", "450000"),  # 174 kg
                                         ("users", (), "ready_mix_t", "95000000")):  # 248 kg
            with self.subTest(item=item, value=value), self.assertRaisesRegex(c.Refusal, "2022 fails a rule"):
                self.table(**{name: {(where, item): value}})

    def test_cement_bought_agrees_with_usgs_in_both_years(self):
        for year in c.YEARS:
            self.assertLess(abs(Fraction(CHECKS[year]["cement_bought"]["apart"])), 1)


class Answers(unittest.TestCase):
    def test_a_state_without_the_industry_or_an_odd_count_is_refused(self):
        for asked in ({"state": "PR"}, {"state": "tx"}, {"tons_not_made": "0"}, {"tons_not_made": "01"},
                      {"tons_not_made": "-5"}, {"tons_not_made": "1.5"}, {"tons_not_made": str(c.MOST_TONS + 1)}):
            with self.subTest(asked=asked), self.assertRaises(c.Refusal):
                c.answer(TABLE, **asked)

    def test_the_tons_asked_for_cost_so_many_times_one(self):
        asked = c.answer(TABLE, tons_not_made="1000000000")["not_made"]["asked"]
        for does in ("saves", "loses"):
            self.assertEqual([Fraction(x) for x in asked[f"{does}_usd"]],
                             [10**9 * Fraction(x) for x in TABLE["not_made"][f"{does}_usd_per_t"]])
        self.assertIsNone(c.answer(TABLE)["not_made"]["asked"])

    def test_the_kept_answers_are_the_programs(self):
        self.assertEqual(c.ANSWERS.read_bytes(), c.answers(TABLE))


if __name__ == "__main__":
    unittest.main()
