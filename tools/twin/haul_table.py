#!/usr/bin/env python3
"""Build archive/twin/haul.json: the least that US cement must travel, January to August 2026 (plan §44.26, BD-113).

    python3 -I tools/twin/haul_table.py --check | --write

Nobody publishes where a plant's cement goes. USGS publishes how much each district's plants shipped and how much each
state took (archive/twin/market.json). Many ways of moving the one to the other fit these totals. This table holds the
problem and the least of them: the plan with the fewest ton-kilometres. Real cement travels at least that far, as far
as the shares of ports and counties below are right. No row says what a real plant shipped or where a real load went.

The 48 states that touch each other and Washington, D.C., are in. Alaska, Hawaii and the islands are not.

- An origin is one of USGS's districts, with the tons its plants shipped and the places where its cement plants stand
  (`stands` in archive/twin/plants.json). Which of its plants ships what is unknown, so each ton may start at whichever
  is nearest.
- An origin is also a customs district, at the town it is named for (`towns`; Census gazetteer, CEN-GAZ). The plants
  ship less than the states take. The rest came through ports, and is split among them like the cement, without
  clinker, that cleared customs there in the same months. Cement can be used far from where it cleared.
- All that these plants shipped is taken to stay in the 48 states and D.C. Up to 869,676 t of it, 1.5%, may have gone
  abroad, to Alaska, Hawaii or Puerto Rico instead; USGS does not say. Then so much more came through ports.
- USGS counts the tons that each state took, and divides five large states into 11 areas (`areas`). An area's tons are
  split among its counties by the people who lived there in 2020, and sit at each county's center of population
  (Census, CEN-CENPOP). That split is a guess: cement per head differs widely between states.
- A distance is the straight line between two places, through the ground: whole metres between points on the WGS 84
  ellipsoid. No road or railway is shorter.

`least_haul` finds the plan. Nobody has to trust it: `proven` turns the origins' `value_m` into a floor that no plan
can beat, and the plan's own haul equals that floor to the last ton-metre.

`value_m` is what one more ton at an origin would save in ton-metres, if the origin worth least shipped one ton less.

`checks` asks whether the least plan resembles the real industry, with numbers it was not given:
- `ports`: if imports could land at any of the ports, would the least haul choose the ports that customs saw?
- `prices`: are the districts where a ton is worth most also those where USGS found the highest prices in 2023?
- `areas`: if people had to divide the five states' tons among USGS's areas too, how many would land in a wrong one?
  And if the jobs at ready-mix plants had to?
- `ready_mix_jobs`: the least haul if an area's tons follow the jobs at ready-mix plants (Census, CEN-02 and CEN-03),
  and how many tons that moves to another county.
- `any_spread`: the least haul if each area's cement could be used in any of its counties. It needs no guess about
  counties, and is a floor under every way of spreading an area's cement over them.
"""

import argparse
import csv
import hashlib
import importlib.util
import io
import json
import math
from collections import Counter
from decimal import Decimal
from fractions import Fraction
from pathlib import Path
import re
import sys
import zipfile

HERE = Path(__file__).resolve().parent


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


pt = _load("plant_table")
mt = _load("market_table")
ROOT, Refusal = pt.ROOT, pt.Refusal
TABLE = ROOT / "archive/twin/haul.json"
CAPTURED = ROOT / "archive/first-print/2026-12-23"
PEOPLE_SHA = "4f754a3bda9714e5820d73bfac44ef1dab2b8c371f6c136305474cda7a752014"
PEOPLE = CAPTURED / "CEN-CENPOP" / PEOPLE_SHA / "CenPop2020_Mean_CO.txt"
PLACES_SHA = "cf262fc92b2326f7a8c62a89d156a60eb17d64d6d35f7a62310c43bb08972c06"
PLACES = CAPTURED / "CEN-GAZ" / PLACES_SHA / "2024_Gaz_place_national.zip"
CENSUS = "https://www2.census.gov/geo/docs/"
PATTERNS = ROOT / "planning/research/R6_samples/CEN-CBP"
COUNTY_JOBS_SHA = "13d596bf63443da52345f7833f77a78ae5a46f2bb4a2cc8bf29f9dea3ea48886"
COUNTY_JOBS = PATTERNS / "cbp23co_naics327310_327320.csv"
STATE_JOBS_SHA = "5c5ccfbf798da914bf5a4ce2989533569f4a3af1d4d31b23d954d0603b1413b8"
STATE_JOBS = PATTERNS / "cbp23st_naics3273_allLFO.csv"
READY_MIX = "327320"
SOURCES = {
    "CEN-CENPOP": pt.source(PEOPLE_SHA, PEOPLE.name, "population and center of population of each county",
                            "2026-12-23T07:17:48.661512Z", CENSUS + "reference/cenpop2020/county/" + PEOPLE.name),
    "CEN-GAZ": pt.source(PLACES_SHA, PLACES.name, "position of the towns that customs districts are named for",
                         "2026-12-23T07:17:48.870314Z",
                         CENSUS + "maps-data/data/gazetteer/2024_Gazetteer/" + PLACES.name),
    # Rows copied from Census's files; no capture time was recorded. The first commit that holds them is of 2026-11-29.
    "CEN-02": pt.source(COUNTY_JOBS_SHA, COUNTY_JOBS.name, "jobs at ready-mix plants by county, 2023", None,
                        "https://www2.census.gov/programs-surveys/cbp/datasets/2023/cbp23co.zip"),
    "CEN-03": pt.source(STATE_JOBS_SHA, STATE_JOBS.name, "jobs at ready-mix plants by state, 2023", None,
                        "https://www2.census.gov/programs-surveys/cbp/datasets/2023/cbp23st.zip"),
}
LAST_EVIDENCE_US = "1798010268870314"
YEAR = "2026"
APART = ("AK", "HI", "PR", "VI")
PORT = "port of "
# Customs districts whose name is not simply that of one town.
TOWNS = {
    "Columbia-Snake, OR": ["Portland"], "Dallas-Fort Worth, TX": ["Dallas", "Fort Worth"],
    "Houston-Galveston, TX": ["Houston", "Galveston"], "New York City, NY": ["New York"],
}
# USGS's 2023 yearbook, table 2: the counties along its lines through five states.
LINES_SHEET, FARTHER = 3, "all counties farther"
# The same, table 11: tons and dollars a ton by district, which it cuts finer than the monthly survey.
PRICE_SHEET, PRICE_COLUMNS = 12, ("J", "N")
PRICE_ROWS = {
    "Maine, New York, Pennsylvania": ["Maine and New York", "Pennsylvania"],
    "Montana, Nevada, Oregon, Utah, Washington": ["Montana, Nevada, Utah", "Oregon and Washington"],
}
# With 18 districts, chance alone gives a rank correlation of at least this in one of 20 tries.
NEEDED = "0.401"
CREDIT = ("U.S. Geological Survey, Mineral Industry Surveys and Minerals Yearbook; Mine Safety and Health "
          "Administration; U.S. Census Bureau. Computed from their data by this project")


def on_earth(latitude, longitude):
    """Whole metres from the earth's centre, along its three axes, of a point on the WGS 84 ellipsoid."""
    a, flat = 6378137.0, 1 / 298.257223563
    e2 = flat * (2 - flat)
    lat, lon = math.radians(float(latitude)), math.radians(float(longitude))
    n = a / math.sqrt(1 - e2 * math.sin(lat) ** 2)
    return [round(n * math.cos(lat) * math.cos(lon)), round(n * math.cos(lat) * math.sin(lon)),
            round(n * (1 - e2) * math.sin(lat))]


def metres(a, b):
    return math.isqrt(sum((p - q) ** 2 for p, q in zip(a, b)))


def shares(total, weights):
    """`total` split into whole parts like `weights`; what rounding leaves goes to the largest remainders."""
    whole = sum(weights)
    parts = [total * w // whole for w in weights]
    order = sorted(range(len(weights)), key=lambda i: (-(total * weights[i] % whole), i))
    for i in order[:total - sum(parts)]:
        parts[i] += 1
    return parts


def least_haul(cost, supply, demand):
    """The cheapest way to serve every demand: ({origin: {place: tons}}, each origin's value).

    One place after another is served over the cheapest chain of changes: an origin with tons to spare takes a place
    over from another origin, which then serves the next one. Such a plan stays the cheapest for the places served.
    """
    n = len(supply)
    if sum(supply) != sum(demand):
        raise Refusal(f"{sum(supply)} t are shipped and {sum(demand)} t are taken")
    spare, sent = list(supply), [{} for _ in supply]
    # hand[i][k]: what it costs for k to take one ton over from i, and at which place that is cheapest.
    hand = [[None] * n for _ in supply]

    def give(i, place, tons):
        """Origin i serves `tons` more at a place, or fewer, and its row of `hand` follows."""
        held = sent[i].get(place, 0)
        if held + tons:
            sent[i][place] = held + tons
        else:
            del sent[i][place]
        for k in range(n):
            if k == i:
                continue
            if not held:
                new = (cost[k][place] - cost[i][place], place)
                if hand[i][k] is None or new < hand[i][k]:
                    hand[i][k] = new
            elif not held + tons and hand[i][k][1] == place:
                hand[i][k] = min(((cost[k][j] - cost[i][j], j) for j in sent[i]), default=None)

    def chains(dist):
        """Shortens `dist` through chains of changes; says from which origin each one is reached."""
        before, changed = [None] * n, set(range(n))
        while changed:
            i = changed.pop()
            for k, step in enumerate(hand[i]):
                if step and dist[i] is not None and (dist[k] is None or dist[i] + step[0] < dist[k]):
                    dist[k], before[k] = dist[i] + step[0], i
                    changed.add(k)
        return before

    for j in sorted(range(len(demand)), key=lambda j: (-demand[j], j)):
        need = demand[j]
        while need:
            dist = [cost[i][j] for i in range(n)]
            before = chains(dist)
            end = min((i for i in range(n) if spare[i]), key=lambda i: (dist[i], i))
            path = [end]
            while before[path[-1]] is not None:
                path.append(before[path[-1]])
            moves = [(i, k, hand[i][k][1]) for k, i in zip(path, path[1:])]
            tons = min([need, spare[end], *(sent[i][place] for i, _, place in moves)])
            for i, k, place in moves:
                give(i, place, -tons)
                give(k, place, tons)
            give(path[-1], j, tons)
            spare[end] -= tons
            need -= tons

    # An origin that ships nothing gives nothing up, so the values are counted from the one worth least that ships.
    ships = [i for i in range(n) if sent[i]]
    first = ships[0]
    for _ in range(2):
        dist = [None] * n
        dist[first] = 0
        chains(dist)
        first = max(ships, key=lambda i: (dist[i], -i))
    return sent, [-d for d in dist]


def haul(cost, sent):
    return sum(tons * cost[i][j] for i, places in enumerate(sent) for j, tons in places.items())


def proven(cost, supply, demand, values):
    """A floor under the haul of every plan, from any values at all. A plan that reaches it is the least."""
    return (sum(d * min(row[j] + v for row, v in zip(cost, values)) for j, d in enumerate(demand))
            - sum(s * v for s, v in zip(supply, values)))


def costs(origins, places):
    """Metres from the nearest site of each origin to each place."""
    return [[min(metres(site["at"], at) for site in o["sites"]) for at in places] for o in origins]


def digest_checked(path, digest):
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise Refusal(f"{path} is not the archived file")
    return data


def yearbook(number):
    """{row: its cells} of one sheet of USGS's yearbook."""
    if pt.sha256(pt.YEARBOOK_XLSX) != pt.YEARBOOK:
        raise Refusal(f"{pt.YEARBOOK_XLSX} is not the archived yearbook")
    return dict(pt.sheet(pt.YEARBOOK_XLSX, number))


def counties():
    """{state's name: [(county, people, point, code)]}, in the file's order."""
    rows = list(csv.DictReader(io.StringIO(digest_checked(PEOPLE, PEOPLE_SHA).decode("utf-8-sig"))))
    known = Counter((row["STNAME"], row["COUNAME"]) for row in rows)
    found = {}
    for row in rows:
        name = row["COUNAME"]
        # Baltimore is in the file twice: the county, and the city that is in no county. Such cities have codes from 510.
        if known[row["STNAME"], name] > 1 and int(row["COUNTYFP"]) >= 510:
            name += " city"
        found.setdefault(row["STNAME"], []).append(
            (name, int(row["POPULATION"]), on_earth(row["LATITUDE"], row["LONGITUDE"]),
             row["STATEFP"] + row["COUNTYFP"]))
    return found


def areas(people):
    """{state's name: {county: USGS's area}} for the states that USGS divides.

    Its yearbook names the counties along each line, "and all counties farther" on. A county that it does not name
    belongs with the nearest one along a line. Illinois has no line: every county but Chicago's is in the other area.
    """
    rows = yearbook(LINES_SHEET)
    if rows[4] != {"A": "State subdivision", "C": "Defining counties"}:
        raise Refusal(f"table 2 has other columns than expected: {rows[4]}")
    words, area = {}, None
    for n in sorted(rows)[4:]:
        if rows[n]:
            area = rows[n].get("A", area)
            words[area] = words.get(area, "") + rows[n]["C"]
    found = {}
    for state in dict.fromkeys(area.partition(",")[0] for area in words):
        at = {name: point for name, _, point, _ in people[state]}
        named, rest = {}, None
        for area in (area for area in words if area.startswith(state + ",")):
            own = [w.strip() for w in re.split(r"[(),]|\band\b|\.$", words[area]) if w.strip() in at]
            named.update(dict.fromkeys(own, area))
            rest = rest if own else area
        line = [name for name, area in named.items() if FARTHER in words[area]]
        found[state] = {name: named.get(name) or rest or named[min(line, key=lambda o: (metres(at[o], point), o))]
                        for name, point in at.items()}
    return found


def ready_mix_jobs(people):
    """{state's name: a weight for each county that is proportional to its jobs at ready-mix plants in 2023}.

    Census lists a county only if it has three such plants. A state's other jobs are shared among its other counties
    by their people. Connecticut's are listed by regions that are not its counties, so people share all of them.
    """
    def jobs(path, digest, key):
        rows = csv.DictReader(io.StringIO(digest_checked(path, digest).decode()))
        return {key(row): int(row["emp"]) for row in rows if row["naics"] == READY_MIX}

    listed = jobs(COUNTY_JOBS, COUNTY_JOBS_SHA, lambda row: row["fipstate"] + row["fipscty"])
    whole = jobs(STATE_JOBS, STATE_JOBS_SHA, lambda row: row["fipstate"])
    found = {}
    for state, rows in people.items():
        code = rows[0][3][:2]
        if code not in whole:
            continue
        left = whole[code] - sum(listed.get(row[3], 0) for row in rows)
        others = sum(row[1] for row in rows if row[3] not in listed)
        if left < 0:
            raise Refusal(f"the counties of {state} have more ready-mix jobs than the state")
        found[state] = [listed[row[3]] * max(others, 1) if row[3] in listed else left * row[1] for row in rows]
    return found


def spread(taken, area_of, weights):
    """Tons of each county, state by state, when each area's tons follow the weights of its counties."""
    tons = {state: [0] * len(names) for state, names in area_of.items()}
    for area, total in taken.items():
        state = next(state for state, names in area_of.items() if area in names)
        own = [i for i, name in enumerate(area_of[state]) if name == area]
        for i, t in zip(own, shares(total, [weights[state][i] for i in own])):
            tons[state][i] = t
    return tons


def towns():
    """{(state, name of a city): point}"""
    with zipfile.ZipFile(io.BytesIO(digest_checked(PLACES, PLACES_SHA))) as z:
        lines = z.read(PLACES.stem + ".txt").decode().splitlines()
    head = [name.strip() for name in lines[0].split("\t")]
    rows = (dict(zip(head, map(str.strip, line.split("\t")))) for line in lines[1:])
    found = {(r["USPS"], r["NAME"].removesuffix(" city")): on_earth(r["INTPTLAT"], r["INTPTLONG"])
             for r in rows if r["NAME"].endswith(" city")}
    # The Farallon Islands belong to San Francisco, so the gazetteer's point for it lies 50 km out at sea. The city is a
    # county too: its center of population is on land.
    found["CA", "San Francisco"] = next(row[2] for row in counties()["California"] if row[0] == "San Francisco")
    return found


def origins(market, plants, demand):
    span = [i for i, month in enumerate(market["months"]) if month.startswith(YEAR)]
    found = []
    for d in market["shipped_from"]:
        if set(d["states"]) & set(APART):
            continue
        sites = [{"id": p["msha_id"], "name": p["name"],
                  "at": on_earth(p["stands"]["latitude"], p["stands"]["longitude"])}
                 for p in plants["plants"] if p["shown_as"] == "cement plant" and p["state"] in d["states"]
                 and pt.TEXAS.get(p["county"], d["district"]) == d["district"]]
        if not sites:
            raise Refusal(f"no cement plant is known in {d['district']}")
        found.append({"name": d["district"], "kind": "plants", "tons": sum(int(d["months"][i]) for i in span),
                      "sites": sites})
    clinker = {r["customs_district"]: int(r["ytd"]) for r in market["clinker_imports"]["by_customs_district"]}
    cleared = [(r["customs_district"], r["state"], int(r["ytd"]) - clinker.get(r["customs_district"], 0))
               for r in market["imports"]["by_customs_district"] if r["state"] not in APART]
    cleared = [row for row in cleared if row[2] > 0]
    left = demand - sum(o["tons"] for o in found)
    if left <= 0:
        raise Refusal("the plants shipped more than the states took")
    places = towns()
    for (name, state, own), tons in zip(cleared, shares(left, [row[2] for row in cleared])):
        sites = [{"id": None, "name": f"{town}, {state}", "at": places[state, town]}
                 for town in TOWNS.get(name, [name.rpartition(",")[0]])]
        found.append({"name": PORT + name, "kind": "port", "tons": tons, "cleared": own, "sites": sites})
    return found


def prices(districts):
    """{district of the monthly survey: dollars a ton in 2023}, weighted by tons where the yearbook has two rows."""
    rows = yearbook(PRICE_SHEET)
    heads = {c: " ".join(rows[n][c].strip() for n in range(4, 9) if rows[n].get(c)) for c in rows[8]}
    tons, dollars = PRICE_COLUMNS
    if heads.get(tons) != "2023 Quantity3 (thousand metric tons)" or heads.get(dollars) != "Average5 (per metric ton)":
        raise Refusal(f"table 11 has other columns than expected: {heads}")
    priced = {cells["A"].strip().rstrip("6"): (Decimal(cells[tons]), Decimal(cells[dollars]))
              for cells in rows.values() if cells.get(dollars, "").replace(".", "").isdigit()}
    found = {}
    for district in districts:
        parts = [priced[name] for name in PRICE_ROWS.get(district, [district])]
        found[district] = sum(t * d for t, d in parts) / sum(t for t, _ in parts)
    return found


def rank_correlation(xs, ys):
    """Spearman's coefficient, for values without ties."""
    def ranks(values):
        if len(set(values)) != len(values):
            raise Refusal("two districts have the same value")
        order = sorted(values)
        return [order.index(v) for v in values]

    n = len(xs)
    apart = sum((a - b) ** 2 for a, b in zip(ranks(xs), ranks(ys)))
    return 1 - Fraction(6 * apart, n * (n * n - 1))


def solved(cost, supply, demand):
    """The least plan, its haul and the values, after proving that nothing beats it."""
    sent, values = least_haul(cost, supply, demand)
    total = haul(cost, sent)
    if proven(cost, supply, demand, values) != total:
        raise Refusal("the plan found is not proven to be the least")
    return sent, total, values


def check_ports(from_, cost, demand):
    """The least haul if imports could land anywhere, and how many of their tons then land where customs saw them."""
    ports = [i for i, o in enumerate(from_) if o["kind"] == "port"]
    plants = [i for i, o in enumerate(from_) if o["kind"] == "plants"]
    nearest = [min(ports, key=lambda i: (cost[i][j], i)) for j in range(len(demand))]
    landed = sum(from_[i]["tons"] for i in ports)
    sent, total, _ = solved([cost[i] for i in plants] + [[cost[i][j] for j, i in enumerate(nearest)]],
                            [from_[i]["tons"] for i in plants] + [landed], demand)
    chosen, naive = dict.fromkeys(ports, 0), dict.fromkeys(ports, 0)
    for j, tons in sent[-1].items():
        chosen[nearest[j]] += tons
    for i, tons in zip(nearest, demand):
        naive[i] += tons
    naive = dict(zip(ports, shares(landed, [naive[i] for i in ports])))
    agree = {name: sum(min(from_[i]["tons"], guess[i]) for i in ports)
             for name, guess in (("least_haul", chosen), ("nearest_demand", naive))}
    return {"haul_tm": str(total), "tons": str(landed), "tons_where_customs_saw_them": str(agree["least_haul"]),
            "same_if_ports_shared_by_nearest_demand": str(agree["nearest_demand"]),
            "chosen": {from_[i]["name"]: str(chosen[i]) for i in ports}}


def check_prices(from_, values):
    worth = {o["name"]: v for o, v in zip(from_, values) if o["kind"] == "plants"}
    dollars = prices(worth)
    likeness = rank_correlation(list(worth.values()), list(dollars.values()))
    return {"year": "2023", "districts": str(len(worth)), "rank_correlation": f"{float(likeness):.3f}",
            "needed": NEEDED, "dollars_per_t": {name: f"{price:.2f}" for name, price in dollars.items()}}


def misplaced(taken, area_of, weights):
    """The tons that lie in another area if each state's are shared out like these weights of its counties."""
    missed = 0
    for state, of in area_of.items():
        names = list(dict.fromkeys(of))
        parts = [sum(w for w, area in zip(weights[state], of) if area == name) for name in names]
        guess = shares(sum(taken[name] for name in names), parts)
        missed += sum(max(taken[name] - tons, 0) for name, tons in zip(names, guess))
    return str(missed)


def build():
    market, plants = (json.loads((ROOT / "archive/twin" / f"{n}.json").read_text(encoding="utf-8"))
                      for n in ("market", "plants"))
    span = [i for i, month in enumerate(market["months"]) if month.startswith(YEAR)]
    people, names = counties(), {code: name for name, code in mt.STATES.items()}
    states = [names[s["state"]] for s in market["states"] if s["state"] not in APART]
    # USGS calls an undivided state's area by the state's name.
    taken = {d["destination"]: sum(int(d[kind][i]) for kind in ("portland", "blended") for i in span)
             for d in market["destinations"] if names.get(d["state"]) in states}
    divided = areas(people)
    area_of = {state: [divided.get(state, {}).get(row[0], state) for row in people[state]] for state in states}
    heads, jobs = {state: [row[1] for row in people[state]] for state in states}, ready_mix_jobs(people)
    tons = spread(taken, area_of, heads)
    places = [[mt.STATES[state], row[0], str(t), *row[2]]
              for state in states for row, t in zip(people[state], tons[state])]
    demand = [int(p[2]) for p in places]
    from_ = origins(market, plants, sum(demand))
    cost = costs(from_, [p[3:] for p in places])
    supply = [o["tons"] for o in from_]
    _, total, values = solved(cost, supply, demand)
    by_jobs = [t for state in spread(taken, area_of, jobs).values() for t in state]
    # The nearest county of each area stands for the area when its cement may be used anywhere in it.
    flat = [area for state in area_of.values() for area in state]
    of = {area: [j for j, other in enumerate(flat) if other == area] for area in taken}
    anywhere = [[min(row[j] for j in of[area]) for area in taken] for row in cost]
    for o, value in zip(from_, values):
        o.update(tons=str(o["tons"]), value_m=str(value))
    return {
        "schema": "twin-haul/1", "months": [market["months"][span[0]], market["months"][span[-1]]],
        "last_evidence_us": LAST_EVIDENCE_US, "credit": CREDIT,
        "sources": {**{k: market["sources"][k] for k in ("USGS-14",)},
                    "MSHA-01": plants["sources"]["MSHA-01"],
                    "USGS-05": {**plants["sources"]["USGS-05"], "member": "T2 and T11"}, **SOURCES},
        "tons": str(sum(demand)), "haul_tm": str(total),
        "checks": {
            "ports": check_ports([{**o, "tons": int(o["tons"])} for o in from_], cost, demand),
            "prices": check_prices(from_, values),
            "areas": {
                "tons": str(sum(taken[area] for state in divided for area in set(area_of[state]))),
                "tons_in_another_area": misplaced(taken, area_of, heads),
                "same_by_ready_mix_jobs": misplaced(taken, area_of, jobs)},
            "ready_mix_jobs": {
                "year": "2023", "haul_tm": str(solved(cost, supply, by_jobs)[1]),
                "tons_in_another_county": str(sum(max(a - b, 0) for a, b in zip(demand, by_jobs)))},
            "any_spread": {"haul_tm": str(solved(anywhere, supply, list(taken.values()))[1])},
        },
        "origins": from_, "places": places,
    }


def encode(table):
    """One line per origin and per county."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    return ("{" + ",\n".join(
        f"{line(k)}:" + ("[\n" + ",\n".join(map(line, v)) + "\n]" if k in ("origins", "places") else line(v))
        for k, v in table.items()) + "}\n").encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    for name in ("check", "write"):
        action.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
    elif not TABLE.exists() or TABLE.read_bytes() != data:
        print(f"{TABLE} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['origins'])} origins, {len(table['places'])} counties, "
          f"{int(table['haul_tm']) / 1e12:.3f} billion ton-kilometres, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
