"""Unscheduled MIS timing against the archived cement release listing and the real witness sidecar."""
import datetime as dt
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mis_poll as poll


class PollTests(unittest.TestCase):
    def test_committed_listing_precedes_the_october_forecasts(self):
        for lane, count in (("01", 76), ("02", 118)):
            tape = poll.mis.ROOT / f"archive/forecasts/rl-con-{lane}.jsonl"
            # Check the frozen 2026-11-30 evidence independently of future mirror appends.
            polls = poll.observations(poll.capture.MANIFEST)
            recorded = [row for row in polls if row["captured_at"] == "2026-11-30T00:50:04.152006Z"]
            self.assertEqual(recorded[0]["latest_listed_period"], "2026-08")
            with patch.object(poll, "observations", return_value=recorded):
                target, = [r for r in poll.report(tape)["targets"] if r["target_period"] == "2026-10"]
            self.assertEqual(target["timing"], {"AwaitingAbsentPoll": str(count)})
            self.assertIsNone(target["first_poll_at_or_past_target"])
            self.assertEqual(target["last_absent_poll"]["sha256"],
                             "f803d91bfcc58136a9e7404bd3bd075bc60d9a043a10ea0cbf1367adf7a9c109")

    def test_registration_clock_is_bounded_by_verified_witness_and_last_absent_poll(self):
        tape = poll.mis.ROOT / "archive/forecasts/rl-con-01.jsonl"
        rows = poll.witness.tape_rows(tape)
        states = poll.witness.status(tape, rows=rows)
        october = [states[row["sha256"]] for row in rows.values() if row["registration"]["target_period"] == "2026-10"]
        ends = [poll.mis.instant(t) + poll.witness.GEN_RESOLUTION for status, t in october if status == "Witnessed"]
        latest = max(ends)
        absent = {"captured_at": poll.mis.stamp(latest), "absence_bound_at": poll.mis.stamp(latest), "sha256": "a" * 64, "latest_listed_period": "2026-09"}
        positive = {**absent, "captured_at": poll.mis.stamp(latest + dt.timedelta(days=1)),
                    "latest_listed_period": "2026-10"}
        regressed = {**absent, "captured_at": poll.mis.stamp(latest + dt.timedelta(days=2))}
        with patch.object(poll, "observations", return_value=[absent, positive, regressed]):
            target, = [r for r in poll.report(tape)["targets"] if r["target_period"] == "2026-10"]
        self.assertEqual(target["timing"], {"WitnessedBeforeAbsentPoll": str(len(ends))})
        self.assertEqual(target["last_absent_poll"], absent)
        earlier = {**absent, "absence_bound_at": poll.mis.stamp(latest - dt.timedelta(microseconds=1))}
        with patch.object(poll, "observations", return_value=[earlier, positive, regressed]):
            target, = [r for r in poll.report(tape)["targets"] if r["target_period"] == "2026-10"]
        self.assertEqual(target["timing"]["HindcastOnly"], str(ends.count(latest)))
        self.assertEqual(target["last_absent_poll"], earlier)

    def test_http_cache_cannot_advance_a_witness_boundary(self):
        captured = poll.mis.instant("2026-12-06T04:48:29.246478Z")
        row = {"http_date": "Sun, 06 Dec 2026 04:46:08 GMT", "http_age": "140", "request_cache_control": "no-cache"}
        self.assertEqual(poll.absence_bound(row, captured), "2026-12-06T04:46:08.000000Z")
        self.assertEqual(poll.absence_bound({**row, "http_age": "400"}, captured), "2026-12-06T04:41:48.246478Z")
        for change in ({"http_date": None}, {"http_age": "-1"}, {"http_date": "Sun, 06 Dec 2026 05:00:00 GMT"}):
            self.assertIsNone(poll.absence_bound({**row, **change}, captured))
        good = {"captured_at": poll.mis.stamp(captured), "absence_bound_at": poll.absence_bound(row, captured),
                "latest_listed_period": "2026-08"}
        stale = {**good, "captured_at": "2026-12-06T05:00:00.000000Z", "absence_bound_at": "2026-11-30T00:00:00.000000Z"}
        unknown = {**stale, "absence_bound_at": None}
        self.assertEqual(poll.bounds([good, stale, unknown], "2026-10"), (good, None))
        # A listing that shows the target still ends the search even when its HTTP clock is unusable.
        positive = {**unknown, "latest_listed_period": "2026-10"}
        self.assertEqual(poll.bounds([good, positive, stale], "2026-10"), (good, positive))

    def test_manifest_replay_refuses_bad_source_or_changed_listing(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            directory = root / "archive/first-print"
            directory.mkdir(parents=True)
            path = directory / "landing.html"
            raw = (b'<h3>Monthly</h3><a href="mis-202608-cemen.xlsx">Aug</a>'
                   b'<a href="mis-202609-cemen_0.pdf"><strong>Sep</strong></a>Cement MIS Archives<h3>Annual</h3>')
            for partial in (raw.split(b"<h3>Annual")[0], raw.replace(b"Cement MIS Archives", b""),
                            raw.replace(b'<a href="mis-202608-cemen.xlsx">Aug</a>', b"")):
                with self.assertRaisesRegex(ValueError, "incomplete"):
                    poll.latest_period(partial)
            with self.assertRaisesRegex(ValueError, "unrecognized link"):
                poll.latest_period(raw.replace(b"mis-202609-cemen_0.pdf", b"/sciencebase/item/12345"))
            path.write_bytes(raw)
            at = poll.mis.instant("2026-12-02T12:00:00Z")
            row = {"source_id": poll.mis.SOURCE, "schema": poll.capture.SCHEMA, "url": poll.LISTING,
                   "final_url": poll.LISTING, "fetch_outcome": "Records", "lane": "RL-CON-01/02",
                   "method": "GET", "http_status": 200, "store": "repo", "bytes": len(raw),
                   "path": str(path.relative_to(root)), "sha256": hashlib.sha256(raw).hexdigest(),
                   "captured_at": poll.mis.stamp(at), "captured_unix_us": int(at.timestamp()) * 1_000_000}
            manifest = directory / "MANIFEST.jsonl"

            def save(r):
                manifest.write_text(json.dumps(r) + "\n")

            with patch.object(poll.capture, "ROOT", root), patch.object(poll.capture, "ARCHIVE", directory):
                save(row)
                self.assertEqual(poll.observations(manifest)[0]["latest_listed_period"], "2026-09")
                save({**row, "fetch_outcome": "QueryOrApiFailure"})
                self.assertEqual(poll.observations(manifest), [])
                for change in ({"final_url": "https://example.org/unrelated"}, {"captured_unix_us": 0},
                               {"sha256": "0" * 64}):
                    save({**row, **change})
                    with self.assertRaises(ValueError):
                        poll.observations(manifest)


if __name__ == "__main__":
    unittest.main()
