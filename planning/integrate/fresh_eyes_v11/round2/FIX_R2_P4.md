# Fresh-eyes round 2: fixer P4 report

Fixer P4 edited only `planning/plan_parts/P4.md`. The pre-edit copy is in the P4 scratch directory as `P4.orig.md`.
Each finding was checked against the current text before any change. The rulings in `LEAD_RULINGS_R2.md`
(IR-28 G01–G12) were applied where they differ from a finding's proposed fix, and the table says where. Line
numbers refer to `plan_parts/P4.md` after the fix.

In the Verdict column, **FIXED** means P4's share of the finding is complete. Where other parts or the lead own the
rest, that work is listed under Requests. No finding was REJECTED.

## Findings

| Finding | Verdict (FIXED, PARTIAL or REJECTED) | Change (part:line) |
|---|---|---|
| R2A-03 | FIXED (P4 share) | P4:1250–1270. GATE-GYM-VOI-01 now states P5B's IUT: (4 purchase classes × 2 metrics), each paired LB > 0 at α 0.05, sized by a preflight for the weakest class. It adds a power-register line and a full outcome partition: pass; KILL-OBS-1 for the quality arm (NMBP, or ED when UB < 0); IE verdict (no kill) with the act-now/robust comparison as fallback; BudgetExceeded below n. P5B's half is under Requests. |
| R2A-11 | FIXED (P4 share) | P4:2207–2218: GATE-WORKBENCH-01 gains `NotRun{no_participants}` (G08). P4:2260: new OPEN-SURF-4 for participants. P4:2231: KILL-SURF-ERGO's workbench-pane arm moves to M3 and the CLI arms stay at M2. The beads are the lead's (G12). |
| R2B-01 | FIXED | P4:2017, 2020: `limit_source` is written `{"kind":"Contract","order":…}`, and `charge_rule` becomes a `RegistryRef` (`…#reassign_batched.charged_latency`). P4:1989: `WorldClock.charge_rule: RegistryRef`. P4:2087: an untagged `limit_source`, a non-RegistryRef `charge_rule` or a newtype payload outside `value` must fail to decode. P4:2005: the F26 newtype `value` rule is stated for P4's tuple variants. |
| R2B-03 | FIXED (P4 share) | P4:228–246: new `// DESIGN: fconc-core::receipt (M0; IR-28 G04)` block holding `CertScope`, `ReceiptDisposition`, `DeterminismClaim`, `Receipt`, and their id and summary types. The gym block keeps the scoring. P4:6 (§27.1 ownership) and P4:1554: the authz sub-block gets a crate header and cites receipt's `CertScope`. Spine §S8 and the P5A atlas are under Requests. |
| R2B-05 | FIXED | P4:2192: GATE-ENV-01 now says "exit 9 appears exactly when `effect_state` is `unknown` (a timed-out send, 315 on an exact retry, or P5A's 508)", matching P2's GATE-REF-01. P4:2077: the same rule appears in §29.5. |
| R2B-07 | FIXED | P4:1970–2003: `pub struct Envelope` with its 14 keys in wire order, plus `Status`, `World`, `WorldClock`, `ClockMode`, `Anchor`, `Freshness`, `EffectStateBlock`, `Refusal` and `Extensions` (lane, provenance, substrate, seam, fa and gym blocks, in that order). P4:2101: the closing sentence is rewritten. P4 owns the struct and its order; P2 owns `Epistemic`, `RefusalBody`, the exit and effect-state rules and the snake_case list. |
| R2B-08 | FIXED | P4:239: `Receipt` gains `runner` and `authors: Vec<AgentProvenance>`. P4:212–213: `ConfirmationRequest`'s `provenance` is replaced by `runner` plus `authors`. P4:193, 196: `PolicyArtifact` and `AgentBundle` drop `family: AuthorFamily` for `provenance: AgentProvenance`. P4:1650: `ConfigArtifact` gains `provenance`. P4:2490: FMT-RECEIPT-1 row. |
| R2B-13 | FIXED | P4:436: header reads "fconc-core::econ (the types; M0 pure arithmetic and toy fixtures). The M1 scoring that uses them is in fconc-gym::score". |
| R2B-15 | FIXED (P4 share) | P4:199: P4's `MarketMode` definition is removed and P3C §22.4's is cited; the field at P4:212 cites P3C. P4:438: `CashClass` is marked as the one definition, which P3C cites. The other duplicates are in P2, P3C and P5A. |
| R2B-18 | FIXED (P4 share) | P4:1962: the roots `explain` and `brief` are withdrawn, with a history note. `robot-docs refusals`/`schema` and P2's `refusal explain` cover `explain`, `triage` covers `brief`, and the cluster `explain` verbs stay. The P2 and P5A verbs are theirs. |
| R2B-21 | FIXED (P4 share) | P4:1572: `ExecutionPermission.not_after: AnchoredTime` (P2 §12.4), and `world: WorldKind` so it does not clash with the new envelope `World`. P4:1657: `Ratification` cites AnchoredTime's home. P3C's `Instant` fields are P3C's. |
| R2C-03 | FIXED | P4:1138–1147: each stochastic slate row is sized to per-row power ≥ 0.99 at δ_ctrl (OPEN-GYM-2), using SD at its 90% UB; n = max(80, ⌈((z.95+z.99)/SNR)²⌉) gives 176 clusters at SNR 0.3 and 395 at 0.2 (python: 80 clusters give 0.85/0.56 per row and 0.61/0.17 over 3 rows). The receipt prints each row's power and their product (`Receipt.audit`, P4:242). A cell that cannot reach 0.99 is re-levelled. Deterministic controls are exempt. |
| R2C-06 | FIXED (P4 share) | P4:109–115 (ADR-GYM-08): τ is scoped per δ, and the δ = 0.3σ figures are added (median 84–91 = 1.22–1.32×, mean 98.0–103.4 = 1.42–1.50× of 69; checked with `nums.py`). P4:1246–1249: the GATE-GYM-DESIGN-01 known-answer rows are given at δ = 0.2σ and 0.3σ. IR-07 and App D.2 are the lead's. |
| R2D-04 | FIXED (P4 share) | P4:1332 KILL-CEGIS-1 and P4:2233 KILL-WORKBENCH-1, each with all five fields (G10). P4:1230–1238: GATE-CEGIS-01 outcomes and power register. P4:2213–2218: GATE-WORKBENCH-01 outcomes. Register rows at P4:2461–2462. GATE-GEN-01 is P2's; P01 §5.4 is the lead's. |
| R2E-01 | FIXED (P4 share) | Power-register lines added for GATE-GYM-VOI-01 (P4:1262) and GATE-WORKBENCH-01 (P4:2207) (G02.2). GATE-CEGIS-01 (b) (P4:1235) and GATE-DISTILL-01 (P4:1687) get them too, found in the audit. Each prints achieved n and design power, and a run below n continues or fires BudgetExceeded. |
| R2E-02 | FIXED (per G02, not the finding's LCB-of-gap fix) | P4:896–900: n_req uses registered planning effects, and the pilot supplies only the SD bound and ρ_p. P4:909: the register lists the planning effect, margin, achieved n and design power; the gap is a diagnostic. P4:1117–1124: GATE-GYM-POWER-01 runs once per class on committed seeds, and a second pilot refuses 611. P4:1034, 1061, 1070, 1102: `--delta` is a what-if, and 613's fix names a budget, not a δ. |
| R2E-03 | FIXED | P4:1365–1366: OPEN-GYM-12 (m_disp $/load and δ_plan) and OPEN-GYM-13 (η per NI leg, in its unit), both owned by the owner and due at M0 before GATE-GYM-POWER-01, set from business materiality and never from a pilot. P4:954–957 cites them. P4:1012–1018: G-SLATE-1 freezes margins before any pilot. |
| R2E-04 | FIXED (per G03: evaluation_only in every world) | P4:267–269 (K-2) and P4:305 (K-9): realized VOI is `evaluation_only` and reaches agents only as after-close per-family aggregates. P4:1009 (G-POST-1), P4:1095 (§27.21) and P4:1258 (VOI-01). P5B has already defined `VoiRealized` (P5B §34.4). |
| R2E-05 | FIXED | P4:527–532: a new *Differencing* bullet sets ≥ k exposures (OPEN-GYM-14), none for a restored or forked run, and a per-family release ledger refusing a difference that isolates fewer than k (608), plus (n, k)-dominance. P4:1112–1114: GATE-SEAL-01's M1 battery adds a VoiLedger read and a two-aggregate difference. P4:1367: OPEN-GYM-14. |
| R2E-06 | FIXED (P4 share) | P4:1672–1681 (§28.8): "holds a confirmation receipt whose efficacy is `Demonstrated`". An IE artifact does not qualify, and the labelled toy controller is used instead. P4:1840–1853: GATE-LADDER-01 and GATE-COMPILE-01 inputs. The `ToyFixture` toy qualifies the mechanism only. Running the coherence gate under IE is the lead's. |
| R2E-07 | FIXED (per G01; R2E-07's "no exit while the breach is open" is replaced by G01.3) | P4:1280–1290 and P4:1855–1858: kill preambles. Every P4 kill now has *Residual exit* and *Reentry* fields; see the audit below. KILL-GYM-SEAL is an integrity kill: no dependent claim survives, and quarantine covers every receipt of the breached sealer version. |
| R2E-08 | FIXED | P4:173–181 (§27.3) and P4:204–206: `TaskEquivKey {desk, estimand, season, boundary, comparator, population}`. Names, members, candidates, request ids and non-principal slate rows are not fields. Keys equal except for intersecting populations are equivalent and share one ledger at 0.05/[i(i+1)]. Outside the gym, P6's `ClaimKey` applies. |
| R2E-09 | FIXED | P4:975–984 (CON-BL-01): each of the 16 legs is classified. A superiority UCB < m_disp is NMBP. An NI UCB < −η is ED and fires KILL-VALUE-1. A straddling leg is IE. P4:635–642 (B6): legs (i) and (ii) are classified separately; leg (ii)'s LCB is defined from the same bands, and leg (iii) is eligibility (612). |
| R2E-11 | FIXED | P4:1012–1018: G-SLATE-1 freezes margins, planning effects and joint-support constraints before the first pilot, discovery or CEGIS cluster. An OPEN default counts as registered from M0, and a late registration refuses 611 (whose meaning is extended at P4:1032). A narrowed support becomes a new family under an equivalent `TaskEquivKey`, which continues the ledger. P4:378: the support sentence. |
| R2E-14 | FIXED | P4:2259: OPEN-SURF-3 is restated in $ per task, at 1% of the CLI arm's mean S per task (ASSUMED), on a pilot whose seeds, tasks and participants are committed in advance and excluded from the study. Regret sets nothing, and the old default is kept as "Was:". |
| R2E-15 | FIXED | P4:1213–1216: only OA-01's probe leg may end IE, and at its registered n it keeps the axis. The admission and strength legs pass or fire KILL-GYM-4 (ImplementationDefect). The seal leg passes or fires KILL-GYM-SEAL. P4:1341–1344: the "underpowered … OA-01" sentence is aligned. |

**Extras found while fixing:**
- **FX-ENV-EX-01's `non_decision_reasons`** listed only `world_not_real`. P2's closed `Reason` list requires every failing condition once, so it now lists `refusal_fired`, `unmodeled_risk_missing`, `synthetic_origin` and `world_not_real` (P4:2024, 2066).
- **§27.15 used η for a fraction of the gap,** clashing with the margin η. It is renamed f (P4:876).
- **KILL-DISTILL had `InsufficientEvidence` as a kill class.** It is now an IE verdict (no kill), and GATE-DISTILL-01 gains a power-register line.
- **ExecutionPermission `world: World`** became `WorldKind`.
- **Two over-width prose lines** at §27.20 and §29.5 were rewrapped.

## G01 kill audit

Before-lines refer to `P4.orig.md`. NMBP is NoMaterialBenefitAtPrecision; ED is EconomicallyDominated.

| Kill | Part:line | Before (exit, class) | After |
|---|---|---|---|
| KILL-GYM-SEAL | P4:1292 (was 1175) | No residual exit (fallback implied M1 exit with breach open); ImplementationDefect; quarantine "since last pass" | Integrity: no dependent claim survives; exit only when all dependent claims are quarantined and GATE-KILL-COHERENCE-01 is green. Quarantine covers every receipt of the breached version. The trigger adds the OA-01 seal leg. Reentry is labelled. |
| KILL-VALUE-1 | P4:1298 (was 1177) | No residual exit; NMBP only | Default (§36.4); NMBP or ED (an NI leg); reentry on the same claim-group ledger |
| KILL-GYM-ACC | P4:1302 (was 1180) | No residual exit; NMBP (futility only) | Default; NMBP (leg i) or ED (leg ii); a history note records the old "B6 futility only" |
| KILL-GYM-CTRL | P4:1307 (was 1183) | Residual exit with real criteria (investigation plus new version), not circular; ImplementationDefect/ModelInvalid | Default plus those criteria. A Forbidden promotion or Dominated win (623) is a known-answer breach, so it is an integrity kill. |
| KILL-GYM-2 | P4:1318 (was 1192) | No residual exit; ImplementationDefect | Integrity (exploit); quarantine is the task's receipts and every claim citing them |
| KILL-GYM-3 | P4:1321 (was 1194) | No residual exit, no explicit quarantine; ImplementationDefect | Integrity (determinism); quarantine is every receipt on that kernel version |
| KILL-GYM-4 | P4:1324 (was 1196) | No residual exit; NMBP | Default; NMBP, ImplementationDefect (OA-01 admission or strength, integrity) or BudgetExceeded |
| KILL-GYM-5 | P4:1329 (was 1198) | No residual exit; BudgetExceeded/ModelInvalid | Default; classes unchanged |
| KILL-CEGIS-1 | P4:1332 (new) | none | ImplementationDefect (legs a, c: integrity), ED or BudgetExceeded (leg b: default); fallback TestedMembers; leg (b) IE is a verdict |
| KILL-AUTH-MANDATE-CONC | P4:1860 (was 1697) | No residual exit; PolicyIneligible | Default; five labelled fields |
| KILL-AUTH-DEVIATE-CONC | P4:1864 (was 1701) | No residual exit, implicit quarantine; ED | Default; quarantine is the class's standing ratification |
| KILL-AUTH-RATIFY-CONC | P4:1868 (was 1704) | No residual exit; ImplementationDefect | Default; five labelled fields |
| KILL-DECOMP-CONC | P4:1871 (was 1707) | No residual exit; ModelInvalid | Default; five labelled fields |
| KILL-OVERLAY | P4:1874 (was 1709) | No residual exit, implicit quarantine; MissingAccess | Default; quarantine is the overlay lane's claims |
| KILL-DISTILL | P4:1877 (was 1711) | No residual exit; NMBP or **InsufficientEvidence (a kill class)** | Default; NMBP, ED (NI) or BudgetExceeded. The IE branch is an "IE verdict (no kill)" with the hybrid path, and a history note records the change. |
| KILL-SURF-ERGO | P4:2219 (was 1986) | No residual exit; NMBP; IE branch "nothing is killed" | Default; NMBP or BudgetExceeded; IE is labelled an IE verdict (no kill) at the registered n; the pane arm runs at M3 |
| KILL-WORKBENCH-1 | P4:2233 (new) | none | NMBP, ED, ImplementationDefect or BudgetExceeded; default; fallback is a read-only aid; reentry is a new version on a new cohort |

No P4 kill now uses its own gate's pass rule as its residual exit. Every reopen condition is labelled *Reentry*, and
no kill class is `InsufficientEvidence`. The integrity kills (SEAL, GYM-2, GYM-3, CTRL's 623 branch, GYM-4's
defect branch and CEGIS-1's (a)/(c) branch) each state that no dependent claim survives.

## New ids registered (P4 PART-REGISTERS)

- **Kills:** KILL-CEGIS-1 (P4:2461) and KILL-WORKBENCH-1 (P4:2462).
- **OPEN rows:**
  - OPEN-GYM-12 (m_disp and δ_plan; due M0);
  - OPEN-GYM-13 (η per NI leg; due M0);
  - OPEN-GYM-14 (k exposures; due M1);
  - OPEN-SURF-4 (workbench participants; due M2).
- Each id was checked free with `rg` across `plan_parts/` and the spine before use.
- No new fixtures or FMT ids were created. FMT-RECEIPT-1 and FMT-ENV-1 rows were reworded.
- **New types** (no ids): `TaskEquivKey`, `ReceiptDisposition` (renamed), `PowerSummary`, `AuditSummary`, `Envelope`, `Status`, `World`, `WorldClock`, `ClockMode`, `Anchor`, `Freshness`, `EffectStateBlock`, `Refusal` and `Extensions`.
- **Modified rows:**
  - the kill rows SEAL, VALUE-1, GYM-ACC, GYM-4, DISTILL and SURF-ERGO;
  - the gate rows SEAL-01, POWER-01, FOIL-01, CEGIS-01, DESIGN-01, VOI-01, OA-01, DISTILL-01, LADDER-01, ENV-01 and WORKBENCH-01;
  - G-POST-1, G-SLATE-1, FCONC-REF-611, OPEN-SURF-3 and FX-ENV-EX-01.

## Requests to the lead

1. **IR-27 F15, P6 PM-CON-06 and P7_lead.md:91.** "KILL-GYM-ACC is B6 futility only" becomes "B6 legs (i) futility and (ii) worst-cell regret loss" (G09, R2E-09).
2. **IR-07 and App D.2.** Scope C081's median and mean stop ratios "at δ = 0.2σ, τ 0.15–0.20". Add the δ = 0.3σ row: median 1.22–1.32×, mean 1.42–1.50× of 69, τ 0.20–0.30 (R2C-06).
3. **P7 §41/§43:**
   - KILL-SURF-ERGO's workbench-pane arm moves to M3 (P7_lead.md:122); the CLI arms stay at M2.
   - GATE-WORKBENCH-01 goes on the data-conditional list with `NotRun{no_participants}`.
   - List KILL-CEGIS-1 at M1/M2 with GATE-CEGIS-01 and KILL-WORKBENCH-1 at M3, also in §38.
   - GATE-GYM-OA-01 is IE-capable on its probe leg only.
   - Add the TUI/workbench bead (R2A-11, G12).
4. **P01 §5.4.** List KILL-CEGIS-1 in the CAP-CEGIS row and KILL-WORKBENCH-1 in the CAP-WORKBENCH row (G10).
5. **Spine §S8 row 1.** Add `receipt` (Receipt, CertScope, DeterminismClaim, ReceiptDisposition, their id and summary types, and AgentProvenance's home) to `fconc-core`'s modules (G04).
6. **App H, `registries/gates.toml` `ie_allowed`.** Set it true for:
   - GATE-GYM-VOI-01;
   - GATE-WORKBENCH-01;
   - GATE-DISTILL-01;
   - GATE-CEGIS-01, leg (b) only;
   - GATE-GYM-OA-01, probe leg only;
   - GATE-CON-BL-01 and GATE-B6-ACC-01.

   Set it false for GATE-SEAL-01, GATE-GYM-FOIL-01, GATE-GYM-DET-01, GATE-ENV-01 and GATE-LADDER-01/COMPILE-01.
7. **P6 §36.4.** GATE-KILL-COHERENCE-01 also runs with each IE-capable gate set to IE, per R2E-06 and G09; P4 now defines the IE fallbacks it would check.
8. **App I and the refusal register.** 611's meaning becomes "slate or margin after results", and 613's `fix_cmd` is `power preflight --task <t> --budget <b>` (no `--delta`).
9. **App G.** Add glossary rows for `TaskEquivKey` (§27.3) and the envelope struct (§29.5).

## Requests to other parts

- **P5B §34.9:**
  - GATE-OBS-01 states the shared IUT (class × metric), the weakest-class preflight, a power-register line and the same partition P4 now uses (pass LB > 0; LB ≤ 0 with UB < advantage → NMBP, UB < 0 → ED; otherwise IE). Give the registered-advantage OPEN row an id that P4 can cite.
  - KILL-OBS-1 is armed per arm, by GATE-OBS-01 or by GATE-GYM-VOI-01 (quality arm). Drop IE from its classes, add BudgetExceeded, and use the default residual exit.
  - §34.3 and §34.4 (P5B:853, 958) cite OPEN-GYM-14 for k.
- **P5A:**
  - §30.7 and §31 atlas: `AgentProvenance` (FMT-PROV-1) is homed in `fconc-core::receipt` (M0 AP).
  - Confirm or supply the names `ProvenanceBlock`, `SubstrateBlock`, `SeamBlock` and `FaBlock`. Their order in P4 §29.5's `Extensions` is provenance, substrate, seam, fa, after P5B's lane fields.
- **P2:**
  - §11.4: name the effect-state enum `EffectState`, the name P4 §29.5 cites (P2 currently lists only its variants).
  - ADR-GUARD-07: list the values P4 now defines: `Status {Ok, Degraded, Refused, Failed}`, `ClockMode {Paced, Wall}` and `Freshness {Current, Stale}`.
  - §12.4's AnchoredTime comment adds P4 §28.5's `ExecutionPermission.not_after`.
- **P3C:**
  - Cite P4's `CashClass` (`fconc-core::econ`) and drop the `fconc-ledger::journal` copy.
  - `MarketMode` is now defined only in P3C §22.4.
- **P3A and P3B:** `CertScope` (in `RawMixPlan`, `CampaignPlan` and the conduct types) now comes from `fconc-core::receipt`. P4 cites `fconc-core::conduct`'s `ReturnDisposition` for `LoadEvent::Returned`.

## Checks

Commands were run from the repo root, with the scratch directory at
`/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/r2fix_P4/`.

- `python3 -I planning/tools/integrate/assemble.py --out <scratch>/plan_after.md --stats` printed
  `<scratch>/plan_after.md 17306 lines 1603464 bytes`. The output includes other fixers' concurrent edits.
- `python3 -I planning/tools/integrate/xref.py <scratch>/plan_after.md` printed `undefined ids: 49`,
  `undefined FCONC-REF codes: 0`, `dangling § refs: 7` and `prose lines > 118 cols: 0`.
- A diff of the undefined-id and dangling-§ lists against the baseline (`plan_before.md`) printed `SAME`, so P4 adds
  no new undefined id.
- A character-width scan of `P4.md` (`tools/width.py`) found 0 prose lines over 118. One register row is still over
  118 inside the code block: `FOIL-MKT-GOUGE` (147). It was there before this round and P4 did not edit it.
- Number checks with `python3 -I`:
  - control sizing: n 176 / 395 / 1578 at SNR 0.3 / 0.2 / 0.1; per-row power at 80 clusters 0.85 / 0.557 / 0.226;
    product over 3 rows 0.615 / 0.173 / 0.012;
  - C081 δ = 0.3σ figures from `gpr/scripts/P2/nums.py`;
  - $5.00 ≈ 1.0% of KA-CON-05's $491.80 (P3B:580, P3C:36).

## Round 2b

This round applies the lead's decisions D1–D7 and the cross-part requests addressed to P4 in FIX_R2_P2_P3A.md,
FIX_R2_P3B_P3C.md and FIX_R2_P5A_P5B.md. Each was checked against the current text first. Line numbers refer to
`plan_parts/P4.md` after this round. D2–D7 address other parts and need no P4 text.

| Request | Verdict (FIXED, ALREADY DONE or REJECTED) | Change (part:line) |
|---|---|---|
| D1: gym schedule in the one form | FIXED | P4:105 (ADR-GYM-08), P4:178 (§27.3 `TaskEquivKey` ledger), P4:866 (§27.15 *Spending*) and P4:2282 (register row): α_i = 2α₁/[i(i+1)] with α₁ = 0.025, i.e. 0.05/[i(i+1)]. The numbers are unchanged. |
| D1: VOI-01 rerun α matches OBS-01 | FIXED | P4:1265–1269. The quality arm's `ClaimKey` ledger spends α_i = 2α₁/[i(i+1)] with α₁ = 0.05: 0.05 on the first run and 0.0167 on a rerun, as P5B §34.9 does for the shared statistic. The margin now cites P5B's Δ_obs (OPEN-OBS-2). Before, it read "α = 0.05 … α_i = 0.05/[i(i+1)] on a rerun", which made the first run 0.025. |
| D1: other claim-ledger α text | FIXED | P4:2216: GATE-WORKBENCH-01 had the same first-run inconsistency and now uses α₁ = 0.05 (α₂ = 0.0167). P4:1238 (GATE-CEGIS-01 (b)) and P4:1693 (GATE-DISTILL-01) now state their rerun schedule with α₁ = 0.05. The monitor spending α_M/[j(j+1)] (P4:1179, OPEN-GYM-11) is a monitor budget, not a claim ledger, so it is unchanged. |
| P5A_P5B: GATE-SEAL-01 M1 battery gains the `VoiLedger` read and two-aggregate difference (G03.3) | ALREADY DONE | P4:1114–1116 (round 2). |
| P5A_P5B: K-2 lists `VoiRealized` per-plan rows as `evaluation_only` | ALREADY DONE | P4:268–270 (round 2): it names P5B §34.4's `VoiRealized` as `evaluation_only` in every world. |
| P5A_P5B: P5B cites OPEN-GYM-14 for k | ALREADY DONE (P4 side) | OPEN-GYM-14 is registered (P4 §27.23 and the register block). P5B:855 and P5B:960 now cite it. |
| P2: keep FX-ENV-EX-01's `Reason` order | ALREADY DONE | P4:2031: `refusal_fired`, `unmodeled_risk_missing`, `synthetic_origin`, `world_not_real`, in P2's declaration order. |
| P2: §29.5 `Envelope` spells `status`, `mode`, `freshness` as ADR-GUARD-07 registers them | FIXED | The variants already matched P2:1398–1400 (`Status {Ok, Degraded, Refused, Failed}`, `ClockMode {Paced, Wall}`, `Freshness {Current, Stale}`). `ClockMode` lacked a snake_case note, so P4:1997 now lists all three wire spellings. |
| P2: §28.8 cites P2 §12.4's `AnchoredTime` | ALREADY DONE | P4:1661 (`Ratification`) and P4:1576 (`ExecutionPermission.not_after`). P2:1753 cites both. |
| P3B_P3C: none, but `CertScope` and `ReturnDisposition` homes read consistently | FIXED (wording) | Both homes were already consistent: `CertScope` in `fconc-core::receipt` at P4:6, 228 and 1559, and in P3A:126 and P3A:537. P4:235 now names `ReturnDisposition` as P3B's (`fconc-core::conduct`, P3B §19.12) and as a different type from `ReceiptDisposition`, matching P2:794–812. |
| D2–D7 | ALREADY DONE (no P4 text) | D2 covers forecast lanes (P2, P5B); D3 IE and simplification fallbacks (P3A); D4 GATE-FENCE-01 (P3C); D5 `NotRun{too_few_units}` (P5B); D6 conduct and time types (P2, P3B, P3C); D7 GATE-FCST-SIZE-01 (P2). P4 already meets D3: GATE-GYM-OA-01's probe-leg IE keeps the axis in the array and quarantines nothing (P4:1215), and KILL-GYM-4's one-member fallback applies only when the kill fires. |

No request was REJECTED.

**Round 2b checks** (repo root; `<scratch>` is the P4 scratch directory):
- `python3 -I planning/tools/integrate/assemble.py --out <scratch>/plan_after2b.md --stats` printed
  `<scratch>/plan_after2b.md 17349 lines 1608642 bytes`.
- `python3 -I planning/tools/integrate/xref.py <scratch>/plan_after2b.md` printed `undefined ids: 49`,
  `undefined FCONC-REF codes: 0`, `dangling § refs: 7` and `prose lines > 118 cols: 0`.
- The undefined-id and § lists diffed against the baseline (`plan_before.md`) print `SAME`.
- The P4 width scan finds 0 prose lines over 118. The only over-width line is the old `FOIL-MKT-GOUGE` register row (147).


## Round 2c

This round fixes the P4 residuals that VERIFY_R2_1.md and VERIFY_R2_2.md found. Each one was checked against the
current text first. Line numbers refer to `plan_parts/P4.md` after this round.

| Item | Verdict (FIXED, ALREADY DONE or REJECTED) | Change (part:line) |
|---|---|---|
| 1. V1-06: `LaneFields`, `GymBlock` and `VerbOutput` were not defined | FIXED | Confirmed: all three names appeared at P4:1985, 2006 and 2009 with no definition. P4:2036–2051 now defines them. `LaneFields` holds `obligations` (P5B `LicenceObligations`), `conf` (P2 `ConfLabel`), `data_identifiability`, `posterior_contraction`, `empirical_calibration` and `warnings`, in P2 §11.3's key order (P2:1459–1462). The three identifiability types come from P5B §34.4 and are set only on twin and observe verbs. The new `WarningCode` newtype is an UPPER_SNAKE `warnings.toml` row. `GymBlock {campaign, index, quote: GymQuote {alpha_i, n, cost_core_s, expires_at}, power: GymPower {sd_pair, rho_p, n_req, verdict: PowerVerdict}}` follows the §27.21 prose and the FMT-POWER-1 row. `VerbOutput` is now stated to be generated: `gen-verbs` emits the Rust type each FMT-VERBS-1 row's `output_schema` names, and `data` carries it untagged. P4:1124 (§27.21) now cites `GymBlock` and lists `expires_at` (a `ConcreteTime`) among the decimal strings. |
| 2. V2-05: GATE-WORKBENCH-01 hard-coded a 95% bound | FIXED | Confirmed at the old P4:2210. P4:2253–2256 now uses the one-sided lower bound at 1 − α_i, with α_i from CAP-WORKBENCH's `ClaimKey` ledger (0.05 on the first run, 0.0167 on a rerun), and the futility upper bound is also at 1 − α_i. The same fixed 95% bound was in KILL-SURF-ERGO, and P4:2272 and 2280–2282 fix it there too: each arm spends α_i on its feature's `ClaimKey` ledger with α₁ = 0.05 (IR-28 D1). Other "95%" figures remain where the level is fixed by design and no claim ledger is involved: the Clopper–Pearson size and control checks (P4:860, 928), GATE-REVIEW-01-CONC's fixed counts (P4:1859), and GATE-CEGIS-01 leg (b), whose first-run α = 0.05 and rerun schedule round 2b already registered. |
| 3. V1-11: FCONC-REF-611 wrote "(2)" | FIXED | Confirmed. The P4:2402 row now ends "(exit 2)". To stay within 117 columns, it reads "TaskContract off or loosened (window, slate or margin after results; shaped reward)". |
| 4. V1-05: std `Duration` in wire types | FIXED | Confirmed: `QuoteLife::Fixed(Duration)` (P4:1573), `ActionClass.veto_window` (P4:1579) and the wire note (P4:2056) used it. All three now use P2's `Span` (P2 §8.10, `fconc-core::time`). P4:1581–1582 records the change, and the wire note gives the form `{"kind":"Fixed","value":"300000000"}`: µs as a decimal string (ADR-SURF-06). A search for more found no `Date`, `Instant` or `Timestamp` in P4. It did find `VirtualSpan`, which is defined nowhere, in `SeasonSpec` and `TerminalClass::ExactRunout`. Both now use `Span` on the world's virtual clock (P4:188–191, 224), and a window stated in operating days is projected through `SiteCivilTime` (P2 §8.10). |
| 5. The flagship's composed world (R2A-08 note) | FIXED | Confirmed that no owning section defined it. P4:344–363 (§27.6) now does. The world is one sealed world built from the M2 FC-1 and FC-2 worlds, with one FC-2 terminal serving FC-1's plants. The interface is the terminal shipment: a lot loaded out at the terminal (P3A §16.4) enters an FC-1 plant silo under the same `CementLotId`, which starts P3B §20.8's genealogy. The world has one sealer, one seed root and one transcript. The Pour season governs, so FC-2's loadout is scored as a Pour desk and its Campaign desks run baselines. Cash is one group ledger in `fconc-gym::company`, and transfers leave group truth cash unchanged. The new fixture **FX-WORLD-JOIN-01** (M3) is registered at P4:2605 (an rg check confirmed the id was free). P4:972 now points the flagship at §27.6. |
| 6. Kill IE audit (G02; P6 §36.2 rule 8) | FIXED | All 17 P4 kills were checked; the table below gives the result. P4:1314–1316 (the §27.22 preamble) now states that every §27.22 IE branch is the IE verdict of the gate the kill reads, and that each of those gates is on App H's `ie_allowed` list. P4:1910 says the same for KILL-DISTILL. KILL-SURF-ERGO is the only kill-only record: P4:2275 marks it `ie_only` (its lift claim stays refused), and its register row (P4:2513) now reads "IE record only (ie_only)". |

**Kill IE audit (round 2c).**

| Kill | IE branch | Type | `ie_allowed` (App H:45–48) |
|---|---|---|---|
| KILL-VALUE-1 | GATE-CON-BL-01's straddling interval | (a) gate IE | listed |
| KILL-GYM-ACC | GATE-B6-ACC-01 legs (i) and (ii) | (a) gate IE | listed |
| KILL-GYM-4 | GATE-GYM-OA-01's probe leg only | (a) gate IE | listed (the probe leg) |
| KILL-CEGIS-1 | GATE-CEGIS-01 leg (b) | (a) gate IE | listed (leg (b)) |
| KILL-DISTILL | GATE-DISTILL-01's wide interval | (a) gate IE | listed |
| KILL-WORKBENCH-1 | GATE-WORKBENCH-01's other results at n | (a) gate IE | listed |
| KILL-SURF-ERGO | per-feature ablation arm (no gate of its own) | (b) `ie_only` | not needed |
| KILL-GYM-SEAL, -CTRL, -2, -3, -5; KILL-AUTH-MANDATE/-DEVIATE/-RATIFY-CONC; KILL-DECOMP-CONC; KILL-OVERLAY | none | — | — |

P5B's KILL-OBS-1 reads P4's GATE-GYM-VOI-01, whose IE is the gate's own and is listed.

**Gates to add to `ie_allowed`.** None for P4's kills. One note for the lead, outside the kill audit: GATE-POST-01's
calibration leg (P4:1188–1191) reports `InsufficientEvidence` per family and stratum when counts are short. That is
the report-gate pattern of rule 8's new bullet, but rule 8 lists only GATE-CAL-01, GATE-ID-CAL-01, GATE-OBS-02 and
GATE-DATA-RHO-01. Request to the lead: add GATE-POST-01's calibration leg to that report-gate list, or to
`ie_allowed` with a design.

**Requests to the lead (round 2c).**
- P01 §5.5 and GATE-FLAGSHIP-01: cite P4 §27.6's composed world and FX-WORLD-JOIN-01 as a prerequisite of the M3
  composite. P7 BD-080 could name the fixture.
- P6 §36.2 rule 8 and App H: the GATE-POST-01 calibration leg, as above. Also record KILL-SURF-ERGO with
  `ie_only = true` in the `kills.toml` description.

**Round 2c checks** (repo root; `<scratch>` is the P4 scratch directory):
- `python3 -I planning/tools/integrate/assemble.py --out <scratch>/plan_after2c.md --stats` printed
  `<scratch>/plan_after2c.md 17695 lines 1653873 bytes`. The size grew mostly from other parts' rounds.
- `python3 -I planning/tools/integrate/xref.py <scratch>/plan_after2c.md` printed `undefined ids: 49`,
  `undefined FCONC-REF codes: 0`, `dangling § refs: 7` and `prose lines > 118 cols: 0`.
- The undefined-id names and dangling § lists diffed against `plan_after2b.md` print `SAME`, so FX-WORLD-JOIN-01
  resolves.
- The P4 width scan finds 0 prose lines over 118. The only over-width line is still the old `FOIL-MKT-GOUGE` row (147).
- Before this round, P4 was backed up at `<scratch>/P4.pre2c.md`. The edits are in `<scratch>/tools/edit2c.py`
  (assert-once).
