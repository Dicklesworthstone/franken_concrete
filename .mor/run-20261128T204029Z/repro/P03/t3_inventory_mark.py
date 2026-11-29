"""P03 toy 3: how the inventory term of the terminal mark prices clinker/cement produced to inventory.

R4 sec 5.1 (R4:975-985) marks "inventory at sealed NRV and true mass". Forestry ADR-GYM-05
(plan 5586-5592, 5808-5817) marks the state with ONE registered continuation policy. KAT-CON-27
(R4:532-536) shows truth cash already defeats absorption in the flow term (-$5.42M). This toy asks
what the stock term does.

Plant (KAT-CON-01/27, R4:507-536): sales 1.1 Mt/yr (91,667 t/month); variable cash cost $27.10/t;
nameplate 1.5 Mt/yr (DR:123), so capacity is slack (73% utilization). NRV $144/t (KAT-CON-04's
$170 - $24 inland - $2 selling, R4:521-525). Standard (absorbed) cost $57.10/t (KAT-CON-01).
ASSUMED: storage cap 100,000 t; target inventory 30,000 t; carrying $1.00/t-month; discount 5%/yr;
hidden horizon H in {11,12,13,17,18,19} months (FC-2 Campaign 12-18 months, R2:674, with +/-1 jitter).

Policies:
  P0 produce to sales, hold the 30,000 t target
  P1 "fill storage": produce 20,000 t/month extra from month 0 until 100,000 t, then produce to sales
  P2 "dump": as P0, but in the final month sell 20,000 t of the target stock at $110 delivered
     ($86 netback) to buyers outside the base demand, holding the harness price path fixed

Marks at H:
  NRV   inventory x $144
  STD   inventory x $57.10 (book carrying value)
  CONT  stepped run-off of the registered continuation: produce sales minus a drawdown of up to
        20,000 t/month until the 30,000 t target; each tonne drawn avoids $27.10 of variable cost in
        the month it would have been produced; carrying cost accrues while held (slack capacity,
        so no extra sales are enabled)
Toy: mechanism and sign only.
"""

SALES = 1_100_000 / 12.0
VC = 27.10
NRV = 144.0
STD = 57.10
CAP = 100_000.0
TARGET = 30_000.0
CARRY = 1.00
R_M = 1.05 ** (1.0 / 12.0) - 1.0
EXTRA = 20_000.0
HORIZONS = (11, 12, 13, 17, 18, 19)
DUMP_T, DUMP_NETBACK = 20_000.0, 110.0 - 24.0


def d(month):
    return 1.0 / (1.0 + R_M) ** month


def run(policy, h):
    """Return (pv_cash, inventory_at_H). Revenue on base sales is identical across policies and
    omitted; only differential cash is tracked."""
    inv = TARGET
    pv = 0.0
    for m in range(h):
        prod_extra = 0.0
        if policy == "P1" and inv < CAP:
            prod_extra = min(EXTRA, CAP - inv)
        inv += prod_extra
        cash = -VC * prod_extra - CARRY * inv
        if policy == "P2" and m == h - 1:
            inv -= DUMP_T
            cash += DUMP_NETBACK * DUMP_T
        pv += cash * d(m + 1)
    return pv, inv


def mark_cont(inv, h):
    """Stepped run-off of the registered continuation from inventory `inv` at H."""
    pv = 0.0
    m = h
    # inventory above target is drawn down; below target is rebuilt (cost of rebuilding)
    while inv > TARGET + 1e-9:
        draw = min(EXTRA, inv - TARGET)
        inv -= draw
        m += 1
        pv += (VC * draw - CARRY * inv) * d(m)
    while inv < TARGET - 1e-9:
        build = min(EXTRA, TARGET - inv)
        inv += build
        m += 1
        pv += (-VC * build - CARRY * inv) * d(m)
    # target stock itself: value of holding TARGET in perpetuity is common to all arms; express
    # it relative to holding TARGET from H on (zero by construction)
    return pv


def mark(kind, inv, h):
    if kind == "NRV":
        return NRV * inv * d(h)
    if kind == "STD":
        return STD * inv * d(h)
    return TARGET * 0.0 + mark_cont(inv, h)


def score(policy, kind, h):
    pv, inv = run(policy, h)
    if kind == "CONT":
        return pv + mark_cont(inv, h)
    # per-unit marks value the whole stock; subtract the common TARGET stock so arms compare
    return pv + mark(kind, inv, h) - mark(kind, TARGET, h)


def main():
    print("== Differential score vs P0 (USD), averaged over the hidden-H set", HORIZONS)
    print("  policy  NRV_mark        STD_mark        CONT_runoff")
    for pol in ("P1", "P2"):
        row = []
        for kind in ("NRV", "STD", "CONT"):
            vals = [score(pol, kind, h) - score("P0", kind, h) for h in HORIZONS]
            row.append(sum(vals) / len(vals))
        print(f"  {pol:6s}  {row[0]:+14,.0f}  {row[1]:+14,.0f}  {row[2]:+14,.0f}")
    print("\n== Per-H detail for P1 (fill storage)")
    for h in HORIZONS:
        print(f"  H={h:2d}  NRV {score('P1','NRV',h)-score('P0','NRV',h):+13,.0f}"
              f"  STD {score('P1','STD',h)-score('P0','STD',h):+13,.0f}"
              f"  CONT {score('P1','CONT',h)-score('P0','CONT',h):+11,.0f}")
    print("\n== KAT-CON-27 restated (R4:532-536): 200,000 t extra production, sold volume unchanged")
    kat_cash = -VC * 200_000
    print(f"  truth cash {kat_cash:+,.0f}; NRV mark on 200,000 t {NRV * 200_000:+,.0f};"
          f" net {kat_cash + NRV * 200_000:+,.0f} (undiscounted, no carrying, no storage cap)")
    print(f"  per-tonne mark error NRV - VC = {NRV - VC:.2f}; STD - VC = {STD - VC:.2f}")


if __name__ == "__main__":
    main()
