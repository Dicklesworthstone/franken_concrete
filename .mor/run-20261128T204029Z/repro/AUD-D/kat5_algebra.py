# AUD-D: algebraic check that r_ref * integral dt / a_T (Arrhenius shift, ln a_T = (E/R)(1/T - 1/T_ref))
# equals ASTM C1074 FHP equivalent age t_e = integral exp(-(E/R)(1/T - 1/T_ref)) dt when r_ref = 1 s^-1.
# Reproduces R3 KAT-5 closed-form targets (isothermal 313.15 K 1 d -> 2.85230 d; ramp 293.15->313.15 K over 1 d -> 1.78733 d).
import math
E, R, Tref = 40000.0, 8.314462618, 293.15
inv_aT = lambda T: math.exp(-(E / R) * (1.0 / T - 1.0 / Tref))   # 1/a_T == C1074 Arrhenius age factor
iso = inv_aT(313.15) * 1.0                                         # days
n = 200000                                                          # midpoint rule over a linear ramp
ramp = sum(inv_aT(293.15 + 20.0 * (i + 0.5) / n) for i in range(n)) / n
print(f"isothermal t_e = {iso:.5f} d ; linear-ramp t_e = {ramp:.5f} d")
