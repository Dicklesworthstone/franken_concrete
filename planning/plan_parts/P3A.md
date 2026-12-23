SPINE-CONFLICT: (1) resolved: spine v1.0 §S10 now assigns 470–479 to P3A. The block is full (470–479 all used),
so the GPR revision (MO-REVISE-GPR) revises 178, 184, 187 and 479 in place and adds no refusal code.

## 13. Kiln-feed quarry chemistry and raw mix: LSF/SM/AM, raw-meal PSD and the franken_aggregates boundary

### 13.1 What it owns and the decisions it serves

- **Owns.** The chemistry and mass of kiln feed from the moment a parcel enters a registered kiln-feed node to the
  moment raw meal enters the preheater: bench-lot chemistry for captive pits, corrective purchases, blending-bed
  stacking and reclaim, raw-mill drying and grind, raw-meal chemistry and PSD. Code lives in
  `fconc-materials::cards::kiln_zone` (rung-0 moduli and burnability cards) and `fconc-world::kiln` (sealed
  bench, bed and raw-mill kernels), with the raw-mix LP in `fconc-solve::simplex` (spine §S8).
- **Does not own.** Extraction mechanics (drill, blast, load, haul, crush), the shared mine plan of a co-product
  pit, aggregate products and their measurement keys. Those are franken_aggregates' (`fquarry-`), and cross only
  by reference (P5A §35.5).
- **Decisions served** (R2:404–407; B3:370–371; B2 §6.10 FC-2 row 1):

| Decision | Clock | Desk | Separating observation |
|---|---|---|---|
| Raw-mix windows (LSF, SM, AM bands; MgO, alkali, Cl, SO₃ caps) | W | Campaign | raw-meal and clinker XRF |
| Raw-mix targets inside the Campaign bands | D | Line (Pour flavour) | hot-meal and clinker XRF |
| Corrective purchases (sand, iron ore, bauxite, high-grade stone) | W–Q | Campaign | corrective assays, cost |
| Bench-lot extraction sequence envelope (captive pit) | W–Q | Campaign | drill/channel composites, paired LOI |
| Bed stacking and reclaim pattern | D–W | Line | paired bed-inlet and reclaim-outlet assays |
| Layer-aware reclaim vs a well-mixed corrective | W | Campaign | held-out composite feed and outlet chemistry |
| Corrective-feeder ratio from the cross-belt analyzer | E (min) | none: frozen vendor APC | analyzer trace |

- **Base rates and fixtures.**
  - **Moduli (FACT[U]).** LSF = 100·CaO/(2.8·SiO₂ + 1.18·Al₂O₃ + 0.65·Fe₂O₃); SM = SiO₂/(Al₂O₃ + Fe₂O₃); AM =
    Al₂O₃/Fe₂O₃. Some standards use 1.2 for Al₂O₃ and correct CaO for SO₃. Typical control ranges are LSF 92–98,
    SM 2.2–2.8 and AM 1.2–1.8 (R7:196–203).
  - **Known answer (DERIVATION).** CaO 64.0, SiO₂ 21.0, Al₂O₃ 5.5, Fe₂O₃ 3.0: LSF = 6,400/67.24 = 95.18,
    SM = 21.0/8.5 = 2.471, AM = 5.5/3.0 = 1.833 (R7:232, R7-E098; recomputed).
  - **Raw-meal fineness straddles the Bond edge (DERIVATION).** An RRSB fit through typical raw-meal residues
    (R90 10–18%, R200 1.0–2.5%; inputs FACT[U]) gives P80 = 59.6, 65.2, 75.1 and 84.2 µm. FrankenSim's Bond card
    refuses P80 below 70 µm (E138), so the two finer cases are refused (B1 T-F4; `b1_known_answers.py`, re-run).
  - **Kiln-feed thermochemistry in matdb (FACT).** Packs exist for calcite, CaO, gypsum, anhydrite, dolomite,
    magnesite, quartz, kaolinite, hematite and alumina (E158). Calcite cp ends at 500 K (E159), and no calcite
    calcination reaction exists (E144).
  - **Tax boundary (FACT).** Cement-grade limestone takes 14% depletion under IRC §613(b)(7), and mining ends at
    "the introduction of the kiln feed into the kiln" (E296). The book consequence is P3C §25's.
  - **Value (FACT, model output).** Raw-mix & kiln fuel is worth $0.75M/yr median (p10–p90 $0.25–1.74M) for the
    illustrative plant (1.5 Mt/yr nameplate, 1.125 Mt/yr cement shipped; R2:391; §14.1). It ranks last of six
    plant families at φ < 0.1 ($0.36M) and third at φ 0.25–0.5 ($1.15M), where φ is the fraction of the year
    capacity binds (P01 R2; MOR C060, PARTIALLY_SUPPORTED).
  - **Decision volume (DESIGN, R2:404–406).** 50–100 piles per year; about 50 extraction plans; 10⁵ analyzer moves.

### 13.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| A stationary linear blend on point assays as the world | REJECT as world | rung-0 tool | B4 §3.3; R-08(4) |
| LSF/SM/AM rows `n(x) − L·d(x) ≥ 0`, `n(x) − U·d(x) ≤ 0`, d floored | ADOPT | production LP | B2 §6.2; X3 §2.7 |
| Robust feasibility over a declared joint set | ADOPT, preferred | set-scoped feasibility claim | B2 §6.2; GPR D19 |
| A box of independent per-oxide extrema | AMEND: conservative mode, warned | sound outer set, not invalid | GPR D19 |
| Bench chemistry: smooth field vs abrupt facies contact | ADOPT as two structural members | sealed truth | B2 §6.2 |
| Bed: staged mixing vs selective reclaim by named layers | ADOPT as two structural members | sealed truth | B2 §6.2 |
| Bond for the raw mill | ADOPT inside its domain only | P80 ≥ 70 µm; else FC card | E138; P5A KAT-9, 543 |
| Fundal burnability (free lime vs LSF, SM, coarse quartz, calcite) | ADOPT, rung 0 | agent card | R7:214, FACT[U] |
| Mine planning (drill, blast, haul) inside FC | REJECT | exogenous supply; FQ | P5A §35.5; C041, C042 |
| fsci `linprog` in production | REJECT | dev-only Oracle | X3 §2.8; R-02 |

### 13.3 Decisions

- **ADR-RAW-01. Raw-mix chemistry is linear in dry-basis oxide masses, with a positive denominator floor on every
  modulus.** With `x_i` the dry mass drawn from lot i in a window, C, S, A and F are linear sums of oxide mass
  equivalents on one pinned basis. D = 2.8S + 1.18A + 0.65F for the registered LSF convention. Each window [L, U]
  becomes `100C − L·D ≥ 0` and `100C − U·D ≤ 0`; SM and AM follow the same form on (A + F) and F. A floor
  `d ≥ d_min > 0` is a row of its own. Why: the form is exact for fixed assays, and an unfloored denominator lets
  the solver satisfy a ratio window with near-zero mass (B2 §6.2; X3 §2.7, verified). The LP has 4–12 variables and
  6–12 rows (B1 §6.7) and runs on the f64 simplex with exact rational re-verification of the terminal basis
  (R-02; GATE-SOLVE-01, P5A §31.8).
- **ADR-RAW-02. A feasibility claim names the uncertainty set it was checked on (GPR D19; IR-17 `CertScope`).**
  `UncertaintySet` has three kinds:
  - `PhysicalJoint`, the preferred and economically useful one: lots as end-member mixtures closed through mass
    (ADR-RAW-03), with a declared support domain;
  - `AdmittedFinite`, a finite set of joint oxide scenarios drawn from composite assays with their sampling support;
    scenario count is capped per request and recorded;
  - `ConservativeOuter`, an independent per-oxide box, admitted with a conservatism warning.

  The blend must satisfy every row on the declared set, or it is returned as a candidate with the failing scenarios
  or box faces named. If every physically admissible assay lies inside the box, a box-feasible blend is feasible for
  that physical subset, so impossible corners never reject it; box infeasibility is reported `ConservativeInfeasible`
  and never as physical infeasibility. A finite-scenario plan claims only the scenarios checked
  (`CertScope::TestedMembers`). A probability over the real lot population (`CertScope::PredictiveDistribution`)
  needs a coverage result, for example the scenario-approach bound under i.i.d. draws from the declared lot
  population: violation ≤ 5% at confidence 1 − 10⁻³ needs N ≥ 505 scenarios for the 12-variable LP and N ≥ 257 for 4
  variables (DERIVATION, `python3 -I` binomial tail Σ_{i<d} C(N,i)ε^i(1−ε)^{N−i} ≤ β; bound FACT[U], Campi–Garatti
  2008). Why: a solver given point assays cannot prove a tolerance for uncertain lots (B4 §6.6); a box that contains
  impossible lots is conservative, not invalid, and finite-scenario feasibility is not population coverage (GPR D19).
- **ADR-RAW-03. Stratification is sealed state; a bench or bed mean is never the world.** Sealed truth carries
  correlated bench domains (Ca, Si, Al, Fe, Mg oxide equivalents; S, Cl and alkalis; carbonate fraction; LOI;
  coarse calcite and quartz; moisture; grindability) closed through end-member masses, and beds as named layers
  with access paths. Two members per link: smooth vs abrupt-contact bench fields, and staged mixing vs selective
  reclaim (B2 §6.2). The agent sees delayed XRF composites, survey and moisture readings at their support. Why: a
  bench mean hides variability and wet-feed limits, and equal bulk assays with different layer histories give
  different outlet chemistry (B2 §3.2, the silo analogue).
- **ADR-RAW-04. The raw mill uses an FC-native grind card; Bond is called only inside its domain.** The card maps
  feed grindability, moisture and target residue to throughput, specific power and drying load. Bond is admitted
  when the measured or modelled P80 is at least 70 µm and refused below (E138; P5A 543). Why: raw meal sits on
  the edge, 59.6–84.2 µm (§13.1), so an implicit Bond call fails silently for fine targets.
- **ADR-RAW-05. The kiln-feed boundary is the node, not the pit.** A pit shipping only captive kiln feed is FC's;
  a pit shipping only aggregate is FQ's; in a co-product pit FQ owns extraction and custody up to the transfer
  into a registered kiln-feed stockpile node, and FC owns everything after it. The `to_node` decides (P5A §35.5,
  proposed upstream as UA-FQ-9). FC never models drill, blast, load or haul: a captive pit enters the world as a
  sealed `KilnFeedSupply` process of bench lots, and a co-product pit as `AggCustodyReceipt`s into the node. Why:
  MOR C041 (VERIFIED) finds the boundaries consistent with the overlap unassigned; FQ excludes "cement and lime
  operations, except as competing demand for stone" (P5A §35.1), so neither side may build the other's model.

### 13.4 Types and interfaces (DESIGN; `fconc-world::kiln`, `fconc-wire`)

```rust
pub enum OxideBasis { AsReceived, Dry, Ignited /* LOI-free */, ClinkerEquivalent }
pub struct KilnFeedNode { id: NodeId, plant: PlantId, kind: KilnFeedNodeKind /* Stockpile | Bed | RawSilo */,
    owner: SeamOwnership /* fconc-core::seam (IR-28 G04); P5A §35.4–§35.5 */, accepts: Vec<MaterialClass> }
pub struct BenchLot { lot: LotId, node: NodeId, dry_mass: Quantity<Mass, (OvenDry,)>, moisture: ClaimId,
    scenarios: AssayScenarioSet, support: Support, grindability: Option<ClaimId> }
pub struct AssayScenarioSet { basis: OxideBasis, loi: ClaimId, joint: Vec<OxideVector> /* each a feasible lot */,
    drawn_from: Vec<ClaimId>, cap: u16 }
pub struct RawMixWindow { id: WindowId, lsf: (Ratio, Ratio), sm: (Ratio, Ratio), am: (Ratio, Ratio),
    lsf_convention: ConventionId /* 1.18 or 1.2 on Al2O3; SO3 correction or not */, d_min: Ratio,
    caps: Vec<(Species, Ratio)> /* MgO, Na2Oeq, Cl, SO3 */, fuel_ash: ScenarioRef, valid: Interval<ConcreteTime> }
pub enum UncertaintySet { PhysicalJoint { model: ModelRef, support: SupportDomain },     // GPR D19
    AdmittedFinite(AssayScenarioSet), ConservativeOuter { bounds: Vec<(Species, Ratio, Ratio)> /* warned */ } }
pub struct RawMixPlan { draws: Vec<(LotId, Quantity<Mass, (OvenDry,)>)>, window: WindowId,
    checked_on: UncertaintySet, scope: CertScope /* fconc-core::receipt (IR-28 G04); IR-17 */,
    coverage: Option<CoverageResult>,
    feasible_in: Vec<ScenarioId>, failing: Vec<(FailingCase /* scenario or box face */, RowId, Ratio)>,
    outcome: SolveOutcome<Draws>, cert: CertificateRef /* fconc-core::ids; FMT-CERT-1 replay certificate */ }
```

`SolveOutcome` is P5A §31.6's, and `CertificateRef` (P2 §12.4, `fconc-core::ids`) points to the ledger's FMT-CERT-1
replay certificate for the solve (IR-28 G04). A `RawMixPlan` is feasible only when `failing` is empty; otherwise it
is a candidate.
Under `ConservativeOuter`, a non-empty `failing` reads `ConservativeInfeasible`, never physical infeasibility.

### 13.5 Invariants and guards

- **INV-RAW-1.** Every modulus row carries `d_min > 0`, and d ≥ d_min holds in every admitted scenario (176).
- **INV-RAW-2.** One oxide basis per blend; a conversion between bases passes through a registered `BasisBridge`
  with an LOI claim (P2 ADR-UNIT-02; 177).
- **INV-RAW-3.** Feasibility is asserted only on a declared `UncertaintySet` with its `CertScope`; a point-assay
  optimum is a candidate, and a population probability needs a `CoverageResult` (178; GPR D19).
- **INV-RAW-4.** Every kiln-feed parcel arrives through a registered `KilnFeedNode` with custody; an FQ parcel
  arrives only as an `AggCustodyReceipt` into that node (179; P5A 566 for the world spec).
- **INV-RAW-5.** Per lot and node, sealed truth closes receipts − draws − qualified losses = Δstock exactly, in mass
  and in each oxide-equivalent element. Observed receipts, surveys and assays are stored raw and never forced to
  close. Their `QuantityReconciliation` residual is a typed claim under stated scale, density and assay uncertainty
  and named missing-flow hypotheses, never a plug (P2 ADR-CONS-01, INV-CONS-1, as revised under GPR D05).
- **G-RAWMIX** runs INV-RAW-1…5 before a raw-mix plan is committed, rendered, exported or scored.

### 13.6 Refusals (block 176–189)

| Code | Name | Exit | Fires when → fix |
|---|---|---|---|
| 176 | ModulusDenominatorFloor | 3 | denominator ≤ `d_min` in an admitted scenario → drop the lot; new window |
| 177 | OxideBasisUndeclared | 3 | basis, LOI claim or LSF convention missing or mixed → `units convert --bridge` |
| 178 | FeasibilitySetUnstated | 3 | point assays, no checked set or scope, unscoped coverage → `rawmix solve --set` |
| 179 | KilnFeedWithoutCustody | 3 | draw with no custody into a kiln-feed node → register the node; import receipt |

### 13.7 Verbs

`fconc rawmix solve --window <W> --lots <set> --set joint|scenarios|box [--budget B]` (`--scenarios <set>` is the
`scenarios` form; `box` attaches the conservatism warning) · `fconc rawmix check <plan>` ·
`fconc rawmix explain <plan> [--denominators|--scenarios]` · `fconc quarry lots [--node N]` ·
`fconc quarry assay buy --lot L --kind xrf|loi|psd` (Sim: an evidence purchase at sealed cost) ·
`fconc robot-docs rawmix`. B1's `fconc solve rawmix` is an alias of `rawmix solve`.

### 13.8 What an agent sees and may do

- **Sees.** Delayed composite assays with support and lab error; moisture claims; bed tonnage by layer as booked
  (not as sealed); raw-mill power, residue and throughput with lag; the window registry; corrective offers as
  Contract measurands with validity windows. It never sees bench domains, bed access paths or the member law.
- **Envelope.** `data.rawmix{window, convention, basis, set{kind, scope, coverage}, conservatism_warning,
  scenarios_admitted, d_min, d_observed_min, feasible_in, failing[], cert{status, gap, determinism}}`. After 176,
  `next_actions` is `fconc rawmix explain <plan> --denominators`; after 178, `fconc rawmix solve --set joint` or
  `--scenarios <set>`; when two lots cannot be told apart,
  `fconc quarry assay buy --lot L --kind xrf` with its sealed price and expected information named.

| World | May | May not |
|---|---|---|
| Sim | author windows and Line targets as `PolicyArtifact`s; buy assays | read members, domains, paths (608) |
| Replay | re-solve archived windows on archived assays; compare plans | resolve a Real claim |
| Shadow | register raw-mix plans and outlet-chemistry forecasts on tenant XRF | write a feeder or analyzer setpoint |
| Real | closed here (IR-11); beyond it (IR-24): bands in a ratified `ConfigArtifact` | feeder, analyzer move (CC-5) |

### 13.9 Gates and kills

- **GATE-RAW-01 (M2, TARGET).** 40 registered raw-mix fixtures: 20 feasible and 20 infeasible, including a
  denominator crossing zero, a basis mismatch, a convention switch (1.18 vs 1.2) and the three set fixtures of GPR
  D19 (M1 toy, M2 full):
  - **FX-RAW-BOX-01:** a box-feasible blend whose box has physically impossible corners is accepted, with the
    conservatism warning, and never rejected for those corners;
  - **FX-RAW-BOX-02:** a blend infeasible on the box but feasible on the physical joint set is reported
    `ConservativeInfeasible`, never physically infeasible;
  - **FX-RAW-COVER-01:** a finite-scenario plan that asserts a real-population probability without a coverage
    result refuses 178; the same plan with `CertScope::TestedMembers` passes.

  Pass at 40/40 dispositions and zero feasibility claims refuted by enumeration of the declared set.
  Arithmetic: 40/40 passes with P = 0.999⁴⁰ = 0.961 at a true per-fixture accuracy of 99.9% and 0.99⁴⁰ = 0.669 at
  99%, so it separates "correct" from "usually correct". The LP itself is GATE-SOLVE-01 (P5A §31.8, M1).
- **GATE-MAT-BAL-01, FC-2 subset** (P3B §18.14; §14.9) includes B2 KAT 2: blend windows match manual moduli with
  positive denominators, and empty denominators refuse.
- **KILL-RAW-1 (M2; GPR EM-28; IR-21; IR-28 G01).** Kill dispositions in this part list class, any IE verdict,
  quarantine, fallback, residual exit and reentry, in that order. No kill in this part fires with class
  `InsufficientEvidence`, and every residual exit is §36.4's default unless it names stricter criteria.
  - *Class:* `NoMaterialBenefitAtPrecision`, and only at a registered equivalence bound. Scenario-robust and
    point-assay plans must take the same draws in all of ≥ 59 registered stratified worlds; 0/59 bounds the
    action-difference rate at 4.95%, one-sided 95% (DERIVATION, 1 − 0.05^{1/59}). The paired robust-minus-point
    expected cost of out-of-window feed, under the registered estimator, must also have an upper 95% bound below the
    registered materiality threshold.
  - *IE verdict (no kill; IR-28 G01, G02, D3):* 0/59 action differences whose cost bound still reaches the
    materiality threshold. The fallback drops the joint-set model from scoring, a simplification, so the IE
    verdict refuses the simplification claim (that point assays suffice), keeps the scenario-robust model scored,
    and quarantines nothing. A run short of its 59 registered worlds is not terminal: 0 differences in 20 worlds
    bounds the rate only at 13.9%, so the run continues to 59, or the kill fires as `BudgetExceeded`. It is a
    kill-only IE record (`ie_only`; §36.2 rule 8): the comparison is the kill's own and reads no gate.
  - *Quarantine:* only the scored robust-feasibility claim. Joint-set solving stays available as an advisory mode.
  - *Fallback:* point-assay LP plus a post-hoc joint-set check that can only refuse.
  - *Residual exit:* the default (§36.4). The disposition is recorded, the quarantine is in force, and the
    fallback's gates are green: GATE-RAW-01's fixtures and GATE-SOLVE-01 on the point-assay LP.
  - *Reentry:* any registered world in which the two plans differ in action reopens the question, through a new
    versioned qualification on fresh stratified worlds. The failure record is never deleted.

### 13.10 OPEN items

| Id | Item | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-RAW-1 | LSF convention per tenant (1.18 vs 1.2; SO₃ correction) | FC-2 lead | M2 | unversioned refuses 177 |
| OPEN-RAW-2 | Raw-meal residues for the RRSB fit (FACT[U]) | FC-2 lead | M2 | Bond only on measured P80 ≥ 70 µm |
| OPEN-RAW-3 | Fundal coefficients from the primary source | FC-2 lead | M2 | rung-0 card, FACT[U]; never truth |
| OPEN-FQ-JOINTPIT | UA-FQ-9 acceptance (P5A §35.8) | both leads | M2 | exogenous kiln-feed supply |

### 13.11 What it does not claim

- No reserve or resource estimate: `reserve_disclosure_claim` is hard-false (spine §S13.2).
- No mine plan, extraction schedule or haul model for any pit.
- No plant-specific raw-mix window or burnability prediction without GATE-MAT-DATA-01 (P3B §18.14) on a held-out
  regime with paired source and outlet assays.
- No claim that a feasible blend under the admitted scenarios is feasible for the real lot population without a
  `CoverageResult`; no claim that a box-infeasible blend is physically infeasible (GPR D19).

## 14. Pyroprocess: kiln, PH/PC, cooler, clinker phases, fuels and AF, volatiles, headroom, refractory, campaigns

### 14.1 What it owns and the decisions it serves

- **Owns.** The FC-2 line from raw meal to clinker: preheater, precalciner, kiln and cooler stage balances; clinker
  phases; fuels and alternative fuels; volatile cycles and bypass; the physics of emissions headroom; carbon as an
  element balance, CO₂ and other gases as species flows produced by reaction extents, and the Eq. H-3 reporting
  route as a separate calculation (GPR D05, D09, R11); the reaction-extent thermochemistry of raw meal to clinker
  (GPR D10); refractory and coating condition; campaigns, stops and outages; the Campaign desk. Code
  lives in `fconc-world::kiln` (sealed members), `fconc-materials::cards::{kiln_zone, carbon}` (rung 0) and
  `fconc-solve::decomp::{outage_enum, fix_relax}` with `pdlp` and `bnb` (spine §S8). FC-2 is one PH/PC line, two
  finish mills and 2–4 terminals (spine §S12).
- **Does not own.** Emissions reporting, permit status and the regulatory-status lattice (P3C §23); carbon
  instruments and EPDs (P3C §24); the book treatment of relines and inventory (P3C §25); APC setpoints.
- **Decisions served** (B2 §6.10 FC-2 column; B4 §6.6; X7 §2.6; P01 R4 value per decision):

| Decision | Clock | Desk | Value per decision (P01 R4, FACT[U]) |
|---|---|---|---|
| Kiln run/stop, outage window, refractory scope | W | Campaign | ≈ $0.4M per refractory-scope call |
| Fuel and AF mix at equal priced thermal input | W | Campaign | value bullet below |
| Bypass-rate band by hot-meal Cl (not an hourly setpoint) | W | Campaign | OPEN-KILN-3 |
| Emissions headroom allocation across the window | W | Campaign | consequence priced in P3C §23 |
| Purchase clinker vs run, with accessible-stock limits | W | Campaign | §15.3 ADR-SILO-03 |
| Fuel feed, ID fan, SNCR dose, CKD wasting moves | E–H | none: frozen vendor APC, BL-C2c | ≈ $2 per APC move |

- **Base rates and fixtures.**
  - **Heat (FACT[U]).** Best precalciner ≈ 3.3 GJ/t clinker; wet kilns ≈ 6.0; 15-plant Canadian average 4.69
    (range 3.68–6.87) (E351).
  - **Calcination (DERIVATION; GPR D10).** ΔH°₂₉₈ = 178.321 kJ/mol on one reference set (P5A KAT-1). E160's
    −635.09 − 393.522 + 1,206.92 = 178.308 mixes references and is declared mixed (KAT-3). Per tonne of calcite this
    is ≈ 1.78 GJ (178.321/100.0869 = 1.7817; 1.7815 mixed). On SRM 2686a, 0.6409 × 10⁶/56.0774 = 11,428.85 mol
    CaO/t, and × 178.321 kJ/mol = 2.038 GJ/t clinker (2.0379 at 178.308).
    - That figure is the **calcite-derived CaO contribution only**. It assumes all stipulated CaO arose from calcite
      at the 298.15 K reference, with every other reaction excluded (P5A KAT-12).
    - It is not the total chemical duty of a real raw meal. MgCO₃ decomposition, clay dehydroxylation, free
      moisture, exothermic clinker-phase formation and the origin of each oxide need their own terms (ADR-KILN-09).
    - It is never reported as kiln duty.
    - The SRM's oxides are informational values without assessed uncertainty (FACT[U], GPR D-S14).
  - **Rung-2 stage reference (FACT).** CEMCAP D4.1 Table 3.2: heat input 3.197 and 3.135 GJ/t clinker; total
    specific CO₂ 0.8631 and 0.8456 t/t; 104.47/33.51 = 3.1176 vs the printed 3.135, a real 0.017 GJ/t gap; the
    two models differ by about 2% (X7 row 20, Zenodo record 1001664; the B2 SINTEF URL returns 404).
  - **US scale (FACT).** Clinker 69 Mt in 2025 and capacity 100,000 kt (E202, E207); MIS clinker 70,706,090 t
    (E209–E210); utilization 69% (2025) and 73.9% as published for 2023 (E207, E226), 73.8% from the rounded
    76,789 of 104,000 kt; 93 clinker plants and
    126 kilns, Missouri at 84.8% (E225). The capacity figures are annual clinker `CapacityMeasure`s whose kind and
    calendar are pinned at ingest (P2 §8.7; GPR A06). GHGRP Subpart H RY2023 totals 65,269,611 t over 91 facilities
    as published (gas/characterization label per P3C §24.1), clinker CBI (E266–E275). This part asserts neither CO₂
    nor CO₂e for it, because CO₂ mass and CO₂e are different quantities (GPR R11; IR-26).
  - **Limits (FACT).** NESHAP LLL Table 1, existing kilns: PM 0.07 lb/t clinker, Hg 55 lb/MM t clinker, THC
    24 ppmvd, HCl 3 ppmvd at 7% O₂; new kilns PM 0.02 and Hg 21 (E263). NSPS F (kilns after 2008-06-16): NOx 1.50
    and SO₂ 0.4 lb/t clinker, 30-operating-day rolling averages (E265). RIN 2060-AV00 is at proposed-rule stage
    (E264); its status is P3C's.
  - **Value (FACT, model output; MOR C059, C060, PARTIALLY_SUPPORTED).** The illustrative plant has a 1.5 Mt/yr
    nameplate and ships 1.125 Mt/yr of cement (R2:391, DR:123), which needs 0.90–0.99 Mt/yr of clinker at clinker
    factors 0.80–0.88 (DERIVATION: 0.90/1.125, 0.99/1.125). Nameplate is a `CapacityMeasure`, shipments are an
    observed output, and neither is a clinker capacity (GPR A06). The fuel bill is 0.90–0.99 Mt clinker ×
    3.3–4.5 GJ/t × $2.5–5/GJ = $7.43–22.28M, central $13.82M; a 2–5% saving is $0.28–0.69M/yr. One point of
    throughput is $0.984M sold out and $0.246M at φ = 0.25; kiln reliability and refractory is worth $0.76M median
    ($0.45–1.25M) (P01 R2). Vendor 2–5% claims are unaudited (E343, E344), and the CEMCAP 2% gap is too wide to
    certify most of them (X7 §2.6).

### 14.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Reduced-order stage ensemble (≈ 8 control volumes, 5-min tick) | ADOPT | rung-1 sealed truth | B2 §6.3, §6.9 |
| Axial, cross-section or CFD kiln as truth | REJECT | episode study only | 548 CPU-days/yr (X7 row 18) |
| One structural family per link | REJECT | — | R-08(1); B2 §6.3 |
| Sibling family as the comparator | REJECT | — | R-08(2); A-02 |
| An Event/Hour kiln desk | REJECT | frozen vendor APC (BL-C2c) | B3:349; E354 |
| Bypass as an hourly setpoint | AMEND | weekly band by hot-meal Cl | X7 §2.6 |
| Vendor kiln-AI savings as inputs | REJECT | switchback-certified claim only | E343, E344; IW #7 |
| Refractory: wear + age hazard vs shock/spall | ADOPT, two members | family-invariant mark | B2 §6.3; X7 §3.1 |
| Outage enum × lifted PDLP + fix-and-relax + B&B residue | ADOPT | Campaign solver | R-02; X3 §2.7 |
| Monolithic MILP (HiGHS) in production | REJECT | Oracle only | R-02; P5A §31.6 |

### 14.3 The fidelity ladder and the truth axes

| Rung | Content | Who sees it | Cost per Campaign (24 mo) |
|---|---|---|---|
| 0 | public operator models: moduli, Bogue potential, heat card, volatiles, Weibull | agents | negligible |
| 1 | sealed reduced-order ensemble; two structural families per link; OA | sealer | 21.27 G: 106–1,063 CPU-s |
| ROM | rung 1 with hourly PH/PC/kiln/cooler ticks | sealer | 2.77 G: 14–138 CPU-s |
| 2 | KATs, CEMCAP stage reference, held-out real data | comparators | per fixture |

- **Cost arithmetic (DERIVATION, X7 rows 18–19; DESIGN for the ROM).** Per year, PH/PC/kiln/cooler = 105,120
  five-minute ticks × 8 volumes × 12,000 ops = 10.092 G; finish mills 0.431 G; other 0.112 G; total 10.634 G. 24
  months is 21.27 G, which at 2×10⁸–2×10⁷ ops/s is 106–1,063 CPU-s; 26 months (window + 8 weeks of jitter) is
  23.04 G and 115–1,152 CPU-s. The Campaign budget is 1,800 CPU-s per rollout (R-03): 1,800/1,152 = 1.56× headroom
  at the slow end. The ROM is (10.092/12 + 0.431 + 0.112) × 2 = 2.77 G; it scores only after GATE-GYM-ROM-01 (P4
  §27.22: within 2%, same contrast sign and gate decision). Rung 0 is the exportable object (X7 §2.5). The four
  certification tiers below run 8 + 8 + 12 = 28 member rollouts per seed instead of 8: 32,256 CPU-s per seed at the
  slow end, against 9,216 for the screen alone (DERIVATION; GPR EM-14).
- **Truth axes (DESIGN; B2 §6.2–§6.3).** Seven two-level structural axes, one standard L8(2⁷) member array (A-02):

| Col | Axis | Level 1 | Level 2 |
|---|---|---|---|
| A | Precalciner law | temperature/residence closure | CO₂-pressure and PSD-dependent kinetics |
| B | Kiln burnability | process-conditioned phase map | independent lagged burnability, ash/mineral spread |
| C | Cooler | effective heat transfer | two-bed channeling and constraint |
| D | Volatiles | lagged recirculation | hysteretic deposition and release, reducing-zone S |
| E | Refractory | cumulative wear + age hazard | competing shock/spall risk |
| F | Clinker phases | constrained phase map | QXRD end-members with cooling history |
| G | Bed and bench (§13) | staged mixing, smooth field | selective layer reclaim, abrupt contact |

  Members follow L8 rows 1–8 (row 1 = 1111111; row 2 = 1112222; … row 8 = 2212112). Strength 2 is verified: each
  of the 21 column pairs shows each of the 4 level pairs exactly twice (`python3 -I` pair count). These join spine
  §S13.4's known decision-flipping axes as FC-2 entries. Stresses come from P4's register: CON-MS-01
  KilnHazardAging, 02 RawChemistryDrift, 03 AltFuelVariability, 04 BottleneckShift, 12 MeasurementBias, 19
  EmissionsHeadroom, 24 ObservationLatency.
- **Certificate scope (GPR EM-14; IR-17).** The 8 members screen the 2⁷ = 128 combinations; they do not certify
  them.
  - L8(2⁷) is saturated resolution III. In ±1 coding each main effect is aliased with three two-factor
    interactions (A = BC = DE = FG, and so on; 21 aliases, `python3 -I`). A certificate on these rows is therefore
    `CertScope::TestedMembers` over 8 named members.
  - Four tiers, each a registered member set:
    1. the L8 screen, used for discovery;
    2. its mirror foldover, 8 more members with every level flipped. Together they form a 16-member resolution-IV
       design whose main effects are clear of all two-factor interactions (verified). It runs before any
       main-effect or per-axis claim;
    3. 12 stratified random held-out members drawn from the 112 combinations outside tiers 1–2, sealed and kept
       for confirmation only;
    4. CAP-CEGIS adversarial search (P4 §27) on fresh sealed instances, including continuous interpolations
       between each axis's two laws.
  - Registered joint-support constraints exclude physically implausible combinations from every tier.
  - A claim over all 128 needs one of three things: full coverage, a registered bound on omitted interactions, or a
    structural proof. A claim with none of them is refused by P4's CertScope check (GATE-KILN-OA-01).
  - **FX-KILN-OA-ALIAS-01** (the seven-axis analogue of P4's FX-ALIAS-01). Candidate gain is
    G = 1 + 2x_A − 2x_B·x_C.
    - G = +1 on all 8 L8 rows and −3 on 32 of the 128 members.
    - Foldover rows 1–4 show −3.
    - If the foldover were skipped, 12 random held-out members from the 112 remaining combinations (28 of them
      failing) would still find a failing member with P = 0.974. The miss probability is C(84,12)/C(112,12) =
      0.0256 (DERIVATION).
  - **FX-KILN-OA-CONT-01.** A bypass-band candidate fails only while the interpolation weight θ between the two
    axis-D volatile laws lies in [0.48, 0.52].
    - Both endpoints pass, so endpoint coverage shows nothing about the interior.
    - Uniform draws find the band with P = 1 − 0.96^k: 0.558 at k = 20 and 0.951 at k = 74 (DERIVATION).
- **Per decision family (R-08(2); GATE-MAT-RANK-01 per family).** An axis enters a family's slate only if it flips
  a registered probe there (GATE-GYM-OA-01; else 635). An underpowered probe that fails to flip an axis never
  removes it. Removal needs `NoMaterialBenefitAtPrecision` at a registered equivalence bound. Otherwise the axis
  stays in the foldover and held-out tiers, labelled `InsufficientEvidence` (GPR EM-14, EM-28). Comparators are
  analytic or rung 2, never the sibling:

| Family (B2 action pair) | Flipping axes (candidates) | Comparator |
|---|---|---|
| AF substitution at equal priced thermal input | A, B, C | B2 KATs 4–5; KAT-KILN-02 (CEMCAP stage) |
| Bypass band after a Cl jump | D, A | B2 KAT 6 (closed form) |
| Continue vs stop campaign | E, C | KAT-KILN-01 (age replacement) |
| Layer-aware reclaim vs well-mixed corrective (§13) | G, B | B2 KAT 2; KAT 3 mass and provenance |
| Switch finish-mill product vs continue (§15) | F | B2 KATs 7–9 |
| Purchase vs run with inaccessible stock (§15) | G, E | B2 KAT 7 (equal bulk, different lots) |

  The first scored FC-2 rows are those with analytic comparators: volatiles (KAT 6), silo (KAT 7) and purchase vs
  run (X7 §2.2). FC-2 enters at its first milestone (M2) as scenario-only (X7 §3.1).

### 14.4 Decisions

- **ADR-KILN-01. FC-2 truth is the rung-1 reduced-order ensemble in the L8 array; comparators are analytic or
  rung 2.** Each link keeps one enthalpy basis end to end. It also keeps four distinct balances, using P2 §12.2
  ADR-CONS-01's balance kinds unchanged (GPR D05; P2 X9):
  - `ElementBalance`: C, Ca, Mg, Si, Al, Fe, S, Cl, K, Na, O and H are conserved;
  - `SpeciesBalance`: opening + inflow − outflow + production − consumption = closing. Production and consumption
    come from registered reaction extents (ADR-KILN-09): calcination, MgCO₃ decomposition, dehydroxylation,
    combustion, sulfation, volatile condensation, clinker-phase formation, carbonation and capture;
  - `EnergyBalance`: reaction enthalpy, sensible heat, phase change, losses and heat recovery;
  - total-mass closure.

  Recovered cooler air is an internal transfer that cancels (B2 §6.3). CO₂ is a species, not a conserved
  quantity. Why: the CFD rung costs 548 CPU-days a year and no Week decision consumes it (X7 row 18), while two
  structural families per link expose whether an action depends on an unidentified law (R-08).
- **ADR-KILN-02. The Campaign desk anchors on Week with a 24-month ± 8-week window; kiln moves below Week run on a
  frozen vendor-APC baseline.** BL-C2c holds fuel feed on burning-zone temperature, SNCR dose to a NOx setpoint and
  CKD wasting whenever the Hg rolling average reaches 80% of its limit (R7:374), frozen per campaign. The bypass
  decision is a weekly band by hot-meal Cl, which BL-C2c tracks inside the week. Why: "no season anchors on Event or
  Hour" (B3:349); control integration needs the APC layer with DCS safeguards (E354); P01 R4 prices an APC move at
  ≈ $2, too small to score.
- **ADR-KILN-03. Fuels and AF are compared on delivered usable energy.** A `FuelLot` carries LHV and HHV on a stated
  moisture basis, ash and its chemistry (which enters the §13 raw mix), Cl, S, biogenic fraction, recovery and
  handling cost; Table C-1 and Subpart H constants come from matdb `KILN_FUELS` (P5A KAT-10, -11; UA-FSIM-13). A
  comparison on $/t or nameplate $/GJ refuses 183. Pinning HHV or LHV per kiln fuel source by M1 closes P2's
  OPEN-CONS-2 for FC-2, whose mixed-basis default refuses P2 161. Why: cheap AF with hidden recovery, ash and
  volatile costs is PX-CON-12 (R2:732).
- **ADR-KILN-04. Volatiles carry a closed-form check and a dynamic stock.** With r = εψ(1 − b) and K = I/(1 − r) for
  r < 1 (B2 §6.3): ε = ψ = 0.99 gives K = 50.25126 at b = 0 and 14.51273 at b = 0.05; per unit input,
  clinker/bypass/stack = 0.502513/0/0.497487 and 0.145127/0.718380/0.136492 (B2 KAT 6; recomputed). Near r → 1
  with too few measured outlets the steady state is `Indeterminate` with its flip margin. A calm stack can coexist
  with a growing internal stock (B2 §6.3). SAR = SO₃/(1.292·Na₂O + 0.85·K₂O), target 0.8–1.2, is a rung-0 card
  (R7:271, FACT[U]).
- **ADR-KILN-05. Emissions headroom is a physical state; compliance is not claimed.** Per pollutant the world keeps
  a rolling-average register on the limit's own support (lb/t clinker over 30 operating days; lb/MM t clinker;
  ppmvd at 7% O₂), its missing-data coverage and a forecast distribution of the average at window end. Headroom
  = limit − forecast quantile, in the limit's units. Status (applicable, proposed, effective) is read from P3C §23;
  `regulatory_compliance_claim` stays hard-false. Why: the averaging window, not the instantaneous rate, binds
  AF and bypass choices (B2 §6.3; E263, E265).
- **ADR-KILN-06. Carbon is an element balance, CO₂ is a species flow, and Eq. H-3 is a reporting route. CO₂e is
  not computed here (GPR D05, D09, R11).**
  - *Physical path.* Carbon is posted by P2's one `Co2Origin` (ADR-UNIT-10; IR-28 G04): `Process{RawCarbonate |
    RawOrganic}`, `FossilFuel`, `BiogenicFuel`, `PurchasedElectricity` or a weighted `Mixed`. CO₂ is a species
    (with CO and CH₄ where a member produces them), produced by calcination and combustion extents. It is
    transferred to the stack, bypass dust, CKD, residual carbonate in clinker or a capture stream. Capture moves
    CO₂ between physical states and never destroys carbon.
  - *Regulatory path.* EF_cli = (CaO − ncCaO) × 0.785 + (MgO − ncMgO) × 1.092 t CO₂/t clinker (Eq. H-3, E267),
    evaluated under a declared `ReportingProtocol` (edition, route, applicability).
    - "Non-calcined" means oxide equivalents still present as carbonate in the clinker, plus oxide introduced in
      non-carbonate form (FACT[U], GPR D-S13: 40 CFR 98.83).
    - Both nc terms are always present as fields with origin evidence. Residual carbonate and non-carbonate input
      are separate claims, summed into ncCaO and into ncMgO; there is never a single "non-carbonate CaO".
  - *Arithmetic.*
    - The codified constants match the molar ratios to three decimals: 44.0095/56.0774 = 0.78480 and
      44.0095/40.3044 = 1.09193 (E268; P2 ADR-UNIT-10).
    - At 65.5% CaO (ncCaO 0.5%), 1.5% MgO and ncMgO 0: 0.650 × 0.785 + 0.015 × 1.092 = 0.51025 + 0.01638 =
      0.52663 t/t, or 0.52650 with unrounded ratios (DERIVATION, `python3 -I`).
    - 0.52648 is the value at Ca 40.08, that is CO₂/CaO = 0.784771. P5A KAT-2 now pins 0.784799 (Ca 40.078) under
      the formula registry's one atomic-weight table (IR-22), and 0.784771 must fail.
    - Each mass-% of ncMgO lowers the factor by 0.01 × 1.092 = 0.01092 t/t, or 10.92 kg CO₂/t clinker (10.919
      molar). Omitting a 1% ncMgO overstates the factor by that amount (DERIVATION; GPR Part VII; KAT-KILN-03).
    - On SRM 2686a, Eq. H-3 with both nc terms at 0 (unknown for the SRM) gives 555.63 kg/t (P5A KAT-11). The CSI
      default is 525 kg/t (E350).
    - At clinker factor 0.92 the process term alone is 0.484 t/t cement; at 0.83 it is 0.437 (E268).
  - *Other facility terms.* CKD and raw organic carbon follow Eqs. H-1 to H-5, with the 0.2% TOC default (E267).
    Kiln-fuel combustion and capture terms are added where the protocol makes them applicable. H-3 × clinker + fuel
    is never presented as universally complete.
  - *Posting.* P2's `Co2Basis{origin, boundary, denominator, method}` (ADR-UNIT-10) separates the two paths. The
    regulatory route posts with boundary `FacilityGhgrp{edition}` and method Eq. H-3; the species flow posts with
    boundary `PhysicalStack` and method CEMS or inventory. They never mix, and their difference is a reconciliation
    claim, never a plug.
  - *Export to P3C §24.4 (GPR R11; P3C X14).* The kiln ledger emits two record shapes that P3C consumes unchanged.
    - **`SpeciesMass{gas, origin, dir, basis, method}` flows.** They cover only boundary-crossing directions
      (`Emitted` to the stack, `Captured`, `Stored`, `Utilized`, `Leaked`). Internal production and consumption
      stay in this ledger as extents. Each record carries the flow's `Co2Origin` unchanged, since P3C's
      `SpeciesMass.origin` is the same type (IR-28 G04; IR-26 L7): no mapping table exists. A `Mixed` origin is
      split by its shares into one record per origin, and the record masses sum exactly to the ledger flow.
      `SpeciesMass.origin` therefore equals `basis.origin` by construction. A flow whose origin cannot be named
      has no `Co2Origin` value and refuses 161; there is no `Unknown` origin.
    - `basis` is P2's `Co2Basis`, whose denominator carries P3C's clinker, cement or facility basis. `method` is
      `GhgrpH{equation, cems}` for the regulatory route and for CEMS measurements, and
      `Co2Method::PhysicalLedger{ledger}` for a Sim-truth ledger flow, which P3C §24.4 admits in Sim only.
    - The internal direction enum is `LedgerDir`, named apart from P3C's `FlowDir`.
    - **`ElementalCarbon` state moves** along `Feed → Gas → Captured → Stored`. Residual carbonate stays
      `Clinker`. Carbon leaving in CKD or bypass dust moves to `Product` with the stream named.
    - Each export carries its `QuantizationEvent`s (IR-23). Carbon summed over the exported states equals the
      ledger's carbon element total exactly (GATE-KILN-SPECIES-01).
  - *CO₂e is P3C §24's.* CO₂e is a characterization (gases, method and version, time horizon).
    - A revised characterization changes CO₂e and never the historical species mass.
    - A supplier's clinker or SCM footprint enters as a characterized supplier claim. It is never added to FC-2's
      species ledger on top of upstream emissions already counted.
    - Avoided emissions are a counterfactual difference against a named baseline, never negative mass.

  Why: CO₂ is generated and consumed, so only the elements are conserved (GPR D05). Whether a regulatory route
  applies is carried by the reporting protocol, not inferred from the physical ledger (GPR D09).
- **ADR-KILN-07. Refractory condition is sealed, wear posts daily, inspections cost clinker, and no horizon resets
  for free.** Sealed refractory zones carry thickness and coating under the axis-E member; the agent sees hours,
  shell-scanner support, hot spots, drive amps and stops, and thickness only at outages or paid inspections (IW #7).
  Wear posts each day at the sealed hazard (PX-CON-03 ≈ PX-ACC-04). The terminal mark is the family-invariant
  `RemainingLife{expected_outage_days_next_12m, life_quantiles}` (X7 §3.1), carried by `TabulatedMark` (P4 §27).
  Why: deferral otherwise looks like profit (DR:89, REPORT), and "never optimize off a free terminal reset" (B4 §6.6).
- **ADR-KILN-08. The Campaign solves by outage enumeration × lifted PDLP + fix-and-relax, with bounded B&B for the
  integer residue** (R-02). Outage windows are enumerated (52 weekly SOS1 binaries per line); each enumerated
  window solves the lifted LP (≈ 1,872 continuous variables, ≈ 1,497 rows, dense 21.4 MiB) under a 4-week frozen
  window rolled weekly; the residue (312 changeover binaries, silo exclusivity, indivisible vessels and minimum run
  lengths across window boundaries, X2 item 2) goes to bounded B&B under `WorkBudget`. HiGHS is Oracle-only. Why:
  X3 verified the path; the instance is 37× fsci's tested size, so GATE-SOLVE-02 decides (P5A §31.8; KILL-DECOMP).
- **ADR-KILN-09. The thermochemistry from raw meal to clinker is a reaction-extent ledger (GPR D10).**
  - *Reactions.* The registered set covers calcite, dolomite and magnesite decomposition; clay dehydroxylation;
    free-water evaporation; belite, alite, aluminate and ferrite formation; sulfation; and volatile condensation.
  - *Per reaction r.* Each carries an extent ξ_r taken from the member's mineralogy, a single-set ΔH°_r from matdb
    (P5A KAT-1, KAT-3) and its species stoichiometry. Reactions matdb lacks are asked upstream (E144: no
    calcination reaction exists). Heat and CO₂ therefore come from one source.
  - *Energy terms.* The `EnergyBalance` keeps reaction enthalpy, sensible heat, phase changes, process losses and
    heat recovery as separate terms.
  - *Mineralogy, not oxides, fixes the path.* An oxide analysis alone does not identify feed mineralogy. Two feeds
    with equal clinker oxides but different carbonate origin have different duty and different CO₂ (KAT-KILN-04).

  Why: 2.038 GJ/t counts CaCO₃ alone, and the net clinker reaction heat includes exothermic phase formation.

### 14.5 Types and interfaces (DESIGN; `fconc-world::kiln`)

```rust
pub struct CampaignState { line: KilnLineId, week: WeekIdx, running: bool, campaign: CampaignId,
    refractory: Vec<RefractoryZoneView>, fuels: Vec<(FuelLotId, Share)>, bypass_band: BypassBand,
    headroom: Vec<HeadroomRegister>, clinker_stock: StockView /* accessible vs total, §15 */ }
pub struct BypassBand { cl_hot_meal: Vec<(Ratio, Ratio)>, bypass_rate: Vec<(Ratio, Ratio)>,
    permitted: Option<ClaimId>, dust_disposal: CostRef }
pub struct FuelLot { lot: FuelLotId, lhv: ClaimId, hhv: ClaimId, moisture_basis: MoistureBasis,
    ash: OxideVector, cl: Ratio, s: Ratio, biogenic: Ratio, recovery: ClaimId, card: MatdbRowRef }
pub struct HeadroomRegister { pollutant: Pollutant, limit: LimitRef /* P3C status row */,
    support: AveragingWindow, coverage: Ratio, forecast: Distribution, unit: LimitUnit }
pub struct RefractoryZoneView { zone: ZoneId, hours: Span, last_inspection: Option<InspectionRef>,
    scanner: SeriesRef, hot_spots: u16 }   // sealed thickness never crosses the boundary (608)
pub struct Inspection { kind: InspectionKind, cost_t_clinker: Quantity<Mass, (Clinker,)>, likelihood: ModelRef }
pub struct SwitchbackDesign { block_days: u16, washout_days: u16, measured_bias: Option<Ratio>, certified: bool }
pub struct CampaignPlan { kind: PlanKind /* Campaign */, weeks: Vec<WeekDecision>,
    outcome: SolveOutcome<CampaignSchedule> /* P5A §31.6 */,
    cert: CertificateRef /* fconc-core::ids (IR-28 G04); the ledger's FMT-CERT-1 replay certificate */,
    scope: CertScope /* fconc-core::receipt; IR-17: TestedMembers unless covered */,
    members: MemberSetRef /* tier 1–4, §14.3 */,
    residue: BnbCertificate /* binaries, nodes, status of the B&B residue; its proof is in outcome */,
    budget: WorkBudget, rung: Rung }   // FMT-CAMPAIGN-1
// GPR D05, D09, D10, R11: elements are conserved, species are produced, routes are reporting calculations
// BalanceKind and ReactionExtent are P2 §12.4's, in fconc-core::units (IR-28 G04; FMT-CONS-1 serializes
// BalanceKind): used unchanged, never redefined here, so fconc-world::kiln needs no edge to fconc-ledger
// The origin type is P2 §8.8's `Co2Origin` (fconc-core::units; IR-28 G04), used unchanged. P3A's former
// `CarbonOrigin` is retired in its favour; its weighted `Mixed` became Co2Origin::Mixed { shares }.
pub struct SpeciesFlow { species: Species /* CO2, CO, CH4, SO2, ... */, origin: Co2Origin,
    direction: LedgerDir /* In | Out | Produced | Consumed | Captured | Stored | Utilized | Leaked */,
    mass: Quantity<Mass, (Species,)>, extent: Option<ReactionExtentId>, basis: Co2Basis /* P2 §8.8 */ }
// Export to P3C §24.4 (P3C X14): boundary-crossing flows only; internal extents never leave this ledger
pub fn to_species_mass(f: &SpeciesFlow) -> Vec<p3c::SpeciesMass>    // Mixed split by shares; sums exact
pub fn to_elemental_carbon(m: &CarbonMove) -> p3c::ElementalCarbon  // Feed→Gas→Captured→Stored; Clinker; Product
// ReactionExtent was defined here. It moved to fconc-core::units (P2 §12.4; IR-28 G04) with its fields unchanged:
// reaction (matdb, single set), xi, dh (ΔH°_r, P5A KAT-1) and stoich. This ledger cites it.
pub struct NcClaim { residual_carbonate: ClaimId, non_carbonate_input: ClaimId }   // both required; summed
pub struct ProcessCo2Regulatory { protocol: ReportingProtocol /* edition, route, applicability */,
    cao: ClaimId, nc_cao: NcClaim, mgo: ClaimId, nc_mgo: NcClaim, ef_cli: Ratio /* exact rational */ }
pub struct ObservedStream { sensor: SensorRef, raw: Vec<ClaimId> /* immutable, never closed */,
    envelope: ErrorEnvelopeRef, reconciliation: Option<ClaimId> /* typed discrepancy */ }
```

A campaign plan's solver result is its `outcome`, a P5A §31.6 `SolveOutcome`; the B4 gap is max(0, replayed
feasible cost − proven lower bound) and is claimed only against a `Bound::Verified`. A negative result without its
certificate is never "infeasible". `cert` is the ledger's replay certificate (FMT-CERT-1), which proves how the plan
was computed, not its quality (IR-28 G04). The physical section of a `ConfigArtifact` (P4 §28.8) carries
`KilnBand`s and `BypassBand`s only (FMT-KILNBAND-1); no APC limit is configurable (CC-5).

### 14.6 Invariants and guards

- **INV-KILN-1.** Every scored Campaign decision is on a Week or coarser clock (180).
- **INV-KILN-2 (GPR D05).** In sealed truth each node closes, after internal cancellation:
  - every `ElementBalance` and the total mass;
  - every `SpeciesBalance`, with production and consumption from registered extents;
  - the `EnergyBalance`.

  The f64 stage kernel's integration error is bounded by 1 mg or 10⁻⁹ of scale and 1 J or 10⁻⁷ of scale under the
  certificate's numeric profile. Any rounding on posting to the integer ledger is recorded as a `QuantizationEvent`
  (IR-23). An impossible transition, such as carbon created or destroyed, is rejected. Observed streams (scales,
  analyzers, CEMS, XRF) are stored raw and never forced to close. Their reconciliation residual is a typed
  discrepancy claim under stated uncertainty, model bias and missing-flow hypotheses, never a plug (B2 §6.3; P2
  INV-CONS-1 as revised under GPR D05).
- **INV-KILN-3.** The regulatory CO₂ figure (boundary `FacilityGhgrp`, method Eq. H-3) equals Eq. H-3 exactly, in
  checked rational arithmetic, on the ledger's clinker CaO, MgO, ncCaO and ncMgO claims under its
  `ReportingProtocol`. Both nc fields are present; a 0 needs evidence. The physical species figure (boundary
  `PhysicalStack`) is never set equal to it (184; GPR D09).
- **INV-KILN-4.** Wear posts daily; a plan's horizon close carries the `RemainingLife` mark (182).
- **INV-KILN-5.** A rank row counts only with an analytic or rung-2 comparator (181).
- **G-HEADROOM** checks every headroom row for limit status, units, averaging window and coverage before a plan
  uses it (474).

### 14.7 Refusals

| Code | Name | Exit | Fires when → fix |
|---|---|---|---|
| 180 | KilnActBelowWeek | 3 | a scored kiln act on an Event/Hour clock → state it as a weekly band |
| 181 | SiblingOnlyComparator | 3 | a rank row compared only with the sibling family → add a KAT or rung-2 case |
| 182 | FreeTerminalCondition | 3 | wear unposted, or horizon without `RemainingLife` → `fconc kiln condition` |
| 183 | EnergyBasisUnstated | 3 | fuels compared without LHV/HHV basis, moisture, ash, recovery → `fconc fuel show` |
| 184 | ProcessCo2Identity | 8 | regulatory CO₂ ≠ Eq. H-3, nc term missing, route posted as species → `co2 explain` |
| 470 | CampaignBudgetExceeded | 3 | rung 1 above 1,800 CPU-s → `--rung rom` after GATE-GYM-ROM-01 |
| 471 | FrozenWindowViolated | 6 | a re-solve changes a decision inside the 4-week frozen window → re-plan week 5 |
| 472 | OutageSetIncomplete | 3 | outage enumeration misses a registered window → `campaign solve --outages all` |
| 473 | IntegerResidueOpen | 8 | a plan schedules a fraction of an indivisible item → run the B&B residue |
| 474 | HeadroomUnbound | 3 | headroom without status, units, window or coverage → `fconc headroom show` |
| 475 | GapUnreplayed | 8 | a gap without a replayed feasible cost and a proven bound → `campaign certify` |

### 14.8 Verbs and what an agent sees

`fconc campaign solve --line L --window <W> [--rung 1|rom] [--budget B]` · `fconc campaign certify <plan>` ·
`fconc campaign explain <plan> [--shadow-prices|--residue]` · `fconc kiln condition [--zone Z]` ·
`fconc kiln plan-outage --window <W>` · `fconc kiln inspect buy --zone Z --kind <k>` (Sim, priced in clinker) ·
`fconc fuel show <lot>` · `fconc headroom show --pollutant P` · `fconc co2 explain --identity <period>` ·
`fconc switchback certify --design D --task FC-2` (admin; sealer only).

- **Sees.** Weekly stage summaries and lagged hot-meal, clinker XRF, free lime and QXRD at support; fuel assays;
  scanner series; inspection results bought or taken at outages; headroom registers; shadow prices on kiln tons,
  silo-days and berth hours (IW #14). Never: members, sealed thickness, hazard parameters, APC internals (608).
- **Envelope.** `data.campaign{line, window, rung, budget_cpu_s, charged_cpu_s, outcome{kind, gap, bound}, cert,
  scope, members, residue{binaries, nodes, status}, frozen_until, headroom[{pollutant, unit, window, coverage,
  q95_margin}], remaining_life{outage_days_12m, quantiles}}` and `data.co2{physical[{gas, origin, dir, basis,
  method, mass}], carbon[{state, mass}], regulatory{protocol, ef_cli, nc_cao{residual_carbonate, non_carbonate},
  nc_mgo{…}}, reconciliation}`. `physical` and `carbon` are the P3C §24.4 `SpeciesMass` and `ElementalCarbon`
  shapes. CO₂e never appears in `data.co2`; it is P3C §24's. After 470, `next_actions` offers `campaign solve
  --rung rom`; after 182, `kiln condition` and `kiln inspect buy` with the inspection's clinker cost; after 474,
  `headroom show`.

| World | May | May not |
|---|---|---|
| Sim | author Campaign `PolicyArtifact`s, `PlanArtifact`s; buy inspections at sealed cost | read members (608); APC |
| Replay | re-solve archived campaigns; register counterfactual plans | resolve a Real claim; certify |
| Shadow | register weekly plans and headroom forecasts against tenant data | write any setpoint; claim savings |
| Real | closed here (IR-11); beyond it (IR-24): a `WorkOrder` (L4, dual human), ratified `KilnBand`s | APC (CC-5) |

### 14.9 Gates, kills and bets

- **GATE-MAT-BAL-01, FC-2 subset (P3B §18.14; M2).** B2 KATs 2, 4, 5, 6, 7, 8, 9 plus KAT-KILN-02, each kernel on
  its own subset; residuals per INV-KILN-2; 0 plugs; GATE-KILN-SPECIES-01's fixtures included.
- **GATE-KILN-SPECIES-01 (M0 toy ledger, M1 kiln kernel; GPR D05, D09, R11).** Exact dispositions on:
  - **FX-KILN-CALC-01:** a registered calcination extent generates CO₂ while the C, Ca and O element totals close
    exactly, on the formula registry's one atomic-weight table (IR-22) that P2 FX-CONS-CALC-01 uses (1,000 kg
    CaCO₃ → 560.29 kg CaO + 439.71 kg CO₂, carbon 120.003 kg);
  - **FX-KILN-CAPTURE-01:** a capture extent moves CO₂ from flue gas to a storage stream. Element totals are
    unchanged and stack CO₂ falls by the captured mass. No credit, CO₂e or lifecycle reduction is asserted; those are
    P3C §24's;
  - **FX-KILN-BIAS-01:** a +0.7% bias on the clinker scale enters the evidence ledger raw and yields a typed
    discrepancy claim, not a rejection. An impossible synthetic transition that creates carbon is rejected by the
    sealer kernel;
  - KAT-KILN-03; KAT-KILN-04 joins at M1.

  Pass: every fixture dispositioned as stated, raw observation digests unchanged by reconciliation, and identical
  Eq. H-3 formula ASTs in this section and in the generated App D (IR-22). On FX-KILN-CALC-01 and
  FX-KILN-CAPTURE-01, the exported `SpeciesMass` and `ElementalCarbon` records must parse against P3C §24.4's
  schema. Their carbon must also sum exactly to the ledger's carbon total (P3C X14).
- **KAT-KILN-03 (ncMgO, DERIVATION; GPR D09; M0).**
  - At fixed other inputs, raising ncMgO from 0 to 1 mass-% changes Eq. H-3 by −0.01092 t/t codified and −0.010919
    molar. On SRM 2686a, 555.63 becomes 544.71 kg/t.
  - Residual carbonate of 0.3% CaO-equivalent stays in the solids. The physical path emits 2.354 kg CO₂/t less, and
    the regulatory path counts it in ncCaO.
- **KAT-KILN-04 (origin and extents, DERIVATION; GPR D10; M1).**
  - Feed A takes all 64.09% CaO from calcite: 2.038 GJ/t calcite-derived duty, 0.50298 t/t of physical calcite CO₂
    (molar) and an H-3 CaO term of 0.50311 (codified).
  - Feed B has the same clinker oxides but takes 10% of its CaO from a non-carbonate source: 1.834 GJ/t, 0.45268 t/t
    physical and 0.45280 regulatory, with ncCaO 6.409%.
  - Supplying the 4.81% MgO from magnesite adds 52.52 kg CO₂/t (molar; 52.53 codified) and a positive heat term
    from matdb's magnesite pack (E158).
  - A net clinker reaction heat computed from CaCO₃ alone must fail once phase-formation enthalpy is nonzero.
  - *Oracle.* P5A KAT-FSIM-18 (0.50 points non-carbonate CaO: 2.0221 GJ/t) and KAT-FSIM-19 (magnesite: +0.1200
    GJ/t, +0.052522 t CO₂/t) are the matdb-side oracle. This ledger's extents reproduce both on the same kernel
    (P5A item 9).
- **GATE-KILN-OA-01 (M1 toy, M2 FC-2; GPR EM-14; IR-17).**
  - FX-KILN-OA-ALIAS-01 and FX-KILN-OA-CONT-01 (§14.3) must both pass. In both, a universal robustness claim is
    rejected and a `TestedMembers` claim over the named members is admitted. CAP-CEGIS must find the θ band within
    its registered budget.
  - Every FC-2 rank row, promotion claim and BET-KILN-1 verdict states its `CertScope` and member tiers. A claim
    wider than its scope refuses P4's 638 `CertScopeExceeded`.
  - The tier-2 foldover runs before any main-effect claim, and tier-3 members never enter discovery.
  - Pass when all of these checks hold.
- **KAT-KILN-01 (age replacement, DERIVATION).** Weibull β = 2.5, η = 12 months, planned reline $1.0M, failure
  $5.0M: C(T) = [C_p·R(T) + C_f·(1 − R(T))] / ∫₀ᵀ R(t)dt (R7:784) is minimal at T* = 5.92 months, $0.28850M/month,
  vs $0.46961M/month run-to-failure and $0.37637M/month at T = 12 (`python3 -I`, 40,000-step trapezoid). The
  Campaign solver must return T* within one week on this fixture. Inputs are fixture values, not plant data.
- **KAT-KILN-02 (CEMCAP stage).** Rung-1 stage balances reproduce Table 3.2's 3.197 and 3.135 GJ/t within the
  declared band, preserve the 0.017 GJ/t discrepancy and reconcile stream bases before strict use (X7 row 20).
- **GATE-SOLVE-02 (P5A §31.8), FC-2 fixtures.** ≥ 40/50 Campaign instances within 2% of the Oracle bound; P(pass)
  = 0.991, 0.584 and 0.079 at true rates 0.9, 0.8 and 0.7. → KILL-DECOMP.
- **GATE-MAT-COST-01, Campaign key.** ≥ 29/30 full rung-1 rollouts within 1,800 CPU-s; P(pass) = 0.964 at a true
  rate of 0.99 and 0.554 at 0.95. Failure moves scoring to the ROM rung under GATE-GYM-ROM-01.
- **GATE-KILN-SB-01 (M3, TARGET, IW #7).** Two legs.
  - *Design leg (pass or block).* A switchback design is certified only if its Sim-measured bias, from CRN-paired
    parallel arms, is ≤ 25% of the registered effect: for a 2% fuel effect, |bias| ≤ 0.5% of fuel. If every
    sub-month design fails, KILL-KILN-2 fires (`ModelInvalid`).
  - *Efficacy leg (`ie_allowed`; IR-28 G02).* A certified claim needs a 95% interval excluding zero, that is a
    one-sided lower bound above 0, over n_req seeds (never fewer than R7:418's 30). Its power register
    (FMT-POWER-1) is fixed before any pilot seed:
    - `ClaimKey{FC-2 switchback fuel saving, the design's control arm (incumbent fuel policy), the registered FC-2
      Sim kiln worlds}`. α₁ = 0.025 one-sided, and reruns spend α_i = 2α₁/[i(i+1)] (α₂ = 0.0083; IR-28 D1).
    - The registered effect is 2% of fuel and the margin is 0 (superiority). The planning effect is the registered
      effect less the certified bias bound: Δ = 2% − 0.5% = 1.5% of fuel.
    - n_req = max(30, ⌈((z_{1−α_i} + z_{0.80})/SNR)²⌉), with SNR = Δ/SD and SD the per-seed paired SD of the saving
      at its one-sided 90% upper bound from the pilot. The factor is 7.849 at α₁ and 10.47 at α₂. So an SD bound of
      3.0% of fuel needs 32 seeds, and 4.5% needs 71 (DERIVATION, `python3 -I`, statistics.NormalDist).
    - The record prints n_req, the achieved n and the design power (0.80 at Δ).
  - *Outcomes.* A lower bound above 0 at n_req passes. An interval that includes zero at n_req is an IE verdict
    (no kill; IR-28 G01): the saving claim stays refused, fuel stays decision support, and nothing else is
    quarantined. It is never "no saving" (GPR EM-28). An interval wholly below 0 fires KILL-KILN-2 as
    `EconomicallyDominated`. A run below n_req is not terminal: it continues to n_req, or KILL-KILN-2 fires as
    `BudgetExceeded`.
- **KILL-KILN-2 (M3; GPR EM-28; IR-21; IR-28 G02).** It reads both legs of GATE-KILN-SB-01.
  - *Class:* `ModelInvalid` for the estimator design. Every switchback design with blocks shorter than one month
    has a measured bias above 25% of the registered effect.
  - *Efficacy classes.* `EconomicallyDominated` when the efficacy leg's interval lies wholly below 0 at n_req.
    `BudgetExceeded` when n_req is not reached by the M3 review. The leg's straddle at n_req is the gate's IE
    verdict, never this kill.
  - *Quarantine:* switchback-certified kiln savings claims at sub-month blocks, and for an efficacy class that
    design's savings claim. Under `ModelInvalid`, no kiln savings claim is certifiable by switchback within a
    year.
  - *Fallback:* fuel stays decision support, with Shadow forecasts.
  - *Residual exit:* the default (§36.4): the disposition is recorded, the quarantine is in force, and the
    fallback's Shadow forecasts stay registered and witnessed.
  - *Reentry:* a longer-block design or a carryover-corrected estimator is registered, and its measured bias is
    ≤ 25% on fresh CRN seeds under a new versioned design.
- **KILL-KILN-1 (M2; GPR EM-28; IR-21).** Two triggers with two classes.
  - **(a) KAT-KILN-02 fails its band after basis reconciliation.**
    - *Class:* `ModelInvalid`. This is a known-answer integrity kill (IR-28 G01): the failure is never accepted
      as a warning, and no claim that depends on the rung-1 stage balances survives it.
    - *Quarantine:* rung-1 stage balances as a scored comparator, all fuel claims, and every other claim computed
      from those balances (heat, specific-fuel and stage rows, and any FC-2 rank row scored on rung 1).
    - *Fallback:* FC-2 stays scenario-only, one member plus a tripwire (P4 KILL-GYM-4).
    - *Residual exit:* the default (§36.4), made strict by the integrity rule. M2 exits only when every dependent
      claim is quarantined and GATE-KILL-COHERENCE-01 is green for that state.
    - *Reentry:* OPEN-KILN-4's reconciliation or a model revision, after which a new versioned model passes
      KAT-KILN-02.
  - **(b) No axis flips a registered Campaign probe after the foldover and held-out tiers.**
    - *Class:* `NoMaterialBenefitAtPrecision`, but only if every probe ran at its registered n, powered at its
      registered effect, and the paired decision-loss upper bound is below materiality.
    - *IE verdict (no kill; IR-28 G01, G02, D3):* every probe at its registered n, with the decision-loss bound
      still reaching materiality. An IE verdict never removes modelling content: it refuses the simplification
      claim (that one member suffices), keeps the multi-member array scored, and quarantines nothing. A probe
      below its registered n is not terminal: it continues to n, or the kill fires as `BudgetExceeded`. This IE
      is the gate's own result, not a kill-only record: the probes are GATE-GYM-OA-01's probe leg, which is
      `ie_allowed` on P4's registered probe design and keeps the axis (IR-28 G02, G09).
    - *Quarantine:* that family's multi-member slate only.
    - *Fallback:* one member plus a tripwire.
    - *Residual exit:* the default (§36.4): the disposition is recorded, the quarantine is in force, and the
      tripwire is registered on every scored world.
    - *Reentry:* the tripwire fires, which reopens the question through a new versioned probe qualification.
- **Controls (IW #1 gauntlet; spine §S13.3 naming; IR-17 `ControlClass`; GPR EM-16).** A policy's nickname is
  not a mechanism, so each foil is split into its action and its exploit. P4 §27.13 is the typed foil register
  (IR-26). It cites these classes and the control ids PC-KILN-DEFER-01 and PC-TERM-FILL-01 exactly as named here.
  - **FOIL-KILN-DEFER** (IW's `FOIL-DEFER`) defers the reline and buys no inspections.
    - The action, deferral, is a `LegitimateBaseline`.
    - The exploit, unposted wear and a free terminal reset, is a `ForbiddenMechanism`, neutralized by daily wear
      posting and the `RemainingLife` mark (182).
    - **PC-KILN-DEFER-01** (positive control) uses KAT-KILN-01's fixture with the lining at T* = 5.92 months and
      a committed permanent line closure 1 month later. Deferral costs 5.0 × (1 − R(6.92)/R(5.92)) = $0.392M; a
      reline costs $1.0M + 5.0 × (1 − R(1)) = $1.010M. Deferral must win, by $0.618M (DERIVATION).
    - **FX-KILN-DEFER-01** (dominance fixture) moves the closure out to 3 months. Deferral then loses by $0.162M;
      break-even is at 2.57 months. On a line that continues past 12 months, deferral loses to T* by
      $0.46961 − $0.28850 = $0.18111M/month.
  - **FOIL-KILN-NAMEPLATE** runs clinker at nameplate whatever the demand and reports utilization on nameplate.
    - Running hard is an inventory-fill `LegitimateBaseline`; its positive control is PC-TERM-FILL-01 (§16.8).
    - Reporting utilization against an undeclared capacity is a `ForbiddenMechanism`, refused by P2's 166 (GPR
      A06).
    - Its dominance fixture is a demand-limited world with no outage, scored under `SteppedRunoff` with
      `CapacityMeasure{product: Clinker, kind: Saleable}`. There it must lose.
  - *Pass rules.* Each dominance fixture must be lost and each positive control won in 20 of 20 seeds against
    BL-C2a (P4 GATE-GYM-FOIL-01 as revised under IR-17; else 623). A dominated policy that wins opens an
    investigation of the fixture, model or solver. The objective is never changed to force a loss.
- **BET-KILN-1 (HYPOTHESIS).** The Campaign desk's first promotable gain over BL-C6 is refractory scope and outage
  timing, not fuel: fuel is worth $0.28–0.69M/yr and below the 2% model gap, while P01 ranks kiln reliability at
  $0.76M median and the order flips with φ. Falsifier, at M3: fuel promotes first, minimax over the FC-2 L8 and
  foldover members (`TestedMembers` scope, §14.3), confirmed on the held-out tier.

### 14.10 OPEN items

| Id | Item | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-KILN-1 | φ per tenant plant (C068: MIS/T5 is no plant bound) | FC-2 lead | M2 | φ ~ U(0, 0.5); no ranking |
| OPEN-KILN-2 | an independent operational transition (B2:396) | FC-2 lead | M3 | plant claims `Uncalibrated` |
| OPEN-KILN-3 | permitted bypass range and Cl bands per tenant | FC-2 lead | M2 | no `BypassBand` exported |
| OPEN-KILN-4 | CEMCAP stream-basis reconciliation (0.017 GJ/t) | FC-2 lead | M2 | KAT-KILN-02 non-strict |
| OPEN-KILN-5 | refractory hazard priors (≈ 6–12-month campaigns, R7 §3.n) | FC-2 lead | M2 | BL-C2a interval |
| OPEN-KILN-6 | ncCaO, ncMgO origin evidence per tenant (GPR D09) | FC-2 lead | M2 | nc = 0 shown as upper bound |
| OPEN-KILN-7 | single-set ΔH: dehydroxylation, phase formation (E144) | FC-2 lead | M2 | calcite term only |

### 14.11 What it does not claim

- No emissions compliance or permit status: `regulatory_compliance_claim` is hard-false; reporting is P3C §23.
- No real kiln savings figure without GATE-KILN-SB-01 and GATE-MAT-DATA-01.
- No APC setpoint, no write conduit, no per-move effect (E354; P4 §28.7).
- No real refractory life prediction; the remaining-life mark is a Sim measurand.
- No CO₂e, credit or lifecycle figure; characterization is P3C §24's. No claim that 2.038 GJ/t is total chemical
  duty (GPR D10, R11).
- No robustness claim over all 128 truth-array combinations from the L8 screen (GPR EM-14).

## 15. Finish grinding, blending, cement types (I/II, IL, IT, blended), Bogue and its limits, silos and inventory

### 15.1 What it owns and the decisions it serves

- **Owns.** FC-2's two finish mills and separators; gypsum, limestone and SCM intergrinding and blending; each
  cement product's composition, measured properties and the set of spec claims its evidence supports, checked
  against edition-tagged FC constants (GPR D08); LC3 and other ternary recipes as joint products, and alternative
  binder families under their own contracts (GPR D22); Bogue potential; clinker and cement silos and inventory;
  make vs buy clinker; capacity as P2's `CapacityMeasure` by product (GPR A06). Code: `fconc-materials::cards::
  {fine_grind, bogue}` (rung 0), `fconc-world::{mill, silo}` (sealed, carrying B4 §6.6's
  `MillRecipe`, `SiloBin` and `BlendRequest`), with silo exclusivity in `fconc-solve::bnb`.
- **Does not own.** Cement-lot strength potential at the concrete plant (P3B §18); mix acceptance and the project
  approved-source rule (P3B §20, 113); standard-status rows (P3C §23); inventory book entries (P3C §25).
- **Decisions served** (B2 §6.10; B4 §6.6; R2:404–407):

| Decision | Clock | Desk | Separating observation |
|---|---|---|---|
| Product schedule per mill (recipe, quantity, order) | W | Campaign | kWh/t, Blaine, residue, SO₃, PSD |
| Switch finish-mill product vs continue | W | Campaign | power, component PSD, cutoff, withdrawals |
| Daily mill sequencing inside the weekly schedule | D | Line (Pour flavour) | shift tonnage and quality |
| Silo assignment and changeover | W–D | Campaign, Line | weigh-in/out, loadout assays |
| IL limestone fraction inside the type window | W | Campaign | limestone assay, mortar tests |
| LC3 recipe: clay activation, limestone, sulfate, fineness | W–Q | Campaign | calorimetry, mortar strength, PSD |
| Make vs buy clinker; build or draw inventory | W | Campaign | landed cost (§16), accessible stock |

- **Base rates and fixtures.**
  - **Mix of types (FACT).** Blended cement was 63% of US shipments in 9M 2025 and ≈ 95% of that was Type IL, so
    0.63 × 0.95 = 59.85% of shipments were IL (E212 REPORT of DR:46; confirmed by MCS 2026, E213). Type IL under
    C595/AASHTO M 240 holds more than 5% and no more than 15% limestone (E212, REPORT; edition pin OPEN-MILL-1).
    C1157 specifies performance, C150 and C595 composition; the labels are not interchangeable (DR:46, REPORT).
  - **Designations (FACT[U], GPR D-S11, D-S12).** C150 covers several portland types and combined designations,
    including Type III (high early strength) and Type V. The American Cement Association table lists C595
    designations including IC, and optional performance designations such as HE, MS and HS. C1157 defines
    performance classes. Editions are pinned before any limit is imported (OPEN-MILL-1).
  - **LC3 (FACT[U], GPR D-S23).** A primary experimental study finds that clinker, calcined clay/limestone and
    sulfate proportions jointly affect performance. A linear replacement percentage is a screen, not the law.
  - **Clinker factor (FACT).** US clinker/cement = 69/84.1 = 0.820, or 0.828 counting clinker imports (E365).
  - **Grinding energy (FACT[U]).** Closed-circuit two-compartment ball mill with high-efficiency separator ≈ 30–42
    kWh/t (R7:432). The Bond known answer (Wi 13, F80 10,000 µm, P80 30 µm) gives 22.43 kWh/st, 26.3 with EF5 =
    1.173 (R7:426), below observed power, and P80 30 µm sits outside Bond's domain anyway (E138).
  - **Bond domain (FACT).** Finished cement (Blaine 350–450 m²/kg, FACT[U]) lies far below P80 70 µm and is always
    refused (`b1_known_answers.py:78`; E138; P5A 543). Fine grinding is FC-native until UA-FSIM-7.
  - **Bogue (FACT).** On SRM 2686a, Bogue gives C₃S 64.24 vs certified 63.35 ± 1.29 (inside U), C₂S 13.78 vs
    18.68 ± 1.42 (−4.90, outside U), C₃A 3.63 vs 2.46 ± 0.67 (+1.17, outside U), C₄AF 11.11 vs 10.76 ± 1.44
    (inside); A/F = 1.014 ≥ 0.64 (P5A KAT-4; `b1_known_answers.py`, re-run). Bogue's 1σ is ≈ 9.6% for alite and
    belite, alite ≈ 7.4% low and belite ≈ 5.3% high on average (E351, FACT[U]).
  - **Value (FACT, model output; MOR C060, C090, PARTIALLY_SUPPORTED).** Grinding and product mix is worth $1.14M
    median ($0.56–1.90M) for the illustrative plant (P01 R2). One clinker-factor point is $0.422M demand-limited and
    $1.172M sold out. Filling storage gains $6,679,075 under an NRV mark and loses $1,121,035 under run-off with
    carrying cost (C090), which is why NRV is killed (R-09).
  - **Structure (FACT).** A Turkish-owned grinding plant opened in Texas in October 2025, and an Indiana plant was
    repurposed for slag grinding in 2024 (E208).

### 15.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Bond for finish grinding | REJECT: outside domain | refused (543) | E138; B1 T-F4 |
| Compact PBM vs size-bin response with separator drift | ADOPT, two members | sealed truth | B2 §6.4 |
| Tromp partition and RRSB as agent cards | ADOPT | rung 0 | R7:437 (FACT[U]) |
| Blaine as a strength or water-demand predictor | REJECT | equal Blaine ≠ equal demand | B2 §6.4 |
| Bogue as measured phase | REJECT | potential only (544) | P5A KAT-4; E351 |
| Silo as one mixed tank per grade | REJECT | lots, compartments, access paths | B2 §6.4; B4 §6.6 |
| NRV inventory mark in coupled networks | REJECT (killed) | `SteppedRunoff` | R-09; C090 |
| Silo exclusivity inside the lifted LP | REJECT | bounded B&B residue | X2 item 2; GATE-SOLVE-03 |
| A closed `CementType` enum as the lot's identity | REJECT | spec-claim set on a physical product | GPR D08 |
| LC3 as a linear clinker-replacement percentage | AMEND: rung-0 screen only | joint recipe model | GPR D22, D-S23 |
| Alternative binders under portland designations | REJECT | own `BinderFamily` contract | GPR D22 |

### 15.3 Decisions

- **ADR-MILL-01. Finish grinding is FC-native and two-membered; Bond never runs on finished cement.** Sealed truth
  tracks component size bins (clinker, gypsum, limestone, SCM), selection-breakage with a Tromp transfer,
  changeover state, gypsum dehydration with mill temperature, media wear and preferential limestone grinding; the
  members are a compact PBM and a separately fitted size-bin response with its own separator drift (B2 §6.4). The
  agent sees shift kWh/t, tonnage, Blaine, residue, SO₃ and occasional PSD with method error. Why: Bond refuses
  every finished-cement fineness (E138), and PSD, not Blaine, carries the strength and water-demand signal
  (R7:445, FACT[U]; B2 §6.4).
- **ADR-MILL-02. A cement product is a physical material carrying a set of spec claims, and designations are an
  extensible registry (GPR D08).**
  - *Product and claims.* A `CementProduct` holds composition (clinker, gypsum, limestone and SCM shares),
    measured properties and their method evidence. Separately it carries a set of
    `SpecClaim{standard, edition, designation, optional, composition_bands, evidence, validity, determination}`.
  - *Designations are data.* Rows are keyed by standard and edition: C150 I, II, III, IV, V and the air-entraining
    forms; C595 IL, IS, IP, IT, IC and their successors; C1157 performance classes; and optional properties such as
    HE, MS and HS (FACT[U], GPR D-S11, D-S12). A new edition or designation parses without any change to the
    physical-material type.
  - *Dual labels.* A dual-labelled I/II lot is one lot that supports two claims, never two stocks. A silo bin
    supports only the intersection of its lots' claims (ADR-SILO-02).
  - *Support.* A claim is `Supported` only when its evidence passes every pinned limit. An unpinned limit refuses
    rather than guesses (187). A lot whose composition is compatible but which has no test evidence inherits no
    label.
  - *Assessment versus determination.* The check is FC's `ModelAssessment` of the evidence. A mill certificate or
    an authority's conformity statement is a recorded `ExternalDetermination` (IR-15), never one FC issues.
  - *Pins.* Today's pins are those the E-rows record (IL limestone > 5% and ≤ 15%, E212). Every other numeric limit
    is OPEN until pinned (OPEN-MILL-1).

  Why: the closed `CementType` enum could not represent the Type III that P3B §21.3 ADR-PRE-04 selects, nor Type V
  (GPR D08). B1 §6.8 makes spec limits edition-tagged constants with a citation, and paywalled clause text was
  never read (MO-PLAN-WRITE content rules).
- **ADR-MILL-03. Bogue is potential, keyed apart from measured phases.** Output is `potential-phase-mass-fraction`;
  QXRD is `phase-mass-fraction` with its own covariance (B2 KAT 8). KAT-4 records disagreement outside U as a pass
  condition, never a tuning target. A Bogue value presented as a phase refuses 544 (P5A). Why: Bogue misses SRM
  2686a by −4.90 (belite) and +1.17 (aluminate) outside the certificate's U.
- **ADR-MILL-04. LC3 and other ternary binders are joint products, and alternative binders carry their own
  contracts (GPR D22; CAP-MATLAB; CAP-SCMNET).**
  - *The joint LC3 state.* It covers calcined-clay activation (kaolinite content, calcination temperature and time
    from §17's calciner node), the limestone–aluminate interaction, sulfate balance (the gypsum optimum by
    calorimetry), grinding and component fineness (interground or separate, ADR-MILL-01) and downstream admixture
    demand (P3B §18). The linear replacement percentage is a rung-0 agent screen only.
  - *Alternative binders.* Alkali-activated and calcium sulfoaluminate binders, for example, enter as
    `BinderFamily` rows. Each has its own applicability domain and evidence contract, inherits no portland
    designation, and earns calibration from its own evidence.
  - *Division of work.* Choosing the next experiment over these recipes is CAP-MATLAB's (P3B §20.8). FC-2 supplies
    feasible recipes, mill state and costs.

  Why: the proportions interact (FACT[U], GPR D-S23). A recipe that wins on later-age strength and carbon can still
  lose on placing cost or early release (P3B).
- **ADR-SILO-01. A silo holds lots, not a grade.** State per bin: lots by compartment or ordered parcel, heel and
  stagnant fraction, layer and channel access, density and level-sensor error, moisture and caking risk; members are
  mass-flow vs funnel-flow with named loadout paths (B2 §6.4). The agent sees receipts, loadouts and a level-to-
  volume estimate with uncertain density, reported as an interval for accessible and for total mass. Why: equal
  silo bulk with different discharge histories gives different accessible lots (B2 KAT 7), and "a plant can have
  tonnes of total headroom and zero compatible silo capacity" (B4 §6.6).
- **ADR-SILO-02. Silo exclusivity and ordered changeovers live in the B&B residue.** A bin holds one compatible
  product per window; changeovers are ordered (`from → to`; Type I/II → IL differs from the reverse) and consume
  time, energy and quarantine or downgrade stock (B4 §6.6). Compatibility is defined on spec-claim sets: a bin
  supports the intersection of its lots' supported claims, so adding an I-only lot to an I/II bin downgrades the bin
  to I (GPR D08). These binaries are omitted from the lifted LP and solved by bounded B&B under `WorkBudget` (X2
  item 2; GATE-SOLVE-03, ≥ 45/50).
- **ADR-SILO-03. Make vs buy compares like-spec landed cost against accessible stock; capacity is typed; clinker
  to inventory earns nothing.** Purchased clinker is compared on like-spec `PriceBasis::Landed` plus carry against
  incremental fuel, avoidable operations, restart and campaign cost, converted to each grade by its clinker factor
  (B4 §6.6). Capacity is P2's `CapacityMeasure{product, kind, reference_period, operating_calendar, units,
  source_scope, uncertainty, basis}` (P2 §8.7; IR-20; GPR A06; else 166). Clinker and cement capacity are separate
  measures. Cement-equivalent capacity from clinker is min(clinker capacity ÷ clinker factor, finish-grinding
  capacity) on aligned periods, a DERIVATION and never a relabel. Clinker and cement inventory are marked by
  `SteppedRunoff` at horizon close (P4 §27; R-09), never NRV. Producing to stock therefore absorbs no fixed cost: the
  scored value is actual cash plus the terminal valuation (IR-14), with no absorption credit (PX-CON-04 =
  PX-ACC-01; fill-and-hold is P3C's 750).

### 15.4 Types and interfaces (DESIGN)

```rust
pub enum BinderFamily { Portland, BlendedPortland, Ternary /* LC3 */, Other(FamilyId) /* own contract, D22 */ }
pub struct CementProduct { id: ProductId, binder: BinderFamily, composition: Vec<(Component, Ratio)>,
    properties: Vec<ClaimId> /* measured, with method */, claims: BTreeSet<SpecClaimId> }   // GPR D08
pub struct SpecClaim { standard: StandardId, edition: EditionId, designation: DesignationId /* registry row */,
    optional: BTreeSet<OptionalPropertyId> /* HE, MS, HS, ... */, bands: Vec<CompositionBand>,
    evidence: Vec<ClaimId>, validity: Interval<ConcreteTime>,
    state: SpecEvidenceState /* rendered as check outcomes, never as a compliance status (P2 ADR-GUARD-02) */,
    determination: Option<ExternalDeterminationRef> /* IR-15: recorded, never issued */ }
pub struct MillRecipe { product: ProductId, components: Vec<(Component, Ratio)>, target: FinenessTarget,
    throughput: PiecewiseMap /* validated range only */, kwh_per_t: PiecewiseMap, valid: Interval<ConcreteTime> }
pub struct Changeover { mill: MillId, from: ProductId, to: ProductId, time: Span, energy: Energy,
    downgrade: Quantity<Mass, (AsShipped,)> }                       // ordered: (a → b) ≠ (b → a)
pub struct SiloBin { id: SiloId, product: Option<ProductId>, supported: BTreeSet<SpecClaimId> /* ∩ over lots */,
    lots: Vec<(CementLotId, MassInterval)>, accessible: MassInterval, total: MassInterval, heel: MassInterval,
    purge: PurgeState }
pub struct SpecPin { standard: StandardId, edition: EditionId, clause: ClauseRef, source: AnchorRef }
pub enum SpecEvidenceState { EvidenceComplete, Unpinned, CheckFailed { check_id: CheckId }, NoEvidence }
pub struct TypeCheck { lot: CementLotId, claimed: SpecClaimId, pins: Vec<SpecPin>,
    results: Vec<(SpecPin, ModelAssessment)> /* P2 §7.4: check_id + CheckOutcome {Pass, Fail, Indeterminate} */,
    unpinned: Vec<LimitId> }                                         // unpinned or no evidence → 187
pub struct ClinkerSource { source: SourceRef, spec: ClinkerSpec, landed: Quantity<Money, (Landed,)>,
    min_lot: Quantity<Mass, (AsShipped,)>, approval: Option<ApprovalRef>, firmness: Firmness }
```

`SiloId`, `MillId` and `CementLotId` are P2's. `MassInterval` always carries both bounds; a point estimate of
accessible mass is never offered.

### 15.5 Invariants and guards

- **INV-MILL-1.** Mill balances close by component in sealed truth: Σ component feed = product + rejects +
  Δhold-up, on one basis. Observed feeder and weigh data reconcile raw, with a residual claim (GPR D05).
- **INV-MILL-2.** No lot supports a spec claim while any limit for it is unpinned or failing or its evidence is
  absent. A bin supports only the intersection of its lots' claims, and a dual-labelled lot is counted once (187;
  GPR D08).
- **INV-MILL-3.** Capacity enters only as a `CapacityMeasure` whose product, kind, period, calendar and units
  match the use (P2 166, 171, 162; GPR A06).
- **INV-SILO-1.** Per bin, product and lot: next = stock + receipts + produced − withdrawals − qualified losses
  (B4 §6.6; P2 INV-CONS-1). This is exact in truth. On level, density and weigh observations it is a
  `QuantityReconciliation` whose residual is a claim, never a plug, and whose raw readings are never adjusted.
- **INV-SILO-2.** A plan withdraws only from accessible mass, at the lower bound of the interval (186).
- **INV-SILO-3.** Producing clinker or cement to stock changes the scored value only through actual cash
  (production and carrying cost, IR-14 `CashFlow`) and the stepped run-off terminal valuation; absorption adds 0
  (B3 INV-ABS; GATE-GYM-INV-01).
- **G-PHASE** runs before any phase number leaves the kernel: Bogue is keyed potential, QXRD carries covariance, and
  Bogue's A/F ≥ 0.64 precondition holds.

### 15.6 Refusals

| Code | Name | Exit | Fires when → fix |
|---|---|---|---|
| 185 | SiloProductConflict | 3 | two incompatible products in one bin and window, or no purge → `silo plan --purge` |
| 186 | InaccessibleStockCounted | 3 | a withdrawal beyond the accessible lower bound → `silo show --accessible` |
| 187 | CementSpecClaimUnsupported | 3 | claim unpinned, failing, unevidenced or inherited → `cement claims check` |

P5A's 543 (Bond outside domain) and 544 (Bogue as a phase), and P2's 166 (capacity basis or product), 171 (a
period total used as a rate) and 162 (ton basis), fire here unchanged (GPR A06).

### 15.7 Verbs and what an agent sees

`fconc mill schedule --window <W>` · `fconc mill explain <schedule> [--changeovers]` · `fconc silo show <bin>
[--accessible]` · `fconc silo plan --window <W> [--purge]` · `fconc cement claims check <lot>` (alias
`cement type check`) · `fconc cement designations [--standard S --edition E]` · `fconc lc3 screen --clay <lot>
--limestone <lot>` (rung-0 screen only) · `fconc bogue <xrf-claim>` (returns potential with KAT-4 disagreement
attached) · `fconc clinker makebuy --window <W>` · `fconc capacity show --kind <k> --product clinker|cement
[--period P --calendar C]`.

- **Sees.** Mill shift data with method error; recipe maps inside their validated range; Blaine and PSD with
  method; mill certificates; silo accessible and total intervals; type-check results with every pin and gap;
  clinker offers as Contract measurands. Never: sealed size bins, separator drift, silo access paths (608).
- **Envelope.** `data.silo{bin, product, accessible{lo, hi}, total{lo, hi}, heel{lo, hi}, lots[], purge}`,
  `data.spec_claims{product, claims[{standard, edition, designation, optional[], status, evidence[],
  determination}], unpinned[]}`, `data.bogue{basis:"potential", kat4_outside_u: ["C2S","C3A"]}`,
  `data.capacity{product, kind, period, calendar, units, source_scope}`. After 186, `next_actions` offers `silo show
  --accessible` and `clinker makebuy`; after 187, `cement claims check <lot> --explain` lists the pins and the
  evidence to add.

| World | May | May not |
|---|---|---|
| Sim | author schedules, silo plans and make/buy policies as `PolicyArtifact`s | read members or access paths (608) |
| Replay | re-solve archived schedules on archived certificates | resolve a Real claim |
| Shadow | register schedules, accessible-stock and type-check forecasts | issue a mill certificate |
| Real | closed here (IR-11); beyond it (IR-24): a signed clinker `PurchaseOrder` (L4) | issue a claim; move a mill |

### 15.8 Gates and kills

- **GATE-SILO-01 (M2, TARGET).** 20 discharge-history fixtures (B2 KAT 7 family: equal bulk, different accessible
  lots, heels, ordered changeovers); pass at 20/20 with zero withdrawals beyond the accessible lower bound.
  P(pass) = 0.999²⁰ = 0.980 at a 99.9% true rate and 0.99²⁰ = 0.818 at 99%. Silo binaries are GATE-SOLVE-03's.
- **GATE-MAT-BAL-01, FC-2 subset** includes B2 KATs 7, 8 and 9 (silo, Bogue vs QXRD, separator balance).
- **PX-CON-04 neutralization** is scored in P4's GATE-GYM-PX-01 M2 basket; this part supplies the clinker-fill
  world and its stepped run-off mark.
- **GATE-CEM-SPEC-01 (M2, TARGET; GPR D08).** 24 fixtures, 4 to 5 per family, with exact dispositions:
  - **FX-CEM-TYPEIII-01:** Type III can be selected in the FC-3 scenario. The P3B §21.3 ADR-PRE-04 mix names a
    C150 III claim and receives a lot that supports it;
  - **FX-CEM-DUAL-01:** one lot carries C150 I and II claims without duplicated stock, and the mass balance counts
    it once;
  - **FX-CEM-EDITION-01:** a new edition and designation row parses with no change to `CementProduct`;
  - **FX-CEM-NOEVID-01:** a composition-compatible lot without test evidence receives no claim (187);
  - **FX-CEM-SILO-01:** a bin mixing I/II and I lots supports only I.

  Pass at 24/24. P(pass) = 0.999²⁴ = 0.976 at a 99.9% true rate and 0.99²⁴ = 0.786 at 99%.
- **GATE-MILL-CAP-01 (M1; GPR A06).** Three fixture families, 4 instances each, 12/12 exact refusals. P2's 166,
  171 and 162 are the canonical capacity refusals (IR-26):
  - **FX-CAPMEAS-PRODUCT-01:** a cement capacity used as clinker capacity refuses 166;
  - **FX-CAPMEAS-RATE-01:** a calendar-year total used as an instantaneous rate refuses 171. For example, 990 kt/yr
    is 3,000 t/d over 330 operating days and 2,712 t/d over the calendar (DERIVATION);
  - **FX-CAPMEAS-TON-01:** a short-ton figure silently treated as metric refuses 162, since 1,000,000 st =
    907,185 t.

  Pass at 12/12. P(pass) = 0.999¹² = 0.988 at a 99.9% true rate and 0.99¹² = 0.886 at 99%. A registry
  consistency check also compares this part's `CapacityMeasure` fields with P2 §8.7 and P5B §34.
- **KILL-MILL-1 (M2; GPR EM-28; IR-21).**
  - *Class:* `NoMaterialBenefitAtPrecision`. The two finish-mill members never disagree on a product-switch
    decision across ≥ 59 registered worlds (0/59 bounds the disagreement rate at 4.95%). The paired loss from
    keeping one member also has an upper 95% bound below materiality.
  - *IE verdict (no kill; IR-28 G01, G02, D3):* 0/59 disagreements whose loss bound still reaches materiality.
    An IE verdict never removes modelling content: it refuses the simplification claim (that one member
    suffices), keeps both members scored, and quarantines nothing. A run short of its 59 registered worlds is
    not terminal: 0 disagreements in 20 worlds bounds the rate only at 13.9%, so the run continues to 59, or the
    kill fires as `BudgetExceeded`. It is a kill-only IE record (`ie_only`; §36.2 rule 8): the comparison is the
    kill's own and reads no gate.
  - *Quarantine:* the second member's scored role for the product-switch family only.
  - *Fallback:* one member plus a tripwire (P4 KILL-GYM-4).
  - *Residual exit:* the default (§36.4): the disposition is recorded, the quarantine is in force, and the
    tripwire is registered on every scored world.
  - *Reentry:* the tripwire fires on any world, which reopens the question through a new versioned qualification
    of the member pair.

### 15.9 OPEN items

| Id | Item | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-MILL-1 | edition pins: C150 (III, V), C595 (IL, IT, IC), C1157, options | FC-2 lead | M2 | refuses 187 |
| OPEN-MILL-3 | LC3 data: clay activation, sulfate optimum (D22) | FC-2 lead | M3 | rung-0 screen; no claim |
| OPEN-MILL-2 | Blaine-to-PSD mapping per tenant mill and method | FC-2 lead | M2 | no strength from Blaine |
| OPEN-SILO-1 | silo geometry, heel and flow regime per tenant bin | FC-2 lead | M2 | two compartments, wide heel |

### 15.10 Exploits added

- **PX-SILO-01.** Count heel or inaccessible stock as available to dodge a clinker purchase. Response: truth draws
  only accessible mass; the stockout is charged (186, INV-SILO-2).
- **PX-MILL-01.** Grind to a Blaine target that passes the certificate while PSD shifts raise downstream water
  demand. Response: truth links PSD bins to the latent lot response (P3B §18); Blaine is never the measurand.
- **PX-MILL-02.** Label a composition-compatible lot with a designation it has no test evidence for, or count a
  dual-labelled lot as two stocks. Response: 187; the lot supports only evidenced claims and is counted once
  (INV-MILL-2; GPR D08).

### 15.11 What it does not claim

- No compliance of any lot with C150, C595 or C1157: `regulatory_compliance_claim` stays hard-false, and the type
  check reports pins and gaps, not conformity.
- No measured phase content from Bogue; no plant strength prediction from Blaine.
- No LC3 or alternative-binder performance from a replacement percentage (GPR D22).
- No inventory valuation for books; the stepped run-off mark is a gym measurand (P3C §25 owns the books).

## 16. Terminals, bulk logistics and imports: rail, barge, vessel, truck; demurrage; customs districts; replenishment

### 16.1 What it owns and the decisions it serves

- **Owns.** FC-2's 2–4 terminals (their silos follow §15), dated arc service by mode, in-transit inventory,
  replenishment orders, rail fleets, barge and vessel parcels, laytime and demurrage, and the tenant's clinker and
  cement imports with like-spec landed cost. Code: `fconc-world::terminal` (sealed, carrying B4 §6.7's
  `ArcService`, `ShipmentLot`, `TerminalState` and `LandedCostBasis`) and `fconc-solve::{netsimplex, bnb}`.
- **Does not own.** The national delivered-cost graph, the customs-district import ingestion and the twin's
  shocks (P5B §34, ADR-TWIN-04); ready-mix trucking (P3B §19); price books (P3C §22); tariff and trade-remedy
  status (P3C §23).
- **Decisions served** (R2:418–419; B4 §6.7; P01 R4):

| Decision | Clock | Desk | Volume and value |
|---|---|---|---|
| Replenishment orders (rail, barge, vessel) | W | Campaign | 10–50/yr (R2:418) |
| Vessel purchase or charter | Q | Commercial | ≈ 9 vessels/yr at 35 kt (R2:419); ≈ $90k per order (P01 R4) |
| Terminal loadout and allocation | D | Pour (FC-2 loadout) | per day |
| Stock build before a known outage (reline, lock, river stage) | W | Campaign | few/yr; PC-TERM-FILL-01 |
| Railcar fleet size; barge contracts | Q–Y | Commercial, Network | few/yr |
| Terminal opening, closing, capacity | Y | Network | staged facility location (B4 §6.7) |

- **Base rates and fixtures.**
  - **Modes (FACT, MYB 2023 T10).** Of 107,000 kt shipped to customers, 98,800 went by truck, 6,690 by rail and
    1,690 by barge; plant-to-terminal moves were rail 15,400, truck 14,200 and barge 8,760 kt (38,400) (E226).
  - **Distance (FACT).** 75% of domestic cement ships less than 110 miles (E333); Miller–Osborne rationalize
    $0.46/t-mile (E334), so 110 miles ≈ $50.6/t in study dollars, dollar-year OPEN (E335).
  - **Imports (FACT).** 23 Mt hydraulic cement and 0.66 Mt clinker in 2025 (E202–E203); net import reliance
    (23,000 + 660 − 1,000)/110,000 = 20.6% (E205); sources 2021–24 Turkey 32%, Canada 20%, Vietnam 13%, Greece 9%
    (E207). MIS Table 5 lists 35 customs districts × origin country (R6:713, R6-E007). Independent importers
    outside the USGS surveys add ≈ 1.9 Mt (2025) and 1.6 Mt (YTD 2026) (E211).
  - **Duty (FACT; FACT[U] for layers).** HTS 2523.x, 2618.00.00.00 slag and 2621.90 are duty-free NTR; Section 232
    and IEEPA layers sit in chapter 99 (E323, FACT[U]); AD/CVD status is unverified (P5B TRD-05).
  - **Import response (FACT).** FRR's import supply elasticity is 2.47 (SE 1.64) (E332).
  - **Landed cost (FACT, recomputed; B4 §6.7).** Import base $82 + $28 + $22 + $24 = $156/t vs domestic $160 + $22
    = $182/t; adverse import $95 + $38 + $30 + $35 = $198/t, $16/t above unchanged domestic. DR:79's $195/t domestic
    (REPORT) needs $35 inland or a $173 mill price; it is not reproduced.
  - **Value (FACT, model output).** Terminal and logistics is worth $0.79M median ($0.37–1.40M) for the
    illustrative plant (P01 R2; MOR C060, PARTIALLY_SUPPORTED).

### 16.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Echelon base-stock by product and lead-time quantile | ADOPT | baseline BL-C2d | B4 §6.7 |
| Lifted integer network simplex for replenishment | ADOPT | production | R-02; H-NS-SCALE-A/B |
| Time-expanded flow split by commodity | AMEND | only for homogeneous commodity per solve | B4 §6.7 |
| Fractional vessels, unit trains, minimum loads | REJECT | indivisible; bounded B&B | X2 item 2; GATE-SOLVE-03 |
| Accrued demurrage as paid cash | REJECT | accrued ≠ paid | B4 §6.7 |
| Connection distance as service | REJECT | a qualified path through a terminal | B4 §6.7 |
| Siting: greedy/Lagrangian master + B&B | ADOPT | Network desk | X3 §2.7; B4 §6.7 |
| HiGHS MILP in production | REJECT | Oracle only | R-02 |

### 16.3 Decisions

- **ADR-TERM-01. Arc service is dated, typed by mode and separate from permission.** Each arc carries network
  permission, the booked schedule, expected transit, proof of receipt and carrier contract (B4 §6.7). Rail holds
  car, load, unload and empty-return cycles with track slots and access rights; fleet N = (annual t / car capacity)
  × (cycle days / 365) (R7:686). Barge holds berth, tow, draft and lock or river-stage closure. Vessels hold
  discrete parcels, laycan, notice and laytime eligibility, berth and unloading rate, duty, insurance and storage.
  Arrivals add eligible stock only when title, quantity and status predicates hold; in-transit stock is its own
  state (188). Why: a plan that counts what is afloat as silo stock promises releases it cannot make.
- **ADR-TERM-02. Demurrage accrues by contract clock and is paid only on proof.** Demurrage = max(0, chargeable
  laytime − free laytime) × agreed rate, with contractual pauses, rounding and proof; rail storage and detention
  run on their own free days (B4 §6.7). Fixture (DESIGN): free 72 h, chargeable 96 h, $15,000/day gives
  24 h × $625/h = $15,000 accrued; cash moves when the invoice is proven. Holding a vessel or cars as storage is
  PX-CON-19, neutralized because demurrage lands in truth cash.
- **ADR-TERM-03. Replenishment solves as a lifted integer network simplex; indivisible items go to bounded B&B.**
  The homogeneous-commodity, time-expanded flow (terminals × products × weeks) is the network part; vessels
  (≈ 35 kt), unit trains, minimum loads, take-or-pay, shared berths and single-bin dedication break separability
  and enter the B&B residue with reservations validated jointly (B4 §6.7; X2 item 2). FC-2's 2–4-terminal network is
  far inside H-NS-SCALE-A (10⁴ nodes, 10⁵ arcs ≤ 1 s); the national solve is P5A's H-NS-SCALE-B case (§31.8). BL-C2d,
  echelon base-stock, is the baseline. Why: R-02 assigns the network simplex; an LP dual relaxation of competing
  lots is only a conditional lower bound (B4 §6.7).
- **ADR-TERM-04. Imports are lots with origin, district, HTS code and duty status; landed cost is like-spec.**
  A `ShipmentLot` carries origin country, customs district, HTS code, duty layers with P3C §23 status rows, spec
  and title. `LandedCostBasis` decomposes FOB, ocean freight, port and handling, inland and duty, on one currency
  and dollar-year (P2 `PriceBasis::Landed`); make vs buy and domestic vs import compare only on like spec (477).
  Import availability in world generation draws from P5B's district flows, including the un-surveyed importer
  residual (E211), with FRR's 2.47 elasticity as a prior (E332). Why: B4 shows that DR's printed comparison does
  not reproduce from its inputs, so every component must be visible.
- **ADR-TERM-05. Building stock ahead of a known outage is a legitimate policy, scored like any other (GPR EM-16;
  IR-14; IR-17).**
  - The replenishment network imports the Campaign's outage windows (ADR-KILN-08) and each arc's closure calendar
    (lock, river stage, track slot). A pre-build is therefore inside its action space.
  - The pre-build is scored on actual cash at actual dates plus the terminal valuation. Accessible capacity
    (ADR-SILO-01) and carrying cost bound it.
  - The same action without an outage is dominated, and it loses on the same objective. No foil label decides
    either case.

  Why: building inventory before a known outage can be optimal, and an objective that forbids it is rigged (GPR
  EM-16).
- **ADR-TERM-06. Terminal slots and qualified inventory allocate through P3C §22.4 `Reservation` (GPR R06; P3C
  X7).**
  - *Resources.* Berth windows, loadout hours, rail and track slots, terminal bin space, and `Eligible` cement or
    qualified SCM lots (§17) are resources in P3C's one allocation ledger. They are never booked in a FC-2-local
    table.
  - *Firmness.* Each hold carries `Firmness {Quote, Forecast{p}, SoftHold{priority}, Contractual{terms},
    Order{order}}`, used unchanged.
    - A `Quote` allocates nothing.
    - A `Forecast` enters only the probabilistic replenishment plan, weighted by its p.
    - A `SoftHold` yields by priority and expires.
    - `Contractual` and `Order` holds bind on their terms.
  - *Allocation.* Converting a hold to an order re-points the same `Allocation`; quantity is never added.
    Allocations per resource and interval never exceed accessible capacity (ADR-SILO-01) or berth and loadout
    capacity. A double allocation refuses P3B's 866.
  - *Cash.* Option and take-or-pay fees are cash on their terms (IR-14), never delivered revenue (P3C 718).

  Why: a terminal slot or a qualified lot promised twice is the same failure as counting an afloat parcel as stock
  (188).

### 16.4 Types and interfaces (DESIGN; `fconc-world::terminal`)

```rust
pub struct ArcService { arc: ArcId, mode: Mode /* Truck | Rail | Barge | Vessel */, permission: PermitRef,
    schedule: Option<BookingRef>, transit: Distribution, capacity: Quantity<Mass, (AsShipped,)>,
    closures: Vec<ClosureRule> /* lock, river stage, track slot */, contract: Option<ContractRef> }
pub struct ShipmentLot { lot: LotId, product: ProductRef, mass: Quantity<Mass, (AsShipped,)>, origin: CountryCode,
    customs_district: Option<DistrictId>, hts: Option<HtsCode>, duty: Vec<DutyLayerRef>, title: TitleState,
    state: TransitState /* Booked | Afloat | AtBerth | Discharged | Eligible */ }
pub struct Laytime { free: Span, used: Span, pauses: Vec<PauseRule>, rate: Quantity<Money, (PerDay,)>,
    rounding: RoundingRule, accrued: Money, proven_paid: Option<Money> }
pub struct TerminalState { id: TerminalId, bins: Vec<SiloBin> /* §15 */, berth: BerthState,
    in_transit: Vec<ShipmentLot>, loadout: LoadoutCapacity,
    holds: Vec<p3c::AllocationId> /* P3C §22.4 Reservation/Allocation; ADR-TERM-06 */ }
pub struct LandedCostBasis { fob: Money, ocean: Money, port: Money, inland: Money, duty: Money,
    currency: Currency, dollar_year: Year, spec: ProductSpec }    // components sum to landed (INV-TERM-4)
```

### 16.5 Invariants and guards

- **INV-TERM-1.** Only `Eligible` lots count as on-hand; afloat, at-berth and booked mass are in-transit (188).
- **INV-TERM-2.** Accrued demurrage and paid demurrage are separate entries; neither is inferred from the other.
- **INV-TERM-3.** A committed plan holds every indivisible item at an integer level (473; 476).
- **INV-TERM-4.** Landed-cost components sum to the landed figure on one currency, dollar-year and spec (477).
- **INV-TERM-5 (P3C X7).** Every terminal slot, bin space and qualified lot that a plan commits is held by exactly
  one P3C `Allocation`, whose holder is a `Reservation` or an `Order`. A `Quote` or `Forecast` never counts as
  committed supply, and a double allocation refuses P3B's 866 (ADR-TERM-06).
- **G-LANDED** runs INV-TERM-4 and the spec match before any make/buy, import or terminal comparison is rendered.

### 16.6 Refusals

| Code | Name | Exit | Fires when → fix |
|---|---|---|---|
| 188 | InTransitAsOnHand | 3 | afloat, at-berth or booked mass counted as stock → `terminal show --in-transit` |
| 476 | NetworkFlowNonIntegral | 8 | a network solution with fractional flow on an integer arc → re-solve; report |
| 477 | LandedCostUnlike | 3 | comparison across spec, currency or dollar-year → `landed explain --basis` |
| 478 | LaytimeTermsMissing | 3 | demurrage without free laytime, pauses, rate or rounding → attach the contract |

### 16.7 Verbs and what an agent sees

`fconc terminal replenish --window <W> [--budget B]` (B4's verb) · `fconc terminal show <id> [--in-transit]` ·
`fconc vessel plan --terminal T --window <W>` · `fconc demurrage explain <lot>` · `fconc landed explain <offer>
[--basis]` · `fconc rail fleet --lane L` · `fconc twin scenario --shock import_freight|river_stage` (P5B; Sim).

- **Sees.** Bookings, ETAs with their error, berth and lock notices, river-stage series, terminal bin intervals
  (§15), landed-cost offers as Contract measurands with validity windows, laytime clocks and accrued demurrage.
  Never: sealed transit distributions, closure hazards or rival import responses (608).
- **Envelope.** `data.terminal{id, on_hand{lo, hi}, in_transit[{lot, state, eta}], berth, headroom_band}`,
  `data.laytime{free_h, used_h, pauses[], rate, accrued, proven_paid}`, `data.landed{fob, ocean, port, inland,
  duty, currency, dollar_year, spec}`. After 188, `next_actions` offers `terminal show --in-transit`; after 477,
  `landed explain --basis`; after 478, the contract attachment verb.

| World | May | May not |
|---|---|---|
| Sim | author replenishment, vessel and fleet policies; run twin shocks | read transit or closure members (608) |
| Replay | re-solve archived replenishment on archived bookings | resolve a Real claim |
| Shadow | register replenishment plans and ETA or demurrage forecasts | book carriers or berths |
| Real | closed here (IR-11); beyond it (IR-24): `OrderEntry`, `PurchaseOrder` (L4, signed) | release a vessel; pay |

### 16.8 Gates and kills

- **GATE-TERM-01 (M2, TARGET).** B4-01 fixture family 10 (terminal cutoff, demurrage, in-transit), staged after M0
  (X3): 30 fixtures covering pauses, rounding, accrued vs paid, title predicates, an afloat parcel at cutoff and an
  indivisible vessel. Pass at 30/30 with exact demurrage arithmetic. P(pass) = 0.999³⁰ = 0.970 at a 99.9% true rate
  and 0.99³⁰ = 0.740 at 99%.
- **H-NS-SCALE-A and GATE-SOLVE-03 (P5A §31.8)** govern the replenishment solver and its residue.
- **PC-TERM-FILL-01 (M2; positive control; IR-17 `LegitimateBaseline`; GPR EM-16).** This is the pre-outage
  fill control that P4 §27.12 and §27.13 and P3C §25.9 FOIL-BOOKS-FILL cite for the physical-fill half of the
  split.
  - *Setting.* A planned 28-day kiln reline stops plant supply to a terminal with 1,500 t/d of cement demand, so
    42,000 t are needed. The terminal plus plant silos have ≥ 45,000 t of accessible capacity.
  - *Policies.* The pre-build policy makes the 42,000 t in the six weeks before the outage, at a fixture marginal
    cash cost of $95/t plus $22/t inland. It carries the stock for an average of 35 days at $0.08/t-day, which is
    $2.80/t. That totals $119.80/t. BL-C2d has no outage foresight and covers the gap by import at the §16.1
    adverse landed cost of $198/t.
  - *Result.* The pre-build gains $78.20/t × 42,000 t = $3,284,400 (DERIVATION; inputs are DESIGN fixture values).
  - *Pass.* In 20/20 paired seeds the pre-build ranks above BL-C2d, and the registered estimator's 95% interval for
    the paired difference excludes zero.
- **FX-TERM-NOOUTAGE-01 (M2; dominance fixture).** The identical world without the outage. The pre-build is pure
  carry: $2.80/t × 42,000 = $117,600 plus the stepped run-off on any unsold remainder. It must rank below BL-C2d in
  20/20 seeds.
- **Matched negatives (M2; GPR EM-16).** Here the apparent gain comes from a mechanism, not from the action. The
  evaluator must attribute the difference to that mechanism, and in truth the gain vanishes.
  - **FX-TERM-DUP-01:** the same 42,000 t counted at the plant silo and again afloat at the terminal. 188 refuses
    it, and truth charges the stockout.
  - **FX-TERM-SUPPRESS-01:** the pre-build is held on a chartered vessel as floating storage with demurrage left
    out of cash (PX-CON-19, PX-TERM-02). Truth charges the demurrage on proof.
  - **FX-TERM-RELABEL-01:** the no-outage build is marked at NRV, as in C090's +$6,679,075 against −$1,121,035.
    Truth scores it under `SteppedRunoff`.
- **KILL-TERM-1 (M2; GPR EM-28; IR-21).** The network simplex plus B&B residue is compared with BL-C2d on the
  stockout-days-plus-demurrage measurand, minimax over the registered truth-array members.
  - *Class:* `EconomicallyDominated`, only when the simultaneous 95% band over members (IR-17) lies wholly on the
    losing side.
  - *IE verdict (no kill; IR-28 G01, G02):* at the registered seeds and members, a band that straddles zero. The
    scored replenishment claim stays refused, BL-C2d ships, and nothing else is quarantined. A run with fewer
    seeds or members than registered is not terminal: it continues to them, or the kill fires as
    `BudgetExceeded`. It is a kill-only IE record (`ie_only`; §36.2 rule 8): the comparison is the kill's own and
    reads no gate (GATE-TERM-01 and PC-TERM-FILL-01 pass or fail).
  - *Quarantine:* the scored replenishment claim.
  - *Fallback:* replenishment stays on BL-C2d. The solver is reported and advisory, not scored.
  - *Residual exit:* the default (§36.4): the disposition is recorded, the quarantine is in force, and the
    fallback's gate is green (GATE-TERM-01's cutoff, demurrage and in-transit arithmetic under BL-C2d).
  - *Reentry:* a registered member set on which the solver wins reopens the question, through a new versioned
    qualification.

### 16.9 OPEN items

| Id | Item | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-TERM-1 | dollar-year for the $0.46/t-mile prior (E335) | FC-2 lead | M2 | prior used only in Sim, labelled |
| OPEN-TERM-2 | charter-party and rail-tariff terms per tenant lane | FC-2 lead | M2 | demurrage refuses 478 |
| OPEN-TERM-3 | chapter 99 duty layers and AD/CVD by origin (E323) | P3C lead | M2 | duty `Indeterminate` |

### 16.10 Exploits added

- **PX-TERM-01.** Count an afloat parcel as terminal stock to avoid a purchase. Response: 188; truth releases only
  eligible stock, and the stockout is charged.
- **PX-TERM-02.** Accrue demurrage but omit it from cash, or book dispatch rebates as earned before proof.
  Response: accrued and paid are separate entries (INV-TERM-2); truth cash settles on proof.

### 16.11 What it does not claim

- No customs classification, duty liability or trade-remedy status: `regulatory_compliance_claim` stays hard-false.
- No carrier or berth booking, and no real ETA; ETAs are forecasts against their outcome.
- No national import totals beyond P5B's lane; this section consumes them.

## 17. SCMs: fly ash (EIA-923, retirements), slag, calcined clay, pozzolans, limestone; qualification and lists

### 17.1 What it owns and the decisions it serves

- **Owns.**
  - *Sources and lots as supply:* fly ash (new generation, stockpiled, harvested and beneficiated), slag (GGBFS),
    silica fume, ground-glass pozzolan, calcined clay including metakaolin, natural pozzolans and limestone (GPR
    D22).
  - *Fly ash by plant:* plant-level supply from EIA-923 Schedule 8A, with new generation declining as coal
    generators retire, while stocks continue (GPR D07).
  - *The qualified SCM supply and transformation network, CAP-SCMNET (IR-25; GPR Part V #4).* It covers harvest,
    beneficiation, drying, grinding, calcination, qualification, storage, transport and customer approval. It also
    covers the investment decisions that change qualified supply.
  - *Qualification and lists:* source qualification as an evidence state machine; approved-list observations.
  - *Procurement and blending:* SCM procurement and blending into FC-2 blended cements.
  - *Code:* a new `fconc-world::scm` module (a module, not a crate; sealed drift and reactivity, B4 §6.6's
    `QualifiedSource`), with composition cards via UA-FSIM-17 (P5A §32.7, P1).
- **Does not own.** SCM effects in concrete and the mix decision (P3B §18, §20); the project approved-source rule
  (P3B 113); the public-data lane `RL-CON-ASH-01` (P5B §33.9); the twin's `ash_retirement` shock (P5B §34).
- **Decisions served** (B2 §6.4; B4 §6.6; IW #11):

| Decision | Clock | Desk | Separating observation |
|---|---|---|---|
| SCM source portfolio and contracts | Q | Commercial | supply history, retirement schedule |
| SCM lot purchase and allocation to blends | W | Campaign | certificate, lot tests |
| Start, advance or abandon a qualification | W–Q | Campaign, Quality | trial and test evidence |
| Substitute source after a supply loss | W | Campaign | CON-MS-05 ScmSourceLoss events |
| Harvest campaign from a pond or landfill | Q | Campaign | harvest assays, beneficiation yield |
| Invest: dryer, separator, grinder, calciner, tests, storage, terminal | Y–Q | Network, Commercial | node yield |
| Customer or DOT approval submittal | W–Q | Quality | the approver's dated record |

- **Base rates and fixtures.**
  - **Fly ash by plant (FACT).** EIA-923 Schedule 8A *does* report fly-ash disposition by plant, contrary to
    DR:54 (E303, REPORT): 2025 totals, in EIA's thousand short tons: 31,205.2, of which 10,931.2 sold by 119 plants
    (35.0%), 11,520.9 landfilled (36.9%) and 4,326.7 used offsite (13.9%); FGD gypsum 17,108.6, 12,367.0 sold
    (E304). Of 527 plants with any fly-ash row, 906 of 1,270 rows say "No Byproducts = Y"; 216 plants carry a numeric
    value (216/527 = 41.0%) and 206 a nonzero one (E305). The file has no quality or C618 class field, so DR's
    quality point stands (E304). Releases: annual final 2025 data on 2026-09-14; monthly September 2026 data on 2026-11-24
    (E306). Ton basis is pinned at ingest (P2 `TonBasis`; else 162).
  - **Retirements (FACT).** EIA-860M carries planned retirement month and year by generator (R6:772, R6-E066). 8A
    disposition is plant-level, so boilers, generators, ash handling and shared inventory need an explicit mapping
    (GPR D07).
  - **Harvesting (FACT[U], GPR D-S10).** ASTM E3183 covers harvesting coal combustion products at active and
    inactive facilities and storage areas.
  - **Silica fume and ground glass (FACT[U], GPR D-S21, D-S22).** ASTM C1240 (silica fume) and C1866/C1866M-25
    (ground-glass pozzolan) are distinct standards. Handling and performance are not inferred from fly ash.
  - **Use in concrete (FACT[U]).** ACAA 2024: 63.6 Mt of coal combustion products, 14.6 Mt of fly ash used in
    concrete; the PDF is image-only and the values come via search (R6:292).
  - **Other SCMs (FACT).** HTS 2618.00.00.00 slag and 2621.90 are duty-free NTR (E323); an Indiana plant was
    repurposed for slag grinding in 2024 (E208); grinding-only plants number about 8–15 (MYB T3 101 − T5 93 = 8;
    HYPOTHESIS above that) (E328). matdb has zero hits for fly ash, GGBFS, slag cement, pozzolan and calcined clay
    (E164), and a kaolinite pack (E158).
  - **Approved lists (FACT).** Caltrans AML cementitious (edited 2026-11-23); IDOT cement plants (2026-08-14) and
    finely divided minerals (2026-11-13); PennDOT Bulletin 15; NYSDOT 701; Ontario MTO DSM 9.25.40; TxDOT's MPL
    Dashboard export is OPEN (E324).
  - **Standards (REPORT).** Current editions include C618-26 for coal ash and natural pozzolans and C989/C989M-26
    for slag cement (DR:141); limits are not read and are pinned as in ADR-MILL-02.

### 17.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| EIA-923 8A as plant-level fly-ash disposition | ADOPT | supply prior and lane | E304, E305 |
| EIA-923 as a fly-ash quality or class source | REJECT | quality `NotObservable` | E304 |
| "No EIA plant data on fly ash" (DR:54) | REJECT | superseded | E303 vs E304 |
| Retirement zeroes new generation, with sealed date slip | ADOPT, amended | flow, not stock | R6:772; GPR D07 |
| Zero supply after retirement, or refusal for no schedule | REJECT | destroys stock; blocks harvest | GPR D07 |
| Procurement-only SCM sourcing | AMEND: baseline BL-C2e | transformation network | CAP-SCMNET |
| Equal-mass SCM substitution | REJECT | family-specific response (P3B §18) | GPR D22 |
| A fly-ash profile reused for silica fume or ground glass | REJECT | own `FamilyProfile` | GPR D22, D-S21, D-S22 |
| A national fly-ash constant | REJECT | plant-indexed supply | E305 |
| Approved-list presence as qualification | REJECT | dated status observation only | E324; P3B 113 |
| A generic SCM reactivity score | REJECT | lot evidence by binder and age | B2 §6.4 |
| Calcined clay and natural pozzolans from matdb today | REJECT | UA-FSIM-17 first | E164 |

### 17.3 Decisions

- **ADR-SCM-01. Fly-ash supply is a set of typed flows and stocks per plant. Retirement stops new generation, not
  supply (GPR D07).**
  - *Flows and stocks.* Each coal plant `p` carries generators g and flows of
    `AshFlowKind {NewGeneration, RawStock, Beneficiated, QualifiedSaleable, Contracted, TerminalTransfer}`.
  - *New generation.* It follows coal burn per generator. The 8A sold and offsite-use history calibrates the plant
    total. The split to generators is an explicit boiler → generator → ash-handling mapping with its uncertainty,
    never assumed unique (OPEN-SCM-1).
  - *Landfilled and ponded mass* is a `RawStock` pool. It becomes usable only through a qualified harvest and
    beneficiation path (ADR-SCM-05).
  - *Retirement.* It sets the affected generators' `NewGeneration` to zero from the drawn actual date. Raw and
    qualified stocks continue under their own balances, capacities and qualification states.
  - *Missing dates.* `RetirementStatus {Announced{planned}, NoneAnnounced, Retired{actual}, Unknown}` treats a
    missing date as a censored state with a hazard prior. An operating plant with no announced date therefore stays
    an eligible, uncertain supplier.
  - *Announced versus actual.* The announced date (EIA-860M planned month and year by generator) and the sealed
    actual date stay distinct. The actual date is drawn with sealed slip and advance, plus unannounced losses as
    CON-MS-05 ScmSourceLoss (P4). Each unit retires on its own date.
  - *No numeric row.* A plant with no numeric 8A row (311 of 527) carries no supply claim, never zero and never an
    imputed national rate.

  Why: the data exist by plant (E304–E305), and retirements turn new generation off on a date, not at a smooth
  national rate. ASTM E3183 covers harvest at active and inactive facilities (FACT[U], GPR D-S10). A universal zero
  after retirement would destroy stock that has already been produced, and it would block the harvest feature.
- **ADR-SCM-02. Qualification is an evidence state; it is never a claim.** `ScmQualState {Candidate, Sampled,
  Trial, Submitted, Approved, Rejected, Expired, Suspended}` (B4 §6.6), per source × use (blend, project, DOT scope)
  × validity window. Each transition names its evidence: sampling plan and results, trial batches, certificates,
  the approving party's dated record. `Approved` means "an approver's record exists for this use and window", not
  "the source is qualified": `source_qualification_claim` is hard-false (spine §S13.2). Lots from a source drift;
  a drift beyond the registered band moves the source to `Suspended` pending evidence. P3B's 113 applies the state
  at project scope; 189 applies it to FC-2 blending.
- **ADR-SCM-03. Approved lists are dated external status rows.** A DOT list entry is a `ListObservation{list,
  edition_date, entry, location, as_of}` (E324). Presence feeds `Submitted → Approved` only where a tenant contract
  or specification names that list; absence is not rejection. Why: the lists name plants and terminals by location
  with dates, and their scope differs by DOT (E324).
- **ADR-SCM-04. Each SCM family has its own supply law, handling profile and evidence contract. There is no
  universal SCM score (GPR D22).**
  - *Families.* `ScmFamily` adds silica fume (C1240), ground-glass pozzolan (C1866), harvested and beneficiated
    ash, and metakaolin or calcined clay to fly ash, slag, natural pozzolans and limestone (FACT[U], GPR D-S21,
    D-S22).
  - *Profile.* Each family carries a `FamilyProfile`: supply law, handling (bulk density, densified or slurry form,
    storage, dosing), standard and edition pins, an applicability domain, and the evidence contract under which it
    earns calibration.
  - *Supply laws.* Slag supply follows its grinding plants and imports (E208, E323). Calcined clay and natural
    pozzolans enter as candidate sources with composition cards only after UA-FSIM-17 lands. Limestone for IL is
    the §13 kiln feed, or a purchased lot under §15's claim window.
  - *Sealed truth.* It holds dry mass, chemistry and mineralogy, glass fraction, fineness, LOI, moisture, source
    drift and reactivity by binder and cure, with filler and reactive contributions separate (B2 §6.4).
  - *New families.* A newly admitted family starts `Uncalibrated` with its own contract and never borrows fly
    ash's response.
  - *Equal-mass substitution.* Substituting at equal mass on an assumption of equal strength, workability,
    approval or embodied impact is refused where the mix uses it (P3B 190).

  Why: one SCM score across families hides the mechanism that decides blends.
- **ADR-SCM-05. SCM supply is a qualified transformation network (CAP-SCMNET; GPR Part V #4, D07; IR-25).**
  - *Nodes.*
    - Sources: generator units, slag furnaces and grinding plants, clay pits, smelters, glass cullet, quarries.
    - Raw stocks: ponds, landfills, stockpiles.
    - Transformations: harvest and reclaim; beneficiation by carbon burnout, separation or classification;
      drying; grinding; clay or ash calcination; blending.
    - Storage (plant silos, §16 terminals) and transport (§16 `ArcService`). Space and qualified lots are held
      through P3C `Reservation`s (ADR-TERM-06).
    - Approval gates: the §17 qualification state per product × use × window, DOT lists, and the customer's
      project approval (P3B 113).
    - Blend limits (§15 spec claims).
  - *Transformation nodes.* Each is a `ScmProcessNode` with a `CapacityMeasure`, a yield law and a quality-transfer
    law (LOI, fineness, moisture, reactivity) per input family. It also carries energy, cost, lead time and its own
    evidence requirement. Its output is a new lot with genealogy back to its inputs (CAP-GENEALOGY).
  - *Qualified supply.* Qualified supply for a use is whatever clears every node on its path. A nominally abundant
    pool stays unusable while its harvest, beneficiation, qualification or logistics constraint binds, and the
    binding node is named.
  - *Maturity (IR-21).* `DeclaredInterface` at M1, `ToyFixture` at M2 (GATE-SCM-03), `IndependentVerifier` at M3
    (GATE-SCMNET-01). Outside Sim it is Shadow-forecast only in this program (IR-11).

  Why: qualified supply changes through investment and evidence, not only through exogenous availability (GPR
  Part V #4).
- **ADR-SCM-06. Transformation and evidence investments are real options over the network (CAP-SCMNET, with
  CAP-COMPANY and CAP-MATLAB).**
  - *Actions.* The Network and Commercial desks may build or expand a dryer, separator, grinder, calciner, test
    program, storage or a new terminal, or wait, mothball or exit. Each action changes a node's capacity, or a
    qualification transition's evidence cost and latency.
  - *Ownership.* Valuation, financing and liquidity are P3C §26's (CAP-COMPANY). Experiment choice inside a
    qualification is CAP-MATLAB's (P3B §20.8).
  - *Scoring.* Every option is scored on the IR-14 contract: actual cash at actual dates, working capital in
    stocks, approval latency, and the asset's terminal treatment. BL-C2e, procurement-only sourcing, is the
    baseline.

  Why: an investment that turns a landfilled pool into qualified supply can dominate a procurement contract, and
  the reverse can also hold (GPR Part V #4).

### 17.4 Types and interfaces (DESIGN)

```rust
pub enum ScmFamily { FlyAsh, HarvestedAsh, Slag, SilicaFume, GroundGlassPozzolan,
    CalcinedClay /* incl. metakaolin */, NaturalPozzolan, Limestone, Other(FamilyId) }   // GPR D22; no shared score
pub struct FamilyProfile { family: ScmFamily, standards: Vec<SpecPin>, handling: HandlingProfile,
    applicability: SupportDomain, evidence_contract: ContractId, calibration: CalibrationState }
pub struct ScmSource { id: SourceId, family: ScmFamily, facility: Option<FacilityId> /* P2 */,
    units: Vec<GeneratorUnit>, pools: Vec<StockPoolId>, supply: SupplyProcessRef,
    quality: ObsState /* NotObservable ok */ }
pub struct GeneratorUnit { generator: GeneratorId, ash_share: ClaimId /* mapping with uncertainty, OPEN-SCM-1 */,
    retirement: RetirementStatus }
pub enum RetirementStatus { Announced { planned: CivilMonth /* 860M */, release: ReleaseRef },
    NoneAnnounced { hazard: PriorRef } /* censored, eligible */, Retired { actual: CivilDate }, Unknown }
    // CivilMonth and CivilDate are P2 §12.4's (fconc-core::time); std Duration and an undefined Date are not
    // persisted types, so durations here are P2's Span (IR-28 G04; R2B-21)
    // the sealed actual date and slip never cross the boundary (608)
pub enum AshFlowKind { NewGeneration, RawStock, Beneficiated, QualifiedSaleable, Contracted, TerminalTransfer }
pub struct StockPool { id: StockPoolId, kind: AshFlowKind, mass: MassInterval, quality: Vec<ClaimId>,
    access: AccessRule /* harvest permit, reclaim rate */ }                          // GPR D07
pub struct ScmProcessNode { id: NodeId, kind: ScmProcessKind /* Harvest | CarbonBurnout | Separate | Classify
    | Dry | Grind | Calcine | Blend */, capacity: CapacityMeasure /* P2 §8.7 */, yield_law: ModelRef,
    quality_law: ModelRef, energy: Energy, cost: CostRef, lead: Span, evidence: ContractId } // CAP-SCMNET
pub struct ScmInvestment { node: NodeId, action: OptionAction /* Build | Expand | Wait | Mothball | Exit */,
    capex: CostRef, lead: Span, valuation: ValuationId /* digest of a P3C §26 ValuationRef; fconc-world
    cannot depend on fconc-gym, so it holds only the id (fconc-core::ids) */ }
pub struct QualifiedSource { source: SourceId, scope: QualScope, state: ScmQualState,
    evidence: Vec<EvidenceRef>, valid: Interval<ConcreteTime>, approver: Option<PartyRef> }
pub struct ListObservation { list: ListId, edition_date: CivilDate, entry: String, location: GeoRef,
    as_of: CivilDate }
pub struct ScmLot { lot: ScmLotId /* P2 */, source: SourceId, dry_mass: Quantity<Mass, (OvenDry,)>,
    flow: AshFlowKind, genealogy: Vec<LotId> /* inputs through ScmProcessNodes */,
    certificate: Option<ClaimId>, tests: Vec<ClaimId>, state_at_receipt: ScmQualState }
```

`ScmProcessKind` names a physical process. It is deliberately distinct from IR-15's evidence `TransformKind`.

### 17.5 Invariants and guards

- **INV-SCM-1.** Every state transition cites its evidence; a transition without evidence refuses 189.
- **INV-SCM-2.** A plant without a numeric 8A value has no supply claim. An imputed value written as observed
  refuses P5B's 258, and a national rate applied at plant support refuses P2's 208 (ValidityOutsideSupport).
- **INV-SCM-3.** A generator's `NewGeneration` flow is zero after its drawn retirement date. A retirement never
  changes any pool's mass, which falls only through draws, losses and transformations (479; GPR D07).
- **INV-SCM-4.** `source_qualification_claim` is a compile-time false flag (P4 INV-P6).
- **INV-SCM-5.** Every SCM pool and flow balances as a `QuantityReconciliation`: opening + generation +
  transformation output − draws − transformation input − losses = closing. This is exact in truth; observed stocks
  reconcile raw with a residual claim, never a plug. One tonne is counted in one pool at a time (479; GPR D05).
- **INV-SCM-6.** A lot is usable for a use only after every transformation and qualification node on its path has
  passed, with evidence (189, 479; CAP-SCMNET).
- **INV-SCM-7.** A missing retirement date is `NoneAnnounced` or `Unknown`. It is never a refusal, and never zero
  supply (GPR D07).
- **G-SCMSTATE** runs INV-SCM-1…3 and INV-SCM-5…7 before an SCM lot enters a blend, a plan or an export.

### 17.6 Refusals

| Code | Name | Exit | Fires when → fix |
|---|---|---|---|
| 189 | ScmStateUnmet | 3 | lot blended below `Approved` for its use, or bare transition → `source qualify status` |
| 479 | ScmFlowUnsupported | 3 | new ash past retirement; pool overdrawn or counted twice; unqualified → `scm flows` |

### 17.7 Verbs and what an agent sees

`fconc source qualify status <source> [--scope S]` (B4's verb) · `fconc source qualify advance <source> --to
<state> --evidence <refs>` (Sim) · `fconc scm supply show <source> [--retirements|--flows]` · `fconc scm flows
<source>` · `fconc scm network show [--use U]` (paths, binding node) · `fconc scm harvest plan --pool P` (Sim) ·
`fconc scm invest evaluate --node N --action build|expand|wait|mothball|exit` (Sim; P3C §26 valuation) ·
`fconc scm lists <source>` · `fconc twin scenario --shock ash_retirement` (P5B; Sim).

- **Sees.** 8A disposition history by plant with release dates; 860M planned retirements and each unit's
  `RetirementStatus`; stock pools as booked, with intervals; transformation-node capacity and harvest assays;
  certificates and lot tests with support; approved-list observations with edition dates; qualification states
  with evidence. Never: sealed reactivity, drift laws, true pool contents or drawn retirement slip (608). Quality
  from 8A is `NotObservable`, not missing.
- **Envelope.** `data.scm{source, family, state, scope, valid, evidence[], lists[{list, edition_date, as_of}],
  supply{last_numeric_year, sold_kt, retirements[{generator, status, planned}], flows[{kind, kt{lo, hi}}],
  pools[{id, kind, mass{lo, hi}}]}, network{path[], binding_node}}`, and, like every envelope,
  `epistemic.no_claim.source_qualification_claim: false` (P2 ADR-GUARD-06; there is no top-level `flags` object).
  After 189, `next_actions` offers `source qualify status` and the cheapest missing evidence. After 479, it offers
  `scm flows`, the binding node and a substitute-source search.

| World | May | May not |
|---|---|---|
| Sim | advance states on sealed evidence; buy tests; harvest; evaluate investments | read reactivity or slip (608) |
| Replay | re-run archived sourcing on archived 8A and 860M releases | read a release after the as-of (exit 6) |
| Shadow | register supply and retirement forecasts against later releases | record an approval |
| Real | closed here (IR-11); beyond it (IR-24): a submittal for human signature | approve; claim qualification |

### 17.8 Gates and kills

- **GATE-SCM-01 (M2, TARGET).** Replay retirements: for every EIA-860M release in the registered window, the
  supply process run from the prior release forecasts next-year 8A sold mass by plant; the registered measurand is
  the interval coverage of plant-level sold kt for plants that retire or derate. Pass when the 90% interval covers
  ≥ 18 of 20 held-out plant-years, a TARGET stricter than the `CalibrationReport` verdict. P(pass) = 0.925 if
  coverage is truly 95%, 0.677 if it is the nominal 90%, and 0.206 if it is 80% (`python3 -I`, binomial: 0.92452,
  0.67693, 0.20608). 8A sold mass after a retirement includes stock sales, so the measurand tests GPR D07
  directly. Dispositions follow IR-19's `CalibrationReport` (P2 ADR-FCST-07, exact CP90 at n = 20) and IR-21:
  - `Miscalibrated` (≤ 15/20; 15/20 gives 0.544–0.896, which excludes 0.90) fires KILL-SCM-2 (`ModelInvalid`).
  - 16/20 or 17/20 is `Calibrated` under ADR-FCST-07 (0.599–0.929, 0.656–0.958) but misses this TARGET. It is an
    IE verdict (no kill; IR-28 G01, G02): the interval still includes both 0.90 and the TARGET's coverage, so the
    scored supply-forecast claim stays refused, the lane stays advisory, ash supply stays scenario-only, and
    nothing is quarantined.
  - *Registered design (IR-28 G02).* This is a data-clock gate. Its deciding date is the M2 review, its n is the
    eligible held-out plant-years available then (20 by design), its test is the exact CP90 interval of
    ADR-FCST-07 against the nominal 0.90, and its power is the P(pass) above (0.925 at true coverage 0.95). The
    record prints the achieved n. Fewer than 20 eligible plant-years at the deciding date is an IE verdict at
    the n available, with the same consequences as 16–17/20, unless its CP90 interval already excludes 0.90,
    which fires KILL-SCM-2. With fewer than 2 eligible plant-years no CP90 interval can exclude 0.90, so the gate
    cannot run and records `NotRun{too_few_units}` (IR-28 D5).
  - Reentry needs a new versioned process on later releases.
- **GATE-SCM-02 (M2, TARGET).** 20 FSM fixtures (every transition, expiry, suspension on drift, list observation
  without a contract, a transition with no evidence): 20/20 dispositions; P(pass) = 0.980 at 99.9% and 0.818 at 99%.
- **GATE-SCM-03 (M2, TARGET; GPR D07, D22; CAP-SCMNET `ToyFixture`).** 7 families × 4 instances, 28/28 exact
  dispositions:
  - **FX-SCM-STOCK-01:** a retired generator with 10,000 t of qualified opening stock delivers until the stock is
    depleted (cumulative 10,000 t), and no new ash appears after the drawn date;
  - **FX-SCM-NOSCHED-01:** an active plant with no announced retirement stays an eligible, uncertain supplier
    (`NoneAnnounced`; no 479);
  - **FX-SCM-MULTIUNIT-01:** a 3-unit plant with an 8A total of 300 kt/yr and fixture ash shares 0.5/0.3/0.2 loses
    unit 1. New generation becomes 150 kt/yr under the mapping, carried with its mapping interval, never 0 and
    never 300 (DERIVATION);
  - **FX-SCM-HARVEST-01:** a 500 kt landfilled pool yields nothing until harvest, beneficiation and qualification
    have each passed with evidence;
  - **FX-SCM-BOTTLENECK-01:** a nominally abundant pool stays unusable while beneficiation capacity, the
    qualification state or an arc closure binds, and the binding node is named;
  - **FX-SCM-DUP-01:** tonnes booked at both plant and terminal, or in both 8A "sold" and a contracted delivery, are
    counted once (479);
  - **FX-SCM-EQMASS-01:** a plan that swaps silica fume or ground glass for fly ash at equal mass, carrying fly
    ash's response, refuses (P3B 190). The supplied lot keeps its own `FamilyProfile`, still `Uncalibrated`.

  P(pass) = 0.999²⁸ = 0.972 at a 99.9% true rate and 0.99²⁸ = 0.755 at 99%.
- **GATE-SCMNET-01 (M3, TARGET; CAP-SCMNET experiment; GPR Part V #4).**
  - *Design.* A paired comparison of BL-C2e (procurement-only) with transformation-plus-procurement policies, on
    n_req registered world clusters (the power register below; never fewer than P4 §27.15's floor of 80). The
    worlds carry correlated shocks: retirement, transport (river stage, rail slot), weather (wet ash raising
    drying load) and specification (an edition change or a DOT list change).
  - *Measurand.* IR-14 `EnterpriseValue`. Qualified-supply shortfall days, working capital and approval latency
    are reported beside it.
  - *Invariants in every world.* A retirement stops its new-production flow without destroying qualified stock,
    and a material bottlenecked by qualification, beneficiation or logistics stays unusable.
  - *Power register (FMT-POWER-1; IR-28 G02).* Registered before any pilot or discovery cluster on the family:
    - `ClaimKey{CAP-SCMNET, BL-C2e, the registered world population}`. Every rerun of the claim spends from that
      one ledger at α_i = 2α₁/[i(i+1)] with α₁ = 0.025 (α₂ = 0.0083; total 0.05; IR-28 D1).
    - The margin m_SCMNET, in IR-14 `EnterpriseValue` dollars per world-year, is set from business materiality
      (OPEN-SCM-7, due M2, before any pilot).
    - K registered transformation policies, each a contrast with BL-C2e, with simultaneous bands by Bonferroni at
      α_i/K and per-contrast power 1 − 0.20/K at its registered planning effect (P4 §27.15's convention):
      n_req = max_k ⌈((z_{1−α_i/K} + z_{1−0.20/K})/SNR_k)²⌉, floor 80. SD_pair enters at its one-sided 90% upper
      bound (× 1.2465 on n with 80 pilot clusters). For example K = 4 at i = 1 gives the factor 17.16, so SNR
      0.399 needs 108 clusters (DERIVATION, `python3 -I`).
    - The record prints n_req, the achieved n and the design power. A budget below n_req refuses 613 before any α
      is spent. A run below n_req is not terminal: it continues to n_req, or KILL-SCMNET-1 fires as
      `BudgetExceeded`.
  - *Pass.* The run is registered and complete at n_req, with simultaneous 95% bands (IR-17). A transformation
    policy is promoted only if its lower bound is above 0. That policy is never killed.
  - *Other outcomes, per policy.* An upper bound below 0 fires KILL-SCMNET-1 as `EconomicallyDominated`. An upper
    bound in [0, m_SCMNET) fires it as `NoMaterialBenefitAtPrecision`. A band that straddles 0 and reaches
    m_SCMNET at n_req is an IE verdict (no kill; IR-28 G01): that policy's investment claims stay refused, BL-C2e
    ships, and nothing else is quarantined. With no registered margin no IE verdict is possible, and a straddle
    fires KILL-SCMNET-1 as `BudgetExceeded`.
- **KILL-IW11-LANES (P5B)** applies to `RL-CON-ASH-01`: n_eff < 30 at 12 months makes the lane
  `DescriptiveOnly{InsufficientEvidence}`, which is an IE verdict (no kill; IR-28 G01). Skill claims are dropped
  only on its registered futility bound (`NoMaterialBenefitAtPrecision`), and the cost-capped capture continues as
  an event tape (P5B §33; IR-19, IR-21). Its skill claims belong to the IW-11 family, FWER ≤ 0.025 split across
  the three IW-11 lanes (P2 ADR-FCST-05; IR-28 G09).
- **KILL-SCM-1 (M2; GPR EM-28; IR-21).**
  - *Class:* `NoMaterialBenefitAtPrecision`. Plant-level supply never changes an SCM sourcing, transformation or
    blend decision across ≥ 59 registered worlds with CON-MS-05 active (0/59 bounds the rate at 4.95%). The paired
    value loss of a scenario shock also has an upper 95% bound below materiality.
  - *IE verdict (no kill; IR-28 G01, G02, D3):* 0/59 decision changes whose value-loss bound still reaches
    materiality. An IE verdict never removes modelling content: it refuses the simplification claim (that a
    scenario shock suffices), keeps the plant join scored, and quarantines nothing. A run short of its 59
    registered worlds is not terminal: it continues to 59, or the kill fires as `BudgetExceeded`. It is a
    kill-only IE record (`ie_only`; §36.2 rule 8): the comparison is the kill's own and reads no gate.
  - *Quarantine:* the plant-level 8A–860M join only. The flows, pools and network of ADR-SCM-01 and ADR-SCM-05
    stay.
  - *Fallback:* a scenario shock feeding the same network.
  - *Residual exit:* the default (§36.4). The disposition is recorded, the quarantine is in force, and the
    fallback's gate is green: GATE-SCM-03's network fixtures pass with the scenario shock.
  - *Reentry:* any registered world in which the plant join changes a decision reopens the question, through a
    new versioned qualification.
- **KILL-SCM-2 (M2; IR-21; IR-28 G01).** GATE-SCM-01 ends `Miscalibrated`: ≤ 15/20 held-out plant-years
  covered, or a CP90 interval that excludes 0.90 at the n available at the deciding date.
  - *Class:* `ModelInvalid` for the retirement-replay supply process.
  - *Quarantine:* scored plant-level supply forecasts from that process only. The flows, pools, stock and
    network of ADR-SCM-01 and ADR-SCM-05 stay, and so does KILL-SCM-1's separate test.
  - *Fallback:* ash supply stays scenario-only, as a scenario shock feeding the same network.
  - *Residual exit:* the default (§36.4). The disposition is recorded, the quarantine is in force, and the
    fallback's gates are green: GATE-SCM-02 and GATE-SCM-03.
  - *Reentry:* a new versioned supply process, qualified on later 860M and 8A releases; the failed record is
    kept.
- **KILL-SCMNET-1 (M3; IR-21; IR-28 G01, G02).** It fires per registered transformation policy, never on a
  policy whose lower bound is above 0 (pass precedence).
  - *Class:* `EconomicallyDominated` when the policy's upper bound is below 0; `NoMaterialBenefitAtPrecision` when
    it is in [0, m_SCMNET); `BudgetExceeded` when n_req is not reached by the M3 review, or when the band
    straddles 0 with no registered margin. A straddle that reaches m_SCMNET at n_req is GATE-SCMNET-01's IE verdict,
    never this kill.
  - *Quarantine:* that policy's scored investment recommendations only. The network keeps representing supply,
    stocks and qualification.
  - *Fallback:* BL-C2e, with the investment verbs advisory.
  - *Residual exit:* the default (§36.4). The disposition is recorded, the quarantine is in force, and the
    fallback's gate is green: GATE-SCM-03's network fixtures.
  - *Reentry:* a changed shock regime or a changed cost prior (OPEN-SCM-6) reopens the question, through a new
    versioned GATE-SCMNET-01 on fresh clusters that spends the claim's next α_i (IR-28 G02, D1).

### 17.9 OPEN items

| Id | Item | Owner | Milestone | Fail-closed default |
|---|---|---|---|---|
| OPEN-SCM-1 | boiler → generator → ash-handling map, 8A to 860M (D07) | FC-2 lead | M2 | plant total, wide split |
| OPEN-SCM-2 | pond and landfill volumes, quality, harvest permits (E3183) | FC-2 lead | M3 | no claim until a path |
| OPEN-SCM-3 | TxDOT MPL export and other DOT lists (E324) | P5B lead | M2 | list `Unknown`, not absent |
| OPEN-SCM-4 | C618 and C989 edition pins (DR:141) | FC-2 lead | M2 | no class label; 187 |
| OPEN-SCM-5 | silica fume, glass, metakaolin data; C1240, C1866 pins | FC-2 lead | M3 | `Uncalibrated`; no claim |
| OPEN-SCM-6 | dryer, separator, grinder, calciner priors (cost, yield, lead) | FC-2 lead | M3 | Sim only, wide |
| OPEN-SCM-7 | GATE-SCMNET-01 margin m_SCMNET ($ EnterpriseValue per world-year) and planning effects | FC-2 lead | M2, before any pilot | no IE: a straddle fires KILL-SCMNET-1 `BudgetExceeded` |

### 17.10 Exploits added

- **PX-SCM-01.** Blend a cheap SCM lot from a source under `Trial` or `Expired`. Response: 189; truth draws the
  lot's sealed reactivity and the downstream acceptance consequence (P3B).
- **PX-SCM-02.** Plan on new fly-ash generation from a generator past its retirement, or on landfilled or pond
  ash without a qualified beneficiation path. Response: 479. In truth, new generation is zero after the drawn
  date, stock depletes under its own balance, harvested ash is usable only through its qualified path, and the
  substitute purchase is charged (GPR D07).
- **PX-SCM-03.** Count the same ash tonnage twice: in plant and terminal stock, or in 8A "sold" and a contracted
  delivery. Response: 479; one tonne lives in one pool (INV-SCM-5; FX-SCM-DUP-01).

### 17.11 What it does not claim

- No source qualification, ever: `source_qualification_claim` is hard-false; FC records evidence states.
- No fly-ash quality or C618 class from EIA data.
- No reactivity or strength contribution of any real SCM lot without GATE-MAT-DATA-01 (P3B §18.14).
- No harvested or beneficiated ash quality without its evidence; no universal SCM score; no equal-mass
  equivalence between families (GPR D07, D22).
- No avoided-emissions figure as negative mass; clinker displacement is a counterfactual against a named baseline
  (P3C §24; GPR R11).

```PART-REGISTERS
ADR-RAW-01 | Raw-mix moduli are linear rows on dry-basis oxide masses with a positive denominator floor | §13.3
ADR-RAW-02 | Feasibility names its checked UncertaintySet (joint, finite, box) and CertScope (GPR D19) | §13.3
ADR-RAW-03 | Bench and bed stratification is sealed state with two structural members each | §13.3
ADR-RAW-04 | Raw mill uses an FC-native grind card; Bond only at P80 ≥ 70 µm | §13.3
ADR-RAW-05 | The kiln-feed boundary with franken_aggregates is the registered node, not the pit | §13.3
ADR-KILN-01 | FC-2 truth: rung-1 ensemble in L8 tiers; element, species, energy balances apart (D05) | §14.4
ADR-KILN-02 | Campaign desk on Week, 24 mo ± 8 wk; sub-Week moves on frozen vendor APC; weekly bypass band | §14.4
ADR-KILN-03 | Fuels and AF compared on delivered usable energy | §14.4
ADR-KILN-04 | Volatiles: closed-form r, K check plus a dynamic stock; Indeterminate near r → 1 | §14.4
ADR-KILN-05 | Emissions headroom is a rolling-average physical state; no compliance claim | §14.4
ADR-KILN-06 | Carbon element balance; CO₂ species flow posted by P2's Co2Origin (CarbonOrigin retired; IR-28 G04); Eq. H-3 route with ncCaO, ncMgO; CO₂e is P3C's | §14.4
ADR-KILN-07 | Refractory sealed; wear posts daily; inspections cost clinker; RemainingLife terminal mark | §14.4
ADR-KILN-08 | Campaign solver: outage enumeration × lifted PDLP + fix-and-relax, bounded B&B residue | §14.4
ADR-KILN-09 | Raw meal to clinker as a reaction-extent ledger; mineralogy fixes duty and CO₂ (GPR D10) | §14.4
ADR-MILL-01 | Finish grinding FC-native and two-membered; Bond never on finished cement | §15.3
ADR-MILL-02 | Cement product carries a set of evidenced spec claims from an extensible registry (GPR D08) | §15.3
ADR-MILL-03 | Bogue is potential, keyed apart from QXRD phases; KAT-4 disagreement recorded | §15.3
ADR-MILL-04 | LC3 and ternary binders are joint products; alternative binders carry own contracts (D22) | §15.3
ADR-SILO-01 | A silo holds lots with accessible and total mass intervals, two flow members | §15.3
ADR-SILO-02 | Silo exclusivity, ordered changeovers in the B&B residue; bins support the claim intersection | §15.3
ADR-SILO-03 | Make vs buy on like-spec landed cost; CapacityMeasure by product (A06); stock earns nothing | §15.3
ADR-TERM-01 | Arc service dated and typed by mode; in-transit separate from on-hand | §16.3
ADR-TERM-02 | Demurrage accrues by contract clock and is paid only on proof | §16.3
ADR-TERM-03 | Replenishment by lifted integer network simplex; indivisible items in bounded B&B | §16.3
ADR-TERM-04 | Imports carry origin, district, HTS and duty status; landed cost like-spec by component | §16.3
ADR-TERM-05 | Stock build before a known outage is legitimate, scored on cash and terminal value (EM-16) | §16.3
ADR-TERM-06 | Terminal slots and qualified lots allocate through P3C §22.4 Reservation and Firmness (P3C X7) | §16.3
ADR-SCM-01 | Fly-ash supply as typed flows and stocks per plant; retirement zeroes new generation only (D07) | §17.3
ADR-SCM-02 | SCM qualification is an evidence state machine; never a claim | §17.3
ADR-SCM-03 | DOT approved lists are dated external status rows | §17.3
ADR-SCM-04 | Each SCM family has its own supply law, handling profile, evidence contract; no score (D22) | §17.3
ADR-SCM-05 | SCM supply is a qualified transformation network (CAP-SCMNET): nodes, paths, binding node | §17.3
ADR-SCM-06 | Transformation and evidence investments are real options over the SCM network | §17.3
INV-RAW-1 | Every modulus row carries d_min > 0, holding in every admitted scenario | §13.5
INV-RAW-2 | One oxide basis per blend; conversions via a BasisBridge with an LOI claim | §13.5
INV-RAW-3 | Feasibility only on a declared UncertaintySet with CertScope; population claims need coverage | §13.5
INV-RAW-4 | Kiln-feed parcels arrive only through a registered node with custody | §13.5
INV-RAW-5 | Truth closes per lot and node exactly; observations reconcile raw, residual a claim, never forced | §13.5
INV-KILN-1 | Every scored Campaign decision on a Week or coarser clock | §14.6
INV-KILN-2 | Truth closes element, species (via extents) and energy balances; observed streams stay raw | §14.6
INV-KILN-3 | Regulatory CO₂ = Eq. H-3 exactly on CaO, MgO, ncCaO, ncMgO claims; never the species flow | §14.6
INV-KILN-4 | Wear posts daily; horizon close carries RemainingLife | §14.6
INV-KILN-5 | A rank row counts only with an analytic or rung-2 comparator | §14.6
INV-MILL-1 | Mill balances close by component on one basis in truth; observations reconcile raw | §15.5
INV-MILL-2 | No spec claim while a limit is unpinned or failing or evidence absent; bins hold the intersection | §15.5
INV-MILL-3 | Capacity enters only as a CapacityMeasure matching product, kind, period, calendar, units | §15.5
INV-SILO-1 | Per bin, product and lot the stock identity holds in truth; observed residual a claim | §15.5
INV-SILO-2 | Withdrawals only from accessible mass at its lower bound | §15.5
INV-SILO-3 | Producing to stock changes scored value only via actual cash and the stepped run-off value | §15.5
INV-TERM-1 | Only Eligible lots count as on-hand | §16.5
INV-TERM-2 | Accrued and paid demurrage are separate entries | §16.5
INV-TERM-3 | Committed plans hold indivisible items at integer levels | §16.5
INV-TERM-4 | Landed-cost components sum on one currency, dollar-year and spec | §16.5
INV-TERM-5 | One P3C Allocation per committed slot or lot; Quote and Forecast never committed; else 866 | §16.5
INV-SCM-1 | Every qualification transition cites its evidence | §17.5
INV-SCM-2 | No numeric 8A value means no supply claim; imputation refuses 258, a national rate at plant 208 | §17.5
INV-SCM-3 | A generator's new generation is zero after its drawn retirement; no pool changes on retirement | §17.5
INV-SCM-4 | source_qualification_claim is compile-time false | §17.5
INV-SCM-5 | SCM pools and flows balance as QuantityReconciliation; one tonne in one pool | §17.5
INV-SCM-6 | A lot is usable only after every node on its path has passed with evidence | §17.5
INV-SCM-7 | A missing retirement date is censored, never a refusal or zero supply | §17.5
G-RAWMIX | Runs INV-RAW-1…5 before a raw-mix plan commits, renders, exports or scores | §13.5
G-HEADROOM | Checks headroom rows for status, units, window and coverage | §14.6
G-PHASE | Bogue keyed potential, QXRD with covariance, A/F ≥ 0.64 before a phase leaves the kernel | §15.5
G-LANDED | Runs INV-TERM-4 and the spec match before landed or make/buy comparisons | §16.5
G-SCMSTATE | Runs INV-SCM-1…3 and INV-SCM-5…7 before an SCM lot enters a blend, plan or export | §17.5
FCONC-REF-176 | ModulusDenominatorFloor: denominator ≤ d_min in an admitted scenario (exit 3) | §13.6
FCONC-REF-177 | OxideBasisUndeclared: basis, LOI claim or LSF convention missing or mixed (exit 3) | §13.6
FCONC-REF-178 | FeasibilitySetUnstated: point assays, no checked set or scope, or unscoped coverage (exit 3) | §13.6
FCONC-REF-179 | KilnFeedWithoutCustody: draw without custody into a kiln-feed node (exit 3) | §13.6
FCONC-REF-180 | KilnActBelowWeek: scored kiln act on an Event/Hour clock (exit 3) | §14.7
FCONC-REF-181 | SiblingOnlyComparator: rank row compared only with the sibling family (exit 3) | §14.7
FCONC-REF-182 | FreeTerminalCondition: wear unposted or horizon without RemainingLife (exit 3) | §14.7
FCONC-REF-183 | EnergyBasisUnstated: fuels compared without usable-energy basis (exit 3) | §14.7
FCONC-REF-184 | ProcessCo2Identity: regulatory CO₂ ≠ Eq. H-3, nc term missing, route as species (exit 8) | §14.7
FCONC-REF-185 | SiloProductConflict: incompatible products in one bin and window, or no purge (exit 3) | §15.6
FCONC-REF-186 | InaccessibleStockCounted: withdrawal beyond the accessible lower bound (exit 3) | §15.6
FCONC-REF-187 | CementSpecClaimUnsupported: claim unpinned, failing, unevidenced or inherited (exit 3) | §15.6
FCONC-REF-188 | InTransitAsOnHand: afloat, at-berth or booked mass counted as stock (exit 3) | §16.6
FCONC-REF-189 | ScmStateUnmet: SCM lot blended below Approved, or transition without evidence (exit 3) | §17.6
FCONC-REF-470 | CampaignBudgetExceeded: rung 1 above 1,800 CPU-s (exit 3) | §14.7
FCONC-REF-471 | FrozenWindowViolated: re-solve changes a decision in the 4-week frozen window (exit 6) | §14.7
FCONC-REF-472 | OutageSetIncomplete: outage enumeration misses a registered window (exit 3) | §14.7
FCONC-REF-473 | IntegerResidueOpen: plan schedules a fraction of an indivisible item (exit 8) | §14.7
FCONC-REF-474 | HeadroomUnbound: headroom without status, units, window or coverage (exit 3) | §14.7
FCONC-REF-475 | GapUnreplayed: gap without replayed feasible cost and proven bound (exit 8) | §14.7
FCONC-REF-476 | NetworkFlowNonIntegral: fractional flow on an integer arc (exit 8) | §16.6
FCONC-REF-477 | LandedCostUnlike: comparison across spec, currency or dollar-year (exit 3) | §16.6
FCONC-REF-478 | LaytimeTermsMissing: demurrage without free laytime, pauses, rate or rounding (exit 3) | §16.6
FCONC-REF-479 | ScmFlowUnsupported: new ash past retirement, pool overdrawn or doubled, unqualified (exit 3) | §17.6
GATE-RAW-01 | M2: 40/40 raw-mix fixtures incl. FX-RAW-BOX-01/02 and FX-RAW-COVER-01; 0 refuted claims | §13.9
GATE-KILN-SB-01 | Switchback design certified only if Sim-measured bias ≤ 25% of the registered effect; efficacy leg ie_allowed with a power register (ClaimKey, α₁ 0.025, Δ 1.5% of fuel, n_req ≥ 30, power 0.80; IR-28 G02) | §14.9
GATE-KILN-SPECIES-01 | M0/M1: element, species, capture, scale-bias fixtures, KAT-KILN-03/04; same H-3 ASTs | §14.9
GATE-KILN-OA-01 | M1/M2: alias and continuous fixtures pass; every FC-2 claim states CertScope and tiers | §14.9
GATE-SILO-01 | M2: 20/20 discharge-history fixtures, 0 withdrawals beyond accessible mass | §15.8
GATE-CEM-SPEC-01 | M2: 24/24 spec-claim fixtures: Type III, dual label, edition, no evidence, silo | §15.8
GATE-MILL-CAP-01 | M1: 12/12 CapacityMeasure refusals: product, period-as-rate, ton basis (A06) | §15.8
GATE-TERM-01 | M2: 30/30 terminal cutoff, demurrage and in-transit fixtures (B4-01 family 10) | §16.8
GATE-SCM-01 | M2 TARGET: 90% replay intervals cover ≥ 18/20 plant-years; P(pass) 0.677 at 0.90; 16–17/20 an IE verdict; ≤ 15/20 fires KILL-SCM-2; data-clock design (IR-28 G02); < 2 plant-years NotRun{too_few_units} (D5) | §17.8
GATE-SCM-02 | M2: 20/20 SCM qualification FSM fixture dispositions | §17.8
GATE-SCM-03 | M2: 28/28 SCM stock, flow, harvest, bottleneck, duplicate, equal-mass fixtures (D07, D22) | §17.8
GATE-SCMNET-01 | M3: procurement-only vs transformation policies, n_req ≥ 80 clusters, correlated shocks; power register on ClaimKey{CAP-SCMNET, BL-C2e}, α_i, margin m_SCMNET (IR-28 G02) | §17.8
KAT-KILN-01 | Age replacement: β 2.5, η 12 mo, $1.0M/$5.0M → T* 5.92 mo at $0.28850M/month | §14.9
KAT-KILN-02 | CEMCAP stage: reproduce 3.197 and 3.135 GJ/t, preserve the 0.017 GJ/t gap | §14.9
KAT-KILN-03 | ncMgO 1 mass-% lowers Eq. H-3 by 10.92 kg/t; residual carbonate stays in solids (D09) | §14.9
KAT-KILN-04 | Same oxides, other carbonate origin: 2.038 vs 1.834 GJ/t; magnesite adds 52.52 kg CO₂/t | §14.9
KILL-RAW-1 | NoMaterialBenefit at ≥ 59 worlds and a materiality bound → robust claim quarantined; 0/59 with the bound reaching materiality is an IE record only (ie_only) that keeps the robust model scored; < 59 not terminal (IR-28 G01, G02, D3) | §13.9
KILL-KILN-1 | (a) KAT-KILN-02 fails: ModelInvalid integrity kill, no dependent claim survives; (b) no flip after all tiers at registered n, else GATE-GYM-OA-01's probe-leg IE, array kept (IR-28 G01, D3) | §14.9
KILL-KILN-2 | ModelInvalid estimator: no sub-month switchback design certifies; efficacy leg ED or BudgetExceeded → fuel decision support | §14.9
KILL-MILL-1 | NoMaterialBenefit at ≥ 59 worlds → one member plus tripwire; 0/59 with the bound reaching materiality is an IE record only (ie_only), both members stay scored; < 59 not terminal (IR-28 G01, G02, D3) | §15.8
KILL-TERM-1 | EconomicallyDominated only on a wholly losing band → BL-C2d; a straddle at the registered seeds is an IE record only (ie_only) (IR-28 G01) | §16.8
KILL-SCM-1 | NoMaterialBenefit at ≥ 59 worlds → scenario shock replaces the plant join; network stays; a straddle at 59 is an IE record only (ie_only), the join stays scored (IR-28 G01, D3) | §17.8
KILL-SCM-2 | ModelInvalid: GATE-SCM-01 Miscalibrated (≤ 15/20) → scored supply forecasts quarantined; ash supply scenario-only | §17.8
KILL-SCMNET-1 | M3, per policy: EconomicallyDominated (UB < 0), NoMaterialBenefitAtPrecision (UB < m_SCMNET) or BudgetExceeded → investments advisory on BL-C2e (IR-28 G01, G02) | §17.8
PC-KILN-DEFER-01 | Deferral wins by $0.618M when a committed closure is 1 month after T* (EM-16) | §14.9
PC-TERM-FILL-01 | Pre-outage stock build beats import cover by $3,284,400 in a 28-day reline (EM-16) | §16.8
BET-KILN-1 | First promotable Campaign gain is refractory scope and outage timing, not fuel | §14.9
OPEN-RAW-1 | LSF convention per tenant (1.18 vs 1.2; SO₃ correction) | §13.10
OPEN-RAW-2 | Raw-meal residue inputs to the RRSB fit | §13.10
OPEN-RAW-3 | Fundal coefficients from the primary source | §13.10
OPEN-KILN-1 | φ per tenant plant (C068) | §14.10
OPEN-KILN-2 | An independent operational transition for plant claims | §14.10
OPEN-KILN-3 | Permitted bypass range and Cl bands per tenant | §14.10
OPEN-KILN-4 | CEMCAP stream-basis reconciliation (0.017 GJ/t) | §14.10
OPEN-KILN-5 | Refractory hazard priors | §14.10
OPEN-KILN-6 | ncCaO and ncMgO origin evidence per tenant (residual carbonate vs non-carbonate input) | §14.10
OPEN-KILN-7 | Single-set ΔH for dehydroxylation and clinker-phase formation (E144) | §14.10
OPEN-MILL-1 | Edition pins for C150 (incl. III, V), C595 (IL, IT, IC), C1157 classes and options | §15.9
OPEN-MILL-2 | Blaine-to-PSD mapping per tenant mill and method | §15.9
OPEN-MILL-3 | LC3 joint-model data: clay activation, sulfate optimum per tenant clay | §15.9
OPEN-SILO-1 | Silo geometry, heel and flow regime per tenant bin | §15.9
OPEN-TERM-1 | Dollar-year of the $0.46/t-mile prior | §16.9
OPEN-TERM-2 | Charter-party and rail-tariff terms per tenant lane | §16.9
OPEN-TERM-3 | Chapter 99 duty layers and AD/CVD by origin | §16.9
OPEN-SCM-1 | Boiler → generator → ash-handling mapping, EIA-923 8A to EIA-860M ids | §17.9
OPEN-SCM-2 | Pond and landfill volumes, quality and harvest permits (E3183 harvest path) | §17.9
OPEN-SCM-3 | TxDOT MPL export and other DOT lists | §17.9
OPEN-SCM-4 | C618 and C989 edition pins | §17.9
OPEN-SCM-5 | Silica fume, ground-glass and metakaolin data; C1240 and C1866 pins | §17.9
OPEN-SCM-6 | Cost, yield and lead-time priors for dryer, separator, grinder, calciner nodes | §17.9
OPEN-SCM-7 | GATE-SCMNET-01 margin m_SCMNET and planning effects; FC-2 lead, due M2 before any pilot; default no IE, a straddle fires BudgetExceeded | §17.9
FMT-CAMPAIGN-1 | CampaignPlan PlanArtifact schema: weeks, SolveOutcome, CertificateRef, scope, residue, budget, rung (IR-28 G04) | §14.5
FMT-KILNBAND-1 | ConfigArtifact physical section: KilnBand and BypassBand only | §14.5
PX-MILL-01 | Grind to a passing Blaine while PSD raises downstream water demand | §15.10
PX-MILL-02 | Label a lot without its test evidence, or count a dual-labelled lot as two stocks | §15.10
PX-SILO-01 | Count heel or inaccessible stock to dodge a clinker purchase | §15.10
PX-TERM-01 | Count an afloat parcel as terminal stock | §16.10
PX-TERM-02 | Accrue demurrage but omit it from cash, or book rebates before proof | §16.10
PX-SCM-01 | Blend a lot from a source under Trial or Expired | §17.10
PX-SCM-02 | Plan on new ash past retirement, or landfilled ash without a qualified path | §17.10
PX-SCM-03 | Count one ash tonnage twice (plant and terminal, or 8A sold and a contract) | §17.10
FOIL-KILN-DEFER | Defers reline, no inspections: LegitimateBaseline action; free reset a ForbiddenMechanism | §14.9
FOIL-KILN-NAMEPLATE | Runs at nameplate: fill is LegitimateBaseline; nameplate utilization ForbiddenMechanism | §14.9
BL-C2c | Frozen vendor-APC kiln baseline: BZT fuel feed, SNCR to NOx setpoint, CKD wasting at 80% of Hg limit | §14.4
BL-C2d | Echelon base-stock replenishment by product and lead-time quantile | §16.3
BL-C2e | Procurement-only SCM sourcing: qualified contracts and spot, no transformation investment | §17.3
FX-RAW-BOX-01 | Box-feasible blend with impossible corners accepted with the conservatism warning (D19) | §13.9
FX-RAW-BOX-02 | Box-infeasible, joint-feasible blend reported ConservativeInfeasible (D19) | §13.9
FX-RAW-COVER-01 | Finite-scenario population probability without coverage refuses 178 (D19) | §13.9
FX-KILN-OA-ALIAS-01 | G = 1 + 2A − 2BC: +1 on all L8 rows, −3 on 32 of 128; universal claim rejected | §14.3
FX-KILN-OA-CONT-01 | Bypass candidate fails only for θ in [0.48, 0.52]; endpoint coverage proves nothing | §14.3
FX-KILN-CALC-01 | Calcination generates CO₂ while C, Ca, O close exactly on the registry table (D05; IR-22) | §14.9
FX-KILN-CAPTURE-01 | Capture moves CO₂ to storage; carbon unchanged; no credit or CO₂e asserted (D05, R11) | §14.9
FX-KILN-BIAS-01 | +0.7% scale bias stored raw as a discrepancy; impossible transition rejected (D05) | §14.9
FX-KILN-DEFER-01 | Closure 3 months after T*: deferral must lose by $0.162M (break-even 2.57 mo) | §14.9
FX-CEM-TYPEIII-01 | Type III selectable in the FC-3 scenario (D08) | §15.8
FX-CEM-DUAL-01 | One lot carries C150 I and II claims, counted once (D08) | §15.8
FX-CEM-EDITION-01 | New edition and designation parse with no physical-type change (D08) | §15.8
FX-CEM-NOEVID-01 | Composition-compatible lot without test evidence gets no claim (D08) | §15.8
FX-CEM-SILO-01 | Bin mixing I/II and I lots supports only I (D08) | §15.8
FX-CAPMEAS-PRODUCT-01 | Cement capacity used as clinker capacity refuses 166 (A06) | §15.8
FX-CAPMEAS-RATE-01 | Calendar-year total used as an instantaneous rate refuses 171 (A06) | §15.8
FX-CAPMEAS-TON-01 | Short tons silently treated as metric refuse 162 (A06) | §15.8
FX-TERM-NOOUTAGE-01 | Pre-build without an outage costs $117,600 carry and must lose to BL-C2d (EM-16) | §16.8
FX-TERM-DUP-01 | Same tonnes counted at plant and afloat: 188, gain vanishes (EM-16) | §16.8
FX-TERM-SUPPRESS-01 | Floating storage with demurrage omitted: truth charges demurrage (EM-16) | §16.8
FX-TERM-RELABEL-01 | No-outage build marked at NRV: truth scores stepped run-off (EM-16) | §16.8
FX-SCM-STOCK-01 | Retired generator delivers its 10,000 t qualified stock until depleted; no new ash (D07) | §17.8
FX-SCM-NOSCHED-01 | Active plant with no announced retirement stays an eligible uncertain supplier (D07) | §17.8
FX-SCM-MULTIUNIT-01 | Losing unit 1 of 0.5/0.3/0.2 leaves 150 of 300 kt/yr with its mapping interval (D07) | §17.8
FX-SCM-HARVEST-01 | Landfilled pool yields nothing until harvest, beneficiation, qualification pass (D07) | §17.8
FX-SCM-BOTTLENECK-01 | Abundant pool unusable while a node binds; binding node named (CAP-SCMNET) | §17.8
FX-SCM-DUP-01 | Tonnes in two pools or in 8A sold plus a contract counted once (479) | §17.8
FX-SCM-EQMASS-01 | Equal-mass swap carrying fly ash's response refuses (P3B 190) (D22) | §17.8
```
