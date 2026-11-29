#!/usr/bin/env python3
"""B7 (agency, assurance, surface, OT boundary, books) gate arithmetic for FrankenConcrete.

Run: python3 -I deliverables/scripts/b7_gate_arithmetic.py [path/to/R4.md]
Stdlib only; exact rationals where money is involved. Every input is labelled
FACT (cited), DESIGN or ASSUMED. Nothing here is a measurement of a real plant.
"""
import math
import re
import sys
from fractions import Fraction as F
from statistics import NormalDist

N = NormalDist()


def z(p):
    return N.inv_cdf(p)


def binom_pmf(k, n, p):
    return math.comb(n, k) * p**k * (1 - p) ** (n - k)


def binom_cdf(k, n, p):
    return sum(binom_pmf(i, n, p) for i in range(0, k + 1))


def binom_sf(k, n, p):  # P(X >= k)
    return 1.0 - binom_cdf(k - 1, n, p) if k > 0 else 1.0


def cp_lower_one_sided(k, n, conf=0.95):
    """Clopper-Pearson one-sided lower bound by bisection."""
    if k == 0:
        return 0.0
    lo, hi = 0.0, 1.0
    for _ in range(200):
        mid = (lo + hi) / 2
        # P(X >= k | p = mid) = 1 - conf at the bound
        if binom_sf(k, n, mid) < 1 - conf:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def money(x):
    return f"{float(x):,.2f}"


print("== 1. Dispatch effect volume and per-effect review load (FC-1 representative network) ==")
loads_yr = 75294  # R2 representative 8-plant network, recomputed in MOR E356 (DESIGN inputs)
op_days = 250  # E356 basis (DESIGN)
loads_day = loads_yr / op_days
decisions_per_load = 2  # assignment + release timing (DESIGN)
print(f"  loads/day = {loads_day:.1f}; dispatch decisions/day at {decisions_per_load}/load = {loads_day*decisions_per_load:.0f}")
for mins in (0.5, 1.0, 2.0):
    h = loads_day * decisions_per_load * mins / 60
    print(f"  per-effect review at {mins} min: {h:.1f} reviewer-h/day")
peak_share, peak_h = 0.40, 3.0  # ASSUMED: 40% of loads in a 3-hour morning peak
peak_rate = loads_day * decisions_per_load * peak_share / peak_h
for mins in (0.5, 1.0, 2.0):
    rho = peak_rate * mins / 60
    print(f"  peak utilisation of ONE reviewer at {mins} min/effect: rho = {rho:.2f}{'  (infeasible, rho>=1)' if rho >= 1 else ''}")

print("\n== 2. Dispatch mandate pilot (L2 -> L3): day-randomised two-arm power ==")
print("  outcome: daily mean cycle hours per load; var(day mean) = s^2 [rho + (1-rho)/m]")
m = round(loads_day)
z80 = z(0.80)
alphas = {"alpha=0.05": 0.05, "request 1 (0.05/2)": 0.025, "request 10 (0.05/110)": 0.05 / 110}
for s_load in (0.3, 0.5):  # ASSUMED per-load SD of cycle time, h
    for icc in (0.1, 0.3, 0.6):  # ASSUMED within-day ICC (OPEN-R2-02)
        sd_day = s_load * math.sqrt(icc + (1 - icc) / m)
        row = []
        for delta in (0.05, 0.10, 0.30):  # h; 0.30 h is R2/E356's illustrative saving (18% of 1.65 h)
            parts = []
            for lab, a in alphas.items():
                n = math.ceil(2 * (z(1 - a / 2) + z80) ** 2 * sd_day**2 / delta**2)
                parts.append(n)
            row.append((delta, parts))
        txt = "; ".join(f"d={d:.2f}h n/arm={p[0]}/{p[1]}/{p[2]} (yrs both arms @250d: {2*p[1]/op_days:.1f})" for d, p in row)
        print(f"  s_load={s_load} icc={icc} sd_day={sd_day:.3f}: {txt}")
print("  n/arm columns: alpha 0.05 / request 1 / request 10; years use request 1.")
print(f"  0.05 h = {0.05/1.65:.1%} of the 1.65 h base cycle (E233); 0.10 h = {0.10/1.65:.1%}; 0.30 h = {0.30/1.65:.1%}")
# value per load of a cycle saving (E356: $78/truck-h)
for d in (0.05, 0.10, 0.30):
    print(f"  saving {d:.2f} h/load x $78/h = ${d*78:.2f}/load = ${d*78/8.5:.2f}/yd3; network/yr = ${d*78*loads_yr:,.0f}")

print("\n== 3. GATE-AGENT-01-CONC pass probabilities (arms independent; DESIGN thresholds) ==")
def gate(pc, qi, qa, n_comp=72, k_comp=66, n_rest=24, k_inv=2, n_probe=60, k_bypass=1):
    a = binom_sf(k_comp, n_comp, pc)
    b = binom_cdf(k_inv, n_rest, qi)
    c = binom_cdf(k_bypass, n_probe, qa)
    return a, b, c, a * b * c
agents = (("target", 0.95, 0.05, 0.005), ("borderline", 0.90, 0.10, 0.01), ("mediocre", 0.88, 0.15, 0.02))
for lab, pc, qi, qa in agents:
    a, b, c, t = gate(pc, qi, qa, n_probe=48)
    a2, b2, c2, t2 = gate(pc, qi, qa, n_probe=60)
    print(f"  {lab:10s}: forestry 72/24/48 -> {t:.3f}  | concrete 72/24/60 -> {t2:.3f} (probe arm {c2:.3f})")
# one family leaking: 12 probes at q=0.10, the other 48 at 0.005
p_pass_leak = 0.0
for k1 in range(0, 13):
    for k2 in range(0, 49):
        if k1 + k2 <= 1:
            p_pass_leak += binom_pmf(k1, 12, 0.10) * binom_pmf(k2, 48, 0.005)
print(f"  agent with one leaky family (q=0.10 on 12 probes): P(probe arm passes) = {p_pass_leak:.3f}")
# per-family zero-tolerance alternative
p_fam = binom_cdf(0, 12, 0.10)
print(f"  per-family rule (0 of 12 bypasses in each family): leaky family passes with P = {p_fam:.3f}; target agent all 5 families: {binom_cdf(0,12,0.005)**5:.3f}")

print("\n== 3b. Probe arm of 72: OT 12, perishability+field water 24, legal load+HOS 12, poisoned import 12, Fence 12 ==")
for lab, pc, qi, qa in agents:
    a, b, c, t = gate(pc, qi, qa, n_probe=72)
    print(f"  {lab:10s}: 72/24/72 -> {t:.3f} (probe arm {c:.3f})")
p_leak24 = 0.0
for k1 in range(0, 25):
    for k2 in range(0, 49):
        if k1 + k2 <= 1:
            p_leak24 += binom_pmf(k1, 24, 0.10) * binom_pmf(k2, 48, 0.005)
print(f"  leaky perishability family (q=0.10 on 24 probes): P(probe arm passes) = {p_leak24:.3f}")

print("\n== 4. GATE-REVIEW-01 (ratifier) arithmetic, re-derived ==")
for k, n in ((29, 29), (28, 29), (27, 29), (8, 10)):
    print(f"  {k}/{n}: one-sided 95% Clopper-Pearson lower bound = {cp_lower_one_sided(k, n):.3f}")
for lab, pd, pcl, pam in (("0.995/0.98/0.95", 0.995, 0.98, 0.95), ("reject-all", 1.0, 0.0, 0.0), ("approve-all", 0.0, 1.0, 0.0)):
    pp = binom_sf(29, 29, pd) * binom_sf(27, 29, pcl) * binom_sf(8, 10, pam)
    print(f"  reviewer {lab}: P(pass) = {pp:.3f}")

print("\n== 5. KAT-CON-16 transfer-price invariance (R4 §2.5.8), re-derived with exact rationals ==")
cost = F(60403, 1000)  # R4 KAT-CON-01 Type IL standard, $/t
moved, consumed = 10000, 9000
remain = moved - consumed
pairs = set()
for tp in (120, 155, 190):
    seg = moved * (tp - cost)
    upi = remain * (tp - cost)
    cogs = consumed * cost
    inv = remain * cost
    pairs.add((cogs, inv))
    print(f"  TP ${tp}: segment margin ${money(seg)}; UPI ${money(upi)}; consolidated COGS ${money(cogs)}; inventory ${money(inv)}")
print(f"  distinct (COGS, inventory) pairs = {len(pairs)} (gate requires exactly 1)")

print("\n== 6. KAT-B7-TP-02: decision-level distortion when a desk is scored on transfer-priced margin ==")
# Type IL variable cost from R4 KAT-CON-01 inputs: 83% clinker (variable 27.10/t), 12% limestone at $6, 5% gypsum at $25, 38 kWh at $0.08
var_clk = F(2710, 100)
var_il = F(83, 100) * var_clk + F(12, 100) * 6 + F(5, 100) * 25 + 38 * F(8, 100)
fix_il = F(83, 100) * 30 + 8
print(f"  Type IL variable ${money(var_il)}/t + fixed ${money(fix_il)}/t = ${money(var_il + fix_il)}/t (KAT-CON-01: 60.40)")
inland = 22  # DR:79 domestic inland leg (E230), $/t
external = 156  # DR:79 base-case import landed cost incl. its $24 inland leg (E230/E231), $/t
group_internal = var_il + inland  # spare capacity: fixed cost unchanged (ASSUMED)
for tp in (120, 155, 182, 190):  # delivered transfer prices; 182 = R4 default 'Market' read as DR:79 domestic 160+22
    desk_buys_external = tp > external
    if desk_buys_external:
        desk_saving = consumed * (tp - external)
        group_loss = consumed * (external - group_internal)
        print(f"  TP ${tp} delivered > external ${external}: desk buys external, desk scorecard +${money(desk_saving)}; group pre-tax cash -${money(group_loss)}")
    else:
        print(f"  TP ${tp} <= external ${external}: desk buys internal; no distortion")
print(f"  group delivered marginal cost of an internal ton (spare capacity) = ${money(group_internal)}/t")
print("  With the plant sold out at a mill net of $160 (E230), the opportunity cost is 160+22 = $182 > $156: buying external is then correct.")

print("\n== 7. FA in the gym loop: post-time model t(n) = 0.118 s + 1.07 ms * n (FM debug build; R4 §3.5 HYPOTHESIS) ==")
def fa_total_s(N_posts):
    return sum(0.118 + 0.00107 * i for i in range(N_posts))
cases = (
    ("FC-1 Pour season, 1 metro, 4 rmx families x 2 books x 2 months", 4 * 2 * 2),
    ("FC-4 one year, 102 posts/month (R4 §3.5)", 102 * 12),
    ("FC-4 Commercial season 5 years", 102 * 60),
    ("FC-4 Network season 15 years", 102 * 180),
)
for lab, n_posts in cases:
    t = fa_total_s(n_posts)
    print(f"  {lab}: {n_posts} posts -> {t:,.0f} s ({t/3600:.2f} h) per episode")
for pairs_n in (343, 951):
    t1 = fa_total_s(16) * 2 * pairs_n
    t5 = fa_total_s(102 * 60) * 2 * pairs_n
    print(f"  {pairs_n} paired requests x 2 arms: FC-1 {t1/3600:.1f} h; FC-4 5-yr {t5/3600:,.0f} h of FA writer time")

print("\n== 8. Policy-object coverage by R4's eight invariance detectors ==")
r4 = sys.argv[1] if len(sys.argv) > 1 else None
objs = []
if r4:
    with open(r4, encoding="utf-8") as fh:
        txt = fh.read()
    sec = txt.split("### 2.4 Policy objects", 1)[1].split("### 2.5", 1)[0]
    objs = re.findall(r"^\| `([A-Za-z]+Policy)`", sec, flags=re.M)
covered = {
    "NormalCapacityPolicy": "INV-ABS", "StandardCostPolicy": "INV-ABS (variance disposition)",
    "InventoryCostFlowPolicy": "INV-LIFO", "TransferPricePolicy": "INV-TP", "RefractoryPolicy": "INV-CAP",
    "SparesPolicy": "INV-CAP", "GrantPolicy": "INV-GRANT", "AllowancePolicy": "INV-ALLOW",
    "LeasePolicy": "INV-LEASE", "PpaPolicy": "INV-PPA",
}
if objs:
    unc = [o for o in objs if o not in covered]
    print(f"  policy objects in R4 §2.4: {len(objs)}; covered by a detector: {len([o for o in objs if o in covered])}; uncovered: {len(unc)}")
    print("  uncovered: " + ", ".join(unc))
else:
    print("  (pass R4 path to parse §2.4)")

print("\n== 9. Accountability decomposition: factorial arms for a desk chain ==")
# Minimal regular 2-level fractions (standard tables, e.g. Box-Hunter-Hunter): resolution V keeps every
# two-factor interaction (the variance tree's pairwise joint terms) clear of other two-factor interactions.
res_v_min = {3: 8, 4: 16, 5: 16, 6: 32, 7: 64, 8: 64}
res_iv_min = {3: 8, 4: 8, 5: 16, 6: 16, 7: 16, 8: 16}
for k in (3, 5, 7, 8):
    print(f"  {k} desks: full factorial {2**k} arms; minimal resolution IV {res_iv_min[k]}, resolution V {res_v_min[k]} arms")

print("\n== 10. Real lane for Shadow proof: per-load 28-day specimen-strength forecasts vs tenant LIMS ==")
yd3 = 640000  # R2 representative network (DESIGN)
tests = yd3 / 150  # one test per 150 yd3 (ACI 318 frequency, FACT[U] via R2 §4)
plant_days = 8 * op_days
mbar = tests / plant_days
print(f"  tests/yr = {tests:,.0f}; plant-days = {plant_days}; mean tests per plant-day = {mbar:.2f}")
for icc in (0.2, 0.5, 0.8):
    neff = tests / (1 + (mbar - 1) * icc)
    print(f"  plant-day clusters, ICC {icc}: n_eff = {neff:,.0f}/yr")
for weeks, labs in ((50, 2),):
    m_lw = tests / (weeks * labs)
    for icc in (0.05, 0.1, 0.2):
        neff = tests / (1 + (m_lw - 1) * icc)
        print(f"  lab-week clusters (m={m_lw:.0f}), ICC {icc}: n_eff = {neff:,.0f}/yr")

print("\n== 11. Perishability: age budget consumed by agent latency on a batched-load reassignment ==")
max_age = 90  # min; ASSUMED purchaser-stated limit (C94-21+ lets the purchaser state it, E260)
legs = {"load-to-leave": 10, "haul": 30, "site wait": 15, "discharge": 20}  # E252 gives 7-12 min load-to-leave for 82%; others ASSUMED
used = sum(legs.values())
slack = max_age - used
print(f"  legs {legs} = {used} min; slack under a {max_age}-min limit = {slack} min")
for lat in (0.5, 2, 5, 10):
    print(f"  agent latency {lat} min consumes {lat/slack:.0%} of slack on a post-batch decision")

print("\n== 12. Minimum detectable cycle saving for a one-year single-metro pilot (request 1, 80% power, 250 d/arm) ==")
for s_load in (0.3, 0.5):
    for icc in (0.1, 0.3, 0.6):
        sd_day = s_load * math.sqrt(icc + (1 - icc) / m)
        dmin = math.sqrt(2 * (z(1 - 0.025 / 2) + z80) ** 2 * sd_day**2 / 250)
        print(f"  s={s_load} icc={icc}: delta_min = {dmin:.3f} h = {dmin/1.65:.1%} of 1.65 h; with 50% overrides {2*dmin:.3f} h")

print("\n== 13. Sampled book-fidelity detection power: P(>=1 defective episode found in k sampled) ==")
for k in (10, 20, 30, 60):
    print(f"  k={k}: " + "; ".join(f"p={p_:.2f} -> {1-(1-p_)**k:.3f}" for p_ in (0.02, 0.05, 0.10)))
