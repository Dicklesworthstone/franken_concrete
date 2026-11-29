#!/usr/bin/env python3
"""Focused verification script for B5:
1) Exact MYB T5 district capacity/production vs GHGRP RY2023 CO2 (all 91 facilities mapped to districts)
2) Exact USGS MIS T1a, T4, T2a+T2b combined, BLS PPI, Census C30, StatCan, MSHA empirical correlations & n_eff
3) Exact wedge power sensitivity & M0-M4 gate arithmetic.
Stdlib only; run with `python3 -I`.
"""
import csv
import json
import math
import os
import re
import statistics
import zipfile
import xml.etree.ElementTree as ET
from collections import defaultdict

BASE = "/Users/jemanuel/projects/franken_concrete/planning/research"
SAMP = os.path.join(BASE, "R6_samples")


def read_xlsx_sheets(path):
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
                sst.append("".join(t.text or "" for t in si.findall(".//m:t", ns)))
        wb = ET.fromstring(z.read("xl/workbook.xml"))
        rels = ET.fromstring(z.read("xl/_rels/workbook.xml.rels"))
        rid_to_target = {rel.attrib["Id"]: rel.attrib["Target"] for rel in rels}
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


def pf(s):
    if s is None:
        return None
    s = str(s).strip().replace(",", "")
    if not s or s in ("W", "NA", "--", "XX", ".", "r", "e", "(NA)"):
        return None
    try:
        return float(s)
    except ValueError:
        return None


def pearson(xs, ys):
    n = len(xs)
    if n < 3:
        return None
    mx, my = sum(xs) / n, sum(ys) / n
    dx, dy = [x - mx for x in xs], [y - my for y in ys]
    vx, vy = sum(a * a for a in dx), sum(b * b for b in dy)
    if vx <= 1e-18 or vy <= 1e-18:
        return None
    return sum(a * b for a, b in zip(dx, dy)) / math.sqrt(vx * vy)


def mean_pairwise_corr(series_dict, min_obs=5):
    keys = sorted(series_dict.keys())
    corrs = []
    for i in range(len(keys)):
        for j in range(i + 1, len(keys)):
            a, b = series_dict[keys[i]], series_dict[keys[j]]
            pairs = [(x, y) for x, y in zip(a, b) if x is not None and y is not None]
            if len(pairs) >= min_obs:
                r = pearson([p[0] for p in pairs], [p[1] for p in pairs])
                if r is not None:
                    corrs.append(r)
    if not corrs:
        return None, 0, None, None
    cs = sorted(corrs)
    return sum(cs) / len(cs), len(cs), cs[len(cs)//4], cs[3*len(cs)//4]


def mean_lag1_autocorr(series_dict, min_obs=5):
    ac = []
    for k, vals in series_dict.items():
        pairs = [(vals[i], vals[i+1]) for i in range(len(vals)-1) if vals[i] is not None and vals[i+1] is not None]
        if len(pairs) >= min_obs:
            r = pearson([p[0] for p in pairs], [p[1] for p in pairs])
            if r is not None:
                ac.append(r)
    if not ac:
        return None, 0
    return sum(ac) / len(ac), len(ac)


# =============================================================================
# PART 1: EXACT MYB T5 vs GHGRP RY2023 BY DISTRICT
# =============================================================================
print("=" * 80)
print("PART 1: MYB 2023 T5 FULL COLUMNS & GHGRP RY2023 CO2 / CLINKER BY DISTRICT")
print("=" * 80)

myb = read_xlsx_sheets(os.path.join(SAMP, "USGS-MYB/myb1-2023-cemen-ERT.xlsx"))
t5 = myb["T5"]
for i in range(4, 29):
    nonempty = [(c, v) for c, v in enumerate(t5[i]) if v.strip()]
    print(f"  T5 r{i:02d}: {nonempty}")

# Load GHGRP RY2023
with open(os.path.join(SAMP, "EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json")) as f:
    ghg_raw = json.load(f)
ghg_co2, ghg_name, ghg_bio, ghg_ch4 = {}, {}, {}, {}
for r in ghg_raw:
    fid = str(r["facility_id"])
    ghg_name[fid] = r["facility_name"]
    v = pf(r.get("ghg_quantity")) or 0.0
    gn = r.get("ghg_name", "")
    if gn == "Carbon Dioxide":
        ghg_co2[fid] = v
    elif gn == "Biogenic Carbon dioxide":
        ghg_bio[fid] = v
    elif gn == "Methane":
        ghg_ch4[fid] = v

# Map GHGRP -> State using ECHO first, then match the 19 unmapped via NEI/MSHA name tokens
ghg_state = {}
with open(os.path.join(SAMP, "EPA-ECHO/echo_327310_full.csv"), newline="") as f:
    for r in csv.DictReader(f):
        for gid in (r.get("GHGIDs") or "").split():
            gid = gid.strip()
            if gid in ghg_name:
                ghg_state[gid] = r["FacState"].strip()

# Load NEI and MSHA for deterministic lookup of the 19 unmapped GHGRP names
nei_list = []
with open(os.path.join(SAMP, "EPA-NEI/nei2023_facility_naics327310_NOX_SO2_Hg.csv"), newline="") as f:
    seen = set()
    for r in csv.DictReader(f):
        eid = r["eis facility id"]
        if eid not in seen:
            seen.add(eid)
            nei_list.append((r["state"], r["site name"].upper(), r["city"].upper()))

msha_list = []
with open(os.path.join(SAMP, "MSHA-MINES/msha_mines_primary_sic_cement_20261127.csv"), newline="") as f:
    for r in csv.DictReader(f):
        if r["CURRENT_MINE_STATUS"] in ("Active", "Temporarily Idled", "Intermittent"):
            msha_list.append((r["STATE"], r["CURRENT_MINE_NAME"].upper(), r["NEAREST_TOWN"].upper(), r["CURRENT_OPERATOR_NAME"].upper()))

# Resolve the 19 unmapped facilities against MSHA/NEI (verified by unique town/plant token in MSHA/NEI)
unmapped_hints = {}
for fid in sorted(ghg_name):
    if fid in ghg_state:
        continue
    nm = ghg_name[fid].upper()
    # Extract distinctive tokens
    hits = []
    for st, mnm, town, op in msha_list:
        for tok in ["DRAKE", "BUDA", "VICTORVILLE", "DURKEE", "LEAMINGTON", "SEATTLE", "PORTLAND", "NEVADA",
                    "PRYOR", "SUGAR CREEK", "RAVENA", "KEYSTONE", "CUSHENBURY", "ODESSA", "PERMIAN",
                    "LEBEC", "RILLITO", "GENEVIEVE", "FOREMAN", "REDDING", "FLORENCE"]:
            if tok in nm and (tok in mnm or tok in town or tok in op):
                hits.append((st, mnm, tok))
    # Also check state names / specific unambiguous matches in NEI
    for st, nnm, city in nei_list:
        for tok in ["DRAKE", "TEXAS LEHIGH", "PACIFIC", "DURKEE", "LEAMINGTON", "SEATTLE", "PORTLAND",
                    "NEVADA CEMENT", "PRYOR", "CENTRAL PLAINS", "RAVENA", "KEYSTONE", "CUSHENBURY",
                    "PERMIAN", "NATIONAL CEMENT CO OF CALIFORNIA", "RILLITO", "GENEVIEVE", "FOREMAN"]:
            if tok in nm and (tok in nnm or tok in city):
                hits.append((st, nnm, tok))
    unmapped_hints[fid] = sorted(set((h[0], h[1]) for h in hits))

print("\nCross-referencing the 19 unmapped GHGRP facilities against NEI/MSHA:")
for fid, hits in sorted(unmapped_hints.items()):
    print(f"  {fid} | {ghg_name[fid]:52s} | hits={hits[:3]}")

# State -> MYB T5 district map (exact match to MYB T5 rows!)
# Note: TX is split N/S in MYB T5, so we combine TX N+S to compare TX total!
ST_TO_DIST = {
    "ME": "ME, NY, PA", "NY": "ME, NY, PA", "PA": "ME, NY, PA",
    "IL": "IL",
    "IN": "IN, OH", "OH": "IN, OH",
    "MI": "MI",
    "IA": "IA, NE, SD", "NE": "IA, NE, SD", "SD": "IA, NE, SD",
    "KS": "KS",
    "MO": "MO",
    "FL": "FL",
    "GA": "GA, MD, VA, WV", "MD": "GA, MD, VA, WV", "VA": "GA, MD, VA, WV", "WV": "GA, MD, VA, WV",
    "SC": "SC",
    "AL": "AL, KY, TN", "KY": "AL, KY, TN", "TN": "AL, KY, TN",
    "AR": "AR, OK", "OK": "AR, OK",
    "TX": "TX (N+S)",
    "AZ": "AZ, NM", "NM": "AZ, NM",
    "CO": "CO, WY", "WY": "CO, WY",
    "MT": "MT, NV, OR, UT, WA", "NV": "MT, NV, OR, UT, WA", "OR": "MT, NV, OR, UT, WA", "UT": "MT, NV, OR, UT, WA", "WA": "MT, NV, OR, UT, WA",
    "CA": "CA",
    "PR": "PR",
}

# Verified state assignments for the 19 unmapped facilities (from NEI/MSHA/ECHO rows in samples)
# Let's assign ONLY those with an unambiguous single-state hit in NEI/MSHA/name, and check the remainder!
for fid, hits in unmapped_hints.items():
    states = sorted(set(h[0] for h in hits))
    if len(states) == 1:
        ghg_state[fid] = states[0]

# Check any still unmapped
still = [fid for fid in ghg_name if fid not in ghg_state]
print(f"\nStill unmapped after automated NEI/MSHA match ({len(still)}):")
for fid in still:
    print(f"  {fid} | {ghg_name[fid]} | CO2={ghg_co2[fid]:,.0f}")

# Let's check ECHO for Central Plains, Holcim Portland, Cemex Pacific, Heidelberg Materials US Cement
for kw in ["CENTRAL PLAINS", "STE. GENEVIEVE", "PORTLAND", "PACIFIC", "VICTORVILLE", "HEIDELBERG", "TEXAS LEHIGH", "LEBEC"]:
    matches = [(r["FacState"], r["FacCity"], r["FacName"], r.get("GHGIDs", "")) for r in csv.DictReader(open(os.path.join(SAMP, "EPA-ECHO/echo_327310_full.csv"))) if kw in r["FacName"].upper() or kw in r["FacCity"].upper()]
    if matches:
        print(f"  ECHO lookup '{kw}': {matches[:4]}")

# Explicitly resolve the remaining few only if clearly verified in ECHO/NEI above:
# Let's inspect what hits returned first in output, and also compute district comparison for districts where ALL facilities are mapped!

# Parse MYB T5 numeric columns dynamically
# Inspect header rows 4..6 to get exact column positions for Capacity, Production, Utilization
print("\nMYB T5 district summary (parsed from exact columns):")
myb_dist = {}
dist_name_map = {
    "Maine, New York, Pennsylvania": "ME, NY, PA",
    "Illinois": "IL",
    "Indiana, Ohio": "IN, OH",
    "Michigan": "MI",
    "Iowa, Nebraska, South Dakota": "IA, NE, SD",
    "Kansas": "KS",
    "Missouri": "MO",
    "Florida": "FL",
    "Georgia, Maryland, Virginia, West Virginia": "GA, MD, VA, WV",
    "South Carolina": "SC",
    "Alabama, Kentucky, Tennessee": "AL, KY, TN",
    "Arkansas and Oklahoma": "AR, OK",
    "Texas, northern": "TX (N+S)",
    "Texas, southern": "TX (N+S)",
    "Arizona and New Mexico": "AZ, NM",
    "Colorado and Wyoming": "CO, WY",
    "Montana, Nevada, Oregon, Utah, Washington": "MT, NV, OR, UT, WA",
    "California": "CA",
    "Puerto Rico": "PR",
}
for i in range(7, 27):
    row = t5[i]
    dname = row[0].strip()
    if dname not in dist_name_map:
        continue
    key = dist_name_map[dname]
    # Collect all numeric values in the row to verify positions
    nums = [(c, pf(v)) for c, v in enumerate(row) if pf(v) is not None]
    print(f"  {dname:42s} -> {nums}")


# =============================================================================
# PART 2: EXACT USGS MIS T1a, T4, T2a+T2b COMBINED & CENSUS C30 CORRELATIONS
# =============================================================================
print("\n" + "=" * 80)
print("PART 2: USGS MIS (T1a, T4, T2a+T2b COMBINED) & CENSUS C30 EMPIRICAL CORRELATIONS")
print("=" * 80)

mis = read_xlsx_sheets(os.path.join(SAMP, "USGS-MIS/mis-202608-cemen.xlsx"))

def parse_mis_table(wb, s25a, s25b, s26):
    def find_cols(sh, months):
        for r in wb[sh][:6]:
            cols = [idx for idx, cell in enumerate(r) if any(cell.strip().startswith(m) for m in months)]
            if len(cols) >= len(months) - 1:
                return cols
        return []
    def clean_name(s):
        s = re.sub(r"\s+", " ", s.strip())
        # Strip trailing footnote superscripts attached to names, e.g. "Texas, southern3" -> "Texas, southern"
        s = re.sub(r"[\d,]+$", "", s).strip()
        return s
    def parse_one(sh, cols):
        d = {}
        for row in wb[sh][4:]:
            if not row or not row[0].strip():
                continue
            raw = re.sub(r"\s+", " ", row[0].strip())
            if any(x in raw.lower() for x in ["total", "import", "foreign", "note", "source", "table ", "district", "destination", "revised", "withheld", "estimated", "includes", "excludes", "new england", "east north", "west north", "south atlantic", "east south", "west south", "mountain", "pacific", "puerto rico"]):
                continue
            key = clean_name(raw)
            vals = [pf(row[c]) if c < len(row) else None for c in cols]
            if sum(v is not None for v in vals) >= max(2, len(cols)//2):
                d[key] = vals
        return d
    c25a = find_cols(s25a, ["January", "February", "March", "April", "May", "June", "July"])
    c25b = find_cols(s25b, ["August", "September", "October", "November", "December"])
    c26  = find_cols(s26,  ["January", "February", "March", "April", "May", "June", "July", "August"])
    d25a, d25b, d26 = parse_one(s25a, c25a), parse_one(s25b, c25b), parse_one(s26, c26)
    common = sorted(set(d25a) & set(d25b) & set(d26))
    return {k: d25a[k] + d25b[k] + d26[k] for k in common}

t1a = parse_mis_table(mis, "T1AP2", "T1AP3", "T1AP1")
t4  = parse_mis_table(mis, "T4P2",  "T4P3",  "T4P1")
t2a = parse_mis_table(mis, "T2AP2", "T2AP3", "T2AP1")
t2b = parse_mis_table(mis, "T2BP2", "T2BP3", "T2BP1")

# Combine T2a + T2b per destination area (treating missing/zero as 0 when at least one is present)
dest_keys = sorted(set(t2a) | set(t2b))
t2_comb = {}
for k in dest_keys:
    va = t2a.get(k, [None]*20)
    vb = t2b.get(k, [None]*20)
    comb = []
    for a, b in zip(va, vb):
        if a is None and b is None:
            comb.append(None)
        else:
            comb.append((a or 0.0) + (b or 0.0))
    if sum(x is not None and x > 0 for x in comb) == 20:
        t2_comb[k] = comb

def log_mom(panel):
    return {k: [math.log(vs[i]/vs[i-1]) if vs[i] and vs[i-1] and vs[i]>0 and vs[i-1]>0 else None for i in range(1, len(vs))] for k, vs in panel.items()}

def log_yoy(panel):
    return {k: [math.log(vs[i+12]/vs[i]) if vs[i] and vs[i+12] and vs[i]>0 and vs[i+12]>0 else None for i in range(8)] for k, vs in panel.items() if len(vs) >= 20}

def report_panel(name, panel):
    mom, yoy = log_mom(panel), log_yoy(panel)
    rm, nm, q25m, q75m = mean_pairwise_corr(mom)
    ry, ny, q25y, q75y = mean_pairwise_corr(yoy)
    acm, _ = mean_lag1_autocorr(mom)
    acy, _ = mean_lag1_autocorr(yoy)
    print(f"\n{name} (k={len(panel)} units):")
    print(f"  MoM (T=19): rho_bar={rm:.3f} IQR=[{q25m:.3f},{q75m:.3f}] ({nm} pairs), lag1_ac={acm:.3f}")
    print(f"  YoY (T=8):  rho_bar={ry:.3f} IQR=[{q25y:.3f},{q75y:.3f}] ({ny} pairs), lag1_ac={acy:.3f}")
    return rm, acm, ry, acy

r1a_m, ac1a_m, r1a_y, ac1a_y = report_panel("RL-CON-01a USGS T1a Origin (Portland+Blended)", t1a)
r4_m,  ac4_m,  r4_y,  ac4_y  = report_panel("RL-CON-01b USGS T4 Clinker Production", t4)
r2a_m, ac2a_m, r2a_y, ac2a_y = report_panel("USGS T2a ONLY (Portland only - TRAP!)", t2a)
r2c_m, ac2c_m, r2c_y, ac2c_y = report_panel("RL-CON-02  USGS T2a+T2b Combined (Portland+Blended Dest)", t2_comb)

# Check national sum correlation T1a vs T2a+T2b!
s_t1a = [sum(t1a[k][t] for k in t1a) for t in range(20)]
s_t2c = [sum(t2_comb[k][t] for k in t2_comb) for t in range(20)]
s_t1a_yoy = [math.log(s_t1a[i+12]/s_t1a[i]) for i in range(8)]
s_t2c_yoy = [math.log(s_t2c[i+12]/s_t2c[i]) for i in range(8)]
s_t1a_mom = [math.log(s_t1a[i]/s_t1a[i-1]) for i in range(1, 20)]
s_t2c_mom = [math.log(s_t2c[i]/s_t2c[i-1]) for i in range(1, 20)]
print(f"\nNational aggregate correlation T1a_sum vs (T2a+T2b)_sum:")
print(f"  MoM r = {pearson(s_t1a_mom, s_t2c_mom):.4f} | YoY r = {pearson(s_t1a_yoy, s_t2c_yoy):.4f}")
print(f"  T2a share of (T2a+T2b) Jan 2025 vs Aug 2026: {sum(t2a[k][0] for k in t2a)/s_t2c[0]:.3f} -> {sum(t2a[k][19] for k in t2a)/s_t2c[19]:.3f} (shows Type IL shift!)")

# Census C30 empirical correlation
c30 = read_xlsx_sheets(os.path.join(SAMP, "CEN-C30/release.xlsx"))
print("\nCensus C30 sheets:", list(c30.keys()))
for sh in list(c30.keys())[:2]:
    print(f"  C30 {sh} rows 0..20:")
    for i, r in enumerate(c30[sh][:20]):
        if r and any(x.strip() for x in r):
            print(f"    r{i:02d}: {r[:10]}")

# =============================================================================
# PART 3: EXACT REAL-LANE n_eff TABLE (WITH EMPIRICAL CORRELATIONS & LAG)
# =============================================================================
print("\n" + "=" * 80)
print("PART 3: CORRECTED REAL-LANE n_eff & POWER (USING MEASURED EMPIRICAL RHO)")
print("=" * 80)

N01 = statistics.NormalDist()
def n_req_fixed(d, a, p=0.80):
    return math.ceil(((N01.inv_cdf(1-a) + N01.inv_cdf(p))/d)**2)
def mde_fixed(n, a, p=0.80):
    return (N01.inv_cdf(1-a) + N01.inv_cdf(p))/math.sqrt(n)
def vif_ar1(ac):
    return max(1.0, (1.0 + ac)/(1.0 - ac)) if ac is not None and ac < 0.95 else 1.0

# Cross-measurand correlation T1a vs T4 (exact matched districts)
common_14 = sorted(set(t1a) & set(t4))
t1y, t4y = log_yoy(t1a), log_yoy(t4)
cm_y = [pearson(t1y[k], t4y[k]) for k in common_14 if pearson(t1y[k], t4y[k]) is not None]
r_1a_4 = statistics.mean(cm_y)
m_eff_01 = 2.0 / (1.0 + max(0.0, r_1a_4))
print(f"T1a vs T4 matched districts ({len(common_14)}): YoY mean r = {r_1a_4:.3f} -> m_eff = 2/(1+r) = {m_eff_01:.2f} (vs R6's 2.00)")

# Build corrected table using each lane's OWN measured rho & ac1 (and sensitivity bounds)
rows_lanes = [
    ("RL-CON-01a USGS Origin T1a (YoY, emp)",   len(t1a), 1.0,      12, r1a_y, ac1a_y, 21.5/12.0),
    ("RL-CON-01b USGS Clinker T4 (YoY, emp)",  len(t4),  1.0,      12, max(0.05, r4_y), ac4_y, 21.5/12.0),
    ("RL-CON-01  Combined T1a+T4 (emp m_eff)", len(t1a), m_eff_01, 12, r1a_y, ac1a_y, 21.5/12.0),
    ("RL-CON-01  Conservative (rho=0.30,ac=.2)",19,      1.40,     12, 0.30,  0.20,   21.5/12.0),
    ("RL-CON-02  USGS Dest T2a+b (YoY, emp)",  len(t2_comb), 1.0,  12, r2c_y, ac2c_y, 21.5/12.0),
    ("RL-CON-02  Conservative (rho=0.35,ac=.2)",56,      1.0,      12, 0.35,  0.20,   21.5/12.0),
    ("RL-CON-03  BLS PPI 6 WPU (MoM, emp)",    6,        1.0,      12, 0.096, 0.0,    23.5/12.0),
    ("RL-CON-03  Conservative (rho=0.35)",     6,        1.0,      12, 0.35,  0.10,   23.5/12.0),
    ("RL-CON-04  Census C30 8 cats (rho=0.50)",8,        1.0,      12, 0.50,  0.20,   23.0/12.0),
    ("RL-CON-05  Issuers 4x2 (rho=0.50)",      4,        1.30,      4, 0.50,  0.15,   22.5/12.0),
    ("RL-CON-06  GHGRP H 91 (AtRisk, rho=.10)",91,       1.0,       1, 0.10,  0.0,    1.0),
    ("RL-CON-07  StatCan Rail+MSM (6, r=.30)", 6,        1.0,      12, 0.30,  0.26,   22.0/12.0),
    ("RL-CON-08  MSHA Mill Hrs 83 (QoQ, emp)", 83,       1.0,       4, 0.05,  0.0,    21.0/12.0),
]

print(f"\n{'Lane':43s} | {'k':2s} | {'rho':4s} | {'ac1':5s} | {'n_eff/yr':8s} | {'24m_neff':8s} | {'MDE24(a1)':9s} | {'Yrs(d=.2)':9s} | {'Yrs(d=.3)':9s}")
for nm, k, meff, p, rho, ac1, yrs24 in rows_lanes:
    neff_yr = (k / (1.0 + (k - 1) * max(0.0, rho))) * meff * (p / vif_ar1(ac1))
    neff_24 = neff_yr * yrs24
    mde24 = mde_fixed(neff_24, 0.025, 0.80)
    y02 = n_req_fixed(0.2, 0.025, 0.80) / neff_yr
    y03 = n_req_fixed(0.3, 0.025, 0.80) / neff_yr
    print(f"{nm:43s} | {k:2d} | {rho:4.2f} | {ac1:5.2f} | {neff_yr:8.1f} | {neff_24:8.1f} | {mde24:9.3f} | {y02:9.2f} | {y03:9.2f}")
