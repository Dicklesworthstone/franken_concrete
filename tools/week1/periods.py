#!/usr/bin/env python3
"""Which period each archived file covers, read from the file itself (GATE-DATA-02; plan §33.9, §44.8).

    python3 -I tools/week1/periods.py --write [--all]
    python3 -I tools/week1/periods.py --check [--all]

capture.py stores a reporting period for the price, trade and cement files, but not for the others, and rows of the
manifest are never changed. This script opens every archived file whose row has none and writes what it finds to
archive/first-print/periods.jsonl, one line per digest: `covers` and `read_from`, the place in the file that says so.
`fconc mirror clocks` shows both.

`covers` is a month (2026-10), a year (2023), or two of them with a slash between the first and the last. A register,
such as MSHA's list of mines, has no first day: `../2026-11-25` means everything up to the last change it records. A
file with several series has one period for each, as in the manifest.

`--check` reads the files again and compares. It leaves out files that are not at hand and, without `--all`, the two
that take longest (EPA's facilities and MSHA's hours), and names both. Exit 8: a line that no longer follows from its
file, a file without a line, or a line without a capture. Run `--write` after capturing a new file.
"""
import argparse
import concurrent.futures
import csv
import datetime as dt
import hashlib
import io
import json
import pathlib
import re
import sys
import zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import capture

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = "archive/first-print/periods.jsonl"
BIG = {"EPA-01", "MSHA-02"}  # 2.3 GB and 0.4 GB once unpacked
MONTHS = capture.mis.MONTHS
SHORT = [month[:3].upper() for month in MONTHS]


def one(values, what):
    """The only value there is; a file that gives none or several is not understood."""
    found = set(values)
    if len(found) != 1:
        raise ValueError(f"{what}: expected one value, found {sorted(found)[:5]}")
    return found.pop()


def member(path, name):
    return zipfile.ZipFile(path).open(name)


def workbook(source, name, path):
    where = "the workbook's first table" if source == "CEN-08" else "the workbook's title"
    return capture.workbook_period(source, name, path), where


def usgs(source, name, path):
    if name == "landing.html":
        return None, "a page of links, which covers no period itself"
    if name.endswith(".pdf"):
        return capture.mis_release(name)[0], "the publisher's file name"
    return workbook(source, name, path)


def construction(source, name, path):
    if name.endswith(".xlsx"):
        return workbook(source, name, path)
    titles = re.findall(r"Monthly Construction Spending, ([A-Z][a-z]+) (20\d\d)", path.read_text(encoding="utf-8"))
    month, year = one(titles, "the page's title")
    return f"{year}-{MONTHS.index(month) + 1:02d}", "the page's title"


def prices(source, name, path):
    series = json.loads(path.read_text(encoding="utf-8"))["Results"]["series"]
    latest = {s["seriesID"]: None for s in series}  # stays None where BLS answered with no month at all
    latest.update(capture.bls_periods([s for s in series if s["data"]])["valid_period"])
    return latest, "the last month of each series"


def statcan(source, name, path):
    latest = {}
    for answer in json.loads(path.read_text(encoding="utf-8")):
        vector = answer["object"]
        latest[str(vector["vectorId"])] = max(point["refPer"] for point in vector["vectorDataPoint"])
    return dict(sorted(latest.items())), "the last month of each series"


def mines(source, name, path):
    rows = csv.DictReader(io.TextIOWrapper(member(path, "Mines.txt"), "latin-1"), delimiter="|")
    last = max(dt.datetime.strptime(row["CURRENT_STATUS_DT"], "%m/%d/%Y").date() for row in rows)
    return f"../{last}", "the latest CURRENT_STATUS_DT"


def hours(source, name, path):
    with member(path, "MinesProdQuarterly.txt") as body:
        head = body.readline().rstrip().replace(b'"', b"").split(b"|")
        year, quarter = head.index(b"CAL_YR"), head.index(b"CAL_QTR")
        seen = {(cells[year], cells[quarter]) for cells in (line.split(b"|", quarter + 1) for line in body)}
    first, last = (tuple(int(cell.strip(b'"')) for cell in pair) for pair in (min(seen), max(seen)))
    return f"{first[0]}-Q{first[1]}/{last[0]}-Q{last[1]}", "CAL_YR and CAL_QTR of its rows"


def facilities(source, name, path):
    """The latest day, written like `"23-MAY-25"`, in either date column of EPA's 2.3 GB of facilities.

    A name or a description can look like a day too. So a day that would be the latest is looked up in its row.
    """
    token = re.compile(rb'"(\d\d)-(' + "|".join(SHORT).encode() + rb')-(\d\d)"')
    last, rest = dt.date.min, b""
    with member(path, "NATIONAL_FACILITY_FILE.CSV") as body:
        head = next(csv.reader([body.readline().decode()]))
        columns = [n for n, column in enumerate(head) if "DATE" in column]
        if [head[n] for n in columns] != ["CREATE_DATE", "UPDATE_DATE"]:
            raise ValueError("NATIONAL_FACILITY_FILE.CSV has other date columns than before")
        while block := body.read(1 << 22):
            rows, newline, rest = (rest + block).rpartition(b"\n")
            # Two digits for the year, and the registry is of this century.
            days = {}
            for at, month, year in set(token.findall(rows)):
                day = dt.date(2000 + int(year), SHORT.index(month.decode()) + 1, int(at))
                days[day] = b'"%s-%s-%s"' % (at, month, year)
            for day in sorted((day for day in days if day > last), reverse=True):
                holding = (row for row in rows.split(b"\n") if days[day] in row)
                cells = csv.reader(row.decode("utf-8", "replace") for row in holding)
                if any(row[n] == days[day].decode().strip('"') for row in cells for n in columns):
                    last = day
                    break
        if rest:
            raise ValueError("NATIONAL_FACILITY_FILE.CSV ends within a row")
    return f"../{last}", "the latest CREATE_DATE or UPDATE_DATE"


def subpart_h(source, name, path):
    return one((str(row["reporting_year"]) for row in json.loads(path.read_text(encoding="utf-8"))),
               "reporting_year"), "reporting_year of its rows"


def inventory(source, name, path):
    title = one((n for n in zipfile.ZipFile(path).namelist() if n.startswith("criteria_")), "the criteria file")
    text = member(path, title).read().decode()
    return one(re.findall(r"^Data Set: (20\d\d)NEI\r?$", text, re.M), "Data Set"), f"`Data Set` in {title}"


def power(source, name, path):
    """`..._M_09_2026_18NOV2026.xlsx` holds the months of 2026 up to September."""
    names = zipfile.ZipFile(path).namelist()
    month, year = one((m.groups() for n in names if (m := re.search(r"_M_(\d\d)_(20\d\d)_", n))), "the main workbook")
    return year if month == "12" else f"{year}-01/{year}-{month}", "the main workbook's name in the archive"


def reports(source, name, path):
    """One workbook for each year, and one with all years together."""
    years = [int(m[1]) for n in zipfile.ZipFile(path).namelist() if (m := re.fullmatch(r"ghgp_data_(20\d\d)\.xlsx", n))]
    if not years or sorted(years) != list(range(min(years), max(years) + 1)):
        raise ValueError(f"expected a workbook for each year, found {sorted(years)}")
    return f"{min(years)}/{max(years)}", "the names of the yearly workbooks"


def named(pattern, covers):
    def read(source, name, path):
        found = re.fullmatch(pattern, name)
        if not found:
            raise ValueError(f"{name} is not named as before")
        return covers(int(found[1])), "the publisher's file name"
    return read


def year(value):
    return str(value)


def rates(column):
    """The months, or quarters, of a table of USDA's: the first and the last that have a price."""
    def read(source, name, path):
        with open(path, encoding="utf-8-sig", newline="") as f:
            days = [row["date"] for row in csv.DictReader(f) if row[column]]
        found = sorted((int(d[:4]), int(d[5:7])) for d in days)
        spoken = [f"{y}-{m:02}" if source == "AMS-BARGE" else f"{y}-Q{(m + 2) // 3}" for y, m in (found[0], found[-1])]
        return "/".join(dict.fromkeys(spoken)), "`date` of its rows"
    return read


def truck_rates(source, name, path):
    if found := re.fullmatch(r"GTOR([1-4])(?:st|nd|rd|th)Qtr(20\d\d)\.pdf", name):
        return f"{found[2]}-Q{found[1]}", "the publisher's file name"
    return rates("rate_mile_trukload")(source, name, path)


READERS = {
    "USGS-01": usgs, "USGS-14": usgs, "CEN-08": construction,
    "BLS-01": prices, "CA-01": statcan, "CA-02": statcan, "CA-10": statcan,
    "MSHA-01": mines, "MSHA-02": hours, "EPA-01": facilities, "EPA-09": subpart_h, "EPA-16": inventory,
    "EPA-GHGRP-SUM": reports,
    "EIA-01": power, "EIA-02": power,
    "CEN-CENPOP": named(r"CenPop(20\d\d)_Mean_CO\.txt", year),
    "CEN-CENPOP-BG": named(r"CenPop(20\d\d)_Mean_BG\d\d\.txt", year),
    "CEN-GAZ": named(r"(20\d\d)_Gaz_place_national\.zip", year),
    "CEN-15": named(r"tl_(20\d\d)_\d{5}_roads\.zip", year),
    "CEN-ACS-BUILT": named(r"acsdt5y(20\d\d)-b25034\.dat", lambda last: f"{last - 4}/{last}"),
    "TRN-06": named(r"(?:PublicUseWaybillSample)?(20\d\d)(?:-STB-Waybill-Reference-Guide\.pdf|\.zip)", year),
    "AMS-TRUCK": truck_rates, "AMS-BARGE": rates("price_per_ton"),
}


def wanting(manifest):
    """The captures without a reporting period, one for each digest."""
    out = {}
    for row in manifest:
        if row["schema"] == capture.SCHEMA and row.get("sha256") and not row.get("valid_period"):
            out.setdefault(row["sha256"], row)
    return out


def at_hand(row):
    path = ROOT / row["path"] if row["store"] == "repo" else capture.objects.find(row)
    return path if path and path.is_file() else None


def line(row, path):
    source = row["source_id"]
    if source not in READERS:
        raise ValueError(f"no reader for {source}; add one to READERS")
    covers, read_from = READERS[source](source, path.name, path)
    return {"covers": covers, "read_from": read_from, "sha256": row["sha256"], "source_id": source}


def attempt(row, path):
    """The line for a file, or what is wrong with it."""
    try:
        return line(row, path)
    except (ValueError, KeyError, IndexError, UnicodeDecodeError, zipfile.BadZipFile) as error:
        return str(error)


def run(write, everything):
    """The exit code and what to say. A write reads only the files that have no line yet, unless `everything`."""
    wanted = wanting(capture.mis.pl.parse_json(text) for text in capture.MANIFEST.read_bytes().splitlines())
    out = ROOT / OUT
    kept = {row["sha256"]: row for row in map(json.loads, out.read_text().splitlines())} if out.exists() else {}
    lost = {json.loads(text)["sha256"] for text in capture.objects.LOSSES.read_text().splitlines()}
    # A file that was gone before anybody read its period has no line, and never will.
    wanted = {digest: row for digest, row in wanted.items() if digest in kept or digest not in lost}
    paths, unread, bad = {}, [], []
    for digest, row in wanted.items():
        path = at_hand(row)
        known = write and digest in kept or row["source_id"] in BIG and not write
        if path and (everything or not known):
            paths[digest] = path
        elif digest in kept:
            unread.append(row["source_id"])
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        read = dict(zip(paths, pool.map(lambda digest: attempt(wanted[digest], paths[digest]), paths)))
    for digest, row in wanted.items():
        label = f"{row['source_id']} {pathlib.PurePath(row['path']).name} {digest[:12]}"
        found = read.get(digest)
        if isinstance(found, str):
            bad.append(f"{label}: {found}")
        elif found is None and digest not in kept:
            bad.append(f"{label}: has no line, and the file was not read")
        elif found and not write and kept.get(digest) != found:
            bad.append(f"{label}: the file says {found}, {OUT} says {kept.get(digest)}")
    bad += [f"{digest[:12]}: a line without a capture" for digest in sorted(kept.keys() - wanted.keys())]
    if write and not bad:
        lines = (read.get(digest) or kept[digest] for digest in wanted)
        out.write_text("".join(json.dumps(found, sort_keys=True) + "\n" for found in lines))
    return 8 if bad else 0, [*bad, f"{len(wanted)} files without a period in the manifest; {len(read)} read now, "
                             f"{len(unread)} not: {sorted(unread)}",
                             f"sha256 {hashlib.sha256(out.read_bytes()).hexdigest()}" if out.exists() else "no table"]


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    how = a.add_mutually_exclusive_group(required=True)
    how.add_argument("--write", action="store_true", help="add a line for each file that has none")
    how.add_argument("--check", action="store_true")
    a.add_argument("--all", action="store_true", help="read every file at hand: about a minute")
    args = a.parse_args()
    code, said = run(args.write, args.all)
    print("\n".join(said))
    return code


if __name__ == "__main__":
    sys.exit(main())
