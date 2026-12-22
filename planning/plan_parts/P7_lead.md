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
| Bridge (IR-31; §44) | GATE-TAPE-SETTLE-01, GATE-DSP-INVAR-01, GATE-LOOP-01, GATE-TWIN-TABLE-01 |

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
- KILL-FENCE-1, KILL-CO2-1, KILL-CAP-2 and KILL-FC-FSIM-CONSUME;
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

**Kills tested at M4:** KILL-CAP-1, KILL-CAP-SHADOW, KILL-OVERLAY, KILL-TWIN-LANE (at the rerun) and KILL-FCST-1 (at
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
| BD-007 | Ticket/ID spine with a `DischargeTerm` that has no default | BD-005 | GATE-TICKET-LIMIT-01 |
| BD-008 | Ledger, CAS, conservation ledger | BD-005 | GATE-LEDGER-01 (in-memory rebuild), GATE-CONS-01 (types and toy ledger), FX-KILL-CONS-01 |
| BD-009 | Forecast registry with external witnesses; the pre-ledger tape imported into `fconc-ledger` | BD-002, BD-002a, BD-008 | GATE-ANCHOR-01, GATE-FCST-01 |
| BD-010 | ArchiveAvailability per source; loss-differential dependence; planning n_req per lane | BD-009 | GATE-DATA-RHO-01 (record + lane classification; IR-19) |
| BD-011 | Runtime shell on `=0.7.0` with a reached Cx call site; stable-1.95 check | BD-004 | INT-AS-001, GATE-MAIN-STABLE-01, GATE-CORE-01 |
| BD-012 | Lifts with headers and SHA rows | BD-004 | GATE-LIFT-01 |
| BD-013 | CLI envelope, robot-docs, doctor | BD-006, BD-011 | GATE-ENV-01 (example decode, M0); GATE-REF-01 (envelope leg); a recorded smoke run of `doctor`, `robot-docs` and `forecast lanes` (the M0 deliverable, §41.1); FMT-ENV-1 golden envelopes and the robot-docs skeleton (GATE-ENV-01's M1 part and GATE-ROBOT-01 close in BD-032) |
| BD-014 | `fconc-sealer` under its own OS user; the seal attack suite | BD-008 | GATE-SEAL-01 (M0 leg: admission, keys, commitments, transcript) |
| BD-015 | f′cr and acceptance-criterion calculators in `fconc-core::acceptance` (toy fixtures) | BD-005 | GATE-QUAL-FCR-01, GATE-QUAL-CRIT-01, GATE-QC-LB-01 (toy) |
| BD-016 | OT registry and closure scans, route manifest | BD-004 | GATE-OT-01 parts (a)–(c) |
| BD-017 | **M0 exit review** | BD-001…BD-016 (including BD-002a), BD-054…BD-063, BD-091, BD-092, BD-094…BD-097, BD-100, BD-101 | every §41.1 gate has a terminal record under §41's rule (IR-28 G01); BD-053's latest record cited |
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
| BD-029 | **M1 confirmation: dispatcher-only on `Micro-Drum-01`** | BD-022…BD-028, BD-064 | GATE-CON-BL-01 receipt |
| BD-030 | Quality-season acceptance gate (Sim); matched comparison; low-break court | BD-025, BD-026, BD-027, BD-064, BD-066 | GATE-B6-ACC-01: a receipt, an `InsufficientEvidence` verdict, or KILL-GYM-ACC; GATE-QC-LB-01 (planted), GATE-QC-MATCH-01 |
| BD-031 | Action classes, OT positive cases, virtual time | BD-013, BD-016 | GATE-OT-01 (positive cases), GATE-TIME-01 |
| BD-032 | Agent ergonomics: envelope, robot-docs, the fresh-agent task suite (CLI) | BD-013, BD-031, BD-060 | GATE-ENV-01, GATE-ROBOT-01, GATE-AGENT-01 and GATE-PARITY-01 (CLI parts) |
| BD-033 | Twin ER census and closure KATs | BD-003, BD-058, BD-094, BD-102 | GATE-TWIN-ER-01, GATE-TWIN-CLOSE-01 |
| BD-034 | Capacity posterior (first pass); twin admission lane started | BD-033, BD-009 | GATE-TWIN-CAP-01 (first pass); the twin forecaster's first forecast registered (t0). t0 is due with this bead, and each month it slips moves GATE-TWIN-LANE-01's earliest date by a month (IR-28 G07) |
| BD-035 | FQ seam schema-diff warning; Fence ingest and join refusals; price-book replay; regulatory and CO₂ fixtures (M1 part) | BD-002, BD-006 | GATE-FQ-IFACE-00, GATE-FENCE-01 (ingest and join rows), GATE-MKT-02, GATE-REG-01, GATE-REG-02, GATE-REG-03, GATE-CO2-01 |
| BD-064 | Estimator admission, terminal inventory, size checks, admitted designs, noninterference; the full seal battery; the M1 economic leg | BD-025, BD-096 | GATE-SEAL-01 (full battery with FX-NONINT-01), GATE-ECON-01 (M1), GATE-POST-02, GATE-GYM-TERMINAL-01 (Pour, Quality), GATE-GYM-SIZE-01, GATE-GYM-DESIGN-01, GATE-GYM-NONINT-01, GATE-RMX-NONINT-01 |
| BD-065 | CAP-CEGIS discrete search; kiln array tiers | BD-024 | GATE-CEGIS-01 (discrete), GATE-KILN-OA-01 (alias tiers) |
| BD-066 | Quality cases on `Micro-Drum-01`: the recompute that fixes the PC-GYM-4/5 cell levels, specimen pre-assignment, exposure chain and protocol season fuzz, all before the control audit and the B6 receipt (IR-28 G12) | BD-017a, BD-024, BD-025, BD-059 | GATE-QC-PROT-01 (season fuzz), GATE-QC-SPECIMEN-01, GATE-QC-EXPO-01, GATE-QC-RECOMP-01 (Micro-Drum) |
| BD-067 | Water adjustment protocols, reservations, curing applicability, water compartments | BD-022 | GATE-RMX-WATER-01, GATE-RMX-RESV-01, GATE-MAT-WATER-01, GATE-MAT-CURE-01 |
| BD-068 | matdb claim admission and rights matrix; solver certificates; capacity measures | BD-018, BD-020 | GATE-MATDB-CLAIM-01, GATE-MATDB-LIC-01, GATE-SOLVE-CERT-01, GATE-MILL-CAP-01, GATE-KILN-SPECIES-01 (kernels) |
| BD-069 | Forecast inference and learning; physical genealogy; determinations on submittals | BD-058, BD-024, BD-068, BD-093 | GATE-FCST-SEQ-01, GATE-FCST-SIZE-01, GATE-CAL-01, GATE-LEARN-01, GATE-GEN-01 (physical), GATE-UU-01 (kernels), GATE-DETERM-01 (submittals), GATE-NUMPROF-01 |
| BD-070 | Release contracts and permission types | BD-031 | GATE-RELEASE-01, GATE-PERM-01 (verification) |
| BD-071 | R4 pack in `fconc-gym::company`; books change classes and economic boundary; Fence sign patterns; carbon types; three-valued status | BD-054, BD-062 | GATE-BOOKS-KAT-01, GATE-BOOKS-CHANGE-01, GATE-CAP-05, GATE-FENCE-03 (fixtures), GATE-CO2-02, GATE-REG-05 |
| BD-072 | Twin inference: hard pairs, identifiability on real data, reconciliation, multiple-systems simulation, no-re-buy | BD-033, BD-063 | GATE-TWIN-ER-02 (hard pairs), GATE-TWIN-IDENT-01 (real), GATE-TWIN-RECON-01, GATE-TWIN-MSE-01 (simulation), GATE-OBS-03 |
| BD-036 | **M1 exit review** | BD-017a, BD-018…BD-035, BD-064…BD-072, BD-085, BD-093, BD-098, BD-099, BD-102 | every §41.2 gate has a terminal record under §41's rule (IR-28 G01); BD-053's latest record cited. If KILL-WEDGE-SPLIT fired, the twin gates tagged "or M2" are listed at M2 and their beads close under BD-045 (the kill's disposition, not a waiver) |
| BD-037 | FC-1 at scale; Commercial desk; frozen rivals; live-bundle qualification | BD-036 | GATE-MKT-01, GATE-GYM-PX-01 (59), GATE-GYM-ROM-01, GATE-GYM-BUNDLE-01 |
| BD-038 | FC-2: raw mix, kiln campaign, silos, terminals, SCM; FC-2 balance subset | BD-036, BD-020 | GATE-SOLVE-02, GATE-SOLVE-03, GATE-RAW-01, GATE-SILO-01, GATE-TERM-01, GATE-SCM-01, GATE-SCM-02, GATE-MAT-BAL-01 (thermal KAT 11, FC-2 subset) |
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
| BD-077 | Tax lane; financial genealogy cones; company terminal, run-out and dependency cones; outbox crash against an FA double | BD-044, BD-071, BD-089 | GATE-BOOKS-TAXLANE-01, GATE-BOOKS-GENEALOGY-01 (M2), GATE-CAP-04 (M2), GATE-CAP-06 (M2), GATE-CAP-07, GATE-CRASH-01 (outbox), GATE-OUTBOX-CRASH-01 (a) |
| BD-078 | Markets: scope balances, reservations, nested demand, release auditor; carbon plans; EPD purpose | BD-037, BD-043 | GATE-MKT-03, GATE-MKT-04, GATE-MKT-05, GATE-FENCE-04, GATE-CO2-03, GATE-EPD-02 |
| BD-079 | Twin at M2: county targets, reduction tests, multiple systems on real lists, link accuracy, identity calibration; sibling suite legs | BD-042, BD-072 | GATE-TWIN-CLOSE-01 (M2 part), GATE-TWIN-COUNTY-01, GATE-TWIN-COLLAPSE-01 (fixtures), GATE-TWIN-MSE-01 (real), GATE-TWIN-ER-02, GATE-ID-CAL-01, GATE-SUITE-CONF-01 (sibling legs) |
| BD-045 | **M2 exit review** | BD-037, BD-038, BD-040…BD-044, BD-073…BD-079, BD-084, BD-086, BD-087 | every §41.3 gate has a terminal record under §41's rule (IR-28 G01); BD-053's latest record cited |
| BD-046 | FC-3 precast beds and release | BD-045 | GATE-PRE-BED-01, GATE-PRE-REL-01, GATE-KIN-ADMIT-01 |
| BD-046a | FC-5 behind the Fence: detector rows and direction controls | BD-045 | GATE-FENCE-01 (detector rows), GATE-FENCE-02 |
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
| BD-091 | Green HEAD and kept gate records: repair the sealer build and the four red checks, then `tools/head_green.py` | BD-090 | GATE-HEAD-GREEN-01, GATE-REC-KEEP-01; the sealer compiles and its own tests run (§44.2) |
| BD-092 | Forecast tape operations: `tape_due.py`, the release calendar, the miss record, and the January 2027 acts | — | GATE-TAPE-OPS-01; every January 2027 act of §44.3 done in its window or recorded as missed; OPEN-TAPE-01 and OPEN-TAPE-02 answered or their defaults recorded |
| BD-093 | Settlement and scoring for the five registered lanes that have none (USGS origin and clinker, C30, ready-mix, MSHA) | BD-092 | GATE-TAPE-SETTLE-01; `forecast_lanes.py --check` passes (§44.4) |
| BD-094 | Durable first prints: recover or record the five missing captures, then a two-volume store | — | GATE-ARCHIVE-DUR-01; a recovery or loss record for each of the five missing files; OPEN-ARCHIVE-01 answered or its default recorded (§44.5) |
| BD-095 | Real rights evidence: remove 18 placeholder digests, archive the terms, and check the real registry | — | GATE-RIGHTS-EV-01 (§44.6) |
| BD-096 | The sealer under attack while it runs: measured separation, its own clock, bounded feedback, no stalls | BD-091 | GATE-SEAL-LIVE-01; OPEN-SEAL-HOST answered or its default recorded (§44.7) |
| BD-097 | Close M0: settle the scope of each open M0 gate, reopen what regressed, and build the M0 remainders | BD-091, BD-095 | each open §41.1 gate has a written M0 remainder and that remainder is built; no M1 text is left in an M0 bead; every M0 gate bead has a kept record (§44.8) |
| BD-098 | Dispatch engines fit for scoring: one deadlock, four documented simplifications, and property tests | BD-017, BD-091 | GATE-DSP-INVAR-01; FX-DSP-FIT-01…05 fail before the change and pass after it (§44.9) |
| BD-099 | The first closed loop: a seeded day, a dispatcher interface, two policies, dollars, and a paired comparison | BD-017, BD-098 | GATE-LOOP-01; an outside process plays one day through the same interface; OPEN-LOOP-01 answered or its default recorded (§44.10) |
| BD-100 | Surfaces that tell the truth: `doctor`, release verification, ledger recovery and status text | BD-091 | each of the five items of §44.11 is repaired, with a test that failed before the repair |
| BD-102 | The first plant table: 83 active US cement facilities from the archived MSHA file, traced cell by cell, with distances | BD-095 | GATE-TWIN-TABLE-01; OPEN-TWIN-TERM answered or its default recorded (§44.13) |
| BD-101 | Independent verification of every M0 gate, with planted breaks of the real artifact | BD-091, BD-092, BD-094…BD-097, BD-100 | GATE-M0-VERIFY-01; OPEN-M0-VERIFY answered or its default recorded (§44.12) |

Beads BD-054…BD-063 are M0 work and BD-064…BD-083 are M1–M3 work. BD-084…BD-087 come from the fresh-eyes round
(IR-27): BD-085 is M1 work and the others are M2. BD-002a, BD-088 and BD-089 come from the second fresh-eyes
round (IR-28 G12): BD-002a is Week-1 work that waits only for BD-001's witness choice, BD-088 is M2–M3 work and
BD-089 is M2 work. BD-090 comes from turning this table into the issue graph (IR-29): it is early M0 work with no
dependencies, and every gate's end-to-end test writes its record through it. BD-091…BD-102 come from the reality
check of 2026-12-22 (IR-31; §44): BD-093, BD-098, BD-099 and BD-102 are M1 work and the others are M0. New beads are numbered so that
the existing ids keep their meaning; dependencies, not numbers, give the order.

## 44. The reality-check bridge (2026-12-22; IR-31)

This section says what the 2026-12-22 reality check found at commit b4231ae and defines the work that closes each
gap. Its beads are BD-091…BD-102 in §43. It adds no product scope: every item repairs, proves or connects something
§41 already promises, or keeps evidence that cannot be collected twice.

### 44.1 What the check found, and the rule it adds

- **Real and useful.** `fconc` compiles. It has 46 read-only verbs over exact calculators (mix, raw mix, acceptance,
  load limits, driver hours, economics), two dispatch replay engines and a crash-tested ledger. 392 public forecasts
  are registered, and each was witnessed before its cutoff.
- **Not built.** No `fconc-world`, `fconc-gym` or `fconc-materials` crate exists. No code generates a day of orders,
  no policy interface exists, no policy has been scored, and no plant record has been computed from real data.
- **Broken.** `fconc-sealer` calls its own functions with the wrong arguments since merge 276b06a (2026-12-13).
  `check-all` at b4231ae passes 58 of 62 checks. The four failures are in GATE-CONTRACT-01 and GATE-TICKET-LIMIT-01,
  whose beads are closed, and in GATE-OT-01. GATE-SEAL-01 passes: its check searches source text and never runs the
  sealer.
- **Decaying.** The last capture is dated 2026-12-06. Two registered targets have been published since then (PPI for
  November and StatCan ready-mix for October) and neither is archived. Five captures (1,508,229,476 bytes) are
  missing from the local store.
- **M0 is open for reasons no bead covers.** 33 of the 59 gates in §41.1 are closed. 19 open ones wait for an
  independent verification that no bead assigns. The last closure was 2026-12-04, and 77 commits have landed since
  2026-12-05.
- **Rule (IR-31).** A gate checks the artifact it names, by running it, and not a description of the artifact. A
  bead closes on a record made at a named commit, and that record is kept in the repository. A check that cannot
  fail when the real artifact is broken is not evidence. Work whose data disappears if it is late comes first.

### 44.2 A green HEAD and kept gate records (BD-091)

- **Why.** Two branches changed the sealer's `validate_identifier` and `append_transcript`. The merge kept the
  callers of one and the signatures of the other. Ten commits followed, several with partial test claims, because
  the full build was being killed for memory. On 2026-12-22 the CLI built remotely with `-j 1` in 13.5 minutes.
- **First step.** Repair the five call sites in `crates/fconc-sealer/src/lib.rs`: three `validate_identifier` calls
  need a length (128), and the `PinBound` and `CampaignClosed` entries need named JSON fields. Then run the sealer's
  own tests.
- **Second step.** Clear the four red checks and five clippy errors (`collapsible_if` in `dispatch/simulation*`).
  Fix the code, or a checker shown to be wrong; never loosen a pass rule. `fconc-cli` emits refusals 117 and 864,
  which belong to `fconc-core`; `noclaim.rs` uses module `claim`; the checker cannot read two `DischargeTerm::new`
  calls; and GATE-OT-01 counts the sealer's `UnixStream` as a network API, while §27.8 requires that socket, so name
  the exception.
- **The green record.** `tools/head_green.py` runs, one at a time through `rch`: the workspace build, all tests,
  clippy, the generated-file check, the `tools/week1` tests and `check-all`. It records the commit, worker, exit
  codes and counts.
- **It reads `rch` correctly.** `queue_timeout` means the command never ran: record `NotRun` and retry. A remote
  exit of 0 whose binary could not be copied to a Mac (RCH-E327, local exit 102) is a pass.
- **Kept records.** `check-all` writes to `target/gate-records`, which git ignores, so no terminal record survives.
  A closing gate's record goes to `archive/gate-records/<gate>/<commit>.json` with its run log, and `fconc-verify`
  recomputes it.
- **Cost control.** One full record covers every bead closed at that commit, and each milestone exit needs one. In
  between, run the crates touched and say so. No CI workflow is added.

### 44.3 Tape operations: capture, register, witness, on time (BD-092)

- **Why.** H-000 is judged at Month 24 on first prints. A first print that was not captured, or a target that was
  not registered before its cutoff, is lost for good. The tools exist; nothing says when to run them.
- **`tape_due.py`** (offline; the clock is an argument) reads the release calendars already in the lane writers, the
  capture manifest and the tapes. For each lane it prints the next act, its window and one state: `NotYetPosted`,
  `Upcoming`, `Due`, `Done` or `Missed`. It exits nonzero when an act is due within 3 days or was missed unrecorded.
- **A miss is data.** `archive/forecasts/misses.jsonl` records the lane, target, window and cause, and it is
  append-only. A missed target counts against the lane's planned n; it is never dropped in silence.
- **Calendar, UTC** (from the writers' tables; re-read the publisher's page before relying on a date):
  - PPI (lane 03): December target witnessed before 2027-01-12T13:30; capture on 2027-01-14 (New York date).
  - C30 (lane 04): capture the November print after 2027-01-04T15:00; next target witnessed before 2027-01-30T15:00.
  - Ready-mix (lane 07): capture October before 2027-01-15T13:30, when the table is revised; November target
    witnessed before 2027-01-13T13:30.
  - USGS cement (lanes 01 and 02): November target witnessed before 2027-01-14T00:00, once a September report is
    captured.
  - MSHA (lane 08): first-quarter target witnessed before 2027-04-15T00:00.
- **OPEN-TAPE-01.** The November PPI workbook was not captured on its release day. If its HTTP Last-Modified still
  reads 2026-12-15, may it settle the six registered pairs? Default: no. It stays `RetrospectiveEdition` and
  uncounted.
- **OPEN-TAPE-02.** Who runs the calendar? Default: no scheduler is installed; each session runs `tape_due.py`
  first.

### 44.4 Settlement for every registered lane (BD-093)

- **Why.** 392 rows are registered and settlement code exists for one lane, PPI, which holds 12 of them. The other
  380 rows would reach their release date with nothing able to score them.
- **Order.** The captures of §44.3 cannot wait; this code can be written later and run on the archive.
- **What each lane needs.** One module per lane (USGS, C30, StatCan, MSHA) that reads an archived first print, finds
  the registered series, and computes the outcome with the same transform the registration used. It returns
  `Resolved`, `PendingOriginalRelease`, `RetrospectiveEdition`, `Missed` or `ConflictingEditionVersions`, as the PPI
  module does.
- **Scoring.** The registered score is the weighted quantile score, for the candidate and the baseline, in exact
  decimal arithmetic. The result is a per-row loss difference. It is never a skill claim: the lanes stay
  `DescriptiveOnly` until their registered analysis (§10.7).
- **Known answers.** Each lane has a hand-computed settlement from an archived earlier month. A planted revision
  (the same file with one changed cell) must come out as `RetrospectiveEdition` or `ConflictingEditionVersions`.
- **Unavailable cells.** A suppressed, withheld or missing published value is its own outcome. It is not zero, and
  it does not remove the row from the denominator.
- **Import.** Settlements are written as JSON lines that `fconc-ledger` can import with the registrations, so the
  tape has one history. `lanes.json` is regenerated in the same change; today its `--check` fails.

### 44.5 Durable first prints (BD-094)

- **Why.** Five manifest rows point to `$BIG_SCRATCH`, a scratch directory, and none of the five files is there:
  EPA-01 (1.37 GB, all FRS facilities), EPA-16, EIA-01, EIA-02 and MSHA-02. `verify_capture.py --all` exits 8 on
  them. The plant census (BD-033) and the mill-hours re-derivation read these files.
- **Step 1: try to recover.** Search the known disks and backups for each file by digest. Then fetch each URL again.
  If the bytes match the recorded SHA-256, restore the file. If they differ, archive them as a new vintage.
- **Step 2: record the loss.** A file that cannot be matched gets a loss record: what it was, what depended on it,
  and which later vintage replaces it. The manifest row stays. A replacement is never presented as the original
  capture.
- **Step 3: a real store.** Local-only objects move to a directory that is not scratch, on two volumes, named by
  digest. The manifest names the store by a logical name, not by an environment variable that means "temporary".
- **Step 4: check it.** `tape_due.py` calls the verifier, so a missing or altered object is seen in the next session
  and not at the milestone exit. The check reads sizes every time and hashes every object at least once a month.
- **OPEN-ARCHIVE-01.** Where is the second copy? Default: a second local volume the owner names; until then the gate
  stays open. Nothing is uploaded to an outside service without the owner's decision.

### 44.6 Rights evidence that is real (BD-095)

- **Why.** `registries/sources.toml` grants rights for 19 sources. The rule is that a source without a terms digest
  has only `Access`. In the file, 12 digests are the SHA-256 of an empty string, 6 are typed patterns such as
  `a1b2c3d4…`, and 1 is empty. GATE-DATA-01 passed because its fixtures are synthetic; nothing reads the real file.
- **Step 1: remove the false evidence.** Set all 18 placeholders to empty. The rule then refuses every operation but
  `Access` for them, which is the honest state until step 2.
- **Step 2: collect the terms.** For each source, save the publisher's terms page or licence file under
  `archive/terms/<sha256>/`, with its URL and capture time. A federal work with no terms page records the statute it
  relies on (17 U.S.C. 105) and the publisher's own statement, saved the same way.
- **Step 3: read the real registry.** `check-data-rights` loads `registries/sources.toml`, resolves every digest to
  a stored file and hashes it. It refuses the digest of empty input by name, and a digest with no stored file.
- **Step 4: re-derive the grants.** Each per-operation grant cites the clause that supports it. A grant without a
  clause becomes `Unknown`.
- **Effect on work in progress.** Mirroring and analysis of public federal data continue under `Access` while step 2
  runs; publishing a derived database waits for its grant. If the owner rules differently, the ruling is recorded.

### 44.7 The sealer, attacked while it runs (BD-096)

- **Why.** No score is trustworthy unless the sealer holds. Its CONTRACT.md says openly that the operator sets
  "separated" by hand and that peers are not authenticated. GATE-SEAL-01 passes anyway: its check looks for strings
  in source files. Quotes are unlimited and each toy score comes back at once; §27.8 wants them at the deadline.
- **Separation is measured.** At start the sealer compares its own user id with the owner and mode of its secret
  directory. On each connection it reads the peer's user id from the socket. Same user, or a directory others can
  read, means `absent`. The flag is deleted. Every receipt states the measured status.
- **The sealer owns time.** Today the client supplies the simulated instant that decides whether a quote has
  expired. Expiry and deadlines move to the sealer's own clock; a test clock needs a test-only feature.
- **Feedback is limited.** In confirmation, a campaign yields nothing before it closes. In discovery, every answer
  leaks information about the hidden cases, so a policy can be fitted to them by asking often. Default: a fixed
  number of scored admissions per campaign, set before the first. The registered alternative is the Ladder rule
  (Blum and Hardt, 2015): a score is shown only when it beats the best shown score by a set step, which bounds the
  harm from many tries.
- **It stays available.** A client that connects and sends nothing is dropped after a timeout and blocks nobody.
- **The battery** starts the shipped binary and runs the M0 attacks of §27.22 from a second user account. Where a
  host has no second account, the record says `NotRun`, separation stays `absent`, and confirmation refuses 618.
- **OPEN-SEAL-HOST.** The second account needs the owner's administrator rights. Default: not created. Under that
  default this gate has no terminal record and M0 cannot close, so ask first. A Linux worker would also do.

### 44.8 Closing M0: settle each gate's scope and finish it (BD-097)

- **Why.** M0 is the plan's only priority until it closes (PM-CON-01), and it cannot close today. The remaining work
  is mostly small, but it is mixed with M1 work in the same beads, and 19 beads wait for a verifier nobody is
  assigned.
- **Step 1: settle scope.** For each open M0 gate, write the M0 remainder in one line. Move the rest to the gate's
  existing M1 leg. Text that cites M1 is in REF-01, SEAL-01, POST-01, DETERM-01, UU-01, QC-RECOMP-01,
  KILN-SPECIES-01, REG-05, REG-06, TWIN-IDENT-01, LEDGER-01 and CONS-01. No M0 requirement is dropped.
- **Step 2: finish the true M0 remainders.** These include the kill at each named publish boundary (CRASH-01), the
  compile-fail harness for units (CONS-01), a sandbox proof that egress is unreachable (OT-01 part c), a recorded
  DSR dry run (REL-DSR-01), the import of the tape into the ledger (FCST-01), and the date fields of older captures
  (DATA-02).
- **Reopen what regressed.** GATE-CONTRACT-01 and GATE-TICKET-LIMIT-01 fail at b4231ae. Their beads are reopened
  until the green record passes, and GATE-DATA-01's until §44.6 is done. A closed bead with a failing gate is a
  false record.
- **Not in this bead.** Verification by another session is §44.12. This bead ends when each M0 gate has its final
  code and its own kept record, so the verifier is given a finished thing.

### 44.9 Dispatch engines fit for scoring (BD-098)

- **Why.** Both engines follow CONTRACT.md, which was written to replay a supplied day. Scoring a policy needs more:
  it may see only what has been revealed, and one bad event must not end the day.
- **One defect** (`dispatch/simulation.rs`). Waiting loads take trucks in load-id order; the pump serves in customer
  order. After an outage one truck can take the later load and wait on site for the earlier load, which needs that
  truck, until the window closes. Traced by hand, not yet run: one truck, loads `b` then `a`, batches planned at 0
  and 15, plant closed from 0 to 20. Run it first; if both are delivered, record that and drop this item. This fix
  may land before M0 exit.
- **Four documented simplifications.** Change contract, tests and code together, or add a scoring mode.
  1. Holds may use supplied delays and outages that have not happened yet (`earliest_finish`).
  2. One fixed trip in conflict withholds all new dispatch (`replan.rs`, with a test). Keep that where occupancy is
     unknown; otherwise withhold only the pours that share the resource.
  3. Retained concrete keeps its truck for the rest of the run. Add a disposal step with a supplied time and cost.
  4. A load audit must name the exact departure microsecond. Let the engine set it; keep the reading's own window.
- **Properties that catch the whole class**, each run on 10⁴ seeded scenarios:
  - *Renaming*: changing load, truck or pour ids changes nothing but the names.
  - *No foresight*: two scenarios that agree on all that is revealed by time t give the same decisions up to t.
  - *Progress*: a run ends with every load delivered, or with a named cause. A cycle of resources each waiting for
    the next is a defect and reports the cycle.
  - *Conservation*: ordered yards = delivered + retained + unbatched, at every event.
  - *Time shift*: moving every clock by the same amount moves every result by that amount.

### 44.10 The first closed loop (BD-099)

- **Why.** The product is agents running simulated assets and being scored. No path does this end to end, and the
  plan first reaches one at BD-029, after eight other beads. This bead builds the thinnest complete path first;
  later beads widen a loop that already runs.
- **The loop.** A seed makes one `Micro-Drum-01` day (3 plants, 35 trucks, about 113 loads). A `Dispatcher` sees
  only what has been revealed and returns a decision. The engine plays the day. The economics module turns the
  result into dollars. A report compares two dispatchers over the same days.
- **Where it lives.** `fconc-world` is created and the dispatch engines move there from `fconc-core` (about 8,300
  lines), as spine §S8 already places them. The controller sits in the engine that has real durations. One engine
  remains; the finite one becomes its test oracle.
- **Two policies.** BL-C2a (nearest plant, first come first served) and BL-C3 (the rolling repair controller). An
  outside policy talks to the same interface as JSON lines over a pipe, so an agent can enter on day one.
- **Draws.** Each random number is keyed by seed, stream, entity and index, with BLAKE3. A policy that makes
  different choices still meets the same orders, traffic and pour rates, so paired differences are not noise from
  shifted draws. The report states the gain: the ratio of the unpaired to the paired variance.
- **What it may say.** Costs are supplied assumptions, listed in the report. Everything is `ToyFixture`, labelled
  discovery, with no receipt and no frozen schema (ADR-PROG-11). It reports the paired mean difference, its
  interval, the paired standard deviation and the run time per day. BD-027 uses that standard deviation to size the
  first confirmation.
- **OPEN-LOOP-01.** May this start before the M0 exit? Default: no; PM-CON-01 puts M0 first.

### 44.11 Surfaces that tell the truth (BD-100)

- **Why.** An operator or agent acts on what a command prints. These surfaces say too little, or accept too much.
- **`fconc doctor`** prints the sealer as `NotIntegrated`. That is true, since the CLI has no connection to it, and
  a test pins it. It must ask the sealer's socket and print `separated`, `absent`, `unreachable` or `not
  configured`. Until BD-096 measures separation it prints `unmeasured`, never `separated`.
- **`fconc-verify release`** requires only the gates named on its command line. With none named, a receipt with an
  empty `passed_gates` list verifies. It must read the required list from `registries/gates.toml` for the milestone
  and refuse when that list is empty. Gates on the command line may add to the list and never replace it.
- **Ledger recovery** exists only as a Rust function, `durable::recover`. After a crash an operator can preview it
  and cannot run it. Add a write verb that takes the exact checkpoint printed by the preview, and refuses any other.
- **`tools/week1/PRELEDGER.md`** still describes recording through a GitHub workflow. Workflows are forbidden and
  that one does not exist. Replace the section with the calendar procedure of §44.3.
- **Status text.** `planning/STATE.md` stops at 2026-11-29, §0 still says no code exists, and bead counts are typed
  by hand into two READMEs. A small script writes the counts from `br`, and `tools/head_green.py` fails when they
  differ.
- **Tests.** Each item has a test that fails on today's behaviour first. The doctor test runs against a live sealer
  process, not a stub.

### 44.12 Independent verification with planted breaks (BD-101)

- **Why.** 19 M0 gates wait for a verifier and no bead assigns one. At least 13 others were closed on their author's
  own run. The two gates this check opened in depth (GATE-SEAL-01's check and GATE-DATA-01) both pass while the
  thing they protect is broken, so a pass alone is weak evidence.
- **Who.** A session that wrote no part of the gate, with a different model family where one is available. Its
  session id and model go in the record beside the author's.
- **How.** From a clean copy at one commit, it runs the gate and sees it pass. Then it breaks the real artifact, not
  a fixture, and runs the gate again. The gate must fail and name the break. The verifier picks the break from the
  gate's pass rule without reading the gate's own tests, and restores the artifact afterwards.
- **What it proves.** Every gate gets at least one break. Treating the breaks as independent draws, no miss in 59
  puts the 95% upper bound on the chance that such a break escapes at 1 − 0.05^(1/59) = 4.95%. A miss reopens its
  gate, and the repaired gate gets two new breaks.
- **What it does not prove.** The bound covers breaks like the ones chosen. It does not say the pass rule is the
  right rule; that stays with the owning section.
- **OPEN-M0-VERIFY.** §41 does not say that a terminal record needs independent verification, while the beads do.
  Default: it does, for every M0 gate.

### 44.13 The first plant table (BD-102)

- **Why.** The other half of the product is a national twin of real plants. Today it holds no plant. Delivered-cost
  flows are planned for M2 (§34.3), and nothing before month 12 shows a user one real facility.
- **What is already here.** The archived MSHA `Mines.zip` lists 83 active facilities with primary SIC 324100, each
  with its own coordinates, in 34 state codes. Mill hours for the same 83 are already extracted for the MSHA
  forecast lane.
- **The table.** One row per facility: MSHA id, name, operator, state, coordinates, status, mill hours by quarter,
  and for every cell the file digest, row and capture time. `fconc twin plants` prints it, and `robot-docs` explains
  it.
- **Distances.** Straight-line distance between each pair of facilities, labelled a lower bound on road distance. No
  cost, tonnage or capacity is shown: hours are activity, not output.
- **What it says about itself.** Each row is `observed` for what MSHA publishes and `unknown` for the rest: clinker
  or grinding only, kiln count, capacity, and any terminal. The count is compared with the 91 and 84 record lists
  and the 93 clinker plants of GATE-TWIN-ER-01, and each difference is listed. None is explained away.
- **OPEN-TWIN-TERM.** Which public source lists cement terminals? None is archived. Default: the twin reports
  terminals as `Incomplete` and shows none.
- **What follows.** BD-033 resolves these rows against EPA records, once the files of §44.5 are recovered or
  replaced.

### 44.14 Gates of the bridge

- **GATE-HEAD-GREEN-01 (M0; every bead closure and milestone exit).** `tools/head_green.py` at one commit: build,
  all workspace tests, clippy, generated files and `check-all` all exit 0, with nonzero test counts for every crate
  that has tests. FX-HEAD-GREEN-01 plants the merge 276b06a sealer and must fail; a refused remote run must record
  `NotRun`.
- **GATE-REC-KEEP-01 (M0).** Every closed gate bead has a record under `archive/gate-records/` that `fconc-verify`
  recomputes from its run log. FX-REC-KEEP-01: a deleted, edited or wrong-commit record fails.
- **GATE-TAPE-OPS-01 (M0, then every month).** Over the calendar window, each lane act is `Done` inside its window
  or has a miss record; 0 unexplained gaps. FX-TAPE-OPS-01 replays 2026-12-15 with no PPI capture and must report
  `Missed`; a clock one second before and after each cutoff must give different states.
- **GATE-TAPE-SETTLE-01 (M1).** Each of the six tapes settles a hand-computed month exactly; a planted revision, a
  suppressed cell and a late capture each give their named status; 0 rows vanish between registration and
  settlement.
- **GATE-ARCHIVE-DUR-01 (M0).** Every manifest object re-hashes from its store, or has a loss record; local-only
  objects hash equal on two volumes. FX-ARCHIVE-DUR-01: one missing, one truncated and one altered object each fail.
- **GATE-RIGHTS-EV-01 (M0).** Every non-empty terms digest in the real registry resolves to a stored file with that
  hash, and every grant cites a clause. FX-RIGHTS-EV-01: the digest of empty input, a patterned digest and a missing
  file are each refused, and the registry as it stood at b4231ae fails.
- **GATE-SEAL-LIVE-01 (M0).** The shipped sealer binary, running, resists every M0 attack of §27.22 from a second
  user account: 0 successes. FX-SEAL-LIVE-01: started as the same user, or with a readable secret directory, it
  reports `absent` and confirmation refuses 618; an idle client does not delay another by more than the timeout.
- **GATE-M0-VERIFY-01 (M0).** Every §41.1 gate has a verification by a session that did not write it, from a clean
  checkout, with one pass and one failure on a planted break of the real artifact; survivors and the bound are
  reported.
- **GATE-DSP-INVAR-01 (M1).** The five properties of §44.9 hold on 10⁴ seeded scenarios each, and FX-DSP-FIT-01…05,
  one per item listed there, fail at b4231ae and pass after the change.
- **GATE-LOOP-01 (M1).** Two policies play the same 200 seeded days; a rerun is byte-identical; a policy compared
  with itself gives a difference of exactly 0 on every day; changing one policy's choices changes no exogenous draw;
  the dollar total of each day reconciles to its event log with zero residual.
- **GATE-TWIN-TABLE-01 (M1).** The table rebuilds byte-identically from the archived file; every cell traces to a
  file row; 83 rows; every distance equals an independent computation to 1 m. FX-TWIN-TABLE-01: a swapped coordinate
  pair, a duplicated id and a row whose status is not Active are each caught.

```PART-REGISTERS
GATE-MS-DAG-01 | M0, every PR: §41 generated from the registry; every gate's crates, maturity, data clock and upstream capability available by its milestone (IR-21) | §41
GATE-HEAD-GREEN-01 | M0, then every bead closure and exit: build, all tests, clippy, generated files and check-all exit 0 at one commit | §44.14
GATE-REC-KEEP-01 | M0: every closed gate bead has a kept record that recomputes from its run log | §44.14
GATE-TAPE-OPS-01 | M0, then monthly: every lane act done in its window or recorded as missed; 0 unexplained gaps | §44.14
GATE-TAPE-SETTLE-01 | M1: six tapes settle a hand-computed month exactly; revisions, suppressed cells and late captures named | §44.14
GATE-ARCHIVE-DUR-01 | M0: every captured object re-hashes from its store or has a loss record; local objects on two volumes | §44.14
GATE-RIGHTS-EV-01 | M0: every terms digest in the real registry resolves to a stored file; every grant cites a clause | §44.14
GATE-SEAL-LIVE-01 | M0: the running sealer resists the M0 attacks from a second user account; separation is measured | §44.14
GATE-M0-VERIFY-01 | M0: each M0 gate verified by a session that did not write it, with a planted break that must fail | §44.14
GATE-DSP-INVAR-01 | M1: renaming, no foresight, progress, conservation and time shift hold on 10⁴ seeded scenarios each | §44.14
GATE-LOOP-01 | M1: two policies play 200 seeded days end to end; byte-identical rerun; self-comparison exactly 0 | §44.14
GATE-TWIN-TABLE-01 | M1: 83 facilities rebuilt byte-identically from the archived file, every cell traced, distances to 1 m | §44.14
FX-TWIN-TABLE-01 | swapped coordinates, a duplicated id and a non-Active row are each caught | §44.14
OPEN-TWIN-TERM | which public source lists cement terminals? default: none shown; terminals reported Incomplete | §44.13
FX-HEAD-GREEN-01 | the merge 276b06a sealer fails the green check; a remote refusal records NotRun | §44.14
FX-REC-KEEP-01 | a deleted, edited or wrong-commit gate record fails | §44.14
FX-TAPE-OPS-01 | 2026-12-15 with no PPI capture reports Missed; one second either side of each cutoff differs | §44.14
FX-ARCHIVE-DUR-01 | one missing, one truncated and one altered object each fail | §44.14
FX-RIGHTS-EV-01 | digest of empty input, patterned digest and missing terms file refused; the b4231ae registry fails | §44.14
FX-SEAL-LIVE-01 | same user or readable secret directory reports absent and refuses 618; an idle client delays no other | §44.14
FX-DSP-FIT-01 | after an outage, two loads on one truck whose ids sort against customer order are both delivered | §44.9
FX-DSP-FIT-02 | a delay or outage not yet revealed does not change a hold decision | §44.9
FX-DSP-FIT-03 | one fixed trip in conflict withholds only the pours that share its resource | §44.9
FX-DSP-FIT-04 | a truck returning with concrete disposes of it and is available again | §44.9
FX-DSP-FIT-05 | the engine sets the audit decision time; a reading inside its validity window counts | §44.9
OPEN-TAPE-01 | may a PPI workbook captured late but last modified on release day settle its pairs? default: no | §44.3
OPEN-TAPE-02 | who runs the release calendar? default: no scheduler; each session runs tape_due.py first | §44.3
OPEN-ARCHIVE-01 | where is the second copy of local-only captures? default: a second local volume the owner names | §44.5
OPEN-SEAL-HOST | may a second OS account be created for the sealer? default: not created; confirmation refuses 618 | §44.7
OPEN-LOOP-01 | may the first closed loop start before the M0 exit? default: no | §44.10
OPEN-M0-VERIFY | does an M0 terminal record need independent verification? default: yes, every M0 gate | §44.12
FX-MS-DAG-01 | the three pre-GPR unsatisfiable edges (M0 sealer, M0 ledger projection, M1 matdb worker), the six fresh-eyes edges (IR-27) and the FA-at-M2 edge (IR-28 G06) each refuse | §41
```
