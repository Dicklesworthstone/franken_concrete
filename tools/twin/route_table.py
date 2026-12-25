#!/usr/bin/env python3
"""Build archive/twin/route.json: what it costs to bring cement from a plant or port to a county (plan §44.32, BD-119).

    python3 -I tools/twin/route_table.py --check | --write
    python3 -I tools/twin/route_table.py [--from ID] [--to CODE] [--terminal DOLLARS] [--truck|--rail|--barge PERCENT]

A ton can go by truck all the way, or by train or barge to a terminal and on by truck. tools/twin/route_net.py measured
these ways on public maps. This table holds their kilometres and one line of cost for each kind of carrier, in dollars
of 2024 per metric ton. Nothing was tuned to make cement take the way that it takes.

- `truck`: USDA asks each quarter what a truck costs per loaded mile, for hauls of 25, 100 and 200 miles, and takes a
  load for 25 metric tons (AMS-TRUCK). The trucks carry grain. A cement tank truck may weigh as much, 80,000 pounds
  with its load, but no public list has its rates, and `rail_chosen` below hints that they are higher. Beyond 200 miles
  the line from 100 to 200 goes on.
- `rail`: the straight line through dollars and miles of the waybills for cement (TRN-06), weighted by tons. Railroads
  may disguise contract prices in this sample. So the line is scaled to the dollars per ton that the six largest
  railroads reported to the same Board for their cement (`railroads` in archive/twin/rail.json).
- `barge`: the straight line through USDA's weekly rates for grain to the Gulf from 26 stretches of the Mississippi,
  Illinois and Ohio, and their river miles (AMS-BARGE). That is grain, and downstream. A shorter way than the shortest
  of these is taken to cost as much as that one, which is more likely too much than too little. A way over a lake or the
  sea has kilometres and no price.

What a terminal costs to run, or charges, is not public. It is left out, and `--terminal` adds a number of your own.
A rate is not a price of cement: what the plants charge, and how much they can make, is not looked at either.

`checks` sets the table beside numbers it was not made from:
- `rail_miles`: the miles that waybills give between two regions, against the ways on the map between their plants and
  their terminals.
- `rail_chosen`: cement did go by rail between these regions, so rail should mostly have been the cheaper way there. By
  the lines above it was so for about a fifth of those tons. `rail_dearer_by_at_most` is the percentage for which the
  train costs at most so many dollars more than the truck, and `if_trucks_cost` the percentage for which it is cheaper
  if trucks cost so many percent of the line. So either cement pays more for its trucks than grain does, or the
  railroads charge their large customers less than their mean; the table cannot tell which, and nothing was changed to
  fit.
- `barge_line`: how far USDA's 26 rates lie from the line through them.
- `road`: how much longer the roads are than the straight line.
- `ways`: if each county bought from the place that can bring it cement most cheaply, how much would come by which way,
  and how much does (USGS). They differ widely: the cheapest way does not tell who supplies whom, or how. No place's
  capacity is counted, and rail and barge serve many who could be reached by truck.
"""

import argparse
import collections
import csv
import hashlib
import importlib.util
import json
from fractions import Fraction
import math
from pathlib import Path
import statistics
import sys

HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


rn = _load("route_net")
rt = _load("rail_table")
ht, pt, ROOT, Refusal, half_up = rt.ht, rt.pt, rt.ROOT, rt.Refusal, rt.half_up
TABLE = ROOT / "archive/twin/route.json"
EXTRACT = ROOT / "archive/twin/extract-route"
FIRST_PRINT = ROOT / "archive/first-print/2026-12-24"
TRUCK_SHA = "40de32942afe6bb1080563ba3948503d612a939d79411b125a32fa081ab611db"
BARGE_SHA = "57c01ef023797c838b565a848424e7094f4c559c9863143e472e9df850fd915d"
ADVISORY_SHA = "442a5b653f33cb9d923aa2cda710cd66d6f3067f9311d0a6ffebf003973b5e3d"
CAPTURED = "2026-12-24T20:44:09.254926Z"  # the last of the files, the waterways' lines
YEARS = (2021, 2022, 2023, 2024)
YEAR = 2024
MILE_KM = Fraction(1609344, 1_000_000)
LOAD_T = 25  # "The truck is assumed to carry 55,000 lbs. or 25 metric tons of grain" (USDA's advisory)
HAULS = ("25 miles", "100 miles", "200 miles")
SHORT_TON = Fraction(90_718_474, 100_000_000)
# River miles of the ends of USDA's stretches, at the docks of their towns in the Corps' list (TRN-DOCKS). The Upper
# Mississippi's count from the mouth of the Ohio, the Illinois' from its own mouth, the Ohio's from Pittsburgh and the
# Lower Mississippi's from the Head of Passes.
OHIO_MOUTH, OHIO_LENGTH, ILLINOIS_MOUTH, NEW_ORLEANS = 954, 981, 218, 98
UPPER, ILLINOIS, OHIO, LOWER = "upper", "illinois", "ohio", "lower"
STRETCHES = {
    "La Crosse – Minneapolis": (UPPER, 697, 856), "Dubuque – Genoa": (UPPER, 580, 679),
    "Keithsburg – Savanna": (UPPER, 429, 538), "Meyer Light – Meekers Landing": (UPPER, 343, 418),
    "Winfield – Canton": (UPPER, 239, 343), "Cape Girardeau –Grafton": (UPPER, 50, 218),
    "Birds Point – Buffalo Island": (UPPER, 2, 28), "Chicago": (ILLINOIS, 320, 327),
    "Lockport - Lemont": (ILLINOIS, 291, 300), "Seneca – Joliet": (ILLINOIS, 253, 287),
    "Chillicothe – Marseilles": (ILLINOIS, 180, 248), "Kingston Mines – Peoria": (ILLINOIS, 146, 161),
    "Hardin – Havana": (ILLINOIS, 17, 119), "Madison – Silver Grove": (OHIO, 559, 459),
    "Louisville - Jeffersonville": (OHIO, 612, 597), "Owensboro": (OHIO, 756, 756),
    "Paducah – Warrick": (OHIO, 935, 774), "Linda – Cairo": (LOWER, 876, 954), "Tiptonville": (LOWER, 875, 875),
    "Heloise – Caruthersville": (LOWER, 831, 846), "Richardson Landing – Huffman Landing": (LOWER, 769, 827),
    "Friars Point – Helena": (LOWER, 653, 660), "Memphis - West Memphis": (LOWER, 734, 728),
    "Desoto Landing – Hurricane Point": (LOWER, 571, 609), "Letsworth – Greenville": (LOWER, 303, 537),
    "Yellowbend": (LOWER, 553, 553),
}
TRUCK, RAIL, BARGE = "truck", "rail", "barge"
WAYS = TRUCK, RAIL, BARGE
SHIP = "ship"
MOST = 25  # the longest list of terminals or counties in an answer
CHARGES = (0, 5, 10, 20)
DEARER, TRUCKS = (0, 5, 10, 15), (100, 120, 150, 200)
BANDS = (10, 20, 30, 40, 50)
ANSWERS = ROOT / "fixtures/twin/route_answers.json"
ASKED = (  # from, to, dollars for the terminal, percent of the rates
    (None, None, None, {}), ("2300284", None, None, {}), (None, "48029", None, {}), ("2300284", "47157", None, {}),
    ("2000038", "17031", None, {}), ("2300284", "47157", "12.50", {TRUCK: 120, RAIL: 90, BARGE: 202}),
    (None, "06075", "8", {TRUCK: 120}), (None, None, "5", {TRUCK: 150}),
)
CREDIT = ("U.S. Department of Transportation, Bureau of Transportation Statistics (National Transportation Atlas: "
          "Federal Railroad Administration, Federal Highway Administration, U.S. Army Corps of Engineers); Surface "
          "Transportation Board; U.S. Department of Agriculture, Agricultural Marketing Service; U.S. Geological "
          "Survey; Mine Safety and Health Administration; U.S. Environmental Protection Agency; U.S. Census Bureau. "
          "Computed from their data by this project")


def read(name, folder=EXTRACT):
    with open(folder / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


# ------------------------------------------------------------------------------------------------------ the prices

def line_through(points):
    """(value at 0, rise per unit) of the least-squares line through [(weight, x, y)], as fractions."""
    w = sum(p[0] for p in points)
    x, y = (sum(p[0] * p[k] for p in points) / Fraction(w) for k in (1, 2))
    rise = (sum(p[0] * (p[1] - x) * (p[2] - y) for p in points) / sum(p[0] * (p[1] - x) ** 2 for p in points))
    return y - rise * x, rise


def mills(dollars):
    """Whole thousandths of a dollar."""
    return whole(dollars * 1000)


def whole(x):
    return half_up(x.numerator, x.denominator)


def as_line(fixed, per_mile, to_km=None):
    """A line of cost: thousandths of a dollar per ton at 0 km, and for each 1000 km."""
    return {"to_km": str(to_km) if to_km else None, "fixed": str(mills(fixed)),
            "per_1000_km": str(mills(per_mile / MILE_KM * 1000))}


def truck_costs(rows, year, hauls=HAULS):
    """[(miles, dollars per ton)] of USDA's hauls, the mean of the year's quarters."""
    found = []
    for haul in hauls:
        rates = [Fraction(r["rate_mile_trukload"]) for r in rows
                 if r["region"] == "National" and r["distance"] == haul and r["year"] == str(year)]
        if len(rates) != 4:
            raise Refusal(f"USDA has {len(rates)} quarters of {haul} in {year}")
        miles = int(haul.split()[0])
        found.append((miles, sum(rates) / 4 * miles / LOAD_T))
    return found


def truck_lines(costs):
    """Two lines: up to the middle haul, and from there on."""
    (a, y), (b, z), (c, top) = costs
    near, far = (z - y) / (b - a), (top - z) / (c - b)
    return [as_line(y - near * a, near, whole(b * MILE_KM)), as_line(z - far * b, far)]


def rail_line(rows):
    """(dollars per ton at 0 miles, per mile) of a year's waybills for cement on one bill, as they were billed."""
    points = [(r["carried"], r["miles"], Fraction(r["billed"], r["carried"]) / SHORT_TON) for r in rows
              if r["rebill"] == rt.THROUGH and not r["filled"] and r["miles"] and r["carried"]]
    return line_through(points)  # cents and hundredths of short tons: both hundredths


def gulf_miles(river, a, b):
    """Miles from the middle of a stretch down to New Orleans."""
    middle = Fraction(a + b, 2)
    return {UPPER: OHIO_MOUTH + middle, ILLINOIS: OHIO_MOUTH + ILLINOIS_MOUTH + middle,
            OHIO: OHIO_MOUTH + OHIO_LENGTH - middle, LOWER: middle}[river] - NEW_ORLEANS


def barge_points(rows, year):
    """[(1, miles to New Orleans, dollars per metric ton)] of USDA's stretches: the mean of the weeks with a rate."""
    of = collections.defaultdict(list)
    for r in rows:
        if r["year"] == str(year) and r["price_per_ton"]:
            of[r["river_system_location"]].append(Fraction(r["price_per_ton"]))
    if set(of) != set(STRETCHES):
        raise Refusal(f"USDA's stretches are not the ones known: {sorted(set(of) ^ set(STRETCHES))}")
    return [(1, gulf_miles(*STRETCHES[name]), sum(rates) / len(rates) / SHORT_TON) for name, rates in of.items()]


def rates(folder=EXTRACT):
    """The lines of cost of `YEAR`, and what each carrier cost in the other years against it."""
    trucks = csv_file("AMS-TRUCK", TRUCK_SHA, "truck_rates.csv")
    barges = csv_file("AMS-BARGE", BARGE_SHA, "barge_rates.csv")
    known = json.loads(rt.TABLE.read_text(encoding="utf-8"))["checks"]["railroads"]
    if known["year"] != str(YEAR):
        raise Refusal(f"the railroads' own reports in {rt.TABLE.name} are of {known['year']}")
    scale = (Fraction(int(known["dollars"]), int(known["tons"]))
             / Fraction(int(known["sample_dollars"]), int(known["sample_tons"])))
    truck, rail, barge = {}, {}, {}
    for year in YEARS:
        truck[year] = truck_costs(trucks, year, HAULS[1:2])[0][1]
        rail[year] = tuple(scale * x for x in rail_line(rt.loads(year)))
        barge[year] = line_through(barge_points(barges, year))
    points = barge_points(barges, YEAR)
    off = sorted(abs(barge[YEAR][0] + barge[YEAR][1] * x - y) for _, x, y in points)
    shortest = min(x for _, x, _ in points)
    middle = {"truck": truck.get, "rail": lambda y: rail[y][0] + rail[y][1] * 500,
              "barge": lambda y: barge[y][0] + barge[y][1] * 500}
    return {
        "year": str(YEAR), "unit": "thousandths of a dollar per metric ton",
        "truck": {"load_t": str(LOAD_T), "lines": truck_lines(truck_costs(trucks, YEAR))},
        "rail": {"scaled_to_percent": rt.st.percent(float(scale), 1), "lines": [as_line(*rail[YEAR])]},
        "barge": {"lines": [as_line(barge[YEAR][0] + barge[YEAR][1] * shortest, 0, whole(shortest * MILE_KM)),
                            as_line(*barge[YEAR])]},
        # What a haul cost in each year as a percentage of `YEAR`: 100 miles by truck, 500 by rail or barge.
        "years": [{"year": str(y), **{way: str(whole(100 * of(y) / of(YEAR))) for way, of in middle.items()}}
                  for y in YEARS],
    }, {"stretches": str(len(points)), "median_off": dollars(mills(statistics.median(off))),
        "most_off": dollars(mills(off[-1])), "mean_rate": dollars(mills(sum(p[2] for p in points) / len(points)))}


def csv_file(source, digest, name):
    path = FIRST_PRINT / source / digest / name
    if pt.sha256(path) != digest:
        raise Refusal(f"{path} is not the archived file")
    with open(path, encoding="utf-8-sig", newline="") as f:
        return list(csv.DictReader(f))


# --------------------------------------------------------------------------------------------------------- the ways

def cost(rate, km, percent=100):
    """Thousandths of a dollar per ton for `km` whole kilometres."""
    line = next(x for x in rate["lines"] if x["to_km"] is None or km <= int(x["to_km"]))
    return half_up((int(line["fixed"]) * 1000 + int(line["per_1000_km"]) * km) * percent, 100_000)


def dollars(thousandths):
    """Dollars and cents."""
    cents = half_up(thousandths, 10)
    return f"{'-' if cents < 0 else ''}{abs(cents) // 100}.{abs(cents) % 100:02}"


class Ways:
    """All ways of the table with their costs. A way is (cost, carrier, terminal or None)."""

    def __init__(self, table, terminal=0, percent=None):
        """`terminal` is in thousandths of a dollar per ton, `percent` {carrier: its rate in percent of the table's}."""
        by = {way: (percent or {}).get(way, 100) for way in WAYS}
        self.table, self.terminal, self.percent = table, terminal, by
        starts = len(table["origins"])
        self.road = [dict(zip(row[::2], row[1::2])) for row in table["road"]]
        self.last = [{j: cost(table["rates"][TRUCK], km, by[TRUCK]) for j, km in row.items()} for row in self.road]
        self.first = [[] for _ in range(starts)]  # (carrier, terminal, cost to it)
        for i, row in enumerate(table["rail"]):
            self.first[i] += [(RAIL, t, cost(table["rates"][RAIL], km, by[RAIL])) for t, km in enumerate(row)
                              if km is not None]
        for i, t, km, river in table["water"]:
            if river:
                self.first[i].append((BARGE, t, cost(table["rates"][BARGE], km, by[BARGE])))
        # By lake or sea there is no public rate, only a length: {place: {terminal: km}}.
        self.ships = collections.defaultdict(dict)
        for i, t, km, river in table["water"]:
            if not river:
                self.ships[i][t] = km
        self.starts = starts

    def of(self, i):
        """{carrier: {county: (cost, terminal)}}: the cheapest way of each carrier from place `i`."""
        found = {TRUCK: {j: (c, None) for j, c in self.last[i].items()}, RAIL: {}, BARGE: {}}
        for way, t, before in self.first[i]:
            mine = found[way]
            for j, after in self.last[self.starts + t].items():
                whole = before + self.terminal + after
                if j not in mine or (whole, t) < mine[j]:
                    mine[j] = whole, t
        return found

    def best(self, i):
        """{county: (cost, carrier, terminal)}: the cheapest way from place `i`; of equal ones truck, then rail."""
        found = {}
        for way, mine in self.of(i).items():
            for j, (c, t) in mine.items():
                if j not in found or c < found[j][0]:
                    found[j] = c, way, t
        return found

    def cheapest(self):
        """[(cost, carrier, terminal, place)] for each county, over all places."""
        found = [None] * len(self.table["counties"])
        for i in range(self.starts):
            for j, (c, way, t) in self.best(i).items():
                if found[j] is None or c < found[j][0]:
                    found[j] = c, way, t, i
        return found


def part(n, whole):
    """n of `whole` in percent with one decimal."""
    tenths = half_up(1000 * n, whole)
    return f"{tenths // 10}.{tenths % 10}"


def tonnes(table, counties):
    return sum(int(table["counties"][j][3]) for j in counties)


def nation(table, ways):
    """How cement would come to all counties if each took the cheapest way there is."""
    found = ways.cheapest()
    whole = tonnes(table, range(len(found)))
    by = {way: [j for j, f in enumerate(found) if f[1] == way] for way in WAYS}
    return {
        "tons": str(whole),
        "dollars_per_t": dollars(half_up(sum(f[0] * int(c[3]) for f, c in zip(found, table["counties"])), whole)),
        "ways": [{"way": way, "counties": str(len(mine)), "tons": str(tonnes(table, mine)),
                  "percent": part(tonnes(table, mine), whole)} for way, mine in by.items()],
        "within": [{"dollars_per_t": str(d), "tons": str(tonnes(table, [j for j, f in enumerate(found)
                                                                        if f[0] <= d * 1000]))} for d in BANDS],
    }


# -------------------------------------------------------------------------------------------------------- the checks

def quartiles(values):
    return [f"{x:.2f}" for x in statistics.quantiles(values, n=4)]


def region_ways(table, homes, stops):
    """{(region, region): [miles by rail from a place in the first to a terminal in the second]}."""
    found = collections.defaultdict(list)
    for home, row in zip(homes, table["rail"]):
        for stop, km in zip(stops, row):
            if km:
                found[home, stop].append(float(km / float(MILE_KM)))
    return found


def check_miles(moves, between):
    """The waybills' miles between two regions, over the middle one of the table's ways between them."""
    ratios, held = [], 0
    for m in moves:
        ours = between.get((m["from"], m["to"]))
        if not ours or m["from"] == m["to"] or not m["miles"]:
            continue
        theirs = int(m["miles"])
        ratios.append(theirs / statistics.median(ours))
        held += 0.9 * min(ours) <= theirs <= 1.1 * max(ours)
    return {"pairs": str(len(ratios)), "waybill_over_map_quartiles": quartiles(ratios), "within": str(held)}


def check_chosen(table, by_year, homes, stops, regions):
    """Where cement took the train from one region to another, was the train the cheaper way?"""
    tons = [int(c[3]) for c in table["counties"]]
    of = collections.defaultdict(list)
    for j, region in enumerate(regions):
        if tons[j]:
            of[region].append(j)

    def dearer(ways, a, b):
        """Dollars per ton that the train costs more than the truck; None if the table has no way by rail."""
        # A road that was not measured because it is too long costs at least as much as the longest that was.
        far = cost(table["rates"][TRUCK], rn.FAR_KM, ways.percent[TRUCK])
        truck, rail = {}, {}
        for i in (i for i, home in enumerate(homes) if home == a):
            to_there = [(t, before) for way, t, before in ways.first[i] if way == RAIL and stops[t] == b]
            for j in of[b]:
                truck[j] = min(truck.get(j, far), ways.last[i].get(j, far))
                for t, before in to_there:
                    if j in ways.last[ways.starts + t]:
                        rail[j] = min(rail.get(j, math.inf), before + ways.last[ways.starts + t][j])
        more = [(tons[j], rail[j] - truck[j]) for j in rail]
        return sum(t * x for t, x in more) / sum(t for t, _ in more) / 1000 if more else None

    moved = {year: collections.Counter() for year in by_year}
    for year, rows in by_year.items():
        for (a, b), mine in rt.pairs(rows).items():
            if a != b and max(int(a), int(b)) <= rt.AT_HOME:
                moved[year][a, b] = sum(r["carried"] for r in mine)
    more = {percent: {pair: dearer(ways, *pair) for pair in sorted(set().union(*moved.values()))}
            for percent in TRUCKS for ways in [Ways(table, 0, {TRUCK: percent})]}
    found = []
    for year, carried in moved.items():
        priced = {pair: c for pair, c in carried.items() if more[100][pair] is not None}

        def share(percent, most):
            return rt.st.percent(sum(c for pair, c in priced.items() if more[percent][pair] <= most)
                                 / sum(priced.values()), 0)

        found.append({"year": str(year), "tons": str(rt.metric(sum(carried.values()))),
                      "priced": str(rt.metric(sum(priced.values()))),
                      "rail_dearer_by_at_most": {str(d): share(100, d) for d in DEARER},
                      "if_trucks_cost": {str(p): share(p, 0) for p in TRUCKS}})
    return found


def by_carrier():
    """What customers got by each carrier in 2023, and what went to terminals, from table 10 of USGS's yearbook."""
    rows = ht.yearbook(rt.CARRIERS_SHEET)
    if rows[2].get("A") != rt.CARRIERS_TITLE or rows[13].get("A", "").strip() != "2023:":
        raise Refusal("the yearbook's table of carriers is not where it was")

    def total(row, columns):
        return str(1000 * sum(int(rows[row][c]) for c in columns if rows[row][c] != "--"))

    names = {14: "Railroad", 15: "Truck", 16: "Barge and boat"}
    if {n: rows[n]["A"] for n in names} != names:
        raise Refusal("the yearbook's carriers are not where they were")
    return {"year": "2023", "from_plants_to_terminals": {w: total(n, "CE") for w, n in zip(WAYS, (15, 14, 16))},
            "to_customers": {w: total(n, "GIKM") for w, n in zip(WAYS, (15, 14, 16))}}


# ------------------------------------------------------------------------------------------------- the table itself

def build(folder=EXTRACT):
    haul = json.loads(ht.TABLE.read_text(encoding="utf-8"))
    prices, barge_line = rates(folder)
    origins, stops = rn.origins(), read("terminals.csv", folder)
    track = {r["place"]: r["km"] for r in read("track.csv", folder)}
    at = {o[0]: i for i, o in enumerate(origins)}
    stop = {t["id"]: i for i, t in enumerate(stops)}
    water = {}
    road = [[] for _ in range(len(origins) + len(stops))]
    for r in read("road.csv", folder):
        i = at[r["place"]] if r["place"] in at else len(origins) + stop[r["place"]]
        road[i] += [int(r["county"]), int(r["km"])]
    rail = [[None] * len(stops) for _ in origins]
    for r in read("rail.csv", folder):
        rail[at[r["from"]]][stop[r["to"]]] = kilometres(r["miles"])
    owner = {dock: at[place] for place, dock in rn.SHIPS.items()}
    of_dock = {dock: i for i, t in enumerate(stops) for dock in t["docks"].split()}
    for r in read("water.csv", folder):
        key = owner[r["from"]], of_dock[r["to"]]
        way = -int(r["river"]), kilometres(r["miles"])  # a terminal with several docks takes the best of them
        water[key] = min(water.get(key, way), way)
    table = {
        "schema": "twin-route/1", "last_evidence_us": pt.micros(CAPTURED), "credit": CREDIT,
        "sources": sources(haul),
        "extracts": {f.name: pt.sha256(f) for f in sorted(folder.iterdir())},
        "rates": prices,
        "checks": {},
        "origins": [{"id": o[0], "name": o[1], "state": o[2], "kind": o[3], "track_km": track[o[0]] or None,
                     "on_rail": any(x is not None for x in rail[i]), "dock": rn.SHIPS.get(o[0])}
                    for i, o in enumerate(origins)],
        "terminals": [{"id": t["id"], "name": t["name"], "state": t["state"], "docks": t["docks"].split()}
                      for t in stops],
        "counties": county_rows(haul),
        "road": road,
        "rail": rail,
        "water": [[i, t, km, -river] for (i, t), (river, km) in sorted(water.items())],
    }
    table["checks"] = checks(table, haul, stops, origins, barge_line)
    return table


def kilometres(miles):
    return whole(Fraction(miles) * MILE_KM)


def county_rows(haul):
    """[code, state, name, tons used in the months of archive/twin/haul.json]."""
    names = {}
    for rows in ht.counties().values():
        for name, _, point, code in rows:
            names[name, tuple(point)] = code
    return [[names[name, tuple(point)], state, name, tons] for state, name, tons, *point in haul["places"]]


def checks(table, haul, stops, origins, barge_line):
    listed = [(r["code"], r["county"], r["state"]) for r in rt.read("counties.csv")]
    regions = rt.county_regions(haul["places"], listed)
    known = rt.plant_regions(haul["places"], regions)
    homes = [known.get(o[0]) or rt.region_at(o[4], haul["places"], regions) for o in origins]
    ends = [rt.region_at(ht.on_earth(t["latitude"], t["longitude"]), haul["places"], regions) for t in stops]
    moves = json.loads(rt.TABLE.read_text(encoding="utf-8"))["moves"]
    by_year = {year: rt.loads(year) for year in YEARS}
    places = [p[3:] for p in haul["places"]]
    longer = [km / away for o, row in zip(origins, table["road"]) for j, km in zip(row[::2], row[1::2])
              if (away := ht.metres(o[4], places[j]) / 1000) > 40]
    return {
        "rail_miles": check_miles(moves, region_ways(table, homes, ends)),
        "rail_chosen": check_chosen(table, by_year, homes, ends, regions),
        "barge_line": barge_line,
        "road": {"over_straight_line_quartiles": quartiles(longer)},
        "ways": {"usgs": by_carrier(), "cheapest": [
            {"terminal": str(charge), "percent": {w["way"]: w["percent"] for w in
                                                  nation(table, Ways(table, charge * 1000))["ways"]}}
            for charge in CHARGES]},
    }


def sources(haul):
    known = json.loads(rt.TABLE.read_text(encoding="utf-8"))["sources"]
    atlas = "https://geodata.bts.gov/"

    def files(*names):
        return {rn.FILES[n][1]: rn.FILES[n][0] for n in names}

    return {
        "TRN-DOCKS": {"url": atlas, "files": files("docks")},
        "TRN-11": {"url": atlas, "files": files("rail_lines", "rail_nodes")},
        "TRN-04": {"url": atlas, "files": files("water_lines", "water_nodes")},
        "TRN-FAF-NET": {"url": atlas, "files": files("road")},
        "AMS-TRUCK": {"url": "https://agtransport.usda.gov/d/fxkn-2w9c",
                      "files": {"truck_rates.csv": TRUCK_SHA, "GTOR4thQtr2024.pdf": ADVISORY_SHA}},
        "AMS-BARGE": {"url": "https://agtransport.usda.gov/d/7spn-fbua", "files": {"barge_rates.csv": BARGE_SHA}},
        "TRN-06": known["TRN-06"], "USGS-05": known["USGS-05"],
        "CEN-CENPOP": haul["sources"]["CEN-CENPOP"],
    }


# ------------------------------------------------------------------------------------------------------- the answers

def found_place(table, asked):
    """The number of a plant or port, by its id."""
    return next((i for i, o in enumerate(table["origins"]) if o["id"] == asked), None)


def found_county(table, asked):
    """The number of a county, by the five digits of its code."""
    return next((j for j, c in enumerate(table["counties"]) if c[0] == asked), None)


def county(row):
    return dict(zip(("code", "state", "name", "tons"), row))


def leg(table, ways, i, j, way, price, t):
    """One way from place `i` to county `j` in full; `price` is None for a ship."""
    said = {"way": way, "dollars_per_t": None if price is None else dollars(price), "terminal": None, "km": None}
    if t is None:
        return {**said, "truck_km": str(ways.road[i][j])}
    km = table["rail"][i][t] if way == RAIL else next(w[2] for w in table["water"] if w[:2] == [i, t])
    stop = table["terminals"][t]
    return {**said, "terminal": {k: stop[k] for k in ("id", "name", "state")}, "km": str(km),
            "truck_km": str(ways.road[ways.starts + t][j])}


def all_ways(table, ways, i, j):
    """Each carrier's cheapest way, the cheapest first, and what a terminal may cost before the truck is cheaper."""
    mine = {way: f[j] for way, f in ways.of(i).items() if j in f}
    found = []
    for way, (price, t) in sorted(mine.items(), key=lambda kv: (kv[1][0], WAYS.index(kv[0]))):
        spare = None if t is None or TRUCK not in mine else dollars(mine[TRUCK][0] - price + ways.terminal)
        found.append({**leg(table, ways, i, j, way, price, t), "terminal_may_cost": spare})
    near = [(after, km, t) for t, km in ways.ships[i].items()
            if (after := ways.road[ways.starts + t].get(j)) is not None]
    if near:
        found.append({**leg(table, ways, i, j, SHIP, None, min(near)[2]), "terminal_may_cost": None})
    return found


def within(table, mine):
    """The tons used in the counties that a place can reach for so many dollars per ton."""
    return [{"dollars_per_t": str(d), "tons": str(tonnes(table, [j for j, f in mine.items() if f[0] <= d * 1000]))}
            for d in BANDS]


def reach(table, ways, i, first):
    """How much of the market a place can bring cement to at what cost, and where no other can do it for less."""
    return {"within": within(table, ways.best(i)),
            "cheapest_for": {"counties": str(len(first)), "tons": str(tonnes(table, first))}}


def stops_of(table, ways, i):
    """The terminals on the place's own cheapest ways, with the counties and tons behind each, the most tons first."""
    behind = collections.defaultdict(list)
    for j, (_, way, t) in ways.best(i).items():
        if t is not None:
            behind[t, way].append(j)
    rows = sorted((-tonnes(table, js), t, way, len(js)) for (t, way), js in behind.items())
    return [{**{k: table["terminals"][t][k] for k in ("id", "name", "state")}, "way": way, "counties": str(n),
             "tons": str(-less)} for less, t, way, n in rows[:MOST]]


def map_of(table, found):
    """[code, dollars per ton, carrier, place, terminal or None] for each county that has a way.

    `found` is {county: (cost, carrier, terminal, place)}.
    """
    return [[table["counties"][j][0], dollars(cost), way, table["origins"][i]["id"],
             None if t is None else table["terminals"][t]["id"]] for j, (cost, way, t, i) in sorted(found.items())]


def answer(table, start=None, end=None, terminal=0, percent=None):
    """What `fconc twin route` works out for a place, a county, both or none; `start` and `end` are their numbers."""
    ways = Ways(table, terminal, percent)
    if start is not None and end is not None:
        return {"ways": all_ways(table, ways, start, end)}
    if end is not None:
        rows = [(f[end], i) for i in range(ways.starts) if end in (f := ways.best(i))]
        return {"places": [{**{k: table["origins"][i][k] for k in ("id", "name", "state", "kind")},
                            **leg(table, ways, i, end, way, price, t)}
                           for (price, way, t), i in sorted(rows, key=lambda r: (r[0][0], r[1]))]}
    cheapest = ways.cheapest()
    if start is not None:
        first = [j for j, f in enumerate(cheapest) if f[3] == start]
        rows = sorted(first, key=lambda j: (-int(table["counties"][j][3]), j))[:MOST]
        return {**reach(table, ways, start, first), "terminals": stops_of(table, ways, start),
                "markets": [{**county(table["counties"][j]), **leg(table, ways, start, j, *cheapest[j][1:2],
                                                                   cheapest[j][0], cheapest[j][2])} for j in rows],
                "map": map_of(table, {j: (*way, start) for j, way in ways.best(start).items()})}
    of = collections.defaultdict(list)
    for j, f in enumerate(cheapest):
        of[f[3]].append(j)
    return {"nation": nation(table, ways),
            "places": [{**{k: o[k] for k in ("id", "name", "state", "kind")}, **reach(table, ways, i, of[i])}
                       for i, o in enumerate(table["origins"])],
            "map": map_of(table, dict(enumerate(cheapest)))}


def answers(table):
    """What the program says to `ASKED`, which `fconc twin route` must say too."""
    found = []
    for start, end, terminal, percent in ASKED:
        words = [w for name, value in (("from", start), ("to", end), ("terminal", terminal), *percent.items())
                 if value is not None for w in (f"--{name}", str(value))]
        i = None if start is None else found_place(table, start)
        j = None if end is None else found_county(table, end)
        found.append({"args": words, "data": answer(table, i, j, mills(Fraction(terminal or 0)), percent)})
    return ("[" + ",\n".join(json.dumps(x, ensure_ascii=False, separators=(",", ":")) for x in found) + "]\n").encode()


def encode(table):
    """One line per place, terminal, county and row of ways, so a change to one is one line of the diff."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    long = "origins", "terminals", "counties", "road", "rail", "water"
    return ("{" + ",\n".join(f"{line(k)}:" + ("[\n" + ",\n".join(map(line, v)) + "\n]" if k in long else line(v))
                             for k, v in table.items()) + "}\n").encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--from", dest="start", metavar="ID")
    parser.add_argument("--to", dest="end", metavar="CODE")
    parser.add_argument("--terminal", type=Fraction, default=Fraction(0), metavar="DOLLARS")
    for way in WAYS:
        parser.add_argument(f"--{way}", type=int, default=100, metavar="PERCENT")
    args = parser.parse_args()
    if not (args.check or args.write):
        table = json.loads(TABLE.read_text(encoding="utf-8"))
        start = None if args.start is None else found_place(table, args.start)
        end = None if args.end is None else found_county(table, args.end)
        if (start is None) != (args.start is None) or (end is None) != (args.end is None):
            raise Refusal("no such place or county in the table; a county has five digits")
        said = answer(table, start, end, mills(args.terminal), {way: getattr(args, way) for way in WAYS})
        print(json.dumps(said, ensure_ascii=False, indent=1))
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(answers(table))
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != answers(table):
        print(f"{TABLE} or {ANSWERS.name} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['origins'])} places, {len(table['terminals'])} terminals, "
          f"{len(data)} bytes, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as error:
        print(error, file=sys.stderr)
        sys.exit(3)
