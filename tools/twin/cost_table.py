#!/usr/bin/env python3
"""Build archive/twin/cost.json: what it costs to make a ton of cement and a yard of concrete (plan §44.59).

    python3 -I tools/twin/cost_table.py --check | --write
    python3 -I tools/twin/cost_table.py [--state XX] [--tons-not-made N]
    python3 -I tools/twin/cost_table.py --extract  # from Census's six files, which --fetch gets

Every fifth year the Economic Census asks each cement plant and ready-mix producer what it sold, bought, burned and
paid. Its tables of 2017 and 2022 are read here for both industries, for the nation and each state (BD-146).

- A `share` is dollars over the industry's sales, both as Census prints them. Sales are at the plant's gate, without
  delivery. `left` is what the listed costs leave: it pays the head office, interest, taxes on income, delivery that was
  not billed, and the owners. It is no profit.
- Dollars a ton come by two ways, and both are shown. The first divides the dollars by the tons of cement that USGS
  counts as made. The second takes the share of USGS's average price. The first is too low if Census missed a plant.
- Rules, written down before the results: no dollars a ton for a year in which the two ways are more than 15% apart; no
  kWh of Census's if they are more than 10% from USGS's; nothing a yard if the cement that USGS says went to ready-mix
  producers makes less than 180 or more than 240 kg in each yard that Census counted. 2022 passes all three, and 2017
  none. So 2017 has shares alone.
- `cement_bought` asks the same of dollars, without any yards. Of the materials that ready-mix producers named to
  Census, so much was cement; that part of all their materials is set against USGS's tons at USGS's price. This was
  looked at after the rules, not before.
- A ton that is not made saves its materials, fuels and electricity, and nothing else is taken to change. `loses` is the
  price less these.
- Census withholds what would show one company. Such a cell is null and is never worked out from the nation's.
- `estimated` is Census's code from 0 to 9 for how much of a number it did not get from the companies and filled in from
  earlier years or the mean of the industry. Its glossary does not say which percentages a code stands for. The higher,
  the more; and what is filled in from a mean makes states look more alike than they are.
"""

import argparse
import csv
from fractions import Fraction
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import re
import sys
import time
import urllib.request
import zipfile

HERE = Path(__file__).resolve().parent


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


sk = _load("stock_table", HERE / "stock_table.py")
pt, ROOT, Refusal, rounded = sk.pt, sk.ROOT, sk.Refusal, sk.rounded
TABLE = ROOT / "archive/twin/cost.json"
ANSWERS = ROOT / "fixtures/twin/cost_answers.json"
ASKED = ({}, {"state": "TX"}, {"state": "NY"}, {"state": "HI"}, {"tons_not_made": "38023"},
         {"state": "CA", "tons_not_made": "1"})
EXTRACT = ROOT / "archive/twin/extract-cost"
FILES, CENSUS, BOUGHT, YARDS, USERS = (EXTRACT / f"{n}.csv" for n in ("files", "census", "bought", "yards", "users"))
POWER, PRICES = ROOT / "archive/twin/extract-energy/power.csv", ROOT / "archive/twin/price.json"
AGENT = "Mozilla/5.0 (compatible; first-print-capture/0.1)"
CREDIT = ("U.S. Census Bureau, 2017 and 2022 Economic Census; U.S. Geological Survey, Minerals Yearbook, Cement. "
          "Computed from their data by this project")
YEARS, SHOWN = ("2017", "2022"), "2022"
INDUSTRIES = {"327310": "cement", "327320": "concrete"}
READY_MIX = "2040575000"
# Census's name of each cost, and ours. Its own `CSTMTOT` is the sum of the first five.
COSTS = {"CSTMPRT": "materials", "CSTFU": "fuels", "CSTELEC": "electricity", "CSTCNT": "work_let_out",
         "CSTRSL": "goods_sold_on", "PAYANN": "pay", "BENEFIT": "benefits", "PCHTT": "other_expenses",
         "RPTOT": "rent", "DPRTOT": "depreciation"}
ITEMS = ("ESTAB", "RCPTOT", *COSTS, "PCHRPR", "CSTMTOT", "PAYANPW", "HOURS", "ELECPCH")
MATERIALS = {"32730020": "cement", "21230000": "sand_and_stone", "32518000": "chemicals", "00970099": "others",
             "00971000": "not_named", "00772000": "all"}
APART, POWER_APART, KG_A_YARD = 15, 10, (180, 240)
STATES = dict(zip(
    "01 02 04 05 06 08 09 10 11 12 13 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40 41 "
    "42 44 45 46 47 48 49 50 51 53 54 55 56".split(),
    "AL AK AZ AR CA CO CT DE DC FL GA HI ID IL IN IA KS KY LA ME MD MA MI MN MS MO MT NE NV NH NJ NM NY NC ND OH OK OR "
    "PA RI SC SD TN TX UT VT VA WA WV WI WY".split()))
MOST_TONS = 1_000_000_000


# --- from Census's files to the extract

def listed():
    with FILES.open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def fetch():
    for row in listed():
        path = sk.stored(row)
        if path.exists():
            continue
        request = urllib.request.Request(row["url"], headers={"User-Agent": AGENT})
        with urllib.request.urlopen(request, timeout=180) as r:
            raw = r.read()
        if hashlib.sha256(raw).hexdigest() != row["sha256"]:
            raise Refusal(f"{row['url']}: Census now serves other bytes than on {row['captured_at'][:10]}")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
        print(f"{path.name}: {len(raw)} bytes")
        time.sleep(4)


def lines_of(raw):
    """The rows of the one table in a file of Census's, its fields by name."""
    with zipfile.ZipFile(io.BytesIO(raw)) as z:
        [name] = [n for n in z.namelist() if n.endswith(".dat")]
        with z.open(name) as f:
            for row in csv.DictReader(io.TextIOWrapper(f, encoding="latin-1", newline=""), delimiter="|"):
                yield {k.lstrip("#"): v for k, v in row.items() if k}


def cell(row, item):
    """A number of Census's in digits, or "" where it is withheld or given as a range."""
    value, flag = row[item].strip(), row.get(f"{item}_F", "").strip()
    if flag:
        return ""
    if not re.fullmatch(r"\d+", value):
        raise Refusal(f"{item} is {value!r}")
    return str(int(value))


def of_nation_or_state(year, row):
    """The code of our industry and the place, or None for any other row."""
    industry, kind = INDUSTRIES.get(row[f"NAICS{year}"]), row["GEOTYPE"]
    if industry is None or kind not in ("01", "02"):
        return None
    return industry, "US" if kind == "01" else STATES[row["ST"]]


def census_rows(year, rows):
    for row in rows:
        if key := of_nation_or_state(year, row):
            # The code for what Census filled in stands where a flag stands elsewhere, beside a zero.
            code = row["RCPTOT_IMP_F"].strip()
            if row["RCPTOT_IMP"].strip() != "0" or not re.fullmatch(r"\d?|[A-Z]", code):
                raise Refusal(f"{year}: the code for what was filled in is {row['RCPTOT_IMP']!r}, {code!r}")
            yield (year, *key, *(cell(row, item) for item in ITEMS), code if code.isdigit() else "")


def bought_rows(year, rows):
    for row in rows:
        if row["GEOTYPE"] == "01" and INDUSTRIES.get(row[f"NAICS{year}"]) == "concrete":
            if row["MATFUEL"] not in MATERIALS:
                raise Refusal(f"{year}: an unknown material {row['MATFUEL']}")
            yield year, MATERIALS[row["MATFUEL"]], cell(row, "MATFUELCOST")


def yard_rows(year, rows):
    """What ready-mix producers sold as ready-mixed concrete: thousands of cubic yards and thousands of dollars."""
    for row in rows:
        if row["GEOTYPE"] == "01" and INDUSTRIES.get(row[f"NAICS{year}"]) == "concrete" \
                and row[f"NAPCS{year}"] == READY_MIX:
            if row["UNITS"] != "490":
                raise Refusal(f"{year}: concrete is counted in unit {row['UNITS']}")
            yield year, cell(row, "NAPCSQSHP"), cell(row, "NAPCSDOL")


def user_rows(year, book):
    """USGS's tons of portland and blended cement by the kind of customer: to ready-mix producers, and all."""
    found = [rows for rows in book.values()
             if "AND TYPE OF CUSTOMER" in " ".join(" ".join(row) for row in rows[:3]).upper()]
    if len(found) != 1:
        raise Refusal(f"{len(found)} tables by customer in the yearbook of {year}")
    [row] = [row for row in found[0] if row and sk.plain(row[0]) == "Total"]
    cells = [x for x in row[1:] if x.strip()]
    yield year, sk.tons(cells[0]), sk.tons(cells[6])


def written(head, rows):
    f = io.StringIO()
    csv.writer(f, lineterminator="\n").writerows([head, *rows])
    return f.getvalue().encode()


def extracted():
    """The bytes of the four extracts, from the stored files."""
    def raw_of(row):
        path = sk.stored(row)
        if not path.exists() or pt.sha256(path) != row["sha256"]:
            raise Refusal(f"{path} is not the stored file; get it with --fetch")
        return path.read_bytes()

    found = {"BASIC": [], "MATFUEL": [], "NAPCSINDPRD": []}
    reader = {"BASIC": census_rows, "MATFUEL": bought_rows, "NAPCSINDPRD": yard_rows}
    for row in listed():
        [kind] = [k for k in reader if row["url"].endswith(f"{k}.zip")]
        found[kind] += reader[kind](row["year"], lines_of(raw_of(row)))
    ma = _load("mis_archive", ROOT / "tools/data_rho/mis_archive.py")
    users = []
    for row in sk.listed():
        if row["year"] in YEARS:
            raw = raw_of(row)
            users += user_rows(row["year"], (ma.xls if raw.startswith(b"\xd0\xcf\x11\xe0") else ma.mis).sheets(raw))
    return (written(("year", "industry", "place", *ITEMS, "ESTIMATED"), sorted(found["BASIC"])),
            written(("year", "material", "thousand_usd"), sorted(found["MATFUEL"])),
            written(("year", "thousand_yards", "thousand_usd"), sorted(found["NAPCSINDPRD"])),
            written(("year", "ready_mix_t", "all_t"), sorted(users)))


# --- from the extract to the table

def read(path):
    with path.open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def usd(row, item):
    """Dollars of a cell that Census prints in thousands, or None where it is withheld."""
    return int(row[item]) * 1000 if row[item] else None


def over(part, whole, places, times=1):
    """`times` part over whole, or None if either is withheld."""
    return None if part is None or whole is None else rounded(Fraction(times * part, whole), places)


def share(row, item):
    return over(usd(row, item), usd(row, "RCPTOT"), 1, 100)


def apart(a, b):
    """By how many percent a is above b."""
    return 100 * (Fraction(a) / Fraction(b) - 1)


def usgs(year, power, prices):
    """Tons of cement made, kWh used for them and the average price before delivery."""
    rows = [r for r in power if r["year"] == year and r["yearbook"] == year and r["kilns"] in ("all", "grinding")]
    if len(rows) != 2:
        raise Refusal(f"{year}: the yearbook has {len(rows)} rows of all kilns and of grinding plants")
    [price] = [Fraction(r["price"]) for r in prices["nation"] if r["year"] == year]
    return sum(int(r["cement"]) for r in rows), sum(int(r["million_kwh"]) * 10**6 for r in rows), price


def tested(year, cement, concrete, made, kwh, price, yards, users, bought):
    """The rules on one year: how far apart the counts are, and what may be used."""
    ways, power = apart(price, Fraction(usd(cement, "RCPTOT"), made)), apart(int(cement["ELECPCH"]) * 1000, kwh)
    kg = Fraction(int(users["ready_mix_t"]), int(yards["thousand_yards"]))
    named = bought["all"] - bought["not_named"]
    paid = Fraction(bought["cement"], named) * bought["all"] * 1000
    return {"year": year, "ways_apart": rounded(ways, 1), "usd_per_t": abs(ways) <= APART,
            "kwh_apart": rounded(power, 1), "kwh": abs(power) <= POWER_APART,
            "cement_kg_per_yard": rounded(kg, 1), "per_yard": KG_A_YARD[0] <= kg <= KG_A_YARD[1],
            "cement_bought": {"census_usd": rounded(paid), "usgs_usd": rounded(int(users["ready_mix_t"]) * price),
                              "apart": rounded(apart(paid, int(users["ready_mix_t"]) * price), 1)}}


def cost_lines(now, before, per):
    """Each cost with its share in both years and what `per` makes of its dollars."""
    out = []
    for item, name in COSTS.items():
        out.append({"cost": name, "share": share(now, item), "share_2017": share(before, item), **per(usd(now, item))})
        if item == "PCHTT":
            out.append({"cost": "repairs_in_other_expenses", "share": share(now, "PCHRPR"),
                        "share_2017": share(before, "PCHRPR"), **per(usd(now, "PCHRPR"))})
    left = [usd(row, "RCPTOT") - sum(usd(row, item) for item in COSTS) for row in (now, before)]
    out.append({"cost": "left", "share": over(left[0], usd(now, "RCPTOT"), 1, 100),
                "share_2017": over(left[1], usd(before, "RCPTOT"), 1, 100), **per(left[0])})
    return out


def rates(row):
    """What the industry paid for an hour of a production worker and for a kWh."""
    return {"usd_per_hour": over(usd(row, "PAYANPW"), int(row["HOURS"]) * 1000 if row["HOURS"] else None, 2),
            "cents_per_kwh": over(usd(row, "CSTELEC"), int(row["ELECPCH"]) * 1000 if row["ELECPCH"] else None, 2, 100)}


def state_row(row):
    return {"state": row["place"], "industry": row["industry"], "places": row["ESTAB"] or None,
            "sales_usd": None if usd(row, "RCPTOT") is None else str(usd(row, "RCPTOT")), **rates(row),
            "shares": {name: share(row, item) for item, name in COSTS.items()}, "estimated": row["ESTIMATED"] or None}


def build(census=CENSUS, bought=BOUGHT, yards=YARDS, users=USERS, power=POWER, prices=PRICES):
    rows = {(r["year"], r["industry"], r["place"]): r for r in read(census)}
    power, prices = read(power), json.loads(prices.read_text(encoding="utf-8"))
    checks, by_year = [], {}
    for year in YEARS:
        [sold], [used] = ([r for r in read(path) if r["year"] == year] for path in (yards, users))
        paid = {r["material"]: int(r["thousand_usd"]) for r in read(bought) if r["year"] == year}
        counted = usgs(year, power, prices)
        nation = [rows[year, industry, "US"] for industry in ("cement", "concrete")]
        checks.append(tested(year, *nation, *counted, sold, used, paid))
        by_year[year] = (*counted, sold, paid)
    if not all(checks[-1][k] for k in ("usd_per_t", "kwh", "per_yard")):
        raise Refusal(f"{SHOWN} fails a rule: {checks[-1]}")
    (made, kwh, price, sold, paid), many = by_year[SHOWN], int(by_year[SHOWN][3]["thousand_yards"]) * 1000
    cement, concrete = ([rows[y, name, "US"] for y in (SHOWN, "2017")] for name in ("cement", "concrete"))
    sales = usd(cement[0], "RCPTOT")

    def ton(dollars):
        return {"usd_per_t": [rounded(Fraction(dollars, made), 2), rounded(Fraction(dollars, sales) * price, 2)]}

    def yard(dollars):
        return {"usd_per_yard": rounded(Fraction(dollars, many), 2)}

    saved = sum(usd(cement[0], item) for item in ("CSTMPRT", "CSTFU", "CSTELEC"))
    saves = [Fraction(s) for s in ton(saved)["usd_per_t"]]
    named = paid["all"] - paid["not_named"]
    states = [state_row(rows[SHOWN, name, place]) for place in sorted(STATES.values())
              for name in INDUSTRIES.values() if (SHOWN, name, place) in rows]
    return {
        "schema": "twin-cost/1", "last_evidence_us": str(pt.micros(max(r["captured_at"] for r in listed()))),
        "credit": CREDIT, "sources": sources(), "year": SHOWN,
        "cement": {"places": cement[0]["ESTAB"], "sales_usd": str(sales), "made_t": str(made),
                   "price_usd_per_t": rounded(price, 2), "kwh_per_t": rounded(Fraction(kwh, made), 1),
                   **rates(cement[0]), "estimated": cement[0]["ESTIMATED"], "costs": cost_lines(*cement, ton)},
        "not_made": {"price_usd_per_t": rounded(price, 2), "saves_usd_per_t": [rounded(s, 2) for s in saves],
                     "loses_usd_per_t": [rounded(price - s, 2) for s in reversed(saves)]},
        "concrete": {"places": concrete[0]["ESTAB"], "sales_usd": str(usd(concrete[0], "RCPTOT")),
                     "yards": str(many), "price_usd_per_yard": over(usd(sold, "thousand_usd"), many, 2),
                     "yards_per_hour": rounded(Fraction(many, int(concrete[0]["HOURS"]) * 1000), 2),
                     **rates(concrete[0]), "estimated": concrete[0]["ESTIMATED"],
                     "costs": cost_lines(*concrete, yard),
                     "materials": [{"material": m, "share": rounded(Fraction(100 * paid[m], named), 1)}
                                   for m in MATERIALS.values() if m not in ("not_named", "all")]},
        "states": states,
        "checks": {"rules": {"ways_apart": str(APART), "kwh_apart": str(POWER_APART),
                             "cement_kg_per_yard": [str(k) for k in KG_A_YARD]}, "years": checks}}


def sources():
    base = "https://www2.census.gov/programs-surveys/economic-census/data"
    return {"CEN-05..07": {"url": base, "captured_at": max(r["captured_at"] for r in listed()),
                           "files": sk.digest(FILES, CENSUS, BOUGHT, YARDS)},
            "USGS-05": {"url": "https://www.usgs.gov/centers/national-minerals-information-center/"
                               "cement-statistics-and-information",
                        "captured_at": max(r["captured_at"] for r in sk.listed()),
                        "files": sk.digest(sk.FILES, USERS, POWER, PRICES)}}


def answer(table, state=None, tons_not_made=None):
    """What `fconc twin cost` shows: the nation's costs, the states or the one asked for, and what some tons cost."""
    states = [r for r in table["states"] if state in (None, r["state"])]
    if not states:
        raise Refusal(f"Census has no cement plant or ready-mix producer in {state!r}")
    asked = None
    if tons_not_made is not None:
        if not re.fullmatch(r"[1-9]\d*", tons_not_made) or int(tons_not_made) > MOST_TONS:
            raise Refusal(f"{tons_not_made!r} is not a whole number from 1 to {MOST_TONS}")
        asked = {"tons": tons_not_made, **{
            f"{does}_usd": [rounded(int(tons_not_made) * Fraction(x)) for x in table["not_made"][f"{does}_usd_per_t"]]
            for does in ("saves", "loses")}}
    return {"cement": table["cement"], "not_made": {**table["not_made"], "asked": asked},
            "concrete": table["concrete"], "states": states}


def answers(table):
    found = [{"args": [w for name, value in asked.items() for w in (f"--{name.replace('_', '-')}", value)],
              "data": answer(table, **asked)} for asked in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def encode(table):
    """One line for each cost and state, so that a change is easy to see."""
    text = json.dumps(table, ensure_ascii=False)
    for start in ('{"cost": ', '{"material": ', '{"state": ', '{"year": ', '"cement": {', '"not_made": ',
                  '"concrete": {', '"states": ', '"checks": ', '"sources": ', '"credit": '):
        text = text.replace(start, "\n" + start)
    return ("\n".join(line.rstrip() for line in text.split("\n")) + "\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    for name in ("check", "write", "extract", "fetch"):
        parser.add_argument(f"--{name}", action="store_true")
    parser.add_argument("--state", metavar="XX")
    parser.add_argument("--tons-not-made", metavar="N")
    args = parser.parse_args()
    if args.fetch:
        fetch()
        return 0
    if args.extract:
        for path, data in zip((CENSUS, BOUGHT, YARDS, USERS), extracted()):
            path.write_bytes(data)
        return 0
    if not (args.check or args.write):
        table = json.loads(TABLE.read_text(encoding="utf-8"))
        print(json.dumps({**answer(table, args.state, args.tons_not_made), "checks": table["checks"]},
                         ensure_ascii=False, indent=1))
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(answers(table))
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != answers(table):
        print(f"{TABLE} or {ANSWERS.name} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    digest = hashlib.sha256(data).hexdigest()
    print(f"{TABLE.relative_to(ROOT)}: {len(table['states'])} rows of states, sha256 {digest}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
