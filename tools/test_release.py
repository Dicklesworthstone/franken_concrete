#!/usr/bin/env python3
"""The two receipts of `tools/release.py`, and its rehearsal where `dsr` is installed: python3 -I tools/test_release.py"""
import copy
import importlib.util
import json
import pathlib
import shutil
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("release", ROOT / "tools/release.py")
release = importlib.util.module_from_spec(spec)
spec.loader.exec_module(release)
blake3 = release.CERTIFICATE.blake3

COMMIT = "0123456789abcdef0123456789abcdef01234567"
LINUX = {"channel": "Stable", "version": "1.95.0", "target": "x86_64-unknown-linux-gnu"}
ATLAS = 'current_milestone = "M1"\n'
GATES = "".join(f'[[gate]]\nid = "{gate}"\nleg = "{leg}"\nfrom = "{begin}"\n{end}commands = {json.dumps(commands)}\n' for
                gate, leg, begin, end, commands in (
                    ("GATE-A-01", "M0", "M0", 'until = "M0"\n', ["check-old"]),
                    ("GATE-A-01", "M1", "M1", "", ["check-a"]),
                    ("GATE-B-01", "M0", "M0", "", ["check-b", "check-closure"]),
                    ("GATE-C-01", "M2", "M2", "", ["check-later"])))
CLOSURE = b"[[package]]\n"


def record(gate, leg):
    log = f"{gate} {leg}\n".encode()
    inputs = [{"name": "commit", "blake3": blake3(COMMIT.encode()).hex()},
              {"name": "repo:registries/closure.toml", "blake3": blake3(CLOSURE).hex()}]
    return {"gate": gate, "leg": leg, "verdict": {"kind": "Pass"}, "inputs": inputs, "toolchain": LINUX,
            "run_log": {"blake3": blake3(log).hex()}}, log


class Receipts(unittest.TestCase):
    def setUp(self):
        held = tempfile.TemporaryDirectory()
        self.addCleanup(held.cleanup)
        self.folder = pathlib.Path(held.name)
        (self.folder / "gate-records").mkdir()
        (self.folder / "run.json").write_text(json.dumps({"commit": COMMIT, "steps": []}))
        self.write("GATE-A-01", "M1", "check-a")
        self.write("GATE-B-01", "M0", "check-b")
        self.write("GATE-B-01", "M0", "check-closure")

    def write(self, gate, leg, command, change=None, log=None):
        value, text = record(gate, leg)
        if change:
            change(value)
        stem = self.folder / "gate-records" / f"{gate}__{leg}__{command}"
        pathlib.Path(f"{stem}.gaterec.json").write_text(json.dumps(value))
        pathlib.Path(f"{stem}.runlog.jsonl").write_bytes(log or text)

    def ask(self):
        return release.qualification(self.folder, ATLAS, GATES)

    def test_a_run_in_which_every_gate_in_force_passed_qualifies(self):
        receipt, missing = self.ask()
        self.assertEqual(missing, [])
        self.assertEqual(receipt["passed_gates"], ["GATE-A-01", "GATE-B-01"])
        self.assertEqual((receipt["source_commit"], receipt["closure_digest"]), (COMMIT, blake3(CLOSURE).hex()))
        # The fields that fconc-verify reads, in its order.
        self.assertEqual(list(receipt), ["source_commit", "toolchain_hash", "closure_digest", "numeric_profile_digest",
                                         "passed_gates", "runner", "authors"])

    def test_each_gap_is_named_and_there_is_no_receipt(self):
        def fail(value):
            value["verdict"]["kind"] = "Fail"

        def other_commit(value):
            value["inputs"][0]["blake3"] = blake3(b"another").hex()

        def nightly(value):
            value["toolchain"] = {**LINUX, "channel": "Nightly"}

        for change, log, words in ((fail, None, "check-b ended Fail"), (other_commit, None, "of another commit"),
                                   (nightly, None, "name 2 toolchains"), (None, b"other", "another run log"),
                                   (lambda value: value.update(gate="GATE-Z-01"), None, "the record of GATE-Z-01")):
            self.write("GATE-B-01", "M0", "check-b", change, log)
            receipt, missing = self.ask()
            self.assertIsNone(receipt)
            self.assertEqual(len(missing), 1, missing)
            self.assertIn(words, missing[0])
        (self.folder / "gate-records/GATE-B-01__M0__check-b.gaterec.json").unlink()
        self.assertEqual(self.ask(), (None, ["GATE-B-01: check-b has no record"]))

    def test_a_built_file_is_bound_to_the_qualified_commit_and_machine_type(self):
        told = "rustc 1.95.0 (abc 2026-04-14)\nbinary: rustc\ncommit-date: 2026-04-14\nhost: {}\nrelease: {}\n"
        linux = release.toolchain_of(told.format("x86_64-unknown-linux-gnu", "1.95.0"), None)
        self.assertEqual(linux, LINUX)
        mac = release.toolchain_of(told.format("x86_64-unknown-linux-gnu", "1.95.0"), "aarch64-apple-darwin")
        nightly = release.toolchain_of(told.format("x86_64-unknown-linux-gnu", "1.97.0-nightly"), None)
        self.assertEqual((nightly["channel"], nightly["version"]), ("Nightly", "2026-04-14"))

        qualified, _ = self.ask()
        shared = ("source_commit", "toolchain_hash", "closure_digest", "numeric_profile_digest")
        differs = lambda toolchain, commit=COMMIT, closure=CLOSURE: [
            key for key in shared
            if release.release_receipt(b"abc", commit, toolchain, closure)[key] != qualified[key]]
        self.assertEqual(differs(linux), [])
        self.assertEqual(differs(mac), ["toolchain_hash", "numeric_profile_digest"])
        self.assertEqual(differs(nightly), ["toolchain_hash", "numeric_profile_digest"])
        self.assertEqual(differs(linux, commit="f" * 40), ["source_commit"])
        self.assertEqual(differs(linux, closure=b"more"), ["closure_digest"])
        # FIPS 180-2's digest of "abc".
        self.assertEqual(release.release_receipt(b"abc", COMMIT, linux, CLOSURE)["artifact_sha256"],
                         "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")

    def test_the_registry_of_this_checkout_is_read_as_the_verifier_reads_it(self):
        atlas, gates = ((ROOT / f"registries/{name}.toml").read_text() for name in ("atlas", "gates"))
        found = release.in_force(atlas, gates)
        self.assertGreater(len(found), 50)
        self.assertIn("GATE-HEAD-GREEN-01", found)


class Description(unittest.TestCase):
    """`release/dsr/` against the rest of the repository; no `dsr` needed."""

    def test_every_binary_and_target_is_the_repositorys(self):
        plan = json.loads((ROOT / "release/dsr/plan.json").read_text())
        targets = {one["target_triple"] for one in plan["targets"]}
        closure = release.tomllib.loads((ROOT / "registries/closure.toml").read_text())
        self.assertEqual(targets, set(closure["targets"]))
        cargo = release.tomllib.loads((ROOT / "Cargo.toml").read_text())
        self.assertEqual(plan["version"], "v" + cargo["workspace"]["package"]["version"])
        for binary in plan["binaries"]:
            for target in plan["targets"]:
                self.assertIn(f"--bin {binary}", target["build_cmd"])
        for name in plan["include_files"]:
            self.assertTrue((ROOT / name).is_file(), name)

    def test_the_required_checks_run_every_gate_and_then_ask_for_each_record(self):
        text = (ROOT / "release/dsr/repos.yaml").read_text()
        _, after = text.split("    required_checks:\n")
        checks = [line.strip()[2:] for line in after.splitlines() if line.strip().startswith("- ")]
        self.assertEqual([check.split()[2:4] for check in checks],
                         [["tools/head_green.py", "--commit"], ["tools/release.py", "qualify"]])
        self.assertNotIn("checks:\n", after)

    def test_a_dry_run_that_differs_is_seen(self):
        recipe = {"target_triples": {"linux/amd64": "x86_64-unknown-linux-gnu"}, "env": {"A": "1"},
                  "cross_compile": {"linux/amd64": {"build_cmd": "cargo build", "env": {"B": "2"}}},
                  "artifact_naming": "fconc-v${version}-${target_triple}", "archive_format": {"linux": "tar.gz"},
                  "workspace_binaries": ["fconc"], "include_files": ["README.md"]}
        details = {"repo": "r", "tool": "fconc", "version": "v0.0.1", "build_purpose": "release", "publishable": True,
                   "mode": "dry_run", "output_dir": "/here", "targets": [
                       {"platform": "linux/amd64", "host": "a-machine", "method": "native", "status": "skipped"}]}
        plan = release.planned(details, recipe)
        self.assertEqual(plan["targets"][0]["archive"], "fconc-v0.0.1-x86_64-unknown-linux-gnu.tar.gz")
        self.assertEqual(plan["targets"][0]["env"], {"A": "1", "B": "2"})
        self.assertNotIn("a-machine", json.dumps(plan))
        changed = copy.deepcopy(recipe)
        changed["cross_compile"]["linux/amd64"]["build_cmd"] = "cargo build --features more"
        self.assertNotEqual(release.planned(details, changed), plan)
        self.assertNotEqual(release.planned({**details, "publishable": False}, recipe), plan)


def has_commits():
    """An export for a worker can have an empty .git folder."""
    return subprocess.run(["git", "rev-parse", "HEAD"], cwd=release.ROOT, capture_output=True).returncode == 0


@unittest.skipUnless(shutil.which("dsr") and shutil.which("yq") and has_commits(),
                     "dsr or yq is not installed here, or this is an export without its commits")
class Rehearsal(unittest.TestCase):
    def test_dsr_agrees_with_the_description_and_refuses_the_planted_contradictions(self):
        commit = release.git("rev-parse", "HEAD").decode().strip()
        if not release.git("ls-tree", "-r", "--name-only", commit, "release/dsr"):
            self.skipTest("HEAD has no release description yet")
        steps = list(release.plan(commit))
        self.assertEqual(len(steps), 6)
        self.assertEqual([what for what, right, _ in steps if not right], [])


if __name__ == "__main__":
    unittest.main()
