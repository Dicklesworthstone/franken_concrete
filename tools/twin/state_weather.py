#!/usr/bin/env python3
"""Rain and cold on the working days of every month since 2004, state by state (forecast lanes on cement; twin demand).

    python3 -I tools/twin/state_weather.py fetch      ask NOAA what changed, load that, write the table (under a minute)
    python3 -I tools/twin/state_weather.py check      the table is what the loaded files give; needs the object store
    python3 -I tools/twin/state_weather.py show Texas 2026-05

The source is NOAA's nClimGrid-Daily: the daily mean of rain and of the lowest and highest temperature over each of the
48 contiguous states. It is modified here. For each month and state this keeps two sums over the working days:
- `rain`: millimetres of rain, counting at most 25 on a day, in hundredths;
- `cold`: degrees Celsius by which the day's mean (of lowest and highest) stays below 5, in two-hundredths.

A working day is a Monday to Friday that is no holiday (`holidays`). The mean over a state counts empty land as much as
a city; weighting by where people live made the cement forecast only 2% better and needs seventy times the data.

NOAA first posts a month as preliminary, within a few days of its end, and later as scaled to its monthly series. The
scaled file is used once it exists. A preliminary file can lack the month's last days (July 2026 lacks five); the
working days it holds then stand for all. NOAA may issue any file again, so the table names each file by its SHA-256 and
by the time NOAA put on it. The files, about 14 MB, stay in the local object store.
"""

import concurrent.futures as cf
import datetime as dt
from decimal import Decimal
import hashlib
import json
from pathlib import Path
import re
import sys
import urllib.request

ROOT = Path(__file__).resolve().parents[2]
TABLE = ROOT / "archive/twin/state-weather.jsonl"
STORE = Path.home() / ".local/share/franken_concrete/objects"
SOURCE = "NOAA-NCLIMGRID"
URL = "https://noaa-nclimgrid-daily-pds.s3.amazonaws.com/"
FOLDER = "access/averages"
AGENT = "Mozilla/5.0 (compatible; first-print-capture/0.1)"
SCHEMA = "STATE-WEATHER-1"
ELEMENTS = ("prcp", "tmin", "tmax")
FIRST = 2004
STATES = 48
MOST_RAIN, MILD = 2500, 1000  # 25 mm in hundredths; twice 5 degrees in hundredths
MOST_LACKING = 7  # days that a preliminary month may lack at its end
NONE = Decimal("-999.99")


# --- the calendar -----------------------------------------------------------------------------------------------------


def holidays(year):
    """The days off of a year: New Year, Memorial Day, 4 July, Labor Day, Thanksgiving and the day after, Christmas.

    A fixed one that falls on a Saturday is kept on the Friday before, on a Sunday on the Monday after. So the New Year
    of the next year can add 31 December."""
    day, week = dt.date, dt.timedelta(7)
    last_of_may, first_of_sep, first_of_nov = day(year, 5, 31), day(year, 9, 1), day(year, 11, 1)
    thanks = first_of_nov + dt.timedelta((3 - first_of_nov.weekday()) % 7) + 3 * week
    out = {last_of_may - dt.timedelta(last_of_may.weekday()),
           first_of_sep + dt.timedelta(-first_of_sep.weekday() % 7), thanks, thanks + dt.timedelta(1)}
    for fixed in (day(year, 1, 1), day(year, 7, 4), day(year, 12, 25), day(year + 1, 1, 1)):
        out.add(fixed + dt.timedelta({5: -1, 6: 1}.get(fixed.weekday(), 0)))
    return {d for d in out if d.year == year}


def days(month):
    """(working days, Saturdays that are no holiday) of a month YYYY-MM, as numbers of the day from 0."""
    first = dt.date.fromisoformat(month + "-01")
    off, work, saturdays, day = holidays(first.year), [], [], first
    while day.month == first.month:
        if day not in off and day.weekday() < 6:
            (work if day.weekday() < 5 else saturdays).append(day.day - 1)
        day += dt.timedelta(1)
    return work, saturdays


# --- one month --------------------------------------------------------------------------------------------------------


def cells(raw, element, month):
    """{state: [its value on each day, in hundredths]} of one file, up to the last day that it holds."""
    out, first = {}, dt.date.fromisoformat(month + "-01")
    length = ((first + dt.timedelta(31)).replace(day=1) - first).days
    for line in raw.decode("ascii").splitlines():
        kind, code, name, year, number, what, *values = (c.strip() for c in line.split(","))
        if (kind, f"{year}-{int(number):02}", what.lower()) != ("ste", month, element) or len(values) != 31:
            raise ValueError(f"{element} {month}: unexpected row {line[:40]!r}")
        got = [Decimal(v) for v in values]
        held = got.index(NONE) if NONE in got else 31
        if name in out or held > length or any(v != NONE for v in got[held:]):
            raise ValueError(f"{element} {month}: {name} is there twice or lacks a day in between")
        out[name] = [int(v * 100) for v in got[:held]]
        if any(Decimal(h) / 100 != v for h, v in zip(out[name], got)):
            raise ValueError(f"{element} {month}: {name} has more than two decimals")
    if len(out) != STATES or len({len(v) for v in out.values()}) != 1:
        raise ValueError(f"{element} {month}: {len(out)} states, or some end earlier than others")
    return out, length - len(next(iter(out.values())))


def sums(raws, month):
    """({state: rain}, {state: cold}, days missing at the end) over the month's working days.

    Where the files end early, the working days that they hold stand for all: the sums grow in proportion."""
    (rain, lacks), (low, less), (high, least) = (cells(raw, e, month) for raw, e in zip(raws, ELEMENTS))
    if not rain.keys() == low.keys() == high.keys() or not lacks == less == least:
        raise ValueError(f"{month}: the three files differ in their states or days")
    work = days(month)[0]
    held = [d for d in work if d < len(next(iter(rain.values())))]
    if lacks > MOST_LACKING:
        raise ValueError(f"{month}: the files lack {lacks} days")

    def whole(value):
        return (value * len(work) + len(held) // 2) // len(held)

    return ({s: whole(sum(min(max(rain[s][d], 0), MOST_RAIN) for d in held)) for s in sorted(rain)},
            {s: whole(sum(max(MILD - low[s][d] - high[s][d], 0) for d in held)) for s in sorted(rain)}, lacks)


# --- the table --------------------------------------------------------------------------------------------------------


def row(month, files, raws):
    rain, cold, lacks = sums(raws, month)
    status = files[0]["name"].rpartition("-")[2][:-4]
    if lacks and status != "prelim":
        raise ValueError(f"{month}: a final file lacks {lacks} days")
    return {"month": month, "status": status, "lacks_days": lacks, "files": files, "rain": rain, "cold": cold}


def read(path=TABLE):
    """{month: row}, checked for form and for gaps."""
    head, *lines = map(json.loads, path.read_text().splitlines())
    if head.get("schema") != SCHEMA:
        raise ValueError(f"{path.name} is no {SCHEMA}")
    out = {r["month"]: r for r in lines}
    if list(out) != months(FIRST, max(out)) or len(out) != len(lines):
        raise ValueError(f"{path.name} lacks a month or repeats one")
    return out


def months(first_year, last):
    year, number = map(int, last.split("-"))
    return [f"{y}-{m:02}" for y in range(first_year, year + 1) for m in range(1, 13) if (y, m) <= (year, number)]


def encode(rows):
    head = {"schema": SCHEMA, "source": SOURCE, "url": URL + FOLDER, "unit": {"rain": "0.01 mm", "cold": "0.005 K d"},
            "note": "Modified by this project: sums over working days of NOAA's daily state averages. "
                    "NOAA does not endorse them."}
    return "".join(json.dumps(r, separators=(",", ":")) + "\n" for r in (head, *rows))


def stored(file):
    raw = (STORE / file["sha256"] / file["name"]).read_bytes()
    if hashlib.sha256(raw).hexdigest() != file["sha256"]:
        raise ValueError(f"{file['name']}: the stored file has other bytes")
    return raw


# --- NOAA -------------------------------------------------------------------------------------------------------------


def get(url):
    with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": AGENT}), timeout=60) as answer:
        return answer.read()


def listing(year):
    """{(month, element): (name, time NOAA put on it)}, the scaled file where there is one."""
    text, found = get(f"{URL}?list-type=2&prefix={FOLDER}/{year}/&max-keys=1000").decode(), {}
    if "<IsTruncated>false" not in text:
        raise ValueError(f"the listing of {year} is cut off")
    for name, when in re.findall(r"<Key>[^<]*/([^/<]*)</Key><LastModified>([^<]*)<", text):
        m = re.fullmatch(r"(prcp|tmin|tmax)-([0-9]{4})([0-9]{2})-ste-(prelim|scaled)\.csv", name)
        if m and (m[4] == "scaled" or (f"{m[2]}-{m[3]}", m[1]) not in found):
            found[f"{m[2]}-{m[3]}", m[1]] = (name, when)
    return found


def fetch(today):
    """The new table's rows, how many files were loaded, and the months still open. Loads only what NOAA changed."""
    old = read() if TABLE.is_file() else {}
    with cf.ThreadPoolExecutor(6) as pool:
        found = {k: v for part in pool.map(listing, range(FIRST, today.year + 1)) for k, v in part.items()}
        have = {(f["name"], f["last_modified"]): f for r in old.values() for f in r["files"]}
        last = f"{today.year}-{today.month:02}"
        whole = [m for m in sorted({m for m, _ in found}) if m < last and all((m, e) in found for e in ELEMENTS)
                 and len({found[m, e][0][-10:] for e in ELEMENTS}) == 1]

        def one(item):
            name, when = item
            if item in have:
                return have[item], 0
            raw = get(f"{URL}{FOLDER}/{name[5:9]}/{name}")
            file = {"name": name, "sha256": hashlib.sha256(raw).hexdigest(), "bytes": len(raw), "last_modified": when,
                    "fetched_at": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")}
            path = STORE / file["sha256"] / name
            if not path.is_file():
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(raw)
            return file, 1

        got = list(pool.map(one, [found[m, e] for m in whole for e in ELEMENTS]))
    rows = []
    for i, month in enumerate(whole):
        files = [file for file, _ in got[3 * i:3 * i + 3]]
        same = month in old and old[month]["files"] == files
        rows.append(old[month] if same else row(month, files, [stored(f) for f in files]))
    return rows, sum(n for _, n in got)


def main(argv):
    if argv == ["fetch"]:
        rows, loaded = fetch(dt.datetime.now(dt.timezone.utc).date())
        TABLE.write_text(encode(rows))
        print(json.dumps({"months": len(read()), "through": rows[-1]["month"], "files_loaded": loaded,
                          "preliminary": {r["month"]: r["lacks_days"] for r in rows if r["status"] == "prelim"}}))
    elif argv == ["check"]:
        rows = read()
        again = encode([row(m, r["files"], [stored(f) for f in r["files"]]) for m, r in rows.items()])
        if again != TABLE.read_text():  # a changed rule or a changed file
            raise ValueError("the table is not what the stored files give")
        print(f"{len(rows)} months of {STATES} states recomputed from {3 * len(rows)} files")
    elif len(argv) == 3 and argv[0] == "show":
        r, (work, saturdays) = read()[argv[2]], days(argv[2])
        print(json.dumps({"state": argv[1], "month": argv[2], "status": r["status"], "working_days": len(work),
                          "saturdays": len(saturdays), "rain_mm": r["rain"][argv[1]] / 100,
                          "cold_degree_days_below_5C": r["cold"][argv[1]] / 200}))
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except (OSError, ValueError, KeyError) as err:
        sys.exit(f"state_weather: {err!r}")
