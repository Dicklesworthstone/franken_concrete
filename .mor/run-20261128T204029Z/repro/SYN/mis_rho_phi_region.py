"""SYN bounded resolution step (run 20261128T204029Z). DERIVATION; stdlib only; no external input.

Question isolated in Phase 7: C049 (VERIFIED) and C029 (PARTIALLY_SUPPORTED) say the USGS MIS district lane
reaches delta = 0.2 SD "at ~M34". C079 (VERIFIED) is explicitly conditional on rho_d/phi lane parameters, and
C077 (PARTIALLY_SUPPORTED) finds the measured rho_e of 0.12-0.15 implies rho_d ~0.07-0.26, not 0.07-0.08.
Decisive premise: the joint (rho_d, phi_d) of the loss differential. This script re-uses the audited formula
from repro/P02/power_tables.py (re-run byte-identically by AUD-B) and only maps that formula over the ranges the
audited claims themselves report. It assigns no status and creates no new lane parameter.

Formula (P02 power_tables.py, header and B4):
  n_eff = T * [m/(1+(m-1)r)] * [k/(1+(k-1)rho_d)] * (1-phi)/(1+phi),  MIS: k=19, m=2, r=0.2, 12 periods/yr
  T = resolved months = end_month - 3 (registration from M3) - 2.5 (publication lag)
  n_req(delta) = ceil(((z_{1-alpha_1} + z_0.8)/delta)^2), alpha_1 = 0.05/(1*2) = 0.025 one-sided, fixed-n

Ranges taken from the ledger, not invented:
  rho_d: C077 corrected range 0.07-0.26 (Gaussian zero-mean 0.07-0.08; kurtosis 0.15-0.26; nonzero mean 0.11-0.14);
         C079 lo/mid/hi 0.0/0.08/0.18; toy forecaster's measured ICC of d = -0.015 (C076; mis_rho.out [4]).
  phi_d: C079 lo/mid/hi 0.1/0.3/0.5; toy forecaster's measured lag-1 of d 0.280 (district-demeaned) and 0.785
         (around grand mean) (C076; mis_rho.out [4]).

Second check (C065 vs case row E356): R2's 8 x 80,000 yd3 network at 8.5 yd3/load over 250 days versus DR:81's
1,200 yd3/day, each with the 0.30 h shortening at $78/truck-h.
"""
from statistics import NormalDist
import math

z = NormalDist().inv_cdf
K, M, R = 19, 2, 0.2
START, LAG = 3, 2.5


def n_req(delta, i=1, power=0.8):
    a = 0.05 / (i * (i + 1))
    return math.ceil(((z(1 - a) + z(power)) / delta) ** 2)


def neff(T, rho, phi):
    return T * (M / (1 + (M - 1) * R)) * (K / (1 + (K - 1) * rho)) * (1 - phi) / (1 + phi)


def mde(n, i=1, power=0.8):
    a = 0.05 / (i * (i + 1))
    return (z(1 - a) + z(power)) / math.sqrt(n) if n > 0 else float("inf")


def month_reached(delta, rho, phi):
    need = n_req(delta)
    per_month = neff(1.0, rho, phi)
    if per_month <= 0:
        return float("inf")
    return START + LAG + need / per_month


def phi_max(delta, rho, end=36):
    """Largest phi for which n_eff(T at end) >= n_req(delta); None if none in [0,1)."""
    T = end - START - LAG
    need = n_req(delta)
    base = T * (M / (1 + (M - 1) * R)) * (K / (1 + (K - 1) * rho))
    q = need / base  # need (1-phi)/(1+phi) >= q
    if q >= 1:
        return None
    return (1 - q) / (1 + q)


print("n_req: delta=0.2 -> %d, delta=0.1 -> %d (one-sided alpha_1=0.025, power 0.8, fixed-n)" % (n_req(0.2), n_req(0.1)))
print("Reproduction check against C079/B4 thresholds (rho_d max at M36 for delta=0.2):")
for phi in (0.0, 0.1, 0.3, 0.5):
    T = 36 - START - LAG
    base = T * (M / (1 + (M - 1) * R)) * (1 - phi) / (1 + phi)
    rho = (base * K / n_req(0.2) - 1) / (K - 1)
    print("  phi=%.1f -> rho_d <= %.3f" % (phi, rho))

rhos = [-0.015, 0.0, 0.07, 0.08, 0.11, 0.14, 0.18, 0.217, 0.26]
phis = [0.0, 0.1, 0.28, 0.3, 0.5, 0.785]
print("\nA. Program month at which delta=0.2 becomes decidable (fixed-n single look); '>M36' means not in program.")
print("   rho_d \\ phi_d " + "".join("%9.3f" % p for p in phis))
for rho in rhos:
    row = []
    for phi in phis:
        mth = month_reached(0.2, rho, phi)
        row.append("%9s" % ("M%.0f" % mth if mth <= 36 else ">M36"))
    print("   %13.3f  " % rho + "".join(row))

print("\nB. MDE at M36 (SD of the loss differential d):")
print("   rho_d \\ phi_d " + "".join("%9.3f" % p for p in phis))
for rho in rhos:
    T = 36 - START - LAG
    print("   %13.3f  " % rho + "".join("%9.3f" % mde(neff(T, rho, phi)) for phi in phis))

print("\nC. Largest phi_d that still allows delta=0.2 by M36, per rho_d:")
for rho in rhos:
    pm = phi_max(0.2, rho)
    print("   rho_d=%.3f -> phi_d <= %s" % (rho, "none" if pm is None else "%.3f" % pm))

print("\nD. C065 vs E356 arithmetic (0.30 h shorter cycle, $78/truck-h, 250 days):")
loads_r2 = 8 * 80000 / 8.5 / 250
loads_dr = 1200 / 8.5
for name, loads in (("R2 640,000 yd3 network", loads_r2), ("DR:81 1,200 yd3/day", loads_dr)):
    th = loads * 0.30
    print("   %-24s loads/day %.2f  truck-h/day %.2f  $/yr %.0f" % (name, loads, th, th * 78 * 250))
print("   E356 prints 42.35 truck-h/day and ~$0.83M/yr next to the 640,000 yd3 network.")
