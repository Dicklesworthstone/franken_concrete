#!/usr/bin/env python3
"""Which changes tools/one_point.py makes, how it switches them, and how it judges a run.

    python3 -I tools/test_one_point.py       (about 20 seconds; four of twelve need rust-analyzer)
"""
import contextlib
import importlib.util
import io
import json
import pathlib
import re
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("one_point", HERE / "one_point.py")
op = importlib.util.module_from_spec(spec)
spec.loader.exec_module(op)
CHAIN = op.quick_types.toolchain()

SAMPLE = b"""const LIMIT: usize = 4 + 1;
static NEXT: u8 = 7;
#[cfg(test)]
mod tests { fn t() { assert!(1 < 2); let _ = 3 + 4; } }
pub fn f(a: &[u8], mut b: i64) -> Result<i64, String> {
    if a.len() > LIMIT && !a.is_empty() { return Err("long".into()); }
    check(b)?;
    b += 2;
    let Some(first) = a.first() else { return Err("none".into()); };
    let buffer = [0u8; 8];
    match b { 3 => return Err("three".into()), _ => {} }
    let c = if b == 0x1F { 1 } else { b } - 1_000;
    if let Some(d) = a.get(1) && *d < 9 { return Ok(-c); }
    Ok(c * i64::from(*first) + matches!(b, 1 | 2) as i64 + buffer.len() as i64)
}
fn check(b: i64) -> Result<(), String> { if b < 0 { Err("low".into()) } else { Ok(()) } }
fn flags() -> i32 {
    if cfg!(target_os = "macos") && 5 > 4 { 6 } else if cfg!(target_os = "linux") { 7 } else { 8 }
}
"""


@unittest.skipIf(CHAIN is None, "no rust-analyzer here")
class Listed(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.found = op.changes("a.rs", SAMPLE, op.parse(SAMPLE, CHAIN / "bin/rust-analyzer"))
        cls.pairs = [(p["line"], p["sort"], *op.shown(SAMPLE, p), p["own"]) for p in cls.found]

    def after(self, line, sort):
        return [after for at, kind, _, after, _ in self.pairs if (at, kind) == (line, sort)]

    def test_each_sort_of_change_is_made_where_it_belongs(self):
        self.assertEqual(self.after(6, "comparison"),
                         ['if a.len() >= LIMIT && !a.is_empty() { return Err("long".into()); }'])
        self.assertEqual(self.after(6, "and/or"),
                         ['if a.len() > LIMIT || !a.is_empty() { return Err("long".into()); }'])
        self.assertEqual(self.after(6, "not"), ['if a.len() > LIMIT && a.is_empty() { return Err("long".into()); }'])
        self.assertEqual(self.after(6, "refusal"), ["if a.len() > LIMIT && !a.is_empty() { }"])
        self.assertEqual(self.after(7, "refusal"), ["let _ = check(b);"])
        self.assertEqual(self.after(8, "arithmetic"), ["b -= 2;"])
        self.assertEqual(self.after(8, "number"), ["b += 3;"])
        self.assertIn("let c = if b == 32 { 1 } else { b } - 1_000;", self.after(12, "number"))
        self.assertIn("let c = if b == 0x1F { 1 } else { b } - 1001;", self.after(12, "number"))
        self.assertEqual(self.after(13, "arithmetic"), ["if let Some(d) = a.get(1) && *d < 9 { return Ok(c); }"])

    def test_what_cannot_be_left_out_or_is_no_code_of_the_program_is_not_listed(self):
        lines = {line for line, *_ in self.pairs}
        self.assertNotIn(4, lines)  # a test
        self.assertEqual(self.after(9, "refusal") + self.after(11, "refusal"), [])  # needed by `let … else` and `match`
        self.assertEqual(self.after(13, "and/or"), [])  # a condition with `let` has no form with an or
        self.assertEqual(self.after(14, "number"), [])  # inside a macro
        # What only a Mac would run is left out: no worker is one.
        self.assertEqual([after.split("else", 1)[1] for after in self.after(18, "number")],
                         [' if cfg!(target_os = "linux") { 8 } else { 8 }',
                          ' if cfg!(target_os = "linux") { 7 } else { 9 }'])
        self.assertEqual(self.after(18, "comparison"), [])

    def test_a_change_where_the_compiler_wants_a_constant_gets_its_own_build(self):
        own = {(line, sort, after) for line, sort, _, after, own in self.pairs if own}
        self.assertEqual(own, {
            (1, "arithmetic", "const LIMIT: usize = 4 - 1;"), (1, "number", "const LIMIT: usize = 5 + 1;"),
            (1, "number", "const LIMIT: usize = 4 + 2;"), (2, "number", "static NEXT: u8 = 8;"),
            (10, "number", "let buffer = [0u8; 9];"),
            (11, "number", 'match b { 4 => return Err("three".into()), _ => {} }')})

    def test_all_switches_together_still_read_as_rust_and_each_is_found_again(self):
        inside = [{**p, "number": n} for n, p in enumerate([p for p in self.found if not p["own"]], 1)]
        text, places = op.switched(SAMPLE, inside)
        self.assertEqual({n for _, _, n in places}, {p["number"] for p in inside})
        for start, end, number in places:
            self.assertRegex(text[start:end], rb'^\(?if \{ static ON[^;]*n == "%d"' % number)
        op.parse(text, CHAIN / "bin/rust-analyzer")
        # Without the switches, and with the second branch of each, the file is as it was. The last to start is inside.
        gone = []
        for start, end, number in sorted(places, reverse=True):
            end -= sum(less for at, less in gone if start < at < end)
            what = inside[number - 1]
            made = op.plain(SAMPLE[:what["end"]], what)[what["start"]:]
            open_, middle, close = ((b"if %s { ", b" } else { ", b" }") if what["statement"] else
                                    (b"(if %s { (", b") } else { (", b") })"))
            before = open_ % (op.ON % number).encode() + made + middle
            self.assertTrue(text[start:end].startswith(before) and text[start:end].endswith(close), number)
            kept = text[start + len(before):end - len(close)]
            gone.append((start, end - start - len(kept)))
            text = text[:start] + kept + text[end:]
        self.assertEqual(text, SAMPLE)


class Judged(unittest.TestCase):
    def test_the_bound_is_the_one_in_the_plan(self):
        self.assertAlmostEqual(op.at_most(0, 59), 1 - 0.05 ** (1 / 59), places=9)
        self.assertAlmostEqual(op.at_most(2, 59), 0.1025, places=3)  # Clopper and Pearson's upper limit
        self.assertEqual(op.at_most(3, 3), 1.0)

    def test_each_group_holds_every_file_that_its_gates_name(self):
        files = {group: set(op.files_of(group, HERE.parent)) for group in op.GROUPS}
        for group, gate in [("ledger", "ledger"), ("ledger", "crash"), ("conservation", "cons"),
                            ("conservation", "kiln"), ("rights", "data_rights"), ("rights", "conf")]:
            source = (HERE.parent / f"xtask/src/{gate}_gate.rs").read_text()
            named = re.findall(r'"([^"]+\.rs)"', source[source.index("const SOURCES"):].split("];")[0])
            self.assertTrue(named, gate)
            self.assertLessEqual(set(named), files[group], gate)
        for group, (_, packages, checks) in op.GROUPS.items():
            self.assertTrue(all((HERE.parent / "crates" / p).is_dir() for p in packages), group)
            gates = (HERE.parent / "registries/gates.toml").read_text()
            self.assertTrue(all(f'"{check}"' in gates for check in checks), group)

    def test_only_a_worker_that_got_to_the_end_is_believed(self):
        points = [{"number": 1, "file": "a.rs", "line": 1, "before": "a < b", "after": "a <= b"}]
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "results.json"
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(op.told(path, 0), 3)
            for finished, result, code, want in [(True, "noticed by t (1)", 0, 0), (True, "SURVIVED", 8, 8),
                                                 (False, "noticed by t (1)", 1, 3), (True, "noticed by t (1)", 1, 3)]:
                path.write_text(json.dumps({"group": "g", "commit": "c", "seed": 1, "of": 9, "want": 1,
                                            "points": points, "finished": finished, "results": {"1": result}}))
                with contextlib.redirect_stdout(io.StringIO()) as said:
                    self.assertEqual(op.told(path, code), want)
                self.assertEqual("with 95% confidence" in said.getvalue(), want != 3)
                self.assertEqual("survived: a.rs:1 a < b  ->  a <= b" in said.getvalue(), want == 8)

    def test_only_a_full_draw_without_survivors_passes(self):
        order = {"group": "g", "commit": "c", "seed": 1, "of": 9, "want": 2}
        for results, code in [({1: "noticed by t (101)", 2: "does not compile", 3: "noticed by t (101)"}, 0),
                              ({1: "noticed by t (101)", 3: "SURVIVED"}, 8), ({1: "noticed by t (101)"}, 8), ({}, 8)]:
            with contextlib.redirect_stdout(io.StringIO()) as said:
                self.assertEqual(op.summary(order, results), code, results)
            self.assertEqual("supports no bound" in said.getvalue(), len(results) < 2)


class Ran(unittest.TestCase):
    """Real processes: a stand-in for a test program that behaves differently when its change is switched on."""

    def worker(self, folder, program):
        op.ROOT = pathlib.Path(folder)
        self.addCleanup(setattr, op, "ROOT", HERE.parent)
        (op.ROOT / op.OUT).mkdir()
        w = op.Worker({"points": []})
        self.addCleanup(op.shutil.rmtree, w.temp, True)
        w.limit = {"t": 3, "first": 3}
        ok = ("first", [sys.executable, "-I", "-c", "pass"], op.ROOT)
        return w, [ok, ("t", [sys.executable, "-I", "-c", f"import os, time\non = os.environ.get('FCONC_ONE_POINT')\n"
                              f"temp = os.environ['TMPDIR']\n{program}"], op.ROOT)]

    def test_a_failure_a_hang_and_a_survivor_are_told_apart(self):
        with tempfile.TemporaryDirectory() as folder:
            w, programs = self.worker(folder, "if on == '1': raise SystemExit(7)\nif on == '2': time.sleep(60)\n")
            self.assertEqual(w.run(programs, 1), "t (7)")
            self.assertEqual(w.run(programs, 2), "t (too slow)")
            self.assertIsNone(w.run(programs, 3))
            self.assertIsNone(w.run(programs))

    def test_a_failure_by_chance_is_not_put_down_to_the_change(self):
        with tempfile.TemporaryDirectory() as folder:
            once = "import sys\nif on and not os.path.exists('was'): open('was', 'w'); sys.exit(1)\n"
            w, programs = self.worker(folder, once)
            with contextlib.redirect_stdout(io.StringIO()) as said:
                self.assertIsNone(w.run(programs, 1))
            self.assertIn("t failed once (1) and then passed with the same change", said.getvalue())
        with tempfile.TemporaryDirectory() as folder:
            w, programs = self.worker(folder, "raise SystemExit(1)\n")
            with self.assertRaisesRegex(SystemExit, "t now fails without any change"):
                w.run(programs, 1)

    def test_the_first_failed_test_is_named(self):
        with tempfile.TemporaryDirectory() as folder:
            w, programs = self.worker(folder, "if on: print('test a::b ... ok\\ntest a::c ... FAILED'); os._exit(101)\n"
                                      .replace("os._exit", "raise SystemExit"))
            self.assertEqual(w.run(programs, 1), "t (101): a::c")

    def test_nothing_that_a_program_writes_or_starts_stays_behind(self):
        with tempfile.TemporaryDirectory() as folder:
            w, programs = self.worker(folder, "import subprocess, sys\n"
                                      "p = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)'])\n"
                                      "open('child', 'w').write(str(p.pid))\n"
                                      "open(temp + '/left', 'w').write('x')\nos.mkdir(temp + '/more')\n"
                                      "os.mkdir(f'/tmp/fconc-one-point-test-{os.getpid()}')\n"
                                      "open('own', 'w').write(str(os.getpid()))\n")
            self.assertIsNone(w.run(programs, 1))
            child, own = (int((pathlib.Path(folder) / name).read_text()) for name in ("child", "own"))
            self.assertEqual(list(pathlib.Path(w.temp).iterdir()), [])
            self.assertFalse(pathlib.Path(f"/tmp/fconc-one-point-test-{own}").exists())
            for _ in range(100):
                try:
                    op.os.kill(child, 0)
                except ProcessLookupError:
                    break
                op.time.sleep(0.05)
            else:
                self.fail("the program's child still runs")


if __name__ == "__main__":
    unittest.main()
