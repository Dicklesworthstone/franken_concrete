"""Tests for the RL-CON-01/02 USGS MIS forecast tapes. Run with python3 -I; no test touches the network.

The capture is the committed August 2026 MIS workbook (archive/first-print/2026-11-30/USGS-14). Known answers are
published cells read off the sheets by hand, not through this parser.
"""

import datetime as dt
from decimal import Decimal, localcontext
import importlib.util
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("mis_preledger", Path(__file__).with_name("mis_preledger.py"))
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
SNAP = "1b3039d2c193495b81f37a4cd70ee47008094a7e524607fcbe14ae0541f79a69"  # mis-202608-cemen.xlsx
RECORDED = m.instant("2026-12-01T21:00:00Z")
TAPES = {lane: m.ROOT / f"archive/forecasts/{lane.lower()}.jsonl" for lane in ("RL-CON-01", "RL-CON-02")}


def ln(a, b):
    with localcontext() as ctx:
        ctx.prec = 50
        return (Decimal(a) / Decimal(b)).ln()


class MisTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.captured, cls.raw = m.load_snapshot(SNAP)
        cls.latest, cls.s1 = m.histories(cls.raw, "RL-CON-01")
        latest2, cls.s2 = m.histories(cls.raw, "RL-CON-02")
        assert latest2 == cls.latest

    def test_footnote_superscripts_are_dropped_from_labels_and_years(self):
        rows = m.sheets(self.raw)["T1AP1"]
        self.assertEqual(rows[2][1], "2026")
        labels = [r[0] for r in rows if r]
        self.assertIn("Florida", labels)
        self.assertIn("U.S. total", labels)
        self.assertNotIn("Floridae", labels)

    def test_series_sets_follow_the_lane_table(self):
        self.assertEqual(divmod(self.latest, 12), (2026, 7))  # August 2026
        t1a = [k for k in self.s1 if k.startswith("T1a:")]
        t4 = [k for k in self.s1 if k.startswith("T4:")]
        self.assertEqual(len(t1a), 20)  # 19 origin districts and the U.S. total
        self.assertIn("T1a:U.S. total", self.s1)
        self.assertEqual(len(t4), 18)  # 19 districts, Puerto Rico withheld (W); Table 4 prints no national total
        self.assertNotIn("T4:Puerto Rico", self.s1)
        self.assertFalse([k for k in self.s1 if any(w in k for w in ("Imports", "subtotal", "Grand"))])
        self.assertEqual(len(self.s2), 59)  # 58 destinations and the total
        self.assertIn("T2a+T2b:Total shipments", self.s2)
        self.assertNotIn("T2a+T2b:Foreign countries", self.s2)
        self.assertEqual({len(v) for v in {**self.s1, **self.s2}.values()}, {8})

    def test_known_answers_from_published_cells(self):
        us = self.s1["T1a:U.S. total"]
        self.assertEqual(us[0], ln(4880757, 4542016))  # January 2026 over January 2025
        self.assertEqual(us[-1], ln(8055614, 7901477))  # August
        # Tables 2a + 2b, August 2026 over August 2025.
        self.assertEqual(self.s2["T2a+T2b:Alabama"][-1], ln(5854 + 128127, 2105 + 135804))
        self.assertEqual(self.s2["T2a+T2b:Total shipments"][-1], ln(3955753 + 5909570, 3152693 + 6432345))

    def test_protocols(self):
        got = m.predictions([Decimal(x) for x in "5 1 4 2 8 3 7 6".split()])
        self.assertEqual(got, {m.EMPIRICAL: ["1", "4", "8"], m.PERSISTENCE: ["6", "6", "6"]})
        ten = m.predictions([Decimal(x) for x in range(10, 0, -1)])
        self.assertEqual(ten[m.EMPIRICAL], ["1", "5", "9"])
        self.assertEqual(m.predictions([Decimal("0.1234567890125")] * 6)[m.PERSISTENCE][0], "0.123456789012")
        with self.assertRaisesRegex(ValueError, "at least 6"):
            m.predictions([Decimal(1)] * 5)

    def test_cutoff_is_the_45th_day_after_the_reference_month(self):
        for target, want in [("2026-10", "2026-12-15"), ("2026-12", "2027-02-14"), ("2027-02", "2027-04-14")]:
            self.assertEqual(m.cutoff(target), dt.datetime.fromisoformat(want + "T00:00:00+00:00"))

    def test_registration_rules(self):
        rows = m.registrations("RL-CON-01", SNAP, "2026-10", RECORDED, "0" * 64, m.load_snapshot)
        self.assertEqual(len(rows), 76)
        p = {(r["registration"]["series"], r["registration"]["learning_protocol"]): r["registration"] for r in rows}
        us = p[("T1a:U.S. total", m.PERSISTENCE)]
        want = format(ln(8055614, 7901477).quantize(Decimal("1e-12")), "f")
        self.assertEqual([q["value"] for q in us["quantiles"]], [want] * 3)
        self.assertEqual((us["information_cutoff"], us["counted"], us["posted_release_at"]),
                         ("2026-12-15T00:00:00.000000Z", "Unwitnessed", None))
        self.assertTrue(all(r["sha256"] == m.sha(m.canonical(r["registration"])) for r in rows))
        late = m.registrations("RL-CON-01", SNAP, "2026-10", m.instant("2026-12-15T00:00:00Z"), "0" * 64,
                               m.load_snapshot)
        self.assertEqual({r["registration"]["counted"] for r in late}, {"Late"})
        for target in ("2026-08", "2026-12"):
            with self.assertRaisesRegex(ValueError, "1 to 3 months"):
                m.registrations("RL-CON-01", SNAP, target, RECORDED, "0" * 64, m.load_snapshot)
        after = lambda d: (m.instant("2026-12-16T00:00:00Z"), self.raw)
        with self.assertRaisesRegex(ValueError, "input unavailable"):
            m.registrations("RL-CON-01", SNAP, "2026-10", m.instant("2026-12-20T00:00:00Z"), "0" * 64, after)
        with self.assertRaisesRegex(ValueError, "input unavailable"):
            m.registrations("RL-CON-01", SNAP, "2026-10", m.instant("2026-11-29T00:00:00Z"), "0" * 64,
                            m.load_snapshot)
        with self.assertRaisesRegex(ValueError, "unknown lane"):
            m.registrations("RL-CON-03", SNAP, "2026-10", RECORDED, "0" * 64, m.load_snapshot)
        with self.assertRaises(m.Refusal):
            m.load_snapshot("ab" * 32)

    def test_committed_tapes_replay_from_the_capture(self):
        for lane, n in (("RL-CON-01", 76), ("RL-CON-02", 118)):
            rows = m.read_tape(TAPES[lane], m.load_snapshot)
            regs = [r["registration"] for r in rows.values()]
            first, later = regs[:n], regs[n:]
            self.assertEqual({(p["lane"], p["target_period"], p["input_snapshot_sha256"]) for p in first},
                             {(lane, "2026-10", SNAP)})
            self.assertNotIn("2026-10", {p["target_period"] for p in later})
            self.assertTrue(all(m.instant(p["recorded_at"]) < m.instant(p["information_cutoff"]) for p in regs))
            # October was recorded before the test was sealed. Every month since must name the lane's own test.
            self.assertFalse(any("test_spec" in p for p in first))
            self.assertTrue(later and all(p["lane"] == p["test_spec"]["lane"] == lane for p in later))

    def test_tampered_tapes_are_refused(self):
        lines = TAPES["RL-CON-01"].read_bytes().splitlines(keepends=True)
        value = m.parse_json(lines[0])["registration"]["quantiles"][1]["value"]
        plants = {
            "unreproducible": [lines[0].replace(f'"value":"{value}"'.encode(), b'"value":"0.5"', 1)] + lines[1:],
            "incomplete": lines[1:],
            "duplicate": lines + lines[:1],
            "noncanonical": [lines[0].replace(b'{"registration":', b'{ "registration":', 1)] + lines[1:],
        }
        with tempfile.TemporaryDirectory() as tmp:
            for name, body in plants.items():
                path = Path(tmp) / f"{name}.jsonl"
                path.write_bytes(b"".join(body))
                with self.assertRaises(m.Refusal, msg=name) as caught:
                    m.read_tape(path, m.load_snapshot)
                self.assertIn("FCONC-REF-222", str(caught.exception))

    def test_append_is_idempotent_and_refuses_new_inputs_for_a_registered_target(self):
        fake = lambda digest: (self.captured, self.raw)
        clock = lambda: RECORDED
        with tempfile.TemporaryDirectory() as tmp:
            tape = Path(tmp) / "t.jsonl"
            self.assertEqual(m.append(tape, "RL-CON-02", SNAP, "2026-10", clock, load=fake), 118)
            self.assertEqual(m.append(tape, "RL-CON-02", SNAP, "2026-10", clock, load=fake), 0)
            with self.assertRaises(m.Refusal):
                m.append(tape, "RL-CON-02", "ab" * 32, "2026-10", clock, load=fake)
            self.assertEqual(len(m.read_tape(tape, fake)), 118)

    def test_day1_appends_to_the_original_lane_and_retries_at_its_original_clock(self):
        with tempfile.TemporaryDirectory() as tmp:
            for lane, count in (("RL-CON-01", 76), ("RL-CON-02", 118)):
                with self.subTest(lane=lane):
                    path = Path(tmp) / TAPES[lane].name
                    prefix = b"".join(TAPES[lane].read_bytes().splitlines(keepends=True)[:count])  # October alone
                    path.write_bytes(prefix)
                    (base_at, base), (amended_at, _) = m.pl.day1_timeline(lane)
                    # The earlier, already recorded target cannot be upgraded on retry.
                    with self.assertRaisesRegex(m.Refusal, "different inputs or Day-1"):
                        m.append(path, lane, SNAP, "2026-10", lambda: amended_at, day1=True)
                    self.assertEqual(path.read_bytes(), prefix)
                    self.assertEqual(m.append(path, lane, SNAP, "2026-11", lambda: base_at, day1=True), count)
                    original = path.read_bytes()
                    self.assertTrue(original.startswith(prefix))
                    self.assertEqual(m.append(path, lane, SNAP, "2026-11", lambda: amended_at, day1=True), 0)
                    self.assertEqual(path.read_bytes(), original)
                    rows = list(m.read_tape(path, m.load_snapshot).values())
                    self.assertEqual(len(rows), count * 2)
                    for row in rows[count:]:
                        reg = row["registration"]
                        self.assertEqual(reg["test_spec"], base)
                        self.assertEqual(reg["size_receipt"], base["size_receipt"]["sha256"])
                        self.assertEqual(reg["counted"], "Unwitnessed")

    def test_day1_refuses_early_late_and_mismatched_binding(self):
        lane = "RL-CON-01"
        (base_at, base), (amended_at, amended) = m.pl.day1_timeline(lane)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "test.jsonl"
            for at in (base_at - dt.timedelta(microseconds=1), m.cutoff("2026-10")):
                with self.assertRaises(m.Refusal):
                    m.append(path, lane, SNAP, "2026-10", lambda: at, day1=True)
                self.assertFalse(path.exists())
            self.assertEqual(m.append(path, lane, SNAP, "2026-10", lambda: amended_at, day1=True), 76)
            original = path.read_bytes()
            first, rest = original.split(b"\n", 1)
            reg = m.parse_json(first)["registration"]
            self.assertEqual(reg["test_spec"], amended)
            with self.assertRaisesRegex(m.Refusal, "preserve"):
                m.append(path, lane, SNAP, "2026-11", lambda: amended_at)
            self.assertEqual(path.read_bytes(), original)
            other = m.pl.day1_timeline("RL-CON-02")[-1][1]
            for spec, digest in ((base, reg["size_receipt"]), (other, other["size_receipt"]["sha256"]),
                                 (amended, "0" * 64)):
                changed = {**reg, "test_spec": spec, "size_receipt": digest}
                row = {"registration": changed, "sha256": m.sha(m.canonical(changed))}
                path.write_bytes(m.canonical(row) + b"\n" + rest)
                with self.assertRaisesRegex(m.Refusal, "FCONC-REF-222"):
                    m.read_tape(path, m.load_snapshot)

    def test_cli_verifies_the_committed_tapes(self):
        for lane in ("RL-CON-01", "RL-CON-02"):
            n = len(TAPES[lane].read_bytes().splitlines())
            out = subprocess.run([sys.executable, "-I", str(Path(m.__file__)), "verify", str(TAPES[lane])],
                                 capture_output=True, text=True)
            self.assertEqual((out.returncode, out.stdout.strip()),
                             (0, f'{{"verified_rows": {n}, "skill_count": 0}}'), out.stderr)


if __name__ == "__main__":
    unittest.main()
