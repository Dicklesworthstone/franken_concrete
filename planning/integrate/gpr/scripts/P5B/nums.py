import math

e1 = math.exp(-1.0)
print("A01 superseded formula, initial 0.78, age=tau:", 1 - (1 - 0.78) * e1)
print("A01 superseded formula, no evidence, age=tau:", 1 - 1 * e1)
print("A01 common-age form (0.78*e^-1):", 0.78 * e1)
# per-item decay, MSHA id (0.6*1.0) and NEI <=1 km + name (0.5*0.9), both at age_i = tau_i
a, b = 0.6, 0.45
print("A01 per-item age 0:", 1 - (1 - a) * (1 - b))
print("A01 per-item, both age=tau:", 1 - (1 - a * e1) * (1 - b * e1))
print("A01 per-item, NEI duplicate cluster counted once:", 1 - (1 - a) * (1 - b))
print("A01 per-item, NEI copied twice if counted as independent (wrong):", 1 - (1 - a) * (1 - b) ** 2)
print("EM-22 days below 0.90 at tau=3y:", 3 * math.log(1 / 0.9) * 365.25, "yr10:", 10 * math.log(1 / 0.9))

# Clopper-Pearson one-sided 95% upper bounds
def binom_cdf(k, n, p):
    return sum(math.comb(n, i) * p ** i * (1 - p) ** (n - i) for i in range(k + 1))

def cp_upper(k, n, alpha=0.05):
    if k == n:
        return 1.0
    lo, hi = 0.0, 1.0
    for _ in range(200):
        mid = (lo + hi) / 2
        if binom_cdf(k, n, mid) > alpha:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2

def cp_lower(k, n, alpha=0.05):
    if k == 0:
        return 0.0
    lo, hi = 0.0, 1.0
    for _ in range(200):
        mid = (lo + hi) / 2
        # P(X >= k | p=mid) = 1 - cdf(k-1)
        if 1 - binom_cdf(k - 1, n, mid) < alpha:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2

print("EM-25 0/200 closed form:", 1 - 0.05 ** (1 / 200), "bisection:", cp_upper(0, 200))
print("EM-25 1/200:", cp_upper(1, 200))
n598 = math.log(0.05) / math.log(0.995)
print("EM-25 ln(0.05)/ln(0.995):", n598, "ceil", math.ceil(n598), "check 597:", 1 - 0.05 ** (1 / 597), "598:", 1 - 0.05 ** (1 / 598))
print("brief's ln(0.005)/ln(0.995):", math.log(0.005) / math.log(0.995))

# Recall lower bound example: 190 of 200 true links recovered
print("recall 190/200 one-sided 95% lower:", cp_lower(190, 200))
print("recall 200/200 lower:", cp_lower(200, 200), "195/200:", cp_lower(195, 200))

# coverage calibration: smallest n such that two-sided 90% CP interval at observed 0.90 lies within [0.80, 0.98]
def cp_two_sided(k, n, conf=0.90):
    a = (1 - conf) / 2
    return cp_lower(k, n, a), cp_upper(k, n, a)

for n in range(10, 200):
    k = round(0.9 * n)
    if abs(k / n - 0.9) > 1e-9:
        continue
    lo, hi = cp_two_sided(k, n)
    if lo >= 0.80 and hi <= 0.98:
        print("coverage: first n with 90% CP inside [0.80,0.98] at observed 0.90:", n, k, lo, hi)
        break
for n in (10, 20, 30, 40, 50, 60, 70, 80):
    k = round(0.9 * n)
    print(" n", n, "k", k, cp_two_sided(k, n))

# Collapse fixture A24
mu = [10.0, 9.8, 9.5, 9.0, 8.5]
D = 200
short = 4
loss = 20.0
vals = []
for d in range(D):
    v = list(mu)
    if d < short:
        v[0] -= loss
    vals.append(v)

def ranks(v):
    order = sorted(range(len(v)), key=lambda i: -v[i])
    r = [0] * len(v)
    for pos, i in enumerate(order):
        r[i] = pos + 1
    return r

ref = ranks(mu)
def spearman(r1, r2):
    n = len(r1)
    return 1 - 6 * sum((x - y) ** 2 for x, y in zip(r1, r2)) / (n * (n * n - 1))
rhos = [spearman(ranks(v), ref) for v in vals]
print("A24 mean Spearman vs mean-network ranking:", sum(rhos) / D)
ev = [sum(v[k] for v in vals) / D for k in range(5)]
print("A24 E[V]:", ev, "regret of mean-network pick:", max(ev) - ev[0])
def lower_cvar(xs, q=0.05):
    xs = sorted(xs)
    m = int(round(q * len(xs)))
    return sum(xs[:m]) / m
cv = [lower_cvar([v[k] for v in vals]) for k in range(5)]
print("A24 lower-tail mean of value at 5% (10 worst draws):", cv)
print("A24 regret share:", (max(ev) - ev[0]) / max(ev))

# Chapman two-list KAT
n1, n2, m = 60, 50, 30
print("Chapman KAT:", (n1 + 1) * (n2 + 1) / (m + 1) - 1)
# Lincoln-Petersen under positive dependence toy: true N=200, two lists each catch 50% marginally,
# but dependence raises overlap
N = 200
p1 = p2 = 0.5
# independent: overlap = N*p1*p2 = 50
for overlap in (50, 70, 30):
    nn1 = nn2 = 100
    print(" overlap", overlap, "Chapman:", (nn1 + 1) * (nn2 + 1) / (overlap + 1) - 1)

# EM-11 / GATE-DATA-RHO-01 numbers kept
print("alpha_lane", 0.025 / 3, "FWER 3 looks at 0.025", 1 - 0.975 ** 3)
