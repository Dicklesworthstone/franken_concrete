# DISPOSITION_P5B — GPR integration for P5B (§33, §34, Appendix E, Appendix F)

Writer: P5B GPR-integration writer. Brief: `planning/plan_parts/MO-REVISE-GPR.md`. Contract written in full here:
IR-20 (twin inference). Capability hosted: CAP-OBSERVE (registered by P01; cited, not registered here).
All edits are in place in `planning/plan_parts/P5B.md`, with inline provenance "(GPR <id>; IR-nn)".

P2 was revised in parallel with this pass. The final P5B text was checked against P2 as it stood at the end:
§7 `ConfLabel`, §8.7 `CapacityMeasure`, §9.6 `IdentityEvidence` (ADR-ID-08), §9.7 `GATE-ID-CAL-01` and
`GATE-ID-ER-01`, §10 `LaneStatus`/`RhoBasis`/`TestFamily`, and the refusals 162, 174, 219 and 243. Where P2 now owns
a type or code, P5B cites it and keeps no copy.

## Findings

| finding | verdict | what changed (§ and IDs) | reason (PARTLY/DISAGREE) |
|---|---|---|---|
| A01 | AGREE | §34.3 ADR-TWIN-01: the §34 formula with wrong parentheses is deleted. The twin cites P2 §9.6 / ADR-ID-08 and copies no formula: per-facet scores, per-item decay by the original's age, one count per provenance cluster, contradictions, `Heuristic` until P2 `GATE-ID-CAL-01`. The Part VII counterexample is kept as twin capsule fixture FX-TWIN-CONF-01 (0.9190665; 0.6321206), beside P2's FX-ID-CONF-01..05. Worked values under §9.6: 0.78 at age 0; 0.666 at the NEI item's τ = 10 y, since the id item does not decay; 0 with no evidence; a duplicate counted twice would wrongly give 0.879. §34.4 `AssetRecord.identity` is now P2's `IdLink` (evidence + per-facet `FacetScore`). Tier A follows §9.6. New INV-TWIN-6, G-TWIN-PROV. Double counting refuses P2's 243. | — |
| A02 | AGREE | §34.3 ADR-TWIN-03 and §34.4: `IdentifiabilityClass` retired, replaced by three fields: `DataIdentifiability {IdentifiedFunctional, PartiallyIdentifiedSet, UnidentifiedDirection}`, `PosteriorContraction` (diagnostic; the old bands are display only) and `EmpiricalCalibration` (P2 `CalibrationReport`). INV-TWIN-1 rendering rules revised. INV-TWIN-7: a prior never changes status. FCONC-REF-801 renamed `NonIdentifiedBarePoint`; new FCONC-REF-812. GATE-TWIN-IDENT-01 (M0 toy, M1 real) with FX-TWIN-IDENT-01..06. GATE-TWIN-ID-01, KILL-TWIN-DEMOTE, §34.2, §34.7, the §34.8 envelope and warnings, and §34.11 updated. | — |
| A03 | AGREE | §34.3 ADR-TWIN-05 rewritten. `RmxFrame` declares unit, reference date, status universe, list inclusion rules and counted units, ER uncertainty and PPS weights. A predeclared log-linear multiple-systems model runs over 63 capture histories. Two-list Chapman needs a written justification; a partial-identification fallback is defined; CBP/QCEW are auxiliary. DERIVATION: Chapman under dependence gives 199.0 / 142.7 / 328.1 at a true 200. GATE-TWIN-MSE-01 (M1 sim, M2 real; ≥ 1,000 replicates per scenario family; coverage ≥ 85% or PI bounds ship), FX-TWIN-MSE-01, FCONC-REF-820, OPEN-TWIN-RMXUNIT, `fconc twin rmx-frame`. | — |
| A04 | AGREE | New ADR-TWIN-07: a three-way `ConstraintKind` split plus `ReconciliationReport`. Exact identities hold in every world. Scope-aware `ObservationOperator`s carry an error model, cross-source covariance and a residual. Exact control totals need a `ScopeCompatProof`. ADR-TWIN-06's "matches every aggregate" and INV-TWIN-2 rewritten. Derived needs plant/district scope equality. GATE-TWIN-AGG-01 and GATE-TWIN-CLOSE-01 restated. GATE-TWIN-RECON-01 (M1) with FX-TWIN-RECON-01..05 (-03 refuses P2's 243); FCONC-REF-813, -814; G-TWIN-RECON; `fconc twin residuals`; `WorldDraw.identities_ok` + reconciliation digest. | — |
| A05 | AGREE | ADR-TWIN-04: county output is labelled model-based disaggregation unless an independent county target passes. New GATE-TWIN-COUNTY-01 (M2) with FX-TWIN-COUNTY-01, INV-TWIN-10, FCONC-REF-816, OPEN-TWIN-COUNTY; GATE-TWIN-FLOW-01 scores state aggregates only. GATE-TWIN-CAP-01: "MAE ≤ 20%" is plant-level MAPE, the X4 25.6% basis (§34.1: X4 figures are MAPE, mean 6.76%, DERIVATION). It reports WAPE, uses company-cluster intervals, fails a company-wide bias beyond ±20%, reserves companies and vintages before tuning, and is `Calibrated` on coverage only at n_eff ≥ 50, else `InsufficientEvidence`. | — |
| A06 | AGREE | §34.4 `CapacityEstimate` embeds P2 §8.7's `CapacityMeasure` as `measure`, with posterior provenance kept separate. P5B's own `CapacityBasis` enum and separate `basis` field are retired; the basis is `measure.basis`, P2's `CapacitySource`, with `PosteriorEnSrf` as the twin posterior. GATE-TWIN-ER-01: "93 MYB districts" corrected to the 93 MYB 2023 T5 clinker plants, an aggregate inventory with district records enumerated separately. GATE-TWIN-CAPM-01 (M0) runs P2's FX-CAP-MEAS-01 cases on the twin's paths (refusing P2's 174, 174, 162), plus FX-TWIN-CAPM-04's registry match. FCONC-REF-810 narrowed to a missing product or kind at ingest; ton basis goes to P2's 162. | — |
| A16 | AGREE | ADR-DATA-02 rewritten: a per-operation `SourceRights` matrix over nine `Operation`s plus `WorkKind`. `LicenceObligations` is the obligation union plus a per-operation rights meet; the one-chain `LicenceTaint` is retired. Confidentiality is P2 §7's `ConfLabel` (compartments `Tenant(t)`, `Firm`, `Desk`, `Customer`; tags `Mnpi`, `Cbi`, `PersonalData`, `Embargo`), a separate axis. NC is a purpose restriction ("internal Sim" is no exemption); ND bars sharing adapted material; Unknown stays Unknown and is never T4; caching follows each grant. Also: §33.4 types, INV-DATA-2, 252–255 revised, new FCONC-REF-274/275, FX-DATA-RIGHTS-01..05, App F F.1–F.4 revised, new F.5 matrix, OPEN-DATA-RIGHTS, OPEN-DATA-KINABLE, `fconc mirror rights`. | — |
| A17 | AGREE | New ADR-DATA-07: five `SourceClocks`, `FetchOutcome`, `AvailabilityEvent`, `PublicationDelayPolicy`; INV-DATA-6, G-DATA-CLOCK, FCONC-REF-276. KILL-DATA-GHGRP fires only on a confirmed repeal or discontinuation, or on expiry of a registered window. It never fires at the 2027-03-10 reporting deadline (FACT[U] (GPR Part VII: EPA GHGRP; 2026-10-14 FR rule)), on `[]`, or on an API failure. The +10 pp/yr widening is the stress convention `AgingStress::LinearWiden10ppYr`. GATE-DATA-AVAIL-01 (M0) with FX-DATA-CLOCK-01..04; OPEN-DATA-PUBLAG; OPEN-DATA-GHGRP; §33.1, E.1, E.4; `fconc mirror clocks`. | — |
| A24 | AGREE | KILL-TWIN-COLLAPSE: a reduction applies per decision class and only after a passing `ReductionTest` (regret and tail-gap bounds, 0 infeasible draws, admissible mean state, held-out decision agreement). Rank correlation never suffices, and stress worlds are kept. KILL-TWIN-DEMOTE demotes only unsupported plant claims. GATE-TWIN-COLLAPSE-01 (M2): FX-TWIN-COLLAPSE-01 (rank correlation 0.98, regret 0.2 $M, tail 2.0 vs 9.8; DERIVATION), -02 positive control, -03 inadmissible mean. INV-TWIN-8, G-TWIN-REDUCE, FCONC-REF-817, `fconc twin reduce`. | — |
| A25 | AGREE | New ADR-TWIN-08 (CAP-OBSERVE home). An `EvidencePlan` compares act now, robust action and measure first (EVSI − cost − delay value) under the IR-14 objective. Options include Part V #3 and D24 kinds and are gated by App F rights and `ConfLabel`. A re-bought original refuses 818. Predicted VOI is witnessed; realized VOI goes in the `VoiLedger` (819). GATE-OBS-01 (M2) has twin and operations decision classes and shares its paired statistic with P4's GATE-GYM-VOI-01 (quality-lane arm). Also GATE-OBS-02 (M3 Shadow calibration), GATE-OBS-03 (M1), KILL-OBS-1, BET-OBS-1, INV-TWIN-9, G-OBS-VOI, OPEN-OBS-1, `fconc observe plan/record/ledger`. | — |
| R17 | AGREE | §33.1's negative claim rescoped: "no comprehensive, freely accessible plant-level production series found in the audited 198-row catalog as of 2026-11-28". New ADR-DATA-08 (`AvailabilityAssertion`, per-facet coverage), INV-DATA-7, G-DATA-AVAIL, FCONC-REF-277, FX-DATA-AVAIL-01..02, `fconc mirror availability`. ADR-TWIN-03 sparse-observation rule: it improves its own plant, never upgrades others, and records selection and definition mismatch. GATE-TWIN-CAP-01 adds withheld sparse anchors. §33.11, §34.11 and E.3 scoped. | — |
| EM-11 | AGREE | §33.9 GATE-DATA-RHO-01 restated to match P2 §10.7. It audits `ArchiveAvailability` (P5B §33.4 owns the type; P2 reads it); uses authentic vintages where they exist and revised series only as `RevisedExploratory`; runs prospective evaluation from Day 1; and commits scenarios, the robust test, n_req, δ_min and the Month-12/18 re-estimation first. The ten-year prerequisite is struck. FCONC-REF-278 is the plan-wide archive-overclaim code (P2 keeps 215 free); P2's 219 covers revision-contaminated skill counts. FX-DATA-ARCHIVE-01 is the source side of P2's FX-ARCH-01..03. `LaneDataView` wraps P2's `LaneStatus` (which carries `rho_basis`, `test_family`) without redefining it. GATE-FCST-03 and scoring follow IR-19. | — |
| EM-22 | AGREE | P2 §9.6 cited (ADR-TWIN-01). Provenance clusters run through ER, operators and VOI (ADR-TWIN-02, INV-TWIN-6, P2's 243). Per-facet freshness uses P2's `FacetScore` (Link, Existence, OperatingStatus, Capacity, Controller). Hard-pair families appear in GATE-TWIN-ER-02; duplicates cannot raise a score, and contradictions lower it or open a conflict. The OPEN-DATA-TX threshold is relabelled a heuristic score. | — |
| EM-25 | AGREE | GATE-TWIN-ER-01 stays a census with exact counts. New GATE-TWIN-ER-02 (public link accuracy): M1 ≥ 200 hard pairs (≥ 30 per family); at M2 it grows into P2 GATE-ID-CAL-01's sample (≥ 600 pairs, ≥ 100 per family) plus a representative sample. It reports per-family counts, one-sided 95% CP bounds, and clustered aliases counted once. Pass: ≤ 1/200 observed (a tolerance), recall LB ≥ 0.85, abstention ≤ 10%, so "accepts nothing" fails. Bounds: 0/200 → 1.487%, 1/200 → 2.350%, 598 cases for 0.5%. The calibration verdict stays GATE-ID-CAL-01's. FCONC-REF-821, OPEN-TWIN-HARDPAIRS. | — |
| EM-28 | AGREE | IR-21 kill-disposition tables in §33.9 (KILL-DATA-LIC, -GHGRP, KILL-FCST-1 restated, KILL-WEDGE-SPLIT, KILL-IW11-LANES) and §34.9 (KILL-TWIN-ER, -CAP, -FLOW, -DEMOTE, -COLLAPSE, KILL-OBS-1), each with class, quarantine scope, fallback, exit criteria and reentry. KILL-IW11-LANES and KILL-FCST-1 are `InsufficientEvidence` by default; KILL-WEDGE-SPLIT is `BudgetExceeded`; integrity kills never demote. Slate cells read `DescriptiveOnly`, not "drop". | — |
| D24 (twin touch) | AGREE | ADR-TWIN-03: P3B's measurement-system record (calibration curve, time-valid error envelope, drift, range) enters twin Shadow operators as shared error terms, and sensor updates never rewrite evidence. ADR-TWIN-08 options include checkweight, moisture grab and calibration, stockpile survey, draw-down, cylinder split and supplier assay; GATE-OBS-01 includes the FC-1 scale/moisture class. P3B §19.11 already routes its measurement candidates here. The measurement model itself is P3B's. | — |

Part V #3 (the observability planner) and Part VII (the A01 and EM-25 rows) were read and are implemented under
A25, A01 and EM-25 above.

## Register hygiene

- Removed P5B's duplicate rows for `GATE-DATA-RHO-01`, `GATE-FCST-01`, `GATE-FCST-03` and `KILL-FCST-1`, which P2
  §10.7 owns. P5B restates them in §33.9 and names the owner. The report went from 4 cross-part collisions to 0.
- Refusal codes withdrawn so that one condition has one code (IR-22):
  - FCONC-REF-811 → P2's 174 `CapacityMeasureMismatch`;
  - FCONC-REF-815 → P2's 243 `ProvenanceClusterDoubleCount`.

  Both stay registered as "Withdrawn, never emitted" so they are never reused. FCONC-REF-278 stays live as the
  plan-wide `ArchiveOverclaim` (P2 cites it).
- Retired type names (not register IDs):
  - `IdentifiabilityClass`;
  - `LicenceTaint` (replaced by `LicenceObligations` + `ConfLabel`);
  - P5B's `CapacityBasis` (replaced by P2's `CapacitySource`);
  - P5B's redefinition of `LaneStatus` (now a `LaneDataView` around P2's type).

  FCONC-REF-801 keeps its code under the new name `NonIdentifiedBarePoint`.
- New IDs:
  - ADR-DATA-07/08, ADR-TWIN-07/08;
  - INV-DATA-6/7/8, INV-TWIN-6..10;
  - G-DATA-CLOCK, G-DATA-AVAIL, G-TWIN-RECON, G-TWIN-PROV, G-TWIN-REDUCE, G-OBS-VOI;
  - FCONC-REF-274..278 and 812..814, 816..821;
  - GATE-DATA-AVAIL-01, GATE-TWIN-ER-02, GATE-TWIN-CAPM-01, GATE-TWIN-IDENT-01, GATE-TWIN-RECON-01,
    GATE-TWIN-MSE-01, GATE-TWIN-COUNTY-01, GATE-TWIN-COLLAPSE-01, GATE-OBS-01/02/03;
  - KILL-OBS-1;
  - OPEN-DATA-PUBLAG, OPEN-DATA-RIGHTS, OPEN-TWIN-COUNTY, OPEN-TWIN-RMXUNIT, OPEN-TWIN-HARDPAIRS, OPEN-OBS-1;
  - BET-OBS-1;
  - 36 FX-* fixtures.
- `python3 -I tools/integrate/registers.py report` parses, with 1,965 rows and 0 cross-part collisions at the final
  run. No prose line in P5B exceeds 118 columns.

## Cross-part requests

1. **P2.**
   - Keep FCONC-REF-174, 243 and 162. P5B withdrew its 811 and 815 and emits these codes on twin paths.
   - Keep 215 free, since 278 is the archive-overclaim code.
   - In §9.7 GATE-ID-CAL-01, optionally note that P5B's GATE-TWIN-ER-02 scores link accuracy on the same
     adjudicated pairs, so one adjudication serves both gates (OPEN-TWIN-HARDPAIRS).
   - FX-CAP-MEAS-01's registry check can treat `CapacityEstimate.measure: CapacityMeasure` as the superset.
     P5B no longer has a separate basis field.
2. **P4 §27 / §29.** GATE-GYM-VOI-01 and K-9 already match ADR-TWIN-08; please keep the paired lower-bound
   statistic shared with GATE-OBS-01. Add these FMT-ENV-1 envelope fields: `obligations` (met rights for the
   call's operation), `conf`, `data_identifiability`, `posterior_contraction`, `empirical_calibration`. Add these
   warnings: `UNIDENTIFIED_DIRECTION`, `PARTIAL_SET`, `CONTRACTION_ONLY`, `CALIBRATION_INSUFFICIENT`,
   `RECONCILIATION_RESIDUAL`, `MODEL_BASED_DISAGGREGATION`, `NotYetPublished`, `LatePublication`.
3. **P3B §19.8 (D24).** Export the measurement-system record as the observation-error model that twin Shadow
   operators consume: calibration function, time-valid error envelope, drift process, range, load-cell
   configuration and maintenance events. §19.11 already routes measurement candidates to `EvidencePlan`.
4. **P01 §5 (CAP-OBSERVE registry row).**
   - Home: P5B §34 ADR-TWIN-08, with P4 §27.
   - Verbs: `fconc observe plan|record|ledger`.
   - Gates: GATE-OBS-01 (M2), GATE-OBS-02 (M3), GATE-OBS-03 (M1), plus P4's GATE-GYM-VOI-01.
   - Kill: KILL-OBS-1. Bet: BET-OBS-1.
5. **P7 milestones and beads.**
   - M0: GATE-DATA-AVAIL-01, GATE-TWIN-CAPM-01, GATE-TWIN-IDENT-01 (toy).
   - M1: GATE-TWIN-ER-02 (hard pairs), GATE-TWIN-IDENT-01 (real), GATE-TWIN-RECON-01, GATE-TWIN-MSE-01 (sim),
     GATE-OBS-03.
   - M2: GATE-TWIN-COUNTY-01, GATE-TWIN-COLLAPSE-01, GATE-TWIN-MSE-01 (real), GATE-TWIN-ER-02 (with
     GATE-ID-CAL-01), GATE-OBS-01.
   - M3: GATE-OBS-02.
   - BD-033, BD-034 and BD-042 should list the new twin gates, and a CAP-OBSERVE bead is needed after BD-042.
6. **App H (refusal registry).**
   - Add these codes with their exits: 274 (8), 275 (3), 276 (3), 277 (3), 278 (3), 812 (8), 813 (3), 814 (8),
     816 (3), 817 (8), 818 (3), 819 (3), 820 (3), 821 (3).
   - Mark 811 and 815 as withdrawn.
   - Rename 801 to `NonIdentifiedBarePoint`, and narrow 810 to a missing product or kind.
7. **P6 PM-CON-03 / RISK-09.**
   - PM-CON-03: note that KILL-DATA-GHGRP fires only on a confirmed repeal or discontinuation, or on expiry of the
     registered window (GPR A17).
   - RISK-09: the mitigation could cite GATE-TWIN-RECON-01 next to GATE-TWIN-ID-01.

## Numbers recomputed

Every value below comes from `python3 -I` runs of
`/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/gpr_P5B/nums.py`.
The one exception is the 0.666 row, which was run with `python3 -I -c` as noted.

| Quantity | Command / formula | Result |
|---|---|---|
| Superseded confidence, initial 0.78, age = τ | `1 − (1 − 0.78)·e^{−1}` | 0.9190665 |
| Superseded confidence, no evidence, age = τ | `1 − e^{−1}` | 0.6321206 |
| §9.6, MSHA id + NEI ≤1 km name, age 0 | `1 − (1 − 0.6)(1 − 0.45)` | 0.78 |
| §9.6, same two items, NEI at τ = 10 y, id item undecayed | `python3 -I -c` of `1 − 0.4·(1 − 0.45/e)` | 0.6662 |
| (superseded in this pass) both items decaying | `1 − (1 − 0.6/e)(1 − 0.45/e)` = 0.3497; dropped because §9.6 id-key Link items do not decay | — |
| Duplicate NEI wrongly counted as independent | `1 − 0.4·0.55²` | 0.879 |
| Old common-age decay below 0.90 (EM-22) | `3·ln(1/0.9)` yr; `10·ln(1/0.9)` yr | 115.4 days; 1.054 yr |
| CP one-sided 95% upper, 0/200 | `1 − 0.05^(1/200)` (closed form and bisection agree) | 1.4867% |
| CP one-sided 95% upper, 1/200 | bisection on `P(X ≤ 1 | 200, p) = 0.05` | 2.3498% |
| Zero-error n for a 0.5% bound | `ln(0.05)/ln(0.995)` = 597.65 → 598 (597 gives 0.50054%, 598 gives 0.49971%) | 598 |
| Note on the brief's expression | `ln(0.005)/ln(0.995)` = 1057.0 is the n for a 0.5% bound at 99.5% confidence, not 95% | — |
| Recall example, 190/200, one-sided 95% lower | bisection | 0.9167 |
| Coverage n_eff for `Calibrated` | two-sided 90% CP at observed 0.90: 36/40 → 0.786–0.965 (fails); 45/50 → 0.801–0.960 (passes) | n_eff ≥ 50 |
| X4 "MAE" basis | mean of 1.8/11.9/13.1/4.7/2.3% | 6.76% (MAPE) |
| Chapman two-list KAT | `(n₁+1)(n₂+1)/(m+1) − 1`, n₁ = n₂ = 100, true N = 200, m = 50/70/30 | 199.0 / 142.7 / 328.1 |
| Collapse fixture FX-TWIN-COLLAPSE-01 | 200 draws; μ = (10.0, 9.8, 9.5, 9.0, 8.5) $M; P1 −20 $M in 4 draws | mean Spearman 0.98; E[V1] 9.6 vs E[V2] 9.8; regret 0.2 $M (2.04%); lower-5% tail 2.0 vs 9.8 |
| α-split kept | `0.025/3`; `1 − 0.975³` | 0.00833; 0.0731 |
| GATE-TWIN-MSE-01 Monte Carlo SE | `sqrt(0.9·0.1/1000)` | 0.0095 |

## Round 2

These are the inbound requests from DISPOSITION_P2/P3B/P3C/P4/P5A, applied in `plan_parts/P5B.md` (now 1661
lines). `registers.py report` parses with 0 cross-part collisions, and no prose line exceeds 118 columns.

| request | status | where in P5B (§, IDs) | note |
|---|---|---|---|
| P3B X10: EvidencePlan accepts P3B's measurement candidates; cite §19.8's export | applied | §34.3 ADR-TWIN-08 adds the scale calibration curve (`ScaleCalibration`), moisture-probe calibration, gross-weight observation (measured gross ± U, ADR-RMX-13) and maturity sensors (`MaturityCalibration` logger observations), priced as P3B §19.11 emits them. ADR-TWIN-03 cites P3B §19.8's *Export to the twin* (ADR-RMX-17, INV-RMX-8) as the observation-error model, with no second measurement model | — |
| P3C X12 (optional): reuse `ReleaseLedger` / `audit_release` | applied | New §34.5 `INV-TWIN-11` (register row added): aggregates over a `restricted_population()` label pass P3C's `audit_release` (711/714/715/716), with no second auditor. USGS `"W"` cells are carried as `Cbi{source}`, so the ledger also refuses the differencing route. FCONC-REF-803's fix cites it | No reason to decline: one auditor is strictly stronger than 803 alone |
| P3C X13: 2027-03-10 as a reporting-deadline clock only | applied | §33.3 ADR-DATA-07 registers `EPA-09.reporting_deadline = 2027-03-10` (P3C §23.1; `91 FR 65112`), never a publication, retirement or cutoff date. New `FX-DATA-CLOCK-05` makes GATE-DATA-AVAIL-01 7/7. FCONC-REF-276's condition is extended to cover a deadline copied into another clock (no new code). Register rows updated | `SourceClocks.reporting_deadline` already existed |
| P4: cite GATE-GYM-VOI-01 as the gym's scoring of `EvidencePlan`; P4 cites 818 | applied | ADR-TWIN-08 names GATE-GYM-VOI-01 (§27.22, with K-9) as that scoring and records that P4 refuses re-bought clusters with 818. GATE-OBS-01's shared-statistic sentence (round 1) is kept | — |
| P4 round 2: `warnings[]` mixes UPPER_SNAKE and CamelCase | applied | §33.8 fixes one wire convention: every warning code is UPPER_SNAKE in `registries/warnings.toml`. The data-lane codes are `AT_RISK`, `LATE_PUBLICATION`, `PRELIMINARY` and `NOT_YET_PUBLISHED`, each naming the Rust variant it reports. CamelCase is reserved for types | Request back to P4 below |
| P5A 10: "refuses the same cases as 548"; nine-operation enum as FMT-SUITE-1 | applied | §33.5 INV-DATA-2 and App F F.5 carry the 548 sentence (P5A §32.8). `Operation`, `Right`, `WorkKind`, `SourceRights` and `LicenceObligations` are one FMT-SUITE-1 schema: any change declares `Backward \| Forward \| Full \| Breaking` with a migration, or fails P5A's 575. The §33.4 `Operation` comment says so | — |
| P2 X5: `PosteriorEnSrf` | already present | §34.4 comment, FCONC-REF-802 fix, App F CBI row (all done at the end of round 1) | — |
| P2 X6: `ArchiveAvailability` sole definition; §33.9 matches §10.7 | already present, plus one fix | §33.4 holds the only definition; GATE-DATA-RHO-01 is M0 Month 3, with Month-12/18 re-estimation, FX-ARCH-01..03 and the `DescriptiveOnly{InsufficientEvidence}` default. Fix: the §33.9 KILL-FCST-1 disposition row now gives §10.7's trigger, all five evidence-read classes, its fallback, exit criteria and reentry (FX-KILL-FCST-01) | The row had listed only two classes |
| P2 X7: 93-plant wording | already present | GATE-TWIN-ER-01 says "93 MYB 2023 T5 clinker plants", district control records are enumerated separately, and the register row matches | — |
| P2 R2-X1: re-cite 166 / 171 / 162 (174 retired, IR-26 L3) | applied | FX-TWIN-CAPM-01 → 166, -02 → 171, -03 stays 162. GATE-TWIN-CAPM-01 register row reads "(166, 171, 162)". FCONC-REF-811's withdrawal note and register row point at 166/171/162. No P5B text cites 174 any more | This supersedes round 1's "keep 174" request |
| GHGRP RY2023 figure label | applied | §34.1 inventory sentence, §34.9 GATE-TWIN-CLOSE-01 national balance and the App E EPA-09/10 sample row each read "as published (gas/characterization per P3C §24.1)" | The three places the total is printed |

### Round 2 cross-part requests

- **P4 §29.5.** Respell the data-lane warnings `NotYetPublished` and `LatePublication` as `NOT_YET_PUBLISHED` and
  `LATE_PUBLICATION`, and add `AT_RISK` and `PRELIMINARY`. These follow P5B §33.8's one UPPER_SNAKE convention; the
  CamelCase names stay Rust variants.
- **App H (lead).** Round 1's refusal list stands, with these changes:
  - 811's withdrawal now points at P2's 166/171/162;
  - 276's wording includes a reporting deadline copied into another clock;
  - 803's fix cites P3C's `audit_release`.
- **P3C.** Informational: P5B INV-TWIN-11 adopts ADR-FENCE-08 for twin and data-lane releases, including USGS `"W"`
  neighbours carried as `Cbi{source}`.
