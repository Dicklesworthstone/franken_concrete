#!/usr/bin/env python3
"""Build archive/twin/market.json: where US cement goes, month by month, and what is made and imported (plan §44.17).

    python3 -I tools/twin/market_table.py --check | --write

The U.S. Geological Survey asks cement makers and importers every month what they shipped, to which state, and how much
clinker they made. Its workbook also holds the Census Bureau's imports by customs district and country, with their
value. This table is the edition for August 2026 (USGS-14), which has every month from January 2025. The workbook is in
the archive as a whole, so nothing is copied out of it: every row names the pages' own row numbers.

A cell is found by the headings of its page and the label of its row, never by position alone. A page that does not
have the headings expected here is refused, and so is a label that names no known place.

`destinations` is what USGS printed. `states` adds up the parts of a state and its portland and blended cement; with
`cement` this table always means those two, without masonry cement. A null is a cell that USGS withheld because it
would show one company's data, and is not zero. `estimated` names the tables where USGS marks a row with an `e`: it
estimated for companies that did not answer, and rounded to three digits. The parts then miss the national total by up
to 500 t.

The survey does not see everything. By USGS's own estimate importers that take no part in it brought in another 1.9
million tons in 2025, many of them into southern Texas. Imports are goods that cleared customs in a district. They
include clinker and white cement, and may be used in another state. `usd_per_t` is their value with freight and
insurance to the port, divided by their tons, before duties. It is not a selling price.
"""

import argparse
from decimal import ROUND_HALF_EVEN, Decimal
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import sys
from xml.etree import ElementTree
import zipfile

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("plant_table", HERE / "plant_table.py")
pt = importlib.util.module_from_spec(spec)
sys.modules["plant_table"] = pt
spec.loader.exec_module(pt)

ROOT, Refusal, CELL = pt.ROOT, pt.Refusal, pt.CELL
TABLE = ROOT / "archive/twin/market.json"
WORKBOOK = ROOT / "archive/first-print/2026-11-30/USGS-14/mis-202608-cemen.xlsx"
DIGEST = "1b3039d2c193495b81f37a4cd70ee47008094a7e524607fcbe14ae0541f79a69"
EDITION, LAST = "August 2026", "2026-08"
SOURCES = {"USGS-14": pt.source(DIGEST, WORKBOOK.name, "tables 1a, 2a, 2b, 2c, 4, 5 and 7",
                                "2026-11-30T00:50:04.302070Z",
                                "https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/"
                                "media/files/mis-202608-cemen.xlsx")}
CREDIT = "U.S. Geological Survey, Mineral Industry Surveys, Cement in August 2026"
LEFT_OUT = {
    "1b": "masonry cement by district of origin", "3": "five-year averages of tables 2a and 2b",
    "6": "white cement imports, which table 5 includes",
}
MONTHS = ("January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November",
          "December")
# The pages of a monthly table: its year, its first month and the heading after its last month.
PAGES = (("2026", 1, "Year–to–date"), ("2025", 1, None), ("2025", 8, "January–December"))
SPAN = [f"{year}-{month:02}" for year, last in (("2025", 12), ("2026", 8)) for month in range(1, last + 1)]
STATES = dict(zip(
    "Alabama|Alaska|Arizona|Arkansas|California|Colorado|Connecticut|Delaware|District of Columbia|Florida|Georgia|"
    "Hawaii|Idaho|Illinois|Indiana|Iowa|Kansas|Kentucky|Louisiana|Maine|Maryland|Massachusetts|Michigan|Minnesota|"
    "Mississippi|Missouri|Montana|Nebraska|Nevada|New Hampshire|New Jersey|New Mexico|New York|North Carolina|"
    "North Dakota|Ohio|Oklahoma|Oregon|Pennsylvania|Rhode Island|South Carolina|South Dakota|Tennessee|Texas|Utah|"
    "Vermont|Virginia|Washington|West Virginia|Wisconsin|Wyoming|Puerto Rico|U.S. Virgin Islands".split("|"),
    "AL AK AZ AR CA CO CT DE DC FL GA HI ID IL IN IA KS KY LA ME MD MA MI MN MS MO MT NE NV NH NJ NM NY NC ND OH OK OR "
    "PA RI SC SD TN TX UT VT VA WA WV WI WY PR VI".split()))
PARTS = re.compile(r", (northern|southern|eastern|western|metropolitan|excluding Chicago|metropolitan Chicago)$")
ABROAD, SHIPPED, WITHHELD = "Foreign countries", "Total shipments", "W"
SUMS = "District subtotal", "U.S. total", "Grand total"
SHORT = {"UAE": "United Arab Emirates"}


class Book:
    """A workbook's sheets by name: {row number: {column letters: (text, the raised letters beside it)}}."""

    def __init__(self, path, digest):
        if not path.exists():
            raise Refusal(f"FCONC-REF-272: {path} is missing")
        if pt.sha256(path) != digest:
            raise Refusal(f"{path} is not the archived file")
        self.zip = zipfile.ZipFile(path)
        self.strings = [self.shared(item) for item in self.xml("xl/sharedStrings.xml")]
        targets = {r.get("Id"): r.get("Target") for r in self.xml("xl/_rels/workbook.xml.rels")}
        rid = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"
        self.parts = {s.get("name"): "xl/" + targets[s.get(rid)].removeprefix("/xl/")
                      for s in self.xml("xl/workbook.xml").find(CELL + "sheets")}

    def xml(self, name):
        return ElementTree.fromstring(self.zip.read(name))

    @staticmethod
    def shared(item):
        """A shared text without its raised letters, and those letters."""
        text, raised = [], []
        for run in item.findall(CELL + "r") or [item]:
            align = run.find(f"{CELL}rPr/{CELL}vertAlign")
            to = raised if align is not None and align.get("val") == "superscript" else text
            to.extend(t.text or "" for t in run.iter(CELL + "t"))
        return " ".join("".join(text).split()), "".join(raised)

    def rows(self, name):
        if name not in self.parts:
            raise Refusal(f"the workbook has no sheet {name}")
        found = {}
        for row in self.xml(self.parts[name]).find(CELL + "sheetData"):
            cells = {}
            for c in row:
                value = c.find(CELL + "v")
                if value is not None:
                    shown = self.strings[int(value.text)] if c.get("t") == "s" else (value.text, "")
                    if shown[0]:
                        cells[c.get("r").rstrip("0123456789")] = shown
            found[int(row.get("r"))] = cells
        return found


def columns(first, count):
    """`count` column letters from `first` on. The survey's pages end long before column Z."""
    return [chr(ord(first) + n) for n in range(count)]


def headed(rows, title, heads, name):
    """The number of the row under the headings, once the page is the one expected."""
    said = rows.get(1, {}).get("A", ("", ""))[0]
    if not re.match(rf"Table {title}\b", said):
        raise Refusal(f"{name} is headed {said!r}, not table {title}")
    for n, want in heads.items():
        got = {k: v[0] for k, v in rows.get(n, {}).items()}
        if got != want:
            raise Refusal(f"{name}, row {n}: the headings are {got}, not {want}")
    return max(heads) + 1


class Cells:
    """Reads tonnes and dollars, and remembers the cells that the workbook does not hold as whole numbers."""

    def __init__(self):
        self.rounded = []

    def number(self, rows, name, n, column):
        shown = rows[n].get(column, ("", ""))[0]
        if shown == WITHHELD:
            return None
        if re.fullmatch(r"[0-9]+", shown):
            return shown
        if re.fullmatch(r"[0-9]+\.[0-9]+", shown):
            whole = str(Decimal(shown).quantize(Decimal(1), ROUND_HALF_EVEN))
            self.rounded.append({"sheet": name, "cell": f"{column}{n}", "stored": shown, "shown": whole})
            return whole
        raise Refusal(f"{name}!{column}{n} is {shown!r}, neither a number nor withheld")


def monthly(book, cells, title, prefix, first_heading, extra=None):
    """{label: {"months": [20 values], "rows": [3 row numbers], "estimated": bool}} of a table on three pages."""
    found = {}
    for page, (year, first, after) in enumerate(PAGES, 1):
        name = f"{prefix}P{page}"
        rows = book.rows(name)
        count = len(MONTHS[first - 1:]) if page == 3 else 8 if page == 1 else 7
        letters = columns("B", count)
        heads = dict(zip(letters, MONTHS[first - 1:]))
        end = chr(ord("B") + count)
        if after:
            heads[end] = after
        if page == 1 and extra:
            heads[chr(ord(end) + 1)] = extra
        top = headed(rows, title, {3: {"A": first_heading, "B": year}, 4: heads}, name)
        again = set()
        for n in sorted(rows):
            row = rows[n]
            if n < top or len(row) < 2 or "A" not in row or row["A"][0] in SUMS[:1]:
                continue
            (label, raised), at = row["A"], SPAN.index(f"{year}-{first:02}")
            if label in again:
                raise Refusal(f"{name}, row {n}: {label!r} comes twice")
            again.add(label)
            kept = found.setdefault(label, {"months": [""] * len(SPAN), "rows": [], "estimated": False})
            for k, letter in enumerate(letters):
                kept["months"][at + k] = cells.number(rows, name, n, letter)
            kept["rows"].append(str(n))
            kept["estimated"] |= "e" in raised
            if page == 1 and extra:
                kept["extra"] = cells.number(rows, name, n, chr(ord(end) + 1))
    for label, kept in found.items():
        if len(kept["rows"]) != len(PAGES) or "" in kept["months"]:
            raise Refusal(f"table {title}: {label!r} is not on all three pages")
    return found


def places(label):
    """The postal codes that a district's name stands for."""
    names = re.split(r", | and ", PARTS.sub("", label))
    if any(name not in STATES for name in names):
        raise Refusal(f"{label!r} names a place this table does not know")
    return [STATES[name] for name in names]


def one_place(label):
    found = places(label)
    if len(found) != 1:
        raise Refusal(f"{label!r} is not one state")
    return found[0]


def added(lists):
    """Month by month, the sum of several rows. None where one of them is withheld."""
    return [None if None in month else str(sum(map(int, month))) for month in zip(*lists, strict=True)]


def year_to_date(months):
    """What the last year's months add up to, the same months a year before, and the change in percent."""
    now = [v for m, v in zip(SPAN, months) if m[:4] == LAST[:4]]
    before = [v for m, v in zip(SPAN, months) if m[:4] < LAST[:4] and m[5:] <= LAST[5:]]
    if None in now or None in before:
        return {"ytd": None, "ytd_a_year_before": None, "change_pct": None}
    now, before = sum(map(int, now)), sum(map(int, before))
    change = (Decimal(100 * (now - before)) / before).quantize(Decimal("0.1"), ROUND_HALF_EVEN) if before else None
    return {"ytd": str(now), "ytd_a_year_before": str(before), "change_pct": None if change is None else f"{change:f}"}


def per_ton(usd, tons):
    return f"{(Decimal(usd) / Decimal(tons)).quantize(Decimal('0.01'), ROUND_HALF_EVEN):f}" if int(tons) else None


def listed(rows, cells, name, top, letters):
    """{country: (tons, dollars, row)} of a page's list by country, whose last line must be its sum."""
    found = {}
    for n in range(top, max(rows) + 1):
        label = rows.get(n, {}).get(letters[0], ("—", ""))[0]
        if label == "—":
            break
        found[label] = (*(cells.number(rows, name, n, k) for k in letters[1:]), str(n))
    total = found.pop("Total", None)
    if total is None or any(sum(int(v[i]) for v in found.values()) != int(total[i]) for i in (0, 1)):
        raise Refusal(f"{name}: the countries do not add up to the total {total}")
    return found, total


def customs(rows, name, top):
    """[(row number, customs district)] down to the line `Total`."""
    found = []
    for n in range(top, max(rows) + 1):
        label = rows.get(n, {}).get("A", ("", ""))[0]
        if label == "Total":
            return found
        found.append((n, label))
    raise Refusal(f"{name} has no line of totals")


def quantity_and_value(rows, cells, name, after, letters):
    """The two lines under `Total`: {column: (tons, dollars)}."""
    said = [re.sub(r"\s", "", rows.get(after + k, {}).get("A", ("", ""))[0]) for k in (1, 2)]
    if said != ["Quantity", "Value(dollars)"]:
        raise Refusal(f"{name}: the lines under the total are {said}")
    return {k: tuple(cells.number(rows, name, after + i, k) for i in (1, 2)) for k in letters}


def imports(book, cells):
    """Table 5: cement and clinker by customs district and country."""
    name, month = "T5P4", LAST_MONTH
    rows = book.rows(name)
    top = headed(rows, "5", {3: {"A": "Customs district", "B": f"{month} total", "C": "Year–to–date",
                                 "D": "Country or locality", "E": "Year–to–date"},
                             4: {"E": "Quantity", "F": "Value (dollars)"}}, name)
    lines = customs(rows, name, top)
    totals = quantity_and_value(rows, cells, name, lines[-1][0] + 1, "BC")
    by_country, total = listed(rows, cells, name, top, "DEF")
    districts = {label: {"customs_district": label, "state": district_state(label), "row": str(n),
                         "month": cells.number(rows, name, n, "B"), "ytd": cells.number(rows, name, n, "C"),
                         "from": {}} for n, label in lines}
    of_month = {}
    for page in (1, 2, 3):
        name = f"T5P{page}"
        rows = book.rows(name)
        letters = sorted(k for k in rows.get(3, {}) if k != "A")
        if letters != columns("B", len(letters)) or not letters:
            raise Refusal(f"{name}: the headings are {rows.get(3)}")
        top = headed(rows, "5", {3: {"A": "Customs district", **{k: rows[3][k][0] for k in letters}}}, name)
        lines = customs(rows, name, top)
        below = quantity_and_value(rows, cells, name, lines[-1][0] + 1, letters)
        for k in letters:
            country = SHORT.get(rows[3][k][0], rows[3][k][0])
            if country not in by_country or country in of_month:
                raise Refusal(f"{name}: {country!r} is not one new country of the year's list")
            of_month[country] = below[k]
            tons = 0
            for n, label in lines:
                if label not in districts:
                    raise Refusal(f"{name}, row {n}: {label!r} is not in the list of customs districts")
                value = cells.number(rows, name, n, k)
                tons += int(value)
                if value != "0":
                    districts[label]["from"][country] = value
            if tons != int(below[k][0]):
                raise Refusal(f"{name}: the districts give {tons} t from {country}, and the line below {below[k][0]}")
    for d in districts.values():
        if sum(map(int, d["from"].values())) != int(d["month"]):
            raise Refusal(f"{d['customs_district']}: the countries do not add up to {d['month']} t")
    months = [sum(int(v[i]) for v in of_month.values()) for i in (0, 1)]
    sums = [sum(int(d[k]) for d in districts.values()) for k in ("month", "ytd")]
    if [str(months[0]), str(months[1])] != list(totals["B"]) or str(sums[0]) != totals["B"][0] or \
            str(sums[1]) != totals["C"][0] or total[:2] != totals["C"]:
        raise Refusal(f"table 5 does not add up: {months}, {sums}, {totals}, {total}")
    return {
        "month": worth(*totals["B"]), "ytd": worth(*totals["C"]),
        "by_country": [{"country": c, "month": worth(*of_month.get(c, ("0", "0"))), "ytd": worth(tons, usd),
                        "row": n} for c, (tons, usd, n) in by_country.items()],
        "by_customs_district": list(districts.values()),
    }


def worth(tons, usd):
    return {"t": tons, "usd": usd, "usd_per_t": per_ton(usd, tons)}


def clinker_imports(book, cells):
    """Table 7: the clinker in table 5."""
    name, month = "T7", LAST_MONTH
    rows = book.rows(name)
    top = headed(rows, "7", {3: {"A": "Customs district", "B": "Canada", "C": "Turkey", "D": f"{month} total",
                                 "E": "Year–to–date", "F": "Country or locality", "G": "Year–to–date"},
                             4: {"G": "Quantity", "H": "Value (dollars)"}}, name)
    lines = customs(rows, name, top)
    totals = quantity_and_value(rows, cells, name, lines[-1][0] + 1, "DE")
    by_country, total = listed(rows, cells, name, top, "FGH")
    districts = [{"customs_district": label, "state": district_state(label), "row": str(n),
                  "month": cells.number(rows, name, n, "D"), "ytd": cells.number(rows, name, n, "E")}
                 for n, label in lines]
    sums = [str(sum(int(d[k]) for d in districts)) for k in ("month", "ytd")]
    if sums != [totals["D"][0], totals["E"][0]] or total[:2] != totals["E"]:
        raise Refusal(f"table 7 does not add up: {sums}, {totals}, {total}")
    return {"month": worth(*totals["D"]), "ytd": worth(*totals["E"]),
            "by_country": [{"country": c, "ytd": worth(tons, usd), "row": n}
                           for c, (tons, usd, n) in by_country.items()],
            "by_customs_district": districts}


def district_state(label):
    """The state of a customs district's seat: `Buffalo, NY`. One district is a territory and one crosses a river."""
    if label in STATES:
        return STATES[label]
    code = label.rpartition(", ")[2]
    if code not in STATES.values():
        raise Refusal(f"the customs district {label!r} has no known state")
    return code


LAST_MONTH = MONTHS[int(LAST[5:]) - 1]


def build(path=WORKBOOK):
    """The table, from the archived workbook only."""
    book, cells = Book(path, DIGEST), Cells()
    kinds = {
        "portland": monthly(book, cells, "2a", "T2A", "Destination"),
        "blended": monthly(book, cells, "2b", "T2B", "Destination", "Type IL YTD"),
        "masonry": monthly(book, cells, "2c", "T2C", "Destination"),
    }
    if len({tuple(k) for k in kinds.values()}) != 1:
        raise Refusal("tables 2a, 2b and 2c do not list the same destinations")
    destinations, by_state = [], {}
    for label in kinds["portland"]:
        rows = {kind: table[label] for kind, table in kinds.items()}
        if label == SHIPPED:
            continue
        state = None if label == ABROAD else one_place(label)
        destinations.append({
            "destination": label, "state": state,
            "estimated": [kind for kind, row in rows.items() if row["estimated"]],
            **{kind: row["months"] for kind, row in rows.items()},
            "type_il_ytd": rows["blended"]["extra"], "rows": {kind: row["rows"] for kind, row in rows.items()},
        })
        if state:
            by_state.setdefault(state, []).append(destinations[-1])
    states = []
    for state in sorted(by_state):
        parts = by_state[state]
        cement = added([p[kind] for p in parts for kind in ("portland", "blended")])
        states.append({"state": state, "destinations": str(len(parts)),
                       "estimated": sorted({kind for p in parts for kind in p["estimated"]}),
                       "cement": cement, **year_to_date(cement), "masonry": added([p["masonry"] for p in parts])})
    if len(states) != 52:
        raise Refusal(f"{len(states)} states, with Washington, D.C., and Puerto Rico, not 52")

    clinker, shipped = monthly(book, cells, "4", "T4", "District"), monthly(book, cells, "1a", "T1A", "District")
    total = {kind: table[SHIPPED] for kind, table in kinds.items()}
    cement = added([total["portland"]["months"], total["blended"]["months"]])

    def district(label, row):
        return {"district": label, "states": places(label), "estimated": row["estimated"], "months": row["months"],
                "rows": row["rows"]}

    return {
        "schema": "fconc.twin.market.v1", "edition": EDITION, "unit": "metric tons",
        "last_evidence_us": pt.micros(SOURCES["USGS-14"]["captured_at"]), "credit": CREDIT, "sources": SOURCES,
        "not_read": LEFT_OUT, "rounded": cells.rounded, "months": SPAN,
        "nation": {
            "cement": cement, **year_to_date(cement),
            **{kind: row["months"] for kind, row in total.items()},
            "type_il_ytd": total["blended"]["extra"],
            "clinker_made": clinker["Grand total"]["months"],
            "shipped_from_us_plants": shipped["U.S. total"]["months"],
            "shipped_from_import_terminals": shipped["Imports"]["months"],
            "rows": {**{kind: row["rows"] for kind, row in total.items()},
                     "clinker_made": clinker["Grand total"]["rows"],
                     "shipped_from_us_plants": shipped["U.S. total"]["rows"],
                     "shipped_from_import_terminals": shipped["Imports"]["rows"]},
        },
        "states": states,
        "destinations": destinations,
        "clinker_made": [district(k, v) for k, v in clinker.items() if k not in SUMS],
        "shipped_from": [district(k, v) for k, v in shipped.items() if k not in (*SUMS, "Imports")],
        "imports": imports(book, cells),
        "clinker_imports": clinker_imports(book, cells),
    }


def encode(table, long=("states", "destinations", "clinker_made", "shipped_from"),
           nested=("imports", "clinker_imports")):
    """One line per row of the lists `long` and of those within `nested`: a change to a row is one line of the diff."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    def lines(rows):
        return "[\n" + ",\n".join(map(line, rows)) + "\n]"

    def section(value):
        parts = (f"{line(k)}:{lines(v) if isinstance(v, list) and isinstance(v[0], dict) else line(v)}"
                 for k, v in value.items())
        return "{" + ",\n".join(parts) + "}"

    return ("{" + ",\n".join(
        f"{line(k)}:{lines(v) if k in long else section(v) if k in nested else line(v)}" for k, v in table.items())
        + "}\n").encode()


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
        print(f"{TABLE} is not what the archived workbook gives; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['states'])} states, {len(table['months'])} months, "
          f"sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
