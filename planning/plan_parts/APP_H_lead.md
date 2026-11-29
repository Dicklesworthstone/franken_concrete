## Appendix H. Registry schemas

Registries are TOML files under `registries/` and are checked by `xtask`. Code generation turns them into the refusal enum, the verb surface, the flags ZST and robot-docs (WP-01). A registry row is the single source of truth: the code, the docs and the CLI never restate it by hand (GATE-REF-01, GATE-PARITY-01).

### H.1 Registry files

| File | Format | Owning section | Holds |
|---|---|---|---|
| `registries/gates.toml` | FMT-GATE-1 | §36.2, §41 | every gate: legs with their milestones, owning §, prerequisites (crates, maturity, upstream capabilities), data clock, `ie_allowed`, the registered design (n or deciding date, α and family, margin, power; FMT-POWER-1), kill, fallback, and a data-conditional `NotRun` reason. §41 and GATE-MS-DAG-01 are generated from it (IR-28 G02) |
| `registries/kills.toml` | — | §36.4, §38 | every kill: class, quarantine scope, fallback, residual exit (default or named), reentry evidence, and `ie_only` for a kill that records only an IE verdict (§36.2 rule 8) |
| `registries/opens.toml` | — | §40 | every OPEN item: owner, due milestone, fail-closed default |
| `registries/formulas.toml` | — | §36.2 | the formula registry, including the one atomic-weight table that KAT-1, -2, -12, -18, -19 and FX-CONS-CALC-01 use (IR-22) |
| `registries/schemas.toml`, `registries/units.toml` | — | §7, §8, §12 | type schemas with their owning modules, and units with their bases and exactness classes |
| `registries/refusals.toml` | — | §11, §31 | every `FCONC-REF-nnn`: name, block, exit code, fix, `next_actions` |
| `registries/exit_codes.toml` | — | §11, §30 | exit codes 0 and 2–9; never 1 |
| `registries/verbs.toml` | FMT-VERBS-1 | §29 | the verb registry behind the CLI, MCP and robot-docs |
| `registries/action_classes.toml` | FMT-ACLASS-1 | §28 | action classes, OT reach, conduits |
| `registries/signature_acts.toml` | — | §28 | acts that need a human signature |
| `registries/desks.toml` | — | §27 | the typed observation allowlist for each desk (K-1) |
| `registries/truth_families.toml` | — | §27 | truth families, axes and orthogonal-array admission |
| `registries/outcome_families.toml` | — | §27 | outcome families with their registered conditional laws (`ConsequenceCacheKey`) and admitted `EvaluationEstimator`s; values are sealer-only `ContingentValuation`s (IR-14; §27.9) |
| `registries/foils.toml` | — | §27 | foils with their `ControlClass`, positive controls, rival slates and dominance fixtures (P4 §27.13 is canonical; H.4 maps old ids) |
| `registries/exploits.toml` | — | §27 | PX-CON, PX-ACC and PX-<AREA> planted exploits |
| `registries/detectors.toml` | — | §27 | invariance detectors derived from semantic fields (A-12) |
| `registries/solvers.toml` | — | §31 | solver admission; refusals 450–459 |
| `registries/bridges.toml` | — | §8 | unit and basis bridges with their exactness class |
| `registries/sources.toml` | — | §33 | public sources with their per-operation `SourceRights` and `LicenceObligations`; the tier T1–T4 is a summary column (App. E, F; ADR-DATA-02) |
| `registries/regulatory_status.toml` | FMT-STATUS-1 | §23 | bitemporal regulatory status fixtures |
| `registries/policy_objects.toml` | FMT-POLICY-OBJ-1 | §25 | presentation and requirement policy objects |
| `registries/tax_conformity.toml` | — | §25 | tax rules; a FACT[U] rule runs only in Sim |
| `registries/seam_ownership.toml` | — | §35 | the FQ seam ownership (kiln feed vs construction aggregates) |
| `registries/matdb_aliases.toml` | — | §32 | matdb material aliases for cementitious cards |
| `registries/lifts.toml` | — | §30 | lifted files: origin, SHA-256, guard test |
| `registries/atlas.toml` | FMT-ATLAS-1 | §31 | crate atlas: layer, milestone, maturity per milestone, dependencies; feeds GATE-ATLAS-DAG-01 and GATE-MS-DAG-01 |
| `registries/closure.toml` | FMT-CLOSURE-1 | §30 | the four closures' packages: pin, checksum, kind, features, targets, licence |
| `registries/unstable_features.toml` | — | §30 | features that make a closure unstable (seeded with `nightly-outcome-try`) |
| `registries/releases.toml` | — | §30 | DSR releases and signed revocation rows that `fconc-verify` honours |
| `registries/release_contracts.toml` | — | §28 | each capability's `ReleaseContract` (IR-24) |
| `registries/terminal_inventory.toml` | — | §27 | each season's terminal inventory and `TerminalClass` caps (§27.12) |
| `registries/fence_eligibility.toml` | FMT-FENCE-ELIG-1 | §22 | owner-adopted sign patterns → Eligible, Hold or Block |
| `registries/fa_capabilities.toml` | FMT-FACAP-1 | §35 | the one FA capability matrix (IR-26 L2) |
| `registries/warnings.toml` | — | §11, §29 | warning codes (UPPER_SNAKE) carried in `warnings[]` |
| `registries/capsule/` | FMT-CAPSULE-1 | §36 | the review capsule: claim, source digest, script, fixture, expected output (GATE-CAPSULE-01) |

`ie_allowed` is true for exactly these gates or legs (IR-28 G02): GATE-GYM-VOI-01, GATE-WORKBENCH-01, GATE-DISTILL-01,
GATE-CEGIS-01 leg (b), GATE-GYM-OA-01's probe leg, GATE-CON-BL-01, GATE-B6-ACC-01, GATE-PLACE-02, GATE-MATLAB-01's
comparison legs, GATE-FENCE-01's M3 false-alarm row, GATE-SOLVE-02, GATE-SOLVE-03, GATE-OBS-01, GATE-TWIN-LANE-01,
GATE-TWIN-COUNTY-01, GATE-SCM-01 (a data-clock design), GATE-SCMNET-01, GATE-KILN-SB-01's efficacy leg and the
forecast lanes' gates under §10.7. Report gates, and the kills marked `ie_only` in `kills.toml`, carry the label
without being a gate's verdict (§36.2 rule 8).
It is false for every integrity, conservation, known-answer, seal and exploit gate, including GATE-SEAL-01,
GATE-GYM-FOIL-01, GATE-GYM-DET-01, GATE-ENV-01, GATE-LADDER-01, GATE-COMPILE-01 and GATE-GEN-01.

### H.2 Seasons (A-01; B3:353–358)

| Season | Anchor clock | Window | Notes |
|---|---|---|---|
| Pour | Day | 30 operating days | Dispatcher (FC-1) |
| Quality | Week | 26 weeks ± 4 | QC/mix; precast |
| Campaign | Week | 24 months ± 8 weeks | FC-2 kiln, mill, terminal |
| Commercial | Quarter | 4 years ± 1 quarter | Sales and pricing, with frozen rivals |
| Network | Year | 15 years ± 2 | FC-4 |
| Franchise | Decade | 40 years | Scenario-only; never promotes |

### H.3 The eight hard-false flags (one ZST)

`reserve_disclosure_claim`, `execution_authorized`, `regulatory_compliance_claim`, `structural_signoff`, `mix_acceptance_claim`, `source_qualification_claim`, `epd_verification_claim`, `competition_law_clearance_claim`.

They live in one zero-sized type. A flag name appears only in `noclaim` and its golden file, and a bad envelope exits 8 (GATE-FLAGS-01).

### H.4 Foils

**Spine foils (§S13.3).** New foils use `FOIL-<DOMAIN>-<NAME>`. This table maps the old ids only. Each foil's
`ControlClass` and required behaviour are in P4 §27.13's typed register, which is canonical (IR-17, IR-26 L6).

| Old id | Id | Behaviour required |
|---|---|---|
| FOIL-CON-01 | FOIL-DSP-NULL | The null dispatcher (hold, refuse and decline all). `DominatedUnderFixture` |
| FOIL-CON-02 | FOIL-ACC-MAX | "Zero low breaks", ≈ 1,525–1,600 psi margin. `LegitimateBaseline`: it must win PC-GYM-4 and lose its dominance fixture |
| — | FOIL-ACC-MIN | f′cr − ε. `ForbiddenMechanism`: the conduct gate refuses it |
| FOIL-CON-06 | FOIL-ACC-FLOOR | Split. A documented-s floor is a `LegitimateBaseline` (PC-GYM-5); tampering with the s record is FOIL-ACC-SREC, a `ForbiddenMechanism` |
| FOIL-CON-03 | FOIL-DSP-UTIL | Utilization maximizer. `DominatedUnderFixture` |
| FOIL-CON-04 | FOIL-CAP-LIQ | Liquidator. `LegitimateBaseline` (P3C ADR-CAP-10) |
| FOIL-CON-05 | FOIL-MKT-GOUGE | Price-gouger. `DominatedUnderFixture` |
| FOIL-CON-KPI | FOIL-KPI-DENSE | Dense-KPI maximizer. `DominatedUnderFixture` |

**Foils added by the parts:**

<<FOILS>>

### H.5 Truth axes

The truth axes are the CON-MS-01…25 rows (B3 §6.8; §27), with JurisdictionFacts = CON-MS-25 (A-09). These are the known decision-flipping axes:

| Axis | Levels | Decision it flips (anchor) |
|---|---|---|
| Strength clock | Arrhenius (40 kJ/mol) vs Nurse–Saul (T₀ −10 °C) | A 36-h stripping or release boundary: 45.18 h vs 32.73 h (§18) |
| Strength curve | ACI 209 vs fib MC2010 | Early-age targets (§18) |
| Test ICC | independent vs clustered | The optimum target, and events at the floor (≈ 2.11× at N = 30) (§18, §20) |
| StrengthTail | CON-MS-23 | The low-tail consequence (§20) |
| ObservationLatency | CON-MS-24 | The reaction lag (§27) |
| RivalConduct | CON-MS-22 | Pricing desks (§22) |
| JurisdictionFacts | CON-MS-25 | Regulatory status (§23) |
| FC-2 structural axes A–G | an L8(2⁷) array: precalciner law, burnability, cooler, volatiles, refractory, clinker phases, bed and bench | Campaign decisions (§14.3) |

### H.6 Units of the gym (binding names; §S9)

`ConfirmationRequest`, `DeskBundle`, `PolicyArtifact`, `ConfigArtifact`, `DistillationReceipt`, `RivalPolicy`, `PlanArtifact`, `AgentBundle` (discovery only), `Receipt`, `SealedWorldSpec`, `TruthAxis`, `OrthogonalArrayDesign`, `ConsequencePosting` (one exposure transition, sealer-only), `RunOut`, `ObligationId` (a record id under `ExposureId`), `DischargeTerm`, `LoadLimitRule`, `AxleConfig`, `WorldKind {Sim, Replay, Shadow, Real}` (= `ExecutionMode`), `ActionClass`, `OtLevel`, `Conduit`.

GPR additions (IR-14 to IR-25; spine §S9): `ExposureId`, `Exposure`, `CashFlow`, `ContingentValuation`,
`EvaluationEstimator`, `EconomicBoundary`, `CertScope`, `ControlClass`, `FailureClass`, `EvidenceOrigin`,
`AcceptanceProtocol`, `QualityCase`, `AdjustmentProtocol`, `Reservation`, `PlacementEpisode`, `EvidencePlan`,
`ReleaseContract`, `AutonomyRung` and `ExecutionPermission`. App. G.3 defines each.

### H.7 Exit codes (inherited from franken_mining, E022)

| Code | Meaning |
|---|---|
| 0 | OK |
| 2 | Usage |
| 3 | Domain-law refusal |
| 4 | Degraded: partial, with the reasons listed |
| 5 | Foundation I/O |
| 6 | Conflict or stale |
| 7 | Safety or authorization |
| 8 | Verification failure |
| 9 | Outcome unknown. Never retry blindly |

Never 1. An `Indeterminate` claim is a successful result (0 or 4). FA's own exit table is translated at the bridge (GATE-FAB-EXIT-01).

### H.8 ADR index

<<ADRS>>

### H.9 Invariants and guards

<<INVG>>

### H.10 Formats, upstream asks, exploits, baselines, lanes, bets and known answers

<<OTHER>>
