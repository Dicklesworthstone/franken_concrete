"""`register_example.py`: its lines against the project's own tapes, and the example's stored timestamps."""
import datetime as dt
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import register_example as example
import witness

FORECASTS = example.ROOT / "archive/forecasts"


class RegisterExampleTest(unittest.TestCase):
    def test_the_lanes_terms_make_the_tapes_own_lines_again(self):
        """A file with a tape's own numbers gives the tape's lines, apart from what only the project's lines have."""
        for tape in ("rl-con-01", "rl-con-03", "rl-con-04", "rl-con-07-rmx", "rl-con-08", "rl-con-bid-01"):
            rows = [json.loads(line)["registration"] for line in (FORECASTS / f"{tape}.jsonl").read_bytes().splitlines()]
            newest = max(row["target_period"] for row in rows)
            row = next(row for row in rows if row["target_period"] == newest)
            given = {key: row[key] for key in ("build_sha256", "forecaster", "input_captured_at", "input_snapshot_sha256",
                                               "learning_protocol", "recorded_at")}
            quantiles = [{"level": q["level"], "value": q["value"]} for q in row["quantiles"]]
            given["forecasts"] = [{"series": row["series"], "quantiles": quantiles}]
            with tempfile.TemporaryDirectory() as folder:
                path = Path(folder) / "given.json"
                path.write_text(json.dumps(given))
                (line,) = example.lines(path, row["lane"], newest)
            made = json.loads(line)["registration"]
            # The project's lines may name their sealed test, and the PPI lines have no name for their cutoff's rule.
            row.pop("test_spec", None)
            self.assertEqual(made, {**row, "size_receipt": None, "cutoff_rule": row.get("cutoff_rule", "T-2d")}, tape)

    def test_the_example_was_signed_in_time(self):
        artifact, lane, period = example.EXAMPLE
        digests = []
        for line in example.lines(artifact, lane, period):
            row = json.loads(line)
            digest = hashlib.sha256(witness.canonical(row["registration"])).digest()
            self.assertEqual(digest.hex(), row["sha256"])
            answer = (example.TOKENS / f"{digest.hex()}.tsr").read_bytes()
            token = witness.token_from_response(answer)
            times = witness.check_token(token, digest, example.nonce(digest), "digicert")
            made, cutoff = witness.utc(times["t_hi"]), witness.utc(row["registration"]["information_cutoff"])
            self.assertLess(witness.utc(row["registration"]["recorded_at"]), made + witness.GEN_RESOLUTION)
            self.assertLessEqual(made + witness.GEN_RESOLUTION, cutoff)
            digests.append(f"{digest.hex()}.tsr")
        self.assertEqual(sorted(digests), sorted(path.name for path in example.TOKENS.iterdir()))
        notes = artifact.with_suffix(".txt").read_bytes()
        self.assertEqual(json.loads(artifact.read_bytes())["build_sha256"], hashlib.sha256(notes).hexdigest())

    def test_cutoffs_by_hand(self):
        day = lambda *date: dt.datetime(*date, tzinfo=dt.timezone.utc)
        for rule, period, wanted in [("M+45d", "2026-10", day(2026, 12, 15)), ("M+45d", "2026-12", day(2027, 2, 14)),
                                     ("M+0d", "2027-01", day(2027, 1, 1)), ("Q+15d", "2026-Q4", day(2027, 1, 15)),
                                     ("Q+15d", "2027-Q1", day(2027, 4, 15))]:
            self.assertEqual(example.cutoff(rule, period, None), wanted, (rule, period))
        self.assertEqual(example.cutoff("T-2d", "2026-11", "2027-01-04T15:00:00Z"), day(2027, 1, 2, 15))


if __name__ == "__main__":
    unittest.main()
