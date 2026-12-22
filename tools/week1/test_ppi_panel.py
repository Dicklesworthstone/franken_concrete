"""PPI tape to FMT-FORECAST-REPLAY-1 regressions."""

from copy import deepcopy
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ppi_panel
import preledger


class PanelTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        path = preledger.ROOT / "archive/forecasts/rl-con-03.jsonl"
        verified = preledger.read_tape(path, preledger.load_snapshot)
        cls.november = [row for (period, _, _), row in verified.items() if period == "2026-11"]

    def test_archive_preserves_exact_identity_order_and_denominator(self):
        # Supply the rows backwards so a positional pairing swaps candidates and baselines.
        panel = ppi_panel.build_panel(reversed(self.november), {})
        self.assertEqual(panel["expected_series"], list(preledger.SERIES))
        self.assertEqual(panel["expected_periods"], ["2026-11"])
        self.assertEqual(len(panel["pairs"]), 6)
        self.assertTrue(all(pair["resolution"] is None for pair in panel["pairs"]))
        for series, pair in zip(preledger.SERIES, panel["pairs"]):
            for role, protocol in [("candidate", preledger.EMPIRICAL), ("baseline", preledger.SEASONAL)]:
                original = next(row for row in self.november
                                if preledger.key(row) == ("2026-11", protocol, series))
                mapped = pair[role]
                self.assertEqual(mapped["protocol"], protocol)
                self.assertEqual(mapped["target"]["series"], series)
                self.assertEqual(mapped["registration_sha256"], original["sha256"])
                self.assertEqual(mapped["build_sha256"], original["registration"]["build_sha256"])
                self.assertEqual(mapped["quantiles"], original["registration"]["quantiles"])
        reg = panel["pairs"][0]["candidate"]
        self.assertEqual(reg["input_available_at_us"], "1795999805323986")
        self.assertEqual(reg["recorded_at_us"], "1796061676651251")
        self.assertEqual(reg["information_cutoff_us"], "1797168600000000")
        self.assertEqual(int(reg["horizon_us"]) + int(reg["recorded_at_us"]), 1797341400000000)

    def test_project_only_replay_fields_from_resolution(self):
        observation = {"status": "Resolved", "snapshot_sha256": "b" * 64, "published_at_us": "1797341400000000",
                       "captured_at_us": "1797341410000000", "outcome": "-0.000000000001",
                       "previous_index": "300.001", "index": "300.0009999997"}
        panel = ppi_panel.build_panel(self.november, {
            preledger.SERIES[0]: observation, preledger.SERIES[1]: {"status": "Unresolved", "reason": "Missing"},
        })
        first = panel["pairs"][0]
        self.assertEqual(first["resolution"], {
            "target": first["candidate"]["target"], "vintage_kind": "FirstPrint",
            **{k: observation[k] for k in ("snapshot_sha256", "published_at_us", "captured_at_us", "outcome")},
        })
        self.assertTrue(all(p["resolution"] is None for p in panel["pairs"][1:]))

    def test_invalid_pairing_and_tampering_refuse(self):
        for invalid in ([], self.november[:-1], self.november + self.november[:1]):
            with self.assertRaisesRegex(ValueError, "incomplete|duplicate"):
                ppi_panel.build_panel(invalid, {})
        changed = deepcopy(self.november)
        changed[0]["registration"]["quantiles"][0]["value"] = "-0.3"
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            ppi_panel.build_panel(changed, {})
        with self.assertRaisesRegex(ValueError, "outside"):
            ppi_panel.build_panel(self.november, {"wrong": {"status": "Unresolved"}})
        with self.assertRaisesRegex(ValueError, "unknown resolution"):
            ppi_panel.build_panel(self.november, {preledger.SERIES[0]: {"status": "Revised"}})

    def test_never_mix_batches_or_score_late_registrations(self):
        for field, value, error in [
            ("input_snapshot_sha256", "a" * 64, "single RL-CON-03 "),
            ("recorded_at", "2026-12-13T13:30:00.000000Z", "strictly before"),
        ]:
            changed = deepcopy(self.november)
            for row in changed if field == "recorded_at" else changed[-1:]:
                row["registration"][field] = value
                row["sha256"] = preledger.sha(preledger.canonical(row["registration"]))
            with self.assertRaisesRegex(ValueError, error):
                ppi_panel.build_panel(changed, {})


if __name__ == "__main__":
    unittest.main()
