#!/usr/bin/env python3
"""Build archive/twin/readymix.json: where concrete is mixed, from EPA's permit records (plan §44.27, BD-114).

    python3 -I tools/twin/readymix_table.py --check | --write
    python3 -I tools/twin/readymix_table.py --extract      copy what it needs out of EPA's file; takes some minutes

Nobody publishes a list of US ready-mix plants. The Census Bureau counts them and names none. But a plant needs permits
for its dust and its wash water, and EPA's Facility Registry holds the permit records of the states and of EPA itself.

A site is in this table if one of its records has the industry code of ready-mix concrete (NAICS 327320 or SIC 3273)
and that same record shows a sign of life (`LIVE`): an air permit in operation, a water permit in force, an entry as
operating in the emissions inventory, or as active in the toxics register. The code is what the plant or its state
wrote down, so some places make blocks, precast pieces or sidewalks instead.

EPA often has one plant several times. Sites within 100 m of each other or with the same address are one place here.

- The county is the one that EPA's census block gives, if that lies in the site's state; else the county stated.
- A position whose census block lies in another state is left out, and so is that of a place whose own records are
  more than 10 km apart. The place stays.
- A place is `portable` if every one of its sites is: by EPA's word, or by county code 777, which the states' permit
  numbers use for plants that move. It mixes somewhere else now and then.

`checks` gives the length of the list, which is no count of the country's plants, and asks how good it is, with two
sources it was not made from:
- `census`: ready-mix establishments with payroll, 2023 (CEN-02, CEN-03). One establishment can run several plants, so
  the counts need not agree; a state far below its count is a state whose permits EPA does not have.
- `osha`: the ready-mix plants that sent their injury records for 2024 to OSHA (OSHA-02), mostly those with 20 workers
  or more. They were at work then. `found` counts those with the house number, street and ZIP code of a place here. An
  address written differently is missed, so the true share is higher. Two reports from one address count once.
- `signs`: how often a site stands at one of OSHA's plants, by what its records say. This is what the rule rests on.
"""

import argparse
from collections import Counter, defaultdict
import csv
import gzip
import hashlib
import importlib.util
import io
import json
import multiprocessing
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("haul_table", HERE / "haul_table.py")
ht = importlib.util.module_from_spec(spec)
sys.modules["haul_table"] = ht
spec.loader.exec_module(ht)
pt, ROOT, Refusal = ht.pt, ht.ROOT, ht.Refusal

TABLE = ROOT / "archive/twin/readymix.json"
EXTRACT = ROOT / "archive/twin/extract-readymix/sites.jsonl.gz"
EXTRACT_SHA = "60c252d8e76c1013c03c509f1132f8ae8911abf339b754004cbdf6dd590529e4"
OSHA_SHA = "3e83e9fb1ce4bf3d4aafb70ce13ae000b982399f3a8860275664a3fe32f7d075"
OSHA = ROOT / "planning/research/R6_samples/OSHA-ITA/ita_300a_cy2024_naics327320.csv"
MEMBERS = "NATIONAL_FACILITY, _NAICS, _SIC and _ENVIRONMENTAL_INTEREST_FILE.CSV"
SOURCES = {
    "EPA-01": {**pt.SOURCES["EPA-01"], "member": MEMBERS},
    "CEN-02": ht.SOURCES["CEN-02"], "CEN-03": ht.SOURCES["CEN-03"],
    # Rows copied from OSHA's file; no capture time was recorded. The first commit that holds them is of 2026-11-29.
    "OSHA-02": pt.source(OSHA_SHA, OSHA.name, "NAICS 327320, reports for 2024", None,
                         "https://www.osha.gov/Establishment-Specific-Injury-and-Illness-Data"),
}
LAST_EVIDENCE_US = "1797958326761649"
CREDIT = ("U.S. EPA, Facility Registry Service, December 8, 2026; U.S. Census Bureau, County Business Patterns 2023; "
          "Occupational Safety and Health Administration, Injury Tracking Application 2024")
CODES = {"NATIONAL_NAICS_FILE.CSV": ht.READY_MIX, "NATIONAL_SIC_FILE.CSV": "3273"}
LIVE = {  # {(program, status): what the sign is called here}
    ("AIR", "OPERATING"): "air", ("NPDES", "EFFECTIVE"): "water", ("NPDES", "ADMIN CONTINUED"): "water",
    ("EIS", "OPERATING"): "emissions", ("TRIS", "ACTIVE"): "toxics",
}
SHUT = {("AIR", "PERMANENTLY CLOSED"), ("EIS", "PERMANENTLY SHUTDOWN")}
FIELDS = ["REGISTRY_ID", "PRIMARY_NAME", "LOCATION_ADDRESS", "CITY_NAME", "COUNTY_NAME", "STATE_CODE", "POSTAL_CODE",
          "FIPS_CODE", "CENSUS_BLOCK_CODE", "LATITUDE83", "LONGITUDE83", "SITE_TYPE_NAME"]
COLUMNS = ["state", "county", "city", "name", "address", "zip", "latitude", "longitude", "portable", "signs",
           "epa_ids"]
NEAR_M, FAR_M = 100, 10_000
# Words of an address that people write in several ways, or leave out.
LOOSE = set("N S E W NE NW SE SW NORTH SOUTH EAST WEST HIGHWAY HWY ROAD RD STATE COUNTY U US OLD THE ROUTE RT SR CR "
            "FM".split())


def cells(line, head=()):
    """The fields of one of EPA's lines. Every field is in quotes, and some names hold a stray quote.

    EPA's program broke off in one of these lines and wrote the reason into it. What it lost is empty here.
    """
    found = line.decode().rstrip("\r\n")[1:-1].split('","')
    if len(found) < len(head) and "Invalid UTF-8 start byte" in found[-1]:
        found = found[:-1] + [""] * (len(head) - len(found) + 1)
    return found


def lines_of(member, column, wanted):
    """pt.scan over one of the files in EPA's archive."""
    return pt.scan(pt.SITES_ZIP, member, b",", column, wanted)


def extracted():
    """Of EPA's file, one line for each site with a ready-mix code: where it is, and the records that have the code."""
    if not pt.SITES_ZIP.exists():
        raise Refusal(f"FCONC-REF-272: {pt.SITES_ZIP} is not in the object store (tools/week1/objects.py)")
    if pt.sha256(pt.SITES_ZIP) != pt.SITES:
        raise Refusal(f"{pt.SITES_ZIP} is not the archived file")
    with multiprocessing.get_context("spawn").Pool(2) as pool:
        coded = defaultdict(set)
        jobs = [(member, 4, {f'"{code}"'.encode()}) for member, code in CODES.items()]
        for _, lines in pool.starmap(lines_of, jobs, chunksize=1):
            for _, line in lines:
                site, program, number = cells(line)[:3]
                coded[site].add((program, number))
        ids = {f'"{site}"'.encode() for site in coded}
        (head, sites), (columns, interests) = pool.starmap(lines_of, [
            ("NATIONAL_FACILITY_FILE.CSV", 1, ids),
            ("NATIONAL_ENVIRONMENTAL_INTEREST_FILE.CSV", 0, ids)], chunksize=1)
    records, columns = defaultdict(set), cells(columns)
    for _, line in interests:
        row = dict(zip(columns, cells(line, columns), strict=True))
        if (row["PGM_SYS_ACRNM"], row["PGM_SYS_ID"]) in coded[row["REGISTRY_ID"]]:
            records[row["REGISTRY_ID"]].add(
                (row["PGM_SYS_ACRNM"], row["PGM_SYS_ID"], row["INTEREST_TYPE"], row["ACTIVE_STATUS"]))
    head, kept = cells(head), []
    for _, line in sites:
        row = dict(zip(head, cells(line, head), strict=True))
        kept.append([row[name] for name in FIELDS] + [sorted(records[row["REGISTRY_ID"]])])
    if len(kept) != len(coded):
        raise Refusal(f"{len(coded)} sites have the code and {len(kept)} are in the facility file")
    return "".join(json.dumps(row, separators=(",", ":")) + "\n" for row in sorted(kept))


def sites():
    data = gzip.decompress(ht.digest_checked(EXTRACT, EXTRACT_SHA)).decode()
    return [dict(zip([*FIELDS, "records"], json.loads(line), strict=True)) for line in data.splitlines()]


def signs(site):
    """What shows that the site is in use, and whether any record says that it is shut."""
    states = {(program, status) for program, _, _, status in site["records"]}
    return sorted({LIVE[s] for s in states if s in LIVE}), bool(states & SHUT)


def zip_code(text):
    """Five digits, or None where EPA has nothing or zeros."""
    return text[:5] if re.match(r"\d{5}", text) and text[:5] != "00000" else None


def moves(site, state):
    """Whether EPA or a permit number calls the site portable."""
    named = site["SITE_TYPE_NAME"] == "PORTABLE" or "PORTABLE" in site["COUNTY_NAME"].upper()
    numbers = [number for program, number, _, status in site["records"] if (program, status) == ("AIR", "OPERATING")]
    return named or site["FIPS_CODE"][-3:] == "777" or any(n[-10:-5] == state + "777" for n in numbers)


def address(street, postcode):
    """(ZIP code, house number, the start of the street's name), or None if one of the first two is missing."""
    words = re.findall(r"[A-Z0-9]+", street.upper())
    if not words or not words[0].isdigit() or not zip_code(postcode):
        return None
    return postcode[:5], words[0], next((w for w in words[1:] if w not in LOOSE), "")[:4]


def placed(site, codes, names):
    """(county code or None, position or None) of a site, by the rules in the docstring."""
    own, state = site["CENSUS_BLOCK_CODE"][:5], codes[site["STATE_CODE"]]
    known = names[state]
    position = (site["LATITUDE83"], site["LONGITUDE83"])
    if not all(position) or (own and own[:2] != state):
        position = None
    if own in known:
        return own, position
    stated = state + site["FIPS_CODE"][-3:]
    if stated in known and site["FIPS_CODE"][:-3] in ("", state, site["STATE_CODE"]):
        return stated, position
    plain = re.sub(r" (COUNTY|PARISH|BOROUGH|MUNICIPALITY)$", "", site["COUNTY_NAME"].upper())
    return next((code for code, name in known.items() if name.upper() == plain), None), position


def together(rows):
    """Groups of the rows' indices: sites within `NEAR_M` metres of each other or with one address are one place."""
    first = list(range(len(rows)))

    def root(i):
        while first[i] != i:
            i = first[i]
        return i

    def join(i, j):
        i, j = sorted((root(i), root(j)))
        first[j] = i

    cell, same = defaultdict(list), {}
    for i, row in enumerate(rows):
        if row["address"]:
            join(i, same.setdefault(row["address"], i))
        if row["position"]:
            row["at"] = ht.on_earth(*row["position"])
            x, y, z = (int(v // NEAR_M) for v in row["at"])
            for near in ((x + a, y + b, z + c) for a in (-1, 0, 1) for b in (-1, 0, 1) for c in (-1, 0, 1)):
                for j in cell.get(near, ()):
                    if ht.metres(row["at"], rows[j]["at"]) <= NEAR_M:
                        join(i, j)
            cell[x, y, z].append(i)
    groups = defaultdict(list)
    for i in range(len(rows)):
        groups[root(i)].append(i)
    return list(groups.values())


def osha():
    """{state: the addresses of OSHA's ready-mix plants}. Two reports from one address are one plant."""
    found, whole = defaultdict(set), 0
    for row in csv.DictReader(io.StringIO(ht.digest_checked(OSHA, OSHA_SHA).decode("utf-8"))):
        whole += 1
        at = address(row["street_address"], row["zip_code"].zfill(5))
        if at:
            found[row["state"]].add(at)
    return found, whole


def establishments(path, digest, key):
    rows = csv.DictReader(io.StringIO(ht.digest_checked(path, digest).decode()))
    return {key(row): int(row["est"]) for row in rows if row["naics"] == ht.READY_MIX}


def build():
    people = ht.counties()
    codes = {ht.mt.STATES[state]: rows[0][3][:2] for state, rows in people.items() if state in ht.mt.STATES}
    names = {rows[0][3][:2]: {row[3]: row[0] for row in rows} for rows in people.values()}
    everything, rows, left, seen = sites(), [], Counter(), []
    for site in everything:
        alive, shut = signs(site)
        at = address(site["LOCATION_ADDRESS"], site["POSTAL_CODE"])
        seen.append((bool(alive), shut, at))
        if not alive:
            left["marked_shut" if shut else "no_sign_of_life"] += 1
        elif site["STATE_CODE"] not in codes:
            left["other_territories"] += 1
        else:
            county, position = placed(site, codes, names)
            rows.append({"site": site, "signs": alive, "county": county, "position": position, "address": at,
                         "moves": moves(site, codes[site["STATE_CODE"]])})
    places = []
    for group in together(rows):
        # The site with the most signs of life stands for the place, one with a position before one without.
        own = sorted((rows[i] for i in group),
                     key=lambda r: (-len(r["signs"]), r["position"] is None, r["site"]["REGISTRY_ID"]))
        site = own[0]["site"]
        found = [r for r in own if r["position"]]
        astray = any(ht.metres(a["at"], b["at"]) > FAR_M for a in found for b in found)
        position = found[0]["position"] if found and not astray else (None, None)
        places.append([
            site["STATE_CODE"], next((r["county"] for r in own if r["county"]), None), site["CITY_NAME"],
            site["PRIMARY_NAME"], site["LOCATION_ADDRESS"], zip_code(site["POSTAL_CODE"]), *position,
            all(r["moves"] for r in own), " ".join(sorted({s for r in own for s in r["signs"]})),
            [r["site"]["REGISTRY_ID"] for r in own], sorted({r["address"] for r in own if r["address"]})])
    places.sort(key=lambda p: (p[0], p[1] or "", p[3], p[10]))
    reports, reported = osha()
    by_state = establishments(ht.STATE_JOBS, ht.STATE_JOBS_SHA, lambda row: row["fipstate"])
    by_county = establishments(ht.COUNTY_JOBS, ht.COUNTY_JOBS_SHA, lambda row: row["fipstate"] + row["fipscty"])
    states, held = [], {at for p in places for at in p[11]}
    for state, code in sorted(codes.items()):
        own = [p for p in places if p[0] == state]
        if own or code in by_state:
            states.append({
                "state": state, "places": str(len(own)), "portable": str(sum(p[8] for p in own)),
                "no_position": str(sum(p[6] is None for p in own)),
                "census": str(by_state[code]) if code in by_state else None,
                "osha": str(len(reports[state])), "osha_found": str(len(reports[state] & held))})
    counted, listed = Counter(p[1] for p in places), set().union(*reports.values())
    enough = sum(2 * int(s["places"]) >= int(s["census"]) for s in states if s["census"])

    def group(alive, shut):
        ours = [at for a, s, at in seen if a is alive and (shut is None or s is shut)]
        return {"sites": str(len(ours)), "at_osha": str(sum(at in listed for at in ours if at))}

    return {
        "schema": "twin-readymix/1", "last_evidence_us": LAST_EVIDENCE_US, "credit": CREDIT, "sources": SOURCES,
        "sites": str(len(rows)), "left_out": {k: str(left[k]) for k in sorted(left)},
        "checks": {
            "list": {"places": str(len(places)), "with_position": str(sum(p[6] is not None for p in places)),
                     "counties": str(len(counted) - (None in counted))},
            "census": {"year": "2023", "establishments": str(sum(by_state.values())),
                       "states": str(len(by_state)), "states_with_half_as_many_places": str(enough),
                       "counties_with_three": str(len(by_county)),
                       "of_them_with_a_place": str(sum(counted[c] > 0 for c in by_county))},
            "osha": {"year": "2024", "reports": str(reported), "addresses": str(len(listed)),
                     "found": str(len(listed & held))},
            "signs": {"alive": group(True, False), "alive_and_shut": group(True, True), "shut": group(False, True),
                      "neither": group(False, False)},
        },
        "states": states, "columns": COLUMNS, "places": [p[:11] for p in places],
    }


def encode(table):
    """One line for each state and place."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    return ("{" + ",\n".join(
        f"{line(k)}:" + ("[\n" + ",\n".join(map(line, v)) + "\n]" if k in ("states", "places") else line(v))
        for k, v in table.items()) + "}\n").encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    for name in ("check", "write", "extract"):
        action.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.extract:
        EXTRACT.parent.mkdir(exist_ok=True)
        EXTRACT.write_bytes(gzip.compress(extracted().encode(), mtime=0))
        print(f"{EXTRACT.name}: sha256 {pt.sha256(EXTRACT)}")
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
    elif not TABLE.exists() or TABLE.read_bytes() != data:
        print(f"{TABLE} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['places'])} places in {len(table['states'])} states, "
          f"sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
