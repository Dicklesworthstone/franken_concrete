"""Offline Week-1 replay uses only stored bytes and keeps missing clocks and objects visible."""
import contextlib
import hashlib
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import verify_capture as verifier


class ReaderTests(unittest.TestCase):
    def setUp(self):
        self.stack = contextlib.ExitStack()
        self.addCleanup(self.stack.close)
        root = Path(self.stack.enter_context(tempfile.TemporaryDirectory()))
        self.archive = root / "archive/first-print"
        self.archive.mkdir(parents=True)
        self.local = root / "big"
        self.local.mkdir()
        self.manifest = self.archive / "MANIFEST.jsonl"
        self.stack.enter_context(patch.multiple(verifier.capture, ROOT=root, ARCHIVE=self.archive,
                                                LOCAL_ROOT=self.local, MANIFEST=self.manifest))
        self.raw = b"evidence"
        self.digest = hashlib.sha256(self.raw).hexdigest()
        self.row = {"schema": verifier.capture.SCHEMA, "source_id": "MSHA-01", "fetch_outcome": "Records",
                    "captured_at": "2026-11-28", "captured_unix_us": None, "sha256": self.digest,
                    "bytes": len(self.raw), "store": "repo", "path": "archive/first-print/obj"}

    def read(self, *rows):
        self.manifest.write_text("".join(json.dumps(row) + "\n" for row in rows))
        with contextlib.redirect_stdout(io.StringIO()) as out:
            code = verifier.run(self.digest)
        return code, [json.loads(line) for line in out.getvalue().splitlines()]

    def test_repeated_observations_and_local_store_with_no_stand_in(self):
        (self.archive / "obj").write_bytes(self.raw)
        local_row = {**self.row, "store": "local", "path": "$BIG_SCRATCH/franken_concrete/first-print/obj"}
        code, rows = self.read(self.row, local_row)
        self.assertEqual(code, 8)
        self.assertEqual(rows[1]["error"].split(":")[0], "FCONC-REF-272")
        self.assertEqual((rows[0]["recorded_at"], rows[0]["capture_date"]), (None, "2026-11-28"))
        (self.local / "obj").write_bytes(self.raw)
        code, rows = self.read(self.row, local_row)
        self.assertEqual(code, 0)
        self.assertEqual([r["store"] for r in rows], ["repo", "local"])

    def test_corrupt_or_out_of_store_objects_and_conflated_dates_refused(self):
        (self.archive / "obj").write_bytes(b"tampered")
        code, rows = self.read(self.row, dict(self.row, path="outside.txt"))
        self.assertEqual(code, 8)
        self.assertEqual([r["error"].split(":")[0] for r in rows], ["FCONC-REF-222"] * 2)
        (self.archive / "obj").write_bytes(self.raw)
        code, rows = self.read(dict(self.row, refreshed_at="2026-11-28"))
        self.assertEqual((code, rows[0]["error"].split(":")[0]), (3, "FCONC-REF-273"))

    def test_legacy_unproven_true_zero_refused_on_replay(self):
        path = self.archive / "obj"
        path.write_bytes(b"[]")
        row = dict(self.row, sha256=verifier.capture.sha256(path), bytes=2,
                   source_id="EPA-09", fetch_outcome="TrueZeroRecords")
        with self.assertRaisesRegex(verifier.MetadataError, "FCONC-REF-276"):
            verifier.verify(row, False)


class RealManifestTests(unittest.TestCase):
    def cli(self, *args):
        return subprocess.run([sys.executable, "-I", verifier.__file__, *args], capture_output=True, text=True)

    def test_census_archive_clocks_and_missing_digest_refusal(self):
        digest = "fc39f533221e43a82152181abe171027259ee1c7b0daa9daee59e39d5366f7d8"
        actual = self.cli("--snapshot", digest, "--require-dates")
        self.assertEqual(actual.returncode, 0, actual.stderr)
        row = json.loads(actual.stdout)
        self.assertEqual((row["sha256"], row["valid_period"], row["refreshed_at"]),
                         (digest, "2026-10", "2026-12-01T15:00:00Z"))
        missing = self.cli("--snapshot", "0" * 64)
        self.assertEqual(missing.returncode, 8)
        self.assertIn("FCONC-REF-272", missing.stderr)

    def test_legacy_statcan_replay_separates_three_clocks(self):
        row = next(r for r in map(json.loads, verifier.capture.MANIFEST.read_text().splitlines())
                   if r["source_id"] == "CA-01" and r["captured_at"].startswith("2026-11-30T"))
        replay = self.cli("--snapshot", row["sha256"])
        self.assertEqual(replay.returncode, 0, replay.stderr)
        fields = json.loads(replay.stdout)
        self.assertEqual(fields["valid_period"]["803591"], "2026-09-01")
        self.assertEqual(fields["published_at"]["803591"], "2026-11-13T13:30:00Z")
        self.assertIsNone(fields["refreshed_at"])
        strict = self.cli("--snapshot", row["sha256"], "--require-dates")
        self.assertEqual(strict.returncode, 3)
        self.assertIn("FCONC-REF-273", json.loads(strict.stdout)["error"])


if __name__ == "__main__":
    unittest.main()
