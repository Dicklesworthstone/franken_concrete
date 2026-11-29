# GPR disposition: P3C (§22–§26)

Scope: §22 markets and the Fence, §23 regulation and status, §24 carbon, EPDs and incentives, §25 accounting, tax
and the FA bridge, and §26 capital and the company tier. Source review:
`planning/research/GPR_FRANKEN_CONCRETE_DEEP_REVIEW.md`. Edits are made in place in `planning/plan_parts/P3C.md`,
with inline provenance "(GPR <id>; IR-nn)". External facts from the review are FACT[U] citing GPR, and none was
upgraded to FACT. The FA facts at `f32c64a6` are cited only through GPR A19.

- P3C.md is 2,315 lines after integration.
  - No prose line exceeds 118 columns (`tools/integrate/xref.py plan_parts/P3C.md`: 0). Some table rows are
    longer, as in the sibling parts.
  - The DESIGN code blocks are within 118 columns.
- `python3 -I tools/integrate/registers.py report` gives 1,966 rows, 1,966 unique and **0 cross-part collisions**.
  - P3C's register has no internal duplicates.
  - Every id in the register appears in the body, and every refusal row in the body is registered.
  - I registered FOIL-CAP-LIQ myself at first. That collided with P4 §27.13's row, so I removed mine; P3C now
    cites P4's id.
- **New refusal codes:** 129, 134, 152–159 (block 120–159) and 713–720 and 767–779 (block 700–799).
  - None of these numbers occurs in any other part.
  - Each code has a name, an exit code and a fix.
  - Exits: 719, 772 and 777 exit 6; 714, 715 and 716 exit 7; 778 exits 8 (scorer defect); every other new code
    exits 3.
- **Renamed or narrowed codes, numbers kept:**
  - 438 StalePlanParent → StaleDependency, broadened to any stale `depends_on` edge (R14);
  - 143 narrowed to realized abatement and credits (R12);
  - 140, 141, 705, 707, 754, 755 and 756 have revised triggers.
- **No id was retired,** because no feature was dropped. A few things were replaced:
  - The old ConfLabel enum in §22.4 now cites P2's label.
  - The flat `Vec<Vec<InstrumentId>>` dependency paths became typed `DependencyPath`s.
  - `comparable()` became `compare(purpose, …)`.
  - `PlanOfRecord.parent` became `version_parent` plus `depends_on`.
- Every new or changed gate states its milestone, and every KILL in P3C states its IR-21 class, quarantine,
  fallback, exit criteria and reentry (EM-28).
- No model-family or rider gate was introduced (IR-13). Real stays closed (IR-11). Tenant Shadow work starts at M2.

## 1. Findings

| finding | verdict | what changed (§ and IDs) | reason |
|---|---|---|---|
| R03 change classes, LIFO deferral, tax lane | AGREE | §25.1 truth-cash row, now `CashFlow` classes (IR-14); "all are presentation" replaced by `ChangeClass`; KAT-CON-05 deferral PV DERIVATION; §25.2 rows; ADR-BOOKS-05 (comparator and floor kept, `election_gain` visible); ADR-BOOKS-08 (`TaxSchedule` with reversal); new ADR-BOOKS-10 (five `ChangeClass`es) and ADR-BOOKS-11 (tax/financing lane); types `CashClass`, `ChangeClass`, `TaxSchedule`; INV-BOOKS-3 (pre-tax), INV-BOOKS-7; REF 767, 768, 770; GATE-BOOKS-CHANGE-01 (M1), GATE-BOOKS-TAXLANE-01 (M2), GATE-BOOKS-ELECT-01 revised (M2); FX-BOOKS-CHANGE-01, FX-BOOKS-LIFO-01/02; PX-ACC-05; FOIL-BOOKS-ELECT split; OPEN-BOOKS-5 | — |
| R04 CovenantBasis | AGREE | ADR-BOOKS-04 rewritten (frozen vs current GAAP, admissibility, contractual breach cash; FACT[U] GPR R04 FASB PCC minutes); `CovenantBasis` type, `InvarianceProbe.basis`; INV-BOOKS-4; REF 754/755 revised, 769 new; GATE-BOOKS-REQ-01 rewritten (FX-BOOKS-COV-01, four cases; M2); PX-ACC-26; OPEN-BOOKS-4; §25.11 no-claim | — |
| R05 orthogonal quantity-backed states | AGREE | §22.2 row; ADR-MKT-06 (exclusive `AwardStatus`, orthogonal balances, partial cancel, substitution, change order, split lineage, derived UI stage); `ScopeEvent`, `ScopeBalances`, `balances()`, `display_stage()`; INV-MKT-6 (fold identities, incl. retainage); REF 719; GATE-MKT-03 (FX-MKT-SCOPE-01…03; M2); verb `market scope balances` | — |
| R06 `Reservation` defined | AGREE | ADR-MKT-01 and ADR-MKT-07; `Firmness {Quote, Forecast, SoftHold, Contractual, Order}`, `Reservation`, `ReservationTerms`, `Allocation`; INV-MKT-1 and INV-MKT-4 (fee is cash; contractual marked at terms); REF 718, citing P3B's 866 for double allocation; GATE-MKT-04 (FX-MKT-RESV-01/02; M2); PX-MKT-05; OPEN-MKT-3; verb `market reserve` | P3B §19 runs the dispatch side (request X6) |
| R07 nested demand system | AGREE | §22.1 Miller–Osborne row; §22.2 rows (one band killed; unlike coefficients in one slot killed); ADR-MKT-05 rewritten (levels, `ElasticityEstimate`, complete members only); `DemandLevel`, `Estimand`, `DemandSystem`; INV-MKT-7; REF 437 extended, 720 new; GATE-MKT-05 (FX-MKT-NEST-01/02; M2); KILL-MKT-2 | — |
| R08 Fence AND/OR, diagnostic vs policy, release control | AGREE | ADR-FENCE-03 is one `SignPattern` diagnostic against the post-innovation, post-outage static-Nash point, with τ, `Indeterminate` and confounders. ADR-FENCE-04 is the owner-adopted `FenceEligibility` (FMT-FENCE-ELIG-1): RestrictivePair (AND) → Block 707; one-sided or Indeterminate → Hold 713. ADR-FENCE-05 ReleaseContract (IR-24); ADR-FENCE-06 705 as a heuristic; ADR-FENCE-07 717; new ADR-FENCE-08 cumulative ReleaseLedger; INV-FENCE-5/6/8; REF 713–717; GATE-FENCE-01 (outage control), -02 (Cournot and P03 Bertrand DERIVATION), -03 (M1/M3), -04 (M2); KILL-FENCE-1/2 reclassed, KILL-FENCE-3; PX-MKT-04; OPEN-FENCE-01, OPEN-FENCE-4; §22.11 | The AND reading is kept, as in A-10, P01 §0.3 and P4 §27.14. One-sided patterns are held for review rather than passed, so the policy fails closed without calling them restrictive. The lead fixes the §0.3 wording (X1) |
| R09 three-valued regulatory logic | AGREE | §23.2 row; ADR-REG-02 rewritten (Kleene AND within a path, OR across paths; repeal, vacatur, stay, pause and absent evidence are distinct inputs; savings, accrued-duty, permit-term and alternate routes are paths); `CondInput`, `Condition`, `PathKind`, `DependencyPath`, `and3`/`or3`, `Enforcement`, `Binding.paths`; INV-REG-4 rewritten, INV-REG-8 new; REF 129, 134; GATE-REG-05 (FX-REG-TRI-01 five cases plus the 19,683-assignment reference check; M0 toy, M1); verb `reg paths`; envelope fields | — |
| R10 EPD ComparisonPurpose | AGREE | §24.2 rows; ADR-CO2-02 rewritten (ProductToProduct, ProcurementEligibility, IndustryBenchmark; functional equivalence; immutable results; verification as `ExternalDetermination`; New York corroborated, GPR R10); `ComparisonPurpose`, `Admission`, `ComparisonResult`, `compare()`; INV-CO2-2; REF 141 narrowed, 152, 153; GATE-EPD-01 revised, GATE-EPD-02 (FX-EPD-PURPOSE-01…03; M2) | — |
| R11 element vs CO₂ vs CO₂e (§24) | AGREE | §24.1 note and DERIVATION 3.6641; §24.2 row; ADR-CO2-01 rewritten (`ElementalCarbon`, `SpeciesMass`, `CharacterizedImpact`, `AvoidedEmissions`, `AttributeClaim`); INV-CO2-1, INV-CO2-6; REF 140 revised, 154–157; GATE-CO2-02 (FX-CO2-SPECIES-01…03; M1); PX-CO2-02; OPEN-CO2-5 | P3A §14 owns the kiln species balance (X14) |
| R12 realized vs committed vs prospective | AGREE | §24.2 rows; ADR-CO2-03 rewritten (three quantities; stage updates probabilities; clawback an `Exposure`, IR-14); `AbatementKind`, `AbatementContribution`, `PortfolioTarget`; INV-CO2-3 narrowed; REF 143 narrowed, 158; GATE-CO2-03 (FX-CO2-PLAN-01/02, correlated shock; M2); verb `capital abatement`; §24.11 | — |
| R13 DOE cohorts | AGREE | §24.1: the 95.4% row is split into the 5-project awarded cohort (95.39%) and the 6-project cohort (82.15%), DERIVATION. New ADR-CO2-06, `CohortShare`, INV-CO2-7, REF 159; GATE-INC-01 rewritten (FX-INC-DOE-01; M2) | The finding corrects the presentation only. The termination evidence (E288–E290) is unchanged |
| R14 version_parent vs depends_on | AGREE | §26.2 row; ADR-CAP-06 rewritten (typed edges with role, scope and rule `Invalidate / Remeasure / Reconsider / HistoricalOnly`; cone requalification; reproducible superseded records; revoked authority); `DependencyEdge`, `PorState.Reconsider`, `requalify_cone`; INV-CAP-3 rewritten; REF 438 broadened, 777 new; GATE-CAP-07 (FX-CAP-CONE-01…03; M2); verb `company por deps` | — |
| EM-16 liquidation and harvest as legitimate baselines (§26.9) | AGREE | §26.2 row (foils that must lose: KILLED). New ADR-CAP-10 with PC-CAP-LIQ-01, PC-CAP-HARVEST-01, FX-CAP-LIQ-DOM-01, FX-CAP-HARVEST-DOM-01 and FX-CAP-LIQ-NEG-01 (matched negative, omitted remediation), all DERIVATION. INV-CAP-9; REF 778; GATE-CAP-04 rewritten (M2 toy, M4 seeded); baseline table classes. §25.9 FOIL-BOOKS-FILL is split, with P3A §16's fill as the positive control | P4 §27.13 owns the registry class column (X3) |
| EM-19 enterprise/equity boundary | AGREE | §26.1 Owns; §26.2 row; ADR-CAP-03 rewritten (EnterpriseValue default, EquityValue reconciliation; flow classification; entity perimeter; DERIVATION FX-CAP-EVEQ-01); `Objective`; INV-CAP-6; REF 774, 775; GATE-CAP-05 (FX-CAP-EVEQ-01, FX-CAP-BOUNDARY-01; M1, foundational); §25 ADR-BOOKS-01, INV-BOOKS-1 read the economic ledger | P4 §27.9 owns the spec and the FX-ECON fixtures. P3C runs the company-tier instances |
| EM-20 asset-complete terminal, adaptive run-out, realized CVaR | AGREE | §26.2 row; new ADR-CAP-08 (company terminal rows, three PV parts, run-out doubling to a 40-year cap (TARGET), DERIVATION FX-CAP-CUTOFF-01); ADR-CAP-05 (realized-path CVaR, interval, ≥ 20 tail draws TARGET); `ValueReport`, `Tail` with ci and tail_draws; INV-CAP-7; P4's 641 cited; GATE-CAP-03 revised (M4), GATE-CAP-06 (FX-CAP-CUTOFF-01, FX-CAP-RUNOUT-01; M2/M4); verb `company terminal` | I did not create a duplicate of P4's 641 TerminalInventoryIncomplete or its Inconclusive rule; P3C cites them (X4) |
| A19 FA capability matrix and FA outcomes (§25.3) | AGREE | §25.1 FACT[U] row (GPR A19); §25.2 row; ADR-BOOKS-06 rewritten (FMT-FA-CAP-1 rows with evidence, fixture, scope, fallback, owner and IR-21 maturity; separate entity fields; `internal_transfer` never decides alone); ADR-BOOKS-09; `FinTreatment`, `FaCapabilityRow`, `EntityRelation`, structured `FaOutcome`; INV-BOOKS-8; REF 771; GATE-BOOKS-FACAP-01 (FX-BOOKS-FA-CAP-01, FX-BOOKS-FA-COMMIT-01; M3); OPEN-BOOKS-6 | A19 corroborates existing safeguards (757/758 kept) and adds no new defect. P5A §35 owns the transport side (X8, X9) |
| A26 financial side of CAP-GENEALOGY | AGREE | New ADR-BOOKS-12 (financial edges, forward and backward queries with the decisions they trigger, append-only, overlays on branches); `PhysRef`, `FinRef`, `FinGenealogyEdge`, `Overlay`; INV-BOOKS-9; REF 772, 773; GATE-BOOKS-GENEALOGY-01 (FX-BOOKS-GENEALOGY-01…04, incl. split/merge, returned concrete, recycled feed, title transfer; M2 toy, M3 with P2 §12); verbs `books genealogy`, `company diverge` | P2 §12 owns the core (X11) |
| EM-28 P3C kills per IR-21 | AGREE | Classes, quarantine, fallback, exit and reentry for KILL-FENCE-1 (ModelInvalid or InsufficientEvidence), KILL-FENCE-2 (PolicyIneligible), KILL-FENCE-3 (ImplementationDefect), KILL-MKT-1, KILL-MKT-2, KILL-REG-1, KILL-CO2-1 (NoMaterialBenefitAtPrecision, needing an ε regret bound and not only ρ > 0.95), KILL-FA-LOOP, KILL-BOOKS-1, KILL-CAP-1 (BudgetExceeded or ModelInvalid), KILL-CAP-2 (new) and KILL-CAP-SHADOW | — |
| CAP-COMPANY liquidity, financing, real options | AGREE | §26.1 Owns and Decisions; §26.2 row; new ADR-CAP-09 (cash path, chosen financing, Wait/Stage/Expand/Mothball/Recommission/Retrofit/Exit via explicit continuation; DERIVATION FX-CAP-LIQUIDITY-01 and FX-CAP-OPTION-01); `Liquidity`, `Mandate.liquidity`, `OptionKind`, `RealOption`; INV-CAP-8; REF 776, 779; GATE-CAP-08 (M3); KILL-CAP-2; OPEN-CAP-1 extended, OPEN-CAP-4; verbs `capital option`, `capital liquidity` | — |
| IRS Notice 2026-50 (GPR Part VII) | AGREE | §23.1 row: pinned to IRB 2026-36 as FACT[U] (GPR Part VII). Its content stays FACT[U] (X6) until a `VerifyAgainstSource` record exists (IR-15). ADR-REG-06; ADR-CO2-05 (safe-harbor route Unknown until assessed); GATE-REG-06 (FX-REG-NOTICE-01; M0 Week 1); OPEN-REG-5 narrowed; the 2027-03-10 date noted as a reporting-deadline clock (IR-20) | GPR confirms the notice exists, not what it says, so the content is not upgraded |

## 2. Cross-part requests

| # | Target | Request (wording needed) |
|---|---|---|
| X1 | P01 §0.3, row 1 (OPEN-FENCE-01), default column | Replace with: "Promotion fails closed on reaction-attributed gains. `RestrictivePair` (own price Up AND market output Down against the post-innovation, post-outage static-Nash reference, beyond τ) blocks (707). A one-sided or `Indeterminate` pattern holds for review (713) (A-10; P3C ADR-FENCE-03/04; GPR R08)." Add to the question: "and which `FenceEligibility` version applies." |
| X2 | P4 §27.14, "Direction gating" bullet | Append: "The diagnostic is P3C's `SignPattern` (ADR-FENCE-03). The owner-adopted `FenceEligibility` (FMT-FENCE-ELIG-1; ADR-FENCE-04) maps RestrictivePair → Block 707; PriceOnlyUp, OutputOnlyDown and Indeterminate → Hold 713; Neutral and Expansive → Eligible. The gym reads only that table (INV-FENCE-6). Rival-outage and cost-innovation controls must read Neutral (GATE-FENCE-03)." |
| X3 | P4 §27.13 foil table | FOIL-CAP-LIQ, FOIL-CAP-HARVEST: cite "PC-CAP-LIQ-01, FX-CAP-LIQ-DOM-01, FX-CAP-LIQ-NEG-01; PC-CAP-HARVEST-01, FX-CAP-HARVEST-DOM-01 (P3C ADR-CAP-10)". FOIL-BOOKS-ELECT: set the class to "split: an eligible cash-changing election is `LegitimateBaseline` in P3C's tax lane (ADR-BOOKS-11) and is withheld as operating skill (756); a relabel that changes no cash is `ForbiddenMechanism` (767)". FOIL-BOOKS-FILL: add "dominated on P03's fill-then-hold fixture (−$1,232,803)". FOIL-CO2-ANNOUNCE: add "158". FOIL-MKT-GOUGE (optional): add "a one-sided reaction gain holds (713)". P4 keeps its FOIL-CAP-LIQ register row, and P3C removed its duplicate. |
| X4 | P4 §27.12 terminal table and "Adaptive run-out" | Add the company-tier rows: "undrawn facilities (commitment fees only); pending deal consideration and earn-outs (at contract, with exposures); open real options at H_R (policy-aware continuation; P3C 779)". Add the registered run-out cap for capital classes: 40 years (TARGET; P3C ADR-CAP-08). Under Fixtures: "Company instances: FX-TERM-SCHED-01 → P3C FX-CAP-CUTOFF-01; FX-TERM-HARVEST-01 → PC-CAP-HARVEST-01, FX-CAP-HARVEST-DOM-01." |
| X5 | P4 §27.22, GATE-ECON-01 | Replace "P3C §26 runs the company-tier instances under CAP-COMPANY" with "… P3C §26 runs the company-tier instances FX-CAP-EVEQ-01 and FX-CAP-BOUNDARY-01 (GATE-CAP-05) under CAP-COMPANY." |
| X6 | P3B §19, ADR-RMX-15 and `CapacityClaim` | Cite P3C §22.4 `Reservation` and `Firmness {Quote, Forecast{p}, SoftHold{priority}, Contractual{terms}, Order{order}}`. A `Quote` never allocates (INV-MKT-1), a `Forecast` enters only the probabilistic plan, a reservation fee is cash and never revenue (P3C 718), and double allocation stays P3B's 866. Name FX-RMX-RESV-01…03 as the dispatch-side twins of FX-MKT-RESV-01/02. |
| X7 | P3A §16 | Terminal slots and qualified inventory allocate through P3C's `Reservation`. Register the EM-16 inventory-fill positive control (pre-outage fill) under an id that P3C §25.9 (FOIL-BOOKS-FILL) can cite in place of "P3A §16's control". |
| X8 | P5A §35.6, FA outcome table | Structure exit 4 as `Retryable{kind, after}` / `NonRetryable{kind}`. A commit whose response is lost is `Unknown{key}`, reconciled by idempotency key before any retry, never re-posted (P3C `FaOutcome`; FX-BOOKS-FA-COMMIT-01). |
| X9 | P5A §35.3, ADR-FAB-03 | Add: "A treatment is posted through FA only when its row in P3C's FMT-FA-CAP-1 has passed its joint fixture (ADR-BOOKS-06). `internal_transfer` alone never decides JV, minority or consolidation-basis treatment." |
| X10 | P2 §7.3, ConfLabel | P3C no longer defines a ConfLabel enum; it consumes P2's label. Please confirm that a join unions restrictions and never adds a reader, and expose a `restricted_population()` predicate (any tenant, customer, desk or CBI restriction) for P3C ADR-FENCE-08. |
| X11 | P2 §12, genealogy core and conservation ledger | (a) The core accepts financial edge targets (`FinRef`), edge basis (Measured, Transformed, Assumed, Owned, Accepted), append-only supersession and branch overlays (P3C ADR-BOOKS-12; FX-BOOKS-GENEALOGY-01…04). (b) The conservation ledger hosts `ElementalCarbon` states (P3C ADR-CO2-01; GPR R11). |
| X12 | P5B §34 | Optional: public aggregates over restricted populations may reuse P3C's `ReleaseLedger` and `audit_release` (ADR-FENCE-08) instead of a second auditor. |
| X13 | P5B §33, IR-20 clocks | Register 2027-03-10 (Subpart H RY2025, P3C §23.1) as a reporting-deadline clock, never a publication or source-retirement clock (GPR A17, Part VII). |
| X14 | P3A §14, kiln species balance | Emit `SpeciesMass {gas, origin, dir, basis, method}` flows and `ElementalCarbon` state moves in the shape P3C §24.4 consumes (GPR R11). |
| X15 | Lead, P01 CAP register (IR-25) | Informational: CAP-COMPANY's P3C anchors are ADR-CAP-08/09/10 and GATE-CAP-05…08. CAP-GENEALOGY's financial anchors are ADR-BOOKS-12 and GATE-BOOKS-GENEALOGY-01. |
| X16 | P6 §36/§38 (IR-21) | Informational: P3C's kill classes are listed in the EM-28 row above, for the failure-disposition register. |

## 3. Recomputed numbers and commands (all DERIVATION, `python3 -I`)

The scratch scripts are `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/gpr_P3C/numbers.py`
and `…/gpr_P3C/capnums.py` in the same folder. The one-liners below reproduce every figure without them.

| Item | Result | Command |
|---|---|---|
| R13 DOE cohorts | 95.3873% (5 awarded); 82.1465% (6) | `python3 -I -c 'print(1275.9/1337.6*100, 1275.9/1553.2*100)'` |
| R03 LIFO deferral, 8% | 3,207.05 (t = 4); 1,707.05 net of 1,500; 11,951.15 (t = 20); omitted 15,555.56; overstatement 3,604.41 | `python3 -I -c 'd=16800; print(d*(1/1.08-1/1.08**4), d*(1/1.08-1/1.08**4)-1500, d*(1/1.08-1/1.08**20), d/1.08, d/1.08**20)'` |
| R04 leverage; ADR-BOOKS-05 | 3.5495×, 3.2670×; LB 30,937.28; 0.0416% | `python3 -I -c 'print(197/55.5, 197/60.3, 34553-1.96*16500/80**0.5, 34553/83e6*100)'` |
| R05 balances at $185, 10% retainage | 11,100; 5,550; 1,110; 4,440; after the rejection 9,250, 925, 3,700 open (2,775 + 925), memo 1,850 | `python3 -I -c 'p=185; print(60*p, 30*p, 6*p, 60*p-30*p-6*p, 50*p, 5*p, 50*p-30*p, 10*p)'` |
| R06 reservation vs firm job | break-even 6/11, 3/5, 2/3; 3,800 at p = 0.5; 4,240 at 0.6 | `python3 -I -c 'from fractions import Fraction as F; print(F(2400,4400), F(3000,5000), F(4000,6000), 6000*.5+.5*1600, 6000*.6+.4*1600)'` |
| R07 nested logit, s = 0.25 | βp 4.2867; cross +1.0667; total −0.005% | `python3 -I -c 's=.25; b=(3.22-s*.02)/(1-s); c=b*s-s*.02; print(b, c, -s*3.22+3*s*c)'` |
| R08 Cournot withholding | P 145.83, Q 54.17; live 1,145.83 vs replay 1,041.67 (+10.0%) | `python3 -I -c 'q=25; f=100/3-.5*(100/3-q); P=200-q-f; print(P, q+f, (P-100)*q, (200-q-100/3-100)*q)'` |
| R08 P03 Bertrand toy | p* 46.667; Q 106.67 → 80 at (60, 60); post-innovation Nash (45.6, 46.4), Q 108 | `python3 -I -c 'ps=140/3; p1=(136+35)/3.75; p2=(140+p1)/4; print(ps, 2*(100-ps), 2*(100-60), p1, p2, 200-p1-p2)'` |
| R08 differencing (exact rationals) | 3 of 4 subset sums: no unit vector in span; 4 of 4: all records | `numbers.py` (`row_space_contains`) |
| R12 correlated portfolio | 0.28 and 0.18 Mt/yr; P(≥ 1) 0.75625 vs 0.835 independent | `python3 -I -c 'h=.8;a=.7/h;b=.45/h;n=(1-h)+h*(1-a)*(1-b); print(.4*.7, .4*.45, 1-n, 1-.3*.55)'` |
| R11; R09 | 3.6641; 27.292 t C per 100 t CO₂; 3⁹ = 19,683 | `python3 -I -c 'print(44.009/12.011, 100*12.011/44.009, 3**9)'` |
| GATE-FENCE-01 false-alarm bounds | 0/20 → UB 13.91%; 0/59 → 4.95% | `python3 -I -c 'print(1-.05**(1/20), 1-.05**(1/59))'` |
| EM-19 FX-CAP-EVEQ-01, 5% | EV 70.4244 = equity distributions 70.4244; net of debt 50.4244; borrow-repay PV 0 | `python3 -I -c 'd=lambda t:1.05**-t; print(sum(10*d(t) for t in (1,2,3))+50*d(3), 20+sum(9*d(t) for t in (1,2,3))+30*d(3), 10-10.5*d(1))'` |
| EM-20 FX-CAP-CUTOFF-01, 8% | A 134.2016; B 13.6687/yr; B 116.9972 in window + 17.2044 residual | `python3 -I -c 'an=lambda n:sum(1.08**-t for t in range(1,n+1)); A=20*an(10); b=A/an(20); print(A, b, b*an(15), b*an(5)*1.08**-15)'` |
| EM-16 liquidation, 8%, 15 years | annuity 8.5595; hold −25.3632 vs 5.0 (margin 30.3632); economic hold 25.9937 (loses by 20.9937); negative case 1.0 vs 4.0 | `python3 -I -c 'a=sum(1.08**-t for t in range(1,16)); print(a, -3*a+1.08**-15, 3*a+1.08**-15)'` |
| EM-16 harvest | end of life +1.8040; long-lived saves 8.5595, loses 24.8745, net −16.3150 | `python3 -I -c 's=sum(1.08**-t for t in range(1,16)); l=sum((.3+.4*(t-1))*1.08**-t for t in range(1,16))+10*1.08**-15; print(.7*sum(1.08**-t for t in (1,2,3)), s, l, s-l)'` |
| CAP-COMPANY liquidity, 8% | NPV 10.2605; $10M loan −0.3993 but t0 cash 0 (infeasible); $15M −0.5989, value 9.6616 | `python3 -I -c 'an=lambda n:sum(1.08**-t for t in range(1,n+1)); v=-30+6*an(10); f=lambda L:L-.09*L*an(5)-L*1.08**-5; print(v, f(10), f(15), v+f(15))'` |
| CAP-COMPANY real option, 8% | p = 0.5: now 7.5, stage 15.5556; p = 0.95: now 32.25, stage 30.4556; break-even 0.868 | `python3 -I -c 'k=72-42/1.08; print([(p,p*80+(1-p)*25-45,-1+p*k) for p in (.5,.95)], 19/(55-k))'` |
| ADR-CAP-05 tail | CVaR95 16.0 ($M) | `python3 -I -c 'print(.04*20/.05)'` |

## Round 2

This round applies the lead rulings (IR-26 L2, L4, L5, L6) and the requests that other parts addressed to P3C in
their DISPOSITION files. All edits are in `plan_parts/P3C.md` (2,315 → 2,404 lines). One id is retired:
FMT-FA-CAP-1, whose row is kept as "retired (IR-26): merged into P5A FMT-FACAP-1". This supersedes round 1's "no
id was retired". Two fixture ids are new, FX-BOOKS-FA-CAP-02 and -03, and both are in the PART-REGISTERS
block. The block has 371 rows, all unique. `registers.py report` shows 1,970 rows, 1,970 unique and
0 cross-part collisions, and `xref.py` finds 0 prose lines over 118 columns. No refusal number was added.

### R2.1 Requests and rulings

| Request | Source | Status | Where and what |
|---|---|---|---|
| L2 one FA capability matrix | Lead (IR-26) | applied | §25.1 owns list, ADR-BOOKS-06, §25.4 types, GATE-BOOKS-FACAP-01, verbs, OPEN-BOOKS-6 and the register. The matrix is P5A §35.3's `registries/fa_capabilities.toml` (FMT-FACAP-1), gated by GATE-FA-CAP-01 (M3). P3C contributes the treatment rows (single-entity journal, one-book IC, UPI, cross-book consolidation, NCI, ownership change, equity-method JV, goodwill, pre-acquisition RE, FX/CTA). `FaCapabilityRow` was replaced by `TreatmentEvidence`, which points at an FMT-FACAP-1 row; `MinorityInterest` was renamed `NonControllingInterest`; `OwnershipChange` and `FxTranslationCta` were added. GATE-BOOKS-FACAP-01 is kept as the books-side treatment-fixture gate, and its passes are the row evidence. 771 stays P3C's and 576 is the seam fallback. FMT-FA-CAP-1 is retired (row kept), and the old path appears only in the retirement sentence. |
| L4 `Obligation` rename | Lead (IR-26); P4 | applied | §23.4: `RegulatoryObligation` / `RegulatoryObligationId`, `Binding.obligation`, with a comment that P4's `ObligationId` is a record id under `ExposureId`. No other `Obligation` type is left in P3C. |
| L5 / P3B X3 `ReservationRef` | Lead; P3B | applied | §22.4: `pub struct ReservationRef { id, version, digest }`, the ref P3B dispatch consumes. `Allocation.holder` is now `Reservation(ReservationRef) \| Order(OrderId)`. `Firmness` and `Reservation` were already canonical here. |
| L6 control classes stated in P3C's text | Lead; P4 §27.13 | applied | §25.9 foil table, split into rows: FOIL-BOOKS-FILL physical fill is `LegitimateBaseline` (wins P3A PC-TERM-FILL-01) and the mark gain is `ForbiddenMechanism` (750). FOIL-BOOKS-ELECT's cash-changing election is `LegitimateBaseline` in the tax lane, and a pure relabel is `ForbiddenMechanism` (767). FOIL-CAP-LIQ and FOIL-CAP-HARVEST are `LegitimateBaseline` with PC and DOM fixtures, and FOIL-CO2-ANNOUNCE stays `ForbiddenMechanism` (158; already present). GATE-CAP-04 is restated per `ControlClass`: Legitimate wins its PCs and loses its DOMs; Dominated loses; Forbidden is caught (641, 433). A winning dominated or forbidden policy is P4 623. |
| P3A 9a GHGRP label | P3A | applied | §24.1 has a new table row and a pinned label paragraph with its DERIVATION. §23.1's row now reads "species mass, the 'Carbon Dioxide' rows; not CO₂e". The sentence is in R2.2. |
| P3A 9b `CharacterizedImpact` inputs | P3A | applied | ADR-CO2-01 and §24.4 `ImpactRoute { Physical { P3A data.co2.physical; PhysicalStack }, Regulatory { ReportingProtocol; Eq. H-3; FacilityGhgrp } }`. There is one route per impact, never mixed, and the gap between routes is a reconciliation claim. Species mass is never re-derived from CO₂e, and 154's trigger was widened to cover both cases. |
| P3A 9c `ValuationRef` | P3A | applied | §26.3 option bullet and §26.4 `pub struct ValuationRef { digest, plan, receipt, boundary, options, continuation, value }`, scored on IR-14 under the `EconomicBoundary`. `Build` was added to `OptionKind`, so P3A's Build/Expand/Wait/Mothball/Exit all map. A stale dependency refuses 438 and a missing continuation refuses 779. P3A capex and lead time enter as exercise cost and lead time. |
| R2-P3A-1 `RawOrganic` | P3A; IR-26 L7 | applied | §24.4 `Origin::RawOrganic` (P2 `Process{RawOrganic}`, the TOC term), with the P2 mapping commented on each variant. P2 `Mixed` is split by shares before export. |
| R2-P3A-2 `SpeciesMass.basis` = P2 `Co2Basis` | P3A; P2 §8.8 | applied | §24.4 `basis: Co2Basis` (P2 §8.8 `{origin, boundary, denominator: clinker \| cement \| facility, method}`). `origin` must equal `basis.origin`, and a mismatch refuses P2's 161 (ADR-CO2-01 text too). |
| R2-P3A-3 Sim-truth method; dust | P3A | applied | `Co2Method::PhysicalLedger { ledger: LedgerRef }` (Sim only). No `Dust` state was added: `CarbonState::Product { stream: StreamId }` confirms that CKD and bypass dust are `Product` with the stream named. |
| R2-P3A-4 PC-TERM-FILL-01 | P3A | applied | §25.9 table and paragraph and the FOIL-BOOKS-FILL register row now cite P3A PC-TERM-FILL-01 (§16.8) instead of "P3A §16 control". The §16 reference in the part header (terminal slots) is a scope pointer and is kept. |
| P2 X10 financial genealogy edges | P2 | applied | ADR-BOOKS-12. The edges are P2 `GenEdge`s with a physical source and a financial target, and overlays are P2 `BranchSpec`s. `Bills`, `Settles` and `TitleTransfer` post through §25 (title is separate from custody). P2's OPEN-GEN-1 is owned at M3 with the local-pack default. In FX-GEN-TRACE-01 the duplicated liability resolves to one `ExposureId`, remeasured rather than recognized twice (P4 633); the timing-only change is `PureRepresentation` (767 if it moves economics) and the real improvement is `PhysicalOperation`. GATE-BOOKS-GENEALOGY-01's M3 leg is GATE-GEN-01's financial leg. |
| P2 X11 label lowering | P2 | applied | INV-FENCE-2: lowering is never a join; it needs P2's audited `Declassify`, or it refuses P2's 408. ADR-FENCE-08 now defines its restricted population by P2 §7.4 `restricted_population()`. The register row was updated. |
| P2 R2-X3 reconcile verb | P2 | applied | Outbox reconciliation is named only as `fconc effect reconcile <key>` (`FaOutcome::Unknown` comment, FX-BOOKS-FA-COMMIT-01, §25.7 verbs). P3C never used `fconc books outbox reconcile`. The duplicate verb `fconc books genealogy {forward,backward,overlay}` was dropped in favor of P2's `fconc genealogy forward\|back\|overlay`; this removes a duplicate entry point, not a capability. |
| P4 `EconomicBoundary` / FX-ECON-* cited | P4 | applied (was largely present) | §26.3 GATE-CAP-05 note: the boundary type, flow classes and FX-ECON-* fixtures are P4 §27.9's and are cited, not registered. FX-CAP-EVEQ-01 is the company-tier instance of FX-ECON-RECON-01 (register row updated), and FX-CAP-BOUNDARY-01 runs FX-ECON-BORROW/ENDDRAW/ENTITY-01. |
| P4 L4 name check | P4 | applied | See L4. |
| P4 GATE-CAP-04 per class; foil classes | P4 | applied | See L6. |
| P5A 11 cite FMT-FACAP-1 and GATE-FA-CAP-01 | P5A | applied | ADR-BOOKS-06: a consolidation, UPI, NCI, equity-method or FX treatment is claimed through FA only after its row's fixture passes at the pinned FA revision; otherwise §25's local pack is used (576's fix). FX-BOOKS-FA-CAP-01/-02/-03 are the books-side oracles for P5A FX-FA-UPI-01, FX-FA-NCI-01 and FX-FA-FX-01. FX-BOOKS-FA-COMMIT-01 pairs with FX-FA-RECON-01 (ADR-FAB-05/06): one posting, and the child claim stays `BridgeFault{Unknown}` until `Reconciled`. |

### R2.2 GHGRP label (pinned in §24.1)

GHGRP Subpart H RY2023's 65,269,611 t over 91 facilities (E274) is a CO₂ species mass on the Subpart H facility
boundary (t CO₂, not CO₂e). It is the sum of the file's 91 "Carbon Dioxide" rows and excludes the 1,013,379 t of
biogenic CO₂ and the CH₄ and N₂O rows.

DERIVATION: run `python3 -I ghgrp_label.py planning/research/R6_samples/EPA-GHGRP/envirofacts_H_SUBPART_LEVEL_INFORMATION_RY2023.json`
(the script is in the scratchpad `gpr_P3C/` folder). The file's sha256 is `37d5aeed…`. It has 364 rows, 91
facilities × 4 `ghg_name` values. Summing `ghg_quantity` by gas gives:

| Gas | t |
|---|---|
| Carbon Dioxide | 65,269,611.0 |
| Biogenic Carbon dioxide | 1,013,379.0 |
| Methane | 3,701.8 |
| Nitrous Oxide | 336.4 |

### R2.3 New cross-part requests from round 2

| # | To | Request |
|---|---|---|
| R2-X1 | P5A §35.3, FMT-FACAP-1 | (a) Add an equity-method JV row. The table has none, and P3C's OPEN-BOOKS-6 defaults it to the pack, refusing 771 otherwise. (b) Confirm that goodwill, pre-acquisition RE and a mid-period ownership change sit under the NCI row (FX-FA-NCI-01). (c) Cite FX-BOOKS-FA-CAP-01/-02/-03 as the books-side pack oracles of FX-FA-UPI-01, FX-FA-NCI-01 and FX-FA-FX-01, and GATE-BOOKS-FACAP-01 as their evidence gate. |
| R2-X2 | P3A ADR-SCM-06 / ADR-KILN-06 | (a) `ScmInvestment.valuation` resolves to P3C §26.4 `ValuationRef`; `OptionKind` now has `Build`. (b) `Origin::RawOrganic` and `Co2Method::PhysicalLedger` exist, so the interim exports (`RawOrganic` as `Unknown`; Sim-truth flows withheld) can end. (c) CKD and bypass dust: `CarbonState::Product { stream }`. |
| R2-X3 | P2 §12.2, ElementalCarbon states | Informational: P3C's `CarbonState::Product` now carries `stream: StreamId` (CKD, bypass dust). Mirror it if P2 §12.2 hosts the enum. |
| R2-X4 | P4 §27.13 | Informational: P3C states each foil's class in §25.9 and §26.9 (FOIL-BOOKS-FILL and FOIL-BOOKS-ELECT split; FOIL-CAP-LIQ and FOIL-CAP-HARVEST Legitimate; FOIL-CO2-ANNOUNCE Forbidden). The typed register may cite those rows. |

## Round 3

Both of P5A's round-2 requests are applied in `plan_parts/P3C.md` (2,404 → 2,423 lines). Two fixture ids are
new, and both are registered. `registers.py report` shows 1,977 rows, 1,977 unique and 0 cross-part collisions,
and `xref.py` finds 0 prose lines over 118 columns. No refusal number was added.

| Request | Source | Status | Where and what |
|---|---|---|---|
| P5A R2-1 books-view kinds | P5A §35.6 | applied (rename, as recommended) | §25.4: new `pub enum FaFailureKind { Env(EnvKind), BridgeDefect, Foundation, IdempotencyConflict, Conflict, StaleApproval, Safety }`. The environment kinds (permissions, registry, no book, toolchain, daemon unreachable) stay one variant group under `Env`. `FaOutcome::Retryable` and `NonRetryable` now carry `kind: FaFailureKind`, so every books-view cell in P5A's §35.6 table is constructible. `EnvKind` is used nowhere else in P3C. |
| P5A R2-2 books-side oracles for JV, goodwill and pre-acquisition RE | P5A §35.3 | applied | GATE-BOOKS-FACAP-01 has two new fixtures. **FX-BOOKS-FA-CAP-04** is the oracle for FX-FA-JV-01. A 50% JV earns 30 and pays 10, and a 30% associate earns 20. The investment lines move +10 and +6, with no line-by-line consolidation, FA must match to the cent, and the row refuses 771 below `IndependentVerifier`. **FX-BOOKS-FA-CAP-05** is the oracle for FX-FA-NCI-01's acquisition leg. 80% is bought for 100 against net assets of 100 (capital 60, RE 40) with proportionate NCI. Goodwill is 20 as its own line. Pre-acquisition RE of 40 is eliminated (32 against the investment, 8 into NCI of 20), and a later profit of 10 splits 8/2. FA must match each line to the cent. Both are in PART-REGISTERS. OPEN-BOOKS-6 (table and register) now asks only when FA's equity-method and goodwill methods land (UA-FA-21), naming both oracles. |

DERIVATION (toy pass values): `python3 -I -c 'print(.5*30-.5*10, .3*20, 100+.2*100-100, .8*40, .2*40, .2*100, .8*10, .2*10)'`
→ 10.0 6.0 20.0 32.0 8.0 20.0 8.0 2.0.

Request to P5A (R3-X1): in the §35.3 "Books-side evidence (P3C)" column, replace "none yet (P3C OPEN-BOOKS-6)" with
FX-BOOKS-FA-CAP-04 for `EquityMethodJv` and FX-BOOKS-FA-CAP-05 for `Goodwill` and `PreAcquisitionRetainedEarnings`.
In §35.6's books-view column, read `kind` as P3C's `FaFailureKind`.
