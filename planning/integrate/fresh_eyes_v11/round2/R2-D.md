# Fresh-eyes round 2, Lens D (newcomer coherence)

**Scope.** I read P01 (`plan_parts/P01_lead.md`, §0–§6A) from start to end, then App G, App B and App H in full,
all of P6 (§36, plus the §38–§40 prose) and P7 §41–§43, which hold the Week-1 plan and the beads. From there I
followed § references into P2 (§8.7, §10.5, §10.7, §12.6), P3A (§14, §17), P3B (§19.4, §19.14, §20.3, §20.7,
§20.12, §20.14), P3C (§22, §25, §26), P4 (§27.9, §27.15, §27.19–§27.22, §28.4, §28.13–§28.15, §29.9), P5A (§30,
§31, §35) and P5B (§33.3, §33.7, §33.9, §34.3, §34.9). I also read the spine's §S6 item 16 and §S13, and the
round-1 records `DISPOSITION_FE.md` and `VERIFY_FE.md`, so that I would not re-report anything already fixed. I
checked 38 P01 summary claims against their owning text; the record is at the end. Commands run, all read-only:
- `sha256` of the assembled plan: prefix `6d9cf0ee91aeaeed`, 16,416 lines, which matches the brief;
- `python3 -I planning/tools/integrate/xref.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CONCRETE.md`: 0 undefined refusal
  codes, the 7 known dangling § refs, 0 prose lines over 118 columns;
- `python3 -I …/fe_lead/post_checks.py`: 91 beads, no cycle, no dangling dependency, and all 17 capsule scripts
  exit 0;
- `rg` and ranged reads of the parts.

Every quote below was re-read in the current part file.

---

### R2D-01 · high · CONFIRMED · KILL-FCST-1 fires as `InsufficientEvidence`, which IR-21 and §36.2 rule 8 forbid
- **Where:**
  - plan_parts/P2.md:1196–1199 (plan:1899), KILL-FCST-1;
  - P5B.md:537 (plan:11931), its disposition row;
  - P6_lead.md:75 (plan:13367), the §36.4 example;
  - P01_lead.md:256 (plan:390), §1.4;
  - P7_lead.md:146 (plan:14067), kills tested at M3;
  - APP_G_lead.md:90 (plan:14947), the FailureClass entry.
  - The rows it contradicts: P01_lead.md:162 (IR-21, plan:270), P6_lead.md:32–33 (plan:13322) and
    P2.md:1097–1098 (plan:1800).
- **Quote:** P2:1196–1199: "Trigger: no primary lane is `SkillCandidate` after the Month-18 predeclared
  re-estimation, or GATE-FCST-03 fails. The class is read from the evidence, never assumed: - `InsufficientEvidence`:
  the interval for skill includes both 0 and δ_min (underpowered or inconclusive)." P6:75: "the planning default is
  InsufficientEvidence".
- **Problem:** The binding rows say an underpowered superiority result kills nothing:
  - IR-21: "An underpowered superiority test ends `InsufficientEvidence` and kills nothing".
  - §36.2 rule 8: "A superiority or non-inferiority gate whose interval still includes the required benefit ends
    `InsufficientEvidence` and fires no kill."
  - P2 §10.5 itself: "A planning shortfall is not a kill (KILL-FCST-1; GPR EM-28)."
  - P2's own fixture FX-KILL-FCST-01 (P2:1209): "ends `InsufficientEvidence` and the lane is not killed".

  Yet KILL-FCST-1 has two triggers, a planning label (no `SkillCandidate` at Month 18) and the superiority gate
  GATE-FCST-03. It lists `InsufficientEvidence`, defined as exactly the underpowered interval, as the class it fires
  with. §36.4 uses it as the worked example of a kill whose default class is `InsufficientEvidence`, and App G says
  a FailureClass "sets the kill's disposition".

  This is the plan's expected path, not an edge case. P2 §10.5 gives the primary lanes' planning lower bounds as 73,
  104 and 42, all below n_req = 117. So P01 §1.4 and §41.4 ("Kills tested at M3: … KILL-FCST-1, after the Month-18
  re-estimation") predict a firing at M3 that IR-21 says cannot happen.

  The implementer of the normative registry (BD-060, GATE-KILL-COHERENCE-01) cannot tell whether `KillFired{class:
  InsufficientEvidence}` is a legal record. If it is, KILL-FCST-1's reentry clause ("a new registration … on fresh
  prospective data with fresh α") also cuts the Day-1 lanes off from their Month-24 analysis, which is BET-3's
  falsifier. If it is not, M3 records an IE verdict and GATE-FCST-03 still runs at M4. KILL-IW11-LANES (P5B:539),
  KILL-FENCE-1 (P3C:2134), KILL-FA-LOOP (P3C:2343) and KILL-QUAL-1 (P3B:2296) also list `InsufficientEvidence` as
  a kill class. For each one, the reader then has to work out whether rule 8's "superiority or non-inferiority"
  scope covers it.
- **Fix:**
  - P2 §10.7 (owner, IR-04): KILL-FCST-1 fires only on `NoMaterialBenefitAtPrecision`, `ModelInvalid`,
    `ImplementationDefect` or `ProhibitedAction`. A Month-18 `DescriptiveOnly{InsufficientEvidence}` label, or an
    underpowered GATE-FCST-03, is an IE terminal record (F27) with the same fallback.
  - Mirror the change in P5B:537, P01 §1.4 and BET-3, and P7 §41.4–§41.5.
  - Replace the §36.4 example's default class.
  - App G's FailureClass entry: "sets the kill's disposition, or the IE record's fallback".
  - State in IR-21 whether a non-superiority kill (KILL-FENCE-1, KILL-QUAL-1) may carry the IE class.

### R2D-02 · high · CONFIRMED · No bead and no decision lets the Week-1 tape start in Week 1
- **Where:**
  - P7_lead.md:44–47 (plan:13961–13966), §41.1 Week 1;
  - P7_lead.md:208, 209, 214, 215 (plan:14130, 14131, 14136, 14137), beads BD-002, BD-003, BD-008, BD-009;
  - P5B.md:135–138 (plan:11529–11530), ADR-DATA-06;
  - P2.md:1215 and 2018 (plan:1918, 13803), OPEN-FCST-1;
  - P01_lead.md:241 and 412–414 (plan:370, 571–573).
- **Quote:** §41.1: "The Day-1 forecast tape is registered with external witnesses." BD-009: "| BD-009 | Forecast
  registry with external witnesses; Day-1 tape | BD-002, BD-008 | GATE-ANCHOR-01, GATE-FCST-01 |". OPEN-FCST-1:
  "Witness provider (TSA or public log); P2, M0; default Unwitnessed and uncounted".
- **Problem:** Week 1 is the only irreversible clock in the plan ("first prints cannot be rebuilt", C080). The plan
  states the mechanism plainly, in ADR-DATA-06: "Because `fconc-ledger` closes at M0 (Month 3), prospective
  registration starts in Week 1 via a deterministic JSONL pre-ledger (`FMT-PRELEDGER-1` …)". But the bead seed, the
  OPEN register and the rights ordering each block it:
  1. **No bead does the pre-ledger tape.** The only tape bead, BD-009, waits on BD-008 (ledger, CAS, conservation
     ledger), which waits on BD-005 and then BD-004. A team that follows `br ready` cannot start the tape until
     the ledger exists, so it loses exactly the prospective months that ADR-DATA-06 was written to save.
  2. **The witness is not chosen until M0.** OPEN-FCST-1 is due at M0 with the default "Unwitnessed and uncounted",
     so a Week-1 registration made before the provider is chosen counts for nothing (GATE-ANCHOR-01). §41.1 asks
     only OPEN-FENCE-01, the loss ordering and the wedge in Week 1.
  3. **Rights come after capture.** §41.1 and P01 §5.2 put Week-1 capture "behind its per-operation
     `SourceRights`", but BD-003 (SourceRights, GATE-DATA-01) depends on BD-002 (the archive). Caching is itself a
     rights-governed operation (FX-DATA-RIGHTS-04: "EC3 is not cached"). Separately, BD-002 has no dependencies,
     yet its gate GATE-DATA-02 needs refusal 272 at exit 8, and refusals are generated by BD-004.

  A newcomer can tell what Week 1 is for. The bead graph that is meant to drive the work cannot produce it.
- **Fix (P7 §43, and P2 §10.7 for the OPEN item):**
  - Add a bead, for example BD-002a "Pre-ledger Day-1 tape: scripted forecasters, FMT-PRELEDGER-1 writer,
    witness", with no dependencies, closing GATE-FCST-01's Week-1 leg.
  - Leave BD-009 with the M0 import into `fconc-ledger`.
  - Make OPEN-FCST-1 due in Week 1 and add it to BD-001's questions.
  - Either make BD-003 precede BD-002, or state that Week-1 capture covers only T1/T2-OPEN sources until BD-003
    closes.
  - Add BD-004 to BD-002's dependencies.

### R2D-03 · medium · CONFIRMED · GATE-FLAGSHIP-01's M2 legs have no fixtures, and its bead skips their owners
- **Where:**
  - P01_lead.md:462–473 (plan:625–636), §5.5;
  - P7_lead.md:261 (plan:14183), BD-073;
  - the beads that own the legs: BD-038, BD-074, BD-075 and BD-078 (plan:14176, 14184, 14185, 14188);
  - P4.md, the §28.4 table (plan:9631).
- **Quote:** "Each stress has an owning fixture, and the episode passes only when all of them hold together." "At
  M2 every leg passes in Sim against its own fixture." Shipment row: "| §16, §22.4, IR-14 |". Low-result row:
  "| IR-18, IR-14 |". Explanation row: "| CAP-WORKBENCH, CAP-OBSERVE |". BD-073: "| BD-036, BD-067 | GATE-PLACE-01,
  … GATE-FLAGSHIP-01 (legs) |".
- **Problem:** Only the Retirement leg names a gate (GATE-SCM-03). Shipment, Low result and Explanation name
  sections or IR rows, not fixtures, so an implementer cannot tell what "passes against its own fixture" means for
  them at M2.
  - The Explanation leg's "first divergence" is CAP-GENEALOGY's function in §28.4 ("debugger (CAP-GENEALOGY) …
    first divergence, L1"; ADR-GEN-01 "divergence"). The leg's owner column does not name it.
  - The bead that closes the legs, BD-073, depends only on BD-036 and BD-067. It does not wait for the beads that
    own the legs: GATE-SCM-03 (BD-074, the Retirement leg), GATE-CEGIS-01 continuous (BD-075, Confirmation),
    GATE-TERM-01 (BD-038) and GATE-MKT-04 reservations (BD-078, both Shipment). So BD-073 can close the legs gate
    before the legs exist.
- **Fix:**
  - P01 §5.5: name one fixture or gate per leg. Shipment: GATE-TERM-01 and GATE-MKT-04 (FX-MKT-RESV-01/02). Low
    result: GATE-QC-EXPO-01 (FX-EXPO-CHAIN-01). Explanation: GATE-GEN-01's divergence trace with GATE-OBS-01.
    Confirmation: GATE-CEGIS-01 continuous.
  - P7: add BD-038, BD-074, BD-075 and BD-078 to BD-073's dependencies, or move "GATE-FLAGSHIP-01 (legs)" to a
    bead after them.

### R2D-04 · medium · CONFIRMED · §5.4 promises each capability a kill, but CAP-CEGIS, CAP-GENEALOGY and CAP-WORKBENCH have none
- **Where:**
  - P01_lead.md:435–438 and 448–451 (plan:598–601, 611–614);
  - the failure text in the owning sections: P4.md:1138–1139 (plan:9400), P4.md:1984–1985 (plan:10247) and
    P2.md:1757 (plan:2462).
- **Quote:** "Each one has: - a `ReleaseContract` (§28, IR-24); - maturity steps on the IR-21 ladder; - a kill that
  quarantines only the capability's own claims."
- **Problem:** The CAP-CEGIS row lists only "GATE-CEGIS-01 (M1; M2)". CAP-GENEALOGY lists two gates and no kill,
  and CAP-WORKBENCH lists four gates and no kill. No `KILL-CEGIS*`, `KILL-GEN*` or `KILL-WORKBENCH*` exists in any
  register (rg over every part).
  - The owning failure text names only fallbacks: GATE-CEGIS-01 "Failure leaves every claim at `TestedMembers`",
    and GATE-WORKBENCH-01 "stays a read-only aid". GATE-GEN-01 has no failure path at all.
  - So the claims a failed GATE-GEN-01 (M1) quarantines are undefined, and IR-21's five-field disposition ("Every
    kill states its class, quarantine scope …") has no row to live in. Under IR-27 F27, a failing GATE-GEN-01 has
    no terminal record except a pass, which may be intended for an integrity-like gate but is not stated.
  - CAP-COMPANY also lists no kill, although KILL-CAP-2 (GATE-CAP-08) exists in P3C §26.9.
- **Fix:**
  - In the owning parts, add typed kills or name each gate as integrity-class, so that it passes or blocks: P4
    §27.22 for CAP-CEGIS, P2 §12.6 for GATE-GEN-01 and P4 §29.9 for CAP-WORKBENCH.
  - P01 §5.4: list KILL-CAP-1/2 in the CAP-COMPANY row, or reword the promise to "a kill or a named
    integrity-gate status".

### R2D-05 · medium · CONFIRMED · BET-5's falsifiers omit the gate that admits twin seeding
- **Where:**
  - P01_lead.md:268 (plan:405);
  - P5B.md:1193–1198 (plan:12587), GATE-TWIN-LANE-01;
  - P5B.md:1000 (plan:12394), refusal 806;
  - P7_lead.md:139 (plan:14060).
- **Quote:** "| BET-5 | A labelled national-twin posterior is calibrated well enough to seed sealed worlds |
  GATE-TWIN-IDENT-01 (M1), GATE-TWIN-CAP-01 (M2 held-out), GATE-TWIN-FLOW-01 (M2) | KILL-TWIN-CAP. …".
- **Problem:** The owning section makes a different gate the seeding criterion. P5B: "A twin posterior may seed FC-5
  confirmation worlds ONLY after beating seasonal naive … over 12 first-publication months … it is an M3 exit". A
  posterior without that admission refuses 806, and §41.4 says the gate is "required before FC-5 gym seeding".
  - BET-5 claims exactly "well enough to seed sealed worlds", but its "decides at" column stops at M2 and never
    names GATE-TWIN-LANE-01.
  - So BET-5 could be recorded as surviving at M2 while seeding is still refused. The gate's likely
    `InsufficientEvidence` outcome at Month 18 (12 months exist only from about Month 14) would also leave BET-5
    undecided, with nothing in §2 saying so.
- **Fix (P01 §2):** add "GATE-TWIN-LANE-01 (M3; an `InsufficientEvidence` verdict keeps the twin scenario-only,
  806)" to BET-5's falsifier column, or narrow BET-5's claim to what the M1–M2 gates test.

### R2D-06 · medium · CONFIRMED · App H lists no gate, formula, schema or unit registry, yet §41 and IR-22 are built on them
- **Where:**
  - APP_H_lead.md:3 and the H.1 table (plan:14968 ff.);
  - P6_lead.md:48 (plan:13337);
  - P7_lead.md:17 (plan:13930);
  - P3A.md:445, P5A.md:957 and P2.md:1658 ("the formula registry").
- **Quote:** §36.2 rule 10: "One normative registry per schema, formula, unit, gate, refusal and capability is
  authoritative. It records: ids and owning modules; type schemas and prerequisites; milestone introduction;
  admission predicates and evidence requirements; fallbacks, reentry conditions and public-claim effects." §41:
  "These lists are generated from the gate registry and checked by **GATE-MS-DAG-01**".
- **Problem:** App H calls itself "Registry schemas" and lists 31 files. None holds gates, kills, OPEN items,
  formulas or type schemas: `refusals.toml`, `release_contracts.toml` and `atlas.toml` cover refusals,
  capabilities and crates only.
  - A newcomer building WP-01 and BD-060 (normative registry, milestone DAG, kill coherence) is never told the gate
    registry's file, its fields (milestone, staged legs, data clock, prerequisites, fallback) or the formula
    registry's atomic-weight table that three parts cite.
  - IR-27 F27's test, "a gate whose owning text names that outcome", is defined by prose. With no gate-registry
    field for it, GATE-MS-DAG-01 and the exit beads cannot evaluate it mechanically, although IR-22 says the §41
    lists are generated.
- **Fix (App H.1, IR-22):** add rows for `registries/gates.toml` (FMT-GATE-1: id, milestone per leg, owning §,
  prerequisites, data clock, `outcomes` including an `insufficient_evidence_allowed` flag, kill, fallback),
  `kills.toml`, `opens.toml`, `formulas.toml` (with the atomic-weight table) and the schema/unit registry, or say
  which existing file holds each.

### R2D-07 · low · CONFIRMED · ID families and terms that P01 uses are missing from App G
- **Where:** P01_lead.md:35 (plan:122), "The ID families are fixed in Appendix G"; App G.1–G.3 (APP_G_lead.md).
- **Quote:** "The ID families are fixed in Appendix G, registries and formats in Appendix H, and refusals
  (`FCONC-REF-nnn`) in Appendix I."
- **Problem:** App G.1 has no row for several families P01 and binding rows use:
  - `CC-n`: ADR-PROG-12, the §4 anti-goals, IR-24 and App G's own "OT level" entry cite CC-2; it is defined only in
    P4 §28.5.
  - `K-n`: IR-16 cites K-3, §5.4 cites K-9 and H.1 cites K-1.
  - `NL-n`: IR-15 cites NL-1.
  - `INT-<REPO>-nnn`: BET-6 and §41.1 use INT-AS-001.
  - `H-000`: BET-1–BET-3 and §3.5 use it; it appears only in App A.1 and is not in §0.1's anchor table.

  G.2 and G.3 also omit these load-bearing terms:
  - `TaskEquivKey`: IR-07, ADR-GYM-08 and refusal 614;
  - `SkillCandidate` / `DescriptiveOnly{…}` (P2's `LaneVerdict`): §1.4, BET-3 and §41.2;
  - "terminal record" and `NotRun{no_tenant}`: IR-27 F27 and §41;
  - "cluster", the Sim unit behind every n in §41.2 (defined only at P4 §27.15, plan:9086);
  - "Tier A": §5.2.
- **Fix (App G):** add G.1 rows for CC, K, NL, INT and H-000, and G.2/G.3 entries for the terms above.

### R2D-08 · low · CONFIRMED · P5B's "fixing 0.0731 FWER" reads as the achieved FWER
- **Where:** plan_parts/P5B.md:478 (plan:11872); the owner is P2.md:980–986 (ADR-FCST-05).
- **Quote:** "the Bonferroni/closed-test `α_i` (`α_lane = 0.025/3 = 0.00833`, fixing `1 − 0.975³ = 0.0731` FWER,
  `X4 C2`)".
- **Problem:** 0.0731 is the uncorrected FWER that the split repairs. P2: "three looks at 0.025 give FWER 0.0731";
  GATE-FCST-03: "FWER ≤ 0.025 by Bonferroni". The P5B wording reads as the reverse, and round-1 reviewer FE5
  recorded it that way ("α_i | 0.00833 (family-wise error rate, FWER, 0.0731)", FE5.md:404). IR-04 makes §10.7
  govern, but a reader of §33.9 alone is misled.
- **Fix (P5B §33.9):** "which holds FWER ≤ 0.025, where three unsplit tests would give 1 − 0.975³ = 0.0731".

### R2D-09 · low · CONFIRMED · Two §5.4 maturity cells use levels that are not on the IR-21 ladder
- **Where:** P01_lead.md:446 and 451 (plan:609, 614).
- **Quote:** CAP-OBSERVE: "ToyFixture M1 · IndependentVerifier M2 (Sim) · calibration M3 (Shadow)". CAP-WORKBENCH:
  "DeclaredInterface M1 · IndependentVerifier M2 (compiler, Sim) · M3 (workbench study)".
- **Problem:** IR-21 fixes contract maturity as `DeclaredInterface`, `ToyFixture`, `IndependentVerifier` or
  `AdmittedProduction`, and `atlas.toml` records "maturity per milestone" (H.1). "calibration" is not a level, and
  CAP-WORKBENCH's M3 step names no level. An implementer filling the atlas has to guess.
- **Fix (P01 §5.4):** give each M3 step an IR-21 level, for example "IndependentVerifier M3 (Shadow calibration,
  GATE-OBS-02)" and "IndependentVerifier M3 (workbench study, GATE-WORKBENCH-01)".

### R2D-10 · low · CONFIRMED · §5.2's plant counts do not line up with the sources it names
- **Where:** P01_lead.md:413 (plan:573); the owner is P2 §8.7 (P2.md ADR-UNIT-09 table, plan:1272).
- **Quote:** "Tier A clinker plants reconciled across MSHA, FRS, NEI and GHGRP RY2023, with counts kept per source
  basis (93/91/84/97; §8)".
- **Problem:** In §8.7, 93 is MYB 2023 T5, 91 is GHGRP, 84 is MSHA SIC 324100 and 97 is NEI. FRS has no count, and
  MYB is not named. Read in order, the sentence maps MSHA to 93 and FRS to 91. §1.3 also gives MSHA "96 active cement
  mine ids", a different population that this sentence does not distinguish.
- **Fix (P01 §5.2):** "reconciled across MYB T5 (93), GHGRP (91), MSHA SIC 324100 (84) and NEI (97), joined
  through FRS".

### R2D-11 · low · CONFIRMED · P01 still counts 26 fresh-eyes rulings, but IR-27 has 27
- **Where:** P01_lead.md:5 (plan:89) and P01_lead.md:77 (plan:176).
- **Quote:** "A fresh-eyes round over v1.1 then settled 26 cross-part findings (§0.2 step 7; IR-27)." "The lead
  settled the cross-part ones (IR-27 F01–F26)".
- **Problem:** IR-27 now ends with "(F27, verification round) a milestone exits when every listed gate has a
  terminal record …". A reader of §0.1–§0.2 is pointed at F01–F26 and can miss F27, the rule that governs every exit
  bead.
- **Fix (P01 §0.1, §0.2 step 7):** "26 cross-part findings plus one verification ruling (IR-27 F01–F27)".

### R2D-12 · low · CONFIRMED · IR-18 cites FX-QC-BRANCH-01 for the 3,499-psi case, which is FX-QC-BRANCH-02
- **Where:** P01_lead.md:159 (plan:267); the owner is P3B.md:1488–1492 (plan:5583).
- **Quote:** "f′c 4,000 psi with three tests at 3,950 gives process correction, not cores; one test at 3,499 gives
  investigation (FX-QC-BRANCH-01)".
- **Problem:** P3B defines FX-QC-BRANCH-01 as the 3 × 3,950 trend case and "FX-QC-BRANCH-02 … A single test at 3,499
  is an `IndividualTestDeficiency`". GATE-QUAL-CRIT-01 cites both. The IR row suggests one fixture covers both
  branches.
- **Fix (P01 IR-18):** "(FX-QC-BRANCH-01, -02)".

### R2D-13 · low · PLAUSIBLE · §41's terminal-record list adds "or its pre-named fallback", which IR-27 F27 does not have
- **Where:** P7_lead.md:5 (plan:13917); compare P01_lead.md:168 (IR-27 F27) and P6_lead.md:30–37.
- **Quote:** "- a fired kill with its IR-21 disposition, or its pre-named fallback (§38);"
- **Problem:** F27 and §36.2 rule 8 list three terminal records: a pass, a fired kill with its disposition, or an
  IE verdict for a gate whose text names one. §41 can be read as admitting a fourth, a gate's pre-named fallback
  with no kill fired.
  - That reading matters for gates whose only failure text is a fallback, such as GATE-CEGIS-01 ("Failure leaves
    every claim at `TestedMembers`"; R2D-04).
  - I read "its" as the kill's fallback, which would make the clause redundant, but the sentence supports both
    readings.
- **Fix (P7 §41):** "a fired kill with its IR-21 disposition, including its pre-named fallback (§38);".

---

## Lens D answers

**Can a newcomer tell what to build in Week 1, and why?** Mostly, yes, from §41.1, §5.2, §5.6 and ADR-DATA-06:
- the owner questions (BD-001);
- the first-print archive (`fconc mirror sync`, BD-002);
- the Day-1 forecast tape on the JSONL pre-ledger;
- re-verification of the [U] fixtures;
- the xtask governance crate (BD-004), which starts the M0 type spine.

The "why" is stated well: first prints cannot be rebuilt (C080), and ADR-PROG-11 forbids freezes before M0 exit.
The gap is R2D-02: the bead graph and OPEN-FCST-1 do not support the Week-1 tape. The pre-ledger mechanism appears
only in P5B ADR-DATA-06 and P2 §10.5, never in P01 or P7.

**Terms used before definition or missing from the glossary:** see R2D-07. App H.6's GPR unit list is fully
defined in G.3 (all 19 checked).

**Parts that contradict an IR row:** R2D-01 (IR-21) and R2D-13 (IR-27 F27, plausible). I checked these IR rows
against their owning text and found them consistent: IR-02, -03, -04, -07, -08, -11, -12, -14, -19, -20, -23 (no
live `MassLb`), -24 (no live T0–T4), -26 L3/L8/L9, and IR-27 F03, F05, F06, F08, F09, F17, F19, F21, F22, F23
and F24.

**Capabilities or bets with no gate or bead:**
- R2D-04: three capabilities have no kill.
- R2D-03: the flagship's leg fixtures are missing and its bead's dependencies are incomplete.
- R2D-05: BET-5 does not name its deciding gate.

Every §5.4 gate milestone matches its owning register row. BET-1–BET-7, BET-GYM-1–3, BET-PLACE-1, BET-MATLAB-1 and
BET-OBS-1 each have a gate. App B's 15 milestone cells match §41, and its 15 kept, 10 merged and 5 dropped ideas
add up to 30.

### Record of P01 claims checked (38)

| # | P01 claim (line) | Owning text | Result |
|---|---|---|---|
| 1 | M0–M4 at months 3/6/12/18/24 (37) | P7 §41 headings | ✓ |
| 2 | FE round: 107 findings, 16 high (76) | DISPOSITION_FE | ✓ |
| 3 | FE round "26" rulings, F01–F26 (5, 77) | IR-27 F27 | ✗ R2D-11 |
| 4 | PX-MKT-01 +11.46%; 707 Block, 713 Hold (94) | P3C §22.3, §22.6, PX-MKT-01 | ✓ |
| 5 | ADR-PROG-02 HiGHS and fsci are oracles only (105) | P5A §30.4 posture table | ✓ |
| 6 | ADR-PROG-13 stable 1.95, `=0.7.0`, default-features off (116) | P5A ADR-SUB-01/02 | ✓ |
| 7 | IR-03 422.65–655.21 vs 400.09–620.24 psi (144) | P3B §20.3; App D.1 | ✓ |
| 8 | IR-14 $181.8182 vs $190.9091 (155) | P4 §27.9 FX-DISC-01 | ✓ |
| 9 | IR-18 FX-QC-BRANCH attribution (159) | P3B §20.7 | ✗ R2D-12 |
| 10 | IR-19 0.0299573 vs 0.0399072 (160) | P2 §10.7 GATE-SCORE-01 | ✓ |
| 11 | IR-20 0/200 → 1.487%, 598 cases; 0.9190665 / 0.6321206 (161) | P5B §34.3, App D.8–D.9 | ✓ |
| 12 | IR-21 IE kills nothing (162) | P2 KILL-FCST-1, P6 §36.4 | ✗ R2D-01 |
| 13 | §1.2 1,525 vs 693 psi; $8.10/yd³ at $170/t on 105 lb (201) | P3B §20.3 base rates | ✓ (recomputed 47.63 kg × $170/t = $8.10) |
| 14 | §1.3 45.18 h vs 32.73 h (232) | P3B §18.3, §18.4 | ✓ |
| 15 | §1.3 MSHA 96 active cement ids (247) | P2 §9 (E300) | ✓ |
| 16 | §1.3 0.715–0.974 (1.36×); 0.784–0.974 on 14 districts (250) | P5B §34.3 | ✓ |
| 17 | §1.4 125 days/arm; 772 days at ICC 0.2 (254) | P3B ADR-RMX-09; P4 §28.11 | ✓ |
| 18 | §1.4 n_req ≈ 117; RL-CON-01 lower bound 73 (256) | P2 §10.5 | ✓ |
| 19 | §1.4 KILL-FCST-1 trigger (256) | P2 §10.7 | text matches; contradicts IR-21 (R2D-01) |
| 20 | §1.4 eight hard-false flags (258) | App H.3; §11 | ✓ |
| 21 | BET-1 GATE-GYM-OA-01, GATE-CEGIS-01 at M1 (264) | P4 §27.22, §41.2 | ✓ |
| 22 | BET-2 KILL-GYM-CTRL; objective never changed (265) | P4 §27.22; IR-27 F15 | ✓ |
| 23 | BET-3 ≥ 80 resolutions; n_req 117; GATE-FCST-03 at M4 (266) | P2 §10.7; P5B §33.9 | ✓ |
| 24 | BET-4 GATE-DISTILL-01 at M2 (267) | P4 §28.8 | ✓ |
| 25 | BET-5 falsifiers (268) | P5B GATE-TWIN-LANE-01 | ✗ R2D-05 |
| 26 | BET-6 INT-AS-001 and GATE-CORE-01 at M0 (269) | P5A §30.11 | ✓ |
| 27 | BET-7 GATE-UPSTREAM-01 at M1, decided by M2 (270) | P5A §32.9; §41.3 KILL-UPSTREAM | ✓ |
| 28 | Journey A: 3 plants, 35 trucks, ≈ 113 loads/day; gym verbs at M1; `config distill` at M2 (296–310) | P3B §19.4; P4 §27.20, §28.14 | ✓ |
| 29 | Journey B: ratification refuses 335 `RealClosed` (320) | P4 §28.13, §28.15 | ✓ |
| 30 | Journey C: $16,800 deferral worth $3,207.05 at 8% (326) | P3C §25 FX-BOOKS-LIFO-01 | ✓ |
| 31 | Journey D: `mirror sync` CAS and SourceRights; `forecast register` (331–332) | P5B §33.7 | ✓ (see R2D-02) |
| 32 | Journey E: 10.92 kg CO₂/t per mass-% ncMgO; deadline 2027-03-10 (343) | P3A §14; App D.3; P5B | ✓ |
| 33 | §5.2: ≤ 12 main + 2 ingest crates (403) | P5A GATE-SCOPE-01 | ✓ |
| 34 | §5.2: 93/91/84/97 by source (413) | P2 §8.7 | ✗ R2D-10 |
| 35 | §5.2: KILL-WEDGE-SPLIT is a 2-week time-box in Month 4 (421) | P5B §33.9 | ✓ |
| 36 | §5.4: gate milestones for all eight capabilities (444–451) | register rows in P2, P3A, P3B, P3C, P4, P5B | ✓; kills ✗ R2D-04; maturity ✗ R2D-09 |
| 37 | §6: C056, C059, C062 figures (503–510) | App C | ✓ (2–5% × $13.8M = $0.28–0.69M) |
| 38 | §6A: α_i = α/[i(i+1)]; 16,384-step limit rejected; INV-SUB-3 (517–520) | P4 ADR-GYM-03/08; P5A §30.8 | ✓ |

## Counts by severity

| Severity | Count | Findings |
|---|---|---|
| critical | 0 | — |
| high | 2 | R2D-01, R2D-02 |
| medium | 4 | R2D-03, R2D-04, R2D-05, R2D-06 |
| low | 7 | R2D-07 … R2D-13 (R2D-13 PLAUSIBLE) |
| **total** | **13** | 12 CONFIRMED, 1 PLAUSIBLE |
