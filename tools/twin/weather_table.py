#!/usr/bin/env python3
"""Build archive/twin/weather.json: the measured weather of 2023 at each US cement plant (plan §44.25, BD-112).

    python3 -I tools/twin/weather_table.py --check | --write | --extract | --fetch

Each plant gets the nearest station whose year is complete: at least 95% of the hours of 2023 have a good reading of
temperature, of dew point and of wind, and the dew point is steady. The readings come from NOAA's Global Historical
Climatology Network, hourly (NOAA-GHCNH). They are modified here: one reading is kept for each hour, and the rest of
each file is left out.

`archive/twin/weather/<station>.txt` has a line for each day of 2023 and on it 24 hours, 00 to 23 UTC. An hour is
`temperature,dew point,wind` in tenths of a degree Celsius and tenths of a metre a second, and `-` where there is no
good reading. The reading is the good one nearest to the full hour, from 30 minutes before it up to 30 minutes after;
of two equally near, the first in the file. Each quantity is chosen for itself.

A good reading is one that NOAA passed, less the wrong ones that NOAA's checks let through. `misread` counts those:
- a value that no weather in the United States has;
- a temperature or dew point more than 1 C from the whole degrees in the text of the same report: 170.0 beside `17/04`;
- both, where the dew point is more than 1 C above the temperature: 3.0 and 19.0, from a report that lost a digit;
- both, where the temperature is more than 20 C from the middle of the six hours around it: 0.0 and 0.0 on an August
  morning, from a station under repair.

`dew_jumps` counts the hours whose dew point is more than 10 C from the middle of the six hours around it. Dry fronts do
that a few times a year. At Manti, Utah, it happened 150 times, because the sensor was failing, so a station with more
than 87 (1% of the hours) counts as incomplete.

`archive/twin/extract-weather/stations.csv` lists every station whose file was examined, with the digest of that file.
Those are the nearest to each plant for which NOAA's inventory has 600 or more records in every month of 2023, taken in
order of distance until one was complete. Many of the nearer ones measure only rain.

`utc_offset_h` is local standard time less UTC. Most stations state it in their own remarks. For the others it is the
zone in which 49 CFR part 71 puts their county. It decides only which hours make up a month in `months`; the hourly
files are in UTC. `cold_h` counts the hours at or below 40 F and `hot_h` those above 90 F, the limits that the rules
for concrete on the road use (`crates/fconc-world/src/load.rs`). Hours without a reading are in no count and no mean.

`--extract` reads NOAA's files, 1.8 GB, from `~/.local/share/franken_concrete/ghcnh-2023`; `--fetch` downloads them
again and refuses one whose digest has changed.
"""

import argparse
import csv
import datetime
from decimal import ROUND_HALF_EVEN, Decimal
import hashlib
import importlib.util
import json
import multiprocessing
from pathlib import Path
import re
import statistics
import sys
import urllib.request

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("plant_table", HERE / "plant_table.py")
pt = importlib.util.module_from_spec(spec)
sys.modules["plant_table"] = pt
spec.loader.exec_module(pt)

ROOT, Refusal = pt.ROOT, pt.Refusal
TABLE = ROOT / "archive/twin/weather.json"
HOURLY = ROOT / "archive/twin/weather"
STATIONS = ROOT / "archive/twin/extract-weather/stations.csv"
RAW = Path.home() / ".local/share/franken_concrete/ghcnh-2023"
URL = "https://noaa-ghcnh-pds.s3.us-east-1.amazonaws.com/hourly/access/by-year/2023/psv/"
CAPTURED = "2026-12-24T22:20:45Z"  # when the last file had been downloaded
YEAR = 2023
DAYS = 365
HOURS = 24 * DAYS
ENOUGH = HOURS * 95 // 100
FIELDS = ("temperature", "dew_point_temperature", "wind_speed")
NAMES = ("temperature", "dew_point", "wind")
MOST_JUMPS = HOURS // 100
MOST_MISREAD = 100  # of a station's 30,000 or so readings; more would mean that the layout has changed
# Tenths. A reading outside these is not weather in the United States.
LIMITS = ((-650, 600), (-750, 400), (0, 1000))
# The passing codes of NOAA's Table 3, by the source of the reading. `A` was flagged as suspect and accepted as good.
CODES = {**dict.fromkeys(("313", "314", "315", "322", "335", "343", "344", "346"), set("01459A")),
         **dict.fromkeys(("220", "221", "222", "223", "347", "348"), set("01"))}
# The remark of a routine report opens with local standard time.
CLOCK = re.compile(r"MET\d{3}(\d\d)/(\d\d)/(\d\d) (\d\d):(\d\d):\d\d")
# Temperature and dew point in the text of a report, before its altimeter setting: `17/M04 A3005`.
GROUP = re.compile(r" (M?\d\d)/(M?\d\d)? A\d{4}")
# Stations whose files never state local time: the county they stand in, and its zone in 49 CFR part 71.
BY_COUNTY = {
    "USI0000K1V6": ("Fremont County, Colorado", -7), "USI0000K41U": ("Sanpete County, Utah", -7),
    "USI0000KAVQ": ("Pima County, Arizona", -7), "USI0000KDKX": ("Knox County, Tennessee", -5),
    "USI0000KLCQ": ("Columbia County, Florida", -5), "USI0000KPLR": ("St. Clair County, Alabama", -6),
    "USL000LPNM4": ("Alpena County, Michigan", -5), "USW00093823": ("Vigo County, Indiana", -5),
}
COLUMNS = ("station", "name", "latitude", "longitude", "elevation_m", "utc_offset_h", "offset_from",
           "temperature_h", "dew_point_h", "wind_h", "misread", "dew_jumps", "bytes",
           "sha256")
CREDIT = ("NOAA National Centers for Environmental Information, Global Historical Climatology Network hourly (GHCNh); "
          "modified: one reading an hour. NOAA has not reviewed or endorsed this table")


def file_name(station):
    return f"GHCNh_{station}_{YEAR}.psv"


def tenths(text, whose):
    """A decimal number as whole tenths."""
    value = Decimal(text) * 10
    if value != value.to_integral_value():
        raise Refusal(f"{whose}: {text!r} is not a whole number of tenths")
    return int(value)


def plausible(k, value, group):
    """Is quantity `k`, in tenths, weather that can be, and within 1 C of the report's own text?"""
    said = group[k + 1] if group and k < 2 else None
    return LIMITS[k][0] <= value <= LIMITS[k][1] and (
        said is None or abs(value - 10 * int(said.replace("M", "-"))) <= 10)


def far_from_its_hours(series, hour, most):
    """Is this hour's value more than `most` tenths from the middle of the six hours around it?"""
    around = [series[h] for h in range(max(0, hour - 3), min(HOURS, hour + 4)) if h != hour and series[h] is not None]
    return series[hour] is not None and len(around) >= 3 and abs(series[hour] - statistics.median(around)) > most


def read_station(path):
    """(facts of the station, its year as `read_hourly` gives it) from one of NOAA's files."""
    start = datetime.datetime(YEAR, 1, 1)
    best, offsets, place, misread = {}, set(), None, 0
    with open(path, encoding="utf-8", newline="\n") as f:
        head = {name: i for i, name in enumerate(f.readline().rstrip("\r\n").split("|"))}
        when = [head[k] for k in ("Year", "Month", "Day", "Hour", "Minute")]
        where = [head[k] for k in ("STATION", "Station_name", "LATITUDE", "LONGITUDE", "ELEVATION")]
        values = [(head[v], head[v + "_Quality_Code"], head[v + "_Source_Code"]) for v in FIELDS]
        remarks = head["REM"] if "REM" in head else head["remarks"]
        for n, line in enumerate(f, 2):
            r = line.rstrip("\r\n").split("|")
            if len(r) != len(head):
                raise Refusal(f"{path.name} line {n} has {len(r)} fields, not {len(head)}")
            at = datetime.datetime(*(int(r[i]) for i in when))
            minutes = int((at - start).total_seconds()) // 60
            hour = (minutes + 30) // 60
            here = [r[i] for i in where]
            if place is None:
                place = here
            elif here != place:
                raise Refusal(f"{path.name} line {n} describes another station: {here}")
            group, away = GROUP.search(r[remarks]), abs(minutes - 60 * hour)
            passed = {k: tenths(r[value], f"{path.name} line {n}") for k, (value, code, origin) in enumerate(values)
                      if r[value] and (r[code] == "" or r[code] in CODES.get(r[origin], ""))}
            good = {k: v for k, v in passed.items() if plausible(k, v, group)}
            if 0 in good and 1 in good and good[1] - good[0] > 10:
                del good[0], good[1]
            misread += len(passed) - len(good)
            for k, reading in good.items():
                if 0 <= hour < HOURS and ((hour, k) not in best or away < best[hour, k][0]):
                    best[hour, k] = away, reading
            if m := CLOCK.search(r[remarks]):
                month, day, year, h, minute = map(int, m.groups())
                local = datetime.datetime(2000 + year, month, day, h, minute)
                offsets.add(round((local - at).total_seconds() / 3600))
    if misread > MOST_MISREAD:
        raise Refusal(f"{path.name} has {misread} readings that cannot be right")
    station = place[0]
    if station in BY_COUNTY and not offsets:
        county, offset = BY_COUNTY[station]
        clock = offset, f"49 CFR part 71, {county}"
    elif len(offsets) == 1 and station not in BY_COUNTY:
        clock = offsets.pop(), "the station's remarks"
    elif not offsets:
        clock = None, ""
    else:
        raise Refusal(f"{path.name} states local time as UTC {sorted(offsets)}")
    warm, dew, wind = ([best[h, k][1] if (h, k) in best else None for h in range(HOURS)] for k in range(3))
    for hour in [h for h in range(HOURS) if far_from_its_hours(warm, h, 200)]:
        misread += 1 + (dew[hour] is not None)
        warm[hour] = dew[hour] = None
    jumps = sum(far_from_its_hours(dew, h, 100) for h in range(HOURS))
    counts = [sum(v is not None for v in series) for series in (warm, dew, wind)]
    facts = [station, " ".join(place[1].split()), *place[2:], *clock, *counts, misread, jumps,
             path.stat().st_size, pt.sha256(path)]
    return dict(zip(COLUMNS, ("" if v is None else str(v) for v in facts))), list(zip(warm, dew, wind))


def complete(facts):
    return all(int(facts[f"{name}_h"]) >= ENOUGH for name in NAMES) and int(facts["dew_jumps"]) <= MOST_JUMPS


def hourly_text(hours):
    """One station's year, as the module describes it."""
    def cell(hour):
        return ",".join("-" if v is None else str(v) for v in hours[hour])

    first = datetime.date(YEAR, 1, 1)
    return "".join(f"{first + datetime.timedelta(days=d)} " + " ".join(cell(24 * d + h) for h in range(24)) + "\n"
                   for d in range(DAYS))


def read_hourly(path):
    """[(temperature, dew point, wind) of each hour of the year]; refuses a file of any other shape."""
    out = []
    for d, line in enumerate(path.read_text(encoding="ascii").splitlines()):
        day, *cells = line.split(" ")
        if day != str(datetime.date(YEAR, 1, 1) + datetime.timedelta(days=d)) or len(cells) != 24:
            raise Refusal(f"{path.name} line {d + 1} is not 24 hours of day {d + 1}")
        hours = [tuple([None if v == "-" else int(v) for v in cell.split(",")]) for cell in cells]
        if any(len(hour) != 3 for hour in hours):
            raise Refusal(f"{path.name} line {d + 1} has an hour without three values")
        for k, (low, high) in enumerate(LIMITS):
            given = [hour[k] for hour in hours if hour[k] is not None]
            if given and not (low <= min(given) and max(given) <= high):
                raise Refusal(f"{path.name} line {d + 1} has a {NAMES[k]} that no weather in the United States has")
        out += hours
    if len(out) != HOURS:
        raise Refusal(f"{path.name} has {len(out)} hours, not {HOURS}")
    return out


def one_decimal(total, count):
    """The mean of `count` readings in tenths, in units with one decimal."""
    return str((Decimal(total) / count / 10).quantize(Decimal("0.1"), ROUND_HALF_EVEN) + 0)


def months(hours, offset):
    """What each month was like by the station's own standard time. The few hours at one end that belong to the year
    before or after are left out."""
    firsts = [(datetime.date(YEAR + m // 12, m % 12 + 1, 1) - datetime.date(YEAR, 1, 1)).days for m in range(13)]
    out = []
    for first, after in zip(firsts, firsts[1:]):
        month = hours[max(0, 24 * first - offset):max(0, 24 * after - offset)]  # hour n is n + offset by local time
        warm, windy = ([v[k] for v in month if v[k] is not None] for k in (0, 2))
        out.append({
            "mean_c": one_decimal(sum(warm), len(warm)), "low_c": one_decimal(min(warm), 1),
            "high_c": one_decimal(max(warm), 1), "wind_m_s": one_decimal(sum(windy), len(windy)),
            # In tenths of a degree Celsius t, 40 F is 9t = 400 and 90 F is 9t = 2900.
            "cold_h": str(sum(9 * t <= 400 for t in warm)), "hot_h": str(sum(9 * t > 2900 for t in warm)),
            "hours": str(len(warm)),
        })
    return out


def longest_gap(hours):
    """The most hours in a row that lack at least one of the three readings."""
    most = now = 0
    for values in hours:
        now = now + 1 if None in values else 0
        most = max(most, now)
    return most


def examined():
    """{station: its row of stations.csv}."""
    with open(STATIONS, encoding="utf-8", newline="") as f:
        rows = list(csv.DictReader(f))
    if not rows or tuple(rows[0]) != COLUMNS or len({r["station"] for r in rows}) != len(rows):
        raise Refusal(f"{STATIONS.name} is not one row for each station under {','.join(COLUMNS)}")
    return {r["station"]: r for r in rows}


def by_distance(plant, stations):
    """[(metres, station)] from the nearest."""
    here = pt.position(plant["stands"]["latitude"], plant["stands"]["longitude"], f"plant {plant['msha_id']}")
    places = {s: pt.position(r["latitude"], r["longitude"], f"station {s}") for s, r in stations.items()}
    return sorted((pt.geodesic_m(here, there), s) for s, there in places.items())


def assigned(plants, stations):
    """A row for each plant: its station, how far, and the nearer stations whose year is not complete."""
    out = []
    for plant in plants:
        nearer = []
        for metres, station in by_distance(plant, stations):
            if complete(stations[station]):
                break
            nearer.append(station)
        else:
            raise Refusal(f"no station with a complete year for plant {plant['msha_id']}")
        out.append({"msha_id": plant["msha_id"], "station": station, "metres": str(round(metres)),
                    "nearer_incomplete": nearer})
    return out


WITHOUT = {"5400001": "The nearest station with a complete year is San Juan's airport, across the island's mountains."}


def build():
    """The table, from files in this repository only."""
    plants = json.loads(pt.TABLE.read_text(encoding="utf-8"))["plants"]
    stations = examined()
    rows = assigned([p for p in plants if p["msha_id"] not in WITHOUT], stations)
    used, described = sorted({r["station"] for r in rows}), []
    files = {p.name for p in HOURLY.iterdir()}
    if files != {f"{s}.txt" for s in used}:
        raise Refusal(f"{HOURLY.name}/ and the stations used differ: {sorted(files ^ {f'{s}.txt' for s in used})}")
    for station in used:
        r, path = stations[station], HOURLY / f"{station}.txt"
        if not r["utc_offset_h"]:
            raise Refusal(f"station {station} has no local time")
        hours = read_hourly(path)
        for k, name in enumerate(NAMES):
            if (n := sum(v[k] is not None for v in hours)) != int(r[f"{name}_h"]):
                raise Refusal(f"{path.name} has {n} hours of {name}, and stations.csv says {r[f'{name}_h']}")
        described.append({
            **{k: r[k] for k in COLUMNS[:-2]}, "longest_gap_h": str(longest_gap(hours)),
            "hourly_sha256": pt.sha256(path), "noaa_sha256": r["sha256"],
            "months": months(hours, int(r["utc_offset_h"])),
        })
    return {
        "schema": "fconc.twin.weather.v1", "year": str(YEAR),
        "last_evidence_us": pt.micros(CAPTURED.replace("Z", "+00:00")), "credit": CREDIT,
        "source": {"id": "NOAA-GHCNH", "captured_at": CAPTURED, "url": URL + file_name("<station>")},
        "stations_csv_sha256": pt.sha256(STATIONS), "examined": str(len(stations)),
        "enough_hours": str(ENOUGH), "most_dew_jumps": str(MOST_JUMPS), "without": WITHOUT, "plants": rows,
        "stations": described,
    }


def encode(table):
    """One line for each plant and station, so a change to one is one line of the diff."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    def lines(rows):
        return "[\n" + ",\n".join(map(line, rows)) + "\n]"

    return ("{" + ",\n".join(f"{line(k)}:{lines(v) if k in ('plants', 'stations') else line(v)}"
                             for k, v in table.items()) + "}\n").encode()


def extract():
    """Write stations.csv and the hourly files of the stations that the plants use, from NOAA's files."""
    paths = sorted(RAW.glob(f"GHCNh_*_{YEAR}.psv"))
    if not paths:
        raise Refusal(f"FCONC-REF-272: {RAW} has no files of NOAA's; see --fetch")
    with multiprocessing.get_context("spawn").Pool(6) as pool:
        read = pool.map(read_station, paths, chunksize=1)
    stations = {facts["station"]: facts for facts, _ in read}
    STATIONS.parent.mkdir(parents=True, exist_ok=True)
    with open(STATIONS, "w", encoding="utf-8", newline="") as f:
        out = csv.DictWriter(f, COLUMNS, lineterminator="\n")
        out.writeheader()
        out.writerows(stations.values())
    plants = json.loads(pt.TABLE.read_text(encoding="utf-8"))["plants"]
    used = {r["station"] for r in assigned([p for p in plants if p["msha_id"] not in WITHOUT], stations)}
    HOURLY.mkdir(exist_ok=True)
    for path in HOURLY.glob("*.txt"):
        if path.stem not in used:
            path.unlink()
    for facts, hours in read:
        if facts["station"] in used:
            (HOURLY / f"{facts['station']}.txt").write_text(hourly_text(hours), encoding="ascii")
    print(f"{len(stations)} stations examined, {len(used)} used")


def fetch():
    """Download the files that stations.csv names, and keep one only if it still has the digest recorded there."""
    RAW.mkdir(parents=True, exist_ok=True)
    changed = []
    for station, r in examined().items():
        path = RAW / file_name(station)
        if path.exists() and pt.sha256(path) == r["sha256"]:
            continue
        with urllib.request.urlopen(URL + path.name, timeout=120) as answer:
            data = answer.read()
        if hashlib.sha256(data).hexdigest() == r["sha256"]:
            path.write_bytes(data)
        else:
            changed.append(station)
    if changed:
        raise Refusal(f"NOAA has changed the files of {', '.join(changed)}; the table stands on the earlier ones")


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    for name in ("check", "write", "extract", "fetch"):
        action.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.extract or args.fetch:
        extract() if args.extract else fetch()
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
    elif not TABLE.exists() or TABLE.read_bytes() != data:
        print(f"{TABLE} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['plants'])} plants, {len(table['stations'])} stations, "
          f"sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as e:
        print(f"refused: {e}", file=sys.stderr)
        sys.exit(3)
