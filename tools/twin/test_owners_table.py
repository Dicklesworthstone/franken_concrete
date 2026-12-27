#!/usr/bin/env python3
"""Tests of tools/twin/owners_table.py: which company controlled each cement plant, and since when."""

import collections
import csv
import datetime as dt
import importlib.util
import io
import json
from pathlib import Path
import re
import sys
import unittest
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("owners_table", HERE / "owners_table.py")
x = importlib.util.module_from_spec(spec)
sys.modules["owners_table"] = x
spec.loader.exec_module(x)

TABLE = json.loads(x.TABLE.read_text(encoding="utf-8"))
PLANTS = {plant["msha_id"]: plant for plant in TABLE["plants"]}
DEALS, COUNTS, SUMS = (TABLE["checks"][key] for key in ("deals", "counts", "sums"))
LINES = x.history()
ORIGINAL = Path.home() / ".local/share/franken_concrete/msha-owners/ControllerOperatorHistory.zip"


def american(text, otherwise):
    """MSHA's MM/DD/YYYY as (year, month, day), read without the program under test."""
    return (int(text[6:]), int(text[:2]), int(text[3:5])) if text else otherwise


def raw_controllers(msha_id, when):
    """Who controlled a plant on a day, straight from MSHA's lines."""
    found = set()
    for _, row in LINES.get(msha_id, []):
        firsts = [american(row[f"{whose}_START_DT"], (0, 0, 0)) for whose in ("CONTROLLER", "OPERATOR")]
        lasts = [american(row[f"{whose}_END_DT"], (9999, 0, 0)) for whose in ("CONTROLLER", "OPERATOR")]
        if all(first <= when for first in firsts) and all(when <= last for last in lasts):
            found.add(" ".join(row["CONTROLLER_NAME"].split()))
    return found


def on(day):
    return x.answer(TABLE, {"as-of": day})["on"]


class Lines(unittest.TestCase):
    def test_a_plant_that_was_looked_up_by_hand(self):
        # Davenport, Iowa, in MSHA's file: Lafarge's operator was Lafarge North America from December 2002.
        spells = [spell[:3] for spell in PLANTS["1300125"]["spells"]]
        self.assertEqual(spells, [
            [None, "1983-05-22", "Martin Marietta Materials Inc"], ["1983-05-23", "2002-12-02", "Lafarge S A"],
            ["2002-12-03", "2015-07-09", "Lafarge S A"], ["2015-07-10", "2015-07-17", "Holcim Ltd"],
            ["2015-07-18", "2025-02-09", "Summit Materials LLC"], ["2025-02-10", None, "Quikrete Holdings Inc."]])

    def test_no_person_is_named(self):
        for rows in LINES.values():
            for _, row in rows:
                if row["CONTROLLER_TYPE"] == "PERSON":
                    self.assertEqual(row["CONTROLLER_NAME"], x.PERSON)
        everything = x.HISTORY.read_text(encoding="utf-8") + x.TABLE.read_text(encoding="utf-8")
        self.assertNotRegex(everything, "@")

    @unittest.skipUnless(ORIGINAL.exists(), "MSHA's own file is not in the repository (archive/twin/owners/NOTICE.md)")
    def test_no_name_of_a_person_stands_in_any_file_of_this_unit(self):
        names = set()
        with zipfile.ZipFile(ORIGINAL) as z, z.open(x.MEMBER) as raw:
            for row in csv.DictReader(io.TextIOWrapper(raw, encoding="latin-1", newline=""), delimiter="|"):
                if row["MINE_ID"] in PLANTS or row["MINE_ID"] in x.NO_PLANT:
                    if row["CONTROLLER_TYPE"] == "PERSON" or row["CONTROLLER_ID"] in x.PERSONS:
                        names.add(" ".join(row["CONTROLLER_NAME"].split()))
        self.assertGreater(len(names), 3)
        files = [HERE / "owners_table.py", HERE / "test_owners_table.py", x.TABLE, x.ANSWERS, *x.DATA.iterdir()]
        for path in files:
            said = " ".join(path.read_text(encoding="utf-8").split()).lower()
            self.assertFalse([name for name in names if name.lower() in said], path)

    @unittest.skipUnless(ORIGINAL.exists(), "MSHA's own file is not in the repository (archive/twin/owners/NOTICE.md)")
    def test_the_lines_are_those_of_mshas_file(self):
        self.assertEqual(x.extract(ORIGINAL), x.HISTORY.read_bytes())

    def test_another_file_is_refused(self):
        with self.assertRaisesRegex(x.Refusal, "is not the file"):
            x.extract(x.DEALS)

    def test_no_line_is_younger_than_the_table_says(self):
        days = {row[name] for rows in LINES.values() for _, row in rows for name in row if name.endswith("_DT")}
        self.assertLessEqual(max(american(day, (0, 0, 0)) for day in days),
                             tuple(int(part) for part in TABLE["through"].split("-")))


class Days(unittest.TestCase):
    def test_every_plant_on_many_days_has_the_controllers_of_mshas_lines(self):
        first, last = dt.date(1975, 1, 1), x.THROUGH
        for step in range(0, (last - first).days, 97):
            day = first + dt.timedelta(step)
            for msha_id, plant in PLANTS.items():
                held = {spell[2] for spell in plant["spells"] if x.covers(spell[0], spell[1], day.isoformat())}
                self.assertEqual(held, raw_controllers(msha_id, (day.year, day.month, day.day)), (msha_id, day))

    def test_the_first_and_the_last_day_of_each_spell_are_mshas(self):
        for msha_id, plant in PLANTS.items():
            for first, last, controller, _ in plant["spells"]:
                for day in filter(None, (first, last)):
                    self.assertIn(controller, raw_controllers(msha_id, tuple(map(int, day.split("-")))))
                if first and last:
                    self.assertLessEqual(first, last)

    def test_a_standing_plant_always_has_a_controller(self):
        for day in ("1994-12-31", "2001-05-01", "2008-07-01", "2016-11-25", "2026-12-17"):
            told = on(day)
            named = [at[0] for company in told["companies"] for at in company["at"]]
            self.assertEqual(len(set(named)), int(told["plants"]), day)
            twice = sorted(i for i, many in collections.Counter(named).items() if many > 1)
            self.assertEqual(twice, sorted(row["msha_id"] for row in told["shared"]), day)

    def test_a_plant_that_changed_its_number_counts_once(self):
        for day, old, new in (("2013-09-30", 1, 0), ("2013-10-01", 0, 1)):
            at = {row[0] for company in on(day)["companies"] for row in company["at"]}
            self.assertEqual([len({"2300158", "2300217"} & at), len({"2302171", "2302434"} & at)], [2 * old, 2 * new])

    def test_every_listed_cement_plant_is_there(self):
        listed = json.loads(x.PLANTS.read_text(encoding="utf-8"))["plants"]
        cement = {plant["msha_id"] for plant in listed if plant["shown_as"] == "cement plant"}
        self.assertEqual(cement, {i for i, plant in PLANTS.items() if plant["listed"]})
        self.assertFalse(set(PLANTS) & set(TABLE["no_plant"]))


class Sales(unittest.TestCase):
    def test_days_off_a_window(self):
        first, last = dt.date(2015, 7, 1), dt.date(2015, 7, 31)
        for day, off in (((2015, 7, 1), 0), ((2015, 7, 31), 0), ((2015, 8, 1), 1), ((2015, 6, 29), -2)):
            self.assertEqual(x.days_off(dt.date(*day), first, last), off)
        self.assertEqual(x.days_off(dt.date(2015, 7, 11), first, None), 10)

    def test_the_sales_make_sense(self):
        self.assertEqual(len(DEALS), 75)
        for deal in DEALS:
            self.assertLessEqual(deal["from"], deal["to"] or deal["from"])
            self.assertIn(deal["part"], ("whole", "share"))
            self.assertTrue(deal["plants"])
            self.assertEqual(len({plant["msha_id"] for plant in deal["plants"]}), len(deal["plants"]))
            of, year = deal["usgs"]["of"].split()
            # A yearbook tells of its own year and a summary of the year before. One swap was told of a year late.
            self.assertIn(int(year) - (of == "Summaries") - int(deal["from"][:4]), (0, 1), deal["what"])
            for plant in deal["plants"]:
                self.assertIn(plant["msha_id"], PLANTS)
                self.assertTrue(plant["days"] is None or not plant["there_before"])

    def test_a_sale_that_was_only_agreed_has_its_last_day_from_another_passage(self):
        words = re.compile("announced its|agreed to|arranged to|announced the purchase|announced regulatory")
        for deal in DEALS:
            if words.search(deal["usgs"]["words"]):
                self.assertEqual(deal["to"] is None, deal["done"] is None, deal["what"])
            else:
                self.assertIsNotNone(deal["to"], deal["what"])

    def test_a_partner_whom_msha_never_had_is_not_passed_over(self):
        # The Survey tells of these shares, and MSHA has nothing about them.
        never = {(deal["from"][:4], plant["msha_id"]) for deal in DEALS if deal["part"] == "share"
                 for plant in deal["plants"] if plant["days"] is None}
        self.assertEqual(never, {("1994", "0404056"), ("1995", "5100056"), ("1997", "5100056"), ("1999", "4100026"),
                                 ("1999", "4400068"), ("2003", "4100026"), ("2004", "1100003"), ("2004", "4102781")})

    def test_a_plant_is_sold_while_it_stands(self):
        # At three the record begins or ends some days or months beside the sale. Port Manatee is not in the list,
        # because the Survey itself calls it closed.
        off = {(deal["from"][:4], site["msha_id"]) for deal in DEALS for site in deal["plants"]
               for plant in [PLANTS[site["msha_id"]]]
               if not x.covers(plant["plant_from"], plant["plant_to"], deal["from"])}
        self.assertEqual(off, {("2000", "0801287"), ("2002", "0801318"), ("2012", "2002461")})

    def test_no_plant_stands_for_a_day_without_an_owner(self):
        for plant in TABLE["plants"]:
            days = {plant["plant_from"], plant["plant_to"], TABLE["since"], TABLE["through"]}
            for spell in plant["spells"]:
                for end, step in ((spell[0], -1), (spell[1], 1)):
                    if end:
                        days |= {end, (dt.date.fromisoformat(end) + dt.timedelta(step)).isoformat()}
            for day in sorted(day for day in days if day and TABLE["since"] <= day <= TABLE["through"]):
                if x.covers(plant["plant_from"], plant["plant_to"], day):
                    held = [spell for spell in plant["spells"] if x.covers(spell[0], spell[1], day)]
                    self.assertTrue(held, (plant["msha_id"], day))

    def test_the_sums_are_those_of_the_list(self):
        def counted(found):
            seen = sorted(abs(int(plant["days"])) for plant in found if plant["days"] is not None)
            return {"all": len(found), "in_time": seen.count(0), "within_31_days": len([d for d in seen if d < 32]),
                    "within_a_year": len([d for d in seen if d < 366]), "farther": len([d for d in seen if d > 365]),
                    "never": len(found) - len(seen), "there_before": len([p for p in found if p["there_before"]])}
        done = [deal for deal in DEALS if deal["to"]]
        short = [deal for deal in done
                 if dt.date.fromisoformat(deal["to"]) - dt.date.fromisoformat(deal["from"]) < dt.timedelta(31)]
        for name, sales, part in (("plants", done, "whole"), ("plants_dated_to_31_days", short, "whole"),
                                  ("shares", done, "share")):
            found = [plant for deal in sales if deal["part"] == part for plant in deal["plants"]]
            self.assertEqual({key: int(value) for key, value in SUMS[name].items()}, counted(found), name)
        self.assertEqual(int(SUMS["sales"]["all"]), sum(deal["part"] == "whole" for deal in done))
        self.assertEqual(int(SUMS["announced_only"]), len(DEALS) - len(done))

    def test_most_of_mshas_days_are_right(self):
        plants = {key: int(value) for key, value in SUMS["plants"].items()}
        self.assertGreater(3 * plants["within_31_days"], 2 * plants["all"])
        self.assertGreater(plants["within_a_year"], 0.85 * plants["all"])

    def test_a_wrong_day_and_a_wrong_company_are_seen(self):
        lines = {msha_id: x.spells(rows) for msha_id, rows in LINES.items()}
        before = x.sums(x.deals(lines)[0])["plants"]
        self.assertEqual(before, SUMS["plants"])
        moved = {msha_id: [(first and first + dt.timedelta(400), last, *names) for first, last, *names in spells]
                 for msha_id, spells in lines.items()}
        late = x.sums(x.deals(moved)[0])["plants"]
        self.assertLess(int(late["in_time"]), int(before["in_time"]) // 10)
        # Davenport is in two sales.
        nobody = {**lines, "1300125": [(*spell[:2], "Nobody", spell[3]) for spell in lines["1300125"]]}
        self.assertEqual(int(x.sums(x.deals(nobody)[0])["plants"]["never"]), int(before["never"]) + 2)

    def test_the_one_merger_that_msha_dates_a_year_too_early(self):
        # The Survey: agreed in 2023, completed in 2024. MSHA: 12 January 2023, at six plants.
        deal = next(deal for deal in DEALS if deal["what"].startswith("Argos merged"))
        self.assertEqual({(plant["msha_has"], plant["days"]) for plant in deal["plants"]}, {("2023-01-12", "-354")})

    def test_a_change_is_either_explained_or_listed(self):
        told = {(plant["msha_id"], plant["msha_has"]) for deal in DEALS for plant in deal["plants"]}
        untold = {(row["msha_id"], row["day"]) for row in TABLE["checks"]["untold"]}
        self.assertFalse(told & untold)
        for msha_id, plant in PLANTS.items():
            for first in {spell[0] for spell in plant["spells"] if spell[0] and spell[0] > TABLE["since"]}:
                day = dt.date.fromisoformat(first)
                eve = day - dt.timedelta(1)
                before = raw_controllers(msha_id, (eve.year, eve.month, eve.day))
                changed = before and before != raw_controllers(msha_id, (day.year, day.month, day.day))
                if changed:
                    self.assertIn((msha_id, first), told | untold)


class Counts(unittest.TestCase):
    def test_there_are_about_as_many_plants_as_the_survey_counted(self):
        for row in COUNTS:
            off = abs(int(row["plants"]) - int(row["usgs_plants"]))
            self.assertLessEqual(off, 0 if row["whose"] else 4, row["on"])
            if row["usgs_companies"]:
                self.assertLessEqual(abs(int(row["companies"]) - int(row["usgs_companies"])), 6, row["on"])

    def test_a_count_is_that_of_the_answer_for_the_day_without_aluminous_cement(self):
        for row in COUNTS:
            if row["whose"] is None:
                told = on(row["on"])
                at = {at[0] for company in told["companies"] for at in company["at"]}
                self.assertEqual(len(at - x.ALUMINOUS), int(row["plants"]))


class Companies(unittest.TestCase):
    def test_every_name_that_holds_two_is_split_and_every_company_is_written_in_one_way(self):
        names = {spell[2] for plant in TABLE["plants"] for spell in plant["spells"]}
        for name in names:
            behind = TABLE["companies"].get(name, [name])
            self.assertEqual(behind, sorted(set(behind)))
            if re.search(r" & .*(Ag|Corp|Plc|International)$| - .*Et Al$", name):
                self.assertGreater(len(behind), 1, name)
            for company in behind:
                self.assertNotRegex(company, "(?i) et al$")
        everybody = {company for name in names for company in TABLE["companies"].get(name, [name])}
        self.assertEqual(len({company.lower() for company in everybody}), len(everybody))
        self.assertLessEqual(set(TABLE["companies"]), names)

    def test_two_persons_are_two_owners(self):
        persons = [row for row in on("1998-12-31")["companies"] if row["company"] == x.PERSON]
        self.assertEqual([row["plants"] for row in persons], ["1"] * len(persons))
        self.assertEqual(len({row["at"][0][0] for row in persons}), 2)


class Answers(unittest.TestCase):
    def test_a_day_and_its_plants_agree(self):
        told = on("2015-07-10")
        holcim = next(company for company in told["companies"] if company["company"] == "Holcim Ltd")
        self.assertIn(["1300125", "Davenport Plant", "IA"], holcim["at"])
        self.assertEqual([int(company["plants"]) for company in told["companies"]],
                         sorted((len(company["at"]) for company in told["companies"]), reverse=True))

    def test_a_companys_spells_are_those_of_its_plants(self):
        for sought, also in (("lafarge", "lafarge"), ("Heidelberg Materials", "heidelberg(er|)")):
            held = x.answer(TABLE, {"company": sought})["held"]
            mine = [[plant["msha_id"], *spell] for plant in TABLE["plants"] for spell in plant["spells"]
                    if re.search(also, " ".join(spell[2:]), re.IGNORECASE)]
            keys = ("msha_id", "from", "to", "controller", "operator")
            self.assertEqual([[row[key] for key in keys] for row in held], mine)

    def test_the_sales_of_a_plant(self):
        sales = x.answer(TABLE, {"id": "1300125"})["sales"]
        self.assertEqual([(sale["msha_has"], sale["days"]) for sale in sales],
                         [("2015-07-18", "0"), ("2025-02-10", "0")])

    def test_the_written_answers_are_these(self):
        written = json.loads(x.ANSWERS.read_text(encoding="utf-8"))
        self.assertEqual([row["data"] for row in written], [x.answer(TABLE, args) for args in x.ASKED])

    def test_the_documents_are_those_cited(self):
        with open(x.DEALS, encoding="utf-8", newline="") as f:
            cited = {row["of"] for row in csv.DictReader(f, delimiter=";")}
        found = TABLE["sources"]["USGS"]["documents"]
        self.assertLessEqual(cited, set(found))
        for document in found.values():
            self.assertRegex(document["sha256"], "^[0-9a-f]{64}$")
        with self.assertRaisesRegex(x.Refusal, "Yearbook 1901"):
            x.documents(set(found) | {"Yearbook 1901"})


if __name__ == "__main__":
    unittest.main()
