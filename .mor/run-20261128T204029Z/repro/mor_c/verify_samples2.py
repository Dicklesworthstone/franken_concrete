"""Second read-only pass: EIA plant counting basis, NEI Hg counts, ECCC per-year totals.
Usage: python3 -I verify_samples2.py <R6_samples dir>
"""
import csv, sys, os, collections
D = sys.argv[1]
def num(v):
    try: return float(v)
    except (ValueError, TypeError): return None

f = os.path.join(D, "EIA-923-S8/eia923_2025_sched8A_flyash_fgdgypsum.tsv")
rr = list(csv.DictReader(open(f, newline="", encoding="utf-8", errors="replace"), delimiter="\t"))
print("EIA rows", len(rr), "distinct plants", len(set(r["Plant ID"] for r in rr)))
fa = [r for r in rr if r["By Product Description"].lower().startswith("fly ash")]
print("EIA fly-ash rows", len(fa), "distinct plants with any fly-ash row", len(set(r["Plant ID"] for r in fa)))
nob = collections.Counter(r["No Byproducts"] for r in fa)
print("EIA fly-ash No Byproducts flag", dict(nob))
withnum = set(r["Plant ID"] for r in fa if any(num(r[k]) is not None for k in ("Total", "Sold", "Disposal Landfill")))
print("EIA plants with any numeric fly-ash cell", len(withnum))
tot = collections.defaultdict(float)
for r in fa:
    v = num(r["Total"])
    if v is not None: tot[r["Plant ID"]] += v
print("EIA plants with numeric Total", len(tot), "with Total>0", sum(1 for v in tot.values() if v > 0))
# Used offsite
uo = sum((num(r["Used Offsite"]) or 0) for r in fa)
print("EIA fly ash used offsite kt", round(uo, 1))

f = os.path.join(D, "EPA-NEI/nei2023_facility_naics327310_NOX_SO2_Hg.csv")
rr = list(csv.DictReader(open(f, newline="", encoding="utf-8", errors="replace")))
fac = set(r["eis facility id"] for r in rr)
hg = set(r["eis facility id"] for r in rr if r["pollutant code"] == "7439976" and (num(r["total emissions"]) or 0) > 0)
tri = set(r["eis facility id"] for r in rr if r["tri facility id"].strip())
print("NEI facilities", len(fac), "Hg>0", len(hg), "with TRI id", len(tri))
hgsum = sum((num(r["total emissions"]) or 0) for r in rr if r["pollutant code"] == "7439976")
print("NEI Hg total lb", round(hgsum, 1), "units", set(r["emissions uom"] for r in rr if r["pollutant code"] == "7439976"))

f = os.path.join(D, "ECCC-GHGRP/eccc_ghgrp_facility_naics327310_2004_2024.csv")
rr = list(csv.DictReader(open(f, newline="", encoding="utf-8-sig", errors="replace")))
keys = list(rr[0].keys())
yk = [k for k in keys if k.startswith("Reference Year")][0]
idk = [k for k in keys if k.startswith("GHGRP ID")][0]
co2k = [k for k in keys if k.startswith("CO2") and "Total" in k] or [k for k in keys if "CO2 (tonnes)" in k or k.startswith("CO2 ")]
print("ECCC rows", len(rr), "co2 key candidates", co2k[:3])
print("ECCC keys tail", [k[:60] for k in keys[14:40]])
byy = collections.defaultdict(set)
for r in rr: byy[r[yk]].add(r[idk])
print("ECCC facilities per year", {y: len(v) for y, v in sorted(byy.items()) if y >= "2019"})
if co2k:
    k = co2k[0]
    for y in ("2023", "2024"):
        print("ECCC", y, k[:50], round(sum((num(r[k].replace(",", "")) or 0) for r in rr if r[yk] == y), 1))
