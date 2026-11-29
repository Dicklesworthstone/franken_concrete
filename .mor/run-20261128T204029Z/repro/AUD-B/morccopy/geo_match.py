"""MSHA active/idle/intermittent Facility ids vs NEI-327310 sites by great-circle distance.
Usage: python3 -I geo_match.py <R6_samples dir>"""
import csv, sys, os, math
D = sys.argv[1]
def hav(a, b, c, d):
    R = 6371.0088; p1, p2 = math.radians(a), math.radians(c)
    dp, dl = p2 - p1, math.radians(d - b)
    x = math.sin(dp/2)**2 + math.cos(p1)*math.cos(p2)*math.sin(dl/2)**2
    return 2*R*math.asin(math.sqrt(x))
m = [r for r in csv.DictReader(open(os.path.join(D, "MSHA-MINES/msha_mines_primary_sic_cement_20261127.csv"), newline="", encoding="utf-8", errors="replace"))
     if r["CURRENT_MINE_STATUS"] in ("Active", "Temporarily Idled", "Intermittent") and r["CURRENT_MINE_TYPE"] == "Facility" and r["LATITUDE"]]
n = {}
for r in csv.DictReader(open(os.path.join(D, "EPA-NEI/nei2023_facility_naics327310_NOX_SO2_Hg.csv"), newline="", encoding="utf-8", errors="replace")):
    try: n[r["eis facility id"]] = (float(r["site latitude"]), float(r["site longitude"]))
    except ValueError: pass
def lon(v):
    v = float(v); return v
res = []
for r in m:
    la, lo = float(r["LATITUDE"]), float(r["LONGITUDE"])
    if lo > 0: lo = -lo
    res.append(min(hav(la, lo, a, b) for a, b in n.values()))
print("MSHA facility ids", len(m), "NEI sites", len(n))
for k in (2, 5, 10):
    print("within", k, "km:", sum(1 for d in res if d <= k))
rev = []
mm = [(float(r["LATITUDE"]), -abs(float(r["LONGITUDE"]))) for r in m]
for a, b in n.values():
    rev.append(min(hav(a, b, c, d) for c, d in mm))
for k in (2, 5):
    print("NEI within", k, "km of MSHA:", sum(1 for d in rev if d <= k))
