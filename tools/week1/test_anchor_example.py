"""`anchor_example.py`: the stored anchor of the README's small ledger, and answers that must not pass for it."""
import json
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import anchor_example as example
import witness

ANSWER = (example.FOLDER / "toy_anchor.tsr").read_bytes()


class AnchorExampleTest(unittest.TestCase):
    def test_the_stored_answer_is_one_for_the_stored_line(self):
        line = example.text(*example.EXAMPLE)
        self.assertEqual((example.FOLDER / "toy_anchor.txt").read_bytes(), line + b"\n")
        times = example.signed(line, ANSWER)
        self.assertEqual(witness.utc(times["gen_time"]).date().isoformat(), "2026-12-27")
        self.assertLessEqual(witness.utc(times["gen_time"]), witness.utc(times["t_hi"]))

    def test_any_other_state_needs_another_answer(self):
        cell, seq, last, root = example.EXAMPLE
        for other in ((cell, "3", last, root), ("2", seq, last, root), (cell, seq, root, last)):
            with self.assertRaises(witness.WitnessError):
                example.signed(example.text(*other), ANSWER)

    def test_the_readme_shows_this_ledger(self):
        readme = (example.HERE.parents[1] / "README.md").read_text(encoding="utf-8")
        for part in example.EXAMPLE[2:]:
            self.assertIn(part, readme)
        self.assertEqual(json.loads(example.text(*example.EXAMPLE))["schema"], "ledger-anchor/1")


if __name__ == "__main__":
    unittest.main()
