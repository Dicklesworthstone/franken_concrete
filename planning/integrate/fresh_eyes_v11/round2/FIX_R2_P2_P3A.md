# FIX_R2_P2_P3A: round-2 part fixer for P2 and P3A

Fixer P2_P3A edited only `plan_parts/P2.md` and `plan_parts/P3A.md`. It applied IR-28 G01, G02, G04, G05, G09 and
G10 as they bear on those parts. Line numbers below are for the edited parts. The untouched originals are kept in the
scratch directory as `P2.orig.md` and `P3A.orig.md`.

## Findings

Each finding was checked against the text as it stood before any edit. All 21 assignments were confirmed; none is
REJECTED.

| Finding | Verdict | Change (part:line) |
|---|---|---|
| R2B-04 (LoadEvent side) | FIXED | P2:793 notes that the `LoadEvent` conduct types are in `fconc-core::conduct`. P2:800 changes `Returned.disposition` to `ReturnDisposition`. P2:806–812 names the conduct types and their home, says the logic stays in `fconc-world::rmx`, and separates `ReturnDisposition` from `ReceiptDisposition` and `LoadDisposition`. |
| R2B-06 | FIXED | P2:1379 adds ADR-GUARD-07: a newtype payload goes under `value`, a wire type has no multi-field tuple variant, and a fieldless enum is a bare name. P2:1452 makes FX-ENV-EPI-01's `determinations` a newtype case, and a payload not under `value` is a corrupted variant. Register row P2:1980. |
| R2B-07 (cite P4 `Envelope`) | FIXED | P2:1368 (ADR-GUARD-06) and the code comment at P2:1425 cite P4 §29.5's `pub struct Envelope` (14 keys, in wire order) and drop the seven-key list. P2 keeps `Epistemic` and `RefusalBody`. |
| R2B-11 (own `Co2Origin`) | FIXED | P2:585 (ADR-UNIT-10) and the Rust block at P2:595 define the one `Co2Origin` in `fconc-core::units`, with `ProcessCarbon` and `OriginShare`. It has P2's variants and a weighted `Mixed` (at least 2 shares summing exactly to 1; a nested `Mixed` fails to decode). It has no `Unknown`; an origin that cannot be named refuses 161. Register row ADR-UNIT-10. |
| R2B-15 (`CarbonState`) | FIXED | P2:1722 states that `CarbonState` is the one definition and that P3C cites it. The `OutboxState` comment and the ADR-LEDGER-06 prose (P2:1632) name P5A's `FaIntentState`. |
| R2B-17 (P2's register exits) | FIXED | P2:2044–2119: "; exit 3" is appended to the 40 FCONC-REF rows that had no exit. These are 160–171, 200–204, 206, 207, 209, 210, 213, 214, 216–219, 226, 228–231, 401–407 and 410, checked against §11.6's "exits 3 unless marked". Retired 174 is unchanged. |
| R2B-18 (P2's fix-command examples) | FIXED | P2:302 uses `fconc qc evidence buy core` (P3B §20.12). P2:867 adds the verb `fconc id evidence <id> [--facet <f>]` (read-only), with the example `fconc id evidence <plant> --facet link`. P2:1763 replaces `fconc evidence request …` with `fconc observe plan --decision <id>` (P5B §34). |
| R2B-20 | FIXED | P2:1379 (ADR-GUARD-07) sets the spelling rule: the Rust variant name, except for a registered list. The list is `status`, `mode`, `freshness`, `effect_state.state`, `non_decision_reasons`, FMT-QTY-1's `dim` and `unit`, the UPPER_SNAKE warning codes and the `doctor` values. P2:1413 defines `Reason`, the closed set of INV-ENV-1's eight conditions, with snake_case wire names in declaration order. The INV-ENV-1 row and P2:1443 say each failing condition is listed once, in that order. |
| R2B-21 (`AnchoredTime` in §12) | FIXED | P2:1730–1738 adds `CertificateRef`, `AnchorRef` and `AnchoredTime` (`fconc-core::ids` and `::time`), each defined once. The comment states the persisted time types: `ConcreteTime`, `Span`, `AnchoredTime` and the civil projections. FC has no `Instant` or `Timestamp`. P2:628 (ADR-UNIT-12) names `CivilDate` and `CivilMonth`. P4 already cites this definition. |
| R2C-05 | FIXED (with a deviation from the ruling's figure; see request L1) | P2:1210 rewrites GATE-FCST-SIZE-01. Each regime passes at ≤ K_i rejections, the exact binomial quantile at 0.99^{1/6}: 111 at α_i 0.00833 (P = 0.9909) and 297 at 0.025 (P = 0.9910), about α_i + 3.0 SD. The receipt prints P. The null simulation runs before the Day-1 seal, and P2:1129 seals its receipt with the registration. A failing test registers a small-T calibrated critical value instead. After Day 1, changing the test means a new `LearningProtocol` with fresh α. GATE-FCST-01 (P2:1183) and the `LaneStatus` field `size_receipt` (P2:1093) are updated, as are the register rows GATE-FCST-SIZE-01 and FX-INF-NULL-01. |
| R2D-01 | FIXED (P2 side) | P2:1259 rewrites KILL-FCST-1. It fires per lane only on `NoMaterialBenefitAtPrecision`, `ModelInvalid`, `ImplementationDefect` or `ProhibitedAction`. The integrity branch states that no dependent claim survives and that GATE-KILL-COHERENCE-01 must be green. P2:1270 adds "IE verdicts (no kill)": the Month-18 label, and a straddling GATE-FCST-03. The lanes still reach Month 24. The §10.5 shortfall sentence (P2:1141), the `LaneVerdict` comment (P2:1098), FX-KILL-FCST-01 and the register row are updated. |
| R2D-02 (OPEN-FCST-1 in Week 1) | FIXED (P2 side) | P2:1293 and its register row: OPEN-FCST-1 is due in Week 1, as one of BD-001's owner questions. P2:1129 says why: an unwitnessed Week-1 registration never counts. |
| R2D-04 (GATE-GEN-01 integrity-class) | FIXED (P2 side) | P2:1891 makes GATE-GEN-01 integrity-class. It passes or blocks, with no IE outcome and no kill. A failure is an `ImplementationDefect` that blocks M1 or M3, and no genealogy claim of that stage ships meanwhile. Register row updated. |
| R2E-12 (P2 side) | FIXED | P2:1010 (ADR-FCST-05) makes the IW-11 lanes a second family: FWER ≤ 0.025, split 0.025/3, fixed on Day 1 and printed on every IW-11 claim, with no borrowing between families. P2:1254 (GATE-FCST-03) and the register row are updated, and P3A:1627 cites the family. |
| R2E-16 | FIXED | P2:1016 (ADR-FCST-06): interim checkpoints run no skill test and spend no α. The only interim statistic is the Day-1 futility rule (conditional power at δ_min against a registered bound). A lane with no rule is never retired on interim data, and a retired lane records an IE verdict. A `FutilityRule` type and a `LaneStatus.futility` field are added (P2:1092–1096). |
| R2B-09 (P3A, `SeamOwnership`) | FIXED | P3A:115 cites `fconc-core::seam` (IR-28 G04) and P5A §35.4–§35.5. |
| R2B-10 | FIXED | P3A:533 replaces `CampaignPlan.cert: Certificate` with `outcome: SolveOutcome<CampaignSchedule>` (P5A §31.6) and `cert: CertificateRef`. P3A:559 replaces the B4 three-status paragraph with SolveOutcome text: a gap is claimed only against `Bound::Verified`. P3A:615 changes the envelope to `outcome{kind, gap, bound}, cert`. `RawMixPlan` (P3A:129) gains `cert: CertificateRef`. Register row FMT-CAMPAIGN-1 updated. |
| R2B-11 (P3A) | FIXED | P3A:542 retires `CarbonOrigin` in favour of P2's `Co2Origin`, and `SpeciesFlow.origin` (P3A:544) takes it. P3A:438 (ADR-KILN-06) names it. P3A:471 drops the export mapping table: the origin is carried unchanged, `Mixed` is split by shares, origin equals `basis.origin` by construction, and an unknown origin refuses 161. Register row ADR-KILN-06 updated. |
| R2B-03 (P3A `CertScope` citations) | FIXED | P3A:126 (`RawMixPlan.scope`) and the `CampaignPlan.scope` comment (P3A:533–537) cite `fconc-core::receipt` (IR-28 G04). |
| R2E-01 (GATE-SCMNET-01 power register) | FIXED | P3A:1607 adds the FMT-POWER-1 register, set before any pilot. It covers: `ClaimKey{CAP-SCMNET, BL-C2e, population}`, α_i = 0.05/[i(i+1)] on one ledger, and margin m_SCMNET (new OPEN-SCM-7). It sizes K contrasts at α_i/K with power 1 − 0.20/K, floor 80, and the SD at its 90% upper bound. Example: K = 4 at i = 1 gives the factor 17.16, so SNR 0.399 needs 108 clusters. The record prints n_req, the achieved n and the design power; a short budget refuses 613; a short run is not terminal. Outcomes are split per policy, with an IE verdict at n_req only. The design line (P3A:1598) and the register row are updated. |
| G01 audit of every P2 and P3A kill | FIXED | See the next table. |

**Extra fixes found in my own parts:**
- **`IdResolution`.** `fconc-core` had two types named `Resolution`, the rounding one in units and the id-resolution one in ids. The id-resolution type is renamed `IdResolution` (P2:690, 790). It is used nowhere else.
- **GATE-SCM-01.** Its 16–17/20 outcome had no terminal record, so it becomes an IE verdict. Its "≤ 15/20 is `ModelInvalid` and quarantines …" was an unnamed, unregistered kill, which becomes KILL-SCM-2. The gate now states its data-clock design under G02 (P3A:1565–1576).
- **Line width.** A 173-column prose line at P2:1786 (GATE-CONS-01), which xref had missed, is re-wrapped.

## G01 kill audit

| Kill | Part:line | Before (exit, class) | After |
|---|---|---|---|
| KILL-UNIT-1 | P2:672 | Exit: "GATE-UNIT-01 still passes under the fallback", the gate's own pass rule (a). Class `NoMaterialBenefitAtPrecision`. | Residual exit is the default (§36.4), with the fallback's gate named: GATE-UNIT-01 still catches 59/59 under the render-time basis check. That is a criterion on the fallback, not the trigger's negation. The class and Reentry are unchanged. |
| KILL-FCST-1 | P2:1259 | Classes included `InsufficientEvidence` (c). The Month-18 trigger was a planning label. The integrity branch did not say that dependent claims fall (d). Exit: tape witnessed and 0 late. | Fires only on NMBAP, ModelInvalid, ImplementationDefect or ProhibitedAction. A separate "IE verdicts (no kill)" paragraph covers the Month-18 label and a straddling GATE-FCST-03, and the lanes reach Month 24. The integrity branch has no surviving dependent claim and requires GATE-KILL-COHERENCE-01. Residual exit is the default, with its fallback gates (GATE-FCST-01, GATE-CAL-01, monitors). Reentry is unchanged. |
| KILL-CONS-1 | P2:1805 | Class `InsufficientEvidence` (c). Exit: "GATE-CONS-01 and INV-CONS-1 still hold". | The whole record becomes an "IE verdict (no kill)". The id is kept and never reused. Attribution claims for that scope stay refused, the fallback ships, nothing else is quarantined, and GATE-CONS-01 and INV-CONS-1 still hold. It stays `NotRun{no_tenant}` until there is a tenant. Reentry is kept. FX-KILL-CONS-01 and the register rows are updated. |
| KILL-RAW-1 | P3A:204 | `*Exit:*` was a reopen condition (b). "0 in 20 ends `InsufficientEvidence`, kills nothing" (c, G02). | IE verdict at 0/59 with the cost bound reaching materiality. A run under 59 is not terminal: it continues, or the kill fires as `BudgetExceeded`. Residual exit is the default (GATE-RAW-01, GATE-SOLVE-01). The reopen condition moves into Reentry. The part-wide preamble now lists "any IE verdict … residual exit". |
| KILL-KILN-2 | P3A:689 | `*Exit:*` "longer-block design … registered" was a reopen condition (b). Class `ModelInvalid`. | Residual exit is the default (the Shadow forecasts stay witnessed). The reopen condition merges into Reentry. |
| KILL-KILN-1 (a) | P3A:700 | `*Exit:*` "OPEN-KILN-4's reconciliation, or a model revision" was a reopen condition (b). This is a known-answer kill with no dependent-claim rule (d). `ModelInvalid`. | Integrity kill: no claim computed from rung-1 balances survives, and the quarantine names them. Residual exit is the default, made strict: M2 exits only when every dependent claim is quarantined and GATE-KILL-COHERENCE-01 is green. The reopen condition moves into Reentry. |
| KILL-KILN-1 (b) | P3A:710 | "Otherwise it is `InsufficientEvidence` and the array stays" (c). `*Exit:*` "the tripwire fires" (b). | NMBAP only when every probe is at its registered n. An IE verdict at registered n keeps the array, so the one-member claim stays refused. A probe below n is not terminal. Residual exit is the default (tripwire registered). The tripwire moves into Reentry. |
| KILL-MILL-1 | P3A:1027 | "0 in 20 … ends `InsufficientEvidence`, both members stay" (c, G02). `*Exit:*` "tripwire fires" (b). | IE verdict at 0/59 with the loss bound reaching materiality: both members stay scored. A run under 59 is not terminal. Residual exit is the default. The tripwire moves into Reentry. |
| KILL-TERM-1 | P3A:1269 | "A band that straddles zero ends `InsufficientEvidence`" (c). `*Exit:*` "a member set on which the solver wins" (b). | IE verdict for a straddle at the registered seeds and members: the scored claim stays refused and BL-C2d ships. A short run is not terminal. Residual exit is the default (GATE-TERM-01). The reopen condition moves into Reentry. |
| KILL-SCM-1 | P3A:1632 | "Fewer worlds, or a straddling bound, end `InsufficientEvidence`" (c, G02). `*Exit:*` "any world where the join changes a decision" (b). | IE verdict at 0/59 with the bound reaching materiality: the join is kept. A run under 59 is not terminal. Residual exit is the default (GATE-SCM-03). The reopen condition moves into Reentry. |
| KILL-SCM-2 (new) | P3A:1647 | Implicit and unregistered inside GATE-SCM-01: "`Miscalibrated` … is `ModelInvalid`. It quarantines scored supply forecasts". No exit. | New kill with all five fields. Class `ModelInvalid`. Residual exit is the default (GATE-SCM-02, GATE-SCM-03). Reentry: a new process on later releases. Registered. |
| KILL-SCMNET-1 | P3A:1657 | `EconomicallyDominated` only, although the gate named NMBAP too. `*Exit:*` "changed shock regime or cost prior" was a reopen condition (b). | Per policy, with pass precedence. ED when UB < 0, NMBAP when UB < m_SCMNET, and `BudgetExceeded` when n_req is unmet or a straddle has no margin. A straddle at n_req is the gate's IE verdict. Residual exit is the default (GATE-SCM-03). Reentry spends the claim's next α_i. |
| KILL-IW11-LANES (P5B's kill, cited) | P3A:1627 | `DescriptiveOnly{InsufficientEvidence}`, unlabelled. | Labelled "an IE verdict (no kill)". Its skill claims are placed in the IW-11 family. |

The gates below are not kills, but each now has a terminal record:
- GATE-SCM-01's 16–17/20 outcome is an IE verdict.
- GATE-GEN-01 is integrity-class.
- GATE-KILN-SB-01's IE outcome is left unchanged. It is a gate outcome, and G02.2 does not list it for a power line.

## New ids registered

Every id below was checked unused across `plan_parts` with grep before it was added.

| Id | Part | Where it is registered |
|---|---|---|
| KILL-SCM-2 | P3A | §17.8, register row |
| OPEN-SCM-7 | P3A | §17.9 OPEN table, register row |
| FX-GEN-DIVERGE-01 | P2 | §12.6, register row |
| ADR-GUARD-07 | P2 | §11.3, register row |

**New type names (not register ids):** `Co2Origin`, `ProcessCarbon`, `OriginShare` and `Reason`; `CertificateRef`, `AnchorRef` and `AnchoredTime`; `FutilityRule`; and the rename `Resolution` → `IdResolution`.

## Requests to the lead

- **L1 (G09, R2C-05): the "α_i + 2.94 SD" figure misses its own target.**
  - Under the exact binomial, a band of α_i + 2.94 SD admits ≤ 110 and ≤ 295 rejections in 10⁴. An exactly sized test then passes all six regimes with P = 0.9875 at α_i 0.00833 and 0.9867 at 0.025, not ≥ 0.99. The 2.94 comes from the normal approximation, z = 2.9339.
  - I implemented the ruling's intent instead: K_i is the exact binomial quantile at 0.99^{1/6}, which is 111 and 297 (P = 0.9909 and 0.9910), about α_i + 3.0 SD. P is printed on the receipt. The script is `size_band.py` in the scratch directory.
  - Please change "2.94 SD" wherever IR-28 G09, P01 or P7:55 (the M0 simulated leg) quote it.
- **L2 (G09 against G02.3): "fresh α".**
  - G09 says a post-Day-1 test change is a new protocol "with fresh α", and P2 KILL-FCST-1's Reentry says the same. G02.3 says reruns of one claim spend one ledger at α/[i(i+1)].
  - G02's edit list does not name P2, so I followed G09. Applying G02.3 to the forecast lanes would roughly halve the Day-1 α_i at i = 2 and raise n_req.
  - Please rule whether `ClaimKey` ledgers cover the forecast lanes.
- **L3 (G01.4) for kills whose fallback is a simplification.** These are KILL-MILL-1, KILL-KILN-1(b) and KILL-SCM-1.
  - Read literally, "the named fallback ships" would drop a truth member, a probe array or the plant join on inconclusive evidence. P3A:380–382 forbids exactly that: "An underpowered probe that fails to flip an axis never removes it".
  - I therefore wrote these three IE verdicts as follows: the simplification claim ("one member suffices") stays refused, the richer model stays scored, and nothing is quarantined.
  - KILL-TERM-1, KILL-RAW-1, KILL-SCMNET-1 and KILL-FCST-1 follow G01.4 literally: the claim stays refused and the fallback ships.
  - Please confirm this reading in P6 §36.2 and §36.4, or amend the wording.
- **L4: KILL-FCST-1 is no longer IE-capable.**
  - Restate it in P01 §1.4 (P01:256), BET-3 and App D:46, the P6 §36.4 example (P6:75), and P7 §41.4–§41.5 and P7:146.
  - The Month-18 label and an underpowered GATE-FCST-03 are IE verdicts, and the lanes reach Month 24.
- **L5: KILL-CONS-1 is now an IE-verdict record.**
  - It keeps its `KILL-` id, so the §38 index will list it, with the meaning "IE verdict, no kill".
  - P7 (lines 39 and 67, as cited in round 2) and App G's FailureClass entry should treat it as a verdict.
- **L6: KILL-SCM-2 is new (M2).** Add it to P7's M2 kills list and to App G. GATE-SCM-01 needs `ie_allowed` as a data-clock gate in `registries/gates.toml` (App H), and GATE-SCMNET-01 needs `ie_allowed` with its power line.
- **L7 (R2D-02): OPEN-FCST-1 is due in Week 1.**
  - Add it to BD-001's owner questions and to P7 §41.1.
  - The Week-1 tape bead (BD-002a) should include the FX-INF-NULL-01 harness, because GATE-FCST-SIZE-01 now runs before the Day-1 seal.
- **L8 (R2D-04): GATE-GEN-01 is integrity-class.** P01 §5.4's CAP-GENEALOGY row can say "integrity gate, passes or blocks". FX-GEN-DIVERGE-01 (M1) supplies the divergence leg that R2A-08's M2 Explanation leg needs.
- **L9 (G05): IR-27 F26's text.** P2 ADR-GUARD-07 now holds the extended rule and the registered spelling-exception list. Please make F26 cite it.
- **L10 (G04): spine §S8 row 1.** Besides `receipt`, `conduct` and `seam`, `fconc-core` now hosts:
  - `Co2Origin`, in `::units`;
  - `CertificateRef` and `AnchorRef`, in `::ids`;
  - `AnchoredTime`, in `::time`.
- **L11 (R2B-17): App I.** P2's 40 register rows now carry "exit 3". The App I preamble can drop its section-default caveat for P2's codes.

## Requests to other parts

- **P4.**
  - FX-ENV-EX-01 already lists all four failing reasons in P2's `Reason` order. Keep that order if the example changes.
  - Check that §29.5's `Envelope` spells `status`, `mode` and `freshness` as ADR-GUARD-07 registers them.
  - P4 §28.8 cites P2 §12.4's `AnchoredTime`, which is now defined there.
- **P3B.**
  - `LoadEvent` (FMT-LOADEV-1, P2:799 and 795) uses `RejectReason` and `LotRef`. Neither is defined in any part. Please home them: `RejectReason` in `fconc-core::conduct`, and `LotRef` in `fconc-core::ids` or as an alias of `LotId`.
  - P2 now cites `TermSource`, `ClockAnchor`, `ReturnReason` and `ReturnDisposition` in `fconc-core::conduct` (P3B §19.12).
- **P3C.** `SpeciesMass.origin` already takes `Co2Origin`. Make sure no text still maps `Calcination` or `ElectricityIndirect` at runtime, since P3A's export no longer maps anything. Use `ConcreteTime` or `AnchoredTime` (P2 §12.4) for any remaining `Instant` fields (R2B-21).
- **P5A.**
  - Add atlas and module rows for `fconc-core::units` (`Co2Origin`), `::ids` (`CertificateRef`, `AnchorRef`) and `::time` (`AnchoredTime`).
  - P2 ADR-LEDGER-06 now names `FaIntentState`.
  - The new read-only verb `fconc id evidence` (P2 §9.7) needs a gen-verbs maturity and module tag (R2B-12).
- **P5B.**
  - The P5B:574 disposition row for KILL-FCST-1 should match P2:1259: no IE class, and IE verdicts for the Month-18 label and a straddling GATE-FCST-03.
  - GATE-FCST-01 (P5B:502–505) should give each IW-11 lane α_i = 0.025/3 in its own family (P2 ADR-FCST-05), with the FWER printed on every IW-11 claim.
  - KILL-IW11-LANES should be labelled an IE verdict (no kill).
  - P5B §33.4's lane fields should carry `futility` and `size_receipt` (P2 §10.4 `LaneStatus`).

## Checks

All commands were run from the repository root. Paths are under `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/r2fix_P2_P3A/`.

**Commands run:**
- Baseline, before any edit:
  - `python3 -I planning/tools/integrate/assemble.py --out …/base_plan.md --stats`
  - `python3 -I planning/tools/integrate/xref.py …/base_plan.md`
- After the edits:
  - `python3 -I planning/tools/integrate/assemble.py --out …/r2fix_plan.md --stats`
  - `python3 -I planning/tools/integrate/xref.py …/r2fix_plan.md`
- Also run:
  - a `python3 -I` width scan of P2 and P3A, covering prose and code lines;
  - `python3 -I …/size_band.py` for the exact binomial band;
  - an inline z-quantile check of the SCMNET factor: 17.161 at K = 4, i = 1, so 108 clusters at SNR 0.399.

| Check | Baseline | After |
|---|---|---|
| Assembled plan | 16,416 lines | 17,301 lines, 1,603,041 bytes (other fixers and the lead are editing in parallel) |
| Undefined ids (xref) | 49 | 49, the same B6/B7-era list. None is from P2 or P3A. |
| Undefined FCONC-REF codes | 0 | 0 |
| Dangling § refs | 7 | 7 (§395, §45, §6.3, §6.4, §6.9, §613, §70917). None is from these edits. |
| Prose lines over 118 columns | 0 | 0 |
| P2 and P3A width scan | — | 0 prose lines and 0 code lines over 118 |

## Round 2b

This round applies the requests that the other fixers addressed to P2 and P3A (in FIX_R2_P3B_P3C, FIX_R2_P4 and
FIX_R2_P5A_P5B), and lead decisions D1–D7. Each request was checked against the current text before any edit.
Only P2.md and P3A.md were edited.

| Request | Source | Verdict | Change (part:line) |
|---|---|---|---|
| Name the effect-state enum `EffectState` in §11.4 | P4 | FIXED | P2:1437 defines `pub enum EffectState { NoEffect, PartialRecoverable, EffectUnknown }`, which P4 §29.5's `EffectStateBlock.state` names. The §11.4 spelling bullet (P2:1463) names it and states that its wire values are registered renames. |
| List `Status`, `ClockMode` and `Freshness` in ADR-GUARD-07 | P4 | FIXED | P2:1398 lists `Status {Ok, Degraded, Refused, Failed}`, `ClockMode {Paced, Wall}` and `Freshness {Current, Stale}`, each with its snake_case values. P2:1401 lists `EffectState`. |
| §12.4 AnchoredTime comment names `ExecutionPermission.not_after` | P4 | FIXED | P2:1753 names P4 §28.5's `ExecutionPermission.not_after` beside §28.8's `Ratification`. |
| Stale CarbonState comment at about P2:1675 | P3B_P3C | ALREADY DONE (round 2) | P2:1737 already says "the one definition (IR-28 G04): P3C §24.4's ElementalCarbon cites it". |
| Define `BiTime` once in §12 (D6) | P3B_P3C, D6 | FIXED | P2:1754 defines `pub struct BiTime { pub valid: ConcreteTime, pub recorded: ConcreteTime }` in `fconc-core::time`, as the two-axis projection of `QuadStamp`. FMT-GEN-1's `GenEdge` and P3C's records cite it. The persisted time list (P2:1752) now includes BiTime. |
| `RejectReason` is P3B's (D6); cite it | P3B_P3C, D6 | FIXED | The `LoadEvent` comment (P2:794) and the FMT-TICKET-1 paragraph (P2:809) list `RejectReason` among P3B's `fconc-core::conduct` types. |
| `LotRef`: use `LotId` or define it in `fconc-core::ids` (D6) | P3B_P3C, D6 | FIXED | `LotId` was used in P3A, P3B and P3C but defined in no part. P2 adds it to the §9.4 id table (P2:768), in `fconc-core::ids`: any material lot, into which `CementLotId` and `ScmLotId` widen losslessly. `LoadEvent::Batched` uses `LotId` (P2:797), so P2 no longer names `LotRef`. |
| The `OutboxState` comment points to `FaIntentState` | P5A_P5B | ALREADY DONE (round 2) | P2:1744 and P2:1647. |
| KILL-FCST-1 has no IE class | P5A_P5B | ALREADY DONE (round 2) | P2:1268. Its classes are NMBAP, ModelInvalid, ImplementationDefect and ProhibitedAction. The Month-18 label and a straddling GATE-FCST-03 are IE verdicts. |
| ADR-FCST-05 states the IW-11 second family | P5A_P5B | ALREADY DONE (round 2) | P2:1010: FWER ≤ 0.025, 0.025/3 = 0.00833 per lane, printed on every IW-11 claim. |
| D2: replace "fresh α" for the forecast lanes | D1, D2 | FIXED | P2:1017 adds a "Later registrations" rule to ADR-FCST-05: each lane has one `ClaimKey` ledger, with α₁ = 0.00833 and α_i = 2α₁/[i(i+1)], so α₂ = α₁/3 = 0.00278. A lane spends at most 2α₁ = 0.0167, and each family stays at FWER ≤ 0.05 over all registrations, with ≤ 0.025 on Day 1 alone. KILL-FCST-1's Reentry (P2:1295) and GATE-FCST-SIZE-01's post-Day-1 test change (P2:1234) now spend the lane's next α_i. "Fresh α" remains only in sentences that rule it out. The ADR-FCST-05 register row is updated. In P3A, GATE-SCMNET-01's ledger (P3A:1610) and KILL-SCMNET-1's Reentry are restated in D1's form, with unchanged numbers: α₁ = 0.025, α₂ = 0.0083, total 0.05. |
| D7: no text says 2.94 SD | D7 | FIXED | P2:1223 now describes the rejected normal-approximation band by its counts (110 and 295, P = 0.987), without the 2.94 figure. GATE-FCST-SIZE-01 cites IR-28 D7. A search of P2 and P3A finds no "2.94". |
| `CarbonOrigin` fully replaced by `Co2Origin` | P3B_P3C | ALREADY DONE (round 2) | P3A's former lines 429 and 527–528 were replaced in round 2. `CarbonOrigin` now appears only in the retirement notes at P3A:544 and in the ADR-KILN-06 row. |
| D3 wording for KILL-MILL-1, KILL-KILN-1(b) and KILL-SCM-1 | D3 | FIXED | Each IE verdict now reads: an IE verdict never removes modelling content; it refuses the simplification claim, keeps the richer model scored, and quarantines nothing (IR-28 D3). See P3A:1031, P3A:714 and P3A:1637. |
| D3 also covers KILL-RAW-1 | D3 (found while checking) | FIXED | KILL-RAW-1's fallback drops the joint-set model from scoring, which is a simplification ("a model", in D3's words). Its IE verdict (P3A:212) therefore keeps the scenario-robust model scored, refuses the claim that point assays suffice, and quarantines nothing. This matches the pre-round-2 "kills nothing". The register row is updated. KILL-TERM-1, KILL-SCMNET-1 and KILL-FCST-1 fall back to baseline policies, not simplified models, so they keep G01.4's literal form. |

**For P3B.** P3B:402 (`WaterLedger.free_agg`) still names `LotRef`. Under D6 it should be `LotId`, now in P2 §9.4.
P3B should also host `RejectReason` in `fconc-core::conduct`, which P2 now cites.

**Checks for round 2b.** All commands were run from the repository root, with the same scratch path as before.

| Check | Result |
|---|---|
| `python3 -I planning/tools/integrate/assemble.py --out …/r2b_plan.md --stats` | 17,325 lines, 1,605,894 bytes |
| `python3 -I planning/tools/integrate/xref.py …/r2b_plan.md` | undefined ids 49 (unchanged); undefined FCONC-REF codes 0; dangling § refs 7 (unchanged); prose lines over 118 columns 0 |
| `python3 -I` width scan of P2 and P3A (prose and code) | 0 lines over 118 columns |

## Round 2c

This round covers the residuals in P2 and P3A that VERIFY_R2_1 and VERIFY_R2_2 found. Each was checked against the
current text first, and all were confirmed. The type homes follow the lead's decisions exactly. Only P2.md and
P3A.md were edited.

| Item | Verdict | Change (part:line) |
|---|---|---|
| 1. V2-01: GATE-KILN-SB-01 ends IE with no registered design | FIXED, by adding a power register | I chose the power register over a pass-or-fail rule. P3A:688 splits the gate into two legs. The design leg passes or blocks: the bias must be ≤ 25% of the 2% effect, and KILL-KILN-2 fires `ModelInvalid` otherwise. The efficacy leg is `ie_allowed`, with an FMT-POWER-1 register: `ClaimKey{FC-2 switchback fuel saving, control arm, FC-2 Sim kiln worlds}`; α₁ = 0.025 one-sided under D1 (α₂ = 0.0083); effect 2% of fuel, margin 0, and planning Δ = 2% − 0.5% bias bound = 1.5%. n_req = max(30, ⌈7.849/SNR²⌉), with the SD at its 90% upper bound: 3.0% needs 32 seeds and 4.5% needs 71 (`python3 -I`); at α₂ the factor is 10.47. Power is 0.80. A lower bound above 0 passes; a straddle at n_req is an IE verdict, never "no saving"; an interval wholly below 0 fires `EconomicallyDominated`; a run short of n_req is not terminal, or fires `BudgetExceeded`. KILL-KILN-2 (P3A:708) gains these efficacy classes. Both register rows are updated. |
| 2. R2B-09: the `BalanceKind` / `ReactionExtent` layering cycle | FIXED | P2:1766–1769 defines `BalanceKind` and `ReactionExtent` once, in `fconc-core::units`. P2:1752 marks BalanceKind's old `fconc-ledger` position as moved (IR-28 G04), and FMT-CONS-1 still serializes it. P3A:553 replaces the definition with a "moved" note that keeps the original field list. P3A:543 cites P2's `fconc-core::units` and says why no world→ledger edge is needed. The comment names `Element`, `Species` and `HeatingValueBasis` as `fconc-core::units` names from the formula registry, and `ReactionId` as a `fconc-core::ids` id. |
| 3. V1-02: `ToolchainPin` | FIXED | P2:1771 defines `pub struct ToolchainPin { channel: ToolchainChannel, version: String, target: String }` and `ToolchainChannel { Stable, Beta, Nightly }` in `fconc-core::det`. `NumericProfile.toolchain` cites it, and P5A's `SubstrateBlock` reference to P2 §12.4 now resolves. |
| 4a. `CivilDate` and `CivilMonth` as types | FIXED | P2:1786–1792 defines `CivilDate { year, month, day, calendar }`, `CivilMonth { year, month, calendar }` and `CalendarRef { Site(PlantId), Publisher(SourceId) }` in `fconc-core::time`. The wire forms are `{"date":"YYYY-MM-DD","calendar":…}` and `{"month":"YYYY-MM",…}` (ISO 8601). Comparison or arithmetic with `ConcreteTime` goes through the calendar's projection (237 when unpinned). P2:628 (ADR-UNIT-12) now cites the types. |
| 4b. P3A `Date`, `YearMonth` and `Duration` | FIXED | `Date` became `CivilDate` at P3A:1510 (`Retired.actual`) and P3A:1526 (`ListObservation.edition_date`, `as_of`). `YearMonth` became `CivilMonth` at P3A:1510 (`Announced.planned`); it was found by the extra check. `Duration` became `Span` at P3A:531 (`hours`), P3A:950 (`Changeover.time`), P3A:1215 (`Laytime.free`, `used`) and P3A:1520 and 1522 (`lead`). A grep finds no `Date`, `Duration`, `YearMonth`, `Instant` or `Timestamp` type left in P3A or P2. P2:579's `Support` variant `Instant` is a support kind, not a type, and is left unchanged. |
| 5. Report gates (P6 §36.2 rule 8) | FIXED | Each now states that it is a report gate, that it passes when its report is produced to spec, and that an IE value inside the report is the report's verdict. The bullet "Labels that are not a gate's verdict" is cited. GATE-ID-CAL-01 is at P2:903, GATE-DATA-RHO-01 at P2:1206 and GATE-CAL-01 at P2:1261. Their register rows are updated. |
| 6. Kill IE audit (G02) | FIXED | See the table below. |

**Kill IE audit.** Each IE branch is either (a) a gate's own IE result or (b) a kill-only IE record (`ie_only`).

| Kill | IE branch | Route | Text and register row |
|---|---|---|---|
| KILL-FCST-1 | Month-18 label; GATE-FCST-03 straddle; futility retirement | The label is GATE-DATA-RHO-01's report verdict (a rule-8 report gate). The straddle and the retirement are (a), GATE-FCST-03's own IE: it is `ie_allowed` as one of the forecast lanes' gates, with a data-clock design fixed on Day 1 (test, α_i and its ledger, δ_min, futility rule, n_req, power 0.80 at 0.3σ). | P2:1298; row P2:2210 |
| KILL-CONS-1 | The whole record | (b) `ie_only`. GATE-CONS-01 is integrity-class, and the trigger is a determination over a registered qualification period with no test design. | P2:1861; row "IE record only (ie_only)" |
| KILL-RAW-1 | 0/59 with the cost bound reaching materiality | (b) `ie_only`: the comparison is the kill's own and reads no gate. Its fixed-bar 59-world design is kept. | P3A:217; row |
| KILL-KILN-1 (b) | Probes at registered n, with the loss bound reaching materiality | (a) GATE-GYM-OA-01's probe leg, already `ie_allowed` on P4's design. It keeps the axis (G09). | P3A:740; row |
| KILL-KILN-2 | Efficacy straddle | (a) GATE-KILN-SB-01's efficacy leg, new (item 1). | P3A:688, 708; rows |
| KILL-MILL-1 | 0/59 with the loss bound reaching materiality | (b) `ie_only` | P3A:1059; row |
| KILL-TERM-1 | Straddle at the registered seeds and members | (b) `ie_only`. GATE-TERM-01 and PC-TERM-FILL-01 pass or fail. | P3A:1302; row |
| KILL-SCM-1 | 0/59 with the value-loss bound reaching materiality | (b) `ie_only` | P3A:1671; row |
| KILL-SCM-2 | None (it fires only on `Miscalibrated`) | Its gate's IE is (a), GATE-SCM-01's data-clock design, already `ie_allowed`. I also added D5: fewer than 2 eligible plant-years records `NotRun{too_few_units}`, because no CP90 interval can exclude 0.90 below n = 2. | P3A:1606; row |
| KILL-SCMNET-1 | None of its own; the straddle at n_req | (a) GATE-SCMNET-01, already `ie_allowed`, with its power register | unchanged |
| KILL-UNIT-1, KILL-KILN-1 (a) | None | — | — |

**For the lead:**
- **`ie_allowed`.** Add GATE-KILN-SB-01's efficacy leg to App H. GATE-SCM-01, GATE-SCMNET-01, GATE-GYM-OA-01's probe leg and GATE-FCST-03 (as a forecast lane gate) are already listed.
- **`ie_only` in `kills.toml`.** Mark KILL-CONS-1, KILL-RAW-1, KILL-MILL-1, KILL-TERM-1 and KILL-SCM-1.
- **Not in this round's list: V1-03.** P2's `Reason` collides with P3C's `EvidenceState::Indeterminate { reason: Reason }`. I left `Reason` unchanged, because the homes were fixed this round. If the lead prefers a rename, `NonDecisionReason` would touch only P2 §11.3, INV-ENV-1 and ADR-GUARD-07.

**Checks for round 2c.** All commands were run from the repository root.

| Check | Result |
|---|---|
| `python3 -I planning/tools/integrate/assemble.py --out …/r2c_plan.md --stats` | 17,615 lines |
| `python3 -I planning/tools/integrate/xref.py …/r2c_plan.md` | undefined ids 49 (unchanged); undefined FCONC-REF codes 0; dangling § refs 7 (unchanged); prose lines over 118 columns 0 |
| `python3 -I` width scan of P2 and P3A | 0 lines over 118 columns |
