"""GPR P3B recomputations (stdlib only; scipy used only as a cross-check if present)."""
import math

def Phi(x):
    return 0.5 * math.erfc(-x / math.sqrt(2))

# --- regularized lower incomplete gamma P(a, x), series + continued fraction (Numerical Recipes form)
def gammainc_lower(a, x):
    if x <= 0:
        return 0.0
    gln = math.lgamma(a)
    if x < a + 1:
        ap, s, d = a, 1.0 / a, 1.0 / a
        for _ in range(10000):
            ap += 1
            d *= x / ap
            s += d
            if abs(d) < abs(s) * 1e-16:
                break
        return s * math.exp(-x + a * math.log(x) - gln)
    b = x + 1 - a
    c = 1e300
    d = 1 / b
    h = d
    for i in range(1, 10000):
        an = -i * (i - a)
        b += 2
        d = an * d + b
        d = 1e-300 if abs(d) < 1e-300 else d
        c = b + an / c
        c = 1e-300 if abs(c) < 1e-300 else c
        d = 1 / d
        de = d * c
        h *= de
        if abs(de - 1) < 1e-16:
            break
    return 1 - math.exp(-x + a * math.log(x) - gln) * h

def chi2_cdf(x, k):
    return gammainc_lower(k / 2, x / 2)

def chi2_ppf(p, k):
    lo, hi = 0.0, 10.0 * k + 100
    for _ in range(200):
        mid = (lo + hi) / 2
        if chi2_cdf(mid, k) < p:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2

print('== EM-24 (bisection on stdlib regularized incomplete gamma)')
n, s = 30, 512.0
df = n - 1
q05, q95 = chi2_ppf(0.05, df), chi2_ppf(0.95, df)
print('chi2 q05, q95 (df 29):', round(q05, 6), round(q95, 6))
ci = (s * math.sqrt(df / q95), s * math.sqrt(df / q05))
si = (s * math.sqrt(q05 / df), s * math.sqrt(q95 / df))
print('90%% CI for sigma given s=512: %.2f - %.2f' % ci)
print('90%% sampling interval of s given sigma=512: %.2f - %.2f' % si)
try:
    from scipy.stats import chi2
    print('scipy cross-check q05, q95:', chi2.ppf(0.05, df), chi2.ppf(0.95, df))
except Exception as e:
    print('scipy absent', e)

def margin(sv, k=1.0):
    return max(1.34 * k * sv, 2.33 * k * sv - 500)

for lab, (a, b) in (('CI sigma', ci), ('sampling s', si)):
    ma, mb = margin(a), margin(b)
    print(lab, 'margins %.2f - %.2f' % (ma, mb),
          'cement lb/yd3 vs 692.96 at 8 psi/lb: %.2f to %.2f' % ((ma - 692.96) / 8, (mb - 692.96) / 8))
print('2.3263/sqrt3 =', 2.3263 / math.sqrt(3))
print('margin at 512:', margin(512), ' P(test<fc) =', 100 * Phi(-margin(512) / 512), '%')
print('Phi(-1.34) =', 100 * Phi(-1.34), '%')

print('\n== D11 yield')
y146 = 39500 / (146 * 27)
y148 = 39500 / (148 * 27)
print('%.7f %.7f diff %.7f shortfall vs 10.000 ticket %.7f' % (y146, y148, y146 - y148, 10 - y148))
# also via 0.764554858 m3/yd3 route: lb / pcf = ft3; /27 = yd3
print('check yd3 via ft3', 39500 / 146 / 27)

print('\n== D12 bridge formula')
def W(L, N):
    return 500 * (L * N / (N - 1) + 12 * N + 36)
def r500(w):  # nearest 500, ties shown separately
    return 500 * math.floor(w / 500 + 0.5)
for L, N in ((20, 3), (25, 4), (35, 5), (21, 3)):
    w = W(L, N)
    print(N, 'axles', L, 'ft raw %.3f' % w, 'nearest-500 (ties up) %d' % r500(w),
          'mod500 %.3f' % (w % 500))
for lim in (51000, 58500, 58666.667, 70000, 69875, 69000):
    print('payload ceiling at', lim, ': %.4f yd3' % ((lim - 28000) / 3950))
print('8.5 yd3 gross', 28000 + 8.5 * 3950, ' 7 yd3 gross', 28000 + 7 * 3950)
# spacing uncertainty: 4 axles at 24.5 and 25.5 ft
for L in (24, 24.5, 25, 25.5, 26):
    print('4 axles', L, 'ft raw %.3f rounded %d' % (W(L, 4), r500(W(L, 4))))

print('\n== D15 chloride, aging D(s)=D0 (s/1yr)^-m, exposure from age 1 yr to 25 yr')
D0 = 1e-12
yr = 365.25 * 86400
def theta(m, t1=1.0, t2=25.0, t0=1.0):
    if abs(m - 1) < 1e-12:
        return t0 * math.log(t2 / t1)
    return t0 ** m * (t2 ** (1 - m) - t1 ** (1 - m)) / (1 - m)
x = 0.05
for m in (0.0, 0.5, 1.0):
    th = theta(m)
    print('m', m, 'Theta = %.6f D0*yr' % th, 'C/Cs at 50 mm = %.5f' % math.erfc(x / (2 * math.sqrt(D0 * th * yr))))
term = (1 / math.sqrt(25)) * 24
print('wrong terminal D(25)*24yr = %.4f D0*yr ->  C/Cs %.5f' % (term, math.erfc(x / (2 * math.sqrt(D0 * term * yr)))))
print('constant D 25 yr check: %.5f' % math.erfc(x / (2 * math.sqrt(D0 * 25 * yr))))
print('constant D 24 yr (exposure 1..25 at m=0): %.5f' % math.erfc(x / (2 * math.sqrt(D0 * 24 * yr))))
for m in (0.99, 0.999, 1.001):
    print('m', m, 'Theta %.6f' % theta(m))

print('\n== D16 stability')
print('1D r<=0.5; 2D uniform rx+ry<=0.5; rx=ry=0.4 sum', 0.8)

print('\n== trigger split at the floor (old linear chain counted both as one event class)')
mm, sd, N = 692.96, 512.0, 30
for rho in (0.0, 0.1, 0.2, 0.3):
    win = (N - 2) * Phi(-mm / (sd * math.sqrt(rho + (1 - rho) / 3)))
    sing = N * Phi(-(mm + 500) / sd)
    print('rho %.1f window(avg3) %.4f single %.4f total %.4f window share %.1f%%' %
          (rho, win, sing, win + sing, 100 * win / (win + sing)))

print('\n== FX-QC-BRANCH-01')
fc = 4000
tests = [3950, 3950, 3950]
print('avg', sum(tests) / 3, 'single floor', fc - 500, 'any below floor', any(t < fc - 500 for t in tests))
print('3499 < 3500', 3499 < fc - 500)

print('\n== IR-14 discount fixture')
print('contract %.4f old split %.4f' % (200 / 1.1, 100 + 100 / 1.1))
