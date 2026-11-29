# FIX_P5A_P5B: dispositions for FE5-01…18, the lead rulings that land in P5A/P5B, and FE2-12/16/18/19

Fixer scope: planning/plan_parts/P5A.md and planning/plan_parts/P5B.md only. Line numbers are those of the files
after the fixes (2026-11-29). Arithmetic was recomputed with `python3 -I`.

Checks after the fixes:
- `assemble.py --out <scratch>/fx_p5_plan.md --stats` gives 16,310 lines.
- `xref.py` reports 0 undefined FCONC-REF codes and 0 prose lines over 118 columns. Its 50 undefined ids and 7
  dangling § refs were all there before this round: the P5A/P5B ones are the aliases BET-B5-2/3/4, the
  `INV-016` pattern citation, INV-FCONC-ACCT-1, UA-AGG-2 and IRC §613.
- `registers.py report` gives 1,998 rows, all unique, with 0 cross-part collisions.

No new id was minted. `fconc-gym::company` is a module name, not a register id.

| Id | Verdict | What changed (file:line, new ids) | Reason |
|---|---|---|---|
| FE5-01 | FIXED | P5A:1646–1665: GATE-WIRE-LOSSLESS-01 is staged into legs (a) M0, CLI/JS through FC's decoder; (b) M2, the `fconc-mcp` sidecar; (c) M3, workbench payloads. P4's schemas run per leg. P5A:1678 gate row; register rows 2010, 2012 and 2013. P5A:1796: FX-ATLAS-DAG-01 now also refuses the old M0 MCP/workbench wire edges | Confirmed. `fconc-mcp` is M2 (P5A:201, 622) and the workbench is M3, so the M0 gate had an unsatisfiable edge (ADR-ATLAS-06). Applied per L-07 |
| FE5-02 | FIXED | P5B:334: 253 is narrowed to non-matdb data-lane sources (`Denied` or ungranted); its example is now EC3's free tier (E318), and its exit changes from 7 to 3. P5B:281–297 (INV-DATA-2); 431 (FX-DATA-RIGHTS-02 refuses 548, plus a data-lane 253 leg); 1441 (F.2 → 548); 1458 (F.4); 1470–1472 (F.5); registers 1544 and 1637. P5A:886–889 reworded per L-09; P5A:1825 548 register row says "sole matdb rights code" | Confirmed: one input gave 253/exit 7 in P5B and 548/exit 3 in P5A. Ownership follows L-09. FE5-02 also asks for one exit, and L-09 is silent on that. I set 253 to exit 3, so 548, 253 and 275 share one exit. No other part cites 253 |
| FE5-03 | FIXED | P5B:336: 255 is the licence branch only. `ConfLabel` flows go to P2's 211 (`ConfidentialityDowngrade`) or 212 (`CbiField`) at P5B:288–293, 1453 (F.3), 1458 (F.4) and register 1546 | Confirmed: P2 owns NL-7's 211/212 (exit 7, P2:1344, 1886–1887). Applied per L-10 |
| FE5-04 | FIXED | P5B:333: 252 is withdrawn. Its row is kept as "Withdrawn; never emitted", reserved, and says to emit 275. P5B:1427 (F.1 T2-REVIEW guard → 275); 1458; register 1543 ("withdrawn, never emitted; see FCONC-REF-275") | Confirmed: the trigger was a tier, which no guard reads, and the condition described is 275's. Applied per L-11 |
| FE5-05 | FIXED | P5B:1003: 810 is withdrawn into 166, in the same form as 811 ("Emit 166 at ingest"); register 1570 | Confirmed: P2's 166 covers "no CapacityMeasure, another product or kind" (P2:1855), and IR-26 L3 makes 166/171/162 canonical. Applied per L-12 |
| FE5-06 | FIXED | P5B:173–177 and 262–271: `LaneDataView` is deleted. Its seven fields are listed as §33.4-owned `LaneStatus` fields. P5B:377: `lanes --json` emits `LaneStatus` rows in one JSON shape | Confirmed against IR-08 and P2:1035, 1103. Applied per L-13 |
| FE5-07 | FIXED | P5B:408–410: the Status column for RL-CON-01/02/03 is `DescriptiveOnly{InsufficientEvidence}` at preflight (LB < 117). Primary roles are kept; only GATE-DATA-RHO-01 / GATE-FCST-SIZE-01 re-classify | Recomputed: α_i = 0.025/3 = 0.008333, z = 2.39398, z₀.₈ = 0.84162, ((z + z₀.₈)/0.3)² = 116.32 → 117. The lower bounds 73, 104 and 42 are all < 117 |
| FE5-08 | FIXED | P5B:1235–1238: GATE-PERF-TWIN-01 now cites P5A's H-NS-SCALE-B (§31.8: ≤ 60 s, 4.3 × 10⁴ nodes, 1.25 × 10⁶ arcs). The 1 s at 10⁴ nodes is labelled H-NS-SCALE-A. Register 1602 | Confirmed against P5A:731–732 |
| FE5-09 | FIXED | P5A:183: Oracle posture row adds "frankensim `xtask matdb-pack` (pinned binary only, no FC closure)". P5A:186–190: the FrankenSim posture line adds Oracle and states that it runs in frankensim's own checkout at P-9, outside every FC Cargo closure, so INV-SUB-6 and 518 hold. P5A:204: oracle closure row (an external binary, never a member). Also P5A:600–602, 649, 1059, 1066–1068 and register 1832 | Confirmed: no posture allowed the Oracle use. Applied per L-08 |
| FE5-10 | FIXED | P5A:594: the `fconc-fsim-worker` M1 cell is now "none (GATE-MATDB-01 uses the Oracle reference)". P5A:602 says the worker exists only from M2 | Confirmed: "oracle adapter" is not a maturity level. Applied per L-08. P7 WP-08 belongs to the lead |
| FE5-11 | FIXED | P5A:136–138, 321–323, 578; P5B:70, 72, 331; register ADR-DATA-02 at P5B:1490. Each now names per-operation `SourceRights` + `LicenceObligations` (ADR-DATA-02) as the control, with tiers as a summary column | Applied per L-14. The P5B §33 heading still lists "licence tiers T1–T4": it names a topic, not a control, and it mirrors the spine TOC (PLAN_SPINE.md:319) |
| FE5-12 | PARTIAL | P5A:1149–1159: the exit-4 meaning and catalog facts are marked "FACT at the FA working tree only (read 2026-11-28, rev not recorded), not yet at the pin `1a8b673b9`; re-verify at the pin (pinned catalog digest, 507)". P5A:1391–1392, 1416–1418, 1429–1430: the FA-REF examples are labelled the same way, and §35.6 no longer reuses §35.3's "wt" label. The line range is unified to `exit_codes.toml:31-34` | Confirmed: there were two dates, two ranges and no pin. I may not read the FA repository, so the facts are relabelled, not re-cited at the pin. 31-34 is the wider of the two ranges and still needs a re-read at `1a8b673b9` (request 10) |
| FE5-13 | FIXED | P5A:1615–1616 ("and not `-0`"); P5A:1625–1626 (exclusions add a leading zero and `-0`); P5A:1659–1661 (FX-WIRE-MCP-02 adds "-0" and "007" for the sidecar leg); register 2013 | Confirmed: `re.fullmatch(r"-?(0\|[1-9][0-9]*)", "-0")` is True. P2's regex text is kept, so the plan has one grammar, and "no `-0`" is added as P2 states it |
| FE5-14 | FIXED | P5A:965–966: "Θ approaches it from above as m → 1⁻" | Recomputed Θ(m) = (25^(1−m) − 1)/(1 − m): Θ(0.999) = 3.224062 and Θ(0.9999) = 3.219394, both > ln 25 = 3.218876 |
| FE5-15 | FIXED | P5B:1256–1259: BET-OBS-1 is now "beats equal-cost random on decision-value gain per dollar (GATE-OBS-01); the 2× ratio is reported, not gated". Register 1635 | Confirmed: an LB > 0 test cannot falsify "≥ 2×", and no ratio test is registered. Applied per L-22 |
| FE5-16 | FIXED | P5B:1192–1197: GATE-TWIN-LANE-01 scores "by the lane's registered proper score (P2 §10.5; `QuantileScore` for these lanes' quantile sets)". P5B:999: 806's fix hint is "`TwinAdmission` under the lane's registered score". Register 1597 | Confirmed: P2:1053–1054 registers QuantileScore for RL-CON-01/02 |
| FE5-17 | FIXED | P5B:1479: the F.5 T4 InternalAnalysis cell is G (free tier: "research and pilots", E318) | Confirmed: E318 (MOR_CASE.md:527) bars storing, caching for reuse, commercial or production use and redistribution, not non-commercial research |
| FE5-18 | FIXED | P5B:954–956: INV-TWIN-3 names the three fields. P5B:993: the 800 fix hint's "posterior class" is also replaced by the three fields | Confirmed: retired by IR-20 / P5B:832 |
| L-03 | FIXED | P5A:593: atlas row `fconc-gym::company` (module → `fconc-company` M4): TF at M1–M2, IV at M3, AP at M4. P5A:603–608: contents and maturity per P01 §5.4; capital desks stay in `fconc-capital`/`fconc-company` and the projection in `fconc-ledger::journal`. P5A:624–625: `fconc-company` is the module's split | As ruled |
| L-07 | FIXED | see FE5-01 | — |
| L-08 | FIXED | see FE5-09 and FE5-10 | — |
| L-09 | FIXED | see FE5-02 | — |
| L-10 | FIXED | see FE5-03 | — |
| L-11 | FIXED | see FE5-04 | — |
| L-12 | FIXED | see FE5-05 | — |
| L-13 | FIXED | see FE5-06 | — |
| L-14 | FIXED | see FE5-11 | — |
| L-17 | FIXED | P5B:467–480: GATE-DATA-RHO-01's step 5 now registers only the covariance scenarios, n_req with its horizon, the planning label and the re-estimation, none of which can change the efficacy test. The efficacy test (`TestSpec`, `TestFamily`, α_i, δ_min) is fixed in the Day-1 registration. P5B:491–494: GATE-FCST-01 says so | Confirmed: the old step 5 let Month 3 choose the test and δ_min |
| L-22 | FIXED | P5B:1212–1216: GATE-OBS-01 passes on the paired decision-value gain per dollar and per day, with regret as a diagnostic. BET-OBS-1 as in FE5-15. Registers 1599 and 1635. P5B:1271: the KILL-OBS-1 interval is directed | As ruled |
| L-23 | FIXED | P5B:1192–1196: GATE-TWIN-LANE-01 is M3–M4, because 12 first-print months cannot exist before about Month 14. Register 1597 | As ruled |
| FE2-12 | FIXED | P5B:1107–1114: the coverage verdict uses P2's `CalibrationReport` on the independent units the cluster design names (companies or plant clusters), with cluster-robust or exact-cluster intervals and ADR-FCST-07's rule. n_eff is not used (246). The registered minimum is 50 independent units. P5B:840: the `EmpiricalCalibration::InsufficientEvidence` field becomes `n_units`. P5B:1267 (KILL-TWIN-CAP) and register 1587 | Recomputed two-sided 90% CP: 45/50 gives 0.8012–0.9598 and 36/40 gives 0.7856–0.9651. The `[0.80, 0.98]` band now only derives the minimum count |
| FE2-16 | FIXED | P5B:500–501 (GATE-FCST-03) and P5B:537 (KILL-FCST-1 row): "lies entirely below δ_min". P5B:1271 (KILL-OBS-1) had the same undirected "excludes" and is fixed too | Confirmed: "excludes" has no direction. P2:1171 belongs to P2 |
| FE2-18 | FIXED | P5B:495–497: "(CRPS for full predictive distributions, `QuantileScore` for quantile sets, each as registered)". P5B:373 had the same conflation ("`QuantileScore`/WIS for finite quantile sets") and now reads "`QuantileScore` for finite quantile sets, `WIS` for central intervals" | Confirmed against P2 ADR-FCST-03 (P2:949–951) |
| FE2-19 | FIXED | P5B:582–584 and P5B:1338: "73.9% as published (E226; T5 cell U26), 73.8% from the rounded figures" | Published figure confirmed in the pinned file `research/R6_samples/USGS-MYB/myb1-2023-cemen-ERT.xlsx`, read with a stdlib XML parser. Its sha256 starts `607779aef2cfb024`, which matches App E's pin. T5 row 26 holds Q = 104000, S = 76789 and U = 73.9 ("Percentage of capacity utilized"). 76,789 / 104,000 = 0.738356 → 73.8%. MOR_CASE.md E226 also states 73.9% |

## Cross-part requests

1. **Withdrawn codes 252 and 810 (L-11, L-12; lead).** I searched every part, the spine, STATE.md and tools.
   - 252 is cited outside P5B in two places. PLAN_SPINE.md:418 reads "(B5 252–258 kept)", and the same row is
     copied into `tools/integrate/assemble.py:166`. Both should read "(B5 253–258 kept; 252 withdrawn into 275)".
   - IR-26 L3 in P01 should list 252 and 810 as withdrawn.
   - 810 has no citation outside P5B. STATE.md:60 "ASC 330/810/830" is an accounting standard, and P3C:1230 is a
     dollar amount.
2. **L-07 (P2, P4, lead).** These still make the M0 gate run through MCP and should cite leg (a) only at M0:
   - P2:430, in ADR-UNIT-14: "(M0) runs these cases … across Rust → JSON → MCP sidecar → JavaScript";
   - P4:1810;
   - the P7_lead.md:40 M0 exit list.

   GATE-PARITY-01's MCP leg moves to M2 (P4 and the lead).
3. **L-08 / FE5-10 (lead).**
   - The spine postures line for FrankenSim lists "Lift, Data, Worker and Pattern". Add "Oracle (pinned binary
     only, no FC closure)".
   - Move `fconc-fsim-worker` out of WP-08 (P7_lead.md:151) into an M2 work package or a new M2 bead.
   - Update BD-018 to match.
4. **L-14 (lead).** These lines still describe the tiers as the control: PLAN_SPINE.md:380 (the
   `fconc-mirror` row, "licence tiers"), the spine §S10 row at :418 and its `assemble.py` copy, and
   P7_lead.md:29, 149 and 186, plus P01 and App H. If the lead renames the spine TOC entry at PLAN_SPINE.md:319,
   P5B's §33 heading should follow it.
5. **L-17 (P2).** These P2 lines still say GATE-DATA-RHO-01 commits the test, α_i and δ_min:
   - GATE-DATA-RHO-01 at P2:1116–1121;
   - ADR-FCST-05 at P2:966–970 ("committed at GATE-DATA-RHO-01");
   - the register rows at P2:1776 and P2:1940.
6. **FE2-16 (P2).** P2:1171 (KILL-FCST-1) needs the same "lies entirely below δ_min" wording.
7. **FE2-19 (P2, P3A).** P2:544 and P3A:274 can use the confirmed wording: "73.9% as published (E226; MYB 2023
   T5 cell U26); 73.8% from the rounded figures".
8. **FE5-08 (P3A).** P3A:1103 calls the national solve "P5B's H-NS-SCALE-B case". H-NS-SCALE-B is P5A's (§31.8).
9. **L-03 (P3C, lead).**
   - P3C §26.1 and §25 should name `fconc-gym::company` as the home.
   - Spine §S8 row 7 (`fconc-gym` modules) should add `company` (→ `fconc-company` M4).
   - WP-21 and WP-32 should be updated to match.
10. **FE5-12 (lead or owner; sibling read).** Re-read FA `registries/exit_codes.toml` (the exit-4 row, lines
    31-34 vs 31-33) and `refusal_catalog.toml` (the FA-REF examples in P5A §35.6) at the pin `1a8b673b9`. Then
    drop the "working tree only" labels at P5A:1149 and 1429. Fixers may not read sibling repositories.
11. **FE5-02 exit choice (lead, for the record).** 253 moved from exit 7 to exit 3, so a rights refusal has one
    exit on both lanes (548, 253 and 275 are all exit 3). No part outside P5B cites 253. If an aggregated exit
    table exists anywhere, it should be updated.
12. **L-22 (P4).** GATE-GYM-VOI-01 (P4:1088) and GATE-WORKBENCH-01 should switch to paired decision-value gain.
    P5B's GATE-OBS-01 now says that it shares this one statistic.
13. **FE5-06 (P2; optional).** The P2:1035 comment "P5B §33.4 adds the data-lane fields" is now accurate. P2 may
    list the seven field names (`estimand_part`, `forecaster_version`, `k_units`, `rho_d_ci`, `phi_d_ci`,
    `mde_24m_sd`, `source_state`) or point to P5B §33.4.
