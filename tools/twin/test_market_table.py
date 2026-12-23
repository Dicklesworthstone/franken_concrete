#!/usr/bin/env python3
"""Tests of the cement market table (GATE-SNAP-01 for the USGS survey, FX-SNAP-01; plan §44.17).

Every cell is traced to the archived workbook through a second reader, which finds rows and cells with regular
expressions. The workbook's own year totals and its table 3, which the table does not use, are checks from outside.
The planted mistakes go into a copy of the workbook, so that the tool's own code meets them.
"""

from decimal import Decimal
import functools
import html
import importlib.util
import json
from pathlib import Path
import re
import tempfile
import unittest
from unittest import mock
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("market_table", HERE / "market_table.py")
mt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mt)

TABLE = json.loads(mt.TABLE.read_text(encoding="utf-8"))
STATES = {s["state"]: s for s in TABLE["states"]}
KINDS = {"portland": "T2A", "blended": "T2B", "masonry": "T2C"}
# Each page's place in the 20 months: the first one, how many, and whether a total for the year follows.
PAGES = ((12, 8, True), (0, 7, False), (7, 5, True))


@functools.cache
def workbook(path=mt.WORKBOOK, only=None):
    """{sheet name: {row number: {column: text}}}, read without the tool's code. Raised letters stay in the text."""
    with zipfile.ZipFile(path) as z:
        shared, book, links = (z.read(f"xl/{n}").decode() for n in (
            "sharedStrings.xml", "workbook.xml", "_rels/workbook.xml.rels"))
        strings = [html.unescape("".join(re.findall(r"<t(?: [^>]*)?>([^<]*)</t>", item)))
                   for item in re.findall(r"<si>(.*?)</si>", shared, re.S)]
        target = {re.search(r'\bId="([^"]+)"', link)[1]: re.search(r'Target="([^"]+)"', link)[1]
                  for link in re.findall(r"<Relationship [^>]*>", links)}
        found = {}
        for name, link in re.findall(r'<sheet [^>]*?name="([^"]+)"[^>]*?r:id="([^"]+)"', book):
            if only not in (None, name):
                continue
            rows = found.setdefault(name, {})
            for column, row, attributes, body in re.findall(
                    r'<c r="([A-Z]+)(\d+)"([^>]*?)(?:/>|>(.*?)</c>)', z.read(f"xl/{target[link]}").decode(), re.S):
                value = re.search(r"<v>([^<]*)</v>", body)
                if value:
                    rows.setdefault(row, {})[column] = strings[int(value[1])] if 't="s"' in attributes else value[1]
    return found


def monthly_rows():
    """(sheet prefix, label, 20 months, 3 row numbers) of every monthly row in the table."""
    for d in TABLE["destinations"]:
        for kind, prefix in KINDS.items():
            yield prefix, d["destination"], d[kind], d["rows"][kind]
    for part, prefix in (("clinker_made", "T4"), ("shipped_from", "T1A")):
        for d in TABLE[part]:
            yield prefix, d["district"], d["months"], d["rows"]
    nation = TABLE["nation"]
    for name, prefix, label in (
        *((kind, prefix, "Total shipments") for kind, prefix in KINDS.items()),
        ("clinker_made", "T4", "Grand total"), ("shipped_from_us_plants", "T1A", "U.S. total"),
        ("shipped_from_import_terminals", "T1A", "Imports"),
    ):
        yield prefix, label, nation[name], nation["rows"][name]


class Rebuild(unittest.TestCase):
    def test_the_table_is_what_the_archived_workbook_gives_byte_for_byte(self):
        self.assertEqual(mt.encode(mt.build()), mt.TABLE.read_bytes())


class Trace(unittest.TestCase):
    """Every cell is in the row that it names, by a second reader."""

    def test_monthly_cells(self):
        cells = withheld = 0
        for prefix, label, months, rows in monthly_rows():
            self.assertEqual((len(months), len(rows)), (20, 3))
            for page, (at, count, _) in enumerate(PAGES, 1):
                row = workbook()[f"{prefix}P{page}"][rows[page - 1]]
                self.assertTrue(row["A"].startswith(label), (row["A"], label))
                for k in range(count):
                    shown, cell = months[at + k], row["BCDEFGHI"[k]]
                    cells += 1
                    if shown is None:
                        self.assertEqual(cell, "W", (prefix, page, label))
                        withheld += 1
                    else:
                        self.assertLessEqual(abs(Decimal(cell) - int(shown)), Decimal("0.5"), (prefix, page, label))
        self.assertEqual((cells, withheld), (20 * (59 * 3 + 19 + 19 + 6), 20))

    def test_no_row_of_a_page_is_left_out(self):
        used = {}
        for prefix, _, _, rows in monthly_rows():
            for page, n in enumerate(rows, 1):
                used.setdefault(f"{prefix}P{page}", set()).add(n)
        for name, kept in used.items():
            months = {n for n, row in workbook()[name].items() if int(n) > 4 and "B" in row}
            left = {workbook()[name][n]["A"].rstrip("e, 23") for n in months - kept}
            # The sums within a table are left out: a district subtotal, and the grand total of table 1a.
            self.assertLessEqual(left, {"District subtotal", "Grand total"}, name)

    def test_import_cells(self):
        sheets, imports = workbook(), TABLE["imports"]
        year = sheets["T5P4"]
        for d in imports["by_customs_district"]:
            row = year[d["row"]]
            self.assertTrue(row["A"].startswith(d["customs_district"]))
            self.assertEqual((row["B"], row["C"]), (d["month"], d["ytd"]))
        for c in imports["by_country"]:
            row = year[c["row"]]
            self.assertTrue(row["D"].startswith(c["country"]))
            self.assertEqual((row["E"], row["F"]), (c["ytd"]["t"], c["ytd"]["usd"]))
        # Each nonzero cell of the three pages of districts by countries, and no other.
        pages = {}
        for name in ("T5P1", "T5P2", "T5P3"):
            heads = {k: re.sub(r"\d$", "", v) for k, v in sheets[name]["3"].items() if k != "A"}
            for n, row in sheets[name].items():
                if int(n) > 3 and "B" in row and not row["A"].startswith(("Quantity", "Value")):
                    for k, country in heads.items():
                        if row[k] != "0":
                            place = re.sub(r"(?<=[A-Z]{2})\d$", "", row["A"])
                            pages[place, country.replace("UAE", "United Arab Emirates")] = row[k]
        self.assertEqual(pages, {(d["customs_district"], country): tons
                                 for d in imports["by_customs_district"] for country, tons in d["from"].items()})
        self.assertGreater(len(pages), 40)

    def test_clinker_import_cells(self):
        sheet, clinker = workbook()["T7"], TABLE["clinker_imports"]
        for d in clinker["by_customs_district"]:
            self.assertTrue(sheet[d["row"]]["A"].startswith(d["customs_district"]))
            self.assertEqual((sheet[d["row"]]["D"], sheet[d["row"]]["E"]), (d["month"], d["ytd"]))
        for c in clinker["by_country"]:
            row = sheet[c["row"]]
            self.assertEqual((row["F"], row["G"], row["H"]), (c["country"], c["ytd"]["t"], c["ytd"]["usd"]))

    def test_the_four_cells_that_are_no_whole_number_are_named(self):
        fractions = [(name, f"{k}{n}", v) for name in workbook() for n, row in workbook()[name].items()
                     for k, v in row.items() if name[:3] in ("T1A", "T2A", "T2B", "T2C", "T4P")
                     and int(n) > 4 and re.fullmatch(r"\d+\.\d+", v)]
        named = [(r["sheet"], r["cell"], r["stored"]) for r in TABLE["rounded"]]
        self.assertEqual(len(named), 4)
        self.assertLessEqual(set(named), set(fractions))
        # What the workbook holds with a fraction and the table does not name is a sum, which the table does not use.
        for name, cell, _ in set(fractions) - set(named):
            head, label = workbook()[name]["4"][cell[0]], workbook()[name][cell[1:]]["A"]
            self.assertTrue(head in ("Year–to–date", "January–December") or label.startswith("District subtotal"),
                            (name, cell))


class FromOutside(unittest.TestCase):
    """Figures in the workbook that the table does not use."""

    def test_the_months_add_up_to_the_workbooks_totals_for_the_year(self):
        for prefix, label, months, rows in monthly_rows():
            if None in months:
                continue
            for page, (_, count, total) in enumerate(PAGES, 1):
                if total:
                    printed = Decimal(workbook()[f"{prefix}P{page}"][rows[page - 1]]["BCDEFGHIJ"[count]])
                    ours = sum(map(int, months[12:] if page == 1 else months[:12]))
                    # USGS rounds its estimate for southern Texas, and with it the national sum, to three digits.
                    slack = 2000 if (prefix, label) in (("T2A", "Texas, southern"), ("T2A", "Total shipments")) else 10
                    self.assertLessEqual(abs(printed - ours), slack, (prefix, page, label))

    def test_august_is_table_3s_august(self):
        names = {d["destination"]: d for d in TABLE["destinations"]}
        checked = 0
        for n, row in workbook()["T3"].items():
            label = re.sub(r"\d$", "", row.get("A", "")).strip()
            if label in names or label == "Total":
                d = names.get(label, TABLE["nation"])
                for column, month in (("F", "2025-08"), ("H", "2026-08")):
                    at = TABLE["months"].index(month)
                    tons = int(d["portland"][at]) + int(d["blended"][at])
                    self.assertLessEqual(abs(Decimal(row[column]) * 1000 - tons), 501, (label, month))
                    checked += 1
        self.assertEqual(checked, 2 * 60)

    def test_the_parts_add_up_to_the_nation(self):
        nation = TABLE["nation"]
        for at in range(20):
            for kind in KINDS:
                parts = sum(int(d[kind][at]) for d in TABLE["destinations"])
                self.assertLessEqual(abs(parts - int(nation[kind][at])), 500, (kind, at))
            shipped = int(nation["shipped_from_us_plants"][at]) + int(nation["shipped_from_import_terminals"][at])
            self.assertLessEqual(abs(shipped - int(nation["cement"][at])), 5, at)
            made = sum(int(d["months"][at]) for d in TABLE["clinker_made"] if d["months"][at])
            self.assertLessEqual(abs(made - int(nation["clinker_made"][at])), 5, at)


class WhatItSays(unittest.TestCase):
    def test_a_state_is_the_sum_of_its_parts(self):
        self.assertEqual(len(STATES), 52)
        for code, parts in (("TX", ["Texas, northern", "Texas, southern"]), ("OH", ["Ohio"]),
                            ("CA", ["California, northern", "California, southern"]), ("DC", ["District of Columbia"]),
                            ("NY", ["New York, eastern", "New York, metropolitan", "New York, western"]),
                            ("IL", ["Illinois, excluding Chicago", "Illinois, metropolitan Chicago"]),
                            ("PA", ["Pennsylvania, eastern", "Pennsylvania, western"])):
            rows = [d for d in TABLE["destinations"] if d["state"] == code]
            self.assertEqual([d["destination"] for d in rows], parts)
            for at in range(20):
                self.assertEqual(int(STATES[code]["cement"][at]),
                                 sum(int(d[k][at]) for d in rows for k in ("portland", "blended")))
        self.assertEqual([d["destination"] for d in TABLE["destinations"] if d["state"] is None],
                         ["Foreign countries"])

    def test_the_change_compares_the_same_eight_months(self):
        for s in (*STATES.values(), TABLE["nation"]):
            now, before = sum(map(int, s["cement"][12:])), sum(map(int, s["cement"][:8]))
            self.assertEqual((int(s["ytd"]), int(s["ytd_a_year_before"])), (now, before))
            self.assertLessEqual(abs(Decimal(s["change_pct"]) - Decimal(100 * (now - before)) / before),
                                 Decimal("0.05"))
        self.assertEqual((STATES["TX"]["ytd"], TABLE["nation"]["change_pct"]), ("12498589", "4.3"))

    def test_estimates_are_marked_where_usgs_marks_them(self):
        marked = {(kind, d["destination"]) for d in TABLE["destinations"] for kind in d["estimated"]}
        raised = {(kind, d["destination"]) for d in TABLE["destinations"] for kind, prefix in KINDS.items()
                  if any(re.fullmatch(re.escape(d["destination"]) + "e.*",
                                      workbook()[f"{prefix}P{page}"][d["rows"][kind][page - 1]]["A"])
                         for page in (1, 2, 3))}
        self.assertEqual(marked, raised)
        self.assertEqual(STATES["FL"]["estimated"], ["blended", "masonry", "portland"])
        self.assertEqual(STATES["OH"]["estimated"], [])

    def test_puerto_ricos_clinker_is_withheld_and_not_zero(self):
        withheld = {d["district"]: d["months"] for d in TABLE["clinker_made"] if None in d["months"]}
        self.assertEqual(withheld, {"Puerto Rico": [None] * 20})

    def test_import_values_are_dollars_by_tons(self):
        imports = TABLE["imports"]
        for w in (imports["month"], imports["ytd"], *(c["ytd"] for c in imports["by_country"]),
                  *(c["month"] for c in imports["by_country"]), TABLE["clinker_imports"]["ytd"]):
            if w["t"] == "0":
                self.assertIsNone(w["usd_per_t"])
            else:
                self.assertLessEqual(abs(Decimal(w["usd_per_t"]) * int(w["t"]) - int(w["usd"])),
                                     Decimal("0.00501") * int(w["t"]))
        turkey = next(c for c in imports["by_country"] if c["country"] == "Turkey")
        self.assertEqual((turkey["ytd"]["t"], turkey["ytd"]["usd_per_t"]), ("5468142", "79.36"))

    def test_the_contacts_in_the_workbook_are_not_in_the_table(self):
        self.assertNotRegex(mt.TABLE.read_text(encoding="utf-8"), r"@|[Tt]elephone|\(\d{3}\) ?\d{3}")


class PlantedMistakes(unittest.TestCase):
    """FX-SNAP-01, and a workbook that contradicts itself."""

    def spoiled(self, sheet, change):
        """Build from a copy of the workbook in which `change` has rewritten the XML of one sheet."""
        with zipfile.ZipFile(mt.WORKBOOK) as z:
            parts = {i.filename: z.read(i) for i in z.infolist()}
        part = mt.Book(mt.WORKBOOK, mt.DIGEST).parts[sheet]
        before = parts[part].decode()
        after = change(before)
        self.assertNotEqual(before, after)
        parts[part] = after.encode()
        with tempfile.TemporaryDirectory(prefix="fconc-market-") as folder:
            path = Path(folder) / "spoiled.xlsx"
            with zipfile.ZipFile(path, "w") as z:
                for name, data in parts.items():
                    z.writestr(name, data)
            with mock.patch.object(mt, "DIGEST", mt.pt.sha256(path)):
                return mt.build(path)

    def swap(self, a, b):
        """Exchange the contents of two cells of a sheet."""
        def change(xml):
            cell = {k: re.search(rf'<c r="{k}"([^>]*)>(.*?)</c>', xml, re.S) for k in (a, b)}
            for here, there in ((a, b), (b, a)):
                old, new = cell[here][0], cell[there]
                self.assertEqual(xml.count(old), 1)
                xml = xml.replace(old, f'<c r="{here}"{new[1]}>{new[2]}</c>')
            return xml
        return change

    @staticmethod
    def put(cell, value):
        """Write a text or a number into a cell."""
        kind = "" if re.fullmatch(r"[0-9.]+", value) else ' t="str"'

        def change(xml):
            return re.sub(rf'<c r="{cell}"[^>]*>.*?</c>', f'<c r="{cell}"{kind}><v>{value}</v></c>', xml, flags=re.S)
        return change

    def row_of(self, sheet, label):
        return next(n for n, row in workbook()[sheet].items() if row.get("A", "").startswith(label))

    def test_months_that_change_places_are_refused_and_never_read_by_position(self):
        with self.assertRaisesRegex(mt.Refusal, "T2AP1, row 4: the headings are"):
            self.spoiled("T2AP1", self.swap("C4", "D4"))

    def test_a_page_of_another_year_or_with_a_renamed_heading_is_refused(self):
        for sheet, cell, value in (("T2BP2", "B3", "2024"), ("T4P1", "A3", "Region"), ("T5P4", "B3", "July total")):
            with self.subTest(sheet), self.assertRaisesRegex(mt.Refusal, f"{sheet}, row 3: the headings are"):
                self.spoiled(sheet, self.put(cell, value))

    def test_a_place_that_nobody_knows_is_refused(self):
        rows = {page: self.row_of(f"T2AP{page}", "Ohio") for page in (1, 2, 3)}
        with self.assertRaisesRegex(mt.Refusal, "'Ohoi' is not on all three pages|do not list the same dest"):
            self.spoiled("T2AP1", self.put(f"A{rows[1]}", "Ohoi"))
        for name in ("Ohoi", "Ohio, upper", "Ohio and Ontario"):
            with self.subTest(name), self.assertRaisesRegex(mt.Refusal, "names a place this table does not know"):
                mt.places(name)

    def test_a_place_that_comes_twice_is_refused(self):
        with self.assertRaisesRegex(mt.Refusal, "'Ohio' comes twice"):
            self.spoiled("T2AP1", self.put(f"A{self.row_of('T2AP1', 'Oklahoma')}", "Ohio"))

    def test_a_withheld_cell_makes_its_state_unknown_and_not_smaller(self):
        table = self.spoiled("T2AP1", self.put(f"C{self.row_of('T2AP1', 'Texas, northern')}", "W"))
        texas = next(s for s in table["states"] if s["state"] == "TX")
        self.assertEqual([m for m, v in zip(table["months"], texas["cement"]) if v is None], ["2026-02"])
        self.assertEqual((texas["ytd"], texas["change_pct"]), (None, None))

    def test_a_cell_that_is_neither_a_number_nor_withheld_is_refused(self):
        ohio = self.row_of("T2CP3", "Ohio")
        for value in ("--", "-5", "1,234"):
            with self.subTest(value), self.assertRaisesRegex(mt.Refusal, f"T2CP3!B{ohio} is '{value}'"):
                self.spoiled("T2CP3", self.put(f"B{ohio}", value))

    def test_imports_that_do_not_add_up_are_refused(self):
        with self.assertRaisesRegex(mt.Refusal, "the districts give .* t from Turkey"):
            self.spoiled("T5P3", self.put(f"F{self.row_of('T5P3', 'Tampa')}", "12414"))
        with self.assertRaisesRegex(mt.Refusal, "the countries do not add up"):
            self.spoiled("T5P4", self.put("E5", "733511"))

    def test_another_file_and_a_missing_file_are_refused(self):
        with self.assertRaisesRegex(mt.Refusal, "is not the archived file"):
            mt.build(mt.TABLE)
        with self.assertRaisesRegex(mt.Refusal, "FCONC-REF-272: .*nowhere.xlsx is missing"):
            mt.build(mt.WORKBOOK.with_name("nowhere.xlsx"))


if __name__ == "__main__":
    unittest.main()
