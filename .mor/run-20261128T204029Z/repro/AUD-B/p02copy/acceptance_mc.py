"""ACI 318 acceptance Monte Carlo for scoring mix-target decisions (DERIVATION; stdlib only).
Rule (as E241/E253/E254): a project of N consecutive strength tests fails if any test < f'c - 500 psi
(f'c <= 5,000) or any average of three consecutive tests < f'c.
Inputs: f'c = 4,000 psi; s = 512 psi (NRMCA 2026 weighted SD, E247); mean = f'c + k*s.
Variants: i.i.d. normal; a constant lab bias b added to every test (measured = true + b); AR(1) test-to-test
correlation phi with the same marginal SD.
Usage: python3 -I acceptance_mc.py
"""
import random, math
from statistics import NormalDist

N = NormalDist()
FC, S = 4000.0, 512.0


def project_fail(rng, n, mean, sd, bias=0.0, phi=0.0):
    x = []
    prev = rng.gauss(0, 1)
    for t in range(n):
        if phi:
            if t:
                prev = phi * prev + math.sqrt(1 - phi * phi) * rng.gauss(0, 1)
            v = mean + bias + sd * prev
        else:
            v = mean + bias + rng.gauss(0, sd)
        x.append(v)
    if any(v < FC - 500 for v in x):
        return 1
    for i in range(n - 2):
        if x[i] + x[i + 1] + x[i + 2] < 3 * FC:
            return 1
    return 0


def p_fail(n, k, trials, seed, bias=0.0, phi=0.0):
    rng = random.Random(seed)
    f = sum(project_fail(rng, n, FC + k * S, S, bias, phi) for _ in range(trials))
    p = f / trials
    return p, math.sqrt(p * (1 - p) / trials)


T = 20000
print("P(project fails ACI 318 at least once), s=512, f'c=4000, %d trials per cell (SE <= 0.36 points)" % T)
print("%-7s %-6s %10s %10s %10s" % ("k (s)", "margin", "N=10", "N=30", "N=100"))
res = {}
seed = 20261128
for k in (1.0, 1.34, 1.5, 2.0, 2.98):
    row = []
    for n in (10, 30, 100):
        seed += 1
        p, se = p_fail(n, k, T, seed)
        res[(k, n)] = p
        row.append("%6.2f%%" % (100 * p))
    print("%-7.2f %-6.0f %10s %10s %10s" % (k, k * S, *row))
print("Note: k=1.354 is the s=512 governing ACI 301 margin (693 psi); k=2.98 is NRMCA's observed 1,525 psi (E247).")
print("\nP(zero failures) for an under-designed policy (k=1.0) vs the ACI 301 design point (k=1.34):")
for n in (10, 30, 100):
    print("   N=%-4d k=1.00: %.1f%%   k=1.34: %.1f%%" % (n, 100 * (1 - res[(1.0, n)]), 100 * (1 - res[(1.34, n)])))
# projects needed to tell k=1.0 from k=1.34 by counting failed 30-test projects (independent projects)
p0, p1 = res[(1.34, 30)], res[(1.0, 30)]
za, zb = N.inv_cdf(1 - 0.025), N.inv_cdf(0.8)
nproj = math.ceil(((za * math.sqrt(p0 * (1 - p0)) + zb * math.sqrt(p1 * (1 - p1))) / (p1 - p0)) ** 2)
print("Independent 30-test projects to detect k=1.0 vs 1.34 by failure counts (alpha_1 one-sided, power .8): %d (= %d tests)" % (nproj, 30 * nproj))
print("\nLab bias (constant, measured = true + b) at the ACI 301 design point k=1.34, N=30:")
for b in (+100, 0, -100, -200, -300):
    seed += 1
    p, se = p_fail(30, 1.34, T, seed, bias=b)
    print("   b=%+5d psi: P(fail>=1) = %5.1f%%" % (b, 100 * p))
print("\nAutocorrelated tests (AR(1) phi, same marginal SD) at k=1.34:")
for phi in (0.0, 0.3, 0.5):
    for n in (30, 100):
        seed += 1
        p, se = p_fail(n, 1.34, T, seed, phi=phi)
        print("   phi=%.1f N=%-4d P(fail>=1) = %5.1f%%" % (phi, n, 100 * p))
print("\nRao-Blackwell variance: per-project failure indicator at p=%.3f has SD %.3f; the exact sealed probability given"
      " (mean, s, bias) has SD 0 within a world. Indicator variance is pure scoring noise." % (p0, math.sqrt(p0 * (1 - p0))))
