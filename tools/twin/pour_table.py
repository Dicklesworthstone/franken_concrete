#!/usr/bin/env python3
"""Build archive/twin/pour.json: how hot thick concrete gets inside, and how well that can be told (plan §44.39).

    python3 -I tools/twin/pour_table.py --check | --write

Cement gives off heat while it hardens, and the middle of a thick pour cannot get rid of it. Above about 158 °F the
concrete can crack years later, so owners set a limit, and the contractor has to know the peak before the pour. This
program works it out for 60 bridge members whose temperatures were measured (BD-126): 36 in Iowa, of one mix, and 24
elsewhere. `archive/twin/pour/pours.csv` has their sizes, mixes, days and peaks with the page each was read from.

The rule, all of it in whole numbers so that every machine finds the same degrees:

- Heat flows through a cross-section, in cells of about 0.15 m. Air of one temperature, the mean of the four days after
  placing, takes it off through forms and blankets. A footing also warms 1.5 m of soil below it. A round column is
  worked out as the square that cools as slowly.
- Each cell hardens by the equations of Riding et al. (2012), which give speed and heat from the mix and the cement's
  analysis: the warmer it is, the faster, and the more heat comes off.
- Three numbers are fitted to the measured peaks: `heat` and `speed`, in percent of what these equations say, and
  `blanket`, in percent of 1 h·ft²·°F/BTU. The blankets in Iowa were sold as R 5, and the report puts them at 2.5 in
  effect. By the peaks they held back about 1. Under blankets that do better a pour gets hotter, so an answer about a
  pour with blankets also has its peak under R 5 (`tight_blanket_f`).

What the table holds:

- `pours`: every pour with its measured peak, and four others. `told_f` is by the rule with the numbers of the *other*
  group (Iowa's pours by those fitted elsewhere, the others by Iowa's) and only what `fconc twin pour` asks for: no
  analysis of the cement or the ash, the usual wind, and silica fume counted as cement. The air is as it was measured.
  `command_f` is what that command says; its numbers are fitted on all pours. `published_f` is by the equations as
  published, with the pour's own analyses, soil and wind, but without the terms for silica fume and admixtures in the
  speed of hardening. `quick_f` is by the quick rule of the trade: 0.16 °F for each pound of cement, or what counts as
  cement, in a cubic yard.
- `hour`: when the pour was hottest, in hours after placing began. A thermometer that reads whole degrees shows its
  highest for hours, 13 in Iowa's mean, and then the middle of these hours counts.
- `checks.fits`: the numbers that fit Iowa best, those that fit the others best, and those that fit all. `off` is the
  mean error and `rms` the usual size of one, on Iowa's pours and on the others: in °F for the peak, and in hours for
  its time, above 0 if the rule has it too late. The peaks alone cannot tell more heat from faster hardening. So the
  hour counts too, two hours as much as one degree. That was chosen after a look at both groups.
- `checks.hour`: by how many hours the command misses the time of the peak, in the median and at most.
- `checks.rules`: the same for each way to tell the peak. `told_in_full` is `told` with what `published` knows.
- `checks.limit`: how many pours went over 160 °F, and what each way would have said before. `let_pass` counts pours
  that went over and were told to stay under, `held_back` those that stayed under and were told to go over. By the rule
  a pour stays under if its peak and the upper end of `spread` do, as in the command.
- `checks.near`: other numbers that fit all pours nearly as well, and the peaks they give for the questions in
  `fixtures/twin/pour_answers.json`: from the lowest to the highest.
- `checks.difference`: the largest difference between the middle and 3 inches behind the side, measured and worked out,
  for the pours in Iowa that had both thermometers. The two hardly go together, so the program does not tell it.
- `spread`: eight of ten pours were between these two numbers of °F hotter than was said. At each end it is the widest
  of what `told` and `command` give in Iowa and elsewhere, so at most one in ten of either group got hotter still.
  `worst_f` is how much the worst of them got hotter than either said.
- `checks.lossless`: nine mixes that the Bureau of Reclamation let harden without losing heat, how much each warmed, and
  what the command and the published equations say about it. Nothing is fitted to them. Both are asked as the command
  asks: usual cement, class F ash, and the aggregate that fills the yard. The report does not say how warm the mixes
  were at first; 73 °F is taken, and 50 or 90 °F would change no rise by more than 1.5 °F. The hardening that is
  worked out ends at 4,000 hours at 22.8 °C, which hot concrete reaches in a month. `pours` sets the measured
  pours beside their own mixes without loss, by the published equations: `hotter_by_then` were hotter at the hour of
  their peak than the mix could be by then, `hotter_than_ever` hotter than it is after 28 days.
- `tested`: the least and the most of each input among the pours that count, silica fume as cement.
- `left_out`: measured pours of the same reports that are not in the table, with the reason.

One pour is listed and counts for nothing but `checks.limit`: its thermometers could read no higher than 185 °F.
"""

import argparse
import csv
import hashlib
import importlib.util
import itertools
import json
import math
import os
from concurrent.futures import ProcessPoolExecutor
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
pt = _load("plant_table", HERE / "plant_table.py")
ROOT, ONE, Refusal, power = sw.ROOT, sw.ONE, sw.Refusal, sw.power

FOLDER = ROOT / "archive/twin/pour"
TABLE, ANSWERS = ROOT / "archive/twin/pour.json", ROOT / "fixtures/twin/pour_answers.json"

FOOT = 3048  # micrometres in a hundredth of a foot
CELL = 150_000  # micrometres: about the size of a cell
KG = 59_327_642  # a tenth of a pound in a cubic yard, in billionths of a kilogram in a cubic metre
CONDUCTS = 3046  # mW/(m K): 1.6 BTU/(h ft F), and a tenth more while it hardens
SOIL_CONDUCTS, SOIL_HOLDS, SOIL_CELLS = 1300, 2_400_000, 10  # mW/(m K), J/(m3 K), cells of 0.15 m
WOOD = 159_167_000  # billionths of m2 K/W: 19.1 mm of plywood
BLANKET = 176_110_000  # the same for 1 h ft2 F/BTU
ROUND = 923  # thousandths of the diameter: the side of the square that cools as slowly
COLD, WARM = -40, 120  # °C, the ends of the table of speeds
AGES = 4000  # hours at 22.8 °C, the end of the table of hardening
LONGEST = 720  # hours

HEATS, SPEEDS, BLANKETS = range(100, 131, 5), (100, 125, 150, 175, 200), (0, 50, 100, 150)
PUBLISHED = 100, 100, 100
NEAR = 5  # tenths of a °F
TIGHT = 500  # percent: a blanket that holds back all of the R 5 that it is sold as
LIMIT = 1600  # tenths of a °F: the usual limit
CREDIT = ("Peak temperatures from reports of Iowa State University, the University of Texas at Austin, Auburn "
          "University and North Carolina State University; mixes that lost no heat from the Bureau of Reclamation; "
          "weather from NOAA National Centers for Environmental Information (GHCNh). Computed from their data by "
          "this project, and not reviewed by them")
NOAA = {"url": "https://noaa-ghcnh-pds.s3.us-east-1.amazonaws.com/hourly/access/by-year/<year>/psv/"
               "GHCNh_<station>_<year>.psv", "captured_at": "2026-12-25T08:57:19Z"}
FILES = [f"archive/twin/pour/{name}" for name in ("pours.csv", "cements.csv", "curves.json", "weather.csv",
                                                  "lossless.csv")]
REPORTS = {
    "iowa-2014": {
        "title": "Iowa Mass Concrete for Bridge Foundations Study - Phase II, Iowa State University, 2014",
        "url": "https://prosper.intrans.iastate.edu/wp-content/uploads/2018/03/mass_concrete_ii_w_cvr2.pdf",
        "sha256": "0dd748668804d731edc45bdf0dbdcb8f29bd838b98aa94e230bc0dc39334ebf5"},
    "texas-2007": {
        "title": "K. A. Riding, Early Age Concrete Thermal Stress Measurement and Modeling, dissertation, "
                 "University of Texas at Austin, 2007",
        "url": "https://repositories.lib.utexas.edu/items/724dc5cd-6251-4152-bda3-9391a60af151",
        "sha256": "cf084635135882c3af4cc00924660f8b2db9056392bc7cd0c7553716f58a4427"},
    "alabama-2017": {
        "title": "E. D. Gross, Development of a Mass Concrete Specification for Use in ALDOT Bridge Construction, "
                 "thesis, Auburn University, 2017",
        "url": "https://etd.auburn.edu/handle/10415/5947",
        "sha256": "d215c01e2a8ef7122a966cd30c3b427c3abac75ac0fddf00b8019f3eef5f0d9e"},
    "austin-2011": {
        "title": "ConcreteWorks Implementation: Final Report, FHWA/TX-12/5-4563-01-1",
        "url": "https://library.ctr.utexas.edu/ctr-publications/5-4563-01-1.pdf",
        "sha256": "33e250ea507f43f90c6c7f396641befc7d581aba1bc53fb8d13852ba083401df"},
    "ames-2020": {
        "title": "Evaluate, Modify, and Adapt the ConcreteWorks Software for Iowa's Use, Iowa State University, 2020",
        "url": "https://rosap.ntl.bts.gov/view/dot/54607",
        "sha256": "5739f833f566a13bef5641270b43abdfd19c4cf70a3e0b81d2da96700df1af00"},
    "north-carolina-2014": {
        "title": "Crack Free Mass Concrete Footings on Bridges in Coastal Environments, FHWA/NC/2012-09, 2014",
        "url": "https://connect.ncdot.gov/projects/research/RNAProjDocs/2012-09FinalReport.pdf",
        "sha256": "bcf6f64a9bb4f7a344551bfe54b938375dba26786f7ade7a2b0af73de86dd4f1"},
    "reclamation-2016": {
        "title": "Updating Thermal Data Sets to Better Evaluate Thermal Effects of Concrete, DSO-2015-02, Bureau of "
                 "Reclamation, 2016: the mixes that lost no heat",
        "url": "https://www.usbr.gov/damsafety/TechDev/DSOTechDev/DSO-2015-02.pdf",
        "sha256": "89192133535b57df0ee8915b25f2d5c49013491950faa6f5483366f25f1521bd"},
    "riding-2012": {
        "title": "Riding, Poole, Folliard, Juenger and Schindler, Modeling Hydration of Cementitious Systems, ACI "
                 "Materials Journal 109-M23, 2012: the equations",
        "sha256": "de2dd1c1a3d3d20aeee1fd2436d3c711242e06ca38c85772a563c4e3a9a8f9b0"},
    "gajda": {
        "title": "J. Gajda, Mass Concrete Fundamentals, handout on the site of Iowa's Department of Transportation: "
                 "the quick rule",
        "url": "https://iowadot.gov/bridge/MassConcrete/Presentations/Gajda%20Mass%20Concrete%20Fundamentals%20"
               "handouts.pdf"},
}
LEFT_OUT = [{"report": report, "pour": what, "why": why} for report, what, why in (
    ("texas-2007", "Round Rock, column 1", "water got into the wires and the first 24 hours are lost"),
    ("texas-2007", "Round Rock, column 2", "a drainpipe runs down its middle"),
    ("texas-2007", "Round Rock, bent cap of 2004", "it is T-shaped, which the rule cannot work out"),
    ("texas-2007", "Round Rock, footings 1 and 3 of 6 August 2003",
     "the report does not say how warm the concrete was when placed"),
    ("texas-2007", "Queen Isabella Causeway, dolphin 7", "no thermometer stood in its middle, where it was hottest"),
    ("texas-2007", "Austin, bridge deck", "it is 8 inches thick"),
    ("north-carolina-2014", "Western Wake Expressway", "it was cooled with water in pipes"),
    ("north-carolina-2014", "Thomasville", "the report does not give its mix"),
    ("north-carolina-2014", "Sunset Beach and Wilmington", "the report gives no measured temperatures"),
)]
CLASS_LIME = {"class F": "9", "class C": "22"}  # percent, where the ash was not analysed
HEAT_MEASURED = {"iowa-2014": False, "texas-2007": True, "alabama-2017": True}  # with a calorimeter, for the program
MISSING = {"na2o": "0.13", "free_lime": "0.9"}  # percent, where the cement's analysis leaves it out
QUICK = 16  # hundredths of a °F for each lb/yd3
PLACES = {"thick_ft": 2, "cementitious_lb": 0, "ash_percent": 0, "slag_percent": 0, "water_ratio": 2, "placed_f": 1,
          "air_f": 1}  # decimals
ASKED = (
    {"shape": "ground", "thick-ft": "6", "wide-ft": "20", "cement": "448", "ash": "207",
     "ash-class": "F", "water": "261", "placed-f": "70", "air-f": "70", "forms": "wood",
     "blanket": None, "section": None},
    {"shape": "formed", "thick-ft": "5", "wide-ft": "11", "cement": "315", "ash": "105", "ash-class": "C",
     "slag": "207", "water": "264", "placed-f": "65", "forms": "wood", "blanket": None, "plant": "1300095",
     "month": "3"},
    {"shape": "round", "thick-ft": "5.5", "cement": "600", "water": "270", "placed-f": "80", "air-f": "85",
     "forms": "steel", "section": None},
    {"shape": "formed", "thick-ft": "4", "cement": "425", "ash": "110", "ash-class": "F", "water": "267",
     "placed-f": "85", "air-f": "78", "forms": "wood", "limit-f": "158", "section": None},
    {"shape": "ground", "thick-ft": "12.5", "cement": "250", "slag": "350", "water": "250", "placed-f": "55",
     "air-f": "-5", "forms": "steel"},
)


def rows(name):
    with open(FOLDER / name, encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def scaled(text, unit):
    """A decimal as a whole number of 1/unit."""
    sign = -1 if text.startswith("-") else 1
    whole, _, part = text.lstrip("-").partition(".")
    n = int(whole + part) * unit
    if n % 10**len(part):
        raise Refusal(f"{text} has more decimals than 1/{unit}")
    return sign * n // 10**len(part)


def celsius(tenths_f):
    """Tenths of °F in millionths of °C."""
    return (tenths_f - 320) * 10**6 // 18


def fahrenheit(millionths):
    """Millionths of °C in tenths of °F, to the nearest."""
    return (millionths * 18 + 500_000) // 10**6 + 320


def half_up(n, d):
    return (2 * n + d) // (2 * d)


def decimal(n, places):
    """`n` with so many decimals."""
    unit = 10**places
    return f"{'-' if n < 0 else ''}{abs(n) // unit}" + (f".{abs(n) % unit:0{places}}" if places else "")


def ten(n):
    return decimal(n, 1)


def times(a, b):
    return a * b // ONE


# ---- the rule --------------------------------------------------------------------------------------------------------


def cements():
    """Every analysis in billionths (Blaine in tenths of m2/kg), and the usual cement: their mean."""
    found = {}
    for row in rows("cements.csv"):
        parts = {key: scaled(row[key] or MISSING.get(key, ""), ONE) // 100
                 for key in ("c3s", "c2s", "c3a", "c4af", "so3", "mgo", "free_lime", "na2o", "alkali")}
        found[row["name"]] = {**parts, "blaine": scaled(row["blaine"], 10)}
    usual = {key: sum(c[key] for c in found.values()) // len(found) for key in found["iowa"]}
    return found, usual


def hardening(mix, cement, lime):
    """How the mix hardens, by Riding et al. (2012): how much warmer it would get if no heat got away, in millionths of
    °C; its activation energy over the gas constant in billionths of K; its time in billionths of an hour; its shape."""
    total = mix["cement"] + mix["ash"] + mix["slag"] + mix["fume"]
    c, a, s, f, w = (mix[key] * ONE // total for key in ("cement", "ash", "slag", "fume", "water"))
    ash = times(a, lime)
    sulfated = times(times(times(cement["c3a"] + cement["c4af"], c), cement["so3"]), c)
    energy = (41_230 * ONE + 1_416_000 * sulfated - 347_000 * cement["alkali"] - 198 * cement["blaine"] * ONE // 100
              + 29_600 * ash + 16_200 * s)
    final = 1031 * w * ONE // (1000 * (194 * ONE // 1000 + w)) + power(
        (-885 * ONE - 137_000 * times(cement["c4af"], c) - 2_830_000 * times(cement["alkali"], c)
         - 99_000 * ash) // 10_000)
    time = power((2920 * ONE - 757 * times(cement["c3s"], c) + 98_800 * times(cement["na2o"], c) + 1440 * s
                  + 4120 * ash) // 1000)
    shape = power((-464 * ONE + 3410 * times(cement["c3a"], c) - 846 * s) // 1000)
    joules = (500 * cement["c3s"] + 260 * cement["c2s"] + 866 * cement["c3a"] + 420 * cement["c4af"]
              + 624 * cement["so3"] + 1186 * cement["free_lime"] + 850 * cement["mgo"])
    heat = times(joules, c) + 461 * s + 1800 * ash + 330 * f  # billionths of J/g
    # Tenths of J/(kg K) times tenths of a pound.
    held = total * 8000 + mix["aggregate"] * 8374 + mix["water"] * 41_870
    rise = total * times(heat, min(ONE, final)) * 10 // held
    return {"rise": rise, "energy": energy * 1000 // 8314, "time": time, "shape": shape,
            "holds": held * KG // 10**10}


def speeds(energy):
    """How much faster than at 22.8 °C it hardens at each whole °C, in billionths."""
    out = []
    for c in range(COLD, WARM + 1):
        kelvin = 27_315 + 100 * c
        out.append(power(-energy * (29_595 - kelvin) * 100 // (kelvin * 29_595)))
    return out


def hardened(time, shape):
    """The part of the hardening that is done after each whole hour at 22.8 °C, in billionths."""
    ages, done = [0], [0]
    for n in range(-64, 81):  # sixteenths
        u = n * ONE // 16
        ages.append(time * power(u * ONE // shape) // ONE)
        done.append(power(-power(-u)))
    out, at = [], 0
    for hour in range(AGES + 1):
        age = hour * ONE
        while at + 1 < len(ages) and ages[at + 1] <= age:
            at += 1
        if at + 1 == len(ages):
            out.append(done[at])
        else:
            out.append(done[at] + (done[at + 1] - done[at]) * (age - ages[at]) // (ages[at + 1] - ages[at]))
    return out


def lookup(table, value, unit):
    """What a table says between two of its rows."""
    at = min(max(value // unit, 0), len(table) - 2)
    part = min(max(value - at * unit, 0), unit)
    return table[at] + (table[at + 1] - table[at]) * part // unit


def slices(length, least, most, fine):
    return fine * min(most, max(least, -(-length // CELL)))


class Section:
    """A cross-section in cells: columns from a side to the middle, rows from the top to the middle or the ground."""

    def __init__(self, pour, holds, blanket, fine):
        self.ground = pour["shape"] == "ground"
        thick, wide = pour["thick"] * FOOT, pour["wide"] and pour["wide"] * FOOT
        if pour["shape"] == "round":
            thick = wide = thick * ROUND // 1000
        deep = thick if self.ground else thick // 2
        self.ny = slices(deep, 8, 16, fine) if self.ground else slices(deep, 4, 8, fine)
        self.below = SOIL_CELLS * fine if self.ground else 0
        half = min(wide // 2, 2 * thick) if wide else 0
        self.nx = slices(half, 4, 8, fine) if wide else 1
        self.dy, self.dx = deep // self.ny, half // self.nx
        across = lambda size: 3600 * CONDUCTS * 10**18 // (holds * size**2)  # noqa: E731  in an hour, in billionths
        fy, fx = across(self.dy), across(self.dx) if wide else 0
        self.steps = max(4 * fine, -(-3 * (fx + fy) // ONE))
        self.fx, self.fy = fx // self.steps, fy // self.steps
        film = 36 * ONE // (380 + 14 * min(pour["wind"], 50))
        cover = BLANKET * blanket // 100
        side = (WOOD if pour["forms"] == "wood" else 0) + (cover if pour["blanket"] == "all" else 0)
        top = (cover if pour["blanket"] != "none" else 0) if self.ground else side
        lost = lambda size, over: (  # noqa: E731
            3600 * 10**24 // (self.steps * holds * size * (film + over + size * 10**6 // (2 * CONDUCTS))))
        self.top, self.side = lost(self.dy, top), lost(self.dx, side) if wide else 0
        soil = CELL // fine
        through = self.dy * 10**6 // (2 * CONDUCTS) + soil * 10**6 // (2 * SOIL_CONDUCTS)
        self.out = 3600 * 10**24 // (self.steps * holds * self.dy * through)
        self.into = 3600 * 10**24 // (self.steps * SOIL_HOLDS * soil * through)
        self.fg = 3600 * SOIL_CONDUCTS * 10**18 // (SOIL_HOLDS * soil**2 * self.steps)


def solve(pour, mixed, fit, fine=1, hours=None, seen=None):
    """The hottest place of a pour, hour by hour in millionths of °C, until a day after its peak or for `hours`; and the
    concrete 3 inches behind the middle of its side. `seen` gets the cells of each hour: columns from the side to the
    middle, each from the top down."""
    heat, speed, blanket = fit
    s = Section(pour, mixed["holds"], blanket, fine)
    fast, done = speeds(mixed["energy"]), hardened(mixed["time"] * 100 // speed, mixed["shape"])
    rise, air, nx, ny, deep = mixed["rise"] * heat // 100, pour["air"], s.nx, s.ny, s.ny + s.below
    now = [[pour["placed"]] * ny + [pour["soil"]] * s.below for _ in range(nx)]
    ages, parts = [[0] * ny for _ in range(nx)], [[0] * ny for _ in range(nx)]
    curve, side = [], []
    behind = 76_200 - s.dx // 2  # from the middle of the outermost cell
    for hour in range(LONGEST + 1):
        if seen is not None:
            seen.append([column[:ny] for column in now])
        middle = now[nx - 1][:ny]
        if nx > 1:
            middle = [a + (a - b) // 8 for a, b in zip(middle, now[nx - 2])]
        curve.append(max(middle) if s.ground else middle[-1] + (middle[-1] - middle[-2]) // 8)
        if nx > 1:
            at = min(max(behind // s.dx, 0), nx - 2)
            row = ny // 2 if s.ground else ny - 1
            side.append(now[at][row] + (now[at + 1][row] - now[at][row]) * (behind - at * s.dx) // s.dx)
        if hours is not None and hour == hours:
            break
        if hours is None and hour >= 36 and max(curve) not in curve[-24:]:
            break
        for _ in range(s.steps):
            new = [column[:] for column in now]
            for x, column in enumerate(now):
                fresh, age, part = new[x], ages[x], parts[x]
                for y in range(ny):
                    age[y] += lookup(fast, column[y] - COLD * 10**6, 10**6) // s.steps
                    after = lookup(done, age[y], ONE)
                    fresh[y] += rise * (after - part[y]) // ONE
                    part[y] = after
                for y in range(ny - 1):
                    flow = s.fy * (column[y] - column[y + 1]) // ONE
                    fresh[y] -= flow
                    fresh[y + 1] += flow
                fresh[0] -= s.top * (column[0] - air) // ONE
                if s.ground:
                    fresh[ny - 1] -= s.out * (column[ny - 1] - column[ny]) // ONE
                    fresh[ny] += s.into * (column[ny - 1] - column[ny]) // ONE
                    for y in range(ny, deep - 1):
                        flow = s.fg * (column[y] - column[y + 1]) // ONE
                        fresh[y] -= flow
                        fresh[y + 1] += flow
                if x + 1 < nx:
                    for y in range(ny):
                        flow = s.fx * (column[y] - now[x + 1][y]) // ONE
                        fresh[y] -= flow
                        new[x + 1][y] += flow
            if nx > 1:
                for y in range(ny):
                    new[0][y] -= s.side * (now[0][y] - air) // ONE
            now = new
    return curve, side


def lossless(mixed, fit, placed, hours):
    """By how many tenths of a °F concrete warms in these hours if it loses no heat."""
    heat, speed, _ = fit
    fast, done = speeds(mixed["energy"]), hardened(mixed["time"] * 100 // speed, mixed["shape"])
    now, age, part = placed, 0, 0
    for _ in range(8 * hours):
        age += lookup(fast, now - COLD * 10**6, 10**6) // 8
        after = lookup(done, age, ONE)
        now += mixed["rise"] * heat // 100 * (after - part) // ONE
        part = after
    return half_up((now - placed) * 18, 10**6)


def peak(curve):
    """The peak in tenths of °F and the hour of it."""
    most = max(curve)
    return fahrenheit(most), curve.index(most)


def quick(pour):
    """The trade's quick rule: tenths of °F."""
    mix = pour["mix"]
    total = mix["cement"] + mix["ash"] + mix["slag"] + mix["fume"]
    part = 100 * mix["slag"]
    slag = 105 if part <= 20 * total else 100 if part <= 45 * total else 90 if part <= 65 * total else 80
    equal = 100 * mix["cement"] + slag * mix["slag"] + (80 if pour["lime"] > 15 * ONE // 100 else 50) * mix["ash"]
    return pour["placed_f"] + half_up(QUICK * (equal + 120 * mix["fume"]), 10_000)


# ---- the pours -------------------------------------------------------------------------------------------------------


def filled(mix):
    """The aggregate that fills a cubic yard with 5% air, in tenths of a pound. It is 2.62 times as heavy as water,
    cement 3.15, ash 2.4 and slag 2.9 times."""
    room = 25_650_000 - sum(mix[key] * 10**8 // heavy for key, heavy in
                            (("water", 62_400), ("cement", 196_560), ("ash", 149_760), ("slag", 180_960)))
    return room * 163_488 // 10**8


class Pour:
    """A row of pours.csv, in whole numbers."""

    def __init__(self, row, weather, analyses, usual):
        self.id, self.iowa, self.row = row["id"], row["report"] == "iowa-2014", row
        self.measured, self.sure = scaled(row["peak_f"], 10), row["at_least"] != "yes"
        self.hour = scaled(row["peak_h"], 10) if row["peak_h"] else None
        mix = {key: scaled(row[key], 10) for key in ("cement", "ash", "slag", "fume", "water", "aggregate")}
        lime = row["ash_lime_pct"] or "0"
        placed, ground = scaled(row["placed_f"], 10), row["ground_f"]
        air = scaled(weather["air_c"], 10) * 10**5
        self.asked = {
            "shape": row["shape"], "thick": scaled(row["thick_ft"], 100),
            "wide": scaled(row["wide_ft"], 100) if row["wide_ft"] else None, "forms": row["forms"],
            "blanket": row["blanket"], "placed_f": placed, "placed": celsius(placed), "air": air,
            "soil": celsius(scaled(ground, 10)) if ground else air, "wind": scaled(weather["wind_m_s"], 10), "mix": mix,
            "lime": scaled(CLASS_LIME.get(lime, lime), ONE) // 100,
        }
        self.mixed = hardening(mix, analyses.get(row["analysis"], usual), self.asked["lime"])
        ash = "class C" if self.asked["lime"] > 15 * ONE // 100 else "class F"
        few = {**mix, "cement": mix["cement"] + mix["fume"], "fume": 0}
        few["aggregate"] = filled(few)
        self.few = {**self.asked, "soil": air, "lime": scaled(CLASS_LIME[ash], ONE) // 100 if mix["ash"] else 0,
                    "blanket": "all" if row["blanket"] == "all" else "none", "mix": few}
        self.few_mixed = hardening(few, usual, self.few["lime"])


def pours():
    analyses, usual = cements()
    weather = {row["id"]: row for row in rows("weather.csv")}
    found = [Pour(row, weather[row["id"]], analyses, usual) for row in rows("pours.csv")]
    wind = half_up(sum(p.asked["wind"] for p in found), len(found))
    for p in found:
        p.few["wind"] = wind
    return found, usual, wind


def peak_of(job):
    pour, mixed, fit = job
    return peak(solve(pour, mixed, fit)[0])


def every(jobs):
    """The peaks of many pours, a few at a time."""
    with ProcessPoolExecutor(min(6, os.cpu_count() or 1)) as pool:
        return list(pool.map(peak_of, jobs, chunksize=16))


# ---- the checks ------------------------------------------------------------------------------------------------------


def error(found):
    """How far off a list in tenths is: the mean and the usual size."""
    return {"off": ten(half_up(sum(found), len(found))),
            "rms": ten(half_up(math.isqrt(400 * sum(e * e for e in found) // len(found)), 20))}


def groups(found, table):
    """The errors in Iowa and elsewhere, of those that there are."""
    return {name: error([e for p, e in zip(found, table) if p.sure and p.iowa == iowa and e is not None])
            for name, iowa in (("iowa", True), ("elsewhere", False))}


def correlation(xs, ys):
    """In hundredths."""
    n = len(xs)
    mx, my = sum(xs) / n, sum(ys) / n
    xy = sum((x - mx) * (y - my) for x, y in zip(xs, ys))
    return round(100 * xy / math.sqrt(sum((x - mx)**2 for x in xs) * sum((y - my)**2 for y in ys)))


def differences(job):
    """The largest difference between the middle and the side in tenths of °F: measured, and by the rule."""
    pour, mixed, fit, middle, side = job
    both = {h: int(a) - int(b) for h, (a, b) in enumerate(zip(middle.split(), side.split())) if "-" not in (a, b)}
    curve, face = solve(pour, mixed, fit, hours=max(both))
    return max(both.values()), max(half_up((a - b) * 18, 10**6) for a, b in zip(curve, face))


def check_difference(found, fit):
    curves = json.loads((FOLDER / "curves.json").read_text(encoding="utf-8"))
    jobs = [(p.asked, p.mixed, fit, curves[p.id]["middle"], curves[p.id]["side"]) for p in found
            if p.iowa and "side" in curves[p.id]]
    with ProcessPoolExecutor(min(6, os.cpu_count() or 1)) as pool:
        pairs = list(pool.map(differences, jobs))
    seen, worked = [a for a, _ in pairs], [b for _, b in pairs]
    mean = lambda values: ten(half_up(sum(values), len(values)))  # noqa: E731
    return {"pours": str(len(pairs)), "measured_mean": mean(seen), "measured_least": ten(min(seen)),
            "measured_most": ten(max(seen)), "worked_out_mean": mean(worked),
            "rms": error([b - a for a, b in pairs])["rms"], "correlation_percent": str(correlation(seen, worked)),
            "rms_if_always_the_mean": error([a - half_up(sum(seen), len(seen)) for a in seen])["rms"]}


def check_concreteworks(found, ways):
    """The program that engineers use, as the reports ran it for the same pours, beside this rule."""
    out = []
    for measured in (False, True):
        some = [(n, p) for n, p in enumerate(found)
                if p.sure and p.row["concreteworks_f"] and HEAT_MEASURED[p.row["report"]] == measured]
        out.append({"heat_measured": measured, "pours": str(len(some)),
                    "concreteworks": error([scaled(p.row["concreteworks_f"], 10) - p.measured for _, p in some]),
                    **{name: error([ways[name][n] - p.measured for n, p in some]) for name in ("told", "command")}})
    return out


def check_lossless(found, usual, fit):
    """Nine mixes that lost no heat, by the command and by the published equations; and the pours beside these."""
    listed, off = [], {"command": [], "published": []}
    for row in rows("lossless.csv"):
        mix = {key: 10 * int(row[key]) for key in ("cement", "ash", "slag", "water")} | {"fume": 0}
        mix["aggregate"] = filled(mix)
        mixed = hardening(mix, usual, scaled(CLASS_LIME["class F"], ONE) // 100 if mix["ash"] else 0)
        rise = {name: lossless(mixed, by, celsius(730), 24 * int(row["days"]))
                for name, by in (("command", fit), ("published", PUBLISHED))}
        for name, n in rise.items():
            off[name].append(n - 10 * int(row["rise_f"]))
        listed.append({"mix": row["mix"], **{f"{key}_lb": row[key] for key in ("cement", "ash", "slag", "water")},
                       "days": row["days"], "measured_rise_f": row["rise_f"],
                       **{f"{name}_rise_f": ten(n) for name, n in rise.items()}})
    timed = [p for p in found if p.sure and p.hour]
    over = lambda p, hours: (  # noqa: E731
        p.measured - p.asked["placed_f"] > lossless(p.mixed, PUBLISHED, p.asked["placed"], hours))
    pours_ = {"pours": str(len(timed)), "hotter_by_then": str(sum(over(p, half_up(p.hour, 10)) for p in timed)),
              "hotter_than_ever": str(sum(over(p, 24 * 28) for p in timed))}
    return {**{name: error(e) for name, e in off.items()}, "pours": pours_, "mixes": listed}


def check_limit(found, ways, hotter):
    """What each way would have said about the limit of 160 °F."""
    over = [p.measured > LIMIT for p in found]
    out = {"over": str(sum(over)), "under": str(len(over) - sum(over))}
    for name in ("told", "published", "quick"):
        said = [t + (hotter if name == "told" else 0) > LIMIT for t in ways[name]]
        out[name] = {"let_pass": str(sum(o and not s for o, s in zip(over, said))),
                     "held_back": str(sum(s and not o for o, s in zip(over, said)))}
    return out


def named(fit):
    return dict(zip(("heat", "speed", "blanket"), (str(n) for n in fit)))


def measures(pour):
    """The inputs of a pour that are set beside those of the others, in units of their last decimal."""
    mix = pour["mix"]
    total = mix["cement"] + mix["ash"] + mix["slag"]
    return {"thick_ft": pour["thick"], "cementitious_lb": half_up(total, 10),
            "ash_percent": half_up(100 * mix["ash"], total), "slag_percent": half_up(100 * mix["slag"], total),
            "water_ratio": half_up(100 * mix["water"], total), "placed_f": pour["placed_f"],
            "air_f": fahrenheit(pour["air"])}


def tested(found):
    """The least and the most of each input among the pours that count."""
    of = [measures(p.few) for p in found if p.sure]
    return [{"input": key, "least": decimal(min(m[key] for m in of), places),
             "most": decimal(max(m[key] for m in of), places)} for key, places in PLACES.items()]


def beyond(table, pour):
    """The inputs of a pour that lie outside of what was tried."""
    out = []
    for row, (key, asked) in zip(table["tested"], measures(pour).items()):
        unit = 10**PLACES[key]
        if not scaled(row["least"], unit) <= asked <= scaled(row["most"], unit):
            out.append({"input": key, "asked": decimal(asked, PLACES[key]), "least": row["least"], "most": row["most"]})
    return out


def build():
    found, usual, wind = pours()
    fits = list(itertools.product(HEATS, SPEEDS, BLANKETS))
    got = every([(p.asked, p.mixed, fit) for fit in fits for p in found])
    peaks = {fit: got[n * len(found):(n + 1) * len(found)] for n, fit in enumerate(fits)}
    off = {fit: [t - p.measured for (t, _), p in zip(of, found)] for fit, of in peaks.items()}
    late = {fit: [10 * h - p.hour if p.hour else None for (_, h), p in zip(of, found)] for fit, of in peaks.items()}

    def squares(fit, iowa):
        """Of the misses, in tenths of a °F; two hours count as much as one degree."""
        return sum(4 * e * e + (h or 0)**2 for e, h, p in zip(off[fit], late[fit], found)
                   if p.sure and iowa in (None, p.iowa))

    best = {name: min(fits, key=lambda fit: (squares(fit, iowa), fit)) for name, iowa in
            (("iowa", True), ("elsewhere", False), ("all", None))}
    other = [best["elsewhere"] if p.iowa else best["iowa"] for p in found]
    few = every([(p.few, p.few_mixed, fit) for p, fit in zip(found, other)]
                + [(p.few, p.few_mixed, best["all"]) for p in found])
    ways = {"told": [t for t, _ in few[:len(found)]], "told_in_full": [peaks[fit][n][0] for n, fit in enumerate(other)],
            "command": [t for t, _ in few[len(found):]], "published": [t for t, _ in peaks[PUBLISHED]],
            "quick": [quick(p.asked) for p in found]}
    rules = {name: [t - p.measured for t, p in zip(way, found)] for name, way in ways.items()}
    sure, ends = sum(p.sure for p in found), []
    for name, iowa in itertools.product(("told", "command"), (True, False)):
        more = sorted(-e for e, p in zip(rules[name], found) if p.sure and p.iowa == iowa)
        ends.append((more[len(more) // 10], more[-1 - len(more) // 10], more[-1]))
    cooler, hotter, worst = min(a for a, _, _ in ends), max(b for _, b, _ in ends), max(c for _, _, c in ends)
    most = math.isqrt(25 * squares(best["all"], None) // sure) + 10 * NEAR
    near = [fit for fit in fits if fit != best["all"] and 25 * squares(fit, None) <= most**2 * sure]
    hours = sorted(abs(10 * h - p.hour) for (_, h), p in zip(few[len(found):], found) if p.sure and p.hour)
    listed = [{"id": p.id, "state": p.row["state"], "what": p.row["what"], "placed_on": p.row["placed_on"],
               "measured_f": p.row["peak_f"], "at_least": not p.sure, "hour": p.row["peak_h"] or None,
               **{f"{name}_f": ten(ways[name][n]) for name in ("told", "command", "published", "quick")},
               "concreteworks_f": p.row["concreteworks_f"] and ten(scaled(p.row["concreteworks_f"], 10)) or None,
               "told_hour": str(few[n][1]), "report": p.row["report"], "read_from": p.row["read_from"]}
              for n, p in enumerate(found)]
    weather = {"files": {name: hashlib.sha256((ROOT / name).read_bytes()).hexdigest() for name in FILES}}
    table = {
        "schema": "twin-pour/1", "last_evidence_us": pt.micros(NOAA["captured_at"]), "credit": CREDIT,
        "sources": {"NOAA-GHCNH": {**NOAA, **weather}}, "reports": REPORTS, "rule": named(best["all"]),
        "usual_cement": {key: str(n) for key, n in usual.items()},
        "wind_m_s": ten(wind), "spread": {"cooler_f": ten(cooler), "hotter_f": ten(hotter), "worst_f": ten(worst)},
        "tested": tested(found),
        "checks": {
            "pours": str(len(found)), "judged": str(sure), "elsewhere": str(sum(not p.iowa for p in found)),
            "fits": [{"fitted_on": name, **named(fit), "peak": groups(found, off[fit]),
                      "hour": groups(found, late[fit])} for name, fit in best.items()],
            "hour": {"pours": str(len(hours)), "median": ten(hours[len(hours) // 2]), "most": ten(hours[-1])},
            "rules": [{"rule": name, **groups(found, of)} for name, of in rules.items()],
            "concreteworks": check_concreteworks(found, ways),
            "limit": check_limit(found, ways, hotter), "lossless": check_lossless(found, usual, best["all"]),
            "difference": check_difference(found, best["all"]), "left_out": LEFT_OUT,
        },
        "pours": listed,
    }
    asked = [question(table, args) for args in ASKED]
    spans = every([(q, mixed, fit) for q, mixed, _, _ in asked for fit in (best["all"], *near)])
    each = len(near) + 1
    table["checks"]["near"] = {
        "fits": [list(named(fit).values()) for fit in near],
        "answers_f": [[ten(min(t for t, _ in spans[n:n + each])), ten(max(t for t, _ in spans[n:n + each]))]
                      for n in range(0, len(spans), each)]}
    return table


# ---- the answers -----------------------------------------------------------------------------------------------------


def question(table, args):
    """The pour that `fconc twin pour` is asked about, how it hardens, the limit in tenths of °F, and the station."""
    mix = {key: 10 * int(args.get(key, "0")) for key in ("cement", "ash", "slag", "water")} | {"fume": 0}
    mix["aggregate"] = filled(mix)
    lime = scaled(CLASS_LIME["class " + args["ash-class"]], ONE) // 100 if mix["ash"] else 0
    if "plant" in args:
        weather = json.loads((ROOT / "archive/twin/weather.json").read_text(encoding="utf-8"))
        name = next(p["station"] for p in weather["plants"] if p["msha_id"] == args["plant"])
        month = next(s for s in weather["stations"] if s["station"] == name)["months"][int(args["month"]) - 1]
        air, wind = scaled(month["mean_c"], 10) * 10**5, scaled(month["wind_m_s"], 10)
    else:
        name = None
        air, wind = celsius(10 * int(args["air-f"])), scaled(table["wind_m_s"], 10)
    pour = {"shape": args["shape"], "thick": scaled(args["thick-ft"], 100),
            "wide": scaled(args["wide-ft"], 100) if "wide-ft" in args else None, "forms": args["forms"],
            "blanket": "all" if "blanket" in args else "none", "placed_f": 10 * int(args["placed-f"]),
            "placed": celsius(10 * int(args["placed-f"])), "air": air, "soil": air, "wind": wind, "mix": mix,
            "lime": lime}
    usual = {key: int(n) for key, n in table["usual_cement"].items()}
    return pour, hardening(mix, usual, lime), 10 * int(args.get("limit-f", LIMIT // 10)), name


def section(pour, mixed, blanket, seen):
    """The cells every six hours in °F, each hour in rows from the top down, and where their middles lie in feet."""
    s = Section(pour, mixed["holds"], blanket, 1)
    place = lambda size, many: [decimal(half_up((2 * i + 1) * size, 2 * FOOT), 2) for i in range(many)]  # noqa: E731
    return {"across_ft": place(s.dx, s.nx) if s.nx > 1 else None, "down_ft": place(s.dy, s.ny),
            "cells_f": [[[ten(fahrenheit(column[y])) for column in now] for y in range(s.ny)] for now in seen[::6]]}


def answer(table, args):
    """What `fconc twin pour` says about it."""
    pour, mixed, limit, station = question(table, args)
    fit = tuple(int(table["rule"][key]) for key in ("heat", "speed", "blanket"))
    seen = []
    curve, _ = solve(pour, mixed, fit, seen=seen)
    most, hour = peak(curve)
    hotter = scaled(table["spread"]["hotter_f"], 10)
    low, high = 31, 111  # whole °F: at 31 it is taken to pass, at 111 to fail
    while high - low > 1:
        middle = (low + high) // 2
        then = {**pour, "placed": celsius(10 * middle)}
        if peak(solve(then, mixed, fit)[0])[0] + hotter <= limit:
            low = middle
        else:
            high = middle
    mix = pour["mix"]
    asked = {"shape": pour["shape"], "thick_ft": decimal(pour["thick"], 2),
             "wide_ft": pour["wide"] and decimal(pour["wide"], 2), "forms": pour["forms"],
             "blanket": pour["blanket"] == "all", "cement_lb": str(mix["cement"] // 10),
             "ash_lb": str(mix["ash"] // 10), "ash_class": args.get("ash-class"),
             "slag_lb": str(mix["slag"] // 10), "water_lb": str(mix["water"] // 10),
             "aggregate_lb": str(half_up(mix["aggregate"], 10)), "placed_f": ten(pour["placed_f"]),
             "air_f": ten(fahrenheit(pour["air"])), "wind_m_s": ten(pour["wind"]), "station": station}
    tight = ten(peak(solve(pour, mixed, (*fit[:2], TIGHT))[0])[0]) if "blanket" in args else None
    return {"pour": asked, "peak_f": ten(most), "peak_hour": str(hour),
            "eight_of_ten_f": [ten(most + scaled(table["spread"]["cooler_f"], 10)), ten(most + hotter)],
            "tight_blanket_f": tight,
            "quick_rule_f": ten(quick(pour)), "limit_f": ten(limit), "place_at_most_f": str(low) if low > 31 else None,
            "beyond": beyond(table, pour), "curve_f": [ten(fahrenheit(t)) for t in curve[::6]],
            "section": section(pour, mixed, fit[2], seen) if "section" in args else None}


def answers(table):
    found = [{"args": [w for name, value in args.items() for w in (f"--{name}", value) if w is not None],
              "data": answer(table, args)} for args in ASKED]
    return ("[\n" + ",\n".join(json.dumps(a, ensure_ascii=False) for a in found) + "\n]\n").encode()


def encode(table):
    """One line for each pour, so that a change is easy to see."""
    parts = []
    for key, value in table.items():
        if key in ("pours", "tested"):
            lines = ",\n".join(json.dumps(r, ensure_ascii=False) for r in value)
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
    data, told_all = encode(table), answers(table)
    if args.write:
        TABLE.write_bytes(data)
        ANSWERS.write_bytes(told_all)
    elif not TABLE.exists() or TABLE.read_bytes() != data or ANSWERS.read_bytes() != told_all:
        print(f"{TABLE} or {ANSWERS.name} is not what the archived files give; see --write", file=sys.stderr)
        return 3
    print(f"{TABLE.relative_to(ROOT)}: {len(table['pours'])} pours, sha256 {hashlib.sha256(data).hexdigest()}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as why:
        print(why, file=sys.stderr)
        sys.exit(2)
