# FIX_P2_P3A: dispositions for FE2 and the lead rulings that land in P2 and P3A (2026-11-29)

Scope: `plan_parts/P2.md`, `plan_parts/P3A.md` and the capsule copy `integrate/gpr/scripts/P2/nums.py`. Each finding was
re-read against the text before editing. Every number was recomputed with `python3 -I`, and the inputs are given
below. Line numbers are the post-edit lines.

## Dispositions

| Id | Verdict | What changed (file:line, new ids) | Reason |
|---|---|---|---|
| FE2-01 / L-17 | FIXED | P2:1133 GATE-FCST-01: the Day-1 registration fixes `TestSpec`, `TestFamily` and its analysis month, α_i, δ_min and the predeclared re-estimation (Month 12, 18). P2:1137–1145 GATE-DATA-RHO-01 now fixes only the covariance scenarios, n_req and the planning label, and "none of them can change the efficacy test". P2:981 ADR-FCST-05: α_i is fixed on Day 1. P2:1053–1055 `LaneStatus` gains `delta_min: Ratio`, with a comment that the four test fields are Day-1. Register rows ADR-FCST-05, GATE-FCST-01 and GATE-DATA-RHO-01 updated | Confirmed. IR-07 (P01:143) and ADR-FCST-06 fix the test at registration. Resolutions start in Month 1–2 (RL-CON-03 at T − 2 d monthly, RL-CON-01/02 at M + 45 d), and `Counted` has no pre-commit variant, so the Month-3 commit came after outcomes. The first option of the fix was taken, per L-17. `Counted` is unchanged |
| FE2-02 / L-18 | FIXED | P2:797–809 §9.6: contradicting items do not decay (eᵢ = wᵢsᵢ) until a human disposition supersedes them. `Conflicted` holds until a reviewer records a disposition, and "aging alone never raises a score" now holds by construction. P2:823–825: the example aged 10 y. P2:865 adds **FX-ID-CONF-06**, with a new register row; the GATE-ID-CONF-01 row now names persistence. nums.py prints the aged case | Confirmed (`python3 -I`). Under the old rule the four-cluster set with c_against 0.42 aged 10 y gives c_for 0.9332, c_against 0.42·e⁻¹ = 0.1545 and score 0.7890, which clears `Conflicted` with no review. Single-id case: 0.3480 → 0.4472 (5 y) → 0.5073 (10 y). New rule at 10 y: 0.9332 × 0.58 = 0.5413 ≤ 0.5545, still `Conflicted` |
| FE2-03 / L-19 | FIXED | P2:1173–1179 FX-CAL-STRATA-01: the counts are kept. The verdict becomes `Miscalibrated{strata: [warm, cold]}`; the 10-cold variant gives cold `InsufficientEvidence` and overall `Miscalibrated{[warm]}`. The fixture now states its registered minimum count (30 per stratum) and the two-sided check. Register row updated. nums.py prints each stratum's verdict | Confirmed. Exact CP90: warm 260/300 is 0.8300–0.8978, which excludes 0.80; cold 60/100 is 0.5130–0.6825, which excludes it; cold 6/10 is 0.3035–0.8500, which contains it; the marginal 320/400 is 0.7642–0.8324, which contains it. A minimum count is needed so that 6/10 is `InsufficientEvidence` and not `Calibrated` under ADR-FCST-07 |
| FE2-04 | FIXED | P3A:461–466: `RawOrganic → Origin::RawOrganic`, so `SpeciesMass.origin` = `basis.origin` and 161 cannot fire. A Sim-truth flow uses `Co2Method::PhysicalLedger{ledger}` (Sim only, as P3C §24.4 states). Both "yet" sentences are deleted | Confirmed. P3C:983–991 has both variants (IR-26 L7). The old text forced 161 on every raw-organic kiln export |
| FE2-05 | FIXED | P3A:526: P3A's `BalanceKind` is deleted and replaced by a comment citing P2 §12.4. P2:1601–1602 `CarbonState::Product { stream: StreamId }` now has the same variants as P3C §24.4 | Confirmed. P3A's enum dropped `extents`, `basis` and `Quantization` and renamed `JournalEntry`. `BalanceKind` has no other users (rg). P2's own enum was kept, not replaced by a reference, so that `fconc-ledger` takes no dependency on `fconc-materials` |
| FE2-06 / L-26 | FIXED | P2:178 defines `FlipSpec {input: ClaimId, threshold_q: i128, decision: DecisionRef}`; it was referenced at P2:177 but defined nowhere. P2:1339–1360: FX-ENV-EPI-01 is regenerated from `Epistemic` in struct order, adding `states`, `calibration` (`{"kind":"NotAssessed"}`), `families`, `absence`, `determinations` and `flips_if`. The tagging convention and the id elision are stated. Corrupted variant 3 is now concrete (`flips_if.threshold_q` as a JSON number), and there are still nine variants. Register row updated | Confirmed. The struct has non-optional `states`, `calibration`, `families`, `absence` and `determinations`, and `FlipMargin` needs `flips_if`; the old fragment had none of them. A JSON parse of the new fragment gives exactly the struct's 12 keys in order. The old variant "integer quantity as a JSON number" had no integer in the fragment to corrupt |
| FE2-07 | FIXED | P3A:1503–1504: `epistemic.no_claim.source_qualification_claim: false` (P2 ADR-GUARD-06), stating that there is no top-level `flags` object | Confirmed against P2 ADR-GUARD-06, INV-ENV-2 and FX-ENV-EPI-01's must-fail variant |
| FE2-08 | FIXED | P3A:1519–1529 GATE-SCM-01 keeps ≥ 18/20 as a TARGET stricter than the `CalibrationReport` verdict. It prints P(pass) 0.925 / 0.677 / 0.206 at 95% / 90% / 80%, and gives dispositions: ≤ 15/20 `Miscalibrated` → `ModelInvalid`; 16–17/20 `Calibrated` but below the target, so no pass, no quarantine, advisory; < 20 eligible → `InsufficientEvidence`. Register row updated | Confirmed. The binomial at n = 20 gives P(≥ 18) = 0.92452, 0.67693 and 0.20608. Exact CP90: 15/20 is 0.5444–0.8959 (excludes 0.90); 16/20 is 0.5990–0.9286 and 17/20 is 0.6563–0.9578 (both contain it). 0.92452 rounds to 0.925 |
| FE2-09 | FIXED | P2:1655–1660 FX-CONS-CALC-01 is computed on the registry table (Ca 40.078, C 12.0107, O 15.9994): carbon 120.003 kg, CO₂/CaO 0.784799, and the second table (120.007 kg) must fail. P3A:619–620 FX-KILN-CALC-01 cites the registry table. nums.py D05 is switched to the registry table and prints the must-fail case. Register rows for FX-CONS-CALC-01 and FX-KILN-CALC-01 updated | Confirmed. CaCO₃ is 100.0869 on the registry table and 100.0860 on nums.py's old table. Carbon per 1,000 kg is 120.0027 kg on the registry table against 120.0068 kg. CaO 560.29 kg and CO₂ 439.71 kg are the same under both |
| FE2-10 | FIXED | P3A:903–906: `results: Vec<(SpecPin, ModelAssessment)>`, which carries `check_id` and `CheckOutcome`. `ClaimStatus` is replaced by `state: SpecEvidenceState {EvidenceComplete, Unpinned, CheckFailed{check_id}, NoEvidence}`, rendered as check outcomes (P2 ADR-GUARD-02) | Confirmed. `Verdict` is undefined in P2 and P3A, and `Supported` / `Failing` read as a compliance status. `SpecEvidenceState` is a type name, not a registered id |
| FE2-11 | FIXED | P3A:1562–1564: n_eff < 30 at 12 months makes the lane `DescriptiveOnly{InsufficientEvidence}`. Skill claims are dropped only on the registered futility bound, and capture continues | Confirmed against P5B:511–515 and the P5B:532 kill row |
| FE2-13 (P2 side) | PARTIAL (P2 side FIXED) | P2:1634–1635 GATE-LEDGER-01 and P2:1654–1655 GATE-CONS-01 are both marked "staged, each stage an exit leg of its milestone" (M0 / M1). The GATE-CONS-01 register row now reads "(M0 types/toy; M1 kernels)". §12.7 already matched | Confirmed. P7 §41.2 lists only the M0 parts. The P7 edit is the lead's (cross-part request 1) |
| FE2-14 / L-24 | FIXED | P2:1683–1690: KILL-CONS-1 is tenant-conditional, and the tenant evaluation is `NotRun{no_tenant}` until an export exists, which is not a milestone exit. New **FX-KILL-CONS-01** (M0, Sim toy-ledger, ToyFixture): an LCB above 1% fires `InsufficientEvidence` with the stated scope and fallback; a point above 1% with the LCB below does not fire and names the next period; a "no value" receipt refuses 409. New register row. KILL-CONS-1 row updated | Confirmed. The trigger reads tenant data, tenant Shadow opens at M2 (IR-11), and no fixture existed. The §41 M0-kills edit is the lead's |
| FE2-15 | FIXED | P2:1779 IdentityEvidence: M2 cites GATE-ID-CAL-01 (public population). GATE-ID-ER-01 is marked tenant population only and tenant-conditional, with `NotRun{no_tenant}` not an exit. P2:1784 genealogy: IndependentVerifier M3 (financial), as P01 §5.4; AdmittedProduction is not reached in this program | Confirmed. P01:443 gives "ToyFixture M1 (physical) · IndependentVerifier M3 (financial)", and P2:821 says tenant aliases never calibrate the public population |
| FE2-16 (P2:1171) | FIXED | P2:1197–1198: `NoMaterialBenefitAtPrecision` is "the interval lies entirely below δ_min", and a wholly-above interval is material skill. The same wording was also fixed in the same kill's FX-KILL-FCST-01 (P2:1208) and in its register row | Confirmed. "Excludes" had no direction. The P5B:494 and P5B:530 copies are the P5B fixer's |
| FE2-17 | FIXED | P3A:1468–1469 INV-SCM-2: an imputed value written as observed refuses P5B's 258, and a national rate applied at plant support refuses P2's 208. Register row updated | Confirmed. 165 is PopulationUnstated and 168 is NonAdditiveAggregation, and neither names the failure |
| FE2-19 (P2, P3A) | FIXED | P2:548–549 and P3A:274–275: "73.8% from these rounded figures, 73.9% as published (E226)" | Confirmed. 76,789 / 104,000 = 0.738356. The P5B:576 and P5B:1317 copies are the P5B fixer's |
| FE2-20 | FIXED | P2:291–292: `claim why` names "the binding term of NL-1's meet: the transform ceiling or the weakest input" | Confirmed against NL-1 (P2 §11.5) and the retired weakest-input rule |
| L-02 | FIXED | P2:986–991 ADR-FCST-06 now states C081's setup (one-sided use at α 0.05) and its figures: 321–322 vs 155 at δ 0.2σ (2.07×) and 145 vs 69 at δ 0.3σ (2.10×), median 1.18–1.26× and mean 1.38–1.44×. P2:1166–1171 GATE-FCST-SEQ-01 reproduces C081's pairs within MC error. P2:916: the §10.2 candidate row no longer quotes "185". Register row FX-SEQ-BENCH-01 updated. nums.py EM-26 now runs C081's own boundary with C081's paths, cap and seeds | Recomputed. Fixed-n at one-sided α 0.05 and power 0.80 is (1.64485 + 0.84162)²/δ² = 154.6 → 155 and 68.7 → 69. nums.py reproduces C081's horizons exactly: 321 (τ 0.15) and 322 (τ 0.20) at δ 0.2; 145 and 145 at δ 0.3. Its median/mean stops at δ 0.2 are 192/223 and 184.5/216, inside C081's recorded 183–196 and 214–223 (1.18–1.26×, 1.38–1.44×). The capsule runs under `python3 -I -S` in 1.6 s |
| L-07 | FIXED | P2:432–436: GATE-WIRE-LOSSLESS-01 is staged: (a) M0 CLI and JS codec into FC's decoder; (b) M2 `fconc-mcp` sidecar; (c) M3 workbench payloads | Matches L-07 and P5A's already-staged §35.10 text (read only) |
| L-25 | FIXED | P2:1309–1315: the `RefusalBody` comment now cites P4 §29.5's one canonical `RefusalExplanation` list instead of restating it. `Action` = `{verb, argv, why, unlocks}`. P2:1515–1517: evidence is an optional flag on the one verb, `fconc effect reconcile <key> [--evidence <ref>]`, which is refusal 315's fix (P4 §28.13) | Confirmed. P2's comment listed a third field set, and `{cmd, why, unlocks}` disagreed with the P4 example |

## Check run

- `python3 -I tools/integrate/assemble.py --out <scratchpad>/fx_p2p3a_plan.md --stats` wrote 16,269 lines.
- `python3 -I tools/integrate/xref.py` on it reports 50 undefined ids. All of them predate this fix: sibling-plan
  citations such as OPEN-B7-*, B6 and B3 ids, and KILL-GYM-CTRL from P4's concurrent L-15 work. None is in text
  this fix added.
- New ids FX-ID-CONF-06 and FX-KILL-CONS-01 resolve. There are 0 undefined FCONC-REF codes, 0 duplicate register
  ids and 0 prose lines over 118 columns.
- Every PART-REGISTERS row in P2 and P3A has exactly three fields.

## Cross-part requests

1. **Lead (P7 §41.2, FE2-13).** Add "GATE-CONS-01 (kernels), GATE-LEDGER-01 (fsqlite projection)" to the M1
   epistemic exit row. Mark the M0 entries "(types; in-memory rebuild)".
2. **Lead (P7 §41.1, L-24 / FE2-14).** Replace "KILL-CONS-1" among the M0 kills with "FX-KILL-CONS-01 (KILL-CONS-1's
   mechanism, Sim)". List KILL-CONS-1 as tenant-conditional at P7:22 (`NotRun{no_tenant}`).
3. **Lead (App D.9, L-18).** State that contradicting identity evidence does not decay, and that `Conflicted` holds
   until a recorded disposition (FX-ID-CONF-06).
4. **Lead (IR-07 at P01:143, App D.2 at APP_D_lead.md:47; L-02).** Replace "185 vs 88" with C081's figures, as in
   P2 ADR-FCST-06.
5. **Lead (capsule pins).** nums.py's output changed in the EM-26, D05, EM-27 (strata verdicts) and EM-22 (aged
   contradiction) blocks. Re-pin its output wherever the disposition files pin it (`integrate/gpr/DISPOSITION_P2.md`
   quotes "185/88 = 2.1023" at line 244, and says "(185/88)" at lines 49 and 112).
6. **P5B (P5B:467, L-17).** Step 5 of GATE-DATA-RHO-01 should no longer register the test, δ_min, the horizon or
   the re-estimation at Month 3. Those are fixed in the Day-1 registration (P2 GATE-FCST-01), and Month 3 fixes
   only the covariance scenarios, n_req and the planning label.
7. **P5B (FE2-12, FE2-16, FE2-18, FE2-19).** These are already assigned to the P5B fixer:
   - FE2-12: the coverage unit and the inside-band rule.
   - FE2-16: change "excludes δ_min" to "lies entirely below δ_min" at P5B:494 and in the P5B:530 KILL-FCST-1 row.
   - FE2-18: `QuantileScore` for quantile sets.
   - FE2-19: change 73.9% to 73.8% at P5B:576 and P5B:1317.
8. **P5B (P5B:658).** It cites "`FX-ID-CONF-01..05`". The range is now 01..06, adding FX-ID-CONF-06, so the citation
   should be extended or left as an explicit subset.
9. **P4 (§29.5 FX-ENV-EX-01, L-25 / L-26).**
   - Give the example's `epistemic` the same treatment as P2's regenerated fragment: add `states`, `calibration`
     (`{"kind":"NotAssessed"}`), `families`, `absence` and `determinations`, in struct order.
   - Write `next_actions` elements as `{verb, argv, why, unlocks}`.
   - Make §29.5 the one `RefusalExplanation` list that §29.7 cites.
   - Change the 315 fix at P4:1525 to `fconc effect reconcile <key> [--evidence <ref>]`.
10. **P3C (none required).** P2's `CarbonState::Product { stream }` now has the same variants as P3C §24.4. If P3C
    prefers one definition, P2 can re-export it, but only if the crate graph allows `fconc-ledger` to depend on it.
