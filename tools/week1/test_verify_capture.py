"""Offline Week-1 replay uses only stored bytes and keeps missing clocks and objects visible."""
import contextlib
import hashlib
import http.client
import io
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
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
                                                MANIFEST=self.manifest))
        self.stack.enter_context(patch.object(verifier.capture.objects, "roots", return_value=[self.local]))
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
        (self.local / self.digest).mkdir()
        (self.local / self.digest / "obj").write_bytes(self.raw)
        code, rows = self.read(self.row, local_row, {**local_row, "path": f"objects/{self.digest}/obj"})
        self.assertEqual(code, 0)
        self.assertEqual([r["store"] for r in rows], ["repo", "local", "local"])
        self.assertEqual(self.read({**local_row, "path": "/etc/obj"})[1][0]["error"].split(":")[0], "FCONC-REF-272")

    def test_an_atlas_file_has_the_period_of_its_last_change_and_no_other_date(self):
        (self.archive / "obj").write_bytes(self.raw)
        changed = "Tue, 04 Aug 2026 13:05:00 GMT"
        period = verifier.capture.atlas_period(verifier.capture.ATLAS + "x.csv", "Records", changed)
        self.assertEqual(period, {"valid_period": "../2026-08-04"})
        refreshed, basis = verifier.capture.refresh_time_with_basis("TRN-04", changed, period)
        row = {**self.row, "source_id": "TRN-04", "url": verifier.capture.ATLAS + "x.csv", "last_modified": changed,
               "valid_period": "../2026-08-04", "published_at": None, "refreshed_at": refreshed, "refreshed_at_basis": basis}
        with patch.object(verifier.capture, "inspect_payload", return_value=("Records", None, None)):
            self.assertEqual(self.read(row)[0], 0)
            for wrong in ({"valid_period": "../2026-08-05"}, {"valid_period": None}, {"url": "https://example.org/x.csv"}):
                with self.subTest(wrong):
                    code, rows = self.read({**row, **wrong})
                    self.assertEqual((code, rows[0]["error"].split(":")[0]), (3, "FCONC-REF-273"))

    def test_a_recorded_loss_is_told_with_its_cause_and_only_while_the_object_is_gone(self):
        row = {**self.row, "store": "local", "path": f"objects/{self.digest}/obj"}
        record = {self.digest: {"cause": "scratch was cleaned", "replaced_by": "e" * 64}}
        with patch.object(verifier.capture.objects, "losses", return_value=record):
            code, rows = self.read(row)
            self.assertEqual((code, rows[0]["lost"], rows[0]["replaced_by"]), (0, "scratch was cleaned", "e" * 64))
            (self.local / self.digest).mkdir()
            (self.local / self.digest / "obj").write_bytes(b"tampered")
            code, rows = self.read(row)
            self.assertEqual((code, rows[0]["error"].split(":")[0]), (8, "FCONC-REF-222"))
        with patch.object(verifier.capture.objects, "losses", return_value={"f" * 64: record[self.digest]}):
            (self.local / self.digest / "obj").unlink()
            self.assertEqual(self.read(row)[0], 8)

    def test_corrupt_or_out_of_store_objects_and_conflated_dates_refused(self):
        (self.archive / "obj").write_bytes(b"tampered")
        code, rows = self.read(self.row, dict(self.row, path="outside.txt"))
        self.assertEqual(code, 8)
        self.assertEqual([r["error"].split(":")[0] for r in rows], ["FCONC-REF-222"] * 2)
        (self.archive / "obj").write_bytes(self.raw)
        code, rows = self.read(dict(self.row, refreshed_at="2026-11-28"))
        self.assertEqual((code, rows[0]["error"].split(":")[0]), (3, "FCONC-REF-273"))

    def test_interrupted_http_stream_is_a_failed_poll_and_later_capture_replays(self):
        capture = verifier.capture
        class Response(io.BytesIO):
            status = 200
            headers = {"Content-Length": "8"}
            def geturl(self):
                return "https://example.test/data"

        class BrokenResponse(Response):
            def read(self, size):
                raise http.client.IncompleteRead(b"prefix")

        with patch.object(capture.urllib.request, "urlopen", side_effect=[
            Response(b"prefix"), BrokenResponse(), Response(self.raw),
        ]), patch.object(capture, "b3", return_value="a" * 64), contextlib.redirect_stdout(io.StringIO()):
            for _ in range(3):
                capture.record("MSHA-01", "identity", "https://example.test/data", "obj")
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(verifier.run(), 0)
        failures = [json.loads(line) for line in out.getvalue().splitlines()]
        self.assertEqual([r["fetch_outcome"] for r in failures], ["QueryOrApiFailure"] * 2 + ["Records"])
        for failure in failures[:2]:
            self.assertIsNone(failure["sha256"])
            self.assertIsNone(failure["path"])
            self.assertIsNone(failure["valid_period"])
            self.assertIsNotNone(failure["recorded_at"])
        self.assertEqual(failures[-1]["sha256"], self.digest)
        self.assertEqual(len(list(self.archive.rglob("obj"))), 1)
        self.assertEqual(list(self.local.rglob("*.partial")), [])

    def test_no_object_failure_cannot_claim_records_bytes_or_publication(self):
        failure = {"source_id": "CEN-08", "store": None, "fetch_outcome": "QueryOrApiFailure",
                   "captured_at": "1970-01-01T00:00:01Z", "captured_unix_us": 1000000, "detail": "HTTP 503"}
        self.assertEqual(verifier.verify(failure, False)["fetch_outcome"], "QueryOrApiFailure")
        for fields, code in [({"fetch_outcome": "Records"}, 276), ({"detail": " "}, 276),
                             ({"bytes": 0}, 272), ({"captured_unix_us": None}, 273),
                             ({"valid_period": "2026-10"}, 273), ({"captured_unix_us": 42}, 273)]:
            with self.subTest(fields=fields), self.assertRaisesRegex(ValueError, f"FCONC-REF-{code}"):
                verifier.verify(failure | fields, False)
        with self.assertRaisesRegex(ValueError, "FCONC-REF-273"):
            verifier.verify(failure, True)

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
        self.assertEqual((row["sha256"], row["valid_period"], row["refreshed_at"], row["refreshed_at_basis"]),
                         (digest, "2026-10", "2026-12-01T15:00:00Z", "http_last_modified"))
        missing = self.cli("--snapshot", "0" * 64)
        self.assertEqual(missing.returncode, 8)
        self.assertIn("FCONC-REF-272", missing.stderr)

    def test_legacy_statcan_and_bls_replay_use_data02_api_refresh_basis(self):
        manifest_rows = [json.loads(line) for line in verifier.capture.MANIFEST.read_text().splitlines()]
        ca01 = next(r for r in manifest_rows if r["source_id"] == "CA-01" and r["captured_at"].startswith("2026-11-30T"))
        strict_ca = self.cli("--snapshot", ca01["sha256"], "--require-dates")
        self.assertEqual(strict_ca.returncode, 0, strict_ca.stderr)
        ca_fields = json.loads(strict_ca.stdout)
        self.assertEqual(ca_fields["valid_period"]["803591"], "2026-09-01")
        self.assertEqual(ca_fields["published_at"]["803591"], "2026-11-13T13:30:00Z")
        self.assertIsNone(ca_fields["published_at"]["803590"])
        self.assertEqual(ca_fields["refreshed_at"], "2026-11-13T13:30:00Z")
        self.assertEqual(ca_fields["refreshed_at_basis"], "statcan_release_time")

        bls = next(r for r in manifest_rows
                   if r["source_id"] == "BLS-01..08,14" and r["captured_at"].startswith("2026-11-30T"))
        strict_bls = self.cli("--snapshot", bls["sha256"], "--require-dates")
        self.assertEqual(strict_bls.returncode, 0, strict_bls.stderr)
        bls_fields = json.loads(strict_bls.stdout)
        self.assertEqual(bls_fields["valid_period"]["WPU1322"], "2026-10")
        self.assertEqual(bls_fields["published_at"]["WPU1322"], "2026-11-13T13:30:00Z")
        self.assertEqual(bls_fields["refreshed_at"], "2026-11-13T13:30:00Z")
        self.assertEqual(bls_fields["refreshed_at_basis"], "bls_ppi_release_schedule")

        # EPA-09 has no Last-Modified and is outside DATA02-API-REFRESH; it must still fail closed.
        epa09 = next(r for r in manifest_rows if r["source_id"] == "EPA-09")
        strict_epa = self.cli("--snapshot", epa09["sha256"], "--require-dates")
        self.assertEqual(strict_epa.returncode, 3)
        self.assertIn("FCONC-REF-273", json.loads(strict_epa.stdout)["error"])

    def test_unpinned_bls_month_and_suppressed_statcan_fail_closed(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive = root / "archive/first-print"
            archive.mkdir(parents=True)
            # BLS response for an unpinned month (2029-M01) must have refreshed_at=None.
            bls_payload = {
                "status": "REQUEST_SUCCEEDED",
                "Results": {
                    "series": [
                        {"seriesID": sid, "data": [{"year": "2029", "period": "M01", "value": "100.0", "footnotes": []}]}
                        for sid in verifier.capture.BLS_SERIES
                    ]
                },
            }
            bls_file = archive / "bls_unpinned.json"
            bls_file.write_text(json.dumps(bls_payload))
            row = {
                "schema": verifier.capture.SCHEMA,
                "source_id": "BLS-01..08,14",
                "fetch_outcome": "Records",
                "captured_at": "2026-12-02T00:00:00.000000Z",
                "captured_unix_us": 1796169600000000,
                "sha256": verifier.capture.sha256(bls_file),
                "bytes": bls_file.stat().st_size,
                "store": "repo",
                "path": "archive/first-print/bls_unpinned.json",
                "last_modified": None,
            }
            with patch.multiple(verifier.capture, ROOT=root, ARCHIVE=archive):
                with self.assertRaisesRegex(verifier.MetadataError, "FCONC-REF-273"):
                    verifier.verify(row, require_dates=True)
            # StatCan response where every vector's releaseTime is None must also fail closed.
            sc_payload = [
                {"status": "SUCCESS", "object": {"vectorId": vid, "vectorDataPoint": [{"refPer": "2026-09-01", "releaseTime": None}]}}
                for vid in verifier.capture.STATCAN_VECTORS["CA-01"]
            ]
            sc_file = archive / "statcan_none.json"
            sc_file.write_text(json.dumps(sc_payload))
            sc_row = {
                **row,
                "source_id": "CA-01",
                "sha256": verifier.capture.sha256(sc_file),
                "bytes": sc_file.stat().st_size,
                "path": "archive/first-print/statcan_none.json",
            }
            with patch.multiple(verifier.capture, ROOT=root, ARCHIVE=archive):
                with self.assertRaisesRegex(verifier.MetadataError, "FCONC-REF-273"):
                    verifier.verify(sc_row, require_dates=True)


if __name__ == "__main__":
    unittest.main()
