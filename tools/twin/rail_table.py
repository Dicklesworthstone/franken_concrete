#!/usr/bin/env python3
"""Build archive/twin/rail.json: cement that moved by rail in the United States, 2021 to 2024 (plan §44.31, BD-118).

    python3 -I tools/twin/rail_table.py --check | --write | --extract
    python3 -I tools/twin/rail_table.py [--from CODE] [--to CODE]

Railroads must give the Surface Transportation Board a sample of their waybills. The Board publishes a part of each one
(TRN-06): the commodity, the tons, the billed revenue, the miles, and the regions where the load began and ended.
No other source in this archive says who ships cement to whom. It covers rail, about a fifth of US cement.

A region is a "business economic area": a city and the counties around it. The Board names a region only where at least
three stations share the traffic, so a null is not zero. A region's name starts with its city, and `plants`
counts the cement plants of archive/twin/plants.json in its counties.

- `moves` holds each pair of regions that the Board named for loads on one bill from start to end (rebill code 0), with
  metric tons a year. The sample has about one waybill in five, so every number is an estimate. `error` is its standard
  error: each waybill was drawn by chance, on its own, with the chance that its expansion factor states.
- A railroad that takes a load over from another may write a new bill, whose start is only the place where the two
  railroads meet. `totals` counts such a load by its last bill (code 3) and not by its first (code 1). `last_bills` and
  `first_bills` hold the tons of both. The last ones are more: some first railroads need not report, and some may have
  called their bill a whole one. Those loads are counted twice, for at most the difference of the two.
- Some waybills give cars and no tons. They count with the year's mean tons a car, and `filled` is their part. The
  error does not cover this guess.
- `prices` are dollars billed per metric ton. Railroads may disguise what a contract pays, and the Board warns that any
  comparison of these numbers may mislead.

`checks` sets the table beside numbers it was not made from:
- `usgs`: the tons that USGS's yearbook says left plants and terminals by rail.
- `railroads`: the tons and revenue that the six largest railroads reported for cement in 2024, and dollars a ton. The
  sample also has smaller railroads, down to 4,500 carloads a year. The railroads' workbooks say nothing about copying,
  so only these numbers are kept here (`RAILROADS`).
- `map`: archive/twin/shock.json guesses from distance alone who supplies whom. If cement is made or landed where it
  boards the train, and used where it leaves it, then what one region sends another by rail is a floor for all that it
  sends there, and tons by rail beyond the map's are tons that the map lacks. Neither always holds: USGS says that
  most cement on rails goes to a terminal, and trucks carry it on from there. `ends_beyond` counts the regions that
  lack tons. The map sends the tons of whole USGS districts, so regions that share a district are taken together. The
  numbers are given for maps with other reaches too, and for one where distance does not count (`any`). The reach in
  use was chosen on USGS's shipments to 2015, before these waybills were read. `largest_gaps` are those of the last
  year. Loads from or to other countries are left out, and so are loads from regions without a plant or port on the
  map (`no_source`): they were made elsewhere.

`archive/twin/extract-rail` holds the cement waybills, each behind its line number in the Board's file, and the names
and counties of the regions from its guide. The guide's list lacks Broomfield in Colorado and most of Virginia's cities.
They are put with the nearest county of their state that it has.
"""

import argparse
import collections
import csv
import hashlib
import importlib.util
import io
import itertools
import json
import math
from pathlib import Path
import re
import subprocess
import sys
import zipfile

HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


st = _load("shock_table")
ht, mt, pt = st.ht, st.mt, st.pt
ROOT, Refusal, half_up = pt.ROOT, pt.Refusal, st.half_up
TABLE = ROOT / "archive/twin/rail.json"
EXTRACT = ROOT / "archive/twin/extract-rail"
YEARS = {
    2021: "41ea8f18681c432ac2fecd031289b9de2b060fcf720ef6ecd7f0175f918e96bb",
    2022: "82bd0f0fb8001c54da27657e6e618b33fe561c65fce0375ce6ee65ef343bb8e8",
    2023: "18bb2aa402b38d80fbfa798b6f046c997c46a894bd05b93abc5aa16b88e26776",
    2024: "244e9dcb1430d9a40ff57b94b3ab472a806ec0d4225473859f75fa7709cc2249",
}
CAPTURED = "2026-12-24T18:53:10.334742Z"  # the last of the five files
GUIDE = "b3126e68cd0089c7a69b33dd75c9fc982b5ab313d17841b27045139d0f5f9710"
GUIDE_PDF = ROOT / f"archive/first-print/2026-12-24/TRN-06/{GUIDE}/2024-STB-Waybill-Reference-Guide.pdf"
CEMENT = b"32411"  # STCC: hydraulic cement, natural, portland or masonry
# The guide's table 4-6: name to (first, last) column, from 1.
COLUMNS = {
    "rebill": (88, 88), "cars": (11, 14), "tons": (41, 47), "dollars": (55, 63), "factor": (95, 99), "miles": (89, 92),
    "from": (104, 106), "to": (126, 128),
}
CODES = ("rebill", "from", "to")
WIDTH = 247
THROUGH, FIRST, LAST = "0", "1", "3"  # rebill codes: one bill from start to end; the first and last of several
UNKNOWN = "000"
AT_HOME = 172  # codes above are Canada's provinces, Puerto Rico and Mexico
SHORT_TON, METRIC_TON = 90_718_474, 100_000_000  # hundredths of a gram
WHOLE = 100  # the Board's expansion factors are in hundredths
BANDS = (0, 100, 200, 300, 400, 500, 750, 1000)
REACHES = (50, 100, 150, 200, 300, 400, 800)
MISSED = 5
CARRIERS_SHEET = 11
CARRIERS_TITLE = "SHIPMENTS OF PORTLAND AND BLENDED CEMENT IN THE UNITED STATES, BY TYPE OF CARRIER1, 2"
# Commodity 32411 in the annual reports for 2024 (49 CFR 1248), from
# https://www.stb.gov/reports-data/economic-data/freight-commodity-statistics/ on 2026-12-24: short tons that ended on
# the railroad's own lines (begun there, taken over), gross freight revenue in dollars, file and its SHA-256.
RAILROADS = {
    "BNSF": (4_650_383, 508_839, 200_158_979, "QCS-BNSF-2024.xlsx",
             "d8205f598fa9bfba6a41fa6f9be91f7bbbd7d71b891396d7263331deb0c58d0b"),
    "CPKC": (756_294, 550_843, 29_752_320, "QCS-SOO-KCSR-2024.xlsx",
             "c33b2c60bed8de4cc07aac8cbe4375f6f760ecbf0d229d730445f6133e16d975"),
    "CSX": (2_054_507, 2_597_737, 163_798_946, "QCS-CSX-2024.xlsx",
            "104e730397c5c1666127c4dbfa3bc8489a0c995a9631ce6cbae3c618f9a8d575"),
    "Grand Trunk": (0, 11_851, 2_445_926, "QCS-GTC-2024.xls",
                    "2fe647b7249469a1ac19fe328fd0815f6a63f99f2c582d888668a0dabcc71446"),
    "Norfolk Southern": (3_123_635, 1_288_918, 119_418_341, "QCS-NS-2024.xlsx",
                         "edc2ba54b3d66f57124b41738c7471d6e5cc2bb52d14fc2b80c5cd8b135dc651"),
    "Union Pacific": (7_301_294, 1_059_934, 264_224_156, "QCS-UP-2024.xlsx",
                      "21fc330fb3a9a4b0bca84c24754ff18f7e24c98657210d74a51279ff85e29840"),
}
# Our county, letters only, to the guide's name for it.
SPELLED = {
    ("CA", "SANBERNARDINO"): "SANBERNARDIN", ("CA", "SANLUISOBISPO"): "SANLUISOBIS", ("CO", "ARCHULETA"): "ARCHULETTA",
    ("DC", "DISTRICTOFCOLUMBIA"): "DISTOFCOLUMBIA", ("FL", "MIAMIDADE"): "DADE", ("FL", "STLUCIE"): "STLUCIEN",
    ("LA", "EASTFELICIANA"): "EASTFELICIAN", ("LA", "EASTBATONROUGE"): "EBATONROUGE",
    ("LA", "JEFFERSONDAVIS"): "JEFFDAVIS", ("LA", "STJOHNTHEBAPTIST"): "STJOHN",
    ("LA", "WESTBATONROUGE"): "WBATONROUGE", ("LA", "WESTFELICIANA"): "WESTFELICIAN",
    ("MD", "BALTIMORECITY"): "BALTCITY", ("MD", "PRINCEGEORGES"): "PRINCEGEORGE",
    ("MI", "GRANDTRAVERSE"): "GRANDTRAVERS", ("MN", "LAKEOFTHEWOODS"): "LAKEINWOODS",
    ("MN", "YELLOWMEDICINE"): "YELLOWMED", ("MO", "CAPEGIRARDEAU"): "CAPEGIRARDEA",
    ("MS", "JEFFERSONDAVIS"): "JEFFERSONDAV", ("MT", "LEWISANDCLARK"): "LEWISCLARK",
    ("NH", "HILLSBOROUGH"): "HILLSBORO", ("NM", "DOAANA"): "DONAANA", ("NV", "CARSONCITY"): "ORMSBY",
    ("PA", "NORTHUMBERLAND"): "NORTHUMBERLAN", ("SD", "OGLALALAKOTA"): "SHANNON",
    ("TX", "SHACKELFORD"): "SHACKLEFORD", ("VA", "KINGANDQUEEN"): "KINGQUEEN",
    ("VA", "LOUDOUN"): "LOUDON", ("VA", "NORTHUMBERLAND"): "NORTHUMBERLAN", ("VA", "PRINCEWILLIAM"): "PRINCEWILLIA",
    ("VA", "VIRGINIABEACH"): "VIRGINIABCH",
    # Cut from another county after the guide's list was made.
    ("AZ", "LAPAZ"): "YUMA", ("NM", "CIBOLA"): "VALENCIA",
}
CREDIT = "Surface Transportation Board, Public Use Waybill Sample. Added up from its data by this project"


def waybills(path):
    """The cement waybills in one of the Board's zips: (line number, line)."""
    with zipfile.ZipFile(path) as z:
        names = [n for n in z.namelist() if n.endswith(".txt")]
        if len(names) != 1:
            raise Refusal(f"{path.name} holds the text files {names}")
        with z.open(names[0]) as f:
            for number, line in enumerate(f, 1):
                if line[35:40] == CEMENT:
                    yield number, line.rstrip(b"\r\n")


def guide_text():
    """The guide's words, column after column, as poppler's pdftotext gives them."""
    if pt.sha256(GUIDE_PDF) != GUIDE:
        raise Refusal(f"{GUIDE_PDF} is not the archived guide")
    done = subprocess.run(["pdftotext", "-raw", str(GUIDE_PDF), "-"], capture_output=True, text=True, check=True)
    return done.stdout


def read_guide(text):
    """([(code, name)], [(code, county, state)]) of the guide's tables 4-4 and 4-5."""
    text = text.replace("\f", "\n")  # a new page starts on the last line of the one before
    start, middle = text.rindex("\nTable 4-4. STB BEA Codes\n"), text.rindex("\nTable 4-5. ")
    end = text.index("\nTable 4-6. ", middle)
    names = []
    for line in text[start:middle].splitlines():
        line = line.partition("Business Services")[0].rstrip()
        code = re.fullmatch(r"(\d{3}) (.+)", line)
        whole = names and (int(names[-1][0]) > AT_HOME or re.search(r", [A-Z]{2}(-[A-Z]{2})*$", names[-1][1]))
        if code:
            names.append([code[1], code[2]])
        elif names and not whole:
            names[-1][1] += ("" if names[-1][1].endswith("-") else " ") + line
    row = re.compile(r"(\d{3}) ([A-Z][A-Z .'&/>-]*?) ([A-Z]{2})")
    lines = [line.strip() for line in re.findall(r"^\d{3} [A-Z].*$", text[middle:end], re.M)]
    counties = [m.groups() for m in map(row.fullmatch, lines) if m]
    odd = [line for line in lines if not row.fullmatch(line)]
    if [int(code) for code, _ in names] != list(range(1, 186)) or odd:
        raise Refusal(f"the guide's regions are not where they were: {len(names)} names, odd lines {odd[:5]}")
    return [tuple(n) for n in names], counties


def write_rows(name, head, rows):
    with open(EXTRACT / name, "w", encoding="utf-8", newline="") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(head)
        out.writerows(rows)
    print(f"{name}: {len(rows)} rows")


def extract():
    """Copy the cement waybills and the guide's two tables out of the archived files."""
    EXTRACT.mkdir(parents=True, exist_ok=True)
    for year, digest in YEARS.items():
        path = pt.OBJECTS / digest / f"PublicUseWaybillSample{year}.zip"
        if not path.exists():
            raise Refusal(f"FCONC-REF-272: {path} is not in the object store (tools/week1/objects.py)")
        if pt.sha256(path) != digest:
            raise Refusal(f"{path} is not the archived file")
        rows = []
        for number, line in waybills(path):
            if len(line) != WIDTH:
                raise Refusal(f"line {number} of {path.name} has {len(line)} characters")
            cells = {k: line[a - 1:b].decode("ascii") for k, (a, b) in COLUMNS.items()}
            rows.append([number, *(v if k in CODES else int(v) for k, v in cells.items())])
        write_rows(f"cement-{year}.csv", ["line", *COLUMNS], rows)
    names, counties = read_guide(guide_text())
    write_rows("names.csv", ["code", "name"], names)
    write_rows("counties.csv", ["code", "county", "state"], counties)


def read(name, folder=EXTRACT):
    with open(folder / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def loads(year, folder=EXTRACT):
    """The cement waybills of a year.

    `carried` is the hundredths of short tons that a waybill stands for, and `billed` the cents. The Board also gives
    expanded numbers, from its planned sampling rates; its guide says that the rate each waybill really had is better.
    A waybill without tons gets the year's mean tons a car, and `filled` says so.
    """
    found = [{k: row[k] if k in CODES else int(row[k]) for k in COLUMNS} for row in read(f"cement-{year}.csv", folder)]
    known = [r for r in found if r["tons"]]
    cars, tons = sum(r["cars"] * r["factor"] for r in known), sum(r["tons"] * r["factor"] for r in known)
    for r in found:
        r["filled"] = not r["tons"]
        r["carried"] = r["tons"] * r["factor"] or half_up(r["cars"] * r["factor"] * tons, cars)
        r["billed"] = r["dollars"] * r["factor"]
    return found


def metric(carried):
    """Whole metric tons of hundredths of short tons."""
    return half_up(carried * SHORT_TON, METRIC_TON * WHOLE)


def together(rows):
    """Metric tons that these waybills stand for, as text."""
    return str(metric(sum(r["carried"] for r in rows)))


def letters(name):
    return re.sub(r"[^A-Z]", "", name.upper().replace("SAINTE", "STE").replace("SAINT", "ST"))


def county_regions(places, counties):
    """The code of the region that each place of the haul table lies in."""
    listed = {(state, letters(name)): code for code, name, state in counties}
    if len(listed) != len(counties):
        raise Refusal("the guide lists a county twice")
    found = [listed.get((s, letters(name))) or listed.get((s, SPELLED.get((s, letters(name)), "")))
             for s, name, *_ in places]
    known = collections.defaultdict(list)
    for place, code in zip(places, found):
        if code:
            known[place[0]].append((place[3:], code))
    return [code or min(known[p[0]], key=lambda k: math.dist(k[0], p[3:]))[1] for p, code in zip(places, found)]


def region_at(at, places, regions):
    """The region of the county whose people live nearest to a point."""
    return min(zip(places, regions), key=lambda p: math.dist(p[0][3:], at))[1]


def plant_regions(places, regions):
    """{MSHA's id: region} of the cement plants on the mainland, by their counties."""
    known = {(state, letters(name)): code for (state, name, *_), code in zip(places, regions)}
    return {p["msha_id"]: known[p["state"], letters(p["county"].replace("(City)", ""))]
            for p in json.loads(pt.TABLE.read_text(encoding="utf-8"))["plants"]
            if p["shown_as"] == "cement plant" and p["state"] not in ("AK", "HI", "PR")}


def estimate(rows):
    """{tons, error, filled, waybills}: metric tons, the standard error of the sample, and what is guessed from cars."""
    square = sum(r["carried"] ** 2 * (1 - WHOLE / r["factor"]) for r in rows)
    return {"tons": together(rows), "error": str(round(math.sqrt(square) * SHORT_TON / METRIC_TON / WHOLE)),
            "filled": together([r for r in rows if r["filled"]]), "waybills": str(len(rows))}


def pairs(rows):
    """{(from, to): waybills} of the loads on one bill whose two regions the Board names."""
    found = collections.defaultdict(list)
    for r in rows:
        if r["rebill"] == THROUGH and UNKNOWN not in (r["from"], r["to"]):
            found[r["from"], r["to"]].append(r)
    return found


def moves(by_year, names):
    """One row for each pair of regions, the largest first. A year without the pair is null."""
    split = {year: pairs(rows) for year, rows in by_year.items()}
    found = []
    for a, b in sorted(set().union(*split.values())):
        rows = [r for of in split.values() for r in of.get((a, b), ())]
        tons = sum(r["carried"] for r in rows)
        found.append({
            "from": a, "from_name": names[a], "to": b, "to_name": names[b],
            "miles": str(half_up(sum(r["carried"] * r["miles"] for r in rows), tons)) if tons else None,
            "years": [estimate(of[a, b]) if (a, b) in of else None for of in split.values()],
        })
    return sorted(found, key=lambda m: (-sum(int(y["tons"]) for y in m["years"] if y), m["from"], m["to"]))


def totals(year, rows):
    """All cement that a railroad delivered in a year, by what the Board names of it."""
    ended = [r for r in rows if r["rebill"] in (THROUGH, LAST)]
    kinds = collections.defaultdict(list)
    for r in ended:
        kinds[r["from"] != UNKNOWN, r["to"] != UNKNOWN].append(r)
    return {
        "year": str(year), **estimate(ended),
        "both_named": together(kinds[True, True]), "only_from_named": together(kinds[True, False]),
        "only_to_named": together(kinds[False, True]), "none_named": together(kinds[False, False]),
        "in_moves": together([r for r in kinds[True, True] if r["rebill"] == THROUGH]),
        "first_bills": together([r for r in rows if r["rebill"] == FIRST]),
        "last_bills": together([r for r in rows if r["rebill"] == LAST]),
        "from_abroad": together([r for r in ended if int(r["from"]) > AT_HOME]),
        "to_abroad": together([r for r in ended if int(r["to"]) > AT_HOME]),
    }


def per_ton(cents, carried):
    """Dollars per metric ton, as text."""
    price = half_up(cents * METRIC_TON * WHOLE, carried * SHORT_TON)
    return f"{price // 100}.{price % 100:02}"


def prices(rows):
    """Dollars billed per metric ton, by the miles of the load."""
    found = []
    for low, high in zip(BANDS, (*BANDS[1:], None)):
        mine = [r for r in rows if r["rebill"] == THROUGH and not r["filled"] and r["miles"]
                and low < r["miles"] <= (high or math.inf)]
        found.append({"miles_over": str(low), "miles_to": str(high) if high else None, "tons": together(mine),
                      "dollars_per_t": per_ton(sum(r["billed"] for r in mine), sum(r["carried"] for r in mine))})
    return found


def carriers():
    """{year: tons that left plants and terminals by rail}, from table 10 of USGS's yearbook."""
    rows = ht.yearbook(CARRIERS_SHEET)
    if rows[2].get("A") != CARRIERS_TITLE or rows[4].get("A") != "(Thousand metric tons)":
        raise Refusal("the yearbook's table of carriers is not where it was")
    found, year = {}, None
    for n in sorted(rows):
        head = rows[n].get("A", "").strip()
        if re.fullmatch(r"20\d\d:", head):
            year = int(head[:4])
        elif head == "Railroad":
            found[year] = 1000 * sum(int(rows[n][c]) for c in "CEGIKM" if rows[n][c] != "--")
    return found


def rail_beyond(sent, of, starts, real):
    """[(tons beyond, to, from, rail tons, map's tons)] for each region that got more by rail than a map sends in all.

    `sent[i][j]` is what origin i sends to region j, `of[code]` the number of a region, and `starts[code]` the origins
    that lie in it. An origin is a USGS district or a port, so regions can share one and its tons. For each region at
    the end every set of regions at the start is tried, and the one with the most tons beyond counts; of several with
    as many, the one with the fewest regions. The largest gap is first.
    """
    ends = collections.defaultdict(dict)
    for (a, b), tons in real.items():
        ends[b][a] = tons
    found = []
    for b, tons in ends.items():
        tried = []
        for some in (c for n in range(1, len(tons) + 1) for c in itertools.combinations(sorted(tons), n)):
            rail = sum(tons[a] for a in some)
            drawn = sum(sent[i][of[b]] for i in sorted(set().union(*(starts[a] for a in some))))
            tried.append((rail - drawn, b, some, rail, drawn))
        found.append(max(tried, key=lambda row: (round(row[0]), -len(row[2]))))
    return sorted((row for row in found if row[0] > 0), reverse=True)


def check_map(by_year, haul, regions, homes):
    """Does the map of archive/twin/shock.json hold what the railroads carried, with each year's own totals?"""
    cells = st.read_archive()
    shipped = st.by_district(cells, "1A")
    areas, area_of = st.places(haul)
    demand = st.demand_by_area(cells, areas)
    origins, places = haul["origins"], haul["places"]
    codes = sorted(set(regions))
    at = {code: n for n, code in enumerate(codes)}
    of = [at[code] for code in regions]
    starts = collections.defaultdict(set)
    for i, o in enumerate(origins):
        for site in o["sites"]:
            starts[homes.get(site["id"]) or region_at(site["at"], places, regions)].add(i)
    cost = ht.costs(origins, [p[3:] for p in places])
    used = int(json.loads(st.TABLE.read_text(encoding="utf-8"))["reach_km"])
    if used not in REACHES:
        raise Refusal(f"the map's reach is {used} km now")
    now = [int(o["tons"]) for o in origins], [int(p[2]) for p in places]
    found, missed = [], []
    for year, rows in by_year.items():
        real = {pair: sum(r["carried"] for r in of_pair) * SHORT_TON / METRIC_TON / WHOLE
                for pair, of_pair in pairs(rows).items() if max(map(int, pair)) <= AT_HOME}
        no_source = sum(tons for (a, _), tons in real.items() if a not in starts)
        real = {pair: tons for pair, tons in real.items() if pair[0] in starts}
        tons, taken = st.totals_of(year, origins, *now, area_of, shipped, demand)
        by = {str(reach): rail_beyond(st.supply(cost, tons, taken, reach * 1000, of, len(codes), st.ROUGHLY), at,
                                      starts, real) for reach in REACHES}
        parts = [0.0] * len(codes)
        for j, t in zip(of, taken):
            parts[j] += t / sum(taken)
        by["any"] = rail_beyond([[t * part for part in parts] for t in tons], at, starts, real)
        whole = sum(real.values())
        found.append({"year": str(year), "tons": str(round(whole)), "no_source": str(round(no_source)),
                      "pairs": str(len(real)),
                      "ends": str(len({b for _, b in real})),
                      "beyond_percent": {k: st.percent(sum(v[0] for v in gaps) / whole, 1) for k, gaps in by.items()},
                      "ends_beyond": {k: str(len(gaps)) for k, gaps in by.items()}})
        missed = [{"to": b, "from": list(some), "rail_tons": str(round(tons)), "map_tons": str(round(drawn))}
                  for _, b, some, tons, drawn in by[str(used)][:MISSED]]
    return {"reach_km": str(used), "years": found, "largest_gaps": missed}


def build(folder=EXTRACT):
    haul = json.loads(ht.TABLE.read_text(encoding="utf-8"))
    names = {r["code"]: r["name"] for r in read("names.csv", folder)}
    listed = [(r["code"], r["county"], r["state"]) for r in read("counties.csv", folder)]
    regions = county_regions(haul["places"], listed)
    homes = plant_regions(haul["places"], regions)
    plants = collections.Counter(homes.values())
    by_year = {year: loads(year, folder) for year in YEARS}
    rows = moves(by_year, names)
    all_totals = [totals(year, mine) for year, mine in by_year.items()]
    last = max(YEARS)
    ended, dollars = sum(a + b for a, b, *_ in RAILROADS.values()), sum(r[2] for r in RAILROADS.values())
    billed = sum(r["billed"] for r in by_year[last])
    carried = sum(r["carried"] for r in by_year[last] if r["rebill"] in (THROUGH, LAST))
    seen = sorted({m["from"] for m in rows} | {m["to"] for m in rows})
    return {
        "schema": "twin-rail/1", "years": [str(y) for y in YEARS],
        "last_evidence_us": pt.micros(CAPTURED), "credit": CREDIT,
        "sources": {"TRN-06": {
            "url": "https://www.stb.gov/reports-data/waybill/", "captured_at": CAPTURED,
            "files": {**{f"PublicUseWaybillSample{y}.zip": sha for y, sha in YEARS.items()}, GUIDE_PDF.name: GUIDE},
        }, "USGS-05": {**haul["sources"]["USGS-05"], "member": "T10"}},
        "extracts": {f.name: pt.sha256(f) for f in sorted(folder.iterdir())},
        "totals": all_totals,
        "prices": {"year": str(last), "bands": prices(by_year[last])},
        "checks": {
            "usgs": [{"year": str(y), "usgs_tons": str(tons), "sample_tons": next(
                t["tons"] for t in all_totals if t["year"] == str(y))} for y, tons in sorted(carriers().items())],
            "railroads": {
                "year": str(last), "names": list(RAILROADS), "tons": str(metric(ended * WHOLE)),
                "dollars": str(dollars), "dollars_per_t": per_ton(dollars * 100, ended * WHOLE),
                "sample_tons": all_totals[-1]["tons"], "sample_dollars": str(half_up(billed, 100)),
                "sample_dollars_per_t": per_ton(billed, carried)},
            "map": check_map(by_year, haul, regions, homes),
        },
        "regions": [{"code": code, "name": names[code], "plants": str(plants[code]) if int(code) <= AT_HOME else None}
                    for code in seen],
        "moves": rows,
    }


def asked(table, start=None, end=None):
    """The moves from one region, to one region, or both."""
    known = {r["code"] for r in table["regions"]}
    for code in (start, end):
        if code is not None and code not in known:
            raise Refusal(f"{code} is not the code of a region in the table")
    return [m for m in table["moves"] if start in (None, m["from"]) and end in (None, m["to"])]


def encode(table):
    """One line per region and per move, so a change to one is one line of the diff."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    long = "regions", "moves", "totals"
    return ("{" + ",\n".join(f"{line(k)}:" + ("[\n" + ",\n".join(map(line, v)) + "\n]" if k in long else line(v))
                             for k, v in table.items()) + "}\n").encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    for name in ("check", "write", "extract"):
        parser.add_argument(f"--{name}", action="store_true")
    parser.add_argument("--from", dest="start", metavar="CODE")
    parser.add_argument("--to", dest="end", metavar="CODE")
    args = parser.parse_args()
    if args.extract:
        extract()
        return 0
    if not (args.check or args.write):
        for move in asked(json.loads(TABLE.read_text(encoding="utf-8")), args.start, args.end):
            print(json.dumps(move, ensure_ascii=False))
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
    elif not TABLE.exists() or TABLE.read_bytes() != data:
        print(f"{TABLE} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['moves'])} moves between {len(table['regions'])} regions, "
          f"sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as error:
        print(error, file=sys.stderr)
        sys.exit(3)
