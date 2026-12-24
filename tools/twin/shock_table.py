#!/usr/bin/env python3
"""Build archive/twin/shock.json: what a change in demand or a stopped kiln does to US cement (plan §44.30, BD-117).

    python3 -I tools/twin/shock_table.py --check | --write
    python3 -I tools/twin/shock_table.py --district Kansas --kilns 1 --from 2026-03 --months 2
    python3 -I tools/twin/shock_table.py --state TX --percent -10 --from 2026-03 --months 2

USGS prints each month how much clinker each district's kilns made, how much cement its plants shipped and how much
each state took. The archive of its reports since 2005 (tools/data_rho/mis_archive.py) holds those months from 2004 on.
Two questions are put to them:

- A state takes more or less cement. Which districts feel it? `supply` guesses who supplies whom from distance alone:
  each origin's share of a county falls by a factor e with every `reach_km`, and everybody's totals are kept. The reach
  is the one that did best to 2015. The answers use the totals of January to August 2026 (archive/twin/haul.json).
  `checks.demand` tests a map with the totals of 2015 on the years since. Only the ports' parts of all imports are of
  2026 in both.
- A district's kilns make less clinker. How much less does it ship? `per_million` says it for the month itself and
  the five after it. It is measured against what the same month a year earlier and the change in demand lead one to
  expect. The answers use the rate since 2016, which no later years can test. `checks.loss.unseen` tests the rate to
  2015 on the years since. It is a habit of the past and not a law: some kilns stopped because sales were poor.
  `checks.loss.before` shows how much of it is already there before the kilns slow down.

Who sells what the district then does not is not settled. `checks.loss.neighbours` lets the map hand the lost sales to
others, on the months in which every district's clinker is known. That explains hardly more than the loss alone, and in
hardly more than half of the years. So the table holds no such split.

Every month's districts must add up to USGS's own total. `withheld` lists the months for which it withheld a district.
"""

import argparse
import calendar
from collections import defaultdict
import datetime as dt
from decimal import Decimal
import hashlib
import importlib.util
import json
import math
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("haul_table", HERE / "haul_table.py")
ht = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ht)
pt, mt, ROOT, Refusal = ht.pt, ht.mt, ht.ROOT, ht.Refusal

TABLE = ROOT / "archive/twin/shock.json"
ARCHIVE = ROOT / "archive/forecasts/data_rho/mis_vintages.jsonl"
LISTING = ROOT / "archive/forecasts/data_rho/mis_files.json"
LAST = "2026-08"  # the newest report that this table reads; later ones may revise its months
MONTHS = [f"{y}-{m:02}" for y in range(2004, 2027) for m in range(1, 13) if f"{y}-{m:02}" <= LAST]
CUT = MONTHS.index("2016-01")
YEAR = 12
WINDOW = len(MONTHS) - YEAR  # the last twelve months are the year that a shock is played on
IMPORTS = "imports"
REACHES = (50, 100, 150, 200, 300, 400, 800)
LAGS = 6
MILLION = 1_000_000
# The range of an answer, in standard errors on each side. In made-up months with the real clinker, 2 held the truth in
# 90% to 96% of the tries (`test_the_range_holds_the_truth`); 1.645 held it in 83%, as neighbouring years share months.
WIDTH = 2
# USGS has drawn its districts anew several times. These are its labels since 2004, by the district of today.
LABELS = {
    "Maine, New York, Pennsylvania": ["Maine and New York", "Pennsylvania", "Pennsylvania, eastern",
                                      "Pennsylvania, western", "Maine, New York, Pennsylvania"],
    "Illinois": ["Illinois"],
    "Indiana and Ohio": ["Indiana", "Ohio", "Indiana, Ohio", "Indiana and Ohio"],
    "Michigan": ["Michigan", "Michigan and Wisconsin"],
    "Iowa, Nebraska, South Dakota": ["Iowa, Nebraska, South Dakota"],
    "Kansas": ["Kansas"],
    "Missouri": ["Missouri"],
    "Florida": ["Florida"],
    "Georgia, Maryland, Virginia, West Virginia": ["Georgia, Maryland, Virginia, West Virginia",
                                                   "Georgia, Virginia, West Virginia", "Maryland"],
    "South Carolina": ["South Carolina"],
    "Alabama, Kentucky, Tennessee": ["Alabama", "Alabama, Kentucky, Mississippi, Tennessee",
                                     "Alabama, Kentucky, Tennessee", "Kentucky, Mississippi, Tennessee",
                                     "Mississippi, Tennessee", "Tennessee"],
    "Arkansas and Oklahoma": ["Arkansas and Oklahoma"],
    "Texas, northern": ["Texas, northern"],
    "Texas, southern": ["Texas, southern"],
    "Arizona and New Mexico": ["Arizona and New Mexico"],
    "California": ["California", "California, northern", "California, southern"],
    "Colorado and Wyoming": ["Colorado and Wyoming"],
    "Montana, Nevada, Oregon, Utah, Washington": [
        "Idaho, Montana, Nevada, Utah", "Oregon and Washington", "Montana, Nevada, Oregon, Utah, Washington",
        "Idaho, Montana, Nevada, Oregon, Utah, Washington", "Utah, Washington", "Washington"],
    IMPORTS: ["Imports", "Foreign imports"],
}
APART = ("Alaska and Hawaii", "Puerto Rico")  # counted in USGS's totals and in no district of the 48 states
TOTALS = {"1A": "U.S. total", "4": "Grand total"}
# A map is worked out until no origin's part changes by more than this: first each one that is tried, then the best.
ROUGHLY, SETTLED = 1e-3, 1e-5
ROUNDING = 5  # tons by which a month's districts may miss USGS's total
# The yearbook's table 3 cuts two districts finer than its table 5 does, and is the only one with stocks of cement.
STOCK_SHEET, STOCK_TITLE, STOCK_COLUMN = 4, "PORTLAND AND BLENDED CEMENT PRODUCTION, CAPACITY, AND STOCKS", "V"
STOCK_ROWS = {**ht.PRICE_ROWS, "Indiana and Ohio": ["Indiana, Ohio"]}


def read_archive(path=ARCHIVE):
    """{(table, label): {month: tons}} as USGS's report of LAST had them; None where it withheld the number.

    An empty value says that a report no longer had the row, so the newest report decides whatever it says.
    """
    found = defaultdict(dict)
    for line in path.read_text(encoding="utf-8").splitlines():
        row = json.loads(line)
        for month, issues in row["cells"].items():
            newest = next((value for issue, value in reversed(issues) if issue <= LAST), "")
            if newest and month <= LAST:
                found[row["table"], row["label"]][month] = int(newest) if newest.isdigit() else None
    return dict(found)


def by_district(cells, table):
    """{district: [tons for each month, None where USGS withheld them]}; the rest add up to its total."""
    of = {label: d for d, labels in LABELS.items() for label in labels}
    found = {d: [None] * len(MONTHS) for d in LABELS}
    rows = {label: months for (t, label), months in cells.items() if t == table}
    total = rows[TOTALS[table]]
    rows = {label: months for label, months in rows.items() if label not in TOTALS.values()}
    unknown = set(rows) - set(of) - set(APART)
    if unknown:
        raise Refusal(f"table {table} has rows that belong to no district: {sorted(unknown)}")
    for i, month in enumerate(MONTHS):
        sums, whole = defaultdict(int), 0
        held = {of[label] for label, months in rows.items() if label in of and months.get(month, 0) is None}
        for label, months in rows.items():
            if months.get(month) is None:
                continue
            if label in of:
                sums[of[label]] += months[month]
            if label not in LABELS[IMPORTS]:
                whole += months[month]
        # A number withheld from a month that adds up all the same is in another row.
        missing = abs(whole - total[month]) > ROUNDING
        if missing and not held:
            raise Refusal(f"the districts of table {table} do not add up in {month}")
        for d, tons in sums.items():
            if not (missing and d in held):
                found[d][i] = tons
    return found


def demand_by_area(cells, areas):
    """Portland and blended cement that each of USGS's areas took, month by month."""
    found = []
    for area in areas:
        portland, blended = cells["2A", area], cells.get(("2B", area), {})
        found.append([None if portland.get(m) is None else portland[m] + (blended.get(m) or 0) for m in MONTHS])
    return found


def places(table):
    """(USGS's areas in order, the number of the area that each county of the haul table lies in)."""
    names = {code: name for name, code in mt.STATES.items()}
    divided = ht.areas(ht.counties())
    of = [divided.get(names[p[0]], {}).get(p[1], names[p[0]]) for p in table["places"]]
    areas = sorted(set(of))
    at = {area: n for n, area in enumerate(areas)}
    return areas, [at[area] for area in of]


def supply(cost, tons, taken, reach_m, of, areas, settled):
    """Tons that each origin sends to each area if a county's share falls with distance and all totals are kept."""
    near = [[math.exp(-c / reach_m) for c in row] for row in cost]
    columns = list(zip(*near))
    pull = [1.0] * len(taken)
    push, off = [0.0] * len(tons), 1.0
    while off > settled:
        before, push = push, [t / sum(map(float.__mul__, row, pull)) for t, row in zip(tons, near)]
        off = max(abs(b / p - 1) for b, p in zip(before, push) if p)
        pull = [t / sum(map(float.__mul__, column, push)) if t else 0.0 for t, column in zip(taken, columns)]
    sent = [[0.0] * areas for _ in tons]
    for p, row, into in zip(push, near, sent):
        for j, area in enumerate(of):
            into[area] += p * row[j] * pull[j]
    return sent


def totals_of(year, origins, tons, taken, of, shipped, demand):
    """(tons of each origin, tons of each county) in another year, in the order of today's `tons` and `taken`.

    USGS's totals of districts and areas are of that year. Its imports are shared by the ports, and an area's cement by
    its counties, as they are today.
    """
    months = [t for t, month in enumerate(MONTHS) if month.startswith(f"{year}-")]
    now = [0] * len(demand)
    for t, area in zip(taken, of):
        now[area] += t
    then = [sum(row[t] for t in months) for row in demand]
    counties = [t * then[area] / now[area] for t, area in zip(taken, of)]
    made = [sum(shipped[o["name"]][t] for t in months) if o["kind"] == "plants" else 0 for o in origins]
    ports = sum(t for t, o in zip(tons, origins) if o["kind"] == "port")
    left = sum(then) - sum(made)
    if left <= 0:
        raise Refusal(f"the plants shipped more in {year} than the states took")
    return [float(m) if o["kind"] == "plants" else left * t / ports for m, t, o in zip(made, tons, origins)], counties


def solve(a, b):
    """x of a·x = b, by elimination with the largest pivot."""
    rows = [list(row) + [v] for row, v in zip(a, b)]
    n = len(rows)
    for i in range(n):
        top = max(range(i, n), key=lambda r: abs(rows[r][i]))
        if not rows[top][i]:
            raise Refusal("the months do not tell the effects apart")
        rows[i], rows[top] = rows[top], rows[i]
        for r in range(n):
            if r != i:
                share = rows[r][i] / rows[i][i]
                rows[r] = [x - share * y for x, y in zip(rows[r], rows[i])]
    return [rows[i][n] / rows[i][i] for i in range(n)]


class Sums:
    """What least squares needs to know of some rows; those of several years add up."""

    def __init__(self, n):
        self.xx, self.xy = [[0.0] * n for _ in range(n)], [0.0] * n

    def row(self, x, y):
        for i, a in enumerate(x):
            self.xy[i] += a * y
            for j, b in enumerate(x):
                self.xx[i][j] += a * b

    @staticmethod
    def fit(parts):
        n = len(parts[0].xy)
        return solve([[sum(p.xx[i][j] for p in parts) for j in range(n)] for i in range(n)],
                     [sum(p.xy[i] for p in parts) for i in range(n)])


def fit(rows):
    """Coefficients of rows (month's number, x, y), and the spread of their sum when each year is left out in turn."""
    years = {}
    for t, x, y in rows:
        years.setdefault(t // YEAR, Sums(len(x))).row(x, y)
    parts = list(years.values())
    whole = Sums.fit(parts)
    left = [sum(Sums.fit([p for p in parts if p is not one])) for one in parts]
    mean, n = sum(left) / len(left), len(left)
    return whole, math.sqrt((n - 1) / n * sum((x - mean) ** 2 for x in left))


def mean_error(rows, coefficients=None):
    """(mean size of what is left of y, its mean square)."""
    left = [y - (sum(map(float.__mul__, coefficients, x)) if coefficients else 0.0) for _, x, y in rows]
    return sum(map(abs, left)) / len(left), sum(e * e for e in left) / len(left)


def captured():
    """When the last of the reports to LAST was fetched, in microseconds since 1970."""
    when = [f["fetched_at"] for f in json.loads(LISTING.read_text(encoding="utf-8"))["files"]
            if not (issue := re.search(r"mis-(\d{4})(\d\d)-", f["url"])) or f"{issue[1]}-{issue[2]}" <= LAST]
    return int(dt.datetime.fromisoformat(max(when)).timestamp()) * MILLION


def two(x):
    """Two decimals, and no minus sign before a zero."""
    return f"{round(x, 2) + 0.0:.2f}"


def percent(x, places=2):
    return f"{100 * x:.{places}f}"


def misses(shipped, guess, months):
    """The mean error of a guess (district's number, month) at the logarithm of the districts' shipments."""
    names = [d for d in LABELS if d != IMPORTS]
    found = [abs(math.log(guess(i, t) / shipped[d][t])) for i, d in enumerate(names) for t in months
             if shipped[d][t] and shipped[d][t - YEAR]]
    return sum(found) / len(found)


def moved(shipped, demand, share):
    """Guesses a district's shipments: a year before, and its part of what each area took more or less since."""
    names, total = list(LABELS), [sum(column) for column in zip(*share)]
    part = [[x / whole for x, whole in zip(row, total)] for row in share]
    more = [[now[t] - now[t - YEAR] for now in demand] for t in range(YEAR, len(MONTHS))]
    return lambda i, t: shipped[names[i]][t - YEAR] + sum(map(float.__mul__, part[i], map(float, more[t - YEAR])))


def best_reach(shipped, demand, maps):
    """The reach whose map errs least on the years to 2015."""
    return min(maps, key=lambda reach: (misses(shipped, moved(shipped, demand, maps[reach]), range(YEAR, CUT)), reach))


def check_demand(shipped, demand, maps, reach):
    """How far the shipments of a month lie from what the same month a year before leads one to expect."""
    nation = [sum(row[t] for row in demand) for t in range(len(MONTHS))]
    names, early, late = list(LABELS), range(YEAR, CUT), range(CUT, len(MONTHS))
    guesses = {"map": moved(shipped, demand, maps[reach]),
               "nation": lambda i, t: shipped[names[i]][t - YEAR] * nation[t] / nation[t - YEAR],
               "year_before": lambda i, t: shipped[names[i]][t - YEAR]}
    ahead = sum(misses(shipped, guesses["map"], [t]) < misses(shipped, guesses["nation"], [t]) for t in late)
    return {
        "tried_to_2015": {str(km): percent(misses(shipped, moved(shipped, demand, share), early))
                          for km, share in maps.items()},
        "to_2015": {name: percent(misses(shipped, guess, early)) for name, guess in guesses.items()},
        "from_2016": {name: percent(misses(shipped, guess, late)) for name, guess in guesses.items()},
        "months": str(len(late)), "months_ahead": str(ahead),
    }


def surprises(shipped, clinker, demand, share):
    """{district: ([shipments], [clinker])} beyond what the same month a year before and the change in demand say."""
    found = {}
    for i, d in enumerate(LABELS):
        whole = sum(share[i])
        rows = []
        for series in (shipped[d], clinker[d]):
            row = [None] * len(MONTHS)
            for t in range(YEAR, len(MONTHS)):
                if series[t] is not None and series[t - YEAR] is not None:
                    grown = sum(s * now[t] / now[t - YEAR] for s, now in zip(share[i], demand)) / whole
                    row[t] = series[t] - series[t - YEAR] * grown
            rows.append(row)
        found[d] = rows
    return found


def stand_ins(share):
    """[i][d]: the part of d's customers that turn to origin i if each area's other suppliers keep their sizes."""
    total = [sum(column) for column in zip(*share)]
    n = len(share)
    found = [[0.0] * n for _ in range(n)]
    for d in range(n):
        for a, whole in enumerate(total):
            rest = whole - share[d][a]
            for i in range(n):
                if i != d:
                    found[i][d] += share[d][a] / sum(share[d]) * share[i][a] / rest
    return found


def loss_rows(shipped, odd, first, last, leads=0):
    """(month, clinker's surprises in it and the five before, shipments' surprise), in the district's usual months."""
    found = []
    for d in LABELS:
        if d == IMPORTS:
            continue
        size = sum(filter(None, shipped[d])) / sum(1 for x in shipped[d] if x)
        for t in range(max(first, YEAR + LAGS), last - leads):
            x, y = [odd[d][1][t - k] for k in range(-leads, LAGS)], odd[d][0][t]
            if y is not None and None not in x:
                found.append((t, [v / size for v in x], y / size))
    return found


def handed_over(odd, turn):
    """The surprises again: each district's clinker less what the map would hand it of the others' losses.

    Only months in which every district's clinker is known are left; the second answer has the plain surprises there.
    """
    names = [d for d in LABELS if d != IMPORTS]
    known = [all(odd[d][1][t] is not None for d in names) for t in range(len(MONTHS))]
    net, plain = {}, {}
    for i, d in enumerate(names):
        made = [odd[d][1][t] if known[t] else None for t in range(len(MONTHS))]
        others = [sum(turn[i][j] * odd[e][1][t] for j, e in enumerate(names)) if known[t] else None
                  for t in range(len(MONTHS))]
        plain[d] = [odd[d][0], made]
        net[d] = [odd[d][0], [None if m is None else m - o for m, o in zip(made, others)]]
    return net, plain


def check_neighbours(shipped, odd, turn):
    """Does it help to let the map hand a district's lost sales to others? The same months are asked both ways."""
    left = []
    for surprise in handed_over(odd, turn):
        rate, _ = fit(loss_rows(shipped, surprise, 0, CUT))
        late = loss_rows(shipped, surprise, CUT, len(MONTHS))
        years = sorted({t // YEAR for t, _, _ in late})
        left.append((1 - mean_error(late, rate)[1] / mean_error(late)[1],
                     [mean_error([row for row in late if row[0] // YEAR == year], rate)[1] for year in years]))
    (by_map, map_years), (alone, alone_years) = left
    return {"squares_explained": percent(by_map, 1), "loss_alone": percent(alone, 1), "years": str(len(map_years)),
            "years_ahead": str(sum(a < b for a, b in zip(map_years, alone_years)))}


def check_loss(shipped, clinker, demand, share):
    """(tons shipped less per million tons of clinker lost, by month; the spread of their sum; the tests)."""
    odd, end = surprises(shipped, clinker, demand, share), len(MONTHS)
    early, late = loss_rows(shipped, odd, 0, CUT), loss_rows(shipped, odd, CUT, end)
    old, old_spread = fit(early)
    now, spread = fit(late)
    before, square = mean_error(late)
    after, left = mean_error(late, old)
    ahead, _ = fit(loss_rows(shipped, odd, CUT, end, leads=3))
    return [round(x * MILLION) for x in now], round(spread * MILLION), {
        "sum_to_2015": two(sum(old)), "spread_to_2015": two(old_spread),
        "sum_from_2016": two(sum(now)), "spread_from_2016": two(spread),
        # Fitted on the years to 2015 and tested on the years since: the error in percent of a month's shipments.
        "unseen": {"error_without": percent(before), "error_with": percent(after),
                   "squares_explained": percent(1 - left / square, 1)},
        "neighbours": check_neighbours(shipped, odd, stand_ins(share)),
        # Shipments in a month against the clinker lost in the three months after it.
        "before": two(sum(ahead[:3])),
    }


def yearbook():
    """{district: its kilns, their tons a day, days of maintenance, and stocks at the end of 2023}."""
    rows, stocks = ht.yearbook(pt.CLINKER_SHEET), ht.yearbook(STOCK_SHEET)
    if (rows[2]["A"] != pt.CLINKER_TITLE or not stocks[2]["A"].startswith(STOCK_TITLE)
            or (stocks[6].get("N"), stocks[8].get(STOCK_COLUMN)) != ("2023", "stocks6")):
        raise Refusal("the yearbook's tables of kilns and stocks are not where they were")
    at = {row["A"].strip().rstrip("0123456789"): row for row in rows.values() if row.get("A")}
    cement = {row["A"].strip().rstrip("0123456789"): row for row in stocks.values() if row.get("A")}
    found = {}
    for d in LABELS:
        if d == IMPORTS:
            continue
        row = at[ht_name(d)]
        found[d] = {
            "kilns": int(row["K"]), "tons_a_day": round(Decimal(row["M"]) * 1000),
            "days_of_maintenance": f"{Decimal(row['O']):.1f}", "clinker_stock": str(int(row["W"]) * 1000),
            "cement_stock": str(sum(int(cement[part][STOCK_COLUMN]) * 1000 for part in STOCK_ROWS.get(d, [d])))}
    return found


def ht_name(district):
    """The yearbook's name of a district."""
    return "Indiana, Ohio" if district == "Indiana and Ohio" else district


def rank_correlation(xs, ys):
    """Spearman's: how far two lists agree on the order. Equal values share the mean of their ranks."""
    def ranks(values):
        return [sum(v < x for v in values) + (sum(v == x for v in values) - 1) / 2 for x in values]

    a, b = ranks(xs), ranks(ys)
    middle = (len(a) - 1) / 2
    a, b = [x - middle for x in a], [y - middle for y in b]
    return sum(map(float.__mul__, a, b)) / math.sqrt(sum(x * x for x in a) * sum(y * y for y in b))


def check_kilns(clinker, kilns):
    """Do USGS's months fit its yearbook's kilns? Neither number was used to make the other."""
    first = MONTHS.index("2023-01")
    days = [calendar.monthrange(int(m[:4]), int(m[5:]))[1] for m in MONTHS]
    used = [clinker[d][t] / (k["tons_a_day"] * days[t]) for d, k in kilns.items()
            for t in range(first, len(MONTHS)) if clinker[d][t] is not None]
    rough = []
    for d in kilns:
        rate = [None if x is None else x / n for x, n in zip(clinker[d], days)][10 * YEAR:]
        jumps = [b - (a + c) / 2 for a, b, c in zip(rate, rate[1:], rate[2:]) if None not in (a, b, c)]
        rough.append(math.sqrt(sum(j * j for j in jumps) / len(jumps)) / (sum(filter(None, rate)) / len(rate)))
    few = [1 / math.sqrt(k["kilns"]) for k in kilns.values()]
    return {"months": str(len(used)), "over_capacity": str(sum(x > 1 for x in used)), "busiest": percent(max(used), 0),
            "rank_correlation_of_jumps_with_few_kilns": f"{rank_correlation(few, rough):.3f}",
            "needed": ht.NEEDED}


def build():
    table = json.loads(ht.TABLE.read_text(encoding="utf-8"))
    cells = read_archive()
    shipped, clinker = by_district(cells, "1A"), by_district(cells, "4")
    areas, of = places(table)
    demand = demand_by_area(cells, areas)
    plants = [i for i, o in enumerate(table["origins"]) if o["kind"] == "plants"]
    ports = [i for i, o in enumerate(table["origins"]) if o["kind"] == "port"]
    if [table["origins"][i]["name"] for i in plants] != [d for d in LABELS if d != IMPORTS]:
        raise Refusal("the haul table has other districts")
    cost = ht.costs(table["origins"], [p[3:] for p in table["places"]])
    tons, taken = [int(o["tons"]) for o in table["origins"]], [int(p[2]) for p in table["places"]]

    def shares(reach, settled, tons, taken):
        sent = supply(cost, tons, taken, reach * 1000, of, len(areas), settled)
        return [sent[i] for i in plants] + [[sum(column) for column in zip(*(sent[i] for i in ports))]]

    old = totals_of(2015, table["origins"], tons, taken, of, shipped, demand)
    maps = {reach: shares(reach, ROUGHLY, *old) for reach in REACHES}
    reach = best_reach(shipped, demand, maps)
    maps[reach] = shares(reach, SETTLED, *old)
    demand_checks = check_demand(shipped, demand, maps, reach)
    per_million, spread, loss_checks = check_loss(shipped, clinker, demand, maps[reach])
    today = shares(reach, SETTLED, tons, taken)
    kilns = yearbook()
    columns = [ht.shares(MILLION, [round(x) for x in column]) for column in zip(*today)]
    sources = {k: table["sources"][k] for k in ("USGS-14", "MSHA-01", "USGS-05", "CEN-CENPOP", "CEN-GAZ")}
    sources["USGS-05"] = {**sources["USGS-05"], "member": "T2, T3 and T5"}
    months = json.dumps([shipped, clinker, demand]).encode()
    code = {name: short for name, short in mt.STATES.items()}
    return {
        "schema": "twin-shock/1", "months": [MONTHS[0], LAST], "year": MONTHS[WINDOW:],
        "days": [calendar.monthrange(int(m[:4]), int(m[5:]))[1] for m in MONTHS[WINDOW:]],
        "last_evidence_us": str(max(captured(), int(table["last_evidence_us"]))), "credit": table["credit"],
        "sources": sources,
        "archive": {"file": str(ARCHIVE.relative_to(ROOT)), "reports_to": LAST,
                    "months_sha256": hashlib.sha256(months).hexdigest()},
        "withheld": {name: [[MONTHS[t], d] for d in LABELS if d != IMPORTS or name == "shipments"
                            for t in range(len(MONTHS)) if series[d][t] is None]
                     for name, series in (("shipments", shipped), ("clinker", clinker))},
        "reach_km": str(reach),
        "loss": {"per_million": [str(x) for x in per_million], "spread": str(spread), "range": str(WIDTH * spread)},
        "checks": {"demand": demand_checks, "loss": loss_checks, "kilns": check_kilns(clinker, kilns)},
        "origins": [{"name": d, **kilns.get(d, {}),
                     **({} if d == IMPORTS else {"clinker": [str(x) for x in clinker[d][WINDOW:]]}),
                     "shipped": [str(x) for x in shipped[d][WINDOW:]]} for d in LABELS],
        "areas": [{"name": area, "state": code[area.partition(",")[0]],
                   "taken": [str(x) for x in row[WINDOW:]], "from": [str(x) for x in column]}
                  for area, row, column in zip(areas, demand, columns)],
    }


def span(table, start, months):
    """The numbers of the months from `start` on."""
    if start not in table["year"] or not 1 <= months <= YEAR - table["year"].index(start):
        raise Refusal(f"the months must lie within {table['year'][0]} and {table['year'][-1]}")
    first = table["year"].index(start)
    return range(first, first + months)


def half_up(n, d):
    """n/d to the nearest whole number, halves away from zero."""
    return (2 * abs(n) + d) // (2 * d) * (-1 if n < 0 else 1)


def kilns_down(table, district, kilns, start, months):
    """What a district ships less when some of its kilns stop, each with an equal share of what it made."""
    origin = next((o for o in table["origins"] if o["name"] == district and "kilns" in o), None)
    if origin is None or not 1 <= kilns <= origin["kilns"]:
        raise Refusal("a district has only so many kilns")
    lost = [half_up(int(origin["clinker"][t]) * kilns, origin["kilns"]) for t in span(table, start, months)]
    rate = [int(x) for x in table["loss"]["per_million"]]
    less = [half_up(sum(lost[t - k] * rate[k] for k in range(LAGS) if 0 <= t - k < months), MILLION)
            for t in range(months + LAGS - 1)]
    wide = half_up(sum(lost) * int(table["loss"]["range"]), MILLION)
    return {"clinker_lost": lost, "shipped_less": less, "total": sum(less),
            "range": [sum(less) - wide, sum(less) + wide]}


def demand_moves(table, state, percent_, start, months):
    """Tons that each origin ships more when a state takes some percent more in each of these months."""
    own = [a for a in table["areas"] if a["state"] == state]
    if not own or not -100 <= percent_ <= 100:
        raise Refusal("no such state, or more than all of its cement")
    found = [0] * len(table["origins"])
    for area in own:
        more = half_up(sum(int(area["taken"][t]) for t in span(table, start, months)) * percent_, 100)
        for i, tons in enumerate(ht.shares(abs(more), [int(x) for x in area["from"]])):
            found[i] += tons if more >= 0 else -tons
    return found


def encode(table):
    """One line per origin and per area."""
    def line(value):
        return json.dumps(value, ensure_ascii=False, separators=(",", ":"))

    return ("{" + ",\n".join(
        f"{line(k)}:" + ("[\n" + ",\n".join(map(line, v)) + "\n]" if k in ("origins", "areas") else line(v))
        for k, v in table.items()) + "}\n").encode()


def main():
    parser = argparse.ArgumentParser(description=__doc__.partition("\n")[0])
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--check", action="store_true")
    action.add_argument("--write", action="store_true")
    action.add_argument("--district")
    action.add_argument("--state")
    parser.add_argument("--kilns", type=int, default=1)
    parser.add_argument("--percent", type=int, default=-10)
    parser.add_argument("--from", dest="start")
    parser.add_argument("--months", type=int, default=1)
    args = parser.parse_args()
    if args.district or args.state:
        table = json.loads(TABLE.read_text(encoding="utf-8"))
        start = args.start or table["year"][0]
        if args.district:
            print(json.dumps(kilns_down(table, args.district, args.kilns, start, args.months)))
        else:
            moved = demand_moves(table, args.state, args.percent, start, args.months)
            print(json.dumps({o["name"]: tons for o, tons in zip(table["origins"], moved) if tons}))
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
    elif not TABLE.exists() or TABLE.read_bytes() != data:
        print(f"{TABLE} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['origins'])} origins, {len(table['areas'])} areas, "
          f"sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(f"refused: {why}", file=sys.stderr)
        sys.exit(3)
