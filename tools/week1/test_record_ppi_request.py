"""Portable GitHub PPI request bundles, including content-addressed inference evidence."""
import importlib.util
from pathlib import Path
import shutil
import tempfile
import unittest

spec = importlib.util.spec_from_file_location("record_ppi_request", Path(__file__).with_name("record_ppi_request.py"))
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
pl = runner.pl
SNAPSHOT = "0a0116c38db2c652148072e13e1cec611216647e76b3e5fe499eefcb277b91a6"
RELEASE = "2026-12-15T13:30:00Z"


class RequestTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.archive = self.root / "forecasts"
        self.archive.mkdir()
        self.request = self.archive / "request.toml"
        self.original = f'target = "2026-11"\nrelease_at = "{RELEASE}"\nsnapshot_sha256 = "{SNAPSHOT}"\n'
        self.now = lambda: pl.instant("2026-12-01T08:00:00Z")

    def test_unbound_request_keeps_original_bytes_and_requires_prior_pin(self):
        committed = self.archive / "rl-con-03.jsonl"
        pl.append(committed, SNAPSHOT, "2026-11", pl.instant(RELEASE), self.now)
        self.request.write_text(self.original + f'prior_tape_sha256 = "{pl.sha(committed.read_bytes())}"\n')
        tape = runner.record_request(self.request, self.root / "staged", self.now)
        self.assertEqual(tape.read_bytes(), committed.read_bytes())
        self.assertFalse((tape.parent / "inference-size").exists())
        committed.write_bytes(committed.read_bytes() + b"\n")
        with self.assertRaisesRegex(ValueError, "pinned SHA-256"):
            runner.record_request(self.request, self.root / "bad", self.now)

    def test_sealed_request_stages_witnessed_receipt_and_replays_its_prior(self):
        clock = lambda: pl.instant("2026-12-02T00:00:00Z")
        self.request.write_text(self.original + 'day1 = true\n')
        tape = runner.record_request(self.request, self.root / "bound", clock)
        rows = pl.read_tape(tape, pl.load_snapshot)
        (_, _), (_, effective) = pl.day1_timeline()
        receipt = effective["size_receipt"]
        self.assertTrue(all(r["registration"]["test_spec"] == effective for r in rows.values()))
        evidence = tape.parent / "inference-size"
        self.assertEqual({p.name for p in evidence.iterdir()}, {receipt["sha256"] + ".json", receipt["script_sha256"] + ".py"})
        for obj in evidence.iterdir():
            self.assertEqual(pl.sha(obj.read_bytes()), obj.stem)
        shutil.copyfile(tape, self.archive / tape.name)
        self.request.write_text(self.request.read_text() + f'prior_tape_sha256 = "{pl.sha(tape.read_bytes())}"\n')
        retry = runner.record_request(self.request, self.root / "retry", clock)
        self.assertEqual(retry.read_bytes(), tape.read_bytes())
        # Explicit pins use the same witnessed bytes, which live in the Day-1 archive layout.
        spec = pl.canonical(effective)
        spec_pin = pl.sha(spec)
        specs = self.archive / "test-specs"
        specs.mkdir()
        (specs / (spec_pin + ".json")).write_bytes(spec)
        text = self.request.read_text().replace('day1 = true\n', '')
        self.request.write_text(text + f'test_spec_sha256 = "{spec_pin}"\nsize_receipt_sha256 = "{receipt["sha256"]}"\n')
        self.assertEqual(runner.record_request(self.request, self.root / "explicit", clock).read_bytes(), tape.read_bytes())
        self.request.write_text(self.request.read_text() + 'day1 = true\n')
        with self.assertRaisesRegex(ValueError, "mutually exclusive"):
            runner.record_request(self.request, self.root / "refused", clock)
        self.assertFalse((self.root / "refused").exists())

    def test_bound_request_stages_only_reachable_evidence_and_replays_prior(self):
        design = {"lane": pl.LANE, "test": "DM-HAC-Bartlett", "test_family": "FixedSingleLook",
                  "sample_unit": "calendar_month", "series": list(pl.SERIES), "analysis_month": 24,
                  "horizon_months": 1, "hac_lag": 3, "alpha": "1/120", "delta_min_sd": "0.3"}
        spec_bytes = pl.canonical({"design": design, "candidate": pl.EMPIRICAL, "baseline": pl.SEASONAL,
                                   "nuisance_reestimation": {"months": [12, 18], "planning_procedure": "Sample covariance"},
                                   "interim_futility": None})
        source = (pl.HERE / "forecast_size.py").read_bytes()
        receipt = pl.binding.replay(source, pl.canonical(design), "1")
        receipt_pin, spec_pin = pl.sha(receipt), pl.sha(spec_bytes)
        evidence = self.archive / "inference-size"
        evidence.mkdir()
        (evidence / (receipt_pin + ".json")).write_bytes(receipt)
        (evidence / "unrelated").write_text("outside this request")
        specs = self.archive / "test-specs"
        specs.mkdir()
        (specs / (spec_pin + ".json")).write_bytes(spec_bytes)
        self.request.write_text(self.original + f'test_spec_sha256 = "{spec_pin}"\n')
        with self.assertRaisesRegex(ValueError, "pinned together"):
            runner.record_request(self.request, self.root / "missing", self.now)
        request = self.request.read_text() + f'size_receipt_sha256 = "{receipt_pin}"\n'
        self.request.write_text(request)
        tape = runner.record_request(self.request, self.root / "bound", self.now)
        self.assertEqual({p.name for p in (tape.parent / "inference-size").iterdir()},
                         {receipt_pin + ".json", pl.sha(source) + ".py"})
        shutil.copyfile(tape, self.archive / tape.name)
        self.request.write_text(request + f'prior_tape_sha256 = "{pl.sha(tape.read_bytes())}"\n')
        # A previously bound tape must already have its original frozen source.
        retry = self.root / "retry"
        retry.mkdir()
        with self.assertRaises(FileNotFoundError):
            runner.record_request(self.request, retry, self.now)
        self.assertEqual(list(retry.iterdir()), [])
        (evidence / (pl.sha(source) + ".py")).write_bytes(source)
        copied = runner.record_request(self.request, retry, self.now)
        self.assertEqual(copied.read_bytes(), tape.read_bytes())
        self.assertEqual(len(pl.read_tape(copied, pl.load_snapshot)), 12)
        (specs / (spec_pin + ".json")).write_bytes(spec_bytes + b" ")
        with self.assertRaisesRegex(ValueError, "pinned SHA-256"):
            runner.record_request(self.request, self.root / "tamper", self.now)


if __name__ == "__main__":
    unittest.main()
