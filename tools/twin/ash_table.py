#!/usr/bin/env python3
"""Build archive/twin/ash.json: the fly ash of each US power plant in 2025, and where it went (plan §44.17, BD-106).

    python3 -I tools/twin/ash_table.py --check | --write | --extract

Fly ash replaces part of the cement in ready-mixed concrete, so its supply is a map of power plants. EIA asks each
larger steam plant every year how much fly ash it collected and what became of it: Form EIA-923, Schedule 8A, here the
final 2025 file (EIA-02). The plant's name, state and fuels come from the fuel page of the same archive, and its
position from EPA's facility registry (EPA-01), which files each plant under its EIA id. Both joins are by id; no name
is compared.

`archive/twin/extract-ash` holds the rows used here. A row of a spreadsheet is kept as the text of its cells, behind
its row number; a line of EPA's file is kept unchanged, behind its line number.

A plant is in the table if one of its amounts is not zero, and `asked` counts the others by what they answered.
Amounts are thousand short tons as EIA published them. A null is a cell EIA left empty, `.` in its file, and is not
zero. A negative amount stored is ash that was taken back out of storage. `sold` is ash sold for any use: the form
does not ask whether it went into concrete or met ASTM C618. `main_coal` is the coal that gave the plant most heat in
the year, and null where it burned none. Those plants burned oil, gas, petroleum coke, wood, paper-mill liquor or
waste. Montour PA burned gas in 2025 and sold 86,100 tons, so its ash is from earlier years.

`metres_from_inventory` compares the registry's position with the one in EPA's 2023 emissions inventory (EPA-16), and
is null for a plant the inventory does not hold under the registry's id. More than 5 km apart gets a note: one of the
two is wrong, and the table does not know which. A small number is weak evidence, as the two may share one origin.
"""

import argparse
import collections
import csv
import hashlib
import importlib.util
import io
import json
from decimal import Decimal
import multiprocessing
from pathlib import Path
import re
import sys
import xml.etree.ElementTree as ElementTree
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("plant_table", HERE / "plant_table.py")
pt = importlib.util.module_from_spec(spec)
sys.modules["plant_table"] = pt
spec.loader.exec_module(pt)

ROOT, Refusal = pt.ROOT, pt.Refusal
TABLE = ROOT / "archive/twin/ash.json"
EXTRACT = ROOT / "archive/twin/extract-ash"
FORM = "1bff7092a86f6678c069c986829da5a23104048fc1aafb65b0776e3c904284de"
FORM_ZIP = pt.OBJECTS / FORM / "f923_2025.zip"
ASH_BOOK = "EIA923_Schedule_8_Annual_Envir_Infor_2025_Final.xlsx"
PLANT_BOOK = "EIA923_Schedules_2_3_4_5_M_12_2025_Final.xlsx"
CELL = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
YEAR = "2025"

# Column letter to EIA's heading, checked against the file before a row is read.
ASH_COLUMNS = {
    "A": "Year", "B": "Plant ID", "C": "By Product Description", "D": "Disposal Landfill", "E": "Disposal Ponds",
    "F": "Disposal Offsite", "G": "Sold", "H": "Used Onsite", "I": "Used Offsite", "J": "Stored Onsite",
    "K": "Stored Offsite", "L": "Total", "M": "No Byproducts",
}
FUEL_COLUMNS = {
    "A": "Plant Id", "D": "Plant Name", "G": "Plant State", "K": "NAICS Code", "M": "Sector Name",
    "N": "Reported Prime Mover", "O": "Reported Fuel Type Code", "CP": "Total Fuel Consumption MMBtu", "CS": "YEAR",
}
FATES = {
    "Disposal Landfill": "landfill", "Disposal Ponds": "ponds", "Disposal Offsite": "disposed_offsite",
    "Sold": "sold", "Used Onsite": "used_onsite", "Used Offsite": "sold_or_used_offsite",
    "Stored Onsite": "stored_onsite", "Stored Offsite": "stored_offsite",
}
FLY_ASH = "Fly ash from "
KINDS = ("standard boiler/PCD units", "units with dry FGD", "FBC units")
# What a plant without an amount answered; of several answers the first one here counts.
ANSWERS = SAID_NONE, ZEROS, EMPTY = "said_no_byproducts", "gave_only_zeros", "left_it_empty"
# EIA's codes for solid coal: anthracite, bituminous, lignite, refined, synfuel, subbituminous, waste coal.
COAL = ("ANT", "BIT", "LIG", "RC", "SC", "SUB", "WC")

SOURCES = {
    "EIA-02": pt.source(FORM, FORM_ZIP.name, f"{ASH_BOOK}, first sheet, and {PLANT_BOOK}, first sheet",
                        "2026-11-30T00:50:56.105301Z",
                        "https://www.eia.gov/electricity/data/eia923/xls/f923_2025.zip"),
    "EPA-01": pt.SOURCES["EPA-01"],
    "EPA-16": pt.SOURCES["EPA-16"],
}
CREDIT = ("U.S. Energy Information Administration, Form EIA-923, 2025 final data; "
          "positions from the U.S. EPA's Facility Registry Service")


def sheet(archive, book, number):
    """(row number, {column letters: text of the cell}) of one sheet of a workbook inside `archive`."""
    with zipfile.ZipFile(archive) as outer, zipfile.ZipFile(io.BytesIO(outer.read(book))) as z:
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


def amount(text):
    """EIA's number without the noise of a binary fraction (`32.700000000000003` is 32.7), or None for `.`."""
    if text in ("", "."):
        return None
    value = Decimal(repr(float(text))).normalize()
    if value.as_tuple().exponent < -1:
        raise Refusal(f"{text!r} has more than one decimal, so this is not the layout the table knows")
    return f"{value:f}"


def positions(folder):
    """{EIA id: where EPA's registry puts the plant}. An id with two registry entries is refused."""
    places = {r["REGISTRY_ID"]: (n, r) for n, r in pt.read_rows(folder / "frs_power_facility.csv", ",")}
    found = {}
    for n, r in pt.read_rows(folder / "frs_power_program.csv", ","):
        if r["PGM_SYS_ID"] in found:
            raise Refusal(f"EPA's registry holds EIA plant {r['PGM_SYS_ID']} twice; line {n} is the second")
        line, place = places[r["REGISTRY_ID"]]
        found[r["PGM_SYS_ID"]] = place, {"facility": str(line), "program": str(n)}
    return found


def emitters(place):
    """The inventory ids (EIS) that a line of EPA's registry names."""
    return sorted(set(re.findall(r"\bEIS:(\d+)", place["PGM_SYS_ACRNMS"])))


def inventory_positions(folder):
    """{EIS id: (position in EPA's 2023 inventory, line number)}."""
    return {r["eis facility id"]: (pt.position(r["site latitude"], r["site longitude"], f"line {n}"), str(n))
            for n, r in pt.read_rows(folder / "nei_power.csv", ",")}


def fuels(folder):
    """{EIA id: name, state, sector, heat by fuel, rows} from the fuel page, one row per prime mover and fuel."""
    plants = {}
    for n, r in pt.read_rows(folder / "eia923_fuel.csv", ","):
        facts = {"name": r["Plant Name"], "state": r["Plant State"], "naics": r["NAICS Code"],
                 "sector": r["Sector Name"]}
        plant = plants.setdefault(r["Plant Id"], facts | {"mmbtu": collections.Counter(), "rows": []})
        if any(plant[k] != v for k, v in facts.items()):
            raise Refusal(f"row {n} of the fuel page describes plant {r['Plant Id']} differently")
        if r["YEAR"] != YEAR:
            raise Refusal(f"row {n} of the fuel page is for {r['YEAR']}")
        plant["mmbtu"][r["Reported Fuel Type Code"]] += int(r["Total Fuel Consumption MMBtu"])
        plant["rows"].append(str(n))
    return plants


def build(folder=EXTRACT):
    """The table, from files in this repository only."""
    where, burned, inventory = positions(folder), fuels(folder), inventory_positions(folder)
    ash, silent, notes, seen = {}, {}, collections.defaultdict(list), set()
    for n, r in pt.read_rows(folder / "eia923_fly_ash.csv", ","):
        plant, kind = r["Plant ID"], r["By Product Description"].removeprefix(FLY_ASH)
        if r["Year"] != YEAR or kind not in KINDS or (plant, kind) in seen:
            raise Refusal(f"row {n} is not a new kind of fly ash of {YEAR}: {plant} {r['By Product Description']!r}")
        seen.add((plant, kind))
        parts, total = {name: amount(r[head]) for head, name in FATES.items()}, amount(r["Total"])
        given = {v for v in (*parts.values(), total) if v is not None}
        if given <= {"0"}:
            silent.setdefault(plant, set()).add(SAID_NONE if r["No Byproducts"] == "Y" else ZEROS if given else EMPTY)
            continue
        if r["No Byproducts"] == "Y":
            raise Refusal(f"row {n} says plant {plant} has no byproducts and gives an amount")
        adds = sum((Decimal(v) for v in parts.values() if v), Decimal(0))
        if total is None or adds != Decimal(total):
            notes[plant].append(f"EIA's total in row {n} is {total}, and its parts add up to {adds}")
        ash.setdefault(plant, []).append({"from": kind, "row": str(n), **parts, "total": total})

    plants = []
    for plant in sorted(ash, key=int):
        if plant not in burned or plant not in where:
            raise Refusal(f"plant {plant} has ash and is missing from the fuel page or from EPA's registry")
        facts, (place, lines) = burned[plant], where[plant]
        if place["STATE_CODE"] != facts["state"]:
            raise Refusal(f"EIA puts plant {plant} in {facts['state']} and EPA in {place['STATE_CODE']}")
        at = place["LATITUDE83"], place["LONGITUDE83"]
        apart = None
        if all(at):
            here = pt.position(*at, f"EIA plant {plant}")
            apart = min(((pt.geodesic_m(here, inventory[i][0]), i) for i in emitters(place) if i in inventory),
                        default=None)
        if apart and apart[0] > pt.NEAR_M:
            notes[plant].append(f"EPA's 2023 inventory puts EIS {apart[1]} {round(apart[0])} m away")
        heat = {k: v for k, v in sorted(facts["mmbtu"].items(), key=lambda x: (-x[1], x[0])) if v}
        plants.append({
            "eia_id": plant, "name": facts["name"], "state": facts["state"], "county": place["COUNTY_NAME"] or None,
            "latitude": at[0] or None, "longitude": at[1] or None, "position_from": place["COLLECT_DESC"] or None,
            "metres_from_inventory": str(round(apart[0])) if apart else None,
            "naics": facts["naics"], "sector": facts["sector"],
            "main_coal": next((k for k in heat if k in COAL), None),
            "burned_mmbtu": {k: str(v) for k, v in heat.items()},
            "sold": added([a["sold"] for a in ash[plant]]), "total": added([a["total"] for a in ash[plant]]),
            "ash": sorted(ash[plant], key=lambda a: KINDS.index(a["from"])), "notes": notes[plant],
            "registry_id": place["REGISTRY_ID"],
            "rows": {"fuel": facts["rows"], **lines, "inventory": inventory[apart[1]][1] if apart else None},
        })
    none = collections.Counter(
        next(word for word in ANSWERS if word in silent[p]) for p in silent if p not in ash)
    return {
        "schema": "fconc.twin.ash.v1", "year": YEAR, "unit": "thousand short tons",
        "last_evidence_us": pt.micros(max(s["captured_at"] for s in SOURCES.values())),
        "credit": CREDIT, "sources": SOURCES,
        "extracts": {name: pt.sha256(folder / name) for name in (
            "eia923_fly_ash.csv", "eia923_fuel.csv", "frs_power_facility.csv", "frs_power_program.csv",
            "nei_power.csv")},
        "asked": {"plants": str(len({p for p, _ in seen})), "gave_an_amount": str(len(plants)),
                  **{word: str(none[word]) for word in ANSWERS}},
        "national": [{"plants_that": name, **totals([p for p in plants if (p["main_coal"] is not None) == coal])}
                     for name, coal in (("burned coal", True), ("burned no coal", False))],
        "states": [{"state": s, **totals([p for p in plants if p["state"] == s])}
                   for s in sorted({p["state"] for p in plants})],
        "plants": plants,
    }


def added(amounts):
    """The sum of the amounts given, or None when none is: an empty cell adds nothing and is not zero."""
    given = [Decimal(a) for a in amounts if a is not None]
    return f"{sum(given, Decimal(0)):f}" if given else None


def totals(plants):
    """What these plants' ash adds up to, by where it went."""
    rows = [a for p in plants for a in p["ash"]]
    return {"plants": str(len(plants)), **{k: added([a[k] for a in rows]) for k in (*FATES.values(), "total")}}


def encode(table):
    """One line per plant, so a change to one is one line of the diff."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    def lines(rows):
        return "[\n" + ",\n".join(map(line, rows)) + "\n]"

    long = "national", "states", "plants"
    return ("{" + ",\n".join(f"{line(k)}:{lines(v) if k in long else line(v)}" for k, v in table.items()) + "}\n"
            ).encode()


def columns(book, heading_row, wanted, kind=""):
    """[(row number, cells)] of a book's first sheet: the `wanted` columns, of the rows whose column C starts so."""
    rows, headed = [], False
    for n, cells in sheet(FORM_ZIP, book, 1):
        if n == heading_row:
            heads = {k: " ".join(cells.get(k, "").split()) for k in wanted}
            if heads != wanted:
                raise Refusal(f"{book}: the headings are {heads}")
            headed = True
        elif headed and cells.get("C", "").startswith(kind):
            rows.append((n, [cells.get(k, "") for k in wanted]))
    return rows


def inventory_lines(ids):
    """(heading line, the first line of each of these EIS ids) in EPA's 2023 inventory."""
    if pt.sha256(pt.INVENTORY_ZIP) != pt.INVENTORY:
        raise Refusal(f"{pt.INVENTORY_ZIP} is not the archived file")
    left, lines = {i.encode() for i in ids}, []
    with zipfile.ZipFile(pt.INVENTORY_ZIP) as z, z.open(pt.INVENTORY_CSV) as f:
        header = f.readline()
        at = next(csv.reader([header.decode("latin-1")])).index("eis facility id")
        for n, line in enumerate(f, 2):
            # A quoted comma before the id can only move it to the right, so a cheap look decides which lines to read.
            if not left.isdisjoint(line.split(b",", at + 5)[at:at + 5]):
                eis = next(csv.reader([line.decode("latin-1")]))[at].encode()
                if eis in left:
                    left.remove(eis)
                    lines.append((n, line))
    return header, lines


def extract():
    """Copy the rows and lines this table needs out of the two archives."""
    for path in (FORM_ZIP, pt.SITES_ZIP, pt.INVENTORY_ZIP):
        if not path.exists():
            raise Refusal(f"FCONC-REF-272: {path} is not in the object store (tools/week1/objects.py)")
    with multiprocessing.get_context("spawn").Pool(4) as pool:
        digests = pool.map_async(pt.sha256, (FORM_ZIP, pt.SITES_ZIP))
        ash = pool.apply_async(columns, (ASH_BOOK, 5, ASH_COLUMNS, FLY_ASH))
        fuel = pool.apply_async(columns, (PLANT_BOOK, 6, FUEL_COLUMNS))
        program = pool.apply_async(pt.scan, (pt.SITES_ZIP, "NATIONAL_PROGRAM_FILE.CSV", b",", 0, {b'"EIA-860"'}))
        if digests.get() != [FORM, pt.SITES]:
            raise Refusal("an archive is not the archived file")
        heads, ash = list(ASH_COLUMNS.values()), ash.get()
        amounts = [heads.index(h) for h in (*FATES, "Total")]
        ids = {cells[1] for _, cells in ash if any(cells[i] not in ("", ".") for i in amounts)}
        header, lines = program.get()
        kept = [(n, line) for n, line in lines if line.split(b",", 2)[1].strip(b'"').decode() in ids]
        sites = {line.split(b",", 3)[2] for _, line in kept}
        places = pool.apply(pt.scan, (pt.SITES_ZIP, "NATIONAL_FACILITY_FILE.CSV", b",", 1, sites))
        heads_at = next(csv.reader([places[0].decode("latin-1")])).index("PGM_SYS_ACRNMS")
        named = {i for _, line in places[1] for i in emitters(
            {"PGM_SYS_ACRNMS": next(csv.reader([line.decode("latin-1")]))[heads_at]})}
        inventory = pool.apply(inventory_lines, (named,))
        fuel = [row for row in fuel.get() if row[1][0] in ids]
    EXTRACT.mkdir(parents=True, exist_ok=True)
    for name, heads, rows in (("eia923_fly_ash.csv", heads, ash),
                              ("eia923_fuel.csv", list(FUEL_COLUMNS.values()), fuel)):
        with open(EXTRACT / name, "w", encoding="utf-8", newline="") as f:
            out = csv.writer(f, lineterminator="\n")
            out.writerow(heads)
            for n, cells in rows:
                f.write(f"{n}\t")
                out.writerow(cells)
        print(f"{name}: {len(rows)} rows")
    for name, head, rows in (("frs_power_program.csv", header, kept), ("frs_power_facility.csv", *places),
                             ("nei_power.csv", *inventory)):
        text = head.decode("latin-1") + "".join(f"{n}\t{line.decode('latin-1')}" for n, line in rows)
        (EXTRACT / name).write_text(text, encoding="utf-8", newline="")
        print(f"{name}: {len(rows)} lines")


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
    print(f"{TABLE.relative_to(ROOT)}: {len(table['plants'])} power plants, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as e:
        print(f"refused: {e}", file=sys.stderr)
        sys.exit(3)
