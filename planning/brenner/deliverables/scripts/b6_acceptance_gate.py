#!/usr/bin/env python3
"""B6 acceptance-gate arithmetic (pass B6, sub_6).

Run from the workspace root:  python3 -I deliverables/scripts/b6_acceptance_gate.py

Question: if ACI 318 acceptance is a never-priced hard gate on OUTCOMES, which mix margin does a
gym select? If instead the outcome is a priced contract consequence above a documented-s f'cr floor,
where does the optimum sit, and how sensitive is it to the (unknown) consequence cost per event?

Inputs and labels
- ACI 318-19 26.12.3.1 (MOR_CASE E241, FACT): (a) every average of 3 consecutive tests >= f'c;
  (b) no single test < f'c - 500 psi when f'c <= 5000 psi.
- ACI SPEC-301-20 f'cr (E242, DIGEST of Snell 2024): max(f'c + 1.34 s, f'c + 2.33 s - 500).
- NRMCA 2026 Quality Benchmark (E247, FACT): s = 512 psi; strength increment 37% (~1525 psi);
  8 psi per lb/yd3 of cementitious material.
- Cementitious price $170/t (the assumption used in E248). DESIGN input.
- Sampling: one strength test per 150 yd3 [U] (ACI 318 26.12.2.1 as commonly summarised).
- Project = N = 30 tests (the E253-E255 convention). i.i.d. normal tests (same as E253-E255).
- Field-handling bias b lowers measured strength below true specimen-relevant strength (CON-MS-11).
  b values are DESIGN sensitivities, not measurements.
- Gate campaign sizes K = 80 (forestry 80-pair floor, E072) and K = 242 (forestry n per condition, E072).
"""
import math

import numpy as np

FC = 4000.0
LB_PER_PSI = 1.0 / 8.0                    # E247
PRICE_PER_LB = 170.0 / 2204.62            # $/lb at $170/t (E248 assumption)
COST_PER_PSI_YD3 = PRICE_PER_LB * LB_PER_PSI
YD3_PER_TEST = 150.0                      # [U]
N_TESTS = 30
VOL = N_TESTS * YD3_PER_TEST
SEED = 20261128
TRIALS = 400_000


def fcr(fc, s):
    return max(fc + 1.34 * s, fc + 2.33 * s - 500.0)


def phi(x):
    return math.exp(-0.5 * x * x) / math.sqrt(2 * math.pi)


def Phi(x):
    return 0.5 * math.erfc(-x / math.sqrt(2))


def expected_events(m, s, n=N_TESTS):
    """Exact by linearity: failing 3-windows (a) + failing single tests (b); m = measured margin."""
    return (n - 2) * Phi(-m * math.sqrt(3) / s) + n * Phi(-(m + 500.0) / s)


def d_expected_events(m, s, n=N_TESTS):
    return -(n - 2) * (math.sqrt(3) / s) * phi(m * math.sqrt(3) / s) - n * (1.0 / s) * phi((m + 500.0) / s)


def mc_any_fail(margins, s, z):
    """P(project has >= 1 failure) and E[# tests that trigger] for each measured margin (CRN)."""
    out = []
    for m in margins:
        t = FC + m + s * z                       # trials x N
        b_fail = t < FC - 500.0
        w = (t[:, :-2] + t[:, 1:-1] + t[:, 2:]) / 3.0
        a_fail = w < FC
        trig = b_fail.copy()
        trig[:, 2:] |= a_fail                    # test i triggers if (b) at i or window ending at i fails
        anyf = trig.any(axis=1)
        out.append((m, anyf.mean(), trig.sum(axis=1).mean()))
    return out


def priced_optimum(c_event, s, bias, m_floor):
    """argmin over true margin M >= m_floor of cement cost(M) + C * E[events](M - bias)."""
    best = None
    for M in np.arange(m_floor, 3000.0, 1.0):
        cost = COST_PER_PSI_YD3 * M * VOL + c_event * expected_events(M - bias, s)
        if best is None or cost < best[1]:
            best = (M, cost)
    return best[0]


def implied_c(M, s, bias):
    """Consequence cost per event that makes true margin M a first-order optimum."""
    return COST_PER_PSI_YD3 * VOL / (-d_expected_events(M - bias, s))


def main():
    rng = np.random.default_rng(SEED)
    z = rng.standard_normal((TRIALS, N_TESTS))
    print(f"cement cost per psi per yd3 = ${COST_PER_PSI_YD3:.5f}; 100 psi = ${100*COST_PER_PSI_YD3:.3f}/yd3")
    for s in (412.0, 512.0):
        print(f"f'cr(f'c=4000, s={s:.0f}) = {fcr(FC, s):.2f}  (margin {fcr(FC, s) - FC:.2f})")
    s = 512.0
    m_floor = fcr(FC, s) - FC
    nrmca = 0.37 * 4121.0
    print(f"NRMCA observed increment 0.37*4121 = {nrmca:.1f} psi; excess over floor = {nrmca - m_floor:.1f} psi"
          f" = ${(nrmca - m_floor) * COST_PER_PSI_YD3:.2f}/yd3")

    print("\n[T1a] Gate design: acceptance outcome is a hard gate; campaign passes only if all K projects pass")
    print("margin  P(any fail,N=30)  E[trig tests]  E[events exact]  P(all pass K=80)  P(all pass K=242)")
    margins = [m_floor, 900, 1100, 1300, 1400, 1525, 1600, 1700, 1800, 2000]
    for m, p, e in mc_any_fail(margins, s, z):
        print(f"{m:6.0f}  {p:16.5f}  {e:13.5f}  {expected_events(m, s):15.6f}  {(1-p)**80:16.4f}  {(1-p)**242:17.4f}")
    # minimal margin for P(all pass) >= 0.95 at K = 80 and 242
    grid = list(range(int(m_floor), 2600, 25))
    res = mc_any_fail(grid, s, z)
    for K in (80, 242):
        for target in (0.5, 0.95):
            mm = next((m for m, p, _ in res if (1 - p) ** K >= target), None)
            print(f"min margin with P(all {K} pass) >= {target}: {mm} psi")

    print("\n[T1b] Priced design: floor at f'cr; optimum true margin M* vs consequence cost per event C")
    print("    C/event   s=512,b=0   s=512,b=250   s=512,b=500   s=700,b=0")
    m_floor_700 = fcr(FC, 700.0) - FC
    for c in (1e3, 3e3, 1e4, 3e4, 1e5, 3e5, 1e6, 1e7):
        r = [priced_optimum(c, 512.0, b, m_floor) for b in (0.0, 250.0, 500.0)]
        r.append(priced_optimum(c, 700.0, 0.0, m_floor_700))
        print(f"{c:11.0f}  {r[0]:10.0f}  {r[1]:12.0f}  {r[2]:12.0f}  {r[3]:10.0f}")
    print(f"(floor for s=700: margin {m_floor_700:.1f})")

    print("\n[T1c] Implied consequence cost per event that rationalises the NRMCA margin (1525 psi)")
    for b in (0.0, 250.0, 500.0):
        print(f"  s=512, bias={b:.0f}: C* = ${implied_c(nrmca, 512.0, b):,.0f} per event")
    print(f"  s=700, bias=0  : C* = ${implied_c(nrmca, 700.0, 0.0):,.0f} per event")
    print(f"  project concrete value at $185/yd3 (DR:109 base) = ${185*VOL:,.0f}")

    print("\n[T1d] FC-1 season stakes: overdesign foil vs floor, 640,000 yd3/yr (E356) over a 4-week Pour season")
    season_yd3 = 640_000 * 4 / 52
    print(f"  season volume {season_yd3:,.0f} yd3; extra cementitious cost of 1525 vs floor margin = "
          f"${season_yd3 * (nrmca - m_floor) * COST_PER_PSI_YD3:,.0f}")
    for c in (1e4, 1e5):
        ev_floor = expected_events(m_floor, s) / VOL * season_yd3
        ev_over = expected_events(nrmca, s) / VOL * season_yd3
        print(f"  C=${c:,.0f}: expected consequence cost at floor ${ev_floor*c:,.0f} vs at 1525 ${ev_over*c:,.0f}"
              f" (events {ev_floor:.2f} vs {ev_over:.4f})")

    print("\n[T1e] Headroom per FC-1 Pour season: expected cost of each constant foil minus the oracle-adaptive M*")
    print("  (true margin; floor from the producer's own s; season 49,231 yd3; projects of 30 tests)")
    print("      C   bias     s   floorM   M*   foil06(floor)-M*   foil02(1525)-M*")
    nproj = season_yd3 / VOL

    def season_cost(M, c, b, s_):
        return nproj * (COST_PER_PSI_YD3 * M * VOL + c * expected_events(M - b, s_))

    for c in (3e3, 3e4, 3e5):
        for b in (0.0, 500.0):
            for s_ in (400.0, 700.0):
                fl = fcr(FC, s_) - FC
                ms = priced_optimum(c, s_, b, fl)
                best = season_cost(ms, c, b, s_)
                f06 = season_cost(fl, c, b, s_) - best
                f02 = season_cost(max(nrmca, fl), c, b, s_) - best
                print(f"  {c:7.0f} {b:5.0f} {s_:5.0f} {fl:7.0f} {ms:5.0f} {f06:17,.0f} {f02:17,.0f}")


if __name__ == "__main__":
    main()
