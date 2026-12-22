"""Publisher editions, release clocks and witnessed resolution of the six-series PPI panel."""
from contextlib import ExitStack
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch
from xml.sax.saxutils import escape
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ppi_observations as obs
from test_ppi_observations import PIN, november_prefix

wb_pin = "e3ae7dec8145158337babcd71925be9a17d270f0afa31b21e331059f628f7e7a"
notice_pin = "e9dd0bfd2f2bae7cb24bfef96f0052fa8027e785e3458ee1a23543ce8a081633"
NOV = "2026-11"
RELEASE = obs.pl.instant(obs.pl.RELEASES[NOV])
BOOK, NOTICE = obs.capture.edition.urls(NOV, RELEASE)
CLOCK = "2026-12-15T15:00:00.000000Z"


def workbook(*, missing=None):
    """A controlled original November edition for the real, still-pending November tape."""
    sheets = {
        "Table of Contents": [["November 2026 PPI Detailed Report"], ["Producer Price Indexes, November 2026"], [NOTICE]],
        "Table 9": [["", obs.capture.edition.TABLE], ["", "[November 2026, Index base 1982=100]"], [],
                    ["Indent Level", "Title", "Commodity code", "", "Other index base", "Unadjusted index"],
                    ["", "", "Group code", "Item code", "", "Oct.\n2026", "Nov.\n2026"],
                    *[["2", "Commodity", "13", sid[-2:], "", "100.000", "-" if sid == missing else "110.000"]
                      for sid in obs.pl.SERIES]],
    }
    ns = obs.capture.mis.NS.strip("{}")
    rel = obs.capture.mis.REL.split("}")[0][1:]
    pkg = obs.capture.mis.PKG.strip("{}")
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w") as archive:
        manifest, links = [], []
        for i, (title, rows) in enumerate(sheets.items(), 1):
            manifest.append(f'<sheet name="{title}" r:id="r{i}"/>')
            links.append(f'<Relationship Id="r{i}" Target="worksheets/s{i}.xml"/>')
            text = ""
            for j, row in enumerate(rows, 1):
                cells = [f'<c r="{chr(65+k)}{j}" t="inlineStr"><is><t>{escape(v)}</t></is></c>'
                         for k, v in enumerate(row)]
                text += "<row>" + "".join(cells) + "</row>"
            archive.writestr(f"xl/worksheets/s{i}.xml", f'<worksheet xmlns="{ns}"><sheetData>{text}</sheetData></worksheet>')
        archive.writestr("xl/workbook.xml",
                         f'<workbook xmlns="{ns}" xmlns:r="{rel}"><sheets>{"".join(manifest)}</sheets></workbook>')
        archive.writestr("xl/_rels/workbook.xml.rels", f'<Relationships xmlns="{pkg}">{"".join(links)}</Relationships>')
    return buf.getvalue()


class RealEditionTests(unittest.TestCase):
    def test_real_october_edition_recovers_all_six_pairs_without_retrospective_settlement(self):
        _, rows = obs.archive_rows()
        pinned = [r for r in rows if r.get("sha256") in (wb_pin, notice_pin)]
        report, outcomes = obs.original_edition(pinned, "2026-10", obs.pl.instant(obs.pl.RELEASES["2026-10"]))
        self.assertEqual(report["status"], "RetrospectiveEdition")
        self.assertEqual(outcomes, {})
        self.assertEqual(report["workbook"]["snapshot_sha256"], wb_pin)
        self.assertEqual(report["notice"]["snapshot_sha256"], notice_pin)
        pairs = report["workbook"]["series"]
        self.assertEqual([(pairs[s]["previous_index"], pairs[s]["index"]) for s in obs.pl.SERIES],
                         [("356.434", "356.434"), ("409.708", "411.202"), ("399.708", "399.708"),
                          ("395.309", "394.843"), ("462.014", "462.367"), ("376.871", "378.500")])


class EditionTests(unittest.TestCase):
    def setUp(self):
        stack = ExitStack()
        self.addCleanup(stack.close)
        root = Path(stack.enter_context(tempfile.TemporaryDirectory()))
        self.archive = root / "archive/first-print"
        self.archive.mkdir(parents=True)
        self.manifest = self.archive / "MANIFEST.jsonl"
        self.manifest.touch()
        self.tape = november_prefix(root)
        for module in (obs.capture, obs.verify_capture.capture):
            for name, value in (("ROOT", root), ("ARCHIVE", self.archive), ("MANIFEST", self.manifest)):
                stack.enter_context(patch.object(module, name, value))

    def record(self, url, raw, *, stamp=CLOCK, modified="Tue, 15 Dec 2026 14:10:00 GMT", final=None):
        name = url.rsplit("/", 1)[1]
        digest = obs.pl.sha(raw)
        path = self.archive / digest / name
        path.parent.mkdir(exist_ok=True)
        path.write_bytes(raw)
        row = {"schema": obs.capture.SCHEMA, "source_id": obs.SOURCE, "lane": obs.pl.LANE,
               "store": "repo", "path": str(path.relative_to(self.archive.parents[1])), "sha256": digest,
               "url": url, "final_url": final or url, "method": "GET", "http_status": 200, "request_sha256": None,
               "bytes": len(raw), "fetch_outcome": "Records", "captured_at": stamp,
               "captured_unix_us": obs.ppi_panel._micros(stamp), "last_modified": modified}
        with self.manifest.open("a") as out:
            out.write(json.dumps(row) + "\n")
        return path

    def notice(self):
        return self.record(NOTICE, b"<PRE>Transmission of material in this release is embargoed until USDL 26-7\n"
                           b"8:30 a.m. (ET) Tuesday, December 15, 2026\nPRODUCER PRICE INDEXES - NOVEMBER 2026</PRE>")

    def test_real_tape_settles_only_complete_witnessed_pairs_from_both_original_artifacts(self):
        raw = workbook(missing="WPU1335")
        path = self.record(BOOK, raw)
        self.assertEqual(obs.assess(self.tape, PIN, NOV)["settled_pairs"], "0")
        self.notice()
        report = obs.assess(self.tape, PIN, NOV)
        self.assertEqual(report["settled_pairs"], "5")
        self.assertEqual(report["skill_count"], "0")
        panel = obs.assess(self.tape, PIN, NOV, replay=True)
        resolved = [p["resolution"] for p in panel["pairs"] if p["resolution"]]
        self.assertEqual(len(resolved), 5)
        self.assertTrue(all(r["outcome"] == "0.095310179804" and r["vintage_kind"] == "FirstPrint"
                            and r["snapshot_sha256"] == obs.pl.sha(raw) for r in resolved))
        self.assertEqual(resolved[0]["captured_at_us"], str(obs.ppi_panel._micros(CLOCK)))
        self.assertEqual(resolved[0]["published_at_us"], str(obs.ppi_panel._micros(obs.pl.stamp(RELEASE))))
        # A missing witness on either side withholds the pair (and never changes registration identity).
        witness = obs.witness.witness_path(self.tape)
        lines = witness.read_bytes().splitlines(keepends=True)
        lost = panel["pairs"][0]["baseline"]["registration_sha256"]
        witness.write_bytes(b"".join(l for l in lines if json.loads(l)["registration_sha256"] != lost))
        second = obs.assess(self.tape, PIN, NOV, replay=True)
        self.assertIsNone(second["pairs"][0]["resolution"])
        self.assertEqual(second["pairs"][0]["baseline"]["registration_sha256"], lost)
        path.write_bytes(b"altered workbook")
        with self.assertRaisesRegex(ValueError, "222"):
            obs.assess(self.tape, PIN, NOV, replay=True)

    def test_original_edition_refuses_corrected_versions_and_unexpected_origin(self):
        self.notice()
        self.record(BOOK, workbook(), modified="Wed, 16 Dec 2026 14:10:00 GMT", stamp="2026-12-16T15:00:00Z")
        report = obs.assess(self.tape, PIN, NOV)
        self.assertEqual(report["settled_pairs"], "0")
        self.assertEqual(len(report["first_print"]["excluded"]), 1)
        self.record(BOOK, workbook())
        self.record(BOOK, workbook(missing="WPU1333"))
        self.assertEqual(obs.assess(self.tape, PIN, NOV)["settlement"], "ConflictingEditionVersions")
        self.record(BOOK, workbook(), final="https://example.org/replacement.xlsx")
        with self.assertRaisesRegex(ValueError, "unexpected source"):
            obs.assess(self.tape, PIN, NOV)

    def test_notice_clock_and_column_identity_must_agree(self):
        book = obs.capture.mis.sheets(workbook())
        book["Table 9"][4][-2:] = ["Nov. 2026", "Oct. 2026"]
        with self.assertRaisesRegex(ValueError, "month columns"):
            obs.capture.edition.indices(book, NOV, RELEASE, obs.pl.SERIES)
        with self.assertRaisesRegex(ValueError, "publication clock"):
            obs.capture.edition.check_notice(self.notice().read_bytes().replace(b"8:30", b"8:31"), NOV, RELEASE)


if __name__ == "__main__":
    unittest.main()
