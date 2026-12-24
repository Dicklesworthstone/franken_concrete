#!/usr/bin/env python3
"""The kiln claims against the archived files, and what must be noticed in them."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location("kiln_claims", Path(__file__).with_name("kiln_claims.py"))
kc = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(kc)
TABLE = json.loads(kc.OUT.read_text())


class KilnClaims(unittest.TestCase):
    def test_the_table_follows_from_the_archived_files(self):
        self.assertEqual(kc.OUT.read_bytes(), kc.encode(kc.build()))
        self.assertEqual((len(TABLE["kilns"]), TABLE["agree"], TABLE["misread"]["eps"]), (91, "91", "1/93"))

    def test_no_kiln_is_claimed_only_where_no_report_was_found(self):
        """The plant table in the other direction: who reported, and who is left."""
        table = json.loads((kc.ROOT / "archive/twin/plants.json").read_text())
        plants = {plant["msha_id"]: plant for plant in table["plants"]}
        none = TABLE["none_found"]
        without = {mine for mine, _ in none["plants"]}
        self.assertEqual((none["found"], none["usgs_plants"], none["q"]), ("91", "93", "91/93"))
        self.assertEqual(without, {mine for mine, plant in plants.items() if plant["co2_2023_t"] is None})
        self.assertEqual((len(plants), len(without), len({claim for _, claim in none["plants"]})), (100, 12, 12))
        # Cantera Espinosa's kiln stood cold and it said so. Zero tonnes is a report.
        self.assertEqual(plants["5400120"]["co2_2023_t"]["tonnes"], "0")
        self.assertNotIn("5400120", without)

    def test_a_report_that_no_plant_explains_stops_the_search(self):
        api = kc.captured()["EPA-09"]
        answers = {kiln["ghgrp_id"]: None for kiln in TABLE["kilns"]}
        self.assertEqual(kc.none_found(answers, api), TABLE["none_found"])
        with self.assertRaisesRegex(ValueError, "no plant is known"):
            kc.none_found({**answers, "9999999": None}, api)

    def test_a_field_that_a_claim_does_not_have_is_refused(self):
        with self.assertRaisesRegex(ValueError, "year"):
            kc.record(("Mine", "0000001"), "KilnCo2", {"ug": "1"}, "Observation", 0, [], year="2023")

    def test_the_lines_are_the_workbooks(self):
        """A second way into the workbook: its own row numbers, which the copied lines must carry."""
        periods = kc.module("tools/week1/periods.py")
        if not (path := periods.at_hand(kc.captured()["EPA-GHGRP-SUM"])):
            self.skipTest("the workbooks are kept outside the repository")
        import io
        import re
        import zipfile
        with zipfile.ZipFile(path) as outer, zipfile.ZipFile(io.BytesIO(outer.read(kc.BOOK))) as book:
            page = book.read("xl/worksheets/sheet1.xml").decode()
        for row, plant, tonnes in json.loads(kc.LINES.read_text())["cells"]:
            line = re.search(rf'<row r="{row}".*?</row>', page)[0]
            self.assertIn(f"<v>{plant}</v>", line)
            self.assertIn(f"<v>{tonnes}</v>", line)

    def test_any_change_gives_another_id(self):
        first = TABLE["first"][4]
        seen = {kc.claim_id(first)}
        for path, value in ((("value", "ug"), "1"), (("stamp", "valid_to_us"), "1"), (("stamp", "recorded_us"), "1"),
                            (("place", "locator"), "row 1"), (("assessment", "agrees"), False), (("disclosures",), []),
                            (("author", "name"), "me"), (("supports",), TABLE["forms"][0]["supports"]),
                            (("risk",), TABLE["first"][5]["risk"]), (("replaces",), kc.claim_id(first))):
            changed = copy.deepcopy(first)
            at = changed
            for key in path[:-1]:
                at = at[key]
            at[path[-1]] = value
            seen.add(kc.claim_id(changed))
        self.assertEqual(len(seen), 11)

    def test_a_fraction_of_a_microgram_is_not_rounded_away(self):
        self.assertEqual(kc.micrograms("0.000000000001"), 1)
        with self.assertRaises(ValueError):
            kc.micrograms("0.0000000000005")


if __name__ == "__main__":
    unittest.main()
