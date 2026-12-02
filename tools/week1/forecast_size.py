#!/usr/bin/env python3
"""Rehearse a fixed-look monthly DM-HAC test on six synthetic loss-differential regimes (§10.7).

Usage: python3 -I tools/week1/forecast_size.py --seed 1 --alpha 1/120 > receipt.json

Each regime has independent, deterministic screen, recheck and alternative streams. A screen exceeding the
exact binomial band activates the worst-regime empirical critical value. The fresh null check determines
the exit status (0 within the band, 4 otherwise). Power below 80% remains visible for each regime.
These simulated results do not seal a lane registration; the owner must register its test and data assumptions.
"""

import argparse
from decimal import Decimal, localcontext
import hashlib
import json
import math
from pathlib import Path
import random
import re
import sys
from statistics import NormalDist

REGIMES = ("common_factor", "arma_1_1", "clustered_seasonal", "missing_20pct", "student_t3", "revision_shock")
MONTHS = 24
DISTRICTS = 19
LAG = 3
REPS = 10_000
EFFECT = 0.3


def binomial_band(n, denominator):
    """Smallest integer k satisfying BinomCDF(k; n, 1/denominator)^6 >= 0.99."""
    with localcontext() as ctx:
        ctx.prec = 60
        p = Decimal(1) / denominator
        mass = (1 - p) ** n
        cdf = mass
        k = 0
        while cdf ** len(REGIMES) < Decimal("0.99"):
            mass *= Decimal(n - k) / (k + 1) * p / (1 - p)
            k += 1
            cdf += mass
        return k, str(round(cdf ** len(REGIMES), 10))


def monthly_losses(rng, regime, months, districts):
    """Simulate calendar-month mean losses before inference. Each regime has unit marginal variance in expectation."""
    normal = rng.gauss
    if regime == "common_factor":
        # Cross-sectional mean of Gaussian district losses with shared loading sqrt(0.35).
        # A sum of independent Gaussian errors has this exact normal distribution.
        shared = math.sqrt(0.35)
        local = math.sqrt(0.65 / districts)
        sd = math.hypot(shared, local)
        return [(shared * normal(0, 1) + local * normal(0, 1)) / sd for _ in range(months)]
    if regime == "arma_1_1":
        phi, theta = 0.3, 0.3
        tail = (phi + theta) / math.sqrt(1 - phi * phi)
        sd = math.sqrt(1 + tail * tail)
        prev_e = normal(0, 1)
        prev_y = prev_e + tail * normal(0, 1)  # stationary initial state
        ys = []
        for _ in range(months):
            e = normal(0, 1)
            prev_y = phi * prev_y + e + theta * prev_e
            ys.append(prev_y / sd)
            prev_e = e
        return ys
    if regime == "clustered_seasonal":
        # Calendar quarter-of-year effects recur in both years and are shared across its months.
        seasonal = [normal(0, 1) for _ in range(4)]
        return [(seasonal[(t % 12) // 3] + normal(0, 1)) / math.sqrt(2) for t in range(months)]
    if regime == "missing_20pct":
        return [None if rng.random() < 0.2 else normal(0, 1) for _ in range(months)]
    if regime == "student_t3":
        # t_3 / sqrt(3), formed from independent normals.
        return [normal(0, 1) / math.sqrt(sum(normal(0, 1) ** 2 for _ in range(3))) for _ in range(months)]
    if regime == "revision_shock":
        start = rng.randrange(months)
        jump = normal(0, 2)
        sd = math.sqrt(1 + 4 * 3 / months)
        # Circular origin makes every period equally exposed to one three-month revision disturbance.
        return [(normal(0, 1) + (jump if (t - start) % months < 3 else 0)) / sd for t in range(months)]
    raise ValueError(f"unknown regime {regime}")


def mean_by_month(panel):
    """Aggregate a rectangular month × district panel before applying time-series inference."""
    if not panel or not panel[0] or any(len(row) != len(panel[0]) for row in panel):
        raise ValueError("expected a nonempty rectangular panel")
    return [sum(row) / len(row) for row in panel]


def statistic(monthly, shift=0.0, lag=LAG):
    """One-sided loss advantage / HAC standard error, preserving missing calendar positions in lag products."""
    observed = [v for v in monthly if v is not None]
    n = len(observed)
    if n <= lag:
        return None
    mean = sum(observed) / n
    # Scaling by n^2 below accounts for averaging over available periods. Missing months contribute
    # zero influence, so January and March are never turned into adjacent months by a February gap.
    u = [v - mean if v is not None else 0.0 for v in monthly]
    total = sum(v * v for v in u)
    for h in range(1, lag + 1):
        total += 2 * (1 - h / (lag + 1)) * sum(x * y for x, y in zip(u, u[h:]))
    return (mean + shift) * n / math.sqrt(total) if total > 0 else None


def draw(seed, phase, regime, reps, shift=0.0, *, months=MONTHS, districts=DISTRICTS, lag=LAG):
    key = f"fconc-size-v1/{seed}/{phase}/{regime}".encode("ascii")
    rng = random.Random(int.from_bytes(hashlib.sha256(key).digest(), "big"))
    return [statistic(monthly_losses(rng, regime, months, districts), shift, lag) for _ in range(reps)]


def exceed(values, critical):
    return sum(v is not None and v > critical for v in values)


def rehearse(seed, denominator, reps=REPS, *, design=None):
    months, districts, lag, effect = MONTHS, DISTRICTS, LAG, EFFECT
    if design is not None:
        validate_design(design)
        months = design["analysis_month"]
        districts = len(design["series"])
        lag, effect = design["hac_lag"], float(design["delta_min_sd"])
        if design["alpha"] != f"1/{denominator}":
            raise ValueError("simulation alpha differs from design")
    settings = {"months": months, "districts": districts, "lag": lag}
    band, nominal_pass = binomial_band(reps, denominator)
    critical = NormalDist().inv_cdf(1 - 1 / denominator)
    base_critical = critical
    initial = {}
    quantiles = []
    for regime in REGIMES:
        values = draw(seed, "screen", regime, reps, **settings)
        initial[regime] = exceed(values, critical)
        # Uninformative runs cannot reject; placing them below every finite statistic preserves the denominator.
        ordered = sorted(-math.inf if v is None else v for v in values)
        quantiles.append(ordered[reps - reps // denominator - 1])
    calibrated = max(initial.values()) > band
    if calibrated:
        critical = max(quantiles)
    results = {}
    for regime in REGIMES:
        null = draw(seed, "recheck", regime, reps, **settings)
        alt = draw(seed, "alternative", regime, reps, effect, **settings)
        alt_count = exceed(alt, critical)
        results[regime] = {
            "screen_rejections": initial[regime], "fresh_null_rejections": exceed(null, critical),
            "null_unanswered": null.count(None), "alternative_unanswered": alt.count(None),
            "alternative_rejections": alt_count, "power": alt_count / reps, "power_shortfall": alt_count * 5 < reps * 4,
        }
    small_panel = [[float(t - j) for j in range(DISTRICTS)] for t in range(8)]
    small_means = mean_by_month(small_panel)
    receipt = {
        "fixture": "FX-INF-NULL-01", "origin": "Synthetic", "mode": "Sim", "seed": str(seed),
        "script_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "test": "one-sided fixed-look DM-HAC, Bartlett kernel", "hac_lag": lag, "months": months,
        "sample_unit": "calendar_month", "districts_per_month": districts,
        "small_t_fixture": {"panel_cells": sum(map(len, small_panel)), "time_units": len(small_means),
                            "statistic": statistic(small_means)},
        "alternative_shift_sd": effect, "replications_per_phase_per_regime": reps,
        "alpha": f"1/{denominator}", "exact_binomial_max": band,
        "six_independent_regime_pass_probability_at_exact_size": nominal_pass,
        "normal_critical": base_critical, "calibrated": calibrated, "critical": critical, "regimes": results,
        "fresh_null_within_band": all(r["fresh_null_rejections"] <= band for r in results.values()),
    }

    if design is not None:
        receipt["design"] = design
    return receipt


class SampleUnitError(ValueError):
    """FCONC-REF-246, exit 3 (§10.3)."""


def validate_design(d):
    """Admit only the monthly fixed-look design this harness actually simulates."""
    if not isinstance(d, dict):
        raise ValueError("test design must be an object")
    if d.get("sample_unit") != "calendar_month" or "n_eff" in d:
        raise SampleUnitError("FCONC-REF-246: the sample unit must be the calendar month")
    fields = {"lane", "series", "sample_unit", "analysis_month", "horizon_months", "hac_lag",
              "test", "test_family", "alpha", "delta_min_sd"}
    if set(d) != fields or d["test_family"] != "FixedSingleLook" or d["test"] != "DM-HAC-Bartlett":
        raise ValueError("unsupported test design or fields")
    if d["lane"] not in ("RL-CON-01", "RL-CON-02", "RL-CON-03") or d["alpha"] != "1/120":
        raise ValueError("monthly primary lane and its Day-1 Bonferroni alpha 1/120 required")
    series = d["series"]
    if (not isinstance(series, list) or not series or any(not isinstance(s, str) or not s.strip() for s in series)
            or len(set(series)) != len(series)):
        raise ValueError("series must contain distinct series names")
    months, horizon, lag = (d[k] for k in ("analysis_month", "horizon_months", "hac_lag"))
    if any(type(x) is not int for x in (months, horizon, lag)) or not 1 <= horizon <= lag + 1 < months:
        raise ValueError("HAC lag must span overlapping horizons and fit inside the analysis window")
    effect = d["delta_min_sd"]
    if not isinstance(effect, str) or not re.fullmatch(r"(?:0|[1-9][0-9]*)(?:\.[0-9]+)?", effect):
        raise ValueError("delta_min_sd must be a positive finite decimal string")
    if not 0 < float(effect) < math.inf:
        raise ValueError("delta_min_sd must be positive and finite")


def panel_statistic(design, panel):
    """Compute the same statistic over paired baseline-minus-candidate losses on a named monthly grid."""
    validate_design(design)
    if not isinstance(panel, dict) or panel.get("sample_unit") != "calendar_month" or "n_eff" in panel:
        raise SampleUnitError("FCONC-REF-246: input must count calendar months")
    if set(panel) != {"lane", "sample_unit", "time_units", "months"} or panel["lane"] != design["lane"]:
        raise ValueError("panel must match the test design's lane and monthly grid")
    rows = panel["months"]
    if not isinstance(rows, list) or len(rows) != design["analysis_month"]:
        raise ValueError("fixed-look calculation requires the full analysis window")
    if type(panel["time_units"]) is not int or panel["time_units"] != len(rows):
        raise SampleUnitError("FCONC-REF-246: time units must equal calendar months in the panel")
    series = design["series"]
    monthly, last = [], None
    for row in rows:
        if not isinstance(row, dict) or set(row) != {"month", "loss_differences"}:
            raise ValueError("each panel row needs month and loss_differences")
        label = row["month"]
        if not isinstance(label, str) or not re.fullmatch(r"[0-9]{4}-(0[1-9]|1[0-2])", label) or label[:4] == "0000":
            raise ValueError("expected a calendar month YYYY-MM")
        t = int(label[:4]) * 12 + int(label[5:])
        if last is not None and t != last + 1:
            raise ValueError("calendar months must be consecutive; represent a missing month with null")
        last = t
        losses = row["loss_differences"]
        if losses is None:
            monthly.append(None)
            continue
        if not isinstance(losses, dict) or set(losses) != set(series):
            raise ValueError("loss-difference vector must contain the design's complete series set")
        values = []
        for name in series:
            value = losses[name]
            if not isinstance(value, str) or not re.fullmatch(r"-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?", value):
                raise ValueError("loss difference must be an exact decimal string")
            v = float(value)
            if not math.isfinite(v):
                raise ValueError("loss difference outside floating-point range")
            values.append(v)
        monthly.append(math.fsum(values) / len(values))
    score = statistic(monthly, lag=design["hac_lag"])
    if score is not None and not math.isfinite(score):
        raise ValueError("statistic outside floating-point range")
    return {"lane": design["lane"], "sample_unit": "calendar_month", "time_units": len(rows),
            "observed_months": sum(v is not None for v in monthly), "series_per_month": len(series),
            "hac_lag": design["hac_lag"], "statistic": score, "skill_count": 0}


def read_json(path):
    def unique(pairs):
        if len(dict(pairs)) != len(pairs):
            raise ValueError("duplicate test design key")
        return dict(pairs)
    return json.loads(path.read_bytes(), object_pairs_hook=unique)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--alpha", choices=("1/120", "1/40"))
    parser.add_argument("--design", type=Path, help="monthly primary lane design JSON (see PRELEDGER.md)")
    parser.add_argument("--panel", type=Path, help="calculate the design's statistic on a complete monthly loss panel")
    args = parser.parse_args()
    if args.panel and (not args.design or args.alpha):
        parser.error("--panel requires --design and takes its alpha from the design")
    try:
        design = read_json(args.design) if args.design else None
        if design is not None:
            validate_design(design)
        elif args.design:
            raise ValueError("test design must be an object")
        if args.panel:
            result = panel_statistic(design, read_json(args.panel))
            print(json.dumps(result, sort_keys=True, separators=(",", ":"), allow_nan=False))
            sys.exit(0)
        alpha = args.alpha or (design["alpha"] if design is not None else "1/120")
        receipt = rehearse(args.seed, int(alpha.split("/")[1]), design=design)
    except SampleUnitError as exc:
        print(exc, file=sys.stderr)
        sys.exit(3)
    except (OSError, ValueError, OverflowError) as exc:
        parser.error(str(exc))
    print(json.dumps(receipt, separators=(",", ":"), sort_keys=True, allow_nan=False))
    raise SystemExit(0 if receipt["fresh_null_within_band"] else 4)
