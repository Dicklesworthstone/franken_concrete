"""§26 company-tier fixture numbers (GPR EM-16, EM-19, EM-20, CAP-COMPANY). Run: python3 -I capnums.py"""


def ann(r, n):
    return sum(1 / (1 + r) ** t for t in range(1, n + 1))


def d(r, t):
    return 1 / (1 + r) ** t


print('--- FX-CAP-EVEQ-01: EV vs equity, 5% debt rate = discount rate, no tax')
r = 0.05
ev = sum(10 * d(r, t) for t in (1, 2, 3)) + 50 * d(r, 3)
eq_dist = 20 + sum((10 - 1) * d(r, t) for t in (1, 2, 3)) + (50 - 20) * d(r, 3)
print('EV', round(ev, 4), 'equity distributions incl t0 debt proceeds', round(eq_dist, 4),
      'EV - debt', round(ev - 20, 4))
print('borrow 10 repay 10.5 at 5%: PV', round(10 - 10.5 * d(r, 1), 10), 'with 0.05 fee', round(10 - 10.5 * d(r, 1) - 0.05, 4))

print('--- FX-CAP-CUTOFF-01: equal whole-life value, 15-year window, 8%')
r = 0.08
A = 20 * ann(r, 10)
b = A / ann(r, 20)
inwin = b * ann(r, 15)
resid = b * ann(r, 5) * d(r, 15)
print('A PV', round(A, 4), 'B annual', round(b, 4), 'B in-window', round(inwin, 4), 'B residual', round(resid, 4),
      'B total', round(inwin + resid, 4), 'spurious lead if residual dropped', round(A - inwin, 4))

print('--- EM-16 liquidation, 15 y, 8%')
a15 = ann(r, 15)
hold_bad = -3.0 * a15 + (4.0 - 3.0) * d(r, 15)
liq = 8.0 - 3.0
print('a15', round(a15, 4), 'hold uneconomic', round(hold_bad, 4), 'liquidate', liq, 'margin', round(liq - hold_bad, 4))
hold_good = 3.0 * a15 + (4.0 - 3.0) * d(r, 15)
print('hold economic', round(hold_good, 4), 'liquidation loses by', round(hold_good - liq, 4))
print('negative case: hold 4.0; liquidation sale 5.0 - remediation 4.0 =', 5.0 - 4.0, '; remediation omitted shows 5.0')

print('--- EM-16 harvest')
a3 = ann(r, 3)
print('end-of-life (3 y left), saves 0.7/yr:', round(0.7 * a3, 4), 'a3', round(a3, 4))
sav = 1.0 * a15
loss = sum((0.3 + 0.4 * (t - 1)) * d(r, t) for t in range(1, 16)) + 10 * d(r, 15)
print('long-lived: savings', round(sav, 4), 'losses', round(loss, 4), 'net', round(sav - loss, 4))

print('--- FX-CAP-OPTION-01: invest now vs stage (pilot), 8%')
for p in (0.5, 0.95):
    imm = p * 80 + (1 - p) * 25 - 45
    stg = -5 + 4 + p * (72 - 42 * d(r, 1))
    print(p, 'immediate', round(imm, 4), 'staged', round(stg, 4))
# break-even p where immediate == staged: p*80 + 25 - 25p - 45 = -1 + p*(72 - 42/1.08)
k = 72 - 42 * d(r, 1)
pstar = (-1 + 20) / (55 - k)
print('break-even p', round(pstar, 4))

print('--- FX-CAP-LIQUIDITY-01: cash 20, minimum cash 5, project -30 then +6 x 10 y, 8%')
npv = -30 + 6 * ann(r, 10)
print('a10', round(ann(r, 10), 4), 'project NPV (unlevered)', round(npv, 4))
print('unfinanced t0 cash', 20 - 30)
for loan in (10, 15):
    cash = 20 - 30 + loan
    path = [cash]
    for t in range(1, 11):
        cash += 6 - (0.09 * loan if t <= 5 else 0) - (loan if t == 5 else 0)
        path.append(round(cash, 4))
    fin = loan - 0.09 * loan * ann(r, 5) - loan * d(r, 5)
    print('loan', loan, 'cash path', path, 'min', min(path), 'financing PV', round(fin, 4),
          'financed value', round(npv + fin, 4))
