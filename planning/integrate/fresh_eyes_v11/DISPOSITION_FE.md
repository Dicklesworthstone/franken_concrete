# Fresh-eyes round on plan v1.1: dispositions, 2026-11-29

**Scope.** Five fresh reviewers each read a slice of v1.1 against the IR rows, the spine and the GPR review:
- FE1 covered the lead files;
- FE2 covered P2 and P3A;
- FE3 covered P3B and P3C;
- FE4 covered P4;
- FE5 covered P5A and P5B.

**Result.** They returned 107 findings: 25, 20, 16, 28 and 18 respectively. None was critical and 16 were high. Every
finding was verified against the text before any edit, and no finding was rejected. Three were fixed only in part:
- FE2-13: P2's side was fixed by its fixer and the §41 side by the lead.
- FE3-12: the gate keeps $30,938, the seeded script's value.
- FE5-12: the lead closed it at the pin, as shown below.

**Records.**
- `FE1.md`…`FE5.md`: the findings.
- `LEAD_RULINGS.md`: the 26 cross-part rulings, which the plan records as **IR-27 F01–F26**.
- `FIX_P2_P3A.md`, `FIX_P3B_P3C.md`, `FIX_P4.md` and `FIX_P5A_P5B.md`: per-finding rows from the four part fixers
  (81 fixed, 3 partial).
- `VERIFY_FE.md`: an independent verification pass over the assembled plan.
- This file: the lead's own rows and the outcome.

## Lead rows (FE1, the lead files, and cross-part requests)

| Finding | Verdict | Change |
|---|---|---|
| FE1-01 / FE4-01 | FIXED | IR-07: fixed-n by default; another design only via GATE-GYM-DESIGN-01 (F01) |
| FE1-02 / FE5-09 / FE5-10 | FIXED | P7 WP-08 and BD-018 use the pinned Oracle binary. New WP-34 and BD-084 hold the M2 worker. Spine postures and the oracle row gain FrankenSim Oracle (F08) |
| FE1-03 / FE3-03 / FE1-25 | FIXED | Spine §S8 `fconc-gym::company`; WP-21 is M1–M3 with module homes; WP-32 is split M1–M3 / M4; the M4 row says the company crate absorbs the module (F03) |
| FE1-04 | FIXED | App G: the specified-age lane is RL-TEN-STR, the tenant lane (Shadow from M2) |
| FE1-05 | FIXED | BD-029 depends on BD-064; BD-030 on BD-027 and BD-064; BD-051 on BD-069 |
| FE1-06 / FE4-11 | FIXED | §41 stages GATE-SEAL-01: the M0 leg in BD-014, the full battery at M1 in BD-064 (F06) |
| FE1-07 / FE3-15 | FIXED | §41 adds the staged parts LEDGER-01 and CONS-01 at M1 (BD-085), QC-LB-01 toy at M0, and MAT-BAL-01, MATDB-01 and TWIN-CLOSE-01 at M2. TWIN-LANE-01 is an M3 exit (F23) |
| FE1-08 / FE2-14 | FIXED | KILL-CONS-1 and KILL-RMX-LEAK are tenant-conditional; FX-KILL-CONS-01 is tested at M0 (F24) |
| FE1-09 / FE4-07 | FIXED | "185 vs 88" is withdrawn from IR-07, App D.2, P2 and P4. C081's figures are used, and `nums.py` reproduces them (F02). An erratum is appended to `gpr/DISPOSITION_P2.md` |
| FE1-10 | FIXED | `P4/checks.py` is ported to the stdlib, byte-identical to the SciPy run (75 lines). Five argv scripts get defaults. Three scripts lose their absolute paths. All 17 scripts run under `python3 -I -S`. `gpr/scripts/RUN_INDEX.md` pins the digests of the ten-script reproduction set. P6 §36.5 is reworded |
| FE1-11 | FIXED | App B row 1: posting withdrawn as a variance device; GATE-POST-UNBIASED-01 maps to GATE-POST-02 |
| FE1-12 | FIXED | App H `outcome_families.toml`: conditional laws, estimators, sealer-only valuations |
| FE1-13 / FE3-11 | FIXED | Spine §S10: "f′cr floor" removed from 101–119; 130–132 attributed to P3B §20 inside 120–159 |
| FE1-14 | FIXED | Beads now close every §41 gate (a script check finds none missing). New BD-084…BD-087 |
| FE1-15 | FIXED | App B milestone cells for rows 4, 5, 14 and 15 |
| FE1-16 | FIXED | App G PX-ACC range; spine §S3 numbering convention |
| FE1-17, FE1-18 | FIXED | App G foil (rival slate; dominance-fixture loss) and run-out (`TerminalClass`, adaptive) |
| FE1-19 | FIXED | App H adds ten registry files and fixes the foils row |
| FE1-20 | FIXED | KILL-GYM-SEAL at M0; KILL-FA-LOOP's V34 leg at M3 |
| FE1-21 | FIXED | BET-5 milestones |
| FE1-22 | FIXED | The P6 §36.4 example copies §10.7's fields; the class is read from the evidence |
| FE1-23 | FIXED | PM-CON-05: GATE-FENCE-01 at Month 6 |
| FE1-24 | FIXED | Spine: block 260–269 has no rows, because the rider codes were removed before v1.0 (IR-13). 252 and 810 are added as withdrawn |
| FE3-07 (claims-appendix note) | NOT APPLICABLE | The plan has no claims appendix row for C063. P3C now prints both C063's own figure and the $80/t computation |
| FE4-12 / FE4-17 | FIXED | §41: `ratify` and KILL-AUTH-RATIFY-CONC move to M3; GATE-PARITY-01's MCP leg is M2, its workbench leg M3 (F07, F21) |
| FE5-11 (lead lines) | FIXED | Licence-tier wording in the spine, P01, P6, P7, App H and the §33 heading; the F.1 tiers are marked as a summary column (F14) |
| FE5-12 | FIXED | The lead re-read FA at the pin `1a8b673b9` with `git show`, read-only. Exit 4 is at `exit_codes.toml:31-34`. `refusal_catalog.toml` has 157 rows with the stated class counts; FA-REF-032, 033, 052, 062 and 153 are at the cited lines with the cited exits. The "working tree only" labels were replaced with FACT at the pin |
| P2 request (spelling) | FIXED | P4's example now writes `{"kind":"NotAssessed"}`, as P2's tagging rule requires (F26) |
| P3B/P3C request (`OtLevel`) | FIXED | IR-10 cites §28.5 (definition) and §28.7 (boundary) |
| P5B request (P3A:1106) | FIXED | H-NS-SCALE-B is attributed to P5A §31.8 |
| Withdrawn 252 (spine, assembler) | FIXED | The spine §S10 row and its `assemble.py` copy read "253–258 kept; 252 withdrawn into 275" |

## Ruling id collision, found and fixed by the lead

The rulings were drafted as L-01…L-26, which collides with IR-26's settlements L1–L10 ("lead ruling L3" already
meant the capacity refusals). The lead recorded them in the plan as IR-27 F01–F26 and rewrote the 38 in-text
citations by script.

## Verification pass (`VERIFY_FE.md`) and the lead's follow-up

An independent verifier found 23 of 26 rulings and 15 of 16 high findings closed everywhere. The lead confirmed all
of its other findings in the text and fixed them:

| Item | Fix |
|---|---|
| R1 (F10) | P5B §34: a `Tenant(t)` capacity leak refuses P2's 211, not 255 |
| R2 (F17, FE2-01) | P5B GATE-DATA-RHO-01 step 5: "at Month 3", planning quantities only. The re-estimation dates belong to the Day-1 registration |
| R3 (F22) | P5B §34: GATE-GYM-VOI-01 scores paired decision-value gain; regret is a diagnostic |
| C1 | BET-2: the objective is never changed to make a control pass; the fixture, model or solver is re-versioned |
| C2 | P2: `weakest_class` is a fieldless `EvidenceClassKind`, so the bare name obeys F26's tagging rule |
| C3 | GATE-TWIN-LANE-01 is an M3 exit only (owner, register, §41, F23). The M4 "if it did not pass" row is removed |
| C4 | P4 `permission` verbs: outside Sim, issuance is a ratification (M3); in Sim the scripted authority issues (M2) |
| C5 | P3A `ScmInvestment` holds a `ValuationId` digest id, because `fconc-world` cannot depend on `fconc-gym` |
| C6 | F22: GATE-WORKBENCH-01 passes per task; VOI and OBS pass per dollar and per day |
| C7 | P5B's `LaneStatus` field list includes `delta_min` |
| §5.4 cell | CAP-COMPANY maturity: ToyFixture M1–M2 · IndependentVerifier M3 · AdmittedProduction M4 (FC-4) |

**Re-check** (appended to `VERIFY_FE.md`). The verifier closed nine of the ten items and found no new contradiction.
C3 was half open: an underpowered GATE-TWIN-LANE-01 result at Month 18 is `InsufficientEvidence`, which kills
nothing (IR-21), but §41 let a milestone exit only on a pass or a recorded kill, so M3 could not exit. The lead
found that the gap was general: GATE-CON-BL-01 (M1), GATE-PLACE-02, GATE-OBS-01 and the forecast lanes end the same
way. **IR-27 F27** settles it:
- A milestone exits when every listed gate has a terminal record: a pass; a fired kill with its disposition; or, for
  a gate whose owning text names that outcome, an `InsufficientEvidence` verdict. Under that verdict the claim
  stays refused and the named fallback ships.
- Integrity, conservation, known-answer, seal and exploit gates have no such outcome.
- The rule is stated in IR-21, P6 §36.2 rule 8, the §41 preamble and exit discipline, and all five exit beads.
  P5B names the scenario-only twin as TWIN-LANE-01's fallback.

The verifier's C2 nit is also fixed: ADR-GUARD-06 (P2) and P4's envelope note now say `EvidenceClassKind`.

## Checks after the round

**Assembled plan:**
- 16,403 lines;
- 0 undefined refusal codes;
- 0 prose lines over 118 columns;
- the 7 dangling § refs it had before;
- 49 undefined ids. Each was read in context: every one attributes an id from a source pass (for example
  "adopts R4's GATE-CONC-PX-01" or "absorbs B5's GATE-VALUE-01"), and none names a live plan id. An earlier draft
  of this file said 48, which was a miscount.

**Milestone checker:**
- 217 registered gates and 215 in §41;
- the 2 outside §41 are outside by design (GATE-ID-ER-01 is tenant-conditional; GATE-PROMOTE-CONFIG applies only to a
  real pilot);
- 2 known heuristic mismatches;
- 0 unregistered ids, after a regex fix that stops `FX-NONINT-01` from matching as `INT-01`.

**Beads:** every §41 gate is closed by a bead, no dependency dangles, and there are no cycles. A strict check, which
matches whole ids only, first found ten gates written as abbreviations (`GATE-SOLVE-02/03`, `GATE-REG-01…03`,
`GATE-RMX-LOAD/HOS/PERISH/RET-01`, `GATE-SCM-01/02`) and one gate with no closing bead, GATE-FC-FSIM-RECONV. The
abbreviations in P7, P6 and App B now list full ids, and BD-084 closes RECONV conditionally. The only gate left
without a bead is GATE-PROMOTE-CONFIG, which is outside §41 by design.

**Plan hash:** sha256 prefix `6d9cf0ee91aeaeed`, 16,416 lines.

**Capsule:** all 17 scripts exit 0 under `python3 -I -S`, and their outputs are deterministic.
