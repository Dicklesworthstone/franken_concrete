#!/usr/bin/env python3
"""Build archive/twin/trends.json: prices, construction spending and Canada, month by month (plan §44.17).

    python3 -I tools/twin/trends_table.py --check | --write

Three archived sources, each as one release showed it:

- `prices`: BLS's producer price indexes of cement and concrete products from January 2024. Titles and index bases come
  from BLS's detailed report for October 2026, whose five months must agree with the series except where BLS revised
  one. An index is no price: it compares a month with its base.
- `construction`: the Census Bureau's value of construction put in place, for each owner and kind of work it prints.
  These are dollars, not adjusted for prices, so more spending need not mean more concrete.
- `canada_sales` and `canada_rail`: Statistics Canada's sales of cement and ready-mix concrete by province, in dollars,
  and the tons of cement that railways loaded.

Rows are found by series id, vector or label, never by position alone. A null is a month without a published value, and
`quality` says why, in Statistics Canada's own symbols: x withheld for confidentiality, F too unreliable to publish.
"""

import argparse
from decimal import ROUND_HALF_EVEN, Decimal
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("market_table", HERE / "market_table.py")
mt = importlib.util.module_from_spec(spec)
sys.modules["market_table"] = mt
spec.loader.exec_module(mt)
pt, ROOT, Refusal = mt.pt, mt.ROOT, mt.Refusal

TABLE = ROOT / "archive/twin/trends.json"
STATCAN = "https://www150.statcan.gc.ca/t1/wds/rest/getDataFromVectorsAndLatestNPeriods"
SOURCES = {
    "BLS-01..08": pt.source(
        "caca89b53658348eb12bd15137137b136d04ae6278d9d2293a35e27788c0759d", "bls_v1_ppi_2024_2026.json",
        "Results.series", "2026-12-22T15:50:33.221088Z", "https://api.bls.gov/publicAPI/v1/timeseries/data/"),
    "BLS-REPORT": pt.source(
        "e3ae7dec8145158337babcd71925be9a17d270f0afa31b21e331059f628f7e7a", "ppi-detailed-report-october-2026.xlsx",
        "Table 9", "2026-12-06T14:54:15.259035Z",
        "https://www.bls.gov/ppi/detailed-report/ppi-detailed-report-october-2026.xlsx"),
    "CEN-08": pt.source(
        "fc39f533221e43a82152181abe171027259ee1c7b0daa9daee59e39d5366f7d8", "release.xlsx", "Table1, Table2 and Table3",
        "2026-12-01T16:18:33.681749Z", "https://www.census.gov/construction/c30/xlsx/release.xlsx"),
    "CA-01": pt.source(
        "fbaef437194b9ab9be2fb43d5dec35ae2dcd726756b3648d8a3c9d4a5caeac95", "statcan_CA-01_latest36.json",
        "vector 803591 of table 16-10-0048-01", "2026-12-22T15:50:34.175539Z", STATCAN),
    "CA-02": pt.source(
        "98b194c73a9c0c7e460ac2246131526f5260126a2f309d039c5c692d55b78c0b", "statcan_CA-02_latest36.json",
        "seven vectors of table 16-10-0048-01", "2026-12-22T15:50:35.045143Z", STATCAN),
    "CA-10": pt.source(
        "b4fb8d8f32780003954d18daea5ae78e913481fcff0d733773a72b8e44a8cf98", "statcan_CA-10_latest36.json",
        "three vectors of table 23-10-0216-01", "2026-12-22T15:50:35.794762Z", STATCAN),
}
FOLDER = {"BLS-01..08": "BLS-01..08_14", "BLS-REPORT": "BLS-01..08_14"}
FILES = {name: ROOT / "archive/first-print" / s["captured_at"][:10] / FOLDER.get(name, name) / s["sha256"] / s["file"]
         for name, s in SOURCES.items()}
CREDIT = [
    "U.S. Bureau of Labor Statistics, Producer Price Index",
    "U.S. Census Bureau, Construction Spending, December 1, 2026",
    "Adapted from Statistics Canada, Monthly Survey of Manufacturing (table 16-10-0048-01) and Railway carloadings "
    "(table 23-10-0216-01), October 2026. This does not constitute an endorsement by Statistics Canada of this "
    "product.",
]
LEFT_OUT = {
    "WPU1321": "sand, gravel and crushed stone, which belong to the aggregates plan",
    "803590, 806350, 806810": "cement sales of Newfoundland and Labrador, Manitoba and Saskatchewan: never available",
}
PRICES = ("WPU1322", "WPU13220161", "WPU133", "WPU1331", "WPU1332", "WPU1333", "WPU1334", "WPU1335")
REPORTED = ("June 2026", "July 2026", "Aug. 2026", "Sept. 2026", "Oct. 2026")
CEMENT, READY_MIX, ALL = "cement", "ready-mix concrete", "cement and concrete products"
# {vector: (coordinate, place, product)}; tools/week1/capture.py names the members of the two tables.
SALES = {
    "CA-02": {805430: ("5.1.1.182", "Quebec", CEMENT), 805431: ("5.1.1.183", "Quebec", READY_MIX),
              805889: ("6.1.1.181", "Ontario", ALL), 805890: ("6.1.1.182", "Ontario", CEMENT),
              805891: ("6.1.1.183", "Ontario", READY_MIX), 807271: ("9.1.1.183", "Alberta", READY_MIX),
              807733: ("10.1.1.183", "British Columbia", READY_MIX)},
    "CA-01": {803591: ("1.1.1.183", "Newfoundland and Labrador", READY_MIX)},
}
RAIL = {74911: ("1.48.2", "Canada"), 783548: ("2.48.2", "Eastern division"), 783691: ("3.48.2", "Western division")}
QUALITY = {0: "", 1: "..", 3: "A", 4: "B", 5: "C", 6: "D", 7: "E", 8: "F"}
SECTIONS = {"Total Construction": "all", "Total Private Construction": "private",
            "Total Public Construction": "public"}
SPENT = ["2026-10", "2026-09", "2026-08", "2026-07", "2026-06", "2025-10"]
KIND = "Type of Construction"


def run_of_months(last, count):
    """`count` months in a row up to `last`, as YYYY-MM."""
    end = int(last[:4]) * 12 + int(last[5:]) - 1
    return [f"{n // 12}-{n % 12 + 1:02}" for n in range(end - count + 1, end + 1)]


def change(now, before):
    """Percent to one decimal."""
    return str((100 * (Decimal(now) / Decimal(before) - 1)).quantize(Decimal("0.1"), ROUND_HALF_EVEN) + 0)


def document(name):
    path = FILES[name]
    if not path.exists():
        raise Refusal(f"FCONC-REF-272: {path} is missing")
    if pt.sha256(path) != SOURCES[name]["sha256"]:
        raise Refusal(f"{path} is not the archived file")

    def unique(pairs):
        if len(dict(pairs)) != len(pairs):
            raise Refusal(f"FCONC-REF-175: a repeated key in {path}")
        return dict(pairs)
    return json.loads(path.read_bytes(), object_pairs_hook=unique, parse_float=Decimal)


def book(name):
    return mt.Book(FILES[name], SOURCES[name]["sha256"])


def base(other):
    """The month that an index calls 100; BLS writes it as 06/89 where it is not 1982."""
    if other is None:
        return "1982 = 100"
    month, year = int(other[:2]), int(other[3:])
    return f"{mt.MONTHS[month - 1]} {year + (1900 if year > 26 else 2000)} = 100"


def titles(rows):
    """{series id: (title, index base, {month: index})} of the report's group 13."""
    heads = {k: v[0] for k, v in rows.get(5, {}).items()}
    if heads != dict(zip("CDFGHIJ", ("Group code", "Item code", *REPORTED))) or "1982=100" not in rows[2]["B"][0]:
        raise Refusal(f"BLS's Table 9 is headed {heads}")
    found = {}
    for cells in rows.values():
        row = {k: v[0] for k, v in cells.items()}
        if row.get("C") != "13" or "D" not in row:
            continue
        key = "WPU13" + row["D"]
        if key in found:
            raise Refusal(f"BLS's Table 9 shows {key} twice")
        index = {month: str(Decimal(row[c]).quantize(Decimal("0.001"))) for month, c in zip(SPENT[4::-1], "FGHIJ")
                 if re.fullmatch(r"\d+(\.\d+)?", row.get(c, ""))}
        found[key] = (row["B"], base(row.get("E")), index)
    return found


def prices():
    said, told = document("BLS-01..08"), titles(book("BLS-REPORT").rows("Table 9"))
    if said["status"] != "REQUEST_SUCCEEDED":
        raise Refusal(f"BLS answered {said['status']}")
    months, rows = run_of_months("2026-11", 35), []
    for series in said["Results"]["series"]:
        key = series["seriesID"]
        if key in LEFT_OUT:
            continue
        points = {f"{p['year']}-{p['period'][1:]}": p for p in series["data"]}
        if sorted(points) != months or len(series["data"]) != len(months):
            raise Refusal(f"{key} does not have the months {months[0]} to {months[-1]} once each")
        index = [points[m]["value"] for m in months]
        if not all(re.fullmatch(r"\d+\.\d{3}", value) for value in index):
            raise Refusal(f"{key} holds an index that is no number with three decimals")
        preliminary = [m for m in months if any(f.get("code") == "P" for f in points[m]["footnotes"])]
        title, base, reported = told[key]
        rows.append({"series_id": key, "title": title, "base": base, "change_pct": change(index[-1], index[-13]),
                     "preliminary": preliminary,
                     "revised_since_october": [m for m in reported if reported[m] != points[m]["value"]],
                     "index": index})
    if tuple(r["series_id"] for r in rows) != PRICES:
        raise Refusal(f"BLS's answer holds {[r['series_id'] for r in rows]}")
    return {"unit": "index, not dollars", "months": months, "rows": rows}


def spending(rows, title, heads):
    """{(owner, kind of work): (row number, {column: value})} of one of the release's tables."""
    if not rows[1]["A"][0].startswith(title) or {k: v[0] for k, v in rows.get(5, {}).items()} != heads:
        raise Refusal(f"the Census Bureau's {title} has other headings")
    owner, found = None, {}
    for n, cells in rows.items():
        label = cells.get("A", ("",))[0]
        if n <= 5 or "B" not in cells:
            continue
        owner = SECTIONS.get(label, owner)
        key = owner, "Total" if label in SECTIONS else label
        if owner is None or key in found:
            raise Refusal(f"{title}, row {n}: {label!r} is out of place")
        found[key] = n, {k: v[0] for k, v in cells.items() if k != "A"}
    if {owner for owner, _ in found} != set(SECTIONS.values()):
        raise Refusal(f"{title} lacks an owner")
    return found


def whole(text):
    if not re.fullmatch(r"\d+", text):
        raise Refusal(f"{text!r} is no whole number of dollars")
    return text


def construction():
    pages = book("CEN-08")
    named = dict(zip("BCDEFG", ("Oct 2026", "Sep 2026", "Aug 2026", "Jul 2026", "Jun 2026", "Oct 2025")))
    # The newest three months carry a raised letter, which the reader takes off: p preliminary, r revised.
    rate = spending(pages.rows("Table1"), "Table 1. Value of Construction Put in Place",
                    {"A": KIND, **named, "H": "Sep 2026", "I": "Oct 2025"})
    month = spending(pages.rows("Table2"), "Table 2. Value of Construction Put in Place",
                     {"A": KIND, **named, "H": "Oct 2026", "I": "Oct 2025", "J": "Percent change"})
    spread = spending(pages.rows("Table3"), "Table 3. Coefficients of Variation", {
        "A": KIND, "B": "Monthly estimate", "C": "Year-to-date estimate", "D": "Year-to-date change",
        "E": "Month-to-month change", "F": "Month-to-month change from prev. year"})
    if not list(rate) == list(month) == list(spread):
        raise Refusal("the Census Bureau's three tables do not have the same rows")
    rows = []
    for (owner, kind), (n, cells) in month.items():
        adjusted, error = rate[owner, kind], spread[owner, kind]
        ytd, before = whole(cells["H"]), whole(cells["I"])
        rows.append({
            "owner": owner, "kind": kind, "ytd": ytd, "ytd_a_year_before": before, "change_pct": change(ytd, before),
            "error_pct": None if error[1]["B"] == "NA" else str(Decimal(error[1]["B"]).quantize(Decimal("0.1"))),
            "month": [whole(cells[c]) for c in "GFEDCB"], "annual_rate": [whole(adjusted[1][c]) for c in "GFEDCB"],
            "rows": [adjusted[0], n, error[0]]})
    return {"unit": "million US dollars", "months": SPENT[::-1], "preliminary": ["2026-10"], "rows": rows}


def vectors(name, wanted, scale):
    """{vector: (values, quality symbols)} over 36 months, for the vectors `wanted`, {vector: (coordinate, ...)}."""
    months, found = run_of_months("2026-10", 36), {}
    for item in document(name):
        said = item["object"]
        vector = said["vectorId"]
        if vector not in wanted:
            continue
        if (item["status"] != "SUCCESS" or vector in found
                or said["coordinate"] != wanted[vector][0] + ".0" * (9 - wanted[vector][0].count("."))):
            raise Refusal(f"{name}: vector {vector} is not the series expected")
        points = {p["refPer"][:7]: p for p in said["vectorDataPoint"]}
        if sorted(points) != months or len(said["vectorDataPoint"]) != 36:
            raise Refusal(f"{name}: vector {vector} does not have 36 months once each")
        values, quality = [], []
        for month in months:
            p = points[month]
            symbol = "x" if p["securityLevelCode"] else QUALITY.get(p["statusCode"])
            value = None if p["value"] is None else Decimal(p["value"])
            if (symbol is None or (value is None) != (symbol in ("x", "..", "F")) or p["symbolCode"] != 0
                    or value is not None and (value < 0 or value != int(value) or p["scalarFactorCode"] != scale)):
                raise Refusal(f"{name}: vector {vector}, {month}: value {value} with symbol {symbol!r}")
            values.append(None if value is None else str(int(value)))
            quality.append(symbol)
        found[vector] = values, quality
    if set(found) != set(wanted):
        raise Refusal(f"{name} lacks vectors {sorted(set(wanted) - set(found))}")
    return {v: found[v] for v in wanted}


def build():
    sales, rail = [], []
    for name, wanted in SALES.items():
        for vector, (values, quality) in vectors(name, wanted, 3).items():
            _, place, product = wanted[vector]
            sales.append({"place": place, "product": product, "vector": str(vector), "sales": values,
                          "quality": quality})
    for vector, (values, quality) in vectors("CA-10", RAIL, 0).items():
        if set(quality) != {""}:
            raise Refusal(f"CA-10: vector {vector} has quality symbols")
        rail.append({"place": RAIL[vector][1], "vector": str(vector),
                     "change_pct": change(values[-1], values[-13]), "tons": values})
    months = run_of_months("2026-10", 36)
    return {
        "schema": "fconc.twin.trends.v1",
        "last_evidence_us": max(pt.micros(s["captured_at"]) for s in SOURCES.values()), "credit": CREDIT,
        "sources": SOURCES, "not_read": LEFT_OUT, "prices": prices(), "construction": construction(),
        "canada_sales": {"unit": "thousand Canadian dollars", "months": months, "rows": sales},
        "canada_rail": {"unit": "metric tons", "months": months, "rows": rail},
    }


def encode(table):
    return mt.encode(table, (), ("prices", "construction", "canada_sales", "canada_rail"))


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
        print(f"{TABLE} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['prices']['rows'])} price series, "
          f"{len(table['construction']['rows'])} lines of construction, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
