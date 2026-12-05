"""Pinned ledger import must re-derive each lane before exposing any journal bodies."""
import hashlib
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import export_verified_preledger as verifier

FORECASTS = HERE.parents[1] / "archive/forecasts"


class VerifiedExportTests(unittest.TestCase):
    def test_committed_tapes_export_the_exact_original_lines(self):
        for suffix in ("01", "02", "03", "04", "07-rmx", "08"):
            with self.subTest(tape=suffix):
                path = FORECASTS / f"rl-con-{suffix}.jsonl"
                source = path.read_bytes()
                output = io.BytesIO()
                verifier.export(path, hashlib.sha256(source).hexdigest(), output)
                self.assertEqual(output.getvalue(), source)

    def test_witnessed_export_binds_both_files_and_counts_distinct_registrations(self):
        src = FORECASTS / "rl-con-03.jsonl"
        source = src.read_bytes()
        sidecar = verifier.witness_path(src).read_bytes()
        records = sidecar.splitlines(keepends=True)
        with tempfile.TemporaryDirectory() as directory:
            tape = Path(directory) / src.name
            tape.write_bytes(source)
            witnesses = verifier.witness_path(tape)
            # Partial coverage and repeated valid evidence must survive byte-for-byte.
            subset = records[0] * 2 + records[-1]
            witnesses.write_bytes(subset)
            output = io.BytesIO()
            pin = hashlib.sha256(source).hexdigest()
            witness_pin = hashlib.sha256(subset).hexdigest()
            verifier.export(tape, pin, output, witness_pin)
            header, body = output.getvalue().split(b"\n", 1)
            self.assertEqual(json.loads(header), {"witness_bytes": str(len(subset)), "witness_records": "3",
                                                  "witnessed_before_cutoff": "2"})
            self.assertEqual(body, subset + source)
            unrelated = verifier.witness_path(FORECASTS / "rl-con-01.jsonl").read_bytes().splitlines(True)[0]
            for data, expected in [(records[0], witness_pin), (unrelated, hashlib.sha256(unrelated).hexdigest()),
                                   (b'{}\n', hashlib.sha256(b'{}\n').hexdigest()), (b'', hashlib.sha256(b'').hexdigest())]:
                witnesses.write_bytes(data)
                output = io.BytesIO()
                with self.assertRaises(verifier.Refusal):
                    verifier.export(tape, pin, output, expected)
                self.assertEqual(output.getvalue(), b"")

    def test_pinning_tampered_bytes_cannot_bypass_lane_verification(self):
        source = (FORECASTS / "rl-con-01.jsonl").read_bytes()
        lines = source.splitlines(keepends=True)
        row = json.loads(lines[-1])
        row["registration"]["quantiles"][0]["value"] = "999"
        row["sha256"] = hashlib.sha256(verifier.canonical(row["registration"])).hexdigest()
        changed = b"".join(lines[:-1]) + verifier.canonical(row) + b"\n"
        partial = b"".join(lines[:-1])
        cases = {"forged forecast": (changed, changed), "wrong pin": (source, changed),
                 "incomplete batch": (partial, partial), "empty": (b"", b""), "malformed": (b"{}\n", b"{}\n")}
        with tempfile.TemporaryDirectory() as directory:
            tape = Path(directory) / "renamed-tape"
            for case, (data, pin) in cases.items():
                with self.subTest(case=case):
                    tape.write_bytes(data)
                    run = subprocess.run([sys.executable, "-I", str(HERE / "export_verified_preledger.py"),
                                          str(tape), hashlib.sha256(pin).hexdigest()], capture_output=True)
                    self.assertEqual((run.returncode, run.stdout), (8, b""), run.stderr)
                    self.assertIn(b"FCONC-REF-222", run.stderr)


if __name__ == "__main__":
    unittest.main()
