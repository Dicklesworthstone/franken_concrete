#!/usr/bin/env python3
"""How often the ranges of RL-CON-08's forecast rule would have held the outcome, in every past quarter (BD-009).

    python3 -I tools/week1/replay_coverage.py --write      archive/forecasts/replays/rl-con-08.json
    python3 -I tools/week1/replay_coverage.py --check      the committed file is what the archive gives

    fconc forecast calibration --input archive/forecasts/replays/rl-con-08.json

The lane (msha_preledger.py) forecasts how the mill hours of each active cement plant change over a year, with a range
from level 0.1 to level 0.9 that should hold the outcome in 80% of cases. Its rule needs only the eight changes before.
So it can be replayed on every quarter of the archived MSHA file, with the lane's own `predictions`.

This is a replay and no forecast: nobody wrote these ranges down in advance, today's file also holds later corrections,
and only plants that are active today are in it. It counts for no skill. It shows whether the rule keeps its promise.

A forecast of a quarter is dated to the middle of that quarter, when MSHA has published the one before, and its outcome
to the middle of the next. MSHA prints no release dates, so both are assumed; only their order matters.

The report takes each quarter as a new try. A year's change shares nine months with the next quarter's, so quarters
could go together. Both commands therefore also print the mean share with a standard error that allows for that (Newey
and West, 8 quarters).
"""

import argparse
import datetime as dt
import importlib.util
import json
import math
from decimal import Decimal, ROUND_HALF_EVEN, localcontext
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "archive/forecasts/replays/rl-con-08.json"
LEAST = 20  # quarters before a verdict
MARK = Decimal("0.000000000001")  # settle.py rounds an outcome to 12 decimals, as the lane rounds its ranges


def _load(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


msha = _load("msha_preledger")


def hours_of(extract):
    """{mine: {quarter index: hours above 0}} of an extract that the lane's own reader accepts."""
    msha.histories(extract)
    out = {}
    for line in extract.split(b"\n")[1:-1]:
        parts = line.rstrip(b"\r").split(b"|")
        hours = msha.unquote(parts[10])
        if hours and int(hours) > 0:
            out.setdefault(msha.unquote(parts[0]), {})[int(parts[5]) * 4 + int(parts[6]) - 1] = int(hours)
    return out


def changes_of(by_quarter):
    """{quarter index: ln of its hours over those a year before}, as the lane computes them."""
    with localcontext() as ctx:
        ctx.prec, ctx.rounding = 50, ROUND_HALF_EVEN
        return {q: (Decimal(h) / Decimal(by_quarter[q - 4])).ln() for q, h in by_quarter.items() if q - 4 in by_quarter}


def replay(extract):
    """{quarter index: [plants whose range held, plants forecast]}."""
    out = {}
    for by_quarter in hours_of(extract).values():
        changes = changes_of(by_quarter)
        for q, change in changes.items():
            before = [changes.get(at) for at in range(q - msha.WINDOW, q)]
            if None in before:
                continue
            low, _, high = (Decimal(v) for v in msha.predictions(before)[msha.EMPIRICAL])
            cell = out.setdefault(q, [0, 0])
            cell[0] += low <= change.quantize(MARK, rounding=ROUND_HALF_EVEN) <= high
            cell[1] += 1
    return dict(sorted(out.items()))


def middle_us(q):
    """The first day of the middle month of a quarter, in microseconds since 1970."""
    at = dt.datetime(q // 4, q % 4 * 3 + 2, 1, tzinfo=dt.timezone.utc)
    return int(at.timestamp()) * 1_000_000


def document(cells, digest):
    return {
        "schema": "FMT-CALIBRATION-IN-1",
        "subject": "Replay of RL-CON-08's rule msha-8q-empirical-yoy-log-v1 on MSHA mill hours, extract "
                   f"{digest}: the range from level 0.1 to 0.9 for each active cement plant",
        "level": "0.8",
        "confidence": "0.9",
        "claim": None,
        "independent_periods": False,
        "least_periods": str(LEAST),
        "strata": [],
        "monitor": {
            "filtration": "every quarter up to the one before the target",
            "increments": "the share of a quarter's plants whose range held, less the promised share",
            "budget": "0.01",
            "instance": "1",
            "restart": "a changed rule gets the next instance number and a smaller budget",
        },
        "periods": [{"issued_us": str(middle_us(q)), "resolved_us": str(middle_us(q + 1)),
                     "held": {"all": [str(held), str(of)]}} for q, (held, of) in cells.items()],
    }


def latest():
    """(the newest committed extract, its SHA-256), checked by the lane's own loader."""
    rows = [json.loads(line) for line in msha.pl.MANIFEST.read_text().splitlines()]
    row = [r for r in rows if "MSHA-02" in (r.get("derived_from") or {})][-1]
    return msha.load_snapshot(row["sha256"])[1], row["sha256"]


def encode(data):
    """One period a line, so that a new quarter is a new line."""
    periods = ",\n  ".join(json.dumps(p) for p in data["periods"])
    head = json.dumps({**data, "periods": []}, indent=1)
    assert head.endswith('"periods": []\n}')
    return head[:-len("[]\n}")] + f"[\n  {periods}\n ]\n}}\n"


def spread(cells):
    """(mean share, its standard error with 8 lags, the share's correlation from one quarter to the next)."""
    shares = [held / of for held, of in cells.values()]
    n, mean = len(shares), sum(shares) / len(shares)
    off = [s - mean for s in shares]
    lag = [sum(a * b for a, b in zip(off, off[k:])) / n for k in range(9)]
    return mean, math.sqrt((lag[0] + 2 * sum((1 - k / 9) * lag[k] for k in range(1, 9))) / n), lag[1] / lag[0]


def main():
    a = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    what = a.add_mutually_exclusive_group(required=True)
    what.add_argument("--write", action="store_true")
    what.add_argument("--check", action="store_true")
    args = a.parse_args()
    extract, digest = latest()
    cells = replay(extract)
    text = encode(document(cells, digest))
    mean, error, together = spread(cells)
    print(f"{len(cells)} quarters: {mean:.1%} held on average, {(0.8 - mean) / error:.1f} standard errors below 80%; "
          f"correlation from one quarter to the next {together:.2f}")
    if args.write:
        OUT.parent.mkdir(parents=True, exist_ok=True)
        OUT.write_text(text)
        print(f"wrote {OUT.relative_to(ROOT)}")
        return 0
    same = OUT.is_file() and OUT.read_text() == text
    print("the committed replay is what the archive gives" if same else "the committed replay is stale: run --write")
    return 0 if same else 8


if __name__ == "__main__":
    sys.exit(main())
