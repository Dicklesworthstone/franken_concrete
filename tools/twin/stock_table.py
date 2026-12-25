#!/usr/bin/env python3
"""Build archive/twin/stock.json: how much cement lay in stock at the end of each month (plan §44.34, BD-121).

    python3 -I tools/twin/stock_table.py --check | --write | --extract | --fetch
    python3 -I tools/twin/stock_table.py [--district NAME] [--year YYYY]
    python3 -I tools/twin/stock_table.py --district NAME --kilns N --from YYYY-MM [--months N]

USGS counts the stocks of each district once a year, at its end: cement at plants and terminals, and clinker waiting to
be ground. Its yearbooks since 2004 have both (USGS-05). In between it prints each month how much clinker the kilns
made and how much cement was shipped (USGS-14). Together they say how the stock moved from one count to the next.

- Cement and clinker are added up as cement. `cement_per_clinker` is all the cement that the district made in a year,
  over the clinker of its own that it used, and each ton of clinker counts for that much. USGS's cement includes some
  made from clinker that came from elsewhere. Where there was much of that, as in Michigan, the ratio is far too high
  for a mill.
- From one count the clinker made is added and the cement shipped is taken away, month by month. What is then missing
  at the next count is `unexplained`: cement that came in or went out by other ways, and errors of the surveys. It is
  spread evenly over the days of the year.
- `days` is the stock over the year's mean shipments. The stock holds imported cement too, and the shipments are those
  of the district's own cement. So `days` is too high where much imported cement is sold.
- `usual` has the lower quarter, the middle and the upper quarter of the years, at the end of the December before and
  of each month.
- `left_out` has the years without an account: USGS withheld a month, or it says of the count that it includes stocks
  which belong to no district (Michigan's at the end of 2022 and of 2023).
- Masonry cement is in neither side of the account.
- `stopped` answers a question: what if some of the district's kilns had stood still in some months of a real year? Each
  kiln is taken to have made an equal share of the month's clinker, as in `shock_table.py`. USGS's number has kilns in
  it that stood all year but could be restarted within six months, so in a slack year the share is too small for one
  that ran. A ton of clinker lost costs no more cement than in the middle of all years, since what a district grinds
  from others' clinker would still have come. Shipments and all else stay as they were, so the whole loss comes out of
  the stock. In truth about half of it was shipped less (`lost_sales`), and more may come from elsewhere. `under_least`
  is the first month at whose end the days are fewer than at any month's end of the district's years (`least`), and
  `empty` the first at whose end nothing would be left. `least` is a month that was worked out, and the most extreme of
  about 200, so a few days under it mean little.

Nobody counts stocks within the year. `checks` says how far the months can be trusted:
- `clinker_twice`: the year's clinker by the yearbook against the sum of the months.
- `cement_per_clinker`: the middle, the lowest and the highest.
- `unexplained`: its size in percent of the year's shipments, and the years in which it is largest.
- `totals`: the districts, with what USGS puts in no district, against its own total of stocks.
- `hidden`: each count but the first and the last is left out in turn. How far from it do the flows between its two
  neighbors come, and how far does a straight line? The flows do hardly better, a whole year away from both counts.
- `ahead`: the flows carried on from a count for a year, with no count at the end. After that year they are further off
  than if nothing had changed. So the table ends with the last count and says nothing about the months since.
- `season`: do the months of a year bend away from the straight line as those of the other years do? `season` in a
  district's row is the part of the squares that this explains, in percent. It says that the flows return, and not that
  they are right: an error that comes back each year would count as a season.
- `otherwise` in a district's row: the most that the middle of a month moves if things are shared out in another way.
  Then a ton of clinker counts for no more cement than in the middle of all years, and all that is missing goes by
  the months' shipments. `lowest` and `highest`, the months with the least and the most stock, are named only if
  `season` is at least HALF and if both halves of the years, and this other way, give the same month or one beside it.
- `lost_sales`: a district ships less after its kilns made less than usual (`shock_table.py`). Is that worse if its
  stock was under the usual one of that month before? The tons shipped less in six months per ton of clinker lost in
  them, both ways, with the error of the difference if years, or districts, are left out in turn.

`archive/twin/extract-stock` has the yearbooks' numbers and the digest of every workbook. The workbooks are in the
object store, but for that of 2023, which the repository holds. `--fetch` gets them again.
"""

import argparse
import calendar
import csv
from decimal import ROUND_HALF_UP, Decimal
from fractions import Fraction
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import re
import statistics
import sys
import time
import urllib.request

HERE = Path(__file__).resolve().parent


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


sh = _load("shock_table", HERE / "shock_table.py")
pt, ROOT, Refusal = sh.pt, sh.ROOT, sh.Refusal
TABLE = ROOT / "archive/twin/stock.json"
ANSWERS = ROOT / "fixtures/twin/stock_answers.json"
ASKED = ({}, {"district": "Kansas"}, {"year": "2023"}, {"district": "Michigan", "year": "2009"},
         {"district": "Kansas", "kilns": 1, "from": "2023-03", "months": 3},
         {"district": "Michigan", "kilns": 2, "from": "2012-05", "months": 4},
         {"district": "Florida", "kilns": 7, "from": "2020-01", "months": 12},
         {"district": "Indiana and Ohio", "kilns": 1, "from": "2012-12"})
EXTRACT = ROOT / "archive/twin/extract-stock"
FILES, BOOKS = EXTRACT / "files.csv", EXTRACT / "yearbooks.csv"
AGENT = "Mozilla/5.0 (compatible; first-print-capture/0.1)"
CREDIT = ("U.S. Geological Survey, Minerals Yearbook and Mineral Industry Surveys, Cement. Computed from their data by "
          "this project")
DISTRICTS = [d for d in sh.LABELS if d != sh.IMPORTS]
FIRST, LAST = 2005, 2023  # the first year with a count at both ends, and the last yearbook
ENDS = ("December before", *calendar.month_name[1:])
HALF = 50  # percent of the squares, for a season
# Rows of table 3 whose numbers USGS withheld and printed, by its footnotes, with those of a neighbor.
WITH_NEIGHBOR = {(2009, "California, northern"), (2010, "Pennsylvania, western"),
                 (2011, "Kentucky, Mississippi, Tennessee")}
# "Stocks include inventory not included on a district basis": USGS marks these counts so in both yearbooks.
BEYOND, NOTE = {("Michigan", 2022), ("Michigan", 2023)}, "not included on a district basis"


# --- from the workbooks to the extract

def listed():
    with FILES.open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def stored(row):
    if row["sha256"] == pt.YEARBOOK:
        return pt.YEARBOOK_XLSX
    return pt.OBJECTS / row["sha256"] / row["url"].rsplit("/", 1)[-1]


def fetch():
    for row in listed():
        path = stored(row)
        if path.exists():
            continue
        request = urllib.request.Request(row["url"], headers={"User-Agent": AGENT})
        with urllib.request.urlopen(request, timeout=120) as r:
            raw = r.read()
        if hashlib.sha256(raw).hexdigest() != row["sha256"]:
            raise Refusal(f"{row['url']}: USGS now serves other bytes than on {row['captured_at'][:10]}")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
        print(f"{path.name}: {len(raw)} bytes")
        time.sleep(1.5)


def plain(name):
    """A row's name without its footnote marks."""
    return " ".join(re.sub(r"[\d,\s]+$", "", name).split())


def tons(text):
    """Thousands of tons, as printed or as the workbook of 2004 stores them; None where USGS withheld the number."""
    text = text.strip()
    if text in ("--", ""):
        return 0
    if text == "W":
        return None
    return int((Decimal(text) * 1000).quantize(Decimal(1), ROUND_HALF_UP))


def table_of(book, title):
    """The rows of the one sheet with this title, and the words above each column."""
    found = []
    for rows in book.values():
        head = " ".join(" ".join(row) for row in rows[:3])
        if title in head and "MASONRY" not in head:
            found.append(rows)
    if len(found) != 1:
        raise Refusal(f"{len(found)} sheets have the title {title!r}")
    [rows] = found
    first = next(i for i, row in enumerate(rows) if row and plain(row[0]) == "Maine and New York"
                 or row and plain(row[0]) == "Maine, New York, Pennsylvania")
    width = max(map(len, rows))
    heads = [" ".join(row[j] for row in rows[:first] if 0 < j < len(row)).lower() for j in range(width)]
    return rows[first:], heads


def columns(heads, word, many):
    found = [j for j, head in enumerate(heads) if word in head]
    if len(found) != many:
        raise Refusal(f"{len(found)} columns are headed {word!r}, not {many}")
    return found


def yearbook_rows(year, book):
    """(year, table, row, made the year before, made, stock at the end of the year before, stock, kilns), in tons."""
    known = {label for labels in sh.LABELS.values() for label in labels}
    known |= {"Alaska and Hawaii", "Importers", "Independent importers, n.e.c.", "Total", "Total or average",
              "Indiana, Ohio", "Montana, Nevada, Utah"}
    for name, title in (("cement", "CAPACITY, AND STOCKS"), ("clinker", "CLINKER CAPACITY AND PRODUCTION")):
        rows, heads = table_of(book, title)
        if any(NOTE in cell for row in rows for cell in row) != (name == "cement" and year in {y for _, y in BEYOND}):
            raise Refusal(f"{name} of {year}: look up which counts USGS's note on stocks of no district is for")
        both = name == "cement"
        at = columns(heads, "production", 2 if both else 1) + columns(heads, "stocks", 2 if both else 1)
        kilns = None if both else columns(heads, "number of kilns", 1)[0]
        for row in rows:
            label = plain(row[0]) if row else ""
            if label not in known:
                # A row that is left out here must hold no district.
                if len(row) > at[-1] and re.fullmatch(r"[\d.]+", row[at[-1]]) and "rand total" not in label \
                        and label != "Puerto Rico":
                    raise Refusal(f"{name} of {year}: an unknown row {label!r}")
                continue
            cells = [tons(row[j]) if j < len(row) else 0 for j in at]
            if None in cells:
                if not both or (year, label) not in WITH_NEIGHBOR or None in cells[::2] or cells[1::2] != [None] * 2:
                    raise Refusal(f"{name} of {year}: USGS withheld a number of {label}")
                cells = ["" if x is None else x for x in cells]
            if both:
                yield (year, name, label, *cells, "")
            else:
                number = row[kilns].strip()
                yield (year, name, label, "", cells[0], "", cells[1], 0 if number in ("--", "") else int(number))


def extracted():
    """The bytes of yearbooks.csv, from the stored workbooks."""
    ma = _load("mis_archive", ROOT / "tools/data_rho/mis_archive.py")
    out = []
    for row in listed():
        path = stored(row)
        if not path.exists() or pt.sha256(path) != row["sha256"]:
            raise Refusal(f"{path} is not the stored file; get it with --fetch")
        raw = path.read_bytes()
        book = (ma.xls if raw.startswith(b"\xd0\xcf\x11\xe0") else ma.mis).sheets(raw)
        out += yearbook_rows(int(row["year"]), book)
    f = io.StringIO()
    csv.writer(f, lineterminator="\n").writerows(
        [("yearbook", "table", "row", "made_before", "made", "stock_before", "stock", "kilns"), *out])
    return f.getvalue().encode()


# --- from the extract to the table

def district_of(label):
    """Today's district of a yearbook's row, or None for what USGS puts in no district."""
    same = {"Montana, Nevada, Utah": "Montana, Nevada, Oregon, Utah, Washington"}
    found = [d for d in DISTRICTS if label in sh.LABELS[d]]
    return found[0] if found else same.get(label)


def read_books(path=BOOKS):
    """({(district, year): what USGS last printed}, [(yearbook, table, sum of the rows, USGS's total)]).

    A stock is None where USGS says that it is not the district's alone.
    """
    with path.open(encoding="utf-8", newline="") as f:
        rows = list(csv.DictReader(f))
    counted, totals = {}, []
    for year, kind in sorted({(int(r["yearbook"]), r["table"]) for r in rows}):
        mine = [r for r in rows if (int(r["yearbook"]), r["table"]) == (year, kind)]
        [whole] = [r for r in mine if r["row"].startswith("Total")]
        totals.append((year, kind, sum(int(r["stock"] or 0) for r in mine if r is not whole), int(whole["stock"])))
        # A later yearbook may revise the year before its own, so it is read after.
        for of, made, stock in ((year - 1, "made_before", "stock_before"), (year, "made", "stock")):
            sums = {}
            for r in mine:
                d = district_of(r["row"])
                if d and r[made]:
                    a, b, k = sums.get(d, (0, 0, 0))
                    sums[d] = a + int(r[made]), b + int(r[stock]), k + int(r["kilns"] or 0)
            for d, (a, b, k) in sums.items():
                beyond = kind == "cement" and (d, of) in BEYOND
                counted.setdefault((d, of), {})[kind] = {"made": a, "stock": None if beyond else b, "kilns": k}
    return counted, totals


def rounded(x, places=0):
    """A fraction as text, half away from zero."""
    scale = 10 ** places
    n = abs(x) * scale
    whole = (2 * n.numerator + n.denominator) // (2 * n.denominator)
    text = str(whole // scale) + (f".{whole % scale:0{places}}" if places else "")
    return "-" + text if x < 0 and whole else text


def days_of(year):
    return [calendar.monthrange(year, m)[1] for m in range(1, 13)]


def of_year(series, year):
    """The twelve months of a year, or None where USGS withheld one."""
    at = sh.MONTHS.index(f"{year}-01")
    months = series[at:at + 12]
    return None if None in months else months


def along(start, end, made, shipped, weights):
    """Stock at the end of each month from `start` to `end`, and what the flows leave unexplained, laid on by weight."""
    rest = end - start - sum(made) + sum(shipped)
    out, at, gone = [start], start, 0
    for m, s, w in zip(made, shipped, weights):
        at, gone = at + m - s, gone + w
        out.append(at + rest * Fraction(gone, sum(weights)))
    return out, rest


def account(counted, clinker, shipped, d, first, last, most=None):
    """(stock at the ends of the months, unexplained, cement a ton of clinker, shipments) from one count to another.

    With `most`, a ton of clinker counts for no more than that, and what is missing goes by shipments and not by days.
    """
    years = range(first, last + 1)
    ends = [counted.get((d, y), {}) for y in (first - 1, last)]
    months = [(of_year(clinker[d], y), of_year(shipped[d], y)) for y in years]
    if any(e.get(kind, {}).get("stock") is None for e in ends for kind in ("cement", "clinker")):
        return None
    if any(None in m for m in months):
        return None
    made, sent = [x for c, _ in months for x in c], [x for _, s in months for x in s]
    used = sum(made) - ends[1]["clinker"]["stock"] + ends[0]["clinker"]["stock"]
    ratio, weights = Fraction(sum(counted[d, y]["cement"]["made"] for y in years), used), [
        n for y in years for n in days_of(y)]
    if most is not None:
        ratio, weights = min(ratio, most), sent
    start, end = (e["cement"]["stock"] + ratio * e["clinker"]["stock"] for e in ends)
    path, rest = along(start, end, [ratio * x for x in made], sent, weights)
    return path, rest, ratio, sum(sent)


def in_days(found, *years):
    """The path of an account in days of the years' mean shipments."""
    path, _, _, sent = found
    a_day = Fraction(sent, sum(n for y in years for n in days_of(y)))
    return [x / a_day for x in path]


def middle(errors):
    return {"median": f"{statistics.median(map(abs, errors)):.1f}",
            "rms": f"{statistics.fmean(e * e for e in errors) ** 0.5:.1f}"}


def check_hidden(counted, clinker, shipped):
    flows, line = [], []
    for d in DISTRICTS:
        for y in range(FIRST, LAST):
            found = account(counted, clinker, shipped, d, y, y + 1)
            if found:
                path, _, ratio, sent = found
                truth = counted[d, y]["cement"]["stock"] + ratio * counted[d, y]["clinker"]["stock"]
                a_day = Fraction(sent, sum(days_of(y) + days_of(y + 1)))
                flows.append(float((path[12] - truth) / a_day))
                line.append(float(((path[0] + path[-1]) / 2 - truth) / a_day))
    return {"counts": str(len(flows)), "flows": middle(flows), "straight_line": middle(line),
            "flows_nearer": str(sum(abs(a) < abs(b) for a, b in zip(flows, line)))}


def check_ahead(counted, clinker, shipped):
    flows, same = [], []
    for d in DISTRICTS:
        for y in range(FIRST + 1, LAST + 1):
            before, now = (account(counted, clinker, shipped, d, x, x) for x in (y - 1, y))
            if before and now:
                path, _, _, sent = now
                a_day = Fraction(sent, sum(days_of(y)))
                made = before[2] * sum(of_year(clinker[d], y))
                flows.append(float((path[0] + made - sent - path[-1]) / a_day))
                same.append(float((path[0] - path[-1]) / a_day))
    return {"years": str(len(flows)), "flows": middle(flows), "no_change": middle(same)}


def check_clinker(counted, clinker):
    off = []
    for (d, y), found in sorted(counted.items()):
        months = of_year(clinker[d], y) if y >= FIRST - 1 else None
        if months and "clinker" in found:
            off.append((abs(sum(months) / found["clinker"]["made"] - 1), d, y))
    worst = sorted(off, reverse=True)[:3]
    return {"years": str(len(off)), "median_percent": f"{100 * statistics.median(o[0] for o in off):.2f}",
            "worst": [[d, str(y), f"{100 * share:.1f}"] for share, d, y in worst]}


def check_unexplained(years):
    share = [(abs(Fraction(int(r["unexplained"]), int(r["shipped"]))), r["district"], r["year"]) for r in years]
    return {"median_percent": rounded(100 * statistics.median(x for x, _, _ in share), 1),
            "worst": [[d, y, rounded(100 * x, 1)] for x, d, y in sorted(share, reverse=True)[:5]]}


def bends(path):
    """How far each month but the last lies above the straight line between the two counts."""
    return [float(x - path[0] - (path[-1] - path[0]) * Fraction(m, 12)) for m, x in enumerate(path)][1:12]


def rms(values):
    return statistics.fmean(x * x for x in values) ** 0.5


def check_season(paths):
    """({district: percent of the squares explained}, the errors in days) if the other years' middle is the guess."""
    rows, errors, lines = {}, [], []
    for d, of in paths.items():
        bent = {y: bends(path) for y, path in of.items()}
        wrong = []
        for y, year in bent.items():
            others = [statistics.median(month) for month in zip(*(x for z, x in bent.items() if z != y))]
            wrong += [x - guess for x, guess in zip(year, others)]
        line = [x for year in bent.values() for x in year]
        rows[d] = round(100 * (1 - (rms(wrong) / rms(line)) ** 2))
        errors += wrong
        lines += line
    return rows, {"months": str(len(errors)), "usual": middle(errors), "straight_line": middle(lines)}


def middles(paths):
    return [statistics.median(month) for month in zip(*paths)]


def extremes(paths):
    """The numbers of the months at whose end the middle of the years is lowest and highest."""
    order = sorted(range(1, 13), key=lambda m, usual=middles(paths): (usual[m], m))
    return order[0], order[-1]


def named(paths, others):
    """(lowest, highest) month if both halves of the years and the other way of sharing out agree to a month."""
    found, half = extremes(paths), len(paths) // 2
    again = [extremes(part) for part in (paths[:half], paths[half:], others)]
    close = all((a - b) % 12 in (0, 1, 11) for part in again for a, b in zip(found, part))
    return found if close else None


def lost_sales(rows):
    """Tons shipped less per ton of clinker lost, from (year, district, clinker, shipments, was the stock low?)."""
    def rate(some):
        return sum(x * y for *_, x, y, _ in some) / sum(x * x for *_, x, _, _ in some)

    def both(some):
        low, high = (rate([r for r in some if r[4] is thin]) for thin in (True, False))
        return low, high, low - high

    def error(column):
        left = [both([r for r in rows if r[column] != out])[2] for out in sorted({r[column] for r in rows})]
        mean, n = statistics.fmean(left), len(left)
        return f"{((n - 1) / n * sum((x - mean) ** 2 for x in left)) ** 0.5:.3f}"

    return {"months": [str(sum(r[4] is thin for r in rows)) for thin in (True, False)],
            **{name: f"{x:.3f}" for name, x in zip(("low", "high", "difference"), both(rows))},
            "standard_error": {"by_year": error(0), "by_district": error(1)}}


def by_month(paths):
    """{number of the month: the stock in days at its start}."""
    return {sh.MONTHS.index(f"{y}-{m + 1:02}"): float(path[m]) for y, path in paths.items() for m in range(12)}


def losses(odd, paths, sizes):
    """The rows of `lost_sales`: every six months in which a district's kilns made less than usual."""
    found = []
    for d, of in paths.items():
        start = by_month(of)
        usual = [statistics.median(x for t, x in start.items() if t % 12 == m) for m in range(12)]
        for t, stock in start.items():
            sold, lost = (series[t:t + sh.LAGS] for series in odd[d])
            if None not in lost and None not in sold and sum(lost) < 0:
                found.append((sh.MONTHS[t][:4], d, sum(lost) / sizes[d], sum(sold) / sizes[d], stock < usual[t % 12]))
    return found


def surprises(cells, clinker, shipped):
    """{district: ([shipments], [clinker])} beyond the usual, as the shock table's map has them."""
    table = json.loads(sh.TABLE.read_text(encoding="utf-8"))
    areas, _ = sh.places(json.loads(sh.ht.TABLE.read_text(encoding="utf-8")))
    if [area["name"] for area in table["areas"]] != areas:
        raise Refusal("the shock table has other areas")
    share = [[int(area["from"][i]) / sh.MILLION * sum(map(int, area["taken"])) for area in table["areas"]]
             for i in range(len(sh.LABELS))]
    return sh.surprises(shipped, clinker, sh.demand_by_area(cells, areas), share)


def check_ratio(years):
    order = sorted((Fraction(r["cement_per_clinker"]), r["district"], r["year"]) for r in years)
    lowest, highest = ([d, y, rounded(x, 3)] for x, d, y in (order[0], order[-1]))
    return {"median": rounded(statistics.median(x for x, _, _ in order), 3), "lowest": lowest, "highest": highest}


def least(years):
    """[days, year, the end of which month] of the lowest stock that a district had at the end of a month."""
    days, year, end = min((Decimal(x), r["year"], m) for r in years for m, x in enumerate(r["days"]) if m)
    return [str(days), year, ENDS[end]]


def build():
    counted, totals = read_books()
    cells = sh.read_archive()
    shipped, clinker = sh.by_district(cells, "1A"), sh.by_district(cells, "4")
    found = {(d, y): account(counted, clinker, shipped, d, y, y) for d in DISTRICTS for y in range(FIRST, LAST + 1)}
    most = statistics.median(x[2] for x in found.values() if x)
    years, left_out = [], []
    paths, others = {d: {} for d in DISTRICTS}, {d: {} for d in DISTRICTS}
    for (d, y), of in found.items():
        if of is None:
            months = None in (of_year(shipped[d], y), of_year(clinker[d], y))
            left_out.append([d, str(y), "WithheldMonth" if months else "StocksOfNoDistrict"])
            continue
        path, rest, ratio, sent = of
        paths[d][y] = in_days(of, y)
        others[d][y] = in_days(account(counted, clinker, shipped, d, y, y, most), y)
        ends = [counted[d, x] for x in (y - 1, y)]
        years.append({
            "district": d, "year": str(y),
            **{kind: [str(e[kind]["stock"]) for e in ends] for kind in ("cement", "clinker")},
            "kilns": str(counted[d, y]["clinker"]["kilns"]),
            "cement_per_clinker": rounded(ratio, 3), "shipped": str(sent), "unexplained": rounded(rest),
            "clinker_made": [str(x) for x in of_year(clinker[d], y)],
            "cement_shipped": [str(x) for x in of_year(shipped[d], y)],
            "stock": [rounded(x) for x in path], "days": [rounded(x, 1) for x in paths[d][y]]})
    seasons, season = check_season(paths)
    districts = []
    for d, of in paths.items():
        mine, other = list(of.values()), list(others[d].values())
        low, high = (seasons[d] >= HALF and named(mine, other)) or (None, None)
        districts.append({
            "name": d, "years": str(len(of)), "season": str(seasons[d]),
            "lowest": ENDS[low] if low else None, "highest": ENDS[high] if high else None,
            "otherwise": rounded(max(abs(a - b) for a, b in zip(middles(mine), middles(other))), 1),
            "least": least(r for r in years if r["district"] == d),
            "usual": [[rounded(x, 1) for x in statistics.quantiles(month, n=4, method="inclusive")]
                      for month in zip(*mine)]})
    files = [r for r in listed() if r["captured_at"]]
    sizes = {d: statistics.fmean(filter(None, shipped[d])) for d in DISTRICTS}
    return {
        "schema": "twin-stock/1",
        "last_evidence_us": str(max(sh.captured(), *(pt.micros(r["captured_at"]) for r in files), key=int)),
        "credit": CREDIT,
        "sources": {
            "USGS-05": {"url": "https://www.usgs.gov/centers/national-minerals-information-center/"
                               "cement-statistics-and-information",
                        "captured_at": max(r["captured_at"] for r in files), "files": digest(FILES, BOOKS)},
            "USGS-14": {"reports_to": sh.LAST, "files": digest(sh.ARCHIVE)}},
        "ends": list(ENDS), "left_out": left_out,
        "checks": {
            "clinker_twice": check_clinker(counted, clinker), "cement_per_clinker": check_ratio(years),
            "unexplained": check_unexplained(years),
            "totals": {"tables": str(len(totals)),
                       "worst_percent": f"{100 * max(abs(a / b - 1) for *_, a, b in totals):.1f}"},
            "hidden": check_hidden(counted, clinker, shipped), "ahead": check_ahead(counted, clinker, shipped),
            "season": season, "lost_sales": lost_sales(losses(surprises(cells, clinker, shipped), paths, sizes))},
        "districts": districts, "years": years,
    }


def digest(*paths):
    return {str(path.relative_to(ROOT)): hashlib.sha256(path.read_bytes()).hexdigest() for path in paths}


def stopped(table, district, kilns, first, months=1):
    """The stock of a real year if `kilns` of the district's had stood still for `months` months from `first` on."""
    year, _, month = first.partition("-")
    row = next((r for r in table["years"] if (r["district"], r["year"]) == (district, year)), None)
    if row is None or not re.fullmatch(r"0[1-9]|1[0-2]", month):
        raise Refusal(f"{first} is no month of a year that the table has for {district}")
    of, month = int(row["kilns"]), int(month)
    if not 1 <= kilns <= of or not 1 <= months <= 13 - month:
        raise Refusal(f"{district} had {of} kilns, and the months must end with the year")
    ratio = min(Fraction(row["cement_per_clinker"]), Fraction(table["checks"]["cement_per_clinker"]["median"]))
    a_year = sum(days_of(int(year)))
    clinker, cement, stock, days = 0, 0, row["stock"][:1], row["days"][:1]
    for m in range(1, 13):
        if month <= m < month + months:
            clinker += int(row["clinker_made"][m - 1]) * kilns
        cement = int(rounded(Fraction(clinker, of) * ratio))
        left = int(row["stock"][m]) - cement
        stock.append(str(left))
        days.append(rounded(Fraction(left * a_year, int(row["shipped"])), 1))
    [record] = [r["least"][0] for r in table["districts"] if r["name"] == district]
    under = [ENDS[m] for m in range(1, 13) if Decimal(days[m]) < Decimal(record)]
    empty = [ENDS[m] for m in range(1, 13) if int(stock[m]) <= 0]
    return {"kilns": str(kilns), "of": str(of), "from": first, "months": str(months),
            "clinker_lost": rounded(Fraction(clinker, of)), "cement_lost": str(cement), "stock": stock, "days": days,
            "under_least": under[0] if under else None, "empty": empty[0] if empty else None}


def answer(table, district=None, year=None, kilns=None, months=None, **when):
    """What `fconc twin stock` shows for a question: the districts, the years asked for, and kilns that stood still."""
    first = when.get("from")
    if (district is None or first is None or year) if kilns is not None else (first or months is not None):
        raise Refusal("--kilns goes with --district and --from, --months with --kilns, and --year with none of them")
    if district is not None and district not in DISTRICTS:
        raise Refusal(f"no district is called {district!r}")
    still = None if kilns is None else stopped(table, district, kilns, first, 1 if months is None else months)
    if still:
        year = first[:4]
    found = [r for r in table["years"] if district in (None, r["district"]) and year in (None, r["year"])]
    if not found:
        raise Refusal(f"{year} is not from {FIRST} to {LAST}, or it is one that `left_out` lists")
    return {"districts": [r for r in table["districts"] if district in (None, r["name"])],
            "years": None if district is None and year is None else found, "stopped": still}


def answers(table):
    """What the program says to `ASKED`, which `fconc twin stock` must say too."""
    found = [{"args": [w for name, value in asked.items() for w in (f"--{name}", str(value))],
              "data": answer(table, **asked)} for asked in ASKED]
    return ("[" + ",\n".join(json.dumps(x, ensure_ascii=False, separators=(",", ":")) for x in found) + "]\n").encode()


def encode(table):
    """One line for each district and each of its years."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    return ("{" + ",\n".join(
        f"{line(k)}:" + ("[\n" + ",\n".join(map(line, v)) + "\n]" if k in ("districts", "years") else line(v))
        for k, v in table.items()) + "}\n").encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    for name in ("check", "write", "extract", "fetch"):
        parser.add_argument(f"--{name}", action="store_true")
    parser.add_argument("--district", metavar="NAME")
    parser.add_argument("--year", metavar="YYYY")
    parser.add_argument("--kilns", type=int, metavar="N")
    parser.add_argument("--from", metavar="YYYY-MM")
    parser.add_argument("--months", type=int, metavar="N")
    args = parser.parse_args()
    if args.fetch:
        fetch()
        return 0
    if args.extract:
        BOOKS.write_bytes(extracted())
        return 0
    if not (args.check or args.write):
        table = json.loads(TABLE.read_text(encoding="utf-8"))
        asked = {k: v for k, v in vars(args).items() if k in ("district", "year", "kilns", "from", "months")}
        shown = {"ends": table["ends"], **answer(table, **asked), "checks": table["checks"]}
        print(json.dumps(shown, ensure_ascii=False, indent=1))
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(answers(table))
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != answers(table):
        print(f"{TABLE} or {ANSWERS.name} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['districts'])} districts, {len(table['years'])} years, "
          f"sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
