"""P3A GPR recomputations (D09, D10, D19, EM-14, EM-16, EM-28, A06). Run: python3 -I recompute.py"""
import itertools
import math
from fractions import Fraction as F

print('== D09 ncMgO and Eq. H-3 ==')
CO2, CaO, MgO = 44.0095, 56.0774, 40.3044
CaO_old = 15.9994 + 40.08
r_ca, r_mg = CO2 / CaO, CO2 / MgO
print('CO2/CaO (Ca 40.078)', round(r_ca, 6), ' (Ca 40.08)', round(CO2 / CaO_old, 6), ' CO2/MgO', round(r_mg, 6))
print('1 mass-% ncMgO, codified 1.092:', 0.01 * 1.092 * 1000, 'kg/t; molar:', round(0.01 * r_mg * 1000, 3), 'kg/t')
ex = 0.650 * 0.785 + 0.015 * 1.092
print('example codified', round(ex, 5), 'molar(40.078)', round(0.650 * r_ca + 0.015 * r_mg, 5),
      'molar(40.08)', round(0.650 * CO2 / CaO_old + 0.015 * r_mg, 5))
print('example with ncMgO 0.5%:', round(0.650 * 0.785 + (0.015 - 0.005) * 1.092, 5))
srm = 0.6409 * 0.785 + 0.0481 * 1.092
print('SRM2686a H-3 (nc=0)', round(srm * 1000, 2), 'kg/t; with ncMgO 1%:', round((srm - 0.01092) * 1000, 2))
print('per t cement CF .92/.83:', round(ex * 0.92, 4), round(ex * 0.83, 4))

print('== D10 calcination split ==')
dh_mixed = 1206.92 - 635.09 - 393.522
dh_single = 1206.92 - 635.09 - 393.509
print('dH mixed', round(dh_mixed, 3), 'single-set (CO2 -393.509)', round(dh_single, 3))
mol_ca = 0.6409 * 1e6 / CaO
print('mol CaO per t clinker', round(mol_ca, 2))
for dh in (dh_mixed, dh_single):
    print('  calcite-derived duty', round(mol_ca * dh / 1e6, 4), 'GJ/t clinker at', round(dh, 3))
print('per t calcite', round(dh_mixed / 100.0869, 4), 'GJ/t')
# origin fixture: 10% of CaO non-carbonate
duty_a = mol_ca * dh_single / 1e6
print('origin fixture: feed A duty', round(duty_a, 4), 'feed B (10% non-carbonate CaO)', round(0.9 * duty_a, 4))
print('  physical CO2 from calcite A', round(0.6409 * r_ca, 5), 'B', round(0.9 * 0.6409 * r_ca, 5))
print('  regulatory H-3 CaO term A', round(0.6409 * 0.785, 5), 'B (ncCaO 6.409%)', round((0.6409 - 0.06409) * 0.785, 5))
print('  residual carbonate 0.3% CaO-eq stays in solids:', round(0.003 * r_ca * 1000, 3), 'kg CO2/t not emitted')
mol_mg = 0.0481 * 1e6 / MgO
print('magnesite: mol MgO/t', round(mol_mg, 1), 'CO2 molar', round(0.0481 * r_mg * 1000, 2), 'kg/t; codified',
      round(0.0481 * 1.092 * 1000, 2))

print('== EM-14 L8 ==')
L8 = ['1111111', '1112222', '1221122', '1222211', '2121212', '2122121', '2211221', '2212112']
X = [[1 if c == '1' else -1 for c in r] for r in L8]
cols = 'ABCDEFG'
ok = all(sum(1 for r in X if (r[i], r[j]) == lv) == 2 for i, j in itertools.combinations(range(7), 2)
         for lv in itertools.product([1, -1], repeat=2))
print('strength 2:', ok)
alias = []
for i in range(7):
    for j, k in itertools.combinations([c for c in range(7) if c != i], 2):
        s = sum(r[i] * r[j] * r[k] for r in X)
        if abs(s) == 8:
            alias.append((cols[i], cols[j] + cols[k], s // 8))
print('main effects fully aliased with a 2FI (sign):', alias[:7], '... total', len(alias))
fold = X + [[-v for v in r] for r in X]
res4 = all(sum(r[i] * r[j] * r[k] for r in fold) == 0 for i in range(7)
           for j, k in itertools.combinations([c for c in range(7) if c != i], 2))
print('foldover (16 runs) main effects clear of 2FIs:', res4)
i, j, k = 0, 1, 2  # A aliased with BC?
sgn = sum(r[i] * r[j] * r[k] for r in X) // 8
print('A vs BC sign on L8:', sgn)
G = lambda r: 1 + 2 * r[0] - 2 * sgn * r[1] * r[2]
print('G on L8 rows:', [G(r) for r in X])
allm = list(itertools.product([1, -1], repeat=7))
tested = {tuple(r) for r in X}
fails = [m for m in allm if G(m) < 0]
print('members with G<0:', len(fails), 'of 128; G min', min(G(m) for m in allm), 'tested failing:',
      sum(1 for m in fails if m in tested))
print('foldover rows G:', [G([-v for v in r]) for r in X])
foldset = {tuple(-v for v in r) for r in X}
rest = set(allm) - tested - foldset
nf = sum(1 for m in rest if G(m) < 0)
print('outside tiers 1-2:', len(rest), 'combinations,', nf, 'failing')
for m in (8, 12, 16):
    miss = math.comb(len(rest) - nf, m) / math.comb(len(rest), m)
    print(f'  random held-out m={m}: P(miss all failing) {miss:.5f}, detect {1 - miss:.5f}')
# narrow continuous failure: width 4% of the interval
for kk in (20, 74, 100):
    print(f'  continuous band width 0.04, k={kk} uniform draws: detect {1 - 0.96 ** kk:.4f}')
print('  k for 95% detection:', math.ceil(math.log(0.05) / math.log(0.96)))

print('== EM-28 equivalence / zero-event bounds ==')
print('0/20 one-sided 95% upper bound', round(1 - 0.05 ** (1 / 20), 4))
n = math.ceil(math.log(0.05) / math.log(0.95))
print('n for 0/n upper bound <= 5%:', n, round(1 - 0.05 ** (1 / n), 4))

print('== D19 scenario-approach N ==')
def tail(N, d, eps):
    return sum(math.comb(N, i) * eps ** i * (1 - eps) ** (N - i) for i in range(d))
for d, eps, beta in ((12, 0.05, 1e-3), (12, 0.05, 1e-2), (4, 0.05, 1e-3)):
    N = d
    while tail(N, d, eps) > beta:
        N += 1
    print(f'  d={d} eps={eps} beta={beta}: N={N}')

print('== GATE binomials ==')
def ge(n, kk, p):
    return sum(math.comb(n, x) * p ** x * (1 - p) ** (n - x) for x in range(kk, n + 1))
print('GATE-SCM-01', round(ge(20, 18, 0.95), 4), round(ge(20, 18, 0.8), 4))
for n_ in (20, 24, 30, 40):
    print(f'  {n_}/{n_} at .999 {0.999 ** n_:.3f}, at .99 {0.99 ** n_:.3f}')

print('== EM-16 controls ==')
R = lambda t, b=2.5, eta=12.0: math.exp(-(t / eta) ** b)
pf3 = 1 - R(3.0)
print('P(fail by 3 mo)', round(pf3, 5), 'E[cost defer to closure] $M', round(pf3 * 5.0, 4), 'vs reline 1.0')
def crate(T, n=40000):
    h = T / n
    integ = sum((R(i * h) + R((i + 1) * h)) * h / 2 for i in range(n))
    return (1.0 * R(T) + 5.0 * (1 - R(T))) / integ
best = min((crate(t / 100, 4000), t / 100) for t in range(300, 1200, 1))
print('KAT-KILN-01 T* approx', best[1], round(best[0], 5))
a = 5.92
defer = lambda h: 5.0 * (1 - R(a + h) / R(a))
reline = lambda h: 1.0 + 5.0 * (1 - R(h))
for h in (1.0, 3.0):
    print(f'  lining age {a}, closure in {h} mo: defer {defer(h):.4f} reline {reline(h):.4f} '
          f'margin {reline(h) - defer(h):+.4f} $M')
lo, hi = 1.0, 3.0
for _ in range(60):
    mid = (lo + hi) / 2
    lo, hi = (mid, hi) if reline(mid) - defer(mid) > 0 else (lo, mid)
print('  break-even months to closure', round(lo, 3))
dem, days = 1500, 28
need = dem * days
cash, inland, carry_day, hold = 95.0, 22.0, 0.08, 35
carry = carry_day * hold
dom = cash + inland + carry
imp = 95 + 38 + 30 + 35
print('PC-TERM-FILL-01 need', need, 't; carry/t', carry, 'domestic', dom, 'import', imp,
      'gain/t', round(imp - dom, 2), 'gain', round((imp - dom) * need, 0))
print('  dominated twin (no outage): carry cost', round(carry * need, 0))

print('== A06 capacity ==')
print('cement 1.125 Mt at CF .80/.88 ->', 1.125 * 0.80, 1.125 * 0.88)
print('990 kt/yr at 330 operating days', 990000 / 330, 't/d; calendar', round(990000 / 365, 1), 't/d')
print('1,000,000 short tons =', 1e6 * 0.90718474, 't')
print('US 2023 utilization', round(76789 / 104000 * 100, 2), '% ; 2025', round(69 / 100 * 100, 1))
print('== D07 multi-unit fixture ==')
print('300 kt/yr, shares .5/.3/.2, unit1 retires ->', 300 * (0.3 + 0.2))
