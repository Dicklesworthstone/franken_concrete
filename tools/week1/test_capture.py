"""Regression tests for retaining first prints across revisions and concurrent polls."""
import concurrent.futures
import contextlib
import io
import json
import pathlib
import tempfile
import unittest
from unittest.mock import patch

import capture


class CaptureTests(unittest.TestCase):
    def setUp(self):
        self.stack = contextlib.ExitStack()
        self.addCleanup(self.stack.close)
        self.root = pathlib.Path(self.stack.enter_context(tempfile.TemporaryDirectory()))
        self.archive = self.root / "archive"
        self.manifest = self.archive / "MANIFEST.jsonl"
        self.local = self.root / "scratch"
        self.stack.enter_context(patch.multiple(capture, ROOT=self.root, ARCHIVE=self.archive,
                                                 MANIFEST=self.manifest, LOCAL_ROOT=self.local))
        # Isolate storage from transport and the external b3sum executable.
        self.stack.enter_context(patch.object(capture, "b3", return_value="a" * 64))
        self.stack.enter_context(contextlib.redirect_stdout(io.StringIO()))

        def fetch(url, body, content_type, dest):
            dest.write_bytes(body)
            return {"http_status": 200, "final_url": url}, None

        self.stack.enter_context(patch.object(capture, "fetch", side_effect=fetch))

    def poll(self, body, name="release.json", check=None):
        return capture.record("sample", "test", capture.PD, "https://example.test", name, body, check=check)

    def test_revisions_and_retries_keep_their_own_bytes_in_both_stores(self):
        for threshold, expected_store in [(1000, "repo"), (0, "local")]:
            with patch.object(capture, "GIT_LIMIT", threshold):
                bodies = [b"first", b"revised", b"first"] * 4
                with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
                    rows = list(pool.map(self.poll, bodies))
                for row, body in zip(rows, bodies):
                    self.assertEqual(row["store"], expected_store)
                    path = (self.root / row["path"] if expected_store == "repo" else
                            self.local / row["path"].removeprefix("$BIG_SCRATCH/franken_concrete/first-print/"))
                    self.assertEqual(path.read_bytes(), body)
                    self.assertEqual(capture.sha256(path), row["sha256"])
                self.assertEqual(len({r["path"] for r in rows}), 2)
        self.assertEqual(len([json.loads(line) for line in self.manifest.read_text().splitlines()]), 24)

    def test_incomplete_manifest_is_preserved_and_corrupt_objects_are_rejected(self):
        row = self.poll(b"first")
        obj = self.root / row["path"]
        obj.write_bytes(b"damaged")
        with self.assertRaisesRegex(ValueError, "unexpected bytes"):
            self.poll(b"first")
        self.assertEqual(len(self.manifest.read_text().splitlines()), 1)
        self.manifest.write_bytes(b'{"partial"')
        with self.assertRaisesRegex(ValueError, "incomplete record"):
            self.poll(b"next")
        self.assertEqual(self.manifest.read_bytes(), b'{"partial"')

    def test_invalid_publisher_payloads_are_recorded_as_failures(self):
        for body in (b"", b"service temporarily unavailable"):
            self.assertEqual(self.poll(body, "release.xlsx")["fetch_outcome"], "QueryOrApiFailure")
        parser = capture.json_check(lambda j: capture.statcan_ok(j, [1, 2]))
        vector = {"status": "SUCCESS", "object": {"vectorId": 1, "vectorDataPoint": [{"refPer": "2026-11"}]}}
        for invalid in [[], [vector, vector], [{"status": "SUCCESS"}]]:
            self.assertEqual(self.poll(json.dumps(invalid).encode(), check=parser)["fetch_outcome"], "QueryOrApiFailure")
        self.assertEqual(self.poll(b"[]", check=capture.json_check(capture.bls_ok))["fetch_outcome"], "QueryOrApiFailure")


if __name__ == "__main__":
    unittest.main()
