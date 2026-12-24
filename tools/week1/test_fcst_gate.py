"""Tests for fcst_gate.py (GATE-FCST-01). Run with python3 -I; no test touches the network."""

import importlib.util
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("fcst_gate", Path(__file__).with_name("fcst_gate.py"))
fg = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fg)
NAMED = ("RL-CON-01", "RL-CON-02", "RL-CON-03", "RL-CON-08")
BID = "RL-CON-BID-01"
SECOND = ("RL-CON-01-WX", "RL-CON-02-WX")


class FcstGateTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.receipt = fg.receipt(rerun=False)  # test_day1_testspec re-runs the receipts; xtask's test runs it all

    def test_the_named_lanes_are_counted_with_baselines_and_none_late(self):
        lanes = self.receipt["lanes"]
        for lane in (*NAMED, BID, *SECOND):
            f = lanes[lane]
            self.assertEqual((f["counted"], f["late"]), (f["registrations"], "0"), lane)
            self.assertEqual(f["series_with_two_protocols"], f["series"], lane)
            baselines = [p for p in f["protocols"] if "-null0-" in p]
            self.assertEqual(len(baselines), 1, lane)
            self.assertEqual(set(f["protocols"].values()), {f["series"]}, lane)
        tapes = {lane: fg.ag.lines(fg.ag.FORECASTS / f"{lane.lower()}.jsonl") for lane in NAMED}
        self.assertEqual({lane: lanes[lane]["registrations"] for lane in NAMED},
                         {lane: str(len(rows)) for lane, rows in tapes.items()})
        # The batches that stood when the Day-1 tests were sealed; the tapes are append-only, so these cannot change.
        self.assertEqual({lane: sum(r["registration"]["recorded_at"] < "2026-12-03" for r in rows)
                          for lane, rows in tapes.items()},
                         {"RL-CON-01": 76, "RL-CON-02": 118, "RL-CON-03": 12, "RL-CON-08": 166})

    def test_every_day1_row_is_witnessed_before_its_lanes_earliest_cutoff(self):
        day1 = self.receipt["day1"]
        self.assertEqual(sorted(day1), sorted([*NAMED, BID, *SECOND]))
        self.assertEqual(self.receipt["receipts_rerun"], "0")
        rows = [(lane, r) for lane in (*NAMED, BID, *SECOND) for r in day1[lane]["rows"]]
        self.assertEqual(len(rows), 13)
        for lane, r in rows:
            self.assertEqual((r["witness"], r["before_cutoff"]), ("Witnessed", True), (lane, r))
            self.assertEqual(r["information_cutoff"], self.receipt["lanes"][lane]["earliest_cutoff"], lane)
        # Each tested lane's TestSpec carries the amendment's procedure; RL-CON-08's claims nothing.
        for lane in (*NAMED[:3], BID, *SECOND):
            self.assertEqual(day1[lane]["testspec"]["nuisance_reestimation_procedure"]["months"], [12, 18])
        self.assertEqual(day1["RL-CON-08"]["testspec"]["claim"], "NoSkillClaim")

    def test_a_day1_row_without_its_token_is_reported_unwitnessed(self):
        with tempfile.TemporaryDirectory() as scratch:
            copy = Path(scratch) / "forecasts"
            shutil.copytree(fg.ag.FORECASTS, copy)
            torn = {"RL-CON-02": "day1.witness.jsonl", BID: "day1-iw11.witness.jsonl",
                    SECOND[1]: "day1-wx.witness.jsonl"}
            for lane, name in torn.items():
                amendment = next(r for r in self.receipt["day1"][lane]["rows"] if r["kind"] == "amendment")
                kept = [r for r in fg.ag.lines(copy / name) if r["registration_sha256"] != amendment["sha256"]]
                fg.ag.write(copy / name, kept)
            day1 = fg.receipt(copy, rerun=False)["day1"]
        for lane in torn:
            got = {r["kind"]: (r["witness"], r["before_cutoff"]) for r in day1[lane]["rows"]}
            self.assertEqual(got, {"record": ("Witnessed", True), "amendment": ("Unwitnessed", False)}, lane)

    def test_a_registration_without_its_token_is_listed_but_not_counted(self):
        with tempfile.TemporaryDirectory() as scratch:
            copy = Path(scratch) / "forecasts"
            shutil.copytree(fg.ag.FORECASTS, copy)
            witness = copy / "rl-con-08.witness.jsonl"
            fg.ag.write(witness, fg.ag.lines(witness)[1:])
            lane = fg.registered(copy)["RL-CON-08"]
        self.assertEqual((lane["registrations"], lane["counted"], lane["late"]), ("166", "165", "0"))

    def test_the_replay_and_the_count_must_cover_the_same_registrations(self):
        real = fg.ag.counted

        def short(directory):
            out = real(directory)
            out["RL-CON-03"] = {"registrations": "11", "counted": "11"}
            return out

        n = len(fg.ag.lines(fg.ag.FORECASTS / "rl-con-03.jsonl"))
        with patch.object(fg.ag, "counted", short), \
                self.assertRaisesRegex(fg.w.WitnessError, f"{n} rows replayed, 11 "):
            fg.registered()

    def test_a_day1_row_is_in_time_only_by_the_restated_rule(self):
        real = fg.w.status

        def at_cutoff(tape, **kwargs):  # a status that calls a token minted at the cutoff Witnessed
            rows = fg.SEALED[tape.name].read_tape(tape)
            cutoffs = {row["sha256"]: row["registration"]["information_cutoff"] for row in rows.values()}
            return {sha: (state, cutoffs[sha]) for sha, (state, _) in real(tape, **kwargs).items()}

        with patch.object(fg.w, "status", at_cutoff):
            records, _ = fg.day1(rerun=False)
        rows = [r for lane in records.values() for r in lane["rows"]]
        self.assertEqual({(r["witness"], r["before_cutoff"]) for r in rows}, {("Witnessed", False)})

    def test_rerun_runs_once_over_the_rows_and_counts_the_skill_tests(self):
        calls = []
        one, two, three = (patch.object(d1, "rerun", lambda rows: calls.append(len(rows))) for d1 in fg.SEALED.values())
        with one, two, three:
            _, reran = fg.day1(rerun=True)
        self.assertEqual((calls, reran), ([7, 2, 4], 6))

        def refuse(rows):
            raise fg.d1.Refusal(222, "RL-CON-01: the size receipt does not re-run from its seed: power")

        with patch.object(fg.d1, "rerun", refuse), self.assertRaisesRegex(fg.d1.Refusal, "does not re-run"):
            fg.day1(rerun=True)

    def test_late_means_recorded_at_or_after_the_cutoff_and_must_match_the_tape_marker(self):
        def row(sha, series, protocol, recorded, cutoff, marker):
            return {"sha256": sha, "registration": {
                "lane": "X", "series": series, "learning_protocol": protocol, "counted": marker,
                "recorded_at": recorded, "information_cutoff": cutoff}}

        c1, c2 = "2026-12-13T13:30:00.000000Z", "2027-01-14T11:30:00.000000Z"
        facts = fg.lane_facts({"a": row("a", "s", "p-null0-v1", c1, c1, "Late"),
                               "b": row("b", "s", "p-v1", "2026-12-13T13:29:59.999999Z", c1, "Unwitnessed"),
                               "c": row("c", "t", "p-v1", c1, c2, "Unwitnessed")})["X"]
        self.assertEqual(facts, {"registrations": "3", "late": "1", "series": "2", "series_with_two_protocols": "1",
                                 "earliest_cutoff": c1, "protocols": {"p-null0-v1": "1", "p-v1": "2"}})
        with self.assertRaisesRegex(fg.w.WitnessError, "marked 'Unwitnessed' but recorded at or after"):
            fg.lane_facts({"a": row("a", "s", "p", c1, c1, "Unwitnessed")})
        with self.assertRaisesRegex(fg.w.WitnessError, "marked 'Late' but recorded before"):
            fg.lane_facts({"b": row("b", "s", "p", "2026-12-13T13:29:59.000000Z", c1, "Late")})


if __name__ == "__main__":
    unittest.main()
