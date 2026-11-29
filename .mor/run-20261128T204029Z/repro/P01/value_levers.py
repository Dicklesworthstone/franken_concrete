"""P01: Fermi value-at-stake by decision family for three representative units.

Run: python3 -I value_levers.py

Definitions
  base B      = annual $ pool the decision family acts on (spend, revenue or capex).
  leverage    = $/yr per 1% relative improvement of B ("value per unit of controllable variance").
  f           = plausible controllable fraction of B versus a competent baseline (ASSUMED ranges).
  dV          = annual value at stake = sum over sub-levers of B_i * f_i (+ regime terms).
Every range is labelled in PARAMS below. U = uniform, LU = log-uniform.
Units: $ nominal 2025-26, metric tonnes unless stated, yd3 for concrete.
Regime variable phi = fraction of the year the cement plant's effective capacity binds
(UNKNOWN; no plant-level output data, E298). It gates throughput, reliability and freed-clinker value.
Decarbonization is reported by carbon-price scenario only (US federal price = 0; E266, E270).
"""
import math
import random
import statistics as st

SEED = 20261128
N = 40000
LB_PER_T = 2204.62

PARAMS = {
    # ---- ready-mix network (unit A; R2:394 DESIGN 8 x 80,000 yd3) ----
    "rmx_price":        ("U", 160, 190, "Titan FY2025 $162.36/yd3 (R4:937 FACT-dagger); DR:111 $185 illustrative"),
    "rmx_load":         ("U", 8.0, 9.0, "DR:81 8.5 base, 7 adverse; KA-CON-28 legal-load bound"),
    "rmx_cycle":        ("U", 1.5, 2.0, "DR:81 1.65 base, 2.4 adverse"),
    "truck_rate":       ("U", 65, 95, "DR:111 $78/truck-h illustrative; QCEW $1,485/wk (E309) as wage floor"),
    "peak_factor":      ("U", 1.2, 1.4, "ASSUMED peak-day fleet over average"),
    "truck_fixed":      ("LU", 25e3, 45e3, "ASSUMED $/truck/yr ownership; not in corpus"),
    "f_dispatch":       ("LU", 0.03, 0.15, "ASSUMED; DR:221 forbids '10%' claims; no measured RMX dispatch savings in corpus (E353)"),
    "f_fleet_follow":   ("U", 0.5, 1.0, "ASSUMED share of truck-h saving that converts to fleet reduction"),
    "ret_share":        ("U", 0.003, 0.015, "E252: 61% of NQB respondents <0.5%, 26% 0.5-2%+"),
    "ret_unit_cost":    ("U", 105, 165, "DR:111 $112 material + ASSUMED $10-40 handling/disposal"),
    "f_returned":       ("U", 0.15, 0.40, "ASSUMED controllable share of returned volume"),
    "mix_eligible":     ("U", 0.3, 0.7, "ASSUMED share of volume like NQB Q11 mixes (<=5,000 psi, not spec-governed; E247, E355)"),
    "mix_removable_lb": ("U", 0.0, 60.0, "overdesign_breakeven.out: 0-66 lb/yd3 economically removable at C_fail $0.1-2M, s 512-650"),
    "overbatch_lb":     ("U", 0.0, 3.0, "E252: 51% batch cement >0.5-1.0% over target; ~450 lb cement/yd3 ASSUMED"),
    "cement_deliv":     ("U", 170, 200, "E203 mill $160 + DR:79 inland $22-35 illustrative; E335 Miller-Osborne 48-76 mi"),
    "scm_pts":          ("U", 0.0, 8.0, "ASSUMED extra SCM replacement points available (supply-gated; DR:54, E304)"),
    "cementitious_lb":  ("U", 500, 600, "ASSUMED total cementitious lb/yd3"),
    "scm_discount":     ("U", 40, 120, "ASSUMED cement-minus-SCM $/t; SCM prices not in corpus"),
    "f_price_rmx":      ("LU", 0.0025, 0.02, "ASSUMED price-realization/fee-capture gain (DR:60, R4 M-14); not measured"),
    "capex_share_rmx":  ("U", 0.04, 0.08, "ASSUMED RMX capex/revenue"),
    "f_capex":          ("U", 0.05, 0.20, "ASSUMED avoidable capex misallocation (NPV fraction)"),
    # ---- integrated cement plant (unit B; DR:123 illustrative, KA-CON-08) ----
    "cem_price":        ("U", 160, 175, "E203 $160 mill value; E221 Amrize $171.36 9M 2026; DR:123 $170"),
    "cem_vc":           ("U", 70, 90, "DR:123 $78 base, $90 downside (illustrative)"),
    "cf":               ("U", 0.80, 0.88, "E365 US 0.820; R2:392 0.85 DESIGN"),
    "gj_per_t":         ("U", 3.3, 4.5, "R7:141 best 3.3, world ~3.9; E351 Canadian avg 4.69"),
    "fuel_usd_gj":      ("U", 2.5, 5.0, "EIA QCR Table 27 US other-industrial coal $75.31/st YTD 2026 (fetched); ASSUMED 20-25 MMBtu/st -> $2.9-3.6/GJ; AF lower, gas higher"),
    "f_fuel":           ("LU", 0.005, 0.05, "E343/E344 vendor 2-5% UNAUDITED; lower bound widened for no audit"),
    "f_tph":            ("U", 0.0, 0.05, "E343 vendor 2-5% production (Fuller), 5-8% (R7:410) UNAUDITED; capped at 5%"),
    "phi":              ("U", 0.0, 0.5, "UNKNOWN binding fraction; US clinker util 69-74% of nameplate (E207, E226); FRR binds at 87% (E332)"),
    "downtime":         ("U", 0.02, 0.08, "ASSUMED unplanned downtime share of operating hours"),
    "f_rel":            ("U", 0.10, 0.30, "ASSUMED reducible share of unplanned downtime/stops"),
    "stops":            ("U", 10, 30, "R2:410 10-30 kiln stops/yr DESIGN"),
    "stop_cost":        ("LU", 30e3, 150e3, "ASSUMED restart fuel, off-spec, labour per unplanned stop (excl. lost margin)"),
    "refractory":       ("LU", 1.5e6, 3.0e6, "R4 KAT-CON-06 $4.8M per 24 months DESIGN input"),
    "f_refr":           ("U", 0.05, 0.20, "ASSUMED refractory consumption reduction"),
    "kwh_grind":        ("U", 25, 42, "R7:432-433 ball 30-42, VRM 20-30 kWh/t (FACT-U)"),
    "elec":             ("U", 0.06, 0.10, "EIA EPM 5.6.A industrial 8.90c Sep-2025, 9.52c Sep-2026 (fetched); large-load discount ASSUMED"),
    "f_grind":          ("U", 0.02, 0.06, "ASSUMED mill/separator control gain"),
    "dcf_pts":          ("U", 0.5, 3.0, "ASSUMED further clinker-factor points (C595 IL cap 15% limestone; E212 IL already ~60% of shipments)"),
    "clk_net_save":     ("U", 25, 50, "ASSUMED clinker variable cost minus limestone cost, $/t"),
    "freight_t":        ("U", 15, 35, "DR:79 inland $22/$35 illustrative; E226 38.4 Mt plant-to-terminal moves"),
    "f_logistics":      ("U", 0.01, 0.05, "ASSUMED mode/replenishment/demurrage gain"),
    "f_price_cem":      ("U", 0.0, 0.01, "ASSUMED; oligopoly, FRR elasticity -2.03 (E331), antitrust (E357)"),
    "sust_capex_t":     ("U", 8, 15, "ASSUMED sustaining capex $/t cement"),
    # ---- regional company extras (unit C; R2:398 DESIGN) ----
    "precast_contrib":  ("U", 2.5e6, 3.5e6, "DR:115 $256,500/month at constraint = $3.08M/yr (illustrative)"),
    "f_precast":        ("U", 0.03, 0.12, "ASSUMED extra bed cycles from scheduling (DR:115 +15 cycles = 16.7% via capex)"),
    "capex_share_co":   ("U", 0.07, 0.12, "ASSUMED company capex/revenue"),
    "ma_deal":          ("LU", 100e6, 600e6, "ASSUMED regional deal size (E214 Summit $11.5B is national scale)"),
    "ma_years":         ("U", 3, 8, "ASSUMED years between deals"),
    "f_ma":             ("U", 0.05, 0.25, "ASSUMED avoidable value error per deal"),
}

FAMILIES = ["dispatch_fleet", "mix_overdesign", "rawmix_kiln_fuel", "kiln_reliability_refractory",
            "grinding_product_mix", "terminal_logistics", "scm_sourcing", "pricing_quoting",
            "precast_beds", "capital_ma"]


def draw(rng):
    p = {}
    for k, (kind, a, b, _) in PARAMS.items():
        if kind == "U":
            p[k] = rng.uniform(a, b)
        else:
            p[k] = math.exp(rng.uniform(math.log(a), math.log(b)))
    return p


def rmx(p, V):
    loads = V / p["rmx_load"]
    truck_h = loads * p["rmx_cycle"]
    truck_cost = truck_h * p["truck_rate"]
    fleet = truck_h / (250 * 9) * p["peak_factor"]
    fleet_fixed = fleet * p["truck_fixed"]
    revenue = V * p["rmx_price"]
    usd_lb = p["cement_deliv"] / LB_PER_T
    returned = p["ret_share"] * V * p["ret_unit_cost"] * p["f_returned"]
    d = {
        "dispatch_fleet": p["f_dispatch"] * truck_cost + p["f_dispatch"] * p["f_fleet_follow"] * fleet_fixed + returned,
        "mix_overdesign": V * (p["mix_eligible"] * p["mix_removable_lb"] + p["overbatch_lb"]) * usd_lb,
        "scm_sourcing": V * p["scm_pts"] / 100 * p["cementitious_lb"] / LB_PER_T * p["scm_discount"],
        "pricing_quoting": revenue * p["f_price_rmx"],
        "capital_ma": revenue * p["capex_share_rmx"] * p["f_capex"],
    }
    bases = {"revenue": revenue, "truck_var": truck_cost, "fleet_fixed": fleet_fixed,
             "cementitious_spend": V * p["cementitious_lb"] / LB_PER_T * p["cement_deliv"],
             "returned_only": returned, "trucks": fleet}
    return d, bases


def plant(p, shipped=1.125e6):
    clinker = shipped * p["cf"]
    margin = p["cem_price"] - p["cem_vc"]
    phi = p["phi"]
    fuel_bill = clinker * p["gj_per_t"] * p["fuel_usd_gj"]
    grind_bill = shipped * p["kwh_grind"] * p["elec"]
    freight = shipped * p["freight_t"]
    revenue = shipped * p["cem_price"]
    clk_saved = p["dcf_pts"] / 100 * shipped
    d = {
        "rawmix_kiln_fuel": fuel_bill * p["f_fuel"] + p["f_tph"] * shipped * phi * margin,
        "kiln_reliability_refractory": (p["downtime"] * p["f_rel"] * shipped * phi * margin
                                        + p["stops"] * p["f_rel"] * p["stop_cost"]
                                        + p["refractory"] * p["f_refr"]),
        "grinding_product_mix": (grind_bill * p["f_grind"]
                                 + (1 - phi) * clk_saved * p["clk_net_save"]
                                 + phi * clk_saved / p["cf"] * margin),
        "terminal_logistics": freight * p["f_logistics"],
        "pricing_quoting": revenue * p["f_price_cem"],
        "capital_ma": shipped * p["sust_capex_t"] * p["f_capex"],
    }
    bases = {"revenue": revenue, "fuel_bill": fuel_bill, "grind_power": grind_bill, "freight": freight,
             "margin_per_t": margin, "clinker": clinker}
    return d, bases


def regional(p, rng):
    k = rng.choice((1, 2))
    V = 30 * 80000
    a, ab = rmx(p, V)
    tot = {f: 0.0 for f in FAMILIES}
    for f, v in a.items():
        if f != "capital_ma":
            tot[f] += v
    internal_t = V * 0.2  # ~440 lb cement/yd3 (E256 circular; ASSUMED)
    rev_cem_ext = 0.0
    for _ in range(k):
        b, bb = plant(p)
        for f, v in b.items():
            if f != "capital_ma":
                tot[f] += v
        rev_cem_ext += bb["revenue"]
    rev_cem_ext = max(0.0, rev_cem_ext - internal_t * p["cem_price"])
    tot["precast_beds"] = 2 * p["precast_contrib"] * p["f_precast"]
    revenue = ab["revenue"] + rev_cem_ext + 2 * 12 * 256500 * 3  # precast revenue ~3x contribution (ASSUMED)
    capex = revenue * p["capex_share_co"]
    tot["capital_ma"] = capex * p["f_capex"] + p["ma_deal"] / p["ma_years"] * p["f_ma"]
    return tot, {"revenue": revenue, "capex": capex, "plants": k}


def summarize(name, rows, fams):
    print(f"\n=== {name}: annual value at stake dV ($M/yr), N={len(rows)} draws ===")
    print(f"{'family':30s} {'p10':>7s} {'p50':>7s} {'p90':>7s}  {'P(rank1)':>8s} {'median rank':>11s} {'P(top3)':>8s}")
    ranks = {f: [] for f in fams}
    for r in rows:
        order = sorted(fams, key=lambda f: -r[f])
        for i, f in enumerate(order):
            ranks[f].append(i + 1)
    res = []
    for f in fams:
        vals = sorted(r[f] / 1e6 for r in rows)
        q = lambda x: vals[int(x * (len(vals) - 1))]
        p1 = sum(1 for x in ranks[f] if x == 1) / len(rows)
        p3 = sum(1 for x in ranks[f] if x <= 3) / len(rows)
        res.append((q(0.5), f, q(0.1), q(0.9), p1, st.median(ranks[f]), p3))
    for med, f, lo, hi, p1, mr, p3 in sorted(res, reverse=True):
        print(f"{f:30s} {lo:7.2f} {med:7.2f} {hi:7.2f}  {p1:8.3f} {mr:11.1f} {p3:8.3f}")
    return ranks


def pairwise(name, rows, pairs):
    print(f"--- {name}: pairwise P(A > B) ---")
    for a, b in pairs:
        pr = sum(1 for r in rows if r[a] > r[b]) / len(rows)
        print(f"  P({a} > {b}) = {pr:.3f}")


def leverage_table():
    """$/yr per 1% of base at central (midpoint) inputs."""
    mid = {k: (a + b) / 2 if kind == "U" else math.sqrt(a * b) for k, (kind, a, b, _) in PARAMS.items()}
    _, ab = rmx(mid, 640000)
    _, bb = plant(mid)
    print("\n=== Leverage: $M/yr per 1% relative improvement of the family's base (midpoint inputs) ===")
    rows = [
        ("A metro RMX: price realization (revenue)", ab["revenue"]),
        ("A metro RMX: cementitious spend (mix/overdesign/SCM)", ab["cementitious_spend"]),
        ("A metro RMX: truck variable cost (dispatch)", ab["truck_var"]),
        ("A metro RMX: fleet ownership (fleet sizing)", ab["fleet_fixed"]),
        ("B cement plant: price realization (revenue)", bb["revenue"]),
        ("B cement plant: outbound freight (logistics)", bb["freight"]),
        ("B cement plant: kiln fuel bill", bb["fuel_bill"]),
        ("B cement plant: finish-grinding power", bb["grind_power"]),
        ("B cement plant: 1% throughput if fully sold out (phi=1)", 1.125e6 * bb["margin_per_t"]),
        ("B cement plant: 1% throughput at phi=0.25", 1.125e6 * bb["margin_per_t"] * 0.25),
        ("B cement plant: 1 clinker-factor point, demand-limited", 0.01 * 1.125e6 * mid["clk_net_save"] * 100),
        ("B cement plant: 1 clinker-factor point, sold out", 0.01 * 1.125e6 / mid["cf"] * bb["margin_per_t"] * 100),
    ]
    for label, base in rows:
        print(f"  {label:62s} base ${base / 1e6:8.2f}M  -> ${base / 1e6 / 100:6.3f}M per 1%"
              if "point" not in label and "throughput" not in label else
              f"  {label:62s} ${base / 1e6 / 100:6.3f}M per unit")
    print(f"  (A: trucks avg-peak ~{ab['trucks']:.0f}; B: clinker {bb['clinker'] / 1e6:.3f} Mt, margin ${bb['margin_per_t']:.1f}/t)")


def phi_split(rows_b):
    print("\n=== Plant ordering conditional on phi (capacity-binding fraction) ===")
    for lo, hi in ((0.0, 0.1), (0.1, 0.25), (0.25, 0.5)):
        sub = [r for r in rows_b if lo <= r["_phi"] < hi]
        meds = sorted(((st.median(r[f] for r in sub) / 1e6, f) for f in
                       ["rawmix_kiln_fuel", "kiln_reliability_refractory", "grinding_product_mix",
                        "terminal_logistics", "pricing_quoting", "capital_ma"]), reverse=True)
        print(f"  phi in [{lo},{hi}) n={len(sub)}: " + "; ".join(f"{f} {m:.2f}" for m, f in meds))


def decarb():
    print("\n=== Decarbonization: operational abatement value by carbon-price scenario (one plant) ===")
    mid_clk = 1.125e6 * 0.84
    for co2_per_clk in (0.83, 0.93):
        co2 = mid_clk * co2_per_clk
        for price, label in ((0, "US federal status quo (no price; E266/E270)"),
                             (25, "illustrative state-program price, ASSUMED"),
                             (80, "~CAD 110 x 0.72 FX ASSUMED; Canada OBPS marginal (R4:94-96)")):
            lo, hi = co2 * 0.01 * price, co2 * 0.04 * price
            print(f"  CO2 {co2 / 1e6:.3f} Mt/yr ({co2_per_clk} t/t clk), ${price}/t [{label}]: 1-4% abatement -> ${lo / 1e6:.2f}-{hi / 1e6:.2f}M/yr")
    print("  Clinker-factor cost savings are already counted under grinding_product_mix; not double counted here.")


def resolution_counts():
    print("\n=== Outcome accumulation (unit A/B), from R2:404-446 volumes and E241/E255 ===")
    V = 640000
    projects = V / (30 * 150)
    for margin, p in ((1525, 0.0007), (1525, 0.0012), (1150, 0.012), (1000, 0.0515)):
        ev = projects * p
        yrs = 30 / ev if ev else float("inf")
        print(f"  mix: margin {margin} psi, P(fail/project) {p * 100:.2f}% x {projects:.0f} project-equivalents/yr "
              f"-> {ev:.2f} failure events/yr; {yrs:,.0f} yr to observe 30 events at one network")
    print("  dispatch: ~301 loads/day, same-day resolution; ~250 day-clusters/yr per network (within-day correlation, R2:673)")
    print("  kiln fuel: switchback months ~12/yr/kiln (R7:417-418; E343 Mokra design) -> 2.5 yr for 30 periods per kiln")
    print("  capital & M&A: 0-3 decisions/yr per company, resolution years-decades (R2:445)")


if __name__ == "__main__":
    rng = random.Random(SEED)
    A, B, C = [], [], []
    for _ in range(N):
        p = draw(rng)
        a, _ = rmx(p, 640000)
        A.append(a)
        b, _ = plant(p)
        b["_phi"] = p["phi"]
        B.append(b)
        c, _ = regional(p, rng)
        C.append(c)
    print(f"seed {SEED}; draws {N}; Python {'.'.join(map(str, __import__('sys').version_info[:3]))}")
    leverage_table()
    summarize("A metro ready-mix network (640k yd3/yr)", A,
              ["dispatch_fleet", "mix_overdesign", "scm_sourcing", "pricing_quoting", "capital_ma"])
    pairwise("A", A, [("mix_overdesign", "dispatch_fleet"), ("pricing_quoting", "dispatch_fleet"),
                      ("pricing_quoting", "mix_overdesign"), ("dispatch_fleet", "scm_sourcing")])
    fb = ["rawmix_kiln_fuel", "kiln_reliability_refractory", "grinding_product_mix",
          "terminal_logistics", "pricing_quoting", "capital_ma"]
    summarize("B integrated cement plant (1.125 Mt/yr shipped)", B, fb)
    pairwise("B", B, [("grinding_product_mix", "rawmix_kiln_fuel"), ("terminal_logistics", "rawmix_kiln_fuel"),
                      ("kiln_reliability_refractory", "rawmix_kiln_fuel")])
    phi_split(B)
    summarize("C regional company (1-2 plants, 30 RMX plants, 2 precast)", C, FAMILIES)
    pairwise("C", C, [("capital_ma", "pricing_quoting"), ("pricing_quoting", "mix_overdesign"),
                      ("mix_overdesign", "dispatch_fleet"), ("dispatch_fleet", "rawmix_kiln_fuel"),
                      ("dispatch_fleet", "precast_beds"), ("mix_overdesign", "rawmix_kiln_fuel")])
    # operational-only ordering in C (excluding capital & pricing, the two least scoreable families)
    ops = ["dispatch_fleet", "mix_overdesign", "rawmix_kiln_fuel", "kiln_reliability_refractory",
           "grinding_product_mix", "terminal_logistics", "scm_sourcing", "precast_beds"]
    summarize("C regional company, operational families only", C, ops)
    # sum of the ready-mix-network families vs the cement-plant families in C
    rm = [r["dispatch_fleet"] + r["mix_overdesign"] + r["scm_sourcing"] for r in C]
    cp = [r["rawmix_kiln_fuel"] + r["kiln_reliability_refractory"] + r["grinding_product_mix"] + r["terminal_logistics"] for r in C]
    print(f"\n  C: P(ready-mix ops sum > cement-plant ops sum) = {sum(1 for x, y in zip(rm, cp) if x > y) / len(C):.3f}; "
          f"medians ${st.median(rm) / 1e6:.2f}M vs ${st.median(cp) / 1e6:.2f}M")
    decarb()
    resolution_counts()
    # one-at-a-time sensitivity of the A dispatch vs mix comparison
    print("\n=== Sensitivity: P(mix_overdesign > dispatch_fleet) in A by removable-lb tercile and f_dispatch tercile ===")
    rng2 = random.Random(SEED + 1)
    cells = {}
    for _ in range(N):
        p = draw(rng2)
        a, _ = rmx(p, 640000)
        i = min(2, int(p["mix_removable_lb"] / 20))
        j = 0 if p["f_dispatch"] < 0.0513 else (1 if p["f_dispatch"] < 0.0877 else 2)
        cells.setdefault((i, j), []).append(a["mix_overdesign"] > a["dispatch_fleet"])
    for i, lab in enumerate(("0-20 lb", "20-40 lb", "40-60 lb")):
        print(f"  removable {lab}: " + "  ".join(
            f"f_disp T{j + 1}: {sum(cells[(i, j)]) / len(cells[(i, j)]):.2f}" for j in range(3)))

    # ---- v2 checks (separate RNG streams; sections above are unchanged) ----
    print("\n=== v2: dispatch_fleet sub-lines in A (medians, $M/yr) ===")
    rng3 = random.Random(SEED + 2)
    tv, fl, rt = [], [], []
    for _ in range(N):
        p = draw(rng3)
        V = 640000
        truck_h = V / p["rmx_load"] * p["rmx_cycle"]
        tv.append(p["f_dispatch"] * truck_h * p["truck_rate"])
        fl.append(p["f_dispatch"] * p["f_fleet_follow"] * truck_h / 2250 * p["peak_factor"] * p["truck_fixed"])
        rt.append(p["ret_share"] * V * p["ret_unit_cost"] * p["f_returned"])
    print(f"  truck-hours {st.median(tv) / 1e6:.2f}; fleet ownership {st.median(fl) / 1e6:.2f}; returned concrete {st.median(rt) / 1e6:.2f}")

    print("\n=== v2: capital & M&A in C if controllable fractions are only 1-5% (f_capex, f_ma ~ U(0.01,0.05)) ===")
    rng4 = random.Random(SEED + 3)
    rows = []
    for _ in range(N):
        p = draw(rng4)
        p["f_capex"] = rng4.uniform(0.01, 0.05)
        p["f_ma"] = rng4.uniform(0.01, 0.05)
        c, _ = regional(p, rng4)
        rows.append(c)
    summarize("C with low capital controllability", rows, FAMILIES)

    print("\n=== v2: C conditional on number of cement plants ===")
    rng5 = random.Random(SEED + 4)
    byk = {1: [], 2: []}
    for _ in range(N):
        p = draw(rng5)
        c, meta = regional(p, rng5)
        rm = c["dispatch_fleet"] + c["mix_overdesign"] + c["scm_sourcing"]
        cp = c["rawmix_kiln_fuel"] + c["kiln_reliability_refractory"] + c["grinding_product_mix"] + c["terminal_logistics"]
        byk[meta["plants"]].append((rm, cp))
    for k, v in byk.items():
        pr = sum(1 for a, b in v if a > b) / len(v)
        print(f"  {k} plant(s): P(RMX ops > plant ops) = {pr:.3f}; medians ${st.median(a for a, _ in v) / 1e6:.2f}M vs ${st.median(b for _, b in v) / 1e6:.2f}M")

    print("\n=== v2: E356 / KA-CON-30 basis check ===")
    per_day_dr81 = 1200 / 8.5
    per_day_net = 640000 / 8.5 / 250
    print(f"  KA-CON-30 uses {per_day_dr81:.2f} loads/day = {1200 * 250:,} yd3/yr (DR:81 basis): "
          f"0.30 h x {per_day_dr81:.2f} x $78 x 250 = ${0.30 * per_day_dr81 * 78 * 250 / 1e6:.3f}M/yr")
    print(f"  R2 8-plant network (640,000 yd3/yr): {per_day_net:.2f} loads/day -> "
          f"${0.30 * per_day_net * 78 * 250 / 1e6:.3f}M/yr for the same 0.30 h")

    print("\n=== v2: Carbon Re '$1.50/t clinker' transfer check (R7:399 FACT[U]; E343 -4.1% fuel-cost index) ===")
    implied_fuel_t = 1.50 / 0.041
    print(f"  implied fuel cost ${implied_fuel_t:.1f}/t clinker = ${implied_fuel_t / 3.9:.2f}/GJ at 3.9 GJ/t, ${implied_fuel_t / 3.4:.2f}/GJ at 3.4 GJ/t")
    for gj in (3.3, 3.9, 4.5):
        for usd in (2.5, 3.75, 5.0):
            pass
    lo, mid_, hi = 3.3 * 2.5 * 0.041, 3.9 * 3.75 * 0.041, 4.5 * 5.0 * 0.041
    print(f"  at US inputs (3.3-4.5 GJ/t x $2.5-5.0/GJ) the same -4.1% is ${lo:.2f} / ${mid_:.2f} / ${hi:.2f} per t clinker (low/mid/high)")
    print(f"  one plant (0.945 Mt clinker): vendor $/t -> ${1.5 * 0.945:.2f}M/yr; US-transferred mid -> ${mid_ * 0.945:.2f}M/yr")

    print("\n=== v2: value density per decision (A/B medians from v1 / R2:404-446 DESIGN volumes) ===")
    dens = [
        ("dispatch: truck/plant assignment", 1.05e6, 75300),
        ("mix: mix-design target revisions", 0.84e6, 300), ("mix: (low count)", 0.84e6, 50),
        ("kiln: APC moves", 0.75e6, 4.7e5), ("kiln: raw-mix/fuel-mix targets", 0.75e6, 1e3),
        ("refractory/major outage scope", 0.76e6, 2),
        ("terminal: vessel orders", 0.79e6, 9),
        ("capital: plant capex program", 1.57e6, 1),
    ]
    for label, dv, n in dens:
        print(f"  {label:38s} dV ${dv / 1e6:.2f}M / {n:>9,.0f} decisions/yr = ${dv / n:>12,.0f} per decision")
