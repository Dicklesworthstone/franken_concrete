"""Recompute every number GPR P3C revisions introduce or change. Run: python3 -I numbers.py"""
from fractions import Fraction as F
import itertools


def pv(cf, r, t):
    return cf / (1 + r) ** t


def ann(r, n):
    return sum(1 / (1 + r) ** t for t in range(1, n + 1))


print('--- R13 DOE cohorts')
print('5-project awarded', 1275.9 / 1337.6 * 100, '6-project selected+awarded', 1275.9 / 1553.2 * 100)
print('1275.9 + 61.7 =', 1275.9 + 61.7, '; + 215.6 =', 1275.9 + 61.7 + 215.6)

print('--- R03 LIFO deferral (KAT-CON-05)')
reserve = 1_300_000 - 1_220_000
dt = reserve * 0.21
print('reserve', reserve, 'deferral', dt)
r = 0.08
for T in (4, 20):
    print(f'PV benefit, pay t=1, reverse t={T}:', round(dt * (1 / 1.08 - 1 / 1.08 ** T), 2))
print('omitted reversal (t=1 only):', round(dt / 1.08, 2), '; overstatement vs T=20:', round(dt / 1.08 ** 20, 2))
print('net of $1,500 implementation at t0 (T=4):', round(dt * (1 / 1.08 - 1 / 1.08 ** 4) - 1500, 2))
print('ADR-BOOKS-05 LB', 34553 - 1.96 * 16500 / 80 ** 0.5, 'share', 34553 / 83e6 * 100)

print('--- R04 covenant')
print(197 / 55.5, 197 / 60.3, 55.5 + 4.8)

print('--- R05 scope balances (price $185/yd3, retainage 10% ASSUMED)')
p = 185
inv = 60 * p; paid = 30 * p; ret = inv * 0.10
print('invoiced', inv, 'paid', paid, 'retainage', ret, 'open receivable ex-ret', inv - paid - ret, 'total open', inv - paid)
inv2 = 50 * p; ret2 = inv2 * 0.10
print('after reject: invoiced', inv2, 'retainage', ret2, 'open total', inv2 - paid, 'open ex-ret', inv2 - paid - ret2,
      'credit memo if pre-invoiced', 10 * p)

print('--- R06 reservation vs firm job')
firm, unc, fee, salv = 4000, 6000, 600, 1000
for pr in (0.5, 0.6):
    print(pr, 'reserve value', unc * pr + (1 - pr) * (fee + salv))
print('break-even fee+salvage', F(firm - fee - salv, unc - fee - salv), float(F(firm - fee - salv, unc - fee - salv)))
print('break-even salvage only', F(firm - salv, unc - salv), 'none', F(firm, unc))

print('--- R07 nested logit, N=4, s=0.25')
s, e_own, e_agg = 0.25, -3.22, -0.02
bp = -(e_own - s * e_agg) / (1 - s)
cross = bp * s + s * e_agg
print('beta*p', bp, 'cross elasticity each rival', cross, 'total change own+3 rivals (%)',
      s * e_own + 3 * s * cross, '=s*e_agg', s * e_agg)

print('--- R08 Cournot P=200-Q (GATE-FENCE-02)')
q = F(100, 3); P0 = 200 - 2 * q
q1 = F(200 - 180 + 100, 3); q2 = F(200 - 200 + 90, 3); print('cost cut', q1, q2, 200 - q1 - q2)
q1w = 25; q2f = q - F(1, 2) * (q - q1w); Pw = 200 - q1w - q2f
live = (Pw - 100) * q1w; Prep = 200 - q1w - q; rep = (Prep - 100) * q1w
print('withhold P', float(Pw), 'Q', float(q1w + q2f), 'vs Nash Q', float(2 * q), 'P', float(P0),
      'live', float(live), 'replay', float(rep), 'contrast', float(live - rep), 'pct', float((live - rep) / rep * 100))
# on one inverse demand curve sign(dP) = -sign(dQ)
print('--- R08 differencing: rank / unit-vector membership over rationals')


def row_space_contains(rows, v):
    # Gaussian elimination over Fractions: is v in span(rows)?
    m = [list(map(F, r)) for r in rows]
    def rank(mat):
        mat = [row[:] for row in mat]; rk = 0; cols = len(mat[0]) if mat else 0
        for c in range(cols):
            piv = next((i for i in range(rk, len(mat)) if mat[i][c] != 0), None)
            if piv is None:
                continue
            mat[rk], mat[piv] = mat[piv], mat[rk]
            for i in range(len(mat)):
                if i != rk and mat[i][c] != 0:
                    f = mat[i][c] / mat[rk][c]
                    mat[i] = [a - f * b for a, b in zip(mat[i], mat[rk])]
            rk += 1
        return rk
    return rank(m + [list(map(F, v))]) == rank(m) if m else False


n = 4
units = [[1 if j == i else 0 for j in range(n)] for i in range(n)]
A = [1, 1, 1, 1]; B = [0, 1, 1, 1]
print('two-cell: after A', [row_space_contains([A], u) for u in units], 'after A,B',
      [row_space_contains([A, B], u) for u in units])
subs = [[0 if j == i else 1 for j in range(n)] for i in range(n)]
for k in range(1, n + 1):
    print('3-subset queries', k, [row_space_contains(subs[:k], u) for u in units])
print('dominance (2,85%): cell 50,30,10,10 -> top2 share', (50 + 30) / 100)

print('--- R12 correlated portfolio')
pA, pB, ph = 0.70, 0.45, 0.80
pAh, pBh = pA / ph, pB / ph
both = ph * pAh * pBh; neither = (1 - ph) + ph * (1 - pAh) * (1 - pBh)
print('pA|h', pAh, 'pB|h', pBh, 'both', both, 'indep both', pA * pB, 'neither', neither, 'indep neither',
      (1 - pA) * (1 - pB), 'P(>=1)', 1 - neither, 'indep', 1 - (1 - pA) * (1 - pB))
print('E contributions', 0.4 * pA, 0.4 * pB)

print('--- R11 molar ratio CO2/C (IUPAC conventional 12.011, 15.999)')
print(44.009 / 12.011, (12.011 + 2 * 15.999) / 12.011)

print('--- EM-19 EV/equity reconciliation (no tax, single rate 5%)')
r = 0.05
ev = sum(pv(10, r, t) for t in (1, 2, 3)) + pv(50, r, 3)
eq = 20 + sum(pv(10 - 1, r, t) for t in (1, 2, 3)) + pv(50 - 20, r, 3)
print('EV', ev, 'Equity incl t0 distribution of debt proceeds', eq, 'Equity ex t0 dist', eq - 20, 'EV-debt', ev - 20)
print('borrow 10 at t, repay 10.5 at t+1 at 5%: PV', 10 - pv(10.5, r, 1), '; with 0.05 fee', 10 - pv(10.5, r, 1) - 0.05)

print('--- EM-20 cutoff fixture, 8%')
r = 0.08
A = 20 * ann(r, 10); b = A / ann(r, 20)
inwin = b * ann(r, 15); resid = b * ann(r, 5) / 1.08 ** 15
print('A PV', A, 'B annual', b, 'B in-window', inwin, 'B residual', resid, 'sum', inwin + resid, 'spurious', A - inwin)

print('--- EM-16 liquidation positive control, 8%, 15y')
a15 = ann(r, 15)
hold_bad = -3.0 * a15 + (4.0 - 3.0) / 1.08 ** 15
liq = 8.0 - 3.0
print('annuity15', a15, 'hold (uneconomic)', hold_bad, 'liquidate', liq, 'margin', liq - hold_bad)
hold_good = 3.0 * a15 + (4.0 - 3.0) / 1.08 ** 15
print('hold (economic)', hold_good, 'liquidate', liq, 'liquidation loses by', hold_good - liq)
print('omitted-ARO liquidation shows', 8.0, 'vs true', liq)
print('--- harvest')
a3 = ann(r, 3)
print('end-of-life harvest gain PV', 0.7 * a3, 'annuity3', a3)
sav = 1.0 * a15
loss = sum((0.3 + 0.4 * (t - 1)) / 1.08 ** t for t in range(1, 16)) + 10 / 1.08 ** 15
print('long-lived harvest: savings', sav, 'losses', loss, 'net', sav - loss)

print('--- CAP-COMPANY real option, 8%')
for ph_ in (0.5, 0.95):
    imm = ph_ * 80 + (1 - ph_) * 25 - 45
    stg = -5 + 4 + ph_ * (72 - 42 / 1.08)
    print(ph_, 'immediate', imm, 'staged', stg)
print('--- liquidity')
cfs = [-30, -10] + [8.5] * 9
npv = sum(c / 1.08 ** t for t, c in enumerate(cfs))
print('NPV', npv)
cash = 20; minc = 5
print('t0 cash after outlay', cash - 30, 'shortfall vs min cash', minc - (cash - 30))
# revolver 9%, 1% commitment fee on 25 limit, draw 15 at t0 and 10 at t1, repay from inflows
bal = 0; draws = {0: 15, 1: 10}; fin = []
cashbal = cash
for t, c in enumerate(cfs):
    d = draws.get(t, 0)
    interest = bal * 0.09
    fee = 0.25 if bal + d > 0 or t < 3 else 0
    bal += d
    rep = 0
    avail = cashbal + c + d - interest - fee - minc
    if t >= 2 and bal > 0:
        rep = min(bal, max(0, avail))
        bal -= rep
    cashbal = cashbal + c + d - interest - fee - rep
    fin.append((t, round(d, 3), round(interest, 3), fee, round(rep, 3), round(bal, 3), round(cashbal, 3)))
for row in fin:
    print(row)
fin_cost = sum((-row[1] + row[2] + row[3] + row[4]) / 1.08 ** row[0] for row in fin)
print('PV of financing flows (interest+fees+repay-draws)', fin_cost, 'NPV net', npv - fin_cost)
print('--- CVaR')
print(0.04 * 20 / 0.05)
print('--- false-alarm bounds', 1 - 0.05 ** (1 / 20), 1 - 0.05 ** (1 / 59))
