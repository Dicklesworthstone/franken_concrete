#!/usr/bin/env python3
"""Hold every cement plant's reported CO2 against EPA's published workbook, as claims (GATE-CLAIM-01; plan §7.3, §7.4).

    python3 -I tools/twin/kiln_claims.py --check      rebuild from the files in this repository and compare
    python3 -I tools/twin/kiln_claims.py --write      rebuild and write archive/twin/kiln_claims.json
    python3 -I tools/twin/kiln_claims.py --extract    copy the workbook's lines again; needs the object store (objects.py)

The plant table takes each plant's CO2 for 2023 from EPA's interface, which gives three gases per plant and no date. EPA
also published a workbook with one figure per plant: the three gases as tonnes of CO2, "using GWP's from IPCC's AR4". For
each plant this makes three claims from the interface, a fourth that adds them at those weights (Table A-1 of 40 CFR 98
as it stood for 2023), and an assessment that reads the workbook's cell and says whether it agrees.

A plant's two figures come from one report, which the plant itself sent. So agreement shows that the figure was read
correctly, and it is no second measurement: they all name the same disclosure (NL-14). A sixth claim says of the sum
how often such a figure may still have been misread, which it needs before anybody may decide on it (G-UU).

A cement plant without a report gets a claim too: no kiln was found there, by a search that finds 91 of the 93 plants
with kilns that USGS counts (G-ABS). That is not the zero tonnes that one plant with a cold kiln did report. The table
ends with records that no plant needs, one for each part of a claim that the others leave empty.

This is also a second implementation of the claim's canonical bytes and of its id, beside `fconc_core::claim_record`.
`xtask check-claim` rebuilds every id here in Rust.
"""
import argparse
from datetime import datetime, timezone
from decimal import Decimal
from fractions import Fraction
import importlib.util
import json
from pathlib import Path
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "archive/twin/kiln_claims.json"
LINES = ROOT / "archive/twin/extract-kilns/cement_production_2023.json"
BOOK, SHEET, COLUMN = "ghgp_data_2023.xlsx", "Direct Point Emitters", "Cement Production"
GASES = {"Carbon Dioxide": ("ReportedCo2", 1), "Methane": ("ReportedMethane", 25),
         "Nitrous Oxide": ("ReportedNitrousOxide", 298)}
MICROGRAMS = 10 ** 12  # in a tonne
WITHIN = 10 ** 6  # one gram; the workbook's cells carry the noise of binary fractions in their tenth decimal
ME = {"kind": "Program", "name": "tools/twin/kiln_claims.py"}
UNCERTAINTY = "The plant worked out these figures itself and reported them."
MISREAD = "a plant's figure in EPA's interface that its workbook does not repeat"
CAVEAT = "Both figures come from one report, so this shows that it was read correctly and is no second measurement."


def module(path):
    spec = importlib.util.spec_from_file_location(Path(path).stem, ROOT / path)
    loaded = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(loaded)
    return loaded


certificate = module("crates/fconc-ledger/reference/certificate.py")


def claim_id(record):
    return certificate.derived("org.frankenconcrete.claim.v1", certificate.canonical(record)).hex()


def disclosure(plant):
    return certificate.derived("org.frankenconcrete.disclosure.v1", f"E-GGRT {plant} 2023 subpart H".encode()).hex()


def microseconds(year):
    return int(datetime(year, 1, 1, tzinfo=timezone.utc).timestamp()) * 10 ** 6


def micrograms(tonnes):
    exact = Decimal(tonnes) * MICROGRAMS
    if exact != int(exact):
        raise ValueError(f"{tonnes} t is no whole number of micrograms")
    return int(exact)


def record(subject, measurand, value, made, when, disclosures, **other):
    """The canonical record of one claim: these fields in this order, whole numbers as text."""
    kind, number = subject
    claim = {
        "format": "FMT-CLAIM-1", "world": "Replay", "subject": {"kind": kind, "id": number},
        "stamp": {"valid_from_us": str(microseconds(2023)), "valid_to_us": str(microseconds(2024)),
                  "collected_us": str(when), "available_us": str(when), "recorded_us": str(when)},
        "measurand": measurand, "value": value, "author": ME, "class": "Measured", "transform": made,
        "origins": ["ObservedPublic"], "inputs": [], "disclosures": disclosures, "place": None,
        "label": {"compartments": [], "restrictions": []}, "supports": [], "risk": None, "replaces": None,
        "assessment": None}
    if not other.keys() <= claim.keys():
        raise ValueError(f"a claim has no {sorted(other.keys() - claim.keys())}")
    return {**claim, **other}


def captured():
    """The manifest's rows of the two files."""
    rows = map(json.loads, (ROOT / "archive/first-print/MANIFEST.jsonl").read_text().splitlines())
    return {row["source_id"]: row for row in rows if row["source_id"] in ("EPA-09", "EPA-GHGRP-SUM")}


def five(plant, answer, cell, files):
    """The first five records of one plant: three gases, their sum as CO2, and the workbook's cell beside it."""
    api, book = files["EPA-09"], files["EPA-GHGRP-SUM"]
    read, opened = api["captured_unix_us"], book["captured_unix_us"]
    said = ("GhgrpFacility", plant)
    made, total = [], 0
    for gas, (measurand, weight) in GASES.items():
        row, tonnes = answer[gas]
        amount = micrograms(tonnes)
        total += weight * amount
        made.append(record(said, measurand, {"ug": str(amount)}, "Observation", read, [disclosure(plant)],
                           place={"sha256": api["sha256"], "locator": f"row {row}, counted from 0: ghg_quantity"}))
    made.append(record(said, "ReportedCo2Equivalent", {"ug": str(total)}, "RegulatoryFormula", read,
                       [disclosure(plant)], **{"class": "Derived"}, inputs=list(map(claim_id, made))))
    line, tonnes = cell
    shown = micrograms(tonnes)
    made.append(record(said, "ReportedCo2Equivalent", {"ug": str(shown)}, "Observation", opened, [disclosure(plant)],
                       place={"sha256": book["sha256"], "locator": f"{BOOK}, {SHEET}, row {line}: {COLUMN}"},
                       assessment={"act": "VerifyAgainstSource", "of": claim_id(made[3]),
                                   "agrees": abs(shown - total) <= WITHIN, "method": "FoundByProgram",
                                   "program": ME["name"], "reviewer": ME, "within_ug": str(WITHIN),
                                   "uncertainty": UNCERTAINTY, "caveat": CAVEAT}))
    return made


def none_found(answers, api):
    """A claim for each cement plant of the table that EPA's answer does not have, and how good a search that is.

    It can only be made because every report has been given to a plant: 88 to plants in the table and 3 to closed ones.
    USGS counts plants with kilns from its own survey, and district by district EPA has as many, or one fewer."""
    plants = json.loads((ROOT / "archive/twin/plants.json").read_text())
    theirs = {plant["epa"]["E-GGRT"]["id"] for plant in plants["plants"] if plant["co2_2023_t"]}
    theirs |= {plant["ghgrp_id"] for plant in plants["kilns_closed"] if plant["co2_2023_t"]}
    if theirs != answers.keys():
        raise ValueError(f"no plant is known for the reports {sorted(answers.keys() ^ theirs)}")
    found, there = len(answers), int(plants["nation"]["usgs_plants"])
    if any(int(row["kiln_reports"]) > int(row["usgs_plants"]) for row in plants["districts"]) or found > there:
        raise ValueError("EPA has a report that USGS does not count, so its share of USGS's count says little")
    share = str(Fraction(found, there))
    made = [record(("Mine", plant["msha_id"]), "KilnCo2", {"absent": {"class": "A2SensitiveNone", "q": share}},
                   "Observation", api["captured_unix_us"],
                   [certificate.derived("org.frankenconcrete.disclosure.v1", b"E-GGRT 2023 subpart H").hex()],
                   place={"sha256": api["sha256"], "locator": "no row: facility_id"})
            for plant in plants["plants"] if not plant["co2_2023_t"]]
    return {"q": share, "found": str(found), "usgs_plants": str(there),
            "plants": [[each["subject"]["id"], claim_id(each)] for each in made], "first": made[0]}


def forms():
    """Records about no plant: a claim with two supports on their axes, one that takes its place, and the other four
    ways in which nothing can have been found."""
    label, subject = "org.frankenconcrete.example.v1", ("Mine", "0000001")

    def made(value, transform="Observation", **other):
        return record(subject, "KilnCo2", value, transform, 0, [certificate.derived(label, b"disclosure").hex()],
                      world="Sim", origins=["Synthetic"],
                      place={"sha256": certificate.derived(label, b"file").hex(), "locator": "nowhere"}, **other)
    first = made({"ug": "7"}, **{"class": "ModelledCalibrated"}, supports=[{
        "scope": certificate.derived(label, b"scope").hex(),
        "ranges": [{"axis": "CuringTemperatureCelsius", "low": "-5/2", "high": "35"},
                   {"axis": "WaterCementitiousRatio", "low": "2/5", "high": "3/5"}]}])
    absent = [made({"absent": {"class": name, "q": None}})
              for name in ("A0NotLooked", "A1Insensitive", "A3SubThreshold", "A4UnrecordedEffort")]
    return [first, made({"ug": "8"}, replaces=claim_id(first)), *absent]


def build():
    files, lines = captured(), json.loads(LINES.read_text())
    if lines["sha256"] != files["EPA-GHGRP-SUM"]["sha256"]:
        raise ValueError("the workbook's lines were copied from another file")
    answers = {}
    for row, entry in enumerate(json.loads((ROOT / files["EPA-09"]["path"]).read_text())):
        if entry["ghg_name"] in GASES and answers.setdefault(str(entry["facility_id"]), {}).setdefault(
                entry["ghg_name"], (row, entry["ghg_quantity"])) != (row, entry["ghg_quantity"]):
            raise ValueError(f"row {row} reports a gas of a plant a second time")
    cells = {plant: (line, tonnes) for line, plant, tonnes in lines["cells"]}
    if cells.keys() != answers.keys():
        raise ValueError(f"only one of the two files has {sorted(cells.keys() ^ answers.keys())}")
    made = {plant: five(plant, answers[plant], cells[plant], files) for plant in sorted(cells)}
    agree = sum(each[4]["assessment"]["agrees"] for each in made.values())
    # Laplace's rule: one more miss than was seen, in two more tries than there were.
    share = str(Fraction(len(made) - agree + 1, len(made) + 2))
    misread = certificate.derived("org.frankenconcrete.reference-class.v1", MISREAD.encode()).hex()
    for each in made.values():
        each.append({**each[3], "risk": ["combine union_bound", f"ref_class {misread} eps {share}"]})
    kilns = [{
        "ghgrp_id": plant, "agrees": each[4]["assessment"]["agrees"], "workbook_t": cells[plant][1],
        "workbook_row": cells[plant][0], "tonnes": [answers[plant][gas][1] for gas in GASES],
        "rows": [str(answers[plant][gas][0]) for gas in GASES], "claims": [claim_id(claim) for claim in each]}
        for plant, each in made.items()]
    return {
        "schema": "kiln-claims/2", "weights": [str(weight) for _, weight in GASES.values()],
        "within_ug": str(WITHIN), "uncertainty": UNCERTAINTY, "caveat": CAVEAT,
        "misread": {"class": MISREAD, "eps": share},
        "sources": {name: {"sha256": row["sha256"], "read_at_us": str(row["captured_unix_us"])}
                    for name, row in sorted(files.items())},
        "agree": str(agree), "kilns": kilns, "first": next(iter(made.values())),
        "none_found": none_found(answers, files["EPA-09"]), "forms": forms()}


def encode(table):
    """One line per plant and per record, so a change to one is one line of the diff."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))
    def lines(value):
        return "[\n" + ",\n".join(map(line, value)) + "\n]"
    parts = [f"{line(key)}:" + (lines(value) if key in ("kilns", "first", "forms") else line(value))
             for key, value in table.items()]
    return ("{" + ",\n".join(parts) + "}\n").encode()


def extract():
    """The workbook's cell of every facility that has one in the cement column, in the digits of the file."""
    sys.path.insert(0, str(ROOT / "tools/week1"))
    sheets = module("tools/week1/mis_preledger.py").sheets
    periods = module("tools/week1/periods.py")
    book = captured()["EPA-GHGRP-SUM"]
    if not (path := periods.at_hand(book)):
        raise ValueError("the workbook is not at hand; tools/week1/objects.py says how to get it")
    with zipfile.ZipFile(path) as archive:
        lines = sheets(archive.read(BOOK))[SHEET]
    head = next(n for n, line in enumerate(lines) if line and line[0] == "Facility Id")
    column = lines[head].index(COLUMN)
    cells = [[str(n + 1), line[0], line[column]] for n, line in enumerate(lines) if n > head
             and len(line) > column and line[column]]
    said = [line[0] for line in lines[:head] if line]
    rows = ",\n".join(json.dumps(cell) for cell in sorted(cells, key=lambda cell: cell[1]))
    LINES.parent.mkdir(exist_ok=True)
    LINES.write_text(f'{{"sha256":{json.dumps(book["sha256"])},\n"member":{json.dumps(BOOK)},"sheet":{json.dumps(SHEET)},'
                     f'"column":{json.dumps(COLUMN)},\n"says":{json.dumps(said)},\n"cells":[\n{rows}\n]}}\n')
    print(f"{len(cells)} cells copied")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    choice = parser.add_mutually_exclusive_group(required=True)
    for name in ("check", "write", "extract"):
        choice.add_argument(f"--{name}", action="store_true")
    chosen = parser.parse_args()
    if chosen.extract:
        extract()
        return 0
    table = build()
    text = encode(table)
    if chosen.write:
        OUT.write_bytes(text)
    elif OUT.read_bytes() != text:
        print(f"{OUT} is not what the archived files give; run --write", file=sys.stderr)
        return 8
    print(f"{len(table['kilns'])} plants; the workbook agrees for {table['agree']}; "
          f"{len(table['none_found']['plants'])} cement plants without a report")
    return 0


if __name__ == "__main__":
    sys.exit(main())
