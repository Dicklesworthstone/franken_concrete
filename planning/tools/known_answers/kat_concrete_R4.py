"""Known-answer tests for the FrankenConcrete accounting pack (R4).
Exact rationals; money rounded half-even to the cent only at presentation.
All inputs are ILLUSTRATIVE unless the comment cites a source.
"""
from fractions import Fraction as F
from decimal import Decimal, ROUND_HALF_EVEN, getcontext

getcontext().prec = 50


def c(x):  # half-even to the cent
    d = Decimal(x.numerator) / Decimal(x.denominator)
    return d.quantize(Decimal("0.01"), rounding=ROUND_HALF_EVEN)


def r(x, q="0.0001"):
    d = Decimal(x.numerator) / Decimal(x.denominator)
    return d.quantize(Decimal(q), rounding=ROUND_HALF_EVEN)


out = []


def p(tag, *items):
    out.append(tag + ": " + "; ".join(str(i) for i in items))


# KAT-CON-01 clinker standard cost and Type IL cement roll-up
raw_meal_per_t_clk = F(160, 100)
raw_meal_cost = F(6)            # $/t raw meal (quarry + crushing + depletion)
fuel_gj = F(34, 10); fuel_price = F(35, 10)
kiln_kwh = F(45); kwh = F(8, 100)
refr = F(2)
fixed_kiln = F(36_000_000); normal_clk = F(1_200_000)
clk_var = raw_meal_per_t_clk * raw_meal_cost + fuel_gj * fuel_price + kiln_kwh * kwh + refr
clk_fix = fixed_kiln / normal_clk
clk_std = clk_var + clk_fix
p("KAT01 clinker", f"var {c(clk_var)}", f"fixed {c(clk_fix)}", f"std {c(clk_std)}")
# Type IL: 83% clinker, 12% limestone, 5% gypsum; grinding 38 kWh/t; grinding fixed 8.00/t
il = F(83, 100) * clk_std + F(12, 100) * F(6) + F(5, 100) * F(25) + F(38) * kwh + F(8)
t1 = F(95, 100) * clk_std + F(5, 100) * F(25) + F(42) * kwh + F(8)  # Type I/II: 95% clinker
p("KAT01 cement", f"Type IL {c(il)}/t", f"Type I/II {c(t1)}/t", f"IL saving {c(t1-il)}/t")

# KAT-CON-02 abnormal idle capacity (ASC 330-10-30-3..7) and interim deferral (ASC 270-10-45-6)
fo_month = F(3_000_000); normal_m = F(100_000); actual_m = F(55_000)
rate = fo_month / normal_m
absorbed = rate * actual_m; expensed = fo_month - absorbed
p("KAT02 abnormal", f"rate {c(rate)}/t", f"absorbed {c(absorbed)}", f"expensed {c(expensed)}")
# planned 30-day outage inside an annual normal capacity of 1,200,000 t over 330 operating days
annual_fo = F(36_000_000); annual_norm = F(1_200_000)
rate_y = annual_fo / annual_norm
outage_month_prod = F(0); outage_month_fo = F(3_000_000)
p("KAT02 planned", f"annual rate {c(rate_y)}/t", f"outage-month unabsorbed {c(outage_month_fo - rate_y*outage_month_prod)} deferred at interim if absorbed by year end; year-end residual 0 if annual output = normal")

# KAT-CON-03 silo and clinker-pile survey true-up
book_cem = F(18_400); vol_m3 = F(13_000); dens = F(138, 100)
survey = vol_m3 * dens
var_t = survey - book_cem
unit_cost_il = il
p("KAT03 silo", f"survey {r(survey,'0.01')} t", f"variance {r(var_t,'0.01')} t", f"$ {c(var_t*unit_cost_il)}",
  f"band +/-3% density [{r(survey*F(97,100),'0.01')}, {r(survey*F(103,100),'0.01')}]")
clk_book = F(62_000); clk_vol = F(41_500); clk_d = F(155, 100)
clk_survey = clk_vol * clk_d
p("KAT03 clinker pile", f"survey {r(clk_survey,'0.01')} t", f"variance {r(clk_survey-clk_book,'0.01')} t", f"$ {c((clk_survey-clk_book)*clk_std)}")

# KAT-CON-04 terminal import inventory: landed cost and LCNRV (DR:79 inputs + policy split)
fob = F(82); ocean = F(28); port_handling = F(10); storage_fin = F(12); inland = F(24)
landed = fob + ocean + port_handling  # inventoriable under the default policy
qty = F(40_000)
for price in (F(170), F(140)):
    nrv = price - inland - F(2)
    wd = max(F(0), landed - nrv) * qty
    p("KAT04 NRV", f"price {price}", f"landed {c(landed)}", f"NRV {c(nrv)}", f"write-down {c(wd)}")
p("KAT04 policy", f"if storage+financing were inventoried, landed {c(landed+storage_fin)}; write-down at $140 {c(max(F(0), landed+storage_fin-(F(140)-inland-2))*qty)}")

# KAT-CON-05 LIFO vs FIFO, tax cash
open_q, open_c = F(10_000), F(50)
buy_q, buy_c = F(20_000), F(60)
sold = F(22_000)
fifo_cogs = open_q * open_c + (sold - open_q) * buy_c
lifo_cogs = buy_q * buy_c + (sold - buy_q) * open_c
reserve = lifo_cogs - fifo_cogs
p("KAT05 LIFO", f"FIFO COGS {c(fifo_cogs)}", f"LIFO COGS {c(lifo_cogs)}", f"reserve {c(reserve)}",
  f"tax cash deferred at 21% {c(reserve*F(21,100))}", f"pre-tax operating cash identical {c(open_q*0 + buy_q*buy_c)} paid either way")

# KAT-CON-06 refractory relining: expense vs built-in overhaul / deferral (US GAAP) vs IAS 16 component
reline = F(4_800_000); cycle_m = 24
years = 4
direct = [reline if y in (1, 3) else F(0) for y in range(1, years + 1)]
deferral = [reline * 12 / cycle_m for _ in range(years)]
p("KAT06 reline", "direct expense by year " + ",".join(str(c(x)) for x in direct),
  "deferral/built-in/IAS16 by year " + ",".join(str(c(x)) for x in deferral),
  f"4-yr totals {c(sum(direct))} vs {c(sum(deferral))}",
  f"EBITDA uplift in outage year under capitalization {c(reline)}")

# KAT-CON-07 quarry depletion units of production, cost flows into raw meal
basis = F(45_000_000); pp = F(150_000_000)
rate_d = basis / pp
extract_h1 = F(1_200_000)
dep_h1 = rate_d * extract_h1
rev_pp = pp - extract_h1 + F(30_000_000)  # mid-year reserve addition
rate2 = (basis - dep_h1) / rev_pp
extract_h2 = F(1_200_000)
dep_h2 = rate2 * extract_h2
p("KAT07 depletion", f"rate {r(rate_d,'0.0001')}/t", f"H1 {c(dep_h1)}", f"H2 rate {r(rate2,'0.000001')}", f"H2 {c(dep_h2)}", f"year {c(dep_h1+dep_h2)}",
  f"per t clinker at 1.60 raw meal/t and 0.92 t limestone/t raw meal {c(rate_d*F(160,100)*F(92,100))}")

# KAT-CON-08 ARO (ASC 410-20) and CKD remediation (ASC 410-30/450-20)
fv = F(12_000_000); n = 30; i = F(65, 1000)
pv = fv / (1 + i) ** n
acc1 = pv * i
carry5 = pv * (1 + i) ** 5
p("KAT08 ARO", f"PV {c(pv)}", f"yr1 accretion {c(acc1)}", f"carrying yr5 {c(carry5)}", f"asset dep/yr {c(pv/n)}", f"reaches {c(pv*(1+i)**n)} at yr30")
p("KAT08 CKD", "range 2,000,000-5,000,000, no best estimate -> accrue minimum 2,000,000 undiscounted (ASC 450-20-30-1); disclose reasonably possible additional 3,000,000")

# KAT-CON-09 CARB allowances under ASU 2026-02 (Topic 818) vs IFRS net-liability practice (Cemex)
bench = F(742, 1000)   # allowances per short ton (17 CCR 95891, pre-2026 unit)
prod_st = F(1_200_000)  # short tons of adjusted clinker + mineral additives
af = F(1)               # assistance factor 100% (17 CCR 95870 Table 8-1)
caf = F(790, 1000)      # cap adjustment factor (illustrative for one year)
free = bench * prod_st * af * caf
emis = F(1_000_000)
shortfall = emis - free
bought_q = F(200_000); bought_px = F(30)
unfunded = shortfall - bought_q
fv_year_end = F(32)
# ASU 2026-02: free at transaction cost (0); obligation funded portion at carrying amount of credits held, unfunded at FV
obligation = F(0) * free + bought_q * bought_px + unfunded * fv_year_end
p("KAT09 CARB", f"free allocation {r(free,'0.01')} allowances", f"shortfall {r(shortfall,'0.01')}",
  f"unfunded {r(unfunded,'0.01')}", f"Topic 818 compliance expense {c(obligation)}",
  f"cash already paid {c(bought_q*bought_px)}", f"cash still to pay at FV {c(unfunded*fv_year_end)}")
# If emissions were 650,000: surplus of free allowances -> no obligation; surplus held at 0 cost; sale proceeds are gain
emis2 = F(650_000)
p("KAT09 CARB surplus", f"surplus {r(free-emis2,'0.01')} allowances at carrying 0; sale at 30 -> gain {c((free-emis2)*30)}")

# KAT-CON-10 Canada OBPS (federal): grey cement standard 0.733 t/t (SOR/2019-266 Sch.1 item 7(b)); 2026 price $110
out_cem = F(900_000); em = F(700_000); std = F(733, 1000); px = F(110)
limit = out_cem * std
excess = em - limit
p("KAT10 OBPS", f"limit {r(limit,'0.01')} t", f"excess {r(excess,'0.01')} t", f"compliance cost at $110 {c(excess*px)} CAD",
  f"same excess at Alberta TIER $95 {c(excess*95)} CAD")
# tightened standard example: 1%/yr tightening applied to the standard as a policy input (formula FACT[U])
std_t = std * (1 - F(1, 100) * 3)
p("KAT10 tightened", f"std after 3 yrs of 1% {r(std_t,'0.000001')}", f"excess {r(em-out_cem*std_t,'0.01')} t", f"cost {c((em-out_cem*std_t)*px)} CAD")

# KAT-CON-11 45Q: $85/t geologic storage (PWA); elective pay vs transfer at $0.93
cap_t = F(500_000)
credit = cap_t * 85
p("KAT11 45Q", f"credit {c(credit)}", f"transfer proceeds at 0.93 {c(credit*F(93,100))}", f"discount {c(credit*F(7,100))}")

# KAT-CON-12 DOE grant under ASU 2025-10: deferred income vs cost accumulation
asset = F(150_000_000); grant = F(60_000_000); life = 25
dep_gross = asset / life; grant_inc = grant / life; dep_net = (asset - grant) / life
p("KAT12 grant", f"deferred-income: dep {c(dep_gross)} grant income {c(grant_inc)} net {c(dep_gross-grant_inc)}",
  f"cost-accumulation: dep {c(dep_net)}", f"EBITDA difference if grant income is operating {c(grant_inc)}/yr")

# KAT-CON-13 ready-mix load contribution (DR:111) and ticket fees (ASC 606 variable consideration)
price = F(185); mat = F(112); yd = F(85, 10); th = F(78); cyc = F(165, 100)
contrib = yd * (price - mat) - th * cyc
p("KAT13 load", f"contribution/load {c(contrib)}", f"per yd3 {c(contrib/yd)}", f"per truck-hour {c(contrib/cyc)}")
# a short load with fees
q = F(4); minimum = F(6)
base = q * price
short_fee = (minimum - q) * F(40)
wait_fee = F(45, 60) * F(100)
fuel = F(12); env = F(6)
billed = base + short_fee + wait_fee + fuel + env
waive_rate = F(40, 100)  # 40% of waiting-time fees historically waived -> implicit price concession
rev = base + short_fee + wait_fee * (1 - waive_rate) + fuel + env
p("KAT13 ticket", f"billed {c(billed)}", f"revenue with implicit concession {c(rev)}", f"price concession {c(billed-rev)}",
  f"if misclassified as bad debt revenue {c(billed)} and credit loss {c(billed-rev)}")

# KAT-CON-14 tiered retrospective volume rebate (expected value vs most likely)
q1_t = F(20_000); px_c = F(150)
gross = q1_t * px_c
probs = {F(0): F(2, 10), F(2, 100): F(5, 10), F(35, 1000): F(3, 10)}
ev = sum(k * v for k, v in probs.items())
ml = F(2, 100)
p("KAT14 rebate", f"EV rate {r(ev,'0.0001')}", f"Q1 revenue EV {c(gross*(1-ev))}", f"Q1 revenue most-likely {c(gross*(1-ml))}",
  f"liability EV {c(gross*ev)}", f"most-likely {c(gross*ml)}")
# Q3: cumulative 70,000 t, forecast now 90,000 -> 3.5% tier with certainty
cum = F(70_000)
cum_gross = cum * px_c
prior_liab_ml = cum_gross * ml
new_liab = cum_gross * F(35, 1000)
p("KAT14 catch-up", f"cumulative liability at 3.5% {c(new_liab)}", f"catch-up vs 2% {c(new_liab-prior_liab_ml)} (revenue reduction, Adjusting)")

# KAT-CON-15 bulk cement freight gross vs net and ASP bases
t = F(10_000); fob_px = F(150); frt_bill = F(22); frt_cost = F(20)
gross_rev = t * (fob_px + frt_bill)
net_rev = t * fob_px + t * (frt_bill - frt_cost)
p("KAT15 freight", f"principal revenue {c(gross_rev)} freight cost {c(t*frt_cost)}", f"agent revenue {c(net_rev)}",
  f"ASP gross {c(gross_rev/t)}", f"ASP net of billed freight {c((gross_rev - t*frt_bill)/t)}", f"ASP net of freight cost {c((gross_rev - t*frt_cost)/t)}")
# delivered price with freight not separately billed
deliv = F(172)
p("KAT15 delivered", f"revenue {c(t*deliv)}", f"net-of-billed-freight ASP undefined (nothing billed separately)", f"freight-cost-adjusted ASP {c(deliv-frt_cost)}")

# KAT-CON-16 transfer-price invariance: cement plant -> own ready-mix (same legal entity group)
cem_t = F(10_000); cem_cost = F(il)
rmx_use = F(9_000); rmx_end = F(1_000)
results = {}
for tp in (F(120), F(155), F(190)):
    seg_cem_rev = cem_t * tp
    seg_cem_cogs = cem_t * cem_cost
    rmx_cogs_cement = rmx_use * tp
    rmx_inventory = rmx_end * tp
    # eliminations: intersegment revenue vs COGS; unrealized profit in RMX inventory
    upi = rmx_end * (tp - cem_cost)
    cons_cogs = seg_cem_cogs + rmx_cogs_cement - seg_cem_rev + upi  # = rmx_use*cost
    cons_inv = rmx_inventory - upi
    results[tp] = (cons_cogs, cons_inv, seg_cem_rev - seg_cem_cogs)
    p("KAT16 TP", f"tp {tp}", f"cement segment margin {c(seg_cem_rev-seg_cem_cogs)}", f"UPI {c(upi)}", f"consolidated COGS {c(cons_cogs)}", f"consolidated inventory {c(cons_inv)}")
vals = {(a, b) for a, b, _ in results.values()}
p("KAT16 invariance", f"distinct consolidated (COGS, inventory) pairs across transfer prices: {len(vals)}", f"expected COGS {c(rmx_use*cem_cost)}")

# KAT-CON-17 aggregates -> ready-mix cross-project interface (FAG seller, FCONC buyer, different legal entities)
agg_t = F(30_000); agg_cost = F(13); agg_tp = F(20); agg_use = F(27_000)
upi_agg = (agg_t - agg_use) * (agg_tp - agg_cost)
p("KAT17 agg->rmx", f"FAG intercompany revenue {c(agg_t*agg_tp)}", f"FCONC aggregate COGS {c(agg_use*agg_tp)}", f"UPI in FCONC bins {c(upi_agg)}",
  f"group COGS {c(agg_use*agg_cost)}")

# KAT-CON-18 precast over time (cost-to-cost input method), retainage, change order
contract = F(4_000_000); est_cost = F(3_000_000)
cost_to_date = F(1_200_000)
pct = cost_to_date / est_cost
rev_td = contract * pct
billed_td = F(1_500_000); retain = F(10, 100)
p("KAT18 precast", f"pct {r(pct,'0.0001')}", f"revenue {c(rev_td)}", f"billed {c(billed_td)}", f"contract asset (revenue in excess of billings) {c(rev_td-billed_td)}",
  f"retainage receivable {c(billed_td*retain)}", f"cash received {c(billed_td*(1-retain))}")
co = F(400_000); co_cost = F(250_000)
pct2 = cost_to_date / (est_cost + co_cost)
rev2 = (contract + co) * pct2
p("KAT18 change order", f"new pct {r(pct2,'0.0001')}", f"cumulative revenue {c(rev2)}", f"catch-up {c(rev2-rev_td)}")
# output method (units delivered): 120 of 300 double-tees delivered
p("KAT18 output", f"units-delivered revenue {c(contract*F(120,300))}")
# erection as a separate PO? standalone selling prices: product 3,400,000 erection 900,000 -> allocate 4,000,000
ssp_p, ssp_e = F(3_400_000), F(900_000)
alloc_p = contract * ssp_p / (ssp_p + ssp_e)
p("KAT18 erection SSP", f"product {c(alloc_p)}", f"erection {c(contract-alloc_p)}")

# KAT-CON-19 CECL for contractor receivables (aging/loss-rate matrix) and lien-secured exposure
buckets = [(F(6_000_000), F(5, 1000)), (F(2_500_000), F(2, 100)), (F(900_000), F(8, 100)), (F(400_000), F(35, 100))]
allow = sum(b * rr for b, rr in buckets)
p("KAT19 CECL", f"pooled allowance {c(allow)}", f"on {c(sum(b for b,_ in buckets))}")
# lien status changes LGD for the same aging: two contractors, each 400,000 past 90 days, PD 60%
pd = F(60, 100); bal = F(400_000)
el_unsecured = pd * bal * 1
el_lien = pd * bal * F(20, 100)  # perfected mechanics' lien / bond claim: LGD 20%
p("KAT19 lien", f"EL lien missed {c(el_unsecured)}", f"EL lien perfected {c(el_lien)}", f"value of the lien-deadline control {c(el_unsecured-el_lien)}")

# KAT-CON-20 mixer-truck lease (ASC 842 finance lease) vs purchase
pmt = F(4_200); n_m = 60; ir = F(6, 100) / 12
pv_l = pmt * (1 - (1 + ir) ** -n_m) / ir
int1 = pv_l * ir
p("KAT20 lease", f"liability at commencement {c(pv_l)}", f"month-1 interest {c(int1)}", f"month-1 ROU amortization {c(pv_l/n_m)}", f"total cost month 1 {c(int1+pv_l/n_m)} vs payment {c(pmt)}")

# KAT-CON-21 fleet cost: $/truck-hour and drum hours
fleet_cost = F(1_950_000)  # monthly owned-fleet cost (drivers, fuel, R&M, depreciation, insurance)
paid_hours = F(26_000); drum_hours = F(19_500)
p("KAT21 fleet", f"$/paid truck-hour {c(fleet_cost/paid_hours)}", f"$/drum-hour {c(fleet_cost/drum_hours)}", f"utilization {r(drum_hours/paid_hours,'0.0001')}")

# KAT-CON-22 §613 percentage depletion for an integrated cement producer (proportionate-profits shape)
# gross income from mining = representative field price of kiln feed if one exists, else proportionate profits
cement_sales = F(255_000_000)  # 1.5 Mt at $170
total_costs = F(190_000_000)
mining_costs = F(28_500_000)
gim = cement_sales * mining_costs / total_costs  # proportionate profits method shape
royalties = F(1_000_000)
gi = gim - royalties
ti_prop = gi - mining_costs * F(1)  # simplified: taxable income from property = GI - mining costs attributable
pct14 = gi * F(14, 100)
cap = ti_prop * F(1, 2)
allowed = min(pct14, cap)
cost_dep = F(720_000) + F(0)
p("KAT22 613", f"GIM (proportionate profits) {c(gim)}", f"GI from property {c(gi)}", f"14% {c(pct14)}", f"50% cap {c(cap)}", f"allowed {c(max(allowed, cost_dep))}",
  f"vs aggregate use at 5% {c(gi*F(5,100))}")

# KAT-CON-23 PPA (ASC 805): reserves, permits, customer relationships, DTL, goodwill
consid = F(900_000_000)
fvs = {"reserves": F(260), "plant": F(420), "permits": F(60), "customers": F(90), "wc": F(40), "aro": F(-25)}
tax_basis = {"reserves": F(30), "plant": F(180), "permits": F(0), "customers": F(0), "wc": F(40), "aro": F(0)}
mm = F(1_000_000)
net_fv = sum(fvs.values()) * mm
dtl = sum((fvs[k] - tax_basis[k]) for k in fvs) * mm * F(25, 100)
gw = consid - (net_fv - dtl)
p("KAT23 PPA", f"net FV {c(net_fv)}", f"DTL {c(dtl)}", f"goodwill {c(gw)}", f"goodwill if asset deal (step-up) {c(consid-net_fv)}")

# KAT-CON-24 clinker factor and GHGRP-style process CO2 (sustainability, never in financial statements)
cem_prod = F(1_000_000); clinker_used = F(830_000)
cf = clinker_used / cem_prod
ef_clk = F(525, 1000)  # t CO2 per t clinker (calcination), illustrative
p("KAT24 sustain", f"clinker factor {r(cf,'0.0001')}", f"process CO2 {r(clinker_used*ef_clk,'0.01')} t", f"per t cement {r(clinker_used*ef_clk/cem_prod,'0.0001')}")

# KAT-CON-25 Eagle Materials FY2026 published-metric consistency (10-K table)
rev_e = F(1_299_383); inter_e = F(36_011); frt_e = F(81_822); vol_e = F(7_471); opearn = F(328_306)
p("KAT25 Eagle", f"op margin/t {c(opearn/vol_e)} (reported 43.94)", f"(rev-frt)/vol {c((rev_e-frt_e)/vol_e)}", f"(rev-inter-frt)/vol {c((rev_e-inter_e-frt_e)/vol_e)} (reported 155.18)",
  f"gap {c((rev_e-inter_e-frt_e)/vol_e - F('155.18'))}")
# rounding interval for op margin: inputs in $000 and kt rounded to 0.5 unit
lo = (opearn - F(1, 2)) / (vol_e + F(1, 2)); hi = (opearn + F(1, 2)) / (vol_e - F(1, 2))
p("KAT25 interval", f"op margin/t in [{r(lo,'0.0001')}, {r(hi,'0.0001')}] contains 43.94")
lo2 = (rev_e - inter_e - frt_e - F(3, 2)) / (vol_e + F(1, 2)); hi2 = (rev_e - inter_e - frt_e + F(3, 2)) / (vol_e - F(1, 2))
p("KAT25 interval ASP", f"[{r(lo2,'0.0001')}, {r(hi2,'0.0001')}] excludes 155.18 -> state (iv) undecidable; missing fact named")

# KAT-CON-26 Amrize 9M 2026 cement price x volume vs product-line revenue
p("KAT26 Amrize", f"17.3 Mt x 171.36 = {c(F(173,10)*F('171.36'))} $M vs cement line 3,530 $M; gap {c(F(3530)-F(173,10)*F('171.36'))} $M",
  f"BM margin {r(F(1898,6789),'0.0001')}")

# KAT-CON-27 absorption exploit: overproduce clinker into inventory
sales_t = F(1_100_000); fixed = F(36_000_000); var_clk = clk_var
for prod in (F(1_100_000), F(1_300_000)):
    unit_fixed = fixed / prod
    build = prod - sales_t
    cogs = sales_t * (var_clk + unit_fixed)
    inv_fixed = build * unit_fixed
    cash_out = prod * var_clk + fixed
    p("KAT27 absorption", f"production {prod}", f"unit fixed {c(unit_fixed)}", f"COGS {c(cogs)}", f"fixed cost parked in inventory {c(inv_fixed)}", f"cash out {c(cash_out)}")

for line in out:
    print(line)
