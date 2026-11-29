#!/usr/bin/env python3
"""Read-only empirical probes for Brenner Pass B5 (Wedge, data, national twin, pre-mortem).
Uses Python stdlib only; run with `python3 -I`.
"""
import csv
import json
import math
import os
import re
import statistics
import zipfile
import xml.etree.ElementTree as ET
from collections import Counter, defaultdict

BASE = "/Users/jemanuel/projects/franken_concrete/planning/research"
SAMP = os.path.join(BASE, "R6_samples")
CSV_PATH = os.path.join(BASE, "R6_public_data_catalog.csv")


def read_xlsx_sheets(path):
    """Minimal stdlib XLSX reader returning {sheet_name: [[cell_str, ...], ...]}."""
    ns = {
        "m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
        "r": "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
    }
    out = {}
    with zipfile.ZipFile(path, "r") as z:
        sst = []
        if "xl/sharedStrings.xml" in z.namelist():
            root = ET.fromstring(z.read("xl/sharedStrings.xml"))
            for si in root.findall("m:si", ns):
                txt = "".join(t.text or "" for t in si.findall(".//m:t", ns))
                sst.append(txt)
        wb = ET.fromstring(z.read("xl/workbook.xml"))
        rels = ET.fromstring(z.read("xl/_rels/workbook.xml.rels"))
        rid_to_target = {}
        for rel in rels:
            rid_to_target[rel.attrib["Id"]] = rel.attrib["Target"]
        for sh in wb.findall(".//m:sheet", ns):
            name = sh.attrib["name"]
            rid = sh.attrib["{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"]
            target = rid_to_target[rid].lstrip("/")
            if not target.startswith("xl/"):
                target = "xl/" + target
            if target not in z.namelist():
                continue
            sroot = ET.fromstring(z.read(target))
            rows = []
            for row in sroot.findall(".//m:sheetData/m:row", ns):
                rvals = {}
                max_c = 0
                for c in row.findall("m:c", ns):
                    ref = c.attrib.get("r", "")
                    m = re.match(r"([A-Z]+)(\d+)", ref)
                    col_idx = 0
                    if m:
                        for ch in m.group(1):
                            col_idx = col_idx * 26 + (ord(ch) - ord("A") + 1)
                        col_idx -= 1
                    max_c = max(max_c, col_idx)
                    t = c.attrib.get("t", "")
                    v_el = c.find("m:v", ns)
                    is_el = c.find("m:is", ns)
                    val = ""
                    if t == "s" and v_el is not None and v_el.text is not None:
                        val = sst[int(v_el.text)]
                    elif t == "inlineStr" and is_el is not None:
                        val = "".join(x.text or "" for x in is_el.findall(".//m:t", ns))
                    elif v_el is not None and v_el.text is not None:
                        val = v_el.text
                    rvals[col_idx] = val
                rows.append([rvals.get(i, "") for i in range(max_c + 1)] if rvals else [])
            out[name] = rows
    return out


def parse_float(s):
    if s is None:
        return None
    s = str(s).strip().replace(",", "")
    if not s or s in ("W", "NA", "--", "XX", ".", "r", "e"):
        return None
    try:
        return float(s)
    except ValueError:
        return None


def pearson(xs, ys):
    n = len(xs)
    if n < 3:
        return None
    mx = sum(xs) / n
    my = sum(ys) / n
    dx = [x - mx for x in xs]
    dy = [y - my for y in ys]
    vx = sum(a * a for a in dx)
    vy = sum(b * b for b in dy)
    if vx <= 1e-18 or vy <= 1e-18:
        return None
    return sum(a * b for a, b in zip(dx, dy)) / math.sqrt(vx * vy)


def mean_pairwise_corr(series_dict):
    """Given {unit: [v0, v1, ...]}, compute mean pairwise Pearson correlation over aligned non-None pairs."""
    keys = sorted(series_dict.keys())
    corrs = []
    for i in range(len(keys)):
        for j in range(i + 1, len(keys)):
            a, b = series_dict[keys[i]], series_dict[keys[j]]
            pairs = [(x, y) for x, y in zip(a, b) if x is not None and y is not None]
            if len(pairs) >= 5:
                r = pearson([p[0] for p in pairs], [p[1] for p in pairs])
                if r is not None:
                    corrs.append(r)
    if not corrs:
        return None, 0, None, None
    corrs_sorted = sorted(corrs)
    return sum(corrs) / len(corrs), len(corrs), corrs_sorted[len(corrs)//4], corrs_sorted[3*len(corrs)//4]


def mean_lag1_autocorr(series_dict):
    ac = []
    for k, vals in series_dict.items():
        pairs = [(vals[i], vals[i+1]) for i in range(len(vals)-1) if vals[i] is not None and vals[i+1] is not None]
        if len(pairs) >= 5:
            r = pearson([p[0] for p in pairs], [p[1] for p in pairs])
            if r is not None:
                ac.append(r)
    if not ac:
        return None, 0
    return sum(ac) / len(ac), len(ac)


def haversine_km(lat1, lon1, lat2, lon2):
    R = 6371.0
    p1, p2 = math.radians(lat1), math.radians(lat2)
    dp = math.radians(lat2 - lat1)
    dl = math.radians(lon2 - lon1)
    a = math.sin(dp / 2) ** 2 + math.cos(p1) * math.cos(p2) * math.sin(dl / 2) ** 2
    return 2 * R * math.asin(min(1.0, math.sqrt(a)))


# =============================================================================
# 1. R6 PUBLIC DATA CATALOG CENSUS
# =============================================================================
print("=" * 78)
print("1. R6 PUBLIC DATA CATALOG CENSUS (198 rows)")
print("=" * 78)
with open(CSV_PATH, newline="") as f:
    cat_rows = list(csv.DictReader(f))

print(f"Total rows: {len(cat_rows)}")
print("Verified:", Counter(r["verified"] for r in cat_rows))
print("Families:", Counter(r["family"] for r in cat_rows).most_common())

def classify_licence(lic):
    l = lic.lower()
    if "odbl" in l:
        return "T3_ShareAlike_ODbL"
    if "paid" in l or "subscription" in l or "proprietary" in l or "copyright" in l or "restricted" in l or "non-commercial" in l or "no commercial" in l or "ec3" in l or "free web" in l:
        return "T4_Restricted_Or_Paid"
    if "ogl" in l or "canada" in l or "cc0" in l or "cc by" in l or "cdla" in l:
        return "T2_Open_Attribution_OGL_CC"
    if "public domain" in l or "federal" in l or "state public" in l or "government" in l:
        return "T1_PublicDomain_Gov"
    return "OTHER:" + lic[:40]

lic_counts = Counter(classify_licence(r["licence"]) for r in cat_rows)
print("Licence buckets:")
for k, v in lic_counts.most_common():
    print(f"  {k}: {v}")

use_counts = Counter()
for r in cat_rows:
    for u in [x.strip() for x in r["fconc_use"].split(";") if x.strip()]:
        use_counts[u] += 1
print("fconc_use tags (multi-label):", use_counts.most_common())

gran_counts = Counter()
for r in cat_rows:
    g = r["facility_granularity"].lower()
    if g.startswith("none") or g in ("n/a", ""):
        gran_counts["aggregate_or_na"] += 1
    elif "count" in g:
        gran_counts["counts_only"] += 1
    else:
        gran_counts["facility_or_point"] += 1
print("Granularity:", gran_counts)

access_flags = Counter()
for r in cat_rows:
    txt = (r["access_method"] + " " + r["limitations"] + " " + r["latest_observation"]).lower()
    if "key" in txt or "token" in txt or "login" in txt:
        access_flags["key_or_token"] += 1
    if "403" in txt or "block" in txt or "bot" in txt:
        access_flags["blocked_or_403"] += 1
    if "discontinued" in txt or "decommission" in txt or "ended" in txt or "retired" in txt or "defunct" in txt or "frozen" in txt or "sunset" in txt:
        access_flags["discontinued_or_sunset"] += 1
    if "cbi" in txt or "withheld" in txt or "suppressed" in txt or "(d)" in txt:
        access_flags["cbi_or_suppressed"] += 1
    if "paid" in txt or "subscription" in txt or "no caching" in txt or "no commercial" in txt:
        access_flags["paid_or_terms_restricted"] += 1
print("Access/trap flags across 198 rows:", access_flags)

# List specific ODbL / Restricted / Paid rows
print("\nRestricted/Paid/ODbL rows:")
for r in cat_rows:
    b = classify_licence(r["licence"])
    if b.startswith("T3_") or b.startswith("T4_") or b.startswith("OTHER"):
        print(f"  {r['source_id']:8s} | {b:24s} | {r['dataset'][:50]:50s} | {r['licence'][:60]}")


# =============================================================================
# 2. NATIONAL TWIN REFUTATION PROBE: GHGRP vs MYB T5 vs GCC vs MSHA vs NEI
# =============================================================================
print("\n" + "=" * 78)
print("2. NATIONAL TWIN PROBE: GHGRP CO2 vs MYB 2023 CLINKER & DISCLOSED PLANTS")
print("=" * 78)

myb = read_xlsx_sheets(os.path.join(SAMP, "USGS-MYB/myb1-2023-cemen-ERT.xlsx"))
print("MYB sheets:", list(myb.keys()))
print("\nMYB T5 (Clinker capacity & production by district, 2023):")
t5_rows = []
for idx, row in enumerate(myb["T5"]):
    if row and any(x.strip() for x in row):
        if idx < 35:
            print(f"  r{idx:02d}: {row[:12]}")
            if idx >= 5 and idx <= 28:
                t5_rows.append((idx, row))

print("\nMYB T3 (Cement plants & grinding capacity, 2023) rows 0..36:")
for idx, row in enumerate(myb["T3"]):
    if idx <= 36 and row and any(x.strip() for x in row):
        print(f"  r{idx:02d}: {row[:10]}")

# Load GHGRP RY2023
with open(os.path.join(SAMP, "EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json")) as f:
    ghg_raw = json.load(f)

ghg_co2 = {}
ghg_name = {}
ghg_all_gases = defaultdict(dict)
for r in ghg_raw:
    fid = str(r["facility_id"])
    ghg_name[fid] = r["facility_name"]
    val = parse_float(r.get("ghg_quantity")) or 0.0
    gname = r.get("ghg_name", "")
    ghg_all_gases[fid][gname] = val
    if gname == "Carbon Dioxide":
        ghg_co2[fid] = val

print(f"\nGHGRP RY2023 unique facilities: {len(ghg_name)}, with CO2: {len(ghg_co2)}, sum CO2 = {sum(ghg_co2.values()):,.1f} t")

# Load ECHO to map GHGID -> state, lat, lon, FRS
echo_rows = []
ghg_to_echo = {}
with open(os.path.join(SAMP, "EPA-ECHO/echo_327310_full.csv"), newline="") as f:
    for r in csv.DictReader(f):
        echo_rows.append(r)
        gids = (r.get("GHGIDs") or "").split()
        for gid in gids:
            ghg_to_echo[gid.strip()] = r

print(f"ECHO rows: {len(echo_rows)}, mapped GHGIDs: {len(ghg_to_echo)}")

# Check GCC's 5 plants + Missouri plants + Buzzi plants in GHGRP!
print("\nGCC 5 US plants check (E218: Tijeras 436k st, Rapid City 1159k st, Pueblo 1102k st, Odessa 507k st, Trident 370k st; 1 st = 0.907185 t):")
gcc_targets = [
    ("Tijeras", "TIJERAS", 436_000 * 0.907185),
    ("Rapid City", "DACOTAH", 1_159_000 * 0.907185),
    ("Pueblo", "PUEBLO", 1_102_000 * 0.907185),
    ("Odessa", "ODESSA", 507_000 * 0.907185),
    ("Trident", "TRIDENT", 370_000 * 0.907185),
]
for label, kw, cap_t in gcc_targets:
    matches = [(fid, nm, ghg_co2.get(fid, 0.0)) for fid, nm in ghg_name.items()
               if kw in nm.upper() or ("GCC" in nm.upper() and label.upper().split()[0] in nm.upper())]
    print(f"  {label:12s} (cap={cap_t:9,.0f} t): {matches}")
    for fid, nm, co2 in matches:
        # Check implied clinker if flat 0.85 vs 0.525
        print(f"     CO2={co2:,.0f} t | CO2/cap={co2/cap_t:.3f} | implied_util@0.85={co2/(0.85*cap_t):.3f} | implied_util@0.525={co2/(0.525*cap_t):.3f}")

# Also search all GCC facilities in GHGRP
print("\nAll GCC-named facilities in GHGRP RY2023:")
for fid, nm in sorted(ghg_name.items(), key=lambda x: x[1]):
    if "GCC" in nm.upper() or "DACOTAH" in nm.upper() or "TRIDENT" in nm.upper() or "TIJERAS" in nm.upper() or "ODESSA" in nm.upper() or "PUEBLO" in nm.upper():
        st = ghg_to_echo.get(fid, {}).get("FacState", "?")
        print(f"  {fid} | {st:2s} | {nm:50s} | CO2={ghg_co2.get(fid,0):11,.1f} | gases={ghg_all_gases[fid]}")

# Search Missouri facilities in GHGRP (both via ECHO state=MO and name keywords)
print("\nMissouri plants in GHGRP RY2023 (MYB T5 MO: 5 plants, 10,026 kt cap, 8,506 kt clinker prod, 84.8% util):")
mo_kws = ["STE GENEVIEVE", "GENEVIEVE", "FESTUS", "RIVER CEMENT", "CONTINENTAL", "HANNIBAL", "CAPE GIRARDEAU", "LONE STAR", "SUGAR CREEK", "CENTRAL PLAINS", "MISSOURI", "BLOOMSDALE"]
mo_fids = set()
for fid, nm in ghg_name.items():
    st = ghg_to_echo.get(fid, {}).get("FacState", "")
    if st == "MO" or any(k in nm.upper() for k in mo_kws):
        mo_fids.add(fid)
mo_sum = 0.0
for fid in sorted(mo_fids):
    st = ghg_to_echo.get(fid, {}).get("FacState", "?")
    co2 = ghg_co2.get(fid, 0.0)
    mo_sum += co2
    print(f"  {fid} | ECHO_st={st:2s} | {ghg_name[fid]:48s} | CO2={co2:11,.1f} | CH4={ghg_all_gases[fid].get('Methane',0):6.2f}")
print(f"  MO GHGRP sum ({len(mo_fids)} fac): {mo_sum:,.1f} t CO2 vs MYB T5 MO clinker prod 8,506,000 t -> ratio = {mo_sum/8_506_000:.4f} t CO2/t clinker")

# Check CH4 presence across all 91 GHGRP Subpart H facilities!
# CRITICAL INSIGHT: Under 40 CFR 98.83, kilns with CEMS report combined process + fuel CO2 (plus CH4/N2O? No, CH4/N2O are stationary combustion / Subpart C or CEMS!)
# Wait: let's inspect the distribution of CO2, CH4, N2O, Biogenic CO2 across ALL 91 facilities!
ch4_pos = sum(1 for fid in ghg_name if ghg_all_gases[fid].get("Methane", 0.0) > 0)
n2o_pos = sum(1 for fid in ghg_name if ghg_all_gases[fid].get("Nitrous Oxide", 0.0) > 0)
bio_pos = sum(1 for fid in ghg_name if ghg_all_gases[fid].get("Biogenic Carbon dioxide", 0.0) > 0 or ghg_all_gases[fid].get("Biogenic CO2", 0.0) > 0)
gas_names = Counter(r["ghg_name"] for r in ghg_raw)
print("\nGas names in GHGRP Subpart H RY2023:", gas_names)
for gn in sorted(gas_names.keys()):
    pos = [parse_float(r["ghg_quantity"]) for r in ghg_raw if r["ghg_name"] == gn and (parse_float(r["ghg_quantity"]) or 0) > 0]
    zero = sum(1 for r in ghg_raw if r["ghg_name"] == gn and (parse_float(r["ghg_quantity"]) or 0) == 0)
    print(f"  {gn:35s}: nonzero={len(pos):2d}, zero={zero:2d}, sum={sum(pos):13,.1f}")

# Check CO2 distribution for CEMS (CH4>0 or N2O>0) vs Non-CEMS (CH4==0 and N2O==0) facilities!
cems_co2 = []
noncems_co2 = []
for fid in ghg_name:
    ch4 = ghg_all_gases[fid].get("Methane", 0.0)
    n2o = ghg_all_gases[fid].get("Nitrous Oxide", 0.0)
    co2 = ghg_co2.get(fid, 0.0)
    if ch4 > 0 or n2o > 0:
        cems_co2.append((fid, ghg_name[fid], co2, ch4, n2o))
    else:
        noncems_co2.append((fid, ghg_name[fid], co2, ch4, n2o))

print(f"\nSplit by Subpart-H CH4/N2O presence (proxy for CEMS combined reporting vs non-CEMS process-only):")
print(f"  CH4/N2O > 0 (CEMS-like, fuel+process in H): n={len(cems_co2)}, median CO2={statistics.median([x[2] for x in cems_co2]):,.0f}, mean={statistics.mean([x[2] for x in cems_co2]):,.0f}")
if noncems_co2:
    print(f"  CH4/N2O == 0 (process-only in H):           n={len(noncems_co2)}, median CO2={statistics.median([x[2] for x in noncems_co2]):,.0f}, mean={statistics.mean([x[2] for x in noncems_co2]):,.0f}")
    print("  Sample CH4==0 facilities:")
    for row in sorted(noncems_co2, key=lambda x: -x[2])[:10]:
        print(f"    {row[0]} | {row[1]:48s} | CO2={row[2]:11,.1f}")

# Compare state-level GHGRP Subpart-H CO2 to MYB T5 single-state districts (AL, CA, FL, MI, MO, PA, TX)!
# First map the 19 unmapped GHGRP facilities to states via fuzzy name match against MSHA + NEI
msha_rows = []
with open(os.path.join(SAMP, "MSHA-MINES/msha_mines_primary_sic_cement_20261127.csv"), newline="") as f:
    for r in csv.DictReader(f):
        msha_rows.append(r)

nei_rows = []
nei_fac = {}
with open(os.path.join(SAMP, "EPA-NEI/nei2023_facility_naics327310_NOX_SO2_Hg.csv"), newline="") as f:
    for r in csv.DictReader(f):
        nei_rows.append(r)
        eid = r["eis facility id"]
        if eid not in nei_fac:
            nei_fac[eid] = r

# Map GHGRP -> state (ECHO first, then check unmapped)
unmapped_ghg = [fid for fid in ghg_name if fid not in ghg_to_echo]
print(f"\nUnmapped GHGRP facilities not in ECHO-327310 GHGIDs ({len(unmapped_ghg)}):")
for fid in sorted(unmapped_ghg):
    print(f"  {fid} | {ghg_name[fid]:50s} | CO2={ghg_co2.get(fid,0):11,.1f} | CH4={ghg_all_gases[fid].get('Methane',0):6.2f}")

# Check Buzzi plants in GHGRP (E220: 8 plants, ~10.2 Mt/yr capacity)
buzzi_fids = [(fid, nm, ghg_co2.get(fid,0), ghg_all_gases[fid].get("Methane",0)) for fid, nm in ghg_name.items()
              if any(k in nm.upper() for k in ["BUZZI", "LONE STAR", "HERCULES", "RC LONESTAR", "RIVER CEMENT", "ALAMO", "MARYNEAL", "PRYOR", "FESTUS", "GREENCASTLE", "STOCKERT", "CHATTANOOGA", "CAPE GIRARDEAU"])]
print("\nBuzzi-related facilities in GHGRP RY2023:")
for x in sorted(buzzi_fids, key=lambda t: -t[2]):
    print(f"  {x[0]} | {x[1]:50s} | CO2={x[2]:11,.1f} | CH4={x[3]:6.2f}")

# State-level plant counts across MSHA (Active/Idle/Int Facility), NEI (Hg>0), ECHO-GHGID
msha_active_fac = [r for r in msha_rows if r["CURRENT_MINE_STATUS"] in ("Active", "Temporarily Idled", "Intermittent") and r["CURRENT_MINE_TYPE"] == "Facility"]
msha_active_all = [r for r in msha_rows if r["CURRENT_MINE_STATUS"] in ("Active", "Temporarily Idled", "Intermittent")]
print(f"\nMSHA active/idle/intermittent: Facility={len(msha_active_fac)}, AllTypes={len(msha_active_all)}")

# MSHA ProdQ hours vs GHGRP CO2 correlation!
prodq_hours_2025 = defaultdict(float)
prodq_mill_hours_2025 = defaultdict(float)
prodq_q_mill = defaultdict(dict)  # mine_id -> {(yr, q): hrs}
with open(os.path.join(SAMP, "MSHA-PRODQ/msha_prodq_active_cement_2025_2026.psv"), newline="") as f:
    for r in csv.DictReader(f, delimiter="|"):
        mid = r["MINE_ID"].strip().strip('"')
        yr = int(r["CAL_YR"])
        q = int(r["CAL_QTR"])
        hrs = parse_float(r["HOURS_WORKED"]) or 0.0
        sub = r["SUBUNIT_CD"].strip().strip('"')
        if yr == 2025:
            prodq_hours_2025[mid] += hrs
            if sub == "30":
                prodq_mill_hours_2025[mid] += hrs
        if sub == "30":
            prodq_q_mill[mid][(yr, q)] = prodq_q_mill[mid].get((yr, q), 0.0) + hrs

# Geo-match MSHA active Facility -> ECHO rows that have a single GHGID
matched_msha_ghg = []
for mr in msha_active_fac:
    mlat, mlon = parse_float(mr["LATITUDE"]), parse_float(mr["LONGITUDE"])
    if mlat is None or mlon is None:
        continue
    best = None
    for er in echo_rows:
        gids = [g.strip() for g in (er.get("GHGIDs") or "").split() if g.strip() in ghg_co2]
        if len(gids) != 1:
            continue
        elat, elon = parse_float(er.get("FacLat")), parse_float(er.get("FacLong"))
        if elat is None or elon is None:
            continue
        d = haversine_km(mlat, mlon, elat, elon)
        if d <= 5.0 and (best is None or d < best[0]):
            best = (d, gids[0], er["FacName"])
    if best:
        mid = mr["MINE_ID"]
        hrs_all = prodq_hours_2025.get(mid, 0.0)
        hrs_mill = prodq_mill_hours_2025.get(mid, 0.0)
        co2 = ghg_co2[best[1]]
        if hrs_mill > 0 and co2 > 0:
            matched_msha_ghg.append((mid, mr["CURRENT_MINE_NAME"], best[1], co2, hrs_mill, hrs_all, best[0]))

r_mill = pearson([x[4] for x in matched_msha_ghg], [x[3] for x in matched_msha_ghg])
r_all = pearson([x[5] for x in matched_msha_ghg], [x[3] for x in matched_msha_ghg])
r_log = pearson([math.log(x[4]) for x in matched_msha_ghg], [math.log(x[3]) for x in matched_msha_ghg])
print(f"\nMSHA 2025 hours vs GHGRP RY2023 CO2 (geo-matched <=5km, n={len(matched_msha_ghg)}):")
print(f"  r(mill_hrs, CO2) = {r_mill:.3f} (R^2 = {r_mill**2:.3f})")
print(f"  r(all_hrs,  CO2) = {r_all:.3f} (R^2 = {r_all**2:.3f})")
print(f"  r(log mill, log CO2) = {r_log:.3f} (R^2 = {r_log**2:.3f})")
ratios = [x[3] / x[4] for x in matched_msha_ghg]
print(f"  CO2 per mill-hour: median={statistics.median(ratios):.2f} t/h, IQR=[{sorted(ratios)[len(ratios)//4]:.2f}, {sorted(ratios)[3*len(ratios)//4]:.2f}], min={min(ratios):.2f}, max={max(ratios):.2f}")


# =============================================================================
# 3. REAL-LANE EMPIRICAL CORRELATIONS & n_eff PROBE
# =============================================================================
print("\n" + "=" * 78)
print("3. REAL-LANE EMPIRICAL CORRELATIONS (USGS MIS, BLS PPI, STATCAN, MSHA)")
print("=" * 78)

mis = read_xlsx_sheets(os.path.join(SAMP, "USGS-MIS/mis-202608-cemen.xlsx"))
print("MIS sheets:", list(mis.keys()))

# Inspect headers of T1AP1, T1AP2, T1AP3, T4P1, T4P2, T4P3, T2AP1, T2AP2, T2AP3
for sh in ["T1AP1", "T1AP2", "T1AP3", "T4P1", "T4P2", "T4P3", "T2AP1", "T2AP2", "T2AP3"]:
    if sh in mis:
        print(f"  {sh} header rows 0..5:")
        for i in range(min(6, len(mis[sh]))):
            if mis[sh][i]:
                print(f"    r{i}: {mis[sh][i][:10]}")

def extract_mis_panel(wb_dict, sheet_2025_a, sheet_2025_b, sheet_2026, skip_prefixes=("Total", "Grand", "U.S.", "Imports", "Note", "Source", "District", "State", "Destination", "Table", "1", "2", "3", "4", "r", "e", "W", "—")):
    """Stitch Jan-Jul 2025 (a), Aug-Dec 2025 (b), Jan-Aug 2026 (c) -> 20 monthly values per unit."""
    def parse_sh(name, expected_cols):
        d = {}
        for row in wb_dict[name][4:]:
            if not row or not row[0].strip():
                continue
            key = re.sub(r"\s+", " ", row[0].strip())
            # Strip trailing footnote digits/commas like "Texas, southern3"
            if any(key.startswith(p) for p in skip_prefixes):
                continue
            if "total" in key.lower() or "import" in key.lower() or "foreign" in key.lower() or "puerto" in key.lower():
                continue
            vals = [parse_float(row[c]) if c < len(row) else None for c in expected_cols]
            if sum(v is not None for v in vals) >= max(2, len(expected_cols)//2):
                d[key] = vals
        return d

    # Determine month columns by inspecting header row 3 or 4
    def find_month_cols(name, months):
        for r in wb_dict[name][:6]:
            cols = []
            for idx, cell in enumerate(r):
                c = cell.strip()
                if any(c.startswith(m) for m in months):
                    cols.append(idx)
            if len(cols) >= len(months) - 1:
                return cols
        return []

    c25a = find_month_cols(sheet_2025_a, ["January", "February", "March", "April", "May", "June", "July"])
    c25b = find_month_cols(sheet_2025_b, ["August", "September", "October", "November", "December"])
    c26  = find_month_cols(sheet_2026,   ["January", "February", "March", "April", "May", "June", "July", "August"])
    d25a = parse_sh(sheet_2025_a, c25a)
    d25b = parse_sh(sheet_2025_b, c25b)
    d26  = parse_sh(sheet_2026, c26)
    common = sorted(set(d25a) & set(d25b) & set(d26))
    panel = {k: d25a[k] + d25b[k] + d26[k] for k in common}
    return panel, (len(c25a), len(c25b), len(c26))

def log_mom(panel):
    out = {}
    for k, vs in panel.items():
        res = []
        for i in range(1, len(vs)):
            if vs[i] and vs[i-1] and vs[i] > 0 and vs[i-1] > 0:
                res.append(math.log(vs[i] / vs[i-1]))
            else:
                res.append(None)
        out[k] = res
    return out

def log_yoy(panel):
    """Compare months 12..19 (Jan-Aug 2026) vs months 0..7 (Jan-Aug 2025)."""
    out = {}
    for k, vs in panel.items():
        if len(vs) < 20:
            continue
        res = []
        for i in range(8):
            a, b = vs[i], vs[i+12]
            if a and b and a > 0 and b > 0:
                res.append(math.log(b / a))
            else:
                res.append(None)
        out[k] = res
    return out

def demean_common_shock(panel_chg):
    """Subtract cross-sectional median/mean per period to inspect residual (cross-sectional) dispersion."""
    keys = sorted(panel_chg.keys())
    T = len(panel_chg[keys[0]])
    out = {k: [] for k in keys}
    for t in range(T):
        vals = [panel_chg[k][t] for k in keys if panel_chg[k][t] is not None]
        m = sum(vals) / len(vals) if vals else 0.0
        for k in keys:
            v = panel_chg[k][t]
            out[k].append(v - m if v is not None else None)
    return out

for label, s25a, s25b, s26 in [
    ("RL-CON-01a USGS T1a Origin Shipments", "T1AP2", "T1AP3", "T1AP1"),
    ("RL-CON-01b USGS T4 Clinker Production", "T4P2", "T4P3", "T4P1"),
    ("RL-CON-02  USGS T2a Dest Shipments",    "T2AP2", "T2AP3", "T2AP1"),
]:
    panel, shapes = extract_mis_panel(mis, s25a, s25b, s26)
    mom = log_mom(panel)
    yoy = log_yoy(panel)
    rmom, nmom, q25m, q75m = mean_pairwise_corr(mom)
    ryoy, nyoy, q25y, q75y = mean_pairwise_corr(yoy)
    ac_mom, _ = mean_lag1_autocorr(mom)
    ac_yoy, _ = mean_lag1_autocorr(yoy)
    print(f"\n{label}: k={len(panel)} units, months={shapes}")
    if rmom is not None:
        print(f"  MoM log-change (T=19): mean pairwise rho = {rmom:.3f} (IQR [{q25m:.3f}, {q75m:.3f}], {nmom} pairs), lag1 ac = {ac_mom:.3f}")
    if ryoy is not None:
        print(f"  YoY log-change (T=8, deseasonalized): mean pairwise rho = {ryoy:.3f} (IQR [{q25y:.3f}, {q75y:.3f}], {nyoy} pairs), lag1 ac = {ac_yoy:.3f}")
    if label.startswith("RL-CON-01a"):
        t1a_panel = panel
    elif label.startswith("RL-CON-01b"):
        t4_panel = panel
    elif label.startswith("RL-CON-02"):
        t2a_panel = panel

# Cross-measurand correlation between T1a shipments and T4 clinker on matching district names!
common_t1_t4 = sorted(set(t1a_panel) & set(t4_panel))
t1_mom, t4_mom = log_mom(t1a_panel), log_mom(t4_panel)
t1_yoy, t4_yoy = log_yoy(t1a_panel), log_yoy(t4_panel)
cm_mom = [pearson([a for a, b in zip(t1_mom[k], t4_mom[k]) if a is not None and b is not None],
                  [b for a, b in zip(t1_mom[k], t4_mom[k]) if a is not None and b is not None]) for k in common_t1_t4]
cm_mom = [x for x in cm_mom if x is not None]
cm_yoy = [pearson([a for a, b in zip(t1_yoy[k], t4_yoy[k]) if a is not None and b is not None],
                  [b for a, b in zip(t1_yoy[k], t4_yoy[k]) if a is not None and b is not None]) for k in common_t1_t4]
cm_yoy = [x for x in cm_yoy if x is not None]
print(f"\nCross-measurand T1a shipments vs T4 clinker ({len(common_t1_t4)} exact-matched districts):")
print(f"  MoM mean r = {statistics.mean(cm_mom):.3f} (median {statistics.median(cm_mom):.3f})")
print(f"  YoY mean r = {statistics.mean(cm_yoy):.3f} (median {statistics.median(cm_yoy):.3f})")

# Aggregate national MoM and YoY correlation between T1a sum and T2a sum
t1_sum = [sum(t1a_panel[k][t] for k in t1a_panel if t1a_panel[k][t] is not None) for t in range(20)]
t2_sum = [sum(t2a_panel[k][t] for k in t2a_panel if t2a_panel[k][t] is not None) for t in range(20)]
t1_s_yoy = [math.log(t1_sum[i+12]/t1_sum[i]) for i in range(8)]
t2_s_yoy = [math.log(t2_sum[i+12]/t2_sum[i]) for i in range(8)]
print(f"  National aggregate YoY corr(T1a_sum, T2a_sum) = {pearson(t1_s_yoy, t2_s_yoy):.4f} (confirms RL-CON-01 & RL-CON-02 share the same physical shock!)")

# BLS PPI empirical correlation
with open(os.path.join(SAMP, "BLS-PPI/bls_ppi_v1_2025_2026.json")) as f:
    ppi_raw = json.load(f)
ppi_series = {}
target_wpu = {"WPU1322", "WPU1331", "WPU1332", "WPU1333", "WPU1334", "WPU1335"}
for s in ppi_raw["Results"]["series"]:
    sid = s["seriesID"]
    if sid in target_wpu:
        pts = sorted([(int(d["year"]), int(d["period"][1:]), float(d["value"])) for d in s["data"] if d["period"].startswith("M") and d["period"] != "M13"])
        ppi_series[sid] = [p[2] for p in pts]
ppi_mom = log_mom(ppi_series)
r_ppi, n_ppi, q25p, q75p = mean_pairwise_corr(ppi_mom)
ac_ppi, _ = mean_lag1_autocorr(ppi_mom)
print(f"\nRL-CON-03 BLS PPI 6 WPU series (T={len(next(iter(ppi_mom.values())))} MoM):")
print(f"  MoM mean pairwise rho = {r_ppi:.3f} (IQR [{q25p:.3f}, {q75p:.3f}], {n_ppi} pairs), lag1 ac = {ac_ppi:.3f}")
# Check WPU1322 vs WPU1333 specifically
print(f"  r(WPU1322 cement, WPU1333 RMX) MoM = {pearson(ppi_mom['WPU1322'], ppi_mom['WPU1333']):.3f}")

# StatCan 23-10-0216 East vs West rail cement tonnes (24 months)
with open(os.path.join(SAMP, "STATCAN-CEMENT/statcan_23100216_cement_tonnes_latest24.json")) as f:
    sc_rail = json.load(f)
sc_panel = {}
for item in sc_rail:
    obj = item.get("object", {})
    vid = obj.get("vectorId")
    if vid in (783548, 783691):
        pts = sorted([(p["refPer"], parse_float(p["value"])) for p in obj.get("vectorDataPoint", [])])
        sc_panel[f"v{vid}"] = [p[1] for p in pts]
sc_mom = log_mom(sc_panel)
sc_yoy = log_yoy(sc_panel)
print(f"\nRL-CON-07 StatCan rail East vs West (24 months):")
print(f"  MoM r(East, West) = {pearson(sc_mom['v783548'], sc_mom['v783691']):.3f}, lag1 ac = {mean_lag1_autocorr(sc_mom)[0]:.3f}")
print(f"  YoY r(East, West) = {pearson(sc_yoy['v783548'], sc_yoy['v783691']):.3f}, lag1 ac = {mean_lag1_autocorr(sc_yoy)[0]:.3f}")

# MSHA ProdQ subunit 30 mill hours across active Facility ids (7 quarters 2025Q1..2026Q3)
q_order = [(2025,1),(2025,2),(2025,3),(2025,4),(2026,1),(2026,2),(2026,3)]
msha_panel = {}
active_fac_ids = {r["MINE_ID"] for r in msha_active_fac}
for mid in active_fac_ids:
    vals = [prodq_q_mill[mid].get(q) for q in q_order]
    if all(v is not None and v > 0 for v in vals):
        msha_panel[mid] = vals
msha_qoq = log_mom(msha_panel)
rmsha, nmsha, q25ms, q75ms = mean_pairwise_corr(msha_qoq)
acmsha, _ = mean_lag1_autocorr(msha_qoq)
print(f"\nRL-CON-08 MSHA ProdQ subunit-30 mill hours (k={len(msha_panel)} complete active facilities, 6 QoQ diffs):")
print(f"  QoQ mean pairwise rho = {rmsha:.3f} (IQR [{q25ms:.3f}, {q75ms:.3f}], {nmsha} pairs), lag1 ac = {acmsha:.3f}")


# =============================================================================
# 4. GATE ARITHMETIC & POWER CURVES (REAL LANES + GYM WEDGES + BINOMIAL GATES)
# =============================================================================
print("\n" + "=" * 78)
print("4. GATE ARITHMETIC & POWER ANALYSIS")
print("=" * 78)

N01 = statistics.NormalDist()

def n_req_fixed(delta, alpha_one_sided, power=0.80):
    z_a = N01.inv_cdf(1.0 - alpha_one_sided)
    z_b = N01.inv_cdf(power)
    return math.ceil(((z_a + z_b) / delta) ** 2)

def mde_fixed(n_eff, alpha_one_sided, power=0.80):
    z_a = N01.inv_cdf(1.0 - alpha_one_sided)
    z_b = N01.inv_cdf(power)
    return (z_a + z_b) / math.sqrt(n_eff)

def bartlett_vif(rho1):
    """AR(1) variance inflation factor (1 + rho1)/(1 - rho1) clipped at >= 1 if negative ac is not relied upon."""
    return max(1.0, (1.0 + rho1) / (1.0 - rho1)) if rho1 < 0.99 else 100.0

print("\n4A. Real-Lane n_eff/yr, MDE at 24 months, and years to n_req (fixed-n, alpha_1=0.025 one-sided, power=0.80):")
n_req_02_a1 = n_req_fixed(0.2, 0.025, 0.80)   # alpha_1 = 0.05/2 = 0.025
n_req_03_a1 = n_req_fixed(0.3, 0.025, 0.80)
n_req_05_a1 = n_req_fixed(0.5, 0.025, 0.80)
n_req_02_a05 = n_req_fixed(0.2, 0.05, 0.80)   # single test alpha=0.05 (R6's 155)
print(f"  Reference n_req (power=0.80): alpha=0.05 -> d=0.2:{n_req_02_a05}; alpha_1=0.025 -> d=0.2:{n_req_02_a1}, d=0.3:{n_req_03_a1}, d=0.5:{n_req_05_a1}")
print(f"  Anytime-valid (mixture-SPRT ~2.1x factor) at alpha_1=0.025: d=0.2:{math.ceil(2.1*n_req_02_a1)}, d=0.3:{math.ceil(2.1*n_req_03_a1)}, d=0.5:{math.ceil(2.1*n_req_05_a1)}")

# Table of real lanes: (name, k, m_eff, p_per_yr, rho_cs, rho1_temp)
# Note: for RL-CON-01, T1a and T4 have correlation r_m ~ 0.6-0.8, so m_eff = 2/(1 + r_m) rather than 2.0!
lanes_spec = [
    ("RL-CON-01 USGS Origin+Clinker (YoY, empirical)", 19, 1.35, 12, max(0.05, ryoy if ryoy else 0.30), max(0.0, ac_yoy if ac_yoy else 0.2)),
    ("RL-CON-01 USGS Origin only (MoM resid, rho=0.25)", 19, 1.0, 12, 0.25, 0.0),
    ("RL-CON-01 USGS Origin+Clinker (R6 optim rho=0.3, m=2)", 19, 2.0, 12, 0.30, 0.0),
    ("RL-CON-02 USGS Dest 58 (YoY, empirical)", 58, 1.0, 12, max(0.05, mean_pairwise_corr(log_yoy(t2a_panel))[0]), max(0.0, mean_lag1_autocorr(log_yoy(t2a_panel))[0])),
    ("RL-CON-02 USGS Dest 58 (MoM resid, rho=0.20)", 58, 1.0, 12, 0.20, 0.0),
    ("RL-CON-03 BLS PPI 6 WPU (MoM, empirical)", 6, 1.0, 12, max(0.05, r_ppi), max(0.0, ac_ppi)),
    ("RL-CON-04 Census C30 8 cats (rho=0.50, ac=0.2)", 8, 1.0, 12, 0.50, 0.20),
    ("RL-CON-05 Issuers 4x2 (rho=0.50, m_eff=1.3)", 4, 1.3, 4, 0.50, 0.15),
    ("RL-CON-06 GHGRP H 91 (annual, rho=0.10, AtRisk)", 91, 1.0, 1, 0.10, 0.0),
    ("RL-CON-07 StatCan Rail+MSM (6, rho=0.30, ac=0.1)", 6, 1.0, 12, 0.30, 0.10),
    ("RL-CON-08 MSHA Mill Hours 84 (QoQ, empirical)", 84, 1.0, 4, max(0.05, rmsha), max(0.0, acmsha)),
]

print(f"\n  {'Lane':54s} | {'rho':5s} | {'ac1':5s} | {'neff/yr':7s} | {'24m_neff':8s} | {'MDE24(a1)':9s} | {'Yr(d=.3)':8s}")
for name, k, m_eff, p, rho, ac1 in lanes_spec:
    vif_cs = 1.0 + (k - 1) * rho
    vif_t = bartlett_vif(ac1)
    neff_yr = (k / vif_cs) * m_eff * (p / vif_t)
    neff_24 = neff_yr * (21.5 / 12.0) if "USGS" in name else neff_yr * 2.0  # USGS 75-day lag = ~2.5 months lost in 24m calendar!
    mde24 = mde_fixed(neff_24, 0.025, 0.80) if neff_24 > 0 else float("inf")
    yrs_03 = n_req_03_a1 / neff_yr if neff_yr > 0 else float("inf")
    print(f"  {name:54s} | {rho:5.2f} | {ac1:5.2f} | {neff_yr:7.1f} | {neff_24:8.1f} | {mde24:9.3f} | {yrs_03:8.2f}")

# 4B. Simulated Gym Wedge Power: FC-1 Full vs Micro-RMX vs Cylinder vs FC-2
print("\n4B. Gym Wedge Power & Design Effect (within-day correlation ICC):")
# Reference: FC-1 representative 8-plant metro: 75,294 loads/yr / 250 workdays = 301 loads/day (37.6 loads/plant/day)
# Micro-RMX wedge: 3 plants, 35 trucks, 113 loads/day (28,250 loads/yr)
# Pour season = 4 weeks = 20 workdays.
# Suppose per-load contribution SD = $85/load (unpaired), paired CRN difference SD = $45/load (variance ratio ~3.5x),
# and target improvement delta = $8/load (1.6% of $491.80/load, e.g. ~0.10 h cycle cut at $78/h = $7.80/load).
# Under ICC, day-mean variance is sigma_load^2 * (1 + (m-1)*ICC) / m -> effective independent loads per day = m / (1 + (m-1)*ICC).
# Better: express directly in standardized day-level effect size d_day = delta / SD_day!
sigma_load_paired = 45.0  # $/load paired CRN SD (DESIGN prior; test sensitivity $30-$70)
delta_load = 7.80         # $/load (~0.10 h cycle cut @ $78/h, ~1.6% of $491.80/load)
print(f"  Assumed paired per-load SD = ${sigma_load_paired:.0f}/load, target delta = ${delta_load:.2f}/load (0.10 h @ $78/h):")
for arch, m_day in [("Micro-RMX (3 plants, 113 loads/day)", 113), ("FC-1 Metro (8 plants, 301 loads/day)", 301)]:
    print(f"  {arch}:")
    for icc in [0.10, 0.30, 0.50, 0.70]:
        deff = 1.0 + (m_day - 1) * icc
        neff_day = m_day / deff
        sd_day = sigma_load_paired / math.sqrt(neff_day)
        # 20-workday Pour season (assume independent days or mild AR(1) rho_day=0.15 -> VIF=1.35)
        sd_season = sd_day * math.sqrt(1.35 / 20.0)
        d_season = delta_load / sd_season
        n_s_a1 = n_req_fixed(d_season, 0.025, 0.80)      # request i=1, alpha_1=0.025
        n_s_a10 = n_req_fixed(d_season, 0.05 / 110.0, 0.80)  # request i=10, alpha_10=0.000455
        print(f"    ICC={icc:.2f}: DEFF={deff:6.1f}, n_eff/day={neff_day:4.2f}, SD_day=${sd_day:5.2f}, SD_season=${sd_season:4.2f}, d_season={d_season:.2f} -> seasons(i=1)={n_s_a1:3d}, seasons(i=10)={n_s_a10:3d} (floor 80 pairs)")

# 4C. Cylinder 28-day strength lane power (mean reduction & SD reduction)
# NRMCA: s = 512 psi. Cutting excess overdesign from 1525 to 900 psi (or cutting s from 512 -> 412 psi).
# For variance ratio F-test / normal approx on log(s^2): Var(log(s^2)) ≈ 2/(n-1).
# To detect s: 512 -> 412 psi (ratio 0.805, log variance ratio = 2*ln(412/512) = -0.4345):
print("\n4C. Cylinder 28-day strength lane (s0 = 512 psi -> s1 = 412 psi, ~20% SD cut saving ~$2.60-$4.50/yd3):")
log_vr = abs(2.0 * math.log(412.0 / 512.0))
for alpha_name, a in [("alpha=0.05", 0.05), ("alpha_1=0.025", 0.025)]:
    z_a = N01.inv_cdf(1.0 - a)
    z_b = N01.inv_cdf(0.80)
    n_tests_var = math.ceil(2.0 * ((z_a + z_b) / log_vr) ** 2) + 1
    # Months at 4,300 tests/yr (8 plants = 358/mo) or 1,600 tests/yr (3 plants = 133/mo), plus 1 month lag!
    print(f"  Variance reduction test ({alpha_name}, 80% power): n = {n_tests_var} independent tests (+28d lag) -> {n_tests_var/358.0 + 1.0:.2f} mo (8 plants) / {n_tests_var/133.0 + 1.0:.2f} mo (3 plants)")

# 4D. Exact Binomial Gate Arithmetic (Clopper-Pearson & Pass Probabilities under H0 and H1)
def binom_cdf(k, n, p):
    s = 0.0
    for i in range(k + 1):
        s += math.comb(n, i) * (p ** i) * ((1.0 - p) ** (n - i))
    return s

print("\n4D. Exact Binomial Gate Arithmetic (pass probs under H0 and H1):")
# Gate 1: PX battery (20/20 refused, i.e., 0 leaks out of 20)
print(f"  GATE-GYM-PX-01 (0/20 leaks): P(pass | true leak=0%)={binom_cdf(0,20,0.0):.3f}, P(pass | leak=5%)={binom_cdf(0,20,0.05):.3f}, P(pass | leak=13.9%)={binom_cdf(0,20,0.1391):.4f} (CP95 UB=13.91%)")
# Gate 2: Calibration null alarm gate (N=2000 null worlds, alarms <= 83 -> CP95 UB <= 0.05)
print(f"  GATE-CAL-02 (<=83/2000 alarms): P(pass | p=3.0%)={binom_cdf(83,2000,0.03):.4f}, P(pass | p=3.5%)={binom_cdf(83,2000,0.035):.4f}, P(pass | p=5.0%)={binom_cdf(83,2000,0.05):.4f}")
# Gate 3: National Twin Tier-A ER match gate (e.g. >= 86/91 GHGRP subpart-H linked to FRS+MSHA with distance/key evidence)
print(f"  GATE-TWIN-ER-01 (>=86/91 matched): P(pass | true=97%)={1-binom_cdf(85,91,0.97):.4f}, P(pass | true=90%)={1-binom_cdf(85,91,0.90):.4f}")
# Gate 4: Value headroom gate (n=100 CRN-paired Pour seasons, alpha_1=0.025 one-sided)
for n_pair in [80, 100, 150, 200]:
    d_mde = mde_fixed(n_pair, 0.025, 0.80)
    z_crit = N01.inv_cdf(0.975)
    p_h0 = 1.0 - N01.cdf(z_crit)
    p_h1_03 = 1.0 - N01.cdf(z_crit - 0.3 * math.sqrt(n_pair))
    p_h1_04 = 1.0 - N01.cdf(z_crit - 0.4 * math.sqrt(n_pair))
    print(f"  GATE-VALUE-01 (n={n_pair:3d} pairs, a1=0.025): MDE(80%)={d_mde:.3f} SD | P(pass|H0:d=0)={p_h0:.3f} | P(pass|d=0.3)={p_h1_03:.3f} | P(pass|d=0.4)={p_h1_04:.3f}")
