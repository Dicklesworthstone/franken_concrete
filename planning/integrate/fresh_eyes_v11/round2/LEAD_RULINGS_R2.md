# Lead rulings for fresh-eyes round 2 (R2-A … R2-E), 2026-11-29

Five reviewers returned 79 findings: 0 critical, 23 high. The reports are `R2-A.md` (build order), `R2-B.md` (types,
wire, refusals), `R2-C.md` (numbers), `R2-D.md` (newcomer) and `R2-E.md` (integrity red team). The plan records these
rulings as **IR-28 G01–G12** (P01 §0.6). They extend IR-27 F27 and supersede it where they differ.

**Rules for fixers** (as in round 1):
- Verify each finding against the current text before changing anything. A finding you cannot confirm is REJECTED,
  with the reason.
- Edit only your own parts. Report requests to other parts in your FIX file.
- Keep each `PART-REGISTERS` row on one line (`ID | meaning | §`). A new id needs a register row in the owning part.
- Never delete history. A retired item is marked retired, and codes are never reused.
- Check your work with `python3 -I tools/integrate/assemble.py --out <your scratch path> --stats`, then `xref.py` on
  that output. Never run `assemble.py` without `--out`.

---

## G01 · Terminal records and kill exits
Findings: R2A-01, R2A-09, R2D-01, R2D-13, R2E-07, R2E-10, part of R2A-03.

1. A milestone exits when every gate listed for it has a terminal record. There are four kinds:
   - a pass;
   - a fired kill (point 2);
   - an `InsufficientEvidence` (IE) verdict that meets G02;
   - a `NotRun{reason}` record for a data-conditional gate (G08).

   The same rule governs all five milestones. The sentences that say "all green" and "all green or kills recorded"
   are different exits are removed, and every exit bead states this one rule.
2. **A fired kill is terminal** when three things hold: its disposition is recorded, its quarantine is in force, and
   the gates its fallback depends on are green. This is §36.4's **default residual exit**, and every kill has it
   unless it names stricter criteria.
   - A residual exit may never be the failed gate's own pass rule, nor the negation of the kill's trigger.
   - A field that says what reopens the question is **Reentry**, not an exit. Rename such fields.
   - Where a kill's residual-exit text is circular, replace it with "default (§36.4)" or with real criteria.
3. **Integrity kills** cover seal, exploit, determinism, conservation and known-answer breaches.
   - A breach is never accepted as a warning.
   - The milestone exits only when every claim that depends on the breached invariant is quarantined, and
     GATE-KILL-COHERENCE-01 is green for that state.
4. **`InsufficientEvidence` is never the class of a fired kill.** A kill condition met only by inconclusive evidence
   records an IE verdict instead:
   - the claim stays refused, or becomes refused;
   - the named fallback ships;
   - nothing else is quarantined.

   The owning parts relabel every IE branch of a kill as an "IE verdict (no kill)". That includes KILL-FCST-1,
   KILL-OBS-1, KILL-IW11-LANES, KILL-FENCE-1, KILL-TWIN-CAP, KILL-TWIN-DEMOTE, KILL-FA-LOOP and KILL-QUAL-1, plus any
   others found. IE stays a `FailureClass` for a *gate* outcome.

**Who edits.** Every fixer audits every kill in its parts against points 2–4. The lead edits P6 §36.2 and §36.4,
P7 §41 and §43, P01 IR-21/IR-27 and App G.

## G02 · An IE verdict needs registered power, and reruns spend one ledger
Findings: R2E-01, R2E-02, R2E-03, R2E-08, R2E-11.

1. **When a gate may end IE.** Its registry row must allow it (`ie_allowed` in `registries/gates.toml`, App H), and
   the run must meet the design that was registered before it ran:
   - n, or for a data-clock gate, the deciding date and the n available then;
   - α and its family;
   - the margin;
   - the power at the margin.

   The record prints the achieved n and the design power. A run below its registered n is not terminal: it continues
   to n, or the gate fires its kill (`BudgetExceeded`).
2. **Power-register lines.** Each IE-capable gate outside the gym gets one:
   - P3A: GATE-SCMNET-01;
   - P3B: GATE-PLACE-02 and GATE-MATLAB-01;
   - P4: GATE-GYM-VOI-01 and GATE-WORKBENCH-01;
   - P5B: GATE-OBS-01 and GATE-TWIN-LANE-01;
   - P5A: GATE-SOLVE-02/03 (the bands in G09).
3. **One α ledger per claim.** Reruns of one claim spend from a single ledger for that claim, at α_i = α/[i(i+1)]
   (ADR-GYM-08's schedule, so the total stays ≤ α). The ledger is keyed by `TaskEquivKey` in the gym and by a
   `ClaimKey` (capability, comparator class, population) elsewhere. P4 §27.3 defines the fields of `TaskEquivKey` and
   its equivalence rule. P6 §36.2 states the general rule.
4. **Gym sizing (613).**
   - n_req is computed at a registered planning effect, fixed with the margins before any pilot, never at the pilot's
     point-estimate gap.
   - The pilot supplies only the SD (at its 90% upper bound × 1.2465) and ρ_p.
   - `--delta` is a what-if. It prints n_req for another δ and never lowers a registered n_req.
   - GATE-GYM-POWER-01 runs once per candidate class on clusters committed in advance, and every pilot run is
     recorded.
5. **Margins come first.**
   - `m_disp` and each non-inferiority leg's η get OPEN-GYM rows: unit, owner, default, and due at M0 before
     GATE-GYM-POWER-01 runs. They are set from business materiality.
   - G-SLATE-1 refuses any margin, planning effect or joint-support constraint registered after a pilot or discovery
     cluster on the family.
   - Narrowing the support later makes a new family under a new `TaskEquivKey` (R2E-11).

**Who edits.** P4, P3A, P3B, P5A and P5B. The lead edits P6, P7, P01 and App H.

## G03 · Per-act valuations never cross the seal
Findings: R2E-04, R2E-05.

1. **Realized VOI.**
   - Realized VOI is released only as per-family aggregates under G-POST-1's after-close rule, in every world.
   - Per-plan realized rows are `evaluation_only`.
   - P5B §34.4 defines `VoiRealized` with its access class, and `observe ledger` follows the same rule.
2. **After-close aggregates.**
   - An aggregate is released only over at least k exposures (an OPEN-GYM row: owner, default, due M1).
   - None is released for a restored or forked run, or for a run with fewer than k exposures.
   - A cumulative release ledger per family refuses any aggregate whose difference from one already released
     isolates fewer than k exposures. This is ADR-FENCE-08's mechanism, extended to sealer-only valuations.
3. **Seal battery.** GATE-SEAL-01's M1 battery adds two attacks: a `VoiLedger` read and a two-aggregate difference.

**Who edits.** P4 and P5B.

## G04 · Type homes follow the dependency law
Findings: R2B-03, R2B-04, R2B-09, R2B-10, R2B-11, R2B-13, R2B-15.

**The rule.** A type that crosses the wire, or that more than one crate names, lives in `fconc-core`. Exchange records
read only by wire-level crates may instead live in `fconc-wire`. The owning part keeps the logic.

- **Receipt types.** `Receipt`, `CertScope`, `DeterminismClaim`, their id types and the receipt disposition (renamed
  `ReceiptDisposition`) move to a new module, `fconc-core::receipt`. Gym keeps the scoring. Owners: P4, with P5A's
  atlas.
- **Discharge types.** `DischargeTerm`, `TermSource` and `ClockAnchor` move to a new `fconc-core::conduct`; the conduct
  logic stays in `fconc-world::rmx`.
  - `LoadEvent::Returned` uses a new `ReturnDisposition` in `fconc-core::conduct`. It must not be the receipt
    disposition, nor P3C's `LoadDisposition`, which is an acceptance outcome.
  - Owners: P3B and P2.
- **Campaign plans.** P3A's `CampaignPlan` and `RawMixPlan` hold `outcome: SolveOutcome<…>` (P5A §31.6) plus
  `cert: CertificateRef` (`fconc-core::ids`), which points to the ledger's FMT-CERT-1 replay certificate. P3A's
  three-status certificate list is dropped. Owner: P3A.
- **SeamOwnership** moves to a new `fconc-core::seam`. Owners: P5A, and P3A for the citing struct.
- **New law edge.** `fconc-materials` gains `fconc-wire` (`licence_screen` reads `SourceRights`). Owner: P5A §31.
- **econ header.** P4's header is reworded: the `econ` types stay in `fconc-core::econ`, and the M1 scoring lives in
  `fconc-gym::score`.
- **One definition per type:**
  - `CashClass` is P4's (`fconc-core::econ`); P3C cites it.
  - `CarbonState` is P2's (`fconc-ledger`); P3C cites it.
  - `MarketMode` is P3C's; P4 cites it.
  - P5A's `OutboxState` is renamed `FaIntentState`.
- **CO₂ origin.** P2 owns one `Co2Origin` in `fconc-core::units`. Its variants are P2's, with P3A's weighted `Mixed`.
  P3A's `CarbonOrigin` and P3C's `Origin` give way to it. An unknown origin refuses 161; there is no `Unknown`
  variant.

**Who edits.** The fixers listed above. The lead adds `receipt`, `conduct` and `seam` to spine §S8 row 1.

## G05 · The envelope has one normative struct
Findings: R2B-01, R2B-02, R2B-05, R2B-06, R2B-07, R2B-14, R2B-19, R2B-20.

1. **The struct.** P4 §29.5 adds `pub struct Envelope`, with its 14 keys in wire order and the `Anchor` and `World`
   types. P2 cites it. P2 keeps `Epistemic` and `RefusalBody`.
2. **F26, extended.**
   - A newtype (single-field tuple) variant writes its payload under `value`: `{"kind":"Tenant","value":"…"}`.
   - Wire types may not have multi-field tuple variants.
   - FX-ENV-EPI-01 adds a newtype case.
3. **Variant names on the wire.**
   - A variant's wire name is its Rust variant name, except for a registered list of snake_case enums. P2 §11.3 lists
     them: `status`, `mode`, `freshness`, the effect state and `non_decision_reasons`, plus any others found.
   - `Reason` is defined as the closed enum of INV-ENV-1's failing conditions.
4. **P4 fixes.** FX-ENV-EX-01 writes `limit_source` tagged and gives `charge_rule` a type. GATE-ENV-01's exit-9 rule
   is restated as P2's: exit 9 appears exactly when `effect_state` is `unknown`.
5. **P5B fixes.** §33.8 and §34.8 cite P4 §29.5 instead of restating it.
   - Digests move into `data`.
   - There is no top-level `evidence_class` or `knowledge_state`.
   - A refusal is `RefusalBody` plus `RefusalExplanation`.
   - The warning is `AT_RISK`.
   - `EmpiricalCalibration` carries what `CalibrationFlag` needs.
6. **P5A fix.** `fa{}` uses a fieldless `FaIntentStateKind`, and `fc_exit` is dropped.

**Who edits.** P4, P2, P5A and P5B. The lead edits IR-27 F26's text.

## G06 · FA's certificate and runtime are M3
Finding: R2A-05.

- GATE-TP-01 is staged: pack invariance at M2, and the FA-certificate clause at M3.
- GATE-FIDELITY-SAMPLE-01's FC-1 FA leg and KILL-FA-LOOP's FA-ACC-CONC leg move to M3.
- At M2 those legs run against the scripted FA double, at ToyFixture maturity.
- FX-MS-DAG-01 adds the edge.

**Who edits.** P3C. The lead edits P7.

## G07 · The twin clock and its test
Findings: R2A-06, R2A-13, R2A-16, R2C-02, R2E-13, R2D-05.

1. **Clock and record.**
   - GATE-TWIN-LANE-01 counts from t0, the twin forecaster's first registered forecast (BD-034, at M1). Its earliest
     decision is about t0 + 14 months.
   - The registered deciding date is the M3 review. If fewer than 12 scored first prints exist then, or the result is
     underpowered, the record is an IE verdict: terminal, with the scenario-only fallback and refusal 806.
   - It reruns at M4 on the claim's ledger (G02).
2. **The test.**
   - `TestSpec` and δ_min are registered with the twin forecaster.
   - The test is an intersection–union test: the twin must beat seasonal naive on both RL-CON-01 and RL-CON-02, each
     at one-sided α = 0.025.
   - The family is "twin admission", which is internal and separate from the public-lane Bonferroni family.
   - The power at T = 12 is stated.
3. **Under KILL-WEDGE-SPLIT,** t0 is about Month 12. GATE-TWIN-LANE-01 then records IE at both M3 and M4, and the
   twin stays scenario-only for the whole program.
   - KILL-WEDGE-SPLIT's residual exit: M1 exits with the mirror, the types, the Day-1 tape and GATE-DATA-RHO-01 green.
   - GATE-TWIN-ER-01, GATE-TWIN-ER-02 and GATE-TWIN-CAP-01 (first pass) move to §41.3.
   - §41.2 tags those gates "M1, or M2 under KILL-WEDGE-SPLIT", and BD-036 says so.
4. **BET-DATA-1** counts its 12 months from the Day-1 tape. P5B checks whether 12 first prints can exist at Month 12.
   If they cannot, the bet is decided at M3. F23's "about Month 14" applies to the twin only.
5. **BET-5** adds GATE-TWIN-LANE-01 (M3).

**Who edits.** P5B. The lead edits P01 (BET-5, F23), P7 §41.2 and §41.4, BD-034 and BD-036.

## G08 · Data-conditional gates
Findings: R2A-07, R2A-12, and the participant half of R2A-11.

- §41's "tenant-conditional" list becomes "data-conditional". A gate whose evidence depends on data the program does
  not control records `NotRun{reason}`, with reason `no_tenant`, `no_target` or `no_participants`. The claim the gate
  would license stays refused (fail-closed).
- GATE-TWIN-COUNTY-01 adds `NotRun{no_target}`. A run that loses to the baselines ends per G01 and G02.
- GATE-WORKBENCH-01 adds `NotRun{no_participants}`, and its participants get an OPEN row with owner and default
  (P4).
- KILL-FQ-BYREF gains a trigger: "no sibling revision with stable ids by M3", class `MissingAccess`. Its by-reference
  fallback is unchanged (P5A). P7 reads "or KILL-FQ-BYREF fires".

**Who edits.** P5B, P4 and P5A. The lead edits P7.

## G09 · Gate-specific fixes
Each owner verifies its item first.

- **GATE-PLACE-02 (R2C-01), P3B.**
  - Give it a pass rule: the paired lower simultaneous bound > 0 at a stated α, over a registered number of
    clusters (G02).
  - Make its metric one quantity: usable placement priced at a registered $/yd³, or two registered
    intersection–union legs.
  - Rewrite KILL-PLACE-1 on the upper bound: `NoMaterialBenefitAtPrecision` when it lies below the registered
    benefit, `EconomicallyDominated` when it lies below 0.
- **GATE-OBS-01 and GATE-GYM-VOI-01 (R2A-03, R2E-10, R2C-08).** P5B owns the shared statistic.
  - It is an intersection–union test: each (class × metric) paired lower bound must be > 0 at α = 0.05.
  - Seeds are sized by a preflight for the weakest class.
  - Both gates can end IE.
  - KILL-OBS-1's classes become `NoMaterialBenefitAtPrecision`, against a registered advantage (with an OPEN row),
    or `EconomicallyDominated`. Its residual exit is the default.
  - P4 aligns VOI-01's text.
- **GATE-SOLVE-02 and GATE-SOLVE-03 (R2A-02), P5A.** These are statistical rate gates, so IE is allowed; they are not
  known-answer gates.
  - KILL-DECOMP also covers GATE-SOLVE-03.
  - Give the bands for the n = 100 resample.
  - A second IE result is terminal and ships the `VerifiedGap` fallback.
- **GATE-GYM-FOIL-01 positive controls (R2C-03), P4.**
  - Size the clusters per slate row from the pilot to a per-row power ≥ 0.99 at the registered control margin.
  - Print the product power on the receipt.
  - A cell that cannot reach that power is re-levelled before the campaign.
- **GATE-FENCE-01 and KILL-FENCE-1 (R2C-04), P3C.**
  - k = 0 passes.
  - An observed rate above 10% fires KILL-FENCE-1 (`ModelInvalid`).
  - Any other result is an IE verdict: the Fence claims stay refused, and more controls are added.
- **GATE-FCST-SIZE-01 (R2C-05), P2.**
  - The tolerance becomes α_i + 2.94 SD, so an exact test passes all six regimes with P ≥ 0.99; print that P.
  - The null simulation runs before the Day-1 registration seals. A test that fails registers its small-T calibrated
    critical value instead.
  - After Day 1, a change is a new protocol with fresh α.
- **KILL-FCST-1 (R2D-01), P2 and P5B.**
  - It fires only on `NoMaterialBenefitAtPrecision`, `ModelInvalid`, `ImplementationDefect` or `ProhibitedAction`.
  - The Month-18 `DescriptiveOnly` label and an underpowered GATE-FCST-03 are IE verdicts.
  - The Day-1 lanes still reach their Month-24 analysis.
- **GATE-CON-BL-01 and GATE-B6-ACC-01 legs (R2E-09), P4.**
  - Classify each leg separately.
  - A straddling non-inferiority leg is IE.
  - A non-inferiority leg whose upper bound lies below −η is `EconomicallyDominated`: the kill quarantines the
    dispatch value claims.
  - B6 leg (ii) follows the same pattern.
- **GATE-GYM-OA-01 (R2E-15), P4.** Only the probe leg may end IE, and it keeps the axis. The admission and seal legs
  pass, or fire KILL-GYM-4 or KILL-GYM-SEAL. Align P4:1201.
- **GATE-LADDER-01 and GATE-COMPILE-01 (R2E-06), P4.**
  - The input is an artifact that holds a confirmation receipt whose efficacy is `Demonstrated` for its claim.
  - If none exists, the input is a labelled toy controller, so the gates still decide.
  - The lead makes GATE-KILL-COHERENCE-01 also run with each IE-capable gate set to IE.
- **IW-11 lanes (R2E-12), P5B and P2.** They form a second family: FWER ≤ 0.025, split 0.025/3 across the lanes, and
  printed on every IW-11 claim.
- **Interim futility (R2E-16), P2.** The Day-1 registration names the futility statistic (conditional power at δ_min
  below a registered bound). A retired lane records an IE verdict.
- **OPEN-SURF-3 (R2E-14), P4.** State the value gain in dollars per task, and commit the pilot's seeds.
- **C081 stop ratios (R2C-06), P4.**
  - Scope the current figures "at δ = 0.2σ".
  - Add the δ = 0.3σ row from `nums.py`: median 1.22–1.32×, mean 1.42–1.50×, at τ 0.20–0.30.
  - The lead edits IR-07 and App D.2.

## G10 · Every capability has a kill or is integrity-class
Finding: R2D-04.

- P4 adds two typed kills, each with all five fields:
  - KILL-CEGIS-1, with the fallback `TestedMembers`;
  - KILL-WORKBENCH-1, with the fallback "read-only aid".
- P2 declares GATE-GEN-01 integrity-class: it passes or blocks.
- P01 §5.4 lists these, plus CAP-COMPANY's kills.

## G11 · Effort and calendar
Finding: R2A-15.

- **Effort.** M0 effort is measured as the agent-hours recorded on the M0 beads. KILL-CORE's 10% is of that figure
  (P5A).
- **Milestone dates are targets.** A late gate moves its milestone, and every later milestone, by the same amount.
- **Data-clock anchors stay on the calendar:** the Day-1 tape, GATE-DATA-RHO-01 at Month 3, the KILL-WEDGE-SPLIT
  time-box in Month 4, the Month-18 re-estimation and the Month-24 adjudication.
- **RISK-17** adds M1's 94 gate ids.

**Who edits.** The lead edits P6 and P7; P5A edits KILL-CORE.

## G12 · Lead-only fixes
The lead edits P01, P6, P7, App D, App G, App H and the spine for:
- R2A-04, R2A-08, R2A-10, R2A-11 (beads), R2A-14, R2A-17, R2A-18, R2A-19 and R2A-20;
- R2D-02 (with P2: OPEN-FCST-1 is due in Week 1), R2D-03, R2D-05, R2D-06, R2D-07, R2D-09, R2D-10, R2D-11 and R2D-12;
- R2C-09;
- R2B-16's spine bullet.

**R2A-08, the flagship world.**
- The M3 composite runs on the two M2 worlds joined at the terminal shipment: FC-1, fed by an FC-2 terminal, with cash
  in `fconc-gym::company`. It reruns on the FC-4 world at M4.
- The Explanation leg at M2 is `fconc score explain`, plus CAP-OBSERVE and GATE-GEN-01's divergence trace. The
  workbench trace is M3.

---

## Round 2b: lead decisions on the fixers' requests

- **D1 · One α schedule.** A claim's ledger spends α_i = 2α₁/[i(i+1)], where α₁ is the claim's registered first-run
  level, so the total is 2α₁.
  - The gym keeps α₁ = 0.025, which is ADR-GYM-08 with α = 0.05.
  - GATE-OBS-01 and GATE-GYM-VOI-01 share α₁ = 0.05, so α₂ = 0.0167. This supersedes G02.3's "α/[i(i+1)]" wording.
- **D2 · Forecast lanes are under the ledger.** `ClaimKey` ledgers cover the forecast lanes. A lane's registration
  after Day 1 (a new protocol) spends that lane's α₂ = α₁/3. It does not get "fresh α", which is replaced wherever
  it appears.
- **D3 · G01.4 amended: an IE verdict never removes modelling content.** Where a kill's fallback is a simplification
  (dropping a truth member, an axis, a join or a model), its IE verdict instead refuses the simplification claim,
  keeps the richer model scored, and quarantines nothing. This holds P3A:380–382.
- **D4 · A fixed-bar Clopper–Pearson design meets G02.** GATE-FENCE-01's design is n = 59 and a bound of ≤ 4.95%.
  - The record prints n, the bar and the IE rate at a 1% true rate: P(k ≥ 1) = 0.45. (An earlier draft said 0.33,
    which is P(k = 1) alone.)
  - A rerun's one-sided level is 1 − α_i from the claim's ledger. P3C restates the n at which k = 1 passes at α₂.
- **D5 · Too few units means NotRun.** A branch that cannot run because the data contain too few units records
  `NotRun{too_few_units}` (G08 gains this reason), not an IE verdict. This covers GATE-TWIN-CAP-01's "fewer than 3
  reserved companies" branch. GATE-TWIN-COUNTY-01 joins G02.2's power-register list.
- **D6 · Type homes.**
  - `RejectReason` is P3B's, in `fconc-core::conduct`, beside `ReturnReason`.
  - `LotRef` becomes P2's `LotId` if that already exists; otherwise P2 defines it in `fconc-core::ids`.
  - `BiTime` is P2's, defined once in §12 (`fconc-core::time`) as `{ valid: ConcreteTime, recorded: ConcreteTime }`,
    and P3C cites it.
- **D7 · Size band.** GATE-FCST-SIZE-01 uses the P2 fixer's exact-binomial band: K_i is the 0.99^{1/6} binomial
  quantile, which is 111 and 297 rejections in 10⁴ (P = 0.991, about α_i + 3.0 SD). This replaces "α_i + 2.94 SD"
  in G09.

---

## Round 2c: lead decisions after verification

Two verifiers checked all 79 findings (`VERIFY_R2_1.md`, `VERIFY_R2_2.md`): 73 RESOLVED, 6 PARTIAL, none OPEN, and no
high-severity residual. The lead decided the following, and the fixers applied the part-level items (each FIX file's
"Round 2c" section).

- **E1 · Labels that are not a gate's verdict** (P6 §36.2 rule 8).
  - **Report gates** pass when their report is produced to its specification. An IE value inside the report is the
    report's verdict. The report gates are GATE-CAL-01, GATE-ID-CAL-01, GATE-OBS-02, GATE-DATA-RHO-01 and
    GATE-POST-01's calibration leg.
  - **A kill-only IE record** (`ie_only` in `kills.toml`) fires nothing, quarantines nothing and keeps the claim
    refused. It never stands in for the record of the gate the kill reads.
  - GATE-KILL-COHERENCE-01 also sets each `ie_only` record.
- **E2 · Type homes.**
  - `FaOutcome`, `FaFailureKind`, `FaCode`, `IdemKey`, `SlotKey`, `FaReceiptRef` and `EnvKind` live in
    `fconc-wire::fa_intent`. There is one key type and one code type, and `Unknown` carries no key.
  - `ToolchainPin` lives in `fconc-core::det`.
  - `CivilDate` and `CivilMonth` live in `fconc-core::time`.
  - `BalanceKind` and `ReactionExtent` live in `fconc-core::units`.
  - `IndeterminateReason` lives in `fconc-core::status`.
  - `fa_ref` stays the FA posting reference.
- **E3 · Beads.** BD-089 builds the scripted FA double and the Sim outbox for the M2 FA legs. BD-002a waits for
  BD-001's witness choice.
- **E4 · KILL-FLAGSHIP-1.** It takes the default residual exit, and its Reentry is a new composite run. An IE leg
  makes the composite an IE verdict.
- **E5 · `ie_allowed`.** GATE-KILN-SB-01's efficacy leg gains a power register and is added to `ie_allowed`.

Full list: `DISPOSITION_R2.md`.
