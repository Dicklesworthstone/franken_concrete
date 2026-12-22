#!/usr/bin/env python3
"""Build the table of US cement terminals from archived public files (plan §44.17, BD-107).

    python3 -I tools/twin/terminal_table.py --check      rebuild from the files in this repository and compare
    python3 -I tools/twin/terminal_table.py --write      rebuild and write archive/twin/terminals.json
    python3 -I tools/twin/terminal_table.py --extract    copy the source lines again; needs the object store

A terminal takes cement in by ship, barge, rail or truck, stores it and loads it out. No public file lists them all.
This table reads two that may be republished:

- EPA's Facility Registry (EPA-01) numbers every site that holds a permit or reports to one of EPA's or a state's
  programs. A site is a candidate when one name in the registry has both a cement maker's name or the word "cement"
  and a word such as "terminal" or "distribution". `left_out` holds every candidate that is not in the table, with
  the reason.
- Tennessee's list of approved cement sources (DOT-TN) has a street address for each. A source on it that is no plant
  in plants.json is a place that supplies cement and does not make it.

One place, one row. Two records are one terminal when they give the same street address in one state, or lie within
500 m of each other under one company's names. Rivals stand side by side in a port, so nearness alone joins nothing.
`SAME` holds the pairs that neither rule can see, each with its reason.

Every row cites the line it comes from. `status` is `closed` when the newest record that says so says the site is
shut, and `reported` otherwise; `last_reported` is the newest date any program gives, so an old date is a reason for
doubt, and `none` means that no program dates its record. A position is EPA's, with EPA's word for how it was found,
and is withheld when it lies more than 40 km from the middle of EPA's other sites in the same town.

What is not here: terminals with no permit or under a name that does not say so, tonnage, capacity and which plant
supplies which terminal. So every state is `Incomplete`, with null and not 0 where nothing was found, and `states`
says for each what its own list would add and why that list is not used.
"""

import argparse
import collections
import csv
import datetime
import hashlib
import json
import multiprocessing
from pathlib import Path
import re
import statistics
import sys
import tomllib
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import plant_table as plants  # noqa: E402  (python3 -I leaves this folder out of the path)

ROOT = plants.ROOT
TABLE = ROOT / "archive/twin/terminals.json"
EXTRACT = ROOT / "archive/twin/extract-terminals"
STATE_LISTS = ROOT / "archive/twin/state_lists.json"
REGISTRY = ROOT / "registries/sources.toml"
Refusal = plants.Refusal

FACILITY = "NATIONAL_FACILITY_FILE.CSV"
PROGRAM = "NATIONAL_PROGRAM_FILE.CSV"
INTEREST = "NATIONAL_ENVIRONMENTAL_INTEREST_FILE.CSV"
SAME_PLACE_M = 500
AT_THE_PLANT_M = 1_500
FAR_FROM_TOWN_M = 40_000

MAKER = (
    r"\b(?:CEMENT|CEMEX|BUZZI|LEHIGH (?:PORTLAND|HANSON|NORTHEAST|NORTHWEST|SOUTHWEST|WHITE)|TEXAS LEHIGH|HOLCIM|HOLNAM"
    r"|LAFARGE|AMRIZE|ESSROC|ASH ?GROVE|HEIDELBERG|ARGOS|CAL ?PORTLAND|KOSMOS|MCINNIS|GCC|TXI|TITAN AMERICA|TARMAC)\b"
)
SITE = r"\b(?:TERM|TERMINALS?|DIST|DISTRIBUTION|DISTRIBUTING|DISTRIBUTORS|TRANS ?LOAD(?:ING)?|TRANSFER|IMPORT)\b"


def names_a_site(name):
    """Whether one name holds both a cement maker (or "cement") and a word for a place that hands goods on."""
    text = plants.words(name)
    return bool(re.search(MAKER, text) and re.search(SITE, text))


def candidates(member, id_column, name_column):
    """The registry ids that some name in this file makes a candidate."""
    quick = re.compile(SITE.encode()), re.compile(rb"CEMENT|CEMEX|BUZZI|LEHIGH|HOL[CN]|LAFARGE|AMRIZE|ESSROC|GROVE|"
                                                 rb"HEIDELBERG|ARGOS|PORTLAND|KOSMOS|MCINNIS|GCC|TXI|TITAN|TARMAC")
    found = set()
    with zipfile.ZipFile(plants.SITES_ZIP) as z, z.open(member) as f:
        for line in f:
            upper = line.upper()
            if quick[1].search(upper) and quick[0].search(upper):
                row = next(csv.reader([line.decode("latin-1")]))
                if len(row) > name_column and row[id_column] and names_a_site(row[name_column]):
                    found.add(row[id_column])
    return found


def sites_and_towns(ids):
    """(header, the facility lines of `ids`, the middle of every town they lie in as (state, town) -> (n, lat, lon))."""
    wanted, places, towns = {i.encode() for i in ids}, [], collections.defaultdict(list)
    with zipfile.ZipFile(plants.SITES_ZIP) as z, z.open(FACILITY) as f:
        header = f.readline()
        columns = next(csv.reader([header.decode()]))
        state, town, lat, lon = map(columns.index, ("STATE_CODE", "CITY_NAME", "LATITUDE83", "LONGITUDE83"))
        for n, line in enumerate(f, 2):
            parts = line.split(b'","')
            if len(parts) > lon:
                if parts[1] in wanted:
                    places.append((n, line))
                if parts[lat] and parts[lon]:
                    towns[parts[state], parts[town]].append((float(parts[lat]), float(parts[lon])))
    kept = {tuple(line.split(b'","')[i] for i in (state, town)) for _, line in places}
    middle = {
        tuple(x.decode("latin-1") for x in key): (len(at), *(statistics.median(p[i] for p in at) for i in (0, 1)))
        for key, at in towns.items() if key in kept and key[1]
    }
    return header, places, middle


def extract():
    """Copy the lines this table needs out of EPA's archive, unchanged, each behind its line number.

    One kind of line is left out: a program record whose name holds "C/O" and a person. The towns file is worked out,
    not copied.
    """
    with multiprocessing.get_context("spawn").Pool(3) as pool:
        digest = pool.apply_async(plants.sha256, (plants.SITES_ZIP,))
        named = pool.starmap_async(candidates, [(FACILITY, 1, 2), (PROGRAM, 2, 3)])
        if digest.get() != plants.SITES:
            raise Refusal(f"{plants.SITES_ZIP} is not the archived file")
        ids = set().union(*named.get())
        quoted = {f'"{i}"'.encode() for i in ids}
        sites = pool.apply_async(sites_and_towns, (ids,))
        programs, interests = pool.starmap(plants.scan, [
            (plants.SITES_ZIP, PROGRAM, b",", 2, quoted),
            (plants.SITES_ZIP, INTEREST, b",", 0, quoted),
        ])
        header, places, middle = sites.get()
    personal = [x for x in programs[1] if b"C/O" in x[1].split(b",", 4)[3]]
    for name, head, lines in (
        ("frs_terminal_facility.csv", header, places),
        ("frs_terminal_program.csv", programs[0], [x for x in programs[1] if x not in personal]),
        ("frs_terminal_interest.csv", interests[0], interests[1]),
    ):
        text = head.decode("latin-1") + "".join(f"{n}\t{line.decode('latin-1')}" for n, line in lines)
        (EXTRACT / name).write_text(text, encoding="utf-8", newline="")
        print(f"{name}: {len(lines)} lines")
    text = "STATE_CODE,CITY_NAME,SITES,LATITUDE83,LONGITUDE83\n" + "".join(
        f'"{s}","{t}",{n},{lat:.5f},{lon:.5f}\n' for (s, t), (n, lat, lon) in sorted(middle.items()))
    (EXTRACT / "frs_terminal_towns.csv").write_text(text, encoding="utf-8", newline="")
    print(f"frs_terminal_towns.csv: {len(middle)} towns; {len(personal)} program lines with a person's name left out")


# A name with one of these words is about something other than a cement terminal.
OTHER = (
    (r"\bASPHALT\b", "asphalt cement, which is bitumen"),
    (r"\bFLY ?ASH\b", "fly ash"),
    (r"\bCOAL\b", "coal"),
    (r"^(?!.* CEMENT (?:IMPORT )?TERM).*\b(?:SAND|AGGREGATE|AGG|QUARRY)\b", "sand or aggregate"),
    (r"\b(?:SCH|SCHOOL|WATER|SEWER|GAS|COMPRESSOR|CMPSR|BOOSTER|UNIVERSITY|TUNNEL|WTR)\b", "not a cement business"),
    (r"\bCONCRETE PLANT\b", "a concrete plant"),
)
# Words of a permit for work at a terminal; a plainer name is shown when there is one.
WORKS = r"\b(?:PROJECT|DEMOLITION|PROTECTION|EXPANSION|DREDGE|LAYDOWN)\b"
SHUT = ("PERMANENTLY CLOSED", "PERMANENTLY SHUTDOWN")
LIVE = ("OPERATING", "ACTIVE", "EFFECTIVE", "ADMIN CONTINUED", "OPEN", "TEMPORARILY SHUTDOWN")
SHORT = {
    "STREET": "ST", "AVENUE": "AVE", "ROAD": "RD", "DRIVE": "DR", "BOULEVARD": "BLVD", "HIGHWAY": "HWY",
    "LANE": "LN", "PARKWAY": "PKWY", "NORTH": "N", "SOUTH": "S", "EAST": "E", "WEST": "W", "FIRST": "1ST", "NO": "",
}
# Registry ids that are one terminal though neither rule joins them: (one id, the other, why).
SAME = (
    ("110049664252", "110061326514", "both are Ash Grove's Denton terminal; one record gives no town"),
    ("110055125724", "110070543631", "both are Hawaiian Cement's Kawaihae terminal; one record gives no place"),
    ("110039613807", "110071871442", "958 DE AVE is 958 DELAWARE AVE cut short"),
    ("110070055532", "110071868902", "both are the McInnis terminal at 50 Oak Point Avenue"),
    ("110071314777", "110046348127", "both are the Elida cement transfer terminal"),
    ("110018908351", "110001446659", "both are Lafarge's Red Rock terminal at 1363 Red Rock Road"),
    ("110018908547", "110001500297", "601 and 610 South Hoover Road, 80 m apart, held in turn by one line of owners"),
    ("110009878711", "110042710723", "4200 and 4201 Cement City Road, both Lafarge's Kansas City terminal"),
    ("110007072657", "110022850618", "both are Lafarge's terminal in Iola; their points are 2.4 km apart"),
    ("110032811161", "110024397437", "both are GCI's cement import terminal on Pendola Point Road, 1 km apart"),
    ("110033651607", "110012314548", "one spot on Sixth Street under one name, with and without the owner's"),
)
# Registry ids that the rules would keep and a reading of the record does not.
NO_CEMENT = "the name does not say cement, and this company also ships sand and stone"
DEALER = "a dealer's company name; nothing says that it takes in bulk cement"
NOT_A_TERMINAL = {
    "110071448858": "named for South Heidelberg Township; nothing says cement",
    "110032490819": "Cement-Lock is a process that treats harbour sediment",
    "110006289890": DEALER,
    "110044999311": DEALER,
    "110071346563": NO_CEMENT,
    "110071664984": NO_CEMENT,
    "110018913951": "EPA files Bayonne, New Jersey under New Hampshire and gives a post-office box",
    "110000601377": "the record is a power station's; a cement terminal's name is among its names by mistake",
}
# Terminals that a permit in the file says were taken down.
DEMOLISHED = {"110001867524": "a 2023 permit is for the terminal's demolition"}


def day(text):
    """EPA's 08-DEC-26 as 2026-12-08; None when the field is empty."""
    if not text:
        return None
    when = datetime.datetime.strptime(text, "%d-%b-%y").date()
    return (when if when.year <= 2026 else when.replace(year=when.year - 100)).isoformat()


def tidy(name):
    """A name with the dash that EPA's export lost put back."""
    return name.replace("\u00ef\u00bf\u00bd", "-")


def street(address):
    """The parts of a street address without regard to order or spelling; empty when it has no house number."""
    parts = [SHORT.get(w, w) for w in plants.words(address).split()]
    return frozenset(filter(None, parts)) if re.match(r"\s*\d", address) and len(parts) > 1 else frozenset()


def companies(names):
    """The controlling companies whose names, old or new, stand in these names."""
    text = [plants.words(n) for n in names]
    return {c for c, own in plants.COMPANIES.items() if any(f" {o} " in t for o in own for t in text)}


class Site:
    """One registry id: what EPA's three files say about it."""

    def __init__(self, number, row):
        self.id, self.row, self.rows = row["REGISTRY_ID"], row, {"facility": number}
        self.names = {row["PRIMARY_NAME"]: (None, "registry", number)}
        self.statuses, self.last = [], None

    def name(self, number, row):
        when = day(row["LAST_REPORTED_DATE"])
        known = self.names.get(row["PRIMARY_NAME"])
        if known is None or known[1] == "registry" or (when or "") > (known[0] or ""):
            self.names[row["PRIMARY_NAME"]] = (when, f"{row['PGM_SYS_ACRNM']}:{row['PGM_SYS_ID']}", number)

    def interest(self, number, row):
        when = day(row["LAST_REPORTED_DATE"])
        self.last = max(filter(None, (self.last, when)), default=None)
        if row["ACTIVE_STATUS"] in SHUT + LIVE:
            self.statuses.append((when or "", row["ACTIVE_STATUS"] in SHUT, row["PGM_SYS_ACRNM"], number))

    def terminal_names(self):
        return [n for n in self.names if names_a_site(n)]


def epa_sites(folder):
    sites = {r["REGISTRY_ID"]: Site(n, r) for n, r in plants.read_rows(folder / "frs_terminal_facility.csv", ",")}
    for n, r in plants.read_rows(folder / "frs_terminal_program.csv", ","):
        if r["REGISTRY_ID"] in sites:
            sites[r["REGISTRY_ID"]].name(n, r)
    for n, r in plants.read_rows(folder / "frs_terminal_interest.csv", ","):
        if r["REGISTRY_ID"] in sites:
            sites[r["REGISTRY_ID"]].interest(n, r)
    return sites


def towns(folder):
    with open(folder / "frs_terminal_towns.csv", encoding="utf-8", newline="") as f:
        return {
            (r["STATE_CODE"], r["CITY_NAME"]): (int(r["SITES"]), float(r["LATITUDE83"]), float(r["LONGITUDE83"]))
            for r in csv.DictReader(f)
        }


def metres(a, b):
    return plants.geodesic_m(a, b)


def point(site, middle):
    """(EPA's position or None, why there is none)."""
    row = site.row
    if not row["LATITUDE83"] or not row["LONGITUDE83"]:
        return None, "EPA gives no position"
    at = plants.position(row["LATITUDE83"], row["LONGITUDE83"], site.id)
    town = middle.get((row["STATE_CODE"], row["CITY_NAME"]))
    if not row["CITY_NAME"]:
        return None, "EPA gives a point and no town to check it against"
    if town and town[0] >= 5 and metres(at, town[1:]) > FAR_FROM_TOWN_M:
        return None, f"EPA's point lies {metres(at, town[1:]) / 1000:.0f} km from its other sites in this town"
    return at, None


def why_not(site, at, mills):
    """The reason this candidate is no terminal, or None."""
    row, names = site.row, site.terminal_names()
    if site.id in NOT_A_TERMINAL:
        return NOT_A_TERMINAL[site.id]
    if row["STATE_CODE"] not in STATES:
        return f"{row['STATE_NAME'].title() or 'no state'}: outside the fifty states and Puerto Rico"
    if not names:
        return "called a terminal only in a letter's address, which names a person and is not copied here"
    clean = [n for n in names if not any(re.search(p, plants.words(n)) for p, _ in OTHER)]
    if not clean:
        return next(why for n in names for p, why in OTHER if re.search(p, plants.words(n)))
    if at:
        for mill in mills:
            away = metres(at, (float(mill["latitude"]), float(mill["longitude"])))
            ours = companies(site.names) & companies([mill["operator"], mill["name"], mill["controller"]])
            if away <= AT_THE_PLANT_M and (ours or plants.words(mill["name"]) in map(plants.words, site.names)):
                return f"at the plant {mill['msha_id']}, {mill['name']}"
    return None


STATES = tuple("AL AK AZ AR CA CO CT DE FL GA HI ID IL IN IA KS KY LA ME MD MA MI MN MS MO MT NE NV NH NJ NM NY NC ND "
               "OH OK OR PA RI SC SD TN TX UT VT VA WA WV WI WY PR".split())


def one_place(a, b, at):
    """Why two registry records are one terminal, or None."""
    for one, other, why in SAME:
        if {one, other} == {a.id, b.id}:
            return why
    if a.row["STATE_CODE"] != b.row["STATE_CODE"]:
        return None
    away = metres(at[a.id], at[b.id]) if at[a.id] and at[b.id] else None
    own = bool(companies(a.names) & companies(b.names))
    here, there = street(a.row["LOCATION_ADDRESS"]), street(b.row["LOCATION_ADDRESS"])
    if here and here == there:
        if a.row["CITY_NAME"] == b.row["CITY_NAME"] or own or (away is not None and away <= SAME_PLACE_M):
            return "the same street address"
    if own and away is not None and away <= SAME_PLACE_M:
        return f"one company, {away:.0f} m apart"
    return None


def grouped(sites, at):
    """The sites in lists of one terminal each, joined through any chain of `one_place`."""
    left, out, why = sorted(sites, key=lambda s: s.id), [], {}
    while left:
        group, left = [left[0]], left[1:]
        for one in group:
            for other in list(left):
                reason = one_place(one, other, at)
                if reason:
                    why[other.id] = reason
                    group.append(other)
                    left.remove(other)
        out.append(group)
    return out, why


def terminal(group, at, joined):
    """The table's row for one terminal: the newest record speaks first."""
    group = sorted(group, key=lambda s: (s.last or "", s.id), reverse=True)
    first = next((s for s in group if street(s.row["LOCATION_ADDRESS"])), group[0])
    placed = next((s for s in [first, *group] if at[s.id]), None)
    marks = [m for s in group for m in s.statuses]
    shut = max((m for m in marks if m[1]), default=None)
    live = max((m for m in marks if not m[1]), default=None)
    closed = shut is not None and (live is None or shut[0] >= live[0])
    names = {}
    for s in group:
        for name, (when, whose, number) in s.names.items():
            if name not in names or (when or "") > (names[name][0] or ""):
                names[name] = (when, whose, number)
    says = [n for n in names if names_a_site(n) and not any(re.search(p, plants.words(n)) for p, _ in OTHER)]
    name = max(says, key=lambda n: (not re.search(WORKS, plants.words(n)), names[n][0] or "", n))
    torn = next((DEMOLISHED[s.id] for s in group if s.id in DEMOLISHED), None)
    return {
        "id": "EPA-01:" + min(s.id for s in group),
        "name": tidy(name),
        "state": first.row["STATE_CODE"],
        "town": first.row["CITY_NAME"],
        "address": first.row["LOCATION_ADDRESS"],
        "latitude": placed.row["LATITUDE83"] if placed else None,
        "longitude": placed.row["LONGITUDE83"] if placed else None,
        "position": f"EPA: {placed.row['COLLECT_DESC'] or 'method not stated'}" if placed else None,
        "status": "closed" if closed or torn else "reported",
        "status_from": torn or (f"{shut[2]} row {shut[3]}, {shut[0] or 'undated'}" if closed else None),
        "last_reported": max(filter(None, (s.last for s in group)), default=None),
        "names": [
            {"name": tidy(n), "last_reported": when, "record": whose}
            for n, (when, whose, _) in sorted(names.items(), key=lambda x: (x[1][0] or "", x[0]), reverse=True)
        ],
        "sources": [
            {"list": "EPA-01", "entry": s.id, "row": str(s.rows["facility"]), "joined": joined.get(s.id)}
            for s in sorted(group, key=lambda s: s.id)
        ],
    }


# Plants that Tennessee calls by another town than MSHA does, or by a misspelt company.
TDOT_PLANTS = {
    "59900273": "1100786",  # Grand Chain: Joppa
    "59900278": "4100071",  # "Quickrete", Midlothian
    "59900436": "3300161",  # Xenia: Fairborn
    "59900280": "4400068",  # Troutville: Cloverdale
}


def tennessee(folder, mills, rows):
    """Join Tennessee's active cement sources to the rows, or add them; return the ones that are plants."""
    made = []
    for place, feature in enumerate(json.loads((folder / "tdot_cement_sources.json").read_text())["features"]):
        entry = feature["attributes"]
        if entry["PLANT_TYPE_CODE"] != "CMNT" or entry["STATUS"] != "Active":
            continue
        name, state, town = entry["PRODUCER_SUPPLIER_NAME"], entry["STATE"], plants.words(entry["CITY"])
        source = {"list": "DOT-TN", "entry": entry["PRODUCER_SUPPLIER_CODE"], "row": str(place), "joined": None}
        own = companies([name])
        near = [m for m in mills if m["state"] == state and (
            town in plants.words(m["nearest_town"]) or town in plants.words(m["name"]))]
        mill = TDOT_PLANTS.get(entry["PRODUCER_SUPPLIER_CODE"])
        fits = [m["msha_id"] for m in near if own & companies([m["operator"], m["name"], m["controller"]])
                or len(near) == 1]
        if mill or fits:
            if not mill and len(fits) != 1:
                raise Refusal(f"Tennessee's {name!r} fits the plants {fits}")
            source.pop("joined")
            made.append({"name": name, "state": state, "reason": f"the plant {mill or fits[0]}", "source": source})
            continue
        same = [r for r in rows if r["state"] == state and (
            street(r["address"]) == street(entry["STREET"]) != frozenset()
            or plants.words(r["town"]) == town and own & companies([n["name"] for n in r["names"]])
            and not (street(r["address"]) and street(entry["STREET"])))]
        if len(same) > 1:
            raise Refusal(f"Tennessee's {name!r} fits {len(same)} terminals: {[r['id'] for r in same]}")
        if same:
            source["joined"] = "the same company and town or street address"
            same[0]["sources"].append(source)
            same[0]["names"].append({"name": name, "last_reported": None, "record": "DOT-TN"})
            continue
        rows.append({
            "id": f"DOT-TN:{entry['PRODUCER_SUPPLIER_CODE']}", "name": name, "state": state,
            "town": entry["CITY"].upper(), "address": entry["STREET"].upper(), "latitude": None, "longitude": None,
            "position": "Tennessee's list gives no position", "status": "reported", "status_from": None,
            "last_reported": TDOT_READ[:10],
            "names": [{"name": name, "last_reported": TDOT_READ[:10], "record": "DOT-TN"}], "sources": [source],
        })
    return made


TDOT = "23ebab6149e713619cccc874ffc22e9a9f5e2a0eb7c6ad0e6b9b67b4091d864d"
TDOT_READ = "2026-12-22T20:57:43Z"
SOURCES = {
    "EPA-01": plants.source(plants.SITES, "national_combined.zip", f"{FACILITY}, {PROGRAM} and {INTEREST}",
                            "2026-12-22T16:52:06.761649Z",
                            "https://ordsext.epa.gov/FLA/www3/state_files/national_combined.zip"),
    "DOT-TN": plants.source(TDOT, "tdot_cement_sources.json", "features counted from 0", TDOT_READ,
                            "https://spatial.tdot.tn.gov/arcgis/rest/services/Materials_and_Tests/"
                            "Material_Producer_Plants/MapServer/0"),
}
CREDIT = ("Tennessee Department of Transportation, https://www.tn.gov/tdot.html, for the entries marked DOT-TN; "
          "U.S. Environmental Protection Agency, Facility Registry Service, for the rest. Neither endorses this table.")


def publishable(registry):
    """Refuse unless the registered terms of every source let its rows be shown in a derived table."""
    rows = {r["source_id"]: r for r in tomllib.loads(registry)["source"]}
    for name in SOURCES:
        for right in ("publish_produced_work", "redistribute_derived_database"):
            if not rows.get(name, {}).get(right, "").startswith("Granted"):
                raise Refusal(f"{REGISTRY.name}: {name} has no {right}")


def build(folder=EXTRACT):
    publishable(REGISTRY.read_text())
    mills = json.loads(plants.TABLE.read_text())["plants"]
    sites, middle = epa_sites(folder), towns(folder)
    if hashlib.sha256((folder / "tdot_cement_sources.json").read_bytes()).hexdigest() != TDOT:
        raise Refusal("tdot_cement_sources.json is not the file that was read")
    at, doubt, kept, left_out = {}, {}, [], []
    for i, site in sorted(sites.items()):
        at[i], doubt[i] = point(site, middle) if site.row["STATE_CODE"] in STATES else (None, None)
        why = why_not(site, at[i], mills)
        if why:
            left_out.append({
                "name": tidy((site.terminal_names() or list(site.names))[0]), "state": site.row["STATE_CODE"],
                "reason": why, "source": {"list": "EPA-01", "entry": i, "row": str(site.rows["facility"])}})
        else:
            kept.append(site)
    rows, (groups, joined) = [], grouped(kept, at)
    for group in groups:
        row = terminal(group, at, joined)
        if not row["position"]:
            row["position"] = next(filter(None, (doubt[s.id] for s in group)), None)
        rows.append(row)
    left_out += tennessee(folder, mills, rows)
    rows.sort(key=lambda r: (r["state"], r["town"], r["name"], r["id"]))
    lists = json.loads(STATE_LISTS.read_text())
    if [s["state"] for s in lists["states"]] != sorted(STATES):
        raise Refusal(f"{STATE_LISTS.name} does not name each state once, in order")
    count = collections.Counter((r["state"], r["status"]) for r in rows)
    found = {r["state"] for r in rows}
    return {
        "schema": "fconc.twin.terminals.v1",
        "last_evidence_us": plants.micros(max(s["captured_at"] for s in SOURCES.values())),
        "credit": CREDIT,
        "sources": SOURCES,
        "extracts": {
            name: hashlib.sha256((folder / name).read_bytes()).hexdigest()
            for name in ("frs_terminal_facility.csv", "frs_terminal_interest.csv", "frs_terminal_program.csv",
                         "frs_terminal_towns.csv", "tdot_cement_sources.json")
        },
        "states": [
            {"state": s["state"], "coverage": "Incomplete",
             "found": {k: str(count[s["state"], k]) for k in ("reported", "closed")} if s["state"] in found else None,
             "own_list": {k: v for k, v in s.items() if k != "state"}}
            for s in lists["states"]
        ],
        "terminals": rows,
        "left_out": left_out,
    }


def encode(table):
    """One line per state, terminal and left-out candidate, so a change to one is one line of the diff."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    def lines(rows):
        return "[\n" + ",\n".join(map(line, rows)) + "\n]"

    long = "states", "terminals", "left_out"
    return ("{" + ",\n".join(f"{line(k)}:{lines(v) if k in long else line(v)}" for k, v in table.items()) + "}\n"
            ).encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    for name in ("check", "write", "extract"):
        action.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.extract:
        extract()
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
    elif not TABLE.exists() or TABLE.read_bytes() != data:
        print(f"{TABLE} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['terminals'])} terminals, "
          f"{sum(r['status'] == 'closed' for r in table['terminals'])} of them closed, in "
          f"{len({r['state'] for r in table['terminals']})} states and territories; "
          f"{len(table['left_out'])} candidates left out; sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as e:
        print(f"refused: {e}", file=sys.stderr)
        sys.exit(3)
