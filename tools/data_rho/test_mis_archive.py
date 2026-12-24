"""The archive of USGS cement surveys against USGS's own totals and files, and the replay against the lanes' own tape.

Run with python3 -I; no test touches the network or the object store.
"""

import importlib.util
import json
import math
import unittest
from collections import Counter
from pathlib import Path

spec = importlib.util.spec_from_file_location("mis_replay", Path(__file__).with_name("mis_replay.py"))
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)
a, ROOT = r.arc, r.ROOT


def tables(book, month):
    notes = []
    return {table: a.read_table(book, table, a.index(month), notes) for table in a.TABLES}, notes


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lines = [json.loads(line) for line in a.VINTAGES.read_text().splitlines()]
        cls.archive = r.Archive()

    def test_the_rows_of_every_report_add_up_to_its_printed_totals(self):
        """A row misread, dropped or put in the wrong month would break a sum: 258 reports, three tables, 24 months."""
        seen, off = Counter(), []
        for at, issue in self.archive.issues.items():
            for table, whole in (("1A", "U.S. total"), ("2A", "Total shipments"), ("2B", "Total shipments")):
                apart = {"U.S. total", "Total shipments", "Foreign imports", "Imports", "Grand total"}
                apart |= {"Foreign countries"} if table == "1A" else set()
                parts = [cells for label, cells in issue[table].items() if label not in apart]
                for month, total in issue[table][whole].items():
                    texts = [cells[month] for cells in parts if month in cells]
                    if not all(text.isdigit() for text in (total, *texts)):
                        seen[f"{table} withheld or marked"] += 1
                        continue
                    seen[table] += 1
                    gap = sum(map(int, texts)) - int(total)
                    if abs(gap) > len(texts):  # each row is rounded to a ton
                        off.append((at, table, abs(gap) / int(total)))
        self.assertEqual((seen["1A"], seen["2A"], seen["2B"]), (4350, 4753, 4754))
        self.assertIn(f"on {sum((seen['1A'], seen['2A'], seen['2B'])):,} sums", (ROOT / "README.md").read_text())
        # Until 2023 two of the 12,500 sums are off, by USGS's own misprints. From 2024 on Table 2A's total is the sum
        # of rounded rows, within 0.02%; two totals of the report for March 2024 miss by more.
        old = [row for row in off if row[0] < a.index("2024-01")]
        self.assertEqual([(a.name(at), table) for at, table, _ in old],
                         [("2013-09", "2B"), ("2018-08", "1A"), ("2022-10", "1A")])
        far = [(a.name(at), table) for at, table, share in off if at >= a.index("2024-01") and share > 0.0002]
        self.assertEqual(far, [("2024-03", "2A")] * 2)

    def test_a_report_of_each_layout_is_what_the_vintages_say_it_was(self):
        for month in ("2025-01", "2026-01"):
            raw = (ROOT / f"fixtures/usgs/mis-{month.replace('-', '')}-cemen.xlsx").read_bytes()
            book, notes = tables(a.mis.sheets(raw), month)
            self.assertEqual(notes, [])
            self.assertEqual(self.archive.issues[a.index(month)],
                             {table: {label: {at: text for at, text in cells.items() if text}
                                      for label, cells in rows.items()} for table, rows in book.items()})
        raw = (ROOT / "fixtures/usgs/mis-200601-cemen.xls").read_bytes()
        book, _ = tables(a.xls.sheets(raw), "2006-01")
        self.assertEqual(self.archive.issues[a.index("2006-01")],
                         {table: {label: {at: text for at, text in cells.items() if text}
                                  for label, cells in rows.items()} for table, rows in book.items()})
        self.assertEqual(a.saved_on(raw), "2006-03-30")

    def test_a_vintage_line_keeps_each_later_change(self):
        first = {"1A": {"Ohio": {24072: "5", 24073: "W"}}}
        then = {"1A": {"Ohio": {24072: "6", 24073: "W", 24074: "0"}}}
        gone = {"1A": {"Utah": {24075: "1"}}}
        lines = a.vintages([("2006-02", first), ("2006-03", then), ("2006-04", gone)])
        self.assertEqual(lines[0], {"table": "1A", "label": "Ohio", "cells": {
            "2006-01": [["2006-02", "5"], ["2006-03", "6"], ["2006-04", ""]],
            "2006-02": [["2006-02", "W"], ["2006-04", ""]], "2006-03": [["2006-03", "0"], ["2006-04", ""]]}})
        for month, issue in (("2006-02", first), ("2006-03", then), ("2006-04", gone)):
            self.assertEqual(a.as_issued(lines, month), issue)

    def test_a_cell_is_a_whole_number_or_its_mark(self):
        for text, want in (("161432", "161432"), ("149822.5099350", "149823"), ("568,832", "568832"), ("--", "0"),
                           ("W", "W"), ("(4)", "(4)"), ("41,68,069", "41,68,069"), (" 12 ", "12")):
            self.assertEqual(a.cell(text), want)

    def test_wrong_pages_are_refused(self):
        head = [["TABLE 1A"], ["", "", "2005"], ["District", "", "January", "", "March"]]
        body = ["Ohio", "", "1", "", "2"]
        with self.assertRaisesRegex(ValueError, "out of order"):
            a.read_table({"T1AP1": [*head, body]}, "1A", a.index("2006-01"), [])
        with self.assertRaisesRegex(ValueError, "numbers without months"):
            a.read_table({"T1AP1": [["Ohio", "1", "2"]]}, "1A", a.index("2006-01"), [])
        months = ["District", *[m for m in a.mis.MONTHS]]
        page = {"T1AP1": [["", "2005"], months, ["Ohio", *"123456789012"]]}
        with self.assertRaisesRegex(ValueError, "ends at 2005-12"):
            a.read_table(page, "1A", a.index("2006-01"), [])
        with self.assertRaisesRegex(ValueError, "not an OLE2 file"):
            a.xls.sheets(b"PK\x03\x04")


class Replay(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.archive = r.Archive()
        cls.files = r.build()

    def test_the_committed_files_are_what_the_archive_gives(self):
        for path, text in self.files.items():
            self.assertEqual(path.read_text(), text, "run mis_replay.py --write")

    def test_the_replay_makes_the_forecast_that_was_registered(self):
        """The October 2026 batch on the tape came from the August report, through the lane's own reader."""
        seen = 0
        for lane in r.REPLAYS:
            for line in (ROOT / f"archive/forecasts/{lane.lower()}.jsonl").read_text().splitlines():
                p = json.loads(line)["registration"]
                if (p["target_period"], p["learning_protocol"]) != ("2026-10", a.mis.EMPIRICAL):
                    continue
                report = a.index("2026-08")
                tag, label = p["series"].split(":", 1)
                name = f"{tag}:{a.SAME.get(label, label)}"
                path = [r.changes(self.archive.issues[report], lane, at)[name] for at in range(2026 * 12, report + 1)]
                for got, row in zip(r.quantiles(path), p["quantiles"]):
                    self.assertAlmostEqual(got, float(row["value"]), places=3)  # the tape used fractions of a ton
                seen += 1
        self.assertEqual(seen, 38 + 59)

    def test_only_reports_saved_before_the_cutoff_are_used(self):
        _, used = r.replay(self.archive, "RL-CON-02")
        self.assertTrue(all(self.archive.saved[report] < r.cutoff(target) for target, report in used.items()))
        self.assertTrue(all(1 <= target - report <= 3 and report % 12 >= 5 for target, report in used.items()))
        self.assertEqual({target % 12 + 1 for target in used} & {4, 5, 6}, set())
        # The report for December 2025 was saved on 7 April 2026: in time for February and March, not for January.
        self.assertEqual({a.name(t): a.name(used[t]) for t in used if t >= a.index("2026-01")},
                         {"2026-01": "2025-11", "2026-02": "2025-12", "2026-03": "2025-12"})

    def test_first_prints_and_loss_by_hand(self):
        first = self.archive.first("RL-CON-01")
        self.assertAlmostEqual(first[a.index("2026-08")]["T1a:Illinois"], math.log(130714 / 137116), places=12)
        self.assertIn("T1a:Illinois", first[a.index("2007-10")])  # it came out with November
        self.assertNotIn(a.index("2024-06"), first)
        self.assertAlmostEqual(r.loss((-0.1, 0.0, 0.1), 0.2), 0.1 * 0.3 + 0.5 * 0.2 + 0.9 * 0.1)
        self.assertAlmostEqual(r.loss((-0.1, 0.0, 0.1), -0.2), 0.9 * 0.1 + 0.5 * 0.2 + 0.1 * 0.3)

    def test_dependence_finds_what_was_planted(self):
        """200 seasons of 9 months, 30 series: a shared part with share rho and memory phi."""
        import random
        rng, cells, state = random.Random(5), {}, 0.0
        rho, phi = 0.3, 0.6
        for month in range(24000, 24000 + 200 * 12):
            state = phi * state + math.sqrt(1 - phi * phi) * rng.gauss(0, 1)
            if month % 12 in (3, 4, 5):
                continue
            cells[month] = {f"s{i}": (True, 0.0, math.sqrt(rho) * state + math.sqrt(1 - rho) * rng.gauss(0, 1), None)
                            for i in range(30)}
        got = r.dependence(cells)
        # The monthly mean of 30 series keeps 0.3 / (0.3 + 0.7 / 30) of the shared part's memory.
        self.assertAlmostEqual(got[0], rho, delta=0.05)
        self.assertAlmostEqual(got[1], phi * rho / (rho + (1 - rho) / 30), delta=0.06)
        self.assertTrue(got[2] > got[0] and got[3] > got[1] and got[4] == 30)

    def test_what_the_readme_says(self):
        lanes = {row["lane"]: row for row in json.loads(r.SUMMARY.read_text())["lanes"]}
        for lane, share, point, climate in (("RL-CON-01", "0.683", [11, 19], [0, 17]),
                                            ("RL-CON-02", "0.642", [3, 19], [0, 17])):
            row, past = lanes[lane], lanes[lane]["sealed_test_on_past_spans"]["against"]
            self.assertEqual(row["ranges"]["share"], share)
            self.assertEqual([past["point"]["passed"], past["point"]["spans"]], point)
            self.assertEqual([past["climate"]["passed"], past["climate"]["spans"]], climate)
        text = " ".join((ROOT / "README.md").read_text().split())
        lines = [json.loads(line) for line in a.VINTAGES.read_text().splitlines()]
        count = a.counted(lines, 258)
        self.assertEqual(count, "258 reports, 205 rows, 46154 monthly figures, 9347 of them changed by a later report")
        self.assertIn("258 reports with 46,154 monthly figures, of which later reports changed 9,347", text)
        [october] = [line["cells"]["2020-10"] for line in lines if (line["table"], line["label"]) == ("2A", "Wisconsin")]
        self.assertEqual(october, [["2020-10", "102160"], ["2020-11", "214443"]])
        self.assertIn("first came out as 102,160 tons, and a month later as 214,443", text)
        self.assertIn("better than that baseline in 11 of 19. Against a plain range of the last three years it does so in "
                      "none of 17", text)


if __name__ == "__main__":
    unittest.main()
