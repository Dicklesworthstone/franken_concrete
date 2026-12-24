#!/usr/bin/env python3
"""Every monthly USGS cement survey since 2005 as it was issued: shipments and clinker, with every later revision.

    python3 -I tools/data_rho/mis_archive.py show 1A Illinois 2023-12     what each report said about a month
    python3 -I tools/data_rho/mis_archive.py fetch      load the files of LISTING that the object store lacks
    python3 -I tools/data_rho/mis_archive.py --write    read them all and write ISSUES and VINTAGES
    python3 -I tools/data_rho/mis_archive.py --check    the committed files are what the stored files give

USGS serves each past issue of its "Mineral Industry Surveys, Cement" as it was published (source USGS-14, US public
domain, attribution asked): files of several years up to 2022, and one workbook a month since. An issue prints a month
and all months of its year and the year before, so 258 issues show what was known when, and what changed later. For
September 2011 to May 2012 USGS first put out a short preliminary issue ("-pre"); those nine are not read.

VINTAGES has one line for each row of a table: {"table", "label", "cells": {month: [[issue, value], ...]}}. A value
stands from its issue until the next one listed. Values are whole metric tons, as text. "W" is withheld by USGS, "" is
a cell that this issue leaves empty or a row that it no longer has. A cell that is no number stays as it is printed.

Tables: 1A shipments of portland and blended cement by origin; 2A portland and 2B blended cement by destination;
4 clinker production. District names are USGS's own at the time; districts were merged several times, and a merged
district is a new row here. Subtotals are left out.

USGS prints no release dates. ISSUES holds the day each workbook was last saved. It equals the day of upload for all
workbooks whose upload date is still known (2023-01 on), so it serves as the release date.
"""

import argparse
import datetime as dt
import hashlib
import importlib.util
import io
import json
import re
import sys
import time
import urllib.request
import zipfile
from concurrent.futures import ProcessPoolExecutor
from decimal import ROUND_HALF_EVEN, Decimal
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
LISTING = ROOT / "archive/forecasts/data_rho/mis_files.json"
ISSUES = ROOT / "archive/forecasts/data_rho/mis_issues.json"
VINTAGES = ROOT / "archive/forecasts/data_rho/mis_vintages.jsonl"
STORE = Path.home() / ".local/share/franken_concrete/objects"
AGENT = "Mozilla/5.0 (compatible; first-print-capture/0.1)"
TABLES = ("1A", "2A", "2B", "4")
MEMBER = re.compile(r"mis-(\d{4})(?:\d\d_)?(\d\d)-cement?(-pre)?\.xlsx?$", re.IGNORECASE)  # "200710_11": two months


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# One district under several spellings. A merged district ("Indiana, Ohio") stays a row of its own.
SAME = {
    "Alabama*": "Alabama",
    "Kentucky, Mississippi, Tennessee*": "Kentucky, Mississippi, Tennessee",
    "Califonia, southern": "California, southern",
    "Chicago, metropolitan": "Illinois, metropolitan Chicago",
    "Illinois, Chicago metropolitan": "Illinois, metropolitan Chicago",
    "East South Central: Alabama, Kentucky, Tennessee": "Alabama, Kentucky, Tennessee",
    "East South Central: Alabama, Kentucky,Tennessee": "Alabama, Kentucky, Tennessee",
    "Georgia, Maryland,Virginia, West Virginia": "Georgia, Maryland, Virginia, West Virginia",
    "Georgia, Virginia, Maryland, West Virginia": "Georgia, Maryland, Virginia, West Virginia",
    "Indiana and Ohio": "Indiana, Ohio",
    "Foreign countries4": "Foreign countries",
    "Total shipments5": "Total shipments",
}

mis = _load("mis_preledger", ROOT / "tools/week1/mis_preledger.py")
xls = _load("xls", HERE / "xls.py")


def index(month):
    """"2026-08" as a count of months."""
    return int(month[:4]) * 12 + int(month[5:]) - 1


def name(at):
    return f"{at // 12}-{at % 12 + 1:02d}"


# --- one issue --------------------------------------------------------------------------------------------------------


def cell(text):
    """A cell as VINTAGES keeps it: whole tons, or the printed mark."""
    text = text.strip()
    if text in ("--", "—", "––"):
        return "0"
    plain = text.replace(",", "") if re.fullmatch(r"[0-9]{1,3}(,[0-9]{3})+", text) else text
    value = mis._value(plain)
    return text if value is None else str(value.quantize(Decimal(1), rounding=ROUND_HALF_EVEN))


def pages(book, table):
    """The sheets of a table in order: "T1AP2" since 2012, "Table 1A page2" before, "Table 4A page1" in 2005."""
    found = {}
    for sheet in book:
        hit = re.fullmatch(r"T(?:able)?\s*([124][ABC]?)\s*P(?:age)?\s*([0-9]+)", sheet.strip(), re.IGNORECASE)
        if hit and hit[1].upper() in (table, "4A" if table == "4" else table):
            found[int(hit[2])] = sheet
    return [found[number] for number in sorted(found)]


def months(row):
    return [(i, mis.MONTHS.index(text.strip())) for i, text in enumerate(row) if text.strip() in mis.MONTHS]


def read_table(book, table, issue, notes):
    """{row label: {month index: cell}}; the newest month must be the issue's own. Misprints go to `notes`."""
    out, running, by_place = {}, (issue // 12 - 1) * 12 - 1, None
    for sheet in pages(book, table):
        rows = book[sheet]
        head = next((i for i, row in enumerate(rows) if months(row)), None)
        if head is None:
            if any(sum(mis._value(text) is not None for text in row) > 1 for row in rows):
                raise ValueError(f"{sheet}: numbers without months")
            continue  # a page of footnotes
        columns = months(rows[head])
        printed = [(i, int(text)) for i, text in enumerate(rows[head - 1]) if re.fullmatch(r"20[0-9]{2}", text.strip())]
        if by_place is None:
            # Until 2025 the pages run on from January of the year before; since 2026 the newest year comes first.
            by_place = bool(printed) and printed[0][1] == issue // 12 - 1
        places = []
        for i, month in columns:
            years = [year for at, year in printed if at <= i]
            if by_place:
                if running % 12 != month or not (i == columns[0][0] and running >= (issue // 12 - 1) * 12):
                    running += 1  # one page prints again the last month of the page before
                if running % 12 != month or running > issue:
                    raise ValueError(f"{sheet}: month {month + 1} is out of order")
                if years and years[-1] > running // 12:
                    notes.append(f"{' '.join(sheet.split())} prints {years[-1]} over months of {running // 12}")
                places.append(running)
            elif years:
                places.append(years[-1] * 12 + month)
            else:
                raise ValueError(f"{sheet}: a month without a year")
        for row in rows[head + 1:]:
            label = " ".join(row[0].split()) if row else ""
            label = SAME.get(label, label)
            cells = [(at, cell(row[i]) if i < len(row) else "") for at, (i, _) in zip(places, columns)]
            if not label or label.startswith("District subtotal") or not any(text for _, text in cells):
                continue
            line = out.setdefault(label, {})
            for at, text in cells:
                if line.get(at, text) != text:
                    raise ValueError(f"{sheet}: {label} has two values for {name(at)}")
                line[at] = text
    newest = max((at for line in out.values() for at in line), default=None)
    if newest != issue:
        raise ValueError(f"table {table} ends at {newest and name(newest)}")
    return out


def saved_on(raw):
    """The day a workbook was last saved, from its properties."""
    if raw[:2] != b"PK":
        return str(dt.date(1601, 1, 1) + dt.timedelta(microseconds=xls.saved(raw)))
    with zipfile.ZipFile(io.BytesIO(raw)) as z:
        return re.search(rb"<dcterms:modified[^>]*>([0-9]{4}-[0-9]{2}-[0-9]{2})", z.read("docProps/core.xml"))[1].decode()


def read_issue(job):
    """({"month", "file", "sha256", "saved_on", and "misprints" if there are any}, {table: rows}) of one workbook."""
    month, origin, raw = job
    row = {"month": month, "file": origin, "sha256": hashlib.sha256(raw).hexdigest(), "saved_on": saved_on(raw)}
    book = mis.sheets(raw) if raw[:2] == b"PK" else xls.sheets(raw)
    notes = []
    tables = {table: read_table(book, table, index(month), notes) for table in TABLES}
    return {**row, "misprints": sorted(set(notes))} if notes else row, tables


# --- all issues -------------------------------------------------------------------------------------------------------


def stored(row):
    raw = (STORE / row["sha256"] / row["url"].rsplit("/", 1)[1]).read_bytes()
    if hashlib.sha256(raw).hexdigest() != row["sha256"]:
        raise ValueError(f"{row['url']}: the stored bytes have changed")
    return raw


def workbooks(listing):
    """One job a month: the workbooks in the archives, and those served alone."""
    jobs = {}
    for row in listing["files"]:
        raw, file = stored(row), row["url"].rsplit("/", 1)[1]
        members = [(file, raw)]
        if file.endswith(".zip"):
            with zipfile.ZipFile(io.BytesIO(raw)) as z:
                members = [(i.filename, z.read(i)) for i in z.infolist() if i.file_size < 5 << 20
                           and MEMBER.search(i.filename) and not MEMBER.search(i.filename)[3]]
        for member, data in members:
            hit = MEMBER.search(member)
            month = f"{hit[1]}-{hit[2]}"
            if month in jobs and jobs[month][2] != data:
                raise ValueError(f"two workbooks for {month}: {jobs[month][1]} and {member}")
            jobs[month] = (month, member if member == file else f"{file}: {member}", data)
    return [jobs[month] for month in sorted(jobs)]


def vintages(issues):
    """The lines of VINTAGES from [(month, {table: rows})] in order."""
    lines, last = {}, {}
    for month, tables in issues:
        for table, rows in tables.items():
            for key in {key for key in last if key[0] == table} | {(table, label) for label in rows}:
                line, before = rows.get(key[1], {}), last.setdefault(key, {})
                years = {index(month) // 12 - 1, index(month) // 12}
                for at in {at for at in before if at // 12 in years} | set(line):
                    text = line.get(at, "")
                    if before.get(at, "") != text:
                        lines.setdefault(key, {}).setdefault(name(at), []).append([month, text])
                        before[at] = text
    return [{"table": table, "label": label, "cells": dict(sorted(cells.items()))}
            for (table, label), cells in sorted(lines.items())]


def as_issued(lines, month):
    """{table: {label: {month index: value}}} of one issue, from the lines of VINTAGES."""
    out, first = {}, (index(month) // 12 - 1) * 12
    for line in lines:
        rows = {}
        for at, changes in line["cells"].items():
            text = next((text for issue, text in reversed(changes) if issue <= month), "")
            if text and first <= index(at) <= index(month):
                rows[index(at)] = text
        if rows:
            out.setdefault(line["table"], {})[line["label"]] = rows
    return out


def build(listing):
    with ProcessPoolExecutor(6) as pool:
        read = list(pool.map(read_issue, workbooks(listing), chunksize=4))
    rows = {row["month"]: row for row, _ in read}
    every = [name(at) for at in range(index(min(rows)), index(max(rows)) + 1)]
    gaps = {month: listing["missing"][month] for month in every if month not in rows and month not in listing["joint"]}
    lines = vintages([(row["month"], tables) for row, tables in read])
    issues = {
        "schema": "MIS-ISSUES-1",
        "source": "USGS-14",
        "publisher": "U.S. Geological Survey, National Minerals Information Center (public domain)",
        "audited_at": max(row["fetched_at"] for row in listing["files"]),
        "coverage": {"from_month": every[0], "to_month": every[-1]},
        "gaps": [{"month": month, "why": why} for month, why in gaps.items()],
        "joint": listing["joint"],
        "issues": [rows[month] for month in sorted(rows)],
        "vintages": None,
    }
    text = "".join(json.dumps(line, ensure_ascii=False, separators=(",", ":")) + "\n" for line in lines)
    issues["vintages"] = {"path": str(VINTAGES.relative_to(ROOT)), "sha256": hashlib.sha256(text.encode()).hexdigest()}
    return json.dumps(issues, indent=1, ensure_ascii=False) + "\n", text, lines


def fetch(listing):
    for row in listing["files"]:
        path = STORE / row["sha256"] / row["url"].rsplit("/", 1)[1]
        if path.exists():
            continue
        with urllib.request.urlopen(urllib.request.Request(row["url"], headers={"User-Agent": AGENT}), timeout=120) as r:
            raw = r.read()
        if hashlib.sha256(raw).hexdigest() != row["sha256"]:
            raise SystemExit(f"{row['url']}: USGS now serves other bytes than on {row['fetched_at'][:10]}")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
        print(f"{path.name}: {len(raw)} bytes")
        time.sleep(1)


def show(words):
    """The committed vintages: the whole in one line, a table's rows, or every value of one row and month."""
    lines = [json.loads(line) for line in VINTAGES.read_text().splitlines()]
    if not words:
        print(counted(lines, len(json.loads(ISSUES.read_text())["issues"])))
        return 0
    rows = [line for line in lines if line["table"] == words[0].upper()]
    if len(words) == 1 and rows:
        for line in rows:
            print(f"{line['label']}: {min(line['cells'])} to {max(line['cells'])}")
        return 0
    found = [line["cells"].get(words[2]) for line in rows if len(words) == 3 and line["label"] == words[1]]
    if not found or not found[0]:
        print("say a table (1A, 2A, 2B or 4), a row as `show TABLE` lists it, and a month such as 2023-12", file=sys.stderr)
        return 2
    for issue, text in found[0]:
        print(f"report for {issue}: {'no longer printed' if text == '' else text}")
    return 0


def counted(lines, issues):
    cells = [changes for line in lines for changes in line["cells"].values()]
    later = sum(any(text for _, text in changes[1:]) for changes in cells)
    return f"{issues} reports, {len(lines)} rows, {len(cells)} monthly figures, {later} of them changed by a later report"


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    a.add_argument("what", nargs="*", metavar="show [TABLE [ROW MONTH]] | fetch")
    a.add_argument("--write", action="store_true")
    a.add_argument("--check", action="store_true")
    args = a.parse_args()
    if bool(args.what) + args.write + args.check != 1 or (args.what and args.what[0] not in ("show", "fetch")):
        a.error("say one of show, fetch, --write, --check")
    if args.what and args.what[0] == "show":
        return show(args.what[1:])
    listing = json.loads(LISTING.read_text())
    if args.what:
        fetch(listing)
        return 0
    issues, text, lines = build(listing)
    print(counted(lines, len(json.loads(issues)["issues"])))
    if args.write:
        ISSUES.write_text(issues)
        VINTAGES.write_text(text)
        return 0
    same = ISSUES.read_text() == issues and VINTAGES.read_text() == text
    print("the committed files are what the stored files give" if same else "the committed files are stale: run --write")
    return 0 if same else 8


if __name__ == "__main__":
    sys.exit(main())
