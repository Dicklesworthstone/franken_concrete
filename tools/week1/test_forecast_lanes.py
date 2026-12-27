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
        self.root = Path(tmp.name)
        self.directory = self.root / "archive/forecasts"
        self.directory.mkdir(parents=True)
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
            self.assertTrue(all(lane["day1"] is None for lane in doc["lanes"]))
            versions = next(x["versions"] for x in doc["lanes"] if x["lane"] == "RL-CON-03")
            periods = [target for v in versions for target in v["targets"]]
            self.assertEqual(sum(int(p["registrations"]) for p in periods), expected)
            self.assertEqual(sum(int(p["witnessed_before_cutoff"]) for p in periods), witnessed)
            self.assertTrue(all(v["counted"] == "0" and v["verdict"] is None for v in versions))

    def test_the_terms_come_from_the_newest_forecasts(self):
        """What a lane fixes for everybody is what the project's latest batch used; a second registration adds none."""
        shutil.copy(lanes.ARCHIVE / "rl-con-01-wx.jsonl", self.directory)
        rows = [json.loads(line) for line in self.tape.read_bytes().splitlines()]
        later = json.loads(json.dumps(rows[0]))
        later["registration"] |= {"target_period": "2026-12", "measurand": "another", "posted_release_at": "2027-01-14T13:30:00.000000Z"}
        self.tape.write_bytes(b"".join(lanes.witness.canonical(row) + b"\n" for row in [later, *rows]))
        (found,) = lanes.terms(self.directory)["lanes"]
        self.assertEqual((found["lane"], found["cutoff_rule"], found["measurand"]), ("RL-CON-03", "T-2d", "another"))
        self.assertEqual(found["levels"], ["0.1", "0.5", "0.9"])
        self.assertEqual(found["series"], [rows[0]["registration"]["series"]])
        self.assertEqual(found["releases"], {"2026-11": rows[0]["registration"]["posted_release_at"],
                                             "2026-12": "2027-01-14T13:30:00.000000Z"})
        # Terms that differ inside one batch are no terms.
        self.tape.write_bytes(b"".join(lanes.witness.canonical(row) + b"\n" for row in [
            {"registration": rows[0]["registration"] | {"unit": "tons"}}, *rows]))
        with self.assertRaises(ValueError):
            lanes.terms(self.directory)

    def test_a_recorded_settlement_is_recomputed_before_it_is_listed(self):
        name, archive = "rl-con-07-rmx.jsonl", lanes.ARCHIVE.parent / "first-print"
        for path in (lanes.ARCHIVE / name, lanes.witness.witness_path(lanes.ARCHIVE / name)):
            shutil.copy(path, self.directory / path.name)
        manifest = self.root / "archive/first-print/MANIFEST.jsonl"
        manifest.parent.mkdir()
        shutil.copy(archive / "MANIFEST.jsonl", manifest)
        for source in archive.glob("2026-*/CA-02"):
            shutil.copytree(source, manifest.parent / source.relative_to(archive))
        log = self.directory / "settlements" / name
        log.parent.mkdir()
        october = [line for line in (lanes.ARCHIVE / "settlements" / name).read_bytes().splitlines(keepends=True)
                   if json.loads(line)["target_period"] == "2026-10"]
        log.write_bytes(b"".join(october))

        def ready_mix():
            return next(x["settlements"] for x in lanes.catalog(self.directory)["lanes"] if x["lane"] == "RL-CON-07")
        [got] = ready_mix()
        self.assertEqual((got["target_period"], got["statuses"], got["registered_pairs"], got["open_pairs"]),
                         ("2026-10", {"Resolved": "3"}, "3", "0"))
        self.assertEqual((got["candidate_better"], got["baseline_better"], got["skill_count"]), ("2", "1", "0"))
        # The mean of 0.0945764409079, -0.1897710638569 and 0.0842705125857.
        self.assertEqual(got["mean_difference"], {"numerator": "-36413701211", "denominator": "10000000000000"})
        # What `forecast results` holds everybody's forecasts against: the lane's terms and cutoff with the figures.
        [printed] = lanes.outcomes(self.directory)["publications"]
        registered = json.loads((self.directory / name).read_bytes().splitlines()[0])["registration"]
        self.assertEqual((printed["lane"], printed["period"], printed["cutoff"]),
                         ("RL-CON-07", "2026-10", registered["information_cutoff"]))
        self.assertEqual(printed["terms"]["measurand"], registered["measurand"])
        self.assertEqual(printed["levels"], [{"level": level, "weight": "1"} for level in ("0.1", "0.5", "0.9")])
        self.assertEqual([row["series"].split(":")[1] for row in printed["series"]],
                         ["British Columbia", "Ontario", "Quebec"])
        self.assertEqual(printed["series"][0]["project"], "735674322941/10000000000000")
        (self.directory / "settlements/copy.jsonl").write_bytes(log.read_bytes())
        shutil.copy(self.directory / name, self.directory / "copy.jsonl")
        with self.assertRaisesRegex(ValueError, "settled twice"):
            lanes.outcomes(self.directory)
        for path in ("settlements/copy.jsonl", "copy.jsonl"):
            (self.directory / path).unlink()
        log.write_bytes(b"".join(october[:2]))
        self.assertEqual([x["open_pairs"] for x in ready_mix()], ["1"])
        log.write_bytes(b"".join(october).replace(b'"Resolved"', b'"Missed"'))
        with self.assertRaisesRegex(ValueError, "does not recompute"):
            ready_mix()

    def test_bound_mis_forecasts_keep_the_lane_receipt_and_await_admission(self):
        mis = lanes.witness.reader("RL-CON-01")
        snapshot = "1b3039d2c193495b81f37a4cd70ee47008094a7e524607fcbe14ae0541f79a69"
        for lane in mis.LANES:
            path = self.directory / f"{lane.lower()}.jsonl"
            mis.append(path, lane, snapshot, "2026-11", lambda: mis.instant("2026-12-02T00:00:00Z"), day1=True)
        catalog = lanes.catalog(self.directory)
        for row in (row for row in catalog["lanes"] if row["lane"] in mis.LANES):
            self.assertEqual(len(row["versions"]), 2)
            for version in row["versions"]:
                self.assertEqual(version["test"]["lane"], row["lane"])
                self.assertEqual(version["test"]["size_receipt"]["sha256"], version["size_receipt"])
                self.assertIsNone(version["counted"])
                self.assertIsNone(version["verdict"])

    def test_mis_listing_timing_uses_only_this_archive_and_keeps_token_counts(self):
        source = lanes.ARCHIVE / "rl-con-01.jsonl"
        for path in (source, lanes.witness.witness_path(source)):
            shutil.copy(path, self.directory / path.name)

        def october():
            doc = lanes.catalog(self.directory)
            lane = next(item for item in doc["lanes"] if item["lane"] == "RL-CON-01")
            versions = [target for v in lane["versions"] for target in v["targets"] if target["target_period"] == "2026-10"]
            self.assertEqual(sum(int(target["witnessed_before_cutoff"]) for target in versions), 76)
            return next(row for row in lane["registration_timing"] if row["target_period"] == "2026-10")

        missing = october()
        self.assertIsNone(missing["last_absent_poll"])
        self.assertEqual(missing["timing"], {"AwaitingAbsentPoll": "76"})
        archive = lanes.mis_poll.capture
        original = next(row for row in map(json.loads, archive.MANIFEST.read_bytes().splitlines())
                        if row.get("sha256") == "f803d91bfcc58136a9e7404bd3bd075bc60d9a043a10ea0cbf1367adf7a9c109")
        local = self.root / original["path"]
        local.parent.mkdir(parents=True)
        shutil.copy(archive.ROOT / original["path"], local)
        manifest = self.root / "archive/first-print/MANIFEST.jsonl"
        # A fixture poll of the same listing after the real on-time tokens demonstrates the other decision.
        repeated = {**original, "captured_at": "2026-12-02T00:00:00.000000Z", "captured_unix_us": 1796169600000000}
        manifest.write_text(json.dumps(repeated) + "\n")
        after = october()
        self.assertEqual(after["timing"], {"WitnessedBeforeAbsentPoll": "76"})
        self.assertEqual(after["last_absent_poll"]["sha256"], repeated["sha256"])
        self.assertEqual(after["last_absent_poll"]["captured_at"], repeated["captured_at"])
        local.write_bytes(b"changed listing")
        with self.assertRaisesRegex(ValueError, "USGS listing differs"):
            lanes.catalog(self.directory)

    def stage_day1(self):
        """Copy just the BLS design and its real signed timestamps into this archive."""
        d = lanes.day1_testspec
        shutil.copy(lanes.ARCHIVE / self.tape.name, self.tape)
        receipt = d.RECEIPTS / "RL-CON-03.size.json"
        for path in (receipt, d.HARNESS):
            (self.root / path).parent.mkdir(parents=True)
            shutil.copy(d.ROOT / path, self.root / path)
        tape = self.root / d.TAPE
        rows = [json.loads(line) for line in (d.ROOT / d.TAPE).read_bytes().splitlines()]
        rows = [row for row in rows if row["registration"]["lane"] == "RL-CON-03"]
        tape.write_bytes(b"".join(lanes.witness.canonical(row) + b"\n" for row in rows))
        digests = {row["sha256"] for row in rows}
        records = lanes.witness.witness_path(d.ROOT / d.TAPE).read_bytes().splitlines(keepends=True)
        sidecar = lanes.witness.witness_path(tape)
        sidecar.write_bytes(b"".join(line for line in records if json.loads(line)["registration_sha256"] in digests))
        return tape, sidecar, self.root / receipt

    def test_day1_records_and_amendments_have_independent_clocks(self):
        tape, sidecar, _ = self.stage_day1()
        doc = lanes.catalog(self.directory)
        bls = next(lane for lane in doc["lanes"] if lane["lane"] == "RL-CON-03")
        base, amendment = bls["day1"]["record"], bls["day1"]["amendment"]
        self.assertEqual([base["witness_status"], amendment["witness_status"]], ["Witnessed", "Witnessed"])
        self.assertEqual(amendment["registration"]["amends"], base["sha256"])
        self.assertTrue(base["registration"]["power_shortfall"])
        self.assertEqual(base["registration"]["test_family"], {"FixedSingleLook": {"analysis_month": 24}})
        # Batches registered before the seal carry no test and count 0. Later ones carry this design, and their count
        # stays open until the test resolves.
        unbound = [v for v in bls["versions"] if v["test"] is None]
        bound = [v for v in bls["versions"] if v["test"] is not None]
        self.assertEqual([(v["counted"], v["size_receipt"], [t["target_period"] for t in v["targets"]]) for v in unbound],
                         [("0", None, ["2026-11"])] * 2)
        self.assertEqual(len(bound), 2)
        for v in bound:
            self.assertEqual((v["counted"], v["verdict"]), (None, None))
            self.assertEqual(v["size_receipt"], base["registration"]["size_receipt"]["sha256"])
            self.assertEqual(v["test"]["amends"], base["sha256"])
            self.assertGreaterEqual(min(t["target_period"] for t in v["targets"]), "2026-12")
        # On the sealed prefix alone, the amendment's timestamp is the newest evidence.
        self.tape.write_bytes(self.tape.read_bytes()[:base["registration"]["registrations_tape_bytes"]])
        doc = lanes.catalog(self.directory)
        source = next(i for i in doc["inputs"] if i["tape"] == tape.name)
        self.assertEqual(source["tape_sha256"], hashlib.sha256(tape.read_bytes()).hexdigest())
        self.assertEqual(source["witness_sha256"], hashlib.sha256(sidecar.read_bytes()).hexdigest())
        end = lanes.witness.utc(amendment["t_hi"]) + lanes.witness.GEN_RESOLUTION
        self.assertEqual(int(doc["last_evidence_us"]), int(end.timestamp()) * 1_000_000)

        records = sidecar.read_bytes().splitlines(keepends=True)
        sidecar.write_bytes(b"".join(line for line in records if json.loads(line)["registration_sha256"] == base["sha256"]))
        snapshot = next(l for l in lanes.catalog(self.directory)["lanes"] if l["lane"] == "RL-CON-03")["day1"]
        self.assertEqual(snapshot["record"], base)
        self.assertEqual(snapshot["amendment"]["witness_status"], "Unwitnessed")
        self.assertIsNone(snapshot["amendment"]["t_hi"])
        tape.write_bytes(tape.read_bytes().splitlines(keepends=True)[0])
        snapshot = next(l for l in lanes.catalog(self.directory)["lanes"] if l["lane"] == "RL-CON-03")["day1"]
        self.assertIsNone(snapshot["amendment"])

    def test_day1_uses_only_the_archives_bound_inputs(self):
        tape, sidecar, receipt = self.stage_day1()
        harness = self.root / lanes.day1_testspec.HARNESS
        for path in (self.tape, receipt, harness, sidecar):
            with self.subTest(path=path.name):
                original = path.read_bytes()
                path.write_bytes(b"{}\n")
                with self.assertRaises(ValueError):
                    lanes.catalog(self.directory)
                path.write_bytes(original)
        shutil.copy(tape, self.directory / "second-design.jsonl")
        with self.assertRaisesRegex(ValueError, "unexpected FCST-DAY1-1 tape"):
            lanes.catalog(self.directory)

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
