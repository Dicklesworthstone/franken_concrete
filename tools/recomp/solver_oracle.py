"""Problems for the exact solver, with the answers of HiGHS and of a simplex on Python's fractions (GATE-SOLVE-01).

    solver_oracle.py --check      does fixtures/solver/oracle.json follow from this file? With SciPy at hand HiGHS is
                                  asked again; without it its stored answers are taken as they stand
    solver_oracle.py --write      write it; this needs SciPy, which brings HiGHS

Two parts:

- `mixes`: 100 raw mixes and concretes that have a least cost, and some that no recipe meets. Each is the input file of
  `fconc rawmix solve` or `fconc mix solve`. This file writes its rows out by itself, from the plan's formulas, and
  HiGHS answers those rows. So a wrong row of the program would show, not only a wrong step of its solver.
- `families`: six kinds of small problems on which solvers with rounded numbers go wrong. Their answers come from
  `wide_lp.solve`, which has no rounding. HiGHS's answers stand beside them, right or wrong.

All problems are made up: analyses, densities and prices near those of common materials, drawn with fixed seeds.
"""
from fractions import Fraction as F
import hashlib
import importlib.util
import json
from pathlib import Path
import random
import sys

HERE = Path(__file__).resolve()
PATH = HERE.parents[2] / "fixtures/solver/oracle.json"
spec = importlib.util.spec_from_file_location("wide_lp", HERE.with_name("wide_lp.py"))
wide_lp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(wide_lp)

SCHEMA = "fconc.fixture.solver-oracle.v1"
# Name, lime, silica, alumina and iron oxide in percent of the dry lot, dollars a tonne.
LOTS = [("limestone", (50, 1.5, 0.5, 0.3), 4.5), ("clay", (3, 60, 17, 7), 7.5), ("sand", (1, 88, 3, 1.5), 14),
        ("iron ore", (1, 8, 3, 82), 48), ("marl", (44, 11, 3, 1.5), 5.2), ("shaly marl", (30, 25, 8, 4), 6),
        ("high-grade limestone", (53, 1, 0.4, 0.2), 7), ("fly ash", (5, 45, 25, 10), 3), ("slag", (38, 34, 10, 1), 9),
        ("shale", (2, 50, 24, 14), 2.5), ("bench limestone", (47, 6, 2, 1), 4.9), ("bauxite", (1, 3, 60, 20), 40)]
# (lots, sets of assays) of a raw mix and (aggregates, binders) of a concrete: how many of each with a least cost.
RAW = {(4, 1): 6, (5, 3): 12, (6, 6): 10, (8, 3): 10, (8, 6): 10, (10, 3): 6, (12, 6): 4, (12, 12): 2}
CONCRETE = {(2, 2): 6, (3, 3): 10, (6, 3): 12, (12, 6): 8, (25, 6): 4}
NONE_KEPT = 10
FAMILIES = ("infeasible", "unbounded", "degenerate", "ill-conditioned", "zero-objective", "tiny-pivot")
EACH = 20
WORST = F(10) ** 10
TINY = F(1, 10**12)


def drawn(rng, low, high, places=2):
    """A number with so many decimals, as an input file writes it."""
    value = F(round(rng.uniform(low, high) * 10**places), 10**places)
    whole, part = divmod(value.numerator * 10**places // value.denominator, 10**places)
    return f"{whole}.{part:0{places}d}".rstrip("0").rstrip(".") if places else str(whole)


def raised(low, more):
    """The sum of two numbers with one decimal each."""
    tenths = int((F(low) + F(more)) * 10)
    return f"{tenths // 10}.{tenths % 10}".removesuffix(".0")


def raw_document(lots, members, seed):
    rng = random.Random(f"raw {lots} {members} {seed}")
    kinds = LOTS[:4] + rng.sample(LOTS[4:], lots - 4)
    lsf, sm, am = drawn(rng, 92, 95, 1), drawn(rng, 2.1, 2.4, 1), drawn(rng, 1.1, 1.4, 1)
    windows = {name: {"low": low, "high": raised(low, drawn(rng, *more, 1)), "min_denominator_pct": least}
               for name, low, more, least in (("lsf", lsf, (2, 4), "5"), ("sm", sm, (0.4, 0.8), "2"), ("am", am, (0.4, 0.9), "1"))}
    return {
        "schema": "fconc.rawmix.solve.v1", "basis": "OvenDryMassPercent",
        "lsf_convention": "Uncorrected_2.8S_1.18A_0.65F", "set_kind": "AdmittedFinite", "nominal_usd_year": "2026",
        "dry_tonnes": str(rng.randrange(500, 5000, 100)), "max_pivots": "2048", "windows": windows,
        "lots": [{"id": name, "available_dry_t": str(rng.randrange(200, 6000, 50)),
                  "usd_per_dry_t": drawn(rng, 0.8 * price, 1.2 * price), "custody": "made up", "loi_ref": "made up"}
                 for name, _, price in kinds],
        "members": [{"id": f"week {week + 1}", "support": "made up",
                     "assays": [{"lot": name, **{oxide: drawn(rng, 0.95 * value, 1.05 * value)
                                                 for oxide, value in zip(("cao", "sio2", "al2o3", "fe2o3"), oxides)}}
                                for name, oxides, _ in kinds]} for week in range(members)],
    }


def raw_rows(d):
    """Costs and rows `a . x <= limit` over the dry tonnes of each lot, x >= 0."""
    lots, tonnes = d["lots"], F(d["dry_tonnes"])
    count = len(lots)
    rows = [([F(1)] * count, tonnes), ([F(-1)] * count, -tonnes)]
    rows += [([F(int(i == j)) for j in range(count)], F(lot["available_dry_t"])) for i, lot in enumerate(lots)]
    for member in d["members"]:
        found = {assay["lot"]: assay for assay in member["assays"]}
        lab = [[F(found[lot["id"]][oxide]) for oxide in ("cao", "sio2", "al2o3", "fe2o3")] for lot in lots]
        ratios = {"lsf": [(100 * c, F("2.8") * s + F("1.18") * a + F("0.65") * f) for c, s, a, f in lab],
                  "sm": [(s, a + f) for _, s, a, f in lab], "am": [(a, f) for _, _, a, f in lab]}
        for name, parts in ratios.items():
            low, high, least = (F(d["windows"][name][key]) for key in ("low", "high", "min_denominator_pct"))
            rows.append(([low * below - above for above, below in parts], F(0)))
            rows.append(([above - high * below for above, below in parts], F(0)))
            rows.append(([-below for _, below in parts], -least * tonnes))
    return [F(lot["usd_per_dry_t"]) for lot in lots], rows


def concrete_document(aggregates, binders, seed):
    rng = random.Random(f"concrete {aggregates} {binders} {seed}")
    volume = rng.randrange(1, 9)
    materials = []
    for at in range(binders + aggregates):
        kind = "Aggregate" if at >= binders else "Scm" if at else "Cement"
        density, price = {"Cement": ((3080, 3180), (0.1, 0.18)), "Scm": ((2200, 2950), (0.03, 0.12)),
                          "Aggregate": ((2550, 2750), (0.008, 0.03))}[kind]
        least = rng.randrange(0, 60, 5) if rng.random() < 0.15 else 0
        stock = (rng.randrange(400, 900, 10) if aggregates > 6 else rng.randrange(700, 1500, 10)) if at >= binders else rng.randrange(150, 500, 10)
        material = {"id": f"{kind.lower()} {at + 1}", "source": "made up", "kind": kind,
                    "density_basis": "SSD" if at >= binders else "DryParticle", "density_kg_m3": drawn(rng, *density, 0),
                    "minimum_dry_kg": str(least * volume), "available_dry_kg": str(stock * volume), "usd_per_dry_kg": drawn(rng, *price, 4)}
        if at >= binders:
            material |= {"moisture": drawn(rng, 0, 0.06, 3), "absorption": drawn(rng, 0.003, 0.02, 3)}
        materials.append(material)
    return {
        "schema": "fconc.mix.solve.v1", "water_model": "FullDeficitAbsorption", "nominal_usd_year": "2026",
        "volume_m3": str(volume), "air_fraction": drawn(rng, 0.01, 0.07, 3),
        "dosage_water_kg": str(rng.randrange(140, 185) * volume), "water_density_kg_m3": "998", "water_usd_per_kg": "0.002",
        "minimum_cementitious_kg": str(rng.randrange(270, 330) * volume), "max_water_cementitious_ratio": drawn(rng, 0.4, 0.6),
        "max_scm_fraction": drawn(rng, 0.2, 0.5), "max_pivots": "2048", "materials": materials,
    }


def concrete_rows(d):
    """Costs and rows over the dry kilograms of each material and the metered water.

    Aggregate counts with the water in its pores: a kilogram of dry stone fills (1 + absorption) / density, and gives
    (moisture - absorption) of water to the paste, or takes it.
    """
    materials, volume, water = d["materials"], F(d["volume_m3"]), F(d["dosage_water_kg"])
    count, rows = len(materials) + 1, []
    space, wet, binder, ratio, share = ([F(0)] * count for _ in range(5))
    for at, m in enumerate(materials):
        own = [F(int(at == j)) for j in range(count)]
        rows += [(own, F(m["available_dry_kg"])), ([-value for value in own], -F(m["minimum_dry_kg"]))]
        if m["kind"] == "Aggregate":
            space[at] = (1 + F(m["absorption"])) / F(m["density_kg_m3"])
            wet[at] = F(m["moisture"]) - F(m["absorption"])
        else:
            space[at] = 1 / F(m["density_kg_m3"])
            binder[at], ratio[at] = F(-1), -F(d["max_water_cementitious_ratio"])
            share[at] = int(m["kind"] == "Scm") - F(d["max_scm_fraction"])
    wet[-1] = F(1)
    solids = volume * (1 - F(d["air_fraction"])) - water / F(d["water_density_kg_m3"])
    rows += [(space, solids), ([-value for value in space], -solids), (wet, water), ([-value for value in wet], -water),
             (binder, -F(d["minimum_cementitious_kg"])), (ratio, -water), (share, F(0))]
    return [F(m["usd_per_dry_kg"]) for m in materials] + [F(d["water_usd_per_kg"])], rows


MADE = {"rawmix solve": (raw_document, raw_rows), "mix solve": (concrete_document, concrete_rows)}


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def ints(rng, count, low, high):
    return [F(rng.randint(low, high)) for _ in range(count)]


def least_at(rng, rows, point):
    """Costs under which no point of the rows is cheaper than this one: they all go through it."""
    pull = ints(rng, len(rows), 1, 5)
    return [-dot(pull, column) + (rng.randint(0, 3) if x == 0 else 0) for column, x in zip(zip(*(a for a, _ in rows)), point)]


def infeasible(rng, at):
    """Two rows that miss each other by a gap, from 1 down to 10^-12, among others that a point meets."""
    count = rng.randint(2, 6)
    point, gap = ints(rng, count, 0, 9), F(1, 10 ** (0, 1, 3, 6, 9, 10, 11, 12)[at % 8])
    rows = [(a, dot(a, point) + rng.randint(0, 9)) for a in (ints(rng, count, -5, 5) for _ in range(rng.randint(1, 5)))]
    a = ints(rng, count, 1, 7)
    rows += [(a, dot(a, point)), ([-value for value in a], -dot(a, point) - gap)]
    rng.shuffle(rows)
    return ints(rng, count, -5, 9), rows


def unbounded(rng, at):
    """No row stops the direction `way`, and it lowers the cost. For half of them the origin breaks a row."""
    count = rng.randint(2, 6)
    way, point = ints(rng, count, 1, 5), ints(rng, count, 2, 9)
    rows = []
    for _ in range(rng.randint(2, 7)):
        a = ints(rng, count, -5, 5)
        k = rng.randrange(count)
        a[k] -= max(dot(a, way), 0) / way[k]
        rows.append((a, dot(a, point) + (rng.randint(0, 3) if at % 2 else rng.randint(0, 9) + max(-dot(a, point), 0))))
    cost = ints(rng, count, -5, 5)
    cost[0] -= (max(dot(cost, way), 0) + F(1, 10 ** (at % 5 * 3))) / way[0]
    return cost, rows


def degenerate(rng, at):
    """More rows than variables go through the cheapest point. The first three begin at such a point and are known to
    send careless rules round in a circle for ever (Beale 1955, Kuhn, Chvatal 1983)."""
    q = F(1, 4)
    known = [
        ([-3 * q, 20, -2 * q, 6], [([q, -8, -1, 9], 0), ([2 * q, -12, -2 * q, 3], 0), ([0, 0, 1, 0], 1)]),
        ([-2, -3, 1, 12], [([-2, -9, 1, 9], 0), ([F(1, 3), 1, F(-1, 3), -2], 0), ([2, 3, -1, -12], 2)]),
        ([-10, 57, 9, 24], [([F(1, 2), F(-11, 2), F(-5, 2), 9], 0), ([F(1, 2), F(-3, 2), F(-1, 2), 1], 0), ([1, 0, 0, 0], 1)]),
    ]
    if at < len(known):
        cost, rows = known[at]
        return [F(c) for c in cost], [([F(v) for v in a], F(limit)) for a, limit in rows]
    count = rng.randint(2, 5)
    point = ints(rng, count, 0, 4)
    rows = [(a, dot(a, point)) for a in (ints(rng, count, -4, 6) for _ in range(count + rng.randint(2, 4)))]
    return least_at(rng, rows, point), rows


def ill_conditioned(rng, at):
    """The rows at the cheapest point are nearly the same row twice, or a piece of Hilbert's matrix."""
    if at < 5:
        count = 8 + at % 3
        rows = [[F(1, i + j + 1 + at // 3) for j in range(count)] for i in range(count)]
    else:
        count = rng.randint(2, 5)
        rows = [ints(rng, count, 1, 9) for _ in range(count)]
        off = F(1, 10 ** (11 + at % 4))
        rows[-1] = [value + off * step for value, step in zip(rows[0], ints(rng, count, -9, 9))]
    point = ints(rng, count, 1, 9)
    rows = [(a, dot(a, point)) for a in rows]
    return least_at(rng, rows, point), rows


def zero_objective(rng, at):
    """Nothing costs anything: is there a point at all? Every fourth has none."""
    cost, rows = infeasible(rng, at) if at % 4 == 3 else unbounded(rng, at)
    return [F(0)] * len(cost), rows


def tiny_pivot(rng, at):
    """Only a row with a very small number stops the first variable."""
    count = rng.randint(2, 5)
    small = F(rng.randint(1, 9), 10 ** (13 + at % 4))
    point = ints(rng, count, 1, 9)
    rows = [([-abs(a[0]), *a[1:]], F(0)) for a in (ints(rng, count, -5, 5) for _ in range(count))]
    rows = [(a, dot(a, point) + rng.randint(0, 9) + 9 * abs(a[0])) for a, _ in rows]
    rows.append(([small] + [small * value for value in ints(rng, count - 1, 0, 3)], small * rng.randint(20, 90)))
    rows += [([F(int(j == k)) for j in range(count)], F(rng.randint(10, 30))) for k in range(1, count)]
    return [F(-rng.randint(3, 9))] + ints(rng, count - 1, -2, 5), rows


def spread(rows, point):
    """The 1-norm of the square matrix of rows that hold with equality at the point, times that of its inverse."""
    square = [list(a) for a, limit in rows if dot(a, point) == limit]
    count = len(point)
    if len(square) != count or min(point) <= 0:
        return F(0)
    table = [row + [F(int(i == j)) for j in range(count)] for i, row in enumerate(square)]
    for j in range(count):
        i = next((i for i in range(j, count) if table[i][j]), None)
        if i is None:
            return F(0)
        table[j], table[i] = table[i], table[j]
        table[j] = [value / table[j][j] for value in table[j]]
        for k in range(count):
            if k != j:
                table[k] = [value - table[k][j] * above for value, above in zip(table[k], table[j])]

    def norm(columns):
        return max(sum(abs(value) for value in column) for column in columns)
    return norm(zip(*square)) * norm(list(zip(*table))[count:])


def belongs(family, cost, rows, kind, point, pivots):
    """Whether a problem has what its family is named for."""
    if family == "infeasible":
        return kind == "Infeasible"
    if family == "unbounded":
        return kind == "Unbounded"
    if family == "zero-objective":
        return not any(cost) and kind in ("Optimal", "Infeasible")
    if kind != "Optimal":
        return False
    if family == "degenerate":
        # At the cheapest point, or at the origin, where the search for it begins.
        limits = [limit for _, limit in rows]
        return min(limits) == 0 or sum(dot(a, point) == limit for a, limit in rows) + point.count(0) > len(point)
    if family == "ill-conditioned":
        return spread(rows, point) >= WORST
    return min(pivots, default=TINY) < TINY


MAKERS = dict(zip(FAMILIES, (infeasible, unbounded, degenerate, ill_conditioned, zero_objective, tiny_pivot)))


def family_problems():
    """(family, name, cost, rows, kind, least cost or None), each answer proved."""
    for family in FAMILIES:
        kept = seed = 0
        while kept < EACH:
            cost, rows = MAKERS[family](random.Random(f"{family} {seed}"), kept)
            pivots = []
            kind, point, proof = wide_lp.solve(cost, rows, pivots)
            assert wide_lp.proved(cost, rows, kind, point, proof), (family, seed)
            if belongs(family, cost, rows, kind, point, pivots):
                yield family, f"{family} {kept + 1}, seed {seed}", cost, rows, kind, dot(cost, point) if kind == "Optimal" else None
                kept += 1
            seed += 1


def ask_highs(cost, rows):
    """HiGHS's word and its cost in as many digits as it has."""
    import numpy
    from scipy.optimize import linprog
    matrix = numpy.array([[float(value) for value in a] for a, _ in rows])
    found = linprog([float(c) for c in cost], A_ub=matrix, b_ub=[float(limit) for _, limit in rows], method="highs")
    kind = {0: "Optimal", 2: "Infeasible", 3: "Unbounded"}.get(found.status, "Unclear")
    if kind != "Optimal":
        return {"kind": kind, "cost": None}
    cost = f"{found.fun:.12f}".rstrip("0").rstrip(".")
    return {"kind": kind, "cost": "0" if cost == "-0" else cost}


def highs_version():
    import scipy
    import scipy.optimize._highspy._core as core
    parts = (core.HIGHS_VERSION_MAJOR, core.HIGHS_VERSION_MINOR, core.HIGHS_VERSION_PATCH)
    return f"HiGHS {'.'.join(map(str, parts))} in SciPy {scipy.__version__}"


def mixes():
    """Draw until each size has its number with a least cost; the first few without one are kept as well."""
    kept = []
    for command, sizes in (("rawmix solve", RAW), ("mix solve", CONCRETE)):
        without = 0
        for size, wanted in sizes.items():
            seed = 0
            while wanted:
                document = MADE[command][0](*size, seed)
                answer = ask_highs(*MADE[command][1](document))
                if answer["kind"] == "Optimal" or (answer["kind"] == "Infeasible" and without < NONE_KEPT):
                    kept.append((command, size, seed, answer))
                wanted -= answer["kind"] == "Optimal"
                without += answer["kind"] == "Infeasible"
                seed += 1
    return kept


def text(oracle, drawn_mixes, beside):
    """The file: a line for each problem."""
    mix_lines = [json.dumps({"command": command, "draw": f"{size[0]} {size[1]} {seed}", "highs": answer,
                             "input": MADE[command][0](*size, seed)}, separators=(",", ":"))
                 for command, size, seed, answer in drawn_mixes]
    family_lines = [json.dumps({"family": family, "name": name, "cost": [str(c) for c in cost],
                                "rows": [{"a": [str(value) for value in a], "limit": str(limit)} for a, limit in rows],
                                "kind": kind, "least_cost": None if least is None else str(least), "highs": answer},
                               separators=(",", ":"))
                    for (family, name, cost, rows, kind, least), answer in zip(family_problems(), beside, strict=True)]
    about = ("Made up by tools/recomp/solver_oracle.py. A number is a decimal or two whole numbers with a stroke between. "
             "`highs` is what HiGHS answers; `kind` and `least_cost` are what a simplex on Python's fractions proves.")
    head = json.dumps({"schema": SCHEMA, "about": about, "oracle": oracle})[:-1]
    parts = (head, ', "mixes": [\n', ",\n".join(mix_lines), '\n], "families": [\n', ",\n".join(family_lines), "\n]}\n")
    return "".join(parts)


def stored():
    """The answers of HiGHS in the file, in the form that `text` takes."""
    file = json.loads(PATH.read_text())
    drawn_mixes = []
    for problem in file["mixes"]:
        first, second, seed = map(int, problem["draw"].split())
        drawn_mixes.append((problem["command"], (first, second), seed, problem["highs"]))
    return file["oracle"], drawn_mixes, [problem["highs"] for problem in file["families"]]


def same(one, other):
    """The same word, and costs within 10^-9 of each other."""
    if one["kind"] != other["kind"] or one["cost"] is None:
        return one == other
    a, b = F(one["cost"]), F(other["cost"])
    return abs(a - b) <= F(1, 10**9) * max(abs(a), abs(b))


if __name__ == "__main__":
    if sys.argv[1:] == ["--write"]:
        beside = [ask_highs(cost, rows) for _, _, cost, rows, _, _ in family_problems()]
        PATH.write_text(text(highs_version(), mixes(), beside))
    elif sys.argv[1:] == ["--check"]:
        if PATH.read_text() != text(*stored()):
            sys.exit(f"{PATH.name} does not follow from this file")
        digest = f"good: sha256 {hashlib.sha256(PATH.read_bytes()).hexdigest()}"
        try:
            version = highs_version()
        except ImportError:
            print(f"{digest}; SciPy is not at hand, so HiGHS was not asked again")
            sys.exit()
        for command, size, seed, answer in stored()[1]:
            if not same(answer, ask_highs(*MADE[command][1](MADE[command][0](*size, seed)))):
                sys.exit(f"{version} answers {command} {size} {seed} in another way")
        print(f"{digest}; {version} gives the same answers to the mixes")
    else:
        sys.exit(__doc__)
