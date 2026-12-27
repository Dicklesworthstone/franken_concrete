#!/usr/bin/env python3
"""Seven planted errors must be found, each in its own file, and the same small tree without them must be clean.

    python3 -I tools/test_quick_types.py       (about 10 seconds; two of five need rust-analyzer and rust-src)
"""
import importlib.util
import pathlib
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("quick_types", HERE / "quick_types.py")
quick = importlib.util.module_from_spec(spec)
spec.loader.exec_module(quick)

TREE = {
    "Cargo.toml": '[workspace]\nmembers = ["crates/low", "crates/high"]\n[workspace.package]\nedition = "2024"\n',
    "Cargo.lock": 'version = 4\n[[package]]\nname = "low"\nversion = "0.1.0"\n',
    "crates/low/Cargo.toml": '[package]\nname = "low"\nversion = "0.1.0"\nedition.workspace = true\n'
                             '[features]\ndefault = ["more"]\nmore = []\nless = []\n',
    "crates/low/src/lib.rs": "pub mod kinds;\npub mod shape;\npub struct Pair { pub a: i64, pub b: i64 }\n"
                             "pub fn pair(a: i64) -> Pair { Pair { a, b: 1 } }\n"
                             "#[cfg(feature = \"more\")]\npub fn more() -> &'static str { env!(\"CARGO_PKG_NAME\") }\n"
                             "#[cfg(feature = \"less\")]\npub fn less() -> i64 { \"off, so nobody reads this\" }\n",
    "crates/low/src/kinds.rs": "pub enum Kind { Wet, Dry }\n"
                               "pub fn word(k: &Kind) -> &'static str { match k { Kind::Wet => \"wet\", Kind::Dry => \"dry\" } }\n",
    "crates/low/src/shape.rs": "use crate::Pair;\npub struct Shape { pub corner: Pair }\n"
                               "impl Shape { pub fn moved(self, by: Pair) -> Option<Pair> { self.corner.b.checked_add(by.b)?; None } }\n",
    "crates/high/Cargo.toml": '[package]\nname = "high"\nversion = "0.1.0"\nedition.workspace = true\n'
                              '[dependencies]\nlow = { path = "../low" }\n',
    "crates/high/src/main.rs": "mod show;\nfn main() { println!(\"{}\", show::sum(&low::pair(2))); }\n",
    "crates/high/src/show.rs": "pub fn sum(p: &low::Pair) -> i64 { p.a + p.b }\n",
    "crates/high/tests/run.rs": "use low::kinds::{Kind, word};\n#[test]\nfn runs() {\n"
                                "    assert_eq!(word(&Kind::Wet), \"wet\");\n    assert!(!env!(\"CARGO_BIN_EXE_high\").is_empty());\n}\n",
    "crates/low/examples/shown.rs": "fn main() { println!(\"{}\", low::more()); }\n",
}
# file: (its text, what replaces it, the code of the error)
PLANTED = {
    "crates/low/src/lib.rs": ("Pair { a, b: 1 }", "Pair { a }", "E0063"),
    "crates/low/src/kinds.rs": (", Kind::Dry => \"dry\"", "", "E0004"),
    "crates/low/src/shape.rs": ("use crate::Pair;", "", "E0425"),
    "crates/high/src/main.rs": ("low::pair(2)", "low::pair()", "E0061"),
    "crates/high/src/show.rs": ("-> i64", "-> String", "E0308"),
    "crates/high/tests/run.rs": ("use low::kinds::{Kind, word}", "use low::kinds::{Kind, words}", "E0432"),
    "crates/low/examples/shown.rs": ("low::more()", "low::more().missing()", "E0599"),
}


def written(home, planted):
    for name, text in TREE.items():
        if planted and name in PLANTED:
            old, new, _ = PLANTED[name]
            assert text.count(old) == 1, name
            text = text.replace(old, new)
        path = pathlib.Path(home) / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    return pathlib.Path(home).resolve()


class Words(unittest.TestCase):
    def test_what_rust_analyzer_prints_is_read(self):
        said = ('at crate low, file /x/low/src/lib.rs: Error RustcHardError("E0308") from LineCol { line: 384, col: 30 } to '
                "LineCol { line: 384, col: 37 }: expected Json, found Hundredths\n"
                "at crate low, file /x/low/src/a b.rs: Error SyntaxError from LineCol { line: 0, col: 4 } to "
                "LineCol { line: 0, col: 5 }: expected SEMICOLON\ndiagnostic scan complete\n")
        self.assertEqual(quick.errors(said), {
            ("/x/low/src/lib.rs", 385, 31, "E0308", "expected Json, found Hundredths"),
            ("/x/low/src/a b.rs", 1, 5, "SyntaxError", "expected SEMICOLON")})
        self.assertEqual(quick.errors("diagnostic scan complete\n"), set())
        with self.assertRaises(SystemExit):
            quick.errors("at crate low, in words nobody has seen\n")


    def test_a_dependency_for_another_platform_is_left_out(self):
        for condition, here in (('cfg(not(target_arch = "wasm32"))', True), ('cfg(target_arch = "wasm32")', False),
                                ("cfg(unix)", True), ("cfg(windows)", False), ("x86_64-pc-windows-msvc", False),
                                ('cfg(any(windows, all(unix, target_os = "macos")))', True),
                                ('cfg(all(unix, not(target_os = "macos")))', False)):
            self.assertEqual(quick.holds(condition), here, condition)


    def test_a_name_is_known_if_the_file_defines_or_imports_it(self):
        code = """use std::{fmt, rc::Rc as Shared, sync::Arc}; use crate::kinds::{self, Kind};
            /// `Missing` in a comment, and 'c' beside a lifetime.
            pub enum Way<'a, T: Into<Far>> { Near(&'a T), Far { at: Arc<T> }, Off = 3 }
            impl<'a, T> Way<'a, T> { const MOST: usize = 2; type Out = fmt::Error; }
            fn made<K: Ord, const N: usize>(k: K) -> [Kind; N] { let _ = ("Missing", 'M', Way::Off, Self::Gone); }
            fn each(all: impl Iterator<Item = Kind>) {}
            macro_rules! ids { ($($name:ident)*) => { $(pub struct $name;)* } } ids! { Plant Truck }"""
        self.assertEqual(quick.own(quick.blank(code)), ({"Shared", "Arc", "Kind", "Way", "Near", "Far", "Off", "T", "MOST",
                                                         "Out", "K", "N", "Plant", "Truck"}, False, False))
        self.assertEqual(quick.own("use a::B::*;"), (set(), False, True))
        self.assertEqual(quick.own("mod tests { use super::*; }"), (set(), True, False))
        with tempfile.TemporaryDirectory() as home:
            path = pathlib.Path(home) / "src/lib.rs"
            (path.parent / "last").mkdir(parents=True)
            (path.parent / "last.rs").write_text("mod tests;\nuse std::sync::Arc;\n")
            (path.parent / "last/tests.rs").write_text("use super::*;\nfn shared() -> Arc<Kind> { Lost }\n")
            path.write_text(code + "\nstruct Last { a: Gone, b: Shared<Rc>, c: std::rc::Rc<u8>, d: Way::Gone }\n")
            found = {(pathlib.Path(file).name, line, column, what.split()[0])
                     for file, line, column, _, what in quick.unnamed([pathlib.Path(home)])}
        self.assertEqual(found, {("lib.rs", 8, 18, "Gone"), ("lib.rs", 8, 34, "Rc"), ("tests.rs", 2, 20, "Kind"),
                                 ("tests.rs", 2, 28, "Lost")})


@unittest.skipUnless(quick.toolchain(), "no toolchain here has a rust-analyzer known to find these errors")
class Errors(unittest.TestCase):
    def test_a_clean_tree_has_none(self):
        with tempfile.TemporaryDirectory() as home:
            found, crates = quick.look(written(home, planted=False))
        self.assertEqual(found, [])
        self.assertEqual(crates, 4, "a library, a program, a test and an example")

    def test_each_planted_error_is_found_where_it_is(self):
        with tempfile.TemporaryDirectory() as home:
            tree = written(home, planted=True)
            found, _ = quick.look(tree)
        codes = {}
        for file, _, _, code, _ in found:
            codes.setdefault(str(pathlib.Path(file).relative_to(tree)), set()).add(code)
        for name, (_, _, code) in PLANTED.items():
            self.assertIn(code, codes.get(name, set()), name)


if __name__ == "__main__":
    unittest.main()
