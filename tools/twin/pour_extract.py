#!/usr/bin/env python3
"""Read what pour.json needs out of two reports and NOAA's hourly files (plan §44.39, BD-126).

    python3 -I tools/twin/pour_extract.py --check | --write | --fetch

- `archive/twin/pour/curves.json`: the measured temperatures of 44 pours, hour by hour. Their charts are vector
  drawings in the reports, so the curves come from the drawn lines and not from pixels. For the 36 pours in Iowa there
  are up to three thermometers: the middle of the pour, and 3 inches (as the report assumes) behind its top and its
  side. For the eight in Texas it is the highest reading of all thermometers. Each curve is tenths of a degree
  Fahrenheit for each full hour after placing began, and `-` where nothing is drawn.
- `archive/twin/pour/weather.csv`: the mean air temperature and wind of the 96 hours after each pour in `pours.csv`
  began, at the airport named there. Each full hour has the good reading nearest to it, at most 30 minutes away. The
  hours in `pours.csv` are local; daylight saving time is counted.

`--check` and `--write` need the two reports in `~/.local/share/franken_concrete/papers`, NOAA's files in
`~/.local/share/franken_concrete/ghcnh-pour` (`--fetch` downloads them) and the programs `mutool` and `pdftotext`.
Numbers alone are kept from the reports, no text and no drawing.
"""

import argparse
import csv
import datetime
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import subprocess
import sys
import urllib.request

HERE = Path(__file__).resolve().parent


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


wt = _load("weather_table", HERE / "weather_table.py")
ROOT, Refusal = wt.ROOT, wt.Refusal
austin = _load("extract_austin", ROOT / "workers/fsim/cases/extract_austin.py")

FOLDER = ROOT / "archive/twin/pour"
POURS, CURVES, WEATHER = FOLDER / "pours.csv", FOLDER / "curves.json", FOLDER / "weather.csv"
KEPT = Path.home() / ".local/share/franken_concrete"
PAPERS, RAW = KEPT / "papers", KEPT / "ghcnh-pour"
URL = "https://noaa-ghcnh-pds.s3.us-east-1.amazonaws.com/hourly/access/by-year/{0}/psv/GHCNh_{1}_{0}.psv"
AGENT = "Mozilla/5.0 (compatible; first-print-capture/0.1)"
HOURS = 96
ENOUGH = 90
PAPER = {  # file, sha256
    "iowa": ("iowa_mass_concrete_ii.pdf", "0dd748668804d731edc45bdf0dbdcb8f29bd838b98aa94e230bc0dc39334ebf5"),
    "texas": ("riding_2007.pdf", "cf084635135882c3af4cc00924660f8b2db9056392bc7cd0c7553716f58a4427"),
}
# The greys of the measured curves in appendices C and D of the report on Iowa's bridges.
GREYS = {"#202020": "middle", "#d5d5d5": "top", "#a6a6a6": "side"}
IOWA_PAGES = range(145, 164)
# In the dissertation on Texas: page, which chart from the top, and how the line of the highest reading is drawn.
TEXAS = {
    "tx-dolphin-6": (376, 1, "#000080"), "tx-dolphin-10": (452, 0, "#000080"), "tx-dolphin-9": (452, 1, "#000080"),
    "tx-wichita-falls-cap": (392, 0, "#000080"), "tx-round-rock-column-2004": (421, 0, "#000080"),
    "tx-round-rock-pedestal": (422, 1, "#000080"), "tx-tiki-island-footing": (434, 0, "#000080"),
    "tx-el-paso-pilaster": (467, 1, "#000000"),
}


def pours():
    with open(POURS, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def paper(name):
    file, sha = PAPER[name]
    path = PAPERS / file
    if not path.exists():
        raise Refusal(f"{path} is not there; its address is in archive/twin/pour.json")
    if hashlib.sha256(path.read_bytes()).hexdigest() != sha:
        raise Refusal(f"{path} is not the file that was read (sha256 {sha})")
    return path


def drawn(pdf, page):
    """The paths of a page: (stroke, width, sub-paths of points)."""
    svg = subprocess.run(["mutool", "draw", "-q", "-F", "svg", "-o", "-", str(pdf), str(page)], check=True,
                         capture_output=True, text=True).stdout
    out = []
    for tag in re.findall(r"<path ([^>]*)/>", svg[svg.index("</defs>"):] if "</defs>" in svg else svg):
        at = dict(re.findall(r'([\w:-]+)="([^"]*)"', tag))
        a, b, c, d, e, f = 1, 0, 0, 1, 0, 0
        if "transform" in at:
            a, b, c, d, e, f = (float(v) for v in austin.TOKEN.findall(at["transform"].split("(")[1]))
        subs = [[(a * x + c * y + e, b * x + d * y + f) for x, y in s] for s in austin.flatten(at["d"])]
        out.append((at.get("stroke", "none"), at.get("stroke-width", ""), subs))
    return out


def printed(pdf, page):
    """The whole numbers printed on a page: (number, x and y of its middle)."""
    text = subprocess.run(["pdftotext", "-bbox", "-f", str(page), "-l", str(page), str(pdf), "-"], check=True,
                          capture_output=True, text=True).stdout
    box = r'<word xMin="([\d.]+)" yMin="([\d.]+)" xMax="([\d.]+)" yMax="([\d.]+)">(\d+)</word>'
    return [(int(w), (float(a) + float(c)) / 2, (float(b) + float(d)) / 2) for a, b, c, d, w in re.findall(box, text)]


def crossing(lines, x):
    """The height at which one of the lines passes x: the middle of what is drawn there."""
    for points in lines:
        found = [p[1] + (q[1] - p[1]) * (x - p[0]) / (q[0] - p[0]) for p, q in zip(points, points[1:])
                 if min(p[0], q[0]) <= x <= max(p[0], q[0]) and p[0] != q[0]]
        if found:
            return (min(found) + max(found)) / 2
    return None


def hourly(lines, x0, per_hour, value):
    last, out, h = max(x for points in lines for x, _ in points), [], 0
    while x0 + h * per_hour <= last:
        y = crossing(lines, x0 + h * per_hour + (0.02 if h == 0 else 0))
        out.append("-" if y is None else str(round(10 * value(y))))
        h += 1
    return " ".join(out)


def iowa():
    """{figure: {thermometer: curve}} of the 36 charts of appendices C and D."""
    pdf, out = paper("iowa"), {}
    for page in IOWA_PAGES:
        paths, numbers = drawn(pdf, page), printed(pdf, page)
        text = subprocess.run(["pdftotext", "-f", str(page), "-l", str(page), "-layout", str(pdf), "-"], check=True,
                              capture_output=True, text=True).stdout
        figures = re.findall(r"Figure ([CD]\.\d+)\. ", text)
        axes = [(n, subs[0]) for n, (_, width, subs) in enumerate(paths)
                if width == ".72" and len(subs) == 1 and abs(subs[0][0][0] - subs[0][-1][0]) < 0.01]
        axes.sort(key=lambda a: min(y for _, y in a[1]))
        if len(axes) != len(figures):
            raise Refusal(f"page {page} has {len(axes)} charts and {len(figures)} titles")
        for (n, axis), figure in zip(axes, figures):
            x0, top, foot = axis[0][0], min(y for _, y in axis), max(y for _, y in axis)
            ticks = next(subs for _, width, subs in paths[n:] if width == ".72" and len(subs) > 1
                         and abs(min(y for s in subs for _, y in s) - foot) < 0.1)
            xs = sorted(s[0][0] for s in ticks)
            hours = [w for w, x, y in sorted(numbers, key=lambda r: r[1]) if foot < y < foot + 22 and x > x0 - 8]
            if len(hours) < len(xs) - 1 or hours[0] != 0 or len(set(b - a for a, b in zip(hours, hours[1:]))) != 1:
                raise Refusal(f"figure {figure}: hours {hours} under {len(xs)} ticks")
            per_hour = (xs[1] - xs[0]) / (hours[1] - hours[0])
            scale = sorted((y, w) for w, x, y in numbers if x0 - 40 < x < x0 and top - 9 < y < foot + 9)
            grid = sorted({round(y, 2) for _, width, subs in paths for s in subs for _, y in s
                           if width == ".72" and top - 1 < y < foot + 0.5 and s[0][0] < x0 + 1})
            ga, gb = (min(grid, key=lambda g: abs(g - y)) for y in (scale[0][0], scale[-1][0]))
            va, vb = scale[0][1], scale[-1][1]
            found = {}
            for stroke, width, subs in paths:
                if width == "2.16" and len(subs) == 1 and stroke in GREYS:
                    xx, yy = [x for x, _ in subs[0]], [y for _, y in subs[0]]
                    if min(yy) >= top - 2 and max(yy) <= foot + 2 and min(xx) < x0 + 270.5 and max(xx) - min(xx) > 12:
                        found.setdefault(GREYS[stroke], []).append(subs[0])
            value = lambda y: va + (y - ga) / (gb - ga) * (vb - va)  # noqa: E731
            out[figure] = {name: hourly(found[name], x0, per_hour, value) for name in ("middle", "top", "side")
                           if name in found}
    return out


def line_through(pairs):
    """value = a + b * position by least squares."""
    n = len(pairs)
    mx, my = sum(p for p, _ in pairs) / n, sum(v for _, v in pairs) / n
    b = sum((p - mx) * (v - my) for p, v in pairs) / sum((p - mx)**2 for p, _ in pairs)
    return my - b * mx, b


def texas(page, which, colour):
    """The curve of the highest reading in one chart."""
    pdf = paper("texas")
    paths, numbers = drawn(pdf, page), printed(pdf, page)
    frames = []
    for stroke, _, subs in paths:
        points = [p for s in subs for p in s]
        if stroke == "#808080" and len(points) == 5:
            xs, ys = [x for x, _ in points], [y for _, y in points]
            frames.append((min(ys), max(ys), min(xs), max(xs)))
    top, foot, left, right = sorted(frames)[which]
    a, b = line_through([(y, w) for w, x, y in numbers if x < left and top - 12 < y < foot + 8])
    c, d = line_through([(x, w) for w, x, y in numbers if foot + 3 < y < foot + 22 and left - 15 < x < right + 25])
    if abs(a + b * foot) > 0.6 or abs(c + d * left) > 0.6:
        raise Refusal(f"page {page}: the chart does not begin at 0 F and 0 h")
    lines = [s for stroke, width, subs in paths for s in subs if stroke == colour and len(s) > 1
             and float(width or 0) > 0.3 and top - 2 <= min(y for _, y in s) and max(y for _, y in s) <= foot + 2]
    if colour == "#000000":  # three black lines share this chart; the highest is the one that was asked for
        lines = [s for s in lines if min(y for _, y in s) < top + 0.62 * (foot - top)]
    # Frame and zero coincide, so the scale is taken from the frame and the label farthest from it.
    return hourly(lines, left, 1 / d, lambda y: b * (y - foot))


def curves():
    """{pour: {thermometer: curve}} for the pours whose charts are drawings."""
    figures, out = iowa(), {}
    for row in pours():
        figure = re.search(r"figure ([CD]\.\d+)\b", row["read_from"])
        if row["report"] == "iowa-2014":
            out[row["id"]] = figures.pop(figure.group(1))
        elif row["id"] in TEXAS:
            out[row["id"]] = {"highest": texas(*TEXAS[row["id"]])}
    if figures:
        raise Refusal(f"no pour goes with {sorted(figures)}")
    return out


def summer(day):
    """Is it daylight saving time in the United States?"""
    def sunday(month, n):
        first = datetime.date(day.year, month, 1)
        return first + datetime.timedelta(days=(6 - first.weekday()) % 7 + 7 * (n - 1))
    if day.year >= 2007:
        return sunday(3, 2) <= day < sunday(11, 1)
    last = datetime.date(day.year, 10, 31)
    return sunday(4, 1) <= day < last - datetime.timedelta(days=(last.weekday() + 1) % 7)


def begins(row):
    """The hour at which a pour began, in UTC."""
    local = datetime.datetime.fromisoformat(f"{row['placed_on']}T{row['hour']}")
    return local - datetime.timedelta(hours=int(row["utc_offset_h"]) + summer(local.date()))


def station(path, years):
    """{hour since the year began: [air, wind]} in tenths, the good reading nearest to each full hour."""
    start, best = datetime.datetime(years, 1, 1), {}
    with open(path, encoding="utf-8", newline="") as f:
        for r in csv.DictReader(f, delimiter="|", quoting=csv.QUOTE_NONE):
            at = datetime.datetime(*(int(r[k]) for k in ("Year", "Month", "Day", "Hour", "Minute")))
            minutes = int((at - start).total_seconds()) // 60
            hour = (minutes + 30) // 60
            for k, name in ((0, "temperature"), (2, "wind_speed")):
                if not r[name] or r[name + "_Quality_Code"] not in wt.CODES.get(r[name + "_Source_Code"], ()):
                    continue
                value, away = wt.tenths(r[name], path.name), abs(minutes - 60 * hour)
                if wt.plausible(k, value, None) and ((hour, k) not in best or away < best[hour, k][0]):
                    best[hour, k] = away, value
    return start, best


HEAD = ("id", "station", "hours_air", "hours_wind", "air_c", "wind_m_s", "noaa_sha256")


def half_up(n, d):
    return (2 * n + d) // (2 * d)


def decimal(n, digits):
    sign, n = "-" if n < 0 else "", abs(n)
    return f"{sign}{n // 10**digits}.{n % 10**digits:0{digits}}"


def weather():
    read, out = {}, []
    for row in pours():
        at = begins(row)
        key = row["station"], at.year
        if key not in read:
            path = RAW / f"GHCNh_{key[0]}_{key[1]}.psv"
            if not path.exists():
                raise Refusal(f"{path} is not there; see --fetch")
            read[key] = *station(path, at.year), hashlib.sha256(path.read_bytes()).hexdigest()
        start, best, sha = read[key]
        first = -(-(at - start).total_seconds() // 3600)
        cells = []
        for k in (0, 2):
            got = [best[first + h, k][1] for h in range(HOURS) if (first + h, k) in best]
            if len(got) < ENOUGH:
                raise Refusal(f"{row['id']}: {len(got)} of {HOURS} hours at {key[0]} have a reading")
            cells.append((len(got), half_up(sum(got), len(got))))
        out.append((row["id"], key[0], cells[0][0], cells[1][0], decimal(cells[0][1], 1), decimal(cells[1][1], 1), sha))
    return out


def fetch():
    RAW.mkdir(parents=True, exist_ok=True)
    known = {}
    if WEATHER.exists():
        with open(WEATHER, encoding="utf-8", newline="") as f:
            known = {(r["station"], r["id"]): r["noaa_sha256"] for r in csv.DictReader(f)}
    for row in pours():
        year = begins(row).year
        path = RAW / f"GHCNh_{row['station']}_{year}.psv"
        if path.exists():
            continue
        ask = urllib.request.Request(URL.format(year, row["station"]), headers={"User-Agent": AGENT})
        with urllib.request.urlopen(ask, timeout=120) as reply:
            body = reply.read()
        was = known.get((row["station"], row["id"]))
        if was and hashlib.sha256(body).hexdigest() != was:
            raise Refusal(f"{path.name} is no longer the file that was read (sha256 {was})")
        path.write_bytes(body)
        print(path.name, len(body))


def encoded():
    """The bytes of the two files."""
    rows = [f"{json.dumps(name)}: {json.dumps(found)}" for name, found in curves().items()]
    table = "\n".join(",".join(str(c) for c in row) for row in (HEAD, *weather())) + "\n"
    return {CURVES: ("{\n" + ",\n".join(rows) + "\n}\n").encode(), WEATHER: table.encode()}


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    for name in ("check", "write", "fetch"):
        parser.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.fetch:
        fetch()
        return 0
    if not (args.check or args.write):
        parser.error("one of --check, --write and --fetch")
    for path, data in encoded().items():
        if args.write:
            path.write_bytes(data)
        elif not path.exists() or path.read_bytes() != data:
            print(f"{path} is not what the reports and NOAA's files give; see --write", file=sys.stderr)
            return 3
        print(f"{path.relative_to(ROOT)}: sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(why, file=sys.stderr)
        sys.exit(2)
