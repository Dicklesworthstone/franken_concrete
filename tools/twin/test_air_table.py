#!/usr/bin/env python3
"""Tests of the table of air inspections (GATE-SNAP-01 for ECHO, FX-SNAP-01; plan §44.17).

The extract is searched for again in EPA's whole file, where that is on this machine, by a pattern instead of the
tool's reader. The table is counted again from the extract. The planted mistakes go into copies of the extract, so
that the tool's own code meets them.
"""

import collections
import csv
from decimal import Decimal
import importlib.util
import json
from pathlib import Path
import re
import shutil
import sys
import tempfile
import unittest
from unittest import mock
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("air_table", HERE / "air_table.py")
at = importlib.util.module_from_spec(spec)
sys.modules["air_table"] = at
spec.loader.exec_module(at)

TABLE = json.loads(at.TABLE.read_text(encoding="utf-8"))
PLANTS = {plant["msha_id"]: plant for plant in TABLE["plants"]}
OWNER = {record["air_id"]: plant["msha_id"] for plant in TABLE["plants"] for record in plant["records"]}


def lines(part):
    """{line number: row} of one file of the extract, read as one CSV file once the line numbers are off."""
    text = (at.EXTRACT / f"{part}.csv").read_text(encoding="utf-8")
    numbers = re.findall(r"^(\d+)\t", text, re.M)
    rows = list(csv.DictReader(re.sub(r"^\d+\t", "", text, flags=re.M).splitlines()))
    if len(numbers) != len(rows):
        raise AssertionError(f"{part}: {len(numbers)} numbers for {len(rows)} rows")
    return dict(zip(numbers, rows))


def iso(text):
    return f"{text[6:]}-{text[:2]}-{text[3:5]}" if text else None


class Rebuild(unittest.TestCase):
    def test_the_table_is_what_the_extract_gives_byte_for_byte(self):
        self.assertEqual(at.encode(at.build()), at.TABLE.read_bytes())

    @unittest.skipUnless(at.ZIP.exists(), "EPA's file is not on this machine")
    def test_the_extract_holds_every_line_of_our_plants_in_the_whole_file(self):
        self.assertEqual(at.pt.sha256(at.ZIP), TABLE["sources"]["EPA-05"]["sha256"])
        ids = "|".join(map(re.escape, OWNER)).encode()
        cases = "|".join({re.escape(r["ENF_IDENTIFIER"]) for r in lines("actions").values()}).encode()
        starts = {part: rb'^"(?:%s)",.*$' % ids for part in at.PARTS}
        starts["evaluations"] = rb'^"(?:%s)",.*"FCE O[a-z]+-Site".*$' % ids
        starts["actions"] = rb'^"[^"]*","[^"]*","(?:%s)",.*$' % cases
        with zipfile.ZipFile(at.ZIP) as archive:
            for part, name in at.PARTS.items():
                kept = (at.EXTRACT / f"{part}.csv").read_bytes().splitlines()[1:]
                whole = archive.read(f"ICIS-AIR_{name}.csv")
                found = [line.rstrip(b"\r") for line in re.findall(starts[part], whole, re.M)]
                self.assertEqual(found, [line.split(b"\t", 1)[1] for line in kept], part)


class Links(unittest.TestCase):
    def test_each_record_belongs_to_one_plant_and_says_why(self):
        rows = {r["PGM_SYS_ID"]: r for r in lines("facilities").values()}
        self.assertEqual(set(OWNER), set(rows))
        self.assertEqual(sum(len(p["records"]) for p in TABLE["plants"]), len(OWNER))
        census = {p["msha_id"]: p for p in at.plants()}
        self.assertEqual(list(census), list(PLANTS))
        for air_id, r in rows.items():
            plant = census[OWNER[air_id]]
            [record] = [x for x in PLANTS[OWNER[air_id]]["records"] if x["air_id"] == air_id]
            linked = r["REGISTRY_ID"] in {link["registry_id"] for link in plant["epa"].values()}
            by_hand = air_id in at.BY_HAND
            self.assertEqual(record["linked_by"], "county and operator's name" if by_hand else "EPA registry id")
            self.assertTrue(by_hand or linked and "327310" in r["NAICS_CODES"], air_id)
            self.assertEqual((record["status"], record["violation_now"]),
                             (r["AIR_OPERATING_STATUS_DESC"], r["CURRENT_HPV"]))

    def test_the_plants_without_a_record_are_four_quarries_and_one_specialty_plant(self):
        census = {p["msha_id"]: p for p in at.plants()}
        without = [m for m, p in PLANTS.items() if not p["records"]]
        self.assertEqual([m for m in without if census[m]["shown_as"] != "quarry"], ["4405046"])
        self.assertEqual((len(without), TABLE["nation"]["plants_with_a_record"]), (5, "95"))
        for m in without:
            self.assertFalse(PLANTS[m]["tests"] or PLANTS[m]["violations"] or PLANTS[m]["actions"], m)


class Counted(unittest.TestCase):
    def test_every_stack_test_and_evaluation_counted_again(self):
        years, failed = collections.Counter(), collections.defaultdict(set)
        words = {"Pass": 1, "Fail": 2}
        for n, r in lines("tests").items():
            plant, column = OWNER[r["PGM_SYS_ID"]], words.get(r["AIR_STACK_TEST_STATUS_DESC"], 3)
            years[plant, r["ACTUAL_END_DATE"][-4:], column] += 1
            if column == 2:
                failed[plant].add((iso(r["ACTUAL_END_DATE"]), r["POLLUTANT_CODES"] or None, n))
        shown = {(m, row[0], column): int(row[column]) for m, p in PLANTS.items() for row in p["tests"]
                 for column in (1, 2, 3) if row[column] != "0"}
        self.assertEqual(shown, dict(years))
        for m, plant in PLANTS.items():
            self.assertEqual({tuple(row) for row in plant["failed_tests"]}, failed[m], m)
            for column, key in enumerate(("passed", "failed", "no_result"), 1):
                self.assertEqual(sum(int(row[column]) for row in plant["tests"]), int(plant["test_results"][key]))
        for row in TABLE["nation"]["stack_tests_by_year"]:
            self.assertEqual([int(x) for x in row[1:]],
                             [sum(n for (_, y, c), n in years.items() if (y, c) == (row[0], i)) for i in (1, 2, 3)])
        self.assertEqual(sum(map(int, TABLE["nation"]["stack_tests"].values())), len(lines("tests")))
        full = collections.defaultdict(list)
        for r in lines("evaluations").values():
            self.assertTrue(r["COMP_MONITOR_TYPE_DESC"].startswith("FCE O"))
            full[OWNER[r["PGM_SYS_ID"]]].append(iso(r["ACTUAL_END_DATE"]))
        for m, plant in PLANTS.items():
            self.assertEqual(plant["evaluations"], {"full": str(len(full[m])), "last": max(full[m], default=None)})

    def test_every_violation_is_there_once(self):
        shown = {row[-1]: (m, *row[:4]) for m, p in PLANTS.items() for row in p["violations"]}
        theirs = {}
        for n, r in lines("violations").items():
            urgent = r["ENF_RESPONSE_POLICY_CODE"] == "HPV"
            theirs[n] = (OWNER[r["PGM_SYS_ID"]],
                         iso(r["HPV_DAYZERO_DATE"] if urgent else r["EARLIEST_FRV_DETERM_DATE"]),
                         iso(r["HPV_RESOLVED_DATE"]), "high priority" if urgent else "other",
                         r["POLLUTANT_DESCS"] or None)
            self.assertTrue(urgent or not r["HPV_DAYZERO_DATE"], n)
        self.assertEqual(shown, theirs)
        for plant in PLANTS.values():
            urgent = [v for v in plant["violations"] if v[2] == "high priority"]
            self.assertEqual(plant["high_priority"],
                             {"all": str(len(urgent)), "open": str(len([v for v in urgent if not v[1]]))})

    def test_a_shared_penalty_is_counted_once(self):
        rows = lines("actions")
        shown = {row[-1]: (m, *row[:5]) for m, p in PLANTS.items() for row in p["actions"]}
        mine = {n: r for n, r in rows.items() if r["PGM_SYS_ID"] in OWNER}
        self.assertEqual(set(shown), set(mine))
        once, every = {}, Decimal(0)
        for n, r in mine.items():
            m, date, kind, case, penalty, sources = shown[n]
            self.assertEqual((m, date, kind, case), (OWNER[r["PGM_SYS_ID"]], iso(r["SETTLEMENT_ENTERED_DATE"]),
                                                     r["ENF_TYPE_DESC"], r["ENF_IDENTIFIER"]))
            self.assertEqual(Decimal(penalty or 0), Decimal(r["PENALTY_AMOUNT"] or 0))
            sharing = {x["PGM_SYS_ID"] for x in rows.values() if x["ENF_IDENTIFIER"] == case}
            self.assertEqual(int(sources), len(sharing))
            once[case, date, Decimal(penalty or 0)] = Decimal(penalty or 0)
            every += Decimal(penalty or 0)
        self.assertEqual(sum(once.values()), Decimal(TABLE["nation"]["penalties_usd"]))
        self.assertGreater(every, sum(once.values()) + 5_000_000)
        # One settlement of 2010 stands at three plants with its full sum each time.
        shared = [row for row in shown.values() if (row[3], row[1]) == ("05-2004-0806", "2010-03-18")]
        self.assertEqual([(row[4], row[5]) for row in shared], [("1460942.30", shared[0][5])] * 3)

    def test_the_rules_have_names(self):
        self.assertEqual({code for p in PLANTS.values() for code in p["rules"]}, set(TABLE["rules"]))
        self.assertIn("PORTLAND CEMENT", TABLE["rules"]["CAAMACTLLL"])


class Planted(unittest.TestCase):
    """FX-SNAP-01 and its relatives: each mistake is refused by the tool's own code."""

    def refused(self, why, part, old, new):
        with tempfile.TemporaryDirectory() as folder:
            where = Path(folder) / "extract"
            shutil.copytree(at.EXTRACT, where)
            path = where / f"{part}.csv"
            text = path.read_text(encoding="utf-8")
            changed = re.sub(old, new, text, count=1, flags=re.M)
            self.assertNotEqual(changed, text, old)
            path.write_text(changed, encoding="utf-8", newline="")
            with self.assertRaisesRegex((at.Refusal, KeyError, ValueError), why):
                at.build(where)

    def test_a_changed_extract(self):
        self.refused("twice", "tests", r"^(\d+\t.*\n)", r"\1\1")
        self.refused("no plant's record", "tests", r'^(\d+\t)"[^"]*"', r'\1"XX0000000000000000"')
        self.refused("no date", "tests", r'"(\d\d)/(\d\d)/(\d{4})"', r'"\3-\1-\2"')
        self.refused("Retest", "tests", '"Pass"', '"Retest"')
        self.refused("WPV", "violations", '"HPV"', '"WPV"')
        self.refused("no penalty", "actions", r',"(\d+)"$', r',"$\1"')
        self.refused("lacks", "facilities", r'^.*"MD0000002401300012".*\n', "")
        self.refused("not plant 1800017", "facilities", '"Carroll"', '"Frederick"')
        self.refused("not plant", "facilities", '"327310"', '"212312"')
        self.refused("there twice", "facilities", r"^(\d+\t.*\n)", r"\1\1")
        # A renamed heading is not read by its position.
        self.refused("ACTUAL_END_DATE", "tests", "ACTUAL_END_DATE", "END_DATE")

    def test_a_missing_and_an_altered_file(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "ICIS-AIR_downloads.zip"
            with mock.patch.object(at, "ZIP", path):
                with self.assertRaisesRegex(at.Refusal, "272"):
                    at.extract()
                path.write_bytes(b"PK")
                with self.assertRaisesRegex(at.Refusal, "not the archived file"):
                    at.extract()


if __name__ == "__main__":
    unittest.main()
