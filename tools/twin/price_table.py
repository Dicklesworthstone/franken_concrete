#!/usr/bin/env python3
"""Build archive/twin/price.json: what a ton of cement sold for before delivery, by district and year (plan §44.35).

    python3 -I tools/twin/price_table.py --check | --write
    python3 -I tools/twin/price_table.py [--district NAME] [--year YYYY]
    python3 -I tools/twin/price_table.py --extract  # from USGS's workbooks, which stock_table.py --fetch gets

USGS asks every cement plant and importer once a year what it shipped to final customers and what that was worth at the
mill. Table 11 of its yearbooks prints tons, dollars and dollars per ton by district for two years, and table 5 prints
how much clinker the kilns made and how much they could have made. 20 yearbooks, for 2004 to 2023, are read here
(BD-122).

- `price` is USGS's average in dollars of the year per metric ton: portland and blended cement, gray and white, in bulk
  and in bags, without delivery to the customer. No price of masonry cement is in it. Where a district of today was
  several rows, it is their mean by tons. The last yearbook that prints a year counts.
- It is no price list. USGS calls it an indicator, good to half a dollar or a dollar at best. A district is where the
  seller's plant or terminal stands, not where the cement went. Imported cement is in a district's numbers, at the
  terminal's price, where USGS could tell the district: in southern Texas at least two fifths of the tons of 2023 were
  not made there. `Importers` are those that it could put in no district.
- `rounded`: the dollars have three digits or fewer. USGS mostly prints them so where a part of them is estimated.
- `use` is clinker made over `capacity`, in percent. The capacity is USGS's "apparent annual capacity": what the kilns
  could make in a year without the days of routine maintenance that the plants reported. A kiln that ran for one day
  counts for the year, and an idle one if it could start within six months. Table 5 is printed for one year only, so
  2003 has none. The nation's use is the percentage that USGS prints, since its capacity is rounded.
- Withheld rows: four times USGS printed a row's numbers with those of a neighbor. The next yearbook has both as one
  district, so no number of this table depends on them.
- `at_odds`: rows in which USGS's numbers contradict each other, with the one that is `used`. A price is listed if the
  value over the tons is more than a dollar from the printed average. The average is used: with those of 2007 the rows
  give the nation's average, and with the values they do not. So `value` is doubtful there. A capacity is listed if the
  clinker over it is more than a point from the printed percentage. For one of them USGS printed the right number in the
  next yearbook, and said that the percentage had been right. Elsewhere the capacity that is nearer to the kilns' daily
  capacity times the days without maintenance is used: the printed one, or the one that the percentage asks for. For
  southern Texas in 2023 that keeps the printed one, but nothing really decides it: its use was 72 or 74 percent.
- `freight_from_sea`: what it costs, in dollars of 2024 per ton, to bring cement from the seaport that can do it for
  least to the district's plants, as a mean over them. It is worked out as `route_table.py` does, with its rates and its
  faults: trucks and barges at grain's rates, barges upstream at the rate for downstream, no charge of a terminal. Where
  that table has no way to a plant's own county, a truck goes on from the nearest county that has one.
- `off_mean`: how far the district's price was from the mean of the 18 districts of the 48 states, in percent, as a mean
  over all years, over 2003 to 2012, and since. For many districts the two differ widely.

`checks` sets the table beside other numbers and asks three questions of it. An effect stands with its standard error;
`error_by_year` lets all districts of a year go together, and `error_by_district` all years of a district. `without` and
`with` are the errors in percent for what was left out in turn, if the rule is not used and if it is.
- `index`: the change of USGS's average for the nation from year to year, and that of the producer price index for
  hydraulic cement (BLS, WPU1322, mean of twelve months), which asks other questions of a sample of plants.
- `total`: how far the rows are from USGS's total.
- `revised`: how far a price moved when the next yearbook printed it again. The last year has not had that yet.
- `sea`: are districts dearer where cement from the sea would cost more to bring? In the mean of all years they are:
  `per_ten_dollars` is the percentage for ten dollars of freight more. `years` has it for each year: little in 2005 to
  2007, when kilns were fullest, and most in 2010 to 2013. The pattern was seen in this very table before it was tested,
  there are 18 districts, plants also stand farther apart inland, and the price near the sea is partly that of imported
  cement. So this does not prove that imports hold prices down.
- `pull`: how long does a district stay dear? Its distance from the mean of the 18 shrinks by the part `shrinks` in so
  many years. A single odd number would look like that too, so `skipped` lets a year pass between the distance and the
  change. Changes over five years overlap, so `error_by_district` is the one to trust. For a district that was left out
  the rule helps only a little.
- `full_kilns`: do prices rise faster where kilns are fuller? `districts` sets each district's change against its use,
  both less the mean of all districts in that year. Over one year next to nothing is seen, over three years something,
  and years that were left out are hardly predicted better. `nation` sets the change of the nation's price in the next
  year against its use: with ten points more it rose faster, in 19 years of which three were one crash.
"""

import argparse
import csv
from decimal import Decimal, ROUND_HALF_UP
from fractions import Fraction
import hashlib
import importlib.util
import io
import json
import math
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


sk = _load("stock_table", HERE / "stock_table.py")
rt = _load("route_table", HERE / "route_table.py")
pt, ROOT, Refusal, rounded = sk.pt, sk.ROOT, sk.Refusal, sk.rounded
TABLE = ROOT / "archive/twin/price.json"
ANSWERS = ROOT / "fixtures/twin/price_answers.json"
ASKED = ({}, {"district": "Kansas"}, {"year": "2009"}, {"district": "Importers", "year": "2023"})
EXTRACT = ROOT / "archive/twin/extract-price"
SOLD, KILNS, INDEX = (EXTRACT / name for name in ("sold.csv", "kilns.csv", "index.csv"))
INDEX_FILES = sorted(EXTRACT.glob("wpu1322_*.json"))
CREDIT = ("U.S. Geological Survey, Minerals Yearbook, Cement; U.S. Bureau of Labor Statistics, producer price index "
          "WPU1322; freight as in archive/twin/route.json. Computed from their data by this project")
OTHERS = {"Alaska and Hawaii": "Alaska and Hawaii", "Importers": "Importers",
          "Independent importers, n.e.c.": "Importers"}
NATION, NAMES = "United States", [*sk.DISTRICTS, "Alaska and Hawaii", "Importers"]
FIRST, LAST = 2003, 2023
# The yearbook of 2013 says that the capacity of 2012 "should have read 4,880 instead of the 3,830".
CORRECTED = {("2012", "Iowa, Nebraska, South Dakota"): 4_880_000}
CAPTURED = "2026-12-25T02:44:34Z"  # the last file of the index; the yearbooks came an hour before
# Ports of archive/twin/route.json on an ocean or its bays; cement comes to its others by lake or over land. It lacks
# Baltimore and Mobile, which customs name too.
SEAPORTS = ("Boston, MA", "Charleston, SC", "Galveston, TX", "Houston, TX", "Los Angeles, CA", "Miami, FL",
            "New Orleans, LA", "New York, NY", "Norfolk, VA", "Philadelphia, PA", "Port Arthur, TX", "Portland, ME",
            "Portland, OR", "Providence, RI", "San Francisco, CA", "Savannah, GA", "Seattle, WA", "Tampa, FL",
            "Wilmington, NC")


# --- from the workbooks to the extract

def sheet(book, *words):
    """The one sheet that has all these words in its title."""
    return {n: rows for n, rows in book.items() if all(w in " ".join(" ".join(r) for r in rows[:3]) for w in words)}


def whole(text, unit=1000):
    """A number of the workbook times `unit`, or "" where USGS withheld it."""
    text = text.strip()
    if text == "W":
        return ""
    return 0 if text in ("", "--") else int((Decimal(text) * unit).quantize(Decimal(1), ROUND_HALF_UP))


def name_of(label):
    """Today's district of a row, or what USGS puts beside the districts; None for its sums and Puerto Rico."""
    return sk.district_of(label) or OTHERS.get(label)


def rows_of(year, book, words, title, heads):
    """(label, the cells under each of these heads) of a table's rows with numbers, up to USGS's total."""
    rows, above = sk.table_of(sheet(book, *words), title)
    at = [j for word, many in heads for j in sk.columns(above, word, many)]
    for row in rows:
        label = sk.plain(row[0]) if row else ""
        cells = [row[j] if j < len(row) else "" for j in at]
        if not re.search(r"\d|W", "".join(cells)):
            continue
        ends = label in ("Total", "Total or average")
        if not ends and name_of(label) is None:
            raise Refusal(f"{title} of {year}: an unknown row {label!r}")
        yield label, cells
        if ends:
            return
    raise Refusal(f"{title} of {year} has no total")


def extracted():
    """The bytes of the three extracts, from the stored workbooks and BLS's answers."""
    ma = _load("mis_archive", ROOT / "tools/data_rho/mis_archive.py")
    sold, kilns = [("yearbook", "row", "year", "tons", "dollars", "cents_per_ton")], [
        ("yearbook", "row", "kilns", "daily", "maintenance", "capacity", "made", "use")]
    for file in sk.listed():
        path, year = sk.stored(file), int(file["year"])
        if not path.exists() or pt.sha256(path) != file["sha256"]:
            raise Refusal(f"{path} is not the stored file; get it with tools/twin/stock_table.py --fetch")
        raw = path.read_bytes()
        book = (ma.xls if raw.startswith(b"\xd0\xcf\x11\xe0") else ma.mis).sheets(raw)
        for label, cells in rows_of(year, book, ["BY DISTRICT"], "SHIPPED",
                                    [("quantity", 2), ("total", 2), ("average", 2)]):
            for i in (0, 1):
                sold.append((year, label, year - 1 + i, whole(cells[i]), whole(cells[2 + i]), whole(cells[4 + i], 100)))
        for label, cells in rows_of(year, book, [], "CLINKER CAPACITY AND PRODUCTION",
                                    [("number of kilns", 1), ("daily", 1), ("maintenance", 1), ("apparent", 1),
                                     ("production", 1), ("utilized", 1)]):
            kilns.append((year, label, *(whole(c, unit) for c, unit in zip(cells, (1, 1000, 10, 1000, 1000, 10)))))
    index = {}
    for path in INDEX_FILES:
        [series] = json.loads(path.read_text(encoding="utf-8"))["Results"]["series"]
        if series["seriesID"] != "WPU1322":
            raise Refusal(f"{path.name} holds another series")
        for r in series["data"]:
            if index.setdefault((r["year"], r["period"]), r["value"]) != r["value"]:
                raise Refusal(f"{path.name}: two values for {r['year']} {r['period']}")
    found = []
    for rows in (sold, kilns, [("year", "month", "index"), *((y, m[1:], v) for (y, m), v in sorted(index.items()))]):
        f = io.StringIO()
        csv.writer(f, lineterminator="\n").writerows(rows)
        found.append(f.getvalue().encode())
    return found


# --- from the extract to the table

def read(path):
    with path.open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def digits(number):
    """How many digits of a whole number come before its last zeros."""
    return len(str(number).rstrip("0"))


def merged(rows, year):
    """{district: (tons, dollars, price, rounded)} of one yearbook for one year, without those with a withheld row."""
    found, gone = {}, set()
    for r in rows:
        if int(r["year"]) != year:
            continue
        name = NATION if r["row"].startswith("Total") else name_of(r["row"])
        if not r["tons"]:
            gone.add(name)
            continue
        t, v, c = int(r["tons"]), int(r["dollars"]), int(r["cents_per_ton"])
        a = found.get(name, (0, 0, 0, False))
        found[name] = (a[0] + t, a[1] + v, a[2] + t * c, a[3] or digits(v) <= 3)
    return {n: (t, v, Fraction(w, 100 * t), r) for n, (t, v, w, r) in found.items() if n not in gone}


def last_and_first(rows):
    """Each (district, year) as the last yearbook has it, and as the one before had it."""
    last, before = {}, {}
    for book in sorted({int(r["yearbook"]) for r in rows}):
        mine = [r for r in rows if int(r["yearbook"]) == book]
        for year in (book - 1, book):
            for name, found in merged(mine, year).items():
                if (name, year) in last:
                    before[name, year] = last[name, year]
                last[name, year] = found
    return last, before


def capacity(r):
    """The capacity of a row of table 5, and the one that its percentage asks for if the two contradict each other."""
    printed, made, use = int(r["capacity"]), int(r["made"]), Fraction(int(r["use"]), 1000)
    asked = made / use
    if abs(made / Fraction(printed) - use) <= Fraction(1, 100):
        return printed, None
    if right := CORRECTED.get((r["yearbook"], r["row"])):
        return right, round(asked)
    days = sum(sk.days_of(int(r["yearbook"]))) - Fraction(int(r["maintenance"]), 10)
    return min((printed, round(asked)), key=lambda c: abs(c - int(r["daily"]) * days)), round(asked)


def kiln_use(rows):
    """{(district, year): (kilns, capacity, clinker made, use)}; the nation's are what USGS prints."""
    found = {}
    for r in rows:
        name, year = NATION if r["row"].startswith("Total") else name_of(r["row"]), int(r["yearbook"])
        if not (r["capacity"] and r["made"]):
            raise Refusal(f"table 5 of {year}: USGS withheld a number of {r['row']}")
        a = found.get((name, year), (0, 0, 0))
        kilns, most, made = a[0] + int(r["kilns"]), a[1] + capacity(r)[0], a[2] + int(r["made"])
        used = Fraction(int(r["use"]), 1000) if name == NATION else Fraction(made, most)
        found[name, year] = (kilns, most, made, used)
    return found


# --- what the numbers say

def fit(rows):
    """The slope of y on x through zero for rows (year, name, x, y), and its error by years and by districts."""
    square = sum(x * x for *_, x, _ in rows)
    slope = ninth(sum(x * y for *_, x, y in rows) / square)
    errors = []
    for key in (0, 1):
        sums = {}
        for r in rows:
            sums[r[key]] = sums.get(r[key], 0) + r[2] * (r[3] - slope * r[2])
        errors.append(math.sqrt(sum(v * v for v in sums.values()) * Fraction(len(sums), len(sums) - 1)) / float(square))
    return slope, *errors


def left_out(rows, key):
    """The error in percent without the rule and with it, for each year (key 0) or district (1) that was left out."""
    without = with_it = 0
    for one in {r[key] for r in rows}:
        slope = fit([r for r in rows if r[key] != one])[0]
        for r in rows:
            if r[key] == one:
                without += r[3] ** 2
                with_it += (r[3] - slope * r[2]) ** 2
    return [rounded(Fraction(100 * math.sqrt(x / len(rows))), 2) for x in (without, with_it)]


def ninth(x):
    """To nine decimals, so that the sums over all rows stay short and are still exact."""
    return Fraction(round(x * 10**9), 10**9)


def centered(values):
    mean = sum(values.values()) / len(values)
    return {k: ninth(v - mean) for k, v in values.items()}


def line(rows):
    """The line through rows (x, y): both means, the slope and the sum of squares of x."""
    x, z = (ninth(sum(r[k] for r in rows) / Fraction(len(rows))) for k in (0, 1))
    square = sum((r[0] - x) ** 2 for r in rows)
    return x, z, ninth(sum((r[0] - x) * (r[1] - z) for r in rows) / square), square


def described(rows, unit):
    """The slope of rows (x, y) in percent for `unit` of x, its error, and how much alike x and y are."""
    x, z, slope, square = line(rows)
    rest = sum((r[1] - z - slope * (r[0] - x)) ** 2 for r in rows)
    error = Fraction(math.sqrt(rest / (len(rows) - 2) / square))
    alike = Fraction(float(slope) * math.sqrt(square / sum((r[1] - z) ** 2 for r in rows)))
    return rounded(100 * unit * slope, 1), rounded(100 * unit * error, 1), rounded(alike, 2)


def one_out(rows):
    """The errors in percent for each of the rows (x, y), from the mean and from the line of the others."""
    without = with_it = 0
    for r in rows:
        x, z, slope, _ = line([o for o in rows if o is not r])
        without += (r[1] - z) ** 2
        with_it += (r[1] - z - slope * (r[0] - x)) ** 2
    return [rounded(Fraction(100 * math.sqrt(v / len(rows))), 1) for v in (without, with_it)]


def check_nation(price, use, years):
    """The change of the nation's price in the next year against how full its kilns were."""
    rows = [(ninth(use[NATION, y][3]), ninth(price[NATION, y + 1] / price[NATION, y] - 1)) for y in years
            if (NATION, y) in use and y + 1 in years]
    said, left = described(rows, Fraction(1, 10)), one_out(rows)
    return {"per_ten_points": said[0], "error": said[1], "without": left[0], "with": left[1], "years": str(len(rows))}


def check_full_kilns(price, use, years):
    """Each district's change of price against how full its kilns were, both less the mean of the year."""
    out = []
    for ahead in (1, 2, 3):
        rows = []
        for y in years:
            if y + ahead in years and all((d, y) in use for d in sk.DISTRICTS):
                x = centered({d: use[d, y][3] for d in sk.DISTRICTS})
                z = centered({d: price[d, y + ahead] / price[d, y] for d in sk.DISTRICTS})
                rows += [(y, d, x[d], z[d]) for d in sk.DISTRICTS]
        slope, by_year, by_district = fit(rows)
        without, with_it = left_out(rows, 0)
        out.append({"years_ahead": str(ahead), "per_ten_points": rounded(slope * 10, 2),
                    "error_by_year": rounded(Fraction(by_year * 10), 2),
                    "error_by_district": rounded(Fraction(by_district * 10), 2),
                    "without": without, "with": with_it, "rows": str(len(rows))})
    return out


def distances(price, years):
    """{(district, year): how far its price is from the mean of the 18}, as a part of that mean."""
    off = {}
    for y in years:
        mean = sum(price[d, y] for d in sk.DISTRICTS) / len(sk.DISTRICTS)
        off.update({(d, y): ninth(price[d, y] / mean - 1) for d in sk.DISTRICTS})
    return off


def usual(off, years, district):
    return ninth(sum(off[district, y] for y in years) / len(years))


def check_pull(off, years):
    """How much of its distance from the mean a district loses in a year and in five."""
    out = []
    for ahead, skipped in ((1, 0), (1, 1), (5, 0), (5, 1)):
        rows = [(y, d, off[d, y], off[d, y + skipped + ahead] - off[d, y + skipped]) for d in sk.DISTRICTS
                for y in years if y + skipped + ahead in years]
        slope, by_year, by_district = fit(rows)
        without, with_it = left_out(rows, 1)
        out.append({"years": str(ahead), "skipped": str(skipped), "shrinks": rounded(-slope, 2),
                    "error_by_year": rounded(Fraction(by_year), 2),
                    "error_by_district": rounded(Fraction(by_district), 2),
                    "without": without, "with": with_it, "rows": str(len(rows))})
    return out


def check_index(price, index, years):
    """The nation's price and BLS's index, as changes from the year before in percent."""
    mean = {}
    for y in years:
        months = [Fraction(r["index"]) for r in index if int(r["year"]) == y]
        if len(months) != 12:
            raise Refusal(f"the index has {len(months)} months of {y}")
        mean[y] = sum(months) / 12
    rows = [(y, 100 * (price[NATION, y] / price[NATION, y - 1] - 1), 100 * (mean[y] / mean[y - 1] - 1))
            for y in years[1:]]
    apart = [abs(a - b) for _, a, b in rows]
    return {"years": [[str(y), rounded(a, 1), rounded(b, 1)] for y, a, b in rows],
            "mean_apart": rounded(sum(apart) / len(apart), 1), "most_apart": rounded(max(apart), 1),
            "whole_time": [rounded(100 * (m[last] / m[first] - 1), 0) for m, last, first in (
                ({y: price[NATION, y] for y in years}, years[-1], years[0]), (mean, years[-1], years[0]))]}


def check_revised(last, before):
    moved = sorted((abs(last[k][2] / v[2] - 1), k) for k, v in before.items() if k[0] != NATION)
    return {"prices": str(len(moved)), "by_more_than_1_percent": str(sum(x > Fraction(1, 100) for x, _ in moved)),
            "most": [rounded(100 * moved[-1][0], 1), moved[-1][1][0], str(moved[-1][1][1])]}


def check_total(last, years):
    worst = []
    for i in (0, 1):
        gaps = [(abs(Fraction(sum(last[n, y][i] for n in NAMES), last[NATION, y][i]) - 1), y) for y in years]
        worst.append([rounded(100 * max(gaps)[0], 1), str(max(gaps)[1])])
    return dict(zip(("tons", "dollars"), worst))


def check_at_odds(rows, kilns):
    out = []
    for r in kilns:
        used, asked = capacity(r)
        if asked:
            out.append({"row": r["row"], "year": r["yearbook"], "what": "capacity", "printed": r["capacity"],
                        "by_the_rest": str(asked), "used": str(used), "district": name_of(r["row"])})
    for r in rows:
        # The next yearbook prints the year again, and only what it says there counts.
        if not r["tons"] or (int(r["year"]) == int(r["yearbook"]) != LAST):
            continue
        value, average = Fraction(int(r["dollars"]), int(r["tons"])), Fraction(int(r["cents_per_ton"]), 100)
        if abs(value - average) > 1:
            out.append({"row": r["row"], "year": r["year"], "what": "price", "printed": rounded(average, 2),
                        "by_the_rest": rounded(value, 2), "used": rounded(average, 2),
                        "district": name_of(r["row"])})
    return out


def to_plant(at, places, least, per_km):
    """(cost, port) to a plant: that of its county, or of the nearest that has one and a truck from there."""
    near = sorted((math.dist(place[3:6], at) / 1000, j) for j, place in enumerate(places))
    n, (km, j) = next((n, x) for n, x in enumerate(near) if x[1] in least)
    return least[j][0] + (round(km) * per_km if n else 0), least[j][1]


def freight_from_sea():
    """{district: (dollars per ton from the best seaport to its plants, the port that is best for most of them)}."""
    routes, haul = (json.loads(p.read_text(encoding="utf-8")) for p in (rt.TABLE, rt.ht.TABLE))
    ways = rt.Ways(routes, 0, None)
    ports = {i: o["name"] for i, o in enumerate(routes["origins"]) if o["kind"] != "plant" and o["name"] in SEAPORTS}
    if len(ports) != len(SEAPORTS):
        raise Refusal("archive/twin/route.json lacks a seaport")
    best = {i: ways.best(i) for i in ports}
    least = {}
    for j in range(len(routes["counties"])):
        if found := [(best[i][j][0], i) for i in ports if j in best[i]]:
            least[j] = min(found)
    longer = Fraction(routes["checks"]["road"]["over_straight_line_quartiles"][1])
    per_km = longer * Fraction(routes["rates"]["truck"]["lines"][-1]["per_1000_km"]) / 1000
    out = {}
    for origin in haul["origins"]:
        if origin["kind"] != "plants":
            continue
        found = [to_plant(site["at"], haul["places"], least, per_km) for site in origin["sites"]]
        names = [ports[i] for _, i in found]
        mean = Fraction(sum(c for c, _ in found)) / (1000 * len(found))
        out[origin["name"]] = (mean, max(sorted(set(names)), key=names.count))
    return out


def check_sea(off, years, freight):
    """Each district's distance from the mean price against its freight from the sea."""
    def rows(some):
        return [(ninth(freight[d][0]), usual(off, some, d)) for d in sk.DISTRICTS]

    said, left = described(rows(years), 10), one_out(rows(years))
    return {"per_ten_dollars": said[0], "error": said[1], "correlation": said[2], "without": left[0], "with": left[1],
            "districts": str(len(sk.DISTRICTS)), "years": [[str(y), *described(rows([y]), 10)[:2]] for y in years]}


def build(sold=SOLD, kilns=KILNS, index=INDEX):
    printed = read(sold)
    last, before = last_and_first(printed)
    use, years = kiln_use(read(kilns)), range(FIRST, LAST + 1)
    price = {k: v[2] for k, v in last.items()}
    if missing := [(n, y) for n in [NATION, *NAMES] for y in years if (n, y) not in last]:
        raise Refusal(f"no yearbook has a price of {missing}")

    def row(name, y):
        tons, dollars, per_ton, estimated = last[name, y]
        many = use.get((name, y))
        return {"district": name, "year": str(y), "price": rounded(per_ton, 2),
                "against_nation": rounded(100 * (per_ton / price[NATION, y] - 1), 1),
                "shipped": str(tons), "value": str(dollars), "rounded": estimated,
                "kilns": str(many[0]) if many else None, "capacity": str(many[1]) if many else None,
                "made": str(many[2]) if many else None,
                "use": rounded(100 * many[3], 1) if many else None}

    off, freight = distances(price, years), freight_from_sea()
    parts = {"all_years": years, "to_2012": years[:10], "since": years[10:]}
    districts = [{"name": d, "off_mean": {k: rounded(100 * usual(off, some, d), 1) for k, some in parts.items()}
                  if d in freight else None,
                  "freight_from_sea": rounded(freight[d][0], 1) if d in freight else None,
                  "seaport": freight[d][1] if d in freight else None} for d in NAMES]
    nation = [row(NATION, y) for y in years]
    for r in nation:
        del r["against_nation"]
    return {"schema": "twin-price/1", "last_evidence_us": str(pt.micros(CAPTURED)), "credit": CREDIT,
            "sources": sources(), "districts": districts, "nation": nation,
            "rows": [row(n, y) for n in NAMES for y in years], "at_odds": check_at_odds(printed, read(kilns)),
            "checks": {"index": check_index(price, read(index), years), "total": check_total(last, years),
                       "revised": check_revised(last, before), "sea": check_sea(off, years, freight),
                       "pull": check_pull(off, years), "full_kilns": {"districts": check_full_kilns(price, use, years),
                                      "nation": check_nation(price, use, years)}}}


def sources():
    return {
        "USGS-05": {"url": "https://www.usgs.gov/centers/national-minerals-information-center/"
                           "cement-statistics-and-information",
                    "captured_at": max(r["captured_at"] for r in sk.listed()),
                    "files": sk.digest(sk.FILES, SOLD, KILNS)},
        "BLS-01..08": {"url": "https://api.bls.gov/publicAPI/v1/timeseries/data/WPU1322", "captured_at": CAPTURED,
                       "files": sk.digest(INDEX, *INDEX_FILES)},
        "freight": {"files": sk.digest(rt.TABLE, rt.ht.TABLE)}}


def answer(table, district=None, year=None):
    """What `fconc twin price` shows: the districts, the nation's years, and the rows asked for or of the last year."""
    if district is not None and district not in NAMES:
        raise Refusal(f"no district is called {district!r}")
    if year is not None and year not in {r["year"] for r in table["nation"]}:
        raise Refusal(f"{year} is not from {FIRST} to {LAST}")
    if district is None and year is None:
        year = str(LAST)
    return {"districts": [r for r in table["districts"] if district in (None, r["name"])], "nation": table["nation"],
            "rows": [r for r in table["rows"] if district in (None, r["district"]) and year in (None, r["year"])]}


def answers(table):
    found = [{"args": [w for name, value in asked.items() for w in (f"--{name}", value)],
              "data": answer(table, **asked)} for asked in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def encode(table):
    """One line for each row, so that a change is easy to see."""
    parts = []
    for key, value in table.items():
        if key in ("districts", "nation", "rows"):
            lines = ",\n".join(json.dumps(r, ensure_ascii=False) for r in value)
            parts.append(f"{json.dumps(key)}: [\n{lines}\n]")
        else:
            parts.append(f"{json.dumps(key)}: {json.dumps(value, ensure_ascii=False)}")
    return ("{\n" + ",\n".join(parts) + "\n}\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    for name in ("check", "write", "extract"):
        parser.add_argument(f"--{name}", action="store_true")
    parser.add_argument("--district", metavar="NAME")
    parser.add_argument("--year", metavar="YYYY")
    args = parser.parse_args()
    if args.extract:
        for path, data in zip((SOLD, KILNS, INDEX), extracted()):
            path.write_bytes(data)
        return 0
    if not (args.check or args.write):
        table = json.loads(TABLE.read_text(encoding="utf-8"))
        print(json.dumps({**answer(table, args.district, args.year), "checks": table["checks"]}, ensure_ascii=False,
                         indent=1))
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(answers(table))
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != answers(table):
        print(f"{TABLE} or {ANSWERS.name} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['rows'])} prices, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
