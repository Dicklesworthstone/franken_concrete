#!/usr/bin/env python3
"""Build archive/twin/kiln_year.json: what a cement plant's year is played with (plan §44.55, BD-142).

    python3 -I tools/twin/kiln_year_table.py --check | --write | --answers

`fconc kiln year` plays the year of a plant that the user describes. Three things in it are not the user's but real:

- `kiln`: how the kiln of Catskill, New York ran and stood from April 2003 to December 2008, by the hour, from
  archive/twin/stops.json. Stops of 14 days and more are its overhauls. They are taken out and listed by themselves,
  because the played year has its own. Two gaps of the record, of 1 and 7 months, are closed up.
- `sales`: for each region and year from 2006 to 2023, the cement that its plants shipped in each month, in thousandths
  of the same month of the year before, from archive/twin/stock.json. A plant that expects this year's sales again next
  year is wrong by as much.
- `regions`: each region's sales by month, in millionths of the year, from its last five years; and the month in which
  its kilns made the least clinker a day, over all its years.

`checks` holds two simple rules against the same record; the plan says what comes of it. `--answers` works out with
`crates/fconc-world/reference/kiln_year.py` what `fconc kiln year` must say about the examples.
"""

import argparse
import datetime
import hashlib
import importlib.util
import json
from pathlib import Path
import statistics
import sys

ROOT = Path(__file__).resolve().parents[2]
TABLE, ANSWERS = ROOT / "archive/twin/kiln_year.json", ROOT / "fixtures/twin/kiln_year_answers.json"
STOPS, STOCK = ROOT / "archive/twin/stops.json", ROOT / "archive/twin/stock.json"
EXAMPLES = ("cold_region.json", "warm_region.json")
OVERHAUL_HOURS = 14 * 24
BEFORE_THE_SLUMP = 2008
DAYS = (31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31)
STARTS = [sum(DAYS[:m]) for m in range(13)]
MONTHS = ("January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November",
          "December")
LONG = 28       # days that the kilns stand in `checks`
CLEAR = 0.2     # by how much a region's kilns make less in their lowest LONG days, for the low to be a clear one


class Refusal(Exception):
    pass


def kiln(stops):
    """Runs and stops in order, and the overhauls that were taken out."""
    pairs, overhauls, run, hours = [], [], 0, 0
    for record in stops["records"]:
        if record["kiln"] != "Catskill" or int(record["year"]) > BEFORE_THE_SLUMP:
            continue
        at, begun = 0, datetime.date.fromisoformat(record["from"])
        for start, length in ((int(a), int(n)) for a, n in record["stops"]):
            run, at = run + start - at, start + length
            if length >= OVERHAUL_HOURS:
                day = begun + datetime.timedelta(hours=start)
                overhauls.append([day.isoformat(), f"{length / 24:.1f}"])
            else:
                pairs.append([str(run), str(length)])
                run = 0
        run, hours = run + int(record["hours"]) - at, hours + int(record["hours"])
    # What it ran after the last stop belongs before the first one: the record is played in a ring.
    pairs[0][0] = str(int(pairs[0][0]) + run)
    ran, stood = (sum(int(pair[k]) for pair in pairs) for k in (0, 1))
    away = sum(round(float(days) * 24) for _, days in overhauls)
    if abs(hours - ran - stood - away) > len(overhauls):
        raise Refusal("the runs and stops are not the hours of the record")
    return {"name": "Catskill, New York", "from": "2003-04-01", "to": "2008-12-31", "ran_hours": str(ran),
            "stood_hours": str(stood), "stops": pairs, "overhauls": overhauls}


def years_of(stock):
    """{region: {year: (clinker made, cement shipped)}}, each by month."""
    out = {}
    for row in stock["years"]:
        months = [[int(tons) for tons in row[key]] for key in ("clinker_made", "cement_shipped")]
        out.setdefault(row["district"], {})[int(row["year"])] = months
    return out


def misses(years):
    rows = []
    for name, record in years.items():
        for year in sorted(record):
            if year - 1 in record:
                pairs = zip(record[year][1], record[year - 1][1])
                rows.append([name, str(year), " ".join(str((2000 * now + was) // (2 * was)) for now, was in pairs)])
    return rows


def parts(tons, whole=1_000_000):
    """Shares of the whole by largest remainder, the first on a tie."""
    every = sum(tons)
    out = [n * whole // every for n in tons]
    for at in sorted(range(len(tons)), key=lambda at: (-(tons[at] * whole % every), at))[:whole - sum(out)]:
        out[at] += 1
    return out


def rates(record, which, years):
    """Each month's daily rate over the year's, the mean of the years."""
    return [statistics.mean(record[y][which][m] / DAYS[m] / (sum(record[y][which]) / 365) for y in years) for m in range(12)]


def regions(years):
    out = []
    for name, record in years.items():
        last = sorted(record)[-5:]
        made = rates(record, 0, record)
        low = min(range(12), key=made.__getitem__)
        shipped = [sum(record[y][1][m] for y in last) for m in range(12)]
        out.append({"name": name, "years": f"{last[0]}-{last[-1]}", "share_ppm": [str(n) for n in parts(shipped)],
                    "kilns_make_least": {"month": MONTHS[low], "percent_of_the_mean_day": f"{100 * made[low]:.0f}"}})
    return out


def by_day(rate):
    """A year's daily rates, straight between the middles of the months."""
    middle = [STARTS[m] + DAYS[m] / 2 for m in range(12)]
    points = [(middle[11] - 365, rate[11]), *zip(middle, rate), (middle[0] + 365, rate[0])]
    out = []
    for day in range(365):
        (a, u), (b, v) = next(pair for pair in zip(points, points[1:]) if pair[0][0] <= day + .5 < pair[1][0])
        out.append(u + (v - u) * (day + .5 - a) / (b - a))
    mean = sum(out) / 365
    return [value / mean for value in out]


def levels(sales, start):
    """The stock at each day's end, in days of mean sales, of a kiln that runs evenly but for LONG days."""
    level, out = 0.0, []
    for day in range(365):
        level += (0 if (day - start) % 365 < LONG else 365 / (365 - LONG)) - sales[day]
        out.append(level)
    return out


def lowest(rate):
    return min(range(365), key=lambda s: sum(rate[(s + k) % 365] for k in range(LONG)))


def apart(a, b):
    return min((a - b) % 365, (b - a) % 365)


def checks(years, stock):
    """Two simple rules on the record of the regions: neither has a fitted number."""
    dates = []
    for half in (0, 1):
        rule, always = [], []
        for record in years.values():
            told, held = sorted(record)[half::2], sorted(record)[1 - half::2]
            made, sales = by_day(rates(record, 0, held)), by_day(rates(record, 1, told))
            low = lowest(made)
            if 1 - sum(made[(low + k) % 365] for k in range(LONG)) / LONG < CLEAR:
                continue
            spans = [max(path) - min(path) for path in (levels(sales, start) for start in range(365))]
            rule.append(apart(min(range(365), key=spans.__getitem__), low))
            always.append(apart(STARTS[1] + 14 - LONG // 2, low))
        dates.append({"sales_of": ["2005, 2007 and on", "2006, 2008 and on"][half], "regions": str(len(rule)),
                      "smallest_store_days_off": f"{statistics.median(rule):.0f}",
                      "always_mid_february_days_off": f"{statistics.median(always):.0f}"})
    usual = {row["name"]: [float(three[1]) for three in row["usual"][-12:]] for row in stock["districts"]}
    curves = []
    for name, record in years.items():
        path = levels(by_day(rates(record, 1, record)), lowest(by_day(rates(record, 0, record))))
        told = [path[STARTS[m + 1] - 1] for m in range(12)]
        off = [a - statistics.mean(told) - b + statistics.mean(usual[name]) for a, b in zip(told, usual[name])]
        flat = [b - statistics.mean(usual[name]) for b in usual[name]]
        rms = [statistics.mean(v * v for v in errors) ** .5 for errors in (off, flat)]
        curves.append([name, f"{max(usual[name]) - min(usual[name]):.1f}", *(f"{v:.1f}" for v in rms)])
    return {"overhaul_days": str(LONG), "dates": dates, "stock_by_month": sorted(curves, key=lambda row: -float(row[1]))}


def build():
    stops, stock = (json.loads(path.read_bytes()) for path in (STOPS, STOCK))
    years = years_of(stock)
    return {
        "schema": "twin-kiln-year/1",
        "last_evidence_us": max(stops["last_evidence_us"], stock["last_evidence_us"]),
        "credit": "U.S. Environmental Protection Agency, Clean Air Markets Division; U.S. Geological Survey, Minerals "
                  "Yearbook and Mineral Industry Surveys, Cement. Computed from their data by this project",
        "made_from": {str(path.relative_to(ROOT)): hashlib.sha256(path.read_bytes()).hexdigest() for path in (STOCK, STOPS)},
        "kiln": kiln(stops),
        "regions": regions(years),
        "checks": checks(years, stock),
        "sales": misses(years),
    }


def encode(table):
    """One row of a list to a line, so a change shows as itself."""
    out = []
    for key, value in table.items():
        rows = value if isinstance(value, list) else None
        body = "[\n" + ",\n".join("  " + json.dumps(row) for row in rows) + "\n ]" if rows else json.dumps(value)
        out.append(f' "{key}": {body}')
    return ("{\n" + ",\n".join(out) + "\n}\n").encode()


def reference():
    path = ROOT / "crates/fconc-world/reference/kiln_year.py"
    spec = importlib.util.spec_from_file_location("kiln_year", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def answers():
    module, table = reference(), json.loads(TABLE.read_bytes())
    rows = [{"file": name, "data": module.supplied(json.loads((ROOT / "fixtures/kiln_year" / name).read_bytes()), table)}
            for name in EXAMPLES]
    return ("[\n" + ",\n".join(json.dumps(row) for row in rows) + "\n]\n").encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0], allow_abbrev=False)
    group = parser.add_mutually_exclusive_group(required=True)
    for name in ("check", "write", "answers"):
        group.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.answers:
        ANSWERS.write_bytes(answers())
        return
    data = encode(build())
    if args.write:
        TABLE.write_bytes(data)
    elif data != TABLE.read_bytes():
        raise Refusal(f"{TABLE} is not what stops.json and stock.json give; run --write")
    print(f"{TABLE.relative_to(ROOT)}: {len(data)} bytes, sha256 {hashlib.sha256(data).hexdigest()}")


if __name__ == "__main__":
    try:
        main()
    except Refusal as e:
        sys.exit(f"kiln_year_table: {e}")
