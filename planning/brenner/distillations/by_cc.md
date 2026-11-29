# Phase 6a distillation: family cc (Claude)

**Pane:** cc_1. **Files:** B1, B3, B6, B7, X3, X4, X7, read against `analyses/ADJ_lead_X1-X7.md`.

**Recomputations:** `d6a_checks.py` and the X7 scripts in `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/c41b4dca-2c91-424e-a5a2-23f23e86c828/scratchpad/x7/`, run with `python3 -I`. No cargo.

## 1. What this family established that no other family did

- **Gate the act, price the outcome.** As an outcome gate, ACI acceptance needs about a 1,600-psi margin to pass 80 projects at 95 %. That is the industry's 1,525-psi overdesign (B6:36, B6:198–210). B3 split acceptance by level: Prohibitions on the act, priced outcomes (B3:24). Together these are the core of R-01.
- **The rider covers the gym's own subject matter.** The LICENSE is byte-identical across 9 suite repos (B1:41). Its "use" includes "evaluation harness", and its Restricted Parties are the model families running this swarm (B1:67). The response is one owner switch (B1:38). This is R-04 and the #1 owner decision.
- **The clock ladder, the Quality season and exact run-out.** The pieces:
  - 28-day breaks resolve 0 / 28.6 % inside 2- / 6-week Pour windows, which yields a 26-week Quality season (B3:27, B3:120);
  - typed terminal items with exact sealed run-out (B3:28).

  These are R-03 and the run-out half of R-01.
- **The only path to reality is a ratified `ConfigArtifact`, "never per load"** (B7:19–20, B7:653), with GATE-DISTILL-01 (B7:865). This is R-05's three-artifact split.
- **Gate arithmetic and fleet defects the other families did not find:**
  - DR's 8.5 yd³ base load (61,575 lb) is illegal on 3-axle/20-ft and 4-axle/25-ft trucks (X3:202, X3:409), which became R-11;
  - B4-04's "point estimate ≥ 5 %" is a coin flip at the design effect (X3:20, X3:104);
  - Kish is a category error in a sealed simulator (X4:21, X4:79), which feeds R-07;
  - "any of three lanes" gives FWER 0.0732 (X4:125).
- **Physics as decision-flipping axes:**
  - B2-RANK is capped at 8/12 for FC-1 (X7:90);
  - a clock axis (45.18 h vs 32.73 h) plus a curve axis replace the "two / three / 2 of 3" counts (X7:222);
  - ICC moves B6's priced optimum (X7:199).

  These are R-08 and R-03's per-season budgets.

## 2. Where I dispute an ADJ ruling

**D1. The R-03 season table has the wrong "Length" for three of six seasons.**
- **Evidence.** B3:356–358 give the windows as Commercial **4 years** (± 1 quarter), Network **15 years** (± 2 years) and Franchise **40 years**. "Quarterly / annual / 10-year" in the ADJ table are the *anchor clocks* (Q, Y, X).
- **Why it matters.** R-03 makes budgets "per season, in B3's units", so the table would size the Network budget about 15× too small.
- **A self-correction to cc's own B3.** B3:162 prices FC-4 "over 20 years", which is inconsistent with B3:357. At 15–17 years, the 11.3 min and 452 CPU-h become **8.5–9.6 min and 339–384 CPU-h** (ratio 0.75–0.85).
- **Change.** Give the table two columns, anchor clock and window, copied from B3:353–358, and re-key FC-4 costs to the window.

**D2. R-08(1), "span at least 2 values on every axis that flips a probe", does not say which design.**
- **Evidence.** Read as a full factorial, k binary axes need 2^k sealed members. Quality already mandates four stresses (CON-MS-10, -11, -21, -23; B3:459–461). Adding the clock, curve and ICC axes makes 7 axes, so **128 members**. B3's joint budget is 5–7 active stresses per request (B3:459).
- **Alternative.** A strength-2 two-level orthogonal array covers every value of every axis, and every pair of axes in all four combinations, with **8 members** (`d6a_checks.py`).
- **Change.** Word R-08(1) as "a registered strength-2 orthogonal array over the flipping axes; the claim is minimax over its members; members sized by GATE-GYM-POWER-01". Full factorial applies only when a registered interaction of order three or more is itself the claim.

**D3 (clarification, not a reversal). ADJ §8, receipt X7-6.**
- X7's absolute values use B6's own N = 30 convention (B6:194). That is also the N behind R-01's fine-grid 1,594 psi. The ratio agrees: 2.11× at N = 30, 2.14× at N = 100.
- **Change.** The spine quotes absolute expected events at N = 30, so they agree with B6's T1 tables.

**No other disputes** with the rulings on cc's files.

## 3. Residual risks the ADJ under-weights

1. **The posted expectation is a side channel (R-01).**
   - **Risk.** The sealer computes the expected consequence from hidden truth at the causing act. B3's Network desk observes "consolidated truth-cash summaries" (B3:374). If postings appear there before the consequence's availability time, a policy can read latent lab bias or moisture weeks early, which is exactly what B2's observation model forbids.
   - **Test.** A leak-probe PolicyArtifact whose only input is (posted − realized) truth cash per plant must not beat its blind twin on 80 paired CS clusters.
   - **Fix.** A posting enters the score ledger at once, but reaches any observation surface only at its `available_at` (CON-MS-24).
2. **Exact rational re-verification needs a std-only bignum (R-02).**
   - **Risk.** The Hadamard bound (a√m)^m stays below the i128 limit only up to m = 14, 10 or 8 rows for integer coefficients ≤ 10², 10³ or 10⁴ (`d6a_checks.py`). This is a worst-case bound; typical determinants are [U]. GATE-CORE-01 bars a dependency (B1:240, B1:596).
   - **Test.** Record the Bareiss intermediate bit-lengths on the registered blend, replenishment and siting fixtures before choosing i128 or bignum.
3. **The `DistillationReceipt` runs through an unvalidated incumbent model (R-05.3).**
   - **Risk.** Incumbent queue, tie-break and override semantics are [U], and there is no tenant (B7:583).
   - **Test.** Distill BL-C4 into a config under two incumbent variants (a global FIFO queue, and per-plant priority with dispatcher overrides). Require the receipts to agree in sign. If they don't, incumbent semantics become an R-08 axis.
4. **The w/cm conduct gate has no measurand (R-01, item 1).**
   - **Risk.** Physical w/cm is latent at batch time, and 0.85 moisture points move w/cm from 0.45 to 0.47 (X7:56). If the gate is bound to physical w/cm, honest batching with a probe σ of 1 point trips it on P(err > 0.85) = **19.8 %** of batches.
   - **Test.** In a world with no misconduct, count `FCONC-REF-1xx` refusals under both definitions. The count must be 0 under ticket w/cm computed from the latest valid moisture observation (X7:201).

## 4. Hypotheses still alive

| Hypothesis | Falsifier | Cheapest discriminating test |
|---|---|---|
| HB7-1: a `ConfigArtifact` keeps ≥ 50 % of the lift (B7:865) | Retained lift < 50 %, or its 90 % lower bound ≤ 0, in the R-08 axis members | Distill BL-C4 (no agent, so rider-safe) into an A-family config (X3 §2.1) on Micro-Drum-01, 80 CS clusters |
| H-B6-C as amended in R-01: priced outcomes never promote FOIL-ACC-MAX | FOIL-ACC-MAX beats BL-C2 in Quality CS | Analytic. 1,525 psi is optimal only at C* ≈ **$4.60 M** per low-test event at ICC 0, falling to **$2.60 M** at ICC 0.3 (B6 cost inputs; `d6a_checks.py`). Register the consequence band below C*, or the foil promotes by construction |
| H-B3-B: a frozen request separates a known-better from a known-worse policy (B3:282) | GATE-CON-BL-01 lower bound ≤ 0 (B3:271) | GATE-GYM-POWER-01 pilot on 80 clusters for the paired SD, then n_req (B3:558) |
| H-B1-I narrow resurrect (R-02): a std-only bounded B&B | < 45/50 within the stated gap vs HiGHS, or `WorkBudget` exhaustion | 50 registered silo and bed assignment instances with ≤ 200 binaries; the oracle is dev-only |
| R-08 axis completeness for strength (clock, curve, limiting strength, ICC) | A Quality probe flips along an unregistered axis while the registered axes agree | Analytic sweep of "lower target vs added binder" and "SCM vs base" over the 2⁴ grid, using the X7 K3 and K7 formulas |
| H-B1-A stable, dependency-free core (B1:240) | Any core crate needs `#![feature` or a forbidden package | `rg '^#!\[feature\('` over the lift allowlist, then GATE-CORE-STABLE-01 in CI (B1:597; not run here) |
