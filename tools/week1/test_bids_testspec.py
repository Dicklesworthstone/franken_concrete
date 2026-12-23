#!/usr/bin/env python3
"""Tests of the sealed test of RL-CON-BID-01 (plan P2 §10.7, ADR-FCST-05). Run with python3 -I; none uses the network.

The sealed rows are the committed ones. The February registration is planted: its bids are Caltrans's own, its capture
time is not.
"""

import functools
import json
from pathlib import Path
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import day1_testspec
import test_bids_preledger as life
import witness

b = life.b
ts, pl = b.ts, b.pl
d1 = ts.d1
FEBRUARY = {"asked": "2027-01-20T17:00:00Z", "before": "2026-12-05", "recorded": "2027-01-20T18:00:00Z"}


def copy_root(tmp):
    root = Path(tmp)
    for rel in (ts.TAPE, ts.TESTED[ts.LANE][0], d1.RECEIPTS / f"{ts.LANE}.size.json"):
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(d1.ROOT / rel, root / rel)
    return root


class Sealed(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = ts.read_tape()
        cls.record = cls.rows[(ts.LANE,)]["registration"]

    def test_the_design_is_the_primary_lanes_in_another_family(self):
        p, q = self.record, day1_testspec.read_tape()[("RL-CON-03",)]["registration"]
        self.assertEqual((p["alpha_i"], p["alpha_ledger_index"], p["delta_min"], p["futility"]), ("1/120", 1, "0.3", None))
        self.assertEqual({k for k in p if p[k] != q[k]} | p.keys() ^ q.keys(), {
            "schema", "lane", "owner_ruling", "registrations_tape", "registrations_tape_bytes",
            "registrations_tape_sha256", "first_target", "recorded_at", "information_cutoff", "forecaster_protocol",
            "baseline_protocol", "alpha_family", "size_receipt"})
        # Both lanes have six series, so both size runs are the same run.
        self.assertEqual(p["size_receipt"]["sha256"], q["size_receipt"]["sha256"])
        self.assertIn("IW-11 experimental", p["alpha_family"])
        self.assertTrue(p["owner_ruling"].startswith("none for this lane"))
        self.assertTrue(p["power_shortfall"])
        self.assertLessEqual(max(float(x) for x in p["power_at_delta_min"].values()), 0.041)

    def test_it_was_sealed_and_witnessed_before_the_first_month(self):
        self.assertEqual((self.record["first_target"], self.record["information_cutoff"]),
                         ("2027-01", "2027-01-01T00:00:00.000000Z"))
        self.assertEqual(d1.summary(self.rows), {"records": 1, "amendments": 1, "skill_tests": [ts.LANE]})
        sealed, amended = ts.timeline()
        self.assertLess(amended[0], pl.instant("2027-01-01T00:00:00Z"))
        self.assertEqual(amended[1]["nuisance_reestimation_procedure"]["months"], [12, 18])
        d1.rerun(self.rows)

    def test_a_changed_or_late_seal_is_refused(self):
        def damage(change):
            with tempfile.TemporaryDirectory() as tmp:
                root = copy_root(tmp)
                lines = [json.loads(x)["registration"] for x in (root / ts.TAPE).read_bytes().splitlines()]
                change(lines[0], root)
                (root / ts.TAPE).write_bytes(b"".join(
                    pl.canonical({"registration": p, "sha256": pl.sha(pl.canonical(p))}) + b"\n" for p in lines))
                with self.assertRaises(pl.Refusal.__mro__[1]) as caught:
                    ts.read_tape(root=root)
                return str(caught.exception)

        self.assertIn("does not rebuild", damage(lambda p, _: p.update(alpha_i="1/40")))
        self.assertIn("does not rebuild", damage(lambda p, _: p.update(alpha_family=self.record["alpha_family"][7:])))
        self.assertIn("at or after", damage(lambda p, _: p.update(recorded_at="2027-01-01T00:00:00.000000Z")))
        receipt = d1.RECEIPTS / f"{ts.LANE}.size.json"
        self.assertIn("does not rebuild", damage(lambda _, root: (root / receipt).write_bytes(
            (root / receipt).read_bytes().replace(b'"critical":5.86', b'"critical":5.85', 1))))
        with tempfile.TemporaryDirectory() as tmp:
            root = copy_root(tmp)
            (root / ts.TAPE).unlink()
            with self.assertRaisesRegex(ValueError, "Day 1 is over"):
                d1.seal([ts.LANE], lambda: pl.instant("2027-01-01T00:00:00Z"), root=root)

    def test_the_primary_lanes_keep_their_own_seal(self):
        self.assertNotIn(ts.LANE, Path(day1_testspec.__file__).read_text())
        self.assertEqual(sorted(day1_testspec.TESTED), ["RL-CON-01", "RL-CON-02", "RL-CON-03"])
        self.assertNotIn(ts.SCHEMA, Path(witness.__file__).read_text())
        self.assertEqual(b.join(witness).reader(ts.LANE, ts.SCHEMA).TAPE, ts.TAPE)


class February(unittest.TestCase):
    """The next registration carries the sealed test."""

    def test_a_later_registration_is_bound_and_cannot_be_unbound(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            where = {"root": root, "manifest": root / "archive/first-print/MANIFEST.jsonl"}
            where["manifest"].parent.mkdir(parents=True)
            where["manifest"].touch()
            tape = root / "rl-con-bid-01.jsonl"
            digest, _ = b.publish(*life.planted(FEBRUARY["asked"], FEBRUARY["before"], first=2021), **where,
                                  now=lambda: pl.instant(FEBRUARY["asked"]))
            load = functools.partial(b.load_snapshot, **where)

            def register(recorded, **how):
                return b.append(tape, digest, "2027-02", lambda: pl.instant(recorded), load=load, **how)

            added = register(FEBRUARY["recorded"])
            rows = [r["registration"] for r in b.read_tape(tape, load).values()]
            self.assertEqual(len(rows), added)
            for p in rows:
                self.assertEqual(p["test_spec"], ts.timeline()[1][1])
                self.assertEqual(p["size_receipt"]["sha256"] if isinstance(p["size_receipt"], dict)
                                 else p["size_receipt"], p["test_spec"]["size_receipt"]["sha256"])
            with self.assertRaisesRegex(pl.Refusal, "different inputs or Day-1 binding"):
                register(FEBRUARY["recorded"], day1=False)
            # A row whose test was changed no longer replays, even with its digest made anew.
            lines = tape.read_bytes().splitlines()
            p = json.loads(lines[0])["registration"]
            p["test_spec"]["alpha_i"] = "1/40"
            lines[0] = pl.canonical({"registration": p, "sha256": pl.sha(pl.canonical(p))})
            tape.write_bytes(b"\n".join(lines) + b"\n")
            with self.assertRaisesRegex(pl.Refusal, "unreproducible"):
                b.read_tape(tape, load)

    def test_a_row_from_before_the_seal_cannot_be_bound(self):
        sealed = ts.timeline()[0][0]
        rows = [{"registration": {"target_period": "2027-01", "counted": "Unwitnessed"}}]
        with self.assertRaisesRegex(pl.Refusal, "no witnessed Day-1 record effective"):
            b.mis.bind_day1(rows, ts.LANE, sealed.replace(year=2025), ts.timeline)


if __name__ == "__main__":
    unittest.main()
