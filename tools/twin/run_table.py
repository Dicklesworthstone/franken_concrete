"""Build archive/twin/run.json: US cement run month by month, for two years, from what each area wants (plan §44.38).

    python3 -I tools/twin/run_table.py --check | --write
    python3 -I tools/twin/run_table.py [--start YYYY] [--percent N [--area NAME]]

USGS prints each month how much portland and blended cement each of 55 areas took, how much 18 districts of kilns and
the importers shipped, and how much clinker the kilns made (BD-125). A run knows the months before its start and is
then told only what the areas want. It works out who ships it and how much clinker is made, month after month, with
three fitted numbers:

- An area splits its demand among 18 districts and the ports as in swing.json: by how strongly a source pulls and by
  freight. A source that is $`freight` a ton nearer than another like it sells e times as much there. How strongly each
  one pulls is worked out from the twelve months before the start, so that every source sends what it really sent.
- A district that sells less than it did pulls harder, and one that sells more pulls less: for each percent of its
  sales as if its cement were a hundredth of $`use` cheaper or dearer.
- That does not happen at once. What counts is a mean of its sales against the same months of the year before the start.
  Each month moves it by one part in `memory`.

A district's kilns make as much clinker as in the twelve months before the start, spread over the months as in the five
years before it or as many as are known. If the sales of the last three months are a percent under those of the same
months before the start, they make a percent less. No number is fitted for that.

Where demand is not on record, an area takes what it took twelve months earlier. `--percent` changes the demand of all
areas, or of one, from the first month on.

- `checks.fits`: the numbers are fitted on the runs that start in January of 2006 to 2014 and judged on those of 2016
  to 2024, and the other way round. `misplaced` is the sum of all errors, of each district and of the imports in each
  month, in percent of all tons, for the first and the second year of the runs. The rules beside it know no places:
  `same`, each month as in the year before the start; `in_step`, everybody moves like the nation's demand; `follow`,
  kilns move by a fitted part of it and imports take the rest. `freight_alone` leaves the pulls as they are, which is
  what shock.json does. `clinker` is the same for the clinker of each district and month; there `usual` is what the
  kilns made in that month in the mean of five years, whatever is sold.
- `checks.off`: the mean and the largest error, in percent, of the sums of the first and of the second year, for this
  rule and for those that know no places.
- `checks.runs`: the error of these sums in every run, with its sign.
- `checks.part`: the errors of the clinker if the kilns followed their sales by a part and not in full, for the runs of
  each half: [part, all errors in percent of all tons, mean error of the yearly sums]. Since 2016 a half fits as well or
  better. In the slump before, only following in full does, and a rule has to hold there too. So the rule follows in
  full. That, and to start from last year's level, was chosen after a look at both halves.
- `checks.demand`: how far the nation's demand lay under and over that before the start, at most, in a year of these
  runs, in percent. Larger changes were never judged.
- `checks.near`: other numbers that misplace at most NEAR points more over all runs, and by how many percent the kilns
  would sell less in the second year by them if all demand fell by a fifth.
- `checks.stocks`: does what a district makes beyond what it sells in a run tell how its stocks changed? USGS counts
  them once a year (stock.json). It does not: "no change" is nearer. So a run says nothing about stocks.
- `miss` of a district: the mean error of a year's sales and of a year's clinker, in percent.

A run that starts in one of the judged years uses the numbers that were fitted on the other half, so its sales and
imports beside `really` are no hindsight. All others use the numbers that fit all of these runs best, and for 2015 and
2025 these know some of the same months. Each start names its own numbers.

`too_full` names the districts that would have to make more clinker in a year of the run than their kilns could in the
last yearbook before the start. In truth others would send part of that cement.

The areas take one to three percent less in a year than the sources ship, because some goes to Alaska, Hawaii, Puerto
Rico and abroad. That ratio is kept as it was before the start. Imports are divided among the ports as in the last
yearbook before the start; only their sum is shown. Freight is at the rates of swing.json, which are of 2024 for every
year. All sums are in whole numbers, so that every machine finds the same tons.
"""

import argparse
from fractions import Fraction
import hashlib
import importlib.util
import json
import multiprocessing
from pathlib import Path
import re
import statistics
import sys

HERE = Path(__file__).resolve().parent


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


sw, sh = _load("swing_table", HERE / "swing_table.py"), _load("shock_table", HERE / "shock_table.py")
st = _load("stock_table", HERE / "stock_table.py")
ROOT, Refusal, rounded, ONE = sw.ROOT, sw.Refusal, sw.rounded, sw.ONE
TABLE, ANSWERS = ROOT / "archive/twin/run.json", ROOT / "fixtures/twin/run_answers.json"
ASKED = ({}, {"percent": "-20"}, {"percent": "15", "area": "Texas, southern"}, {"start": "2008"}, {"start": "2023"},
         {"start": "2025", "percent": "-50", "area": "Florida"}, {"start": "2026", "percent": "10"})
CREDIT = ("U.S. Geological Survey, Mineral Industry Surveys and Minerals Yearbook, Cement; freight from the U.S. "
          "Department of Agriculture and the U.S. Department of Transportation. Computed from their data by this "
          "project")
MONTHS, YEAR, SPAN, USUAL, LATELY = sh.MONTHS, 12, 24, 5, 3
HALVES = range(2006, 2015), range(2016, 2025)
FREIGHT, USE, MEMORY = (4, 5, 6, 8, 12), (0, 10, 20, 30, 40, 60), (3, 6, 12, 24, 48)  # dollars a ton, and months
PARTS = [Fraction(n, 20) for n in range(21)]
NEAR = Fraction(1, 10)  # points of misplaced tons
SIXTIETHS = 60  # the mean of one to five whole numbers is a whole number of these


class Record:
    """All months as lists in one order: areas, districts."""

    def __init__(self):
        swing = json.loads(sw.TABLE.read_text(encoding="utf-8"))
        cells = sh.read_archive()
        self.areas = [a for a, _ in swing["areas"]]
        self.districts = [o["name"] for o in swing["origins"] if o["kind"] == "kilns"]
        self.ports = [o["name"] for o in swing["origins"] if o["kind"] == "port"]
        self.cents = [list(map(int, o["cents"])) for o in swing["origins"]]
        sold, made = sh.by_district(cells, "1A"), sh.by_district(cells, "4")
        self.wanted = sh.demand_by_area(cells, self.areas)
        self.sold = [sold[d] for d in self.districts]
        self.made = [made[d] for d in self.districts]
        self.imports = sold[sh.IMPORTS]
        self.capacity = {(r["district"], int(r["year"])): int(r["capacity"])
                         for r in json.loads(sw.pr.TABLE.read_text(encoding="utf-8"))["rows"] if r["capacity"]}
        shown = [*self.wanted, *self.sold, self.imports]
        if any(x is None for row in shown for x in row) or min(map(min, self.sold)) < 1:
            raise Refusal("a month of demand or of sales is missing")
        ports = sw.last_printed(sw.read(sw.IMPORTS), "port")
        self.by_port = {y: [int(ports[p, y]["tons"]) if (p, y) in ports else 0 for p in self.ports]
                        for y in range(2003, sw.LAST + 1)}

    def base(self, at):
        """(what each source shipped in the year before month `at`, what the areas took in it)."""
        year, by_port = slice(at - YEAR, at), self.by_port[self.yearbook(at)]
        imports = sum(self.imports[year])
        return ([sum(row[year]) for row in self.sold] + [imports * p // sum(by_port) for p in by_port],
                [sum(row[year]) for row in self.wanted])

    def whole(self, at):
        """(all that was shipped in the year before month `at`, all that the areas took)."""
        year = slice(at - YEAR, at)
        return tuple(sum(sum(row[year]) for row in rows) for rows in ([*self.sold, self.imports], self.wanted))

    def yearbook(self, at):
        """The last year before month `at` that the yearbooks have."""
        return min(2004 + at // YEAR - 1, sw.LAST)

    def demand(self, at, percent=0, area=None):
        """What the areas take in each month of a run."""
        found = []
        for name, row in zip(self.areas, self.wanted):
            known = row[at:at + SPAN]
            while len(known) < SPAN:
                known.append(known[len(known) - YEAR] if len(known) >= YEAR else row[at + len(known) - YEAR])
            found.append([t * (100 + percent) // 100 if area in (None, name) else t for t in known])
        return found


# --- the run

def pulls(record, at, freight):
    supply, demand = record.base(at)
    return sw.World(record.cents, len(record.districts), freight).pulls(
        [s * sum(demand) // sum(supply) for s in supply], demand)


def shipped(world, pull, before, whole, demand, use, memory):
    """(tons that each district sells, imports), month by month.

    `before` has the sales of each district in the twelve months before the start, and `whole` all that was shipped and
    all that the areas took in them."""
    kept = [ONE] * len(before)
    sold, imports = [], []
    for k in range(SPAN):
        kilns = [p * sw.power(-use * (n - ONE) // world.freight) // ONE for p, n in zip(pull, kept)]
        sent = world.sent(kilns + pull[len(kilns):], [row[k] for row in demand])
        tons = [s * whole[0] // whole[1] for s in sent]
        sold.append(tons[:len(kilns)])
        imports.append(sum(tons[len(kilns):]))
        kept = [n + (t * ONE // row[k % YEAR] - n) // memory for n, t, row in zip(kept, tons, before)]
    return [list(row) for row in zip(*sold)], imports


def same_months(made, at):
    """For each month of the year, its clinker in the last years before month `at`, without what USGS withheld."""
    found = [[made[t] for t in range(at + m - YEAR, -1, -YEAR)[:USUAL] if made[t] is not None] for m in range(YEAR)]
    if not all(found):
        raise Refusal("no year is known in which the kilns could have made what they usually do")
    return found


def steady(made, at):
    """What a district's kilns make in each month of a year that is like the one before month `at`: (parts, of what)."""
    usual = [sum(same) * SIXTIETHS // len(same) for same in same_months(made, at)]
    # Last year's level, by the months of it that USGS did not withhold.
    last = [(tons, u) for tons, u in zip(made[at - YEAR:at], usual) if tons is not None]
    return [u * sum(tons for tons, _ in last) for u in usual], sum(u for _, u in last)


def clinker(made, sold, at, run):
    """What a district's kilns make in each month of a run in which it sells `run`; `made` and `sold` are its record."""
    known, (parts, of), found = sold[:at] + run, steady(made, at), []
    for k in range(len(run)):
        lately = sum(known[at + k - i] for i in range(LATELY))
        then = sum(sold[at + k % YEAR - YEAR - i] for i in range(LATELY))
        found.append(parts[k % YEAR] * lately // (of * then))
    return found


# --- the checks

def january(year):
    return MONTHS.index(f"{year}-01")


def solve(record, freight, years):
    """What every rule with this freight ships in the runs that start in `years`."""
    world, found = sw.World(record.cents, len(record.districts), freight), {}
    for year in years:
        at = january(year)
        pull = pulls(record, at, freight)
        before = [row[at - YEAR:at] for row in record.sold]
        for use in USE:
            for memory in MEMORY if use else MEMORY[:1]:
                found[freight, use, memory, year] = shipped(world, pull, before, record.whole(at), record.demand(at),
                                                            use, memory)
    return found


def off(record, told, year, h):
    """(errors, tons) of a run's year `h`, over the districts, the imports and the months."""
    at, of = january(year), range(h * YEAR, (h + 1) * YEAR)
    rows = [*zip(told[0], record.sold), (told[1], record.imports)]
    return (sum(abs(run[k] - true[at + k]) for run, true in rows for k in of),
            sum(true[at + k] for _, true in rows for k in of))


def share(pairs):
    pairs = list(pairs)
    return 100 * Fraction(sum(a for a, _ in pairs)) / sum(b for _, b in pairs)


def judged(record, rule, years, hs=(0, 1)):
    return share(off(record, rule(y), y, h) for y in years for h in hs)


def simple(record, kind, part=None):
    """A rule that knows no places."""
    def rule(year):
        at = january(year)
        now = [sum(row[at + k] for row in record.wanted) for k in range(SPAN)]
        old = [sum(row[at + k % YEAR - YEAR] for row in record.wanted) for k in range(SPAN)]
        base = [[row[at + k % YEAR - YEAR] for k in range(SPAN)] for row in [*record.sold, record.imports]]
        if kind == "same":
            return base[:-1], base[-1]
        by = part if kind == "follow" else 1
        kilns = [[int(t + by * t * Fraction(n - o, o)) for t, n, o in zip(row, now, old)] for row in base[:-1]]
        if kind == "in_step":
            return kilns, [t * n // o for t, n, o in zip(base[-1], now, old)]
        whole = [sum(row[k] for row in base) for k in range(SPAN)]
        return kilns, [max(0, w * n // o - sum(row[k] for row in kilns))
                       for k, (w, n, o) in enumerate(zip(whole, now, old))]
    return rule


def clinker_off(record, run, year, h):
    at = january(year)
    pairs = [(abs(row[k] - made[at + k]), made[at + k]) for row, made in zip(run, record.made)
             for k in range(h * YEAR, (h + 1) * YEAR) if made[at + k] is not None]
    return sum(a for a, _ in pairs), sum(b for _, b in pairs)


def kilns_make(record, told, year):
    return [clinker(made, sold, january(year), run) for made, sold, run in zip(record.made, record.sold, told[0])]


def usually(record, year):
    """Clinker as in the mean of the same months of five years, whatever is sold."""
    return [[Fraction(sum(same), len(same)) for same in same_months(made, january(year))] * 2 for made in record.made]


def like(record, year, in_step):
    """Clinker as in the year before the start, or that moved like the nation's demand."""
    at, found = january(year), []
    for made in record.made:
        row = []
        for k in range(SPAN):
            t = at + k % YEAR - YEAR
            tons = made[t] if made[t] is not None else made[t - YEAR]
            old, now = (sum(area[m] for area in record.wanted) for m in (t, at + k))
            row.append(tons * now // old if in_step else tons)
        found.append(row)
    return found


def two(rule):
    return [rounded(rule(h), 1) for h in (0, 1)]


def check_fits(record, known):
    found, keys = [], sorted({k[:3] for k in known})
    for fit, judge in (HALVES, HALVES[::-1]):
        def told(key):
            return lambda year: known[(*key, year)]
        best = min(keys, key=lambda key: judged(record, told(key), fit))
        alone = min((k for k in keys if k[1] == 0), key=lambda key: judged(record, told(key), fit))
        by = min(PARTS, key=lambda p: judged(record, simple(record, "follow", p), fit))
        rules = {"this": told(best), "same": simple(record, "same"), "in_step": simple(record, "in_step"),
                 "follow": simple(record, "follow", by), "freight_alone": told(alone)}
        makes = {"this": lambda y: kilns_make(record, told(best)(y), y), "usual": lambda y: usually(record, y),
                 "same": lambda y: like(record, y, False), "in_step": lambda y: like(record, y, True)}
        found.append({
            "fitted_on": [str(fit[0]), str(fit[-1])], "judged_on": [str(judge[0]), str(judge[-1])],
            "freight": str(best[0]), "use": str(best[1]), "memory": str(best[2]), "follow": rounded(by, 2),
            "misplaced": {name: two(lambda h, rule=rule: judged(record, rule, judge, (h,)))
                          for name, rule in rules.items()},
            "clinker": {name: two(lambda h, made=made: share(clinker_off(record, made(y), y, h) for y in judge))
                        for name, made in makes.items()}})
    return found


def held_out(fits):
    """{year: the fit of the half that does not hold it}."""
    return {year: fit for fit, years in zip(fits, HALVES[::-1]) for year in years}


def numbers(fit):
    return int(fit["freight"]), int(fit["use"]), int(fit["memory"])


def sums(record, told, made, year):
    """For both years of a run: ([{sum: (run, record)} of each district], the same of all districts and the imports).

    Clinker that USGS withheld counts on neither side."""
    at, found = january(year), []
    for h in (0, 1):
        of, rows = range(h * YEAR, (h + 1) * YEAR), []
        for d in range(len(record.districts)):
            real = [record.made[d][at + k] for k in of]
            rows.append({"kilns": (sum(told[0][d][k] for k in of), sum(record.sold[d][at + k] for k in of)),
                         "clinker": (sum(made[d][k] for k in of), sum(real)) if None not in real else (0, 0)})
        whole = {key: tuple(map(sum, zip(*(r[key] for r in rows)))) for key in ("kilns", "clinker")}
        found.append((rows, {**whole, "imports": (sum(told[1][k] for k in of),
                                                  sum(record.imports[at + k] for k in of))}))
    return found


def check_off(record, runs, fits):
    """(mean and largest error of the yearly sums by each rule, every error of this rule with its sign)."""
    rules, found = {"this": runs}, {}
    for name in ("same", "in_step", "follow"):
        rules[name] = {year: sums(record, simple(record, name, Fraction(fit["follow"]))(year),
                                  like(record, year, name == "in_step"), year) for year, fit in held_out(fits).items()}
    for key in ("kilns", "imports", "clinker"):
        found[key] = {}
        for name, each in rules.items():
            if (key, name) != ("clinker", "follow"):  # that rule says nothing of clinker
                errors = [[100 * abs(Fraction(run[h][1][key][0]) / run[h][1][key][1] - 1) for run in each.values()]
                          for h in (0, 1)]
                found[key][name] = [[rounded(statistics.mean(e), 1), rounded(max(e), 1)] for e in errors]
    signed = [{"start": str(year), **{key: [percent(a - b, b) for _, whole in run for a, b in [whole[key]]]
                                      for key in ("kilns", "imports", "clinker")}}
              for year, run in sorted(runs.items())]
    return found, signed


def check_part(record, known, fits):
    """The errors of the clinker if the kilns followed their sales by a part and not in full, for each half's runs."""
    found = []
    for fit in fits:
        rows, years = [], range(int(fit["judged_on"][0]), int(fit["judged_on"][1]) + 1)
        for part in (Fraction(0), Fraction(1, 2), Fraction(1)):
            pairs, yearly = [], []
            for year in years:
                told, made = known[(*numbers(fit), year)], []
                for months, follows in zip(record.made, kilns_make(record, told, year)):
                    parts, of = steady(months, january(year))
                    made.append([a + part * (b - a) for a, b in zip([Fraction(p, of) for p in parts] * 2, follows)])
                pairs += [clinker_off(record, made, year, h) for h in (0, 1)]
                yearly += [100 * abs(Fraction(a) / b - 1) for _, whole in sums(record, told, made, year)
                           for a, b in [whole["clinker"]]]
            rows.append([rounded(part, 1), rounded(share(pairs), 1), rounded(statistics.mean(yearly), 1)])
        found.append({"judged_on": fit["judged_on"], "parts": rows})
    return found


def check_demand(record):
    found = []
    for year in [*HALVES[0], *HALVES[1]]:
        at = january(year)
        old, first, second = (sum(sum(row[at + a:at + a + YEAR]) for row in record.wanted) for a in (-YEAR, 0, YEAR))
        found += [Fraction(100 * (now - old), old) for now in (first, second)]
    return [rounded(min(found)), rounded(max(found))]


def check_stocks(record, known, fits):
    """Days of sales by which a district's counted stock changed over a run's two years, and what the run piles up."""
    counted = {(r["district"], int(r["year"])): r for r in json.loads(st.TABLE.read_text(encoding="utf-8"))["years"]}
    run_off, none_off = [], []
    for year, fit in held_out(fits).items():
        at, told = january(year), known[(*numbers(fit), year)]
        made = kilns_make(record, told, year)
        for d, name in enumerate(record.districts):
            rows = [counted.get((name, y)) for y in (year - 1, year, year + 1)]
            before = record.made[d][at - YEAR:at]
            if None in rows or None in before:
                continue
            ratio, year_sold = Fraction(rows[0]["cement_per_clinker"]), sum(record.sold[d][at - YEAR:at])
            usual = ratio * sum(before) - year_sold  # what goes other ways each year
            piled = ratio * sum(made[d]) - sum(told[0][d]) - 2 * usual
            changed = int(rows[2]["stock"][-1]) - int(rows[1]["stock"][0])
            run_off.append(abs(piled - changed) * 365 / year_sold)
            none_off.append(Fraction(abs(changed) * 365, year_sold))
    return {"counted": str(len(run_off)), "run": rounded(statistics.median(run_off), 1),
            "no_change": rounded(statistics.median(none_off), 1)}


def build():
    record, known = Record(), {}
    years = [*HALVES[0], *HALVES[1]]
    with multiprocessing.get_context("fork").Pool(4) as pool:
        for part in pool.starmap(solve, [(record, f, [y]) for f in FREIGHT for y in years], chunksize=1):
            known |= part
    every = {key: judged(record, lambda y, key=key: known[(*key, y)], years)
             for key in sorted({k[:3] for k in known})}
    best = min(every, key=every.get)
    fits = check_fits(record, known)
    runs = {}
    for year, fit in held_out(fits).items():
        told = known[(*numbers(fit), year)]
        runs[year] = sums(record, told, kilns_make(record, told, year), year)
    errors, signed = check_off(record, runs, fits)
    both = [rows for run in runs.values() for rows, _ in run]
    miss = {key: [rounded(share((abs(a - b), b) for rows in both for a, b in [rows[d][key]]), 1)
                  for d in range(len(record.districts))] for key in ("kilns", "clinker")}
    starts = []
    for at in [*map(january, range(HALVES[0][0], int(MONTHS[-1][:4]) + 1)), len(MONTHS)]:
        of = held_out(fits).get(2004 + at // YEAR) or {
            "freight": str(best[0]), "use": str(best[1]), "memory": str(best[2]),
            "fitted_on": [str(years[0]), str(years[-1])]}
        starts.append({"month": month_after(at), **{key: of[key] for key in ("freight", "use", "memory", "fitted_on")},
                       "pull": list(map(str, pulls(record, at, int(of["freight"])))),
                       "capacity": [str(record.capacity[d, record.yearbook(at)]) for d in record.districts]})
    swing, shock = (json.loads(t.read_text(encoding="utf-8")) for t in (sw.TABLE, sh.TABLE))
    used = {**shock["sources"], **swing["sources"]}
    files = sw.sk.digest(sh.ARCHIVE, sw.IMPORTS, sw.TABLE, sw.pr.TABLE, st.TABLE)
    table = {
        "schema": "twin-run/1",
        "last_evidence_us": max(swing["last_evidence_us"], shock["last_evidence_us"], key=int),
        "credit": CREDIT, "sources": {**used, "USGS-14": {**used["USGS-14"], "files": files}},
        "months": [MONTHS[0], MONTHS[-1]],
        "checks": {"fits": fits, "off": errors, "runs": signed, "part": check_part(record, known, fits),
                   "demand": check_demand(record), "stocks": check_stocks(record, known, fits)},
        "areas": record.areas, "imports": list(map(str, record.imports)), "starts": starts,
        "wanted": [list(map(str, row)) for row in record.wanted],
        "districts": [{"name": n, "miss": [miss["kilns"][d], miss["clinker"][d]],
                       "sold": list(map(str, record.sold[d])),
                       "clinker": [t if t is None else str(t) for t in record.made[d]]}
                      for d, n in enumerate(record.districts)]}
    near = []
    for (f, u, m), x in every.items():
        if x - every[best] <= NEAR:
            last = {**starts[-1], "freight": str(f), "use": str(u), "memory": str(m),
                    "pull": list(map(str, pulls(record, len(MONTHS), f)))}
            fall = run({**table, "starts": [last]}, record, None, -20, None)["years"][1]["kilns"]
            near.append([str(f), str(u), str(m), rounded(x, 2), fall["change_percent"]])
    table["checks"]["near"] = near
    return table


# --- the answers

def month_after(at):
    """The name of month `at`, also beyond the record."""
    return f"{2004 + at // YEAR}-{at % YEAR + 1:02}"


def percent(n, d):
    return rounded(Fraction(100 * n, d), 1) if d else None


def run(table, record, start, change, area):
    """The run from a January, or from the month after the record, with `change` percent more demand (in one area)."""
    at = len(MONTHS) if start is None else january(start)
    [begin] = [s for s in table["starts"] if s["month"] == month_after(at)]
    pull, (freight, use, memory) = list(map(int, begin["pull"])), numbers(begin)
    world = sw.World(record.cents, len(record.districts), freight)
    before = [row[at - YEAR:at] for row in record.sold]

    def go(change, area):
        demand = record.demand(at, change, area)
        sold, imports = shipped(world, pull, before, record.whole(at), demand, use, memory)
        made = [clinker(m, s, at, r) for m, s, r in zip(record.made, record.sold, sold)]
        return {"demand": [sum(c) for c in zip(*demand)], "kilns": [sum(c) for c in zip(*sold)], "imports": imports,
                "clinker": [sum(c) for c in zip(*made)]}, sold, made
    told, sold, made = go(change or 0, area)
    # Compared with the run that has the demand of the record, or with the twelve months before if that was asked for.
    beside = go(0, None)[0] if change else None
    real = {"kilns": record.sold, "imports": [record.imports], "clinker": record.made}
    known = min(SPAN, len(MONTHS) - at)

    def total(rows, k):
        cells = [row[at + k] for row in rows]
        return None if None in cells else str(sum(cells))
    # USGS withheld a district's clinker in two months of 2022.
    cells = [t for m in record.made for t in m[at - YEAR:at]]
    clinker_before = None if None in cells else sum(cells)
    years = []
    for h in (0, 1):
        of = slice(h * YEAR, (h + 1) * YEAR)
        row = {"months": [month_after(at + h * YEAR), month_after(at + (h + 1) * YEAR - 1)]}
        for key in ("demand", "kilns", "imports", "clinker"):
            tons = sum(told[key][of])
            other = sum(beside[key][of]) if beside else {
                "demand": record.whole(at)[1], "kilns": sum(map(sum, before)),
                "imports": sum(record.imports[at - YEAR:at]), "clinker": clinker_before}[key]
            row[key] = {"tons": str(tons), "beside": other and str(other),
                        "change_percent": other and percent(tons - other, other)}
            if key != "demand":
                cells = [total(real[key], k) if k < known else None for k in range(SPAN)][of]
                row[key]["really"] = None if None in cells else str(sum(map(int, cells)))
        years.append(row)
    too_full = [n for n, m, most in zip(record.districts, made, begin["capacity"])
                if max(sum(m[:YEAR]), sum(m[YEAR:])) > int(most)]
    return {"start": month_after(at), "percent": None if change is None else str(change), "area": area,
            **{key: begin[key] for key in ("freight", "use", "memory", "fitted_on")},
            "known": str(known), "beside": "the_run_without_the_change" if beside else "the_year_before",
            "years": years, "too_full": too_full, "months": [month_after(at + k) for k in range(SPAN)],
            **{key: list(map(str, row)) for key, row in told.items()},
            "really": {key: [total(rows, k) if k < known else None for k in range(SPAN)] for key, rows in real.items()},
            "districts": [{"name": n, "sold": list(map(str, s)), "clinker": list(map(str, m))}
                          for n, s, m in zip(record.districts, sold, made)]}


def answer(table, record, start=None, percent=None, area=None):
    """What `fconc twin run` shows."""
    if start is not None and start + "-01" not in [s["month"] for s in table["starts"]]:
        raise Refusal("--start is a year from 2006 to 2026")
    if percent is None and area is not None:
        raise Refusal("--area goes with --percent")
    if percent is not None and (not re.fullmatch(r"-?[1-9][0-9]?", percent) or abs(int(percent)) > sw.MOST):
        raise Refusal(f"--percent is from -{sw.MOST} to {sw.MOST} and not 0")
    if area is not None and area not in table["areas"]:
        raise Refusal(f"no area is called {area!r}; `areas` lists them")
    return {"run": run(table, record, start and int(start), percent and int(percent), area)}


def answers(table, record):
    found = [{"args": [w for name, value in asked.items() for w in (f"--{name}", value)],
              "data": answer(table, record, **asked)} for asked in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def encode(table):
    """One line for each start, area and district, so that a change is easy to see."""
    parts = []
    for key, value in table.items():
        if key in ("starts", "wanted", "districts"):
            lines = ",\n".join(json.dumps(r, ensure_ascii=False) for r in value)
            parts.append(f"{json.dumps(key)}: [\n{lines}\n]")
        else:
            parts.append(f"{json.dumps(key)}: {json.dumps(value, ensure_ascii=False)}")
    return ("{\n" + ",\n".join(parts) + "\n}\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    for name in ("check", "write"):
        parser.add_argument(f"--{name}", action="store_true")
    for name, value in (("start", "YYYY"), ("percent", "N"), ("area", "NAME")):
        parser.add_argument(f"--{name}", metavar=value)
    args = parser.parse_args()
    if not (args.check or args.write):
        table = json.loads(TABLE.read_text(encoding="utf-8"))
        shown = answer(table, Record(), args.start, args.percent, args.area)
        print(json.dumps({**shown, "checks": table["checks"]}, ensure_ascii=False, indent=1))
        return 0
    table, record = build(), Record()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(answers(table, record))
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != answers(table, record):
        print(f"{TABLE} or {ANSWERS.name} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['starts'])} starts, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(why, file=sys.stderr)
        sys.exit(2)
