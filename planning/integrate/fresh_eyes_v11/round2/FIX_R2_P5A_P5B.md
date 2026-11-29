# FIX_R2_P5A_P5B: round-2 part fixer, P5A and P5B

Fixer P5A_P5B. Write scope: `plan_parts/P5A.md` and `plan_parts/P5B.md`, plus this file. I verified each finding
against the current text before changing anything, applied the rulings in `LEAD_RULINGS_R2.md` (recorded as IR-28),
and audited every kill in both parts against G01. Nothing was deleted. Retired wording survives as Reentry text or as
a labelled IE verdict, and every kill id is kept. Line numbers are those of the files after the fixes.

**Counts.** 26 findings assigned: 26 FIXED, 0 PARTIAL, 0 REJECTED. Every one checked out against the text. The G01
audit covered 20 kills: 7 in P5A, 11 in P5B and 2 new in P5B. 15 were changed: 2 in P5A and 13 in P5B, counting the
2 new ones. 5 were already compliant. KILL-FA-LOOP (P5A:1610) is only a pointer to P3C §25 and is not counted.

## Findings

| Finding | Verdict (FIXED, PARTIAL or REJECTED) | Change (part:line) |
|---|---|---|
| R2A-02 | FIXED | P5A:780–781, the gate rows. P5A:804–820 has the one-sided CP bands on one α ledger per claim: n = 50 at α_1 = 0.025; the n = 100 resample at α_2 = 0.0083, which gives SOLVE-02 pass at k ≥ 80, shortfall at k ≤ 69 and IE at 70–79, and SOLVE-03 pass at k ≥ 90, shortfall at k ≤ 81 and IE at 82–89. Also there: the deadline for the resample (before the M2 review), and a second IE that is terminal and ships `VerifiedGap`. P5A:821–826, the power register. P5A:827–838, KILL-DECOMP now covers SOLVE-03 and the B&B family, plus a run short of its n, with an integrity clause. Registers at P5A:1873–1875. |
| R2A-12 | FIXED | P5A:1561, the GATE-FQ-IFACE-01 row: "M3 at the latest, else KILL-FQ-BYREF fires". P5A:1596–1605, KILL-FQ-BYREF gains the trigger "no sibling revision with stable ids by M3" (`MissingAccess`), with the fallback unchanged and the default residual exit. Registers at P5A:1997 and 2012. |
| R2A-15 | FIXED | P5A:488–496: KILL-CORE's 10% is of the agent-hours recorded on the M0 beads (G11). Register at P5A:1831. |
| R2B-03 | FIXED (P5A side) | P5A:576, atlas row 1, adds `receipt` (`Receipt`, `CertScope`, `DeterminismClaim`, `ReceiptDisposition`; FMT-RECEIPT-1), `conduct` and `seam`. P5A:596 is the core maturity row. P5A:615–616 says the M0 sealer reads the receipt types from core. P5A:644–649 holds the rule on type homes. |
| R2B-09 | FIXED (P5A side) | P5A:641–643: the law gains `fconc-materials` → `fconc-wire` (`licence_screen` reads `SourceRights`). P5A:1420–1425: `SeamOwnership` gets its own `// fconc-core::seam` header with `PitRole` and `Sibling`. |
| R2B-12 | FIXED (P5A side) | P5A:596–612: a maturity row for every crate, covering wire, ledger, runtime, cli, mirror/ingest, xtask/labtests and the M2–M4 crates. P5A:627–638 replaces the `gen-verbs` rule. AP is needed for verbs that write, score, prepare an effect or answer; IV for read-only verify verbs (`mirror verify`, `solve verify`); a capability's verbs also need their `ReleaseContract` engineering status. Each verb row is tagged with its milestone and backing module, and a refusal whose verb is not yet generated carries `fix_cmd: null` plus `fix_hint`. I wrote "the maturity the verb's registry row requires" rather than the finding's "its `release_contract` names", because a verb has no `release_contract` field (P4 ADR-AUTH-10 sets contracts per capability). |
| R2B-14 | FIXED | P5A:1411–1412 add a fieldless `FaIntentStateKind`. P5A:1514–1518 change the `fa{}` block to `state: FaIntentStateKind` and drop `fc_exit`, so each value has one location (IR-26 L1). |
| R2B-15 | FIXED (P5A side) | P5A:1316–1318 and 1407–1410: P5A's `OutboxState` is renamed `FaIntentState`, and P2's `OutboxState` keeps its name. |
| R2B-18 | FIXED | P5A:757–759: `fconc solve explain <id>` is added to §31.7's verbs (read only, M1, `fconc-solve`). |
| R2A-03 | FIXED | P5B:1347–1365: GATE-OBS-01 gains an IUT statistic, a power register and outcomes, including IE with the identifiability-map and act-now fallback. P5B:1396–1398 and 1426: IE is dropped from KILL-OBS-1's classes, and its residual exit is now the default. |
| R2A-06 | FIXED | P5B:530–537: what happens when KILL-WEDGE-SPLIT fires (the gates move to §41.3; t0 ≈ Month 12). P5B:575, its residual exit per G07.3. P5B:1155 and 1174 tag the ER-02 and CAP-01 headers "or M2 under KILL-WEDGE-SPLIT". P5B:1317–1319 give GATE-TWIN-LANE-01's outcome under the kill. Register at P5B:1762. |
| R2A-07 | FIXED | P5B:1265–1284: GATE-TWIN-COUNTY-01 is data-conditional, with `NotRun{no_target}`, an IUT against both baselines, a power register and outcomes. P5B:1399–1403 and 1427 add the new KILL-TWIN-COUNTY. P5B:1440 extends OPEN-TWIN-COUNTY with the design and the NotRun default. Registers at P5B:1753, 1771 and 1788. |
| R2A-13 | FIXED | P5B:1294–1302: the clock counts from t0, the twin's first registered forecast. The 12th print lands at t0 + 12 to 14.5, so Month 17–20.5 for t0 at Month 5–6. Fewer than 12 scored prints at M3 is an IE verdict. |
| R2A-16 | FIXED | P5B:546–554: BET-DATA-1 counts from the Day-1 tape, so the 12th first print lands 12.0–13.0 months after Day 1 (by Month 12 only 1.5% of the time, `python3 -I`). It is therefore decided at M3, and F23's Month 14 applies to the twin only. Register at P5B:1793. |
| R2B-02 | FIXED | P5B:384–397 (§33.8) and 1123–1134 (§34.8) now cite P4 §29.5's `Envelope`. Digests move into `data`. The class and states sit only in `epistemic`. A refusal is `RefusalBody` plus `RefusalExplanation`, `exit` is top-level only, and the warning is `AT_RISK`, not `GHGRP_AT_RISK`. |
| R2B-19 | FIXED | P5B:888–893: `EmpiricalCalibration` now has `NotAssessed`, `InsufficientEvidence{report, n_units}`, `Calibrated{report}` and `Miscalibrated{report, strata}`, so `CalibrationFlag` can be computed from it variant for variant. |
| R2C-02 | FIXED | P5B:1290–1323: the clock as for R2A-13. The deciding date is the M3 review, with one rerun at M4 on the ledger. `TestSpec` and `δ_min` are registered at t0, and the IUT runs in the internal family "twin admission". |
| R2C-07 | FIXED | P5B:420: RL-CON-03 reads "M24 MDE at `α_i` ≈ 0.32–0.70 SD", rescaled from C079 by 1.155, with registration from M3, so the figure is conservative. |
| R2C-08 | FIXED | P5B:1347–1350: GATE-OBS-01 passes iff each of the 6 (class × metric) paired lower bounds is > 0 at α = 0.05; nothing is pooled and there is no any-of rule. P5B:1351–1354: seeds are preflight-sized for the weakest class. P5B:1412: BET-OBS-1 reads one of the six contrasts. |
| R2D-01 | FIXED (P5B side) | P5B:574: KILL-FCST-1's row follows G09. It fires only on NMBP, ModelInvalid, ImplementationDefect or ProhibitedAction. The Month-18 label, a straddling interval and an underpowered GATE-FCST-03 are IE verdicts, and the Day-1 lanes still reach Month 24. A witness breach carries the integrity clause. Also P5B:499–502 and 516–519. |
| R2D-08 | FIXED | P5B:488–489: "which holds FWER ≤ 0.025, where three unsplit tests would give 1 − 0.975³ = 0.0731". |
| R2E-01 | FIXED (P5B lines) | P5B:1355–1358 is GATE-OBS-01's power register and P5B:1310–1316 is GATE-TWIN-LANE-01's. At T = 12 the per-lane power is 0.18, the joint power 0.03–0.18, and 0.80 needs δ ≈ 0.81σ. At M4 (T ≈ 16, α_2) it is 0.12. GATE-TWIN-COUNTY-01 also gets one, at P5B:1277–1280. |
| R2E-04 | FIXED (P5B side) | P5B:944–963: `VoiRealized` (`evaluation_only`) and `VoiFamilyAggregate`. P5B:850–857: the after-close, ≥ k (OPEN-GYM-14), no-restore and cumulative-release-ledger rules. Also P5B:1043 (INV-TWIN-9), 1105–1111 (`observe record`/`ledger`), 1139 (the Sim row) and 1081 (the 819 fix hint). |
| R2E-10 | FIXED | P5B:1359–1365 and 1426: IE on GATE-OBS-01 is a terminal verdict that quarantines nothing. KILL-OBS-1 is `NoMaterialBenefitAtPrecision` against `Δ_obs` (new OPEN-OBS-2 at P5B:1444), `EconomicallyDominated` or `BudgetExceeded`. |
| R2E-12 | FIXED (P5B side) | P5B:506–511 make the IW-11 lanes a second `TestFamily` (FWER ≤ 0.025, α_i = 0.025/3, printed on every IW-11 claim). P5B:538–545 and 576: KILL-IW11-LANES uses it, and `n_eff < 30` is an IE verdict. |
| R2E-13 | FIXED | P5B:1290–1309: α is stated, the IUT requires both lanes, and reruns have a spending rule. There is one ledger with α = 0.05 per lane: 0.025 at M3 and 0.00833 at M4, with exactly two looks. The overlap of the M4 look with the M3 data is covered by the spending. |

## G01 kill audit

| Kill | Part:line | Before (exit, class) | After |
|---|---|---|---|
| KILL-AS | P5A:477 | "M0 exits with the failure recorded, the fallback green and the claim withdrawn from robot-docs"; ImplementationDefect; Reentry labelled | No change: these are real criteria, and the kill is not integrity-class. |
| KILL-FSQL-MAIN | P5A:484 | "GATE-LEDGER-01 green with projections in ingest" (the fallback's gate); PolicyIneligible; Reentry labelled | No change. |
| KILL-CORE | P5A:488 | "GATE-CORE-01 green with its exceptions"; BudgetExceeded; 10% of an undefined figure | The denominator is now M0 bead agent-hours (G11). The exit is named as §36.4's default, with the fallback's own gate (the reviewed rows plus listed exceptions). "No score from that crate survives" is added. |
| KILL-DECOMP | P5A:827 | "M2 exits with the Campaign desk advising on verified-gap plans"; ImplementationDefect/BudgetExceeded; SOLVE-02 only | Covers SOLVE-03, and a run short of its n (BudgetExceeded). Default exit with GATE-SOLVE-CERT-01 named. On a rejected certificate, no exact or gap claim citing that family's certificates survives (integrity). A second IE is a terminal IE verdict. |
| KILL-UPSTREAM | P5A:1150 | "M2 exits with every consumed cementitious claim admitted from cemdb and labelled local"; MissingAccess/PolicyIneligible | No change: real criteria. |
| KILL-FC-FSIM-CONSUME | P5A:1160 | **No residual exit**; PolicyIneligible | Default (§36.4), with INV-SUB-6, GATE-LIFT-01 and 550 named. |
| KILL-FQ-BYREF | P5A:1596 | "every copied value carries its row provenance"; MissingAccess | New M3 trigger (G08). Default exit with the copied-provenance check and GATE-FQ-IFACE-00's diff, and the fired kill is GATE-FQ-IFACE-01's terminal record at M3. |
| KILL-DATA-LIC | P5B:572 | GATE-DATA-01's own pass rule (circular); ImplementationDefect/ProhibitedAction | Integrity form. No dependent claim survives, GATE-KILL-COHERENCE-01 is green, and the fallback's checks are named (GATE-DATA-02). The old pass rule moves into Reentry. |
| KILL-DATA-GHGRP | P5B:573 | "A late release inside policy, or none for repeal" (circular); MissingAccess | Default (§36.4) with the fallback sources mirrored (GATE-DATA-02). The late-release and successor conditions move to Reentry. |
| KILL-FCST-1 (P2's kill; P5B row) | P5B:574 | Tape witnessed (GATE-FCST-01); class list **included InsufficientEvidence** | The class list is G09's four. The IE cases are labelled IE verdicts. Default exit with GATE-FCST-01 named, plus the integrity clause on a witness breach. |
| KILL-WEDGE-SPLIT | P5B:575 | "Census completes inside its budget" (the negation of the trigger); BudgetExceeded | G07.3's exit: M1 exits with the mirror, types, Day-1 tape and GATE-DATA-RHO-01 green, and the ER/CAP gates move to §41.3. |
| KILL-IW11-LANES | P5B:576 | "`n_eff ≥ 30`, or a new design" (a reopen condition); class **included InsufficientEvidence** | Class NMBP only, and `n_eff < 30` is an IE verdict. Default exit. The `n_eff ≥ 30` analysis moves into Reentry, on the same ledger. |
| KILL-TWIN-ER | P5B:1421 | The gates' pass rules (circular); MissingAccess/ImplementationDefect | Default exit with GATE-TWIN-CAPM-01 and IDENT-01 named, plus an integrity clause for a failed known answer (Ste. Genevieve, 93-plant). The pass rules move to Reentry. |
| KILL-TWIN-CAP | P5B:1422 | The gate's pass rule (circular); class **included InsufficientEvidence** | ModelInvalid only. Fewer than 3 companies is an IE verdict, and below 50 units is coverage-only IE (also P5B:1196–1202). Default exit. The pass rule moves to Reentry. |
| KILL-TWIN-FLOW | P5B:1423 | The gate's pass rule (circular); ModelInvalid | Default exit with GATE-TWIN-CLOSE-01 and AGG-01 named. The pass rule moves to Reentry. |
| KILL-TWIN-DEMOTE | P5B:1383, 1424 | "Identified share above 20%" (the negation of the trigger); class **InsufficientEvidence only** | Relabelled "IE verdict (no kill)" per G01.4. The id is kept, the fallback ships, and the old exit moves into Reentry. |
| KILL-TWIN-COLLAPSE | P5B:1425 | **"—"** (no exit); NMBP | Default exit: the ReductionTest is recorded and GATE-TWIN-COLLAPSE-01 is green with the stress worlds retained. |
| KILL-OBS-1 | P5B:1396, 1426 | "`GATE-OBS-01` pass" (circular); class **included InsufficientEvidence** | NMBP vs `Δ_obs`, EconomicallyDominated or BudgetExceeded. IE is the gate's verdict. Default exit with GATE-OBS-03 and AGG-01 named. |
| KILL-TWIN-COUNTY (new) | P5B:1399, 1427 | — | NMBP, ModelInvalid, BudgetExceeded or ImplementationDefect (a known answer). Default exit, plus the integrity clause. |
| KILL-TWIN-LANE (new) | P5B:1404, 1428 | — | NMBP on a decided loss. IE stays the gate's verdict. Default exit with 806 in force. |

The rule statement is now in each part's kill-disposition intro: P5A:465–474 (§30.11, which §32.9 and §35.8 cite)
and P5B:556–567 (§33.9, which §34.9 cites).

## New ids registered

- `KILL-TWIN-COUNTY` (P5B:1771). It gives a terminal record for GATE-TWIN-COUNTY-01's losing run (G08).
- `KILL-TWIN-LANE` (P5B:1772). It gives a terminal record for a decided loss on GATE-TWIN-LANE-01 (G01).
- `OPEN-OBS-2` (P5B:1444, register at 1792). This is GATE-OBS-01's registered advantage `Δ_obs`, the one G09 requires.
  The Modeling lead owns it, due M1 before the preflight. Without it, NMBP cannot fire, the preflight sizes at 0.3 SD
  and a null result is IE.

Before using them I checked all three with `rg` across `plan_parts`; none was in use. New types with no id:
`FaIntentStateKind`, `PitRole`, `Sibling` (P5A), `VoiRealized` and `VoiFamilyAggregate` (P5B). `FaIntentState` is a
rename. No code was reused.

## Requests to the lead

1. **The OBS-01 α ledger.** G09 sets α = 0.05 per contrast for the first run, while G02.3 spends α_i = α/[i(i+1)],
   which gives α_1 = α/2. To meet both, P5B:1355–1358 sets the claim's ledger at α = 0.10, so α_1 = 0.05 and a rerun
   gets α_2 = 0.0167. P4's VOI-01 (P4:1258–1261) instead writes "α_i = 0.05/[i(i+1)] on a rerun", which totals
   0.075. The two gates share one statistic, so please rule on one rerun schedule. P5B owns the statistic and will
   follow the ruling.
2. **App H `registries/gates.toml`.** Mark these `ie_allowed`: GATE-SOLVE-02, GATE-SOLVE-03, GATE-OBS-01,
   GATE-TWIN-LANE-01, GATE-TWIN-COUNTY-01, and GATE-TWIN-CAP-01 for its company-count branch only.
3. **G02.2's power-register list.** Add GATE-TWIN-COUNTY-01 (its line is P5B:1277–1280). Also rule whether
   GATE-TWIN-CAP-01's "fewer than 3 reserved companies" IE branch, which G01.4 names, needs its own power-register
   line, or should instead be a data-conditional `NotRun` (it depends on OPEN-TWIN-BASIS's filings).
4. **P7 §41.**
   - Add GATE-TWIN-COUNTY-01 `NotRun{no_target}` to the data-conditional list.
   - Tag GATE-TWIN-ER-01, -ER-02 and -CAP-01 (first pass) "M1, or M2 under KILL-WEDGE-SPLIT", and let BD-036 waive
     them when the kill fires.
   - List GATE-TWIN-LANE-01's M4 rerun at M4.
   - At P7_lead.md:139, change "about Month 14" to "about t0 + 14 months".
   - At P7_lead.md:140, change the text to "or KILL-FQ-BYREF fires".
   - Give BD-034 the t0 registration as its deadline.
   - Kill lists: add KILL-TWIN-COUNTY (M2) and KILL-TWIN-LANE (M3/M4). Relabel KILL-TWIN-DEMOTE (P7_lead.md:123) as
     an IE verdict, not a kill.
5. **P6 §36.4 and GATE-KILL-COHERENCE-01.**
   - Record the relabelled IE verdicts: KILL-TWIN-DEMOTE, and the IE branches of KILL-TWIN-CAP, KILL-IW11-LANES,
     KILL-OBS-1 and KILL-FCST-1.
   - Add the two new kills to the coherence registry.
   - Run coherence with SOLVE-02/03, OBS-01, TWIN-LANE-01 and TWIN-COUNTY-01 each set to IE.
6. **P01.**
   - BET-5 adds GATE-TWIN-LANE-01 (G07.5).
   - Scope IR-27 F23 to the twin.
   - Add KILL-TWIN-COUNTY and KILL-TWIN-LANE to §5.4's CAP-TWIN kills.
   - If any P01 or P7 text decides BET-DATA-1 (alias BET-B5-2) at M2, it is now M3.
7. **Spine §S8.** Row 1 adds `receipt`, `conduct` and `seam` (G04). If the spine states the dependency law, it gains
   the edge `fconc-materials` → `fconc-wire`.

## Requests to other parts

- **P4.**
  - Align VOI-01's rerun α with request 1.
  - Add the `VoiLedger` read and the two-aggregate difference to GATE-SEAL-01's M1 battery (G03.3).
  - List `VoiRealized` rows as `evaluation_only` in K-2.
  - P5B cites OPEN-GYM-14 for k (P5B:853, 959), which P4 now registers.
- **P2.**
  - Make KILL-FCST-1 (P2:1196–1212) match P5B:574 under G09. Its class list still includes `InsufficientEvidence`.
  - Have ADR-FCST-05 state the IW-11 second family: FWER ≤ 0.025, α_i = 0.00833 per lane, printed on claims.
  - The comment on P2:1724's `OutboxState` may now point to P5A's `FaIntentState`.
- **P3A.** `KilnFeedNode.owner: SeamOwnership` cites `fconc-core::seam` (P5A §35.4). That edit is already in P3A's
  assignment.
- **P3C.** Tag each verb with its milestone and backing module, per P5A's new `gen-verbs` rule (P5A:627–638).
  - The verbs behind 438 and 774 (`fconc company …`) are M4, so carry `fix_cmd: null` and `fix_hint` until then.
  - Name the backing module for `fconc capital stagegate|share` at M2.

## Checks

I ran these from the repository root, after the last edit:

- `python3 -I planning/tools/integrate/assemble.py --out /Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/r2fix_P5A_P5B/PLAN.md --stats`
  printed: `… PLAN.md 17254 lines 1597672 bytes`.
- `python3 -I planning/tools/integrate/xref.py <that PLAN.md>` printed:
  - `lines 17254; sections 45; subsections 370`.
  - `undefined ids: 49`. Six fall inside the P5A/P5B span, and they are the aliases already known in round 1:
    BET-B5-2, BET-B5-3, BET-B5-4, INV-016, INV-FCONC-ACCT-1 and UA-AGG-2. The rest are other parts' ids that are
    still being registered.
  - `undefined FCONC-REF codes: 0`.
  - `dangling § refs: 7`, none in the P5A/P5B span.
  - `prose lines > 118 cols: 0`.
- A separate width scan of both part files, over every line that is not a table, heading or register row, finds 0
  lines over 118 columns.
- `rg` across `plan_parts` finds no earlier use of KILL-TWIN-COUNTY, KILL-TWIN-LANE or OPEN-OBS-2.
- The numbers were recomputed with `python3 -I` (scratch `nums.py`):
  - n = 50 at α 0.025: the upper bound is 0.788 at k = 33, 0.805 at k = 34, 0.8997 at k = 40 and 0.914 at k = 41.
  - n = 100 at α 0.00833: SOLVE-02's shortfall is established at k ≤ 69 (0.796; k = 70 gives 0.804), and SOLVE-03's
    at k ≤ 81 (0.894; k = 82 gives 0.902).
  - Twin power at δ = 0.3σ: 0.179 at T = 12 and α 0.025, and 0.116 at T = 16 and α 0.00833. Power 0.80 at T = 12
    needs δ = 0.809σ.
  - The C079 rescale factor is 1.155, which gives 0.32, 0.44 and 0.70 SD.
  - BET-DATA-1's 12th first print lands 11.99–12.99 months after Day 1 (median 12.48), and by Month 12 only 1.5% of
    the time.

## Round 2b

Sources: the lead's D1–D7 (LEAD_RULINGS_R2.md, "Round 2b"), and the "Requests to other parts" sections of
FIX_R2_P2_P3A.md, FIX_R2_P3B_P3C.md and FIX_R2_P4.md. Each request was checked against the current text first.
Line numbers are the current ones. D4 (P3C's FENCE design) and D7 (P2's size band) ask nothing of P5A or P5B.

| Request | Status | Change |
|---|---|---|
| D1: ledgers stated as α_i = 2α₁/[i(i+1)] | FIXED | Every ledger in my parts is restated as α₁ plus the rule, with the same numbers: P5A:831 (SOLVE, α₁ 0.025, α₂ 0.0083); P5B:1286 (COUNTY-01, α₁ 0.025); P5B:1318 (TWIN-LANE-01, α₁ 0.025, 0.00833 at M4); P5B:1367 (OBS-01, α₁ 0.05, α₂ 0.0167, the same α₁ as GATE-GYM-VOI-01); P5B:514 (forecast lanes, α₁ 0.00833). |
| D2: a registration after Day 1 spends α₂ = α₁/3, not fresh α | FIXED | P5B:510–515 (GATE-FCST-01): one `ClaimKey` ledger per lane, α₂ = α₁/3 = 0.00278, every claim prints i and α_i. The reentries of KILL-FCST-1 (P5B:581) and KILL-IW11-LANES (P5B:583) and the KILL-TWIN-LANE reentry (P5B:1446) now spend the claim's ledger. `rg 'fresh α'` finds the phrase only in "never fresh α". |
| D3: an IE verdict never removes modelling content | FIXED | KILL-TWIN-DEMOTE bullet (P5B:1404) and row (P5B:1442): the plant-level posterior stays fitted and scored. OBS-01's IE branch (P5B:1370–1379): the $ VOI model keeps running and is scored, and only the purchase recommendation is refused. |
| D5: TWIN-CAP's too-few-companies branch is `NotRun{too_few_units}` | FIXED | P5B:1207–1212 (records): fewer than 3 companies, and the coverage leg on < 50 units, record `NotRun{too_few_units}`; the `CalibrationReport`'s own coverage verdict stays `InsufficientEvidence`. KILL-TWIN-CAP row (P5B:1440) and the GATE-TWIN-CAP-01 register row (P5B:1763) match. |
| D5: GATE-TWIN-COUNTY-01 joins G02.2 | ALREADY DONE | Its power register (FMT-POWER-1, `ie_allowed`) is at P5B:1287–1290. The G02.2 list itself is the lead's. |
| D6: `RejectReason` in `fconc-core::conduct`; `LotId`; one `BiTime` | FIXED | `RejectReason` added to the atlas's `conduct` list (P5A:591). P5A and P5B use no `LotRef` and define no `BiTime`. |
| P5A (P2): atlas and module rows for `units`, `ids`, `time` | FIXED | Atlas row 1 (P5A:591) and maturity row (P5A:611): `units` (`Co2Origin`; P2 §8.8), `ids` (`CertificateRef`, `AnchorRef`) and `time` (`AnchoredTime`, `BiTime`; P2 §12.4), AP at M0. |
| P5A (P2): `fconc id evidence` gets its maturity and module tag | FIXED | P5A:654–658: it returns an answer, so it needs AP. It is backed by `fconc-core::ids` (AP M0) over `fconc-ingest`'s entity resolution (AP M1, M2 under KILL-WEDGE-SPLIT, as P5A:622 says), so it is generated at M1, with `fix_cmd: null` and `fix_hint` before then. |
| P5A (P2): the `FaIntentState` naming | ALREADY DONE | P5A §35.4 already uses `FaIntentState` and `FaIntentStateKind` (P5A:1444). |
| P5A (P3B_P3C): `fconc-materials::carbon` in the §31.4 atlas | FIXED | Atlas row 4 (P5A:594) names it (→ `fconc-carbon` M2). Maturity row (P5A:618): AP from M1, because the M1 `sustain` verbs are generated from it, and it keeps AP when it splits at M2. Gen-verbs example at P5A:659–660 (P3C §24.7). |
| P5A (P3B_P3C): `fconc-gym::score` backs `fconc score explain --constraints` | FIXED | Gen-verbs example at P5A:661 (M4; P3C §26.7). The company-verbs example stays, as P3C asked. |
| P5A (P4): `AgentProvenance` homed in `fconc-core::receipt`, AP M0 | FIXED | A crate header on §30.7's block (P5A:306), plus atlas row 1 and the maturity row (P5A:591, 611). P5A keeps the fields. |
| P5A (P4): `ProvenanceBlock`, `SubstrateBlock`, `SeamBlock`, `FaBlock` in `Extensions` order | FIXED | The names are confirmed, and the four structs are supplied in P4 §29.5's order. The first two are under `fconc-wire::envelope` at P5A:425–433 (§30.10), and §30.7 points to them (P5A:321). `SeamBlock` and `FaBlock` are at P5A:1550–1558 (§35.7), with a fieldless `SeamObjectKind` over the four FQ objects. `CommitState` and `Retry` move with `FaIntentStateKind` under `fconc-wire::fa_intent` (P5A:1443–1448), so the `fa{}` block never names the shell crate. Each field matches the envelope lists already in the text. |
| P5B (P2): the KILL-FCST-1 row matches P2:1259 | FIXED | P5B:581 now mirrors P2 §10.7. It has no IE class. Its IE verdicts are the Month-18 label, a straddling GATE-FCST-03 and a futility retirement (P2 ADR-FCST-06). It has P2's integrity-branch scope, GATE-CAL-01 among the fallback's gates, and the D2 reentry. |
| P5B (P2): GATE-FCST-01 gives the IW-11 lanes α_i = 0.025/3 in their own family, with the FWER printed | ALREADY DONE | P5B:505–511 already did this. It now cites P2 ADR-FCST-05 and adds that neither family borrows α (P5B:511–515). |
| P5B (P2): label KILL-IW11-LANES an IE verdict (no kill) | FIXED | The n_eff < 30 branch was already labelled an IE verdict. A futility retirement is now one too, matching P2 ADR-FCST-06 and P3A:1628 (P5B:545–549, 583, and register row 1782). `NoMaterialBenefitAtPrecision` stays the kill on a decided equivalence bound at the registered analysis, as P3A:1628–1632 states. |
| P5B (P2): §33.4's lane fields carry `futility` and `size_receipt` | FIXED | P5B:263–266: the §33.4 `LaneStatus` comment lists `futility` and `size_receipt` among P2's fields, which the Day-1 registration fixes (IR-28 G09). P2 §10.4 owns both fields, so neither is duplicated (IR-27 F13). |
| P5B (P4): GATE-OBS-01 uses P4's partition | FIXED | P5B:1370–1379: the gate passes when every LB is > 0. With the design met, NMBP needs LB ≤ 0 and UB < Δ_obs, and ED needs UB < 0. A run short of its seeds continues to them or is BudgetExceeded, and anything else is IE. The IUT and the weakest-class preflight were already there. |
| P5B (P4): KILL-OBS-1 is armed per arm | FIXED | Bullet (P5B:1411–1416), row (P5B:1444) and register row (P5B:1788): armed by GATE-OBS-01 for the twin classes and by GATE-GYM-VOI-01 for the quality arm, quarantining only that arm's ranking. It has no IE class, and its classes are BudgetExceeded plus the default exit, both already present. |
| P5B (P4): OPEN-OBS-2 id; OPEN-GYM-14 cites | ALREADY DONE | Both were done in round 2. |

**New ids:** none. `SeamObjectKind` is a type, not a register code.

**Checks (Round 2b):**
- I ran `python3 -I planning/tools/integrate/assemble.py --out …/r2fix_P5A_P5B/PLAN.md --stats`. It printed 17407 lines and 1615099 bytes.
- Then `python3 -I planning/tools/integrate/xref.py` on that file printed:
  - 49 undefined ids. The six inside the P5A/P5B span are the same round-1 aliases: BET-B5-2, BET-B5-3, BET-B5-4, INV-016, INV-FCONC-ACCT-1 and UA-AGG-2.
  - 0 undefined FCONC-REF codes.
  - 7 dangling § refs, none in the span.
  - 0 prose lines over 118 columns.
- My own width scan of both part files finds 0 long lines.
- Every `PART-REGISTERS` row is still on one line.

## Round 2c

Sources: VERIFY_R2_1.md and VERIFY_R2_2.md, through the coordinator's Round 2c list. Each item was checked against
the current text first, and the lead's type homes are used exactly. Line numbers are the current ones.

| Item | Status | Change |
|---|---|---|
| 1. V1-01 / V1-07: FA types to `fconc-wire::fa_intent` | FIXED | P5A:1442–1464 now defines `SlotKey`, `IdemKey`, `FaCode`, `FaReceiptRef`, `EnvKind`, `FaFailureKind` and `FaOutcome` once, under `fconc-wire::fa_intent`, beside `FaIntentStateKind`, `CommitState` and `Retry`. They are copied from P3C's block in the assembled plan (plan lines 8030–8033). `IdemKey` is the one key type (`{slot, gen, part}`; its text form is ADR-FAB-02's `fconc1:…` key). `FaBlock.intent_key` is an `IdemKey` (P5A:1572), and `FaOutcome::Unknown` has no field. `FaCode(String)` is used in both `FaIntentState::Refused` (P5A:1435) and `LawRefusal`. `EnvKind` and `FaReceiptRef` had no definition anywhere, so they are supplied; `Span` cites `fconc-core::time`. A history comment keeps the old shapes (P5A:1461–1464). The old P5A:1440 comment ("FaOutcome (P3C) …") is replaced. `Unknown{key}` becomes `Unknown` in the §35.6 exit table and bullets (P5A:1510–1536), and the §35.7 L1 line now says "the key only at `fa.intent_key`" (P5A:1562). The `fconc-wire` rows (atlas P5A:592, maturity P5A:612) and §35's Owns bullet name `fa_intent`'s types. |
| 2a. V1-02: `ToolchainPin` home | FIXED | P5A:429: `// fconc-core::det (P2 §12.4)`. P2 defines it there (P2:1770). `det::ToolchainPin` is also on atlas row 1 and the maturity row. |
| 2b. V1-08: P5A:591 `fconc-core` row | FIXED | Added `AnchorEvent` to `conduct`, `LotId` to `ids` (P2 §9.4), `BalanceKind` and `ReactionExtent` to `units` (P2 §12.4, where P2_P3A is moving them), and `CivilDate` and `CivilMonth` to `time`. The row now says it lists the shared types and that spine §S8 row 1 is the full module list. The maturity row (P5A:611) matches. |
| 2c. V2-16: `genealogy` in the `fconc-ledger` row | FIXED | Atlas P5A:593: `genealogy` (`GenNode`, `GenEdge`; P2 §12.6, ADR-GEN-01). Maturity P5A:613: AP at M1 for the physical chain (GATE-GEN-01), with the financial leg at M3. I also added the other half of V2-16, `fconc-ingest::quarantine` (P4 §28.7, INV-OT-3), to the ingest atlas row (P5A:603). |
| 3. V1-09: KILL-FQ-BYREF's Copied fallback | FIXED | P5A:1653–1668 splits the fallback by trigger. On churn, values are `CopiedFrom{sibling rev, row}`, with the references kept as Oracle. With no sibling code by M3, nothing is copied: FC enters the values from its own evidence with `FcSourced{source, receipt}` and holds no sibling references. The residual exit checks for either provenance. The register row (P5A:2076) matches. |
| 4a. V2-02: GATE-OBS-02 | FIXED | P5B:1396–1403 makes it a report gate (P6 §36.2 rule 8). It passes when the `CalibrationReport` is produced to its registered specification, so it needs no `ie_allowed`. An IE inside the report is the report's verdict on that option kind, and `Miscalibrated` still suspends ranking. The register row (P5B:1798) matches. |
| 4b. V2-06: GATE-TWIN-CAP-01's unpowered failure | FIXED | P5B:1213–1216: with 3 or more reserved companies, any MAPE or bias failure fires KILL-TWIN-CAP (`ModelInvalid`). The two rules are fixed thresholds on point errors, not tests, so they have no power register and no IE outcome, and every run on 3 or more companies ends in a pass or the kill. The word "powered" is gone from the records and from the KILL-TWIN-CAP row (P5B:1462). |
| 4c. V2-12 / G07: the twin clock | FIXED | P5B:566–567 now reads "IR-27 F23's t0 clock (earliest decision about t0 + 14 months) applies to the twin lane only". P5B:1317–1322 adds "The horizon": both `RL-CON-01` and `RL-CON-02` are registered at t0 as one-month-ahead forecasts, and no nowcast lane is registered. The 12th print therefore lands about t0 + 14.5, with the earliest decision about t0 + 14 (F23). With t0 in Month 5–6 that is Month 19.5–20.5, so M3 (Month 18) holds fewer than 12 unless t0 lands by about Month 3.5. The KILL-WEDGE-SPLIT case is about Month 26.5 (P5B:1341), and the GATE-TWIN-LANE-01 register row (P5B:1795) says one-month-ahead. |
| 5. Kill IE audit (G02) | FIXED | One row per kill below. A new rule line at P5B:581 says that every IE verdict is either the read gate's IE (`ie_allowed` plus a registered design) or a kill-only record marked `ie_only`. |

**Kill IE audit.**

| Kill | Its IE branch | Where the IE lives |
|---|---|---|
| KILL-TWIN-DEMOTE | its whole record | (b) `ie_only`. GATE-TWIN-IDENT-01 is a 6/6 fixture gate with no IE outcome. Bullet P5B:1422, row P5B:1464 and register row P5B:1808 are marked "IE record only (ie_only)". |
| KILL-IW11-LANES | n_eff < 30 at Month 12 | (b) `ie_only`: the Month-12 check neither confirms nor excludes the trigger (P5B:546–549). |
| KILL-IW11-LANES | futility retirement; straddling interval at the analysis | (a) GATE-FCST-03's own IE in the IW-11 family, as P2 §10.7 places it for the primary lanes. GATE-FCST-03 is already `ie_allowed`, as a §10.7 forecast-lane gate, with the Day-1 registration as its design. Row P5B:590 and register row P5B:1804 are updated. |
| KILL-FCST-1 (P2's; P5B mirrors it) | Month-18 label; straddle; retirement | As P2 now places them: the label is GATE-DATA-RHO-01's report label, and the straddle and the retirement are GATE-FCST-03's IE. There is no kill-only record. P5B:588 matches P2. |
| KILL-OBS-1 | inconclusive contrast | (a) GATE-OBS-01 and P4's GATE-GYM-VOI-01, both already `ie_allowed` with power registers. |
| KILL-TWIN-LANE | short or underpowered | (a) GATE-TWIN-LANE-01, already `ie_allowed`, with its power register at P5B:1334–1341. |
| KILL-TWIN-COUNTY | inconclusive | (a) GATE-TWIN-COUNTY-01, already `ie_allowed`, with its power register at P5B:1298–1300. |
| KILL-TWIN-CAP | none now | Fewer than 3 companies, and the coverage leg below 50 units, are `NotRun{too_few_units}` (D5). Any other failure is the kill (4b). |
| KILL-WEDGE-SPLIT | none of its own | The "IE at M3 and M4" it causes is GATE-TWIN-LANE-01's (a). |
| KILL-DECOMP (P5A) | a second `InsufficientEvidence` | (a) GATE-SOLVE-02 and GATE-SOLVE-03, already `ie_allowed`, with their power register at P5A §31.8. |
| KILL-CORE, KILL-AS, KILL-FSQL-MAIN, KILL-UPSTREAM, KILL-FC-FSIM-CONSUME, KILL-FQ-BYREF, KILL-FA-LOOP; KILL-DATA-LIC, KILL-DATA-GHGRP, KILL-TWIN-ER, KILL-TWIN-FLOW, KILL-TWIN-COLLAPSE | none | No IE branch. |

- **Gates for the lead to add to `ie_allowed`:** none. Every gate whose IE a P5A or P5B kill reads is already on
  App H's list: GATE-OBS-01, GATE-GYM-VOI-01, GATE-TWIN-LANE-01, GATE-TWIN-COUNTY-01, GATE-SOLVE-02, GATE-SOLVE-03,
  and GATE-FCST-03 as a §10.7 forecast-lane gate. GATE-OBS-02 is a report gate, so it stays off the list.
- **Kills marked `ie_only`:**
  - KILL-TWIN-DEMOTE, whose whole record is IE;
  - KILL-IW11-LANES, for its Month-12 n_eff < 30 branch only. Its equivalence-bound branch still fires NMBP.
- **Note for the lead (not changed):** `fa_ref` stays `Option<String>` in `FaTranslation` and `FaBlock`, and so
  does `Posted { fa_ref }`, because the ruling named only `fa_code`. For an exit-3 law refusal the FA-REF code can
  be the same value as `LawRefusal.fa_code`. Whether `fa_ref` should also be `FaCode` is the lead's call.

**New ids:** none. `FcSourced` is a provenance variant, and `ie_only` is a `kills.toml` flag.

**Checks (Round 2c):**
- I ran `python3 -I planning/tools/integrate/assemble.py --out …/r2fix_P5A_P5B/PLAN.md --stats`. It printed 17741
  lines and 1659640 bytes. The size includes the other fixers' parallel edits.
- Then `python3 -I planning/tools/integrate/xref.py` on that file printed:
  - 49 undefined ids. The six inside the P5A/P5B span (plan lines 11145–14475) are the same round-1 aliases.
  - 0 undefined FCONC-REF codes.
  - 7 dangling § refs, none in the span.
  - 0 prose lines over 118 columns.
- My own width scan of both part files finds 0 long lines.
- Every `PART-REGISTERS` row is still on one line.
