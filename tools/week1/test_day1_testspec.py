"""Tests for the Day-1 TestSpec records (GATE-FCST-01) and their size receipts. Run with python3 -I; offline.

The committed records are archive/forecasts/day1.jsonl, sealed on 2026-12-01 under the owner's FCST-DAY1-SEAL
ruling. Planted copies live in temporary roots, never in the repository.
"""

import datetime as dt
import importlib.util
import json
import math
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("day1_testspec", Path(__file__).with_name("day1_testspec.py"))
d = importlib.util.module_from_spec(spec)
spec.loader.exec_module(d)
UTC = dt.timezone.utc


def copy_root(tmp):
    """A temporary root holding the committed lane tapes, receipts and Day-1 records."""
    root = Path(tmp)
    for rel in [*(t for t, _, _ in d.TESTED.values()), *d.UNTESTED.values(), str(d.TAPE)]:
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(d.ROOT / rel, root / rel)
    shutil.copytree(d.ROOT / d.RECEIPTS, root / d.RECEIPTS)
    return root


def rewrite(root, change):
    """Apply `change` to every Day-1 record and re-digest it, so only the rebuild can refuse it."""
    path = root / d.TAPE
    rows = [json.loads(line) for line in path.read_bytes().splitlines()]
    out = []
    for row in rows:
        p = row["registration"]
        change(p)
        out.append(d.canonical({"registration": p, "sha256": d.sha(d.canonical(p))}) + b"\n")
    path.write_bytes(b"".join(out))


class Day1Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = {k[0]: r["registration"] for k, r in d.read_tape().items() if len(k) == 1}  # records only

    def test_the_committed_records_follow_the_owner_ruling(self):
        self.assertEqual(sorted(self.rows), ["RL-CON-01", "RL-CON-02", "RL-CON-03", "RL-CON-08"])
        for lane in ("RL-CON-01", "RL-CON-02", "RL-CON-03"):
            p = self.rows[lane]
            self.assertEqual((p["claim"], p["test"], p["alpha_i"], p["alpha_ledger_index"], p["delta_min"]),
                             ("SkillTest", "DM-HAC", "1/120", 1, "0.3"), lane)
            self.assertEqual((p["test_family"], p["futility"], p["nuisance_reestimation_months"]),
                             ({"FixedSingleLook": {"analysis_month": 24}}, None, [12, 18]), lane)
            receipt = json.loads((d.ROOT / p["size_receipt"]["path"]).read_bytes())
            self.assertEqual(p["critical_value"], repr(receipt["critical"]))
            self.assertTrue(receipt["calibrated"] and p["critical_value_basis"].startswith("calibrated"))
            self.assertTrue(p["power_shortfall"])  # labelled, not hidden (FX-INF-ALT-01)
            self.assertLess(d.instant(p["recorded_at"]), d.instant(p["information_cutoff"]))
        self.assertEqual({lane: self.rows[lane]["series_per_time_unit"] for lane in d.TESTED},
                         {"RL-CON-01": 38, "RL-CON-02": 59, "RL-CON-03": 6})
        self.assertEqual(self.rows["RL-CON-03"]["information_cutoff"], "2026-12-13T13:30:00.000000Z")
        self.assertEqual(self.rows["RL-CON-08"]["claim"], "NoSkillClaim")
        self.assertNotIn("alpha_i", self.rows["RL-CON-08"])
        tape = d.read_tape()
        for lane in d.TESTED:  # the amendment adds the procedure GATE-FCST-01 names beside the months
            procedure = d.testspec(tape, lane)["nuisance_reestimation_procedure"]
            self.assertEqual(procedure["months"], [12, 18])
            self.assertIn("never to confirm", procedure["data"])
            self.assertIn("no re-estimate changes the test", procedure["use"])
        self.assertNotIn(("RL-CON-08", "amendment"), tape)
        self.assertEqual(d.summary(tape), {"records": 4, "amendments": 3,
                                           "skill_tests": ["RL-CON-01", "RL-CON-02", "RL-CON-03"]})

    def test_a_record_binds_the_tape_prefix_it_sealed(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = copy_root(tmp)
            tape = root / d.TESTED["RL-CON-03"][0]
            with tape.open("ab") as out:  # registrations appended later do not disturb the Day-1 record
                out.write(b'{"later":"row"}\n')
            self.assertEqual(len(d.read_tape(root=root)), 7)
            raw = bytearray(tape.read_bytes())
            raw[100] ^= 1  # but a changed byte inside the sealed prefix does
            tape.write_bytes(bytes(raw))
            with self.assertRaisesRegex(d.Refusal, "does not rebuild"):
                d.read_tape(root=root)

    def test_a_changed_receipt_or_field_is_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = copy_root(tmp)
            path = root / d.RECEIPTS / "RL-CON-02.size.json"
            path.write_bytes(path.read_bytes().replace(b'"power_shortfall":true', b'"power_shortfall":false', 1))
            with self.assertRaisesRegex(d.Refusal, "does not rebuild"):
                d.read_tape(root=root)
        for label, change in {"delta_min": lambda p: p.update(delta_min="0.2") if "delta_min" in p else None,
                              "futility": lambda p: p.update(futility={"checkpoints": [12], "cp_bound": "0.1"})
                              if "futility" in p else None,
                              "cutoff": lambda p: p.update(information_cutoff="2027-06-01T00:00:00.000000Z")}.items():
            with tempfile.TemporaryDirectory() as tmp:
                root = copy_root(tmp)
                rewrite(root, change)
                with self.assertRaisesRegex(d.Refusal, "does not rebuild", msg=label):
                    d.read_tape(root=root)

    def test_a_record_sealed_after_its_cutoff_is_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = copy_root(tmp)
            rewrite(root, lambda p: p.update(recorded_at="2026-12-20T00:00:00.000000Z"))
            with self.assertRaisesRegex(d.Refusal, "at or after the lane's earliest information cutoff"):
                d.read_tape(root=root)

    def test_one_record_per_lane_and_no_seal_after_the_cutoff(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = copy_root(tmp)
            tape = root / d.TAPE
            lines = tape.read_bytes().splitlines(keepends=True)
            amended = [l for l in lines if b'"amends":' in l]
            self.assertEqual(len(amended), 3)
            tape.write_bytes(b"".join(lines + lines[:1]))
            with self.assertRaisesRegex(d.Refusal, "second Day-1 record"):
                d.read_tape(root=root)
            tape.write_bytes(b"".join(lines + amended[-1:]))
            with self.assertRaisesRegex(d.Refusal, "or a second one"):
                d.read_tape(root=root)
            tape.write_bytes(b"".join(l for l in lines if b'"lane":"RL-CON-08"' not in l))
            self.assertEqual(d.seal(["RL-CON-03"], lambda: dt.datetime(2026, 12, 2, tzinfo=UTC), root=root), [])
            with self.assertRaisesRegex(d.Refusal, "Day 1 is over"):
                d.seal(["RL-CON-08"], lambda: dt.datetime(2027, 1, 15, tzinfo=UTC), root=root)
            self.assertEqual(d.seal(["RL-CON-08"], lambda: dt.datetime(2026, 12, 2, tzinfo=UTC), root=root),
                             ["RL-CON-08"])
            self.assertEqual(len(d.read_tape(root=root)), 7)
            tape.write_bytes(b"".join(l for l in lines if l not in amended))  # sealed before the amendments
            rows = d.read_tape(root=root)
            with self.assertRaisesRegex(d.Refusal, "RL-CON-01: .* no nuisance re-estimation procedure"):
                d.summary(rows)
            self.assertEqual(d.seal(["RL-CON-03"], lambda: dt.datetime(2026, 12, 2, tzinfo=UTC), root=root),
                             ["RL-CON-03 amendment"])
            with self.assertRaisesRegex(d.Refusal, "Day 1 is over"):
                d.seal(["RL-CON-01"], lambda: dt.datetime(2026, 12, 15, tzinfo=UTC), root=root)

    def test_an_amendment_follows_its_own_record_and_adds_only_new_fields(self):
        lines = (d.ROOT / d.TAPE).read_bytes().splitlines(keepends=True)
        records = {d.pl.parse_json(l)["registration"]["lane"]: l for l in lines if b'"amends":' not in l}
        amended = {d.pl.parse_json(l)["registration"]["lane"]: l for l in lines if b'"amends":' in l}
        cases = {"without its record": [records["RL-CON-01"], amended["RL-CON-03"]],
                 "before its record": [amended["RL-CON-03"], records["RL-CON-03"]],
                 "does not rebuild": [records["RL-CON-01"], records["RL-CON-03"],
                                      amended["RL-CON-01"].replace(b'"lane":"RL-CON-01"', b'"lane":"RL-CON-03"')]}
        for label, body in cases.items():
            with tempfile.TemporaryDirectory() as tmp:
                root = copy_root(tmp)
                path = root / d.TAPE
                path.write_bytes(b"".join(body))
                if label == "does not rebuild":  # RL-CON-01's amendment, relabelled and re-digested for RL-CON-03
                    rewrite(root, lambda p: None)
                with self.assertRaisesRegex(d.Refusal, "without its record|does not rebuild", msg=label):
                    d.read_tape(root=root)
        for label, change in {"text": lambda p: p["nuisance_reestimation_procedure"].update(months=[12])
                              if "amends" in p else None,
                              "late": lambda p: p.update(recorded_at="2026-12-14T00:00:00.000000Z")
                              if "amends" in p else None}.items():
            with tempfile.TemporaryDirectory() as tmp:
                root = copy_root(tmp)
                rewrite(root, change)
                with self.assertRaisesRegex(d.Refusal, "does not rebuild|at or after", msg=label):
                    d.read_tape(root=root)
        tape = d.read_tape()
        with self.assertRaisesRegex(ValueError, "no test"):
            d.amendment(tape[("RL-CON-08",)], dt.datetime(2026, 12, 2, tzinfo=UTC))
        clash = {**tape, ("RL-CON-03", "amendment"): {"registration": {"delta_min": "9", "extra": 1}}}
        self.assertEqual(d.testspec(clash, "RL-CON-03")["delta_min"], "0.3")
        self.assertEqual(d.testspec(clash, "RL-CON-03")["extra"], 1)

    def test_build_refuses_a_tape_without_both_protocols_or_a_foreign_receipt(self):
        # The prefix the record sealed: later batches repeat every series, so they would hide a dropped row.
        sealed = self.rows["RL-CON-03"]["registrations_tape_bytes"]
        prefix = (d.ROOT / d.TESTED["RL-CON-03"][0]).read_bytes()[:sealed]
        lines = prefix.splitlines(keepends=True)
        self.assertEqual(len(lines), 12)
        receipt = (d.ROOT / self.rows["RL-CON-03"]["size_receipt"]["path"]).read_bytes()
        now = dt.datetime(2026, 12, 2, tzinfo=UTC)
        with self.assertRaisesRegex(ValueError, "forecaster and baseline"):
            d.build("RL-CON-03", b"".join(lines[1:]), receipt, now)
        other = (d.ROOT / self.rows["RL-CON-01"]["size_receipt"]["path"]).read_bytes()  # 38 series, not 6
        with self.assertRaisesRegex(ValueError, "not this lane's"):
            d.build("RL-CON-03", prefix, other, now)
        with self.assertRaisesRegex(ValueError, "no skill claim"):
            d.build("RL-CON-08", (d.ROOT / d.UNTESTED["RL-CON-08"]).read_bytes(), receipt, now)
        foreign = receipt.replace(d.HARNESS_SHA256.encode(), b"ab" * 32, 1)  # another harness made it
        self.assertNotEqual(foreign, receipt)
        with self.assertRaisesRegex(ValueError, "not this lane's"):
            d.build("RL-CON-03", prefix, foreign, now)
        oversized = receipt.replace(b'"fresh_null_within_band":true', b'"fresh_null_within_band":false', 1)
        self.assertNotEqual(oversized, receipt)
        with self.assertRaisesRegex(ValueError, "fails its band"):
            d.build("RL-CON-03", prefix, oversized, now)

    def test_the_seal_deadline_is_the_earliest_cutoff_on_the_tape(self):
        lines = (d.ROOT / d.TESTED["RL-CON-03"][0]).read_bytes().splitlines(keepends=True)
        later = lines[0].replace(b'"information_cutoff":"2026-12-13T13:30:00.000000Z"',
                                 b'"information_cutoff":"2027-01-13T13:30:00.000000Z"', 1)
        self.assertNotEqual(later, lines[0])
        for prefix in (b"".join([later] + lines[1:]), b"".join(lines[1:] + [later])):
            self.assertEqual(d.tape_facts("RL-CON-03", "t", prefix)[1], d.instant("2026-12-13T13:30:00Z"))

    def test_a_sealed_receipt_reruns_from_its_seed(self):
        rows = d.read_tape()
        d.rerun(rows)  # about 2 s a lane: 6 regimes x 3 phases x 10,000 replications; amendments carry no receipt
        sealed = json.loads((d.ROOT / self.rows["RL-CON-03"]["size_receipt"]["path"]).read_bytes())
        self.assertEqual((sealed["months"], sealed["districts_per_month"], sealed["hac_lag"]), (24, 6, 3))
        self.assertEqual((sealed["small_t_fixture"]["time_units"], sealed["small_t_fixture"]["panel_cells"]), (8, 152))
        with tempfile.TemporaryDirectory() as tmp:
            root = copy_root(tmp)
            path = root / self.rows["RL-CON-03"]["size_receipt"]["path"]
            path.write_bytes(path.read_bytes().replace(b'"critical":5.86', b'"critical":5.85', 1))
            with self.assertRaisesRegex(d.Refusal, "does not re-run from its seed: critical$"):
                d.rerun(rows, root=root)

    def test_receipts_come_only_from_the_frozen_harness(self):
        frozen = d.ROOT / d.HARNESS
        self.assertEqual(d.sha(frozen.read_bytes()), d.HARNESS_SHA256)
        self.assertNotEqual(d.sha((d.ROOT / "tools/week1/forecast_size.py").read_bytes()), d.HARNESS_SHA256)
        with tempfile.TemporaryDirectory() as tmp:
            changed = Path(tmp) / frozen.name
            changed.write_bytes(frozen.read_bytes() + b"# edited\n")
            saved, d.HARNESS = d.HARNESS, changed
            try:
                with self.assertRaisesRegex(d.Refusal, "does not hash to its name"):
                    d.receipt_bytes(6)
            finally:
                d.HARNESS = saved

    def test_a_rerun_tolerates_last_bit_float_noise_but_no_changed_count(self):
        sealed = json.loads((d.ROOT / self.rows["RL-CON-03"]["size_receipt"]["path"]).read_bytes())
        self.assertEqual(d.departures(sealed, json.loads(json.dumps(sealed))), [])
        noisy = json.loads(json.dumps(sealed))
        noisy["critical"] = math.nextafter(math.nextafter(sealed["critical"], 9.0), 9.0)  # 2 ulp, as libm may give
        noisy["normal_critical"] *= 1 + 1e-12
        self.assertNotEqual(noisy["critical"], sealed["critical"])
        self.assertEqual(d.departures(sealed, noisy), [])
        moved = json.loads(json.dumps(sealed))
        moved["critical"] *= 1 + 1e-6
        moved["regimes"]["student_t3"]["alternative_rejections"] += 1
        moved["regimes"]["arma_1_1"]["power_shortfall"] = False
        moved["calibrated"] = 1  # a flag is not a number
        self.assertEqual(d.departures(sealed, moved), ["calibrated", "critical", "regimes.arma_1_1.power_shortfall",
                                                       "regimes.student_t3.alternative_rejections"])
        del moved["regimes"]["common_factor"]
        self.assertIn("regimes", d.departures(sealed, moved))

    def test_cli_verifies_the_committed_records(self):
        out = subprocess.run([sys.executable, "-I", str(Path(d.__file__)), "verify"], capture_output=True, text=True)
        want = ('{"records": 4, "amendments": 3, "skill_tests": ["RL-CON-01", "RL-CON-02", "RL-CON-03"], '
                '"receipts_rerun": false}')
        self.assertEqual((out.returncode, out.stdout.strip()), (0, want), out.stderr)


if __name__ == "__main__":
    unittest.main()
