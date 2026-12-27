#!/usr/bin/env python3
"""Look for type errors in the Rust of this checkout in about 20 seconds, without cargo and without a build slot.

    python3 -I tools/quick_types.py            every crate of the workspace, with its tests and examples
    python3 -I tools/quick_types.py --fsim     workers/fsim, against FrankenSim at the pinned commit

rust-analyzer reads the files as they are now and names wrong types, unknown names, missing arguments, fields and match
arms. It passes over an unknown type in a field or a signature, so `unnamed` looks for those in the text, but only for
bare names: a wrong name behind a path, such as `crate::day::Pint`, is still missed. This is not the compiler. It does
not see a use after a move, two mutable borrows, a missing `mut`, some trait bounds, unused
names, other lints or test results. Those need the remote build (`tools/head_green.py`, `tools/fsim_job.py`), and a
clean run here is no evidence that anything compiles. `tools/test_quick_types.py` plants errors and requires them to be
found.
"""
import argparse
import importlib.util
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
OLDEST = "nightly-2026-08-31"  # the rust-analyzer that this was tried with
HOME = pathlib.Path.home()
CFG = ["debug_assertions", "unix", 'panic="unwind"', 'target_family="unix"', 'target_os="macos"', 'target_arch="aarch64"',
       'target_endian="little"', 'target_pointer_width="64"', 'target_has_atomic="64"', 'target_has_atomic="ptr"']
# What fconc-core's build script would set.
BUILT = {"FCONC_RUSTC_RELEASE": "1.95.0", "FCONC_RUSTC_COMMIT_DATE": "2026-01-01", "FCONC_TARGET": "aarch64-apple-darwin"}
FOUND = re.compile(r"^at crate \S+, file (.*?): Error (\w+)\(?\"?([^\")]*)\"?\)? from LineCol { line: (\d+), col: (\d+) }"
                   r" to LineCol {[^}]*}: (.*)", re.M)

# What a file can hold besides code. A lifetime such as 'a is not a character.
NOT_CODE = re.compile(r"""//[^\n]*|/\*.*?\*/|b?r(#*)".*?"\1|b?"(?:\\.|[^"\\])*"|b?'(?:\\[^\n]+?|[^'\\\n])'"""
                      r"""|#!?\[(?:[^\[\]]|\[[^\[\]]*\])*\]""", re.S)
# The capitalized names of the standard library that every file has without importing them.
PRELUDE = set("""Self Option Some None Result Ok Err Vec String Box ToString ToOwned Iterator IntoIterator Extend
    DoubleEndedIterator ExactSizeIterator FromIterator Copy Clone Send Sync Sized Unpin Drop Fn FnMut FnOnce AsyncFn
    AsyncFnMut AsyncFnOnce Eq PartialEq Ord PartialOrd Default From Into TryFrom TryInto AsRef AsMut Debug Hash""".split())

USE = re.compile(r"\buse\s+([^;]+);")


def blank(text):
    """The text with spaces for everything that is not code, so that lines and columns stay."""
    return NOT_CODE.sub(lambda m: re.sub(r"[^\n]", " ", m.group()), text)


def closing(code, at):
    """Where the bracket closes that was opened just before `at`."""
    depth = 1
    while depth and at < len(code):
        depth += (code[at] in "{([") - (code[at] in "})]")
        at += 1
    return at


def variants(code):
    """The names of all variants of the enums in a file."""
    found = set()
    for m in re.finditer(r"\benum\s+\w+[^{;]*\{", code):
        depth, at, first = 1, m.end(), True
        while depth and at < len(code):
            name = re.compile(r"[A-Z]\w*").match(code, at) if depth == 1 and first else None
            if name:
                found.add(name.group())
                at = name.end()
                first = False
                continue
            depth += (code[at] in "{([") - (code[at] in "})]")
            first = first or (depth == 1 and code[at] == ",")
            at += 1
    return found


def own(code):
    """The capitalized names that a file defines or imports, whether it also imports everything of the module above, and
    whether everything of some other module."""
    names = set(re.findall(r"\b(?:struct|enum|union|type|trait|const|static|fn|mod|macro_rules!)\s+(?:mut\s+)?([A-Z]\w*)",
                           code)) | variants(code)
    # Generic parameters: the names that open a list or follow a comma in it.
    for m in re.finditer(r"\b(?:impl|(?:fn|struct|enum|union|trait|type)\s+\w+)\s*<", code):
        depth, at = 1, m.end()
        while depth and at < len(code):
            depth += (code[at] == "<") - (code[at] == ">" and code[at - 1] not in "-=")
            at += 1
        names |= set(re.findall(r"(?:^|,)\s*([A-Z]\w*)", code[m.end():at]))
    # What a file gives to a macro of its own, which may define a type of that name.
    for macro in re.findall(r"\bmacro_rules!\s+(\w+)", code):
        for m in re.finditer(rf"\b{macro}!\s*([({{\[])", code):
            names |= set(re.findall(r"\b[A-Z]\w*", code[m.end():closing(code, m.end())]))
    above = every = False
    for m in USE.finditer(code):
        names |= set(re.findall(r"\b([A-Z]\w*)\b(?!\s*(?:::|\bas\b))", m.group(1)))
        above = above or bool(re.fullmatch(r"super\s*::\s*\*\s*", m.group(1)))
        every = every or bool(re.search(r"(?<!\bsuper)::\s*\*", m.group(1)))
    return names, above, every


def parents(path):
    """The files that can hold the module above a file's own."""
    folder = path.parent.parent if path.name == "mod.rs" else path.parent
    return [folder.with_suffix(".rs"), *(folder / name for name in ("mod.rs", "lib.rs", "main.rs"))]


def unnamed(folders):
    """{(file, line, column, code, what)} for each capitalized name that a file neither defines nor imports. A file that
    imports everything of a module may use any name that these folders define. A name that is imported in one module of a
    file and used in another is not noticed."""
    files = {path: blank(path.read_text()) for folder in folders for part in ("src", "tests", "examples")
             for path in sorted((folder / part).rglob("*.rs"))}
    named = {path: own(code) for path, code in files.items()}
    anywhere = set().union(*(names for names, _, _ in named.values()))
    found = set()
    for path, code in files.items():
        names, above, every = named[path]
        known = PRELUDE | names | (anywhere if every else set())
        for parent in parents(path) if above else ():
            its, _, all_of_it = named.get(parent, (set(), False, False))
            known = known | its | (anywhere if all_of_it else set())
        code = USE.sub(lambda m: re.sub(r"[^\n]", " ", m.group()), code)
        # Not `Item` in `Iterator<Item = u8>`, which the trait defines.
        for m in re.finditer(r"(?<![\w:.$'])[A-Z]\w*\b(?!\s*=[^=>])", code):
            if m.group() not in known and not re.search(r"::\s*$", code[max(0, m.start() - 80):m.start()]):
                line = code.count("\n", 0, m.start()) + 1
                found.add((str(path), line, m.start() - code.rfind("\n", 0, m.start()), "E0425",
                           f"{m.group()} is neither defined nor imported in this file"))
    return found


def holds(condition):
    """Whether a `cfg(...)` of a manifest is true here. A bare target triple counts as another platform."""
    said = re.fullmatch(r"cfg\((.*)\)", condition.strip(), re.S)
    parts = re.findall(r'\w+\s*=\s*"[^"]*"|\w+|[(),]', said.group(1)) if said else ["never"]

    def read():
        word = parts.pop(0)
        if parts and parts[0] == "(":
            parts.pop(0)
            inner = []
            while parts[0] != ")":
                inner.append(read())
                if parts[0] == ",":
                    parts.pop(0)
            parts.pop(0)
            return {"any": any(inner), "all": all(inner), "not": not all(inner)}[word]
        return re.sub(r"\s*=\s*", "=", word) in CFG
    return read()


def errors(said):
    """{(file, line, column, code, what)} from what rust-analyzer printed."""
    found = {(file, int(line) + 1, int(col) + 1, code or kind, what)
             for file, kind, code, line, col, what in FOUND.findall(said)}
    if len(re.findall("^at crate ", said, re.M)) and not found:
        raise SystemExit(f"rust-analyzer reported something in words that this script does not know:\n{said[:2000]}")
    return found


def toolchain():
    """The newest toolchain that has both rust-analyzer and the standard library's sources, or None. An older one does
    not count: that of nightly-2026-07-05 passed over one of the errors that test_quick_types.py plants."""
    for folder in sorted((HOME / ".rustup/toolchains").glob("nightly-20*"), reverse=True):
        parts = (folder / "bin/rust-analyzer", folder / "lib/rustlib/src/rust/library")
        if folder.name[:len(OLDEST)] >= OLDEST and all(part.exists() for part in parts):
            return folder
    return None


def pinned():
    """{sibling: its folder at the pinned commit}, exported once and kept in target/."""
    spec = importlib.util.spec_from_file_location("fsim_job", ROOT / "tools/fsim_job.py")
    job = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(job)
    pins = tomllib.loads((ROOT / job.WORKER / "Cargo.toml").read_text())["package"]["metadata"]["pins"]
    kept = ROOT / "target/quick-types" / "-".join(pin[:12] for pin in pins.values())
    if not kept.exists():
        kept.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=kept.parent) as fresh:
            tree = pathlib.Path(fresh) / "tree"
            tree.mkdir()
            for name, folders in job.closure("HEAD", pins).items():
                # Manifests and sources; export() adds what the sources compile in.
                paths = {os.path.normpath(f"{f}/{part}") for f in folders for part in ("Cargo.toml", "src")}
                job.export(ROOT.parent / name, pins[name], sorted({"Cargo.toml", *paths}), tree)
            tree.rename(kept)
    return {name: kept / name for name in pins}


class Crates:
    """The crates that rust-analyzer is told about, each once."""

    def __init__(self, tree, siblings):
        self.tree, self.siblings, self.rows, self.known = tree, siblings, [], {}

    def add(self, name, root, folder, package, deps, features=(), member=True, bins=()):
        env = {"CARGO_MANIFEST_DIR": str(folder), "CARGO_PKG_NAME": folder.name, "OUT_DIR": str(folder), **BUILT,
               "CARGO_PKG_VERSION": str(package.get("version", "0")), "CARGO_TARGET_TMPDIR": str(folder),
               **{f"CARGO_BIN_EXE_{b}": f"/{b}" for b in bins}}
        self.rows.append({
            "display_name": name, "root_module": str(root), "edition": package.get("edition", "2021"), "env": env,
            "deps": [{"crate": crate, "name": as_name} for as_name, crate in deps], "is_workspace_member": member,
            "cfg": CFG + ["test"] * member + [f'feature="{f}"' for f in sorted(features)]})
        return len(self.rows) - 1

    def place(self, base, name, spec, lock):
        """The folder of a dependency, or None: a path, or the source that cargo has already downloaded."""
        if isinstance(spec, dict) and "path" in spec:
            folder = pathlib.Path(os.path.normpath(base / spec["path"]))
            for sibling, kept in self.siblings.items():
                if folder.is_relative_to(ROOT.parent / sibling):
                    return kept / folder.relative_to(ROOT.parent / sibling)
            return folder
        # Cargo adds this file when a crate is unpacked. Without it another program is still at it, or was stopped.
        done = (HOME / ".cargo/registry/src").glob(f"*/{name}-{lock.get(name, '')}/.cargo-ok")
        found = sorted(p.parent for p in done)
        return found[0] if lock.get(name) and found else None

    def manifest(self, folder):
        """(manifest, the workspace's own tables, the folder those are relative to)"""
        read = tomllib.loads((folder / "Cargo.toml").read_text())
        for above in [folder, *folder.parents]:
            if (above / "Cargo.toml").exists():
                top = tomllib.loads((above / "Cargo.toml").read_text())
                if "workspace" in top:
                    for key, value in read["package"].items():
                        if isinstance(value, dict) and value.get("workspace"):
                            read["package"][key] = top["workspace"]["package"][key]
                    return read, top["workspace"], above
        return read, {}, folder

    def dependencies(self, folder, kinds, wanted, lock):
        """[(name in the code, crate)], and the features that are on."""
        read, workspace, above = self.manifest(folder)
        table, on, todo = read.get("features", {}), set(), [*wanted]
        while todo:
            feature = todo.pop()
            if feature not in on:
                on.add(feature)
                todo += table.get(feature, [])
        out = []
        tables = [read, *(t for condition, t in read.get("target", {}).items() if holds(condition))]
        for kind in kinds:
            for name, spec in [pair for t in tables for pair in t.get(kind, {}).items()]:
                base = folder
                if isinstance(spec, dict) and spec.get("workspace"):
                    base, spec = above, {**as_table(workspace["dependencies"][name]), **spec}
                spec = as_table(spec)
                if spec.get("optional") and not on & {name, f"dep:{name}"}:
                    continue
                there = self.place(base, spec.get("package", name), spec, lock)
                features = [*spec.get("features", []), *(["default"] if spec.get("default-features", True) else [])]
                crate = self.library(there, features, lock) if there else None
                if crate is not None:
                    out.append((name.replace("-", "_"), crate))
        return read, out, on & set(table)

    def library(self, folder, features, lock, member=False):
        if folder not in self.known:
            self.known[folder] = None  # a circle of dev-dependencies ends here
            read, deps, on = self.dependencies(folder, ["dependencies"], features, lock)
            root = folder / read.get("lib", {}).get("path", "src/lib.rs")
            if root.exists() and not read.get("lib", {}).get("proc-macro"):
                name = read.get("lib", {}).get("name", read["package"]["name"])
                self.known[folder] = self.add(name, root, folder, read["package"], deps, on, member)
        return self.known[folder]

    def member(self, folder, lock):
        """A crate of ours: its library, programs, tests and examples."""
        lib = self.library(folder, ["default"], lock, member=True)
        read, deps, on = self.dependencies(folder, ["dependencies", "dev-dependencies"], ["default"], lock)
        package = read["package"]
        if lib is not None:
            deps.append((package["name"].replace("-", "_"), lib))
        bins = {b["name"]: folder / b.get("path", "src/main.rs") for b in read.get("bin", [])}
        if not bins and (folder / "src/main.rs").exists():
            bins[package["name"]] = folder / "src/main.rs"
        for path in sorted((folder / "src/bin").glob("*.rs")):
            bins.setdefault(path.stem, path)
        for name, root in bins.items():
            self.add(f"{name}_bin", root, folder, package, deps, on)
        for kind in ("tests", "examples"):
            for root in sorted((folder / kind).glob("*.rs")):
                self.add(f"{root.stem}_{kind}", root, folder, package, deps, on, bins=bins)


def as_table(spec):
    return spec if isinstance(spec, dict) else {"version": spec}


def look(tree, fsim=False):
    """[(file, line, column, code, what)] of every error in a checkout, and the number of crates read."""
    chain = toolchain()
    if chain is None:
        raise SystemExit(f"no toolchain here from {OLDEST} on has both rust-analyzer and rust-src")
    folders = [tree / "workers/fsim"] if fsim else [
        tree / m for m in tomllib.loads((tree / "Cargo.toml").read_text())["workspace"]["members"]]
    lock_file = (folders[0] if fsim else tree) / "Cargo.lock"
    lock = {p["name"]: p["version"] for p in tomllib.loads(lock_file.read_text())["package"] if "source" in p}
    crates = Crates(tree, pinned() if fsim else {})
    for folder in folders:
        crates.known.pop(folder, None)
        crates.library(folder, ["default"], lock, member=True)
    for folder in folders:
        crates.member(folder, lock)
    with tempfile.TemporaryDirectory(prefix="quick-types-") as home:
        (pathlib.Path(home) / "rust-project.json").write_text(json.dumps({
            "sysroot": str(chain), "sysroot_src": str(chain / "lib/rustlib/src/rust/library"), "crates": crates.rows}))
        done = subprocess.run(
            [chain / "bin/rust-analyzer", "diagnostics", "--disable-build-scripts", "--disable-proc-macros",
             "--severity", "error", home], capture_output=True, text=True, check=False)
    if "diagnostic scan complete" not in done.stdout:
        raise SystemExit(f"rust-analyzer did not finish:\n{done.stderr[-2000:]}")
    return sorted(errors(done.stdout) | unnamed(folders)), len(crates.rows)


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    a.add_argument("--fsim", action="store_true", help="look at workers/fsim instead of the workspace")
    a.add_argument("--tree", type=pathlib.Path, default=ROOT, help="another copy of the checkout")
    args = a.parse_args()
    tree = args.tree.resolve()
    found, crates = look(tree, args.fsim)
    for file, line, column, code, what in found:
        print(f"{os.path.relpath(file, tree)}:{line}:{column}: {code}: {what}")
    print(f"{len(found)} type errors in {crates} crates, programs, tests and examples. This is not a compile.")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
