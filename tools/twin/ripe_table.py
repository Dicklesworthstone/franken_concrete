#!/usr/bin/env python3
"""Build archive/twin/ripe.json: how long concrete needs for a strength when it is not at 73 °F (plan §44.42).

    python3 -I tools/twin/ripe_table.py --check | --write

A laboratory tests cylinders at 73 °F. Outside the same concrete is colder or warmer, and gains strength slower or
faster. The rule that `fconc mix wait` is compiled with is Nurse and Saul's with a datum of 32 °F:

    a day at F °F counts as (F - 32) / 41 days in the laboratory

The days are added up, and the strength at that age is read from the laboratory's own tests of the same mix, on a
straight line against the logarithm of age between two tested ages. Never beyond the first or the last of them. Nothing
is fitted. Concrete that has 80 °F or more can end weaker than the laboratory's, so for it nothing is told above 90% of
the laboratory's strength at 28 days.

`archive/twin/ripe/tests.csv` holds 806 mean strengths typed from five documents (`sources`): each mix's curve in the
laboratory (`lab`) and the tests that were kept colder or warmer. `mean_f` is the mean temperature up to the test.
Where the document prints degree-hours, they stand in `degree_hours` (°C-hours above 0 °C), beside its equivalent hours
at 40 kJ/mol. `first_f` is where a mortar was kept before it was moved to 73 °F.

Wade prints no mean temperatures. His water tanks went between 40 and 55 °F and between 90 and 106 °F every day, but the
cylinders began warmer. For the first four ages `mean_f` was worked back from the strengths that he told with four such
rules, which gives them again to about 10 psi for each mix, and the median of his 13 concretes is taken for all. After
that the middle of the tank's cycle goes on, 47.5 or 98 °F: that is assumed, for a third of his tests. One of his cubes
is misprinted, so the mean of his table D-7 stands for it. Left out are NIST's second batch at 23 °C (3; the first is
the laboratory's curve) and the blocks of NRMCA's report, which have no curve of their own.

What was chosen on what:

- `chosen_on`: four laboratory sets (Wade; NISTIR 4819; phase I of NBSIR 81-2244; NRMCA 2008). Six rules were compared
  on them. Nobody's was good over all ages, and between a quarter and three quarters of the 28-day strength a fitted
  one was no better than the published ones. So a published one was taken: the one that rarely promises too much. Then
  the floor (40% of the 28-day strength), the ends (41 and 106 °F) and the range were set.
- `judged_on`: phase II of NBSIR 81-2244, where mortar was moved to 73 °F, and Nixon's field tests: cylinders beside a
  girder, beside and in a bridge deck cast in cold and in warm weather, and of other loads for two bridges. No rule had
  been compared with them before, though the strengths of phase II had been seen. The floor, the ends and the range were
  written down first, with what they had to hold: 20% usual error, and no more than one test in ten below the low end.
  They held it. But most of these tests were near 73 °F, so they say little about the choice among the rules.
- Afterwards a reader found that hot concrete near the laboratory's last strength was told too much. The limit of 90%
  for warm concrete was set then, on all these tests. Three repeated batches of NISTIR 4819, one test of NBSIR 81-2244,
  one of Nixon and the pullouts were added too. The rule, the floor and the range stayed.
- `in_place` is told apart: cores, which are drilled out, and pullouts, whose force is turned into a strength.

How the numbers come about:

- An error is ln(told / measured) times 100, about percent; `off` is the root of the mean square and `mean` is above 0
  where too much was told. `within` is the percent of the tests inside the range, `less_than_low_end` counts those that
  had less strength than its low end.
- All rules are asked the same tests, those that the command answers. A rule that asks for an age beyond the
  laboratory's last test gets the last strength. `no_correction` reads the strength at the plain age, `datum_14f` is
  Nurse and Saul's with the older datum, `kj_41_5` is Arrhenius's with 41.5 kJ/mol (Nixon prints it for 40).
- `by_share`: why there is a floor. The rule's errors by the share of the 28-day strength that it tells, those of warm
  concrete above its limit too. `warm_end` are only the warm tests that the limit leaves out.
- `fewer_lab_tests`: the same tests if the laboratory had tested at fewer ages, the ones nearest to those named.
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


sw = _load("swing_table", HERE / "swing_table.py")
ROOT, ONE, power = sw.ROOT, sw.ONE, sw.power

TESTS = ROOT / "archive/twin/ripe/tests.csv"
TABLE, ANSWERS = ROOT / "archive/twin/ripe.json", ROOT / "fixtures/twin/ripe_answers.json"

CAPTURED_US = 1_798_237_161_000_000  # 2026-12-25T22:19:21Z, when the last document was fetched
LAB_F, DATUM_F, OLD_DATUM_F = 73, 32, 14
FLOOR = 40  # percent of the 28-day strength
COLDEST, HOTTEST = 41, 106
HALF = "0.20"
KJ = 41.5
GAS = 8.314
COLD = 68  # below this mean temperature a test counts as cold
WARM, CEILING = 80, 90  # from this temperature on nothing is told above so many percent of the 28-day strength
RULES = ("rule", "no_correction", "datum_14f", "kj_41_5")
TIMES = (41, 45, 50, 55, 60, 65, 70, 73, 80, 90, 100, 106)
DAYS = (*range(1, 15), 21, 28, 35, 42, 56, 70, 84, 112, 140, 168, 196, 224, 252)
CREDIT = ("Strengths published by S. A. Wade and by J. M. Nixon (Auburn University), by N. J. Carino, by R. C. A. "
          "Pinto and N. J. Carino (National Bureau of Standards and NIST), and by K. H. Obla and others (NRMCA). "
          "Compared by this project, and not reviewed by them")
SOURCES = {
    "WADE": {
        "title": "Evaluation of the Maturity Method to Estimate Concrete Strength, Samuel Allen Wade, thesis, Auburn "
                 "University, 2005", "url": "https://etd.auburn.edu/handle/10415/127",
        "sha256": "34bc034cd4ec6a28f8a4ef38ecc5ac0cbfe9f3c0e24face5a94e15b9c0b3247d",
        "pdf_pages": "231-237 and 261; the told strengths on 147-207 and 327-365"},
    "NISTIR-4819": {
        "title": "Applicability of the Maturity Method to High-Performance Concrete, NISTIR 4819, 1992",
        "url": "https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nistir4819.pdf",
        "sha256": "52847c98e6d3e3f51f85bb2cd84926b9379c68ea8fa874ee6ee6c8cd2849ed22", "pdf_pages": "63-66"},
    "NBSIR-81-2244": {
        "title": "Temperature Effects on the Strength-Maturity Relation of Mortar, Nicholas J. Carino, NBSIR 81-2244, "
                 "1981", "url": "https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nbsir81-2244.pdf",
        "sha256": "f3f7295e5de9a9104ea60ee7567f826d707842a8a2231623a2b36ecd73a1f004", "pdf_pages": "92-101"},
    "NRMCA-2008": {
        "title": "New Technology-Based Approach to Advance Higher Volume Fly Ash Concrete With Acceptable Performance, "
                 "final report, 2008",
        "url": "https://www.nrmca.org/wp-content/uploads/2020/06/HVFAC_Final_Report_final.pdf",
        "sha256": "32dd4eac9ccd70e763b80a3f27862ab34b3424ddc6f9f7e31ceb0b877cc70d4d", "pdf_pages": "87-97"},
    "NIXON": {
        "title": "Evaluation of the Maturity Method to Estimate Concrete Strength in Field Applications, Jeffrey "
                 "McMillan Nixon, thesis, Auburn University, 2006",
        "url": "https://etd.auburn.edu/handle/10415/489",
        "sha256": "dd995f8132ea6234f56f03ab89a8fc4d6633a25d902c241047d48e42907d8b4c",
        "pdf_pages": "189-190, 293-298, 317-322, 343-344, 628-629"},
}

LAB = "1:1550,3:2900,7:4030,28:5500"
ASKED = [
    {"lab": LAB, "need-psi": "3000", "concrete-f": "50"},
    {"lab": LAB, "need-psi": "3000", "concrete-f": "73"},
    {"lab": LAB, "need-psi": "3000", "concrete-f": "95"},
    {"lab": LAB, "need-psi": "500", "concrete-f": "45"},
    {"lab": LAB, "need-psi": "2000", "concrete-f": "45"},
    {"lab": LAB, "need-psi": "5000", "concrete-f": "60"},
    {"lab": LAB, "need-psi": "4125", "daily-f": "70,62,55,50,46"},
    {"lab": LAB, "need-psi": "5500", "concrete-f": "41"},
    {"lab": "0.5:1030,1:2710,2.1:4060,7.1:4910,14:5690,28.1:6170", "need-psi": "4000", "daily-f": "58,52,48"},
    {"lab": "7:3100,28:4600,56:5200", "need-psi": "1500", "concrete-f": "55"},
    {"lab": "7:3100,28:4600,56:5200", "need-psi": "4140", "concrete-f": "106"},
    {"lab": "1:1550,28:5500", "need-psi": "4000", "daily-f": "90,80,70"},
    {"lab": LAB, "need-psi": "5500", "concrete-f": "65"},
    {"lab": LAB, "need-psi": "4950", "daily-f": "80,70,60"},
]


# ---- the tests -------------------------------------------------------------------------------------------------------


def tests():
    """{(document, mix): {"lab": [(days, psi)], "tests": [test]}}, in the order of the file."""
    mixes = {}
    with open(TESTS, newline="", encoding="utf-8") as file:
        for row in csv.DictReader(file):
            m = mixes.setdefault((row["document"], row["mix"]), {"lab": [], "tests": []})
            days, psi = float(row["days"]), float(row["psi"])
            if row["cured"] == "lab":
                m["lab"].append((days, psi))
                continue
            number = lambda key: float(row[key]) if row[key] else None  # noqa: B023, E731
            warm, hours = number("mean_f"), number("degree_hours")
            m["tests"].append({"cured": row["cured"], "days": days, "psi": psi,
                               "f": warm if warm is not None else 32 + 1.8 * hours / (24 * days),
                               "kj40_hours": number("kj40_hours"), "first_f": number("first_f")})
    return mixes


def kind(document, test):
    if test["cured"] == "core" or test["cured"].startswith("pullout"):
        return "in_place"
    return "judged_on" if document == "NIXON" or test["first_f"] else "chosen_on"


def speed(f):
    """How fast concrete hardens at f °F by Arrhenius's rule; 1 at 73 °F."""
    kelvin = lambda f: (f - 32) / 1.8 + 273.15  # noqa: E731
    return math.exp(-1000 * KJ / GAS * (1 / kelvin(f) - 1 / kelvin(LAB_F)))


def lab_days(rule, test):
    """How old concrete in the laboratory is that is as ripe as this test, by one of the rules."""
    days, f = test["days"], test["f"]
    if rule == "no_correction":
        return days
    if rule != "kj_41_5":
        datum = DATUM_F if rule == "rule" else OLD_DATUM_F
        return days * (f - datum) / (LAB_F - datum)
    if test["kj40_hours"]:
        return test["kj40_hours"] / 24
    if test["first_f"]:
        # First at one temperature and then at 23 °C, for as long as gives the mean.
        first = min(days, max(0.0, days * (f - 73.4) / (test["first_f"] - 73.4)))
        return first * speed(test["first_f"]) + (days - first) * speed(73.4)
    return days * speed(f)


def read(lab, days):
    """The strength on the laboratory's curve, or None outside of it."""
    if not lab[0][0] <= days <= lab[-1][0]:
        return None
    for (a, low), (b, high) in zip(lab, lab[1:]):
        if days <= b:
            return low + (high - low) * math.log(days / a) / math.log(b / a)


def at_28(lab):
    return read(lab, min(28, lab[-1][0]))


def thinned(lab, ages):
    """The tests of the laboratory whose ages are nearest to these."""
    return sorted({min(lab, key=lambda test: abs(math.log(test[0] / age))) for age in ages})


def asked(mixes, floor=FLOOR, ceiling=CEILING):
    """Every test that the command would answer: what each rule tells, over what was measured, as a logarithm."""
    out = []
    for (document, mix), m in mixes.items():
        lab = m["lab"]
        for test in m["tests"]:
            told = read(lab, lab_days("rule", test))
            if told is None or 100 * told < floor * at_28(lab) or not COLDEST <= test["f"] <= HOTTEST:
                continue
            if test["f"] >= WARM and 100 * told > ceiling * at_28(lab):
                continue
            row = {"document": document, "mix": mix, "kind": kind(document, test), "f": test["f"], "test": test,
                   "share": 100 * told / at_28(lab)}
            for rule in RULES:
                days = min(max(lab_days(rule, test), lab[0][0]), lab[-1][0])
                row[rule] = math.log(read(lab, days) / test["psi"])
            out.append(row)
    return out


# ---- the checks ------------------------------------------------------------------------------------------------------


def decimal(value, places=1):
    text = f"{value:.{places}f}"
    return text[1:] if text.startswith("-") and not text.strip("-0.") else text


def off(errors):
    """The usual miss of some answers and their mean, both about percent."""
    return {"tests": str(len(errors)), "off": decimal(100 * math.sqrt(sum(e * e for e in errors) / len(errors))),
            "mean": decimal(100 * sum(errors) / len(errors))}


def judged(errors):
    """That, and what the range held."""
    half = float(HALF)
    return {**off(errors), "within": decimal(100 * sum(abs(e) <= half for e in errors) / len(errors), 0),
            "less_than_low_end": str(sum(e > half for e in errors))}


def by_rule(rows):
    out = []
    for name in ("chosen_on", "judged_on"):
        for side in ("cold", "warm"):
            some = [r for r in rows if r["kind"] == name and (r["f"] < COLD) == (side == "cold")]
            out += [{"tests_of": name, "side": side, "rule": rule, **judged([r[rule] for r in some])}
                    for rule in RULES]
    return out


def fewer(mixes, rows):
    out = []
    for ages in ((1, 3, 7, 28), (3, 7, 28), (1, 28), (7, 28)):
        errors = {"chosen_on": [], "judged_on": []}
        for r in rows:
            if r["kind"] in errors:
                told = read(thinned(mixes[r["document"], r["mix"]]["lab"], ages), lab_days("rule", r["test"]))
                if told is not None:
                    errors[r["kind"]].append(math.log(told / r["test"]["psi"]))
        out += [{"lab_days": [str(age) for age in ages], "tests_of": name, **judged(some)}
                for name, some in errors.items()]
    return out


def warm_end(mixes):
    """Warm tests that are not answered, because more than the limit would be told, or the laboratory's last test was
    younger: against the strength that the rule gives, at most that of the last test."""
    errors, less = [], 0
    for (document, mix), m in mixes.items():
        lab = m["lab"]
        for test in m["tests"]:
            told = read(lab, min(lab_days("rule", test), lab[-1][0]))
            if (told and WARM <= test["f"] <= HOTTEST and kind(document, test) != "in_place"
                    and 100 * told > CEILING * at_28(lab)):
                errors.append(math.log(told / test["psi"]))
                less += test["psi"] < at_28(lab) * CEILING / 100
    return {**judged(errors), "less_than_the_limit": str(less)}


def in_place(rows):
    some = {}
    for r in rows:
        if r["kind"] == "in_place":
            some.setdefault((r["mix"], r["test"]["cured"]), []).append(r["rule"])
    return [{"mix": mix, "way": way, **off(errors), "less_than_low_end": str(sum(e > float(HALF) for e in errors))}
            for (mix, way), errors in some.items()]


def shares(mixes):
    rows = [r for r in asked(mixes, 0, 200) if r["kind"] != "in_place"]
    ends = (0, 25, FLOOR, 60, 80, math.floor(max(r["share"] for r in rows)) + 1)
    return [{"told_percent_of_28_days": [str(low), str(high)],
             **judged([r["rule"] for r in rows if low <= r["share"] < high])} for low, high in zip(ends, ends[1:])]


def listed(mixes, rows):
    out = []
    for (document, mix), m in mixes.items():
        some = [r for r in rows if (r["document"], r["mix"]) == (document, mix) and r["kind"] != "in_place"]
        if not some:
            continue  # only tested hotter than the command answers
        cold = [r["rule"] for r in some if r["f"] < COLD]
        out.append({"document": document, "mix": mix, "lab_tests": str(len(m["lab"])),
                    "psi_28_days": str(10 * round(at_28(m["lab"]) / 10)), "tests": str(len(some)),
                    "coldest_f": decimal(min(r["f"] for r in some), 0),
                    "warmest_f": decimal(max(r["f"] for r in some), 0),
                    "off": off([r["rule"] for r in some])["off"], "cold": off(cold) if cold else None})
    return out


def build():
    mixes = tests()
    rows = asked(mixes)
    answered = [r for r in rows if r["kind"] != "in_place"]
    labs = [mixes[key]["lab"] for key in dict.fromkeys((r["document"], r["mix"]) for r in answered)]
    strengths, ages = [at_28(lab) for lab in labs], [day for lab in labs for day, _ in lab]
    new = [r for r in rows if r["kind"] == "judged_on"]
    return {
        "schema": "mix-wait/1", "last_evidence_us": str(CAPTURED_US), "credit": CREDIT, "sources": SOURCES,
        "rule": {"datum_f": str(DATUM_F), "lab_f": str(LAB_F), "floor_percent": str(FLOOR), "half_width": HALF,
                 "warm_f": str(WARM), "warm_ceiling_percent": str(CEILING)},
        "tested": [
            {"input": "concrete_f", "least": str(COLDEST), "most": str(HOTTEST)},
            {"input": "lab_days", "least": decimal(math.floor(10 * min(ages)) / 10), "most": str(round(max(ages)))},
            {"input": "lab_age_over_age_before", "least": "1", "most": "28"},
            {"input": "lab_psi_28_days", "least": str(math.floor(min(strengths) / 100) * 100),
             "most": str(math.ceil(max(strengths) / 100) * 100)},
        ],
        "times_as_long": [
            {"concrete_f": str(f), "rule": decimal((LAB_F - DATUM_F) / (f - DATUM_F), 2),
             "datum_14f": decimal((LAB_F - OLD_DATUM_F) / (f - OLD_DATUM_F), 2),
             "kj_41_5": decimal(1 / speed(f), 2)} for f in TIMES],
        "speeds": [str(round(1_000_000 * speed(f))) for f in range(COLDEST, HOTTEST + 1)],
        "checks": {
            "tests": str(len(answered)), "less_than_low_end": str(sum(r["rule"] > float(HALF) for r in answered)),
            "judged_on": {rule: judged([r[rule] for r in new]) for rule in RULES},
            "by_rule": by_rule(rows), "by_share": shares(mixes), "warm_end": warm_end(mixes),
            "fewer_lab_tests": fewer(mixes, rows), "in_place": in_place(rows),
        },
        "mixes": listed(mixes, rows),
    }


# ---- the answers, in whole numbers as in the program -----------------------------------------------------------------


LN2 = 693_147_181


def ln(n, d):
    """The logarithm of n/d, in billionths; n is no less than d."""
    twos = 0
    while n >= 2 * d:
        d, twos = 2 * d, twos + 1
    y = (n - d) * ONE // (n + d)
    square, term, total = y * y // ONE, y, 0
    for odd in range(1, 22, 2):
        total += term // odd
        term = term * square // ONE
    return 2 * total + twos * LN2


def half_up(n, d):
    return (2 * n + d) // (2 * d)


def tens(n):
    """Billionths of a psi to the nearest 10 psi."""
    return str(10 * half_up(n, 10 * ONE))


class Curve:
    """The laboratory's strengths. Ages are in hundredths of an hour at 73 °F, times what an hour there counts."""

    def __init__(self, lab, hour):
        self.points = [(24 * hour * days, psi) for days, psi in lab]
        self.at_28 = self.read(24 * hour * 2800)

    def read(self, ripe):
        """The strength in billionths of a psi, or None outside of the tests."""
        if not self.points[0][0] <= ripe <= self.points[-1][0]:
            return None
        for (a, low), (b, high) in zip(self.points, self.points[1:]):
            if ripe <= b:
                return low * ONE + (high - low) * (ln(ripe, a) * ONE // ln(b, a))


def lab_tests(text):
    """Pairs of hundredths of a day and psi."""
    out = []
    for pair in text.split(","):
        days, psi = pair.split(":")
        whole, _, part = days.partition(".")
        out.append((100 * int(whole) + int(part.ljust(2, "0") or 0), int(psi)))
    return out


def age(hours, at_most):
    return {"hours": str(hours), "days": f"{-(-10 * hours // 24) // 10}.{-(-10 * hours // 24) % 10}",
            "at_most": at_most}


def answer(table, args):
    """What `fconc mix wait` says. Before, it refuses what lies outside of `tested`, or above the limit for the warm."""
    lab, need = lab_tests(args["lab"]), int(args["need-psi"])
    daily = [int(f) for f in (args.get("daily-f") or args["concrete-f"]).split(",")]
    warmth = lambda hour: daily[min((hour - 1) // 24, len(daily) - 1)]  # noqa: E731
    low = power(-int(HALF.replace(".", "")) * ONE // 100)
    speeds = [int(n) for n in table["speeds"]]

    def when(counts, needed, warmth=warmth, floor=FLOOR):
        """The first hour in which the curve tells `needed` billionths of a psi, and whether it told less before. The
        hour in which the age of the last test is passed has that test's strength."""
        curve, ripe, hour, before = Curve(lab, counts(LAB_F)), 0, 0, False
        last = curve.points[-1][0]
        if floor and max(daily) >= WARM and 100 * needed > CEILING * curve.at_28:
            return None
        while ripe < last:
            hour += 1
            ripe += 100 * counts(warmth(hour))
            told = curve.read(min(ripe, last))
            if told is None or 100 * told < floor * curve.at_28:
                continue
            if told >= needed:
                return age(hour, not before)
            before = True
        return None

    rule = lambda f: f - DATUM_F  # noqa: E731
    curve = Curve(lab, rule(LAB_F))
    for_low_end = -(-need * ONE * ONE // low)
    days, ripe, hour = [], 0, 0
    for day in DAYS:
        while hour < 24 * day:
            hour += 1
            ripe += 100 * rule(warmth(hour))
        told = curve.read(ripe)
        most = CEILING if max(daily) >= WARM else 100 * ONE
        if told is not None and FLOOR * curve.at_28 <= 100 * told <= most * curve.at_28:
            tenths = half_up(ripe, 240 * rule(LAB_F))
            days.append({"day": str(day), "concrete_f": str(warmth(hour)), "lab_days": f"{tenths // 10}.{tenths % 10}",
                         "expected_psi": tens(told), "low_end_psi": tens(told * low // ONE)})
    return {
        "lab": [{"days": f"{d // 100}.{d % 100:02}".rstrip("0").rstrip("."), "psi": str(psi),
                 "percent_of_28_days": str(half_up(100 * psi * ONE, curve.at_28))} for d, psi in lab],
        "need_psi": str(need), "need_percent_of_28_days": str(half_up(100 * need * ONE, curve.at_28)),
        "concrete_f": [str(f) for f in daily],
        "in_lab": when(rule, need * ONE, lambda _: LAB_F, 0),
        "expected": when(rule, need * ONE), "low_end": when(rule, for_low_end),
        "other_rules": {"datum_14f": when(lambda f: f - OLD_DATUM_F, need * ONE),
                        "kj_41_5": when(lambda f: speeds[f - COLDEST], need * ONE)},
        "by_day": days,
    }


def answers(table):
    found = [{"args": [w for name, value in args.items() for w in (f"--{name}", value)], "data": answer(table, args)}
             for args in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def encode(table):
    """One line for each entry of a list, so that a change is easy to see."""
    parts = []
    for key, value in table.items():
        if isinstance(value, list) and isinstance(value[0], dict):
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
    print(f"{TABLE.relative_to(ROOT)}: {len(table['mixes'])} mixes, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
