"""Larger acceptance MC to pin N=30 and N=100 estimates. Usage: python3 -I mc_big.py"""
import random, math
def mc(N, trials, mean, sd, fc, seed):
    rng = random.Random(seed); fails = 0
    for _ in range(trials):
        x = [rng.gauss(mean, sd) for _ in range(N)]
        bad = any(v < fc - 500 for v in x)
        if not bad:
            for i in range(N - 2):
                if x[i] + x[i+1] + x[i+2] < 3 * fc: bad = True; break
        fails += bad
    return fails / trials
for N, seed in ((30, 1), (100, 2), (30, 3), (100, 4)):
    T = 250000
    p = mc(N, T, 4670.0, 500.0, 4000.0, 20261128 * 10 + seed)
    print("N", N, "seed", seed, "trials", T, "P", round(p*100, 2), "SE", round(math.sqrt(p*(1-p)/T)*100, 2))
