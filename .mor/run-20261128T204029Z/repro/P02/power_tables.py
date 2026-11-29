"""Power, n_eff, MDE and time-to-decision tables for P02-SB-scoring-power (DERIVATION; stdlib only).
Usage: python3 -I power_tables.py
Conventions
  * Promotion / skill tests are one-sided: lower confidence bound > 0 at level alpha_i (forestry sec. 27.20 uses
    z_{1-alpha_i}; AGG-R1 sec. 3.9 and E081 use the two-sided z_{1-alpha_i/2}, which is conservative).
  * alpha_i = 0.05/[i(i+1)].  Fixed-n power 0.8 unless stated.
  * n_eff for a panel with k exchangeable units (corr rho), m measurands (corr r) and AR(1) serial corr phi:
      n_eff = T * [m/(1+(m-1)r)] * [k/(1+(k-1)rho)] * (1-phi)/(1+phi)   (large-T AR(1) variance factor)
  * Every rho, phi, ICC, SD and effect below is an ASSUMPTION or a one-vintage descriptive estimate.
"""
from statistics import NormalDist
import math, random

N = NormalDist()
z = N.inv_cdf
Z80 = z(0.8)


def alpha_i(i, a=0.05):
    return a / (i * (i + 1))


def n_req(snr, i=1, power=0.8, one_sided=True):
    za = z(1 - alpha_i(i)) if one_sided else z(1 - alpha_i(i) / 2)
    return math.ceil(((za + z(power)) / snr) ** 2)


def mde(n, i=1, power=0.8):
    return (z(1 - alpha_i(i)) + z(power)) / math.sqrt(n)


def neff(T, k, rho, m=1, r=0.0, phi=0.0):
    return T * (m / (1 + (m - 1) * r)) * (k / (1 + (k - 1) * rho)) * (1 - phi) / (1 + phi)


def hdr(s):
    print("\n" + "=" * 100 + "\n" + s + "\n" + "=" * 100)


# ---------------------------------------------------------------------------------------------- A
hdr("A. SEALED SIMULATION: CRN-paired clusters, alpha_i spending, intersection-union promotion")
print("A1. Union bound on false promotion: sum_{i<=N} alpha_i = alpha(1-1/(N+1))")
for Nn in (1, 2, 5, 10, 100, 10**6):
    print("    N=%-8d sum=%.5f" % (Nn, sum(alpha_i(i) for i in range(1, Nn + 1)) if Nn < 10**5 else 0.05 * (1 - 1 / (Nn + 1))))
print("A2. One-sided z_{1-alpha_i} and the n multiplier vs alpha=0.05 one-sided (n proportional to (z_a+z_b)^2)")
base = (z(0.95) + Z80) ** 2
for i in (1, 2, 3, 5, 10, 20, 50, 100):
    za = z(1 - alpha_i(i))
    print("    i=%-4d alpha_i=%.6f z=%.3f n-multiplier=%.2f  (per-test power 0.946 for joint 0.8 over C=4: %.2f)" % (
        i, alpha_i(i), za, (za + Z80) ** 2 / base, (za + z(0.8 ** 0.25)) ** 2 / base))
print("A3. Paired clusters per condition, n = ceil(((z_{1-a_i}+z_pow)/SNR)^2); joint 0.8 over C independent conditions")
print("    SNR = paired season-level mean difference / paired season-level SD")
print("    %-6s %-5s %8s %8s %8s %8s" % ("SNR", "C", "i=1", "i=2", "i=5", "i=10"))
for snr in (0.05, 0.1, 0.18, 0.25, 0.4, 0.6, 1.0):
    for C in (1, 4):
        pw = 0.8 ** (1 / C)
        print("    %-6.2f %-5d %8d %8d %8d %8d" % (snr, C, *[n_req(snr, i, pw) for i in (1, 2, 5, 10)]))
print("    Reproduce forestry 27.20 (SNR 0.180): i=1 C=1 %d (FP prints 242); C=4 %d (FP 391); i=2 C=4 %d (FP 492); i=10 C=4 %d (FP 745)"
      % (n_req(14.747 / 81.76, 1), n_req(14.747 / 81.76, 1, 0.8 ** 0.25), n_req(14.747 / 81.76, 2, 0.8 ** 0.25), n_req(14.747 / 81.76, 10, 0.8 ** 0.25)))
snr80 = {C: (z(1 - alpha_i(1)) + z(0.8 ** (1 / C))) / math.sqrt(80) for C in (1, 4)}
print("A4. Minimum season-level SNR for the 80-cluster floor at i=1: C=1 %.3f, C=4 %.3f" % (snr80[1], snr80[4]))
print("A5. Season-level SNR from load-level paired SNR s_L, L loads per season, within-season corr of paired")
print("    load differences rho_p:  SNR_season = s_L * sqrt(L/(1+(L-1) rho_p)).  FC-1 Pour season: L = 300 loads/day x 30 days")
L = 300 * 30
print("    %-6s %-8s %10s %10s   max rho_p for 80-floor (C=4)" % ("s_L", "rho_p", "SNR_seas", "n(C=4,i=1)"))
for sL in (0.05, 0.1, 0.2):
    for rp in (0.0, 0.001, 0.01, 0.05, 0.1, 0.25):
        s = sL * math.sqrt(L / (1 + (L - 1) * rp))
        print("    %-6.2f %-8.3f %10.2f %10d" % (sL, rp, s, max(80, n_req(s, 1, 0.8 ** 0.25))))
    # solve sL^2 L/(1+(L-1)rp) = snr80^2 -> rp = (sL^2 L / snr80^2 - 1)/(L-1)
    rp_max = (sL ** 2 * L / snr80[4] ** 2 - 1) / (L - 1)
    print("        -> rho_p threshold for s_L=%.2f: %.4f (about (s_L/SNR80)^2 = %.4f)" % (sL, rp_max, (sL / snr80[4]) ** 2))
print("A6. Effect heterogeneity across sealed worlds: if the true per-season effect has SD tau across seeds,")
print("    SNR_season <= Delta/tau. n(C=4,i=1) for Delta/tau = 2, 1, 0.5, 0.33:",
      [max(80, n_req(x, 1, 0.8 ** 0.25)) for x in (2, 1, 0.5, 1 / 3)])
print("A7. Sim decision volume if an LLM acts per decision (no frozen PolicyArtifact): clusters x arms x conditions x decisions")
for n in (80, 391, 745):
    print("    n=%d per condition, C=4, 2 arms (candidate + strongest baseline; baselines are code), 9,000 dispatch decisions/season:"
          " %.2e LLM decisions per request" % (n, n * 4 * 9000))

# ---------------------------------------------------------------------------------------------- B
hdr("B. PUBLIC MONTHLY LANES: n_eff per year, MDE inside the program, years to n_req")
print("B0. rho_d (loss-differential cross-sectional corr) vs rho_e (forecast-error corr) for an agent that predicts the")
print("    common factor exactly under squared loss (Gaussian): rho_d = rho_e/(2-rho_e). Closed form and Monte Carlo:")
rng = random.Random(20261128)
for re_ in (0.15, 0.3, 0.5, 0.8):
    k, T = 19, 4000
    sb, su = math.sqrt(re_), math.sqrt(1 - re_)
    D = []
    for t in range(T):
        b = rng.gauss(0, sb)
        D.append([(b + rng.gauss(0, su)) ** 2 - (rng.gauss(0, su)) ** 2 if False else None for _ in range(0)])
    # explicit: e0 = b+u, agent forecast removes b -> e1 = u; d = e0^2 - e1^2 = b^2 + 2bu
    M = []
    for t in range(T):
        b = rng.gauss(0, sb)
        M.append([b * b + 2 * b * rng.gauss(0, su) for _ in range(k)])
    g = len(M); grand = sum(map(sum, M)) / (g * k); cm = [sum(c) / k for c in M]
    msb = k * sum((x - grand) ** 2 for x in cm) / (g - 1)
    msw = sum((v - cm[j]) ** 2 for j, c in enumerate(M) for v in c) / (g * (k - 1))
    print("    rho_e=%.2f  closed %.3f  MC %.3f" % (re_, re_ / (2 - re_), (msb - msw) / (msb + (k - 1) * msw)))

print("\nB1. Lane parameters (k units, m measurands, publication lag in months, periods/yr). rho_d, phi, r are assumptions;")
print("    the one-vintage measured values from mis_rho.out / ppi_statcan_rho.out bracket the 'mid' column.")
lanes = [
    # name, k, m, r, lag_months, periods/yr, (rho lo, mid, hi), (phi lo, mid, hi)
    ("RL-CON-01 MIS districts", 19, 2, 0.2, 2.5, 12, (0.0, 0.08, 0.18), (0.1, 0.3, 0.5)),
    ("RL-CON-03 PPI family", 6, 1, 0.0, 0.5, 12, (0.05, 0.1, 0.3), (0.0, 0.2, 0.4)),
    ("RL-CON-04 Census C30", 7, 1, 0.0, 1.0, 12, (0.2, 0.4, 0.6), (0.1, 0.3, 0.5)),
    ("RL-CON-07 StatCan (2 rail + 4 MSM)", 6, 1, 0.0, 1.75, 12, (0.0, 0.15, 0.3), (0.1, 0.3, 0.5)),
    ("RL-CON-05 Issuers k=4 (FACT[U])", 4, 2, 0.3, 1.0, 4, (0.3, 0.5, 0.8), (0.0, 0.2, 0.4)),
    ("RL-CON-05 Issuer k=1 (Amrize FACT)", 1, 2, 0.3, 1.0, 4, (0.0, 0.0, 0.0), (0.0, 0.2, 0.4)),
]
print("    %-36s %-11s %9s %9s %9s" % ("lane", "", "lo", "mid", "hi"))
for name, k, m, r, lag, ppy, R, P in lanes:
    vals = [neff(ppy, k, R[j], m, r, P[j]) for j in range(3)]
    print("    %-36s n_eff/yr  %9.1f %9.1f %9.1f   (R6 sketch ignores phi and r)" % (name, *vals))
print("\nB2. MDE (SD units of the loss differential) by program month, registration start M3/M6/M12,")
print("    one-sided alpha_1=0.025 fixed-n, power 0.8; anytime-valid ~2.2x n (FP:1191) -> MDE x ~1.48")
for name, k, m, r, lag, ppy, R, P in lanes:
    for start in (3, 6, 12):
        row = []
        for end in (24, 36):
            months_resolved = max(0.0, end - start - lag)
            T = months_resolved * ppy / 12.0
            row.extend([mde(max(1e-9, neff(T, k, R[j], m, r, P[j])), 1) if T > 0 else float('inf') for j in (0, 1, 2)])
        print("    %-36s start M%-2d  M24: %.2f/%.2f/%.2f   M36: %.2f/%.2f/%.2f  (lo/mid/hi corr)" % (name, start, *row))
print("\nB3. Years of resolved data to n_req at delta = 0.1 and 0.2 SD (alpha_1 one-sided fixed-n: n=%d / %d;"
      " anytime-valid x2.2: %d / %d)" % (n_req(0.1), n_req(0.2), round(2.2 * n_req(0.1)), round(2.2 * n_req(0.2))))
for name, k, m, r, lag, ppy, R, P in lanes:
    out = []
    for j in range(3):
        per = neff(ppy, k, R[j], m, r, P[j])
        out.append("%.1f/%.1f" % (n_req(0.2) / per, n_req(0.1) / per))
    print("    %-36s years (delta .2/.1): lo %s  mid %s  hi %s" % (name, *out))
print("\nB4. Thresholds for the MIS district lane to support delta=0.2 at M36 (start M3, 30.5 resolved months, alpha_1):")
need = n_req(0.2)
T = (36 - 3 - 2.5)
for phi in (0.0, 0.1, 0.3, 0.5, 0.7):
    # solve T*(m/(1+r))*(k/(1+(k-1)rho))*(1-phi)/(1+phi) = need for rho
    base = T * (2 / 1.2) * (1 - phi) / (1 + phi)
    kk = 19
    rho = (base * kk / need - 1) / (kk - 1)
    print("    phi=%.1f -> rho_d must be <= %.3f" % (phi, rho))
print("    For delta=0.1 (n=%d):" % n_req(0.1), end="")
for phi in (0.0, 0.1, 0.3):
    base = T * (2 / 1.2) * (1 - phi) / (1 + phi)
    rho = (base * 19 / n_req(0.1) - 1) / 18
    print("  phi=%.1f -> rho_d <= %.3f" % (phi, rho), end="")
print()
print("B5. Common-factor component: if skill is only in forecasting the national cycle b_t, the effective sample is")
print("    the months of the common series, not district-months: n_eff = T(1-phi_b)/(1+phi_b). At M36 (30.5 months):")
for pb in (0.3, 0.6, 0.8, 0.9):
    ne = 30.5 * (1 - pb) / (1 + pb)
    print("    phi_b=%.1f n_eff=%.1f MDE=%.2f SD" % (pb, ne, mde(ne)))

# ---------------------------------------------------------------------------------------------- C
hdr("C. TENANT READY-MIX DAYS (L2 pilot, day-randomized switchback, no CRN)")
print("    N_days (total, 1:1) = 4 (z_{1-a_i}+z_.8)^2 [ICC s^2 (1-R2) + (1-ICC) s^2/m] / (c d)^2")
print("    s = per-load SD of cycle time (min), d = true per-load saving (min), m = loads/day, R2 = between-day variance")
print("    removed by blocking/covariates, c = recommendation adherence. All ASSUMED (OPEN-R2-02).")
K = (z(1 - alpha_i(1)) + Z80) ** 2


def ndays(s, d, m, icc, R2, c, i=1):
    Ki = (z(1 - alpha_i(i)) + Z80) ** 2
    return math.ceil(4 * Ki * (icc * s * s * (1 - R2) + (1 - icc) * s * s / m) / (c * d) ** 2)


print("    %-5s %-4s %-5s %-5s %-4s %-4s %8s %8s" % ("s", "d", "m", "ICC", "R2", "c", "N_days", "years@250"))
for s, d in ((24, 3), (24, 5), (36, 3)):
    for m in (60, 300):
        for icc in (0.02, 0.05, 0.1, 0.2, 0.3):
            for R2, c in ((0.3, 0.8),):
                nd = ndays(s, d, m, icc, R2, c)
                print("    %-5d %-4d %-5d %-5.2f %-4.1f %-4.1f %8d %8.2f" % (s, d, m, icc, R2, c, nd, nd / 250))
print("C2. ICC threshold so that N_days <= D available pilot days (R2=0.3, c=0.8, i=1):")
for s, d in ((24, 3), (24, 5), (36, 3)):
    for D in (125, 250, 375):
        for m in (60, 300):
            # solve 4K[icc s^2(1-R2) + (1-icc)s^2/m] = D (c d)^2
            R2, c = 0.3, 0.8
            num = D * (c * d) ** 2 / (4 * K) - s * s / m
            den = s * s * (1 - R2) - s * s / m
            icc = num / den
            print("    s=%d d=%d D=%d days m=%d -> ICC* = %.3f" % (s, d, D, m, icc))
print("C3. Same in loads: R2 per-load paired SNR sL=0.2 (AGG FA-1 $0.16/$0.80) -> design effect at m=300, ICC 0.05/0.2:",
      [round(1 + 299 * x, 1) for x in (0.05, 0.2)])

# ---------------------------------------------------------------------------------------------- D
hdr("D. TENANT 28-DAY STRENGTH TESTS")
print("D1. Strength-forecast lane (register a predictive distribution per test before the break; CRPS vs producer null)")
for T in (533, 4300):
    for mc, icc in ((5, 0.1), (10, 0.2), (20, 0.3), (50, 0.5)):
        ne = T / (1 + (mc - 1) * icc)
        print("    tests/yr=%-5d cluster size=%-3d ICC=%.1f -> n_eff/yr=%7.1f  MDE(1 yr, alpha_1)=%.3f SD" % (T, mc, icc, ne, mde(ne)))
print("D2. SD estimation: chi-square 90%% interval for s from n tests, and implied f'cr swing at s=512 psi")
from math import sqrt


def chi2_ppf(p, df):
    # Wilson-Hilferty approximation
    zz = z(p)
    return df * (1 - 2 / (9 * df) + zz * sqrt(2 / (9 * df))) ** 3


for n in (15, 30, 100):
    df = n - 1
    lo = sqrt(df / chi2_ppf(0.95, df)); hi = sqrt(df / chi2_ppf(0.05, df))
    s = 512
    b134 = (1.34 * s * lo, 1.34 * s * hi); b233 = (2.33 * s * lo - 500, 2.33 * s * hi - 500)
    print("    n=%-4d s in [%.0f, %.0f] psi (x%.3f..%.3f); 1.34s margin %.0f..%.0f; 2.33s-500 margin %.0f..%.0f psi;"
          " governing margin swing %.0f..%.0f psi = %.0f..%.0f lb/yd3 at 8 psi/lb" % (
              n, s * lo, s * hi, lo, hi, *b134, *b233, max(b134[0], b233[0]), max(b134[1], b233[1]),
              (max(b134[0], b233[0]) - 693) / 8, (max(b134[1], b233[1]) - 693) / 8))
print("D3. Tests to distinguish a margin of k=1.00 s from k=1.34 s (ACI 301 branch), one-sided alpha_1, power 0.8")
dk = 0.34
npar = math.ceil(K * (1 + 1.34 ** 2 / 2) / dk ** 2)
print("    parametric (x-bar and s): n = K(1+k^2/2)/dk^2 = %d i.i.d. tests; x(1+9*0.2)=%.1f -> %d at cluster 10, ICC 0.2" % (npar, 2.8, math.ceil(npar * 2.8)))
for k1, k0 in ((1.34, 1.0), (2.98, 1.34)):
    p1 = N.cdf(-k1 * math.sqrt(3)); p0 = N.cdf(-k0 * math.sqrt(3))
    q1 = N.cdf(-k1 - 500 / 512); q0 = N.cdf(-k0 - 500 / 512)
    print("    per-test P(3-avg<f'c): k=%.2f %.5f vs k=%.2f %.5f; P(test<f'c-500 at s=512): %.6f vs %.5f" % (k1, p1, k0, p0, q1, q0))
pA, pB = 0.02, 0.06
nb = math.ceil(((z(1 - alpha_i(1)) * sqrt(pA * (1 - pA)) + Z80 * sqrt(pB * (1 - pB))) / (pB - pA)) ** 2)
print("    failure-count route, any-violation rate ~2%% vs ~6%% per test: n = %d i.i.d. tests (moving averages overlap, so"
      " this is optimistic)" % nb)
print("D4. Lab bias b (psi) shifts the observed margin by b/s: b=100/200/300 at s=512 ->",
      [round(b / 512, 2) for b in (100, 200, 300)], "s, against the 0.34 s difference to detect")
for sd_diff in (200, 300):
    for prec in (0.1, 0.05):
        npairs = math.ceil((1.96 * sd_diff / (prec * 512)) ** 2)
        print("    companion pairs to estimate b to +-%.2f s (95%%) with SD of pair difference %d psi: %d" % (prec, sd_diff, npairs))
print("D5. 28-day lag + ~2 week reporting = ~1.5 months: fraction of a 33-month registration window lost = %.1f%%" % (100 * 1.5 / 33))

# ---------------------------------------------------------------------------------------------- E
hdr("E. TIME TO A POWERED DECISION: summary at registered delta, start M3, alpha_1, fixed-n (anytime-valid in brackets)")
for name, k, m, r, lag, ppy, R, P in lanes:
    for delta in (0.2, 0.1):
        per = neff(ppy, k, R[1], m, r, P[1])
        yrs = n_req(delta) / per
        yav = 2.2 * n_req(delta) / per
        print("    %-36s delta=%.1f: %.1f yr of resolved data [%.1f]; decision at ~M%.0f [M%.0f]" % (
            name, delta, yrs, yav, 3 + lag + 12 * yrs, 3 + lag + 12 * yav))
