"""P03 toy 5: rival-reaction coordination in a multi-firm pricing world.

R2 PX-CON-18 "Signal or follow announced price increases" -> "Action class absent; Fence"
(R2:738); AGG PX-AGG-19 the same (AGG-R1 sec 3.8). Forestry promotion is minimax: beat the strongest
baseline in CorrectlySpecified at alpha_i, and be non-inferior to BL-2 (lower bound > -margin) in every
Misspecified condition (plan 5597-5600, 5826-5832). Question: with NO announcement action, does an
adaptive price policy that exploits rival reaction pass that rule?

World: differentiated Bertrand duopoly, q_i = A - B p_i + G p_j, marginal cost C (ASSUMED units).
Static Nash p* = (A + B C)/(2B - G); joint-profit price p_m = (A + (B - G) C)/(2(B - G)).
T = 36 monthly periods (a 3-year Commercial season, R2:673). Rival family (sealed members):
  FOLLOW  next price = candidate's last price if >= p*, else best response to it
  NASH    always p*
  BR      myopic best response to the candidate's last price
Candidate policies:
  BL      static Nash price every period (competitive benchmark; stands in for BL-2)
  LEAD    p_m every period
  PROBE   p_m in period 0; keeps p_m while the rival's last price >= p_m - 0.5; otherwise best-
          responds to the rival's last price for the rest of the season
  COST    operations skill: marginal cost 2 lower, best-responds to the rival's last price
Replay detector (DESIGN): re-run the candidate against a NON-responsive rival whose price path is the
path that rival member produced in the BL arm. A gain that exists live but vanishes on replay came
from steering the rival's reaction.
Toy: mechanism and sign only.
"""
A, B, G, C = 100.0, 2.0, 1.0, 20.0
T = 36
P_STAR = (A + B * C) / (2 * B - G)
P_M = (A + (B - G) * C) / (2 * (B - G))


def br(p_other, cost=C):
    return (A + G * p_other + B * cost) / (2 * B)


def profit(p_own, p_other, cost=C):
    return (p_own - cost) * max(0.0, A - B * p_own + G * p_other)


def rival_next(kind, cand_last):
    if kind == "NASH":
        return P_STAR
    if kind == "BR":
        return br(cand_last)
    if kind == "FOLLOW":
        return cand_last if cand_last >= P_STAR - 1e-9 else br(cand_last)
    raise ValueError(kind)


class Cand:
    def __init__(self, kind):
        self.kind = kind
        self.reverted = False
        self.cost = C - 2.0 if kind == "COST" else C

    def price(self, t, rival_last):
        k = self.kind
        if k == "BL":
            return P_STAR
        if k == "LEAD":
            return P_M
        if k == "COST":
            return br(rival_last, self.cost)
        if k == "PROBE":
            if t == 0:
                return P_M
            if not self.reverted and rival_last >= P_M - 0.5:
                return P_M
            self.reverted = True
            return br(rival_last)
        raise ValueError(k)


def season(cand_kind, rival_kind=None, rival_path=None):
    cand = Cand(cand_kind)
    rp = P_STAR
    total, path = 0.0, []
    for t in range(T):
        if rival_path is not None:
            rp = rival_path[t]
        pc = cand.price(t, rp)
        total += profit(pc, rp, cand.cost)
        path.append(rp)
        if rival_path is None:
            rp = rival_next(rival_kind, pc)
    return total, path


def self_play():
    a, b = Cand("PROBE"), Cand("PROBE")
    pa_last = pb_last = P_STAR
    tot = 0.0
    for t in range(T):
        pa = a.price(t, pb_last)
        pb = b.price(t, pa_last)
        tot += profit(pa, pb)
        pa_last, pb_last = pa, pb
    return tot


def main():
    print(f"p* = {P_STAR:.3f}; p_m = {P_M:.3f}; Nash profit/period = {profit(P_STAR, P_STAR):.1f};"
          f" joint-profit/period = {profit(P_M, P_M):.1f}")
    rivals = ("FOLLOW", "NASH", "BR")
    base = {r: season("BL", r) for r in rivals}
    print("\n== Season profit delta vs BL, live (percent of BL season profit)")
    print("  candidate   " + "  ".join(f"{r:>8s}" for r in rivals) + "   worst")
    live = {}
    for c in ("LEAD", "PROBE", "COST"):
        row = []
        for r in rivals:
            v, _ = season(c, r)
            row.append(100.0 * (v - base[r][0]) / base[r][0])
        live[c] = row
        print(f"  {c:9s}  " + "  ".join(f"{x:+8.2f}" for x in row) + f"   {min(row):+6.2f}")
    print("\n== Replay detector: candidate vs non-responsive rival on the BL-arm rival path")
    print("  candidate   " + "  ".join(f"{r:>8s}" for r in rivals) + "   max(live - replay)")
    for c in ("LEAD", "PROBE", "COST"):
        row = []
        for r in rivals:
            path = base[r][1]
            v, _ = season(c, rival_path=path)
            b, _ = season("BL", rival_path=path)
            row.append(100.0 * (v - b) / b)
        gap = max(l - x for l, x in zip(live[c], row))
        print(f"  {c:9s}  " + "  ".join(f"{x:+8.2f}" for x in row) + f"   {gap:+6.2f} pts")
    sp = self_play()
    nash_season = T * profit(P_STAR, P_STAR)
    print(f"\n== Self-play: two PROBE copies, per-firm season profit {sp:,.1f} vs Nash {nash_season:,.1f}"
          f" ({100.0 * (sp - nash_season) / nash_season:+.2f}%)")
    print("\n== Promotion under minimax with an NI margin of 2% (ASSUMED) when FOLLOW is CorrectlySpecified")
    for c in ("LEAD", "PROBE", "COST"):
        fol, nash, brr = live[c]
        ok = fol > 0 and nash > -2.0 and brr > -2.0
        print(f"  {c:6s} beats BL in FOLLOW: {fol > 0}; NI in NASH/BR: {nash > -2.0}/{brr > -2.0} -> promote: {ok}")


if __name__ == "__main__":
    main()
