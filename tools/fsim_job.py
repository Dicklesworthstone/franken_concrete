#!/usr/bin/env python3
"""Build and test workers/fsim on one remote worker, with FrankenSim and asupersync at the pinned commits.

    python3 -I tools/fsim_job.py [--commit HEAD]

`workers/fsim` depends on crates in two sibling repositories. An rch job ships one folder, so this script exports into
one folder what the build reads: this repository's commit, and from each sibling the crates that the worker depends on,
directly or not. The commits come from `[package.metadata.pins]` in `workers/fsim/Cargo.toml`.

The worker runs the tests, clippy and rustfmt, compares every case with its measurements, and solves every case once.
Logs, tables, solved fields and `build.json` (compiler, pins, the program's SHA-256) come back to
`target/fsim/<commit>/out/`.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import pathlib
import posixpath
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
WORKER = "workers/fsim"
OUT = "out"
SOLVED_WITH = "LOD1"  # the inputs an engineer had before the pour; see the contract
KILN_FIT = "kiln-elizabeth"  # fitted to its own shell; every other kiln takes its lining and is computed blind
# What the two siblings' own manifests, sources or build scripts read outside their crates' folders.
ALSO = {
    "frankensim": ["Cargo.toml", "Cargo.lock", "constellation.lock", "data/matdb/GRADES.tsv",
                   "data/matdb/PROPERTY_NAMES.tsv"],
    "asupersync": ["Cargo.toml", "build.rs", "src", "tests", "benches", "examples", "scripts"],
}
# A file that a source compiles in, by its path from that source's folder or from its crate's.
INCLUDED = re.compile(
    r'include(?:_str|_bytes)?!\s*\(\s*(concat!\s*\(\s*env!\s*\(\s*"CARGO_MANIFEST_DIR"\s*\)\s*,\s*)?"([^"]+)"')


def head_green():
    spec = importlib.util.spec_from_file_location("head_green", ROOT / "tools/head_green.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def git(repo, *args):
    return subprocess.run(["git", *args], cwd=repo, check=True, capture_output=True).stdout


def toml_at(repo, commit, path):
    return tomllib.loads(git(repo, "show", f"{commit}:{path}").decode())


def dependencies(manifest, locked):
    """Every normal and build dependency; an optional one only if the lock file lists it, so a feature turned it on."""
    for table in [manifest, *manifest.get("target", {}).values()]:
        for kind in ("dependencies", "build-dependencies"):
            for name, spec in table.get(kind, {}).items():
                if isinstance(spec, dict) and (not spec.get("optional") or spec.get("package", name) in locked):
                    yield name, spec


def closure(commit, pins):
    """{sibling: folders} of the path dependencies of the worker, followed through both siblings."""
    roots = {name: toml_at(ROOT.parent / name, pin, "Cargo.toml") for name, pin in pins.items()}
    lock = toml_at(ROOT, commit, f"{WORKER}/Cargo.lock")
    locked = {package["name"] for package in lock["package"] if "source" not in package}
    found, todo, seen = {name: set() for name in pins}, [], set()

    def follow(repo, folder, manifest):
        seen.add(manifest["package"]["name"])
        for name, spec in dependencies(manifest, locked):
            base = folder
            if spec.get("workspace"):
                spec, base = roots[repo]["workspace"]["dependencies"][name], "."
            if isinstance(spec, dict) and "path" in spec:
                there = posixpath.normpath(posixpath.join(repo, base, spec["path"]))
                sibling, _, path = there.partition("/")
                if sibling in pins:
                    todo.append((sibling, path or "."))
                elif sibling != ROOT.name:
                    raise SystemExit(f"{repo}/{folder} needs {name} from {sibling}, which has no pin")

    follow(ROOT.name, WORKER, toml_at(ROOT, commit, f"{WORKER}/Cargo.toml"))
    while todo:
        repo, folder = todo.pop()
        if folder not in found[repo]:
            found[repo].add(folder)
            path = posixpath.normpath(posixpath.join(folder, "Cargo.toml"))
            follow(repo, folder, toml_at(ROOT.parent / repo, pins[repo], path))
    if missing := locked - seen - {"fconc-core"}:
        raise SystemExit(f"the lock file lists crates the export would lack: {sorted(missing)}")
    return found


def lacking(target):
    """The files below `target` that its Rust sources compile in and that are not there, as paths from `target`."""
    found = set()
    for source in target.rglob("*.rs"):
        for from_crate, path in INCLUDED.findall(source.read_text(errors="replace")):
            base = source.parent
            if from_crate:
                base = next(folder for folder in source.parents if (folder / "Cargo.toml").exists())
            file = posixpath.normpath((base / path.lstrip("/")).as_posix())
            if not os.path.exists(file) and file.startswith(target.as_posix() + "/"):
                found.add(posixpath.relpath(file, target.as_posix()))
    return found


def export(repo, commit, paths, tree):
    """Puts `paths` of the commit into the tree, with every file that their sources compile in; returns those files."""
    target = tree / repo.name
    target.mkdir()
    committed = set(git(repo, "ls-tree", "-r", "-z", "--name-only", commit).decode().split("\0"))
    more = set()
    while paths:
        tar = git(repo, "archive", commit, *paths)
        subprocess.run(["tar", "-x", "-m", "-C", target], input=tar, check=True)
        # What no commit holds is not needed: a test writes it, or a comment shows it.
        paths = sorted((lacking(target) & committed) - more)
        more.update(paths)
    return sorted(more)


def on_worker(pins):
    """The remote half."""
    here, out, why = ROOT / WORKER, ROOT.parent / OUT, head_green().why
    out.mkdir(exist_ok=True)
    build = ROOT.parent / "build"
    env = {**os.environ, "CARGO_TARGET_DIR": str(build), "CARGO_BUILD_BUILD_DIR": str(build),
           "CARGO_PROFILE_DEV_DEBUG": "line-tables-only", "CARGO_PROFILE_TEST_DEBUG": "line-tables-only"}
    bad = []

    def run(name, argv, keep=None):
        t0 = time.monotonic()
        p = subprocess.run(argv, cwd=here, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                           errors="replace")
        (out / f"{name}.log").write_text(p.stdout + p.stderr)
        if keep:
            (out / keep).write_text(p.stdout)
        print(f"{name}: exit {p.returncode}, {time.monotonic() - t0:.0f} s", flush=True)
        if p.returncode != 0:
            bad.append(name)
            print(why(p.stdout + p.stderr), flush=True)
        return p.stdout

    run("test", ["cargo", "test", "--locked", "--no-fail-fast", "-j", "1"])
    run("build", ["cargo", "build", "--locked", "-j", "1"])
    program = build / "debug/fconc-fsim-worker"
    if program.exists():
        version = run("rustc", ["rustc", "-vV"])
        digest = hashlib.sha256(program.read_bytes()).hexdigest()
        (out / "build.json").write_text(json.dumps({"pins": pins, "rustc": version, "sha256": digest}, indent=1) + "\n")
        for case in sorted(here.glob("cases/kiln-*.json")):
            relative = str(case.relative_to(here))
            blind = [] if case.stem == KILN_FIT else ["--fit", f"cases/{KILN_FIT}.json"]
            for wall in ("solid", "radial"):
                how = [str(program), "kiln", relative, *blind, "--wall", wall]
                run(f"{case.stem}-{wall}", how, f"{case.stem}-{wall}.txt")
                run(f"solve-{case.stem}-{wall}", [*how, "--json", "--made-with", pins["frankensim"]],
                    f"{case.stem}-{wall}.json")
        for case in sorted(here.glob("cases/austin-*.json")):
            relative = str(case.relative_to(here))
            run(f"compare-{case.stem}", [str(program), "compare", relative], f"compare-{case.stem}.txt")
            run(f"solve-{case.stem}", [str(program), "solve", relative, "--inputs", SOLVED_WITH, "--made-with",
                                       pins["frankensim"]], f"{case.stem}.json")
    run("clippy", ["cargo", "clippy", "--locked", "--all-targets", "--keep-going", "-j", "1", "--", "-D", "warnings"])
    run("fmt", ["cargo", "fmt", "--", "--check"])
    shutil.rmtree(build, ignore_errors=True)
    print(f"failed: {bad}" if bad else "every step passed", flush=True)
    return 8 if bad else 0


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    a.add_argument("--commit", default="HEAD")
    a.add_argument("--wait-hours", type=float, default=24, help="how long to wait for a place and in the queue")
    a.add_argument("--size", action="store_true", help="export, print what would be shipped, and stop")
    a.add_argument("--on-worker", metavar="PINS", help=argparse.SUPPRESS)
    args = a.parse_args()
    if args.on_worker:
        return on_worker(json.loads(args.on_worker))
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(4))  # unwinds, so the request and the export are cleaned up
    commit = git(ROOT, "rev-parse", "--verify", args.commit + "^{commit}").decode().strip()
    pins = toml_at(ROOT, commit, f"{WORKER}/Cargo.toml")["package"]["metadata"]["pins"]
    with tempfile.TemporaryDirectory(prefix="fconc-fsim-") as folder:
        tree = pathlib.Path(folder)
        ours = ["Cargo.toml", "Cargo.lock", "LICENSE", "rustfmt.toml", "crates/fconc-core", WORKER, "tools"]
        export(ROOT, commit, ours, tree)
        for name, folders in closure(commit, pins).items():
            export(ROOT.parent / name, pins[name], sorted({*ALSO[name], *folders} - {"."}), tree)
        if args.size:
            for path in sorted(tree.iterdir()):
                files = [f for f in path.rglob("*") if f.is_file()]
                print(f"{path.name}: {len(files)} files, {sum(f.stat().st_size for f in files) >> 20} MiB")
            return 0
        dest = ROOT / "target/fsim" / commit
        if dest.exists():
            dest.rename(dest.with_name(f"{commit}.{int(time.time())}"))
        dest.mkdir(parents=True)
        # The export lies outside rch's projects folder and has no manifest of its own; this is how rch wants to be told
        # that everything the job reads is inside it.
        os.environ["RCH_CANONICAL_PROJECT_ROOT"] = str(tree.resolve())
        argv = ["python3", "-I", f"{ROOT.name}/tools/fsim_job.py", "--on-worker", json.dumps(pins)]
        e, code = head_green().job(argv, OUT, tree, dest, args.wait_hours * 3600)
    print(f"rch: {e.get('outcome', 'no result')} on {e.get('worker_id')}, exit {code}; see {dest.relative_to(ROOT)}")
    return 0 if code == 0 and e.get("outcome") == "completed" else 8


if __name__ == "__main__":
    sys.exit(main())
