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

`stands` is where the plant itself is, and `distances_m` starts there. MSHA gives one point for a whole mine, which can
be its quarry, and twelve points are 5 to 44 km from anything that EPA links to the plant. So the point comes from
EPA's registry of sites: the site in the inventory of emissions (EIS) first, then the one in the list of toxic releases
(TRIS), then the one in the list of greenhouse gases (E-GGRT), and MSHA's point for the 6 plants in none of them. By
the registry's own words it is the center of the site for 88 plants, its entrance for 5 and a point of release for 1,
mostly read off satellite pictures and maps. Of the twelve, the ten on the mainland then lie within 600 m of a railway
track (tools/twin/route_net.py). The three programs share one registry site for 52 plants, so that they agree there
proves nothing.

A plant's `kiln` is `observed` when its greenhouse-gas report for 2023 holds CO2 from cement production (subpart H,
which covers kilns only), and `none reported` otherwise. Whether the plant grinds, what it can make and what it made
are not in these files, so the table does not say. `kilns_closed` holds the 2023 reports of plants that MSHA has since
listed as abandoned, and `kiln_reports_without_a_plant` the ones that nothing here explains.

`stacks_2023` holds every stack that a CO2 monitor watched in 2023: its running hours, its CO2 by quarter with the part
from biomass, and the fuels, all in the plant's own words. A stack is not always one kiln: some kilns share one, and
some have a second for the coal mill or the alkali bypass. Stacks add up to the plant's kiln report once biomass is
taken off. One plant also ran kilns without a monitor, and `unmonitored_2023` names them with the CO2 that is left.
`co2_by_year_t` is every kiln report since 2010. A rise in it can be a new monitor rather than more clinker: without
one, a plant reports the CO2 of its fuel under subpart C and not here.

`emissions_2023` holds what the inventory lists for the plant's EIS id, in the file's own digits and units (short tons
or pounds). A pollutant without a row is not in the inventory and is not zero. `outlier` is EPA's own flag with the
limit it was held against: `Low` and `High` the range EPA gives for that facility, `National` its limit for them all.

`districts` sets the plants with a 2023 kiln report beside table 5 of USGS's 2023 yearbook, which counts clinker plants
and their output by district from its own survey. USGS names no plant. It also counts idle plants that could restart
within six months, so `stopped_reporting` lists the plants there that once sent kiln reports and sent none for 2023.

`co2_per_clinker` divides the CO2 reported to EPA by USGS's clinker, and is no plant's factor. `left_for_fuel` takes
off what the limestone gives up by equation H-3 of 40 CFR 98.83 for a common clinker (PROCESS_CO2), and `gj_per_t_if`
is the heat in that remainder if one fuel had given all of it. The best kilns need about 3.3 GJ per tonne. A district
far below that on coal burned much gas or biomass, or its two public numbers do not describe the same output; EPA
publishes no fuel amounts for a monitored kiln. `nation` does the same for the country. It also gives the biomass
CO2, which EPA counts apart, and the other fuel CO2 of the same plants.
"""

import argparse
import csv
import datetime
from decimal import Decimal
import hashlib
import io
import itertools
import json
import math
import multiprocessing
from pathlib import Path
import re
import sys
from xml.etree import ElementTree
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
YEARBOOK = "607779aef2cfb024f61ffc059e622850e2845a1c797b6d4e1ca78a57d1064a02"
MINES_ZIP = ROOT / f"archive/first-print/2026-12-01/MSHA-01/{MINES}/Mines.zip"
HOURS_ZIP = OBJECTS / HOURS / "MinesProdQuarterly.zip"
SITES_ZIP = OBJECTS / SITES / "national_combined.zip"
INVENTORY_ZIP = OBJECTS / INVENTORY / "eis_report_38234_2023NEI_facility_summary_21jul2026.zip"
INVENTORY_CSV = "emis_sum_fac_38234.csv"
CARBON_JSON = ROOT / "planning/research/R6_samples/EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json"
GHGRP = ROOT / "archive/twin/ghgrp"
STACKS = "5385dd4afba22fc6bf0cbd6a9a4f51c37f0842967735bf6f592ea23bc9930d01"
STACKS_JSON = GHGRP / "H_CEMS_DETAILS_RY2023.json"
UNMONITORED = "e4709d3211e93eef62bb1ab9c75b729e16d9a6d32f02c8651b32b45e2dcb6b13"
UNMONITORED_JSON = GHGRP / "H_NO_CEMS_QRTR_DETAILS_RY2023.json"
HISTORY = "134a499089d4aa0c030b1a0f5111ae896525099ff760ace4c0963f6e2dd8f0c6"
HISTORY_JSON = GHGRP / "H_SUBPART_LEVEL_INFORMATION.json"
# EPA serves subpart C, the CO2 of fuel burned outside the kiln monitors, for every industry, 10,000 rows at a time.
FUEL_PAGES = {
    "853e9ad25a8e1780c6a47090f6549812188e36ce27867c76c97ff72c676d5f91": "C_SUBPART_LEVEL_INFORMATION_RY2023_0.json",
    "aa93af763417c5a0e6fb434f5f4e6a762497a357d939bc3dfb664412c5bbd6af": "C_SUBPART_LEVEL_INFORMATION_RY2023_10000.json",
}
YEARBOOK_XLSX = ROOT / "planning/research/R6_samples/USGS-MYB/myb1-2023-cemen-ERT.xlsx"

FIRST_YEAR = 2023
PROGRAMS = ("E-GGRT", "EIS", "TRIS")
# The inventory's code of each pollutant shown: the common ones, then ammonia, mercury, hydrochloric acid and lead.
POLLUTANTS = ("NOX", "SO2", "CO", "VOC", "PM10-PRI", "PM25-PRI", "NH3", "7439976", "7647010", "7439921")
LIMITS = {"Low": "outlier minimum", "High": "outlier maximum", "National": "national maximum"}
NEAR_M = 5_000
SAME_SPOT_M = 1_000
QUARRY_HOURS = 20_000

# USGS's table 5: the sheet, its title, and the columns used by their headings, read down the four lines.
CLINKER_SHEET = 6
CLINKER_TITLE = "CLINKER CAPACITY AND PRODUCTION IN THE UNITED STATES IN 2023 BY DISTRICT1"
CLINKER_COLUMNS = {
    "I": ("usgs_plants", "Total"), "K": ("usgs_kilns", "Number of kilns3"),
    "Q": ("usgs_capacity_kt", "Apparent annual capacity3, 7 (thousand metric tons)"),
    "S": ("usgs_clinker_kt", "Production (thousand metric tons)"),
}
DISTRICTS = {
    "Maine, New York, Pennsylvania": "ME NY PA", "Illinois": "IL", "Indiana, Ohio": "IN OH", "Michigan": "MI",
    "Iowa, Nebraska, South Dakota": "IA NE SD", "Kansas": "KS", "Missouri": "MO", "Florida": "FL",
    "Georgia, Maryland, Virginia, West Virginia": "GA MD VA WV", "South Carolina": "SC",
    "Alabama, Kentucky, Tennessee": "AL KY TN", "Arkansas and Oklahoma": "AR OK", "Texas, northern": "TX",
    "Texas, southern": "TX", "Arizona and New Mexico": "AZ NM", "Colorado and Wyoming": "CO WY",
    "Montana, Nevada, Oregon, Utah, Washington": "MT NV OR UT WA", "California": "CA", "Puerto Rico": "PR",
}
# The yearbook names the counties on both sides of its line through Texas. These hold the kilns: Bexar, Comal and Hays
# lie south of its Burnet and Williamson; Ellis, McLennan and Nolan north of its Bell, Falls and Tom Green; and Ector
# north of its Crane and Ward.
TEXAS = {
    "Ellis": "Texas, northern", "Mclennan": "Texas, northern", "Nolan": "Texas, northern", "Ector": "Texas, northern",
    "Bexar": "Texas, southern", "Comal": "Texas, southern", "Hays": "Texas, southern",
}

# Tonnes of CO2 that the limestone gives up per tonne of clinker: equation H-3 of 40 CFR 98.83 with its own two mass
# ratios, for a clinker of 65.5% CaO, 0.5 points of it not from carbonate, and 1.5% MgO. That clinker is an assumption.
PROCESS_CO2 = (Decimal("0.655") - Decimal("0.005")) * Decimal("0.785") + Decimal("0.015") * Decimal("1.092")
# Kilograms of CO2 per million Btu (higher heating value): table C-1 of 40 CFR 98.
FUEL_CO2 = {"petroleum coke": "102.41", "bituminous coal": "93.28", "natural gas": "53.06"}
GJ_PER_MMBTU = Decimal("1.055056")

CELL = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"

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


def sheet(workbook, number):
    """(row number, {column letters: text of the cell}) of one sheet of an Excel workbook."""
    with zipfile.ZipFile(workbook) as z:
        strings = ["".join(t.text or "" for t in item.iter(CELL + "t"))
                   for item in ElementTree.fromstring(z.read("xl/sharedStrings.xml"))]
        with z.open(f"xl/worksheets/sheet{number}.xml") as f:
            for _, row in ElementTree.iterparse(f):
                if row.tag != CELL + "row":
                    continue
                cells = {}
                for c in row:
                    value = c.find(CELL + "v")
                    if value is not None:
                        shown = strings[int(value.text)] if c.get("t") == "s" else value.text
                        cells[c.get("r").rstrip("0123456789")] = shown
                yield int(row.get("r")), cells
                row.clear()


def clinker(rows=None):
    """([district, its states, USGS's plants, kilns, capacity and clinker, row], the country's totals), from table 5."""
    if rows is None:
        if sha256(YEARBOOK_XLSX) != YEARBOOK:
            raise Refusal(f"{YEARBOOK_XLSX} is not the archived yearbook")
        rows = list(sheet(YEARBOOK_XLSX, CLINKER_SHEET))
    at = dict(rows)
    heads = {c: " ".join(at[n][c].strip() for n in range(4, 8) if at[n].get(c, "").strip()) for c in CLINKER_COLUMNS}
    if at[2].get("A") != CLINKER_TITLE or heads != {c: head for c, (_, head) in CLINKER_COLUMNS.items()}:
        raise Refusal(f"the headings of USGS's table 5 are {at[2].get('A')!r} and {heads}")
    found = []
    for n, cells in rows:
        name = cells.get("A", "").strip()
        if name in DISTRICTS:
            # `W` is a number that USGS withholds.
            facts = {field: None if cells[c] == "W" else cells[c] for c, (field, _) in CLINKER_COLUMNS.items()}
            found.append({"district": name, "states": DISTRICTS[name].split(), **facts, "row": str(n)})
    if [d["district"] for d in found] != list(DISTRICTS):
        raise Refusal(f"USGS's table 5 holds the districts {[d['district'] for d in found]}")
    named = {cells.get("A"): (n, cells) for n, cells in rows}
    (n, states), (m, everywhere) = named["Total10"], named["Grand total10"]
    return found, {"usgs_plants": everywhere["I"], "usgs_kilns": everywhere["K"], "usgs_clinker_kt": states["S"],
                   "rows": [str(n), str(m)]}


def closure(tonnes, clinker_kt):
    """What a sum of kiln CO2 says about a sum of clinker."""
    ratio = Decimal(tonnes) / 1000 / Decimal(clinker_kt)
    left = ratio - PROCESS_CO2
    return {
        "co2_per_clinker": f"{ratio:.3f}", "left_for_fuel": f"{left:.3f}",
        "gj_per_t_if": {f: f"{left * 1000 * GJ_PER_MMBTU / Decimal(kg):.2f}" for f, kg in FUEL_CO2.items()},
    }


def compare(districts, plants, closed, stopped):
    """USGS's districts, each beside the kiln reports of the plants in it."""
    def district(state, county):
        if state == "TX":
            if county not in TEXAS:
                raise Refusal(f"no USGS district is known for {county} County, Texas")
            return TEXAS[county]
        return next(d["district"] for d in districts if state in d["states"])

    reports, quiet = {}, {}
    for p in [*plants, *closed]:
        if p["co2_2023_t"]:
            reports.setdefault(district(p["state"], p.get("county")), []).append((p["msha_id"], p["co2_2023_t"]))
    for p in stopped:
        quiet.setdefault(district(p["state"], None), []).append(p)
    nothing = dict.fromkeys(("co2_per_clinker", "left_for_fuel", "gj_per_t_if"))
    shown = []
    for d in districts:
        mine = reports.get(d["district"], [])
        tonnes = sum((Decimal(co2["tonnes"]) for _, co2 in mine), Decimal(0))
        made = d["usgs_clinker_kt"]
        shown.append(d | {
            "kiln_reports": str(len(mine)), "reported_by": [i for i, _ in mine], "co2_2023_t": f"{tonnes:f}",
            **(closure(tonnes, made) if made else nothing), "stopped_reporting": quiet.get(d["district"], []),
        })
    return shown


def other_fuel(kilns):
    """Tonnes of CO2 that the plants in `kilns` report for fuel burned outside their kiln reports (subpart C)."""
    rows = [r for digest, name in FUEL_PAGES.items() for _, r in archived(GHGRP / name, digest)
            if r["facility_id"] in kilns and r["ghg_gas_name"] == "Carbon Dioxide"]
    if len({r["facility_id"] for r in rows}) != len(rows):
        raise Refusal("EPA's fuel rows hold a plant twice")
    return sum((Decimal(r["ghg_quantity"]) for r in rows), Decimal(0))


def nation(totals, plants, closed, fuel):
    """The country's kiln CO2 beside USGS's clinker, and what the kiln reports leave out."""
    reported = [p for p in [*plants, *closed] if p["co2_2023_t"]]
    tonnes = sum((Decimal(p["co2_2023_t"]["tonnes"]) for p in reported), Decimal(0))
    biomass = sum((Decimal(k["biogenic_co2_t"]) for p in reported for k in p["stacks_2023"]), Decimal(0))
    return totals | {
        "kiln_reports": str(len(reported)), "co2_2023_t": f"{tonnes:f}",
        "process_co2_per_clinker": f"{PROCESS_CO2:.3f}", **closure(tonnes, totals["usgs_clinker_kt"]),
        "biogenic_co2_2023_t": f"{biomass:f}", "other_fuel_co2_2023_t": f"{fuel:f}",
    }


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


def archived(path, digest):
    """The rows of an archived EPA answer, numbered from 0. Numbers stay in the digits EPA wrote."""
    if sha256(path) != digest:
        raise Refusal(f"{path} is not the archived file")
    return enumerate(json.loads(path.read_text(), parse_float=str, parse_int=str))


def carbon():
    """{GHGRP id: (row index, tonnes of CO2 as published)} for reporting year 2023, subpart H."""
    return {r["facility_id"]: (i, r["ghg_quantity"])
            for i, r in archived(CARBON_JSON, CARBON) if r["ghg_name"] == "Carbon Dioxide"}


def history():
    """{GHGRP id: {year: tonnes of kiln CO2}} for every year that EPA publishes."""
    found = {}
    for n, r in archived(HISTORY_JSON, HISTORY):
        if r["ghg_name"] == "Carbon Dioxide":
            years = found.setdefault(r["facility_id"], {})
            if r["reporting_year"] in years:
                raise Refusal(f"row {n} reports {r['reporting_year']} of {r['facility_id']} a second time")
            years[r["reporting_year"]] = r["ghg_quantity"]
    return {i: dict(sorted(years.items())) for i, years in found.items()}


def stacks():
    """{GHGRP id: its monitored stacks in 2023}. EPA has a row per stack and quarter."""
    fields = {
        "stack": "cml_name", "units": "unit_names", "hours": "cml_total_operating_hours", "co2_t": "cems_co2_emissions",
        "biogenic_co2_t": "cems_biogenic_co2_emissions", "fuels": "cems_fuel", "from": "cems_methodology_start_date",
        "to": "cems_methodology_end_date",
    }
    found = {}
    for n, r in archived(STACKS_JSON, STACKS):
        quarter = re.fullmatch(r"(First|Second|Third|Fourth) Quarter-([0-9.]+) Metric Tons",
                               r["cems_co2_emissions_by_quarter"])
        if not quarter:
            raise Refusal(f"row {n} of EPA's stacks has the quarter {r['cems_co2_emissions_by_quarter']!r}")
        q = ("First", "Second", "Third", "Fourth").index(quarter[1])
        facts = {name: r[field] for name, field in fields.items()}
        stack = found.setdefault(r["facility_id"], {}).setdefault(
            facts["stack"], facts | {"co2_by_quarter_t": [None] * 4, "rows": [None] * 4})
        if any(stack[name] != v for name, v in facts.items()) or stack["rows"][q]:
            raise Refusal(f"row {n} of EPA's stacks contradicts or repeats another row of {facts['stack']!r}")
        stack["co2_by_quarter_t"][q], stack["rows"][q] = quarter[2], str(n)
    for i, plant in found.items():
        for stack in plant.values():
            if None in stack["rows"]:
                raise Refusal(f"stack {stack['stack']!r} of {i} has no row for every quarter")
    return {i: list(plant.values()) for i, plant in found.items()}


def unmonitored():
    """{GHGRP id: its kilns that ran without a CO2 monitor in 2023}."""
    found = {}
    for _, r in archived(UNMONITORED_JSON, UNMONITORED):
        found.setdefault(r["facility_id"], set()).add(r["unit_name"])
    return {i: sorted(kilns) for i, kilns in found.items()}


def kiln_facts(ghgrp_id, tonnes, monitored, without, years):
    """(what EPA's kiln rows say of one plant, notes on where they disagree)."""
    mine, notes = monitored.get(ghgrp_id, []), []
    for k in mine:
        quarters = sum(map(Decimal, k["co2_by_quarter_t"]))
        if abs(quarters - Decimal(k["co2_t"])) > 1:
            notes.append(f"the quarters of stack {k['stack']} add up to {quarters} t, and EPA's year is {k['co2_t']} t")
    left = Decimal(tonnes) - sum((Decimal(k["co2_t"]) - Decimal(k["biogenic_co2_t"]) for k in mine), Decimal(0))
    kilns = without.get(ghgrp_id)
    if abs(left) > 1 and not (kilns and left > 0):
        raise Refusal(f"the stacks of {ghgrp_id} miss its kiln report by {left} t")
    return {
        "stacks_2023": mine, "unmonitored_2023": {"kilns": kilns, "co2_t": f"{left:f}"} if kilns else None,
        "co2_by_year_t": [[year, t] for year, t in years[ghgrp_id].items()],
    }, notes


def build(rows=None):
    """The table, from files in this repository only."""
    rows, sites, co2, emitters = mines() if rows is None else rows, epa_sites(), carbon(), inventory()
    monitored, without, years = stacks(), unmonitored(), history()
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
        ghgrp_id = sites[key]["id"]
        facts, notes = kiln_facts(ghgrp_id, co2[ghgrp_id][1], monitored, without, years)
        closed.append({
            "msha_id": mine, "row": str(line), "name": " ".join(m["CURRENT_MINE_NAME"].split()), "state": m["STATE"],
            "abandoned_on": m["CURRENT_STATUS_DT"], "ghgrp_id": ghgrp_id, "evidence": evidence,
            "co2_2023_t": report(co2, ghgrp_id), **facts, "notes": notes,
        })
    hours = {}
    for n, r in read_rows(EXTRACT / "msha_mill_hours.psv", "|"):
        hours.setdefault(r["MINE_ID"], []).append(
            [f"{r['CAL_YR']}Q{r['CAL_QTR']}", r["HOURS_WORKED"], r["AVG_EMPLOYEE_CNT"], str(n)])
    at = {i: position(m["LATITUDE"], m["LONGITUDE"], i) for i, (_, m) in plants.items()}
    apart = {frozenset(p): geodesic_m(at[p[0]], at[p[1]]) for p in itertools.combinations(plants, 2)}
    explained = {sites[key]["id"] for key, _, _ in links["E-GGRT"].values()} | {c["ghgrp_id"] for c in closed}
    closed.sort(key=lambda c: c["msha_id"])
    described = [describe(i, plants, links, ambiguous, sites, co2, emitters, sorted(hours.get(i, [])), apart)
                 for i in plants]
    for p in described:
        if p["co2_2023_t"]:
            facts, notes = kiln_facts(p["epa"]["E-GGRT"]["id"], p["co2_2023_t"]["tonnes"], monitored, without, years)
            p["notes"] += notes
        else:
            facts = {"stacks_2023": [], "unmonitored_2023": None, "co2_by_year_t": []}
        # Before the hours, which are long.
        p.update(facts, mill_hours=p.pop("mill_hours"))
    places = [position(p["stands"]["latitude"], p["stands"]["longitude"], p["msha_id"]) for p in described]
    stopped = [{
        "ghgrp_id": i, "name": sites[f"E-GGRT:{i}"]["name"], "state": sites[f"E-GGRT:{i}"]["state"],
        "last_report": max(seen), "last_co2": max((y for y, t in seen.items() if Decimal(t)), default=None),
    } for i, seen in sorted(years.items(), key=lambda x: int(x[0])) if i not in co2]
    districts, totals = clinker()
    return {
        "schema": "fconc.twin.plants.v1",
        "last_evidence_us": micros(max(s["captured_at"] for s in SOURCES.values() if s["captured_at"])),
        "sources": SOURCES,
        "extracts": {p.name: sha256(p) for p in sorted(EXTRACT.iterdir())},
        "plants": described,
        "nation": nation(totals, described, closed, other_fuel(co2)),
        "districts": compare(districts, described, closed, stopped),
        "kilns_closed": closed,
        "kiln_reports_without_a_plant": [
            {"ghgrp_id": i, "name": sites[f"E-GGRT:{i}"]["name"], "state": sites[f"E-GGRT:{i}"]["state"],
             "co2_2023_t": report(co2, i)}
            for i in sorted(set(co2) - explained, key=int)
        ],
        "distances_m": {
            "between": list(plants),
            "rows": [[shown(geodesic_m(a, b)) for b in places[:i]] for i, a in enumerate(places)],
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
        "position_doubt_m": str(round(min(off))) if off else None, "stands": stands(m, epa), "notes": notes,
        "mine_type": m["CURRENT_MINE_TYPE"], "status": m["CURRENT_MINE_STATUS"], "status_date": m["CURRENT_STATUS_DT"],
        "shown_as": "quarry" if m["CURRENT_MINE_TYPE"] != "Facility" and recent < QUARRY_HOURS else "cement plant",
        "kiln": "observed" if emitted and float(emitted["tonnes"]) > 0 else "none reported", "co2_2023_t": emitted,
        "emissions_2023": [emitted_by[code] for code in POLLUTANTS if code in emitted_by],
        "epa": epa, "mill_hours": quarters,
    }


def stands(mine, epa):
    """The place of a plant and the list that gives it."""
    for program in ("EIS", "TRIS", "E-GGRT"):
        if program in epa and epa[program]["latitude"]:
            return {"latitude": epa[program]["latitude"], "longitude": epa[program]["longitude"], "from": program}
    return {"latitude": mine["LATITUDE"], "longitude": mine["LONGITUDE"], "from": "MSHA"}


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
    "EPA-09/stacks": source(STACKS, STACKS_JSON.name, "rows counted from 0", "2026-12-23T00:10:54.683717Z",
                            "https://data.epa.gov/efservice/H_CEMS_DETAILS/REPORTING_YEAR/=/2023/JSON"),
    "EPA-09/unmonitored": source(UNMONITORED, UNMONITORED_JSON.name, "all rows", "2026-12-23T00:11:07.053354Z",
                                 "https://data.epa.gov/efservice/H_NO_CEMS_QRTR_DETAILS/REPORTING_YEAR/=/2023/JSON"),
    "EPA-09/history": source(HISTORY, HISTORY_JSON.name, "all rows", "2026-12-23T00:13:39.482027Z",
                             "https://data.epa.gov/efservice/H_SUBPART_LEVEL_INFORMATION/JSON"),
    **{f"EPA-09/fuel-{n}": source(
        digest, name, "rows counted from 0", f"2026-12-23T00:12:{second}Z",
        f"https://data.epa.gov/efservice/C_SUBPART_LEVEL_INFORMATION/REPORTING_YEAR/=/2023/ROWS/{first}/JSON")
       for n, (digest, name), first, second in zip(
           "12", FUEL_PAGES.items(), ("0:9999", "10000:19999"), ("36.250160", "39.003182"))},
    # The capture time of the yearbook was not recorded either.
    "USGS-05": source(YEARBOOK, YEARBOOK_XLSX.name, "T5", None,
                      "https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/"
                      + YEARBOOK_XLSX.name),
}


def encode(table):
    """One line per plant and per distance row, so a change to one plant is one line of the diff."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    def lines(rows):
        return "[\n" + ",\n".join(map(line, rows)) + "\n]"

    parts = [f"{line(k)}:{lines(v) if k in ('plants', 'districts', 'kilns_closed') else line(v)}"
             for k, v in table.items() if k != "distances_m"]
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
