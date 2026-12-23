#!/usr/bin/env python3
"""Look for type errors in the Rust of this checkout in about 20 seconds, without cargo and without a build slot.

    python3 -I tools/quick_types.py            every crate of the workspace, with its tests and examples
    python3 -I tools/quick_types.py --fsim     workers/fsim, against FrankenSim at the pinned commit

rust-analyzer reads the files as they are now and names wrong types, unknown names, missing arguments, fields and match
arms. It is not the compiler. It does not see a use after a move, two mutable borrows, a missing `mut`, some trait
bounds, unused names, other lints or test results. Those need the remote build (`tools/head_green.py`,
`tools/fsim_job.py`), and a clean run here is no evidence that anything compiles. `tools/test_quick_types.py` plants
errors and requires them to be found.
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
HOME = pathlib.Path.home()
CFG = ["debug_assertions", "unix", 'panic="unwind"', 'target_family="unix"', 'target_os="macos"', 'target_arch="aarch64"',
       'target_endian="little"', 'target_pointer_width="64"', 'target_has_atomic="64"', 'target_has_atomic="ptr"']
# What fconc-core's build script would set.
BUILT = {"FCONC_RUSTC_RELEASE": "1.95.0", "FCONC_RUSTC_COMMIT_DATE": "2026-01-01", "FCONC_TARGET": "aarch64-apple-darwin"}
FOUND = re.compile(r"^at crate \S+, file (.*?): Error (\w+)\(?\"?([^\")]*)\"?\)? from LineCol { line: (\d+), col: (\d+) }"
                   r" to LineCol {[^}]*}: (.*)", re.M)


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
    """The newest toolchain that has both rust-analyzer and the standard library's sources, or None."""
    for folder in sorted((HOME / ".rustup/toolchains").glob("nightly-20*"), reverse=True):
        if (folder / "bin/rust-analyzer").exists() and (folder / "lib/rustlib/src/rust/library").exists():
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
        found = sorted((HOME / ".cargo/registry/src").glob(f"*/{name}-{lock.get(name, '')}"))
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
        raise SystemExit("no toolchain here has both rust-analyzer and rust-src")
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
    return sorted(errors(done.stdout)), len(crates.rows)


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
