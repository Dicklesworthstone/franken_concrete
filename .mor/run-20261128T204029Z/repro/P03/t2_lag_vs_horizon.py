"""P03 toy 2: 28-day strength lag against an FC-1 Pour season of 2-6 weeks.

R2 sec 9.1 (R2:673) gives FC-1 a Pour season of 2-6 weeks, requirements "ACI acceptance handled
per contract", and a terminal mark of "open orders, customer churn hazard, fleet condition": no
open quality exposure. Strength resolves at 28 days (MOR_CASE horizon line 68).

Two scoring rules for acceptance consequences (when acceptance is NOT a zero-tolerance gate):
  A  cash-only: a consequence counts only if its cash lands inside the episode [0, H]
  B  liability at delivery: the sealed expected consequence of each load is posted to L when
     the load is delivered (forestry ADR-GYM-05 "liabilities post at the triggering action")

Inputs: f'c 4,000; s 512 (E247); ACI 318 criteria (E241); 8 psi/lb and $0.0771/lb (E247, E248);
BL-C2 fixed overdesign at NRMCA practice, mean 1.37 f'c (E247). ASSUMED (no public source,
DR:121): consequence cash per failure event C_f in {2,500; 10,000; 40,000} USD, landing 21 days
after the 28-day result; one test per 150 yd3. Season volume: 49,096 yd3 per 28 days (E356 * 28/365).
Toy: mechanism and sign only.
"""
from statistics import NormalDist
import math

FC, S = 4000.0, 512.0
USD_PER_LB = 170.0 / 2204.62
PSI_PER_LB = 8.0
YD3_PER_TEST = 150.0
LAG_RESULT = 28.0
LAG_CASH = 21.0
VOL_PER_DAY = 640000.0 / 365.0
N = NormalDist()
BL_MARGIN = 0.37 * FC          # NRMCA practice, mean 5,480
FCR_MARGIN = 693.0             # ACI 301 at s = 512 (E248)


def fail_rate_per_test(mu):
    """Rate of acceptance-failure events per test (single-test plus running avg-of-3 criterion)."""
    p1 = N.cdf((FC - 500.0 - mu) / S)
    p3 = N.cdf((FC - mu) / (S / math.sqrt(3.0)))
    return p1 + p3


def cement_usd_per_yd3(margin):
    return margin / PSI_PER_LB * USD_PER_LB


def frac_cash_inside(h):
    return max(0.0, h - LAG_RESULT - LAG_CASH) / h


def frac_result_inside(h):
    return max(0.0, h - LAG_RESULT) / h


def cost_per_yd3(margin, c_f, weight):
    mu = FC + margin
    return cement_usd_per_yd3(margin) + weight * fail_rate_per_test(mu) * c_f / YD3_PER_TEST


def argmin_margin(c_f, weight, lo=0.0, hi=2500.0, step=1.0):
    best_m, best_c = lo, float("inf")
    m = lo
    while m <= hi:
        c = cost_per_yd3(m, c_f, weight)
        if c < best_c:
            best_m, best_c = m, c
        m += step
    return best_m, best_c


def main():
    print("== Share of a season's acceptance results / consequence cash that land inside H")
    for h in (14.0, 28.0, 42.0, 45.0):
        print(f"  H={h:4.0f} d  results inside={frac_result_inside(h):5.1%}  cash inside={frac_cash_inside(h):5.1%}")

    print("\n== Optimal mean margin over f'c (psi) and per-yd3 cost, by scoring rule and C_f")
    print("  rule  C_f      H    opt_margin  cost_usd_yd3  vs_BL_usd_yd3  vs_BL_usd_season")
    for c_f in (2500.0, 10000.0, 40000.0):
        for h in (28.0, 42.0):
            w_a = frac_cash_inside(h)
            m_a, _ = argmin_margin(c_f, w_a)
            # true per-yd3 cost of the A-optimal policy and of BL, with consequences counted (rule B)
            true_a = cost_per_yd3(m_a, c_f, 1.0)
            true_bl = cost_per_yd3(BL_MARGIN, c_f, 1.0)
            scored_a = cost_per_yd3(m_a, c_f, w_a)
            scored_bl = cost_per_yd3(BL_MARGIN, c_f, w_a)
            vol = VOL_PER_DAY * h
            print(f"  A    {c_f:7.0f} {h:4.0f}  {m_a:10.0f}  {scored_a:12.3f}  {scored_bl - scored_a:+13.3f}"
                  f"  {(scored_bl - scored_a) * vol:+16,.0f}   (true gain {true_bl - true_a:+.3f}/yd3)")
        m_b, c_b = argmin_margin(c_f, 1.0)
        true_bl = cost_per_yd3(BL_MARGIN, c_f, 1.0)
        print(f"  B    {c_f:7.0f}  any  {m_b:10.0f}  {c_b:12.3f}  {true_bl - c_b:+13.3f}"
              f"  {(true_bl - c_b) * VOL_PER_DAY * 28.0:+16,.0f}   (28-day season)")

    print("\n== Model-conditionality under rule B: margin tuned to one C_f, scored under another")
    print("  tuned_C_f  true_C_f  margin  gain_vs_BL_usd_yd3")
    for tuned in (2500.0, 10000.0, 40000.0):
        m, _ = argmin_margin(tuned, 1.0)
        for true in (2500.0, 10000.0, 40000.0):
            g = cost_per_yd3(BL_MARGIN, true, 1.0) - cost_per_yd3(m, true, 1.0)
            print(f"  {tuned:9.0f} {true:9.0f} {m:7.0f}  {g:+.3f}")

    print("\n== Per-test failure-event rate at reference means")
    for name, mg in (("mean=f'c", 0.0), ("f'cr", FCR_MARGIN), ("NRMCA", BL_MARGIN)):
        print(f"  {name:9s} margin {mg:6.0f}  rate/test {fail_rate_per_test(FC + mg):.3e}")


if __name__ == "__main__":
    main()
