"""AUD-B independent checks (auditor cc_2). Stdlib only; the xlsx is untrusted and parsed as XML only.
Usage: python3 -I -B audb_checks.py <mis-202608-cemen.xlsx>
Each block is labelled with the claim it tests. Seeds differ from the claimant's scripts on purpose."""
import math, os, random, statistics, sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "p02copy"))
from xlsx_dump import load, rows  # copied unchanged from repro/P02/xlsx_dump.py

N = statistics.NormalDist()
z = N.inv_cdf
K1 = (z(0.975) + z(0.8)) ** 2


def mean(x):
    return sum(x) / len(x)


def icc(M):
    g, k = len(M), len(M[0])
    gm = mean([v for c in M for v in c]); cm = [mean(c) for c in M]
    msb = k * sum((m - gm) ** 2 for m in cm) / (g - 1)
    msw = sum((v - cm[j]) ** 2 for j, c in enumerate(M) for v in c) / (g * (k - 1))
    return (msb - msw) / (msb + (k - 1) * msw)


print("[C077] rho_d = rho_e/(2-rho_e): independent MC, k=19, T=20000, seed 4242; plus t5 errors")
rng = random.Random(4242)
for re_ in (0.15, 0.3, 0.5):
    for dist in ("gauss", "t5"):
        sb, su = math.sqrt(re_), math.sqrt(1 - re_)
        def draw(s):
            if dist == "gauss":
                return rng.gauss(0, s)
            x = rng.gauss(0, 1) / math.sqrt(sum(rng.gauss(0, 1) ** 2 for _ in range(5)) / 5)
            return s * x / math.sqrt(5 / 3)
        M = []
        for t in range(20000 if dist == "gauss" else 6000):
            b = draw(sb)
            M.append([b * b + 2 * b * draw(su) for _ in range(19)])
        print("    rho_e=%.2f %-5s closed %.3f  MC %.3f" % (re_, dist, re_ / (2 - re_), icc(M)))

# ---- MIS data
z_, ss, sheets = load(sys.argv[1])
def sheet(name):
    for n, t in sheets:
        if n == name:
            return rows(z_, ss, t)
LEAF = [6, 8, 9, 10, 13, 14, 15, 18, 19, 20, 21, 24, 26, 27, 28, 31, 32, 33, 34]
def ser(R, cols):
    out = {}
    for r in LEAF:
        c = dict(R.get(r, []))
        out[r] = (c.get("A", "?"), [float(c[x]) for x in cols])
    return out
s26 = ser(sheet("T1AP1"), list("BCDEFGHI")); s25a = ser(sheet("T1AP2"), list("BCDEFGH")); s25b = ser(sheet("T1AP3"), list("BCDEF"))
E = {r: [math.log(s26[r][1][t] / (s25a[r][1] + s25b[r][1])[t]) for t in range(8)] for r in LEAF}

print("\n[C076] Variance share of persistent district growth, one-way ANOVA with districts as groups (T=8)")
for lab, keys in (("all 19", LEAF), ("excl. Puerto Rico (row 20)", [r for r in LEAF if r != 20])):
    G = [E[r] for r in keys]
    allv = [v for g in G for v in g]; gm = mean(allv)
    k, T = len(G), 8
    msb = T * sum((mean(g) - gm) ** 2 for g in G) / (k - 1)
    msw = sum((v - mean(g)) ** 2 for g in G for v in g) / (k * (T - 1))
    sb2 = max(0.0, (msb - msw) / T)
    naive = statistics.variance([mean(g) for g in G]) / statistics.variance(allv)
    print("    %-28s naive (SD means/SD all)^2 = %.3f; ANOVA sigma_b^2/(sigma_b^2+sigma_w^2) = %.3f" % (lab, naive, sb2 / (sb2 + msw)))

print("\n[C078] Common-factor component checks")
rng = random.Random(99)
for phi in (0.3, 0.6, 0.8):
    for mu in (0.0, 1.8):
        b = [rng.gauss(0, 1)]
        for _ in range(200000):
            b.append(phi * b[-1] + math.sqrt(1 - phi * phi) * rng.gauss(0, 1))
        q = [(mu + x) ** 2 for x in b]
        m = mean(q); d = [x - m for x in q]
        ac = sum(d[t] * d[t - 1] for t in range(1, len(d))) / sum(x * x for x in d)
        print("    phi_b=%.1f mean/SD of b=%.1f: lag-1 autocorr of b^2 = %.3f (phi^2 = %.2f)" % (phi, mu, ac, phi * phi))
for phi in (0.0, 0.09, 0.3):
    ne = 30.5 * (1 - phi) / (1 + phi)
    print("    T=30.5, phi=%.2f: n_eff %.1f, MDE %.2f SD of the monthly common differential" % (phi, ne, (z(0.975) + z(0.8)) / math.sqrt(ne)))
# toy forecaster monthly panel means (same toy as mis_rho.py [4]) and seasonal-naive month means
Dm = []
for t in range(2, 8):
    dd = []
    for r in LEAF:
        y25 = (s25a[r][1] + s25b[r][1]); y26 = s26[r][1]
        ratio = sum(y26[:t - 1]) / sum(y25[:t - 1])
        e0 = math.log(y26[t] / y25[t]); e1 = math.log(y26[t] / (y25[t] * ratio))
        dd.append(e0 * e0 - e1 * e1)
    Dm.append(mean(dd))
print("    toy d, 19-district monthly means Mar-Aug:", " ".join("%+.4f" % x for x in Dm))
print("    toy monthly-mean d: mean/SD = %.2f (6 months)  vs cell-level 0.137" % (mean(Dm) / statistics.stdev(Dm)))

print("\n[C081] e-process stopping-time distribution, delta=0.2, alpha=0.05, independent seeds")
def stops(delta, tau, paths, seed, nmax=3000, alpha=0.05):
    rr = random.Random(seed); c = 2 * math.log(1 / alpha); out = []
    for _ in range(paths):
        s = 0.0; hit = nmax + 1
        for n in range(1, nmax + 1):
            s += delta + rr.gauss(0, 1)
            if s > 0 and s * s >= (n + 1 / tau ** 2) * (c + math.log(1 + n * tau * tau)):
                hit = n; break
        out.append(hit)
    out.sort(); return out
for tau in (0.15, 0.2):
    for seed in (11, 12):
        st = stops(0.2, tau, 3000, seed)
        print("    tau=%.2f seed %d: median stop %d, mean stop %.0f, 80th pct %d (fixed-n 155)" % (
            tau, seed, st[len(st) // 2], mean(st), st[int(0.8 * len(st)) - 1]))

print("\n[C070] Two-sided z_{1-a_i/2} equals one-sided at index i' with i'(i'+1) = 2 i(i+1)")
for i in (1, 2, 5, 10):
    ip = (-1 + math.sqrt(1 + 8 * i * (i + 1))) / 2
    n2 = math.ceil(((z(1 - 0.05 / (i * (i + 1)) / 2) + z(0.8)) * 3 / 0.5) ** 2)
    n1 = math.ceil(((z(1 - 0.05 / (i * (i + 1))) + z(0.8)) * 3 / 0.5) ** 2)
    print("    i=%-2d equivalent one-sided index %.2f (+%.2f); SD$3 delta$0.5: one-sided %d, two-sided %d" % (i, ip, ip - i, n1, n2))

print("\n[C074] IUT at the forestry SNR 14.747/81.76 = %.4f, C=4, i=1" % (14.747 / 81.76))
snr = 14.747 / 81.76; zp = z(0.8 ** 0.25)
ns = math.ceil(((z(0.975) + zp) / snr) ** 2)
for eta in (1.0, 0.5, 0.25):
    nn = math.ceil(((z(0.975) + zp) / (eta * snr)) ** 2)
    print("    eta=%.2f: sup %d, NI %d each, total %d" % (eta, ns, nn, ns + 3 * nn))

print("\n[C071] rho_p threshold for the 80-floor vs season length L (C=4, i=1)")
s80 = (z(0.975) + zp) / math.sqrt(80)
for L in (3000, 6000, 9000):
    print("    L=%5d:" % L, " ".join("s_L=%.2f -> %.4f" % (sL, (sL * sL * L / s80 ** 2 - 1) / (L - 1)) for sL in (0.05, 0.1, 0.2)))

print("\n[C072] LLM decisions per request by decision cadence, n=80 and 745, C=4, one candidate arm, 30-day season")
for lab, per in (("per load (300/day)", 9000), ("hourly replan (10/day)", 300), ("daily plan (1/day)", 30)):
    print("    %-24s n=80: %.2e   n=745: %.2e" % (lab, 80 * 4 * per, 745 * 4 * per))

print("\n[C028] Issuer lane k=4 at M36 (10.67 quarters): separate rho and phi")
for rho in (0.3, 0.5, 0.8):
    for phi in (0.0, 0.2, 0.4):
        ne = 10.667 * (2 / 1.3) * 4 / (1 + 3 * rho) * (1 - phi) / (1 + phi)
        print("    rho=%.1f phi=%.1f: n_eff %.1f MDE %.2f" % (rho, phi, ne, math.sqrt(K1 / ne)), end=";")
    print()

print("\n[C029] PPI family under R6's own sketch (k=6, m=1, p=12): n_eff/yr at rho 0.2/0.4/0.6, count by M36 from M3")
for rho in (0.2, 0.4, 0.6):
    per = 12 * 6 / (1 + 5 * rho)
    print("    rho=%.1f: %.1f/yr; by M36 (32.5 resolved months) %.0f vs 155" % (rho, per, per * 32.5 / 12))
