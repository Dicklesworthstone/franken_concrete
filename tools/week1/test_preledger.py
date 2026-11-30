"""Regression tests for the Week-1 capture-to-pre-ledger path. Run with python3 -I."""

import datetime as dt
import importlib.util
import json
from decimal import Decimal
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

script = Path(__file__).with_name("preledger.py")
spec = importlib.util.spec_from_file_location("preledger", script)
tape = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tape)
BLS = "0a0116c38db2c652148072e13e1cec611216647e76b3e5fe499eefcb277b91a6"
RELEASE = tape.instant("2026-12-15T13:30:00Z")  # scenario clock
RECORDED = tape.instant("2026-12-01T08:00:00Z")


class ForecastTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.path = Path(self.tmp.name) / "tape.jsonl"

    def record(self, **kwargs):
        return tape.append(self.path, BLS, "2026-11", RELEASE, lambda: RECORDED, **kwargs)

    def test_archive_oracle_and_replay(self):
        self.assertEqual(self.record(), 12)
        rows = tape.read_tape(self.path, tape.load_snapshot)
        self.assertEqual(set(k[2] for k in rows), set(tape.SERIES))
        golden = tape.registrations(BLS, "2026-11", RELEASE, RECORDED, "a" * 64, tape.load_snapshot)
        self.assertEqual(golden[0]["sha256"], "5c040ce6f2a641f5bb75dc13a3a33d2eff88542811b46ddb482ea9899eadd675")
        for protocol, expected in [
            (tape.EMPIRICAL, ["-0.005163264684", "-0.000342734179", "0.001928705975"]),
            (tape.SEASONAL, ["-0.005163264684"] * 3),
        ]:
            p = rows["2026-11", protocol, "WPU1322"]["registration"]
            self.assertEqual([q["value"] for q in p["quantiles"]], expected)
            self.assertEqual(p["information_cutoff"], "2026-12-13T13:30:00.000000Z")
            self.assertEqual(p["counted"], "Unwitnessed")
            self.assertIsNone(p["witness_token"])
            self.assertIsNone(p["size_receipt"])

    def test_exact_index_precision_model(self):
        # Positive indices beyond 2^53 with a known constant month-on-month log change.
        n = 9_007_199_254_740_993
        points = {i: Decimal(n * (2**i)) for i in range(13)}
        result = tape.predictions(13, points)
        self.assertEqual(result[tape.EMPIRICAL], ["0.69314718056"] * 3)
        self.assertEqual(result[tape.SEASONAL], result[tape.EMPIRICAL])

    def test_retry_conflict_and_failed_publish(self):
        self.record()
        original = self.path.read_bytes()
        self.assertEqual(tape.append(self.path, BLS, "2026-11", RELEASE, lambda: RELEASE), 0)
        self.assertEqual(self.path.read_bytes(), original)
        with self.assertRaisesRegex(tape.Refusal, "222"):
            tape.append(self.path, BLS, "2026-11", RELEASE + dt.timedelta(days=1), lambda: RECORDED)
        self.assertEqual(self.path.read_bytes(), original)
        other = self.path.with_name("other.jsonl")
        with patch.object(tape.os, "replace", side_effect=OSError("disk error")), self.assertRaises(OSError):
            tape.append(other, BLS, "2026-11", RELEASE, lambda: RECORDED)
        self.assertFalse(other.exists())

    def test_unavailable_snapshot_cutoff_and_one_step(self):
        captured, history = tape.load_snapshot(BLS)
        for recorded in (RELEASE - dt.timedelta(days=2), RELEASE):
            rows = tape.registrations(BLS, "2026-11", RELEASE, recorded, "a" * 64, tape.load_snapshot)
            self.assertTrue(all(r["registration"]["counted"] == "Late" for r in rows))
        with self.assertRaisesRegex(ValueError, "unavailable"):
            tape.registrations(BLS, "2026-11", RELEASE, captured - dt.timedelta(microseconds=1),
                               "a" * 64, tape.load_snapshot)
        for target in ("2026-10", "2026-12"):
            with self.assertRaisesRegex(ValueError, "consecutive"):
                tape.registrations(BLS, target, RELEASE + dt.timedelta(days=60), RECORDED,
                                   "a" * 64, tape.load_snapshot)
        points = dict(history["WPU1322"])
        del points[tape.month("2026-01")]
        with self.assertRaisesRegex(ValueError, "consecutive"):
            tape.predictions(tape.month("2026-11"), points)

    def test_digest_verification_and_source_availability(self):
        row = next(r for r in map(json.loads, tape.MANIFEST.read_bytes().splitlines()) if r.get("sha256") == BLS)
        root = Path(self.tmp.name)
        manifest = root / "manifest.jsonl"
        row["path"] = "snapshot.json"
        manifest.write_bytes(tape.canonical(row) + b"\n")
        (root / row["path"]).write_bytes(b"changed")
        with self.assertRaisesRegex(tape.Refusal, "222"):
            tape.load_snapshot(BLS, root=root, manifest=manifest)
        row["captured_unix_us"] = None
        manifest.write_bytes(tape.canonical(row) + b"\n")
        with self.assertRaisesRegex(tape.Refusal, "272"):
            tape.load_snapshot(BLS, root=root, manifest=manifest)

    def test_tampered_truncated_and_duplicate_keys(self):
        self.record()
        lines = self.path.read_bytes().splitlines(keepends=True)
        altered = json.loads(lines[0])
        altered["registration"]["quantiles"][0]["value"] = "999"
        altered["sha256"] = tape.sha(tape.canonical(altered["registration"]))
        for corpus, code, status in [
            ([tape.canonical(altered) + b"\n"] + lines[1:], "222", 8),
            (lines[:-1], "222", 8),
            (lines + lines[:1], "222", 8),
            ([lines[0].replace(b'"series":', b'"series":"bad","series":')] + lines[1:], "175", 3),
        ]:
            self.path.write_bytes(b"".join(corpus))
            result = subprocess.run([sys.executable, "-I", str(script), "verify", str(self.path)],
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, status, result.stderr)
            self.assertIn("FCONC-REF-" + code, result.stderr)

    def test_concurrent_record_and_verify_commands(self):
        # Start independent CLI processes with a fixed clock so this archived fixture works on any test date.
        driver = """import datetime, runpy, sys
class Clock(datetime.datetime):
    @classmethod
    def now(cls, tz=None):
        return cls(2026, 12, 1, 8, tzinfo=datetime.timezone.utc)
datetime.datetime = Clock
sys.argv = sys.argv[1:]
runpy.run_path(sys.argv[0], run_name="__main__")
"""
        args = [sys.executable, "-I", "-c", driver, str(script), "record", "--snapshot", BLS,
                "--target", "2026-11", "--release-at", tape.stamp(RELEASE), str(self.path)]
        procs = [subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True) for _ in range(4)]
        added = []
        for proc in procs:
            out, err = proc.communicate()
            self.assertEqual(proc.returncode, 0, err)
            added.append(json.loads(out)["added_rows"])
        self.assertEqual(sorted(added), [0, 0, 0, 12])
        self.assertEqual(len(tape.read_tape(self.path, tape.load_snapshot)), 12)


if __name__ == "__main__":
    unittest.main()
