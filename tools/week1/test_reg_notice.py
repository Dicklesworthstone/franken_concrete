"""Tests for reg_notice.py (GATE-REG-06). Run with python3 -I; no test touches the network."""

import contextlib
import importlib.util
import io
import json
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("reg_notice", Path(__file__).with_name("reg_notice.py"))
rn = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rn)
FIXTURE = json.loads(rn.FIXTURE.read_text())
READING = next(s for s in FIXTURE["sources"] if s["role"] == "reading")
HTML = (rn.ROOT / READING["path"]).read_bytes()


class Scratch:
    """A copy of archive/regulatory under a scratch checkout, so a test may edit the pinned files."""

    def __enter__(self):
        self.dir = tempfile.TemporaryDirectory()
        root = Path(self.dir.name)
        shutil.copytree(rn.ARCHIVE, root / "archive" / "regulatory")
        self.fixture = root / "archive" / "regulatory" / "FX-REG-NOTICE-01.json"
        self.html = root / READING["path"]
        return self

    def __exit__(self, *exc):
        self.dir.cleanup()

    def edit_fixture(self, change):
        fx = json.loads(self.fixture.read_text())
        change(fx)
        self.fixture.write_text(json.dumps(fx))


class RegNoticeTests(unittest.TestCase):
    def test_every_reading_is_found_inside_its_section_of_the_pinned_notice(self):
        r = rn.receipt()
        self.assertEqual({s["role"]: s["sha256"] for s in r["sources"]},
                         {s["role"]: s["sha256"] for s in FIXTURE["sources"]})
        self.assertEqual(r["span"]["text_sha256"], FIXTURE["span_text_sha256"])
        self.assertEqual(len(r["readings"]), 19)
        for rid, found in r["readings"].items():
            self.assertTrue(found["in_section"], (rid, found))
        self.assertEqual(r["edition_readings"], {"E01": {"occurrences_in_bulletin": "1"},
                                                 "E02": {"occurrences_in_bulletin": "1"}})
        self.assertEqual(FIXTURE["verify_against_source"]["source_digest"], READING["sha256"])

    def test_normalise_drops_markup_decodes_the_listed_entities_and_collapses_whitespace(self):
        html = (b"<html><head><style>p {x: 1}</style><script>var a = '<p>';</script></head><body>"
                b"<p>A&amp;B&#039;s\n\n<em>safe</em>&nbsp;harbor</p><!-- note --><p>27914:2026&#x2014;Carbon"
                b" &mdash; &lt;tag&gt; &amp;lt; &#xD800; &#99999999999;</p><SCRIPT type=x>hidden</SCRIPT >"
                b"<scripts>shown</scripts></body></html>")
        # xtask's normaliser (reg_notice_gate.rs) is held to the same three cases.
        self.assertEqual(rn.normalise(html),
                         "A&B's safe harbor 27914:2026—Carbon &mdash; <tag> &lt; &#xD800; &#99999999999; shown")
        self.assertEqual(rn.normalise(b"a < b and <unclosed"), "a < b and <unclosed")
        self.assertEqual(rn.normalise("x\u001fy\u00a0z".encode()), "x y z")

    def test_markup_changes_keep_the_notice_text_but_a_changed_word_does_not(self):
        anchors = FIXTURE["span"]
        pinned = rn.sha256(rn.span(rn.normalise(HTML), anchors).encode())
        word = b"made under penalties of perjury."
        self.assertEqual(HTML.count(word), 1)
        restyled = HTML.replace(word, b"made under <span class=\"x\">penalties</span>\n  of perjury.")
        self.assertEqual(rn.sha256(rn.span(rn.normalise(restyled), anchors).encode()), pinned)
        reworded = HTML.replace(word, b"made under penalty of perjury.")
        notice = rn.span(rn.normalise(reworded), anchors)
        self.assertNotEqual(rn.sha256(notice.encode()), pinned)
        r14 = next(r for r in FIXTURE["readings"] if r["id"] == "R14")
        self.assertEqual(rn.lookup(notice, r14)["in_section"], False)

    def test_a_quote_is_found_only_between_its_own_section_anchors(self):
        notice = rn.span(rn.normalise(HTML), FIXTURE["span"])
        r09 = next(r for r in FIXTURE["readings"] if r["id"] == "R09")
        self.assertTrue(rn.lookup(notice, r09)["in_section"])
        moved = {**r09, "section": next(r for r in FIXTURE["readings"] if r["id"] == "R01")["section"]}
        found = rn.lookup(notice, moved)
        self.assertEqual((found["in_section"], found["occurrences_in_notice"]), (False, "1"))
        twice = {**r09, "section": {"after": "SECTION 2. BACKGROUND", "before": ".02 EPA Regulations"}}
        self.assertRegex(rn.lookup(notice, twice)["problem"], "occurs 2 times")
        unended = {**r09, "section": {**r09["section"], "before": "SECTION 9."}}
        self.assertRegex(rn.lookup(notice, unended)["problem"], "no section end")

    def test_the_span_needs_one_opening_anchor_and_a_closing_one_after_it(self):
        text = rn.normalise(HTML)
        with self.assertRaisesRegex(ValueError, "occurs 0 times"):
            rn.span(text, {"from": "Notice 2026-51 SECTION 1. PURPOSE", "to": "SECTION 6."})
        with self.assertRaisesRegex(ValueError, "occurs 2 times"):
            rn.span(text, {"from": "SECTION 2. BACKGROUND", "to": "SECTION 6."})
        with self.assertRaisesRegex(ValueError, "no closing anchor"):
            rn.span(text, {"from": FIXTURE["span"]["from"], "to": "SECTION 9. NOWHERE"})

    def test_the_receipt_rehashes_each_pinned_file(self):
        notice_pdf = next(x for x in FIXTURE["sources"] if x["role"] == "notice_pdf")
        with Scratch() as s:
            pdf = s.fixture.parents[2] / notice_pdf["path"]
            pdf.write_bytes(pdf.read_bytes() + b"\n")
            got = {x["role"]: x["sha256"] for x in rn.receipt(s.fixture)["sources"]}
        self.assertEqual(got["reading"], READING["sha256"])
        self.assertNotEqual(got["notice_pdf"], notice_pdf["sha256"])

    def test_a_reworded_pinned_page_moves_the_span_digest_and_loses_the_reading(self):
        with Scratch() as s:
            s.html.write_bytes(HTML.replace(b"duly registered or certified in any State",
                                            b"duly registered or certified in the State"))
            r = rn.receipt(s.fixture)
        self.assertNotEqual(r["span"]["text_sha256"], FIXTURE["span_text_sha256"])
        self.assertEqual([k for k, v in r["readings"].items() if not v["in_section"]], ["R12"])

    def test_refetch_is_current_for_the_same_notice_text_and_stale_otherwise(self):
        restyled = HTML.replace(b"SECTION 6. DRAFTING", b"SECTION 6.\n<b>DRAFTING</b>").replace(
            b"<head>", b"<head><meta name=\"x\" content=\"y\">", 1)
        self.assertNotEqual(restyled, HTML)
        meta, out = {"last_modified": None}, io.StringIO()
        with patch.object(rn, "get", lambda url: (restyled, meta, "2026-12-09T00:00:00.000000Z")), \
                contextlib.redirect_stdout(out):
            self.assertTrue(rn.refetch())
        reworded = HTML.replace(b"October 30, 2026. However", b"November 30, 2026. However")
        self.assertEqual(HTML.count(b"October 30, 2026. However"), 1)
        with patch.object(rn, "get", lambda url: (reworded, meta, "2026-12-09T00:00:00.000000Z")), \
                contextlib.redirect_stdout(out):
            self.assertFalse(rn.refetch())
            self.assertEqual(rn.main(["--refetch"]), 3)
        states = [json.loads(line)["state"] for line in out.getvalue().splitlines()]
        self.assertEqual(states, ["Current", "Stale{since: 2026-12-09}", "Stale{since: 2026-12-09}"])


if __name__ == "__main__":
    unittest.main()
