# VERIFY_FE: independent check of the IR-27 rulings (F01–F26) and the FE high findings, 2026-11-29

- **Scope.** The assembled `COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md` (16,396 lines), checked against
  `LEAD_RULINGS.md` (L-nn = IR-27 Fnn) and the high findings in FE1–FE5. The source parts and `PLAN_SPINE.md` were
  read to locate lines. The FIX_* files were used only to find where edits landed; every verdict rests on plan text.
- **Method.**
  - `rg` sweeps over each retired phrasing, id and number listed in the brief, plus near variants.
  - Every staged gate was read in its owning section and compared with §37, §41, §42 and §43.
  - Both envelope fixtures were parsed with `python3 -I` `json`, with a duplicate-key hook.
  - Recomputed numbers:
    - the Clopper–Pearson 90% intervals of FX-CAL-STRATA-01;
    - C081's fixed-n 155 and 69;
    - FX-ID-CONF-06's 0.9332 × 0.58 = 0.5413;
    - the 59 M0 exit gates (59 distinct ids in the §41.1 table).
- **Rules.** Read only. No git, no sibling repositories, no network. Text that is marked as retired, withdrawn or
  superseded is counted as correct.
- **Citations.** "plan:N" is a line of the assembled plan; "P4:N", "P5B:N" and so on are lines of the part files
  in `planning/plan_parts/`.

## 1. Rulings and high findings

| Id | Verdict | Evidence (plan line; part:line; quote for a residual) | Minimal fix (residuals only) |
|---|---|---|---|
| F01 (L-01) | CLOSED | IR-07 plan:256 (P01:148): "fixed-n by default … only by GATE-GYM-DESIGN-01, registered before the first admitted cluster (644)". ADR-GYM-08 plan:8360; §27.15 plan:9111; reg plan:15203. `rg "always fixed"` finds 0 | — |
| F02 (L-02) | CLOSED | IR-07 plan:256; ADR-FCST-06 plan:1688–1693; GATE-FCST-SEQ-01 plan:1869–1874 (P2:1169); App D.2 plan:14520–14524 (APP_D:50) marks "185 vs 88" withdrawn; reg P2:2084. The only other "185 vs 88" hit is IR-27's own withdrawal (plan:276). Recomputed: (1.64485 + 0.84162)²/δ² = 154.6 → 155 and 68.7 → 69 | — |
| F03 (L-03) | CLOSED | §26.1 plan:7863–7877 (P3C:1677); §25.1 plan:7392; §26.4 header plan:8065 (P3C:1878); GATE-CAP-04/-07/-08 homes plan:8187, 8208, 8212; atlas plan:10869, 10879–10883 (P5A:593–608); spine §S8:374, 384; WP-21 and WP-32 plan:14087, 14098; BD-071 plan:14152. *Nit:* the §5.4 CAP-COMPANY maturity cell (plan:613) still reads "FC-4 M4", while IR-27 F03 and §31.4 say AdmittedProduction at M4. See also C5 | — |
| F04 (L-04) | CLOSED | §20.1 plan:5233–5238 (P3B:1142); §20.10 header plan:5704–5707; §41.1 plan:13958; WP-11 plan:14077; BD-015 plan:14123. No f′cr or criterion type is homed in `fconc-world::quality` | — |
| F05 (L-05) | CLOSED | GATE-QC-PROT-01 plan:5839–5845 (P3B:1748), "M0 toy; M1 season fuzz"; reg plan:13547; §41.1 "toy algebra" plan:13958; §41.2 "season fuzz" plan:13981; BD-059 and BD-066 plan:14191, 14147 | — |
| F06 (L-06) | CLOSED | GATE-SEAL-01 plan:9291–9297 (P4:1034), with M0 attacks only and FX-NONINT-01 "on M1 worlds"; reg P4:2158. §27.20 tags the four verbs [M1] and sets `fix_cmd: null` until then (plan:9256–9269; P4:1000). §41.1 plan:13957; §41.2 plan:13979; BD-014 and BD-064. The only "[M0] gym verbs" text is FX-MS-DAG-01's list of edges it must refuse (plan:13925) | — |
| F07 (L-07) | CLOSED | P2 ADR-UNIT-14 plan:1136–1139 (P2:432); §29.3 plan:10184–10187; GATE-PARITY-01 plan:10222 (P4:1964); §35.10 legs plan:13222–13242 (P5A:1646); gate rows plan:13254, 13532, 13617; §41.1/.3/.4 plan:13956, 14015, 14038; WP-23; BD-056, BD-087, BD-046b. No line puts MCP or the sidecar at M0 | — |
| F08 (L-08) | CLOSED | Oracle posture row plan:10459; FrankenSim line plan:10462–10466 (P5A:186); oracle closure plan:10480; atlas M1 cell "none" plan:10870 (P5A:594) and plan:10876–10878; §32.9 plan:11342–11345; §41 intro plan:13919–13920; WP-08 plan:14074 (P7:167); WP-34 plan:14100; BD-018 and BD-084 plan:14127, 14196; spine:386, 391. `rg "oracle adapter"` finds 0 | — |
| F09 (L-09) | CLOSED | 253 row plan:11722 (P5B:334), non-matdb only, exit 3; INV-DATA-2 plan:11680–11682; FX-DATA-RIGHTS-02 plan:11820–11821 (P5B:431); P5A plan:11163–11164; App F.2 plan:14791; F.5 plan:14820–14822; reg plan:16117 | — |
| F10 (L-10) | **RESIDUAL** | Closed elsewhere: the 255 row plan:11724 (P5B:336), INV-DATA-2 plan:11678–11680 and App F.3 plan:14803. **Residual** at plan:12451 (P5B:1063), §34.6 world table, Shadow row: "leaking `Tenant(t)`-labelled capacity into public twin exports (`FCONC-REF-255`)". A `Tenant(t)` flow is a `ConfLabel` flow, so per F10 it refuses P2's 211 | Replace "(`FCONC-REF-255`)" with "(P2's `FCONC-REF-211`)" at P5B:1063 |
| F11 (L-11) | CLOSED | 252 row "Withdrawn; never emitted", plan:11721 (P5B:333); reg plan:16116; §I.1 plan:15957; App F plan:14777, 14808; IR-26 L3 plan:275 (P01:167); spine:418, 448–449. No live citation remains | — |
| F12 (L-12) | CLOSED | 810 row plan:12391 (P5B:1003); reg plan:16363; IR-26 L3 plan:275. The only other "810" is a dollar amount (plan:7417) | — |
| F13 (L-13) | CLOSED | `rg LaneDataView` finds 0 in the plan. §33.4 plan:11651–11660 (P5B:263–265): "No wrapper type exists". `lanes --json` emits `LaneStatus` (plan:1823, 11765; P5B:377). See C7 for a stale field list | — |
| F14 (L-14) | CLOSED | ADR-DATA-02 plan:11476–11487; P5A plan:10413, 10599; F.1 heading plan:14767–14770; App G plan:14941 (APP_G:104); App H plan:14969 (APP_H:22); BD-003 plan:14111; §41.1 plan:13945–13947. No text describes a tier as the control | — |
| F15 (L-15) | CLOSED | GATE-GYM-FOIL-01 plan:9306–9321 (P4:1053): the rival slate, its exclusions, the NI leg at −δ_ctrl, and the NC-* exemption from 647. Also §27.10 plan:8780–8811; KILL-GYM-CTRL plan:9440–9448 (P4:1183); KILL-GYM-ACC "B6 futility only" plan:9437–9439; BET-2 plan:402 (P01:265); PM-CON-06 plan:13711 (P6:141); §41.2 kills plan:13991; regs plan:13666–13667. See C1 | — |
| F16 (L-16) | CLOSED | Visibility plan:8745–8750; K-2 `DiscoveryReward` plan:8492–8496; K-8 per-family counts plan:8525–8526; G-POST-1 plan:9202–9206 (P4:946); §27.20–§27.21 plan:9264–9282 (P4:1000, 1023): `--per-exposure` is `qual:admin` and MCP rejects it (338). Workbench plan:10190–10194; INV-QUAL-2 plan:5748 | — |
| F17 (L-17) | **RESIDUAL** | Closed in P2: ADR-FCST-05 plan:1682–1685 (P2:981); GATE-FCST-01 plan:1835–1839 (P2:1133); GATE-DATA-RHO-01 plan:1840–1846; regs plan:13446, 13458, 15172; `LaneStatus.delta_min` plan:1756. **Residual** in P5B §33.9, GATE-DATA-RHO-01 step 5, plan:11858–11861 (P5B:470–473): "5. before any counted resolution, register conservative covariance scenarios …, `n_req` and its planned horizon …, the planning label, and the predeclared nuisance re-estimation (Month 12 and Month 18)." Two problems: P2's GATE-FCST-01 fixes the re-estimation procedure and its dates in the Day-1 registration, and F17 limits Month 3 to scenarios, n_req and the label. Also, "before any counted resolution" is FE2-01's unmeetable Month-3 timing, because resolutions start in Month 1–2 | Rewrite P5B:470–473 as "5. at Month 3, register conservative covariance scenarios …, `n_req` and its planned horizon …, and the planning label; the re-estimation dates are those of the Day-1 registration (`GATE-FCST-01`)" |
| F18 (L-18) | CLOSED | §9.6 plan:1500–1512 (P2:799); example plan:1524–1530; FX-ID-CONF-06 plan:1568–1570; App D.9 plan:14628–14630 (APP_D:150); §34 plan:12040–12048 defers to §9.6; reg P2:2073. Recomputed: 0.9332 × 0.58 = 0.5413 ≤ 0.5545 (= 0.956 × 0.58) | — |
| F19 (L-19) | CLOSED | plan:1875–1882 (P2:1172); reg P2:2085; ADR-FCST-07's minimum-count rule plan:1706–1708. Recomputed exact CP90: warm 0.8300–0.8978, cold 0.5130–0.6825, 6/10 0.3035–0.8500, marginal 0.7642–0.8324 | — |
| F20 (L-20) | CLOSED | §27.13 plan:9011–9015 (P4:757); P3C §22.9 class in prose plan:6715 (P3C:528). The H.4 register (plan:15026–15040) has one row per foil, and FOIL-MKT-GOUGE appears once (§27.13), with the FenceEligibility mapping | — |
| F21 (L-21) | CLOSED | §28.14 plan:9896–9899 (P4:1641), "[M3] … `fconc-authd authority ratify`"; GATE-REVIEW-01-CONC M3 plan:9928; KILL-AUTH-RATIFY-CONC M3 plan:9960 (P4:1703); §28.18 plan:9986–9987; §41.3 plan:14025; §41.4 plan:14038, 14045; WP-13 plan:14079; BD-046b plan:14173. See C4 | — |
| F22 (L-22) | **RESIDUAL** | The gates are closed: GATE-GYM-VOI-01 plan:9408–9416 (P4:1153); GATE-WORKBENCH-01 plan:10233–10242; GATE-OBS-01 plan:12602–12607 (P5B:1214); BET-OBS-1 plan:12644–12647 (P5B:1256); regs plan:13488, 13527, 13618, 15923. **Residual** in P5B ADR-TWIN-08 prose, plan:12205–12206 (P5B:817–818): "P4's `GATE-GYM-VOI-01` (§27.22, with K-9) is the gym's scoring of this `EvidencePlan`: sealed-world regret per dollar and per day against equal-cost random acquisition". This names regret as the gate's statistic. See also C6 | At P5B:817–818, change it to "…: the paired decision-value gain per dollar and per day against equal-cost random acquisition, with regret reported as a diagnostic" |
| F23 (L-23) | CLOSED | Owner plan:12580–12585 (P5B:1192), "M3–M4 … cannot exist before about Month 14"; reg plan:13610 (P5B:1597); §41.4 plan:14039. See C3 for how §41 lists it at two milestones | — |
| F24 (L-24) | CLOSED | KILL-CONS-1 plan:2377–2392 (P2:1683) with FX-KILL-CONS-01; KILL-RMX-LEAK plan:5181–5183 (P3B:1090); §41 tenant-conditional list plan:13932–13935 (P7:32); §41.1 plan:13966–13967 (P7:60); §41.3 plan:14025 (P7:118); regs plan:13646, 13685; BD-008. Neither kill is listed as a milestone kill | — |
| F25 (L-25) | CLOSED | §29.5 plan:10086–10094 (P4:1826). The parsed FX-ENV-EX-01 `refusal` keys are `RefusalBody` then `RefusalExplanation`, in order, and `next_actions[0]` = {verb, argv, why, unlocks}. Also P2 `RefusalBody` plan:2012–2017; §29.7 plan:10158–10160; 315's fix plan:9865 (P4:1608) and plan:2218–2221. `rg "\bcmd\b"` finds 0 | — |
| F26 (L-26) | CLOSED | FX-ENV-EPI-01 plan:2042–2061 (P2:1339); FX-ENV-EX-01 plan:10057–10079 (P4:1808). Both parse with no duplicate key, and both `epistemic` key lists equal `Epistemic`'s 12 fields in struct order. Both carry `{"kind":"NotAssessed"}`, and no bare `"NotAssessed"` occurs. See C2 | — |
| FE1-01 | CLOSED | Same as F01 | — |
| FE1-02 | CLOSED | Same as F08: WP-08 plan:14074 has no worker; WP-34 and BD-084 hold the M2 worker | — |
| FE1-03 | CLOSED | Same as F03 | — |
| FE1-04 | CLOSED | App G plan:14938 (APP_G:101): "RL-TEN-STR, the tenant lane … from tenant lab exports (Shadow from M2) … never the acceptance observation" | — |
| FE2-01 | **RESIDUAL** | Same as F17 (P5B:470–473) | As F17 |
| FE2-02 | CLOSED | Same as F18 | — |
| FE2-03 | CLOSED | Same as F19 | — |
| FE2-04 | CLOSED | plan:2951–2955 (P3A:463): "`RawOrganic` maps to P3C's `Origin::RawOrganic` … 161 cannot fire"; `Co2Method::PhysicalLedger{ledger}` is Sim only. `rg "no raw-organic value"` finds 0 | — |
| FE3-01 | CLOSED | Same as F04 | — |
| FE3-02 | CLOSED | Same as F05 | — |
| FE3-03 | CLOSED | Same as F03 | — |
| FE4-01 | CLOSED | Same as F01 | — |
| FE4-02 | CLOSED | Same as F15 | — |
| FE4-03 | CLOSED | Same as F16 | — |
| FE5-01 | CLOSED | Same as F07 | — |
| FE5-02 | CLOSED | Same as F09 | — |

### Staged gates: owner against §37, §41, §42 and §43

| Gate | Owner stage (plan line) | §41 | §43 beads | Result |
|---|---|---|---|---|
| SEAL-01 | M0 leg; M1 full (9291) | M0 13957; M1 13979 | BD-014; BD-064 | consistent |
| WIRE-LOSSLESS-01 | a M0, b M2, c M3 (13222) | 13956; 14015; 14038 | BD-056; BD-087; BD-046b | consistent |
| QC-PROT-01 | M0 toy; M1 fuzz (5839) | 13958; 13981 | BD-059; BD-066 | consistent |
| QC-LB-01 | M0 toy; M1 planted (5833) | 13958; 13981 | BD-015; BD-030 | consistent |
| LEDGER-01 | M0 in-memory; M1 fsqlite (2337) | 13952; 13973 | BD-008; BD-085 | consistent |
| CONS-01 | M0 types; M1 kernels (2357) | 13952; 13973 | BD-008; BD-085 | consistent |
| MATDB-01 | M1 Oracle; M2 worker (11342) | 13977; 14005 | BD-018; BD-084 | consistent |
| MAT-BAL-01 | FC-1 M1; KAT 11 and FC-2 subset M2 (4578, 3103) | 13977; 14005 | BD-024; BD-038 | consistent |
| TWIN-CLOSE-01 | M1/M2 (12557) | 13987; 14012 | BD-033; BD-079 | consistent |
| TWIN-LANE-01 | M3–M4 (12580) | 14039; 14057 | BD-046c (in BD-049) | see C3 |
| PARITY-01 | M1 CLI; M2 MCP; M3 workbench (10222) | 13986; 14015; 14038 | BD-032; BD-087; BD-046b | consistent |
| PERM-01 | M1; M2 Sim; M3 ratified (9936) | 13986; 14014; 14038 | BD-070; BD-076; BD-046b | consistent (see C4) |

## 2. New contradictions introduced

**C1. BET-2 lets the score change that GATE-GYM-FOIL-01 and KILL-GYM-CTRL forbid changing** (F15 edit).
- **Side A.** BET-2, plan:402 (P01:265): "KILL-GYM-CTRL (IR-27 F15): the control audit's claims are quarantined
  and the fixture, model or solver is investigated; the acceptance score is redesigned before any Quality claim."
- **Side B.**
  - GATE-GYM-FOIL-01, plan:9317 (P4:1060): "any failure of this gate opens an investigation of the fixture, model or
    solver, never of the objective."
  - KILL-GYM-CTRL, plan:9447 (P4:1190): "the objective is never changed to make a control pass."
- **Fix.** In BET-2, replace "the acceptance score is redesigned before any Quality claim" with "a new versioned
  fixture, model or solver must pass GATE-GYM-FOIL-01 before any Quality claim; the objective is not changed".

**C2. IR-27 F26's tagging rule is universal, but `weakest_class` is a bare name of a fielded enum.**
- **Side A.** IR-27 F26, plan:276 (P01:168): "an enum with any fielded variant is tagged by `kind` in every variant
  (`{"kind":"NotAssessed"}`)".
- **Side B.**
  - `EvidenceClass` has the fielded variant `Transferred { aoa: AoaRef }` (plan:857–858; P2:155).
  - FX-ENV-EPI-01, plan:2044 (P2:1341): "`weakest_class` is the bare `EvidenceClass` variant name (ADR-GUARD-06)".
  - FX-ENV-EX-01 carries `"weakest_class":"Derived"` (plan:10064).
  - ADR-GUARD-06 says `weakest_class` "takes exactly the `EvidenceClass` variant names".
- **Fix.** Add to IR-27 F26: "except `epistemic.weakest_class`, which carries the bare `EvidenceClass` variant name
  (ADR-GUARD-06)".

**C3. GATE-TWIN-LANE-01 is an M3 exit and also an M4 fallback** (F23 edit to §41).
- **Side A.**
  - §41, plan:13899 (P7:3): "A milestone exits only when every gate listed for it has a passing record".
  - §41.4, plan:14039 (P7:132), lists GATE-TWIN-LANE-01 at M3.
  - BD-049, the M3 exit review (plan:14181; P7:273), depends on BD-046c, whose done-when is GATE-TWIN-LANE-01.
- **Side B.**
  - §41.5, plan:14057 (P7:150): "GATE-TWIN-LANE-01, if it did not pass at M3".
  - The owner, plan:12583–12585: an underpowered result "is `InsufficientEvidence` … and is not killed". That outcome
    is neither a pass nor a recorded kill, so M3 could not exit.
- **Fix.** List the gate only at M4 (with M3 as its earliest attempt), or mark it at M3 as "attempted;
  `InsufficientEvidence` carries to M4 and is not an M3 exit". Then move BD-046c from BD-049's dependencies to
  BD-052's.

**C4. GATE-PERM-01 issues permissions at M2, but issuing is defined as a ratification, which is M3 only** (F21 edit).
- **Side A.** §28.14, plan:9900–9901 (P4:1644): "`fconc permission show|verify <id>` (read and verify only; issuing
  is a ratification)".
  - plan:9898 (P4:1641): "no ratification is signed before GATE-REVIEW-01-CONC passes".
- **Side B.** GATE-PERM-01, plan:9936 (P4:1679): "M2 issuance by the Sim world's scripted authority through
  `fconc-authd`". §41.3 lists this M2 leg (plan:14014).
- **Fix.** At P4:1644, write "issuing is a ratification, or in Sim the world's scripted authority (§28.4)".

**C5. `ValuationRef` now sits in `fconc-gym::company`, but an `fconc-world` type holds it** (F03 edit).
- **Side A.**
  - §26.1 plan:7866 (P3C:1679) and §26.4 plan:8065, 8077–8078 (P3C:1878) place `ValuationRef` in
    `fconc-gym::company`, "cited by P3A ScmInvestment".
  - `ScmInvestment { … valuation: ValuationRef }` is in §17.4 (plan:3940–3941; P3A:1452). §17.1's code home is
    "a new `fconc-world::scm` module" (plan:3768; P3A:1280).
- **Side B.** The dependency law, plan:10891 (P5A:615): "`fconc-world` on core, materials and solve. `fconc-gym` on
  core, ledger, world, solve and materials." A world type that holds a gym type is an upward edge, which the law
  and `check-layers` refuse.
- **Fix.** Move the digest-reference type `ValuationRef` to `fconc-core::econ` (M0) and keep `ValueReport` in
  `fconc-gym::company`, or home `ScmInvestment` outside `fconc-world`.

**C6. IR-27 F22 says the workbench passes per dollar and per day; its gate passes per task.**
- **Side A.** IR-27 F22, plan:276 (P01:168): "GATE-GYM-VOI-01, GATE-WORKBENCH-01 and GATE-OBS-01 pass on paired
  decision-value gain per dollar and per day".
- **Side B.** GATE-WORKBENCH-01, plan:10235–10240 (P4:1977): "the paired decision-value gain per task … Pass iff
  the 95% lower bound of the paired value gain is > 0".
- **Fix.** Amend IR-27 F22 to "(per dollar and per day for VOI and OBS; per task for the workbench)".

**C7. §33.4's list of P2's `LaneStatus` fields omits the new `delta_min`** (F17 edit).
- **Side A.** P2 `LaneStatus`, plan:1756 (P2:1053), now has `pub delta_min: Ratio`.
- **Side B.** §33.4, plan:11651–11652 (P5B:264): "P2 owns the type and its other fields (lane, protocol, archive,
  rho_basis, n_eff_planning, n_req, alpha_i, test, test_family, counted, late, next_cutoff, verdict)". The list
  has no `delta_min`.
- **Fix.** Add `delta_min` after `test_family` at P5B:264.

## Re-check after the lead's fixes

Checked against the regenerated plan (16,403 lines, sha256 prefix 2a37d3cf35663d53), DISPOSITION_FE.md's follow-up
table and the lead's `verify_fix.py` edit pairs. Each item was searched across the whole plan with rg, not only on
the edited lines. The old wording was also searched in `plan_parts/` and `PLAN_SPINE.md`: no stale copy remains (the
only two hits are unrelated uses of "bare").

| Item | Verdict | Evidence |
|---|---|---|
| R1 (F10) | CLOSED | plan:12458 (P5B:1064), Shadow row: "leaking `Tenant(t)`-labelled capacity into public twin exports (P2's `FCONC-REF-211`; IR-27 F10)". All the other 255 lines agree: plan:11686 "255 is the licence branch only", plan:11730, plan:11832, plan:14810 "refuses with P2's `FCONC-REF-211` … never with the licence", plan:14815 and register plan:16126 "(licence only; ConfLabel: P2 211/212)". No `Tenant(t)` text pairs with 255. |
| R2 (F17, FE2-01) | CLOSED | plan:11864–11867 (P5B:470): "at Month 3, register … `n_req` …, and the planning label. These are planning quantities only … The nuisance re-estimation dates (Month 12 and Month 18) are part of the Day-1 registration (P2 GATE-FCST-01)". This matches P2 GATE-FCST-01, plan:1837–1841 (P2:1138), "together with the predeclared nuisance re-estimation procedure and its dates (Month 12 and Month 18)". It also matches GATE-DATA-RHO-01 at plan:1842–1849, the register at plan:13454 and plan:11869–11873. "before any counted resolution" has 0 hits in the plan. |
| R3 (F22) | CLOSED | plan:12211–12213 (P5B:817): "paired sealed-world decision-value gain per dollar and per day … (regret is a diagnostic only; IR-27 F22)". This matches the owner, plan:9413–9417 ("Regret … decides nothing"), plan:12610–12615, the register at plan:13496 and 13535, and §28's table at plan:9630. "regret per dollar" has 0 hits. The remaining regret mentions (plan:12206, the realized-VOI booking; plan:10274 and 13887, OPEN-SURF-3's dollar-fixed material lift) gate nothing. |
| C1 | CLOSED | BET-2, plan:402 (P01:265): "investigated and re-versioned; the objective is never changed to make a control pass, and no Quality claim ships until the new version passes". This matches KILL-GYM-CTRL at plan:9445–9453 ("register[s] a new versioned fixture, model or solver; the objective is never changed"), plan:3206, 8051 and 9029, and PM-CON-06 at plan:13719. "acceptance score is redesigned" has 0 hits; the only "redesign" hits are KILL-AUTH-RATIFY-CONC's review cards (plan:9967, 13648), which is unrelated. |
| C2 | CLOSED | plan:859–860 (P2:156) add `pub enum EvidenceClassKind { … Transferred, … }`, which is "fieldless, so it serializes as a bare name (IR-27 F26)". plan:2009 (P2:1306) gives the type: `weakest_class: EvidenceClassKind`. FX-ENV-EPI-01 at plan:2046–2047 (P2:1344) reads "the bare `EvidenceClassKind` name … so the tagging rule holds". The fixtures `"ModelledUncalibrated"` (plan:2055) and `"Derived"` (plan:10070) are Kind names. One nit: ADR-GUARD-06 (plan:1988; P2:1283, "takes exactly the `EvidenceClass` variant names") and P4's note (plan:10107) still name `EvidenceClass`. The variant names are identical, so neither contradicts. |
| C3 | **OPEN** (part) | The double listing is gone. The owner, plan:12587 (P5B:1192), now reads "M3"; plan:12591 reads "it is an M3 exit (Month 18)"; the register at plan:13618 reads "(M3)"; §41.4 at plan:14047; IR-27 F23 at plan:276. "if it did not pass at M3" has 0 hits, and §41.5 (plan:14059–14066) no longer lists the gate. One half of C3 still stands. The owner keeps "An underpowered result is `InsufficientEvidence`: the twin stays scenario-only (`FCONC-REF-806`) and is not killed" (plan:12591–12593; P5B:1197–1198). §41 keeps "A milestone exits only when every gate listed for it has a passing record" (plan:13907; P7:3). BD-049 keeps "§41.4 all green, or kills recorded with IR-21 dispositions" (plan:14188; P7:272). §38 has no kill row for this gate: TWIN-LANE appears only at plan:276, 12394, 12587, 13618, 14047, 14150, 14181 and 14315. So an underpowered result at Month 18, which is likely only about four months past the earliest possible data, is neither green nor a recorded kill, and M3 cannot exit. Removing the M4 row took away the only place that result could go. **Minimal fix:** at P5B:1197–1198, name the scenario-only outcome as the gate's pre-named fallback with its IR-21 columns (class InsufficientEvidence; quarantine: twin-seeded FC-5 confirmation worlds only; residual exit: the first-print tape stays witnessed; reentry: a later passing record). Index it in §38 and make BD-049 read "…, or kills and fallbacks recorded with IR-21 dispositions". |
| C4 | CLOSED | plan:9905–9907 (P4:1644): "outside Sim, issuing is a ratification, M3; in Sim the world's scripted authority issues through `fconc-authd`, M2". This matches GATE-PERM-01 at plan:9942–9943, §41.3 at plan:14022, §28.4's Sim row at plan:9587 ("scripted Sim authority per world"), plan:9693 ("issued only in `fconc-authd` by a signature act") and §28.8 at plan:9785–9786. The rule "no ratification is signed before GATE-REVIEW-01-CONC" (plan:9903–9904) no longer conflicts with M2 Sim issuance. |
| C5 | CLOSED | plan:3944–3945 (P3A:1453): `valuation: ValuationId /* … fconc-world cannot depend on fconc-gym, so it holds only the id (fconc-core::ids) */`. Every other `ValuationRef` mention agrees: plan:7870–7871 (P3C:1679), plan:8030 and 8034, plan:8070, plan:8082–8083 (P3C:1892, "P3A cites it by ValuationId"), register plan:15139 (ADR-CAP-09) and IR-27 F03 at plan:276. No `fconc-world` type names `ValuationRef` now, so the dependency law (now plan:10897) holds. A digest-based id has a precedent, `ObligationId(pub Digest32)` at plan:8459. |
| C6 | CLOSED | IR-27 F22, plan:276 (P01:168): "GATE-GYM-VOI-01 and GATE-OBS-01 pass on paired decision-value gain per dollar and per day, and GATE-WORKBENCH-01 on paired decision-value gain per task". This matches the owner at plan:10239–10246 (P4:1978, "the paired decision-value gain per task"), the register at plan:13626, §28's table at plan:9629 and plan:614. No text applies "per dollar" or "per day" to the workbench. |
| C7 | CLOSED | plan:11657–11658 (P5B:264): "… alpha_i, test, test_family, delta_min, counted, late, next_cutoff, verdict". This matches P2 `LaneStatus` at plan:1756–1760. One nit: the `lanes --json` sentence at plan:11771–11774 lists only some of P2's fields. It already left out `lane`, `protocol`, `late` and `next_cutoff`, so it is not a closed list and does not contradict. |
| §5.4 cell | CLOSED | plan:613: "ToyFixture M1–M2 · IndependentVerifier M3 · AdmittedProduction M4 (FC-4)". This matches plan:10887 and IR-27 F03. |

**New contradictions from the fixes: none found.** Each edited line was checked against its owner, the register,
§41 and §43. The `EvidenceClassKind`, `ValuationId` and Sim-issuance wording add no conflict. The one open item is
the C3 exit path above; the fix did not create it, but removing the M4 row left it with no route.
