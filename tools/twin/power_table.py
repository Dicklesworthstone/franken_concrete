#!/usr/bin/env python3
"""Build archive/twin/power.json: what electricity cost in California, hour by hour (plan §44.54, BD-141).

    python3 -I tools/twin/power_table.py --check | --write | --fetch | --answers

California's grid operator sells the next day's electricity in an auction. Its prices for all 24 hours are published
early in the afternoon before, for free. This program reads them for two areas: `south`, where Southern California
Edison delivers, and `north`, where Pacific Gas and Electric does. `fconc mill year` runs a mill on them.

- A price is the wholesale price of the energy alone, in whole cents per MWh. A plant's bill also has charges for the
  wires and for its highest load, and most plants do not buy at these prices.
- `days`: for each day the prices of its hours in order. A day has 23 when the clocks go forward and 25 when they go
  back. Nothing is left out or filled in: `read` stops at a missing hour.
- `by_year`: what the prices were like, with the mean at each hour of the day.

`--fetch` asks the operator for what is missing in `~/.local/share/franken_concrete/caiso-oasis`, 28 days at a time with
12 seconds between the requests; it answers for 31 days at most and has nothing before autumn 2023. `--write` needs
those files. Without them `--check` holds the table only to itself. `--answers` works out with
`crates/fconc-world/reference/mill_hours.py` what `fconc mill year` must say, which takes some minutes.
"""

import argparse
import concurrent.futures
import csv
import datetime
import functools
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import sys
import time
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parents[2]
RAW = Path.home() / ".local/share/franken_concrete/caiso-oasis"
TABLE, ANSWERS = ROOT / "archive/twin/power.json", ROOT / "fixtures/twin/mill_answers.json"
AREAS = (
    ("south", "DLAP_SCE-APND", "Southern California Edison"),
    ("north", "DLAP_PGAE-APND", "Pacific Gas and Electric"),
)
FIRST, LAST = datetime.date(2023, 10, 4), datetime.date(2026, 12, 20)
TOLD_FROM = datetime.date(2025, 1, 1)  # the settings of the plans were chosen on the days before
PIECE, PAUSE_S = datetime.timedelta(days=28), 12
ORIGIN = datetime.date(2023, 10, 3)
AGENT = "Mozilla/5.0 (compatible; first-print-capture/0.1)"
PLAYS = 5
HOUR = datetime.timedelta(hours=1)


class Refusal(Exception):
    pass


def half_up(a, b):
    return (2 * a + b) // (2 * b)


def cents(word):
    """Whole cents of a price in dollars; halves go up."""
    whole, _, part = word.lstrip("-").partition(".")
    size = int(whole or "0") * 100_000 + int(part.ljust(5, "0")[:5])
    return half_up(-size if word.startswith("-") else size, 1000)


def fetch(today):
    RAW.mkdir(parents=True, exist_ok=True)
    start, asked = ORIGIN, False
    while start + PIECE <= today + datetime.timedelta(days=1):
        end = start + PIECE
        path = RAW / f"dam_{start}.zip"
        if not path.exists():
            if asked:
                time.sleep(PAUSE_S)
            asked = True
            nodes = ",".join(node for _, node, _ in AREAS)
            url = (
                "https://oasis.caiso.com/oasisapi/SingleZip?resultformat=6&queryname=PRC_LMP&version=12&"
                f"market_run_id=DAM&startdatetime={start:%Y%m%d}T08:00-0000&enddatetime={end:%Y%m%d}T08:00-0000&"
                f"node={nodes}"
            )
            request = urllib.request.Request(url, headers={"User-Agent": AGENT})
            with urllib.request.urlopen(request, timeout=90) as answer:
                body = answer.read()
            text = unpacked(body)
            if ",LMP_PRC," not in text:
                raise Refusal(f"no prices from {start} on: {text[-400:]}")
            path.write_bytes(body)
        start = end


def unpacked(body):
    inside = zipfile.ZipFile(io.BytesIO(body))
    return inside.read(inside.namelist()[0]).decode("utf-8")


def read(paths):
    """{area: {day: [cents of each hour]}} for the days from FIRST to LAST, and the files' own digests."""
    names = {node: area for area, node, _ in AREAS}
    found, digests = {area: {} for area, _, _ in AREAS}, []
    for path in paths:
        body = path.read_bytes()
        digests.append(f"{path.name} {hashlib.sha256(body).hexdigest()}\n")
        for row in csv.DictReader(io.StringIO(unpacked(body))):
            if row["LMP_TYPE"] != "LMP" or row["MARKET_RUN_ID"] != "DAM" or row["NODE"] not in names:
                continue
            at = datetime.datetime.fromisoformat(row["INTERVALSTARTTIME_GMT"])
            price = (row["OPR_DT"], cents(row["MW"]))
            if found[names[row["NODE"]]].setdefault(at, price) != price:
                raise Refusal(f"{path.name} has another price for {at}")
    days = {}
    for area, hours in found.items():
        days[area], order = {}, sorted(hours)
        for before, at in zip([None, *order], order):
            if before is not None and at - before != HOUR:
                raise Refusal(f"no price in {area} between {before} and {at}")
            day, price = hours[at]
            if FIRST.isoformat() <= day <= LAST.isoformat():
                days[area].setdefault(day, []).append(price)
        whole = (LAST - FIRST).days + 1
        if len(days[area]) != whole or any(len(row) not in (23, 24, 25) for row in days[area].values()):
            raise Refusal(f"{area} does not have {whole} whole days")
    return days, digests


def dollars(amount):
    """Hundredths as a number with two decimals."""
    return f"{'-' if amount < 0 else ''}{abs(amount) // 100}.{abs(amount) % 100:02}"


def tenths(part, whole):
    tenth = half_up(1000 * part, whole)
    return f"{tenth // 10}.{tenth % 10}"


def by_year(days):
    rows = []
    for area, _, _ in AREAS:
        for year in sorted({day[:4] for day in days[area]}):
            chosen = [row for day, row in days[area].items() if day[:4] == year]
            every = [price for row in chosen for price in row]
            at = [[row[hour] for row in chosen if hour < len(row)] for hour in range(24)]
            rows.append({
                "area": area,
                "year": year,
                "hours": str(len(every)),
                "mean_usd_per_mwh": dollars(half_up(sum(every), len(every))),
                "below_zero_percent": tenths(sum(price < 0 for price in every), len(every)),
                "lowest": dollars(min(every)),
                "highest": dollars(max(every)),
                "by_hour_usd_per_mwh": [str(half_up(sum(prices), 100 * len(prices))) for prices in at],
            })
    return rows


def build(paths):
    days, digests = read(paths)
    end = datetime.datetime.combine(LAST, datetime.time(), datetime.timezone.utc)
    return {
        "schema": "fconc.twin-power.v1",
        "last_evidence_us": str(int(end.timestamp()) * 1_000_000),
        "credit": "California ISO, Open Access Same-Time Information System, day-ahead locational marginal prices, "
                  "https://oasis.caiso.com; the California ISO endorses nothing here",
        "sources": {
            "report": "PRC_LMP, market run DAM, version 12",
            "files": str(len(digests)),
            "sha256_of_the_files_names_and_digests": hashlib.sha256("".join(digests).encode()).hexdigest(),
            "first_day": FIRST.isoformat(),
            "last_day": LAST.isoformat(),
            "told_from": TOLD_FROM.isoformat(),
        },
        "areas": [{"area": area, "node": node, "delivers": utility} for area, node, utility in AREAS],
        "by_year": by_year(days),
        "days": [[area, day, " ".join(map(str, row))] for area, _, _ in AREAS for day, row in days[area].items()],
    }


def encode(table):
    """One line for each entry of a list, so that a change is easy to see."""
    parts = []
    for key, value in table.items():
        if isinstance(value, list):
            lines = ",\n".join(json.dumps(row, ensure_ascii=False) for row in value)
            parts.append(f"{json.dumps(key)}: [\n{lines}\n]")
        else:
            parts.append(f"{json.dumps(key)}: {json.dumps(value, ensure_ascii=False)}")
    return ("{\n" + ",\n".join(parts) + "\n}\n").encode()


def days_of(table):
    days = {area: {} for area, _, _ in AREAS}
    for area, day, row in table["days"]:
        days[area][day] = [int(price) for price in row.split()]
    return days


def reference():
    path = ROOT / "crates/fconc-world/reference/mill_hours.py"
    spec = importlib.util.spec_from_file_location("mill_hours", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    module.draw = functools.lru_cache(maxsize=None)(module.draw)
    return module


WAYS = {"until_full": "full", "timetable": "timetable", "planned": "ahead", "all_known": "told"}
USUAL = {"area": "south", "busy-percent": "75", "silo-days": "3", "mill-kw": "6000", "start-usd": "200",
         "stops-apart-hours": "100", "stop-hours": "6"}
ASKED = (
    {},
    {"area": "north", "busy-percent": "60", "silo-days": "1", "mill-kw": "3500", "start-usd": "0"},
    {"busy-percent": "85", "silo-days": "7", "start-usd": "1000", "stops-apart-hours": "40", "stop-hours": "3"},
)


def spans(table, area):
    """Prices, the hour of the day of each, and where the told days begin."""
    prices, clock, begin = [], [], None
    for day, row in days_of(table)[area].items():
        if day == table["sources"]["told_from"]:
            begin = len(prices)
        prices += row
        clock += range(len(row))
    return prices, clock, begin


def signed_tenths(part, whole):
    """A change in percent with one decimal; `whole` is above 0."""
    tenth = half_up(1000 * part, whole)
    return f"{'-' if tenth < 0 else ''}{abs(tenth) // 10}.{abs(tenth) % 10}"


def told(played, share, kw, mean):
    """What a way's plays come to: money with the silo's change at the mean price, for each MWh that was needed."""
    high = share * 24 * played["days"]
    spent = sum(p["spent"] * 100 + (high // 2 - p["level"]) * kw * mean for p in played["plays"])
    drawn = sum(share * p["hours"] - p["short"] for p in played["plays"])
    return spent, drawn


def answer(table, asked, module=None):
    module = module or reference()
    given = {**USUAL, **asked}
    prices, clock, begin = spans(table, given["area"])
    share, days, kw = (int(given[key]) for key in ("busy-percent", "silo-days", "mill-kw"))
    start, gap, repair = int(given["start-usd"]) * 100_000, int(given["stops-apart-hours"]), int(given["stop-hours"])
    after = prices[begin:]
    mean, hours = half_up(sum(after), len(after)), len(after)
    rows, first = [], None
    for name, way in WAYS.items():
        plays = [module.year(prices, clock, begin, way, share, days, kw, start, seed, gap, repair)
                 for seed in range(PLAYS)]
        spent, drawn = told({"plays": plays, "days": days}, share, kw, mean)
        # Thousandths of a cent for hundredths of an hour at `kw`: 100 * cents per MWh, times kw.
        usd, needed = half_up(spent, drawn * kw), sum(share * p["hours"] for p in plays)
        first = first or (spent, drawn)
        rows.append({
            "way": name,
            "usd_per_mwh": dollars(usd),
            "against_until_full_percent": signed_tenths(spent * first[1] - first[0] * drawn, first[0] * drawn),
            "usd_a_year": str(half_up(spent * 8760, 100 * 100_000 * hours * PLAYS)),
            "starts_a_year": str(half_up(sum(p["starts"] for p in plays) * 8760, hours * PLAYS)),
            "not_delivered_percent": dollars(half_up(10_000 * sum(p["short"] for p in plays), needed)),
        })
    return {
        **{key.replace("-", "_"): value for key, value in given.items()},
        "hours": str(hours),
        "plays": str(PLAYS),
        "mean_price_usd_per_mwh": dollars(mean),
        "timetable_stands": [str(hour) for hour in sorted(module.standing(prices[:begin], clock[:begin], share))],
        "ways": rows,
    }


def work(number):
    return answer(json.loads(TABLE.read_bytes()), ASKED[number])


def answers():
    with concurrent.futures.ProcessPoolExecutor(3) as pool:
        found = list(pool.map(work, range(len(ASKED))))
    rows = [{"args": [w for key, value in asked.items() for w in (f"--{key}", value)], "data": data}
            for asked, data in zip(ASKED, found)]
    return ("[\n" + ",\n".join(json.dumps(row) for row in rows) + "\n]\n").encode()


def itself(table):
    """The table held to itself, on a machine without the operator's files."""
    days = days_of(table)
    whole = [(FIRST + datetime.timedelta(days=n)).isoformat() for n in range((LAST - FIRST).days + 1)]
    if any(list(days[area]) != whole for area, _, _ in AREAS):
        raise Refusal("a day is missing")
    if by_year(days) != table["by_year"]:
        raise Refusal("by_year is not what days gives")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0], allow_abbrev=False)
    group = parser.add_mutually_exclusive_group(required=True)
    for name in ("check", "write", "fetch", "answers"):
        group.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.fetch:
        fetch(datetime.date.today())
        return
    if args.answers:
        ANSWERS.write_bytes(answers())
        return
    paths = sorted(RAW.glob("dam_20??-??-??.zip"))
    if paths and paths[-1].name >= f"dam_{LAST - PIECE}.zip":
        data = encode(build(paths))
        if args.write:
            TABLE.write_bytes(data)
        elif data != TABLE.read_bytes():
            raise Refusal(f"{TABLE} is not what the operator's files give; run --write")
        said = f"from {len(paths)} files"
    elif args.write:
        raise Refusal(f"the operator's files are not in {RAW}; run --fetch")
    else:
        said = "held to itself; the operator's files are not on this machine"
    itself(json.loads(TABLE.read_bytes()))
    digest = hashlib.sha256(TABLE.read_bytes()).hexdigest()
    print(f"{TABLE.relative_to(ROOT)}: {len(TABLE.read_bytes())} bytes, sha256 {digest}, {said}")


if __name__ == "__main__":
    try:
        main()
    except Refusal as e:
        sys.exit(f"power_table: {e}")
