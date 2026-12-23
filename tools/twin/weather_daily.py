#!/usr/bin/env python3
"""Compare the hourly weather of archive/twin/weather/ with NOAA's daily maximum and minimum at the same stations.

    python3 -I tools/twin/weather_daily.py

The daily values are a separate product (GHCN-Daily), and weather_table.py does not use them. This downloads them, about
70 MB, and keeps nothing. Only stations with a daily file of the same name are compared, and only days with all 24 hours,
from midnight to midnight by local standard time. Hourly reports can miss the day's extremes, so a gap inwards is
expected. A gap outwards of more than 1.1 C (2 F) is an error in one of the two.

On 2026-12-22 there were 17 of them in 19,827 days at 56 stations, the largest 8.3 C. Four are at Laramie, Wyoming,
where the hourly reports agree with each other.
"""

import collections
import concurrent.futures
import csv
import datetime
import importlib.util
import io
import json
from pathlib import Path
import sys
import urllib.error
import urllib.request

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("weather_table", HERE / "weather_table.py")
wt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(wt)

URL = "https://noaa-ghcn-pds.s3.us-east-1.amazonaws.com/csv/by_station/{}.csv"
MOST = 11  # tenths of a degree Celsius


def daily(station):
    """{(TMAX or TMIN, YYYYMMDD): tenths of a degree} of the year, less what NOAA flagged; None without a file."""
    try:
        with urllib.request.urlopen(URL.format(station), timeout=60) as answer:
            text = answer.read().decode()
    except urllib.error.HTTPError as e:
        if e.code in (403, 404):
            return None
        raise
    return {(r[2], r[1]): int(r[3]) for r in csv.reader(io.StringIO(text))
            if r[1].startswith(str(wt.YEAR)) and r[2] in ("TMAX", "TMIN") and not r[5]}


def main():
    stations = {s["station"]: s for s in json.loads(wt.TABLE.read_text(encoding="utf-8"))["stations"]}
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        found = {s: d for s, d in zip(stations, pool.map(daily, stations)) if d}
    days, outside = 0, []
    for station, extremes in found.items():
        by_day = collections.defaultdict(list)
        start = datetime.datetime(wt.YEAR, 1, 1) + datetime.timedelta(hours=int(stations[station]["utc_offset_h"]))
        for n, (warm, _, _) in enumerate(wt.read_hourly(wt.HOURLY / f"{station}.txt")):
            if warm is not None:
                by_day[f"{start + datetime.timedelta(hours=n):%Y%m%d}"].append(warm)
        for day, warm in by_day.items():
            high, low = extremes.get(("TMAX", day)), extremes.get(("TMIN", day))
            if len(warm) == 24 and None not in (high, low):
                days += 1
                gap = max(max(warm) - high, low - min(warm))
                if gap > MOST:
                    outside.append((gap, station, day, min(warm), max(warm), low, high))
    for gap, station, day, *temperatures in sorted(outside, reverse=True):
        cold, hot, low, high = (t / 10 for t in temperatures)
        print(f"{stations[station]['name']} ({station}) {day}: hourly {cold} to {hot} C, daily {low} to {high} C")
    print(f"{len(outside)} of {days} days at {len(found)} stations go more than {MOST / 10} C outside the daily extremes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
