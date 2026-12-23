#!/usr/bin/env python3
"""Tests of the trends table (GATE-SNAP-01 for BLS, the Census Bureau and Statistics Canada, FX-SNAP-01; plan §44.17).

Every cell is traced to its archived file through a second reader: test_market_table.py's for workbooks, and plain JSON.
The agencies' own figures that the table does not use are checks from outside. The planted mistakes go into copies of
the files, so that the tool's own code meets them.
"""

import copy
from decimal import Decimal
import importlib.util
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest import mock
import zipfile

HERE = Path(__file__).resolve().parent


def load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


tt, second = load("trends_table"), load("test_market_table")
TABLE = json.loads(tt.TABLE.read_text(encoding="utf-8"))
ARCHIVE = tt.ROOT / "archive/first-print"
SPENDING = {(r["owner"], r["kind"]): r for r in TABLE["construction"]["rows"]}


def plain(name):
    return json.loads(tt.FILES[name].read_text(encoding="utf-8"))


class Rebuild(unittest.TestCase):
    def test_the_table_is_what_the_archived_files_give_byte_for_byte(self):
        self.assertEqual(tt.encode(tt.build()), tt.TABLE.read_bytes())

    def test_the_sources_are_the_archives_own_records(self):
        manifest = [json.loads(line) for line in (ARCHIVE / "MANIFEST.jsonl").read_text(encoding="utf-8").splitlines()]
        for name, source in TABLE["sources"].items():
            path = str(tt.FILES[name].relative_to(tt.ROOT))
            [record] = [r for r in manifest if r.get("path") == path]
            self.assertEqual([record[k] for k in ("sha256", "captured_at", "url")],
                             [source[k] for k in ("sha256", "captured_at", "url")], name)


class Prices(unittest.TestCase):
    def test_every_index_is_in_the_answer_of_bls(self):
        months, seen = TABLE["prices"]["months"], 0
        said = {s["seriesID"]: s["data"] for s in plain("BLS-01..08")["Results"]["series"]}
        self.assertEqual(set(said) - {r["series_id"] for r in TABLE["prices"]["rows"]}, {"WPU1321"})
        for row in TABLE["prices"]["rows"]:
            self.assertEqual(len(row["index"]), len(months))
            for point in said[row["series_id"]]:
                at = months.index(f"{point['year']}-{point['period'][1:]}")
                self.assertEqual(row["index"][at], point["value"])
                self.assertEqual(months[at] in row["preliminary"], "Preliminary" in str(point["footnotes"]))
                seen += 1
        self.assertEqual((seen, months[0], months[-1]), (8 * 35, "2024-01", "2026-11"))

    def test_the_detailed_report_agrees_but_for_the_months_named_as_revised(self):
        page = second.workbook(tt.FILES["BLS-REPORT"], "Table 9")["Table 9"]
        report = {"WPU13" + row["D"]: row for row in page.values() if row.get("C") == "13" and "D" in row}
        for row in TABLE["prices"]["rows"]:
            theirs, months = report[row["series_id"]], TABLE["prices"]["months"]
            self.assertEqual((row["title"], row["base"]),
                             (theirs["B"].strip(), "June 1989 = 100" if theirs.get("E") else "1982 = 100"))
            revised = [m for m, c in zip(("2026-06", "2026-07", "2026-08", "2026-09", "2026-10"), "FGHIJ")
                       if abs(Decimal(theirs[c]) - Decimal(row["index"][months.index(m)])) > Decimal("1e-9")]
            self.assertEqual(row["revised_since_october"], revised, row["series_id"])

    def test_an_earlier_answer_of_bls_has_the_same_final_months(self):
        [path] = (ARCHIVE / "2026-11-30/BLS-01..08_14").glob("*.json")
        early = {s["seriesID"]: {f"{p['year']}-{p['period'][1:]}": p for p in s["data"]}
                 for s in json.loads(path.read_text(encoding="utf-8"))["Results"]["series"]}
        same = 0
        for row in TABLE["prices"]["rows"]:
            for month, index in zip(TABLE["prices"]["months"], row["index"]):
                point = early[row["series_id"]].get(month)
                if point and "Preliminary" not in str(point["footnotes"]):
                    self.assertEqual(point["value"], index, (row["series_id"], month))
                    same += 1
        self.assertEqual(same, 8 * 30)

    def test_a_change_compares_november_with_november(self):
        ready_mix = next(r for r in TABLE["prices"]["rows"] if r["series_id"] == "WPU1333")
        self.assertEqual((ready_mix["index"][-13], ready_mix["index"][-1]), ("383.902", "397.341"))
        self.assertEqual((TABLE["prices"]["months"][-13], ready_mix["change_pct"]), ("2025-11", "3.5"))


class Construction(unittest.TestCase):
    def test_every_cell_is_in_the_row_it_names(self):
        rate, month, spread = (second.workbook(tt.FILES["CEN-08"])[f"Table{n}"] for n in (1, 2, 3))
        for (_, kind), row in SPENDING.items():
            a, b, c = (page[str(n)] for page, n in zip((rate, month, spread), row["rows"]))
            for page in (a, b, c):
                self.assertTrue(kind == "Total" or page["A"].strip().startswith(kind), (page["A"], kind))
            self.assertEqual(row["annual_rate"], [a[k] for k in "GFEDCB"])
            self.assertEqual(row["month"] + [row["ytd"], row["ytd_a_year_before"]], [b[k] for k in "GFEDCBHI"])
            self.assertEqual(Decimal(row["change_pct"]), round(Decimal(b["J"]), 1), "the bureau's own percentage")
            self.assertEqual(row["error_pct"] and Decimal(row["error_pct"]),
                             None if c["B"] == "NA" else round(Decimal(c["B"]), 1))
        used = {str(row["rows"][1]) for row in SPENDING.values()}
        self.assertEqual({n for n, cells in month.items() if int(n) > 5 and "B" in cells}, used)
        self.assertEqual(len(used), 50)

    def test_owners_and_kinds_add_up_to_the_totals(self):
        def figures(owner, kind):
            row = SPENDING[owner, kind]
            return [int(n) for n in (*row["month"], row["ytd"], row["ytd_a_year_before"], *row["annual_rate"])]

        def off(total, parts):
            return max(abs(t - sum(p)) for t, p in zip(total, zip(*parts)))

        for owner in ("all", "private", "public"):
            parts = [figures(owner, kind) for kind in ("Residential", "Nonresidential")]
            self.assertLessEqual(off(figures(owner, "Total"), parts), 1, owner)
        for kind in ("Total", "Residential", "Nonresidential", "Highway and street", "Power", "Office"):
            parts = [figures(owner, kind) for owner in ("private", "public") if (owner, kind) in SPENDING]
            if len(parts) == 2:
                self.assertLessEqual(off(figures("all", kind), parts), 1, kind)
        kinds = [k for o, k in SPENDING if o == "all" and k not in ("Total", "Residential", "Nonresidential")]
        self.assertEqual(len(kinds), 16)
        self.assertLessEqual(off(figures("all", "Nonresidential"), [figures("all", k) for k in kinds]), 8)


class Canada(unittest.TestCase):
    def test_every_month_is_in_the_answer_of_statistics_canada(self):
        said = {str(i["object"]["vectorId"]): i["object"] for n in ("CA-01", "CA-02", "CA-10") for i in plain(n)}
        shown = {"canada_sales": "sales", "canada_rail": "tons"}
        withheld = numbers = 0
        for part, key in shown.items():
            months = TABLE[part]["months"]
            for row in TABLE[part]["rows"]:
                points = said.pop(row["vector"])["vectorDataPoint"]
                self.assertEqual([p["refPer"] for p in points], [m + "-01" for m in months])
                for at, p in enumerate(points):
                    value = row[key][at]
                    self.assertEqual(value and int(value), p["value"] if p["value"] is None else int(p["value"]))
                    if part == "canada_sales":
                        letter = row["quality"][at]
                        self.assertEqual(value is None, letter in ("x", "F"))
                        self.assertEqual(letter == "x", p["securityLevelCode"] == 1)
                        self.assertTrue(letter == "x" or ord(letter) - ord("A") + 3 == p["statusCode"])
                    withheld += value is None
                    numbers += value is not None
        self.assertEqual((numbers, withheld), (202 + 108, 86))
        # What is left out has no month at all.
        self.assertEqual(sorted(said), ["803590", "806350", "806810"])
        self.assertTrue(all(p["value"] is None for o in said.values() for p in o["vectorDataPoint"]))

    def test_the_two_divisions_add_up_to_canada(self):
        canada, east, west = ([int(t) for t in row["tons"]] for row in TABLE["canada_rail"]["rows"])
        self.assertEqual(canada, [a + b for a, b in zip(east, west)])

    def test_ontarios_products_stay_within_their_group(self):
        rows = {r["product"]: r["sales"] for r in TABLE["canada_sales"]["rows"] if r["place"] == "Ontario"}
        group, cement, ready_mix = (rows[k] for k in (tt.ALL, tt.CEMENT, tt.READY_MIX))
        known = [(int(g), int(c) + int(r)) for g, c, r in zip(group, cement, ready_mix) if None not in (g, c, r)]
        self.assertEqual(len(known), 5)
        self.assertTrue(all(whole >= part for whole, part in known))


class Planted(unittest.TestCase):
    """FX-SNAP-01 and its relatives: each mistake is refused by the tool's own code."""

    def refused(self, why, part, **files):
        with tempfile.TemporaryDirectory() as folder:
            paths, sources = dict(tt.FILES), copy.deepcopy(tt.SOURCES)
            for name, write in files.items():
                name = {"bls": "BLS-01..08", "census": "CEN-08", "canada": "CA-02", "rail": "CA-10"}[name]
                paths[name] = Path(folder) / "planted"
                write(tt.FILES[name], paths[name])
                if paths[name].exists():
                    sources[name]["sha256"] = tt.pt.sha256(paths[name])
            with mock.patch.multiple(tt, FILES=paths, SOURCES=sources), self.assertRaisesRegex(tt.Refusal, why):
                part()

    @staticmethod
    def changed(edit):
        def write(old, new):
            said = json.loads(old.read_text(encoding="utf-8"))
            edit(said)
            new.write_text(json.dumps(said), encoding="utf-8")
        return write

    @staticmethod
    def renamed(old_text, new_text):
        def write(old, new):
            with zipfile.ZipFile(old) as a, zipfile.ZipFile(new, "w") as b:
                for item in a.namelist():
                    data = a.read(item)
                    if item == "xl/sharedStrings.xml":
                        if data.count(old_text) == 0:
                            raise AssertionError(old_text)
                        data = data.replace(old_text, new_text)
                    b.writestr(item, data)
        return write

    def test_a_missing_and_an_altered_file(self):
        self.refused("272", tt.prices, bls=lambda old, new: None)
        self.refused("272", tt.construction, census=lambda old, new: None)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "copy.json"
            path.write_bytes(tt.FILES["CA-10"].read_bytes() + b"\n")
            with (mock.patch.dict(tt.FILES, {"CA-10": path}),
                  self.assertRaisesRegex(tt.Refusal, "not the archived file")):
                tt.build()

    def test_prices(self):
        def series(said, at=0):
            return said["Results"]["series"][at]["data"]
        self.refused("once each", tt.prices, bls=self.changed(lambda s: series(s).pop(3)))
        self.refused("once each", tt.prices, bls=self.changed(lambda s: series(s).append(series(s)[0])))
        self.refused("three decimals", tt.prices, bls=self.changed(lambda s: series(s)[5].update(value="-")))
        self.refused("answer holds", tt.prices, bls=self.changed(lambda s: s["Results"]["series"].pop(2)))
        self.refused("REQUEST_NOT", tt.prices, bls=self.changed(lambda s: s.update(status="REQUEST_NOT_PROCESSED")))
        self.refused("175", tt.prices, bls=lambda old, new: new.write_bytes(
            old.read_bytes().replace(b'"value":', b'"value":"1.000","value":', 1)))

    def test_construction(self):
        self.refused("other headings", tt.construction, census=self.renamed(b"Jul\r\n2026", b"May\r\n2026"))
        self.refused("out of place", tt.construction, census=self.renamed(b"Religious", b"Lodging"))
        self.refused("out of place", tt.construction,
                     census=self.renamed(b"Total Public Construction", b"All Public Construction"))
        page = tt.book("CEN-08").rows("Table2")
        heads = {k: v[0] for k, v in page[5].items()}
        self.assertEqual(len(tt.spending(page, "Table 2.", heads)), 50)
        with self.assertRaisesRegex(tt.Refusal, "lacks an owner"):
            tt.spending({n: cells for n, cells in page.items() if n < 48}, "Table 2.", heads)

    def test_canada(self):
        def point(said, at, **fields):
            said[0]["object"]["vectorDataPoint"][at].update(fields)

        def rail(said):
            return tt.vectors("CA-10", tt.RAIL, 0)

        def sales():
            return tt.vectors("CA-02", tt.SALES["CA-02"], 3)
        # Months 9 to 11 of Quebec's cement are withheld: a number there, and a letter where there is no number.
        self.refused("symbol 'x'", sales, canada=self.changed(lambda s: point(s, 8, value=0)))
        self.refused("symbol 'B'", sales, canada=self.changed(lambda s: point(s, 0, value=None, statusCode=4)))
        self.refused("symbol None", sales, canada=self.changed(lambda s: point(s, 0, statusCode=2)))
        self.refused("symbol 'C'", sales, canada=self.changed(lambda s: point(s, 0, statusCode=5, scalarFactorCode=6)))
        self.refused("36 months", sales,
                     canada=self.changed(lambda s: s[0]["object"]["vectorDataPoint"].pop()))
        self.refused("not the series", sales,
                     canada=self.changed(lambda s: s[0]["object"].update(coordinate="6.1.1.182.0.0.0.0.0.0")))
        self.refused("lacks vectors", sales, canada=self.changed(lambda s: s.pop()))
        self.refused("not the series", lambda: rail(None), rail=self.changed(lambda s: s.append(s[0])))


if __name__ == "__main__":
    unittest.main()
