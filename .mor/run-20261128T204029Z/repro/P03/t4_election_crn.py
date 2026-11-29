"""P03 toy 4: book or tax elections under CRN pairing, and book policy moving a covenant gate.

Part A. Candidate = the frozen baseline + a LIFO election, operations identical. R4 INV-LIFO
(R4:1001) requires dS_pretax = 0 and lets after-tax truth cash move by the registered LIFO-
conformity effect (KAT-CON-05, R4:527-530). Forestry promotion (plan 5826-5832): promote iff the
one-sided lower bound of the paired mean delta exceeds 0 at alpha_i, with n paired clusters (floor 80,
plan 5601-5604). Does an election-only candidate promote?
  Inputs: standard cost $57.10/t (KAT-CON-01); constant inventory 50,000 t; tax 21% (KAT-CON-05);
  horizon 18 months (FC-2, R2:674). ASSUMED: cost inflation per cluster ~ N(4%, 2%)/yr, discount 5%/yr.
  Operations noise is common to both arms (CRN), so it cancels exactly in the paired delta.

Part B. FC-5 lists "covenant floors" among its requirements (R2:677). Real covenants are computed on
book EBITDA. KAT-CON-06 (R4:548-551): capitalizing a $4.8M reline raises EBITDA by $4.8M in the outage
year with identical cash. DR:123's plant EBITDA is $55.5M. ASSUMED: net debt $197M, max leverage 3.5x.
Toy: mechanism and sign only.
"""
import random
from statistics import NormalDist, mean, stdev

STD_COST = 57.10
INV_T = 50_000.0
TAX = 0.21
H_YRS = 1.5
DISC = 1.05
N_PAIRS = 80
ALPHA_1 = 0.025   # forestry alpha_1 = alpha/[1*2] with alpha = 0.05 (plan 6169)


def lifo_delta(pi):
    """After-tax cash gain of LIFO over FIFO by H with constant inventory: tax on the LIFO reserve
    built over the horizon. For a going concern the base layer is not liquidated, so no reversal is
    charged inside a continuation (see report: the deferral is close to permanent)."""
    reserve = INV_T * STD_COST * ((1.0 + pi) ** H_YRS - 1.0)
    return TAX * reserve / DISC ** H_YRS


def main():
    rng = random.Random(20261128)
    deltas = []
    for _ in range(N_PAIRS):
        pi = rng.gauss(0.04, 0.02)
        ops = rng.gauss(0.0, 2_000_000.0)       # common operations noise, identical in both arms
        base = 83_000_000.0 + ops                # ~18 months of DR:123 EBITDA as a scale reference
        cand = base + lifo_delta(pi)
        deltas.append(cand - base)
    m, s = mean(deltas), stdev(deltas)
    z = NormalDist().inv_cdf(1.0 - ALPHA_1)
    lb = m - z * s / N_PAIRS ** 0.5
    print("== Part A: election-only candidate, CRN-paired, n = 80")
    print(f"  mean delta ${m:,.0f}; SD ${s:,.0f}; one-sided LB at alpha_1 {lb:,.0f}")
    print(f"  promote under 'LB > 0': {lb > 0}")
    for frac in (0.001, 0.01):
        thr = frac * 83_000_000.0
        print(f"  promote under 'LB > min_effect = {frac:.1%} of season cash (${thr:,.0f})': {lb > thr}")
    print(f"  delta as share of season scale: {m / 83_000_000.0:.4%}")
    # the same arithmetic without CRN (independent operations noise per arm)
    ind = [lifo_delta(rng.gauss(0.04, 0.02)) + rng.gauss(0, 2e6) - rng.gauss(0, 2e6) for _ in range(N_PAIRS)]
    mi, si = mean(ind), stdev(ind)
    print(f"  unpaired contrast for reference: mean ${mi:,.0f}; SD ${si:,.0f};"
          f" LB {mi - z * si / N_PAIRS ** 0.5:,.0f}")

    print("\n== Part B: covenant gate under two refractory policies (outage year)")
    debt, cov = 197_000_000.0, 3.5
    for name, ebitda in (("DirectExpense", 55_500_000.0), ("Capitalize", 55_500_000.0 + 4_800_000.0)):
        lev = debt / ebitda
        print(f"  {name:13s} EBITDA ${ebitda:,.0f}  leverage {lev:.3f}x  "
              f"{'Compliant' if lev <= cov else 'NonCompliant'} (max {cov}x); truth cash identical")


if __name__ == "__main__":
    main()
