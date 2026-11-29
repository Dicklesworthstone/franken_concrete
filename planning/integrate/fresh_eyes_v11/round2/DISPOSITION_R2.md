# Round 2 of the fresh-eyes review: disposition

**Scope.** Plan v1.1-draft, 2026-11-29. This round follows round 1 (IR-27; `../DISPOSITION_FE.md`).

## Method

Round 1 gave each reviewer a slice of the plan. Round 2 gave each of five fresh reviewers one cross-cutting lens over
the whole plan instead (`BRIEF.md`):
- **R2-A:** build order, milestones and beads;
- **R2-B:** types, homes and the wire;
- **R2-C:** numbers and statistics;
- **R2-D:** a newcomer's reading;
- **R2-E:** an integrity red team.

Every finding was verified against the text before any edit. The work then ran in six steps:
1. **Rulings.** The lead settled the cross-part findings as G01–G12 (`LEAD_RULINGS_R2.md`). The plan records them as
   IR-28 (P01 §0.6; §0.2 step 8).
2. **Part fixes.** Four part fixers applied the rulings in their own parts (`FIX_BRIEF_R2.md`; `FIX_R2_<parts>.md`).
3. **Lead decisions.** The lead answered the fixers' questions as D1–D7 ("Round 2b" in `LEAD_RULINGS_R2.md`).
4. **Cross-part requests.** Each fixer applied the requests the other fixers addressed to its parts ("Round 2b" in each
   FIX file).
5. **Lead edits.** The lead edited P01, P6, P7, App D, App G, App H and the spine.
6. **Verification.** Two independent verifiers checked all 79 findings and swept the whole plan for regressions
   against the new rules (`VERIFY_BRIEF_R2.md`; `VERIFY_R2_1.md`, `VERIFY_R2_2.md`). Their residuals were fixed in
   round 2c, recorded in each FIX file's "Round 2c" section and in the lead's section below.

## Counts

| Report | Findings | High | Medium | Low |
|---|---|---|---|---|
| R2-A (build order) | 20 | 8 | 7 | 5 |
| R2-B (types and wire) | 21 | 5 | 8 | 8 |
| R2-C (numbers) | 9 | 1 | 4 | 4 |
| R2-D (newcomer) | 13 | 2 | 4 | 7 |
| R2-E (red team) | 16 | 7 | 6 | 3 |
| **Total** | **79** | **23** | **29** | **27** |

- No finding was critical.
- **The fixers' verdicts.** Most findings were FIXED. The rest were PARTIAL, each with the reason the rest stays,
  and no finding was rejected. Two of the round's numbers were wrong as first ruled, and both were corrected:
  - **D7:** the "α_i + 2.94 SD" band missed its own P ≥ 0.99 target. It is replaced by the exact-binomial K = 111
    and 297.
  - **D4:** the FENCE IE rate is 0.45, not 0.33.
- **Verification.** 73 findings RESOLVED and 6 PARTIAL: R2A-01, R2A-15, R2A-18, R2B-09, R2B-21 and R2D-03. None was
  OPEN.
  - The regression sweep and the new-defect search found 0 high, 8 medium and about 30 low items in total.
  - Every number the verifiers recomputed reproduced. These include the SOLVE bands, the FENCE design, the D7 band,
    the twin power and the C081 stop ratios.

## What changed, in brief

- **One milestone-exit rule (G01).** A gate's terminal record is one of four:
  - a pass;
  - a fired kill under the default residual exit: disposition recorded, quarantine in force, fallback's gates green;
  - an `InsufficientEvidence` verdict that meets G02;
  - `NotRun{reason}` for a data-conditional gate.

  `InsufficientEvidence` is never a fired kill's class. An IE verdict never removes modelling content (D3).
- **IE needs a registered design (G02).** The gate must be marked `ie_allowed` in `registries/gates.toml`
  (FMT-GATE-1, App H.1), and the run must meet a design registered before it (FMT-POWER-1).
  - Each claim has one α ledger, keyed by `TaskEquivKey` or `ClaimKey`. Reruns spend α_i = 2α₁/[i(i+1)] (D1); the
    forecast lanes are included and never get fresh α (D2).
  - Round 2c added two records that carry the IE label without being a gate's verdict (P6 §36.2 rule 8):
    - **report gates:** GATE-CAL-01, GATE-ID-CAL-01, GATE-OBS-02, GATE-DATA-RHO-01 and GATE-POST-01's calibration
      leg;
    - **kill-only IE records** (`ie_only` in `kills.toml`).
- **The seal (G03).** Realized VOI leaves the sealer only as per-family aggregates. They need ≥ k exposures, are
  never released for restored or forked runs, and are guarded by a cumulative differencing ledger.
- **Type homes (G04, D6, round 2c).** These modules are new or extended:
  - `fconc-core::receipt`, `conduct` and `seam`;
  - `units`, which gains `Co2Origin`, `BalanceKind` and `ReactionExtent`;
  - `time`, which gains `AnchoredTime`, `BiTime`, `CivilDate` and `CivilMonth`;
  - `det`, which gains `ToolchainPin`;
  - `status`, which gains `IndeterminateReason`;
  - `fconc-wire::fa_intent`, which gains the FA outcome types (`FaOutcome`, `FaCode`, `IdemKey` and the rest).

  Each of these types has exactly one definition, checked by a scan. `fconc-materials` now depends on `fconc-wire`.
- **The envelope (G05).** P4 §29.5's `pub struct Envelope` is normative, with `LaneFields` and `GymBlock` defined.
  Newtype variants write their payload under `value`.
- **Staging.**
  - FA's certificate and runtime legs moved to M3, and a new bead BD-089 builds the scripted FA double (G06).
  - The twin clock counts from t0, and GATE-TWIN-LANE-01 is an intersection–union test over both lanes in its own
    family (G07).
  - `NotRun` gained its reasons (G08).
- **Gates and kills (G09, G10).** The gate-specific repairs are listed in G09. KILL-CEGIS-1 and KILL-WORKBENCH-1 are
  new, and GATE-GEN-01 is integrity-class.
- **Calendar (G11).** M0 effort is agent-hours on the M0 beads, against an ex-ante estimate recorded in Week 1.
  Milestone dates are targets that slip together, while the data-clock anchors stay fixed.
- **Lead fixes (G12).**
  - **Beads.** BD-002a is the Week-1 pre-ledger tape, and BD-088 is the TUI and workbench. BD-066 now runs before
    the control audit and the B6 receipt. Missing dependencies were added, and every exit bead states the one rule.
  - **The flagship.** It runs on the joined FC-1 + FC-2 world (P4 §27.6; FX-WORLD-JOIN-01), and each leg has its
    own fixture.
  - **Glossary and registries.** App G gained the CC, K, NL, INT and H-000 rows and ten terms. App H gained the
    gate, kill, OPEN, formula and schema registries, plus the `ie_allowed` list.
  - **Small corrections.** §5.2's plant counts and BET-3's n_eff wording are corrected. BET-5 gains
    GATE-TWIN-LANE-01.

## Round 2c: lead fixes to the verifiers' residuals

| Item | Change |
|---|---|
| R2A-01 / KILL-FLAGSHIP-1 | Default residual exit, Reentry, and an IE leg makes the composite an IE verdict (P01 §5.5 and its register row) |
| R2A-15 | Ex-ante agent-hour estimate per M0 bead, recorded in Week 1 (BD-001; RISK-17) |
| R2A-18 | WP-03, WP-04, WP-12 and WP-28 spans, and package 4 in §5.6 |
| R2D-03 | The Heat and congestion leg is owned by GATE-PLACE-01 (FX-PLACE-JOINT-01) |
| V1-04 | The split package-1 table row is rejoined |
| V1-10 | BD-089, the scripted FA double and Sim outbox. BD-044, BD-077 and BD-047 depend on it |
| BD-002a | It depends on BD-001's witness choice; under the default it records "Unwitnessed and uncounted" |
| V2-03 | KILL-FCST-1 at M3 fires only on a model failure or an integrity breach; a powered null exists only at Month 24 |
| V2-07, V1 G02 | P6 rule 8 now covers report gates and kill-only IE records; GATE-KILL-COHERENCE-01 also sets each `ie_only` record |
| V2-08, V2-09 | App G: the K-n row points to §27.5, and the G.3 table is rejoined |
| V2-10 | §36.4's kill-row FailureClass field no longer lists IE |
| V2-11 | BD-054 closes GATE-POST-01 (toy) |
| V2-13, V2-14 | P01's adjudication row and the spine use the D1 form; the spine states G02's condition |
| V2-16 | Spine §S8 gains `fconc-ledger::genealogy` and `fconc-ingest::quarantine` |
| App H | GATE-KILN-SB-01's efficacy leg is added to `ie_allowed` |
| `fa_ref` | It stays the FA posting reference, `None` on a refusal. The law code lives only in `books` (P5A §35.6) |

## Checks after round 2c

- **Assembly.** 17,748 lines, sha256 b859efc06d9590d1….
- **xref.** 0 undefined FCONC-REF codes, 0 prose lines over 118 columns, and 7 dangling § refs (external, the same
  set as before). The 49 undefined ids are the same set of source-pass attributions as before.
- **ms_check.** 215 of 217 gates are in §41; GATE-ID-ER-01 and GATE-PROMOTE-CONFIG are left out by design. Two
  mismatches remain, GATE-FENCE-01 and GATE-OT-01; both are the known heuristic artifacts.
- **post_checks.**
  - 94 beads. Every §41 gate has a closing bead except GATE-PROMOTE-CONFIG, which is not an exit.
  - No dangling dependencies and no cycle.
  - All 17 capsule scripts exit 0, and the 10 pinned digests match.
- **Scans.**
  - **Phrasings.** No "all green", "different exits", "2.94", "about Month 14" or rerun schedule in the old form.
    "fresh α" occurs only in negations.
  - **Types.** Each moved type has one definition, and no undefined `Date`, std `Duration` or `VirtualSpan`
    remains.

## Open

- **The convergence rule.** The method wants two consecutive rounds with no high findings. Round 2's reviewers found
  23 highs; its verifiers found none. A third reviewer round, again with fresh agents, would test whether the round-2
  edits themselves hold up.
- **What the verifiers marked low or informational and left.**
  - The plan lists `RivalPolicy` and `PlanArtifact` (P5A:316) without structs.
  - The MSHA 84 vs 96 + 2 + 1 populations are pre-existing and noted only.
