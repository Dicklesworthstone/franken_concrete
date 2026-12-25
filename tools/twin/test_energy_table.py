#!/usr/bin/env python3
"""Tests of tools/twin/energy_table.py: what US cement kilns burned, the heat and CO2 of it, and the power."""

from fractions import Fraction
import importlib.util
import json
from pathlib import Path
import random
import sys
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("energy_table", HERE / "energy_table.py")
e = importlib.util.module_from_spec(spec)
sys.modules["energy_table"] = e
spec.loader.exec_module(e)

BURNED, POWER, REPORTED = e.read(e.BURNED), e.read(e.POWER), e.read(e.REPORTED)
TABLE = json.loads(e.TABLE.read_text(encoding="utf-8"))
MADE = TABLE["fuels"]
YEARS = range(e.FIRST, e.LAST + 1)


def book(*rows, coke=False):
    """A made-up workbook with a sheet like table 7. The heads stand in several rows, as in USGS's."""
    first = ["", "", "", "Conventional fuels", *[""] * (4 if coke else 3), "Waste fuels", "", ""]
    second = ["", "Number", "Quantity", "Coal", *(["Coke"] if coke else []), "Petcoke", "Oil", "Natural gas", "Tires",
              "Solid", "Liquid"]
    third = ["Kiln process", "of plants", "(thousand", *["(thousand"] * (len(second) - 3)]
    return {"T7": [["TABLE 7"], ["CLINKER PRODUCED AND FUEL CONSUMED BY THE U.S. CEMENT INDUSTRY, BY KILN PROCESS"],
                   first, second, third, *rows]}


def burned(year=2012, kilns="all", clinker=1_000_000, **fuels):
    return {"yearbook": str(year), "year": str(year), "kilns": kilns, "plants": "3", "clinker": str(clinker),
            **{k: str(fuels.get(k, 0)) for k in (*e.FUELS, "coke")}}


class Workbooks(unittest.TestCase):
    def test_a_row_belongs_to_the_year_above_it_and_each_fuel_to_its_column(self):
        found = list(e.burned_rows(2012, book(
            ["2011:"], ["Wet7", "2", "1.5", "4", "5", "6000", "7000", "8", "9", "10000"],
            ["2012:"], ["Total", "3", "2", "W", "--", "", "1", "2", "3", "4"], ["1Excludes Puerto Rico."])))
        self.assertEqual(found, [(2012, 2011, "wet", 2, 1500, 4000, 0, 5000, 6000, 7000, 8000, 9000, 10000),
                                 (2012, 2012, "all", 3, 2000, "", 0, 0, 0, 1, 2000, 3000, 4)])

    def test_coke_has_a_column_in_2004_only_and_is_not_petroleum_coke(self):
        rows = ["2004:"], ["Total", "3", "2", "4", "77", "5", "6", "7", "8", "9", "10"]
        [found] = e.burned_rows(2004, book(*rows, coke=True))
        self.assertEqual(found[5:8], (4000, 77000, 5000))
        with self.assertRaisesRegex(e.Refusal, "1 columns for coke"):
            list(e.burned_rows(2005, book(*rows, coke=True)))

    def test_a_missing_column_is_refused(self):
        broken = book(["2012:"], ["Total", *"123456789"])
        broken["T7"][3][7] = "Tyres"
        with self.assertRaisesRegex(e.Refusal, "0 columns for tires"):
            list(e.burned_rows(2012, broken))

    def test_usgs_extracts_are_what_the_workbooks_hold(self):
        if not all(e.sk.stored(row).exists() for row in e.sk.listed()):
            self.skipTest("the workbooks are not on this machine; stock_table.py --fetch gets them")
        made, power = e.usgs_years()
        self.assertEqual(e.written(e.BURNED_HEAD, made), e.BURNED.read_bytes())
        self.assertEqual(e.written(e.POWER_HEAD, power), e.POWER.read_bytes())

    def test_epas_extract_is_what_two_of_its_workbooks_hold(self):
        # The first and the last; the sheet and its heads had other names in 2010.
        try:
            e.workbooks()
        except e.Refusal:
            self.skipTest("EPA's workbooks are only in the object store (tools/week1/objects.py)")
        for year in (2010, 2023):
            kept = [tuple(r.values()) for r in REPORTED if r["year"] == str(year)]
            self.assertEqual([tuple(map(str, r)) for r in e.epa_years({year})], kept)

    def test_the_stored_files_are_the_ones_that_are_named(self):
        named = {r["source_id"]: r for r in e.named_files()}
        self.assertEqual(e.pt.sha256(e.RULE), named["CFR-40-98"]["sha256"])
        self.assertEqual(e.RULE.name, named["CFR-40-98"]["url"].rsplit("/", 1)[-1])


class Numbers(unittest.TestCase):
    """USGS's tables against each other."""

    def test_the_kinds_of_kilns_add_up_to_all_but_for_the_oil_of_2011(self):
        cells = {(r["yearbook"], r["year"], r["kilns"]): r for r in BURNED}
        odd = []
        for (book, year, kind), whole in cells.items():
            for name in ("clinker", *e.FUELS) if kind == "all" else ():
                parts = [cells[book, year, k][name] for k in ("wet", "dry", "both") if (book, year, k) in cells]
                self.assertTrue("" not in parts or parts[2] == "" and int(year) >= 2011, (book, year))
                if abs(sum(int(p or 0) for p in parts) - int(whole[name])) > 0.011 * int(whole[name]):
                    odd.append((book, year, name))
        self.assertEqual(odd, [("2011", "2011", "oil"), ("2012", "2011", "oil")])

    def test_clinker_is_that_of_the_table_of_capacity(self):
        table = {int(r["yearbook"]): int(r["made"]) for r in e.read(e.pr.KILNS) if r["row"].startswith("Total")}
        rows = {int(r["yearbook"]): int(r["clinker"]) for r in BURNED
                if r["kilns"] == "all" and r["yearbook"] == r["year"]}
        for year in range(2005, 2024):
            self.assertLess(abs(rows[year] / table[year] - 1), 0.002, year)

    def test_what_is_at_odds_is_what_was_looked_up(self):
        # USGS prints 289 kWh a ton for 2017 in two yearbooks, and its power over its cement is 137.
        self.assertEqual([tuple(r.values()) for r in TABLE["at_odds"]], [
            ("2011", "all", "oil", "53900", "21660", "53900"),
            ("2015", "grinding", "kwh_per_t", "97", "101.9", "101.9"),
            ("2017", "all", "kwh_per_t", "289", "137.3", "137.3"),
            ("2021", "grinding", "kwh_per_t", "76", "79.1", "79.1")])
        both = [burned(2009, "wet", oil=49), burned(2009, "both", oil=0), burned(2009, oil=50)]
        self.assertEqual(e.at_odds(both, []), [])
        [found] = e.at_odds([{**both[0], "oil": "48"}, *both[1:]], [])
        self.assertEqual((found["printed"], found["by_the_rest"], found["used"]), ("50", "48", "50"))

    def test_epas_numbers_of_2023_are_those_of_the_plant_table(self):
        plants = json.loads((e.ROOT / "archive/twin/plants.json").read_text(encoding="utf-8"))["plants"]
        mine = {r["plant"]: Fraction(r["fossil"]) for r in REPORTED if r["year"] == "2023"}
        shown = {p["epa"]["E-GGRT"]["id"]: Fraction(p["co2_2023_t"]["tonnes"]) for p in plants if p["co2_2023_t"]}
        self.assertGreater(len(shown), 80)
        for plant, kilns in shown.items():
            # That table has the kilns alone, and this one all that the plant burned.
            self.assertGreaterEqual(mine[plant] + 1, kilns, plant)
            self.assertLess(mine[plant], kilns * Fraction(6, 5) + 1, plant)


class Heat(unittest.TestCase):
    def test_the_rules_table_is_read_with_its_powers_of_ten(self):
        rule = e.rule()
        self.assertEqual(rule["Bituminous"], (Fraction("24.93"), Fraction("93.28")))
        self.assertEqual(rule["(Weighted U.S. Average)"], (Fraction("0.001026"), Fraction("53.06")))
        self.assertEqual(rule["Municipal Solid Waste"], (Fraction("9.95"), Fraction("90.7")))
        self.assertEqual(rule["Petroleum Coke"], (Fraction(30), Fraction("102.41")))
        self.assertGreater(len(rule), 50)

    def test_the_fuels_have_the_heat_that_other_books_give(self):
        # GJ per metric ton, per thousand litres or per thousand cubic metres, to a few percent.
        known = {"coal": 29, "petcoke": 35, "oil": 38.6, "gas": 38.3, "tires": 32.6}
        for f in MADE:
            if f["name"] in known:
                self.assertAlmostEqual(float(f["gj"][0]) / known[f["name"]], 1, delta=0.01)
        self.assertEqual([f["name"] for f in MADE if len(f["between"]) == 2], ["oil", "solid", "liquid"])
        self.assertTrue(all((f["gj"][0] == f["gj"][1]) == (len(f["between"]) == 1) for f in MADE))

    def test_a_row_by_hand(self):
        made = [{"name": n, "gj": ["2", "3"], "kg_co2_per_gj": ["100", "50"]} for n in e.FUELS]
        heat, co2 = e.burning(burned(coal=10, petcoke=5, coke=1, liquid=4), made)
        self.assertEqual((heat, co2), ([40, 60], [4, 3]))
        [row] = e.kiln_rows([burned(coal=10, petcoke=5, coke=1, liquid=4, clinker=10)], made)
        self.assertEqual((row["petcoke"], row["gj_per_t"]), ("6", ["4.00", "6.00"]))
        self.assertEqual(row["fuel_co2_per_t"], ["0.400", "0.300"])
        self.assertEqual((row["from_gas"], row["from_waste"]), (["0.0", "0.0"], ["20.0", "20.0"]))

    def test_a_number_withheld_where_none_was_before_is_refused(self):
        withheld = {**burned(2012, "both"), "coal": ""}
        self.assertEqual(e.kiln_rows([withheld], MADE), [])
        for row in ({**withheld, "kilns": "wet"}, {**withheld, "year": "2010"}):
            with self.assertRaisesRegex(e.Refusal, "withheld"):
                e.kiln_rows([row], MADE)

    def test_what_the_next_yearbook_says_counts(self):
        first, second = burned(2012, clinker=5), {**burned(2012, clinker=6), "yearbook": "2013"}
        self.assertEqual(e.last_printed([first, second])[2012, "all"]["clinker"], "6")


class Carbon(unittest.TestCase):
    def test_the_stone_by_hand(self):
        # 0.65 of lime, 44.01 of CO2 to 56.08 of lime, and 2% of dust.
        self.assertAlmostEqual(float(e.STONE), 0.65 * 44.01 / 56.08 * 1.02, delta=0.0002)

    def test_epa_counts_biomass_and_leaves_out_puerto_rico(self):
        rows = [burned(y, clinker=100_000) for y in YEARS]
        reported = [{"year": "2010", "plant": "1", "state": "KS", "fossil": "50000", "biomass": "1000",
                     "fuel_apart": "5000"},
                    {"year": "2010", "plant": "2", "state": "PR", "fossil": "90000", "biomass": "0", "fuel_apart": "9"},
                    {"year": "2010", "plant": "3", "state": "OH", "fossil": "1000", "biomass": "20",
                     "fuel_apart": "202"}]
        [row] = [r for r in e.carbon_table(rows, reported, MADE) if r["epa"]]
        self.assertEqual((row["year"], row["stone"], row["together"]), ("2010", "52020", ["52020", "52020"]))
        self.assertEqual(row["epa"], {"plants": "1", "not_biomass": "51000", "biomass": "1020", "fuel_apart": "10.0",
                                      "per_t": "0.520", "middle_off": "0.0"})

    def test_a_year_is_inside_only_between_the_ends(self):
        def year(name, low, high, epa, off):
            return {"year": name, "together": [str(low), str(high)], "stone": "65",
                    "epa": {"not_biomass": str(epa - 1), "biomass": "1", "middle_off": off}}
        found = e.check_epa([year("2010", 90, 100, 90, "5.6"), year("2011", 90, 100, 101, "-5.9"),
                             year("2012", 90, 110, 89, "6.7"), {"year": "2009", "epa": None}])
        # 65 of the last year's 100 are stone, so five points less of lime are 5 and two points more 2.
        self.assertEqual(found, {"years": "3", "inside": "1", "outside": ["2011", "2012"], "middle_off": "6.1",
                                 "middle_above": "2.1", "most_off": ["6.7", "2012"], "lime": ["-5.0", "2.0"]})

    def test_the_two_counts_agree_as_the_words_say(self):
        found = TABLE["checks"]["epa"]
        self.assertEqual((found["years"], found["inside"], found["outside"]), ("14", "12", ["2011", "2020"]))
        rows = [r for r in TABLE["carbon"] if r["epa"]]
        self.assertGreater(2 * sum(Fraction(r["epa"]["middle_off"]) > 0 for r in rows), len(rows))
        low, high = map(Fraction, found["lime"])
        self.assertTrue(low < -Fraction(found["middle_above"]) < high)
        wide = [int(r["together"][1]) / int(r["together"][0]) - 1 for r in rows]
        self.assertTrue(0.03 < min(wide) and max(wide) < 0.06, wide)
        apart = {r["year"]: float(r["epa"]["fuel_apart"]) for r in rows}
        self.assertAlmostEqual(apart.pop("2010"), 20, delta=1)
        self.assertLess(max(apart.values()), 4.05)
        found = TABLE["checks"]["part_load"]
        for name in ("heat_low", "heat_high", "power"):
            self.assertLess(abs(float(found[name][0])), 2 * float(found[name][1]))

    def test_the_words_about_other_fuels_and_heating_values_follow_from_their_numbers(self):
        rule = {k: float(co2 / e.MMBTU) for k, (_, co2) in e.rule().items()}
        self.assertEqual([round(rule[k]) for k in ("Bituminous", "Wood and Wood Residuals (dry basis)",
                                                   "Solid Byproducts", "Agricultural Byproducts")], [88, 89, 100, 112])
        self.assertTrue(rule["Bituminous"] < rule["Wood and Wood Residuals (dry basis)"])
        coal, gas = rule["Bituminous"], rule["(Weighted U.S. Average)"]
        for less, more, saves_less in ((0.09, 4, 6), (0.10, 6, 7)):
            extra = 0.95 / (1 - less) - 1
            self.assertEqual((round(100 * extra), round(100 * gas * extra / (coal - gas))), (more, saves_less))


class Questions(unittest.TestCase):
    """What was planted must be found."""

    def fall(self, liquid=0, **later):
        """Two years in which wet and dry kilns burn coal, and dry ones `liquid` waste; `later` changes the second."""
        def year(of, wet=300, wet_heat=60, dry_heat=70, gas=0, both=0):
            coal, per_t, dry = Fraction(MADE[0]["gj"][0]), Fraction(MADE[3]["gj"][0]), 1000 - wet - both
            return [burned(of, "wet", wet * 10**6, coal=round(wet * wet_heat * 10**5 / coal)),
                    burned(of, "dry", dry * 10**6, coal=round(dry * dry_heat * 10**4 / coal),
                           gas=round(dry * gas * 10**4 / per_t), liquid=liquid),
                    burned(of, "both", both * 10**6, coal=round(both * dry_heat * 10**4 / coal))]
        return e.check_fall([*year(2004), *year(2023, **later)], MADE)

    def test_each_cause_of_a_fall_gets_its_own_part(self):
        # Wet kilns need 6 GJ a ton here and dry ones 0.7, and coal gives 88.41 kg of CO2 a GJ.
        found = self.fall(wet=100)
        self.assertEqual((found["kinds"], found["heat"], found["fuels"]), (["-94", "-94"], ["0", "0"], ["0", "0"]))
        self.assertEqual(found["whole"], found["kinds"])
        found = self.fall(dry_heat=20)
        self.assertEqual((found["kinds"], found["heat"], found["fuels"]), (["0", "0"], ["-31", "-31"], ["0", "0"]))
        found = self.fall(dry_heat=0, gas=70)
        self.assertEqual((found["kinds"], found["heat"], found["fuels"]), (["0", "0"], ["0", "0"], ["-19", "-19"]))
        # Plants with both kinds count as dry, so nothing changes if dry ones are called so.
        self.assertEqual(self.fall(both=200)["whole"], ["0", "0"])
        self.assertEqual(self.fall(both=200)["kinds"], ["0", "0"])

    def test_two_causes_at_once_share_what_they_did_together(self):
        # The kinds save 0.2 x 5.3 GJ before the dry kilns improve and 0.2 x 5.8 after, so 1.11 GJ or 98 kg.
        # The dry kilns save 0.5 GJ on 0.7 of the tons before and on 0.9 after, so 0.40 GJ or 35 kg.
        found = self.fall(wet=100, dry_heat=20)
        self.assertEqual((found["kinds"], found["heat"], found["fuels"]), (["-98", "-98"], ["-35", "-35"], ["0", "0"]))

    def test_a_waste_that_may_have_changed_makes_the_fall_uncertain_both_ways(self):
        # Two equal years with 20 million thousand litres of liquid waste on 1,000 million tons: ethanol or used oil.
        [waste] = [f for f in MADE if f["name"] == "liquid"]
        low, high = (20 * Fraction(gj) * Fraction(kg) / 1000 for gj, kg in zip(waste["gj"], waste["kg_co2_per_gj"]))
        found = self.fall(liquid=20_000_000)
        self.assertEqual(found["whole"], [e.rounded(low - high), e.rounded(high - low)])
        self.assertGreater(high - low, 20)
        self.assertEqual(found["kinds"], ["0", "0"])
        self.assertTrue(int(found["heat"][0]) < 0 < int(found["heat"][1]))

    def test_the_real_fall_is_that_of_the_rows(self):
        found = TABLE["checks"]["fall"]
        rows = {r["year"]: r for r in TABLE["kilns"] if r["kilns"] == "all"}
        then, now = ([1000 * Fraction(x) for x in rows[y]["fuel_co2_per_t"]] for y in ("2004", "2023"))
        # The kinds of kilns are printed to three digits, so their sum is not quite the row of all.
        self.assertLessEqual(abs(now[0] - then[1] - int(found["whole"][0])), 2)
        self.assertLessEqual(abs(now[1] - then[0] - int(found["whole"][1])), 2)
        self.assertTrue(int(found["heat"][0]) < 0 < int(found["heat"][1]))
        for sure in ("kinds", "fuels", "whole"):
            self.assertLess(int(found[sure][1]), 0)

    def test_kilns_that_need_more_heat_when_they_are_less_full_are_found(self):
        rng = random.Random(7)
        use = {y: Fraction(rng.randrange(450, 900), 1000) for y in YEARS if y > 2003}
        for slope in (0.0, 0.2):
            def value(y, noise):
                exact = 1 + slope * (0.8 - float(use.get(y, 0.8)))
                return Fraction(round(10**4 * exact + rng.gauss(0, noise)), 10**4)
            kilns = [{"year": str(y), "kilns": "dry", "gj_per_t": [str(float(4 * value(y, 40)))] * 2} for y in YEARS]
            power = [{"year": str(y), "kilns": "all", "kwh_per_t": str(float(140 * value(y, 40)))} for y in YEARS]
            found = e.check_part_load(kilns, power, use)
            self.assertEqual(found["changes"], "19")
            for name in ("heat_low", "heat_high", "power"):
                self.assertAlmostEqual(float(found[name][0]), 10 * slope, delta=0.6)
                self.assertLess(float(found[name][1]), 0.6)


class Swaps(unittest.TestCase):
    def test_a_swap_by_hand(self):
        found = e.answer(TABLE, "2023", "coal", "50", **{"with": "gas"})["swapped"]
        # 2,090,000 t of coal at 28.994 GJ; gas at 38.228 GJ a thousand m3; 88.41 and 50.29 kg of CO2 a GJ.
        self.assertEqual(found["less"], "2090000")
        self.assertEqual(found["heat_tj"], ["60597"] * 2)
        self.assertEqual(found["more"], [str(round(2_090_000 * 28.994 / 38.228))] * 2)
        self.assertEqual(found["co2_change"], [str(round(2090 * 28.994 * (50.29 - 88.41)))] * 2)

    def test_every_mixture_of_the_ends_stays_between_the_answers(self):
        known = {f["name"]: f for f in MADE}

        def mixture(name, part):
            """GJ and t of CO2 of one unit, if `part` of its weight is of the high end."""
            f = known[name]
            gj = [Fraction(x) for x in f["gj"]]
            co2 = [g * Fraction(c) / 1000 for g, c in zip(gj, f["kg_co2_per_gj"])]
            return gj[0] + part * (gj[1] - gj[0]), co2[0] + part * (co2[1] - co2[0])

        [burnt] = [r for r in TABLE["kilns"] if (r["year"], r["kilns"]) == ("2019", "all")]
        for old in e.FUELS:
            for new in e.FUELS:
                if old == new:
                    continue
                found = e.answer(TABLE, "2019", old, "80", **{"with": new})["swapped"]
                less = Fraction(burnt[old]) * 4 / 5
                for a in range(5):
                    for b in range(5):
                        (old_gj, old_co2), (gj, co2) = mixture(old, Fraction(a, 4)), mixture(new, Fraction(b, 4))
                        more = less * old_gj / gj
                        for value, key in ((more, "more"), (more * co2 - less * old_co2, "co2_change")):
                            low, high = map(int, found[key])
                            self.assertTrue(low - 1 <= value <= high + 1, (old, new, a, b, key))

    def test_what_cannot_be_answered_is_refused(self):
        for asked, words in (({"year": "2002"}, "2003 to 2023"), ({"replace": "coal"}, "go together"),
                             ({"replace": "coal", "with": "gas"}, "go together"),
                             ({"replace": "coal", "with": "coal", "percent": "5"}, "two different fuels"),
                             ({"replace": "coal", "with": "wood", "percent": "5"}, "two different fuels"),
                             ({"replace": "coal", "with": "gas", "percent": "0"}, "from 1 to 100"),
                             ({"replace": "coal", "with": "gas", "percent": "101"}, "from 1 to 100"),
                             ({"replace": "coal", "with": "gas", "percent": "05"}, "from 1 to 100"),
                             ({"replace": "coal", "with": "gas", "percent": "1\u0662"}, "from 1 to 100")):
            with self.assertRaisesRegex(e.Refusal, words):
                e.answer(TABLE, **asked)

    def test_a_swap_without_a_year_is_of_the_last(self):
        found = e.answer(TABLE, **e.SWAP)
        self.assertEqual((found["swapped"]["year"], {r["year"] for r in found["kilns"]}), ("2023", {"2023"}))


class Table(unittest.TestCase):
    def test_it_is_rebuilt_byte_for_byte(self):
        table = e.build()
        self.assertEqual(e.encode(table), e.TABLE.read_bytes())
        self.assertEqual(e.answers(table), e.ANSWERS.read_bytes())

    def test_power_per_ton_is_worked_out_and_not_the_printed_one(self):
        for r in TABLE["power"]:
            self.assertAlmostEqual(float(r["kwh_per_t"]), int(r["million_kwh"]) * 1e6 / int(r["cement"]), delta=0.051)
        [row] = [r for r in TABLE["power"] if (r["year"], r["kilns"]) == ("2017", "all")]
        self.assertEqual(row["kwh_per_t"], "137.3")

    def test_all_years_have_their_rows(self):
        self.assertEqual([r["year"] for r in TABLE["carbon"]], [str(y) for y in YEARS])
        for part, kinds in (("kilns", {"wet", "dry", "all"}), ("power", {"wet", "dry", "all", "grinding"})):
            for year in YEARS:
                of = {r["kilns"] for r in TABLE[part] if r["year"] == str(year)}
                self.assertEqual(of - {"both"}, kinds)
                self.assertEqual("both" in of, year < 2011, (part, year))


if __name__ == "__main__":
    unittest.main()
