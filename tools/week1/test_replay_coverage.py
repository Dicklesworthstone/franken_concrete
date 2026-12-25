"""Tests for the replay of RL-CON-08's ranges. Run with python3 -I; no test touches the network."""

import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location("replay_coverage", Path(__file__).with_name("replay_coverage.py"))
r = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r)


def extract(plants):
    """An extract of {mine: hours of each quarter from 2020 Q1}; None leaves a quarter out."""
    lines = [f'"{mine}"|"n"|"TX"|"30"|"MILL OPERATION/PREPARATION PLANT"|{2020 + q // 4}|{q % 4 + 1}|2020|1|9|{h}||"M"'
             for mine, hours in plants.items() for q, h in enumerate(hours) if h is not None]
    return r.msha.COLUMNS + b"\n" + "".join(line + "\n" for line in lines).encode()


def h(row):
    """How many ranges held."""
    return sum(c["up_to"][-1] - c["under"][0] for c in row)


class Replay(unittest.TestCase):
    def test_a_range_holds_what_is_no_further_out_than_the_last_eight_changes(self):
        # Hours of 100, 110, 100, 120 repeat with changes of +10% and -10% in turn: 4 quarters, then 8 changes.
        hours = [1000] * 4 + [1100] * 4 + [990] * 4
        first = 2020 * 4 + 12
        for change, held in ((1.05, 1), (1.1, 1), (0.9, 1), (1.2, 0), (0.8, 0)):
            cases, asked = r.replay(extract({"0000001": [*hours, round(990 * change)]}))
            self.assertEqual({q: [h(row), len(row)] for q, row in cases.items()}, {first: [held, 1]}, change)
            self.assertEqual(asked, {q: 1 for q in range(first - 8, first + 1)})

    def test_a_gap_of_one_quarter_silences_a_plant_until_eight_changes_follow(self):
        steady = [1000] * 26
        gap = [*steady]
        gap[13] = 0
        got, _ = r.replay(extract({"0000001": steady, "0000002": gap}))
        first = 2020 * 4 + 12
        # Quarter 13 has no hours, so quarters 13 and 17 have no change; the next eight changes in a row end at 25.
        self.assertEqual({q - first: len(row) for q, row in got.items()}, {0: 2, **{n: 1 for n in range(1, 14)}})
        self.assertTrue(all(h(row) == len(row) for row in got.values()))

    def test_a_forecast_is_dated_before_its_outcome(self):
        case = r.calibration_in.case([1, 2, 3], [2, 2, 2], 2)
        got = r.document({2024 * 4 + 3: [case]}, {2024 * 4 + 3: 5, 2025 * 4: 6}, "x")
        [period] = got["periods"]
        self.assertEqual((period["issued_us"], period["resolved_us"]),
                         ("1730419200000000", "1738368000000000"))  # 1 November 2024 and 1 February 2025
        self.assertEqual(got["support"], {"asked": "5", "forecast": "1"}, "quarters after the replay do not count")

    def test_the_committed_replay_is_what_the_archive_gives(self):
        raw, digest = r.latest()
        cases, asked = r.replay(raw)
        text = r.calibration_in.encode(r.document(cases, asked, digest))
        self.assertEqual(r.OUT.read_text(), text, "run replay_coverage.py --write")
        self.assertEqual([sum(map(h, cases.values())), sum(map(len, cases.values()))], [5643, 7640])
        mean, error, together = r.spread(cases)
        self.assertTrue(0.73 < mean < 0.75 and (0.8 - mean) / error > 6 and 0.1 < together < 0.3)


if __name__ == "__main__":
    unittest.main()
