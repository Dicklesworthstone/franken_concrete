#!/usr/bin/env python3
"""GATE-QC-RECOMP-01, M0 toy review capsule (plan P3B §20.3, §20.14; IR-18, IR-21, IR-22; GPR D01, EM-01, EM-03).

Run: python3 -I -S tools/recomp/qc_recomp.py            (standard library only; deterministic)

Every margin optimum and break-even derived under the superseded linear chain is first reproduced from its source
model (the superseded_chain flag), to its printed rounding. The same number is then recomputed under the corrected
contract's toy exposure algebra (IR-21 maturity ToyFixture, so M0 does not wait for P4's production contract) and
given a status: changed, survived or unsupported.

The superseded chain priced every trigger as one event class at C (investigation and cores), with fresh postings per
act: E[events] = (N - 2) * P(3-test average < f'c) + N * P(test < f'c - 500).

The corrected contract's toy (P3B §20.3, §20.9):
- a failing average of three is a StrengthTrendNonconformance carrying process correction; a single test below
  f'c - 500 is an IndividualTestDeficiency opening an investigation (FX-QC-BRANCH-01, -02);
- one QualityCase per trigger episode: a run of failing windows that share tests (windows j and j + 1 or j + 2) is
  one trend nonconformance and one exposure (FX-QC-BRANCH-04, FX-EXPO-CHAIN-01);
- low breaks of one project's claim remeasure one investigation exposure (FX-EXPO-CLAIM-01); two projects keep two
  (FX-EXPO-PROJ-01);
- investigation is priced at the old event price C; process correction at r * C. The families' costs are sealed and
  elicited (OPEN-QUAL-1), so r is a declared toy grid R_GRID, not a registered value.
- expected counts are exact: the windows of one project are jointly normal (a project random effect with variance
  share ICC), and an episode starts at window j when F_j holds and F_{j-1}, F_{j-2} do not; the bivariate and
  trivariate normal probabilities are Gauss-Legendre quadratures.

Status rules. survived: the corrected value equals the printed one at its printed rounding, or the number does not
depend on the consequence chain. changed: it differs for every r in R_GRID. unsupported: it cannot be recomputed in
this toy. All nine scope items of P3B §20.14 are built: (1) the M* table and 310 psi per decade, (2) the break-even,
(3) the rationalizing costs, (4) the gate-binding optima, (5) the outcome-gate margins, (6) KILL-QUAL-1's flip
margin, (7) P4's toy optima, (8) the EM-24 ranges under registered dependence, (9) the 30-test failure
probabilities under lab bias and AR(1).

Output: human-readable sections, then one machine line per number:
  ITEM<TAB>id<TAB>printed<TAB>superseded<TAB>reproduced<TAB>corrected<TAB>status
"""

import math
import random
import sys

FC = 4000.0
COST = (170.0 / 2204.62) / 8.0                     # $ per psi per yd3 (E247, E248)
YD3_PER_TEST = 150.0
SEED = 20261128
R_GRID = (0.5, 0.25, 0.1)                          # DESIGN toy: process correction / investigation price

ITEMS = []
CHECKS = []


def item(iid, printed, superseded, reproduced, corrected, status):
    shown = "n/a" if status == "pending" else ("yes" if reproduced else "NO")
    ITEMS.append((iid, printed, superseded, shown, corrected, status))


def check(name, ok):
    CHECKS.append((name, ok))


def Phi(x):
    return 0.5 * math.erfc(-x / math.sqrt(2.0))


def phi(x):
    return math.exp(-0.5 * x * x) / math.sqrt(2.0 * math.pi)


def fcr_margin(s):
    return max(FC + 1.34 * s, FC + 2.33 * s - 500.0) - FC


# ---------------------------------------------------------------- Gauss-Legendre quadrature (stdlib)
def _legendre(n):
    nodes, weights = [], []
    for i in range(1, n + 1):
        x = math.cos(math.pi * (i - 0.25) / (n + 0.5))
        for _ in range(100):
            p0, p1 = 1.0, x
            for k in range(2, n + 1):
                p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
            dp = n * (x * p1 - p0) / (x * x - 1.0)
            dx = p1 / dp
            x -= dx
            if abs(dx) < 1e-15:
                break
        nodes.append(x)
        weights.append(2.0 / ((1.0 - x * x) * dp * dp))
    return nodes, weights


GL_X, GL_W = _legendre(48)
LOW = -9.0


def integrate(f, a, b):
    if b <= a:
        return 0.0
    h, m = 0.5 * (b - a), 0.5 * (a + b)
    return h * sum(w * f(m + h * x) for x, w in zip(GL_X, GL_W))


def phi2(h, k, rho):
    """P(Z1 < h, Z2 < k) for a standard bivariate normal with correlation rho."""
    if abs(rho) < 1e-15:
        return Phi(h) * Phi(k)
    c = math.sqrt(1.0 - rho * rho)
    return integrate(lambda x: phi(x) * Phi((k - rho * x) / c), min(LOW, h - 1.0), h)


def phi3_band(h, r1, r2):
    """P(Z1 < h, Z2 < h, Z3 < h) with corr(Z1,Z2) = corr(Z2,Z3) = r1 and corr(Z1,Z3) = r2 (condition on Z2)."""
    c = math.sqrt(1.0 - r1 * r1)
    rc = (r2 - r1 * r1) / (1.0 - r1 * r1)
    return integrate(lambda y: phi(y) * phi2((h - r1 * y) / c, (h - r1 * y) / c, rc), min(LOW, h - 1.0), h)


# ---------------------------------------------------------------- the two expected-count laws
def superseded_events(m, s, n, icc=0.0):
    """The superseded chain: every failing window and every low test is one event priced at C."""
    sw = math.sqrt(icc * s * s + (1.0 - icc) * s * s / 3.0)
    return (n - 2) * Phi(-m / sw) + n * Phi(-(m + 500.0) / s)


def p_any_individual(m, s, n, icc=0.0):
    """P(at least one test < f'c - 500 in a project): one investigation exposure, remeasured by later low tests."""
    if icc == 0.0:
        return 1.0 - (1.0 - Phi(-(m + 500.0) / s)) ** n
    su, se = math.sqrt(icc) * s, math.sqrt(1.0 - icc) * s
    return 1.0 - integrate(lambda t: phi(t) * (1.0 - Phi((-(m + 500.0) - su * t) / se)) ** n, -9.0, 9.0)


def trend_episodes(m, s, n, icc=0.0):
    """E[# trend episodes]: runs of failing windows that share tests, one exposure each."""
    v = icc * s * s + (1.0 - icc) * s * s / 3.0
    c1 = icc * s * s + (1.0 - icc) * s * s * 2.0 / 9.0
    c2 = icc * s * s + (1.0 - icc) * s * s / 9.0
    r1, r2 = c1 / v, c2 / v
    h = -m / math.sqrt(v)
    p1 = Phi(h)
    p12 = phi2(h, h, r1)
    p13 = phi2(h, h, r2)
    p123 = phi3_band(h, r1, r2)
    windows = n - 2
    start_first, start_second = p1, p1 - p12
    start_later = p1 - p12 - p13 + p123
    return start_first + start_second + (windows - 2) * start_later


def corrected_cost(m, s, n, icc, r):
    """Expected consequence count in units of C: investigation exposures + r * trend episodes."""
    return p_any_individual(m, s, n, icc) + r * trend_episodes(m, s, n, icc)


def argmin_int(f, lo, hi):
    """Integer argmin of a unimodal f on [lo, hi): golden section, then an exact scan around it."""
    a, b = float(lo), float(hi)
    g = (math.sqrt(5.0) - 1.0) / 2.0
    x1, x2 = b - g * (b - a), a + g * (b - a)
    f1, f2 = f(x1), f(x2)
    while b - a > 20.0:
        if f1 <= f2:
            b, x2, f2 = x2, x1, f1
            x1 = b - g * (b - a)
            f1 = f(x1)
        else:
            a, x1, f1 = x1, x2, f2
            x2 = a + g * (b - a)
            f2 = f(x2)
    start = max(lo, int(math.floor(a)) - 5)
    stop = min(hi, int(math.ceil(b)) + 6)
    best = None
    m = float(start)
    while m < stop:
        c = f(m)
        if best is None or c < best[1]:
            best = (m, c)
        m += 1.0
    return best[0]


def scan_min(f, lo, hi, step=1.0):
    """The superseded scripts' exhaustive grid argmin."""
    best = None
    m = lo
    while m < hi:
        c = f(m)
        if best is None or c < best[1]:
            best = (m, c)
        m += step
    return best[0]


def gamma_p(a, x):
    """Regularized lower incomplete gamma P(a, x)."""
    if x <= 0.0:
        return 0.0
    if x < a + 1.0:
        term = total = 1.0 / a
        k = a
        while abs(term) > 1e-17 * abs(total):
            k += 1.0
            term *= x / k
            total += term
        return total * math.exp(-x + a * math.log(x) - math.lgamma(a))
    b = x + 1.0 - a
    c, d = 1.0 / 1e-300, 1.0 / b
    h = d
    i = 1
    while True:
        an = -i * (i - a)
        b += 2.0
        d = an * d + b
        d = 1e-300 if abs(d) < 1e-300 else d
        c = b + an / c
        c = 1e-300 if abs(c) < 1e-300 else c
        d = 1.0 / d
        delta = d * c
        h *= delta
        if abs(delta - 1.0) < 1e-16:
            break
        i += 1
    return 1.0 - h * math.exp(-x + a * math.log(x) - math.lgamma(a))


def chi2_quantile(p, df):
    lo, hi = 0.0, 10.0 * df + 100.0
    for _ in range(200):
        mid = 0.5 * (lo + hi)
        if gamma_p(df / 2.0, mid / 2.0) < p:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def draw_project(rng, n, dependence):
    """One project's standardized tests (marginal variance 1): i.i.d., ('icc', rho) in clusters of 10, or
    ('ar1', phi)."""
    kind, val = dependence
    if kind == "iid":
        return [rng.gauss(0.0, 1.0) for _ in range(n)]
    if kind == "icc":
        out = []
        for start in range(0, n, 10):
            u = rng.gauss(0.0, 1.0) * math.sqrt(val)
            out.extend(u + rng.gauss(0.0, 1.0) * math.sqrt(1.0 - val) for _ in range(min(10, n - start)))
        return out
    z = [rng.gauss(0.0, 1.0)]
    for _ in range(n - 1):
        z.append(val * z[-1] + math.sqrt(1.0 - val * val) * rng.gauss(0.0, 1.0))
    return z


def thresholds(z, s):
    """The margins below which one project's tests trigger: (individual, trend window, either)."""
    ti = max(-500.0 - s * x for x in z)
    tw = max(-s * (z[k] + z[k - 1] + z[k - 2]) / 3.0 for k in range(2, len(z)))
    return ti, tw, max(ti, tw)


def share_above(sorted_values, m):
    """Fraction of values strictly above m."""
    lo, hi = 0, len(sorted_values)
    while lo < hi:
        mid = (lo + hi) // 2
        if sorted_values[mid] <= m:
            lo = mid + 1
        else:
            hi = mid
    return (len(sorted_values) - lo) / len(sorted_values)


def fmt_r(values, floor_at=None):
    """Values over R_GRID; a value at the search's lower bound is marked, since it is a boundary, not an interior
    optimum."""
    return " / ".join(f"{v:,.0f}" + (" (search floor)" if floor_at is not None and v <= floor_at else "")
                      for v in values)


# ---------------------------------------------------------------- fixtures inside the recompute
def toy_triggers(tests, fc=FC):
    """Typed triggers of one project's ordered tests: (trend episodes, individual deficiencies)."""
    failing = [j for j in range(2, len(tests)) if (tests[j] + tests[j - 1] + tests[j - 2]) / 3.0 < fc]
    episodes = 0
    last = None
    for j in failing:
        if last is None or j - last > 2:
            episodes += 1
        last = j
    individual = sum(1 for t in tests if t < fc - 500.0)
    return episodes, individual


def toy_investigation(determination):
    """FX-QC-BRANCH-03's branch: a calculation-supported determination that adequacy is not significantly reduced
    closes the investigation; cores are one conditional branch, never compulsory."""
    if determination == "calc-adequate":
        return "closed", 0
    if determination == "reduced-adequacy":
        return "cores", 3
    return "open", 0


class ToyBook:
    """The capsule's own exposure algebra: one exposure per key, recognized once and remeasured after."""

    def __init__(self):
        self.exposures = {}

    def recognize(self, key, value):
        if key in self.exposures:
            return False                                   # a second recognition would double count
        self.exposures[key] = [value]
        return True

    def remeasure(self, key, value):
        self.exposures[key].append(value)


def fixtures():
    e, i = toy_triggers([3950.0, 3950.0, 3950.0])
    check("FX-QC-BRANCH-01: three tests at 3,950 on f'c 4,000 give one trend nonconformance (process correction), "
          "no investigation", (e, i) == (1, 0))
    e, i = toy_triggers([4400.0, 3499.0, 4400.0])
    check("FX-QC-BRANCH-02: one test at 3,499 gives an investigation and no trend nonconformance", (e, i) == (0, 1))
    e, i = toy_triggers([4300.0, 3900.0, 3900.0, 3900.0, 3900.0, 4300.0, 4300.0])
    check("FX-QC-BRANCH-04: four failing windows sharing tests are one trend nonconformance, one exposure",
          (e, i) == (1, 0))
    e1, _ = toy_triggers([3800.0, 3800.0, 3800.0, 4600.0, 4600.0, 4600.0, 3800.0, 3800.0, 3800.0])
    check("FX-QC-BRANCH-04 (separate): failing windows with no shared test are two episodes", e1 == 2)
    state, cores = toy_investigation("calc-adequate")
    check("FX-QC-BRANCH-03: a calculation-supported adequacy determination closes the investigation with no core",
          (state, cores) == ("closed", 0) and toy_investigation("reduced-adequacy")[0] == "cores")
    book = ToyBook()
    key = ("project P-1, element E-1", "remediation", "2026-Q4", "customer K")
    book.recognize(key, 1.0)
    for value in (1.1, 1.2, 1.4, 1.5, 1.6):              # batch, dispatch, field water, test plan, investigation
        book.remeasure(key, value)
    again = book.recognize(key, 9.9)
    check("FX-EXPO-CHAIN-01 (toy): commit then batch, dispatch, field water, test plan and investigation give one "
          "remediation exposure with five remeasurements; recognizing it again is refused",
          len(book.exposures) == 1 and len(book.exposures[key]) == 6 and not again)
    # FX-EXPO-CLAIM-01 and -PROJ-01 on the toy: per project, any number of low tests is one investigation exposure.
    one = 1 if toy_triggers([3400.0, 4600.0, 3450.0])[1] > 0 else 0
    two = sum(1 if toy_triggers(p)[1] > 0 else 0 for p in ([3400.0, 4600.0, 4600.0], [3450.0, 4600.0, 4600.0]))
    check("FX-EXPO-CLAIM-01 / -PROJ-01 (toy): two low breaks of one project are one investigation exposure; one low "
          "break in each of two projects is two", (one, two) == (1, 2))
    # The exact episode law against a seeded Monte Carlo of the same toy.
    rng = random.Random(SEED + 1)
    trials, n, s, m = 40_000, 30, 512.0, 0.0
    tot = 0
    for _ in range(trials):
        tests = [FC + m + s * rng.gauss(0.0, 1.0) for _ in range(n)]
        tot += toy_triggers(tests)[0]
    mc = tot / trials
    exact = trend_episodes(m, s, n)
    check(f"trend-episode law at mean f'c, s 512, N 30: exact {exact:.4f} vs seeded Monte Carlo {mc:.4f} "
          "(40,000 projects; within 2%)", abs(mc - exact) <= 0.02 * exact)


# ---------------------------------------------------------------- the recompute
def main():
    flag = "superseded_chain"
    print(f"GATE-QC-RECOMP-01 M0 toy capsule; reproduction under the {flag} flag, then the corrected contract")
    print(f"toy process-correction price ratios r (DESIGN, OPEN-QUAL-1): {', '.join(str(r) for r in R_GRID)}")
    print("corrected values are toy magnitudes: investigation priced once per project at C however many low breaks,")
    print("process correction at r * C per trend episode; their direction is the finding, their size is fixed at M1")
    print("from ACC-CONSEQ-F (Micro-Drum-01)")
    fixtures()

    # Chain-independent inputs, recomputed.
    item("margin-cost", "$0.00964/psi/yd3", f"${COST:.5f}", f"{COST:.5f}" == "0.00964", "chain-independent",
         "survived")
    floors = [fcr_margin(s) for s in (412.0, 512.0, 700.0)]
    item("fcr-floors", "552.08 / 692.96 / 1,131", " / ".join(f"{x:,.2f}" for x in floors),
         [round(x, 2) for x in floors] == [552.08, 692.96, 1131.0], "chain-independent (conduct gate)", "survived")
    nrmca = 0.37 * 4121.0
    season = 640_000.0 * 4.0 / 52.0
    extra = season * (nrmca - floors[1]) * COST
    item("season-spend", "$394,717", f"${extra:,.0f}", f"{extra:,.0f}" == "394,717", "chain-independent",
         "survived")

    # (1) The §20.3 M* table and ≈ 310 psi per decade (B6 T1b, X7 ICC), N 30, s 512, floor at f'cr.
    n, s, vol = 30, 512.0, 30 * YD3_PER_TEST
    floor = floors[1]
    printed = {(1e4, 0.0): 693, (1e4, 0.1): 718, (1e4, 0.2): 752, (1e4, 0.3): 783,
               (1e5, 0.0): 1003, (1e5, 0.1): 1045, (1e5, 0.2): 1091, (1e5, 0.3): 1137,
               (1e6, 0.0): 1322, (1e6, 0.1): 1340, (1e6, 0.2): 1373, (1e6, 0.3): 1418}
    print("\n(1) M* (psi) on the conduct-feasible set, f'c 4,000, s 512, N 30, by C per event and ICC")
    print("    C       ICC   printed  superseded   corrected r=0.5 / 0.25 / 0.1   gate binds (corrected, all r)")
    corrected_table = {}
    binds_old, binds_new = 0, 0
    for (c, icc), want in printed.items():
        old = scan_min(lambda m: COST * m * vol + c * superseded_events(m, s, n, icc), floor, 3000.0)
        new = [argmin_int(lambda m: COST * m * vol + c * corrected_cost(m, s, n, icc, r), int(math.ceil(floor)),
                          3000) for r in R_GRID]
        new = [max(x, floor) for x in new]
        corrected_table[(c, icc)] = new
        binds_old += old <= floor + 0.5
        binds_new += all(x <= floor + 0.5 for x in new)
        row_binds = all(x <= floor + 0.5 for x in new)
        print(f"  {c:>9,.0f}  {icc:.1f}  {want:7,d}  {old:10,.0f}   {fmt_r(new):>28}   {row_binds}")
        status = "changed" if all(round(x) != want for x in new) else "survived"
        item(f"M*[C={c:.0e},ICC={icc}]", f"{want:,}", f"{old:,.0f}", round(old) == want,
             f"{fmt_r(new)} (r={'/'.join(str(r) for r in R_GRID)})", status)
    print(f"  cells where the f'cr floor binds: superseded {binds_old}/12, corrected (every r) {binds_new}/12")
    holds = all(all(x <= printed[k] for x in v) for k, v in corrected_table.items()) and binds_new >= binds_old
    item("hypothesis-20.3", "each optimum falls; the gate binds in at least as many cells (HYPOTHESIS)",
         f"floor binds in {binds_old}/12", True, f"floor binds in {binds_new}/12 for every r; every optimum "
         f"falls or stays: {holds}", "survived (supported in the toy)" if holds else "changed (refuted in the toy)")
    slope_old = (1003 - 693)
    slope_new = [corrected_table[(1e5, 0.0)][i] - corrected_table[(1e4, 0.0)][i] for i in range(len(R_GRID))]
    item("psi-per-decade", "≈ 310", f"{slope_old}", slope_old == 310, f"{fmt_r(slope_new)} (C $10^4 -> $10^5, ICC 0)",
         "changed" if all(abs(x - 310) > 5 for x in slope_new) else "survived")
    # One-for-one with lab bias b: structural (b shifts every observed test), so it survives under any chain.
    c, r = 1e5, R_GRID[0]
    m0 = argmin_int(lambda m: COST * m * vol + c * corrected_cost(m, s, n, 0.0, r), 0, 3000)
    m250 = argmin_int(lambda m: COST * m * vol + c * corrected_cost(m - 250.0, s, n, 0.0, r), 0, 3500)
    item("bias-one-for-one", "M* moves one-for-one with b", "structural", True,
         f"corrected M*(b=250) - M*(b=0) = {m250 - m0:.0f} psi at C $10^5, r {r}",
         "survived" if abs((m250 - m0) - 250.0) <= 1.0 else "changed")

    # (2) The ≈ $64k break-even (B6 T1d): the C at which the season's expected consequence savings of 1,525 psi over
    # the floor equal its extra cementitious spend.
    ev_f, ev_o = superseded_events(floor, s, n), superseded_events(nrmca, s, n)
    be_old = extra / ((ev_f - ev_o) * season / vol)
    be_new = []
    for r in R_GRID:
        d = (corrected_cost(floor, s, n, 0.0, r) - corrected_cost(nrmca, s, n, 0.0, r)) * season / vol
        be_new.append(extra / d)
    item("break-even", "≈ $64k", f"${be_old:,.0f}", round(be_old / 1000.0) == 64, f"${fmt_r(be_new)}",
         "changed" if all(abs(x - 64_000) > 500 for x in be_new) else "survived")

    # (3) The rationalizing costs at 1,525 psi (B6 T1c): C making 1,525 first-order optimal.
    def implied(g, b):
        h = 0.5
        d = (g(nrmca - b + h) - g(nrmca - b - h)) / (2.0 * h)
        return COST * vol / (-d)

    for b, want in ((0.0, "$4.59M"), (250.0, "$712k"), (500.0, "$117k")):
        old = implied(lambda m: superseded_events(m, s, n), b)
        shown_old = f"${old / 1e6:.2f}M" if old >= 1e6 else f"${old / 1e3:.0f}k"
        new = [implied(lambda m, r=r: corrected_cost(m, s, n, 0.0, r), b) for r in R_GRID]
        item(f"rationalizing-C[b={b:.0f}]", want, shown_old, shown_old == want, f"${fmt_r(new)}",
             "changed" if all(abs(x - old) > 0.005 * old for x in new) else "survived")

    # (4) The gate-binding optima 1,075 / 450 / 550 psi (B3 S7: stdlib Monte Carlo, 3,000 x 100 tests, CRN, 25-psi
    # grid, events per test). Replays S7's random sequence: Z30 is drawn first, then Z100.
    rng = random.Random(SEED)
    for _ in range(3000 * 30):
        rng.gauss(0.0, 1.0)
    z100 = [[rng.gauss(0.0, 1.0) for _ in range(100)] for _ in range(3000)]
    grid = list(range(0, 2001, 25))
    cost_test = COST * YD3_PER_TEST

    def s7_events(s_):
        th = []
        for row in z100:
            for k in range(100):
                t = -500.0 - s_ * row[k]
                if k >= 2:
                    t = max(t, -s_ * (row[k] + row[k - 1] + row[k - 2]) / 3.0)
                th.append(t)
        th.sort()
        total = len(th)
        out = {}
        j = 0
        for mg in grid:                                  # events where threshold > margin, i.e. x < limit
            while j < total and th[j] <= mg:
                j += 1
            out[mg] = (total - j) / total
        return out

    for s_, c_, want, fl in ((700.0, 20_000.0, 1075, floors[2]), (412.0, 5_000.0, 450, floors[0]),
                             (512.0, 5_000.0, 550, floors[1])):
        ev = s7_events(s_)
        old = min(grid, key=lambda mg: cost_test * mg + c_ * ev[mg])
        new = [argmin_int(lambda m, r=r: COST * m * 100 * YD3_PER_TEST + c_ * corrected_cost(m, s_, 100, 0.0, r),
                          0, 3000) for r in R_GRID]
        binds = all(x < fl for x in new)
        item(f"S7-opt[s={s_:.0f},C={c_:.0f}]", f"{want:,}", f"{old:,}", old == want,
             f"{fmt_r(new, 0)}; below the floor {fl:,.2f} for every r: {binds}",
             "changed (the gate still binds)" if binds else "changed (the gate no longer binds)")

    # (5) The outcome-gate margins ≈ 1,594 / 1,726 psi (B6 T1a, X6 grid correction). Not a consequence-chain number:
    # the smallest margin with P(all K projects pass) >= 0.95. B6 drew with numpy; this capsule uses a stdlib Monte
    # Carlo with the same N, trial count and seed, so it reproduces within Monte Carlo tolerance, not bit for bit.
    rng = random.Random(SEED)
    trials = 400_000
    need, need_i, need_w = [], [], []
    for _ in range(trials):
        ti, tw, t_ = thresholds([rng.gauss(0.0, 1.0) for _ in range(30)], 512.0)
        need.append(t_)
        need_i.append(ti)
        need_w.append(tw)
    need.sort()
    need_i.sort()
    need_w.sort()
    for k_, want in ((80, 1594), (242, 1726)):
        p_star = 1.0 - 0.95 ** (1.0 / k_)
        idx = int(math.ceil((1.0 - p_star) * trials)) - 1
        got = need[idx]
        item(f"gate-min-margin[K={k_}]", f"≈ {want:,}", f"{got:,.0f} (stdlib MC, ±25)", abs(got - want) <= 25,
             "not a consequence-chain number (outcome gate, retired by R-01)", "survived")

    # (7) P4 §27.9's toy optima 444 / 686 / 882 psi (C089: rule B, per-test events, no floor, 1-psi grid).
    def t2_rate(m):
        return Phi((-500.0 - m) / 512.0) + Phi(-m / (512.0 / math.sqrt(3.0)))

    for c_, want in ((2_500.0, 444), (10_000.0, 686), (40_000.0, 882)):
        old = scan_min(lambda m: COST * m + t2_rate(m) * c_ / YD3_PER_TEST, 0.0, 2501.0)
        new = [argmin_int(lambda m, r=r: COST * m * vol + c_ * corrected_cost(m, 512.0, n, 0.0, r), 0, 2501)
               for r in R_GRID]
        item(f"P4-toy-opt[C={c_:.0f}]", f"{want:,}", f"{old:,.0f}", round(old) == want, f"{fmt_r(new, 0)} (N 30)",
             "changed" if all(round(x) != want for x in new) else "survived")

    # (6) KILL-QUAL-1's flip margin: the C per event above which 1,525 psi beats the f'cr floor (its DecisionCard's
    # flip point; "flips upward above $64k" is the stylized example), per registered ICC member and chain.
    def flip_c(g):
        return extra / ((g(floor) - g(nrmca)) * season / vol)

    olds, news = [], []
    for icc in (0.0, 0.1, 0.2, 0.3):
        olds.append(flip_c(lambda m, icc=icc: superseded_events(m, s, n, icc)))
        news.append([flip_c(lambda m, icc=icc, r=r: corrected_cost(m, s, n, icc, r)) for r in R_GRID])
    shown_new = "; ".join(f"ICC {icc}: ${fmt_r(v)}" for icc, v in zip((0.0, 0.1, 0.2, 0.3), news))
    item("KILL-QUAL-1-flip", "flips upward above $64k per event (ICC 0)",
         "$" + " / ".join(f"{v:,.0f}" for v in olds) + " (ICC 0 / 0.1 / 0.2 / 0.3)", round(olds[0] / 1000.0) == 64,
         shown_new + " (r=0.5/0.25/0.1)",
         "changed" if all(all(abs(x - o) > 0.005 * o for x in v) for o, v in zip(olds, news)) else "survived")

    # (8) The EM-24 ranges: s from 30 tests. Confidence set for sigma given s = 512, and the sampling interval of s
    # given sigma = 512, each with its governing margin and cement range (8 psi per lb), i.i.d. (chi-square, df 29)
    # and under registered dependence (ICC 0.1 / 0.2 / 0.3 in clusters of 10; AR(1) phi 0.3 / 0.5), by quantiles of
    # s / sigma.
    def margin_of(sd):
        return fcr_margin(sd)

    def ranges(q_lo, q_hi):
        ci = (512.0 / q_hi, 512.0 / q_lo)
        samp = (512.0 * q_lo, 512.0 * q_hi)
        m_ci = (margin_of(ci[0]), margin_of(ci[1]))
        m_samp = (margin_of(samp[0]), margin_of(samp[1]))
        return ci, m_ci, samp, m_samp

    q05, q95 = math.sqrt(chi2_quantile(0.05, 29) / 29.0), math.sqrt(chi2_quantile(0.95, 29) / 29.0)
    ci, m_ci, samp, m_samp = ranges(q05, q95)
    lb = lambda m: (m - floor) / 8.0                       # noqa: E731 - cement lb/yd3 relative to the floor
    shown_ci = (f"{ci[0]:.2f}-{ci[1]:.2f}; margin {m_ci[0]:.2f}-{m_ci[1]:.2f}; cement {lb(m_ci[0]):+.1f} to "
                f"{lb(m_ci[1]):+.1f}")
    shown_samp = (f"{samp[0]:.2f}-{samp[1]:.2f}; margin {m_samp[0]:.2f}-{m_samp[1]:.2f}; cement "
                  f"{lb(m_samp[0]):+.1f} to {lb(m_samp[1]):+.1f}")
    rng = random.Random(SEED + 2)
    dep_ci, dep_samp = [], []
    for dep in (("icc", 0.1), ("icc", 0.2), ("icc", 0.3), ("ar1", 0.3), ("ar1", 0.5)):
        ratios = []
        for _ in range(100_000):
            z = draw_project(rng, 30, dep)
            mu = sum(z) / 30.0
            ratios.append(math.sqrt(sum((x - mu) ** 2 for x in z) / 29.0))
        ratios.sort()
        d_ci, d_mci, d_samp, d_msamp = ranges(ratios[int(0.05 * len(ratios))], ratios[int(0.95 * len(ratios))])
        label = f"{'ICC' if dep[0] == 'icc' else 'AR(1)'} {dep[1]}"
        dep_ci.append(f"{label}: {d_ci[0]:.0f}-{d_ci[1]:.0f}, cement {lb(d_mci[0]):+.1f} to {lb(d_mci[1]):+.1f}")
        dep_samp.append(f"{label}: {d_samp[0]:.0f}-{d_samp[1]:.0f}, cement {lb(d_msamp[0]):+.1f} to "
                        f"{lb(d_msamp[1]):+.1f}")
    want_ci = "422.65-655.21; margin 566.35-1026.64; cement -15.8 to +41.7"
    want_samp = "400.09-620.24; margin 536.12-945.15; cement -19.6 to +31.5"
    item("EM-24-sigma-CI", want_ci, shown_ci, shown_ci == want_ci, "; ".join(dep_ci) + " (Monte Carlo, 100,000 "
         "projects each)", "changed (widens and shifts under registered dependence)")
    item("EM-24-s-sampling", want_samp, shown_samp, shown_samp == want_samp, "; ".join(dep_samp),
         "changed (widens and shifts under registered dependence)")

    # (9) The §20.3 30-test failure probabilities (P(any trigger in 30 tests)) at f'c + 1.34s (686.08) and at the
    # governing f'cr (692.96), i.i.d. with lab bias 0 / -100 / -200 / -300 psi (item 5's 400,000 projects) and under
    # AR(1) phi 0.3 / 0.5 (100,000 projects each, seeded). A trigger probability does not depend on the consequence
    # chain, so it survives; the corrected contract reads it as two typed families, reported here as the split.
    k134 = 1.34 * 512.0
    ar_need = {}
    rng = random.Random(SEED + 3)
    for phi_ in (0.3, 0.5):
        vals = [thresholds(draw_project(rng, 30, ("ar1", phi_)), 512.0)[2] for _ in range(100_000)]
        vals.sort()
        ar_need[phi_] = vals
    for margin, label, want_bias, want_ar in ((k134, "f'c+1.34s", (35, 55, 74, 90), (43.8, 47.9)),
                                              (floor, "f'cr", (34, 53, 73, 89), (42, 47))):
        got_bias = [100.0 * share_above(need, margin - b) for b in (0.0, 100.0, 200.0, 300.0)]
        ok_bias = all(abs(g - w) <= 1.0 for g, w in zip(got_bias, want_bias))
        split = (f"trend {100.0 * share_above(need_w, margin):.1f}% / individual "
                 f"{100.0 * share_above(need_i, margin):.1f}% (i.i.d., bias 0)")
        item(f"30-test-p-bias[{label}]", " / ".join(f"{w}%" for w in want_bias) + " (bias 0/-100/-200/-300)",
             " / ".join(f"{g:.1f}%" for g in got_bias) + " (±1 point)", ok_bias, split,
             "survived (a trigger probability, not a consequence price)")
        got_ar = [100.0 * share_above(ar_need[p_], margin) for p_ in (0.3, 0.5)]
        ok_ar = all(abs(g - w) <= 1.5 for g, w in zip(got_ar, want_ar))
        item(f"30-test-p-AR1[{label}]", " / ".join(f"{w}%" for w in want_ar) + " (phi 0.3/0.5)",
             " / ".join(f"{g:.1f}%" for g in got_ar) + " (±1.5 points; the source ran 20,000 trials)", ok_ar,
             "unchanged by the chain", "survived (a trigger probability, not a consequence price)")

    print("\nfixtures inside the recompute")
    for name, ok in CHECKS:
        print(f"  {'ok ' if ok else 'FAIL'} {name}")
    print("\nitems")
    for row in ITEMS:
        print("ITEM\t" + "\t".join(str(x) for x in row))
    bad = [r for r in ITEMS if r[3] == "NO"] + [c for c in CHECKS if not c[1]]
    built = [r for r in ITEMS if r[5] != "pending"]
    print(f"\nreproduced {sum(1 for r in built if r[3] == 'yes')}/{len(built)}; fixtures "
          f"{sum(1 for _, ok in CHECKS if ok)}/{len(CHECKS)}; pending {sum(1 for r in ITEMS if r[5] == 'pending')}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
