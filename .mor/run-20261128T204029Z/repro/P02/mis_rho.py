"""Measure cross-district correlation, serial correlation and shipment/clinker dependence of
seasonal-naive forecast errors in the USGS MIS August 2026 workbook (one vintage, data through 2026-11-02).

Read-only; the xlsx is untrusted and parsed as XML only.
Usage: python3 -I mis_rho.py <mis-202608-cemen.xlsx>

Estimands (all DESCRIPTIVE, one vintage, 8 months of 2026 vs 2025):
  e[i,t] = ln(y_2026[i,t] / y_2025[i,t])  -- the seasonal-naive log error for district i, month t.
  rho_raw   : one-way ICC of e across districts within month (months as clusters).
  rho_dm    : same after removing each district's mean e (persistent district growth).
  phi       : pooled lag-1 autocorrelation of e within district (raw and district-demeaned).
  r_sc      : correlation of shipment error and clinker error in the same district-month.
Toy forecaster (NOT an agent; a reference to show loss-differential structure):
  f1[i,t] = y_2025[i,t] * (sum_{s<=t-2} y_2026[i,s]) / (sum_{s<=t-2} y_2025[i,s]),  t = Mar..Aug 2026
  d[i,t]  = e0^2 - e1^2 (squared log error, null minus toy). Report mean, SD, ICC and lag-1 autocorrelation.
"""
import sys, math, random, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from xlsx_dump import load, rows

LEAF = [6, 8, 9, 10, 13, 14, 15, 18, 19, 20, 21, 24, 26, 27, 28, 31, 32, 33, 34]


def getsheet(z, ss, sheets, name):
    for n, t in sheets:
        if n == name:
            return rows(z, ss, t)
    raise KeyError(name)


def series(R, cols):
    out = {}
    for r in LEAF:
        cells = dict(R.get(r, []))
        name = cells.get("A", "?")
        vals = []
        for c in cols:
            v = cells.get(c)
            try:
                vals.append(float(v))
            except (TypeError, ValueError):
                vals.append(None)
        out[r] = (name, vals)
    return out


def mean(x):
    return sum(x) / len(x)


def icc_oneway(M):
    """M: list of clusters (months), each a list of k values (districts). Exchangeable ICC (ANOVA)."""
    g = len(M); k = len(M[0])
    grand = mean([v for c in M for v in c])
    cm = [mean(c) for c in M]
    msb = k * sum((m - grand) ** 2 for m in cm) / (g - 1)
    msw = sum((v - cm[j]) ** 2 for j, c in enumerate(M) for v in c) / (g * (k - 1))
    return (msb - msw) / (msb + (k - 1) * msw), msb, msw


def lag1(panel):
    """panel: dict district -> list over time. Pooled lag-1 autocorrelation around each district's mean."""
    num = den = 0.0
    for v in panel.values():
        m = mean(v)
        dv = [x - m for x in v]
        num += sum(dv[t] * dv[t - 1] for t in range(1, len(dv)))
        den += sum(x * x for x in dv)
    return num / den


def lag1_pooled_grandmean(panel):
    allv = [x for v in panel.values() for x in v]
    m = mean(allv)
    num = den = 0.0
    for v in panel.values():
        dv = [x - m for x in v]
        num += sum(dv[t] * dv[t - 1] for t in range(1, len(dv)))
        den += sum(x * x for x in dv)
    return num / den


def corr(a, b):
    ma, mb = mean(a), mean(b)
    sa = math.sqrt(sum((x - ma) ** 2 for x in a)); sb = math.sqrt(sum((x - mb) ** 2 for x in b))
    return sum((x - ma) * (y - mb) for x, y in zip(a, b)) / (sa * sb)


def boot_icc(M, B=4000, seed=20261128, demean_cols=False):
    rng = random.Random(seed); g = len(M); out = []
    for _ in range(B):
        idx = [rng.randrange(g) for _ in range(g)]
        S = [M[j] for j in idx]
        if len(set(idx)) < 2:
            continue
        if demean_cols:
            k = len(S[0]); colm = [mean([S[j][i] for j in range(g)]) for i in range(k)]
            S = [[S[j][i] - colm[i] for i in range(k)] for j in range(g)]
        try:
            out.append(icc_oneway(S)[0])
        except ZeroDivisionError:
            pass
    out.sort()
    return out[int(0.05 * len(out))], out[int(0.5 * len(out))], out[int(0.95 * len(out))]


def main(path):
    z, ss, sheets = load(path)
    s26 = series(getsheet(z, ss, sheets, "T1AP1"), list("BCDEFGHI"))      # Jan-Aug 2026
    s25a = series(getsheet(z, ss, sheets, "T1AP2"), list("BCDEFGH"))      # Jan-Jul 2025
    s25b = series(getsheet(z, ss, sheets, "T1AP3"), list("BCDEF"))        # Aug-Dec 2025
    c26 = series(getsheet(z, ss, sheets, "T4P1"), list("BCDEFGHI"))
    c25a = series(getsheet(z, ss, sheets, "T4P2"), list("BCDEFGH"))
    c25b = series(getsheet(z, ss, sheets, "T4P3"), list("BCDEF"))
    ship = {}; clink = {}
    for r in LEAF:
        n = s26[r][0]
        y25 = s25a[r][1] + s25b[r][1]; y26 = s26[r][1]
        ship[r] = (n, y25, y26)
        cy25 = c25a[r][1] + c25b[r][1]; cy26 = c26[r][1]
        clink[r] = (c26[r][0], cy25, cy26)
    print("Shipment districts:", len(ship))
    # seasonal-naive log errors, Jan..Aug 2026
    E = {r: [math.log(ship[r][2][t] / ship[r][1][t]) for t in range(8)] for r in LEAF}
    months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"]
    M = [[E[r][t] for r in LEAF] for t in range(8)]
    icc_raw, msb, msw = icc_oneway(M)
    colm = {r: mean(E[r]) for r in LEAF}
    Mdm = [[E[r][t] - colm[r] for r in LEAF] for t in range(8)]
    icc_dm = icc_oneway(Mdm)[0]
    allv = [v for c in M for v in c]
    sd_all = math.sqrt(sum((v - mean(allv)) ** 2 for v in allv) / (len(allv) - 1))
    var_dist = sum((colm[r] - mean(allv)) ** 2 for r in LEAF) / (len(LEAF) - 1)
    print("\n[1] Seasonal-naive log error e = ln(y2026/y2025), 19 districts x 8 months")
    print("    month means:", " ".join("%s %+.3f" % (m, mean(c)) for m, c in zip(months, M)))
    print("    SD of e (all cells) = %.4f; SD of district means = %.4f" % (sd_all, math.sqrt(var_dist)))
    print("    rho_raw (ICC, months as clusters) = %.3f   [boot 5/50/95%%: %.3f %.3f %.3f]" % ((icc_raw,) + boot_icc(M)))
    print("    rho_dm  (district-demeaned)       = %.3f   [boot 5/50/95%%: %.3f %.3f %.3f]" % ((icc_dm,) + boot_icc(M, demean_cols=True)))
    print("    phi lag-1 within district: around district mean %.3f; around grand mean %.3f" % (lag1(E), lag1_pooled_grandmean(E)))
    # average pairwise correlation across districts over time (8 points each)
    pr = []
    for a in range(len(LEAF)):
        for b in range(a + 1, len(LEAF)):
            pr.append(corr(E[LEAF[a]], E[LEAF[b]]))
    pr.sort()
    print("    mean pairwise time-series corr across districts (8 pts each) = %.3f (median %.3f)" % (mean(pr), pr[len(pr)//2]))
    # Exclude Puerto Rico as a robustness check (small, island market)
    L2 = [r for r in LEAF if r != 20]
    M2 = [[E[r][t] for r in L2] for t in range(8)]
    print("    rho_raw excluding Puerto Rico = %.3f" % icc_oneway(M2)[0])
    # clinker
    CL = [r for r in LEAF if r != 20 and all(v is not None for v in clink[r][2])]
    EC = {r: [math.log(clink[r][2][t] / clink[r][1][t]) for t in range(8)] for r in CL}
    MC = [[EC[r][t] for r in CL] for t in range(8)]
    print("\n[2] Clinker (T4) seasonal-naive log error, %d districts x 8 months (PR withheld)" % len(CL))
    print("    rho_raw = %.3f; phi(dm) = %.3f" % (icc_oneway(MC)[0], lag1(EC)))
    # shipment vs clinker in same district-month. District groupings differ slightly (T4 row 34 adds Idaho).
    a = [E[r][t] for r in CL for t in range(8)]; b = [EC[r][t] for r in CL for t in range(8)]
    print("    corr(ship error, clinker error), same district-month, n=%d: %.3f" % (len(a), corr(a, b)))
    sdc = math.sqrt(sum((x - mean(b)) ** 2 for x in b) / (len(b) - 1))
    print("    SD of clinker e = %.4f vs shipments %.4f" % (sdc, sd_all))
    # national-level
    nat25 = [sum(ship[r][1][t] for r in LEAF) for t in range(8)]
    nat26 = [sum(ship[r][2][t] for r in LEAF) for t in range(8)]
    print("\n[3] National leaf-sum y/y log error by month:", " ".join("%+.3f" % math.log(b / a) for a, b in zip(nat25, nat26)))
    # toy forecaster, Mar..Aug 2026 (t index 2..7), uses months <= t-2 of 2026 and same months of 2025
    D = {}; E0 = {}; E1 = {}
    for r in LEAF:
        y25 = ship[r][1]; y26 = ship[r][2]
        D[r] = []; E0[r] = []; E1[r] = []
        for t in range(2, 8):
            ratio = sum(y26[:t - 1]) / sum(y25[:t - 1])
            f0 = y25[t]; f1 = y25[t] * ratio
            e0 = math.log(y26[t] / f0); e1 = math.log(y26[t] / f1)
            E0[r].append(e0); E1[r].append(e1); D[r].append(e0 * e0 - e1 * e1)
    allD = [x for v in D.values() for x in v]
    mD = mean(allD); sD = math.sqrt(sum((x - mD) ** 2 for x in allD) / (len(allD) - 1))
    MD = [[D[r][t] for r in LEAF] for t in range(6)]
    print("\n[4] Toy trailing-ratio forecaster vs seasonal naive, 19 districts x 6 months (Mar-Aug 2026)")
    print("    mean squared log error: null %.5f, toy %.5f" % (mean([x * x for v in E0.values() for x in v]), mean([x * x for v in E1.values() for x in v])))
    print("    loss differential d = e0^2 - e1^2: mean %.5f, SD %.5f, mean/SD = %.3f, cells %d" % (mD, sD, mD / sD, len(allD)))
    print("    ICC of d across districts within month = %.3f [boot 5/50/95%%: %.3f %.3f %.3f]" % ((icc_oneway(MD)[0],) + boot_icc(MD)))
    print("    lag-1 autocorrelation of d within district (dm) = %.3f; (grand mean) = %.3f" % (lag1(D), lag1_pooled_grandmean(D)))
    MAD = [[abs(E0[r][t]) - abs(E1[r][t]) for r in LEAF] for t in range(6)]
    print("    absolute-loss differential: ICC %.3f; lag-1 %.3f" % (icc_oneway(MAD)[0], lag1({r: [abs(E0[r][t]) - abs(E1[r][t]) for t in range(6)] for r in LEAF})))
    # month-by-district table for the record
    print("\n[5] e by district (Jan..Aug 2026):")
    for r in LEAF:
        print("    %-42s %s | mean %+.3f" % (ship[r][0][:42], " ".join("%+.3f" % x for x in E[r]), colm[r]))


if __name__ == "__main__":
    main(sys.argv[1])
