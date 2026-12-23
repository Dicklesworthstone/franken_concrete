#!/usr/bin/env python3
"""Do forecasts hold what they promise? The reference for `forecast_registry::calibration` (plan §10.3, ADR-FCST-07).

    python3 -I calibration.py FILE...       one report a line for FMT-CALIBRATION-IN-1 files, as `forecast calibration`

A forecast that gives an 80% range should hold the outcome in 80% of cases. Outcomes come in periods: those of one
period may go together (one recession hits every plant), so a period counts once, by the share that it held.

- One outcome a period: the exact interval of Clopper and Pearson, on whole numbers. It holds for one reading at a
  number of periods that was fixed in advance. Read again after every period, it errs far more often.
- Otherwise a stake is bet, period after period, against each possible true share. A share against which the stake ever
  grows 2/alpha times is ruled out. That holds at every moment, and however the outcomes of a period go together
  (Waudby-Smith and Ramdas, "Estimating means of bounded random variables by betting", 2024).
- The monitor bets against the promised share alone. It gives a false alarm with a chance of at most its budget, however
  long it runs. Each bet is fixed by what was known when its period's forecasts were made. Where periods overlap, the
  bound rests on the caller's word that they are independent.
- The whole is judged and each registered stratum too, since a rule can be right on average and wrong where it matters.
  Half of the allowed error goes to the whole and half to the strata, in equal parts. The whole counts even where every
  stratum passes, because each stratum alone may be too thin to show what all of them show together.
- Periods count in the order in which their forecasts were made, up to the first that is still open. Counting outcomes
  as they come in would show the quick ones first, and bad news is often slow.

All arithmetic is in whole numbers, and every rounding goes against the bettor. Shares are in millionths, and chances of
error in millionths of a millionth, because the hundredth alarm of a program gets only a ten-thousandth of its budget.
"""

import json
import math
import sys
from fractions import Fraction

UNIT = 1_000_000
CERTAIN = 1_000_000_000_000  # a chance of 1
START = 1_000_000_000_000
MOST = START * START  # a stake is cut off here, which only takes from it
BOLD = 750_000  # the largest bet, so that no stake is ever lost whole
GRID = 100  # the ends of an interval are given to 0.0001
LN2 = 693_147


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
        return min(BOLD, math.isqrt(2 * self.log * UNIT**4 // (spread * turn * ln(turn + 1))))


def bets(periods, alpha):
    """[(bet, share rounded down, share rounded up)] for each period."""
    out, bettor, open_ones = [], Bettor(alpha), []
    for turn, (issued, resolved, held, of) in enumerate(periods, 1):
        for known in [p for p in open_ones if p[0] <= issued]:
            open_ones.remove(known)
            bettor.learns(known[1])
        low = held * UNIT // of
        out.append((bettor.bet(turn), low, -(-held * UNIT // of)))
        open_ones.append((resolved, low))
        open_ones.sort()
    return out


def highest(placed, share, side):
    """The most that a stake against `share` reaches, betting that the truth is above (1) or below (-1) it."""
    stake = top = START
    for bet, low, high in placed:
        gain = low - share if side > 0 else share - high
        stake = min(MOST, stake * (UNIT * UNIT + bet * gain) // (UNIT * UNIT))
        top = max(top, stake)
    return top


def ruled_out(placed, share, side, alpha):
    return highest(placed, share, side) * alpha >= 2 * CERTAIN * START


def tail(n, k, share, side):
    """The chance of k or more (1), or of k or fewer (-1), of n outcomes held when each is held with `share`."""
    p = Fraction(share, UNIT)
    ks = range(k, n + 1) if side > 0 else range(k + 1)
    return sum(math.comb(n, j) * p**j * (1 - p) ** (n - j) for j in ks)


def interval(out):
    """(low, high) in millionths: the outermost shares on the grid that `out(share, side)` leaves, rounded outwards."""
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
    return low * GRID, high * GRID


def counted(periods):
    """Those before the first that is still open."""
    return periods[:next((n for n, p in enumerate(periods) if p[1] is None), len(periods))]


def judge(periods, alpha, exact):
    """Whether a share is ruled out on a side: (share, side) -> bool."""
    if exact:
        n, k = len(periods), sum(p[2] for p in periods)
        return lambda share, side: 2 * CERTAIN * tail(n, k, share, side) <= alpha
    placed = bets(periods, alpha)
    return lambda share, side: ruled_out(placed, share, side, alpha)


def verdict_of(periods, level, alpha, split, least):
    """One row of the report. `alpha` is the error of its interval, and `split` its share of what the report may err."""
    used = counted(periods)
    exact = all(p[3] == 1 for p in periods)
    usual, careful = judge(used, alpha, exact), judge(used, split, exact)
    if any(careful(level, side) for side in (1, -1)):
        verdict = "Miscalibrated"
    elif len(used) >= least and not any(usual(level, side) for side in (1, -1)):
        verdict = "Calibrated"
    else:
        verdict = "InsufficientEvidence"
    return {"verdict": verdict, "periods": len(used), "open": len(periods) - len(used),
            "outcomes": sum(p[3] for p in used), "held": sum(p[2] for p in used),
            "method": "ClopperPearson" if exact else "Betting", "interval": interval(usual)}


def report(data):
    level, alpha = millionths(data["level"]), (UNIT - millionths(data["confidence"])) * UNIT
    strata = {s["name"]: int(s["least_periods"]) for s in data["strata"]}
    rows = [(int(p["issued_us"]), None if p["resolved_us"] is None else int(p["resolved_us"]),
             {name: (int(h), int(n)) for name, (h, n) in p["held"].items()}) for p in data["periods"]]
    if not data["independent_periods"] and any(a[1] is None or a[1] > b[0] for a, b in zip(rows, rows[1:])):
        raise ValueError("FCONC-REF-217: periods overlap")
    pooled = [(i, r, sum(h for h, _ in held.values()), sum(n for _, n in held.values())) for i, r, held in rows]
    half, each = (alpha // 2, alpha // (2 * len(strata))) if strata else (alpha, None)
    whole = verdict_of(pooled, level, alpha, half, int(data["least_periods"]))
    parts = [{"name": name, **verdict_of([(i, r, *held[name]) for i, r, held in rows if name in held], level, alpha,
                                         each, least)} for name, least in strata.items()]
    found = {row["verdict"] for row in [whole, *parts]}
    verdict = next(v for v in ("Miscalibrated", "InsufficientEvidence", "Calibrated") if v in found)
    answer = {"verdict": verdict, "whole": whole, "strata": parts}
    if data["monitor"] is not None:
        answer["monitor"] = monitor(pooled, level, data["monitor"])
    return answer


def monitor(pooled, level, spec):
    """Two stakes, one against too few and one against too many. The alarm is their mean at 1/budget."""
    j = int(spec["instance"])
    alpha = millionths(spec["budget"]) * UNIT // (j * (j + 1))
    placed = bets(counted(pooled), alpha)
    up = down = START
    top, fired = START, None
    for turn, (bet, low, high) in enumerate(placed):
        up = min(MOST, up * (UNIT * UNIT + bet * (low - level)) // (UNIT * UNIT))
        down = min(MOST, down * (UNIT * UNIT + bet * (level - high)) // (UNIT * UNIT))
        stake = (up + down) // 2
        top = max(top, stake)
        if fired is None and stake * alpha >= CERTAIN * START:
            fired = turn
    return {"budget": alpha, "periods": len(placed), "stake": (up + down) // 2, "highest": top, "fired": fired}


def millionths(text):
    value = Fraction(text) * UNIT
    if value.denominator != 1 or not 0 < value < UNIT:
        raise ValueError(f"{text}: a decimal between 0 and 1 with at most 6 places")
    return int(value)


if __name__ == "__main__":
    for path in sys.argv[1:]:
        with open(path, encoding="utf-8") as f:
            print(json.dumps(report(json.load(f))))
