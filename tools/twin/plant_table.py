#!/usr/bin/env python3
"""Build the table of US cement plants from archived public files (plan §44.13, BD-102).

    python3 -I tools/twin/plant_table.py --check      rebuild from the files in this repository and compare
    python3 -I tools/twin/plant_table.py --write      rebuild and write archive/twin/plants.json
    python3 -I tools/twin/plant_table.py --extract    copy the source lines again; needs the object store (objects.py)

A plant is a row of MSHA's Mines file with primary SIC 324100 whose status does not start with "Abandoned". One more
rule finds plants that MSHA files under another industry: a live id with "cement" in its name joins the table when it
is the one match for a kiln that reported to EPA and that no other plant accounts for. Its `listed_by` says so. Hours
are the mill rows (subunit 30) of MSHA's quarterly file. The large files, MSHA-02, EPA-01 and EPA-16, stay in the
object store; `archive/twin/extract` holds the lines used here, unchanged, each behind its line number in the original.

Links to EPA. Three EPA programs number these plants: greenhouse-gas reporting (E-GGRT), the emissions inventory (EIS)
and the toxics inventory (TRIS). For each, an EPA site is linked to a plant in the same state on this evidence:

- company: the name in that program's own record holds one of the names that the plant's controlling company uses or
  used (COMPANIES), and
- place: the two published coordinates are at most 5 km apart. Where several sites and plants are that close, the
  links are chosen together: as many as possible, then the least total distance;
- or town, then county: both files name the same one. Each decides only when one plant and one site are left that fit
  each other and nothing else. Two plants of one company in one county that the town cannot tell apart stay unlinked
  and are reported as `ambiguous`;
- or same site, last: EPA files the id under a site that is already linked through another program.

EPA's 2023 inventory of emissions (EPA-16) names the toxics id of each facility. Where that is the plant's toxics id,
the inventory's own word (`toxics id`) decides which EIS id is the plant's, before any name or distance. Where the two
files disagree, the plant's notes say so.

A link keeps its evidence. A plant's position is `confirmed` when a linked EPA site is at most 5 km away, `disputed`
when it is linked but no such site is, and `unchecked` when it has no link to compare. `position_doubt_m` is the
distance to the nearest linked site: how far the position may be off, never less.

A plant's `kiln` is `observed` when its greenhouse-gas report for 2023 holds CO2 from cement production (subpart H,
which covers kilns only), and `none reported` otherwise. Whether the plant grinds, what it can make and what it made
are not in these files, so the table does not say. `kilns_closed` holds the 2023 reports of plants that MSHA has since
listed as abandoned, and `kiln_reports_without_a_plant` the ones that nothing here explains.

`emissions_2023` holds what the inventory lists for the plant's EIS id, in the file's own digits and units (short tons
or pounds). A pollutant without a row is not in the inventory and is not zero. `outlier` is EPA's own flag with the
limit it was held against: `Low` and `High` the range EPA gives for that facility, `National` its limit for them all.
"""

import argparse
import csv
import datetime
import hashlib
import io
import itertools
import json
import math
import multiprocessing
from pathlib import Path
import re
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[2]
TABLE = ROOT / "archive/twin/plants.json"
EXTRACT = ROOT / "archive/twin/extract"
OBJECTS = Path.home() / ".local/share/franken_concrete/objects"

MINES = "5dd42964cebb3b4865aa7a30760e0c09c7b66fdf8400686aa99aea623b2cf35c"
HOURS = "707cc28b158bd041a656adc241640e0e18dbf7695d131c0d1cd0a7fce68478cc"
SITES = "74df74f0bc89938e541b442b628adb41db84e0a6e43ddb37e3f32c56fd0dd1d7"
INVENTORY = "b938b10ecb83acfac37ebefc1a4d86b383144ee6f473cd0902d6b0343d6cffcd"
CARBON = "37d5aeed373cd6f17892e9df688beed708b264a5a747975d588e05df71dbf0c5"
MINES_ZIP = ROOT / f"archive/first-print/2026-12-01/MSHA-01/{MINES}/Mines.zip"
HOURS_ZIP = OBJECTS / HOURS / "MinesProdQuarterly.zip"
SITES_ZIP = OBJECTS / SITES / "national_combined.zip"
INVENTORY_ZIP = OBJECTS / INVENTORY / "eis_report_38234_2023NEI_facility_summary_21jul2026.zip"
INVENTORY_CSV = "emis_sum_fac_38234.csv"
CARBON_JSON = ROOT / "planning/research/R6_samples/EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json"

FIRST_YEAR = 2023
PROGRAMS = ("E-GGRT", "EIS", "TRIS")
# The inventory's code of each pollutant shown: the common ones, then ammonia, mercury, hydrochloric acid and lead.
POLLUTANTS = ("NOX", "SO2", "CO", "VOC", "PM10-PRI", "PM25-PRI", "NH3", "7439976", "7647010", "7439921")
LIMITS = {"Low": "outlier minimum", "High": "outlier maximum", "National": "national maximum"}
NEAR_M = 5_000
SAME_SPOT_M = 1_000
QUARRY_HOURS = 20_000

# The names each controlling company's US cement plants carry, or carried when EPA last wrote them down. Compiled by
# hand; a name counts as evidence only together with a county or a position.
COMPANIES = {
    "Amrize Ltd": ["AMRIZE", "HOLCIM", "HOLNAM", "LAFARGE"],
    "CRH PLC": ["CRH", "ASH GROVE", "SUWANNEE AMERICAN", "MARTIN MARIETTA", "TXI"],
    "Cemex S A": ["CEMEX", "BALCONES"],
    "Heidelberg Materials AG": [
        "HEIDELBERG", "HEIDLEBERG", "LEHIGH", "ESSROC", "HM CEMENT", "HM SOUTHEAST", "HANSON", "GIANT CEMENT",
    ],
    "Buzzi S p A": ["BUZZI", "LONE STAR", "HERCULES CEMENT", "RIVER CEMENT", "SIGNAL MOUNTAIN", "ALAMO"],
    "Quikrete Holdings Inc.": ["QUIKRETE", "ARGOS", "CONTINENTAL CEMENT", "MARTIN MARIETTA"],
    "Eagle Materials Inc": [
        "EAGLE", "CENTRAL PLAINS", "ILLINOIS CEMENT", "MOUNTAIN CEMENT", "NEVADA CEMENT", "FAIRBORN CEMENT",
        "KOSMOS CEMENT",
    ],
    "Taiheiyo Cement Corp": ["CALPORTLAND", "CAL PORTLAND", "CA PORTLAND", "RIVERSIDE CEMENT"],
    "GCC SAB de CV": ["GCC", "TRIDENT", "ODESSA CEMENT"],
    "Vicat S A": ["NATIONAL CEMENT"],
    "UNACEM Corp S A A": ["DRAKE CEMENT", "TEHACHAPI CEMENT"],
    "Titan Cement International S A": ["TITAN", "ROANOKE CEMENT", "TARMAC"],
    "VOTORANTIM CIMENTOS": ["ST MARYS CEMENT"],
    "Cementir Holding; Cemex SA": ["LEHIGH WHITE", "LEHIGH CEMENT", "LEHIGH PORTLAND"],
    "Salt River Pima-Maricopa Indian Community": ["PHOENIX CEMENT"],
    "Mitsubishi Corp": ["MITSUBISHI CEMENT"],
    "Monarch Cement Company": ["MONARCH CEMENT"],
    "Elementia Materiales": ["KEYSTONE", "GIANT CEMENT", "DRAGON CEMENT"],
    "Snyder Associated Companies Inc": ["ARMSTRONG CEMENT"],
    "Zachry Corporation": ["CAPITOL"],
    "Eagle Materials Inc & Heidelberger Zement Ag": ["TEXAS LEHIGH"],
    "Cementos Argos S A": ["ARGOS", "ESSROC"],
    "Imerys S A": ["IMERYS", "KERNEOS", "LAFARGE CALCIUM"],
    "Eco Material Technologies Inc": ["EM MATERIALS", "ECO MATERIAL"],
    "Jeremy  House": ["DEVONIAN"],
}


class Refusal(Exception):
    """The inputs do not support a table; nothing is written."""


def sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as f:
        while block := f.read(1 << 20):
            digest.update(block)
    return digest.hexdigest()


def geodesic_m(a, b):
    """Metres along the WGS84 ellipsoid between two (latitude, longitude) pairs in degrees: Vincenty's inverse."""
    if a == b:
        return 0.0
    major, f = 6378137.0, 1 / 298.257223563
    minor = major * (1 - f)
    u1, u2 = (math.atan((1 - f) * math.tan(math.radians(p[0]))) for p in (a, b))
    east = lam = math.radians(b[1] - a[1])
    for _ in range(100):
        s = math.hypot(math.cos(u2) * math.sin(lam),
                       math.cos(u1) * math.sin(u2) - math.sin(u1) * math.cos(u2) * math.cos(lam))
        c = math.sin(u1) * math.sin(u2) + math.cos(u1) * math.cos(u2) * math.cos(lam)
        sigma = math.atan2(s, c)
        bearing = math.cos(u1) * math.cos(u2) * math.sin(lam) / s
        c2 = 1 - bearing**2
        mid = c - 2 * math.sin(u1) * math.sin(u2) / c2 if c2 else 0.0
        k = f / 16 * c2 * (4 + f * (4 - 3 * c2))
        last, lam = lam, east + (1 - k) * f * bearing * (sigma + k * s * (mid + k * c * (2 * mid**2 - 1)))
        if abs(lam - last) < 1e-13:
            break
    else:
        raise Refusal(f"no geodesic between {a} and {b}")
    n = c2 * (major**2 - minor**2) / minor**2
    p = 1 + n / 16384 * (4096 + n * (-768 + n * (320 - 175 * n)))
    q = n / 1024 * (256 + n * (-128 + n * (74 - 47 * n)))
    d = q * s * (mid + q / 4 * (c * (2 * mid**2 - 1) - q / 6 * mid * (4 * s**2 - 3) * (4 * mid**2 - 3)))
    return minor * p * (sigma - d)


def words(name):
    """A name in capitals with one space around every word, so that `St. Marys` and `ST MARYS` are the same."""
    name = name.upper().replace("&#40;", " ").replace("&#41;", " ").replace(".", "").replace("'", "")
    return " " + " ".join(re.sub(r"[^A-Z0-9 ]", " ", name).split()) + " "


def county(name):
    return words(name).replace(" COUNTY ", " ").replace(" CITY ", " ").replace(" MUNICIPIO ", " ").strip()


def position(latitude, longitude, whose):
    """The coordinates as numbers, refused when they cannot lie in the United States or Puerto Rico."""
    try:
        lat, lon = float(latitude), float(longitude)
    except ValueError:
        raise Refusal(f"{whose}: coordinates {latitude!r}, {longitude!r} are not numbers") from None
    if not (17 <= lat <= 72 and -180 <= lon <= -64):
        raise Refusal(f"{whose}: {latitude}, {longitude} is outside the United States; are the two swapped?")
    return lat, lon


def read_rows(path, delimiter):
    """An extract's rows, each with its line number in the original file."""
    with open(path, encoding="utf-8", newline="") as f:
        fields = next(csv.reader([f.readline()], delimiter=delimiter))
        out = []
        for row in f:
            number, _, line = row.partition("\t")
            out.append((int(number), dict(zip(fields, next(csv.reader([line], delimiter=delimiter)), strict=True))))
        return out


def mines(path=MINES_ZIP):
    """(line number, row) of every id in the Mines file that is coded as cement or calls itself cement."""
    if sha256(path) != MINES:
        raise Refusal(f"{path} is not the archived MSHA-01 file")
    with zipfile.ZipFile(path) as z, z.open("Mines.txt") as raw:
        rows = csv.DictReader(io.TextIOWrapper(raw, encoding="latin-1", newline=""), delimiter="|")
        return [(rows.line_num, r) for r in rows if coded(r) or " CEMENT " in words(r["CURRENT_MINE_NAME"])]


def coded(r):
    return r["PRIMARY_SIC_CD"] == "324100"


def live(r):
    return not r["CURRENT_MINE_STATUS"].startswith("Abandoned")


def census(rows, wanted):
    """The rows that `wanted` accepts, by id. A repeated id is refused: two rows cannot both be the plant."""
    plants = {}
    for line, r in rows:
        if not wanted(r):
            continue
        if r["MINE_ID"] in plants:
            raise Refusal(f"MSHA id {r['MINE_ID']} appears twice, at lines {plants[r['MINE_ID']][0]} and {line}")
        position(r["LATITUDE"], r["LONGITUDE"], f"MSHA id {r['MINE_ID']}")
        plants[r["MINE_ID"]] = line, r
    return in_order(plants)


def in_order(plants):
    return dict(sorted(plants.items(), key=lambda p: (p[1][1]["STATE"], p[0])))


def assign(candidates):
    """One-to-one links {plant: site}: as many as possible, then the least total of `candidates[plant, site]` metres."""
    links, left = {}, set(candidates)
    while left:
        group, grew = {min(left)}, True
        while grew:
            more = {k for k in left - group if any(k[0] == g[0] or k[1] == g[1] for g in group)}
            group, grew = group | more, bool(more)
        left -= group
        plants = sorted({p for p, _ in group})
        options = [[None] + sorted(s for p, s in group if p == plant) for plant in plants]
        if math.prod(map(len, options)) > 200_000:
            raise Refusal(f"{len(plants)} plants share too many EPA sites to assign: {plants}")
        best = None
        for choice in itertools.product(*options):
            pairs = [(p, s) for p, s in zip(plants, choice) if s is not None]
            if len({s for _, s in pairs}) < len(pairs):
                continue
            key = -len(pairs), sum(candidates[k] for k in pairs), [s or "" for s in choice]
            if best is None or key < best[0]:
                best = key, pairs
        links |= dict(best[1])
    return links


def link(plants, sites):
    """({program: {plant: (site key, evidence, metres or None)}}, {program: {plant: [EPA ids it may be]}})."""
    links, ambiguous = {}, {}
    for program in PROGRAMS:
        near, far, metres = {}, [], {}
        for (mine, (_, m)), (key, s) in itertools.product(plants.items(), sites.items()):
            if s["program"] != program or s["state"] != m["STATE"]:
                continue
            if not named(m, s):
                continue
            here = position(m["LATITUDE"], m["LONGITUDE"], mine)
            metres[mine, key] = apart = geodesic_m(here, s["position"]) if s["position"] else None
            if apart is not None and apart <= NEAR_M:
                near[mine, key] = apart
            else:
                far.append((mine, key))
        found = {}
        for mine, key in assign(near).items():
            found[mine] = key, ["company", "place"] + shared(plants[mine][1], sites[key]), metres[mine, key]
        for fact in ("town", "county"):
            taken = {key for key, _, _ in found.values()}
            left = [(p, k) for p, k in far
                    if p not in found and k not in taken and fact in shared(plants[p][1], sites[k])]
            for mine, key in left:
                if sum(mine == p for p, _ in left) == 1 and sum(key == k for _, k in left) == 1:
                    found[mine] = key, ["company"] + shared(plants[mine][1], sites[key]), metres[mine, key]
                elif fact == "county":
                    ambiguous.setdefault(program, {}).setdefault(mine, []).append(sites[key]["id"])
        links[program] = found
    stated = {s["toxics"]: key for key, s in sites.items() if s["toxics"]}
    for mine, (toxic, _, _) in links["TRIS"].items():
        key = stated.get(sites[toxic]["id"])
        if key is None or any(key == k for other, (k, _, _) in links["EIS"].items() if other != mine):
            continue
        m, s = plants[mine][1], sites[key]
        apart = geodesic_m(position(m["LATITUDE"], m["LONGITUDE"], mine), s["position"]) if s["position"] else None
        links["EIS"][mine] = key, ["toxics id"] + (["company"] if named(m, s) else []) + (
            ["place"] if apart is not None and apart <= NEAR_M else []) + shared(m, s), apart
        ambiguous.get("EIS", {}).pop(mine, None)
    for key, s in sites.items():
        here = links[s["program"]]
        for mine in plants:
            if mine in here or any(key == k for k, _, _ in here.values()):
                continue
            for other, _, metres in [links[q][mine] for q in PROGRAMS if mine in links[q]]:
                if sites[other]["registry"] == s["registry"]:
                    place = ["place"] if metres is not None and metres <= NEAR_M else []
                    here[mine] = key, ["same site"] + place + shared(plants[mine][1], s), metres
                    break
    return links, ambiguous


def named(m, s):
    """Whether the site's name in its own program holds a name of the plant's controlling company."""
    return any(words(n) in words(s["name"]) for n in COMPANIES.get(m["CURRENT_CONTROLLER_NAME"], ()))


def shared(m, s):
    """Which of the town and the county both files name alike."""
    return (["town"] if words(m["NEAREST_TOWN"]) == s["town"] else []) + (
        ["county"] if county(m["FIPS_CNTY_NM"]) in s["counties"] else [])


def epa_sites():
    """The cement-coded EPA sites that hold an id in one of PROGRAMS: {program:id -> facts}.

    A toxics id that starts with TRI_OFFSITE_ stands for a place that received somebody's waste, and is no plant's own.
    """
    emitters = inventory()
    places = {r["REGISTRY_ID"]: (n, r) for n, r in read_rows(EXTRACT / "frs_facility.csv", ",")}
    sites = {}
    for n, r in read_rows(EXTRACT / "frs_program.csv", ","):
        if r["PGM_SYS_ID"].startswith("TRI_OFFSITE_"):
            continue
        line, place = places[r["REGISTRY_ID"]]
        key = f"{r['PGM_SYS_ACRNM']}:{r['PGM_SYS_ID']}"
        if key in sites:
            raise Refusal(f"{key} appears twice in the EPA program file")
        at = place["LATITUDE83"], place["LONGITUDE83"]
        sites[key] = {
            "program": r["PGM_SYS_ACRNM"], "id": r["PGM_SYS_ID"], "registry": r["REGISTRY_ID"],
            "state": place["STATE_CODE"], "name": r["PRIMARY_NAME"], "town": words(place["CITY_NAME"]),
            "counties": {county(x["COUNTY_NAME"]) for x in (place, r) if x["COUNTY_NAME"]},
            "at": at, "position": tuple(map(float, at)) if all(at) else None,
            "toxics": emitters.get(r["PGM_SYS_ID"], {}).get("toxics", "") if r["PGM_SYS_ACRNM"] == "EIS" else "",
            "rows": {"facility": str(line), "program": str(n)},
        }
    return sites


def inventory():
    """{EIS id: its toxics id and what it emitted in 2023}, from EPA's inventory."""
    found, owner = {}, {}
    for n, r in read_rows(EXTRACT / "nei_facility.csv", ","):
        eis, toxics = r["eis facility id"], r["tri facility id"]
        if toxics and owner.setdefault(toxics, eis) != eis:
            raise Refusal(f"the inventory gives the toxics id {toxics} to EIS {owner[toxics]} and to EIS {eis}")
        site = found.setdefault(eis, {"toxics": toxics, "emissions": {}})
        code, amount = r["pollutant code"], r["total emissions"]
        if code in site["emissions"]:
            raise Refusal(f"the inventory lists {code} of EIS {eis} twice; line {n} is the second")
        if r["reporting period"] != "A" or r["data set"] != "2023NEI" or not re.fullmatch(r"\d*\.?\d+", amount):
            raise Refusal(f"line {n} of the inventory is not a yearly amount for 2023: {amount!r}")
        site["emissions"][code] = {
            "pollutant": code, "name": r["pollutant desc"], "amount": "0" + amount if amount[0] == "." else amount,
            "unit": r["emissions uom"], "row": str(n),
            "outlier": None if r["outlier?"] == "No" else {
                "flag": r["outlier?"], "limit": r[LIMITS[r["outlier?"]]]},
        }
    return found


def carbon():
    """{GHGRP id: (row index, tonnes of CO2 as published)} for reporting year 2023, subpart H."""
    if sha256(CARBON_JSON) != CARBON:
        raise Refusal(f"{CARBON_JSON} is not the archived file")
    rows = enumerate(json.loads(CARBON_JSON.read_text()))
    return {str(r["facility_id"]): (i, r["ghg_quantity"]) for i, r in rows if r["ghg_name"] == "Carbon Dioxide"}


def build(rows=None):
    """The table, from files in this repository only."""
    rows, sites, co2, emitters = mines() if rows is None else rows, epa_sites(), carbon(), inventory()
    plants = census(rows, lambda r: coded(r) and live(r))
    renamed = census(rows, lambda r: not coded(r) and live(r) and r["LATITUDE"])
    shut = census(rows, lambda r: coded(r) and not live(r) and r["LATITUDE"])
    for mine, (_, m) in plants.items():
        if m["CURRENT_CONTROLLER_NAME"] not in COMPANIES:
            raise Refusal(f"MSHA id {mine}: no EPA names are listed for its owner {m['CURRENT_CONTROLLER_NAME']!r}")

    def unclaimed(links):
        """Every program's sites that no plant in `links` has, where a kiln reported in 2023."""
        taken = {key for q in PROGRAMS for key, _, _ in links[q].values()}
        kilns = {s["registry"] for s in sites.values() if s["program"] == "E-GGRT" and s["id"] in co2}
        return {key: s for key, s in sites.items() if key not in taken and s["registry"] in kilns}

    more, _ = link(renamed, unclaimed(link(plants, sites)[0]))
    plants = in_order(plants | {i: renamed[i] for i in more["E-GGRT"]})
    links, ambiguous = link(plants, sites)
    closed = []
    for mine, (key, evidence, _) in link(shut, unclaimed(links))[0]["E-GGRT"].items():
        line, m = shut[mine]
        closed.append({
            "msha_id": mine, "row": str(line), "name": " ".join(m["CURRENT_MINE_NAME"].split()), "state": m["STATE"],
            "abandoned_on": m["CURRENT_STATUS_DT"], "ghgrp_id": sites[key]["id"], "evidence": evidence,
            "co2_2023_t": report(co2, sites[key]["id"]),
        })
    hours = {}
    for n, r in read_rows(EXTRACT / "msha_mill_hours.psv", "|"):
        hours.setdefault(r["MINE_ID"], []).append(
            [f"{r['CAL_YR']}Q{r['CAL_QTR']}", r["HOURS_WORKED"], r["AVG_EMPLOYEE_CNT"], str(n)])
    at = {i: position(m["LATITUDE"], m["LONGITUDE"], i) for i, (_, m) in plants.items()}
    apart = {frozenset(p): geodesic_m(at[p[0]], at[p[1]]) for p in itertools.combinations(plants, 2)}
    explained = {sites[key]["id"] for key, _, _ in links["E-GGRT"].values()} | {c["ghgrp_id"] for c in closed}
    return {
        "schema": "fconc.twin.plants.v1",
        "last_evidence_us": micros(max(s["captured_at"] for s in SOURCES.values() if s["captured_at"])),
        "sources": SOURCES,
        "extracts": {p.name: sha256(p) for p in sorted(EXTRACT.iterdir())},
        "plants": [describe(i, plants, links, ambiguous, sites, co2, emitters, sorted(hours.get(i, [])), apart)
                   for i in plants],
        "kilns_closed": sorted(closed, key=lambda c: c["msha_id"]),
        "kiln_reports_without_a_plant": [
            {"ghgrp_id": i, "name": sites[f"E-GGRT:{i}"]["name"], "state": sites[f"E-GGRT:{i}"]["state"],
             "co2_2023_t": report(co2, i)}
            for i in sorted(set(co2) - explained, key=int)
        ],
        "distances_m": {
            "between": list(plants),
            "rows": [[shown(apart[frozenset((a, b))]) for b in list(plants)[:i]] for i, a in enumerate(plants)],
        },
    }


def report(co2, ghgrp_id):
    index, tonnes = co2[ghgrp_id]
    return {"tonnes": tonnes, "row": str(index)}


def micros(stamp):
    """A UTC time as whole microseconds since 1970, in digits."""
    since = datetime.datetime.fromisoformat(stamp) - datetime.datetime.fromtimestamp(0, datetime.UTC)
    return str(since // datetime.timedelta(microseconds=1))


def shown(metres):
    """Whole metres, or None for two ids in one spot: one of the two positions must be wrong."""
    return None if metres < SAME_SPOT_M else str(round(metres))


def describe(mine, plants, links, ambiguous, sites, co2, emitters, quarters, apart):
    line, m = plants[mine]
    epa, notes, off = {}, [], []
    for program in PROGRAMS:
        if mine not in links[program]:
            continue
        key, why, metres = links[program][mine]
        s = sites[key]
        epa[program] = {
            "id": s["id"], "name": s["name"], "registry_id": s["registry"], "evidence": why,
            "latitude": s["at"][0] or None, "longitude": s["at"][1] or None,
            "metres_from_msha": None if metres is None else str(round(metres)), "rows": s["rows"],
        }
        if metres is not None:
            off.append(metres)
            if metres > NEAR_M:
                notes.append(f"EPA {program} {s['id']} is {round(metres)} m away")
    toxics = sites[links["EIS"][mine][0]]["toxics"] if mine in links["EIS"] else ""
    if toxics and toxics != epa.get("TRIS", {}).get("id"):
        notes.append(f"EPA's 2023 inventory gives EIS {epa['EIS']['id']} another toxics id, {toxics}")
    emitted_by = emitters.get(epa["EIS"]["id"], {"emissions": {}})["emissions"] if "EIS" in epa else {}
    notes += [f"MSHA id {o} has the same position to within 1 km"
              for o in plants if o != mine and apart[frozenset((mine, o))] < SAME_SPOT_M]
    notes += [f"EPA {q} {' or '.join(ids[mine])} may be this plant" for q, ids in ambiguous.items() if mine in ids]
    recent = sum(int(q[1] or 0) for q in quarters[-4:])
    emitted = report(co2, epa["E-GGRT"]["id"]) if "E-GGRT" in epa and epa["E-GGRT"]["id"] in co2 else None
    return {
        "msha_id": mine, "row": str(line), "name": " ".join(m["CURRENT_MINE_NAME"].split()),
        "listed_by": "MSHA industry code" if coded(m) else "EPA kiln report", "industry": m["PRIMARY_SIC"],
        "operator": m["CURRENT_OPERATOR_NAME"], "controller": m["CURRENT_CONTROLLER_NAME"],
        "state": m["STATE"], "county": m["FIPS_CNTY_NM"], "nearest_town": m["NEAREST_TOWN"],
        "latitude": m["LATITUDE"], "longitude": m["LONGITUDE"],
        "position": "unchecked" if not off else "confirmed" if min(off) <= NEAR_M else "disputed",
        "position_doubt_m": str(round(min(off))) if off else None, "notes": notes,
        "mine_type": m["CURRENT_MINE_TYPE"], "status": m["CURRENT_MINE_STATUS"], "status_date": m["CURRENT_STATUS_DT"],
        "shown_as": "quarry" if m["CURRENT_MINE_TYPE"] != "Facility" and recent < QUARRY_HOURS else "cement plant",
        "kiln": "observed" if emitted and float(emitted["tonnes"]) > 0 else "none reported", "co2_2023_t": emitted,
        "emissions_2023": [emitted_by[code] for code in POLLUTANTS if code in emitted_by],
        "epa": epa, "mill_hours": quarters,
    }


def source(digest, file, member, captured, url):
    return {"sha256": digest, "file": file, "member": member, "captured_at": captured, "url": url}


SOURCES = {
    "MSHA-01": source(MINES, "Mines.zip", "Mines.txt", "2026-12-01T21:21:35.584427Z",
                      "https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip"),
    "MSHA-02": source(HOURS, "MinesProdQuarterly.zip", "MinesProdQuarterly.txt", "2026-12-01T21:21:36.432450Z",
                      "https://arlweb.msha.gov/OpenGovernmentData/DataSets/MinesProdQuarterly.zip"),
    "EPA-01": source(SITES, "national_combined.zip", "NATIONAL_FACILITY_FILE.CSV and NATIONAL_PROGRAM_FILE.CSV",
                     "2026-12-22T16:52:06.761649Z",
                     "https://ordsext.epa.gov/FLA/www3/state_files/national_combined.zip"),
    "EPA-16": source(INVENTORY, INVENTORY_ZIP.name, INVENTORY_CSV, "2026-11-30T00:50:09.463103Z",
                     "https://gaftp.epa.gov/air/nei/2023/data_summaries/" + INVENTORY_ZIP.name),
    # The capture time of this file was not recorded; the first commit that holds it is the latest it can be.
    "EPA-09": source(CARBON, CARBON_JSON.name, "rows counted from 0", None,
                     "https://data.epa.gov/efservice/H_SUBPART_LEVEL_INFORMATION/REPORTING_YEAR/=/2023/JSON"),
}


def encode(table):
    """One line per plant and per distance row, so a change to one plant is one line of the diff."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    def lines(rows):
        return "[\n" + ",\n".join(map(line, rows)) + "\n]"

    parts = [f"{line(k)}:{lines(v) if k == 'plants' else line(v)}" for k, v in table.items() if k != "distances_m"]
    d = table["distances_m"]
    parts.append(f'"distances_m":{{"between":{line(d["between"])},"rows":{lines(d["rows"])}}}')
    return ("{" + ",\n".join(parts) + "}\n").encode()


def extract():
    """Copy the lines this table needs out of the large archives, unchanged, each behind its line number."""
    with multiprocessing.get_context("spawn").Pool(3) as pool:
        archives = HOURS_ZIP, SITES_ZIP
        for path, digest, found in zip(archives, (HOURS, SITES), pool.map(sha256, archives)):
            if found != digest:
                raise Refusal(f"{path} is not the archived file")
        ids = {f'"{i}"'.encode() for i in census(mines(), lambda r: live(r) and r["LATITUDE"])}
        hours, naics, sic = pool.starmap(scan, [
            (HOURS_ZIP, "MinesProdQuarterly.txt", b"|", 0, ids),
            (SITES_ZIP, "NATIONAL_NAICS_FILE.CSV", b",", 4, {b'"327310"'}),
            (SITES_ZIP, "NATIONAL_SIC_FILE.CSV", b",", 4, {b'"3241"'}),
        ])
        cement = {line.split(b",", 1)[0] for _, line in naics[1] + sic[1]}
        programs, places = pool.starmap(scan, [
            (SITES_ZIP, "NATIONAL_PROGRAM_FILE.CSV", b",", 2, cement),
            (SITES_ZIP, "NATIONAL_FACILITY_FILE.CSV", b",", 1, cement),
        ])
    wanted = {f'"{p}"'.encode() for p in PROGRAMS}
    kept = [(n, line) for n, line in programs[1] if line.split(b",", 1)[0] in wanted]
    sites = {line.split(b",", 3)[2] for _, line in kept}

    def mill(line):
        parts = line.split(b"|")
        return parts[3] == b'"30"' and int(parts[5]) >= FIRST_YEAR

    EXTRACT.mkdir(parents=True, exist_ok=True)
    for name, (header, _), lines in (
        ("msha_mill_hours.psv", hours, [x for x in hours[1] if mill(x[1])]),
        ("frs_program.csv", programs, kept),
        ("frs_facility.csv", places, [x for x in places[1] if x[1].split(b",", 2)[1] in sites]),
    ):
        text = header.decode("latin-1") + "".join(f"{n}\t{line.decode('latin-1')}" for n, line in lines)
        (EXTRACT / name).write_text(text, encoding="utf-8", newline="")
        print(f"{name}: {len(lines)} lines")
    extract_inventory()


def extract_inventory():
    """The inventory's lines for every EIS id in frs_program.csv and for every facility coded as cement."""
    if sha256(INVENTORY_ZIP) != INVENTORY:
        raise Refusal(f"{INVENTORY_ZIP} is not the archived file")
    program = read_rows(EXTRACT / "frs_program.csv", ",")
    ids = {r["PGM_SYS_ID"] for _, r in program if r["PGM_SYS_ACRNM"] == "EIS"}
    raw, kept = {i.encode() for i in ids}, 0
    with zipfile.ZipFile(INVENTORY_ZIP) as z, z.open(INVENTORY_CSV) as f:
        text = f.readline().decode("latin-1")
        fields = next(csv.reader([text]))
        for n, line in enumerate(f, 2):
            # A cheap look first; a quoted comma before the id can only move it to the right.
            if b",327310," not in line and raw.isdisjoint(line.split(b",", 10)[:10]):
                continue
            r = dict(zip(fields, next(csv.reader([line.decode("latin-1")])), strict=True))
            ours = r["primary naics code"] == "327310" or r["eis facility id"] in ids
            if ours and r["pollutant code"] in POLLUTANTS:
                text, kept = text + f"{n}\t{line.decode('latin-1')}", kept + 1
    (EXTRACT / "nei_facility.csv").write_text(text, encoding="utf-8", newline="")
    print(f"nei_facility.csv: {kept} lines")


def scan(archive, member, delimiter, column, wanted):
    """(header, [(line number, line)]) of the lines whose field `column`, quotes included, is in `wanted`.

    A line with fewer fields is not a record and is skipped. EPA's program file of 2026-12-08 holds two, each the text
    of an error in EPA's own export.
    """
    with zipfile.ZipFile(archive) as z, z.open(member) as f:
        header, lines = f.readline(), []
        for n, line in enumerate(f, 2):
            parts = line.split(delimiter, column + 1)
            if len(parts) > column and parts[column] in wanted:
                lines.append((n, line))
        return header, lines


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    for name in ("check", "write", "extract"):
        action.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.extract:
        extract()
        return 0
    data = encode(build())
    if args.write:
        TABLE.write_bytes(data)
    elif not TABLE.exists() or TABLE.read_bytes() != data:
        print(f"{TABLE} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    plants, digest = len(json.loads(data)["plants"]), hashlib.sha256(data).hexdigest()
    print(f"{TABLE.relative_to(ROOT)}: {plants} plants, sha256 {digest}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as e:
        print(f"refused: {e}", file=sys.stderr)
        sys.exit(3)
