#!/usr/bin/env python3
"""Build archive/twin/closings.json: which US coal units are due to stop, and what fly ash that leaves (plan §44.41).

    python3 -I tools/twin/closings_table.py --check | --write
    python3 -I tools/twin/closings_table.py --extract      (needs the archived workbooks in the object store)

Fly ash replaces cement, and it comes from coal plants, many of which are due to close or to turn to gas. EPA keeps a
list of the units that supply the grid (NEEDS) with the year in which each is due to stop. This program puts the
newest edition beside the ash that each plant sold in 2025, and tells how well the editions of 2018 to 2024 came true.

`--extract` copies what is used out of 19 archived files into `archive/twin/extract-closings/`:

- `needs.csv`: the coal units of eight editions of NEEDS, the last one of each year from 2018 to 2025, with the sheet
  and row where each stands. A unit is due to stop in its `Retirement Year`, or in the year in which it turns to gas
  if that is earlier. From 2020 on, units that close before the first year of EPA's model stand in a sheet of dropped
  capacity, most only as `Planned Retirement by 06/2023` (`by`: the year is a limit and no date). Such a unit keeps
  the year that the last edition before had for it, if that lies between the edition and the limit, else the limit.
- `burned.csv`: units that burned more than 10,000 million Btu of coal in a year: 2018 to 2023 from EPA's eGRID, 2025
  and January to September 2026 from page 3 of EIA's Form 923.
- `listed.csv`: units on coal in EPA's yearly lists of 2024 and 2026. There is no eGRID for 2024 yet, so a unit burned
  coal in 2024 if it is on that list and burned coal in 2023 or 2025. The list of 2026 stands in for plants that
  report to EIA once a year, whose figures for 2026 are not out.
- `plants.csv`: name, state, coal burned in 2025 and 2026 by EIA, and eGRID's position of every plant above.
- `names.csv`: which names EPA and EIA give to the same boiler and generator, from EPA's crosswalk.

Two readings of what is due. EPA's documentation of the edition of November 2025 says that it holds only the closings
that owners had filed with EIA by April 2025 for 2030 or sooner, and none from other public announcements (nine units
have later years all the same). The editions of 2022 to 2024 had other announcements too. So 70 GW that had a year in
June 2024 have none in 2025; 25 GW of them were due by 2030. Some owners have changed their plans since, others have
not, and nothing here tells which. The table gives each unit the year of the newest edition (`due`) and, where it has
none, the year of June 2024 (`announced`), and the command tells both ways.

Sixteen plants that gave EIA an account of their ash burned coal in 2025 and have no coal unit in the newest edition.
It counts units that can burn both among those on gas (Brunner Island, North Omaha) and drops power that a works makes
for itself (Archer Daniels Midland in Decatur). Such a plant counts as running on. That misses one closing: unit 4 of
Lawrence in Kansas, 111 MW, had 2028 in June 2024, but the ash cannot be shared out, because the plant's other coal
unit stands under gas.

What the record says (`record`): a unit has stopped by the end of a year if it burned no coal in the next year or
later. Judged are the editions of 2021 to 2024 on the ends of 2022 to 2025, everything by capacity. `unit_error` is the
mean squared error for single units. `near_percent` is how far off the coal left within 300 km of a US cement plant with
a kiln was told, in percent of the capacity that stood there (root of the mean square). Three rivals stand beside
`as_planned`: `chances` stops units with chances counted on the editions of 2018 to 2020 up to the end of 2021 (due this
year, overdue, not due yet, without a plan), `one_rate` gives all units one chance, and `nobody_stops` says what it
says. `by_edition` tells how the plans of each edition did by themselves.

The rules of the trial were written before the plans were compared with anything: a rule of chances was to be used only
if it beat the plans as they stand in both measures. It never did, so the command tells the plans as they are, with
their record. On single units the two are level; near the cement plants the plans were closer. The judgement was done
four times, each time after a fault in the data had been mended; §44.41 tells all four.

The record counts a unit past its date as gone. The command knows more: a unit past its date runs on if it burned coal
in 2026, and a unit that burned none is gone.
"""

import argparse
import collections
import csv
import hashlib
import importlib.util
import io
import json
import math
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import re
import sys
import xml.etree.ElementTree as ElementTree
import zipfile


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


ROOT = Path(__file__).resolve().parents[2]
haul = _load("closings_haul", ROOT / "tools/twin/haul_table.py")
TWIN = ROOT / "archive/twin"
TABLE, ANSWERS = TWIN / "closings.json", ROOT / "fixtures/twin/closings_answers.json"
EXTRACT = TWIN / "extract-closings"
OBJECTS = Path.home() / ".local/share/franken_concrete/objects"
FORMS = {2025: ("1bff7092a86f6678c069c986829da5a23104048fc1aafb65b0776e3c904284de", "f923_2025.zip"),
         2026: ("1ae5c1916e59afd9af9f26725d5ea7f538f644cb72143f2ceef62ef2ad72c004", "f923_2026.zip")}
FIT = ("2018-11-30", "2019-09-30", "2020-12-16")
JUDGE = ("2021-10-25", "2022-10-14", "2023-08-07", "2024-06-06")
NOW = "2025-11-28"
FIRST_END, LAST_END = 2022, 2025
# The years for which the command answers. EPA's edition is of 2025; the editions judged reach four years ahead.
ENDS = range(2025, 2031)
NEAR_M = 300_000
LEAST_MW = 1000
LITTLE = 10_000
# How many years ahead an edition is judged by itself, as far as the first of JUDGE can be.
FAR = 4
COAL = {"ANT", "BIT", "LIG", "RC", "SC", "SUB", "WC", "SGC"}
MONTHS = ("January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November",
          "December")
MAIN = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
LINK = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}"
WAYS = ("as_planned", "chances", "one_rate", "nobody_stops")
CREDIT = ("U.S. EPA, National Electric Energy Data System (NEEDS), eGRID, CAMPD and the EPA-EIA crosswalk (MIT "
          "licence); U.S. Energy Information Administration, Form EIA-923")
# The questions whose answers stand in fixtures/twin/closings_answers.json; tests/twin_closings.rs asks the same.
ASKED = ({}, {"late": "3"}, {"near": "48201"}, {"near": "17031", "late": "2"}, {"near": "08031", "within-km": "500"},
         {"near": "06037"}, {"near": "13121", "within-km": "120", "late": "5"}, {"near": "53033"},
         {"near": "48309", "within-km": "100"}, {"near": "19033"}, {"near": "42091", "within-km": "250"},
         {"near": "47037", "within-km": "3000"})


class Refusal(Exception):
    """The files do not say what this program expects."""


# --- the archived files

def sheets(book):
    """{name of a sheet: its part} of an open workbook."""
    parts = {r.get("Id"): r.get("Target") for r in ElementTree.fromstring(book.read("xl/_rels/workbook.xml.rels"))}
    return {s.get("name").strip(): "xl/" + parts[s.get(LINK + "id")].removeprefix("/xl/")
            for s in ElementTree.fromstring(book.read("xl/workbook.xml")).iter(MAIN + "sheet")}


def lines(book, part):
    """(row number, {column letters: text}) of one sheet."""
    shared = ["".join(t.text or "" for t in item.iter(MAIN + "t"))
              for item in ElementTree.fromstring(book.read("xl/sharedStrings.xml"))]
    with book.open(part) as sheet:
        for _, row in ElementTree.iterparse(sheet):
            if row.tag != MAIN + "row":
                continue
            cells = {}
            for c in row:
                value = c.find(MAIN + "v")
                if value is not None:
                    said = shared[int(value.text)] if c.get("t") == "s" else value.text
                    cells[c.get("r").rstrip("0123456789")] = said
            yield int(row.get("r")), cells
            row.clear()


def records(book, part, wanted):
    """(row number, a function from heading to text) for the rows below the heading that holds the word `wanted`."""
    heads = None
    for number, cells in lines(book, part):
        if heads is None:
            found = {" ".join(text.split()): at for at, text in cells.items()}
            heads = found if wanted in found else None
            continue
        yield number, heads, lambda name, cells=cells: cells.get(heads.get(name), "").strip()


def archived(sha, name):
    path = OBJECTS / sha / name
    if not path.exists():
        raise Refusal(f"FCONC-REF-272: {path} is not in the object store")
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != sha:
        raise Refusal(f"{path} is not the archived file")
    return data


def needs(edition, data):
    """Coal units of an edition: edition, sheet, row, plant, unit, MW, year due, year of gas, `by` or `in` if
    dropped."""
    rows = []
    with zipfile.ZipFile(io.BytesIO(data)) as book:
        for sheet, part in sheets(book).items():
            dropped = "ropped" in sheet
            if "Key" in sheet or "ardwired" in sheet:
                continue
            for number, heads, get in records(book, part, "ORIS Plant Code"):
                if not dropped and "Retirement Year" not in heads:
                    break
                coal = (get("PlantType") or get("Plant Type")) == "Coal Steam"
                due, gas = get("Retirement Year"), get("C2G Online Year")
                if dropped:
                    by = re.search(r"Planned Retirement by \d+/(\d{4})", get("Notes"))
                    due = by[1] if by else due
                    if not coal or due in ("", "9999"):
                        continue
                elif not coal and not get("C2G"):
                    continue
                rows.append([edition, sheet, number, get("ORIS Plant Code"), get("Unit ID"),
                             clean(get("Capacity (MW)")), due, gas, ("by" if by else "in") if dropped else ""])
    return "needs", rows


def clean(text):
    """A number without the noise of a binary fraction: 31.006900000000002 is 31.0069."""
    return f"{float(text):.6f}".rstrip("0").rstrip(".")


def egrid(year, data):
    """Units that burned coal in a year of eGRID, and where its plants are."""
    burned, places = [], []
    with zipfile.ZipFile(io.BytesIO(data)) as book:
        named = sheets(book)
        for number, _, get in records(book, named[f"UNT{year[2:]}"], "ORISPL"):
            if get("FUELU1") in COAL and float(get("HTIAN") or 0) > LITTLE:
                burned.append([year, get("ORISPL"), get("UNITID"), round(float(get("HTIAN")))])
        for number, _, get in records(book, named[f"PLNT{year[2:]}"], "ORISPL"):
            if get("LAT") and get("LON"):
                places.append([year, get("ORISPL"), clean(get("LAT")), clean(get("LON"))])
    return "egrid", (burned, places)


def listed(year, data):
    """Units on coal in EPA's yearly list. Its columns about owners and representatives are not read."""
    rows = csv.DictReader(io.StringIO(data.decode("utf-8-sig"), newline=""))
    return "listed", [[year, r["Facility ID"], r["Unit ID"]] for r in rows
                      if "coal" in r["Primary Fuel Type"].lower() and "Operating" in r["Operating Status"]]


def crosswalk(_, data):
    rows = csv.DictReader(io.StringIO(data.decode("utf-8-sig"), newline=""))
    keys = "CAMD_PLANT_ID", "CAMD_UNIT_ID", "EIA_PLANT_ID", "EIA_BOILER_ID", "EIA_GENERATOR_ID"
    return "names", [[r[k] for k in keys] for r in rows]


def form(year, data):
    """Coal burned by boiler, and by plant with its name, state and how often it reports, from EIA's Form 923."""
    with zipfile.ZipFile(io.BytesIO(data)) as outer:
        inner = next(n for n in outer.namelist() if "Schedules_2_3_4_5" in n)
        book = zipfile.ZipFile(io.BytesIO(outer.read(inner)))
    number = lambda text: float(text) if text not in ("", ".") else 0.0
    boilers, plants = collections.Counter(), {}
    with book:
        named = sheets(book)
        months = None
        for _, heads, get in records(book, named["Page 3 Boiler Fuel Data"], "Plant Id"):
            if months is None:
                find = lambda word, month: next(h for h in heads if word in h.lower().replace(" ", "")
                                                and month.lower() in h.lower())
                months = [(find("quantity", m), find("mmbtu", m)) for m in MONTHS]
            if get("Reported Fuel Type Code") in COAL:
                boilers[get("Plant Id"), get("Boiler Id")] += sum(number(get(a)) * number(get(b)) for a, b in months)
        months = None
        for _, heads, get in records(book, named["Page 1 Generation and Fuel Data"], "Plant Id"):
            if months is None:
                months = [next(h for h in heads if h.lower().startswith("tot_mmbtu") and m.lower() in h.lower())
                          for m in MONTHS]
            plant = plants.setdefault(get("Plant Id"), [get("Plant Name"), get("Plant State"), "", 0.0])
            plant[2] = get("Respondent Frequency") or plant[2]
            if get("Reported Fuel Type Code") in COAL:
                plant[3] += sum(number(get(m)) for m in months)
    return "form", (year, [[year, *key, round(x)] for key, x in boilers.items() if x > LITTLE], plants)


def one(job):
    kind, of, sha, name = job
    reader = {"EPA-NEEDS": needs, "EPA-EGRID": egrid, "EPA-CAMPD": listed, "EPA-CROSSWALK": crosswalk, "EIA": form}
    return reader[kind](of, archived(sha, name))


def files():
    with (EXTRACT / "files.csv").open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def extract():
    jobs = [("EIA", year, *FORMS[year]) for year in FORMS]
    jobs += [(f["source"], f["of"], f["sha256"], f["file"]) for f in files()]
    with ProcessPoolExecutor(5) as pool:
        done = list(pool.map(one, jobs))
    every = lambda kind: [part for k, part in done if k == kind]
    units = [row for part in every("needs") for row in part]
    burned = [row for part, _ in every("egrid") for row in part] + [r for _, part, _ in every("form") for r in part]
    ids = {row[3] for row in units} | {row[1] for row in burned}
    forms = {year: plants for year, _, plants in every("form")}
    at = {}
    for _, places in sorted(every("egrid"), key=lambda part: part[1][0][0]):
        at |= {plant: (latitude, longitude) for _, plant, latitude, longitude in places}
    plants = []
    for i in sorted(ids | set(at) & set(forms[2025]) & {p for p, row in forms[2025].items() if row[3] > 0}, key=int):
        now, soon = forms[2025].get(i), forms[2026].get(i)
        name, state, reports, heat = now or soon or ("", "", "", "")
        plants.append([i, name, state, reports, round(now[3]) if now else "", round(soon[3]) if soon else "",
                       *at.get(i, ("", ""))])
    key = lambda row: [(int(x) if str(x).isdigit() else -1, str(x)) for x in row]
    out = {"needs.csv": ("edition,sheet,row,plant,unit,mw,due,to_gas,dropped", units),
           "burned.csv": ("year,plant,unit,mmbtu", burned),
           "listed.csv": ("year,plant,unit", [r for part in every("listed") for r in part if r[1] in ids]),
           "plants.csv": ("plant,name,state,reports,mmbtu_2025,mmbtu_2026,latitude,longitude", plants),
           "names.csv": ("plant,unit,eia_plant,boiler,generator",
                         {tuple(r) for part in every("names") for r in part if r[0] in ids or r[2] in ids})}
    for name, (heads, rows) in out.items():
        with (EXTRACT / name).open("w", encoding="utf-8", newline="") as f:
            w = csv.writer(f, lineterminator="\n")
            w.writerow(heads.split(","))
            w.writerows(rows if name == "needs.csv" else sorted(rows, key=key))
        print(f"{name}: {len(rows)} rows")


# --- what the extracts say

def rows(name):
    with (EXTRACT / name).open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def plain(unit):
    """A unit's name without signs and leading zeros."""
    return re.sub(r"[^A-Z0-9]", "", unit.upper()).lstrip("0")


def plans():
    """{edition: {(plant, unit): (MW, last year or None)}} in the names of NEEDS."""
    found, dropped = collections.defaultdict(dict), []
    for r in rows("needs.csv"):
        key = r["plant"], r["unit"]
        if r["dropped"]:
            dropped.append((r["edition"], key, float(r["mw"]), int(r["due"]), r["dropped"]))
            continue
        ends = [int(year) for year in (r["due"], r["to_gas"]) if year and int(year) < 9999]
        found[r["edition"]][key] = float(r["mw"]), min(ends) if ends else None
    for edition, key, mw, due, how in sorted(dropped, key=lambda row: row[0]):
        if key not in found[edition]:
            found[edition][key] = mw, dated(found, edition, key, due) if how == "by" else due
    # The newest edition drops fourteen units for want of a place in EPA's model, with no word on when they stop.
    for edition, key, mw, _, how in dropped:
        if edition == JUDGE[-1] and how == "by":
            found[NOW].setdefault(key, (mw, None))
    return found


def dated(found, edition, key, limit):
    """The year that the last edition before had for a unit of which this one only says that it stops by a limit."""
    for before in sorted((e for e in found if e < edition), reverse=True):
        year = found[before].get(key, (0, None))[1]
        if year is not None:
            return year if int(edition[:4]) <= year < limit else limit
    return limit


def silent():
    """Plants that report to EIA once a year and that EPA does not list: nothing tells yet if they burned coal in
    2026."""
    known = {r["plant"] for r in rows("listed.csv") if r["year"] == "2026"}
    return {r["plant"] for r in rows("plants.csv") if r["reports"] != "M"} - known


def burning():
    """{(plant, unit) as EPA or EIA names it: the years in which it burned coal}, the names that go with each, and the
    heat of each year."""
    names, years, heat = collections.defaultdict(set), collections.defaultdict(set), collections.defaultdict(dict)
    for r in rows("names.csv"):
        generator, boiler = (r["eia_plant"], r["generator"]), (r["eia_plant"], r["boiler"])
        names[r["plant"], r["unit"]] |= {name for name in (boiler, generator) if name[1]}
        if r["boiler"] and r["generator"]:
            names[boiler].add(generator)
    for r in rows("burned.csv"):
        key, year = (r["plant"], r["unit"]), int(r["year"])
        years[key].add(year)
        heat[year][key] = int(r["mmbtu"])
    monthly = {r["plant"] for r in rows("plants.csv") if r["reports"] == "M"}
    settled = {key: set(value) for key, value in years.items()}
    for r in rows("listed.csv"):
        key, year = (r["plant"], r["unit"]), int(r["year"])
        seen = set().union(*(settled.get(name, set()) for name in {key} | names[key]))
        if year == 2024 and seen & {2023, 2025} or year == 2026 and key[0] not in monthly and 2025 in seen:
            years[key].add(year)
    quiet = silent()
    for key, value in years.items():
        if 2025 in value and key[0] in quiet:
            value.add(2026)
    return years, names, heat


class World:
    """The coal units of each edition, and the years in which each burned coal."""

    def __init__(self):
        self.plans = plans()
        source, names, heat = burning()
        self.at, self.years, self.not_joined = positions(), {}, {}
        for edition, plan in self.plans.items():
            alike = collections.defaultdict(set)
            for plant, unit in plan:
                alike[plant, plain(unit)].add((plant, unit))
            years, year, lost = collections.defaultdict(set), int(edition[:4]), 0
            for key, burned in source.items():
                respelt = alike[key[0], plain(key[1])]
                for found in ({key}, names[key], respelt if len(respelt) == 1 else set()):
                    if found & plan.keys():
                        for name in found & plan.keys():
                            years[name] |= burned
                        break
                else:
                    lost += heat[year].get(key, 0)
            self.years[edition] = years
            whole = sum(heat[year].values())
            self.not_joined[edition] = 100 * lost / whole if whole else None

    def coal(self, edition):
        """The units of an edition that burned coal in its year: (unit, MW, last year or None)."""
        year = int(edition[:4])
        return [(unit, *plan) for unit, plan in sorted(self.plans[edition].items())
                if year in self.years[edition][unit]]

    def stopped(self, edition, unit, end):
        return not any(year > end for year in self.years[edition][unit])


def positions():
    """{plant: (latitude, longitude)}: as `fconc twin ash` has it, else as eGRID does."""
    found = {r["plant"]: (r["latitude"], r["longitude"]) for r in rows("plants.csv") if r["latitude"]}
    return found | {p["eia_id"]: (p["latitude"], p["longitude"]) for p in ash() if p["latitude"]}


def ash():
    return json.loads((TWIN / "ash.json").read_text(encoding="utf-8"))["plants"]


# --- the record of the plans

def counted(world, editions, last):
    """By capacity: what part of the units of each kind stopped in a year, and how many MW-years that rests on."""
    at, gone = collections.Counter(), collections.Counter()
    for edition in editions:
        for unit, mw, due in world.coal(edition):
            for year in range(int(edition[:4]), last + 1):
                kind = "no_plan" if due is None else "early" if year < due else "due" if year == due else "overdue"
                for k in (kind, "any"):
                    at[k] += mw
                    gone[k] += mw * world.stopped(edition, unit, year)
                if world.stopped(edition, unit, year):
                    break
    return {k: gone[k] / at[k] for k in at}, at


def on_time(world, editions, last):
    """Of the capacity that an edition had due in a year up to `last`, what had stopped by the end of that year: (MW due,
    summed over the editions, MW of different units among them, the part that had stopped)."""
    due_mw, gone, units = 0, 0, {}
    for edition in editions:
        for unit, mw, due in world.coal(edition):
            if due is not None and int(edition[:4]) <= due <= last:
                due_mw += mw
                gone += mw * world.stopped(edition, unit, due)
                units[unit] = mw
    return due_mw, sum(units.values()), gone / due_mw


def ways(chance):
    """Each way tells the chance that a unit has stopped by the end of a year, from an edition's year on."""
    def by_kind(first, due, end):
        runs = 1.0
        for year in range(first, end + 1):
            runs *= 1 - chance["no_plan" if due is None else "early" if year < due else "due" if year == due
                               else "overdue"]
        return 1 - runs
    return {"as_planned": lambda first, due, end: float(due is not None and due <= end), "chances": by_kind,
            "one_rate": lambda first, due, end: 1 - (1 - chance["any"]) ** (end - first + 1),
            "nobody_stops": lambda first, due, end: 0.0}


def judged(world, told, last, editions=JUDGE, first_end=FIRST_END):
    """{way: {years ahead: [squared error by capacity, capacity, [misses near the kilns in percent]]}}."""
    kilns = [haul.on_earth(p["latitude"], p["longitude"]) for p in
             json.loads((TWIN / "plants.json").read_text(encoding="utf-8"))["plants"] if p["kiln"] == "observed"]
    at = {plant: haul.on_earth(*place) for plant, place in world.at.items()}
    out = {way: collections.defaultdict(lambda: [0.0, 0.0, []]) for way in told}
    for edition in editions:
        first, units = int(edition[:4]), world.coal(edition)
        near = [[n for n, (unit, *_) in enumerate(units) if unit[0] in at and haul.metres(kiln, at[unit[0]]) <= NEAR_M]
                for kiln in kilns]
        near = [(circle, stood) for circle in near if (stood := sum(units[n][1] for n in circle)) >= LEAST_MW]
        for end in range(max(first, first_end), last + 1):
            truth = [world.stopped(edition, unit, end) for unit, *_ in units]
            for way, tell in told.items():
                miss = [tell(first, due, end) - gone for (_, _, due), gone in zip(units, truth)]
                cell = out[way][end - first]
                cell[0] += sum(mw * m * m for m, (_, mw, _) in zip(miss, units))
                cell[1] += sum(mw for _, mw, _ in units)
                # Told gone and still there: less is told to be left than was, a negative miss.
                cell[2] += [-100 * sum(units[n][1] * miss[n] for n in circle) / stood for circle, stood in near]
    return out


def rms(values):
    return math.sqrt(sum(x * x for x in values) / len(values))


def tenth(values, part):
    """The value below which `part` tenths of them lie."""
    return sorted(values)[len(values) * part // 10]


def decimal(value, places=1):
    text = f"{value:.{places}f}"
    return text[1:] if text.startswith("-") and not text.strip("-0.") else text


def record(world):
    chance, _ = counted(world, FIT, JUDGE_FROM)
    told = ways(chance)
    out = {"editions": [], "by_edition": [], "on_time": [], "judged": [], "by_years_ahead": []}
    for edition in FIT + JUDGE + (NOW,):
        units = world.coal(edition)
        lost = world.not_joined[edition]
        out["editions"].append({
            "edition": edition, "units": str(len(units)), "gw": decimal(sum(mw for _, mw, _ in units) / 1000),
            "due_by_2030_gw": decimal(sum(mw for _, mw, due in units if due and due <= 2030) / 1000),
            "heat_not_joined_percent": lost if lost is None else decimal(lost)})
    for edition in FIT + JUDGE:
        last = min(LAST_END, int(edition[:4]) + FAR)
        cells = judged(world, {"as_planned": told["as_planned"]}, last, (edition,), int(edition[:4]))["as_planned"]
        every = [miss for cell in cells.values() for miss in cell[2]]
        out["by_edition"].append({
            "edition": edition, "ends": f"{edition[:4]} to {last}", "near_percent": decimal(rms(every)),
            "near_mean_percent": decimal(sum(every) / len(every)),
            "mean_percent_by_years_ahead": [decimal(sum(near) / len(near)) for _, (_, _, near) in sorted(cells.items())]})
    for editions, last in ((FIT, JUDGE_FROM), (JUDGE, LAST_END)):
        found, _ = counted(world, editions, last)
        due, once, part = on_time(world, editions, last)
        out["on_time"].append({
            "editions": f"{editions[0][:4]} to {editions[-1][:4]}", "to_the_end_of": str(last),
            "due_gw": decimal(due / 1000), "due_gw_each_unit_once": decimal(once / 1000),
            "stopped_by_the_end_of_that_year_percent": decimal(100 * part, 0),
            "overdue_stopped_each_year_percent": decimal(100 * found["overdue"], 0),
            "without_a_plan_stopped_each_year_percent": decimal(100 * found["no_plan"])})
    for last in (LAST_END, LAST_END - 1):
        found = judged(world, told, last)
        for way in WAYS:
            cells = found[way].values()
            every = [miss for cell in cells for miss in cell[2]]
            out["judged"].append({
                "way": way, "ends": f"{FIRST_END} to {last}",
                "unit_error": decimal(sum(c[0] for c in cells) / sum(c[1] for c in cells), 4),
                "near_percent": decimal(rms(every)), "near_mean_percent": decimal(sum(every) / len(every))})
        if last == LAST_END:
            for ahead, (_, _, near) in sorted(found["as_planned"].items()):
                out["by_years_ahead"].append({
                    "years_ahead": str(ahead), "cases": str(len(near)), "near_percent": decimal(rms(near)),
                    "eight_of_ten_percent": [decimal(tenth(near, 1)), decimal(tenth(near, 9))]})
    return out


JUDGE_FROM = 2021


# --- the table

def tenths(mw):
    return str(round(10 * mw))


def announced(world, unit, due):
    """The year in which a unit was to stop by the edition of June 2024, if the newest one has none and it is still
    ahead."""
    year = world.plans[JUDGE[-1]].get(unit, (0, None))[1]
    return str(year) if due is None and year is not None and year > 2025 else None


def table_plants(world):
    """Plants that burned coal in 2025, with their units in the newest edition and the ash they sold."""
    known = {r["plant"]: r for r in rows("plants.csv")}
    sellers = {p["eia_id"]: p for p in ash()}
    units = collections.defaultdict(list)
    for (plant, unit), mw, due in world.coal(NOW):
        key = plant, unit
        units[plant].append((unit, mw, due, 2026 in world.years[NOW][key], announced(world, key, due)))
    for plant, r in known.items():
        if int(r["mmbtu_2025"] or 0) > LITTLE and plant in sellers:
            units.setdefault(plant, [])
    out, quiet = [], silent()
    for plant, mine in sorted(units.items(), key=lambda row: int(row[0])):
        r, sold = known[plant], sellers.get(plant)
        unknown = plant in quiet
        at = world.at.get(plant)
        out.append({
            "eia_id": plant, "name": (sold or r)["name"], "state": (sold or r)["state"],
            "at": haul.on_earth(*at) if at else None, "main_coal": sold["main_coal"] if sold else None,
            "sold": sold["sold"] if sold else None, "made": sold["total"] if sold else None,
            "coal_in_2026": None if unknown else int(r["mmbtu_2026"] or 0) > LITTLE or any(row[3] for row in mine),
            "units": [[unit, tenths(mw), due and str(due), None if unknown else burns, year]
                      for unit, mw, due, burns, year in mine]})
    return out


def sources():
    keys = "of", "url", "sha256", "captured_at"
    out = [{"source_id": f["source"], **{key: f[key] for key in keys}} for f in files()]
    for year, (sha, name) in FORMS.items():
        out.append({"source_id": "EIA-02" if year == 2025 else "EIA-01", "of": str(year),
                    "url": f"https://www.eia.gov/electricity/data/eia923/xls/{name}", "sha256": sha,
                    "captured_at": "2026-11-30T00:50:56.105301Z" if year == 2025 else "2026-11-30T00:50:57.112165Z"})
    return out


def micros(stamp):
    from datetime import datetime, timezone
    whole, _, part = stamp.rstrip("Z").partition(".")
    seconds = int(datetime.fromisoformat(whole).replace(tzinfo=timezone.utc).timestamp())
    return seconds * 1_000_000 + int(part.ljust(6, "0") or 0)


def build():
    world, listed_files = World(), sources()
    last = max(micros(s["captured_at"]) for s in listed_files)
    return {"schema": "fconc.twin.closings.v1", "last_evidence_us": str(last), "credit": CREDIT,
            "sources": listed_files,
            "extracts": {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(EXTRACT.glob("*.csv"))},
            "edition": NOW, "record": record(world), "plants": table_plants(world)}


def encode(table):
    """One line for each plant, source or row of the record."""
    line = lambda value: json.dumps(value, ensure_ascii=False, separators=(",", ":"))
    parts = [f"{line(k)}:" + ("[\n" + ",\n".join(map(line, v)) + "\n]" if k in ("sources", "plants") else line(v))
             for k, v in table.items()]
    return ("{" + ",\n".join(parts) + "}\n").encode()


# --- the answers of `fconc twin closings`, in whole numbers

def half_up(n, d):
    return (2 * n + d) // (2 * d)


def shown(tons):
    """Short tons as thousands with one decimal."""
    n = half_up(tons, 100)
    return f"{n // 10}.{n % 10}"


def short_tons(text):
    """Thousand short tons with one decimal at most, as short tons."""
    before, _, after = text.partition(".")
    return int(before) * 1000 + int((after or "0").ljust(1, "0")) * 100


def end_of(unit, late, wide):
    """(the last year in which a unit counts as burning coal, why), or None if nothing is known to end it. `wide` also
    takes the years that only the edition of June 2024 has."""
    _, _, due, burns, year = unit
    if burns is False:
        # Without a plan to stop by then, a unit that burned none may only be out for repair.
        return 2025, "due" if due is not None and int(due) <= 2025 else "idle"
    if due is not None and int(due) > 2025:
        return int(due) + late, "due"
    return (int(year) + late, "announced") if wide and year is not None else None


def units_of(plant):
    """Its units; a plant without a coal unit in EPA's list counts as one that no plan ends."""
    return plant["units"] or [["", "1", None, plant["coal_in_2026"], None]]


def runs_after(end, late, wide):
    return lambda unit: (last := end_of(unit, late, wide)) is None or last[0] > end


def is_overdue(unit):
    return unit[2] is not None and int(unit[2]) <= 2025 and unit[3] is not False


def is_idle(unit):
    return (end_of(unit, 0, False) or (None, None))[1] == "idle"


def capacity(plant, chosen=lambda unit: True):
    return sum(int(unit[1]) for unit in units_of(plant) if chosen(unit))


def sold_by(plant, chosen):
    """What the chosen units of a plant sold in 2025, shared out by capacity, in short tons."""
    return half_up(short_tons(plant["sold"]) * capacity(plant, chosen), capacity(plant))


def answer(table, counties, args):
    late, reach = int(args.get("late", "0")), int(args.get("within-km", "300"))
    near = next((c for c in counties if c[0] == args.get("near")), None)
    chosen = [(haul.metres(near[3], p["at"]) if near else None, p) for p in table["plants"]
              if near is None or p["at"] and haul.metres(near[3], p["at"]) <= 1000 * reach]
    sellers = [(far, p) for far, p in chosen if p["sold"] is not None and short_tons(p["sold"]) > 0]
    others = [(far, p) for far, p in chosen if p["sold"] is None or short_tons(p["sold"]) == 0]
    sold = sum(short_tons(p["sold"]) for _, p in sellers)
    total = lambda kind, some=sellers: shown(sum(sold_by(p, kind) for _, p in some))
    ends = []
    for end in ENDS:
        row = {"end_of": str(end)}
        for wide, name in ((False, ""), (True, "_if_announced")):
            tons = sum(sold_by(p, runs_after(end, late, wide)) for _, p in sellers)
            row |= {"sold" + name: shown(tons), "percent" + name: str(half_up(100 * tons, sold)) if sold else None,
                    "plants" + name: str(sum(capacity(p, runs_after(end, late, wide)) > 0 for _, p in sellers))}
        ends.append(row)
    by_coal = []
    for coal in sorted({p["main_coal"] for _, p in sellers}):
        mine = [(far, p) for far, p in sellers if p["main_coal"] == coal]
        by_coal.append({"main_coal": coal, "sold_2025": total(lambda unit: True, mine),
                        "left_2030": total(runs_after(ENDS[-1], late, False), mine),
                        "left_2030_if_announced": total(runs_after(ENDS[-1], late, True), mine)})
    plants = []
    for far, p in sorted(sellers, key=lambda row: (row[0] or 0, int(row[1]["eia_id"]))):
        stops = collections.Counter()
        for unit in units_of(p):
            if (last := end_of(unit, late, True)) is not None:
                stops[last] += int(unit[1])
        if near is None and not capacity(p, is_overdue) and not any(year <= ENDS[-1] for year, _ in stops):
            continue
        percent = lambda part: str(half_up(100 * part, capacity(p)))
        plants.append({
            "eia_id": p["eia_id"], "name": p["name"], "state": p["state"],
            "km": None if far is None else str(half_up(far, 1000)), "main_coal": p["main_coal"],
            "sold_2025": p["sold"], "made_2025": p["made"],
            "left_2030": shown(sold_by(p, runs_after(ENDS[-1], late, False))),
            "left_2030_if_announced": shown(sold_by(p, runs_after(ENDS[-1], late, True))),
            "stops": [[str(year), percent(part), why] for (year, why), part in sorted(stops.items())],
            "overdue_percent": percent(capacity(p, is_overdue)), "coal_in_epa_list": bool(p["units"])})
    names = [{"eia_id": p["eia_id"], "name": p["name"], "state": p["state"], "km": str(half_up(far or 0, 1000)),
              "made_2025": p["made"], "sold_2025": p["sold"]}
             for far, p in sorted(others, key=lambda row: (row[0] or 0, int(row[1]["eia_id"])))]
    return {"near": near and {"code": near[0], "state": near[1], "name": near[2]},
            "within_km": str(reach) if near else None, "late_years": str(late), "sellers": str(len(sellers)),
            "sold_2025": shown(sold), "left": ends, "overdue_sold_2025": total(is_overdue),
            "idle_sold_2025": total(is_idle), "by_coal": by_coal, "plants": plants,
            "others": str(len(others)), "others_made_2025": shown(sum(short_tons(p["made"] or "0") for _, p in others)),
            "other_plants": names if near else None}


def county_places():
    """[code, state, name, metres from the earth's centre] of each county of the 48 joined states."""
    codes = json.loads((TWIN / "route.json").read_text(encoding="utf-8"))["counties"]
    places = json.loads((TWIN / "haul.json").read_text(encoding="utf-8"))["places"]
    if [c[1:3] for c in codes] != [p[:2] for p in places]:
        raise Refusal("route.json and haul.json do not list the same counties in the same order")
    return [(c[0], c[1], c[2], p[3:6]) for c, p in zip(codes, places)]


def answers(table):
    counties = county_places()
    found = [{"args": [w for name, value in args.items() for w in (f"--{name}", value)],
              "data": answer(table, counties, args)} for args in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    action = parser.add_mutually_exclusive_group(required=True)
    for name in ("check", "write", "extract"):
        action.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.extract:
        extract()
        return 0
    table = build()
    data, asked = encode(table), answers(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(asked)
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != asked:
        print(f"{TABLE} or {ANSWERS.name} is not what the extracts give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['plants'])} coal plants, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
