#!/usr/bin/env python3
"""heat_table.py on made-up series, its table against the kept solutions, and what it must refuse (plan §44.23)."""

import contextlib
from fractions import Fraction
import json
from pathlib import Path
import re
import shutil
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import heat_table as ht

TABLE = json.loads(ht.TABLE.read_text(encoding="utf-8"))
BY_ID = {c["id"]: c for c in TABLE["cases"]}


def solution(name):
    return json.loads((ht.KEPT / name).read_text(encoding="utf-8"))


def case(name):
    return json.loads((ht.WORKER / f"cases/{name}.json").read_text(encoding="utf-8"))


@contextlib.contextmanager
def a_copy():
    """The worker and its kept solutions in a folder of their own, where a test may spoil them."""
    with tempfile.TemporaryDirectory(prefix="fconc-heat-") as where:
        root = Path(where).resolve()
        for path in [*ht.of_the_worker(), ht.WORKER / "CONTRACT.md", *ht.KEPT.iterdir(),
                     ht.WORKER / "reference/section2d.py"]:
            to = root / path.relative_to(ht.ROOT)
            to.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, to)
        with mock.patch.multiple(ht, ROOT=root, WORKER=root / "workers/fsim", KEPT=root / "archive/twin/fsim"):
            yield root


def change(path, old, new):
    text = path.read_text(encoding="utf-8")
    if old not in text:
        raise AssertionError(f"{old!r} is not in {path}")
    path.write_text(text.replace(old, new, 1), encoding="utf-8")


class Arithmetic(unittest.TestCase):
    def test_a_half_is_rounded_away_from_zero_and_nothing_is_a_negative_zero(self):
        for value, places, want in ((0.25, 1, "0.3"), (-0.25, 1, "-0.3"), (-0.04, 1, "0.0"), (12.5, 0, "13"),
                                    (3.0, 2, "3.00"), (-81.96, 1, "-82.0")):
            self.assertEqual(ht.show(value, places), want)

    def test_a_series_that_is_two_too_warm(self):
        self.assertEqual(ht.error([72.0, 82.0, 92.0], [70.0, 80.0, 90.0]), (2.0, 2.0))
        rms, mean = ht.error([73.0, 76.0], [70.0, 80.0])
        self.assertAlmostEqual(rms, 12.5 ** 0.5)
        self.assertEqual(mean, -0.5)

    def test_at_the_reference_temperature_an_hour_counts_as_one(self):
        aged = ht.ages([ht.WARM_K] * 5, ht.WARM_K, 35959.0)
        for hour, age in enumerate(aged, 1):
            self.assertAlmostEqual(age, hour)
        # 60 C counts 5.113 fold: workers/fsim/src/hydration.rs has the same known answer.
        self.assertAlmostEqual(ht.ages([333.15], 333.15, 35959.0)[0], 5.113366506840605)

    def test_a_strength_between_two_tests_lies_on_the_logarithm_of_age(self):
        cylinders = [(24.0, 1000.0), (72.0, 2000.0), (168.0, 2500.0)]
        self.assertAlmostEqual(ht.age_of(1500, cylinders), (24 * 72) ** 0.5)
        self.assertEqual(ht.age_of(1000, cylinders), 24.0)
        for beyond in (900, 2600):
            with self.assertRaises(ht.Refusal):
                ht.age_of(beyond, cylinders)

    def test_the_hour_of_an_age_and_none_when_the_record_ends_before(self):
        self.assertEqual(ht.hour_of(3.0, [1.0, 2.0, 4.0]), 2.5)
        self.assertEqual(ht.hour_of(2.0, [1.0, 2.0, 4.0]), 2.0)
        self.assertIsNone(ht.hour_of(5.0, [1.0, 2.0, 4.0]))

    def test_the_widest_difference_compares_the_same_hour(self):
        warm = {"name": "C", "computed_f": ["70.0", "90.0", "95.0"], "measured_f": ["70.0", "99.5", "90.0"]}
        cold = {"name": "D", "computed_f": ["70.0", "80.0", "70.0"], "measured_f": ["72.0", "70.0", "60.0"]}
        self.assertEqual(ht.widest(warm, cold), {"warm": "C", "cold": "D", "computed_f": "25.0", "computed_hour": "3",
                                                 "measured_f": "30.0", "measured_hour": "3"})

    def test_a_stretch_of_shell_weighs_each_cell_by_its_share(self):
        # Cells of 2 m around 1, 3 and 5: the stretch from 1 to 5 has half of the first and third, all of the second.
        self.assertEqual(ht.over([1.0, 3.0, 5.0], [100.0, 200.0, 400.0], 1.0, 5.0), (100 + 2 * 200 + 400) / 4)
        self.assertEqual(ht.over([1.0, 3.0, 5.0], [100.0, 200.0, 400.0], 2.5, 3.5), 200.0)


class Table(unittest.TestCase):
    def test_it_is_what_the_solutions_give(self):
        self.assertEqual(ht.encode(ht.build()), ht.TABLE.read_bytes())

    def test_every_error_again_in_exact_arithmetic(self):
        compared = 0
        for name in ht.COLUMNS:
            solved, measured = solution(f"{name}.json")["sensors"], case(name)["measured"]["sensors"]
            self.assertEqual(len(solved), len(measured))
            for ours, theirs, row in zip(solved, measured, BY_ID[name]["thermometers"]):
                seen = [Fraction(f) for f in theirs["f"].split()]
                got = [Fraction(c) * 9 / 5 + 32 for c in ours["temperature_c"].split()[:len(seen)]]
                gaps = [a - b for a, b in zip(got, seen, strict=True)]
                mean, square = sum(gaps) / len(gaps), sum(g * g for g in gaps) / len(gaps)
                self.assertLess(abs(mean - Fraction(row["mean_error_f"])), Fraction("0.07"), row["name"])
                rms = Fraction(row["rms_error_f"])
                self.assertLess((rms - Fraction("0.07")) ** 2, square, row["name"])
                self.assertGreater((rms + Fraction("0.07")) ** 2, square, row["name"])
                self.assertEqual(len(row["computed_f"]), len(seen))
                compared += 1
        self.assertEqual(compared, 32)

    def test_the_centre_ran_ahead_of_the_corner_by_more_than_computed(self):
        for name, computed, measured in (("austin-column-8", "60.2", "80.7"), ("austin-column-9", "68.9", "89.1")):
            seen = {f"{s['name']} {s['corner']}": [Fraction(f) for f in s["f"].split()]
                    for s in case(name)["measured"]["sensors"]}
            most = max((c - o, other) for other in seen for c, o in zip(seen["C centre"], seen[other]))
            apart = BY_ID[name]["widest_difference"]
            self.assertEqual((most[1], Fraction(measured)), (apart["cold"], most[0]))
            self.assertEqual((apart["computed_f"], apart["measured_f"]), (computed, measured))

    def test_the_worker_has_the_same_strength_at_the_same_hour(self):
        """`reaches` is worked out here. The worker reads the strength at its own hours, with a program of its own."""
        compared = 0
        for name in ht.COLUMNS:
            for ours, row in zip(solution(f"{name}.json")["sensors"], BY_ID[name]["thermometers"], strict=True):
                strength = ht.numbers(ours["strength_psi"])
                for reach in row["reaches"]:
                    if reach["computed_hour"] is None:
                        continue
                    hour, psi = float(reach["computed_hour"]), float(reach["psi"])
                    before, after = strength[int(hour - 0.3) - 1], strength[int(hour + 0.3)]
                    self.assertGreater(after, psi, (name, row["name"], reach))
                    self.assertTrue(before is None or before < psi, (name, row["name"], reach))
                    compared += 1
        self.assertGreater(compared, 90)

    def test_the_kiln_text_has_the_blind_shell_to_a_degree(self):
        """KILN.md prints the numpy program's shell, without heat along the wall. FrankenSim's differs by less."""
        text = (ht.WORKER / "KILN.md").read_text(encoding="utf-8")
        printed = re.findall(r"^\| ([\d.]+) to ([\d.]+) \| (\d+) \| (\d+) \| (.\d+) \|$", text, re.M)
        rows = BY_ID["kiln-mugher"]["shell"]
        self.assertEqual(len(printed), len(rows))
        for (start, end, seen, got, off), row in zip(printed, rows):
            self.assertEqual((float(start), float(end)), (float(row["from_m"]), float(row["to_m"])))
            gap = float(row["computed_c"]) - float(row["measured_c"])
            for said, found in ((seen, row["measured_c"]), (got, row["computed_c"]), (off.replace("−", "-"), gap)):
                self.assertLessEqual(abs(float(said) - float(found)), 1.0, row)
        blind = BY_ID["kiln-mugher"]["far_off"]
        self.assertEqual((blind["shell_mean_c"], blind["shell_rms_c"]), ("-82.4", "86.1"))

    def test_a_fitted_lining_is_said_to_be_fitted(self):
        self.assertTrue(BY_ID["kiln-elizabeth"]["fitted_to_its_own_shell"])
        self.assertFalse(BY_ID["kiln-mugher"]["fitted_to_its_own_shell"])
        rows = BY_ID["kiln-elizabeth"]["shell"]
        self.assertEqual((len(rows), sum(r["counts"] for r in rows)), (60, 49))


class Refused(unittest.TestCase):
    def test_the_copy_alone_gives_the_same_table(self):
        with a_copy():
            self.assertEqual(ht.encode(ht.build()), ht.TABLE.read_bytes())

    def refuses(self, path, old, new, why):
        with a_copy() as root:
            change(root / path, old, new)
            with self.assertRaisesRegex(ht.Refusal, why):
                ht.build()

    def test_a_worker_that_has_changed_since_its_solutions(self):
        self.refuses("workers/fsim/src/section.rs", "0.88", "0.90", "did not make the solutions.*section.rs")
        self.refuses("workers/fsim/cases/austin-column-8.json", "cement", "Cement", "did not make the solutions")

    def test_a_model_that_has_changed_since_its_inputs_were_moved(self):
        self.refuses("workers/fsim/reference/section2d.py", "eps=0.88", "eps=0.90", "another workers.*section2d.py")

    def test_a_new_file_of_the_worker(self):
        with a_copy() as root:
            (root / "workers/fsim/src/other.rs").write_text("// one more\n", encoding="utf-8")
            with self.assertRaisesRegex(ht.Refusal, "other.rs"):
                ht.build()

    def test_a_solution_or_an_outcome_that_was_touched(self):
        kept = "archive/twin/fsim/"
        self.refuses(kept + "austin-column-9.json", "lost_to_air", "lost_to_sky", "not the file that was taken")
        self.refuses(kept + "tests.txt", "heat_in_is_heat_out ok", "heat_in_is_heat_out FAILED", "tests.txt")

    def test_a_contract_that_prints_another_error(self):
        contract = "workers/fsim/CONTRACT.md"
        self.refuses(contract, "| C centre | 18.0 | -16.9 |", "| C centre | 8.0 | -16.9 |",
                     "prints 8.0 for the rms error of austin-column-8, C centre")
        self.refuses(contract, "123.7 at 49 h", "123.7 at 29 h", "at 29 h, where the solution has none")
        self.refuses(contract, "| D9 south | 9.0", "| D8 south | 9.0", "no line for each thermometer")

    def test_heat_that_does_not_add_up(self):
        solved = solution("austin-column-8.json")
        solved["heat_kj"]["lost_to_air"] = "5605.8"
        contract = (ht.WORKER / "CONTRACT.md").read_text(encoding="utf-8")
        with self.assertRaisesRegex(ht.Refusal, "do not add up"):
            ht.column("austin-column-8", case("austin-column-8"), solved, contract)

    def test_a_job_whose_tests_did_not_all_run(self):
        with a_copy() as root, tempfile.TemporaryDirectory(prefix="fconc-job-") as job:
            job = Path(job)
            (job / "build.json").write_text('{"pins":{},"rustc":"rustc 1\\n","sha256":"0"}', encoding="utf-8")
            (job / "test.log").write_text("test one ... ok\n", encoding="utf-8")
            with mock.patch.object(ht.subprocess, "run") as git, self.assertRaisesRegex(ht.Refusal, "only 1 tests"):
                git.return_value.stdout = b"0" * 40
                ht.take(job, "HEAD", 0)
            self.assertTrue((root / "archive/twin/fsim/tests.txt").read_text(encoding="utf-8").count("\n") >= 30)


if __name__ == "__main__":
    unittest.main()
