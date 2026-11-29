"""If ACI 318 acceptance is a per-episode Compliant requirement (forestry promotion rule (3), FP:5826-5832), how likely is
a policy at margin k (in s units) to pass promotion over n episodes? (DERIVATION; i.i.d. normal tests, s=512, f'c=4000)
Tests per Pour-season episode (30 days): one site ~533/yr -> ~44; 8-plant network ~4,300/yr -> ~350 (R2:432).
Usage: python3 -I promotion_overdesign.py
"""
import random, math
FC, S = 4000.0, 512.0


def fail(rng, n, mean):
    x = [rng.gauss(mean, S) for _ in range(n)]
    if any(v < FC - 500 for v in x):
        return 1
    for i in range(n - 2):
        if x[i] + x[i + 1] + x[i + 2] < 3 * FC:
            return 1
    return 0


seed = 99
for ntests in (30, 44, 350):
    for k in (1.34, 2.0, 2.98, 3.5):
        seed += 1
        rng = random.Random(seed)
        T = 20000
        p = sum(fail(rng, ntests, FC + k * S) for _ in range(T)) / T
        q = 1 - p
        out = []
        for n in (80, 393):
            out.append(q ** n)
        print("tests/episode=%-4d k=%.2f P(episode fails)=%.4f  P(all failure-free): n=80 %.3g, n=393 %.3g" % (ntests, k, p, *out))
