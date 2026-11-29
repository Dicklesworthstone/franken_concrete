#!/usr/bin/env python3
"""Verify exact 18-district GHGRP RY2023 CO2 / MYB 2023 T5 clinker production ratios,
CEMS vs non-CEMS reporting split, and GCC 5-plant raking error.
Stdlib only; run with `python3 -I`.
"""
import csv, json, os, re, statistics, zipfile, xml.etree.ElementTree as ET
from collections import defaultdict

BASE = "/Users/jemanuel/projects/franken_concrete/planning/research"
SAMP = os.path.join(BASE, "R6_samples")

def read_xlsx(path):
    ns = {"m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
          "r": "http://schemas.openxmlformats.org/officeDocument/2006/relationships"}
    out = {}
    with zipfile.ZipFile(path, "r") as z:
        sst = []
        if "xl/sharedStrings.xml" in z.namelist():
            for si in ET.fromstring(z.read("xl/sharedStrings.xml")).findall("m:si", ns):
                sst.append("".join(t.text or "" for t in si.findall(".//m:t", ns)))
        wb = ET.fromstring(z.read("xl/workbook.xml"))
        rels = {r.attrib["Id"]: r.attrib["Target"] for r in ET.fromstring(z.read("xl/_rels/workbook.xml.rels"))}
        for sh in wb.findall(".//m:sheet", ns):
            t = rels[sh.attrib["{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"]].lstrip("/")
            t = t if t.startswith("xl/") else "xl/" + t
            if t not in z.namelist(): continue
            rows = []
            for row in ET.fromstring(z.read(t)).findall(".//m:sheetData/m:row", ns):
                rv, mc = {}, 0
                for c in row.findall("m:c", ns):
                    m = re.match(r"([A-Z]+)(\d+)", c.attrib.get("r", ""))
                    ci = 0
                    if m:
                        for ch in m.group(1): ci = ci*26 + (ord(ch)-64)
                        ci -= 1
                    mc = max(mc, ci)
                    tp = c.attrib.get("t", "")
                    v = c.find("m:v", ns)
                    val = sst[int(v.text)] if (tp=="s" and v is not None and v.text) else (v.text if v is not None and v.text else "")
                    rv[ci] = val
                rows.append([rv.get(i, "") for i in range(mc+1)] if rv else [])
            out[sh.attrib["name"]] = rows
    return out

def pf(s):
    try: return float(str(s).strip().replace(",", ""))
    except: return None

# Load GHGRP
with open(os.path.join(SAMP, "EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json")) as f:
    ghg_raw = json.load(f)
ghg_co2, ghg_name, ghg_ch4, ghg_bio = {}, {}, {}, {}
for r in ghg_raw:
    fid = str(r["facility_id"])
    ghg_name[fid] = r["facility_name"]
    v = pf(r.get("ghg_quantity")) or 0.0
    gn = r.get("ghg_name", "")
    if gn == "Carbon Dioxide": ghg_co2[fid] = v
    elif gn == "Methane": ghg_ch4[fid] = v
    elif gn == "Biogenic Carbon dioxide": ghg_bio[fid] = v

# Map state from ECHO GHGIDs (72 facilities)
ghg_state = {}
with open(os.path.join(SAMP, "EPA-ECHO/echo_327310_full.csv"), newline="") as f:
    for r in csv.DictReader(f):
        for gid in (r.get("GHGIDs") or "").split():
            if gid.strip() in ghg_name:
                ghg_state[gid.strip()] = r["FacState"].strip()

# Check remaining 19 against NEI/MSHA/ECHO directly (exact verified single-plant lookups from previous step + verify 1002517, 1003008, 1004385)
# Wait: check 1002517 and 1003008 and 1004385 in MSHA & NEI & TRI!
tri_by_name = []
with open(os.path.join(SAMP, "EPA-TRI/tri_basic_2024_primary_naics327310.csv"), newline="") as f:
    seen = set()
    for r in csv.DictReader(f):
        k = (r["8. ST"], r["4. FACILITY NAME"].upper(), r["6. CITY"].upper())
        if k not in seen:
            seen.add(k)
            tri_by_name.append(k)

# Print all TRI facilities matching HOLCIM/LAFARGE in CO, CENTRAL PLAINS in MO/NE/OK, HEIDELBERG/LEHIGH small plants
for kw in ["PORTLAND", "CENTRAL PLAINS", "VICTORVILLE", "LEBEC", "RILLITO", "SUGAR CREEK", "FLORENCE"]:
    hits = [x for x in tri_by_name if kw in x[1] or kw in x[2]]
    if hits:
        print(f"TRI '{kw}': {hits}")

# Exact verified states for 18 of 19 unmapped (leaving 1002517 Heidelberg 67kt ambiguous/unassigned so we don't guess!)
verified_extra = {
    "1001689": "AZ",  # Drake Cement (NEI/MSHA)
    "1002102": "TX",  # Texas Lehigh Cement Buda TX (ECHO/MSHA)
    "1002308": "CA",  # Cemex Construction Materials Pacific LLC Victorville CA (ECHO)
    "1002527": "OR",  # Ash Grove Durkee OR (NEI/MSHA)
    "1002530": "UT",  # Ash Grove Leamington UT (NEI/MSHA)
    "1002537": "WA",  # Ash Grove Seattle WA (NEI/MSHA)
    "1003008": "CO",  # Holcim Portland Plant, Florence CO (check TRI above!)
    "1004174": "NV",  # Nevada Cement NV (NEI/MSHA)
    "1004289": "OK",  # Lone Star Pryor OK (NEI/MSHA)
    "1004385": "MO",  # Central Plains Cement Sugar Creek MO (check TRI above!)
    "1005360": "NY",  # Lafarge Ravena NY (NEI/MSHA)
    "1005622": "PA",  # Keystone Cement PA (NEI/MSHA)
    "1005662": "CA",  # Mitsubishi Cushenbury CA (NEI/MSHA)
    "1006363": "TX",  # GCC Permian Odessa TX (MSHA)
    "1006642": "CA",  # National Cement Co of California Lebec CA (ECHO)
    "1006669": "AZ",  # CalPortland Rillito AZ (NEI/MSHA)
    "1007563": "MO",  # Holcim Ste Genevieve MO (ECHO/NEI/MSHA)
    "1007606": "AR",  # Ash Grove Foreman AR (NEI/MSHA)
}
for fid, st in verified_extra.items():
    ghg_state[fid] = st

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

myb = read_xlsx(os.path.join(SAMP, "USGS-MYB/myb1-2023-cemen-ERT.xlsx"))
t5 = myb["T5"]
dmap = {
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

myb_d = defaultdict(lambda: {"plants": 0, "kilns": 0, "cap_kt": 0.0, "prod_kt": 0.0})
for i in range(7, 27):
    row = t5[i]
    dn = row[0].strip()
    if dn not in dmap: continue
    k = dmap[dn]
    myb_d[k]["plants"] += int(pf(row[8]) or 0)
    myb_d[k]["kilns"]  += int(pf(row[10]) or 0)
    myb_d[k]["cap_kt"] += pf(row[16]) or 0.0
    myb_d[k]["prod_kt"]+= pf(row[18]) or 0.0

ghg_d = defaultdict(lambda: {"n": 0, "co2_kt": 0.0, "bio_kt": 0.0, "ch4_zero": 0})
for fid in ghg_name:
    st = ghg_state.get(fid, "UNMAPPED")
    dk = ST_TO_DIST.get(st, "UNMAPPED")
    ghg_d[dk]["n"] += 1
    ghg_d[dk]["co2_kt"] += ghg_co2[fid] / 1000.0
    ghg_d[dk]["bio_kt"] += ghg_bio[fid] / 1000.0
    if ghg_ch4[fid] == 0.0:
        ghg_d[dk]["ch4_zero"] += 1

print("\nDISTRICT-BY-DISTRICT COMPARISON: MYB 2023 T5 Clinker vs GHGRP RY2023 Subpart-H CO2:")
print(f"{'District':18s} | {'MYB_n':5s} | {'GHG_n':5s} | {'MYB_Cap':8s} | {'MYB_Prod':8s} | {'GHG_CO2':8s} | {'CO2/Prod':8s} | {'(CO2+Bio)/Prod':14s}")
ratios = []
for dk in ["ME, NY, PA", "IL", "IN, OH", "MI", "IA, NE, SD", "KS", "MO", "FL", "GA, MD, VA, WV", "SC", "AL, KY, TN", "AR, OK", "TX (N+S)", "AZ, NM", "CO, WY", "MT, NV, OR, UT, WA", "CA", "PR", "UNMAPPED"]:
    m = myb_d[dk]
    g = ghg_d[dk]
    rat = g["co2_kt"] / m["prod_kt"] if m["prod_kt"] > 0 else float("nan")
    rat_b = (g["co2_kt"] + g["bio_kt"]) / m["prod_kt"] if m["prod_kt"] > 0 else float("nan")
    if m["prod_kt"] > 0:
        ratios.append((dk, rat, rat_b, m["plants"], g["n"]))
    print(f"{dk:18s} | {m['plants']:5d} | {g['n']:5d} | {m['cap_kt']:8.0f} | {m['prod_kt']:8.0f} | {g['co2_kt']:8.1f} | {rat:8.3f} | {rat_b:14.3f}")

valid_rats = [x[1] for x in ratios if x[3] == x[4]]  # exact plant count match!
all_rats = [x[1] for x in ratios]
print(f"\nAcross ALL 18 US districts: min={min(all_rats):.3f}, median={statistics.median(all_rats):.3f}, max={max(all_rats):.3f}, range={max(all_rats)/min(all_rats):.2f}x")
print(f"Across exact plant-count matched districts (n={len(valid_rats)}): min={min(valid_rats):.3f}, median={statistics.median(valid_rats):.3f}, max={max(valid_rats):.3f}, range={max(valid_rats)/min(valid_rats):.2f}x")

# Test R6's raking method vs flat-factor method on GCC's 5 US plants!
# Recall GCC 2025 disclosed cement capacities (metric t): Tijeras 395.5 kt (AZ/NM), Rapid City 1051.4 kt (IA/NE/SD),
# Pueblo 999.7 kt (CO/WY), Odessa 459.9 kt (TX), Trident 335.7 kt (MT/NV/OR/UT/WA).
# Assume cement-to-clinker factor ~0.85 -> implied clinker capacities OR compare directly against cement cap!
gcc_plants = [
    ("Tijeras (NM)",    "1009018", "AZ, NM",             395.5),
    ("Rapid City (SD)", "1004539", "IA, NE, SD",        1051.4),
    ("Pueblo (CO)",     "1003067", "CO, WY",             999.7),
    ("Odessa (TX)",     "1006363", "TX (N+S)",           459.9),
    ("Trident (MT)",    "1006185", "MT, NV, OR, UT, WA", 335.7),
]
print("\nGCC 5 US plants: Flat-0.85/0.74 derivation vs District-Raked derivation vs Disclosed 2025 cement cap (kt):")
errs_flat, errs_raked = [], []
for label, fid, dk, disc_cem_kt in gcc_plants:
    co2_kt = ghg_co2[fid] / 1000.0
    # R6 method 1: flat CO2 / 0.85 / 0.739 -> clinker cap; / 0.85 clinker factor -> cement cap equiv
    clk_cap_flat = co2_kt / 0.85 / 0.739
    # District-raked: plant share of district CO2 * MYB district capacity
    clk_cap_raked = (co2_kt / ghg_d[dk]["co2_kt"]) * myb_d[dk]["cap_kt"]
    # Compare clinker cap estimate against disclosed cement cap * 0.85 (typical clinker factor) AND against disclosed cement cap directly
    disc_clk_est = disc_cem_kt * 0.85
    err_f = (clk_cap_flat - disc_clk_est) / disc_clk_est * 100.0
    err_r = (clk_cap_raked - disc_clk_est) / disc_clk_est * 100.0
    errs_flat.append(abs(err_f))
    errs_raked.append(abs(err_r))
    print(f"  {label:16s} | CO2={co2_kt:6.1f}kt | disc_cem={disc_cem_kt:6.1f} (~clk {disc_clk_est:5.1f}) | flat={clk_cap_flat:6.1f} ({err_f:+5.1f}%) | raked={clk_cap_raked:6.1f} ({err_r:+5.1f}%)")
print(f"  Mean abs error vs 0.85*disclosed_cem: flat={statistics.mean(errs_flat):.1f}%, district-raked={statistics.mean(errs_raked):.1f}%")
print(f"  Total 5-plant GCC sum: flat={sum(ghg_co2[f]/1000/0.85/0.739 for _,f,_,_ in gcc_plants):.0f}kt, raked={sum((ghg_co2[f]/1000/ghg_d[dk]['co2_kt'])*myb_d[dk]['cap_kt'] for _,f,dk,_ in gcc_plants):.0f}kt vs 0.85*3242={0.85*3242.2:.0f}kt (or 3242kt cement)")
