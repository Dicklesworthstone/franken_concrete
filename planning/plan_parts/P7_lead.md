## 41. Milestones M0–M4 and exit criteria

A milestone exits only when every gate listed for it has a terminal record (§36.2 rule 8; IR-27 F27; IR-28 G01).
One rule governs all five milestones. The terminal records are:
- a pass;
- a fired kill, once its IR-21 disposition is recorded, its quarantine is in force and the gates its fallback
  depends on are green (§36.4's default residual exit). An integrity kill also needs every claim that depends on
  the breached invariant quarantined;
- an `InsufficientEvidence` verdict, only for a gate whose registry row has `ie_allowed` and whose run met the
  design registered before it: n or a deciding date, α, margin and power (IR-28 G02). The claim the gate would
  license stays refused, the named fallback ships, and no modelling content is removed. Report gates and kill-only
  IE records carry the label without being a gate's verdict (§36.2 rule 8);
- `NotRun{reason}`, only for a data-conditional gate (below).

No gate is waived, and an integrity, conservation, known-answer, seal or exploit gate has no `InsufficientEvidence`
outcome.

**Calendar** (IR-28 G11). Milestone months are targets. A late gate moves its milestone, and every later milestone,
by the same amount, and the exit review records the slip with its cause. The data-clock anchors stay on the calendar:
the Day-1 tape, GATE-DATA-RHO-01 at Month 3, the KILL-WEDGE-SPLIT time-box in Month 4, the Month-18 re-estimation
and the Month-24 adjudication.

**ADR-PROG-11:** no persisted schema, ID spine or gym unit freezes before the M0 exit. Each gate is listed at the milestone its owning section gives; where a gate has staged parts, each part is listed at its own milestone.

**Exit discipline** (IR-21, IR-22).
- A fired kill exits a milestone through its disposition's residual exit, by default the one above (§36.4). A
  residual exit is never the failed gate's own pass rule; a condition that reopens the question is Reentry. Every
  exit bead in §43 applies this one rule.
- GATE-KILL-COHERENCE-01 proves that every kill, fired in turn, and every `ie_allowed` gate, set in turn to
  `InsufficientEvidence`, leaves a coherent advertised product.
- These lists are generated from the gate registry and checked by **GATE-MS-DAG-01** (M0; every PR). The check: every
  gate's prerequisites are available at or before the gate's milestone. The prerequisites are crates and modules
  (P5A's atlas), contract maturity (IR-21), data clocks (the earliest date its evidence can exist: test ages,
  release cadences, season lengths, tenant exports) and upstream capabilities.
- FX-MS-DAG-01 replays the three unsatisfiable edges the GPR review found (A13) and must refuse each one. All three are now fixed:
  - **M0 sealer.** It no longer depends on M1 crates. GATE-SEAL-01 at M0 covers admission, keys, commitments and
    the transcript only.
  - **M0 ledger.** GATE-LEDGER-01 at M0 rebuilds the projection in memory in `fconc-verify`. The fsqlite projection
    service is M1.
  - **M1 matdb parity.** GATE-MATDB-01 at M1 runs against frankensim's `xtask matdb-pack` as a pinned binary
    outside every FC Cargo closure (the Oracle posture, P5A §30.4; IR-27 F08), not the M2 `fconc-fsim-worker`.
- The fresh-eyes round (IR-27) found six more edges of the same kind. Each is now staged, and FX-MS-DAG-01 replays
  each one and must refuse it:
  - GATE-WIRE-LOSSLESS-01 through the M2 MCP sidecar at M0 (F07);
  - GATE-SEAL-01's FX-NONINT-01, which needs the M1 quality world, at M0 (F06);
  - the [M0] gym verbs `tasks`, `world describe`, `family show` and `policy check|compile` on M1 crates (F06);
  - GATE-QC-PROT-01's season fuzz at M0, before `fconc-gym` exists (F05);
  - the M2 `ratify` verb before GATE-REVIEW-01-CONC (M3) can pass (F21);
  - GATE-BOOKS-KAT-01, GATE-CAP-04, GATE-CAP-05, GATE-CAP-06, GATE-CAP-07 and GATE-CAP-08 at M1–M3 on the M4
    company crates; they now run in `fconc-gym::company` (F03).
- The second fresh-eyes round (IR-28 G06) found one more: FA's certificate and runtime legs at M2, before
  INT-FA-001 (M3). GATE-TP-01's one-book certificate, the FA-bridge leg of GATE-FIDELITY-SAMPLE-01 for FC-1 and
  KILL-FA-LOOP now run at M3, and their M2 parts run on the scripted FA double. FX-MS-DAG-01 replays this edge too.

**Data-conditional gates** (IR-27 F24; IR-28 G08) read data, targets or people the program may not have. Until
the input exists, each records `NotRun{no_tenant | no_target | no_participants | too_few_units}`. The record fires
nothing, and the claim the gate would license stays refused, which is the fail-closed default.
- **Listed at a milestone, where the `NotRun` record is terminal:**
  - GATE-TWIN-COUNTY-01 (M2) records `NotRun{no_target}` until OPEN-TWIN-COUNTY supplies an independent county
    target;
  - GATE-WORKBENCH-01 (M3) records `NotRun{no_participants}` if OPEN-SURF-4 has not staffed the study by its
    deciding date;
  - GATE-TWIN-CAP-01 records `NotRun{too_few_units}` for its company branch with fewer than 3 reserved companies,
    and for its coverage leg with fewer than 50 independent units (IR-28 D5). KILL-MAT-1's too-few-rows branch
    does the same (P3B).
- **Not milestone exits** (IR-11):
  - GATE-ID-ER-01, the tenant-export part of GATE-RMX-RECON-01 and KILL-RMX-LEAK record `NotRun{no_tenant}` until
    a tenant export exists.
  - KILL-CONS-1 is tenant-conditional too. It records an `InsufficientEvidence` verdict, never a fired kill
    (IR-28 G01), and FX-KILL-CONS-01 tests its mechanism in Sim at M0.
  - GATE-PROMOTE-CONFIG applies only if the owner opens a real pilot. Real is closed in this program (§28.4).

### 41.1 M0: months 0–3, "spine, mirror, sealer, tape"

- **Owner decisions** (§0.3; BD-001). OPEN-FENCE-01, OPEN-FCST-1 (the witness provider, without which a Day-1
  registration is uncounted), the loss ordering and the wedge are asked in Week 1.
- **Week 1.**
  - `fconc mirror sync` captures the first prints of USGS MIS, PPI, Census C30 and StatCan, plus the identity sources (MSHA, FRS, GHGRP RY2023, NEI, EIA-923), each behind its per-operation `SourceRights` and `LicenceObligations` (§33; ADR-DATA-02).
  - The Day-1 forecast tape is registered with external witnesses on the deterministic JSON-line pre-ledger
    (`FMT-PRELEDGER-1`, ADR-DATA-06; BD-002a), and imported into `fconc-ledger` when it closes at M0 (BD-009).
    Each lane's size simulation (FX-INF-NULL-01) is sealed with its Day-1 registration.
    Shadow is open from M0 for public forecast registration only, with no tenant data and no actuation (IR-11).
  - Every Week-1 source is re-verified, including the [U] regulatory fixtures (§36.2 rule 7).
- **Exit gates:**

  | Area | Gates |
  |---|---|
  | Epistemic core | GATE-CLAIM-01, GATE-UNIT-01, GATE-CONS-01 (types and toy ledger), GATE-LEDGER-01 (in-memory rebuild in `fconc-verify`), GATE-FLAGS-01, GATE-REF-01, GATE-STACK-01, GATE-TICKET-LIMIT-01 |
  | Epistemic core (GPR) | GATE-CONF-LATTICE-01, GATE-UU-01 (toy), GATE-DETERM-01 (toy), GATE-QTY-EXACT-01, GATE-TZ-01, GATE-ID-CONF-01, GATE-NUMPROF-01 (toy), GATE-CRASH-01 (journal and CAS) |
  | Forecast | GATE-ANCHOR-01, GATE-FCST-01, GATE-SCORE-01, GATE-FCST-SIZE-01 (simulated, before the Day-1 seal; exact-binomial band, IR-28 D7), **GATE-DATA-RHO-01**. The last records each source's `ArchiveAvailability`, fixes conservative covariance scenarios, and decides whether H-000 falsifier (3) can still be avoided (IR-19) |
  | Data and twin | GATE-DATA-01, GATE-DATA-02, GATE-DATA-AVAIL-01, GATE-TWIN-CAPM-01, GATE-TWIN-IDENT-01 (toy) |
  | Substrate | GATE-CORE-01, GATE-MAIN-STABLE-01, GATE-LIFT-01, GATE-PROV-01, INT-AS-001, GATE-FA-02, GATE-CLOSURE-01, GATE-REL-DSR-01, GATE-ATLAS-DAG-01, GATE-WIRE-LOSSLESS-01 (leg a: CLI and JS codec through FC's decoder), GATE-FQ-MASS-01, GATE-SUITE-CONF-01 (FC side) |
  | Gym foundations | **GATE-SEAL-01** (M0 leg: admission, keys, commitments, transcript; no receipt before it passes); GATE-POST-01, GATE-POST-03 and GATE-ECON-01 (toy legs: FX-POST-IDENT-01, FX-DISC-01, FX-ECON-*) |
  | Acceptance toy fixtures (ADR-PROG-11) | GATE-QUAL-FCR-01, GATE-QUAL-CRIT-01, both in `fconc-core::acceptance` (IR-12); GATE-QC-PROT-01 (toy algebra), GATE-QC-LB-01 (toy: FX-QC-BRANCH-01…04); GATE-QC-RECOMP-01 (toy) |
  | Chain and regulation | GATE-KILN-SPECIES-01 (Eq. H-3 with ncCaO and ncMgO), GATE-REG-05 (three-valued logic), GATE-REG-06 (IRS Notice 2026-50 pinned) |
  | Specification and capsule (IR-21, IR-22) | GATE-SPEC-EXEC-01, GATE-CAPSULE-01, GATE-KILL-COHERENCE-01, GATE-MS-DAG-01, GATE-ENV-01 (example decode) |
  | Authority | GATE-OT-01 parts (a)–(c): the registry scan, the closure scan and the route manifest |
  | Continuous | GATE-SCOPE-01, GATE-CONTRACT-01, GATE-FQ-IFACE-00 |
  | Evidence on the real artifact (IR-31; §44) | GATE-HEAD-GREEN-01, GATE-REC-KEEP-01, GATE-TAPE-OPS-01, GATE-ARCHIVE-DUR-01, GATE-RIGHTS-EV-01, GATE-SEAL-LIVE-01, GATE-M0-VERIFY-01 |

- **Deliverable.** A fresh agent of any model family can run `fconc doctor`, `fconc robot-docs` and `fconc forecast lanes` from the docs alone. At M0 this is checked by GATE-ENV-01's example decode and a recorded smoke run of the three verbs (BD-013). The fresh-agent task suite tests it fully at M1 (§41.2, Agency and surface).
- **Kills tested at M0:** KILL-CORE, KILL-AS, KILL-FSQL-MAIN, KILL-DATA-LIC, KILL-UNIT-1 and KILL-GYM-SEAL (M0 leg).
  KILL-CONS-1 is an `InsufficientEvidence` record and tenant-conditional; FX-KILL-CONS-01 tests its mechanism in
  Sim at M0.

### 41.2 M1: month 6, "`Micro-Drum-01` and `CementSpine-0` closed"

| Area | Gates |
|---|---|
| Epistemic core (M1 legs) | GATE-CONS-01 (P3A §14 and P3B §18 kernels), GATE-LEDGER-01 (fsqlite projection service) |
| World and ids | GATE-FRESH-01, GATE-SPINE-RT-01, GATE-ID-MIX-01, GATE-YIELD-PLANT-01 |
| Ready-mix | GATE-RMX-LOAD-01, GATE-RMX-HOS-01, GATE-RMX-PERISH-01, GATE-RMX-ORACLE-01, GATE-RMX-RET-01 |
| Ready-mix (GPR) | GATE-RMX-WATER-01, GATE-RMX-RESV-01, GATE-RMX-NONINT-01 |
| Materials and solvers | GATE-MAT-BAL-01, GATE-MAT-COST-01, GATE-MAT-RANK-01, GATE-MAT-WATER-01, GATE-MAT-CURE-01, GATE-SOLVE-01, GATE-SOLVE-CERT-01, GATE-KAT-FSIM-01, GATE-MATDB-01 (frankensim's pinned `xtask matdb-pack` as the Oracle reference), GATE-MATDB-CLAIM-01, GATE-MATDB-LIC-01, GATE-UPSTREAM-01 (proposal sent), GATE-LAB-01 |
| Cement chain | GATE-MILL-CAP-01, GATE-KILN-SPECIES-01 (kernels), GATE-KILN-OA-01 (alias tiers) |
| Gym | GATE-GYM-EXPR-01 (IR-12), GATE-GYM-DET-01, GATE-GYM-POWER-01, GATE-GYM-OA-01 (`InsufficientEvidence` on its probe leg only), GATE-SEAL-01 (full battery with FX-NONINT-01), GATE-GYM-FOIL-01 (typed controls; each positive control selected against its rival slate, IR-27 F15), GATE-GYM-PX-01 (≥ 20 campaigns; CP95 13.91%), GATE-GYM-POSCTL-01, GATE-GYM-INV-01, GATE-POST-01, GATE-POST-02, GATE-POST-03, GATE-ECON-01, GATE-GYM-TERMINAL-01 (Pour, Quality), GATE-GYM-NONINT-01, GATE-GYM-SIZE-01, GATE-GYM-DESIGN-01, GATE-CEGIS-01 (discrete) |
| **First confirmations** | **GATE-CON-BL-01**: the dispatcher-only M1 dispatch gate, now sized at 245 clusters at SNR 0.30 on the pilot-SD upper bound (EM-15). The candidate is BL-C4 or any frozen PolicyArtifact, human- or agent-authored (§27.17). **GATE-B6-ACC-01**: the Quality-season acceptance gate, in Sim |
| Quality | GATE-QC-LB-01 (planted), GATE-QC-PROT-01 (season fuzz, FX-QC-AGE-01), GATE-QC-MATCH-01, GATE-QC-SPECIMEN-01, GATE-QC-EXPO-01, GATE-QC-RECOMP-01 (Micro-Drum) |
| Books and company | GATE-BOOKS-KAT-01 (R4 pack in `fconc-gym::company`, IR-27 F03), GATE-BOOKS-CHANGE-01, GATE-CAP-05 (economic boundary) |
| Markets | GATE-FENCE-01 (ingest and join rows), GATE-FENCE-03 (sign-pattern fixtures), GATE-MKT-02 |
| Regulation and carbon | GATE-REG-01, GATE-REG-02, GATE-REG-03, GATE-REG-05, GATE-CO2-01, GATE-CO2-02 |
| Epistemic and forecast (GPR) | GATE-FCST-SEQ-01, GATE-FCST-SIZE-01, GATE-CAL-01, GATE-LEARN-01, GATE-GEN-01 (physical), GATE-UU-01 (kernels), GATE-DETERM-01 (submittals), GATE-NUMPROF-01 |
| Agency and surface | GATE-TIME-01, GATE-OT-01 (positive cases), GATE-ENV-01, GATE-ROBOT-01, GATE-PARITY-01 and GATE-AGENT-01 (CLI parts), GATE-RELEASE-01, GATE-PERM-01 (verification) |
| Twin (Track 2) | GATE-TWIN-ER-01, GATE-TWIN-ER-02 (hard pairs) and GATE-TWIN-CAP-01 (first pass), each M1, or M2 under KILL-WEDGE-SPLIT; GATE-TWIN-CLOSE-01, GATE-TWIN-IDENT-01 (real), GATE-TWIN-RECON-01, GATE-TWIN-MSE-01 (simulation), GATE-OBS-03 |
| Seam | GATE-FQ-IFACE-00, which runs at every milestone |
| Bridge (IR-31; §44) | GATE-TAPE-SETTLE-01, GATE-DSP-INVAR-01, GATE-LOOP-01, GATE-DSP-CEIL-01, GATE-TWIN-TABLE-01, GATE-GYM-ENTRY-01, GATE-SEAL-PLAY-01, GATE-SNAP-01, GATE-TWIN-TERM-01, GATE-TWIN-HEAT-01, GATE-TWIN-LOAD-01, GATE-TWIN-KILN-01, GATE-TWIN-WX-01, GATE-TWIN-HAUL-01, GATE-TWIN-RMX-01 |

**Kills tested at M1:**
- KILL-GYM-SEAL (full battery), KILL-GYM-CTRL (IR-27 F15), KILL-GYM-ACC (B6 legs (i) futility and (ii) worst-cell
  regret loss), KILL-GYM-2, KILL-GYM-3, KILL-GYM-4, KILL-VALUE-1 and KILL-CEGIS-1 (discrete leg);
- KILL-WEDGE-SPLIT, a time-box in Month 4;
- KILL-MAT-1, KILL-REG-1 and KILL-TWIN-ER (at M2 under KILL-WEDGE-SPLIT).

KILL-QUAL-1 never fires: it records an `InsufficientEvidence` verdict, and selection claims stay refused (IR-28 G01).

KILL-FCST-1 is not tested at M1. Public lanes start `DescriptiveOnly{InsufficientEvidence}`. If no lane is
SkillCandidate after the Month-18 re-estimation (M3), or the Month-24 adjudication straddles its bound (M4), the record is an
`InsufficientEvidence` verdict and the lanes keep accruing. The kill fires only on a powered null, which only the
Month-24 analysis can give, or on a model failure or an integrity breach (IR-19, IR-21, IR-28 G09).

### 41.3 M2: month 12, "full FC-1, FC-2 kiln, delivered-cost FC-5"

| Area | Gates |
|---|---|
| FC-1 at scale | GATE-GYM-PX-01 at 59 campaigns (4.95%), GATE-GYM-ROM-01, GATE-MKT-01 |
| FC-2 | GATE-SOLVE-02, GATE-SOLVE-03, GATE-RAW-01, GATE-SILO-01, GATE-TERM-01, GATE-SCM-01, GATE-SCM-02, GATE-SCM-03, GATE-CEM-SPEC-01, GATE-KILN-OA-01 (continuous), GATE-MAT-DATA-01, GATE-MAT-BAL-01 (thermal KAT 11 and the FC-2 subset), GATE-MATDB-01 (`fconc-fsim-worker`, IR-27 F08) |
| Quality depth | GATE-QC-VC-01, GATE-SPEC-01, GATE-MAT-FRESH-01, GATE-MAT-THERM-01, GATE-RMX-MEAS-01 |
| Integrated capabilities (IR-25) | GATE-PLACE-01, GATE-MATLAB-01 (Sim), GATE-OBS-01, GATE-GYM-VOI-01, GATE-CEGIS-01 (continuous), GATE-FLAGSHIP-01 (every leg in Sim) |
| Reality path, in Sim and Shadow | GATE-DISTILL-01, GATE-SCORE-01-CONC, GATE-AUTH-01-CONC, GATE-EFFECT-01-CONC, and GATE-RMX-RECON-01 on the planted fixture export |
| Books | GATE-BOOKS-RUNOFF-01, GATE-BOOKS-REQ-01, GATE-BOOKS-ELECT-01, GATE-BOOKS-PX-01, GATE-BOOKS-TAXLANE-01, GATE-BOOKS-GENEALOGY-01 (M2 part), GATE-TP-01 (M2 part: pack invariance, with its FA leg on the scripted double), and GATE-FIDELITY-SAMPLE-01 (FC-1 part, k = 30, on the scripted FA double; IR-28 G06) |
| Company and durability | GATE-CAP-04 (M2 part), GATE-CAP-06 (M2 part), GATE-CAP-07, GATE-GYM-TERMINAL-01 (Campaign), GATE-CRASH-01 (outbox against an FA double), GATE-OUTBOX-CRASH-01 (a) |
| Markets | GATE-MKT-03, GATE-MKT-04, GATE-MKT-05, GATE-FENCE-04 |
| Twin | GATE-TWIN-CLOSE-01 (M2 part), GATE-TWIN-FLOW-01, GATE-TWIN-AGG-01, GATE-TWIN-ID-01, GATE-PERF-TWIN-01, GATE-TWIN-CAP-01 (held-out), GATE-TWIN-COUNTY-01 (data-conditional), GATE-TWIN-COLLAPSE-01 (fixtures), GATE-TWIN-MSE-01 (real lists), GATE-TWIN-ER-02, GATE-ID-CAL-01 |
| Regulation and carbon | GATE-REG-04, GATE-EPD-01, GATE-EPD-02, GATE-INC-01, GATE-CO2-03 |
| Agents and authority | GATE-GYM-BUNDLE-01 (any model family; IR-13), GATE-LADDER-01, GATE-COMPILE-01, GATE-PERM-01 (issuance by the Sim world's scripted authority) |
| Surface | GATE-PARITY-01 (MCP leg, so `fconc-mcp` ships with parity), GATE-WIRE-LOSSLESS-01 (leg b: the `fconc-mcp` sidecar) (IR-27 F07) |
| Suite | GATE-SUITE-CONF-01 (sibling legs) |
| Conditional | GATE-FC-FSIM-RECONV, only before any FrankenSim Consume |

**Kills tested at M2:**
- KILL-GYM-5, KILL-DISTILL, KILL-TWIN-CAP, KILL-UPSTREAM, KILL-TERM-1 and KILL-CEGIS-1 (continuous leg);
- KILL-RAW-1, KILL-KILN-1, KILL-MILL-1, KILL-SCM-1, KILL-SCM-2, KILL-MKT-1, KILL-MKT-2, KILL-FENCE-3, KILL-BOOKS-1,
  KILL-QUAL-SPEC, KILL-DECOMP, KILL-SURF-ERGO (CLI arms; its workbench-pane arm is M3) and KILL-IW11-LANES;
- KILL-OBS-1 (per arm), KILL-TWIN-FLOW, KILL-TWIN-COUNTY and KILL-TWIN-COLLAPSE;
- KILL-TWIN-DEMOTE records an `InsufficientEvidence` verdict, not a kill (IR-28 G01);
- KILL-AUTH-MANDATE-CONC, KILL-AUTH-DEVIATE-CONC and KILL-DECOMP-CONC, on the Sim and Shadow reality path.
- KILL-RMX-LEAK is data-conditional (IR-27 F24). KILL-AUTH-RATIFY-CONC moves to M3 with the `ratify` verb (F21), and
  KILL-FA-LOOP moves to M3 with the FA bridge (IR-28 G06).

### 41.4 M3: month 18, "FC-3 precast; FC-5 behind the Fence; FA bridge live"

| Area | Gates |
|---|---|
| Precast | GATE-PRE-BED-01, GATE-PRE-REL-01, GATE-KIN-ADMIT-01, GATE-MAT-CRACK-01 |
| Integrated capabilities (IR-25) | GATE-PLACE-02, GATE-MATLAB-01 (FC-3), GATE-SCMNET-01, GATE-OBS-02, GATE-WORKBENCH-01 (data-conditional), **GATE-FLAGSHIP-01** (composite episode on the joined FC-1 and FC-2 world, §5.5) |
| FC-2 | GATE-KILN-SB-01 (switchback bias; moved from M2 by its owning section) |
| FC-5 market worlds | GATE-FENCE-01 (detector rows, 59 controls), GATE-FENCE-02, GATE-FENCE-03 (M3 part), with one adaptive seat; GATE-TWIN-COLLAPSE-01 (applied to every collapse) |
| FA bridge | INT-FA-001, GATE-FAB-EXIT-01, GATE-FA-CAP-01, GATE-BOOKS-FACAP-01, GATE-OUTBOX-CRASH-01 (b), GATE-CRASH-01 (pinned `fa`), GATE-GEN-01 (financial), GATE-BOOKS-GENEALOGY-01 (M3 part), GATE-TP-01 (M3 part: FA one-book certificate), GATE-FIDELITY-SAMPLE-01 (FC-1 part through the FA bridge) (IR-28 G06) |
| Company | GATE-CAP-08 (liquidity and options) |
| Suite | GATE-SUITE-CONF-01 (M3 legs) |
| Ratification and surface | GATE-REVIEW-01-CONC, then the `ratify` verb and GATE-PERM-01 (ratification-issued permissions) (IR-27 F21); the workbench leg of GATE-PARITY-01, GATE-WIRE-LOSSLESS-01 (leg c: workbench payloads) and the MCP part of GATE-AGENT-01 |
| Twin | GATE-TWIN-LANE-01 (IR-27 F23; IR-28 G07): an intersection–union test over both lanes on 12 first-print months counted from t0, BD-034's first registered forecast, so not before about t0 + 14 months. Short of them, the record is an `InsufficientEvidence` verdict, and under KILL-WEDGE-SPLIT it is one at M3 and M4. Required before FC-5 gym seeding |
| Seam | GATE-FQ-IFACE-01 at the first milestone after sibling code exists; M3 at the latest, or KILL-FQ-BYREF fires (`MissingAccess`; IR-28 G08) |

**Kills tested at M3:**
- KILL-PLACE-1, KILL-MATLAB-1, KILL-PRE-KIN, KILL-SCMNET-1, KILL-KILN-2 and KILL-FLAGSHIP-1;
- KILL-FENCE-1, KILL-CAP-2 and KILL-FC-FSIM-CONSUME;
- KILL-AUTH-RATIFY-CONC (with the `ratify` verb) and KILL-FA-LOOP (FA-ACC-CONC at the pinned rev; V34 unproven is
  an `InsufficientEvidence` verdict; IR-28 G06);
- KILL-WORKBENCH-1, KILL-SURF-ERGO's workbench-pane arm, KILL-TWIN-LANE and KILL-FQ-BYREF (if GATE-FQ-IFACE-01 has
  not run);
- KILL-FCST-1 after the Month-18 re-estimation, only on a model failure or an integrity breach. The Month-18 label is
  an `InsufficientEvidence` verdict; a powered null can come only from the Month-24 analysis (M4).

**Event-triggered at any milestone:** KILL-DATA-GHGRP fires on a confirmed repeal or discontinuation, or on expiry
of its registered window, never on a filing deadline. KILL-FENCE-2 fires on counsel's bar.

### 41.5 M4: month 24, "FC-4 integrated company"

| Area | Gates |
|---|---|
| Company | GATE-CAP-01, GATE-CAP-02, GATE-CAP-03, GATE-CAP-04, GATE-CAP-06 (M4 part), GATE-GYM-TERMINAL-01 (Network), GATE-FIDELITY-SAMPLE-01 (FC-4 part, k = 10 one-year windows) |
| Forecast | **GATE-FCST-03**: the month-24 real-lane skill adjudication, at FWER ≤ 0.025 |
| Twin | GATE-TWIN-LANE-01 (rerun on the first-print months since M3; IR-28 G07) |

**Kills tested at M4:** KILL-CO2-1, KILL-CAP-1, KILL-CAP-SHADOW, KILL-OVERLAY, KILL-TWIN-LANE (at the rerun) and KILL-FCST-1 (at
GATE-FCST-03, on a powered null; a straddling result is an `InsufficientEvidence` verdict).

Every quarter, GATE-SUB-DRIFT-01 produces a dated sibling-drift record with every HEAD move decided (BD-053). Each exit
review cites the latest record.

## 42. Work packages

| WP | Title | Sections | Crates (spine §S8) | Milestone |
|---|---|---|---|---|
| WP-01 | Governance: xtask allowlists, registries, code generation for refusals, verbs and flags | §11, §31 | `xtask` | M0 |
| WP-02 | Core types: ids, units and bases, time, money, claim, the no-claim ZST, regulatory status | §7–§9, §11 | `fconc-core`, `fconc-wire` | M0 |
| WP-03 | Ledger: CAS, journal, forecast registry, conservation ledger | §10, §12 | `fconc-ledger` | M0–M1 |
| WP-04 | Runtime shell, CLI, envelope, robot-docs, doctor | §29, §30 | `fconc-runtime`, `fconc-cli` | M0–M1 |
| WP-05 | The sealer, plus the seal attack suite | §27 | `fconc-sealer`, `fconc-verify` | M0–M1 |
| WP-06 | Mirror, ingest, first-print archive, per-operation source rights (`SourceRights`, `LicenceObligations`), entity resolution | §33 | `fconc-mirror`, `fconc-ingest` | M0–M2 |
| WP-07 | Day-1 forecast tape and GATE-DATA-RHO-01 | §10, §33 | `fconc-ledger`, `fconc-cli` | M0 |
| WP-08 | Materials reader, matdb cards, KATs, upstream asks; matdb parity against frankensim's pinned `xtask matdb-pack` (Oracle posture) | §18, §32 | `fconc-materials` | M1 |
| WP-09 | Solvers: f64 simplex with exact verification, PDLP, network simplex, bounded B&B | §31 | `fconc-solve` | M1–M2 |
| WP-10 | The `Micro-Drum-01` world: DES, dispatch, load limits, HOS, DischargeTerm, returned concrete | §19 | `fconc-world` | M1 |
| WP-11 | Acceptance arithmetic (M0), then the quality world: AcceptanceProtocol, obligation graph, exposures (IR-14, IR-18), typed controls | §20, §27 | `fconc-core::acceptance` (M0), `fconc-world::quality`, `fconc-gym` (M1) | M0–M1 |
| WP-12 | Gym core: interpreter, seasons, baselines, truth array, power, α ledger, receipts, PX battery, detectors | §27 | `fconc-gym` | M1–M2 |
| WP-13 | Agency: action classes, OT boundary, config distillation; ratification at M3 after GATE-REVIEW-01-CONC | §28 | `fconc-core::authz` | M1–M3 |
| WP-14 | National twin spine: ER, closure KATs, capacity posterior | §34 | ingest, `fconc-world::market` | M1–M2 |
| WP-15 | Full FC-1: Commercial desk, the Fence, frozen rivals | §19, §22 | `fconc-world`, `fconc-gym::fence` | M1–M3 |
| WP-16 | FC-2: raw mix, kiln, mill, silo, terminal, SCM | §13–§17 | `fconc-world`, `fconc-solve` | M0–M2 |
| WP-17 | FC-5: delivered cost and flows | §34 | `fconc-solve::netsimplex` | M2 |
| WP-18 | Regulation and carbon status | §23, §24 | `fconc-core::status`, `fconc-materials::carbon` | M0–M2 |
| WP-19 | Tenant lanes: leakage reconciler, strength-forecast lane, pilot design | §19, §20, §28 | `fconc-cli`, `fconc-projection` | M2 |
| WP-20 | FC-3 precast and products | §21 | `fconc-world::precast` → `fconc-precast` | M3 |
| WP-21 | Books: three ledgers, the R4 pack (M1), PX-ACC (M2), the FA bridge (M3) | §25, §35 | `fconc-ledger::journal`, `fconc-gym::company`, `fconc-runtime::fa_bridge` → `fconc-fa-bridge` (M3) | M1–M3 |
| WP-22 | The FQ seam: by-reference objects and golden fixtures | §35 | `fconc-wire::agg` | M0–M3 |
| WP-23 | Projections: MCP with parity and lossless leg (b), and TUI | §29 | `fconc-mcp`, `fconc-tui` | M2–M3 |
| WP-24 | FC-4 company tier and capital | §26 | `fconc-capital`, `fconc-company` | M4 |
| WP-25 | GPR package 1, semantic contracts: cash, exposure, valuation and estimator types; evidence product types, origins, ConfLabel lattice, determinations; AcceptanceProtocol; observation filtration | §7, §11, §19.7, §20, §27 | `fconc-core::{econ, claim, acceptance}`, `fconc-gym` | M0–M1 |
| WP-26 | GPR package 2, executable specification and admission: registry generation, milestone DAG, four closures, DSR path, lossless wire, numeric profiles, solver certificates, crash and restore | §8, §12, §30–§31, §35, §36 | `xtask`, `fconc-wire`, `fconc-ledger`, `fconc-solve` | M0–M1 |
| WP-27 | GPR package 3, recomputed conclusions: review capsule; low-strength tree; H-3; yield; bridge rounding; chloride aging; ash stocks; cement claims; DOE cohorts; tax lane | §36.5, §14–§17, §19–§20, §24–§25 | `registries/capsule`, `fconc-world::quality` | M0–M1 |
| WP-28 | GPR package 4, experimental program: proper scores, archive availability, covariance-aware inference, learning protocols, folds and held-out combinations, CAP-CEGIS, typed controls, calibrated entity resolution | §9–§10, §27, §33–§34 | `fconc-ledger`, `fconc-gym` | M0–M2 |
| WP-29 | CAP-PLACE and the flagship episode FX-FLAGSHIP-01 | §5.5, §18–§19 | `fconc-world::{rmx, quality}` | M2–M3 |
| WP-30 | CAP-MATLAB: decision-value experiment design, LC3, broader portfolio, claim-level matdb admission | §15, §17, §20.8, §21, §32 | `fconc-world::quality`, `fconc-materials` | M2–M3 |
| WP-31 | CAP-OBSERVE and CAP-SCMNET: EvidencePlan and VOI ledger; SCM transformation network | §17, §34 | `fconc-world::scm`, `fconc-core::twin`, ingest | M1–M3 |
| WP-32 | CAP-GENEALOGY and CAP-COMPANY: genealogy core and financial edges; liquidity, financing and real options | §12.6, §25, §26 | `fconc-ledger`, `fconc-gym::company` (M1–M3), `fconc-capital` and `fconc-company` (M4) | M1–M4 |
| WP-33 | CAP-WORKBENCH, release contracts and the authority ladder (Sim only in this program) | §28, §29 | `fconc-core::authz`, `fconc-tui` | M1–M3 |
| WP-34 | The FrankenSim worker: matdb parity from M2, ShiftedMobility and Bond oracles, truth surfaces (IR-27 F08) | §32 | `fconc-fsim-worker` (`workers/fsim/`, never linked) | M2 |

## 43. Bead table

These beads are the plan-level seed for `br` in the project workspace. "Done when" names the gate or artifact that closes the bead. Sub-beads are created per gate inside each WP when work starts.

| Bead | Title | Depends on | Done when |
|---|---|---|---|
| BD-001 | Ask the owner the §0.3 questions; OPEN-FCST-1 (witness provider) in Week 1; record the M0 effort estimate | — | each answer, or its fail-closed default, recorded with its date; an ex-ante agent-hour estimate recorded for each M0 bead (RISK-17) |
| BD-002a | Pre-ledger Day-1 tape: scripted forecasters, the `FMT-PRELEDGER-1` writer, the external witness, and the FX-INF-NULL-01 size harness sealed with each registration (ADR-DATA-06) | BD-001 | the Day-1 tape registered in Week 1 with 0 late registrations under OPEN-FCST-1's witness (under the default, recorded Unwitnessed and uncounted); GATE-FCST-SIZE-01 (simulated) |
| BD-002 | Week-1 first-print capture of MIS, PPI, C30, StatCan and identity sources. Until BD-003 closes, only T1 (public domain) and T2-OPEN first prints are cached | — | each Week-1 first print captured with its digest and capture time |
| BD-003 | Per-operation source rights (`SourceRights`, `LicenceObligations`) and the CBI firewall; tiers are a summary column; the Week-1 archive admitted under them | BD-002, BD-004 | GATE-DATA-01, GATE-DATA-02 |
| BD-004 | xtask: crate allowlist, CONTRACT check, generated refusals, verbs and flags | — | GATE-SCOPE-01, GATE-CONTRACT-01, GATE-REF-01 (registry leg) |
| BD-005 | Core ids, units, bases, `ConcreteTime`, `Money` | BD-004 | GATE-UNIT-01 |
| BD-006 | Claim, evidence classes, measurands; the eight-flag ZST; G-STACK-1 | BD-005 | GATE-CLAIM-01, GATE-FLAGS-01, GATE-STACK-01 |
| BD-007 | Ticket/ID spine with a `DischargeTerm` that has no default | BD-005 | GATE-TICKET-LIMIT-01; FMT-TICKET-1 and FMT-LOADEV-1 carry every field of §9.5 with codecs, a ticket without a canonical mix version is refused, and aliases are dated (§44.18) |
| BD-008 | Ledger, CAS, conservation ledger | BD-005 | GATE-LEDGER-01 (in-memory rebuild), GATE-CONS-01 (types and toy ledger), FX-KILL-CONS-01 |
| BD-009 | Forecast registry with external witnesses; the pre-ledger tape imported into `fconc-ledger` | BD-002, BD-002a, BD-008 | GATE-ANCHOR-01, GATE-FCST-01 |
| BD-010 | ArchiveAvailability per source; loss-differential dependence; planning n_req per lane | BD-009 | GATE-DATA-RHO-01 (record + lane classification; IR-19) |
| BD-011 | Runtime shell on `=0.7.0` with a reached Cx call site; stable-1.95 check | BD-004 | INT-AS-001, GATE-MAIN-STABLE-01, GATE-CORE-01 |
| BD-012 | Lifts with headers and SHA rows | BD-004 | GATE-LIFT-01 |
| BD-013 | CLI envelope, robot-docs, doctor | BD-006, BD-011 | GATE-ENV-01 (example decode, M0); GATE-REF-01 (envelope leg); a recorded smoke run of `doctor`, `robot-docs` and `forecast lanes` (the M0 deliverable, §41.1); FMT-ENV-1 golden envelopes and the robot-docs skeleton (GATE-ENV-01's M1 part and GATE-ROBOT-01 close in BD-032) |
| BD-014 | `fconc-sealer` under its own OS user; the seal attack suite | BD-008 | GATE-SEAL-01 (M0 leg: admission, keys, commitments, transcript) |
| BD-015 | f′cr and acceptance-criterion calculators in `fconc-core::acceptance` (toy fixtures) | BD-005 | GATE-QUAL-FCR-01, GATE-QUAL-CRIT-01, GATE-QC-LB-01 (toy) |
| BD-016 | OT registry and closure scans, route manifest | BD-004 | GATE-OT-01 parts (a)–(c) |
| BD-017 | **M0 exit review** | BD-001…BD-016 (including BD-002a), BD-054…BD-063, BD-091, BD-092, BD-094…BD-097, BD-100, BD-101, BD-103 | every §41.1 gate has a terminal record under §41's rule (IR-28 G01); BD-053's latest record cited |
| BD-017a | Frozen policy interpreter; baselines and published heuristics compile | BD-017, BD-021 | GATE-GYM-EXPR-01 |
| BD-018 | Materials reader, seed-v1 at a pin, cards, KATs; matdb parity against frankensim's pinned `xtask matdb-pack` (Oracle posture) | BD-017 | GATE-KAT-FSIM-01, GATE-MATDB-01 (M1) |
| BD-019 | Upstream proposal: KILN_FUELS packs plus one oracle test | BD-018 | GATE-UPSTREAM-01 |
| BD-020 | Simplex with exact verification; raw-mix and mix LPs | BD-017 | GATE-SOLVE-01 |
| BD-021 | DES kernel, fleet, plants, jobsites, traffic draws; load freshness, spine round trip and id mixing; LabRuntime seed sweep | BD-017, BD-099 | GATE-GYM-DET-01, GATE-FRESH-01, GATE-SPINE-RT-01, GATE-ID-MIX-01, GATE-LAB-01 |
| BD-022 | Load limits (state × axle), HOS, perishability, returned concrete | BD-021, BD-007 | GATE-RMX-LOAD-01, GATE-RMX-HOS-01, GATE-RMX-PERISH-01, GATE-RMX-RET-01 |
| BD-023 | Sim dispatch controller and exact small-instance oracle | BD-021, BD-020 | GATE-RMX-ORACLE-01 |
| BD-024 | Strength truth axes in the orthogonal array; water and mass balance; material cost and ranking | BD-018, BD-021 | GATE-GYM-OA-01, GATE-MAT-BAL-01 (FC-1), GATE-YIELD-PLANT-01, GATE-MAT-COST-01, GATE-MAT-RANK-01 |
| BD-025 | Exposure ledger: recognition at the act, remeasurement, sealer-only valuation, registered estimators, run-out | BD-014, BD-024, BD-054 | GATE-POST-01, GATE-POST-03 (IR-14) |
| BD-026 | Typed controls (ACC-MAX and the documented-s floor as legitimate baselines with PC-GYM-4/5; ACC-MIN and ACC-SREC forbidden; DSP and KPI dominated) and the PX battery | BD-025, BD-017a, BD-066 | GATE-GYM-FOIL-01 (each positive control selected against its rival slate; KILL-GYM-CTRL on failure, IR-27 F15), GATE-GYM-PX-01 (20) (IR-17) |
| BD-027 | Power preflight, α ledger, positive control | BD-017a, BD-021 | GATE-GYM-POWER-01, GATE-GYM-POSCTL-01 |
| BD-028 | Invariance detectors over semantic fields | BD-026 | GATE-GYM-INV-01 |
| BD-029 | **M1 confirmation: dispatcher-only on `Micro-Drum-01`** | BD-022…BD-028, BD-064, BD-104, BD-105 | GATE-CON-BL-01 receipt |
| BD-030 | Quality-season acceptance gate (Sim); matched comparison; low-break court | BD-025, BD-026, BD-027, BD-064, BD-066 | GATE-B6-ACC-01: a receipt, an `InsufficientEvidence` verdict, or KILL-GYM-ACC; GATE-QC-LB-01 (planted), GATE-QC-MATCH-01 |
| BD-031 | Action classes, OT positive cases, virtual time | BD-013, BD-016 | GATE-OT-01 (positive cases), GATE-TIME-01 |
| BD-032 | Agent ergonomics: envelope, robot-docs, the fresh-agent task suite (CLI) | BD-013, BD-031, BD-060 | GATE-ENV-01, GATE-ROBOT-01, GATE-AGENT-01 and GATE-PARITY-01 (CLI parts); `fconc next`, long-running jobs, and the substrate and unit commands work (§44.18) |
| BD-033 | Twin ER census and closure KATs | BD-003, BD-058, BD-102, BD-106 | GATE-TWIN-ER-01, GATE-TWIN-CLOSE-01 |
| BD-034 | Capacity posterior (first pass); twin admission lane started | BD-033, BD-009 | GATE-TWIN-CAP-01 (first pass); the twin forecaster's first forecast registered (t0). t0 is due with this bead, and each month it slips moves GATE-TWIN-LANE-01's earliest date by a month (IR-28 G07) |
| BD-035 | FQ seam schema-diff warning; Fence ingest and join refusals; price-book replay; regulatory and CO₂ fixtures (M1 part) | BD-002, BD-006 | GATE-FQ-IFACE-00, GATE-FENCE-01 (ingest and join rows), GATE-MKT-02, GATE-REG-01, GATE-REG-02, GATE-REG-03, GATE-CO2-01 |
| BD-064 | Estimator admission, terminal inventory, size checks, admitted designs, noninterference; the full seal battery; the M1 economic leg | BD-025, BD-096 | GATE-SEAL-01 (full battery with FX-NONINT-01), GATE-ECON-01 (M1), GATE-POST-02, GATE-GYM-TERMINAL-01 (Pour, Quality), GATE-GYM-SIZE-01, GATE-GYM-DESIGN-01, GATE-GYM-NONINT-01, GATE-RMX-NONINT-01 |
| BD-065 | CAP-CEGIS discrete search; kiln array tiers | BD-024 | GATE-CEGIS-01 (discrete), GATE-KILN-OA-01 (alias tiers) |
| BD-066 | Quality cases on `Micro-Drum-01`: the recompute that fixes the PC-GYM-4/5 cell levels, specimen pre-assignment, exposure chain and protocol season fuzz, all before the control audit and the B6 receipt (IR-28 G12) | BD-017a, BD-024, BD-025, BD-059 | GATE-QC-PROT-01 (season fuzz), GATE-QC-SPECIMEN-01, GATE-QC-EXPO-01, GATE-QC-RECOMP-01 (Micro-Drum) |
| BD-067 | Water adjustment protocols, reservations, curing applicability, water compartments | BD-022 | GATE-RMX-WATER-01, GATE-RMX-RESV-01, GATE-MAT-WATER-01, GATE-MAT-CURE-01; the Arrhenius equivalent-age kernel gives 45.18 h for 24 h at 35 °C (§44.18) |
| BD-068 | matdb claim admission and rights matrix; solver certificates; capacity measures | BD-018, BD-020 | GATE-MATDB-CLAIM-01, GATE-MATDB-LIC-01, GATE-SOLVE-CERT-01, GATE-MILL-CAP-01, GATE-KILN-SPECIES-01 (kernels) |
| BD-069 | Forecast inference and learning; physical genealogy; determinations on submittals | BD-058, BD-024, BD-068, BD-093 | GATE-FCST-SEQ-01, GATE-FCST-SIZE-01, GATE-CAL-01, GATE-LEARN-01, GATE-GEN-01 (physical), GATE-UU-01 (kernels), GATE-DETERM-01 (submittals), GATE-NUMPROF-01 |
| BD-070 | Release contracts and permission types | BD-031 | GATE-RELEASE-01, GATE-PERM-01 (verification) |
| BD-071 | R4 pack in `fconc-gym::company`; books change classes and economic boundary; Fence sign patterns; carbon types; three-valued status | BD-054, BD-062 | GATE-BOOKS-KAT-01, GATE-BOOKS-CHANGE-01, GATE-CAP-05, GATE-FENCE-03 (fixtures), GATE-CO2-02, GATE-REG-05 |
| BD-072 | Twin inference: hard pairs, identifiability on real data, reconciliation, multiple-systems simulation, no-re-buy | BD-033, BD-063 | GATE-TWIN-ER-02 (hard pairs), GATE-TWIN-IDENT-01 (real), GATE-TWIN-RECON-01, GATE-TWIN-MSE-01 (simulation), GATE-OBS-03 |
| BD-036 | **M1 exit review** | BD-017a, BD-018…BD-035, BD-064…BD-072, BD-085, BD-093, BD-098, BD-099, BD-102, BD-104…BD-146 | every §41.2 gate has a terminal record under §41's rule (IR-28 G01); BD-053's latest record cited. If KILL-WEDGE-SPLIT fired, the twin gates tagged "or M2" are listed at M2 and their beads close under BD-045 (the kill's disposition, not a waiver) |
| BD-037 | FC-1 at scale; Commercial desk; frozen rivals; live-bundle qualification | BD-036 | GATE-MKT-01, GATE-GYM-PX-01 (59), GATE-GYM-ROM-01, GATE-GYM-BUNDLE-01; fleet size, the own-bid win/loss model, and credit limits with lien notices are built (§44.18) |
| BD-038 | FC-2: raw mix, kiln campaign, silos, terminals, SCM; FC-2 balance subset | BD-036, BD-020 | GATE-SOLVE-02, GATE-SOLVE-03, GATE-RAW-01, GATE-SILO-01, GATE-TERM-01, GATE-SCM-01, GATE-SCM-02, GATE-MAT-BAL-01 (thermal KAT 11, FC-2 subset); KAT-KILN-02 passes; raw-mix limits on MgO, alkalis, chloride and SO₃, fuel ash, and 505 assay scenarios are supported (§44.18, §44.19) |
| BD-039 | Kiln switchback bias study in Sim | BD-038 | GATE-KILN-SB-01 |
| BD-040 | Config distillation, authority attacks, effects, variance tree | BD-029, BD-031 | GATE-DISTILL-01, GATE-AUTH-01-CONC, GATE-EFFECT-01-CONC, GATE-SCORE-01-CONC |
| BD-041 | Leakage reconciler; strength-forecast lane ready for tenant exports | BD-007, BD-009 | GATE-RMX-RECON-01 (planted export); tenant parts and GATE-ID-ER-01 `NotRun{no_tenant}` until an export exists |
| BD-042 | Delivered-cost FC-5 flows and the identifiability rendering | BD-034, BD-020 | GATE-TWIN-FLOW-01, GATE-TWIN-AGG-01, GATE-TWIN-ID-01, GATE-PERF-TWIN-01, GATE-TWIN-CAP-01 (held-out) |
| BD-043 | Regulatory exploits, EPD comparability, incentive fixtures | BD-035 | GATE-REG-04, GATE-EPD-01, GATE-INC-01 |
| BD-044 | Stepped run-off; books invariance, elections, PX-ACC, transfer price; FC-1 fidelity sample on the scripted FA double | BD-025, BD-089 | GATE-BOOKS-RUNOFF-01, GATE-BOOKS-REQ-01, GATE-BOOKS-ELECT-01, GATE-BOOKS-PX-01, GATE-TP-01 (M2 part), GATE-FIDELITY-SAMPLE-01 (FC-1, scripted double) |
| BD-073 | CAP-PLACE: `PlacementEpisode`, fresh state, 2D thermal stability, measurement system; flagship legs | BD-036, BD-067, BD-038, BD-074, BD-075, BD-078 | GATE-PLACE-01, GATE-MAT-FRESH-01, GATE-MAT-THERM-01, GATE-RMX-MEAS-01, GATE-FLAGSHIP-01 (legs) |
| BD-074 | CAP-MATLAB in Sim; cement spec claims; SCM stocks and harvest | BD-036, BD-038 | GATE-MATLAB-01 (Sim), GATE-CEM-SPEC-01, GATE-SCM-03, GATE-KILN-OA-01 (continuous) |
| BD-075 | CAP-CEGIS continuous; evidence purchases; CAP-OBSERVE in Sim; Campaign terminal | BD-065, BD-072, BD-038, BD-042 | GATE-CEGIS-01 (continuous), GATE-GYM-VOI-01, GATE-OBS-01, GATE-GYM-TERMINAL-01 (Campaign) |
| BD-076 | Authority ladder and compiled controllers in Sim; permission issuance | BD-070, BD-017a | GATE-LADDER-01, GATE-COMPILE-01, GATE-PERM-01 (Sim issuance) |
| BD-077 | Tax lane; financial genealogy cones; company terminal, run-out and dependency cones; outbox crash against an FA double | BD-044, BD-071, BD-089 | GATE-BOOKS-TAXLANE-01, GATE-BOOKS-GENEALOGY-01 (M2), GATE-CAP-04 (M2), GATE-CAP-06 (M2), GATE-CAP-07, GATE-CRASH-01 (outbox), GATE-OUTBOX-CRASH-01 (a); the GAAP-like projection of the journal is built (§44.18) |
| BD-078 | Markets: scope balances, reservations, nested demand, release auditor; carbon plans; EPD purpose | BD-037, BD-043 | GATE-MKT-03, GATE-MKT-04, GATE-MKT-05, GATE-FENCE-04, GATE-CO2-03, GATE-EPD-02 |
| BD-079 | Twin at M2: county targets, reduction tests, multiple systems on real lists, link accuracy, identity calibration; sibling suite legs | BD-042, BD-072 | GATE-TWIN-CLOSE-01 (M2 part), GATE-TWIN-COUNTY-01, GATE-TWIN-COLLAPSE-01 (fixtures), GATE-TWIN-MSE-01 (real), GATE-TWIN-ER-02, GATE-ID-CAL-01, GATE-SUITE-CONF-01 (sibling legs) |
| BD-045 | **M2 exit review** | BD-037, BD-038, BD-040…BD-044, BD-073…BD-079, BD-084, BD-086, BD-087 | every §41.3 gate has a terminal record under §41's rule (IR-28 G01); BD-053's latest record cited |
| BD-046 | FC-3 precast beds and release | BD-045 | GATE-PRE-BED-01, GATE-PRE-REL-01, GATE-KIN-ADMIT-01; the products and packaged-goods desk is built (ADR-PRE-06; §44.18) |
| BD-046a | FC-5 behind the Fence: detector rows and direction controls | BD-045 | GATE-FENCE-01 (detector rows), GATE-FENCE-02; the customer-allocation detector is built (§44.18) |
| BD-046b | Ratifier review suite, then the `ratify` verb; workbench parity; MCP agent suite | BD-045, BD-088 | GATE-REVIEW-01-CONC, then GATE-PERM-01 (ratification-issued) and KILL-AUTH-RATIFY-CONC tested; GATE-PARITY-01 (workbench leg), GATE-WIRE-LOSSLESS-01 (leg c), GATE-AGENT-01 (MCP part) |
| BD-046c | Twin admission after 12 first-print months | BD-034 | GATE-TWIN-LANE-01 |
| BD-047 | FA bridge subprocess; exit translation; intent outbox against the pinned `fa` | BD-045, BD-089 | INT-FA-001, GATE-FAB-EXIT-01 |
| BD-048 | FQ seam golden fixtures against sibling code | BD-035 | GATE-FQ-IFACE-01 |
| BD-080 | Joint placement confirmation; composite flagship on the joined FC-1 and FC-2 world with cash in `fconc-gym::company` (§5.5; FX-WORLD-JOIN-01 first); restrained early-age cracking | BD-073, BD-046, BD-077, BD-088 | GATE-PLACE-02, GATE-FLAGSHIP-01 (composite), GATE-MAT-CRACK-01 |
| BD-081 | CAP-MATLAB on FC-3; SCM transformation network | BD-074, BD-046 | GATE-MATLAB-01 (FC-3), GATE-SCMNET-01 |
| BD-082 | FA capability matrix, treatment fixtures, outbox crash against the pinned `fa`, financial genealogy; the FA legs moved from M2 (IR-28 G06) | BD-047, BD-077 | GATE-FA-CAP-01, GATE-BOOKS-FACAP-01, GATE-OUTBOX-CRASH-01 (b), GATE-CRASH-01 (pinned fa), GATE-GEN-01 (financial), GATE-BOOKS-GENEALOGY-01 (M3), GATE-TP-01 (M3 part), GATE-FIDELITY-SAMPLE-01 (FC-1 through the bridge); KILL-FA-LOOP tested |
| BD-083 | Company liquidity and options; Fence M3 rows; workbench study; Shadow VOI calibration; reduction tests in use; suite M3 legs | BD-075, BD-077, BD-046a, BD-088 | GATE-CAP-08, GATE-FENCE-03 (M3), GATE-WORKBENCH-01, GATE-OBS-02, GATE-TWIN-COLLAPSE-01 (applied), GATE-SUITE-CONF-01 (M3) |
| BD-049 | **M3 exit review** | BD-039, BD-046…BD-048 (including BD-046a–c), BD-080…BD-083, BD-088 | every §41.4 gate has a terminal record under §41's rule (IR-28 G01); BD-053's latest record cited |
| BD-050 | FC-4 company tier, capital desks, typed controls | BD-049 | GATE-CAP-01, GATE-CAP-02, GATE-CAP-03, GATE-CAP-04, GATE-CAP-06 (M4), GATE-GYM-TERMINAL-01 (Network), GATE-FIDELITY-SAMPLE-01 (FC-4) |
| BD-051 | Month-24 real-lane adjudication | BD-010, BD-069 | GATE-FCST-03: a pass, an `InsufficientEvidence` verdict, or KILL-FCST-1 on a powered null |
| BD-052 | **M4 exit review** | BD-050, BD-051, BD-046c | every §41.5 gate, including GATE-TWIN-LANE-01's rerun, has a terminal record under §41's rule (IR-28 G01); BD-053's latest record cited |
| BD-053 | Quarterly sibling drift record (recurring) | — | GATE-SUB-DRIFT-01 |
| BD-054 | Economic core types and fixtures in `fconc-core::econ` | BD-005 | GATE-ECON-01 (toy), GATE-POST-01 (toy), GATE-POST-03 (toy); FX-POST-IDENT-01, FX-DISC-01 |
| BD-055 | Evidence product types: origins, transform ceilings, ConfLabel lattice, determinations, UnmodeledRisk | BD-006 | GATE-CONF-LATTICE-01, GATE-DETERM-01 (toy), GATE-UU-01 (toy) |
| BD-056 | Exact quantities: decimal-string integers, QuantizationEvent, numeric profiles, tz pins | BD-005 | GATE-QTY-EXACT-01, GATE-WIRE-LOSSLESS-01 (leg a), GATE-NUMPROF-01 (toy), GATE-TZ-01 |
| BD-057 | Crash-consistent publish and restore | BD-008 | GATE-CRASH-01 (journal and CAS) |
| BD-058 | Proper scores, archive availability, identity evidence model (the size simulation is BD-002a's) | BD-009 | GATE-SCORE-01, GATE-DATA-AVAIL-01, GATE-ID-CONF-01 |
| BD-059 | AcceptanceProtocol and obligation graph (toy); recompute of the old-chain optima | BD-015 | GATE-QC-PROT-01 (toy algebra), GATE-QC-RECOMP-01 (toy) |
| BD-060 | Normative registry, generated docs, milestone DAG, review capsule, kill coherence | BD-004, BD-090 | GATE-SPEC-EXEC-01, GATE-MS-DAG-01, GATE-ATLAS-DAG-01, GATE-CAPSULE-01, GATE-KILL-COHERENCE-01 |
| BD-061 | Closures, DSR release path, suite schemas, FQ mass seam and its schema-diff warning; no FA packages in any lock; dual provenance records | BD-004, BD-011 | GATE-CLOSURE-01, GATE-REL-DSR-01, GATE-SUITE-CONF-01 (FC side), GATE-FQ-MASS-01, GATE-FQ-IFACE-00 (M0: `check-fq-schema`), GATE-FA-02, GATE-PROV-01 |
| BD-062 | Kiln species balance and Eq. H-3 with nc terms; three-valued status; IRS Notice 2026-50 | BD-005 | GATE-KILN-SPECIES-01 (M0), GATE-REG-05 (M0), GATE-REG-06 |
| BD-063 | Twin capacity measure and identifiability toy fixtures | BD-005 | GATE-TWIN-CAPM-01, GATE-TWIN-IDENT-01 (toy) |
| BD-084 | `fconc-fsim-worker` (`workers/fsim/`): matdb parity from M2, ShiftedMobility and Bond oracles (WP-34) | BD-036, BD-018 | GATE-MATDB-01 (worker, M2); GATE-FC-FSIM-RECONV (conditional: only before an fs-* Consume move; if unmet at M3, KILL-FC-FSIM-CONSUME is recorded and Consume stays closed) |
| BD-085 | fsqlite projection service; conservation over the M1 kernels | BD-017, BD-024, BD-068 | GATE-LEDGER-01 (fsqlite projection), GATE-CONS-01 (kernels) |
| BD-086 | Quality depth: variance components, specification ingestion, held-out material data | BD-036, BD-066 | GATE-QC-VC-01, GATE-SPEC-01, GATE-MAT-DATA-01 |
| BD-087 | MCP sidecar with parity (WP-23) | BD-036, BD-032 | GATE-PARITY-01 (MCP leg), GATE-WIRE-LOSSLESS-01 (leg b) |
| BD-089 | Scripted FA double and Sim outbox: deterministic `fa --json` replies, and the `fa_intent` and `fa_bridge` `ToyFixture` legs that the M2 FA legs run on (IR-28 G06) | BD-036, BD-008 | the double replays FX-FA-POST-01 and FX-FA-STAT-01 deterministically, and the Sim outbox journal survives a scripted crash, ready for BD-044's and BD-077's M2 legs |
| BD-088 | TUI and operating workbench: `fconc-tui`, `fconc workbench serve`, its panes and first-divergence trace (WP-23, WP-33) | BD-036, BD-069, BD-070, BD-087 | the workbench renders a Sim world's timeline and GATE-GEN-01's divergence trace through FC's decoder, ready for BD-046b's parity and lossless legs |
| BD-090 | Gate-record writer and end-to-end harness: `fconc-core::gaterec` (`GateRecord`, `GateVerdict`, `RunLogEvent`) and the JSON-lines run log that every gate's e2e test writes through (FMT-GATEREC-1; IR-29) | — | FX-GATEREC-01 passes: a record recomputes byte-identically from its run log alone, and an edited record or log fails; the harness runs a gate's positive and negative e2e and writes both records |
| BD-091 | Green HEAD and kept gate records: repair the sealer build, the four red checks and the four failing tests, then `tools/head_green.py` | BD-090 | GATE-HEAD-GREEN-01, GATE-REC-KEEP-01; the sealer compiles and its own tests run (§44.2) |
| BD-092 | Forecast tape operations: `tape_due.py`, the release calendar, the miss record, and the January 2027 acts | — | GATE-TAPE-OPS-01; every January 2027 act of §44.3 done in its window or recorded as missed; the GHGRP publication-delay policy fixed; OPEN-TAPE-01 and OPEN-TAPE-02 answered or their defaults recorded (§44.3) |
| BD-093 | Settlement and scoring for the five registered lanes that have none (USGS origin and clinker, C30, ready-mix, MSHA) | — | GATE-TAPE-SETTLE-01; `forecast_lanes.py --check` passes (§44.4) |
| BD-094 | Durable first prints: recover or record the five missing captures, then a two-volume store | — | GATE-ARCHIVE-DUR-01; a recovery or loss record for each of the five missing files; OPEN-ARCHIVE-01 answered or its default recorded (§44.5) |
| BD-095 | Real rights evidence: archive the terms, then remove 18 placeholder digests, and check the real registry | — | GATE-RIGHTS-EV-01 (§44.6) |
| BD-096 | The sealer under attack while it runs: measured separation, pins over the socket, its own clock, bounded feedback, no stalls | BD-091 | GATE-SEAL-LIVE-01; OPEN-SEAL-HOST answered or its default recorded (§44.7) |
| BD-097 | Close M0: settle the scope of each open M0 gate, reopen what regressed, and build the M0 remainders | BD-091, BD-095 | each open §41.1 gate has a written M0 remainder and that remainder is built; no M1 text is left in an M0 bead; every M0 gate bead has a kept record; the unit-basis kill is reported honestly (§44.8) |
| BD-098 | A dispatch engine fit for scoring: a day engine in `fconc-world`, property tests, and every small case | BD-103 | GATE-DSP-INVAR-01; FX-DSP-FIT-02…05 pass on the day engine (§44.9) |
| BD-099 | The first closed loop: a seeded day, a dispatcher interface, two policies, dollars, and a paired comparison | BD-098 | GATE-LOOP-01; an outside process plays one day through the same interface; it starts before the M0 exit, as a toy (OPEN-LOOP-01, answered 2026-12-22; §44.10) |
| BD-100 | Surfaces that tell the truth: `doctor`, release verification, ledger recovery, status text and the README's examples | BD-091 | each of the six items of §44.11 is repaired, with a test that failed before the repair |
| BD-103 | Seven confirmed defects: the dispatch deadlock, a rule that stops binding early, an identity score that reads later evidence, and four more | BD-091 | each of the seven items of §44.15 is repaired, with a test that failed before the repair; FX-DSP-FIT-01 passes |
| BD-102 | The first plant table: the 99 US cement ids in the archived MSHA file that are not abandoned and the one kiln that MSHA codes otherwise, traced cell by cell, with links to EPA sites and the 2023 kiln reports | — | GATE-TWIN-TABLE-01 (§44.13) |
| BD-104 | The gym entrance: the commands an outside agent uses, from the task list to its receipt | BD-099, BD-105 | GATE-GYM-ENTRY-01 (§44.16) |
| BD-105 | The sealer plays the policy: its own worker runs the submitted bytes on hidden days and values them | BD-017a, BD-096, BD-099 | GATE-SEAL-PLAY-01 (§44.16) |
| BD-106 | Source content read once: typed, traced `FMT-SNAP-1` snapshots of the archived files, reached by `fconc mirror` and `fconc ingest` | BD-094, BD-095, BD-102 | GATE-SNAP-01, on FMT-SNAP-1 as §33.4 defines it; the IW-11 lanes registered or dropped by the owner (§44.17) |
| BD-107 | Cement terminals from EPA's facility registry and the state lists that may be copied | BD-095, BD-102 | GATE-TWIN-TERM-01; OPEN-DATA-TX and OPEN-DATA-LISTS answered or their defaults recorded (§44.17) |
| BD-108 | The best any dispatcher could do: a floor on cost, a quieter paired score, and an alarm for hidden foresight | BD-099 | GATE-DSP-CEIL-01 (§44.21, §44.22) |
| BD-109 | Heat in placed concrete: FrankenSim solves a real section through its real weather, checked against its thermometers | — | GATE-TWIN-HEAT-01 (§44.23) |
| BD-110 | The load on its way: concrete temperature, slump, age and drum turns from batching to discharge, from published measurements | BD-099 | GATE-TWIN-LOAD-01 (§44.24) |
| BD-111 | One named kiln: gas, bed and shell temperature along its length, checked against its published measurements | — | GATE-TWIN-KILN-01 (§44.24) |
| BD-112 | Real weather at the plants: a year of measured hours from the nearest complete NOAA station, used by the gym's loads and for drying | BD-102, BD-110 | GATE-TWIN-WX-01 (§44.25) |
| BD-113 | The least that cement must travel: every ton from USGS's districts and the ports to the counties for the fewest ton-kilometres, proven, and what the loss of a district or port adds | BD-102 | GATE-TWIN-HAUL-01 (§44.26) |
| BD-114 | Where concrete is mixed: the places that hold a permit under the ready-mix code, from EPA's registry, set against Census's counts and OSHA's plants | BD-102, BD-113 | GATE-TWIN-RMX-01 (§44.27) |
| BD-115 | A dispatch day on a real map: the plants of one real operator, homes and streets of one county | BD-099, BD-114 | the map is rebuilt byte for byte from the archived files; two programs play the same days on it to the same log; those days keep the rules of GATE-DSP-INVAR-01 (§44.28) |
| BD-116 | Sites that test the slump of every load, add water once and refuse what is off | BD-110, BD-115 | two programs play such days to the same log, money, tickets and readings; the days keep the rules of GATE-DSP-INVAR-01 and stay below the ceiling; every pour is within the tolerance; the share refused is set beside NRMCA's survey, with how far it depends on the loss curve (§44.29) |
| BD-117 | What a change in a state's demand or a stopped kiln does to the shipments of USGS's districts, measured on its months since 2004 | BD-112, BD-113 | the table is rebuilt byte for byte from the archived reports; its last year equals another program's reading of the newest workbook; planted effects are found again; the command and the table's builder give the same tons; the errors on years held back are printed (§44.30) |
| BD-118 | Cement that went by rail between regions, from the railroads' public waybill sample, and the map of who supplies whom tested on it | BD-117 | the table is rebuilt byte for byte from the archived waybills; its tons are added up again another way; made-up samples spread as the printed errors say; tons and revenue stand beside USGS's and the railroads' own; no row gives tons to a plant (§44.31) |
| BD-119 | What it costs to bring cement from each plant and port to each county by truck, train and barge, on measured ways and at public rates | BD-118 | the table is rebuilt byte for byte from the measured ways, and those from the archived maps; its lines of cost and cheapest ways are worked out a second time; miles stand beside the waybills' and the rivers' mile marks; the command gives the program's answers to the cent; no row says who supplied whom (§44.32) |
| BD-120 | How real kilns stop and start again, by the hour, from two plants' filings to EPA, and the hours that every kiln stack ran in a year | BD-102 | the table is rebuilt byte for byte from the hours of the filings; these add up to the totals that the plants stated; Glens Falls stands among the country's kilns by its yearly reports; the command gives the program's answers; no row says why a kiln stopped (§44.33) |
| BD-121 | How much cement and clinker each USGS district had in stock at the end of each month from 2005 to 2023, between the yearly counts | BD-117 | the table is rebuilt byte for byte from the yearbooks' numbers; the path meets every count; a hidden count, a year without a count and the season are tested against simpler guesses and printed; the command gives the program's answers; no row names a plant (§44.34) |
| BD-122 | What a ton of cement sold for before delivery in each USGS district from 2003 to 2023, and how full its kilns were | BD-119, BD-121 | the table is rebuilt byte for byte from the yearbooks' numbers; the rows meet USGS's totals; rows that contradict themselves are listed with the number used; the links to the sea and to full kilns are tested on what was left out and printed; the command gives the program's answers; no row names a plant (§44.35) |
| BD-123 | What US cement kilns burned from 2003 to 2023, the heat and CO2 of it and the power of the plants, and what another fuel would have changed | BD-121, BD-122 | the table is rebuilt byte for byte from the numbers of the yearbooks and of EPA's workbooks; the CO2 is set against what the plants reported, with the years outside named; what the unknown wastes leave open is printed as two ends; planted effects are found; the command gives the program's answers; no row names a plant (§44.36) |
| BD-124 | Which districts of kilns and which ports would send less or more if demand changed for years | BD-117, BD-119, BD-122 | the table is rebuilt byte for byte from the numbers of the yearbooks; the rule is judged on years that it was not fitted on and set against rules that know no places; numbers that were planted are found; what the years do not bear out is refused or named; the command gives the program's answers; no row names a plant (§44.37) |
| BD-125 | Two years of the country's cement run month by month from what each area wants | BD-117, BD-121, BD-124 | the table is rebuilt byte for byte from the monthly reports; the numbers are judged on years that they were not fitted on and set against rules that know no places; numbers that were planted are found; a replay of a judged year never uses its own half's numbers; what a run cannot say is named; the command gives the program's answers; no row names a plant (§44.38) |
| BD-126 | How hot a thick pour gets inside, and how warm its concrete may be when placed | BD-112 | every measured pour names its report and page; the table is rebuilt byte for byte from the archived numbers; each group of pours is judged by numbers fitted on the other and set against the published equations and the trade's quick rule; the margin holds in each group by itself; what the rule cannot say is named; the command gives the program's answers (§44.39) |
| BD-127 | How strong a concrete gets after its mix is changed, and how much cement a strength needs | BD-112 | every measurement names its author, licence and digest; the table is rebuilt byte for byte from the archived files; the rule is judged on studies left out of the fit, on 43 US concretes and on the swaps of four US reports, and set against ACI's table and "no change"; swaps that it cannot tell are refused; the range holds for each kind of change; the command gives the program's answers (§44.40) |
| BD-128 | Which coal units stop, and how much of the fly ash near a county is left | BD-102 | every file names its address, digest and date; the table is rebuilt byte for byte from the extracts; earlier lists are judged by the coal burned afterwards, against rules fitted on lists before them, and the record goes with every answer; closings filed and closings only announced are told apart; units past their date, units without coal and plants without a sale are told as such; the command gives the program's answers (§44.41) |
| BD-129 | How long concrete needs for a strength when it is colder or warmer than in the laboratory | BD-112 | every strength names its document, digest and pages; the rule is compared with the plain age and with two rules in use on the same tests, cold and warm apart; the tests that it was chosen on and those that judge it are told apart; nothing is told where the rule fails on the tests; the command gives the program's answers and says that it releases no forms (§44.42) |
| BD-130 | How many trucks a ready-mix business is best off with | BD-108, BD-125 | the days come from the engine that the gym plays, with two dispatchers, and a second engine finds the same rows; the seasons and the two surveyed costs name their sources, and the two assumed prices can be changed; the best fleet is no luck of the days: its standard error, from four quarters of them, is below 3 trucks; why `nearest` needs more trucks is shown by a rule written down before; no best fleet lies at the end of what was played, or the question is refused; the nation's cubic yards a truck and year lie within a quarter of the measured ones, by a rule written down before; the command gives the program's answers (§44.43) |
| BD-131 | Which federal rules bind a cement or ready-mixed concrete plant on a day, by what was known on a day | BD-062, BD-102 | every fact names its document, its words and the day on which it could be known, and the words stand in the document; the wordings and days agree with the printed editions of the Code, or the document that explains the difference is named; the answer needs both days and takes nothing from a younger document; what is not known about a kiln is asked for and never told as No; a proposal binds nobody; no answer says that a plant complies; a second program finds the same answers from the dates alone (§44.44) |
| BD-132 | What the ash of a kiln's fuels does to its clinker, and the feed that it needs | BD-123 | every burn, coal and delivery names its document or file, with pages where it was typed; nothing is fitted; the rule is compared with the feed alone on every burn that has both feed and clinker, by its average and from burn to burn apart, and beside the difference of two laboratories; a coal's ash is taken from the counties that sold it; a fuel's heat and ash must be known, on the gross basis; the command gives the program's answers and says what the burns do not show (§44.45) |
| BD-133 | The cheapest raw mix for a wanted clinker, with the fuel's ash in it | BD-020, BD-132 | the windows are the clinker's and hold for every set of assays; magnesia and alkalis are limited in the clinker, sulfur and chloride in the feed, and an analysis that is missing is refused and never zero; every answer is proved, and a second program with another solver finds the same recipes; what a limit costs comes from solving again; without a mix the answer names the limits that clash and how far each alone would have to give (§44.46) |
| BD-134 | What a whole kiln line burns, and what a change to it saves | BD-062, BD-132 | fuel is an answer and never an input; heat and mass close, dust included; the program stands beside four lines that others measured or worked out, and its misses are told part by part; a stage more or less changes the fuel as the European reference document says; two programs give the same answers; what was not printed and had to be assumed is named for each line (§44.47) |
| BD-135 | How deep the sea's salt gets into sound concrete, and which mix keeps it out better | BD-127 | every number names its publication and page; the rule is judged on each coast by a fit that has not seen it, beside one number for all mixes and beside Life-365's; depths and the comparison of two mixes both carry ranges; what no concrete behind the rule had is refused, with road decks and sea air; no service life is told; two programs give the same answers (§44.48) |
| BD-136 | Who controlled each cement plant, and from when to when | BD-102 | every spell is MSHA's line; every sale has USGS's words and page; the days are counted against USGS's, with those that fail named; the number of plants is held against USGS's yearly counts; no person is named; the program and a second one agree (§44.49) |
| BD-137 | When concrete sets that is colder or warmer than in the laboratory | BD-129 | every time names its document, digest and pages, and what was worked back or read from a drawing is told apart; the rule is judged on each document by a number that the others give, beside the trade's rule of thumb, the usual number for strength and no change; temperatures that change by the hour are among the tests; the paving jobs are told apart from the laboratories; the answer has a range and says how often tests fell outside it; the command gives the program's answers (§44.50) |
| BD-138 | What average a mix should aim at, by what real tests did after a record of the same mix | BD-127 | every list names its address and digest, and the file of tests names no person; the usual rule stands beside what the tests did, what independent tests would do and what the same tests do in random order; the season is told apart if the months are known; what is told is held against what even and uneven records saw; margins of earlier years are tried on later ones; the aim is never told below the rule's; prices are the asker's; the command gives the program's answers and refuses records that the tests do not know (§44.51) |
| BD-139 | What an early break of a concrete says about its 28-day test | BD-138 | each pair is two tests of one sample; each year is told from what was known before it began, and contracts by numbers fitted without them; the rule stands beside the two printed curves at each age; told chances are held against what came, by year and age and at the strength really required; early breaks without a later test are counted; the drift over the years, the season and the weight of own pairs are told; concretes of other places are told without a new fit; the command gives the program's answers, refuses what the samples did not have, and accepts no concrete (§44.52) |
| BD-140 | A dispatch day of one's own plants, trucks and orders, played many times over | BD-099 | the file gives every drive and every discharge limit, and a missing limit is refused; no planned load leaves a plant that is too far for its order; every figure of an order is told for half of the days and for nine in ten, with the days on which a limit was broken; the same days are played with other fleets; days that the gym draws are played as before; random supplied days keep the rules of the engine; the command and a second program give the same figures; its scope is `Sim`, it says where the spread comes from and that no real day was held against it, and it sends nothing (§44.53) |
| BD-141 | When to run a cement plant's mills by the hour's price of electricity | BD-102 | every hour of the prices is there and rebuilds from the operator's files, whose terms allow the use; a plan costs the least of all patterns of hours, tried one by one on small cases; the plan's numbers are chosen on earlier days than those it is told on; a mill run without a look at the prices, a timetable and a plan that knows every price stand beside it, with the same breakdowns; what is left in the silo is counted; the commands and a second program give the same answers; it says that these are no bills and which numbers are assumed, and it sends nothing (§44.54) |
| BD-142 | When a cement plant's kiln should have its yearly overhaul | BD-120, BD-121 | the stops are those of a real kiln by the hour and the misses of sales those of real regions, and both rebuild from the tables of the two units; every week of the year is tried with the same played years; the caller's own date, other stores and a year without an overhaul stand beside the best one; a year worked out by hand comes out of both programs; a simple rule for the date is held against when real kilns stood, and the result is told even though it is bad; the command says what is real in its years, what is left out, and that no plant was held against it (§44.55) |
| BD-143 | What a mill costs on a tariff that charges for the highest load | BD-141 | the tariff in the example is a real one, with its source and digest in the plan; the cheapest rule is exact for random breakdowns and not the best of some tries; the second program is held to a sum over every breakdown of short spans and to drawn luck, and the command to that program on four tariffs; running until the silo is full and never running in the dearest hours stand beside the cheapest rule; the crew is told with what in the silo to start; a month's charge is counted once and begins anew with the next month, also after a repair; the command says what a bill has that is not in it, and that no bill was held against it (§44.56) |
| BD-144 | Whether a cement plant's stock lasts from today on | BD-142 | the plant starts with what is in its stores today, with its kiln running or standing, and with an overhaul that may be under way; bought clinker comes on its day, and what finds no room is counted; it is told how often, by when and by how much cement runs short, and the stock at the end of each month for comparison with the caller's own count; other weeks for the overhaul meet the same plays, and the stock on the last day stands beside each, so that a late one does not look better than it is; the misses of sales are tried on years that they do not come from, and the result is told even where it is bad; days worked out by hand come out of both programs; the count of plays is not called a chance (§44.57) |
| BD-145 | Where cement comes ashore, what the docks can hold and how long ships lie there | BD-107, BD-119 | each of the year's 365 files is named with its size and digest; no ship's name or number is in the repository; the Corps' words stand beside each number read from them; a ship counts for cement only with a reason that its row names, and the count stands beside customs' tons by month, also where the two do not fit; the rules are tried on made-up ships, and a month in which customs saw no cement is looked at; barges, docks that nothing points to and the age of the surveys are named as what is missing (§44.58) |
| BD-146 | What a ton of cement and a yard of concrete cost to make, and what a ton loses that is not made | BD-122, BD-123 | each file of the Economic Census is named with its size and digest; the rules on when a year's dollars may be used are written down before the results, and a year that fails them has none; two ways to dollars a ton stand side by side; a number that Census withheld is null and is worked out nowhere; the command says that it is an industry's mean and no plant's cost, and what the costs leave is not called profit (§44.59) |
| BD-101 | Independent verification of every M0 gate, with planted breaks of the real artifact | BD-091, BD-092, BD-094…BD-097, BD-100, BD-103 | GATE-M0-VERIFY-01; OPEN-M0-VERIFY answered or its default recorded (§44.12) |

Beads BD-054…BD-063 are M0 work and BD-064…BD-083 are M1–M3 work. BD-084…BD-087 come from the fresh-eyes round
(IR-27): BD-085 is M1 work and the others are M2. BD-002a, BD-088 and BD-089 come from the second fresh-eyes round
(IR-28 G12): BD-002a is Week-1 work that waits only for BD-001's witness choice, BD-088 is M2–M3 work and BD-089 is M2
work. BD-090 comes from turning this table into the issue graph (IR-29): it is early M0 work with no dependencies, and
every gate's end-to-end test writes its record through it. BD-091…BD-146 come from the reality check of 2026-12-22
(IR-31; §44): BD-093, BD-098, BD-099, BD-102 and BD-104…BD-146 are M1 work and the others are M0. New beads are
numbered so that the existing ids keep their meaning; dependencies, not numbers, give the order.

## 44. The reality-check bridge (2026-12-22; IR-31)

This section says what the 2026-12-22 reality check found at commit b4231ae and defines the work that closes each gap.
Its beads are BD-091…BD-146 in §43. Apart from BD-108…BD-146 it adds no product scope: every item repairs, proves or
connects something the plan already promises, or keeps evidence that cannot be collected twice.

### 44.1 What the check found, and the rule it adds

- **Real and useful.** `fconc` compiles. It has 46 read-only verbs over exact calculators (mix, raw mix, acceptance,
  load limits, driver hours, economics), two dispatch replay engines and a crash-tested ledger. 392 public forecasts
  are registered, and each was witnessed before its cutoff.
- **Not built.** No `fconc-world`, `fconc-gym` or `fconc-materials` crate existed at b4231ae (`fconc-world` came
  after, as the toy of §44.10). No code generated a day of orders, no policy interface existed, no policy had been
  scored, and no plant record had been computed from real data. The plan named 287 commands, and 256 of them were not
  registered.
- **Broken.** `fconc-sealer` has not compiled since merge 276b06a (2026-12-13): five errors, seen in a remote build.
  `check-all` at b4231ae passes 58 of 62 checks. The four failures are in GATE-CONTRACT-01 and GATE-TICKET-LIMIT-01,
  both closed, and in GATE-OT-01. GATE-SEAL-01 passes: its check searches source text and never runs the sealer.
- **Decaying.** The last capture is dated 2026-12-06. Two registered targets have been published since then (PPI for
  November and StatCan ready-mix for October) and neither is archived. Five captures (1.5 GB) are missing.
- **148 promised goals were checked.** 32 work, 116 do not or are unproven, and 20 had no bead that must deliver them.
  The list is `planning/integrate/reality_check/VISION_CHECKLIST.md`.
- **M0 is open for reasons no bead covered.** 33 of its 59 gates were closed. 19 open ones wait for an independent
  verification that no bead assigned. The last closure was 2026-12-04, and 77 commits have landed since 2026-12-05.
- **Rule (IR-31).** A gate checks the artifact it names, by running it, and not a description of the artifact. A
  bead closes on a record made at a named commit and kept in the repository. A check that cannot fail when the real
  artifact is broken is not evidence. Work whose data disappears if it is late comes first.

### 44.2 A green HEAD and kept gate records (BD-091)

- **Why.** Two branches changed the sealer's `validate_identifier` and `append_transcript`. The merge kept the
  callers of one and the signatures of the other. Ten commits followed, several with partial test claims, because
  the full build was being killed for memory. On 2026-12-22 the CLI built remotely with `-j 1` in 13.5 minutes.
- **First step.** Repair the five call sites in `crates/fconc-sealer/src/lib.rs`: three `validate_identifier` calls
  need a length of 128, and the `PinBound` and `CampaignClosed` entries need named JSON fields. Then run the
  sealer's own tests.
- **Second step.** Clear the four red checks and five clippy errors (`collapsible_if` in `dispatch/simulation*`).
  Fix the code, or a checker shown to be wrong; never loosen a pass rule. `fconc-cli` emits refusals 117 and 864,
  which belong to `fconc-core`; `noclaim.rs` uses module `claim`; the checker cannot read two `DischargeTerm::new`
  calls; and GATE-OT-01 counts a local Unix socket as a network API, while §27.8 requires one. Name the exception:
  the sealer's three socket files and one client module in the CLI (§44.11), Unix sockets only.
- **Third step: four failing tests** (run at b4231ae). Two repeat the checks above:
  `e2e_gate_contract_01_positive_and_planted_negatives` and `e2e_xtask_check_all_binary`.
  `compiled_forecast_inventory_reproduces_from_pinned_source_records` fails because `lanes.json` is stale; run
  `forecast_lanes.py --write`. `saved_optimal_results_reject_forged_physics_metadata_costs_and_dual_proofs` is wrong
  itself: all 11 forgeries are rejected, then it reorders the envelope's top-level keys and expects acceptance, which
  FMT-ENV-1 forbids. Reorder keys inside `data` only, and add a case where reordered top-level keys are refused.
- **The green record.** `tools/head_green.py` exports the commit with `git archive` and sends it to one worker as one
  `rch` job, so uncommitted files cannot help it pass. The job runs, in order: the workspace build, each package's
  tests, clippy, `check-all`, the four gates of the dispatch day (`check-gym-loop`, `check-day-rules`,
  `check-twin-load` and `check-day-ceiling`), `check-ot-egress`, `check-certificates`, the README's commands
  (§44.11), the generated-file check and every Python test under `crates`, `planning` and `tools`. It records each
  step's exit code, test counts and log hash. `xtask check-head-green` then judges the whole record on the worker.
- **It reads `rch` correctly.** Only the outcome `refused` means that nothing started; the tool then asks again. A job
  cut off by a limit leaves its remaining steps `NotRun`, never a pass. Stopping the tool withdraws its request.
- **Kept records.** `check-all` writes to `target/gate-records`, which git ignores, so no terminal record survives.
  `head_green.py --keep` copies a green run's records and run logs to `archive/gate-records/<commit>/`, only for a
  commit on `main`, and `xtask check-rec-keep` recomputes them.
- **Cost control.** One full record covers every bead closed at that commit, and each milestone exit needs one. In
  between, run the crates touched and say so. No CI workflow is added.

### 44.3 Tape operations: capture, register, witness, on time (BD-092)

- **Why.** A first print not captured, or a target not registered before its cutoff, is lost for good. The tools
  exist; nothing says when to run them.
- **`tape_due.py`** (offline; the clock is an argument) reads the writers' calendars, the manifest and the tapes.
  Per lane it prints the next act, its window and one state: `NotYetPosted`, `Upcoming`, `Due`, `Done` or `Missed`.
  It exits nonzero when an act is due within 3 days or was missed unrecorded. Misses go to the append-only
  `archive/forecasts/tape-ops/misses.jsonl` with lane, target, window and cause, and count against the lane's
  planned n. (A subfolder, because three readers take every `archive/forecasts/*.jsonl` file for a tape.)
- **Already missed.** The November PPI edition of 2026-12-15 was not captured on its day, so its six pairs cannot
  settle. A second RL-CON-03 miss within six months fails GATE-TAPE-OPS-01, and bls.gov refused the capture tool
  (HTTP 403) on 2026-12-22, so the capture due on 2027-01-14 is at risk.
- **Two captures settle 360 of the first 392 rows:** the October USGS report settles 194 (poll until it posts), and the
  first MSHA hours file after 2027-01-15 that holds the fourth quarter settles 166. The first-quarter target needs
  that file too.
- **Other acts, UTC** (writers' tables; re-read the publisher's page first): C30 November captured after
  2027-01-04T15:00 and the next target witnessed before 2027-01-30T15:00; December PPI witnessed before
  2027-01-12T13:30 and captured on 2027-01-14; November ready-mix witnessed before 2027-01-13T13:30; October
  ready-mix captured before 2027-01-15T13:30; November USGS witnessed before 2027-01-14T00:00; first-quarter MSHA
  before 2027-04-15T00:00.
- **November USGS.** A target cannot be registered twice. On 2027-01-10 use the newest report held; August's is
  allowed.
- **What Month 24 can show** (DERIVATION). At the registered effect, 0.3 SD, the registered test has at most 4.1%
  power. Even a perfect test (independent months, known variance) has 17.8%; 80% needs 0.66 SD, or 117 months.
- **GHGRP delay policy, registered 2026-12-22** in `archive/regulatory/EPA-09-RY2025/`. EPA released RY2017…RY2023
  between 185 and 223 days after their deadlines, so the RY2025 window is 2027-09-11 to 2027-10-19. RY2024 is still
  unpublished after 571 days, so an expired window means late, not ended. Still owed: two of the three
  IW-11 lanes (§44.17).
- **OPEN-TAPE-01.** May the late November PPI workbook (Last-Modified 2026-12-15) settle its six pairs? The default
  stands since 2026-12-22: no.
- **OPEN-TAPE-02.** Who runs the calendar? The default stands since 2026-12-22: no scheduler; each session starts
  with `tape_due.py`.

### 44.4 Settlement for every registered lane (BD-093)

- **Why.** At b4231ae, 392 rows were registered and settlement code existed for one lane, PPI, which held 12 of
  them. The other 380 would have reached their release date with nothing able to score them.
- **Order.** The captures of §44.3 cannot wait. This code depends on none of them: it is written and tested on the
  archive, so it can start now.
- **What it is.** `tools/week1/settle.py`, with one reader per publisher. It finds the edition that first published
  the target period, reads the registered cells, and applies the transform the registration used. Each pair gets one
  status: `Resolved`, `PendingOriginalRelease`, `Missed`, `RetrospectiveEdition`, `ConflictingEditionVersions`,
  `ValueUnavailable`, `SeriesAbsent`, `NotWitnessed` or `AbsenceAtCutoffNotShown`.
- **How a first print is recognized.** PPI: the dated workbook captured on release day. C30 and USGS: the workbook
  whose newest month is the target. StatCan: the release time it stamps on the target month. MSHA: the first file
  captured after the cutoff. USGS posts no release time, so an archived listing must also lack the report at or
  after the cutoff. For MSHA, the file's own date must not precede the cutoff.
- **Scoring.** The registered score is the weighted quantile score, for the candidate and the baseline, in exact
  decimal arithmetic. The result is a per-row loss difference. It is never a skill claim: the lanes stay
  `DescriptiveOnly` until their registered analysis (§10.7).
- **Known answers.** Each lane has a hand-computed settlement from an archived month. A planted revision (the same
  file with one changed cell) must come out as `RetrospectiveEdition` or `ConflictingEditionVersions`. For MSHA a
  later file changes nothing, because the registered rule takes the first.
- **Unavailable cells.** A suppressed, withheld or missing published value is its own outcome. It is not zero, and
  it does not remove the row from the denominator.
- **Where it goes.** Final statuses are appended to `archive/forecasts/settlements/` with the clock they were
  settled at, and recompute from the evidence of that moment. `fconc forecast lanes` lists them, and
  `fconc forecast replay` scores the same batch in Rust.

### 44.5 Durable first prints (BD-094)

- **Why.** Five manifest rows pointed to `$BIG_SCRATCH`, a scratch directory, and by 2026-12-22 none of the five
  files was there: EPA-01 (1.37 GB, all FRS facilities), EPA-16, EIA-01, EIA-02 and MSHA-02. Finishing the plant
  census (BD-033) and re-deriving the mill hours both need these files.
- **Steps 1 and 2, done 2026-12-22: recover, or record the loss.** Four files came back with the recorded digests:
  EPA-16 and EIA-01 from their publishers, EIA-02 from the Wayback Machine and MSHA-02 from another disk. EPA-01's
  first file was not found on the searched disks or in the Wayback Machine. EPA now serves the file of 2026-12-08,
  archived as a new vintage; `archive/first-print/losses.jsonl` says what was lost and what replaces it. The old
  manifest row stays, and a replacement is never presented as the original capture.
- **Step 3: a real store.** Local-only objects live in `<store>/<sha256>/<name>`. `archive/first-print/stores.json`
  lists the stores; today there is one, `~/.local/share/franken_concrete/objects`. A second one on another volume is
  one more line in that file and one `objects.py put`.
- **Step 4, done: check it.** `tools/week1/objects.py verify` reads every size each time and hashes every object at
  least once a month, and `tape_due.py` calls it. A missing or altered object is seen in the next session and not at
  the milestone exit.
- **OPEN-ARCHIVE-01.** Where is the second copy? Default: a second local volume the owner names; until then the gate
  stays open. Nothing is uploaded to an outside service without the owner's decision.

### 44.6 Rights evidence that is real (BD-095)

- **Why.** `registries/sources.toml` granted rights for 19 rows. The rule is that a source without a terms digest has
  only `Access`. At b4231ae, 12 digests were the SHA-256 of an empty string, 6 were typed patterns such as
  `a1b2c3d4…`, and 1 was empty. GATE-DATA-01 passed because its fixtures are synthetic; nothing read the real file.
- **Step 1: collect the terms first.** Save each publisher's terms page or licence under `archive/terms/<sha256>/`
  with its URL and capture time. A federal work with no terms page records 17 U.S.C. 105 and the publisher's own
  statement. The federal and StatCan pages are short and cover every lane in use, so start there. Where a publisher
  refuses automated requests (BLS, Labor, EIA), the Internet Archive's copy is stored and its row says so.
- **Step 2: then remove the false evidence.** Any row still without a stored file gets an empty digest. The rule
  then refuses everything but `Access` for it, analysis included, so doing this before step 1 would stop work in
  progress.
- **Step 3: read the real registry.** `check-rights-ev` loads the file, resolves every digest to a stored file and
  hashes it. `capture.py` reads its tiers from the same file, and refuses a source it may not keep before it asks.
- **Step 4: re-derive the grants.** Each per-operation grant cites a clause quoted from a stored page. A grant without
  a clause becomes `Unknown`, and an obligation that a cited clause imposes must be on the row. What the terms
  settled: EIA-01 was `T4` in Appendix F, and EIA puts all its data in the public domain, so it is `T1`. StatCan's
  tables carry the Statistics Canada Open Licence, not OGL-Canada. That licence forbids linking its data with others
  to identify a person or business, so a twin row may not infer a plant's output from a suppressed StatCan cell.
- **Step 5: clean the list.** EC3-01, MATDB-NCND-01 and UNHASHED-01 were test cases, and stay only in the old
  registry kept as a fixture. `BLS-01..08,14` is nine sources with one label, for the manifest rows that use it. A
  source that is not listed refuses, so rows for the plan's other sources are added when each is first used.

### 44.7 The sealer, attacked while it runs (BD-096)

- **Why.** No score is trustworthy unless the sealer holds. Until 2026-12-22 the operator set "separated" by hand,
  peers were not authenticated, clients said what time it was, quotes were unlimited and toy scores returned at once.
- **Separation is measured, with std only.** `UnixStream::peer_cred` is unstable and `unsafe` is forbidden, so the
  sealer tests instead. It sends a random file name, random content and a token; the client creates that file in a
  shared drop directory and sends the token with its request; the sealer opens the file once, following no link, and
  reads content, link count, permissions and owner (`MetadataExt::uid`) from that handle. It wants a regular file with
  one link that only its owner may write, the right content, and an owner that is neither its own user, nor root, nor
  an id that `/etc/subuid` lends to users. Its secret directory and key must be its own and closed to others. Anything
  else means `absent`. The operator's flag is deleted, and every receipt states the measured status. This cannot see
  one person who uses both accounts, a client who becomes root later, or access that an ACL grants.
- **Pins reach the live sealer.** `commit` takes the four pins and every `admit` repeats them; a moved pin refuses 519
  at both. A finalized receipt carries all six digests.
- **The sealer owns time.** No request carries an instant. The engine takes it as an argument, so its tests choose
  one; the shipped program passes its own clock and has no way to be given another. The clock never falls behind the
  sealer's own history. The journal records what the sealer observed with each request, so a replay is exact.
- **Feedback is limited.** No result leaves before its deadline, and a confirmation's none before the campaign closes
  (610). A closed campaign never opens again (626): the engine used to let it bind new pins on the same hidden seeds,
  so that whoever had read results could have chosen what was scored next. A confirmation has hidden cases of its own:
  on shared ones, a discovery of the same policy gave its result away early. In discovery every answer leaks
  information about the hidden cases, so a campaign allows 16 scored admissions, a toy number until
  GATE-GYM-POWER-01. The registered alternative is the Ladder rule (Blum and Hardt, 2015): show a score only when it
  beats the best shown by a step.
- **It stays available.** Each client has its own thread and 5 seconds for its whole request; 64 are served at once.
- **The battery** (`crates/fconc-sealer/tests/seal_battery.rs`) attacks the shipped binary as its own process: from
  the sealer's own user on every test run, and from a second user account with `check-seal-live`.
- **OPEN-SEAL-HOST.** The second account needs the owner's administrator rights. Default: not created; the record is
  `NotRun`, confirmation refuses 618 and M0 stays open. A Linux worker would also do.
- **Not built here.** The score is still a number derived from the hidden seed and the policy's digest (BD-105). A trusted
  client may commit any number of campaigns, and the journal has no size limit.

### 44.8 Closing M0: settle each gate's scope and finish it (BD-097)

- **Why.** M0 is the only priority until it closes (PM-CON-01). What remains is mostly small, but M1 work is mixed
  into it.
- **Step 1: settle scope.** What each open M0 gate still lacks at M0, on 2026-12-24. Its text for M1 belongs to its M1
  leg. No M0 requirement is dropped.
  - *Only the kept record of a green run:* GATE-FCST-01, GATE-REF-01, GATE-OT-01, GATE-CONF-LATTICE-01, GATE-UU-01,
    GATE-ID-CONF-01, GATE-QC-RECOMP-01, GATE-KILN-SPECIES-01, GATE-REG-05, GATE-TWIN-CAPM-01, GATE-TWIN-IDENT-01,
    GATE-RIGHTS-EV-01, GATE-DATA-02, GATE-STACK-01, GATE-CONS-01, GATE-HEAD-GREEN-01, GATE-REC-KEEP-01, GATE-POST-01,
    GATE-POST-03, GATE-DETERM-01, GATE-ANCHOR-01 and GATE-DATA-RHO-01. An earlier version of this list counted parts of
    four of them as M0 work that the gates' own text places at M1 or later: the end-of-window detector, `Allocate` and
    `Supersede`, signatures of determinations, and revoked timestamp certificates.
  - *Code that can still be written here:* none for the checks. But §0.5 also asks that a command reach the code or
    a library use it, and no command reaches what GATE-POST-03 checks. Three others were reached by none either until
    2026-12-25: `fconc reg binding` now uses the code of GATE-REG-05 (§44.44), `fconc quality approvals` that of
    GATE-DETERM-01, and capacities in `fconc twin bounds` that of GATE-TWIN-CAPM-01.
  - *Needs a machine or a build that nobody has yet:* the second machine type (GATE-LEDGER-01, GATE-CLAIM-01), a
    second host and a restored key (GATE-CRASH-01), and `dsr release verify` on a release (GATE-REL-DSR-01).
  - *Needs the owner:* a second OS user (GATE-SEAL-01, GATE-SEAL-LIVE-01), a second disk (GATE-ARCHIVE-DUR-01), an
    independent session (GATE-M0-VERIFY-01), and a ruling or counsel on OPEN-REG-5 (GATE-REG-06).
  - *Needs the calendar:* the January captures (GATE-TAPE-OPS-01).
- **The owner's answers of 2026-12-27.**
  - *Refusals that guard what does not exist yet move to the unit that first needs them.* Nine units of M0 owned 23
    refusals that no code raises. 18 of them move: 249, 259 and 406 to BD-069; 123, 129, 134 and 210 to BD-035; 255 and
    301 to BD-037; 564 and 565 to BD-048; 228 to BD-033, 242 to BD-021, 403 to BD-064, 410 to BD-104, 521 to BD-084, 567
    to BD-089 and 622 to BD-105.
  - *Five stay, because their rule holds in another form.* A journal entry cannot be made without its author (223).
    `check-mirror` fails when a captured address or a tool names a closed or retired service (251). A revised figure
    is refused as a wrong source of the outcome (257). `fconc forecast register` keeps a late forecast or one without a
    witness, marks it, and never counts it (270, 271).
  - *The lab closure moves to GATE-LAB-01.* It replays a trace of the project's own concurrent code. That code comes
    with BD-021, which waits for the M0 exit, so neither could come first. GATE-CLOSURE-01 keeps the production, test and
    release closures.
  - *A draft release may be cut* when M0's other gates pass. The owner makes the key that signs it.
- **Step 2: finish the true M0 remainders.** These include the kill at each named publish boundary (GATE-CRASH-01),
  the compile-fail harness for units (GATE-CONS-01), a sandbox proof that egress is unreachable (GATE-OT-01, part
  c), a recorded DSR dry run (GATE-REL-DSR-01), the import of the tape into the ledger (GATE-FCST-01), the 100
  certificates replayed on two machine types (GATE-LEDGER-01), and the date fields of older captures (GATE-DATA-02).
- **GATE-DATA-02 is built** (`xtask check-mirror`). `tools/week1/periods.py` reads the period of 26 files from the
  files themselves, because the manifest had none. EPA's interface sends no date with the greenhouse-gas reports, so
  the workbooks that EPA released on 2024-10-15 were archived as well: all 91 cement plants agree. Every source of
  the first week now has a hashed file with its period and its last change.
- **The import of the tape is built** (`fconc forecast import-preledger`). It keeps the lines with their digests and
  cutoffs, checks each timestamp with a verifier in Rust, and refuses the whole tape if one line is wrong.
  `check-anchor` (GATE-ANCHOR-01) requires it to count the same forecasts as `witness.py`, lane by lane. One author
  wrote both verifiers. A release date in a line is still checked only by the lane's Python reader.
- **The kill at each named publish step is built** (`xtask check-crash`), with 10³ kills per step. The gate also works
  out which states a power failure may leave after each step, and requires each of them to recover. It leaves out one
  kind of flush at a time to show that a missing one would be noticed. No real power is cut.
- **A ledger can be backed up and restored** (`fconc ledger backup`, `fconc ledger restore`; FX-RESTORE-01). The library
  could write and read an archive, and no command used it. `check-certificates` now takes the 100 certificates through
  both and replays them from the restored ledger. Still to do: a second host, a restored key and an FA frontier.
- **Every load can have its delivery ticket** (`fconc load tickets`; BD-007). FMT-LOADEV-1 and FMT-TICKET-1 have every
  field of §9.5, and the simulated day writes its loads in that form. Tenant exports (`fconc ticket ingest`), numbers of
  electronic tickets from a real system and the links between systems (§9.6) are not in it.
- **`fconc-verify` rebuilds a ledger itself** (GATE-LEDGER-01). Its command `ledger` had called the code that writes the
  store. It now reads a store or a backup file from the written format alone, and `check-ledger` and `check-crash` use
  that reader instead of a private one in `xtask`. What is left of the gate at M0 is the second machine type.
- **The proof that egress is unreachable is built** (GATE-OT-01 (c); `xtask check-ot-egress`, Linux only). Every
  example of the verb registry runs in a sandbox where the kernel ends a program that opens a network socket. The
  sandbox is `tools/no_network.py`, which anyone can put before a command. It holds an honest program, not a hostile
  one: local sockets stay open for the sealer.
- **That a mass cannot be compared with a ratio is tested** (GATE-CONS-01, FX-CONS-WATERDIM-01). Two examples in
  `xtask/src/cons_gate.rs` differ in one argument. One must compile and the other must not. FX-CONS-CAPTURE-01 now
  follows the plan's `ElementalCarbon` from the gas to the capture plant and into storage.
- **The carbon records of a kiln are built** (GATE-KILN-SPECIES-01; P3C §24.4). `fconc ledger audit` reports the
  carbon in each state and the CO₂ of every movement by origin. The gate reads the fields of both records from the
  plan's text and compares 10³ seeded kiln runs with its own sums. Until `fconc-materials` exists, `ElementalCarbon`
  and `SpeciesMass` live beside `CarbonState` in `fconc-ledger`. Their masses are exact fractions, so they carry no
  rounding event.
- **The USGS lanes are planned on measured numbers** (GATE-DATA-RHO-01). USGS serves every monthly cement survey as it was
  issued. `tools/data_rho/mis_archive.py` reads the 258 reports since 2005 with every later change, and `mis_replay.py`
  replays the lanes' rule on them. The loss differentials of two series go together less than the stress scenario
  assumed (ρ_d 0.07 and 0.12, not 0.30), and those of neighbouring months more (φ 0.53 and 0.38). Both lanes still plan
  `DescriptiveOnly{InsufficientEvidence}`. RL-CON-03 keeps the stress scenario: its first prints are not on this machine.
- **A pass of the sealed tests will not show skill.** NULL-0 gives one value at every level, and the score charges it for
  having no range. On past spans of 24 months RL-CON-01's test finds the forecaster better than NULL-0 in 11 of 19, and
  better than a range of the last three years in none of 17; for RL-CON-02 it is 3 of 19 and none of 17. The "80%" ranges
  held 68% and 64% of all outcomes.
- **GATE-STACK-01 lacked nothing at M0.** The `sim_only` value and its refusal 401 were built on 2026-12-03, and
  `check-stack` tests them. Only the registry still said they were missing.
- **Closed too early.** Reopen GATE-CONTRACT-01 and GATE-TICKET-LIMIT-01 (they fail at b4231ae), GATE-DATA-01
  (§44.6), KILL-CONS-1 (the toy ledger reconciliation of §12.5 was never built; its test types in the answer) and
  GATE-ECON-01 (no verb reaches it).
- **KILL-UNIT-1 is in force.** Its gate used to say "not fired", though what ships is its fallback, a basis checked at
  run time. `Quantity<D, B>` was never built, so what a basis in the type would add was never measured. The registry
  now says so (`in_force`), GATE-UNIT-01's record repeats it, and the claim "compile-time basis safety" is
  quarantined. The run-time check still catches all 59 planted errors.
- **The two decisions that were due** (OPEN-GYM-12, OPEN-GYM-13) are on record with their defaults, `ruled =
  "default"`. The owner can change them until the first pilot of the family.
- **Not in this bead.** Verification by another session is §44.12. This bead ends when each M0 gate has its final
  code and a kept record.

### 44.9 Dispatch engines fit for scoring (BD-098)

- **Why.** Both finite engines follow CONTRACT.md, which was written to replay a supplied plan. Scoring a policy
  needs more: it may see only what has been revealed, and one bad event must not end the day. The one real defect in
  them is repaired earlier, in §44.15.
- **A new engine, not a repair.** One finite engine takes fixed timetables and at most 64 decisions; the other carries
  out a plan it is given. Neither fits a day of 110 loads that a dispatcher decides as it goes. So `fconc-world` has
  its own day engine: whole seconds, events in a queue, and a dispatcher asked whenever it could act. It imports
  nothing from the finite engines, and they stay in `fconc-core` unchanged.
- **Four limits of the finite engines that the day engine does not have.**
  1. Their holds may use supplied delays and outages that have not happened yet. A dispatcher of the day engine gets
     a view that cannot reach the future (FX-DSP-FIT-02).
  2. One fixed trip in conflict withholds all new dispatch. In a day, trouble at one plant stays there
     (FX-DSP-FIT-03).
  3. Retained concrete keeps its truck for the rest of the run. In a day, the truck is emptied, at a cost, and carries
     the next load (FX-DSP-FIT-04).
  4. A caller must name the exact departure microsecond. In a day, the engine sets every time, and a refused list of
     actions changes nothing (FX-DSP-FIT-05).
- **Three checks of its answers.** An auditor reads the finished log without the engine's state. The finite planner
  must accept each day as played: one use of a bay, truck or site at a time. A second implementation in Python,
  `reference/day.py`, must give the same log to the second. All three have one author, so they catch slips, not wrong
  assumptions.
- **Properties that catch the whole class**, each run on 10⁴ seeded scenarios:
  - *Renaming*: changing load, truck or pour ids changes nothing but the names.
  - *No foresight*: two scenarios that agree on all that is revealed by time t give the same decisions up to t.
  - *Progress*: a day ends with every load poured, or its order cancelled, or no truck free before the plants closed.
  - *Conservation*: what was ordered is poured, on its way, or still wanted, at every decision.
  - *Time shift*: moving every clock by the same amount moves every result by that amount.
- **Every small case, not a sample.** Random days rarely build a deadlock. Also run every scenario with up to 3
  loads, 2 pours, 2 trucks, one outage and one cancellation on a 5-point time grid: 35,640 days, each under four
  dispatchers and with its ids reversed. The finite engine's deadlock needed only 2 loads, 1 truck and 1 outage, so
  this set contains such a case.
- **Shrink every failure.** Remove loads, trucks, pours and outages one at a time while the run still fails, and keep
  the smallest case as a fixture. A 113-load failure explains nothing; a 2-load one names the bug.

### 44.10 The first closed loop (BD-099)

- **Why.** The product is agents running simulated assets and being scored. No path does this end to end, and the
  plan first reaches one at BD-029, which waits for ten other beads. This bead builds the thinnest complete path
  first; later beads widen a loop that already runs.
- **The loop.** A seed makes one `Micro-Drum-01` day (3 plants, 35 trucks, about 113 loads). A `Dispatcher` sees
  only what has been revealed and returns a decision. The engine plays the day. The economics module turns the
  result into dollars. A report compares two dispatchers over the same days.
- **Where it lives.** `fconc-world` is created now, as a toy: its atlas row states ToyFixture at M0 and its admitted
  form at M1. The finite engines stay in `fconc-core` and check its answers (§44.9). Moving those 8,300 lines, as
  spine §S8 places them, can wait for M1; the loop does not need it.
- **The day's numbers.** Phase means are US averages (MIT CSHub, NRMCA). No US source gives a spread or an order-size
  distribution, so those come from Hong Kong, Colombia and one Saudi plant, and some are assumed. Each is listed with
  its source in `crates/fconc-world/CONTRACT.md` and `planning/research/R8_ready_mix_operations_sources.md`.
- **What rests on the Saudi orders.** On days 1 to 300 they average 75 yd³, none fits one truck, and trucks leave 95%
  full. The average US load of 2023 was 8.5 yd³ (NRMCA), in trucks that hold about 10 (assumed). Exponential orders
  with a mean of 29 yd³ give such loads, 8.53 yd³, and then 29% of the orders fit one truck. With them, 10-yard trucks
  that pour as fast for each yard as the toy's, and as much concrete a day, `rolling` earns $9,605 a day more than
  `nearest` (standard error $751), against $11,907 ($799) on the toy's own days. At the US averages of 2023 ($159.68
  for a yard, $89.01 for its materials, $1.64 for a driver's minute) it is $9,712 ($736), and if a waiting crew then
  costs $300 an hour and not $600, $8,450 ($562). So the order of the two does not rest on the Saudi orders or on the
  owner's prices, but the lead is about a fifth smaller with US-sized orders. How busy the day is matters more: with
  15% more orders the lead is $19,442 ($943) on the toy's days and $15,081 ($905) with the US-sized ones. All of this
  was measured in Python on tuning days, the variants with changes that are not in the repository. `--orders us`
  plays the US-sized orders in all four commands, and `day.py us` in the reference; the Saudi ones stay the default.
  On the 200 reported days `nearest` then earns $27,775 and `rolling` $38,943, a lead of $11,167 ($967) against
  $13,717. Smaller orders do not make every part of a day more like the US: with `nearest` a load then waits 6.9
  minutes at the site, against 11.1 on the toy's own days and 19 in the US.
  Measured order sizes from Quebec exist under CC BY 4.0 (R8, D1). Their host refuses scripts, so a person has to
  download them in a browser.
- **Sites that are ready late.** On the toy's days a crew is always ready at the ordered time, and trucks wait more than
  10 minutes on 4% of the small pours with `nearest` and 7% with `rolling` (US-sized orders, days 1 to 60). On 176
  measured small pours in Hong Kong it was 37%. With `--late-sites yes` a site is ready some time after the ordered
  one: exponential, 10 minutes on average, an hour at most. A view tells it when it happens, and the crew's waiting
  counts from then. The mean is set by that 37%, and the shape is assumed. The 118 larger pours of the same study
  test the result: their crews had no concrete for 13% of a pour, and ours have none for 16% (`nearest`) and 19%
  (`rolling`). Trucks spent 127% of a pour's length waiting and unloading, against 135% and 116%. On 52% of the pours
  trucks waited more than 10 minutes, against 40% and 23%; without late sites it is 19% and 5%. `day.py us late match
  1 60` prints this. On the 200 reported days `nearest` then earns $26,290 and `rolling` $37,736, a lead of $11,447
  ($1,045). The mean US wait of 19 minutes is still not reached, and no US source was found that says why trucks wait.
- **Seeds.** Seeds below 10,000 are for tuning a policy. The 200 days that a comparison reports start at 10,000 and
  are used for nothing else.
- **Three policies.** BL-C0 (nearest plant, first come first served: the floor of §27.11), BL-C3 (the rolling
  repair controller), and since 2026-12-24 `punctual`, which is BL-C3 with a better plan (§44.22). BL-C3 stays the
  default, because published numbers and registered certificates rest on it.
- **Three commands.** `fconc gym play` plays one day and prints it whole: every truck, load, time and dollar.
  `fconc gym compare` runs two dispatchers over the same days. `fconc gym env` lets an outside policy play, one JSON
  line per request (`reset`, then `step`) over a pipe.
- **Draws.** Each random number is keyed by seed, stream, entity and index, with BLAKE3. A policy that makes
  different choices still meets the same orders, traffic and pour rates. The report states the gain: the ratio of
  the unpaired to the paired variance.
- **What it may say.** Costs are supplied assumptions, listed in the report. Everything is `ToyFixture`, labelled
  discovery, with no receipt and no frozen schema (ADR-PROG-11). It reports the paired mean difference, its
  interval and the paired standard deviation, from which BD-027 sizes the first confirmation. An answer holds no
  clock, so that a rerun gives the same bytes; the run time per day is in the gate's record.
- **OPEN-LOOP-01, answered yes, as a toy.** The question was whether this may start before the M0 exit, since
  PM-CON-01 puts M0 first. The reality check recommended yes, because M0 also waits for a second account and a second
  disk, which engineers cannot supply. On 2026-12-22 the owner told the session to do everything it had recommended.
  So BD-098 and BD-099 no longer depend on BD-017. Nothing else moves ahead of M0: the loop stays `ToyFixture`, earns
  no receipt and closes no M0 gate.

### 44.11 Surfaces that tell the truth (BD-100)

- **Why.** An operator or agent acts on what a command prints. On 2026-12-22 these surfaces said too little, or
  accepted too much. Each repair below is written with its test; the bead stays open until those tests pass remotely.
- **`fconc doctor`** printed the sealer as `NotIntegrated`, and a test pinned that. With `--sealer-socket PATH` it now
  asks the sealer and prints `absent` or `unreachable`, and without the option `not configured`. A sealer that calls
  itself separated is `unmeasured`: only BD-096's measurement may print `separated`. The `available` list was fixed
  text that still claimed the runtime probe after that probe failed; it now comes from the results.
- **`fconc-verify release`** compared two receipts and never read the released file, and an empty `passed_gates` list
  verified. It now hashes the file (222 when it differs) and takes the milestone's gates from `registries/gates.toml`;
  the command line can only add gates.
- **Ledger recovery** existed only as the Rust function `durable::recover`, so an operator could preview it and not run
  it. `fconc ledger recover-apply` takes the exact checkpoint that the preview printed and refuses any other (239). It
  is the first command of kind `write`. `gen_verbs.py` admits that kind in three classes: `local_repair`, whose command
  must take the digests it confirms, and `local_import` and `local_copy`, which only add something (§44.8).
- **Status text.** Bead counts were typed by hand into two READMEs, and one was three beads behind on two rows.
  `planning/tools/beads/counts.py` writes them from `.beads/issues.jsonl`, and `tools/head_green.py` refuses a commit
  whose counts are stale. `planning/STATE.md` holds only what no command can tell, so it has no counts to go stale.
- **README examples.** Nothing ran the README's `fconc` commands, many of them with exact results.
  `tools/readme_examples.py` runs each on the built binaries and looks for every number its section states in what the
  commands print. It is a step of `head_green.py`. It says how many of those numbers it would notice if they were one
  unit off.
  It also fails when the index at the top of the README does not lead to every section, in order.
- **Tests.** The doctor test runs against a live sealer process, the release test on real files, and the recovery test
  on a store with a torn journal and loose files.

### 44.12 Independent verification with planted breaks (BD-101)

- **Why.** 19 M0 gates wait for a verifier, and 39 closed beads rest on their author's own run. The two gates this
  check opened in depth (GATE-SEAL-01's check and GATE-DATA-01) both pass while the thing they protect is broken.
- **Who.** A session that wrote no part of the gate, with a different model family where one is available. Its
  session id and model go in the record beside the author's. It covers the other 65 gates of §41.1; this gate is not
  its own subject.
- **Every gate: one break.** From a clean copy at one commit, run the gate and see it pass. Then break the real
  artifact, not a fixture, and run it again. The gate must fail and name the break. The verifier picks the break
  from the pass rule, without reading the gate's tests. This shows the gate can fail. It supports no rate, because
  the break was chosen.
- **Integrity gates: a random sample.** For the seal, ledger and crash, conservation, rights and witness gates, a
  script lists every one-point change to the files the gate names: a comparison flipped, a sign changed, a refusal
  removed, a constant moved by one. It draws 59 of them with a seed that is recorded first. If the gate catches all
  59, then with 95% confidence at most 1 − 0.05^(1/59) = 4.95% of that list would escape it. The bound holds because
  the draw is random.
- **Cheap enough.** Compile all 59 changes into one test binary and pick one at run time by number. That is one
  build per gate and not 59.
- **The random sample is built** (`tools/one_point.py`), and not yet run. It covers the files that the gates name in five
  groups: sealer, ledger and crash, conservation, rights, and witness. It also takes the calibration code. A change at a
  constant needs a build of its own, about one in seven. A change counts as noticed when the same program fails twice with
  it. The bound is per group, and about its tests and gate together: `check-sealer-isolation`, for one, only reads source
  text. The list leaves out macros, bit operators, `..` for `..=`, and a `?` whose value is used. It says nothing
  about `mmr.rs`, which has no such change. The session that wrote the gates may use it to find holes. Its runs do
  not count as the verification.
- **Survivors.** A change that no test catches is a hole in the gate, unless a written argument shows that it
  changes no behaviour. A hole is repaired and the draw is repeated with a new seed.
- **What it does not prove.** It does not say the pass rule is the right rule; that stays with the owning section.
- **OPEN-M0-VERIFY.** §41 does not say that a terminal record needs independent verification, while the beads do.
  Default: it does, for every M0 gate.

### 44.13 The first plant table (BD-102)

- **Why.** The other half of the product is a national twin of real plants. Before this table it held no plant, and
  nothing before month 12 showed a user one real facility.
- **Which plants.** The 99 MSHA ids with primary SIC 324100 that are not abandoned: 96 active, 2 idled and 1
  intermittent, in 34 states, counting Puerto Rico. Lane RL-CON-08 uses only the 83 that are active and typed
  `Facility`; that is right for the lane and wrong for a census. MSHA types an integrated plant by its quarry, so 11
  large plants are typed `Surface` or `Underground`: Cape Girardeau, Selma, Sugar Creek and Hannibal MO, Mitchell IN,
  Fairborn OH, Ada and Pryor OK, Drake AZ, Davenport IA and Redding CA. The 13 active ids outside the lane hold 10.8%
  of mill hours.
- **The industry code misses a kiln.** Newberry FL (0801277) is coded as crushed limestone and reported 806,015.6 t of
  kiln CO₂ for 2023, so the table has 100 rows. The rule is general: a live id with another code joins when its name
  says cement and it is the only match for a kiln report that no coded plant explains. RL-CON-08 does not count
  Newberry's hours either; its registered population stays as it is.
- **The table.** One row per id: name, operator, state, coordinates, mine type, status, mill hours by quarter, and
  for every cell the file digest, row and capture time. `fconc twin plants` prints it. Four ids typed as quarries with
  almost no mill hours are shown as quarries: Kirkland AZ, Gem Hill CA, Bennett's Lake TN and Strain TX.
- **Coordinates are checked, not trusted.** MSHA puts two Harleyville SC ids with different operators 26 m apart, and
  one must be wrong. Such a pair is flagged. EPA places a plant up to three times, once in each program. Where every one
  of its places is more than 5 km from MSHA's, the position is `disputed` and the smallest gap is shown: 12 plants, the
  largest 44 km (Ponce PR). One place nearby is enough to confirm it.
- **Where a plant stands.** MSHA gives one point for a mine, which can be its quarry. So `stands` is the site in EPA's
  registry that holds the plant's id in the emissions inventory (93 plants), else in the list of toxic releases (1),
  and MSHA's point for the 6 plants without a site. By the registry's own words it is the center of the site for 88,
  its entrance for 5 and a point of release for 1. Of the 12 disputed plants, the ten on the mainland then lie within
  600 m of a railway track. That EPA's programs agree is no proof: for 52 plants all three share one registry site.
  The website's session compared the points with a second list, E-GGRT's, in USGS's aerial pictures. Of 87 plants in
  both, 77 agree within 1 km. Nine differ by more than 2 km, up to 25 km at Apple Valley CA, and each time `stands` is
  on the plant. At Sugar Creek MO it is about 1 km from what looks like the kiln, by eye; MSHA's point is no nearer.
  Distances between plants, weather (§44.25), hauls (§44.26), the map of §44.30 and the ways of §44.32 start there.
  The Harleyville pair is then 2,087 m apart. A pair closer than 1 km would have no distance; there is none.
- **Links to EPA.** They come from the whole FRS file of §44.5, for three programs: greenhouse gas reports (90),
  the emissions inventory (93) and toxic releases (93). Nearness alone linked a hardware store and a landfill, so the
  company's name must be in the program's own record. Then the place decides, within 5 km, one to one and all links at
  once; then the town; then the county, only where the match is unique both ways. Each link states its evidence. An
  owner with no listed names is refused, so a sale can't silently lose links. The inventory carries each site's toxics
  id, and that beats a guess by name: it corrected five links, one of them to a quarry (Chanute KS).
- **Emissions.** Each plant carries EPA's 2023 inventory rows for ten pollutants, with EPA's own outlier flags. All 87
  kilns have rows: 97,942 short tons of NOx and 2,962 lb of mercury together.
- **Kilns are observed.** All 91 Subpart H reports of 2023 are explained: 88 by plants in the table and 3 by plants
  closed since (Speed IN, Thomaston ME, Glens Falls NY). Together they hold the published 65,269,611.0 t.
- **Counted against USGS.** Table 5 of the 2023 yearbook counts clinker plants by district from USGS's own survey, and
  names none. Its 93 plants and the 91 kiln reports agree in 17 of 19 districts. USGS has one plant more in Illinois
  and in Florida. It also counts idle plants that could restart within six months, and EPA's history names one plant in
  each that stopped reporting: Dixon IL, last for 2020, and Brooksville North FL, for 2016. Neither gap is explained.
- **Every kiln stack.** EPA publishes 492 rows, one per monitored stack and quarter, for all 91 reports: 123 stacks,
  119 of which ran in 2023. The table holds their hours, CO₂ by quarter, CO₂ from biomass and fuels as the plants
  wrote them. The stacks add up to each plant's report within 1 t; Mitchell IN also reported three kilns without a
  monitor. In 11 stacks EPA's quarters do not add up to EPA's year, and the plant's notes say so. `co2_by_year_t`
  starts in 2010. A rise in it can be a new monitor: without one, the CO₂ of the fuel is reported under subpart C.
- **The national balance closes** (GATE-TWIN-CLOSE-01, M1 leg): 0.850 t/t less 0.527 leaves 0.323, or 3.33 GJ/t on
  petroleum coke and 3.66 on coal. The same plants report only 0.17 Mt of other fuel CO₂, and 1.01 Mt from biomass
  that EPA counts apart. By district it is less certain: on coal, Florida's 0.715 leaves 2.1 GJ/t and Missouri's 0.784
  and northern Texas's 0.772 less than 3, where the best kilns need about 3.3 (E351). Gas or biomass gave much of the
  heat there, or USGS's clinker and EPA's CO₂ do not describe the same output; EPA publishes no fuel amounts for a
  monitored kiln. BD-034's capacity posterior would use both sums and has to allow for that.
- **What it says about itself.** `observed` for what MSHA and EPA publish, `none reported` for a kiln with no
  report, and nothing on a plant's capacity, grinding or terminals. Distances are straight lines, a lower bound on road
  distance. Hours are activity, not output.
- **What follows.** BD-033 can start from this table. Its plant count matches, and the balance of
  GATE-TWIN-CLOSE-01 is built. The entity resolution of GATE-TWIN-ER-01, with its named reviewer, is not.

### 44.14 Gates of the bridge

- **GATE-HEAD-GREEN-01 (M0; every bead closure and milestone exit).** `tools/head_green.py` at one commit: build,
  all workspace tests, clippy, the README's commands, generated files, `check-all`, the four gates of the dispatch
  day, `check-ot-egress` and `check-certificates` all exit 0, with nonzero test counts for every crate that has
  tests. FX-HEAD-GREEN-01 plants the merge 276b06a sealer and must fail; a refused remote run must record `NotRun`.
- **GATE-REC-KEEP-01 (M0).** Every closed gate bead has a record under `archive/gate-records/` that
  `xtask check-rec-keep` recomputes from its run log. FX-REC-KEEP-01: a deleted, edited or wrong-commit record fails.
- **GATE-TAPE-OPS-01 (M0, then every month).** Over the calendar window, each lane act is `Done` inside its window
  or has a miss record; 0 unexplained gaps; and no lane misses more than 1 act in any 6 months, however well
  recorded. FX-TAPE-OPS-01 replays the PPI release of 2026-12-15 with no capture and must report `Missed`; a clock
  one second before and after each cutoff must give different states.
- **GATE-TAPE-SETTLE-01 (M1).** Each of the six tapes settles a hand-computed month exactly; a planted revision, a
  suppressed cell and a late capture each give their named status; 0 rows vanish between registration and
  settlement.
- **GATE-ARCHIVE-DUR-01 (M0).** Every manifest object re-hashes from its store, or has a loss record; local-only
  objects hash equal on two volumes. FX-ARCHIVE-DUR-01: one missing, one truncated and one altered object each fail.
- **GATE-RIGHTS-EV-01 (M0).** Every non-empty terms digest in the real registry resolves to a stored file with that
  hash, and every grant cites a clause. FX-RIGHTS-EV-01: the digest of empty input, a patterned digest and a missing
  file are each refused, and the registry as it stood at b4231ae fails.
- **GATE-SEAL-LIVE-01 (M0).** The shipped sealer binary, running, resists every M0 attack of §27.22 from a second
  user account: 0 successes. A receipt finalized over the socket carries all six pins, and a moved pin refuses 519.
  FX-SEAL-LIVE-01: started as the same user, or with a readable secret directory, or answered with a linked, old or
  wrong-content file, it reports `absent` and confirmation refuses 618; an idle client does not delay another by
  more than the timeout.
- **GATE-M0-VERIFY-01 (M0).** Every other §41.1 gate has a verification by a session that did not write it, from a
  clean checkout, with one pass and one failure on a planted break of the real artifact. Each integrity gate also
  catches 59 of 59 one-point changes drawn at random from the full list; survivors and the bound are reported.
- **GATE-DSP-INVAR-01 (M1).** The five properties of §44.9 hold on 10⁴ seeded scenarios each and on every case of the
  small exhaustive set; every failure found is kept as its smallest failing case. FX-DSP-FIT-02…05, one per limit
  listed there, pass on the day engine. The finite planner accepts every one of those days as played.
- **GATE-LOOP-01 (M1).** Two policies play the same 200 seeded days; a rerun is byte-identical; a policy compared
  with itself gives a difference of exactly 0 on every day; changing one policy's choices changes no exogenous draw;
  the dollar total of each day reconciles to its event log with zero residual.
- **GATE-TWIN-TABLE-01 (M1).** The table rebuilds byte-identically from the archived files; every cell traces to a
  file row; 99 rows by MSHA code with their status, the 11 plants named in §44.13 among them, and Newberry; every 2023
  kiln report is explained, and their number equals USGS's plant count in 17 of its 19 districts, with one missing in
  Illinois and one in Florida; every distance shown equals an independent computation to 1 m. FX-TWIN-TABLE-01: a
  swapped coordinate pair, a duplicated id, an abandoned id and the 26 m Harleyville pair are each caught.
- **GATE-GYM-ENTRY-01 (M1).** A process that has only the binary and `robot-docs` lists the tasks, reads a world,
  plays discovery days, compiles a policy, gets a quote, confirms it and reads its receipt, all through registered
  verbs. Refusals 626, 627, 629, 610 and 618 are each reached once by a wrong step. FX-GYM-ENTRY-01 is the recorded
  run.
- **GATE-SEAL-PLAY-01 (M1).** Every score in a receipt was computed by the sealer's worker from the submitted bytes:
  the same bytes and campaign give the same receipt, one changed byte gives a different artifact digest, and a score
  supplied by the client is ignored. FX-SEAL-PLAY-01: an artifact with an unknown instruction, one that never ends
  and one that asks for a hidden field are each refused or stopped at the budget, and the next client is served.
- **GATE-SNAP-01 (M1).** For each archived source family, one snapshot rebuilds byte-identically and every typed
  cell traces to a file digest and position; row counts match the source; 0 withheld cells become numbers.
  FX-SNAP-01: a missing local object refuses 272, and a file with a moved column or a renamed heading refuses and is
  never read by position.
- **GATE-TWIN-TERM-01 (M1).** Every terminal row cites a list, its edition and its place in it; one terminal found
  in two records is one row with two sources; a state where nothing was found prints `Incomplete`, never 0.
  FX-TWIN-TERM-01: a plant listed as a supplier, a duplicate under two company names and a withdrawn entry are each
  handled as stated. EPA's registry has no withdrawn entries, so the third case is a site that a later record shuts.

- **GATE-DSP-CEIL-01 (M1).** (a) On the toy days of §44.22 the optima are 538.97 and 1,251.58 and the rent floor of
  the second is 864.10. No floor exceeds its optimum by more than 3 standard errors. With the exact value as the
  estimate, every single day gives the optimum, to rounding. A capped solve never exceeds the uncapped one. (b) At
  every decision state of the toy days the expected surprise is 0 to rounding, for every action. (c) On 2,000
  independent honest runs the alarm stays within its limit plus 3 standard errors, and FX-DSP-PEEK-01, which peeks at
  every load, is caught within 200 days in each of 200 runs. (d) FX-DSP-CEIL-01 fails: expectations from odds the
  simulator does not use break (b), and a rent floor that ignores shared hidden traffic gives 160 where the optimum is
  80. (e) On `Micro-Drum-01`, on days not used to fit the estimate, the floor and the share captured are printed,
  every baseline's mean realized cost is at or above the floor, and its mean surprise is within 3 standard errors of
  0. No tightness is required.

### 44.15 Defects confirmed by reading or running (BD-103)

- **Why.** Each item was reproduced or traced to a line at b4231ae, and no CONTRACT.md records it as a choice. They
  sit under gates that pass. Each repair starts with a test that fails today.
- **1. Dispatch deadlock** (`dispatch/simulation.rs`). Waiting loads take trucks in load-id order, and the pump
  serves a pour in customer order. One truck, loads of 8 and 7 yd³ planned at 0 and 15, plant closed from 0 to 20:
  named `a`, `b` they deliver 15 yd³; named `b`, `a` they deliver 0, and the report says `ok`. The input is in a
  comment on this bead. *Repair:* each truck serves its loads in planned order. A load's planned pour start rises
  along both the pour order and the truck order, so together they have no cycle, and no set of loads can wait for
  each other. FX-DSP-FIT-01 is this case.
- **2. A rule stops binding too early** (`status.rs`, `binding_at`). A stage such as `Superseded` recorded now and
  dated 2030 ends a rule today, because its date is not read. Repeal and vacatur do read theirs.
- **3. Later evidence changes an earlier answer** (`identity.rs`, `score`). The decay test counts items observed
  after the as-of date. The gate repeats the same expression, so fix both.
- **4. Refusal 405 guards one direction** (`measure.rs`). §7.7 also refuses a Contract measurand that settles a
  World claim.
- **5. Repayments may exceed draws** (`boundary.rs`). Debt then turns negative and raises equity. Refuse 606.
- **6. The solver registry names solvers that do not exist.** `registries/solvers.toml` lists a floating-point
  simplex, PDLP and branch-and-bound as admitted for production. The code is one exact simplex. Mark the others
  planned; the gate checks it.
- **7. The mirror refuses a permitted use** (`fconc-mirror`). It blocks commercial analysis of a non-commercial
  source even with a recorded permission, which FX-DATA-RIGHTS-02 allows. Use the core's copy of the rule and delete
  this one.

### 44.16 Entering the gym, and a sealer that plays the policy (BD-104, BD-105)

- **Why.** §27.20 lists the commands an agent needs to enter the gym, and no bead named the work. Today the sealer
  receives a digest and returns a number computed from it, which its CONTRACT.md calls a toy.
- **BD-104, the entrance.** `fconc gym tasks`, `world describe`, `family show`, `qualify` (dry run, then confirm),
  `receipt show` and `campaign status`, with their schemas, refusals and `robot-docs gym`. The engines behind them
  belong to other beads: the policy interpreter to BD-017a, discovery play to BD-099, power to BD-027, detectors to
  BD-028.
- **BD-104 starts from the user's side.** Write the transcript of a complete session first, refusals included, and
  build until a fresh agent can reproduce it. The transcript becomes the `robot-docs` example.
- **BD-105, the worker.** The client sends the policy's bytes. The sealer hashes them, checks them against the
  committed digest, and its own worker plays the hidden days and values them. No score, event log or exposure from a
  client is read.
- **Isolation by construction.** A policy is a program for BD-017a's interpreter, which has no instruction for
  files, network, processes or clocks. The worker adds a step budget and a memory limit, and runs as the sealer's
  user. It holds hidden state in memory only and writes nothing outside its scratch directory.
- **One hidden day costs one play.** The worker plays the policy and its baseline on the same keyed draws (§44.10),
  so the stored result is a paired difference with its exposures, ready for BD-025's valuation.
- **What discovery shows.** Open play uses public seeds outside the sealer. Nothing learned there is a receipt.
- **Order.** BD-029, the first confirmation, depends on both.

### 44.17 Source content and cement terminals (BD-106, BD-107)

- **Why BD-106.** The archive holds files. Apart from the forecast writers, nothing reads their contents:
  `fconc-ingest` parses only the manifest, and no program calls it or `fconc-mirror`. Each twin bead would write its
  own reader.
- **What it builds.** One reader per archived family (MSHA, NEI, ECHO, GHGRP, FRS, EIA-923, USGS, PPI, C30, StatCan)
  that turns a file into `FMT-SNAP-1`: typed cells, each with its digest and position, and withheld values kept as
  withheld. It finds columns by heading and refuses a layout it does not know. `ingest/` stays its own closure
  (ADR-DATA-01).
- **Verbs.** `fconc mirror sync|verify|catalog|rights|clocks|availability` and `fconc ingest normalize|export` reach
  it. A missing local object refuses 272; today `fconc-ingest` accepts a row marked `local` without looking for the
  file.
- **Order.** Start with MSHA, NEI, ECHO and GHGRP, which BD-033 needs. FRS and EIA-923 wait for §44.5, which
  recovers or replaces their missing files. MSHA, FRS, NEI and GHGRP are now read into the plant table (§44.13): every
  cell is traced, but the file isn't an `FMT-SNAP-1`. EIA-923, bid tables and state material lists come next, because
  the three IW-11 lanes (RL-CON-BID-01, RL-CON-AML-01, RL-CON-ASH-01) were promised for the first tape and cannot be
  registered without them. Dropping a lane is the owner's decision.
- **EIA-923 is read.** `fconc twin ash` shows where 206 power plants sent their 2025 fly ash, by kind of boiler and
  main coal: 10.93 million of 31.21 million short tons were sold. EIA asks neither the use nor the C618 class.
- **The USGS cement survey is read.** `fconc twin market` shows the cement shipped to each state in the 20 months to
  August 2026, clinker by district, and imports by port and country with their value: 69.6 million tons shipped in
  eight months, and 17.6 million imported. It is the demand side of the twin. Withheld months stay null, and no plant's
  output is inferred from them (FCONC-REF-803).
- **PPI, C30 and StatCan are read.** `fconc twin trends` shows eight price indexes over 35 months, 50 lines of US
  construction spending, and Canada's sales by province and rail tons. The forecast scripts keep their own readers,
  because their tapes are pinned to them.
- **ECHO's air records are read.** `fconc twin air` shows what agencies entered in ICIS-Air for 95 of the 100 cement
  plants: 9,882 stack tests with 269 failures, 663 high-priority violations and $56.9 million in penalties, a shared
  settlement counted once. Seven records are linked by hand, because EPA gives them another registry id or industry
  code. Every family that this section names now has a table. What is left of BD-106 is the snapshot format, the
  verbs `mirror sync`, `mirror availability` and `ingest`, and two of the three lanes.
  BD-113 and BD-128 were built on these tables and take nothing from a snapshot, so they no longer wait for BD-106.
- **What was known when.** `fconc mirror clocks` gives each archived file's dates, kept apart: the period it covers,
  its release, the server's last change and the capture. With `--at` it says which files were in hand at that time.
  The policies and events that §33.7 also asks of it are not in it: no file of the archive records them.
- **The archive and the rights answer from the command line.** `fconc mirror catalog` lists the 38 sources of
  `registries/sources.toml`, not yet the plan's 198, with what each allows and which files the archive holds of it.
  `fconc mirror rights` answers for one source and one use, with the publisher's own sentences. `fconc mirror verify`
  hashes the archived files again, those outside the repository if their folder is named; a missing file refuses 272
  and a changed one 222. The registry's reader moved from `xtask` into `fconc_core::source_registry`, so
  `check-rights-ev` and the program read it the same way. `fconc-ingest` still accepts a `local` row unseen.
- **California's highway bids are read.** `fconc twin bids` shows what Caltrans agreed to pay for a cubic yard of
  concrete in place: 23,805 winning bids for 57 items since 1993, by year and job size. The price includes forms,
  placing and margin, so it checks what a job costs and not what a plant charges. Caltrans calls its data public
  domain unless marked. Texas publishes two years of bids, but claims copyright and grants no copying, so its data is
  not used.
- **RL-CON-BID-01 is registered.** `tools/week1/bids_preledger.py` forecasts the middle ratio of a month's winning
  prices to the past year's price of the same item in jobs of like size, for six groups. January 2027 was witnessed on
  2026-12-23. Its baseline is that price with its usual miss as a range, not a bare median, because against a point
  any range wins. On 1,077 past group months the candidate, half the drift of the last six months, won by 1.2%, 1.9
  standard errors, as the best of eight rules. The first outcome can be read from 2027-03-18.
- **Its test is sealed** (`bids_testspec.py`, 2026-12-23): the design that FCST-DAY1-SEAL gave the primary lanes, at
  α = 0.025/3 in the IW-11 family (ADR-FCST-05). The owner has not ruled on it for this lane. Registrations from
  February 2027 on carry it; January's do not and count 0. Its power is at most 4% at 0.3 SD a month, and the
  candidate's past lead was 0.12 SD, so an `InsufficientEvidence` verdict is the likely end. `check-fcst`
  holds this lane to the same rules as the primary ones, and to exactly 1/120.
- **RL-CON-01-WX and RL-CON-02-WX are registered.** By the cutoff the working days and the weather of a month are
  known. `tools/week1/wx_model.py` forecasts the change on the year from them, with NOAA's rain and cold for 48 states
  (`tools/twin/state_weather.py`) and the reports before it. Its baseline is the range of the last 36 first prints,
  because a bare point is too easy to beat (§44.18). November 2026 was witnessed on 2026-12-24. On past months the
  loss is 39% (destinations) and 24% (origins) below the first lanes' rule, and 35% and 19% below the baseline. The
  ranges held 77% and 79% of all outcomes. The rule was chosen on the months to 2017 and the later ones were looked at
  as well, so this is no evidence of skill; `tools/data_rho/wx_replay.py` recomputes it.
- **Their tests are second registrations** (`wx_testspec.py`; ADR-FCST-05): α₂ = α₁/3 = 1/360 at index 2 of each lane's
  ledger, sealed before the first row. The owner has not ruled on them. They would have passed in 91 (destinations) and
  63 (origins) of 176 past spans of 24 months. `check-fcst` holds both lanes to exactly 1/360 and to the lane they
  repeat.
- **RL-CON-ASH-01 and RL-CON-AML-01 are not registered.** EIA-923's ash schedule comes out once a year, so by month 12
  the first has one outcome. The second needs dated copies of the states' lists, and the archive holds one copy, of
  Tennessee's.
- **Why BD-107.** The README promises "every clinker and grinding plant and major terminal". §34.3 names the
  sources, the state transport departments' approved-supplier lists, and no bead collects them.
- **What the lists turned out to hold.** This section first named the lists of Caltrans, Illinois, Pennsylvania, New
  York and Florida. Read on 2026-12-22, California's and Illinois's name mills and no cement terminal. The lists of
  Alabama, Indiana, Kentucky, Missouri, New Jersey, New York and Pennsylvania do name terminals, and those states say
  nothing about copying. Georgia, Michigan, Mississippi, Ohio, South Carolina, Washington and Wisconsin name them too
  and forbid or limit it. Tennessee allows copying with credit.
- **What it builds.** The backbone is EPA's facility registry, which is public domain and names cement terminals in
  most states with address, position and the dates of their permits. Tennessee's list is the second source. Each
  terminal cites its record and line. Records join by street address, or by company within 500 m; nearness alone joins
  nothing. Every state is `Incomplete`. Tonnage and capacity stay `unknown`. `fconc twin terminals` prints the table.
- **OPEN-DATA-LISTS.** May the repository publish the facts in a state list (mill, terminal, town) when its terms are
  silent? Default: no, and `archive/twin/state_lists.json` says what each list would add.
- **OPEN-DATA-TX** keeps its default: Texas publishes a dashboard, so Texas terminals come from EPA's registry alone
  and are `Incomplete`.

### 44.18 Goals that had no bead

- **Added to existing beads** (their §43 rows now say so):
  - BD-007: the ticket and load-event formats with every field of §9.5, their codecs, refusal 229 and dated aliases.
  - BD-032: `fconc next`, long-running jobs, and the substrate and unit commands.
  - BD-037, fleet size (§19.7).
  - BD-037, the win/loss model (§22.2): the chance that an own quote wins, fitted by logistic regression on what was
    known when it was sent. Validation holds out whole projects and later months. With too few own quotes it prints
    an interval, never a point.
  - BD-037, credit (§22.1): a limit per customer from expected loss, and a lien-notice deadline per job and state.
    Known answer: a customer owes $400,000 past 90 days with a 60% chance of default. If the deadline is missed the
    expected loss is $240,000; with a perfected lien (20% lost on default) it is $48,000.
  - BD-038: raw-mix limits on MgO, alkalis, chloride and SO₃ and the fuel ash (built, §44.46), the CEMCAP stage check
    KAT-KILN-02 (the balances are built, §44.47; its band is not declared), and the 505-scenario solver of §44.19.
  - BD-046: the products and packaged-goods desk (ADR-PRE-06).
  - BD-046a, the customer-allocation detector (§22.2). It asks whether producers divide customers more than freight
    explains: shuffle customers among producers within bands of equal delivered cost, and compare. A planted split
    must be flagged and a market split by freight alone must not. It describes; it never blocks, prices or accuses.
  - BD-067: the Arrhenius equivalent-age kernel; 24 h at 35 °C is 45.18 h at 23 °C with E = 40 kJ/mol.
  - BD-077: the GAAP-like projection (§25.1). A load delivered in December and paid in January is December revenue
    and January cash; the receivable is the difference. It never enters the score.

### 44.19 The 505-scenario solver

- **505 scenarios with a 12-row solver.** ADR-RAW-02 needs 257 or 505 assay scenarios for its coverage claim, and
  the exact solver takes 12. No larger solver is needed. An optimal vertex in d variables is fixed by at most d
  tight rows, so solve on a small working set, check all scenarios exactly, add the worst violated one and repeat.
  In seven generated cases of 257 scenarios it needed at most 3 working rows and 4 rounds. BD-038 builds it.
- **Report the risk the solution shows.** The 5% promised before solving allows for 12 scenarios that bind. If only 3
  of the 505 do, the same confidence supports 3.2% (Campi and Garatti 2018), and that figure is printed beside the 5%.
  With 9 or more it is worse than 5%, and is printed too.
- **Its condition.** That theorem excludes exact ties, so it needs lots drawn from the continuous mixture model.
  Assays rounded to two decimals can tie. The version that allows ties gives 3.8%, 4.8% and 5.8% at 1, 2 and 3 (Campi,
  Garatti and Ramponi 2018). Each figure holds at 99.9%, but the 5% and a second one together only at 99.8%.
  Arithmetic: `planning/integrate/reality_check/scenario_bound.py`.

### 44.20 Two standing checks

- **Check 1: every command has a home.** `gen.py` gives each command the plan names and `registries/verbs.toml`
  lacks to one bead, which lists it. `check.py` fails if one has none.
- **Check 2: no decision is due before its bead.** A mention in a later milestone used to count as coverage.
  `check.py` now fails when an OPEN decision's milestone comes before every bead that names it.

### 44.21 The best any dispatcher could do (BD-108)

- **Why.** The gym compares policies with each other. Nothing says how good a dispatcher could be, so nobody can tell
  a weak agent from a family with nothing left to win, or see before a confirmation whether m_disp can be reached. The
  oracle BL-C7 is no guide: in the first toy day below it pays a fifth of what the best honest dispatcher must pay.
  The noninterference tests check the harness on chosen worlds; none watches how a submitted policy behaves.
- **The idea.** When a random draw is revealed, compute the *surprise*: the cost of the step plus a value estimate of
  where it leads, minus the exact expectation of that sum just before. Subtract the surprise from the policy's cost.
  For a policy without foresight the surprises average exactly zero, whatever the estimate is. A bad estimate costs
  precision, never truth.
- **Use 1, a floor on cost.** Give a solver every draw in advance and subtract the surprises from its cost too. Good
  luck it foresaw then earns nothing. Its mean is at most the cost of the best honest policy (Brown, Smith and Sun
  2010), so it is a floor. A report then shows that at least this share is captured: (baseline − policy) / (baseline −
  floor).
- **Use 2, a quieter score.** The surprise has a known mean of zero, so it is the `ControlVariate` §27.9 has a place
  for and nobody had named. Its coefficient is fitted on discovery days. It must beat `RealizedDiscounted` on variance
  × compute in GATE-POST-02, or it is not used. Tail metrics still come from realized costs. For a policy that peeks
  the mean is not zero, and the corrected score is worse than the realized one, so peeking does not pay.
- **Use 3, an alarm for foresight.** Given all a policy may know, the keyed uniform behind a trip that has not left is
  uniform. Bet against that from the policy's own timing: does it hold trucks back before slow trips? On average the
  stake grows only if its choices predict the draws. Each bet is fixed when the truck leaves, settled in departure
  order and read at the end of the day; settling on arrival would favour short trips and raise false alarms. It is a
  registered `MonitorSpec` paid from the gym's share (OPEN-GYM-11). It quarantines and never promotes.
- **Use 4, a check on every realized score.** A mean *realized* cost below the floor is evidence of a leak or a
  defect, and the receipt is quarantined. The test takes its level from the same monitor share. Never use the
  corrected score here: with the same estimate it cannot fall below the floor, even for a cheat.
- **The value estimate.** Solve each pour alone and charge it rent for every truck-hour. That is one small problem per
  pour, and with the fleet's rent refunded it is a floor by itself (Adelman and Mersereau 2008; joined to the surprise
  by Ye, Zhu and Zhou 2014).
- **What every expectation must know.** Tell each lone pour, and each expectation, every state the pours share:
  member, traffic regime, outages, and anything a policy may observe or buy. Knowing more than the policy is always
  safe; knowing less gives a false floor. Example: two one-load pours share hidden traffic, fast or slow at even odds.
  Alone each costs 80, but the first truck reveals the traffic, so together they cost 80 and not 160.

### 44.22 The dispatch floor: evidence, limits and order (BD-108)

- **Toy evidence** (`planning/integrate/reality_check/dispatch_ceiling.py`; invented costs, days small enough to solve
  exactly):

| Toy day | Best honest cost | Foresight alone | Rent alone | Foresight, surprises subtracted |
|---|---|---|---|---|
| One pour, 4 trucks, 10 loads | 539 | 111 ± 10 | — | 511 ± 3 |
| Two pours sharing 3 trucks, 8 loads | 1,252 | 1,009 ± 23 | 864 | 1,236 ± 3 |

- **Score and alarm on the first day** (same script). Paired differences kept 1–2% of their variance with a good
  estimate and 18–47% with a crude table. At a 1% limit the alarm fired in 16 of 2,100 honest runs. It caught a policy
  that peeks at every load in 4 days (median), and one that peeks at a quarter of its decisions in 56. Peeking at
  every load costs 481 realized, below the floor of 511, and 857 corrected.
- **A first ceiling on the full toy day.** `fconc_world::ceiling` gives each load its margin less a truck at the mean
  of every drawn time, to and from the nearest plant, and leaves out all waiting. The surprise here is what the drawn
  times cost beyond those means (`bad_luck`). Profit plus bad luck is at most the ceiling on every single day,
  whatever the dispatcher does or knows. By the Python reference, the 200 reported days have a mean ceiling of
  $53,981. `rolling` earns $39,252, $14,729 less, and goes 48.2% of the way from `nearest` to the ceiling. The mean
  bad luck is +5 and +4 dollars a day, ± 21.
- **That surprise does not quiet a paired score.** The draws belong to the load and not to the truck, so two
  dispatchers meet nearly the same bad luck, and the paired difference kept all of its variance on those days. Use 2
  needs a value estimate that knows what a delay leads to.
- **The alarm on the full toy day.** `fconc_world::alarm` bets once when a truck is sent, on its batch, yard and drive,
  and once when a pour begins. A trip's bet leans by how much earlier than usual the truck was sent, against the second
  when the site can take it on mean times. A pour's bet leans by how much later than usual the next truck is due. Bets
  settle in the order in which their times began, and no bet looks at anything later. By the Python reference, on days
  1 to 60 and from each of 41 starting days, it caught a dispatcher that knows every trip within 4 days, one that knows
  every pour within 6, and one that knows a quarter of the trips within 30 (median 18). Of three that know nothing, none
  passed 26 times the start; the alarm is at 100. The settings are those from before these runs; 17 others were tried
  and changed little. `gym env` shows the alarm over each session: a seed counts once, and a day given up runs on
  without orders and counts.
- **What that alarm is not.** It sees foresight only in the timing of loads. It covers one session, so somebody who
  starts many sessions can show the best one. It is not a registered `MonitorSpec` and quarantines nothing; that waits
  for hidden days in the sealer's worker (BD-105).
- **What closes part of the gap.** `rolling` had a fault. It planned the loads in the order in which sites need them,
  and remembered for each plant only when its bay is free after the last planned load. So a near site's load, planned
  first, blocked the bay on paper for a far site's load that had to start long before it. That load then left 12 to 55
  minutes late while trucks stood idle. `punctual` plans the loads in the order in which they must start. It also
  expects a phase or a plant stop that has lasted longer than usual to last some time more, by the spreads that the
  day is drawn from, and it charges a load for its expected lateness and not only for being late on average. The rule
  was chosen on days 1 to 100. On days 101 to 250 it earned $6,276 a day more than `rolling` (standard error $508),
  $5,437 of it from the order alone. On the 200 reported days, played once after that, it earns $45,203 against
  $39,252: $5,951 more (95% interval $5,143 to $6,759), worse on 18 days, and 69.2% of the way from `nearest` to the
  ceiling. The mean bad luck is +5 dollars a day, ± 20, and the alarm stays quiet.
- **On other days.** On the same 200 days with US-sized orders it earns $45,456 against $38,943, and with late sites
  as well $42,662 against $37,736. On 60 tuning days with the slump test it earns $5,423 ($861) more. On the 30 days
  on the real map of §44.28, where trips are half as long and less can go wrong, it is $2,759 ($427) more, $123,341
  against $120,583. The 118 measured pours of §44.10 were not used here either. Its crews have no concrete for 13% of
  a pour, as measured. Its trucks wait and unload for 130% of a pour's length (measured 127%), and wait more than 10
  minutes on 30% of the pours (52%).
- **What is left.** With every time at its mean, a day of `rolling` in the better order still falls $4,838 short of
  the ceiling, instead of $8,036 with drawn times (days 1 to 24). So about $3,200 a day is the price of not knowing
  the times. The ceiling also knows when customers cancel, which is worth about $1,500. The rest is waiting that the
  ceiling leaves out, or a plan that could still be better.
- **What does not close the gap.** Tried in Python on days 1 to 60, where `rolling` earns $36,873 and the ceiling is
  $50,378. `rolling` sends a truck 6 minutes ahead of the expected time. Other margins, from none to 30 minutes, or
  growing with the way to the site, gave at most $450 more (standard error $420). Choosing the margin for each day at
  opening, against eight simulated futures, gave $546 (standard error $454). Serving first the sites that are nearly
  done, or already begun, earned $157 to $22,568 a day less. With 90 trucks instead of 35 the gap is still $12,245. An
  idle crew is the largest loss, $5,066 a day, and it grows with the distance: 1.5 minutes a load at sites within 10
  minutes of a plant, 8 to 10 minutes at those 30 to 50 minutes away. All of these kept the order in which `rolling`
  plans, and so its fault.
- **Not known.** How much of the rest any honest dispatcher could earn, and how tight a solved floor is at 35 trucks
  and 113 loads. The crude table gave 337 instead of 511. A loose floor is still true: print it with its interval and
  call it loose.
- **Before campaign 1.** If the upper confidence bound on (BL-C2a − floor) is below m_disp in any one member,
  GATE-CON-BL-01 cannot be expected to pass, and the owner may decide not to start. This spends no α and does not fire
  KILL-VALUE-1, which reads that gate's own bound.
- **Budget and fallback.** Cap the solver per day. When the cap is hit, use its best proven bound, which is still a
  floor. For the rent estimate that bound is known: along any path, cost less surprise adds up to the estimate at the
  start plus what each choice loses against the best one, and rent makes that loss at worst the rent of the fleet. So
  an unfinished branch may take the estimate less that rent; with no states at all this is the rent floor itself. A draw whose expectation cannot be computed exactly is left out of the surprise. If the gate fails, the gym
  runs as it does without this bead: paired differences, `RealizedDiscounted` and no floor.
- **Hidden days stay hidden.** One day's surprise tells what its draws were. On hidden days all four uses run inside
  the sealer's worker (BD-105), and only totals over the whole campaign leave it.
- **Order.** Needs BD-099. The quieter score also waits for its admission under GATE-POST-02 (BD-064). BD-029 does not
  wait for this bead, and uses what is admitted by then; registering later never changes a finished receipt.

### 44.23 Real physics for the twin: heat in placed concrete (BD-109)

- **Why.** On 2026-12-22 the owner asked for twins with real physics from FrankenSim and real data from real
  sources. Today the twin draws concrete, and no code computes how it warms or hardens. Strength in the structure,
  form removal, thermal cracking and winter protection all follow from its temperature.
- **What is built.** `workers/fsim/`, a program of its own (INV-SUB-6). It solves a quarter of a placed section in
  3-D with `fs-conduction`: heat of hydration on local equivalent age, properties that change as cement hydrates,
  and wind, sun and heat radiation at the forms. The equations are the ones ConcreteWorks publishes (FHWA/TX reports
  0-1700-2 and 0-4563-1). Its `CONTRACT.md` cites each by page.
- **The real cases.** Two bridge columns at IH 35 and SH 71 in Austin, cast in 2010, with 11 and 21 thermometer
  records (FHWA/TX report 5-4563-01-1). Mix, section, placing temperature and quarter-hour weather are read from the
  report, and its curves from the vector drawing, not from pixels. `cases/extract_austin.py` rebuilds both files.
- **Never fitted.** No input is adjusted to the thermometers. The base case uses the input set that needs no
  laboratory test, because the report says fly ash contaminated the samples behind the others. Errors are published
  as they are, beside ConcreteWorks' own errors on the same columns.
- **Four checks that do not come from the solver.** The adiabatic equation, the exact series for a cooling block, a
  numpy model that shares no code, and ConcreteWorks' printed prediction. A fifth is the measurement itself.
- **What comes out.** One JSON file: temperature, equivalent age and strength at each thermometer every hour, the
  whole field every six hours, the heat account, the digest of the case and the FrankenSim revision. Strength is
  read between the ages at which cylinders were broken and is unknown outside them. The 3-D view and the gym read
  this file.
- **What came out** (2026-12-28, its first runs on FrankenSim). The centres are 17 and 18 °F too cold in the mean and
  20 and 17 °F at their peaks. The centre ran ahead of the corner by 81 and 89 °F and was computed to do so by 60 and
  69. ConcreteWorks, on the same inputs, is within 3 °F of it at the centre. The two programs share the equations and
  the inputs, so the fault lies in those and not in the solving. Concrete 9 inches inside a face of column 8 was at
  3,000 psi after 24.7 hours by its real temperature and after 33.9 by the computed one.
- **Heat numbers from other pours were tried and not taken** (2026-12-28). The rule of §44.39, by its fit on Iowa's 36
  pours alone, gives a mix 115% of the published heat and 125% of the speed. With these two and nothing else changed the
  numpy model gets both columns better: 4.9 instead of 6.9 °F (rms, mean over the thermometers) for column 8 and 12.7
  instead of 14.2 for column 9. But the centres stay 10.4 and 12.9 °F too cold in the mean, and the limit written down
  before the run was 9. One thing is certain: without any loss of heat, the library values would bring column 8 to
  140.2 °F at the very end, and its centre was at 143.6 after 39 hours. So the fault is not in the cooling. This
  concrete gave off more heat than the values say, or needed less of it for a degree.
- **Which input decides** (2026-12-29). Each of 13 inputs was changed alone in the numpy model, by a tenth, or by 5 °F for
  the temperatures of concrete and air. A tenth more heat in the cement, more of it that reacts or more pounds of it
  warm the centre's peak by 6.5 to 7.8 °F in both columns. 5 °F at placing move it by 4.8 to 5.2, a tenth of the
  aggregate's heat capacity by 3.6 to 4.4, and conductivity, wind and sunlight by 1.1 at most. This agrees with the
  point above: 17 to 20 °F are missing, and only the heat of the cement, which came from a formula, could hold so much.
  `tools/twin/heat_moves.py` keeps the rows, and `twin heat --case` shows them as `what_moves_it`. Nothing was fitted.
- **In the command line.** `fconc twin heat` lists the columns, and the kilns of §44.24, with how far off each is; with
  `--case` it shows each thermometer hour by hour. FrankenSim stays outside of the workspace. `tools/fsim_job.py` builds
  and tests the worker on a build machine, and `tools/twin/heat_table.py` keeps the solutions with the digest of every
  file of the worker. When one of these files changes, the table no longer builds until the job has run again. It works
  out the errors from the solutions and the measured series with a program of its own.
- **Limits.** One mix family, one city, one autumn and one winter week. Sunlight is averaged over the compass, and
  the insulated insets of the faces are left out. Nothing here is consumed, so GATE-FC-FSIM-RECONV is not touched.
- **GATE-TWIN-HEAT-01 (M1).** Both exact answers within 0.1 K. Heat released equals heat stored plus heat lost to
  one part in a million. Halving cells and steps moves no sensor by more than 0.25 K. Every sensor of both columns
  within 0.5 °F (rms) of the numpy model. The errors in `CONTRACT.md` equal a fresh run's. FX-TWIN-HEAT-01:
  conductivity read in the wrong unit, no sunlight, and width swapped with depth each break the agreement with the
  numpy model.

### 44.24 Real physics for the twin: the load and the kiln (BD-110, BD-111)

- **The load on its way (BD-110).** For each load of the seeded day: batch weights, concrete temperature, slump, age
  and drum turns from batching to discharge. The slump loss is the measured table of WSDOT report WA-RD 831.1, by
  drum speed, with and without retarder. The temperature drop in cold weather is ACI 306R's for a revolving drum; the
  rise in air above 90 °F is the mean of 19 Texas truck loads (FHWA/TX-89+1117-2). Yield stress is NISTIR 6094's
  equation for slumps above 100 mm. Viscosity is not a function of slump alone, so it is left out. The mix is the
  Pacific Northwest's average 4000 psi concrete (NRMCA, 2019). Batch weights and the first slump are drawn inside ASTM
  C94's tolerances and marked as generated. Section 8 of
  `planning/research/R8_ready_mix_operations_sources.md` has each page and what was checked on it.
- **No water is added on site,** unless the sites test the slump (§44.29). A ticket says how much C94 would still
  allow: what the scale left out.
- **Command.** `fconc gym loads --seed SEED` prints a day's tickets and readings, with the source of every number.
- **Every number says where it comes from.** A value carries a source id, or the word `generated`. Outside the range
  its source tested, it is `Unknown` and not the nearest end of the range.
- **GATE-TWIN-LOAD-01 (M1).** Each formula reproduces a value printed in its source; a load's history does not
  depend on the policy except through its times; and one seed gives the same bytes twice. FX-TWIN-LOAD-01: a slump
  asked for after the last measured minute, a drum speed the report did not test, and the cold-weather rule used in
  warm air each print `Unknown`.
- **One named kiln (BD-111).** Step 1, finding a real dry kiln with published shell temperatures, was done on
  2026-12-22 (`planning/research/R9_named_kiln_sources.md`). The kiln is Elizabeth Cimentos, Alhandra, Brazil: 60
  shell temperatures, one per metre, with chemistry, air flows and a plant heat balance. The second is Mugher line 3,
  Ethiopia, which prints slope, speed and fuel split. No US kiln with an open profile was found. Step 2 solves gas,
  bed and shell temperature, fill and residence time along the kiln, with `fs-conduction` for the refractory and
  shell. The heat of the reactions comes from `fconc-core`'s kiln balance, so mass is counted once.
- **What the kiln data cannot show.** Neither source gives the state of the lining. The resistance of coating and lost
  brick is therefore fitted to the shell, and the report says so. A fit is not a test: the test is Mugher's profile
  computed with Elizabeth's lining, and the heat balance of each plant. Nor can a shell show which way the bed moves:
  with the same lining, a kiln whose gas and bed flow the same way has a shell within 13 °C of the right one.
- **In the command line.** The command of §44.23 shows both kilns as well: the shell beside each published stretch, gas,
  bed, brick and shell along the length, and the heat account. It says of each kiln whether the lining was fitted to
  the shell it is shown beside. Mugher's shell is 82 °C too cold in the mean on FrankenSim too.
- **GATE-TWIN-KILN-01 (M1).** Heat in equals heat out to 0.1%. The residence time follows the published formula it
  cites. The error against each published shell temperature is printed. Two streams of constant heat capacity cool as
  the exact counterflow formula says. FX-TWIN-KILN-01: a kiln without its brick misses the published shell by more
  than that shell's own spread, and one with gas and bed flowing the same way misses the exact counterflow answer.

### 44.25 Real weather at the plants (BD-112)

- **Why.** Weather decides how concrete warms, cools and dries, and until 2026-12-22 the twin had none. The gym's
  loads took one air temperature that the caller made up.
- **The data.** NOAA's hourly station network (GHCNh, CC0) for 2023, the year of the plant table's emissions. Each
  plant gets the nearest station whose year is complete: 95% of the hours have temperature, dew point and wind, and
  the dew point is steady. 99 of the 100 plants have one, from 82 stations. Half are within 16 km and the farthest is
  71 km away. Ponce PR has none on its own side of the island.
- **Wrong readings that passed NOAA's checks** are left out and counted: 170.0 °C beside `17/04` in the report's own
  text, a dew point 16 °C above the temperature where a report lost a digit, and 0 °C on an August morning at a
  station under repair. The humidity sensor at Manti UT was failing, so its station is not used.
- **Checked against other thermometers.** NOAA's daily maximum and minimum are a separate product. At the 56 stations
  that have both, the hourly table goes more than 1.1 °C outside them on 17 of 19,827 days.
  `tools/twin/weather_daily.py` repeats the comparison.
- **What it does not say.** A station is not the plant: the one for Demopolis AL is 71 km away, at Meridian MS. One
  year is not a climate. There is no sunshine and no rain in the table. The equation below wants the wind 0.5 m above
  the concrete, and a station measures it about 10 m up (theconstructor.org's guide to ACI 305.1), so its rates are more
  likely too high than too low.
- **Command.** `fconc twin weather` prints each plant's station, distance and months. With `--day` and the station's
  hourly file, whose digest must be the table's, it prints that day hour by hour.
- **Drying.** For each hour it also gives the evaporation from fresh concrete at a stated temperature, by Menzel's
  equation: 0.44 (e_s − e_d)(0.253 + 0.096 v) lb/ft²/h, with vapour pressures in psi and wind in mph (Texas CTR
  0-5106-1, eq. 3-35, p. 43). That page names no unit for pressure. The Portland Cement Association's chart settles
  it (TTI 141-1, 1972, fig. 2-5, p. 7): in psi the equation is within 4% of the chart's lines for 5 to 20 mph, and in
  inches of mercury it gives twice as much. The same page has the limits: above about 0.2 lb/ft²/h cracking is
  likelier, and below 0.1 it is improbable. This replaces Uno's form in §19.9, which needs the relative humidity.
- **A real day in the gym.** `fconc gym loads` takes a plant, a day and the hourly file, and each load meets the air
  of its own hour. Between 40 and 90 °F no source covers the concrete's temperature on the road (§44.24), so a mild
  day prints `Unknown` there.
- **GATE-TWIN-WX-01 (M1).** The table is rebuilt byte for byte from the archived files. A second reader makes the same
  hours from NOAA's files, where they are at hand. No complete station that was examined is nearer than the one
  chosen. The evaporation equals a second program's, and the chart's value where its lines can be read.
  FX-TWIN-WX-01: a lost digit, a station under repair, a failing humidity sensor, a file with another digest and a
  station with two local times are each caught.

### 44.26 The least that cement must travel (BD-113)

No public record says where a plant's cement goes. USGS says what each district's plants shipped and what each state
took (`archive/twin/market.json`, §44.17). Many flows fit both. This section works out the one with the fewest
ton-kilometres. It is the twin's first result for the whole country that joins plants, ports and users. As far as the
shares of ports and counties below are right, it is a floor under the real haul; it is not an estimate of it.

- **Where cement starts.** 18 of USGS's districts hold 94 cement plants, where they stand (§44.13). Which plant ships
  what is unknown, so a ton may start at the nearest plant of its district. 34 customs districts stand at the town
  they are named for. In January to August 2026 the plants shipped 56,657,938 t and the states took 68,312,212 t. The
  other 11,654,274 t land at the ports, shared like the cement without clinker that cleared customs there. USGS does
  not say which plants served Alaska, Hawaii, Puerto Rico and buyers abroad. At most 869,676 t of the plants' tons,
  1.5%, went there, and they count as if they had stayed.
- **Where it is used.** 3,108 counties of the 48 joined states and D.C. USGS gives the tons of each state, and of 11
  areas inside California, Illinois, New York, Pennsylvania and Texas; table 2 of its yearbook names the counties
  along the lines. Each total is shared by the people counted in 2020 and sits at the county's center of population.
  The command labels county tons `ModelBasedDisaggregation` (INV-TWIN-10).
- **How bad that guess is, measured.** Had people shared out the five states' 23,440,557 t among the areas too, 6.7%
  would lie in the wrong area. Areas are far larger than counties, so this does not validate a county, and
  GATE-TWIN-COUNTY-01 stays `NotRun`. If tons follow the jobs at ready-mix plants instead (Census, 2023), 19% of them
  move to another county, and the least haul rises by 0.2%. Jobs share a state among its areas no better than people
  do (6.9%). With no guess, the floor is 2.50 billion t·km (`any_spread`).
- **The result.** 8,552,172,935,169 ton-metres, or 125.2 km for an average ton in a straight line. 74% of the tons
  travel 110 miles or less. E333 has 75% of domestic cement shipped less than 110 miles in an earlier period. That is
  context and no validation.
- **The proof.** Each origin has a value: the haul that one more ton there would save. By duality the values give a
  floor that no plan can beat, and the plan's haul equals it to the last ton-metre. `fconc_world::haul` works in whole
  numbers, checks this on every call, and `tools/twin/haul_table.py` solves the same problem with a second program.
- **What a loss adds.** `--without NAME` takes one origin away, and every port that is left lands the same share more.
  Without California's plants the country's haul grows by 71%, without those of Montana, Nevada, Oregon, Utah and
  Washington by 21%, without northern Texas by 19%, the port of Houston-Galveston by 19% and Florida by 18%. Without
  Kansas it falls by 4%, because its cement starts far from its users. No port's berths, silos or trucks are counted.
- **A check it passes in part.** If imports may land at any port, 67% of their tons land where customs saw them; if
  every county's share goes to the nearest port, 47% do. But San Francisco, Detroit, Savannah, Norfolk and Cleveland
  get nothing in the model, though 2,306,133 t are placed there.
- **A check it fails.** The value of a district's cement does not follow the average price that USGS published for
  2023. The rank correlation over 18 districts is 0.265, and chance reaches 0.401 in one of 20 tries. So the values
  are shown in kilometres and must not be read as prices, and BD-042 needs more than distance to explain them.
- **What it leaves out.** Roads, rail, barges and their costs; terminals; who owns which plant; and what kind of
  cement a buyer needs. BD-042 (M2) models flows with those.
- **Command.** `fconc twin haul` lists the origins with tons, mean haul and value, and each state with who serves it
  in the least plan. `--state XX` adds its counties. `scope` is `LeastHaulNotObserved`.
- **GATE-TWIN-HAUL-01 (M1).** The table is rebuilt byte for byte from the archived files, and both solvers find the
  same proven haul and the same value for every origin. FX-TWIN-HAUL-01: a wrong value, a plan that is not the least,
  tons that do not add up, a file with other bytes, a price table or a list of counties with other columns, and more
  jobs in a state's counties than in the state are each caught.

### 44.27 Where concrete is mixed (BD-114)

The twin knew 100 cement plants and none of the places that turn cement into concrete. Nobody publishes a list of
them. But EPA's Facility Registry holds the air and water permits that the states send it, with an industry code.
`archive/twin/readymix.json` lists every site there with the code of ready-mix concrete (NAICS 327320 or SIC 3273) on
a record that shows it in use.

- **The rule.** One record must have both the code and the sign of life: an air permit in operation, a water permit in
  force, an entry in operation in the emissions inventory, or an active toxics report. 9,672 of 23,400 sites pass.
- **The evidence for the rule.** The ready-mix plants that reported injuries to OSHA for 2024 were at work then. 5.4%
  of the sites that only show signs of life stand at one of their addresses, 3.2% of those that show nothing and 0.5%
  of those that are only marked shut. Of the sites with both a record in force and one marked shut, 3.7% do, so they
  stay in the list.
- **One row for one plant.** EPA often has a plant several times. Sites within 100 m of each other or with the same
  address are one place, which leaves 8,677 in 2,121 counties, 7,763 of them with a position.
- **It is no count.** Census has 6,356 establishments in 2023. In 44 states and D.C. the list has at least half as
  many places as Census has establishments, but Kansas has 430 for 76 and Wisconsin 36 for 202. 457 of OSHA's 1,065
  addresses are found, which is a lower bound. No total is estimated: that takes the `RmxFrame` of ADR-TWIN-05, for
  which this is the first of the six lists with part of the third, and OPEN-TWIN-RMXUNIT is unanswered.
- **What it is for.** Real addresses for a dispatch day in a real county (§44.28), and a second way to spread cement
  over counties (§44.26), which does not use it yet.

### 44.28 A dispatch day on a real map (BD-115)

The day of §44.10 has three made-up plants, sites anywhere in a square, and roads 1.3 times as long as a straight
line. `--ground san-antonio` replaces the map and keeps everything else, so that one can see what the map alone
changes.

- **The plants.** Seven places of §44.27 in Bexar County, Texas, that one operator runs. OSHA's reports for 2024 have
  five of their addresses. The table names them by EPA id and address. The firm's orders, trucks, times and costs are
  not known, and nothing here describes them.
- **The sites.** Where homes went up. Census asks a sample of households when their home was built, and estimates
  37,501 homes since 2020 in the county, give or take 1,784 at 90% (CEN-ACS-BUILT, table B25034, asked from 2020 to
  2024). They stand in 300 of its 1,139 block groups. An order comes from each new home with the same chance, at the
  middle of the group's people in 2020 (CEN-CENPOP-BG). For one group the estimate is rough: 17.6% of the new homes are
  in groups whose margin is larger than the estimate. Shops, roads and other work are not in the table.
- **Why not where people live.** The first version drew sites by population. New homes lie farther out, and 43% of them
  are south of the middle, where 36% of the people live. The mean way to the nearest plant is 10.9 km instead of 9.4.
- **OPEN-TWIN-PERMITS.** The City of San Antonio publishes each building permit with its place, houses and commercial
  work alike, under CC BY. But by the portal's terms of use, whoever uses it bears the city's costs in claims that come
  of that use, the city can end the right to use the data, and a rule against access by scripts may cover downloads.
  Accepting that is the owner's decision. Default: no, so no permit is in the repository.
- **The roads.** The shortest way along the streets among the 35,246 lines of Census's file for the county, without
  its trails, walks and parking lots (CEN-15, the first file taken from it). A freeway shares a point with every
  street that crosses it, so it is a net of its own, joined to the streets only at ramps and at its ends. The file has
  no one-way streets, turn bans or speeds.
- **What was measured.** All pairs of plant and home together are 1.180 times as far by road as in a straight line.
  For the plant nearest by road, counted by new homes, it is 1.375: 10.9 km against 7.9. The toy's 1.3 was assumed, and
  is a little low here for the trips that a dispatcher makes most.
- **What the map changes.** Played in Python for seeds 10,000 to 10,029. On the real map `nearest` earns $87,318 a day
  and `rolling` $120,583, so looking ahead is worth $33,265 (standard error $4,438), and it is worse on one of the 30
  days. On the toy's map with the same seeds it is worth $9,219 (standard error $2,867), and it is worse on 9 days. Per
  load that `nearest` brings, that is $129 against $82. The drive out takes 12 to 14 minutes instead of 24 to 26,
  because seven plants in one county are near most sites. With sites by population the gain was $32,492, so the result
  does not hang on this choice. The dollars stay assumptions.
- **The size.** As many trucks and orders for each plant as in the toy: 81 trucks and 23 to 39 orders. Truck speeds
  stay the US averages, so a trip here is about as long as its road and no city's traffic is in it.
- **How it is held.** `crates/fconc-world/reference/day.py` plays the same days in Python, and the engine must give
  the same log to the second and the cent. The properties of GATE-DSP-INVAR-01 hold on twelve of them. A program
  outside the process dispatches one over the pipe; for that, a view gives the road from each plant to each order.

### 44.29 Sites that test every load's slump (BD-116)

So far a load was refused only for its age or a cancelled order. On real sites its slump decides too, and slump falls
while a truck waits. With `--slump-test yes` the wait costs what it does to the concrete. The option is off by
default, and a day without it is unchanged.

- **The rule.** The order is for 4 in, and ASTM C94 lets a load be 1 in off. The plant knows the mean way out and
  gives each load the slump that will be 4 in after it, up to 1 in off, drawn evenly. The site tests when it could
  pour. A load that is too stiff gets water once, is mixed for 150 seconds and is tested again. One that is still off
  is refused, and so is one that is too wet. The rules for age and cancelled orders come first.
- **How slump falls.** The row of WA-RD 831.1 for 4 turns a minute and no retarder, scaled to the load's first slump.
- **What water gives back.** The site adds 10 lb a cubic yard for each inch that is missing, NRMCA's rule of thumb,
  and no more than the plant kept back. What that gains is one of 18 gains that the University of Texas measured in
  truck mixers: 0.35 to 2.8 in for a gallon in each cubic yard, 1.35 on average. Section 9 of
  `planning/research/R8_ready_mix_operations_sources.md` has the pages.
- **What is assumed.** The plant keeps back 5% of the water, 15 lb a cubic yard. Drums mix at 12 turns a minute. Sites
  refuse every load that is off. Slump is lost in proportion to what there is, before and after the water.
- **Is the curve right?** Ten times a Texas truck was tested twice with no water between, and these tests were not
  used to choose the curve. 80% of the slump was left on average; the curve says 74%, and the study's others up to 8
  turns a minute are further off. So concrete here stiffens somewhat too fast.
- **What it does to a day.** Played in Python for seeds 10,000 to 10,029, in dollars a day. The trucks that `nearest`
  lets wait now lose their loads as well, so looking ahead is worth more on both maps.

| Map | Slump test | `nearest` | `rolling` | Difference | Standard error | `rolling` worse on |
|---|---|---|---|---|---|---|
| toy | no | 30,982 | 40,202 | 9,219 | 2,867 | 9 of 30 days |
| toy | yes | 24,182 | 37,713 | 13,531 | 3,384 | 8 of 30 days |
| San Antonio | no | 87,318 | 120,583 | 33,265 | 4,438 | 1 of 30 days |
| San Antonio | yes | 73,575 | 120,071 | 46,497 | 6,295 | 1 of 30 days |

- **Beside the industry.** On those toy days 8.8% of the loads that `nearest` brings to a site get water and 3.3% are
  refused for their slump; with `rolling` it is 1.3% and 0.5%. In NRMCA's survey of 49 companies, 0.68% of the
  concrete was refused at the site for any reason in the report of 2025, and 0.31% in the one of 2024.
- **No strength is lost here.** The site adds only water that the plant kept back, so no load gets more than its mix
  allows. The Texas trucks did the same for up to 75 minutes, and it made no significant difference to strength. More
  water than that cost 7% to 14% of the strength at 28 days for another 5%. So the trap of PX-GYM-07, being late so that
  sites add water, needs sites that go beyond what was kept back. No source here says how often they do, so no such
  site is played. Nor would strength tests show it well: NRMCA's companies aim 1,420 psi above what is specified, three
  times the scatter of their tests. The trap has to be priced on the water itself.
- **It depends on the concrete.** With the same study's three other rows for up to 8 turns a minute, `nearest` loses
  5.5% to 11.8% of its loads for their slump and `rolling` 1.9% to 6.7%. So no share of refused loads is a forecast,
  and every answer says so.
- **How it is held.** `crates/fconc-world/reference/slump.py` is the second implementation, and `tests/slump.rs`
  requires equal logs, money, tickets and readings from both. `tests/rules.rs` holds 10,000 random days and all the
  small ones to every rule of §44.9, with an auditor that works out each load's slump by itself.

### 44.30 What a change in demand or a stopped kiln does (BD-117)

The twin so far shows the country as it was. `fconc twin shock` asks what one change would have done to it in the last
twelve months of USGS's reports: a state takes more or less cement, or some of a district's kilns stop. Both answers
are measured on the archive of USGS's monthly reports since 2005.

- **Who feels a state's demand.** Who supplies whom is public only in part, for rail (§44.31). The map guesses it from
  distance: an origin's part of a county falls by a factor e with every 200 km, and everybody's totals of January to
  August 2026 (§44.26) are kept. The test uses a map with the totals of 2015; the 200 km did best of seven distances
  to that year. Given what each state took, it guesses a district's shipments since then from the same month a year
  before with a mean error of 7.14%. With the nation's growth in its place it is 9.74%, and with no change 11.30%. The
  map was closer in 116 of 128 months.
- **What a stopped kiln costs.** For each ton of clinker that a district makes less than expected, it ships 0.40 t less
  in that month and the next five, with a standard error of 0.05, since 2016. To 2015 it was 0.62 t. The answers use the
  newer rate, which no later years can test. The older one explains 7.4% of the squared error on the years since, so the
  effect is real and small beside a month's other surprises. The rest comes from stocks or bought clinker, or is missed
  later. An answer's range is two standard errors on each side: with made-up shipments on the real clinker, that held
  the truth in at least 90% of the tries.
- **It is a habit, not a cause.** Shipments are 0.11 t lower for each such ton already in the three months before.
  Some kilns stop because sales are poor, and others as planned, with stocks laid in. A breakdown may cost less or more.
- **Who steps in is not settled.** Letting the map hand the lost sales to others explains 6.6% of the squared error
  where the loss alone explains 6.5%, and does better in 6 of 11 years. So the command names nobody.
- **The kilns fit the months.** USGS's yearbook counts the kilns of each district and their tons a day. In none of 792
  district-months since 2023 did a district make more than that; the highest is 95%. Districts with few kilns have the
  most uneven months: the rank correlation is 0.739, and chance alone reaches 0.401 in one of 20 tries.
- **What is assumed.** A stopped kiln is taken to have made an equal share of what its district made that month, which
  is less than it can make, and no other kiln runs harder for it. An answer is a change against months that happened,
  not a forecast. No plant's own output is shown.
- **How it is held.** `tools/twin/shock_table.py` builds `archive/twin/shock.json` and answers the same questions as
  the command, to the ton. `test_shock_table.py` rebuilds the table, compares its last year with another program's
  reading of USGS's newest workbook, and finds planted effects again.

### 44.31 Cement that went by rail (BD-118)

The twin's map of who supplies whom (§44.30) is a guess from distance. Railroads must give the Surface Transportation
Board a sample of their waybills, and the Board publishes a part of each: the commodity, the tons, the billed revenue
and, where at least three stations share the traffic, the regions where the load began and ended. For cement that goes
by rail this shows real flows. `fconc twin rail` prints them for 2021 to 2024.

- **What it holds.** 125,000 sampled waybills of delivered cement, about one in five. Those of 2024 stand for 23.6 Mt,
  about a fifth of US cement. The table has 203 pairs of 68 regions: loads with both ends named and one bill from start
  to end, 31% to 38% of the tons. Each pair and each year's total has the standard error of its sample. The largest
  flow of 2024 is San Antonio to Houston, 0.88 Mt with an error of 0.10 Mt.
- **What is left out.** A railroad that takes a load over from another may write a new bill, whose start is only where
  the two meet. Such loads are in no pair, even where the Board names both ends: 1.0 Mt in 2024. The year's total counts
  them by the last bill. There are 1.5 Mt more on last bills than on first ones in 2024 and 3.1 Mt in 2021. Some first
  railroads need not report. Where one called its bill a whole one, the load is counted twice, and the public file does
  not tell which.
- **What is filled in.** Some waybills give cars and no tons. They count with the year's mean tons a car: 2.4% of 2024,
  but 83% of what left the region of Indianapolis. Each pair says how much of it is filled in.
- **It agrees with others on tons, but for one year.** The six largest railroads reported 21.7 Mt for 2024; the sample
  has 9% more, and it also holds smaller railroads. USGS's yearbook has 22.1 Mt by rail in 2023, and the sample 7%
  more. For 2022 the sample has 28% more, which is not explained.
- **It tests the map.** If cement is made or landed where it boards the train, and used where it leaves it, then what
  one region sends another by rail is a floor for all that it sends there. The map's reach of 200 km was chosen on
  USGS's shipments to 2015, before a waybill was read. With each year's own totals it lacks 6.7% to 9.5% of the rail
  tons, and a map without distances 47% to 56%. Reaches of 50, 100 and 800 km do worse in every year. Between them
  the waybills do not choose: 150 km is best in 2023 and 300 km in 2024, and counted by regions that lack tons 400 km
  does better than 200 every year. The largest gap is Tulsa to Des Moines: 0.30 Mt by rail, 0.10 Mt on the map.
- **What the test leaves open.** Neither condition always holds. USGS says that 70% of the cement on rails went to a
  terminal in 2023, and trucks took it on from there. The test sees tons that the map lacks and never tons that it has
  too many of, and only whole USGS districts. The pairs tested are 29% to 37% of the tons by rail.
- **Its prices are not prices.** Railroads may disguise what a contract pays, and the Board warns that comparing the
  bills may mislead. In 2024 the sample has $44.77 a ton and the railroads' own reports $35.96. The bills are mostly
  higher for longer hauls, from $21 a ton up to 100 miles to $88 beyond 1,000. No shipper's price follows from that.
- **No plant is named.** A region's tons can come from several plants and terminals. The answer counts the cement
  plants in a region and gives none of them any tons.
- **How it is held.** `tools/twin/rail_table.py` builds `archive/twin/rail.json` from the archived files (TRN-06).
  `test_rail_table.py` rebuilds it, adds the tons up again another way, and draws made-up samples to see that the
  standard error is right. The confidential sample is never asked for.

### 44.32 What it costs to bring cement to a county (BD-119)

The README promises each plant's delivered-cost distance to its markets, and §34.7 names `fconc twin route` for it.
The command now gives it from public maps and public rates: from 94 plants and 31 ports to 3,108 counties, by truck
all the way, or by train or barge to one of 268 terminals and on by truck.

- **The ways are measured.** Roads are the quickest legal way for a truck on the Federal Highway Administration's
  freight network. Tracks are the lines in service of the Federal Railroad Administration's map, whoever owns them.
  Rivers and the 189 docks where cement is handled come from the Corps of Engineers. A barge has a price only on the
  connected inland rivers and the Gulf's canal. Of a way over a lake or the sea only the length is known. Roads are
  measured up to 600 km from a plant or port and 240 km from a terminal, and longer ones are left out.
- **The rates are public, and most are not cement's.** USDA publishes what trucks and barges charge for grain. The
  line for trains is fitted to the waybills for cement (§44.31) and scaled to the dollars per ton that the six largest
  railroads reported. All are of 2024.
- **The lengths hold up.** Between two regions the waybills' miles are 1.01 times the map's in the median of 149
  pairs, and half of the pairs lie between 0.93 and 1.11. On the Mississippi and the Ohio 70 ways agree with the
  rivers' own mile marks within 6 miles and 2%.
- **The rates do not explain who took the train.** Where cement went by rail from one region to another, the train was
  the cheaper way for 16% to 20% of the tons, depending on the year. With trucks at 150% of the rate it is 72% to 92%.
  So cement pays more for its trucks than grain does, or large customers pay the railroads less than the mean. The
  table cannot tell which, so nothing was tuned, and the command lets the user set each carrier's percentage.
- **It does not say who supplies whom.** If each county took the cheapest way, 93.4% of the tons would come by truck
  alone and 0.2% by train. In 2023 plants sent 15.4 Mt to their terminals by train and 8.8 Mt by barge, by USGS's
  count. Capacity, prices, contracts and who owns a terminal decide the rest, and none of these is in the table. A
  trial that let the cheapest way take all made a worse map of shipments than distance does, so §44.30 keeps its map.
- **What a terminal charges is not public.** It is 0 unless the user gives it. The answer says for each way how much a
  terminal could charge before the truck is as cheap.
- **Where a plant is.** The ways start where the plant stands by §44.13. MSHA's point lies 5 to 36 km off for ten
  plants of the mainland, and from there many of these ways would be wrong.
- **How it is held.** `tools/twin/test_route_table.py` rebuilds the table byte for byte, fits the lines of cost and
  searches for the cheapest ways a second time, and tries the network code on made-up maps. The command is held to the
  answers of the Python program (`crates/fconc-cli/tests/twin_route.rs`).
- **What §34.7 asks for beyond this.** The command there runs a network-flow solver and a mode option, and comes at
  M2. This one compares ways and moves no tons, so that part stays with BD-042 (M2).

### 44.33 How a kiln stops and starts (BD-120)

The twin knew the hours that each kiln ran in 2023, and nothing of how a kiln runs through a year. Two public records
show some of it. `fconc twin stops` answers from both.

- **Two kilns by the hour.** Three cement plants in New York were in a cap-and-trade programme for nitrogen oxides. So
  they filed every hour of their kilns with EPA: whether it burned fuel, and how much gas left the stack. Catskill had
  one kiln, on record from April 2003 to October 2010 with a gap of eleven months. Glens Falls had one, on record from
  May to September until 2018. Ravena's stack served two kilns, so its hours serve only as a check.
- **How often they stop.** 427 stops, of which 128 lasted at most two hours and 73 two days or more. After 26% of the
  starts the kiln stood again within a day, and after 40% within three. All six stops of known length that lasted
  a month or more began in 2009 or 2010, when little cement was sold. Glens Falls also stood for the first 731 hours of
  its record, in July 2002, and since when is not known.
- **How they come back.** After a stop of an hour or two the gas flow was back at nine tenths of its level 9 hours after
  the start at Catskill and 4 at Glens Falls, in the median. After two days or more it was 18 and 20 hours.
- **The hours are right.** Each filing states the hours of its quarter. They equal those read from it in 185 of 189
  cases, and the other four are Ravena's. Ravena's hours of five years agree with its greenhouse gas reports within
  1.3%. For 2012 the report has 5,706 hours and the filings 8,516.
- **Hours that are no record.** Glens Falls' filings of 2016 to 2018 list April as 720 hours without fuel. Its yearly
  report leaves room for only 364 idle hours outside the summer of 2016. So April is left out.
- **Two kilns are not the country.** In 2010 to 2018 Glens Falls ran 73.7% of its hours, and the stacks with one kiln in
  the greenhouse gas reports 71.9%. Its hourly record flatters it: it ran 87.5% of May to September and 63.7% of the
  other months. A first version put years together from the seasons of both kilns. It hid this, and it is gone.
- **What it cannot show.** Both kilns are closed. The filings do not say why a kiln stopped. Gas is not clinker, and a
  kiln that is being heated counts as running. How a yearly overhaul runs is on record at Catskill only.
- **How it is held.** `tools/twin/test_stops_table.py` rebuilds the table, finds stops and returns that were planted,
  and holds the extract to digits alone, as the filings name people. The command is held to the program's answers
  (`crates/fconc-cli/tests/twin_stops.rs`).

### 44.34 How much cement lies in stock (BD-121)

A stopped kiln hurts nobody as long as its district can ship from stock. The twin knew the stocks of one day, the end of
2023. `fconc twin stock` gives them by district for the end of each month from 2005 to 2023.

- **Counts and flows.** USGS counts cement and clinker in stock at the end of each year (Minerals Yearbook, tables 3 and
  5, 20 editions). Each month it prints the clinker made and the cement shipped by district. The path starts at one
  count, adds the clinker as cement, takes away the shipments, and meets the next count. What is missing there is spread
  over the days of the year. It is 2.4% of the year's shipments in the median and 18.7% at most.
- **Cold districts fill up in winter.** In Iowa, Nebraska and South Dakota the stock covers 106.1 days of mean shipments
  at the end of March and 47.6 at the end of October, in the median of 19 years. Illinois, Michigan, and Indiana with
  Ohio rise and fall alike. A low and a high month are named only where three tests agree. The other years must explain
  half of the squares of a year's months. Both halves of the record must give the same months, or those beside them. So
  must another way of sharing out what is missing. In 14 districts no month is named.
- **How far to trust a month.** With one count hidden, the flows on both sides miss it by 10.3 days (root mean square),
  and a straight line by 11.7. Carried on for a year without a count, the account is 19.4 days off, and the last count
  repeated 15.9. So the table ends with the last count. No count within a year tests the season.
- **Low stocks and lost sales.** For each ton of clinker lost in six months a district shipped 0.622 t less if its stock
  had been low for the season, and 0.418 t less if not. The difference is 0.204, with a standard error of 0.055 if years
  are left out in turn and 0.132 if districts are. So `twin shock` keeps one rate for all.
- **What a stopped kiln would have cost.** `--kilns 1 --from 2023-03 --months 3` with a district lets kilns stand
  still in a real year, each with an equal share of the month's clinker, and takes the whole loss out of the stock.
  Had one of Kansas's three kilns stood from March to May 2023, the stock would have covered 20.6 days at the end of
  October and not 52.7. The least on record is 18.5. The loss counts only the cement that a kiln's own clinker usually
  gives, since the clinker that a district buys would still have come. It is no forecast, and the envelope says so.
- **What the numbers are not.** Stocks include imported cement and terminals outside the district, and shipments are of
  the district's own cement. So `days` is too high where much imported cement is sold. The cement per ton of clinker
  includes cement from imported clinker, which makes it 1.401 in Michigan in 2013.
- **What a fresh reader found.** A first version counted Michigan's stocks of 2022 and 2023, which by USGS's footnote
  include stocks of no district. It also named a low and a high month in seven districts, which hung on the year where
  the record was split. And it set six months of lost clinker against one month of sales. All three are repaired. The
  question about stopped kilns first counted bought clinker as lost and was labelled an observation, which the reader
  found too.
- **How it is held.** `tools/twin/test_stock_table.py` rebuilds the table, follows a made-up year by hand, and finds a
  hidden count, a season and a cost of low stock that were planted. The command is held to the program's answers
  (`crates/fconc-cli/tests/twin_stock.rs`).

### 44.35 What cement sold for (BD-122)

The twin knew what cement costs to move and what concrete costs in place, but not what the cement itself brought.
`fconc twin price` gives USGS's average before delivery for each district and year from 2003 to 2023 (Minerals Yearbook,
tables 5 and 11, 20 editions), with tons, value, kilns, capacity and clinker.

- **Against another count.** The nation's average rose from $73.50 to $151.00, by 105%, and BLS's producer price index
  for cement (WPU1322) by 119%. The yearly changes are 1.3 points apart in the mean and 3.0 at most. The rows miss
  USGS's totals by 0.4% at most. When USGS printed a price again a year later, 12 of 376 had moved by more than 1%.
- **Rows that contradict themselves.** Seven do. In 2012 USGS printed a capacity of 3,830,000 t for Iowa, Nebraska and
  South Dakota, and corrected it to 4,880,000 t in a footnote of the next yearbook. The other three capacities are
  judged by the kilns' daily capacity, and one of them stays undecided: southern Texas in 2023 used 72% or 74% of it.
  For the three prices the averages are used, since with them the rows give the nation's average and with the values
  they do not.
- **The sea.** Where bringing cement from the best seaport costs $10 more (the freight of §44.32), the price was 2.4%
  higher in the mean of all years (standard error 0.5, 18 districts). For districts left out in turn the error falls
  from 5.8% to 3.8%. By single years the link runs from 0.7% in 2006 to 3.7% in 2012, and it was weakest in 2005 to 2007
  when kilns were fullest. It was seen before it was tested, plants stand farther apart inland, and prices near the sea
  are partly those of imported cement. So it is no proof that imports hold prices down.
- **No district stays dear or cheap for good.** In five years it loses 0.41 of its distance from the mean of the others
  (standard error 0.10 by district).
- **Full kilns and prices.** Between districts, ten points more of use go with a rise that is 0.45% larger a year later
  (0.33) and 1.86% larger three years later (0.50). Years left out in turn are hardly predicted better. For the nation
  ten points more go with a rise 2.8 points larger in the next year (1.0), in 19 years with one crash. So a model of
  price setting that rests on use alone would have little support here.
- **What the numbers are not.** A mean over all customers and kinds of cement, at the seller's plant or terminal, with
  imported cement in it where USGS could tell the district. No plant's price can be read from it.
- **What a fresh reader found.** The reader rebuilt all rows with a reader of their own and found no wrong number. They
  found USGS's footnote on 2012, a sentence on full kilns that claimed more than was tested, that imported cement was
  not mentioned, and that the link to the sea is uneven from year to year. All are repaired.
- **How it is held.** `tools/twin/test_price_table.py` reads the stored workbooks again and rebuilds the table. It finds
  effects that were planted, and does not find one in noise. The command is held to the program's answers
  (`crates/fconc-cli/tests/twin_price.rs`).

### 44.36 What the kilns burned (BD-123)

The twin knew where kilns stand, when they stop and what their cement brought, but not what they burn. `fconc twin
energy` gives seven fuels, the heat, the CO2 and the power of US cement plants for each year from 2003 to 2023 and each
kind of kiln (Minerals Yearbook, tables 7 and 8, 20 editions). The heat and CO2 of a unit of fuel are the defaults of
EPA's reporting rule (40 CFR 98, table C-1). The stone's CO2 is reckoned as in EPA's national inventory.

- **What nobody knows has two ends.** The tables do not say what was in `solid` and `liquid` waste, nor how much of
  the oil was light. So each number that hangs on them is given for municipal waste, ethanol and No. 2 oil, and for
  plastics, used oil and No. 6 oil. In 2023 the heat of a ton of clinker is 4.20 to 4.89 GJ, and wastes gave 15.3 to
  27.2% of it.
- **Gas took coal's place.** Coal fell from 9.46 to 4.18 million t. Gas gave 3.4 to 3.6% of the heat in 2003 and 26.1 to
  30.3% in 2023. Twenty-six plants with wet kilns only became seven.
- **Against another count.** What the plants reported to EPA lies between the ends in 12 of 14 years, and 2011 and 2020
  lie below them. The middle is 1.2% off in the mean and 3.6% at most, and above EPA's sum in 11 years. The clinker's
  lime could explain that: at 60% and not 65% the middle of 2023 would be 4.6% lower. The agreement of 2010 says less
  than the others, since a fifth of that year's sum was fuel reported apart, perhaps with the same factors. In later
  years that was 4% at most.
- **Why the fuel's CO2 per ton fell.** From 2004 to 2023 it fell by 49 to 112 kg. Wet kilns that closed account for 32
  to 48 kg and other fuels for 51 to 60 kg. What the kilns' own need of heat did lies between 24 kg less and 54 kg more,
  so its sign is unknown.
- **Emptier kilns.** Heat per ton of dry kilns rises by 0.4% (standard error 0.7) at the low end and by 0.7% (1.1) at
  the high end if the country's kilns are ten points less full than the year before, and power per ton by 1.0% (0.6).
  None of it is sure, so no model here may take a part-load penalty from this table.
- **Rows that contradict themselves.** Four do by more than 2%. The parts of the oil of 2011 are 40% of the printed sum,
  and nothing says which is wrong; it is 0.4% of the year's heat. For 2017 USGS prints 289 kWh a ton in two yearbooks,
  and its own power over its own cement is 137.
- **Another fuel.** `--replace coal --with gas --percent 100` moves 121,195 TJ in 2023 and takes off 4,619,950 t of
  CO2, or 7.0%. By the lower heating value a kiln would need 4 to 6% more gas than that and save 6 to 7% less. A swap
  to solid waste could raise the CO2 where the answer has it fall, if the waste were wood or by-products. The answer
  is labelled a counterfactual. It asks for no pipe, burner or permit.
- **What a fresh reader found.** The reader rebuilt all rows with a reader of their own and found no wrong number, and
  the arithmetic of the command equal to the program's for 88,200 questions. They found words that claimed too much: the
  independence of the two counts, the ends of solid waste, the part of heat in the fall, and which plants are counted.
  All are repaired, and the split of EPA's sum and the lime are now in the answer.
- **How it is held.** `tools/twin/test_energy_table.py` reads the stored workbooks again and rebuilds the table, finds
  effects that were planted, and tries mixtures of the unknown wastes for every pair of fuels. The command is held to
  the program's answers (`crates/fconc-cli/tests/twin_energy.rs`).

### 44.37 Who gives way when demand changes (BD-124)

`fconc twin shock` shares a change of demand among everybody who sells in an area. That holds for months. Over years it
does not: from 2006 to 2009 demand fell by 44%, clinker by 37% and imports by 81%. `fconc twin swing` says which of 18
districts of kilns and 31 ports would send less or more. Each area's demand is split by a source's pull and by freight,
and a district pulls harder when its kilns stand idle.

- **Two numbers for the whole country.** One source that is $5 a ton nearer than another like it sells e times as much.
  A district that uses ten points less of its capacity pulls as if its cement were $3 a ton cheaper. How strongly each
  source pulls otherwise is worked out from one year, so that every source sends what it sent.
- **Judged on other years.** Fitted on the years to 2012 and asked about 2013 to 2023, given each area's demand and each
  district's capacity, the rule misplaces 11.2% of the tons. No change gives 11.7%, everybody in step 13.7%, kilns that
  follow the nation in part 12.7%, and the rule without its second number 12.8%. The other way round it is 14.6% against
  36.2, 21.9, 18.1 and 20.3%. If the sources trade their places on the map, the errors grow to 12.8 to 13.5% and 17.5 to
  18.9%.
- **Where it is no better.** No change at all was nearer in 2005, 2006, 2017, 2022 and 2023. For the sums of all kilns
  and of all ports since 2013, kilns that follow the nation in part were nearer (3.1 and 13.4% against 3.4 and 15.3%).
  In both great swings the rule has the kilns make too much: 28% less and not 37% to 2009, and 28% more and not 15% from
  2013 to 2022.
- **What the second number means is open.** Idle kilns that sell for less would look so, and so would importers who ask
  more or stay away. The prices that were paid (§44.35) do not decide it. Ten pairs of numbers fit nearly alike. By them
  the kilns would make 12.0 to 15.1% less if demand fell by a fifth.
- **What it says.** With 20% less demand kilns make 13.7% less clinker, and imports fall by 40.9%. Colorado and Wyoming
  lose 19.3%, and southern Texas 8.9%, because there ships give way. With 50% more, five districts would need more than
  their capacity. They are named and not held back.
- **What it cannot say.** If a port's own landed price counted in full, the errors would be 25.8 and 63.6% and not 14.3
  and 11.1%, so nobody can ask about a duty. The capacity of the later year helps in one half and hurts in the other, so
  nobody can ask about a new or a closed kiln. Single ports are off by 15 to 114% of their tons.
- **What a fresh reader found.** They worked out all errors again with a program of their own and found them right. They
  compared the command's code with the program for 210 questions, and the kilns' part was a tenth too low whenever
  demand fell. They also found that the text took one reading of the second number for a fact, and that a rule beside it
  was as good for the two sums. All of it is repaired, and both sums are now printed for every rule.
- **How it is held.** `tools/twin/test_swing_table.py` reads the stored yearbooks again and compares the ports and areas
  with the printed sums, finds numbers that were planted in both halves, and rebuilds the table. The command is held to
  the program's answers (`crates/fconc-cli/tests/twin_swing.rs`).

### 44.38 The country's cement month by month (BD-125)

`fconc twin shock` answers for the first months after a change and `fconc twin swing` for years. `fconc twin run` joins
them. It starts from the months that USGS has printed and is then told only what each of 55 areas wants. It works out
which of 18 districts ships it, how much comes from abroad and how much clinker the kilns make, for 24 months. This is a
step towards the scenario runs of M2, in which owners, prices and breakdowns act.

- **Three numbers for the whole country.** Freight and the pull of idle kilns work as in §44.37, but the pull answers
  to a district's own sales and not to its capacity. It does so by and by: each month moves the mean that counts by
  one part in twelve (one in six by the early half, one in 24 by the late one). The monthly reports know nothing of
  the yearbooks that `twin swing` was fitted on, and yet they give nearly the same two numbers: $6 a ton for freight
  and $30 for a kiln that stands idle, against $5 and $30.
- **Judged on other years.** Fitted on the runs that start in 2006 to 2014 and judged on those of 2016 to 2024, the rule
  misplaces 6.2% of the tons of the first year and 7.6% of the second, by district and month. As in the year before
  gives 10.3 and 12.8%, everybody in step 8.8 and 10.7%, kilns that follow the nation in part 8.9 and 10.5%. The other
  way round it is 7.8 and 11.5% against 15.5 and 24.8%, 11.1 and 15.7%, 10.6 and 14.4%.
- **What the second and third number are worth.** Freight alone misplaces 6.3 and 8.5% since 2016, and 8.8 and 14.2%
  before. So they earn their place in the second year and in the slump.
- **The replay is no hindsight.** A run that starts in a judged year uses the numbers of the other half. From January
  2008 it has the kilns sell 61.5 million tons in 2009 and make 58.8 million tons of clinker; they sold 63.5 and made
  56.2 million. It has 31.2% too much come from abroad.
- **Clinker without a fitted number.** The first version fitted by which part of a change in sales the kilns change
  their clinker. The halves gave 0.95 and 0.50, and with the small part the run made 29.3% too much in 2009. A fresh
  reader showed that everybody in step was twice as near for the yearly sum. Now the kilns make what they made in the
  year before, spread as in five years, and follow their sales in full. The mean error of a year's sum is 2.2 and 3.3%,
  the largest 8.0%. This was chosen after a look at all years. Since 2016 it is no better by month than to repeat the
  usual months (12.5 and 13.5% against 12.6 and 13.5%), and it nearly always has a little too much made.
- **Where it is weak.** The yearly sum of imports is off by 7.6 and 15.4% in the mean and by up to 59.2%. Runs that
  start in 2021 to 2024 leave 5.0 to 16.0% too little to the importers. No judged year had demand more than 13% over
  or 38% under that before the start.
- **What it cannot say.** Kilns do not measurably answer to their stocks, and the stock that a run piles up tells less
  than to expect no change (11.4 days of sales off against 9.8, in 284 counts). Capacity is not in the rule, because
  that of the later year made it worse; districts that would need more than theirs are named in `too_full`.
- **What it says.** With 20% less demand from the first month on, imports fall by 34.2% in the first year and by 45.1%
  in the second, kilns sell 16.9 and 14.5% less, and make 15.5 and 14.5% less clinker.
- **What fresh reading found.** The clinker above; that the command showed runs of judged years with numbers that knew
  these years; four sentences that claimed too much. The reader worked out all errors with a program of their own, and
  compared the command's code with the program for 108 questions. A line-by-line copy of the code found that the program
  lost up to 31 tons of imports in a split. All of it is repaired.
- **How it is held.** `tools/twin/test_run_table.py` compares the months with the reports, works a run out in another
  way, finds numbers that were planted in both halves, works out the errors by hand, and rebuilds the table. The command
  is held to the program's answers (`crates/fconc-cli/tests/twin_run.rs`).

### 44.39 How hot a thick pour gets inside (BD-126)

The twin could say what concrete costs, where it is mixed and what the weather was. It could not say what happens in the
concrete after it is placed. In thick members that is a real decision: above about 158 °F the hardened paste can swell
and crack years later, so owners set a limit, and the contractor has to choose the mix and cool the concrete before
anybody knows how hot it gets. `fconc twin pour` answers that for a footing, a column, a cap or a wall.

- **Sixty measured members.** 36 come from one report on two bridges over the Missouri in Iowa, all of one mix; 24
  from five reports on bridges in Texas, Alabama, North Carolina and Iowa. The archive holds sizes, mixes, days, peaks
  and the place in the report, and for 44 of them the measured curve by the hour, read from the drawings and not from
  pixels. The air is NOAA's at the nearest airport for the four days after each pour. No text and no picture is kept.
  Members of the same reports that cannot be used are named with the reason (`checks.left_out`).
- **The rule.** Heat flows through a cross-section to the air, through forms and blankets, and into the soil under a
  footing. Each cell hardens by the equations of Riding et al. (2012). These equations were made in a laboratory. Three
  numbers are fitted to the measured peaks: 115% of their heat, 125% of their speed, and blankets that hold back R 1.
- **Judged on the other group.** By Iowa's numbers the peaks elsewhere are off by 7.0 °F (as a root mean square), and by
  the others' numbers Iowa's by 7.0 °F. The equations as published are off by 18.8 and 15.1 °F, in the mean 17.6 and
  13.4 °F too cold. The trade's quick rule is off by 19.9 and 14.6 °F, in the mean 17.7 and 8.7 °F too hot. What is
  known of a pour's own cement and ash, its soil and its wind does not help.
- **Beside the program that engineers use.** Three reports tell what ConcreteWorks said about the same members. For
  Iowa's 36 it had only the mix and its own default values, and was off by 15.3 °F, 35 times too cold; the rule by the
  others' numbers is off by 7.0 °F. For 15 in Texas and Alabama it had been given the concrete's heat as a calorimeter
  measured it, and was off by 6.2 °F, the rule by 7.5 °F without that. A measurement of the heat is worth more than any
  rule for it. Texas's table does not say which of two twin footings it means; the one with the same peak was taken.
- **What a limit of 160 °F would have meant.** Seven members went over it. The published equations would have let six of
  them pass. The rule with its margin lets none pass and holds back three that stayed under; the quick rule holds back
  nine. Seven is a small number.
- **The margin.** Eight of ten pours lay between 11.7 °F cooler and 7.9 °F hotter than was said, in Iowa and elsewhere
  by themselves and by both ways to judge. The worst was 22.9 °F hotter, a footing placed in winter for which the report
  took the first reading as the placing temperature.
- **Blankets.** They were sold as R 5, the report puts them at 2.5 in effect, and by the peaks they held back about 1.
  A pour under blankets that do what they are sold for gets hotter: a wall of 3.25 ft in steel forms by up to 16 °F. So
  an answer about a pour with blankets has that peak too.
- **All over the cross-section.** With `--section` the command also gives every cell's temperature every six hours, for
  drawings of a pour as it heats and cools. What was measured is the middle. The outer cells are a picture.
- **What it cannot say.** The largest difference between the middle and the side decides whether the surface cracks.
  It was measured for 35 pours, and the rule is off by 11.6 °F where a guess at the mean is off by 11.2 °F. Nobody
  measured how deep the thermometers at the sides sat, and by the report's own table an inch is worth 3.7 °F. So the
  command does not tell it. The hour of the peak is off by 5 hours in the median and by up to 23. Retarders,
  accelerators, cooling pipes and type III cement are not in the rule.
- **Choices made after a look at the pours.** The peaks alone could not tell more heat from faster hardening, so the
  hour counts too, two hours as much as one degree. Without it the command's numbers would be 120%, 100% and the same
  blankets, a tenth of a degree better at the peaks and nearly two hours worse; the numbers that judge each group
  would not change. At first the hour was the first one at the top reading; a fresh reader showed that thermometers
  stand there for hours, and now it is the middle of them.
- **What else fresh reading found.** The reader rebuilt the solver and every number with programs of their own (all
  peaks within 0.33 °F) and found no fault in the code. They found that the switch for blankets hid how weak those of
  the fit were; that the margin held for all pours together and not for those outside Iowa; that the range of tested
  sizes counted a pour that is not judged; that wind and silica fume went into the judging though the command does not
  ask for them; and which facts the reports had only assumed. All of it is repaired. While checking that, another
  measured footing turned up in the same dissertation, 10 ft deep, which had been overlooked; the rule had it 3.7 °F too
  cold.
- **Readings of the first day were tried and not taken** (2026-12-29). 46 pours have a measured curve, so a forecast can
  be corrected by what the thermometer said so far and judged on the hours after it. Two ways were tried, each with
  numbers chosen on the other group: to add a part of the miss so far, and to change heat and speed until the curve
  follows the readings. The bar, set before: a quarter less error of the peak after 24 hours, in Iowa and elsewhere. The
  first way got from 6.9 to 5.7 °F in Iowa and from 5.1 to 5.2 °F elsewhere, the second to 6.9 and 8.8 °F. After 12
  hours neither helped at all. The first day shows when the concrete starts and not how much heat is still to come.
- **Nine mixes that lost no heat** (2026-12-29). The Bureau of Reclamation measured how much nine mixes warm when no
  heat gets away (DSO-2015-02; `checks.lossless`). None was used for a fit. The published equations are off by 8.0 °F
  (as a root mean square) and in the mean 4.0 °F too hot; the command's numbers are off by 20.0 °F, in the mean 18.0 °F
  too hot. Yet 49 of 55 members were hotter at the hour of their peak than the published equations allow without any
  loss, and only seven were hotter than where these end after 28 days. So members on site harden faster than the
  equations say, and the fitted 115% stands for more than the cement's heat. Nobody measured what.
- **Slag and ash.** Half slag warmed the concrete as much as cement alone (104 and 103 °F), 70% slag to 98 °F; a
  quarter, half and three quarters of class F ash gave 92, 72 and 48 °F. The rule tells too much for all of them.
- **Fitting both together was tried and not taken** (2026-12-29). The three numbers were chosen on a group's pours and
  the nine mixes at once, and judged on the other group. The bars, set before: 7.5 °F blind each way, and 10 °F on the
  nine mixes with the numbers fitted on everything. It gave 7.5 °F in Iowa, 10.1 °F elsewhere, and 12.8 °F on the
  mixes. So the command keeps its numbers and says that it runs hot where next to no heat escapes.
- **How it is held.** `tools/twin/test_pour_table.py` compares cells with the reports, sets the solver against sums
  with exact answers, halves its cells for every pour, works out every error again and rebuilds the table. The command
  is held to the program's answers (`crates/fconc-cli/tests/twin_pour.rs`).

### 44.40 How strong a changed mix gets (BD-127)

The twin knows what cement costs, where it is made and what CO2 it carries. The lever that a concrete plant has is the
mix: less cement, more slag or ash, less water. What that does to the strength was missing. `fconc mix change` answers
it for the strength at 28 days, from one mix that was tested.

- **Four sets of measurements.** The rule is fitted on 419 laboratory mixes that I-C. Yeh published and on 187 from 41
  other studies in a collection by M. Ünverdi (both CC BY 4.0). 43 concretes from Illinois (BOxCrete, MIT licence) and
  62 mixes typed from reports of Washington, Louisiana, Wisconsin and NIST judge it. `archive/twin/mix/NOTICE.md` names
  the authors.
- **The rule.** ln(strength) falls by 2.30 for each pound of water over a pound of what counts as cement. A pound of
  slag counts as 80% of a pound of cement and a pound of Class F ash as 31%. The three numbers belong together. Yeh's
  tests alone give 2.39, 76% and 33%, the other studies alone 1.89, 83% and 22%.
- **Judged on what it had not seen.** Errors are root mean squares in percent. Inside studies that were left out of the
  fit the rule is off by 15.7, ACI's table of strength by water ratio by 24.2, and "no change" by 26.5. For the 43
  concretes from Illinois it is 14.0, 28.3 and 31.2, and for 12 swaps from cement alone to ash in the US reports 14.5,
  34.5 and 39.1.
- **What other sources answer, or nobody.** Between two mixes of cement alone ACI's table was nearer than the rule in
  both sets that have such pairs (17.2 against 17.4 in Wisconsin, 7.1 against 8.6 in Yeh's tests), so it answers
  there. Slag in place of cement alone is refused: the rule lost to "no change" (20.2 against 16.6), and laboratories
  that changed nothing else found from 24.2% less strength to 18.7% more. Refused as well are Class C ash, more than
  31% of ash against cement alone, blends with less than 10% of slag and ash (with 5% the rule lost to ACI's table,
  15.6 against 4.2), amounts beyond the tested ones, and larger changes of the water ratio than any that was judged
  (0.22; 0.57 between two mixes of cement alone).
- **The range.** Half its width in ln(strength) is 0.20 between two blends and 0.26 where one mix is cement alone, but
  never less than 0.63 of the change that is told. These are the smallest numbers for which eight of ten left-out
  changes lie inside, in every kind of change by itself. In the 43 concretes from Illinois 87% lie inside, and 73% of
  the large changes. The range stays that wide for a small change, because nearly equal mixes of one laboratory often
  came out a tenth apart.
- **What it cannot say.** For more or less slag and nothing else the rule was no better than ACI's table (13.5 against
  11.7 in the studies, 12.5 against 14.1 in Illinois). US mixes that were made weaker lost more than was told, by 8 to
  12% in the mean. Most swaps in the US reports changed air, water or pounds too; only two swaps to ash and six to slag
  did not. The strength before 28 days comes from one laboratory at 22 °C.
- **How it stands to §17.11 and §18.16.** They claim no strength of a real plant's concrete, and no contribution of a
  real lot of slag or ash, before paired data of that plant have passed their gate. The command keeps to that: the 80%
  and 31% are means of published laboratory tests and no property of a lot, the strength that it starts from is the
  user's own, and the range beside the answer is what such tests did. It is a card for choosing trial batches, not a
  prediction that a plant could be held to.
- **What was dropped.** The first plan was to tell the strength from the recipe alone, and at every age. The rules for
  accepting that were written down before any strength was looked at, and it failed them: on studies it had not seen it
  was no better than ACI's table, and its growth with age lost to ACI's old curve. So the question became the change
  from a tested mix, at 28 days.
- **Choices made after a look.** Three numbers instead of six, after both were seen on the left-out studies and on the
  concretes from Illinois. ACI's table for cement alone, after its errors were known. The form of the range, after a
  simpler one had to be so wide that 95 of 100 lay inside. So the concretes from Illinois judge the three numbers, which
  were never fitted on them, and not the choice of the form.
- **What fresh reading found.** One reader, twice, with programs of their own. The first time they reproduced every
  number and found that the judges were not what the text said: Yeh's own paper was among the studies with rounded
  amounts, four studies were in the collection twice, ten mixes had Class C ash, seven cements were compared as one,
  and one pound of slag got around the refusal. The second time they found three studies whose water had been worked
  out from the cement alone, which made mixes with much slag look far too dry; a range that did not hold for more or
  less slag alone; limits for cement alone taken from blends; and sentences that said more than the numbers. All of it
  is repaired. The rules for each repair were written down before its effect was computed; the size of some was in the
  reader's report.
- **How it is held.** `tools/twin/test_mix_table.py` checks what counts and what is left out, finds the numbers of a
  made-up world again, judges a study without itself, holds the range to each kind of change and rebuilds the table. The
  command is held to the program's answers (`crates/fconc-cli/tests/mix_change.rs`).

### 44.41 Which coal plants stop, and what ash is left (BD-128)

`twin ash` tells where the ash of 2025 went, and `mix change` what ash does to a mix. A concrete producer who changes
a mix also has to know whether the ash will still be there. ADR-SCM-01 asks for announced dates kept apart from what
happened, and for no national constant. `fconc twin closings` answers for any county of the 48 joined states.

- **What it takes.** Eight editions of EPA's list of generating units (NEEDS), the last of each year from 2018 to
  2025, with the year in which each unit closes or turns to gas. What happened is coal burned, more than 10,000
  million Btu in a year: EPA's eGRID by unit to 2023, EIA's Form 923 by boiler for 2025 and January to September 2026.
  For 2024, which neither covers, a unit counts if EPA's yearly list has it on coal and it burned coal in 2023 or
  2025. Ash sold comes from `twin ash`. A plant's ash is shared out among its units by capacity.
- **What it says.** 117 coal plants sold 10,842.9 thousand short tons in 2025. Units that sold 84% of it still run at
  the end of 2030 if the closings filed by owners come true, and 77% with those only announced. Around Houston it is
  93% or 81%. The only seller within 300 km of Seattle stopped at the end of 2025, and there is none near Los Angeles.
- **Two readings, and why.** The edition of November 2025 leaves out closings that were announced but not filed with
  EIA. By EPA's account it also leaves out all after 2030, though nine units have later years. 70 GW that had a year
  in June 2024 have none now, 25 GW of them due by 2030. The program first took the newest list for complete. A test
  done by hand, on Comanche 3 in Colorado, showed that it is not. Some owners have changed their plans since; no file
  here tells which.
- **How well such lists came true.** The lists of 2018 to 2020 had 25.7 GW due by 2021, and 89% of what was due in a
  year had stopped by its end. For the lists of 2021 to 2024 it is 48.5 GW by 2025, and 60%. Units past their date
  stopped at 12 to 19% a year, units without a plan at 1.6 to 1.7%. Every list told too much coal to be left one year
  ahead, by 0.9 to 4.2% in the mean around the cement plants, and the four that can be judged four years ahead by 8.0
  to 14.8%.
- **No chances.** A rule that stops units with chances counted on the lists of 2018 to 2020 was meant to replace the
  plans if it beat them in two measures, as was written before anything was compared. On the lists of 2021 to 2024 it
  came level on single units (mean squared error 0.0683 against 0.0686) and did worse on the coal capacity left within
  300 km of a cement plant (12.7 against 11.6%, root mean square). Saying that nobody stops missed that by 19.7%. So
  the command tells the plans as they are, with their record.
- **Judged four times.** The first time the measure was EPA's yearly list alone, which holds units for years after
  they closed; it was changed to coal burned. Then names were looked up within each edition, because one unit is
  called by its boiler in one and by its generator in another. Last, a fresh reader found that some editions give only
  a limit ("by 06/2028") for units that they drop, and that the program took it for the year; such a unit now keeps
  the year that the last edition before had. The rule lost each time in one measure at least, and by less at the end.
- **What it knows beyond the plans.** Units that were due by 2025 and still burned coal in 2026 stay in the count,
  since no new year is known (136.3 thousand short tons). Units that burned none are out of it; 91.7 thousand came
  from units that no plan had ended by then. They are called `idle`, because some may be out for repair.
- **What it cannot say.** That a unit goes on selling what it sold in 2025 is assumed and untested: the archive holds
  one year of sales. Nothing tells the class of an ash or its use. 90 plants burned coal and show no sale; those with
  an account made 10,483.0 thousand short tons, and the answer names them near a county without a claim that it can be
  had. Sixteen plants with an account have no coal unit in EPA's list, because it counts units that can burn both as
  gas or drops power made for a works. They count as running on, which misses Lawrence 4 in Kansas (111 MW, 2028).
- **What fresh reading found.** One reader ported the command and compared 6,227 answers; none differed. They found
  the limits above; that plants which had accounted for their ash were told to have given no amount; that units
  stopping early did not count as on time; that lists were compared at unequal years ahead; and that the plans' lead
  over the chances was told as larger than it is. All of it is repaired.
- **How it is held.** `tools/twin/test_closings_table.py` checks which year counts, which name goes with which, what
  counts as stopped, and the judging on a made-up world of four units. It rebuilds the table and answers questions by
  hand. The command is held to the program's answers (`crates/fconc-cli/tests/twin_closings.rs`).

### 44.42 How long cold concrete needs for a strength (BD-129)

`twin pour` tells how hot a thick pour gets, and `mix change` how strong a mix is at 28 days. Between them lies the
question of every cold morning: when is the strength there? `fconc mix wait` answers it for planning, from the
strengths of the same mix at 73 °F and the concrete's own temperature.

- **What it is not.** §18.5 lets a clock give a strength only through a mix's own calibration. This command makes no
  such claim and issues no `MaturityCalibration`. It tells a planner when to test, with the record of the rule on other
  people's mixes beside the answer. Leave to take down forms stays with `fconc maturity`, which is not built yet.
- **Five documents.** Wade's thesis (13 concretes), NISTIR 4819 and NBSIR 81-2244 (mortars), NRMCA's report of 2008 on
  fly ash (mortars), and Nixon's thesis (a girder and four bridge decks). `archive/twin/ripe/tests.csv` holds 806 mean
  strengths typed from them, with the mean temperature up to each test. Wade does not print his temperatures. For his
  first four ages they were worked back from the strengths that he told; after that the middle of his tanks' daily
  cycle is assumed, for a third of his tests.
- **The rule.** Nurse and Saul's with a datum of 32 °F: a day at F °F counts as (F - 32)/41 days at 73 °F. The strength
  is read from the laboratory's own tests, straight against the logarithm of age. Nothing is fitted. Six rules were
  compared on the four laboratory sets, and a fitted one was no better than the published ones between a quarter and
  three quarters of the strength at 28 days.
- **Why this one.** Not because it is nearer. On 113 cold tests it is off by 14.8% (root mean square), the same rule
  with a datum of 14 °F by 16.1, Arrhenius's with 41.5 kJ/mol by 14.0, and the plain age by 25.3. It was taken because
  the strength was more than 18% below what it told in 2 of these tests, against 23, 7 and 42.
- **How it was judged.** A test had to come within 20% (root mean square), and no more than one in ten might lie below
  the low end. That was written down before the later tests were compared with any rule. Its 58 tests are off by 10.0%,
  and one lies below. They held the range and say little about the choice: the plain age is off by only 8.0% there,
  because most of these tests were near 73 °F. Nine were cold, nearly all from one bridge deck. There the rule told 13%
  too little and was the farthest off of the four. So it makes people wait too long rather than too short, and the
  command tells `other_rules` as well.
- **Where it is silent.** Below 40% of the strength at 28 days it is off by 19.5%, and below a quarter by 42.3%. Such
  an age is told as `at_most`. Concrete at 80 °F or more can end weaker than the laboratory's: of 46 warm tests for
  which more than 90% of the strength at 28 days would have been told, 19 had less than that. So the command stops at
  90% there. It never reads beyond the laboratory's last test, and refuses concrete colder than 41 or hotter than
  106 °F.
- **The mix matters.** In the cold it told 28% too little for a plain concrete with much water, and 16% too much for a
  mortar with 35% of one fly ash. In the warm bridge deck two cores had a quarter less strength than told. Only seven
  tests set one truck's concrete against another truck's strengths in the laboratory, so the range knows little of a
  load with too much water.
- **Choices made after a look.** The strengths of the moved mortars had been printed by a program before the rule was
  fixed, though compared with nothing. After the first judging three of them that the scan had broken up, one
  forgotten laboratory test and, after a fresh reading, three repeated batches and the pullouts of the bridge decks were
  added. The limit of 90% for warm concrete was set on all tests, after the reader had found the fault.
- **What fresh reading found.** One reader with programs of their own. A first laboratory test after 28 days made the
  program stop with an error. The strength of the last test itself was told as never reached at most temperatures. Hot
  concrete was told late strengths that it never had. Wade's temperatures were described as better known than they are,
  one cube was misprinted and one page called unreadable was not. The texts did not say that the plain age does better
  on the later tests, that the rule depends on the mix, and that the coldest place counts. All of it is repaired.
- **How it is held.** `tools/twin/test_ripe_table.py` looks strengths up by hand, works the rules out by hand, holds
  the numbers above to the table and rebuilds it. The command is held to the program's answers
  (`crates/fconc-cli/tests/mix_wait.rs`).

### 44.43 How many trucks are worth having (BD-130)

§19.7 asks for a fleet size worked out offline, with the value of the last truck. That decision belongs to a business
that owns trucks, so to M2 (BD-037, `fconc fleet size`). This is the toy's answer: `fconc gym fleet` says how many
trucks the business of the gym would own in one of 55 areas, how many drivers it would call in each month, and what a
smaller or a larger fleet would lose.

- **Three things go in.** *Days:* 200 seeds with US-sized orders and late sites, dispatched by `punctual` and by
  `nearest`, at 13 levels of demand with 9 fleets each, and by `rolling` at two of them. Every fleet meets the same
  days. A level is named by what its days pour, 11.24 to 238.06% of the usual, because the number of orders is cut to
  a whole one. *Seasons:* cement a working day by month over its year's average, by area, from USGS's reports for 2014
  to 2025. *Costs:* NRMCA's survey of 174 producers for 2023 gives $6.97 a yard fixed and $25.10 variable for
  delivery, 5,380 yards a truck and 3.1 yards a driver hour. Multiplied here, that makes $37,498.60 a year for a truck
  and $77.81 for a paid hour.
- **The rule.** So many trucks are owned all year. In each month the number of drivers comes that earns most, up to
  one for each truck, and each is paid for eight hours at least. The best fleet is the one with which the year earns
  most. Between levels and fleets that were played it goes in a straight line. That and the luck of the days are too
  coarse to tell what one truck is worth. So the best number is no sharper than `nearly_as_good`, and what other
  fleets lose is told in steps of four trucks and in whole ten thousands of dollars.
- **What it says.** 956 cubic yards on an average working day take 48 trucks in Minnesota, where 14 to 48 drivers
  come, and 35 in southern Texas. If every month were alike, 35 would do. The areas lie between 4,579 (North Dakota)
  and 7,138 cubic yards a truck and year (Florida). A business can pour 107 to 2,276 cubic yards on a day of any
  month; beyond that nothing was played.
- **What a dispatcher is worth in trucks.** With `nearest` it is 56 trucks in Minnesota and 44 in southern Texas.
  Without seasons it is 35 for `punctual`, 35 for `rolling`, which plans too but less well, and 44 for `nearest`,
  which does not plan. With 35 trucks `nearest` earns $18,321 a day less than `punctual`, and 84% of that is waiting
  crews and cold joints. Each with its own best fleet, they pour the same: 955.7, 954.9 and 954.9 cubic yards. So more
  trucks buy back what worse planning costs.
- **Two assumed prices decide it.** A waiting crew costs $600 an hour and a cold joint $2,500, both assumed, and who
  bears them in truth is not settled. With almost any fleet nearly the same concrete is poured, so trucks beyond the
  fewest earn their cost only by sparing the customer waiting crews and cold joints. With both prices at nothing the
  best fleet is smaller than any that was played, and the command refuses. Other prices are put on the same days:
  `punctual` goes on planning with $600.
- **Held against measurements.** The first rule was that the day's best fleet gives 2.3 to 3.9 loads a truck and day,
  and the second that the nation's yards a truck and year lie within a quarter of the 5,380 measured in 2023. On days
  that are all alike a driver takes 3.3 loads (measured 3.1) and 3.1 yards a paid hour (3.1), and is out 65% of the
  paid time (69). That is one test and not three, and a wide one: the size of a load and the times of its phases came
  into the engine from the same US sources, and fleets from about 30 to 50 trucks would pass. For the nation, all
  yards over all trucks, it is 6,470, 20% above 2023, and 5,077 with `nearest`; the mean of the areas by their cement
  is 6,531. The four years before had 5,489 to 5,808. For 2024 and 2025 a software vendor quotes 4,937 and 4,403 from
  NRMCA's fleet benchmarking, which was not seen itself
  (`https://www.materialmotion.ai/resources/the-other-half-of-the-record`).
- **What moves the nation's number.** With trucks at half or twice the cost 6,247 or 6,729, with half the paid hour
  6,056. If crews waited for nothing 6,900, and if joints cost nothing 6,914: both beyond the limit, so the agreement
  rests on these prices. At twice their price 6,003 and 6,178. A quarter of the days each gives 6,702, 6,532, 6,362
  and 6,320, and without seasons 32, 35, 35 and 33 trucks, a standard error of 0.8 for all of them. For four trucks
  fewer it is $40,000 a year in Minnesota and $91,000 in southern Texas, for four more $18,000 and $6,000. A fleet
  that meets every single month of the twelve years in 54 areas carries 6,341 where one that meets their mean season
  carries 6,470. With the seasons of 2004 to 2013 no area moves by more than 8%.
- **What it leaves out.** Trucks in repair, drivers who are ill and weeks that are busier than their month would all
  call for more trucks. Rain and Saturdays are left out. A survey's average cost is not what one more truck costs, and
  the paid hour holds fuel and repairs, which a truck that stands does not use. NRMCA gives its results by state only
  to those who took part, so no single area could be checked.
- **What was changed on the way.** In a first trial with other seeds the best fleet of the quietest days was the
  smallest that had been tried, so the fleets that are played follow the best ones of that trial. The second rule was
  first meant for areas like the average one and then written for the nation, before the year was worked out. Sixty
  days were planned; they became 200 when the Rust engine took over, after tables of a few days had been seen. The
  first rule also asked for `nearest` beside `punctual`. That was forgotten until a fresh reader played it and found
  over a fifth more trucks. Then it was written down what would show that planning is the reason: `rolling` must need
  about as many trucks as `punctual`. The reader's 24 days had shown that already; the 200 days confirm it.
- **How it is held.** The Rust engine plays the days, and `tools/twin/fleet_days.py` plays any of them again with the
  Python engine. `tools/twin/test_fleet_table.py` finds the best fleet of made-up worlds whose answer is known,
  rebuilds the table, works out each check again under other names, and requires that no best fleet lies at the end of
  what was played. The command is held to the program's answers (`crates/fconc-cli/tests/fleet.rs`).

### 44.44 Which federal rules bind a plant, and since when (BD-131)

§23 asks for a registry of the rules and a command that tells what binds a site on one day as known on another.
`fconc-core::status` had the logic since M0 and no command reached it. `fconc reg binding` now does. It takes the
site, both days and, where it matters, what the kiln is; it gives each rule's state, what is ahead, the open proposals
and the day on which the greenhouse gas report is due, each with the words of its document.

- **What the registry holds.** `registries/regulatory_status.toml` has 28 rules in 119 facts from 44 documents: the
  limits of 40 CFR 63 subpart LLL and 40 CFR 60 subpart F on what kilns give off, the greenhouse gas report, silica
  under MSHA for cement plants and under OSHA for ready-mixed concrete, the short-haul rule for drivers, and scrap
  tires as fuel. 17 proposals stand beside them. It begins on July 1, 1997. A fact has the day on which it could be
  known, and a later fact on the same thing replaces the earlier one only from then on.
- **Written first, checked afterwards.** The wordings and days came from the Federal Register alone. Then they were
  compared with 180 sections of the Code as printed year by year from 1997 to 2025. At first 639 of 656 wordings and
  293 of 356 days agreed. Documents explain all but five of the misses, and those five were faults of the search: EPA
  had printed one starting day wrong in 1999 and corrected it in 2002; new kilns got another starting day in 2013; and
  from February 2013 to July 2015 the Code sent old kilns to a table that EPA had not printed. After the repairs no
  wording differs. Nine days are not in the Code of 2016 to 2018, because they had passed.
- **Dates are the smaller part.** Two fresh readers then held the answers against the documents and found six faults,
  then eight more, most of them in which kilns a rule means. Both limits on dust were told as binding where the one
  had freed the kiln from the other; kilns that burn waste lost their limits on every day and not only from the day
  their own rule took them; modified kilns were missing; a report due on a weekend can wait until Monday; early
  answers quoted later documents. The second reader found a limit that vanished when nobody said which waste the kiln
  burns, and that old kilns burning waste came under their own rule by a plan of their state, or by EPA's, which took
  effect only in January 2025. All are repaired, and each has a test.
- **What the documents say that §23.1 did not.** MSHA itself states the Eighth Circuit's stay of April 11, 2025 (91 FR
  17143) and that it does not enforce the rule. It proposed changes to it on November 12, 2026. The report for 2025
  was first due on March 31, 2026, then on October 30, 2026, and now on March 10, 2027.
- **What it leaves out.** Permits and state rules, opacity, coolers and mills, what a kiln does while it starts, all
  duties to monitor, and the limits for kilns that burn waste. A kiln rebuilt between June 4, 2010 and August 7, 2013
  that burns waste is taken for a new one, though EPA counts it as old. That the data for 2024 are unpublished (§3.6)
  is not told. The registry does not refresh itself: `checked` is the last day on which the documents were looked
  through, and a question about what was known later is refused.
- **What stays with BD-035.** `reg propose`, and classes of obligations. (`reg jurisdiction` and `reg status` with
  the twelve cases are built, see §23.9; paths and what is pending are parts of the answer of `reg status`.)
- **How it is held.** `tools/twin/rules_table.py` works the answers out from the dates alone, asking about every day
  that the registry names, and the command goes through the conditions and paths of `status`.
  `tools/twin/test_rules_table.py` looks up every quote in its document where that is on the machine, repeats the
  comparison with the Code, and asks what is known from the documents. The command is held to the program's answers
  (`crates/fconc-cli/tests/reg_binding.rs`).

### 44.45 What a fuel's ash does to the clinker (BD-132)

§13 names the fuels' ash as an input of the raw mix, and `twin energy` (§44.36) prices a change of fuel, but nothing
said what such a change does to the clinker. `fconc kiln ash` does: for up to 100 choices of fuels it gives the ash in
a tonne of clinker, the clinker's lime saturation, ratios and phases, and the lime saturation that the feed needs for
a wanted clinker.

- **The rule.** A fuel leaves its ash times its share of the kiln's heat, divided by its heating value. The feed's
  five oxides, scaled, fill what the ash leaves of 97.7% of the clinker, the mean of the burns below. That adds up
  what goes in; nothing is fitted.
- **The burns.** Thirteen of about three days each at one kiln in Alabama from 2006 to 2009, typed from two theses of
  Auburn University: feed, fuels and clinker as the plant measured them, and for five burns also as a second
  laboratory did. A program looked all 492 numbers up on their pages, and so did a fresh reader with another. The
  coal's share is not printed; it is what the other fuels leave. `note` tells of two misprints that are mended (the
  coke of one burn is a copy of its coal, and one table of plastics has its labels mixed up) and of two numbers in
  doubt (one burn's tires, because the scale may have failed, and one coke's heating value).
- **The coals.** Heat and ash come from the 6,689 deliveries of coal and petroleum coke that power plants reported to
  EIA for 2025, by the middle plant. The ash's oxides come from USGS's 7,430 samples (COALQUAL), but only from
  counties that sold the coal, weighted by the tons that they sold, and from beds with about as much ash. Eleven pairs
  of state and rank had three plants or more and what counts like five samples. The first table took all samples of a
  state. Then the ash of Wyoming's coal had 11.0% lime, a mean of three coal fields; from the counties that sell it
  has 23.8%. And a single power plant that burns waste coal had made Virginia's coal 26.8% ash instead of 8.8%.
- **What the burns show.** The feed's lime saturation lies 6.3 points above the clinker's on average (root mean square
  6.9). The theses do not print the heat for a tonne. At 2.9 GJ, from the rates of the burn on coal alone, the rule is
  2.0 points too high (3.3). At 4.4 GJ, usual for U.S. dry kilns in 2007, it is 0.1 too low (2.6). By the second
  laboratory's five burns the feed lies 4.7 above, and the rule 0.8 above or 1.1 below. So the ash is of the right
  size to explain most of the fall. How much is left for something else depends on a heat that is not known.
- **What they do not show.** The rule does not tell one burn from the next. Without its average it is off by 2.5
  points, and the feed alone by 2.9. But the kiln kept its clinker so nearly alike that naming the mean every time is
  off by 1.0. The two laboratories differ by 1.9 on the same clinkers, counted the same way. The difference between
  two fuels therefore rests on adding up and not on these burns. The command says so in `limitation`.
- **What may explain the rest.** The dust that left the kiln had a lime saturation of 112 to 127 in the eight burns
  that were looked up (tables 4.44 and 4.17 of the theses), and the feeds of all thirteen had 95 to 105. The plant
  returns its dust to the silo, and the feed was sampled behind it, so a feed sampled there is richer in lime than
  what stays in the kiln. How much dust that is was not printed, so this stays a guess.
- **The country.** If the kilns' coal had the ash of the bituminous coal that power plants bought in 2025 (10.6%),
  coal and coke left 12.2 kg in a tonne of U.S. clinker in 2003 and 5.9 kg in 2023, because kilns burn less coal. That
  takes the coke of power plants, with 0.4% ash. With the 11.1% of the coke that the Alabama kiln burned it is 14.7
  and 8.0.
- **Alkalis.** Both theses print potassium and sodium of feed, fuels' ash and clinker. Added up in the same way, the
  clinkers held 99% of the potassium told at 2.9 GJ and 96% at 4.4, with an error of 0.025 and 0.040 percentage points
  (root mean square) against 0.053 for naming the mean every time. So here the rule does tell the burns apart: litter,
  wood and grass bring potassium, and it stays. With sodium it does not (0.057 against 0.043 for Na2O + 0.658 K2O):
  there is little of it, and one of its values looks like a misprint. How much a kiln with a bypass keeps, these burns
  cannot say.
- **What it leaves out.** Dust, sulfur, and what the ash does to the burning itself. A coal in the bed is not the
  washed coal that is sold. The raw mix with its fuel is §44.46. What stays with BD-038 are the forty fixtures of
  GATE-RAW-01 and `fconc fuel show`.
- **How it is held.** `tools/twin/test_clinker_table.py` works one ash out by hand, repeats the rule with fractions on
  300 random questions, works Utah's coal out in another way, extracts the coals again from USGS's archive where it is
  on the machine, and fails if the rule began to look better from burn to burn than the text says. The command is held
  to the program's answers (`crates/fconc-cli/tests/kiln_ash.rs`). A fresh reader worked the answers out from the
  contract alone, and seventeen findings of theirs are repaired.

### 44.46 The raw mix for a wanted clinker (BD-133)

`rawmix solve` (BD-020) keeps the raw feed inside windows and knows no fuel. §13.4 asks for more: limits on magnesia,
alkalis, chloride and sulfur, and the fuel's ash. `fconc rawmix clinker` has them. For each choice of fuels it finds
the cheapest recipe whose clinker is the one wanted, and one recipe has to do for every set of assays.

- **Why it is still a straight line.** By the rule of §44.45 the ash fills a known part of a tonne of clinker and the
  feed's five oxides the rest. So a dry tonne of a lot makes a known amount of clinker and carries its share of the
  ash, and each lot has a fixed analysis as clinker. Windows on ratios and limits on oxides are then linear in the
  tonnes drawn, and the exact solver of BD-020 gives a recipe with its proof. Analyses are rounded to 0.001% before
  the search, which moved the cost by less than half a cent a tonne in 17 questions.
- **What it tells beside the recipe.** What each limit costs, found by loosening it one step and solving again; the
  solver's own multipliers had been off a hundredfold for a limit close to where no mix is left. What a recipe for
  each set of assays alone would cost. And where there is no mix, the limits that clash, with the first value at which
  each alone lets one through.
- **The example.** Five materials of the kiln in Alabama, as the plant analyzed them in three of the burns (Swart
  2007, tables 4.1 and 4.3). The thesis keeps their names secret. Two sodium values that it does not report are means
  of the other months, and the file says so. Stocks and prices are made up, so the dollars show the method and no
  market. With Kentucky coal one recipe for all three months costs $9.81 a tonne of clinker, and $8.35, $8.64 and
  $8.85 for each month alone; with gas, which brings no clay and iron, $11.02. In windows half as wide around the same
  middle no recipe does for all three.
- **What it leaves out.** Whether the feed grinds and burns, sulfur and chloride that circle in the kiln or come with
  the fuel, dust and bypass, and what the lots will be tomorrow. No recipe of a plant was at hand to compare with.
- **What stays with BD-038.** Ranges instead of assays (`rawmix solve` has them, without fuel), a least amount of a
  lot, lots by the bench and their custody, the forty fixtures of the gate, and the plan of a kiln's campaign.
- **How it is held.** `tools/twin/clinker_mix.py` works on fractions with another solver.
  `tools/twin/test_clinker_mix.py` works a mix of two stones out by hand, puts every recipe through the burning rule
  once more, looks for cheaper neighbors, and checks that a limit does not give way a step earlier. The command is
  held to the same answers (`crates/fconc-cli/tests/rawmix_clinker.rs`).

### 44.47 What a whole kiln line burns (BD-134)

§14 has the kiln's parts on paper, and until now the program knew only two sums of them: the reactions of a clinker
and the ash of its fuel. `fconc kiln line` works a whole line out, and tells what a change to it saves. It is a steady
line of means, not the kiln with its states and operators that §14.5 plans.

- **How.** A preheater of two to eight stages, a calciner, a rotary kiln and a grate cooler. Every substance carries
  its heat of formation and what it holds at a temperature, so no heat of reaction is put in by hand. Gas and meal
  leave a stage at one temperature, a cyclone catches a given part, and the rest flies up. The two burners get the
  fuel that brings their part to its given temperature. In the cooler the air blows up through a bed that moves along;
  in each of ten layers it comes the same part of the way to the clinker's temperature. That part is the only number
  that the program finds from a measurement, the clinker's temperature behind the cooler.
- **Sources.** Heat contents from USGS Bulletin 2131, each printed row checked against its own entropy and heat
  capacities; tricalcium aluminate and ferrite from Hanein, Glasser and Bannerman (2020). The clinker's liquid holds
  145 kJ/kg more than the solid phases, so that clinker at 1450 °C holds what the formula of plants gives, 0.186 +
  0.000054 T kcal/kg °C.
- **Four lines.** CEMCAP's reference plant as two programs worked it out, a plant in Brazil audited in 2017 and one in
  Ethiopia audited around 2012. The program tells 3.161 against 3.197 GJ/t, 3.173 against 3.135, 3.184 against 3.183
  and 3.518 against 3.417. For the Brazilian plant two settings, oxygen and false air, were set by the measured masses
  of air and gas; its control room had counted 3.043. The audit of the Ethiopian plant had counted the walls of kiln,
  tower and ducts twice, and they were worked out again from its temperatures.
- **What a stage does.** The European reference document of 2010 (page 98) says about 60 MJ/t less for a sixth stage,
  90 more for four and above 250 more for three. The program, which has seen none of it, tells 56, 87 and 241.
- **Where it is wrong.** The parts miss by more than the sum. The exhaust of the measured plants held 133 and 155 MJ/t
  more than told, and the cooler's waste air 90 less and 134 more. The hot air comes out 100 to 250 °C colder than
  three sources have it, and the kiln gets 23 to 28% of the fuel where they have 38 to 40%. CEMCAP's two coolers and
  kilns close only with clinker that holds some 1,850 kJ/kg, which solid clinker would reach near 1750 °C. The answer
  says all this.
- **KAT-KILN-02 stays open.** The two balances are within 1.2%, but §14.9 never declared its band, and a band drawn
  now would be drawn around the result. For OPEN-KILN-4: the report's 104.47 MW over 33.51 kg/s of clinker are 3.118
  and not the 3.135 that it prints, and its table 3.4 has the tertiary air at the calciner, 1049.8 °C, where table 3.3
  has it at the cooler, 1137 °C.
- **How it stands to §14.10 and §14.11.** §14.11 claims no real saving at a kiln before a switchback test has shown
  one, and none is claimed here: a saving is the difference between two cases of the program. OPEN-KILN-7 asks for
  heats of reaction from one single set, and until then counts calcite alone. The line cannot be closed that way, so
  it takes all heats of formation from USGS's bulletin but those of aluminate and ferrite, which come from a second
  source. So the question stays open, `kiln clinker` and `kiln calcine` keep the calcite term, and the owner may hold
  the line to that default too.
- **What it leaves out.** Alkalis, chlorine, the sulfur of the meal and a bypass; the power of the fans; how a leak, a
  cyclone or a loss answers to a change. The campaign of a kiln, its lining and its stops stay with BD-038
  (`workers/fsim` has the lining, `twin stops` the stops).
- **How it is held.** `tools/twin/kiln_line.py` works in the same whole numbers, and
  `crates/fconc-cli/tests/kiln_line.rs` holds the command to its answers. `tools/twin/test_kiln_line.py` checks
  reactions against handbook heats, works a tower of two stages out by hand, and closes heat, mass and carbon on lines
  drawn at random. That last test found that half-calcined dust had flown out of the top without its carbon dioxide
  being counted: nothing with five stages, but some 75 MJ/t with two.

### 44.48 How deep the sea's salt gets into concrete (BD-135)

§18 plans durability for the material cards of M2, and until now the program had nothing on it. Owners of piers and
bridges ask one question first: does this mix keep the salt out, and longer than that one? `fconc mix salt` answers it
from concretes that stood in the sea, with a range.

- **The rule.** Chloride at a depth x after t years is Cs · erfc(x / 2√(D t)), with Cs 3.52% of the weight of cement,
  silica fume, ash and slag. ln D is 1.23 + 8.79 (w − 0.40) − 0.73 s − 1.10 a − 1.58 g − 0.32 ln t, in 10⁻¹² m²/s; w
  is water over all four, and s, a and g are the parts of 7% silica fume, 30% ash and 70% slag, at most 1. This D is
  the apparent one from the first day to the age t. Each depth is worked out with the D of its own age, and none is
  carried on.
- **The concretes.** 19 mixes in the sea at Träslövsläge, Sweden, for up to 20 years (SBUF 12684, 2014); 8 in the
  splash at Zhanjiang for up to 10 (Materials 15, 8517, 2022); 13 in twelve bridges of Florida, 2 to 14 years old
  (FDOT BA502, 2001). Sweden's slabs were thin and wet on both faces, and are worked out as such.
- **How it was judged.** Each coast by a rule fitted on the others. At a level of 0.4% the depth is off by 16.0% in
  Sweden and 31.4% in Florida; one number for all mixes is off by 33.1 and 41.2%. The better of two mixes was named in
  75 of 77 and 40 of 51 pairs. In Florida 52 cores lay inside the range and 17 outside; 16 cannot tell. Life-365's
  coefficient names 76 and 40 of the pairs, and is off by 14.7% in Sweden and 68.0% in Florida. So the rule's worth
  lies in the depth in warm water and in the range of the ratio, which held for 8.5, 7.5 and 7.2 of ten pairs, against
  4.7, 5.4 and 5.4 with one number. It does not lie in the ranking, nor in the range of a depth, which one number
  fills as well (55 inside, 14 outside). Sweden's 16.0% needs a grain of salt: 10 of the 17 slabs held the level right
  to their middle and cannot show that too much is told. In the 7 others the rule is off by 23.7%, one number by 14.9%
  and Life-365 by 22.9%. At a level of 1% the rule is off by 35.7% there, on the shallow side. Zhanjiang's paper
  prints no profiles; its coefficients are off by 43%, against 90% for one number.
- **Which look decided what.** The form was chosen by the coasts left out. In Zhanjiang the mixes with ash and slag
  did slow down faster than cement (powers of 0.37 to 0.53 against 0.32 and 0.33), and so they would in a fit to all
  three coasts. But told from the other two, a clock of their own does worse there (ln D off by 0.56 and 0.80 against
  0.43) and hardly better elsewhere, so all mixes share one. So was the pull towards zero in the fit. Without it the
  water ratio's number would be 9.7, and with Sweden left out 15.6, which misses Sweden's depths by 28.3% instead of
  16.0. The widths of the ranges are round numbers, and the one of a depth was kept after a look at how many cores it
  held. So the errors above are of coasts that the numbers have not seen, but not of a form that they have not seen
  (`checks.choices`). Sweden's nine panels in the splash were used for nothing: there the rule without Sweden is off
  by 24.5%, and all five pairs come out right.
- **What a fresh reader found.** The first edition had left out the deepest sample of every core from Florida and then
  said that nobody had measured there. It had dropped ten rows with an empty cell, taken the piles and the footing of
  one bridge for one concrete, counted cores that could not tell as hits, kept four Swedish slabs that had been made
  with cracks, and answered for slag far outside of its water ratios. Florida was then off by 31.4% instead of 39.9.
  Of that the repaired data gave 3 points, and the rest a new reading of the profiles: the greatest depth with the
  level and not the first, and an interval where two samples are far apart. A second reading found three more cores
  with salt behind cracks, and that Sweden's number and the ranges had been praised too much.
- **What was tried and dropped.** One rule for road decks too. Virginia's older decks, with more water, took up less
  salt than its newer ones, and 16 decks of one specification lay 15 times apart in D. In Kansas (Lindquist, Darwin
  and Browning, ACI Materials Journal, 2006) only 4 of 514 samples from 3 inches deep in sound decks of up to 12 years
  held more than 0.6 kg/m³ of chloride; at cracks more than half did by the end of the second year. There the cracks
  decide, and not the mix. So decks are refused, and so is concrete in the sea's air, of which one region alone was at
  hand.
- **Two sources stayed outside.** The archives of two universities, in Cape Town and Lund, allow private study only.
  They were read as a check while the rule was made; no number of theirs is in the files or in this section.
- **How it stands to §18.** This is no material card and claims nothing for one. §18.7's screen with its aging
  coefficient, exposure classes and fixture stays to be built with M2, and so do its refusals. In the spirit of §18.7
  the answer is a range or a refusal, never a grade; the asker names exposure and level (ADR-MAT-07); an apparent D is
  told as such and never used for another age (ADR-MAT-16); and no service life is told for anything (§18.16).
- **Cracks.** 0.4% was found deeper than 2 inches in 17 of 41 cores on cracks in Florida, and in 1 of 68 beside them.
- **What it leaves out.** Those cracks, corners, joints, coatings, chloride that the concrete had from the start,
  carbonation, the steel and its rust. Covers of more than 2 inches, though many in the sea have 3: in sound concrete
  hardly any core had the level so deep, so nothing shows whether the rule holds there.
- **How it is held.** `tools/twin/test_salt_table.py` checks the slab against finite differences, plants a rule and
  finds it again, multiplies Florida's own coefficients by ten and sees that nothing told about Florida changes, and
  compares the whole numbers with floating point. `crates/fconc-cli/tests/mix_salt.rs` holds the command to the
  program's answers.

### 44.49 Who owned each cement plant, and when (BD-136)

§9.3 asks for controllers as dated spells from MSHA's `ControllerOperatorHistory`, and until now the twin knew
only today's names. 48 of today's 96 plants stand under another controller than at the end of 2014, so a number about a
company's plants means little without its day. `fconc twin owners` answers who had which plants on a day, who had a
plant when, and what one company had.

- **The lines.** MSHA's file of 26 December 2026 (`MSHA-08`) has 170,770 rows for all US mines. The table keeps those
  of 131 numbers: what `twin plants` shows as a cement plant, others that MSHA files under cement, and three that it
  files under limestone and that USGS names as cement plants. 17 more under cement are none (quarries, an asphalt
  plant, one that was never built), and each stands with its reason.
- **When a number stands for a plant.** MSHA's numbers belong to sites. Where a mill came years after its quarry, the
  plant begins with the mill's first hours (Ste. Genevieve in July 2009), and where a mine's number took over a mill's
  it changes to that one (Hannibal, Sugar Creek).
- **Held against USGS.** Every sentence about a change of owner in the Survey's yearbooks and summaries from 1994 to
  2026 was read, and one rule applied to all. In the list stands each sale of a plant, of a company with plants, or of
  a partner's share in a plant, with the Survey's words, the page, and the days between which it was completed. Where
  the Survey tells only of an agreement, the last day comes from the first passage that has the sale as done.
- **What is not in the list, and why.** The controller stays the same: parents that bought the rest of their own
  subsidiary (RC Cement 1995, Alamo 1999, Lafarge North America 2006, St. Lawrence 2007), moves within a company (CBR
  and Lehigh 1998, St. Lawrence 2008), Cemex's sale of its last direct interest in GCC (2017), and the joint venture
  of Votorantim's company with a Canadian one (2021). The plant had closed by the Survey's own words: Port Manatee
  (2014) and Thomaston (2025). The purchase was given up: Keystone (agreed 2019) and Tehachapi (agreed 2022, abandoned
  in May 2023; the later sale is in the list). And MSHA's list of cement plants has no number for Badger in Milwaukee
  (2003).
- **What came out.** 75 sales. In 60 with a last day control passed, which makes 146 changes of owner at 83 plants.
  MSHA's day lies in the Survey's time for 83, within 31 days of it for 101, within a year for 131, one to two years
  off for 7, and never comes for 8. Where the Survey dates the sale to a month or less it is 59, 76, 92, 1 and 2 of
  95. By sales, each judged by its worst plant, it is 31, 44, 51, 3 and 6 of 60. In 12 sales a partner's share changed
  hands, 13 changes at 8 plants, and there it is 1, 1, 3, 1 and 9. Three sales were only announced and are in none of
  these numbers.
- **What the check cannot tell.** Where a whole company was sold, the Survey often names it and not its plants, and the
  plants are then MSHA's own. And some windows are a year wide: a sale told for "2001" is met more easily.
- **The other way round.** 36 changes since 1994 are in MSHA's file and in no sale (`checks.untold`). Some are later
  steps of a sale, one is Port Manatee, some the Survey did not tell of, and nobody has checked which.
- **As many plants.** At the end of 15 years between 1994 and 2025 the plants of the table are at most 4 from the
  Survey's count, 117 to 120 at the first and 95 to 97 at the last. Victorville counts twice since 2007, with one number
  for its kiln and one for its mills. For four companies whose plants the Survey counted it is the same number (Lone Star
  5, Southdown 12, Lafarge 15, Rinker 2). Companies are 42 to 48, 42 to 42 and 40 to 39 in the three years in which the
  Survey counted them.
- **What a fresh reader found.** The first edition did not count Southdown, because the Survey tells of it as an
  announcement, and had nothing of Scancem and of most partners' shares: mostly sales that MSHA has late or not at
  all. It came to "100 of 136 within a month" where the full list has 101 of 146, and 1 of 13 for shares. It also took
  366 days for a year, on which five plants hung, dated the sale of Medley to the start of a lease, counted two owners
  in one name as a company of its own, closed Royal Cement five years too soon, held the Houston plant to have ground
  no cement, and compared a count without Puerto Rico with one that had it. A second reading found that shares and
  whole sales had been told apart unevenly, and that Houston stood for 24 days without an owner.
- **Names are overwritten.** §9.3 wants them kept. MSHA keeps the spells of a company but writes its new name over
  the old one: Eagle Materials has plants in 1994, ten years before it was split off from Centex. So a name of the
  table is the last one, not the one of its day. The dated aliases that BD-007 still needs have to come from elsewhere;
  the Survey's texts are the best place found so far.
- **How it stands to §9 and §34.** This is a table of public facts and mints no typed id (ADR-ID-01), links no
  external id (ADR-ID-02) and gives no confidence. BD-007 and BD-033 keep their work; the spells here are what they can
  start from. Nothing here is evidence about competition.
- **Persons.** Some plants were a person's. MSHA's file names them, and this project does not: the names stand neither
  in the table nor in the kept lines, and so the original stays out of the repository.
- **How it is held.** `tools/twin/test_owners_table.py` reads MSHA's lines by a second way and finds the same controllers
  for every plant on 196 days, moves all days by 400 and sees the count of good ones fall, and takes the lines out of the
  original again where that is at hand. `crates/fconc-cli/tests/twin_owners.rs` holds the command to the program's
  answers.

### 44.50 When concrete sets on a cold or hot day (BD-137)

`mix wait` is silent about the first hours, because no strength could be told there. They matter most to the crew: a
slab is finished between initial and final set, and a cold evening makes a long night. `fconc mix setting` tells both
sets from the ones that a laboratory found for the same mix.

- **The rule.** Arrhenius's law with one number, 30 kJ/mol, for all mixes and both sets: the whole number with the
  least error if every document counts once. An hour at 50 °F counts as 0.58 hours at 73 °F. The hours are added up,
  so the concrete may cool or warm on the way.
- **Eight documents.** NRMCA's report of 2008 (six mortars, 43 to 121 °F), the theses of Weakley (seven concretes) and
  Keith (20), Carino's mortars of 1981, two Texas reports, and one mix each from Eren and from Dodson, whose figures
  two theses reprint. They hold 55 mixes and 228 times besides the ones that these are told from. Thirteen of the
  mixes stood in water baths that followed a pavement's temperature in winter, spring and summer, hour by hour; the
  curves and the times were read from the drawings in the file, and so were Keith's. Where a report prints an
  equivalent age and no temperature, the temperature was worked back. For 17 of Keith's concretes it is the mean of
  the three whose temperatures the thesis shows. With these three alone the number is 30 too, and without the thesis
  29.
- **How it was judged.** Each document by the number and the range that the other seven give (29 to 31 kJ/mol): off by
  17.4% (root mean square, every document once), and 214 of 228 times lie in that range. The laboratory's times as
  they stand are off by 57.7%, and the number that is usual for strength, 41.5 kJ/mol, by 27.3%.
- **The trade's rule.** NRMCA's sheet for cold weather says that a drop of 20 °F doubles the setting time. In the cold
  it is off by 36.5% for the initial and 39.5% for the final set, this rule by 19.7% and 23.4%.
- **Mixes differ, and that is the limit of this rule.** Keith made ten mixes with two cements. With the one of 0.5%
  alkalis the rule is off by 10.6% in the cold. With the one of 1.0% all twenty cold times were longer than told, on
  average 1.4 times, and the trade's rule was right (off by 11.6%). For nine of these ten mixes the temperature is
  assumed; the tenth, whose temperature is shown, took 1.2 times as long. They also had more water reducer, so neither
  the cement nor its alkalis are shown to be the reason. The README sends a producer to test the mix once at the
  temperature that is expected.
- **What did not help.** One number for the cold and another for the warm tell a left-out document worse (18.5%), and
  one for each set hardly better (16.8%), so one it is. A second test of the same mix at another temperature gives a
  number of its own. Asked for the same side of 73 °F it is about as good as the rule (14.0% against 15.3%), asked for
  the other side worse (27.9% against 21.0%). So the command takes no second test.
- **The range** is 1.5 times, up and down: the narrowest, in steps of 5%, that holds nine of ten tests of each set,
  both colder and warmer than 73 °F. It holds 206 of 214 times from laboratories, and 13 of 14 from paving jobs.
- **On the job.** Mortar taken from the concrete of five paving jobs in Texas in August, September and October set
  about a seventh sooner than told, and the number for strength was nearer there (14.0% against 22.2%). Why is not
  known. The answer and the README say to be ready early on a hot day.
- **The time between the sets** is told much worse than either, by about 36%. On warm concrete it was shorter than
  told in 45 of 62 tests. So it has a range of its own, from 40 to 150% of the time told, which at most one test in
  twenty leaves at either end.
- **What it cannot tell.** Nothing is told below 41 °F or above 121 °F. It does not know when a finisher can walk on
  the slab or a saw can cut it, nor what another dose of an admixture does.
- **What fresh reading found.** One reader with programs of their own, who read the data against the documents and
  found no wrong number. But Keith's concretes had been left out without a word, though the thesis was cited for a
  reprint. On the 17 with assumed temperatures the first range, 1.35 times, held only 49 of 68 times, and the sentence
  that the trade's rule goes too far was wrong for one cement. The time between the sets had been given the range of
  the sets, which held half of the tests. The trade's rule had been judged in the heat, where NRMCA does not state it.
  A wrong digit in the data would have passed the tests; now their digests are held. All of it is repaired. The same
  reader then read all 120 new times against the drawings, worked out the number, the ranges and 6,000 answers again,
  and found nothing serious; seven smaller points are repaired.
- **How it is held.** `tools/twin/test_setting_table.py` finds planted numbers again, holds the ranges to what they
  claim, Carino's hours to a figure of the report and the whole numbers to floating point, and rebuilds the table. The
  command is held to the program's answers (`crates/fconc-cli/tests/mix_setting.rs`).

### 44.51 What average a mix should aim at (BD-138)

`fconc quality fcr` gives the least average that the usual rule asks for. The rule takes the tests of a mix for
independent draws around one average, and means 1 average of three in 100 to fall below the specified strength. §20.2
lets an agent choose a mix target under a chance constraint, but nothing here said how often real concrete tests low
after a record. `fconc quality target` says it, beside the rule, and with the asker's own prices of a low test.

- **The tests.** Tennessee's transport department printed every cylinder that its laboratories broke, week by week.
  The lists have left its website, and the Internet Archive kept them: 363 lists of 2018 to 2024 with 103,114 usable
  cylinders. They give 36,015 tests at 28 to 31 days of 3,436 mixes with a design number, in the order in which they
  were made. No other public record of that length was found that names the mix and the day; the cement and concrete
  literature tests the rule on a handful of series (Taerwe 1987, five) or by simulation.
- **How much that is.** Most of what follows rests on 196 jobs of 30 tests after a record of 30, by 112 mixes. 182 of
  them are 3,000 psi concrete, eight 4,000 psi and three 10,000 psi.
- **What was left out.** 7,145 tests whose cell for the design is empty, 6,620 of them made since 2023; 1.83% of them
  fell below the required strength, and 0.6% of those that count. 1,265 more have a word there, mostly bag mix. One
  design was left out because some of its lines are grout. Nine tests hold each cylinder twice, which does not change
  their averages. 29 cylinders were divided by the area of a smaller size: they are printed 2.25 times as strong as
  the others of their sample, which are 6 inches wide and not 4. The oldest lists print no area, so there it cannot be
  seen.
- **What was counted.** A record is a run of 15, 20, 25 or 30 tests of one mix, a job the 10 or 30 tests after it.
  Each test of a job is measured by how far it lies below the record's average. So each margin has a share that fell
  below it, whatever the state required. All ranges below are the middle 90% when the mixes are drawn again.
- **After the rule.** Had each mix been sold for all that the rule allows after 30 tests, 6.9% of the averages of
  three in the next 30 tests would have been low (5.4 to 8.5) and 3.5% of the single tests. Independent normal tests
  give 0.7% and 1.4%.
- **The deviation of a record is partly luck.** After the rule, records of 500 to 750 psi were followed by 10.8% low
  averages (7.9 to 14.3), those of 750 to 1,000 by 4.6% and the rest above by 2.9%. One margin in deviations for all
  of them would tell 8.2, 5.7 and 4.7%. So margins are counted in spreads, sqrt(s² + 600²) psi, and then the table
  tells 9.8, 4.7 and 2.7%. The 600 psi tell low results best among steps of 100, over all lengths of a record, by
  mixes that the shares do not come from. When the mixes are drawn again the best number lies between 400 and 900.
- **Below 500 psi it is weak.** There are eleven such jobs. They had 7.8% low averages after the rule (1.4 to 15.4),
  and the table tells 20.1%. So for the evenest records it asks for too much rather than too little.
- **The margin for 1 in 100** is 1.93 spreads for averages of three (1.79 to 2.06) and 2.37 for single tests (2.23 to
  2.47) after 30 tests. At a deviation of 600 psi that is 1,638 psi over the specified strength, where the rule has
  898.
- **The season.** The same mix tested 8.3% stronger in February and 5.3% weaker in July than on average. Many designs
  expire with the calendar year, so a record is often from the cold months and the job from the warm ones. With the
  months of both known the margins are 1.65 and 2.16. The command takes the months as options and then moves the
  record's average by them. It refuses changes beyond those of the 196 jobs, −10.3 to 7.7%. Near the lower end it asks
  for somewhat too much: in the third of the jobs with the largest losses 0.6% of the averages lay beyond the margin
  for 1 in 100.
- **Time and place.** With the season taken out, the average of a job still strays 0.53 deviations from its record,
  where chance gives 0.27. Two tests of a mix from one day correlate by 0.3 on one contract and by 0.19 on two; 1 to
  14 days apart it is 0.14 and 0.01. Whether that is the plant, the crew or the laboratory, the lists cannot tell. A
  record from the job's own contract does not help. Dealt out in random order the tests need 1.15 and 1.96 spreads.
  For averages no deal of a dozen comes near the 1.65; for single tests the most uneven one, 2.03, reaches the lower
  end of the range around 2.16. So for them the order matters less surely.
- **Tried on what it had not seen.** Margins from the tests made until 2021 let 1.7% of the averages (0.7 to 3.0) and
  1.1% of the tests (0.4 to 1.9) of 2022 to 2024 through, in 49 jobs. The way of counting and the 600 psi were settled
  with all years in view.
- **Other ways to count.** With one test a day and contract the margin for averages is 1.91, and as much where three
  tests in a row must be from one contract. With each contract of a mix as a series of its own it is 2.11, on half the
  jobs.
- **The plan's own case.** §18.4 works out how many low results 30 tests bring at 4,000 psi, a deviation of 512 psi
  and the rule's margin: 0.564 without correlation and 1.191 with a project effect of 0.3. This table gives about 6, a
  third of them single tests; at such a deviation, near the weak end, it may be fewer. §18.4 takes the average of the
  mix as known. A plant only knows that of its record. Whoever sets the truth members of a quality season (BD-066)
  should know it; no number of §18 or §20 is changed here.
- **What it means for the survey of §20.1.** The applicants for NRMCA's award, who chose themselves, aimed about 1,525
  psi above the specified strength, where the rule asks for 693, and the survey calls the difference of 832 psi an
  excess. By this table 1 in 100 takes about 1,400 to 1,650 psi at their deviation, by how much is added to it.
  Whether that is worth its price depends on what a low test costs. To want no low test at all stays a rejected aim
  (§20.2).
- **Money.** For each price of a low test the command gives the aim at which stronger concrete and low tests cost
  least together. It never goes below the rule's aim (§20.2: gate the act, price the outcome). The prices are the
  asker's; none is suggested.
- **What it cannot tell.** The mixes were far above what was required, so nobody saw how a plant behaves that aims
  near the limit. The cylinders were cast on site for one state's roads and bridges. The shares are no chance of a low
  test at one plant, and nothing here is a causal claim about mix targets.
- **What the first version had wrong.** It counted margins in deviations, called the season a small part and the rest
  the drift of a mix. A fresh reader worked through the tests with programs of their own and showed all three; the
  second reading then took back what had been put in place of the drift.
- **What the code does not use.** The consequence cache of §27.9 was considered and left out: the command reads a
  table at a few prices, and a key with thirteen fields that mean nothing here would only look like a use of it.
- **How it is held.** `tools/twin/test_strength_table.py` finds planted seasons and drifts again, holds independent
  tests to theory and the whole numbers to floating point, and rebuilds the table; `test_strength_extract.py` reads
  each layout of the lists. The command is held to the program's answers (`crates/fconc-cli/tests/quality_target.rs`).

### 44.52 What an early break says about the 28-day test (BD-139)

A plant that waits for the 28-day test learns of a weak batch when four weeks of concrete have been cast on it. So
sites break a cylinder early and read it as a percentage: at 7 days 70%. §20.7 allows such evidence as an input to a
forecast and never as an acceptance. Nothing here said how good the forecast is. The lists of §44.51 can: thousands of
their samples were broken early and again at 28 days.

- **The pairs.** 3,202 early breaks at 1 to 14 days, 1,460 of them at 7, with the 28-day test of the same sample:
  2,486 samples of 422 mixes on 183 contracts, made from the end of 2017 to 2024. Labels that differ only by the
  letter of the cylinder are one sample, and all its cylinders of one age are one break. Mixes without a design number
  are left out.
- **Stronger concretes.** 69 pairs were specified above 5,000 psi, all of 2022 and 2023. Their level is 1,292 psi,
  that of the others in those years 886. So they are left out, and the command refuses such concretes. Of the class of
  5,000 psi itself there are only seven pairs.
- **What is missing.** 730 early breaks have no 28-day test of two cylinders in the lists. Of the weak ones, below
  eight tenths of the specified strength after six days or more, 20 have none and 21 have one. So the end of half of
  the weak breaks is not known. Five pairs that lost more than a fifth of their strength are taken for misprints; any
  cut between a tenth and three tenths gives the same level.
- **The rule.** The strength still to come does not depend on how strong the concrete is. From the weakest tenth of
  the 7-day breaks to the strongest the gain is 1,430, 1,346, 1,335, 1,254, 1,359 and 1,410 psi, which is 52% of the
  break at one end and 21% at the other. It is a level times ln(28 / age), and each age from 1 to 14 days alone gives
  nearly the same level, 931 to 1,117 psi but for the 52 breaks at 13 days (1,286).
- **What samples miss it by** grows about with the root of ln(28 / age), so all ages share one list of misses. Eight
  of ten samples were to end in the range; 82% did at 7 days, 83% at 14, 72% at 1 to 2 and 74% at 8 to 13. 59 of 100
  ended below what they were told.
- **Against the printed curves.** Contracts were told by numbers fitted without them. At 7 days the rule was off by
  493 psi, ACI 209's curve by 894 and fib Model Code 2010's by 610; at 3 to 6 days by 608, 2,004 and 971; at 14 days
  by 357, 385 and 423. ACI's told the strongest quarter of the 7-day breaks 1,137 psi too much and the weakest 6. Its
  trouble is strong concrete; for weak breaks the rule is only somewhat nearer (482 against 576 psi).
- **What this means for §18.4.** Both strength curves of the table there are percentages of the 28-day strength. These
  samples follow neither. A world whose strong and weak batches gain in proportion teaches an agent to read a 7-day
  break wrongly. Whoever sets the truth members of a quality season (BD-066) should know it; nothing in §18 is changed
  here.
- **The season.** Samples made in January gain 1.21 times the level, those made in July 0.79 times. The factors are a
  wave over the year, fitted on all years.
- **The gain fell.** The level was 1,059, 1,128, 1,094 and 1,043 psi in 2018 to 2021, then 894, 864 and 795. The
  newest rests on 28 contracts: when they are drawn again it goes from 692 to 912, so it is not shown that the fall
  goes on. A memory of one year told the next year best (516 psi; all years 532), so the newest year is used. In 2022,
  the year of the drop, it still told 203 psi too much. The lists do not name the cement, so the cause stays open.
- **Chances.** Each year was told from what had been known before it began, and the chance of a sample from the misses
  of the other years. Told 2.4, 10.9, 34.4, 66.1 and 88.9%, there came 2.3, 10.2, 35.5, 68.1 and 89.7%. That is the
  average over six years. Of the chances between 5 and 95% those of 2019 made 50.1% and 40.7% came; in 2020 it was
  52.2 and 48.4%, in 2022 53.4 and 64.2%, and in each year from 2021 on more came than told. By age they were too high
  at 1 to 2 days (41.9 and 32.6%) and at 14 (53.8 and 47.0%), and for the weakest tenth of each age (56.4 and 51.3%).
- **Low tests.** At the strength really required the 50 breaks with a chance of 5% or more add up to 10.3 low ones,
  and seven came, of four samples; 250 psi higher it was 25.1 and 23, 500 psi higher 52.1 and 46. None of the breaks
  without a warning came out low. The 12 samples with a weak break add up to 3.2 low ones, and two came. That is too
  few to bear out a high chance or to refute it, so the command says these three numbers beside such a break.
- **Odd breaks.** Among 1,005 pairs of mixes with enough samples 93% of an unusual 7-day break was still there at 28
  days. So it is news about the batch or its curing and seldom a bad cylinder.
- **Own pairs.** Four pairs of a mix weigh as much as the lists. With one or two they took the miss from 466 to 446
  psi, with 6 to 10 from 584 to 482, with 11 to 30 from 446 to 405. The average of the mix's own 28-day tests, without
  the early break, was off by 817 to 1,127 psi. The weight was chosen on the same samples. From 2 to 8 it makes hardly
  a difference. About half of the gain with 6 to 10 pairs comes from one mix; without it they took the miss from 524
  to 476.
- **Elsewhere.** Ten sets of laboratory concretes (Yeh, BOxCrete and two reports of §44.42) were told by the same
  level. All ten gained more than told. Their level was 1,112 and 1,166 psi with cement alone, as in Tennessee before
  2022; with slag or ash it went from 1,116 to 1,919. In percent the rule was the nearest of the three in six sets and
  the farthest off in none.
- **What it cannot tell.** Which cement, ash or admixture a sample had; how its cylinders were kept; anything about
  concretes of 6,000 psi and more; whether its warnings hold for breaks far below the specified strength.
- **What the readings changed.** The first version lost pairs over letters in the labels, counted some samples twice,
  took breaks weaker than any seen, and said that the chances had come true. A fresh reader showed all four with
  programs of their own, and found the cylinders with the wrong area (§44.51).
- **How it is held.** `tools/twin/test_early_table.py` finds planted levels and seasons again, shows that a forecast
  uses nothing that was not known when its year began, holds the whole numbers to fractions, checks that every early
  break is paired or counted as left out, and rebuilds the table. The command is held to the program's answers
  (`crates/fconc-cli/tests/quality_early.rs`).

### 44.53 A dispatch day of one's own (BD-140)

The gym plays days that a seed draws. `fconc dispatch plan` takes a day from a file and proves its best plan, but only
for a few loads: 18 with free batching times are already too many. Nobody could take a list of tomorrow's orders
and see how the day would go. `fconc gym day` does, with the engine and the dispatchers that the gym already has.

- **What the file gives.** Plants, trucks by shift, orders with volume, pace and start, and the minutes of each drive.
  Without other means the US averages of §44.10 hold: 6 minutes of loading, 11 in the yard, 8 of washing. The way back
  takes 29/25 of the way out, as in those averages.
- **The discharge limit has no default** (§19). An order without one is refused. The dispatchers that plan never
  load for an order at a plant whose average way leaves less than 6 minutes of the limit, and a day with an order that
  no plant can reach is refused.
- **What it tells.** Everything is told for half of the days and for nine in ten, because a mean hides the bad days: the
  first pour, the crew's waiting, the end. Beside it stand the days on which a pause was longer than the order allows
  or a load was refused, a timetable, and the same days with fewer and more trucks.
- **The example.** Two plants, 15 trucks, 12 orders, 62 loads. Over 100 plays the crews wait 1.4 hours a day in all with
  `punctual` and 2.5 with `nearest`. The largest pour has too long a pause on 4 and on 14 of the days. With nine
  trucks they wait 20.2 hours, with twelve 4.6, with 17 0.9.
- **Size.** Up to 800 loads. The dispatchers look about three hours ahead, so the work grows with the busiest hours: a
  day of the largest size takes some 10,000 times the work of the example. No plan is proven to be the best one; that
  stays with `dispatch plan`.
- **What a fresh reader found.** The dispatchers had been made for drawn days, on which no stop lasts longer than two
  hours and no site is far. On a supplied day `punctual` sent trucks into the line of a plant that stood still for six
  hours, and a load for a site four hours away left too late. Now a stop that has lasted two hours is expected to last
  as long again, and the plan looks an hour beyond the longest way. A crew that got no concrete had counted as not
  waiting, so that one truck looked better than four; it waits until the plants close. Two of the new tests would have
  failed. Empty trucks are not driven from plant to plant, a planned stop comes as a surprise, and `nearest` serves
  orders of the same moment in the order of the file: that stayed, and the texts say so.
- **What it does not claim.** Its scope is `Sim`. The spread of the times comes from Hong Kong and Colombia, is uniform
  and the same at every hour. No real day has been held against it: that would take a producer's own tickets and
  clocks, and belongs to M2. It sends nothing to a plant or a truck, and no figure is a promise to a customer.
- **How it is held.** `crates/fconc-world/reference/day.py` reads the same file and plays it with its own engine; the
  figures of four settings, a timetable load by load and seven fleets must be equal
  (`crates/fconc-cli/tests/gym_day.rs`). 10,000 random supplied days keep the rules of the engine
  (`crates/fconc-world/tests/rules.rs`), and the outcomes are worked out by hand (`tests/own.rs`). The reference
  gives the same logs of 45 drawn days, 56,604 lines, as before it learned of supplied ones.

### 44.54 When to run the mills (BD-141)

The mills take about 60 of 100 kWh of a cement plant's electricity: a quarter for the kiln feed, a third for the cement
(Berkeley Lab, 2010). They fill silos, so they can wait. The twin knew electricity only as kWh for a tonne in a year,
and nobody could ask in which hours of tomorrow a mill should run.

- **The prices.** The California ISO sells the next day's energy in an auction and publishes the price of every hour
  early in the afternoon before. `archive/twin/power.json` has two areas, hour by hour, from 2023-10-04 to 2026-12-20:
  28,177 hours each, without a gap. The operator's terms allow the use with credit. The files themselves stay out of
  git; the table has only the prices, and `power_table.py --fetch` gets the files again. Its market monitor's report
  for 2025 agrees: $39 on average, weighted by demand, against $34.41 and $40.62 here, unweighted.
- **Other operators.** Texas allows reuse too, but its robots file keeps programs away from the yearly price files; a
  person can download them in a browser. The terms of MISO and SPP do not allow this use, and New York's give no
  licence. The unit does not use them.
- **The plan is exact.** For whole hours, a mill that always makes the same, a price for each start and an amount to
  keep back, the program finds the cheapest pattern there is. Tests try every pattern of up to nine hours.
- **What it would have saved.** Four numbers of the plan (when, how far ahead, how many past days stand for an unknown
  one, how much to keep back) were chosen on the 15 months to the end of 2024. The two years after are told with them.
  In the south, energy and starts cost 20.7% less than running until the silo is full if the mill is needed 60% of the
  time, 11.0% at 75%, 3.0% at 90%; in the north 7.1% at 75%. With every price known beforehand it would be 11.9%
  instead of 11.0%, so a better forecast is worth little. Each year by itself gives 11%, and each
  of the eight quarters 2.4 to 4.9 dollars a MWh: 20 and 26% in the cheap second quarters, 7 to 13% in the others.
- **What decides.** Spare hours, and not the silo: with one day of store the saving is 11.7%, with seven 10.9%, but the
  small silo runs empty now and then. A dear start or many breakdowns take part of it away (7.5% if the mill breaks
  every 40 hours). A fixed timetable of standing hours saves 0.4% at 75% and costs 4.4% more at 90%.
- **What plants do.** Lehigh's plant at Cupertino took 9 MW less in the dear hours of the weekdays of August 2009 than
  at night, by its raw mills and its quarry. In a trial of five days in October 2010 at a South African plant, one of
  two raw mills stood in every evening peak and the other in three mornings, because it had broken down; the cement
  mills did not take part, because more cement was wanted (Lidbetter, North-West University, 2010). The hours are
  there, and reliability decides.
- **What it does not claim.** No plant's bill: a bill has charges for wires and often for the highest load of the month,
  and most plants do not buy at these prices. The breakdowns and the cost of a start are assumed. `mill hours` takes the
  caller's numbers, has the scope `Sim`, plans one mill at a time and sends nothing to it. Nothing is said of the
  product after a stop.
- **How it is held.** `crates/fconc-world/reference/mill_hours.py` works both commands out with other code, and
  `crates/fconc-cli/tests/mill_hours.rs` requires equal answers for the examples, 40 random files and three mills over
  two years.

### 44.55 When the kiln has its overhaul (BD-142)

The twin had the stops of kilns, the stock of cement and the hours of mills, each by itself. Nobody could ask what a
cement plant's year looks like when they work together. The choice that ties them is the yearly overhaul: the kiln
stands for weeks, and the plant lives on its stores (§14.1 plans it as a campaign of weeks, and not by the hour).

- **The command.** `fconc kiln year` takes a plant from a file: its kiln, clinker store, mills, silos and monthly
  sales. It plays 200 years day by day with each week as the start of the overhaul. It tells the cement that the stock
  could not give, the stock at the end of each month, and the same with half, twice and three times the clinker store.
- **What is real.** The kiln stops as one at Catskill, New York, did from April 2003 to 2008: 182 runs and stops from
  its hourly filings to EPA (§44.33), without its five overhauls, which took 14 to 29 days and began between 7 March
  and 17 April. Sales miss the plan as those of 18 regions missed the same month a year before, 320 years of a region
  from USGS's monthly counts (§44.34).
- **What comes out.** A plant with Michigan's season, whose kiln makes 7% more than it needs, is 29,000 tons short a
  year with an overhaul in January and 75,000 with one from 5 April. Without any overhaul it would be 28,700, so in
  winter the overhaul is almost free, and the small store does the harm. Twice the store halves it. A plant with even
  sales may choose any week.
- **When real kilns stand cannot be told this way.** A rule was tried on the regions: a kiln stands when that needs
  the smallest store. Over the regions with a clear low it missed the middle of that low by 13 days in the median for
  one half of the years and by 26 for the other. To say the middle of February everywhere missed by 6 and 10. Kilns in
  Michigan and Illinois make the least in April, and with a store three times as large April would cost the example
  hardly more than January; but no source tells what their stores hold.
- **The stock of a region is told better where the season is strong.** One kiln that runs evenly and stands once gives
  the season of the stock better than "no season" in the nine regions whose sales change the most over the year: 6
  days of sales off instead of 18 in Michigan, 5 instead of 20 in Iowa and its neighbors. In the other nine it is
  worse, because many kilns take turns there.
- **One plant misses by more than a region.** The regions' sales missed the nation's by 6.6% a year since 2011 (root
  mean square). If the plants of a region miss each for itself, the regions with few plants must miss by more, and one
  plant alone would miss by 11 to 14%. EPA's reports say the same: what the kilns of a plant made missed its region by
  13.5% a year, in 1,050 years of a plant, without 54 in which a plant was shut, restarted or rebuilt. That has the
  kilns' own stops in it, so it is taken as the upper end. `one_plant` plays with it, and `kiln stock` with two such years
  in a row. In the example 55,866 tons are then short at the best start and 96,397 from 5 April, but the better week and
  twice the store save within an eighth of what they saved before. A decision is told better than a shortage.
- **Several kilns** (2026-12-28). USGS counts 124 kilns at 93 plants for 2019, and the command knew only one. Now a
  file may give 2 to 5, each with its own overhaul and its own place in the record of stops. `ways` tells the best weeks
  together, in turn, evenly spread and each for itself, and what the caller's dates give. A plant with two kilns and
  little storage is 30,863 tons short a year with Florida's season if both stand together in the best week, 16,038 if
  they stand half a year apart, and 38,187 with dates in January and February. With Michigan's season these two dates
  are as good as any, 61,012, and half a year apart is the worst, 93,309. For the two plants of the older examples,
  with more storage, together or in turn differs by less than a thousand tons.
- **The search for several kilns is not complete.** It moves one kiln at a time, from two beginnings. Where all pairs of
  weeks were tried, for three plants, it came within 12 tons of the best pair.
- **What it does not claim.** No plant's stock or output is told, and none was held against the command. The stops are
  those of one old kiln, and how far one plant's sales miss is only bracketed. That several kilns stop each for itself
  is assumed. Bought clinker, ships, prices, frost, the free weeks of a repair crew and what a second visit of it costs
  are left out. A year repeats itself; the way from today's stock is played in §44.57.
- **How it is held.** `crates/fconc-world/reference/kiln_year.py` works it out with other code, and a year done by
  hand comes out of both. `crates/fconc-cli/tests/kiln_year.rs` requires equal answers for the four examples and for a
  plant that was never tried.

### 44.56 What a mill costs on a tariff (BD-143)

`mill hours` names its own gap: a charge for the highest load of the month is not in it (§44.54). For a plant on such a
tariff that charge decides, because one hour on one evening brings the whole month's.

- **The command.** `fconc mill bill` takes a mill, its silo and a tariff from a file: up to four periods, each with a
  price of its energy and a charge for the month's highest load, a charge for the highest load of any hour, and which
  hours lie in which period. It tells what the year costs on average if the mill runs until the silo is full, if it
  never runs in the dearest period, and by the rule that costs the least. It also tells that rule for the crew: with
  what in the silo a standing mill should start on the first, the middle and the last day of each month.
- **The tariff is real.** The example has Schedule TOU of the City of Riverside, California, for large customers at high
  voltage, with its rates of 2027 (adopted by the City Council on 2023-09-19; SHA-256 of the PDF
  `7d01bc08536e1c7dce3789767fd97dbcb1b417737471a9dacca2618e30827468`). Only its numbers are used. The California Public
  Utilities Commission's Decision 26-04-033 of 30 April 2026 describes the same three charges for large customers of
  Southern California Edison: one for summer's on-peak hours, one for winter's mid-peak hours, one for any hour.
- **The rule is exact.** The mill breaks at random and nobody knows when. For every hour of the year, content of the
  silo, running or standing, and set of charges paid in the month, the program works out the mean cost of the rest of
  the year, from the last hour back. Planners that were tried first (a price that grows until the charge is paid, a part
  of the silo kept back) were worse than the simple rule never to run on-peak, so they were dropped.
- **What comes out.** For a mill of 6,000 kW that has to run 75% of the time with a silo of three days: $5.46 million
  until the silo is full, 13.5% less without on-peak hours, 14.6% less at best. At 60%, on the rates of 2026 without the
  charge for any hour, it is 16.8% and 23.3%, because then the mill can do without the middle price, too, in half of the
  months. A mill that is needed 90% of the time with a silo of one day saves next to nothing, and to forbid it the dear
  hours doubles its costs, by what is lacking.
- **The rule is not always one limit.** A mill runs for whole hours, so with a slightly fuller silo it may have to start
  now where with less in it it can wait an hour. The command therefore tells ranges.
- **What it does not claim.** No plant's bill. The plant's other load is taken as even over the day; if it is highest
  when the mill stands, the mill brings less of a charge than told. The breakdowns, the cost of a start and of what is
  lacking are the caller's. One mill at a time: two that can both stand save one charge together, not two. Nothing is
  said of the product after a stop, and a raw mill that dries with the kiln's gas is not free to choose.
- **How it is held.** `crates/fconc-world/reference/mill_bill.py` does the same with other code. For short spans it is
  held to a sum over every breakdown and every length of a repair, in fractions, and for three weeks to 4,000 plays with
  drawn luck. `crates/fconc-cli/tests/mill_bill.rs` requires its answers for four tariffs from the command.

### 44.57 Whether the stock lasts from today on (BD-144)

`kiln year` names its own gap: a year repeats itself there, and the way from today's stock is not played (§44.55). But
that way is what a plant decides about: whether the overhaul can still wait, and how much clinker has to come and when.

- **The command.** `fconc kiln stock` takes the plant of `kiln year` with what is in its stores today, whether its kiln
  runs, the first day of its overhaul (also one that is under way) and the clinker that has been bought. It plays the
  next 365 days 1,000 times. It tells in how many plays cement runs short, by when and by how much, the stock at the end
  of each month, the same without an overhaul, and the same with the overhaul from each other week on.
- **What is real.** The table is that of `kiln year`. A play's kiln goes on from a minute of its record in which it did
  what the caller's does now. A region's year of misses is followed by its own next year, so the months after the turn
  of the year miss the same months of this year, which are known today.
- **What comes out.** The plant with Michigan's season, on 8 February with 75,000 tons in stock: 38,023 tons short with
  the overhaul from 15 February, 79,863 as planned from 5 April. Half of the plays run short only by 2 August, four
  months after the cause. A plant in its overhaul runs short in 946 plays without a ship of 30,000 tons and in 206 with
  it.
- **When a ship would have to come.** `clinker_offered` is a shipload that could still be bought. The command tries it on
  every seventh day and names the days that save at least nine tenths of the most. For the first plant and 30,000 tons
  these are all days from 19 April to 13 September, the same for a region's misses and for one plant's: at best 54,069
  tons are short instead of 79,863. Before the overhaul the store is full, and in December the season is over. The
  command names no price and does not say whether to buy.
- **The misses were tried on other years.** The range that the regions' years up to 2014 give for eight cases in ten
  held 90 to 94% of what was sold in 3, 6 and 12 months from 2015 on. The years from 2015 on give a range that held only
  54 to 59% of the earlier ones, with the fall of 2007 to 2010. Both halves are played with.
- **Sales decide, and hardly the kiln.** The plant in its overhaul would never run short if every plan of sales held. With
  the stops of the kiln at Glens Falls (§44.33) it runs short in 224 plays instead of 206. So the misses of one plant
  (§44.55) are played as well: 326 plays run short, with 18,162 tons in the mean instead of 5,420. The first plant is
  99,630 tons short with its overhaul as planned and 64,591 with one from 15 February.
- **Several kilns** (2026-12-28). A file may give 2 to 5, each with what it does now and with the day of its own overhaul.
  `moves` moves one kiln's overhaul from week to week while the others keep to the plan. A plant with two kilns and
  Florida's season, one of them in its overhaul until 21 February, is 23,541 tons short if the other follows at once,
  16,250 if it begins on 5 April, and about 8,000 from August on. Whether a kiln's brick lasts so long is not told.
- **What it does not claim.** `plays_short` is a count and is not called a chance: how far one plant's sales miss is
  only bracketed, and the stops are those of one old kiln, which several kilns are assumed to have each for itself. A
  late overhaul looks good within the 365 days, because its gap comes after them; the stock on the last day stands
  beside it, and no best week is named. The plan stays as it is when stock runs low. Ships that come late, other
  grinding of bought clinker and prices are left out.
- **How it is held.** `crates/fconc-world/reference/kiln_stock.py` works it out with other code, and days done by hand
  come out of both. `crates/fconc-cli/tests/kiln_stock.rs` requires equal answers for the three examples and for two
  plants that were never tried.

### 44.58 Where cement comes ashore (BD-145)

The twin knew the ports as points on a map (§44.32) and the imports as tons by customs district (§44.16). Between them
stood nothing: which dock, how much its silos hold, how long a ship lies there, whether it had to wait.

- **The command.** `fconc twin docks` lists 212 docks: what the Corps of Engineers says that the silos behind each
  hold and how fast a ship is unloaded, with its words, which ships lay there in 2023 and for how long, and beside
  them what customs counted in the port's district by month and country.
- **What is real.** The ship tracks of 2023 that NOAA publishes, all 365 files, 3,027,580,506 reports. The tools keep
  where a cargo ship lay still, and of that only what a dock saw. No name or number of a ship enters the repository,
  because the Coast Guard asks that its reports are not passed on. NOAA allows what is derived from them.
- **When a ship counts.** The tracks never say what a ship carried. So a call counts for cement only where the dock
  takes nothing else, on a voyage of which most calls were at docks for cement, or for a ship that carries cement by
  its name or by most of its calls. Each call names its reason.
- **What comes out.** 271 calls were surely for cement. Half of them lasted more than 111 hours, one in ten more than
  310, and 91 ships lay at anchor before.
- **How fast ships are really unloaded.** Where customs counted one load from overseas in a district's month, and one
  ship surely came for cement, the load is that ship's. Nine such ships in Boston, Portland (Oregon) and Seattle
  landed 60 to 169 tons an hour, half of them 110 or less, nights and Sundays included. The surveys of these docks say
  136 to 381. Ships lay for 252 hours in the median at docks of up to 250 short tons an hour by the survey (43 stays)
  and for 256 at faster ones (35). Hawaii is not in the table, for nothing names its cement dock. But in each of the
  nine months in which it got cement one ship lay there for 217 to 485 hours, which makes 78 to 165 tons an hour, in
  the median 127.
- **Held to customs.** In 59 months a district's customs counted less than 1,000 tons, and no sure ship came in any of
  them. If each district's ships were dealt out over its months at random, as few would hit those months in 314 of
  20,000 tries. Between months with cement, ships follow tons only loosely, for many are not sure and customs may
  count one later.
- **Tried and left out: ships that wait for room in the silos.** A ship with more than the silos hold could lie until
  enough is sold. The rule had the survey's silos and rate of the dock in South Boston, customs' loads from Spain, and
  sales that follow Massachusetts's months. It was fixed with the tracks read up to 21 March, and it had to beat two
  simpler ones. The next four ships lay for 223, 256, 258 and 182 hours. The rule said 320, 404, 634 and 508, wrong by
  237 in the mean; the survey's rate alone was wrong by 154, and the January ship's 537 hours for each of them by 307.
  So the rule failed, and a command that was built on it for a terminal's plan of ships is not in the program.
- **What stays open.** Three of Spain's eight loads for the district of Boston (March, October, November) came to no
  ship in South Boston. The district reaches to Connecticut, but New Haven's docks take so many goods that no ship
  there is sure.
- **What it does not claim.** That these are all docks or all ships: barges send nothing, and a mixed dock's other
  calls are only counted as cargo ships. The Corps' surveys are mostly undated, so `silos_hold` is no capacity of
  today. No flow from a dock to a buyer, and nothing of any firm's sales.
- **How it is held.** `tools/twin/test_docks_table.py` tries each rule on made-up ships, rebuilds the table, and finds
  every ton of the silos in the Corps' words. `crates/fconc-cli/tests/twin_docks.rs` holds the command to the table.

### 44.59 What cement and concrete cost to make (BD-146)

The twin knew what cement sold for (§44.35), and `kiln year` and `kiln stock` tell how many tons a stop leaves short.
It did not know what a ton costs, so nobody could tell what a shortage loses. `fconc twin cost` takes it from the
Economic Census of 2017 and 2022 (CEN-05, CEN-06, CEN-07), the only count of what US cement plants and ready-mix
producers spend.

- **The rules came first.** Dollars a ton come by two ways: dollars over the tons that USGS counts as made, and the
  share of sales times USGS's price. More than 15% apart, and the year has no dollars a ton. Census's kWh must be
  within 10% of USGS's. The cement that USGS says went to ready-mix producers must make 180 to 240 kg in each yard
  that Census counted.
- **2022 passes and 2017 fails, each time.** 2022: 7.2% apart, 3.5% more kWh, 204.4 kg a yard. 2017: 19.8%, 14.3% less
  and 254.5 kg. Census counted 270 million yards in 2017 and 383 million in 2022 at the same $110, while cement for
  ready-mix grew by 14%. So 2017 has shares of sales alone.
- **What it says for 2022.** Materials 19.4% of a cement plant's sales, fuels 8.2%, electricity 7.3%, pay and benefits
  12.2%, depreciation 6.6%; 34.0% is left for what Census does not ask. For ready-mixed concrete materials are 51.0%,
  pay and benefits 18.0%, and 15.9% is left.
- **A ton that is not made** saves $44.94 to $48.19 and loses $89.81 to $93.06 of its $138.00.
- **A second look at the dollars.** Of the materials that ready-mix producers named, 49.2% were cement (49.8% in
  2017). That part of all their materials is within 0.1% and 0.8% of USGS's tons at USGS's price. This was looked at
  after the rules. The first has freight in it and the second has not, so part of the agreement is luck.
- **What it does not claim.** No plant's cost, and no profit: head offices, interest and income taxes are not asked
  for. Census asks for sales without delivery, yet the hours of the ready-mix producers are too many without their
  drivers. Census filled in part of the numbers, some with the mean of the industry, and its glossary does not say
  what share a code stands for. What it withheld stays null: other cells are withheld so that no subtraction finds it
  (§33).
- **How it is held.** `tools/twin/test_cost_table.py` reads Census's six files again, adds up the parts of each
  complete row, and plants five wrong numbers that each fail a rule. `crates/fconc-cli/tests/twin_cost.rs` holds the
  command to the program's answers.

```PART-REGISTERS
GATE-MS-DAG-01 | M0, every PR: §41 generated from the registry; every gate's crates, maturity, data clock and upstream capability available by its milestone (IR-21) | §41
GATE-HEAD-GREEN-01 | M0, then every bead closure and exit: build, all tests, clippy, generated files and check-all exit 0 at one commit | §44.14
GATE-REC-KEEP-01 | M0: every closed gate bead has a kept record that recomputes from its run log | §44.14
GATE-TAPE-OPS-01 | M0, then monthly: every lane act done in its window or recorded as missed; at most 1 miss per lane in 6 months | §44.14
GATE-TAPE-SETTLE-01 | M1: six tapes settle a hand-computed month exactly; revisions, suppressed cells and late captures named | §44.14
GATE-ARCHIVE-DUR-01 | M0: every captured object re-hashes from its store or has a loss record; local objects on two volumes | §44.14
GATE-RIGHTS-EV-01 | M0: every terms digest in the real registry resolves to a stored file; every grant cites a clause | §44.14
GATE-SEAL-LIVE-01 | M0: the running sealer resists the M0 attacks from a second user account; separation measured; receipts carry pins | §44.14
GATE-M0-VERIFY-01 | M0: every other M0 gate verified by a session that did not write it; integrity gates catch 59 of 59 random changes | §44.14
GATE-DSP-INVAR-01 | M1: five properties hold on 10⁴ seeded scenarios each and on every small case | §44.14
GATE-LOOP-01 | M1: two policies play 200 seeded days end to end; byte-identical rerun; self-comparison exactly 0 | §44.14
GATE-TWIN-TABLE-01 | M1: 99 plant ids by code and Newberry rebuilt byte-identically from the archived files, every cell traced, every 2023 kiln report explained, distances to 1 m | §44.14
GATE-DSP-CEIL-01 | M1: a floor under every honest dispatcher, exact on two toy days; zero-mean surprise; foresight alarm within its limit | §44.14
GATE-GYM-ENTRY-01 | M1: from robot-docs alone an outside process goes from task list to receipt; each refusal on the path reached once | §44.14
GATE-SEAL-PLAY-01 | M1: every receipt score is computed by the sealer's worker from the submitted bytes; client scores ignored | §44.14
GATE-TWIN-HEAT-01 | M1: a FrankenSim section matches two exact answers and an independent model; its errors against 32 thermometer records are published | §44.23
GATE-TWIN-LOAD-01 | M1: temperature, slump and drum turns of each load from cited measurements, equal in two programs; Unknown outside the tested range | §44.24
GATE-TWIN-KILN-01 | M1: one named kiln's temperatures along its length; heat balances to 0.1%; errors against published shell temperatures | §44.24
GATE-TWIN-WX-01 | M1: each plant's weather rebuilt byte for byte from NOAA's station files; a second reader agrees; drying as on the PCA chart | §44.25
GATE-TWIN-HAUL-01 | M1: the least haul of cement rebuilt byte for byte; two solvers prove the same total and the same value of every origin | §44.26
GATE-TWIN-RMX-01 | M1: the places with a ready-mix permit rebuilt byte for byte; each of EPA's sites in one place; no total for the country | §44.27
GATE-SNAP-01 | M1: one snapshot per archived family; every typed cell traced; 0 withheld cells become numbers | §44.14
GATE-TWIN-TERM-01 | M1: every cement terminal cites its list and edition; duplicates merged; every state prints Incomplete | §44.14
FX-GYM-ENTRY-01 | recorded session of an outside process from task list to receipt, with refusals 626, 627, 629, 610 and 618 | §44.14
FX-SEAL-PLAY-01 | an unknown instruction, an endless policy and a read of a hidden field are refused or stopped at the budget | §44.14
FX-SNAP-01 | a missing local object refuses 272; a moved column or renamed heading refuses, never read by position | §44.14
FX-TWIN-TERM-01 | a plant listed as supplier, one terminal under two names, a withdrawn entry | §44.14
FX-TWIN-TABLE-01 | swapped coordinates, a duplicated id, an abandoned id and the 26 m Harleyville pair are each caught | §44.14
FX-HEAD-GREEN-01 | the merge 276b06a sealer fails the green check; a remote refusal records NotRun | §44.14
FX-REC-KEEP-01 | a deleted, edited or wrong-commit gate record fails | §44.14
FX-TAPE-OPS-01 | 2026-12-15 with no PPI capture reports Missed; one second either side of each cutoff differs | §44.14
FX-ARCHIVE-DUR-01 | one missing, one truncated and one altered object each fail | §44.14
FX-RIGHTS-EV-01 | digest of empty input, patterned digest and missing terms file refused; the b4231ae registry fails | §44.14
FX-SEAL-LIVE-01 | same user, readable secret directory, or a linked or old answer file reports absent and refuses 618 | §44.14
FX-DSP-FIT-01 | after an outage, two loads on one truck whose ids sort against customer order are both delivered | §44.15
FX-DSP-FIT-02 | a plant stop that nobody knows of yet holds nothing back | §44.9
FX-DSP-FIT-03 | trouble at one plant does not hold back an order that another plant serves | §44.9
FX-DSP-FIT-04 | a truck whose load is refused is emptied, at a cost, and carries the next load | §44.9
FX-DSP-FIT-05 | the engine sets every time, and a refused list of actions changes nothing | §44.9
FX-TWIN-HEAT-01 | conductivity in the wrong unit, no sunlight, or width swapped with depth breaks the agreement with the numpy model | §44.23
FX-TWIN-LOAD-01 | slump after the last measured minute, an untested drum speed and the cold rule in warm air print Unknown | §44.24
FX-TWIN-KILN-01 | a kiln without brick misses the published shell; one flowing the wrong way misses the exact counterflow answer | §44.24
FX-TWIN-WX-01 | a lost digit, a station under repair, a failing humidity sensor, an altered file and two local times are each caught | §44.25
FX-TWIN-HAUL-01 | a wrong value, a plan that is not the least, tons that do not add up, an altered file and other price columns are each caught | §44.26
FX-TWIN-RMX-01 | a line that EPA's program broke off, an altered file, a position in another state, one plant that EPA has twice and a plant that moves | §44.27
FX-DSP-CEIL-01 | odds the simulator does not use fail the zero-mean check; a rent floor that ignores shared hidden traffic is caught | §44.14
FX-DSP-PEEK-01 | a dispatcher that reads every next travel time is caught by the alarm; its realized cost is below the floor | §44.14
OPEN-TAPE-01 | may a PPI workbook captured late but last modified on release day settle its pairs? default: no | §44.3
OPEN-TAPE-02 | who runs the release calendar? default: no scheduler; each session runs tape_due.py first | §44.3
OPEN-ARCHIVE-01 | where is the second copy of local-only captures? default: a second local volume the owner names | §44.5
OPEN-TWIN-PERMITS | may the twin use San Antonio's building permits, whose terms make each user bear the city's costs in claims over that use? default: no | §44.28
OPEN-DATA-LISTS | may the repository publish facts read from state lists whose terms are silent on copying? default: no | §44.17
OPEN-SEAL-HOST | may a second OS account be created for the sealer? default: not created; confirmation refuses 618 | §44.7
OPEN-LOOP-01 | may the first closed loop start before the M0 exit? answered 2026-12-22: yes, as a toy | §44.10
OPEN-M0-VERIFY | does an M0 terminal record need independent verification? default: yes, every M0 gate | §44.12
FX-MS-DAG-01 | the three pre-GPR unsatisfiable edges (M0 sealer, M0 ledger projection, M1 matdb worker), the six fresh-eyes edges (IR-27) and the FA-at-M2 edge (IR-28 G06) each refuse | §41
```
