#!/usr/bin/env python3
"""Rehearse a release with `dsr`, and write the two receipts that a release needs (plan §30.11; GATE-REL-DSR-01, BD-061).

    python3 -I tools/release.py plan [--commit HEAD]
    python3 -I tools/release.py qualify target/head-green/COMMIT/head-green-out [--out FILE]
    python3 -I tools/release.py receipt FILE --commit SHA [--target TRIPLE] [--out FILE]

`plan` builds nothing and publishes nothing. It clones the commit into a temporary folder, gives `dsr` the description in
`release/dsr/` as its only settings, and asks for what a release would do. It fails unless

- `dsr repos validate` accepts the description, and refuses one whose two files name another repository or other targets;
- the dry run and the build recipe are together exactly `release/dsr/plan.json`;
- the required checks are still planned with `--skip-checks`, and a list of ordinary checks alone is not.

`qualify` reads what `tools/head_green.py` brought back from one commit. Every gate that is in force at the milestone must
have a passing record of that commit for each of its commands, with its run log; otherwise it names the gates and exits 8.
Then it writes the qualification receipt. It takes the records' word: `xtask check-head-green` judges the run, and
`fconc-verify gaterec` works one record out again.

`receipt` is for the machine that built FILE. It writes the release receipt: the file's SHA-256, and the commit, toolchain,
closure and numeric profile that `fconc-verify release` compares with the qualification. Toolchain and profile name the
machine type, so a file for a Mac does not pass with a qualification from Linux.
"""
import argparse
import hashlib
import importlib.util
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
DESCRIPTION = "release/dsr"
# What `dsr` may take per check. Its own limit of an hour is shorter than the wait for a worker.
CHECK_SECONDS = "86400"
UNDECLARED = {"class": "Undeclared", "provider": None, "model": None, "session_id": None}


def reference():
    """The Python twin of the certificates: BLAKE3, canonical JSON and the registered numeric profiles."""
    path = ROOT / "crates/fconc-ledger/reference/certificate.py"
    spec = importlib.util.spec_from_file_location("certificate", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


CERTIFICATE = reference()


def git(*args, cwd=ROOT):
    return subprocess.run(["git", *args], cwd=cwd, check=True, capture_output=True).stdout


def in_force(atlas, gates):
    """{gate: its rows} of the gates with a leg in force at the current milestone, as `fconc-verify` reads them."""
    number = lambda name: int(name.removeprefix("M"))
    now = number(tomllib.loads(atlas)["current_milestone"])
    found = {}
    for row in tomllib.loads(gates)["gate"]:
        if number(row["from"]) <= now <= number(row.get("until", f"M{now}")):
            found.setdefault(row["id"], []).append(row)
    return found


def bound(commit, toolchain, closure):
    """The fields that both receipts share."""
    canonical, blake3 = CERTIFICATE.canonical, CERTIFICATE.blake3
    profile = CERTIFICATE.profile("Exact", toolchain["target"], toolchain["version"], toolchain["channel"])
    return {"source_commit": commit, "toolchain_hash": blake3(canonical(toolchain)).hex(), "closure_digest": closure,
            "numeric_profile_digest": profile["digest"]}


def qualification(folder, atlas, gates):
    """(the receipt of this run, or None; what is missing)."""
    folder = pathlib.Path(folder)
    commit = json.loads((folder / "run.json").read_text())["commit"]
    commit_digest = CERTIFICATE.blake3(commit.encode()).hex()
    missing, passed, toolchains, closures = [], set(), [], set()
    for gate, rows in sorted(in_force(atlas, gates).items()):
        before = len(missing)
        for row in rows:
            for command in row["commands"]:
                stem = folder / "gate-records" / f"{gate}__{row['leg']}__{command}"
                try:
                    record = json.loads(pathlib.Path(f"{stem}.gaterec.json").read_bytes())
                    log = pathlib.Path(f"{stem}.runlog.jsonl").read_bytes()
                except FileNotFoundError:
                    missing.append(f"{gate}: {command} has no record")
                    continue
                inputs = {one["name"]: one["blake3"] for one in record["inputs"]}
                if (record["gate"], record["leg"]) != (gate, row["leg"]):
                    missing.append(f"{gate}: {command} has the record of {record['gate']} {record['leg']}")
                elif record["verdict"]["kind"] != "Pass":
                    missing.append(f"{gate}: {command} ended {record['verdict']['kind']}")
                elif inputs.get("commit") != commit_digest:
                    missing.append(f"{gate}: {command} has a record of another commit")
                elif CERTIFICATE.blake3(log).hex() != record["run_log"]["blake3"]:
                    missing.append(f"{gate}: {command} has another run log than its record says")
                if record["toolchain"] not in toolchains:
                    toolchains.append(record["toolchain"])
                closures |= {digest for name, digest in inputs.items() if name == "repo:registries/closure.toml"}
        if len(missing) == before:
            passed.add(gate)
    if len(toolchains) != 1 or len(closures) != 1:
        missing.append(f"the records name {len(toolchains)} toolchains and {len(closures)} lists of dependencies, not 1")
    if missing:
        return None, missing
    return {**bound(commit, toolchains[0], closures.pop()), "passed_gates": sorted(passed), "runner": UNDECLARED,
            "authors": []}, []


def toolchain_of(version_text, target):
    """The toolchain that `rustc -vV` describes, in the words of a gate record."""
    fields = dict(line.split(": ", 1) for line in version_text.splitlines() if ": " in line)
    release, target = fields["release"], target or fields["host"]
    if "-nightly" in release or "-dev" in release:
        return {"channel": "Nightly", "version": fields["commit-date"], "target": target}
    return {"channel": "Beta" if "-beta" in release else "Stable", "version": release, "target": target}


def release_receipt(data, commit, toolchain, closure_text):
    shared = bound(commit, toolchain, CERTIFICATE.blake3(closure_text).hex())
    return {**shared, "artifact_sha256": hashlib.sha256(data).hexdigest(), "runner": UNDECLARED, "authors": []}


class Dsr:
    """`dsr` with a settings folder of its own, on a clean clone of one commit."""

    def __init__(self, base, commit):
        self.base, self.clone = pathlib.Path(base), pathlib.Path(base) / "source"
        git("clone", "--quiet", "--shared", "--no-checkout", str(ROOT), str(self.clone))
        git("checkout", "--quiet", "--detach", commit, cwd=self.clone)
        self.runs = 0

    def __call__(self, *words, change=None):
        """(exit, the details it printed), with one text of `repos.yaml` changed first if asked."""
        self.runs += 1
        folder = self.base / str(self.runs)
        shutil.copytree(self.clone / DESCRIPTION, folder / "config")
        for path in (folder / "config").rglob("*.yaml"):
            path.write_text(path.read_text().replace("@ROOT@", str(self.clone)))
        if change:
            path, (old, new) = folder / "config/repos.yaml", change
            text = path.read_text()
            if text.count(old) != 1:
                raise SystemExit(f"release: repos.yaml has {text.count(old)} times {old!r}, not 1")
            path.write_text(text.replace(old, new))
        own = {"DSR_CONFIG_DIR": folder / "config", "DSR_CACHE_DIR": folder / "cache", "DSR_STATE_DIR": folder / "state",
               "DSR_QUALITY_LOG_DIR": folder / "quality", "NO_COLOR": "1"}
        env = {k: v for k, v in os.environ.items() if not k.startswith(("DSR_", "ACT_", "SIGNING_"))}
        env |= {k: str(v) for k, v in own.items()}
        # On a busy machine `dsr` needs minutes to look through the clone.
        try:
            done = subprocess.run(["dsr", "--json", *words], cwd=self.clone, env=env, capture_output=True, text=True,
                                  timeout=1800)
        except subprocess.TimeoutExpired:
            raise SystemExit(f"release: dsr {words[0]} did not end within half an hour, so nothing is known") from None
        try:
            return done.returncode, json.loads(done.stdout)["details"]
        except (json.JSONDecodeError, KeyError):
            return done.returncode, {"error": done.stderr[-400:]}


def planned(details, recipe):
    """What a release does, without this machine's paths and host names."""
    targets = []
    for target in details["targets"]:
        platform = target["platform"]
        triple = recipe["target_triples"][platform]
        targets.append({
            "platform": platform, "target_triple": triple, "method": target["method"],
            "build_cmd": recipe["cross_compile"][platform]["build_cmd"],
            "env": {**recipe["env"], **recipe["cross_compile"][platform]["env"]},
            "archive": recipe["artifact_naming"].replace("${version}", details["version"].removeprefix("v")).replace(
                "${target_triple}", triple) + "." + recipe["archive_format"][platform.split("/")[0]]})
    same = {key: details[key] for key in ("repo", "tool", "version", "build_purpose", "publishable", "mode")}
    return {**same, "binaries": recipe["workspace_binaries"], "include_files": recipe["include_files"],
            "targets": targets}


def plan(commit):
    """Yields (what was asked, whether it came out right, what came)."""
    with tempfile.TemporaryDirectory(prefix="fconc-release-") as base:
        dsr = Dsr(base, commit)
        version = tomllib.loads((dsr.clone / "Cargo.toml").read_text())["workspace"]["package"]["version"]
        recipe_file = dsr.clone / DESCRIPTION / "repos.d/fconc.yaml"
        recipe = json.loads(subprocess.run(["yq", "-o=json", ".", str(recipe_file)], check=True,
                                           capture_output=True).stdout)

        validate = ("repos", "validate", "--repo", "fconc")
        code, details = dsr(*validate)
        yield "dsr accepts the description", code == 0, details
        repo = ("    repo: Dicklesworthstone/franken_concrete\n", "    repo: Dicklesworthstone/another\n")
        targets = ("    language: rust\n", "    language: rust\n    targets: [linux/arm64]\n")
        for what, change in (("another repository", repo), ("other targets", targets)):
            code, details = dsr(*validate, change=change)
            yield f"dsr refuses {what} in one of the two files", code not in (0, None), {"exit": code}

        code, details = dsr("build", "fconc", "--dry-run", "--version", version)
        registered = json.loads((dsr.clone / DESCRIPTION / "plan.json").read_text())
        found = planned(details, recipe) if code == 0 else details
        yield "the dry run is the registered plan", found == registered, found

        checks = ("quality", "--tool", "fconc", "--dry-run", "--skip-checks", "--work-dir", str(dsr.clone),
                  "--check-timeout", CHECK_SECONDS)
        required = json.loads(subprocess.run(
            ["yq", "-o=json", ".tools.fconc.required_checks", str(dsr.clone / DESCRIPTION / "repos.yaml")],
            check=True, capture_output=True).stdout)
        code, details = dsr(*checks)
        asked = [one["command"] for one in details.get("checks", []) if one["status"] == "planned"]
        yield "--skip-checks keeps the required checks", code == 2 and asked == required and len(asked) == 2, asked
        code, details = dsr(*checks, change=("    required_checks:\n", "    checks:\n"))
        asked = [one["command"] for one in details.get("checks", []) if one["status"] == "planned"]
        yield "ordinary checks alone do not stand in for them", not asked, {"exit": code, "planned": asked}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    one = commands.add_parser("plan")
    one.add_argument("--commit", default="HEAD")
    one = commands.add_parser("qualify")
    one.add_argument("folder")
    one.add_argument("--out")
    one = commands.add_parser("receipt")
    one.add_argument("file")
    one.add_argument("--commit", required=True)
    one.add_argument("--target")
    one.add_argument("--out")
    args = parser.parse_args()

    if args.command == "plan":
        absent = [tool for tool in ("dsr", "yq", "git") if not shutil.which(tool)]
        if absent:
            print(f"release: {', '.join(absent)} is not installed, so nothing was rehearsed", file=sys.stderr)
            return 5
        commit = git("rev-parse", "--verify", f"{args.commit}^{{commit}}").decode().strip()
        wrong = 0
        for what, right, came in plan(commit):
            wrong += not right
            print(json.dumps({"commit": commit, "step": what, "right": right, "found": came}, ensure_ascii=False))
        return 8 if wrong else 0

    if args.command == "qualify":
        commit = json.loads(pathlib.Path(args.folder, "run.json").read_text())["commit"]
        atlas, gates = (git("show", f"{commit}:registries/{name}.toml").decode() for name in ("atlas", "gates"))
        receipt, missing = qualification(args.folder, atlas, gates)
        for line in missing:
            print(line, file=sys.stderr)
        if receipt is None:
            total = len(in_force(atlas, gates))
            print(f"release: {commit} does not qualify; {total} gates are in force", file=sys.stderr)
            return 8
        out = args.out or str(pathlib.Path(args.folder, "qualification.json"))
    else:
        commit = git("rev-parse", "--verify", f"{args.commit}^{{commit}}").decode().strip()
        told = subprocess.run(["rustc", "-vV"], check=True, capture_output=True, text=True, cwd=ROOT).stdout
        closure = git("show", f"{commit}:registries/closure.toml")
        data = pathlib.Path(args.file).read_bytes()
        receipt = release_receipt(data, commit, toolchain_of(told, args.target), closure)
        out = args.out or f"{args.file}.receipt.json"
    pathlib.Path(out).write_bytes(CERTIFICATE.canonical(receipt) + b"\n")
    print(out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
