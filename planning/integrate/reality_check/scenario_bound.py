"""How often a blend that passes N random assay scenarios fails a new one, at confidence 1 - 0.001 (plan section 44.19)."""
import math


def lse(v):
    m = max(v)
    return m + math.log(sum(math.exp(x - m) for x in v))


def lc(n, k):
    return math.lgamma(n + 1) - math.lgamma(k + 1) - math.lgamma(n - k + 1)


def prior(N, d, beta):
    """Smallest eps with P(Bin(N, eps) <= d - 1) <= beta (Campi and Garatti 2008)."""
    lo, hi = 0.0, 1.0
    for _ in range(80):
        e = (lo + hi) / 2
        t = lse([lc(N, i) + i * math.log(e) + (N - i) * math.log1p(-e) for i in range(d)])
        lo, hi = (lo, e) if t <= math.log(beta) else (e, hi)
    return hi


def observed(N, k, beta):
    """1 - t(k), t(k) the root of beta/(N+1) * sum_{m=k}^{N} C(m,k) t^(m-k) = C(N,k) t^(N-k) (Campi and Garatti 2018)."""
    lo, hi = 1e-9, 1 - 1e-12
    for _ in range(100):
        t = (lo + hi) / 2
        left = math.log(beta / (N + 1)) + lse([lc(m, k) + (m - k) * math.log(t) for m in range(k, N + 1)])
        right = lc(N, k) + (N - k) * math.log(t)
        lo, hi = (t, hi) if left > right else (lo, t)
    return 1 - lo


def any_ties(N, k, beta):
    """1 - (beta / (N C(N,k)))^(1/(N-k)): needs no assumption about ties (Campi, Garatti and Ramponi 2018, Theorem 1)."""
    return 1 - math.exp((math.log(beta) - math.log(N) - lc(N, k)) / (N - k))


if __name__ == '__main__':
    b = 1e-3
    assert round(any_ties(1500, 12, 1e-6), 3) == 0.058 and round(any_ties(500, 11, 1e-4), 3) == 0.127  # the paper's examples
    for N, d in ((257, 4), (505, 12)):
        print(f'N={N}, {d} variables, before solving: {prior(N, d, b):.4f}')
        print('   after solving, k scenarios bind, no ties  :', {k: round(observed(N, k, b), 4) for k in (0, 1, 2, 3, 4, 8, 9, 12)})
        print('   after solving, k scenarios bind, any ties :', {k: round(any_ties(N, k, b), 4) for k in (0, 1, 2, 3, 4)})
