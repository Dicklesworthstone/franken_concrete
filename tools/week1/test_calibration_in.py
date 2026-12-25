"""Tests for the files of `fconc forecast calibration` and for the settled tapes. Run with python3 -I; no network."""

import json
import sys
import unittest
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "crates/fconc-ledger/reference")]
import calibration  # noqa: E402
import calibration_in as c  # noqa: E402
import lane_report  # noqa: E402

settle = lane_report.settle


class Cells(unittest.TestCase):
    def test_a_case_by_hand(self):
        # Quantiles 1, 2, 4 and an outcome of 2: errors 1, 0 and -2 cost 0.1, 0 and 0.2.
        case = c.case([1, 2, 4], [3, 3, 3], 2)
        self.assertEqual(case, {"under": [False, False, True], "up_to": [False, True, True], "width": 3,
                                "loss": Fraction(3, 10), "baseline_loss": Fraction(15, 10)})
        cell = c.cell([case, c.case([1, 2, 4], [3, 3, 3], 5)])  # an outcome of 5 costs 0.4 + 1.5 + 0.9
        self.assertEqual(cell, {"of": "2", "under": ["0", "0", "1"], "up_to": ["0", "1", "1"], "width": "6.000000",
                                "loss": "3.100000", "baseline_loss": "4.500000"})
        with self.assertRaises(ValueError):
            c.case([2, 1, 4], [3, 3, 3], 2)

    def test_only_periods_that_do_not_overlap_are_kept(self):
        def period(issued, resolved):
            return {"issued_us": str(issued), "resolved_us": resolved and str(resolved)}
        rows = [period(0, 10), period(9, 11), period(10, 20), period(30, None), period(40, 50)]
        self.assertEqual(c.apart(rows), [rows[0], rows[2], rows[3]])


class SettledTape(unittest.TestCase):
    """The ready-mix lane: October 2026 is settled; later months join as they come in."""

    @classmethod
    def setUpClass(cls):
        cls.data = lane_report.report("rl-con-07-rmx")
        cls.settled = settle.read_log(settle.FORECASTS / "settlements/rl-con-07-rmx.jsonl")

    def test_october_2026(self):
        first = self.data["periods"][0]
        rows = [row for key, row in self.settled.items() if key[1] == "2026-10"]
        self.assertEqual({row["status"] for row in rows}, {"Resolved"})
        cell = first["cells"]["all"]
        self.assertEqual((cell["of"], cell["under"], cell["up_to"]), ("3", ["0", "0", "2"], ["0", "0", "2"]))
        for key, score in (("loss", "candidate_score"), ("baseline_loss", "baseline_score")):
            self.assertAlmostEqual(float(cell[key]), float(sum(settle.fraction(row[score]) for row in rows)), 6)
        self.assertLess(int(first["issued_us"]), int(first["resolved_us"]))

    def test_the_report_reads_it(self):
        found = calibration.report(json.loads(c.encode(self.data)))
        self.assertEqual(found["whole"]["periods"] + found["whole"]["open"], len(self.data["periods"]))
        if found["whole"]["periods"] < 20:
            self.assertNotEqual(found["verdict"], "Calibrated")

    def test_missed_outcomes_stay_in_the_count(self):
        """The producer prices of November 2026 were never captured in time."""
        rows = settle.read_log(settle.FORECASTS / "settlements/rl-con-03.jsonl")
        self.assertEqual({row["status"] for row in rows.values() if row["target_period"] == "2026-11"}, {"Missed"})
        data = lane_report.report("rl-con-03")
        judged = sum(int(cell["of"]) for period in data["periods"] for cell in period["cells"].values())
        self.assertGreaterEqual(int(data["support"]["forecast"]), judged + 6)

    def test_another_registration_is_noticed(self):
        rows = settle.witness.tape_rows(settle.FORECASTS / "rl-con-07-rmx.jsonl")
        key, row = next((key, row) for key, row in rows.items()
                        if row["registration"]["target_period"] == "2026-10"
                        and row["registration"]["learning_protocol"] == settle.PROTOCOLS["RL-CON-07"][0])
        with self.assertRaisesRegex(ValueError, "another registration"):
            lane_report.report("rl-con-07-rmx", rows={**rows, key: {**row, "sha256": "0" * 64}})


if __name__ == "__main__":
    unittest.main()
