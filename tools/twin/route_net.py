#!/usr/bin/env python3
"""Measure the ways cement can take: road, rail and river miles between real places (plan §44.32, BD-119).

    python3 -I tools/twin/route_net.py --extract

It reads five public networks from the object store and writes `archive/twin/extract-route`, from which
tools/twin/route_table.py builds its table. Nothing here is fitted to anything.

- Docks (Corps of Engineers, TRN-DOCKS): every dock in the 48 states whose name or stated purpose has the word cement.
  All 214 were read. `NOT_CEMENT` leaves out those that turned out to be something else: cement for lining oil wells,
  asphalt cement, clinker only, stone or coal. The Corps keeps old names, so a dock of the list may handle none now.
- Rail (Federal Railroad Administration, TRN-11): the lines of the US and Canada that are not out of service, taken up
  or turned into trails. A place is on rail if a point of the network lies within 2 km of it. Who owns a line is not
  looked at, so a way may use tracks that no single railroad runs.
- Water (TRN-04): a dock sits on the river at its own river mile where the Corps gives one, and otherwise at the
  network's nearest point. `river` marks ways that never leave the connected inland rivers and the Gulf's canal,
  which is where barges go. The others cross a lake or the sea.
- Road (Federal Highway Administration's freight network, TRN-FAF): the quickest way for a truck at the speeds the
  network states, and its length.
"""

import argparse
from array import array
import collections
import csv
import heapq
import importlib.util
import io
import json
import math
import multiprocessing
from pathlib import Path
import re
import struct
import sys
import zipfile

HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


ht = _load("haul_table")
pt, ROOT, Refusal = ht.pt, ht.ROOT, ht.Refusal
EXTRACT = ROOT / "archive/twin/extract-route"
TERMINALS = ROOT / "archive/twin/terminals.json"
SMALL = ROOT / "archive/first-print/2026-12-24/TRN-04"
# The archived files, under their digest: the waterways in the repository, the others in the object store.
FILES = {
    "docks": ("db0dabd5981b841e94e10df8cb42fdbc7660bb05d7446ec9f5a9d95c8243a60e", "docks.csv"),
    "rail_lines": ("04069d1fd0131b8270518e8e6f79ec3fdc778f07f394b2734d8ab8c6d554f752", "rail_lines.csv"),
    "rail_nodes": ("68c7edac2ad13501bd016966ce129c3112c3db459443c76d90a87a52ac23f3e1", "rail_nodes.csv"),
    "water_lines": ("0e4cf2df45e1db98429adcad3c1a62ad6a8bde11b5841f02cb46376f0a41f1c7", "water_lines.csv"),
    "water_nodes": ("c5e59207141e41783b88031755a4e146b0ba41cead3cf5651288d51d10c2a6cc", "water_nodes.csv"),
    "road": ("9f13ce23547003948cb595a9b43d00d9a336ef3572f9493948351501efaaee16", "faf_links.zip"),
}
MILE = 1.609344
STATES = set("AL AZ AR CA CO CT DE DC FL GA ID IL IN IA KS KY LA ME MD MA MI MN MS MO MT NE NV NH NJ NM NY NC ND OH OK "
             "OR PA RI SC SD TN TX UT VT VA WA WV WI WY".split())
DRILLING, CLINKER, RAW = ("the cement is for lining oil wells", "it takes in clinker, and no cement",
                          "it handles stone, clinker or coal, and no cement")
NOT_CEMENT = {
    "0WT9": DRILLING, "0TZV": DRILLING, "0WQF": DRILLING, "0W8Q": DRILLING, "0WTA": DRILLING, "0VTW": DRILLING,
    "0ZXY": DRILLING, "0VTV": DRILLING, "0R95": DRILLING, "0ZC7": DRILLING, "0S9B": DRILLING, "0Y6T": DRILLING,
    "0V2J": CLINKER, "0VBB": CLINKER, "0V30": CLINKER, "0XGA": CLINKER,
    "0XTA": RAW, "0TQ0": RAW, "0TWW": RAW, "0W5D": RAW, "0VSY": RAW, "0W05": RAW,
    "0VG5": "the cement is asphalt", "0SK3": "barges only wait here", "0W0G": "barges only wait here",
}
# A cement plant's own dock, where the Corps says that it ships cement; and two ports with a dock of which it says so,
# from which barges reach the rivers.
SHIPS = {
    "0100016": "0XKZ", "0102343": "0Z2V", "1100786": "0W5P", "1300125": "0WPY", "1504469": "0TQ1", "2000038": "0VGF",
    "2000044": "0N15", "2002434": "0VA5", "2300134": "0WV0", "2300188": "0TWV", "2300284": "10WP", "2302171": "0VHF",
    "2302434": "0W4Y", "4500359": "0UGQ", "4502166": "0U5W",
    "port:Houston, TX": "0YKC", "port:New Orleans, LA": "0SA8",
}
OWN_DOCK_KM, PORT_DOCK_KM = 2, 30  # how far a dock may lie from its plant, and from the middle of its port's town
# The Corps puts this dock in the town where the plant is, and at that town's river mile, but its position is 18 km off.
MISPLACED = {"0WPY"}
LEAST_T = 1000
ONE_PLACE_KM = 1
TRACK_KM = 2
# Pueblo's plant is 3.6 km from the map's tracks. But the waybills (TRN-06) name 551,556 tons of cement that left its
# region by rail from 2021 to 2024, and no other place there could have sent them. So it has a track of its own.
OWN_TRACK = {"0504822"}
FAR_KM, NEAR_KM = 600, 240  # the longest road from a plant or port, and from a terminal
IN_SERVICE = {"M", "I", "S", "Y", "O"}
MADE_UP = "Centroid Connector"
ORDINARY = {"Arterial or Major Collector", "Frontage/Service Road", "Facility Access/Circulator Road", "Local Road",
            "Traffic Circle", "Non-Freeway Interstate (Alaska)"}
DETOUR = 1.2  # for the bit between a place and the nearest point of the road network


def opened(name):
    digest, file = FILES[name]
    path = SMALL / digest / file if name.startswith("water") else pt.OBJECTS / digest / file
    if not path.exists():
        raise Refusal(f"FCONC-REF-272: {path} is not in the object store (tools/week1/objects.py)")
    if pt.sha256(path) != digest:
        raise Refusal(f"{path} is not the archived file")
    return path


def rows(name):
    with open(opened(name), encoding="utf-8-sig", newline="") as f:
        return list(csv.DictReader(f))


def write_rows(name, head, found):
    with open(EXTRACT / name, "w", encoding="utf-8", newline="") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(head)
        out.writerows(found)
    print(f"{name}: {len(found)} rows", flush=True)


def km(a, b):
    return ht.metres(a, b) / 1000


# ----------------------------------------------------------------------------------------------------- the places

def cement_docks():
    """The Corps' docks that name cement, and why some of them are left out."""
    kept, out = [], []
    for r in rows("docks"):
        if r["FAC_TYPE"] != "Dock" or r["STATE"] not in STATES or not r["LATITUDE"]:
            continue
        said = [s.strip() for s in re.split(r"[.;]", r["PURPOSE"]) if "cement" in s.lower()]
        if not said and "cement" not in r["NAV_UNIT_NAME"].lower():
            continue
        row = [r["NAV_UNIT_ID"], " ".join(r["NAV_UNIT_NAME"].split()), r["STATE"], r["CITY_OR_TOWN"].strip(),
               r["LATITUDE"], r["LONGITUDE"], r["WTWY"], r["MILE"], " ".join("; ".join(said).split())]
        if r["NAV_UNIT_ID"] in NOT_CEMENT:
            out.append([*row, NOT_CEMENT[r["NAV_UNIT_ID"]]])
        else:
            kept.append([*row, ""])
    if missing := set(NOT_CEMENT) - {r[0] for r in out}:
        raise Refusal(f"the Corps' file no longer lists the docks {sorted(missing)}")
    return sorted(kept) + sorted(out)


def stands_at(plant):
    """Where a cement plant is. MSHA gives a point of the mine, which for ten plants is 5 to 36 km from the plant.

    EPA's inventory of air pollution (EIS) has the place of the stacks. In each of these ten cases it lies within 600 m
    of a railway track. 85 plants are in all three of EPA's lists. Where two of the lists agree within 2 km, EIS is the
    odd one out once, the list of toxic releases (TRIS) once and the one of greenhouse gases (E-GGRT) four times.
    """
    for program in ("EIS", "TRIS", "E-GGRT"):
        if (site := plant["epa"].get(program)) and site["latitude"]:
            return ht.on_earth(site["latitude"], site["longitude"])
    return ht.on_earth(plant["latitude"], plant["longitude"])


def origins():
    """[(id, name, state, kind, place on earth)]: cement plants, and the towns that customs districts are named for.

    Four districts cleared 73 to 222 tons in eight months, and no other less than 15,000. Cement does not land there.
    """
    plants = {p["msha_id"]: p for p in json.loads(pt.TABLE.read_text(encoding="utf-8"))["plants"]}
    found = []
    for o in json.loads(ht.TABLE.read_text(encoding="utf-8"))["origins"]:
        for site in o["sites"] if o["kind"] == "plants" or int(o["tons"]) >= LEAST_T else ():
            if o["kind"] == "plants":
                plant = plants[site["id"]]
                found.append((site["id"], site["name"], plant["state"], "plant", stands_at(plant)))
            else:
                found.append((f"port:{site['name']}", site["name"], site["name"][-2:], "port", site["at"]))
    return found


def terminals(docks):
    """[(id, name, state, latitude, longitude, [docks])]: EPA's terminals and the Corps' docks, near ones as one."""
    known = json.loads(TERMINALS.read_text(encoding="utf-8"))["terminals"]
    found = [[t["id"], t["name"], t["state"], t["latitude"], t["longitude"], []] for t in known
             if t["state"] in STATES and t["latitude"] and t["status"] != "closed"]
    at = [ht.on_earth(t[3], t[4]) for t in found]
    owned = {dock for place, dock in SHIPS.items() if not place.startswith("port:")}
    for dock in docks:
        if dock[0] in owned:
            continue  # it is where a plant loads barges, and no terminal
        here = ht.on_earth(dock[4], dock[5])
        close = min(range(len(found)), key=lambda i: km(at[i], here), default=None)
        if close is not None and km(at[close], here) <= ONE_PLACE_KM:
            found[close][5].append(dock[0])
        else:
            found.append([f"TRN-DOCKS:{dock[0]}", dock[1], dock[2], dock[4], dock[5], [dock[0]]])
            at.append(here)
    return sorted(found), docks


# -------------------------------------------------------------------------------------------------- the networks

def largest_part(links):
    """The nodes of the largest connected part of {node: [(node, length)]}."""
    seen, best = set(), []
    for start in links:
        if start in seen:
            continue
        seen.add(start)
        part = [start]
        for node in part:
            for other, *_ in links[node]:
                if other not in seen:
                    seen.add(other)
                    part.append(other)
        if len(part) > len(best):
            best = part
    return set(best)


def shortest(links, starts):
    """{node: length of the shortest way} from the nodes in `starts`, [(length so far, node)]."""
    done, queue = {}, list(starts)
    heapq.heapify(queue)
    while queue:
        length, node = heapq.heappop(queue)
        if node not in done:
            done[node] = length
            for other, more in links[node]:
                if other not in done:
                    heapq.heappush(queue, (length + more, other))
    return done


class Nearest:
    """The nearest of many points on earth, found through a grid of cubes."""

    def __init__(self, points, cell=20_000):
        self.cell, self.grid = cell, collections.defaultdict(list)
        for key, at in points:
            self.grid[tuple(x // cell for x in at)].append((key, at))

    def __call__(self, at):
        """(key, km), or None if nothing lies within a cell's width."""
        home = [x // self.cell for x in at]
        best = None
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                for dz in (-1, 0, 1):
                    for key, there in self.grid.get((home[0] + dx, home[1] + dy, home[2] + dz), ()):
                        far = km(at, there)
                        if best is None or far < best[1]:
                            best = key, far
        return best if best and best[1] <= self.cell / 1000 else None


def rail_ways(starts, ends):
    """([[start, end, miles]], {place: km to the nearest track}); a port is on rail wherever its town's middle is."""
    links = collections.defaultdict(list)
    for r in rows("rail_lines"):
        if r["NET"] in IN_SERVICE and r["COUNTRY"] in ("US", "CA") and r["MILES"]:
            a, b, miles = r["FRFRANODE"], r["TOFRANODE"], float(r["MILES"])
            links[a].append((b, miles))
            links[b].append((a, miles))
    joined = largest_part(links)
    track = Nearest([(r["FRANODEID"], ht.on_earth(r["y"], r["x"])) for r in rows("rail_nodes")
                     if r["FRANODEID"] in joined])
    at, away = {}, {}
    for place, where in [*starts, *ends]:
        found = track(where)
        away[place] = found[1] if found else None
        if found and (found[1] <= TRACK_KM or place in OWN_TRACK or place.startswith("port:")):
            at[place] = found[0]
    ways, asked = [], [start for start, _ in starts if start in at]
    for start, far in zip(asked, spread_out(rails, [at[a] for a in asked], (links, frozenset(at.values())))):
        ways += [[start, end, f"{far[at[end]]:.1f}"] for end, _ in ends if end in at]
    return ways, away


def rails(start):
    links, wanted = _NET
    return {node: miles for node, miles in shortest(links, [(0.0, start)]).items() if node in wanted}


def spread_out(work, tasks, net, workers=5):
    """The answers of `work` to `tasks`, in order, from several processes that share `net`."""
    global _NET
    _NET = net
    with multiprocessing.get_context("fork").Pool(workers) as pool:
        return pool.map(work, tasks, chunksize=1)


def water_ways(starts, ends):
    """[[start dock, end dock, miles, 1 if on the inland rivers]]; a dock is a row of `cement_docks`."""
    lines = [r for r in rows("water_lines") if r["LENGTH"]]
    every, inland = collections.defaultdict(list), collections.defaultdict(list)
    for r in lines:
        a, b, miles = r["ANODE"], r["BNODE"], float(r["LENGTH"])
        for net in (every, inland) if r["GEO_CLASS"] == "I" and r["FUNC_CLASS"] in ("S", "B") else (every,):
            net[a].append((b, miles))
            net[b].append((a, miles))
    joined, rivers = largest_part(every), largest_part(inland)
    where = {r["NODENUM"]: ht.on_earth(r["y"], r["x"]) for r in rows("water_nodes") if r["y"]}
    near = {True: Nearest([(n, where[n]) for n in rivers if n in where]),
            False: Nearest([(n, where[n]) for n in joined if n in where])}
    by_river = collections.defaultdict(list)
    for r in lines:
        if r["AMILE"] and r["BMILE"] and float(r["AMILE"]) != float(r["BMILE"]):
            by_river[r["WATERWAY"].strip()].append((float(r["AMILE"]), float(r["BMILE"]), r))

    def stands(dock, net, part, river):
        """[(miles, node)]: how far the dock is from the nodes at both ends of its link, or from the nearest node."""
        mile = float(dock[7]) if dock[7] else None
        found = []
        for a, b, r in by_river[dock[6].strip()] if mile is not None else ():
            if min(a, b) <= mile <= max(a, b) and r["ANODE"] in part and r["BNODE"] in part:
                part_way = (mile - a) / (b - a) * float(r["LENGTH"])
                close = min(km(ht.on_earth(dock[4], dock[5]), where[n]) for n in (r["ANODE"], r["BNODE"]))
                if close <= float(r["LENGTH"]) * MILE + 10:  # some river codes are used twice
                    found.append((close, r["LINKNUM"], [(part_way, r["ANODE"]),
                                                        (float(r["LENGTH"]) - part_way, r["BNODE"])]))
        if found:
            return min(found)[1:]
        node = near[river](ht.on_earth(dock[4], dock[5]))
        return (None, [(node[1] / MILE, node[0])]) if node and node[1] <= 12 else (None, [])

    ways = []
    for river, net, part in ((True, inland, rivers), (False, every, joined)):
        at = {d[0]: stands(d, net, part, river) for d in [*starts, *ends]}
        for start in starts:
            link, nodes = at[start[0]]
            if not nodes:
                continue
            far = shortest(net, nodes)
            for end in ends:
                same, stops = at[end[0]]
                if stops and any(n in far for _, n in stops):
                    miles = min(far[n] + more for more, n in stops if n in far)
                    if link is not None and link == same:
                        miles = abs(stops[0][0] - nodes[0][0])
                    ways.append([start[0], end[0], f"{miles:.1f}", int(river)])
    known = {(a, b) for a, b, _, river in ways if river}
    return sorted(w for w in ways if w[3] or (w[0], w[1]) not in known)


def shapes(archive):
    """(attributes, first point, last point) of each line in a zipped shapefile."""
    with zipfile.ZipFile(archive) as z:
        name = {n.rsplit(".", 1)[-1].lower(): n for n in z.namelist()}
        with z.open(name["dbf"]) as dbf, z.open(name["shp"]) as shp:
            dbf, shp = io.BufferedReader(dbf, 1 << 20), io.BufferedReader(shp, 1 << 20)
            head = dbf.read(32)
            count, size, width = struct.unpack("<IHH", head[4:12])
            fields, at = [], 1
            for _ in range((size - 33) // 32):
                f = dbf.read(32)
                fields.append((f[:11].split(b"\0")[0].decode("ascii"), at, at + f[16]))
                at += f[16]
            dbf.read(size - 32 - 32 * len(fields))
            shp.read(100)
            for _ in range(count):
                record = dbf.read(width)
                _, words = struct.unpack(">II", shp.read(8))
                body = shp.read(2 * words)
                if struct.unpack("<I", body[:4])[0] not in (3, 13, 23):
                    continue
                parts, points = struct.unpack("<II", body[36:44])
                start = 44 + 4 * parts
                first = struct.unpack("<dd", body[start:start + 16])
                last = struct.unpack("<dd", body[start + 16 * (points - 1):start + 16 * points])
                yield {k: record[a:b].decode("latin-1").strip() for k, a, b in fields}, first, last


def road_network():
    """(first link of each node, ends, seconds/100, metres, points, the points where a place may join).

    Left out are links that trucks may not use and the network's made-up links to the middle of its zones. A place joins
    at a point on an ordinary road, not on a motorway or its ramps, and only where trucks can both come and go.
    """
    number, ends, ordinary = {}, [], set()
    for r, start, stop in shapes(opened("road")):
        if (r["Country"] != "USA" or r["STATE"] not in STATES or r["Truck"] == "Prohibited"
                or r["Class_Desc"] == MADE_UP):
            continue
        a, b = (number.setdefault((round(x, 5), round(y, 5)), len(number)) for x, y in (start, stop))
        length = round(float(r["LENGTH"]) * MILE * 1000)
        for one, other, minutes, way in ((a, b, r["AB_FreeFlo"], ("0", "1")), (b, a, r["BA_FreeFlo"], ("0", "-1"))):
            if r["DIR"] in way and float(minutes or 0) > 0:
                ends.append((one, other, round(float(minutes) * 6000), length))
                if r["Class_Desc"] in ORDINARY:
                    ordinary.update((one, other))
    ends.sort()
    first = array("i", [0] * (len(number) + 1))
    for one, *_ in ends:
        first[one + 1] += 1
    for i in range(len(number)):
        first[i + 1] += first[i]
    points = [ht.on_earth(y, x) for x, y in number]
    out, back = collections.defaultdict(list), collections.defaultdict(list)
    for one, other, *_ in ends:
        out[one].append(other)
        back[other].append(one)
    hub = max(range(len(points)), key=lambda i: (len(out[i]) + len(back[i]), -i))
    both = reached(out, hub) & reached(back, hub)
    if 10 * len(both) < 9 * len(points):
        raise Refusal(f"only {len(both)} of {len(points)} points of the road network hang together")
    return (first, *(array("i", (e[k] for e in ends)) for k in (1, 2, 3)), points, sorted(both & ordinary))


def reached(links, start):
    """All nodes that ways from `start` lead to."""
    seen, found = {start}, [start]
    for node in found:
        for other in links[node]:
            if other not in seen:
                seen.add(other)
                found.append(other)
    return seen


_NET = None


def quickest(task):
    """{node: metres along the quickest way} from a node, for the nodes in `wanted`, no farther than `most` metres."""
    start, most = task
    first, other, time, length, wanted = _NET
    done, found, queue = bytearray(len(first)), {}, [(0, 0, start)]
    while queue:
        t, m, node = heapq.heappop(queue)
        if done[node]:
            continue
        done[node] = 1
        if node in wanted:
            found[node] = m
        for i in range(first[node], first[node + 1]):
            if not done[other[i]] and m + length[i] <= most:
                heapq.heappush(queue, (t + time[i], m + length[i], other[i]))
    return found


def road_ways(starts, ends, counties):
    """[[place, county's number, km]] by road; `starts` may go farther than `ends`."""
    first, other, time, length, points, joins = road_network()
    print(f"road network: {len(points)} points, {len(joins)} to join at, {len(other)} links", flush=True)
    near = Nearest([(i, points[i]) for i in joins], 60_000)
    middle = [near(at) for at in counties]
    of_node = collections.defaultdict(list)
    for j, found in enumerate(middle):
        if found:
            of_node[found[0]].append((j, found[1]))
    asked = [(place, near(at), most) for group, most in ((starts, FAR_KM), (ends, NEAR_KM)) for place, at in group]
    asked = [a for a in asked if a[1]]
    ways = []
    answers = spread_out(quickest, [(found[0], most * 1000) for _, found, most in asked],
                         (first, other, time, length, frozenset(of_node)))
    for (place, found, most), far in zip(asked, answers):
        for node, metres in far.items():
            for j, gap in of_node[node]:
                whole = metres / 1000 + DETOUR * (gap + found[1])
                if whole <= most:
                    ways.append([place, j, round(whole)])
    return sorted(ways)


def extract(only=()):
    EXTRACT.mkdir(parents=True, exist_ok=True)
    docks = cement_docks()
    ours, (places, _) = origins(), terminals([d for d in docks if not d[-1]])
    where = [(t[0], ht.on_earth(t[3], t[4])) for t in places]
    starts = [(o[0], o[4]) for o in ours]
    dock = {d[0]: d for d in docks}
    for place, own in SHIPS.items():
        away = km(dict(starts)[place], ht.on_earth(dock[own][4], dock[own][5]))
        if away > (PORT_DOCK_KM if place.startswith("port:") else OWN_DOCK_KM) and own not in MISPLACED:
            raise Refusal(f"dock {own} is {away:.1f} km from {place}")
    if not only or "docks" in only:
        write_rows("docks.csv", ["id", "name", "state", "town", "latitude", "longitude", "waterway", "mile", "says",
                                 "left_out"], docks)
        write_rows("terminals.csv", ["id", "name", "state", "latitude", "longitude", "docks"],
                   [[*t[:5], " ".join(t[5])] for t in places])
    if not only or "rail" in only:
        ways, away = rail_ways(starts, where)
        write_rows("rail.csv", ["from", "to", "miles"], ways)
        write_rows("track.csv", ["place", "km"], [[p, "" if d is None else f"{d:.2f}"] for p, d in away.items()])
    if not only or "water" in only:
        used = [d for t in places for d in t[5]]
        write_rows("water.csv", ["from", "to", "miles", "river"],
                   water_ways([dock[d] for d in SHIPS.values()], [dock[d] for d in used]))
    if not only or "road" in only:
        table = json.loads(ht.TABLE.read_text(encoding="utf-8"))
        write_rows("road.csv", ["place", "county", "km"], road_ways(starts, where, [p[3:] for p in table["places"]]))


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    parser.add_argument("--extract", action="store_true", required=True)
    parser.add_argument("--only", nargs="*", default=(), choices=("docks", "rail", "water", "road"))
    extract(parser.parse_args().only)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as error:
        print(error, file=sys.stderr)
        sys.exit(3)
