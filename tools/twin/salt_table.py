#!/usr/bin/env python3
"""Build archive/twin/salt.json: how deep the sea's salt gets into concrete, by its mix and its age (plan §44.48).

    python3 -I tools/twin/salt_table.py --check | --write

Salt from sea water slowly moves into sound concrete, and once enough of it is at the steel, the steel can rust. How
fast it moves depends on the water ratio and on silica fume, fly ash and slag. This program fits a rule for that on
concretes that lay in the sea, judges it on regions that it was not fitted on, and writes the table that `fconc mix
salt` is compiled with.

The rule: chloride at a depth x after t years is `surface` times erfc(x / 2 / sqrt(D t)), and

    ln D = level + water_ratio * (w - 0.40) + silica * min(s, 7%) / 7% + ash * min(a, 30%) / 30%
           + slag * min(g, 70%) / 70% - years * ln(t)

with D in millionths of a millionth of a square metre a second, w pounds of water for each pound of cement, silica
fume, ash and slag, and s, a, g their shares. Chloride is all that acid dissolves, also what the cement has bound.
This D is the *apparent* one: that which, held constant from the first day to the age t, gives the profile at that
age. It is not how fast salt moves at the age t, and the rule never uses it so.

The files in `archive/twin/salt/` (NOTICE.md there names the reports and their pages):

- `mixes.csv`: the concretes. Sweden's report counts a pound of ash as 0.3 pounds of cement; here water stands over all
  pounds. For most of Florida's bridges only the limits of the specification are known (`note`).
- `coefficients.csv`: coefficients and surface values that the reports fitted to their profiles, in 1e-12 m²/s and in
  percent of the weight of cement, silica fume, ash and slag. Zhanjiang's paper prints for each mix what its curve
  through ten years of tests gives at 28 and 56 days; `points` takes that curve at 1, 2, 4, 7 and 10 years.
- `profiles.csv`: chloride by depth. Sweden's slabs were 100 mm thick and wet on both faces. The last sample of a core
  from Florida is a slice about an inch thick from its inner end, often an inch or two behind the others.
- `decks.csv`: road decks in Virginia, to show why the command does not answer for them.

How the numbers come about:

- `fit` gives each region a level of its own, drawn towards zero, so that differences between mixes on one coast count
  for more than those between coasts. A mix or a bridge counts once, however many cores it has. A pull towards zero
  keeps a number small that the data do not ask for. The shares hardly feel it. The water ratio's number does, because
  ratios differ by hundredths. That matters most with Sweden left out: the mixes of the other two coasts have ratios
  from 0.32 to 0.41 and alone ask for far too great a number.
- For two Swedish mixes the report has no fitted number, so `late` fits their profile of 19 years.
- `surface` is the mean of the mixes' surface values in Sweden and Florida, on the scale of logarithms. It is not fitted
  to the mix: with it, regions that were left out were told no better.
- `checks.left_out`: each region judged by a rule that was fitted without it. `miss` compares the greatest depth at
  which the chloride is still at a level with the depth that is told: the logarithm of their ratio, times 100, so about
  percent. `off` is its usual size (root of the mean square) over mixes and bridges, `mean` its mean. Where the
  chloride was at the level as deep as anybody measured, or fell below it somewhere between two samples that are more
  than 20 mm apart, an answer that agrees with that is no miss. So a slab with salt in its middle cannot show that too
  much is told; `off_where_known` takes only the cores whose depth is known, of `mixes_where_known` mixes. `in_range`
  and `outside` count the cores that surely lay in the range that is told or out of it, and `cannot_tell` the others.
- `pairs`: two different mixes of one region whose depths, brought to ten years by the rule's clock, differ by more than
  a fifth; `right` is how often the way named the right one as the less deep. `one_for_all` names none. Four pairs of
  one mix each (three in Sweden, one in Florida) differ by as much, which no rule on the mix can tell.
- The rivals: `one_for_all` knows the age and not the mix; `life_365` is the coefficient of the program Life-365 (its
  user manual 2.2.3, equations 4, 7 and 8 and 35 kJ/mol; Sweden's sea has a mean of 11 °C, and for Florida's the air of
  Tampa stands in), with this rule's surface value and not with its own.
- `checks.coefficients`: how far the coefficients themselves were off. `ratio_off` and `ratio_in_range` are about the
  ratio of two mixes' depths, over all pairs of one region.
- `checks.choices`: the form of the rule and the pull towards zero were chosen by such trials. Here is what each would
  have given, so nobody has to take the misses above for those of a rule that was written down beforehand.
- `checks.splash`: Sweden's panels above the water, judged by the rule that knows nothing of Sweden.
- `checks.cracks`: in how many of Florida's cores a sample from deeper than two inches still held 0.4%, on cracks and
  beside them.
- `checks.decks`: the coefficients of Virginia's decks, by what was specified.

The shares above which more ash, slag or silica fume count no further are the most that several mixes had. `tested` is
what was measured, water ratios for each kind of mix apart; the command answers for nothing else.
"""

import argparse
import csv
import hashlib
import importlib.util
import json
import math
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent


def _load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


rt = _load("ripe_table", HERE / "ripe_table.py")
ROOT, ONE, power, ln, half_up = rt.ROOT, rt.ONE, rt.power, rt.ln, rt.half_up
decimal, encode = rt.decimal, rt.encode

DATA = ROOT / "archive/twin/salt"
TABLE, ANSWERS = ROOT / "archive/twin/salt.json", ROOT / "fixtures/twin/salt_answers.json"
CAPTURED_US = 1_798_323_600_000_000  # 2026-12-26T22:20:00Z, after the last document was fetched

YEAR = 365.25 * 86400
FITTED = ("Sweden", "Zhanjiang", "Florida")
JUDGED = ("Sweden", "Florida")  # Zhanjiang's paper prints no profiles
CELSIUS = {"Sweden": 11, "Florida": (74.5 - 32) / 1.8}
NUMBERS = ("level", "water_ratio", "silica", "ash", "slag", "years")
MIDDLE = 0.40
CAPS = (7, 30, 70)  # percent of silica fume, ash and slag above which more counts no further
SPREAD, PULL, NOISE = 0.5, 0.05, 0.35
NEAR_MM = 20  # between points that are farther apart only an interval is known
HALF = "0.50"
HALF_RATIO = "0.35"
LEVELS = (20, 100)  # hundredths of a percent
JUDGED_AT = (0.2, 0.4, 0.7, 1.0)
DEEPEST_UM = 50_800  # two inches
COVERS = ("0.50", "2.00")
YEARS = (2, 5, 10, 15, 20)
CREDIT = ("Chloride measured by D. Boubitsas, L. Tang and P. Utgenannt in Sweden, by A. A. Sagüés, S. C. Kranc and "
          "others in Florida, by Z. Fan and others in Zhanjiang, and by G. S. Williamson on Virginia's decks. Compared "
          "by this project, and not reviewed by them")
SOURCES = {
    "SWEDEN": {
        "title": "Chloride Ingress in Concrete Exposed to Marine Environment - Field data up to 20 years' exposure, "
                 "Dimitrios Boubitsas, Luping Tang and Peter Utgenannt, SBUF 12684, 2014",
        "url": "https://vpp.sbuf.se/Public/Documents/ProjectDocuments/3eeeb6c8-5993-4e94-a143-6aad4f103613/"
               "FinalReport/SBUF%2012684%20Slutrapport%20Materialegenskaper%20f%C3%B6r%20betongs%20livsl%C3%A4ngd.pdf",
        "sha256": "2f6fbc6c42e1f05b2308a71d0f86d9583e1a18f9906df738bd391654d93b16cb",
        "pdf_pages": "11-13, 64-100, 102 and 103"},
    "FLORIDA": {
        "title": "Corrosion Forecasting for 75-Year Durability Design of Reinforced Concrete, Alberto A. Sagüés, S. C. "
                 "Kranc and others, Florida Department of Transportation BA502, 2001",
        "url": "https://fdotwww.blob.core.windows.net/sitefinity/docs/default-source/research/reports/"
               "fdot-805-rev-4-17-06.pdf",
        "sha256": "c2e6e2224a8bfbf0a30ffdef3772586777c403215d8fa1d51a7c067a21671eb4", "pdf_pages": "50-68"},
    "ZHANJIANG": {
        "title": "Transfer Parameter Analysis of Chloride Ingress into Concrete Based on Long-Term Exposure Tests in "
                 "China's Coastal Region, Zhihong Fan and others, Materials 15(23), 8517, 2022, CC BY 4.0",
        "url": "https://doi.org/10.3390/ma15238517",
        "sha256": "c35965c99f6faff36137c8220f82574e0cd45b70bbb9574b5e2ff8691f9de470", "pdf_pages": "tables 4 and 7"},
    "VIRGINIA": {
        "title": "Service Life Modeling of Virginia Bridge Decks, Gregory S. Williamson, dissertation, Virginia Tech, "
                 "2007, with its appendix D", "url": "https://vtechworks.lib.vt.edu/handle/10919/26594",
        "sha256": "449187526cd4dbe60a636192ff9231a5e6e508563229679d2aaeac9d2035b23b",
        "pdf_pages": "69 and 98, and 2-4 of appendix D"},
    "TAMPA": {
        "title": "U.S. Climate Normals 1991-2020, Tampa International Airport, annual mean 74.5 °F, NOAA NCEI",
        "url": "https://noaa-normals-pds.s3.amazonaws.com/normals-annualseasonal/1991-2020/access/USW00012842.csv",
        "sha256": "f388f297454c226b87d1283b847cf88957fd68695ab1a51e4badce893131b643", "pdf_pages": "ANN-TAVG-NORMAL"},
}
PLAIN = {"cement": "700", "water": "280"}
ASKED = [
    {**PLAIN, "level": "0.4"},
    {**PLAIN, "level": "0.4", "cover-in": "2"},
    {**PLAIN, "level": "0.4", "cover-in": "1.5", "new-cement": "280", "new-slag": "420", "new-water": "266"},
    {**PLAIN, "level": "0.7", "cover-in": "1.25", "new-cement": "525", "new-ash": "175", "ash-class": "F"},
    {**PLAIN, "level": "1", "new-water": "315"},
    {**PLAIN, "level": "0.25", "new-cement": "651", "new-silica": "49"},
    {"cement": "250", "slag": "500", "water": "270", "level": "0.4", "cover-in": "0.50"},
    {"cement": "602", "ash": "150", "water": "278", "ash-class": "F", "level": "0.43", "cover-in": "2",
     "new-cement": "542", "new-silica": "60"},
    {"cement": "988", "silica": "52", "water": "260", "level": "1.00", "cover-in": "0.75"},
    {"cement": "660", "water": "330", "level": "0.2", "cover-in": "1"},
]


# ---- the measurements ------------------------------------------------------------------------------------------------


def rows(name):
    with open(DATA / name, newline="", encoding="utf-8") as file:
        return list(csv.DictReader(file))


def mixes():
    """{(region, mix): (water ratio, percent of silica fume, of ash, of slag)}"""
    return {(r["region"], r["mix"]): tuple(float(r[key]) for key in
                                           ("water_ratio", "silica_percent", "ash_percent", "slag_percent"))
            for r in rows("mixes.csv")}


def cores():
    """Each core once: its region, mix, zone, age, faces, whether it sat on a crack, and its (depth in mm, percent)."""
    found = {}
    for r in rows("profiles.csv"):
        key = (r["region"], r["mix"], r["zone"], r["core"])
        core = found.setdefault(key, {"region": r["region"], "mix": r["mix"], "zone": r["zone"], "crack": r["crack"],
                                      "years": float(r["years"]), "faces": int(r["wet_faces"]), "points": []})
        core["points"].append((float(r["depth_mm"]), float(r["chloride_percent"])))
    return list(found.values())


def slab(depth, theta, faces):
    """The share of the surface's chloride at a depth in mm; theta is D times the time, in mm²."""
    if faces == 1:
        return math.erfc(depth / 2 / math.sqrt(theta))
    half, total = 50.0, 0.0  # the slabs were 100 mm thick
    for n in range(200):
        k = (2 * n + 1) * math.pi / 2
        term = math.exp(-k * k * theta / half**2)
        total += (-1) ** n / (2 * n + 1) * term * math.cos(k * (half - depth) / half)
        if term < 1e-14:
            break
    return 1 - 4 / math.pi * total


def theta(coefficient, years):
    return coefficient * years * YEAR * 1e-6


def inwards(points):
    """The profile from its peak among the first four points on. Rain and the skin leave less salt before it."""
    top = max(range(min(4, len(points))), key=lambda i: points[i][1])
    return points[top:]


def late(core):
    """The coefficient and the surface value that fit a profile best."""
    points = inwards(core["points"])

    def best(log):
        shape = [slab(depth, theta(math.exp(log), core["years"]), core["faces"]) for depth, _ in points]
        surface = sum(s * c for s, (_, c) in zip(shape, points)) / sum(s * s for s in shape)
        return sum((surface * s - c) ** 2 for s, (_, c) in zip(shape, points)), surface

    low, high = math.log(0.01), math.log(100)
    golden = (math.sqrt(5) - 1) / 2
    while high - low > 1e-7:
        a, b = high - golden * (high - low), low + golden * (high - low)
        low, high = (low, b) if best(a)[0] < best(b)[0] else (a, high)
    return math.exp((low + high) / 2), best((low + high) / 2)[1]


def points():
    """Every coefficient that the rule is fitted on: region, mix, years, coefficient, percent at the surface."""
    out, two = [], {}
    for r in rows("coefficients.csv"):
        if r["region"] == "Zhanjiang":
            two.setdefault(r["mix"], []).append((float(r["years"]), float(r["coefficient"])))
        elif float(r["years"]) >= 1:
            out.append((r["region"], r["mix"], float(r["years"]), float(r["coefficient"]), float(r["surface_percent"])))
    for mix, ((a, first), (b, second)) in two.items():
        slope = math.log(first / second) / math.log(b / a)
        out += [("Zhanjiang", mix, years, first * (years / a) ** -slope, None) for years in (1, 2, 4, 7, 10)]
    told = {(region, mix) for region, mix, *_ in out}
    for core in cores():
        if core["zone"] == "under water" and (core["region"], core["mix"]) not in told:
            out.append((core["region"], core["mix"], core["years"], *late(core)))
    return out


# ---- the rule --------------------------------------------------------------------------------------------------------


def features(mix, years):
    water, *shares = mix
    return [1.0, water - MIDDLE, *(min(share, cap) / cap for share, cap in zip(shares, CAPS)), -math.log(years)]


def plain(mix, years):
    """The same without the mix."""
    return [1.0, -math.log(years)]


def slower(ash, slag):
    """The same with a clock of its own for ash, or for ash and slag."""
    def form(mix, years):
        line = features(mix, years)
        return [*line, line[-1] * max(line[3] if ash else 0, line[4] if slag else 0)]
    return form


def solved(matrix, right):
    """Gauss's way, with the largest pivot."""
    n = len(right)
    a = [[*row, r] for row, r in zip(matrix, right)]
    for i in range(n):
        top = max(range(i, n), key=lambda j: abs(a[j][i]))
        a[i], a[top] = a[top], a[i]
        for j in range(i + 1, n):
            f = a[j][i] / a[i][i]
            a[j] = [q - f * p for p, q in zip(a[i], a[j])]
    out = [0.0] * n
    for i in reversed(range(n)):
        out[i] = (a[i][n] - sum(a[i][j] * out[j] for j in range(i + 1, n))) / a[i][i]
    return out


def fit(data, known, form=features, pull=PULL):
    regions = sorted({p[0] for p in data})
    count = {}
    for p in data:
        count[p[:2]] = count.get(p[:2], 0) + 1
    lines = [(form(known[p[:2]], p[2]) + [float(p[0] == region) for region in regions], math.log(p[3]),
              1 / count[p[:2]] / NOISE**2) for p in data]
    size = len(lines[0][0])
    n = size - len(regions)
    pulls = [0.0] + [pull] * (n - 1) + [1 / SPREAD**2] * len(regions)
    matrix = [[sum(w * x[i] * x[j] for x, _, w in lines) + (pulls[i] if i == j else 0) for j in range(size)]
              for i in range(size)]
    return solved(matrix, [sum(w * x[i] * y for x, y, w in lines) for i in range(size)])[:n]


def surface(data):
    """The mean over mixes and bridges, on the scale of logarithms, in percent."""
    found = {}
    for region, mix, _, _, percent in data:
        if percent:
            found.setdefault((region, mix), []).append(math.log(percent))
    return math.exp(sum(sum(v) / len(v) for v in found.values()) / len(found))


def told(numbers, mix, years, form=features):
    return math.exp(sum(n * x for n, x in zip(numbers, form(mix, years))))


def life_365(mix, years, celsius):
    """The mean coefficient over so many years by Life-365: D after 28 days, slower with age by ash and slag."""
    water, silica, ash, slag = mix
    at_28 = 1e12 * 10 ** (-12.06 + 2.40 * water) * math.exp(-0.165 * silica)
    at_28 *= math.exp(35_000 / 8.314 * (1 / 293.15 - 1 / (273.15 + celsius)))
    m = min(0.6, 0.2 + 0.4 * (min(ash, 50) / 50 + min(slag, 70) / 70))
    first = 28 / 365.25
    return at_28 * first**m * ((first + years) ** (1 - m) - first ** (1 - m)) / (1 - m) / years


def inverse(share):
    """Where erfc has this value."""
    low, high = 0.0, 6.0
    for _ in range(80):
        middle = (low + high) / 2
        low, high = (middle, high) if math.erfc(middle) > share else (low, middle)
    return (low + high) / 2


# ---- the checks ------------------------------------------------------------------------------------------------------


def fallen(points, level):
    """Between which depths in mm the chloride falls below the level for good. (0, 0) if it is nowhere above it, and no
    end if it still is at the deepest point."""
    above = [i for i, (_, percent) in enumerate(points) if percent >= level]
    if not above:
        return 0.0, 0.0
    deepest = above[-1]
    if deepest == len(points) - 1:
        return points[deepest][0], math.inf
    (a, more), (b, less) = points[deepest:deepest + 2]
    if b - a > NEAR_MM:
        return a, b
    at = a + (more - level) / (more - less) * (b - a)
    return at, at


def reached(coefficient, core, level, percent):
    """The same by a coefficient: for a slab that is wet on both faces None if its middle is above the level."""
    th = theta(coefficient, core["years"])
    if core["faces"] == 1:
        return 2 * math.sqrt(th) * inverse(level / percent)
    if percent * slab(50.0, th, 2) >= level:
        return None
    low, high = 0.0, 50.0
    for _ in range(50):
        middle = (low + high) / 2
        low, high = (middle, high) if percent * slab(middle, th, 2) > level else (low, middle)
    return low


def misses(some, level, coefficient, percent):
    """{mix: [(the measured depth's least and most, told depth, miss)]}, without cores with less salt."""
    out = {}
    for core in some:
        low, high = fallen(core["points"], level)
        if high <= 3:
            continue
        say = reached(coefficient(core), core, level, percent) or 50.0  # a slab's middle
        miss = math.log(say / high) if say > high else math.log(say / low) if say < low else 0.0
        out.setdefault(core["mix"], []).append((low, high, say, miss))
    return out


def middle_of(values):
    values = sorted(values)
    n = len(values)
    return (values[(n - 1) // 2] + values[n // 2]) / 2


def sides(some, found, known, clock, coefficient):
    """Pairs of mixes that lie more than a fifth apart at one age, however they are read, and the right ones."""
    ends = []
    for mix, cores_of_it in found.items():
        core = next(core for core in some if core["mix"] == mix)
        # The rule's depth grows with this power of the age.
        by_age = (10 / core["years"]) ** ((1 - clock) / 2)
        low, high = (middle_of([depths[i] for depths in cores_of_it]) * by_age for i in (0, 1))
        ends.append((known[core["region"], mix], low, high, coefficient({**core, "years": 10.0})))
    pairs = right = 0
    for i, (mix, low, high, say) in enumerate(ends):
        for other, low2, high2, say2 in ends[:i]:
            if mix != other and (low > 1.2 * high2 or low2 > 1.2 * high):
                pairs += 1
                right += (say > say2) if low > low2 else (say < say2)
    return pairs, right


def scored(some, level, coefficient, percent, known, clock):
    found = misses(some, level, coefficient, percent)
    means = [sum(m for *_, m in v) / len(v) for v in found.values()]
    single = [core for v in found.values() for core in v]
    room = math.exp(float(HALF))
    inside = sum(say / room <= low and high <= say * room for low, high, say, _ in single)
    outside = sum(say * room < low or high < say / room for low, high, say, _ in single)
    sure = [[miss for low, high, _, miss in v if low == high] for v in found.values()]
    sure = [sum(v) / len(v) for v in sure if v]
    pairs, right = sides(some, found, known, clock, coefficient)
    return {"mixes": str(len(means)), "off": decimal(100 * math.sqrt(sum(m * m for m in means) / len(means))),
            "mixes_where_known": str(len(sure)),
            "off_where_known": decimal(100 * math.sqrt(sum(m * m for m in sure) / len(sure))),
            "mean": decimal(100 * sum(means) / len(means)), "cores": str(len(single)), "in_range": str(inside),
            "outside": str(outside), "cannot_tell": str(len(single) - inside - outside), "pairs": str(pairs),
            "right": str(right)}


def in_water(some, region):
    return [core for core in some if core["region"] == region and not core["crack"] and core["zone"] != "splash"]


def left_out(data, known, some):
    out = []
    for region in JUDGED:
        rest = [p for p in data if p[0] != region]
        percent = surface(rest)
        rule, clock = fit(rest, known), fit(rest, known, plain)
        ways = {
            "rule": lambda core: told(rule, known[core["region"], core["mix"]], core["years"]),  # noqa: B023
            "one_for_all": lambda core: told(clock, None, core["years"], plain),  # noqa: B023
            "life_365": lambda core: life_365(known[core["region"], core["mix"]], core["years"],
                                              CELSIUS[core["region"]]),
        }
        mine = in_water(some, region)
        for level in JUDGED_AT:
            for way, coefficient in ways.items():
                out.append({"region": region, "level_percent": decimal(level), "way": way,
                            **scored(mine, level, coefficient, percent, known, rule[-1])})
    return out


def coefficients_left_out(data, known):
    """How far the coefficients themselves were off, region by region."""
    out = []
    for region in FITTED:
        rest = [p for p in data if p[0] != region]
        by = {}
        for way, form in (("rule", features), ("one_for_all", plain)):
            numbers, errors = fit(rest, known, form), {}
            for p in data:
                if p[0] == region:
                    errors.setdefault(p[1], []).append(math.log(told(numbers, known[p[:2]], p[2], form) / p[3]))
            means = [sum(v) / len(v) for v in errors.values()]
            # Depths go with the root of the coefficient, so their ratio is off by half as much.
            apart = [abs(a - b) / 2 for i, a in enumerate(means) for b in means[:i]]
            by[way] = {"off": decimal(100 * math.sqrt(sum(m * m for m in means) / len(means))),
                       "mean": decimal(100 * sum(means) / len(means)),
                       "ratio_off": decimal(100 * math.sqrt(sum(m * m for m in apart) / len(apart))),
                       "ratio_in_range": decimal(10 * sum(m <= float(HALF_RATIO) for m in apart) / len(apart))}
        out.append({"region": region, "mixes": str(len(means)), **by})
    return out


def splash(data, known, some):
    """Sweden's panels above the water, by the rule that was fitted without Sweden."""
    rest = [p for p in data if p[0] != "Sweden"]
    numbers, percent = fit(rest, known), surface(rest)
    mine = [core for core in some if core["zone"] == "splash"]
    return [{"level_percent": decimal(level), **scored(
        mine, level, lambda core: told(numbers, known["Sweden", core["mix"]], core["years"]), percent, known,
        numbers[-1])} for level in JUDGED_AT]


def choices(data, known, some):
    """What was chosen by a look at the coasts left out, beside what was not taken."""
    out = []
    for name, form, pull in (("taken", features, PULL), ("without the pull towards zero", features, 0.0),
                             ("ash slows down more with age", slower(True, False), PULL),
                             ("ash and slag slow down more with age", slower(True, True), PULL)):
        coefficients, depths = {}, {}
        for region in FITTED:
            rest = [p for p in data if p[0] != region]
            numbers, errors = fit(rest, known, form, pull), {}
            for p in data:
                if p[0] == region:
                    errors.setdefault(p[1], []).append(math.log(told(numbers, known[p[:2]], p[2], form) / p[3]))
            coefficients[region] = sum((sum(v) / len(v)) ** 2 for v in errors.values()) / len(errors)
            if region in JUDGED:
                said = scored(in_water(some, region), 0.4, lambda core: told(  # noqa: B023
                    numbers, known[core["region"], core["mix"]], core["years"], form), surface(rest), known, 0.3)
                depths[region] = said["off"]
        out.append({"choice": name, "water_ratio": f"{fit(data, known, form, pull)[1]:.2f}",
                    "coefficients_off": {region: decimal(100 * math.sqrt(m)) for region, m in coefficients.items()},
                    "coefficients_off_in_all": decimal(100 * math.sqrt(sum(coefficients.values()) / len(FITTED))),
                    "depths_off": depths})
    return out


def cracks(some):
    """In how many of Florida's cores a sample from below two inches still held 0.4%, on cracks and beside them."""
    out = []
    for bridge in dict.fromkeys(core["mix"] for core in some if core["crack"]):
        row = {"concrete": bridge}
        for name, side in (("sound_cores", False), ("cores_on_cracks", True)):
            deep = [[percent for depth, percent in core["points"] if 1000 * depth > DEEPEST_UM] for core in some
                    if core["mix"] == bridge and core["region"] == "Florida" and bool(core["crack"]) == side]
            deep = [core for core in deep if core]
            row[name] = str(len(deep))
            row[name + "_with_the_level"] = str(sum(max(core) >= 0.4 for core in deep))
        out.append(row)
    return out


def decks():
    out = []
    for kind in dict.fromkeys(r["water_ratio"] for r in rows("decks.csv")):
        found = sorted(float(r["coefficient_mm2_year"]) for r in rows("decks.csv") if r["water_ratio"] == kind)
        in_units = [n / (YEAR * 1e-6) for n in found]
        out.append({"specified_water_ratio": kind, "decks": str(len(found)), "least": decimal(in_units[0], 2),
                    "middle": decimal(middle_of(in_units), 2), "most": decimal(in_units[-1], 2)})
    return out


# Whether a mix has silica fume, ash and slag.
KINDS = {(0, 0, 0): "cement_alone", (1, 0, 0): "silica", (0, 1, 0): "ash", (1, 1, 0): "silica_and_ash",
         (0, 0, 1): "slag"}


def tested(known):
    """The least and the most of each input that was measured; water ratios for each kind of mix apart."""
    pounds = [int(r["binder_lb"]) for r in rows("mixes.csv")]
    out = [("binder_lb", str(math.floor(min(pounds) / 10) * 10), str(math.ceil(max(pounds) / 10) * 10))]
    for kind, name in KINDS.items():
        some = [mix[0] for mix in known.values() if tuple(int(share > 0) for share in mix[1:]) == kind]
        out.append(("water_ratio_" + name, decimal(min(some), 2), decimal(max(some), 2)))
    for i, name in enumerate(("silica_percent", "ash_percent", "slag_percent"), 1):
        out.append((name, *(f"{end(mix[i] for mix in known.values() if mix[i]):g}" for end in (min, max))))
    both = [mix[1] + mix[2] for mix in known.values() if mix[1] and mix[2]]
    out += [("silica_and_ash_percent", f"{min(both):g}", f"{max(both):g}"),
            ("level_percent", *(f"{level / 100:.2f}" for level in LEVELS)), ("cover_in", *COVERS)]
    return [{"input": name, "least": least, "most": most} for name, least, most in out]


def build():
    known, data, some = mixes(), points(), cores()
    numbers = [f"{n:.2f}" for n in fit(data, known)]
    percent = f"{surface(data):.2f}"
    listed = []
    for key, mix in known.items():
        mine = [p for p in data if p[:2] == key]
        years = [p[2] for p in mine]
        by_rule = [math.log(told([float(n) for n in numbers], mix, p[2]) / p[3]) for p in mine]
        listed.append({
            "region": key[0], "mix": key[1], "water_ratio": decimal(mix[0], 2),
            **{f"{name}_percent": f"{share:g}" for name, share in zip(("silica", "ash", "slag"), mix[1:])},
            "youngest_years": decimal(min(years)), "oldest_years": decimal(max(years)),
            "coefficient": decimal(math.exp(sum(math.log(p[3]) for p in mine) / len(mine)), 2),
            "told_over_fitted": decimal(math.exp(sum(by_rule) / len(by_rule)), 2)})
    return {
        "schema": "mix-salt/1", "last_evidence_us": str(CAPTURED_US), "credit": CREDIT, "sources": SOURCES,
        "rule": {**dict(zip(NUMBERS, numbers)), "from_water_ratio": decimal(MIDDLE, 2),
                 **{f"{name}_counts_to_percent": str(cap) for name, cap in zip(("silica", "ash", "slag"), CAPS)},
                 "surface_percent": percent, "half_width": HALF, "ratio_half_width": HALF_RATIO,
                 "deepest_in": inches(DEEPEST_UM)},
        "tested": tested(known),
        "erfc_inverse": [str(round(ONE * inverse(level / 100 / float(percent))))
                         for level in range(LEVELS[0], LEVELS[1] + 1)],
        "checks": {"left_out": left_out(data, known, some), "coefficients": coefficients_left_out(data, known),
                   "choices": choices(data, known, some), "splash": splash(data, known, some), "cracks": cracks(some),
                   "decks": decks()},
        "mixes": listed,
    }


# ---- the answers, in whole numbers as in the program -----------------------------------------------------------------


def hundredths(text):
    whole, _, part = text.partition(".")
    sign = -1 if whole.startswith("-") else 1
    return sign * (100 * abs(int(whole)) + int(part.ljust(2, "0") or 0))


def logarithm(rule, mix, months):
    """ln D in billionths; the mix is in pounds of cement, silica fume, ash, slag and water."""
    cement, silica, ash, slag, water = mix
    total = cement + silica + ash + slag
    at = {name: hundredths(rule[name]) * ONE // 100 for name in NUMBERS}
    out = at["level"] + at["water_ratio"] * (100 * water - 40 * total) // (100 * total)
    for name, part, cap in zip(("silica", "ash", "slag"), (silica, ash, slag), CAPS):
        out += at[name] * min(100 * part, cap * total) // (cap * total)
    return out - at["years"] * ln(months, 12) // ONE


def micrometres(log, months, inverse_at):
    """How deep the level is."""
    square = 1_262_304 * power(log) * months // 120  # 4 D t, in millionths of a millimetre squared
    return math.isqrt(square) * inverse_at // 10**12


def inches(depth):
    """To the nearest tenth, or None below what was measured."""
    if depth > DEEPEST_UM:
        return None
    tenths = half_up(depth, 2540)
    return f"{tenths // 10}.{tenths % 10}"


def pounds_of(n):
    return f"{n // 100}.{n % 100:02}"


def described(mix, level):
    cement, silica, ash, slag, water = mix
    total = cement + silica + ash + slag
    ratio = half_up(100 * water, total)
    return {"cement_lb": str(cement), "silica_lb": str(silica), "ash_lb": str(ash), "slag_lb": str(slag),
            "water_lb": str(water), "cementitious_lb": str(total), "water_ratio": f"{ratio // 100}.{ratio % 100:02}",
            "silica_percent": str(half_up(100 * silica, total)), "ash_percent": str(half_up(100 * ash, total)),
            "slag_percent": str(half_up(100 * slag, total)), "level_lb": pounds_of(half_up(level * total, 100))}


def answer(table, args):
    """What `fconc mix salt` says of a question that it does not refuse."""
    rule = table["rule"]
    level = hundredths(args["level"])
    at = int(table["erfc_inverse"][level - LEVELS[0]])
    half = hundredths(rule["half_width"]) * ONE // 100
    pounds = [int(args.get(name, "0")) for name in ("cement", "silica", "ash", "slag", "water")]
    new = [int(args.get(f"new-{name}", old)) for name, old in zip(("cement", "silica", "ash", "slag", "water"), pounds)]
    cover = 254 * hundredths(args["cover-in"]) if "cover-in" in args else None

    def depth(mix, months, off):
        # A depth that is off by a factor is a coefficient that is off by its square.
        return micrometres(logarithm(rule, mix, months) + 2 * off, months, at)

    def when(mix, off):
        for months in range(24, 241):
            if depth(mix, months, off) >= cover:
                tenths = -(-10 * months // 12)
                return {"years": f"{tenths // 10}.{tenths % 10}", "at_most": months == 24}
        return None

    def of(mix):
        ages = [{"years": str(years), "expected_in": inches(depth(mix, 12 * years, 0)),
                 "low_in": inches(depth(mix, 12 * years, -half)), "high_in": inches(depth(mix, 12 * years, half))}
                for years in YEARS]
        out = {**described(mix, level), "by_age": ages}
        return {**out, "reaches_cover": None if cover is None else {
            "soonest": when(mix, half), "expected": when(mix, 0), "latest": when(mix, -half)}}

    out = {"level_percent": f"{level // 100}.{level % 100:02}",
           "cover_in": None if cover is None else f"{cover // 25400}.{cover % 25400 // 254:02}", "mix": of(pounds)}
    if new == pounds:
        return {**out, "new": None, "new_over_old": None}
    apart = (logarithm(rule, new, 12) - logarithm(rule, pounds, 12)) // 2
    room = hundredths(rule["ratio_half_width"]) * ONE // 100
    ratio = {key: pounds_of(half_up(power(apart + off), 10_000_000))
             for key, off in (("expected", 0), ("low", -room), ("high", room))}
    return {**out, "new": of(new), "new_over_old": ratio}


def answers(table):
    found = [{"args": ["--exposure", "sea", *(w for name, value in args.items() for w in (f"--{name}", value))],
              "data": answer(table, args)} for args in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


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
        print(f"{TABLE} or {ANSWERS.name} is not what the files in {DATA.name}/ give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['mixes'])} mixes, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
