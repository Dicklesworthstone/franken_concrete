"""PPI observed-vintage audit and operator replay from the pinned public tape."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ppi_observations as obs

TAPE = obs.pl.ROOT / "archive/forecasts/rl-con-03.jsonl"
PIN = "d02e3247a00b9c71d8c4ba32adc512276b51413a88fe4296763bb8dff4b8a472"
RAW = obs.pl.ROOT / "archive/first-print/2026-11-30/BLS-01..08_14/bls_v1_ppi_2024_2026.json"


def november_prefix(directory):
    # Preserve the known November prefix even if the live tape gains more months.
    tape = directory / TAPE.name
    lines = [line for line in TAPE.read_bytes().splitlines(keepends=True)
             if json.loads(line)["registration"]["target_period"] == "2026-11"]
    tape.write_bytes(b"".join(lines))
    hashes = {json.loads(line)["sha256"] for line in lines}
    sidecar = obs.witness.witness_path(tape)
    sidecar.write_bytes(b"".join(line for line in obs.witness.witness_path(TAPE).read_bytes().splitlines(keepends=True)
                                if json.loads(line)["registration_sha256"] in hashes))
    return tape


class ObservationTests(unittest.TestCase):
    def test_archived_batch_through_operator_commands(self):
        with tempfile.TemporaryDirectory() as tmp:
            tape = november_prefix(Path(tmp))
            cmd = [sys.executable, "-I", obs.__file__, str(tape), PIN, "--target", "2026-11"]

            def run(*extra):
                completed = subprocess.run([*cmd, *extra], capture_output=True, text=True)
                self.assertEqual(completed.returncode, 0, completed.stderr)
                return json.loads(completed.stdout)

            report = run()
            self.assertEqual(len(report["registrations"]), 12)
            self.assertEqual({r["witness"] for r in report["registrations"]}, {"Witnessed"})
            source = next(v for v in report["api_vintages"] if v["snapshot_sha256"] == obs.pl.sha(RAW.read_bytes()))
            self.assertEqual({v["status"] for v in source["series"].values()}, {"TargetAbsent"})
            self.assertEqual(report["settled_pairs"], "0")
            panel = run("--replay")
            self.assertEqual(panel["expected_periods"], ["2026-11"])
            self.assertEqual(len(panel["pairs"]), 6)
            self.assertTrue(all(p["resolution"] is None for p in panel["pairs"]))
            with self.assertRaisesRegex(ValueError, "no registration batch"):
                obs.assess(tape, PIN, "2026-10")
            with self.assertRaisesRegex(ValueError, "SHA-256"):
                obs.assess(tape, "a" * 64, "2026-11")

    def test_new_api_vintages_preserve_first_observation_and_do_not_settle(self):
        # Replay the same pinned forecasts against two successive controlled API responses.
        real = json.loads(RAW.read_bytes())
        source = next(r for r in map(json.loads, obs.capture.MANIFEST.read_bytes().splitlines())
                      if r.get("sha256") == obs.pl.sha(RAW.read_bytes()))
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive = root / "archive/first-print"
            archive.mkdir(parents=True)
            manifest = archive / "MANIFEST.jsonl"
            tape = november_prefix(root)
            for s in real["Results"]["series"]:
                s["data"].insert(0, {**s["data"][0], "period": "M11", "value": "400.000"})
            captures = []
            for day, value in ((15, "400.000"), (16, "401.000")):
                real["Results"]["series"][0]["data"][0]["value"] = value
                raw = obs.pl.canonical(real)
                path = archive / str(day) / "bls.json"
                path.parent.mkdir()
                path.write_bytes(raw)
                at = f"2026-12-{day}T15:00:00.000000Z"
                captures.append({**source, "captured_at": at, "captured_unix_us": obs.ppi_panel._micros(at),
                                 "bytes": len(raw), "sha256": obs.pl.sha(raw), "path": str(path.relative_to(root))})
            manifest.write_text("".join(json.dumps(row) + "\n" for row in reversed(captures)))

            with (patch.object(obs.capture, "MANIFEST", manifest),
                  patch.object(obs.verify_capture.capture, "ROOT", root),
                  patch.object(obs.verify_capture.capture, "ARCHIVE", archive)):
                report = obs.assess(tape, PIN, "2026-11")
                self.assertEqual([v["snapshot_sha256"] for v in report["api_vintages"]],
                                 [r["sha256"] for r in captures])
                observed = [v["series"]["WPU1322"] for v in report["api_vintages"]]
                self.assertEqual([v["index"] for v in observed], ["400.000", "401.000"])
                self.assertNotEqual(observed[0]["candidate_loss"], observed[1]["candidate_loss"])
                self.assertEqual({v["previous_index"] for v in observed}, {"356.434"})
                panel = obs.assess(tape, PIN, "2026-11", replay=True)
                self.assertTrue(all(p["resolution"] is None for p in panel["pairs"]))
                (root / captures[0]["path"]).write_bytes(b"{}")
                with self.assertRaisesRegex(ValueError, "FCONC-REF-222"):
                    obs.assess(tape, PIN, "2026-11")

    def test_same_vintage_operands_and_exact_descriptive_losses(self):
        # A controlled forecast grid on the actual October 2026 API snapshot exercises observed rows.
        def registration(series, value):
            return {"target": {"series": series, "period": "2026-10"}, "registration_sha256": series + value,
                    "quantiles": [{"level": "0.5", "weight": "1", "value": value}]}
        pairs = [{"candidate": registration(s, "0"), "baseline": registration(s, "0.01")} for s in obs.pl.SERIES]
        release = obs.pl.instant(obs.pl.RELEASES["2026-10"])
        raw = RAW.read_bytes()
        states = {p["registration_sha256"]: ("Witnessed", None) for pair in pairs for p in pair.values()}

        def analyze(data):
            return obs.observations(data, "2026-10", release, release, pairs, states)
        first = analyze(raw)
        hydraulic = first["WPU1322"]
        self.assertEqual((hydraulic["index"], hydraulic["previous_index"], hydraulic["log_change"]),
                         ("356.434", "356.434", "0"))
        self.assertEqual(hydraulic["candidate_loss"], {"numerator": "0", "denominator": "1"})
        self.assertEqual(hydraulic["baseline_loss"], {"numerator": "1", "denominator": "200"})
        self.assertTrue(hydraulic["preliminary"])
        self.assertEqual(first["WPU1333"]["index"], "394.843")
        revised = json.loads(raw)
        series = next(s for s in revised["Results"]["series"] if s["seriesID"] == "WPU1322")
        # Change only the previous index inside the later snapshot. Never borrow it from the earlier one.
        previous = next(p for p in series["data"] if p["year"] == "2026" and p["period"] == "M09")
        previous["value"] = "178.217"
        updated = analyze(json.dumps(revised))["WPU1322"]
        self.assertEqual(updated["log_change"], "0.69314718056")
        self.assertEqual(updated["status"], "ObservedVintage")
        series["data"].remove(previous)
        self.assertEqual(analyze(json.dumps(revised))["WPU1322"]["status"], "PreviousMonthAbsent")
        with self.assertRaisesRegex(ValueError, "before its registered publication"):
            obs.observations(raw, "2026-10", release, obs.pl.instant("2026-11-01T00:00:00Z"), pairs, states)
        states[pairs[0]["baseline"]["registration_sha256"]] = ("Unwitnessed", None)
        unpaired = analyze(raw)["WPU1322"]
        self.assertEqual((unpaired["candidate_loss"], unpaired["baseline_loss"]), (None, None))


if __name__ == "__main__":
    unittest.main()
