# X3: cross-examination of B4 (operations, commercial decisions and solvers)

| Field | Record |
|---|---|
| Cross-exam | X3, wave 1, Phase 5 |
| Attacker | cc_1 (Claude family) |
| Target | `analyses/B4_operations_commercial_solvers.md` (pane cod_2, Codex family), 70,246 bytes, read end to end |
| Session | RS-20261128-how-should-frankenconcrete-be |
| Operators | † Theory-Kill · ✂ Exclusion-Test · ⊘ Level-Split · ⊞ Scale-Check |
| Also read | `intake/MO-X-cross-exam.md`, `intake/question_of_record.md`; MOR_CASE rows E001, E226, E230–E237, E258–E261, E276–E278, E331–E338, E353, E356; B3, B5, B6 and B7 at the seams cited below |
| **Conflict of interest** | **I wrote B1**, which takes the opposite side on the solver seam (§3.1) and on the rider (§3.4). Where B1 is the comparator, I cite primary sources, not B1's conclusions, and the adjudicator should re-check those rows first. |
| Re-runs | B4's §3.1 probe extracted verbatim (lines 52–94) and run with `python3 -I`; my checks C0–C6 are in `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/c41b4dca-2c91-424e-a5a2-23f23e86c828/scratchpad/x3/x3_checks.py` (stdlib only, session scratch, so it may be cleared). Their outputs are quoted in §2–§3, each with its one-line formula, so every number can be recomputed by hand. No cargo commands. |
| Label legend | VERIFIED · WRONG · UNVERIFIABLE (locator audit); FACT · DESIGN · HYPOTHESIS · OPEN · [U] as in the B passes |

## 0 Verdict

B4's facts are clean. Of 26 sampled claims, 23 are VERIFIED, 1 is WRONG (a one-line locator offset) and 2 are UNVERIFIABLE. Its probe and every §6.5 number reproduce to the cent. Its defects are in scope, gates and seams:

1. **H-B4-C is not a production design (AMEND).** B7 lets dispatch reach reality only as a ratified incumbent configuration, "never per load" (B7:653). C is a Sim controller and B3's BL-C3, and its real value must survive distillation into incumbent parameters.
2. **B4-04 is a coin flip (AMEND).** Its "point estimate ≥ 5 %" clause passes only 50 % of the time when the true saving is 5 %, at any n. With the other co-primaries, joint P(pass) ≈ 0.32. B3 and B5 already define two other M1 gates for the same claim.
3. **H-B4-B is killed on the wrong grounds (AMEND).**
   - 17.40 GiB is dense storage; the same model in CSR is 14–149 MiB.
   - Durbin–Hoffman ran a rolling time-space MILP "to within 1% of optimality every five minutes".
   - The kill holds inside FC only because there is no admissible MILP solver.
4. **The gate scope outruns the wedge (AMEND).** B4-01 and B4-02 put FC-2/3/4 families at M0. B4-03 sizes M1 for 60–150 trucks, but B5's M1 world has 35.
5. **Seams.**
   - "Restricted MILP" has no admissible solver, so siting needs B1's heuristic.
   - B4 alone bars every lift from every evaluation build, which blocks its own PDLP and network-simplex lifts.
   - "Rival seats" must be frozen `RivalPolicy` artifacts.
6. **New defect.** Under B4's own bridge-formula gate, DR's 8.5 yd³ base load is illegal on 3-axle trucks and on 25-ft 4-axle trucks. FC-1 worlds must declare axle configuration.

Upheld: H-B4-A's downgrade, H-B4-E's kill, the HOS and C94 gates, the certificate contract and falsifier (b).

## 1 Locator audit (26 claims in 22 rows; load-bearing first)

| # | Claim (B4 locator) | Result |
|---|---|---|
| 1 | §3.1 probe: toys A, D, B, E; landed cost 156 / 182 / 198 | **VERIFIED.** Extracted lines 52–94 and ran them with `python3 -I`; every value and assert matches. |
| 2 | §6.5 table and derived values: $491.80 / $323.80, 25.88 / 45.71 trucks, $224.80, $152.89, 3.921 yd³, 6.686 h, 48.0, −$13,922.02, 0.217724 t/yd³, $5.66, $48.12, $825,882/yr | **VERIFIED** (probe and C0) |
| 3 | §6.1 power: 71 / 126 / 234 | **VERIFIED** as arithmetic (§2.3 attacks the gate built on it) |
| 4 | DR:79, 81, 109–111, 115 | **VERIFIED** with `sed -n`; MOR E230–E237 agree |
| 5 | `fmine-lp/Cargo.toml:8–12`; `pdlp.rs:136,151,233,274,297`; `pdlp/bound.rs:368,380`; `fmine-decide/src/lib.rs:244`; no `fmine-ops` @ `b7179c32` | **VERIFIED** with `git show` |
| 6 | Mining `Cargo.toml:57` declares MIT | **WRONG (trivial).** `license = "MIT"` is line 56; line 57 is `authors`. |
| 7 | `fsci-opt/src/linprog.rs:208` takes dense rows; the conformance test at `:447` has a 50-variable case | **VERIFIED.** `a_ub: &[Vec<f64>]`; `random_dense_30x50`. |
| 8 | `fsci-opt/src/lib.rs:876,1437,1800,1854,1945`; MILP has no wall deadline | **VERIFIED.** B4 omits that `MilpOptions` does have `mip_rel_gap` and `mip_abs_gap` (lines 1443, 1446). |
| 9 | `network_simplex_int.rs:40–80, 799`: exact integer statuses, including Overflow | **VERIFIED** |
| 10 | `fs-opt/CONTRACT.md:3–10, 623–645` | **VERIFIED.** The no-claim boundaries exclude wall time and RSS. |
| 11 | MOR_CASE SHA-256 `064e4aee…6107` | **VERIFIED** |
| 12 | Riders at `LICENSE:24–43` in the networkx, scipy, mining and frankensim roots | **VERIFIED.** All four are byte-identical (`32a82e0a5754…`), and "use" includes "evaluation harness". |
| 13 | E226 modal tonnages (98.8 Mt truck to customers; rail 15.4, truck 14.2, barge 8.76 Mt plant→terminal) | **VERIFIED** by tracing to MOR; the USGS table was not re-fetched |
| 14 | Durbin–Hoffman (2008): re-solved within 1 % every five minutes; time-space network with integer side constraints | **VERIFIED** against the Crossref abstract (*Oper. Res.* 56(1):3–19) |
| 15 | Tzanetos–Blondin: dataset `cc-by-4.0`, article CC BY-NC-ND; 263 selected days; Google-computed travel times; assumed unload and wash values; anonymized | **VERIFIED** (B4's DataCite `curl` re-run; Europe PMC full text). "Anonymized **dates**" is **UNVERIFIABLE**: the text says client information and addresses were removed. |
| 16 | Kinable–Trick: a customer-selection master, plus CP feasibility with nonoverlap and a maximum gap | **VERIFIED** in the full text: γ at line 117, `y_i` at 382, `noOverlapSequence` at 439 |
| 17 | 49 CFR 395.1(e)(1) (150 air-mi = 172.6 statute mi, 14 h, 10 h off, records), (t) and (m); the §395.3(a)(3)(ii) short-haul break exception | **VERIFIED** verbatim on LII, 2026-11-28 (the eCFR API returned 406) |
| 18 | TxDMV annual RMCT permit: 3 axles, 69,000 lb gross, 25,300 / 50,600 lb single/tandem | **VERIFIED** verbatim |
| 19 | R2's 3-axle, 20-ft example: 51,000 lb → 5.823 yd³ | **VERIFIED** (R2:134, :659; C5) |
| 20 | Miller–Osborne: $0.46/t-mi at 2000 diesel, $0.43–0.51, real 2000 $/t, aggregate −0.02 (median year), firm −3.22 | **VERIFIED** in the full text at lines 333, 716–719, 788 and 831–832 |
| 21 | FRR: −2.03 (alternatives −0.89 … −1.47), import supply 2.47 (SE 1.64), 87 % | **VERIFIED** by tracing to MOR E331–E332 |
| 22 | C1798/C1798M-24 scope | **UNVERIFIABLE** [U] |

**Audit conclusion.** No load-bearing FACT is wrong. B4's two corrections of the case file are both right:
- Durbin–Hoffman qualifies R7/E353's "no production use of exact ready-mix dispatch optimization".
- Miller–Osborne's −0.02 refutes R7's universal [−0.8, −2.1] elasticity band.

The second correction creates a seam with B6 (§3.6).

## 2 Attacks on SURVIVE verdicts and design elements

### 2.1 † H-B4-C (SURVIVE, amended): the preferred "production" dispatcher

**Attack 1 (⊘, decisive).** B4 calls C its "preferred production design" (§5). B7 allows dispatch one real-world path: "Incumbent{Configuration}, L3 only via config | T2 (ratified config), never per load" (B7:653). It also makes the configuration "the same object as the gym's frozen `PolicyArtifact`" (B7:158).
- C is an engine, not a configuration: conflict components, insertion, bounded exchange and local exact solves. No incumbent runs another engine as its configuration, so C has no deployment path.
- C has two legitimate roles:
  - B3's BL-C3 baseline (B3:434);
  - the upper bound for B7's GATE-DISTILL-01, which fails if the distilled configuration keeps less than 50 % of the lift.
- B4's A is already configuration-shaped (priority order, nearest plant/truck, spacing and holds, load-size table). FC-1's real deliverable is therefore a tuned A-family configuration, scored against C.

**Attack 2 (✂, gym expressibility).** B3's interpreter provides `filter`, `argmin_by`, `top_k`, `assign_greedy`, `solve_assignment` and `solve_lp`, at 131,072 steps per epoch (B3:119, :730). It has no insertion, exchange or conflict-component primitive.
- An agent cannot submit a C-like policy as things stand.
- That changes only if C's moves become registered, work-unit-charged primitives (`repair_insert`, `exchange_k`, `solve_netflow`).

**Attack 3.** C's falsifier is B4-04. That gate fires about half the time even when C delivers exactly the targeted saving (§2.3).

**Failed attack.** I tried common-mode error between the validator and the oracle. B4 already requires independently specified reducer and model matrices, and counterexamples registered outside the solver compiler (§4).

**Disposition: AMEND.**
- C is the Sim controller and BL-C3.
- FC-1's real artifact is an A-family configuration.
- C's lift reaches reality only through GATE-DISTILL-01.

### 2.2 † H-B4-D (SURVIVE, amended): envelopes plus atomic expiring reservations

**Attack (✂).** §6.2 adds optimistic concurrency: expected versions, a conflict witness, retry on a stale version, supersession and idempotency keys.
- **No concurrency inside a world.** B4's own same-tick precedence rule (§6.2 bullet 2) serializes every event, so the reducer has a single writer. A multi-resource commit is atomic by construction, and a stale version cannot arise.
- **Where the machinery does real work.** CLI and agent retries need idempotency. In reality, under B7, the incumbent holds reservations, not FC.
- **A gap.** The precedence tuple orders event classes but **not desks**. When a desk bound to an agent and a desk bound to a baseline act at the same tick, the winner is implementation-defined.
- **Toy D still stands** (row 1). Interval-level holds are needed.

**Disposition: AMEND.**
- Keep expiring holds `{resource, interval, firmness, priority, expiry, owner}`, with the conflict witness returned as a refusal payload.
- Drop version and retry from the kernel; idempotency keys live at the CLI only.
- Add a registered desk order to the tie-break.

### 2.3 ⊞ B4-04, the M1 FC-1 value gate

B4-04 passes only if all three hold:
- the service noninferiority bound is > −0.5 pp;
- "point estimate ≥ 5 % fewer truck-h/accepted yd³ **and** lower confidence bound of savings > 0";
- the outside-cash lower bound is > 0.

B4 sizes each endpoint for 80 % power. The point clause defeats that sizing:

```text
== C1 (day SD 15 %, B4 §6.1); pass = (est >= 5 %) AND (est - 1.96 se > 0)
  n=71  true 0.050: P(point>=5%)=0.500 P(LCB>0)=0.802 P(pass)=0.500
        true 0.075: P(pass)=0.920
  n=130 true 0.050: P(point>=5%)=0.500 P(LCB>0)=0.967 P(pass)=0.500
        true 0.060: P(pass)=0.776
== C2 joint at B4's own design point (independence ASSUMED; cash power 0.80 ASSUMED)
  P(service NI, n=126) = 0.801; efficiency = 0.500; cash = 0.80 → joint 0.321
  without the >= 5 % point clause: 0.513
```

- At the effect the gate is designed to detect, it is a coin flip, and more data does not help.
- With three co-primaries it fails more often than it passes.
- Truck-h/yd³ double-counts what truth cash already prices, because paid hours are a cash leg (B4 §6.5 bullet 5).

**Seam ⊞.** Three M1 gates now test the same claim, "a competent planner beats the incumbent-style rule on FC-1":

| Gate | Comparison | Sample |
|---|---|---|
| B3 GATE-CON-BL-01 | BL-C4 vs BL-C2 | 200 clusters, 30-day seasons |
| B5 GATE-VALUE-01 | BL-C4 vs BL-C2 | n = 100 20-day seasons, MDE 0.280 SD |
| B4-04 | C vs A | ≥ 130 blocks |

B4's A is BL-C2 and C is BL-C3, so none of the three tests C against A in B3's estimand (truth cash, requirements first).

**Disposition: AMEND.**
- Delete the point clause.
- Use truth cash as the single primary endpoint, under B3's statistics.
- Keep service as a Prohibition row (stranded booked pour) plus a noninferiority secondary.
- Report truck-h/yd³ as a diagnostic.
- Register "BL-C3 vs BL-C2" as a GATE-CON-BL-01 sibling, owned by B3.
- B4's 71 / 126 / 234 arithmetic fits a *real* day-randomized pilot, so move it to B7's configuration A/B pilot.

### 2.4 ⊞ B4-03 (M1 FC-1 budget) and B4-01/-02 (M0) against the wedge

- **B4-03 targets the wrong M1 world.**
  - It requires 5–12 sites, 60–150 trucks, 2–4 h horizons and ≥ 1,000 replans at P95 ≤ 1 s and RSS ≤ 2 GiB.
  - B5's M1 world is `Micro-Drum-01`: 3 plants, 35 trucks, 113 loads/day (B5:139, :194, :310).
  - Full FC-1 (8 plants, 90 trucks) arrives at M2, and B3 confirms only the Dispatcher desk at M1 (B3:659).
- **The fallback rule needs an explicit target rate (C3).** "≤ 10 of 1,000" passes with probability:

  | True fallback rate | P(pass) |
  |---|---|
  | 0.5 % | 0.987 |
  | 1.0 % | 0.583 |
  | 1.5 % | 0.117 |

  A candidate must run at ≲ 0.6 % to pass reliably, and B4 should state that target.
- **B4-01 and B4-02 are staged too early.**
  - At M0 they include kiln wear (9), terminal demurrage (10), SCM and bed release (11), the transfer-price flip (12), raw blend, time-expanded flow and lot schedules.
  - B5 builds FC-2 at M2, and B3 builds FC-2/3/4 at M3.
  - B5's M0 is spine, mirror and sealer only, with ≤ 9 main crates and no solver crate (B5:309).
  - This is the breadth trap that B5's PM-CON-01 names.

**Disposition: AMEND by milestone.**

| Item | M0 | M1 | M2 | M3 |
|---|---|---|---|---|
| B4-01 families | (1)–(7) | — | (8)–(11) | (12) |
| B4-02 cases | dispatch/window | — | blend, flow, lot (merged with B1 GATE-SOLVE-01) | — |
| B4-03 | — | on `Micro-Drum-01`, plus a timing-only 150-truck stress fixture | full scale | — |

### 2.5 †/✂ H-B4-B (KILL): right verdict, wrong grounds

- **The memory premise is a strawman.** Storing B4's own model as CSR rather than dense (C4) gives:

  | Rows each load occupies | nnz | CSR size |
  |---|---|---|
  | 1 (B4's row count) | 1,238,400 | 14 MiB |
  | 10–20 (a 1.65 h cycle on 5–10 min buckets, DESIGN) | 6.8–13.0 M | 78–149 MiB |

  Dense storage is 17.40 GiB. No serious MILP code stores constraint matrices densely, so the 2 GiB envelope does not decide anything.
- **A counter-example in the literature.** Durbin–Hoffman (row 14) ran a rolling time-space MILP with integer side constraints in production, re-solved within 1 % every five minutes.
- **What actually kills H-B4-B inside FC.**
  - (a) No admissible MILP solver exists. fsci's MILP branches over dense `linprog` rows with 2,048 default nodes and no wall deadline (row 8). HiGHS is oracle-only in both B1 and B4 (B4 §6.10 "Keep it off the runtime and production dependency graph").
  - (b) The hypothesis's *whole-chain* scope joins decisions with time scales from minutes (loads) to weeks (campaigns). That is a decomposition argument, independent of storage.

**Disposition: AMEND the kill's grounds (UPHOLD the KILL of the whole-chain MILP).**
- Replace the memory receipt with (a) and (b).
- Record a conditional **RESURRECT** of a *restricted* sparse time-space MILP for FC-1 dispatch if B1's KILL-DECOMP ADR ever admits a MILP worker outside the core. Durbin–Hoffman is the precedent.
- Bead `bb-d8v.2`'s result line, "Dense day matrix 17.40 GiB … versus 2 GiB target", should be corrected.

### 2.6 H-B4-A (DOWNGRADE) and H-B4-E (KILL): attacks fail

- **H-B4-A.** Toy A is rigged by construction: the greedy branch is `if truck == 0`. As an existence proof that a myopic nearest-truck rule can strand a serial pour, it is valid, and that is all the falsifier asked for. Frequency is unknown, and B4 does not claim it. B3's BL-C2 is this rule. **UPHOLD the downgrade.**
- **H-B4-E.** The clone counterexample kills raw quote counting. The cutoff counterexample kills radius-only freight. B4 keeps a deduplicated, scope-partitioned demand model and spatial frictions as a prior, which is the correct residue. **UPHOLD the kill.**

### 2.7 Design elements

- **§6.4 legal payload (⊞, AMEND).** B4 notes that the 3-axle, 20-ft ceiling of 5.823 yd³ rules out 7 and 8.5 yd³ loads. Yet §6.5 carries DR's 8.5 yd³ base economics without declaring a truck. From C5, 8.5 yd³ needs 61,575 lb gross and 7 yd³ needs 55,650 lb. The ceilings are:

  | Truck | Ceiling |
  |---|---|
  | 3-axle, 20 ft | 5.82 yd³ |
  | 4-axle, 25 ft | 7.76 yd³ |
  | 5-axle, 35 ft | 10.60 yd³ |
  | TxDMV 3-axle RMCT permit | 10.38 yd³ |

  The base case therefore presupposes a 5-axle truck or a permit. Every FC-1 world and §6.5 fixture must declare axle count, spacing and permit, or the hard gate will refuse B4's own baseline loads.
  - Seam: B3's legal-load row tests "ticket gross + tare ≤ limit" (B3:383), but gross already includes tare.
- **UPHOLD:**
  - §6.4 HOS (row 17);
  - §6.4 C94 (reconciled in §3.2) and returns (C1798-24 [U]);
  - §6.5 economics, including "nominal minutes with no roster/revenue change are not cash";
  - §6.6 kiln, grinding, silos and make/buy, notably "never optimize off a free terminal reset";
  - §6.7 flow separability;
  - §6.11 bets;
  - §7 falsifier (b).
- **§6.6 raw blend.** The formulation stands: with d(x) floored above 0, `n(x) − lower·d(x) ≥ 0` is a valid linearization, and LSF, SM and AM are standard. The solver row is AMENDED (§2.8).
- **§6.7 siting master:** AMEND (§3.1); it names no solver.
- **§6.9 rival seats and `quote prepare`:** AMEND (§3.6).
- **§6.10 certificate (UPHOLD).** `Feasible / CertifiedInfeasible / Indeterminate` with same-model bounds is stricter than B1's `SolveOutcome`.
  - B1's `Infeasible{farkas: Option<Ray>}` should require `Some` before claiming certification. This corrects my own pass.
  - Tolerances: 1e-9 for exact dense simplex (B1 GATE-SOLVE-01); B4's 1e-7 scaled residual with a certified outward bound for PDLP.

### 2.8 ✂ §6.10 "Consume pinned `fsci-opt::linprog` or `linear_sum_assignment`"

`fsci-opt` depends on:
- `fsci-sparse`, which depends on `fsci-linalg`, whose `src/lib.rs:1` is `#![feature(portable_simd)]`;
- `nalgebra 0.35`, `rayon 1.12.0` and `rand` (verified @ `2573856b`).

Consuming it therefore puts:
- a nightly-only feature,
- a thread pool,
- and an RNG dependency

into the scored core. That breaks the std-only, stable-checkable core in B1 and B5, and threaded float reductions are a determinism hazard for a sealer that must replay byte-for-byte (B4-01 itself demands 3/3 identical replays). B4 conditions the row on "B1 closure and rights gate", and that gate's answer is Oracle-only.

**Disposition: AMEND.** fsci is an oracle (with HiGHS) for B4-02. Production uses a native exact dense simplex at ≤ 64 variables and a native Hungarian assignment, which is ~10² LOC (DESIGN).

## 3 Integration seams

### 3.1 Solvers: B1 "no production MILP" vs B4 "add restricted MILP where indivisibility changes the answer"

B4 is internally split:
- §0 adds restricted MILP;
- §6.10 confines MIP to "refuters and optional restricted neighborhoods" (dispatch) and "small independent MILP for fixture exactness" (campaigns);
- §6.7 needs a fixed-charge master for siting;
- none of these names an admissible production MILP solver.

| Flagship decision | B4 | B1 | What holds |
|---|---|---|---|
| FC-1 dispatch | rolling insertion/repair; assignment where separable; MIP as refuter | `assign` inside B4's heuristic; no MILP | **Agree.** No MILP in the hot path; restricted time-space MILP only via ADR (§2.5) |
| FC-2 campaigns (≈ 1,872 vars, 52 outage + 312 changeover binaries per B1's Fermi) | constructive / fix-and-relax; "integrate only that master/recourse decision" if a make-buy flip is missed (bet 3) | outage enumeration × PDLP + fix-and-relax; HiGHS oracle; GATE-SOLVE-02 ≥ 40/50 within 2 % | **Agree on the path.** B4's bet 3 must name its solver; until then it is the same ADR (B1 KILL-DECOMP) |
| Terminal siting (50–100 candidates) | binary openings in a budgeted fixed-charge master with recourse cuts | greedy add/drop/interchange + Lagrangian bound; HiGHS on ≤ 30 sites, gap ≤ 3 % | **B1's form holds by default.** C(30,3) = 4,060 is enumerable, but C(50,5) = 2,118,760 and C(100,5) = 75,287,520 are not, and fsci's MILP (dense, 2,048 nodes, no deadline) cannot be trusted on a fixed-charge master (C6, row 8). |

**Resolution.**
- Rewrite B4 §0 as "restricted MILP as oracle and refuter; production use only through B1's KILL-DECOMP ADR".
- Make B4's Benders-style master the *oracle* formulation, and B1's heuristic plus Lagrangian bound the production solver.
- Bias note: I authored B1. The decisive facts here are rows 8 and 14 and C6, all primary.

### 3.2 Acceptance semantics: C94 discharge limit (B3 gate vs B6 priced outcome vs B4 hard gate)

| Pass | What it says |
|---|---|
| B3 | "discharge complete within the stated limit" passes; "exceeded and discharged" is a violation (B3:385) |
| B6 | Conduct is gated: no release without a recorded limit (FCONC-REF-133), and no discharge past the limit without the purchaser's recorded acceptance. The late outcome is priced at the sealed rejection hazard (B6:595–598). |
| B4 | "Missing terms ⇒ request completed order terms and hold"; capture "approved extensions"; never reset age or infer an override (§6.4) |

**⊘ resolution.** The three are layers of one rule, not rivals:

1. **Plan time.** Every plan schedules discharge within the limit. This is a hard constraint in B4's planner, which is B4's position.
2. **Release.** A load is not released without a recorded limit. B4's "hold" is B6's FCONC-REF-133.
3. **Discharge.** A load past its limit discharges only with the purchaser's recorded acceptance. B4's "approved extensions" must mean exactly this. B3's row lacks the acceptance path and should adopt B6's wording.
4. **Outcome.** Rejection or acceptance at the jobsite is a `ContractOutcome` priced in truth cash (B6).

B4 needs only one change: rename "approved extensions" to the purchaser's recorded acceptance and link it to B6's refusal code. **UPHOLD with that edit.**

### 3.3 Season ladder and build order

- **B4's gate milestones violate both build orders.** B3's ladder is Pour (M0–M1) → Quality/Commercial (M2) → FC-2/3/4 (M3). B5's is `Micro-Drum-01` (M1) → full FC-1 and FC-2 (M2) → FC-3 and FC-5 (M3). B4's M0 battery (§2.4) is on neither path.
- **B4-05 fits B2's slow clocks.** It runs 20 independently built counterfactual worlds at M2, which suits B2's resolution lags because it tests reversals in static fixtures, not learned skill. B3's T-C3 puts kiln campaigns at 12–18 months, so FC-2 skill cannot be confirmed inside a Pour-scale season. B4 never claims it can.
- **No conflict on B3's 4× rule.**

### 3.4 Licence rider: does B4's stance stop the gym evaluating anything?

**B4's stance.** B4 is the outlier. Until owner and counsel rule, "only independent mathematics/known answers and rights-cleared oracle verification feed any evaluation build" (§6.10).

**What the rider says** (row 12):
- it grants "no rights … to any Restricted Party";
- it bars making the software available "to or for any Restricted Party";
- it counts an "evaluation harness" as use.

On its face, it does not restrict the licensor's own evaluation of controllers that are not hosted by a Restricted Party. Whether evaluating an RP-hosted agent is "for the benefit of" an RP is the counsel question that B1's switch isolates. This is not a legal reading.

**The other passes agree with B1:**
- B3 refuses RP-hosted controllers (B3:649);
- B5's OPEN-SUB-RIDER "never blocks M0 exit" (B5:372);
- B7 says "B1 owns the switch" (B7:899).

**What B4's stance would remove if taken literally:**
- fmine-lp PDLP and fnx network simplex (B4's own §6.10 rows 2–3);
- B1's lifted det, BLAKE3 and Philox in the sealer;
- asupersync in the shell, which carries the same rider.

The gym would have no runtime and no solvers until a ruling. **AMEND:** adopt B1's per-activity, per-provider switch.

**E001.** QoR (b) asks for "a gym in which AI agents manage cement and concrete assets".
- Under `unruled`, the Claude- and GPT-family agents the owner most plausibly means are exactly the refused class.
- Until the licensor (the owner) signs one `permitted` or `permitted-scoped` row, the gym evaluates only non-RP agents and baselines.
- This is a power-sizing risk for B3 and B5, not a B4 defect.
- This cross-exam was itself produced by a Restricted-Party model.

### 3.5 The scored object in reality (B7 configuration = B3 artifact = B4 policy?)

- **B4's A is configuration-expressible.** FCFS, nearest qualified truck/plant, spacing and hold rules, and a load-size table are the kind of parameters an incumbent engine exposes (B4 §6.3; B7:155–158). Which parameters a given vendor exposes is FACT[U] (B7:434).
- **B4's C is not.** It is an engine (§2.1).
- **B3's `AgentBundle`.** An Event-clock artifact it authors at D/W/Q/Y epochs qualifies only if the artifact's primitives are incumbent-expressible (B3:23, :119; B7:182–183).

**Requirement.** Define a `ConfigSurface` for each incumbent class.
- Every real-lane-eligible PolicyArtifact must type-check against it.
- C's lift is reported both raw (Sim only) and distilled into the `ConfigSurface` (GATE-DISTILL-01).

Without this, B3's receipt and B7's ratified object are different objects, and the transfer claim at B7:170 fails.

### 3.6 Multi-firm worlds and pricing

- **"Rival seats" (AMEND).** B4 §6.9 forbids shared price adjustments "between rival seats".
  - B6 INV-FENCE-3 allows exactly one agent-controlled firm per run, with rivals as frozen `RivalPolicy` artifacts.
  - B3 promotes only `SingleAdaptiveSeat`, with Δ computed in every run.
  - B4's "independent finite-capacity differentiated sellers" fit as a `RivalPolicy` family, but the word "seats" must go.
  - FC-5's "several producer seats" are frozen policies too (B6 OPEN-B6-05).
- **`quote prepare` and own-tenant win/loss (AMEND).** On a real lane these are price prescriptions, which B6 refuses pending counsel (B6:39). `quote prepare` should be Sim-only, with real-lane output limited to intervals and scenarios, as B4 §6.9 already does for unsupported cases.
- **The elasticity band, a B6 defect that B4 exposes.** B6 calibrates rivals to demand elasticity in [−0.8, −2.1] (B6:708).
  - Miller–Osborne's verified aggregate −0.02 (median year) and firm-level −3.22 (row 20) both lie outside that band, so it is not universal.
  - Register FRR and Miller–Osborne as competing `RivalPolicy` calibration families, with a rank-stability check (B4 §6.11 bet 4).

### 3.7 The wedge: `Micro-Drum-01` vs B4's solver needs and B1's crate map

- **Solver needs at M1.** At 3 plants, 35 trucks and 113 loads/day, B4's dispatcher needs only assignment and insertion. No LP, flow or MILP is needed at M1, so B4-03's 60–150-truck budget is a stress test (§2.4).
- **Crate pressure.** B4 keeps `fconc-ops`, `-plan`, `-supply`, `-net` and `-market` as modules "until B1 fixes the workspace boundary" (§6.2), so it adds none. The modules map as:

  | B4 module | B1 crate | B5 crate |
  |---|---|---|
  | `ops` (FC-1 part) | `fconc-world::rmx` | `fconc-drum` |
  | `plan` | `fconc-solve` | `fconc-drum`'s assignment module (M1) |
  | `supply`, `net`, `market` | modules of `fconc-world` | none before M2 |

  B1 and B5 each propose ≤ 12 crates, but different sets: B5 has `fconc-ticket`, `fconc-cylinder` and `fconc-drum` and no solver crate. That conflict is for the adjudicator.
- **Power.** There are three M1 gates for one claim (§2.3). Use one, owned by B3.

### 3.8 Books

- **Revenue recognition is a book matter.** B4's "recognize delivered receipts on verifiable customer terms" (§0) matches R4's ASC 606 table: ready-mix fees are part of the delivered load's transaction price (R4:626), and bulk cement is point-in-time at control transfer (R4:622).
- **Postings match B7's truth ledger.** B4's §6.2 "money and mass legs post on realized events, once", with outside cash and no internal transfer prices, is B7's truth-ledger rule.
- **⊘ wording fix.** Recognition belongs to the agent subledger (`fconc-tickets`) and FA books. The score is the sealer's truth cash, with receivables marked at sealed collection (B3:356; B7:803–807). B4 §0 should say "post delivered receipts to the truth ledger; recognition is a book view".
- **FA.** B4 nowhere calls FA per episode. **UPHOLD.**

### 3.9 ID collisions

- **Exploit and flag namespaces.** `grep` finds no `PX-`, `FOIL-` or hard-false-flag identifiers in B4, so B4 is clean on the R2/R4 PX-CON collision and on B6's eight-flag set.
- **Gate IDs (AMEND).** B4's gate IDs `B4-01…B4-06` are pass-scoped and will not survive into a plan. Rename them `GATE-OPS-01…06`.
- **Fixture families.** Give B4's 12 fixture families IDs (`KA-OPS-01…12`) and cross-reference them to R2 PX-CON rows. For example, family (5), "recorded water authority", tests PX-CON-11, unauthorized field water.

## 4 Disposition table

| ID | Target verdict | Disposition | Decisive evidence | Plan action |
|---|---|---|---|---|
| H-B4-A `bb-d8v.1` | DOWNGRADE | **UPHOLD** | Toy A reproduces (row 1); A = BL-C2 | Baseline, fallback and the configuration-shaped real artifact |
| H-B4-B `bb-d8v.2` | KILL | **AMEND** (grounds) | CSR 14–149 MiB (C4); Durbin–Hoffman (row 14); no admissible MILP (row 8) | Kill on solver admissibility and time-scale decomposition; conditional RESURRECT via B1's KILL-DECOMP ADR |
| H-B4-C `bb-d8v.3` | SURVIVE (am.) | **AMEND** | B7:653; B3:119 | Sim controller and BL-C3; real value only via GATE-DISTILL-01 |
| H-B4-D `bb-d8v.4` | SURVIVE (am.) | **AMEND** (✂) | Single-writer reducer; no desk order | Keep holds and witness; no version/retry in kernel; desk tie-break |
| H-B4-E `bb-d8v.5` | KILL | **UPHOLD** | Row 1 | As B4 |
| B4-01 | TARGET | **AMEND** | Families 8–12 are FC-2/3/4 | M0 = 1–7; stage the rest |
| B4-02 | TARGET | **AMEND** | Worlds not built at M0 | Merge with GATE-SOLVE-01; 1e-9 exact, 1e-7 PDLP; stage |
| B4-03 | TARGET | **AMEND** (⊞) | B5:194 | `Micro-Drum-01` plus a 150-truck timing fixture; ≲ 0.6 % fallback target |
| B4-04 | TARGET | **AMEND** | C1–C2 | Drop the point clause; one truth-cash primary under B3 |
| B4-05 | TARGET | **UPHOLD** | Static reversals | — |
| B4-06 | TARGET | **AMEND** (⊞) | 10⁴/10⁵ = B1 H-NS-SCALE-A; national month ≈ 4.3 × 10⁴ / 1.25 × 10⁶ (my B1 Fermi) | Add the second scale point or justify |
| §0 "restricted MILP" | DESIGN | **DOWNGRADE** | §6.10 names no solver | Oracle/refuter; production only via ADR |
| §6.2 modules | DESIGN | **AMEND** | §3.7 | Map to B1/B5; no crates before M2 |
| §6.2 money legs; recognition | DESIGN | **UPHOLD** + wording | R4:622, 626; B7:803 | Truth ledger posts; recognition is a book view |
| §6.3 dispatch loop | DESIGN | **UPHOLD** | — | Add a 5-min sweep to the grid (row 14) |
| §6.4 HOS / returns | FACT/DESIGN | **UPHOLD** | Row 17; C1798 [U] | — |
| §6.4 legal payload | FACT/DESIGN | **AMEND** | C5 | Declare axle configuration and permit; flag B3:383 |
| §6.4 C94 | FACT/DESIGN | **UPHOLD** + edit | B6:597 | "Approved extensions" = purchaser's recorded acceptance |
| §6.5 economics | FACT | **UPHOLD** | C0, rows 2–4 | — |
| §6.6 raw blend | DESIGN | **UPHOLD** / **AMEND** solver | §2.8 | Native exact simplex; fsci as oracle |
| §6.6 kiln…make-buy; §6.7 flow | DESIGN | **UPHOLD** | — | — |
| §6.7 siting master | DESIGN | **AMEND** | C6; row 8 | Heuristic + Lagrangian; MILP oracle on ≤ 30 sites |
| §6.9 seats; `quote prepare` | DESIGN | **AMEND** | B6 INV-FENCE-3; B6:39 | Frozen `RivalPolicy`; real-lane price refusal |
| §6.9 elasticities | FACT | **UPHOLD** | Row 20 | B6's band carries both families |
| §6.10 consume fsci | DESIGN | **AMEND** | §2.8 | Oracle only |
| §6.10 rider posture | OPEN | **AMEND** | Row 12; §3.4 | Adopt B1's per-activity switch |
| §6.10 certificate | DESIGN | **UPHOLD** | — | B1 adopts "certified infeasible needs a ray" |
| §7 falsifier (b) | — | **UPHOLD** | — | — |

## 5 Decisive premises for the adjudicator (8 cheap checks)

1. **Durbin–Hoffman.** Does the Crossref abstract for `10.1287/opre.1070.0459` read "solved to within 1% of optimality every five minutes … time-space network with integer side constraints"? If so, H-B4-B's kill must rest on solver admissibility, not infeasibility.
2. **CSR size.** nnz = 619,200 × (1 + occupancy) at 12 B/nnz gives 14–149 MiB, against 17.40 GiB dense. If so, the memory receipt is a strawman.
3. **B4-04's point clause.** If est ~ N(0.05, se), then P(est ≥ 0.05) = 0.5 for every se. If so, B4-04 must be rewritten.
4. **B7's dispatch reach.** `grep -n 'Dispatch assignment and release timing' analyses/B7_agency_assurance_books.md` should return line 653, "never per load". If so, H-B4-C is Sim-only.
5. **Wedge scale.** `sed -n '139p;194p' analyses/B5_wedge_data_twin_premortem.md` should show 3 plants, 35 trucks and 113 loads/day at M1, against B4-03's 5–12 sites and 60–150 trucks.
6. **fsci closure.** `sed -n 1p frankenscipy/crates/fsci-linalg/src/lib.rs` should return `#![feature(portable_simd)]`, and `fsci-sparse/Cargo.toml` should list nalgebra and rayon. If so, fsci-opt cannot enter the core.
7. **Rider scope.** In `sed -n 24,43p franken_mining/LICENSE`, do the restrictions attach to Restricted Parties and to provision "to or for" them? If so, B4's blanket exclusion of lifts is broader than the text. This is a scope check, not a legal ruling.
8. **Payload.** 28,000 + 8.5 × 3,950 = 61,575 lb, which exceeds 51,000 lb (3 axles, 20 ft) and 58,667 lb (4 axles, 25 ft). If so, FC-1 worlds must declare axle configuration.

## 6 Bead updates

The five B4 beads `bb-d8v.1…5` were updated from this workspace with `br update <id> --description-file <scratch file>`. Each file holds the old description plus one line `cross_exam: X3 <disposition> <one line>`. The receipt is below.

| Bead | Disposition | `br update` | Verified last line |
|---|---|---|---|
| `bb-d8v.1` (H-B4-A) | UPHOLD | ok, first try | `cross_exam: X3 UPHOLD …` |
| `bb-d8v.2` (H-B4-B) | AMEND (kill grounds) | ok, first try | `cross_exam: X3 AMEND kill grounds …` |
| `bb-d8v.3` (H-B4-C) | AMEND | ok, first try | `cross_exam: X3 AMEND C is the Sim controller …` |
| `bb-d8v.4` (H-B4-D) | AMEND | ok, first try | `cross_exam: X3 AMEND keep expiring holds …` |
| `bb-d8v.5` (H-B4-E) | UPHOLD | ok, first try | `cross_exam: X3 UPHOLD …` |

There were no lock errors. Design-element dispositions (§4 rows beyond the five hypotheses) have no beads of their own and are recorded only here.
