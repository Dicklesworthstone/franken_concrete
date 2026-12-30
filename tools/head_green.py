#!/usr/bin/env python3
"""Run every check of GATE-HEAD-GREEN-01 on one commit and write down what happened (plan §44.2, §44.14; BD-091).

    python3 -I tools/head_green.py [--commit HEAD] [--only STEP ...] [--keep] [--list]

The steps are the workspace build, every package's tests, clippy, `xtask check-all`, the four gates of the dispatch day,
the gate that runs every command without a network, the one that replays certified answers, the README's commands, the
generated-file checks and every Python test. They run one after another in one remote job, so a busy fleet is queued for
once. The job is sent from a fresh export of the commit, so edits in the working tree cannot help or hurt, and no
earlier build is reused.

This script judges nothing. The worker writes `run.json` and one log per step; then `xtask check-head-green` applies the
pass rule to `run.json` and writes the gate record. Everything comes back to `target/head-green/<commit>/`. The job also
prints its results, packed, because rch may end a job for its disk or time before it copies them. A step has two
outcomes:

- `Ran`: the command ran to its end, and its exit code is recorded.
- `NotRun`: it was refused, never started, or was cut off by a time limit. It is never a pass.

`--keep` copies the gate records to `archive/gate-records/<commit>/`, only for a commit in the history of `main` whose
head-green record is a pass. To test edits before committing them, give `--commit` a commit object that is on no branch
(`git commit-tree`); its records cannot be kept.
"""
import argparse
import base64
import hashlib
import io
import itertools
import json
import os
import pathlib
import re
import shutil
import signal
import subprocess
import sys
import tarfile
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
OUT = "head-green-out"  # on the worker, and brought back
RESULT = re.compile(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;", re.M)
PY_RAN = re.compile(r"^Ran (\d+) tests? in [\d.]+s\n\n(OK|FAILED)(?: \((.*)\))?$", re.M)
# The lines of a failed step that say why: a failed test, a compiler error, a panic, a gate's violation.
WHY = re.compile(r"^test .* FAILED$|^error|panicked at|\(exit \d+\)|^(FAIL|ERROR): |^\w*(Error|Exception|Refusal): ")
PACKED = "head-green-out, packed: "  # begins the line before the results that a job prints
BUILD = "head-green-build"  # on the worker, and deleted there at the end
JOB_LIMIT_S = 6 * 3600  # one job for everything needs more than rch's 5 to 30 minute default limits
RETRY_S = 8  # a place in a full queue opens about twice a minute and is taken within seconds
PYTHON = ("crates", "planning", "tools")  # the folders whose test_*.py files are steps
XTASK = ["cargo", "run", "--locked", "-p", "xtask", "-j", "1", "--"]
# The gates that play whole days, run test files or run other programs, so check-all leaves them out.
LONG_GATES = ("check-gym-loop", "check-day-rules", "check-twin-load", "check-day-ceiling", "check-ot-egress",
              "check-certificates", "check-robot-docs")


def unittest_counts(text):
    """(passed, failed, skipped) of each Python unittest run in `text`."""
    out = []
    for ran, _, detail in PY_RAN.findall(text):
        n = {k: int(v) for k, v in re.findall(r"(\w+)=(\d+)", detail)}
        failed = n.get("failures", 0) + n.get("errors", 0)
        out.append((max(0, int(ran) - failed - n.get("skipped", 0)), failed, n.get("skipped", 0)))
    return out


def why(text):
    """The lines of a failed step that say why it failed, a compiler error with its place and a panic with its words;
    else the last lines."""
    said = text.splitlines()
    found = []
    for i, (line, after) in enumerate(zip(said, [*said[1:], ""])):
        if WHY.search(line):
            found.append(line + (f"  {after.strip()}" if after.lstrip().startswith("-->") else ""))
            if "panicked at" in line:
                found += itertools.takewhile(lambda more: more and not more.startswith("note: "), said[i + 1:i + 5])
    return "\n".join("  | " + line[:300] for line in found[:40] or said[-12:])


def steps(commit):
    """(name, package or "", argv) for every step."""
    out = [("build", "", ["cargo", "build", "--locked", "--workspace", "-j", "1"])]
    members = re.search(r"^members = \[(.*?)\]", (ROOT / "Cargo.toml").read_text(), re.S | re.M).group(1)
    # One package per step, so that a package whose tests all vanished shows up as a zero of its own.
    for package in [pathlib.PurePath(m).name for m in re.findall(r'"([^"]+)"', members)]:
        out.append((f"test-{package}", package,
                    ["cargo", "test", "--locked", "--no-fail-fast", "-j", "1", "-p", package]))
    out.append(("clippy", "", ["cargo", "clippy", "--locked", "--workspace", "--all-targets", "--keep-going", "-j", "1",
                               "--", "-D", "warnings"]))
    for check in ("check-all", *LONG_GATES):
        out.append((check, "", [*XTASK, check, "--commit", commit, "--records", f"{OUT}/gate-records"]))
    out.append(("readme-examples", "",
                ["python3", "-I", "tools/readme_examples.py", "--build", "--out", f"{OUT}/readme"]))
    out.append(("generated-files", "", ["python3", "-I", "tools/gen_verbs.py", "--check"]))
    out.append(("forecast-lanes", "", ["python3", "-I", "tools/week1/forecast_lanes.py", "--check"]))
    # Every Python test there is; check-head-green looks for the same files. workers/ has its own job.
    for p in sorted(p.relative_to(ROOT) for top in PYTHON for p in (ROOT / top).rglob("test_*.py")):
        out.append((f"py-{'.'.join(p.with_suffix('').parts)}", "", ["python3", "-I", p.as_posix()]))
    return out


def pack(folder):
    """A folder as lines of text. rch may end a job before it copies the results; what the job printed has arrived."""
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode="w:gz") as tar:
        tar.add(folder, arcname=OUT)
    text = base64.b64encode(data.getvalue()).decode()
    lines = [text[i:i + 4000] for i in range(0, len(text), 4000)]
    digest = hashlib.sha256(data.getvalue()).hexdigest()
    return "\n".join([f"{PACKED}{len(lines)} lines, sha256 {digest}", *lines])


def unpack(said, dest):
    """Puts the results that a job printed into `dest`, only if they are whole."""
    lines = said.splitlines()
    for i, line in enumerate(lines):
        if m := re.fullmatch(re.escape(PACKED) + r"(\d+) lines, sha256 ([0-9a-f]{64})", line):
            try:
                data = base64.b64decode("".join(lines[i + 1:i + 1 + int(m[1])]), validate=True)
            except ValueError:
                return False
            if hashlib.sha256(data).hexdigest() == m[2]:
                with tarfile.open(fileobj=io.BytesIO(data)) as tar:
                    tar.extractall(dest, filter="data")
                return True
    return False


def on_worker(commit, wanted):
    """The remote half: runs the wanted steps, saves run.json after each one, then has xtask judge the whole."""
    out = ROOT / OUT
    out.mkdir(exist_ok=True)
    # A job has to name its own build folder: a worker's default one is read-only inside a job.
    build = os.environ.get("CARGO_TARGET_DIR") or str(ROOT / BUILD)
    # No debug data: rch ends a job whose folders grow by more than 10 GiB, and a panic names its line without it.
    env = {**os.environ, "CARGO_TARGET_DIR": build, "CARGO_BUILD_BUILD_DIR": build,
           "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0"}
    print(f"building in {build} with {shutil.disk_usage(ROOT).free >> 30} GiB free", flush=True)
    rows = [{"name": name, "package": package, "command": argv, "outcome": "NotRun", "reason": "not reached"}
            for name, package, argv in steps(commit)]
    for row in rows:
        if wanted and row["name"] not in wanted:
            row["reason"] = "not asked for"
            continue
        t0 = time.monotonic()
        p = subprocess.run(row["command"], cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                           text=True, errors="replace")
        log = p.stdout.encode()
        (out / f"{row['name']}.log").write_bytes(log)
        counts = [tuple(map(int, m)) for m in RESULT.findall(p.stdout)] + unittest_counts(p.stdout)
        del row["reason"]
        row.update(outcome="Ran", exit=str(p.returncode), passed=str(sum(c[0] for c in counts)),
                   failed=str(sum(c[1] for c in counts)), ignored=str(sum(c[2] for c in counts)),
                   test_binaries=str(len(counts)), log_sha256=hashlib.sha256(log).hexdigest())
        print(f"{row['name']}: exit {p.returncode}, {row['passed']} passed, {row['failed']} failed, "
              f"{time.monotonic() - t0:.0f} s", flush=True)
        if p.returncode != 0:
            print(why(p.stdout), flush=True)
        (out / "run.json").write_text(json.dumps({"commit": commit, "steps": rows}, indent=1) + "\n")
    judge = [*XTASK, "check-head-green", "--run", f"{OUT}/run.json", "--commit", commit, "--records",
             f"{OUT}/gate-records"]
    code = subprocess.run(judge, cwd=ROOT, env=env).returncode
    print(pack(out), flush=True)
    shutil.rmtree(ROOT / BUILD, ignore_errors=True)
    return code


def envelope(text):
    """rch's own JSON result: the last JSON object in `text` that has an `outcome`."""
    decoder, at, found = json.JSONDecoder(), 0, {}
    while (at := text.find("{", at)) >= 0:
        try:
            value, end = decoder.raw_decode(text, at)
        except ValueError:
            at += 1
            continue
        if isinstance(value, dict) and "outcome" in value and "api_version" in value:
            found = value
        at = end
    return found


def job(argv, out, tree, dest, wait_s):
    """Runs `argv` as one job in `tree` and brings its folder `out` back to `dest`. Asks again only when rch says that
    nothing was started. A job keeps its place in rch's queue for hours; a plain compilation loses it after 5 minutes.
    """
    cmd = ["rch", "exec", "--json", "--require-remote", "--job", "--result-dir", out, "--result-dest", str(dest), "--",
           *argv]
    env = {**os.environ, "RCH_BUILD_TIMEOUT_SEC": str(JOB_LIMIT_S), "RCH_TEST_TIMEOUT_SEC": str(JOB_LIMIT_S),
           # rch counts a script as four slots; this one compiles with -j 1, and its tests may use a second.
           "RCH_BUILD_SLOTS": os.environ.get("RCH_BUILD_SLOTS", "2"),
           # A queued job gives up after 6 hours unless told otherwise, and a busy fleet's queue can be longer.
           "RCH_DAEMON_WAIT_RESPONSE_TIMEOUT_SECS": str(min(int(wait_s), 24 * 3600))}
    log, give_up, tries = dest / "rch.log", time.monotonic() + wait_s, 0
    while True:
        tries += 1
        with open(log, "w") as f, subprocess.Popen(cmd, cwd=tree, env=env, stdout=f, stderr=subprocess.STDOUT) as p:
            try:
                code = p.wait()
            except BaseException:
                p.terminate()  # stopping this script withdraws its request, so that no build starts unattended
                raise
        e = envelope(log.read_text(errors="replace"))
        if e.get("outcome") != "refused" or time.monotonic() > give_up:
            return e, code
        if e.get("refusal", {}).get("disposition") == "permanent":
            print(f"refused for good: {e.get('fallback_reason')}", flush=True)
            return e, code
        if tries % 100 == 1:
            print(f"try {tries}: {e.get('fallback_reason') or 'refused'}; asking again every {RETRY_S} s", flush=True)
        time.sleep(RETRY_S)


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout.strip()


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    a.add_argument("--commit", default="HEAD")
    a.add_argument("--only", nargs="*", default=[], metavar="STEP")
    a.add_argument("--keep", action="store_true", help="copy a passing run's gate records to archive/gate-records/")
    a.add_argument("--list", action="store_true", help="print the step names and stop")
    a.add_argument("--wait-hours", type=float, default=24, help="how long to wait for a place and in the queue")
    a.add_argument("--on-worker", metavar="COMMIT", help=argparse.SUPPRESS)
    args = a.parse_args()
    if args.on_worker:
        return on_worker(args.on_worker, args.only)
    if args.list:
        print("\n".join(name for name, _, _ in steps("COMMIT")))
        return 0
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(4))  # unwinds, so the request and the export are cleaned up
    commit = git("rev-parse", "--verify", args.commit + "^{commit}")
    dest = ROOT / "target/head-green" / commit
    if dest.exists():
        # An earlier run of this commit stays readable, and can never be mistaken for this one.
        dest.rename(dest.with_name(f"{commit}.{int(time.time())}"))
    dest.mkdir(parents=True)
    with tempfile.TemporaryDirectory(prefix="fconc-head-green-") as tree:
        tar = subprocess.run(["git", "archive", commit], cwd=ROOT, check=True, capture_output=True).stdout
        subprocess.run(["tar", "-x", "-m", "-C", tree], input=tar, check=True)
        # Seconds, before a job of hours: the test of the README runner, and the bead counts in the READMEs, which a
        # worker cannot check because `.beads/` is never sent to one.
        for check in (["tools/test_readme_examples.py"], ["planning/tools/beads/counts.py", "--check"]):
            if subprocess.run(["python3", "-I", *check], cwd=tree).returncode != 0:
                print(f"NotRun: {' '.join(check)} failed; fix it and commit before sending a job")
                return 8
        argv = ["python3", "-I", "tools/head_green.py", "--on-worker", commit, "--only", *args.only]
        e, code = job(argv, OUT, tree, dest, args.wait_hours * 3600)
    print(f"rch: {e.get('outcome', 'no result')} on {e.get('worker_id')}, exit {code}")
    print(f"logs in {dest.relative_to(ROOT)}")
    run = dest / OUT / "run.json"
    if not run.exists() and unpack((dest / "rch.log").read_text(errors="replace"), dest):
        print("rch copied no results; these are the ones that the job printed")
    if not run.exists():
        print("NotRun: the worker sent no run.json back")
        return 3
    rows = json.loads(run.read_text())["steps"]
    good = [r for r in rows if r["outcome"] == "Ran" and r["exit"] == "0"]
    print(f"{len(good)} of {len(rows)} steps ran and exited 0")
    for r in rows:
        if r not in good:
            print(f"  {r['name']}: " + (r["reason"] if r["outcome"] == "NotRun" else
                                        f"exit {r['exit']}, {r['passed']} passed, {r['failed']} failed"))
    if args.keep:
        judged = dest / OUT / "gate-records/GATE-HEAD-GREEN-01__M0__check-head-green.gaterec.json"
        if not judged.exists() or json.loads(judged.read_text())["verdict"] != {"kind": "Pass"}:
            print("not kept: check-head-green did not pass")
            return 8
        git("merge-base", "--is-ancestor", commit, "main")
        kept = ROOT / "archive/gate-records" / commit
        shutil.copytree(dest / OUT / "gate-records", kept)
        print(f"kept {len(list(kept.iterdir()))} files in {kept.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
