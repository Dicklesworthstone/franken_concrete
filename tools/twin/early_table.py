#!/usr/bin/env python3
"""Build archive/twin/early.json: what an early break of a concrete says about its 28-day test (plan §44.52, BD-139).

    python3 -I tools/twin/early_table.py --check | --write

Sites break a cylinder or two after a week to see where a concrete is heading. The usual reading is a percentage: at 7
days it has 70% of its strength at 28. This program asks what real samples did. `archive/twin/strength/tests.csv`
(`strength_extract.py`) has seven years of a state's breaks, and thousands of its samples were broken early and again at
28 days.

The rule: the strength still to come does not depend on how strong the concrete is. It is

    level * month * ln(28 / age)   psi,

with one `level` for all concretes and all ages from 1 to 14 days, and a factor for the month in which the sample was
made. What single samples miss it by grows with the square root of ln(28 / age); in that unit all ages share one list
of misses (`misses`).

- `level` is fitted on the newest year of the lists, because the gain has become smaller over the years (`by_year`);
  `checks.years_back` tries longer memories. The factors of the months are fitted on all years.
- `misses` are honest forecasts: each year from the second on is told from the results that were known before it began.
- `own`: whoever has early and late breaks of the same mix can move the level towards their own. `checks.own_pairs`
  finds how many pairs weigh as much as the lists.
- `checks.rivals`: contracts told by rules that were fitted without them, beside the two printed curves: ACI 209's
  t / (4 + 0.85 t) for moist-cured Type I cement, and fib Model Code 2010's exp(0.25 (1 - sqrt(28 / t))).
- `checks.chances`: how often a sample stayed below a strength when the misses of the other years told a chance for it,
  in all, by year, by age and for the weakest breaks.
- `left_out`: early breaks without a 28-day test; samples that would have lost more than a fifth of their strength,
  which concrete does not do, so one of the numbers must be wrong; and concretes specified above 5,000 psi. These gained
  more than the others did in the same years.
- `checks.odd_breaks`: how much of an unusual early break of a mix comes back at 28 days.
- `checks.warned`: the samples that the rule would have named, at the strength that was required and a little above it.
- `checks.elsewhere`: the same rule, not refitted, on concretes of laboratories in other places.
"""

import argparse
import collections
import csv
import datetime
import hashlib
import importlib.util
import json
import math
from pathlib import Path
import random
import sys

HERE = Path(__file__).resolve().parent


def beside(name):
    """A program of this folder as a module."""
    if name not in sys.modules:
        spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
        sys.modules[name] = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(sys.modules[name])
    return sys.modules[name]


strength, extract = beside("strength_table"), beside("strength_extract")
mean, half_up, point = strength.mean, strength.half_up, strength.point

ROOT = HERE.parents[1]
TESTS = strength.TESTS
TABLE, ANSWERS = ROOT / "archive/twin/early.json", ROOT / "fixtures/twin/early_answers.json"

EARLY = range(1, 15)
LATE = strength.AGES
REQUIRED = 5000  # psi: stronger concretes gained more, and all their samples are from two years
KEPT = 0.8  # of its early strength a concrete has at least so much at 28 days, or a number is wrong
YEARS_BACK = (1, 2, 3, 9)
WEIGHTS = (1, 2, 4, 8, 16, 32)
MOST_OWN = 30
STEP, LEAST, MOST = 50, -2500, 3500  # psi per root of ln(28 / age): where `misses` counts
CHANCES = {"1": 0.01, "5": 0.05, "10": 0.10}
GROUPS = (("1 to 2", 1, 2), ("3 to 6", 3, 6), ("7", 7, 7), ("8 to 13", 8, 13), ("14", 14, 14))
FOLDS = 10
DRAWS = 1000
SEED = 20261227
PLACES = 10_000  # `log` and `root` have four decimals


class Pair:
    """A sample broken early and at 28 days: strengths in psi, ages in days."""

    __slots__ = ("sample", "made", "mix", "contract", "required", "age", "early", "at", "late")

    def __init__(self, sample, required, age, early, at, late):
        self.sample, (self.made, self.mix, self.contract, _) = sample, sample
        self.required, self.age, self.early, self.at, self.late = required, age, early, at, late

    @property
    def log(self):
        return math.log(self.at / self.age)

    @property
    def gain(self):
        return self.late - self.early

    @property
    def known(self):
        """The day on which both strengths were known."""
        return self.made + datetime.timedelta(self.at)


def read_breaks():
    """The cylinders of each sample by age in days, and the strength that is most often required of each mix on a
    contract. Labels such as 121 and 121E are one sample; the letter tells which of its cylinders were broken early."""
    samples = collections.defaultdict(lambda: collections.defaultdict(list))
    required = collections.defaultdict(collections.Counter)
    with TESTS.open(encoding="utf-8", newline="") as f:
        for r in csv.DictReader(f):
            if strength.numbered(r["mix"]):
                made, label = datetime.date.fromisoformat(r["made"]), extract.number(r["cylinder"])
                samples[made, r["mix"], r["contract"], label][int(r["age"])] += map(int, r["psi"].split())
                required[r["mix"], r["contract"]][int(r["required"])] += 1
    return samples, {mix: max(some, key=lambda psi: (some[psi], psi)) for mix, some in required.items()}


def read_pairs():
    """Every early break of a sample that has a 28-day test of two cylinders or more, in the order of the days; those of
    concretes that are too strong; the early breaks without such a test; and the pairs with a number that must be wrong.
    """
    pairs, stronger, alone, misprints = [], [], [], []
    samples, required = read_breaks()
    for sample, breaks in sorted(samples.items()):
        psi = required[sample[1:3]]
        late = [age for age in LATE if len(breaks.get(age, ())) >= 2]
        for age in sorted(set(breaks) & set(EARLY)):
            early = mean(breaks[age])
            if not late:
                if psi <= REQUIRED:
                    alone.append((age, psi, early))
                continue
            pair = Pair(sample, psi, age, early, late[0], mean(breaks[late[0]]))
            (misprints if pair.late < KEPT * early else pairs if psi <= REQUIRED else stronger).append(pair)
    return pairs, stronger, alone, misprints


def weak(age, required, early):
    """A break that worries: after six days or more, less than eight tenths of what was specified."""
    return age >= 6 and 5 * early < 4 * required


# ---------------------------------------------------------------- the rule
def turn(month):
    """The middle of a month as a part of the year's circle."""
    return 2 * math.pi * (month - 0.5) / 12


def level(pairs, months):
    """Least squares with a variance that grows as ln(28 / age): one number for all of them."""
    return (math.fsum(p.gain * months[p.made.month - 1] for p in pairs)
            / math.fsum(p.log * months[p.made.month - 1] ** 2 for p in pairs))


def season(pairs):
    """The factors of the months: a wave over the year, fitted beside a level for each year."""
    months = [1.0] * 12
    by_year = collections.defaultdict(list)
    for p in pairs:
        by_year[p.made.year].append(p)
    for _ in range(30):
        levels = {year: level(some, months) for year, some in by_year.items()}
        rows = [[0.0] * 3 for _ in range(2)]
        for p in pairs:
            here = levels[p.made.year]
            x = (here * math.cos(turn(p.made.month)), here * math.sin(turn(p.made.month)))
            for i in range(2):
                for j in range(2):
                    rows[i][j] += x[i] * x[j] * p.log
                rows[i][2] += x[i] * (p.gain - here * p.log)
        c, s = strength.solve(rows)
        months = [1 + c * math.cos(turn(m)) + s * math.sin(turn(m)) for m in range(1, 13)]
    return months


def told(p, here, months):
    return p.early + here * months[p.made.month - 1] * p.log


def forecasts(pairs, back):
    """(pair, told strength, level, months) for every pair from the second year on, by what was known as its year
    began."""
    out = []
    first = pairs[0].made.year + (pairs[0].made.month > 6)  # The lists begin in December 2017.
    for year in range(first + 1, pairs[-1].made.year + 1):
        begins = datetime.date(year, 1, 1)
        past = [p for p in pairs if p.known < begins]
        months = season(past)
        here = level([p for p in past if p.made >= datetime.date(year - back, 1, 1)], months)
        out += [(p, told(p, here, months), here, months) for p in pairs if p.made.year == year]
    return out


def size(values):
    """The usual size of a miss."""
    return math.sqrt(mean([v * v for v in values]))


def part(ordered, share):
    """The value that this share of an ordered list lies below."""
    return ordered[min(int(share * len(ordered)), len(ordered) - 1)]


def in_roots(told_ones):
    """The misses in psi per root of ln(28 / age), ordered."""
    return sorted((p.late - guess) / math.sqrt(p.log) for p, guess, *_ in told_ones)


# ---------------------------------------------------------------- the checks
def aci(t):
    return t / (4 + 0.85 * t)


def fib(t):
    return math.exp(0.25 * (1 - math.sqrt(28 / t)))


def by_curve(curve, early, age, at=28):
    return early * curve(at) / curve(age)


def compared(rows):
    """Usual miss and average miss in psi, and the usual miss in percent, of the rule and of the two printed curves."""
    out = {"pairs": len(rows)}
    for n, name in enumerate(("rule", "aci_209", "fib_2010")):
        misses = [row[1 + n] - row[0] for row in rows]
        out[name] = {"usual_miss_psi": round(size(misses)), "on_average_psi": round(mean(misses)),
                     "usual_miss_percent": round(100 * size([math.log(row[1 + n] / row[0]) for row in rows]), 1)}
    return out


def rivals(pairs):
    """Every contract is told by a level and months that were fitted without it."""
    contracts = sorted({p.contract for p in pairs})
    random.Random(SEED).shuffle(contracts)
    fold = {contract: n % FOLDS for n, contract in enumerate(contracts)}
    rows = collections.defaultdict(list)
    for f in range(FOLDS):
        others = [p for p in pairs if fold[p.contract] != f]
        months = season(others)
        here = level(others, months)
        for p in pairs:
            if fold[p.contract] == f:
                rows[p.age].append((p.late, told(p, here, months), by_curve(aci, p.early, p.age, p.at),
                                    by_curve(fib, p.early, p.age, p.at), p.early))
    out = [{"age_days": name, "breaks": "all", **compared([r for age in range(low, high + 1) for r in rows[age]])}
           for name, low, high in GROUPS]
    seven = sorted(rows[7], key=lambda row: row[4])
    quarter = len(seven) // 4
    return out + [{"age_days": "7", "breaks": "weakest quarter", **compared(seven[:quarter])},
                  {"age_days": "7", "breaks": "strongest quarter", **compared(seven[-quarter:])}]


def years_back(pairs):
    out = []
    for back in YEARS_BACK:
        made = forecasts(pairs, back)
        by_year = collections.defaultdict(list)
        for p, guess, *_ in made:
            by_year[p.made.year].append(guess - p.late)
        out.append({"years": back, "usual_miss_psi": round(size([guess - p.late for p, guess, *_ in made]), 1),
                    "on_average_psi": [{"year": year, "psi": round(mean(v))} for year, v in sorted(by_year.items())]})
    return out


def inside(made):
    """How many of a hundred samples of each age ended in the range told for eight of ten."""
    ordered = in_roots(made)
    low, high = part(ordered, 0.1), part(ordered, 0.9)
    out = []
    for name, first, last in GROUPS:
        some = [(p.late - guess) / math.sqrt(p.log) for p, guess, *_ in made if first <= p.age <= last]
        out.append({"age_days": name, "pairs": len(some),
                    "inside_percent": round(100 * mean([low <= u <= high for u in some])),
                    "below_percent": round(100 * mean([u < low for u in some]))})
    return out


def weakest(made, ordered):
    """The samples whose early break was weak: how many low tests the chances told, and how many came. A sample that was
    broken early on several days counts once, with the average of its chances."""
    samples = collections.defaultdict(list)
    for p, guess, *_ in made:
        if weak(p.age, p.required, p.early):
            chance = share_below(ordered, (p.required - guess) / math.sqrt(p.log))
            samples[p.sample].append((chance, p.late < p.required))
    return {"samples": len(samples), "low_told": round(math.fsum(mean([c for c, _ in s]) for s in samples.values()), 1),
            "low_seen": sum(any(low for _, low in s) for s in samples.values())}


def share_below(ordered, value):
    return strength.bisect.bisect_left(ordered, value) / len(ordered)


def chances(made):
    """What the misses of the other years told, for strengths from 1,000 psi under the required one to 3,000 over it."""
    questions = []
    ages = collections.defaultdict(list)
    for p, *_ in made:
        ages[p.age].append(p.early)
    tenth = {age: part(sorted(early), 0.1) for age, early in ages.items()}
    for year in sorted({p.made.year for p, *_ in made}):
        ordered = in_roots([m for m in made if m[0].made.year != year])
        for p, guess, *_ in made:
            if p.made.year == year:
                for over in range(-1000, 3001, 500):
                    chance = share_below(ordered, (p.required + over - guess) / math.sqrt(p.log))
                    questions.append((chance, p.late < p.required + over, p))

    def row(name, some):
        return {**name, "questions": len(some), "told_percent": round(100 * mean([c for c, _, _ in some]), 1),
                "seen_percent": round(100 * mean([low for _, low, _ in some]), 1)}

    edges = (0, 0.01, 0.05, 0.2, 0.5, 0.8, 0.95, 1.000001)
    unsure = [q for q in questions if 0.05 <= q[0] < 0.95]
    return {
        "all": [row({"told_from_percent": round(100 * low), "told_to_percent": min(100, round(100 * high))},
                    [q for q in questions if low <= q[0] < high]) for low, high in zip(edges, edges[1:])],
        "told_5_to_95_by_year": [row({"year": year}, [q for q in unsure if q[2].made.year == year])
                                 for year in sorted({q[2].made.year for q in unsure})],
        "told_5_to_95_by_age": [row({"age_days": name}, [q for q in unsure if low <= q[2].age <= high])
                                for name, low, high in GROUPS],
        "told_5_to_95_weakest_tenth": row({}, [q for q in unsure if q[2].early <= tenth[q[2].age]]),
    }


def odd_breaks(pairs, here, months):
    """Of 7-day breaks: a mix's own breaks against its own average, and what of the difference is left at 28 days."""
    groups = collections.defaultdict(list)
    for p in pairs:
        if p.age == 7:
            groups[(p.mix, p.contract)].append(p)
    x, y, mixes = [], [], 0
    for some in groups.values():
        if len(some) >= 5:
            mixes += 1
            late = [p.late - here * months[p.made.month - 1] * p.log for p in some]
            x += [p.early - mean([q.early for q in some]) for p in some]
            y += [v - mean(late) for v in late]
    left = math.fsum(a * b for a, b in zip(x, y)) / math.fsum(a * a for a in x)
    return {"mixes_on_a_contract": mixes, "pairs": len(x), "usual_difference_psi": round(size(x)),
            "still_there_at_28_days_percent": round(100 * left)}


def own_pairs(made):
    """The forecasts again, with the pairs of the same mix that were known by the day of the early break."""
    by_mix = collections.defaultdict(list)
    for m in made:
        by_mix[m[0].mix].append(m)
    asked = []
    for some in by_mix.values():
        for p, guess, here, months in some:
            day = p.made + datetime.timedelta(p.age)
            before = [q for q, *_ in some if q.known <= day and q.made < p.made][-MOST_OWN:]
            if before:
                own = math.fsum(q.gain for q in before) / math.fsum(q.log * months[q.made.month - 1] for q in before)
                asked.append((len(before), p.late - guess, (own - here) * months[p.made.month - 1] * p.log,
                              p.late - mean([q.late for q in before])))
    def usual(some, weight):
        return size([miss - more * n / (n + weight) for n, miss, more, _ in some])
    best = min(WEIGHTS, key=lambda weight: usual(asked, weight))
    rows = []
    for low, high in ((1, 2), (3, 5), (6, 10), (11, MOST_OWN)):
        some = [a for a in asked if low <= a[0] <= high]
        rows.append({"pairs_from": low, "pairs_to": high, "samples": len(some),
                     "usual_miss_psi": {"lists_alone": round(size([a[1] for a in some])),
                                        "with_own_pairs": round(usual(some, best)),
                                        "own_pairs_alone": round(usual(some, 0)),
                                        "average_of_own_28_day_tests": round(size([a[3] for a in some]))}})
    return best, {"weights_tried": [{"weight": w, "usual_miss_psi": round(usual(asked, w), 1)} for w in WEIGHTS],
                  "by_number": rows}


def warned(made, ordered):
    """At the strength that was required, and 250 and 500 psi above it: how many pairs a chance of 5% or more names, how
    many low ones these chances add up to, and how many came. The same for all the pairs with less than 5%."""
    out = []
    for over in (0, 250, 500):
        rows = []
        for p, guess, *_ in made:
            limit = p.required + over
            rows.append((share_below(ordered, (limit - guess) / math.sqrt(p.log)), p.late < limit, p.sample))
        row = {"over_required_psi": over}
        for name, some in (("named", [r for r in rows if r[0] >= 0.05]),
                           ("not_named", [r for r in rows if r[0] < 0.05])):
            row[name] = {"pairs": len(some), "samples": len({r[2] for r in some}),
                         "low_told": round(math.fsum(r[0] for r in some), 1), "low_seen": sum(r[1] for r in some),
                         "low_samples_seen": len({r[2] for r in some if r[1]})}
        out.append(row)
    return out


def elsewhere(here):
    """Concretes of other places, cured in a laboratory near 73 F, told by the same level without a month."""
    sets = collections.OrderedDict()

    def add(name, curves):
        for ages in curves.values():
            if 28 in ages:
                sets.setdefault(name, []).extend((age, psi, ages[28]) for age, psi in ages.items() if 1 <= age <= 14)

    def kind(slag, ash):
        return ("cement, slag and ash" if slag and ash else "cement and slag" if slag
                else "cement and ash" if ash else "cement alone")

    mix = beside("mix_table")
    curves = collections.defaultdict(lambda: collections.defaultdict(list))
    rows = next(iter(mix.books.xls.sheets((mix.FOLDER / "yeh.xls").read_bytes()).values()))
    for row in rows[1:]:
        if any(row):
            *recipe, age, mpa = map(float, row[:9])
            curves[tuple(recipe)][round(age)].append(mpa * mix.PSI)
    for name in ("cement alone", "cement and ash", "cement and slag", "cement, slag and ash"):
        add(f"Yeh: {name}", {r: {a: mean(v) for a, v in ages.items()} for r, ages in curves.items()
                             if kind(r[1], r[2]) == name})
    curves = collections.defaultdict(dict)
    with (mix.FOLDER / "boxcrete.csv").open(encoding="utf-8", newline="") as f:
        for r in csv.DictReader(f):
            if float(r["Coarse Aggregates (kg/m3)"] or 0) and float(r["Temp (C)"]) == 22 and r["Strength (Mean)"]:
                name = kind(float(r["Slag (kg/m3)"]), float(r["Fly Ash (kg/m3)"]))
                key = (name, r["Mix Name"], r["Material Source"])
                curves[key][round(float(r["Time"]))] = float(r["Strength (Mean)"])
    for name in sorted({key[0] for key in curves}):
        add(f"BOxCrete: {name}", {key: ages for key, ages in curves.items() if key[0] == name})
    curves = collections.defaultdict(dict)
    with (ROOT / "archive/twin/ripe/tests.csv").open(encoding="utf-8", newline="") as f:
        for r in csv.DictReader(f):
            days = float(r["days"])
            if r["cured"] == "lab" and abs(days - round(days)) < 0.2:
                age = 28 if round(days) in (27, 28, 29) else round(days)
                curves[(r["document"], r["mix"])][age] = float(r["psi"])
    for name in sorted({key[0] for key in curves}):
        add(name, {key: ages for key, ages in curves.items() if key[0] == name})
    out = []
    for name, some in sets.items():
        if len(some) >= 10:
            rows = [(late, early + here * math.log(28 / age), by_curve(aci, early, age), by_curve(fib, early, age))
                    for age, early, late in some]
            gains = sorted((late - early) / math.log(28 / age) for age, early, late in some)
            out.append({"concretes": name, "average_28_day_psi": round(mean([late for *_, late in some])),
                        "level_psi": round(strength.statistics.median(gains)), **compared(rows)})
    return out


# ---------------------------------------------------------------- the table
def by_year(pairs, months):
    """The level of each year, with a range from drawing its contracts again."""
    draw = random.Random(SEED)
    out = []
    for year in sorted({p.made.year for p in pairs}):
        contracts = collections.defaultdict(list)
        for p in pairs:
            if p.made.year == year:
                contracts[p.contract].append(p)
        some = [p for group in contracts.values() for p in group]
        if len(some) < 20:
            continue
        sums = [(math.fsum(p.gain * months[p.made.month - 1] for p in group),
                 math.fsum(p.log * months[p.made.month - 1] ** 2 for p in group)) for group in contracts.values()]
        drawn = []
        for _ in range(DRAWS):
            again = draw.choices(sums, k=len(sums))
            drawn.append(math.fsum(a for a, _ in again) / math.fsum(b for _, b in again))
        drawn.sort()
        out.append({"year": year, "pairs": len(some), "contracts": len(contracts),
                    "level_psi": round(level(some, months)),
                    "from_psi": round(part(drawn, 0.05)), "to_psi": round(part(drawn, 0.95))})
    return out


def by_strength(pairs, months):
    """7-day breaks from the weakest tenth to the strongest: what was still to come."""
    some = sorted((p for p in pairs if p.age == 7), key=lambda p: p.early)
    cuts = [round(share * len(some)) for share in (0, 0.1, 0.25, 0.5, 0.75, 0.9, 1)]
    return [{"from_psi": round(group[0].early), "to_psi": round(group[-1].early), "pairs": len(group),
             "gain_psi": round(mean([p.gain for p in group])),
             "gain_percent": round(100 * mean([p.gain / p.early for p in group])),
             "level_psi": round(level(group, months))}
            for group in (some[a:b] for a, b in zip(cuts, cuts[1:]))]


def build():
    pairs, stronger, alone, misprints = read_pairs()
    months = [round(f, 3) for f in season(pairs)]
    newest = max(p.made.year for p in pairs)
    best = min(years_back(pairs), key=lambda row: row["usual_miss_psi"])["years"]
    here = round(level([p for p in pairs if p.made.year > newest - best], months))
    made = forecasts(pairs, best)
    ordered = in_roots(made)
    weight, own = own_pairs(made)
    years = by_year(pairs, months)
    strongest = max(p.required for p in pairs)
    then = {p.made.year for p in stronger}
    last = max(p.known for p in pairs)
    midnight = datetime.datetime.combine(last, datetime.time(), datetime.timezone.utc)
    table = {
        "schema": "fconc.twin-early.v1",
        "last_evidence_us": int(midnight.timestamp()) * 1_000_000,
        "credit": strength.CREDIT,
        "sources": {
            "pairs": len(pairs),
            "samples": len({p.sample for p in pairs}),
            "mixes": len({p.mix for p in pairs}),
            "contracts": len({p.contract for p in pairs}),
            "first_made": min(p.made for p in pairs).isoformat(),
            "last_made": max(p.made for p in pairs).isoformat(),
            "names_and_digests": "archive/twin/strength/lists.csv",
        },
        "left_out": {
            "without_a_28_day_test": len(alone), "of_these_weak": sum(weak(*a) for a in alone),
            "weak_ones_kept": sum(weak(p.age, p.required, p.early) for p in pairs),
            "more_than_a_fifth_lost": len(misprints),
            "specified_stronger": len(stronger), "level_of_these_psi": round(level(stronger, months)),
            "level_of_others_then_psi": round(level([p for p in pairs if p.made.year in then], months)),
        },
        "tested": {
            "specified_from_psi": min(p.required for p in pairs), "specified_to_psi": strongest,
            "pairs_of_the_strongest": sum(p.required == strongest for p in pairs),
        },
        "rule": {"level_psi": here, "from_psi": years[-1]["from_psi"], "to_psi": years[-1]["to_psi"], "years": best,
                 "newest_year": newest, "own_pairs_weight": weight},
        "by_age": [{"age_days": age, "log": f"{math.log(28 / age):.4f}", "root": f"{math.sqrt(math.log(28 / age)):.4f}",
                    "least_psi": math.ceil(min(p.early for p in some)),
                    "most_psi": math.floor(max(p.early for p in some)),
                    "pairs": len(some), "contracts": len({p.contract for p in some}),
                    "gain_psi": round(mean([p.gain for p in some])),
                    "level_psi": round(level(some, months))}
                   for age in EARLY for some in [[p for p in pairs if p.age == age]]],
        "by_month": [{"month": m + 1, "factor": f"{months[m]:.3f}", "pairs": sum(p.made.month == m + 1 for p in pairs)}
                     for m in range(12)],
        "by_year": years,
        "by_strength": by_strength(pairs, months),
        "misses": {
            "count": len(ordered), "first_psi": LEAST, "apart_psi": STEP,
            "below_per_million": [round(1e6 * strength.bisect.bisect_left(ordered, x) / len(ordered))
                                  for x in range(LEAST, MOST + 1, STEP)],
            "worst_percent": [{"percent": int(name), "psi": math.floor(part(ordered, share))}
                              for name, share in CHANCES.items()],
            "best_10_percent_psi": math.ceil(part(ordered, 0.9)),
            "ended_below_percent": round(100 * share_below(ordered, 0)),
        },
        "checks": {
            "rivals": rivals(pairs),
            "years_back": years_back(pairs),
            "inside_eight_of_ten": inside(made),
            "chances": chances(made),
            "odd_breaks": odd_breaks(pairs, level(pairs, months), months),
            "own_pairs": own,
            "warned": warned(made, ordered),
            "weak_breaks": weakest(made, ordered),
            "elsewhere": elsewhere(here),
        },
    }
    return strength.as_text(table)


# ---------------------------------------------------------------- what the command says
def digits(text):
    """A number of the table without its point."""
    return int(str(text).replace(".", ""))


class Sample:
    """An early break that somebody asks about. What is still to come is `up / down` psi."""

    def __init__(self, table, age, early, month, pairs=()):
        row = table["by_age"][age - 1]
        log, self.root, self.least = digits(row["log"]), digits(row["root"]), int(row["least_psi"])
        factors = [digits(m["factor"]) for m in table["by_month"]]
        here, weight, n = int(table["rule"]["level_psi"]), int(table["rule"]["own_pairs_weight"]), len(pairs)
        # The level is the lists' alone, or drawn towards the asker's own pairs: `level_up / level_down` psi.
        self.level_up, self.level_down, self.own = here, 1, None
        if pairs:
            gained = sum(late - before for _, before, late in pairs) * 1000 * PLACES
            per_level = sum(factors[m - 1] for m, _, _ in pairs) * log
            self.own = half_up_signed(gained, per_level)
            self.level_up, self.level_down = n * gained + weight * here * per_level, per_level * (n + weight)
        self.early, self.misses = early, table["misses"]
        self.up, self.down = self.level_up * factors[month - 1] * log, self.level_down * 1000 * PLACES

    def moved(self, miss):
        """The strength at 28 days if the sample misses the rule by this much: psi, rounded."""
        return self.early + half_up_signed(self.up * PLACES + miss * self.root * self.down, self.down * PLACES)

    def chance(self, limit):
        """The part of the misses that would leave it below `limit`: above and below a line, on straight lines between
        the steps of the table."""
        counts, step = self.misses["below_per_million"], int(self.misses["apart_psi"])
        width = self.root * self.down * step
        first = int(self.misses["first_psi"]) * self.root * self.down
        over = ((limit - self.early) * self.down - self.up) * PLACES - first
        at, rest = divmod(over, width)
        if at < 0:
            return int(counts[0]), 1
        if at >= len(counts) - 1:
            return int(counts[-1]), 1
        low, high = int(counts[at]), int(counts[at + 1])
        return low * width + (high - low) * rest, width

    def needed(self, limit, miss):
        """The least early break after which this miss still ends at `limit` or above. None if it is weaker than all
        that were seen at this age."""
        gain = self.up * PLACES + miss * self.root * self.down
        psi = limit - (gain // (self.down * PLACES))
        return str(psi) if psi >= self.least else None


def half_up_signed(n, d):
    return (2 * n + d) // (2 * d)


def percent(share):
    n, d = share
    return point(half_up(n, 1000 * d), 1)


def answer(table, args):
    """What `fconc quality early` says, from the numbers of the table alone."""
    age, early, month, fc = (int(args[name]) for name in ("age-days", "psi", "made-month", "fc-psi"))
    pairs = [tuple(map(int, pair.split(":"))) for pair in args.get("pairs", "").split(",") if pair]
    sample = Sample(table, age, early, month, pairs)
    misses = table["misses"]
    worst = {row["percent"]: int(row["psi"]) for row in misses["worst_percent"]}
    return {
        "age_days": str(age), "early_psi": str(early), "made_month": str(month), "fc_psi": str(fc),
        "level_psi": str(half_up_signed(sample.level_up, sample.level_down)),
        "own_pairs": {"pairs": str(len(pairs)), "level_psi": str(sample.own)} if pairs else None,
        "gain_psi": str(half_up_signed(sample.up, sample.down)),
        "expected_psi": str(sample.moved(0)),
        "eight_of_ten_psi": {"from": str(sample.moved(worst["10"])),
                             "to": str(sample.moved(int(misses["best_10_percent_psi"])))},
        "below_specified_percent": percent(sample.chance(fc)),
        "more_than_500_below_percent": percent(sample.chance(fc - 500)),
        "early_break_needed": [{"below_specified_percent": share, "psi": sample.needed(fc, miss)}
                               for share, miss in sorted(worst.items(), key=lambda row: -int(row[0]))],
        "weak_breaks": table["checks"]["weak_breaks"] if weak(age, fc, early) else None,
        "aci_209_psi": str(half_up(early * 560 * (80 + 17 * age), 20 * 556 * age)),
    }


ASKED = (
    {"age-days": "7", "psi": "2800", "made-month": "6", "fc-psi": "4000"},
    {"age-days": "7", "psi": "3400", "made-month": "6", "fc-psi": "4000"},
    {"age-days": "7", "psi": "4900", "made-month": "1", "fc-psi": "4500"},
    {"age-days": "3", "psi": "2100", "made-month": "10", "fc-psi": "3000"},
    {"age-days": "1", "psi": "1500", "made-month": "4", "fc-psi": "3000"},
    {"age-days": "14", "psi": "3300", "made-month": "8", "fc-psi": "4000"},
    {"age-days": "14", "psi": "7000", "made-month": "12", "fc-psi": "5000"},
    {"age-days": "7", "psi": "3400", "made-month": "7", "fc-psi": "4000",
     "pairs": "4:3650:5080,5:3500:4890,5:3720:5160"},
    {"age-days": "5", "psi": "2900", "made-month": "2", "fc-psi": "4000",
     "pairs": "1:3000:3500,2:3100:3300,12:2950:3400,11:3050:3700,11:3000:3650,10:3200:3650,10:3100:3700,10:3000:3600"},
    {"age-days": "10", "psi": "2900", "made-month": "9", "fc-psi": "5000"},
    {"age-days": "1", "psi": "1200", "made-month": "1", "fc-psi": "2000"},
)


def answers(table):
    found = [{"args": [w for name, value in args.items() for w in (f"--{name}", value)], "data": answer(table, args)}
             for args in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    for name in ("check", "write"):
        parser.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.check == args.write:
        parser.error("either --check or --write")
    table = build()
    data, asked_for = strength.encode(table), answers(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(asked_for)
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != asked_for:
        print(f"{TABLE} or {ANSWERS.name} is not what {TESTS.name} gives; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {table['sources']['pairs']} pairs, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
