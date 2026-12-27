#!/usr/bin/env python3
"""Tests of tools/twin/strength_extract.py: reading a state's weekly cylinder lists."""

import datetime
import importlib.util
from pathlib import Path
import re
import sys
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("strength_extract", HERE / "strength_extract.py")
x = importlib.util.module_from_spec(spec)
sys.modules["strength_extract"] = x
spec.loader.exec_module(x)

# One line of each layout, as pdftotext prints it.
OLDEST = " 4      R279     18B     4654   4000    7    8/9/2018 8/16/2018   18442"
OLD = "R272      28         D274     84055        6690     12.57      PASS       200561       3000       7/7/2020     8/4/2020"
NUMBERED = "1    112919    28    2-B    60510    4786.5   12.642   Cone & Shear   Pass   19581   3000   4/25/2019 5/23/2019"
KSI = " 2   111041   28   18ARK   194694   15493.3   12.566   Cone   Pass   19463   8.5   4/15/2019   5/13/2019"
NEW = "DB2001      28      354A     93582     7450    12.566   Pass   240094    3000   3/11/2024   4/8/2024   Cone & Shear"


class Lines(unittest.TestCase):
    def test_each_layout_gives_the_same_facts(self):
        day = datetime.date
        for line, expected in (
            (OLDEST, ("R279", 7.0, "18B", 4654, 4000, "18442", day(2018, 8, 9), day(2018, 8, 16))),
            (OLD, ("R272", 28.0, "D274", 6690, 3000, "200561", day(2020, 7, 7), day(2020, 8, 4))),
            (NUMBERED, ("112919", 28.0, "2-B", 4786, 3000, "19581", day(2019, 4, 25), day(2019, 5, 23))),
            (KSI, ("111041", 28.0, "18ARK", 15493, 8500, "19463", day(2019, 4, 15), day(2019, 5, 13))),
            (NEW, ("DB2001", 28.0, "354A", 7450, 3000, "240094", day(2024, 3, 11), day(2024, 4, 8))),
        ):
            c = x.cylinder(line)
            self.assertEqual(expected, tuple(c[k] for k in (
                "contract", "age", "label", "psi", "required", "mix", "made", "broken")))
            self.assertTrue(x.usable(c), line)

    def test_a_mix_of_words_or_of_nothing_is_read(self):
        self.assertEqual(x.cylinder(NEW.replace("240094", "BAG MIX"))["mix"], "BAG MIX")
        self.assertEqual(x.cylinder(NEW.replace("240094", "      "))["mix"], "")

    def test_a_strength_below_the_machines_range_keeps_its_number(self):
        c = x.cylinder("X259      30HR     31A      35909    < 2860   12.566   Fail   240054    3000   4/6/2024   4/7/2024   Cone")
        self.assertEqual((c["psi"], c["hours"]), (2860, True))
        self.assertFalse(x.usable(c))

    def test_what_does_not_agree_with_itself_is_left_out(self):
        for old, new in (("7450", "7600"), ("4/8/2024", "4/18/2024"), ("4/8/2024", "3/11/2024"), ("3/11/2024", "3/11/2023"),
                         (" 3000 ", " 000 "),
                         ("3/11/2024", "2/30/2024"), (" 28 ", " 28HR ")):
            self.assertFalse(x.usable(x.cylinder(NEW.replace(old, new))), new)
        # Broken on the Monday after, but printed as 28 days.
        self.assertTrue(x.usable(x.cylinder(NEW.replace("4/8/2024", "4/10/2024"))))

    def test_only_the_letter_of_the_cylinder_is_cut_off(self):
        for label, expected in (("354A", "354"), ("3-B", "3"), ("354", "354"), ("D274", "D274"), ("137L", "137L"),
                                ("1X", "1X"), ("A", "A")):
            self.assertEqual(x.sample(label), expected)

    def test_a_sample_goes_by_its_number_and_its_set(self):
        for label, expected in (("121E", "121"), ("121", "121"), ("9D-B", "9D"), ("9L-A", "9L"), ("3-B", "3"),
                                ("A", "A")):
            self.assertEqual(x.number(label), expected)

    def test_a_cylinder_divided_by_the_area_of_a_smaller_one_is_found(self):
        def broken(day, label, psi, area):
            return {"made": datetime.date(2022, 7, 5), "broken": datetime.date(2022, 7, 5) + datetime.timedelta(day),
                    "contract": "V176", "mix": "220889", "label": label, "psi": psi, "area": area}

        # As the lists print it: at 10 days 2.25 times what the sisters of 6 and 28 days make likely.
        sisters = [broken(6, "128B", 5390, 28.27), broken(28, "128", 7160, 28.27), broken(28, "128A", 6640, 28.27)]
        wrong = broken(10, "128D", 12390, 12.57)
        self.assertEqual(x.another_size([*sisters, wrong]), [wrong])
        # Two sizes that agree, a small old cylinder beside a large young one, and lists without an area: all are kept.
        self.assertEqual(x.another_size([*sisters, broken(28, "128C", 7450, 12.57)]), [])
        self.assertEqual(x.another_size([broken(1, "128B", 1500, 28.27), broken(28, "128", 6000, 12.57)]), [])
        self.assertEqual(x.another_size([broken(28, "128", 5000, None), broken(28, "128A", 11300, None)]), [])
        # Another sample does not count, whatever its number.
        self.assertEqual(x.another_size([{**c, "mix": "1"} for c in sisters] + [wrong]), [])

    def test_columns_on_pages_of_their_own_are_joined(self):
        cut = NEW.index("4/8/2024")
        left, right = NEW[:cut].rstrip(), NEW[cut:]
        text = "\f".join(["Contract Age\n" + left + "\n" + left.replace("354A", "354"), left.replace("354A", "355"),
                          "Tested Fracture\n" + right + "\n" + right, right])
        found, unread, dropped = x.read(text)
        self.assertEqual(([c["label"] for c in found], unread, dropped), (["354A", "354", "355"], 0, 0))
        # A list with whole lines stays as it is, also when its pages have the same length.
        self.assertEqual(len(x.read(NEW + "\f" + NEW)[0]), 2)

    def test_the_cylinders_of_a_sample_come_together_and_ages_stay_apart(self):
        lines = [NEW, NEW.replace("354A", "354").replace("93582     7450", "104489     8310"),
                 NEW.replace("354A", "354B").replace("4/8/2024", "3/18/2024").replace(" 28 ", "  7 ")]
        rows = x.samples([x.cylinder(line) for line in lines])
        self.assertEqual(rows, [["2024-03-11", "7", "3000", "240094", "DB2001", "354", "7450"],
                                ["2024-03-11", "28", "3000", "240094", "DB2001", "354", "7450 8310"]])


class Files(unittest.TestCase):
    def test_the_two_files_agree(self):
        samples, cylinders = x.agree()
        self.assertGreater(samples, 40_000)
        self.assertGreater(cylinders, 2 * samples * 0.9)

    def test_every_list_has_an_address_a_day_and_a_digest(self):
        rows = x.named()
        self.assertEqual(len({r["sha256"] for r in rows}), len(rows))
        for r in rows:
            self.assertRegex(r["sha256"], r"^[0-9a-f]{64}$")
            self.assertRegex(r["archived"], r"^20\d{12}$")
            self.assertRegex(r["url"], r"^https?://www\.tn\.gov(:80)?/content/dam/tn/tdot/")
        # Few printed lines are not understood, and few cylinders left out.
        total, unread, left = (sum(int(r[k]) for r in rows) for k in ("cylinders", "unread", "left_out"))
        self.assertLess(unread / total, 0.005)
        self.assertLess(left / total, 0.04)

    def test_no_list_names_a_person_or_an_address(self):
        text = x.TESTS.read_text(encoding="utf-8")
        self.assertIsNone(re.search(r"@|\b(mr|mrs|ms|dr)\b", text, re.I))


@unittest.skipUnless(all((x.RAW / r["list"]).exists() for r in x.named()), "the lists are not on this machine")
class Lists(unittest.TestCase):
    def test_the_lists_give_the_files(self):
        lists, tests = x.build()
        self.assertEqual(lists, x.LISTS.read_text(encoding="utf-8"))
        self.assertEqual(tests, x.TESTS.read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
