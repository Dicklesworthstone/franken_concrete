#!/usr/bin/env python3
"""Tests of the table of highway bids (GATE-SNAP-01 for Caltrans, FX-SNAP-01; plan §44.17).

A second reader, Python's HTML parser, reads the pages where they are on this machine, and must give the extract. The
table is computed again from the extract with decimals, where the builder uses exact fractions. The planted mistakes go
into copies of the pages and of the extract, so that the tool's own code meets them.
"""

import collections
import csv
from decimal import Decimal
from html.parser import HTMLParser
import importlib.util
import json
from pathlib import Path
import statistics
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("bids_table", HERE / "bids_table.py")
bt = importlib.util.module_from_spec(spec)
sys.modules["bids_table"] = bt
spec.loader.exec_module(bt)

TABLE = json.loads(bt.TABLE.read_text(encoding="utf-8"))
LISTED = json.loads((bt.EXTRACT / "pages.json").read_text(encoding="utf-8"))
with open(bt.EXTRACT / "rows.csv", newline="", encoding="utf-8") as opened:
    ROWS = list(csv.DictReader(opened))
YARD = Decimal("0.764554857984")


class Cells(HTMLParser):
    """The rows of a page's tables that link to a bid: the bid's number, then the text of each cell."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.rows, self.cells, self.number, self.inside = [], [], None, False

    def handle_starttag(self, tag, attrs):
        if tag == "tr":
            self.cells, self.number, self.inside = [], None, False
        elif tag == "td":
            self.cells.append("")
            self.inside = True
        elif tag == "a" and "details.php?Num=" in (dict(attrs).get("href") or ""):
            self.number = dict(attrs)["href"].split("Num=")[1].split("&")[0]

    def handle_endtag(self, tag):
        if tag == "td":
            self.inside = False
        elif tag == "tr" and self.number:
            self.rows.append([self.number, *(" ".join(cell.split()) for cell in self.cells)])
            self.number = None

    def handle_data(self, data):
        if self.inside:
            self.cells[-1] += data


def cubic_yards():
    """The rows that the table should hold, as (row, year, yards, dollars, price of a yard)."""
    for row in ROWS:
        price = Decimal(row["unit_price"].lstrip("$"))
        if row["unit"] in ("CY", "M3") and price:
            size = YARD if row["unit"] == "M3" else Decimal(1)
            yield (row, row["opened"][-4:], Decimal(row["quantity"]) / size, Decimal(row["total"].lstrip("$")),
                   price * size)


class Rebuild(unittest.TestCase):
    def test_the_table_is_what_the_extract_gives_byte_for_byte(self):
        self.assertEqual(bt.encode(bt.build()), bt.TABLE.read_bytes())

    def test_nothing_kept_holds_an_address(self):
        for path in (bt.TABLE, bt.EXTRACT / "rows.csv", bt.EXTRACT / "pages.json"):
            self.assertNotIn(b"@", path.read_bytes())

    @unittest.skipUnless(bt.PAGES.exists(), "the fetched pages are not on this machine")
    def test_a_second_reader_finds_the_same_rows_in_the_pages(self):
        kept = collections.defaultdict(list)
        for row in ROWS:
            kept[row["page"]].append([row[c] for c in bt.COLUMNS[1:]])
        for page in LISTED:
            reader = Cells()
            reader.feed((bt.PAGES / f"{page['page']}.html").read_text(encoding="utf-8"))
            # Cell 0 is a box to tick, and cell 6 a price that the site adjusts for inflation.
            theirs = [[number, *cells[1:6], *cells[7:]] for number, *cells in reader.rows]
            self.assertEqual(theirs, kept[page["page"]], page["page"])
            self.assertEqual(str(len(theirs)), page["rows"])


class Table(unittest.TestCase):
    def test_every_bid_is_counted_once(self):
        bids = list(cubic_yards())
        self.assertEqual((TABLE["bids"], len({row["number"] for row in ROWS})), (str(len(bids)), len(ROWS)))
        self.assertEqual(sum(map(int, TABLE["left_out"].values())) + len(bids), len(ROWS))
        for rows in (TABLE["groups"], TABLE["items"]):
            self.assertEqual(sum(int(r["bids"]) for r in rows), len(bids))
        for item in TABLE["items"]:
            self.assertEqual(sum(int(y["bids"]) for y in item["years"]), int(item["bids"]), item["code"])

    def test_every_year_of_every_item_computed_again(self):
        again = collections.defaultdict(list)
        for row, year, *numbers in cubic_yards():
            again[row["page"][:6], year].append(numbers)
        shown = {(item["code"], y["year"]): y for item in TABLE["items"] for y in item["years"]}
        self.assertEqual(set(shown), set(again))
        for key, bids in again.items():
            self.same(shown[key], bids, key)

    def test_every_group_and_size_computed_again(self):
        groups = {item["code"]: item["group"] for item in TABLE["items"]}
        years, sizes = collections.defaultdict(list), collections.defaultdict(list)
        for row, year, *numbers in cubic_yards():
            group = groups[row["page"][:6]]
            years[group, year].append(numbers)
            if int(year) >= 2022:
                band = sum(numbers[0] >= edge for edge in (10, 100, 1000))
                sizes[group, ("under 10", "10 to 100", "100 to 1,000", "1,000 and more")[band]].append(numbers)
        for rows, key, again in ((TABLE["groups"], "year", years), (TABLE["sizes"], "yd3_asked", sizes)):
            self.assertEqual({(r["group"], r[key]) for r in rows}, set(again))
            self.assertEqual(len(rows), len(again))
            for row in rows:
                self.same(row, again[row["group"], row[key]], (row["group"], row[key]))

    def same(self, shown, bids, where):
        yards, dollars = sum(b[0] for b in bids), sum(b[1] for b in bids)
        self.assertEqual(int(shown["bids"]), len(bids), where)
        self.assertLessEqual(abs(int(shown["yd3"]) - yards), Decimal("0.5000001"), where)
        self.assertLessEqual(abs(int(shown["dollars"]) - dollars), Decimal("0.5"), where)
        cent = Decimal("0.0050001")
        self.assertLessEqual(abs(Decimal(shown["dollars_per_yd3"]) - dollars / yards), cent, where)
        prices = sorted(b[2] for b in bids)
        self.assertLessEqual(abs(Decimal(shown["median"]) - statistics.median_low(prices)), cent, where)
        for name, share in (("low", 1), ("high", 3)):
            price = min(prices, key=lambda p: abs(p - Decimal(shown[name])))
            self.assertLessEqual(abs(price - Decimal(shown[name])), cent, where)
            # At least that share of the bids is no dearer, and no smaller part of the list would be enough.
            self.assertGreaterEqual(4 * sum(p <= price for p in prices), share * len(prices), where)
            self.assertLess(4 * sum(p < price for p in prices), share * len(prices), where)

    def test_the_recent_bids_are_all_there(self):
        again = collections.Counter()
        for row, year, yards, _, price in cubic_yards():
            if int(year) >= 2022:
                month, day, _ = row["opened"].split("-")
                again[row["page"][:6], f"{year}-{month}-{day}", row["district"], row["contract"],
                      round(yards, 2), round(price, 2)] += 1
        shown = collections.Counter((item["code"], date, district, contract, Decimal(yards), Decimal(price))
                                    for item in TABLE["items"]
                                    for date, district, contract, yards, price in item["recent"])
        self.assertEqual(shown, again)

    def test_a_wrong_unit_moves_the_average_but_not_the_median(self):
        [odd] = [r for r in ROWS if r["contract"] == "11-431644" and r["item"].startswith("731530")]
        self.assertEqual((odd["quantity"], odd["unit"], odd["unit_price"]), ("34674", "CY", "$14.00"))
        curbs = next(g for g in TABLE["groups"] if g["year"] == "2025" and g["group"].startswith("curbs"))
        without = (int(curbs["dollars"]) - 34_674 * 14) / (int(curbs["yd3"]) - 34_674)
        self.assertLess(float(curbs["dollars_per_yd3"]), 700)
        self.assertGreater(without, 1_100)
        self.assertGreater(float(curbs["median"]), 1_100)


PAGE = """<table><tr>{heads}</tr>
<tr class="odd" onmouseover="x()"><td></td><td>{item}</td><td>{unit}</td><td>07</td><td>{quantity}</td><td>$80.00</td>
<td>$99.00</td><td>{total}</td><td>{opened}</td><td>07-110274</td><td>{bid}</td><td>M</td>
<td><a href="details.php?Num=11552">more</a></td></tr></table>{more}
<p>PARAMETERS:
<input type="hidden" name="item" value="280001" />
Item = {asked}; District=All;
Year={years}; Convert=No; Bidders=Awarded Only
<p>TIMESTAMP: now"""
GOOD = {"heads": "".join(f"<th>{h}</th>" for h in bt.HEADINGS), "item": "280001 - CONCRETE BASE", "unit": "CY",
        "quantity": "10", "total": "$800.00", "opened": "01-28-1993", "bid": "1", "asked": "280001", "years": "All",
        "more": ""}


class Planted(unittest.TestCase):
    """FX-SNAP-01 and its relatives: each mistake is refused by the tool's own code."""

    @staticmethod
    def rows(name="280001_1993-2026", **changed):
        return bt.read_page(name, PAGE.format(**GOOD | changed))

    def test_a_page(self):
        self.assertEqual([len(row) for row in self.rows()], [len(bt.COLUMNS)])
        self.assertEqual(len(self.rows("280001_1993-1994", years="1993,1994")), 1)
        for why, changed in (
                ("cut off", {"more": bt.MOST + ". ONLY 500 ROWS SHOWN."}),
                ("another question", {"asked": "280000"}),
                ("another question", {"years": "1993,1994"}),
                ("other headings", {"heads": GOOD["heads"].replace("Unit Price", "Price")}),
                ("cells", {"unit": "CY</td><td>"}),
                ("rows read of 2", {"more": '<a href="details.php?Num=7">more</a>'})):
            with self.subTest(changed), self.assertRaisesRegex(bt.Refusal, why):
                self.rows(**changed)
        with self.assertRaisesRegex(bt.Refusal, "another question"):
            self.rows("280001_1993-1995", years="1993,1994")

    def folder(self, where, **changed):
        rows = self.rows(**changed)
        (where / "pages.json").write_text(json.dumps([{"page": "280001_1993-2026", "rows": "1"}]), encoding="utf-8")
        with open(where / "rows.csv", "w", newline="", encoding="utf-8") as f:
            csv.writer(f, lineterminator="\n").writerows([bt.COLUMNS, *rows])
        return where

    def test_a_row(self):
        with tempfile.TemporaryDirectory() as folder:
            where = Path(folder)
            bids, _, left_out = bt.read_rows(self.folder(where))
            self.assertEqual((len(bids), bids[0]["price"], sum(left_out.values())), (1, 80, 0))
            [bid], _, _ = bt.read_rows(self.folder(where, unit="M3"))
            self.assertAlmostEqual(float(bid["price"]), 80 * float(YARD), 9)
            for why, changed in (
                    ("is not", {"total": "$810.00"}),
                    ("no amount", {"total": "800"}),
                    ("out of place", {"opened": "01-28-1992"}),
                    ("out of place", {"bid": "2"}),
                    ("out of place", {"item": "280001 - ASPHALT BASE"}),
                    ("out of place", {"item": "280002 - CONCRETE BASE"})):
                with self.subTest(changed), self.assertRaisesRegex(bt.Refusal, why):
                    bt.read_rows(self.folder(where, **changed))
            self.folder(where)
            path = where / "rows.csv"
            text = path.read_text(encoding="utf-8")
            path.write_text(text + text.splitlines()[1] + "\n", encoding="utf-8")
            with self.assertRaisesRegex(bt.Refusal, "out of place"):
                bt.read_rows(where)
            path.write_text(text.splitlines()[0] + "\n", encoding="utf-8")
            with self.assertRaisesRegex(bt.Refusal, "every page"):
                bt.read_rows(where)

    def test_a_missing_year_and_an_altered_page(self):
        bt.whole_years(LISTED)
        split = next(n for n, page in enumerate(LISTED) if not page["page"].endswith("1993-2026"))
        for pages in (LISTED[:split] + LISTED[split + 1:], LISTED + [LISTED[split]],
                      [p for p in LISTED if not p["page"].startswith("401000")]):
            with self.assertRaisesRegex(bt.Refusal, "years"):
                bt.whole_years(pages)
        with tempfile.TemporaryDirectory() as folder:
            where = Path(folder)
            (where / "pages.json").write_text(json.dumps([{"page": "280001_1993-2026", "sha256": "0" * 64}]),
                                              encoding="utf-8")
            (where / "280001_1993-2026.html").write_text(PAGE.format(**GOOD), encoding="utf-8")
            with self.assertRaisesRegex(bt.Refusal, "not the page"):
                bt.extract(where)


if __name__ == "__main__":
    unittest.main()
