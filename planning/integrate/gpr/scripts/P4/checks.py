"""GPR P4 numerical checks (stdlib only; run with python3 -I).

The distribution functions below replace scipy.stats (fresh-eyes finding FE1-10). They reproduce the earlier
SciPy run's printed output byte for byte (DISPOSITION_FE.md).
"""
import itertools
import math
from statistics import NormalDist


def _betainc(a, b, x):
    """Regularized incomplete beta I_x(a, b) (continued fraction, modified Lentz)."""
    if x <= 0.0:
        return 0.0
    if x >= 1.0:
        return 1.0
    if x > (a + 1.0) / (a + b + 2.0):
        return 1.0 - _betainc(b, a, 1.0 - x)
    lbt = math.lgamma(a + b) - math.lgamma(a) - math.lgamma(b) + a * math.log(x) + b * math.log1p(-x)
    tiny = 1e-300
    c, d = 1.0, 1.0 - (a + b) * x / (a + 1.0)
    d = 1.0 / (d if abs(d) > tiny else tiny)
    h = d
    for m in range(1, 10000):
        m2 = 2 * m
        aa = m * (b - m) * x / ((a + m2 - 1.0) * (a + m2))
        d = 1.0 + aa * d
        d = 1.0 / (d if abs(d) > tiny else tiny)
        c = 1.0 + aa / c
        c = c if abs(c) > tiny else tiny
        h *= d * c
        aa = -(a + m) * (a + b + m) * x / ((a + m2) * (a + m2 + 1.0))
        d = 1.0 + aa * d
        d = 1.0 / (d if abs(d) > tiny else tiny)
        c = 1.0 + aa / c
        c = c if abs(c) > tiny else tiny
        delta = d * c
        h *= delta
        if abs(delta - 1.0) < 1e-16:
            break
    return math.exp(lbt) * h / a


def _gammainc_lower(a, z):
    """Regularized lower incomplete gamma P(a, z) (series)."""
    if z <= 0.0:
        return 0.0
    term = 1.0 / a
    total = term
    n = 1
    while term > 1e-17 * total:
        term *= z / (a + n)
        total += term
        n += 1
    return total * math.exp(-z + a * math.log(z) - math.lgamma(a))


def _bisect(f, p, lo, hi):
    for _ in range(300):
        mid = (lo + hi) / 2
        if f(mid) < p:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


class _Norm:
    ppf = staticmethod(lambda p: NormalDist().inv_cdf(p))


class _Chi2:
    @staticmethod
    def ppf(p, df):
        return _bisect(lambda x: _gammainc_lower(df / 2.0, x / 2.0), p, 0.0, 10.0 * df + 1000.0)


class _T:
    @staticmethod
    def cdf(t, v):
        tail = 0.5 * _betainc(v / 2.0, 0.5, v / (v + t * t))
        return 1.0 - tail if t > 0 else tail

    @staticmethod
    def ppf(p, v):
        return _bisect(lambda t: _T.cdf(t, v), p, -50.0, 50.0)


class _Beta:
    @staticmethod
    def ppf(p, a, b):
        return _bisect(lambda x: _betainc(a, b, x), p, 0.0, 1.0)


class _Binom:
    @staticmethod
    def cdf(k, n, q):
        if q <= 0.0:
            return 1.0
        if q >= 1.0:
            return 1.0 if k >= n else 0.0
        lq, l1q, lgn = math.log(q), math.log1p(-q), math.lgamma(n + 1)
        return math.fsum(math.exp(lgn - math.lgamma(i + 1) - math.lgamma(n - i + 1) + i * lq + (n - i) * l1q)
                         for i in range(0, int(k) + 1))


class stats:  # noqa: N801  (the shim keeps the scipy.stats call sites unchanged)
    norm, chi2, t, beta, binom = _Norm, _Chi2, _T, _Beta, _Binom


print("== EM-02 / FX-DISC-01: $100 recognized now, $200 paid in 1 yr at 10%")
d1 = 1 / 1.1
old = 100 * 1.0 + d1 * (200 - 100)
new = d1 * 200
print(f"old split {old:.4f}  contract {new:.4f}  artifact {old - new:.4f}")
# recognition-date move with no new information: recognize at t=0, 0.5, 1.0 -> NPV unchanged
for tr in (0.0, 0.5, 1.0):
    print(f"  recognize at t={tr}: NPV = {200 * 1.1 ** -1:.4f} (cash at t=1 only)")

print("== EM-01 / FX-POST-IDENT-01: posted + remeasure + residual == realized")
for m, L in ((100, 200), (100, 0), (37, 37)):
    print(f"  m={m} L={L}: m + (L-m) = {m + (L - m)}")

print("== EM-14 / FX-ALIAS-01: 4-run design C = AB, G = 1 + 2A - 2BC")
def G(a, b, c):
    return 1 + 2 * a - 2 * b * c
design = [(a, b, a * b) for a in (-1, 1) for b in (-1, 1)]
# strength-2 check
for i, j in itertools.combinations(range(3), 2):
    pairs = {(r[i], r[j]) for r in design}
    assert len(pairs) == 4, (i, j)
print("  design rows (strength 2 verified):", [(r, G(*r)) for r in design])
off = [r for r in itertools.product((-1, 1), repeat=3) if r not in design]
print("  off-design rows:", [(r, G(*r)) for r in off])
print("  GPR point (-1,+1,+1):", G(-1, 1, 1))
print("  full 2^3 mean G:", sum(G(*r) for r in itertools.product((-1, 1), repeat=3)) / 8)

print("== L8 embedding: 7 two-level axes, columns A, B, AB, C, AC, BC, ABC")
L8 = []
for a, b, c in itertools.product((-1, 1), repeat=3):
    L8.append((a, b, a * b, c, a * c, b * c, a * b * c))
for i, j in itertools.combinations(range(7), 2):
    assert len({(r[i], r[j]) for r in L8}) == 4
print("  strength 2 verified over all 21 axis pairs")
G7 = lambda x: 1 + 2 * x[0] - 2 * x[1] * x[2]
print("  G on the 8 rows:", [G7(r) for r in L8])
full = list(itertools.product((-1, 1), repeat=7))
neg = [x for x in full if G7(x) < 0]
print(f"  full factorial: {len(neg)} of {len(full)} combinations have G = -3; min G = {min(G7(x) for x in full)}")
print("  off-design point (-1,+1,+1, +1,+1,+1,+1):", G7((-1, 1, 1, 1, 1, 1, 1)))
# foldover of the 4-run design = full 2^3
fold = [tuple(-v for v in r) for r in design]
print("  4-run design + foldover covers 2^3:", sorted(set(design + fold)) == sorted(itertools.product((-1, 1), repeat=3)))
print("  foldover rows G:", [(r, G(*r)) for r in fold])
# L8 foldover -> 16 runs, resolution IV: main effect x1 no longer aliased with x2*x3
L16 = L8 + [tuple(-v for v in r) for r in L8]
corr = sum(r[0] * r[1] * r[2] for r in L16) / 16
print("  L8+foldover: mean of x1*x2*x3 over 16 runs =", corr, "(0 => x1 clear of x2x3)")
print("  G on the 8 foldover rows:", [G7(tuple(-v for v in r)) for r in L8])

print("== Narrow continuous-region fixture FX-ALIAS-CONT-01")
g = lambda u: 1 - 5 * math.exp(-((u - 0.5) / 0.02) ** 2)
print(f"  G(0)={g(0):.6f} G(1)={g(1):.6f} G(0.5)={g(0.5):.3f}; width where G<0: ", end="")
w = 0.02 * math.sqrt(math.log(5))
print(f"|u-0.5| < {w:.5f} (interval length {2 * w:.5f})")
# random uniform search: P(hit) with k draws
for k in (8, 32, 64, 128):
    print(f"   uniform draws k={k}: P(at least one hit) = {1 - (1 - 2 * w) ** k:.4f}")

print("== CVaR fixture FX-CVAR-01: 4% chance of $20M loss")
p, L = 0.04, 20e6
cvar = (p * L + (0.05 - p) * 0) / 0.05
print(f"  CVaR95 = ${cvar / 1e6:.1f}M; conditional-mean replacement gives a constant {p * L / 1e6:.2f}M, CVaR95 = $0.8M")

print("== EM-15: pilot SD upper bound inflation (80 pilot clusters)")
for n0 in (80, 120, 200):
    df = n0 - 1
    for conf in (0.80, 0.90):
        q = stats.chi2.ppf(1 - conf, df)
        f = math.sqrt(df / q)
        print(f"  n0={n0} conf={conf}: sigma_U/sigma_hat = {f:.4f}, n inflation = {f * f:.4f}")

print("== GATE-CON-BL-01 sizing (z): K = 16 (kept) and K = 32 (8 corners)")
for K in (16, 32):
    zb = stats.norm.ppf(1 - 0.20 / K)
    for i in (1, 2):
        ai = 0.05 / (i * (i + 1))
        za = stats.norm.ppf(1 - ai)
        row = []
        for snr in (0.28, 0.30, 0.40):
            row.append(math.ceil(((za + zb) / snr) ** 2))
        print(f"  K={K} i={i} z_a={za:.4f} z_b={zb:.4f} n at SNR .28/.30/.40 = {row}")
# with pilot inflation at 90% (n0=80)
f2 = 79 / stats.chi2.ppf(0.10, 79)
for K in (16,):
    zb = stats.norm.ppf(1 - 0.20 / K)
    za = stats.norm.ppf(1 - 0.025)
    print("  K=16 i=1 with SD at pilot 90% upper bound:", [math.ceil(f2 * ((za + zb) / s) ** 2) for s in (0.28, 0.30, 0.40)])
cpu = lambda n, members: n * 4 * members * 0.54 / 3600
print(f"  CPU: 197 x 4 arms x 4 members = {cpu(197, 4):.3f} CPU-h; x 8 members = {cpu(197, 8):.3f} CPU-h")
print(f"  with 8 held-out combinations too (16 members): {cpu(197, 16):.3f} CPU-h")

print("== Finite-sample t vs z at n = 197 (one-sided alpha_1 = 0.025)")
print(f"  t_(196) = {stats.t.ppf(0.975, 196):.4f} vs z = {stats.norm.ppf(0.975):.4f}")

print("== GATE-GYM-SIZE-01: R_i = ceil(250/alpha_i); pass iff CP95 upper bound <= 1.25 alpha_i")
for i in (1, 2, 5, 10):
    ai = 0.05 / (i * (i + 1))
    R = math.ceil(250 / ai)
    thr = 1.25 * ai
    kmax = -1
    for k in range(0, R):
        ub = stats.beta.ppf(0.95, k + 1, R - k)
        if ub <= thr:
            kmax = k
        else:
            break
    pp = lambda true: stats.binom.cdf(kmax, R, true)
    print(f"  i={i} alpha_i={ai:.6f} R_i={R}: pass iff rejections <= {kmax}; P(pass|alpha_i)={pp(ai):.4f};"
          f" P(pass|1.25a)={pp(1.25 * ai):.4f}; P(pass|1.5a)={pp(1.5 * ai):.2e}")

print("== GATE-CON-BL-01 operative sizing and CPU (K = 16; pilot SD at its 90% upper bound, 80 clusters)")
zb16 = stats.norm.ppf(1 - 0.20 / 16)
za1 = stats.norm.ppf(0.975)
print(f"  z_b(K=16) = {zb16:.4f}; z_a(i=1) = {za1:.4f}; sum = {zb16 + za1:.4f}")
print("  known SNR:", [math.ceil(((za1 + zb16) / s) ** 2) for s in (0.28, 0.30, 0.40)])
print("  operative:", [math.ceil(f2 * ((za1 + zb16) / s) ** 2) for s in (0.28, 0.30, 0.40)])
print(f"  CPU at n = 245: 245 x 4 arms x 16 worlds x 0.54 s = {245 * 4 * 16 * 0.54 / 3600:.3f} CPU-h")

print("== GATE-CEGIS-01 baseline: uniform search discovery at 64 evaluations, 1 - (1 - l)^64")
for ell in (2 * w, 0.01, 0.002):
    print(f"  interval length {ell:.4f}: P = {1 - (1 - ell) ** 64:.4f}")

print("== GATE-GYM-POSCTL-01 kept: >= 13 of 20 at power 0.80 and 0.50")
print(f"  P(>=13 | 0.80) = {1 - stats.binom.cdf(12, 20, 0.80):.3f}; P(>=13 | 0.50) = {1 - stats.binom.cdf(12, 20, 0.50):.3f}")

print("== GATE-B6-ACC-01 simultaneous bands over 12 cells")
for i in (1, 2):
    ai = 0.05 / (i * (i + 1))
    print(f"  i={i}: z_(1-alpha_i) = {stats.norm.ppf(1 - ai):.4f}; Bonferroni over 12 cells z_(1-alpha_i/12) ="
          f" {stats.norm.ppf(1 - ai / 12):.4f}; over 24 one-sided bands (2 policies x 12) z = {stats.norm.ppf(1 - ai / 24):.4f}")

print("== Monitor false-alarm budget (EM-27): alpha_M = 0.01 spent as alpha_M/[j(j+1)]")
aM = 0.01
for J in (1, 10, 100):
    print(f"  J={J} instances: total budget spent = {aM * (1 - 1 / (J + 1)):.6f}; instance J share = {aM / (J * (J + 1)):.2e}")
# naive: each of 100 null families monitored at 0.01 each
print(f"  naive 100 independent monitors at 0.01 each: P(any quarantine) = {1 - 0.99 ** 100:.4f}")

print("== Existing checks kept (GPR Part VII)")
print("  sum alpha_i n=10:", sum(0.05 / (i * (i + 1)) for i in range(1, 11)), "= 0.05*(1-1/11) =", 0.05 * (1 - 1 / 11))
print("  CP95 0/20:", 1 - 0.05 ** (1 / 20), " 0/59:", 1 - 0.05 ** (1 / 59))
