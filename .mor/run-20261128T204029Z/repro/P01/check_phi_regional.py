"""P01 v3: does the regional RMX-ops > plant-ops result survive high phi and two plants?

Run: python3 -I check_phi_regional.py   (loads value_levers.py by path; its __main__ block is not run)
"""
import importlib.util
import os
import random
import statistics as st

here = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("vl", os.path.join(here, "value_levers.py"))
vl = importlib.util.module_from_spec(spec)
spec.loader.exec_module(vl)

rng = random.Random(vl.SEED + 5)
cells = {}
for _ in range(vl.N * 2):
    p = vl.draw(rng)
    c, meta = vl.regional(p, rng)
    rm = c["dispatch_fleet"] + c["mix_overdesign"] + c["scm_sourcing"]
    cp = c["rawmix_kiln_fuel"] + c["kiln_reliability_refractory"] + c["grinding_product_mix"] + c["terminal_logistics"]
    band = 0 if p["phi"] < 0.1 else (1 if p["phi"] < 0.25 else 2)
    cells.setdefault((meta["plants"], band), []).append((rm, cp))
labels = ("phi<0.10", "0.10-0.25", "0.25-0.50")
print(f"seed {vl.SEED + 5}; draws {vl.N * 2}")
for k in (1, 2):
    for b in range(3):
        v = cells[(k, b)]
        pr = sum(1 for a, x in v if a > x) / len(v)
        print(f"  {k} plant(s), {labels[b]:9s} n={len(v):5d}: P(RMX ops > plant ops) = {pr:.3f}; "
              f"medians ${st.median(a for a, _ in v) / 1e6:.2f}M vs ${st.median(x for _, x in v) / 1e6:.2f}M")
# extreme: phi pinned at 0.5 (half the year sold out), two plants
rng = random.Random(vl.SEED + 6)
v = []
for _ in range(vl.N):
    p = vl.draw(rng)
    p["phi"] = 0.5
    c, meta = vl.regional(p, rng)
    if meta["plants"] == 2:
        rm = c["dispatch_fleet"] + c["mix_overdesign"] + c["scm_sourcing"]
        cp = c["rawmix_kiln_fuel"] + c["kiln_reliability_refractory"] + c["grinding_product_mix"] + c["terminal_logistics"]
        v.append((rm, cp))
pr = sum(1 for a, x in v if a > x) / len(v)
print(f"  2 plants, phi=0.5 pinned n={len(v)}: P(RMX ops > plant ops) = {pr:.3f}; "
      f"medians ${st.median(a for a, _ in v) / 1e6:.2f}M vs ${st.median(x for _, x in v) / 1e6:.2f}M")
