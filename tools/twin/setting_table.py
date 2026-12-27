#!/usr/bin/env python3
"""Build archive/twin/setting.json: when concrete sets that is not at 73 °F (plan §44.50).

    python3 -I tools/twin/setting_table.py --check | --write

ASTM C403 calls mortar sieved from concrete initially set when a needle needs 500 psi to enter it, and finally set at
4,000 psi. A laboratory finds both times at about 73 °F. The rule that `fconc mix setting` is compiled with turns them
into the times at another temperature, by Arrhenius's law with one number for all mixes and for both times:

    an hour at T counts as exp(-30,000 / 8.314 · (1/T - 1/T73)) hours at 73 °F, T in kelvins

The hours are added up until they make the laboratory's.

`archive/twin/setting/tests.csv` holds what eight documents print or draw (`sources`). `made` is `lab` for the test
that the others of the same mix are told from, `test` for another temperature in a laboratory, and `site` for mortar
from concrete on five paving jobs in Texas, kept beside the road. NRMCA and Carino mixed mortar, the others sieved it
from concrete. How warm each was:

- `celsius`: as printed; for NRMCA the mean of what it recorded for the mixtures of a kind, in strength cubes kept in
  the same baths.
- `initial_eq_h`, `final_eq_h`, `j_per_mol`, `eq_at_c`: Weakley, Texas's report 0-1700-2 and Keith for two mixes give
  no mean temperature, but the equivalent age at `eq_at_c` that they worked out with `j_per_mol` from the recorded one.
  The steady temperature that gives this age is taken.
- `initial_f_days`: Carino prints the degree-days above 11 °F at initial set, which give the hours.
- `history`: in Texas's report 0-5550-1 the temperature changed by the hour as in a pavement in winter, in spring and in
  summer. `histories.csv` holds these curves, read from its figure 3.6, and the times come from its figures 4.5 and 4.6.
  Both were read from the drawings themselves, not from a picture. The mortar stood in water baths that followed the
  curve to about 3 °F. The curve is the one of mix 8; the report says that the others were nearly the same. The mortar
  was mixed in a room, and how fast it took on the bath's temperature is not told; here it has it from the start. The
  one that a mix is told from is the spring's, from 60 °F at first to 87 °F after nine hours.
- Keith tested 20 concretes at three temperatures: ten mixes, each with a cement of 0.5% alkalis (LA) and with one of
  1.0% (HA). The times are read from the drawings in appendix B of the thesis. Those of the room agree with table 4.1
  to 0.02 hours, but for HA-50FA-15% (0.1 less) and for HA-35FA-15%, whose 4.01 hours to initial set are a misprint of
  5.01. The aim was 40, 73 and 105 °F, but the mortar was sieved in a warm room and was not that cold or hot. How warm
  it was is shown for three mixes: for one by the recorded curve in figure 4.11, for two by the equivalent ages in
  figure 4.12, where four curves end below 4,000 psi and are carried on by their power function. The other 17 have the
  mean of these three, in `celsius` up to the initial set and in `final_celsius` up to the final one. That is an
  assumption. The thesis's table 6.6 hints that nine mixes with the first cement had a warmer room, by 1.6 °C. With that
  put in, the number and the range below stay the same. The mixes with the second cement had more water reducer.

Eren's and Dodson's times were read by eye from figures that Keith and Weakley reprint, to about 0.1 hour. Left out are
Eren's tests at 60 and 80 °C, which no concrete outdoors has, phase II of Carino's, which has no test at 73 °F, and
tests whose temperatures are not printed.

How the numbers come about:

- An error is ln(told / measured) times 100, about percent; `off` is the root of the mean square and `mean` is above 0
  where too long a time was told. In `all` every document counts once, however many mixes it has.
- The number in the rule is the whole number of kJ/mol with the least error in `all`.
- The range is the narrowest, in steps of 5%, that holds nine of ten tests of each set, colder and warmer than 73 °F.
- `left_out` says for each document which number and which range the other seven give, how far off that is on this one,
  which they have not seen, and how many of its tests the range holds.
- `double_per_20f` is a rule of thumb that NRMCA prints for cold weather: 20 °F colder, twice as long. Used for heat,
  half the time for 20 °F more, it is this project's reading and not NRMCA's. `kj_41_5` is the same law with the number
  that is usual for strength. `no_correction` tells the times of the test that the others are told from.
- `between` is the time from initial to final set, in which a slab is finished. Its range has its own ends, in steps of
  10%: at most one test in twenty lies below, and one in twenty above, both in the cold and in the heat.
- `keiths_cements` parts Keith's tests by cement.
- `two_numbers`: what the left-out documents say to one number for concrete colder than 73 °F and one for warmer, or to
  one for each set, from 20 to 44 kJ/mol in steps of 2.
- `own_second_test`: what it would be worth to have tested the mix at a second temperature and to take its own number
  from that, on the same side of 73 °F as the one asked for, or on the other.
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


ROOT = _load("swing_table", HERE / "swing_table.py").ROOT

TESTS, HISTORIES = (ROOT / f"archive/twin/setting/{name}.csv" for name in ("tests", "histories"))
TABLE, ANSWERS = ROOT / "archive/twin/setting.json", ROOT / "fixtures/twin/setting_answers.json"

CAPTURED_US = 1_798_348_259_000_000  # 2026-12-27T05:10:59Z, when the last document was fetched
LAB_F = 73
COLDEST, HOTTEST = 41, 121
LAB_COLDEST, LAB_WARMEST = 68, 78  # where ASTM C403's laboratory may be, a little over 20 to 25 °C
WIDTH = 150  # percent: up to so many times as long, or as short; the tests hold it to `narrowest`
GAP = (40, 150)  # percent of the time told between the sets, by `gap_ends`
GAS = 8.314
KJ = 30  # the least error in `all`; the tests hold it to that
NUMBERS = range(20, 46)  # kJ/mol
RULES = ("rule", "no_correction", "double_per_20f", "kj_41_5")
TIMES = (41, 45, 50, 55, 60, 65, 70, 73, 80, 85, 90, 95, 100, 110, 121)
SETS = ("initial", "final")
CREDIT = ("Setting times published by K. H. Obla and others (NRMCA), by R. W. Weakley and by K. P. Keith (Auburn "
          "University), by N. J. Carino (National Bureau of Standards), by A. K. Schindler and others and by M. "
          "Juenger and others (University of Texas at Austin), by O. Eren and others, and by V. H. Dodson. Compared by "
          "this project, and not reviewed by them")
SOURCES = {
    "NRMCA-2008": {
        "title": "New Technology-Based Approach to Advance Higher Volume Fly Ash Concrete With Acceptable Performance, "
                 "final report, 2008",
        "url": "https://www.nrmca.org/wp-content/uploads/2020/06/HVFAC_Final_Report_final.pdf",
        "sha256": "32dd4eac9ccd70e763b80a3f27862ab34b3424ddc6f9f7e31ceb0b877cc70d4d", "pdf_pages": "30"},
    "WEAKLEY": {
        "title": "Evaluation of Semi-Adiabatic Calorimetry to Quantify Concrete Setting, Richard Wayne Weakley, "
                 "thesis, Auburn University, 2010", "url": "https://etd.auburn.edu/handle/10415/1981",
        "sha256": "fda9423a8c38a981730c6e198e65717caeabb41bf54e742a172061e3c689ff59", "pdf_pages": "191 and 223"},
    "NBSIR-81-2244": {
        "title": "Temperature Effects on the Strength-Maturity Relation of Mortar, Nicholas J. Carino, NBSIR 81-2244, "
                 "1981", "url": "https://nvlpubs.nist.gov/nistpubs/Legacy/IR/nbsir81-2244.pdf",
        "sha256": "f3f7295e5de9a9104ea60ee7567f826d707842a8a2231623a2b36ecd73a1f004", "pdf_pages": "27"},
    "KEITH": {
        "title": "Characterization of the Behavior of High Volume Fly Ash Concrete, Kevin Paul Keith, thesis, Auburn "
                 "University, 2011", "url": "https://etd.auburn.edu/handle/10415/2784",
        "sha256": "57ab407a95c23cb3060baae405cfd0ccb5d9e38fc8d68d1fdd4d2f5b1a435636",
        "pdf_pages": "119, 124-125, 132-133 and 240-250"},
    "EREN": {
        "title": "O. Eren and others, 1995, as reprinted in figure 2.11 of Characterization of the Behavior of High "
                 "Volume Fly Ash Concrete, Kevin Paul Keith, thesis, Auburn University, 2011",
        "url": "https://etd.auburn.edu/handle/10415/2784",
        "sha256": "57ab407a95c23cb3060baae405cfd0ccb5d9e38fc8d68d1fdd4d2f5b1a435636", "pdf_pages": "56"},
    "DODSON": {
        "title": "V. H. Dodson, Concrete Admixtures, as reprinted in figure 2.29 of Weakley's thesis",
        "url": "https://etd.auburn.edu/handle/10415/1981",
        "sha256": "fda9423a8c38a981730c6e198e65717caeabb41bf54e742a172061e3c689ff59", "pdf_pages": "82"},
    "TX-0-5550-1": {
        "title": "Effects of Supplementary Cementing Materials on the Setting Time and Early Strength of Concrete, "
                 "FHWA/TX-08/0-5550-1, 2008", "url": "https://library.ctr.utexas.edu/ctr-publications/0-5550-1.pdf",
        "sha256": "93f26a6b6b73deb1fc57a30afc345ff1710d9f25b79a70f5527cdd7db5577b0a", "pdf_pages": "33-34 and 43"},
    "TX-0-1700-2": {
        "title": "Temperature Control During Construction to Improve the Long Term Performance of Portland Cement "
                 "Concrete Pavements, FHWA/TX-05/0-1700-2, 2002",
        "url": "https://ctr.utexas.edu/wp-content/uploads/pubs/0_1700_2.pdf",
        "sha256": "64749bcd69ef54a12c0d54704ed6f915225de7aeb50bc2bc41e581aca2dc387e",
        "pdf_pages": "190 and 316-317"},
    "NRMCA-CIP-27": {
        "title": "Cold Weather Concreting, Concrete in Practice 27, National Ready Mixed Concrete Association; only "
                 "for its rule of thumb", "url": "https://www.nrmca.org/wp-content/uploads/2021/01/27pr.pdf",
        "sha256": "6852eeb9cf30fa57e7cc6e6e83ee4b71e17a890b14adcf373205cfb4ba8c6daf", "pdf_pages": "1"},
}

ASKED = [
    {"lab": "4.7:6.3"},
    {"lab": "4.7:6.3", "concrete-f": "50"},
    {"lab": "4.7:6.3", "concrete-f": "73"},
    {"lab": "4.7:6.3", "concrete-f": "95"},
    {"lab": "4.7:6.3", "lab-f": "70", "concrete-f": "41"},
    {"lab": "5.25:7", "lab-f": "78", "concrete-f": "121"},
    {"lab": "6:7.44", "hourly-f": "60,61,64,68,73,77,81,84,86"},
    {"lab": "6:7.44", "lab-f": "68", "hourly-f": "62,58,55,52,50,48,46,45,44,43"},
    {"lab": "12:20", "hourly-f": "95"},
    {"lab": "17.77:33.5", "concrete-f": "41"},
    {"lab": "3.4:4.7", "hourly-f": "90,94,98,101"},
]


# ---- the tests -------------------------------------------------------------------------------------------------------


def kelvin(f):
    return (f - 32) / 1.8 + 273.15


def speed(f, kj):
    """How much of an hour at 73 °F one at f °F counts, by Arrhenius's law."""
    return math.exp(-1000 * kj / GAS * (1 / kelvin(f) - 1 / kelvin(LAB_F)))


def pace(rule, f):
    if rule == "no_correction":
        return 1.0
    if rule == "double_per_20f":
        return 2 ** ((f - LAB_F) / 20)
    if isinstance(rule, tuple):
        return speed(f, rule[f >= LAB_F])
    return speed(f, {"rule": KJ, "kj_41_5": 41.5}.get(rule, rule))


def tests():
    """Each test as {"document", "mix", "made", "initial": (hours, warmth), "final": …}; the warmth is °F, or a list of
    °F at the full hours. Without a time the set was not printed."""
    curves = {}
    with open(HISTORIES, newline="", encoding="utf-8") as file:
        for row in csv.DictReader(file):
            for name in row:
                if name != "hour" and row[name]:
                    curves.setdefault(name.removesuffix("_f"), []).append(float(row[name]))
    out = []
    with open(TESTS, newline="", encoding="utf-8") as file:
        for row in csv.DictReader(file):
            test = {key: row[key] for key in ("document", "mix", "made")}
            for name in SETS:
                hours = float(row[f"{name}_h"]) if row[f"{name}_h"] else None
                if row["history"]:
                    warmth = curves[row["history"]]
                elif row["celsius"]:
                    warmth = 32 + 1.8 * float(name == "final" and row["final_celsius"] or row["celsius"])
                    if name == "initial" and row["initial_f_days"]:
                        hours = 24 * float(row["initial_f_days"]) / (warmth - 11)
                else:
                    counted = math.log(float(row[f"{name}_eq_h"]) / hours) * GAS / float(row["j_per_mol"])
                    warmth = 1.8 * (1 / (1 / (float(row["eq_at_c"]) + 273.15) - counted) - 273.15) + 32
                if hours:
                    test[name] = hours, warmth
            out.append(test)
    return out


def ripe(rule, warmth, hours):
    """Hours at 73 °F that so many hours at this warmth count."""
    if not isinstance(warmth, list):
        return pace(rule, warmth) * hours
    full = int(hours)
    total = sum(pace(rule, (warmth[i] + warmth[i + 1]) / 2) for i in range(full))
    part = hours - full
    return total + part * pace(rule, warmth[full] + (warmth[full + 1] - warmth[full]) * part / 2)


def when(rule, warmth, need):
    """The hours after which `need` hours at 73 °F are made up."""
    if not isinstance(warmth, list):
        return need / pace(rule, warmth)
    done = 0.0
    for hour, (a, b) in enumerate(zip(warmth, warmth[1:])):
        count = pace(rule, (a + b) / 2)
        if done + count >= need:
            return hour + (need - done) / count
        done += count
    return len(warmth) - 1 + (need - done) / pace(rule, warmth[-1])


def mean_f(warmth, hours):
    if not isinstance(warmth, list):
        return warmth
    some = warmth[:math.ceil(hours)]
    return sum(some) / len(some)


def pairs(all_tests):
    """Every time that can be told from the same mix's laboratory test."""
    labs, out = {(t["document"], t["mix"]): t for t in all_tests if t["made"] == "lab"}, []
    for t in all_tests:
        lab = labs[t["document"], t["mix"]]
        for name in SETS:
            if t is not lab and name in t:
                hours, warmth = t[name]
                out.append({"document": t["document"], "mix": t["mix"], "set": name, "lab": lab[name], "hours": hours,
                            "warmth": warmth, "f": mean_f(warmth, hours), "test": id(t)})
    return out


def told(rule, pair):
    return when(rule, pair["warmth"], ripe(rule, pair["lab"][1], pair["lab"][0]))


def error(rule, pair):
    return math.log(told(rule, pair) / pair["hours"])


# ---- the checks ------------------------------------------------------------------------------------------------------


def root(errors):
    return math.sqrt(sum(e * e for e in errors) / len(errors))


def by_document(some):
    out = {}
    for pair in some:
        out.setdefault(pair["document"], []).append(pair)
    return out


def score(rule, some):
    """The usual error if every document counts once."""
    return root([root([error(rule, p) for p in mine]) for mine in by_document(some).values()])


def best(some):
    return min(NUMBERS, key=lambda kj: score(kj, some))


def decimal(value, places=1):
    text = f"{value:.{places}f}"
    return text[1:] if text.startswith("-") and not text.strip("-0.") else text


def off(errors):
    return {"tests": str(len(errors)), "off": decimal(100 * root(errors)),
            "mean": decimal(100 * sum(errors) / len(errors))}


def judged(errors, width=WIDTH):
    """That, and how many lie inside the range; the others set sooner or later than its ends."""
    half = math.log(width / 100)
    return {**off(errors), "in_range": str(sum(abs(e) <= half for e in errors)),
            "sooner_than_range": str(sum(e > half for e in errors)),
            "later_than_range": str(sum(e < -half for e in errors))}


def is_cold(pair):
    return pair["f"] < LAB_F


def narrowest(kj, some):
    """The narrowest range, in steps of 5%, that holds nine of ten tests of each set, colder and warmer than 73 °F."""
    groups = {}
    for p in some:
        groups.setdefault((p["set"], is_cold(p)), []).append(abs(error(kj, p)))
    needed = [sorted(errors)[math.ceil(.9 * len(errors)) - 1] for errors in groups.values()]
    return next(width for width in range(105, 300, 5) if max(needed) <= math.log(width / 100))


def two_numbers(some):
    """Whether two numbers tell a left-out document better than one."""
    steps = range(20, 46, 2)
    mine, out = by_document(some), {}
    for name in ("cold_and_warm", "initial_and_final"):
        found = {}
        for pair in ((a, b) for a in steps for b in steps):
            rule = lambda p: pair if name == "cold_and_warm" else pair[p["set"] == "final"]  # noqa: B023, E731
            found[pair] = {key: root([error(rule(p), p) for p in ps]) for key, ps in mine.items()}
        left_out = []
        for key in mine:
            chosen = min(found, key=lambda pair: root([e for k, e in found[pair].items() if k != key]))  # noqa: B023
            left_out.append(found[chosen][key])
        taken = min(found, key=lambda pair: root(list(found[pair].values())))
        out[name] = {"kj_per_mol": [str(n) for n in taken], "off": decimal(100 * root(list(found[taken].values()))),
                     "left_out": decimal(100 * root(left_out))}
    return out


def documents(some):
    out = []
    for name, mine in by_document(some).items():
        rest = [p for p in some if p["document"] != name]
        kj = best(rest)
        width = narrowest(kj, rest)
        by_rest = judged([error(kj, p) for p in mine], width)
        out.append({
            "document": name, "mixes": str(len({p["mix"] for p in mine})),
            "coldest_f": decimal(min(p["f"] for p in mine), 0), "warmest_f": decimal(max(p["f"] for p in mine), 0),
            **judged([error("rule", p) for p in mine]),
            "left_out": {"kj_per_mol": str(kj), "range_percent": str(width), "off": by_rest["off"],
                         "in_range": by_rest["in_range"]},
            "others": {rule: decimal(100 * root([error(rule, p) for p in mine])) for rule in RULES[1:]}})
    return out


def sides(some):
    out = []
    for name in SETS:
        for side in ("colder", "warmer"):
            mine = [p for p in some if p["set"] == name and is_cold(p) == (side == "colder")]
            out.append({"set": name, "side": side, **judged([error("rule", p) for p in mine]),
                        "each_document_once": {rule: decimal(100 * score(rule, mine)) for rule in RULES}})
    return out


def gaps(some):
    """The time from initial to final set, told over measured, by side of 73 °F."""
    both, out = {}, {"colder": [], "warmer": []}
    for p in some:
        both.setdefault(p["test"], {})[p["set"]] = p
    for pair in both.values():
        if len(pair) == 2:
            i, f = pair["initial"], pair["final"]
            out["colder" if is_cold(f) else "warmer"].append(
                (told("rule", f) - told("rule", i)) / (f["hours"] - i["hours"]))
    return out


def gap_ends(some):
    """The ends of the range for that time, in percent of the one told and in steps of 10%."""
    low, high = 100, 100
    for found in gaps(some).values():
        measured = sorted(100 / ratio for ratio in found)
        few = len(measured) // 20
        low, high = min(low, measured[few]), max(high, measured[-1 - few])
    return 10 * math.floor(low / 10), 10 * math.ceil(high / 10)


def between(some):
    out = []
    for side, found in gaps(some).items():
        measured = [100 / ratio for ratio in found]
        out.append({"side": side, **off([math.log(ratio) for ratio in found]),
                    "shorter_than_told": str(sum(m < 100 for m in measured)),
                    "in_range": str(sum(GAP[0] <= m <= GAP[1] for m in measured)),
                    "shorter_than_range": str(sum(m < GAP[0] for m in measured)),
                    "longer_than_range": str(sum(m > GAP[1] for m in measured))})
    return out


def keiths_cements(some):
    out = []
    for cement, mark in (("0.5% alkalis", "LA"), ("1.0% alkalis", "HA")):
        for side in ("colder", "warmer"):
            mine = [p for p in some if p["document"] == "KEITH" and mark in p["mix"]
                    and is_cold(p) == (side == "colder")]
            out.append({"cement": cement, "side": side, "mixes": str(len({p["mix"] for p in mine})),
                        **judged([error("rule", p) for p in mine]),
                        "double_per_20f": off([error("double_per_20f", p) for p in mine])})
    return out


def own_second_test(some):
    """What a mix's own number is worth, from one other test of it at a steady temperature."""
    out = {}
    steady = [p for p in some if not isinstance(p["warmth"], list) and p["document"] != "TX-0-1700-2"]
    for a in steady:
        for b in steady:
            if a is b or any(a[key] != b[key] for key in ("document", "mix", "set")):
                continue
            lab_h, lab_f = a["lab"]
            kj = GAS / 1000 * math.log(a["hours"] / lab_h) / (1 / kelvin(a["warmth"]) - 1 / kelvin(lab_f))
            same = (a["warmth"] > lab_f) == (b["warmth"] > lab_f)
            out.setdefault("same_side" if same else "other_side", []).append((error(kj, b), error("rule", b)))
    return {side: {"tests": str(len(found)), "own_number": decimal(100 * root([own for own, _ in found])),
                   "rule": decimal(100 * root([rule for _, rule in found]))} for side, found in out.items()}


def build():
    everything = tests()
    some = pairs(everything)
    labs = [t for t in everything if t["made"] == "lab"]
    ends = {name: [t[name][0] for t in labs if name in t] for name in SETS}
    lab = [p for p in some if p["document"] != "TX-0-1700-2"]
    low = lambda name: decimal(math.floor(10 * min(ends[name])) / 10)  # noqa: E731
    high = lambda name: decimal(math.ceil(10 * max(ends[name])) / 10)  # noqa: E731
    row = lambda name, least, most: {"input": name, "least": least, "most": most}  # noqa: E731
    return {
        "schema": "mix-setting/1", "last_evidence_us": str(CAPTURED_US), "credit": CREDIT, "sources": SOURCES,
        "rule": {"kj_per_mol": str(KJ), "counted_at_f": str(LAB_F), "range_percent": str(WIDTH),
                 "between_shortest_percent": str(GAP[0]), "between_longest_percent": str(GAP[1])},
        "tested": [row("concrete_f", str(COLDEST), str(HOTTEST)), row("lab_f", str(LAB_COLDEST), str(LAB_WARMEST)),
                   *(row(f"{name}_hours", low(name), high(name)) for name in SETS)],
        "times_as_long": [{"concrete_f": str(f), **{rule: decimal(1 / pace(rule, f), 2)
                                                    for rule in RULES if rule != "no_correction"}} for f in TIMES],
        "speeds": {rule: [str(round(1_000_000 * pace(rule, f))) for f in range(COLDEST, HOTTEST + 1)]
                   for rule in RULES if rule != "no_correction"},
        "checks": {
            "mixes": str(len(labs)), "tests": str(len(some)),
            "in_range": judged([error("rule", p) for p in some])["in_range"],
            "all": {rule: {"off": decimal(100 * score(rule, some)),
                           "laboratories_only": decimal(100 * score(rule, lab))} for rule in RULES},
            "left_out": decimal(100 * root([float(d["left_out"]["off"]) / 100 for d in documents(some)])),
            "in_laboratories": judged([error("rule", p) for p in lab]),
            "at_paving_sites": judged([error("rule", p) for p in some if p["document"] == "TX-0-1700-2"]),
            "left_out_in_range": str(sum(int(d["left_out"]["in_range"]) for d in documents(some))),
            "by_document": documents(some), "by_side": sides(some), "between": between(some),
            "keiths_cements": keiths_cements(some),
            "two_numbers": two_numbers(some), "own_second_test": own_second_test(some),
        },
    }


# ---- the answers, in whole numbers as in the program -----------------------------------------------------------------


def half_up(n, d):
    return (2 * n + d) // (2 * d)


def tenths(n):
    return f"{n // 10}.{n % 10}"


def hundredths(text):
    whole, _, part = text.partition(".")
    return 100 * int(whole) + int(part.ljust(2, "0") or 0)


def after(counts, warmth, need, percent):
    """When `need`, or `percent`/100 times as much, or that much less for a negative one, is made up: a fraction of an
    hour, above and below. `need` is in hundredths of an hour times millionths; the last temperature holds on."""
    above, below = (percent, 100) if percent > 0 else (100, -percent)
    # In hundredths of an hour times millionths times `below`.
    left, hour = need * above, 0
    while True:
        count = counts[warmth[min(hour, len(warmth) - 1)] - COLDEST]
        full = 100 * count * below
        if left <= full:
            return hour * full + left, full
        left, hour = left - full, hour + 1


def times(counts, lab, lab_f, warmth, percent=100):
    found = [after(counts, warmth, hours * counts[lab_f - COLDEST], percent) for hours in lab]
    return {f"{name}_hours": tenths(half_up(10 * n, d)) for name, (n, d) in zip(SETS, found)}


def finishing(expected):
    """The time between the sets, from the tenths of an hour that are told, with its own range."""
    initial, final = (int(expected[f"{name}_hours"].replace(".", "")) for name in SETS)
    gap = final - initial
    return {"expected": tenths(gap), "shortest": tenths(half_up(gap * GAP[0], 100)),
            "longest": tenths(half_up(gap * GAP[1], 100))}


def answer(table, args):
    """What `fconc mix setting` says. Before, it refuses what lies outside of `tested`."""
    lab = [hundredths(part) for part in args["lab"].split(":")]
    lab_f = int(args.get("lab-f", LAB_F))
    speeds = {rule: [int(n) for n in values] for rule, values in table["speeds"].items()}
    given = args.get("concrete-f") or args.get("hourly-f")
    warmth = [int(f) for f in given.split(",")] if given else None
    tell = lambda rule, warmth, percent=100: times(speeds[rule], lab, lab_f, warmth, percent)  # noqa: E731
    expected = tell("rule", warmth) if warmth else None
    return {
        "lab": {"concrete_f": str(lab_f),
                **{f"{name}_hours": f"{h // 100}.{h % 100:02}" for name, h in zip(SETS, lab)}},
        "concrete_f": [str(f) for f in warmth] if warmth else None,
        "expected": expected,
        "earliest": tell("rule", warmth, -WIDTH) if warmth else None,
        "latest": tell("rule", warmth, WIDTH) if warmth else None,
        "between_hours": finishing(expected) if warmth else None,
        "other_rules": {rule: tell(rule, warmth) for rule in RULES[2:]} if warmth else None,
        "by_temperature": [{"concrete_f": str(f), **tell("rule", [f])} for f in TIMES],
    }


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
    print(f"{TABLE.relative_to(ROOT)}: {table['checks']['mixes']} mixes, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
