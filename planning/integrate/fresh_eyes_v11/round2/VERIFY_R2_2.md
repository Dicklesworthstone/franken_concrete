# VERIFY_R2_2 — Verifier 2, round 2

**Scope:** every finding in R2-C.md (9), R2-D.md (13) and R2-E.md (16), 38 in all, plus the brief's step-3
regression sweep.

**Evidence base:**
- Every citation is `part:line` in `planning/plan_parts/*.md` or `planning/PLAN_SPINE.md`, as the parts stood at
  the verify brief's time (P7_lead.md was last modified at 12:44:09).
- Fixer claims (FIX_R2_*.md) were used only to locate text. Every cited line was opened.
- The assembled plan (12:43:44) predates P7's last edit, so its line numbers are not used.
- assemble.py was not run.

**Totals:**
- 37 RESOLVED, 1 PARTIAL, 0 OPEN, 0 REJECTED-OK.
- 10 regression rows.
- 16 new defects: 1 medium and 15 low.

## Verdicts

| Finding | Verdict | Evidence (part:line) | What remains |
|---|---|---|---|
| R2C-01 | RESOLVED | **GATE-PLACE-02 (P3B:1105–1126):**<br>• two IUT legs: yd³ and $ per cluster;<br>• pass when LB > 0 on both legs at α_i, on the `ClaimKey` ledger;<br>• power register at P3B:1118: factor 17.16 → 108 clusters (reproduced: 17.161 → 108; 20.341 → 128 at α₂).<br>**KILL-PLACE-1** reads the upper bounds (P3B:1153–1166).<br>**Register rows:** P3B:2311 and 2313. **OPEN-PLACE-2:** P3B:1182 and 2322. | Unit nit in OPEN-PLACE-2's default (V2-04) |
| R2C-02 | RESOLVED | **GATE-TWIN-LANE-01 (P5B:1300–1331):**<br>• the clock counts from t0 (1304–1308);<br>• M3 deciding date, IE when short, one rerun at M4 (1309–1312);<br>• `TestSpec` and δ_min registered at t0 (1314);<br>• IUT over both lanes at 0.025 (0.00833 at the rerun) in its own family (1318);<br>• the KILL-WEDGE-SPLIT case (1327).<br>**P7 matches:** P7:179 and BD-034 (P7:289).<br>**Power reproduced:** 0.179 at T = 12; joint power 0.032–0.179. | — |
| R2C-03 | RESOLVED | **Sizing a selection:** P4:1140–1148.<br>**Receipt audit field:** P4:243.<br>**Register row:** P4:2417.<br>**Reproduced:** 176 clusters at SNR 0.3 and 395 at SNR 0.2. At 80 clusters, per-row power is 0.850 and 0.557. | — |
| R2C-04 | RESOLVED | **Fixed-bar CP design:** P3C:415–428.<br>• P3C:420: P(1 ≤ k ≤ 5) = 0.45 and P(k = 1) = 0.33 at a 1% rate (reproduced: 0.4473 and 0.3294).<br>• P3C:424: a rerun passes from n = 81 (k = 0) and n = 120 (k = 1) (reproduced).<br>**KILL-FENCE-1:** `ModelInvalid` only, and 1–5 false alarms of 59 is the gate's IE verdict (P3C:513–515).<br>**Register rows:** P3C:2221 and 2230. | — |
| R2C-05 | RESOLVED | **GATE-FCST-SIZE-01:** P2:1218–1236, with the exact-binomial K_i band, the printed P, the run before the seal and the failure path.<br>**Register rows:** P2:2155 and P2:2244.<br>**Reproduced:** K = 111 at 0.00833 and 297 at 0.025, with P(all six) = 0.991.<br>**Rejected bands:** the normal approximation admits 110 and 295 (P 0.9875 and 0.9867); the 2 SD band admits 101 and 281 (P 0.856 and 0.868).<br>No "2.94" appears in any part. | — |
| R2C-06 | RESOLVED | **Scoped by δ:** P4:105–115 (ADR-GYM-08), P4:1250–1252, P01:157 (IR-07), APP_D:49–50 and P2:1035 (δ = 0.2σ).<br>**Reproduced at δ = 0.3σ:** horizon 145 vs 69 (2.10); median 1.22–1.32×; mean 1.42–1.50×. | — |
| R2C-07 | RESOLVED | P5B:422: "M24 MDE at α_i ≈ 0.32–0.70 SD".<br>Reproduced: factor 1.1549 gives 0.323, 0.439 and 0.704. | — |
| R2C-08 | RESOLVED | **IUT over six contrasts, no any-of rule:** P5B:1356–1360.<br>**Seeds sized for the weakest class:** P5B:1361–1364.<br>**Power register:** P5B:1365–1369.<br>**BET-OBS-1 reads one named contrast:** P5B:1430–1431. | — |
| R2C-09 | RESOLVED | P01:276 (BET-3) and P01:570 (register) both say "planning-equivalent n_eff ≥ 80". | — |
| R2D-01 | RESOLVED | **KILL-FCST-1 (P2:1268–1295):** its class is never IE. The IE branches are listed and tested by FX-KILL-FCST-01.<br>**The relabel holds everywhere it appears:**<br>• P5B:581 (row);<br>• P6:93–97 (§36.4 example);<br>• P01:266 (§1.4) and P01:276 (BET-3);<br>• P7:133–136 (M1), P7:189–190 (M3) and P7:203–204 (M4).<br>**Rules:** P01:171 (IR-21) and APP_G:98 (FailureClass). | P7:189 lets the kill fire at M3 "on a powered null", which cannot occur before Month 24 (V2-03) |
| R2D-02 | RESOLVED | **Beads:**<br>• BD-001 asks OPEN-FCST-1 in Week 1 (P7:254);<br>• BD-002a has no deps (P7:255);<br>• BD-002 caches only T1 and T2-OPEN until BD-003 closes (P7:256);<br>• BD-003 deps BD-002 and BD-004 and carries GATE-DATA-02 (P7:257);<br>• BD-009 deps BD-002, BD-002a and BD-008 (P7:263).<br>**Elsewhere:** P7:74; OPEN-FCST-1 is due in Week 1 (P2:1303, P2:2179). | — |
| R2D-03 | PARTIAL | **Done:**<br>• §5.5 names fixtures or gates for the Shipment, Low result, Explanation and Confirmation legs (P01:476–484);<br>• BD-073 deps BD-036, BD-067, BD-038, BD-074, BD-075 and BD-078 (P7:309). | The "Heat and congestion" leg's owner is still "CAP-PLACE" (P01:481), a capability rather than a fixture. It should name GATE-PLACE-01 or FX-PLACE-JOINT-01 (P3B:914–918). |
| R2D-04 | RESOLVED | **KILL-CEGIS-1:** P4:1336–1343, with GATE-CEGIS-01's outcomes at P4:1232–1240.<br>**KILL-WORKBENCH-1:** P4:2240–2246.<br>**GATE-GEN-01** is integrity-class (P2:1908–1913).<br>**§5.4** lists the kills (P01:449–462). | — |
| R2D-05 | RESOLVED | BET-5 names GATE-TWIN-LANE-01 (M3) (P01:278). | — |
| R2D-06 | RESOLVED | **App H.1** has rows for gates.toml (FMT-GATE-1, with `ie_allowed` and the registered design), kills, opens, formulas, schemas and units (APP_H:9–13).<br>**The `ie_allowed` list:** APP_H:44–49.<br>**§36.2 rule 10** names the gate registry (P6:63–71).<br>**FMT-GATE-1 register row:** P6:210. | — |
| R2D-07 | RESOLVED | **G.1 rows:** H-000, CC-n, K-n, NL-n and INT (APP_G:20–24).<br>**G.3 entries:**<br>• ClaimKey and Cluster (APP_G:83–84);<br>• FailureClass (98) and NotRun (103);<br>• SkillCandidate (115);<br>• TaskEquivKey, Terminal record and Tier A (118–120). | K-n points at §27.2 instead of §27.5 (V2-08). A blank line at APP_G:117 splits the G.3 table (V2-09). |
| R2D-08 | RESOLVED | P5B:487–491: "which holds FWER ≤ 0.025, where three unsplit tests would give 0.0731". | — |
| R2D-09 | RESOLVED | P01:457 and P01:462 give IR-21 levels at M3. | — |
| R2D-10 | RESOLVED | P01:423 reads "MYB 2023 T5 (93), GHGRP RY2023 (91), MSHA SIC 324100 (84) and NEI (97), joined through FRS", which matches P2:569–573. | — |
| R2D-11 | RESOLVED | P01:5–6 reads "F01–F27". P01:78–79 reads "F01–F26 … then added F27". | — |
| R2D-12 | RESOLVED | P01:168 (IR-18) reads "(FX-QC-BRANCH-01, -02)". | — |
| R2D-13 | RESOLVED | P7:3–14 states one rule, with no "pre-named fallback". The exit discipline is at P7:23–26. | — |
| R2E-01 | RESOLVED | **The rule:** P6:40–49, P7:9–11, P01:171 and P01:178 (IR-28 G01/G02).<br>**Power registers:**<br>• SCMNET (P3A:1609–1620);<br>• PLACE-02 (P3B:1118);<br>• MATLAB-01 (P3B:1861–1869);<br>• VOI-01 (P4:1266);<br>• WORKBENCH-01 (P4:2214–2219);<br>• OBS-01 (P5B:1365–1369);<br>• TWIN-LANE-01 (P5B:1314–1321).<br>**BD-036** cites §41's rule (P7:300). | Two IE-naming exit gates have no register or `ie_allowed` entry (V2-01, V2-02) |
| R2E-02 | RESOLVED | **Planning effects come first:** P4:898–902.<br>**POWER-01 runs once; a second pilot refuses 611:** P4:1119–1125.<br>**`--delta` is a what-if:** P4:914–915 and P4:1072. | — |
| R2E-03 | RESOLVED | **OPEN-GYM-12 and -13 give m_disp and η an owner and a due date:** P4:1369–1370.<br>**G-SLATE-1 freezes them:** P4:1014–1020. | — |
| R2E-04 | RESOLVED | **Access classes:** K-2 (P4:264–270) and K-9 (P4:301–307); also P4:1096.<br>**VOI shapes and verbs:**<br>• P5B:861–865;<br>• `VoiRealized` and `VoiFamilyAggregate` (P5B:958–971);<br>• P5B:1112–1116. | — |
| R2E-05 | RESOLVED | **Differencing rule:** P4:528–533.<br>**GATE-SEAL-01 battery:** P4:1108–1116. | — |
| R2E-06 | RESOLVED | **Compiler input "Demonstrated":** P4:1677–1685.<br>**GATE-LADDER-01 input and default:** P4:1845–1858.<br>**Coherence with each `ie_allowed` gate set to IE:** P6:104–106 and P7:27–28. | — |
| R2E-07 | RESOLVED | **P4 kill preamble:** P4:1284–1294.<br>**Every P4 bullet kill names a residual exit:** resid.py flags none in P4.<br>**KILL-OBS-1 uses the default:** P5B:1444.<br>**P7 states one rule:** P7:23–26. | — |
| R2E-08 | RESOLVED | **`TaskEquivKey`:** P4:173–181 and P4:205–207.<br>**`ClaimKey`:** P6:46–49.<br>**App G:** APP_G:83 and 118. | — |
| R2E-09 | RESOLVED | **CON-BL-01 per-leg outcomes:** P4:979–988. The 226/197/111, 275/239/135 and 281/245/138 rows reproduce.<br>**B6 per-leg outcomes:** P4:636–643. | — |
| R2E-10 | RESOLVED | **OBS-01 outcomes reuse VOI-01's partition:** P5B:1370–1379.<br>**KILL-OBS-1 is armed per arm:** P5B:1411–1416 and P5B:1444. | — |
| R2E-11 | RESOLVED | **G-SLATE-1 freezes joint support:** P4:1014–1020 and P4:179–181. | — |
| R2E-12 | RESOLVED | **The IW-11 family and the ledger:** P2:1007–1012 and P2:1017–1024.<br>**IW-11 lanes at α_i = 0.00833:** P5B:505–515 and P5B:583. | — |
| R2E-13 | RESOLVED | **α, the IUT and a single rerun:** P5B:1314–1321. | — |
| R2E-14 | RESOLVED | **OPEN-SURF-3:** P4:2266. The lift is a $/task value gain on a committed pilot, and regret sets nothing. | — |
| R2E-15 | RESOLVED | **GATE-GYM-OA-01 Legs:** P4:1210–1219. Only the probe leg ends IE; admission and strength go to KILL-GYM-4, and the seal leg to KILL-GYM-SEAL.<br>**Also stated at:** P4:1345–1348, P7:114 and P4:2431. | — |
| R2E-16 | RESOLVED | **ADR-FCST-06 conditional-power futility:** P2:1025–1033.<br>**`FutilityRule` in `LaneStatus`:** P2:1100 and 1105.<br>**A retired lane is an IE verdict:** P2:1029 and P5B:583. | — |

## Regression sweep

**Clean rules:**
- **G01.** No "all green", "different exits", "kills and IE recorded" or pre-named-fallback exit appears in the parts or the spine.
  - "pre-named fallback" survives only as the ID-family description at APP_G:10 and PLAN_SPINE:51, not as an exit.
- **G01, residual exits.** No kill's class contains IE (resid.py).
  - No residual exit is its gate's own pass rule. resid.py flagged four kills, and all four name their fallback's gates or other rows:
    - KILL-FENCE-1: ingest and join rows (P3C:513);
    - KILL-CORE: the reviewed rows plus listed exceptions (P5A:503–512);
    - KILL-DECOMP: GATE-SOLVE-CERT-01 (P5A:852);
    - KILL-FC-FSIM-CONSUME: GATE-LIFT-01 (P5A:1185–1190).
- **G02/D2.** "fresh α" appears only in negations: P2:1019, P2:1234, P5B:514, P5B:581, P5B:583 and P6:55.
- **D3.** An IE verdict keeps modelling content: P3A:715, P3A:1032, P3A:1638, P3C:559 and P4:1347.
- **D7.** No "2.94" appears anywhere.
- **G06.** No FA certificate or runtime leg appears at M2:
  - P3C:1652–1674;
  - P7:51, P7:147, P7:165, P7:175 and P7:325 (BD-082);
  - P5A:619.
- **G07.** The twin clock counts from t0 at P5B:1304–1308, P7:179 and P7:289. The one exception is below.
- **G04.** Each checked type has one definition site:
  - `CashClass` P4:439 and `Co2Origin` P2:595;
  - `BiTime` P2:1754 and `AnchoredTime` P2:1750;
  - `RejectReason` P3B:961 (in `fconc-core::conduct`) and `SeamOwnership` P5A:1451;
  - `CarbonState` P2:1736, `MarketMode` P3C:276 and `OutboxState` P2:1743;
  - `CarbonOrigin` and `LotRef` are not defined anywhere.
- **Beads.** These spot checks hold:
  - **R2A-04:** BD-066 now precedes BD-026 and BD-030, and its deps are BD-017a, BD-024, BD-025 and BD-059 (P7:281, 285, 293).
  - **R2A-10:** BD-075 deps BD-038 and BD-042 (P7:311).
  - **R2A-11:** BD-088 builds the TUI and workbench (P7:346), and BD-046b, BD-080 and BD-083 depend on it (P7:319, 323, 326). The workbench arm is at M3 (P7:160, P7:187), and OPEN-SURF-4 is at P4:2267.
  - **R2A-19:** BD-069 deps BD-024 and BD-068 (P7:296), BD-085 deps BD-068 (P7:343), and BD-026 deps BD-017a (P7:281).
  - **R2D-02 and R2D-03:** as in the verdicts above.
  - **Whole table:** 93 beads, no cycles, no dangling deps.

| Rule | Part:line | Quote | Problem |
|---|---|---|---|
| G02 | P3A:686–689 | "An interval that includes zero ends `InsufficientEvidence`, never \"no saving\"" | GATE-KILN-SB-01 is an M3 exit (P7:173) with an IE outcome. It is not in App H's "exactly these" `ie_allowed` list (APP_H:44–47) and has no registered design. Under P7:9–11 its IE result is not terminal (V2-01). |
| G02 | P5B:1380–1384 | "`InsufficientEvidence` is a legal outcome; `Miscalibrated` suspends option ranking" | GATE-OBS-02 is an M3 exit (P7:172). It has the same gap: no `ie_allowed` entry and no design (V2-02). |
| G01 | P6_lead.md:93 | "`FailureClass` \| ImplementationDefect, MissingAccess, ModelInvalid, InsufficientEvidence, …" | This is the §36.4 kill-row field that "each kill row … states". It lists IE as a kill row's class, which contradicts its own example column and APP_G:98 (V2-10). |
| G07 | P5B:561–562 | "IR-27 F23's \"about Month 14\" applies to the twin lane only" | IR-27 F23 (P01:177) now counts from t0. The twin's earliest decision is about t0 + 14, that is Month 19–20 (P5B:1307–1308). The quote is stale and not scoped to t0 (V2-12). |
| D1 | P01_lead.md:535 | "Adopted: … α_i = α/[i(i+1)]" | Old form (V2-13) |
| D1 | PLAN_SPINE.md:161 | "clusters at α_i = 0.05/[i(i+1)]" | Not in D1 form. It equals 2α₁/[i(i+1)] only for the gym's α₁ = 0.025 (V2-13). |
| G02 | PLAN_SPINE.md:170 | "A failed or underpowered gate ends in a typed `FailureClass` (IR-21)." | Omits that an underpowered (short) run is not terminal, and that IE needs `ie_allowed` and a met design (V2-14). |
| G04 | P2:1887 | "**Types (DESIGN; `fconc-ledger::genealogy`).**" | No atlas lists the module: spine §S8 row 3 (PLAN_SPINE:370) and P5A:592 list only cas, journal, mmr, forecast_registry and conservation. Pre-existing; it is in the fixer's P2.orig.md (V2-16). |
| G04 | P4:1635 | "Incumbent exports land only in `fconc-ingest::quarantine`" | The atlas lists no ingest modules. Pre-existing; it is in P4.orig.md (V2-16). |
| Beads | P7:92, P7:332 | M0 lists "GATE-POST-01, GATE-POST-03 and GATE-ECON-01 (toy legs …)". BD-054 closes "GATE-ECON-01 (toy), GATE-POST-03 (toy); FX-POST-IDENT-01, FX-DISC-01". | No M0 bead names GATE-POST-01. Only BD-025 does (P7:280), and it is an M1 bead that is not an ancestor of BD-017 (beads.py) (V2-11). |

## New defects

| Id | Severity | Part:line | Problem | Suggested fix |
|---|---|---|---|---|
| V2-01 | medium | P3A:686–689; APP_H:44–47; P7:173 | **GATE-KILN-SB-01 (M3 exit) ends IE when its 95% interval includes zero.**<br>• It is absent from App H's "exactly these" `ie_allowed` list.<br>• It has no FMT-POWER-1 design (n ≥ 30 seeds is a floor, not a powered n).<br>• So by P7:9–11 its likeliest inconclusive outcome is not terminal, and M3 cannot exit on it.<br>• The P2/P3A fixer left this outcome unchanged on purpose (FIX_R2_P2_P3A.md:62). | Either add GATE-KILN-SB-01 to APP_H:44–47 with a power register (`ClaimKey`, α₁, registered 2% effect, n and power), or drop its IE outcome and route a non-excluding interval to KILL-KILN-2's typed classes |
| V2-02 | low | P5B:1380–1384; P7:172 | **GATE-OBS-02 (M3 exit) says "`InsufficientEvidence` is a legal outcome".**<br>• It is not `ie_allowed` and has no design.<br>• If the IE is the gate's record, it is not terminal.<br>• If it is only the report's verdict value, as in GATE-ID-CAL-01 (P2:897–901), the text does not say so. | State that the gate passes when the `CalibrationReport` is produced and that its IE is the report's verdict. Otherwise add GATE-OBS-02 to App H with a design. |
| V2-03 | low | P7:189–190 (also P7:136) | **KILL-FCST-1 at M3 "only on a powered null".**<br>• NMBAP needs GATE-FCST-03's interval (P2:1271–1272).<br>• For primary lanes that interval exists only at the Month-24 analysis (P2:1285–1286).<br>• So at M3 only the model-failure and integrity branches can fire. | At M3: "only on a model failure or an integrity breach; the Month-18 label is an IE verdict" |
| V2-04 | low | P3B:1182; P3B:2322 | b_$ is defined "$ per cluster" (leg (ii), P3B:1109), but its default is "$0.10/yd³". | Give the default in $ per cluster, or state the yd³-per-cluster conversion used at registration |
| V2-05 | low | P4:2210; P4:2216 | GATE-WORKBENCH-01's pass rule hard-codes "the 95% lower bound", but a rerun spends α₂ = 0.0167. | "the lower bound at 1 − α_i" |
| V2-06 | low | P5B:1203–1212 | **GATE-TWIN-CAP-01's records leave out an unpowered failure.**<br>• The records are a pass, a "powered" MAPE or bias failure (which is the kill), and NotRun when there are fewer than 3 companies.<br>• A MAPE or bias failure on 3 or more companies that is not "powered" has no terminal record.<br>• There is no design and no `ie_allowed` entry. | Define "powered" through a registered design, or state that any MAPE or bias failure on ≥ 3 companies fires KILL-TWIN-CAP |
| V2-07 | low | P3B:1876–1885; P3B:1138–1146; P3B:1886–1893; P3B:2155–2163; P5B:1442; P2:2172 | **Kill-only IE records have no gate and no design.**<br>• The kills are KILL-QUAL-1, KILL-RMX-LEAK, KILL-QUAL-SPEC, KILL-PRE-KIN, KILL-TWIN-DEMOTE and KILL-CONS-1.<br>• Their IE records come from kills, not from `ie_allowed` gates.<br>• P7:9–11 makes IE terminal only for a gate with a met design.<br>• APP_G:100 accepts them ("Some `KILL-` ids record only this verdict"), but §41 never says how they count. | In §41 or §36.4, say that a kill-only IE record (kills.toml flag, APP_H:10) is a terminal record for its kill, or give each one a registered period and n |
| V2-08 | low | APP_G:22 | The K-n row points to §27.2, but K-1…K-9 are in §27.5 (P4:255, P4:259–307). §27.2 is "Verdicts on method" (P4:37). | §27.5 |
| V2-09 | low | APP_G:117 | A blank line between the SourceRights row and the TaskEquivKey row ends the G.3 table. Rows 118–120 (TaskEquivKey, Terminal record, Tier A) then render as plain text with literal pipes. | Delete the blank line |
| V2-10 | low | P6_lead.md:93 | The §36.4 kill-row `FailureClass` field lists InsufficientEvidence among a kill's classes. | Drop IE from the kill-row field, or append "(IE is a gate verdict, never a kill row's class; IR-28 G01)" |
| V2-11 | low | P7:92; P7:332; P7:280 | GATE-POST-01's M0 toy leg has no M0 bead. BD-054 runs its fixture, FX-POST-IDENT-01, but does not name the gate. | Add "GATE-POST-01 (toy)" to BD-054's done-when column |
| V2-12 | low | P5B:561–562 | The stale "about Month 14" for the twin lane. | "IR-27 F23's t0 clock (earliest decision about t0 + 14 months) applies to the twin lane only" |
| V2-13 | low | P01:535; PLAN_SPINE:161 | The rerun schedule is in the old form α/[i(i+1)], or written as 0.05/[i(i+1)] without α₁. | "α_i = 2α₁/[i(i+1)] (α₁ = 0.025 in the gym)" |
| V2-14 | low | PLAN_SPINE:170 | "A failed or underpowered gate ends in a typed `FailureClass`" leaves out the G02 conditions. | Add "; an IE verdict is terminal only for an `ie_allowed` gate whose run met its registered design (IR-28 G02)" |
| V2-15 | low | P01:87–88 | P01 cites `DISPOSITION_R2.md`, which round2/ does not hold yet. | The lead writes it before assembly, or the citation waits |
| V2-16 | low (pre-existing) | P2:1887; P4:1635 | `fconc-ledger::genealogy` (home of `GenNode`) and `fconc-ingest::quarantine` are not in spine §S8 or the P5A atlas (G04). | Add `genealogy` to row 3 of §S8 and P5A:592, and `quarantine` to the ingest row, or re-home the modules |

**Outside scope (pre-existing, noted only):** the MSHA figure of 84 (P2:572) does not match 96 + 2 + 1 (P5B:1515).

## Commands run

Scripts live in the scratch directory, `.../scratchpad/r2verify_2/`. Every run used `python3 -I`.

### xref.py

`python3 -I tools/integrate/xref.py ../COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md` (from `planning/`) printed:
- `lines 17528; sections 45; subsections 370`
- `undefined ids: 49`, which is the baseline B6/B7 provenance list
- `undefined FCONC-REF codes: 0`
- `dangling § refs: 7`: §395, §45, §6.3, §6.4, §6.9, §613 and §70917
- `prose lines > 118 cols: 0`

The assembled plan dates from 12:43:44 and predates P7's last edit, so these counts may lag P7 slightly.

### checks.py (exact binomial, CP bisection, normal powers, C081 re-implementation)

- K_i band:
  - `alpha 0.00833: K=111 P(all six)=0.9909 (K-mean)/sd=3.04`
  - `alpha 0.02500: K=297 P(all six)=0.9910 (K-mean)/sd=3.01`
  - Normal approximation: `admits <= 110 / 295` (`P 0.9875 / 0.9867`)
  - 2 SD band: `admits <= 101 / 281` (`P 0.8559 / 0.8676`)
- Fence:
  - `n=59 CP95 upper: k=0 0.0495, k=1 0.0779, k=2 0.1029, k=5 0.1700, k=6 0.1909`
  - `p=1%: P(k=0)=0.5527 P(k=1)=0.3294 P(1<=k<=5)=0.4473`
  - `rerun at 1-alpha2: k=0 passes from n=81; k=1 passes from n=120`
  - `at 95%: k=1 passes from n=94`
- RL-CON-03 rescale: `factor 1.1549 -> [0.323, 0.439, 0.704]`
- Twin power:
  - `T=12 a=0.025 power@0.3=0.179; T=16 a=0.00833 0.116; T=12 a=0.05 0.272`
  - `delta for 0.80: 0.809`
  - `joint power r=0 0.032, r=0.934 0.141, r=1 0.179`
- Control sizing:
  - `SNR 0.3: n=176; 80-cluster per-row 0.850, 3 rows 0.615`
  - `SNR 0.2: n=395; 0.557, 0.173`
- PLACE-02: `alpha_i 0.025 factor 17.161, n=108; alpha_i 0.00833 factor 20.341, n=128`
- D1 schedules: `a1 0.025: a2 0.00833 total 0.05; a1 0.05: a2 0.01667 total 0.10; a1 0.00833: a2 0.00278 total 0.0167`
- C081:
  - `delta 0.3 tau 0.20: horizon 145 vs 69 (2.10); median 91.0 (1.32x) mean 103.4 (1.50x)`
  - `tau 0.30: median 84.0 (1.22x) mean 98.0 (1.42x)`

### ie_gates.py

`ie_gates.py plan_parts` lists the gates that name IE but are missing from App H's list:
- GATE-CAL-01 (P2:1245)
- GATE-DATA-RHO-01 (P2:1194)
- GATE-FCST-03 (P5B:516)
- GATE-GEN-01 (P2:1908)
- GATE-ID-CAL-01 (P2:897)
- GATE-KILN-SB-01 (P3A:686)
- GATE-OBS-02 (P5B:1380)
- GATE-POST-01 (P4:1160)
- GATE-TWIN-CAP-01 (P5B:1181)

Triage:
- **Benign:**
  - CAL-01 is a fixture result;
  - DATA-RHO-01 carries the label only;
  - FCST-03 is covered by "the forecast lanes' gates";
  - GEN-01 says "no IE";
  - ID-CAL-01 and POST-01 use report verdict values.
- **Defects:** KILN-SB-01 (V2-01), OBS-02 (V2-02) and TWIN-CAP-01 (V2-06).

### beads.py

`beads.py P7_lead.md` printed:
- `beads parsed: 93`
- no cycle and no dangling-dep lines
- `41.1 GATE-POST-01 closed by ['BD-025'] none is an ancestor of BD-017` (V2-11)

### types.py

`types.py planning` printed:
- **Duplicate definitions:** only `Envelope`, and those sites are prose cites of P4's one definition: APP_G:90, P2:1378, P2:1439 and P4:2503.
- **Module paths not in the atlas:** `fconc-ledger::genealogy` and `fconc-ingest::quarantine` (V2-16). Every other cited module is listed in spine §S8.

### resid.py

`resid.py plan_parts` printed:
- **KILL-QUAL-1 and P5A's KILL-FA-LOOP: no residual exit.** Neither needs one: KILL-QUAL-1 is IE-only and has a terminal-record line, and P5A's KILL-FA-LOOP is a pointer to §25.
- **Four "OWN?" flags:** all four name the fallback's gates (see the clean rules).
- **No IE-in-class.**

### Grep sweeps

The grep sweeps covered every non-MO part and PLAN_SPINE.md. They searched for:
- "all green", "kills and IE", "different exits", "pre-named fallback";
- "fresh α" and "fresh alpha";
- "2.94";
- `/[i(i+1)]`;
- "tenant-conditional";
- "Month 14" and t0;
- the G04 type names;
- FA, INT-FA-001 and IndependentVerifier in P7, P5A and P01;
- IE near drop, remove or retire.

The hits are as reported above. The "tenant-conditional" hits are consistent with G08:
- P01:161 (IR-11) and P7:65–69 keep tenant-conditional gates off the milestone lists;
- KILL-CONS-1 is an IE record.
