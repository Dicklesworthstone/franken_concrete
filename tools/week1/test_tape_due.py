"""Tests for tape_due.py (GATE-TAPE-OPS-01, FX-TAPE-OPS-01). Run with python3 -I; no test touches the network.

The archive tests replay the committed captures, tapes and timestamps at past clocks. One test plants a capture time,
and says so.
"""

import datetime as dt
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import tape_due as due

pl = due.pl
TICK = dt.timedelta(seconds=1)
PPI = ("rl-con-03", "capture", "2026-11")
CAUSE = "no session ran capture.py on release day"


def at(text):
    return pl.instant(text)


class Nothing:
    """Evidence that holds nothing: only the calendar decides."""

    def registered(self, lane, target):
        return None

    def captured(self, lane, target, opens, closes):
        return None

    def polled(self, lane):
        return None, lambda target: False


def find(owed, key):
    return next(a for a in owed if due.key(a) == key)


def lane(tape):
    return next(x for x in due.LANES if x.tape == tape)


class CalendarTests(unittest.TestCase):
    def test_one_second_either_side_of_every_window_edge_changes_the_state(self):
        horizon = due.acts(Nothing(), at("2027-09-01T00:00:00Z"))
        edges = 0
        for a in horizon:
            polled = a["act"] == "capture" and isinstance(lane(a["tape"]), due.Polled)
            if a["opens_at"] is None:
                continue
            opens = at(a["opens_at"])
            if opens > due.START:
                before, on = (find(due.acts(Nothing(), t), due.key(a))["state"] for t in (opens - TICK, opens))
                self.assertEqual((before, on), ("Upcoming", "Due"), a)
                edges += 1
            if a["closes_at"] and not polled:
                closes = at(a["closes_at"])
                got = [find(due.acts(Nothing(), t), due.key(a))["state"] for t in (closes - TICK, closes, closes + TICK)]
                self.assertEqual(got, ["Due", "Missed", "Missed"], a)
                edges += 1
        self.assertGreater(edges, 100)

    def test_the_january_2027_windows_are_the_plans(self):
        owed = due.acts(Nothing(), at("2027-01-20T00:00:00Z"))
        for tape, act, target, opens, closes in (
                ("rl-con-04", "capture", "2026-11", "2027-01-04T15:00:00Z", "2027-02-01T15:00:00Z"),
                ("rl-con-04", "register", "2026-12", "2027-01-04T15:00:00Z", "2027-01-30T15:00:00Z"),
                ("rl-con-03", "register", "2026-12", "2026-12-15T13:30:00Z", "2027-01-12T13:30:00Z"),
                ("rl-con-03", "capture", "2026-12", "2027-01-14T13:30:00Z", "2027-01-15T05:00:00Z"),
                ("rl-con-07-rmx", "register", "2026-11", "2026-12-14T13:30:00Z", "2027-01-13T13:30:00Z"),
                ("rl-con-07-rmx", "capture", "2026-10", "2026-12-14T13:30:00Z", "2027-01-15T13:30:00Z"),
                ("rl-con-01", "register", "2026-11", "2026-12-15T00:00:00Z", "2027-01-14T00:00:00Z"),
                ("rl-con-08", "register", "2027-Q1", "2027-01-15T00:00:00Z", "2027-04-15T00:00:00Z")):
            a = find(owed, (tape, act, target))
            self.assertEqual((at(a["opens_at"]), at(a["closes_at"])), (at(opens), at(closes)), a)

    def test_the_ppi_window_ends_at_midnight_in_new_york_in_winter_and_summer(self):
        ppi = lane("rl-con-03")
        self.assertEqual(ppi.capture("2026-12")[1], at("2027-01-15T05:00:00Z"))
        self.assertEqual(ppi.capture("2027-05")[1], at("2027-06-12T04:00:00Z"))

    def test_every_committed_registration_carries_the_calendars_cutoff(self):
        seen = set()
        for x in due.LANES:
            tape = due.FORECASTS / f"{x.tape}.jsonl"
            for line in tape.read_bytes().splitlines() if tape.is_file() else ():
                p = json.loads(line)["registration"]
                self.assertEqual(at(p["information_cutoff"]), x.register(p["target_period"])[1], p["series"])
                seen.add(x.tape)
        self.assertEqual(seen, {x.tape for x in due.LANES} - {"rl-con-07-rail"})

    def test_a_target_without_a_posted_release_is_not_yet_posted(self):
        owed = [a for a in due.acts(Nothing(), at("2027-01-01T00:00:00Z")) if a["tape"] == "rl-con-07-rail"]
        self.assertEqual([(a["act"], a["target"], a["state"]) for a in owed],
                         [("register", "2026-11", "NotYetPosted"), ("capture", "2026-11", "NotYetPosted")])
        self.assertIn("read the publisher's schedule", owed[0]["note"])

    def test_an_unscheduled_source_is_due_when_posted_or_when_its_poll_is_a_week_old(self):
        opens, poll = at("2026-11-01T00:00:00Z"), at("2026-12-22T15:50:31Z")
        self.assertEqual(due.poll_state(poll + due.POLL - TICK, opens, poll, False, None)[0], "NotYetPosted")
        self.assertEqual(due.poll_state(poll + due.POLL, opens, poll, False, None)[0], "Due")
        self.assertEqual(due.poll_state(poll + TICK, opens, poll, True, None), ("Due", poll))
        self.assertEqual(due.poll_state(poll, opens, poll, True, poll)[0], "Done")
        self.assertEqual(due.poll_state(opens - TICK, opens, None, False, None), ("Upcoming", None))
        # A poll made before the window opened cannot show that the period is absent from it.
        self.assertEqual(due.poll_state(poll, poll - TICK, poll - 2 * TICK, False, None)[0], "Due")


class ArchiveTests(unittest.TestCase):
    """The committed evidence, replayed at past clocks. Each tape's timestamps are verified once and reused."""

    @classmethod
    def setUpClass(cls):
        read, check, seen = due.witness.tape_rows, due.witness.status, {}

        def rows(tape):
            if (tape, "rows") not in seen:
                seen[tape, "rows"] = read(tape)
            return seen[tape, "rows"]

        def status(tape, *, rows):
            if tape not in seen:
                seen[tape] = check(tape, rows=rows)
            return seen[tape]

        for name, cached in (("tape_rows", rows), ("status", status)):
            patcher = patch.object(due.witness, name, cached)
            patcher.start()
            cls.addClassCleanup(patcher.stop)

    def owed(self, clock, lanes=due.LANES, **kwargs):
        now = at(clock)
        return due.acts(due.Archive(now, **kwargs), now, lanes)

    def test_fx_tape_ops_01_the_uncaptured_ppi_release_of_2026_12_15_is_missed(self):
        only = (lane("rl-con-03"),)
        for clock, want in (("2026-12-15T13:29:59Z", "Upcoming"), ("2026-12-15T13:30:01Z", "Due"),
                            ("2026-12-16T04:59:59Z", "Due"), ("2026-12-16T05:00:01Z", "Missed")):
            self.assertEqual(find(self.owed(clock, only), PPI)["state"], want, clock)
        now = at("2026-12-16T05:00:01Z")
        doc = due.report(due.Archive(now), now, lanes=only)  # the committed record was written later, so it is not seen
        self.assertEqual((doc["exit"], doc["missed_unrecorded"]), (8, ["rl-con-03 capture 2026-11"]))
        # The API answered on 2026-12-22 with both months. That is not the release-day edition, so it stays missed.
        self.assertEqual(find(self.owed("2026-12-22T16:00:00Z", only), PPI)["state"], "Missed")

    def test_the_committed_miss_records_match_the_archive(self):
        now = at("2026-12-23T00:00:00Z")
        doc = due.report(due.Archive(now), now)
        self.assertEqual((doc["missed"], doc["missed_unrecorded"], doc["over_miss_limit"]), ("1", [], []))
        self.assertIn("recorded: ", find(doc["acts"], PPI)["note"])

    def test_evidence_after_the_clock_is_not_seen(self):
        rmx = ("rl-con-07-rmx", "capture", "2026-10")
        self.assertEqual(find(self.owed("2026-12-22T15:50:34Z"), rmx)["state"], "Due")
        got = find(self.owed("2026-12-22T15:50:36Z"), rmx)
        self.assertEqual((got["state"], got["done_at"]), ("Done", "2026-12-22T15:50:35.045143Z"))
        ppi = ("rl-con-03", "register", "2026-12")
        self.assertEqual(find(self.owed("2026-12-22T15:51:00Z"), ppi)["state"], "Due")
        self.assertEqual(find(self.owed("2026-12-22T16:10:00Z"), ppi)["state"], "Done")

    def test_real_captures_are_matched_to_the_period_they_hold(self):
        c30 = due.Scheduled("RL-CON-04", "rl-con-04", "2026-10", {**due.c30.RELEASES, "2026-10": "2026-12-01T15:00:00Z"})
        usgs = due.Polled("RL-CON-01", "rl-con-01", "2026-08", due.mis.cutoff, due.after_month)
        msha = due.Polled("RL-CON-08", "rl-con-08", "2026-Q3", due.msha.cutoff, due.msha.cutoff)
        owed = self.owed("2026-12-22T16:00:00Z", (c30, usgs, msha))
        for key, when in ((("rl-con-04", "capture", "2026-10"), "2026-12-01T16:18:33.681749Z"),
                          (("rl-con-01", "capture", "2026-08"), "2026-11-30T00:50:04.302070Z"),
                          (("rl-con-08", "capture", "2026-Q3"), "2026-12-01T21:21:36.432450Z")):
            self.assertEqual((find(owed, key)["state"], find(owed, key)["done_at"]), ("Done", when), key)
        self.assertEqual(find(owed, ("rl-con-01", "capture", "2026-09"))["state"], "NotYetPosted")
        self.assertEqual(find(owed, ("rl-con-08", "capture", "2026-Q4"))["state"], "Upcoming")

    def test_only_an_edition_captured_on_release_day_settles_the_ppi(self):
        october = due.Scheduled("RL-CON-03", "rl-con-03", "2026-10", pl.RELEASES, same_day=True)
        key = ("rl-con-03", "capture", "2026-10")
        # The real October edition was first fetched on 2026-12-06, three weeks after its release.
        self.assertEqual(find(self.owed("2026-12-10T00:00:00Z", (october,)), key)["state"], "Missed")
        manifest, rows = due.ppi.archive_rows()
        planted = []
        for r in rows:  # PLANTED clock: the same verified bytes, as if fetched on release day
            if r["captured_at"].startswith("2026-12-06") and r["method"] == "GET":
                when = at("2026-11-13T15:00:00Z")
                r = dict(r, captured_at=pl.stamp(when), captured_unix_us=int(when.timestamp()) * 1_000_000)
            planted.append(r)
        with patch.object(due.ppi, "archive_rows", lambda: (manifest, planted)):
            self.assertEqual(find(self.owed("2026-12-10T00:00:00Z", (october,)), key)["state"], "Done")

    def test_a_target_with_one_unwitnessed_registration_is_not_registered(self):
        key = ("rl-con-07-rmx", "register", "2026-11")
        only = (lane("rl-con-07-rmx"),)
        self.assertEqual(find(self.owed("2026-12-22T16:10:00Z", only), key)["state"], "Done")
        with tempfile.TemporaryDirectory() as tmp:
            for name in ("rl-con-07-rmx.jsonl", "rl-con-07-rmx.witness.jsonl"):
                shutil.copy(due.FORECASTS / name, tmp)
            sidecar = Path(tmp) / "rl-con-07-rmx.witness.jsonl"
            sidecar.write_bytes(b"".join(sidecar.read_bytes().splitlines(keepends=True)[:-1]))
            here = dict(forecasts=Path(tmp))
            self.assertEqual(find(self.owed("2026-12-22T16:10:00Z", only, **here), key)["state"], "Due")
            self.assertEqual(find(self.owed("2027-01-13T13:30:00Z", only, **here), key)["state"], "Missed")
            self.assertEqual(find(self.owed("2027-01-13T13:30:00Z", only, **here),
                                  ("rl-con-07-rmx", "register", "2026-10"))["state"], "Done")


class MissTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.path = Path(tmp.name) / "tape-ops/misses.jsonl"
        self.lanes = (lane("rl-con-03"),)
        self.now = at("2026-12-17T00:00:00Z")

    def record(self, key=PPI, cause=CAUSE, now=None):
        return due.record_miss(*key, cause, now or self.now, evidence=Nothing(), misses=self.path, lanes=self.lanes)

    def report(self, now=None):
        return due.report(Nothing(), now or self.now, misses=self.path, lanes=self.lanes)

    def test_a_recorded_miss_is_explained_once(self):
        self.assertEqual(self.report()["missed_unrecorded"][-1], " ".join(PPI))
        row = self.record()
        self.assertEqual((row["lane"], row["opened_at"], row["closed_at"]),
                         ("RL-CON-03", "2026-12-15T13:30:00.000000Z", "2026-12-16T05:00:00.000000Z"))
        self.assertNotIn(" ".join(PPI), self.report()["missed_unrecorded"])
        with self.assertRaisesRegex(ValueError, "already recorded"):
            self.record()
        self.assertEqual(len(self.path.read_bytes().splitlines()), 1)
        # Before the record was written, the miss was unexplained.
        self.assertIn(" ".join(PPI), self.report(self.now - TICK)["missed_unrecorded"])

    def test_only_a_missed_act_with_a_cause_can_be_recorded(self):
        for key, cause, error in ((("rl-con-03", "register", "2026-12"), CAUSE, "is Due, not Missed"),
                                  (("rl-con-03", "capture", "2027-09"), CAUSE, "not an act"), (PPI, "  ", "needs a cause")):
            with self.assertRaisesRegex(ValueError, error):
                self.record(key, cause)
        self.assertFalse(self.path.exists())

    def test_an_edited_record_is_an_error(self):
        self.record()
        good = json.loads(self.path.read_bytes())
        for change, error in (({"closed_at": "2026-12-17T05:00:00.000000Z"}, "not a missed act with that window"),
                              ({"target": "2026-12"}, "not a missed act"), ({"cause": ""}, "not a canonical"),
                              ({"lane": "RL-CON-04"}, "not a missed act"), ({"extra": "1"}, "not a canonical")):
            self.path.write_bytes(pl.canonical({**good, **change}) + b"\n")
            with self.assertRaisesRegex(ValueError, error):
                self.report()
        self.path.write_bytes((pl.canonical(good) + b"\n") * 2)
        with self.assertRaisesRegex(ValueError, "recorded twice"):
            self.report()
        self.path.write_bytes(json.dumps(good, indent=None).encode() + b"\n")
        with self.assertRaisesRegex(ValueError, "not a canonical"):
            self.report()

    def test_two_misses_in_six_months_fail_however_well_recorded(self):
        now = at("2027-02-01T00:00:00Z")
        for a in due.acts(Nothing(), now, self.lanes):
            if a["state"] == "Missed":
                self.record(due.key(a), now=now)
        doc = self.report(now)
        self.assertEqual((doc["missed_unrecorded"], doc["over_miss_limit"], doc["exit"]), ([], ["RL-CON-03"], 8))
        self.assertEqual(due.months_later(at("2026-08-31T00:00:00Z"), 6), at("2027-03-03T00:00:00Z"))


class CliTests(unittest.TestCase):
    def run_cli(self, *args):
        out = subprocess.run([sys.executable, "-I", due.__file__, *args], capture_output=True, text=True)
        return out.returncode, out.stdout, out.stderr

    def test_exit_codes_and_output(self):
        code, out, _ = self.run_cli("--now", "2026-12-16T05:00:01Z")
        self.assertEqual(code, 8)
        self.assertIn("missed, no record: rl-con-03 capture 2026-11", out)
        code, out, _ = self.run_cli("--now", "2026-12-15T14:00:00Z", "--json")
        doc = json.loads(out)
        self.assertEqual((code, doc["exit"], doc["schema"]), (4, 4, "tape-due/1"))
        self.assertIn("rl-con-03 capture 2026-11", doc["due_within_3_days"])
        self.assertEqual(self.run_cli("--now", "2026-12-10T00:00:00Z")[0], 0)
        code, out, err = self.run_cli("--now", "yesterday")
        self.assertEqual((code, out), (3, ""))
        self.assertIn("tape_due: ", err)
        self.assertEqual(self.run_cli("--record-miss", *PPI)[0], 2)


if __name__ == "__main__":
    unittest.main()
