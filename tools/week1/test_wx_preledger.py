#!/usr/bin/env python3
"""Tests of the tapes RL-CON-01-WX and RL-CON-02-WX and of their sealed tests (plan P2 §10.3). Run with python3 -I;
none uses the network.

The first registration is made again here from the committed snapshot. December's is planted: its reports are the real
ones, its weather and its capture time are not. test_wx_model.py calculates the forecasts by a second route.
"""

import functools
import json
import math
from pathlib import Path
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import day1_testspec
import test_wx_model as second
import witness
import wx_preledger as wx

ts, pl, msha = wx.ts, wx.pl, wx.msha
d1 = ts.d1
ONE, TWO = wx.BASE
FIRST = ts.FIRST_SNAPSHOT
RECORDED = "2026-12-24T18:00:00Z"  # after the seal's timestamps, before the cutoff


def batches(rows):
    """{(series, protocol): its registration}."""
    return {(r["registration"]["series"], r["registration"]["learning_protocol"]): r["registration"] for r in rows}


class Snapshot(unittest.TestCase):
    def test_a_change_is_taken_from_the_report_that_first_printed_the_month(self):
        def line(table, label, **cells):
            return {"table": table, "label": label, "cells": {k.replace("_", "-")[1:]: v for k, v in cells.items()}}

        lines = [
            # The report for 2020-01 prints 110 and, for the year before, 100. Later both were changed.
            line("2A", "Ohio", m2019_01=[["2019-01", "90"], ["2020-01", "100"], ["2021-01", "50"]],
                 m2020_01=[["2020-01", "110"], ["2020-03", "999"]], m2020_02=[["2020-02", "W"]],
                 m2019_02=[["2019-02", "80"]]),
            line("2B", "Ohio", m2019_01=[["2019-01", "10"]], m2020_01=[["2020-01", "11"]],
                 m2020_02=[["2020-02", "5"]], m2019_02=[["2019-02", "5"]]),
            line("2A", "Iowa", m2019_02=[["2019-02", "80"]], m2020_02=[["2020-02", "0"]]),
            line("2B", "Iowa", m2019_02=[["2019-02", "8"]], m2020_02=[["2020-02", "0"]]),
            line("2A", "Foreign countries", m2019_01=[["2019-01", "5"]], m2020_01=[["2020-01", "6"]]),
            line("2B", "Foreign countries", m2019_01=[["2019-01", "5"]], m2020_01=[["2020-01", "6"]]),
            line("2A", "Utah", m2019_01=[["2019-01", "5"]], m2020_01=[["2020-01", "6"]]),  # not in Table 2b
        ]
        reports = {pl.month(m): m for m in ("2020-01", "2020-02")}
        got = wx.first_changes(lines, reports, (("T2a+T2b", ("T2A", "T2B")),))
        self.assertEqual(got, {"T2a+T2b:Ohio": {pl.month("2020-01"): round(1e6 * math.log(121 / 110))}})
        self.assertEqual((wx.millionths(1, 2), wx.millionths(3, 3)), (-693147, 0))

    def test_the_snapshot_holds_what_the_archive_and_noaa_say(self):
        captured, panels = wx.load_snapshot(FIRST)
        self.assertLess(captured, pl.instant("2026-12-24T16:05:30Z"))
        [row] = [r for r in wx.rows_of(pl.MANIFEST) if r["sha256"] == FIRST]
        self.assertEqual(set(row["derived_from"]), {"USGS-14", "NOAA-NCLIMGRID"})
        self.assertEqual({lane: len(p.series) for lane, p in panels.items()}, {ONE: 79, TWO: 59})
        self.assertEqual({lane: len(wx.series_of(lane)) for lane in panels}, {ONE: 37, TWO: 59})
        # Ohio's change by hand from the vintages, Tables 2a and 2b, for August 2026: what the August report prints.
        cells = {(x["table"], x["label"]): x["cells"] for x in map(json.loads, wx.VINTAGES.read_text().splitlines())}
        now, then = (sum(int([v for at, v in cells[t, "Ohio"][m] if at <= "2026-08"][-1]) for t in ("2A", "2B"))
                     for m in ("2026-08", "2025-08"))
        self.assertAlmostEqual(panels[TWO].changes["T2a+T2b:Ohio"][pl.month("2026-08")], math.log(now / then), places=6)
        month = pl.month("2026-11")
        weather = panels[TWO].weather[month]
        held = wx.calendar.read()["2026-11"]
        self.assertEqual((weather[0], weather[1], weather[2], weather[3]), (19, 4, held["rain"], held["cold"]))

    def test_a_changed_snapshot_is_refused(self):
        [row] = [r for r in wx.rows_of(pl.MANIFEST) if r["sha256"] == FIRST]
        raw = msha.stored_bytes(row, pl.ROOT)
        for wrong, why in (
                (raw.replace(b",\n", b", \n", 1), "canonical"),
                (raw.replace(b"wx-snapshot/1", b"wx-snapshot/2", 1), "canonical"),
                (raw.replace(b'"rain":{\n"Alabama":[', b'"rain":{\n"Alabama":[7,', 1), "does not cover")):
            self.assertNotEqual(wrong, raw)
            with self.subTest(why), self.assertRaisesRegex(ValueError, why):
                wx.read(wrong)
        with self.assertRaisesRegex(pl.Refusal, "no snapshot"):
            wx.load_snapshot("b" * 64)

    def test_keep_stores_the_inputs_once(self):
        with tempfile.TemporaryDirectory() as tmp:
            where = {"root": Path(tmp), "manifest": Path(tmp) / "archive/first-print/MANIFEST.jsonl"}
            where["manifest"].parent.mkdir(parents=True)
            where["manifest"].touch()
            digest, added = wx.keep(**where, now=lambda: pl.instant(RECORDED))
            self.assertEqual((added, wx.keep(**where)), (True, (digest, False)))
            [row] = wx.rows_of(where["manifest"])
            self.assertEqual((row["sha256"], row["derived_from"]), (digest, wx.build()[1]))
            self.assertEqual(wx.load_snapshot(digest, **where)[1][ONE].series, wx.load_snapshot(FIRST)[1][ONE].series)


class Life(unittest.TestCase):
    """Two months of RL-CON-02-WX on a tape of its own."""

    @classmethod
    def setUpClass(cls):
        cls.scratch = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.scratch.cleanup)
        cls.tape = Path(cls.scratch.name) / "rl-con-02-wx.jsonl"
        [row] = [r for r in wx.rows_of(pl.MANIFEST) if r["sha256"] == FIRST]
        book = json.loads(msha.stored_bytes(row, pl.ROOT))
        # A made-up January: December's weather is that of the year before, and Alaska has no figure for a year.
        book["captured_at"], book["weather_months"][1] = "2027-01-10T00:00:00Z", "2026-12"
        for kind in ("rain", "cold"):
            for path in book[kind].values():
                path.append(path[-12])
        path = book["changes"][TWO]["T2a+T2b:Alaska"]
        path[-12:] = [None] * 12
        book["changes"][TWO]["T2a+T2b:Zembla"] = book["changes"][TWO]["T2a+T2b:Ohio"]  # a row USGS never had before
        cls.later = wx.encode(book)
        cls.digests = {FIRST: functools.partial(wx.load_snapshot, FIRST),
                       pl.sha(cls.later): functools.partial(wx.read, cls.later)}
        cls.load = staticmethod(lambda digest: cls.digests[digest]())
        cls.added = cls.register(FIRST, "2026-11", RECORDED)
        cls.rows = wx.read_tape(cls.tape, cls.load)

    @classmethod
    def register(cls, digest, target, recorded, tape=None):
        return wx.append(tape or cls.tape, TWO, digest, target, lambda: pl.instant(recorded), load=cls.load)

    def test_the_rows_are_the_second_calculation_and_carry_the_sealed_test(self):
        self.assertEqual((self.added, len(self.rows)), (118, 118))
        again, got = second.Again(TWO, 2026, 11), batches(self.rows.values())
        test = ts.timeline(TWO)[1][1]
        for protocol, want in ((wx.RULE, again.forecast()), (wx.REFERENCE, again.reference())):
            for series, levels in want.items():
                p = got.pop((series, protocol))
                for q, v in zip(p["quantiles"], levels, strict=True):
                    self.assertAlmostEqual(float(q["value"]), v, delta=6e-7)
                    self.assertEqual(q["weight"], "1.04")
                self.assertEqual((p["information_cutoff"], p["counted"], p["input_snapshot_sha256"]),
                                 ("2027-01-14T00:00:00.000000Z", "Unwitnessed", FIRST))
                self.assertEqual((p["test_spec"], p["test_spec"]["alpha_i"]), (test, "1/360"))
        self.assertEqual(got, {})

    def test_the_next_month_keeps_the_first_months_series(self):
        with tempfile.TemporaryDirectory() as tmp:
            tape = Path(tmp) / self.tape.name
            shutil.copy(self.tape, tape)
            digest = pl.sha(self.later)
            self.assertEqual(self.register(digest, "2026-12", "2027-01-20T00:00:00Z", tape), 116)
            rows = wx.read_tape(tape, self.load).values()
            series = {r["registration"]["series"] for r in rows if r["registration"]["target_period"] == "2026-12"}
            self.assertEqual(set(wx.series_of(TWO)) - series, {"T2a+T2b:Alaska"})
            self.assertNotIn("T2a+T2b:Zembla", series)
            # Repeating it adds nothing; another snapshot for the same month is refused.
            self.assertEqual(self.register(digest, "2026-12", "2027-01-21T00:00:00Z", tape), 0)
            with self.assertRaisesRegex(pl.Refusal, "already registered with different inputs"):
                self.register(FIRST, "2026-12", "2027-01-21T00:00:00Z", tape)

    def test_when_a_forecast_may_be_registered(self):
        new = Path(self.scratch.name) / "other.jsonl"
        # The test was in force from 16:06:57 on 2026-12-24.
        with self.assertRaisesRegex(ValueError, "no witnessed Day-1 record effective at registration"):
            self.register(FIRST, "2026-11", "2026-12-24T16:06:30Z", new)
        with self.assertRaisesRegex(ValueError, "lacks 2026-12's weather"):
            self.register(FIRST, "2026-12", RECORDED, new)
        with self.assertRaisesRegex(ValueError, "unavailable"):
            self.register(pl.sha(self.later), "2026-12", "2027-01-09T00:00:00Z", new)
        late = wx.registrations(TWO, FIRST, "2026-11", pl.instant("2027-01-14T00:00:00Z"), "a" * 64, self.load)
        self.assertEqual({r["registration"]["counted"] for r in late}, {"Late"})
        self.assertFalse(new.exists())

    def test_a_forged_row_is_refused(self):
        lines = self.tape.read_bytes().splitlines()

        def damage(change):
            p = json.loads(lines[0])["registration"]
            change(p)
            with tempfile.TemporaryDirectory() as tmp:
                path = Path(tmp) / self.tape.name
                path.write_bytes(b"\n".join([pl.canonical({"registration": p, "sha256": pl.sha(pl.canonical(p))}),
                                             *lines[1:]]) + b"\n")
                with self.assertRaises(pl.Refusal):
                    wx.read_tape(path, self.load)

        damage(lambda p: p["quantiles"][1].update(value="0.01"))
        damage(lambda p: p["quantiles"][1].update(weight="2"))
        damage(lambda p: p.update(size_receipt=None, test_spec=None))
        damage(lambda p: p.update(recorded_at="2026-12-24T16:06:30.000000Z"))


class Sealed(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = ts.read_tape()

    def test_the_design_is_the_first_registrations_with_a_third_of_its_error(self):
        first = day1_testspec.read_tape()
        self.assertEqual(d1.summary(self.rows), {"records": 2, "amendments": 2, "skill_tests": [ONE, TWO]})
        for lane, base in wx.BASE.items():
            p, q = self.rows[(lane,)]["registration"], first[(base,)]["registration"]
            self.assertEqual((p["alpha_i"], p["alpha_ledger_index"], q["alpha_i"], q["alpha_ledger_index"]),
                             ("1/360", 2, "1/120", 1))
            changed = {k for k in p if k in q and p[k] != q[k]} | p.keys() ^ q.keys()
            self.assertEqual(changed | {"series_per_time_unit"}, {
                "schema", "lane", "owner_ruling", "registrations_tape", "registrations_tape_bytes",
                "registrations_tape_sha256", "first_target", "recorded_at", "information_cutoff",
                "forecaster_protocol", "baseline_protocol", "alpha_family", "size_receipt", "alpha_i",
                "alpha_ledger_index", "critical_value", "power_at_delta_min", "series_per_time_unit", "loss_weight",
                "first_snapshot_sha256"})
            self.assertGreater(float(p["critical_value"]), float(q["critical_value"]))
            self.assertIn(base, p["alpha_family"])
            self.assertTrue(p["owner_ruling"].startswith("none for this registration"))
            self.assertLess(max(float(x) for x in p["power_at_delta_min"].values()), 0.02)

    def test_it_was_sealed_before_any_row_and_witnessed_before_the_cutoff(self):
        for lane in wx.BASE:
            p = self.rows[(lane,)]["registration"]
            self.assertEqual((p["registrations_tape_bytes"], p["first_target"]), (0, "2026-11"))
            self.assertEqual(p["series_per_time_unit"], len(wx.series_of(lane)))
            sealed, amended = ts.timeline(lane)
            self.assertLess(amended[0], pl.instant(p["information_cutoff"]))
            self.assertEqual(amended[1]["nuisance_reestimation_procedure"]["months"], [12, 18])
        with self.assertRaisesRegex(ValueError, "holds rows already"):
            ts.tape_facts(ONE, "x", b"a row")

    def test_a_changed_or_late_seal_is_refused(self):
        def damage(change):
            with tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                for rel in (ts.TAPE, *(path for path, _, _ in ts.TESTED.values()),
                            *(d1.RECEIPTS / f"{lane}.size.json" for lane in ts.TESTED)):
                    (root / rel).parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy(d1.ROOT / rel, root / rel)
                lines = [json.loads(x)["registration"] for x in (root / ts.TAPE).read_bytes().splitlines()]
                change(lines[0], root)
                (root / ts.TAPE).write_bytes(b"".join(
                    pl.canonical({"registration": p, "sha256": pl.sha(pl.canonical(p))}) + b"\n" for p in lines))
                with self.assertRaises(ValueError) as caught:
                    ts.read_tape(root=root)
                return str(caught.exception)

        self.assertIn("does not rebuild", damage(lambda p, _: p.update(alpha_i="1/120")))
        self.assertIn("does not rebuild", damage(lambda p, _: p.update(alpha_ledger_index=1)))
        self.assertIn("does not rebuild", damage(lambda p, _: p.update(first_snapshot_sha256="0" * 64)))
        self.assertIn("at or after", damage(lambda p, _: p.update(recorded_at="2027-01-14T00:00:00.000000Z")))
        with tempfile.TemporaryDirectory() as tmp, self.assertRaisesRegex(ts.Refusal, "no witnessed test"):
            ts.timeline(ONE, root=Path(tmp))

    def test_the_first_registrations_keep_their_own_seal(self):
        for name in ("witness.py", "day1_testspec.py"):
            self.assertNotIn("-WX", (Path(__file__).parent / name).read_text())
        self.assertEqual(sorted(day1_testspec.TESTED), ["RL-CON-01", "RL-CON-02", "RL-CON-03"])
        joined = wx.join(witness)
        self.assertEqual({joined.READERS[lane] for lane in wx.BASE}, {"wx_preledger.py"})
        self.assertEqual(joined.reader(ONE, ts.SCHEMA).TAPE, ts.TAPE)


class Committed(unittest.TestCase):
    def test_the_tapes_replay_and_were_witnessed_in_time(self):
        load = functools.lru_cache(maxsize=16)(wx.load_snapshot)
        for lane, path in wx.TAPES.items():
            rows = wx.read_tape(pl.ROOT / path, load)
            november = [r for r in rows.values() if r["registration"]["target_period"] == "2026-11"]
            self.assertEqual(len(november), 2 * len(wx.series_of(lane)))
            states = wx.join(witness).status(pl.ROOT / path, rows=rows)
            self.assertEqual({s for s, _ in states.values()}, {"Witnessed"})


if __name__ == "__main__":
    unittest.main()
