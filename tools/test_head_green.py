#!/usr/bin/env python3
"""What tools/head_green.py says about a failed step, and that its results survive a job that is cut off."""
import importlib.util
import pathlib
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("head_green", HERE / "head_green.py")
green = importlib.util.module_from_spec(spec)
spec.loader.exec_module(green)


class Packed(unittest.TestCase):
    def setUp(self):
        self.home = tempfile.TemporaryDirectory()
        self.addCleanup(self.home.cleanup)
        self.folder = pathlib.Path(self.home.name)
        self.files = {"run.json": b'{"steps": []}\n', "check-all.log": bytes(range(256)) * 4000,
                      "gate-records/GATE-X__M0__check.gaterec.json": b"{}\n"}
        out = self.folder / "worker" / green.OUT
        for name, body in self.files.items():
            (out / name).parent.mkdir(parents=True, exist_ok=True)
            (out / name).write_bytes(body)
        self.said = f"check-all: exit 0\n{green.pack(out)}\nrch: disk_budget_exceeded\n"

    def taken(self, said):
        dest = self.folder / "here"
        dest.mkdir(exist_ok=True)
        return green.unpack(said, dest), {p.relative_to(dest / green.OUT).as_posix(): p.read_bytes()
                                          for p in dest.rglob("*") if p.is_file()}

    def test_every_file_comes_back_byte_for_byte(self):
        self.assertEqual(self.taken(self.said), (True, self.files))

    def test_results_that_are_not_whole_are_not_taken(self):
        lines = self.said.splitlines()
        first = next(i for i, line in enumerate(lines) if line.startswith(green.PACKED)) + 1
        other = "B" if lines[first][100] == "A" else "A"
        for said in ("\n".join(lines[:first + 1]), "\n".join(lines[:first] + lines[first + 1:]), "nothing was printed",
                     "\n".join([*lines[:first], lines[first][:100] + other + lines[first][101:], *lines[first + 1:]])):
            self.assertEqual(self.taken(said), (False, {}))


class Why(unittest.TestCase):
    def test_a_failed_assertion_is_told_with_its_words(self):
        rust = ("test ends ... ok\ntest what_is_refused ... FAILED\n\n---- what_is_refused stdout ----\n\n"
                "thread 'what_is_refused' (2649) panicked at crates/a/tests/b.rs:180:9:\nat 67 °F, not from 68\n  left: 1\n"
                "note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\nmore\n")
        self.assertEqual(green.why(rust).splitlines(), [
            "  | test what_is_refused ... FAILED",
            "  | thread 'what_is_refused' (2649) panicked at crates/a/tests/b.rs:180:9:",
            "  | at 67 °F, not from 68", "  |   left: 1"])
        python = ("F.\n====\nFAIL: test_it (__main__.It.test_it)\n----\nTraceback (most recent call last):\n"
                  "  File \"x.py\", line 3, in test_it\nAssertionError: 'E0425' not found in set() : crates/low/src/shape.rs\n")
        self.assertEqual(green.why(python).splitlines(), [
            "  | FAIL: test_it (__main__.It.test_it)",
            "  | AssertionError: 'E0425' not found in set() : crates/low/src/shape.rs"])

    def test_a_compiler_error_is_told_with_its_place_and_silence_with_the_last_lines(self):
        self.assertEqual(green.why("error[E0308]: mismatched types\n  --> src/a.rs:3:4\n   |\n"),
                         "  | error[E0308]: mismatched types  --> src/a.rs:3:4")
        self.assertEqual(green.why("one\ntwo\n"), "  | one\n  | two")


if __name__ == "__main__":
    unittest.main()
