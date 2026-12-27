#!/usr/bin/env python3
"""Build archive/twin/strength.json: how often concrete tests low after a record (plan §44.51, BD-138).

    python3 -I tools/twin/strength_table.py --check | --write

A mix is designed for an average above the specified strength. The usual rule takes the margin from the deviation s of
15 to 30 past tests: 1.34 s, or 2.33 s less 500 psi, so that about 1 average of three in 100 falls below the specified
strength and 1 test in 100 falls more than 500 psi below it. That is right for tests that are independent and whose
average stays. This program asks what real tests did: `archive/twin/strength/tests.csv` has seven years of them, mix by
mix in the order in which they were made (`strength_extract.py`).

Everywhere below, a *record* is a run of 15, 20, 25 or 30 tests of one mix, and a *job* is the 10 or 30 tests of the
same mix that came next, on whatever sites. What matters is how far a job's tests lie below the record's average m. That
is measured in the record's *spread*, which is not its deviation s alone but sqrt(s^2 + 600^2) psi: part of what
separates a job from its record is there however even the record was, and an even record is partly luck
(`by_deviation`). `added` chooses the 600 psi. So each job says, for each margin c, whether a mix that was aimed c spreads above a limit would have
fallen below that limit. Nothing here depends on what the state required of these mixes.

- `seen`: the share of tests and of averages of three that fell c or more below the record's average, and the share of
  jobs with at least one. `seen_in_known_months`: the same where the months of the record and of the job are known, and
  the record's average is first moved by what these months are worth (`by_month`).
- `needs`, `needs_in_known_months`: the margin that would have kept 1 in 100, with a range from drawing the mixes again.
- `rule_kept`: what the usual rule would have led to, had each mix been sold for the highest strength that the rule
  allows after its record; beside it what independent normal tests would give.
- `by_month`, `by_required`, `wander`: what the tests say about the season, the state's classes and the sites.
"""

import argparse
import bisect
import collections
import csv
import datetime
import hashlib
import itertools
import json
import math
from pathlib import Path
import random
import re
import statistics
import sys

ROOT = Path(__file__).resolve().parents[2]
FOLDER = ROOT / "archive/twin/strength"
LISTS, TESTS = FOLDER / "lists.csv", FOLDER / "tests.csv"
TABLE, ANSWERS = ROOT / "archive/twin/strength.json", ROOT / "fixtures/twin/strength_answers.json"

# Tests past 28 days by at most a weekend, with two cylinders or more, of a mix whose design has a number.
AGES = range(28, 32)
RECORDS = {15: 1.16, 20: 1.08, 25: 1.03, 30: 1.0}  # tests in the record: the rule's factor on its deviation
JOBS = (10, 30)
ADDED = 600  # psi, added to a record's deviation as squares: what `added` finds over all lengths of a record
FIRST, LAST = -20, 50  # margins of -2.0 to 5.0 spreads
PROMISE = 0.01
DRAWS = 1000
DRAWS_OF_LINES = 200
FROM_STEP, ENOUGH = 5, 5
DEALS = 12
FOLDS = 5
DAYS_APART = 14
EVEN = (0, 500, 750, 1000, 100_000)  # psi: where `by_deviation` cuts the records
KINDS = ("low_tests", "low_averages")
CHANCE_JOBS = 20_000
SEED = 20261227
# Seven lines of this design (contract T154, 2019) give "grout" as the required strength; its other lines, 3,000 psi.
NOT_CONCRETE = {"19345"}


class Refusal(ValueError):
    """The files are not what this program expects."""


# ---------------------------------------------------------------- the tests
def read_tests():
    """The tests of each numbered mix in the order in which they were made: (day, contract, psi, cylinders)."""
    mixes = collections.defaultdict(list)
    with TESTS.open(encoding="utf-8", newline="") as f:
        for r in csv.DictReader(f):
            psi = [int(p) for p in r["psi"].split()]
            if int(r["age"]) in AGES and len(psi) >= 2 and numbered(r["mix"]):
                made = datetime.date.fromisoformat(r["made"])
                mixes[(r["mix"], int(r["required"]))].append((made, r["contract"], sum(psi) / len(psi), psi))
    return dict(mixes)


def numbered(mix):
    """Whether a design has a number, by which its tests can be told from others."""
    return bool(re.search(r"\d{3}", mix)) and mix not in NOT_CONCRETE


def without_number():
    """Tests that would count if the list had a design number for them. First those whose cell is empty, then those with
    another word there, such as bag mix or grout: the year of each, and whether it reached less than required."""
    empty, worded = [], []
    with TESTS.open(encoding="utf-8", newline="") as f:
        for r in csv.DictReader(f):
            if int(r["age"]) in AGES and " " in r["psi"] and not re.search(r"\d{3}", r["mix"]):
                (worded if r["mix"].strip() else empty).append(
                    (int(r["made"][:4]), mean(list(map(int, r["psi"].split()))) < int(r["required"])))
    return empty, worded


def mean(values):
    return math.fsum(values) / len(values)


def deviation(values):
    m = mean(values)
    return math.sqrt(math.fsum((v - m) ** 2 for v in values) / (len(values) - 1))


def jobs(tests, record, length):
    """Each job of `length` tests with the `record` tests before it; no test is in two jobs."""
    start = record
    while start + length <= len(tests):
        yield tests[start - record:start], tests[start:start + length]
        start += length


def averages(values):
    """The averages of any three consecutive tests."""
    return [(a + b + c) / 3 for a, b, c in zip(values, values[1:], values[2:])]


# ---------------------------------------------------------------- the usual rule
def rule_aim(fc, s, record):
    """The average that the rule asks for (ACI 318 and 301, exact branches)."""
    ks = RECORDS[record] * s
    return max(fc + 1.34 * ks, fc + 2.33 * ks - 500 if fc <= 5000 else 0.9 * fc + 2.33 * ks)


def limit(fc):
    """What a single test may not fall below."""
    return fc - 500 if fc <= 5000 else 0.9 * fc


def sold_for(m, s, record):
    """The highest specified strength for which the rule accepts an average of m."""
    ks = RECORDS[record] * s
    low = m - max(1.34 * ks, 2.33 * ks - 500)
    if low <= 5000:
        return low
    return max(5000.0, min(m - 1.34 * ks, (m - 2.33 * ks) / 0.9))


# ---------------------------------------------------------------- chance alone
def t_tail(x, freedom):
    """The share of Student's t beyond x, by Simpson's rule on the angle."""
    scale = math.exp(math.lgamma((freedom + 1) / 2) - math.lgamma(freedom / 2)) / math.sqrt(math.pi)
    low, high, n = math.atan(x / math.sqrt(freedom)), math.pi / 2, 400
    h = (high - low) / n
    total = math.fsum((1 if i in (0, n) else 4 if i % 2 else 2) * math.cos(low + i * h) ** (freedom - 1)
                      for i in range(n + 1))
    return max(0.0, scale * total * h / 3)


def chance_jobs(record, length):
    """Jobs of independent normal tests after a record of the same kind, in the record's units: each job's lowest
    test and lowest average of three, as deviations below the record's average, with the record's s for sigma 1."""
    draw = random.Random(SEED + 100 * record + length)
    normal = statistics.NormalDist().inv_cdf
    out = []
    for _ in range(CHANCE_JOBS):
        values = [normal(draw.random() or 0.5) for _ in range(record + length)]
        m, s = mean(values[:record]), deviation(values[:record])
        after = values[record:]
        out.append(((m - min(after)) / s, (m - min(averages(after))) / s, s))
    return out


# ---------------------------------------------------------------- what the tests did
def spread(s, psi=ADDED):
    """What margins are counted in: the record's deviation with 600 psi added, as squares."""
    return math.hypot(s, psi)


def shortfalls(mixes, record, length, worth=None):
    """For each mix the tests and averages of its jobs, as spreads below the record's average, job by job, with the
    record's average and deviation. With `worth`, that average is first moved to the month of each test."""
    out = {}
    for name, tests in mixes.items():
        found = []
        for past, after in jobs(tests, record, length):
            psi = [t[2] for t in past]
            m, s = mean(psi), deviation(psi)
            level = m / mean([worth[t[0].month] for t in past]) if worth else m
            below = [(level * (worth[t[0].month] if worth else 1) - t[2]) / spread(s) for t in after]
            found.append((below, averages(below), m, s))
        if found:
            out[name] = found
    return out


def beyond(ordered, c):
    """How many of the ordered values are more than c."""
    return len(ordered) - bisect.bisect_right(ordered, c)


def drawn(by_mix, number):
    """The middle 90% of a number when the mixes are drawn again."""
    draw = random.Random(SEED)
    names = sorted(by_mix)
    found = sorted(number([by_mix[draw.choice(names)] for _ in names]) for _ in range(DRAWS))
    return found[DRAWS // 20], found[DRAWS - DRAWS // 20 - 1]


def line(counts, total):
    """A smooth line through counts beyond each margin, as shares.

    Weighted least squares of the logarithm of the share on a parabola that opens downward, or on a straight line, from
    half a spread to the last margin that five tests or more passed; nearer to the average the counts themselves."""
    steps = range(FIRST, LAST + 1)
    points = [(step / 10, k) for step, k in zip(steps, counts) if step >= FROM_STEP and k >= ENOUGH]
    for powers in (3, 2):
        rows = [[math.fsum(k * c ** (i + j) for c, k in points) for j in range(powers)]
                + [math.fsum(k * math.log(k / total) * c ** i for c, k in points)] for i in range(powers)]
        p = [*solve(rows), 0.0][:3]
        if p[2] <= 0:  # Otherwise the tail would rise again; then a straight line.
            break
    if p[1] + p[2] > 0:
        raise Refusal("the line through the counts does not fall")
    return [k / total if step < FROM_STEP else math.exp(p[0] + p[1] * step / 10 + p[2] * step * step / 100)
            for step, k in zip(steps, counts)]


def margin_on(shares):
    """Where a line falls to 1 in 100, in spreads."""
    i = next(i for i, share in enumerate(shares) if share <= PROMISE)
    before, after = math.log(shares[i - 1]), math.log(shares[i])
    return (FIRST + i - 1 + (before - math.log(PROMISE)) / (before - after)) / 10


def steps_beyond(values):
    """How many of the values are beyond each margin."""
    ordered = sorted(values)
    return [beyond(ordered, step / 10) for step in range(FIRST, LAST + 1)]


def share_beyond(values, c):
    return sum(v > c for v in values) / len(values)


def seen(mixes, worth=None):
    """One table for each record: shares of tests and of averages of three beyond each margin in the 30 tests after it,
    and the shares of jobs of 10 and of 30 with at least one."""
    out = []
    for record in RECORDS:
        jobs_of = {length: [job for all_jobs in shortfalls(mixes, record, length, worth).values() for job in all_jobs]
                   for length in JOBS}
        row = {"record_tests": record, "mixes": len(shortfalls(mixes, record, JOBS[-1]))}
        for i, name in enumerate(KINDS):
            values = [x for job in jobs_of[JOBS[-1]] for x in job[i]]
            row[f"{name}_per_million"] = [round(1e6 * share) for share in line(steps_beyond(values), len(values))]
        for length, found in jobs_of.items():
            row[f"jobs_of_{length}"] = len(found)
            for i, name in enumerate(KINDS):
                counts = steps_beyond([max(job[i]) for job in found])
                row[f"jobs_of_{length}_with_{name}_per_1000"] = [round(1000 * k / len(found)) for k in counts]
        out.append(row)
    return out


def rule_kept(mixes):
    """What followed where each mix had been sold for all that the usual rule allows."""
    out = []
    for record in RECORDS:
        for length in JOBS:
            counts = {}
            chance = [0.0, 0.0, 0, 0]
            ideal = chance_jobs(record, length)
            total = 0
            for name, all_jobs in shortfalls(mixes, record, length).items():
                row = [0, 0, 0, 0, 0]
                for tests, threes, m, s in all_jobs:
                    fc = sold_for(m, s, record)
                    over_one, over_three = m - limit(fc), m - fc
                    low = sum(x > over_one / spread(s) for x in tests)
                    low_threes = sum(x > over_three / spread(s) for x in threes)
                    row = [row[0] + low, row[1] + low_threes, row[2] + (low > 0), row[3] + (low_threes > 0), row[4] + 1]
                    chance[0] += t_tail(over_one / s / math.sqrt(1 + 1 / record), record - 1)
                    chance[1] += t_tail(over_three / s / math.sqrt(1 / 3 + 1 / record), record - 1)
                    total += 1
                counts[name] = row
            # Jobs with one: the same question for independent tests of the median deviation.
            typical = statistics.median(j[3] for all_jobs in shortfalls(mixes, record, length).values() for j in all_jobs)
            for lowest, lowest_three, s in ideal:
                ks = RECORDS[record] * s * typical
                margin = max(1.34 * ks, 2.33 * ks - 500)
                chance[2] += lowest * s * typical > margin + 500
                chance[3] += lowest_three * s * typical > margin
            each = (length, length - 2, 1, 1)
            share = [sum(r[i] for r in counts.values()) / (total * each[i]) for i in range(4)]
            ranges = [drawn(counts, lambda rows, i=i: sum(r[i] for r in rows) / (sum(r[4] for r in rows) * each[i]))
                      for i in range(4)]
            alone = [chance[0] / total, chance[1] / total, chance[2] / len(ideal), chance[3] / len(ideal)]
            names = (*KINDS, "jobs_with_a_low_test", "jobs_with_a_low_average")
            out.append({
                "record_tests": record, "job_tests": length, "jobs": total, "mixes": len(counts),
                **{name: {"seen_percent": percent(share[i]), "from_percent": percent(ranges[i][0]),
                          "to_percent": percent(ranges[i][1]), "independent_percent": percent(alone[i])}
                   for i, name in enumerate(names)},
            })
    return out


def percent(share):
    """A share as a percentage with one decimal."""
    return round(100 * share + 1e-9, 1)


def needs(mixes, record=30, worth=None):
    """The margins that would have kept 1 in 100 in the 30 tests after a record, in spreads, with the middle 90% when
    the mixes are drawn again."""
    found = shortfalls(mixes, record, JOBS[-1], worth)
    row = {"record_tests": record, "mixes": len(found), "jobs": sum(map(len, found.values()))}
    draw = random.Random(SEED)
    picks = [[draw.randrange(len(found)) for _ in found] for _ in range(DRAWS_OF_LINES)]
    for i, name in enumerate(KINDS):
        by_mix = [[x for job in all_jobs for x in job[i]] for all_jobs in found.values()]
        counts, sizes = [steps_beyond(values) for values in by_mix], [len(values) for values in by_mix]
        total = lambda picked: [sum(column) for column in zip(*(counts[m] for m in picked))]  # noqa: E731
        drawn_margins = sorted(margin_on(line(total(p), sum(sizes[m] for m in p))) for p in picks)
        row[name] = {
            "spreads": up(margin_on(line(total(range(len(counts))), sum(sizes)))),
            "from": round(drawn_margins[len(picks) // 20], 2), "to": round(drawn_margins[-len(picks) // 20 - 1], 2),
        }
    return row


def margins(mixes, record=30, worth=None):
    """The two margins alone."""
    found = [job for all_jobs in shortfalls(mixes, record, JOBS[-1], worth).values() for job in all_jobs]
    values = [[x for job in found for x in job[i]] for i in range(2)]
    return [margin_on(line(steps_beyond(v), len(v))) for v in values]


def added(mixes, worths_=(None,)):
    """How well the shares tell low results if so many psi are added to the deviations: for each number of psi the log
    loss above the least one, times 10,000, summed over the lengths of a record and both kinds. Beside it the range of
    the best number when the mixes are drawn again.

    What is told is the share of low results at the rule's aim and at 100 to 800 psi more, for the 30 tests after each
    record; the shares come from other mixes than the one they are told for."""
    fold = {name: i % FOLDS for i, name in enumerate(sorted(mixes))}
    steps = range(0, 1201, 100)
    by_mix = {name: [0.0] * len(steps) for name in mixes}
    for record, worth, i in itertools.product(RECORDS, worths_, range(len(KINDS))):
        asked = []  # mix, deviation, psi below the record's average, and for each aim the limit's distance and the share
        for name, all_jobs in shortfalls(mixes, record, JOBS[-1], worth).items():
            for job in all_jobs:
                m, s, below = job[2], job[3], [x * spread(job[3]) for x in job[i]]
                fc = sold_for(m, s, record)
                over = [m - (fc if i else limit(fc)) + more for more in range(0, 801, 100)]
                asked.append((name, s, below, [(o, share_beyond(below, o)) for o in over]))
        size = sum(len(points) for *_, points in asked)
        for at, psi in enumerate(steps):
            pools = [sorted(x / spread(s, psi) for name, s, below, _ in asked if fold[name] != k for x in below)
                     for k in range(FOLDS)]
            for name, s, _, points in asked:
                pool = pools[fold[name]]
                for o, share in points:
                    p = (beyond(pool, o / spread(s, psi)) + 0.5) / (len(pool) + 1)
                    by_mix[name][at] -= (share * math.log(p) + (1 - share) * math.log(1 - p)) / size
    rows = [row for row in by_mix.values() if any(row)]
    total = [math.fsum(column) for column in zip(*rows)]
    draw, best = random.Random(SEED), []
    for _ in range(DRAWS):
        again = [math.fsum(column) for column in zip(*draw.choices(rows, k=len(rows)))]
        best.append(steps[again.index(min(again))])
    best.sort()
    return {"from": best[DRAWS // 20], "to": best[-DRAWS // 20 - 1],
            "loss": [{"added_psi": psi, "loss": round(1e4 * (loss - min(total)), 1)} for psi, loss in zip(steps, total)]}


def up(margin):
    """A margin in hundredths, rounded up."""
    return math.ceil(100 * margin - 1e-9) / 100


# ---------------------------------------------------------------- season, classes, drift
def by_month(mixes):
    """How the same mix differs by the month in which it was made, in percent of its own average over the months.

    Least squares on the logarithms with one level for each mix (Frisch and Waugh: both sides less the mix's mean)."""
    rows = [[0.0] * 13 for _ in range(12)]
    counts = [0] * 12
    for tests in mixes.values():
        if len(tests) < 8:
            continue
        logs = [math.log(t[2]) for t in tests]
        level = mean(logs)
        share = [sum(t[0].month == m + 1 for t in tests) / len(tests) for m in range(12)]
        for t, y in zip(tests, logs):
            x = [(t[0].month == m + 1) - share[m] for m in range(12)]
            counts[t[0].month - 1] += 1
            for i in range(12):
                for j in range(12):
                    rows[i][j] += x[i] * x[j]
                rows[i][12] += x[i] * (y - level)
    # The levels of the months are free by one constant; the tests' own average is to be zero.
    for i in range(12):
        for j in range(12):
            rows[i][j] += counts[i] * counts[j] / sum(counts)
    effects = solve(rows)
    return [{"month": m + 1, "tests": counts[m], "percent": round(100 * (math.exp(effects[m]) - 1), 1)}
            for m in range(12)]


def solve(rows):
    """Gauss's elimination with the largest pivot."""
    rows = [list(r) for r in rows]
    n = len(rows)
    for i in range(n):
        best = max(range(i, n), key=lambda r: abs(rows[r][i]))
        rows[i], rows[best] = rows[best], rows[i]
        for r in range(n):
            if r != i:
                f = rows[r][i] / rows[i][i]
                rows[r] = [a - f * b for a, b in zip(rows[r], rows[i])]
    return [rows[i][n] / rows[i][i] for i in range(n)]


def by_required(mixes):
    """What the state requires and what its mixes reach."""
    groups = collections.defaultdict(list)
    for (_, required), tests in mixes.items():
        groups[required].append(tests)
    out = []
    for required, all_tests in sorted(groups.items()):
        count = sum(map(len, all_tests))
        spreads = [deviation([t[2] for t in tests]) for tests in all_tests if len(tests) >= 15]
        if count < 300 or len(spreads) < 5:
            continue
        psi = sorted(t[2] for tests in all_tests for t in tests)
        out.append({
            "required_psi": required, "tests": count, "mixes": len(all_tests),
            "jobs_of_30_after_30": sum(1 for tests in all_tests for _ in jobs(tests, 30, 30)),
            "average_psi": round(mean(psi)), "one_in_20_below_psi": round(psi[len(psi) // 20]),
            "deviation_within_a_mix_psi": round(statistics.median(spreads)),
            "below_required_percent": round(100 * sum(p < required for p in psi) / count, 2),
        })
    return out


def strays(mixes, record, length, worth=None):
    """How far the average of a job lies from that of its record, in deviations of the record: the root of the mean
    square, beside what chance alone gives."""
    found = [mean(job[0]) * spread(job[3]) / job[3]
             for all_jobs in shortfalls(mixes, record, length, worth).values() for job in all_jobs]
    return {
        "record_tests": record, "job_tests": length,
        "deviations": round(math.sqrt(mean([x * x for x in found])), 2),
        "independent": round(math.sqrt((1 / record + 1 / length) * (record - 1) / (record - 3)), 2),
    }


def in_own_units(mixes):
    """The tests of each mix with 30 or more, each with its distance from the mix's average in deviations."""
    for tests in mixes.values():
        if len(tests) >= 30:
            psi = [t[2] for t in tests]
            m, s = mean(psi), deviation(psi)
            yield [(t, (t[2] - m) / s) for t in tests]


def wander(mixes, months):
    """How far the average of a job strays from its record, and how much neighbours have in common."""
    neighbours = []
    for lag in (1, 2, 3, 5, 10):
        pairs = [(a[1], b[1]) for z in in_own_units(mixes) for a, b in zip(z, z[lag:])]
        neighbours.append({"tests_apart": lag, "pairs": len(pairs), "correlation": round(correlation(pairs), 2)})
    by_site = {(day, same): [] for day in (True, False) for same in (True, False)}  # of one day; on one contract
    for z in in_own_units(without_season(mixes, months)):
        for i, (a, y) in enumerate(z):
            for b, w in itertools.takewhile(lambda other: (other[0][0] - a[0]).days <= DAYS_APART, z[i + 1:]):
                by_site[a[0] == b[0], a[1] == b[1]].append((y, w))
    pairs = [t[3] for tests in mixes.values() for t in tests if len(t[3]) == 2]
    return {
        "job_average_strays": [strays(mixes, record, length) for record in RECORDS for length in JOBS],
        "neighbours": neighbours,
        "within_14_days_months_known": [
            {"days_apart": "0" if day else f"1 to {DAYS_APART}", "contract": "same" if same else "another",
             "pairs": len(pairs_), "correlation": round(correlation(pairs_), 2)}
            for (day, same), pairs_ in by_site.items()],
        "two_cylinders_apart_percent": round(100 * mean([abs(a - b) / ((a + b) / 2) for a, b in pairs]), 1),
    }


def correlation(pairs):
    a, b = [p[0] for p in pairs], [p[1] for p in pairs]
    ma, mb = mean(a), mean(b)
    top = math.fsum((x - ma) * (y - mb) for x, y in pairs)
    return top / math.sqrt(math.fsum((x - ma) ** 2 for x in a) * math.fsum((y - mb) ** 2 for y in b))


def by_contract(mixes):
    """The same tests with each contract of a mix as a series of its own."""
    out = collections.defaultdict(list)
    for (mix, required), tests in mixes.items():
        for t in tests:
            out[(mix, required, t[1])].append(t)
    return dict(out)


def between_years(mixes, first, last):
    """The tests made in these years, mix by mix."""
    kept = {name: [t for t in tests if first <= t[0].year <= last] for name, tests in mixes.items()}
    return {name: tests for name, tests in kept.items() if tests}


def later_years(mixes, split):
    """The margins and the months that the earlier years ask for, and how often the later years fell below them."""
    earlier, later = between_years(mixes, 0, split - 1), between_years(mixes, split, 9999)
    out = {"margins_from": f"{min(t[0].year for v in earlier.values() for t in v)} to {split - 1}",
           "tried_on": f"{split} to {max(t[0].year for v in later.values() for t in v)}"}
    for key, worth in (("months_not_known", None), ("months_known", worths(by_month(earlier)))):
        found, asked = shortfalls(later, 30, JOBS[-1], worth), margins(earlier, 30, worth)
        out |= {"mixes": len(found), "jobs": sum(map(len, found.values())), key: {}}
        for i, name in enumerate(KINDS):
            c = up(asked[i])
            rows = {mix: (sum(x > c for job in v for x in job[i]), sum(len(job[i]) for job in v))
                    for mix, v in found.items()}
            rate = lambda picked: sum(r[0] for r in picked) / sum(r[1] for r in picked)  # noqa: E731
            least, most = drawn(rows, rate)
            out[key][name] = {"spreads": c, "seen_percent": percent(rate(rows.values())),
                              "from_percent": percent(least), "to_percent": percent(most)}
    return out


def by_deviation(mixes):
    """The jobs of 30 after 30 by the deviation of their record: how many averages were low after the rule, with the
    middle 90% when the mixes are drawn again, beside what one share for each margin tells, if margins are counted in
    deviations or in spreads."""
    found = [(name, job) for name, all_jobs in shortfalls(mixes, 30, 30).items() for job in all_jobs]
    units = {"in_deviations": 0, "in_spreads": ADDED}
    pools = {name: sorted(x * spread(job[3]) / spread(job[3], psi) for _, job in found for x in job[1])
             for name, psi in units.items()}
    out = []
    for low, high in itertools.pairwise(EVEN):
        part = [(name, job, job[2] - sold_for(job[2], job[3], 30)) for name, job in found if low <= job[3] < high]
        seen_, told = collections.defaultdict(list), collections.defaultdict(list)
        for name, job, over in part:
            seen_[name].append(share_beyond(job[1], over / spread(job[3])))
            for unit, psi in units.items():
                told[unit].append(share_beyond(pools[unit], over / spread(job[3], psi)))
        rate = lambda picked: mean([share for shares in picked for share in shares])  # noqa: E731
        least, most = drawn(seen_, rate)
        out.append({
            "from_psi": low or round(min(job[3] for _, job, _ in part)),
            "to_psi": min(high, round(max(job[3] for _, job, _ in part))) if high == EVEN[-1] else high,
            "jobs": len(part), "low_averages_after_the_rule_percent": percent(rate(seen_.values())),
            "from_percent": percent(least), "to_percent": percent(most),
            "told": {unit: percent(mean(shares)) for unit, shares in told.items()},
        })
    return out


def by_season(mixes, months):
    """The jobs of 30 after 30 in three parts, by how much stronger or weaker their months are than the record's: how
    many averages lay beyond the margin for 1 in 100, without and with the months known. Here what a month is worth
    comes from the other half of the mixes."""
    names = sorted(mixes)
    halves = [{n: mixes[n] for n in names[i::2]} for i in range(2)]
    found = []
    for mine, other in (halves, halves[::-1]):
        worth = worths(by_month(other))
        for tests in mine.values():
            for past, after in jobs(tests, 30, 30):
                one = {"": past + after}
                change = mean([worth[t[0].month] for t in after]) / mean([worth[t[0].month] for t in past]) - 1
                found.append((change, *(shortfalls(one, 30, 30, w)[""][0][1] for w in (None, worth))))
    found.sort(key=lambda job: job[0])
    limits = margins(mixes)[1], margins(mixes, 30, worths(months))[1]
    out = []
    for i in range(3):
        part = found[i * len(found) // 3:(i + 1) * len(found) // 3]
        low = [percent(share_beyond([x for job in part for x in job[1 + k]], limits[k])) for k in range(2)]
        out.append({"jobs": len(part), "months_from_percent": round(100 * part[0][0], 1),
                    "months_to_percent": round(100 * part[-1][0], 1),
                    "low_averages_percent": low[0], "low_averages_with_months_known_percent": low[1]})
    return out


def on_one_contract(mixes):
    """The margin for averages of three tests in a row on one contract, in the same jobs."""
    values = []
    for tests in mixes.values():
        for past, after in jobs(tests, 30, 30):
            m, s = mean([t[2] for t in past]), deviation([t[2] for t in past])
            sites = collections.defaultdict(list)
            for t in after:
                sites[t[1]].append((m - t[2]) / spread(s))
            values += [x for site in sites.values() for x in averages(site)]
    return {"averages": len(values), "spreads": round(margin_on(line(steps_beyond(values), len(values))), 2)}


def in_random_order(mixes):
    """The margins if the tests of each mix are dealt out again without regard to when they were made: the middle, the
    least and the most of a dozen deals."""
    draw = random.Random(SEED)
    found = [margins({name: draw.sample(tests, len(tests)) for name, tests in mixes.items()}) for _ in range(DEALS)]
    return {"deals": DEALS, **{name: {"spreads": round(statistics.median(f[i] for f in found), 2),
                                      "least": round(min(f[i] for f in found), 2),
                                      "most": round(max(f[i] for f in found), 2)} for i, name in enumerate(KINDS)}}


def one_a_day(mixes):
    """The first test of each day on each contract, so that no pour counts twice."""
    out = {}
    for name, tests in mixes.items():
        first = {}
        for t in tests:
            first.setdefault((t[0], t[1]), t)
        out[name] = list(first.values())
    return out


def worths(months):
    """What a test of each month is worth beside the year's average, as the table prints it."""
    return {m["month"]: 1 + m["percent"] / 100 for m in months}


def month_changes(mixes, worth):
    """How much the months of each job of 30 were worth more than those of its record of 30, in percent."""
    of = lambda tests: mean([worth[t[0].month] for t in tests])  # noqa: E731
    return [100 * (of(after) / of(past) - 1) for tests in mixes.values() for past, after in jobs(tests, 30, 30)]


def without_season(mixes, months):
    """The tests with each one divided by what its month is worth."""
    worth = worths(months)
    return {name: [(t[0], t[1], t[2] / worth[t[0].month], t[3]) for t in tests] for name, tests in mixes.items()}


# ---------------------------------------------------------------- the table
CREDIT = ("Tennessee Department of Transportation, Division of Materials and Tests, weekly cylinder break results, "
          "https://www.tn.gov/tdot, as kept by the Internet Archive; the state endorses nothing here")
SPLIT = 2022


def build():
    mixes = read_tests()
    with LISTS.open(encoding="utf-8", newline="") as f:
        lists = list(csv.DictReader(f))
    with TESTS.open(encoding="utf-8", newline="") as f:
        last = max(datetime.date.fromisoformat(r["made"]) + datetime.timedelta(int(r["age"]))
                   for r in csv.DictReader(f))
    days = [t[0] for tests in mixes.values() for t in tests]
    records = [job[2:] for all_jobs in shortfalls(mixes, 15, 10).values() for job in all_jobs]
    months = by_month(mixes)
    worth = worths(months)
    unnamed, worded = without_number()
    changes = month_changes(mixes, worth)
    midnight = datetime.datetime.combine(last, datetime.time(), datetime.timezone.utc)
    table = {
        "schema": "fconc.twin-strength.v1",
        "last_evidence_us": int(midnight.timestamp()) * 1_000_000,
        "credit": CREDIT,
        "sources": {
            "lists": len(lists),
            "cylinders": sum(int(r["cylinders"]) for r in lists),
            "tests": sum(map(len, mixes.values())),
            "mixes": len(mixes),
            "contracts": len({t[1] for tests in mixes.values() for t in tests}),
            "tests_below_required_percent": round(100 * mean(
                [t[2] < required for (_, required), tests in mixes.items() for t in tests]), 2),
            "tests_without_a_design_number": len(unnamed),
            "of_these_made_since_2023": sum(year >= 2023 for year, _ in unnamed),
            "of_these_below_required_percent": round(100 * mean([low for _, low in unnamed]), 2),
            "tests_of_bag_mix_grout_and_the_like": len(worded),
            "first_made": min(days).isoformat(),
            "last_made": max(days).isoformat(),
            "names_and_digests": "archive/twin/strength/lists.csv",
        },
        "tested": [
            {"input": name, "least": math.floor(nearly_least), "most": math.ceil(nearly_most)}
            for name, values in (("record_average_psi", [m for m, _ in records]),
                                 ("record_deviation_psi", [s for _, s in records]))
            for nearly_least, nearly_most in [ends(values)]
        ] + [{"input": "month_change_percent", "least": round(min(changes), 1), "most": round(max(changes), 1)}],
        "added_psi": ADDED,
        "margins": {"first": f"{FIRST / 10:.1f}", "last": f"{LAST / 10:.1f}", "apart": "0.1"},
        "rule_kept": rule_kept(mixes),
        "needs": [needs(mixes, record) for record in RECORDS],
        "needs_in_known_months": [needs(mixes, record, worth) for record in RECORDS],
        "seen": seen(mixes),
        "seen_in_known_months": seen(mixes, worth),
        "wander": wander(mixes, months),
        "by_month": months,
        "by_required": by_required(mixes),
        "checks": {
            "added_psi": added(mixes, (None, worth)),
            "by_deviation": by_deviation(mixes),
            "by_season": by_season(mixes, months),
            "strays_with_months_known": strays(mixes, 30, 30, worth),
            "later_years": later_years(mixes, SPLIT),
            "in_random_order": in_random_order(mixes),
            "one_test_a_day": needs(one_a_day(mixes)),
            "one_contract_at_a_time": needs(by_contract(mixes)),
            "averages_on_one_contract": on_one_contract(mixes),
        },
    }
    return as_text(table)


def ends(values):
    """The least and the most, without the outer hundredth on either side."""
    ordered = sorted(values)
    out = len(ordered) // 100
    return ordered[out], ordered[-out - 1]


def as_text(value):
    """Numbers as strings, as everywhere in the compiled tables."""
    if isinstance(value, dict):
        return {k: as_text(v) for k, v in value.items()}
    if isinstance(value, list):
        return [as_text(v) for v in value]
    return str(value) if isinstance(value, (int, float)) else value


# ---------------------------------------------------------------- what the command says
AIMS_APART, MORE_AIMS = 200, 8
LOOK_APART, LOOK_AT = 10, 400  # Aims for the least cost: every 10 psi from the rule's, up to 4,000 psi more.


def beyond_share(counts, above, width):
    """The share beyond `above`/`width` spreads, on a straight line between two margins of the table: times `width`."""
    step, rest = divmod(10 * above, width)
    step -= FIRST
    if step < 0:
        return int(counts[0]) * width
    if step >= len(counts) - 1:
        return 0
    here, there = int(counts[step]), int(counts[step + 1])
    return here * width + (there - here) * rest


def half_up(n, d):
    return (2 * n + d) // (2 * d)


def point(n, places):
    size = abs(n)
    return f"{'-' if n < 0 else ''}{size // 10 ** places}.{size % 10 ** places:0{places}}"


def tenths(text):
    return int(str(text).replace(".", "")) if "." in str(text) else 10 * int(text)


def limit_10(fc):
    """What a single test may not fall below, in tenths of a psi."""
    return 10 * fc - 5000 if fc <= 5000 else 9 * fc


class Mix:
    """A mix that somebody asks about: its specified strength, the deviation of its record, and the months, if known."""

    def __init__(self, table, fc, s, record, record_months=None, job_month=None):
        self.fc, self.s = fc, s
        known = "_in_known_months" if job_month else ""
        self.seen = next(r for r in table["seen" + known] if r["record_tests"] == str(record))
        need = next(n for n in table["needs" + known] if n["record_tests"] == str(record))
        self.margins = [hundredths(need[kind]["spreads"]) for kind in KINDS]
        self.spread_10 = math.isqrt(100 * (s * s + ADDED * ADDED))
        # What a psi of the record's average is worth in the job's month: `up` of `down`.
        self.up, self.down = 1, 1
        if job_month:
            worth = {int(m["month"]): 1000 + tenths(m["percent"]) for m in table["by_month"]}
            self.up = worth[job_month] * len(record_months)
            self.down = sum(worth[m] for m in record_months)
        self.width = self.spread_10 * self.down

    def over(self, aim):
        """How far an aim lies above the two limits in the job's month, in tenths of a psi times `down`."""
        return [10 * aim * self.up - low * self.down for low in (limit_10(self.fc), 10 * self.fc)]

    def low(self, aim):
        """The shares of single tests and of averages that come out low, per million, times `width`."""
        return [beyond_share(self.seen[f"{kind}_per_million"], above, self.width)
                for kind, above in zip(KINDS, self.over(aim))]

    def row(self, aim):
        out = {"aim_psi": str(aim), "over_specified_psi": str(aim - self.fc),
               "deviations": point(half_up(100 * (aim - self.fc), self.s), 2),
               "spreads": point(half_up(100 * self.over(aim)[1], self.width), 2)}
        for kind, share in zip(KINDS, self.low(aim)):
            out[f"{kind}_percent"] = point(half_up(share, 100 * self.width), 2)
        for length in JOBS:
            out[f"jobs_of_{length}"] = {
                f"with_{kind}_percent": str(half_up(beyond_share(
                    self.seen[f"jobs_of_{length}_with_{kind}_per_1000"], above, self.width), 10 * self.width))
                for kind, above in zip(KINDS, self.over(aim))}
        return out

    def one_in_100(self, rule):
        """The least whole psi that keeps both margins; never less than the rule's own aim."""
        need = [100 * low + margin * self.spread_10
                for low, margin in zip((limit_10(self.fc), 10 * self.fc), self.margins)]
        return max(rule, *(-(-n * self.down // (1000 * self.up)) for n in need))


def rule_whole(fc, s, record):
    """`rule_aim` in whole numbers, rounded up."""
    k = round(100 * RECORDS[record])
    return max(-(-n // 10_000) for n in (1000 * limit_10(fc) + 233 * k * s, 10_000 * fc + 134 * k * s))


def answer(table, args):
    """What `fconc quality target` says. Before, it refuses what lies outside of `tested`."""
    fc, s, tests = (int(args[k]) for k in ("fc-psi", "sd-psi", "tests"))
    record = max(r for r in RECORDS if r <= tests)
    record_months = [int(m) for m in args["record-months"].split(",")] if "job-month" in args else None
    job_month = int(args["job-month"]) if "job-month" in args else None
    mix = Mix(table, fc, s, record, record_months, job_month)
    rule = rule_whole(fc, s, record)
    return {
        "fc_psi": str(fc),
        "deviation_psi": str(s),
        "record_tests": str(record),
        "spread_psi": str(half_up(mix.spread_10, 10)),
        "record_months": [str(m) for m in record_months] if job_month else None,
        "job_month": str(job_month) if job_month else None,
        "rule": mix.row(rule),
        "one_in_100": mix.row(mix.one_in_100(rule)),
        "yours": mix.row(int(args["mean-psi"])) if "mean-psi" in args else None,
        "by_aim": [mix.row(rule + AIMS_APART * i) for i in range(MORE_AIMS)],
        "least_cost": least_cost(mix, rule, args) if "low-test-usd" in args else None,
    }


def least_cost(mix, rule, args):
    """For each price of a low test, the aim at which the stronger concrete and the low tests cost least together."""
    cents, yards = hundredths(args["usd-per-100-psi"]), int(args["yd3-per-test"])
    average_usd = int(args.get("low-average-usd", 0))
    unit = 1_000_000 * yards * mix.width  # Costs below are in this part of a cent per cubic yard.
    rows = []
    for usd in map(int, args["low-test-usd"].split(",")):
        found = []
        for aim in range(rule, rule + LOOK_APART * LOOK_AT + 1, LOOK_APART):
            tests, averages_ = mix.low(aim)
            low = 100 * (tests * usd + averages_ * average_usd)
            stronger = (aim - rule) * cents * unit // 100
            found.append((low + stronger, aim, stronger, low))
        _, aim, stronger, low = min(found)
        rows.append({
            "low_test_usd": str(usd),
            "aim_psi": str(aim),
            "over_rule_psi": str(aim - rule),
            "at_most": aim == rule + LOOK_APART * LOOK_AT,
            "stronger_usd_per_yd3": point(half_up(stronger, unit), 2),
            "low_usd_per_yd3": point(half_up(low, unit), 2),
            "low_usd_per_yd3_at_rule": point(half_up(found[0][3], unit), 2),
        })
    return {"low_average_usd": str(average_usd), "usd_per_100_psi": point(cents, 2), "yd3_per_test": str(yards),
            "by_price": rows}


def hundredths(text):
    whole, _, part = str(text).partition(".")
    return 100 * int(whole) + int(part.ljust(2, "0") or 0)


ASKED = (
    {"fc-psi": "4000", "sd-psi": "600", "tests": "30"},
    {"fc-psi": "4000", "sd-psi": "512", "tests": "30", "mean-psi": "5525"},
    {"fc-psi": "3000", "sd-psi": "800", "tests": "15", "mean-psi": "5685"},
    {"fc-psi": "6000", "sd-psi": "700", "tests": "22"},
    {"fc-psi": "3000", "sd-psi": "1888", "tests": "30"},
    {"fc-psi": "4000", "sd-psi": "600", "tests": "30", "record-months": "3,4,5", "job-month": "7", "mean-psi": "4000"},
    {"fc-psi": "4000", "sd-psi": "1200", "tests": "30", "record-months": "9", "job-month": "11"},
    {"fc-psi": "5500", "sd-psi": "650", "tests": "15", "record-months": "10,10,11,12,1", "job-month": "8",
     "low-test-usd": "8000,10000000", "usd-per-100-psi": "0.96", "yd3-per-test": "150"},
    {"fc-psi": "5000", "sd-psi": "450", "tests": "27", "mean-psi": "5000"},
    {"fc-psi": "4000", "sd-psi": "600", "tests": "30", "low-test-usd": "2000,10000,50000", "low-average-usd": "1000",
     "usd-per-100-psi": "0.96", "yd3-per-test": "150"},
    {"fc-psi": "4000", "sd-psi": "600", "tests": "45", "low-test-usd": "300", "usd-per-100-psi": "1.5",
     "yd3-per-test": "50"},
    {"fc-psi": "5500", "sd-psi": "900", "tests": "20", "low-test-usd": "250000", "low-average-usd": "0",
     "usd-per-100-psi": "0.4", "yd3-per-test": "100"},
)


def answers(table):
    found = [{"args": [w for name, value in args.items() for w in (f"--{name}", value)], "data": answer(table, args)}
             for args in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def encode(table):
    """One line for each entry of a list, so that a change is easy to see."""
    parts = []
    for key, value in table.items():
        if isinstance(value, list):
            lines = ",\n".join(json.dumps(row, ensure_ascii=False) for row in value)
            parts.append(f"{json.dumps(key)}: [\n{lines}\n]")
        else:
            parts.append(f"{json.dumps(key)}: {json.dumps(value, ensure_ascii=False)}")
    return ("{\n" + ",\n".join(parts) + "\n}\n").encode()


def main():
    parser = argparse.ArgumentParser(allow_abbrev=False)
    for name in ("check", "write"):
        parser.add_argument(f"--{name}", action="store_true")
    args = parser.parse_args()
    if args.check == args.write:
        parser.error("either --check or --write")
    table = build()
    data, asked_for = encode(table), answers(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(asked_for)
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != asked_for:
        print(f"{TABLE} or {ANSWERS.name} is not what {TESTS.name} gives; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {table['sources']['tests']} tests, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
