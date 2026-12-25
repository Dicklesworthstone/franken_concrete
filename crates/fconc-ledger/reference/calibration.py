#!/usr/bin/env python3
"""Do forecasts hold what they promise? The reference for `forecast_registry::calibration` (plan §10.3, ADR-FCST-07).

    python3 -I calibration.py FILE...       one report a line for FMT-CALIBRATION-IN-2 files, as `forecast calibration`

A forecast that gives an 80% range should hold the outcome in 80% of cases, and one that names the level below which
half of the outcomes fall should have half of them there. Outcomes come in periods: those of one period may go together
(one recession hits every plant), so a period counts once, by its share.

- One outcome a period: the exact interval of Clopper and Pearson, on whole numbers. It holds for one reading at a
  number of periods that was fixed in advance. Read again after every period, it errs far more often.
- Otherwise a stake is bet, period after period, against each possible true share. A share against which the stake ever
  grows 2/alpha times is ruled out. That holds at every moment, and however the outcomes of a period go together
  (Waudby-Smith and Ramdas, "Estimating means of bounded random variables by betting", 2024).
- A quantile at level p promises two things: at most p of the outcomes lie below it, and at least p at or below it. Only
  forecasts with steps, where outcomes can hit the quantile, have a gap between the two.
- The whole is judged and each registered stratum too, since a rule can be right on average and wrong where it matters.
  Half of the allowed error goes to the whole and half to the strata, in equal parts. The whole counts even where every
  stratum passes, because each stratum alone may be too thin to show what all of them show together. Within a row half
  goes to the range and half to the quantiles.
- A monitor bets against the promise alone. It keeps part of its stake back for every later start, so a fault that
  begins after many good periods is not hidden by what the good ones cost. It gives a false alarm with a chance of at
  most its budget, however long it runs. Each bet is fixed by what was known when its period's forecasts were made.
  Where periods overlap, the bound rests on the caller's word that they are independent.
- Periods count in the order in which their forecasts were made, up to the first that is still open. Counting outcomes
  as they come in would show the quick ones first, and bad news is often slow.
- Losses are compared with a baseline's by their mean difference and its standard error (Newey and West). That is a
  description and no test: only a lane's registered test decides on skill.

All arithmetic is in whole numbers, and every rounding goes against the bettor. Shares are in millionths. Chances of
error, widths and losses are in millionths of a millionth.
"""

import json
import math
import sys
from fractions import Fraction

UNIT = 1_000_000
CERTAIN = 1_000_000_000_000  # a chance of 1
START = 1_000_000_000_000
MOST = START * START  # a stake is cut off here, which only takes from it
BOLD = 500_000  # the most of a stake that one bet can lose
LARGEST = 100 * UNIT  # the largest bet, for promises next to 0 or 1
STEADY = 12  # a monitor's bets stop shrinking after so many periods
GRID = 100  # the ends of an interval are given to 0.0001
LN2 = 693_147
RANK = {"Calibrated": 0, "InsufficientEvidence": 1, "Miscalibrated": 2}


def ln(n):
    """The natural logarithm of a whole number from 1, in millionths, rounded down by at most a few."""
    whole = n.bit_length() - 1
    x, part = (n << 40) >> whole, 0  # from 1 to 2, with 40 bits behind the point
    for bit in range(1, 21):
        x = x * x >> 40
        if x >= 2 << 40:
            x >>= 1
            part += 1 << 20 - bit
    return ((whole << 20) + part) * LN2 >> 20


class Bettor:
    """How much to bet, from the shares that are known so far."""

    def __init__(self, alpha):
        self.log = ln(2 * CERTAIN) - ln(alpha)
        self.n, self.total, self.spread = 0, UNIT // 2, UNIT * UNIT // 4

    def learns(self, share):
        self.n += 1
        self.total += share
        self.spread += (share - self.total // (self.n + 1)) ** 2

    def bet(self, turn):
        """For the `turn`-th period, from 1."""
        spread = max(1, self.spread // (self.n + 1))
        return math.isqrt(2 * self.log * UNIT**4 // (spread * turn * ln(turn + 1)))


def bets(rows, alpha, steady=10**9):
    """[(bet, share below rounded down, share at or below rounded up)] for rows of (issued, resolved, low, high, of)."""
    out, bettor, open_ones = [], Bettor(alpha), []
    for turn, (issued, resolved, low, high, of) in enumerate(rows, 1):
        for known in [p for p in open_ones if p[0] <= issued]:
            open_ones.remove(known)
            bettor.learns(known[1])
        out.append((bettor.bet(min(turn, steady)), low * UNIT // of, -(-high * UNIT // of)))
        open_ones.append((resolved, (low + high) * UNIT // (2 * of)))
        open_ones.sort()
    return out


def after(stake, bet, gain, loss):
    """A stake after one more bet that gains `gain` for each unit and can lose at most `loss`."""
    size = min(bet, LARGEST, BOLD * UNIT // loss if loss else LARGEST)
    return min(MOST, stake * (UNIT * UNIT + size * gain) // (UNIT * UNIT))


def highest(placed, share, side):
    """The most that a stake against `share` reaches, betting that the truth is above (1) or below (-1) it."""
    stake = top = START
    for bet, low, high in placed:
        stake = after(stake, bet, low - share, share) if side > 0 else after(stake, bet, share - high, UNIT - share)
        top = max(top, stake)
    return top


def tail(n, k, share, side):
    """The chance of k or more (1), or of k or fewer (-1), of n outcomes when each comes with a chance of `share`."""
    p = Fraction(share, UNIT)
    ks = range(k, n + 1) if side > 0 else range(k + 1)
    return sum(math.comb(n, j) * p**j * (1 - p) ** (n - j) for j in ks)


def judge(rows, alpha, exact):
    """Whether a share is ruled out on a side: (share, side) -> bool."""
    if exact:
        n, low, high = len(rows), sum(r[2] for r in rows), sum(r[3] for r in rows)
        return lambda share, side: 2 * CERTAIN * tail(n, low if side > 0 else high, share, side) <= alpha
    placed = bets(rows, alpha)
    return lambda share, side: highest(placed, share, side) * alpha >= 2 * CERTAIN * START


def interval(out):
    """(low, high) in millionths: the outermost shares on the grid that `out(share, side)` leaves, rounded outwards.

    None if it leaves none: the share changed too much for any one share to fit every period.
    """
    steps = UNIT // GRID
    low, high = 0, steps  # ruled out from below up to `low`; `out` is monotone
    if out(0, 1):
        a, b = 0, steps
        while b - a > 1:
            mid = (a + b) // 2
            a, b = (mid, b) if out(mid * GRID, 1) else (a, mid)
        low = a
    if out(UNIT, -1):
        a, b = 0, steps
        while b - a > 1:
            mid = (a + b) // 2
            a, b = (a, mid) if out(mid * GRID, -1) else (mid, b)
        high = b
    return (low * GRID, high * GRID) if low < high else None


def part(rows, exact, share, alpha, split, least, faults):
    """One promised share. `alpha` is the error of its interval, `split` its part of what the report may err."""
    usual, careful = judge(rows, alpha, exact), judge(rows, split, exact)
    above, below = careful(share, 1), careful(share, -1)
    if above or below:
        verdict = "Miscalibrated"
    elif len(rows) >= least and not usual(share, 1) and not usual(share, -1):
        verdict = "Calibrated"
    else:
        verdict = "InsufficientEvidence"
    fault = "Unsteady" if above and below else faults[0] if above else faults[1] if below else None
    return {"verdict": verdict, "fault": fault, "interval": interval(usual)}


def counted(periods):
    """Those before the first that is still open."""
    return periods[:next((n for n, p in enumerate(periods) if p["resolved"] is None), len(periods))]


def between(cell, a, b):
    """How many outcomes lie strictly between two quantiles, and how many if those on the two count as well."""
    return max(0, cell["under"][b] - cell["up_to"][a]), cell["up_to"][b] - cell["under"][a]


def lines(promise, cell):
    """[(share, outcomes below, outcomes at or below, outcomes)]: the range first, then each quantile.

    A range between two quantiles promises at most its share strictly inside, and at least its share with its ends.
    """
    inside = between(cell, 0, -1) if promise["quantiles"] else (cell["held"],) * 2
    return [(promise["level"], *inside, cell["of"])] + [
        (q, under, up_to, cell["of"]) for q, under, up_to in zip(promise["quantiles"], cell["under"], cell["up_to"])]


def row_of(promise, periods, alpha, split, least):
    """One row of the report, for periods of (issued, resolved, one cell)."""
    used, exact = counted(periods), all(p["cell"]["of"] == 1 for p in periods)
    ks = len(promise["quantiles"])
    table = [lines(promise, p["cell"]) for p in used]
    parts = []
    for n, share in enumerate([promise["level"], *promise["quantiles"]]):
        rows = [(p["issued"], p["resolved"], *line[n][1:]) for p, line in zip(used, table)]
        own = split if not ks else split // 2 if n == 0 else split // (2 * ks)
        parts.append(part(rows, exact, share, alpha, own, least,
                          ("TooHigh", "TooLow") if n else ("TooWide", "TooNarrow")))
    cells = [p["cell"] for p in used]
    return {
        "verdict": max((p["verdict"] for p in parts), key=RANK.get),
        "periods": len(used), "open": len(periods) - len(used), "outcomes": sum(c["of"] for c in cells),
        "method": "ClopperPearson" if exact else "Betting",
        "range": {**parts[0], "held": sum(c["held"] for c in cells)},
        "quantiles": [{**p, "level": q, "under": sum(c["under"][n] for c in cells),
                       "up_to": sum(c["up_to"][n] for c in cells)}
                      for n, (q, p) in enumerate(zip(promise["quantiles"], parts[1:]))],
        "score": score(cells, promise["lags"]) if cells and promise["lags"] is not None else None,
    }


def score(cells, lags):
    """Mean width, mean loss and the baseline's, each period counting once, and what the baseline loses more.

    With fewer than `lags` + 2 periods there is no standard error.
    """
    n = len(cells)
    width, own, other = (sum(c[k] // c["of"] for c in cells) // n for k in ("width", "loss", "baseline_loss"))
    gains = [(c["baseline_loss"] - c["loss"]) // c["of"] for c in cells]
    mean = sum(gains) // n
    off = [g - mean for g in gains]
    around = (lags + 1) * sum(d * d for d in off)
    for k in range(1, min(lags, n - 1) + 1):
        around += 2 * (lags + 1 - k) * sum(a * b for a, b in zip(off, off[k:]))
    return {"width": width, "loss": own, "baseline_loss": other, "difference": mean,
            "standard_error": math.isqrt(max(0, around) // (n * n * (lags + 1))) if n >= lags + 2 else None}


def pooled(promise, period):
    """All strata of a period as one cell."""
    cells = list(period["cells"].values())
    whole = {k: sum(c[k] for c in cells) for k in ("of", "held", "width", "loss", "baseline_loss") if k in cells[0]}
    ks = range(len(promise["quantiles"]))
    return {**whole, **{k: [sum(c[k][n] for c in cells) for n in ks] for k in ("under", "up_to")}}


def read(data):
    """(promise, periods) of a document, in whole numbers."""
    told = data["promise"]
    qs = [millionths(q) for q in told.get("quantiles", [])]
    promise = {"quantiles": qs, "level": qs[-1] - qs[0] if qs else millionths(told["range"]),
               "lags": None if data["baseline"] is None else int(data["baseline"]["lags"])}

    def cell(row):
        out = {"of": int(row["of"]), "under": [int(v) for v in row.get("under", [])],
               "up_to": [int(v) for v in row.get("up_to", [])]}
        out["held"] = out["up_to"][-1] - out["under"][0] if qs else int(row["held"])
        for k in ("width", "loss", "baseline_loss"):
            if k in row:
                out[k] = int(Fraction(row[k]) * CERTAIN)
        return out

    periods = [{"issued": int(p["issued_us"]), "resolved": None if p["resolved_us"] is None else int(p["resolved_us"]),
                "cells": {name: cell(c) for name, c in p["cells"].items()}} for p in data["periods"]]
    return promise, periods


def report(data):
    promise, periods = read(data)
    alpha = (UNIT - millionths(data["confidence"])) * UNIT
    strata = {s["name"]: int(s["least_periods"]) for s in data["strata"]}
    if not data["independent_periods"] and any(a["resolved"] is None or a["resolved"] > b["issued"]
                                               for a, b in zip(periods, periods[1:])):
        raise ValueError("FCONC-REF-217: periods overlap")
    whole = [{**p, "cell": pooled(promise, p)} for p in periods]
    half, each = (alpha // 2, alpha // (2 * len(strata))) if strata else (alpha, None)
    first = row_of(promise, whole, alpha, half, int(data["least_periods"]))
    parts = [{"name": name, **row_of(promise, [{**p, "cell": p["cells"][name]} for p in periods if name in p["cells"]],
                                     alpha, each, least)} for name, least in strata.items()]
    support = data["support"] and {k: int(data["support"][k]) for k in ("asked", "forecast")}
    if support:
        support["share"] = support["forecast"] * UNIT // support["asked"]
    return {"verdict": max((row["verdict"] for row in [first, *parts]), key=RANK.get), "whole": first, "strata": parts,
            "support": support, "monitors": [monitor(promise, whole, spec) for spec in data["monitors"]]}


def monitor(promise, whole, spec):
    """Two stakes, one that the watched share is too high and one that it is too low. Their mean at 1/budget is the alarm.

    `Range` watches how many outcomes each range holds that two quantiles span, from the outermost inwards; `Side` how
    many lie at or below each quantile, which shows forecasts that are all too high or too low.
    """
    qs, used = promise["quantiles"], counted(whole)
    if spec["watches"] == "Side":
        shares, count = sum(qs), len(qs)
        rows = [(sum(p["cell"]["under"]), sum(p["cell"]["up_to"])) for p in used]
    elif qs:
        pairs = [(n, len(qs) - 1 - n) for n in range(len(qs) // 2)]
        shares, count = sum(qs[b] - qs[a] for a, b in pairs), len(pairs)
        rows = [[sum(side) for side in zip(*(between(p["cell"], a, b) for a, b in pairs))] for p in used]
    else:
        shares, count = promise["level"], 1
        rows = [(p["cell"]["held"],) * 2 for p in used]
    rows = [(p["issued"], p["resolved"], low, high, count * p["cell"]["of"]) for p, (low, high) in zip(used, rows)]
    least, most = shares // count, -(-shares // count)
    j = int(spec["instance"])
    alpha = millionths(spec["budget"]) * UNIT // (j * (j + 1))
    up = down = 0
    stake, top, fired = START, START, None
    for turn, (bet, low, high) in enumerate(bets(rows, alpha, STEADY), 1):
        fresh, kept = START // (turn * (turn + 1)), START // (turn + 1)
        up = after(up + fresh, bet, low - most, most)
        down = after(down + fresh, bet, least - high, UNIT - least)
        stake = (up + down) // 2 + kept
        top = max(top, stake)
        if fired is None and stake * alpha >= CERTAIN * START:
            fired = turn - 1
    return {"budget": alpha, "periods": len(rows), "stake": stake, "highest": top, "fired": fired}


def millionths(text):
    value = Fraction(text) * UNIT
    if value.denominator != 1 or not 0 < value < UNIT:
        raise ValueError(f"{text}: a decimal between 0 and 1 with at most 6 places")
    return int(value)


if __name__ == "__main__":
    for path in sys.argv[1:]:
        with open(path, encoding="utf-8") as f:
            print(json.dumps(report(json.load(f))))
