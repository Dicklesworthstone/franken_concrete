#!/usr/bin/env python3
"""GATE-REG-06 (plan P3C §23.3 ADR-REG-06, §23.9; P3C §24 ADR-CO2-05; P2 ADR-CLAIM-10; IR-15): IRS Notice 2026-50.

FX-REG-NOTICE-01 (archive/regulatory/FX-REG-NOTICE-01.json) pins Internal Revenue Bulletin 2026-36 and records a
`VerifyAgainstSource` reading of the notice: each reading is a verbatim quote with a locator, and each §45Q
verification route the notice speaks to lists the readings its conditions rest on.

    python3 -I -S tools/week1/reg_notice.py            print the receipt for `xtask check-reg-notice`
    python3 -I tools/week1/reg_notice.py fetch         capture the three sources into archive/regulatory/
    python3 -I tools/week1/reg_notice.py --refetch     fetch the HTML again: is the notice text still the pinned text?

The receipt re-hashes every pinned file. It finds the notice's span in the pinned HTML and looks up each reading's
quote inside its section of that span. It decides nothing. `xtask check-reg-notice` holds the pass rule and
repeats the lookup with its own normaliser.

Normalised text, here and in xtask: decode the bytes as UTF-8; drop <script> and <style> elements and comments;
replace every tag with a space; decode &amp; &lt; &gt; &quot; &apos; &nbsp; and numeric references (any other
entity, and a surrogate or out-of-range code, stays as written); collapse each whitespace run to one space. The
quotes in the fixture are in that form.
--refetch writes nothing. A changed page whose notice text is unchanged is Current; changed notice text makes
the reading Stale (ADR-CLAIM-10).
"""

import datetime as dt
import hashlib
import json
from pathlib import Path
import re
import sys
import urllib.error
import urllib.request

ROOT = Path(__file__).resolve().parents[2]
ARCHIVE = ROOT / "archive" / "regulatory"
FIXTURE = ARCHIVE / "FX-REG-NOTICE-01.json"
MANIFEST = ARCHIVE / "MANIFEST.jsonl"
SCHEMA = "reg-notice/1"
UA = "Mozilla/5.0 (compatible; reg-fixture-capture/0.1)"
SOURCES = [  # (role, url, archive name)
    ("reading", "https://www.irs.gov/irb/2026-36_IRB", "2026-36_IRB.html"),
    ("bulletin_pdf", "https://www.irs.gov/pub/irs-irbs/irb26-36.pdf", "irb26-36.pdf"),
    ("notice_pdf", "https://www.irs.gov/pub/irs-drop/n-26-50.pdf", "n-26-50.pdf"),
]

_DROP = re.compile(r"<script\b.*?</script\s*>|<style\b.*?</style\s*>|<!--.*?-->", re.S | re.I)
_TAG = re.compile(r"<[^>]*>")
_ENTITY = re.compile(r"&(#[0-9]+|#[xX][0-9a-fA-F]+|amp|lt|gt|quot|apos|nbsp);")
_NAMED = {"amp": "&", "lt": "<", "gt": ">", "quot": '"', "apos": "'", "nbsp": " "}


def _entity(m):
    name = m.group(1)
    if name[0] != "#":
        return _NAMED[name]
    code = int(name[2:], 16) if name[1] in "xX" else int(name[1:])
    if 0xD800 <= code <= 0xDFFF:  # a surrogate is not a character
        return m.group(0)
    try:
        return chr(code)
    except (ValueError, OverflowError):
        return m.group(0)


def normalise(data):
    """The visible text of an HTML document as one line (see the module docstring)."""
    text = _TAG.sub(" ", _DROP.sub(" ", data.decode("utf-8")))
    return " ".join(_ENTITY.sub(_entity, text).split())


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def span(text, anchors):
    """The notice's text: from its opening anchor (which must occur once) to the first closing anchor after it."""
    start, end = anchors["from"], anchors["to"]
    if text.count(start) != 1:
        raise ValueError(f"the span's opening anchor occurs {text.count(start)} times, not once: {start!r}")
    i = text.index(start)
    j = text.find(end, i + len(start))
    if j < 0:
        raise ValueError(f"no closing anchor after the opening one: {end!r}")
    return text[i:j + len(end)]


def lookup(notice, reading):
    """Where a reading's quote sits: its section must be bounded by anchors that occur once in the notice, and
    the quote must occur between them."""
    after, before, quote = reading["section"]["after"], reading["section"]["before"], reading["quote"]
    found = {"occurrences_in_notice": str(notice.count(quote)), "in_section": False}
    if notice.count(after) != 1:
        found["problem"] = f"section anchor occurs {notice.count(after)} times in the notice: {after!r}"
        return found
    lo = notice.index(after) + len(after)
    hi = notice.find(before, lo)
    if hi < 0:
        found["problem"] = f"no section end after its start: {before!r}"
        return found
    found["in_section"] = quote in notice[lo:hi]
    if not found["in_section"]:
        found["problem"] = "the quote is not between the section anchors"
    return found


def receipt(fixture_path=FIXTURE):
    fixture = json.loads(fixture_path.read_text())
    root = fixture_path.resolve().parents[2]
    sources, reading_text = [], None
    for src in fixture["sources"]:
        data = (root / src["path"]).read_bytes()
        sources.append({"role": src["role"], "path": src["path"], "sha256": sha256(data), "bytes": str(len(data))})
        if src["role"] == "reading":
            reading_text = normalise(data)
    if reading_text is None:
        raise ValueError("the fixture pins no reading source")
    notice = span(reading_text, fixture["span"])
    readings = {r["id"]: lookup(notice, r) for r in fixture["readings"]}
    # The bulletin's own facts (its issue and date, the notice's page) are read from the whole page.
    edition = {r["id"]: {"occurrences_in_bulletin": str(reading_text.count(r["quote"]))}
               for r in fixture["edition_readings"]}
    return {"schema": SCHEMA, "fixture": fixture["id"], "sources": sources,
            "span": {"chars": str(len(notice)), "text_sha256": sha256(notice.encode())}, "readings": readings,
            "edition_readings": edition}


def now():
    t = dt.datetime.now(dt.timezone.utc)
    return t.strftime("%Y-%m-%dT%H:%M:%S.%fZ")


def get(url):
    req = urllib.request.Request(url, headers={"User-Agent": UA, "Accept": "*/*"})
    with urllib.request.urlopen(req, timeout=300) as r:
        data = r.read()
        meta = {"http_status": r.status, "final_url": r.geturl(), "last_modified": r.headers.get("Last-Modified"),
                "etag": r.headers.get("ETag"), "content_type": r.headers.get("Content-Type")}
    return data, meta, now()


def fetch():
    """Capture each source once, immutably (archive/regulatory/<date>/IRS-IRB-2026-36/<sha256>/<name>)."""
    rows = []
    for role, url, name in SOURCES:
        data, meta, at = get(url)
        digest = sha256(data)
        rel = Path("archive/regulatory", at[:10], "IRS-IRB-2026-36", digest, name)
        dest = ROOT / rel
        dest.parent.mkdir(parents=True, exist_ok=True)
        if dest.exists() and sha256(dest.read_bytes()) != digest:
            raise ValueError(f"existing archive object has other bytes: {rel}")
        dest.write_bytes(data)
        row = {"schema": "reg-capture/1", "role": role, "url": url, "captured_at": at, "bytes": len(data),
               "sha256": digest, "path": str(rel), **meta}
        rows.append(row)
        print(f"{role:13} {meta['http_status']} {len(data):>9} {digest[:16]} {rel}")
    with MANIFEST.open("a") as out:
        for row in rows:
            out.write(json.dumps(row, sort_keys=True) + "\n")


def refetch(fixture_path=FIXTURE):
    fixture = json.loads(fixture_path.read_text())
    src = next(s for s in fixture["sources"] if s["role"] == "reading")
    data, meta, at = get(src["url"])
    text = span(normalise(data), fixture["span"])
    pinned = fixture["span_text_sha256"]
    state = "Current" if sha256(text.encode()) == pinned else f"Stale{{since: {at[:10]}}}"
    print(json.dumps({"checked_at": at, "bytes_sha256": sha256(data), "bytes_changed": sha256(data) != src["sha256"],
                      "notice_text_sha256": sha256(text.encode()), "pinned_text_sha256": pinned, "state": state,
                      "last_modified": meta["last_modified"]}, sort_keys=True))
    return state == "Current"


def main(argv):
    if argv == ["fetch"]:
        fetch()
    elif argv == ["--refetch"]:
        return 0 if refetch() else 3
    elif not argv:
        print(json.dumps(receipt(), sort_keys=True))
    else:
        sys.exit(__doc__)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except (ValueError, KeyError, TypeError, OSError, urllib.error.URLError) as exc:
        sys.exit(f"reg_notice: {exc}")
