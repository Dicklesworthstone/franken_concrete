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
- `plants`: how single plants missed their region. A row is years in a row of one plant, without its name: the CO2 of
  its kilns against the year before, from archive/twin/plants.json, over the same for its region's clinker, in
  thousandths. Years that changed by more than half are left out. This is what a plant made and not what it sold, so it
  has the kiln's own trouble in it and is more than its sales missed by. `fconc kiln stock` plays with it.
- `regions`: each region's sales by month, in millionths of the year, from its last five years; and the month in which
  its kilns made the least clinker a day, over all its years.

`checks` holds two simple rules against the same record, and tells from the regions how much one plant may miss by
(`one_plant`); the plan says what comes of it. `--answers` works out with
`crates/fconc-world/reference/kiln_year.py` what `fconc kiln year` must say about the examples.
"""

import argparse
from concurrent.futures import ProcessPoolExecutor
import datetime
from fractions import Fraction
import hashlib
import importlib.util
import json
import math
from pathlib import Path
import statistics
import sys

ROOT = Path(__file__).resolve().parents[2]
TABLE, ANSWERS = ROOT / "archive/twin/kiln_year.json", ROOT / "fixtures/twin/kiln_year_answers.json"
STOPS, STOCK = ROOT / "archive/twin/stops.json", ROOT / "archive/twin/stock.json"
PLANTS = ROOT / "archive/twin/plants.json"
EXAMPLES = ("cold_region.json", "warm_region.json", "two_kilns_florida.json", "two_kilns_michigan.json")
OVERHAUL_HOURS = 14 * 24
BEFORE_THE_SLUMP = 2008
MOST = 1.5      # a plant whose year changes by more was shut, restarted or rebuilt, which it knew beforehand
SINCE = 2011    # the first year in which EPA's reports of plants can be held against the year before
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


def plants(table, years):
    """Years in a row of each plant against its region, in thousandths, and how many years were left out."""
    home = {plant: row["district"].replace("Indiana, Ohio", "Indiana and Ohio") for row in table["districts"]
            for plant in row["reported_by"]}
    rows, out = [], 0
    for plant in table["plants"]:
        record = years.get(home.get(plant["msha_id"]), {})
        burned = {int(year): Fraction(tons) for year, tons in plant["co2_by_year_t"] or []}
        row = []
        for year in range(min(burned, default=0), max(burned, default=0) + 2):
            now, was = burned.get(year, 0), burned.get(year - 1, 0)
            part = None
            if now > 0 and was > 0 and year in record and year - 1 in record:
                part = now / was * sum(record[year - 1][0]) / sum(record[year][0])
                if not 1 / Fraction(MOST) <= part <= Fraction(MOST):
                    part, out = None, out + 1
            if part is not None:
                row.append(str(math.floor(1000 * part + Fraction(1, 2))))
            elif row:
                rows.append(" ".join(row))
                row = []
    return rows, out


def one_plant(table, years, rows, out):
    """How far a plant misses its region in a year (root mean square), by EPA's reports of plants and by the regions
    alone: the more plants a region has, the less it misses the nation by. If each plant missed for itself, a region of
    n plants would miss by a plant's part over the root of n; if regions also miss as a whole, a plant misses by less."""
    own = [int(part) / 1000 - 1 for row in rows for part in row.split()]
    count = {row["district"].replace("Indiana, Ohio", "Indiana and Ohio"): int(row["usgs_plants"]) for row in table["districts"]}
    span = range(SINCE - 1, 2024)
    sold = {name: {year: sum(record[year][1]) for year in span} for name, record in years.items() if all(y in record for y in span)}
    nation = {year: sum(record[year] for record in sold.values()) for year in span}
    points = []
    for name, record in sold.items():
        off = [record[y] / record[y - 1] / (nation[y] / nation[y - 1]) - 1 for y in span if y - 1 in span]
        points.append((1 / count[name], statistics.mean(v * v for v in off)))
    across, up = (statistics.mean(point[k] for point in points) for k in (0, 1))
    slope = sum((a - across) * (b - up) for a, b in points) / sum((a - across) ** 2 for a, _ in points)
    alone = [max(0, up - slope * across) + slope, statistics.mean(b / a for a, b in points)]
    percent = lambda squares: f"{100 * squares ** .5:.1f}"
    return {"plant_years": str(len(own)), "left_out": str(out), "misses_by_percent": percent(statistics.mean(v * v for v in own)),
            "regions": str(len(points)), "regions_miss_by_percent": percent(up), "one_plant_by_the_regions_percent": [percent(v) for v in alone]}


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
    stops, stock, sites = (json.loads(path.read_bytes()) for path in (STOPS, STOCK, PLANTS))
    years = years_of(stock)
    own, out = plants(sites, years)
    return {
        "schema": "twin-kiln-year/1",
        "last_evidence_us": max(source["last_evidence_us"] for source in (stops, stock, sites)),
        "credit": "U.S. Environmental Protection Agency, Clean Air Markets Division and Greenhouse Gas Reporting Program; "
                  "U.S. Geological Survey, Minerals Yearbook and Mineral Industry Surveys, Cement. Computed from their data "
                  "by this project",
        "made_from": {str(path.relative_to(ROOT)): hashlib.sha256(path.read_bytes()).hexdigest() for path in (STOCK, STOPS, PLANTS)},
        "kiln": kiln(stops),
        "regions": regions(years),
        "checks": checks(years, stock) | {"one_plant": one_plant(sites, years, own, out)},
        "sales": misses(years),
        "plants": own,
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


def answer(name):
    file = json.loads((ROOT / "fixtures/kiln_year" / name).read_bytes())
    return json.dumps({"file": name, "data": reference().supplied(file, json.loads(TABLE.read_bytes()))})


def answers():
    """The plants with two kilns take some minutes each, so all are worked out side by side."""
    with ProcessPoolExecutor(len(EXAMPLES)) as pool:
        return ("[\n" + ",\n".join(pool.map(answer, EXAMPLES)) + "\n]\n").encode()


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
        raise Refusal(f"{TABLE} is not what stops.json, stock.json and plants.json give; run --write")
    print(f"{TABLE.relative_to(ROOT)}: {len(data)} bytes, sha256 {hashlib.sha256(data).hexdigest()}")


if __name__ == "__main__":
    try:
        main()
    except Refusal as e:
        sys.exit(f"kiln_year_table: {e}")
