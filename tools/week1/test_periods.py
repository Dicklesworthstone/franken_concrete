"""The period of each archived file, read from the real files and from planted ones (GATE-DATA-02)."""
import contextlib
import json
import pathlib
import sys
import tempfile
import unittest
import zipfile
from unittest.mock import patch

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import periods


class Periods(unittest.TestCase):
    def setUp(self):
        self.stack = contextlib.ExitStack()
        self.addCleanup(self.stack.close)
        self.folder = pathlib.Path(self.stack.enter_context(tempfile.TemporaryDirectory()))

    def file(self, name, body):
        path = self.folder / name
        if isinstance(body, dict):
            with zipfile.ZipFile(path, "w") as archive:
                for part, text in body.items():
                    archive.writestr(part, text)
        else:
            path.write_text(body, encoding="utf-8")
        return path

    def read(self, source, name, body):
        return periods.READERS[source](source, name, self.file(name, body))[0]

    def test_the_table_follows_from_the_files(self):
        code, said = periods.run(write=False, everything=False)
        self.assertEqual(code, 0, said)
        lines = [json.loads(text) for text in (periods.ROOT / periods.OUT).read_text().splitlines()]
        self.assertGreater(len(lines), 20)
        # Only a page of links covers no period.
        self.assertEqual({line["source_id"] for line in lines if line["covers"] is None}, {"USGS-14"})

    def test_the_undated_answer_stands_in_the_dated_workbook(self):
        """EPA's API gives no date for its cement figures. The workbooks released on 2024-10-15 hold the same ones."""
        rows = {row["source_id"]: row for row in map(json.loads, periods.capture.MANIFEST.read_text().splitlines())}
        answer, released = rows["EPA-09"], rows["EPA-GHGRP-SUM"]
        self.assertIsNone(answer["last_modified"])
        self.assertEqual(released["refreshed_at"], "2024-10-15T14:42:16Z")
        if not (path := periods.at_hand(released)):
            self.skipTest("the workbooks are kept outside the repository")
        # Tonnes of each gas from the API; the workbook adds them as CO2, at the weights of the rule for 2023.
        weight = {"Carbon Dioxide": 1, "Methane": 25, "Nitrous Oxide": 298, "Biogenic Carbon dioxide": 0}
        tonnes = {}
        for entry in json.loads(periods.at_hand(answer).read_text(encoding="utf-8")):
            plant = str(entry["facility_id"])
            tonnes[plant] = tonnes.get(plant, 0) + weight[entry["ghg_name"]] * float(entry["ghg_quantity"])
        with zipfile.ZipFile(path) as archive:
            lines = periods.capture.mis.sheets(archive.read("ghgp_data_2023.xlsx"))["Direct Point Emitters"]
        head = next(n for n, line in enumerate(lines) if line and line[0] == "Facility Id")
        cement = lines[head].index("Cement Production")
        shown = {line[0]: float(line[cement]) for line in lines[head + 1:] if len(line) > cement and line[cement]}
        self.assertEqual(shown.keys(), tonnes.keys())
        self.assertGreater(sum(total > 0 for total in shown.values()), 80)
        for plant, total in shown.items():
            self.assertAlmostEqual(total, tonnes[plant], delta=0.01, msg=plant)

    def test_each_reader_takes_the_period_from_the_file(self):
        head = "MINE_ID|SUBUNIT_CD|CAL_YR|CAL_QTR|HOURS\n"
        quarters = {"MinesProdQuarterly.txt": head + '1|30|"2025"|"4"|7\n1|30|"2026"|"1"|7\n2|30|"2009"|"3"|7\n'}
        self.assertEqual(self.read("MSHA-02", "a.zip", quarters), "2009-Q3/2026-Q1")
        mines = {"Mines.txt": "MINE_ID|CURRENT_STATUS_DT\n1|12/31/2025\n2|01/02/2026\n3|11/30/1999\n"}
        self.assertEqual(self.read("MSHA-01", "b.zip", mines), "../2026-01-02")
        year = {"EIA923_Schedules_2_3_4_5_M_12_2025_Final.xlsx": "", "EIA923_Schedule_8_2025_Final.xlsx": ""}
        self.assertEqual(self.read("EIA-02", "c.zip", year), "2025")
        self.assertEqual(self.read("EIA-01", "d.zip", {"EIA923_Schedules_2_3_4_5_M_09_2026_18NOV2026.xlsx": ""}),
                         "2026-01/2026-09")
        page = "<h1>Monthly Construction Spending, October 2026</h1> compared with October 2025"
        self.assertEqual(self.read("CEN-08", "landing.html", page), "2026-10")
        self.assertEqual(self.read("CEN-ACS-BUILT", "acsdt5y2024-b25034.dat", ""), "2020/2024")
        for name in ("PublicUseWaybillSample2024.zip", "2024-STB-Waybill-Reference-Guide.pdf"):
            self.assertEqual(self.read("TRN-06", name, ""), "2024")
        rows = "date,rate_mile_trukload,price_per_ton\n2025-10-01T00:00:00.000,5.5,\n2024-04-02T00:00:00.000,4.0,9.1\n"
        self.assertEqual(self.read("AMS-TRUCK", "truck_rates.csv", rows), "2024-Q2/2025-Q4")
        self.assertEqual(self.read("AMS-BARGE", "barge_rates.csv", rows), "2024-04")
        self.assertEqual(self.read("AMS-TRUCK", "GTOR4thQtr2024.pdf", ""), "2024-Q4")
        years = {f"ghgp_data_{year}.xlsx": "" for year in (2010, 2012, 2011)} | {"ghgp_data_by_year_2012.xlsx": ""}
        self.assertEqual(self.read("EPA-GHGRP-SUM", "e.zip", years), "2010/2012")

    def test_only_the_two_date_columns_of_the_registry_count(self):
        def facilities(*rows):
            head = '"REGISTRY_ID","PRIMARY_NAME","CREATE_DATE","UPDATE_DATE","LATITUDE83"\n'
            return {"NATIONAL_FACILITY_FILE.CSV": head + "".join(rows)}

        plain = '"1","A","01-MAR-00","23-MAY-25","1"\n'
        fresh = '"2","B","30-NOV-26","","1"\n'  # never updated since it was entered
        trap = '"3","09-PTA-12","02-FEB-01","","1"\n"4","31-DEC-26","02-FEB-01","","1"\n'
        self.assertEqual(self.read("EPA-01", "a.zip", facilities(plain)), "../2025-05-23")
        self.assertEqual(self.read("EPA-01", "b.zip", facilities(plain, trap, fresh)), "../2026-11-30")
        self.assertEqual(self.read("EPA-01", "c.zip", facilities(plain, trap)), "../2025-05-23")
        # The file is read in blocks of 4 MiB; a date that a block cuts in two still counts.
        head = len(facilities()["NATIONAL_FACILITY_FILE.CSV"])
        row = '"5","' + "x" * 1000 + '","02-FEB-01","","1"\n'
        for into in range(0, len(fresh), 4):
            whole, left = divmod((1 << 22) - head - into, len(row))
            filler = row * (whole - 1) + row.replace("xx", "x" * (left + 2), 1)
            self.assertEqual((head + len(filler) + into) % (1 << 22), 0)
            self.assertEqual(self.read("EPA-01", "d.zip", facilities(filler, fresh, plain)), "../2026-11-30")

    def test_a_series_without_an_answer_has_no_period(self):
        point = {"year": "2026", "period": "M10", "footnotes": [{}]}
        series = [{"seriesID": "WPU1322", "data": [point, {**point, "period": "M09"}]}, {"seriesID": "X", "data": []}]
        self.assertEqual(self.read("BLS-01", "a.json", json.dumps({"Results": {"series": series}})),
                         {"WPU1322": "2026-10", "X": None})

    def test_a_file_that_is_not_understood_is_refused(self):
        for source, name, body in [
            ("CEN-08", "landing.html", "".join(f"Monthly Construction Spending, {m} 2026 " for m in ("May", "June"))),
            ("CEN-08", "landing.html", "Construction"),
            ("EPA-16", "a.zip", {"criteria_1.txt": "Data Set: 2023NEI\nData Set: 2020NEI\n"}),
            ("EPA-09", "a.json", '[{"reporting_year": 2023}, {"reporting_year": 2022}]'),
            ("CEN-15", "tl_roads.zip", {}),
            ("EPA-GHGRP-SUM", "c.zip", {"ghgp_data_2010.xlsx": "", "ghgp_data_2012.xlsx": ""}),
            ("EPA-01", "b.zip", {"NATIONAL_FACILITY_FILE.CSV": '"REGISTRY_ID","CREATE_DATE"\n'}),
        ]:
            with self.subTest(source=source, body=body), self.assertRaises(ValueError):
                self.read(source, name, body)

    def test_a_wrong_a_missing_and_an_extra_line_are_noticed(self):
        (self.folder / "archive/first-print").mkdir(parents=True)
        good = {"covers": "2024", "read_from": "the publisher's file name", "source_id": "CEN-GAZ"}
        rows = []
        for digest, name in (("a" * 64, "2024_Gaz_place_national.zip"), ("b" * 64, "2025_Gaz_place_national.zip")):
            self.file(name, {})
            rows.append({"schema": periods.capture.SCHEMA, "source_id": "CEN-GAZ", "sha256": digest, "path": name,
                         "store": "repo", "valid_period": None})
        manifest, losses = self.folder / "MANIFEST.jsonl", self.folder / "losses.jsonl"
        manifest.write_text("".join(json.dumps(row) + "\n" for row in rows))
        losses.write_text("")
        self.stack.enter_context(patch.object(periods, "ROOT", self.folder))
        self.stack.enter_context(patch.object(periods.capture, "MANIFEST", manifest))
        self.stack.enter_context(patch.object(periods.capture.objects, "LOSSES", losses))
        first, second = {**good, "sha256": "a" * 64}, {**good, "covers": "2025", "sha256": "b" * 64}
        table = self.folder / periods.OUT

        def check(*lines):
            table.write_text("".join(json.dumps(line, sort_keys=True) + "\n" for line in lines))
            code, said = periods.run(write=False, everything=False)
            return code, " ".join(said[:-2])

        self.assertEqual(check(first, second), (0, ""))
        for lines, named in [((first, {**second, "covers": "2024"}), "b" * 12), ((first,), "b" * 12),
                             ((first, second, {**good, "sha256": "c" * 64}), "c" * 12)]:
            code, said = check(*lines)
            self.assertEqual(code, 8)
            self.assertIn(named, said)
            self.assertNotIn("a" * 12, said)
        # A write adds the missing line, and leaves a table alone that has one too many.
        check(first)
        self.assertEqual(periods.run(write=True, everything=False)[0], 0)
        self.assertEqual([json.loads(text) for text in table.read_text().splitlines()], [first, second])
        # A file that is gone keeps the line that was read while it existed.
        (self.folder / "2025_Gaz_place_national.zip").unlink()
        self.assertEqual(check(first, second), (0, ""))
        self.assertEqual(check(first)[0], 8)


if __name__ == "__main__":
    unittest.main()
