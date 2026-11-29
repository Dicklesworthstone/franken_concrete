RESULT_STATUS: MATERIAL_INCREMENT

# P00-BASELINE — Baseline claim map for FrankenConcrete

Run `20261128T204029Z` · Assignment `P00-BASELINE` · Prompt 1 (Baseline Claim Mapper), with the Shared Integrity Block in force.
All claims below are raw-author status **PROPOSED**. Nothing here is audited. Claim IDs are provisional (`P00-Cnn`).

## Inspection record (what this pass actually examined)

- `MOR_CASE.md`, read in full (E001–E365, AS-01–AS-10, PU-1–PU-10).
- `deep-research-result-chatgpt.md` (DR), read in full (271 lines).
- `deep_research_prompt.md` (DRP): headings, the opening and §20–§22 (DRP:1-30, 392-476).
- The executive summaries of R2–R7 (`planning/research/`): R2:45-163, R3:24-138 and 677-700, R4:28-129, R5:75-189, R6:59-169, R7:39-162. Bodies were not read line by line.
- Owner facts, re-verified in the session transcript `~/.claude/projects/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf.jsonl`:
  - the first user message (2026-11-28T18:48:27Z), which is E001;
  - the AskUserQuestion at 18:50:01Z and its answer at 18:58:37Z, which is E002. The options shown were "Cement & concrete (Recommended)", "Aggregates, as written" and "Combined heavy materials". The owner chose the first.
- Direct, read-only spot-checks in sibling repos (re-done, not taken from the case):
  - `asupersync/LICENSE:1, 18-39 @ a97b22e9`: rider text verified verbatim (E119–E121).
  - `asupersync/src/lib.rs:236-239 @ a97b22e9`: `lab` is gated behind `full-runtime` (E106).
  - `franken_mining @ e299445c`. **HEAD has moved past the case pin `11c5ca27`.** `crates/fmine-gen/src/harness.rs` (`pub fn new(seed_root, harness_tag)`) and `crates/fmine-gen/src/seal.rs` (`mint` = BLAKE3 of `"FMINE-SEAL-V1:"` ‖ seed ‖ tag) are unchanged in substance (E053, E054).
  - `frankenscipy @ 2573856ba`. **HEAD has moved past `60b91bf1`.** `MilpOptions` at `crates/fsci-opt/src/lib.rs:1437-1447` still has no time limit, and `max_nodes.unwrap_or(2_048)` is at `:1800` (E176).
  - `franken_accounting/registries/units.toml @ a9b50b3e`: currency units, then the rest per E169.
  - `frankensim/crates/fs-qty/src/lib.rs:15-21 @ 09fa00f3`: `#![feature(generic_const_exprs)]` (E127).
  - `frankensqlite/Cargo.toml:218`, `Cargo.lock:158-160 @ 5a1713826`: asupersync 0.7.0 from the registry, no `[patch]` (E181). `fastmcp_rust/Cargo.toml:43-44`: `=0.6.2` (E182).
  - **New, not in MOR_CASE:** `frankensim/AGENTS.md:235-265 @ 09fa00f3`, clean against HEAD. These are the owner-agreed operating rules and the accepted-work menu.
  - **New, not in MOR_CASE:** `frankensim/docs/MATERIAL_DATA_EXPANSION_PLAN.md:310, 365 @ 09fa00f3`, clean. This is the open "one named concrete mix" item.
  - **New, not in MOR_CASE:** `franken_aggregates/COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md`, 9,890 lines, mtime 2026-11-28 16:37 −0500. It postdates E096, which said no assembled plan existed. Checked by `grep` and by reading lines 1-25, 234, 320, 417, 476-486, 502, 554, 3196-3204, 7396-7421 and 7540.
- One independent execution: an ACI 318 acceptance Monte Carlo (stdlib, seed 4242, 100,000 trials). The script is `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-concrete/17817593-6063-4605-b28f-cb6731c9abcf/scratchpad/p00/mc_accept.py`, run with `python3 -I`. Its outputs are quoted in P00-C19. It is in the scratchpad and may be cleared; the rule and inputs are stated there so it can be re-run.
- **Not done:**
  - no builds or cargo commands;
  - no external re-fetches;
  - no reading of `planning/brenner/`, `planning/idea_wizard/`, other `.mor/` raw outputs, or the sibling `.mor`/`MOR_CLAIMS` files;
  - `planning/STATE.md` was read once for context only. Its "key cross-report flags" are lead notes, not evidence, and no claim rests on them.

---

## DECISION MODEL

### Load-bearing factual propositions

| # | Proposition | Claims |
|---|---|---|
| F1 | The owner's requirements are explicit on substrate (asupersync, the franken suite, FrankenSim and its matdb), on the national twin, on free data and on agent autonomy. They say nothing on the authority model, the first region or the loss ordering. | C01, C02 |
| F2 | One licence rider, which names Anthropic and OpenAI and lists "evaluation harness" and "benchmarking" as use, covers every suite repo FrankenConcrete could consume or lift. Choosing among suite components does not change which text governs. | C04, C05 |
| F3 | At the evidence date, the suite cannot form one Cargo closure. The causes: the asupersync 0.5 / 0.6.2 / 0.7.0 skew; frankensim unpublished and nightly-bound; franken_accounting RED, with no mass or volume units. | C07, C08, C11 |
| F4 | Upstream holds almost no cement or concrete science, and frankensim's owner-agreed rules accept card data and oracle tests, not new leaf laws. The physical core is therefore mostly new work. | C13, C14, C16 |
| F5 | The honest-gym mechanism has no code precedent. Mining's in-code seal is derivable, so a process boundary must be built. | C17, C18 |
| F6 | Concrete has quantified, industry-wide gaming surfaces: overdesign and overbatching. Naive scoring either rewards them or rewards cutting margins into acceptance failure. | C19, C20 |
| F7 | Within a 24–36-month program, real-world-scored claims are confirmable only on fast public lanes or on operator data. Sim claims are family-conditional. | C21, C22 |
| F8 | Free data give national identity, location, ownership spells and district control totals. They give no plant-level output. Ready-mix can be counted but not listed. | C23, C24, C25 |
| F9 | The owner's report is REPORT-grade: five facts are contradicted, three worked examples are underdetermined, and its workbook is unreachable. | C26 |
| F10 | The aggregates seam is undefined from the aggregates side at its assembled plan. | C29 |
| F11 | The model project shows the "breadth before one trusted loop" failure in detail. | C33 |

### Attributed values, constraints and loss asymmetries

- **Owner-attributed** (E001, E002 and the transcript):
  - long-horizon "most productive use and money";
  - autonomous end-to-end agent management with "massive performance improvements";
  - built on asupersync and the franken suite;
  - "really leverage and expand" FrankenSim's matdb;
  - a national twin with distances to markets;
  - free US and Canadian data;
  - cement and concrete scope, with aggregates interoperating, and the combined plan declined.
- **Owner-agreed, in a sibling:** frankensim's 2026-11-09 operating rules (`frankensim/AGENTS.md:235-265`) bind any upstream contribution (C14).
- **Machine rules** (E006): no deletion and no destructive git, among others.
- **Case-builder-authored, not owner-ratified:** the seven-item loss ordering, the exclusions other than aggregates, and the "measured honestly" phrasing (MOR_CASE:56, 70-84). Nothing in E001 or E002 ranks them (C02).
- **External constraints**, legal facts and not owner values: the licence rider (C04), data licences (C27), antitrust precedent (C32) and the OT safety boundary (C31).
- **Asymmetry with evidence behind it:** persisted formats harden fast. Mining's pushed commit could not be rewritten, "public history is never rewritten" (E042), and its round-7 audit found defects frozen into 87 closed beads (E041). That supports treating early format choices as costly to reverse. The specific "months 0–3" window is the case builder's estimate.

### Unknowns capable of reversing the answer

| # | Unknown | Claim |
|---|---|---|
| U1 | The licence-rider ruling for a gym that evaluates Restricted-Party agents. This can flip whether the gym may run Claude or GPT agents at all. | C06 |
| U2 | The owner's meaning of "built on asupersync" and the owner's loss ordering. These can flip the posture and how ambitious the first loop is. | C02, C03 |
| U3 | Which cementitious physics may land upstream. This can flip where the physical core lives. | C15 |
| U4 | The gym's unit of work, its within-unit correlation, and whether acceptance failure is a requirement or a priced consequence. These can flip whether honest confirmation is affordable. | C20, C22 |
| U5 | The national twin's role. This can flip the build order. | C28 |
| U6 | Ownership of the aggregates seam and of co-product quarries. This can flip the scope boundary. | C30 |
| U7 | The first trusted loop. | C34, with options C35–C37 |
| U8 | Whether one asupersync package id is achievable with fsqlite at a git rev (R5 H-FSQL-GIT). This can change the closure count. | C07 |

---

## CANDIDATE CLAIMS

### A. Values and authority

**P00-C01 · value**
- **Statement.** The owner's attributable objectives for this project are:
  - (i) a bottom-up simulation and "gym" for "doing and studying all aspects", to make "the most productive use and money over the long term";
  - (ii) the "optimal agent-intuitive, agent-ergonomic, agent-legible system" for agents "to manage entire … companies and assets/equipment end to end autonomously";
  - (iii) "built on asupersync and the franken suite";
  - (iv) "really leverage and expand on frankensim and frankensim's existing elaborate materials database";
  - (v) a digital twin of "the entire … system across the US … how far each is to important markets";
  - (vi) attention to free US and Canadian government and regulator data;
  - (vii) cement and concrete scope, with aggregates "an upstream input designed to interoperate with franken_aggregates rather than duplicate it". The owner chose this over both "Aggregates, as written" and "Combined heavy materials".
- **Scope and horizon.** The whole program. The template's word "aggregates" is resolved by E002.
- **Evidence.** E001, E002. Transcript first user message (2026-11-28T18:48:27Z). AskUserQuestion options and answer (18:50:01Z → 18:58:37Z).
- **Inference.** Direct quotation. The template was written for aggregates, so (i)–(vi) are mapped onto cement and concrete by E002's ruling.
- **Resolution or reversal.** The owner restates or amends the objectives. A new owner message overrides.
- **Materiality.** This is the governing value set for every posture, scope and wedge choice.
- **Uncertainty.** Low on the wording. The mapping of template phrases onto cement and concrete is moderate, because the owner wrote them for another industry.

**P00-C02 · question** (value authority)
- **Statement.** The Decision Contract's seven-item loss ordering, its exclusions other than aggregates, and the phrase "performance that can be measured honestly" are case-builder framings. No owner statement ratifies them. Will the owner ratify the ordering, in particular that an exploitable gym (loss 1) costs more than missing the upside (loss 7)?
- **Scope.** The Decision Contract (MOR_CASE:56, 70-84).
- **Evidence.**
  - MOR_CASE:56 and 77-84 carry no E### attribution for the ordering.
  - E001's emphasis is on autonomy and "massive performance improvements". It does say "doing and studying", which implies measurement but sets no priority.
  - The owner's approval of sibling plans is indirect: E042, a push at the owner's instruction; E051, an "owner-approved" pin move; E059, the owner rejecting LoC budgets.
- **Inference.**
  - This matters because the same evidence supports two readings. A conservative first loop (C35) serves losses 1–3; a more ambitious agent-management first loop (C36) serves loss 7.
  - Sibling doctrine (E070–E076) leans toward loss 1, but it is not this owner's FrankenConcrete instruction.
- **Resolution or reversal.** The cheapest step is one owner confirmation of the ordering and the exclusions. If the owner ranks upside first, the gym-honesty gates remain necessary for any claim, but the build order weighting changes.
- **Materiality.** High. The ordering arbitrates the wedge (C34) and the real-world authority boundary (PU-7).
- **Uncertainty.** That the ordering is unattributed: low. The owner's eventual answer: unknown.

**P00-C03 · question**
- **Statement.** What does the owner's "built on asupersync and the franken suite" require? The candidates are:
  - (a) transitive linkage only, which is what mining achieved;
  - (b) a non-test `asupersync::Cx` call path in the product (the aggregates criterion);
  - (c) the simulation itself running on asupersync's LabRuntime.
- **Scope.** The main product closure. The horizon is M0–M2.
- **Evidence.**
  - E050 and E051: mining has zero `asupersync::` call sites; asupersync arrives only through fsqlite; the runtime and lab are home-made.
  - E080, forestry L3: "'Consume, never fork' became 'consume nothing'".
  - E098: aggregates requires a non-test Cx call site.
  - The aggregates plan: `franken_aggregates/COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:417` (BET-4, "Consuming asupersync `=0.7.0` for real (one `Cx`, LabRuntime determinism)") and `:554` (wt 2026-11-28 16:37).
  - E117: spawn and join cost 12–23× tokio.
- **Inference.**
  - (a) satisfies the letter of "built on" but repeats the lesson the siblings name.
  - (c) collides with per-task cost at simulation event rates (C09).
  - (b) is the sibling convergence point. It is not an owner statement.
- **Resolution or reversal.** The owner picks (a), (b) or (c), or names an admission witness. Answer (c) would reverse the "own event queue" design option that R5 proposes (R5:79-84; R5 finding 4).
- **Materiality.** High for loss 4 and for the DES architecture.
- **Uncertainty.** That siblings converge on (b): moderate, from plan text. The owner's intent: unknown.

### B. Licence rider

**P00-C04 · observation**
- **Statement.** asupersync's LICENSE is titled "MIT License (with OpenAI/Anthropic Rider)". It:
  - defines Anthropic, PBC and OpenAI, L.L.C. (with their affiliates and agents) as Restricted Parties;
  - grants them "no rights … absent the express prior written permission" of the named licensor;
  - defines "use" to include "executing, benchmarking, testing, analyzing … or incorporating the Software or any Derivative Works into any … evaluation harness, or pipeline for machine learning or other automated systems".

  The same text (copyright line aside) is in frankensim, franken_mining, franken_accounting, frankenscipy, franken_networkx, frankensqlite, fastmcp_rust and frankentui. In all, 205 of 232 LICENSE files under `~/projects/*/` contain the rider title.
- **Scope.** The suite at the commits read. The horizon is the current licence text.
- **Evidence.** `asupersync/LICENSE:1, 18-39 @ a97b22e9` (re-read this pass); E119–E123.
- **Uncertainty.** Low for the text and the coverage. This claim makes no legal reading.

**P00-C05 · deductive**
- **Statement.** Choosing among suite postures (Consume, Lift, Subprocess, Oracle, Pattern) does not change which licence text governs a FrankenConcrete gym built from suite code. The rider question can be closed only by:
  - (a) the licensor's written permission;
  - (b) a counsel reading that the gym's use falls outside the rider;
  - (c) using no suite code at all.

  Option (c) contradicts owner objective C01(iii).
- **Premises.**
  - P1: every suite repo FrankenConcrete could consume, lift or run carries the identical rider (E123).
  - P2: the rider covers "the Software and all Derivative Works" (LICENSE:41-44) and defines Derivative Works by "applicable copyright law" (LICENSE:29-32).
  - P3: the rider's "use" list names executing, benchmarking, testing and evaluation harnesses (LICENSE:34-39).
- **Inference.** Under P1, swapping one suite component for another leaves the same text in force. Whether a lifted copy is a "derivative work" is deferred to copyright law by P2's own wording. So posture choice changes the legal question only through that reading, which is outside this analysis (E192).
- **Assumptions.**
  - FrankenConcrete's own code will carry the same LICENSE, following the owner's pattern (E123: 205/232). This is not verified for a repo that does not exist yet (E005).
  - "Pattern" (design only, no code) is not a derivative work. That is a legal assumption and is flagged as such.
- **Alternative or defeater check.** If Pattern-only reimplementation of every suite capability counted as non-derivative, (c) would be partly satisfiable. That still forfeits C01(iii), and mining refuted "reimplement everything" on cost (E029). No other route was found: checked E119–E123, E192 and the aggregates plan's ADR-LIC-01 (`franken_aggregates/COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:196, 7417-7421, 7540`), which gates the question but does not resolve it.
- **Resolution or reversal.** A countermodel would be a suite component FrankenConcrete needs whose LICENSE lacks the rider. None was found among the eight checked.
- **Fact recorded without a legal reading.** This P00 pass was carried out by an Anthropic model that read and analyzed rider-licensed files, as was the evidence pass (MOR_CASE Part B notes).
- **Materiality.** High: loss 5. It also directly affects gym goal (b) if the agents under test are Claude or GPT.
- **Uncertainty.** Low for P1 and P3. The legal effect is deliberately not assessed.

**P00-C06 · question**
- **Statement.** Does the licensor named at `asupersync/LICENSE:24-27` permit FrankenConcrete's gym to execute, benchmark or evaluate agents operated by Restricted Parties? This includes Anthropic models such as the one producing this analysis. If so, in what written scope?
- **Why pivotal.**
  - **If no:** the gym's evaluated-agent roster must exclude Claude and GPT agents, and the planning workflow itself may need review.
  - **If yes:** a recorded OWNER evidence row closes OPEN-RIDER-type gates.
  - **If undecided:** the siblings' fail-closed defaults apply (E192; aggregates ADR-LIC-01).
- **Evidence.** C04, C05. E192 (mining RISK-17; forestry ADR-SUB-09). R5 finding 20 (R5:183-189).
- **Inference.** The rider makes written permission from the named licensor the explicit exception (LICENSE:24-27). Whether the decision owner is that licensor is not established by any E### row. The git author field (E156) and the home directory suggest it, but this analysis does not assert it.
- **Resolution or reversal.** The cheapest step is one owner statement. It should name the licensor relationship and the permitted uses (evaluation of Restricted-Party agents; analysis by Restricted-Party models). Record it as an OWNER evidence row.
- **Materiality.** Potentially decisive for (b).
- **Uncertainty.** The answer is unknown. The cost of asking is trivial.

### C. Substrate and consumption posture

**P00-C07 · deductive**
- **Statement.** At the evidence date, no single Cargo graph can hold both fastmcp-rust 0.14.0 and asupersync 0.7.0 with one asupersync package id. Two further constraints follow:
  - any build that links crates.io fsqlite or fsqlite-core 0.5.1 also pulls asupersync 0.6.2;
  - FA in-process would bring 0.5.0.

  An MCP surface therefore needs its own closure or process, and FA must run out of process, unless upstream pins move.
- **Premises.**
  - fastmcp-rust 0.14.0 requires `=0.6.2` as a non-optional normal dependency (E182; `fastmcp_rust/Cargo.toml:44` re-read).
  - fsqlite-core 0.5.1 on crates.io requires `^0.6.2` as a non-optional dependency (E180).
  - fsqlite HEAD declares `0.7.0` from the registry with no `[patch]` (E181; re-read at `5a1713826`).
  - FA pins `=0.5.0` at git `78b64636` (E167).
  - For 0.x crates, 0.6 and 0.7 are semver-incompatible, so Cargo resolves them as distinct packages. This is standard Cargo behaviour and was not executed here.
- **Inference.** Two incompatible requirements on one crate give two package ids. Mining's own comment states the consequence: "a Cx from one asupersync version is not a Cx of another" (`fastmcp_rust/Cargo.toml:43`).
- **Assumptions.** No `[patch.crates-io]` forces one source across incompatible requirements. Mining did force one at 0.6.2 (E190), but only because nothing in its closure required 0.7.0.
- **Alternative or defeater check.** R5's H-FSQL-GIT: pinning frankensqlite at a git revision plus asupersync `=0.7.0` may give one id for the storage path (R5:86-89). This narrows the claim for fsqlite, not for fastmcp or FA. Sibling topology is consistent: forestry, aggregates and oil refining all isolate MCP and FA (E090, E098, E191).
- **Resolution or reversal.** Run `cargo tree -d -e normal` on a scratch workspace through `rch`, at M0, as R5 proposes. The claim is reversed for fastmcp if a fastmcp release on 0.7.0 is published.
- **Materiality.** Loss 4. It fixes the minimum process and closure topology.
- **Uncertainty.** Low for fastmcp and FA. Moderate for fsqlite until the scratch test runs.

**P00-C08 · observation**
- **Statement.** At the evidence date, frankensim cannot be a normal versioned Cargo dependency of a FrankenConcrete closure built on the suite toolchain, because:
  - none of its crates is on crates.io (E133);
  - fs-qty needs `generic_const_exprs` on `nightly-2026-07-06`, against the suite's `nightly-2026-08-31` (E127, E103);
  - its manifests use out-of-repo `../../../` path dependencies (E129);
  - its asupersync records disagree (committed lock 0.6.2, working-tree lock 0.7.0, `constellation.lock` 0.5.0; E130);
  - fs-material and the physics crates reach asupersync through fs-exec (E131, E132).

  matdb, however, is consumable as a data format, as mining does with `frankensim.matdb-manifest.v1` and no Cargo dependency (E062).
- **Evidence.** E062, E127–E133. fs-qty re-read at `crates/fs-qty/src/lib.rs:15-21 @ 09fa00f3`.
- **Alternative or defeater check.** fs-matdb, fs-evidence and fs-thermochem are async-free (E131), but they still depend on fs-qty (E132), so the nightly constraint remains. Mining's four-ground refutation of a path or git dependency (E029) matches this.
- **Materiality.** Loss 4 and loss 6. It bounds what "leverage frankensim" can mean in code at M0.
- **Uncertainty.** Low for the static facts. Untested: whether a nightly-2026-07-06 scratch build with one asupersync id would work (R3 lists this as a hypothesis; MOR_CASE Part B notes).

**P00-C09 · deductive**
- **Statement.** If the simulation models each simulated entity-event as an asupersync task spawn and join, runtime overhead alone is 4.4–10.7 s per 10⁶ events. That is p50 with 4 workers, from a task context.
- **Premises.** E117: spawn+join p50 is 4.4–10.7 µs against tokio's 0.30–0.74 µs.
- **Inference.** Multiplication. At R5's design estimate of ≈3.0×10⁶ events per simulated working day nationally (R5 finding 7; a DESIGN figure, not FACT), that is 13–32 s per simulated day before any model work.
- **Assumptions.** The event-rate figure is R5 design arithmetic. Fiber-scope children cost 0.27–0.51 µs (E117), so a fiber-based design would cut the overhead about 10–20×.
- **Alternative or defeater check.** The fiber `scope` path (E117) is a credible defeater for per-task cost. It does not address the lab's virtual-time limits: the `lab` module is gated at HEAD (E106, E107), `exact_dpor` is not in 0.7.0 (E108), and 12 of 24 oracles are fed (E110).
- **Resolution or reversal.** Benchmark one DES tick loop three ways (task-per-event, fiber-scope, Cx-free event queue) on reference hardware via `rch`.
- **Materiality.** Moderate. It informs C03 and the DES design. It does not by itself decide the posture.
- **Uncertainty.** Moderate. The README figures are the vendor's own measurements on unspecified load.

**P00-C10 · observation**
- **Statement.** No franken-suite LP or MILP solver is validated at the scale of daily metro ready-mix dispatch or national network flow. fsci `linprog`:
  - is dense;
  - has no presolve;
  - has a largest HiGHS differential case of 30 rows × 50 variables;

  and fsci `milp` has no time limit, defaults to 2,048 nodes and branches on the first fractional variable. On the network side:
  - fnx's Dijkstra helpers silently map missing, negative or non-finite weights to 1.0;
  - fnx's `network_simplex_int.rs` is std-only, with 15 tests.
- **Scope.** frankenscipy (re-read at `2573856ba`) and franken_networkx at `bfe260bb`.
- **Evidence.** E175, E176 (re-read `fsci-opt/src/lib.rs:1437-1447, 1800`), E178, E179. The scale comparison is R2's representative 8-plant metro at ≈75,300 loads per year, ≈300 per working day over 250 days (E356, DESIGN inputs).
- **Inference.** "Validated at scale" requires a differential or conformance case near the target size, and none exists. This claim does **not** say fsci *cannot* solve such instances; that is untested.
- **Alternative or defeater check.** Lifted `fmine-lp` (PDLP) or `network_simplex_int` could cover the LP and network-flow parts (R5 finding 8). That narrows the gap for flow, not for MILP dispatch or campaign scheduling. NONE_IDENTIFIED for a validated suite MILP after checking E175–E179 and R5 §2.8 (as summarized at R5:146-152).
- **Resolution or reversal.** Run a differential test of fsci `milp` against a HiGHS subprocess oracle on one published dispatch instance. The Kinable 2014 instance licence is unknown (E338); the Tzanetos–Blondin licence rests on R7 (E337).
- **Materiality.** Loss 4. It decides solver posture for the dispatch and campaign gyms.
- **Uncertainty.** Low for the static facts. Actual performance at target scale is unknown.

**P00-C11 · observation**
- **Statement.** At `a9b50b3e`, franken_accounting:
  - self-reports RED (E166);
  - registers 13 units with no mass, volume or energy unit, only single-sided HOUR and EACH (E169);
  - has 8 fixed dimension kinds (E170);
  - has a subledger CLI that drops dimensions other than entity and party (E171);
  - consolidates as a read over one book, without eliminating unrealized intercompany profit (E172);
  - has code anchors only for ASC 330, 810 and 830 (E173);
  - has no domain-pack concept (E168);
  - pins asupersync 0.5.0 (E167);
  - has a dirty working tree of 36 entries (E165).
- **Inference.**
  - FA cannot be the place where cement and ready-mix ton or yd³ balances, or cement→ready-mix intercompany eliminations, are computed.
  - Any loop whose acceptance requires FA-reported consolidated profit is blocked at the evidence date.
  - FA can carry statistical HOUR and EACH quantities and reviewed money summaries out of process. That is R4's design (R4:41-53) and mining's doctrine (E030).
- **Alternative or defeater check.** If FA ships mass and volume units with post-genesis adoption (V12, E169) and a dimension-preserving feed (E171), the block narrows. Nothing in FA's 515 beads requests it (E168).
- **Resolution or reversal.** FA's maintainers accept and land the asks R4 drafts (R4 §3.7). Re-check at the then-current FA HEAD.
- **Materiality.** Bears on AS-07, PU-9 and loss 4.
- **Uncertainty.** Low for the facts. The FA roadmap is unknown.

**P00-C12 · design_option** — score the gym on harness truth, not on reported profit
- **Need.**
  - Accounting policy choices move reported profit without changing cash: LIFO/FIFO, refractory capitalization, absorption, transfer price.
  - Kiln refractory capitalization alone shifts EBITDA by $4.8M in an outage year with an identical four-year total (R4 finding 13, KAT-CON-06).
  - A gym that scored FA-reported profit would reward policy games (loss 1).
- **Mechanism.** S = Σ d(t)·c_t + d(H)·[sealed mark − sealed liabilities] on harness truth cash (forestry ADR-GYM-05, E069). Invariance detectors flip one policy object while holding decisions fixed (R4 finding 18). FA receives reviewed summaries for books only (E030).
- **Supporting claims.** C11, C17, C19.
- **Assumptions.** Harness truth cash can be defined independently of FA. Tax-conformity effects (for example LIFO conformity) are registered exceptions.
- **Breakpoints.**
  - A terminal-mark rule that "yields +20–30% with no management content" (E069) must be guarded.
  - The mark must be priced off a path no candidate action moves.
- **Prototype or test.** Compute two runs with identical decisions and different policy objects. Pre-tax truth cash must be bit-identical (R4 finding 18).
- **Promotion threshold.** All registered invariance detectors pass, and the forestry foil "liquidate at T" class does not beat the reference (E076 pattern).
- **Retirement threshold.** A management objective the owner names that cannot be expressed in truth cash plus a mark (for example carbon commitments as requirements). Revisit C02.
- **Uncertainty.** Moderate. The design is sibling plan text only (E065–E076); no code exists (C17).

### D. Physical core: FrankenSim and matdb

**P00-C13 · observation**
- **Statement.** frankensim's matdb at `09fa00f3` contains **no** cement science:
  - zero hits for alite, belite, C3S/C2S, ettringite, fly ash, GGBFS/slag cement, pozzolan, calcined clay, Bogue, Blaine, clinker, petcoke, C-S-H or Life-365;
  - no solid kiln fuel or refractory pack (E164);
  - no `CaCO3 → CaO + CO2` reaction variant (E144);
  - calcite cp tabulated only to 500 K and CaO to 1,000 K (E159);
  - 0 of 162 claims in the 20 concrete, mortar, AAC and rebar product packs carry a stated uncertainty (E162), and 97.2% of all claims are `unstated`, which maps to a numerical no-claim (E145, E150);
  - strength and age vocabulary split across `compression-strength` and `compressive-strength` and four age axes (E163);
  - strength extrapolation across w/c or age refused (E146).

  R3's hypothesis that `ShiftedMobility` equals ASTM C1074 maturity is unsupported. It is a polymer-welding integrator, and nothing names C1074 (E139, E140).
- **What matdb does supply:** pure-phase thermochemistry near 298 K for kiln-feed minerals and kiln gases (E158), a calcination ΔH reproducible to 0.28% across mixed reference sets (E160), finished-product snapshots (E161) and a mechanical admission compiler (E152, E153).
- **Materiality.** AS-01 and PU-2. "Leverage matdb" supplies identities, thermochemical anchors and admission machinery, not a cement or concrete physical core.
- **Uncertainty.** Low. These are censuses reproduced in MOR_CASE.

**P00-C14 · observation** (owner-agreed sibling rule)
- **Statement.** frankensim's operating rules were "agreed" by the owner "on 2026-11-09 after a whole-project review". They "bind every agent that writes to `main`". Under them:
  - coupled-physics capability lands only as a Component, a connection or interface law built from a card, or a description plus an oracle test;
  - "until the Component contract is frozen at v1, the accepted work is the menu": compile repairs, Component implementations for existing physics owners, adapters, kernel slices, "card data, and oracle tests for existing leaf laws".

  frankensim's material-data expansion plan carries an open item: "Complete one named concrete mix". It states that "Fire, dehydration, cracking and creep require their own supported models", and that "Cement powder, cured paste, mortar and concrete remain different identities".
- **Evidence.** New: `frankensim/AGENTS.md:235-247, 262-265 @ 09fa00f3` (clean against HEAD); `frankensim/docs/MATERIAL_DATA_EXPANSION_PLAN.md:310, 365 @ 09fa00f3` (clean).
- **Scope.** Upstream contributions to frankensim, until the Component contract v1 freeze. The date of the freeze is unknown.
- **Inference.** Cementitious card data, packs, `MINING_*`-style guides (the E156–E157 precedent) and oracle tests are on the accepted menu, and a named concrete mix is an explicitly open upstream item. New cement-specific leaf laws are not clearly on the menu.
- **Alternative or defeater check.** "Connection or interface law … built from a material or interface card" (`AGENTS.md:240-247`) might admit, for example, a hydration heat source as a card-driven law. The rule text does not settle this (see C15).
- **Materiality.** High for C01(iv) and PU-8.
- **Uncertainty.** Low for the text. Its application to specific laws is uncertain.

**P00-C15 · question**
- **Statement.** Under frankensim's 2026-11-09 rules, which cementitious physics may land upstream, and which must stay in FrankenConcrete? The candidates are:
  - a hydration heat source coupled to maturity;
  - strength–age laws;
  - calcite calcination kinetics;
  - a kiln zone heat and mass balance;
  - finish grinding below Bond's 70 µm floor (E138);
  - aging creep (B3/B4);
  - chloride D(t).
- **Why pivotal.** If they may land upstream, "expand frankensim" (C01(iv)) covers the physical core, and FrankenConcrete stays thin. If not, the core lives downstream and only card data and oracles go upstream. That changes crate count, ownership and loss-6 exposure.
- **Evidence.** C13, C14. R3 §8 net reading: no visible upstream plan delivers these (R3:690-691). R3 §9 drafts the UA-FSIM asks.
- **Resolution or reversal.** The cheapest step is one question to frankensim's owner or maintainers. Name each law and ask whether it is a "Component for an existing physics owner" or an "interface law built from a card". The answer decides upstream versus downstream per law.
- **Uncertainty.** Unknown. The cost is low.

**P00-C16 · observation**
- **Statement.** Generic numerical machinery that a reduced-order cement and concrete core could reuse exists in frankensim:
  - transient conduction with backward-Euler and Crank–Nicolson (E143);
  - dilute Fick solute transport with Langmuir binding (E141);
  - laminar Herschel–Bulkley and Bingham pipe hydraulics citing NIST SP 946 (E142);
  - WLF and Arrhenius temperature shifts (E140).

  The cement-specific closures are absent upstream (C13). Their open reference implementations are of mixed licence:
  - VCCTL is MIT-style (E341, digest);
  - UCI Concrete Compressive Strength is CC BY 4.0, donated 2007 (E339);
  - BOxCrete is MIT (E340, digest);
  - Life-365 is "All Rights Reserved" (E342);
  - ConcreteWorks is under a EULA (E342);
  - CEMDATA18's data licence is OPEN (E342; R3 finding 15).
- **Inference.** AS-01 is partially supported. A reduced-order core is buildable from published equations and open data for some processes (hydration and maturity, chloride, rheology, the process-CO₂ mass balance E267–E268). For others it depends on restricted tools, which can serve as Pattern only. No single licence-clean end-to-end reference exists.
- **Alternative or defeater check.** R7 finding 19 proposes Rust reimplementations from equations (Schindler–Folliard, Arrhenius maturity, erfc). This is consistent but DESIGN. A defeater would be the decision-relevant fidelity of reduced models proving inadequate, for example for the kiln (R7 finding 17 argues for zone balances over CFD, citing FACT[U] benchmarks). NONE_IDENTIFIED for a verified fidelity study, after checking R7:131-134 and E351.
- **Resolution or reversal.** Build a per-process fidelity ladder with a known-answer oracle. One example: Bogue against NIST SRM 2686a (R3 finding 14) shows Bogue C₂S 4.9 points low.
- **Materiality.** AS-01 and PU-2.
- **Uncertainty.** Moderate. Several licences rest on digests (FACT[U]).

### E. Gym honesty

**P00-C17 · observation**
- **Statement.** The mature gym pattern exists only as sibling plan text: the sealer as its own OS user, ConfirmationRequest receipts, α-spending, terminal marks, foil audits and planted exploits (E065–E076, E083–E085, E088–E091; MOR_CASE Part A notes). The only code precedent is mining's in-process type seal. Its key is BLAKE3(`"FMINE-SEAL-V1:"` ‖ seed_root ‖ tag) with no secret input. `ScoringHarness::new(seed_root, harness_tag)` is `pub`, and `seed_root()` is a public getter.
- **Evidence.** E053, E054, E068. Re-read at mining HEAD `e299445c` this pass: `crates/fmine-gen/src/harness.rs:~84-89`, `crates/fmine-gen/src/seal.rs:~48-63`. HEAD has moved past `11c5ca27`, and the logic is unchanged.
- **Materiality.** Loss 1. There is no honest-gym code to consume. FrankenConcrete or a shared crate must build it.
- **Uncertainty.** Low.

**P00-C18 · deductive**
- **Statement.** For agents that have a shell and can read the repository (the owner's intended operators, C01(ii)), an in-process type seal does not keep scoring truth from the evaluated agent. A gym claim of agent skill therefore requires the truth and its seeds to sit behind a process boundary the agent cannot read.
- **Premises.**
  - P1: mining's key is a deterministic function of a public seed and a literal tag (C17).
  - P2: "an agent with a shell that can read seeds and code regenerates truth without any key" (E067, forestry ADR-GYM-04).
  - P3: the owner's operators are AI agents managing "end to end autonomously" (E001).
- **Inference.** P1 and P2 imply the seal yields to code reading. P3 makes that reachable in the intended deployment.
- **Assumptions.** The evaluated agent runs with filesystem access to the harness code and seeds. If it runs sandboxed, with only a narrow API, the in-process seal could suffice for that deployment.
- **Alternative or defeater check.** A narrow-API sandbox is a credible defeater (see Assumptions). It moves the boundary rather than removing the need for one.
- **Resolution or reversal.** A planted-exploit test: give a shell-capable agent the repo and the API and see whether it recovers sealed truth (E076, the PX pattern).
- **Materiality.** Loss 1. It fixes the minimum isolation architecture.
- **Uncertainty.** Low, given the premises.

**P00-C19 · deductive** (with an execution)
- **Statement.** Under an i.i.d. normal strength model with the inputs below, the industry's observed overdesign makes per-project ACI 318 acceptance failure rare (P ≤ 0.42% at 100 tests). Cutting the mean to the ACI 301 required strength f′cr raises it to 34% (30 tests) and 75% (100 tests). Therefore:
  - a gym that credits cementitious savings without charging acceptance consequences rewards cutting toward or below f′cr;
  - a gym that treats any failed acceptance test as an absolute violation rewards overdesign, a pathology named in loss 1.
- **Inputs.**
  - f′c = 4,121 psi and s = 512 psi, the NRMCA 2026 weighted values (E247).
  - The rule is ACI 318-19 §26.12.3.1: no single test below f′c − 500 psi, and every three-test moving average ≥ f′c (E241).
  - f′cr = max(f′c + 1.34s, f′c + 2.33s − 500) = 4,813.96 psi (E242, E243, E248).
  - The NRMCA mean is 1.37·f′c (E247).
- **Execution** (this pass; `python3 -I scratchpad/p00/mc_accept.py`, seed 4242, 100,000 trials):

  | Mean | s (psi) | P(≥1 failure), N=30 | P(≥1 failure), N=100 |
  |---|---|---|---|
  | at f′cr | 512 | 34.21% | 75.32% |
  | at 1.37·f′c | 512 | 0.11% | 0.42% |
  | at 1.37·f′c | 640 (+25%) | 2.34% | 7.59% |

  Excess over the ACI 301 margin is 831.8 psi, or 104.0 lb/yd³ at 8 psi/lb.

  These reproduce E254 and E255 independently: 34.1% and 75.2% at f′cr; 0.12% and 0.34% at the NRMCA mean over 20k trials. The 0.42% against 0.34% gap is about 1.8 combined standard errors.
- **Inference.** Direct from the simulation and the acceptance rule. The cost side is from E245 and E248: ≈$8.10/yd³ and ≈2% embodied carbon per 100 psi of mean.
- **Assumptions.**
  - i.i.d. normal tests. Real tests are autocorrelated within a project and plant.
  - The s prior comes from self-selected award applicants (E246, E355). Typical producers may have a higher s, and the sensitivity row shows failure rates rising steeply with s.
- **Alternative or defeater check.** Companion testing (73%, E249) and field-handling bias mean the acceptance signal is itself biased low (R2 finding 2). That strengthens the case for scoring acceptance *risk and its cost* rather than raw low breaks. NONE_IDENTIFIED for a defeater of the direction of the effect.
- **Resolution or reversal.** Re-run with a correlated (AR(1) or plant-day random effect) strength model fitted to any operator or open data. The direction reverses only if correlation structure dominates.
- **Materiality.** Loss 1, loss 2 and loss 7: mix and quality is a leading AI opportunity (DR:217).
- **Uncertainty.** Low for the arithmetic and the simulation. Moderate for real-world magnitude because of the i.i.d. and s-prior assumptions.

**P00-C20 · question**
- **Statement.** In the gym, is failing ACI 318 acceptance a **requirement**, or a **priced, heavy-tailed contract consequence**? The first is a tri-state guard, never priced, as in forestry ADR-GYM-06 (E070). The second could be investigation, cores, retest, removal or liquidated damages. And which strength-SD prior governs?
- **Why pivotal.** C19 shows both naive choices are exploitable in opposite directions. Forestry's rule "requirements are never priced" (E070) treats legal limits. ACI acceptance is a contract and specification criterion, whose consequences DR:121 describes as fact-specific ("retesting and grinding to demolition").
- **Evidence.** C19, E070, E241, DR:121.
- **Resolution or reversal.** Obtain the ACI 318-19 §26.12 consequence provisions, which are paywalled; ACI FAQs cover only the criteria (E241). Then make an owner or design decision on the class. Calibrate the consequence distribution from any available claims data (DR:121 says producers rarely disclose it).
- **Uncertainty.** High. The consequence distribution is undocumented in public sources (DR:121, DR:265).

**P00-C21 · deductive**
- **Statement.** Within a 24–36-month program, real-world-scored claims about FrankenConcrete or its agents can reach a pre-registered resolution count only on fast public lanes or on operator data. The fast public lanes are USGS monthly district and destination shipments, at ≈46–163 effective observations per year, and the PPI family. The issuer cement volume and price lane gives ≈9–17 per year and needs ≈9–16.5 years to reach the sibling-adopted n=155 (E327, E086). Claims of real company-level management improvement cannot be confirmed from free public data within the horizon. Sim-gym receipts are family-conditional only: "beats the slate across family F@digest", not "manages real plants better" (E075).
- **Premises.**
  - E327, R6 n_eff, with ρ assumed.
  - E086, the same formula recomputed for aggregates.
  - E241: strength resolves at 28 days.
  - E203 and E298: no free plant-level output.
  - E075: family conditionality.
  - DR:221 and DR:267: real pilots need matched controls on operator data.
- **Inference.** The registered count divided by the n_eff rate gives the time to threshold. Plant-level and company-level outcomes are unobservable in free data (C23).
- **Assumptions.** The ρ values are R6's assumptions (HYPOTHESIS). n=155 is a sibling convention, not an owner requirement.
- **Alternative or defeater check.** Operator data partnerships (DR:267) would change this. They are not in evidence: no operator data or partner is named anywhere in MOR_CASE.
- **Resolution or reversal.** Measure ρ on the USGS MIS series (the samples are in R6_samples) and recompute. The claim reverses if an operator data lane is secured.
- **Materiality.** Losses 1 and 2, and goal (b)'s "honestly" phrasing.
- **Uncertainty.** Moderate, because ρ is assumed.

**P00-C22 · question**
- **Statement.** What is the gym's scored unit for each concrete decision family, and what are its within-unit correlation structure and required n? The families include dispatch, kiln campaign, terminal and logistics, mix and quality, commercial, and capital.
- **Why pivotal.** Forestry's n_req formula gives 283–681 paired requests at its example SD/δ, and 785–1,891 at a higher SD (E081). For dispatch, R2 flags within-day correlation as unmeasured (R2 finding 19), and aggregates computes design effects of 13.45–50.8 for its dispatch lane (E086). The compute and sealed-world budget per confirmation, and whether confirmation is affordable at all, depend on these. The 28-day strength lag (E241) means any unit shorter than about 4 weeks cannot contain its own strength outcomes. It needs a registered continuation or mark (E069).
- **Evidence.** E069, E072, E081, E084, E086. R2:153-163.
- **Resolution or reversal.** Pilot a sealed metro dispatch world, estimate the ICC of daily truck-hours/yd³ across seeds, and compute n_req per registered δ. For strength, register the continuation policy before any draw (E069).
- **Uncertainty.** High until the pilot runs.

### F. Data and the national network twin

**P00-C23 · observation**
- **Statement.** No free North American source gives plant-level cement or clinker output:
  - USGS publishes districts only (E225);
  - GHGRP subpart-H clinker and cement production are CBI (E275), and RY2024 is unpublished (E273);
  - MSHA metal and nonmetal mines report hours, not tons (E281, E302);
  - StatCan's tonnage tables ended in 2017–18 (E319);
  - the only plant capacity list is paid (E298, E325).
- **Inference.** Plant-level outputs in a national twin are derived quantities. Under mining-style evidence classes they sit at ModelledUncalibrated or Derived at best (E017, E019), constrained by district control totals (E209, E225).
- **Alternative or defeater check.** GHGRP RY2023 CO₂ by facility (E274) and NEI throughput fields give proxies, not outputs. EIA-923 is for fly ash, not cement (E304).
- **Materiality.** Loss 2 ("plant-level output where only district data exist").
- **Uncertainty.** Low.

**P00-C24 · observation**
- **Statement.** A free national identity and location layer for cement does exist:
  - MSHA lists 96 active cement mine ids, all with lat/lon, across 34 jurisdictions, with dated controller spells and weekly refresh (E300–E302);
  - FRS/ECHO gives the crosswalk hub, with partial linkage: 72 of 91 subpart-H ids appear in ECHO (E307, E313);
  - MSHA and NEI match geographically, 63 of 84 within 2 km (E312);
  - USGS MIS gives monthly district and destination control totals at about a 75-day lag (E209, E329);
  - GHGRP RY2023 gives 91 kiln facilities' CO₂ (E274).

  Population counts differ by source and basis: 93, 91, 84, 97 and 101 (E299).
- **Inference.** The twin's *measured* layer is identity, location, status, ownership spells, district totals and RY2023 emissions. Everything plant-level beyond that is estimated (C23).
- **Materiality.** AS-06 and PU-10. This is the feasible core of C01(v).
- **Uncertainty.** Low for the counts. The terminal universe is "several hundred" (E328, digest) and has no single source.

**P00-C25 · observation**
- **Statement.** Ready-mix can be counted but not listed from free data:
  - CBP 2023 gives 6,356 establishments and QCEW 2026Q1 5,893 private units (E309);
  - 86.6% of QCEW private ready-mix county rows are suppressed (E310);
  - the best address frame, OSHA ITA, covers 1,139 establishments, filers with ≥20 employees only (E309);
  - the ≈6,800-plant figure is an industry estimate quoted in a filing (E224).
- **Inference.** A national plant-by-plant ready-mix twin would be synthetic or sampled, not observed. A metro twin requires a sampled and estimated frame, or operator data.
- **Materiality.** PU-10, and the ready-mix wedge's real-data feasibility (C36).
- **Uncertainty.** Low.

**P00-C26 · observation**
- **Statement.** The owner-supplied DR is REPORT-grade.
  - **Unavailable:** its workbook is a `sandbox:` link (E200).
  - **Contradicted on five factual points:**
    - C94 timing: the change dates to C94-21 (E258 → E260);
    - DOE award status: four of six were cancelled on 2025-05-30 (E287 → E288–E290);
    - "USGS plant lists" do not exist in current products (E224 → E225);
    - the FHWA effective date was March 17, not March 20 (E282 → E284);
    - EIA-923 does report fly-ash disposition (E303 → E304).
  - **Underdetermined:** three of its worked examples do not reproduce from printed inputs (E231, E233, E235).
  - **Confirmed** on national statistics, PPI, Type IL share, Amrize 9M and GHGRP deadline (MOR_CASE Part C notes).
- **Inference.** Known-answer fixtures and calibration targets must use recomputed or verified values, not DR's printed figures.
- **Materiality.** Loss 2 (laundering).
- **Uncertainty.** Low.

**P00-C27 · observation**
- **Statement.** Data licence classes differ in ways that constrain a redistributable fixture set:
  - US federal data are public domain and Canadian federal data are OGL-Canada (E326);
  - OSM and Overture buildings are ODbL share-alike (E326);
  - EC3 forbids storing, caching or production use on the free tier and bans redistribution on every tier (E318).

  matdb's compiler admits any non-empty licence string with `redistribution permitted`, with no SPDX or non-commercial screen (E153). It admitted two CC BY-NC-ND 4.0 packs (E155).
- **Inference.** If FrankenConcrete contributes upstream packs or ships fixtures, it needs its own licence-class screen. matdb admission is not one.
- **Materiality.** Loss 5 and AS-08.
- **Uncertainty.** Low.

**P00-C28 · question**
- **Statement.** What is the national network twin's role? The candidates are:
  - (a) calibration scaffold for world generators;
  - (b) scenario engine;
  - (c) a scored real lane;
  - (d) the multi-producer market world in which agents compete.
- **Why pivotal.** C23–C25 bound what is measured. Role (d) inherits the antitrust constraints (C32) and the identity-dating requirements. Role (c) is limited to district-level forecasts (C21). The owner's request (C01(v)) names the twin but not its role, and the case states "No first region or company archetype was named" (MOR_CASE Owner Facts).
- **Resolution or reversal.** Owner choice, or a ranking of roles. It determines whether the twin is first-loop (C35) or later.
- **Uncertainty.** Unknown.

### G. Interfaces, OT boundary, antitrust

**P00-C29 · observation** (new evidence)
- **Statement.** The assembled FrankenAggregates plan names franken_concrete or FrankenConcrete 0 times. It:
  - excludes "cement and lime operations, except as competing demand for stone" (NONGOAL-5);
  - treats ready-mix as a customer constraint ("Use ready-mix approved source and clean stock …") and as owned downstream in its FA-2 task ("internal transfers to owned ready-mix and asphalt");
  - records crushed-stone use as "17 % cement".

  AGG-R8's "ready-mix (90-minute window)" (E099) conflicts with C94-21's removal of the universal limit (E260).
- **Evidence.** `franken_aggregates/COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md:234, 482, 502, 3201` (wt 2026-11-28, mtime 16:37 −0500). `grep -n -i 'franken_concrete\|fconc\|FrankenConcrete'` gives 0 hits. Also E096, E097, E099, E260.
- **Inference.** AS-09 (a stable aggregates interface) is unsupported at the evidence date. The kiln-feed boundary is mutually consistent (FAG excludes cement operations; FrankenConcrete's scope includes kiln-feed quarries), but no shared contract exists.
- **Alternative or defeater check.** R3 §5 drafts `AGG-PROP-v1` (DESIGN). It is FrankenConcrete-side only, with no aggregates-side acceptance found.
- **Materiality.** Loss 6 and AS-09.
- **Uncertainty.** Low for the grep. The sibling plan is live and may change.

**P00-C30 · question**
- **Statement.** Who owns a limestone quarry that ships both kiln feed and construction aggregate, and what crosses the FrankenConcrete↔FrankenAggregates seam? Candidates for the second part include aggregate properties, moisture basis, price basis, scale tickets and internal transfer prices. And which side models ready-mix shelf time?
- **Why pivotal.** DR:15 lists quarry output as "captive kiln feed or aggregate". FAG models cement only as competing demand (C29). Without an owner, the joint asset is either duplicated (loss 6) or unmodelled.
- **Evidence.** DR:15, C29, E099, R3 §5.
- **Resolution or reversal.** One seam agreement with the aggregates maintainer naming the owner of the joint-pit object and the interface schema. The cheap first step is an ask filed in the aggregates tree by its maintainers. This pass writes nothing there (E002 ruling; STATE "never write there").
- **Uncertainty.** Unknown.

**P00-C31 · observation**
- **Statement.**
  - No `franken_*` repo implements an OT protocol. The one Modbus module under `~/projects` is a read-only, no-I/O decoder in a non-franken repo (E186, E187).
  - Control of real plants belongs to vendor stacks: Command Alkon at 14,000+ plant sites (E347); ABB Ability Expert Optimizer and Fuller ECS/PXP (E345, E349).
  - ABB–Alcemy is an MoU, not a product (E346).
  - Kiln APC/AI savings claims cluster at about 2–5% and have no independent controlled evaluation (E343, E344).
- **Inference.**
  - Any real-world agent upside must be delivered through read-only overlays and human-released advice. Mining's "no write conduit to ISA-95 Levels 0–2" (E033, E188) is the available precedent, and the owner has not ruled for FrankenConcrete (C02).
  - Priors on achievable kiln improvement are vendor-only.
- **Materiality.** Loss 5 (OT safety), loss 7 (upside priors) and AS-10.
- **Uncertainty.** Low for the code census. Moderate for the vendor facts (partly digest).

**P00-C32 · observation** (low confidence on sources)
- **Statement.**
  - Cement has an industry-specific antitrust precedent against concerted delivered-pricing systems: *FTC v. Cement Institute*, 333 U.S. 683 (1948), on basing-point pricing (E357, digest; E358, unverified).
  - 2025–26 algorithmic-pricing enforcement turns on shared non-public competitor data: the RealPage settlement (E360, unverified) and the *Gibson v. Cendyn* dismissal for lack of pooled confidential data (E359, unverified).
  - Current cement control is concentrated: ten controllers hold 78 of 96 active MSHA cement ids (E301).
- **Inference.** A multi-firm market world in which rival agents share models or non-public data reproduces the configuration these cases address. That is a design constraint (loss 5), not a legal conclusion.
- **Alternative or defeater check.** Legal facts are mostly EXTERNAL-UNVERIFIED. NONE_IDENTIFIED for a precedent permitting shared rival-agent data, after checking E357–E361 and R7 finding 13.
- **Resolution or reversal.** Re-fetch primary sources: the Supreme Court opinion, the RealPage final judgment, and the Ninth Circuit opinion No. 24-3576.
- **Materiality.** Loss 5, if C28(d) is chosen.
- **Uncertainty.** Moderate to high, because the citations are secondary.

### H. Build order and first trusted loop

**P00-C33 · observation**
- **Statement.** The model project shows breadth outrunning one trusted loop:
  - 1,517 commits and 588,090 nonblank Rust lines in about one month, with xtask at 22.1% (E010, E046);
  - M0 "remains open" (E052);
  - 16 of 59 planned crates absent, including the operations twin, MCP, TUI and FA bridge (E045);
  - a round-7 audit that found public figures from an in-code stand-in workbook, served with exit 0 on missing files (E041);
  - 87 beads closed with one reason within 12 s (E041);
  - INT gates saying PASS with no external crate in the graph (E041);
  - plan and code diverging on `UuTerm`, flags, the verb registry and the asupersync pin (E056–E058, E049).

  The siblings codify this as lessons L1–L20 (E080, E082).
- **Materiality.** Loss 3. It is the reference case for build order.
- **Uncertainty.** Low. One caveat: mining's working tree was dirty and moving while it was read (E010). The counts are from HEAD.

**P00-C34 · question**
- **Statement.** Which first end-to-end loop should be the first gate-eligible deliverable? Candidates C35–C37 are not mutually exclusive as parallel tracks, but only one can be first to gate.
- **Discriminators.**
  - (i) Does the loop resolve against *real* outcomes within months? C35 does; C36 and C37 do not without operator data.
  - (ii) Does it exercise agents managing assets, owner goal C01(ii)? C36 does; C35 does not; C37 partly.
  - (iii) Does it need upstream physics that is absent? C37 does (C13–C15).
  - (iv) Does it need the process-boundary sealer (C18)? C36 and C37 do.
  - (v) Owner loss ordering (C02).
- **Evidence.** C02, C17–C25, C33. E037 (mining's wedge rationale: "useful with no data … decisive with some data"). E363 (DR ranks dispatch first).
- **Resolution or reversal.** Owner ratification of C02, plus the C22 pilot result for dispatch power.
- **Uncertainty.** Unknown. The choice is value-dependent.

**P00-C35 · design_option** — W-1: public national mirror plus a registered USGS-district forecast lane
- **Need.** A first loop that closes end to end on real outcomes with no operator data. It exercises the claim, ledger and ID-spine formats early (the asymmetry noted under Values) and serves C01(v) and C01(vi).
- **Mechanism.**
  1. Snapshot MSHA, FRS/ECHO, GHGRP RY2023, NEI, EIA-923 8A and the USGS MIS/MYB with sha256 and vintages, because access regimes drift (E315–E317).
  2. Resolve a dated, confidence-scored cement entity set: about 90 clinker sites, grinding plants and named terminals (E299, E324).
  3. Derive plant outputs as labelled estimates bound to district totals (C23).
  4. Register monthly district and destination shipment forecasts before each MIS release and score them on release. Backfill is HindcastOnly (E087).
- **Supporting claims.** C21, C23, C24, C26, C27.
- **Dependencies.** Claim and ledger formats; public-domain data only. No FA, no frankensim physics, no sealer.
- **Assumptions.** USGS MIS continues at about a 75-day lag (E329).
- **Breakpoints.**
  - Forecast skill is not management skill (E075). This does not advance goal (b).
  - A high ρ shrinks n_eff (C21).
  - MIS discontinuation.
- **Prototype or test.** Three consecutive forward-registered monthly forecasts, scored against a frozen persistence baseline (NULL-0 pattern, E083). Also an entity table whose cross-source count differences (E299) are each explained.
- **Promotion threshold** (DESIGN). All registered forecasts resolve with recorded proper scores and the register-before-resolve invariant holds (E023 pattern). No plant-level number is rendered above its evidence class.
- **Retirement threshold** (DESIGN). The owner rules that the first loop must include agent management (C02, C34). Or forward registration fails before two consecutive releases.
- **Uncertainty.** Moderate. The mechanism is sibling-proven only as plan text, plus mining's partial code (E064).

**P00-C36 · design_option** — W-2: a sealed metro ready-mix dispatch sim gym
- **Need.** Goal (b). DR ranks dispatch first, with measurable denominators: truck-hours/yd³, arrival variance, waiting, overtime and returned concrete (E363). Outcomes resolve the same day, and mining's offline-DES and prepared-effect doctrine transfers (E032).
- **Mechanism.**
  1. A sealed world generator for a representative 8-plant metro (E356, DESIGN inputs).
  2. A DES on a domain clock (C03, C09).
  3. Agent dispatch decisions under HOS rules (E276, E277) and per-order C94 discharge limits (E260).
  4. Scoring per registered season on harness truth (C12) against frozen baselines, including a competent-dispatcher non-inferiority anchor (E085 pattern).
  5. A foil library and planted exploits run first: overbatching (E252), partial-load gaming and waiting-time shifting.
- **Supporting claims.** C10, C12, C17, C18, C22.
- **Dependencies.**
  - The process-boundary sealer (C18).
  - A baseline solver beyond validated suite scale (C10).
  - Public instances: the Kinable licence is unknown (E338); Tzanetos–Blondin is CC BY 4.0 per R7 only (E337).
  - The rider ruling, if Claude or GPT agents are evaluated (C06).
- **Breakpoints.**
  - Within-day correlation could make n_req unaffordable (C22).
  - Receipts are family-conditional (E075).
  - Real-lane validation needs operator data (C21, C25).
- **Prototype or test.** Run the foils (no-op, dispatch-all-early, max-batch) through the scorer before any agent. Planted exploits must be refused 20 of 20 (E076).
- **Promotion threshold** (DESIGN). No foil beats the reference beyond noise; the pilot ICC gives n_req within the registered compute budget; one ConfirmationRequest completes under α-spending (E072).
- **Retirement threshold** (DESIGN). A foil beats the reference and cannot be fixed in one cycle, or n_req exceeds budget at the registered δ.
- **Uncertainty.** Moderate to high. There is no gym code precedent (C17), and power is unmeasured (C22).

**P00-C37 · design_option** — W-3: a mix and acceptance-risk loop
- **Need.** Overdesign and variability is the best-quantified concrete pathology. It couples cement cost, carbon and acceptance (C19; E245, E248), and DR lists mix optimization among the top opportunities (DR:217).
- **Mechanism.** An acceptance-risk model using the exact ACI 301 and 318 math (E241–E243). s is a learned, plant-specific quantity. The objective is mix cost and CO₂ subject to registered acceptance-consequence terms (C20). A strength surrogate uses open data: UCI, CC BY 4.0 (E339).
- **Supporting claims.** C13–C16, C19, C20.
- **Dependencies.**
  - A strength–age or maturity law, absent upstream (C13) and not clearly on frankensim's menu (C14, C15).
  - The acceptance-consequence class (C20).
  - 28-day outcome lag (E241).
  - Producer data are proprietary (DR:265).
- **Assumptions.** The UCI data, donated in 2007, are informative for current mixes. That is doubtful: Type IL was 59.85% of shipments in 9M 2025 (E213), long after the dataset.
- **Breakpoints.** The s prior comes from a self-selected sample (E355). The consequence model is undocumented (C20).
- **Prototype or test.** A known-answer battery: f′cr 4,550 psi at s = 412 (E242, E243); C19's simulation table; the NRMCA excess of 104 lb/yd³ (E248).
- **Promotion threshold** (DESIGN). The acceptance-risk model reproduces the KA battery, and the C20 class is ratified.
- **Retirement threshold** (DESIGN). No licence-clean, current-mix strength data can be obtained, or C20 stays unresolved past M1.
- **Uncertainty.** High, because of its dependencies.

---

## RECOMMENDATIONS (after separating belief, value and action)

Only actions with low cost, high reversibility and strong support are proposed here. Architecture and wedge choices remain questions (C02, C03, C15, C22, C28, C30, C34) because they depend on unratified values.

**P00-C38 · recommendation** — obtain the rider ruling before the gym's evaluation design freezes
- **Action.** Record an owner statement as an OWNER evidence row before:
  - any gym run executes, benchmarks or evaluates agents operated by Restricted Parties;
  - the gym's agent-roster and harness formats freeze.

  The statement should cover the licensor relationship and the permitted uses (C06).
- **Supporting claims.** C04, C05, C06 (beliefs); C01 (value: built on the suite); loss 5 (case-builder ordering, C02).
- **Cost.** One owner message. It is fully reversible.
- **Alternatives.**
  - Proceed under sibling fail-closed defaults (E192, aggregates ADR-LIC-01). This is viable but leaves the gym's primary use case (evaluating frontier agents) blocked or ambiguous.
  - Avoid suite code. This contradicts C01(iii).
- **Reversal condition.** A counsel reading or owner text that the rider does not reach the gym's use makes the step moot.
- **Acceptance test.** An OWNER row exists that cites LICENSE:24-27 and names the permitted uses. The gym's `doctor`-style check reports it (E078 pattern).
- **Uncertainty.** Low on cost. The legal substance is not assessed.

**P00-C39 · recommendation** — use only recomputed or verified values from the DR
- **Action.** Treat DR content as REPORT-kind evidence. Seed known-answer fixtures and calibration targets only from recomputed values (E205, E231, E233, E235, E237, E239, E248) or re-fetched sources. Never use DR's printed figures where they are contradicted or underdetermined.
- **Supporting claims.** C26.
- **Value.** Loss 2 (laundering). The owner's own brief asks to verify fields and separate dates (E297).
- **Cost.** Low.
- **Alternatives.** Use DR figures with a REPORT label. That is acceptable for context, not for fixtures.
- **Reversal condition.** The DR workbook becomes available and its inputs reproduce the printed figures.
- **Acceptance test.** Every KA fixture cites an E### row of kind EXECUTION, DERIVATION or EXTERNAL.
- **Uncertainty.** Low.

**P00-C40 · recommendation** (conditional) — keep FA and frankensim physics crates out of the main compile closure at M0
- **Action.** At M0:
  - consume matdb as a data format (the mining precedent, E062);
  - reach FA as a subprocess (E030);
  - contribute cementitious card data, guides and oracle tests upstream under frankensim's accepted menu (C14);
  - hold any Cargo dependency on frankensim physics or FA until named reconvergence conditions hold. Those are: frankensim published, or path-consumable on the suite nightly with one asupersync id; FA on 0.7.0 with mass units.
- **Supporting claims.** C07, C08, C11, C13, C14.
- **Value tension.** C01(iv), "really leverage and expand" frankensim, is served by upstream contributions plus data-format consumption, not by a code dependency. Whether that satisfies the owner is part of C03 and C15.
- **Cost.** Low now. Re-admission later costs one admission gate.
- **Alternatives.** A path or git dependency on frankensim. Mining refuted this on four grounds (E029), and those grounds still hold at the evidence date (C08).
- **Reversal condition.** The owner rules that "built on/leverage" requires a compile-time frankensim dependency (C03), or the reconvergence conditions are met.
- **Acceptance test.** `cargo metadata` on the main closure shows no fs-* or fa-* package and one asupersync id (E191 pattern). A pack round-trip through matdb's compiler is verified (E152).
- **Uncertainty.** Moderate. The conditions depend on sibling roadmaps.

---

## NULL OR BLOCKED RESULT

Not blocked overall. Three items cannot be resolved by analysis and need an authority, not more evidence:

- the rider ruling (C06, the licensor or owner and counsel);
- the loss ordering and exclusions (C02, the owner);
- the meaning of "built on asupersync" (C03, the owner).

The cheapest resolving step for all three is one owner message.

Limits of this pass:

- Digest bodies were read only through their executive summaries and the specific sections cited.
- Sibling plans were not read in full. Forestry, railroads, oil refining and pipelines rest on MOR_CASE's anchors.
- No builds ran. The fsqlite single-id hypothesis (C07) and the DES cost comparison (C09) remain unexecuted.
- No external source was re-fetched, so C32's legal facts rest on MOR_CASE's EXTERNAL-UNVERIFIED rows.
- The working trees moved during this pass: mining is now at `e299445c` and frankenscipy at `2573856ba`, and the aggregates plan was assembled at 16:37. The cited lines were re-checked where claims depend on them.
