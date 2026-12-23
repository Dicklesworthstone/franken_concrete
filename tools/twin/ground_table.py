#!/usr/bin/env python3
"""Build archive/twin/ground.json: real ground for the gym's day, San Antonio in Texas (plan §44.28, BD-115).

    python3 -I tools/twin/ground_table.py --check | --write
    python3 -I tools/twin/ground_table.py --extract      copy the county's lines out of Census's file on homes

The toy day has three made-up plants, sites anywhere in a square, and roads 1.3 times as long as a straight line. This
table has real ones instead, for Bexar County:

- `plants`: the places of `archive/twin/readymix.json` in the county that one operator runs, `OPERATOR`. The table
  names them by EPA's id and address. Nothing here says how that firm works: orders, trucks, times and costs of a
  day stay made up.
- `homes`: where homes were built. Census asks a sample of households when their home was built, and gives an estimate
  for each block group: `new_homes`, built in 2020 or later (CEN-ACS-BUILT, asked from 2020 to 2024). A day draws its
  sites by that number, at the point in the middle of the group's people in 2020 (CEN-CENPOP-BG). Shops, roads and
  other work are not in it, and a street that is newer than the group's middle can lie some way from it.
- the metres by road from each plant to each home, along the streets of Census's TIGER/Line file for 2025 (CEN-15).

A road here is the shortest way along the lines of the file, without the trails, paths and parking lots in `LEFT_OUT`.
The file does not say which streets are one-way, where a turn is forbidden or how fast traffic runs, and draws no
bridge, so a truck's way can be longer. A freeway (S1100) can be entered and left only where a ramp ends on it or
where it begins or ends itself. A plant or home reaches the net at the nearest point of a street, in a straight line.

`checks` compares roads with straight lines. `all` is the metres of every pair of plant and home added up, by road over
straight. `nearest` is the same for each home and the plant nearest to it by road, by new homes. The toy day takes
1.3 for both. `road_by_people` is the mean way to the nearest plant if sites lay where people live. `in_doubt` is the
share of the new homes in groups whose own 90% margin is larger than the estimate: how many were built in one group is
uncertain, and in the county much less, as `new_homes_margin` shows.

`at_osha` says which plants reported injuries to OSHA for 2024 from the same house number and street of the city, so
were at work then; the two sources give two of them ZIP codes that differ by one.
"""

import argparse
from collections import defaultdict
import csv
import hashlib
import heapq
import importlib.util
import io
import json
import math
from pathlib import Path
import struct
import sys
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("readymix_table", HERE / "readymix_table.py")
rt = importlib.util.module_from_spec(spec)
sys.modules["readymix_table"] = rt
spec.loader.exec_module(rt)
ht, pt, ROOT, Refusal = rt.ht, rt.pt, rt.ROOT, rt.Refusal

TABLE = ROOT / "archive/twin/ground.json"
NAME, COUNTY, OPERATOR = "san-antonio", "48029", "ALAMO CONCRETE PRODUCTS"
CITY = ("TX", "SAN ANTONIO")
MIDDLE = (29.45, -98.5)  # degrees; x and y of the table are metres east and north of it
STREETS_SHA = "67b5686a91f1f0748bde16f9bb3decb3aae0b5b50f72a47bbe8c05d467067b82"
STREETS = ht.CAPTURED / "CEN-15" / STREETS_SHA / "tl_2025_48029_roads.zip"
HOMES_SHA = "f4b0c7e64580af850d09806582e4f5bb865af04c5af19a1aae36c47e8b6252ef"
HOMES = ht.CAPTURED / "CEN-CENPOP-BG" / HOMES_SHA / "CenPop2020_Mean_BG48.txt"
BUILT_SHA = "806d6cb18e8e6c0855e065eca99164b07334cc32f521899aa45a4415ef7d380e"
BUILT = pt.OBJECTS / BUILT_SHA / "acsdt5y2024-b25034.dat"
SINCE_2020, ITS_MARGIN = "B25034_E002", "B25034_M002"
GROUP, WHOLE = "1500000US" + COUNTY, "0500000US" + COUNTY  # the block groups of the county, and the county
EXTRACT = ROOT / "archive/twin/extract-ground/acsdt5y2024-b25034-48029.dat"
EXTRACT_SHA = "093664f39ccb35f1c0a9d6472c10aa4b78be5e4106278e332dba42901a3d4ac4"
SOURCES = {
    "CEN-15": pt.source(STREETS_SHA, STREETS.name, "streets of Bexar County, Texas, 2025",
                        "2026-12-23T08:59:03.148049Z",
                        "https://www2.census.gov/geo/tiger/TIGER2025/ROADS/" + STREETS.name),
    "CEN-CENPOP-BG": pt.source(HOMES_SHA, HOMES.name, "population and its center by block group, 2020",
                               "2026-12-23T08:58:52.784601Z",
                               ht.CENSUS + "reference/cenpop2020/blkgrp/" + HOMES.name),
    "CEN-ACS-BUILT": pt.source(BUILT_SHA, BUILT.name, "homes by year built and block group, 2020 to 2024",
                               "2026-12-23T10:33:40.201757Z",
                               "https://www2.census.gov/programs-surveys/acs/summary_file/2024/table-based-SF/data/"
                               "5YRData/" + BUILT.name),
    "EPA-01": rt.SOURCES["EPA-01"], "OSHA-02": rt.SOURCES["OSHA-02"],
}
LAST_EVIDENCE_US = "1798022020201757"
CREDIT = ("U.S. Census Bureau, 2025 TIGER/Line Shapefiles, 2020 Census Centers of Population and 2020-2024 American "
          "Community Survey 5-Year Estimates, table B25034; U.S. EPA, Facility Registry Service, December 8, 2026")
FREEWAY, RAMP = "S1100", "S1630"
# Trails for off-road cars, walks, stairs, lines that only Census needs, parking lots, bicycle and bridle paths.
LEFT_OUT = {"S1500", "S1710", "S1720", "S1750", "S1780", "S1820", "S1830"}
CELL_M = 500


def flat():
    """The function that turns degrees into metres east and north of `MIDDLE`, on the GRS 80 ellipsoid."""
    a, f = 6378137.0, 1 / 298.257222101
    e2, sine = f * (2 - f), math.sin(math.radians(MIDDLE[0]))
    w = math.sqrt(1 - e2 * sine * sine)
    east = math.radians(1) * a / w * math.cos(math.radians(MIDDLE[0]))
    north = math.radians(1) * a * (1 - e2) / w ** 3
    return lambda latitude, longitude: ((longitude - MIDDLE[1]) * east, (latitude - MIDDLE[0]) * north)


def lines(data):
    """(class, [(longitude, latitude)]) of each street of a TIGER/Line file."""
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        names = {Path(name).suffix: name for name in archive.namelist()}
        dbf, shp = archive.read(names[".dbf"]), archive.read(names[".shp"])
    count, start, width = struct.unpack("<IHH", dbf[4:12])
    at, column = 1, None
    for head in range(32, start - 1, 32):
        size = dbf[head + 16]
        if dbf[head:head + 11].rstrip(b"\0") == b"MTFCC":
            column = slice(at, at + size)
        at += size
    if column is None or struct.unpack("<i", shp[32:36])[0] != 3:
        raise Refusal("the street file has other columns or shapes")
    here, found = 100, []
    for i in range(count):
        length = struct.unpack(">i", shp[here + 4:here + 8])[0]
        parts, points = struct.unpack("<ii", shp[here + 44:here + 52])
        if parts != 1:
            raise Refusal(f"street {i} has {parts} parts")
        flat_list = struct.unpack(f"<{2 * points}d", shp[here + 56:here + 56 + 16 * points])
        found.append((dbf[start + i * width:][column].decode(), list(zip(flat_list[::2], flat_list[1::2]))))
        here += 8 + 2 * length
    if here != len(shp):
        raise Refusal("the street file has more shapes than rows")
    return found


def net(streets, metres):
    """{point: {next point: metres}} of the largest connected net. A point is (longitude, latitude, on a freeway)."""
    near, ramps = defaultdict(dict), set()

    def join(a, b, length):
        if length < near[a].get(b, math.inf):
            near[a][b] = near[b][a] = length

    for kind, points in streets:
        if kind in LEFT_OUT:
            continue
        for a, b in zip(points, points[1:]):
            if a != b:
                join((*a, kind == FREEWAY), (*b, kind == FREEWAY),
                     math.dist(metres(a[1], a[0]), metres(b[1], b[0])))
        if kind == RAMP:
            ramps.update((points[0], points[-1]))
    for point in [p for p in near if p[2]]:
        street = (*point[:2], False)
        if street in near and (point[:2] in ramps or len(near[point]) == 1):
            join(point, street, 0.0)
    left, best = set(near), set()
    while len(left) > len(best):
        piece = [left.pop()]
        for point in piece:
            more = near[point].keys() & left
            left -= more
            piece.extend(more)
        best = max(best, set(piece), key=len)
    return {point: near[point] for point in best}


def nearest_on(streets, metres):
    """The function that gives (metres to it, point) of the street point nearest a place."""
    cells = defaultdict(list)
    for point in streets:
        if not point[2]:
            at = metres(point[1], point[0])
            cells[int(at[0] // CELL_M), int(at[1] // CELL_M)].append((at, point))

    def find(place):
        x, y = (int(v // CELL_M) for v in place)
        ring, best = 0, (math.inf, None)
        while best[0] > (ring - 1) * CELL_M:  # what lies outside the rings seen so far is farther than that
            for a in range(x - ring, x + ring + 1):
                for b in range(y - ring, y + ring + 1):
                    if max(abs(a - x), abs(b - y)) == ring:
                        best = min([best, *((math.dist(place, at), point) for at, point in cells.get((a, b), ()))])
            ring += 1
        return best

    return find


def distances(streets, start):
    """Metres from a point of the net to every other (Dijkstra)."""
    done, waiting = {}, [(0.0, start)]
    while waiting:
        far, point = heapq.heappop(waiting)
        if point in done:
            continue
        done[point] = far
        for other, length in streets[point].items():
            if other not in done:
                heapq.heappush(waiting, (far + length, other))
    return done


def extracted():
    """Of Census's file for the whole country, the head and the lines of the county and its block groups."""
    if not BUILT.exists():
        raise Refusal(f"FCONC-REF-272: {BUILT} is not in the object store (tools/week1/objects.py)")
    head, *rows = ht.digest_checked(BUILT, BUILT_SHA).splitlines(keepends=True)
    return head + b"".join(row for row in rows if row.startswith((WHOLE.encode(), GROUP.encode())))


def built():
    """({block group: (homes built in 2020 or later, its 90% margin)}, the same for the county)."""
    rows = csv.DictReader(io.StringIO(ht.digest_checked(EXTRACT, EXTRACT_SHA).decode()), delimiter="|")
    found = {row["GEO_ID"]: (int(row[SINCE_2020]), int(row[ITS_MARGIN])) for row in rows}
    county = found.pop(WHOLE)
    if sum(new for new, _ in found.values()) != county[0]:
        raise Refusal("the block groups' new homes do not add up to the county's")
    return {group.removeprefix("1500000US"): pair for group, pair in found.items()}, county


def homes():
    """[(block group, latitude, longitude, people)] of the county, without block groups where nobody lives."""
    text = ht.digest_checked(HOMES, HOMES_SHA).decode("utf-8-sig")
    rows = [row for row in csv.DictReader(io.StringIO(text)) if row["STATEFP"] + row["COUNTYFP"] == COUNTY]
    return [(COUNTY + row["TRACTCE"] + row["BLKGRPCE"], float(row["LATITUDE"]), float(row["LONGITUDE"]),
             int(row["POPULATION"])) for row in rows if int(row["POPULATION"])]


def plants():
    """The operator's fixed places in the county, in the order of their first EPA id."""
    table = json.loads(rt.TABLE.read_text(encoding="utf-8"))
    rows = [dict(zip(table["columns"], row, strict=True)) for row in table["places"]]
    return sorted((row for row in rows if row["county"] == COUNTY and row["name"].startswith(OPERATOR)
                   and row["latitude"] and not row["portable"]), key=lambda row: row["epa_ids"][0])


def reported():
    """The (house number, street) of each ready-mix plant of the city that sent OSHA its injuries for 2024."""
    rows = csv.DictReader(io.StringIO(ht.digest_checked(rt.OSHA, rt.OSHA_SHA).decode()))
    own = [row for row in rows if (row["state"], row["city"].upper()) == CITY]
    return {rt.address(row["street_address"], row["zip_code"])[1:] for row in own}


def ratio(road, straight):
    return f"{road / straight:.3f}"


def build():
    metres = flat()
    streets = net(lines(ht.digest_checked(STREETS, STREETS_SHA)), metres)
    find = nearest_on(streets, metres)
    people = [(group, metres(north, east), count) for group, north, east, count in homes()]
    new, (total, margin) = built()
    if any(count for group, (count, _) in new.items() if group not in {group for group, _, _ in people}):
        raise Refusal("homes were built in a block group without a middle")
    reached = [find(at) for _, at, _ in people]
    at_osha = reported()
    own, ways, straights = [], [], []
    for row in plants():
        at = metres(float(row["latitude"]), float(row["longitude"]))
        gap, start = find(at)
        far = distances(streets, start)
        ways.append([round(gap + far[point] + rest) for rest, point in reached])
        straights.append([math.dist(at, home) for _, home, _ in people])
        own.append({"epa_id": row["epa_ids"][0], "address": row["address"], "zip": row["zip"],
                    "at": [round(v) for v in at], "at_osha": rt.address(row["address"], row["zip"])[1:] in at_osha})
    count = [new[group][0] for group, _, _ in people]
    sites = [j for j, n in enumerate(count) if n]
    by_road = sum(min(way[j] for way in ways) * count[j] for j in sites)
    by_line = sum(min(row[j] for row in straights) * count[j] for j in sites)
    by_people = sum(min(way[j] for way in ways) * n for j, (_, _, n) in enumerate(people))
    rows = sorted([*(round(v) for v in people[j][1]), count[j], people[j][0], [way[j] for way in ways]] for j in sites)
    if len({tuple(row[:2]) for row in rows}) != len(rows):
        raise Refusal("two block groups have one point")
    return {
        "schema": "twin-ground/2", "last_evidence_us": LAST_EVIDENCE_US, "credit": CREDIT, "sources": SOURCES,
        "name": NAME, "county": COUNTY, "new_homes": str(total), "new_homes_margin": str(margin), "plants": own,
        "checks": {
            "road_over_straight": {"all": ratio(sum(way[j] for way in ways for j in sites),
                                                sum(row[j] for row in straights for j in sites)),
                                   "nearest": ratio(by_road, by_line)},
            "mean_m_to_nearest": {"road": str(by_road // total), "straight": str(round(by_line / total)),
                                  "road_by_people": str(by_people // sum(n for _, _, n in people))},
            "in_doubt": ratio(sum(n for n, wide in new.values() if n < wide), total),
            "largest_m_to_a_street": str(round(max(reached[j][0] for j in sites))),
        },
        "home_columns": ["x", "y", "new_homes", "block_group", "road_m"], "homes": rows,
    }


def encode(table):
    """One line for each plant and home."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    return ("{" + ",\n".join(
        f"{line(k)}:" + ("[\n" + ",\n".join(map(line, v)) + "\n]" if k in ("plants", "homes") else line(v))
        for k, v in table.items()) + "}\n").encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    for name in ("check", "write", "extract"):
        action.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.extract:
        EXTRACT.parent.mkdir(exist_ok=True)
        EXTRACT.write_bytes(extracted())
        print(f"{EXTRACT.relative_to(ROOT)}: sha256 {pt.sha256(EXTRACT)}")
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
    elif not TABLE.exists() or TABLE.read_bytes() != data:
        print(f"{TABLE} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['plants'])} plants, {len(table['homes'])} homes, "
          f"sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
