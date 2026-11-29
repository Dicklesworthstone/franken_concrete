# R2-A: Lens A, build order and milestone feasibility

**Scope.** I reviewed the plan at 16,416 lines with sha256 prefix `6d9cf0ee91aeaeed`, which I confirmed. I read every source with `rg` and ranged reads:
- the brief and `DISPOSITION_FE.md`;
- the IR rows (P01_lead.md:142–168);
- P7 §41–§43 in full (P7_lead.md:1–297);
- P5A §30–§31 (P5A.md:425–797) and §35 (P5A.md:1225–1540);
- spine §S8 and §S12;
- P01 §5.2–§5.6;
- P6 §36, §38 and §39;
- the owning text of every gate, kill and bead cited below, in P2, P3A, P3B, P3C, P4 and P5B.

I ran `ms_check.py`. It showed the two known heuristic mismatches, GATE-FENCE-01 and GATE-OT-01. I checked GATE-OT-01's owning text: it stages (a)–(c) at M0 and (d)–(f) at M1, which matches §41. I also ran `post_checks.py`, and it passed.

I wrote five read-only helper scripts in the session scratchpad (`…/scratchpad/r2a/`):
- `gates.py` compares the registered milestones with §41.
- `mentions.py` finds single-gate mentions whose milestone differs from §41.
- `beads.py` checks which §41 gates sit under each exit bead's ancestors.
- `kills.py` classifies the residual-exit field of each of the 62 kills in §38's index. I then checked its output by hand.
- `pl.py` maps part lines to plan lines.

I did not run `assemble.py`, `xref.py` or the capsule scripts. They were not needed for this lens.

**Checked and found consistent, apart from the findings below:**
- the §41 milestone of every registered gate;
- GATE-OT-01's staging;
- the M0 count of 59 distinct gate ids, which I reproduced;
- the §5.4 capability maturity cells;
- GATE-KILN-SB-01 at M3.

---

### R2A-01 · high · CONFIRMED · Most kills name no residual exit that a milestone can use, so a fired kill blocks its milestone
- **Where:**
  - plan_parts/P7_lead.md:13 (plan:13926), P7_lead.md:5 (plan:13917), P7_lead.md:15 (plan:13928);
  - P6_lead.md:78 (plan:13370), P6_lead.md:132 (plan:13646);
  - the exit beads at P7_lead.md:223, 252, 268, 279 and 282;
  - the owning kill text cited below.
- **Quote:**
  - P7: "A fired kill exits a milestone only through the residual exit criteria its disposition names (§36.4)."
  - P6 §36.4: "| Residual exit | The criteria the milestone uses in place of the failed gate |"
  - P6 §38: "Each kill's owning section states its IR-21 disposition: class, quarantine scope, shippable fallback, residual exit and reentry evidence (§36.4)."
- **Problem:** Of the 62 kills in §38's index, only about 12 state a residual exit in §36.4's sense. Good examples are:
  - KILL-FCST-1 (P2:1207);
  - KILL-DECOMP (P5A:777): "Residual exit: M2 exits with the Campaign desk advising on verified-gap plans";
  - KILL-CORE (P5A:486);
  - KILL-GYM-CTRL (P4:1189);
  - KILL-QUAL-1 (P3B:1811).

  The rest fall into three groups.
  - **(a) The residual exit is the failed gate's own pass rule, or the kill's untriggered state.** It cannot hold once the kill fires.
    - KILL-TWIN-ER (P5B:1269, plan:12663): "0 unexplained `Unresolved`; Ste. Genevieve linked; `GATE-TWIN-ER-02` pass rules". This is GATE-TWIN-ER-01's pass rule (P5B:1073–1075).
    - KILL-TWIN-CAP (P5B:1270).
    - KILL-TWIN-FLOW (P5B:1271): "T10 `±5 pp` and `T2a+T2b` `±2%`". This is GATE-TWIN-FLOW-01's pass rule (P5B:1188–1190).
    - KILL-OBS-1 (P5B:1274): "`GATE-OBS-01` pass".
    - KILL-WEDGE-SPLIT (P5B:538): "Census completes inside its budget".
    - KILL-IW11-LANES (P5B:539): "`n_eff ≥ 30`, or a new design".
  - **(b) The field labelled "exit" is a reopen or reentry condition.**
    - P3A uses `*Exit:*` this way in 7 kills. Examples:
      - P3A:1241, KILL-TERM-1: "*Exit:* a registered member set on which the solver wins."
      - P3A:211, KILL-RAW-1: "*Exit:* any registered world in which the two plans differ in action reopens the question."
    - P3C uses "**Exit and reentry:**" in 12 kills. Example: P3C:519, KILL-MKT-1: "a new linkage version passes GATE-MKT-01 on fresh seeds".
  - **(c) There is no residual exit at all.**
    - P4:1175–1199, all M1 kills: KILL-GYM-SEAL, KILL-VALUE-1, KILL-GYM-ACC and KILL-GYM-2/3/4/5. P4:1170 promises "the exit and reentry evidence", but each of these kills lists only Reentry.
    - P4:1697–1711: KILL-AUTH-MANDATE-CONC, KILL-AUTH-DEVIATE-CONC, KILL-AUTH-RATIFY-CONC, KILL-DECOMP-CONC, KILL-OVERLAY and KILL-DISTILL.
    - P4:1986: KILL-SURF-ERGO.
    - P3B: KILL-PLACE-1 (1102), KILL-QUAL-SPEC (1813), KILL-MATLAB-1 (1821) and KILL-PRE-KIN (2068).
    - P01_lead.md:479: KILL-FLAGSHIP-1.

  Under P7_lead.md:13, each of these kills leaves its milestone with no exit once it fires. That covers every gym kill tested at M1 (P7_lead.md:90–94) and most of the M2 list (P7_lead.md:119–124).

  Meanwhile, all five exit beads read "§41.n all green, or kills and `InsufficientEvidence` verdicts recorded with IR-21 dispositions". The wording is identical in all five, although P7_lead.md:15 says "each exit bead in §43 says which applies". P7_lead.md:5 also counts "a fired kill with its IR-21 disposition, or its pre-named fallback" as a terminal record.

  So two binding exit rules disagree. A reviewer at BD-036 cannot tell whether a fired KILL-GYM-ACC lets M1 exit.
- **Fix:** In P6 §36.4, which owns the field, define a default residual exit: "the disposition is recorded, the quarantine is in force, and the named fallback's own gates are green". In P7_lead.md:13, cite that default. In each owning part, rename the reopen conditions to Reentry, and replace the residual exits in groups (a) and (b) with what M1–M4 actually close on.

### R2A-02 · high · CONFIRMED · GATE-SOLVE-03 has no kill, and GATE-SOLVE-02's InsufficientEvidence verdict does not end the gate
- **Where:**
  - plan_parts/P5A.md:767–771 (plan:11049–11053) and P5A.md:772–778 (plan:11054);
  - P5A.md:744 (plan:11026);
  - P7_lead.md:105, which lists both gates at M2.
- **Quote:**
  - "34 ≤ k ≤ 39 (k = 34: upper 0.805) ends `InsufficientEvidence` and draws a fresh registered sample of 100, not the kill. For GATE-SOLVE-03 (rate 0.90), k ≤ 40 (upper 0.8997) establishes the shortfall and 41 ≤ k ≤ 44 is `InsufficientEvidence`."
  - "**KILL-DECOMP** (IR-21). Trigger: GATE-SOLVE-02 fails at M2 with the shortfall established (k ≤ 33 of 50, or the fresh sample of 100 failing)."
- **Problem:**
  1. **A proven GATE-SOLVE-03 shortfall has no terminal record.** When k ≤ 40, GATE-SOLVE-03 has neither passed nor ended InsufficientEvidence, and no kill fires. KILL-DECOMP names only GATE-SOLVE-02. `rg` finds no kill that names GATE-SOLVE-03, and KILL-TERM-1 scores economic value, not the gap. So by P7_lead.md:3–7, M2 cannot exit.
  2. **GATE-SOLVE-02's InsufficientEvidence result is not terminal.** It draws a second sample of 100, but the plan gives that sample no pass, InsufficientEvidence or fail bands. It also sets no deadline relative to the M2 review and does not say what a second inconclusive result means.
  3. **InsufficientEvidence may be barred here (PLAUSIBLE).** Both gates compare the solver with a HiGHS oracle. P7_lead.md:9 gives "known-answer" gates no InsufficientEvidence outcome, so it needs a ruling whether that outcome is legal for these two gates.
- **Fix:** In P5A §31.8:
  - extend KILL-DECOMP's trigger to GATE-SOLVE-03, with the existing `VerifiedGap` heuristic fallback;
  - give the n = 100 bands;
  - state that a second InsufficientEvidence result is terminal for M2 and ships that fallback;
  - state whether these two gates count as known-answer gates.

### R2A-03 · high · CONFIRMED · GATE-OBS-01 and GATE-GYM-VOI-01 share one statistic but end differently, and KILL-OBS-1's residual exit is the failed gate's own pass
- **Where:**
  - plan_parts/P5B.md:1217–1226 (plan:12611), P5B.md:1254 (plan:12648) and P5B.md:1274 (plan:12668);
  - P4.md:1157–1159 (plan:9419);
  - P7_lead.md:107, which lists both gates at M2;
  - BD-075 at P7_lead.md:263;
  - `DISPOSITION_FE.md`:88.
- **Quote:**
  - P4: "A wide interval ends `InsufficientEvidence`. It shares one paired lower-bound statistic with P5B's GATE-OBS-01 and takes the quality-lane purchase arm, while GATE-OBS-01 takes the twin decision classes; neither gate changes the statistic alone."
  - P5B: "**`KILL-OBS-1`**: `GATE-OBS-01` fails."
  - P5B, KILL-OBS-1's row: "`NoMaterialBenefitAtPrecision` (powered, the gain interval lies entirely below the registered advantage) or `InsufficientEvidence` | … | `GATE-OBS-01` pass |"
- **Problem:**
  - **This is a prior fix that the current text does not carry.** The last round's disposition says GATE-OBS-01 "ends the same way" under F27. But GATE-OBS-01's owning text still names no InsufficientEvidence outcome: it "passes when the paired lower bound … is above 0", and "Failure arms KILL-OBS-1".
  - **One wide interval gets two different records.** By P7_lead.md:6, a wide interval on the shared statistic is a terminal InsufficientEvidence verdict for GATE-GYM-VOI-01. For GATE-OBS-01, the same interval fires KILL-OBS-1.
  - **KILL-OBS-1 contradicts IR-21.** KILL-OBS-1 lists InsufficientEvidence among its classes, against IR-21's "ends `InsufficientEvidence` and kills nothing".
  - **The result blocks M2.** KILL-OBS-1's residual exit, "`GATE-OBS-01` pass", cannot hold once the kill has fired. A wide interval at ≥ 200 seeds is a realistic outcome.
- **Fix:** In P5B §34.9:
  - give GATE-OBS-01 the InsufficientEvidence outcome that GATE-GYM-VOI-01 has, with the identifiability map and the act-now comparison as its fallback;
  - drop InsufficientEvidence from KILL-OBS-1's class list;
  - replace its residual exit with "`EvidencePlan` ranking quarantined; the act-now vs robust-action comparison ships".

### R2A-04 · high · CONFIRMED · BD-066 runs the Micro-Drum recompute after the gates that consume its levels
- **Where:**
  - plan_parts/P7_lead.md:245 (plan:14167);
  - P7_lead.md:233 and 237 (plan:14155, 14159);
  - P3B.md:1784–1791 (plan:5879–5886);
  - P4.md:559 (plan:8820).
- **Quote:**
  - BD-066: "| Quality cases on `Micro-Drum-01`: specimen pre-assignment, exposure chain, recompute; protocol season fuzz | BD-030, BD-059 | GATE-QC-PROT-01 (season fuzz), GATE-QC-SPECIMEN-01, GATE-QC-EXPO-01, GATE-QC-RECOMP-01 (Micro-Drum) |"
  - P3B: "The recompute fixes the cell levels of P4's PC-GYM-4 and PC-GYM-5 and of FX-CTRL-MAX-DOM-01 and FX-CTRL-FLOOR-DOM-01 … supplied to P4 §27.10".
  - P3B, the failure rule: "GATE-B6-ACC-01 cannot promote in the affected cells until the recompute passes."
  - P4: "The cells' exact levels are fixed after GATE-QC-RECOMP-01 recomputes the optima on the typed obligation graph."
- **Problem:** The bead order runs backwards.
  - GATE-GYM-FOIL-01 (BD-026) selects positive controls in the PC-GYM-4/5 cells, and the M1 leg of GATE-QC-RECOMP-01 fixes those cells' levels.
  - GATE-B6-ACC-01 (BD-030) cannot promote until that recompute passes.
  - Yet BD-066 depends on BD-030, and BD-030 depends on BD-026. So the control audit and the Quality-season acceptance gate run before the recompute that defines their cells, and BD-030 cannot close with a receipt.
  - The same bead also places the specimen pre-assignment, exposure-chain and season-fuzz checks after the receipt. Those checks guard the receipt against post-hoc specimen selection and truncated exposures.
- **Fix:** In P7 §43, split BD-066:
  - Create BD-066a for GATE-QC-RECOMP-01 (Micro-Drum), GATE-QC-PROT-01 (season fuzz), GATE-QC-SPECIMEN-01 and GATE-QC-EXPO-01, with deps BD-024, BD-025 and BD-059.
  - Make BD-026 and BD-030 depend on BD-066a.

### R2A-05 · high · CONFIRMED · Three M2 items need FA's certificate or FA's runtime, but the FA bridge and FA's IndependentVerifier maturity arrive at M3
- **Where:**
  - plan_parts/P3C.md:1598–1599 (plan:7789), P3C.md:1600–1602 (plan:7791) and P3C.md:1603–1604 (plan:7794);
  - P7_lead.md:109 and 120 (plan:14030, 14041);
  - P7_lead.md:260, BD-044 (plan:14182);
  - P7_lead.md:273, BD-047 (plan:14195), and P7_lead.md:135;
  - P5A.md:1235–1238 (plan:12821–12824) and P5A.md:1277 (plan:12863).
- **Quote:**
  - GATE-TP-01: "**GATE-TP-01.** KAT-CON-16 posted at three transfer prices yields identical group COGS and inventory, and FA's one-book certificate matches the pack (FA-ACC-CONC-17). M2."
  - GATE-FIDELITY-SAMPLE-01: "FC-1: k = 30 episodes per arm, ≈ 2 min of FA time … M2 for FC-1".
  - KILL-FA-LOOP: "`ImplementationDefect` upstream if FA-ACC-CONC-01…20 fails at M2".
  - P5A, against these: "to `IndependentVerifier` when FA's certificate at the pinned rev matches the books-side pack oracle (GATE-BOOKS-FACAP-01 together with GATE-FA-CAP-01)".
  - P5A: "Fixtures run at the pinned rev, M3."
- **Problem:**
  - FA's certificate matching the pack is exactly the IndependentVerifier event that P5A places at M3. Its two gates, GATE-FA-CAP-01 and GATE-BOOKS-FACAP-01, are M3 (P7_lead.md:135).
  - The FA bridge subprocess (INT-FA-001, BD-047) depends on the M2 exit bead, BD-045.
  - Before M3 only a "scripted FA double" exists (P5A:1236 and 1506). It cannot issue FA's certificate or spend FA time.
  - Yet GATE-TP-01 and the FC-1 fidelity sample are M2 exits: they are listed at P7_lead.md:109, and they close in BD-044, which sits under BD-045 and has the sole dep "BD-025". KILL-FA-LOOP's M2 leg is also tested at M2 (P7_lead.md:120).
  - GATE-MS-DAG-01 should refuse these edges, but FX-MS-DAG-01 (P7_lead.md:21–36) does not list them.
- **Fix:**
  - In P3C §25.9, stage GATE-TP-01: transfer-price invariance against the pack at M2, and the FA-certificate clause at M3. Move the FC-1 leg of GATE-FIDELITY-SAMPLE-01 and KILL-FA-LOOP's FA-ACC-CONC leg to M3.
  - In P7, list these items in §41.4 under a bead that depends on BD-047.
  - Add the edge to FX-MS-DAG-01.

### R2A-06 · high · CONFIRMED · KILL-WEDGE-SPLIT moves ER and capacity to M2, but M1's exit list and beads still require them, and its residual exit cannot hold
- **Where:**
  - plan_parts/P5B.md:514–517 (plan:11908), P5B.md:538 (plan:11932) and P5B.md:1069 (plan:12463);
  - P01_lead.md:421;
  - P7_lead.md:87 (plan:14008) and P7_lead.md:93 (plan:14014);
  - P7_lead.md:240–241, 251–252 (plan:14162–14163, 14173–14174).
- **Quote:**
  - P5B:514–517: "if FRS+MSHA entity resolution exceeds 2 weeks in Month 4, defer ER and capacity compilation to M2 (`D′`)".
  - Its kill row: "| `KILL-WEDGE-SPLIT` | `BudgetExceeded` (resource decision) | ER and capacity compile in M0–M1 | M2 (`D′`) compile; … | Census completes inside its budget | `GATE-TWIN-ER-01` pass at M2 |"
  - §41.2: "| Twin (Track 2) | GATE-TWIN-ER-01, GATE-TWIN-ER-02 (hard pairs), GATE-TWIN-CLOSE-01, GATE-TWIN-CAP-01 (first pass), GATE-TWIN-IDENT-01 (real), GATE-TWIN-RECON-01, GATE-TWIN-MSE-01 (simulation), GATE-OBS-03 |"
- **Problem:**
  - **M1's exit list has no conditional.** The kill is a planned Month-4 contingency, and the gate text expects it: "M1, or M2 under `KILL-WEDGE-SPLIT`". But §41.2 lists GATE-TWIN-ER-01, GATE-TWIN-ER-02 and GATE-TWIN-CAP-01 (first pass) as unconditional M1 exits.
  - **The exit bead still needs them.** BD-036 depends on BD-033, BD-034 and BD-072, which close those gates.
  - **The residual exit cannot hold.** "Census completes inside its budget" is the negation of the trigger, so once the kill fires M1 has no exit (see R2A-01).
  - **The twin admission clock slips past M3.** The capacity posterior is BD-034, which also starts "the GATE-TWIN-LANE-01 clock". Deferring it to M2 (Month 12) puts 12 first-print months at about Month 24, past M3 at Month 18 (see R2A-13).
- **Fix:**
  - In P5B §33.9, set the residual exit to "M1 exits with mirror, types, Day-1 tape and GATE-DATA-RHO-01 green; the ER and capacity gates move to §41.3".
  - In P7, tag those §41.2 gates "M1, or M2 under KILL-WEDGE-SPLIT". Let BD-036 waive BD-033 and BD-034, plus the ER-dependent parts of BD-072, when the kill has fired.
  - In P5B, state GATE-TWIN-LANE-01's M3 outcome under the kill.

### R2A-07 · high · PLAUSIBLE · GATE-TWIN-COUNTY-01 has no terminal record when its OPEN default holds
- **Where:**
  - plan_parts/P5B.md:1182–1187 (plan:12576–12581) and P5B.md:1286 (plan:12680);
  - P7_lead.md:112 (M2), P7_lead.md:39 and P7_lead.md:267 (BD-079).
- **Quote:**
  - The gate: "The county gate scores against a registered independent county target with its own observation process (`OPEN-TWIN-COUNTY`). … Without a target, county output stays `ModelBasedDisaggregation` (`INV-TWIN-10`, `FCONC-REF-816`)."
  - The OPEN row: "| `OPEN-TWIN-COUNTY` | An independent county cement-demand target with its own observation process: held-out tenant deliveries by county, DOT project concrete quantities by project county, or audited project quantities (GPR A05) | Data lead | M2 (Mo 12) | County output labelled `ModelBasedDisaggregation` (`INV-TWIN-10`); only state aggregates and proxy inputs are scored. |"
- **Problem:**
  - **The default leaves the gate unable to run.** The gate is an M2 exit, the OPEN resolves in the same month, and the OPEN's default is that no target exists. Without a target the gate cannot run.
  - **No terminal record is named for that case.** The gate names no kill, no InsufficientEvidence outcome and no NotRun record. The `NotRun{no_tenant}` rule at P7_lead.md:39 covers four named items, not this gate, although one candidate target is "held-out tenant deliveries".
  - **A failed run has no record either.** A run with a target that loses to the baselines arms no kill.
  - **The alternative reading.** One could read the "Without a target" sentence as the pre-named fallback of P7_lead.md:5. But that line ties the fallback to a fired kill, hence PLAUSIBLE.
- **Fix:** In P5B §34.9:
  - add a `NotRun{no_target}` record for "no registered target by M2", with the `ModelBasedDisaggregation` label as its fallback, and list it next to the tenant-conditional items at P7_lead.md:39;
  - give a run that loses to the baselines a kill or an InsufficientEvidence outcome.

### R2A-08 · high · PLAUSIBLE · The M3 flagship composite runs on an FC-4 world, and the workbench, which is M3, owns its M2 Explanation leg
- **Where:**
  - plan_parts/P01_lead.md:455 (plan:618), P01_lead.md:470 and P01_lead.md:473–477 (plan:636);
  - P01_lead.md:395, 398 and 429;
  - P4.md:1931 (plan:10194);
  - P7_lead.md:107 and 132;
  - P7_lead.md:275 (BD-080) and P7_lead.md:280 (BD-050).
- **Quote:**
  - "The flagship episode is a synthetic but realistic disruption with five linked stresses on one FC-1/FC-4 world:"
  - "| Explanation | The first divergence, the assumptions that matter, what remains uncertain, and the next measurement worth buying | CAP-WORKBENCH, CAP-OBSERVE |"
  - "At M2 every leg passes in Sim against its own fixture. At M3 the composite episode passes end to end: … the workbench trace names the first divergence."
- **Problem:**
  - **The composite world does not exist before M4.** FC-4 arrives at "M4 (month 24) | FC-4 integrated company", in the M4 crates `fconc-capital` and `fconc-company`, and BD-050 builds it after the M3 exit. FC-1 alone has no terminals ("cement on a baseline", P01_lead.md:395), but the episode needs "a terminal shipment is delayed" and working capital at actual dates.
  - **No combined world is defined either.** The M3 composite (BD-080, deps BD-073 and BD-046) could only run before M4 on a combined FC-1+FC-2 world, and nothing defines one.
  - **The M2 Explanation leg has no fixture owner.** Its owner, CAP-WORKBENCH, arrives at M3 (P4:1931: "The operating workbench (… M3)").
  - PLAUSIBLE because "FC-1/FC-4" could be read as "FC-1 or FC-4".
- **Fix:** In P01 §5.5:
  - name a world that exists by M3, for example an FC-1 world with an FC-2 terminal and cash in `fconc-gym::company`, or move the composite to M4;
  - make the M2 Explanation leg a CLI (`fconc score explain`) plus CAP-OBSERVE fixture, and keep the workbench trace at M3.

### R2A-09 · medium · CONFIRMED · Kills on superiority tests that fire with class InsufficientEvidence contradict "kills nothing"
- **Where:**
  - plan_parts/P01_lead.md:162 (plan:270), P6_lead.md:32–34 (plan:13321) and P4.md:1171–1172 (plan:9434);
  - P2.md:1196–1198 (plan:1899–1901) and P2.md:1209–1210;
  - P5B.md:539 (plan:11933) and P5B.md:1274.
- **Quote:**
  - IR-21: "An underpowered superiority test ends `InsufficientEvidence` and kills nothing".
  - KILL-FCST-1: "Trigger: no primary lane is `SkillCandidate` after the Month-18 predeclared re-estimation … `InsufficientEvidence`: the interval for skill includes both 0 and δ_min (underpowered or inconclusive)."
- **Problem:**
  - **Three superiority-test kills fire with class InsufficientEvidence:**
    - KILL-FCST-1 (skill vs baseline);
    - KILL-OBS-1 (gain > 0; see R2A-03);
    - KILL-IW11-LANES (skill vs medians).
  - **The two readings exit differently.** If such a result is a fired kill, the milestone exits through the kill's residual exit (R2A-01). If it is an InsufficientEvidence verdict with no kill, it exits through the fallback. The BD-049 and BD-052 reviewers are left with two rules.
  - **KILL-FCST-1 is the case that matters most.** Every primary lane is planned `DescriptiveOnly{InsufficientEvidence}` at preflight (P2:1096: "planning lower bound 73 < 117, so on current estimates it classifies `DescriptiveOnly{InsufficientEvidence}`"). Its InsufficientEvidence branch is therefore the expected M3 outcome. Its own fixture says the lane "is not killed" even though the trigger fires.
  - **Non-superiority kills are left unclear.** KILL-FENCE-1, KILL-TWIN-CAP, KILL-TWIN-DEMOTE, KILL-FA-LOOP and KILL-QUAL-1 also use InsufficientEvidence as a fired class. Rule 8 does not say whether those count as fired.
- **Fix:** In P6 §36.2 rule 8, state once that a kill whose trigger is met only by an InsufficientEvidence interval is recorded as an InsufficientEvidence verdict, not as a fired kill, and exits through its fallback. In P2 §10.7 and P5B, label those classes accordingly.

### R2A-10 · medium · CONFIRMED · BD-075 does not depend on the FC-2 and FC-5 beads that its gates need
- **Where:**
  - plan_parts/P7_lead.md:263 (plan:14185);
  - P4.md:1117 (plan:9379);
  - P5B.md:1217–1220 (plan:12611);
  - P7_lead.md:244, 251, 254 and 258.
- **Quote:** "| BD-075 | CAP-CEGIS continuous; evidence purchases; CAP-OBSERVE in Sim; Campaign terminal | BD-065, BD-072 | GATE-CEGIS-01 (continuous), GATE-GYM-VOI-01, GATE-OBS-01, GATE-GYM-TERMINAL-01 (Campaign) |"
- **Problem:**
  - **GATE-GYM-TERMINAL-01's Campaign leg needs FC-2.** The gate is "(M1 Pour and Quality; M2 Campaign; …)". The Campaign desk is FC-2, and BD-038 builds it.
  - **GATE-OBS-01's decision classes need FC-2 and FC-5.** They include "FC-2 inventory before an outage" and "an FC-5 plant-split shortage", which need BD-038 and BD-042.
  - **No path in the dependency graph reaches those beads.** BD-075's deps are BD-065 (which depends on BD-024) and BD-072 (which depends on BD-033 and BD-063). Neither BD-036, BD-038 nor BD-042 is an ancestor. So a ready-work tracker offers BD-075 before the worlds it scores exist.
- **Fix:** In P7 §43, add BD-038 and BD-042 to BD-075's deps.

### R2A-11 · medium · CONFIRMED · No bead builds the TUI or the workbench, but gates at M2 and M3 assume they exist
- **Where:**
  - plan_parts/P7_lead.md:188 (plan:14109) and P7_lead.md:198;
  - P7_lead.md:297 (BD-087), 271 (BD-046b), 278 (BD-083), 275 (BD-080) and 122;
  - P4.md:1931 (plan:10194), P4.md:1976 (plan:10239) and P4.md:1986–1987 (plan:10249).
- **Quote:**
  - WP-23: "| Projections: MCP with parity and lossless leg (b), and TUI | §29 | `fconc-mcp`, `fconc-tui` | M2 |"
  - BD-087: "| MCP sidecar with parity (WP-23) | BD-036, BD-032 |"
  - KILL-SURF-ERGO: "Each surface feature (`next_actions`, typed `fix_cmd`, `triage`, robot-docs guides, workbench panes) is ablated in its own arm".
- **Problem:**
  - **No bead builds the TUI or workbench.** WP-23's only bead builds MCP. No bead names `fconc-tui` or `fconc workbench serve`.
  - **The beads that need the workbench do not depend on any bead that touches it.** BD-046b tests "workbench parity", but BD-083 (GATE-WORKBENCH-01) and BD-080 (whose composite requires that "the workbench trace names the first divergence") do not depend on BD-046b.
  - **KILL-SURF-ERGO cannot run its workbench arm at M2.** It is tested at M2 (P7_lead.md:122), but it ablates workbench panes, which exist only at M3.
  - **GATE-WORKBENCH-01's participants have no source (PLAUSIBLE).** The gate needs "≥ 12 plant operators or QC staff". Nothing in the plan sources them: there is no OPEN row and no bead. A study that cannot be staffed has no terminal record, because the gate's InsufficientEvidence outcome covers "a wider interval", not a study that never ran.
- **Fix:**
  - In P7 §43, add a TUI/workbench bead for WP-23/WP-33, and make BD-046b, BD-080 and BD-083 depend on it.
  - In P4 §29.9, test the workbench-pane arm of KILL-SURF-ERGO at M3, and add an OPEN row that names an owner and a default for the study's participants.

### R2A-12 · medium · CONFIRMED · GATE-FQ-IFACE-01 has no terminal record at its M3 deadline when no sibling code exists
- **Where:** plan_parts/P7_lead.md:140 (plan:14061), P5A.md:1489 (plan:13075) and P5A.md:1524–1529 (plan:13110).
- **Quote:**
  - "| Seam | GATE-FQ-IFACE-01 at the first milestone after sibling code exists; M3 at the latest, or KILL-FQ-BYREF is reviewed |"
  - "**KILL-FQ-BYREF.** Trigger: sibling ids churn across two revisions after M1."
- **Problem:**
  - The aggregates sibling is a separate project. If its code does not exist by M3, GATE-FQ-IFACE-01 cannot run.
  - KILL-FQ-BYREF's trigger needs two sibling revisions to exist, so it does not fire either.
  - "Is reviewed" is not a terminal record under P7_lead.md:3–7.
  - So M3 cannot exit, on a condition outside the program's control.
- **Fix:** In P5A §35.8, add "no sibling revision with stable ids by M3" to KILL-FQ-BYREF's trigger, with class `MissingAccess` and the same fallback and residual exit. In P7_lead.md:140, change the wording to "or KILL-FQ-BYREF fires".

### R2A-13 · medium · PLAUSIBLE · GATE-TWIN-LANE-01's "about Month 14" assumes twin forecasts from about Month 2, but the beads start them at M1
- **Where:**
  - plan_parts/P5B.md:1193–1199 (plan:12587–12590) and P5B.md:408 (plan:11802);
  - P7_lead.md:139 (plan:14060), P7_lead.md:241 (plan:14163) and P7_lead.md:272 (BD-046c).
- **Quote:**
  - P5B: "Twelve first-print months cannot exist before about Month 14 (IR-27 F23), so the gate cannot be an M2 exit; it is an M3 exit (Month 18)."
  - BD-034: "| Capacity posterior (first pass); twin admission lane started | BD-033, BD-009 | GATE-TWIN-CAP-01 (first pass); the GATE-TWIN-LANE-01 clock running |"
- **Problem:**
  - **The clock runs about 12 months from the first registration.** First prints arrive monthly (RL-CON-01 releases "M+45d / ~75d"). So 12 prospectively scored first prints accrue about 12 months after the twin's first registered forecast. "About Month 14" therefore implies registration near Month 2.
  - **The beads start the twin at M1.** The twin is the M1 capacity posterior (BD-034, under BD-036). That gives about Month 18, which is M3 with no slack. Under KILL-WEDGE-SPLIT it gives about Month 24 (R2A-06).
  - **The short-data case is undefined.** If 12 months are not available at the M3 review, it is unclear whether that is the gate's "underpowered result", which is InsufficientEvidence and terminal, or a gate that never ran, which has no terminal record.
- **Fix:**
  - In P5B §34.9, state the registration date the 12 months count from. State that fewer than 12 scored months at M3 ends InsufficientEvidence, with the scenario-only fallback.
  - In P7, give BD-034 that registration date as its deadline.

### R2A-14 · medium · CONFIRMED · P01 §5.6's package table lands items at M0 that F06 and F07 staged later
- **Where:** plan_parts/P01_lead.md:491–492 (plan:654–655); P7_lead.md:30–31 (plan:13944–13945); P6_lead.md:174.
- **Quote:**
  - Package 1: "… FX-NONINT-01, the all-false status truth table, exact quantity round trips, FX-TWIN-IDENT-01 | M0 |"
  - Package 2: "… GATE-WIRE-LOSSLESS-01, decoded examples, GATE-CRASH-01 | M0–M1 |"
  - §41: "GATE-SEAL-01's FX-NONINT-01, which needs the M1 quality world, at M0 (F06);" and "GATE-WIRE-LOSSLESS-01 through the M2 MCP sidecar at M0 (F07);"
- **Problem:**
  - §5.6 is the build order: RISK-17 says "§5.6's package order sets what is built first".
  - It tells the M0 team to land FX-NONINT-01, an M0 placement that FX-MS-DAG-01 must refuse.
  - It also says GATE-WIRE-LOSSLESS-01 and GATE-CRASH-01 land by M1, but both have M2 and M3 legs: the MCP leg (b), the workbench leg (c) and the pinned-`fa` crash leg (P7_lead.md:135 and 138; BD-087; BD-046b).
- **Fix:** In P01 §5.6:
  - tag FX-NONINT-01 as M1, or move it to package 4;
  - mark GATE-WIRE-LOSSLESS-01 and GATE-CRASH-01 as "M0–M1 legs; later legs at M2–M3".

### R2A-15 · medium · CONFIRMED · No effort figure exists to check M0's 59 gates against, KILL-CORE's trigger depends on one, and the plan does not say what a slip moves
- **Where:**
  - plan_parts/P6_lead.md:174 (plan:13753);
  - P5A.md:481 (plan:10763);
  - P7_lead.md:41–64 and 69–88;
  - P5B.md:514;
  - P7_lead.md:96–98 and 146.
- **Quote:**
  - RISK-17: "M0 now has 59 exit gates (26 before it; 59 after the fresh-eyes staging, IR-27) … so M0 slips or its gates pass on paper | High / medium | … A gate is never waived, so a late gate moves the M0 date."
  - KILL-CORE: "Trigger: reviewing the core closure costs > 10% of M0 engineering or blocks M0 exit."
- **Problem:** As the lens requires, this is raised only from the plan's own numbers.
  - **No capacity figure exists.** The plan states no headcount, agent count, person-weeks or engineering budget for any milestone; `rg` across all the parts finds only CPU-h figures. So the 59 M0 gates cannot be checked against capacity, and the plan itself rates the slip as High likelihood.
  - **KILL-CORE cannot be evaluated.** Its "> 10% of M0 engineering" has no denominator.
  - **M1 is heavier than M0 and has no risk entry.** §41.2 lists 94 distinct gate ids for Months 3–6: 75 new ones, plus 19 later legs of M0 gates. I counted them the same way that reproduces M0's 59. RISK-17 does not cover M1.
  - **The plan does not say what a slip moves.** "A late gate moves the M0 date" does not say whether M1–M4 move too, or whether the calendar anchors stay fixed. Those anchors are:
    - KILL-WEDGE-SPLIT's "Month 4" time-box;
    - GATE-DATA-RHO-01 at Month 3, which is the M0 end date;
    - the Month-18 re-estimation and the Month-24 adjudication, which time KILL-FCST-1;
    - the data clocks counted from Day 1.
- **Fix:** In P6 §39 (RISK-17) or the P7 §41 preamble:
  - state the M0 effort budget that KILL-CORE's 10% refers to, for example in agent-weeks or reviewer hours;
  - state whether milestone dates are fixed on the calendar or move with a slip, and which month anchors stay fixed.

### R2A-16 · low · PLAUSIBLE · BET-DATA-1's "12 witnessed first-print months at M2" disagrees with F23's "not before about Month 14"
- **Where:** plan_parts/P5B.md:523–527 (plan:11917–11921); P5B.md:1196; P01_lead.md:168.
- **Quote:**
  - "otherwise it is decided prospectively from 12 witnessed first-print months at M2 (GPR EM-11)."
  - "Twelve first-print months cannot exist before about Month 14 (IR-27 F23)".
- **Problem:** Both statements concern the same lanes (RL-CON-01/-02) and the same quantity, but give different earliest dates: Month 12 and about Month 14. If F23's bound is general, BET-DATA-1 cannot be decided at M2. If the bound is specific to the twin's start date, the text does not say so. Twelve months at Month 12 also needs forecasts scored from Day 1, with no slack.
- **Fix:** In P5B §33.9, state that BET-DATA-1's 12 months count from the Day-1 tape, and that F23's Month 14 applies to the twin lane only. Otherwise, move the check to M3.

### R2A-17 · low · CONFIRMED · Gaps in exit-bead coverage
- **Where:** plan_parts/P7_lead.md:63 (plan:13983), 223, 242 (plan:14164), 283 (plan:14205) and 15.
- **Quote:**
  - "| Continuous | GATE-SCOPE-01, GATE-CONTRACT-01, GATE-FQ-IFACE-00 |" (this row is in M0's list)
  - "| BD-053 | Quarterly sibling drift record (recurring) | — | GATE-SUB-DRIFT-01 |"
- **Problem:**
  - **GATE-FQ-IFACE-00 has no M0 bead.** It is an M0 exit gate, but only BD-035 closes it. BD-035 is an M1 bead (deps BD-002 and BD-006) and is not an ancestor of BD-017, which depends on "BD-001…BD-016, BD-054…BD-063".
  - **BD-053 is not under any exit bead**, so no milestone review checks the quarterly drift record.
  - **The exit beads all say the same thing.** All five state the same either/or exit, although P7_lead.md:15 says each says which applies.
- **Fix:** In P7 §43:
  - add a bead for the M0 part of GATE-FQ-IFACE-00 (`check-fq-schema`) under BD-017;
  - make each exit review cite BD-053's latest record;
  - state in each exit bead which exit applies.

### R2A-18 · low · CONFIRMED · The WP milestone column disagrees with the staged gates
- **Where:** plan_parts/P7_lead.md:170, 171, 180, 181, 183 and 187 (plan:14091–14108).
- **Quote:**
  - "| WP-15 | Full FC-1: Commercial desk, the Fence, frozen rivals | §19, §22 | `fconc-world`, `fconc-gym::fence` | M2 |"
  - "| WP-16 | FC-2: raw mix, kiln, mill, silo, terminal, SCM | §13–§17 | `fconc-world`, `fconc-solve` | M2 |"
- **Problem:** Several WPs carry one milestone, but their beads close gates at other milestones:
  - WP-05 is M0, but the full seal battery is M1 (BD-064).
  - WP-06 is M0, but it includes entity resolution, whose census is M1, or M2 under KILL-WEDGE-SPLIT.
  - WP-15 is M2, but its Fence gates are M1 (BD-035) and M3.
  - WP-16 is M2, but GATE-KILN-SPECIES-01 is M0 and M1, and GATE-MILL-CAP-01 and GATE-KILN-OA-01 (alias tiers) are M1 (BD-068, BD-065).
  - WP-18 is M2, but GATE-REG-01…03, GATE-REG-05, GATE-CO2-01 and GATE-CO2-02 close in the M1 beads BD-035 and BD-071.
  - WP-22 is M1–M3, but GATE-FQ-IFACE-00 is M0.
- **Fix:** In P7 §42, give each WP the span of milestones its beads cover, for example "M0–M2".

### R2A-19 · low · PLAUSIBLE · Three beads lack dependencies their gates need
- **Where:** plan_parts/P7_lead.md:248 (plan:14170), 295 (plan:14217) and 233 (plan:14155); P2.md:1757–1758 (plan:2462); P2 §12.5 (GATE-CONS-01).
- **Quote:**
  - BD-069: "| Forecast inference and learning; physical genealogy; determinations on submittals | BD-058 | … GATE-GEN-01 (physical), GATE-UU-01 (kernels) …"
  - BD-085: "| fsqlite projection service; conservation over the M1 kernels | BD-017, BD-024 | …, GATE-CONS-01 (kernels) |"
- **Problem:**
  - **BD-069 depends only on BD-058.** But GATE-GEN-01's physical chain runs "in a Micro-Drum-01 day", and GATE-UU-01 runs on the M1 kernels.
  - **BD-085 lacks BD-068.** GATE-CONS-01's M1 stage uses the P3A §14 and P3B §18 kernels, and the kiln kernel comes from BD-068 (GATE-KILN-SPECIES-01, kernels).
  - **BD-026 lacks BD-017a.** BD-026 depends only on BD-025, but GATE-GYM-FOIL-01 selects each control "against its rival slate". BD-017a (GATE-GYM-EXPR-01) compiles the baselines and heuristics in that slate, and it is not an ancestor of BD-026. BD-025's ancestry runs through BD-014, BD-024 and BD-054, and BD-024's through BD-018 and BD-021.
- **Fix:** In P7 §43, add BD-024 and BD-068 to BD-069's deps, BD-068 to BD-085's, and BD-017a to BD-026's.

### R2A-20 · low · CONFIRMED · The M0 deliverable has no M0 gate
- **Where:** plan_parts/P7_lead.md:65 (plan:13985), 86, 219 and 239.
- **Quote:** "**Deliverable.** A fresh agent of any model family can run `fconc doctor`, `fconc robot-docs` and `fconc forecast lanes` from the docs alone."
- **Problem:** The gates that test this are M1. GATE-ROBOT-01 and the CLI part of GATE-AGENT-01 sit in §41.2 (P7_lead.md:86), and BD-013 says "GATE-ROBOT-01 close[s] in BD-032". So the M0 review, BD-017, has no gate that checks the M0 deliverable.
- **Fix:** In P7 §41.1, point the deliverable at an M0 check, such as GATE-ENV-01's M0 example decode plus a `doctor`/`robot-docs` smoke test, or restate it as an M1 deliverable.

---

| Severity | Count | Findings |
|---|---|---|
| critical | 0 | — |
| high | 8 | R2A-01 … R2A-08 (6 CONFIRMED, 2 PLAUSIBLE) |
| medium | 7 | R2A-09 … R2A-15 (6 CONFIRMED, 1 PLAUSIBLE) |
| low | 5 | R2A-16 … R2A-20 (3 CONFIRMED, 2 PLAUSIBLE) |
| **total** | **20** | |
