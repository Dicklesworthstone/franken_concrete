#!/usr/bin/env python3
"""heat_moves.py: one input at a time, the kept rows against the model, and what must not pass (plan §44.23)."""

import copy
import importlib.util
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import heat_moves as hm

KEPT = json.loads(hm.KEPT.read_text(encoding="utf-8"))
CASE = json.loads((hm.WORKER / "cases/austin-column-8.json").read_text(encoding="utf-8"))
GIVEN = next(i for i in CASE["inputs"] if i["name"] == hm.INPUTS)


def leaves(value, path=()):
    """Every number and word of a case by its path; a series of numbers is one leaf."""
    if isinstance(value, (dict, list, tuple)):
        pairs = value.items() if isinstance(value, dict) else enumerate(value)
        return {k: v for key, one in pairs for k, v in leaves(one, (*path, key)).items()}
    return {path: value}


class Inputs(unittest.TestCase):
    def test_each_change_touches_its_own_input_and_nothing_else(self):
        before = leaves([CASE, GIVEN, hm.SUN])
        places = {"pounds of cement and fly ash": 2, "width and depth": 2 + 2 * len(CASE["measured"]["sensors"])}
        seen = set()
        for what in hm.WHAT:
            after = leaves(hm.changed(CASE, GIVEN, what, 1))
            self.assertEqual(before.keys(), after.keys())
            touched = frozenset(k for k in before if before[k] != after[k])
            self.assertEqual(len(touched), places.get(what, 1), what)
            self.assertNotIn(touched, seen)
            seen.add(touched)
        self.assertEqual(before, leaves([CASE, GIVEN, hm.SUN]), "the case itself stays as it was")

    def test_a_tenth_up_and_down_and_five_degrees(self):
        for sign, heat, placed in ((1, 493462.2, 69.0), (-1, 403741.8, 59.0)):
            given = hm.changed(CASE, GIVEN, "heat of a pound of cement and fly ash", sign)[1]
            self.assertAlmostEqual(given["hu_j_kg"], heat)
            case = hm.changed(CASE, GIVEN, "temperature at placing", sign)[0]
            self.assertEqual(case["placed"]["temperature_f"], placed)
        with self.assertRaises(ValueError):
            hm.changed(CASE, GIVEN, "luck", 1)


class Kept(unittest.TestCase):
    def test_it_was_made_from_these_files_and_has_every_input(self):
        self.assertEqual(KEPT["made_from"], hm.digests())
        self.assertEqual(sorted(KEPT["columns"]), sorted(hm.COLUMNS))
        for rows in KEPT["columns"].values():
            self.assertEqual({r["input"] for r in rows}, set(hm.WHAT))
            size = [abs(float(r["centre_peak_f"][0])) for r in rows]
            self.assertEqual(size, sorted(size, reverse=True))

    @unittest.skipUnless(importlib.util.find_spec("numpy"), "needs numpy")
    def test_the_model_gives_these_rows_again(self):
        some = ("heat of a pound of cement and fly ash", "heat conductivity", "temperature at placing")
        found = hm.build(columns=("austin-column-8",), what=some, workers=1)
        rows = [r for r in KEPT["columns"]["austin-column-8"] if r["input"] in some]
        self.assertTrue(hm.same({"austin-column-8": rows}, found))

    def test_two_tenths_of_a_degree_are_another_result(self):
        other = copy.deepcopy(KEPT["columns"])
        row = other["austin-column-9"][0]
        row["centre_peak_f"][1] = hm.show(float(row["centre_peak_f"][1]) + 0.1)
        self.assertTrue(hm.same(KEPT["columns"], other), "the last digit may be rounded otherwise")
        row["centre_peak_f"][1] = hm.show(float(row["centre_peak_f"][1]) + 0.1)
        self.assertFalse(hm.same(KEPT["columns"], other))
        del other["austin-column-9"][0]
        self.assertFalse(hm.same(KEPT["columns"], other))
        self.assertEqual(hm.show(-0.04), "0.0")


if __name__ == "__main__":
    unittest.main()
