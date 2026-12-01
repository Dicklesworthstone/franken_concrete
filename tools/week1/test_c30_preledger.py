"""Tests for the RL-CON-04 Census C30 forecast tape. Run with python3 -I; no test touches the network.

The capture is the committed C30 release of 2026-12-01 (October 2026 data). Known answers are published Table 1
cells read by hand, not through this parser.
"""

import datetime as dt
from decimal import Decimal, localcontext
import importlib.util
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("c30_preledger", Path(__file__).with_name("c30_preledger.py"))
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
SNAP = "fc39f533221e43a82152181abe171027259ee1c7b0daa9daee59e39d5366f7d8"  # release of 2026-12-01
OLD = "973ceaea1de831c3"  # release of 2026-11-02 (September data), captured 2026-11-30
RECORDED = c.instant("2026-12-01T21:00:00Z")
TAPE = c.pl.ROOT / "archive/forecasts/rl-con-04.jsonl"


def ln(a, b):
    with localcontext() as ctx:
        ctx.prec = 50
        return (Decimal(a) / Decimal(b)).ln()


def changes(*levels):
    return [ln(b, a) for a, b in zip(levels, levels[1:])]


class C30Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.captured, cls.raw = c.load_snapshot(SNAP)
        cls.latest, cls.series = c.histories(cls.raw)

    def test_known_answers_pick_the_right_section_and_months(self):
        self.assertEqual(divmod(self.latest, 12), (2026, 9))  # October 2026
        self.assertEqual(len(self.series), 7)
        # June to October 2026, Table 1 (millions of dollars, SAAR).
        self.assertEqual(self.series["C30:Commercial"], changes(123315, 123691, 123177, 122856, 122210))
        self.assertEqual(self.series["C30:Office"], changes(138562, 146933, 155937, 163851, 170901))  # all owners
        self.assertEqual(self.series["C30:Residential"], changes(894328, 878544, 887983, 851307, 877659))
        self.assertEqual(self.series["C30:Private nonresidential"], changes(758852, 771564, 783498, 792870, 800505))
        self.assertEqual(self.series["C30:Public"], changes(546378, 546027, 547719, 547881, 550256))
        self.assertEqual(self.series["C30:Highway and street"], changes(151992, 151202, 150670, 150291, 149970))
        self.assertEqual(self.series["C30:Manufacturing"], changes(171232, 169908, 169491, 169486, 168637))

    def test_protocols(self):
        got = c.predictions([Decimal(x) for x in ("0.3", "-0.1", "0.2", "0.1")])
        self.assertEqual(got, {c.EMPIRICAL: ["-0.1", "0.1", "0.3"], c.ZERO: ["0", "0", "0"]})
        with self.assertRaisesRegex(ValueError, "exactly 4"):
            c.predictions([Decimal(1)] * 5)

    def test_release_times_are_10_am_eastern(self):
        for target, posted in c.RELEASES.items():
            t = c.instant(posted)
            utc = dt.timezone.utc
            edt = dt.datetime(2027, 3, 14, tzinfo=utc) <= t < dt.datetime(2027, 11, 7, tzinfo=utc)
            self.assertEqual((t.hour, t.minute), (14 if edt else 15, 0), target)
            year, mon = divmod(c.month(target), 12)
            self.assertGreater(t, dt.datetime(year, mon + 1, 1, tzinfo=utc))  # after the reference month starts

    def test_registration_rules(self):
        rows = c.registrations(c.LANE, SNAP, "2026-11", RECORDED, "0" * 64, c.load_snapshot)
        self.assertEqual(len(rows), 14)
        p = rows[0]["registration"]
        self.assertEqual((p["posted_release_at"], p["information_cutoff"], p["counted"]),
                         ("2027-01-04T15:00:00.000000Z", "2027-01-02T15:00:00.000000Z", "Unwitnessed"))
        at_cutoff = c.instant("2027-01-02T15:00:00Z")
        late = c.registrations(c.LANE, SNAP, "2026-11", at_cutoff, "0" * 64, c.load_snapshot)
        self.assertEqual({r["registration"]["counted"] for r in late}, {"Late"})
        with self.assertRaisesRegex(ValueError, "month after"):
            c.registrations(c.LANE, SNAP, "2026-12", RECORDED, "0" * 64, c.load_snapshot)
        with self.assertRaisesRegex(ValueError, "unknown lane"):
            c.registrations("RL-CON-01", SNAP, "2026-11", RECORDED, "0" * 64, c.load_snapshot)
        with self.assertRaises(c.Refusal):
            c.load_snapshot("ab" * 32)

    def test_a_target_without_a_posted_release_is_refused(self):
        manifest = c.pl.MANIFEST.read_text().splitlines()
        old = next(c.parse_json(l)["sha256"] for l in manifest if c.parse_json(l)["sha256"].startswith(OLD))
        with self.assertRaisesRegex(ValueError, "no posted release time for 2026-10"):
            c.registrations(c.LANE, old, "2026-10", RECORDED, "0" * 64, c.load_snapshot)

    def test_committed_tape_replays_and_tampering_is_refused(self):
        rows = c.read_tape(TAPE, c.load_snapshot)
        self.assertEqual(len(rows), 14)
        self.assertEqual({r["registration"]["input_snapshot_sha256"] for r in rows.values()}, {SNAP})
        lines = TAPE.read_bytes().splitlines(keepends=True)
        value = c.parse_json(lines[0])["registration"]["quantiles"][2]["value"]
        with tempfile.TemporaryDirectory() as tmp:
            changed = lines[0].replace(f'"value":"{value}"'.encode(), b'"value":"1"', 1)
            for name, body in {"value": [changed] + lines[1:], "incomplete": lines[:-1]}.items():
                path = Path(tmp) / f"{name}.jsonl"
                path.write_bytes(b"".join(body))
                with self.assertRaises(c.Refusal, msg=name):
                    c.read_tape(path, c.load_snapshot)

    def test_cli_verifies_the_committed_tape(self):
        out = subprocess.run([sys.executable, "-I", str(Path(c.__file__)), "verify", str(TAPE)],
                             capture_output=True, text=True)
        want = (0, '{"verified_rows": 14, "skill_count": 0}')
        self.assertEqual((out.returncode, out.stdout.strip()), want, out.stderr)


if __name__ == "__main__":
    unittest.main()
