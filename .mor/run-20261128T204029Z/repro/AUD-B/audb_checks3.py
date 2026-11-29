"""AUD-B check 3 (auditor cc_2): joint heterogeneity + within-season correlation condition for the 80-cluster floor,
and the floor SNR under alternative joint-power conventions. Usage: python3 -I -B audb_checks3.py
Season-level paired difference D_w = Delta_w + eps_w, Var(Delta_w) = tau^2, Var(eps_w) = sigma_L^2 (1+(L-1)rho_p)/L,
s_L = Delta/sigma_L, so 1/SNR^2 = (tau/Delta)^2 + (1+(L-1)rho_p)/(L s_L^2)."""
import math, random
from statistics import NormalDist
z = NormalDist().inv_cdf
L = 9000
conv = {"C=4 independence 0.8^(1/4) (claim)": z(0.8 ** 0.25), "union bound J=4 (1-0.2/4)": z(1 - 0.2 / 4),
        "union bound J=8 (forestry 27.20 now)": z(1 - 0.2 / 8)}
for lab, zp in conv.items():
    print("floor SNR for n=80, i=1, %-38s = %.3f" % (lab, (z(0.975) + zp) / math.sqrt(80)))
s80 = (z(0.975) + z(0.8 ** 0.25)) / math.sqrt(80)
print("\nrho_p threshold with heterogeneity (claim convention, SNR80 = %.3f)" % s80)
for sL in (0.05, 0.1, 0.2):
    out = []
    for dt in (float("inf"), 2.0, 1.0, 0.6, 0.45):
        room = 1 / s80 ** 2 - (0 if dt == float("inf") else 1 / dt ** 2)
        rp = (L * sL * sL * room - 1) / (L - 1) if room > 0 else float("nan")
        out.append("Delta/tau=%s -> %.4f" % ("inf" if dt == float("inf") else "%.2f" % dt, rp))
    print("  s_L=%.2f: %s" % (sL, "; ".join(out)))
# Monte Carlo check of the joint formula at one point: s_L=0.1, Delta/tau=1, rho_p at the joint threshold
rng = random.Random(5)
sL, dt = 0.1, 1.0
rp = (L * sL * sL * (1 / s80 ** 2 - 1 / dt ** 2) - 1) / (L - 1)
Delta, sigL = 1.0, 1.0 / sL; tau = Delta / dt
var_eps = sigL ** 2 * (1 + (L - 1) * rp) / L
D = [Delta + rng.gauss(0, tau) + rng.gauss(0, math.sqrt(var_eps)) for _ in range(200000)]
m = sum(D) / len(D); sd = math.sqrt(sum((x - m) ** 2 for x in D) / (len(D) - 1))
print("\nMC at s_L=0.10, Delta/tau=1.0, rho_p=%.4f: season SNR %.3f (target %.3f)" % (rp, m / sd, s80))
