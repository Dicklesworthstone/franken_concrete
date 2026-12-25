#!/usr/bin/env python3
"""The file that `fconc forecast calibration` reads (FMT-CALIBRATION-IN-2), for forecasts that give quantiles (BD-009).

The replays (replay_coverage.py, tools/data_rho/mis_replay.py, wx_replay.py) and the settled tapes (lane_report.py)
describe their forecasts with the same functions, so their reports mean the same.

A case is one forecast with its outcome. A cell is the sum of the cases of one time and one stratum:
- `under` and `up_to`: how many outcomes lie below each quantile, and how many at or below it;
- `width`: from the lowest quantile to the highest;
- `loss`, `baseline_loss`: the sum of the pinball losses at the levels, as the lanes' registered score has it.

A width or a loss is written with 6 decimals, so that the last bits of a logarithm on another machine change nothing.
"""

import json
from fractions import Fraction

LEVELS = ("0.1", "0.5", "0.9")
MONITORS = {
    "Range": "the share of a period's outcomes that their ranges held, less the promised share",
    "Side": "the mean share of a period's outcomes at or below their quantiles, less the promised mean",
}


def loss(quantiles, outcome, levels=LEVELS):
    """The unweighted sum of the pinball losses, as settle.py has it."""
    out = Fraction(0)
    for level, value in zip(map(Fraction, levels), quantiles, strict=True):
        error = outcome - value
        out += level * error if error >= 0 else (level - 1) * error
    return out


def case(quantiles, baseline, outcome, levels=LEVELS):
    """One forecast: its quantiles, the baseline's and the outcome, as numbers of any kind."""
    quantiles, baseline, outcome = [Fraction(q) for q in quantiles], [Fraction(q) for q in baseline], Fraction(outcome)
    if quantiles != sorted(quantiles):
        raise ValueError("quantiles stand in the order of their levels")
    return {"under": [outcome < q for q in quantiles], "up_to": [outcome <= q for q in quantiles],
            "width": quantiles[-1] - quantiles[0], "loss": loss(quantiles, outcome, levels),
            "baseline_loss": loss(baseline, outcome, levels)}


def cell(cases):
    """The cell of one or more cases, as the file has it."""
    cases = list(cases)
    out = {"of": str(len(cases))}
    for key in ("under", "up_to"):
        out[key] = [str(sum(column)) for column in zip(*(c[key] for c in cases), strict=True)]
    for key in ("width", "loss", "baseline_loss"):
        millionths = round(sum(c[key] for c in cases) * 1_000_000)
        out[key] = f"{millionths // 1_000_000}.{millionths % 1_000_000:06}"
    return out


def unknown(count, levels=LEVELS):
    """The cell of `count` forecasts whose period is still open. Only `of` is read."""
    nothing = ["0"] * len(levels)
    return {"of": str(count), "under": nothing, "up_to": nothing, "width": "0", "loss": "0", "baseline_loss": "0"}


def apart(periods):
    """Those whose forecasts were made after the outcomes of the last one kept were known. Only dates decide."""
    kept = []
    for period in periods:
        if not kept or kept[-1]["resolved_us"] and int(period["issued_us"]) >= int(kept[-1]["resolved_us"]):
            kept.append(period)
    return kept


def document(subject, periods, *, baseline, lags, filtration, support, strata=(), least=20, levels=LEVELS):
    """`periods` = [{issued_us, resolved_us, cells}]; `support` = (outcomes asked for, outcomes forecast)."""
    return {
        "schema": "FMT-CALIBRATION-IN-2",
        "subject": subject,
        "promise": {"quantiles": list(levels)},
        "confidence": "0.9",
        "claim": None,
        "independent_periods": False,
        "least_periods": str(least),
        "strata": [{"name": name, "least_periods": str(least)} for name in strata],
        "baseline": {"name": baseline, "lags": str(lags)},
        "support": {"asked": str(support[0]), "forecast": str(support[1])},
        "monitors": [{"watches": what, "filtration": filtration, "increments": increments, "budget": "0.01",
                      "instance": str(n),
                      "restart": "a changed rule gets the next instance numbers and smaller budgets"}
                     for n, (what, increments) in enumerate(MONITORS.items(), 1)],
        "periods": periods,
    }


def encode(data):
    """One period a line, so that a new period is a new line."""
    head = json.dumps({**data, "periods": []}, indent=1)
    if not head.endswith('"periods": []\n}'):
        raise ValueError("the periods come last")
    lines = ",\n  ".join(map(json.dumps, data["periods"]))
    return head[:-len("[]\n}")] + f"[\n  {lines}\n ]\n}}\n"
