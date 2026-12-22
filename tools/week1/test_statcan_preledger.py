"""Tests for the RL-CON-07 Statistics Canada forecast tapes. Run with python3 -I; no test touches the network.

The captures are the committed StatCan vector pulls of 2026-11-30 (CA-02 ready-mix sales by province, CA-10 rail
carloadings of cement), both ending September 2026. Known answers are published values read off the JSON by
hand, not through this parser.
"""

import datetime as dt
from decimal import Decimal, localcontext
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("statcan_preledger", Path(__file__).with_name("statcan_preledger.py"))
s = importlib.util.module_from_spec(spec)
spec.loader.exec_module(s)
RMX = "59fcbf07736768d54142099b77a3ceda44bf87f2a4392c31708f24c3069bfb77"  # CA-02, captured 2026-11-30
RAIL = "0c247128147234d97bcfa7c65e6787372da7d93c74bc31ac309cb687e601ee6a"  # CA-10, captured 2026-11-30
RECORDED = s.instant("2026-12-01T22:00:00Z")
TAPE = s.pl.ROOT / "archive/forecasts/rl-con-07-rmx.jsonl"


def ln(a, b):
    with localcontext() as ctx:
        ctx.prec = 50
        return (Decimal(a) / Decimal(b)).ln()


def planted(raw, vector, change):
    """The capture with `change(points)` applied to one vector's data points."""
    items = json.loads(raw)
    for item in items:
        if item["object"]["vectorId"] == vector:
            change(item["object"]["vectorDataPoint"])
    return json.dumps(items).encode()


class StatCanTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rmx_source, _, cls.rmx_raw = s.load_snapshot(RMX)
        cls.rail_source, _, cls.rail_raw = s.load_snapshot(RAIL)
        cls.rmx_latest, cls.rmx = s.histories(cls.rmx_raw, "CA-02")
        cls.rail_latest, cls.rail = s.histories(cls.rail_raw, "CA-10")

    def test_series_sets_follow_the_lane_table(self):
        self.assertEqual((self.rmx_source, self.rail_source), ("CA-02", "CA-10"))
        self.assertEqual(divmod(self.rmx_latest, 12), (2026, 8))  # September 2026
        self.assertEqual(self.rail_latest, self.rmx_latest)
        # Alberta has 15 missing months among the 24 latest, so only three of the four provinces qualify.
        self.assertEqual(set(self.rmx), {"RMX sales:Quebec", "RMX sales:Ontario", "RMX sales:British Columbia"})
        self.assertEqual(set(self.rail), {"Rail cement tonnes:Eastern division", "Rail cement tonnes:Western division"})
        self.assertEqual({len(v) for v in {**self.rmx, **self.rail}.values()}, {12})

    def test_known_answers_from_published_values(self):
        # (October 2025 over October 2024, September 2026 over September 2025).
        want = {
            "RMX sales:Quebec": (ln(183257, 163858), ln(172996, 175446)),
            "RMX sales:Ontario": (ln(179267, 240909), ln(190506, 178366)),
            "RMX sales:British Columbia": (ln(65066, 73817), ln(54250, 64526)),
            "Rail cement tonnes:Eastern division": (ln(135169, 113983), ln(116275, 133648)),
            "Rail cement tonnes:Western division": (ln(125404, 139243), ln(148091, 146288)),
        }
        got = {**self.rmx, **self.rail}
        for sid, (first, last) in want.items():
            self.assertEqual((got[sid][0], got[sid][-1]), (first, last), sid)

    def test_grade_f_and_missing_values_drop_a_series_and_grade_e_does_not(self):
        east = 783548

        def grade(code, period):
            def change(points):
                next(p for p in points if p["refPer"] == period)["statusCode"] = code
            return change

        def missing(period):
            def change(points):
                next(p for p in points if p["refPer"] == period)["value"] = None
            return change

        name = "Rail cement tonnes:Eastern division"
        cases = {"grade F": (grade(8, "2025-03-01"), False), "not available": (grade(1, "2025-03-01"), False),
                 "missing value": (missing("2024-10-01"), False), "grade E": (grade(7, "2025-03-01"), True),
                 "missing before the window": (missing("2024-09-01"), True)}
        for label, (change, kept) in cases.items():
            _, got = s.histories(planted(self.rail_raw, east, change), "CA-10")
            self.assertEqual(name in got, kept, label)
            self.assertIn("Rail cement tonnes:Western division", got, label)

    def test_malformed_captures_are_refused(self):
        items = json.loads(self.rail_raw)
        next(i for i in items if i["object"]["vectorId"] == 783548)["object"]["coordinate"] = "9.48.2.0.0.0.0.0.0.0"
        moved = [i for i in json.loads(self.rail_raw) if i["object"]["vectorId"] != 783691]
        for label, raw, pattern in (
                ("coordinate", json.dumps(items).encode(), "unexpected coordinate"),
                ("missing vector", json.dumps(moved).encode(), "lacks vectors"),
                ("duplicate key", self.rail_raw.replace(b'"status":', b'"status":"x","status":', 1), "duplicate"),
        ):
            with self.assertRaisesRegex((ValueError, s.Refusal), pattern, msg=label):
                s.histories(raw, "CA-10")
        bools = planted(self.rail_raw, 783548, lambda points: points[-1].update(value=True))
        with self.assertRaisesRegex(ValueError, "non-numeric"):
            s.histories(bools, "CA-10")

    def test_protocols(self):
        got = s.predictions([Decimal(x) for x in range(12, 0, -1)])
        self.assertEqual(got, {s.EMPIRICAL: ["2", "6", "11"], s.PERSISTENCE: ["1", "1", "1"]})
        with self.assertRaisesRegex(ValueError, "exactly 12"):
            s.predictions([Decimal(1)] * 11)

    def test_release_times_are_0830_eastern(self):
        utc = dt.timezone.utc
        for (source, target), posted in s.RELEASES.items():
            t = s.instant(posted)
            edt = dt.datetime(2027, 3, 14, tzinfo=utc) <= t < dt.datetime(2027, 11, 7, tzinfo=utc)
            self.assertEqual((t.hour, t.minute), (12 if edt else 13, 30), (source, target))
            year, mon = divmod(s.month(target) + 1, 12)
            self.assertGreater(t, dt.datetime(year, mon + 1, 1, tzinfo=utc))  # after the reference month ends

    def test_registration_rules(self):
        rows = s.registrations(s.LANE, RMX, "2026-10", RECORDED, "0" * 64, s.load_snapshot)
        self.assertEqual(len(rows), 6)
        p = {(r["registration"]["series"], r["registration"]["learning_protocol"]): r["registration"] for r in rows}
        bc = p[("RMX sales:British Columbia", s.PERSISTENCE)]
        want = format(ln(54250, 64526).quantize(Decimal("1e-12")), "f")
        self.assertEqual([q["value"] for q in bc["quantiles"]], [want] * 3)
        self.assertEqual((bc["posted_release_at"], bc["information_cutoff"], bc["counted"]),
                         ("2026-12-14T13:30:00.000000Z", "2026-12-12T13:30:00.000000Z", "Unwitnessed"))
        late = s.registrations(s.LANE, RMX, "2026-10", s.instant("2026-12-12T13:30:00Z"), "0" * 64, s.load_snapshot)
        self.assertEqual({r["registration"]["counted"] for r in late}, {"Late"})
        with self.assertRaisesRegex(ValueError, "no posted release time for table 23-10-0216, 2026-10"):
            s.registrations(s.LANE, RAIL, "2026-10", RECORDED, "0" * 64, s.load_snapshot)
        with self.assertRaisesRegex(ValueError, "month after"):
            s.registrations(s.LANE, RMX, "2026-11", RECORDED, "0" * 64, s.load_snapshot)
        with self.assertRaisesRegex(ValueError, "input unavailable"):
            s.registrations(s.LANE, RMX, "2026-10", s.instant("2026-11-29T00:00:00Z"), "0" * 64, s.load_snapshot)
        with self.assertRaisesRegex(ValueError, "unknown lane"):
            s.registrations("RL-CON-04", RMX, "2026-10", RECORDED, "0" * 64, s.load_snapshot)
        with self.assertRaises(s.Refusal):
            s.load_snapshot("ab" * 32)

    def test_committed_tape_replays_and_tampering_is_refused(self):
        rows = s.read_tape(TAPE, s.load_snapshot)
        lines = TAPE.read_bytes().splitlines(keepends=True)
        self.assertEqual(len(rows), len(lines))
        batch = [r["registration"] for r in rows.values() if r["registration"]["target_period"] == "2026-10"]
        self.assertEqual([r["input_snapshot_sha256"] for r in batch], [RMX] * 6)
        value = s.pl.parse_json(lines[0])["registration"]["quantiles"][0]["value"]
        changed = lines[0].replace(f'"value":"{value}"'.encode(), b'"value":"0"', 1)
        with tempfile.TemporaryDirectory() as tmp:
            for name, body in {"value": [changed] + lines[1:], "incomplete": lines[1:]}.items():
                path = Path(tmp) / f"{name}.jsonl"
                path.write_bytes(b"".join(body))
                with self.assertRaises(s.Refusal, msg=name):
                    s.read_tape(path, s.load_snapshot)

    def test_cli_verifies_the_committed_tape(self):
        out = subprocess.run([sys.executable, "-I", str(Path(s.__file__)), "verify", str(TAPE)],
                             capture_output=True, text=True)
        want = (0, f'{{"verified_rows": {len(TAPE.read_bytes().splitlines())}, "skill_count": 0}}')
        self.assertEqual((out.returncode, out.stdout.strip()), want, out.stderr)


if __name__ == "__main__":
    unittest.main()
