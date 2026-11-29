# DISPOSITION_P3A — GPR integration into P3A (§13–§17)

Part file: `planning/plan_parts/P3A.md`, revised in place. Every change carries an inline "(GPR <id>; IR-nn)"
provenance tag. No feature was removed. No ID was retired. No new refusal code was added, because P3A's block
470–479 is full. Four codes were revised in place, keeping their numbers, and three P2 codes, one P3B code and one
P4 code are cited. Real stays closed (IR-11), and no model-family or rider gate was introduced (IR-13).

## Findings

| finding | verdict | what changed (§ and IDs) | reason |
|---|---|---|---|
| D05 | AGREE | §14.4 ADR-KILN-01 now carries `ElementBalance`, `SpeciesBalance` (with reaction extents), `EnergyBalance`, `QuantityReconciliation` and `BalancedJournalEntry`; ADR-KILN-06 rewritten; ADR-KILN-09 added. §14.5 adds `BalanceKind`, `SpeciesFlow`, `ReactionExtent`, `ObservedStream`. INV-KILN-2 rewritten: truth closes per balance kind, f64 integration error is bounded under the numeric profile, rounding posts a `QuantizationEvent` (IR-23), and observed streams are stored raw with a typed discrepancy claim, never a plug. INV-RAW-5 (§13) and INV-SCM-5 (§17) follow the same ontology. GATE-KILN-SPECIES-01 (M0/M1) adds FX-KILN-CALC-01, FX-KILN-CAPTURE-01 and FX-KILN-BIAS-01. GATE-MAT-BAL-01's FC-2 subset is now stated at M2 and includes them. | CO₂ is produced and consumed, so only the elements, the energy and the total mass are conserved. |
| D07 | AGREE | §17.1/§17.2 rows; ADR-SCM-01 rewritten: `AshFlowKind {NewGeneration, RawStock, Beneficiated, QualifiedSaleable, Contracted, TerminalTransfer}`, per-generator retirement, `RetirementStatus` with a missing date treated as a censored state (`NoneAnnounced` stays eligible), announced vs sealed actual dates. §17.4 adds `GeneratorUnit`, `RetirementStatus`, `StockPool`; `ScmLot` gains `flow`. INV-SCM-3 rewritten (retirement stops new generation only); INV-SCM-7 added. Refusal 479 revised in place from SupplyPastRetirement to ScmFlowUnsupported. GATE-SCM-01 notes that 8A sold mass after retirement tests D07. GATE-SCM-03 (M2) adds FX-SCM-STOCK-01, FX-SCM-NOSCHED-01, FX-SCM-MULTIUNIT-01, FX-SCM-HARVEST-01, FX-SCM-BOTTLENECK-01 and FX-SCM-DUP-01. OPEN-SCM-1 and OPEN-SCM-2 revised; PX-SCM-02 revised; PX-SCM-03 added. | A universal zero after retirement destroys stock already produced and blocks the E3183 harvest path. |
| D08 | AGREE | §15.1 Owns and the designation base rates (C150 III and V, C595 IC, optional HE/MS/HS, C1157 classes; FACT[U] GPR D-S11, D-S12); §15.2 row. ADR-MILL-02 rewritten: a physical `CementProduct` carries a set of `SpecClaim{standard, edition, designation, optional, composition_bands, evidence, validity, determination}`, and designations form an extensible registry keyed by standard and edition. A mill certificate is an `ExternalDetermination` (IR-15). ADR-SILO-02: a bin supports the intersection of its lots' claims. §15.4: `ProductId` replaces the closed `CementType` in `MillRecipe`, `Changeover`, `SiloBin` and `TypeCheck`. INV-MILL-1/2 and INV-SILO-1/3 revised; INV-MILL-3 added. Refusal 187 revised in place from CementTypeUnchecked to CementSpecClaimUnsupported. Verbs `cement claims check` (alias `cement type check`) and `cement designations`. GATE-CEM-SPEC-01 (M2, 24/24) with FX-CEM-TYPEIII-01, FX-CEM-DUAL-01, FX-CEM-EDITION-01, FX-CEM-NOEVID-01, FX-CEM-SILO-01. OPEN-MILL-1 revised; PX-MILL-02 added. | The closed enum could not represent the Type III that P3B §21.3 ADR-PRE-04 selects, nor Type V. |
| D09 | AGREE | ADR-KILN-06 rewritten. The physical path posts carbon by `CarbonOrigin`; the regulatory path evaluates Eq. H-3 under a `ReportingProtocol`. "Non-calcined" is defined as residual carbonate plus non-carbonate input (FACT[U] GPR D-S13). Both nc terms are always present, and there is never a single "non-carbonate CaO". The posting now uses P2's `Co2Basis{origin, boundary, denominator, method}` (`FacilityGhgrp` + Eq. H-3 vs `PhysicalStack` + CEMS/inventory). The unrounded example is corrected from 0.52648 to 0.52650 (0.52648 is shown as the Ca 40.08 value). §14.5 adds `NcClaim` and `ProcessCo2Regulatory`. INV-KILN-3 rewritten; refusal 184 broadened (nc term missing, route posted as species). KAT-KILN-03 (M0): 1 mass-% ncMgO is −10.92 kg/t; SRM 2686a 555.63 → 544.71 kg/t. OPEN-KILN-6; envelope `data.co2`. | The ncMgO omission overstates the factor by 10.92 kg CO₂/t per mass-%. |
| D10 | AGREE | §14.1 calcination base rate uses the single-set 178.321 kJ/mol, keeps 178.308 labelled as mixed, and labels 2.038 GJ/t "calcite-derived CaO contribution only", never kiln duty. ADR-KILN-09 adds a reaction-extent ledger (calcite, dolomite and magnesite decomposition, dehydroxylation, free water, phase formation, sulfation, volatiles) with single-set ΔH°_r from matdb, so that heat and CO₂ come from one source. `ReactionExtent` type. KAT-KILN-04 (M1): equal-oxide feeds with different carbonate origin give 2.038 vs 1.834 GJ/t and 0.50298 vs 0.45268 t/t physical CO₂; magnesite adds 52.52 kg/t. OPEN-KILN-7; §14.11 no-claim. | Oxides alone do not fix the mineralogy, so the duty and the CO₂ path depend on origin. |
| D19 | AGREE | §13.2 verdict rows amended. ADR-RAW-02 rewritten: `UncertaintySet {PhysicalJoint, AdmittedFinite, ConservativeOuter}`; the box is kept as an honest conservative mode; a box-infeasible but joint-feasible blend is `ConservativeInfeasible`, not infeasible; finite-scenario claims about a population need the scenario-approach coverage (N ≥ 505 at d = 12, N ≥ 257 at d = 4; ε = 5%, β = 10⁻³; i.i.d.). §13.4 adds `UncertaintySet`; `RawMixPlan` gains `checked_on`, `scope`, `coverage`. INV-RAW-3 revised. Refusal 178 revised in place from PointAssayBlendClaim to FeasibilitySetUnstated. Verb flag `--set joint|scenarios|box`; envelope `set{kind, scope, coverage}`. GATE-RAW-01 (M2, 40/40) adds FX-RAW-BOX-01, FX-RAW-BOX-02, FX-RAW-COVER-01. §13.11 no-claim extended. | The box is sound as an outer bound but overstates infeasibility, and scenario feasibility is not population coverage. |
| D22 | AGREE | §15: §15.1 LC3 decision row and FACT[U] base rate (GPR D-S23); §15.2 rows (LC3 as linear replacement AMENDED to a rung-0 screen; alternative binders under portland designations REJECTED). ADR-MILL-04 added: LC3 as a joint product (clay activation, limestone–aluminate interaction, sulfate optimum, component fineness, admixture demand), and `BinderFamily` rows with their own contracts. §15.4 `BinderFamily`; verb `lc3 screen`; OPEN-MILL-3. §17: ADR-SCM-04 extended (silica fume C1240, ground-glass pozzolan C1866, harvested ash, metakaolin and calcined clay; `FamilyProfile` with supply law, handling, pins, applicability and evidence contract; new families start `Uncalibrated`). `ScmFamily` extended; `FamilyProfile` type. FX-SCM-EQMASS-01 (equal-mass substitution refuses P3B 190); OPEN-SCM-5. | One SCM score across families hides the mechanism that decides blends. The concrete-side response is P3B's (see the requests below). |
| R11 | AGREE | ADR-KILN-06: carbon is an element, CO₂ is a species and CO₂e is P3C §24's characterization. A supplier footprint is a characterized claim, never added to the species ledger; avoided emissions are a counterfactual difference, never negative mass. `data.co2` carries no CO₂e. §14.1 flags the GHGRP CO₂e vs t CO₂ label conflict and pins it from E274 before use. FX-KILN-CAPTURE-01 moves CO₂ to storage without asserting a credit. §14.11 no-claim. | Element, species mass and CO₂e are different quantities. |
| EM-14 | AGREE | §14.3 certificate-scope tiers: (1) L8 strength-2 screen; (2) mirror foldover to resolution IV before any main-effect claim; (3) 12 stratified held-out members from the 112 combinations outside tiers 1–2, sealed for confirmation; (4) CAP-CEGIS continuous search. Cost arithmetic includes the tiers (28 rollouts, 32,256 CPU-s). FX-KILN-OA-ALIAS-01 (the A = BC alias fails 32 of 128 members, none in the L8) and FX-KILN-OA-CONT-01 (a 4%-wide continuous band, k = 74 draws for P = 0.951). An underpowered probe never removes an axis. GATE-KILN-OA-01 (M1 toy, M2 FC-2) also cites P4 638. `CampaignPlan` gains `scope`, `members`. BET-KILN-1's falsifier uses `TestedMembers` scope. KILL-KILN-1(b). §14.11 no-claim. | Strength 2 certifies the tested members, not the 128-member array. |
| EM-16 | AGREE | §14.9 Controls block: FOIL-KILN-DEFER is split into a `LegitimateBaseline` action (deferral) and a `ForbiddenMechanism` exploit (unposted wear, free reset); PC-KILN-DEFER-01 (deferral must win by $0.618M at 1 month to closure) and FX-KILN-DEFER-01 (loses by $0.162M at 3 months; break-even 2.57). FOIL-KILN-NAMEPLATE is split the same way (fill = baseline; undeclared-capacity utilization = forbidden, P2 166). §16: stock-build decision row; ADR-TERM-05 added; PC-TERM-FILL-01 (M2; pre-build gains $3,284,400); FX-TERM-NOOUTAGE-01 (M2; must lose, carry $117,600); matched negatives (M2) FX-TERM-DUP-01, FX-TERM-SUPPRESS-01, FX-TERM-RELABEL-01. | A policy's nickname is not a mechanism, and each foil needs a world in which its action legitimately wins. |
| A06 | AGREE | §13.1 and §14.1: the illustrative plant is a 1.5 Mt/yr nameplate (`CapacityMeasure`) shipping 1.125 Mt/yr (observed output), needing 0.90–0.99 Mt/yr of clinker. US-scale facts carry `CapacityMeasure` labels. ADR-SILO-03: P2's `CapacityMeasure{product, kind, reference_period, operating_calendar, units, source_scope, uncertainty, basis}`; cement-equivalent capacity is a DERIVATION, never a relabel. Verbs gain `--period/--calendar`; envelope `capacity`. GATE-MILL-CAP-01 (M1, 12/12) adds FX-CAPMEAS-PRODUCT-01 (166), FX-CAPMEAS-RATE-01 (171) and FX-CAPMEAS-TON-01 (162), plus a field-structure consistency check against P2 §8.7 and P5B §34. | P3A's part of A06. The "93 MYB districts" typo is in P5B §34.9 and is already corrected there (read-only check). |
| EM-28 | AGREE | Every P3A kill now states class, quarantine, fallback, exit and reentry (IR-21): KILL-RAW-1, KILL-KILN-1 (a) `ModelInvalid` and (b) `NoMaterialBenefitAtPrecision` only when powered, else `InsufficientEvidence`, KILL-KILN-2, KILL-MILL-1, KILL-TERM-1, KILL-SCM-1, KILL-SCMNET-1. Equivalence needs ≥ 59 worlds (0/59 bounds the rate at 4.95%) plus a materiality bound; 0/20 (13.9%) is `InsufficientEvidence`. GATE-KILN-SB-01 (now stated at M3): an interval including zero is `InsufficientEvidence`, never "no saving". GATE-SCM-01 dispositions follow IR-19/IR-21. GATE-SCMNET-01: a straddling band is `InsufficientEvidence`. | A failed superiority test is inconclusive unless it is powered and bounded below materiality. |
| CAP-SCMNET | AGREE | §17.1 Owns, three decision rows and base rates (EIA mapping, E3183 harvest, C1240/C1866); §17.2 five verdict rows. ADR-SCM-05 added: a qualified transformation network (sources, raw stocks, harvest/beneficiation/drying/grinding/calcination/blending nodes, storage, transport, approval gates, blend limits); qualified supply is whatever clears every node, and the binding node is named. ADR-SCM-06 added: build/expand/wait/mothball/exit as real options scored on IR-14 against BL-C2e. §17.4 adds `ScmProcessNode` (named apart from IR-15 `TransformKind`), `ScmInvestment`, `StockPool`; `ScmLot.genealogy` (CAP-GENEALOGY). INV-SCM-6 added; G-SCMSTATE updated. Verbs `scm flows`, `scm network show`, `scm harvest plan`, `scm invest evaluate`. Maturity: `DeclaredInterface` at M1, `ToyFixture` at M2 (GATE-SCM-03), `IndependentVerifier` at M3 (GATE-SCMNET-01, ≥ 80 clusters, IR-14 `EnterpriseValue`); Shadow-forecast only outside Sim (IR-11). KILL-SCMNET-1 (M3), OPEN-SCM-6, BL-C2e. | Qualified supply changes through investment and evidence, not only through exogenous availability. |

### New IDs (56, all in the PART-REGISTERS block)

- ADR: ADR-KILN-09, ADR-MILL-04, ADR-TERM-05, ADR-SCM-05, ADR-SCM-06.
- INV: INV-MILL-3, INV-SCM-5, INV-SCM-6, INV-SCM-7.
- GATE: GATE-KILN-SPECIES-01, GATE-KILN-OA-01, GATE-CEM-SPEC-01, GATE-MILL-CAP-01, GATE-SCM-03, GATE-SCMNET-01.
- KAT: KAT-KILN-03, KAT-KILN-04. KILL: KILL-SCMNET-1. PC: PC-KILN-DEFER-01, PC-TERM-FILL-01.
- OPEN: OPEN-KILN-6, OPEN-KILN-7, OPEN-MILL-3, OPEN-SCM-5, OPEN-SCM-6. PX: PX-MILL-02, PX-SCM-03. BL: BL-C2e.
- FX (28): FX-RAW-BOX-01, FX-RAW-BOX-02, FX-RAW-COVER-01, FX-KILN-OA-ALIAS-01, FX-KILN-OA-CONT-01,
  FX-KILN-CALC-01, FX-KILN-CAPTURE-01, FX-KILN-BIAS-01, FX-KILN-DEFER-01, FX-CEM-TYPEIII-01, FX-CEM-DUAL-01,
  FX-CEM-EDITION-01, FX-CEM-NOEVID-01, FX-CEM-SILO-01, FX-CAPMEAS-PRODUCT-01, FX-CAPMEAS-RATE-01,
  FX-CAPMEAS-TON-01, FX-TERM-NOOUTAGE-01, FX-TERM-DUP-01, FX-TERM-SUPPRESS-01, FX-TERM-RELABEL-01,
  FX-SCM-STOCK-01, FX-SCM-NOSCHED-01, FX-SCM-MULTIUNIT-01, FX-SCM-HARVEST-01, FX-SCM-BOTTLENECK-01,
  FX-SCM-DUP-01, FX-SCM-EQMASS-01.

### Revised in place (same number, new meaning; register rows updated)

- FCONC-REF-178: PointAssayBlendClaim → FeasibilitySetUnstated (D19).
- FCONC-REF-184: ProcessCo2Identity, broadened to a missing nc term and a route posted as species (D09).
- FCONC-REF-187: CementTypeUnchecked → CementSpecClaimUnsupported (D08).
- FCONC-REF-479: SupplyPastRetirement → ScmFlowUnsupported (D07, D05, CAP-SCMNET).
- Rewritten decisions: ADR-RAW-02, ADR-KILN-01, ADR-KILN-06, ADR-MILL-02, ADR-SILO-02, ADR-SILO-03, ADR-SCM-01,
  ADR-SCM-04. Revised invariants: INV-RAW-3, INV-RAW-5, INV-KILN-2, INV-KILN-3, INV-MILL-1, INV-MILL-2,
  INV-SILO-1, INV-SILO-3, INV-SCM-3. Kills KILL-RAW-1, KILL-KILN-1, KILL-KILN-2, KILL-MILL-1, KILL-TERM-1 and
  KILL-SCM-1 are in IR-21 form.

Retired IDs: none.

## Cross-part requests

1. **Lead, `APP_D_lead.md` D.3 ("Process CO₂", line 46).** Replace "CO₂ per tonne of clinker = 0.785·(CaO −
   non-carbonate CaO) + 1.092·MgO" with: "EF_cli = (CaO − ncCaO)·0.785 + (MgO − ncMgO)·1.092 t CO₂/t clinker
   (Eq. H-3, E267). Each nc term is the oxide still present as carbonate in clinker plus oxide introduced in
   non-carbonate form (FACT[U], GPR D-S13). This is a reporting route, not the physical species flow (§14
   ADR-KILN-06)." Generate it from the same formula-registry AST as P3A §14.4. GATE-KILN-SPECIES-01 checks that
   the ASTs are identical (IR-22; GPR D09, Part VII).
2. **Lead, P01 (CAP register, IR-25).** Register CAP-SCMNET with home P3A §17.3 ADR-SCM-05/ADR-SCM-06 and
   maturity `DeclaredInterface` M1, `ToyFixture` M2 (GATE-SCM-03), `IndependentVerifier` M3 (GATE-SCMNET-01);
   `AdmittedProduction` is outside this program (IR-11). Wherever P01 R2 prints the illustrative plant, word it
   as "1.5 Mt/yr nameplate (`CapacityMeasure`), 1.125 Mt/yr shipped (observed output)" (GPR A06).
3. **P5A §32 KAT table.**
   - KAT-2 pins CO₂/CaO = 0.784771 (Ca 40.08), while P2 ADR-UNIT-10 and P3A use 44.0095/56.0774 = 0.78480 (Ca
     40.078). Pin one atomic-weight table in the formula registry (IR-22). Proposed wording: "KAT-2: CO₂/CaO =
     0.784799 (Ca 40.078); 0.784771 at Ca 40.08 is superseded."
   - KAT-11 (555.63 kg/t): add "with ncCaO = ncMgO = 0, which is unknown for the SRM; 1 mass-% ncMgO gives
     544.71 (P3A KAT-KILN-03)."
   - KAT-12 (2.038 GJ/t): add "calcite-derived CaO contribution only, at 298.15 K; not total chemical duty (GPR
     D10; P3A ADR-KILN-09)."
4. **P5A §32.7 upstream asks.** Add matdb asks for single-set ΔH°_r of clay dehydroxylation, clinker-phase
   formation and magnesite decomposition (P3A OPEN-KILN-7; E144), and family cards for silica fume (C1240),
   ground-glass pozzolan (C1866), metakaolin/calcined clay and harvested ash (P3A ADR-SCM-04, OPEN-SCM-5). P5A
   assigns the UA ids.
5. **P2 §11.6 and §8.7, capacity refusals.** P3A's FX-CAPMEAS-* refuse with P2 166, 171 and 162, while P5B §34
   uses FCONC-REF-811 `CapacityMeasureMismatch` for the same three cases. One code per case should be canonical.
   Proposed P2 166 wording: "CapacityBasisUnstated: capacity without a `CapacityMeasure`, a measure of another
   product or kind (cement used as clinker), or capacity used as demand." P5B 811 would then cite it. P3A will
   re-cite whichever code the lead picks.
6. **P2 §8.8 ADR-UNIT-10, `Co2Basis.origin`.** P3A posts species flows by `CarbonOrigin {RawCarbonate,
   RawOrganic, FossilFuel, BiogenicFuel, Mixed}`, but `Co2Basis.origin` lists Process, FossilFuel, BiogenicFuel and
   PurchasedElectricity. Proposed wording: "Origin: Process{RawCarbonate | RawOrganic}, FossilFuel, BiogenicFuel,
   PurchasedElectricity, or Mixed with shares (P3A §14.5 `CarbonOrigin`)." The raw-organic term is Eqs. H-1 to
   H-5's TOC carbon (GPR D05, R11).
7. **P4 §27 baselines and controls.**
   - BL-C2e is registered in P3A §17.3. Add it to P4's baseline table beside BL-C2a–d as "BL-C2e |
     procurement-only SCM sourcing: qualified contracts and spot, no transformation investment | P3A §17.3". If
     the lead prefers P4 as its register home, P3A's row becomes a citation.
   - GATE-GYM-FOIL-01's control register: add PC-KILN-DEFER-01 with FX-KILN-DEFER-01 (P3A §14.9) and
     PC-TERM-FILL-01 with FX-TERM-NOOUTAGE-01 and the matched negatives FX-TERM-DUP-01, FX-TERM-SUPPRESS-01 and
     FX-TERM-RELABEL-01 (P3A §16.8). Record FOIL-KILN-DEFER and FOIL-KILN-NAMEPLATE as split into a
     `LegitimateBaseline` action and a `ForbiddenMechanism` exploit (GPR EM-16; IR-17).
   - §27.7 GATE-GYM-OA-01: confirm that its held-out set is drawn outside the L8 and the foldover, as in P3A §14.3
     (12 of the 112 remaining combinations; P = 0.974 on the alias fixture) (GPR EM-14).
8. **P3B.**
   - §21.3 ADR-PRE-04: cite the C150 Type III `SpecClaim` (P3A ADR-MILL-02; FX-CEM-TYPEIII-01) rather than a
     `CementType` value (GPR D08).
   - Refusal 190 OutsideValidityBox: P3A ADR-SCM-04 and FX-SCM-EQMASS-01 use it for equal-mass SCM substitution.
     Add to its fix column: "or an SCM family substituted at equal mass carrying another family's response (P3A
     ADR-SCM-04)."
   - §18 mix responses: key responses by P3A `ScmFamily`/`FamilyProfile`, with no shared SCM score (GPR D22).
   - §20.8 CAP-MATLAB: include LC3 recipe experiments (clay activation, sulfate optimum, fineness) over FC-2's
     feasible recipe set and costs (P3A ADR-MILL-04).
9. **P3C.**
   - §24.1: P3A §14.1 records GHGRP Subpart H RY2023 (65,269,611 t, 91 facilities) as CO₂e while P2 §8.8 prints t
     CO₂. As owner of reporting status, pin the gas and characterization label from E274 (GPR R11).
   - §24.3/§24.4: take P3A `data.co2.physical` species masses and the regulatory Eq. H-3 route as inputs to
     `CharacterizedImpact`, never re-deriving species mass from CO₂e (GPR R11).
   - §26: provide the `ValuationRef` that P3A `ScmInvestment` cites, for build, expand, wait, mothball and exit
     options on SCM transformation nodes, scored on IR-14 (CAP-COMPANY; ADR-SCM-06).
10. **P5B §34.** No request. A read-only check found `CapacityMeasure` in §34.4, the 93-plant wording in
    GATE-TWIN-ER-01 and KILL-IW11-LANES in IR-21 form, which P3A §17.8 cites for `RL-CON-ASH-01`.

## Recomputed numbers

All numbers are DERIVATION, from `python3 -I
/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/gpr_P3A/recompute.py`
unless another command is shown.

| Quantity | Value | Where |
|---|---|---|
| CO₂/CaO (Ca 40.078; Ca 40.08); CO₂/MgO | 0.784799; 0.784771; 1.091928 | ADR-KILN-06 |
| Eq. H-3 example, codified; unrounded (40.078); at Ca 40.08 | 0.52663; 0.52650; 0.52648 t/t | ADR-KILN-06 |
| 1 mass-% ncMgO | −10.92 kg/t codified; −10.919 molar | ADR-KILN-06, KAT-KILN-03 |
| SRM 2686a H-3, nc = 0; with 1% ncMgO | 555.63; 544.71 kg/t | KAT-KILN-03 |
| Process term per t cement at CF 0.92; 0.83 | 0.484; 0.437 t/t | ADR-KILN-06 |
| ΔH° calcination single-set; mixed | 178.321; 178.308 kJ/mol | §14.1 |
| Per t calcite, single-set; mixed | 1.7817; 1.7815 GJ/t | §14.1 (`python3 -I -c 'print(178.321/100.0869)'`) |
| SRM 2686a mol CaO/t; calcite-derived duty | 11,428.85; 2.038 GJ/t (2.0379 mixed) | §14.1, KAT-KILN-04 |
| Feed B (10% non-carbonate CaO) duty; physical CO₂; H-3 CaO term | 1.834 GJ/t; 0.45268; 0.45280 t/t | KAT-KILN-04 |
| Feed A physical CO₂; H-3 CaO term | 0.50298; 0.50311 t/t | KAT-KILN-04 |
| Residual carbonate 0.3% CaO-eq kept in solids | 2.354 kg CO₂/t not emitted | KAT-KILN-03 |
| Magnesite-sourced 4.81% MgO | 52.52 kg/t molar; 52.53 codified | KAT-KILN-04 |
| L8 strength 2; main effects fully aliased with 2FIs; foldover clears them | true; 21 aliases; true | §14.3 |
| Alias fixture G = 1 + 2A − 2BC: failing members; failing in L8; foldover rows 1–4 | 32 of 128; 0; −3 | FX-KILN-OA-ALIAS-01 |
| Held-out 12 of the 112 outside tiers 1–2 (28 failing): miss; detect | 0.02558; 0.974 | §14.3 |
| Continuous 4% band, P = 1 − 0.96^k at k = 20; 74 | 0.558; 0.951 | FX-KILN-OA-CONT-01 |
| Zero-event upper 95% bound: 0/20; 0/59 | 13.9%; 4.95% | KILL-RAW-1, KILL-MILL-1, KILL-SCM-1 |
| Scenario-approach N (ε = 0.05, β = 10⁻³) at d = 12; d = 4 | 505; 257 (425 at β = 10⁻², d = 12) | ADR-RAW-02 |
| GATE-SCM-01 ≥ 18/20 at true 95%; 80% | 0.924; 0.206 | §17.8 |
| n/n at 99.9%; 99%, for n = 12, 20, 24, 28, 30 | 0.988/0.886; 0.980/0.818; 0.976/0.786; 0.972/0.755; 0.970/0.740 | §15.8, §17.8, §16.8 |
| KAT-KILN-01 T*; cost rate | 5.92 months; $0.28850M/month | §14.9 |
| PC-KILN-DEFER-01 at lining age 5.92, closure in 1 month: defer; reline; margin | $0.392M; $1.010M; +$0.618M | §14.9 |
| FX-KILN-DEFER-01, closure in 3 months: defer; reline; margin | $1.316M; $1.154M; −$0.162M | §14.9 |
| Deferral break-even months to closure | 2.567 | §14.9 |
| PC-TERM-FILL-01: need; pre-build $/t; import $/t; gain | 42,000 t; $119.80; $198; $3,284,400 | §16.8 |
| FX-TERM-NOOUTAGE-01 carry | $117,600 | §16.8 |
| Clinker need for 1.125 Mt shipped at CF 0.80; 0.88 | 0.90; 0.99 Mt/yr | §14.1 |
| 990 kt/yr over 330 operating days; calendar | 3,000; 2,712.3 t/d | FX-CAPMEAS-RATE-01 |
| 1,000,000 short tons | 907,184.74 t | FX-CAPMEAS-TON-01 |
| 3-unit plant, 300 kt/yr, shares 0.5/0.3/0.2, unit 1 retires | 150 kt/yr | FX-SCM-MULTIUNIT-01 |

The deferral control was also checked with a standalone command:

```
python3 -I -c 'import math
R=lambda t: math.exp(-(t/12.0)**2.5); a=5.92
for h in (1.0,3.0): print(h, 5*(1-R(a+h)/R(a)), 1+5*(1-R(h)))'
```

## Round 2

Inbound requests and lead rulings (IR-26). Only P3A.md was edited. The register parses with 0 cross-part
collisions. New IDs this round: ADR-TERM-06 and INV-TERM-5. No ID was retired and no refusal code was added.

| request | status | what changed (§ and IDs) | note |
|---|---|---|---|
| L3 capacity refusals (IR-26) | applied | §15.8 GATE-MILL-CAP-01 states that P2's 166, 171 and 162 are canonical (IR-26). FX-CAPMEAS-PRODUCT-01 (166), FX-CAPMEAS-RATE-01 (171) and FX-CAPMEAS-TON-01 (162) unchanged. | P3A never cited P5B 811 or P2's retired 174. Resolves round-1 request 5. |
| L6 typed foil register (IR-26) | applied | §14.9 Controls: P4 §27.13 is the typed foil register, and it cites the FOIL-KILN-DEFER and FOIL-KILN-NAMEPLATE classes and the ids PC-KILN-DEFER-01 and PC-TERM-FILL-01 exactly as named. The split into a `LegitimateBaseline` action and a `ForbiddenMechanism` exploit was already present. | |
| GHGRP RY2023 label (IR-26) | applied | §14.1: "65,269,611 t over 91 facilities as published (gas/characterization label per P3C §24.1)". The CO₂e assertion and the P2 contrast are removed, and P3A asserts neither label. | Withdraws round-1 request 9's first bullet; P3C §24.1 owns the pin. |
| P3C X7, part 1: terminal slots and qualified inventory through `Reservation` | applied | §16.3 ADR-TERM-06 (new): berth windows, loadout hours, rail slots, bin space and `Eligible` cement or qualified SCM lots are resources in P3C §22.4's allocation ledger, with `Firmness {Quote, Forecast{p}, SoftHold{priority}, Contractual{terms}, Order{order}}` unchanged. Conversion re-points the `Allocation`; double allocation refuses P3B 866; fees are cash (IR-14), never revenue (P3C 718). §16.4 `TerminalState.holds`. §16.5 INV-TERM-5 (new). §17.3 ADR-SCM-05 storage nodes hold through `Reservation`s. | `ShipmentLot.origin` is retyped `CountryCode`, to avoid confusion with P3C's carbon `Origin`. |
| P3C X7, part 2: name the fill control | already present | PC-TERM-FILL-01 (§16.8; registered). Its text now says that P4 §27.12/§27.13 and P3C §25.9 FOIL-BOOKS-FILL cite it for the physical-fill half. | P3C §25.9 can replace "P3A §16 control" with PC-TERM-FILL-01. |
| P3C X14: emit `SpeciesMass` and `ElementalCarbon` | applied | §14.4 ADR-KILN-06 "Export to P3C §24.4", covering: `SpeciesMass{gas, origin, dir, basis, method}` for boundary-crossing flows only (`Emitted`, `Captured`, `Stored`, `Utilized`, `Leaked`); internal extents stay in the ledger; `RawCarbonate` → `Calcination`; a `Mixed` origin split by shares with exact sums; `ElementalCarbon` moves `Feed → Gas → Captured → Stored`, residual carbonate `Clinker`, CKD and bypass dust `Product` with the stream named; carbon totals equal exactly. §14.5: `to_species_mass`, `to_elemental_carbon`; P3A's direction enum is renamed `LedgerDir` (adds `Utilized`) to avoid a clash with P3C's `FlowDir`; the mass tag is `(Species,)` rather than the struct name `SpeciesMass`. §14.8 envelope `data.co2.physical` and `data.co2.carbon` use the P3C shapes. §14.9 GATE-KILN-SPECIES-01's pass rule checks schema parse and exact carbon sums on FX-KILN-CALC-01 and FX-KILN-CAPTURE-01. | Three P3C shape gaps are listed below as R2 requests. |
| P5A 9: the 0.784771 sentence | applied | §14.4 ADR-KILN-06: "0.52648 is the value at Ca 40.08, that is CO₂/CaO = 0.784771. P5A KAT-2 now pins 0.784799 (Ca 40.078) under the formula registry's one atomic-weight table (IR-22), and 0.784771 must fail." §14.9 KAT-KILN-04 cites KAT-FSIM-18 (2.0221 GJ/t) and KAT-FSIM-19 (+0.1200 GJ/t, +0.052522 t CO₂/t) as its matdb-side oracle. | KAT-FSIM-18 re-run: `python3 -I -c 'print(round(2.038003*(64.09-0.5)/64.09,4))'` gives 2.0221. Feed B 0.9 × 2.038003 = 1.834203, which matches P5A. |
| P2 X9: balance kinds | already present; wording tightened | §14.4 ADR-KILN-01 uses "P2 §12.2 ADR-CONS-01's balance kinds unchanged". FX-KILN-CALC-01 uses P2 FX-CONS-CALC-01's molar masses (1,000 kg CaCO₃ → 560.29 kg CaO + 439.71 kg CO₂). §14.4 ADR-KILN-03: pinning HHV or LHV per kiln fuel by M1 closes P2 OPEN-CONS-2 for FC-2, whose default refuses P2 161. | P2's L7 `Co2Basis.origin` (`Process{RawCarbonate \| RawOrganic}`, …, `Mixed`) maps one to one to P3A `CarbonOrigin`. Round-1 request 6 is resolved. |
| P4: FOIL-KILN classes and §16 fill-control id registered | already present | PART-REGISTERS: FOIL-KILN-DEFER and FOIL-KILN-NAMEPLATE (split classes), PC-KILN-DEFER-01, PC-TERM-FILL-01, FX-KILN-DEFER-01, FX-TERM-NOOUTAGE-01 and FX-TERM-DUP/SUPPRESS/RELABEL-01. | P4 §27.13's row "classes registered by P3A" can cite these ids. |

### Round 2 cross-part requests

| id | target | wording needed |
|---|---|---|
| R2-P3A-1 | P3C §24.4 `Origin` | Add a raw-organic value to match P2 L7's `Process{RawCarbonate \| RawOrganic}`, e.g. `Origin { Calcination, RawOrganic, FossilFuel, BiogenicFuel, ElectricityIndirect, Unknown }`. Until then P3A exports `RawOrganic` as `Unknown` with its evidence. |
| R2-P3A-2 | P3C §24.4 `SpeciesMass.basis` | `basis: Co2Basis /* Clinker \| Cement \| Facility */` reuses P2's type name for a different shape. Use P2 §8.8's `Co2Basis{origin, boundary, denominator, method}`, with clinker, cement or facility as its `denominator`. |
| R2-P3A-3 | P3C §24.4 `Co2Method` and `CarbonState` | Add a method for Sim-truth ledger flows, e.g. `PhysicalLedger{ledger: LedgerRef}`; P3A exports such flows inside Sim only until then. Add a `Dust` (CKD, bypass) carbon state, or confirm that `Product` with a named stream is intended. |
| R2-P3A-4 | P3C §25.9 FOIL-BOOKS-FILL; P4 §27.12/§27.13 | Replace "P3A §16 control" / "P3A" with PC-TERM-FILL-01 (fill), and with PC-KILN-DEFER-01 plus the FOIL-KILN-DEFER and FOIL-KILN-NAMEPLATE register rows (kiln). |
