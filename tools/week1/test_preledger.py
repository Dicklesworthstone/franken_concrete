"""Regression tests for the Week-1 capture-to-pre-ledger path. Run with python3 -I."""

import datetime as dt
import importlib.util
import json
import math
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
NEXT_RELEASE = tape.instant(tape.RELEASES["2026-12"])  # BLS's posted time for the following target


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

    def test_release_times_are_0830_eastern_after_their_reference_month(self):
        utc = dt.timezone.utc
        for target, posted in tape.RELEASES.items():
            t = tape.instant(posted)
            edt = dt.datetime(2027, 3, 14, 7, tzinfo=utc) <= t < dt.datetime(2027, 11, 7, 6, tzinfo=utc)
            self.assertLess(t, dt.datetime(2028, 3, 12, tzinfo=utc), "extend the DST rule before 2028 targets")
            self.assertEqual((t.hour, t.minute, t.second), (12 if edt else 13, 30, 0), target)
            year, mon = divmod(tape.month(target) + 1, 12)
            self.assertGreaterEqual(t, dt.datetime(year, mon + 1, 1, tzinfo=utc), f"{target} is not over")

    def test_a_registration_cannot_choose_its_release_time(self):
        # PX-FCST-01: a row that names a later release gets a later cutoff, so a registration made after the real
        # release could be witnessed "before its cutoff". The release must be BLS's posted time for the target.
        for release in (RELEASE + dt.timedelta(days=1), RELEASE - dt.timedelta(minutes=1)):
            with self.assertRaisesRegex(tape.Refusal, "222.*not BLS's published time for 2026-11"):
                tape.registrations(BLS, "2026-11", release, RECORDED, "a" * 64, tape.load_snapshot)
        with patch.dict(tape.RELEASES), self.assertRaisesRegex(tape.Refusal, r"for 2026-11 \(None\)"):
            del tape.RELEASES["2026-11"]
            tape.registrations(BLS, "2026-11", RELEASE, RECORDED, "a" * 64, tape.load_snapshot)
        # The committed tape, rewritten with a later release and cutoff and rehashed, no longer reads.
        committed = tape.ROOT / "archive/forecasts/rl-con-03.jsonl"
        forged = []
        for line in committed.read_bytes().splitlines():
            row = json.loads(line)
            row["registration"].update(posted_release_at="2027-03-01T13:30:00.000000Z",
                                       information_cutoff="2027-02-27T13:30:00.000000Z")
            row["sha256"] = tape.sha(tape.canonical(row["registration"]))
            forged.append(tape.canonical(row) + b"\n")
        self.path.write_bytes(b"".join(forged))
        with self.assertRaisesRegex(tape.Refusal, "not BLS's published time"):
            tape.read_tape(self.path, tape.load_snapshot)
        self.assertEqual(len(tape.read_tape(committed, tape.load_snapshot)), len(committed.read_bytes().splitlines()))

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

    def test_prospective_design_is_replayed_with_frozen_harness(self):
        design = {"lane": "RL-CON-03", "series": list(tape.SERIES), "sample_unit": "calendar_month",
                  "analysis_month": 24, "horizon_months": 1, "hac_lag": 3, "test": "DM-HAC-Bartlett",
                  "test_family": "FixedSingleLook", "alpha": "1/120", "delta_min_sd": "0.3"}
        spec = {"design": design, "candidate": tape.EMPIRICAL, "baseline": tape.SEASONAL,
                "nuisance_reestimation": {"months": [12, 18], "planning_procedure": "Recompute monthly sample covariance"},
                "interim_futility": None}
        source = (script.parent / "forecast_size.py").read_bytes()
        receipt = tape.binding.replay(source, tape.canonical(design), "1")
        options = {"test_spec": spec, "size_receipt": receipt}
        self.assertEqual(self.record(**options), 12)
        original = self.path.read_bytes()
        self.assertEqual(self.record(**options), 0)
        self.assertEqual(self.path.read_bytes(), original)
        regs = tape.read_tape(self.path, tape.load_snapshot)
        self.assertEqual({r["registration"]["size_receipt"] for r in regs.values()}, {tape.sha(receipt)})
        self.assertTrue(all(r["registration"]["test_spec"] == spec for r in regs.values()))
        expected_build = tape.sha(tape.canonical({"preledger.py": tape.sha(script.read_bytes()),
            "inference_binding.py": tape.sha((script.parent / "inference_binding.py").read_bytes())}))
        self.assertEqual({r["registration"]["build_sha256"] for r in regs.values()}, {expected_build})
        with self.assertRaisesRegex(tape.Refusal, "different inputs"):
            self.record()
        with self.assertRaisesRegex(tape.Refusal, "different inputs"):
            self.record(**{**options, "test_spec": {**spec, "nuisance_reestimation": {
                "months": [12, 18], "planning_procedure": "Different planning procedure"}}})
        evidence = self.path.parent / "inference-size"
        original_script = evidence / (tape.sha(source) + ".py")
        original_script.write_bytes(source + b"#corrupt")
        with self.assertRaisesRegex(tape.Refusal, "different rehearsal"):
            tape.read_tape(self.path, tape.load_snapshot)
        original_script.write_bytes(source)
        (evidence / (tape.sha(receipt) + ".json")).unlink()
        with self.assertRaisesRegex(tape.Refusal, "222"):
            tape.read_tape(self.path, tape.load_snapshot)

        # Independent replay can differ by a libm ULP, but counts, decisions and field types must match.
        fresh = json.loads(receipt)
        fresh["critical"] = math.nextafter(fresh["critical"], float("inf"))
        with patch.object(tape.binding, "replay", return_value=tape.canonical(fresh) + b"\n"):
            tape.check_binding(spec, receipt, source)
        for key, changed in [("critical", 7.0), ("fresh_null_within_band", 1), ("months", 24.0)]:
            wrong = {**fresh, key: changed}
            with patch.object(tape.binding, "replay", return_value=tape.canonical(wrong) + b"\n"):
                with self.assertRaisesRegex(ValueError, key):
                    tape.check_binding(spec, receipt, source)

        # Refuse input substitution even with a newly computed digest.
        fake = json.loads(receipt)
        fake["regimes"]["student_t3"]["power_shortfall"] = False
        with self.assertRaisesRegex(ValueError, "independent reproduction"):
            tape.check_binding(spec, tape.canonical(fake) + b"\n", source)
        with self.assertRaisesRegex(ValueError, "six ordered"):
            tape.check_binding({**spec, "baseline": "other"}, receipt, source)
        with self.assertRaisesRegex(ValueError, "exact design"):
            tape.check_binding({**spec, "design": {**design, "hac_lag": 2}}, receipt, source)
        fake["seed"] = "2"
        with self.assertRaisesRegex(ValueError, "seed 1"):
            tape.check_binding(spec, tape.canonical(fake) + b"\n", source)

        other = self.path.with_name("late")
        with self.assertRaisesRegex(tape.Refusal, "effective witnessed Day-1"):
            tape.append(other, BLS, "2026-11", RELEASE, lambda: RELEASE, **options)
        self.assertFalse(other.exists())
        # Already published rows keep their original null fields.
        self.path = self.path.with_name("previous")
        self.record()
        old = self.path.read_bytes()
        with self.assertRaisesRegex(tape.Refusal, "different inputs"):
            self.record(**options)
        self.assertEqual(self.path.read_bytes(), old)
        captured, histories = tape.load_snapshot(BLS)

        # The next PPI release can provide another target, but cannot reopen the Day-1 alpha.
        def next_history(digest):
            if digest == BLS:
                return captured, histories
            return RELEASE, {k: {t + 1: v for t, v in vs.items()} for k, vs in histories.items()}

        with self.assertRaisesRegex(tape.Refusal, "effective witnessed Day-1"):
            tape.append(self.path, "8" * 64, "2026-12", NEXT_RELEASE, lambda: RELEASE,
                        load=next_history, **options)
        self.assertEqual(self.path.read_bytes(), old)
        # A subsequent month may reference the test that actually was sealed before the first resolution.
        self.assertEqual(tape.append(self.path, "8" * 64, "2026-12", NEXT_RELEASE, lambda: RELEASE,
                                     load=next_history, day1=True), 12)
        self.assertTrue(self.path.read_bytes().startswith(old))
        self.assertEqual(len(tape.read_tape(self.path, next_history)), 24)

    def test_day1_witness_boundaries_and_retries(self):
        timeline = tape.day1_timeline()
        (base_at, base), (amended_at, amended) = timeline
        self.assertEqual(base_at, tape.instant("2026-12-01T23:51:26Z"))
        self.assertEqual(amended_at, tape.instant("2026-12-01T23:57:10Z"))
        micro = dt.timedelta(microseconds=1)
        for i, (at, expected) in enumerate(((base_at - micro, None), (base_at, base),
                                             (amended_at - micro, base), (amended_at, amended))):
            with self.subTest(at=at):
                path = self.path.with_name(f"boundary-{i}.jsonl")
                if expected is None:
                    with self.assertRaisesRegex(tape.Refusal, "no witnessed Day-1"):
                        tape.append(path, BLS, "2026-11", RELEASE, lambda: at, day1=True)
                    self.assertFalse(path.exists())
                    continue
                self.assertEqual(tape.append(path, BLS, "2026-11", RELEASE, lambda: at, day1=True), 12)
                rows = tape.read_tape(path, tape.load_snapshot)
                for row in rows.values():
                    self.assertEqual(row["registration"]["test_spec"], expected)
                    self.assertEqual(row["registration"]["size_receipt"], base["size_receipt"]["sha256"])
                before = path.read_bytes()
                self.assertEqual(tape.append(path, BLS, "2026-11", RELEASE, lambda: RELEASE, day1=True), 0)
                self.assertEqual(path.read_bytes(), before)
        late = self.path.with_name("late.jsonl")
        with self.assertRaisesRegex(tape.Refusal, "at or after"):
            tape.append(late, BLS, "2026-11", RELEASE, lambda: RELEASE - dt.timedelta(days=2), day1=True)
        self.assertFalse(late.exists())

    def test_record_verify_cli_uses_sealed_authority_and_exact_receipt(self):
        (_, base), (_, effective) = tape.day1_timeline()
        receipt_path = tape.ROOT / effective["size_receipt"]["path"]
        spec_path = self.path.with_name("spec.json")
        bad_receipt = self.path.with_name("receipt.json")
        bad_receipt.write_bytes(receipt_path.read_bytes() + b" ")
        driver = """import datetime, runpy, sys
class Clock(datetime.datetime):
    @classmethod
    def now(cls, tz=None):
        return cls(2026, 12, 2, 0, tzinfo=datetime.timezone.utc)
datetime.datetime = Clock
sys.argv = sys.argv[1:]
runpy.run_path(sys.argv[0], run_name="__main__")
"""
        cli = [sys.executable, "-I", "-c", driver, str(script)]
        cmd = [*cli, "record", "--target", "2026-11", "--release-at", tape.stamp(RELEASE), "--snapshot", BLS,
               str(self.path), "--test-spec", str(spec_path), "--size-receipt"]
        for spec, receipt in ((base, receipt_path), ({**effective, "alpha_i": "1/40"}, receipt_path),
                              ({**effective, "nuisance_reestimation_procedure": {}}, receipt_path),
                              (effective, bad_receipt)):
            spec_path.write_bytes(tape.canonical(spec))
            result = subprocess.run([*cmd, str(receipt)], capture_output=True, text=True)
            self.assertEqual(result.returncode, 8, result.stderr)
            self.assertIn("FCONC-REF-222", result.stderr)
            self.assertFalse(self.path.exists())
        spec_path.write_bytes(tape.canonical(effective))
        result = subprocess.run([*cmd, str(receipt_path)], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(result.stdout)["added_rows"], 12)
        verify = [*cli, "verify", str(self.path)]
        result = subprocess.run(verify, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(result.stdout)["verified_rows"], 12)
        rows = [json.loads(raw) for raw in self.path.read_bytes().splitlines()]
        for row in rows:
            row["registration"]["test_spec"] = base
            row["sha256"] = tape.sha(tape.canonical(row["registration"]))
        self.path.write_bytes(b"".join(tape.canonical(row) + b"\n" for row in rows))
        result = subprocess.run(verify, capture_output=True, text=True)
        self.assertEqual(result.returncode, 8, result.stderr)
        self.assertIn("effective witnessed Day-1", result.stderr)


if __name__ == "__main__":
    unittest.main()
