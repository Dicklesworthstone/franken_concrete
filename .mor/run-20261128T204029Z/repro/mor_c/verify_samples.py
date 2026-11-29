"""Read-only count checks on R6 sample files (untrusted data; parsed, never executed).
Usage: python3 -I verify_samples.py <R6_samples dir>
"""
import csv, json, sys, os, collections

D = sys.argv[1]
def p(*a): print(*a)

# 1. MSHA Mines SIC 324100
f = os.path.join(D, "MSHA-MINES/msha_mines_primary_sic_cement_20261127.csv")
rows = list(csv.DictReader(open(f, newline="", encoding="utf-8", errors="replace")))
p("MSHA ids", len(rows))
st = collections.Counter(r["CURRENT_MINE_STATUS"] for r in rows)
p("MSHA status", dict(st))
act = [r for r in rows if r["CURRENT_MINE_STATUS"] == "Active"]
p("MSHA active types", dict(collections.Counter(r["CURRENT_MINE_TYPE"] for r in act)))
aii = [r for r in rows if r["CURRENT_MINE_STATUS"] in ("Active", "Temporarily Idled", "Intermittent") and r["CURRENT_MINE_TYPE"] == "Facility"]
p("MSHA active/idle/intermittent Facility", len(aii))
p("MSHA active with lat/lon", sum(1 for r in act if r["LATITUDE"] and r["LONGITUDE"]))
p("MSHA active states", len(set(r["STATE"] for r in act)), "PR in?", "PR" in set(r["STATE"] for r in act))
emp = 0
for r in act:
    try: emp += int(r["NO_EMPLOYEES"] or 0)
    except ValueError: pass
p("MSHA active NO_EMPLOYEES sum", emp)
ctl = collections.Counter(r["CURRENT_CONTROLLER_NAME"] for r in act)
p("MSHA top controllers", ctl.most_common(10))

# 2. MSHA ProdQ
f = os.path.join(D, "MSHA-PRODQ/msha_prodq_active_cement_2025_2026.psv")
rr = list(csv.DictReader(open(f, newline="", encoding="utf-8", errors="replace"), delimiter="|"))
p("ProdQ rows", len(rr), "nonzero COAL_PRODUCTION", sum(1 for r in rr if r["COAL_PRODUCTION"] not in ("0", "", "0.0")))
p("ProdQ periods", sorted(set((r["CAL_YR"], r["CAL_QTR"]) for r in rr)))

# 3. GHGRP subpart H RY2023
f = os.path.join(D, "EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json")
j = json.load(open(f, encoding="utf-8"))
fac = set(x["facility_id"] for x in j)
co2 = [x for x in j if x["ghg_name"] == "Carbon Dioxide"]
s = sum(float(x["ghg_quantity"]) for x in co2)
mx = max(co2, key=lambda x: float(x["ghg_quantity"]))
p("GHGRP H RY2023 rows", len(j), "facilities", len(fac), "CO2 sum", round(s, 1), "max", mx["facility_name"], mx["ghg_quantity"])
p("GHGRP gas names", dict(collections.Counter(x["ghg_name"] for x in j)))
f2 = os.path.join(D, "EPA-GHGRP/envirofacts_PUB_DIM_FACILITY_YEAR2024_rows0-2.json")
p("PUB_DIM_FACILITY 2024 content", repr(open(f2, encoding="utf-8").read()))

# 4. EIA-923 8A
f = os.path.join(D, "EIA-923-S8/eia923_2025_sched8A_flyash_fgdgypsum.tsv")
rr = list(csv.DictReader(open(f, newline="", encoding="utf-8", errors="replace"), delimiter="\t"))
def num(v):
    try: return float(v)
    except (ValueError, TypeError): return 0.0
fa = [r for r in rr if r["By Product Description"].lower().startswith("fly ash")]
tot = collections.defaultdict(float); sold = collections.defaultdict(float); lf = 0.0
for r in fa:
    tot[r["Plant ID"]] += num(r["Total"]); sold[r["Plant ID"]] += num(r["Sold"]); lf += num(r["Disposal Landfill"])
p("EIA fly ash plants with total>0", sum(1 for v in tot.values() if v > 0), "total kt", round(sum(tot.values()), 1))
p("EIA fly ash sold kt", round(sum(sold.values()), 1), "plants selling", sum(1 for v in sold.values() if v > 0), "landfilled kt", round(lf, 1))
g = [r for r in rr if "gypsum" in r["By Product Description"].lower()]
p("EIA FGD gypsum total kt", round(sum(num(r["Total"]) for r in g), 1), "sold", round(sum(num(r["Sold"]) for r in g), 1))
p("EIA byproduct descriptions", sorted(set(r["By Product Description"] for r in rr)))

# 5. ECHO 327310
f = os.path.join(D, "EPA-ECHO/echo_327310_full.csv")
rr = list(csv.DictReader(open(f, newline="", encoding="utf-8", errors="replace")))
p("ECHO rows", len(rr), "no GHG id", sum(1 for r in rr if not r["GHGIDs"].strip()), "with 327320 code", sum(1 for r in rr if "327320" in r["FacNAICSCodes"]))
sg = [r for r in rr if "GENEVIEVE" in r["FacName"].upper()]
p("ECHO Ste Genevieve", [(r["FacName"], r["RegistryID"], repr(r["GHGIDs"]), r["GHGFlag"]) for r in sg])
ghgids = set()
for r in rr:
    for t in r["GHGIDs"].split():
        ghgids.add(t.strip())
p("GHGRP H facilities found in ECHO GHGIDs", len(set(str(x) for x in fac) & ghgids), "of", len(fac))

# 6. NEI
f = os.path.join(D, "EPA-NEI/nei2023_facility_naics327310_NOX_SO2_Hg.csv")
rr = list(csv.DictReader(open(f, newline="", encoding="utf-8", errors="replace")))
p("NEI header", list(rr[0].keys())[:22])
eiscol = [k for k in rr[0].keys() if "eis" in k.lower() and "facility" in k.lower()]
polcol = [k for k in rr[0].keys() if "pollutant code" in k.lower() or k.lower() == "pollutant code"]
p("NEI eis cols", eiscol, "pol cols", polcol)

# 7. QCEW
for code in ("327310", "327320"):
    f = os.path.join(D, f"BLS-QCEW/qcew_2026q1_industry_{code}.csv")
    rr = list(csv.DictReader(open(f, newline="", encoding="utf-8", errors="replace")))
    us = [r for r in rr if r["area_fips"] == "US000" and r["own_code"] == "5"]
    for r in us:
        p("QCEW", code, "US private estabs", r["qtrly_estabs"], "m3 emp", r["month3_emplvl"], "avg wk wage", r["avg_wkly_wage"])
    cty = [r for r in rr if r["own_code"] == "5" and r["agglvl_code"] == "78"]
    p("QCEW", code, "private county rows", len(cty), "suppressed N", sum(1 for r in cty if r["disclosure_code"] == "N"))

# 8. CBP state
f = os.path.join(D, "CEN-CBP/cbp23st_naics3273_allLFO.csv")
rr = list(csv.DictReader(open(f, newline="", encoding="utf-8", errors="replace")))
est = collections.defaultdict(int)
for r in rr:
    if r["lfo"] == "-":
        est[r["naics"]] += int(r["est"])
p("CBP 2023 est by naics (sum of states, lfo all)", dict(est))

# 9. BLS PPI
f = os.path.join(D, "BLS-PPI/bls_ppi_v1_2025_2026.json")
j = json.load(open(f, encoding="utf-8"))
for s_ in j["Results"]["series"]:
    sid = s_["seriesID"]
    d = {(x["year"], x["period"]): x["value"] for x in s_["data"]}
    a = d.get(("2026", "M10")); b = d.get(("2025", "M10"))
    if a and b:
        p("PPI", sid, "Oct26", a, "Oct25", b, "y/y %", round((float(a) / float(b) - 1) * 100, 2))
p("PPI messages", j.get("message"))

# 10. StatCan
f = os.path.join(D, "STATCAN-CEMENT/statcan_23100216_cement_tonnes_latest24.json")
j = json.load(open(f, encoding="utf-8"))
for blk in j:
    o = blk["object"]
    pts = o["vectorDataPoint"]
    last = pts[-1]
    p("StatCan vector", o["vectorId"], o.get("coordinate"), last["refPer"], last["value"], last.get("releaseTime"))
f = os.path.join(D, "STATCAN-CEMENT/statcan_16100042_metadata.json")
j = json.load(open(f, encoding="utf-8"))
o = j[0]["object"]
p("StatCan 16-10-0042", o["cubeStartDate"], o["cubeEndDate"], o["archiveStatusEn"], o["releaseTime"])

# 11. ECCC GHGRP
f = os.path.join(D, "ECCC-GHGRP/eccc_ghgrp_facility_naics327310_2004_2024.csv")
raw = open(f, newline="", encoding="utf-8-sig", errors="replace")
rr = list(csv.DictReader(raw))
p("ECCC header", list(rr[0].keys())[:40])

# 12. OSHA ITA
for code in ("327310", "327320"):
    f = os.path.join(D, f"OSHA-ITA/ita_300a_cy2024_naics{code}.csv")
    rr = list(csv.DictReader(open(f, newline="", encoding="utf-8", errors="replace")))
    p("OSHA ITA", code, "rows", len(rr), "cols", list(rr[0].keys())[:12])
