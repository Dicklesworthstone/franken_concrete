# R2-B · Lens B: types, wire, CLI and refusals

**Scope.** I read the brief, the IR rows in P01 §0.6 (IR-08, IR-09, IR-12, IR-21 to IR-27 in full), `DISPOSITION_FE.md`, the
F26 row of `VERIFY_FE.md` and L-26 in `LEAD_RULINGS.md`. In the parts I read:
- spine §S8, §S9 and §S10;
- P2 §7.4, §8.3–§8.8, §9.5, §10.4, §11.3–§11.7 and §12.2–§12.5;
- P3A §13.4, §14.5, §16.4 and §17.4;
- P3B §19.12–§19.14, §20.10–§20.12 and §21.6–§21.8;
- P3C §22.4, §23.4, §24.4–§24.9, §25.4 and §26.6–§26.8;
- P4 §27.4, §27.19–§27.21, §28.5–§28.8 and §28.13–§28.15, and all of §29;
- P5A §30.6, §30.7, all of §31 and §35.3–§35.7;
- P5B §33.4, §33.6–§33.8, §34.4, §34.6 and §34.8;
- App H.7 and App I.

I ran `xref.py` (0 undefined refusal codes; its 49 ids and 7 § refs are the known ones), `ms_check.py` (217/215, the
two known outside §41, the two known mismatches) and `post_checks.py` (17 scripts exit 0, 10 pinned digests match). I
also wrote my own read-only `python3 -I` helpers. They live in the session scratchpad, outside the repository, and
nothing in the repository changed. The helpers parse every `PART-REGISTERS` block: 1,999 ids, none duplicated, and
424 `FCONC-REF` codes. They then compare each code's name and exit across the register, the owning tables and the prose;
check every cross-part "Pn's NNN" attribution against the register owner; list every Rust `struct`/`enum` definition
(379 types; 4 defined twice); and list every `fconc …` verb mention.

**Checked and clean:**
- Every cited refusal code exists, including bare-number citations.
- 252, 810, 811, 815 and 174 are never emitted; they appear only as withdrawn rows and history notes.
- Codes 253, 275 and 548 share exit 3 (F09).
- For all 341 codes whose exit is stated anywhere, the register, the owning tables and the prose agree, and refusal
  names agree everywhere.
- All 60-odd cross-part attributions name the right owner.
- The F06, F07 and F21 verb milestones match §41.
- The MCP exclusions agree across §27.20, §28.14 and §29.8.
- FX-ENV-EX-01's arithmetic holds: 5,400 − 4,500 − 120 = 780 < 900.

---

### R2B-01 · high · CONFIRMED · FX-ENV-EX-01 serializes `limit_source` externally tagged, against F26 and its own type
- Where: plan_parts/P4.md:1807 (plan:10069); type at P4.md:1397–1398 (plan:9659); F26 at P01_lead.md:168 (plan:276);
  fixture rule at P4.md:1867–1868; envelope field list at P4.md:1477
- Quote: `"limit_source":{"contract":"ORD-…"}` against `pub enum LimitSource { Contract { order: OrderId }, Spec { spec:
  SpecRef }, Statute { cite: CiteRef }, Scenario { evidence: EvidenceClass } /* Sim only */ }`. F26: "an enum with any
  fielded variant is tagged by `kind` in every variant"; and "FX-ENV-EX-01 is generated from `fconc-core` types and
  decoded at M0 in GATE-SPEC-EXEC-01".
- Problem: every `LimitSource` variant has fields, so F26 requires `{"kind":"Contract","order":"ORD-…"}`. The printed
  fixture instead uses the variant name as a lower-case key and drops the field name `order`. The fixture is the one
  agents copy (ADR-GUARD-06's own rationale), and GATE-SPEC-EXEC-01 and GATE-ENV-01 decode it at M0. Either the
  generated fixture differs from the printed one, or the codec breaks F26. The verification round marked F26 closed
  after checking only `calibration` (VERIFY_FE.md:49). A second instance is PLAUSIBLE: `"charge_rule":"transcript:tok-…"`
  (P4.md:1804) is a colon-encoded string. If `charge_rule` is a `LatencyRule` (P4.md:1400, all variants fielded), it
  should be tagged, with its `u64` fields as decimal strings.
- Fix (P4 §29.5): print `"limit_source":{"kind":"Contract","order":"ORD-…"}`. Either name `charge_rule`'s type as a
  reference id, or print the tagged `LatencyRule`. Add an untagged `limit_source` to the fixture's
  must-fail-to-decode list.

### R2B-02 · high · CONFIRMED · P5B's data-lane and twin envelope contracts break FMT-ENV-1's one-location rule
- Where: plan_parts/P5B.md:384–388 (plan:11778–11782); P5B.md:1052–1056 (plan:12446–12450); against P01_lead.md:167
  (IR-26 L1), P2.md:1291–1292 and 1346–1348, and P4.md:1855–1860 and 1872–1881
- Quote: "Every data-lane read and forecast verb returns `FMT-ENV-1` with the eight hard-false flags ZST (`§S13.2`),
  `evidence_class`, `knowledge_state`, `obligations` …, `conf`, `snapshot_digests[]`, `warnings[]` …, typed `refusal
  { code, exit, fix }` when blocked". §34.8 has the same pattern: "`evidence_class`, the three identifiability fields
  …, `obligations`, `conf`, `posterior_digest`, `warnings[]` (including `GHGRP_AT_RISK`, …)".
- Problem: IR-26 L1 holds `exit` at top level only, and P2 says "a generated `refusal` block that also carries `exit` …
  fails to decode". The refusal body is `code, name, fix_cmd, also_failed` plus F25's `RefusalExplanation`, with no
  field named `fix`. P4 §29.5 lists the lane fields exactly: `obligations`, `conf`, the three identifiability fields
  and `warnings[]`. It has no top-level `evidence_class`, `knowledge_state`, `snapshot_digests` or `posterior_digest`.
  Evidence class and states live only at `epistemic.weakest_class` and `epistemic.states`. P4's warning list and P5B
  §33.8's own rule ("`AT_RISK` reports `SourceLifecycle::AtRisk`") also have no `GHGRP_AT_RISK`. These are the M0
  Day-1 verbs (`forecast register|lanes|score`, `mirror *`). A lane implementer who follows §33.8 builds envelopes that
  FX-ENV-EPI-01's corrupted-variant rule rejects.
- Fix (P5B §33.8, §34.8): cite P4 §29.5's envelope and lane-field list instead of restating it. Move
  `snapshot_digests` and `posterior_digest` into `data`. Delete the top-level `evidence_class` and `knowledge_state`,
  and write the refusal as P2's `RefusalBody` plus `RefusalExplanation`. Either register `GHGRP_AT_RISK` in P4's list
  and `warnings.toml`, or use `AT_RISK`.

### R2B-03 · high · CONFIRMED · Receipt and `CertScope` live in `fconc-gym`, which the M0 sealer, `fconc-verify`, `fconc-world` and `fconc-core` cannot depend on
- Where: plan_parts/P4.md:173, 208–220 (plan:8435, 8469–8481); P5A.md:574, 587–588, 596, 612–617 (plan:10856,
  10878, 10894–10899); P3A.md:125–126 and 522–523 (plan:2617, 3013–3014); P4.md:1391 and 1418–1420 (plan:9682)
- Quote: "// DESIGN: fconc-gym (M1); sealer-only fields live in fconc-sealer and never cross its socket", above `pub
  enum CertScope …`, `pub enum Disposition …`, `pub enum DeterminismClaim …` and `pub struct Receipt { … scope:
  CertScope, … }     // FMT-RECEIPT-1`. Against "`fconc-verify` on core, ledger and wire" and "`fconc-sealer` on core,
  wire and ledger from M0 … at M0 it reaches them only through the DI traits in `fconc-core`". Also "The M0 sealer
  runs GATE-SEAL-01 and emits golden receipts" and "`fconc-world` on core, materials and solve. `fconc-gym` on core,
  ledger, world, solve and materials".
- Problem:
  - The receipt is the M0 artifact. The M0 sealer emits golden receipts (sealer AP at M0 for "receipts"), GATE-PROV-01
    and GATE-SEAL-01 read them at M0, and `fconc-verify` re-checks them from M0.
  - Its types are homed in a crate that the sealer may not depend on until M1 and that `fconc-verify` may never
    depend on.
  - `fconc-world::kiln` also carries `scope: CertScope` in `RawMixPlan` and `CampaignPlan`, which would make world
    depend on gym, a cycle, because gym depends on world.
  - `LadderEvidence { … coverage: CertScope /* §27.4 */ … }` sits in the block headed "fconc-core::authz (M0–M1)", and
    `fconc-core` "depends on std only". The `LadderEvidence` sub-block has no crate header of its own (P4.md:1409), so
    that one instance is PLAUSIBLE.
  - Following the plan, an implementer cannot compile the M0 receipt path under `xtask check-layers`.
- Fix (P4 §27.4, with P5A §31.4): home `Receipt`, `CertScope`, `Disposition`, `DeterminismClaim` and their id types in
  `fconc-core`, for example a `receipt` module beside `econ`, or in `fconc-wire`. Leave only the scoring logic in
  `fconc-gym`. Add the module to spine §S8.

### R2B-04 · high · CONFIRMED · `DischargeTerm` is homed in the M1 world crate but embedded in the M0 wire record and gated at M0
- Where: plan_parts/P2.md:780, 789 (plan:1483, 1492); P3B.md:944–948 (plan:5039); P01_lead.md:150 (IR-09); P5A.md:612;
  P2.md:860 (plan:1563); P7_lead.md:213; P5A.md:590
- Quote: in `LoadEvent` (FMT-LOADEV-1): "`Ticketed { ticket: TicketId, rev: u16, mix_version: MixVersionId, discharge:
  DischargeTerm /* no default */ }`". "P3B owns `DischargeTerm` (A-04)", whose block is headed "// fconc-world::rmx
  (M1); exchange shapes in fconc-wire::records". IR-09 places FMT-LOADEV-1 in `fconc-wire::records`. "`fconc-wire` on
  core." "**GATE-TICKET-LIMIT-01** (M0). Static check: no code path constructs a default `DischargeTerm`."
- Problem: a `fconc-wire` type cannot name a `fconc-world` type under the dependency law. The M0 gate and its bead
  (BD-007, "Ticket/ID spine with a `DischargeTerm` that has no default", M0) need the type at M0. At M0, `fconc-world`
  is only "DI: traits in core; TF: toy kernels as sealer fixture data". IR-12 solved the same problem for acceptance
  arithmetic by moving it into `fconc-core::acceptance`, but `DischargeTerm` got no such move. In the same enum,
  `Returned { mass: Mass, reason: ReturnReason, disposition: Disposition }` names `Disposition`. The plan's only type
  of that name is the gym's receipt disposition (P4.md:214: `Promote, Refuse, Inconclusive(Why), …`), so the wire
  record would also depend on gym, and with the wrong meaning. P3C already has `LoadDisposition` (P3C.md:234).
- Fix (P3B §19.12 and P2 §9.5): move `DischargeTerm`, `TermSource` and `ClockAnchor` to `fconc-core`, for example
  `fconc-core::ids` or a new `conduct` module, and keep the conduct logic in `fconc-world::rmx`. Rename the return
  field's type to a return-specific enum, such as P3C's `LoadDisposition` or a new `ReturnDisposition`.

### R2B-05 · high · CONFIRMED · GATE-ENV-01 says exit 9 occurs only with 315, contradicting FX-REF-EFFECT-01 and refusal 508
- Where: plan_parts/P4.md:1972 (plan:10235); P2.md:1449–1452 (plan:2153–2154); P2.md:1268–1272; P5A.md:1462
  (plan:13048)
- Quote: GATE-ENV-01: "exit 9 appears only with 315 and effect state `unknown`". GATE-REF-01: "exit 9 occurs exactly
  for `EffectUnknown` … FX-REF-EFFECT-01: a send that times out exits 9; an exact retry of that occurrence while it is
  unknown exits 9 with 315". P5A: "| FCONC-REF-508 | FaExitUntranslated | 9 | an (exit, FA-REF) pair outside the
  pinned tables, a signal or a timeout |".
- Problem: P2 ADR-GUARD-03 and FX-REF-EFFECT-01 require a timed-out first send to exit 9 without 315, because 315 means
  "Resend refused", and the FA bridge's 508 exits 9. GATE-ENV-01's pass rule is a validator rule ("on every path").
  Implemented as written, it rejects the M2 Sim-outbox timeout that GATE-EFFECT-01-CONC must produce and the M3
  bridge's 508. Otherwise it pushes an implementer to stamp 315 on a first send, which is wrong.
- Fix (P4 §29.9): restate GATE-ENV-01 as P2 does: "exit 9 appears exactly when `effect_state` is `unknown` (a timed-out
  send, 315 on an exact retry, or 508)".

### R2B-06 · medium · CONFIRMED · F26 does not say how a tuple variant's payload is written, and many wire enums use tuple variants
- Where: plan_parts/P01_lead.md:168 (F26); P2.md:168–170, 187, 215, 1308 (plan:871, 890, 918); P5B.md:187, 840–842
  (plan:11581, 12235–12236); P4.md:1411 (plan:9673)
- Quote: F26: "an enum with any fielded variant is tagged by `kind` in every variant (`{"kind":"NotAssessed"}`)".
  Tuple variants in wire types include `KnowledgeState { …, NotObservable(NotObsWhy), Redacted(RedactWhy),
  Indeterminate(IndetWhy), … }`, which is in `Epistemic.states`, and `DeterminationRef { Model(ModelAssessmentRef),
  External(ExternalDeterminationRef) }`, which is in `Epistemic.determinations`. Others are `Compartment {
  Tenant(TenantId), Firm(FirmId), … }` (in the top-level `conf`), `Right { …, GrantedWith(BTreeSet<Obligation>), … }`
  (in `obligations`), `EmpiricalCalibration { …, Calibrated(CalibrationReportRef), Miscalibrated(…) }` and
  `AutonomyRung { L0, L1(L1Step), … }`.
- Problem: the rule and its two examples cover a unit variant (`NotAssessed`) and a struct variant (`FlipMargin`, whose
  named fields sit beside `kind`). A tuple variant has no field name to place beside `kind`, and its payload is often
  a scalar, an enum or a set: an id, `NotObsWhy`, `L1Step` or `BTreeSet<Obligation>`. Serde's internal tagging cannot
  represent such a newtype variant. The codec owner must therefore pick a content key (`"value"`, `"0"`) or reshape
  the types, and GATE-SPEC-EXEC-01, GATE-PARITY-01 (byte for byte) and the MCP schemas all depend on that choice.
- Fix (P01 IR-27 F26 and P2 ADR-GUARD-06): add one sentence. For example: "a tuple variant writes its single payload
  under `value` (`{"kind":"Tenant","value":"…"}`); multi-field tuple variants are not permitted on the wire". Add one
  such case to FX-ENV-EPI-01.

### R2B-07 · medium · CONFIRMED · No part defines the FMT-ENV-1 top-level struct; P2 and P4 each defer to the other
- Where: plan_parts/P4.md:1883 (plan:10146); P2.md:1314–1316 (plan:2018); P4.md:1802–1824 (plan:10064–); P4.md:1854–1855;
  P01_lead.md:167 (L1)
- Quote: P4: "Key order, computed fields and types are fixed by P2's envelope section; this part fixes the agency,
  clock, perishability, gym (§27.21) and refusal blocks." P2: "// FMT-ENV-1 top level (P4 §29.5 owns the envelope):
  world{kind, ..}, exit, effect_state, refusal: Option<RefusalBody>, next_actions: …, receipts, epistemic: Epistemic."
- Problem: P2 gives only a comment, and it lists seven keys. The fixture that is "generated from" the structs has 14:
  `v`, `contract_version`, `verb`, `status`, `exit`, `world`, `anchor`, `data`, `epistemic`, `effect_state`,
  `refusal`, `next_actions`, `receipts` and `x-fconc-untrusted`. No struct or type exists for `anchor` (with
  `freshness`, `stale_parents`), `status`, `verb`, `contract_version` or `data`. The comment's order also differs from
  the fixture's: P2 puts `world` before `exit` and `epistemic` last. GATE-ENV-01 requires byte-identical `triage` and
  `capabilities`, and GATE-PARITY-01 requires byte-identical CLI and MCP envelopes. An implementer therefore needs one
  normative top-level struct with its key order, which IR-22 also requires.
- Fix (P4 §29.5, which owns the envelope): add `pub struct Envelope { v, contract_version, verb, status, exit, world,
  anchor, data, epistemic, effect_state, refusal, next_actions, receipts, x_fconc_untrusted }` in wire order, with
  `Anchor` and `World`/`Clock` types. P2 cites it.

### R2B-08 · medium · CONFIRMED · The receipt struct has no `AgentProvenance`, which IR-13, P5A and GATE-PROV-01 require
- Where: plan_parts/P4.md:181, 183, 196, 216–220 (plan:8442, 8477–8481); P4.md:2235 (plan:15708); P5A.md:315–316
  (plan:10598), 417, 1748 (plan:13559); spine §S6 (PLAN_SPINE.md:140)
- Quote: `pub struct Receipt { request: RequestDigest, index: u32, disposition: Disposition, alpha_spent: f64, family:
  FamilyDigest, det: DeterminismClaim, scope: CertScope, estimator: EstimatorId, exposures: …, pv: …, failure: …,
  transcript_head: Digest32, sealer: SealerAttestation }     // FMT-RECEIPT-1`. Against "The sealer stamps both into
  the receipt (FMT-RECEIPT-1)" and "GATE-PROV-01 | M0: every golden receipt carries both provenance records".
- Problem: FMT-RECEIPT-1, both as the struct and as the register row "request, disposition, α, family, CertScope,
  estimator, PV parts, FailureClass", has no provenance field. `ConfirmationRequest` has one `provenance:
  AgentProvenance`, but runner and author are two records (P5A's envelope `provenance{runner, authors}`).
  `PolicyArtifact` and `AgentBundle` carry `family: AuthorFamily`, a type defined nowhere, where P5A says every
  `PolicyArtifact` carries its author's `AgentProvenance`, and P4's `ConfigArtifact` (P4.md:1500) has none. A receipt
  built from P4's struct fails GATE-PROV-01 at M0.
- Fix (P4 §27.4 and the FMT-RECEIPT-1 row): add `runner: AgentProvenance` and `authors: Vec<AgentProvenance>` to
  `Receipt`, and a runner/authors pair to `ConfirmationRequest`. Replace `family: AuthorFamily` with `provenance:
  AgentProvenance` on `PolicyArtifact` and `AgentBundle`, and add it to `ConfigArtifact`.

### R2B-09 · medium · CONFIRMED (first two) / PLAUSIBLE (third) · Three more type homes break the dependency law
- Where: plan_parts/P3A.md:110, 114–115, 522 (plan:2606, 3013); P2.md:1589, 1595 (plan:2299); P5A.md:1345, 1355
  (plan:12931, 12941); P5B.md:173, 230 (plan:11624); P5A.md:613, 615 (plan:10895, 10897)
- Quote: in `fconc-world::kiln`: "`KilnFeedNode { …, owner: SeamOwnership /* P5A §35.5 */ …}`" and "`CampaignPlan { …,
  cert: Certificate, …}`". P2 §12.4 is headed "Types (DESIGN; `fconc-ledger`)" and defines `pub struct Certificate`.
  P5A §35.4 places `pub struct SeamOwnership` after "// fconc-runtime::fa_bridge (ADR-FAB-05, -06)". P5B:
  "`spdx_or_terms` … checked by fconc-materials::licence_screen", over `rights: SourceRights`, with "Types live in
  `fconc-wire::exchange`". The law says "`fconc-world` on core, materials and solve" and "`fconc-materials` on core
  and ledger".
- Problem:
  - World cannot name a ledger `Certificate` without a world→ledger edge.
  - `SeamOwnership`, read literally, is homed in the shell (`fconc-runtime`), and "A core crate never depends on a
    shell crate" (ADR-ATLAS-01). Read as `fconc-wire::agg`, it needs a world→wire edge the law does not list.
  - `licence_screen` reading `SourceRights` and `Right` needs a materials→wire edge that is not listed, unless ledger
    re-exports them. That is why this instance is PLAUSIBLE.
  - Under `xtask check-layers`, each of these fails or needs an unstated edge.
- Fix (P5A §31.4, with P3A §13.4/§14.5 and P5A §35.4): give `SeamOwnership` its own `// fconc-wire::agg` header. Either
  add world→ledger and world→wire, and materials→wire, edges to the law, or move the shared types to `fconc-core`.

### R2B-10 · medium · CONFIRMED · `Certificate` names two different types, and P3A's campaign statuses conflict with `SolveOutcome`
- Where: plan_parts/P2.md:1595–1597 (plan:2299); P3A.md:522–524, 543–544 (plan:3013, 3034); P5A.md:612–614, 658–667,
  776
- Quote: P2 (FMT-CERT-1, `fconc-ledger`): "`pub struct Certificate { pub inputs: Vec<CasRef>, pub kernel: KernelId, pub
  ctl: KernelCtlDigest, pub determinism: …, pub numeric_profile: Digest32, pub outputs: Vec<CasRef>, pub anchor:
  AnchorRef }`". P3A: "`Certificate` follows B4: gap = max(0, replayed feasible cost − proven lower bound), status
  `Feasible`, `CertifiedInfeasible` or `Indeterminate`." P5A: "Certificate types live in `fconc-core`", with
  `SolveOutcome { Optimal, Feasible, Infeasible, Unbounded, NoFeasibleFound, BudgetExhausted, Unknown, Refused }` and,
  for the KILL-DECOMP fallback, "`CertLevel::VerifiedGap{gap}`".
- Problem: `CampaignPlan.cert: Certificate` would resolve to the ledger's replay certificate, while the prose describes
  a solver gap certificate with three statuses. Those statuses (`CertifiedInfeasible`, `Indeterminate`) are not
  `SolveOutcome` variants, and P5A requires that a negative outcome without a certificate is "never 'infeasible'".
  GATE-SOLVE-02 judges FC-2 campaign plans by gap, so the campaign plan's outcome type decides what the gate reads.
- Fix (P3A §14.5): replace `cert: Certificate` and its B4 paragraph with `outcome: SolveOutcome<CampaignSchedule>`
  (P5A §31.6) plus the ledger `CertificateRef` for replay, and drop the three-status list.

### R2B-11 · medium · CONFIRMED · Three CO₂-origin enums with different variant names, compared for equality across types
- Where: plan_parts/P2.md:585–587 (plan:1288–1290); P3A.md:429–430, 459–464, 527 (plan:3018); P3C.md:988–992
  (plan:7179–7182)
- Quote: P2 `Co2Basis` origin is "`Process{RawCarbonate | RawOrganic}`, `FossilFuel`, `BiogenicFuel`,
  `PurchasedElectricity`, or `Mixed`". P3A has `pub enum CarbonOrigin { RawCarbonate, RawOrganic, FossilFuel,
  BiogenicFuel, Mixed(Vec<(OriginId, Ratio)>) }`. P3C has `pub enum Origin { Calcination /* P2 Process{RawCarbonate}
  */, RawOrganic …, FossilFuel, BiogenicFuel, ElectricityIndirect /* P2 PurchasedElectricity */, Unknown }` and
  `SpeciesMass { …, origin: Origin /* == basis.origin, else P2 161 */, …, basis: Co2Basis … }`.
- Problem: one concept has three types and two spellings of two variants. P3C's `Unknown` has no P2 counterpart, so a
  `SpeciesMass` with `Unknown` origin can never equal its basis and always refuses 161, which no text says is
  intended. "`== basis.origin`" between two different enums needs a mapping table that no part states in one place;
  P3A's export prose carries part of it. GATE-CO2-02 and GATE-KILN-SPECIES-01 test exactly this boundary.
- Fix (P3C §24.4, with P2 ADR-UNIT-10): make `SpeciesMass.origin` P2's `Co2Basis` origin type in `fconc-core::units`.
  Delete `Origin`, or declare it an alias. Either add an explicit `Unknown` to P2's enum or state that unknown origin
  refuses 161.

### R2B-12 · medium · CONFIRMED (company) / PLAUSIBLE (capital) · The gen-verbs maturity rule rules out verbs the plan needs, and some fix verbs point at M4 crates
- Where: plan_parts/P5A.md:584–594, 609 (plan:10891); P5B.md:355 (plan:11749); P5A.md:722; P7_lead.md (plan:13985, the M0
  deliverable); P3C.md:1943, 1947 (plan:8134, 8138); P3C.md:1060, 1074, 1482 (plan:7251, 7265, 7673); P3C.md:1128–1143
- Quote: "A verb is generated only for a crate that is AP at the current milestone (`gen-verbs`)." The maturity table
  lists `fconc-verify` as "IV" at M0 and M1, has no row for `fconc-ledger`, `fconc-wire`, `fconc-runtime`, `fconc-cli`
  or `fconc-mirror`, and lists `fconc-gym::company` as "TF … (IV M3; AP M4)".
- Problem:
  - The M0 deliverable verbs ("`fconc doctor`, `fconc robot-docs` and `fconc forecast lanes`") come from crates with
    no maturity row.
  - `fconc mirror verify` is described as "std-only offline check (`fconc-verify`)", and `fconc solve verify` is
    `fconc-verify`'s re-check. `fconc-verify` never reaches AP, so neither verb can be generated.
  - The M1–M3 company module emits 438 and 774, whose `fix_cmd`s are `fconc company por deps <id>` and `fconc company
    boundary`. Both verbs are absent until M4, yet GATE-ENV-01 requires "every `fix_cmd` runs for its receiving role".
  - PLAUSIBLE: refusals 143, 159 and 761 serve the M2 gates GATE-CO2-03 and GATE-INC-01, with fixes `fconc capital
    stagegate|share`. The `capital` cluster's natural home, `fconc-capital`, is M4, and no part says which crate
    generates these verbs at M2.
- Fix (P5A §31.4): give every crate a maturity row. Change the rule to "a verb is generated when its backing module
  reaches the maturity its `release_contract` names", which allows IV for read-only verify verbs. In P3C §24.7 and
  §26.7, tag each verb with its milestone and backing module. A fix whose verb ships later carries `fix_cmd: null`
  and its `fix_hint`, as P4 §27.20 already prescribes.

### R2B-13 · medium · PLAUSIBLE · P4 moves `fconc-core::econ` into `fconc-gym::score` at M1, against the spine and the econ types' other users
- Where: plan_parts/P4.md:405 (plan:8666); PLAN_SPINE.md:368 (§S8 row 1); P3C.md:1685 (plan:7876); P3C.md:250
  (plan:6441); P3B.md:1645
- Quote: "// DESIGN: fconc-core::econ (M0: pure arithmetic and toy fixtures) → fconc-gym::score (M1). Values are
  sealer-only." The spine row lists "`econ` (IR-14 cash, exposure, valuation and estimator types; M0 toy fixtures)"
  with no arrow. P3C: "GATE-CAP-05 (M1) runs in `fconc-core::econ` instead".
- Problem: in §S8, "→" means the module's future crate (ADR-ATLAS-02). Read that way, `CashFlow`, `Exposure`,
  `ContingentValuation` and `EconomicBoundary` would move into gym at M1. They would then be unreachable from
  `fconc-world::market` (`ReservationTerms.fee_class: CashClass`), `fconc-world::quality` (`QualityCase.exposure:
  ExposureId`), `fconc-ledger` and `fconc-verify`, and P3C still runs an M1 gate in `fconc-core::econ`. If the arrow
  means only that M1 scoring code lives in gym, the notation misleads.
- Fix (P4 §27.9): reword the header to "`fconc-core::econ` (types; M0 toy fixtures); the M1 scoring that uses them is
  in `fconc-gym::score`".

### R2B-14 · low · PLAUSIBLE · P5A's `fa{}` envelope block duplicates fields once F26 tags `state`
- Where: plan_parts/P5A.md:1444–1446 (plan:13031); P5A.md:1346–1351 (plan:12932–12935); P01_lead.md:167 (L1)
- Quote: "`fa{intent_key, state ∈ Prepared|Staged|Committed|Submitted|Posted|Refused|Unknown|Reconciled, fa_exit,
  fa_ref, commit_state, retry, books, fc_exit}`", with `OutboxState { …, Submitted { attempt, request_digest }, Posted
  { fa_ref: String }, Refused { fa_code: String }, …, Reconciled { … } }`.
- Problem: if `state` is the fielded `OutboxState`, F26 tags it, and `fa_ref` then appears in both `state` and
  `fa.fa_ref`. `fa_code` would appear in `state` and in `books` (`FaOutcome::LawRefusal{fa_code, cell}`), and
  `fc_exit` repeats the top-level `exit`, all of which L1 rejects. If `state` is meant as a bare name, it needs a
  fieldless kind type, as C2 did with `EvidenceClassKind`.
- Fix (P5A §35.7): declare `state: OutboxStateKind` (fieldless) and drop `fc_exit` from the single-intent envelope, or
  keep the tagged `state` and drop the sibling copies.

### R2B-15 · low · CONFIRMED · Four enums are defined twice
- Where: plan_parts/P3C.md:1407 (plan:7598) and P4.md:406; P2.md:1603 (plan:2307) and P3C.md:985; P3C.md:273
  (plan:6464) and P4.md:186 (plan:8447); P2.md:1609 (plan:2313) and P5A.md:1346 (plan:12932)
- Quote: "`pub enum CashClass { … }  // IR-14; P4 §27.12 owns the spec`" (in the `fconc-ledger::journal` block) beside
  P4's identical `fconc-core::econ` definition. `CarbonState` appears in P2's `fconc-ledger` block, which says "the same
  variants as P3C §24.4's", and again in P3C's `fconc-materials::carbon`. `MarketMode` appears twice in `fconc-gym`
  with different comments. P2's `OutboxState { Pending, Sent, Acked { receipt: CasRef }, Unknown }` and P5A's
  eight-state `OutboxState` share one name.
- Problem: two definitions make two distinct Rust types. For example, `ReservationTerms.fee_class` cannot say which
  `CashClass` it means. The `OutboxState` pair is mapped in prose (ADR-FAB-06), but it shares a name across crates that
  `fconc-runtime` imports together.
- Fix: keep one definition each. `CashClass` stays in P4's `fconc-core::econ`, and `CarbonState` in `fconc-ledger`
  (materials depends on ledger). Delete P3C's second `MarketMode`, and rename P5A's enum to `FaIntentState`.

### R2B-16 · low · CONFIRMED · Retired code 133 has no reserved register row
- Where: plan_parts/P3C.md:724 (plan:6915); P3B.md:1005, 2196 (plan:15994); PLAN_SPINE.md:448–450; App I preamble
  (plan:15964–15965)
- Quote: "133 is retired to 102". Spine: "Retired or withdrawn codes keep their register rows: 174 …, 811, 815 and 810
  … and 252". App I: "Codes are never reused; a retired code stays reserved."
- Problem: 133 has no register row, so App I neither lists nor reserves it. A generator that mints from free numbers
  in 120–159 could reuse it, which the spine's rule exists to prevent.
- Fix (P3C §23 registers and the spine §S10 bullet): add "FCONC-REF-133 | retired: discharge past term without waiver
  is P3B's 102 (reserved against reuse) | §23.6" and list 133 with the other retired codes.

### R2B-17 · low · CONFIRMED · App I gives no exit for 80 live codes, though it says every refusal carries one
- Where: App I preamble (plan:15964) and rows such as plan:16046 ("FCONC-REF-160 | DimensionMismatch | §11.6");
  P2.md:1381; P3B.md:442, 1000, 1672, 2004
- Quote: "Every refusal is a typed envelope with a stable code, a name, an exit code (App. H.7), a fix and
  `next_actions`." P2 §11.6: "every code exits 3 unless marked". P3B: "Exit 3 throughout."
- Problem: 80 non-withdrawn codes (P2: 160–171, 200–231 apart from those marked, and 401–410; P3B: 101–119, 130–132,
  190–198 and 850–859) state their exit only as a section default. App I, the catalog a reader or generator uses,
  shows none. The owning text and App I do not disagree, but App I cannot answer the exit question for a fifth of
  its codes (IR-22: the registry generates the tables).
- Fix (P2 and P3B `PART-REGISTERS`): append "; exit 3" (or the marked exit) to those 80 register rows. Alternatively,
  add an Exit column to the generated I.2 table.

### R2B-18 · low · CONFIRMED · Verbs that are named but defined nowhere
- Where: plan_parts/P4.md:1792 (plan:10054); P2.md:301 (plan:1004); P2.md:848 (plan:1551); P5A.md:727 (plan:11009)
- Quote: P4 owns "the roots `triage`, `next`, `capabilities`, `doctor`, `explain`, `robot-docs` and `brief`". P2's
  example next action is "`fconc quality evidence --needs core --element <id>`". P2 has "(`fconc id evidence --need
  dot-list --plant <id>`)", and P5A has "After 454: `fconc solve explain <id>`".
- Problem: no part describes, tags or registers `fconc explain` or `fconc brief`. P3B's quality verbs are `fconc qc
  evidence buy <kind>`, with no `quality evidence`. P2's identity verbs are `fconc id show|aliases`, and P5A §31.7's
  solve verbs omit `explain`. `next_actions` come only from registry templates (ADR-SURF-04), and GATE-ENV-01 runs
  every `fix_cmd`.
- Fix: P4 §29.6 defines or drops `explain` and `brief`. P2 uses `fconc qc evidence buy core` and adds `id evidence` to
  §9.7's verb list (or drops it), and P5A adds `solve explain` to §31.7.

### R2B-19 · low · CONFIRMED · `epistemic.calibration` cannot be computed from `empirical_calibration` as the types stand
- Where: plan_parts/P2.md:1322–1323 (plan:2025); P5B.md:840–842 (plan:12235); P4.md:1874–1875 (plan:10138)
- Quote: `CalibrationFlag { NotAssessed, InsufficientEvidence { report: CasRef }, Calibrated { report: CasRef },
  Miscalibrated { report: CasRef, strata: Vec<StratumId> } }` and `EmpiricalCalibration { InsufficientEvidence {
  n_units: u32 }, Calibrated(CalibrationReportRef), Miscalibrated(CalibrationReportRef) }`. P4: "P2's
  `epistemic.calibration` is computed from `empirical_calibration`, never copied".
- Problem: the twin's `InsufficientEvidence` has no report to fill `report`, its `Miscalibrated` has no strata, and it
  has no `NotAssessed`.
- Fix (P5B §34.4): give `EmpiricalCalibration` the same report-bearing variants (`InsufficientEvidence { report,
  n_units }`, `Miscalibrated { report, strata }`), or state the mapping and its defaults in P2 §11.3.

### R2B-20 · low · CONFIRMED · The wire spelling of enum variants is not stated, and `Reason` is undefined
- Where: plan_parts/P4.md:1802–1815 (plan:10064–10077); P2.md:1310 (plan:2013), 1338–1340 (plan:2041); P5B.md:389–393
- Quote: the fixtures write `"kind":"Sim"`, `"weakest_class":"Derived"`, `"origins":["Synthetic"]` and
  `"combine":"NotCombinable"`, but also `"status":"refused"`, `"mode":"paced"`, `"freshness":"current"`,
  `"non_decision_reasons":["world_not_real"]` and `"state":"none"`. Its type is "`pub non_decision_reasons:
  Vec<Reason>`".
- Problem: the plan states only two spelling rules, P2's effect-state renames and P5B's UPPER_SNAKE warnings. Nothing
  says which other enums serialize in CamelCase and which in snake_case. `Reason`, the element type of
  `non_decision_reasons`, is not defined anywhere, so the generator that FX-ENV-EX-01 relies on has no source for
  `world_not_real`.
- Fix (P2 §11.3): state the default spelling (the Rust variant name) and list the exceptions. Define `Reason` as the
  closed enum of INV-ENV-1's failing conditions, with its wire names.

### R2B-21 · low · CONFIRMED · Persisted types use time types other than `ConcreteTime`
- Where: plan_parts/P3C.md:246–252, 675–677, 697, 1014 (plan:6866); P4.md:1426 (plan:9688); P4.md:1509–1510 (plan:9771);
  spine §S8 row 1; P2 §12.5 INV-LEDGER-4
- Quote: "`SourceDoc { …, fetched_at: Instant }`", "`StatusFact { …, recorded: Instant, … }`", "`Reservation { …,
  interval: Interval<Instant>, …, expiry: Instant, … }`", "`ExecutionPermission { …, not_after: Timestamp, … }`" and
  "`Ratification { …, as_of: AnchoredTime, expires: AnchoredTime }`".
- Problem: the spine fixes `ConcreteTime(i64 µs)`, and INV-LEDGER-4 bars wall-clock values from persisted formats.
  `Instant` is the name of Rust's non-serializable monotonic clock, and `Timestamp` and `AnchoredTime` are defined
  nowhere. An implementer must ask whether these are aliases of `ConcreteTime`.
- Fix (P3C §22.4, §23.4, §24.4 and P4 §28.5, §28.8): use `ConcreteTime`, or an `AnchoredTime` defined once in P2 §12 as
  `ConcreteTime` plus its anchor reference.

---

| Severity | Count | Findings |
|---|---|---|
| critical | 0 | — |
| high | 5 | R2B-01, R2B-02, R2B-03, R2B-04, R2B-05 |
| medium | 8 | R2B-06 … R2B-13 |
| low | 8 | R2B-14 … R2B-21 |
| **total** | **21** | 17 CONFIRMED; R2B-13 and R2B-14 PLAUSIBLE; R2B-09 and R2B-12 part-PLAUSIBLE |
