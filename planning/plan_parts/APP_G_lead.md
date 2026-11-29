## Appendix G. Glossary and ID families

### G.1 ID families

| Family | Form | Example | Register |
|---|---|---|---|
| Architecture decisions | `ADR-<AREA>-nn` | ADR-GYM-08 | App. H.8 |
| Invariants / guards | `INV-<AREA>-n` / `G-<NAME>` | INV-SUB-3, G-STACK-1 | App. H.9 |
| Refusals | `FCONC-REF-nnn` (blocks in App. I.1) | FCONC-REF-101 | App. I |
| Gates / kills | `GATE-<AREA>-nn` / `KILL-<AREA>-<n>`, each with a pre-named fallback | GATE-SOLVE-03, KILL-AS | §37, §38 |
| Bets / risks / pre-mortem | `BET-<n>` or `BET-<AREA>-n` / `RISK-nn` / `PM-CON-nn` | BET-3, PM-CON-02 | §2, §39, App. H.10 |
| Open items | `OPEN-<AREA>-n`, each with an owner, a milestone and a fail-closed default | OPEN-FENCE-01 | §40 |
| Work packages / plan beads | `WP-nn` / `BD-nnn` | WP-04, BD-017 | §42, §43 |
| Formats / upstream asks | `FMT-<NAME>-n` / `UA-<REPO>-n` (UA-FSIM, UA-FA, UA-FQ, UA-AS) | FMT-ENV-1, UA-FSIM-3 | App. H.10 |
| Planted exploits | `PX-CON-01…24` (R2 operational), `PX-ACC-01…24` (R4's PX-CON renamed) plus PX-ACC-25 and -26 (new; §25.9), `PX-<AREA>-nn` | PX-ACC-07 | §27.13, App. H.10 |
| Foils and controls | `FOIL-<DOMAIN>-<NAME>`, each with a `ControlClass`; positive and negative controls `PC-<AREA>-n` / `NC-<AREA>-n` | FOIL-ACC-MAX, PC-GYM-4 | §27.13 (the typed register; IR-26 L6), App. H.4 |
| Misspecification axes | `CON-MS-01…25` | CON-MS-25 JurisdictionFacts | App. H.5 |
| Baselines / real lanes | `BL-C<n>[a-z]` (B3) / `RL-CON-nn`, `RL-TEN-STR` (tenant) | BL-C2a, RL-CON-01 | App. H.10 |
| Known answers | `KA-CON-nn` (R2 operational), `KA-B6-*`, `KAT-CON-00…28` (R4 accounting, §25), `KAT-1…21` (the KAT-FSIM suite, §32.5: KAT-n = KAT-FSIM-n; 18–21 are FrankenConcrete's, GPR D10, D15), `KAT-<AREA>-nn` | KA-CON-28, KAT-KILN-01 | owning sections |
| Integration rulings | `IR-nn` | IR-01 | §0.6 |
| Program hypothesis | `H-000`, with its falsifiers (1)–(3) | H-000 (3) | App. A.1, §2 |
| Authority constraints | `CC-n`: consequence clock, OT reach, perishability, sourced limits | CC-2 | §28.5 |
| Gym invariants | `K-n`: observation allowlist, access classes, noninterference and the rest | K-9 | §27.5 |
| Evidence-class rules | `NL-n` | NL-1 (the meet rule) | §7 |
| Suite integration tests | `INT-<REPO>-nnn`, one per sibling seam | INT-AS-001, INT-FA-001 | §30, §35 |
| Capabilities | `CAP-<NAME>` (IR-25) | CAP-PLACE | §5.4 |
| Fixtures | `FX-<AREA>-<NAME>-nn`: executable cases, including must-fail counterexamples (IR-22) | FX-DISC-01, FX-ALIAS-01 | owning sections; the registry of §36.2 |
| Review findings | `GPR <code>` (R, A, D, EM, Part V–VII): provenance only, never a plan id | GPR EM-01 | `planning/integrate/gpr/` |
| Milestones | M0 (months 0–3), M1 (6), M2 (12), M3 (18), M4 (24) | M2 | §41 |

### G.2 Terms

| Term | Meaning in this plan |
|---|---|
| Acceptance (strength) | A contract test on specimens against a criterion (§20). It is a Contract measurand, never a World fact, and the system never asserts it (`mix_acceptance_claim`) |
| AgentBundle | A live agent with its prompts and tools. It is used for discovery only, and it is never the confirmation unit (R-05) |
| Anchor clock / window | The tick on which a season's decisions are made, and the period it scores. Consequences longer than the window are settled, never truncated (§S13.1) |
| AxleConfig / LoadLimitRule | A declared truck axle configuration, and the per-state legal-load rule evaluated against it (R-11; §19) |
| Bogue | Potential phase composition computed from oxides. It is never reported as measured phases (§15) |
| C94 | The ready-mix specification whose discharge clause is carried as the order's `DischargeTerm` (A-04) |
| CementSpine-0 | Track 2 of the wedge: the first-print archive, the national identity spine and the Day-1 tape (§5.2) |
| ConfigArtifact | The parameters of an incumbent dispatch, batch, QC or kiln system. It is the only artifact that reaches reality, and only by human ratification (§28) |
| ConsequencePosting | One sealer-only transition of an exposure (Recognize, Remeasure, Allocate, Settle, Release or Supersede), recorded under an `ObligationId`. It is never agent-visible. Posting does not reduce score variance: posted + remeasurements + settled residual = realized (IR-14; §27.9; App. D.7) |
| Conduct gate | A legal or contractual predicate on a planned act, evaluated tri-state at commit. `NonCompliant` and `Indeterminate` both refuse. It is never priced (R-01; §20.3) |
| CRN | Common random numbers: paired arms see the same exogenous draws (§27) |
| DischargeTerm | The order's discharge limit: its source, governing clock, validity and documented exception. It has no default (GATE-TICKET-LIMIT-01) |
| DistillationReceipt | Proof that a ConfigArtifact keeps a PolicyArtifact's edge in sealed worlds. Without it, the ConfigArtifact is `Unmapped` (§28) |
| f′c / f′cr / s | Specified strength / required average strength / the documented standard deviation (§20; App. D.1) |
| Fence | The information partition and the competitive-band rules for multi-firm worlds (§22) |
| First print | The first published vintage of a statistic. It cannot be reconstructed later, so it is archived from Week 1 (C080) |
| Foil | A registered control policy with a `ControlClass`. A Forbidden one never promotes; a Dominated one loses on its proved fixture; a Legitimate baseline may win, must be selected in its positive control against its rival slate, and must lose its dominance fixture (§27.13; IR-17; IR-27 F15) |
| Franchise / Network / Commercial / Campaign / Quality / Pour | The six seasons (App. H.2) |
| IUT | Intersection–union test: promotion requires every registered contrast to pass (ADR-GYM-08) |
| Kiln feed | Plant-owned limestone, shale and correctives. FrankenConcrete owns their chemistry; franken_aggregates owns construction aggregates (§13, §35) |
| Micro-Drum-01 | Track 1 of the wedge: a sealed FC-1 world at 3 plants, 35 trucks and ≈ 113 loads/day (§5.2) |
| n_eff / n_req | Effective independent resolutions (an interval) / resolutions required for the registered test (App. D.2) |
| Orthogonal array | The strength-2 design over decision-flipping truth axes from which the sealed members are drawn (A-02) |
| OT level | `OtLevel` L0Field…L4Business, plus NoReach and Unknown. A reach of L2 or below, or Unknown, forces conduit `None` or `Human` transitively. Only Suggestion, Hold and Configuration may carry L3, and only with a vendor non-actuation statement (CC-2; §28) |
| PolicyArtifact | A frozen agent-authored policy in the interpreter, scored in Sim (§27) |
| Posterior (twin) | A labelled estimate of capacity or flow with provenance. It is never a plant FACT (§34) |
| Provenance (agent) | `AgentProvenance`: the provider, model id and harness of an agent run or artifact author. It is stamped into every receipt and gates nothing (IR-13; §30.7) |
| Run-out | Settlement of open exposures after the season window, at actual cash dates, by the registered `TerminalClass`. The run-out doubles while the residual bound straddles the threshold (§27.12). It is never an NRV stock mark in coupled networks (R-09) |
| Sealer | `fconc-sealer`, the separate OS-user process that holds worlds, seeds and E[L], and that alone writes receipts (§27) |
| SCM | Supplementary cementitious material: fly ash, slag, calcined clay, natural pozzolan, limestone (§17) |
| Three ledgers | Truth cash (scored), projection (reported), and book fidelity (FA bridge, sampled) (§25). Truth cash is the sealed ledger of `CashFlow` rows (IR-14) |
| Truth cash | The harness's terminal cash accounting in Sim, and the only scored money (§25, §27) |
| UU form | The rendering of an unknown or unknowable quantity, with its absence class (§7) |
| World kinds | Sim, Replay, Shadow, Real (§28) |

### G.3 Terms added by the GPR revision (IR-14 to IR-26) and the fresh-eyes rounds (IR-27, IR-28)

| Term | Meaning in this plan |
|---|---|
| AcceptanceProtocol | The pinned acceptance rules for one (project, strength class, mix family): spec edition, criterion, test age, specimen and lab plan, and its obligation graph. It is fixed before the first result (IR-18; §20) |
| AdjustmentProtocol | The permitted site adjustments to a load, such as water, admixture and mixing, with limits and authorizers. Empty means none are permitted (§19) |
| AdoptForDecision / VerifyAgainstSource | Two separate acts: using a claim for a decision, and checking it against its source. Adoption never verifies (IR-15; ADR-CLAIM-10) |
| ArchiveAvailability | Per source: `AuthenticVintages`, `Partial` (with gaps) or `ProspectiveOnly`. It says which past vintages can be scored at all (IR-19; §33.4) |
| AutonomyRung | The authority ladder L0–L4. In this program, Shadow refuses above L1 and Real stays closed (IR-24; §28) |
| AvailabilityContext | When a claim was knowable: vintage, information cutoff and revision state. It is separate from `ExecutionMode` and `EvidenceOrigin` (IR-15; §7) |
| CalibrationReport | Stratified coverage counts with Clopper–Pearson intervals, dependence diagnostics, PIT, sharpness and score differences for one `LearningProtocol` (IR-19; §10) |
| CapacityMeasure | A capacity figure typed by product (clinker or cement), kind, reference period, operating calendar, units, source scope and uncertainty. A bare capacity refuses 166 (IR-20; §8) |
| CashFlow | One actual payment at its actual date, with its cash class and entity. Truth cash is exactly the sealed ledger of these (IR-14; §27.9) |
| ClaimKey | The α-ledger key outside the gym: (capability, comparator class, population). Reruns of one claim spend α_i = 2α₁/[i(i+1)] on it (IR-28 G02; §36.2) |
| Cluster | The Sim sample unit: one CRN-paired (seed × season) world pair. Every gym n in §41 counts clusters (§27.15) |
| Default residual exit | How a fired kill becomes terminal: its disposition recorded, its quarantine in force and its fallback's gates green. A residual exit is never the failed gate's own pass rule (IR-28 G01; §36.4) |
| CertScope | What a receipt certifies: `TestedMembers`, an `UncertaintySet` with its basis, or a `PredictiveDistribution` over held-out members. An array pass certifies its tested members only (IR-17; §27.7) |
| ConfLabel | A product label of compartments and restrictions whose join is closed, so `Cbi` with `DeskPrivate` is representable. Licence obligations are a separate axis (IR-15; ADR-CLAIM-08; §7) |
| ContingentValuation | The sealer's valuation of an open exposure at a date, in its own valuation account. It is never cash (IR-14) |
| ControlClass | `ForbiddenMechanism`, `DominatedUnderFixture` (with proved assumptions) or `LegitimateBaseline` (with positive controls) (IR-17; §27.13) |
| Envelope | The one CLI/MCP response struct, `pub struct Envelope` in P4 §29.5; its wire form follows P2 ADR-GUARD-07 (IR-28 G05) |
| EconomicBoundary | `EnterpriseValue` by default, with an `EquityValue` reconciliation. A request names its boundary (IR-14) |
| EvaluationEstimator | The registered estimator a gate scores with: realized discounted, conditional Monte Carlo, analytic or control variate. All estimate the same target (IR-14; GATE-POST-02) |
| EvidenceOrigin | Where evidence came from: synthetic, observed public, observed tenant, experiment and the rest. It is separate from the run's effects (IR-15) |
| EvidencePlan | CAP-OBSERVE's comparison of act now, robust action and measure first, with a value-of-information forecast registered before acquisition (IR-25; §34) |
| ExecutionMode | `WorldKind {Sim, Replay, Shadow, Real}` read as the effects a run may have, and nothing else (IR-15) |
| ExecutionPermission | The issued permission for one capability to act at one rung under one `ReleaseContract`. It is distinct from a model assessment and an external determination (IR-15, IR-24) |
| Exposure / ExposureId | The economic identity of one loss component for one subject, period and party. `ExposureId` hashes that key, and an `ObligationId` is only a record id under it (IR-14) |
| ExternalDetermination | A determination by an outside authority, such as an engineer's release or an agency approval, consumed by reference. It is never issued by an agent or a service (IR-15; §7) |
| FailureClass | The one class a non-passing gate's record carries, such as EconomicallyDominated. It sets a fired kill's disposition. `InsufficientEvidence` is never a fired kill's class: it is a verdict that fires nothing, and the IE record's fallback ships (IR-21, IR-28 G01; §36.4) |
| IE verdict | An `InsufficientEvidence` record: the interval still includes the required benefit. It is terminal only for an `ie_allowed` gate whose run met its registered design (IR-28 G02). The claim stays refused, the fallback ships, nothing is quarantined and no modelling content is removed. Some `KILL-` ids record only this verdict, such as KILL-CONS-1, KILL-QUAL-1 and KILL-TWIN-DEMOTE |
| IdentityEvidence | One piece of evidence that two records are the same entity, with its source, strength and age. The plan's single identity-confidence formula combines these (IR-20; §9.6; App. D.9) |
| LearningProtocol | The registered forecasting protocol, update rule, estimand and regression corpus for a lane that learns (IR-19; §10) |
| NotRun{reason} | The terminal record of a data-conditional gate whose input does not exist: `no_tenant`, `no_target`, `no_participants` or `too_few_units`. It fires nothing, and the claim stays refused (IR-28 G08; §41) |
| ModelAssessment | A dated check outcome on a model version. It never grants permission (IR-15; §7) |
| NumericProfile | A run's numeric environment: determinism class, math implementation, toolchain, FMA, reduction order and float rules. A worker result without its digest refuses 241 (IR-23; §12) |
| PlacementEpisode | CAP-PLACE's unit: one pour with its zone, access, pumps, crew, forms, mixes, sequence, joints, curing and the external requirements it must meet (IR-25; §19) |
| QualityCase | One quality investigation opened by its triggers, with its obligation nodes, evidence and single remeasured exposure. It replaced `LowBreakCase` (IR-18; §20) |
| QuantizationEvent | A recorded rounding: resolution, rule, exact input, integer output and residual. Every rounding of an exact quantity emits one (IR-23; §8) |
| ReleaseContract | The capability's user, decision served, permitted effect, data support, failure behaviour, usefulness metric and qualifying gates (IR-24; §28) |
| ReleaseRequirement | A precast release condition issued by the engineer's release document, with its criterion and required evidence (§21) |
| Reservation / Firmness | A held resource with its firmness, from quote to order. P3C §22.4 is canonical (IR-26 L5) |
| Specified-age strength lane | RL-TEN-STR, the tenant lane that forecasts each acceptance test at its protocol age from tenant lab exports (Shadow from M2). The forecast feeds decisions and is never the acceptance observation (IR-18; §10.5, §20) |
| UnmodeledRisk | The stated components of risk the model leaves out, with their combine rule. Every decision-facing claim carries exactly one (G-UU; IR-15; §7) |
| Rival slate | The registered policies a positive control must beat in GATE-GYM-FOIL-01. Rule-identical rows, the oracle BL-C7 and rows optimal in the cell are excluded; where the cell gives only the oracle's tolerance, a non-inferiority leg applies. A failed audit fires KILL-GYM-CTRL (IR-27 F15; §27.13) |
| SkillCandidate / DescriptiveOnly | P2's `LaneVerdict` for a forecast lane: planned to test skill, or descriptive only with its reason, such as `DescriptiveOnly{InsufficientEvidence}` (§10.7) |
| SourceRights | The per-operation rights matrix of a source (analysis, cache, redistribution, produced work), with its `LicenceObligations`. It, not the licence tier, gates data use (ADR-DATA-02; IR-27 F14; §33) |
| TaskEquivKey | The gym's α-ledger key: (desk, estimand, season kind, economic boundary, principal comparator, population). Renaming a family or revising a slate never mints a new key (IR-28 G02; §27.4) |
| Gate record | What a gate run writes (FMT-GATEREC-1; IR-29): gate and leg, verdict, command, input digests, seeds, toolchain pin, arithmetic and run-log digest. It recomputes from its JSON-lines run log (§36.2) |
| Terminal record | What lets a gate count toward a milestone exit: a pass, a fired kill under the default residual exit, an IE verdict, or `NotRun{reason}`. One rule governs all milestones (IR-27 F27, IR-28 G01; §41) |
| Tier A | A twin plant whose identity link scores ≥ 0.90 from ≥ 2 independent signal clusters with no conflict (ADR-ID-06; §9.3) |

Ids of the form `<FAMILY>-B<n>-…` (for example OPEN-B6-01 or KILL-B6-2) are local to Brenner pass B<n>. The plan cites them only as provenance, next to the plan id that adopts them.
