"""P2 GPR integration: recomputed numbers (DERIVATION). Run: python3 -I nums.py"""
import math
import random
from fractions import Fraction as F

print("== EM-10 clipped log score (p=0.99, floor eps=0.05) ==")
p, eps = 0.99, 0.05
def clipped(q):
    return -(p * math.log(max(q, eps)) + (1 - p) * math.log(max(1 - q, eps)))
def genuine(q):
    if q in (0.0, 1.0):
        # loss is +inf when the realized outcome has zero mass
        return float('inf') if (q == 1.0 and p < 1) or (q == 0.0 and p > 0) else 0.0
    return -(p * math.log(q) + (1 - p) * math.log(1 - q))
print("clipped truth  %.7f" % clipped(0.99))
print("clipped q=1    %.7f" % clipped(1.0))
print("genuine truth  %.7f" % genuine(0.99))
print("genuine q=1    ", genuine(1.0))
print("genuine q=0.999 %.7f" % genuine(0.999))
# exhaustive grid check: 3-outcome categorical, step 0.02; truth on grid
step = 50
grid = [(i / step, j / step, (step - i - j) / step) for i in range(step + 1) for j in range(step + 1 - i)]
truths = [(0.5, 0.3, 0.2), (0.98, 0.0, 0.02), (0.02, 0.48, 0.5), (1/3, 1/3, 1/3)]
def logloss(t, q):
    s = 0.0
    for tk, qk in zip(t, q):
        if tk == 0: continue
        if qk == 0: return float('inf')
        s -= tk * math.log(qk)
    return s
def brier(t, q):
    return sum(tk * sum(((1.0 if k == j else 0.0) - q[k]) ** 2 for k in range(3)) for j, tk in enumerate(t))
def clip3(t, q, e=0.05):
    return -sum(tk * math.log(max(qk, e)) for tk, qk in zip(t, q) if tk > 0)
for t in truths:
    tg = min(grid, key=lambda g: sum(abs(a - b) for a, b in zip(g, t)))
    bl = min(grid, key=lambda q: logloss(tg, q))
    bb = min(grid, key=lambda q: brier(tg, q))
    bc = min(grid, key=lambda q: clip3(tg, q))
    print("truth", tg, "log argmin", bl, "brier argmin", bb, "clipped argmin", bc)
print("grid size", len(grid))

print("== EM-10 CRPS known answers (N(0,1)) ==")
phi = lambda z: math.exp(-z * z / 2) / math.sqrt(2 * math.pi)
Phi = lambda z: 0.5 * (1 + math.erf(z / math.sqrt(2)))
def crps_norm(y, mu=0.0, s=1.0):
    z = (y - mu) / s
    return s * (z * (2 * Phi(z) - 1) + 2 * phi(z) - 1 / math.sqrt(math.pi))
def ppf(u):
    lo, hi = -40.0, 40.0
    for _ in range(200):
        m = (lo + hi) / 2
        if Phi(m) < u: lo = m
        else: hi = m
    return (lo + hi) / 2
def pinball(y, q, tau):
    return (tau - (1.0 if y < q else 0.0)) * (y - q)
def qs_mean(y, taus):
    return sum(pinball(y, ppf(t), t) for t in taus) / len(taus)
for y in (0.0, 1.0):
    print("y=%.1f analytic CRPS %.7f" % (y, crps_norm(y)))
    for K in (9, 19, 99, 999):
        taus = [(k) / (K + 1) for k in range(1, K + 1)]
        print("   K=%4d mean pinball %.7f  2x %.7f" % (K, qs_mean(y, taus), 2 * qs_mean(y, taus)))

print("== EM-25 Clopper-Pearson one-sided 95% upper bounds ==")
def binom_cdf(k, n, pp):
    return sum(math.comb(n, i) * pp ** i * (1 - pp) ** (n - i) for i in range(k + 1))
def cp_upper(k, n, a=0.05):
    lo, hi = 0.0, 1.0
    for _ in range(200):
        m = (lo + hi) / 2
        if binom_cdf(k, n, m) > a: lo = m
        else: hi = m
    return (lo + hi) / 2
for k, n in ((0, 200), (1, 200), (0, 598), (0, 597), (0, 59), (0, 20), (0, 40)):
    print(f"k={k} n={n} CP95 upper {100*cp_upper(k,n):.4f}%")
n = 1
while (1 - 0.005) ** n > 0.05: n += 1
print("min zero-error n for 0.5% upper:", n)
n = 1
while (1 - 0.025) ** n > 0.05: n += 1
print("min zero-error n for 2.5% upper:", n)
n = 1
while (1 - 0.05) ** n > 0.05: n += 1
print("min zero-error n for 5% upper:", n)

print("== A08 2^53 scale ==")
L = 2 ** 53
print("2^53 =", L)
print("2^53 ug in t      %.3f" % (L / 1e12))
print("2^53 1e-12 m3     %.3f m3 = %.1f yd3" % (L / 1e12, (L / 1e12) / 0.764554857984))
print("2^53 1e-8 J in MJ %.4f" % (L * 1e-8 / 1e6))
print("2^53 1e-4 minor units in dollars %.4e" % (L * 1e-4 / 100))
print("2^53 us in years  %.2f" % (L / 1e6 / 86400 / 365.25))
print("u64::MAX+1 =", 2 ** 64)
print("i128 min/max =", -(2 ** 127), 2 ** 127 - 1)
print("i128 max ug in t = %.3e" % ((2 ** 127 - 1) / 1e12))

print("== EM-09 exact arithmetic fixtures ==")
# three-way allocation of 1 ug, largest remainder with key-order tie-break
whole = 1
shares = [F(1, 3)] * 3
raw = [whole * s for s in shares]
fl = [math.floor(r) for r in raw]
rem = whole - sum(fl)
order = sorted(range(3), key=lambda i: (-(raw[i] - fl[i]), i))
out = fl[:]
for i in order[:rem]: out[i] += 1
print("alloc 1 ug /3 ->", out, "residuals", [str(F(o) - r) for o, r in zip(out, raw)], "sum", sum(out))
# moisture: wet 1 t at m=6% dry basis -> dry = W*100/106
W = 10 ** 12
D = F(W) * F(100, 106)
def round_half_even(x):
    fl_ = math.floor(x)
    fr = x - fl_
    if fr > F(1, 2): return fl_ + 1
    if fr < F(1, 2): return fl_
    return fl_ if fl_ % 2 == 0 else fl_ + 1
Dq = round_half_even(D)
print("dry exact", D, "=", float(D), "quantized", Dq, "residual", D - Dq, "=", float(D - Dq), "ug")
Wb = F(Dq) * F(106, 100)
print("round trip wet exact", Wb, float(Wb), "quantized", round_half_even(Wb), "residual", float(Wb - round_half_even(Wb)))
# SSD example KA-CON-24 in quanta: 1,300 lb SSD sand, a=1.2%
lb = 453592370
ssd = 1300 * lb
od = F(ssd) / F(1012, 1000)
print("KA-CON-24 OD exact ug", float(od), "quantized", round_half_even(od), "lb %.4f" % (float(od) / lb))
# overflow: national annual mass 1e8 t in ug times price quanta and a ratio with 1e12 denominators
mass = 10 ** 8 * 10 ** 12  # 1e20 ug
price_per_t = 150 * 100 * 10 ** 4  # $150/t in 1e-4 minor units (cents) = 1.5e8
prod = mass * price_per_t
print("mass*price_per_t = %.3e (i128 max %.3e) fits:" % (prod, 2 ** 127 - 1), prod < 2 ** 127)
num = 907184740000  # st->ug numerator
prod2 = prod * num
print("x st ratio numerator 9.07e11 = %.3e fits:" % prod2, prod2 < 2 ** 127)
money = F(mass) * F(price_per_t, 10 ** 12)
print("money quanta = %.6e (= $%.4e) fits:" % (money, float(money) / 1e6), money < 2 ** 127)
# FX-QTY-PRICE-01: the same value converted at CAD/USD 1.362345678912 (12 decimal places)
fx = F(1362345678912, 10 ** 12)
print("fx reduced", fx.numerator, "/", fx.denominator)
naive = mass * price_per_t * fx.numerator
print("naive intermediate mass*price*fx_num = %.4e > i128::MAX %.4e: %s" % (naive, 2 ** 127 - 1, naive > 2 ** 127 - 1))
exact = F(mass) * F(price_per_t, 10 ** 12) * fx
print("exact CAD quanta", exact, "integer:", exact.denominator == 1, "= $%.4e" % (float(exact) / 1e6))
# negative adjustment symmetric rounding
x = F(-5, 2)
print("half-even(-2.5) =", round_half_even(x), " half-even(2.5) =", round_half_even(F(5, 2)))

print("== EM-22 / A01 identity confidence ==")
def noisy_or(items):
    pr = 1.0
    for w, s, age, tau in items:
        pr *= 1 - w * s * math.exp(-age / tau)
    return 1 - pr
base = [(0.6, 1.0, 0, 10), (0.5, 0.9, 0, 10)]
print("age 0 MSHA id + NEI <=1km name: %.4f" % noisy_or(base))
print("+DOT id: %.4f" % noisy_or(base + [(0.5, 1.0, 0, 10)]))
print("+DOT +GHGRP: %.4f" % noisy_or(base + [(0.5, 1.0, 0, 10), (0.6, 1.0, 0, 10)]))
c0 = 0.78
print("GPR wrong formula 1-(1-0.78)e^-1 = %.7f" % (1 - (1 - c0) * math.exp(-1)))
print("GPR wrong formula no evidence age=tau 1-e^-1 = %.7f" % (1 - math.exp(-1)))
print("old common-age (0.78)e^-1 = %.7f" % (c0 * math.exp(-1)))
print("old: perfect support drops below 0.90 after tau*ln(1/0.9): tau=3 -> %.1f d, tau=10 -> %.3f y" % (
    3 * math.log(1 / 0.9) * 365.25, 10 * math.log(1 / 0.9)))
print("per-item, both aged tau: %.4f" % noisy_or([(0.6, 1.0, 10, 10), (0.5, 0.9, 10, 10)]))
# 0.956 set aging with tau=10 for geo/name and inf for key evidence (link facet)
def link_c(age):
    items = [(0.6, 1.0, age, float('inf')), (0.5, 0.9, age, 10), (0.5, 1.0, age, float('inf')), (0.6, 1.0, age, float('inf'))]
    return noisy_or(items)
print("link facet, keys no decay, geo/name tau 10: age 0 %.4f, age 10 %.4f, age 50 %.4f" % (link_c(0), link_c(10), link_c(50)))
# when does key-only MSHA+DOT+GHGRP stay: 1-0.4*0.5*0.4
print("key-only MSHA+DOT+GHGRP: %.4f" % (1 - 0.4 * 0.5 * 0.4))
# operating-status facet: MSHA status report tau 1 y aging
for age in (0, 0.5, 1, 2):
    print("status facet MSHA (w .6 s 1) tau 1y age %.1f: %.4f" % (age, noisy_or([(0.6, 1.0, age, 1.0)])))
# provenance cluster: copy of GHGRP via ECHO adds nothing under max-within-cluster
def clustered(clusters):
    pr = 1.0
    for items in clusters:
        pr *= 1 - max(w * s * math.exp(-a / t) for w, s, a, t in items)
    return 1 - pr
cl = [[(0.6, 1.0, 0, 10)], [(0.5, 0.9, 0, 10)], [(0.5, 1.0, 0, 10)], [(0.6, 1.0, 0, 10), (0.5, 1.0, 0, 10)]]
print("clustered with ECHO copy of GHGRP: %.4f" % clustered(cl))
print("naive product counting ECHO copy: %.4f" % noisy_or([x for c in cl for x in c]))
# contradiction
c_for = noisy_or(base + [(0.5, 1.0, 0, 10), (0.6, 1.0, 0, 10)])
c_against = noisy_or([(0.6, 0.7, 0, 10)])  # MSHA coordinates 3 km away from a different named site
print("c_for %.4f c_against %.4f reported %.4f" % (c_for, c_against, c_for * (1 - c_against)))
# lead ruling L-18: a contradiction does not decay; Conflicted holds until a human disposition (FX-ID-CONF-06)
cf10 = link_c(10)
print("aged 10 y, no disposition: c_for %.4f c_against %.4f score %.4f Conflicted %s" % (
    cf10, c_against, cf10 * (1 - c_against), c_against >= 0.40))
print("(a decaying contradiction would give c_against %.4f and score %.4f, clearing Conflicted unreviewed)" % (
    0.42 * math.exp(-1), cf10 * (1 - 0.42 * math.exp(-1))))

print("== EM-08 Good-Turing bias bound fixture ==")
# geometric species p_k = (1-r) r^k, k>=0, n draws
r = 0.8
K = 400
ps = [(1 - r) * r ** k for k in range(K)]
for n in (1, 10, 100, 1000):
    EM0 = sum(pk * (1 - pk) ** n for pk in ps)
    EGT = sum(pk * (1 - pk) ** (n - 1) for pk in ps)  # E[N1]/n
    print("n=%4d E[M0]=%.6f E[GT]=%.6f bias=%.6f  1/n=%.6f" % (n, EM0, EGT, EGT - EM0, 1 / n))

print("== EM-27 calibration strata / multiplicity ==")
print("marginal coverage 0.75*0.8667+0.25*0.60 = %.4f" % (0.75 * (13 / 15) + 0.25 * 0.60))
print("100 null monitors at 0.05 each: P(any alarm) = %.4f" % (1 - 0.95 ** 100))
print("100 null monitors at 0.0005 each: P(any alarm) = %.4f" % (1 - (1 - 0.0005) ** 100))
# CP interval for a stratum: 30 cold cases, 18 covered (0.60): two-sided 90%
def cp_two(k, n, a=0.10):
    def upper(k, n):
        lo, hi = 0.0, 1.0
        for _ in range(200):
            m = (lo + hi) / 2
            if binom_cdf(k, n, m) > a / 2: lo = m
            else: hi = m
        return (lo + hi) / 2
    def lower(k, n):
        if k == 0: return 0.0
        lo, hi = 0.0, 1.0
        for _ in range(200):
            m = (lo + hi) / 2
            if 1 - binom_cdf(k - 1, n, m) < a / 2: lo = m
            else: hi = m
        return (lo + hi) / 2
    return lower(k, n), upper(k, n)
print("cold stratum 60/100 covered 90%% CP: %.4f-%.4f" % cp_two(60, 100))
print("warm stratum 260/300 covered 90%% CP: %.4f-%.4f" % cp_two(260, 300))
print("cold stratum 6/10 covered 90%% CP: %.4f-%.4f" % cp_two(6, 10))
# FX-CAL-STRATA-01 verdicts (lead ruling L-19): two-sided, nominal 0.80, registered minimum count 30 per stratum
def stratum_verdict(k, n, nominal=0.80, n_min=30):
    lo, hi = cp_two(k, n)
    if not (lo <= nominal <= hi): return "Miscalibrated"
    return "Calibrated" if n >= n_min else "InsufficientEvidence"
for name, k, n in (("marginal", 320, 400), ("warm", 260, 300), ("cold", 60, 100), ("cold small", 6, 10)):
    print("  %-10s %d/%d -> %s" % (name, k, n, stratum_verdict(k, n)))

print("== EM-12 small-T fixture ==")
print("T=8 months x k=19 districts = %d cells; HAC sample unit is T=8" % (8 * 19))
print("n_eff/yr formula at k=19, rho_d=0.3, phi=0.3, m=1:",
      round(12 * 19 / (1 + 18 * 0.3) * (1 - 0.3) / (1 + 0.3), 2))

print("== EM-26 C081 e-process vs fixed-n (lead ruling L-02; replaces the unsourced 185/88) ==")
# C081 (MOR_CLAIMS.jsonl, VERIFIED) and its repro .mor/.../repro/P02/eproc_iut_check.py: Gaussian increments with
# drift delta, SD 1; two-sided normal-mixture boundary used one-sided at alpha 0.05:
# reject when S_n > 0 and S_n^2 >= (n + 1/tau^2)(2 ln(1/alpha) + ln(1 + n tau^2)).
# Same paths, cap and seeds as C081's script, so the horizons reproduce exactly.
from statistics import NormalDist, median, fmean
z = NormalDist().inv_cdf
def c081_stops(delta, alpha, tau, paths=4000, nmax=2000, seed=7):
    rng = random.Random(seed)
    first = []
    c = 2 * math.log(1 / alpha)
    for _ in range(paths):
        s = 0.0; hit = None
        for n in range(1, nmax + 1):
            s += delta + rng.gauss(0, 1)
            if s > 0 and s * s >= (n + 1 / tau ** 2) * (c + math.log(1 + n * tau * tau)):
                hit = n; break
        first.append(hit if hit is not None else nmax + 1)
    first.sort()
    return first
for delta, taus in ((0.2, (0.15, 0.2)), (0.3, (0.2, 0.3))):
    fixed = math.ceil(((z(0.95) + z(0.8)) / delta) ** 2)
    for tau in taus:
        f = c081_stops(delta, 0.05, tau, seed=int(1000 * tau) + int(100 * delta))
        h = f[int(0.8 * len(f)) - 1]
        print("delta=%.1f tau=%.2f: 80%%-power horizon %d vs fixed-n %d (ratio %.2f); median stop %.1f (%.2fx), "
              "mean stop %.1f (%.2fx)" % (delta, tau, h, fixed, h / fixed, median(f), median(f) / fixed,
                                         fmean(f), fmean(f) / fixed))
print("C081 record at delta=0.2: median stop 183-196 = %.2f-%.2fx and mean 214-223 = %.2f-%.2fx of 155" % (
    183 / 155, 196 / 155, 214 / 155, 223 / 155))
# planning-only fixed-n sizes at delta = 0.3 sd, power 0.80 (relabelled preflight planning, §10.5)
for a in (0.025, 0.025 / 3):
    n = (z(1 - a) + z(0.80)) ** 2 / 0.09
    print("alpha %.5f z %.5f n_req planning %.2f -> %d" % (a, z(1 - a), n, math.ceil(n)))

print("== D05 calcination fixture (formula registry's one atomic-weight table, IR-22) ==")
Ca, C, O = 40.078, 12.0107, 15.9994
mCaCO3 = Ca + C + 3 * O
mCaO = Ca + O
mCO2 = C + 2 * O
kg = 1000.0
mol = kg / mCaCO3
print("CaCO3 M=%.4f CaO %.4f CO2 %.4f" % (mCaCO3, mCaO, mCO2))
print("1000 kg CaCO3 -> CaO %.2f kg, CO2 %.2f kg; C before %.3f kg after %.3f kg" % (
    mol * mCaO, mol * mCO2, mol * C, mol * C))
print("ratio CO2/CaO = %.6f (Eq H-3 0.785)" % (mCO2 / mCaO))
C2, O2 = 12.011, 15.999  # a second table: must fail FX-CONS-CALC-01
print("second table C 12.011, O 15.999: C %.4f kg (must fail)" % (kg / (Ca + C2 + 3 * O2) * C2))

print("== KILL-UNIT-1 ==")
print("0 extra catches in 59 planted errors: CP95 upper %.4f%%" % (100 * cp_upper(0, 59)))
print("0 extra catches in 40: CP95 upper %.4f%%" % (100 * cp_upper(0, 40)))
