# P3A brief (supplements MO-PLAN-WRITE.md row P3A)

**Output:** `planning/plan_parts/P3A.md`, 950–1,150 lines, including the PART-REGISTERS block. If the file already exists when you start, stop and report.

## Sections
| § | Content |
|---|---|
| §13 | Kiln-feed quarry chemistry and raw mix |
| §14 | Pyroprocess: kiln, preheater/precalciner, cooler, clinker phases, fuels and alternative fuels, volatile cycles, emissions headroom, refractory, campaigns and outages |
| §15 | Finish grinding, blending, cement types (I/II, IL, IT, blended), Bogue and its limits, silos and inventory |
| §16 | Terminals, bulk logistics and imports: rail, barge, vessel, truck; demurrage; customs districts; replenishment |
| §17 | SCMs: fly ash (EIA-923 by plant; coal retirements), slag, calcined clay, natural pozzolans, limestone; sourcing, qualification, approved lists |

## Bind on
ADJ R-02, R-03, R-08, A-01 and A-02 (`planning/brenner/analyses/ADJ_lead_X1-X7.md`).

## Sources
- **B2 + X7.** FC-2 stage-wise heat and mass balances, volatile recycling, stock turnover, phase and PSD observations, campaign wear carried into the terminal state. Costs are per season window: the FC-2 Campaign runs 106–1,152 CPU-s against 600 s, so the budget is ≤ 1,800 CPU-s or a reduced-order rung.
- **B4 + X3.** Campaigns, outage enumeration × PDLP plus fix-and-relax, terminals, replenishment network simplex, imports and landed cost.
- **B1 + X2.**
  - matdb cards;
  - the Bond model refuses P80 < 70 µm, while raw meal is 59.6–84.2 µm;
  - KAT-4: Bogue misses SRM 2686a outside U (belite −4.90, aluminate +1.17);
  - the kiln-feed boundary with franken_aggregates (`fquarry-`).
- **Research.** R3 (matdb); R7 (methods; vendor kiln-AI claims are unaudited); R6 (EIA-923, USGS MIS districts, imports).
- **MOR_CASE Part C** (E200–E365).
- **P01** (`.mor/run-20261128T204029Z/raw/P01-FQ-value-levers.md`):
  - plant levers;
  - φ, the capacity-bound fraction, flips the ordering;
  - kiln fuel 2–5% is worth only ≈ $0.3–0.7M/yr at US fuel prices.
- **DR** (label it REPORT).

## Siblings
Read them to avoid collisions and to cross-reference. Never duplicate them.
- **P2.** Units, bases, ids, the conservation ledger. Use its types.
- **P3C.** Regulation §23 and carbon §24. Emissions *reporting* lives there; you own the emissions-*headroom* physics.
- **P4.** The gym §27. You define FC-2 world content and desks; P4 scores them.
- **P5A.** matdb §32 and the FQ seam §35. Cite its UA-FSIM and UA-FQ ids.
- **P5B.** The national twin §34 and imports data.

## Must-haves
- **Fidelity.** A reduced-order fidelity ladder, with truth axes per decision family in a strength-2 orthogonal array. No family validates its sibling; comparators are analytic or rung-2.
- **Campaign desk.** The Campaign season has a weekly anchor and a 24-month ± 8-week window. There is no Event/Hour kiln desk: a frozen vendor-APC baseline handles kiln moves.
- **Refractory.** Wear is charged daily. Deferred maintenance is an exploit (see the R2 §9 PX-CON list).
- **Capacity and inventory.** Capacity bases come from P2's types. Clinker produced to inventory is an exploit. Inventory uses a stepped run-off mark, never NRV (R-09).
- **Process CO₂.** GHGRP Subpart H's closed form, with factors 0.785 and 1.092, is a ledger identity. Verify both against the E-rows.
- **Solvers.** Per R-02: GATE-SOLVE-02 for FC-2 (≥ 40/50 within 2%), plus a bounded B&B for the integer residue.
- **SCMs.** EIA-923 *does* report fly ash by plant (DR:54 was wrong): 216 of 527 plants report a number. Model the supply decline from coal retirements. SCM qualification is an evidence state, and `source_qualification_claim` is hard-false.
- **Agent view.** For each desk, what an agent sees and may do in each world.

## Refusal blocks
- 176–189 (P2 used 160–175).
- 470–479 for FC-2-specific solver refusals (P5A used 450–457).
