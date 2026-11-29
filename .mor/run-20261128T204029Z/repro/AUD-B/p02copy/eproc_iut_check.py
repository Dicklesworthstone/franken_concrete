"""(1) Check the sibling claim that an anytime-valid normal-mixture e-process needs about 2.1-2.3x the fixed-n sample
(franken_forestry plan FP:1191; delta 0.2 -> ~325). Monte Carlo on Gaussian increments with drift delta, SD 1.
Boundary (two-sided normal mixture, mixing N(0, tau^2)): reject when S_n^2 >= (n + 1/tau^2)(2 ln(1/alpha) + ln(1 + n tau^2)),
used one-sided (S_n > 0). Report the smallest horizon with P(reject by n) >= 0.8, for several tau.
(2) Intersection-union promotion where the non-inferiority conditions carry zero true effect and margin M = eta*Delta.
Usage: python3 -I eproc_iut_check.py
"""
import math, random
from statistics import NormalDist

N = NormalDist()


def horizon_for_power(delta, alpha, tau, paths=4000, nmax=2000, seed=7):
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
    return first[int(0.8 * paths) - 1]


for delta in (0.2, 0.3):
    fixed = math.ceil(((N.inv_cdf(0.95) + N.inv_cdf(0.8)) / delta) ** 2)
    best = None
    for tau in (0.05, 0.08, 0.1, 0.15, 0.2, 0.3):
        h = horizon_for_power(delta, 0.05, tau, seed=int(1000 * tau) + int(100 * delta))
        best = h if best is None or h < best else best
        print("delta=%.1f tau=%.2f: horizon for 80%% power = %d (fixed-n one-sided alpha .05 = %d; ratio %.2f)" % (delta, tau, h, fixed, h / fixed))
    print("   best ratio for delta=%.1f: %.2f" % (delta, best / fixed))

print("\n(2) IUT with non-inferiority margin M = eta*Delta and zero true effect in the C-1 NI conditions (i=1)")
za = N.inv_cdf(1 - 0.025)
for C in (2, 4):
    zp = N.inv_cdf(0.8 ** (1 / C))
    for snr in (0.18, 0.4):
        nsup = math.ceil(((za + zp) / snr) ** 2)
        for eta in (1.0, 0.5, 0.25):
            nni = math.ceil(((za + zp) / (eta * snr)) ** 2)
            print("   C=%d SNR=%.2f eta=%.2f: superiority n=%d, each NI condition n=%d, total clusters per arm=%d" % (
                C, snr, eta, nsup, nni, nsup + (C - 1) * nni))
