"""Settlement of every registered lane: hand-computed months, planted faults, and no row lost.

The expected outcomes below were computed with `bc -l` from the two printed cells named beside each, not with settle.py.
"""
import io
import json
from pathlib import Path
import re
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import settle as S
from test_ppi_edition import BOOK, CLOCK, NOTICE, workbook

pl = S.pl
FIRST = pl.ROOT / "archive/first-print"
MIS = FIRST / "2026-11-30/USGS-14/mis-202608-cemen.xlsx"
LISTING = FIRST / "2026-11-30/USGS-14/landing.html"
C30_SEPT = FIRST / "2026-11-30/CEN-08/release.xlsx"
C30_OCT = next(FIRST.glob("2026-12-01/CEN-08/*/release.xlsx"))
RMX_OCT = next(FIRST.glob("2026-12-22/CA-02/*/statcan_CA-02_latest36.json"))
HOURS = next(FIRST.glob("**/cement_mill_hours.psv"))
NOW = pl.instant("2026-12-22T19:30:00Z")


def replace_number(raw, old, new):
    """The workbook with every cell that holds the number `old` changed to `new`."""
    old, new, hits, out = f"<v>{old}</v>".encode(), f"<v>{new}</v>".encode(), 0, io.BytesIO()
    with zipfile.ZipFile(io.BytesIO(raw)) as z, zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as changed:
        for info in z.infolist():
            data = z.read(info)
            hits += data.count(old)
            changed.writestr(info.filename, data.replace(old, new))
    assert hits, "the planted cell is not in the workbook"
    return out.getvalue()


class Case(unittest.TestCase):
    """An empty archive that a test fills with real files, some of them changed."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.archive = self.root / "archive/first-print"
        self.forecasts = self.root / "archive/forecasts"
        self.archive.mkdir(parents=True)
        self.forecasts.mkdir()
        self.manifest = self.archive / "MANIFEST.jsonl"
        self.manifest.touch()

    def capture(self, source, lane, name, raw, at, modified=None, **more):
        digest = pl.sha(raw)
        path = self.archive / digest / name
        path.parent.mkdir(exist_ok=True)
        path.write_bytes(raw)
        at = pl.stamp(pl.instant(at))
        row = {"schema": S.capture.SCHEMA, "source_id": source, "lane": lane, "store": "repo", "sha256": digest,
               "path": str(path.relative_to(self.root)), "bytes": len(raw), "fetch_outcome": "Records",
               "captured_at": at, "captured_unix_us": S.ppi_panel._micros(at), "last_modified": modified, **more}
        with self.manifest.open("a") as out:
            out.write(json.dumps(row) + "\n")

    def batch(self, lane, target, series, cut, release=None):
        """One controlled pair per series: the candidate says -0.1 to 0.1 around 0, the baseline says no change."""
        rows, states = {}, {}
        for name in series:
            for protocol, values in zip(S.PROTOCOLS[lane], (("-0.1", "0", "0.1"), ("0", "0", "0"))):
                p = {"lane": lane, "target_period": target, "series": name, "learning_protocol": protocol,
                     "forecaster": "test", "build_sha256": "a" * 64, "measurand": "m", "unit": "1", "basis": "b",
                     "resolution": "r", "input_snapshot_sha256": "b" * 64, "information_cutoff": cut,
                     "recorded_at": "2026-09-01T00:00:00.000000Z", "input_captured_at": "2026-08-01T00:00:00.000000Z",
                     "posted_release_at": release,
                     "quantiles": [{"level": q, "value": v, "weight": "1"} for q, v in zip(pl.LEVELS, values)]}
                digest = pl.sha(pl.canonical(p))
                rows[digest], states[digest] = {"registration": p, "sha256": digest}, ("Witnessed", None)
        return rows, states

    def settle(self, tape, target, batch):
        rows, _ = S.settle(tape, target, NOW, root=self.root, manifest=self.manifest, forecasts=self.forecasts,
                           rows=batch[0], states=batch[1])
        return {r["series"]: r for r in rows}

    def states(self, *args):
        return {name: r["status"] for name, r in self.settle(*args).items()}


class Archive(unittest.TestCase):
    """The committed tapes against the committed captures."""

    def test_the_october_ready_mix_batch_settles_to_the_hand_computed_values(self):
        rows, panel = S.settle("rl-con-07-rmx", "2026-10", NOW)
        self.assertEqual({r["series"]: (r["status"], r["printed"]["target"], r["printed"]["base"], r["outcome"])
                          for r in rows}, {
            "RMX sales:British Columbia": ("Resolved", ["61193.0"], ["65066.0"], "-0.061369335465"),
            "RMX sales:Ontario": ("Resolved", ["225967.0"], ["179267.0"], "0.231512656319"),
            "RMX sales:Quebec": ("Resolved", ["198422.0"], ["183257.0"], "0.079506536581"),
        })
        first = rows[0]
        # y = -0.061369335465. Candidate: 0.1(y+0.211282057666) + 0.5(y+0.154869367056) + 0.1(0.05689210732-y).
        self.assertEqual(S.fraction(first["candidate_score"]), S.Fraction("0.0735674322941"))
        # Baseline, a point mass: (0.1 + 0.5 + 0.9)(y+0.173465250933).
        self.assertEqual(S.fraction(first["baseline_score"]), S.Fraction("0.168143873202"))
        self.assertEqual(S.fraction(first["difference"]), S.Fraction("0.0945764409079"))
        self.assertEqual((first["published_at"], first["captured_at"][:10]), ("2026-12-14T13:30:00.000000Z", "2026-12-22"))
        self.assertEqual([p["resolution"]["outcome"] for p in panel["pairs"]], [r["outcome"] for r in rows])

    def test_the_replay_fixture_is_that_batch(self):
        _, panel = S.settle("rl-con-07-rmx", "2026-10", NOW)
        self.assertEqual(json.loads((pl.ROOT / "fixtures/forecast/ready_mix_2026_10.json").read_bytes()), panel)

    def test_evidence_after_the_clock_is_ignored(self):
        rows, panel = S.settle("rl-con-07-rmx", "2026-10", pl.instant("2026-12-22T15:50:35Z"))
        self.assertEqual({r["status"] for r in rows}, {"PendingOriginalRelease"})
        self.assertEqual([p["resolution"] for p in panel["pairs"]], [None] * 3)

    def test_the_november_price_batch_nobody_captured_is_missed(self):
        rows, _ = S.settle("rl-con-03", "2026-11", NOW)
        self.assertEqual([r["status"] for r in rows], ["Missed"] * 6)
        before, _ = S.settle("rl-con-03", "2026-11", pl.instant("2026-12-22T16:00:00Z"))
        self.assertEqual({r["status"] for r in before}, {"PendingOriginalRelease"})

    def test_no_registration_vanishes_from_any_tape(self):
        for tape in sorted(S.FORECASTS.glob("rl-con-*.jsonl")):
            if tape.name.endswith(".witness.jsonl"):
                continue
            rows = S.witness.tape_rows(tape)
            states = S.witness.status(tape, rows=rows)
            hashes = []
            for target in sorted({r["registration"]["target_period"] for r in rows.values()}):
                settled, _ = S.settle(tape.stem, target, NOW, rows=rows, states=states)
                hashes += [r[k] for r in settled for k in ("candidate_sha256", "baseline_sha256")]
            self.assertEqual(sorted(hashes), sorted(r["sha256"] for r in rows.values()), tape.name)

    def test_every_recorded_settlement_recomputes(self):
        for log in sorted((S.FORECASTS / "settlements").glob("*.jsonl")):
            self.assertGreater(S.verify(log.stem), 0, log.name)


class Usgs(Case):
    CUT = "2026-10-15T00:00:00.000000Z"
    SERIES = ("T1a:Illinois", "T4:Florida", "T4:Puerto Rico", "T1a:Atlantis")

    def listing(self, at="2026-11-01T00:00:00Z"):
        """The archived listing page with its August links taken out: a page that lacked the report."""
        page = re.sub(rb'<a href="[^"]*mis-202608-cemen[^"]*">.*?</a>', b"", LISTING.read_bytes(), flags=re.S)
        self.assertEqual(S.mis_poll.latest_period(page), "2026-07")
        name = str(LISTING.relative_to(pl.ROOT))
        source = next(r for r in S.msha.manifest_rows(pl.MANIFEST) if r.get("path") == name)
        same = {k: source[k] for k in ("url", "final_url", "method", "http_status", "request_sha256")}
        self.capture("USGS-14", "RL-CON-01/02", "landing.html", page, at, **same)

    def report(self, raw=None, at="2026-11-30T00:00:00Z"):
        self.capture("USGS-14", "RL-CON-01/02", "mis.xlsx", raw or MIS.read_bytes(), at)

    def test_the_text_reader_agrees_with_the_forecaster_on_every_cell(self):
        book, cells = S.mis.sheets(MIS.read_bytes()), 0
        for prefix in ("T1A", "T2A", "T2B", "T4"):
            _, numbers = S.mis.table(book, prefix)
            texts = S.mis_pages.texts(book, prefix)
            self.assertEqual({k: {t: S.mis._value(x) for t, x in v.items()} for k, v in texts.items()}, numbers)
            cells += sum(map(len, texts.values()))
        self.assertEqual(cells, 3140)

    def test_a_january_report_holds_two_years_on_a_page(self):
        # USGS's own files, with the numbers under "January" of each year in the raw sheets. In 2025 the new January
        # follows December, and Table 4 prints no year for it.
        for month, origin, destination in (
                ("2026-01", {"T1a:Illinois": (["58609"], ["64582"]), "T4:Illinois": (["108090.15458626"], ["62869"])},
                 (["2103", "110997.682"], ["1551", "109149"])),
                ("2025-01", {"T1a:Illinois": (["64582"], ["53536"]), "T4:Illinois": (["62868.809666740002"], ["103340"])},
                 (["1551.2859054", "109149"], ["11617", "91857"]))):
            raw = (pl.ROOT / f"fixtures/usgs/mis-{month.replace('-', '')}-cemen.xlsx").read_bytes()
            self.assertEqual({S.mis_pages.newest(raw, lane) for lane in S.mis.LANES}, {pl.month(month)})
            self.assertEqual(S.read_mis(raw, "RL-CON-01", month, list(origin)), origin)
            self.assertEqual(S.read_mis(raw, "RL-CON-02", month, ["T2a+T2b:Alabama"]), {"T2a+T2b:Alabama": destination})

    def test_a_number_typed_as_a_text_is_a_number(self):
        amount, number = S.mis_pages.amount, S.mis_pages.number
        self.assertEqual([amount(t) for t in ("568,832", "7,289,642", "568832", "0", "--")], [568832, 7289642, 568832, 0, 0])
        self.assertEqual([amount(t) for t in ("41,68,069", "568,83", ",568", "W", "", None)], [None] * 6)
        self.assertEqual([number(t) for t in ("568,832", "0", "--", "W")], [568832, None, None, None])

    def test_a_month_settles_to_the_hand_computed_values(self):
        self.listing()
        self.report()
        got = self.settle("rl-con-01", "2026-08", self.batch("RL-CON-01", "2026-08", self.SERIES, self.CUT))
        self.assertEqual(got["T1a:Illinois"]["outcome"], "-0.04781555247")  # ln(130714/137116)
        self.assertEqual(got["T4:Florida"]["outcome"], "0.207842660657")  # ln(498377/404849)
        self.assertEqual(got["T1a:Illinois"]["published_at"], "2026-11-01T00:00:00.000000Z")
        self.assertEqual((got["T4:Puerto Rico"]["status"], got["T4:Puerto Rico"]["printed"]),
                         ("ValueUnavailable", {"target": ["W"], "base": ["W"]}))
        self.assertEqual(got["T1a:Atlantis"]["status"], "SeriesAbsent")
        name = "T2a+T2b:Alabama"
        both = self.settle("rl-con-02", "2026-08", self.batch("RL-CON-02", "2026-08", (name,), self.CUT))[name]
        self.assertEqual(both["printed"], {"target": ["5854", "128127"], "base": ["2105", "135804"]})
        self.assertEqual(both["outcome"], "-0.028896048501")  # ln(133981/137909)

    def test_a_part_that_is_zero_does_not_hide_the_sum(self):
        """Hawaii ships no blended cement and D.C. no portland cement. Both are registered every month."""
        self.listing()
        self.report()
        names = ("T2a+T2b:District of Columbia", "T2a+T2b:Hawaii")
        got = self.settle("rl-con-02", "2026-08", self.batch("RL-CON-02", "2026-08", names, self.CUT))
        self.assertEqual([(got[n]["printed"], got[n]["outcome"]) for n in names], [
            ({"target": ["0", "6968"], "base": ["0", "4514"]}, "0.434144561155"),  # ln(6968/4514)
            ({"target": ["24469", "0"], "base": ["27677", "0"]}, "-0.12319473312")])  # ln(24469/27677)
        self.assertEqual([S.total(c) for c in (["0", "0"], ["--", "5"], ["W", "5"])], [None, 5, None])

    def test_both_registrations_find_a_district_under_either_name(self):
        """The report prints "Indiana and Ohio"; the archive, and RL-CON-01-WX, write "Indiana, Ohio"."""
        self.listing()
        self.report()
        got = [self.settle(tape, "2026-08", self.batch(lane, "2026-08", (name,), self.CUT))[name] for tape, lane, name in (
            ("rl-con-01", "RL-CON-01", "T1a:Indiana and Ohio"), ("rl-con-01-wx", "RL-CON-01-WX", "T1a:Indiana, Ohio"))]
        self.assertEqual(got[0]["status"], "Resolved")
        self.assertEqual((got[0]["printed"], got[0]["outcome"]), (got[1]["printed"], got[1]["outcome"]))

    def test_without_a_listing_that_lacked_the_report_nothing_is_scored(self):
        self.report()
        case = ("rl-con-01", "2026-08", self.batch("RL-CON-01", "2026-08", self.SERIES[:1], self.CUT))
        self.assertEqual(self.states(*case), {"T1a:Illinois": "AbsenceAtCutoffNotShown"})
        self.listing("2026-10-14T23:59:59Z")  # one second before the cutoff says nothing about the cutoff
        self.assertEqual(self.states(*case), {"T1a:Illinois": "AbsenceAtCutoffNotShown"})
        self.listing("2026-10-15T00:00:00Z")
        self.assertEqual(self.states(*case), {"T1a:Illinois": "Resolved"})

    def test_a_changed_cell_conflicts_for_its_own_series_only(self):
        self.listing()
        self.report()
        self.report(replace_number(MIS.read_bytes(), "130714", "130715"), "2026-12-06T00:00:00Z")
        batch = self.batch("RL-CON-01", "2026-08", self.SERIES[:2], self.CUT)
        self.assertEqual(self.states("rl-con-01", "2026-08", batch),
                         {"T1a:Illinois": "ConflictingEditionVersions", "T4:Florida": "Resolved"})

    def test_a_later_report_does_not_settle_the_month(self):
        self.report()
        batch = self.batch("RL-CON-01", "2026-07", self.SERIES[:1], self.CUT)
        self.assertEqual(self.states("rl-con-01", "2026-07", batch), {"T1a:Illinois": "RetrospectiveEdition"})


class Census(Case):
    RELEASE, CUT = "2026-11-02T15:00:00.000000Z", "2026-10-31T15:00:00.000000Z"
    PUBLIC, HOMES = "C30:Public", "C30:Residential"

    def september(self):
        return "rl-con-04", "2026-09", self.batch("RL-CON-04", "2026-09", (self.PUBLIC, self.HOMES), self.CUT, self.RELEASE)

    def release(self, raw, at):
        self.capture("CEN-08", "RL-CON-04", "release.xlsx", raw, at)

    def test_a_month_settles_from_its_own_release_and_not_from_the_revision(self):
        # The October release revised September's residential figure from 861,192 to 851,307.
        self.release(C30_OCT.read_bytes(), "2026-12-01T16:00:00Z")
        self.assertEqual(set(self.states(*self.september()).values()), {"RetrospectiveEdition"})
        self.release(C30_SEPT.read_bytes(), "2026-11-30T00:00:00Z")
        got = self.settle(*self.september())
        self.assertEqual(got[self.HOMES]["printed"], {"target": ["861192"], "base": ["910188"]})
        self.assertEqual(got[self.HOMES]["outcome"], "-0.055333695497")
        self.assertEqual(got[self.PUBLIC]["outcome"], "-0.000535686711")  # ln(546815/547108)

    def test_a_changed_file_and_an_early_file_are_named(self):
        self.release(C30_SEPT.read_bytes(), "2026-11-02T15:00:01Z")
        self.release(replace_number(C30_SEPT.read_bytes(), "861192", "861193"), "2026-11-03T15:00:00Z")
        self.assertEqual(self.states(*self.september()),
                         {self.HOMES: "ConflictingEditionVersions", self.PUBLIC: "Resolved"})
        self.release(C30_SEPT.read_bytes(), "2026-11-02T14:59:59Z")
        with self.assertRaisesRegex(ValueError, "before its posted release"):
            self.settle(*self.september())


class StatCan(Case):
    RELEASE, CUT = "2026-12-14T13:30:00.000000Z", "2026-12-12T13:30:00.000000Z"
    ONTARIO = "RMX sales:Ontario"

    def ontario(self, **change):
        """Settle against the archived release, with one of Ontario's October 2026 fields changed."""
        doc = json.loads(RMX_OCT.read_bytes())
        points = next(i["object"]["vectorDataPoint"] for i in doc if i["object"]["vectorId"] == 805891)
        next(p for p in points if p["refPer"] == "2026-10-01").update(change)
        self.manifest.write_text("")
        self.capture("CA-02", "RL-CON-07", "statcan.json", json.dumps(doc).encode(), "2026-12-14T14:00:00Z")
        batch = self.batch("RL-CON-07", "2026-10", (self.ONTARIO,), self.CUT, self.RELEASE)
        row = self.settle("rl-con-07-rmx", "2026-10", batch)[self.ONTARIO]
        return row["status"], row["outcome"]

    def test_only_a_printed_first_release_settles(self):
        self.assertEqual(self.ontario(), ("Resolved", "0.231512656319"))  # ln(225967/179267)
        self.assertEqual(self.ontario(releaseTime="2027-01-15T08:30"), ("RetrospectiveEdition", None))
        for hidden in ({"value": None, "securityLevelCode": 1}, {"statusCode": 8}, {"value": 0}):
            with self.subTest(hidden):
                self.assertEqual(self.ontario(**hidden), ("ValueUnavailable", None))
        with self.assertRaisesRegex(ValueError, "before its posted release"):
            self.ontario(releaseTime="2026-12-14T08:29")


class Msha(Case):
    CUT = "2026-10-15T00:00:00.000000Z"
    PLANT, OTHER = "MSHA mill hours:0100016", "MSHA mill hours:9999999"
    LINE = b'|2026|3|2026|4|102|60390|0|"M"'

    def hours(self, count, at, modified="Fri, 16 Oct 2026 13:00:00 GMT"):
        """The archived hours, with the Demopolis plant's third quarter of 2026 set to `count`."""
        raw, out = HOURS.read_bytes(), io.BytesIO()
        self.assertEqual(raw.count(self.LINE), 1)
        with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
            z.writestr("MinesProdQuarterly.txt", raw.replace(self.LINE, self.LINE.replace(b"60390", count)))
        self.capture("MSHA-02", "RL-CON-08", "MinesProdQuarterly.zip", out.getvalue(), at, modified)

    def rows(self, *series):
        return self.settle("rl-con-08", "2026-Q3", self.batch("RL-CON-08", "2026-Q3", series, self.CUT))

    def test_the_first_file_after_the_cutoff_settles_and_a_later_one_changes_nothing(self):
        self.hours(b"50000", "2026-10-14T23:59:59Z")
        self.assertEqual(self.rows(self.PLANT)[self.PLANT]["status"], "PendingOriginalRelease")
        self.hours(b"60390", "2026-10-20T00:00:00Z")
        self.hours(b"70000", "2026-11-20T00:00:00Z")
        got = self.rows(self.PLANT, self.OTHER)
        self.assertEqual((got[self.PLANT]["status"], got[self.PLANT]["outcome"]), ("Resolved", "-0.004263130434"))  # ln(60390/60648)
        self.assertEqual(got[self.OTHER]["status"], "PendingOriginalRelease")  # that operator has not filed

    def test_a_file_dated_before_the_cutoff_and_an_idle_quarter_are_named(self):
        self.hours(b"60390", "2026-10-15T01:00:00Z", "Fri, 09 Oct 2026 13:00:00 GMT")
        self.assertEqual(self.rows(self.PLANT)[self.PLANT]["status"], "AbsenceAtCutoffNotShown")
        self.manifest.write_text("")
        self.hours(b"0", "2026-10-20T00:00:00Z")
        got = self.rows(self.PLANT)[self.PLANT]
        self.assertEqual((got["status"], got["printed"]["target"]), ("ValueUnavailable", ["0"]))


class Prices(Case):
    """The real November registrations against a controlled edition, under the PPI module's own edition rules."""

    def setUp(self):
        super().setUp()
        for module in (S.ppi.capture, S.ppi.verify_capture.capture):
            for name, value in (("ROOT", self.root), ("ARCHIVE", self.archive), ("MANIFEST", self.manifest)):
                change = patch.object(module, name, value)
                change.start()
                self.addCleanup(change.stop)
        tape = S.FORECASTS / "rl-con-03.jsonl"
        rows = S.witness.tape_rows(tape)
        self.real = rows, S.witness.status(tape, rows=rows)

    def get(self, url, raw, modified="Tue, 15 Dec 2026 14:10:00 GMT", at=CLOCK):
        self.capture(S.ppi.SOURCE, "RL-CON-03", url.rsplit("/", 1)[1], raw, at, modified, url=url, final_url=url,
                     method="GET", http_status=200, request_sha256=None)

    def notice(self):
        self.get(NOTICE, b"<PRE>Transmission of material in this release is embargoed until USDL 26-7\n"
                 b"8:30 a.m. (ET) Tuesday, December 15, 2026\nPRODUCER PRICE INDEXES - NOVEMBER 2026</PRE>")

    def test_the_batch_settles_as_ppi_observations_settles_it(self):
        self.get(BOOK, workbook(missing="WPU1335"))
        self.assertEqual(set(self.states("rl-con-03", "2026-11", self.real).values()), {"PendingOriginalRelease"})
        self.notice()
        got = self.settle("rl-con-03", "2026-11", self.real)
        self.assertEqual(got.pop("WPU1335")["status"], "ValueUnavailable")
        self.assertEqual({(r["status"], r["outcome"]) for r in got.values()}, {("Resolved", "0.095310179804")})  # ln 1.1
        _, panel = S.settle("rl-con-03", "2026-11", NOW, root=self.root, manifest=self.manifest,
                            forecasts=self.forecasts, rows=self.real[0], states=self.real[1])
        _, outcomes = S.ppi.original_edition(S.ppi.archive_rows()[1], "2026-11", pl.instant(pl.RELEASES["2026-11"]))
        november = [r for r in self.real[0].values() if r["registration"]["target_period"] == "2026-11"]
        self.assertEqual(panel, S.ppi_panel.build_panel(november, outcomes))

    def test_a_late_version_and_a_second_version_leave_the_batch_open(self):
        self.notice()
        self.get(BOOK, workbook(), "Wed, 16 Dec 2026 14:10:00 GMT", "2026-12-16T15:00:00Z")
        self.assertEqual(set(self.states("rl-con-03", "2026-11", self.real).values()), {"RetrospectiveEdition"})
        self.get(BOOK, workbook())
        self.get(BOOK, workbook(missing="WPU1333"))
        self.assertEqual(set(self.states("rl-con-03", "2026-11", self.real).values()), {"ConflictingEditionVersions"})


class Log(Case):
    ONTARIO, QUEBEC = "RMX sales:Ontario", "RMX sales:Quebec"

    def setUp(self):
        super().setUp()
        self.pair = self.batch("RL-CON-07", "2026-10", (self.ONTARIO, self.QUEBEC), StatCan.CUT, StatCan.RELEASE)
        self.where = {"root": self.root, "manifest": self.manifest, "forecasts": self.forecasts,
                      "rows": self.pair[0], "states": self.pair[1]}

    def release(self, raw=None, at="2026-12-14T14:00:00Z"):
        self.capture("CA-02", "RL-CON-07", "statcan.json", raw or RMX_OCT.read_bytes(), at)

    def test_only_final_rows_are_recorded_once_and_a_changed_row_is_caught(self):
        case = ("rl-con-07-rmx", "2026-10", NOW)
        self.assertEqual(S.record(*case, **self.where), (0, 2))
        self.release()
        self.assertEqual(S.record(*case, **self.where), (2, 0))
        self.assertEqual(S.record(*case, **self.where), (0, 0))
        self.assertEqual(S.verify("rl-con-07-rmx", **self.where), 2)
        # A different capture made afterwards does not disturb what was settled before it.
        self.release(RMX_OCT.read_bytes().replace(b"225967", b"225968"), "2026-12-23T00:00:00Z")
        self.assertEqual(S.verify("rl-con-07-rmx", **self.where), 2)
        log = self.forecasts / "settlements/rl-con-07-rmx.jsonl"
        log.write_bytes(log.read_bytes().replace(b"0.231512656319", b"0.231512656318"))
        with self.assertRaisesRegex(ValueError, "does not recompute"):
            S.verify("rl-con-07-rmx", **self.where)

    def test_a_pair_without_a_timestamp_is_never_scored(self):
        self.release()
        lost = next(iter(self.pair[1]))  # Ontario's candidate
        self.pair[1][lost] = ("Unwitnessed", None)
        got = self.settle("rl-con-07-rmx", "2026-10", self.pair)
        self.assertEqual({k: (r["status"], r["difference"] is None) for k, r in got.items()},
                         {self.ONTARIO: ("NotWitnessed", True), self.QUEBEC: ("Resolved", False)})


if __name__ == "__main__":
    unittest.main()
