#!/usr/bin/env python3
"""Build archive/twin/carbon.json: how EPA has a cement plant work out its CO2, and what US plants gave off (plan §24).

    python3 -I tools/twin/carbon_table.py --check | --write | --answers
    python3 -I tools/twin/carbon_table.py --average  # the example of an average dry kiln, from USGS's yearbook

`fconc kiln carbon` works out a year's CO2 of a plant's kilns from the plant's own records. What it needs besides them
is here, each number with the words of its document:

- `rule`: the numbers of 40 CFR 98.83 (subpart H, cement) and 98.33 (subpart C, fuel) in the Code of July 1, 2025, with
  the changes that count from January 1, 2025. `words` holds the sentence that each number was read from.
- `fuels`: tables C-1 and C-2 of the same edition: heat per unit, and CO2, methane and nitrous oxide per million Btu.
  Table C-1 is the same in the Code of 2023, which `twin energy` uses, and --check compares the two. `biogenic_pct` is
  the part of the CO2 that counts as biomass's: all of it for the fuels under a heading of biomass, 60% for municipal
  waste and 24% for tires, as 98.33(e)(3)(iv) has it, and nothing for the rest.
- `plants`: what a ton of clinker and of cement gave off at US plants in 2019, by EPA's own count. EPA took the plants
  that measure in the stack, about nine in ten, and left out the CO2 of biomass.

`--answers` works out with crates/fconc-world/reference/kiln_carbon.py what the command must say about the examples.
"""

import argparse
import csv
import datetime
from fractions import Fraction
import hashlib
import html
import importlib.util
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
TABLE, ANSWERS = ROOT / "archive/twin/carbon.json", ROOT / "fixtures/kiln_carbon/answers.json"
EXTRACT = ROOT / "archive/twin/extract-carbon"
FILES = EXTRACT / "files.csv"
CEMENT = EXTRACT / "CFR-2025-title40-vol23-part98-subpartH.xml"
FUEL = EXTRACT / "CFR-2025-title40-vol23-part98-subpartC.xml"
OLD_FUEL = ROOT / "archive/twin/extract-energy/CFR-2023-title40-vol23-part98-subpartC.xml"
SHEET = EXTRACT / "cement-carbon-intensities-fact-sheet.txt"
BURNED = ROOT / "archive/twin/extract-energy/burned.csv"
EXAMPLES = ("average_dry_kiln.json", "two_kilns.json")
CREDIT = ("U.S. Environmental Protection Agency, 40 CFR 98 (2025) and U.S. Cement Industry Carbon Intensities (2019), "
          "EPA 430-F-21-004")
# What each number of the rule is read from: (name, document, the words, with the number in brackets).
WORDS = (
    ("lime_ratio", CEMENT, r"MR CaO = Molecular-weight Ratio of CO 2 /CaO = ([\d.]+)\. "),
    ("magnesia_ratio", CEMENT, r"MR MgO = Molecular-weight Ratio of CO 2 /MgO = ([\d.]+)\. "),
    ("short_to_metric", CEMENT, r"(2000/2205) = Conversion factor to convert tons to metric tons\. "),
    ("organic_carbon_pct", CEMENT, r"using a default factor of ([\d.]+) percent of total raw material weight\. "),
    ("carbon_to_co2", CEMENT, r"(44/12) = Ratio of molecular weights, CO 2 to carbon\. "),
    ("uncalcined_pct", CEMENT, r"may be assumed to be a default value of ([\d.]+) or may be determined monthly "),
    ("solid_fuel_to_metric", FUEL, r"([\d.]+) = Conversion factor from short tons to metric tons\. "),
    ("large_mmbtu_per_hour", FUEL, r"Shall be used for a unit with a maximum rated heat input capacity greater than "
                                   r"(\d+) mmBtu/hr that combusts any type of fuel listed in Table C-1 "),
    ("small_fuel_pct", FUEL, r"The fuel provides less than (\d+) percent of the annual heat input to the unit"),
    ("tires_pct", FUEL, r"provided that no more than (\d+) percent of the unit's annual heat input is derived from "
                        r"those fuels, combined\. "),
    ("municipal_biogenic", FUEL, r"For MSW, use a default factor of ([\d.]+) and for tires, use "),
    ("tires_biogenic", FUEL, r"for tires, use a default factor of ([\d.]+)\. "),
)
# The rows of table C-2, by the heading of table C-1 under which a fuel stands or by the fuel.
OTHER = {"Natural gas": "Natural Gas", "Coal and coke": "Coal and Coke", "Other fuels—solid": "Other Fuels—Solid",
         "Petroleum products—liquid": "Petroleum Products", "Petroleum products—solid": "Petroleum Products",
         "Petroleum products—gaseous": "Petroleum Products", "Biomass fuels—solid": "Biomass Fuels—Solid",
         "Biomass fuels—gaseous": "Biomass Fuels—Gaseous", "Biomass Fuels—Liquid": "Biomass Fuels—Liquid",
         "Blast Furnace Gas": "Blast Furnace Gas", "Coke Oven Gas": "Coke Oven Gas", "Fuel Gas": "Fuel Gas",
         "Wood and Wood Residuals (dry basis)": "Wood and wood residuals"}
UNITS = {"mmBtu/short ton": "short tons", "mmBtu/scf": "scf", "mmBtu/gallon": "gallons"}
SHORT_TON, GALLON, CUBIC_FOOT = Fraction("0.90718474"), Fraction("3.785411784"), Fraction("0.028316846592")
YEARS = ("2023", "2026")


class Refusal(Exception):
    pass


def plain(path):
    """A document's words in one line, and nothing of its marks. A digit set low stands apart: CO 2."""
    text = path.read_text(encoding="utf-8")
    text = re.sub(r"<[^>]+>", " ", text) if path.suffix == ".xml" else text
    text = html.unescape(text).replace("‐", "-").replace("–", "-")
    return re.sub(r" ([.,)])", r"\1", " ".join(text.split())) + " "


def rule():
    """The numbers of the rule, and the words of each."""
    texts, numbers, words = {}, {}, {}
    for name, path, pattern in WORDS:
        text = texts.setdefault(path, plain(path))
        found = {(m[1], m[0].strip()) for m in re.finditer(pattern, text)}
        if len({number for number, _ in found}) != 1:
            raise Refusal(f"{name}: {len(found)} numbers in {path.name}")
        numbers[name], words[name] = sorted(found)[0]
    return numbers, words


def cells(row):
    """The cells of a table's row. A note's number is dropped, a power of ten kept."""
    found = []
    for cell in re.findall(r"<ENT.*?</ENT>|<ENT[^>]*/>", row, re.S):
        cell = re.sub(r"<SU>.*?</SU>", "", cell, flags=re.S) if "10" not in cell else cell
        found.append(" ".join(html.unescape(re.sub(r"<[^>]+>", " ", cell)).split()))
    return found


def power(text):
    """1.026 × 10 −3 and the like, as an exact number."""
    found = re.fullmatch(r"([\d.]+?)\.?(?: ?× ?10 ?[−-] ?0?(\d))?", text)
    if not found:
        raise Refusal(f"{text!r} is no number of tables C-1 and C-2")
    return Fraction(found[1]) / 10 ** int(found[2] or 0)


def tables(path):
    """Table C-1 as {fuel: (heading, unit, heat, CO2)} and table C-2 as {fuels: (methane, nitrous oxide)}."""
    text = path.read_text(encoding="utf-8")
    both = [t for t in re.findall(r"<GPOTABLE.*?</GPOTABLE>", text, re.S) if "emission factor" in t]
    if len(both) != 2:
        raise Refusal(f"{len(both)} tables of factors in {path.name}")
    first, second, heading, unit = {}, {}, None, None
    for row in map(cells, re.findall(r"<ROW.*?</ROW>", both[0], re.S)):
        if len(row) == 3 and row[1] in UNITS:
            heading, unit = row[0], UNITS[row[1]]
        elif len(row) == 3 and re.match(r"[\d.]+", row[1]):
            of = heading, unit, power(row[1]), power(row[2])
            first[f"{row[0]} (biomass)" if row[0] in first else row[0]] = of  # ethanol stands under two headings
    for row in map(cells, re.findall(r"<ROW.*?</ROW>", both[1], re.S)):
        if len(row) == 3 and re.match(r"[\d.]+", row[1]):
            second[re.sub(r" (\(All.*|\d)$", "", row[0])] = power(row[1]), power(row[2])
    return first, second


def shown(number):
    """An exact number that ends, in decimals."""
    places = next(p for p in range(12) if (number * 10 ** p).denominator == 1)
    whole = int(number * 10 ** places)
    return f"{whole // 10 ** places}.{whole % 10 ** places:0{places}d}" if places else str(whole)


def fuels(numbers):
    first, second = tables(FUEL)
    if {name: row[1:] for name, row in first.items()} != {name: row[1:] for name, row in tables(OLD_FUEL)[0].items()}:
        raise Refusal("table C-1 is another one in the Code of 2023")
    of_waste = {"Municipal Solid Waste": numbers["municipal_biogenic"], "Tires": numbers["tires_biogenic"]}
    rows = []
    for name, (heading, unit, heat, co2) in first.items():
        methane, nitrous = second[OTHER.get(name) or OTHER[heading]]
        biogenic = Fraction(of_waste.get(name, int(heading.startswith("Biomass"))))
        named = "Natural gas" if name == "(Weighted U.S. Average)" else name
        rows.append({"name": named, "under": heading, "unit": unit, "mmbtu_per_unit": shown(heat),
                     "kg_co2_per_mmbtu": shown(co2), "kg_ch4_per_mmbtu": shown(methane),
                     "kg_n2o_per_mmbtu": shown(nitrous), "biogenic_pct": shown(100 * biogenic)})
    return rows


def plants():
    """EPA's quarters of the plants, the least CO2 first."""
    text = plain(SHEET)
    rows = [re.search(pattern + r" (0\.\d{3}) (0\.\d{3}) " + word, text) for pattern, word in (
        (r"75th percentile", "Low"), (r"50th percentile \(median\)", "Midpoint"), (r"25th percentile", "High"))]
    if not all(rows) or "In 2019, ninety-two cement plants reported" not in text:
        raise Refusal("the fact sheet's table was not found")
    return {"year": "2019", "clinker": [row[1] for row in rows], "cement": [row[2] for row in rows]}


def sources():
    found = {}
    with FILES.open(encoding="utf-8", newline="") as f:
        for row in csv.DictReader(f):
            path = EXTRACT / row["file"]
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            if path.suffix == ".xml" and digest != row["sha256"]:
                raise Refusal(f"{row['file']} is not the file that was fetched")
            found[row["source_id"]] = {"url": row["url"], "sha256": row["sha256"], "captured_at": row["captured_at"],
                                       "files": {str(path.relative_to(ROOT)): digest}}
    return found


def build():
    numbers, words = rule()
    of = sources()
    last = max(datetime.datetime.fromisoformat(row["captured_at"]) for row in of.values())
    return {"schema": "twin-carbon/1", "last_evidence_us": str(int(last.timestamp()) * 1_000_000), "credit": CREDIT,
            "sources": of, "rule": {"edition": "2025-07-01", "years": list(YEARS), **numbers, "words": words},
            "fuels": fuels(numbers), "plants": plants()}


def encode(table):
    """One line for each fuel, source and sentence, so that a change shows."""
    text = json.dumps(table, ensure_ascii=False, indent=1)
    text = re.sub(r"\{\n\s+(\"name\".*?)\n\s+\}", lambda m: "{" + re.sub(r"\n\s+", " ", m[1]) + "}", text, flags=re.S)
    text = re.sub(r"\[\n\s+((?:\"[^\"]*\",?\s+)+)\]", lambda m: "[" + " ".join(m[1].split()) + "]", text)
    return (text + "\n").encode()


# --- the example of an average kiln

def places(number, digits=0):
    """Half up, with so many decimals."""
    scaled = number * 10 ** digits
    whole = (2 * scaled.numerator + scaled.denominator) // (2 * scaled.denominator)
    return f"{whole // 10 ** digits}.{whole % 10 ** digits:0{digits}d}" if digits else str(whole)


def average(clinker=1_000_000):
    """A plant with one kiln that made so many short tons of clinker with what US dry kilns burned for one in 2023."""
    with BURNED.open(encoding="utf-8", newline="") as f:
        [row] = [r for r in csv.DictReader(f) if r["yearbook"] == r["year"] == "2023" and r["kilns"] == "dry"]
    share = clinker * SHORT_TON / int(row["clinker"])
    each = (("Bituminous", "short tons", int(row["coal"]) / SHORT_TON),
            ("Petroleum Coke", "short tons", int(row["petcoke"]) / SHORT_TON),
            ("Distillate Fuel Oil No. 2", "gallons", int(row["oil"]) * 1000 / GALLON),
            ("Natural gas", "scf", int(row["gas"]) * 1000 / CUBIC_FOOT),
            ("Tires", "short tons", int(row["tires"]) / SHORT_TON),
            ("Municipal Solid Waste", "short tons", int(row["solid"]) / SHORT_TON),
            ("Used Oil", "gallons", int(row["liquid"]) * 1000 / GALLON))
    month = [clinker // 12 + (m < clinker % 12) for m in range(12)]
    return {
        "schema": "fconc.kiln.carbon.v1", "year": "2025", "cement_short_tons": "1100000",
        "kilns": [{
            "name": "average",
            "clinker": [{"month": f"{m + 1:02d}", "short_tons": str(tons), "cao_pct": "65.0", "mgo_pct": "2.0"}
                        for m, tons in enumerate(month)],
            "dust_not_returned": [],
            "raw_materials": [{"name": "kiln feed", "dry_short_tons": "1550000"}],
            "fuels": [{"fuel": name, "unit": unit, "amount": places(amount * share)} for name, unit, amount in each],
        }],
    }


def written(document):
    """One line for each month, quarter and fuel."""
    text = json.dumps(document, ensure_ascii=False, indent=2)
    return re.sub(r"\{\n\s+([^{}\[\]]*?)\n\s+\}", lambda m: "{" + re.sub(r"\n\s+", " ", m[1]) + "}", text) + "\n"


# --- what the command must answer

def reference():
    spec = importlib.util.spec_from_file_location("kiln_carbon", ROOT / "crates/fconc-world/reference/kiln_carbon.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def answers(table):
    of = reference()
    found = {name: of.answer(json.loads((ROOT / "fixtures/kiln_carbon" / name).read_text(encoding="utf-8")), table)
             for name in EXAMPLES}
    return (json.dumps(found, ensure_ascii=False, indent=1) + "\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    for name in ("check", "write", "answers", "average"):
        parser.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.average:
        print(written(average()), end="")
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
    elif args.answers:
        ANSWERS.write_bytes(answers(table))
    elif not args.check:
        parser.error("--check, --write, --answers or --average")
    elif TABLE.read_bytes() != data or ANSWERS.read_bytes() != answers(table):
        print(f"{TABLE.name} or {ANSWERS.name} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['fuels'])} fuels, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
