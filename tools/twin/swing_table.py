"""Build archive/twin/swing.json: which kilns and which ports give way when the demand for cement changes (plan §44.37).

    python3 -I tools/twin/swing_table.py --check | --write
    python3 -I tools/twin/swing_table.py [--percent N [--area NAME]]
    python3 -I tools/twin/swing_table.py --extract  # from the stored yearbooks

From 2006 to 2009 the United States used 44% less cement. Kilns made 37% less clinker, and imports fell by 81%. So kilns
give way less than ports, and some places more than others. This rule says who (BD-124), with two numbers that are
fitted:

- Freight counts. Of two sources that are alike, one that is $`freight` a ton nearer sells e times as much.
- A district with idle kilns pulls harder: for each point of its capacity that it uses less, as if its cement were a
  hundredth of $`use` a ton cheaper, and dearer for each point more.

The second number says what happened and not why. Kilns that sell for less when they stand idle would look so, and so
would importers who ask more or stay away when demand falls. The prices that were paid do not decide it: a district's
price hardly followed its use (`full_kilns` in price.json).

Each area's demand is split among 18 districts of kilns and the ports by that rule. How strongly a source pulls
otherwise (its cost, its brand, its contracts) is worked out from one year, so that every source sends what it really
sent. Then the demand changes, and the split is found at which each district's use and its pull fit each other.
Without the second number everybody who sells in an area would lose the same share of it, which is what shock.json
says of the first months. This is a rule for years.

- Demand is what USGS's areas took (table 9 of its yearbooks, portland, blended and masonry cement), without Alaska,
  Hawaii and Puerto Rico. Imports are cement and clinker by customs district (table 18). Clinker and capacity are those
  of price.json. What the ports did not bring is taken to come from the kilns, so a ton of clinker stands for so much
  cement as it did in that year.
- Freight is the cheapest way of route.json, at rates of 2024, from the cheapest of a district's plants of today to
  each county, in the mean of an area by its people. Where no road from a plant or terminal is short enough for that
  table, trucks go on from the nearest county that the source does reach (4% of the people). Customs districts without
  a terminal there are left out (`left_out`, and their percent of all imports).
- `checks.fits`: the two numbers are fitted on the years to 2012 and judged on those from 2013, and the other way round.
  A pair of years up to five apart is one question: what did each source send in the later year, given only each area's
  demand and each district's capacity then? `misplaced` is the sum of all errors in percent of all tons, and
  `all_clinker` and `all_imports` are the errors of the two sums. The rules beside it know no places: `no_change`;
  `in_step`, everybody moves like the nation's demand; `follow`, kilns move by a fitted part of it and imports take the
  rest. `freight_alone` leaves out the second number. `years_worse` names the later years in which another rule
  misplaced fewer tons. For the two sums `follow` was a little nearer since 2013 and much farther off before, so what
  this rule adds in calm years is who gives way.
- `checks.near`: the pairs of numbers that misplace at most 0.2 points more than the best over all years: `freight`,
  `use`, percent misplaced, and by how many percent the kilns would make less if all demand fell by a fifth.
- `checks.other_places` is the least and the most that is misplaced if the sources trade their places.
- `checks.swings` shows two great changes, [this rule, really], with the numbers fitted on the other half.
- `checks.not_asked` says why nobody can ask about other things here. If a port's own landed price counted in full, the
  errors would be much larger (`port_prices`), so a customs duty cannot be judged. Using the capacity of the later year
  makes one half better and the other worse than the first year's (`first_capacity`), so a new or closed kiln cannot
  be judged either. These use the numbers fitted on all years.
- `miss` of a source is its mean error in percent of its mean tons, in the questions of `fits`. Most ports are so far
  off that only their sum should be used.

All sums are in whole numbers, so that every machine and the command find the same tons.
"""

import argparse
import copy
import csv
from fractions import Fraction
import hashlib
import importlib.util
import io
import json
from math import isqrt
import multiprocessing
from operator import mul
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


pr, rt = _load("price_table", HERE / "price_table.py"), _load("route_table", HERE / "route_table.py")
ht = _load("haul_table", HERE / "haul_table.py")
sk, pt, ROOT, Refusal, rounded = pr.sk, pr.pt, pr.ROOT, pr.Refusal, pr.rounded
TABLE = ROOT / "archive/twin/swing.json"
ANSWERS = ROOT / "fixtures/twin/swing_answers.json"
ASKED = ({}, {"percent": "-20"}, {"percent": "50"}, {"percent": "10", "area": "Texas, southern"},
         {"percent": "-50", "area": "Florida"})
EXTRACT = ROOT / "archive/twin/extract-swing"
DEMAND, IMPORTS = EXTRACT / "demand.csv", EXTRACT / "imports.csv"
CREDIT = ("U.S. Geological Survey, Minerals Yearbook, Cement; freight from the U.S. Department of Agriculture and the "
          "U.S. Department of Transportation. Computed from their data by this project")
FIRST, LAST = 2004, 2023
HALVES = (FIRST, 2012), (2013, LAST)
NEAR = Fraction(1, 5)  # points of misplaced tons
SPANS = range(1, 6)
FREIGHT, USE = (4, 5, 6, 8, 12), (0, 10, 20, 30, 40, 60)  # dollars a ton that are tried
FOLLOW = [Fraction(n, 20) for n in range(21)]
MOST = 50  # percent up or down that can be asked: the nation's own demand moved by 44% down and 41% up
APART = {"Alaska", "Hawaii", "Puerto Rico"}
PORT = re.compile(r"(Columbia-Snake|(?:U\.S\. )?Virgin Islands|Puerto Rico|San Juan|Dallas, Fort Worth, TX|"
                  r"[^,:]+, (?!BY)[A-Z]{2}\b)")
SAME = {"New York City, NY": "New York, NY", "Dallas, Fort Worth, TX": "Dallas-Fort Worth, TX",
        "St Albans, VT": "St. Albans, VT", "St Louis, MO": "St. Louis, MO", "Puerto Rico": "San Juan, PR",
        "San Juan": "San Juan, PR", "Virgin Islands": "U.S. Virgin Islands"}
# Sums without a name: the yearbook of 2011 gives the same tons for Tampa, and that of 2015 sums up the States.
UNNAMED = {2010: "Tampa, FL", 2015: "States"}
EARLIER = {("Nogales, AZ", 2004)}  # the yearbook of 2005 prints 546, and its own sum has the 847 of the year before
SITES = {"Columbia-Snake": ("Portland, OR",), "San Diego, CA": ("Los Angeles, CA",)}  # the nearest that has a terminal
TRADED = (3, 6, 9, 12, 15)  # by how many a source is moved on in the list
ONE, STRONG, WIDE = 10**9, 10**15, 10**29  # a factor of one, the pull of the strongest source, room for a share


# --- from the workbooks to the extracts

def sheets_of(book, words):
    found = [rows for rows in book.values() if re.search(words, " ".join(" ".join(r) for r in rows[:4]), re.I)]
    if not found:
        raise Refusal(f"no sheet has the title {words}")
    return found


def number(text, unit=1000):
    """A cell times `unit`; a footnote in its place says that it is less than half a unit.

    The workbook of 2013 has one such "(4)" as the number -4."""
    text = text.strip()
    if re.fullmatch(r"\(\d\)|-\d|--", text):
        return 0
    return pr.whole(text, unit)


def demand_rows(year, book):
    """(yearbook, area, year, tons of portland and blended cement, tons of masonry cement)."""
    at = part = None
    for rows in sheets_of(book, "SHIPMENTS TO FINAL CUSTOMER"):
        for row in rows:
            years = [j for j, c in enumerate(row) if re.fullmatch(r"20\d\d", c.strip())]
            if len(years) == 4:
                at = years
                if [int(row[j]) for j in at] != [year - 1, year] * 2:
                    raise Refusal(f"table 9 of {year} has other years")
                continue
            name = re.sub(r":?—.*|:$", "", sk.plain(row[0])) if row else ""
            if name in ("Destination", "Origin"):
                part = name
            elif part == "Destination" and at and len(row) > at[1] and name and row[at[0]].strip():
                cells = [number(row[j]) if j < len(row) else 0 for j in at]
                yield year, name, year - 1, cells[0], cells[2]
                yield year, name, year, cells[1], cells[3]


def import_rows(year, book):
    """(yearbook, customs district, year, tons, customs value, value with freight and insurance in dollars)."""
    at = place = None
    for rows in sheets_of(book, r"IMPORTS FOR CONSUMPTION OF HYDRAULIC CEMENT.*CUSTOMS\s+DISTRICT"):
        for row in rows:
            heads = [c.strip() for c in row]
            if heads.count("Quantity") == 2:
                at = [j for j, c in enumerate(heads) if c in ("Quantity", "Customs") or c.startswith("C.i.f")]
                if len(at) != 6:
                    raise Refusal(f"table 18 of {year} has {len(at)} columns")
                continue
            cells = [heads[j] if j < len(heads) else "" for j in at] if at else []
            found = PORT.match(heads[0]) if heads else None
            port = SAME.get(found[1], found[1]) if found else None
            if port and (not any(cells) or heads[0].endswith(":") or "Continued" in heads[0]):
                place = port  # the countries follow, and then their sum
            elif any(cells) and (port or heads[0] in ("Total", "Grand total")):
                name = port or (place or UNNAMED.get(year) if heads[0] == "Total" else "all")
                if name is None:
                    raise Refusal(f"table 18 of {year} has a sum of no customs district")
                place = None
                if name == "States":
                    continue
                yield year, name, year - 1, *(number(c) for c in cells[:3])
                yield year, name, year, *(number(c) for c in cells[3:])


def usgs_years():
    ma = _load("mis_archive", ROOT / "tools/data_rho/mis_archive.py")
    demand, imports = [], []
    for file in sk.listed():
        path, year = sk.stored(file), int(file["year"])
        if not path.exists() or pt.sha256(path) != file["sha256"]:
            raise Refusal(f"{path} is not the stored file; get it with tools/twin/stock_table.py --fetch")
        raw = path.read_bytes()
        book = (ma.xls if raw.startswith(b"\xd0\xcf\x11\xe0") else ma.mis).sheets(raw)
        demand += demand_rows(year, book)
        imports += import_rows(year, book)
    return demand, imports


DEMAND_HEAD = ("yearbook", "area", "year", "portland", "masonry")
IMPORTS_HEAD = ("yearbook", "port", "year", "tons", "customs", "landed")


def written(head, rows):
    f = io.StringIO()
    csv.writer(f, lineterminator="\n").writerows([head, *rows])
    return f.getvalue().encode()


# --- the rule

def power(x):
    """e to the x; both in billionths. Within two millionths of it, or three billionths where that is more."""
    y, term, total = x // 256, ONE, ONE
    for n in range(1, 7):
        term = term * y // (ONE * n)
        total += term
    for _ in range(8):
        total = total * total // ONE
    return total


class World:
    """The freight between sources and areas, seen by buyers to whom `freight` dollars a ton are worth a factor e."""

    def __init__(self, cents, kilns, freight):
        self.kilns, self.freight = kilns, freight
        nearest = [min(column) for column in zip(*cents)]
        self.rows = [[power(-(c - least) * ONE // (100 * freight)) for c, least in zip(row, nearest)] for row in cents]
        self.columns = [list(c) for c in zip(*self.rows)]

    def sent(self, pull, demand):
        """What each source sends if the areas split their demand by pull and freight."""
        part = [d * WIDE // max(sum(map(mul, pull, column)), 1) for d, column in zip(demand, self.columns)]
        return [p * sum(map(mul, row, part)) // WIDE for p, row in zip(pull, self.rows)]

    def pulls(self, supply, demand):
        """How strongly each source pulls if it sends `supply`, to a thousandth."""
        pull = [STRONG if s else 0 for s in supply]
        before = None
        for _ in range(1000):
            sent = self.sent(pull, demand)
            if all(abs(a - b) <= b // 1000 + 1 for a, b in zip(sent, supply)):
                return pull
            step = [s * ONE // max(a, 1) for s, a in zip(supply, sent)]
            # The two coasts hardly trade, and so they settle slowly against each other. Bolder steps are faster, but
            # they are taken only while they help.
            off = max(abs(r - ONE) for r, s in zip(step, supply) if s)
            bold, before = before is not None and off < before, off
            if bold:
                step = [r * isqrt(r * ONE) // ONE * isqrt(isqrt(r * ONE) * ONE) // ONE for r in step]
            pull = [p * r // ONE for p, r in zip(pull, step)]
            most = max(pull)
            pull = [max(p * STRONG // most, 1) if p else 0 for p in pull]
        raise Refusal("the pulls do not settle")

    def after(self, pull, demand, made, capacity, later, use, dearer=None):
        """(what each source sends, use of the districts' capacity in billionths) once pull and use fit each other.

        `made` and `capacity` are the districts' in the year of `pull`, `later` their capacity now. A ton of clinker
        stands for as much cement as `made` says. `dearer` is what the ports' cement costs more now, in cents."""
        before = [m * ONE // c for m, c in zip(made[0], capacity)]
        now, sent = before, None
        ports = [p * power(-c * ONE // (100 * self.freight)) // ONE
                 for p, c in zip(pull[self.kilns:], dearer or [0] * len(pull))]
        for _ in range(1000):
            kilns = [p * power(-use * (n - b) // self.freight) // ONE * new // old
                     for p, n, b, new, old in zip(pull, now, before, later, capacity)]
            sent = self.sent(kilns + ports, demand)
            found = [s * made[1] * ONE // (made[2] * c) for s, c in zip(sent, later)]
            gap = [f - n for f, n in zip(found, now)]
            if all(abs(g) < 20_000 for g in gap):
                return sent, found
            # Not the whole way, because a district that gets fuller pulls less: its sales fall by at most use / freight
            # * f of a point for each point. Three fifths of that settle fast, and always.
            now = [n + g * 5 * self.freight * ONE // (5 * self.freight * ONE + 3 * use * f)
                   for n, g, f in zip(now, gap, found)]
        raise Refusal("pull and use do not settle")


# --- the years

def read(path):
    with path.open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def last_printed(rows, name):
    """{(name, year): row} as the last yearbook has it, or the one before where the last one is at odds with itself."""
    found = {}
    for r in rows:
        key = r[name], int(r["year"])
        if key not in EARLIER or key not in found:
            found[key] = r
    return found


class Years:
    """All years as lists in one order: areas, districts, ports."""

    def __init__(self):
        rows = read(IMPORTS)
        demand, imports = last_printed(read(DEMAND), "area"), last_printed(rows, "port")
        self.route = json.loads(rt.TABLE.read_text(encoding="utf-8"))
        self.prices = json.loads(pr.TABLE.read_text(encoding="utf-8"))
        haul = json.loads(ht.TABLE.read_text(encoding="utf-8"))
        self.years = range(FIRST, LAST + 1)
        self.areas = sorted({a for a, _ in demand} - APART - {"Total", "Grand total"}
                            - {a for a, _ in demand if a.startswith("Foreign")})
        self.districts = [o["name"] for o in haul["origins"] if o["kind"] == "plants"]
        plants = {o["name"]: [s["id"] for s in o["sites"]] for o in haul["origins"]}
        known = {o["id"] for o in self.route["origins"]}
        self.ports, self.left_out, sites = [], [], [plants[d] for d in self.districts]
        for port in sorted({p for p, _ in imports} - {"all"}):
            if port.endswith((", AK", ", HI", ", PR")) or "Virgin" in port:
                continue
            towns = SITES.get(port) or [f"{town}{port[-4:]}" for town in port[:-4].split("-")]
            found = [f"port:{town}" for town in towns if f"port:{town}" in known]
            (self.ports if found else self.left_out).append(port)
            sites += [found] if found else []
        self.cents = freights(self.route, sites, self.areas)
        self.at_odds = [
            {"port": p, "year": str(y), "printed": printed[-1]["tons"], "used": imports[p, y]["tons"]}
            for p, y in sorted(EARLIER) for printed in [[r for r in rows if (r["port"], r["year"]) == (p, str(y))]]]

        def tons(rows, name, year, *keys):
            row = rows.get((name, year))
            return sum(int(row[k]) for k in keys) if row else 0

        rows = {(r["district"], int(r["year"])): r for r in self.prices["rows"]}
        self.demand = {y: [tons(demand, a, y, "portland", "masonry") for a in self.areas] for y in self.years}
        self.imports = {y: [tons(imports, p, y, "tons") for p in self.ports] for y in self.years}
        self.landed = {y: [tons(imports, p, y, "landed") for p in self.ports] for y in self.years}
        self.missing = {y: sum(tons(imports, p, y, "tons") for p in self.left_out) for y in self.years}
        self.clinker = {y: [int(rows[d, y]["made"]) for d in self.districts] for y in self.years}
        self.capacity = {y: [int(rows[d, y]["capacity"]) for d in self.districts] for y in self.years}
        self.price = {int(r["year"]): Fraction(r["price"]) for r in self.prices["nation"]}

    def ratio(self, year):
        """(clinker by district, all clinker, all cement of the kilns): what a ton of clinker stands for."""
        return self.clinker[year], sum(self.clinker[year]), sum(self.demand[year]) - sum(self.imports[year])

    def supply(self, year):
        made, clinker, cement = self.ratio(year)
        return [m * cement // clinker for m in made] + self.imports[year]


def freights(route, sites, areas):
    """Cents a ton from each source to each area: the cheapest of its sites for each county, by the counties' people."""
    ways, at = rt.Ways(route), {o["id"]: i for i, o in enumerate(route["origins"])}
    people = ht.counties()
    divided = ht.areas(people)
    of = {row[3]: (divided.get(state, {}).get(row[0], state), row[1], row[2])
          for state, rows in people.items() for row in rows}
    counties = [of[c[0]] for c in route["counties"]]
    if {a for a, _, _ in counties} != set(areas):
        raise Refusal("the yearbooks and the counties have other areas")
    longer = Fraction(route["checks"]["road"]["over_straight_line_quartiles"][1])
    rate = int(route["rates"]["truck"]["lines"][-1]["per_1000_km"]) * longer / 10**6  # thousandths of a dollar a metre
    others, found = {}, []

    def by_distance(j):
        if j not in others:
            others[j] = sorted((ht.metres(counties[j][2], c[2]), k) for k, c in enumerate(counties))
        return others[j]
    for ids in sites:
        best, far = {}, {}
        for i in ids:
            for j, (cost, _, _) in ways.best(at[i]).items():
                best[j] = min(cost, best.get(j, cost))
        for j in set(range(len(counties))) - set(best):
            away, k = next((away, k) for away, k in by_distance(j) if k in best)
            far[j] = best[k] + round(away * rate)
        sums = {a: [0, 0] for a in areas}
        for j, cost in [*best.items(), *far.items()]:
            area, heads, _ = counties[j]
            sums[area][0] += cost * heads
            sums[area][1] += heads
        found.append([rt.half_up(cost, 10 * heads) for cost, heads in sums.values()])
    return found


# --- the rule against the years

def pairs(first, last):
    return [(b, b + h) for h in SPANS for b in range(first, last + 1) if b + h <= last]


class Trial:
    """Every rule's answer to every question, and how far it is from the truth."""

    def __init__(self, years, known=None):
        self.y, self.worlds, self.pull, self.known = years, {}, {}, known or {}

    def told(self, b, t, freight, use, capacity=None, prices=False):
        """(clinker by district, imports by port) of year t by the rule of this table."""
        key = b, t, freight, use, capacity, prices
        if key not in self.known:
            self.known[key] = self.solved(*key)
        return self.known[key]

    def solved(self, b, t, freight, use, capacity, prices):
        y = self.y
        if freight not in self.worlds:
            self.worlds[freight] = World(y.cents, len(y.districts), freight)
        world = self.worlds[freight]
        if (b, freight) not in self.pull:
            self.pull[b, freight] = world.pulls(y.supply(b), y.demand[b])
        later = y.capacity[capacity or t]
        sent, found = world.after(self.pull[b, freight], y.demand[t], y.ratio(b), y.capacity[b], later, use,
                                  self.dearer(b, t) if prices else None)
        return [f * c // ONE for f, c in zip(found, later)], sent[len(later):]

    def dearer(self, b, t):
        """By how many cents a port's cement cost more in year t than in year b, beyond the rise of the mills' price."""
        y, found = self.y, []
        for before, now, tons, later in zip(y.landed[b], y.landed[t], y.imports[b], y.imports[t]):
            rise = 0
            if tons and later:
                rise = round(100 * (Fraction(now, later) * y.price[b] / y.price[t] - Fraction(before, tons)))
            found.append(max(-4000, min(4000, rise)))
        return found

    def followed(self, b, t, part):
        """Kilns move by `part` of the change of demand, each by its new capacity; imports share the rest alike."""
        y, (made, clinker, cement) = self.y, self.y.ratio(b)
        change = Fraction(sum(y.demand[t]), sum(y.demand[b])) - 1
        whole = clinker * (1 + part * change)
        weights = [Fraction(m * new, old) for m, new, old in zip(made, y.capacity[t], y.capacity[b])]
        rest = max(sum(y.demand[t]) - whole * Fraction(cement, clinker), 0)
        ports = sum(y.imports[b])
        return [whole * w / sum(weights) for w in weights], [rest * Fraction(p, ports) for p in y.imports[b]]

    def errors(self, found, t):
        """Tons in the wrong place among kilns and ports, the errors of both sums, and the true sums."""
        true = self.y.clinker[t], self.y.imports[t]
        return [sum(abs(a - b) for a, b in zip(f, x)) for f, x in zip(found, true)] + [
            abs(sum(f) - sum(x)) for f, x in zip(found, true)] + [sum(x) for x in true]

    def judged(self, rule, questions):
        """({question: errors}, tons in the wrong place in percent of all tons)."""
        each = {(b, t): self.errors(rule(b, t), t) for b, t in questions}
        return each, share(each.values(), (0, 1), (4, 5))


def share(errors, over, under):
    errors = list(errors)
    return 100 * Fraction(sum(e[i] for e in errors for i in over)) / sum(e[i] for e in errors for i in under)


def best(rules, trial, questions):
    """The key of the rule with the fewest tons in the wrong place; of equal ones the first."""
    return min(rules, key=lambda key: trial.judged(rules[key], questions)[1])


def grid(trial, uses=USE):
    return {(f, u): (lambda b, t, f=f, u=u: trial.told(b, t, f, u)) for f in FREIGHT for u in uses}


def solve_all(years, freight):
    """Every question with one weight of freight."""
    trial = Trial(years)
    for b, t in pairs(*HALVES[0]) + pairs(*HALVES[1]):
        for use in USE:
            trial.told(b, t, freight, use)
    return trial.known


def traded(years, step, fits):
    """Percent misplaced in both halves if each district and each port has the place of the one `step` further on."""
    n = len(years.districts)
    cents = [row[k:] + row[:k] for row in (years.cents[:n], years.cents[n:]) for k in [step % len(row)]]
    other = copy.copy(years)
    other.cents = cents[0] + cents[1]
    trial = Trial(other)
    return [trial.judged(lambda b, t, f=f: trial.told(b, t, int(f["freight"]), int(f["use"])),
                         pairs(*map(int, f["judged_on"])))[1] for f in fits]


def check_fits(trial):
    found = []
    follow = {p: (lambda b, t, p=p: trial.followed(b, t, p)) for p in FOLLOW}
    for fit, judge in (HALVES, HALVES[::-1]):
        known, asked = pairs(*fit), pairs(*judge)
        (freight, use), part = best(grid(trial), trial, known), best(follow, trial, known)
        alone = best(grid(trial, (0,)), trial, known)
        rules = {"this": grid(trial)[freight, use], "no_change": lambda b, t: (trial.y.clinker[b], trial.y.imports[b]),
                 "in_step": follow[Fraction(1)], "follow": follow[part], "freight_alone": grid(trial)[alone]}
        told = {name: trial.judged(rule, asked) for name, rule in rules.items()}
        mine = told["this"][0]
        by_year = {t: [q for q in asked if q[1] == t] for t in sorted({t for _, t in asked})}
        found.append({
            "fitted_on": [str(y) for y in fit], "judged_on": [str(y) for y in judge], "questions": str(len(asked)),
            "freight": str(freight), "use": str(use), "follow": rounded(part, 2),
            "misplaced": {name: rounded(x, 1) for name, (_, x) in told.items()},
            "all_clinker": {name: rounded(share(each.values(), (2,), (4,)), 1) for name, (each, _) in told.items()},
            "all_imports": {name: rounded(share(each.values(), (3,), (5,)), 1) for name, (each, _) in told.items()},
            "later_years": str(len(by_year)),
            "years_worse": {name: [str(t) for t, qs in by_year.items()
                                   if share((each[q] for q in qs), (0, 1), (4, 5))
                                   < share((mine[q] for q in qs), (0, 1), (4, 5))]
                            for name, (each, _) in told.items() if name != "this"}})
    return found


def check_swings(trial, fits):
    found = []
    # Each with the numbers of the half that does not hold it.
    for (b, t), fit in (((2006, 2009), fits[1]), ((2013, 2022), fits[0])):
        y, told = trial.y, trial.told(b, t, int(fit["freight"]), int(fit["use"]))

        def change(after, before):
            return rounded(100 * (Fraction(sum(after), sum(before)) - 1))
        found.append({"from": str(b), "to": str(t), "demand": change(y.demand[t], y.demand[b]),
                      **{name: [change(new, old[b]), change(old[t], old[b])]
                         for name, new, old in zip(("clinker", "imports"), told, (y.clinker, y.imports))}})
    return found


def check_not_asked(trial, freight, use):
    found = {}
    for name, kw in (("this", lambda b: {}), ("port_prices", lambda b: {"prices": True}),
                     ("first_capacity", lambda b: {"capacity": b})):
        def rule(b, t, kw=kw):
            return trial.told(b, t, freight, use, **kw(b))
        found[name] = [rounded(trial.judged(rule, pairs(*half))[1], 1) for half in HALVES]
    return found


def misses(trial, fits):
    """Each source's mean error in percent of its mean tons, over the questions that its numbers were not fitted on."""
    y, errors, tons = trial.y, None, None
    for fit in fits:
        for b, t in pairs(*map(int, fit["judged_on"])):
            told, true = trial.told(b, t, int(fit["freight"]), int(fit["use"])), y.clinker[t] + y.imports[t]
            off = [abs(a - x) for a, x in zip(told[0] + told[1], true)]
            errors = [a + x for a, x in zip(errors, off)] if errors else off
            tons = [a + x for a, x in zip(tons, true)] if tons else true
    return [rounded(Fraction(100 * a, x)) if x else None for a, x in zip(errors, tons)]


def build():
    y, known = Years(), {}
    with multiprocessing.get_context("fork").Pool(4) as pool:
        for part in pool.starmap(solve_all, [(y, f) for f in FREIGHT], chunksize=1):
            known |= part
        trial = Trial(y, known)
        fits = check_fits(trial)
        elsewhere = pool.starmap(traded, [(y, step, fits) for step in TRADED], chunksize=1)
    every = {key: trial.judged(rule, pairs(*HALVES[0]) + pairs(*HALVES[1]))[1] for key, rule in grid(trial).items()}
    freight, use = min(every, key=every.get)

    def pulls(freight):
        return World(y.cents, len(y.districts), freight).pulls(y.supply(LAST), y.demand[LAST])
    miss = misses(trial, fits)
    names = [("kilns", d) for d in y.districts] + [("port", p) for p in y.ports]
    tons = y.clinker[LAST] + y.imports[LAST]
    capacity = y.capacity[LAST] + [None] * len(y.ports)
    lost = Fraction(100 * sum(y.missing.values()), sum(map(sum, y.imports.values())) + sum(y.missing.values()))
    used = {**{k: y.prices["sources"][k] for k in ("USGS-05",)}, **y.route["sources"]}
    files = sk.digest(sk.FILES, DEMAND, IMPORTS, pr.TABLE, rt.TABLE)
    table = {
        "schema": "twin-swing/1",
        "last_evidence_us": max(y.prices["last_evidence_us"], y.route["last_evidence_us"], key=int),
        "credit": CREDIT, "sources": {**used, "USGS-05": {**used["USGS-05"], "files": files}},
        "year": str(LAST), "freight": str(freight), "use": str(use), "cement": str(y.ratio(LAST)[2]),
        "left_out": y.left_out, "left_out_percent": rounded(lost, 1), "at_odds": y.at_odds,
        "areas": [[a, str(t)] for a, t in zip(y.areas, y.demand[LAST])],
        "checks": {"fits": fits,
                   "other_places": [[rounded(pick(half), 1) for pick in (min, max)] for half in zip(*elsewhere)],
                   "swings": check_swings(trial, fits),
                   "not_asked": check_not_asked(trial, freight, use)},
        "origins": [{"name": n, "kind": k, "tons": str(t), "capacity": c and str(c), "miss": m, "pull": str(p),
                     "cents": [str(x) for x in row]}
                    for (k, n), t, c, m, p, row in zip(names, tons, capacity, miss, pulls(freight), y.cents)]}
    table["checks"]["near"] = []
    for (f, u), x in every.items():
        if x - every[freight, use] <= NEAR:
            origins = [{**o, "pull": str(p)} for o, p in zip(table["origins"], pulls(f))]
            fall = swung({**table, "freight": str(f), "use": str(u), "origins": origins}, -20, None)
            table["checks"]["near"].append([str(f), str(u), rounded(x, 2), fall["clinker"]["change_percent"]])
    return table


# --- the answers

def percent(n, d):
    return rounded(Fraction(100 * n, d), 1) if d else None


def swung(table, change, area):
    """What each source sends if the demand of the areas, or of one, changes by so many percent.

    `too_full` names the districts that would have to make more than their capacity; others would send that cement.
    """
    kilns = [o for o in table["origins"] if o["kind"] == "kilns"]
    world = World([list(map(int, o["cents"])) for o in table["origins"]], len(kilns), int(table["freight"]))
    pull, made = [int(o["pull"]) for o in table["origins"]], [int(o["tons"]) for o in kilns]
    capacity, cement, use = [int(o["capacity"]) for o in kilns], int(table["cement"]), int(table["use"])
    demand = [int(t) for _, t in table["areas"]]
    asked = [t * (100 + change) // 100 if area in (None, a) else t for a, t in table["areas"] for t in [int(t)]]
    told = []
    for wanted in (demand, asked):
        sent, found = world.after(pull, wanted, (made, sum(made), cement), capacity, capacity, use)
        told.append(([f * c // ONE for f, c in zip(found, capacity)] + sent[len(kilns):], sent))
    (old, first), (new, then) = told
    rows = []
    for i, o in enumerate(table["origins"]):
        tons = int(o["tons"])
        row = {"name": o["name"], "kind": o["kind"], "before": o["tons"], "after": str(tons + new[i] - old[i]),
               "change_percent": percent(new[i] - old[i], tons), "use": None}
        if o["kind"] == "kilns":
            row["use"] = [percent(tons, capacity[i]), percent(tons + new[i] - old[i], capacity[i])]
        rows.append(row)
    n = len(kilns)
    gone = [sum(then[a:b]) - sum(first[a:b]) for a, b in ((0, n), (n, None))]
    return {"percent": str(change), "area": area, "demand": [str(sum(demand)), str(sum(asked))],
            "clinker": totals(rows[:n]), "imports": totals(rows[n:]),
            "kilns_part": percent(gone[0], sum(gone)),
            "too_full": [r["name"] for r in rows if r["use"] and Fraction(r["use"][1]) > 100], "origins": rows}


def totals(rows):
    before, after = (sum(int(r[k]) for r in rows) for k in ("before", "after"))
    return {"before": str(before), "after": str(after), "change_percent": percent(after - before, before)}


def answer(table, percent=None, area=None):
    """What `fconc twin swing` shows: the sources of the last year, and the change that was asked for."""
    if percent is None:
        if area is not None:
            raise Refusal("--area goes with --percent")
        return {"swung": None}
    if not re.fullmatch(r"-?[1-9][0-9]?", percent) or abs(int(percent)) > MOST:
        raise Refusal(f"--percent is from -{MOST} to {MOST} and not 0")
    if area is not None and area not in [a for a, _ in table["areas"]]:
        raise Refusal(f"no area is called {area!r}; `areas` lists them")
    return {"swung": swung(table, int(percent), area)}


def answers(table):
    found = [{"args": [w for name, value in asked.items() for w in (f"--{name}", value)],
              "data": answer(table, **asked)} for asked in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def encode(table):
    """One line for each source, so that a change is easy to see."""
    parts = []
    for key, value in table.items():
        if key == "origins":
            lines = ",\n".join(json.dumps(r, ensure_ascii=False) for r in value)
            parts.append(f"{json.dumps(key)}: [\n{lines}\n]")
        else:
            parts.append(f"{json.dumps(key)}: {json.dumps(value, ensure_ascii=False)}")
    return ("{\n" + ",\n".join(parts) + "\n}\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    for name in ("check", "write", "extract"):
        parser.add_argument(f"--{name}", action="store_true")
    parser.add_argument("--percent", metavar="N")
    parser.add_argument("--area", metavar="NAME")
    args = parser.parse_args()
    if args.extract:
        EXTRACT.mkdir(parents=True, exist_ok=True)
        demand, imports = usgs_years()
        DEMAND.write_bytes(written(DEMAND_HEAD, demand))
        IMPORTS.write_bytes(written(IMPORTS_HEAD, imports))
        return 0
    if not (args.check or args.write):
        table = json.loads(TABLE.read_text(encoding="utf-8"))
        shown = answer(table, args.percent, args.area)
        print(json.dumps({**shown, "checks": table["checks"]}, ensure_ascii=False, indent=1))
        return 0
    table = build()
    data = encode(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(answers(table))
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != answers(table):
        print(f"{TABLE} or {ANSWERS.name} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['origins'])} sources, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(why, file=sys.stderr)
        sys.exit(2)
