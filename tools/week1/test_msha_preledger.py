"""Tests for the RL-CON-08 MSHA mill-hours forecast tape. Run with python3 -I; no test touches the network.

The input is the committed extract of 2026-12-01 (archive/first-print/2026-12-01/MSHA-02/94ba6846...). Its parent
MinesProdQuarterly.zip (54 MB) lives only in the local store, so the rebuild test runs where $BIG_SCRATCH holds it
and is skipped elsewhere. Known answers are extract lines read by hand.
"""

import datetime as dt
from decimal import Decimal, localcontext
import importlib.util
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import zipfile

spec = importlib.util.spec_from_file_location("msha_preledger", Path(__file__).with_name("msha_preledger.py"))
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
EXTRACT = "94ba6846bcf682f43c129c94f46ad52dd4ea4cb94cce747fadbd82f18bfb9ccd"
PRODQ = "707cc28b158bd041a656adc241640e0e18dbf7695d131c0d1cd0a7fce68478cc"  # MSHA-02, local store
MINES = "5dd42964cebb3b4865aa7a30760e0c09c7b66fdf8400686aa99aea623b2cf35c"  # MSHA-01, committed
RECORDED = m.instant("2026-12-01T22:00:00Z")
TAPE = m.pl.ROOT / "archive/forecasts/rl-con-08.jsonl"
MINES_COLS = ["MINE_ID", "CURRENT_MINE_TYPE", "CURRENT_MINE_STATUS", "PRIMARY_SIC_CD"]


def ln(a, b):
    with localcontext() as ctx:
        ctx.prec = 50
        return (Decimal(a) / Decimal(b)).ln()


def zipped(name, text):
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w") as z:
        z.writestr(name, text)
    return buf.getvalue()


def prodq_line(mine, subunit, year, qtr, hours):
    return (f'"{mine}"|"Plant"|"AL"|"{subunit}"|"SUBUNIT"|{year}|{qtr}|{year}|{qtr}|10|{hours}|0|"M"\r\n').encode()


class MshaTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.captured, cls.raw = m.load_snapshot(EXTRACT)
        cls.latest, cls.series = m.histories(cls.raw)

    def test_the_extract_covers_the_83_active_cement_facilities(self):
        mines = (m.pl.ROOT / "archive/first-print/2026-12-01/MSHA-01" / MINES / "Mines.zip").read_bytes()
        ids = m.facilities(mines)
        self.assertEqual(len(ids), 83)  # the plan's "83 active Facility IDs"
        self.assertIn("0100016", ids)  # Demopolis, Alabama
        self.assertEqual(m.label(self.latest), "2026-Q3")
        self.assertEqual(len(self.series), 83)
        self.assertEqual({k.removeprefix("MSHA mill hours:") for k in self.series}, ids)
        self.assertEqual(self.captured, m.instant("2026-12-01T21:21:36.432450Z"))  # the later parent, ProdQ

    def test_known_answers_from_extract_lines(self):
        demopolis = self.series["MSHA mill hours:0100016"]
        self.assertEqual(len(demopolis), 8)
        self.assertEqual(demopolis[0], ln(55331, 59140))  # 2024-Q4 over 2023-Q4
        self.assertEqual(demopolis[-1], ln(60390, 60648))  # 2026-Q3 over 2025-Q3

    def test_derive_keeps_only_mill_lines_of_active_cement_facilities(self):
        mines = zipped("Mines.txt", "|".join(MINES_COLS) + "\r\n" + "\r\n".join([
            '"0000001"|"Facility"|"Active"|"324100"', '"0000002"|"Facility"|"Abandoned"|"324100"',
            '"0000003"|"Surface"|"Active"|"324100"', '"0000004"|"Facility"|"Active"|"142900"']) + "\r\n")
        lines = [prodq_line(mine, sub, 2026, 3, 100) for mine in ("0000001", "0000002", "0000003", "0000004")
                 for sub in ("30", "03")]
        prodq = zipped("MinesProdQuarterly.txt", m.COLUMNS + b"\r\n" + b"".join(lines))
        self.assertEqual(m.derive(prodq, mines), m.COLUMNS + b"\r\n" + prodq_line("0000001", "30", 2026, 3, 100))
        with self.assertRaisesRegex(ValueError, "header"):
            m.derive(zipped("MinesProdQuarterly.txt", b"MINE_ID|X\r\n"), mines)
        with self.assertRaisesRegex(ValueError, "column count"):
            m.derive(zipped("MinesProdQuarterly.txt", m.COLUMNS + b"\r\n" + b'"0000001"|"30"\r\n'), mines)
        with self.assertRaisesRegex(ValueError, "members"):
            m.derive(zipped("Other.txt", m.COLUMNS + b"\r\n"), mines)

    def test_the_committed_extract_rebuilds_from_its_parents(self):
        rows = m.manifest_rows(m.pl.MANIFEST)
        local = m.capture_row(rows, m.SOURCE, PRODQ)
        path = Path(os.environ.get("BIG_SCRATCH", "/nonexistent")) / local["path"].removeprefix("$BIG_SCRATCH/")
        if not path.is_file():
            self.skipTest("the 54 MB ProdQ capture is only in the local store of the machine that fetched it")
        self.assertEqual(m.rederive(EXTRACT), 8734)

    def test_a_facility_needs_12_positive_quarters_and_duplicates_are_refused(self):
        def extract(rows):
            return m.COLUMNS + b"\r\n" + b"".join(prodq_line(*r) for r in rows)

        full = [("0000001", "30", 2023 + (q + 3) // 4, (q + 3) % 4 + 1, 100 + q) for q in range(12)]  # 2023-Q4..
        latest, got = m.histories(extract(full))
        self.assertEqual((m.label(latest), list(got)), ("2026-Q3", ["MSHA mill hours:0000001"]))
        self.assertEqual(got["MSHA mill hours:0000001"][0], ln(104, 100))
        for label, rows in {"gap": full[:5] + full[6:], "zero hours": full[:-1] + [full[-1][:4] + (0,)],
                            "empty hours": full[:-1] + [full[-1][:4] + ("",)]}.items():
            self.assertEqual(m.histories(extract(rows))[1], {}, label)
        with self.assertRaisesRegex(ValueError, "two rows"):
            m.histories(extract(full + full[-1:]))
        with self.assertRaisesRegex(ValueError, "subunit-30"):
            m.histories(extract(full + [("0000001", "03", 2026, 3, 5)]))

    def test_protocols(self):
        got = m.predictions([Decimal(x) for x in "5 1 4 2 8 3 7 6".split()])
        self.assertEqual(got, {m.EMPIRICAL: ["1", "4", "8"], m.PERSISTENCE: ["6", "6", "6"]})
        with self.assertRaisesRegex(ValueError, "exactly 8"):
            m.predictions([Decimal(1)] * 7)

    def test_cutoff_is_15_days_after_the_quarter(self):
        for target, want in (("2026-Q4", "2027-01-15"), ("2027-Q1", "2027-04-15"), ("2027-Q2", "2027-07-15"),
                             ("2027-Q3", "2027-10-15")):
            self.assertEqual(m.cutoff(target), dt.datetime.fromisoformat(want + "T00:00:00+00:00"))
        with self.assertRaises(ValueError):
            m.quarter("2026-Q5")

    def test_registration_rules(self):
        rows = m.registrations(m.LANE, EXTRACT, "2026-Q4", RECORDED, "0" * 64, m.load_snapshot)
        self.assertEqual(len(rows), 166)
        p = {(r["registration"]["series"], r["registration"]["learning_protocol"]): r["registration"] for r in rows}
        demopolis = p[("MSHA mill hours:0100016", m.PERSISTENCE)]
        want = format(ln(60390, 60648).quantize(Decimal("1e-12")), "f")
        self.assertEqual([q["value"] for q in demopolis["quantiles"]], [want] * 3)
        self.assertEqual((demopolis["information_cutoff"], demopolis["cutoff_rule"], demopolis["counted"]),
                         ("2027-01-15T00:00:00.000000Z", "Q+15d", "Unwitnessed"))
        late = m.registrations(m.LANE, EXTRACT, "2026-Q4", m.instant("2027-01-15T00:00:00Z"), "0" * 64,
                               m.load_snapshot)
        self.assertEqual({r["registration"]["counted"] for r in late}, {"Late"})
        with self.assertRaisesRegex(ValueError, "quarter after"):
            m.registrations(m.LANE, EXTRACT, "2027-Q1", RECORDED, "0" * 64, m.load_snapshot)
        with self.assertRaisesRegex(ValueError, "input unavailable"):
            m.registrations(m.LANE, EXTRACT, "2026-Q4", m.instant("2026-12-01T21:00:00Z"), "0" * 64,
                            m.load_snapshot)
        with self.assertRaisesRegex(ValueError, "unknown lane"):
            m.registrations("RL-CON-07", EXTRACT, "2026-Q4", RECORDED, "0" * 64, m.load_snapshot)

    def test_an_extract_needs_both_parent_captures(self):
        rows = [json.loads(line) for line in m.pl.MANIFEST.read_text().splitlines()]
        with tempfile.TemporaryDirectory() as tmp:
            for drop in (PRODQ, MINES):
                manifest = Path(tmp) / f"{drop[:8]}.jsonl"
                manifest.write_text("".join(json.dumps(r) + "\n" for r in rows if r.get("sha256") != drop))
                with self.assertRaises(m.Refusal, msg=drop[:8]):
                    m.load_snapshot(EXTRACT, manifest=manifest)
        with self.assertRaises(m.Refusal):
            m.load_snapshot("ab" * 32)

    def test_committed_tape_replays_and_tampering_is_refused(self):
        rows = m.read_tape(TAPE, m.load_snapshot)
        self.assertEqual(len(rows), 166)
        self.assertEqual({(r["registration"]["target_period"], r["registration"]["input_snapshot_sha256"])
                          for r in rows.values()}, {("2026-Q4", EXTRACT)})
        lines = TAPE.read_bytes().splitlines(keepends=True)
        value = m.pl.parse_json(lines[0])["registration"]["quantiles"][1]["value"]
        changed = lines[0].replace(f'"value":"{value}"'.encode(), b'"value":"0.5"', 1)
        with tempfile.TemporaryDirectory() as tmp:
            for name, body in {"value": [changed] + lines[1:], "incomplete": lines[:-1]}.items():
                path = Path(tmp) / f"{name}.jsonl"
                path.write_bytes(b"".join(body))
                with self.assertRaises(m.Refusal, msg=name):
                    m.read_tape(path, m.load_snapshot)

    def test_cli_verifies_the_committed_tape(self):
        out = subprocess.run([sys.executable, "-I", str(Path(m.__file__)), "verify", str(TAPE)],
                             capture_output=True, text=True)
        want = (0, '{"verified_rows": 166, "skill_count": 0}')
        self.assertEqual((out.returncode, out.stdout.strip()), want, out.stderr)


if __name__ == "__main__":
    unittest.main()
