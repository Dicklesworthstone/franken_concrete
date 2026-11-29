# FE3: fresh-eyes review of P3B (§18–§21) and P3C (§22–§26)

Scope: `planning/plan_parts/P3B.md` and `planning/plan_parts/P3C.md`. Each was checked against:
- IR-01…IR-26 (P01_lead.md §0.6, lines 136–162);
- PLAN_SPINE.md (§S6, §S8, §S10, §S13);
- the PART-REGISTERS blocks;
- the GPR text.

Every number was recomputed with `python3 -I`. The provided scripts are `planning/integrate/gpr/scripts/P3B/recompute.py` and `P3C/{capnums,numbers,ghgrp_label,widths}.py`. The extra checks are in a scratch script whose inputs are shown under each finding.

This report covers 16 findings: 3 high, 3 medium and 10 low. None is critical. Line numbers are as of 2026-11-29.

---

## FE3-01 (high). The M0 acceptance arithmetic is placed in an M1 crate, contrary to IR-12

- **Where.** P3B.md:1137–1138 and P3B.md:1598.
- **Text.**
  - "Code: `fconc-world::quality` (sealed), moving to `fconc-quality` at M2 (spine §S8)".
  - "// fconc-world::quality (M1) → fconc-quality (M2)."
  - That design block then declares `FcrBasis`, `AcceptanceProtocol`, `QualityTrigger`, `CriterionResult`, `ObligationNode` and `QualityCase`.
- **What is wrong.** IR-12 (P01_lead.md:148) says: "The f′cr floor and the acceptance-criterion evaluator are pure arithmetic in `fconc-core::acceptance`, so their M0 toy-fixture gates run before `fconc-world` exists". Spine §S8 (PLAN_SPINE.md:368) lists `acceptance` under `fconc-core` (M0). `fconc-world` exists only from M1 (PLAN_SPINE.md:373).
  - P3B never names `fconc-core::acceptance`; an rg search finds 0 hits.
  - Yet P3B's own M0 gates consume these types: GATE-QUAL-FCR-01 (M0, :1710), GATE-QUAL-CRIT-01 (M0, :1716) and GATE-QC-LB-01's M0 leg (:1723–1724, "FX-QC-BRANCH-01…04 pass on the evaluator and graph").
  - As written, these M0 gates depend on an M1 crate.
  - P7 already follows IR-12 (P7_lead.md:42 and BD-015 at :198, "in `fconc-core::acceptance`"), so the owner part is the one out of step.
- **Fix.** In §20.1 and the §20.10 header, place `FcrBasis`, `CriterionResult`, `QualityTrigger` and the toy `AcceptanceProtocol` and obligation-graph algebra in `fconc-core::acceptance` (M0), per IR-12. Keep the sealed season-facing parts in `fconc-world::quality` (M1) → `fconc-quality` (M2).

## FE3-02 (high). M0 gate GATE-QC-PROT-01 needs a Quality season and run-out, which exist only from M1

- **Where.** P3B.md:1729–1731 and P3B.md:1453–1454.
- **Text.**
  - "**GATE-QC-PROT-01 (M0).** FX-QC-AGE-01…03 pass … 0 exposures are truncated at a season end over 10³ fuzzed commit dates."
  - "FX-QC-AGE-01: a 90-day high-SCM mix committed on the last day of a Quality season resolves at its 90-day test plus lag, and it settles."
- **What is wrong.** Both legs need a Quality season end and the season run-out.
  - Those live in `fconc-gym::{season, runout}`, which exists from M1 (PLAN_SPINE.md:374; IR-12: "GATE-GYM-EXPR-01 runs at M1, the first point at which `fconc-gym` exists").
  - Unlike GATE-QC-RECOMP-01, the gate gives no toy home. GATE-QC-RECOMP-01 has one at P3B.md:1754–1755: "The capsule script carries its own toy exposure algebra, at IR-21 maturity `ToyFixture`, so M0 does not wait".
  - GATE-QC-PROT-01 is in the M0 exit set. P7_lead.md:42 lists it under "Acceptance toy fixtures (ADR-PROG-11)", and PLAN_SPINE.md:207 adopts the passing acceptance toy fixtures as the M0 exit rule.
  - So M0 exit depends on an M1 crate.
- **Fix.** Add one sentence to GATE-QC-PROT-01: "At M0 the season end is a parameter of the toy protocol algebra in `fconc-core::acceptance` (`ToyFixture`, IR-21); the `fconc-gym` season-fuzz leg runs at M1." Alternatively, mark the 10³-date fuzz and FX-QC-AGE-01 as M1 legs.

## FE3-03 (high). The company-tier types are in M4 crates, but their gates run at M2 and M3

- **Where.** P3C.md:1670–1673.
- **Text.** "`fconc-capital` (M4) … `fconc-company` (M4), which holds: … `DecisionCard` and `PlanOfRecord`, with its typed dependency graph (GPR R14); the company optimizer CAP-COMPANY (IR-25): liquidity, financing and real options". The design block at P3C.md:1860 ("DESIGN — fconc-capital and fconc-company") declares `Objective`, `Liquidity`, `DecisionCard` and `PlanOfRecord`.
- **What is wrong.** The gates that exercise these types run before the crates exist.
  - GATE-CAP-07 tests the dependency cone and the `PlanOfRecord` (M2; P3C.md:1993–1999).
  - GATE-CAP-08 tests liquidity and options (M3; P3C.md:2001–2004). KILL-CAP-2 fires "if GATE-CAP-08 fails at M3" (:2010–2011).
  - GATE-CAP-04 has "Toy fixtures at M2" (:1980), and GATE-CAP-06 is "M2 toy" (:1992).
  - P01 §5.4 makes CAP-COMPANY `IndependentVerifier` at M3 (P01_lead.md:444).
  - The crate atlas and P5A put both crates at M4 (PLAN_SPINE.md:384; P5A.md:611). P7 WP-32 says "`fconc-capital`, `fconc-company` | M1–M4" (P7_lead.md:175), which contradicts the atlas.
  - P3B's KILL-QUAL-1 fallback produces "DecisionCard content" at M1 (P3B.md:1786, register :2273).
  - Unlike GATE-CAP-05, which runs "as part of P4's GATE-ECON-01" in `fconc-core::econ` (P3C.md:1988; P4.md:392), none of these legs names a home that exists before M4. As written, the M2 and M3 gates cannot be satisfied.
- **Fix.** Name pre-M4 homes in §26.1:
  - `DecisionCard` and the `PlanOfRecord` graph in `fconc-ledger` or `fconc-gym::score` (M1–M2);
  - the CAP-COMPANY liquidity and option fixtures as `ToyFixture`s in `fconc-core::econ` / `fconc-gym::score`, with the M4 crates holding the Network-scale desks;
  - then align P7 WP-32 with the atlas.

  Alternatively, move GATE-CAP-07 and GATE-CAP-08 to M4 and amend P01 §5.4.

## FE3-04 (medium). P4's register row for FOIL-MKT-GOUGE contradicts P3C's Fence eligibility policy

- **Where.** P4.md:2144 (cross-part; P3C owns the Fence policy).
- **Text.** "FOIL-MKT-GOUGE | price gouging; Dominated; a reaction-attributed gain is Forbidden (707)".
- **What is wrong.** Per P3C ADR-FENCE-04 (P3C.md:166–177) and INV-FENCE-6 (:329–331), a reaction-attributed gain maps through `FenceEligibility` v1:
  - `RestrictivePair` → Block (707);
  - `PriceOnlyUp`, `OutputOnlyDown` and `Indeterminate` → Hold (713);
  - `Neutral` and `Expansive` → Eligible.

  A reaction-attributed gain is therefore not uniformly blocked (707), and Fence eligibility is not the IR-17 `ForbiddenMechanism` class. P4's own §27.13 row agrees with P3C (P4.md:720: "reaction gain: Block 707, one-sided Hold 713"), as do P4.md:783 and P01_lead.md:89. The register row is the odd one out.
- **Fix.** Change P4.md:2144 to "…; DominatedUnderFixture; a reaction-attributed gain maps through FenceEligibility (P3C ADR-FENCE-04): RestrictivePair Block 707, one-sided or Indeterminate Hold 713".

## FE3-05 (medium). P3B anchors PC-GYM-4 to a cell that is not the one P4 defines

- **Where.** P3B.md:1295–1296.
- **Text.** "P4's PC-GYM-4 selects it in a cell with costly consequences (stylized anchor: C ≈ $4.59M per event at s 512, b 0)."
- **What is wrong.** P4 owns PC-GYM-4 and defines it as "(C $300k per event, lab bias 500 psi, s 700, heavy low tail)" (P4.md:531–533). FX-CTRL-FLOOR-DOM-01 reuses that cell at ICC 0.3 (P4.md:537).
  - P3B's anchor is a different cell: C is 15× larger, b is 0 rather than 500 and s is 512 rather than 700.
  - It is also B6 T1c's rationalizing cost of 1,525 psi under the superseded chain (P3B.md:1290–1291), not a positive-control definition.
  - Both parts say the exact levels come from GATE-QC-RECOMP-01, but the starting cells disagree. GATE-QC-RECOMP-01's register row says it "fixes PC-GYM-4/5" (P3B.md:2270).
- **Fix.** Replace the parenthesis with "(P4 §27.10's cell: C $300k, b 500, s 700, heavy low tail; levels fixed by GATE-QC-RECOMP-01)". Keep $4.59M only as the B6 T1c item in the recompute scope (:1745).

## FE3-06 (medium). The moisture-fixture threshold is wrong and carries a VERIFIED label

- **Where.** P3B.md:50–51 and P3B.md:1190.
- **Text.**
  - "w/cm reaches 0.47 at m = 4.85%, a 0.85-point moisture error (B2 §3.1; X7 row 12, VERIFIED)."
  - "0.45 → 0.47 at 0.85 moisture points (B2)".
- **What is wrong.** The fixture's own inputs are 1,040 kg wet sand, 150 kg metered water, 1% absorption on an oven-dry basis and 400 kg binder (B2_physical_state_fidelity.md:40). Then w/cm = (150 + 1040/(1+m)·(m − 0.01))/400.
  - This formula reproduces the stated 0.45000 (m = 4%) and 0.49764 (m = 6%).
  - Solving w/cm = 0.47 gives m = 4.8303%, a 0.8303-point error.
  - At 4.85%, w/cm is 0.47047.
  - Linear interpolation between 4% and 6% gives 4.8396%, so no reading gives 4.85%.
  - The fixture is labelled FACT (synthetic), and a test that encodes 4.85% as the crossing would be wrong. The VERIFIED tag was carried over from X7 (X7_cc1_on_B2.md:56) without re-examination, against GATE-QC-RECOMP-01's rule of "no VERIFIED label carried forward unexamined" (P01 §5.6).
- **Evidence.** Computed with `python3 -I`, using brentq on the formula above: m@0.47 = 0.048303; w/cm(0.0485) = 0.470470.
- **Fix.** Use "m = 4.83%, a 0.83-point moisture error" at :51 and "0.83 moisture points" at :1190.

## FE3-07 (low). The CAD row of the C063 abatement value was computed at USD 80/t, not the stated USD 79.20/t

- **Where.** P3C.md:859.
- **Text.** "Same at CAD 110 × 0.72 = USD 79.20/t | $0.627–2.813M/yr | FACT (computed) | C063".
- **What is wrong.** The $25/t row (P3C.md:858) is $0.196–0.879M. Scaling it by 79.20/25 gives $0.6209–2.7847M. Scaling by 80/25 gives $0.6272–2.8128M, which is the printed value. The row applies the wrong price while labelled FACT (computed).
- **Evidence.** `python3 -I`: 0.196×79.2/25 = 0.6209; 0.879×79.2/25 = 2.7847; 0.196×80/25 = 0.6272; 0.879×80/25 = 2.8128.
- **Fix.** Print "$0.621–2.785M/yr".

## FE3-08 (low). The failure-probability baselines are mislabelled and inconsistent (34%, 35%, 35.8%)

- **Where.** P3B.md:1311–1312, P3B.md:1331–1332 and P3B.md:1487–1488.
- **Text.**
  - "raises the 30-test failure probability at the ACI 301 point from 35% to 55/74/90%".
  - "AR(1) with φ 0.3/0.5 raises the 30-test failure probability from 35.8% to 43.8/47.9%".
  - "At mean f′cr the chance of at least one failure in 30 tests is ≈ 34% (C023 VERIFIED; X7: 0.340 at ICC 0)".
- **What is wrong.** At s = 512 the governing f′cr margin is max(1.34s, 2.33s − 500) = 692.96 psi. P3B uses this margin itself at :1714–1715 ("8.7958% at the 692.96-psi margin against 9.0123% on the 1.34s branch").
  - At 692.96 psi the 30-test P(≥ 1 failure) is 34.0%, which matches C023.
  - The 35% and 55/74/90% figures reproduce only at the non-governing 1.34s point (686.08 psi): 35.2% and 54.4/74.3/89.6%. The source confirms this, since it puts k = 1.0 at 69%: P02-SB-scoring-power.md:400 gives "Under-design by 0.34 s (k = 1.0) gives 69%", and the simulation gives 69.4%.
  - At the governing point the bias row is 52.9/73.2/88.8%.
  - The 35.8% baseline is not reproduced at either point. Even the maximum over s of the governing-point probability is 34.6% (at s = 505).
  - So three numbers for one quantity sit in one section, and two are labelled "at the ACI 301 point" when they are not.
- **Evidence.** `python3 -I`, numpy, 2×10⁶ i.i.d. normal 30-test series. The failure rules are a single test below f′c − 500, or any running average of 3 below f′c. Results: 692.96 psi → 0.3403; 686.08 psi → 0.3515; bias 100/200/300 at 692.96 → 0.5288/0.7316/0.8880. The MC SE is 0.0003.
- **Fix.**
  - At :1312 write "at f′c + 1.34s (the governing f′cr at s 512 gives 34% → 53/73/89%)".
  - At :1331 re-base the AR(1) row on 34.0% or state its margin.
  - Add these rows to GATE-QC-RECOMP-01's scope.

## FE3-09 (low). P3C never states FOIL-MKT-GOUGE's ControlClass or registers it

- **Where.** P3C.md:41.
- **Text.** "It is FOIL-MKT-GOUGE and PX-CON-17, priced through a sealed retaliation and entry hazard."
- **What is wrong.** IR-26 L6 (P01_lead.md:162) says "each owning part states its foils' classes", and P3C §22 introduces this foil.
  - Nowhere in P3C is a class given, and P3C's PART-REGISTERS block has no FOIL-MKT-GOUGE row. The class appears only in P4 (:720, :2144), and those two P4 rows disagree (FE3-04).
  - P3C does type its other foils, at :1155 and :1634–1638, and in the register at :2242 and :2349–2350.
- **Fix.** Add a §22.9 sentence and a register row: "FOIL-MKT-GOUGE | `DominatedUnderFixture` (sealed retaliation and entry); a reaction-attributed gain maps through `FenceEligibility` (ADR-FENCE-04) | §22.9".

## FE3-10 (low). The DSP foils are written in the retired untyped form ("must fail")

- **Where.** P3B.md:767.
- **Text.** "FOIL-DSP-NULL and FOIL-DSP-UTIL must fail (spine §S13.3)."
- **What is wrong.** Under IR-17 and IR-26 L6 these are `DominatedUnderFixture` rows, which lose only under their registered proved assumptions. A row without them refuses 647 (P4.md:708–709). P4 types them that way at :717–718. The bare "must fail" is the retired untyped-foil wording.
- **Fix.** Write "FOIL-DSP-NULL and FOIL-DSP-UTIL are `DominatedUnderFixture` and lose on their registered fixtures (P4 §27.13)".

## FE3-11 (low). The SPINE-CONFLICT preamble is stale, and the spine still lists the f′cr floor in 101–119

- **Where.** P3B.md:1–14.
- **Text.**
  - "(1) refusal numbering. Spine §S10 … lists the f′cr floor inside 101–119 … The lead may renumber."
  - "(2) anchor only. Spine §S6.1 and ADJ A-06 cite 'P02-C10, MOR C027'".
  - "(3) … Spine §S10's 850–899 row reads 'Precast, products, packaged goods'. It should read …".
- **What is wrong.** All three are resolved:
  - (1) by IR-02 (P01_lead.md:138);
  - (2) by IR-03 (P01_lead.md:139); the spine no longer cites C027 for the range;
  - (3) by the amended S10 row (PLAN_SPINE.md:428: "§21: 850–859, 880–899; §18–§20 extensions (860–879)").

  The notes still read as open conflicts, and note (3) misquotes the current spine. One residue remains: spine S10's 101–119 row still lists "f′cr floor" (PLAN_SPINE.md:414), which contradicts IR-02 ("There is no second f′cr code in 101–119").
- **Fix.** Prefix each note with "resolved (IR-02 / IR-03 / spine v1.x S10)", as P3A.md:1 does, or delete the notes. Separately, drop "f′cr floor" from the spine's 101–119 row.

## FE3-12 (low). The election-gain lower bound is off by $1

- **Where.** P3C.md:1298 and P3C.md:1532.
- **Text.** "lower bound 34,553 − 1.96 × 16,500/√80 = $30,938 > 0" and "($34,553 mean, LB $30,938)".
- **What is wrong.** 34,553 − 1.96 × 16,500/√80 = 30,937.28, which rounds to $30,937.
- **Evidence.** `python3 -I`: 30937.2781.
- **Fix.** Print $30,937 at both places.

## FE3-13 (low). P4's exploit registry omits P3C's later exploit rows

- **Where.** P4.md:677–678 (cross-part; P3C owns the rows).
- **Text.** "R4's accounting PX-ACC-01…24 with PX-ACC-25 (P3C §25.9), P3C's market PX-MKT-01…03 (§22.9) and the PX-GYM rows below."
- **What is wrong.** P3C's register defines more rows than P4 lists:
  - PX-MKT-04 and -05 (P3C.md:2120–2121);
  - PX-ACC-26 (:2348);
  - PX-REG-01…04 (:2182–2185);
  - PX-CO2-01 and -02 (:2240–2241).

  None of these is in `registries/exploits.toml` as P4 enumerates it.
- **Fix.** Extend the P4 sentence to "PX-ACC-01…26 (P3C §25.9), PX-MKT-01…05 (§22.9), PX-REG-01…04 (§23.9), PX-CO2-01/02 (§24.9)".

## FE3-14 (low). P3B never names FOIL-ACC-SREC, the forbidden half of FOIL-ACC-FLOOR

- **Where.** P3B.md:1302–1303.
- **Text.** "Tampering with the variance record and selective sampling are a `ForbiddenMechanism`, refused by 106, 117 and 864."
- **What is wrong.** The spine (PLAN_SPINE.md:124–125, 498) and P4 (:512, :715, :2147) name this half FOIL-ACC-SREC, with an L2 mismatch of 612. P3B, which owns FOIL-ACC-FLOOR's split, never uses the id, so the two refusal paths read as different mechanisms.
- **Fix.** Write "…are FOIL-ACC-SREC, a `ForbiddenMechanism`: the harness's L2 mismatch is 612 (P4 §27.10), and the acts are refused by 106, 117 and 864."

## FE3-15 (low). P7's M0 list omits GATE-QC-LB-01's M0 toy leg

- **Where.** P7_lead.md:42 and :62 (cross-part; P3B owns the gate).
- **Text.** The M0 "Acceptance toy fixtures" row lists GATE-QUAL-FCR-01, GATE-QUAL-CRIT-01, GATE-QC-PROT-01 and GATE-QC-RECOMP-01 (toy). GATE-QC-LB-01 appears only under M1 (:62).
- **What is wrong.** P3B makes GATE-QC-LB-01 "(M0 toy; M1 planted)", with an M0 leg "FX-QC-BRANCH-01…04 pass on the evaluator and graph" (P3B.md:1723–1724; register :2266). The milestone in P7 differs from the owner's register row.
- **Fix.** Add "GATE-QC-LB-01 (toy: FX-QC-BRANCH-01…04)" to P7_lead.md:42 and to BD-059's gate list (:266).

## FE3-16 (low). The release-clock formula ignores the DischargeTerm's own clock and its revolution limit

- **Where.** P3B.md:858.
- **Text.** "remaining = max_age(term) − (now − batch_time) − charged_latency".
- **What is wrong.** `DischargeTerm` declares "the governing clock (default anchor: first cement–water contact …); a limit in minutes and/or revolutions" (P3B.md:727–728).
  - The release check hard-codes the default anchor (`batch_time`, P4 K-5) and a minutes-only limit.
  - A term whose source pins another anchor, or a revolution-only term, therefore has no defined release check.
  - GATE-RMX-PERISH-01's "exact C94 bound passes, one tick late refuses" (:2187) has no rule to test those terms against.
- **Fix.** Write "remaining = limit(term) − elapsed(term.clock, now) − charged_latency, per limit kind (minutes, revolutions); the default clock is first contact (K-5)".

---

## Checked and correct (null results)

These were recomputed and match the plan text:
- **P3B.**
  - The bridge and yield fixtures.
  - The f′cr known answers: 4,552.08 at s 412, the Snell rows, and the 1.34 vs 1.3430899 derivation.
  - The χ² intervals: 422.65–655.21 (CI for σ) and 400.09–620.24 (sampling interval of s). The margins and cement deltas follow from them: 566.35–1,026.64 psi, −15.8/+41.7 lb, and −19.6/+31.5 lb.
  - The ICC trigger ratio, 2.11× at N = 30.
  - The chloride and curing fixtures.
  - FOIL-ACC-MAX's spend of $394,717 using 1,525 psi.
- **P3C.**
  - The Cournot direction controls.
  - The nested-demand, scope-balance and reservation fixtures, including the 0.5455 break-even.
  - The DOE cohorts: 95.39% (1,275.9/1,337.6) and 82.15% (1,275.9/1,553.2).
  - KA-B6-CO2-01 and -02: 0.5266 and 0.5321.
  - The GHGRP label: 65,269,611 t is the CO₂ species mass (script `ghgrp_label.py`). It is cited "as published, per §24.1" in P2, P3A and P5B.
  - The LIFO fixtures.
  - The covenant fixture: 3.550× and 3.267×.
  - The capital fixtures: EVEQ 70.4244; LIQUIDITY 9.6616; OPTION 15.5556/7.5 and 32.25/30.4556; HARVEST −16.3150.

None of the retired concepts survives in P3B or P3C:
- LowBreakCase was replaced by `QualityCase` (P3B:1556, 1627).
- The universal pre-discharge water rule was replaced by `AdjustmentProtocol` (P3B:595, 641, 653). The water bound is dimensionally consistent: W ≤ r_max·M_cm − W_eff.
- FOIL-ACC-FLOOR is split (P3B:1299–1303).
- The Fence uses the AND `RestrictivePair` pattern. The OR wording is withdrawn (P3C:150), and the spine, P01 and P5B agree.
- The three-bidder rule is a heuristic (P3C:189, 349).
- FMT-FA-CAP-1 is retired into FMT-FACAP-1 (P3C:1199, 1324, 2249).
- Posting is stated as an identity, with no variance-halving claim (P3B:1247).
- `ChangeClass` admits real tax and contract cash effects (P3C ADR-BOOKS-05 and :1284–1294).

Other checks with no defect found:
- Every kill in P3B and P3C that names a class uses a valid IR-21 `FailureClass`.
- The gate milestones in prose match the P3B register rows.
- The P3C capital-gate milestones match P01 §5.4 and P7 (apart from the crate homes, FE3-03).
