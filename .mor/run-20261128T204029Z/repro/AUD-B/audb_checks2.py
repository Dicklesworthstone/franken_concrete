"""AUD-B check 2 (auditor cc_2): rho_d under a nonzero common mean (growth year) and under excess kurtosis.
Usage: python3 -I -B audb_checks2.py
Model: e0[i,t] = b_t + u[i,t], agent removes b_t exactly, d = e0^2 - u^2 = b^2 + 2 b u. b_t = mu + beta_t."""
import math, random


def icc(M):
    g, k = len(M), len(M[0])
    gm = sum(v for c in M for v in c) / (g * k); cm = [sum(c) / k for c in M]
    msb = k * sum((m - gm) ** 2 for m in cm) / (g - 1)
    msw = sum((v - cm[j]) ** 2 for j, c in enumerate(M) for v in c) / (g * (k - 1))
    return (msb - msw) / (msb + (k - 1) * msw)


rng = random.Random(777)
print("rho_e = Var(beta)/(Var(beta)+Var(u)); mu in units of SD(beta)")
for re_ in (0.035, 0.12, 0.15):
    sb, su = math.sqrt(re_), math.sqrt(1 - re_)
    for mu_ratio in (0.0, 1.8, 2.6):
        mu = mu_ratio * sb
        M = []
        for t in range(20000):
            b = mu + rng.gauss(0, sb)
            M.append([b * b + 2 * b * rng.gauss(0, su) for _ in range(19)])
        k3 = (2 * re_ ** 2 + 4 * mu * mu * re_) / (2 * re_ ** 2 + 4 * mu * mu * re_ + 4 * (mu * mu + re_) * (1 - re_))
        print("  rho_e=%.3f mu/SD(beta)=%.1f: MC rho_d %.3f; closed form %.3f; Gaussian zero-mean rho_e/(2-rho_e) %.3f" % (
            re_, mu_ratio, icc(M), k3, re_ / (2 - re_)))
print("Excess kurtosis of beta (kappa = 4th standardized moment), zero mean: rho_d = (kappa-1) rho/((kappa-1) rho + 4(1-rho))")
for re_ in (0.12, 0.15):
    print("  rho_e=%.2f:" % re_, " ".join("kappa=%d -> %.3f" % (k, (k - 1) * re_ / ((k - 1) * re_ + 4 * (1 - re_))) for k in (3, 6, 9)))
