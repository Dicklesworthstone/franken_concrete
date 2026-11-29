"""P01: economically removable overdesign under ACI 318 acceptance risk.

Run: python3 -I overdesign_breakeven.py

Inputs (labels):
  f'c 4,121 psi, s 512 psi, increment 37% (E247, NRMCA NQB 2026; self-selected sample, E355)
  8 psi per lb cementitious (E247); one strength test per 150 yd3 (R2:432, FACT[U])
  ACI 318 rule: no 3-consecutive average < f'c; no single test < f'c - 500 (E241)
  cement delivered $/t (metric): 160 mill (E203) + 22 inland (DR:79 illustrative) = 182
  C_fail: cost of one acceptance-failure event per project (ASSUMED; no corpus figure; DR:121)
  tests i.i.d. normal (as E254/E255) and an AR(1) rho=0.3 sensitivity (ASSUMED)
Outputs: optimal margin m* - f'c, removable psi and lb/yd3 vs the observed 1,525 psi margin.
"""
import math
import random

FC = 4121.0
OBS_MARGIN = 0.37 * FC          # 1524.8 psi (E248)
PSI_PER_LB = 8.0
YD3_PER_TEST = 150.0
LB_PER_T = 2204.62


def p_fail(mean, s, n_tests, rho, trials, rng):
    fails = 0
    a = math.sqrt(1 - rho * rho)
    for _ in range(trials):
        z = rng.gauss(0, 1)
        x = []
        for i in range(n_tests):
            if i:
                z = rho * z + a * rng.gauss(0, 1)
            x.append(mean + s * z)
        bad = any(v < FC - 500 for v in x)
        if not bad:
            for i in range(n_tests - 2):
                if (x[i] + x[i + 1] + x[i + 2]) / 3.0 < FC:
                    bad = True
                    break
        fails += bad
    return fails / trials


def run(s, rho, n_tests, cement_t, c_fails, trials, seed=20261128):
    rng = random.Random(seed)
    vol = n_tests * YD3_PER_TEST
    usd_per_psi_project = vol * (1.0 / PSI_PER_LB) * cement_t / LB_PER_T
    grid = list(range(400, 1801, 50))
    pf = {m: p_fail(FC + m, s, n_tests, rho, trials, rng) for m in grid}
    out = {}
    for c in c_fails:
        best = min(grid, key=lambda m: m * usd_per_psi_project + pf[m] * c)
        out[c] = best
    return pf, out, usd_per_psi_project


if __name__ == "__main__":
    cement_t = 182.0
    trials = 6000
    print(f"observed margin {OBS_MARGIN:.1f} psi; ACI301 required at s=512: "
          f"{max(1.34 * 512, 2.33 * 512 - 500):.1f}; at s=650: {max(1.34 * 650, 2.33 * 650 - 500):.1f}")
    print(f"MC trials per grid point: {trials}; seed 20261128; Python random.gauss")
    c_fails = [20_000, 100_000, 500_000, 2_000_000]
    for s, rho in [(512, 0.0), (512, 0.3), (650, 0.0), (650, 0.3)]:
        n = 30
        pf, best, upp = run(s, rho, n, cement_t, c_fails, trials)
        print(f"\n s={s} rho={rho} N={n} tests ({n * YD3_PER_TEST:.0f} yd3/project); "
              f"cement ${cement_t}/t -> ${upp:.2f} per psi of margin per project")
        print("  P(fail>=1) at margin psi:",
              ", ".join(f"{m}:{pf[m] * 100:.2f}%" for m in (600, 700, 800, 900, 1000, 1200, 1400, 1500, 1800)))
        for c, m in best.items():
            rem_psi = max(0.0, OBS_MARGIN - m)
            print(f"  C_fail ${c:>9,}: optimal margin {m} psi; removable {rem_psi:.0f} psi = "
                  f"{rem_psi / PSI_PER_LB:.0f} lb/yd3 ({rem_psi / (OBS_MARGIN - 693) * 100:.0f}% of the 832 psi excess); "
                  f"saving ${rem_psi / PSI_PER_LB * cement_t / LB_PER_T:.2f}/yd3")
