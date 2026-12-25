#!/usr/bin/env python3
"""Build archive/twin/mix.json: what a changed mix does to the strength of concrete at 28 days (plan §44.40).

    python3 -I tools/twin/mix_table.py --check | --write

A recipe alone does not say how strong its concrete gets: with other cement, stone and curing, two laboratories are
often a third apart. But one tested mix says much about another one of the same materials. This program fits a rule
for that change on measured strengths, judges it on tests that it was not fitted on, and writes the table that `fconc
mix change` is compiled with.

The rule: ln(strength) falls by `water` for each unit of water over what counts as cement. A pound of slag counts as
`slag` percent of a pound of cement and a pound of Class F ash as `ash` percent. So

    new strength = tested strength * exp(-water * (x_new - x_old)),  x = water / (cement + slag share + ash share)

Four sets of measurements, all in `archive/twin/mix/` (NOTICE.md there names their authors and licences):

- `yeh.xls`: laboratory tests that Yeh published. Those at 28 days are used, and exact repeats count once.
- `studies.xlsx`: 28-day strengths collected from the 67 published studies that it names; many of its numbers are cube
  strengths times 0.85. Used are the mixes without silica fume whose amounts lie inside what Yeh tested. Left out are
  studies whose water is one and the same multiple of the cement in every blend, as if somebody had multiplied the
  water ratio by the cement alone; mixes within 1 kg of one of Yeh's in all amounts (Yeh's own paper is among the
  studies); those named as Class C ash; studies that give two strengths for the same amounts and so changed something
  else (where the names tell what, seven cements or two contents of recycled stone, each kind gets a level of its
  own); and copies of a study under a second number. `checks.fitted_on.left_out` counts the mixes.
- `boxcrete.csv`: the concretes of the third material set of BOxCrete, made in Illinois with US materials. They are
  never fitted on, only judged.
- `us_reports.csv`: four US reports that tested cement alone beside slag and Class F ash, with the air in the fresh
  concrete where they print it. The rule is not fitted on them, but one number of the range is.

How the numbers come about:

- `fit` gives every study a level of its own, so only changes inside a study count. A study with four times the mixes
  counts twice as much.
- `checks.studies` judges each study by numbers that were fitted without it and without any that shares four recipes
  with it. `checks.boxcrete` and the rest use the rule as it stands. Every ordered pair of mixes of the same materials
  is a question: this one was tested, how strong is that one? An error is the logarithm of guess over measurement,
  times 100: about percent. The numbers are the usual size of one (root of the mean square). All studies count the
  same.
- The rivals: `aci` is the table of strength by water ratio in ACI 211.1, used for the same change; `water_ratio` is
  the rule without weights for slag and ash; `none` says that nothing changes.
- `width`: about eight of ten changes came out within this factor, or more. `blends` is the smallest number that holds
  eight of ten of the left-out questions in every kind of change but the large ones, one by one and study by study;
  `of_change` the part of the told change that holds the large ones. Set 3 then had to have seven of ten inside in
  every kind, and for that `blends` was widened by 0.01 (`checks.fitted_on` has what each set asks for).
  `cement_alone` does it for the ash swaps and for Wisconsin's mixes of cement alone; Yeh's are left to check it.
- `checks.cement_to_ash` and `checks.cement_to_slag`: pairs that start from cement alone, in the US reports, each with
  its own admixture and total. For ash the rule beats all rivals. For slag it loses to `none`, so the command refuses.
  Most of these swaps are not like for like: pounds, water or air changed as well. `swaps` shows it, and `alike` marks
  those within 2% of the pounds, 0.01 of the water ratio and 1.5 points of air. One swap with half ash is not among
  the judged ones: the rule told 56% less strength, 75% was measured, and the command refuses so much ash.
- `checks.cement_alone` and `checks.cement_alone_yeh`: two mixes without slag and ash. There ACI's table was nearer
  than the rule, so the command answers with the table.
- `checks.by_change`: the same misses for pairs in which only one thing changes much. For more or less slag alone the
  rule is no better than ACI's table in the studies.
- `checks.recipe_alone`: the strength told from a recipe with nothing tested, by a rule that was fitted on Yeh's tests
  only. `between` is how far apart studies lie.
- `checks.direction`: how often the rule had the sign right where it told a change of a tenth or more.
- `early`: how much of its strength at 28 days a mix of `boxcrete.csv` with slag had after 3, 5 and 14 days at 22 °C.
- `tested`: the least and the most of each input among the blends of the last three files, rounded outward, and among
  the mixes of cement alone in the US reports and in Yeh's judged series. The command refuses more. So it does if the
  water ratio changes more than in any judged pair, and if more ash is to replace cement alone than two reports
  tested. A blend has 10% of slag and ash or more: with 5% the rule lost to ACI's table.

The form of the rule, its three numbers instead of six, only 28 days instead of all ages, the refusals and ACI's table
for cement alone were chosen after looks at these sets. `planning/plan_parts/P7_lead.md` §44.40 says which look
decided what.
"""

import argparse
import csv
import hashlib
import importlib.util
import json
import math
from collections import defaultdict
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


sw = _load("swing_table", HERE / "swing_table.py")
ROOT, ONE, Refusal, power = sw.ROOT, sw.ONE, sw.Refusal, sw.power
books = _load("mis_archive", ROOT / "tools/data_rho/mis_archive.py")

FOLDER = ROOT / "archive/twin/mix"
TABLE, ANSWERS = ROOT / "archive/twin/mix.json", ROOT / "fixtures/twin/mix_answers.json"

PSI = 145.0377377  # in a MPa
YARD = 1.6855549  # pounds in a cubic yard for a kilogram in a cubic metre
PARTS = ("cement", "slag", "ash", "water")
# ACI 211.1, strength by water over cementitious material, concrete without entrained air.
ACI = (("0.33", 7000), ("0.41", 6000), ("0.48", 5000), ("0.57", 4000), ("0.68", 3000), ("0.82", 2000))
CREDIT = ("Strengths published by I-C. Yeh; by the authors of the studies that M. Ünverdi collected; by B. Baten and "
          "others for BOxCrete, © Meta Platforms, Inc. and affiliates; and by laboratories of Washington, Louisiana, "
          "Wisconsin and NIST. Computed from their data by this project, and not reviewed by them")
SOURCES = {
    "UCI-165": {
        "title": "Concrete Compressive Strength, I-Cheng Yeh, UCI Machine Learning Repository, 2007",
        "url": "https://archive.ics.uci.edu/dataset/165/concrete+compressive+strength",
        "file": "yeh.xls", "licence": "CC BY 4.0"},
    "ZENODO-24108549": {
        "title": "SCMs Dataset - Cylinder Compressive Strength of Concrete, Murteda Ünverdi, Zenodo, 2026",
        "url": "https://zenodo.org/records/24108549", "file": "studies.xlsx", "licence": "CC BY 4.0"},
    "BOXCRETE": {
        "title": "BOxCrete, boxcrete_data.csv at commit 3f5a4559c7596912f83cd849f76b8a6353badd6d, 2026",
        "url": "https://github.com/facebookresearch/SustainableConcrete", "file": "boxcrete.csv", "licence": "MIT"},
    "US-REPORTS": {
        "title": "Mixes and strengths typed from the tables of the four documents in `reports`",
        "file": "us_reports.csv", "licence": "facts from reports of US agencies"},
}
REPORTS = {
    "washington-2014": {
        "title": "Trejo and Chen, Effects of Extended Discharge Time and Revolution Counts for Ready-mixed Concrete, "
                 "WSDOT WA-RD 831.1, 2014",
        "sha256": "fb3bacbb362b50d40dfddacc61a1898b5ea623fe2b78530f6a063db2048b41c6"},
    "louisiana-2012": {
        "title": "Rupnow, Evaluation of Ternary Cementitious Combinations, FHWA/LA.11/486, 2012",
        "url": "https://www3.ltrc.lsu.edu/pdf/2012/fr_486.pdf",
        "sha256": "72ae87354ec6cfffb92e73967e5fbfac85a41586af68bc00f6d9e27369b0aa31"},
    "nist-2013": {
        "title": "Bentz, Ferraris and Snyder, Best Practices Guide for High-Volume Fly Ash Concretes, NIST TN 1812, "
                 "2013",
        "url": "https://nvlpubs.nist.gov/nistpubs/TechnicalNotes/NIST.TN.1812.pdf",
        "sha256": "afd63fd5dce78b4a976cd5d32015eea508830e36abbbe574aecae479a37ac4c9"},
    "wisconsin-2015": {
        "title": "Sobolev and others, Laboratory Study of Optimized Concrete Pavement Mixtures, WisDOT 0092-13-04, "
                 "2015",
        "url": "https://wisconsindot.gov/documents2/research/13-04-final-report.pdf",
        "sha256": "d9bd50ebf99d305e71c57d6ef8fefce8e04c11718188e259d931aebd794617ba"},
}
CAPTURED_US = 1_798_193_803_000_000  # 2026-12-25T10:16:43Z, the last look at a publisher's page
WAYS = ("rule", "aci", "water_ratio", "none")
BLEND = 0.10  # the least slag and ash together in a blend that counts
MOST_ASH = 0.35  # in the swaps from cement alone that are judged; one lies beyond, and the command refuses so much
# Names that tell of two kinds of mixes in one study: seven cements, or 50 and 100% of recycled stone.
KINDS = re.compile(r"PLC\d|(?:A-)?(?:50|100)-(?=(?:50|75)-\d)")

# The questions whose answers stand in fixtures/twin/mix_answers.json; tests/mix_change.rs asks the program the same.
ASKED = [
    {"cement": "564", "water": "254", "psi": "5200", "new-cement": "423", "new-ash": "141", "ash-class": "F"},
    {"cement": "564", "water": "254", "psi": "5200", "new-cement": "423", "new-ash": "141", "ash-class": "F",
     "need-psi": "4500"},
    {"cement": "350", "slag": "150", "water": "210", "psi": "6480", "new-cement": "250", "new-slag": "250"},
    {"cement": "300", "slag": "150", "ash": "50", "ash-class": "F", "water": "200", "psi": "6500", "new-water": "225",
     "need-psi": "5000"},
    {"cement": "611", "water": "275", "psi": "5630", "need-psi": "4700"},
    {"cement": "611", "water": "275", "psi": "5630", "new-water": "300"},
    {"cement": "420", "ash": "105", "ash-class": "F", "water": "231", "psi": "4890", "new-cement": "315",
     "new-slag": "105"},
    {"cement": "390", "slag": "210", "ash": "0", "water": "240", "psi": "7010", "new-cement": "240", "new-slag": "240",
     "new-ash": "120", "ash-class": "F", "need-psi": "9000"},
    {"cement": "800", "water": "264", "psi": "9400", "new-cement": "705", "need-psi": "8000"},
    {"cement": "423", "ash": "141", "ash-class": "F", "water": "240", "psi": "4310", "new-cement": "564",
     "new-ash": "0"},
    {"cement": "564", "water": "254", "psi": "5200", "new-cement": "464", "new-ash": "100", "ash-class": "F",
     "need-psi": "3500"},
]


# ---- the measurements ------------------------------------------------------------------------------------------------


def mix(study, cement, slag, ash, water, psi, **more):
    """One mix; its amounts are all in the same unit. Mixes of a study with the same `level` have the same materials."""
    return {"study": study, "level": "", "cement": cement, "slag": slag, "ash": ash, "water": water, "psi": psi, **more}


def alike(a, b, off=1.0):
    """Whether two mixes have the same four amounts, within so many kg/m3."""
    return all(abs(a[key] - b[key]) <= off for key in PARTS)


def total(m):
    return m["cement"] + m["slag"] + m["ash"]


def yeh():
    """Yeh's tests at 28 days, each once. The amounts are in kg/m3."""
    rows = next(iter(books.xls.sheets((FOLDER / "yeh.xls").read_bytes()).values()))
    if not rows[0][0].startswith("Cement") or not rows[0][8].startswith("Concrete compressive strength"):
        raise Refusal("yeh.xls does not have the columns it had")
    tests = dict.fromkeys(tuple(map(float, row[:9])) for row in rows[1:] if any(row))
    return [mix("yeh", c, s, f, w, mpa * PSI, series=(plasticizer, coarse))
            for c, s, f, w, plasticizer, coarse, _, age, mpa in tests if age == 28]


def covered(m, least=BLEND):
    """Yeh's tests have nothing beyond these amounts. For blends with less slag and ash the rule is no help."""
    b = total(m)
    return (m["slag"] + m["ash"] >= least * b and 200 <= b <= 640 and 0.235 <= m["water"] / b <= 0.9
            and m["cement"] >= 102 and m["slag"] <= 0.613 * b
            and m["ash"] <= 0.552 * b and m["slag"] + m["ash"] <= 0.736 * b)


def studies(known, least=BLEND):
    """The mixes of the collected studies that count, by study, and how many were left out why. Only the first row of a
    study names it."""
    rows = next(iter(books.mis.sheets((FOLDER / "studies.xlsx").read_bytes()).values()))
    listed, name = defaultdict(list), None
    out = dict.fromkeys(("water_unknown", "yehs", "class_c", "other_materials", "copies"), 0)
    for row in rows[1:]:
        if len(row) > 10 and row[10].strip():
            name = row[10].strip()
        cement, water, coarse, _, ash, fume, slag, _, mpa = (float(cell) if cell else 0.0 for cell in row[1:10])
        kind = KINDS.match(row[0])
        m = mix(name, cement, slag, ash, water, mpa * PSI, level=kind.group() if kind else "")
        listed[name].append((row[0], m, fume, coarse))
    kept = {}
    for name, group in listed.items():
        some = []
        for label, m, fume, coarse in group:
            if fume or not coarse or not covered(m, least):
                continue
            if any(alike(m, k) for k in known):
                out["yehs"] += 1
            elif "FAC" in label:
                out["class_c"] += 1
            elif m not in some:
                some.append(m)
        twins = any(a["level"] == b["level"] and alike(a, b, 0.01) for n, a in enumerate(some) for b in some[n + 1:])
        copied = max((sum(any(alike(m, k) and abs(m["psi"] / k["psi"] - 1) < 0.03 for k in other) for m in some)
                      for other in kept.values()), default=0)
        if not some:
            continue
        if water_by_cement([(m, fume) for _, m, fume, _ in group]):
            out["water_unknown"] += len(some)
        elif twins:
            out["other_materials"] += len(some)  # the same amounts and another strength: something else was changed
        elif 2 * copied >= len(some):
            out["copies"] += len(some)
        else:
            kept[name] = some
    return kept, out


def water_by_cement(group):
    """Whether the water is the same multiple of the cement in all mixes of a study, although blends of quite different
    shares are among them. Then somebody multiplied the water ratio by the cement alone, and the water is not known."""
    if min(m["cement"] for m, _ in group) <= 0:
        return False
    ratio = [m["water"] / m["cement"] for m, _ in group]
    cement = [m["cement"] for m, _ in group]
    share = [1 - m["cement"] / (total(m) + fume) for m, fume in group]
    return (max(ratio) <= 1.005 * min(ratio) and max(cement) > 1.02 * min(cement)
            and max(share) - min(share) >= 0.1 - 1e-9)


def boxcrete():
    """The concretes of BOxCrete's third set that were cured at 22 °C, by mix: strength at 28 days, and `early`."""
    found = {}
    with open(FOLDER / "boxcrete.csv", encoding="utf-8", newline="") as f:
        for row in csv.DictReader(f):
            if row["Material Source"] == "2" and float(row["Temp (C)"]) == 22 and row["Strength (Mean)"]:
                amounts = [float(row[f"{key} (kg/m3)"] or 0) for key in ("Cement", "Slag", "Fly Ash", "Water")]
                m = found.setdefault(row["Mix Name"], mix("boxcrete", *amounts, None, name=row["Mix Name"], early={}))
                psi, day = float(row["Strength (Mean)"]), int(float(row["Time"]))
                if day == 28:
                    m["psi"] = psi
                else:
                    m["early"][day] = psi
    return [m for m in found.values() if m["psi"] and covered(m)]


def reports():
    """The mixes of the US reports, as they printed them."""
    found = []
    with open(FOLDER / "us_reports.csv", encoding="utf-8", newline="") as f:
        for row in csv.DictReader(f):
            cement, slag, ash = (float(row[key]) for key in PARTS[:3])
            water = float(row["water"] or 0) or float(row["water_ratio"]) * (cement + slag + ash)
            tests = [float(test) for test in row["strength_28d"].split()]
            psi = sum(tests) / len(tests) * (PSI if row["strength_in"] == "MPa" else 1)
            yard = YARD if row["mass_in"] == "kg" else 1
            air = [float(test) for test in row["air_percent"].split()]
            found.append(mix(row["report"], cement, slag, ash, water, psi, name=row["mix"], yard=yard,
                             air=sum(air) / len(air) if air else None, materials=row["materials"],
                             batch=(row["report"], row["materials"], row["admixture"],
                                                                round(total(mix("", cement, slag, ash, 0, 0)), -1)
                                                                if row["report"] == "wisconsin-2015" else 0)))
    return found


# ---- the rule and its rivals -----------------------------------------------------------------------------------------


def worth(m, slag, ash):
    """Water over what counts as cement; the weights are in percent."""
    return m["water"] * 100 / (m["cement"] * 100 + slag * m["slag"] + ash * m["ash"])


def fit(groups, weighted=True):
    """(water in hundredths, slag and ash in percent) that miss least, with a level of its own for each study, and for
    each kind of cement in it where that was changed."""
    rows = []
    for group in groups:
        levels = defaultdict(list)
        for m in group:
            levels[m["level"]].append((m, math.log(m["psi"])))
        rows += [(1 / math.sqrt(len(group)), some) for some in levels.values() if len(some) > 1]

    def off(slag, ash):
        xx = xy = yy = 0.0
        for weight, group in rows:
            n, a, b, aa, ab, bb = len(group), 0.0, 0.0, 0.0, 0.0, 0.0
            for m, y in group:
                x = -worth(m, slag, ash)
                a, b, aa, ab, bb = a + x, b + y, aa + x * x, ab + x * y, bb + y * y
            xx, xy, yy = xx + weight * (aa - a * a / n), xy + weight * (ab - a * b / n), yy + weight * (bb - b * b / n)
        return yy - xy * xy / xx, xy / xx

    if not weighted:
        return round(100 * off(100, 100)[1]), 100, 100
    seen, at = {}, (80, 30)
    while True:
        near = [(at[0] + i, at[1] + j) for i in (-1, 0, 1) for j in (-1, 0, 1)]
        for pair in near:
            if pair not in seen:
                seen[pair] = off(*pair)
        best = min(near, key=lambda pair: (seen[pair][0], pair != at, pair))
        if best == at:
            return round(100 * seen[at][1]), *at
        at = best


def aci(ratio):
    """ln(psi) by ACI's table, straight between its rows and beyond them."""
    points = [(float(r), math.log(psi)) for r, psi in ACI]
    n = next((n for n, (r, _) in enumerate(points[1:-1]) if ratio < r), len(points) - 2)
    (r0, y0), (r1, y1) = points[n:n + 2]
    return y0 + (y1 - y0) * (ratio - r0) / (r1 - r0)


def told(way, m, rule, alone):
    """ln(strength) by one way, up to a level that is the same for all mixes of the same materials."""
    if way == "none":
        return 0.0
    if way == "aci":
        return aci(m["water"] / total(m))
    water, slag, ash = rule if way == "rule" else alone
    return -water / 100 * worth(m, slag, ash)


def shares(m):
    b = total(m)
    return m["water"] / b, m["slag"] / b, m["ash"] / b


def question(old, new, rule, alone):
    """One mix was tested: what each way says of the other, against what was measured. All as logarithms."""
    true = math.log(new["psi"] / old["psi"])
    kinds = {(bool(m["slag"]), bool(m["ash"])) for m in (old, new)}
    return {"study": old["study"], "true": true, "traded": kinds == {(True, False), (False, True)},
            "by": [abs(a - b) for a, b in zip(shares(old), shares(new))],
            **{way: told(way, new, rule, alone) - told(way, old, rule, alone) - true for way in WAYS}}


def questions(group, rule, alone):
    return [question(old, new, rule, alone) for old in group for new in group
            if old is not new and old["level"] == new["level"]]


def weights(asked):
    """Every study counts the same."""
    many = defaultdict(int)
    for q in asked:
        many[q["study"]] += 1
    return [1 / many[q["study"]] / len(many) for q in asked]


def left_out(known, by_study):
    """Every question inside a study, answered with numbers that were fitted without it, and without any other study
    that has four of its recipes or more."""
    out = []
    for _, group in sorted(by_study.items()):
        if len(group) > 1:
            rest = [known, *(g for g in by_study.values()
                             if g is not group and sum(any(alike(m, k) for k in g) for m in group) < 4)]
            out += questions(group, fit(rest), fit(rest, False))
    return out


CHANGES = {
    "water_only": lambda q: q["by"][0] > 0.02 and max(q["by"][1:]) < 0.02,
    "ash_share": lambda q: q["by"][2] >= 0.10 and q["by"][1] < 0.02,
    "slag_share": lambda q: q["by"][1] >= 0.15 and q["by"][2] < 0.02,
    "slag_for_ash": lambda q: q["traded"],
    "large": lambda q: abs(q["rule"] + q["true"]) >= 0.4,
}


def half_width(q, wide, way="rule"):
    """The larger of a number and a part of the change that is told, both in hundredths."""
    return max(wide[0], wide[1] * abs(q[way] + q["true"])) / 100 + 1e-9


def inside(asked, wide, way="rule"):
    """The part of the questions that ended within the half width: one by one, or with every study counted the same,
    whichever is less."""
    hit = [abs(q[way]) <= half_width(q, wide, way) for q in asked]
    return min(sum(hit) / len(asked), sum(w for w, h in zip(weights(asked), hit) if h))


def narrowest(sets, part=0.8, base=None):
    """The smallest hundredth that holds so many of the questions in every set; a set is (questions, way). With `base`
    that is the part of the told change, else the number."""
    return next(n for n in range(200) if all(
        inside(asked, (n, 0) if base is None else (base, n), way) >= part - 1e-9 for asked, way in sets))


def kinds(asked, least=1):
    """All questions, and those in which mainly one thing changes, if there are enough of them."""
    some = {"all": asked, **{name: [q for q in asked if keep(q)] for name, keep in CHANGES.items()}}
    return {name: found for name, found in some.items() if len(found) >= 2 * least}


# ---- the checks ------------------------------------------------------------------------------------------------------


def decimal(value, places=1):
    text = f"{value:.{places}f}"
    return text[1:] if text.startswith("-") and not text.strip("-0.") else text


def judged(asked, wide, both=True, way="rule"):
    """How far off each way is, and how many answers lay in the range of the way that the command takes; `both` counts a
    pair asked both ways once. Pairs asked one way also have a `mean`: above 0 where the answer is too strong. `weaker`
    has the questions where the answer was 5% weaker or more: the mean miss, and how many percent of the new mixes were
    weaker than the low end and stronger than the high end."""
    of = weights(asked)
    mean = lambda values: sum(w * v for w, v in zip(of, values))  # noqa: E731
    fell = [q for q in asked if q[way] + q["true"] <= math.log(0.95)]
    some = weights(fell)
    share = lambda sign: decimal(100 * sum(  # noqa: E731
        w for w, q in zip(some, fell) if sign * q[way] > half_width(q, wide, way)), 0)
    return {"pairs": str(len(asked) // 2 if both else len(asked)), "of": str(len({q["study"] for q in asked})),
            **({} if both else {"mean": decimal(100 * mean([q[way] for q in asked]))}),
            **{name: decimal(100 * math.sqrt(mean([q[name]**2 for q in asked]))) for name in WAYS},
            "in_range": decimal(100 * mean([abs(q[way]) <= half_width(q, wide, way) for q in asked]), 0),
            "weaker": {"pairs": str(len(fell)), "mean": decimal(100 * sum(w * q[way] for w, q in zip(some, fell))),
                       "below": share(1), "above": share(-1)}}


def from_cement(mixes, rule, alone):
    """Each blend of the reports, asked from the mix of cement alone of the same batch: (kind, cement mix, blend,
    question)."""
    out = []
    for new in mixes:
        if new["slag"] or new["ash"]:
            [old] = [m for m in mixes if m["batch"] == new["batch"] and not m["slag"] and not m["ash"]]
            kind = "ash" if not new["slag"] else "slag" if not new["ash"] else "both"
            out.append((kind, old, new, question(old, new, rule, alone)))
    return out


def like(old, new):
    """Whether a swap changed nothing else to speak of: the pounds, the water ratio and the air."""
    return (abs(total(new) / total(old) - 1) <= 0.02 and abs(shares(new)[0] - shares(old)[0]) <= 0.0101
            and None not in (old["air"], new["air"]) and abs(new["air"] - old["air"]) <= 1.5)


def cement_alone(known, us, rule, alone):
    """Questions between two mixes of cement alone: Wisconsin's with the same cement and stone, and Yeh's with as much
    superplasticizer and coarse aggregate, where the water ratio has to differ. The third is Yeh's mixes in them."""
    groups = defaultdict(list)
    for m in us:
        if m["study"] == "wisconsin-2015" and not m["slag"] and not m["ash"]:
            groups[m["materials"]].append({**m, "study": m["materials"]})
    for m in known:
        if not m["slag"] and not m["ash"]:
            groups[f"yeh {m['series']}"].append({**m, "study": f"yeh {m['series']}"})
    pairs = [(a, b) for group in groups.values() for a in group for b in group
             if a is not b and (not a["study"].startswith("yeh") or abs(shares(a)[0] - shares(b)[0]) > 0.001)]
    asked = [question(a, b, rule, alone) for a, b in pairs]
    yehs = {id(a): a for a, _ in pairs if a["study"].startswith("yeh")}
    return ([q for q in asked if not q["study"].startswith("yeh")],
            [q for q in asked if q["study"].startswith("yeh")], list(yehs.values()))


def recipe(known, by_study, rule):
    """How far off a strength is that is told from the recipe alone, by the rule at the level of Yeh's tests."""
    level = sum(math.log(m["psi"]) - told("rule", m, rule, rule) for m in known) / len(known)
    out = {}
    for way, base in (("rule", level), ("aci", 0.0)):
        misses = [[told(way, m, rule, rule) + base - math.log(m["psi"]) for m in group] for group in by_study.values()]
        out[way] = decimal(100 * math.sqrt(sum(sum(e * e for e in g) / len(g) for g in misses) / len(misses)))
        if way == "rule":
            many, n = sum(map(len, misses)), len(misses)
            means = [sum(g) / len(g) for g in misses]
            grand = sum(map(sum, misses)) / many
            inside = sum((e - mean)**2 for g, mean in zip(misses, means) for e in g) / (many - n)
            across = sum(len(g) * (mean - grand)**2 for g, mean in zip(misses, means)) / (n - 1)
            each = (many - sum(len(g)**2 for g in misses) / many) / (n - 1)
            out["between"] = decimal(100 * math.sqrt(max(0.0, (across - inside) / each)))
            out["within"] = decimal(100 * math.sqrt(inside))
    return out


def direction(asked):
    """Percent of the questions with a told change of a tenth or more that went the way it was told."""
    clear = [q for q in asked if abs(q["rule"] + q["true"]) >= math.log(1.1)]
    right = [(q["rule"] + q["true"]) * q["true"] > 0 for q in clear]
    return decimal(100 * sum(w * r for w, r in zip(weights(clear), right)), 0)


def by_change(judges, wide):
    """The misses in percent for the questions in which mainly one thing changes."""
    out = []
    for change in CHANGES:
        for judge, asked in judges.items():
            some = kinds(asked)[change]
            of = weights(some)
            hit = sum(w for w, q in zip(of, some) if abs(q["rule"]) <= half_width(q, wide))
            out.append({"change": change, "judge": judge, "pairs": str(len(some) // 2),
                        "of": str(len({q["study"] for q in some})),
                        **{way: decimal(100 * math.sqrt(sum(w * q[way]**2 for w, q in zip(of, some))))
                           for way in ("rule", "aci", "none")},
                        "in_range": decimal(100 * hit, 0)})
    return out


def early(mixes):
    """The part of the strength at 28 days that the mixes with slag had before, by the share of cement: least, middle,
    most."""
    out, mixes = [], [m for m in mixes if m["slag"]]
    for low, high in ((35, 50), (50, 65), (65, 90)):
        some = [m for m in mixes if low <= 100 * m["cement"] / total(m) < high]
        row = {"cement_percent": [str(low), str(high)], "mixes": str(len(some))}
        for day in (3, 5, 14):
            parts = sorted(100 * m["early"][day] / m["psi"] for m in some if day in m["early"])
            row[f"day_{day}"] = [decimal(parts[n], 0) for n in (0, len(parts) // 2, -1)]
        out.append(row)
    return out


def tested(blends, plain, swaps, asked, asked_plain):
    """The least and the most of each input, rounded outward; blends and cement alone are (mix, pounds in its unit)."""
    ratio, of_all = lambda m, _: shares(m)[0], lambda key: lambda m, _: 100 * m[key] / total(m)
    pounds = lambda m, yard: total(m) * yard  # noqa: E731
    out = []
    for name, mixes, fine, of in (
            ("cementitious_lb", blends, 0.1, pounds), ("water_ratio", blends, 100, ratio),
            ("slag_percent", blends, 1, of_all("slag")), ("ash_percent", blends, 1, of_all("ash")),
            ("cement_percent", blends, 1, of_all("cement")), ("cement_alone_lb", plain, 0.1, pounds),
            ("cement_alone_water_ratio", plain, 100, ratio)):
        found = [round(of(m, yard) * fine, 6) for m, yard in mixes]
        places = 2 if fine == 100 else 0
        out.append({"input": name, "least": decimal(math.floor(min(found)) / fine, places),
                    "most": decimal(math.ceil(max(found)) / fine, places)})
    share = defaultdict(float)  # the most ash that each report put in place of cement alone
    for kind, _, new, _ in swaps:
        if kind == "ash":
            share[new["study"]] = max(share[new["study"]], 100 * shares(new)[2])
    out.append({"input": "ash_percent_from_cement_alone", "least": "0",
                "most": str(math.ceil(round(sorted(share.values())[-2], 6)))})
    for name, some in (("water_ratio_change", asked), ("cement_alone_water_ratio_change", asked_plain)):
        out.append({"input": name, "least": "0.00",
                    "most": decimal(math.floor(round(100 * max(q["by"][0] for q in some), 6)) / 100, 2)})
    return out


def percent(change):
    text = decimal(100 * (math.exp(change) - 1))
    return text if text.startswith("-") else f"+{text}"


def build():
    known = yeh()
    by_study, dropped = studies(known)
    box, us = boxcrete(), reports()
    groups = [known, *by_study.values()]
    rule, alone = fit(groups), fit(groups, False)
    left, asked_box = left_out(known, by_study), questions(box, rule, alone)
    swaps = from_cement(us, rule, alone)
    ash = [q for kind, _, new, q in swaps if kind == "ash" and shares(new)[2] <= MOST_ASH]
    slag = [(old, new, q) for kind, old, new, q in swaps if kind == "slag"]
    alike_slag = [q["true"] for old, new, q in slag if like(old, new)]
    wisconsin, own, yehs = cement_alone(known, us, rule, alone)
    sets = [{name: (some, "rule") for name, some in found.items()} for found in (kinds(left), kinds(asked_box, 20))]
    large = [found.pop("large") for found in sets]
    small = [narrowest(found.values(), part) for found, part in zip(sets, (0.8, 0.7))]
    grows = [narrowest([some], part, max(small)) for some, part in zip(large, (0.8, 0.7))]
    blends = max(small), max(grows)
    plain = narrowest([(ash, "rule"), (wisconsin, "aci")]), max(grows)
    checks = {
        "fitted_on": {"yeh": str(len(known)), "mixes": str(sum(map(len, by_study.values()))),
                      "studies": str(len(by_study)), "left_out": {key: str(n) for key, n in dropped.items()},
                      "water_ratio_alone": decimal(alone[0] / 100, 2),
                      **{name: dict(zip(("water", "slag_percent", "ash_percent"),
                                        (decimal(found[0] / 100, 2), str(found[1]), str(found[2]))))
                         for name, found in (("yeh_alone", fit([known])), ("studies_alone", fit(by_study.values())))},
                      **{name: dict(zip(("blends", "of_change"), (decimal(n / 100, 2) for n in found)))
                         for name, found in zip(("range_by_studies", "range_by_boxcrete"), zip(small, grows))}},
        "studies": {**judged(left, blends), "direction": direction(left)},
        "boxcrete": {**judged(asked_box, blends), "mixes": str(len(box)), "direction": direction(asked_box)},
        "by_change": by_change({"studies": left, "boxcrete": asked_box}, blends),
        "cement_to_ash": judged(ash, plain, False),
        "cement_to_slag": {**judged([q for _, _, q in slag], plain, False), "alike": str(len(alike_slag)),
                           "least_percent": percent(min(alike_slag)), "most_percent": percent(max(alike_slag))},
        "cement_to_both": judged([q for kind, _, _, q in swaps if kind == "both"], plain, False),
        "cement_alone": judged(wisconsin, plain, way="aci"),
        "cement_alone_yeh": judged(own, plain, way="aci"),
        "recipe_alone": recipe(known, by_study, fit([known])),
    }
    every = [(m, YARD) for group in by_study.values() for m in group] + [(m, YARD) for m in box]
    every += [(m, m["yard"]) for m in us if m["slag"] or m["ash"]]
    unmixed = [(m, m["yard"]) for m in us if not m["slag"] and not m["ash"]] + [(m, YARD) for m in yehs]
    pounds = lambda m, yard: {f"{key}_lb": decimal(m[key] * yard, 0) for key in PARTS}  # noqa: E731
    return {
        "schema": "mix-change/1", "last_evidence_us": str(CAPTURED_US), "credit": CREDIT,
        "sources": {name: {**row, "sha256": digest(row["file"])} for name, row in SOURCES.items()},
        "reports": REPORTS,
        "rule": {"water": decimal(rule[0] / 100, 2), "slag_percent": str(rule[1]), "ash_percent": str(rule[2])},
        "width": {"blends": decimal(blends[0] / 100, 2), "cement_alone": decimal(plain[0] / 100, 2),
                  "of_change": decimal(blends[1] / 100, 2)},
        "aci": [{"water_ratio": ratio, "psi": str(psi), "ln": f"{math.log(psi):.9f}"} for ratio, psi in ACI],
        "tested": tested(every, unmixed, swaps, left + asked_box, wisconsin + own),
        "early": early(box), "checks": checks,
        "swaps": [{"report": m["study"], "mix": m["name"], "materials": m["materials"],
                   "slag_percent": decimal(100 * m["slag"] / total(m), 0),
                   "ash_percent": decimal(100 * m["ash"] / total(m), 0),
                   "cementitious_change_percent": percent(math.log(total(m) / total(old))),
                   "water_ratio_before": decimal(shares(old)[0], 2), "water_ratio": decimal(shares(m)[0], 2),
                   "air_points": None if None in (m["air"], old["air"]) else f"{m['air'] - old['air']:+.1f}",
                   "alike": like(old, m),
                   "measured_percent": percent(q["true"]), "told_percent": percent(q["true"] + q["rule"])}
                  for _, old, m, q in swaps],
        "mixes": [{"mix": m["name"], **pounds(m, YARD), "psi": decimal(m["psi"], 0),
                   **{f"day_{day}_psi": decimal(m["early"][day], 0) for day in (3, 5, 14)}} for m in box],
    }


def digest(name):
    return hashlib.sha256((FOLDER / name).read_bytes()).hexdigest()


# ---- the answers, in whole numbers as in the program -----------------------------------------------------------------


def half_up(n, d):
    return (2 * n + d) // (2 * d)


def scaled(text, unit):
    """A decimal of the table as a whole number of 1/unit."""
    before, _, after = text.partition(".")
    return int(before + after) * unit // 10**len(after)


class Rule:
    """The numbers of the table, and what they say about one change. Logarithms and ratios are in billionths."""

    def __init__(self, table):
        self.water = scaled(table["rule"]["water"], 100)
        self.slag, self.ash = int(table["rule"]["slag_percent"]), int(table["rule"]["ash_percent"])
        self.wide = {key: scaled(part, 100) for key, part in table["width"].items()}
        self.aci = [(scaled(row["water_ratio"], ONE), scaled(row["ln"], ONE)) for row in table["aci"]]
        self.tested = {row["input"]: (row["least"], row["most"]) for row in table["tested"]}

    def worth(self, m):
        return 100 * m["water"] * ONE // (100 * m["cement"] + self.slag * m["slag"] + self.ash * m["ash"])

    def change(self, old, new):
        """ln of the new strength over the tested one, and how far around it eight of ten were."""
        if alone(old) and alone(new):
            ln = self.table(new) - self.table(old)
        else:
            ln = -(self.water * (self.worth(new) - self.worth(old)) // 100)
        least = self.wide["cement_alone" if alone(old) or alone(new) else "blends"]
        return ln, max(least * ONE, self.wide["of_change"] * abs(ln)) // 100

    def table(self, m):
        """ln(psi) by ACI's table."""
        at = ratio(m, "water")
        n = next((n for n, (r, _) in enumerate(self.aci[1:-1]) if at < r), len(self.aci) - 2)
        (r0, y0), (r1, y1) = self.aci[n:n + 2]
        return y0 + (y1 - y0) * (at - r0) // (r1 - r0)

    def least(self, old, new, psi, need, low):
        """The fewest whole pounds of cementitious material, with the new mix's water and shares, that reach `need`."""
        prefix = "cement_alone_" if alone(new) else ""
        few, many = (int(n) for n in self.tested["cement_alone_lb" if alone(new) else "cementitious_lb"])
        thin, thick = (scaled(end, 100) for end in self.tested[prefix + "water_ratio"])
        far = scaled(self.tested[("cement_alone_" if alone(old) and alone(new) else "") + "water_ratio_change"][1], 100)
        first = None
        for pounds in range(few, many + 1):
            # The same shares of so many pounds: everything times the old total, so that nothing is rounded.
            trial = {key: new[key] * pounds for key in ("cement", "slag", "ash")}
            trial["water"] = new["water"] * total(new)
            if not thin * total(trial) <= 100 * trial["water"] <= thick * total(trial) or moved(old, trial, far):
                continue
            first = first or pounds
            ln, half = self.change(old, trial)
            if psi * power(ln - half if low else ln) >= need * ONE:
                return {"cementitious_lb": str(pounds),
                        **{f"{key}_lb": str(half_up(trial[key], total(new))) for key in ("cement", "slag", "ash")},
                        "water_ratio": f"{half_up(100 * new['water'], pounds) / 100:.2f}",
                        "is_fewest_tried": pounds == first}
        return None


def moved(old, new, far):
    """Whether the water ratio changes by more than so many hundredths."""
    return 100 * abs(new["water"] * total(old) - old["water"] * total(new)) > far * total(old) * total(new)


def alone(m):
    return not m["slag"] and not m["ash"]


def ratio(m, key):
    return m[key] * ONE // total(m)


def tens(n):
    """Billionths of a psi to the nearest 10 psi."""
    return str(10 * half_up(n, 10 * ONE))


def tenth(n):
    """Tenths with one decimal."""
    return f"{'-' if n < 0 else ''}{abs(n) // 10}.{abs(n) % 10}"


def described(m):
    b = total(m)
    return {**{f"{key}_lb": str(m[key]) for key in PARTS}, "cementitious_lb": str(b),
            "water_ratio": f"{half_up(100 * m['water'], b) / 100:.2f}",
            "slag_percent": str(half_up(100 * m["slag"], b)), "ash_percent": str(half_up(100 * m["ash"], b))}


def answer(table, args):
    """What `fconc mix change` says; it refuses what is outside of `tested` before."""
    rule, psi = Rule(table), int(args["psi"])
    old = {key: int(args.get(key, "0")) for key in PARTS}
    new = {key: int(args.get(f"new-{key}", old[key])) for key in PARTS}
    ln, half = rule.change(old, new)
    ends = [psi * power(ln + side) for side in (-half, 0, half)]
    aci = psi * power(rule.table(new) - rule.table(old))
    share = 100 * new["cement"]
    soon = next((row for row in table["early"] if new["slag"] and int(row["cement_percent"][0])
                 * total(new) <= share < int(row["cement_percent"][1]) * total(new)), None)
    need = None
    if "need-psi" in args:
        wanted = int(args["need-psi"])
        need = {"psi": str(wanted), "expected_reaches": ends[1] >= wanted * ONE,
                "low_end_reaches": ends[0] >= wanted * ONE,
                "least_for_expected": rule.least(old, new, psi, wanted, False),
                "least_for_low_end": rule.least(old, new, psi, wanted, True)}
    return {"tested": {**described(old), "psi": str(psi)}, "new": described(new), "ash_class": args.get("ash-class"),
            "by": "aci_table" if alone(old) and alone(new) else "rule",
            "expected_psi": tens(ends[1]), "eight_of_ten_psi": [tens(ends[0]), tens(ends[2])],
            "change_percent": tenth(half_up(1000 * (ends[1] - psi * ONE), psi * ONE)),
            "aci_table_psi": tens(aci), "cement_change_lb": str(new["cement"] - old["cement"]), "early": soon,
            "need": need}


def answers(table):
    found = [{"args": [w for name, value in args.items() for w in (f"--{name}", value)], "data": answer(table, args)}
             for args in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def encode(table):
    """One line for each mix, so that a change is easy to see."""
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
    data, asked = encode(table), answers(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(asked)
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != asked:
        print(f"{TABLE} or {ANSWERS.name} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['mixes'])} mixes, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(why, file=sys.stderr)
        sys.exit(2)
