# R2-E: Lens E, integrity red team (fresh-eyes round 2 on plan v1.1)

**Scope.** I read the brief and `DISPOSITION_FE.md`, and the IR rows in P01 §0.6, with IR-21 and IR-27 F01–F27 in full. In P01 I also read §1.4, the bets and §5.4. I read P4 §27–§29 in full: kinematics K-1–K-9, the visibility rules, promotion and ledger, §27.15 power, GATE-CON-BL-01 and GATE-B6-ACC-01, G-POST-1/G-SLATE-1, the refusals 601–648, the verbs, the §27.21 table, every §27.22 gate and kill, the OPEN rows, release contracts, the compiler, GATE-RELEASE-01, LADDER-01, COMPILE-01, WORKBENCH-01 and KILL-SURF-ERGO. From P2 §10 I read ADR-FCST-04–07, `LaneStatus`, the preflight, the FCST gates, KILL-FCST-1 and INV-FCST-9. I read P6 §36.1–§36.5, all of P7 §41 and the exit beads, and P5B §33.9 (the IW-11 lanes, FCST gates and KILL-IW11-LANES) and §34 (`EvidencePlan`, `VoiLedger`, the `observe` verbs, the Sim world row, TWIN-LANE-01, OBS-01 and the kill table). In P3B I read GATE-PLACE-02, KILL-PLACE-1, GATE-MATLAB-01 and KILL-MATLAB-1. In P3A I read GATE-SCM-01, GATE-SCMNET-01 and the IE outcomes of the RAW, KILN, MILL and TERM kills. I also read P3C ADR-FENCE-07/08 and spine §S6. I confirmed the plan at 16,416 lines with sha256 prefix `6d9cf0ee91aeaeed`. I ran the three read-only checkers. `xref.py` gave the known results: 0 undefined refusal codes, 7 dangling § refs and 0 long lines. `ms_check.py` gave 217/215 gates with the 2 known mismatches, and `post_checks.py` passed 17 scripts, 10 of them pinned, with no failures. I also ran two scratch `python3 -I` scripts in my scratchpad, using the stdlib `statistics.NormalDist` and `math.comb` and a Monte Carlo with a fixed seed. They produced the power, futility and rerun figures quoted below. I ran no capsule script and no `assemble.py`, and I changed no file except this one. Part citations are `plan_parts/<file>:<line>`; P4 lines map to the assembled plan at +8261 (≤ line 951) or +8262 (≥ line 1002).

## Answer to the F27 question, and the guards already in the plan

**Can a team underpower a superiority gate on purpose so that `InsufficientEvidence` exits the milestone? Yes.**
- **Outside the gym it is trivial.** No IE-capable gate there carries an n_req or a power refusal (R2E-01).
- **Inside the gym it is harder.** The team has to game the inputs to 613 rather than the budget (R2E-02, R2E-03).

**Does the unearned claim ship? No.** These stops are written into the plan, and I do not re-report them:
- **IE refuses the claim.**
  - P6_lead.md:34: "the claim the gate would license stays refused"
  - P7_lead.md:6–7 and IR-21 (P01_lead.md:162) say the same.
- **The efficacy status records it.**
  - The release-contract efficacy enum has an IE state: P4.md:1412 (plan:9674), "`pub enum Efficacy { Untested, InsufficientEvidence, Demonstrated { gate: GateId }, Refuted { gate: GateId } }`".
  - GATE-RELEASE-01 (P4.md:1679, plan:9941) requires that "an efficacy status other than `Untested` cites a passed or failed gate receipt".
- **The §5.4 rule.** P01_lead.md:440 (plan:603) says "None is claimed to deliver value until its gate passes."
- **Claim limits.**
  - 615 is "Claim exceeds lane (discovery, regret, oracle, no holdout, no family, Sim as Real)" (P4.md:970, plan:9231).
  - 638 is `CertScopeExceeded`.
  - P6_lead.md:12 says "A receipt that supports one claim is refused if it is cited for another".
- **The reverse direction is closed.** An IE result cannot be cited as "no value":
  - 409 `NoValueFromInconclusive` (P2.md:1435);
  - INV-FCST-9 (P2.md:1118–1119).
- **The gym power and α guards.**
  - "A budget below n_req refuses 613 before any α is spent" (P4.md:859).
  - The pilot SD enters "at its 90% upper bound, × 1.2465" (P4.md:916).
  - The joint-power convention is ≥ 0.80 under any dependence (P4.md:828–829).
  - The α ledger: INV-GYM-7 and 614 (P4.md:940, 969).
  - The test design never switches after results: 644 (P4.md:855–857).
  - G-SLATE-1 (P4.md:951).
  - A gym rerun is "a new index on a new budget" (P4.md:1202), so it spends α_i on the same ledger.
- **The forecast lanes.**
  - The efficacy test is fixed at Day-1 registration (IR-27 F17; P2.md:1134–1138).
  - Bonferroni over the three primary lanes (P2.md:981–986).
  - KILL-FCST-1 is typed and FX-KILL-FCST-01 tests it (P2.md:1196–1212).
- **Real.** Real is closed (IR-11), dispatch stays ≤ L1, and "A pass changes nothing outside Sim in this program" (P4.md:1690).

**What underpowering still buys:**
- milestone exits that carry no evidence (R2E-01);
- futility kills avoided for good (R2E-01, R2E-03);
- reruns at full α outside the gym ledger (R2E-08);
- downstream gates that pass on, or stall behind, an IE capability (R2E-06);
- a choice between two contradictory kill-exit rules (R2E-07).

## Findings

### R2E-01 · high · CONFIRMED · F27 accepts any `InsufficientEvidence` verdict as a terminal record, with no check that the run met its registered power
- **Where:**
  - The rule: plan_parts/P6_lead.md:32–36 (plan:13321–13325); P7_lead.md:3–7 (plan:13915); P01_lead.md:168 (IR-27 F27); P7_lead.md:252 (BD-036, plan:14174).
  - The gates: P3B.md:1074–1078 (plan:5169); P3B.md:1102–1105 (plan:5197); P3B.md:1793–1797 (plan:5888); P3A.md:1552–1562 (plan:4043); P5B.md:1217–1222 (plan:12611); P4.md:1151–1157 (plan:9413); P4.md:1976–1985 (plan:10239).
- **Quote:**
  - P6: "A superiority or non-inferiority gate whose interval still includes the required benefit ends `InsufficientEvidence` and fires no kill. That verdict is a terminal record (IR-27 F27)"
  - P3B KILL-PLACE-1: "An underpowered run is `InsufficientEvidence`, and nothing is killed."
  - P4: "An underpowered GATE-CON-BL-01, GATE-B6-ACC-01 or GATE-GYM-OA-01 ends `InsufficientEvidence`"
- **Problem:**
  - **The rule ignores n.** It turns a straddling interval into a milestone exit whatever the sample size. Only gym confirmation ties its size to power (613).
  - **The non-gym IE-capable gates have no power floor:**
    - GATE-PLACE-02 and GATE-MATLAB-01 state no n and no sizing at all.
    - GATE-SCMNET-01 uses "≥ 80 registered world clusters (the P4 §27.15 floor)". That is the floor, not n_req, and P4.md:829 says the 80 floor suffices only at SNR ≥ 0.399/0.438.
    - GATE-OBS-01 uses "`≥ 200` sealed seeds (TARGET)".
    - GATE-GYM-VOI-01 uses "≥ 80 clusters".
    - GATE-WORKBENCH-01 uses "≥ 12 plant operators".
    - None of them runs a preflight or refuses below n_req.
  - **The exploit.** A team can run GATE-PLACE-02 on a handful of cells and get a straddling band. The exit bead accepts it: BD-036 reads "all green, or kills and `InsufficientEvidence` verdicts recorded with IR-21 dispositions".
  - **What the team gains:**
    1. The milestone exits with no information about the capability.
    2. The futility kill is avoided for good. NoMaterialBenefitAtPrecision needs a precise interval (P6_lead.md:81, "Without one, an underpowered null is InsufficientEvidence"). So BET-PLACE-1, BET-MATLAB-1 and CAP-SCMNET never resolve, and a capability that does not work is never killed.
    3. Every rerun starts at full α (R2E-08).
  - **The record cannot tell the cases apart.** An IE from bad luck and an IE from deliberate underpowering look the same.
- **Fix:**
  - P01 IR-27 F27, P6 §36.2 rule 8 and the P7 §41 preamble: "an `InsufficientEvidence` verdict is a terminal record only when the run met the n_req of its power preflight, registered before the run at the registered margin and the SD's upper bound. A run below its registered n is `BudgetExceeded` and does not exit the milestone."
  - Give each IE-capable gate a power-register line and a 613-style refusal: P3A GATE-SCMNET-01; P3B GATE-PLACE-02 and MATLAB-01; P4 GATE-GYM-VOI-01 and WORKBENCH-01; P5B GATE-OBS-01.

### R2E-02 · high · PLAUSIBLE · The 613 power guard takes requester-controlled inputs: the pilot gap at its point estimate, a pilot that can be repeated, and `--delta`
- **Where:** plan_parts/P4.md:858–860 (plan:9119–9121); P4.md:1043–1047 (plan:9305–9309); P4.md:1002 (plan:9264); P4.md:914–916 (plan:9175–9177); P4.md:951–952 (plan:9212).
- **Quote:**
  - "SD_pair and its upper bound, ρ̂_p, gap and SNR per contrast, n_req"
  - "A budget below n_req refuses 613 before any α is spent; the fix names the δ or budget that would suffice (IW #4)."
  - "`power preflight --task T [--delta d]`"
  - "≥ 80 discovery clusters per array member, with BL-C4 as the registered stand-in candidate, measure SD_pair, the gap and ρ_p"
- **Problem:**
  - **The gap is not bounded.** Only the SD gets a conservative bound (90% UCB × 1.2465). The gap, which is the numerator of SNR, enters n_req at its pilot point estimate.
  - **The pilot can be repeated.** It is a discovery run and its size is only a floor ("≥ 80"). Nothing says it runs once or that every pilot run enters the register.
  - **Effect of keeping the best pilot.** With true SNR 0.30 on the binding contrast, a gap SE of 1/√80 = 0.112 SD and an SD relative SE of 1/√158 (`python3 -I`):
    - the best of 5 pilots gives an expected pilot SNR of 0.47 and n_req 98 instead of 245, so the true per-contrast power is 0.84 instead of 0.997;
    - the best of 10 pilots reaches the 80-cluster floor, with power 0.77;
    - in either case the gate's designed joint power of ≥ 0.80 over 16 contrasts no longer holds.
  - **`--delta` lets the requester choose the alternative.** `--delta d` and 613's "names the δ … that would suffice" let the requester state the alternative. G-SLATE-1 freezes margins and the test design, but not the planning δ. If `--delta` overrides the measured gap, any budget can be made to "suffice". 613 then never refuses, and R2E-01's IE exit follows.
  - **Why PLAUSIBLE.** The plan does not say whether pilots may be repeated or what `--delta` binds.
- **Fix:**
  - P4 §27.15 and FMT-POWER-1: the gap enters n_req at its pilot lower confidence bound, or at the registered margin's materiality if that is smaller.
  - GATE-GYM-POWER-01 runs once per candidate class on clusters committed in advance, and every pilot run is recorded.
  - P4 §27.21: `--delta` is a what-if that never lowers a registered n_req.

### R2E-03 · high · CONFIRMED · m_disp and η have no value, owner or due date, and freeze only after the pilot has measured the gap; m_disp ≈ 0 makes KILL-VALUE-1 nearly unreachable
- **Where:** plan_parts/P4.md:900–902 (plan:9161–9163); P4.md:920–924 (plan:9181–9185); P4.md:1177–1179 (plan:9438); P4.md:951–952 (plan:9212); P4.md:831–832 (plan:9092); the OPEN table at P4.md:1213 and 1221.
- **Quote:**
  - "the lower bound at α_i on cost per load clears the registered margin m_disp. Non-inferiority at −η against BL-C4a and BL-C3."
  - "*NoMaterialBenefitAtPrecision* (upper bound at α_i < m_disp, a futility bound) → KILL-VALUE-1."
  - "**G-SLATE-1.** Comparators, continuations, margins, members, held-out combinations, the estimator, the `CertScope` and the test design freeze before the first admitted cluster."
- **Problem:**
  - **The margins are never registered.**
    - m_disp appears only at P4.md:901, 921, 922, 924, 1177 and 2198, and η appears only as a symbol.
    - Other margins have OPEN rows with defaults:
      - δ_cell, m_q and δ_ctrl have OPEN-GYM-2 ("δ_cell 0.003 of revenue; δ_ctrl = δ_cell");
      - m_cegis has OPEN-GYM-10 ("m_cegis 0.05").
    - m_disp and η have no OPEN row, no default and no unit.
  - **They are chosen after the data.** G-SLATE-1 freezes "margins" before the first admitted cluster. That comes after GATE-GYM-POWER-01 has measured BL-C4's gap on discovery clusters (P4.md:1043), so the margins are set after seeing the gap.
  - **Goodhart path 1: set m_disp near 0.**
    - The M1 claim "beats the competent operator on cost per load by at least m_disp" then passes on any positive effect.
    - KILL-VALUE-1 fires only on a significant loss.
    - With true gain 0 at n = 245, P(KILL-VALUE-1 fires) is 0.025 at m_disp = 0, against 0.35 at 0.10 SD and 0.88 at 0.20 SD (`python3 -I`).
  - **Goodhart path 2: set η loose.**
    - P4.md:831 says "A leg at fraction η of the superiority gap needs n_sup/η²". So η drives n_req: ×4 at η = 0.5 and ×16 at η = 0.25.
    - A team keeps n_req small, and keeps "without loss of obligated service" (P4.md:922), by choosing a large η.
  - **Why it matters.** Both numbers carry the program's one M1 dispatch claim and its kill.
- **Fix:**
  - P4 §27.23: add an OPEN-GYM row for m_disp and for each NI leg's η, due at M0 before GATE-GYM-POWER-01 runs. m_disp is stated in $/load and set from a business materiality, never from the pilot.
  - G-SLATE-1 refuses a margin registered after any pilot cluster.

### R2E-04 · high · CONFIRMED · Realized VOI "against known truth" sits in an agent-reachable type and verb with no access class, against G-POST-1
- **Where:** plan_parts/P5B.md:811–813 (plan:12205); P5B.md:896 (plan:12290); P5B.md:1039–1040 (plan:12433); P5B.md:1062 (plan:12456); P4.md:271–276 (K-9, plan:8532); P4.md:946–948 (G-POST-1, plan:9207); P4.md:1034–1040 (GATE-SEAL-01).
- **Quote:**
  - "Realized VOI (the decision change and the realized regret change, against known truth in Sim) is booked afterwards in the `VoiLedger`"
  - "pub realized: Option<VoiRealized>,          // appended later in the VoiLedger; never edits `predicted`"
  - "`fconc observe ledger [--json]` — predicted vs realized VOI per plan and option kind"
  - K-9: "After close the sealer books the realized VOI from a paired replay of the same CRN seeds without the purchase into P5B's `VoiLedger`"
  - G-POST-1: "No agent-reachable type, envelope or log field carries a per-act valuation, an exposure state, a consequence-cache key or their inputs."
- **Problem:**
  - **Realized VOI is a per-act valuation.** The realized VOI of one purchase is a counterfactual valuation of that act. The sealer computes it against the world's latent truth: "lab bias, s, scale bias, supplier reliability" (P4.md:1151–1152).
  - **It reaches the agent by three routes.** K-9 writes it into the `VoiLedger`, `EvidencePlan.realized` carries it, and `observe ledger` prints it per plan.
  - **Nothing restricts it.** `VoiRealized` is never defined, and neither the field nor the verb has a K-2 access class (`actor` / `critic_only` / `evaluation_only`). An implementer who follows the verb will expose each sealed plan's realized regret change.
  - **It leaks the sealed truth.** Family members recur (P4.md:492, "a family's members recur in later requests"). So the realized regret change for one lab-bias test reveals the sealed lab bias that later confirmation requests in the family will use.
  - **No existing guard covers it.**
    - GATE-SEAL-01's attacks cover metadata, latency, load, refusal text and transcripts, not the ledger.
    - P5B.md:1062 limits the Sim ledger verbs to "on discovery snapshots". But K-9 books sealed-world rows into the same ledger, and nothing separates the two.
- **Fix:**
  - P5B §34.4: define `VoiRealized`.
  - P4 K-2 and G-POST-1: realized VOI from confirmation worlds is `evaluation_only`. For sealed worlds, `observe ledger` returns per-family aggregates after close; per-plan rows appear only for discovery and Shadow.
  - Add a VoiLedger read to GATE-SEAL-01's M1 battery.

### R2E-05 · high · PLAUSIBLE · After-close per-family aggregates can be differenced to recover the per-act valuations G-POST-1 hides; no differencing control covers the gym
- **Where:** plan_parts/P4.md:489–494 (plan:8750–8755); P4.md:946–948 (plan:9207); P4.md:263 (plan:8524); P4.md:1018 (plan:9280); P4.md:1002 (plan:9264); P3C.md:189–197 (plan:6380–6388); P2.md:196–199; P4.md:1034–1040.
- **Quote:**
  - "a per-batch figure would reveal (C, b, s) and defeat probe IP-B6-01 (A-05). Asking for one refuses 608. The limit holds after close as well, because a family's members recur in later requests."
  - "Restore: discovery only (622)."
  - "Sim, discovery | `env`, `discover`, `baseline`, `cegis` | public frame, transcript; per-family aggregates at close"
  - P3C: "Repeated overlapping queries, differencing, outside information and dominant contributors can reveal a small cell whatever its count, so every aggregate over a restricted population also passes the release auditor (ADR-FENCE-08)."
- **Problem:**
  - **Only granularity protects the valuations.** Per-batch valuations are hidden only because results are released as per-family aggregates.
  - **Two attacks defeat that in discovery.**
    - Snapshot, restore and re-run the same hidden state with one act changed (`env reset|step`; restore is allowed in discovery).
    - Run a one-seed episode that contains a single exposure (`discover run --seeds N`).
    - Either way, subtracting two per-family aggregates ("valuation and realized totals; PV parts", P4.md:490) gives the per-act figure that P4.md:491 says "would reveal (C, b, s)".
  - **The plan knows the attack but guards elsewhere.** P3C.md:190 names differencing as a threat. But ADR-FENCE-08's auditor applies only to `restricted_population()`, meaning tenant, desk, customer or CBI (P2.md:196–199). Sealer-only gym valuations are none of these.
  - **GATE-SEAL-01 does not test it.** Its battery includes no differencing attack.
  - **It carries over to confirmation.** Members recur, so what is learned in discovery carries over to confirmation in the same family.
  - **Why PLAUSIBLE.** The plan does not say whether a restored run, or a run with one exposure, returns the after-close aggregate.
- **Fix:**
  - P4 §27.9 and G-POST-1: release a per-family aggregate only over at least k exposures, and never for a restored or forked run.
  - Keep a cumulative release ledger per family, extending ADR-FENCE-08's mechanism to sealer-only valuations.
  - Add "difference two aggregates" to GATE-SEAL-01's M1 battery.

### R2E-06 · high · CONFIRMED · An IE dispatch gate leaves GATE-LADDER-01 and GATE-COMPILE-01 with an unqualified default input, and the coherence gate checks only fired kills
- **Where:** plan_parts/P4.md:1685–1690 (plan:9947–9952); P4.md:1526–1527 (plan:9788); P4.md:1692–1694; P4.md:920–923 (plan:9181–9184); P6_lead.md:83–85 (plan:13375); P6_lead.md:187; P7_lead.md:16.
- **Quote:**
  - "For at least one compiled controller (default: the BL-C4-class dispatcher artifact), each rung step L1 → L2 → L3 → L4 in Sim is decided by the nine ladder criteria"
  - "A `PolicyArtifact` that passed its gym gates compiles to a `ControllerKind::Compiled` controller"
  - "GATE-KILL-COHERENCE-01 (M0 registry; re-run at each milestone) evaluates every milestone with each registered kill fired. It proves that the remaining advertised product is internally coherent: no surviving claim cites a quarantined capability."
- **Problem:**
  - **The default input may be unqualified.** If GATE-CON-BL-01 ends IE at M1 ("dispatch stays a Sim discovery and advisory lane", P4.md:922), LADDER-01's default artifact at M2 has no passed value gate.
  - **"Passed its gym gates" names no gates.** The artifact can pass engineering gates such as GATE-GYM-EXPR-01 and DET-01.
  - **That leaves two readings, both bad:**
    - **(a) The IE artifact compiles.** LADDER-01 and COMPILE-01 then pass, recording `LadderEvidence` for L1 → L4 and a compiled controller for a dispatcher whose value claim is refused. That is a passing gate record without the capability.
    - **(b) The IE artifact cannot compile.** Neither gate names an IE outcome, and P7_lead.md:8 makes such gates pass or fire their kill. So M2 cannot exit unless some other artifact passed.
  - **The coherence check never sees this state.** GATE-KILL-COHERENCE-01 and FX-KILL-COHERENCE-01 ("fire each registered kill at each milestone") fire kills only. An IE verdict is not a kill, so the check never runs on the IE state.
  - **Harm stays in Sim.** IR-11 and P4.md:1690 keep the effect inside Sim, but the receipts are still wrong.
- **Fix:**
  - P4 §28.8 and §29.12: change "passed its gym gates" to "holds a confirmation receipt whose efficacy is `Demonstrated` for its claim".
  - LADDER-01 and COMPILE-01 name a labelled toy controller as their input when no artifact qualifies, so they can still pass or fail.
  - P6 §36.4: GATE-KILL-COHERENCE-01 also runs with each IE-capable gate set to IE.

### R2E-07 · high · CONFIRMED · P7 gives two contradictory rules for how a fired kill exits a milestone, and 7 of P4's 8 gym kills name no residual exit
- **Where:** plan_parts/P7_lead.md:5 (plan:13917); P7_lead.md:13–14 (plan:13926); P6_lead.md:22–31; P4.md:1170–1171; P4.md:1175–1200 (plan:9436–9461); P5B.md:1274 (plan:12668); P7_lead.md:252.
- **Quote:**
  - P7:5: "a fired kill with its IR-21 disposition, or its pre-named fallback (§38);"
  - P7:13: "A fired kill exits a milestone only through the residual exit criteria its disposition names (§36.4)."
  - P6 §36.4: "Residual exit | The criteria the milestone uses in place of the failed gate"
  - KILL-VALUE-1: "Quarantines dispatch value claims on family F; ships QC and acceptance assurance plus DSW, dispatch a Sim lane. Reentry: a new index with a new model, family or design."
  - KILL-OBS-1's residual-exit cell: "`GATE-OBS-01` pass".
- **Problem:**
  - **The two P7 rules disagree.**
    - P7:5 lets a milestone exit on a fired kill plus its fallback.
    - P7:13 allows an exit only through the residual-exit criteria.
    - P6 rule 8 requires every kill to state "the residual exit criteria".
  - **Most kills state no residual exit.**
    - In P4 §27.22 only KILL-GYM-CTRL has a *Residual exit*.
    - KILL-GYM-SEAL, KILL-VALUE-1, KILL-GYM-ACC and KILL-GYM-2 to -5 have none.
    - KILL-OBS-1's residual exit is a pass of the very gate that failed, which is circular.
  - **The two readings lead to opposite outcomes.**
    - Under P7:13, a fired KILL-VALUE-1 blocks M1 for good.
    - Under P7:5, any fired kill exits on its fallback. That includes the integrity kill KILL-GYM-SEAL, whose fallback is "scores ship `unsealed` for discovery; unfixed by M2 → DSW". That wording assumes M1 can exit with the seal still breached.
  - **The exploit.** An adversary picks whichever reading is cheaper. The exit bead does not settle it: BD-036 reads "kills and `InsufficientEvidence` verdicts recorded with IR-21 dispositions".
- **Fix:**
  - P7 §41: keep one rule, P7:13, and delete "or its pre-named fallback" from line 5.
  - P4 §27.22: give each kill a *Residual exit*. For KILL-GYM-SEAL, say that no milestone exits while the seal breach is open.
  - P5B §34.9: give KILL-OBS-1 a residual exit that does not depend on GATE-OBS-01 itself.

### R2E-08 · medium · CONFIRMED · Outside the gym, each rerun as "a new versioned qualification" spends fresh α; inside it, `TaskEquivKey` is never defined
- **Where:** plan_parts/P6_lead.md:34–35 (plan:13324); P5B.md:1198–1200; P5B.md:1274 (KILL-OBS-1 reentry); P3B.md:1109, 1827; P2.md:1207–1208 (plan:1911); P4.md:687–689 (plan:8948); P4.md:940.
- **Quote:**
  - "the gate may rerun later as a new versioned qualification on a fresh budget"
  - P2: "Reentry: a new registration under a new or the same `LearningProtocol`, on fresh prospective data with fresh α"
  - P4: "α_i is spent per `TaskEquivKey`, with a claim-group ledger across equivalent families, slates and revisions"
- **Problem:**
  - **Gym reruns are guarded.** INV-GYM-7, 614 and the α_i ledger make each rerun a new index.
  - **Non-gym IE-capable gates have no ledger.** This covers PLACE-02, MATLAB-01, SCMNET-01, OBS-01, VOI-01, WORKBENCH-01 and TWIN-LANE-01. Each rerun tests the same claim again at full α: 0.05 for OBS-01 and VOI-01, and the 95% bound for WORKBENCH-01.
  - **Combined with R2E-01, a team can rerun underpowered until one run passes.** With no true effect, P(at least one false pass) = 0.0975, 0.143, 0.226 and 0.401 after 2, 3, 5 and 10 runs at 0.05 (`python3 -I`).
  - **The gym ledger key is undefined.** It keys on `TaskEquivKey`, which ADR-GYM-08, INV-GYM-7, 614 and §27.15 all use but never define. "Equivalent families, slates and revisions" is left to judgment, so a renamed family or a revised slate could claim a fresh key at α_1 = 0.025.
- **Fix:**
  - P6 §36.2 rule 8: reruns of one claim (same capability, comparator class and population) spend from a single α ledger for that claim, as the gym does.
  - P4 §27.3: define the fields of `TaskEquivKey` and the rule for when two keys are equivalent.

### R2E-09 · medium · CONFIRMED · GATE-CON-BL-01 and GATE-B6-ACC-01 classify outcomes only on the superiority or futility leg; a failing or straddling NI or regret leg has no outcome
- **Where:** plan_parts/P4.md:919–925 (plan:9180–9186); P4.md:581–597 (plan:8842–8858); P4.md:1180.
- **Quote:**
  - "*InsufficientEvidence* (lower bound ≤ m_disp but upper bound ≥ m_disp): no kill"
  - "→ KILL-GYM-ACC (futility on m_q only)"
- **Problem:**
  - **The case the outcomes miss.** CON-BL-01 is an IUT over 4 contrasts × 4 members (K = 16), but its outcomes are keyed on the superiority bound alone. Suppose superiority clears (LB > m_disp) but the late-arrival NI leg straddles −η or clearly fails. The gate does not pass, yet no listed outcome applies:
    - not IE, because LB > m_disp;
    - not NoMaterialBenefit;
    - not ImplementationDefect.
  - **B6-ACC-01 has the same gap.** Its leg (ii) is the regret UCB ≤ δ_cell, but its kill covers "futility on m_q only".
  - **The result.** With no terminal record, the milestone either cannot exit or the implementer improvises, most likely by recording IE, which F27 then accepts. A clear NI failure is a powered loss of obligated service and should quarantine.
- **Fix:** P4 §27.10 and §27.17: classify each leg separately.
  - A straddling NI leg is IE.
  - An NI leg whose upper bound is below −η is `EconomicallyDominated`, a kill that quarantines dispatch value claims.
  - B6 leg (ii) follows the same pattern.

### R2E-10 · medium · CONFIRMED · KILL-OBS-1 lists IE as a kill class that quarantines the option ranking, while IE on GATE-GYM-VOI-01, which uses the same statistic, kills nothing
- **Where:** plan_parts/P5B.md:1274 (plan:12668); P5B.md:1221–1226; P5B.md:1254; P4.md:1157–1158 (plan:9419); P6_lead.md:32–33.
- **Quote:**
  - "| `KILL-OBS-1` | `NoMaterialBenefitAtPrecision` (powered, the gain interval lies entirely below the registered advantage) or `InsufficientEvidence` | `EvidencePlan` option ranking |"
  - "**`KILL-OBS-1`**: `GATE-OBS-01` fails."
  - P4: "A wide interval ends `InsufficientEvidence`. It shares one paired lower-bound statistic with P5B's GATE-OBS-01"
- **Problem:**
  - **It contradicts rule 8.** Rule 8 and IR-21 say a superiority gate whose interval straddles "fires no kill". GATE-OBS-01 is a superiority gate (paired LB > 0 at α = 0.05). Yet KILL-OBS-1 fires on IE and quarantines the `EvidencePlan` option ranking, which is the capability's main output.
  - **The same statistic gets two rulings.** VOI-01 shares the statistic, and its IE kills nothing.
  - **The advantage is never registered.** No text defines "the registered advantage": GATE-OBS-01 passes at LB > 0 and names no material advantage. NoMaterialBenefit therefore has no bound, and under P6_lead.md:81 every null on this gate becomes IE.
  - **The plan already shows the right pattern.** KILL-FCST-1 does it correctly (P2.md:1198; FX-KILL-FCST-01: "ends `InsufficientEvidence` and the lane is not killed").
  - **Why it matters.** The effect here is stricter rather than cheaper. But an implementer must ask which rule governs, and the milestone exit depends on the answer (R2E-07).
- **Fix:** P5B §34.9:
  - KILL-OBS-1's class is `NoMaterialBenefitAtPrecision` against a registered advantage (add an OPEN row for it), or `EconomicallyDominated`.
  - An IE result on GATE-OBS-01 is a terminal record: the identifiability-map fallback ships, and nothing is quarantined.

### R2E-11 · medium · PLAUSIBLE · G-SLATE-1 does not freeze the joint-support constraints, so a CEGIS counterexample can be ruled out of support after it is found
- **Where:** plan_parts/P4.md:347–349 (plan:8608); P4.md:951–952 (plan:9212); P4.md:1221 (OPEN-GYM-10).
- **Quote:** "Physically plausible joint-support constraints are registered per family (e.g. heavy tail with clustered ICC only within registered bounds; JurisdictionFacts levels are real state rule sets); a counterexample outside the support is reported, never certified against."
- **Problem:**
  - **The support decides what counts.** It decides which counterexamples count against a `CertScope` and from what region the held-out combinations are drawn.
  - **It is never frozen.** G-SLATE-1 freezes "held-out combinations" but not the support. OPEN-GYM-10 fixes the support by M1, with no freeze point relative to CEGIS runs.
  - **The exploit.** A team whose discovery CEGIS search finds a damaging corner can register a tighter support that excludes it. The counterexample is then "reported, never certified against", and the scope claim survives.
  - **Why PLAUSIBLE.** "Registered per family" may mean registered before discovery, but no text says when.
- **Fix:** P4 G-SLATE-1:
  - add "joint-support constraints" to the freeze list, frozen before the first discovery or CEGIS run on the family;
  - treat any later narrowing as a new family under a new `TaskEquivKey`.

### R2E-12 · medium · PLAUSIBLE · IW-11 experimental lanes can make skill claims at an α_i outside the three-lane Bonferroni budget
- **Where:** plan_parts/P2.md:981–984 (plan:1684–1687); P5B.md:491–494 (plan:11885); P5B.md:518–522 (plan:11912–11916); P2.md:1191–1192.
- **Quote:**
  - "Each of three primary lanes is tested at α_i = 0.025/3 = 0.00833 (Bonferroni)"
  - P5B GATE-FCST-01: "Each Day-1 registration fixes the lane's efficacy test (`TestSpec`, `TestFamily`, `α_i`, `δ_min`; IR-27 F17)."
  - KILL-IW11-LANES: "It is dropped from skill claims only when a registered equivalence/futility bound shows skill over last-letting/prior-year medians below its material threshold"
- **Problem:**
  - **The FWER covers only three lanes.** FWER ≤ 0.025 holds over the three primary lanes (P2.md:1191).
  - **The IW-11 lanes sit outside it.** RL-CON-BID-01, -AML-01 and -ASH-01 also get an α_i at Day-1 registration and keep "skill claims" until a futility bound drops them. No text allocates their α, and P2 §10 never mentions IW-11.
  - **The resulting error.** If each is registered at 0.025, the Bonferroni bound on the family of public skill claims is 0.10 (0.096 under independence, `python3 -I`). And whichever lane the data happens to favour is the one that claims skill.
  - **Why PLAUSIBLE.** An IW-11 lane may be meant to stay `DescriptiveOnly` until n_eff ≥ 30.
- **Fix:** P2 ADR-FCST-05: say whether IW-11 lanes may claim skill. If they may, either:
  - share the 0.025 budget (for example 0.025/6 per lane), or
  - form a separately stated family whose FWER is printed in every public claim.

### R2E-13 · medium · PLAUSIBLE · GATE-TWIN-LANE-01 states no α and no rule for its two lanes, and reruns on rolling windows; a false pass seeds sealed confirmation worlds
- **Where:** plan_parts/P5B.md:1193–1200 (plan:12587–12594).
- **Quote:**
  - "ONLY after beating seasonal naive on `RL-CON-01`/`RL-CON-02` over 12 first-publication months"
  - "the gate reruns on later first-print months as a new versioned qualification."
- **Problem:**
  - **A false pass contaminates later confirmations.** The gate decides what may seed sealed FC-5 confirmation worlds, so a false pass affects every later confirmation that draws from the twin posterior.
  - **No α is set.** The text does not cite the primary lanes' 0.00833.
  - **The two-lane rule is ambiguous.** "`RL-CON-01`/`RL-CON-02`" does not say both or either; "either" would be an uncorrected OR over two tests.
  - **Reruns have no spending rule.** If the 12-month window is rerun monthly, the windows overlap, so the gate takes repeated looks at nearly the same data.
- **Fix:** P5B §34.9:
  - state α, or cite the lane's Day-1 α_i;
  - require both lanes (an IUT), or split α by Bonferroni;
  - give reruns a spending rule, or a fixed set of non-overlapping windows.

### R2E-14 · low · CONFIRMED · OPEN-SURF-3 sets the workbench's material value lift from regret, though F22 says regret decides nothing
- **Where:** plan_parts/P4.md:2011 (plan:10274); P4.md:1982–1984 (plan:10245–10247).
- **Quote:**
  - "5 pp; a value gain of 10% of the CLI arm's pilot regret, fixed in dollars before testing"
  - "Regret against the harness optimum is reported as a diagnostic and decides nothing (ADR-GYM-15)"
- **Problem:**
  - **Regret does decide something.** The pass condition is "point estimate is ≥ the OPEN-SURF-3 material lift". Through it, the CLI arm's pilot regret against the harness optimum sets the threshold.
  - **The threshold can be steered.** Fixing it in dollars before testing limits the damage. But the pilot is not registered, so choosing an easy pilot shift lowers the bar.
- **Fix:** P4 §29.12, OPEN-SURF-3: state the value gain in dollars per task, or as a fraction of the CLI arm's S, and commit the pilot's seeds.

### R2E-15 · low · PLAUSIBLE · GATE-GYM-OA-01 has a seal leg yet is listed as able to end IE, and two passages give that IE different consequences
- **Where:** plan_parts/P4.md:1122–1126 (plan:9384–9388); P4.md:1201–1202 (plan:9463); P7_lead.md:8.
- **Quote:**
  - "the foldover and held-out sets sealed before discovery ends"
  - "an underpowered probe keeps the axis (`InsufficientEvidence`; GPR EM-14)"
  - "An underpowered GATE-CON-BL-01, GATE-B6-ACC-01 or GATE-GYM-OA-01 ends `InsufficientEvidence`: the capability stays in discovery and advisory use"
- **Problem:**
  - **The seal leg could be recorded as IE.** F27 and P7_lead.md:8 give seal gates no IE outcome. OA-01 bundles admission, a seal-timing check and probe tests, and P4.md:1201 lists the whole gate as IE-capable. An implementer could record IE for OA-01 when the seal leg is the part that was not shown.
  - **The IE consequences differ.**
    - P4.md:1126 says an underpowered probe keeps the axis, so the array is unchanged.
    - P4.md:1201 says the capability stays in discovery.
- **Fix:** P4 §27.22:
  - only OA-01's probe leg can end IE, and it keeps the axis;
  - its admission and seal legs pass or fire KILL-GYM-4 or KILL-GYM-SEAL;
  - align P4.md:1201 with this.

### R2E-16 · low · CONFIRMED · Fixed-n interim checkpoints "compute no skill statistic" yet "may retire a lane for futility"
- **Where:** plan_parts/P2.md:988–990 (plan:1691–1693).
- **Quote:** "Interim checkpoints under fixed-n compute no skill statistic; they audit witnesses and pipeline and may retire a lane for futility (non-binding, so α holds)."
- **Problem:**
  - **A futility call needs a statistic.** Without a named one, an interim retirement is a discretionary look at the data.
  - **α is unaffected, but the lane choice is not.** α holds, as the text says. But the team can pick which lanes reach Month 24 after looking at them, and a retired lane leaves no KILL-FCST-1 record.
- **Fix:** P2 ADR-FCST-06: name the futility statistic and threshold in the Day-1 registration (for example a conditional-power bound), or drop "may retire a lane for futility".

## Counts by severity

| Severity | Count | Findings |
|---|---|---|
| critical | 0 | — |
| high | 7 | R2E-01, 02, 03, 04, 05, 06, 07 |
| medium | 6 | R2E-08, 09, 10, 11, 12, 13 |
| low | 3 | R2E-14, 15, 16 |
| **total** | **16** | 10 CONFIRMED, 6 PLAUSIBLE (02, 05, 11, 12, 13, 15) |
