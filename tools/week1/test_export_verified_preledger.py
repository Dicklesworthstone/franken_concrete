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
