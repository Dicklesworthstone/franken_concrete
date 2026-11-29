# B1 — Substrate, consumption, FrankenSim/matdb expansion and the aggregates seam

| Field | Value |
|---|---|
| Pass | B1 (Phases 3–4 merged: propose → refuter-first test → self-attack). Status: COMPLETE |
| Pane | cc_1 |
| Session | RS-20261128-how-should-frankenconcrete-be |
| Pivotal question | How FrankenConcrete consumes asupersync, the suite and FrankenSim/matdb (crate map, postures, pins, closures, one `Cx`, LP/MILP path, prefix, rider switch); what cementitious content goes upstream into matdb; what crosses the aggregates seam |
| Inputs read | intake/MO-PASS-B1-B7.md (all); intake/question_of_record.md; MOR_CASE.md 1–148, 268–407, E040–E099, 621–743; R5_asupersync_suite_and_sibling_integration.md 75–743; R3_frankensim_matdb_and_cementitious_expansion.md 24–744. Primary, read-only: asupersync `v0.7.0:Cargo.toml` (features), `rust-toolchain`, `franken_kernel/src/lib.rs:528`; `frankensqlite/Cargo.toml:211-218`; `fastmcp_rust/Cargo.toml:43`; frankensim `AGENTS.md:262-265, 389`, `crates/fs-material/src/healing/kinetics.rs`, `crates/fs-exec/Cargo.toml`, fs-matdb deps, `xtask/src/matdb_pack.rs:2120-2165`, `data/matdb/seed-v1/MINING_LIMESTONE_SULFATE.md`, `xtask/tests/mining_limestone_sulfate_sources.rs`; frankenscipy `fsci-linalg/src/lib.rs:1`, `fsci-sparse/Cargo.toml:27`, fsci-opt deps; franken_mining `registries/lifts.toml`, fmine-lp and closure sizes, `Cargo.toml:76-87`; franken_aggregates `planning/PLAN_SPINE.md:84-100, 186-212`, `plan_parts/P6B.md`, `P3A.md`, `P2.md`, `P6A.md` (lines cited inline); franken_forestry plan 268-276, 7007-7050; LICENSE in 9 suite repos (SHA-256); crates.io API via `deliverables/scripts/b1_crates_io_census.py`. |
| Commits checked | asupersync tag v0.7.0 = `d6364ac47`, HEAD `a97b22e9c` (v0.7.0-240); frankensim `09fa00f3f`; frankensqlite `5a1713826` (v0.5.1-626); frankenscipy `2573856ba` (v0.5.1-115); franken_networkx `efbec5448` (v0.4.1-146); franken_mining `b7179c32` at analysis, `e9a246a9a` at close (3 commits; only change in scope is a new workspace member, so lifted crates are identical); franken_accounting `a9b50b3e8`; fastmcp_rust `83e918637` (v0.14.0); frankensim menu-rule commit `4c99070825` (2026-11-09) vs MINING_* code commit `421dbe1887` (2026-11-02..05); franken_aggregates has no git dir (plan files read by path). |
| Beads filed | bb-m5j (H-B1-A, survived/amended), bb-5nt (B, killed), bb-vsn (C, killed), bb-0ey (D, survived, merged into A), bb-zce (E, downgraded), bb-imf (F, survived/amended), bb-1ry (G, killed for v1), bb-y9e (H, survived/amended), bb-9kn (I, killed), bb-ete (J, survived) |
| Label legend | FACT verified + cited · DESIGN proposed · HYPOTHESIS testable · TARGET measurable goal · OPEN unresolved (each with a fail-closed default) · [U] literature/web not verified locally |

## 0 Verdict (one screen)

**Recommendation (DESIGN): a scored core with no runtime, inside a thin asupersync shell.** This is H-B1-A, the sibling pattern, amended by H-B1-D. Everything else is linked by subprocess, data or oracle.

- **Substrate.**
  - One asupersync identity, crates.io `=0.7.0` (tag `d6364ac47`), registry source only, owned by one crate (`fconc-runtime`). Features come from the tag's `Cargo.toml`, never HEAD.
  - `slim-runtime-profile` is banned in main because it shrinks the whole graph (T-CX).
  - `lab` is used only from a dev-only `fconc-labtests` crate, so HEAD's `full-runtime` gate (+240 commits) cannot reach production.
  - Exact DPOR is not claimed from 0.7.0.
  - Kernels take a std-only `KernelCtl`, never a `Cx`.
- **Five asupersync identities, five closures.**
  - main `=0.7.0`;
  - ingest 0.6.2 via fsqlite `=0.5.1` (fallback only; H-FSQL-GIT first tries fsqlite git `5a171382` in main);
  - mcp 0.6.2 via fastmcp `=0.14.0`;
  - frankensim's v0.7.0-240 path checkout, worker-fsim only;
  - `franken_kernel::Cx`, Pattern only.
  - Wire records are Cx-free, so no `Cx` crosses a process.
- **FrankenSim is not consumable** (KILL H-B1-B: `../../../` path deps, its own asupersync and its own toolchain). It is used as Lift (det, BLAKE3, Philox from the origin), Data (matdb seed-v1 @ `09fa00f3`), Worker (oracles, truth surfaces) and Pattern. Re-convergence has its own gate (P-10).
- **Solvers.** No production MILP (KILL H-B1-I). Each problem gets its own solver:
  - an exact dense simplex for raw mix and mix design (GATE-SOLVE-01, 100/100 vs HiGHS);
  - outage enumeration × lifted PDLP plus fix-and-relax for the FC-2 campaign (≈ 1,872 vars, 37× fsci's tested size; GATE-SOLVE-02 ≥ 40/50 within 2 %, P(pass) 0.991 at a true rate of 0.9 and 0.079 at 0.7);
  - a lifted integer network simplex for replenishment and national flow (4.3 × 10⁴ nodes / 1.25 × 10⁶ arcs);
  - greedy/Lagrangian siting.
  - fsci and HiGHS are oracles.
- **Rider: a single owner switch** (`registries/rider_ruling.toml`, five rulings, 120-cell decision table).
  - Default `unruled` refuses Restricted-Party agents in every evaluation, publication, distribution and corpus activity, and admits scripted and non-RP agents.
  - Only `rider-free-required` changes architecture (≈ 24–27 k LOC of clean-room lifts plus a runtime-free agent path). The per-binary rider manifest lists what would change.
  - The LICENSE is byte-identical across 9 suite repos (`32a82e0a…`) and itself names the written-permission path.
  - Not a legal reading.
  - This pass was run by a Restricted-Party model, which the switch cannot govern retroactively.
- **Prefix.** `fconc-` is free on crates.io and unused in the suite.
- **matdb (amended H-B1-F; H-B1-E downgraded).**
  - Upstream gets card *data* plus oracle tests for existing leaf laws. The menu rule (`AGENTS.md:262-265`) postdates the MINING_* code burst, so only the data half of that precedent applies.
  - P0 guides: KILN_FUELS, CALCINATION, HYDRATION, STRENGTH_AGE.
  - KAT-4 must assert that Bogue misses SRM 2686a outside U (belite −4.90, aluminate +1.17).
  - Laws, mix design, prices and tenant data stay FC-side.
  - ShiftedMobility is an oracle for equivalent age, not an identity with it.
  - Bond refuses below 70 µm, and raw meal straddles that edge (59.6–84.2 µm).
- **Aggregates seam (amended H-B1-H; KILL H-B1-G).** By-reference exchange objects (`AggPropertyRef`, `AggCustodyReceipt`, `AggOffer`, `AggSupplyEvent`) and no shared crate.
  - FC owns `BinMoistureState`, response cards and fresh-concrete limits.
  - st → lb conversion is an explicit bridge.
  - A 10-row golden fixture per object is the drift tripwire.
- **What would change this.** H-FSQL-GIT fails → ingest closure. INT-AS-001 fails → std daemon (KILL-AS). First P0 guide refused → permanent `cemdb`. GATE-SOLVE-02 fails → MILP ADR. The ruling is `rider-free-required` → clean-room program.

## 1 The paradox in B1 terms

The owner asks FrankenConcrete (FC) to "build on asupersync and the franken suite" and to "really leverage and expand on frankensim" (E001). The evidence says the suite is not one substrate:

- **Five runtime identities.** asupersync 0.5.0 (FA, focr, fw, frankensim `constellation.lock`), 0.6.0 (fgdb), 0.6.2 (fastmcp 0.14.0, crates.io fsqlite 0.5.1, mining, frankensim's committed lock), 0.7.0 (fsqlite HEAD, fsci, fnx, ftui) and unreleased HEAD `a97b22e9` = v0.7.0-240, which frankensim reaches through `path = "../asupersync"` and still *calls* "0.7.0" (E128–E130, E193). Plus a sixth `Cx` type, `franken_kernel::Cx` (`asupersync/franken_kernel/src/lib.rs:528`). FACT.
- **Non-optional constraints that cannot unify.** crates.io `fsqlite-core 0.5.1` needs `asupersync ^0.6.2` (normal); `fastmcp-rust 0.14.0` needs `=0.6.2` (normal). Re-queried today with `deliverables/scripts/b1_crates_io_census.py`. FACT.
- **FrankenSim is not consumable as a library.** Unpublished (E133), nightly-2026-07-06 with `generic_const_exprs` (E127), and its physics crates name asupersync by `path = "../../../asupersync"` (`frankensim/crates/fs-exec/Cargo.toml:26`). FACT.
- **matdb holds no cement science.** Zero clinker phases, SCMs, hydration, maturity, kiln fuels or refractories; 6,218 of 6,397 claims (97.2 %) carry unstated uncertainty (E148–E150, E164). FACT.
- **The solvers are small.** fsci `linprog` is dense and tested to 50 variables; `milp` stops at 2,048 nodes with no time limit (E175–E176, unchanged at fsci HEAD `2573856b`: `git log 60b91bf1..HEAD -- crates/fsci-opt` is empty). An FC-2 annual campaign LP is ≈ 1,872 variables, 37× beyond the tested range (`b1_known_answers.py`). FACT + DERIVATION.
- **The licence rider covers the gym's own subject matter.** "use" includes "benchmarking, testing … evaluation harness" and the Restricted Parties are the two model families this swarm itself runs on (E119–E122). The LICENSE file is byte-identical (SHA-256 `32a82e0a5754…`) across asupersync, frankensim, frankensqlite, frankenscipy, franken_networkx, fastmcp_rust, franken_mining, franken_accounting and frankentui (command in §3, T-RID). FACT. This pass was itself run by an Anthropic model reading rider-licensed files; that is recorded as a fact, not a reading of the licence.

So the B1 paradox is:

> Consume deeply and the scored path inherits pin skew, nightly toolchains, a 195-crate git pin and the rider's full blast radius. Consume shallowly and FC repeats mining's "pinned but never called" failure (E050–E051) and duplicates suite capability (loss item 6).

The hidden mechanism this pass tests (H-B1-D, the forced third alternative): **partition by what must be reproducible and licence-measurable, not by dependency.** A closed, std-only *scored core* (world kernels, sealer, scorer, ledger format, solvers used by baselines, verifier) is a pure function of (sealed seed, policy, core digest). A *service shell* consumes the suite at exactly one asupersync identity with real `Cx` call sites. FrankenSim is expanded through **data and oracle tests**, not linkage.

## 2 Hypotheses

Each row: claim · mechanism · sharp falsifier · expected evidence · cheapest discriminating test. A–D compete on the substrate posture; E–F on the matdb expansion; G–H on the aggregates seam; I–J on the LP/MILP path.

| ID | Origin | Claim | Mechanism | Sharp falsifier | Expected evidence | Cheapest test |
|---|---|---|---|---|---|---|
| **H-B1-A** | proposed (status-quo baseline) | Copy the forestry/aggregates substrate topology unchanged: main closure `asupersync =0.7.0` owned by one runtime crate; ingest closure on crates.io fsqlite 0.5.1; MCP closure on fastmcp 0.14.0; FA by subprocess; FrankenSim Lift+Data+Worker; HiGHS oracle-only. | Two siblings already solved the same skew (E191, E098); copying lowers design risk. | A concrete-specific requirement the topology cannot carry, or the two siblings disagree on a choice FC must make (so "copy" is undefined). | Sibling ADRs; fsqlite's "Cx appears in public APIs" comment; fsci's nightly feature. | Diff forestry ADR-SUB-01…10 against aggregates S7 #1 and S9; check fsci's toolchain needs. |
| **H-B1-B** | proposed | Maximal consume: one main closure links everything at one id — fsqlite by git rev, and FrankenSim crates (fs-matdb, fs-material, fs-conduction, fs-porous) by git rev — to "really leverage FrankenSim". | Cargo unifies `=0.7.0`; a root `[patch]` points every request at one source. | Any wanted fs-* crate depends on a sibling by a path outside its repository, or needs a toolchain other than main's. | `fs-exec` path dependency; fs-qty `generic_const_exprs`; three disagreeing frankensim lock records. | `grep` the manifests and toolchain files of the wanted crates. |
| **H-B1-C** | proposed (mining baseline) | Copy mining: lift-only; asupersync pinned but not called; std-thread daemon. | Lifts worked in mining; consumption did not (R5 §1 item 13). | FC needs runtime semantics (budgets, structured cancellation, obligations) that it would otherwise hand-roll, or the posture yields gates that pass with nothing in the graph. | Mining E041, E050, E051; aggregates' call-site admission rule (E098). | Count `asupersync::` call sites in mining; list FC needs that map to `Budget`, regions, obligations. |
| **H-B1-D** | **third_alternative** | Scored core + suite shell. A closed set of std-only core crates (lifts only, each with provenance and licence rows) carries everything a score depends on; a shell consumes the suite at one id. Score digest = f(sealed seeds, PolicyArtifact digest, core binary digest, world-spec digest). Pin skew touches only the shell; the rider's blast radius becomes a computed per-binary manifest. | Forestry kernels never name a `Cx` (ADR-SUB-10); a frozen-policy gym (ADR-GYM-01) needs no async runtime in the scorer; the solvers baselines need exist std-only (network simplex) or can be narrowly lifted (PDLP). | (1) A scoring-path model or baseline solver is only available through a crate needing asupersync or a nightly feature and cannot be lifted std-only; or (2) a rider-free core is impossible because every lift source carries the rider. | network_simplex_int std-only (E179); fmine-lp's dependency use; `lifts.toml` licence column; fsci-linalg `portable_simd`. | Classify every scoring-path dependency by (std-only?, licence) from manifests and `lifts.toml`. |
| **H-B1-E** | proposed | matdb: follow the MINING_* precedent literally — guides, packs **and code** (calcination endpoint, hydration law, strength–age law, couplings) go upstream in bursts. | The 44 MINING_* guides landed in 4 days with packs and tests (E156–E157). | The precedent's code half is outside FrankenSim's current contribution rule. | `frankensim/AGENTS.md:262-265`; git dates of the rule vs the mining burst; code in mining commits. | `git log -S` on the rule; `git log --diff-filter=A` on code added with a MINING guide. |
| **H-B1-F** | proposed | matdb: upstream = card data + oracle tests for existing leaf laws only; laws and formula cards (strength–age, maturity, Bogue, kiln balance, fine grinding, mix design) are FC-native; licence-uncleared data goes to an FC-private `cemdb`; capability asks are non-blocking. | Matches the menu; R3 §6.5 says P0 needs no capability ask. | A P0 gym decision needs an upstream capability; or the matdb schema cannot express a needed claim; or the mechanical licence gate contaminates FC's redistributable fixtures. | R3 §6.5; matdb uncertainty grammar; E155 NC-ND packs. | Walk P0 decisions → required artifacts; read the compiler's uncertainty and licence parsing. |
| **H-B1-G** | proposed | Aggregates seam through one shared wire crate that both repos link (versioned together). | One schema, no drift. | The sibling has no code, already fixes its own `fquarry-wire` for its closures, and FC must not be blocked by an unconverged sibling. | Aggregates spine S7 #1, S9; E096, E099. | Read the spine and plan parts (read-only). |
| **H-B1-H** | proposed | Aggregates seam by reference: content-addressed exchange objects — property claims by (corpus, pack, BLAKE3, key, axis point), a custody/moisture stream, offers and supply events — with FC holding its own schema copy checked by golden fixtures; each side owns named cards. | By-reference pins avoid copying; exchange files are runtime-free. | The sibling's objects lack what FC needs at batch time (bin moisture after storage), or units/bases cannot be bridged without silent conversion. | Aggregates `CustodyTransferEvent`, `MoistureBasis`, FMT-EXCHANGE-1 (plan parts). | Read the sibling's field lists (read-only) and FC's batching needs. |
| **H-B1-I** | proposed | Kiln campaigns, national flow and terminal siting need a general MILP in production (HiGHS worker or a commissioned suite MILP). | General MILP is the textbook formulation. | Suite policy bars non-Franken production dependencies; the problems decompose so that the general MILP is not decision-necessary. | `frankensim/AGENTS.md:389`; sibling oracle closures; problem-size Fermi. | Read policy; size the problems. |
| **H-B1-J** | proposed | Structure-exploiting decomposition on std-only solvers: FC-native exact small simplex (raw mix, mix design), narrowly lifted PDLP (campaign relaxations, S&OP), lifted integer network simplex (replenishment, national flow), enumeration/DP over the outage choice, rolling fix-and-relax for changeovers, greedy/Lagrangian siting; HiGHS measures gaps as an oracle. | Each problem has a small discrete core (52 outage weeks, 50–100 sites) over a network or small LP. | Oracle gap > 2 % on > 20 % of sampled FC-2 campaign instances, or the lifted simplex misses its time target at national time-expanded size. | Problem-size Fermi; solver anchors. | Size Fermi now; GATE-SOLVE-02 and H-NS-SCALE at M1–M2. |

Beads: H-B1-A `bb-m5j` · B `bb-5nt` · C `bb-vsn` · D `bb-0ey` · E `bb-zce` · F `bb-imf` · G `bb-1ry` · H `bb-y9e` · I `bb-9kn` · J `bb-ete` (all `--labels=hypothesis,pass-B1`, parent Q-001 in the description).

## 3 Tests, refuter-first

Every test tries to kill first. Commands ran read-only on 2026-11-28 between 21:20 and 21:45 UTC. Sibling HEADs at test time: asupersync `a97b22e9` (unchanged from MOR), frankensim `09fa00f3` (unchanged), frankensqlite `5a171382` (unchanged), fastmcp_rust `83e91863` (unchanged), franken_accounting `a9b50b3e` (unchanged), **frankenscipy `2573856b`** (moved from `60b91bf1`; `crates/fsci-opt` untouched), **franken_networkx `efbec544`** (moved from `bfe260bb`; `network_simplex_int.rs` untouched), **franken_mining `b7179c32`** (moved 4 commits from `11c5ca27`; pin still `=0.6.2` at `Cargo.toml:77`).

### T-A — copy the siblings (H-B1-A)

- **A1 — do the siblings agree? No.** Forestry ADR-SUB-02: main on `nightly-2026-08-31` because "fsci needs `portable_simd`" (`franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md:7011-7015`, wt 2026-11-28). Aggregates S7 #1/S9: main on **stable**, fsci in the dev-only oracle closure (`franken_aggregates/planning/PLAN_SPINE.md:88-91, 194-196`, wt 15:56). Verified cause: `fsci-opt → fsci-sparse` (`frankenscipy/crates/fsci-sparse/Cargo.toml:27`) `→ fsci-linalg`, whose `lib.rs:1` is `#![feature(portable_simd)]`; fsci-sparse also pulls `nalgebra`, `rayon`, `sha2` (manifest). FACT. "Copy the siblings" is therefore undefined on the toolchain and on fsci; FC must choose. **Fires (amend).**
- **A2 — fsqlite in main.** fsqlite HEAD: "Cx appears in public APIs … Callers must share one Asupersync package version AND source" and `asupersync = { version = "0.7.0", default-features = false }` (`frankensqlite/Cargo.toml:211-218`). crates.io fsqlite-core 0.5.1 still requires `^0.6.2` as a normal dependency (census today). So the siblings' ingest closure is safe today, and a git pin of fsqlite HEAD *could* join main (R5's H-FSQL-GIT); that needs one build (not allowed here). Not a kill; it is the OPEN-FSQL choice.
- **A3 — rider mechanism.** Forestry: conservative default, `doctor` "never blocks" (ADR-SUB-09, `:7043-7047`). Aggregates: ADR-LIC-01, `FMT-RIDER-1 RiderDisposition{crate_pin, license_sha256, workflow_kind, actor, beneficiary, exposed_artifacts, written_permission_ref, admitted}`, and while OPEN-LIC-1 is open "the fail-closed default refuses any evaluation run invoking Restricted-Party-hosted models … owner-run local deterministic/scripted baselines remain admissible"; "Process splitting or API wrapping alone does not resolve the rider" (`franken_aggregates/planning/plan_parts/P6B.md:185-195, 302-306, 447, 467`, wt 16:24). Neither is a single switch with a stated consequence per ruling. **Fires (amend).**
- **A4 — concrete-specific substrate needs.** Perishability clock, paced/epoch time charging, read-only OT overlay and the nine no-analogue subsystems are B2–B7 domain logic; none needs a different runtime topology. **Does not fire.**
- **Result:** the sibling topology survives as a skeleton; toolchain, fsci posture and the rider switch must be decided, not copied.

### T-B — maximal consume (H-B1-B)

- **B1 — physics crates cannot be git-consumed.** `fs-exec` declares `asupersync = { path = "../../../asupersync" }` (`frankensim/crates/fs-exec/Cargo.toml:26, 29`); `fs-matdb-store` declares `fsqlite = { path = "../../../frankensqlite/crates/fsqlite", … }` (E132); 38 such sibling path edges exist (E129). A path dependency resolves relative to the manifest, so in a git checkout of frankensim these point outside the repository. Consuming fs-material, fs-conduction, fs-porous, fs-thermal or fs-uq (all reach asupersync through fs-exec, E131) therefore requires reproducing the sibling directory layout, which is exactly the unpinned "constellation" FC's closure rule forbids. DERIVATION from FACT manifests. **Fires → kill for physics crates.**
- **B2 — async-free fs-matdb.** Its normal dependencies are internal only (`fs-blake3`, `fs-evidence`, `fs-ivl`, `fs-qty`; manifest read today), but `fs-qty` needs `#![feature(generic_const_exprs)]` on `nightly-2026-07-06` (E127), while every 0.7.0 suite repo pins `nightly-2026-08-31` (asupersync tag `rust-toolchain.toml`, frankensqlite and frankenscipy `rust-toolchain.toml`, read today). Whether fs-qty builds on 08-31 is untestable without a build (HYPOTHESIS H-FSQTY-0831). Even if it does, the posture is a git pin of a 195-crate, version-0.0.1, unpublished workspace (E126, E128, E133). **Downgrade fs-matdb to Data + Oracle.**
- **B3 — no stable identity to consume.** frankensim's committed lock says asupersync 0.6.2, its working tree 0.7.0 (path, i.e. sibling HEAD), and `constellation.lock` 0.5.0 at `7a0f2f55` (E130). **Fires.**
- **Result: KILL** (v1). The owner's "leverage FrankenSim" is served by H-B1-F (data, oracles, guides) and the worker lane.

### T-C — copy mining (H-B1-C)

- **C1.** Mining has zero `asupersync::` paths and no crate declares asupersync (E050); "No runtime check exists, because no crate runs asupersync" (E051); round-7 found INT-AS-001 "say[s] PASS while no external crate is in the build graph" (E041). Mining HEAD `b7179c32` still resolves asupersync only through fsqlite (`Cargo.toml:76-87`, lock read today). FACT.
- **C2.** FC needs exactly what asupersync supplies and mining hand-rolls: `Budget{deadline, poll_quota, cost_quota, priority}` with meet semantics (E114) for agent think-time charging and solver budgets; region close that waits for children (E112) for agent-session teardown; obligation tokens with leak detection (E115) for "a batched load must be delivered, returned or wasted". Hand-rolling them is loss item 6.
- **C3.** Mining's lift-only posture did not yield a seal boundary either (E053–E054).
- **Result: KILL** as a posture. Keep its `registries/lifts.toml` row format (`source, commit, sha256_at_lift, licence, target, guard_test`; `franken_mining/registries/lifts.toml:1-30` read today) as a Pattern.

### T-D — scored core + suite shell (H-B1-D, third alternative)

- **D1 — can everything a score depends on be std-only?** Walk the scoring path:
  - DES clock and queue: FC-native (`ConcreteTime(i64 µs)`, own heap), the sibling consensus (R5 §3.3; refining `SimTimeNs(i64)`, forestry `ForestTime`). std.
  - Philox, BLAKE3, deterministic math: lift from the frankensim origin, as mining did (`lifts.toml`: `fs-math/src/det.rs`, `fs-blake3/src/lib.rs` @ `20463525d9`). std.
  - Ledger format and verifier: lift `fmine-ledger` (deps core, evidence) and `fmine-verify` (std-only) (R5 §4.5). std.
  - Network simplex: `network_simplex_int.rs` has no `use` outside its test module (E179); unchanged at fnx `efbec544` (`git log bfe260bb..HEAD -- …` empty). std.
  - PDLP: `fmine-lp` depends on fmine-evidence and fmine-numerics, whose closure is ≈ 30 k nonblank LOC (fmine-numerics 19,992; fmine-evidence 3,230; fmine-core 4,010; fmine-array 1,617; fmine-units 1,377; counted today). But fmine-lp *uses* only `fmine_numerics::sparse::{Csr, Coo}` and `fmine_evidence::Refusal` (`rg -o 'fmine_(numerics|evidence)::…' crates/fmine-lp/src`). A **narrow lift** (fmine-lp's 4,990 lines plus the sparse module, with `Refusal` rewired) is feasible. R5's "lift fmine-lp (5,233 LOC)" understated the closure ~6×. FACT + DESIGN.
  - Small dense LP (raw mix, mix design): fsci-opt is nightly (A1), so it cannot be in a stable-checkable core. An FC-native exact simplex for ≤ 64 variables is needed, with fsci and HiGHS as oracles. DESIGN.
  - Physics at rung 0 (Bogue, maturity, strength–age, kiln zone balance, erfc durability): FC-native formula cards; nothing from FrankenSim at runtime (R3 §7.3 already puts these at Pattern/Oracle).
  - **Falsifier (1) does not fire.**
- **D2 — is the core rider-free? No.** Every lift row carries `licence = "LicenseRef-MIT-OpenAI-Anthropic-Rider"` (`franken_mining/registries/lifts.toml:17-30`), and the sources' LICENSE files are byte-identical rider texts (T-RID below). A rider-free core needs clean-room or relicensed replacements of the lifted files. Order of magnitude (DESIGN estimate from the sizes above): det + BLAKE3 + Philox ≈ 3–5 k, ledger ≈ 7.7 k, verifier ≈ 5.7 k, network simplex ≈ 1.1 k, PDLP + sparse ≈ 6–7 k → **≈ 24–27 k LOC**. And the agent-facing surface (CLI, MCP, daemon) is part of any evaluation harness and sits in the shell, which consumes rider crates. **Falsifier (2) fires.** D is *rider-measurable*, not rider-free.
- **D3 — does the split change scores?** Only if the shell computes something that feeds a score. Rule: shell services compute only agent-side artefacts (plans, queries); scores come from the sealer running core code on a frozen PolicyArtifact. Compatible with B3's options (A) step environment (core exposes a std `UnixStream` step protocol from the sealer) and (B) frozen policy. **Does not fire.**
- **D4 — is D just A renamed?** Partly: aggregates already keeps `fquarry-sealer` and `fquarry-verify` std-only and kernels `Cx`-free (`PLAN_SPINE.md:94, 196-203`). D's additions are an **enforced closed core set** (`xtask check-core-closure`), **core-on-stable** as a gate, and the **per-binary closure manifest** that makes rider and pin blast radius computable. That is an amendment of A, not a rival.
- **Result: SURVIVE (amended):** merge into A as the core/shell partition; drop the "rider-free" claim.

### T-E — MINING precedent literally (H-B1-E)

- **E1.** The contribution rule "Until the Component contract is frozen at v1, the accepted work is … compile repairs, Component implementations for existing physics owners, adapters, the kernel slices, card data, and oracle tests for existing leaf laws" (`frankensim/AGENTS.md:262-265`) entered in `4c99070825` on **2026-11-09** (`git log -S'oracle tests for existing leaf laws' -- AGENTS.md`).
- **E2.** The mining burst ran 2026-11-02…05 (E156) and shipped **code with the guides**. `MINING_LIMESTONE_SULFATE.md:1-15` opens "`fs-thermochem` can now equilibrate selected salts …" and names `CommonCationSaltSystem`; that type was added in `421dbe1887` (2026-11-05), the same commit as the guide (`git log --diff-filter=A` on `…/salt/assemblage.rs`). FACT.
- **E3.** A calcite calcination endpoint is a new `MineralReaction` variant (code), not card data (E144).
- **E4.** The git author field cannot show who authored the guides (E156), so "the owner did it, so FC may" is not established.
- **Result: DOWNGRADE.** Only the guide + pack + oracle-test half of the precedent transfers. Code asks are non-blocking capability asks.

### T-F — card data and oracles upstream; laws FC-native (H-B1-F)

- **F1 — does any P0 decision need upstream code?** P0 decisions (R3 §6.5): daily fuel mix and GHGRP CO₂; kiln heat balance; mix-design target mean; precast stripping time. Required artefacts: Table C-1 fuel cards and Subpart H constants (card data); single-reference-set CO₂ and high-T cp rows (card data); calorimetry and strength–age curves (card data); maturity and strength–age *laws* (FC-native); calcination ΔH (FC computes it from upstream formation enthalpies; no enum needed in FC). **No P0 item needs upstream code. Does not fire.**
- **F2 — ShiftedMobility (E139).** `ShiftedMobility::integrate(start_k, end_k, duration_s)` integrates one linear segment (`frankensim/crates/fs-material/src/healing/kinetics.rs:140-145`); the module is "Reduced-time welding kinetics" with caller-supplied coefficients and an "estimate, not a certified bound" (`:1-16`). With an Arrhenius shift, `r_ref ∫dt/a_T` at r_ref = 1 s⁻¹ is the same integrand as the Arrhenius equivalent age. `b1_known_answers.py` reproduces R3's KAT-5 values (isothermal 313.15 K for 1 d → **2.85230 d**; ramp 293.15→313.15 K → **1.78733 d**) and shows two summed linear segments equal one ramp, so per-segment summation covers logged histories. Verdict: MOR's refutation stands for *identity* (it is not a maturity method, has no C1074 datum or Nurse–Saul form, and is owned by a welding law). It is admissible only as a **numerical oracle** in FC's worker lane. FC owns its maturity integrator.
- **F3 — schema gaps.** Uncertainty records are `unstated | absolute | relative` with a number, unit, confidence and confidence unit (`frankensim/xtask/src/matdb_pack.rs:2131-2160`). There is no distribution family, coverage factor or correlation group, no method-precision record, and the licence is free text with no class or commercial-use flag (E153). Two CC BY-NC-ND packs were admitted (E155). FC therefore needs a licence screen of its own plus schema asks (§6.8). **Fires (amend).**
- **F4 — Bond domain vs kiln feed.** R3 says raw meal "sits just inside" the Bond domain. An RRSB fit through typical raw-meal residues (R90 10–18 %, R200 1.0–2.5 %, inputs [U]) gives P80 = **59.6, 65.2, 75.1, 84.2 µm**: the two finer cases are refused by the `MINIMUM_PRODUCT_M = 70 µm` card (E138). Raw-mill grinding sits **on** the domain edge; finish cement is always outside. The R3 claim is downgraded; FC's grinding rung is FC-native with its own refusal.
- **Result: SURVIVE (amended):** schema asks, an FC-side licence screen, and the Bond-edge correction.

### T-G — shared wire crate (H-B1-G)

- Aggregates fixes `fquarry-wire` as "thin std+serde types shared by all closures" of *its* repo (`PLAN_SPINE.md:94, 199`). It has plan parts and no code (`planning/plan_parts/` P01…P7, wt 16:24; E096). No spine or STATE text names franken_concrete (E099). Linking it would block FC's M0 on a sibling's unwritten crate and couple release cadences ("No executive deliverable may be blocked by an unconverged sibling", R5 §4.1 citing MP:6187-6188).
- **Result: KILL** for v1. Revisit Consume of `fquarry-wire` by git pin once it exists and passes the interface gate.

### T-H — by-reference exchange objects (H-B1-H)

- **H1 — the objects exist on the sibling's side (plan-only).** `CustodyTransferEvent` with `as_weighed_wet_st`, `moisture_claim`, `reconciled_dry_st`, `lot_id`, `origin_entity_id` (`plan_parts/P3A.md:739, 818`); `enum MoistureBasis { AsWeighed, Dry, WetBasisFraction, DryBasisFraction }` (`P2.md:207`); FMT-EXCHANGE-1 content manifests under `exchange/<format-id>/<digest>/` (`P2.md:728, 904`; `P6A.md:123`); internal transfers to owned ready-mix (`P01_lead.md:371`) with invariance to transfer markup (`P3C.md:406`). **Does not fire.**
- **H2 — moisture at batch time.** The sibling's moisture claim is made at custody transfer (the scale). Batch-water correction needs bin moisture at batching, after storage, drainage and rain. R3 §5.2 A1 already rates the sibling's coverage "Partial". **Fires (amend):** the sibling supplies the delivered-moisture claim; FC owns `BinMoistureState`.
- **H3 — units.** The sibling carries short tons as `Qty` (`P3A.md:818`); FC batches in integer pounds or kilograms. The bridge must be explicit, with declared rounding, and silent conversion must refuse.
- **H4 — the 90-minute anchor.** The sibling's research says "ready-mix (90-minute window)" while C94/C94M-26d removed the universal limit (E099). The limit belongs to the concrete node (contract terms, B4/B7). FC never consumes a time limit from the seam.
- **Result: SURVIVE (amended).**

### T-I — production MILP (H-B1-I)

- "Production runtime dependencies must stay Franken-only" (`frankensim/AGENTS.md:389`). Both siblings put HiGHS in a dev-only oracle closure (E098; R5 §2.7). HiGHS is C++, against the suite's memory-safe-Rust convention (MOR "Project Identity").
- fsci MILP: 2,048-node default, first-fractional branching, no cuts, no time limit (E176), unchanged at `2573856b` (`git grep` today shows `max_nodes.unwrap_or(2_048)` at `lib.rs:1800`).
- The problems decompose (T-J). **Result: KILL** for production; HiGHS is an Oracle.

### T-J — decomposition on std-only solvers (H-B1-J)

- **Sizes** (`b1_known_answers.py`, DESIGN inputs): FC-2 annual campaign ≈ 1,872 continuous variables, ≈ 1,497 rows (dense 21.4 MiB), 52 SOS1 outage binaries, 312 changeover binaries. National flow ≈ 3.6 k nodes and ≈ 10⁵ arcs per month; a 12-month time expansion is ≈ 4.3 × 10⁴ nodes and ≈ 1.25 × 10⁶ arcs, **12× R5's H-NS-SCALE test size** (10⁴ / 10⁵).
- **fnx weights.** 42 `unwrap_or(1.0)` occurrences in `fnx-algorithms/src/lib.rs` at `efbec544` (`git grep -n 'unwrap_or(1.0)' | wc -l`): the silent-default class of E178 persists. FC's own CSR graph refuses bad weights; fnx stays Oracle.
- **No kill yet:** J is a bet with gates at M1–M2 (§6.10). **SURVIVE (hypothesis).**

### T-PFX — the crate prefix

- crates.io (census today): `fconc`, `fconc-core`, `fconc-cli`, `fconc-runtime`, `fconc-gym`, `fconcd`, `fconc-mcp`, `fconc-wire`, `fconc-sealer`, `fconc-verify`, `franken-concrete`, `frankenconcrete` all **404**; `fcon` 404; `fcc` exists (0.4.2, 2021). FACT.
- Suite: `rg -w fconc` over `~/projects/*` `.md/.toml/.rs` at depth ≤ 4, excluding franken_concrete: **0 files**. No `Cargo.toml` package starts with `fcon`. Prefixes in use near it: `fcb` (35 packages), `fmine`, `fdis`, `fa`, `fsci`, `fnx`, `fss`. The aggregates sibling uses `fquarry-` (E097), also free on crates.io. FACT.
- **Decision:** `fconc-` for crates, `fconc` / `fconcd` / `fconc-sealer` / `fconc-verify` / `fconc-mcp` / `fconc-tui` for binaries, `FCONC-REF-nnn` for refusals. Reserve the names on crates.io only by owner action (OPEN-NAME-FC, default: do not publish; names are checked again at M0).

### T-RID — the rider text, digest and permission path

- `shasum -a 256 LICENSE` gives `32a82e0a5754…` for asupersync, frankensim, frankensqlite, frankenscipy, franken_networkx, fastmcp_rust, franken_mining, franken_accounting and frankentui (73 lines each). This is the digest aggregates' GATE-LIC-01 pins (`P6B.md:186-188`). FACT. A full-file digest is enough for these nine; MOR E123 notes other repos differ only in the copyright line, so `xtask` also records a digest of the file without line 3.
- The rider names its own permission path: no rights to a Restricted Party "absent the express prior written permission of" the licensor named at `asupersync/LICENSE:24-27` (E120). Aggregates' OPEN-LIC-1 names the same deciding evidence (`P6B.md:467`). Whether the project owner is that licensor is not established by this record (E156 shows the author field cannot settle authorship). OPEN, not a reading.

### T-CX — how one `Cx` is reached

- `Cx` is a generic type of one asupersync package (`pub struct Cx<Caps = cap::All>`, E113). fastmcp says "a Cx from one asupersync version is not a Cx of another" (`fastmcp_rust/Cargo.toml:43`). fsqlite requires the same version **and source** (`frankensqlite/Cargo.toml:211-217`). frankensim's working-tree lock labels the sibling HEAD checkout "0.7.0" by path (E130), so a version string alone does not establish identity. FACT.
- Feature-unification trap at the tag: `slim-runtime-profile` "retain[s] their surface unless another consumer in the same Cargo graph opts into this profile" (`git show v0.7.0:Cargo.toml`, comment above `slim-runtime-profile`). Selecting it anywhere in main would shrink the surfaces fsqlite sees. FACT. FC bans it in main.
- At the tag, `pub mod lab` is ungated (E106) and default features are not required: the tag's `runtime-core`/`native-runtime` are compatibility markers, and "Serialization and native I/O modules still compile without these features" (tag `Cargo.toml` comment). With `nightly-outcome-try` off, asupersync's own README says it builds on stable 1.95 (E103). FACT.

## 4 Self-attack

The favoured design is **A + D** (sibling topology with an enforced std-only scored core), **F** (cards and oracles upstream), **H** (by-reference seam) and **J** (decomposition). Arguments against each, and what would make me abandon it.

**Against A + D.**
- *The core/shell split is ceremony.* Aggregates and forestry already keep kernels `Cx`-free and the sealer std-only. If `check-core-closure` and the core-on-stable gate never catch anything in M0–M1, they were cost without benefit. Counter: they are cheap (one xtask walk over `cargo metadata`, one `cargo +1.95 check` job), and the closure manifest is what makes the rider switch computable.
- *The rider benefit is mostly gone.* T-D2 showed the core is rider-measurable, not rider-free, and the agent-facing CLI/MCP shell is in any evaluation harness. Under an adverse ruling, no architecture makes Restricted-Party evaluation cheap; only a written permission or a relicence does. I accept this: the switch decides enrolment, and architecture only makes the blast radius computable and the scored artefact reproducible.
- *Two LP implementations.* An FC-native exact small simplex next to fsci's `linprog` duplicates suite capability (loss item 6). Counter: fsci-opt drags `portable_simd`, nalgebra and rayon into the scored path, and H-RAYON (thread-count invariance) is untested. If fsci-opt builds on the main toolchain without nightly features and passes H-RAYON, Consume it in the shell and keep the native solver only in the core.
- *Abandon A + D if:* (1) the core gates cost more than 10 % of M0 engineering; or (2) B3 adopts a step environment whose score must include shell-side services per event (for example agent solver calls charged inside the scorer), breaking "score = f(seed, policy, core)"; or (3) the core cannot meet H-DES-RATE without asupersync parallelism.

**Against F.**
- *It under-delivers on "really leverage and expand FrankenSim."* Upstream gains about 10 guides, a few hundred packs and ~15 oracle tests; the laws stay in FC. Counter: that is the most the current menu admits (T-E). When Component contract v1 freezes and admits laws, FC moves its rung-0 laws upstream as Components, keeping the same card formats.
- *Upstream may not accept the bursts at all* (AS-04). Then FC's cards live in `cemdb` in the same TSV grammar, so later upstreaming is mechanical.
- *Abandon F if* the first P0 guide (CEMENT_KILN_FUELS) is refused or unanswered by M2 (KILL-UPSTREAM, §6.10), or if the menu changes to admit laws.

**Against H.**
- *The sibling has no code.* For 12 or more months the seam is FC's own stub, exercised only against the sibling's plan text. The by-reference handshake is plan-only on both sides.
- *Abandon H if* the sibling's corpus ids or field lists churn across two consecutive plan revisions after M1. Then FC copies values into `cemdb` with full provenance (Data posture on aggdb) and stops tracking by reference.

**Against J.**
- *Decomposition can miss the joint optimum.* Outage timing interacts with changeover sequences and terminal replenishment. HiGHS can certify gaps only on instances it can solve, so the large-instance gap is unknown.
- *Abandon J if* GATE-SOLVE-02 fails at M2 (gap > 2 % on > 10 of 50 instances). Then either commission UA-FSCI-1 (sparse MILP with time limits) or write an ADR admitting a MILP worker outside the scored core.

**Strongest single observation that would overturn the whole recommendation:** H-FSQL-GIT failing *and* fastmcp moving to 0.7.x in the same quarter. Then the ingest closure is the only fsqlite route while MCP could join main, and the closure count and ownership change. The design survives this (closures are cheap to change in months 0–3), but the closure table in §6.1 would be redrawn.

## 5 Verdicts and bead updates

| Hypothesis | Bead | Verdict | Confidence | Role in the final design |
|---|---|---|---|---|
| H-B1-A copy sibling topology | `bb-m5j` | **SURVIVE (amended)** | medium | Skeleton: closures main / mcp / workers / worker-fsim / oracle, ingest as fallback. Amended: toolchain and fsci posture chosen explicitly; rider switch added. |
| H-B1-B maximal consume | `bb-5nt` | **KILL** | high | Physics crates cannot be git-consumed (sibling path edges); fs-matdb is downgraded to Data + Oracle. |
| H-B1-C copy mining | `bb-vsn` | **KILL** | high | Posture rejected; `lifts.toml` format kept as a Pattern. |
| H-B1-D scored core + shell | `bb-0ey` | **SURVIVE (amended)** | medium | Merged into A as the core/shell partition with `check-core-closure`, core-on-stable and per-binary closure manifests. "Rider-free" claim dropped: rider-measurable only. |
| H-B1-E MINING precedent literally | `bb-zce` | **DOWNGRADE** | high | Guide + pack + oracle test half adopted; code half becomes non-blocking capability asks. |
| H-B1-F cards/oracles upstream, laws native | `bb-imf` | **SURVIVE (amended)** | medium | The matdb routing rule, plus six schema asks, an FC-side licence screen and the Bond-edge correction. |
| H-B1-G shared wire crate | `bb-1ry` | **KILL** (v1) | medium | Revisit when `fquarry-wire` exists and passes GATE-AGG-IFACE-01. |
| H-B1-H by-reference exchange | `bb-y9e` | **SURVIVE (amended)** | medium | The seam. Amended: FC owns `BinMoistureState`; explicit unit bridge; no time limits cross the seam. |
| H-B1-I production MILP | `bb-9kn` | **KILL** | high | HiGHS is dev-only Oracle; fsci MILP is unfit. |
| H-B1-J decomposition | `bb-ete` | **SURVIVE (hypothesis)** | medium | Production solver path; gated by GATE-SOLVE-01/02 and H-NS-SCALE-A/B. |

## 6 Recommended design

### 6.1 Closures and the one-runtime rule (DESIGN)

| Closure | Workspace | asupersync identity | Toolchain | Members | Talks to others by |
|---|---|---|---|---|---|
| **core** (a closed subset of main) | `franken_concrete/` | **none** (GATE-CORE-01) | workspace pin; must also pass `cargo +1.95.0 check` (GATE-CORE-STABLE-01) | fconc-core, fconc-wire, fconc-ledger, fconc-materials, fconc-solve, fconc-world, fconc-gym (bin `fconc-sealer`), fconc-verify | — |
| **main** (the shell) | `franken_concrete/` | crates.io `=0.7.0` (tag `d6364ac47`), **registry source only** | `nightly-2026-08-31` | core + fconc-runtime, fconc-cli (bins `fconc`, `fconcd`), fconc-projection (if H-FSQL-GIT), fconc-tui (M2) | local sockets; exchange files |
| **ingest** (fallback only) | `ingest/` | 0.6.2 via crates.io `fsqlite =0.5.1` | `nightly-2026-08-31` | fconc-ingest (public-data parsers, projection builder) | exchange files |
| **mcp** | `mcp/` | `=0.6.2` via `fastmcp-rust =0.14.0` | `nightly-2026-08-25` (E182) | fconc-mcp → fconc-wire only | the CLI socket (front door) |
| **workers** | none (binaries) | any | any | `fa`/`fad`, `focr`, `fw`, `fmd`, `frankenmermaid` | subprocess + JSON |
| **worker-fsim** | `workers/fsim/` (pinned sibling checkouts in the layout frankensim expects) | frankensim's own (path) | `nightly-2026-07-06` (E127) | matdb-pack parity, ShiftedMobility/Bond/solute oracles, fs-conduction truth surfaces | emits exchange objects with digests; never linked |
| **oracle** (dev only) | `oracle/` | any | any | HiGHS (binary), fsci `=0.5.1`, fnx-algorithms `=0.4.1`, NetworkX, SciPy | fixture files |

Invariants (DESIGN; each has an xtask check):
- **INV-SUB-1 (closed core).** A core crate's normal-dependency closure holds only std, other core crates and the allowlist `{serde, serde_json}`. No asupersync, fsqlite\*, fastmcp\*, ftui\*, rayon, tokio or nalgebra (`xtask check-core-closure`).
- **INV-SUB-2 (one id).** Exactly one asupersync package id per closure per target, taken from `cargo metadata` per target and never `--target all` (mining's emscripten-cfg lesson, R5 §2.7). In main its source is the crates.io registry (`xtask check-runtime-ids`; refusal `FCONC-REF-5xx SecondRuntimeId`, exit 8).
- **INV-SUB-3 (real use).** Only fconc-runtime and fconc-projection name asupersync in `[dependencies]`. Only fconc-runtime builds the runtime or calls `open_child_region`. At least one non-test `asupersync::Cx` call site is reached by a normal command (`fconc doctor`), the aggregates ADJ-X1-3 rule (`xtask check-stack-use`).
- **INV-SUB-4 (Cx locality).** A `Cx` never crosses a process boundary and never appears in a fconc-wire type. Kernels take `KernelCtl`, never `Cx` (forestry ADR-SUB-10).
- **INV-SUB-5 (who scores).** Only `fconc-sealer` (core, own OS user) computes scores. A receipt carries the core binary digest, world-spec digest, PolicyArtifact digest and the sealed-seed commitment.
- **INV-SUB-6 (FrankenSim).** No frankensim crate appears in any FC Cargo closure except worker-fsim.
- **INV-SUB-7 (provenance).** Every lift has a `registries/lifts.toml` row. Every Data corpus has a pinned digest. Every worker has a git rev, binary digest and exit-table digest.

### 6.2 Crate map: concrete-local (DESIGN)

Main workspace ≤ 12 crates through M2, excluding `xtask` and `fconc-labtests` (the aggregates cap rule, `PLAN_SPINE.md:190-193`). Modules are written with their future crate boundary so a split is mechanical.

| # | Crate | Set | From | Modules (→ later crate) | Owns | Depends on |
|---|---|---|---|---|---|---|
| 1 | `fconc-core` | core | M0 | `ids`, `time`, `units`, `money`, `rng` (lift Philox), `hash` (lift BLAKE3), `det` (lift det math), `refusal` (generated), `kernelctl`, `claim` (→ `fconc-claim` M2), `noclaim`, `policy::rider` | ID spine types (B2/B7 own the semantics), `ConcreteTime(i64 µs)` checked, integer masses (`MassLb(i64)`, `MassG(i64)`), `Money` (i128, 10⁻⁴ minor units, lifted from fmine-units), `KernelCtl`, `NoClaimFlags` (ZST), the rider decision function | std |
| 2 | `fconc-wire` | core | M0 | `envelope` (FMT-ENV-1), `exchange`, `agg`, `fa_intent`, `fsim` | Cx-free records for every closure and sibling | core, serde |
| 3 | `fconc-ledger` | core | M0 | `cas`, `journal`, `segment`/`mmr` (lift fmine-ledger), `forecast_registry` | the authority store | core |
| 4 | `fconc-materials` | core | M0 reader, M1 cards | `matdb` (seed-v1 reader), `cemdb`, `alias`, `licence_screen`, `agg_ref`, `cards::{bogue, maturity, strength_age, hydration, kiln_zone, fine_grind, durability, mix}` (→ `fconc-physics` M2) | material answers with receipts; rung-0 formula cards | core, ledger |
| 5 | `fconc-solve` | core | M1 | `dense_exact`, `pdlp` (narrow lift of fmine-lp), `netsimplex` (lift fnx), `graph` (CSR, refusing weights, isochrones), `assign`, `decomp::{outage_enum, fix_relax, siting}` | solvers under `WorkBudget`, with certificates | core |
| 6 | `fconc-world` | core | M1 | `des`, `rmx`, `kiln`, `mill`, `silo`, `terminal`, `market` (content from B2/B4) | sealed-world kernels | core, materials, solve |
| 7 | `fconc-gym` | core | M1 | `season`, `policy`, `score`, `baselines`, `exploits`; bin `fconc-sealer` | scoring; the sealer process | core, ledger, world, solve, materials |
| 8 | `fconc-verify` | core | M0 | `certs`, `mmr`, `cas`, `receipts`, `manifest` | std-only offline verifier (fmine-verify pattern) | core, ledger, wire |
| 9 | `fconc-runtime` | shell | M0 | `regions`, `budgets`, `supervise`, `fa_bridge` (→ `fconc-fa-bridge` M3), `fsim_bridge` | sole asupersync owner | asupersync, core, wire, ledger |
| 10 | `fconc-cli` | shell | M0 | `verbs` (generated), `robot_docs`, `doctor`; bins `fconc`, `fconcd` | the front door | runtime + core |
| 11 | `fconc-projection` | shell | M1 | `tickets`, `orders`, `silos`, `rtree`, `shard` | rebuildable fsqlite projections, sharded per company-year (R5 §7.3) | fsqlite (git rev), runtime, ledger |
| 12 | `fconc-tui` | shell | M2 | `board`, `silos`, `campaign` | read-only console | ftui `=0.11.1`, runtime |
| — | `xtask` | dev | M0 | `gen-refusals`, `gen-verbs`, `gen-flags`, `check-runtime-ids`, `check-core-closure`, `check-stack-use`, `check-lifts`, `rider-closure`, `check-ot-verbs`, `matdb-parity` | governance | — |
| — | `fconc-labtests` | dev | M0 | LabRuntime protocol tests | dev-dependency only, so `full-runtime` never reaches production features (H-AS-LABGATE) | asupersync (dev), frankenlab `=0.7.0` (dev) |
| — | `fconc-mcp` | mcp | M2 | ≤ 7 tools per cluster; live dispatch never above L1 | sidecar | fastmcp-rust `=0.14.0`, fconc-wire |
| — | `fconc-ingest` | ingest | M0 (fallback) | parsers, projection builder | — | fsqlite `=0.5.1` |

**Upstream (not concrete-local):** matdb cementitious guides, packs and oracle tests (§6.8); the asks in §6.8.5 and §6.9.

### 6.3 Posture per dependency (DESIGN; draft `franken-stack.lock` rows)

| Dependency | Posture | Pin | Closure | Confined to | Admission gate | Fallback |
|---|---|---|---|---|---|---|
| asupersync | **Consume** | crates.io `=0.7.0`; `default-features = false`; features from the tag's `Cargo.toml`, never HEAD's; banned: `slim-runtime-profile`, `sqlite`, `kafka`, `nightly-outcome-try` | main | fconc-runtime (fconc-projection via fsqlite's API) | INT-AS-001 | KILL-AS → std daemon (R5 Fallback A-F) |
| frankenlab | Consume (dev) | `=0.7.0` | dev | fconc-labtests | GATE-LAB-01 | none |
| frankensqlite | **Consume** if H-FSQL-GIT holds | git `5a171382` (fsqlite 0.5.1-626, asupersync registry 0.7.0), `default-features = false`, features chosen at M0 (needs `native`, `async-api`, `rtree`; not `fts5`) | main, else ingest | fconc-projection | H-FSQL-GIT + INT-FSQL-001 (rebuild from ledger) | KILL-FSQL-MAIN → ingest closure on `=0.5.1` |
| frankenscipy | **Oracle** at M0–M2 | crates.io `=0.5.1` | oracle | fixtures | — | — |
| franken_networkx | **Lift** `network_simplex_int.rs` + **Oracle** fnx-algorithms | git `efbec544` + file SHA-256; crates.io `=0.4.1` | core / oracle | fconc-solve | GATE-LIFT-01 + KAT parity | own successive-shortest-path |
| franken_mining | **Lift** (ledger, Money, narrow fmine-lp + sparse) + **Pattern** (gen, calib, authz, refusal registry, lifts.toml) | git `b7179c32` + per-file SHA-256 | core | fconc-core, -ledger, -solve, -verify | GATE-LIFT-01 | own code |
| frankensim | **Lift** (det, BLAKE3, Philox from the origin, one hop) + **Data** (seed-v1) + **Worker** (oracles, truth surfaces) + **Pattern** (fs-matdb semantics, fs-evidence colours) | git `09fa00f3` | core (lifts), worker-fsim | fconc-core, fconc-materials | GATE-LIFT-01, GATE-MATDB-01 | KILL-FC-FSIM-CONSUME → permanent |
| franken_accounting | **Worker** `fa --json`, `fad` | git `a9b50b3e` + binary digest + exit-table digest | workers | fconc-runtime::fa_bridge | INT-FA-001 (B7) | signed intent outbox |
| fastmcp_rust | **Consume** in mcp | crates.io `=0.14.0` | mcp | fconc-mcp | INT-MCP-001 (verb parity) | CLI envelope only |
| frankentui | **Consume** (M2) | crates.io `=0.11.1` (optional `^0.7.0` unifies with `=0.7.0`) | main | fconc-tui | INT-TUI-001 | CLI + reports |
| franken-kernel / -evidence / -decision | **Pattern** | — | — | — | — | they define a second `Cx` type (`franken_kernel/src/lib.rs:528`) |
| franken_ocr, franken_whisper | **Worker** | rev + binary digest | workers | ingest bridge | INT-OCR-001, INT-FW-001 | manual entry |
| frankensearch | **Skip** until it is on `^0.7` | — | — | — | — | capped fsqlite FTS per shard |
| HiGHS | **Oracle** | version + binary digest | oracle | fixtures | GATE-ORACLE-01 | — |
| franken_aggregates | **Pattern** now; **Data by reference** later | plan-file digests now; corpus id + digest later | — | fconc-wire::agg, fconc-materials::agg_ref | GATE-AGG-IFACE-00/01 | sealer's exogenous aggregates service |
| fgdb, frankenjax, frankentorch, franken_nlp, fdgr, frankenfs, frankengit, franken_engine | **Skip** | — | — | — | — | — |

### 6.4 Pin policy (DESIGN)

- **P-1 Exact pins.** `=` for every crates.io dependency, a full git rev for every git dependency, no floating branches. The pins live in `franken-stack.lock` (mining's schema plus `closure` and `call_site_gate`, R5 §8).
- **P-2 One id per closure per target** (INV-SUB-2).
- **P-3 Source as well as version.** asupersync in main comes from the crates.io registry, with no `[patch]` to a path or git source. Reason: fsqlite requires "one Asupersync package version AND source" (`frankensqlite/Cargo.toml:216-217`), and frankensim shows a path checkout labelled 0.7.0 that is really v0.7.0-240 (E130).
- **P-4 Features from the tag.** Read features from `git show v0.7.0:Cargo.toml`, never HEAD (HEAD's `service-protocols = ["full-runtime"]`, E104). Ban `slim-runtime-profile` in main: by the tag's own comment it shrinks other consumers' surfaces in the same graph (T-CX).
- **P-5 Toolchains.** Main uses `nightly-2026-08-31` (asupersync tag, fsqlite and fsci all pin it). Core must also pass `cargo +1.95.0 check` with zero `#![feature]` (asupersync builds on stable with `nightly-outcome-try` off, E103). The mcp closure uses `nightly-2026-08-25`, worker-fsim `nightly-2026-07-06`. Toolchains are bumped deliberately, never to a floating nightly.
- **P-6 Workers.** Each is pinned by git rev, binary digest and exit-table digest (forestry FF-FA-00, E174).
- **P-7 Lifts from the origin.** Rows are `{source_repo, path, commit, sha256_at_lift, licence, licence_sha256, target, guard_test}`, extending mining's row with `licence_sha256`. Lift primitives from frankensim (the origin), not from mining's copies, so provenance has one hop.
- **P-8 Pin moves are beads.** Each carries a closure diff and a rider-manifest diff. Pins are frozen for the life of a confirmation campaign, and the core digest is in every receipt.
- **P-9 Data pins.** matdb `seed-v1` at a frankensim commit plus per-pack BLAKE3; aggdb by corpus id plus digest.
- **P-10 Re-convergence.** A move from Lift/Worker to Consume for any fs-\* crate requires GATE-FC-FSIM-RECONV (R3 §7.3): one asupersync id in frankensim's locks equal to FC's; no `../../../` paths; builds on FC's toolchain; consumable without the full workspace.

### 6.5 How one `Cx` is reached (DESIGN; API names anchored at E113–E115, exact entry points confirmed at M0)

```text
fconcd (process; main closure; one asupersync package id, registry =0.7.0)
└─ fconc_runtime::serve(cfg)                  the ONLY place a runtime and a root Cx<cap::All> exist
   └─ ProcessRegion
      └─ CompanyRegion{company}               rest_for_one
         ├─ LedgerWriterRegion   Cx<TIME,IO>  single writer: CAS + hash chain
         ├─ WorldRegion          Cx<none>     drives the Cx-free DES; KernelCtl.cancel = checkpoint() every ≤ 10^4 events
         ├─ ReplicateRegion      Cx<SPAWN>    JoinSet fan-out across replicates; seeds are inputs
         ├─ AgentSessionRegion*  Cx<TIME,IO>  Budget{deadline, poll_quota, cost_quota = charged simulated µs}
         ├─ SolverRegion         Cx<SPAWN>    fconc-solve jobs; cancel → (incumbent, bound, certificate)
         ├─ ProjectionRegion     Cx<IO>       &Cx handed to fsqlite's async API: same package AND source (P-3)
         ├─ WorkerBridgeRegion   Cx<TIME,IO>  fa/fad, focr, fw, worker-fsim as subprocesses
         └─ OperationsRegion     Cx<SPAWN,TIME,IO>  CLI socket, MCP-sidecar socket, TUI feed, doctor
fconc-mcp (separate process; mcp closure; its own asupersync 0.6.2 runtime) ── FMT-ENV-1 over the CLI socket
fconc-sealer (separate OS user; core; NO asupersync)                       ── std UnixStream protocol
```

```rust
// fconc-core (core, std-only). Kernels see this, never a Cx (INV-SUB-4).
pub struct KernelCtl<'a> {
    pub seed: PhiloxKey,              // keyed by (scenario, replicate, company, site, entity, event_kind, seq)
    pub now: ConcreteTime,            // checked i64 µs; overflow is an error, never saturation
    pub budget: WorkBudget,           // pivots / events / iterations: host-independent
    pub determinism: DeterminismClass,
    pub cancel: &'a dyn CancelProbe,  // implemented in the shell by Cx::checkpoint()
}
pub trait CancelProbe { fn should_stop(&self) -> bool; }
```

Rules: a `Cx` is never serialized, never stored in a wire type, and never passed to a core crate. `franken_kernel::Cx` is never used (Pattern only). Capability rows use asupersync's `CapSet<SPAWN,TIME,RANDOM,IO,REMOTE>` (R5 §3.5); the row names above are illustrative, not API names.

### 6.6 The licence rider as a single switch (DESIGN; not a legal reading)

**The switch** is one value in one owner-signed file. Everything else is computed.

```toml
# registries/rider_ruling.toml  (FMT-RIDER-FC-1)
schema_version = 1
ruling = "unruled"   # unruled | permitted | permitted-scoped | restricted-excluded | rider-free-required
licence_sha256 = "32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509"  # the text being ruled on (T-RID)
written_permission_cas = ""   # CAS digest of the permission document; required for permitted / permitted-scoped
scoped_activities = []        # permitted-scoped only
ruled_at = ""
signature = ""                # owner HumanRoot signature over the canonical bytes (authority model: B7)
```

**Computed inputs.**
- `ProviderClass`, declared at agent enrolment: `RestrictedParty{OpenAI | Anthropic | Affiliate | OnBehalfOf}`, `Other{name}`, `ScriptedBaseline`, `Human`. An undeclared provider is treated as `RestrictedParty` (fail-closed).
- `Activity`, a closed enum:
  - `ACT-EVAL-DISCOVERY`: the agent operates the simulator in a discovery lane;
  - `ACT-EVAL-CONFIRM`: the agent's PolicyArtifact is scored by the sealer;
  - `ACT-PUBLISH`: scores or receipts naming the agent leave the machine;
  - `ACT-DISTRIBUTE`: binaries or fixtures are given to, or made for, a Restricted Party;
  - `ACT-CORPUS`: code, fixtures or transcripts are exported into a dataset, training or evaluation corpus;
  - `ACT-HOST`: FC is hosted for external access.
- `RiderManifest(bin)` from `xtask rider-closure`: every package in the binary's Cargo closure, every lift, every Data corpus and every worker it spawns, each with its LICENSE digest (full file and file-without-line-3). `rider_components(bin)` is the subset whose digest matches a rider text.

**Decision function.** `fconc_core::policy::rider::admit(ruling, provider, activity, manifests) -> Admit | Refuse(FCONC-REF-5xx RiderRuling)`. It is a pure, std-only function, exit 7 on refusal, tested exhaustively over 5 rulings × 4 provider classes × 6 activities = **120 cells** against a golden table. `fconc doctor --json` reports `rider{ruling, licence_sha256_ok, open, manifest_digest_per_bin}` and never blocks a build. It refuses only the gated activities.

**What changes under each ruling.**

| Ruling | Restricted-Party agents | Non-RP agents, scripted baselines, humans | Architecture change | Program consequence |
|---|---|---|---|---|
| `unruled` (**default until signed**) | refused in every `ACT-*` | admitted | none | Gym validity (B3) and real-lane power (B5) must be shown with scripted baselines and non-RP agents only; their enrolment counts set the power arithmetic. Agents developing FC is outside what software can enforce; `doctor` shows OPEN-RIDER-FC. This matches aggregates' fail-closed default (`P6B.md:192-195`). |
| `permitted` (written permission covering all activities) | admitted | admitted | none | Receipts embed `written_permission_cas`. Cheapest exit; the rider's own text names this path (LICENSE:24-27). |
| `permitted-scoped` | admitted only for `scoped_activities` | admitted | none | e.g. internal discovery and confirmation allowed, `ACT-PUBLISH` refused. |
| `restricted-excluded` | refused permanently | admitted | none | Like `unruled`, made permanent; leaderboards exclude RP families. |
| `rider-free-required` (only a rider-free harness may face RP agents) | admitted only if `rider_components` is empty for **every** binary the agent touches (`fconc`, `fconcd`, `fconc-sealer`, `fconc-mcp`, spawned workers) | admitted | **large** | Either the licensor relicenses the suite crates used, or FC needs clean-room replacements of all lifts (≈ 24–27 k LOC, T-D2) **and** an agent-facing path with no asupersync, fsqlite, fastmcp or ftui, i.e. KILL-AS's std daemon, with FC's own LICENSE rider-free. The manifest lists exactly what must be replaced. |

**Why this is the right shape.** All rulings except the last are one value and no code change. The expensive ruling is bounded by the core/shell partition and fully enumerated by the manifest. FC also emits aggregates-shaped `RiderDisposition` rows (`crate_pin, license_sha256, workflow_kind, actor, beneficiary, exposed_artifacts, written_permission_ref, admitted`; `P6B.md:302-306`), so one owner ruling can serve both siblings. OPEN-LIC-FC-OWN (FC's own LICENSE) defaults to the suite text, byte-identical.

### 6.7 The LP/MILP path (DESIGN; sizes from `b1_known_answers.py`)

| Problem (flagship) | Size | Production solver (fconc-solve, core) | Oracle | Gate |
|---|---|---|---|---|
| Raw-mix LP: LSF/SM/AM windows as linear constraints, cost or deviation objective (FC-2) | 4–12 variables, 6–12 rows | `dense_exact`: FC-native bounded simplex over exact rationals (i128 num/den with overflow refusal), ≤ 64 variables | fsci `linprog`, HiGHS | GATE-SOLVE-01 |
| Concrete mix proportioning by absolute volume, cost minimum under spec windows (FC-1, FC-3) | ≤ 20 variables | `dense_exact` | same | GATE-SOLVE-01 |
| Annual kiln campaign with outage, products, mills, silos, 4 terminals (FC-2) | ≈ 1,872 continuous, ≈ 1,497 rows, 52 outage binaries (SOS1), 312 changeover binaries | `decomp::outage_enum`: enumerate the outage week (≤ 52 or a candidate window), each a sparse LP by `pdlp` with a certified dual bound; changeovers by `fix_relax` (4-week frozen window rolling weekly) | HiGHS MILP on the same instance | GATE-SOLVE-02 |
| Terminal replenishment by rail, barge, vessel (FC-2, FC-4) | single commodity per product, time-expanded | `netsimplex` (exact i64 costs and capacities; Overflow status) | fnx, HiGHS LP | H-NS-SCALE-A |
| National network flow, monthly (FC-5) | ≈ 3.6 k nodes, ≈ 10⁵ arcs per month; 12-month expansion ≈ 4.3 × 10⁴ nodes, ≈ 1.25 × 10⁶ arcs | `netsimplex`, products decomposed; shared capacities by Lagrangian price iteration | HiGHS LP on 1-month instances | H-NS-SCALE-B |
| Terminal siting (FC-4, FC-5 capital) | 50–100 candidate sites | `decomp::siting`: greedy add/drop and interchange, each move evaluated by an exact flow solve, plus a Lagrangian lower bound | HiGHS MILP on reduced instances (≤ 30 sites) | gap ≤ 3 % on reduced instances (M3) |
| Ready-mix dispatch (FC-1) | 10²–10³ loads per plant-day | `assign` (auction or Hungarian) inside B4's rolling heuristic; no MILP in the hot path | fsci `linear_sum_assignment` | B4's gates |

Interface (DESIGN):

```rust
pub enum SolveOutcome<S> {
    Optimal  { sol: S, cert: Certificate },                       // exact or certified
    Feasible { sol: S, bound: f64, gap: f64, cert: Certificate }, // decomposition / PDLP
    Infeasible { farkas: Option<Ray> },
    Unbounded,
    BudgetExhausted { incumbent: Option<S>, bound: Option<f64> }, // WorkBudget hit or shell cancel
    Refused(Refusal),                                            // NaN, negative weight, overflow, size cap
}
```

- `WorkBudget` counts pivots and iterations, so outcomes are host-independent. The shell adds a wall-clock `Budget.deadline` and on cancel receives `BudgetExhausted` with the incumbent.
- `fconc-verify` re-checks every certificate independently. For exact simplex, primal and dual feasibility and complementary slackness are checked in exact arithmetic. For PDLP, the outward-rounded dual bound is checked. For network simplex, all reduced costs on residual arcs must be ≥ 0.
- **No production MILP solver** (H-B1-I killed). If GATE-SOLVE-02 fails, an ADR decides between commissioning UA-FSCI-1 and admitting a MILP worker *outside* the core, and campaign tasks are labelled `heuristic` until then.

### 6.8 The FrankenSim/matdb cementitious expansion (DESIGN unless labelled)

**6.8.1 Routing rule.**
- **Upstream** (frankensim `data/matdb/seed-v1/`): redistributable material *facts* (measured, certified or regulatory) plus oracle tests for *existing* leaf laws. This is the current menu (`AGENTS.md:262-265`, FACT).
- **FC-native** (fconc-materials `cards::*`): laws, correlations, formula cards, mix design, spec arithmetic, reduced kiln and mill models. Prices and anything commercial never enter matdb.
- **FC-private `cemdb`**: facts without a verified redistribution grant. This covers vendor sheets, mill certificates, tenant data, and CEMDATA18 and Thermoddem until their licences are found (R3 finding 15).
- **Pattern only**: Life-365 (all rights reserved), ConcreteWorks (licence OPEN), and ASTM, ACI and AASHTO texts.

**6.8.2 Upstream guide program.** Each guide follows the half of the MINING_* precedent that the menu admits (T-E). It ships:
- `GUIDE.md`, naming the source identity, selected rows, commands and limits;
- manifest and source TSVs;
- one `xtask/tests/cement_*.rs` that exercises a query **and at least one refusal** (R3 §3.3 L9).

Code is never bundled with a guide.

| Pri. | Guide | First packs (licence route per R3 §4; licences [U] for this pass unless E-cited) | KAT | Gym decision |
|---|---|---|---|---|
| **P0** | `CEMENT_KILN_FUELS.md` | `fuel-*-40cfr98-c1` (14 fuels, Table C-1 HHV and kg CO₂/mmBtu); Subpart H constants 0.785 / 1.092 | KAT-10, KAT-11; KAT-2 = 0.784771 / 1.091928 from matdb molar masses (script) | fuel mix, AF substitution, GHGRP CO₂ (FC-2) |
| **P0** | `CEMENT_CALCINATION.md` | an NBS-1989 CO₂(g) row (closes the single-reference set, E160); high-T cp for calcite and CaO | KAT-1; KAT-3 (mixed-reference refusal); KAT-12 (2.038 GJ/t clinker, never reported as kiln duty) | kiln heat balance, process CO₂ (FC-2) |
| **P0** | `CEMENT_HYDRATION.md` | isothermal calorimetry, 65 cements (Zenodo 15212785, CC-BY-4.0 per R3) as `curve` claims over `cure-age` | parity of cumulative-heat curves | precast cycle, mass placement, cold weather (FC-3) |
| **P0** | `CONCRETE_STRENGTH_AGE.md` | open strength curves (Zenodo 24108549 and 18205021, UCI; CC-BY per R3 and QoR E339) over `cure-age`, `cure-temperature`, `water-cementitious-mass-ratio`, `scm-mass-fraction` | KAT-13 parity (cross-mix and cross-age refusals); KAT-15 | mix targets, f′cr margin, stripping (FC-1, FC-3) |
| P1 | `CEMENT_CLINKER_PHASES.md` | NIST SRM 2686a certified, reference and information values (`sample` profile, `certification-class` axis) | KAT-4 with a **mandatory OUTSIDE-U assertion** on belite (−4.90 pts) and aluminate (+1.17 pts) (script) | clinker quality vs fuel; Bogue discipline (FC-2) |
| P1 | `CEMENT_SCM_REACTIVITY.md` | fly ash F/C, slag, silica fume, calcined clay, limestone (open sources only) | composition closure | SCM substitution under supply shocks (FC-1, FC-2) |
| P1 | `CONCRETE_CHLORIDE_CARBONATION.md` | RCM chloride data (CC0), carbonation for 48 mixes (CC-BY) | KAT-6, KAT-16 | durability specs and bids |
| P1 | `CONCRETE_THERMAL_MASS.md` | existing Moreno and CFAST rows plus aggregate references (§6.9) | coupling parity in worker-fsim | mass placements |
| P1 | `METHOD_PRECISION.md` (joint with aggregates) | repeatability and reproducibility for C39, C109, C204, C1260, C566 … | — | acceptance risk, target mean (B6) |
| P2 | refractories (redistribution-granted only), creep and shrinkage data (Zenodo 8150177), ASR and F–T, fresh rheology (NIST SP 946) | — | as R3 §6.4 | campaign length, camber, warranty, retempering |
| P3 | bulk handling (Janssen), reinforcement | — | KAT-8 | silo inventory, procurement |

Upstream oracle tests for existing leaf laws:
- the Bond refusal at a 40 µm product (KAT-9; its exact message is `comminution.rs:198-201`);
- solute erfc parity (KAT-6);
- Buckingham–Reiner identities on the HB pipe card (KAT-7);
- the existing static-vs-dynamic modulus and Moreno cross-mix refusals.

FC-side oracles that stay in worker-fsim, not upstream:
- `ShiftedMobility` ≡ Arrhenius equivalent age on linear segments (KAT-5: 2.85230 d and 1.78733 d; T-F2);
- fs-conduction transient truth surfaces for mass concrete;
- NASA-9 kiln-gas enthalpies.

**6.8.3 Stays downstream (FC-native, labelled).**
- **Mix design.** ACI 211 absolute volume; f′cr arithmetic is B6's. These are formula cards labelled `StandardConformance`-style, citation only, never `Validated` (R3 finding 16).
- **Maturity.** C1074 Nurse–Saul and Arrhenius integrators over logged temperature histories, by per-segment summation (T-F2).
- **Strength laws.** ACI 209 strength–age `t/(a+bt)`; KAT-15 keeps the non-normalised f(28)/f₂₈ = 1.0072 to catch silent renormalisation. Strength–maturity and the w/cm law.
- **Bogue potential.** Key `potential-phase-mass-fraction`, never `phase-mass-fraction`; validity A/F ≥ 0.64 (SRM 2686a A/F = 1.014, script).
- **Kiln zone heat and mass balance** (B2 sets the fidelity).
- **Fine-grinding and Blaine-to-strength card.** It carries its own refusal; Bond is refused below 70 µm, and raw meal straddles that edge (T-F4).
- **Durability.** erfc and √t cards.
- **Private data.** Admixture dose-response is cemdb-private.
- **Commercial data.** Prices, offers, freight, mill certificates and all tenant data.
- **Spec limits.** C150, C595, C1157, C618 and C94 limits become edition-tagged FC constants with a citation (B6 owns their status lattice).

**6.8.4 Schema asks (S1–S6).** FC implements every field below in its own extension file, so the matdb compiler, which refuses unknown records (`unknown_manifest_record`, R3 §3.1), never sees them. The extension is `cemdb/<pack>/fconc_ext.tsv` with header `fconc.cemdb-ext.v1`.

| ID | Ask | Why (FACT) | Menu fit | FC default meanwhile |
|---|---|---|---|---|
| S1 | Machine-readable `license_class` plus `commercial_use` and `derivatives` flags; refuse unknown classes | Licence is free text, with no SPDX or NC screen (E153); two CC BY-NC-ND packs admitted (E155) | data hygiene; likely in menu (UA-FSIM-9) | FC `LicenceClass` map of all observed strings; unknown strings refused |
| S2 | Uncertainty distribution family, coverage factor k and correlation group | The grammar is `absolute|relative` + number, unit, confidence (`matdb_pack.rs:2131-2160`); SRM values are k = 2 | compiler change: CAP | ext-file fields |
| S3 | Method-precision record (method id + edition, r, R, n_labs, range) | 97.2 % `unstated` → NoClaim (E145, E150) | card family + schema: partial (UA-FSIM-8) | ext-file record |
| S4 | Canonical alias table for keys, with a ratchet | `compression-strength` 12 vs `compressive-strength` 22; four age axes (E163) | yes (UA-FSIM-11) | `registries/matdb_aliases.toml`, signed rows, one refusal test each |
| S5 | Measurand-support tag (specimen / in-place / material) | A cylinder strength is a Contract measurand about specimens, not the structure (QoR B2 brief) | CAP | ext-file field; B2 owns the semantics |
| S6 | Derived-claim provenance: input claim hashes and reference-set identity | Calcination ΔH mixes three reference sets (E160); KAT-3 | CAP | FC computes and records it in the receipt |

**6.8.5 Upstream-ask list (consolidated).** "Blocking" means it blocks an FC milestone; none does.

| ID | Ask | Type | In menu | Blocking | Pri. |
|---|---|---|---|---|---|
| UA-FSIM-13 | Fuel cards from 40 CFR 98 Table C-1 and the Subpart H constants | CARD | yes | no | P0 |
| UA-FSIM-2a | Calcination cards: NBS-1989 CO₂(g) row; calcite and CaO high-T cp | CARD | yes | no | P0 |
| UA-FSIM-11 / S4 | Key alias table + ratchet | INFRA/CARD | yes | no | P0 |
| UA-FSIM-6′ | Oracle tests: Bond 40 µm refusal, solute erfc, Buckingham–Reiner (excluding the ShiftedMobility maturity claim, which stays FC-side) | ORC | yes | no | P0 |
| UA-FSIM-12 | One asupersync identity in frankensim; reconcile `Cargo.lock` / `constellation.lock`; remove `../../../` paths (= FD-FSIM-06) | INFRA | yes (compile repair) | no (gates only P-10) | P1 |
| UA-FSIM-9 / S1 | Machine-readable licence class | INFRA | likely | no | P1 |
| UA-FSIM-5 | Clinker-phase thermochemistry cards (redistribution-granted sources) | CARD | yes | no | P1 |
| UA-FSIM-17 | SCM composition and reactivity cards | CARD | yes | no | P1 |
| UA-FSIM-8 / S3 | Method-precision pack family (joint with aggregates) | CARD + schema | partial | no | P1 |
| UA-FSIM-18 | NASA-9 NO, NO₂, HCl (and KCl/NaCl vapour) | CARD | yes | no | P2 |
| UA-FSIM-19 | Register matdb-query, comminution and shifted-mobility in `capability-maturity.json` | INFRA | yes | no | P2 |
| UA-FSIM-2b | `MineralReaction::CalciteCalcination` endpoint | CAP | no | no | P1 |
| UA-FSIM-1, -3, -4, -7, -10, -16, -20; S2, S5, S6 | Hydration heat source coupling; aging creep; D(t,T); fine grinding; mixed convection; pumping; `StandardConformance` colour; schema CAPs | CAP | no | no | after Component contract v1 |

**6.8.6 The FC Data reader contract (fconc-materials::matdb).**
- **What it reads.** `seed-v1/<pack>/{manifest,properties,interface}.tsv` at the P-9 pin, never compiled binaries (they are not committed, E152). It computes BLAKE3 per pack, and GATE-MATDB-01 checks parity against worker-fsim's `xtask matdb-pack` output.
- **Licence screen.** `LicenceClass × Use{SealedTruthInternal, AgentVisibleAnswer, RedistributedFixture, PublishedReport, CommercialLane}`. NC/ND classes admit only the first two. An unknown class is refused (`FCONC-REF-2xx LicenceClassUnknown`). The screen is a conservative engineering rule, not a licence interpretation.
- **Uncertainty.** `Unstated` uncertainty makes an agent-visible numeric answer a NoClaim (parity with E145). A sealed truth model may use the value as a nominal centre only with a misspecification width registered in the world spec (B2/B3).
- **Aliases.** Every alias is a signed row `{from, to, kind, justification, refusal_test}`. There is never a silent merge.
- **Receipts.** Every answer returns `MaterialReceipt{pack_id, pack_blake3, property_key, axis_point, evidence_colour, licence_class, alias_applied}`.
- **False friends.** A deny list (R3 §4): `caloric::proximate` (food), fs-porous food kinetics, the acoustic "Janssen", alumina-AD96, Norton metal creep, CFAST rows as specimens. Each is refused with `FCONC-REF-2xx FalseFriendSource`.

### 6.9 The aggregates seam (DESIGN)

**What crosses.**
1. Properties, by reference and hash.
2. The custody/moisture stream.
3. Offers and supply events.

**What does not cross.**
- Time limits on fresh concrete.
- Concrete-response cards.
- Any shared crate or process.

```rust
// fconc-wire::agg — FC's own schema copy; field names mirror the sibling plan where it defines them.
pub struct AggPropertyRef {                 // a claim in the sibling's aggdb, never copied without this tuple
    pub corpus_id: CorpusId,                // sibling FMT-CORPUS-1
    pub pack_id: String, pub pack_blake3: [u8; 32],
    pub property_key: String,               // method-keyed; the sibling owns the key set
    pub axis_point: Vec<(String, String)>,
    pub evidence: EvidenceColour, pub licence_class: LicenceClass,
}
pub struct AggCustodyReceipt {              // subset of the sibling's CustodyTransferEvent (P3A.md:739, 818)
    pub event_id: ExchangeId, pub ticket_id: String, pub product_id: String, pub lot_id: String,
    pub origin_entity_id: String, pub destination_site: SiteId, pub internal_transfer: bool,
    pub as_weighed_wet: MassLb,             // bridged: lb = round_half_even(st × 2000); bridge id recorded
    pub moisture_claim: MoistureClaimRef,   // basis ∈ {AsWeighed, Dry, WetBasisFraction, DryBasisFraction} (P2.md:207)
    pub reconciled_dry: Option<MassLb>, pub weighed_at: ConcreteTime,
}
pub struct AggOffer {                       // an offer (Contract measurand), never a truth
    pub offer_id: ExchangeId, pub product_id: String, pub source_id: String,
    pub basis: PriceBasis,                  // Fob | Delivered { destination: SiteId }
    pub fob: Money, pub haul: Option<Money>, pub delivered: Option<Money>,
    pub per: QuantityUnit,                  // ShortTon; bridged explicitly, never implicitly
    pub valid: (ConcreteTime, ConcreteTime), pub runner_up: Option<Money>,
}
pub struct AggSupplyEvent { pub kind: SupplyEventKind /* QuarryOutage | SourceDelisted | GradationShift | ApprovalRevoked */,
    pub product_id: String, pub source_id: String, pub from: ConcreteTime, pub until: Option<ConcreteTime>,
    pub evidence: EvidenceClass }

// FC-owned state at the concrete plant (T-H2): seeded by the delivered claim, updated by probes and a moisture model.
pub struct BinMoistureState { pub plant: PlantId, pub bin: BinId, pub total_moisture_dry_basis: Fraction,
    pub absorption: AggPropertyRef, pub last_probe: Option<ProbeReading>, pub seeded_from: ExchangeId,
    pub model: MoistureModelId }
```

**Ownership.**

| Card or object | Owner | The other side |
|---|---|---|
| Measurement keys: gradation, FM, SG (OD/SSD), absorption, dry-rodded unit weight, LA, soundness, Micro-Deval, ASR reactivity class, chloride and sulfate content, CoTE measurement, pyrrhotite content | aggregates | FC references them by `AggPropertyRef` |
| Method precision for aggregate tests | aggregates (joint `METHOD_PRECISION` family) | FC consumes it for acceptance risk |
| Product identity, source qualification, approvals | aggregates | FC references them |
| Custody receipts and the delivered-moisture claim | aggregates | FC seeds `BinMoistureState` |
| Offers and supply events | aggregates | FC treats offers as Contract offers with validity windows |
| Bin moisture at batching; batch-water correction | **FC** | — |
| Concrete-response cards: water demand → w/cm, yield, ACI 211 coarse-aggregate volume, C1778 prevention level, thermal-mass inputs | **FC** | aggregates supplies inputs |
| `agg-concrete-water-demand-v1` | co-owned: aggregates owns inputs and aggregate-axis validity; FC owns the response and its use | OPEN-AGG-WD default: FC-native card; the sibling's card is an Oracle |
| Fresh-concrete age and discharge limits | **FC** (contract terms; B4/B7) | UA-AGG-3 removes "90-minute window" |
| Internal transfer prices | each side's books, with invariance tests on both sides | FC's FA pack (B7) |

**Transport.**
- FC reads content-addressed objects from a configured, read-only `exchange/` root in the sibling's layout, `exchange/<format-id>/<digest>/` (`P6A.md:123`).
- FC writes only to its own `exchange/` root and never writes in the sibling.
- In gym worlds, the sealer's exogenous aggregates service emits the same four object types, so the seam is exercised from M0 without the sibling.

**Gates.**
- **GATE-AGG-IFACE-00** (each milestone, warn-only). FC's schema copy is diffed against pinned digests of the sibling plan files that define the fields (`P2.md`, `P3A.md`).
- **GATE-AGG-IFACE-01** (when the sibling has code). Ten golden rows per object type must decode identically in both repos.
  - The gate is deliberately strict: a per-row 95 % match rate passes all 10 rows only 60 % of the time (script).
  - Any mismatch therefore counts as schema drift.

**Asks to aggregates.**

| ID | Ask |
|---|---|
| UA-AGG-1 | Freeze std+serde exchange formats for the four objects, including the SG basis and FM fields |
| UA-AGG-3 | Replace "ready-mix (90-minute window)" with contract-parameterised limits |
| UA-AGG-4 | Per-ticket delivered moisture with basis, sampling time and sampling point, plus a gradation sample id |
| UA-AGG-5 | A seeded supply-disruption feed |
| UA-AGG-7 (new) | Aggregate thermal conductivity and heat capacity, elastic modulus, and a lightweight (C330) class; all are absent per R3 §5.2 A2, A3, A8 |
| UA-AGG-2 | Prefix; resolved: `fquarry`, E097 |

### 6.10 Gates, kill criteria, bets and OPEN items (arithmetic up front)

**Gates.**

| Gate | When | Test | Pass rule and arithmetic |
|---|---|---|---|
| INT-AS-001 | M0 | `cargo metadata` per closure per target; call-site census | exactly 1 asupersync id per closure per target; registry source in main; ≥ 1 non-test `asupersync::Cx` call site reached by `fconc doctor` |
| GATE-CORE-01 | M0 | `xtask check-core-closure` | 0 forbidden packages in any core crate's normal closure; allowlist `{serde, serde_json}` |
| GATE-CORE-STABLE-01 | M0 | `cargo +1.95.0 check -p <core crates>` | green, and 0 `#![feature]` in fconc crates |
| GATE-LIFT-01 | M0 | `xtask check-lifts` | every lifted file has a header, a row, a SHA-256 that matches source@commit, and a passing guard test |
| GATE-RIDER-01 | M0 | `xtask rider-closure` + golden decision table | 120 / 120 cells match; a planted Restricted-Party enrolment under `unruled` exits 7; an undeclared provider is treated as RP |
| H-FSQL-GIT | M0 week 1 | one scratch build via `rch` | 1 id → fconc-projection in main; otherwise KILL-FSQL-MAIN |
| GATE-LAB-01 | M1 | LabRuntime seeds 0…999, fed oracles only (12 of 24, E110) | 0 obligation leaks, 0 divergent traces |
| GATE-MATDB-01 | M1 | FC reader vs worker-fsim | 100 % of consumed packs digest-equal; KAT-13, -14, -17 refusals reproduced |
| GATE-SOLVE-01 | M1 | 100 random raw-mix and mix LPs vs HiGHS | 100 / 100 feasible and \|Δobj\| ≤ 10⁻⁹ relative. Arithmetic: at 99.9 % per-instance success P(pass) = 0.905; at 99 % it is 0.366. The gate is meant to demand an exact solver. |
| H-NS-SCALE-A | M1 | lifted network simplex, one core | ≤ 1 s at 10⁴ nodes / 10⁵ arcs |
| H-NS-SCALE-B | M2 | same | ≤ 30 s at 4.3 × 10⁴ nodes / 1.25 × 10⁶ arcs |
| GATE-SOLVE-02 | M2 | decomposition vs HiGHS on 50 sampled FC-2 instances | ≥ 40 / 50 within a 2 % gap. P(pass) is 0.991 at a true rate of 0.9, 0.584 at 0.8 and 0.079 at 0.7, so it separates "usually fine" from "often wrong". |
| GATE-UPSTREAM-01 | M1 | `CEMENT_KILN_FUELS` guide + packs + refusal test proposed upstream | proposal exists; response tracked |
| GATE-AGG-IFACE-00 / 01 | each M / when sibling code exists | §6.9 | §6.9 |

**Kill criteria.**

| Kill | Trigger | Action |
|---|---|---|
| KILL-AS | INT-AS-001 fails at M0 | Run `fconcd` on std threads and sockets, keeping the region and obligation vocabulary as types; file the debt as a bead; retry at the next asupersync release |
| KILL-FSQL-MAIN | H-FSQL-GIT fails | Ingest closure on fsqlite `=0.5.1` (asupersync 0.6.2) |
| KILL-UPSTREAM | first P0 guide refused, or no response by M2 | Cementitious cards stay permanently in `cemdb`, in the same TSV grammar; asks stay open |
| KILL-FC-FSIM-CONSUME | GATE-FC-FSIM-RECONV (P-10) not met by M3 | Permanent Lift / Data / Worker |
| KILL-DECOMP | GATE-SOLVE-02 fails at M2 | ADR: UA-FSCI-1 or a MILP worker outside the core; campaign tasks labelled `heuristic` |
| KILL-CORE | core gates cost > 10 % of M0 effort or block M0 exit | Drop core-on-stable; keep the closed-core check and the manifests |

**Bets** (falsifier → milestone).

| Bet | Falsifier | Tested at |
|---|---|---|
| BET-B1-1 H-FSQL-GIT: fsqlite git `5a171382` + registry asupersync `=0.7.0` give one id | `cargo tree -i asupersync` shows two ids or a compile error | M0 week 1 |
| BET-B1-2 The core builds on stable 1.95 | any core crate needs `#![feature]` | M0 |
| BET-B1-3 frankensim accepts card-data guides (AS-04) | first P0 guide refused or unanswered | M2 |
| BET-B1-4 Decomposition gap is small | GATE-SOLVE-02 | M2 |
| BET-B1-5 The lifted network simplex scales | H-NS-SCALE-A/B | M1 / M2 |
| BET-B1-6 The rider ruling arrives by the end of M0 (Month 3) | still `unruled` at M0 exit → B3/B5 size power with non-RP and scripted agents only | M0 |
| BET-B1-7 The next asupersync release keeps `lab` behind `full-runtime` (H-AS-LABGATE) | absorbed by the dev-only `fconc-labtests`; no production change either way | at release |

**OPEN items** (each with a fail-closed default).

| OPEN | Question | Owner | Due | Fail-closed default |
|---|---|---|---|---|
| OPEN-RIDER-FC | The ruling value | owner / licensor (+ counsel) | M0 | `unruled`: refuse RP agents in every `ACT-*` |
| OPEN-LIC-FC-OWN | FC's own LICENSE | owner | M0 | byte-identical suite LICENSE (`32a82e0a…`) |
| OPEN-FSQL | fsqlite in main or ingest | FC lead | M0 week 1 | ingest closure |
| OPEN-TOOLCHAIN | main on stable or nightly | FC lead | M0 | `nightly-2026-08-31`; core must pass the stable check |
| OPEN-FSCI | Consume fsci-opt in the shell | FC lead | M2 | Oracle only (it needs `portable_simd`, nalgebra and rayon; H-RAYON untested) |
| OPEN-NAME-FC | reserve `fconc-*` on crates.io | owner | M0 | do not publish; recheck names at M0 |
| OPEN-MATDB-CAP | acceptance of CAP asks | frankensim maintainers | Component contract v1 | FC-native laws |
| OPEN-AGG-SCHEMA | stability of the sibling's object schemas | aggregates | M1 | FC stub per the sibling plan field lists; warn on drift |
| OPEN-AGG-WD | co-ownership of the water-demand card | both | M1 | FC-native |
| OPEN-AS-NEXT | next asupersync release (lab gate, DPOR) | asupersync | at release | stay on `=0.7.0`; lab tests dev-only |
| OPEN-FSQTY-0831 | does fs-qty build on `nightly-2026-08-31`? | frankensim | — | fs-matdb is never linked |

## 7 Flagship check

| Flagship | What B1 supplies | Risk B1 leaves open |
|---|---|---|
| **FC-1** Metro ready-mix | Core DES and `assign` for dispatch (no MILP in the hot path); `dense_exact` for mix proportioning; strength–age, maturity and SCM cards (P0/P1 guides plus FC-native laws) for f′cr, cementitious and SCM % targets; the aggregates seam supplies custody receipts, delivered moisture and offers, and FC owns `BinMoistureState` for batch water; ticket projections sharded per company-year | Bin-moisture streams have no free data (tenant-only), so moisture truth is a sealed misspecification family (B2/B3) |
| **FC-2** Cement plant + terminals | `dense_exact` raw-mix LP (LSF/SM/AM); outage enumeration × PDLP plus fix-and-relax for campaigns (GATE-SOLVE-02); network simplex for terminal replenishment; P0 fuel and calcination cards (KAT-1/2/10/11/12); SRM 2686a and Bogue-as-potential (KAT-4 OUTSIDE U); an FC-native fine-grinding card (Bond refuses < 70 µm; raw meal straddles the edge) | Refractory wear has no free data or open model, so it is a sealed hazard family; finish-mill fine grinding has no open dataset found |
| **FC-3** Precast/prestressed | Calorimetry (P0), FC-native maturity and strength–age for stripping and transfer strength; fs-conduction truth surfaces through worker-fsim for steam-cure truth; bed scheduling by small enumeration or heuristics in `fconc-solve` | The UA-FSIM-1 heat-source coupling is non-blocking; until it lands, curing truth is FC-native rung 1 |
| **FC-4** Regional company | FA as a worker (B7); siting by greedy/Lagrangian with HiGHS oracle gaps; network flow; internal transfers with the aggregates sibling under invariance tests | Cross-book consolidation is not in FA (E172): a B7 issue, with the seam unaffected |
| **FC-5** National twin | Network simplex at time-expanded national size (H-NS-SCALE-B); plant-day flow tables (≈ 2.6 M rows/yr, R5 §7.3) in fsqlite; exchange objects for data products; the rider switch governs any external scoring of RP agents | Plant-level output does not exist publicly (E225 …); B5 owns the labelled estimates |

**Falsifier (b) re-checked for B1's domain.**

Decisive quantities that **have** a published quantitative model and free data:
- **Process CO₂.** Subpart H 0.785 and 1.092; matdb molar masses reproduce 0.784771 and 1.091928 (script).
- **Fuel CO₂.** Table C-1 (R3, eCFR re-read).
- **Calcination enthalpy.** 178.308 / 178.810 kJ/mol from matdb rows; spread 0.50 kJ/mol (script).
- **Clinker potential phases versus certified phases.** Bogue on SRM 2686a (script).
- **Equivalent age.** Arrhenius form; open calorimetry data (CC-BY per R3, [U] here).
- **Solver optimality.** Published formulations; HiGHS as an open oracle ([U] licence).

Decisive quantities that **lack** free data (each must be a sealed misspecification family scored only through harness truth cash, never a calibrated claim):
- plant-bin aggregate moisture time series;
- refractory wear rates;
- finish-mill fine-grinding response below 70 µm;
- admixture dose-response.

None lacks *both* model and data across the whole chain, so falsifier (b) does not fire for B1.

## 8 Plan-ready summary (B1 contribution)

- **Prefix.** `fconc-` crates; bins `fconc`, `fconcd`, `fconc-sealer`, `fconc-verify`, `fconc-mcp`, `fconc-tui`; refusals `FCONC-REF-nnn`. All 404 on crates.io, 0 suite uses (T-PFX). Do not publish (OPEN-NAME-FC).
- **Closures.** core: std + serde, no runtime · main/shell: asupersync crates.io `=0.7.0`, registry source, `nightly-2026-08-31` · ingest: fallback only, fsqlite `=0.5.1` · mcp: fastmcp `=0.14.0`, links only fconc-wire · workers: fa/fad, focr, fw by subprocess · worker-fsim: frankensim, never linked · oracle (dev): HiGHS, fsci, fnx, NetworkX, SciPy.
- **Main crates (≤ 12 through M2).**
  - core: fconc-core, -wire, -ledger, -materials, -solve, -world, -gym (bin fconc-sealer), -verify.
  - shell: fconc-runtime (sole asupersync owner), -cli (fconc, fconcd), -projection (if H-FSQL-GIT), -tui (M2). Dev: xtask, fconc-labtests.
- **Postures.**
  - Consume: asupersync, frankenlab (dev), fsqlite git `5a171382`, fastmcp (mcp), ftui.
  - Lift: frankensim det/BLAKE3/Philox from the origin; fmine-ledger; Money; fmine-lp narrowly (+ sparse Csr/Coo); fnx `network_simplex_int.rs`.
  - Data: matdb seed-v1 @ `09fa00f3` · Worker: FA, focr, fw, worker-fsim · Oracle: fsci, fnx-algorithms, HiGHS.
  - Pattern: franken-kernel family, fmine gen/calib/authz/refusals/lifts.toml, fs-matdb semantics · Skip: fgdb, frankensearch (until `^0.7`), the rest.
- **Invariants.** INV-SUB-1 closed core · -2 one asupersync id per closure per target · -3 a real `Cx` call site reached by `fconc doctor` · -4 `Cx` never in kernels, wire types or across processes · -5 only the sealer scores; receipts carry the core digest · -6 no fs-\* crate in any FC closure · -7 provenance rows for every lift, corpus and worker.
- **Pin policy (P-1…P-10).** Exact pins; source as well as version; features from the tag, never HEAD; ban `slim-runtime-profile`, `sqlite`, `kafka`, `nightly-outcome-try`; lifts from the origin with `licence_sha256`; pin moves are beads, frozen per confirmation campaign; GATE-FC-FSIM-RECONV before any fs-\* Consume.
- **Types.** `KernelCtl{seed, now, budget, determinism, cancel}`; checked `ConcreteTime(i64 µs)`; `MassLb(i64)`; `Money(i128, 10⁻⁴)`; `SolveOutcome<S>` + `Certificate`; `MaterialReceipt`; `LicenceClass × Use`; `AggPropertyRef`, `AggCustodyReceipt`, `AggOffer`, `AggSupplyEvent`; FC-owned `BinMoistureState`; `ProviderClass`, `Activity`, `RiderManifest`.
- **Rider switch.**
  - `registries/rider_ruling.toml`: `ruling ∈ {unruled (default), permitted, permitted-scoped, restricted-excluded, rider-free-required}`, owner-signed.
  - `admit(ruling, provider, activity, manifests)` is checked against a 120-cell golden table; refusal `FCONC-REF-5xx RiderRuling`, exit 7.
  - Only `rider-free-required` changes the architecture: clean-room lifts (≈ 24–27 k LOC) plus a runtime-free agent path, unless the licensor relicenses. Emits aggregates-shaped `RiderDisposition` rows.
- **Solvers.**
  - `dense_exact` (≤ 64 vars): raw mix and mix design.
  - Kiln campaign (≈ 1,872 vars, 52 + 312 binaries): PDLP + outage enumeration + fix-and-relax.
  - Replenishment and national flow (4.3 × 10⁴ nodes / 1.25 × 10⁶ arcs time-expanded): network simplex.
  - Siting: greedy/Lagrangian. No production MILP; HiGHS is an oracle only.
- **matdb.**
  - Upstream P0 guides: KILN_FUELS, CALCINATION, HYDRATION, STRENGTH_AGE.
  - Upstream P1: CLINKER_PHASES (KAT-4 OUTSIDE-U), SCM_REACTIVITY, CHLORIDE_CARBONATION, THERMAL_MASS, METHOD_PRECISION.
  - Upstream oracle tests: Bond 40 µm, erfc, Buckingham–Reiner.
  - FC-native: mix design, maturity, strength–age, Bogue potential, kiln zone balance, fine grinding, durability. Private `cemdb`: admixtures, vendor data, mill certs, tenant data.
  - Schema asks S1–S6 live in an FC extension file until upstream takes them (§6.8.4–6.8.5). No ask blocks a milestone.
- **Aggregates seam.**
  - Exchange objects cross: properties by (corpus, pack, BLAKE3, key, axis), custody and delivered-moisture receipts, offers, supply events.
  - FC owns bin moisture, response cards and fresh-concrete limits. No shared crate in v1. Asks: UA-AGG-1, -3, -4, -5, -7.
- **Verbs** (B7 owns the surface): `fconc doctor`, `fconc policy rider-status`, `fconc materials query|explain`, `fconc solve rawmix|campaign|flow|site --budget`, `fconc exchange import|verify`.
- **Gates.**
  - M0: INT-AS-001, GATE-CORE-01, GATE-CORE-STABLE-01, GATE-LIFT-01, GATE-RIDER-01, H-FSQL-GIT.
  - M1: GATE-LAB-01, GATE-MATDB-01, GATE-SOLVE-01 (100/100 exact), H-NS-SCALE-A, GATE-UPSTREAM-01.
  - M2: GATE-SOLVE-02 (≥ 40/50 within 2 %), H-NS-SCALE-B. Continuous: GATE-AGG-IFACE-00/01.
- **Kill criteria.** KILL-AS (std daemon) · KILL-FSQL-MAIN (ingest closure) · KILL-UPSTREAM (permanent `cemdb`) · KILL-FC-FSIM-CONSUME (M3) · KILL-DECOMP (ADR) · KILL-CORE (> 10 % of M0).
- **OPEN → fail-closed default.** RIDER-FC → `unruled` · LIC-FC-OWN → suite text · FSQL → ingest · TOOLCHAIN → nightly-2026-08-31 · FSCI → oracle · NAME-FC → do not publish · MATDB-CAP → FC-native · AGG-SCHEMA → plan-field stub · AGG-WD → FC-native · AS-NEXT → stay on 0.7.0 · FSQTY-0831 → never link.
- **Hand-offs.**
  - B2: rung-0 cards and S5 · B3: under `unruled`, power is sized on non-RP and scripted agents only · B4: solver interfaces and `assign`.
  - B5: H-NS-SCALE-B and plant-day tables · B6: StandardConformance labels and spec constants · B7: FA worker, verbs, HumanRoot signature on the ruling.
