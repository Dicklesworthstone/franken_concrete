"""Lead's recompute of every GPR-changed number printed in Appendix D (stdlib only).

Run: python3 -I app_d_check.py
"""
import math


def chi2_cdf(x, k):
    # regularized lower incomplete gamma P(k/2, x/2) by series
    a, z = k / 2.0, x / 2.0
    term = 1.0 / a
    s = term
    n = 1
    while term > 1e-17 * s:
        term *= z / (a + n)
        s += term
        n += 1
    return s * math.exp(-z + a * math.log(z) - math.lgamma(a))


def chi2_q(p, k):
    lo, hi = 1e-9, 1000.0
    for _ in range(200):
        mid = (lo + hi) / 2
        if chi2_cdf(mid, k) < p:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def phi(x):
    return 0.5 * math.erfc(-x / math.sqrt(2))


out = {}
# D.1 acceptance statistics (EM-24)
s, n = 512.0, 30
q05, q95 = chi2_q(0.05, n - 1), chi2_q(0.95, n - 1)
out['CI sigma given s'] = (s * math.sqrt((n - 1) / q95), s * math.sqrt((n - 1) / q05))
out['sampling interval of s given sigma'] = (s * math.sqrt(q05 / (n - 1)), s * math.sqrt(q95 / (n - 1)))
out['2.3263/sqrt3'] = 2.3263 / math.sqrt(3)
out['margins 1.34s, 2.33s-500'] = (1.34 * s, 2.33 * s - 500)
out['P(test<fc) at 692.96'] = phi(-692.96 / s)
out['P(test<fc) at 686.08 (1.34 branch)'] = phi(-686.08 / s)
# D.1 obligation-graph branch fixture (IR-18): ACI 318 criteria for fc <= 5000
fc = 4000
tests = [3950, 3950, 3950]
out['FX-QC-BRANCH avg fails / individual floor'] = (sum(tests) / 3 < fc, min(tests) < fc - 500, 3499 < fc - 500)
# D.2 alias fixture (EM-14): L8 with C = AB
rows = [(a, b, a * b) for a in (-1, 1) for b in (-1, 1)]
gain = lambda A, B, C: 1 + 2 * A - 2 * B * C
out['FX-ALIAS on-design gains'] = sorted({gain(*r) for r in rows})
out['FX-ALIAS off-design (-1,+1,+1)'] = gain(-1, 1, 1)
# D.7 economic contract (EM-01, EM-02, EM-20)
m, L, r = 100.0, 200.0, 0.10
out['written split d0*m + d1*(L-m)'] = m + (L - m) / (1 + r)
out['actual payment d1*L'] = L / (1 + r)
out['artifact'] = m + (L - m) / (1 + r) - L / (1 + r)
out['CVaR95 of 4% x $20M'] = 0.04 * 20 / 0.05
# D.8 scoring (EM-10) and ER bounds (EM-25)
p, floor = 0.99, 0.05
ls = lambda q: -(p * math.log(max(q, floor)) + (1 - p) * math.log(max(1 - q, floor)))
out['floored log: truth q=.99, q=1'] = (ls(0.99), ls(1.0))


def cp_upper(k, nn, a=0.05):
    lo, hi = 0.0, 1.0
    for _ in range(200):
        mid = (lo + hi) / 2
        # P(X <= k | mid)
        cdf = sum(math.comb(nn, i) * mid ** i * (1 - mid) ** (nn - i) for i in range(k + 1))
        if cdf > a:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


out['CP95 upper 0/200, 1/200'] = (cp_upper(0, 200), cp_upper(1, 200))
out['zero-error n for 0.5%'] = math.ceil(math.log(0.05) / math.log(0.995))
# D.3 H-3 ncMgO and calcination split (D09, D10)
out['ncMgO 1 mass-% kg/t'] = 1.092 * 0.010 * 1000
out['KA-B6-CO2-01'] = 0.785 * (0.655 - 0.005) + 1.092 * 0.015
# D.4 bridge formula rounding and yield (D11, D12)
W = lambda Lft, N: 500 * (Lft * N / (N - 1) + 12 * N + 36)
r500 = lambda w: 500 * math.floor(w / 500 + 0.5)
out['bridge raw'] = (W(20, 3), W(25, 4), W(35, 5))
out['bridge rounded'] = (r500(W(20, 3)), r500(W(25, 4)), r500(W(35, 5)))
out['ceiling yd3 at 58,500 / 70,000 / old 58,667'] = ((58500 - 28000) / 3950, (70000 - 28000) / 3950, (W(25, 4) - 28000) / 3950)
y146, y148 = 39500 / 146 / 27, 39500 / 148 / 27
out['yield 146, 148, diff, shortage vs 10'] = (y146, y148, y146 - y148, 10 - y148)
# D.10 chloride with aging (D15) and 2D stability (D16)
yr = 365.25 * 86400
D0, x = 1e-12, 0.05
theta = {mm: (24 if mm == 0 else (math.log(25) if mm == 1 else (25 ** (1 - mm) - 1) / (1 - mm))) for mm in (0, 0.5, 1)}
out['Theta D0*yr m=0,.5,1'] = theta
out['C/Cs'] = {mm: math.erfc(x / (2 * math.sqrt(th * D0 * yr))) for mm, th in theta.items()}
out['terminal-D shortcut Theta, C/Cs'] = (24 * 25 ** -0.5, math.erfc(x / (2 * math.sqrt(24 * 25 ** -0.5 * D0 * yr))))
out['2D FTCS r_x+r_y (0.4,0.4) <= 0.5?'] = (0.8, 0.8 <= 0.5)
# D.9 twin identity formula (A01)
age_tau = 1.0
out['wrong formula: 1-(1-0.78)*exp(-1), no evidence 1-exp(-1)'] = (1 - (1 - 0.78) * math.exp(-age_tau), 1 - math.exp(-age_tau))
out['corrected: one source w=s=1, initial .78 aged tau'] = 1 - (1 - 0.78 * math.exp(-age_tau))
# D.11 DOE cohorts (R13)
out['DOE 5-project, 6-project shares %'] = (100 * 1275.9 / 1337.6, 100 * 1275.9 / 1553.2)
for k, v in out.items():
    print(f'{k}: {v}')
