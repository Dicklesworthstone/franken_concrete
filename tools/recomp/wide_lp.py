"""Least-cost raw mixes and concretes worked out with Python's fractions, as known answers for `fconc_core::wide_lp`.

    wide_lp.py --check      do the problems and answers in fixtures/solver/wide.json follow from this file?
    wide_lp.py --write      write them

The problems are made up: analyses and prices near those of common lots, drawn with fixed seeds. The answers come from a
simplex on `fractions.Fraction`, which has no size limit; it shares no code with the program. Each answer is proved
here by its multipliers: they cost out every material at no more than its price, and they give the same total.
"""
import json
from fractions import Fraction as F
from pathlib import Path
import random
import sys

HERE = Path(__file__).resolve().parents[2]
PATH = HERE / "fixtures/solver/wide.json"
LSF, SM, AM = (F(94), F(97), F(5)), (F(22, 10), F(28, 10), F(2)), (F(12, 10), F(20, 10), F(1))
# Lime, silica, alumina, iron oxide in percent of the dry lot, and dollars a tonne.
LOTS = [((50, 1.5, 0.5, 0.3), 4.5), ((44, 11, 3, 1.5), 5.2), ((3, 60, 17, 7), 7.5), ((1, 88, 3, 1.5), 14),
        ((1, 8, 3, 82), 48), ((30, 25, 8, 4), 6)]


def near(rng, value):
    """A number with two decimals within 6% of the value."""
    return F(round(rng.uniform(0.94 * value, 1.06 * value) * 100), 100)


def raw_mix(seed, lots, assays):
    """1,000 dry tonnes from the first lots, inside three windows for every assay."""
    rng = random.Random(seed)
    tonnes = F(1000)
    rows = [([F(1)] * lots, tonnes), ([F(-1)] * lots, -tonnes)]
    rows += [([F(int(i == j)) for j in range(lots)], F(5000)) for i in range(lots)]
    for _ in range(assays):
        lab = [[near(rng, oxide) for oxide in LOTS[k][0]] for k in range(lots)]
        ratios = [([100 * c for c, s, a, f in lab], [F(28, 10) * s + F(118, 100) * a + F(65, 100) * f for c, s, a, f in lab]),
                  ([s for c, s, a, f in lab], [a + f for c, s, a, f in lab]),
                  ([a for c, s, a, f in lab], [f for c, s, a, f in lab])]
        for (above, below), (low, high, least) in zip(ratios, (LSF, SM, AM)):
            rows.append(([low * d - u for u, d in zip(above, below)], F(0)))
            rows.append(([u - high * d for u, d in zip(above, below)], F(0)))
            rows.append(([-d for d in below], -least * tonnes))
    return [near(rng, LOTS[k][1]) for k in range(lots)], rows


def solve(cost, rows, pivots=None):
    """Two-phase simplex with Bland's rule: ("Optimal", point, multipliers), ("Infeasible", None, multipliers) or
    ("Unbounded", point, direction). The size of each pivot is added to the list `pivots`."""
    n, m = len(cost), len(rows)
    late = [i for i, (_, limit) in enumerate(rows) if limit < 0]
    width = n + m + len(late)
    table, basis = [], []
    for i, (a, limit) in enumerate(rows):
        row = list(a) + [F(int(i == k)) for k in range(m)] + [F(0)] * len(late) + [limit]
        if limit < 0:
            row = [-value for value in row]
            row[n + m + late.index(i)] = F(1)
        table.append(row)
        basis.append(n + m + late.index(i) if limit < 0 else n + i)

    def pivot(i, j):
        if pivots is not None:
            pivots.append(abs(table[i][j]))
        table[i] = [value / table[i][j] for value in table[i]]
        for k in range(m):
            if k != i and table[k][j]:
                table[k] = [value - table[k][j] * above for value, above in zip(table[k], table[i])]
        basis[i] = j

    def reduced(prices, j):
        return prices[j] - sum(prices[b] * row[j] for row, b in zip(table, basis))

    def descend(prices, columns):
        while True:
            entering = next((j for j in range(columns) if reduced(prices, j) < 0), None)
            if entering is None:
                return None, [reduced(prices, n + i) for i in range(m)]
            ends = [(row[-1] / row[entering], basis[i], i) for i, row in enumerate(table) if row[entering] > 0]
            if not ends:
                return entering, None
            pivot(min(ends)[2], entering)

    _, first = descend([F(0)] * (n + m) + [F(1)] * len(late), width)
    if any(row[-1] > 0 for row, b in zip(table, basis) if b >= n + m):
        return "Infeasible", None, first
    for i in range(m):
        if basis[i] >= n + m:
            pivot(i, next(j for j in range(n + m) if table[i][j]))
    ray, weights = descend(list(cost) + [F(0)] * (width - n), n + m)
    values = dict(zip(basis, (row[-1] for row in table)))
    point = [values.get(j, F(0)) for j in range(n)]
    if ray is None:
        return "Optimal", point, weights
    steps = {**dict(zip(basis, (-row[ray] for row in table))), ray: F(1)}
    return "Unbounded", point, [steps.get(j, F(0)) for j in range(n)]


def proved(cost, rows, kind, point, weights):
    """The proof, from the problem and the answer alone."""
    if kind == "Unbounded":
        met = min(point) >= 0 and all(sum(x * a for x, a in zip(point, row)) <= limit for row, limit in rows)
        level = min(weights) >= 0 and all(sum(x * a for x, a in zip(weights, row)) <= 0 for row, _ in rows)
        return met and level and sum(c * x for c, x in zip(cost, weights)) < 0
    priced = [sum(w * a[j] for w, (a, _) in zip(weights, rows)) for j in range(len(cost))]
    bound = -sum(w * limit for w, (_, limit) in zip(weights, rows))
    if min(weights) < 0:
        return False
    if kind == "Infeasible":
        return min(priced) >= 0 and bound > 0
    met = min(point) >= 0 and all(sum(x * a for x, a in zip(point, row)) <= limit for row, limit in rows)
    return met and all(c + p >= 0 for c, p in zip(cost, priced)) and sum(c * x for c, x in zip(cost, point)) == bound


def build():
    problems = []
    for seed, lots, assays in ((24, 4, 2), (5, 5, 3), (9, 5, 3), (2, 6, 2), (3, 6, 6), (5, 6, 6), (17, 6, 6), (1, 5, 3), (9, 6, 6)):
        cost, rows = raw_mix(seed, lots, assays)
        kind, point, weights = solve(cost, rows)
        assert proved(cost, rows, kind, point, weights), (seed, lots, assays)
        total = None if point is None else sum(c * x for c, x in zip(cost, point))
        problems.append({
            "name": f"{lots} lots, {assays} assays, seed {seed}",
            "cost": [str(value) for value in cost],
            "rows": [{"a": [str(value) for value in a], "limit": str(limit)} for a, limit in rows],
            "kind": kind,
            "least_cost": None if total is None else str(total),
            "point": None if point is None else [str(value) for value in point],
        })
    head = "Made up by tools/recomp/wide_lp.py. A number is a whole number or two with a stroke between: 7/2 is 3.5."
    return json.dumps({"schema": "fconc.fixture.wide-lp.v1", "about": head, "problems": problems}, indent=1) + "\n"


if __name__ == "__main__":
    if sys.argv[1:] == ["--write"]:
        PATH.parent.mkdir(exist_ok=True)
        PATH.write_text(build())
    elif sys.argv[1:] == ["--check"]:
        if PATH.read_text() != build():
            sys.exit(f"{PATH.name} does not follow from this file")
        print("good")
    else:
        sys.exit(__doc__)
