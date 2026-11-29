#!/usr/bin/env python3
"""B3 gym arithmetic for RS-20261128-how-should-frankenconcrete-be (pane cc_2).

Stdlib only. Run: python3 -I deliverables/scripts/b3_gym_arith.py
Every input is either cited (MOR_CASE E-row) or labelled DESIGN/ASSUMED in the output.
Sections:
  S1  alpha_i spending and n_req; self-check against forestry E081 (283/343/681, 785/951/1891)
  S2  FC-1 decision volume and LLM-in-loop token Fermi (H-B3-A, H-B3-E)
  S3  Frozen-interpreter fuel for a dispatch argmin (H-B3-B vs forestry ADR-GYM-03 limits)
  S4  28-day strength lag: share of batches resolved inside a season window
  S5  Real-world day-randomized dispatch pilot: design effect, n_eff, days
  S6  Sim confirmation: clusters (seed x season) and CPU Fermi
  S7  Acceptance as GATE vs acceptance as PRICED consequence: overdesign Monte Carlo
  S8  Season-ladder clock ratios (R2 table vs this pass)
"""
import math
import random
from statistics import NormalDist

N = NormalDist()
z = N.inv_cdf


def alpha_i(i, alpha=0.05):
    return alpha / (i * (i + 1))


def n_req(sd_over_delta, alpha, power=0.8, two_sided=True):
    za = z(1 - alpha / 2) if two_sided else z(1 - alpha)
    return math.ceil(((za + z(power)) * sd_over_delta) ** 2)


def hr(t):
    print("\n" + "=" * 8 + " " + t + " " + "=" * 8)


# ---------------------------------------------------------------- S1
hr("S1 alpha spending and n_req (self-check vs forestry E081)")
for sd in (3.0, 5.0):
    vals = [n_req(sd / 0.5, 0.05), n_req(sd / 0.5, alpha_i(1)), n_req(sd / 0.5, alpha_i(10))]
    print(f"SD ${sd}/t, delta $0.50/t, two-sided: alpha=.05 -> {vals[0]}, request1 -> {vals[1]}, request10 -> {vals[2]}")
print("E081 expects 283/343/681 (SD 3) and 785/951/1891 (SD 5).")
print("alpha_i for i=1..10:", ", ".join(f"{alpha_i(i):.5f}" for i in range(1, 11)))
print("sum alpha_i, i=1..200 =", round(sum(alpha_i(i) for i in range(1, 201)), 5))

# ---------------------------------------------------------------- S2
hr("S2 FC-1 decision volume and LLM-in-loop Fermi")
loads_yr = 75294          # E356 (8 plants x 80,000 yd3 / 8.5 yd3)
op_days_yr = 250          # E356 basis
loads_day = loads_yr / op_days_yr
season_days = 30          # DESIGN: 6-week Pour window, 5-day weeks
loads_season = loads_day * season_days
dec_per_load = 4          # DESIGN: accept/assign plant/release time/load size
decisions_season = loads_season * dec_per_load
clusters, arms_llm, conditions = 200, 1, 6   # DESIGN: 200 CRN clusters, 1 LLM arm, 1 CS + 5 stresses
tok_per_call = 3000       # ASSUMED: observation frame + reasoning + action
print(f"loads/day {loads_day:.1f}; loads per 30-day Pour window {loads_season:,.0f}; decisions {decisions_season:,.0f}")
calls_A = decisions_season * clusters * arms_llm * conditions
print(f"H-B3-A (agent acts every event): {calls_A:,.0f} LLM calls per confirmation; "
      f"{calls_A * tok_per_call:.2e} tokens at {tok_per_call} tok/call")
# H-B3-E: agent live only at day-ahead epoch + exception hooks
epochs_day = 1 + 20       # DESIGN: one day-ahead schedule + <=20 exception hooks/day
calls_E = season_days * epochs_day * clusters * arms_llm * conditions
tok_E = 12000             # ASSUMED: richer frame at slow epochs
print(f"H-B3-E (day-ahead + <=20 exception hooks/day): {calls_E:,.0f} calls; {calls_E * tok_E:.2e} tokens at {tok_E} tok/call")
print(f"ratio A/E calls = {calls_A / calls_E:,.0f}x")
# think time: perishability window
print("Perishability: if the agent's mean think time per exception is T_think, each hooked load ages by T_think;")
for t_think_min in (0.5, 2, 5):
    print(f"  T_think={t_think_min} min -> share of a 90-min purchaser limit consumed: {t_think_min / 90:.1%}")

# ---------------------------------------------------------------- S3
hr("S3 interpreter fuel for an Event-clock dispatch argmin")
forestry_steps = 16384    # E066 ADR-GYM-03
for trucks, orders, ops in ((60, 10, 8), (150, 50, 12)):
    fuel = trucks * orders * ops
    print(f"{trucks} trucks x {orders} open orders x {ops} ops/score = {fuel:,} steps/epoch "
          f"({fuel / forestry_steps:.2f}x forestry's 16,384)")

# ---------------------------------------------------------------- S4
hr("S4 28-day lag: share of window batches resolved inside the window")
lag = 28 + 2              # C39 28-day break + ASSUMED 2-day reporting lag
for label, days in (("Pour 2 wk", 14), ("Pour 6 wk", 42), ("Quality 13 wk", 91), ("Quality 26 wk", 182)):
    share = max(0.0, (days - lag) / days)
    cycles = days / lag
    print(f"{label:14s} window {days:3d} d: resolved-in-window share {share:5.1%}; feedback cycles {cycles:4.1f}")

# ---------------------------------------------------------------- S5
hr("S5 real-world day-randomized dispatch pilot (one 8-plant network)")
m = round(loads_day)      # loads per day in the network
print(f"m = {m} loads/day; operating days/yr = {op_days_yr}")
print(" ICC   DE=1+(m-1)ICC   n_eff/yr  (both arms)")
for icc in (0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0):
    de = 1 + (m - 1) * icc
    print(f" {icc:4.2f}  {de:8.1f}       {loads_yr / de:9.0f}")
print("Effective loads needed (two-sided, power .8), d = delta/SD per load:")
for d in (0.05, 0.1, 0.2):
    for i in (1, 10):
        n = n_req(1 / d, alpha_i(i))
        # paired days: each arm gets half the days; effective per arm = n
        row = []
        for icc in (0.02, 0.05, 0.2):
            de = 1 + (m - 1) * icc
            days_per_arm = n * de / m
            row.append(f"ICC {icc}: {2 * days_per_arm:6.0f} d ({2 * days_per_arm / op_days_yr:4.1f} yr)")
        print(f"  d={d:4.2f} request {i:2d}: n_eff/arm {n:6d} | " + " | ".join(row))
print("Floor: at ICC -> 1 each operating day is one observation: 250 days/yr, 125 per arm.")

# ---------------------------------------------------------------- S6
hr("S6 Sim confirmation: clusters per condition and CPU Fermi")
D = season_days
print("n_req clusters = (z_{1-a/2}+z_.8)^2 * (SD_day/delta_day)^2 * (1+(D-1)rho)/D")
for sdr in (2, 5, 10):
    for rho in (0.0, 0.1, 0.3):
        f = (1 + (D - 1) * rho) / D
        n1 = math.ceil(((z(1 - alpha_i(1) / 2) + z(0.8)) ** 2) * sdr ** 2 * f)
        n10 = math.ceil(((z(1 - alpha_i(10) / 2) + z(0.8)) ** 2) * sdr ** 2 * f)
        print(f"  SD_day/delta_day {sdr:2d}, between-day rho {rho:3.1f}: request1 {max(n1, 80):5d}, request10 {max(n10, 80):5d} (80 floor)")
events_per_load = 12      # DESIGN: batch, load, leave, arrive, wait, pour start/end, washout, return, ...
us_per_event = 10         # ASSUMED, unmeasured; no cargo run in this pass
season_s = loads_season * events_per_load * us_per_event / 1e6
for n_cl, conds in ((200, 6), (500, 7), (1000, 7)):
    tot_h = n_cl * 2 * conds * season_s / 3600
    print(f"  {n_cl} clusters x 2 arms x {conds} conditions x {season_s:.2f} s/season = {tot_h:.2f} CPU-h")
# FC-4 company season with full-DES lower desks
plants_rmx = 30
loads_company_yr = loads_yr * plants_rmx / 8
yrs = 20
s_company = loads_company_yr * yrs * events_per_load * us_per_event / 1e6
print(f"  FC-4 company season, 30 RMX plants full DES, {yrs} yr: {s_company / 60:.1f} min/season; "
      f"200x2x6 -> {200 * 2 * 6 * s_company / 3600:,.0f} CPU-h (motivates reduced-order lower desks)")

# ---------------------------------------------------------------- S7
hr("S7 acceptance as GATE vs PRICED consequence (ACI 318 sec 26.12.3.1, f'c <= 5000)")
fc = 4000.0
rng = random.Random(20261128)


def draw(trials, ntests):
    return [[rng.gauss(0.0, 1.0) for _ in range(ntests)] for _ in range(trials)]


def fail_stats(Z, margin, s, bias_q=0.0, bias_frac=0.0, brng=None):
    """Return (P(any failure), mean failure-trigger events per test).
    Event = a test at which a single < f'c-500 or a 3-consecutive average < f'c is newly met."""
    any_fail = 0
    events = 0
    ntests = len(Z[0])
    for row in Z:
        vals = []
        for k, zz in enumerate(row):
            x = fc + margin + s * zz
            if bias_q and brng.random() < bias_q:
                x *= (1 - bias_frac)
            vals.append(x)
        f = False
        for k in range(ntests):
            ev = vals[k] < fc - 500
            if k >= 2 and (vals[k] + vals[k - 1] + vals[k - 2]) / 3 < fc:
                ev = True
            if ev:
                events += 1
                f = True
        any_fail += f
    return any_fail / len(Z), events / (len(Z) * ntests)


TR = 3000
Z30 = draw(TR, 30)
Z100 = draw(TR, 100)
s_list = (412, 512, 700)
margins = list(range(0, 3001, 50))
print("GATE semantics: smallest margin (psi above f'c) with P(any failure in project) <= target; CRN, "
      f"{TR} trials")
for s in s_list:
    for Zn, nt in ((Z30, 30), (Z100, 100)):
        out = []
        for target in (0.05, 0.01):
            mm = next((mg for mg in margins if fail_stats(Zn, mg, s)[0] <= target), None)
            out.append(f"P<={target:.2f}: {mm} psi")
        print(f"  s={s} N={nt:3d}: " + "; ".join(out))
print("  reference: ACI 301 required margin at s=512 is 693 psi (E248); observed NRMCA ~1,525 psi (E247)")
# testing bias (DESIGN inputs: q share of tests biased low by frac)
brng = random.Random(7)
for q, frac in ((0.05, 0.10), (0.10, 0.15)):
    mm = None
    for mg in margins:
        brng.seed(7)
        if fail_stats(Z100, mg, 512, q, frac, brng)[0] <= 0.05:
            mm = mg
            break
    print(f"  GATE with testing bias q={q}, low by {frac:.0%} (DESIGN inputs), s=512, N=100: margin {mm} psi")

usd_per_t = 170.0          # E248 assumption
psi_per_lb = 8.0           # E247
lb_per_t = 2204.62
usd_per_yd3_per_psi = usd_per_t / lb_per_t / psi_per_lb
yd3_per_test = 150.0       # R2 FACT[U] frequency (one test per 150 yd3)
cost_margin_per_test = usd_per_yd3_per_psi * yd3_per_test
print(f"PRICED semantics: margin cost ${usd_per_yd3_per_psi:.5f}/yd3/psi -> ${cost_margin_per_test:.3f} per test per psi")
print("  optimal margin m* = argmin  cost_margin_per_test*m + C_event*e(m)   (e = events per test, N=100 CRN)")
grid = list(range(0, 2001, 25))
for s in s_list:
    ev = {mg: fail_stats(Z100, mg, s)[1] for mg in grid}
    row = []
    for C in (5_000, 20_000, 100_000, 1_000_000):
        best = min(grid, key=lambda mg: cost_margin_per_test * mg + C * ev[mg])
        exp_cost_yd3 = (cost_margin_per_test * best + C * ev[best]) / yd3_per_test
        row.append(f"C=${C:>9,}: m*={best:4d} (${exp_cost_yd3:5.2f}/yd3)")
    print(f"  s={s}: " + " | ".join(row))
# value of reducing s at fixed C
C = 20_000
for s in (412, 512, 700):
    ev = {mg: fail_stats(Z100, mg, s)[1] for mg in grid}
    best = min(grid, key=lambda mg: cost_margin_per_test * mg + C * ev[mg])
    print(f"  C=$20,000: s={s} -> m*={best} psi, cementitious premium ${usd_per_yd3_per_psi * best:.2f}/yd3")
# implied C at observed margin 1,525: events vanishingly rare; report e(m) there
ev1525 = fail_stats(Z100, 1525, 512)[1]
print(f"  at observed margin 1,525 psi, s=512: events/test = {ev1525:.2e} in {TR}x100 CRN draws "
      "(0 => implied C_event exceeds what this sample can resolve)")
pf_single = N.cdf((-500 - 1525) / 512)
pf_avg = N.cdf(-1525 * math.sqrt(3) / 512)
e_analytic = pf_single + pf_avg
d_e = (N.pdf((-500 - 1525) / 512) / 512 + N.pdf(-1525 * math.sqrt(3) / 512) * math.sqrt(3) / 512)
print(f"  analytic upper bound on events/test at 1,525: {e_analytic:.2e}; -de/dm = {d_e:.2e} per psi")
print(f"  C_event that makes 1,525 psi first-order optimal: ${cost_margin_per_test / d_e:,.0f} per event")

# ---------------------------------------------------------------- S8
hr("S8 clock and season ratios")
r2 = [("Pour", 6 / 52, "daily"), ("Campaign", 1.5, "weekly"), ("Commercial", 4, "monthly"),
      ("Network", 15, "quarterly"), ("Franchise", 40, "annual")]
close_days = {"daily": 1, "weekly": 7, "monthly": 30.4, "quarterly": 91.3, "annual": 365.25}
print("R2 seasons: neighbour ratios of close cadence and of max/min horizon")
r2h = [("Pour", 2 / 52, 6 / 52), ("Campaign", 1.0, 1.5), ("Commercial", 3, 5), ("Network", 10, 20), ("Franchise", 30, 50)]
for (a, ca), (b, cb) in zip([(x[0], x[2]) for x in r2], [(x[0], x[2]) for x in r2][1:]):
    print(f"  close {a}->{b}: {close_days[cb] / close_days[ca]:.1f}x")
for (a, lo_a, hi_a), (b, lo_b, hi_b) in zip(r2h, r2h[1:]):
    print(f"  horizon {a}->{b}: min ratio {lo_b / hi_a:.1f}x")
ours = [("Pour", "D", 1), ("Quality/Campaign", "W", 7), ("Commercial", "Q", 91.3), ("Network", "Y", 365.25),
        ("Franchise", "X", 3652.5)]
print("This pass: anchor clock per season kind (parent/child ratios)")
for (a, ca, da), (b, cb, db) in zip(ours, ours[1:]):
    print(f"  {a}({ca}) -> {b}({cb}): {db / da:.1f}x")
