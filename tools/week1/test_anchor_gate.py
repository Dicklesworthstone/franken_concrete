"""Tests for anchor_gate.py (GATE-ANCHOR-01; PX-FCST-01). Run with python3 -I; no test touches the network."""

import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("anchor_gate", Path(__file__).with_name("anchor_gate.py"))
ag = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ag)
EXPECTED = {"no-witness": "Unwitnessed", "late-token": "Unwitnessed", "edited-times": "Refused",
            "borrowed-token": "Refused", "forged-cutoff": "Refused"}


class AnchorGateTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tsa = ag.FixtureTSA()
        cls.receipt = ag.receipt(tsa=cls.tsa)

    def test_every_counted_registration_matches_the_lane_inventory(self):
        inventory = json.loads((ag.FORECASTS / "lanes.json").read_bytes())
        want = {}
        for lane in inventory["lanes"]:
            targets = [t for v in lane["versions"] for t in v["targets"]]
            if targets:
                want[lane["lane"]] = {"registrations": str(sum(int(t["registrations"]) for t in targets)),
                                      "counted": str(sum(int(t["witnessed_before_cutoff"]) for t in targets))}
        self.assertEqual(self.receipt["lanes"], want)
        # Counted again without the readers: one registration per tape line, every one witnessed in time. The first
        # batches are a known answer that cannot change, because the tapes are append-only.
        tapes = [p for p in ag.FORECASTS.glob("rl-con-*.jsonl") if not p.name.endswith(".witness.jsonl")]
        recorded = [row["registration"]["recorded_at"] for p in tapes for row in ag.lines(p)]
        self.assertEqual(sum(int(c["counted"]) for c in want.values()), len(recorded))
        self.assertEqual(sum(at < "2026-12-03" for at in recorded), 392)

    def test_all_planted_backdates_are_uncounted_and_every_control_counts(self):
        plants, controls = self.receipt["plants"], self.receipt["controls"]
        self.assertEqual((self.receipt["planted"], self.receipt["uncounted"]), ("35", "35"))  # 5 on each of 7 tapes
        lanes = sorted(self.receipt["lanes"])
        self.assertEqual(sorted((p["lane"], p["vector"]) for p in plants),
                         sorted((lane, v) for lane in lanes for v in ag.VECTORS))
        for p in plants:
            self.assertEqual(p["verdict"], EXPECTED[p["vector"]], p)
        self.assertEqual(sorted((c["lane"], c["vector"]) for c in controls),
                         sorted((lane, v) for lane in lanes for v in ag.CONTROLS))
        self.assertEqual({c["verdict"] for c in controls}, {"Witnessed"})
        # Each refusal names the defense that held, not an unrelated failure.
        reasons = {p["vector"]: p["reason"] for p in plants if p["lane"] == "RL-CON-03"}
        self.assertIn("recorded times differ", reasons["edited-times"])
        self.assertIn("message imprint", reasons["borrowed-token"])
        self.assertIn("not BLS's published time", reasons["forged-cutoff"])

    def test_a_plant_counts_when_its_defense_is_missing(self):
        # Without the BLS calendar (before this gate found the gap) the forged cutoff is witnessed "on time".
        tape = ag.FORECASTS / "rl-con-03.jsonl"
        real = ag.w.reader

        def lax(lane, schema=None):
            module = real(lane, schema)
            if lane == "RL-CON-03" and schema not in ag.w.SCHEMAS:
                checked = module.registrations

                def trusting(snapshot, target, release, *args):  # whatever release the row names is believed
                    module.RELEASES = {**module.RELEASES, target: module.stamp(release)}
                    return checked(snapshot, target, release, *args)

                module.registrations = trusting
            return module

        with patch.object(ag.w, "reader", lax), tempfile.TemporaryDirectory() as scratch:
            _, verdict, reason = ag.plant(tape, "forged-cutoff", self.tsa, Path(scratch))
        self.assertEqual((verdict, reason), ("Witnessed", None))
        # Outside `trusted()`, a fixture token is refused like any token from an unpinned TSA.
        untrusted = patch.object(ag.FixtureTSA, "trusted", ag.contextlib.nullcontext)
        with tempfile.TemporaryDirectory() as scratch, untrusted:
            _, verdict, reason = ag.plant(tape, "fixture-on-time", self.tsa, Path(scratch))
        self.assertEqual(verdict, "Refused")
        self.assertIn("unknown TSA", reason)

    def test_an_unwitnessed_registration_is_listed_but_not_counted(self):
        tape = ag.FORECASTS / "rl-con-07-rmx.jsonl"
        records = ag.lines(ag.w.witness_path(tape))
        n = len(ag.lines(tape))
        self.assertEqual(len(records), n)
        with tempfile.TemporaryDirectory() as scratch:
            copy = Path(scratch) / tape.name
            copy.write_bytes(tape.read_bytes())
            ag.write(ag.w.witness_path(copy), records[1:])
            self.assertEqual(ag.counted(Path(scratch)),
                             {"RL-CON-07": {"registrations": str(n), "counted": str(n - 1)}})

    def test_counted_restates_the_rule_rather_than_trusting_the_status(self):
        real = ag.w.status

        def late(tape, **kwargs):
            out = real(tape, **kwargs)
            rows = kwargs.get("rows") or ag.w.tape_rows(tape)
            regs = {row["sha256"]: row["registration"] for row in rows.values()}
            return {sha: ("Witnessed", regs[sha]["information_cutoff"]) for sha in out}

        with patch.object(ag.w, "status", late), self.assertRaisesRegex(ag.w.WitnessError, "counted without"):
            ag.counted()


if __name__ == "__main__":
    unittest.main()
