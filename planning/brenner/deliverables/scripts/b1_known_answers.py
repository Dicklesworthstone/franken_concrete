"""B1 known-answer and Fermi checks (std-only; run with python3 -I).

Every input is printed next to its source label so the output can be cited.
Labels: FACT(matdb/eCFR/SRM via MOR_CASE or R3), [U] = literature not verified locally,
DESIGN = assumed sizing input.
"""
import math

R = 8.314462618  # J/(mol K), CODATA exact

print("== KAT-5 equivalent age (Arrhenius), the integrand ShiftedMobility computes as r_ref*int dt/a_T")
Ea, Tref = 40000.0, 293.15  # R3 KAT-5 inputs (DESIGN test values)


def f(T):
    return math.exp(-(Ea / R) * (1.0 / T - 1.0 / Tref))


iso = f(313.15) * 1.0
# linear ramp 293.15 -> 313.15 K over 1 day, composite Simpson with 2e5 panels
n = 200000
h = 1.0 / n
s = f(293.15) + f(313.15)
for i in range(1, n):
    T = 293.15 + 20.0 * i * h
    s += (4 if i % 2 else 2) * f(T)
ramp = s * h / 3.0
print(f"  isothermal 313.15 K, 1 d  -> t_e = {iso:.5f} d   (R3 KAT-5 says 2.85230)")
print(f"  ramp 293.15->313.15 K, 1 d -> t_e = {ramp:.5f} d   (R3 KAT-5 says 1.78733)")
# piecewise-linear measured history: summing linear segments equals the integral of the
# piecewise-linear path, so a per-segment integrator suffices for logged temperature histories.
seg = [(293.15, 303.15, 0.5), (303.15, 313.15, 0.5)]
tot = 0.0
for a, b, d in seg:
    m = 20000
    hh = d / m
    ss = f(a) + f(b)
    for i in range(1, m):
        ss += (4 if i % 2 else 2) * f(a + (b - a) * i / m)
    tot += ss * hh / 3.0
print(f"  same ramp as two linear segments summed -> {tot:.5f} d (equal: segment summation is exact)")

print("\n== KAT-4 Bogue (ASTM C150 coefficients [U]) on SRM 2686a information oxides (R3 §4, certificate FACT)")
CaO, SiO2, Al2O3, Fe2O3, SO3 = 64.09, 21.71, 3.70, 3.65, 0.56
AF = Al2O3 / Fe2O3
C3S = 4.071 * CaO - 7.600 * SiO2 - 6.718 * Al2O3 - 1.430 * Fe2O3 - 2.852 * SO3
C2S = 2.867 * SiO2 - 0.7544 * C3S
C3A = 2.650 * Al2O3 - 1.692 * Fe2O3
C4AF = 3.043 * Fe2O3
cert = {"C3S": (63.35, 1.29), "C2S": (18.68, 1.42), "C3A": (2.46, 0.67), "C4AF": (10.76, 1.44)}
for k, v in (("C3S", C3S), ("C2S", C2S), ("C3A", C3A), ("C4AF", C4AF)):
    c, u = cert[k]
    print(f"  {k}: Bogue {v:6.2f}  certified {c:5.2f} +/- {u:4.2f}  diff {v - c:+5.2f}  {'OUTSIDE U' if abs(v - c) > u else 'inside U'}")
print(f"  A/F = {AF:.3f} (Bogue C150 form requires >= 0.64)")

print("\n== KAT-1/2 calcination and Subpart H ratios (matdb values via MOR E159-E160)")
mixed = -635.09 - 393.522 + 1206.92
usgs_mix = -635.09 - 393.5 + 1207.4
print(f"  dH298 mixed NBS calcite+CaO, JANAF CO2 = {mixed:.3f} kJ/mol; USGS calcite+CO2, NBS CaO = {usgs_mix:.3f}; spread {usgs_mix - mixed:.3f}")
print(f"  CO2/CaO = {44.0095 / 56.0794:.6f} (Eq. H-3: 0.785); CO2/MgO = {44.0095 / 40.3044:.6f} (Eq. H-3: 1.092)")

print("\n== Bond 70 um domain vs kiln-feed (raw meal) fineness: RRSB fit through two sieve residues")
print("   inputs: typical raw-meal residues R90 and R200 [U] (industry practice, not verified locally)")


def p80_from_residues(r90, r200):
    # RRSB: R(x) = exp(-(x/x0)^n)
    a, b = -math.log(r90), -math.log(r200)
    nn = math.log(b / a) / math.log(200.0 / 90.0)
    x0 = 90.0 / a ** (1.0 / nn)
    return x0 * (-math.log(0.20)) ** (1.0 / nn), nn, x0


for r90, r200 in ((0.10, 0.010), (0.12, 0.015), (0.15, 0.020), (0.18, 0.025)):
    p80, nn, x0 = p80_from_residues(r90, r200)
    flag = "REFUSED (<70 um)" if p80 < 70 else "inside domain"
    print(f"  R90={r90:.0%} R200={r200:.1%}: n={nn:.3f} x0={x0:5.1f} um  P80={p80:5.1f} um  -> {flag}")
print("   finished cement (Blaine 350-450 m2/kg [U]) is far below 70 um: always refused")

print("\n== Solver sizing Fermi (DESIGN inputs)")
weeks, products, mills, terminals = 52, 3, 2, 4
cont = (mills * products * weeks  # production
        + products * weeks  # plant silo inventory
        + 2 * terminals * products * weeks  # shipments + terminal inventory
        + 3 * weeks)  # clinker production, inventory, purchase
binaries_outage = weeks
binaries_changeover = mills * products * weeks
rows = int(cont * 0.8)
print(f"  FC-2 annual campaign LP: ~{cont} continuous vars, ~{rows} rows, {binaries_outage} outage binaries (SOS1),"
      f" {binaries_changeover} changeover binaries")
print(f"  dense storage {rows}x{cont} = {rows * cont / 1e6:.2f} M entries ({rows * cont * 8 / 2**20:.1f} MiB);"
      f" fsci largest tested case = 50 vars (E175): {cont / 50:.0f}x beyond")
plants, terminals_nat, counties = 97, 350, 3143
arcs_pt = plants * terminals_nat
arcs_tc = int(terminals_nat * counties * 0.05)  # keep 5% of terminal-county pairs inside a haul radius
print(f"  national flow: nodes ~{plants + terminals_nat + counties}, arcs plant->terminal {arcs_pt}, terminal->county ~{arcs_tc}"
      f" (5% radius prune), plus plant->county truck arcs ~{int(plants * counties * 0.05)}")
print(f"  monthly time-expansion x12: ~{12 * (plants + terminals_nat + counties)} nodes, ~{12 * (arcs_pt + arcs_tc + int(plants * counties * 0.05))} arcs")
