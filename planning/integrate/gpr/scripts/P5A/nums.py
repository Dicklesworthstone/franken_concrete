from fractions import Fraction as F
import math

print("== D10 KAT-12")
cao, mgo = 0.6409, 0.0481
M_CaO, M_MgO, M_CO2 = 56.0774, 40.3044, 44.0095
dH_calc = 178.321  # kJ/mol, KAT-1
duty = cao * 1e6 / M_CaO * dH_calc / 1e6  # GJ per t clinker
print("calcite-only CaO term GJ/t", round(duty, 6))
# feed B: same final CaO, 0.50 points non-carbonate
dutyB = (cao - 0.005) * 1e6 / M_CaO * dH_calc / 1e6
print("feed B (0.50 pt ncCaO) GJ/t", round(dutyB, 6), "diff", round(duty - dutyB, 6))
# magnesite term, dH = 100.59 kJ/mol FACT[U] (NBS-1982 dfH: MgCO3 -1095.8, MgO -601.70, CO2 -393.509)
dH_mg = -601.70 - 393.509 + 1095.8
print("dH magnesite kJ/mol", round(dH_mg, 3))
mg_term = mgo * 1e6 / M_MgO * dH_mg / 1e6
print("magnesite term GJ/t", round(mg_term, 6))
print("CO2 calcite t/t", round(cao * 0.784771, 6), "CO2 magnesite t/t", round(mgo * 1.091928, 6))
print("ratio check", round(M_CO2 / M_CaO, 6), round(M_CO2 / M_MgO, 6))

print("== D15 KAT-16b")
yr = 365.25 * 86400
D0 = 1e-12
x = 0.05
def ratio(theta):
    return math.erfc(x / (2 * math.sqrt(theta)))
print("KAT-6 check 25 yr const", round(ratio(D0 * 25 * yr), 5), "50 yr", round(ratio(D0 * 50 * yr), 5))
# D(s) = D0 (s/t0)^-m, t0 = 1 yr, exposure from age 1 to 25 yr
def theta(m, t1=1.0, t2=25.0):
    if m == 1:
        return D0 * yr * math.log(t2 / t1)
    return D0 * yr * (t2 ** (1 - m) - t1 ** (1 - m)) / (1 - m)
th = theta(0.5)
print("Theta m=0.5 in D0*yr", th / (D0 * yr), "ratio", round(ratio(th), 6))
wrong = D0 * (25 ** -0.5) * 24 * yr
print("wrong D(25)*24yr in D0*yr", wrong / (D0 * yr), "ratio", round(ratio(wrong), 6))
print("m=0 over 24 yr", theta(0) / (D0 * yr), "ratio", round(ratio(theta(0)), 6))
th1 = theta(1)
print("m=1 limit D0*yr", round(th1 / (D0 * yr), 6), "ratio", round(ratio(th1), 6))
for m in (0.999, 0.9999):
    print(" m", m, round(theta(m) / (D0 * yr), 6))
# depth where C/Cs = 0.1 under correct vs wrong
erfcinv01 = 1.1630871536766743  # erfc(z)=0.1
print("x at C/Cs=0.1 correct mm", round(2*math.sqrt(th)*erfcinv01*1e3, 3), "wrong mm", round(2*math.sqrt(wrong)*erfcinv01*1e3, 3))
print("check erfc(1.16308715)", math.erfc(erfcinv01))

print("== IR-23 wire scale")
print("2^53", 2**53, "+1", 2**53 + 1)
print("u64max+1", 2**64)
print("i128 min/max", -(2**127), 2**127 - 1)
print("2^53 ug in t", 2**53 / 1e12)
print("2^53 x 1e-8 J in MJ", 2**53 * 1e-8 / 1e6)
print("2^53 money quanta (1e-4 cent) in $", 2**53 / 1e4 / 100)
print("1e9 st in ug", 10**9 * 907184740000, "> u64max?", 10**9 * 907184740000 > 2**64 - 1)
print("float of 2^53+1", int(float(2**53 + 1)))
print("i128 max in t", (2**127 - 1) / 1e12)

print("== EM-09 seam")
st = F(1, 3)
ug = st * 907184740000
print("1/3 st in ug", ug, "integer?", ug.denominator == 1)
print("1 ug split 3", F(1, 3))
# moisture round trip
mw = F(5, 100)
md = mw / (1 - mw)
print("5% wet -> dry", md, float(md), "back", md / (1 + md))
# metric t -> lb display
print("1 t in lb", F(10**12, 453592370), float(F(10**12, 453592370)))
print("st->kg", F(907184740000, 10**9), F(90718474, 100000))

lb = F(10**12, 453592370)
print("PX-SEAM-02 whole-pound residual on 1 t: lb", float(2205 - lb), "g", float((2205 - lb) * F(45359237, 100000)))
print("KAT-2 CO2/CaO at CaO 56.0774", round(M_CO2 / M_CaO, 6), "old pin implies M_CaO", round(M_CO2 / 0.784771, 4))
print("P3A KAT-KILN-04 feed B (10% ncCaO) GJ/t", round(duty * 0.9, 6))

print("== A14 mutation bound")
n = 1000
print("CP95 one-sided upper, 0/1000", 1 - 0.05 ** (1 / n))

def binom_cdf(k, n, p):
    return sum(math.comb(n, i) * p**i * (1 - p) ** (n - i) for i in range(k + 1))
def cp_upper(k, n, a=0.025):
    lo, hi = 0.0, 1.0
    for _ in range(100):
        mid = (lo + hi) / 2
        if binom_cdf(k, n, mid) > a:
            lo = mid
        else:
            hi = mid
    return lo
def cp_lower(k, n, a=0.025):
    if k == 0:
        return 0.0
    lo, hi = 0.0, 1.0
    for _ in range(100):
        mid = (lo + hi) / 2
        if 1 - binom_cdf(k - 1, n, mid) < a:
            lo = mid
        else:
            hi = mid
    return lo
print("== EM-28 GATE-SOLVE-02 CP95 two-sided upper bound at n=50")
for k in range(28, 41):
    print(k, round(cp_lower(k, 50), 4), round(cp_upper(k, 50), 4))
print("== GATE-SOLVE-03 n=50 target 0.90")
for k in range(36, 46):
    print(k, round(cp_lower(k, 50), 4), round(cp_upper(k, 50), 4))
