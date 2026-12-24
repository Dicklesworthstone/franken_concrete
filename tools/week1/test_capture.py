"""Regression tests for retaining first prints across revisions and concurrent polls."""
import concurrent.futures
import contextlib
import io
import json
import pathlib
import sys
import tempfile
import unittest
from unittest.mock import MagicMock, patch

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import capture

FETCH = capture.fetch  # the tests below put another in its place


class CaptureTests(unittest.TestCase):
    def setUp(self):
        self.stack = contextlib.ExitStack()
        self.addCleanup(self.stack.close)
        self.root = pathlib.Path(self.stack.enter_context(tempfile.TemporaryDirectory()))
        self.archive = self.root / "archive"
        self.manifest = self.archive / "MANIFEST.jsonl"
        self.local = self.root / "scratch"
        self.stack.enter_context(patch.multiple(capture, ROOT=self.root, ARCHIVE=self.archive,
                                                 MANIFEST=self.manifest))
        self.stack.enter_context(patch.object(capture.objects, "roots", return_value=[self.local, self.root / "second"]))
        # Isolate storage from transport and the external b3sum executable.
        self.stack.enter_context(patch.object(capture, "b3", return_value="a" * 64))
        self.stack.enter_context(contextlib.redirect_stdout(io.StringIO()))

        def fetch(url, body, content_type, dest):
            dest.write_bytes(body)
            return {"http_status": 200, "final_url": url}, None

        self.stack.enter_context(patch.object(capture, "fetch", side_effect=fetch))

    def poll(self, body, name="release.json", check=None):
        return capture.record("MSHA-01", "test", "https://example.test", name, body, check=check)

    def test_revisions_and_retries_keep_their_own_bytes_in_both_stores(self):
        for threshold, expected_store in [(1000, "repo"), (0, "local")]:
            with patch.object(capture, "GIT_LIMIT", threshold):
                bodies = [b"first", b"revised", b"first"] * 4
                with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
                    rows = list(pool.map(self.poll, bodies))
                for row, body in zip(rows, bodies):
                    self.assertEqual(row["store"], expected_store)
                    path = (self.root / row["path"] if expected_store == "repo" else
                            self.local / row["path"].removeprefix("objects/"))
                    self.assertEqual(path.read_bytes(), body)
                    if expected_store == "local":
                        self.assertEqual((self.root / "second" / row["sha256"] / "release.json").read_bytes(), body)
                    self.assertEqual(capture.sha256(path), row["sha256"])
                self.assertEqual(len({r["path"] for r in rows}), 2)
        self.assertEqual(len([json.loads(line) for line in self.manifest.read_text().splitlines()]), 24)

    def test_rights_come_from_the_registry_and_refuse_before_any_fetch(self):
        self.assertEqual(capture.rights("USGS-14"), ("T1", "US public domain (federal work); cite publisher"))
        self.assertEqual(capture.rights("CA-10"), ("T2-OPEN", "Statistics Canada Open Licence"))
        self.assertEqual(capture.rights(capture.PPI)[0], "T1")
        for source in capture.SOURCES:
            capture.rights(source[0])
        text = capture.REGISTRY.read_text()
        head, row = text.split('source_id = "MSHA-01"')
        for old, new, code in [('cache_for_reuse = "Granted"', 'cache_for_reuse = "Unknown"', "275"),
                               ('terms_sha256 = "', 'terms_sha256 = "" # "', "275"),
                               ('tier = "T1PublicDomain"', 'tier = "T4Restricted"', "275")]:
            with self.assertRaisesRegex(ValueError, "FCONC-REF-" + code):
                capture.rights("MSHA-01", head + 'source_id = "MSHA-01"' + row.replace(old, new, 1))
        with self.assertRaisesRegex(ValueError, "FCONC-REF-250"):
            capture.rights(capture.PPI, text.replace('source_id = "BLS-14"', 'source_id = "BLS-13"'))
        # Two sources of one file must have the same rights.
        with self.assertRaisesRegex(ValueError, "different rights"):
            capture.rights(capture.PPI, text.replace('sources = ["BLS-01"', 'sources = ["CA-01"'))
        # OpenStreetMap's licence lets us keep a copy, but the archive has no share-alike rule for it.
        for source, code in [("NOBODY-01", "250"), ("IND-11", "275")]:
            with self.assertRaisesRegex(ValueError, "FCONC-REF-" + code):
                capture.record(source, "test", "https://example.test", "release.json", b"first")
        capture.fetch.assert_not_called()
        self.assertFalse(self.manifest.exists())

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
            for name in ["release.xlsx", "release.xls", "mis-202608-cemen.pdf"]:
                self.assertEqual(self.poll(body, name)["fetch_outcome"], "QueryOrApiFailure")
        parser = capture.json_check(lambda j: capture.statcan_ok(j, [1, 2]))
        vector = {"status": "SUCCESS", "object": {"vectorId": 1, "vectorDataPoint": [{"refPer": "2026-11"}]}}
        for invalid in [[], [vector, vector], [{"status": "SUCCESS"}]]:
            self.assertEqual(self.poll(json.dumps(invalid).encode(), check=parser)["fetch_outcome"], "QueryOrApiFailure")
        self.assertEqual(self.poll(b"[]", check=capture.json_check(capture.bls_ok))["fetch_outcome"], "QueryOrApiFailure")

    def test_unconfirmed_or_malformed_ghgrp_results_never_mean_zero(self):
        for result in [[], {}, {"error": "unavailable"}, [{"reporting_year": 2024, "facility_id": 1,
                                                         "ghg_name": "CO2"}]]:
            r = capture.record("EPA-09", "identity", "https://example.test", "ghgrp.json",
                               json.dumps(result).encode())
            self.assertEqual(r["fetch_outcome"], "QueryOrApiFailure")
            self.assertIsNone(r["valid_period"])
        body = b'[{"facility_id":12,"reporting_year":2023,"ghg_name":"CO2","ghg_quantity":"0"}]'
        r = capture.record("EPA-09", "identity", "https://example.test", "ghgrp.json", body)
        self.assertEqual((r["fetch_outcome"], r["valid_period"]), ("Records", "2023"))
        self.assertIsNone(r["published_at"])
        self.assertIsNone(r["refreshed_at"])

    def test_incomplete_poll_persists_discovery_and_download_failures_and_finishes_other_sources(self):
        calls = []

        def fetch(url, _body, _type, dest):
            calls.append(url)
            if "usgs.gov" in url:
                raw = b'<a href="archive.xlsx">all minerals</a>'
            elif "index.html" in url:
                raw = b"<A HREF='../release.xlsx?version=2'>current</A>"
            elif "release.xlsx" in url:
                return {"final_url": url, "http_status": 503}, "HTTP 503"
            else:
                raw = b'[{"facility_id":12,"reporting_year":2023,"ghg_name":"CO2"}]'
            dest.write_bytes(raw)
            return {"final_url": url, "http_status": 200}, None

        with patch.object(capture, "fetch", side_effect=fetch), patch.object(capture.subprocess, "run"), \
                contextlib.redirect_stderr(io.StringIO()) as err:
            result = capture.main(["--only", "USGS-14", "CEN-08", "EPA-09"])
        self.assertEqual(result, 4)
        self.assertIn("CEN-08, USGS-14", err.getvalue())
        rows = [json.loads(line) for line in self.manifest.read_text().splitlines()]
        self.assertEqual([(r["source_id"], r["fetch_outcome"]) for r in rows],
                         [("USGS-14", "QueryOrApiFailure"), ("CEN-08", "Records"),
                          ("CEN-08", "QueryOrApiFailure"), ("EPA-09", "Records")])
        self.assertTrue((self.root / rows[0]["path"]).is_file())
        self.assertIn("no recognized release link", rows[0]["detail"])
        self.assertEqual(len(calls), 4)

    def test_mis_polls_catch_up_each_format_and_retry_an_intervening_failed_release(self):
        source = next(s for s in capture.SOURCES if s[0] == "USGS-14")
        workbook = "mis-202608-cemen.xlsx"
        def pdf(month):
            return f"mis-2026{month:02d}-cemen.pdf"

        latest = [pdf(7), pdf(8), workbook]
        failed = set()
        requested = []
        raw_book = pathlib.Path(capture.__file__).resolve().parents[2].joinpath(
            "archive/first-print/2026-11-30/USGS-14", workbook).read_bytes()

        def fetch(url, _body, _content_type, dest):
            name = url.rsplit("/", 1)[-1]
            if url == capture.MIS_LISTING:
                dest.write_text("".join(f'<a href="/{item}">release</a>' for item in latest))
            else:
                requested.append(name)
                if name in failed:
                    return {"http_status": 503, "final_url": url}, "HTTP 503"
                dest.write_bytes(raw_book if name == workbook else b"%PDF-1.4")
            return {"http_status": 200, "final_url": url}, None

        with patch.object(capture, "fetch", side_effect=fetch):
            # The operator stopped immediately after the first listing was durably archived.
            poll = capture.poll_source(*source)
            page = next(poll)
            poll.close()
            self.assertEqual(page["latest_listed_periods"], {"pdf": "2026-08", "xlsx": "2026-08"})
            self.assertFalse(requested)

            latest.extend([pdf(9), pdf(10)])
            failed.add(pdf(9))
            self.assertEqual(capture.capture({"USGS-14"}), {"USGS-14"})
            self.assertCountEqual(requested, [pdf(8), pdf(9), pdf(10), workbook])
            requested.clear()
            failed.clear()
            latest.append("mis-202608-cemen_1.pdf")
            self.assertFalse(capture.capture({"USGS-14"}))
            self.assertCountEqual(requested, [pdf(9), pdf(10), workbook, "mis-202608-cemen_1.pdf"])
            requested.clear()
            self.assertFalse(capture.capture({"USGS-14"}))
            self.assertCountEqual(requested, [pdf(10), workbook])

    def test_the_atlas_is_asked_once_a_minute_and_a_file_it_is_still_making_is_no_file(self):
        docks, lines = [url for *_, url in capture.SOURCES if url.startswith(capture.ATLAS)][:2]
        slept = []
        with (patch.object(capture, "ASKED", {}), patch.object(capture.time, "monotonic", side_effect=[100, 107, 160]),
              patch.object(capture.time, "sleep", side_effect=slept.append)):
            for url in (docks, "https://example.test/a.csv", lines, "https://example.test/a.csv"):
                capture.wait_turn(url)
        self.assertEqual(slept, [53])

        def answer(status, body, url):
            reply = MagicMock(status=status, headers={"Last-Modified": "Fri, 20 Nov 2026 13:36:03 GMT"})
            reply.geturl.return_value = url
            reply.read.side_effect = [body, b""]
            reply.__enter__.return_value = reply
            return reply

        self.stack.enter_context(patch.object(capture, "fetch", FETCH))
        replies = [answer(202, b'{"status":"Pending"}', docks), answer(200, b"id\n1\n", "https://store.test/a.csv?sig=x")]
        with (patch.object(capture.urllib.request, "urlopen", side_effect=replies),
              patch.object(capture, "wait_turn")):
            first, second = (next(capture.poll_source("TRN-DOCKS", "identity", "url", docks)) for _ in range(2))
        self.assertEqual((first["fetch_outcome"], first["store"]), ("QueryOrApiFailure", None))
        self.assertEqual((second["fetch_outcome"], second["valid_period"]), ("Records", "../2026-11-20"))
        self.assertEqual(second["final_url"], "https://store.test/a.csv")
        self.assertTrue(second["path"].endswith("/docks.csv"))

    def test_invalid_source_selection_never_starts_a_poll(self):
        with patch.object(capture, "fetch") as fetch, patch.object(capture.subprocess, "run") as preflight, \
                contextlib.redirect_stderr(io.StringIO()):
            for args in [["--only"], ["--only", "CEN-08", "typo"], ["--register-r6", "--only", "CEN-08"]]:
                with self.assertRaises(SystemExit) as exc:
                    capture.main(args)
                self.assertEqual(exc.exception.code, 2)
            fetch.assert_not_called()
            preflight.assert_not_called()
        self.assertFalse(self.manifest.exists())

    def test_latest_mis_release_respects_anchor_markup_and_ignores_unrelated_workbooks(self):
        path = self.root / "list.html"
        path.write_text("""<a href="/mis-202607-cemen.xlsx">Old</a>
          <a HREF='/mis-202608-cemen.xlsx?v=2&amp;x=3'>Current</a>
          <a href="/mis-202608-cemen_0.pdf">Text</a><a href="other.xlsx">Other</a>
          <a href="/mis-202609-cemen_x.xlsx">Unrecognized attachment name</a>""")
        self.assertEqual(capture.release_links("USGS-14", path),
                         ["/mis-202608-cemen.xlsx?v=2&x=3", "/mis-202608-cemen_0.pdf"])


class PublisherClockTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = [r for r in map(json.loads, capture.MANIFEST.read_text().splitlines())
                    if r.get("store") == "repo" and r.get("captured_unix_us") is not None]

    def payload(self, source, name, day="2026-11-30"):
        row = next(r for r in self.rows if r["source_id"] == source and r["captured_at"].startswith(day)
                   and r["path"].endswith("/" + name))
        return row, capture.inspect_payload(source, name, capture.ROOT / row["path"])

    def test_census_and_mis_reporting_months_from_real_workbooks(self):
        row, (_, _, fields) = self.payload("CEN-08", "release.xlsx", "2026-12-01")
        self.assertEqual(fields, {"valid_period": "2026-10"})
        self.assertEqual(capture.refresh_time(row["last_modified"]), "2026-12-01T15:00:00Z")
        self.assertNotEqual(row["captured_at"], capture.refresh_time(row["last_modified"]))
        self.assertEqual(self.payload("CEN-08", "release.xlsx")[1][2], {"valid_period": "2026-09"})
        row, (_, _, fields) = self.payload("USGS-14", "mis-202608-cemen.xlsx")
        self.assertEqual(fields, {"valid_period": "2026-08"})
        workbook = capture.ROOT / row["path"]
        outcome, _, fields = capture.inspect_payload("USGS-14", "mis-202608-cemen_1.xlsx", workbook)
        self.assertEqual((outcome, fields), ("Records", {"valid_period": "2026-08"}))
        for name in ("mis-202609-cemen.xlsx", "mis-202609-cemen_1.xlsx"):
            outcome, _, _ = capture.inspect_payload("USGS-14", name, workbook)
            self.assertEqual(outcome, "QueryOrApiFailure")

    def test_api_reporting_periods_do_not_absorb_release_times_or_preliminary_flags(self):
        _, (_, _, fields) = self.payload("BLS-01..08,14", "bls_v1_ppi_2024_2026.json")
        self.assertEqual(fields["valid_period"]["WPU1322"], "2026-10")
        self.assertTrue(fields["preliminary"]["WPU1322"])
        row, (_, _, fields) = self.payload("CA-01", "statcan_CA-01_latest36.json")
        self.assertIsNone(capture.refresh_time(row["last_modified"]))
        self.assertEqual(fields["valid_period"]["803590"], "2026-09-01")
        self.assertIsNone(fields["published_at"]["803590"])
        self.assertEqual(fields["published_at"]["803591"], "2026-11-13T13:30:00Z")


if __name__ == "__main__":
    unittest.main()
