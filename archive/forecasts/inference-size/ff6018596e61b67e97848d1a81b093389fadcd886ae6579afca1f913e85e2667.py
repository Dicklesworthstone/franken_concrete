#!/usr/bin/env python3
"""Rehearse a fixed-look monthly DM-HAC test on six synthetic loss-differential regimes (§10.7).

Usage: python3 -I tools/week1/forecast_size.py --seed 1 --alpha 1/120 [--months T --districts K --lag L] > receipt.json

The defaults (24 months, 19 districts, lag 3) are the simulated-lane rehearsal that check-fcst-size re-runs. A lane's
Day-1 receipt passes its own time units, cross-section and HAC lag (tools/week1/day1_testspec.py).

Each regime has independent, deterministic screen, recheck and alternative streams. A screen exceeding the
exact binomial band activates the worst-regime empirical critical value. The fresh null check determines
the exit status (0 within the band, 4 otherwise). Power below 80% remains visible for each regime.
These simulated results do not seal a lane registration by themselves; day1_testspec.py seals a lane's receipt with
its TestSpec under the owner's 2026-12-01 ruling (registries/owner_decisions.toml, FCST-DAY1-SEAL).
"""

import argparse
from decimal import Decimal, localcontext
import hashlib
import json
import math
from pathlib import Path
import random
from statistics import NormalDist

REGIMES = ("common_factor", "arma_1_1", "clustered_seasonal", "missing_20pct", "student_t3", "revision_shock")
MONTHS = 24
DISTRICTS = 19
LAG = 3
REPS = 10_000
EFFECT = 0.3
SMALL_T = (8, 19)  # FX-INF-SMALLT-01: 8 months over 19 districts are 8 time units, never 152 (246)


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


def draw(seed, phase, regime, reps, shift=0.0, months=MONTHS, districts=DISTRICTS, lag=LAG):
    key = f"fconc-size-v1/{seed}/{phase}/{regime}".encode("ascii")
    rng = random.Random(int.from_bytes(hashlib.sha256(key).digest(), "big"))
    return [statistic(monthly_losses(rng, regime, months, districts), shift, lag) for _ in range(reps)]


def exceed(values, critical):
    return sum(v is not None and v > critical for v in values)


def rehearse(seed, denominator, reps=REPS, months=MONTHS, districts=DISTRICTS, lag=LAG):
    band, nominal_pass = binomial_band(reps, denominator)
    critical = NormalDist().inv_cdf(1 - 1 / denominator)
    base_critical = critical
    initial = {}
    quantiles = []
    for regime in REGIMES:
        values = draw(seed, "screen", regime, reps, 0.0, months, districts, lag)
        initial[regime] = exceed(values, critical)
        # Uninformative runs cannot reject; placing them below every finite statistic preserves the denominator.
        ordered = sorted(-math.inf if v is None else v for v in values)
        quantiles.append(ordered[reps - reps // denominator - 1])
    calibrated = max(initial.values()) > band
    if calibrated:
        critical = max(quantiles)
    results = {}
    for regime in REGIMES:
        null = draw(seed, "recheck", regime, reps, 0.0, months, districts, lag)
        alt = draw(seed, "alternative", regime, reps, EFFECT, months, districts, lag)
        alt_count = exceed(alt, critical)
        results[regime] = {
            "screen_rejections": initial[regime], "fresh_null_rejections": exceed(null, critical),
            "null_unanswered": null.count(None), "alternative_unanswered": alt.count(None),
            "alternative_rejections": alt_count, "power": alt_count / reps, "power_shortfall": alt_count * 5 < reps * 4,
        }
    small_panel = [[float(t - j) for j in range(SMALL_T[1])] for t in range(SMALL_T[0])]
    small_means = mean_by_month(small_panel)
    return {
        "fixture": "FX-INF-NULL-01", "origin": "Synthetic", "mode": "Sim", "seed": str(seed),
        "script_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "test": "one-sided fixed-look DM-HAC, Bartlett kernel", "hac_lag": lag, "months": months,
        "sample_unit": "calendar_month", "districts_per_month": districts,
        "small_t_fixture": {"panel_cells": sum(map(len, small_panel)), "time_units": len(small_means),
                            "statistic": statistic(small_means)},
        "alternative_shift_sd": EFFECT, "replications_per_phase_per_regime": reps,
        "alpha": f"1/{denominator}", "exact_binomial_max": band,
        "six_independent_regime_pass_probability_at_exact_size": nominal_pass,
        "normal_critical": base_critical, "calibrated": calibrated, "critical": critical, "regimes": results,
        "fresh_null_within_band": all(r["fresh_null_rejections"] <= band for r in results.values()),
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--alpha", choices=("1/120", "1/40"), default="1/120")
    parser.add_argument("--months", type=int, default=MONTHS, help="time units at the analysis")
    parser.add_argument("--districts", type=int, default=DISTRICTS, help="series averaged into each time unit")
    parser.add_argument("--lag", type=int, default=LAG, help="Bartlett HAC lag (at least h - 1)")
    args = parser.parse_args()
    if args.months < 8 or args.districts < 1 or not 0 <= args.lag < args.months:
        parser.error("need months >= 8, districts >= 1 and 0 <= lag < months")
    receipt = rehearse(args.seed, int(args.alpha.split("/")[1]), REPS, args.months, args.districts, args.lag)
    print(json.dumps(receipt, separators=(",", ":"), sort_keys=True, allow_nan=False))
    raise SystemExit(0 if receipt["fresh_null_within_band"] else 4)
