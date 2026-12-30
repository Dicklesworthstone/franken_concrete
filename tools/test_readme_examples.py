#!/usr/bin/env python3
"""Tests of readme_examples.py: a small README and a stand-in `fconc`, right once and then wrong one way at a time."""
import contextlib
import importlib.util
import io
import os
import pathlib
import sys
import tempfile
import unittest
from fractions import Fraction
from unittest import mock

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("readme_examples", HERE / "readme_examples.py")
examples = importlib.util.module_from_spec(spec)
spec.loader.exec_module(examples)

README = """# Toy

## Find what you need

[a floor](#means) and [nothing](#nothing-to-run)

## Means

The floor is **4,898 psi**, a rise of 0.32%, and `fconc yield audit --input fixtures/toy.json` gives 11/250 of a tonne.
Year 2023 and 30 tests are not checked. A target below the floor refuses 131.

```bash
name=4000
./target/debug/fconc quality fcr --fc-psi $name \\
  --tests 30
```

## Nothing to run

It claims 777 things.
"""
VERBS = """[[verb]]
name = "quality fcr"
refusals = ["131", "320"]
[[verb]]
name = "quality"
refusals = []
[[verb]]
name = "ledger verify"
refusals = ["132"]
"""
PROGRAM = """#!/bin/sh
case "$*" in
  "quality fcr --fc-psi 4000 --tests 30") echo '{"floor":"4897.99","rise":"0.3249"}';;
  "quality fcr --fc-psi 4000 --tests 29") [ -d a-folder ] && echo '{"floor":"4897.99","rise":"0.3249"}';;
  "yield audit --input fixtures/toy.json") echo '{"mass":{"numerator":"-11","denominator":"250"}}';;
  *) exit 2;;
esac
"""


class ReadmeExamples(unittest.TestCase):
    def run_on(self, readme, elsewhere=None):
        """(exit code, printed text) of the whole script on `readme`."""
        with tempfile.TemporaryDirectory() as folder:
            root = pathlib.Path(folder)
            (root / "README.md").write_text(readme)
            (root / "a-folder").write_text("somebody's own")
            (root / "fixtures").mkdir()
            (root / "fixtures/toy.json").write_text("{}")
            (root / "registries").mkdir()
            (root / "registries/verbs.toml").write_text(VERBS)
            (root / "built/debug/examples").mkdir(parents=True)
            (root / "built/debug/fconc").write_text(PROGRAM)
            (root / "built/debug/fconc").chmod(0o755)
            (root / "built/debug/fconc-verify").write_text('#!/bin/sh\ntest "$*" = "ledger ./whole" || exit 8\n')
            (root / "built/debug/fconc-verify").chmod(0o755)
            said = io.StringIO()
            with (
                mock.patch.object(examples, "ROOT", root),
                mock.patch.object(examples, "ELSEWHERE", elsewhere or {}),
                mock.patch.object(sys, "argv", ["readme_examples.py"]),
                mock.patch.dict(os.environ, {"CARGO_TARGET_DIR": str(root / "built")}),
                contextlib.redirect_stdout(said),
            ):
                code = examples.main()
            return code, said.getvalue()

    def test_a_right_readme_passes_and_the_script_says_how_much_it_would_notice(self):
        code, said = self.run_on(README)
        self.assertEqual(code, 0, said)
        self.assertIn("2 commands in 1 sections, 4 numbers found, 0 wrong", said)
        self.assertIn("4 of the 4 would be noticed one unit higher", said)

    def test_each_wrong_result_is_named(self):
        for right, wrong in (("4,898", "4,899"), ("0.32%", "0.33%"), ("11/250", "13/250"), ("131", "132")):
            code, said = self.run_on(README.replace(right, wrong))
            self.assertEqual(code, 8)
            self.assertIn(f"Means: no command shows {wrong.rstrip('%')}\n", said)

    def test_the_index_leads_to_every_section_in_order(self):
        self.assertEqual(examples.misplaced(README), [])
        self.assertEqual(examples.misplaced(README + "\n## Who's new\n"),
                         ["the index at the top does not lead to: Who's new"])
        self.assertEqual(examples.misplaced(README.replace("(#means)", "(#mean)")),
                         ["the index at the top does not lead to: Means", "the index at the top leads nowhere with #mean"])
        swapped = README.replace("[a floor](#means) and [nothing](#nothing-to-run)", "[b](#nothing-to-run) [a](#means)")
        self.assertEqual(examples.misplaced(swapped), ["the index at the top and the sections have another order"])
        code, said = self.run_on(README.replace("## Find what you need\n", ""))
        self.assertEqual(code, 8)
        self.assertIn("there is no index at the top", said)

    def test_a_command_that_fails_is_named_with_its_exit(self):
        code, said = self.run_on(README.replace("--tests 30\n```", "--tests 31\n```"))
        self.assertEqual(code, 8)
        self.assertIn("--tests 31` exited 2, not 0", said)

    def test_the_verifier_is_run_too(self):
        shown = "--tests 30\ncargo run --locked -p fconc-verify -- ledger ./whole\n```"
        code, said = self.run_on(README.replace("--tests 30\n```", shown))
        self.assertEqual(code, 0, said)
        self.assertIn("3 commands in 1 sections", said)
        code, said = self.run_on(README.replace("--tests 30\n```", shown.replace("whole", "broken")))
        self.assertEqual(code, 8)
        self.assertIn("`fconc-verify ledger ./broken` exited 8, not 0", said)

    def test_a_folder_that_the_readme_makes_is_there_for_the_command(self):
        needs = README.replace("--tests 30\n```", "--tests 29\n```")
        self.assertEqual(self.run_on(needs)[0], 8)
        code, said = self.run_on(needs.replace("name=4000\n", "name=4000\nmkdir -p a-folder\n"))
        self.assertEqual(code, 0, said)

    def test_a_number_from_elsewhere_needs_an_entry_and_a_spare_entry_is_an_error(self):
        code, _ = self.run_on(README.replace("a rise of", "above 555, a rise of"), {"Means": {"555": "a source"}})
        self.assertEqual(code, 0)
        code, said = self.run_on(README, {"Means": {"555": "a source"}})
        self.assertEqual(code, 8)
        self.assertIn("ELSEWHERE need not name 555", said)

    def test_millions_are_compared_at_the_place_of_their_last_digit(self):
        said = examples.stated("It took 12.5 million tons, 3\nmillion more, and 0.2% of them.")
        self.assertEqual(said, {"12.5 million": (12_500_000, -5), "3 million": (3_000_000, -6),
                                "0.2": (Fraction(1, 5), 1)})
        for held, right in (("12498589", True), ("12449999", False), ("12.5", False), ("12550001", False)):
            self.assertEqual(bool(examples.shown(*said["12.5 million"], examples.held(f'"ytd":"{held}"'))), right, held)
        self.assertIn(Fraction(12_498_600), examples.held('{"unit":"thousand short tons","sold":"12498.6"}'))

    def test_cents_and_micrograms_are_compared_as_dollars_and_kilograms(self):
        gym = '{"units":"seconds since midnight, metres, half cubic yards, cents","mean":"2553582.56"}'
        for dollars, right in ((25_536, True), (25_535, False), (25_537, False)):
            self.assertEqual(bool(examples.shown(Fraction(dollars), 0, examples.held(gym))), right, dollars)
        self.assertNotIn(Fraction("25535.8256"), examples.held('{"mean":"2553582.56"}'))
        self.assertIn(Fraction(10_000), examples.held('"mass_ug": "10000000000000"'))

    def test_digests_ids_and_dates_are_not_numbers(self):
        self.assertEqual(examples.stated("BD-103, FCONC-REF-131, 2026-10-31, [x](a/150.html), C94-21, 12, v1.2.3"), {})
        self.assertEqual(examples.held('"a1695": "4531ab", "FMT-7"'), {Fraction(7)})


if __name__ == "__main__":
    unittest.main()
