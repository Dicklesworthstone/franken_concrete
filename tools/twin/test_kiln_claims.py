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
        self.assertEqual((len(TABLE["kilns"]), TABLE["agree"]), (91, "91"))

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
        for path, value in ((("value", "ug"), "1"), (("year",), "2022"), (("place", "locator"), "row 1"),
                            (("assessment", "agrees"), False), (("disclosures",), []), (("author", "name"), "me")):
            changed = copy.deepcopy(first)
            at = changed
            for key in path[:-1]:
                at = at[key]
            at[path[-1]] = value
            seen.add(kc.claim_id(changed))
        self.assertEqual(len(seen), 7)

    def test_a_fraction_of_a_microgram_is_not_rounded_away(self):
        self.assertEqual(kc.micrograms("0.000000000001"), 1)
        with self.assertRaises(ValueError):
            kc.micrograms("0.0000000000005")


if __name__ == "__main__":
    unittest.main()
