#!/usr/bin/env python3
"""A second implementation of `fconc yield causes`, and the simulated plants that test it (plan P2 §12.3).

    python3 -I tools/batch/causes.py --check     the stored fixtures follow from this script (the default)
    python3 -I tools/batch/causes.py --write     writes them
    python3 -I tools/batch/causes.py --rates     how often a planted fault is seen; about a minute on four cores

It counts in fractions, as the program does, and shares no code with it. A simulated plant knows the truth: how much
cement really went into each batch. The records hold only what its scales, its silo and its testers would show.
"""

import json
import random
import sys
from datetime import date, timedelta
from fractions import Fraction as F
from math import isqrt
from multiprocessing import Pool
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "fixtures/batch"

# NIST Handbook 44 (2026), 2.20, Table 6, Class III L: one division at a load of 500 divisions, two at 1,000.
LEGAL = F(2, 1000)
# What the density in a silo may be off and still count as right. The plan wants 3% found.
DENSE = F(2, 100)
# The least excess that NRMCA's quality survey asks its producers about.
DOSE = F(5, 1000)
# Meters at 0 rule water out only if the weight leaves room for no more than this, in gallons a cubic yard.
ROOM = 2
# 1% of the mixing water of an ordinary mix, about 33 gallons a cubic yard.
GALLONS = F(3, 10)
WATER_PCF = F(624, 10)
GALLONS_PER_FT3 = F(748052, 100000)

# Student's t for 99% between both limits, and the 90th percentile of chi-square, for 1 to 30 degrees of freedom and
# then for those named. Between two of them the lower one counts, which makes every range a little wider.
STEPS = [*range(1, 31), 40, 60, 100, 200]
T = """63.657 9.925 5.841 4.604 4.032 3.707 3.499 3.355 3.250 3.169 3.106 3.055 3.012 2.977 2.947 2.921 2.898 2.878
2.861 2.845 2.831 2.819 2.807 2.797 2.787 2.779 2.771 2.763 2.756 2.750 2.704 2.660 2.626 2.601"""
CHI = """2.706 4.605 6.251 7.779 9.236 10.645 12.017 13.362 14.684 15.987 17.275 18.549 19.812 21.064 22.307 23.542
24.769 25.989 27.204 28.412 29.615 30.813 32.007 33.196 34.382 35.563 36.741 37.916 39.087 40.256 51.805 74.397
118.498 226.021"""
T, CHI = ([F(word) for word in table.split()] for table in (T, CHI))
# A difference that is so many standard errors larger than the half of its range is mostly found: nine times in ten
# from 22 readings on, if their errors are independent.
MOSTLY = 2


class Refused(Exception):
    def __init__(self, code, what):
        super().__init__(f"{code}: {what}")
        self.code = code


def step(freedom):
    return max(at for at, least in enumerate(STEPS) if least <= freedom)


def half_away(value):
    whole = (2 * abs(value.numerator) + value.denominator) // (2 * value.denominator)
    return -whole if value < 0 else whole


def decimal(value, places):
    whole = half_away(value * 10**places)
    digits = f"{abs(whole):0{places + 1}d}"
    text = digits if places == 0 else f"{digits[:-places]}.{digits[-places:]}"
    return "-" + text if whole < 0 else text


def root(value):
    """The square root, never too small: ten decimals, the last one rounded up."""
    return F(isqrt(half_away(value * 10**20)) + 1, 10**10) if value > 0 else F(0)


def number(row, key):
    value = F(row[key])
    if not 0 <= value <= 10**7 or 1000 % value.denominator:
        raise Refused(190, f"{key} must be 0 to 10,000,000 with at most three decimals")
    return value


def given(row, key):
    return row.get(key) is not None


def seen(low, high, beyond):
    return "Above" if low > beyond else "Below" if high < -beyond else "No"


def patterns(readings):
    """What grows with the cement batched, and what follows the silo's own rise and fall, in one least-squares fit."""
    x, z, y = [F(0)], [F(0)], [number(readings[0], "stock_lb")]
    for row in readings[1:]:
        batched, other = number(row, "batched_lb"), number(row, "other_lb") if given(row, "other_lb") else 0
        x.append(x[-1] + number(row, "received_lb") - other - batched)
        z.append(z[-1] + batched)
        y.append(number(row, "stock_lb"))
    n = len(y)
    x, z, y = ([value - sum(values) / n for value in values] for values in (x, z, y))

    def dot(a, b):
        return sum((left * right for left, right in zip(a, b)), F(0))

    xx, zz, xz, xy, zy = dot(x, x), dot(z, z), dot(x, z), dot(x, y), dot(z, y)
    det = xx * zz - xz * xz
    if det == 0:
        return None
    p, q = (xy * zz - zy * xz) / det, (zy * xx - xy * xz) / det
    left = [c - p * a - q * b for a, b, c in zip(x, z, y)]
    squares = dot(left, left)
    variance = squares / (n - 3)
    # Errors that last leave fewer independent readings: n / widen. What a fit leaves over shows too little of it.
    lag = dot(left[1:], left) / squares if squares else F(0)
    lasting = min(max((lag * n + 3) / (n - 5), F(0)), F(19, 20))
    widen = (1 + lasting) / (1 - lasting)
    freedom = STEPS[step(max(2, min(n - 3, int(n / widen) - 1)))]
    t = T[step(freedom)]
    sp, sq = root(variance * widen * zz / det), root(variance * widen * xx / det)
    found = {"n": n, "freedom": freedom, "variance": variance, "lasting": lasting, "with_stock": None}
    # The scale showed 1 + b times what went in, so what grows with the batching is b of 1 + b. The silo's readings
    # show it in their own pounds, that is p times. Where they do not tell p, it is taken to be at most a quarter off.
    at, least, most = p, p - t * sp, p + t * sp
    if least < F(1, 2) or most > 2:
        at, least, most = (min(max(value, F(4, 5)), F(5, 4)) for value in (at, least, most))
    low, high = q - t * sq, q + t * sq
    parts = q / at, low / (most if low > 0 else least), high / (least if high > 0 else most)
    if parts[2] >= 1:
        return None
    share = [value / (1 - value) for value in parts]
    found["with_batching"] = [*share, seen(share[1], share[2], LEGAL), LEGAL + (t + MOSTLY) * sq / at]
    # The readings move by p where the book moves by 1, so the cement weighs 1 / p of what the readings take it for.
    if p - t * sp > F(1, 10):
        stock = [1 / value - 1 for value in (p, p + t * sp, p - t * sp)]
        found["with_stock"] = [*stock, seen(stock[1], stock[2], 0), (t + MOSTLY) * sp]
    return found


def scale_error(test):
    """The least and the most that the scale is off over the weights it is used for."""
    capacity, weights, error = (number(test, key) for key in ("capacity_lb", "test_weights_lb", "error_lb"))
    first, last = number(test, "batches_from_lb"), number(test, "batches_to_lb")
    points = [(number(p, "applied_lb"), number(p, "indicated_lb"), p.get("substitution_ref")) for p in test["points"]]
    rising = all(a[0] < b[0] and a[1] < b[1] for a, b in zip(points, points[1:]))
    backed = all(applied <= capacity and (applied <= weights or by) for applied, _, by in points)
    known = test["evidence"].strip() and capacity / 10 <= weights <= capacity
    if not (known and len(points) > 1 and rising and backed):
        raise Refused(110, "the test does not show a scale's error")
    if not 0 < first <= last or not points[0][0] <= first or not last <= points[-1][0]:
        raise Refused(110, "the test does not cover the batches")

    def shown(applied):
        for (a, i, _), (b, j, _) in zip(points, points[1:]):
            if a <= applied <= b:
                return i + (applied - a) * (j - i) / (b - a)
        raise AssertionError(applied)

    at = [first, last, *(applied for applied, _, _ in points if first < applied < last)]
    if any(shown(a) - error <= a / 2 for a in at):
        raise Refused(110, "the test leaves less than half of the weight")
    return min((shown(a) - error) / a - 1 for a in at), max((shown(a) + error) / a - 1 for a in at)


def density_error(drawn):
    moved = number(drawn, "before_lb") - number(drawn, "after_lb")
    unsure, weighed, error = (number(drawn, key) for key in ("reading_error_lb", "weighed_lb", "weighed_error_lb"))
    if not drawn["evidence"].strip() or moved <= unsure or weighed <= error:
        raise Refused(190, "a draw-down must take out more than its readings may be off")
    return (weighed - error) / (moved + unsure) - 1, (weighed + error) / (moved - unsure) - 1


def spread(values, beyond):
    """The mean, its 99% range, whether it is seen, and the least that would be."""
    n = len(values)
    mean = sum(values) / n
    error = root(sum((value - mean) ** 2 for value in values) / (n - 1) / n)
    t = T[step(n - 1)]
    low, high = mean - t * error, mean + t * error
    return [mean, low, high, seen(low, high, beyond), beyond + (t + MOSTLY) * error]


def extra_water(test):
    """Gallons a cubic yard beyond the batch, from the weight of the fresh concrete without its air."""
    if not given(test, "pcf"):
        return None
    solid = 1 - number(test, "air_percent") / 100
    if solid <= F(3, 4):
        raise Refused(190, "air_percent must be below 25")
    measured, batched = number(test, "pcf") / solid, number(test, "airfree_pcf")
    if min(measured, batched) <= 100:
        raise Refused(190, "concrete without its air weighs more than 100 lb a cubic foot")
    return 27 * solid * (batched - measured) / (measured - WATER_PCF) * GALLONS_PER_FT3


def by_day(rows):
    """The mean of each day. Tests of one day share its moisture test and its tester, so they count as one."""
    days = {}
    for day, value in rows:
        days.setdefault(day, []).append(value)
    return [sum(values) / len(values) for _, values in sorted(days.items())]


def water(tests):
    if not tests:
        return None
    ticket = {id(test): number(test, "ticket_gal_per_yd3") for test in tests}
    light = [(test["day"], extra_water(test) - ticket[id(test)]) for test in tests if given(test, "pcf")]
    read = [test for test in tests if given(test, "metered_gal_per_yd3")]
    if any(given(test, "metered_gal_per_yd3") != given(test, "metered_error_gal_per_yd3") for test in tests):
        raise Refused(2, "a count of the meter needs its error, and an error its count")
    metered = [
        (number(test, "metered_gal_per_yd3") - ticket[id(test)], number(test, "metered_error_gal_per_yd3"))
        for test in read
    ]
    rest = [
        (test["day"], extra_water(test) - number(test, "metered_gal_per_yd3")) for test in read if given(test, "pcf")
    ]
    light, rest = by_day(light), by_day(rest)
    return {
        "weighed": spread(light, GALLONS) if len(light) > 2 else None,
        "metered": [value for value, _ in metered],
        "over": sum(value - error > GALLONS for value, error in metered),
        "clean": sum(value + error <= GALLONS for value, error in metered),
        "rest": spread(rest, GALLONS) if len(rest) > 2 else None,
    }


def states(found, scale, twice, density, dosed, wet, coarse):
    """The state of each cause: what was measured decides, and a pattern alone never does."""
    out = {}
    batching = found and found["with_batching"]
    stock = found and found["with_stock"]
    moved = batching and batching[3] != "No"
    if scale:
        off = seen(*scale, LEGAL) != "No"
        within = -LEGAL <= scale[0] and scale[1] <= LEGAL
        out["scale"] = "Shown" if off else "RuledOut" if within else "Indeterminate"
        rest = batching and (batching[1] - scale[1], batching[2] - scale[0])
        left = rest and seen(*rest, LEGAL) != "No"
        out["deliveries_or_losses"] = "Unknown" if not rest else "Indeterminate" if left else "NotSeen"
        # One test speaks for its day. Over the period the scale was somewhere between it and what the readings say.
        if twice:
            over = scale
        else:
            over = batching and (min(scale[0], batching[1]), max(scale[1], batching[2]))
        if out["scale"] == "RuledOut" and not (over and -LEGAL <= over[0] and over[1] <= LEGAL):
            out["scale"] = "Indeterminate"
    else:
        out["scale"] = "Unknown" if not batching else "Indeterminate" if moved else "NotSeen"
        out["deliveries_or_losses"] = out["scale"]
    if density and -DENSE <= density[0] and density[1] <= DENSE:
        out["silo"] = "RuledOut"
    elif density and seen(*density, 0) != "No" and abs(sum(density)) > 2 * DENSE:
        out["silo"] = "Shown"
    else:
        out["silo"] = "Unknown" if not stock else "Indeterminate" if stock[3] != "No" else "NotSeen"
    if coarse:
        # KILL-CONS-1: readings this coarse can neither show a difference nor its absence.
        for cause in ("deliveries_or_losses", "silo") if scale else ("scale", "deliveries_or_losses", "silo"):
            out[cause] = out[cause] if out[cause] in ("Shown", "RuledOut") else "Unknown"
    true = None
    if scale and not over:
        out["dosing"] = "Indeterminate"
    elif scale:
        true = tuple(sorted(dosed / (1 + error) - 1 for error in over))
        within = -DOSE <= true[0] and true[1] <= DOSE
        out["dosing"] = "Shown" if seen(*true, DOSE) != "No" else "RuledOut" if within else "Indeterminate"
    else:
        # Either the scale is right, or it carries the whole difference that grows with the batching.
        off = [F(0), *(batching[1:3] if moved and not coarse else [])]
        beyond = any(abs(dosed / (1 + error) - 1) > DOSE for error in off)
        out["dosing"] = "Indeterminate" if beyond else "Unknown" if coarse or not batching else "NotSeen"
    if not wet:
        out["field_water"] = "Unknown"
        return out, true
    lighter, unmetered = (bool(wet[key]) and wet[key][3] == "Above" for key in ("weighed", "rest"))
    if wet["over"]:
        out["field_water"] = "Shown"
    elif wet["clean"] == wet["tests"] and wet["rest"] and not unmetered and wet["rest"][2] <= ROOM:
        out["field_water"] = "RuledOut"
    elif lighter or unmetered:
        out["field_water"] = "Indeterminate"
    else:
        told = wet["weighed"] or len(wet["metered"]) == wet["tests"]
        out["field_water"] = "NotSeen" if told else "Unknown"
    return out, true


def percent(value):
    return decimal(value * 100, 2)


def causes(doc):
    """The parts of the program's answer that hold numbers and states, in its words."""
    readings = doc["readings"]
    days = [date.fromisoformat(row["day"]) for row in readings]
    if not 8 <= len(readings) <= 400 or any(a >= b for a, b in zip(days, days[1:])):
        raise Refused(190, "8 to 400 readings on rising days")
    moved = ("received_lb", "other_lb", "batched_lb", "designed_lb")
    sums = {key: sum(F(row[key]) for row in readings[1:] if given(row, key)) for key in moved}
    change = F(readings[-1]["stock_lb"]) - F(readings[0]["stock_lb"])
    used = sums["received_lb"] - sums["other_lb"] - change
    if sums["batched_lb"] <= 0 or sums["designed_lb"] <= 0 or used <= 0:
        raise Refused(190, "no cement was used")
    found = patterns(readings)
    measured = [doc[key] for key in ("scale_test", "draw_down") if doc.get(key)] + (doc.get("fresh_tests") or [])
    at = [row["day"] for row in measured]
    twice = bool(doc.get("scale_test")) and doc["scale_test"].get("same_on")
    if twice:
        at.append(twice)
        apart = abs(date.fromisoformat(twice) - date.fromisoformat(doc["scale_test"]["day"]))
        if 5 * apart < 4 * (days[-1] - days[0]):
            raise Refused(171, "the two days of the scale's tests lie too close together")
    if any(not days[0] <= date.fromisoformat(day) <= days[-1] for day in at):
        raise Refused(171, "a test lies outside of the readings' days")
    if doc.get("scale_test") and doc["scale_test"]["adjusted_in_period"]:
        raise Refused(171, "the scale was adjusted within the period")
    scale = scale_error(doc["scale_test"]) if doc.get("scale_test") else None
    density = density_error(doc["draw_down"]) if doc.get("draw_down") else None
    wet = water(doc.get("fresh_tests"))
    if wet:
        wet["tests"] = len(doc["fresh_tests"])
    rule = None
    if found:
        month = used / (days[-1] - days[0]).days * 30
        noise = root(2 * found["variance"])
        at = step(found["freedom"])
        surely = noise * root(STEPS[at] / CHI[at])
        rule = {"noise_percent": percent(noise / month), "at_least_percent": percent(surely / month),
                "attribution": "refused" if surely / month > F(1, 100) else "allowed"}
    coarse = bool(rule) and rule["attribution"] == "refused"
    state, true = states(found, scale, twice, density, sums["batched_lb"] / sums["designed_lb"], wet, coarse)
    price = doc.get("cement_usd_per_ton")

    def told(row):
        return row and {"percent": percent(row[0]), "low": percent(row[1]), "high": percent(row[2]), "seen": row[3],
                        "least_percent": percent(row[4])}

    def gallons(row):
        return row and {"gal_per_yd3": decimal(row[0], 1), "low": decimal(row[1], 1), "high": decimal(row[2], 1),
                        "seen": row[3], "least_gal_per_yd3": decimal(row[4], 1)}

    excess = used - sums["designed_lb"]
    return {
        "period": {"from": readings[0]["day"], "to": readings[-1]["day"], "days": str((days[-1] - days[0]).days),
                   "readings": str(len(readings))},
        "totals": {
            **{key: decimal(value, 0) for key, value in sums.items()},
            "stock_change_lb": decimal(change, 0),
            "used_lb": decimal(used, 0),
            "batched_less_used_lb": decimal(sums["batched_lb"] - used, 0),
            "used_less_designed_lb": decimal(excess, 0),
            "used_less_designed_usd": decimal(excess * F(price) / 2000, 0) if price else None,
        },
        "readings": found and {
            "error_lb": decimal(root(found["variance"]), 0), "lasting": decimal(found["lasting"], 2),
        },
        "with_batching": told(found and found["with_batching"]),
        "with_stock": told(found and found["with_stock"]),
        "scale_test": scale and {"low": percent(scale[0]), "high": percent(scale[1])},
        "draw_down": density and {"low": percent(density[0]), "high": percent(density[1])},
        "dosing": {"batched_percent": percent(sums["batched_lb"] / sums["designed_lb"] - 1),
                   "low": true and percent(true[0]), "high": true and percent(true[1])},
        "water": wet and {
            "tests": str(wet["tests"]),
            "by_weight": gallons(wet["weighed"]),
            "metered_loads": str(len(wet["metered"])),
            "loads_over": str(wet["over"]),
            "metered_gal_per_yd3": decimal(sum(wet["metered"]) / len(wet["metered"]), 1) if wet["metered"] else None,
            "not_metered": gallons(wet["rest"]),
        },
        "noise_rule": rule,
        "causes": state,
    }


# A simulated plant.

MIXES = [("3000 psi", 470, "153.9"), ("4000 psi", 564, "154.6"), ("5000 psi", 660, "155.0")]


def plant(seed, days=43, silo=376_000, reading=0.01, scale=0.0, density=0.0, dose=0.0, short=0.0, field=0.0,
          yards=200, tests=0, test=False, twice=False, drawn=False, meter=False, lasting=0.0, pack=0.0, drift=0.0,
          until=None):
    """The records of one plant and silo over so many readings, a working day apart.

    `scale`: what the batch scale shows above the truth, as a share. `density`: what the cement in the silo weighs
    above what the readings take it for. `dose`: what the batcher asks for above the design. `short`: what the
    deliveries lack of their tickets. `field`: gallons a cubic yard that go in on the site and stand on no ticket.
    `lasting`: how much of a reading's error is still there on the next working day. `pack`: how much denser the cement
    lies in a full silo than in an empty one. `drift`: how far the level sensor wanders in 30 days, as a share of the
    silo. `until`: the reading from which on the scale is right again, without anybody having touched it.
    `test`, `twice`: the scale is tested, and once more a month later. `drawn`: a full silo is run almost empty on a
    Saturday over a truck scale. `meter`: the trucks count their water.
    """
    rng = random.Random(f"yield-causes/{seed}")
    day = begin = date(2026, 9, 1)
    true, truck, error, out, doc_drawn = 0.6 * silo, 54_000, None, 0, None

    def level():
        return true / (1 + density) / (1 + pack * (true / silo - 0.6))

    def read():
        nonlocal error
        fresh = rng.gauss(0, reading * silo)
        error = fresh if error is None else lasting * error + (1 - lasting**2) ** 0.5 * fresh
        return max(0, level() + error + drift * silo * (day - begin).days / 30)

    readings = [{"day": day.isoformat(), "stock_lb": f"{read():.0f}"}]
    fresh = []
    while len(readings) < days:
        day += timedelta(1)
        if drawn and day == date(2026, 9, 26):
            # Two careful readings and a truck scale.
            before, out = level() + rng.gauss(0, 800), true - 0.05 * silo
            true -= out
            after, out = level() + rng.gauss(0, 800), out * (1 + rng.gauss(0, 0.0007))
            doc_drawn = {
                "day": day.isoformat(), "evidence": "silo run down over the truck scale",
                "before_lb": f"{before:.0f}", "after_lb": f"{after:.0f}", "reading_error_lb": "3000",
                "weighed_lb": f"{out:.0f}",
                "weighed_error_lb": f"{0.002 * out:.0f}",
            }
        if day.weekday() > 4:
            continue
        shown = real = asked = 0.0
        off = scale if until is None or len(readings) < until else 0.0
        moist = rng.gauss(0, 1.0)  # what the day's moisture test misses, in gallons a cubic yard
        for load in range(max(1, round(rng.gauss(yards / 9, yards / 30)))):
            name, cement, airfree = rng.choice(MIXES)
            target = 9 * cement * (1 + dose)
            own = target * (1 + rng.gauss(0, 0.004))
            asked, shown, real = asked + 9 * cement, shown + own, real + own / (1 + off)
            if load < tests:
                air = rng.uniform(4, 7)
                more = moist + field * (2 if rng.random() < 0.5 else 0)
                feet = more / 7.48052 / (27 * (1 - air / 100))
                solid = (float(airfree) + 62.4 * feet) / (1 + feet)
                row = {"day": day.isoformat(), "load": f"{day:%m%d}-{load + 1}", "ticket_gal_per_yd3": "0",
                       "pcf": f"{solid * (1 - air / 100) + rng.gauss(0, 0.65):.1f}",
                       "air_percent": f"{air + rng.gauss(0, 0.28):.1f}", "airfree_pcf": airfree}
                if meter:
                    row["metered_gal_per_yd3"] = f"{more - moist:.1f}"
                    row["metered_error_gal_per_yd3"] = "0.1"
                fresh.append(row)
        trucks = 0
        aim = rng.uniform(0.35, 0.9) * silo
        if drawn and day == date(2026, 9, 25):
            aim = 0.85 * silo
        while true - real + trucks * truck < aim:
            trucks += 1
        true += sum(truck * (1 - short) * (1 + rng.gauss(0, 0.0005)) for _ in range(trucks)) - real
        readings.append({"day": day.isoformat(), "stock_lb": f"{read():.0f}", "received_lb": str(trucks * truck),
                         "batched_lb": f"{shown:.0f}", "designed_lb": f"{asked:.0f}"})
        if out:
            readings[-1]["other_lb"], out = f"{out:.0f}", 0
    doc = {"schema": "fconc.yield.causes.v1", "plant": "plant-A", "silo": "cement-1", "batch_scale": "hopper-1",
           "readings": readings}
    if test:
        doc["scale_test"] = {
            "day": "2026-09-08", "evidence": "test weights and substitution", "adjusted_in_period": False,
            **({"same_on": day.isoformat()} if twice else {}), "capacity_lb": "10000",
            "test_weights_lb": "1000", "error_lb": "2", "batches_from_lb": "4000", "batches_to_lb": "6200",
            "points": [
                {"applied_lb": str(w), "indicated_lb": f"{w * (1 + scale) + (w > 0) * rng.uniform(-1.5, 1.5):.0f}",
                 **({"substitution_ref": f"step {w // 1000}"} if w > 1000 else {})}
                for w in range(0, 8001, 1000)
            ],
        }
    if doc_drawn:
        doc["draw_down"] = doc_drawn
    if fresh:
        doc["fresh_tests"] = fresh
    return doc


# What is planted, and what must come out for the scale, the deliveries, the silo, the dosing and the field water:
# Shown, RuledOut, Indeterminate, NotSeen or Unknown. A hyphen stands where chance decides.
CASES = [
    ("nothing", "NNNNU", dict()),
    ("scale +0.7%", "II-I-", dict(scale=0.007)),
    ("scale +0.7%, tested", "SN---", dict(scale=0.007, test=True)),
    ("scale -0.7%", "II---", dict(scale=-0.007)),
    ("scale -0.7%, tested", "SN---", dict(scale=-0.007, test=True)),
    ("deliveries 0.7% short", "II---", dict(short=0.007)),
    ("deliveries 1.2% short, drawn down", "I--I-", dict(short=0.012, drawn=True)),
    ("deliveries 0.7% short, tested", "II-I-", dict(short=0.007, test=True)),
    ("the same, tested twice", "RI-R-", dict(short=0.007, test=True, twice=True)),
    ("silo -3%", "N-I--", dict(density=-0.03, days=85, reading=0.005)),
    ("silo -3%, drawn down", "N-S--", dict(density=-0.03, drawn=True)),
    ("silo as assumed, drawn down", "N-R--", dict(drawn=True)),
    ("scale +0.7%, cement a third lighter", "III--", dict(scale=0.007, density=-0.33, reading=0.005)),
    ("overbatching 1%", "N--I-", dict(dose=0.01)),
    ("overbatching 1%, tested", "---S-", dict(dose=0.01, test=True)),
    ("overbatching 1%, tested twice", "R--S-", dict(dose=0.01, test=True, twice=True)),
    ("scale +0.7% and 0.7% more asked", "S--R-", dict(scale=0.007, dose=0.007, test=True)),
    ("field water 2 gal", "----I", dict(field=2.0, tests=2)),
    ("field water 2 gal, metered", "----S", dict(field=2.0, tests=2, meter=True)),
    ("no field water, metered", "----R", dict(tests=2, meter=True)),
    ("coarse readings", "UUUU-", dict(reading=0.15, days=22)),
]
CAUSES = ("scale", "deliveries_or_losses", "silo", "dosing", "field_water")
STATES = {state[0]: state for state in ("Shown", "RuledOut", "Indeterminate", "NotSeen", "Unknown")}
STORED = [
    (name, kw, {cause: STATES[letter] for cause, letter in zip(CAUSES, told) if letter != "-"})
    for name, told, kw in CASES
]


def wrong(state, want):
    return {cause: state[cause] for cause, right in want.items() if state[cause] != right}


def stored():
    """The fixtures: one plant's story in two files, and a drawn plant for each fault."""
    settled = plant("story", days=43, scale=-0.007, dose=0.004, test=True, tests=1, meter=True, field=0.7)
    settled["cement_usd_per_ton"] = "150"
    open_ = {key: value for key, value in settled.items() if key != "scale_test"}
    open_["fresh_tests"] = [
        {key: value for key, value in row.items() if not key.startswith("metered_")} for row in settled["fresh_tests"]
    ]
    drawn = []
    for name, kw, want in STORED:
        doc = plant(name, **kw)
        answer = causes(doc)
        off = wrong(answer["causes"], want)
        if off:
            raise SystemExit(f"{name}: {off} instead of {want}")
        drawn.append({"planted": name, "input": doc, "answer": answer})
    files = {
        "causes.json": open_, "causes_settled.json": settled, "causes_answer.json": [causes(open_), causes(settled)],
    }
    out = {name: json.dumps(value, indent=1) + "\n" for name, value in files.items()}
    out["causes_drawn.json"] = "[\n" + ",\n".join(json.dumps(row, separators=(",", ":")) for row in drawn) + "\n]\n"
    return out


def planted(kw):
    """The causes that are there, beyond what counts as right."""
    dosing = (1 + kw.get("dose", 0)) / (1 + kw.get("scale", 0)) - 1
    there = (kw.get("scale", 0), kw.get("short", 0), kw.get("density", 0), abs(dosing) > DOSE, kw.get("field", 0))
    return {cause for cause, here in zip(CAUSES, there) if here}


def one(job):
    """The states, and both patterns with whether their ranges miss the truth, of one plant."""
    seed, kw = job
    doc = plant(seed, **kw)
    found, state = patterns(doc["readings"]), causes(doc)["causes"]
    scale, short, density = (F(str(kw.get(key, 0))) for key in ("scale", "short", "density"))
    truth = scale - short * (1 + scale), (1 + density) / (1 - short) - 1
    rows = [found[key] for key in ("with_batching", "with_stock")]
    return state, [bool(row) and row[3] for row in rows], [
        bool(row) and not row[1] <= true <= row[2] for row, true in zip(rows, truth)
    ]


def rates(runs=200):
    with Pool(4) as pool:
        def share(jobs, count):
            got = pool.map(one, jobs, chunksize=10)
            return [sum(map(bool, column)) / len(got) for column in zip(*map(count, got))]

        print(f"{runs} plants each: how often the right state comes out, and one that is false")
        for name, kw, want in STORED:
            there = planted(kw)
            right, false = share([(f"rates/{name}/{run}", kw) for run in range(runs)], lambda got: (
                not wrong(got[0], want),
                any(value == ("RuledOut" if cause in there else "Shown") for cause, value in got[0].items()),
            ))
            print(f"  {name:36s} {right:4.0%}   {false:.1%}", flush=True)
        print("nothing is wrong, but the readings behave badly: how often a pattern is seen (scale, silo), and how")
        print("often its range misses the truth", flush=True)
        small = {"silo": 120_000, "yards": 50}
        for name, kw in (
            ("errors do not last", {}), ("an error halves in a day", {"lasting": 0.5}),
            ("four fifths are left", {"lasting": 0.8}), ("the same, 22 readings", {"lasting": 0.8, "days": 22}),
            ("nine tenths, 22 readings", {"lasting": 0.9, "days": 22}),
            ("  and a small plant", {"lasting": 0.9, "days": 22, **small}),
            ("packs a tenth denser when full", {"pack": 0.1}),
            ("a fifth, and errors last", {"pack": 0.2, "lasting": 0.5}),
            ("the sensor drifts 1% a month", {"drift": 0.01}), ("it drifts 3% a month", {"drift": 0.03}),
        ):
            row = share([(f"hard/{name}/{run}", kw) for run in range(runs)],
                        lambda got: (got[1][0] != "No", got[1][1] not in ("No", False), *got[2]))
            print(f"  {name:32s} " + "  ".join(f"{value:6.1%}" for value in row))
        print("a scale off by 0.7%, or cement 3% lighter, is noticed: by readings, and by their error in % of the silo")
        print("       200 yd3 a day, silo of 376,000 lb        80 yd3 a day")
        for days in (22, 43, 64, 127):
            row = []
            for kw in ({"reading": 0.01}, {"reading": 0.02}, {"reading": 0.03}, {"yards": 80}):
                for fault, at in (({"scale": 0.007}, 0), ({"density": -0.03}, 1)):
                    jobs = [(f"power/{run}", {**kw, **fault, "days": days}) for run in range(runs // 3)]
                    row += share(jobs, lambda got: [got[1][at] not in ("No", False)])
            print(f"  {days:3d}  " + "   ".join(f"{a:4.0%} {b:4.0%}" for a, b in zip(row[::2], row[1::2])))


def main():
    words = sys.argv[1:]
    if words == ["--rates"]:
        return rates()
    if words not in ([], ["--check"], ["--write"]):
        raise SystemExit(__doc__)
    for name, text in stored().items():
        path = FIXTURES / name
        if words == ["--write"]:
            path.write_text(text)
        elif not path.is_file() or path.read_text() != text:
            raise SystemExit(f"{path.relative_to(ROOT)} differs from what this script makes")
    print("fixtures/batch/causes*.json follow from tools/batch/causes.py")


if __name__ == "__main__":
    main()
