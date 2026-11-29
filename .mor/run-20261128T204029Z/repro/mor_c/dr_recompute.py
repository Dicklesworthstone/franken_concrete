"""Recompute DR worked examples and identities (inputs copied from DR line cited).
Usage: python3 -I dr_recompute.py
"""
import math, random

def h(s): print("\n==", s)

h("DR:79 landed cost")
imp_b = 82 + 28 + 22 + 24; dom_b = 160 + 22
print("base import", imp_b, "domestic", dom_b, "import cheaper by", dom_b - imp_b)
imp_a = 95 + 38 + 30 + 35
print("adverse import", imp_a, "vs DR domestic 195; base domestic 182 -> import dearer by", imp_a - dom_b)
print("domestic 195 needs 160+35 =", 160 + 35, "or 173+22 =", 173 + 22)

h("DR:81 fleet")
def fleet(vol, load, cyc, hrs): return vol / load * cyc / hrs
b = fleet(1200, 8.5, 1.65, 9); a = fleet(1200, 7, 2.4, 9)
print("base loads", round(1200 / 8.5, 2), "truck-h", round(1200 / 8.5 * 1.65, 2), "trucks", round(b, 2))
print("adverse loads", round(1200 / 7, 2), "truck-h", round(1200 / 7 * 2.4, 2), "trucks", round(a, 2), "ratio", round(a / b, 3))
print("hours for 48 trucks", round(1200 / 7 * 2.4 / 48, 3), "trucks at 8.5h", round(fleet(1200, 7, 2.4, 8.5), 2), "with 5% spare", round(a * 1.05, 2))
print("cycle for 48 at 7yd/9h", round(48 * 9 / (1200 / 7), 3))

h("DR:109-111 contribution")
def contrib(p, v, load, rate, cyc, extra=0): return (p - v) * load - rate * cyc - extra
c = contrib(185, 112, 8.5, 78, 1.65)
print("base/load", round(c, 2), "per yd3", round(c / 8.5, 2), "per truck-h", round(c / 1.65, 2))
c2 = contrib(185, 112, 7, 78, 2.4)
print("congestion at 7yd3, 2.4h", round(c2, 2), "extras needed for 99:", round(c2 - 99, 2))
# load size for 99 at 2.4h: 73*L - 187.2 = 99
print("load for $99 at 2.4h", round((99 + 78 * 2.4) / 73, 3), "cycle for $99 at 8.5yd3", round((73 * 8.5 - 99) / 78, 3))
print("price for $99 at 7yd3/2.4h (no extras)", round((99 + 78 * 2.4) / 7 + 112, 2))

h("DR:115 precast")
print("base", 90 * 3 * 950, "increment", 15 * 3 * 950, "pct", round(15 / 90 * 100, 2))

h("DR:123 cement plant")
def ebitda(cap, u, p, vc, fc): q = cap * u; return q, q * (p - vc) - fc
q, e = ebitda(1.5e6, 0.75, 170, 78, 48e6)
print("base shipped", q, "EBITDA", e, "per t", round(e / q, 2), "contribution", q * (170 - 78))
q2, e2 = ebitda(1.5e6, 0.60, 155, 90, 48e6)
print("downside shipped", q2, "EBITDA", e2, "per t", round(e2 / q2, 2), "change pct", round((e2 / e - 1) * 100, 1))
print("breakeven util base", round(48e6 / (1.5e6 * 92) * 100, 1), "downside", round(48e6 / (1.5e6 * 65) * 100, 1))
print("util-only 60%", ebitda(1.5e6, 0.6, 170, 78, 48e6)[1], "price/cost only at 75%", ebitda(1.5e6, 0.75, 155, 90, 48e6)[1])
print("operating leverage at base", round(q * 92 / e, 3))

h("DR:28 USGS identities")
print("implied $/t", 17e9 / 100e6, "vs mill value 160; gap pct", round((170 / 160 - 1) * 100, 2))
prod = 82 + 2.1; print("production", prod, "+imports 23 =", prod + 23, "gap to 110:", round(110 - prod - 23, 2), "with clinker imports", round(110 - prod - 23 - 0.66, 2))
print("21% of 110 =", round(0.21 * 110, 2))
print("clinker/cement", round(69 / prod, 4), "with clinker imports", round((69 + 0.66) / prod, 4))
print("Type IL share of shipments", 0.63 * 0.95)
print("ready-mix share 70-75% of ~100 Mt =", 70, "-", 75, "Mt")

h("Issuer figures")
print("Amrize BM margin", round(1.898 / 6.789 * 100, 2), "prior-yr vol", round(17.3 / 1.036, 2))
print("GCC st", 436000 + 1159000 + 1102000 + 507000 + 370000, "Mt", round((436000 + 1159000 + 1102000 + 507000 + 370000) * 0.90718474 / 1e6, 3))
print("Cemex active RMX", 279 - 35, "inactive pct", round(35 / 279 * 100, 1))
print("trucks/plant", round(70000 / 6800, 2))
print("DOE sum", 61.7 + 189 + 86.9 + 500 + 500, "terminated four", 189 + 86.9 + 500 + 500)
print("Buzzi margin", round(584.8 / 1606 * 100, 2))
print("Amrize Q3 price chg", round((172.85 / 170.02 - 1) * 100, 2), "vol chg", round((6.8 / 7.1 - 1) * 100, 2))

h("ACI f'cr and NQB")
fc, s = 4000, 412
a1 = fc + 1.34 * s; a2 = fc + 2.33 * s - 500
print("f'cr branches", round(a1, 2), round(a2, 2), "governs", round(max(a1, a2), 2))
print("1.34 =", round(2.3263 / math.sqrt(3), 4))
s = 512
print("required margin at s=512:", round(1.34 * s, 1), round(2.33 * s - 500, 2))
act = 0.37 * 4121; print("actual increment", round(act, 1), "excess", round(act - max(1.34 * s, 2.33 * s - 500), 1), "lb at 8 psi/lb", round((act - max(1.34 * s, 2.33 * s - 500)) / 8, 1))
print("105 lb cost at $170/t", round(105 * 0.45359237 / 1000 * 170, 2), "share of 57.86", round(105 * 0.45359237 / 1000 * 170 / 57.86 * 100, 1))
print("Snell 2%/100psi: s cut 100 psi -> f'cr cut 134 or 233 psi ->", round(1.34 * 2, 2), "-", round(2.33 * 2, 2), "% GWP")

h("Acceptance Monte Carlo (ACI 318-19 26.12.3.1, f'c<=5000)")
def mc(N, trials, mean, sd, fc, seed):
    rng = random.Random(seed)
    fails = 0
    for _ in range(trials):
        x = [rng.gauss(mean, sd) for _ in range(N)]
        bad = any(v < fc - 500 for v in x)
        if not bad and N >= 3:
            for i in range(N - 2):
                if (x[i] + x[i + 1] + x[i + 2]) / 3 < fc:
                    bad = True; break
        fails += bad
    return fails / trials
fc, sd = 4000, 500
mean = max(fc + 1.34 * sd, fc + 2.33 * sd - 500)
print("mean", mean)
T = 60000
for N in (3, 10, 30, 100):
    pr = mc(N, T, mean, sd, fc, 20261128 + N)
    se = math.sqrt(pr * (1 - pr) / T)
    print("N", N, "P(fail>=1)", round(pr * 100, 2), "% SE", round(se * 100, 2))
# sensitivity: s=512 (NQB), mean at f'cr; and NQB-like actual mean (f'c=4121,+37%)
mean512 = max(fc + 1.34 * 512, fc + 2.33 * 512 - 500)
for N in (30, 100):
    print("s=512 mean f'cr", round(mean512, 1), "N", N, round(mc(N, 20000, mean512, 512, fc, 7 + N) * 100, 2))
for N in (30, 100):
    print("NQB actual (f'c 4121, mean 1.37x, s 512) N", N, round(mc(N, 20000, 4121 * 1.37, 512, 4121, 11 + N) * 100, 3))
# single-test below f'c at mean f'cr
z = (fc - mean) / sd
print("P(single test < f'c) at f'cr", round(0.5 * math.erfc(-z / math.sqrt(2)) * 100, 2))

h("Process CO2 (GHGRP H Eq. H-3 coefficients)")
print("CaO->CO2", round(44.0095 / 56.0774, 4), "MgO->CO2", round(44.0095 / 40.3044, 4))
ef = (0.655 - 0.005) * 0.785 + 0.015 * 1.092
print("EF clinker", round(ef, 4), "CF 0.92", round(ef * 0.92, 3), "CF 0.83", round(ef * 0.83, 3))

h("IO literature anchors")
print("FRR gross margin", round((75 - 47) / 75 * 100, 1))
print("Miller-Osborne $0.46/t-mi x 110 mi =", round(0.46 * 110, 1), "x 200 mi =", round(0.46 * 200, 1), "(study dollars; dollar-year OPEN)")
print("implied truck miles for DR $22 inland at 0.46", round(22 / 0.46, 1), "and $35:", round(35 / 0.46, 1))

h("Representative network (R2 sec 4)")
print("8 plants x 80000 yd3 / 8.5", round(8 * 80000 / 8.5, 0))
