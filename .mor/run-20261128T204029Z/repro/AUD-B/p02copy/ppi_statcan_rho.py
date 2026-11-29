"""Cross-series correlation, serial correlation and stickiness of BLS PPI (one vintage, Jan 2025-Oct 2026,
last 4 months preliminary) and StatCan 23-10-0216 rail cement tonnes (latest vintage, Oct 2024-Sep 2026).
Read-only; untrusted JSON parsed with json only.
Usage: python3 -I ppi_statcan_rho.py <bls_ppi_v1_2025_2026.json> <statcan_23100216_cement_tonnes_latest24.json>
"""
import sys, json, math


def mean(x):
    return sum(x) / len(x)


def corr(a, b):
    ma, mb = mean(a), mean(b)
    sa = math.sqrt(sum((x - ma) ** 2 for x in a)); sb = math.sqrt(sum((y - mb) ** 2 for y in b))
    if sa == 0 or sb == 0:
        return float("nan")
    return sum((x - ma) * (y - mb) for x, y in zip(a, b)) / (sa * sb)


def lag1(v):
    m = mean(v); d = [x - m for x in v]
    return sum(d[t] * d[t - 1] for t in range(1, len(d))) / sum(x * x for x in d)


def icc(M):
    g = len(M); k = len(M[0]); grand = mean([v for c in M for v in c]); cm = [mean(c) for c in M]
    msb = k * sum((m - grand) ** 2 for m in cm) / (g - 1)
    msw = sum((v - cm[j]) ** 2 for j, c in enumerate(M) for v in c) / (g * (k - 1))
    return (msb - msw) / (msb + (k - 1) * msw)


with open(sys.argv[1], "rb") as f:
    d = json.loads(f.read().decode("utf-8"))
S = {}
for s in d["Results"]["series"]:
    if not s["data"]:
        continue
    pts = sorted((r["year"] + r["period"], float(r["value"])) for r in s["data"])
    S[s["seriesID"]] = pts
lane = ["WPU1322", "WPU1331", "WPU1332", "WPU1333", "WPU1334", "WPU1335"]
print("[PPI] RL-CON-03 family (R6 5.1):", lane)
mm = {}
for k in lane:
    v = [x[1] for x in S[k]]
    mm[k] = [math.log(v[t] / v[t - 1]) for t in range(1, len(v))]
    small = sum(1 for x in mm[k] if abs(x) < 0.001)
    big = [(S[k][t + 1][0], round(100 * x, 2)) for t, x in enumerate(mm[k]) if abs(x) >= 0.01]
    print("  %-8s n_mm=%d  SD(m/m)=%.4f  |m/m|<0.1%%: %d/%d  lag1=%.2f  moves>=1%%: %s" % (
        k, len(mm[k]), math.sqrt(sum((x - mean(mm[k])) ** 2 for x in mm[k]) / (len(mm[k]) - 1)), small, len(mm[k]), lag1(mm[k]), big))
pairs = []
for i in range(len(lane)):
    for j in range(i + 1, len(lane)):
        c = corr(mm[lane[i]], mm[lane[j]])
        pairs.append(c)
        print("    corr(%s,%s)=%.2f" % (lane[i], lane[j], c))
print("  mean pairwise corr of m/m changes (6 series, 21 months) = %.3f" % mean(pairs))
# standardized ICC: standardize each series then ICC with months as clusters
Z = {}
for k in lane:
    m = mean(mm[k]); sd = math.sqrt(sum((x - m) ** 2 for x in mm[k]) / (len(mm[k]) - 1)); Z[k] = [(x - m) / sd for x in mm[k]]
M = [[Z[k][t] for k in lane] for t in range(len(Z[lane[0]]))]
print("  ICC of standardized m/m changes, months as clusters = %.3f" % icc(M))
print("  near-duplicate check: corr(WPU1322, PCU327310327310) m/m = %.3f" % corr(mm["WPU1322"], [math.log(S["PCU327310327310"][t][1] / S["PCU327310327310"][t - 1][1]) for t in range(1, len(S["PCU327310327310"]))]))
print("  near-duplicate check: corr(WPU1333, PCU327320327320) m/m = %.3f" % corr(mm["WPU1333"], [math.log(S["PCU327320327320"][t][1] / S["PCU327320327320"][t - 1][1]) for t in range(1, len(S["PCU327320327320"]))]))
# month-of-year concentration of variance for cement WPU1322 and ready-mix WPU1333
for k in ("WPU1322", "WPU1333"):
    tot = sum(x * x for x in mm[k])
    jan = sum(x * x for t, x in enumerate(mm[k]) if S[k][t + 1][0].endswith("M01") or S[k][t + 1][0].endswith("M04"))
    print("  %s share of sum of squared m/m in Jan+Apr months: %.2f" % (k, jan / tot))

with open(sys.argv[2], "rb") as f:
    sc = json.loads(f.read().decode("utf-8"))
V = {}
for item in sc:
    o = item["object"]
    V[o["vectorId"]] = [(p["refPer"], p["value"], p["releaseTime"]) for p in o["vectorDataPoint"]]
print("\n[StatCan 23-10-0216] vectors:", list(V))
east = V[783548]; west = V[783691]
# y/y for Oct 2025..Sep 2026 (12 months) using 2024-10..2025-09 as base
ye = [math.log(east[t + 12][1] / east[t][1]) for t in range(12)]
yw = [math.log(west[t + 12][1] / west[t][1]) for t in range(12)]
print("  y/y log, East:", " ".join("%+.2f" % x for x in ye))
print("  y/y log, West:", " ".join("%+.2f" % x for x in yw))
print("  corr(East, West) y/y over 12 months = %.3f; lag1 East %.2f West %.2f" % (corr(ye, yw), lag1(ye), lag1(yw)))
print("  SD y/y East %.3f West %.3f" % (math.sqrt(sum((x - mean(ye)) ** 2 for x in ye) / 11), math.sqrt(sum((x - mean(yw)) ** 2 for x in yw) / 11)))
rel = {}
for v in V.values():
    for p in v:
        rel.setdefault(p[2], set()).add(p[0][:7])
print("  releaseTime -> reference months:", {k: (min(v), max(v), len(v)) for k, v in rel.items()})
