"""P03 toy 1: ACI 318 acceptance as a zero-tolerance per-episode gate.

Question: under the forestry promotion rule (3) "every legal requirement is Compliant in every
episode" (franken_forestry plan 5830-5831) with OPEN-GYM-12's fail-closed default "every rule
hard until declared priced" (plan 6275), what mean strength must a candidate run so that a
confirmation request passes the gate? Compare with ACI 301 f'cr and NRMCA observed practice.

Inputs (all cited in MOR_CASE):
  f'c = 4,000 psi; s = 512 psi (NRMCA 2026 weighted SD, E247)
  ACI 318-19 26.12.3.1: every avg of 3 consecutive tests >= f'c; no test < f'c - 500 (E241)
  ACI 301 f'cr at s=512: 4,693 psi (E248)
  NRMCA practice: +37% over specified (E247) -> 5,480 psi at f'c 4,000
  8 psi per lb cementitious (E247); $170/t -> $0.0771/lb (E248); +2% GWP per 100 psi (E244)
  Episode test counts: 30, 100, and 327 (4-week FC-1 season on R2's 8-plant network,
  640,000 yd3/yr (E356) * 28/365 / 150 yd3 per test; the 150 yd3 frequency is an ASSUMPTION)
  Episodes per request: 242 x 4 = 968 and 391 x 4 = 1,564 (forestry power register, plan 6169-6175)
Model: i.i.d. normal tests (same simplification as E253-E255). Toy; mechanism and sign only.
"""
from statistics import NormalDist
import math
import random

FC = 4000.0
S = 512.0
FCR = 4693.0
NRMCA = 1.37 * FC
PSI_PER_LB = 8.0
USD_PER_LB = 170.0 / 2204.62
N = NormalDist()


def p_single(mu):
    return N.cdf((FC - 500.0 - mu) / S)


def p_avg3(mu):
    return N.cdf((FC - mu) / (S / math.sqrt(3.0)))


def p_episode_approx(mu, n_tests):
    """Independence approximation; overlapping avg-of-3 events are positively correlated,
    so this overstates P(fail) slightly. Validated against Monte Carlo below."""
    a = p_single(mu)
    b = p_avg3(mu)
    return 1.0 - (1.0 - a) ** n_tests * (1.0 - b) ** max(n_tests - 2, 0)


def p_episode_mc(mu, n_tests, episodes, rng):
    fails = 0
    for _ in range(episodes):
        x = [rng.gauss(mu, S) for _ in range(n_tests)]
        bad = any(v < FC - 500.0 for v in x)
        if not bad:
            for i in range(n_tests - 2):
                if (x[i] + x[i + 1] + x[i + 2]) / 3.0 < FC:
                    bad = True
                    break
        fails += bad
    return fails / episodes


def p_request_pass(mu, n_tests, n_episodes):
    return (1.0 - p_episode_approx(mu, n_tests)) ** n_episodes


def min_mu(n_tests, n_episodes, target):
    lo, hi = 3000.0, 9000.0
    for _ in range(80):
        mid = 0.5 * (lo + hi)
        if p_request_pass(mid, n_tests, n_episodes) >= target:
            hi = mid
        else:
            lo = mid
    return hi


def main():
    rng = random.Random(20261128)
    print("== Validation: independence approximation vs Monte Carlo (P episode has >=1 failure)")
    for mu in (FCR, 5000.0, NRMCA):
        for n in (30, 100):
            mc = p_episode_mc(mu, n, 4000, rng)
            print(f"  mu={mu:7.1f} N={n:3d}  approx={p_episode_approx(mu, n):.4f}  mc={mc:.4f}")

    print("\n== P(all episodes Compliant) in one confirmation request")
    print("  mean_psi   N_tests  episodes  P_episode_fail  P_request_pass")
    for mu in (FCR, NRMCA, 6000.0, 6200.0):
        for n in (30, 100, 327):
            for e in (968, 1564):
                pe = p_episode_approx(mu, n)
                pr = p_request_pass(mu, n, e)
                print(f"  {mu:8.1f}  {n:7d}  {e:8d}  {pe:14.3e}  {pr:14.3e}")

    print("\n== Minimum mean strength for P(request passes gate) >= target")
    print("  N_tests episodes target  min_mean  over_fcr_psi  over_NRMCA_psi  extra_lb_vs_fcr"
          "  extra_usd_yd3_vs_fcr  extra_GWP_pct_vs_fcr")
    for n in (30, 100, 327):
        for e in (968, 1564):
            for target in (0.50, 0.95):
                m = min_mu(n, e, target)
                over = m - FCR
                lb = over / PSI_PER_LB
                print(f"  {n:7d} {e:8d} {target:6.2f}  {m:8.1f}  {over:12.1f}  {m - NRMCA:14.1f}"
                      f"  {lb:15.1f}  {lb * USD_PER_LB:20.2f}  {2.0 * over / 100.0:20.1f}")

    print("\n== Reference: NRMCA E248 excess over f'cr")
    exc = NRMCA - FCR
    print(f"  NRMCA mean {NRMCA:.0f} - f'cr {FCR:.0f} = {exc:.0f} psi = {exc / PSI_PER_LB:.1f} lb"
          f" = ${exc / PSI_PER_LB * USD_PER_LB:.2f}/yd3")


if __name__ == "__main__":
    main()
