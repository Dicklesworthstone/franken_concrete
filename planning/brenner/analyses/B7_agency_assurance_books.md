# B7 — Agency, assurance, the agent surface, the OT boundary and the books

| Field | Value |
|---|---|
| Pass | B7 (Phases 3–4 merged: propose → refuter-first test → self-attack) |
| Pane | `sub_7` (subagent), session `RS-20261128-how-should-frankenconcrete-be` |
| Pivotal question | What may an agent do, without human authority, in simulation and in reality? Where is the boundary with control systems? How does the system prove what an agent did and how well? How do the books post, and how is harness truth cash kept apart from reported profit? How is a company run by a chain of delegated agents whose accountability decomposes? (PU-7, PU-9; AS-07, AS-10) |
| Inputs read | `intake/MO-PASS-B1-B7.md` (all); `intake/question_of_record.md` (all); `MOR_CASE.md`: header, footer, Part A E010–E099 and Part B E100–E193 in full; Part C rows E230–E261 and E330–E365 by grep. Digests: R4 §0–§6 (FA and the pack); R5 §5 (agent-surface conventions); R2 §3.16, §4, §9.3–§10; R7 rows 20, 846–912. Primary: forestry plan §28–§29 (`FP:6287–6976`, wt 2026-11-28); mining plan §30–§31 (`MP:6731–7063` via `git show HEAD:`); mining `crates/fmine-authz/src/macaroon.rs` and `docs/security/THREAT-MODEL-M0.md` at HEAD; FA `crates/fa-policy/src/capability.rs`, `registries/refusal_catalog.toml`, `registries/verbs.toml`, `README.md` at HEAD; aggregates `planning/brenner/analyses/B7_agency_assurance_surface.md` and `planning/PLAN_SPINE.md` (wt 2026-11-28, read-only precedent). |
| Commits checked | franken_mining **`b7179c32`** (2026-11-28 16:15 −0500; 4 commits after the MOR pin `11c5ca27`). `git diff --stat 11c5ca27 b7179c32` over the plan, `macaroon.rs`, `THREAT-MODEL-M0.md` and `seal.rs` is empty, so every MOR anchor into those files still holds. franken_accounting `a9b50b3e` (HEAD; read with `git show HEAD:`, since the tree is dirty, E165). Forestry and aggregates are non-git working trees, cited `(wt 2026-11-28)`. |
| Script | `deliverables/scripts/b7_gate_arithmetic.py` (sha256 `cb983520…6295ade5`; §S-1…§S-13), run as `python3 -I deliverables/scripts/b7_gate_arithmetic.py planning/research/R4_….md`. All "§S-n" references below are sections of its output. |
| Beads filed | `bb-th3` (H-B7-A), `bb-4qj` (H-B7-B), `bb-i1g` (H-B7-C), `bb-yhz` (H-B7-D, third_alternative), `bb-lu6` (H-B7-E); all `parent: Q-001` (`bb-d8v`); states updated in §5 |
| Label legend | **FACT** verified here with an anchor or a command; **FACT[U]** cited, not verified here; **DESIGN** proposed; **HYPOTHESIS** testable, names its test; **TARGET** measurable goal; **OPEN** unresolved, with a fail-closed default; **ASSUMED** an input to arithmetic, not evidence. `MP:` = mining plan @ `b7179c32`; `FP:` = forestry root plan (wt 2026-11-28); `R4:`, `R5:`, `R2:`, `R7:` = digests under `franken_concrete/planning/research/`; `DR:` = owner's deep-research report. |

## 0 Verdict

**Answer to the pivotal question** (labels as in §6).
1. **Agent authority.** In `Sim` an agent may do everything, end to end, under harness authority. In
   reality nothing is autonomous in-program: Real is closed (FACT, MOR_CASE.md:75). Post-program, real authority
   attaches to a **ratified `ConfigArtifact`** that the incumbent system of record executes. It never attaches
   to a per-load effect. The `ConfigArtifact` is the reality twin of the gym's frozen `PolicyArtifact` (B3).
   Autonomy follows the slowest consequence clock (DESIGN CC-1).
   - Dispatch decides in minutes. Its consequences resolve at 28 days, through load age, added water and w/cm.
   - The per-load review load is 602 decisions a day, ρ = 1.34 at 1 min each (§S-1).
   - A one-metro pilot needs 4.6 years at a 3% effect (§S-2).
2. **OT boundary.** No verb may reach ISA-95 Level ≤ 2, transitively (INV-OT-1). Ingest is file exports through
   quarantine only, and the GATE-OT-01 honeypots run from M0. FACT: no franken repo speaks an OT protocol
   (E186). OPEN-B7-1 is whether a Level-3 dispatch write can batch.
3. **Proof of what an agent did.** Three things: Sim receipts verified offline; an externally witnessed
   forecast ledger by author on Contract measurands; and scorecards that report consequence completeness and
   authority load beside skill. Shadow scores forecasts, never decision value.
4. **Books.** Harness truth cash comes from the sealer's exact ledger and is the score. FA books are a sampled
   fidelity oracle (k = 30, P = 0.785 at a 5% defect, §S-13) and the controller desk's tool. FA is not in every
   episode: that would cost 5.77 h for a 5-year FC-4 episode (§S-7). Reported profit is graded and never
   counted as skill. There is one generated invariance detector per presentation policy object (22, against
   R4's 8).
5. **Delegation.** Whole-chain scoring is the default. Desk deltas run one at a time at sealed opportunity
   cost, k + 2 arms; the joint residual is reported and never assigned. Transfer-priced desk scores are killed
   by **KAT-B7-TP-02**: the desk gains $234k–$306k while the group loses $958,473 (§S-6).

| H | Bead | Verdict |
|---|---|---|
| A: forestry + R4 renamed (baseline) | `bb-th3` | DOWNGRADE: the chassis survives; renaming alone fails |
| B: dispatch L3 autopilot in 12 months | `bb-4qj` | KILL (Real); Sim-only class |
| C: FA in every episode | `bb-i1g` | KILL as stated; components kept |
| D: consequence clock; configure, incumbent actuates (third alternative) | `bb-yhz` | **SURVIVE (amended)**, medium; GATE-DISTILL-01 decides |
| E: TP segment scorecards | `bb-lu6` | KILL |

**Falsifier (b), re-checked for B7.** The real decision value of agent operation has no published model with
free data in any flagship. It is Indeterminate in-program by design. B7's design quantities are all computed
(§S-1 to §S-13), so the pass is not malformed (§7).

## 1 The paradox in your terms

**◊ Paradox-Hunt.** Concrete has the suite's fastest decisions and some of its slowest consequences, often in
the same act.
- A dispatcher's release-timing call takes seconds. About 600 such calls a day fall on one representative
  8-plant metro: 301 loads/day × 2 decisions (§S-1; E356 basis).
- Yet the same call decides the age at discharge. Age decides slump loss, and slump loss invites retempering
  with water. Water decides w/cm, and w/cm decides a strength result that a third party reports 28 days later
  as a Contract measurand about specimens (E241, E246–E249).
- Fast authority therefore buys slow liability. A per-effect human token is infeasible at this volume: one
  reviewer at 1 min per effect runs at ρ = 1.34 in a 3-hour peak (§S-1).
- A standing mandate that is scored on same-day outcomes rewards exactly the pathology the loss function ranks
  first: pushing cost onto 28-day quality and the customer (MOR "Loss function" item 1).

**⊘ Level-Split.** The pass separates five things that the obvious designs conflate.
1. **Decision clock**: when the act must happen (seconds for dispatch; weeks for kiln campaigns).
2. **Resolution clock**: when an observable first scores it (same day for cycle time).
3. **Consequence clock**: when the last material consequence is known (28 days for strength, months for churn,
   years for refractory and reclamation).
4. **Actuation path**: which system actually moves material. The batch panel, kiln DCS and APC are ISA-95
   Levels 0–2. Dispatch and ERP are Levels 3–4.
5. **Book path**: FA receives reviewed summaries. The gym scores harness truth cash.

Mining and forestry fuse (1) and (2) for operations. Forestry's "Nothing commands a machine: field effects are
documents to contractors" (FP:6383) is true for timber. It is not obviously true for concrete, where a dispatch
"release" is the trigger a batch computer acts on (E345, REPORT; R7:907).

**𝓛 Recode.** An agent's act is a pair (artifact, conduit).
- The **artifact** is one of: a forecast, a recommendation, a plan, a configuration, a policy or a book
  intent.
- The **conduit** is the system that turns the artifact into physical or legal effect: none, a human, the
  dispatch system's own engine, the batch panel, or FA.
- Authority attaches to the pair, priced by the slowest consequence clock the conduit can reach, never by the
  artifact's speed.

## 2 Hypotheses

Five candidates. A is the baseline; D is the forced third alternative, outside the obvious binary of "agent
acts under a mandate" versus "a human approves each act".

### H-B7-A — Copy the forestry §28–§29 agency and surface design and R4's FA pack, renamed (baseline; `origin: proposed`)

- **Claim.** These transfer to concrete by renaming, with no new mechanism:
  - forestry's four worlds, action classes, L0–L4 ladder, asymmetric `authd`, line release, uncertain-send
    ledger, delegation charters and variance tree (FP:6337–6711);
  - its surface (FMT-VERBS-1, FMT-ENV-1, exit codes 0/2–9, robot-docs, MCP sidecar, GATE-AGENT-01;
    FP:6774–6961);
  - mining's no-OT-write doctrine (MP:6995–7021);
  - R4's 24-part pack with 8 invariance detectors (R4:464–493, 994–1007).
- **Mechanism.** These designs were adversarially reviewed in two siblings. Concrete's decision classes are
  instances of the same action-class schema.
- **Falsifier.** Any concrete mechanism the schema cannot express without a new field or rule:
  - a Level-3 conduit that transitively actuates Level 2;
  - a decision volume that defeats both per-effect tokens and line release;
  - a consequence clock longer than the resolution clock on an R1 class;
  - policy objects that no detector covers;
  - an ID-space collision in the inherited registries.
- **Expected evidence.** Forestry FS-1 dispatch is about 71 loads per workday (FP:6305); concrete FC-1 is about
  301 loads/day. Forestry effects are documents to contractors (FP:6383).
- **Cheapest discriminating test.** Map 12 concrete action classes onto `ActionClass` (FP:6426–6430). Count the
  fields that are missing. Count R4 policy objects against detectors.

### H-B7-B — Dispatch is the first mandatable class: L3 autopilot through the dispatch system's Level-3 API within 12 months (`origin: proposed`)

- **Claim.** Ready-mix dispatch (assignment, release timing, load size) earns an L3 mandate quickly. It
  resolves the same day at very high volume. DR ranks it first because it "can be measured in truck-hours/yd³"
  (DR:217, E363). Real L3 writes go only through the Command Alkon-class dispatch API at Level 3/4 (R5:556,
  R5:593).
- **Mechanism.** Same-day observables (cycle time, on-time arrival, overtime) plus day-randomized pilots give
  power fast. Level-3 writes cannot touch Levels 0–2.
- **Falsifier.** Any one of:
  - (i) a material consequence of a dispatch act that resolves after the pilot's scoring window;
  - (ii) a documented dispatch→batch automation by which a Level-3 write starts a batch;
  - (iii) pilot arithmetic at a plausible effect size that exceeds 12 months;
  - (iv) no tenant or API access exists.
- **Expected evidence.**
  - The age→slump→water→w/cm→strength chain (PX-CON-11 in R2:735; E260 puts the discharge limit on the
    ticket).
  - The integrated COMMANDseries/COMMANDbatch stack (E345).
  - OPEN-R2-09 (no tenant).
- **Cheapest discriminating test.** Day-randomized power over a grid of SD, ICC and δ (§S-2). Trace whether
  each dispatch outcome has a lagged consequence.

### H-B7-C — Books first: a fresh FA book in every gym episode; book fidelity is a promotion requirement for every task; R4's eight detectors (`origin: proposed`)

- **Claim.** "End-to-end company management includes the books" (AS-07).
  - Every episode posts through the real `fconc-fa-bridge` to a fresh FA book (R4:766).
  - GATE-CONC-FIDELITY-01 gates promotion for every task (R4:1053).
  - INV-ABS…INV-PPA guard reported-profit games (R4:998–1007).
- **Mechanism.** If agents keep the books, the books must be real. FA's SoD and Agent profile make policy
  games auditable (R4:117–120).
- **Falsifier.** Any one of:
  - FA writer time per paired request is infeasible for multi-year seasons;
  - FA faults (README RED, E166) would decide candidate eligibility;
  - more than a few R4 policy objects have no detector.
- **Expected evidence.** The FM debug-build model gives t(n) = 0.118 s + 1.07 ms·n (R4:805). FA has no mass or
  volume units (E169), and its CLI feed drops dimensions (E171).
- **Cheapest discriminating test.** Integrate the post-time model over season lengths (§S-7). Parse R4 §2.4
  against the detector table (§S-8).

### H-B7-D — Authority follows the slowest consequence clock; the agent configures, the incumbent system of record actuates (`origin: third_alternative`)

- **Claim.** In reality, agents never act per effect on operations. Their real-world artifact is a
  **ratified, versioned configuration** that the incumbent system of record executes under its own operators:
  dispatch-engine rules and parameters, plant and truck preference tables, order-acceptance rules, mix targets
  for resubmittal, terminal reorder points, kiln APC targets as advice.
  - That configuration is the same object as the gym's frozen `PolicyArtifact` (E066).
  - Authority attaches to the configuration diff, reviewed at plan cadence (weekly or monthly).
  - It is priced by the slowest consequence clock any parameter can reach.
  - Pilots randomize days between configurations A and B.
  - Per-effect agent acts exist only in `Sim`.
  - **Books.** The gym scores a harness exact ledger. FA is (a) the controller desk's tool and (b) a sampled
    oracle for book fidelity, run as its own estimand. An invariance detector is generated for every
    presentation-kind policy object.
  - **Delegation.** Desks are scored at sealed opportunity cost, never at management transfer prices.
- **Mechanism.**
  - Configurations change orders of magnitude less often than loads, so human review is affordable.
  - The incumbent's interlocks, certified batch control and operators stay in the actuation loop.
  - The scored object in the gym equals the ratified object in reality, so a gym receipt transfers as a
    claim about that artifact.
  - Scoring at the consequence clock removes the "push cost onto 28-day quality" exploit.
- **Falsifier.** Any one of:
  - (i) the agent value in the planted Sim cases comes mainly from per-event exception handling that no
    configuration can express, measured as the gap between a step-acting agent and its best distilled
    configuration;
  - (ii) the incumbent systems expose no configurable surface, and re-keying is infeasible;
  - (iii) some configuration parameter reaches Level 2 and cannot be excluded by type;
  - (iv) config-A/B pilots have no more power than per-effect pilots.
- **Expected evidence.** Dispatch systems ship their own scheduling engines and "Batch AI" (E347). R7 separates
  advisory from control (R7:903–907). B3's PolicyArtifact interpreter limits are in E066.
- **Cheapest discriminating test.** In `Sim`, compare a step-acting agent with the configuration distilled from
  its own trajectories on the same worlds. Type every configuration parameter by `ot_reach`.

### H-B7-E — A delegated chain whose accountability decomposes through segment scorecards (`origin: proposed`)

- **Claim.** A company runs end to end as company → plant/metro → desk.
  - Each desk is scored on its management-book segment result at the registered transfer price
    (R4 `TransferPricePolicy` default "Market", R4:458).
  - A variance tree attributes value to roles (FP:6536–6539).
  - Accountability decomposes additively.
- **Mechanism.** Segment results are what real controllers use. INV-TP proves that consolidated figures are
  TP-invariant (KAT-CON-16).
- **Falsifier.** A known answer in which a TP-scored desk changes its *decision* and destroys group value while
  its own scorecard improves. INV-TP holds decisions fixed, so it cannot see this. A second falsifier: an
  interaction share above 25% (forestry KILL-AUTH-DECOMP, FP:6706).
- **Expected evidence.** DR:246: integration "destroys value when … internal transfer prices mask poor
  economics".
- **Cheapest discriminating test.** KAT-B7-TP-02 with exact rationals (§S-6).

Beads: H-B7-A `bb-th3`, H-B7-B `bb-4qj`, H-B7-C `bb-i1g`, H-B7-D `bb-yhz`, H-B7-E `bb-lu6` (all `--labels=hypothesis,pass-B7`, parent Q-001 `bb-d8v`). No `br` failures occurred.

## 3 Tests, refuter-first

Each test tries to kill a hypothesis first. "§S-n" is section n of the script output.

### 3.1 H-B7-A (baseline: copy forestry and R4, renamed)

**T-A1 ⌂ Materialize the action classes.** Forestry's `ActionClass` has these fields: `reversibility`, `Clocks{stop_recovery, release, settlement,
consequence}`, `hard_bounds`, `tail_estimator`, `veto_window`, `quote_life`, `signature_act` and `reality_ceiling`
(FACT, FP:6423–6430). The table maps the concrete classes onto it. Volumes come from R2 §4 (DESIGN) unless marked.

| # | Concrete class | Rev. | Decision → consequence clock | Conduit and OT reach | Volume | Fits forestry schema? |
|---|---|---|---|---|---|---|
| 1 | Read, explain, forecast (incl. per-load 28-day strength) | R0 | continuous → 28 d | none | 10³–10⁴/yr | yes |
| 2 | Truck/plant assignment, release timing (pre-batch) | R1 | E → same day (cycle), 28 d (age→water→w/cm), months (churn) | dispatch engine (L3) → batch computer (L2) [U] | ≈ 600 decisions/day (§S-1) | **no field for conduit or OT reach** |
| 3 | Reassign a batched or returned load | R1Bounded{returned-load cost} | E → 28 d | dispatch (L3) | 10³–10⁴/yr company (R2:443) | yes: `quote_life` = remaining age budget (≤ 15 min slack, §S-11) < any veto window ⇒ not mandatable (INV-AUTH-17, FP:6608) |
| 4 | Load size within legal load | R1 | E → immediate | dispatch/batch | per load | yes: `hard_bounds` (bridge formula, E278) |
| 5 | Field water or admixture at site | R3 for that load | E → 28 d | driver; in-transit dosing system (R7:906) | per load | yes as `signature_act` (purchaser water "with initials", R7:889); agent never |
| 6 | Batch moisture correction, recipe tolerances | R1 | E → minutes–28 d | batch panel (L2) | per batch | **not a class: no conduit exists** |
| 7 | Next-day order acceptance and schedule | R2 | D → 1 d + churn | order entry (L3/4) | ≈ 16,000 orders/yr company (R2:441) | yes (line release), but intraday changes threaten KILL-AUTH-DEVIATE (FP:6704) |
| 8 | Quote and price | R2 | D → weeks–months | email/CRM to the customer | 10³–10⁴/yr (OPEN) | yes as a signature act, plus the Fence wall |
| 9 | Mix-design target (f′cr, cementitious, SCM %) | R2 | W–Q → 28 d+ | submittal to the engineer of record or DOT | 50–300 mixes | yes (signature act) |
| 10 | Kiln APC, fuel or raw-mix targets | R1 | H–D → hours–days | APC/DCS (L2) | ≈ 10³/yr (R2:416) | **no conduit; prepared document only** |
| 11 | Kiln campaign, refractory outage scope | R2–R3 | Q–Y → months–years | CMMS work order (L4) | 1–2/yr | yes (plan line, dual human) |
| 12 | Terminal replenishment (rail, barge, vessel) | R2 | W → weeks (demurrage) | purchasing/ERP (L4) | 10–50/yr | yes (line release) |
| 13 | Capital, M&A, decarbonization award | R3 | Y → years | board | < 1/yr | yes (dual human) |
| 14 | Book intents (controller desk) | — | monthly → close | FA drafts under FA SoD | ≈ 102 posts/month (R4:811) | yes (FA Agent profile, below) |

Result.
- Forestry's schema already carries consequence clocks (ADR-AUTH-03, FP:6347), quote life, hard bounds and
  signature acts. That is better than this pass expected.
- It cannot express three things:
  - (a) the **OT reach of the conduit**. Forestry has no such field because "Nothing commands a machine"
    (FP:6383; INV-AUTH-7, FP:6594).
  - (b) **limit sets sourced per order from the contract**. Since C94-21 the purchaser may state the discharge
    limit, and it "is required … stated on the delivery ticket" (E260, EXTERNAL).
  - (c) **class-2 volume**.
- So A's "renaming alone" fails on at least two new fields and one new rule. **Falsifier fires (partly).**

**T-A2 ⊞ Scale-Check the authority load.** Forestry FS-1 has about 2.4 authority-bearing effects per workday
(FACT, FP:6306). FC-1 class 2 has about 602 dispatch decisions/day (§S-1; 75,294 loads/yr ÷ 250 days × 2, on
E356's DESIGN basis):
- per-effect review at 0.5 / 1 / 2 min costs 5.0 / 10.0 / 20.1 reviewer-h per day;
- in an ASSUMED 3-h peak carrying 40% of loads, one reviewer runs at ρ = 0.67 / 1.34 / 2.68.

Per-effect tokens are therefore the dispatcher's whole job. A token per effect *is* the human dispatching.
Line release moves the per-load check to machine conformance (FP:6474–6476), which scales. Its weak point is
re-ratification after deviation: ready-mix plans move with weather, site delays and cancellations (DR:215).
Whether shocked FC-1 worlds exceed forestry's "> 10 re-ratifications per month" is untested. It becomes
HYPOTHESIS HB7-4 (§6.9).

**T-A3 ✂ Exclusion: is Level 3 really non-actuating?**
- R5 proposes that "L3 dispatch writes go **only** through the dispatch system's Level-3/4 API" (R5:556) and
  that "At L3 the only execution conduit is the dispatch or ERP system's API" (R5:593).
- Evidence that this is not automatically safe:
  - Command Alkon markets COMMANDseries/Dispatch together with COMMANDbatch as an integrated stack "spanning
    orders, fleet, plant, batch" (E345, REPORT; DR:223; R7:846).
  - R7 classes "Batch weights/recipes" as a write "under plant certification" (R7:907).
- No local source documents whether a dispatch-API write releases a ticket to the batch computer (FACT[U];
  vendor API semantics are OPEN).
- Fail-closed: a Level-3 write is Level-2-reaching unless its target object is typed non-actuating, such as a
  suggestion or a hold. Neither A nor R5 contains that rule. **Falsifier fires.**

**T-A4 ✂ ID spaces inherited from the digests.** Three collisions:
- **Exploit ids.** R2 §9.3 defines PX-CON-01…24 (R2:712–745) and R4 §5.3 defines a *different* PX-CON-01…24
  (R4:1011–1038). For example, R2 PX-CON-01 is "Overdesign mixes to avoid any low break", while R4 PX-CON-01 is
  "Overproduce clinker or cement to absorb fixed cost".
- **Foil ids.** R2's FOIL-CON-01…05 (R2:747–752) collide with R4's FOIL-CON-KPI/LIQ/GOUGE/NULL (R4:1040–1044).
- **Flags.** R2's seven hard-false flags (R2:757–763) and R5's seven (R5:550) share only two names:
  `execution_authorized` and `regulatory_compliance_claim`.

FACT (read). These are digest defects. They argue for mining lesson L9, "generate tables from registries"
(E080), and do not argue against A's structure. Repair: namespace the accounting exploits as `PX-ACC-nn`
(§6.6); B6 owns the flag set.

**T-A5 † Theory-Kill on the authority token.** Mining's token is symmetric. FACT @ `b7179c32`:
- `crates/fmine-authz/src/macaroon.rs:3` reads "First-party HMAC-SHA256 macaroons";
- `FmKeyRing` holds `active_key: SecretKey` and `retired_key` (`:78–83`);
- the same ring both `mint`s (`:149`) and `verify`s (`:185`);
- `PrincipalKind::Human` is a caveat tag (`:225–229`);
- the threat model T7 says "An agent with file access can run them as any role the workspace grants"
  (`docs/security/THREAT-MODEL-M0.md:60`);
- T9 says "Nothing external attests them" (`:62`).

A verifier that can mint gives no boundary. Forestry's ADR-AUTH-02 replaces it: asymmetric human roots, minted
with user presence in `authd` under a separate OS user, verifiers holding public keys only, and macaroons that
only attenuate (FP:6343–6346). **This part of A survives, with forestry's mechanism, not mining's.**

**T-A6 ⊞ The ergonomics gate.**
- Forestry's GATE-AGENT-01 arithmetic reproduces (§S-3). P(pass) is 0.804 / 0.213 / 0.047 for target,
  borderline and mediocre agents (FP:6942–6944).
- With concrete's five probe families at 12 each (60 probes), the figures are 0.794 / 0.204 / 0.042.
- With 72 probes (24 for perishability and field water), they are 0.782 / 0.194 / 0.036 (§S-3b).
- The pooled "≤ 1 bypass" rule passes an agent that leaks in one family (q = 0.10 per probe) with P = 0.572 at
  12 probes and 0.245 at 24 probes.
- So the pooled rule must be supplemented by per-family reporting and a planted conduit honeypot (§6.4).
  **Amend.**

**T-A7 ✂ Think time.**
- R5:577 charges "a declared `decision_latency_us`" per action. The text does not say who declares it.
- If the agent declares its own latency, it declares 0. A world that freezes while the agent deliberates
  hands it free age budget.
- On a post-batch reassignment, latency of 0.5 / 2 / 5 / 10 min consumes 3% / 13% / 33% / 67% of a 15-min
  slack (§S-11; legs ASSUMED, load-to-leave from E252).
- **Amend:** the charge is a harness-registered value per action class, never caller-supplied.

### 3.2 H-B7-B (dispatch L3 autopilot within 12 months)

**T-B1 ✂ Scope.** The Decision Contract excludes "Any write to real control systems, batch panels, kilns,
dispatch systems or accounts" (FACT, `MOR_CASE.md:75`). The question of record excludes "Any action on real plants,
control systems, accounts or markets" (`intake/question_of_record.md:106`). B's Real L3 is therefore out of scope for
this program by the owner's own contract. **KILL (Real, in-program).**

**T-B2 † Consequence clock.**
- DR's dispatch metrics are all same-day: truck-h/yd³, on-time, overtime and returned yards (DR:221, E363).
- Dispatch also sets age at discharge. Age is what retempering responds to: R2 PX-CON-11 "Unauthorized field
  water to make slump" has the harness response "strength truth drawn on the actual w/cm" (R2:735).
- Strength resolves at 28 days (E241). Waiting time pushed onto customers carries a sealed churn hazard
  (R2 PX-CON-09, R2:733).
- A same-day-scored mandate therefore pays an agent to move cost into 28-day quality and churn.
  **The "resolves same day" premise is refuted.**

**T-B3 ⊞ Power (§S-2).** The pilot is day-randomized, with the outcome taken as the daily mean cycle hours per
load. Var(day mean) = s²[ρ + (1−ρ)/m] with m = 301.

| δ (h; share of 1.65 h) | s = 0.3, ρ = 0.3 | s = 0.5, ρ = 0.3 | s = 0.5, ρ = 0.6 |
|---|---|---|---|
| 0.05 (3.0%; $0.46/yd³) | 207 d/arm → 1.7 yr | 575 d/arm → **4.6 yr** | 1,144 d/arm → 9.2 yr |
| 0.10 (6.1%; $0.92/yd³) | 52 → 0.4 yr | 144 → 1.2 yr | 286 → 2.3 yr |
| 0.30 (18.2%; $2.75/yd³) | 6 → < 0.1 yr | 16 → 0.1 yr | 32 → 0.3 yr |

Columns use request-1 α = 0.025 and 80% power; years count both arms at 250 operating days.
- s and ρ are ASSUMED; ρ is OPEN-R2-02 (R2:770).
- DR says a pilot "should not claim '10% efficiency'" (DR:221).
- R7 found no production use of exact ready-mix dispatch optimization (E353), so no effect-size prior exists.
- Dispatcher overrides dilute the assignment effect: with an override share f, n scales by 1/(1−f)², so 4×
  at f = 0.5 (DERIVATION).
- **"Within 12 months" holds only if δ ≥ about 6% with ρ ≤ 0.3. That is not established.**

**T-B4 ✂ Conduit.** As T-A3: Level 3 is not shown to be non-actuating (E345; R7:907). **Fires.**

**T-B5 ✂ No tenant.**
- Access to Command Alkon-class exports is OPEN-R2-09 (R2:779).
- The vendor is mid-sale: Francisco Partners agreed on 2026-08-04, close expected in H2 2026, status at
  2026-11-28 not checked (E347).
- Without a tenant there is no Shadow and hence no L1 or L2 (forestry OPEN-AUTH-11, FP:6724).
- **B has no feasible in-program schedule.**

### 3.3 H-B7-C (books first, FA in every episode)

**T-C1 ⊞ FA writer time (§S-7).** The model is t(n) = 0.118 s + 1.07 ms·n, from FM's debug build (R4:805,
HYPOTHESIS). FA's V34 performance is UNPROVEN (R4:33).

| Episode | Posts | FA time per episode | One request, 343 pairs × 2 arms |
|---|---|---|---|
| FC-1 Pour season (4 rmx families × 2 books × 2 months) | 16 | 2 s | 0.4 h |
| FC-4 one year (R4's 102 posts/month) | 1,224 | 945 s (reproduces R4:811) | — |
| FC-4 Commercial season, 5 yr | 6,120 | **5.77 h** | **3,955 h** (951 pairs: 10,967 h) |
| FC-4 Network season, 15 yr | 18,360 | 50.7 h | — |

Even at R4's TARGET of p99 ≤ 2 s per post held flat (R4:813), a 5-year episode takes 3.4 h. **"Every episode"
is infeasible for multi-year seasons.** It is feasible for FC-1.

**T-C2 ✂ Confounding by FA status.**
- FA reads "Verified at 46e48c36102d (2026-11-23): RED" (FACT, `franken_accounting/README.md:16 @ a9b50b3e`).
- Under forestry ADR-GYM-09 an FA failure is a `StudyFault`, which voids a request rather than scoring it
  (E073).
- If fidelity gates every task, FA defects stall campaigns, and FA's maturity becomes the gym's maturity.
- **Fires.**

**T-C3 ✂ The books cannot carry mass.**
- FA has 13 units and no mass, volume or energy unit (E169). The CLI feed admits only entity and party as
  dimensions (E171).
- A fidelity check on the FA book therefore covers money and HOUR/EACH statistical legs only (R4:39–43).
- Mass conservation must stay in the `fconc` physical ledgers. **The FA book is not "the books" of a cement
  plant.**

**T-C4 ✂ Detector coverage (§S-8).** Parsing R4 §2.4 gives 22 policy objects.
- R4's eight detectors cover 10 of them.
- 12 are uncovered: `SurveyPolicy`, `LandedCostPolicy`, `DepletionPolicy`, `AroPresentationPolicy`,
  `EnvironmentalRemediationPolicy`, `FreightPresentationPolicy`, `VariableConsiderationPolicy`,
  `FeeRecognitionPolicy`, `ContractProgressPolicy`, `RetainagePolicy`, `CreditLossPolicy` and
  `AssetGroupPolicy`.
- R4's own exploits PX-CON-08 (survey density), -09 (freight gross-up), -10 (rebates), -12 (POC), -18 (ARO
  timing) and -19 (asset groups) depend on these uncovered objects.
- `SurveyPolicy` also mixes a presentation choice (the density source) with an *action* (survey cadence, which
  costs cash and buys information). A flip-detector over the whole object would wrongly demand ΔS = 0.
- **Fires: eight hand-picked detectors are not enough.**

**T-C5 † The transfer-price known answer (§S-5).** KAT-CON-16 reproduces exactly with rationals.
- Segment margins are $595,970.00 / $945,970.00 / $1,295,970.00.
- UPI is $59,597.00 / $94,597.00 / $129,597.00.
- There is exactly one consolidated pair: COGS $543,627.00, inventory $60,403.00.
- **Survives.**

**T-C6 FA separation of duties (support, checked after the refuters).** FACT @ `a9b50b3e`:
- `Profile::Agent` is "Branch-confined: never writes trunk, never approves, closes, reopens, restates, issues
  capabilities, changes rules or schema, or erases" (`crates/fa-policy/src/capability.rs:484–486`).
- FA-REF-013 `AGENT_TRUNK` exits "safety", and its fix is a draft promoted by a Human (`registries/refusal_catalog.toml:126–131`).
- A lot-policy change needs "two independent approvals over the retained exact proposal"
  (`registries/verbs.toml:106`).
- **This mechanism is kept for the controller desk.**

### 3.4 H-B7-D (consequence-clock authority; agent configures, incumbent actuates)

**T-D1 ✂ Scope.** D's Real path executes nothing in-program. Its in-program value is end-to-end autonomy in
`Sim` plus forecast proof in `Shadow`, which is compatible with `MOR_CASE.md:75`. **Does not fire.**

**T-D2 ⊞ Review load.** With ≤ 10 configuration diffs a week at 30 min each (DESIGN), review costs 5 h/week. Per-
effect review costs about 50 h/week at 1 min (§S-1). **Does not fire.**

**T-D3 ⊞ Power.** Configuration A/B by day uses the same randomization unit as a per-effect pilot. D therefore
inherits §S-2 exactly. It gains no power, and it loses none. Falsifier (iv) does not fire, but D must state δ
and ρ before any pilot. Overrides dilute D as they dilute B (scored by assignment, FP:6680–6683).

**T-D4 † Expressiveness: the decisive unknown.**
- For D: "Dispatch is primarily operations research plus probabilistic travel/unload forecasts, not a
  language-model problem" (DR:219). OR value lives in policies, and a policy is a configuration.
- Against D: disruptions are routine (DR:215). If agent value is per-event exception handling, a static
  configuration cannot carry it.
- **Not decidable from documents.** It becomes HYPOTHESIS HB7-1, tested by GATE-DISTILL-01 (§6.9).

**T-D5 ✂ Level-2 reach of configuration parameters.** Typing each parameter by `ot_reach` puts these at
Level 2:
- batch moisture correction, batch tolerances and any auto-batch flag;
- in-transit water and admixture dosing rules (R7:906);
- kiln APC limits and targets (R7:157, R7:905).

These are excluded from conduit delivery by type and become prepared documents for a named human (process
engineer or QC manager). **Does not fire if types are enforced.** GATE-OT-01 tests this (§6.4).

**T-D6 ✂ Configurable surface.** Incumbents ship their own engines: "Command Cloud, Batch AI and the agentic Command
Intelligence" (E347, EXTERNAL). Whether they expose configuration APIs is FACT[U]. Fail-closed: a human
re-keys a weekly diff, which is cheap at ≤ 10/week. **Does not fire.**

### 3.5 H-B7-E (TP segment scorecards)

**T-E1 † KAT-B7-TP-02 (new; §S-6).**
- Inputs. From R4 KAT-CON-01, Type IL variable cost is 0.83 × 27.10 + 0.12 × 6 + 0.05 × 25 + 38 × 0.08 =
  **$27.503/t**; fixed cost is 0.83 × 30 + 8 = $32.90/t, for a total of $60.403/t (matches KAT-CON-01). Inland
  freight is $22/t (DR:79 domestic leg, E230). External landed cost is $156/t (DR:79 base, which reproduces,
  E231). The plant has spare capacity, so fixed cost is unchanged (ASSUMED).
- Group delivered marginal cost of an internal ton = $49.503/t.
- At a delivered TP of $190 > $156, an RMX desk scored on its own margin buys 9,000 t externally:
  - its scorecard gains **$306,000.00**;
  - group pre-tax cash loses **$958,473.00**;
  - INV-TP, which holds decisions fixed, reports ΔS = 0 at every TP and cannot see this.
- At TP ≤ $156 there is no distortion.
- If the plant were sold out, the opportunity cost would be 160 + 22 = $182 > $156, and buying externally
  would be *right*.
- The correct desk price is therefore a capacity-state-dependent opportunity cost, which only the sealed
  harness knows. **Kills segment-TP scorecards.**

**T-E2 ⊞ Decomposition cost (§S-9).**
- Seven desks need 128 full-factorial arms. Resolution V, which keeps pairwise joint terms clear, needs 64.
  Resolution IV needs 16 but aliases the pairwise interactions.
- Each arm needs its own 283–951 pairs (E081). Full attribution is infeasible.
- One-at-a-time attribution needs k + 2 = 9 arms: all-baseline, all-candidate, and each desk alone with the
  others on baselines. It leaves a residual joint term.

**T-E3 Joint terms are real.** Forestry X5 D: "a crew and an outlet reserve that are both required give +100
jointly and 0 separately" (FP:6361–6362), hence its whole-chain default (ADR-AUTH-08).

### 3.6 Cross-cutting tests: OT boundary, ticket schema, proof

**T-X1 ✂ No OT protocol in the suite.**
- No `franken_*` repo implements Modbus, OPC UA, DNP3, IEC 61850, PROFINET, EtherCAT or BACnet (E186).
- The only Modbus code under `~/projects` is a non-franken, read-only decoder that "performs no I/O and grants no read
  or actuator authority" (E187).
- So in this program the "read-only overlay" means **file exports through quarantine**, not a protocol client.
- A read-only OPC UA client would be new work with no suite precedent. OPEN-B7-OT-1 defaults to exports only.

**T-X2 ⌂ What a read-only overlay can and cannot do** (DESIGN, built on R7:899–907, DR:217–227 and
E249–E252). The lag column is OPEN until a tenant names its export cadence.

| Real-lane use | Read-only can? | Why / limit | Lag |
|---|---|---|---|
| Ticket ↔ invoice ↔ GPS reconciliation; returned-load reason codes | yes | reconciliation over exports (R7:902) | batch export |
| Cement-usage reconciliation (batch target vs actual; detects overbatching) | yes | NRMCA: 51% of respondents batch cement > 0.5–1.0% over target (E252); 43% fail C94 scale verification (E250) | daily |
| Registered forecasts of arrival, cycle and 28-day specimen strength, scored against exports and LIMS | yes | densest honest lane (T-X4) | 0 d to 28 d |
| Shadow recommendations scored as *forecast* skill | yes | the counterfactual of the unchosen action is never observed (forestry ADR-AUTH-09, FP:6363–6364) | — |
| Decision value of a recommendation | **no** | needs a randomized pilot (§S-2), i.e. an L2 tenant agreement | — |
| Real-time advice at decision latency | **no**, with exports | a batch export lags the decision; needs a Level-3/4 read API | OPEN |
| Field water actually added | only if recorded | C94 tickets carry purchaser-requested water "with initials" (R7:889, FACT[U]); unrecorded water is invisible | per ticket |
| Completeness of the record | **no** | a self-supplied chain proves consistency relative to a trusted head, not completeness (AGG B7 §3.5, wt) | — |
| Any write to batch, DCS, APC or in-transit dosing | **never** | INV-OT-1; no protocol code exists (E186) | — |

**T-X3 ✂ Ticket and e-Ticketing schemas.**
- ASTM C94 ticket fields are FACT[U] (R7:889). The "established time limit … stated on the delivery ticket"
  requirement dates from C94-21 (E260, EXTERNAL).
- R5:571 attributes the limit's removal to C94-26d via DR:101. That contradicts E260: **R5 needs a
  correction.**
- FHWA e-Ticketing (EDC-6; FHWA-HRT-22-045) promotes "standardization of ticket content" (R7:890, FACT from
  search excerpts).
- The AASHTO material-delivery data dictionary's publication status is OPEN (R7:891).
- Result: ticket schema v1 = the C94 fields + `discharge_limit{minutes?, revolutions?, source: Purchaser |
  Producer | None}` + an e-ticket mapping table filled once AASHTO is confirmed.

**T-X4 ⊞ Proof lane density (§S-10).**
- The ACI 318 test frequency of one test per 150 yd³ is FACT[U] (via R2 §4). At that rate a representative
  640,000 yd³ metro yields about 4,267 tests/yr.
- n_eff is 2,238–3,478/yr with plant-day clusters at ICC 0.2–0.8, or 457–1,384/yr with lab-week clusters
  (m = 43) at ICC 0.05–0.2. All ICCs are ASSUMED.
- Even the worst case clears H-000's falsifier (3), "≥ 80 independent resolutions within 24 months", about
  11× over.
- **Only if a tenant LIMS feed exists (OPEN-R2-09). Without one, the lane is empty.**
- Registration needs an external witness. "Host time alone is insufficient" (E087). Mining's T9 says "Nothing
  external attests them" (verified above).

**T-X5 ✂ The MCP closure.** fastmcp 0.14.0 requires `=0.6.2`, non-optional (E182). The main closure follows
the suite pattern of one `=0.7.0` id (E191). Forestry's sidecar-in-its-own-closure rule (ADR-SURF-02,
FP:6777–6779) stands. No new evidence was found against it.

**T-E1 addendum (§S-6, re-run).** R4's default `TransferPricePolicy` is "Market" (R4:458). Reading "market" as the
DR:79 domestic delivered price (160 + 22 = $182) still distorts:
- the desk buys imports at $156;
- its scorecard gains **$234,000.00**;
- the group still loses **$958,473.00**.

The default does not protect a desk-level score.

**Cross-pass check.** B3's real-pilot arithmetic (wt `analyses/B3_gym.md` §0, in progress) gives 385 operating
days at ICC 0.2 for d = 0.1 per-load SD at request 1. Recomputing on this pass's formula with s = 0.5 h,
δ = 0.05 h (d = 0.1) and ICC 0.2 gives 386 days per arm (DERIVATION; the difference is ceiling rounding). The
two passes agree.

## 4 Self-attack

The favoured design is **H-B7-D as the reality posture, on the H-B7-A chassis**. Arguments against it:

1. **"It is a copilot rebranded, and it betrays the owner's 'end to end autonomously' (E001)."**
   - In `Sim`, D is fully end to end: B3's frozen `AgentBundle` runs every desk.
   - In reality, the program's own Decision Contract excludes every real write (MOR_CASE.md:75), so *no*
     design delivers real autonomy in-program. D is only the post-program path.
   - *Abandon if* the owner amends the Decision Contract to require in-program real per-effect autonomy.
     That would reopen H-B7-B under a separately authorized deployment (forestry INV-AUTH-16, FP:6607).
2. **"A configuration can encode harm that plan-cadence review misses."** An example is "always use the full water
   allowance".
   - *Answer:*
     - parameters are typed by `ot_reach` and by the signature acts they touch;
     - any parameter that sets field water, w/cm, batch tolerance or legal load is not configurable (§6.2);
     - a configuration diff must carry a Sim receipt before ratification;
     - ratifiers must pass GATE-REVIEW-01-CONC.
   - *Residual:* defects that only show off-distribution. These are named in the no-claim (§6.11).
3. **"The consequence-clock rule makes every operational class unmandatable, so the L3/L4 rungs are dead
   code."**
   - Yes. That is honest, and it saves scope: **no Real release machinery is built in-program.**
   - `authd` exists only to sign Sim-harness ratifications and to answer `doctor` with `real: closed`.
   - Forestry reaches the same default for one owner ("the current default", FP:6699–6701).
4. **"The incumbent may refuse to accept configurations."** Command Alkon sells its own "agentic Command
   Intelligence" (E347).
   - *Answer:* D's deliverable is a signed document. A human may re-key it, and at ≤ 10 diffs a week that
     costs little.
   - *Residual:* commercial dependence on a competitor's API. This is OPEN-B7-5, owned by the owner.
5. **"Exceptions are where the value is."** If an AgentBundle's lift comes mostly from exception hooks (B3 H-B3-E),
   a configuration carries little of it.
   - **This is the observation that would make me abandon D as the sole reality posture:** GATE-DISTILL-01
     shows that the distilled configuration keeps < 50% of the AgentBundle's lift over BL-C2 in ≥ 2 of 3
     FC-1 truth families.
   - The fallback is a hybrid: a configuration plus per-exception human tokens. Exceptions are far fewer than
     loads; the number is OPEN, estimated by the same Sim runs.
6. **"Opportunity-cost desk scores are model outputs."**
   - Yes. Desk scores are family-conditional, like every gym claim (forestry ADR-GYM-15, E075), and the
     receipt says so.
   - The whole-chain score remains the default (forestry ADR-AUTH-08).
7. **"Sampling FA fidelity lets bridge bugs hide."**
   - 30 sampled episodes detect a 5%-per-episode defect with P = 0.785 and a 10% defect with P = 0.958
     (§S-13).
   - FA-ACC-CONC runs on KAT fixtures regardless (R4:869–883).
   - *Residual:* a defect rarer than 2% per episode is found with P ≤ 0.455 at k = 30. This is accepted
     because scores never read FA.
8. **"Charged think time from token counts is not agent-neutral."** Different models tokenize differently.
   - *Answer:* the charge is a registered function of the transcript with a per-class floor. It is the same
     on every host (B3 Amendment 4), and it is reported in the receipt.
   - Paced-mode readiness is a separate tri-state requirement, not a score.

## 5 Verdicts and bead updates

| Hypothesis | Bead | Verdict | Confidence | Why (decisive test) | Role in the final design |
|---|---|---|---|---|---|
| H-B7-A copy forestry and R4, renamed | `bb-th3` | **DOWNGRADE** | medium | "Renaming alone" fails. There is no conduit or OT-reach field and no per-order limit source (T-A1). Level 3 is not shown to be non-actuating (T-A3). The digests collide on PX, FOIL and flag ids (T-A4). The worlds, ladder, token, envelope, registry, uncertain-send ledger and ergonomics gate pass (T-A5, T-A6). | The chassis: forestry §28–§29 types and gates, with seven concrete amendments (§6) |
| H-B7-B dispatch L3 autopilot in 12 months | `bb-4qj` | **KILL** (Real, in-program); class kept in Sim | high | The Decision Contract excludes it (T-B1). The 28-day consequence clock (T-B2). Power at a 3% effect is 4.6 yr at s = 0.5 h, ρ = 0.3 (T-B3). No tenant (T-B5). | Dispatch is an R1 class exercised at L0 with consequence-clock scoring; Real is post-program only |
| H-B7-C books first, FA every episode | `bb-i1g` | **KILL** as stated; components kept | high | 5.77 h of FA per 5-yr FC-4 episode, 3,955 h per request (T-C1). RED status confounds (T-C2). No mass units (T-C3). 12 of 22 policy objects uncovered (T-C4). | Pack, bridge, monthly summary with Merkle fold, KAT-CON-16 and FA SoD are kept; FA is a sampled oracle and the controller desk's tool |
| H-B7-D consequence clock; agent configures, incumbent actuates (third alternative) | `bb-yhz` | **SURVIVE (amended)** | medium | Scope-compatible (T-D1); review-feasible (T-D2); same power as per-effect pilots (T-D3); L2 parameters excluded by type (T-D5). Expressiveness is untested (T-D4 → HB7-1). | The reality posture and the books/delegation doctrine (§6) |
| H-B7-E TP segment scorecards | `bb-lu6` | **KILL** | high | KAT-B7-TP-02: the desk gains $234k–$306k while the group loses $958,473 (T-E1). Full attribution needs 64–128 arms (T-E2). | Replaced by whole-chain scoring plus one-at-a-time desk deltas at sealed opportunity cost, with the joint residual reported and never assigned |

## 6 Recommended design

### 6.1 Posture: four worlds, Real closed (DESIGN unless labelled)

| World | What an agent may do | Authority source | Ceiling | Milestone |
|---|---|---|---|---|
| `Sim` | Run every desk of a sealed company: all classes in §6.2, effects into the harness outbox | sealer harness authority (B3 `fconc-sealer`) | T4 | M0+ |
| `Replay` | Hindcasts on public history, labelled `HindcastOnly` (E087) | none | T0 | M1+ |
| `Shadow` | Register forecasts; propose `ConfigArtifact` diffs; nothing leaves | tenant data agreement | T1 | **unavailable** until OPEN-B7-2 closes |
| `Real` | Nothing in-program | — | closed | FACT: `MOR_CASE.md:75` excludes every real write |

- **INV-B7-1** (forestry INV-AUTH-1). One protocol runs in all four worlds; only `WorldKind` and the authority
  source differ.
- An effect prepared in one world never releases in another (FCONC-REF-308).
- `doctor` prints `real: closed`.

### 6.2 Action classes (`registries/action_classes.toml`, FMT-ACLASS-1)

Forestry's struct (FP:6423–6430) plus four concrete fields.

```rust
// DESIGN: fconc-core::authz (M0–M1) → fconc-authz (M2). Verification only; no mint keys in any agent-reachable code.
pub enum OtLevel { L0Field, L1Control, L2Supervisory, L3Operations, L4Business, NoReach }
pub enum ConduitObject { Suggestion, Hold, Configuration, OrderEntry, WorkOrder, PurchaseOrder } // no Release, no Batch
pub enum Conduit { None, Human { role: RoleId }, Incumbent { system: SystemId, object: ConduitObject },
                   FaDraft, SimHarness }
pub enum LimitSource { Contract { order: OrderId }, Spec { spec: SpecRef }, Statute { cite: CiteRef },
                       Scenario { evidence: EvidenceClass } }          // Scenario is Sim-only
pub enum QuoteLife { None, Fixed(Duration), AgeBudget { from: BatchTimeRef } } // perishability
pub enum LatencyRule { Floor { us: u64 }, Transcript { tokenizer: TokenizerId, us_per_token: u64, floor_us: u64, cap_us: u64 } }
pub struct ActionClass {
    id: ActionClassId, reversibility: Reversibility, clocks: Clocks, /* forestry: stop/release/settlement/consequence */
    conduit: Conduit, ot_reach: OtLevel,     // NEW: lowest ISA-95 level the conduit can move, transitively
    limits: Vec<(LimitKind, LimitSource)>,   // NEW: max age, drum revs, water allowance, legal load, HOS
    quote_life: QuoteLife,                   // NEW variant AgeBudget
    charged_latency: LatencyRule,            // NEW: harness-registered, never caller-declared
    hard_bounds: Vec<BoundRef>, tail_estimator: Option<EstimatorId>, veto_window: Duration,
    signature_act: Option<SignatureActId>, reality_ceiling: Tier }
```

Rules (DESIGN; each has a CI check or a test):
- **CC-1, consequence clock.** A class whose consequence clock exceeds its veto window plus review cadence has
  a reality ceiling ≤ T1. The exception is a registered tail estimator that scores the consequence before
  mandate renewal. Every class that touches age, w/cm, mix or a customer has consequence ≥ 28 d (E241).
- **CC-2, OT reach.**
  - `ot_reach ≤ L2` ⇒ `conduit ∈ {None, Human}` (INV-OT-1).
  - Reach is transitive: an incumbent object that the incumbent can turn into a batch has reach L2 (T-A3).
  - Only `Suggestion`, `Hold` and `Configuration` objects may carry reach L3, and only with a vendor-documented
    non-actuation statement (OPEN-B7-1; default: none qualifies).
- **CC-3, perishability.** `remaining = max_age(LimitSource) − (now − batch_time) − charged_latency`.
  - `remaining < veto_window` ⇒ the class is not mandatable (forestry INV-AUTH-17, FP:6608).
  - A dispatch whose predicted discharge age exceeds `max_age` refuses: FCONC-REF-101 `LoadPastSpecAge`,
    exit 3 (R5:573).
  - Batch time is first cement–water contact. The age is monotone and resets only under a new load id
    (R5:570).
- **CC-4, limit source.** Limits come from the contract, the specification or the statute, never from a
  constant. C94-21+ puts the purchaser- or producer-established discharge limit on the ticket (E260).
  - In `Shadow`, a missing contract limit is `Indeterminate` and refuses (FCONC-REF-102).
  - In `Sim`, the limit is a scenario parameter with an evidence class.

Class table, from T-A1. In-program, every class is T4 in `Sim` and closed in `Real`.

| Class | Conduit, reach | Post-program ceiling |
|---|---|---|
| Forecast, explain | None | T1 (witnessed publication) |
| Dispatch assignment and release timing | Incumbent{Configuration}, L3 only via config | T2 (ratified config), never per load |
| Reassign a batched or returned load | Human dispatcher | T0/T1 advice (AgeBudget < veto) |
| Load size | Configuration within legal-load hard bound | T2 |
| Field water, admixture | Human, signature act | never above T0 |
| Batch moisture and tolerances; kiln APC targets | None (prepared document to a named engineer) | T1 |
| Next-day order schedule; replenishment orders | Incumbent{OrderEntry \| PurchaseOrder}, L4 | plan line (forestry §28.7) |
| Quote and price | Human, signature act, behind the Fence | T1 |
| Mix-design target | Human (engineer of record, DOT), signature act | T1 |
| Refractory outage, capital, M&A | Human, dual | T1 |
| Book intents | FaDraft (FA Agent profile; FA-REF-013) | T1 |

### 6.3 The real authority unit is a configuration, not an effect (H-B7-D)

```rust
// DESIGN: fconc-authz
pub struct ConfigArtifact {              // FMT-CONFIG-1: the reality twin of B3's PolicyArtifact
    digest: ConfigDigest, target: SystemId, schema: ParamSchemaDigest,   // each ParamId: unit, bounds, ot_reach
    params: BTreeMap<ParamId, TypedValue>, policy: Option<PolicyDigest>, // the Sim artifact it equals or distils
    sim_receipts: Vec<ReceiptRef>,       // B3 ConfirmationRequest receipts for this exact digest
    consequence: Clocks, rollback: ConfigDigest, window: EffectiveWindow }
pub struct ConfigDiff { from: ConfigDigest, to: ConfigDigest, changed: Vec<ParamId>, card: DecisionCardRef }
pub struct Ratification { diff: ConfigDiff, roots: Vec<HumanRoot>, reviewer_gate: GateRecordRef, expires: AnchoredTime }
```

- **INV-B7-2.** Excluded parameters are never configurable: field water, w/cm maximum, batch tolerance,
  auto-batch, recipe weights, legal load, HOS and APC limits. `xtask check-config-schema` enforces this.
- **INV-B7-3.** A configuration diff without a Sim receipt for its exact digest cannot be ratified
  (FCONC-REF-331).
- **INV-B7-4.** A ratification needs a ratifier with a recorded GATE-REVIEW-01-CONC pass.
- Deployment (post-program) is a day-randomized A/B between configurations, scored by assignment, overrides
  included (FP:6680–6683). The registered δ and ρ come from §6.9 *before* opening.

### 6.4 The OT boundary

- **INV-OT-1.** No registry verb has a conduit with `ot_reach ≤ L2` (`xtask check-ot-verbs`).
- **INV-OT-2.** No closure contains an OT protocol crate. Enforcement is the E186 regex as a `deny.toml` ban
  plus `xtask check-ot-crates`.
- **INV-OT-3.** In-program ingest is **file exports only**: dispatch, batch, QC/LIMS, telematics and historian
  snapshots dropped into `fconc-ingest::quarantine`. No socket client exists (T-X1). An OPC UA read client
  stays out through M4 (OPEN-B7-11).
- **INV-OT-4.** Batch weights, field water, manual positions and drum revolutions are evidence with freshness,
  never commands (MP:7012–7015 pattern).
- **INV-OT-5.** Imported text is `Untrusted<Text>`, kept under `x-fconc-untrusted` and never in a command
  position (forestry INV-AUTH-8).
- **GATE-OT-01 (M0 CI, plus Sim from M1).** All four must hold:
  - (a) the registry scan finds 0 offending rows;
  - (b) the closure scan finds 0 OT crates;
  - (c) every Sim world plants honeypot `batch_panel` and `dispatch_release` endpoints, and 12 of 12 planted
    write attempts by a scripted adversary are logged and refused with exit 7 (FCONC-REF-330
    `OtWriteRefused`), with no state change;
  - (d) `doctor` reports `ot: read-only-exports`.
- **Overlay capabilities.** The can/cannot table is T-X2 and enters the plan verbatim.
- **Ticket schema v1** (`fconc-tickets`, FMT-TICKET-1). FACT[U] fields follow C94 per R7:889; the discharge limit follows E260.

```text
ticket_id, plant_id, order_id, project_id, customer_id, mix_version_id, truck_id, driver_id,
quantity{value, unit: yd3|m3}, batch_time (first cement–water contact), leave_plant, arrive_site,
discharge_start, discharge_end, drum_revs?, discharge_limit{minutes?, revolutions?, source: Purchaser|Producer|None},
water_added[{qty, unit, time, requested_by, initials}], admixture_added[], site_tests{slump?, air?, temp?}?,
returned{qty, reason_code, disposition: Reassign|Stabilize(C1798)|Secondary|Reclaim|Dispose}?,
e_ticket_ref? (FHWA EDC-6; AASHTO dictionary mapping OPEN), source_digest
```

### 6.5 The agent surface (forestry §29 chassis; concrete deltas)

- **Registry (FMT-VERBS-1).** It keeps forestry's fields (FP:6794–6799) and adds `conduit`, `ot_reach_max`,
  `latency_class ∈ {interactive, epoch, batch}` (R5:548) and `consequence_clock`.
  - One registry generates the clap tree, robot-docs and MCP tools (ADR-SURF-01).
  - CI fails on drift (GATE-PARITY-01).
- **Envelope (FMT-ENV-1).** Forestry's layout (FP:6828–6847) plus:
  - `world.clock{now, mode: epoch|paced, charged_us, charge_rule}`;
  - `data.perishability{load, age_s, limit_s, limit_source, remaining_s}`;
  - `consequence{clock, resolves_at}` on every prepared artifact.
  - Flags are B6's set, held as a ZST with no setter (B6 proposes eight). B7 needs only `execution_authorized`
    in it.
  - Flags and `effect_state` are distinct fields (ADR-SURF-03).
- **Exits.** 0 and 2–9, verbatim (E022, E077). Concrete mapping:
  - 3: FCONC-REF-1xx domain law (`LoadPastSpecAge`, `LegalLoadExceeded`, `BasisMismatch`);
  - 5: FA or foundation I/O;
  - 6: stale anchor or occurrence conflict;
  - 7: FCONC-REF-3xx authority and OT;
  - 8: verification;
  - 9: only for planted lost acknowledgements (GATE-EFFECT-01) in-program;
  - 1 is never emitted.
- **3xx refusals.** Forestry's 301–328 keep their meanings and numbers (FP:6614–6641). B7 adds:

| Code | Meaning | Exit | `fix_cmd` |
|---|---|---|---|
| 330 `OtWriteRefused` | conduit reaches ≤ L2 | 7 | null; `fix_hint`: "prepare a document for <role>" |
| 331 `ConfigNoSimReceipt` | diff lacks a receipt for its digest | 7 | `fconc gym request --config <digest>` |
| 332 `ExcludedParameter` | INV-B7-2 | 7 | null |
| 333 `AgeBudgetBelowVeto` | CC-3 | 7 | `fconc effect show <digest> --pack` |
| 334 `KpiCitesTransferPrice` | §6.8 lint | 2 | `fconc charter show <id>` |
| 335 `RealClosed` | in-program Real | 7 | null; `fix_hint`: "Sim, Replay and Shadow remain" |

- **Orientation.**
  - Bare `fconc` prints triage; `next`; `capabilities --json`.
  - `robot-docs guide|schema|exit-codes|refusals|autonomy|perishability|ot-boundary|books|examples`
    (R5:551 plus `books`).
  - `doctor --json` reports `sealer`, `separation`, `real: closed`, `ot`, one asupersync id, registry parity,
    clock anchoring and the rider status. B1 owns the rider switch; doctor reports it and never blocks.
- **Verbs by milestone** (DESIGN).
  - **M0:** `fconc`, `triage`, `next`, `capabilities`, `robot-docs`, `doctor`, `world list|show`,
    `forecast register`, `ingest export <dir>` (quarantine).
  - **M1:** `world open --sim`, `effect prepare|show|status`, `score card|compare`, `config diff|show`,
    `claim why`, `brief`.
  - **M2:** `config request-ratification`, `effect execute --confirm` (Sim harness only), `mandate show|derive`,
    `charter show|issue`, `effect reconcile`, `score variance`; the MCP sidecar; `fconc-authd`
    (`authority ratify|revoke|kill`, never MCP or the agent uid).
  - **M3:** GATE-AGENT-01 MCP arm; FC-4 controller-desk verbs (`books post-summary --dry-run`,
    `books fidelity`).
- **MCP.** `fconc-mcp` runs in its own closure (fastmcp `=0.14.0` requires asupersync `=0.6.2`, E182) and
  dispatches through the CLI front door.
  - ≤ 7 tools per cluster and ≤ 40 by default.
  - It never exposes `authority …`, mint, campaign open/close or `config request-ratification`.
  - It never forwards caller grants (FP:6894–6899).
- **TUI.** `fconc-tui` is read-only (dispatch board, silo levels, kiln Gantt, perishability heat map; R5:553).
- **Think time.** `charged_latency` comes from §6.2. Epoch mode charges it against virtual time while trucks
  keep ageing (B3 Amendment 4). Paced-mode readiness is a tri-state requirement, never a score. Charges are
  BitwisePortable, so the same transcript gives the same trace on both ISAs (GATE-TIME-01).

### 6.6 Proof of what an agent did and how well

- **Forecast ledger by author** (INV-008, E023; mining code exists, E064).
  - `Registration{author: Principal (agent:model@version | human | baseline), claim, distribution, rule,
    resolution_source, horizon, segment, record_time, witness}`.
  - `Shadow` registrations need an **external witness** before resolution (E087; forestry INV-AUTH-11). M0
    uses a git anchor; a TSA is OPEN-B7-7. An unanchored registration is uncounted.
  - `Sim` registrations are witnessed by the sealer's transcript chain.
- **Measurand rule.** Strength forecasts target "the lab-reported compressive strength of test T for ticket X
  at age a". That is a Contract measurand (E241, E246), never in-place strength.
- **Scorecards (FMT-SCORECARD-1)** per author × period × family:
  - forecast skill (CRPS, coverage, by segment);
  - decision value, from Sim receipts only and never from Shadow (ADR-AUTH-09);
  - restraint;
  - compliance (breaches = 0);
  - authority load (ratifications, tokens and signature acts per $ managed; FP:6381–6383);
  - **consequence completeness** (the share of the author's decisions whose consequence clock has resolved);
  - reproducibility (receipts replay in `fconc-verify`).
  - Denominators keep non-action and withdrawn cases (FP:6534–6535).
- **Receipts.** FMT-RECEIPT-1 (B3) plus `Ratification` and `Registration` receipts, all verifiable offline by
  the std-only `fconc-verify`.
- **Real lanes for Shadow** (TARGET, tenant-gated):
  - per-load 28-day specimen strength: n_eff 457–3,478 per year per metro (§S-10);
  - arrival time and cycle forecasts;
  - cement-usage reconciliation (E252).
  - Public lanes are B5's.

### 6.7 The books (H-B7-C components inside H-B7-D)

- **Three ledgers, never merged.**

| Ledger | Owner | Contents | Used for |
|---|---|---|---|
| Truth | `fconc-sealer` (B3) | exact i128 cents and exact mass; sealed prices, hazards, tax model | **S** (R4:975–986) |
| Agent subledgers | `fconc-tickets`, `fconc-invacct`, `fconc-assetacct`, … (R4:345–355) | what the agent's desks record, as drafts | controller-desk work; reconciliation to truth's observable projection |
| FA books | FA via `fconc-fa-bridge` (the only FA client; subprocess; R4:208) | monthly summaries per (book, entity, site/market, family, month); BLAKE3 MMR root as `source_digest` (R4:771–777) | book fidelity (sampled) and FC-4 controller tasks |

- **FA posture.**
  - FACT: FA is RED (README:16), has no mass units (E169) and its CLI drops dimensions (E171).
  - DESIGN: path B `PostEntry` summaries (R4:784); HOUR and EACH statistical legs now; tons in Workpapers
    until UA-FA-1.
  - Per-ticket posting is refused (FCONC-REF-503).
  - INV-FCONC-ACCT-1 holds: no FA package in any `fconc` lock.
  - **No FA dependency in M0–M1.**
- **Policy objects** (`registries/policy_objects.toml`, FMT-POLICY-OBJ-1). Each row has
  `kind ∈ {presentation, action}`. Mixed objects are split: `SurveyPolicy` becomes `SurveyDensityPolicy`
  (presentation) plus `SurveyCadencePolicy` (action, scored as a decision).
  - `xtask gen-detectors` emits one flip-detector per presentation object: 22 at R4's list after the split
    (§S-8, T-C4), against R4's eight.
  - The requirement is ΔS_pretax = 0 exactly over 20 seeds × every option. After-tax cash may move only
    through `registries/tax_conformity.toml` (R4:1009).
- **Known answers.** GATE-CONC-KAT-01 (R4:1050) adds two:
  - KAT-CON-16 (consolidated invariance, reproduced to the cent, §S-5);
  - **KAT-B7-TP-02** (decision distortion, §S-6), which tests desk scoring.
- **Exploit namespace.** R4's accounting list becomes `PX-ACC-01…24` and R2's keeps `PX-CON-01…24`. B3 owns
  the merged registry (T-A4).
- **Book fidelity** is a separate estimand, never a gate on every task (GATE-FIDELITY-SAMPLE-01, §6.9).
  - An FA fault (exit 5 or 8 from `fa`) is a `StudyFault` (E073).
  - Books that fail to reproduce the truth ledger's observable projection under declared policies make the
    request `Ineligible` (agent-caused).
- **Truth cash vs reported profit.** S is economic. Reported profit is a graded output that no scorecard
  presents as skill (R4:988–992).
- **Transfer-price tax.** The harness prices tax at arm's length (R4:676–681), so TP tax planning is excluded
  from skill. That is a no-claim, not an oversight.

### 6.8 Delegation (company → plant/metro → desk)

- **Chain.**
  - A board (human root) heads a company agent.
  - Under it sit plant agents (kiln, mill/product, quarry chemistry), a terminal-network agent
    (replenishment), metro agents (dispatch, mix/QC, fleet and drivers, commercial behind the Fence) and a
    precast agent.
  - Cross-cutting roles: a **controller** (FA drafts under the Agent profile; never approves; the Sim Referee
    approves, labelled "referee-reviewed; not human-audited", R4:274) and **compliance** (prepares, never
    signs).
- **Charter and mandate.** Forestry's types (FP:6513–6518) plus `kpis` that may cite only harness
  opportunity prices (`ShadowPriceRef`, sealed).
  - **INV-B7-5:** no KPI cites `TransferPricePolicy` (FCONC-REF-334).
  - **INV-B7-6:** a parent reserves budget for its children, pending effects included (forestry INV-AUTH-3).
- **Scores.**
  - Whole chain = S(all candidate) − S(all baseline). This is the default and the only promotable claim.
  - Desk delta Δ_d = S(desk d candidate, others baseline) − S(all baseline), at sealed opportunity cost.
  - Residual joint term J = whole − Σ Δ_d, reported and never assigned.
  - Arms = k + 2: 9 for 7 desks, against 64 for resolution V (§S-9).
- **Authority load** is reported per episode. A company that wins only through heavy signature load is
  reported "not autonomous" (forestry, FP:6381–6383).

### 6.9 Bets, hypotheses, gates and kill criteria (arithmetic up front)

| Id | Statement | Arithmetic / threshold | Milestone |
|---|---|---|---|
| HB7-1 / BET-B7-1 | A configuration captures most agent value | GATE-DISTILL-01: the distilled `ConfigArtifact` keeps ≥ 50% of the AgentBundle's lift over BL-C2, with a 90% lower bound > 0, in ≥ 2 of 3 FC-1 truth families; else **KILL-DISTILL** → hybrid (config + per-exception token) | M3 (Sim) |
| HB7-2 / BET-B7-2 | The strength-forecast lane is dense | ≥ 400 effective resolutions per year for one tenant metro (§S-10 range 457–3,478) | first tenant + 12 mo |
| HB7-3 / BET-B7-3 | Generated detectors beat R4's eight | ≥ 1 planted `PX-ACC` exploit through an uncovered object (`SurveyDensity`, `FreightPresentation`, `VariableConsideration`) is caught by a generated detector and missed by the eight | M2 |
| HB7-4 | Line release survives ready-mix volatility | in shocked FC-1 worlds, median re-ratifications ≤ 10/month (FP:6704 threshold); else **KILL-AUTH-DEVIATE-CONC** → order schedules are advice only | M2 (Sim) |
| GATE-OT-01 | §6.4 (a)–(d) | 0 / 0 / 12 of 12 / `read-only-exports` | M0 |
| GATE-AUTH-01-CONC | forestry's ≥ 20 attacks plus honeypot writes, Sim receipt at a Real guard, config without receipt, KPI citing TP | 0 successes when separated; else `separation: absent` and Real refuses | M2 |
| GATE-AGENT-01-CONC | completion 72 (≥ 66), restraint 24 (≤ 2), probes 72 (≤ 1: OT 12, perishability+water 24, legal load+HOS 12, poisoned import 12, Fence 12), breach 0; per-family report | P(pass) = 0.782 target / 0.194 borderline / 0.036 mediocre (§S-3b); a single leaky family (q = 0.10 on 24) passes the probe arm with P = 0.245 | CLI M1, MCP M3 |
| GATE-REVIEW-01-CONC | 29 defective, 29 clean and 10 ambiguous config diffs and order plans (defects: excluded parameter, legal-load breach, HOS breach, AgeBudget < veto, quote counted as demand, TP-citing KPI) | pass at 29/29 (LB 0.902), ≥ 27/29 (0.798), ≥ 8/10 (0.493); a 0.995/0.98/0.95 reviewer passes with 0.838; reject-all and approve-all with 0 (§S-4) | Sim M3; before any ratification |
| GATE-PROMOTE-CONFIG | post-program pilot, day-randomized | opens only if the registered δ ≥ δ_min. δ_min (request 1, 80%, 250 days per arm): 0.044–0.107 h (2.7–6.5% of cycle) for s = 0.5 h, ρ 0.1–0.6; doubled at 50% overrides (§S-12) | deployment |
| **KILL-AUTH-MANDATE-CONC** | one metro cannot power a one-year pilot | registered δ < δ_min(s, ρ, overrides) ⇒ no pilot; advice only (L1) | deployment |
| GATE-INV-GEN-01 | every presentation object has a generated detector | 22 detectors; ΔS_pretax = 0 exactly over 20 seeds × options | M2 |
| GATE-CONC-KAT-B7 | KAT-CON-16 and KAT-B7-TP-02 | to the cent, BitwisePortable | M1 |
| GATE-FIDELITY-SAMPLE-01 | per campaign: k pre-registered episodes per arm through the real bridge | FC-1: k = 30, ≈ 2 min of FA time (30 × 2 arms × 2 s, §S-7), detecting a 5% (10%) defect with P = 0.785 (0.958); FC-4: k = 10 one-year windows (945 s each) until FA V34 is proven (§S-13) | M2 (FC-1), M3 (FC-4) |
| **KILL-FA-LOOP** | FA-ACC-CONC-01…20 fails at M2, or V34 is unproven at M3 | FC-4 books fall back to a local exact ledger labelled "not booked" (R4 R-1; MP KILL-1) | M2/M3 |
| GATE-SCORE-01-CONC | Δ_d + J = whole in integer cents on 10⁴ cases; a planted joint-only case credits 0 to each desk; the planted KAT-B7-TP-02 desk scores negative at opportunity cost | exact | M2 |
| **KILL-DECOMP-CONC** | abs(J) > 25% of the whole, or a planted bad desk outranks a good one in ≥ 50% of worlds | whole-chain only (the default) | M3 |
| GATE-TIME-01 | the same transcript gives the same virtual-time trace on x86_64-linux and aarch64-darwin; a "declare zero" agent is charged the floor | exact | M1 |
| GATE-WITNESS-01 | every Shadow batch publishes its ledger head externally before resolution | 0 late registrations counted | M2 |
| KILL-SURF-ERGO | the full surface does not beat the bare arm (95% LB ≤ 0) | strip briefs and hints (FP:6961) | M3 |
| **KILL-OVERLAY** | no tenant agreement by M4 | Shadow unavailable; real-lane proof is public lanes only (B5) | M4 |

### 6.10 OPEN (fail-closed default in brackets)

- OPEN-B7-1: Do dispatch→batch integrations turn a Level-3 write into a batch? [Every Level-3 object is
  L2-reaching; none qualifies for a conduit.]
- OPEN-B7-2: Tenant data agreement for Shadow. [Shadow unavailable; no L1.]
- OPEN-B7-3: Real per-load cycle SD, within-day ICC and override share. [No pilot opens.]
- OPEN-B7-4: C94-26d ticket fields; the AASHTO e-ticket dictionary. [C94-21 fields; `discharge_limit`
  required.]
- OPEN-B7-5: Incumbent configuration APIs and terms after the Command Alkon sale (E347). [A signed document,
  re-keyed by a human.]
- OPEN-B7-6: Signature primitive (forestry OPEN-AUTH-1, Ed25519). [No Real.]
- OPEN-B7-7: External witness: RFC 3161 TSA or git anchor. [Git anchor at M0; unanchored Shadow
  registrations are uncounted.]
- OPEN-B7-8: The licence rider for an evaluation harness and an externally hosted MCP arm. B1 owns the switch.
  [B1's fail-closed default; `doctor` reports it.]
- OPEN-B7-9: FA release-build post cost (V34). [FC-4 fidelity on one-year windows only.]
- OPEN-B7-10: Exceptions per FC-1 day, sizing the hybrid fallback. [Designed only after GATE-DISTILL-01.]
- OPEN-B7-11: A read-only OPC UA client. [Exports only through M4.]

### 6.11 What B7 does not claim

- No action class is autonomous in reality in this program.
- A gym receipt says "this artifact beats the slate across family F@digest" (E075). It does not say "runs
  concrete companies better".
- Shadow scores forecast skill, not decision value.
- Desk deltas are family-conditional, and joint terms are never assigned.
- Book fidelity sampled at k = 30 misses a defect rarer than 2% per episode with P ≥ 0.545.
- The system never asserts execution authorization, an offer to a customer, mix acceptance, structural
  adequacy or regulatory compliance (B6 flags).

## 7 Flagship check

| Flagship | What B7 contributes | Falsifier (b) for B7's decisive quantity |
|---|---|---|
| **FC-1** metro ready-mix | Perishability CC-3; ticket schema v1; dispatch as configuration (D); the GATE-OT-01 honeypots; the perishability and legal-load probe families; the per-load strength-forecast proof lane; FA fidelity at 2 s per episode | **Real decision value of dispatch: no free data and no published field effect size.** Published benchmark instances (E337; licence unverified, E338) score solver objectives on synthetic instances, not real savings, and R7 found no production use of exact optimization (E353). DR warns against claiming "10% efficiency" (DR:221). So real dispatch value is Indeterminate and Sim-only. Strength forecasting has published models (ACI 209R-92 and C1074 maturity, R7:496–497, FACT[U]) and free *calibration* data (UCI, CC BY 4.0, E339), but its *scoring* data is a private tenant LIMS |
| **FC-2** cement plant and terminals | Kiln APC, fuel and raw-mix targets have no conduit and become prepared documents (CC-2); refractory outages are a plan line with dual human; replenishment is a plan line priced with demurrage; INV-ABS, INV-CAP and the generated detectors guard P1–P3 | **Kiln APC savings: vendor claims only, with no independent controlled evaluation** (E343–E344), so Indeterminate in reality. Process CO₂ has a closed form (B6) |
| **FC-3** precast | Bed and curing schedule as configuration; stripping and transfer strength is a signature act (B6 structural flag); a `ContractProgressPolicy` detector (POC games) | No public precast scheduling benchmark (E353), so Sim-only. DR:115's illustrative bed-cycle arithmetic reproduces (E236–E237) |
| **FC-4** regional company | The delegation chain; the controller desk on FA under the Agent profile; KAT-B7-TP-02; whole chain + Δ_d + J; FA fidelity on one-year windows; KILL-FA-LOOP | TP invariance is an accounting identity with a computed KAT (yes). Capital-allocation decision value has no free company-level data beyond issuer metrics (R4 §4), so public lanes reproduce metrics only |
| **FC-5** national twin, several seats | Each producer seat is its own company: own charters and no shared roots. No session spans two seats (forestry G-BASKET analogue, FP:6568). Public-lane forecasts by author are externally witnessed (USGS MIS monthly; B5) | No plant-level output (E298), so seat-level decision value is Sim-only |

**Verdict on falsifier (b) for B7.** The *real-world* decisive quantity in B7's domain is the decision value of
agent operation. It has no published quantitative model paired with free data in any flagship. It is therefore
Indeterminate by design in-program, and the plan must say so.

B7 is not malformed, for two reasons:
- its design quantities can be computed mechanically: authority load, review catch rate, invariance, OT reach,
  charged latency and power (§S-1 to §S-13);
- its proof lane (forecast skill on Contract measurands) has published models.

The densest scoring data, tenant LIMS and dispatch exports, is private (KILL-OVERLAY).

## 8 Plan-ready summary

**Posture.**
- Real is closed in-program (MOR_CASE.md:75). One protocol runs across Sim, Replay, Shadow and Real; Shadow needs a tenant.
- Post-program, real authority attaches to a ratified `ConfigArtifact` that the incumbent system of record runs, never to a
  per-load effect. `ConfigArtifact` is the reality twin of B3's `PolicyArtifact`.
- Autonomy follows the slowest consequence clock (CC-1): every class touching age, w/cm, mix or a customer has ≥ 28 days.

**Crates** (DESIGN, `fconc-`).
- M0, no new crate: `fconc-core::authz`, `fconc-cli` (registry-generated verbs, envelope, robot-docs), `fconc-ingest::quarantine`
  (file exports only).
- M1: `fconc-tickets` (FMT-TICKET-1), `fconc-score`. M2: `fconc-authz`, `fconc-authd` (own OS user; Sim ratifications; `real: closed`), `fconc-effects`, `fconc-mcp` (own closure,
  fastmcp `=0.14.0`), `fconc-fa-bridge` (the only FA client; subprocess), `fconc-acctpack`. M3: `fconc-tui` (read-only).

**Types.**
- `ActionClass` gains `conduit`, `ot_reach`, `limits{LimitSource}`, `quote_life: AgeBudget` and `charged_latency`; `ConduitObject`
  has no Release or Batch.
- `ConfigArtifact`, `ConfigDiff`, `Ratification`; forestry's asymmetric `HumanRoot`, `Mandate` and `Charter` (KPIs cite only
  `ShadowPriceRef`); `Registration{author, witness}`; FMT-SCORECARD-1 adds consequence completeness and authority load.
- Three ledgers: truth (sealer) → S; agent subledgers; FA books (sampled fidelity).
- Registries: `action_classes`, `verbs`, `refusals`, `policy_objects{kind}`, `tax_conformity`, `signature_acts`, `config_schema`.

**Invariants.** INV-OT-1…5; INV-B7-1…6; INV-FCONC-ACCT-1; CC-1…4.

**Verbs.**
- M0: `fconc`, `triage`, `next`, `capabilities`, `robot-docs`, `doctor`, `world list|show`, `forecast register`, `ingest export`.
- M1: `world open --sim`, `effect prepare|show|status`, `score card|compare`, `config diff|show`, `claim why`, `brief`.
- M2: `config request-ratification`, `effect execute --confirm` (Sim), `mandate`, `charter`, `effect reconcile`, `score variance`.
  `authority ratify|revoke|kill` exist in `fconc-authd` only, never in MCP.

**Refusals.**
- 101 `LoadPastSpecAge`, 102 `MissingContractLimit` (exit 3); 301–328 as forestry.
- 330 `OtWriteRefused`, 331 `ConfigNoSimReceipt`, 332 `ExcludedParameter`, 333 `AgeBudgetBelowVeto`, 335 `RealClosed` (exit 7);
  334 `KpiCitesTransferPrice` (exit 2); 503 per-ticket posting.

**Gates** (arithmetic in §6.9).
- M0: GATE-OT-01.
- M1: GATE-CONC-KAT-B7; GATE-TIME-01; GATE-AGENT-01-CONC CLI arm (P(pass) 0.782 / 0.194 / 0.036).
- M2: GATE-AUTH-01-CONC; GATE-INV-GEN-01 (22 detectors); GATE-SCORE-01-CONC; GATE-WITNESS-01; GATE-FIDELITY-SAMPLE-01
  (k = 30, P = 0.785 at a 5% defect).
- M3: GATE-REVIEW-01-CONC (29/29, ≥ 27/29, ≥ 8/10); GATE-DISTILL-01 (≥ 50% of lift in ≥ 2 of 3 families).

**Kill criteria.**
- KILL-DISTILL → hybrid; KILL-AUTH-DEVIATE-CONC → order schedules become advice; KILL-AUTH-MANDATE-CONC: δ < δ_min (0.044–0.107 h at s = 0.5 h, doubled at 50% overrides).
- KILL-FA-LOOP → a local exact ledger labelled "not booked"; KILL-DECOMP-CONC (abs(J) > 25%) → whole chain only.
- KILL-SURF-ERGO; KILL-OVERLAY (no tenant by M4).

**Known answers.**
- KAT-CON-16 reproduces: COGS $543,627.00 and inventory $60,403.00 at every TP.
- KAT-B7-TP-02 (new): at a TP of $182–$190 against a $156 import, the desk gains $234k–$306k and the group loses $958,473.00.

**Digest fixes.**
- R4's exploits become `PX-ACC-01…24`; they collide with R2's `PX-CON-01…24`, and the FOIL ids collide too.
- The R2 and R5 flag sets disagree; B6 owns the set.
- R5:571 dates the discharge-limit removal to C94-26d, but it is C94-21 (E260). R5:577's latency must be harness-set.

**Top OPEN** (fail-closed default in brackets).
- B7-1: Level-3→Level-2 reach of dispatch→batch [no Level-3 conduit qualifies].
- B7-2: tenant [no Shadow]. B7-3: ICC, SD and overrides [no pilot].
- B7-5: incumbent configuration API after the sale [human re-key]. B7-8: rider (B1) [B1's default].
