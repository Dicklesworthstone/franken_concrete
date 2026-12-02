import hashlib
import json
import shutil
import tempfile
import unittest
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import forecast_lanes as lanes


class CatalogTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.directory = Path(tmp.name)
        self.tape = self.directory / "rl-con-03.jsonl"
        rows = [json.loads(line) for line in (lanes.ARCHIVE / self.tape.name).read_bytes().splitlines()]
        batch = [row for row in rows if row["registration"]["target_period"] == "2026-11"]
        self.assertEqual(len(batch), 12)
        self.tape.write_bytes(b"".join(lanes.witness.canonical(row) + b"\n" for row in batch))
        self.digests = {row["sha256"] for row in batch}

    def test_witnesses_and_unsealed_skill_are_separate(self):
        bare = lanes.catalog(self.directory)
        sidecar = lanes.witness.witness_path(self.tape)
        records = [json.loads(line) for line in (lanes.ARCHIVE / sidecar.name).read_bytes().splitlines()]
        sidecar.write_bytes(b"".join(lanes.witness.canonical(row) + b"\n" for row in records
                                    if row["registration_sha256"] in self.digests))
        verified = lanes.catalog(self.directory)
        self.assertEqual([lane["lane"] for lane in verified["lanes"]], list(lanes.LANES))
        self.assertEqual(verified["inputs"][0]["tape_sha256"], hashlib.sha256(self.tape.read_bytes()).hexdigest())
        self.assertIsNone(bare["inputs"][0]["witness_sha256"])
        self.assertEqual(verified["inputs"][0]["witness_sha256"], hashlib.sha256(sidecar.read_bytes()).hexdigest())
        expected = len(self.tape.read_text().splitlines())
        for doc, witnessed in [(bare, 0), (verified, expected)]:
            versions = next(x["versions"] for x in doc["lanes"] if x["lane"] == "RL-CON-03")
            periods = [target for v in versions for target in v["targets"]]
            self.assertEqual(sum(int(p["registrations"]) for p in periods), expected)
            self.assertEqual(sum(int(p["witnessed_before_cutoff"]) for p in periods), witnessed)
            self.assertTrue(all(v["counted"] == "0" and v["verdict"] is None for v in versions))

    def test_duplicate_across_tapes_and_orphaned_witness_are_errors(self):
        duplicate = self.directory / "copy.jsonl"
        shutil.copyfile(self.tape, duplicate)
        with self.assertRaisesRegex(ValueError, "duplicate registration"):
            lanes.catalog(self.directory)
        duplicate.unlink()
        (self.directory / "copy.witness.jsonl").touch()
        with self.assertRaisesRegex(ValueError, "no tape"):
            lanes.catalog(self.directory)

    def test_tampered_registration_never_produces_a_catalog(self):
        lines = self.tape.read_bytes().splitlines()
        row = json.loads(lines[0])
        row["registration"]["quantiles"][0]["value"] = "99"
        lines[0] = lanes.witness.canonical(row)
        self.tape.write_bytes(b"\n".join(lines) + b"\n")
        with self.assertRaises(ValueError):
            lanes.catalog(self.directory)

    def test_late_registrations_stay_separate_from_missing_witnesses(self):
        reg = {"basis": "fixture", "target_period": "2026-11", "information_cutoff": "2026-12-13",
               "input_snapshot_sha256": "fixture", "counted": "Unwitnessed"}
        target, = lanes.summarize([(reg, "Witnessed"), (reg, "Unwitnessed"), ({**reg, "counted": "Late"}, "Unwitnessed")])
        self.assertEqual([target[k] for k in ("registrations", "witnessed_before_cutoff", "unwitnessed_on_time", "late")],
                         ["3", "1", "1", "1"])


if __name__ == "__main__":
    unittest.main()
