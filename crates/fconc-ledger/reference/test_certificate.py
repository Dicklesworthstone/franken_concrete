#!/usr/bin/env python3
"""Tests of certificate.py: published hash values, and certificates of answers that the compiled program gave."""
import importlib.util
import json
import pathlib
import re
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
spec = importlib.util.spec_from_file_location("certificate", HERE / "certificate.py")
certificate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(certificate)

CERTIFICATES = ROOT / "fixtures/certificates"


def pattern(length):
    """The input of BLAKE3's published test vectors."""
    return bytes(i % 251 for i in range(length))


class Certificates(unittest.TestCase):
    def test_the_hash_gives_the_known_answers(self):
        text = (ROOT / "crates/fconc-core/tests/blake3_kat.rs").read_text()
        known = [(int(n), h) for n, h in re.findall(r'\((\d+), "([0-9a-f]{64})"\)', text) if int(n) <= 17000]
        self.assertGreater(len(known), 10)
        for length, digest in known:
            self.assertEqual(certificate.blake3(pattern(length)).hex(), digest, length)
        # The derive-key vector of the BLAKE3 authors for one byte.
        context = "BLAKE3 2019-12-27 16:29:52 test vectors context"
        self.assertEqual(certificate.derived(context, pattern(1)).hex(),
                         "b3e2e340a117a499c6cf2398a19ee0d29cca2bb7404c73063382693bf66cb06c")

    def test_control_characters_are_written_as_the_program_writes_them(self):
        self.assertEqual(certificate.canonical("\b\f\n\1\\b\\\f\""), rb'"\u0008\u000c\n\u0001\\b\\\u000c\""')

    def test_a_second_chunk_changes_the_shape_of_the_stored_object(self):
        leaf = certificate.derived("org.frankenconcrete.cas.object.v1", b"\0" + b"abc").hex()
        self.assertEqual(certificate.stored(b"abc"), {"bytes": "3", "root": leaf})
        self.assertEqual(certificate.stored(b"")["bytes"], "0")

    def test_the_registered_certificates_are_whole_and_their_files_are_the_same(self):
        lines = (CERTIFICATES / "registered.jsonl").read_text().splitlines()
        commands = set()
        for line in lines:
            value = json.loads(line)
            self.assertEqual(certificate.canonical(value).decode(), line)
            self.assertIsNone(certificate.wrong(value, folder=ROOT), line)
            commands.add(tuple(value["command"]))
        self.assertGreaterEqual(len(commands), 100)
        self.assertEqual(len(commands), len(lines))

    def test_every_break_is_named(self):
        good = json.loads((CERTIFICATES / "econ_exposures.json").read_text())

        def renewed(**changes):
            body = {**{k: v for k, v in good.items() if k != "certificate"}, **changes}
            return {**body, "certificate": certificate.stored(certificate.canonical(body))["root"]}

        self.assertEqual(renewed(), good)
        self.assertIn("changed after", certificate.wrong({**good, "anchor": "anchored"}, folder=ROOT))
        other = [{**good["inputs"][0], "path": "fixtures/econ/fx_disc_01.json"}]
        self.assertIn("has changed", certificate.wrong(renewed(inputs=other), folder=ROOT))
        self.assertIn("promises", certificate.wrong(renewed(determinism="DeterministicPerIsa"), folder=ROOT))
        portable = certificate.profile("BitwisePortable", "x86_64-unknown-linux-gnu")
        self.assertIn("its profile gives", certificate.wrong(renewed(numeric_profile=portable), folder=ROOT))
        portable["record"]["fma"] = "Allowed"
        self.assertIn("not a registered", certificate.wrong(renewed(numeric_profile=portable), folder=ROOT))
        envelope = {"exit": 0, "data": {"another": "answer"}}
        self.assertIn("another answer", certificate.wrong(good, envelope, ROOT))

    def test_the_command_line_makes_and_checks_a_certificate(self):
        with tempfile.TemporaryDirectory() as folder:
            answer, saved = pathlib.Path(folder, "answer.json"), pathlib.Path(folder, "certificate.json")
            envelope = {"exit": 0, "anchor": {"build": "00" * 32}, "data": {"strength": "4000", "unit": "psi ≥"}}
            answer.write_text(json.dumps(envelope))

            def run(*words):
                return subprocess.run([sys.executable, "-I", str(HERE / "certificate.py"), *words], cwd=ROOT,
                                      capture_output=True, text=True)

            words = ["twin", "bounds", "--input=fixtures/twin/district_bounds.json"]
            made = run("make", str(answer), "x86_64-unknown-linux-gnu", "--", *words)
            self.assertEqual(made.returncode, 0, made.stderr)
            value = json.loads(made.stdout)
            self.assertEqual((value["command"], value["determinism"]), (words, "BitwisePortable"))
            self.assertEqual(value["inputs"][0]["path"], "fixtures/twin/district_bounds.json")
            # The saved answer of `fconc certify` holds the certificate as its data.
            saved.write_text(json.dumps({"verb": "certify", "data": value}))
            self.assertEqual(run("check", str(saved), "--answer", str(answer)).returncode, 0)
            answer.write_text(json.dumps({**envelope, "exit": 4}))
            self.assertEqual(run("check", str(saved), "--answer", str(answer)).returncode, 8)


if __name__ == "__main__":
    unittest.main()
