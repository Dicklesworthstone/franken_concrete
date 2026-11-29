"""Read-only AUD-A calculations using explicit assumptions from the audited claims."""
from bisect import bisect_right
from math import ceil, sqrt
from random import Random
from statistics import NormalDist

N = NormalDist()


def fcr_margin(s):
    return max(1.34 * s, 2.33 * s - 500)


def project_failure_threshold(s, ntests, rho, rng):
    """A project fails exactly when chosen mean margin is below this threshold."""
    z = rng.gauss(0.0, 1.0)
    residuals = [s * z]
    innovation = sqrt(1 - rho * rho)
    for _ in range(ntests - 1):
        z = rho * z + innovation * rng.gauss(0.0, 1.0)
        residuals.append(s * z)
    lowest_triplet = min((a+b+c)/3 for a,b,c in zip(residuals,residuals[1:],residuals[2:]))
    return max(-500-min(residuals), -lowest_triplet)


def draw_thresholds(s, ntests, rho, nprojects, rng):
    return sorted(project_failure_threshold(s, ntests, rho, rng) for _ in range(nprojects))


def failure_probability(thresholds, margin):
    return (len(thresholds) - bisect_right(thresholds, margin)) / len(thresholds)


print("C023 recreated inputs and RNG order from extant scratch source as inspected at intake")
rng = Random(4242)
for s, margin in [(512, fcr_margin(512)), (512, .37*4121), (640, .37*4121)]:
    results = []
    for n in (30, 100):
        draws = draw_thresholds(s, n, 0, 100_000, rng)
        results.append(failure_probability(draws, margin))
    print(f"s={s}, margin={margin:.2f}, per-project {results}")
print(f"ACI 301 example fcr={4000+fcr_margin(412):.2f}, 512-psi margin={fcr_margin(512):.2f}")

print("C024/C057/C058 larger paired grid, 250,000 projects per scenario, 50 psi grid plus fcr")
for s,rho in ((512,0),(512,.3),(650,0),(650,.3)):
    draws = draw_thresholds(s, 30, rho, 250_000, Random(9026))
    rate = lambda m: failure_probability(draws, m)
    floor = fcr_margin(s)
    grid = [floor] + [m for m in range(400, 2501, 50) if m >= floor]
    cost_per_psi = 4500 * 182 / 2204.62 / 8
    margins = [min(grid,key=lambda x: x*cost_per_psi+c*rate(x)) for c in (20_000,100_000,500_000,2_000_000)]
    print(f"s={s} rho={rho} prob at 1525={rate(1525):.4%} at 1150={rate(1150):.4%} constrained optima={margins}")

print("C055/C059 range checks")
print("Metro price min",640000*160,"binder min",640000*500*170/2204.62,
      "truck max",640000/8*2*95)
print("Fuel bill corners",.9e6*3.3*2.5,.99e6*4.5*5,"freight min",1.125e6*15)
print("Vendor index conditional implied dollars/t",1.50/.041)

print("C060/C065/C068 basis checks")
print("1 pct clinker/throughput sold out",.01*1.125e6*87.5,"1 pct clinker factor demand limited",.01*1.125e6*37.5)
for volume in (1200*250,640000):
    print(volume,volume/250/8.5,.30*(volume/8.5)*78)
print("Identical 80% aggregate: two 100-unit plants producing 80+80 vs 100+60 each period.")

print("C084/C086/C089/C101 assumption checks")
print("perfect common-shock failure",N.cdf(-fcr_margin(512)/512))
print("bias equivalent to .34s",.34*512)
threshold_700 = N.inv_cdf(.99)*700/sqrt(3)
print("s=700: 1% triple-average margin",threshold_700,"ACI 301 both-branch floor",fcr_margin(700))
p1 = N.cdf(-500/512)
print("mean=f'c: trigger-count proxy",p1+.5,"any-criterion probability <= ",p1+.5)
print("30 tests at mean pass rate",.354,"Bernoulli SD",sqrt(.354*(1-.354)))
print("compound trial grid years from demand example",30/((640000/(30*150))*.0012))
