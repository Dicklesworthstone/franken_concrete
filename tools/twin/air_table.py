#!/usr/bin/env python3
"""Build archive/twin/air.json: what air inspectors recorded at each cement plant (plan §44.17, BD-106).

    python3 -I tools/twin/air_table.py --check | --write
    python3 -I tools/twin/air_table.py --extract      copy the lines it needs out of the archived file

EPA's ICIS-Air holds what EPA, the states and local agencies report about sources of air pollution. For each plant of
archive/twin/plants.json this table shows its full compliance evaluations, its stack tests with their results, its
violations, the formal actions against it and the federal rules it is under. ECHO, EPA's public site, publishes the
file; the copy here is the one of 2026-12-20.

A plant's records are those with an EPA registry id that the plant table already gives it and the industry code
327310; quarries, a landfill and a wharf share such ids. `BY_HAND` names seven more: six whose registry id EPA links
to nothing else of the plant's, and the mill in Tampa, which EPA has under the code of a wholesaler. Each of them must
lie in the plant's county, bear its operator's name and have the code given. Five plants have no record: four
quarries and the specialty cement plant in Chesapeake.

A settlement that covers several plants shows its full penalty at each of them, and `sources_in_case` counts them over
the whole file. `nation` counts each case, date and amount once. Not read: partial evaluations, yearly certificates,
notices of violation and the lists of programs and pollutants. Every row ends with its line in EPA's file. Dates and
words stay as reported, also where a violation ends before it begins.
"""

import argparse
import collections
from decimal import Decimal
import hashlib
import importlib.util
import json
import multiprocessing
from pathlib import Path
import re
import sys
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("market_table", HERE / "market_table.py")
mt = importlib.util.module_from_spec(spec)
sys.modules["market_table"] = mt
spec.loader.exec_module(mt)
pt, ROOT, Refusal = mt.pt, mt.ROOT, mt.Refusal

TABLE = ROOT / "archive/twin/air.json"
EXTRACT = ROOT / "archive/twin/extract-air"
AIR = "095c43fa78cfff3682e795fdddc2a2dc950d712ae99134c47a945681965b23d2"
ZIP = pt.OBJECTS / AIR / "ICIS-AIR_downloads.zip"
SOURCES = {"EPA-05": pt.source(
    AIR, ZIP.name, "ICIS-AIR_FACILITIES, _PROGRAM_SUBPARTS, _FCES_PCES, _STACK_TESTS, _VIOLATION_HISTORY and "
    "_FORMAL_ACTIONS.csv", "2026-12-23T05:43:56Z", "https://echo.epa.gov/files/echodownloads/ICIS-AIR_downloads.zip")}
CREDIT = "U.S. EPA, Integrated Compliance Information System for Air (ICIS-Air), from ECHO, December 20, 2026"
CEMENT = "327310"
BY_HAND = {  # {id in ICIS-Air: (MSHA id, industry code)}
    "CAMDA00006071M0001": ("0400157", CEMENT), "CAMDA00006071M0504": ("0405701", CEMENT),
    "FL0000001205700018": ("0800159", "423320"), "IA0000001903300035": ("1300095", CEMENT),
    "MD0000002401300012": ("1800017", CEMENT), "TX0000004809100010": ("4102885", CEMENT),
    "WANCA0005307300090": ("4502166", CEMENT),
}
RESULTS = {"Pass": "passed", "Fail": "failed", "N/A": "no_result", "Pending": "no_result", "Incomplete": "no_result",
           "": "no_result"}
PARTS = {"facilities": "FACILITIES", "rules": "PROGRAM_SUBPARTS", "evaluations": "FCES_PCES", "tests": "STACK_TESTS",
         "violations": "VIOLATION_HISTORY", "actions": "FORMAL_ACTIONS"}


def lines_of(part, column, wanted):
    """pt.scan over one of the archive's files."""
    return pt.scan(ZIP, f"ICIS-AIR_{PARTS[part]}.csv", b",", column, wanted)


def quoted(values):
    return {f'"{value}"'.encode() for value in values}


def extract():
    """Copy the lines this table needs out of EPA's file, unchanged, each behind its line number."""
    if not ZIP.exists():
        raise Refusal(f"FCONC-REF-272: {ZIP} is not in the object store")
    if pt.sha256(ZIP) != AIR:
        raise Refusal(f"{ZIP} is not the archived file")
    with multiprocessing.get_context("spawn").Pool(3) as pool:
        (header, linked), (_, named) = pool.starmap(lines_of, [
            ("facilities", 1, quoted(registry_ids())), ("facilities", 0, quoted(BY_HAND))])
        ours = {line for line in linked if CEMENT.encode() in line[1]} | set(named)
        found = {"facilities": (header, sorted(ours))}
        ids = {line.split(b",", 1)[0] for _, line in found["facilities"][1]}
        parts = list(PARTS)[1:]
        found |= zip(parts, pool.starmap(lines_of, [(part, 0, ids) for part in parts], chunksize=1))
        header, own = found["evaluations"]
        found["evaluations"] = header, [(n, line) for n, line in own if b',"FCE O' in line]
        # Every line of a case, so that one can count the sources that share its penalty.
        cases = {line.split(b",", 3)[2] for _, line in found["actions"][1]}
        found["actions"] = pool.apply(lines_of, ("actions", 2, cases))
    EXTRACT.mkdir(exist_ok=True)
    for part, (header, kept) in found.items():
        text = header.decode() + "".join(f"{n}\t{line.decode()}" for n, line in kept)
        (EXTRACT / f"{part}.csv").write_text(text, encoding="utf-8", newline="")
        print(f"{part}.csv: {len(kept)} lines")


def plants():
    return json.loads(pt.TABLE.read_text(encoding="utf-8"))["plants"]


def registry_ids():
    """{EPA registry id: MSHA id}. One id for two plants is refused."""
    found = {}
    for plant in plants():
        for link in plant["epa"].values():
            if found.setdefault(link["registry_id"], plant["msha_id"]) != plant["msha_id"]:
                raise Refusal(f"registry id {link['registry_id']} belongs to two plants")
    return found


def day(text):
    """EPA writes 05-04-2004 in some files and 05/04/2004 in others; None where it gives no date."""
    if not text:
        return None
    parts = re.fullmatch(r"(\d\d)([-/])(\d\d)\2(\d{4})", text)
    if not parts:
        raise Refusal(f"{text!r} is no date")
    return f"{parts[4]}-{parts[1]}-{parts[3]}"


def dollars(text):
    """A penalty with cents only where it has some; None where EPA gives none."""
    if not text:
        return None
    if not re.fullmatch(r"\d+(\.\d\d?)?", text):
        raise Refusal(f"{text!r} is no penalty")
    value = Decimal(text)
    return str(int(value)) if value == int(value) else str(value.quantize(Decimal("0.01")))


def records(rows, census):
    """{air id: (MSHA id, record)} of the facilities' lines."""
    registry, found = registry_ids(), {}
    for n, r in rows:
        plant, code = BY_HAND.get(r["PGM_SYS_ID"], (registry.get(r["REGISTRY_ID"]), CEMENT))
        how = "EPA registry id"
        if r["PGM_SYS_ID"] in BY_HAND:
            own, how = census[plant], "county and operator's name"
            if r["COUNTY_NAME"].upper() != own["county"].upper() or (
                    own["operator"].split()[0].upper() not in r["FACILITY_NAME"].upper().split()):
                raise Refusal(f"line {n}: {r['FACILITY_NAME']} in {r['COUNTY_NAME']} is not plant {plant}")
        if (plant is None or code not in r["NAICS_CODES"].split() or r["STATE"] != census[plant]["state"]
                or r["PGM_SYS_ID"] in found):
            raise Refusal(f"line {n}: {r['PGM_SYS_ID']} is there twice, or is not plant {plant}")
        found[r["PGM_SYS_ID"]] = plant, {
            "air_id": r["PGM_SYS_ID"], "name": " ".join(r["FACILITY_NAME"].split()), "linked_by": how,
            "status": r["AIR_OPERATING_STATUS_DESC"], "class": r["AIR_POLLUTANT_CLASS_DESC"],
            "violation_now": r["CURRENT_HPV"], "row": str(n)}
    if missing := set(BY_HAND) - set(found):
        raise Refusal(f"the file lacks {sorted(missing)}")
    return found


def by_year(tests):
    """[year, passed, failed, no result] for each year with a test."""
    years = collections.defaultdict(collections.Counter)
    for date, result in tests:
        years[date[:4]][result] += 1
    return [[year, *(str(n[key]) for key in ("passed", "failed", "no_result"))] for year, n in sorted(years.items())]


def build(folder=EXTRACT):
    read = {part: pt.read_rows(folder / f"{part}.csv", ",") for part in PARTS}
    census = {plant["msha_id"]: plant for plant in plants()}
    known = records(read["facilities"], census)
    out = {plant: {"msha_id": plant, "name": own["name"], "state": own["state"], "records": [], "rules": set(),
                   "evaluations": [], "tests": [], "failed_tests": [], "violations": [], "actions": []}
           for plant, own in census.items()}
    rules, sharing, seen = {}, collections.defaultdict(set), set()
    for plant, record in known.values():
        out[plant]["records"].append(record)

    def mine(part, ids=True):
        for n, r in read[part]:
            if r["PGM_SYS_ID"] not in known:
                if ids:
                    raise Refusal(f"{part}, line {n}: {r['PGM_SYS_ID']} is no plant's record")
                continue
            if (part, n) in seen:
                raise Refusal(f"{part}, line {n} is there twice")
            seen.add((part, n))
            yield str(n), r, out[known[r["PGM_SYS_ID"]][0]]

    for n, r, plant in mine("rules"):
        plant["rules"].add(r["AIR_PROGRAM_SUBPART_CODE"])
        rules[r["AIR_PROGRAM_SUBPART_CODE"]] = " ".join(r["AIR_PROGRAM_SUBPART_DESC"].split())
    for n, r, plant in mine("evaluations"):
        plant["evaluations"].append(day(r["ACTUAL_END_DATE"]))
    for n, r, plant in mine("tests"):
        date, result = day(r["ACTUAL_END_DATE"]), RESULTS[r["AIR_STACK_TEST_STATUS_DESC"]]
        plant["tests"].append((date, result))
        if result == "failed":
            plant["failed_tests"].append([date, r["POLLUTANT_CODES"] or None, n])
    for n, r, plant in mine("violations"):
        kind = {"HPV": "high priority", "FRV": "other"}[r["ENF_RESPONSE_POLICY_CODE"]]
        began = r["HPV_DAYZERO_DATE"] if kind == "high priority" else r["EARLIEST_FRV_DETERM_DATE"]
        plant["violations"].append([day(began), day(r["HPV_RESOLVED_DATE"]), kind, r["POLLUTANT_DESCS"] or None, n])
    for n, r in read["actions"]:
        sharing[r["ENF_IDENTIFIER"]].add(r["PGM_SYS_ID"])
    settled = set()
    for n, r, plant in mine("actions", ids=False):
        date, penalty = day(r["SETTLEMENT_ENTERED_DATE"]), dollars(r["PENALTY_AMOUNT"])
        plant["actions"].append([date, r["ENF_TYPE_DESC"], r["ENF_IDENTIFIER"], penalty,
                                 str(len(sharing[r["ENF_IDENTIFIER"]])), n])
        settled.add((r["ENF_IDENTIFIER"], date, penalty or "0"))

    tests = [test for plant in out.values() for test in plant["tests"]]
    for plant in out.values():
        plant["rules"] = sorted(plant["rules"])
        dates = plant["evaluations"]
        plant["evaluations"] = {"full": str(len(dates)), "last": max(dates, default=None)}
        results = collections.Counter(result for _, result in plant["tests"])
        plant["test_results"] = {key: str(results[key]) for key in ("passed", "failed", "no_result")}
        plant["tests"] = by_year(plant["tests"])
        urgent = [v for v in plant["violations"] if v[2] == "high priority"]
        plant["high_priority"] = {"all": str(len(urgent)), "open": str(sum(v[1] is None for v in urgent))}
        for key in ("failed_tests", "violations", "actions"):
            plant[key].sort(key=lambda row: (row[0] or "", int(row[-1])))
    violations = [v for plant in out.values() for v in plant["violations"]]
    count = collections.Counter(result for _, result in tests)
    return {
        "schema": "fconc.twin.air.v1", "last_evidence_us": pt.micros(SOURCES["EPA-05"]["captured_at"]),
        "credit": CREDIT, "sources": SOURCES,
        "nation": {
            "plants_with_a_record": str(sum(bool(plant["records"]) for plant in out.values())),
            "records": str(len(known)),
            "stack_tests": {key: str(count[key]) for key in ("passed", "failed", "no_result")},
            "stack_tests_by_year": by_year(tests),
            "violations": {kind: str(sum(v[2] == kind for v in violations))
                           for kind in ("high priority", "other")},
            "formal_cases": str(len({case for case, _, _ in settled})),
            "penalties_usd": dollars(str(sum(Decimal(penalty) for _, _, penalty in settled)))},
        "rules": dict(sorted(rules.items())), "plants": list(out.values()),
    }


def encode(table):
    return mt.encode(table, ("plants",), ("nation", "rules"))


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
        print(f"{TABLE} is not what the extract gives; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {table['nation']['records']} records of {len(table['plants'])} plants, "
          f"sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
