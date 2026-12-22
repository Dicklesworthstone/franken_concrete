#!/usr/bin/env python3
"""Tests of the fly ash table (GATE-SNAP-01 for EIA-923, FX-SNAP-01; plan §44.17).

Cells are traced to the raw lines of the extracts, and the extracts to the workbooks through a second reader that
finds rows and cells with regular expressions. The planted mistakes go into a copy of the extracts, or into a small
workbook made here, so that the tool's own code meets them.
"""

import collections
import csv
from decimal import Decimal
import html
import importlib.util
import io
import json
from pathlib import Path
import re
import shutil
import tempfile
import unittest
from unittest import mock
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("ash_table", HERE / "ash_table.py")
at = importlib.util.module_from_spec(spec)
spec.loader.exec_module(at)

TABLE = json.loads(at.TABLE.read_text(encoding="utf-8"))
PLANTS = {p["eia_id"]: p for p in TABLE["plants"]}
AMOUNTS = {
    "landfill": "Disposal Landfill", "ponds": "Disposal Ponds", "disposed_offsite": "Disposal Offsite",
    "sold": "Sold", "used_onsite": "Used Onsite", "sold_or_used_offsite": "Used Offsite",
    "stored_onsite": "Stored Onsite", "stored_offsite": "Stored Offsite", "total": "Total",
}


def raw(name):
    """({heading: place}, {row or line number: fields}) of an extract."""
    lines = (at.EXTRACT / name).read_text(encoding="utf-8").split("\n")
    heads = {h: i for i, h in enumerate(next(csv.reader([lines[0]])))}
    return heads, {n: next(csv.reader([line])) for n, line in (x.split("\t", 1) for x in lines[1:] if x)}


def second_reader(book, wanted):
    """{row number: {column: text}} of a workbook's first sheet, for the row numbers that are `wanted` (or all)."""
    with zipfile.ZipFile(at.FORM_ZIP) as outer, zipfile.ZipFile(io.BytesIO(outer.read(book))) as z:
        shared = z.read("xl/sharedStrings.xml").decode()
        sheet = z.read("xl/worksheets/sheet1.xml").decode()
    strings = [html.unescape("".join(re.findall(r"<t(?: [^>]*)?>([^<]*)</t>", item)))
               for item in re.findall(r"<si>(.*?)</si>", shared, re.S)]
    found = {}
    for row in re.finditer(r'<row r="(\d+)"[^>]*>(.*?)</row>', sheet, re.S):
        if wanted is not None and row[1] not in wanted:
            continue
        found[row[1]] = {
            c[1]: strings[int(c[3])] if 't="s"' in c[2] else html.unescape(c[3])
            for c in re.finditer(r'<c r="([A-Z]+)\d+"([^>/]*)><v>([^<]*)</v></c>', row[2])
        }
    return found


class Rebuild(unittest.TestCase):
    def test_the_table_is_what_the_archived_files_give_byte_for_byte(self):
        self.assertEqual(at.encode(at.build()), at.TABLE.read_bytes())

    def test_every_plant_that_eia_asked_is_accounted_for(self):
        heads, rows = raw("eia923_fly_ash.csv")
        self.assertEqual(len(rows), 1270)
        asked = {r[heads["Plant ID"]] for r in rows.values()}
        nonzero = {r[heads["Plant ID"]] for r in rows.values()
                   if any(r[heads[h]] not in ("", ".") and float(r[heads[h]]) for h in AMOUNTS.values())}
        self.assertEqual(nonzero, set(PLANTS))
        counts = {k: int(v) for k, v in TABLE["asked"].items()}
        self.assertEqual((counts.pop("plants"), counts["gave_an_amount"]), (len(asked), len(nonzero)))
        self.assertEqual(sum(counts.values()), len(asked))

    def test_national_and_state_totals_are_the_sums_of_eias_own_cells(self):
        heads, rows = raw("eia923_fly_ash.csv")
        states = collections.defaultdict(Decimal)
        for name, heading in AMOUNTS.items():
            cells = [(r[heads["Plant ID"]], r[heads[heading]]) for r in rows.values()]
            tenths = [(plant, round(float(c) * 10)) for plant, c in cells if c not in ("", ".")]
            shown = sum(Decimal(n[name] or 0) for n in TABLE["national"])
            self.assertEqual(sum(t for _, t in tenths), shown * 10, name)
            self.assertEqual(shown, sum(Decimal(s[name] or 0) for s in TABLE["states"]), name)
            if name == "sold":
                for plant, t in tenths:
                    if plant in PLANTS:
                        states[PLANTS[plant]["state"]] += Decimal(t) / 10
        self.assertEqual({s["state"]: Decimal(s["sold"] or 0) for s in TABLE["states"]},
                         {s["state"]: states[s["state"]] for s in TABLE["states"]})


class Trace(unittest.TestCase):
    """Every cell is in the source row that it names."""

    def test_ash_cells_and_empty_is_not_zero(self):
        heads, rows = raw("eia923_fly_ash.csv")
        empty = zeros = 0
        for plant, p in PLANTS.items():
            for a in p["ash"]:
                r = rows[a["row"]]
                self.assertEqual((r[heads["Year"]], r[heads["Plant ID"]], r[heads["By Product Description"]]),
                                 ("2025", plant, f"Fly ash from {a['from']}"))
                for name, heading in AMOUNTS.items():
                    cell = r[heads[heading]]
                    if a[name] is None:
                        self.assertIn(cell, ("", "."))
                        empty += 1
                    else:
                        self.assertLess(abs(float(a[name]) - float(cell)), 1e-9)
                        zeros += a[name] == "0"
            for name in ("sold", "total"):
                given = [Decimal(a[name]) for a in p["ash"] if a[name] is not None]
                self.assertEqual(None if p[name] is None else Decimal(p[name]), sum(given) if given else None)
        self.assertGreater(empty, 1000)
        self.assertGreater(zeros, 10)

    def test_fuel_cells(self):
        heads, rows = raw("eia923_fuel.csv")
        coal = {"ANT", "BIT", "LIG", "RC", "SC", "SUB", "WC"}
        for plant, p in PLANTS.items():
            burned = collections.Counter()
            self.assertEqual({n for n, r in rows.items() if r[heads["Plant Id"]] == plant}, set(p["rows"]["fuel"]))
            for n in p["rows"]["fuel"]:
                r = rows[n]
                self.assertEqual((r[heads["Plant Name"]], r[heads["Plant State"]]), (p["name"], p["state"]))
                burned[r[heads["Reported Fuel Type Code"]]] += int(r[heads["Total Fuel Consumption MMBtu"]])
            self.assertEqual({k: int(v) for k, v in p["burned_mmbtu"].items()}, {k: v for k, v in burned.items() if v})
            most = max((v, k) for k, v in burned.items() if k in coal)[1] if any(burned[k] for k in coal) else None
            self.assertEqual(p["main_coal"], most, p["name"])

    def test_position_cells(self):
        _, programs = raw("frs_power_program.csv")
        heads, places = raw("frs_power_facility.csv")
        nei, inventory = raw("nei_power.csv")
        for plant, p in PLANTS.items():
            self.assertEqual(programs[p["rows"]["program"]][:3], ["EIA-860", plant, p["registry_id"]])
            r = places[p["rows"]["facility"]]
            self.assertEqual((r[heads["REGISTRY_ID"]], r[heads["LATITUDE83"]], r[heads["LONGITUDE83"]]),
                             (p["registry_id"], p["latitude"], p["longitude"]))
            if p["rows"]["inventory"]:
                eis = inventory[p["rows"]["inventory"]][nei["eis facility id"]]
                self.assertIn(f"EIS:{eis},", r[heads["PGM_SYS_ACRNMS"]] + ",")
            else:
                self.assertIsNone(p["metres_from_inventory"])

    def test_the_three_positions_that_epa_contradicts_say_so(self):
        far = {p["name"] for p in PLANTS.values() if int(p["metres_from_inventory"] or 0) > 5000}
        self.assertEqual(far, {"Holcomb", "Manitowoc", "TS Power Plant"})
        for p in PLANTS.values():
            self.assertEqual(p["name"] in far, any("2023 inventory puts" in n for n in p["notes"]), p["name"])

    @unittest.skipUnless(at.FORM_ZIP.exists(), "EIA-02 is only in the object store (tools/week1/objects.py)")
    def test_the_ash_rows_are_the_workbooks_rows_by_a_second_reader(self):
        heads, rows = raw("eia923_fly_ash.csv")
        book = second_reader(at.ASH_BOOK, None)
        self.assertEqual({n for n, r in book.items() if r.get("C", "").startswith("Fly ash from ")}, set(rows))
        for n, r in rows.items():
            self.assertEqual(r, [book[n].get(c, "") for c in "ABCDEFGHIJKLM"], n)

    @unittest.skipUnless(at.FORM_ZIP.exists(), "EIA-02 is only in the object store (tools/week1/objects.py)")
    def test_the_fuel_rows_are_the_workbooks_rows_by_a_second_reader(self):
        heads, rows = raw("eia923_fuel.csv")
        book = second_reader(at.PLANT_BOOK, None)
        ids = {r[heads["Plant Id"]] for r in rows.values()}
        self.assertEqual({n for n, r in book.items() if r.get("A") in ids}, set(rows))
        for n, r in rows.items():
            self.assertEqual(r, [book[n].get(c, "") for c in ("A", "D", "G", "K", "M", "N", "O", "CP", "CS")], n)


class WhatItSays(unittest.TestCase):
    def test_a_plant_that_burned_no_coal_is_told_apart(self):
        for plant, name in (("55708", "Nacogdoches Power"), ("57241", "Deerhaven Renewable")):
            self.assertEqual((PLANTS[plant]["name"], PLANTS[plant]["main_coal"]), (name, None))
            self.assertEqual(next(iter(PLANTS[plant]["burned_mmbtu"])), "WDS")  # wood
        montour = next(p for p in PLANTS.values() if "Montour" in p["name"])
        self.assertEqual((montour["main_coal"], montour["sold"]), (None, "86.1"))
        barry = PLANTS["3"]  # most of its heat came from gas, and its ash from bituminous coal
        self.assertEqual((next(iter(barry["burned_mmbtu"])), barry["main_coal"]), ("NG", "BIT"))

    def test_the_one_total_that_does_not_add_up_says_so(self):
        noted = [(p["eia_id"], n) for p in PLANTS.values() for n in p["notes"] if "total" in n]
        self.assertEqual(noted, [("50189", "EIA's total in row 1963 is 3.3, and its parts add up to 0.3")])
        wrong = {p["eia_id"] for p in PLANTS.values() for a in p["ash"]
                 if sum(Decimal(a[k]) for k in AMOUNTS if k != "total" and a[k]) != Decimal(a["total"])}
        self.assertEqual(wrong, {"50189"})


class PlantedMistakes(unittest.TestCase):
    """FX-SNAP-01, and rows that contradict themselves or each other."""

    def spoiled(self, name, old, new):
        """Build from a copy of the extracts in which `old`, found once, is `new`."""
        with tempfile.TemporaryDirectory(prefix="fconc-ash-") as folder:
            for extract in TABLE["extracts"]:
                shutil.copy(at.EXTRACT / extract, folder)
            path = Path(folder) / name
            text = path.read_text(encoding="utf-8")
            self.assertEqual(text.count(old), 1, old)
            path.write_text(text.replace(old, new), encoding="utf-8")
            return at.build(Path(folder))

    BARRY = "\n6\t2025,3,Fly ash from standard boiler/PCD units,.,.,.,31.7,.,.,.,.,31.7,N\n"

    def test_an_empty_cell_stays_empty_and_a_zero_stays_a_zero(self):
        self.assertIsNone(PLANTS["3"]["ash"][0]["landfill"])
        table = self.spoiled("eia923_fly_ash.csv", self.BARRY, self.BARRY.replace(",.,.,.,31.7,", ",0,.,.,31.7,"))
        barry = table["plants"][0]["ash"][0]
        self.assertEqual((barry["landfill"], barry["ponds"]), ("0", None))

    def test_rows_that_contradict_themselves_or_each_other_are_refused(self):
        for new, why in (
            (self.BARRY.replace(",N\n", ",Y\n"), "row 6 says plant 3 has no byproducts and gives an amount"),
            (self.BARRY.replace("2025,3", "2024,3"), "row 6 is not a new kind of fly ash of 2025"),
            (self.BARRY.replace("standard boiler/PCD units", "units with dry FGD"), "row 7 is not a new kind"),
            (self.BARRY.replace("31.7,.,", "31.75,.,"), "more than one decimal"),
        ):
            with self.subTest(why), self.assertRaisesRegex(at.Refusal, why):
                self.spoiled("eia923_fly_ash.csv", self.BARRY, new)

    def test_a_plant_that_epa_files_in_another_state_or_not_at_all_is_refused(self):
        lines = (at.EXTRACT / "frs_power_program.csv").read_text(encoding="utf-8").split("\n")
        barry = next(x for x in lines if '"EIA-860","3",' in x)
        with self.assertRaisesRegex(at.Refusal, "plant 3 has ash and is missing"):
            self.spoiled("frs_power_program.csv", barry + "\n", "")
        with self.assertRaisesRegex(at.Refusal, "holds EIA plant 3 twice"):
            self.spoiled("frs_power_program.csv", barry + "\n", barry + "\n9" + barry + "\n")
        gaston = next(x for x in lines if '"EIA-860","26",' in x)
        swapped = barry.replace(PLANTS["3"]["registry_id"], PLANTS["59"]["registry_id"])  # Platte, in Nebraska
        with self.assertRaisesRegex(at.Refusal, "EIA puts plant 3 in AL and EPA in NE"):
            self.spoiled("frs_power_program.csv", barry, swapped)
        self.assertIn(PLANTS["26"]["registry_id"], gaston)

    def workbook(self, folder, heads):
        """An archive whose ash workbook has these headings in row 5 and Barry's row under them."""
        cells = {5: heads, 6: ["2025", "3", "Fly ash from standard boiler/PCD units", *["."] * 3, "31.7",
                               *["."] * 4, "31.7", "N"]}
        words = sorted({c for row in cells.values() for c in row})
        rows = "".join(
            f'<row r="{n}">' + "".join(f'<c r="{chr(65 + i)}{n}" t="s"><v>{words.index(c)}</v></c>'
                                       for i, c in enumerate(row)) + "</row>" for n, row in cells.items())
        space = 'xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"'
        inner = io.BytesIO()
        with zipfile.ZipFile(inner, "w") as z:
            z.writestr("xl/sharedStrings.xml",
                       f"<sst {space}>" + "".join(f"<si><t>{w}</t></si>" for w in words) + "</sst>")
            z.writestr("xl/worksheets/sheet1.xml", f"<worksheet {space}><sheetData>{rows}</sheetData></worksheet>")
        path = Path(folder) / "f923_2025.zip"
        with zipfile.ZipFile(path, "w") as z:
            z.writestr(at.ASH_BOOK, inner.getvalue())
        return path

    def test_a_renamed_heading_and_a_moved_column_are_refused_and_never_read_by_position(self):
        heads = list(at.ASH_COLUMNS.values())
        moved = heads.copy()
        moved[3], moved[6] = moved[6], moved[3]  # landfill and sold change places
        with tempfile.TemporaryDirectory(prefix="fconc-ash-") as folder:
            for case in (heads, moved, ["Used for sale" if h == "Sold" else h for h in heads]):
                with mock.patch.object(at, "FORM_ZIP", self.workbook(folder, case)):
                    if case == heads:
                        rows = at.columns(at.ASH_BOOK, 5, at.ASH_COLUMNS, at.FLY_ASH)
                        self.assertEqual([(n, r[6]) for n, r in rows], [(6, "31.7")])
                    else:
                        with self.assertRaisesRegex(at.Refusal, "the headings are"):
                            at.columns(at.ASH_BOOK, 5, at.ASH_COLUMNS, at.FLY_ASH)

    def test_a_missing_archive_refuses_272(self):
        with mock.patch.object(at, "FORM_ZIP", at.pt.OBJECTS / "nowhere" / "f923_2025.zip"):
            with self.assertRaisesRegex(at.Refusal, "FCONC-REF-272: .*nowhere/f923_2025.zip is not in the object"):
                at.extract()


if __name__ == "__main__":
    unittest.main()
