# R5: asupersync, the franken suite, and sibling integration seams for FrankenConcrete

**Date.** 2026-11-28.

**Scope.** A read-only survey of asupersync, the franken suite and the sibling projects that FrankenConcrete (`fconc-`, binary `fconc`, refusal codes `FCONC-REF-nnn`) will consume, lift, run as workers, use as oracles, copy as patterns, or skip. This file is the only artifact written. No build, test or `cargo` command ran in any repository.

**Method.**
- Every HEAD was recorded with `git -C <repo> log -1`.
- Manifests, lockfiles, source files, READMEs, plans and gate records were read directly with `rg` and `sed`.
- crates.io was queried on 2026-11-28 at `/api/v1/crates/<name>` and `/<name>/<ver>/dependencies`, using a generic user agent.
- Three read-only reader agents swept the sibling plans, the perception repos, and the FP/MP surface conventions. I re-checked every load-bearing anchor they returned that this report labels FACT. Anything I did not re-check is labelled FACT[U].

**Starting maps, all re-verified:**
- aggregates R5 (`franken_aggregates/planning/research/R5_asupersync_suite_inventory_for_aggregates.md`, written 2026-11-28 14:05). This is the most recent map, at the same asupersync, fsqlite, fsci and fnx HEADs.
- aggregates R1 §2.4, §2.7 and §3.1.
- oil-refining R4 §2.7–§2.8.
- forestry R5 (2026-11-27). Aggregates R5 supersedes it where they differ.

## Labels and anchors

| Label | Meaning |
|---|---|
| **FACT** | I verified it in source, a manifest, a lockfile, git output, a gate record or a crates.io API response. The anchor is given. |
| **FACT[U]** | Cited by an upstream README, plan or reader agent, with an anchor, but not independently re-verified. |
| **DESIGN** | A proposal for FrankenConcrete. |
| **HYPOTHESIS** | A claim with a named test. |
| **TARGET** | A goal value. |
| **OPEN** | Unresolved. |

**Anchor formats:**
- git repositories: `repo/path:line @ <short commit>`;
- non-git trees: `path:line (wt 2026-11-28)`;
- crates.io: `crates.io:<crate>[/<ver>]` (queried 2026-11-28).

**Short forms:**
- MP = `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md @ a19badef`;
- FP = `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md (wt 2026-11-28)`;
- DR = `franken_concrete/deep-research-result-chatgpt.md (wt 2026-11-28)`;
- AGG-Rn = `franken_aggregates/planning/research/Rn_*.md (wt 2026-11-28)`.

**Live-tree caveats (FACT):**
- franken_mining moved from `a2fb2bc0` to `a19badef` during this survey. Only `docs/delivery/GATE-CORE-01.md` and its index changed (`git diff --stat a2fb2bc0 HEAD`). The plan, `franken-stack.lock`, `Cargo.toml` and `deny.toml` are unchanged since `f3134cb2` (`git diff --stat f3134cb2 HEAD -- …` is empty).
- Other trees were also live:
  - the franken_chemistry plan was being edited (mtime 14:22);
  - the frankensim working-tree `Cargo.lock` is dirty;
  - the franken_accounting `README.md` is dirty, but line 16 is identical at HEAD.
- Line numbers in non-git plans may drift within hours.

---

## 0. Commits read

| Repo | HEAD (date) | Repo | HEAD (date) |
|---|---|---|---|
| asupersync | `22b64e628` (11-27), `v0.7.0-231-g22b64e628` | franken_ocr | `8af3e325` (11-08) |
| frankensqlite | `17176dfe4` (11-28) | franken_nlp | `583cb0ac` (11-27) |
| frankensearch | `59e8cb14` (11-28) | franken_whisper | `7505ac34` (11-25) |
| fastmcp_rust (`~/projects/fastmcp_rust`) | `83e91863` (11-22) | franken_drone_geometry_reconstruction (fdgr) | `db45703` (10-26) |
| frankentui | `0cfce8dd` (11-28) | franken_surveillance_system (FSS) | `130144e84` (11-27) |
| frankengraphdb | `2be9e1312` (11-25) | franken_robotics | `a8e899bc` (11-28) |
| frankenfs | `b6a604b63` (11-27) | franken_lean | `99f7b851f` (11-28) |
| frankenscipy | `f16c708bc` (11-28) | frankengit | `4c56187b` (11-28) |
| franken_numpy | `9e586244` (11-27) | franken_markdown | `3f490dbd` (11-27) |
| frankenpandas | `472ee911e` (11-27) | frankenmermaid | `8008746f` (11-27) |
| frankenjax | `fa93fb77` (10-26) | franken_engine | `95a9da85a` (11-27) |
| frankensympy | `37bcbb61` (11-27) | frankensim | `1db0c11699` (11-28) |
| frankentorch | `ca6b730a` (11-27) | franken_mining | `a19badef` (11-28) |
| franken_networkx | `16d42659c` (11-26) | franken_accounting (FA) | `a9b50b3e` (11-28) |
| franken_distributor (fdis) | `9393efe` (11-28) | frankentts | `548ca6b5` (11-21) |

**Not git (wt 2026-11-28):** franken_railroads, franken_pipelines, franken_oil_refining, franken_forestry, franken_aggregates, franken_waste_management, franken_concrete. franken_chemistry has a `.git` directory, but `main` has no commits, so it is anchored as wt (FACT, `git log` output "does not have any commits yet").

---

## 1. Executive summary: the 20 most decision-relevant findings

1. **One pin: asupersync `=0.7.0` from crates.io.**
   - The pin is tag `v0.7.0` = `d6364ac47` (2026-11-21), with default features off, features chosen from the tag's `Cargo.toml`, and toolchain `nightly-2026-08-31` (FACT, `git rev-list -n1 v0.7.0`; `git show v0.7.0:rust-toolchain.toml`).
   - It carries the 0.6.0 fix for the `Cx<cap::None>` → `Cx<cap::All>` escalation (MP:7031, defect (a)).
   - It matches the asupersync resolved by ftui, fsci, fnx, fnp, frankentorch, frankenfs and fsqlite HEAD (§2.1).
   - HEAD is 231 commits past the tag (FACT, `git rev-list --count v0.7.0..HEAD`).
   - DESIGN.
2. **"One asupersync package per closure" forces four closures.**
   - **main** (0.7.0).
   - **MCP island** (0.6.2): fastmcp-rust 0.14.0 pins `=0.6.2` (FACT, `crates.io:fastmcp-rust/0.14.0`).
   - **workers**, run by subprocess with any pin: FA, focr, fw and FSS are all on 0.5.0 (FACT, §2).
   - **oracle**, dev only.
   - This is the same topology as forestry (FP:7107, FP:7141), chemistry and refining (§4).
   - DESIGN.
3. **fsqlite is the closure-breaker, and there is a way out (HYPOTHESIS H-FSQL-GIT).**
   - crates.io fsqlite-core 0.5.1 requires `^0.6.2` as a **non-optional** normal dependency (FACT, `crates.io:fsqlite-core/0.5.1`).
   - fsqlite HEAD declares `asupersync = { version = "0.7.0", default-features = false }` (FACT, `frankensqlite/Cargo.toml:216 @ 17176dfe4`). Its lock resolves *registry* 0.7.0 with no `[patch]` (FACT, `Cargo.lock`).
   - So a git-rev pin of frankensqlite plus crates.io asupersync `=0.7.0` should give a single package id.
   - Test: `cargo tree -d -e normal` per target in a scratch workspace, via rch, at M0.
4. **Do not run the gym's discrete-event simulation (DES) on asupersync's LabRuntime.**
   - DESIGN: run it on FrankenConcrete's own Cx-free event queue with a domain clock `ConcreteTime(i64 µs)`, driven from one asupersync region. Use LabRuntime only for protocol, crash and cancellation tests.
   - The siblings converge on this:
     - railroads refuted "entities as asupersync tasks, with LabRuntime virtual time as the simulation clock" (FACT, `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md:4547 (wt)`);
     - mining built its own std-only `LabRuntime` in `fmine-lab` (FACT, `franken_mining/crates/fmine-lab/src/lib.rs:2 @ a19badef`);
     - forestry kernels "never name a Cx" (FACT, FP:1635–1637);
     - refining uses `SimTimeNs(i64)` (FACT, `franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md:56 (wt)`).
5. **LabRuntime has traps that a pin must respect.**
   - At HEAD, `pub mod lab` is gated behind `full-runtime` (FACT, `asupersync/src/lib.rs:237-238 @ 22b64e628`, commit `7ea11dd6a` of 2026-11-22). At the `v0.7.0` tag it is ungated (FACT, `git show v0.7.0:src/lib.rs:215`).
   - `exact_dpor.rs` landed on 2026-11-23 and is **not in 0.7.0** (FACT, `git cat-file -e v0.7.0:src/lab/exact_dpor.rs` fails).
   - Only 12 of 24 lab oracles are fed (FACT, `asupersync/README.md:358-366`).
   - "Timer, I/O, monitor and link events currently lack the task attribution" that race-guided DPOR needs (FACT, `src/lab/exact_dpor.rs:23-24`).
6. **asupersync time reaches about 584 years, but it is a runtime clock, not a domain clock.**
   - `Time(u64)` counts nanoseconds; `MAX = u64::MAX`, and adds saturate (FACT, `src/types/id.rs:475-488, 532`). The lab advances by `advance_time(nanos: u64)` (FACT, `src/lab/runtime.rs:3392`).
   - Decades fit, but saturation on overflow is the wrong behaviour for ledgered domain time.
   - DESIGN: `ConcreteTime` is a checked i64 µs (±292,277 years), copying forestry ADR-TIME-01 (FACT, FP:816, FP:880).
7. **Cost refutes the "one task per truck" model.**
   - spawn+join costs 4.4–10.7 µs, 12–23× tokio (FACT, `asupersync/README.md:1232`).
   - At the national event rate of §7 (about 3.0 × 10⁶ events per simulated working day, DESIGN arithmetic), the task tier alone adds 13–32 s per simulated day.
   - TARGET for the own DES queue: ≤ 1 µs per event.
8. **frankenscipy LP and MILP are real, but small and dense. They are not enough for kiln campaigns, national network flow or terminal siting.**
   - `linprog` takes dense `&[Vec<f64>]` and has "no presolve" (FACT, `frankenscipy/crates/fsci-opt/src/linprog.rs:208-216, 39 @ f16c708bc`).
   - The largest HiGHS differential case has 50 variables (FACT, `fsci-conformance/tests/diff_opt_linprog_highs.rs:447`).
   - `milp` defaults to 2,048 nodes and branches on the first fractional variable (FACT, `fsci-opt/src/lib.rs:1800, 1955-1960`). `MilpOptions` has no time limit (FACT, `lib.rs:1437-1446`).
   - DESIGN matrix in §2.8:
     - fsci for single-plant mix and blend LPs;
     - lifted `fmine-lp` (PDLP) for large sparse LPs;
     - lifted fnx `network_simplex_int` for transport and min-cost flow;
     - FrankenConcrete's own rolling-horizon MILP heuristics, with HiGHS as an oracle subprocess only.
9. **franken_networkx can compute isochrones and catchments, but it defaults bad weights silently.**
   - Weighted Dijkstra with an `f64` cutoff exists (FACT, `franken_networkx/crates/fnx-algorithms/src/lib.rs:37410-37415 @ 16d42659c`).
   - `multi_source_dijkstra_nearest_source` exists (FACT, `lib.rs:1884`).
   - The kernels replace missing, negative or non-finite weights with 1.0 (FACT, `lib.rs:1928-1933`), and the shared row helper is `graph_edge_weight_or_default_idx_typed` (FACT, `lib.rs:38014`).
   - DESIGN: own the CSR graph and refuse bad weights. Use fnx as an oracle only, and lift `network_simplex_int.rs` from HEAD: 1,138 lines, 15 tests, std-only (FACT).
10. **The perception workers are usable, with explicit gaps.**
    - **focr** is CPU-only OCR with GOT-OCR2 table tasks. Handwriting is "Registered descriptors only" (FACT, `franken_ocr/README.md:21, 704 @ 8af3e325`).
    - **fw** gives live NDJSON (`fw robot listen --source stdin-pcm`), with time to first text of 3.1–5.6 s and **no live diarization** (FACT, `franken_whisper/README.md:1066, 1142, 1149 @ 7505ac34`).
    - **FSS** is "an unqualified reference implementation" (FACT, `franken_surveillance_system/README.md:19 @ 130144e84`).
    - **fdgr** has no volumetrics (FACT, `franken_drone_geometry_reconstruction/README.md:7, 214 @ db45703`).
    - All four are workers or skips. Stockpile and silo volumetrics are FrankenConcrete-owned.
11. **No suite repo speaks any OT protocol.**
    - "modbus", "opc.ua" and "scada" have zero code hits in the robotics, FSS, firmware and other surveyed repos (FACT[U], reader sweep).
    - The OT boundary is therefore purely FrankenConcrete's own contract. Adopt MP's rule: "No write conduit to ISA-95 Levels 0–2 exists or will exist" (FACT, MP:6997).
    - For concrete, batch panels and the kiln DCS are read-only (DESIGN, §5.3).
12. **FA is the book of record, as a worker only.**
    - It pins asupersync `=0.5.0` at `78b64636e` plus a patch (FACT, `franken_accounting/Cargo.toml:64, 141 @ a9b50b3e`). That version carries the escalation defect (MP:7031).
    - Its README says "Verified at 46e48c36102d (2026-11-23): RED" (FACT, `README.md:16`, identical at HEAD).
    - Its seam is `b"fa:external-subledger-detail:v1"` (FACT, `crates/fa-journal/src/external_subledger.rs:41`).
13. **Mining's lesson: lifts worked, consumption did not.**
    - asupersync is linked only through fsqlite, and `fmined` uses std sockets (FACT[U], AGG-R5:66-68 at `f3134cb2`; the files are unchanged at `a19badef`).
    - 14 frankensim files were lifted under provenance (FACT, `franken_mining/registries/lifts.toml`: 14 `[[lift]]` rows).
    - Of the nine fmine crates assessed (§4.5):
      - lift `fmine-time`, `fmine-ledger`, `fmine-flow`, `fmine-recon`, `fmine-verify`, the `fmine-core` primitives (from their frankensim origin), and `fmine-units` Money;
      - copy `fmine-calib`, `fmine-gen` and `fmine-authz` as patterns.
14. **The sibling plans are almost silent on cement.**
    - "cement", "clinker", "fly ash" and "kiln" have **0 matching lines** in the railroads, pipelines, chemistry, distributor and waste-management texts (FACT, `rg -c -i -w`, §4).
    - Refining has 6 petcoke lines (FACT). Forestry's 51 "kiln" lines are lumber dry kilns (FACT[U], reader; e.g. FP:3459).
    - So every concrete seam is an *ask*. At M0 FrankenConcrete must stub each sibling as an exogenous stochastic service (DESIGN).
15. **Aggregates is the richest seam, with two conflicts to resolve.**
    - AGG-R1/R2/R4 already define `PriceBasis`, `MoistureBasis` and `ScaleTicket` (FACT, AGG-R1:466-468; AGG-R2:957).
    - Conflict 1, the prefix: `fquarry` (AGG-R5:160; AGG-R2:1013) vs `fagg-*` (AGG-R1:428-447).
    - Conflict 2: AGG-R8:512 says "ready-mix (90-minute window)", but ASTM C94/C94M-26d removed the universal 90-minute limit (FACT[U], DR:101).
16. **The perishability clock is the concrete-specific core invariant.**
    - DESIGN: a load's age is `now − batch_time`. It is monotone, and no action can reset it except re-batching into a new load.
    - Limits come from the order's contract (age, drum revolutions, temperature), never from a hard-coded 90 minutes.
    - In Sim, an agent's think time is charged to virtual time (§5.3).
17. **Adopt the forestry surface conventions wholesale, and the mining refusal registry.**
    - From forestry:
      - the FMT-ENV-1 envelope with exits 0 and 2–9, never 1 (FP:10615-10630);
      - FMT-VERBS-1 (FP:6792);
      - a zero-sized `NoClaimFlags` (FP:1484);
      - the MCP sidecar in its own closure (FP:6777-6779);
      - the sealer as its own OS user (FP:5759-5761);
      - asymmetric human roots with macaroon attenuation (FP:6343-6346);
      - the L0–L4 ladder (FP:6405-6411).
    - From mining: the refusal registry at `schema_version = 2`, with `gen-refusals` (FACT, `franken_mining/registries/refusals.toml:3, 20 @ a19badef`).
18. **The national twin needs two fidelity tiers (DESIGN arithmetic, §7).**
    - 382.54 M yd³ per year (FACT[U], AGG-R6a:941) ÷ 8.5 yd³ per load (FACT[U], DR:111) ≈ 45 M loads per year, ≈ 150–180 k loads per working day.
    - A full per-load ledger is ≈ 169 GB per replicate-year, so per-load fidelity runs at metro scale and plant-day flows nationally.
19. **fsqlite limits decide the store split.**
    - At 10⁷ rows, `rebuild_indexes` takes 88.2 s and leaves 17,868 MiB resident (FACT, `franken_mining/docs/delivery/INT-FSQL-001.md:52`).
    - The text index is withheld past 10⁵ rows (`:20`). A 100-hit `MATCH` takes 0.67 s at 10⁶ rows (`:78`).
    - The record is "self-verified only, no CI run" (`:3`).
    - DESIGN:
      - the content-addressed (CAS) ledger is the authority;
      - fsqlite projections are sharded by company-year;
      - there is no FTS over tickets;
      - document text search (mill certs, submittals) is capped per shard, or goes to a frankensearch worker.
20. **The licence rider bears directly on an AI-agent gym.**
    - The asupersync LICENSE grants "no rights … to any Restricted Party" (OpenAI, Anthropic), and "use" includes "benchmarking" and incorporation into an "evaluation harness" (FACT, `asupersync/LICENSE:18, 24, 36-38 @ 22b64e628`).
    - Mining parks the question as "pending RISK-17 owner/counsel decision" (FACT, `franken_mining/deny.toml:28`).
    - OPEN: this needs an owner and counsel decision before the gym evaluates Claude or GPT agents.

---

## 2. Suite inventory at HEAD

**Maturity columns:**
- `tests` is a crude `#[test]` count over `*.rs` (FACT, `rg -c`);
- `wf` is the number of `.github/workflows` files;
- `since` is commits since 2026-11-01;
- `beads` is the count of `"status":"open"` lines in `.beads/issues.jsonl`.

### 2.1 Core runtime and storage

| Repo | Version | asupersync declared → resolved | Maturity | Posture | Concrete use |
|---|---|---|---|---|---|
| **asupersync** | 0.7.0 (`Cargo.toml:24`); crates.io max 0.7.0 (2026-11-21) | self; toolchain nightly-2026-08-31 | tests ≈57,084; wf 13; since 571; beads 722 open / 206 in progress; README "Experimental, pre-1.0 … no known independent production user" (`README.md:549`) | **Consume** `=0.7.0` (main) | Daemon, region tree, cancellation, budgets, supervision, channels, LabRuntime protocol tests. Never the simulation clock. |
| **frankensqlite** (fsqlite) | fsqlite 0.5.1 (`crates/fsqlite/Cargo.toml:3`); crates.io 0.5.1 | `0.7.0` defaults off (`Cargo.toml:216`) → registry 0.7.0 at HEAD. **crates.io 0.5.1 → `^0.6.2`** | tests ≈28,690; wf 14; since 1,414; beads 457; mining INT-FSQL-001 PASS, self-verified (`INT-FSQL-001.md:3`) | **Consume** via git rev if H-FSQL-GIT holds; otherwise an ingest closure on 0.6.2 | Rebuildable projections (tickets, orders, silo inventories, R-tree for plant and job sites). Never the authority. |
| **frankensearch** | facade 0.8.0 (`frankensearch/Cargo.toml:3`) | `0.6.2` (`Cargo.toml:72`) → 0.6.2; crates.io 0.8.0 `^0.6.2` | tests ≈14,760; wf 10; since 976 | **Worker** (or skip) until it is on `^0.7` | Full-text search over mill certs, submittals and permits past the fsqlite FTS ceiling |
| **fastmcp_rust** (`~/projects/fastmcp_rust`; a `fastmcp_rust-relwave` copy also exists) | 0.14.0 (`Cargo.toml:18`) | `=0.6.2` (`Cargo.toml:44`), comment "a Cx from one asupersync version is not a Cx of another" (`:43`) | tests ≈14,842; wf 5; since 468; beads 736; `PROTOCOL_VERSION = "2024-11-05"` (`crates/fastmcp-protocol/src/types.rs:20`); toolchain nightly-2026-08-25 | **Consume, in the MCP island only** | `fconc-mcp` sidecar |
| **frankentui** (ftui) | 0.11.1 (`Cargo.toml:28`); crates.io 0.11.1 | optional `0.7.0` (`crates/ftui-runtime/Cargo.toml:82`); crates.io `ftui-runtime/0.11.1` `^0.7.0`, optional | tests ≈28,948; wf 4; since 51; beads 39 | **Consume** `=0.11.1` (main) | Read-only ops console (`fconc-tui`) |
| **frankengraphdb** (fgdb) | fgdb 0.0.1 | git `3d0151aec` `=0.6.0` (`crates/fgdb-calibrate/Cargo.toml:12` and others) → 0.6.0 | tests ≈14,789 (FACT[U]); wf 2; since 576; README "note on tense" (FACT[U], `README.md:25`); 61 dirty files | **Skip** for v1; pattern for lineage | The ticket → batch → pour → cylinder lineage graph goes in fsqlite first |
| **frankenfs** | ffs-cli 0.1.0 | `0.7.0` with `simd-intrinsics` (`Cargo.toml:132`) → 0.7.0 | tests ≈13,084 (FACT[U]); wf 17; since 662; "All profiles remain experimental" (FACT[U], `README.md:31`) | **Skip** | None (filesystem) |

### 2.2 Numerics

| Repo | Version | asupersync | Maturity | Posture | Concrete use |
|---|---|---|---|---|---|
| **frankenscipy** (fsci) | workspace 0.5.2 (`Cargo.toml:28`); crates.io fsci-opt 0.5.1 (2026-11-23) | `0.7.0` defaults off (`Cargo.toml:55`) → 0.7.0. Published fsci-opt, stats, sparse, spatial and interpolate carry none (FACT[U], AGG-R5 §2.2) | tests ≈11,872; wf 5; since 193; beads 40 | **Consume** `=0.5.1` per crate (main) | Small LPs, statistics (strength distributions, censored MLE), interpolation, KD-tree (projected coordinates only). **LP/MILP status: §2.8** |
| **franken_numpy** (fnp) | 0.6.0 (`Cargo.toml:28`) | `=0.7.0` defaults off (`Cargo.toml:50`) | tests ≈9,943; wf 12; since 127 | **Oracle**; `.npy` I/O optional | Cross-checks |
| **frankenpandas** (fp) | 0.7.1 (`Cargo.toml:30`) | optional `0.7.0` (`crates/fp-runtime/Cargo.toml:20`) | tests ≈9,864; wf 7; since 69; fp-frame depends on chrono (FACT[U], AGG-R5:531) | **Oracle / tooling** | Never money, never time |
| **frankenjax** | 0.1.0 | `0.5.0` (`crates/fj-runtime/Cargo.toml:14`) → 0.5.0 | tests ≈9,444; wf 1; **since 0** | **Skip** | — |
| **frankensympy** | 0.1.0 | path `../asupersync` (`Cargo.toml:99`); lock 0.6.0 (stale); toolchain nightly-2026-08-20 | tests ≈5,629; wf 2; since 639 | **Oracle** (build time) | Symbolic checks of the Bogue algebra and hydration rate laws |
| **frankentorch** | 0.1.0 | `0.7.0` defaults off (`Cargo.toml:53`) | tests ≈6,795; wf 3; since 68; "workspace scaffolded" (FACT[U], AGG-R5:534) | **Skip** | — |

### 2.3 Graphs

| Repo | Version | asupersync | Maturity | Posture | Concrete use |
|---|---|---|---|---|---|
| **franken_networkx** (fnx) | 0.4.1 (`Cargo.toml`); crates.io fnx-algorithms 0.4.1 (2026-11-21) | optional `>=0.3.4, <0.8` (`crates/fnx-runtime/Cargo.toml:19`) → 0.7.0; fnx-algorithms has no asupersync (FACT[U], AGG-R5:313) | tests ≈2,377; wf 4; since 315; beads 8 | **Lift** `network_simplex_int.rs` from HEAD; **Oracle** for everything else | Road, rail and waterway graphs: delivered-cost catchments, isochrones (`single_source_dijkstra_indexed_full(..., cutoff: Option<f64>)`, `lib.rs:37410-37415`), terminal-to-plant min-cost flow |

**Graph decisions (DESIGN):**
- `fconc-net` owns typed CSR graphs with integer-scaled weights (`Minutes(u32)`, `CostPerTonMicros(i64)`).
- Missing, negative or non-finite weights produce a refusal, never the 1.0 that fnx substitutes (FACT, `lib.rs:1928-1933`).
- Isochrones for ready-mix (truck minutes from plant) come from own bounded Dijkstra, with fnx's cutoff Dijkstra as the oracle.
- Mode legs are separate arcs: road (truck), rail (covered hopper), barge and ocean (import terminal). Transload arcs carry a fixed charge and a dwell time.

### 2.4 Documents and perception

| Repo | Version | asupersync | Maturity | Posture | Concrete use and gaps |
|---|---|---|---|---|---|
| **franken_ocr** (`focr`) | 0.10.0; crates.io 0.10.0 (2026-11-09) | `0.5.0` plus patch path (`Cargo.toml:57, 225`) → 0.5.0; toolchain nightly-2026-08-25 | tests ≈1,555 (FACT[U]); **wf 0**; since 57; last commit 11-08 | **Worker** `focr --json` at ingest | Delivery tickets, mill certs, submittals, permits. CPU-only (`README.md:21`). GOT-OCR2 tables (`README.md:63`). **No handwriting** ("Registered descriptors only", `README.md:704`). No key-value form extraction (FACT[U], reader). A human review queue is mandatory. |
| **franken_nlp** (`fnlp`) | 0.1.0 | optional git rev `362dc5b` (`Cargo.toml:43`) → 0.3.10 | tests ≈8,432 (FACT[U]); "**BLOCKED** until an exact DSR `PASS\|FAIL` receipt" (`README.md:27`) | **Oracle**, at most | Schema extraction from OCR text is a target contract, not today's surface (FACT[U], `README.md:78-79`) |
| **franken_whisper** (`fw`) | 0.12.1 | `=0.5.0` (`Cargo.toml:98`) → 0.5.0 | tests ≈5,020 (FACT[U]); wf 1; since 10; "development-uncertified" (FACT[U], `README.md:88`) | **Worker** `fw robot listen` | Dispatch radio and calls. Live NDJSON (`README.md:1063-1066`). TTFT medians 3.1–5.6 s, commit lag p50 ≈0.79–1.21 s (`README.md:1142-1143`). **No live diarization** (`README.md:1149`); batch diarization handles ≤4 speakers (FACT[U], `README.md:88`). Narrowband radio audio is untested (OPEN). |
| **fdgr** | 0.0.1 | none | tests ≈123 (FACT[U]); since 0; boundary statement at `README.md:7`; "mesh" and dense depth not claimed (`README.md:214`) | **Skip**; pattern for scale-state vocabulary (FACT[U], AGG-R5:546) | Stockpile and silo volumetrics are **not available**. FrankenConcrete owns TIN/DEM differencing and silo level→volume tables. |
| **franken_surveillance_system** (FSS) | 0.0.1 (`Cargo.toml:20`) | `=0.5.0` (`crates/fss-cli/Cargo.toml:184`) → 0.5.0 | tests ≈16,918 (FACT[U]); wf 22; since 1,548; "unqualified reference implementation" (`README.md:19`); detection quality not measured (`README.md:26`) | **Worker** (events and MCP), advisory only | Plant cameras over RTSP (`README.md:20`), YOLOX-Nano COCO-80 (`README.md:23`). There are no mixer-truck, chute or dust classes (OPEN). Events are advisory evidence, never ticket truth. |

### 2.5 Other

| Repo | Version | asupersync | Maturity | Posture | Concrete use |
|---|---|---|---|---|---|
| **franken_robotics** (`frob`) | 0.0.1 | patch path only (`Cargo.toml:30`) → 0.7.0 | tests ≈1,556 (FACT[U]); wf 0; "Nothing simulates a robot yet" (`README.md:69`) | **Pattern** (gym and verifier discipline) | None in code. No OT code (FACT[U], reader). |
| **franken_lean** (`fln`) | fln-cli 0.0.0 | path `../../../asupersync`, `slim-runtime-profile` (`crates/fln-cli/Cargo.toml:12`); lock 0.6.2 (stale vs path 0.7.0) | tests ≈16,317 (FACT[U]); wf 148; since 825 | **Oracle**, optional | Proofs of mix-batching or conservation invariants only if those invariants are written in Lean |
| **frankengit** (`fg`, `fg-mcp`) | fgit-cli 0.0.1 | `0.5.0` (`Cargo.toml:29`) | tests ≈13,221 (FACT[U]); "not yet a general-purpose Git server" (FACT[U], `README.md:5`) | **Skip** | — |
| **franken_markdown** (`fmd`) | 0.9.0 (`Cargo.toml:28`); crates.io 0.9.0 | optional `0.6.2` (`Cargo.toml:145`), only under `batch` | tests ≈2,492 (FACT[U]); since 440; financial tables and PDF (FACT[U], `README.md:103-104`) | **Consume** with default features (no asupersync), or **Worker** `fmd` | Pour reports, cert summaries, episode scorecards |
| **frankenmermaid** | 0.7.0 (`Cargo.toml:17`) | none | tests ≈5,696 (FACT[U]); wf 0; since 225 | **Worker** `frankenmermaid`, or through fmd | Gantt and timeline diagrams for kiln campaigns and dispatch boards |
| **franken_engine** (`frankenctl`) | 0.1.0 | no direct dependency; lock 0.5.0, transitive | tests ≈149,833 (FACT[U]); "advisory-only" automation (FACT[U], `README.md:40`) | **Skip** | It is a JS/TS extension runtime |
| **frankentts** | — | 0.7.0 (FACT[U], reader) | — | **Worker / Oracle**, later | Synthetic dispatch-radio audio for gym episodes (DESIGN) |
| **franken_alignment** | — | — | — | **Pattern** | Evidence-carrying control of untrusted agents (FACT[U], reader) |
| frankenredis, franken_node, franken_snowflake, franken_threed, franken_textiles, franken_trends, franken_firmware, FrankenCA, franken_doppler_finder, franken_agent_detection | — | — | — | **Skip** | No domain fit (FACT[U], reader); franken_threed could later serve as a 3-D plant viewer pattern |
| beads_rust, beads_viewer, ntm, mcp_agent_mail_rust | — | — | — | **Dev tooling**; never in any `Cargo.toml` | Coordination |

### 2.6 What published crates require

This is the binding constraint for a crates.io graph.

| Published crate | asupersync requirement (FACT, `crates.io:<c>/<v>/dependencies`) | Consequence for the main closure (0.7.0) |
|---|---|---|
| fsqlite-core 0.5.1 | `^0.6.2`, normal, **non-optional** | Cannot link. Use H-FSQL-GIT or a separate closure. |
| fastmcp-rust 0.14.0 | `=0.6.2`, non-optional | MCP island |
| frankensearch 0.8.0 | `^0.6.2`, non-optional | Worker or skip |
| ftui-runtime 0.11.1 | `^0.7.0`, **optional** | OK |
| frankenlab 0.7.0 | `^0.7.0`, non-optional | OK, dev-dependency only |
| franken-kernel / -evidence / -decision 0.7.0 | none (FACT[U], AGG-R5:126-129) | OK for a decision-audit crate |
| fsci-* 0.5.1, fnx-algorithms 0.4.1 | none (FACT[U], AGG-R5:313-314) | OK |

### 2.7 One package per closure: topology and pin (DESIGN)

The rule comes from mining: "**one package id** each for `asupersync`, … per posture closure" (FACT, MP:6580), checked by `xtask check-int-as-001a` (FACT, `franken_mining/crates/xtask/src/int_as.rs:1-12`). Forestry adds a P-2 check `check-runtime-ids` (FACT, FP:7141) and the refusal FFOREST-REF-515 SecondRuntimeId, exit 8 (FACT, FP:7252).

| Closure | Workspace | asupersync id | Contents | Notes |
|---|---|---|---|---|
| **main** | `franken_concrete/` | crates.io `=0.7.0` (tag `d6364ac47`) | `fconc-core` (lifted rand, det and hash), kernels (Cx-free), `fconc-des`, `fconc-ledger`, `fconc-runtime`, `fconcd`, `fconc-cli`, `fconc-tui` (ftui `=0.11.1`), `fconc-verify` (std only), fsci `=0.5.1`, franken-kernel/-evidence/-decision `=0.7.0`, fsqlite git rev (H-FSQL-GIT) | `xtask check-runtime-ids` runs per target, never `--target all`, because the tokio edge exists only under an emscripten cfg (FACT, `franken_mining/crates/xtask/src/int_as.rs:228-237` per AGG-R5:259; the same text is in `INT-AS-001.md:24-27`) |
| **ingest** (fallback only) | `ingest/` | 0.6.2, *only if* H-FSQL-GIT fails | fsqlite 0.5.1 projection builder, public-data parsers | It collapses into main when fsqlite publishes on `^0.7` |
| **mcp** | `mcp/` | `=0.6.2` (fastmcp 0.14.0) | `fconc-mcp`, linking only `fconc-wire` (std + serde) | The chemistry, refining and forestry precedent (§4) |
| **workers** | none (binaries) | any | `fa`/`fad` (0.5.0), `focr`, `fw`, `fss-*` (0.5.0), `fmd`, `frankenmermaid`, a frankensim worker (path asupersync), a frankensearch `fsfs` worker | Pinned by git rev plus binary digest plus exit-table digest (the FP:7114 pattern) |
| **oracle** | `oracle/`, dev only | any | fnx `=0.4.1`, NetworkX, SciPy, HiGHS, fnp, fp, fsym | Never in a production closure (MP:6182 Oracle row) |

**The pin as code (DESIGN):**

```toml
asupersync = { version = "=0.7.0", default-features = false,
               features = ["runtime-core", "native-runtime", "proc-macros"] } # read from tag v0.7.0 Cargo.toml:143-199
```

- Do **not** select features from HEAD. At HEAD, `service-protocols = ["full-runtime"]` (FACT, `asupersync/Cargo.toml:227`); at the tag, `service-protocols = []` (FACT, `git show v0.7.0:Cargo.toml:178`).
- `slim-runtime-profile = ["runtime-core", "native-runtime"]` holds at both the tag (`:199`) and HEAD (`:248`) (FACT).
- **The next-release trap:** the next asupersync release will probably require `full-runtime` for `lab`, because HEAD gates `pub mod lab` behind it (FACT, `src/lib.rs:237-238`). `full-runtime` pulls full-crypto, full-serialization, full-platform, full-governance and full-concurrency (FACT, `Cargo.toml:175-226`).
  - HYPOTHESIS H-AS-LABGATE: the 0.8.0 release keeps that gate. Test: read the tag's `src/lib.rs` at publication.
  - DESIGN: LabRuntime tests live in a dev-dependency-only crate (`fconc-labtests`), so `full-runtime` never reaches the production feature set.

### 2.8 LP and MILP decision matrix for concrete problems (critical)

| Problem | Typical size (DESIGN estimate) | fsci fit (FACT anchors §1 item 8) | Decision (DESIGN) |
|---|---|---|---|
| Single-plant raw-mix or blend LP (kiln feed oxides; concrete mix proportioning by absolute volume) | 10–60 variables, dense | **Fits.** The validated range reaches 50 variables (FACT) | Consume fsci `linprog`. H-LP-SCALE: within 1e-7 of HiGHS up to 500 variables (test: a 10-case differential in the oracle closure; extends AGG-R5:777) |
| Ready-mix daily dispatch (truck↔load assignment) | 10²–10³ loads per plant-day | `linear_sum_assignment`, dense (FACT[U], AGG-R5:456); sparse matching `min_weight_full_bipartite_matching` (FACT[U]) | Assignment from fsci; dispatch is a rolling heuristic with re-optimisation every epoch. No MILP in the real-time path. |
| Kiln campaign scheduling (products × weeks × kilns, changeovers, outages, silo limits) | 10²–10⁴ binaries | **Does not fit.** 2,048-node default, first-fractional branching, no cuts, no time limit (FACT) | Own rolling-horizon MILP heuristic (fix-and-relax) over LP relaxations. HiGHS as an oracle subprocess for gap certificates. OPEN: whether a suite-level MILP is commissioned (UA-FSCI-1). |
| National network flow (plant/import → terminal → ready-mix market) | 10⁴ nodes, 10⁵ arcs (DESIGN) | Dense LP is infeasible at this size; fsci csgraph `maximum_flow` uses int32 capacities (FACT[U], AGG-R5:457) | **Lift** fnx `network_simplex_int` (exact i64; Optimal/Infeasible/Unbounded/InvalidInput/Overflow; FACT, `network_simplex_int.rs:45-61, 799`). H-NS-SCALE: ≤ 1 s at 10⁴ nodes / 10⁵ arcs (test: bench in `fconc-net`). |
| Annual S&OP or capacity LP (multi-plant, multi-period, sparse) | 10⁵–10⁶ nonzeros | Does not fit | **Lift** `fmine-lp`: PDLP on sparse CSR with a certified dual bound (FACT, `franken_mining/crates/fmine-lp/Cargo.toml` description @ a19badef; 5,233 LOC, 37 tests). Gap vs HiGHS oracle (INT-LP-001). |
| Terminal siting (facility location MILP) | 10²–10³ binaries | Does not fit | Lagrangian relaxation over the lifted min-cost flow, plus own branch-and-bound. HiGHS oracle. |
| Spatial price equilibrium | — | No QP (FACT[U], AGG-R5:454) | Iterated min-cost flow plus inverse demand (AGG-R5 N-5 pattern) |

---

## 3. asupersync capabilities FrankenConcrete needs

### 3.1 API anchors at HEAD `22b64e628`

All FACT. Present in the v0.7.0 tag unless noted.

| Capability | Anchor | Concrete use (DESIGN) |
|---|---|---|
| `pub struct Cx<Caps = cap::All>` | `src/cx/cx.rs:470` | Runtime authority, confined to `fconc-runtime` and `fconcd` |
| `CapSet<SPAWN,TIME,RANDOM,IO,REMOTE>`; `cap::All`, `cap::None` | `src/cx/cap.rs:85, 99, 102` | Region capability rows (§3.5) |
| Sealed `HasSpawn`/`HasTime`/`HasRandom`/`HasIo`/`HasRemote` | `src/cx/cap.rs:217, 224, 231, 238, 245` | Compile-time narrowing |
| `Cx::restrict::<NewCaps>()` | `src/cx/cx.rs:1621` | Narrow for agent sessions |
| `Cx::checkpoint()` | `src/cx/cx.rs:3023` | Cooperative cancel point between DES event batches |
| `Cx::now()` / `Cx::random_u64()` | `src/cx/cx.rs:3369, 3938` | **Never** for sim time or sim randomness |
| `Cx::scope()` / `Cx::open_child_region(...)` | `src/cx/cx.rs:4959, 5027` | Regions and structured concurrency. `open_child_region` is banned outside `fconc-runtime` (mining `check-caps` precedent, `INT-AS-001.md:15-16`). |
| `Cx::scope_with_budget(Budget)` | `src/cx/cx.rs:5087` | Per-agent and per-solver budgets |
| `Cx::spawn` | `src/cx/cx.rs:5507` | Replicate fan-out only, never per entity |
| `Budget { deadline: Option<Time>, poll_quota: u32, cost_quota: Option<u64>, priority: u8 }`; `meet` | `src/types/budget.rs:177-185, 592` | `cost_quota` = simulated µs charged plus solver iterations (host-independent fairness) |
| `Outcome<T,E>` | `src/types/outcome.rs:221` | Ok / Err / Cancelled / Panicked into typed refusals |
| `CancelKind`, `CancelReason` | `src/types/cancel.rs:273, 533` | Cancel provenance in the journal |
| `JoinSet` | `src/combinator/join_set.rs:108` | Replicate sweeps |
| Supervision: `SupervisionStrategy`; `RestartPolicy::{OneForOne, OneForAll, RestForOne}` | `src/supervision.rs:193, 382, 388, 394, 400` | `rest_for_one` under the company region |
| Obligations: `ObligationToken`, plus the `leak_check`, `saga` and `eprocess` modules | `src/obligation/ledger.rs:205`; `src/obligation/` | OB-LOAD (a batched load must be delivered, returned or wasted), OB-POST (FA), OB-SEAL |
| mpsc `channel(capacity)`; two-phase `Sender::reserve(&cx)` | `src/channel/mpsc.rs:618, 691` | Bounded agent action queues, where a permit is an obligation |
| oneshot / broadcast / watch | `src/channel/oneshot.rs:413`, `broadcast.rs:263`, `watch.rs:412` | Request/response, telemetry fan-out, latest-state feeds |
| `Time(u64)`: "In the lab runtime, this is virtual time"; `MAX = u64::MAX`; saturating adds | `src/types/id.rs:475-488, 532` | Runtime time only |
| `LabConfig { seed, entropy_seed, worker_count, panic_on_obligation_leak, max_steps, chaos, auto_advance_time, … }` | `src/lab/config.rs:123-167` | Protocol tests |
| `LabRuntime`; `advance_time(nanos: u64)`, `advance_time_to`, `run_until_quiescent` | `src/lab/runtime.rs:2416, 3392, 3413, 3695` | Protocol tests |
| `VirtualTimerWheel` ("explicit tie-breaking", README) | `src/lab/virtual_time_wheel.rs:116`; `README.md:529` | Present in the tag |
| `ExactScheduleExplorer` (`exact_explorer.rs`, added 2026-10-22) | `src/lab/exact_explorer.rs` | Present in the tag |
| Race-guided exact-prefix DPOR (`exact_dpor.rs`, added 2026-11-23) | `src/lab/exact_dpor.rs:1-6, 95` | **Not in 0.7.0.** Usable only after the next release. |
| `assert_deterministic_for_seeds` | `src/lab/oracle/determinism.rs:779` (FACT[U], AGG-R5:244) | GATE-LAB-01 (§3.4) |
| frankenlab 0.7.0: "record, replay, and minimize concurrency bugs" | `asupersync/frankenlab/Cargo.toml` description | Dev-dependency |
| franken-decision `DecisionContract` | `asupersync/franken_decision/src/lib.rs:679` | Optional agent-decision audit (OPEN) |

### 3.2 Defects and limits noted by siblings

| # | Defect or limit | Status at the 0.7.0 pin | Anchor | FrankenConcrete mitigation (DESIGN) |
|---|---|---|---|---|
| D1 | (a) `Cx<cap::None>` → `open_child_region` → `Cx<cap::All>` | Fixed in 0.6.0 | MP:7031; FACT[U] `CHANGELOG.md:776-783` | Keep the `check-caps` ban plus a runtime-mask lab test anyway |
| D2 | (b) `MacaroonKeyRing::verify` accepts an all-zero signature when no retired key is set | Fixed in 0.6.0 (FACT[U], oil R4 §0 item 1) | MP:7032 | Do not use the asupersync macaroon ring for human authority. Use asymmetric HumanRoots (FP:6343). |
| D3 | (c) Legacy third-party caveats can be stripped | **Unchanged**; a protected API was added | MP:7024-7026, 7033 | First-party caveats only |
| D4 | (d) Plaintext ATP-over-TCP not refused off loopback | Fixed in 0.6.0 (FACT[U], oil R4) | MP:7034 | No ATP in v1 |
| D5 | (e) Durable ATP journaling | Shipped in 0.6.0 (FACT[U]) | MP:7035 | n/a |
| D6 | 12 of 24 lab oracles are fed; the others "list them as passed" | Current | `README.md:358-366` | Evidence uses only the fed oracles (`LAB_RUNTIME_FED_ORACLE_NAMES`) |
| D7 | Schedule exploration is "not certified DPOR"; "no exact-prefix backtracking or completeness claim" | README current; `exact_dpor.rs` after the tag | `README.md:494, 3045`; `src/lab/exact_dpor.rs:13-14` ("An empty guidance queue is neither exhaustive schedule coverage nor an optimal-DPOR certificate") | Never claim exhaustive coverage |
| D8 | Timer, I/O, monitor and link events lack task attribution for DPOR | HEAD | `src/lab/exact_dpor.rs:23-24` | Timer races in protocol code are explored only by seed sweeps |
| D9 | "Most public I/O entry points (`TcpStream::connect`, `File::open`) take no `Cx` and check no capability today" | **Disputed.** Oil R4 says 0.6.0 enforces `ASUP-E009` (FACT[U]); the test strings exist (FACT, `src/net/atp/transport_common/source_io_inline_tests.rs:87`) | `README.md:55` | OPEN O-AS-IO. Treat I/O as ambient and confine it with crate-level bans. |
| D10 | Cooperative cancellation only | Current | `README.md:3056` | Kernels poll a cancel probe every N events (TARGET: N ≤ 10⁴) |
| D11 | spawn+join 4.4–10.7 µs (12–23× tokio); mpsc round trip 4.5–7.0× | Current | `README.md:1232-1236` | No task-per-entity (§3.3) |
| D12 | `lab` moved behind `full-runtime` after the tag | HEAD | `src/lib.rs:237-238`; commit `7ea11dd6a` | Dev-only lab crate (§2.7) |
| D13 | Feature semantics changed after the tag (`service-protocols`, `sqlite`) | HEAD | `Cargo.toml:227, 385` vs tag `:178, 336` (FACT; tag lines FACT[U], AGG-R5:189) | Features from the tag; deny `rusqlite` |
| D14 | Lean checks six abstract-model invariants; "no production-Rust refinement proof" | Current | `README.md:3048` | No formal-assurance claims inherited |
| D15 | Maturity "Experimental, pre-1.0"; 722 open beads | Current | `README.md:549`; `.beads/issues.jsonl` | The fallback A-F below |

**Fallback A-F (DESIGN, copied from AGG-R5:750):** if INT-AS-001 fails at M0, `fconcd` runs on std threads and sockets as `fmined` does, keeping the region and obligation vocabulary as types, and the debt is recorded as a bead.

### 3.3 Decision: should the DES run on LabRuntime or on its own event queue under a Cx?

**Decision (DESIGN): own event queue under a Cx.** The kernel is a pure, integer, Cx-free DES. One asupersync region drives it, calling `checkpoint()` between event batches. LabRuntime tests the daemon, ledger, agent sessions and worker bridges. It is never the simulation clock.

| Criterion | LabRuntime as the sim clock | Own DES queue under a Cx | Evidence |
|---|---|---|---|
| Time span: seconds (batching, truck events) to decades (kiln lines, quarry reserves) | u64 ns, ≈584 years max, saturating | i64 µs, ±292,277 years, **checked** (overflow is an error) | FACT, `src/types/id.rs:488, 532`; FP:880, FP:923 |
| Determinism class | Schedule determinism per seed; adaptive production choices are not reproduced in the lab (FACT[U], AGG-R5:277) | World-addressed: (seed, event key) → bit-identical; Philox streams keyed by logical identity | FP:1635 `KernelCtl{seed, now, budget, determinism, cancel}` |
| Cost per event | ≥ spawn+join 4.4–10.7 µs on the task tier | TARGET ≤ 1 µs (binary heap plus arena) | FACT, `README.md:1232`; railroads E102: "44-107 s/sim-day at 10⁷ events" (FACT, railroads plan :4547) |
| Causal order and replay | Scheduler interleavings must be canonicalised | Strictly forward frontier, total order by `(time, priority, seq)` | Railroads "committed frontier with a strictly forward insertion rule" (FACT, railroads plan :264-266) |
| Feature exposure | Needs `full-runtime` after 0.7.0 (D12) | No runtime dependency in the kernels | FACT, `src/lib.rs:237-238` |
| Precedent | Refuted by railroads (H-004) | Mining `fmine-lab` own `VirtualClock`/`LabRuntime` (2,615 LOC, 7 tests); refining `SimTimeNs(i64)`; forestry `ForestTime(i64 µs)` | FACT, `fmine-lab/src/runtime.rs:17, 145`; refining plan :56; FP:880 |
| What LabRuntime is good for | Virtual-time protocol tests: agent disconnect, cancel mid-solve, crash at each reserve/commit/publish boundary, FA timeout | — | FP:1703 GATE-LEDGER-01 pattern |

**Kernel contract (DESIGN):**
- `fn step(world: &mut World, ctl: &KernelCtl) -> StepOutcome`.
- `KernelCtl { seed: PhiloxKey, now: ConcreteTime, budget: WorkBudget, determinism: DeterminismClass, cancel: &dyn CancelProbe }` copies FP:1635.
- No kernel crate depends on asupersync (INV-CX-1 analogue).
- Simulation randomness comes only from lifted Philox keyed by `(scenario, replicate, company, site, entity, event_kind, seq)`.

**Multi-rate clocks (DESIGN):** one `ConcreteTime` axis carries several event classes, each with its own natural cadence.

| Class | Cadence |
|---|---|
| Batch weigh and dose | seconds |
| Truck legs, site queue, pour | minutes |
| Kiln process, coarse model | 1 min nationally; seconds for single-plant episodes |
| Silo and dome inventories | event-driven |
| Strength tests | 7/28/56-day delayed truth |
| Capital and kiln lines | years to decades |

- Long horizons use *macro-steps*: weekly or monthly plant-flow aggregates whose state is reconciled with conservation checks.
- HYPOTHESIS H-MACRO: a monthly macro-step reproduces annual plant shipments within 0.5% of the event-level run on 10 seeded metros. Test: a differential in `fconc-des` CI.

### 3.4 Gates (DESIGN)

| Gate | Test | TARGET |
|---|---|---|
| INT-AS-001 | One asupersync id per closure and per target; a real call site in `fconc-runtime` (AGG-R5 P-2 call-site rule, AGG-R5:682-689) | M0 |
| GATE-LAB-01 | `assert_deterministic_for_seeds` over seeds 0..999, covering an agent session cancelled mid-epoch, a ledger-commit obligation, an FA worker timeout and a focr worker crash | 0 leaks, 0 divergent traces (fed oracles only) |
| GATE-DES-01 | 10⁷ synthetic events, bit-identical digests on x86_64-linux and aarch64-darwin, in dev and release | ≤ 10 s single core (H-DES-RATE) |

### 3.5 Region tree (DESIGN)

Capability rows are `CapSet<SPAWN, TIME, RANDOM, IO, REMOTE>` (FACT, `src/cx/cap.rs:85`).

```text
ProcessRegion(fconcd)
└── CompanyRegion{company_id}                       rest_for_one
    ├── LedgerWriterRegion          <0,1,0,1,0>  single writer; CAS + hash chain; TIME only as journaled evidence
    ├── WorldRegion{world}          <0,0,0,0,0>  drives the Cx-free DES kernel; checkpoint() between event batches
    ├── ReplicateRegion{scenario}   <1,0,0,0,0>  JoinSet fan-out; seeds are inputs
    ├── AgentSessionRegion{agent}*  <0,1,0,1,0>  Budget{deadline, poll_quota, cost_quota = simulated-µs decision charge}
    ├── SolverRegion                <1,0,0,0,0>  LP/MILP/flow jobs; cancel → (incumbent, bound, certificate)
    ├── OtIngestRegion              <0,1,0,1,0>  pulls ticket exports and historian snapshots from a relay; no write path exists
    ├── ShadowDispatchRegion        <0,1,0,1,0>  L1 live recommendations; latency budget (§5.3)
    ├── WorkerBridgeRegion          <0,1,0,1,0>  spawns fa/fad, focr, fw, fss, fsim worker; local sockets only
    └── OperationsRegion            <1,1,0,1,0>  CLI socket, MCP-island socket, TUI feed, doctor
```

---

## 4. Sibling integration seams

### 4.1 Term census of the sibling plans (FACT)

Counts are lines matching `rg -c -i -w`, on 2026-11-28.

| Text | cement | clinker | fly ash | petcoke | kiln | TDF | admixture |
|---|---|---|---|---|---|---|---|
| `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md` | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `franken_pipelines/COMPREHENSIVE_PLAN_FOR_FRANKEN_PIPELINES.md` | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md` | 0 | 0 | 0 | **6** | 0 | 0 | 0 |
| `franken_forestry/COMPREHENSIVE_PLAN_FOR_FRANKEN_FORESTRY.md` | 0 | 0 | 0 | 0 | 51 (lumber dry kilns, FACT[U]) | 0 | 0 |
| `franken_waste_management/deep-research-results-chatgpt.md` (no plan exists) | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `franken_distributor/COMPREHENSIVE_PLAN_FOR_FRANKEN_DISTRIBUTOR.md` | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| AGG-R1..R8 (9 files) | 75 | 0 | 0 | — | 2 | — | — (FACT[U], reader occurrence counts) |

**Doctrine (DESIGN):**
- "No executive deliverable may be blocked by an unconverged sibling" (FACT, MP:6187-6188).
- Every seam below ships at M0 as a FrankenConcrete-owned **exogenous stochastic service**: a typed record plus a seeded generator. It is bound to the sibling later, through `fconc-wire` records exchanged over a local socket or files. No sibling crate enters the main closure.

### 4.2 Seam table

| Sibling (status) | Interface object: what flows | Direction | Posture | Anchors |
|---|---|---|---|---|
| **franken_aggregates** (plan research only; 0 `.rs`, FACT[U]) | `AggProductSpec` (C33 size number, gradation vector, SG with an SSD/OD basis, absorption, FM, LA abrasion, soundness, ASR class); `DeliveredQuote{fob, haul, delivered, runner_up}`; `ScaleTicket` including `internal_transfer_to`; `MoistureBasis`; supply-disruption events | aggregates → concrete | **Pattern now; Worker/wire later** | `PriceBasis`/`MoistureBasis` AGG-R1:466-468; `ScaleTicket` AGG-R2:957; `delivered(p,c)=FOB_p+haul_p(c)` AGG-R5:762; matdb keys AGG-R5:827-833; "cement manufacturing (except as aggregate customers)" AGG-R8:960 |
| **franken_railroads** (plan; "PLAN. No franken_railroads code exists", FACT[U], AGG-R5:139) | `CarOrder`, `IndustryStop`, `TariffItem{RateBasis::PerTon}`, `FscProgram`, `DemurrageRule`, `CarEvent` for cement, clinker, fly ash and slag in covered hoppers | rail ↔ concrete (shipper side) | **Pattern**; exogenous service | Plan built on asupersync 0.7.0 (FACT, `franken_railroads/planning/PLAN_SPINE.md:11`); `frr-mcp` "=0.6.2 via fastmcp_rust" (FACT, `PLAN_SPINE.md:206`); `TariffItem` and `DemurrageRule` (FACT[U], AGG-R5:553-557, plan :9198-9220) |
| **franken_distributor** (code; 225 tests; toolchain 1.99.0) | Bagged cement, premix concrete and mortar SKUs; pallets; branch demand; `Money` | concrete → distribution channel | **Pattern** (types); exogenous demand | `Uom` has no Bag, Ton or CubicYard (FACT, `crates/fdis-types/src/quantity.rs:63-84 @ 9393efe`); `Money` is "integer minor units (cents, scale = 2)" (FACT, `lib.rs:1418-1422`); "Release crates do NOT depend on asupersync" (FACT, `franken-stack.lock:3`) |
| **franken_chemistry** (plan; git with no commits) | Admixture formulation cards (PCE dose → rheology), if in scope | chemistry → concrete | **Pattern / OPEN scope** | `fchem-mcp` "in its own workspace while fastmcp_rust pins asupersync `=0.6.2`" (FACT, plan :251, wt 14:22); main FD-16 0.7.0 (FACT, :6068); cure kinetics limited to "gas-phase NASA-9 species" (FACT[U], reader :3449) |
| **franken_mining** (code) | Lifts (§4.5); the stack-lock, deny, xtask and registry patterns | mining → concrete | **Lift + Pattern** | §4.5, §6 |
| **franken_accounting** (code; RED) | `PostIntent`, then `fa:external-subledger-detail:v1` detail feeds: cement, clinker, SCM, aggregate and admixture inventory cost layers; quarry depletion for cement plants; ARO and reclamation; freight accruals; ticket revenue | concrete → FA | **Worker** (`fad` + `fa --json`) | §1 item 12; account roles `inventory`, `fixed_asset` (FACT[U], AGG-R5:110) |
| **franken_pipelines** (plan; "No franken_pipelines code exists yet", FACT[U], reader :7) | A kiln as an `industrial` `DemandNode`; `Nomination`; IT bump and curtailment events; hub gas-day price | gas → concrete | **Pattern**; exogenous | `DemandNode` classes (FACT[U], :4369); IT row "interruptible … by rate paid" (FACT[U], :4647); **NONGOAL-005 "Distribution beyond the citygate"** (FACT, :872); `fplined` on `=0.7.0` (FACT, :11805) |
| **franken_waste_management** (two research files only, FACT) | TDF, SRF and RDF lots (heating value, Cl, moisture, tipping fee); CKD disposal and beneficial use; CCR/fly-ash brokerage | waste ↔ concrete | **Skip** until a plan exists; FrankenConcrete owns the alternative-fuel model | FACT, `/bin/ls franken_waste_management`: `deep-research-results-chatgpt.md`, `deep_research_prompt.md` |
| **franken_oil_refining** (plan) | `PetcokeLot` (S%, HGI, VM, ash, V/Ni, HHV), FOB refinery $/st; fuel-grade vs anode-grade split; coker outage events | refining → concrete | **Pattern**; exogenous | `forl-mcp` "fastmcp on asupersync `=0.6.2`" (FACT, plan :9795); "Anode-grade coke is an M2′ specialty archetype" (FACT, :3687); petcoke/asphalt prices `Elicited` (FACT[U], :6716) |
| **franken_forestry** (plan) | Industrial-kiln-fuel residue outlet (moisture basis, delivered $/green ton, E230 netback radius); the `DispatchReservation`/`QuoteBook` pattern; `ForestTime`/`YearFraction` design | forestry → concrete | **Pattern** | ADR-SUB-02 "main: one asupersync =0.7.0" (FACT, FP:269); E230 haul rule (FACT[U], FP:3185); `DispatchReservation` (FACT[U], FP:3357-3359); ADR-TIME-01 (FACT, FP:816) |
| **frankensim** (R3 covers it in depth) | Lifted rand, det and hash primitives; matdb cementitious packs (Data); a worker for physics (hydration heat, kiln thermal) | frankensim → concrete | **Lift + Data + Worker**; never Consume | "crates.io distribution: Not published" (FACT, `frankensim/README.md:1611`); `[patch.crates-io] asupersync = { path = "../asupersync" }` (FACT, `Cargo.toml:200-201`); committed lock has one stale path `asupersync 0.6.2` entry while the dirty working-tree lock holds registry 0.6.2 (via fsqlite 0.5.1) plus path 0.7.0 (FACT); toolchain nightly-2026-07-06 (FACT, `rust-toolchain.toml:15`), unlike the suite's 08-31; `fs-exec` is "Two-lane executor: latency lane on asupersync" (FACT, `crates/fs-exec/Cargo.toml:8`); 0 crate files name `LabRuntime` (FACT, `rg -l`); FP's FF-SIM-00 is "Lift + Data + Worker" (FACT, FP:7112) |

### 4.3 Upstream asks (UA rows)

| ID | To | Ask |
|---|---|---|
| UA-AGG-1 | franken_aggregates | Freeze a std+serde wire crate with `AggProductSpec`, `DeliveredQuote`, `ScaleTicket` and `MoistureBasis`, with SG basis (SSD vs OD) and FM as fields. AGG-R5 found no SSD/OD basis or FM field (FACT[U], reader). |
| UA-AGG-2 | franken_aggregates | Settle `fquarry` vs `fagg` before any shared record ships (AGG-R5:160 vs AGG-R1:428) |
| UA-AGG-3 | franken_aggregates | Replace "ready-mix (90-minute window)" (AGG-R8:512) with contract-parameterised discharge limits per C94/C94M-26d (DR:101) |
| UA-AGG-4 | franken_aggregates | Emit per-ticket moisture (as-weighed) and a gradation sample id, so ready-mix batch-water correction can consume them |
| UA-AGG-5 | franken_aggregates | Supply-disruption events (quarry outage, DOT source delisting) as a seeded exogenous feed |
| UA-AGG-6 | franken_aggregates + forestry | A shared geo/CRS and haul-graph crate, joining AGG-R5 UA-7 and forestry U-12 (FACT[U], AGG-R5:966) |
| UA-FRR-1 | franken_railroads | Commodity rows for portland cement, clinker, fly ash, GGBF slag and gypsum (STCC codes OPEN) |
| UA-FRR-2 | franken_railroads | A pneumatic covered-hopper car type (tare, cubic capacity, unloading method). `CarTypeId` is opaque today (FACT[U], AGG-R5:142). |
| UA-FRR-3 | franken_railroads | The cement terminal as `FacilityKind::Transload`/`Industry`, with `IndustryStop` switch windows and `DemurrageRule` |
| UA-FRR-4 | franken_railroads | `PerTon` tariff fixtures for a plant → terminal unit-train lane and a manifest covered-hopper lane |
| UA-FRR-5 | franken_railroads | A shipper-side wire crate, or a published `frr-econ`/`frr-net` API (O-FRR-API, AGG-R5:866) |
| UA-FDIS-1 | franken_distributor | `Uom::Bag` with a declared mass basis (for example 94 lb or 80 lb), `ShortTon` and `CubicYard` |
| UA-FDIS-2 | franken_distributor | A bagged cement, premix and mortar SKU family in the building-products vertical, with seasonality |
| UA-FDIS-3 | franken_distributor | A Money scale crosswalk: cents (fdis) vs 10⁻⁴ units (fmine) vs FA canonical decimal (O-MONEY) |
| UA-FCHEM-1 | franken_chemistry | Rule on scope. Either a PCE admixture formulation card through `fchem-process`, or an explicit "admixtures out of scope". FrankenConcrete otherwise owns admixture dose-response. |
| UA-FCHEM-2 | franken_chemistry + frankensim | Say whether condensed-phase CaO–SiO₂–Al₂O₃–Fe₂O₃ species are admissible in the thermochem path. If not, FrankenConcrete owns Bogue and hydration (R3). |
| UA-FMINE-1 | franken_mining | Lift-stable tags for `fmine-time`, `fmine-ledger`, `fmine-flow`, `fmine-recon` and `fmine-verify` (each closure is first-party only, FACT §4.5) |
| UA-FMINE-2 | franken_mining | Regenerate plan tables from the lock. The plan says 0.5.0 (MP:6346) while the lock says `=0.6.2` (FACT, `franken-stack.lock:15`). |
| UA-FMINE-3 | franken_mining | Replace `const FLAGS_JSON` (FACT, `crates/fmine-cli/src/lib.rs:334`) with a zero-sized type |
| UA-FA-1 | franken_accounting | Move off asupersync 0.5.0 (escalation-affected) |
| UA-FA-2 | franken_accounting | Inventory cost-layer and depletion subledger kinds (cement, clinker, SCM, admixture, aggregate; quarry depletion), or a documented external-subledger contract for them |
| UA-FA-3 | franken_accounting | Publish the `fa --json` exit table and schema digests, so the worker pin can include an exit-table digest (FP:7114 pattern) |
| UA-FPLINE-1 | franken_pipelines | Support a kiln as an `industrial` `DemandNode` with a direct-connect delivery point |
| UA-FPLINE-2 | franken_pipelines | An IT bump/curtailment event feed plus a hub gas-day price. Kilns behind an LDC are NONGOAL-005, so FrankenConcrete keeps an LDC tariff stub. |
| UA-FWM-1 | franken_waste_management | When a plan is written, include TDF, SRF and RDF supply with tipping-fee economics, CKD disposal and beneficial use, and CCR brokerage as cement-kiln outlets |
| UA-FORL-1 | franken_oil_refining | A `PetcokeLot` spec (S%, HGI, VM, ash, V/Ni, HHV) with the fuel/anode split explicit, priced FOB refinery per short ton |
| UA-FORL-2 | franken_oil_refining | Coker outage and turnaround events as a seeded feed |
| UA-FFOREST-1 | franken_forestry | An "industrial kiln fuel" residue-outlet card (moisture basis, delivered $/green ton, E230 netback radius) |
| UA-FFOREST-2 | franken_forestry | Share `ForestTime`/`YearFraction` (ADR-TIME-01) as a suite time crate, so `ConcreteTime` is the same type |
| UA-FSIM-1 | frankensim | A `TestMethodContext` for ASTM C39, C109, C1260, C1293 and C150 test methods (extends AGG-R5 M-2), plus a cementitious seed corpus (R3) |
| UA-FSQL-1 | frankensqlite | Publish 0.6.x on `^0.7`, or bless git-rev consumption of HEAD (H-FSQL-GIT) |
| UA-FMCP-1 | fastmcp_rust | Move to asupersync 0.7.x and nightly-2026-08-31 |
| UA-FSEARCH-1 | frankensearch | Move to asupersync `^0.7` |
| UA-FNX-1 | franken_networkx | Publish 0.4.2 with the overflow-safe simplex (`23519093f`, FACT[U], AGG-R5:80). Refuse bad weights instead of substituting 1.0. |
| UA-FSCI-1 | frankenscipy | Sparse (CSR) `linprog`/`milp` input, presolve, a MILP time limit and gap reporting, a QP solver, and a determinism mode independent of rayon |
| UA-AS-1 | asupersync | Keep `lab` usable without `full-runtime`, or document the gate in the release notes. Feed the 12 unfed oracles. |
| UA-FOCR-1 | franken_ocr | Handwriting forward pass (driver signatures and handwritten water additions on tickets); key-value form extraction for tickets and mill certs |
| UA-FW-1 | franken_whisper | Evaluation on narrowband (8 kHz) two-way-radio audio; live speaker attribution |
| UA-FSS-1 | franken_surveillance_system | Mixer-truck, chute and dust-plume classes; a measured detection-quality record |

### 4.4 Concrete-specific seam notes (DESIGN)

- **Cement → ready-mix is FrankenConcrete-internal.** It is not a sibling seam. The national twin owns plants, terminals and the ready-mix network end to end.
- **Shared types are wire records, never crates from a sibling's main closure.** `fconc-wire` is std + serde (the AGG-R5:706 rule).
- **Exogenous services behave like markets.** Each sibling feed (rail service reliability, gas curtailments, petcoke price, TDF availability, aggregate outages) is a seeded stochastic process with a declared evidence class. A truth-parameter vault (the sealer) hides its parameters from agents.

### 4.5 fmine crates: lift assessment (FACT @ a19badef unless marked)

LOC counts every `.rs` file under the crate directory; tests are `#[test]` counts. Dependencies come from `[dependencies]`. Every crate assessed has **first-party dependencies only** (FACT, awk over `Cargo.toml`).

| Crate | LOC / tests | Dependencies | What it is (Cargo description) | Concrete use | Verdict (DESIGN) |
|---|---|---|---|---|---|
| fmine-recon | 10,171 / 17 | claim, core, evidence, flow, numerics | "linear WLS with covariance, … gross-error tests with theoretical power, bilinear tonnes x grade reconciliation, and identifiability refusal" | Kiln mass and oxide balance (raw meal → clinker → cement, LOI); silo book vs measured; batch weights vs ticket | **Lift** with its closure. HYPOTHESIS H-RECON: it reproduces a known-answer kiln balance within 1e-9 relative. |
| fmine-flow | 4,748 / 15 | core, evidence, ledger, units | "material-flow graph, stockpiles, and exact extensive conservation laws"; refuses to assume zero Δ inventory (FACT[U], AGG-R5:597) | Silos, domes and stockpiles for clinker, cement, SCM and aggregates at plants and terminals | **Lift** |
| fmine-calib | 32,156 / 302 | core, time, evidence, claim, numerics, registry, units | "Frozen forecast ledger, proper scoring rules (CRPS, log, Winkler), reference-class priors … e-process monitors" | Scoring agent forecasts. The 28-day strength break is a natural sealed, delayed truth. | **Pattern**, plus lift the scoring-rule modules only (size) |
| fmine-gen | 15,958 / 75 | 19 fmine crates | "synthetic mines and districts generator with sealed truth and scoring harness" | Synthetic companies and metros with sealed truth | **Pattern** (not liftable: 19-crate closure) |
| fmine-verify | 5,684 / 22 | core, evidence, ledger, object, sync | "Std-only offline verifier of FMT-CERT-1 certificates, FMT-CAS-1 roots, SyncCert MMR consistency proofs, and FMT-SEG-1 ledger segments" | `fconc-verify` | **Lift** the closure (std-only), or Pattern |
| fmine-authz | 3,150 / 7 | claim, core, evidence | "First-party macaroons (S3 b/c) … single-use HumanAuthorityTokens"; "First-party HMAC-SHA256 macaroons" (`src/macaroon.rs:3`) | Authority | **Pattern only.** FP: "the verifier holds the mint key" (FP:6311), so use asymmetric HumanRoots (FP:6343). |
| fmine-ledger | 7,677 / 39 | core, evidence | "FMT-LEDGER-1 batches, FMT-SEG-1 segments, RFC 6962 MMR proofs, cell leases/fencing, and F7 hash-chain verification" | The `fconc-ledger` authority | **Lift** |
| fmine-units | 1,514 / 17 | core | "Phantom-typed physical quantities, moisture/recovery bases, … Money"; `Qty { value: f64 }` (`src/lib.rs:163-165`); `Money { ccy, minor: i128 }` in 10⁻⁴ units (`:612-616`) | Money; the basis-tag pattern (Wet/Dry → SSD/OD/as-batched) | **Lift Money**; **Pattern** the bases. `Qty` is f64, not exact, so tickets use integer pounds or kilograms. |
| fmine-time | 1,487 / 24 | core | "Quad-temporal timestamps, civil calendar math, site/fiscal shift calendars, and assay-lag lookahead guards"; `QuadTemporalStamp{physical_valid_time, collection_time, availability_time, record_time}` (`src/lib.rs:654-659`) | Strength-test lag (7/28/56-day breaks) is an assay-lag lookahead guard; plant shift calendars | **Lift** |
| fmine-lp (extra) | 5,233 / 37 | evidence, numerics | "restarted PDHG (PDLP) on a sparse CSR matrix, with a dual bound certified by outward rounding" | Large LPs (§2.8) | **Lift** |
| fmine-core (extra) | 4,296 / 25 | none | "typed runtime IDs, FMT-ANCHOR-1, FMNE binary codec + CRC32C, lifted BLAKE3/SHA-256, deterministic math, and Philox4x32-10 + Sobol/Owen RNG" | Substrate | **Lift from the frankensim origin** (mining lifted `fs-math/src/det.rs` at `20463525d`; `registries/lifts.toml:17-23`), so the provenance chain has one hop |
| fmine-lab (extra) | 2,615 / 7 | core, evidence, runtime, time | "deterministic virtual-time LabRuntime harness, DPOR explorer, chaos profiles" | DES precedent | **Pattern** |

**Lift row format to copy (FACT, `franken_mining/registries/lifts.toml:17-23`):** `source`, `commit`, `sha256_at_lift`, `licence`, `target`, `guard_test`.

---

## 5. Agent-surface conventions to adopt

### 5.1 Convention table

| Convention | FP anchor | MP anchor | Rule, summarised | AGG-R1 proposal | Concrete delta (DESIGN) |
|---|---|---|---|---|---|
| **FMT-ENV-1 robot envelope** | §29.6 FP:6824-6860; §11.4 FP:1476-1525; example FP:1508-1519 | §30.1 MP:6733-6749 | FP fields: `v:1`, `event`, `verb`, `status`, `exit`, `world`, `mandate`, `anchor`, `data`, `certificate`, `epistemic{…}`, `flags`, `effect_state`, `refusal{code, what, where, why, fix_cmd, fix_hint, alternatives, docs}`, `warnings`, `next_actions[{command, why, requires}]`, `receipts` (FACT[U], reader; FP:6828 opens with `{"v":1,"event":…`). MP: "`--json` emits one event per line" (FACT[U], MP:6735). | Envelope with six flags; AGG-R1:744 adds `ok` and `no_claim` fields, which are not in FP (FACT[U], reader) | Add `world.clock{now, mode: epoch\|paced, charged_us}` and, per load, `perishability{age_s, limit_s, basis}` in `data`. One NDJSON event per line; stdout carries only envelopes (DESIGN; no stdout/stderr rule was found in either plan, FACT[U] reader). |
| **Exit codes** | App I FP:10615-10630 | MP:6753-6765 | 0 OK (including an `Indeterminate` claim); 2 usage; 3 domain-law refusal; 4 degraded; 5 foundation I/O; 6 conflict or stale; 7 safety or authorisation; 8 verification failure; 9 outcome unknown ("Never retry blindly"); **1 is never emitted** (FACT, FP:10618-10630; MP:6765) | Exits 0 and 2–9 (FACT[U], reader R1:741-774) | Adopt verbatim. An OT write attempt exits 7. A load dispatched past its spec age exits 3. A dispatch API timeout after send exits 9. |
| **FMT-VERBS-1 verb registry** | §29.4 FP:6792-6809 | §30.2 MP:6774-6803 | Each `[[verb]]` row: `name`, `aliases`, `cluster`, `milestone`, `kind ∈ {read, explain, plan, prepare, execute, admin}`, `action_class`, `worlds`, caveats, schema ids, `refusals`, `exits`, `idempotency`, `dry_run`, `confirm_digest_required`, `examples`, `mistakes`, `dont`, `next_action`, `[[dangerous]]` with a `safe` alternative, `mcp.cluster` or `mcp.excluded{reason}` (FACT, FP:6794-6796). Mining's repo registry has `schema_version = 1` and 105 rows of only 4 fields (FACT, `registries/verbs.toml:3`). | Verb fields per FMT-VERBS-1 (FACT[U]) | Add `latency_class ∈ {interactive, epoch, batch}` and `ot_level_max` (always ≤ 3) per verb |
| **Refusal registry** (schema v2, generated code) | §11.3 FP:1458-1474; App I FP:10610-10638 | §8.4 MP:758-769 | Mining repo: `schema_version = 2` (FACT, `registries/refusals.toml:20`), 33 rows (FACT); "`cargo run -p xtask -- gen-refusals` writes the compiled catalogue" (FACT, `:3-4`); `check-refusals` fails "when a fix says to clamp" (FACT, `:7`). Families: 1xx domain, 2xx evidence, 3xx authorisation, 4xx safety, 5xx integration (FACT[U], MP:758-769). FP adds `fix_cmd` (never prose) and `fix_hint` (never executed) (FACT[U], FP:1479-1483). | `AGG-REF-nnn` with the schema v2 pattern (FACT[U], R1:780) | `FCONC-REF-nnn`. Seed codes: 1xx `LoadPastSpecAge`, `MixNotApprovedForJob`, `BasisMismatch(SSD/OD)`, `BatchTicketMassMismatch`; 3xx `OtWriteRefused`, `MandateExceeded`; 5xx `SecondRuntimeId`, `StaleAnchor` |
| **Zero-sized `NoClaimFlags`** | FP:1484, FP:1495-1506, INV-ENV-1 FP:1547 | MP:6740-6746 (string flags, "no setter") | `pub struct NoClaimFlags; // zero-sized; serializes six constant false fields; no setter` (FACT, FP:1484). Mining's `const FLAGS_JSON` string (FACT, `fmine-cli/src/lib.rs:334`) is the anti-pattern (L14). | ZST plus a lint (R1 L14) | Concrete flags (DESIGN): `execution_authorized`, `spec_conformance_claim` (ASTM C94/C150/C1157/C618), `structural_adequacy_claim` (owned by the engineer of record), `mix_design_approval_claim` (submittal approval), `regulatory_compliance_claim` (NESHAP LLL, permits), `emissions_verification_claim` (EPD/GHG), `customer_offer_claim` (from AGG-R1) |
| **robot-docs** | FP:61, FP:1552, FP:6818-6819; GATE-AGENT-01 FP:6931-6961 | MP:6801; GATE-ROBOT-01 MP:6866 | `fforest robot-docs guide\|schema <id>\|exit-codes\|refusals\|autonomy\|examples`, "generated from the registries" (FACT, FP:6818) | ROBOT-01 at 20 tasks, AGENT-01 at 72/24/48 (FACT[U]) | Add `robot-docs perishability` and `robot-docs ot-boundary` |
| **MCP sidecar** | ADR-SURF-02 FP:6777-6779; §29.9 FP:6892-6904 | MP:6810-6814 (read-mostly, `prepare_*` only) | "an optional out-of-process sidecar in its own closure … dispatching through the CLI front door"; "fastmcp's `=0.6.2` would add a second asupersync id" (FACT, FP:6777-6778); ≤ 7 tools per cluster, admin and mint never exposed (FACT[U], FP:6894-6903) | `fagg-mcp` out of process at M2 (FACT[U], R1:446) | `fconc-mcp` in the mcp closure on fastmcp `=0.14.0`. Live dispatch verbs are never MCP-exposed above L1. |
| **TUI** | FP:6899-6901 (read-only for agents) | MP:6815-6816 ("adds no authority path") | ftui console; approval happens only in the authority daemon's user-presence flow (FACT[U]) | `fagg-tui` read-only at M2 | `fconc-tui` on ftui `=0.11.1`: dispatch board, silo levels, kiln campaign Gantt, perishability heat map. Read-only. |
| **Offline verifier** | FP:1701-1702; BD-068 FP:9199 | §33.6 MP:7254-7263 | Std-only; certificate chains, MMR consistency proofs, CAS roots, posting detail vs FA, bit-identical regeneration; "budget 12k" (FACT[U], MP:7256-7263) | `fagg-verify` "without network access" (FACT[U], R1:774) | `fconc-verify` (std-only, lifted closure §4.5) |
| **Sealer as a separate OS user** | §27.7 FP:5757-5778 | none (minisign releases, MP:7057, FACT[U]) | "`fforest-sealer` … running as its own OS user"; it holds seed roots, world stores, truth parameters, terminal marks and scorer secrets (FACT, FP:5759-5761) | `fagg-sealer` "receipt signer" (FACT[U], R1:422-447) | `fconc-sealer` also holds the sealed 28-day strength outcomes and the exogenous-service parameters (§4.4) |
| **Authority tokens and the L0–L4 ladder** | ADR-AUTH-02 FP:6343-6346; §28.5 FP:6386-6415 | §31.3 MP:6995-7020 (HMAC macaroon HumanAuthorityToken, caveats ≤ 15 min, single-use) | L0 Sim "sealed worlds only"; L1 Shadow "registered recommendations; humans act"; L2 Pilot "randomized matched blocks under batch tokens"; L3 Mandate "executes within a mandate"; L4 Delegate "derives sub-mandates" (FACT, FP:6405-6411). Asymmetric human roots; "macaroons only attenuate" (FACT[U], FP:6345). | Ladder as FP:6407; L2 randomises days, not loads (FACT[U], R1:542-566) | L1 shadow dispatch is the first live rung. L3 dispatch writes go **only** through the dispatch system's Level-3/4 API. Batch-panel and DCS writes are absent at every rung. |

### 5.2 What AGG-R1 already proposes, with the conflicts to note

| Item | AGG-R1 | Status for concrete |
|---|---|---|
| Prefix and crates | `fagg-*`, with 11 M0 crates gated by `scope.toml` (FACT[U], R1:422-447) | Conflicts with AGG-R5's `fquarry` (UA-AGG-2). Concrete's `fconc-*` is settled (STATE.md). |
| frankensim pieces | "directly consumable" fs-qty, fs-evidence, fs-matdb … (FACT, AGG-R1:360-366) | **Wrong for a crates.io graph.** frankensim is "Not published" (FACT, `frankensim/README.md:1611`), and mining refused fs-qty as nightly-only (FACT[U], AGG-R5:479). Use Lift + Data + Worker. |
| fsqlite | Typed indices, not FTS5, for ticket stores (FACT, AGG-R1:367-372) | Adopt (§7.3) |
| Lessons L11–L20 | New lessons on top of FP L1–L10 (FACT, AGG-R1:299-308) | §6.2 |

### 5.3 Concrete-specific surface rules (DESIGN)

**Perishability clock.**
- `LoadAge = now − batch_time`, measured from first cement–water contact. It is monotone (INV-FRESH-1). Only re-batching, which creates a new load id, can produce a younger load.
- The limit set per order is `{max_age, max_drum_revs, temp_band, water_addition_allowance}`. It comes from the contract and the specification, never from a constant, because ASTM C94/C94M-26d removed the universal 90-minute and 300-revolution rule (FACT[U], DR:101).
- The default limit set in synthetic worlds is a *scenario parameter* with an evidence class, never a law.
- A dispatch whose predicted arrival age exceeds `max_age` is refused with `FCONC-REF-1xx LoadPastSpecAge`, exit 3. The fix command names a purchaser-waiver token.
- Returned or wasted concrete is an obligation outcome (OB-LOAD), never silently dropped.

**Decision-time charging in Sim.** There are two clock modes.
- **Epoch mode** (turn-based): the world freezes at each decision epoch, and each agent action is charged a declared `decision_latency_us` against `cost_quota`. The charge is identical on every host.
- **Paced mode**: the sim runs at k× wall time, and an agent that misses an epoch gets the registered baseline policy.
- Leaderboards use Epoch mode (TARGET: host-independent scores). Paced mode measures real-time readiness for L1.

**Real-time dispatch latency (TARGET; OPEN until R7/customer data).**
- Ingest-to-durable p99 ≤ 2 s, adopting mining GATE-INGEST-01 (FACT, MP:6117).
- Shadow recommendation p99 ≤ 5 s after a triggering event (TARGET).
- Order re-plan for one plant-day ≤ 10 s, the analogue of MP's "1 shift of 100 trucks in ≤ 10 s" (FACT, MP:2816).
- Live dispatch belongs to the customer's dispatch system until L3, consistent with MP's "Real-time dispatch belongs to the FMS" (FACT, MP:2820).

**The OT boundary.**
- Batch controls, kiln DCS, mill and cooler PLCs, and CEMS are **read-only**: ISA-95 Levels 0–2, "No write conduit … exists or will exist" (FACT, MP:6997).
- Ingest comes through a DMZ relay or data diode, from historian snapshots or a read-only OPC UA client (FACT, MP:6998-7000).
- There is no OT write verb in the registry at any milestone (INV-OT-1).
- Kiln setpoint advice is `prepare_*` only (an advisory artifact).
- An attempted write is `FCONC-REF-3xx OtWriteRefused`, exit 7.
- At L3 the only execution conduit is the dispatch or ERP system's API (Level 3/4).

---

## 6. Build and infra conventions to copy

### 6.1 Convention table

| Convention | Anchor | What to copy (DESIGN) |
|---|---|---|
| rch offload | `~/projects/AGENTS.md:196-209` ("`rch` offloads compilation to the worker fleet"; "Do **not** invoke cargo by absolute path"; `rch diagnose -- <cmd>`); `:173` (offloads only projects inside `/Users/jemanuel/projects`); `:150` `RCH_TARGET_BASE` | All cargo through the shim; the project stays under `~/projects`; no `CARGO_TARGET_DIR` on the internal disk (`:162`) |
| rust-toolchain | `franken_mining/rust-toolchain.toml` (FACT): `channel = "nightly-2026-08-31"`, with the comment "Bump deliberately, never to a floating 'nightly'" | The same channel as the asupersync v0.7.0 tag (FACT). The mcp closure uses `nightly-2026-08-25` (fastmcp, FACT). |
| deny.toml | `franken_mining/deny.toml:4-6` `[graph] targets = [x86_64-linux, aarch64-darwin, wasm32]`; `:227` `multiple-versions = "deny"`; `:262-286` bans tokio, rusqlite, petgraph, ort, openssl, and chrono except via named wrappers; `:26-28` the RISK-17 rider exception | Copy, and add explicit bans on `asupersync` features `sqlite` and `kafka` (D13) |
| `franken-stack.lock` FD rows | `franken_mining/franken-stack.lock:1-20` (FACT): `schema_version = 1`, `[[foundation]] id, name, posture, pin, git_rev, confined_to, admission_gate, fallback`; MP F.1 MP:8732 | `FC-…-00` rows plus `closure` and `call_site_gate` (§8) |
| Determinism CI (GATE-DET-01) | Record "Verdict: PASS" (FACT, `docs/delivery/GATE-DET-01.md:3`); CI step runs `det_families::` with `--test-threads 1` and asserts 18 families (FACT, `.github/workflows/ci.yml:154-164`); the index still says "still awaits the complete cross-ISA CI matrix" (FACT, `docs/delivery/README.md:11`), an L11 stale index | GATE-DET-01 for concrete: DES digests and certificate digests on both ISAs and both profiles; generated index |
| xtask generators | `gen-refusals`, `gen-verbs` (FACT, `crates/xtask/src/main.rs:213-225`); checks include `check-int-as-001a`, `check-caps`, `check-lifts`, `check-stack-lock`, `check-det`, `check-refusals` (FACT[U], reader `main.rs:17-323`) | `gen-refusals`, `gen-verbs`, `gen-flags`, `check-runtime-ids`, `check-stack-use` (AGG-R5 P-2), `check-ot-verbs` (INV-OT-1), `check-lifts` |
| Registries | `franken_mining/registries/`: 22 entries including `refusals.toml`, `verbs.toml`, `lifts.toml`, `units.toml`, `calendars.toml`, `crs.toml`, `sources/` (FACT[U], reader listing; refusals, verbs and lifts FACT) | `refusals`, `verbs`, `flags`, `lifts`, `units`, `calendars`, `action_classes`, `allowlist`, `perishability_profiles`, `exogenous_services` |
| Scope allowlist | FMT-ALLOW-1 `registries/allowlist.toml`, `max_main_crates` (12 through M1), `xtask check-allowlist`, GATE-SCOPE-01 (FACT[U], FP:7441-7446, 7472). Mining has none (FACT[U], reader). | Adopt FP's allowlist; xtask commands listed in it (L18) |

### 6.2 Mining lessons L1–L20 that most affect concrete

Lesson names are FACT, from AGG-R1:289-308. Mappings are DESIGN.

| Lesson | Why it bites concrete | Control |
|---|---|---|
| L3 Consume for real | asupersync pinned but unused in mining | INT-AS-001 needs a real call site (`check-stack-use`) |
| L4 No stand-in data | Plant, terminal and ready-mix inventories are incomplete (DR:188) | Typed `Lane{Synthetic, Public, Tenant}`; a missing file exits 5 |
| L9 Generate tables from registries | The verb, refusal and flag drift seen in mining | Generate them all |
| L11 Delivery indexes go stale | GATE-DET-01 PASS vs the stale index (§6.1) | Generated index |
| L13 Self-verified PASS | INT-FSQL-001 is "self-verified only, no CI run" (FACT) | `PassSelfVerified` ≠ `Pass` |
| L14 String-literal invariants | `FLAGS_JSON` | ZST flags plus a lint |
| L17 Suite version skew | Four asupersync universes (§2) | One pin; anything off-pin goes through a worker |
| L18 Tooling outgrows product | xtask at 129,829 LOC (FACT[U], AGG-R1:306) | xtask in the allowlist with kill criteria |
| L20 Monitor latency | Strength drift alarms gated on 28-day breaks | Advertise time-to-alarm |

---

## 7. Performance envelope for the national network twin

All numbers in this section are DESIGN arithmetic unless an anchor is given.

### 7.1 Inputs

| Quantity | Value | Label and anchor |
|---|---|---|
| Cement plants | 97 plants in 34 states and Puerto Rico (2025) | FACT[U], DR:28 (USGS) |
| Cement shipped | ≈ 100 Mt per year (2025) | FACT[U], DR:28 |
| Cement terminals | 300–400 | **OPEN** (DR:188: "a truly exhaustive terminal inventory is harder") |
| Ready-mix plants | ≈ 6,800; CBP 2023 has 6,356 establishments | FACT[U], DR:188 (Cemex filing); FACT[U], AGG-R6a:88 |
| Mixer trucks | ≈ 70,000 | FACT[U], DR:188 |
| Ready-mix volume | 382.54 M yd³ (2022) | FACT[U], AGG-R6a:941 (Economic Census) |
| Load size and cycle | 8.5 yd³ per load; 1.65 h cycle; 9 productive hours | FACT[U], DR:81, DR:111 (workbook base case) |
| Working days | 250–300 per year | DESIGN assumption |
| Lifecycle events per load | 15: allocate, batch start, 6 weigh/dose, load complete, depart, arrive, pour start, pour end, depart site, return/washout | DESIGN |

### 7.2 Event rates per simulated day

| Stream | Arithmetic | Per working day |
|---|---|---|
| Ready-mix loads | 382.54 M ÷ 8.5 = 45.0 M per year; ÷ 250–300 days | ≈ 150–180 k loads |
| Ready-mix lifecycle events | 180 k × 15 | ≈ 2.7 M |
| Loads per truck | 180 k ÷ 70 k = 2.6, against a capacity of 9 h ÷ 1.65 h = 5.5 | Implied utilisation ≈ 47%. OPEN: a seasonality or fleet-count check. |
| Loads per plant | 45.0 M ÷ 6,800 = 6,600 per year | ≈ 26 per working day |
| Cement bulk truckloads (upper bound, all by truck, 22.7 t per load) | 100 Mt ÷ 22.7 t = 4.4 M per year; ÷ 250 days | ≈ 17.6 k loads, ≈ 0.14 M events at 8 events per load. The mode split is OPEN. |
| Kiln process steps (coarse, 1 min nationally) | 97 × 1,440 | ≈ 0.14 M |
| GPS pings, if simulated (1 per minute over a 1.65 h cycle) | 180 k × 99 | ≈ 17.8 M. **Not simulated:** legs are sampled travel times. |
| **National total** | | **≈ 3.0 M events per working day** |

### 7.3 Stores: what goes where

| Store | Holds | Sizing | Basis |
|---|---|---|---|
| **CAS ledger** (`fconc-ledger`, lifted `fmine-ledger`; the authority) | Every committed world event, agent action, refusal, sealed outcome and FA intent; hash-chained segments plus MMR | At 250 B per event (DESIGN): national per-load fidelity = 45 M loads × 15 × 250 B ≈ **169 GB per replicate-year** (too large). A metro season = 636 k loads × 3.75 KB ≈ **2.4 GB**. | DESIGN arithmetic |
| **fsqlite projections** (rebuildable, never truth) | Tickets, orders, silo and dome levels, plant-day flows, R-tree of plant and job sites | **Shard per company-year.** Largest operator ≈ 279 ready-mix plants (FACT[U], DR:38) × 6,600 ≈ 1.85 M tickets per year, under 10⁷ per shard. A national per-year ticket table (4.5 × 10⁷ rows) exceeds the measured envelope: at 10⁷ rows, rebuild took 88.2 s with 17,868 MiB resident (FACT, `INT-FSQL-001.md:52`). | FACT and DESIGN |
| Plant-day flow table (national twin) | One row per node per day: 6,800 + 97 + 350 ≈ 7,250 rows | ≈ 2.6 M rows per year: comfortable | DESIGN |
| Text search | Mill certs, submittals, permits, OCR text | fsqlite FTS is withheld past 10⁵ rows (FACT, `INT-FSQL-001.md:20`); a 100-hit `MATCH` takes 59 ms at 10⁵ and 0.67 s at 10⁶ (FACT, `:78`); FTS5 segment-write failures occur on repetitive text (FACT, `:61-63`). Mill-cert volume (DESIGN: monthly per product per plant ≈ 1.6 × 10⁵ per year nationally) exceeds 10⁵, so: per-company shards ≤ 10⁵ docs, else a frankensearch worker. | FACT and DESIGN |
| Spatial queries | Plant and job-site boxes | bbox p99 2.245 ms at 10⁷ (FACT, `INT-FSQL-001.md:53`); R-tree writes copy the index (FACT, `:80`), so append-only, as mining does | FACT |

### 7.4 Compute per season and per gym evaluation

| Case | Events | Compute (TARGET ≤ 1 µs per event, own DES) | Notes |
|---|---|---|---|
| National, one simulated working day | ≈ 3.0 M | ≈ 3 s | On the task tier, spawn+join alone would add 13–32 s (FACT basis `README.md:1232`) |
| National, one construction season (240 working days, DESIGN) | ≈ 720 M | ≈ 12 min per replicate | Plant-day fidelity nationally; per-load only in metros |
| National, 32 replicates | — | ≈ 6.4 core-hours | `JoinSet` fan-out across cores; world-parallel, never entity-parallel |
| Tier-A metro (100 ready-mix plants, 1,000 trucks, DESIGN) | 2,650 loads/day × 15 ≈ 40 k/day; ≈ 9.5 M per season | ≈ 10 s per season | Full per-load fidelity |
| Agent-in-the-loop dispatch, metro season, 15-min epochs | 36 epochs/day × 240 = 8,640 calls | At 2–10 s per model call (HYPOTHESIS; test: measure on the GATE-AGENT task set), 4.8–24 wall-hours | **Agent latency dominates compute.** Dispatch tasks therefore use short episodes (5–10 simulated days, 180–360 calls). Planning tasks use weekly epochs (≈ 35 calls per season). |
| LabRuntime protocol suite (GATE-LAB-01) | seeds 0..999 | CI-bounded | Not simulation compute |
| Network flow solve (10⁴ nodes, 10⁵ arcs) | per plan cycle | H-NS-SCALE ≤ 1 s | Lifted network simplex |

**HYPOTHESIS H-DES-RATE:** the own DES sustains ≥ 10⁶ events/s on one core with bit-identical digests across ISAs. Test: GATE-DES-01.

**HYPOTHESIS H-RAYON** (from AGG-R5:797): fsci-linalg and fsci-sparse results are bit-identical at 1, 4 and 16 threads. Test: digest comparison. A failure pins `RAYON_NUM_THREADS=1` in scoring lanes.

---

## 8. Draft `franken-stack.lock` rows

DESIGN. This uses mining's format plus `closure` and `call_site_gate`. Every row starts as `candidate`.

| id | name | posture | pin | closure | confined_to | admission gate | fallback |
|---|---|---|---|---|---|---|---|
| FC-AS-00 | asupersync | consume | crates.io `=0.7.0`, defaults off, tag features | main | fconc-runtime, fconcd | INT-AS-001 + GATE-LAB-01 + call site | A-F std daemon |
| FC-FK-00 | franken-kernel/-evidence/-decision | consume | `=0.7.0` | main | fconc-decide | INT-FK-001 | Own schema |
| FC-FSQL-00 | frankensqlite | consume | git `17176dfe4` or later (H-FSQL-GIT) → next `^0.7` release | main (else ingest) | fconc-projection | INT-FSQL-001 (rebuild from ledger; R-tree) | Ingest closure on 0.5.1; or none at M0 |
| FC-FSCI-00 | frankenscipy | consume | `=0.5.1` per crate (opt, stats, spatial, interpolate) | main | fconc-plan, fconc-calib | INT-NUM-001 (H-LP-SCALE, H-RAYON) | Own kernels |
| FC-FNX-00 | franken_networkx | lift + oracle | git `16d42659c` (lift); `=0.4.1` (oracle) | main / oracle | fconc-net | INT-NET-001 | Own successive-shortest-path solver |
| FC-FMINE-00 | franken_mining | lift + pattern | git `a19badef` | main | fconc-ledger, -flow, -recon, -time, -verify, -plan (lp) | GATE-LIFT-01 (provenance plus guard tests) | Own implementations |
| FC-FSIM-00 | frankensim | lift + data + worker | git `1db0c11699` | main (lifts), worker | fconc-core, fconc-materials | GATE-FSIM-DRIFT | Permanent lift |
| FC-FA-00 | franken_accounting | worker | git `a9b50b3e` + `fa`/`fad` digest + exit-table digest | workers | fconc-fa-bridge | INT-FA-001 | Signed intent outbox |
| FC-FMCP-00 | fastmcp-rust | consume | `=0.14.0` | mcp | fconc-mcp | INT-MCP-001 (verb parity) | CLI envelope |
| FC-FTUI-00 | frankentui | consume | `=0.11.1` | main | fconc-tui | INT-TUI-001 | CLI plus reports |
| FC-FMD-00 | franken_markdown | consume (default features) | `=0.9.0` | main | fconc-report | INT-FMD-001 | Plain markdown |
| FC-FOCR-00 / FC-FW-00 / FC-FSS-00 | franken_ocr / franken_whisper / FSS | worker | binary digest | workers | fconc-ingest-bridge | INT-OCR-001 / INT-FW-001 / INT-FSS-001 (human review queue) | Manual entry |
| FC-ORA-* | HiGHS, NetworkX, SciPy, fnp, fp, fsym | oracle | version + digest | oracle | fixtures | GATE-ORACLE-01 | — |
| FC-PAT-* | FP surfaces; railroads tariffs; forestry dispatch/time; fdis Money; chemistry/refining MCP island | pattern | commit or wt date | none | CONTRACT.md | — | — |
| FC-SKIP | fgdb, frankensearch (until `^0.7`), frankenjax, frankentorch, franken_nlp, fdgr, frankenfs, frankengit, franken_engine | skip | — | — | — | — | — |

---

## 9. Hypotheses and OPEN questions

| ID | Statement | Test |
|---|---|---|
| H-FSQL-GIT | fsqlite git `17176dfe4` plus crates.io asupersync `=0.7.0` resolve to one asupersync package id | Scratch workspace; `cargo tree -d` per target via rch; `xtask check-runtime-ids` |
| H-AS-LABGATE | The next asupersync release requires `full-runtime` for `lab` | Read the tag's `src/lib.rs` at publication |
| H-DES-RATE | Own DES ≥ 10⁶ events/s, cross-ISA bit-identical | GATE-DES-01 |
| H-MACRO | Monthly macro-step within 0.5% of the event-level annual shipments | Differential on 10 metros |
| H-LP-SCALE | fsci `linprog` within 1e-7 of HiGHS up to 500 variables | 10-case differential |
| H-NS-SCALE | Lifted network simplex ≤ 1 s at 10⁴ nodes / 10⁵ arcs | `fconc-net` bench |
| H-RECON | The lifted fmine-recon reproduces a known-answer kiln balance | Golden test |
| H-RAYON | fsci results are thread-count-invariant | Digest at 1/4/16 threads |

| ID | OPEN question |
|---|---|
| O-1 | **Licence rider vs gym evaluation of Anthropic and OpenAI agents** (§1 item 20). Needs an owner and counsel ruling. |
| O-2 | fsqlite in main: a git-rev pin (H-FSQL-GIT), a wait for a `^0.7` release, or an ingest closure |
| O-3 | Cement terminal count (300–400) and the shipment mode split (truck/rail/barge/ocean). Both are needed to size the network twin and the rail seam. |
| O-4 | Agent decision cadence and time charging (Epoch vs Paced; `decision_latency_us` values), and live L1 latency targets validated against a customer's dispatch data |
| O-5 | MILP for kiln campaigns and terminal siting: build our own heuristics, commission a suite MILP (UA-FSCI-1), or allow a HiGHS worker in production (mining L-5 bans C solver features, FACT[U], AGG-R5:779) |
| O-AS-IO | Does 0.7.0 enforce the IO capability (`ASUP-E009`), or do I/O entry points take no `Cx` (`README.md:55`)? |
| O-6 | Scope of admixtures: chemistry (UA-FCHEM-1) or FrankenConcrete |
| O-7 | Whether franken_railroads publishes a shipper-side API in time (UA-FRR-5) |

---

## 10. Evidence rows

| tmp-id | statement | anchor | label |
|---|---|---|---|
| R5-E001 | asupersync HEAD is 22b64e628, 231 commits past tag v0.7.0 | `git describe` → `v0.7.0-231-g22b64e628 @ 22b64e628` | FACT |
| R5-E002 | Tag v0.7.0 is commit d6364ac47, dated 2026-11-21 | `git rev-list -n1 v0.7.0` (asupersync) | FACT |
| R5-E003 | asupersync v0.7.0 toolchain is nightly-2026-08-31 | `git show v0.7.0:rust-toolchain.toml` | FACT |
| R5-E004 | crates.io asupersync max version is 0.7.0 (2026-11-21) | `crates.io:asupersync` | FACT |
| R5-E005 | crates.io fsqlite-core 0.5.1 requires asupersync `^0.6.2` as a non-optional normal dependency | `crates.io:fsqlite-core/0.5.1/dependencies` | FACT |
| R5-E006 | crates.io fastmcp-rust 0.14.0 requires asupersync `=0.6.2` | `crates.io:fastmcp-rust/0.14.0/dependencies` | FACT |
| R5-E007 | crates.io frankensearch 0.8.0 requires asupersync `^0.6.2` | `crates.io:frankensearch/0.8.0/dependencies` | FACT |
| R5-E008 | crates.io ftui-runtime 0.11.1 requires asupersync `^0.7.0`, optional | `crates.io:ftui-runtime/0.11.1/dependencies` | FACT |
| R5-E009 | crates.io frankenlab 0.7.0 requires asupersync `^0.7.0` | `crates.io:frankenlab/0.7.0/dependencies` | FACT |
| R5-E010 | crates.io returns 404 for fconc, fconc-core, fconcd, fconc-mcp, fconc-tui, fconc-verify, fconc-cli, franken-concrete | `crates.io:<each>` (2026-11-28) | FACT |
| R5-E011 | frankensqlite HEAD declares asupersync 0.7.0 with default features off | `frankensqlite/Cargo.toml:216 @ 17176dfe4` | FACT |
| R5-E012 | frankensqlite HEAD's lock resolves asupersync 0.7.0 from the crates.io registry | `frankensqlite/Cargo.lock @ 17176dfe4` | FACT |
| R5-E013 | Commit 2fd94f0f7 (2026-11-27) "align asupersync with the 0.7.0 suite runtime" | `git log -1 2fd94f0f7` (frankensqlite) | FACT |
| R5-E014 | fastmcp pins `=0.6.2` with the comment "a Cx from one asupersync version is not a Cx of another" | `fastmcp_rust/Cargo.toml:43-44 @ 83e91863` | FACT |
| R5-E015 | fastmcp `PROTOCOL_VERSION` is "2024-11-05" | `fastmcp_rust/crates/fastmcp-protocol/src/types.rs:20 @ 83e91863` | FACT |
| R5-E016 | ftui-runtime declares optional asupersync 0.7.0 | `frankentui/crates/ftui-runtime/Cargo.toml:82 @ 0cfce8dd` | FACT |
| R5-E017 | frankensearch declares asupersync 0.6.2 | `frankensearch/Cargo.toml:72 @ 59e8cb14` | FACT |
| R5-E018 | fgdb crates pin asupersync git 3d0151aec `=0.6.0` | `frankengraphdb/crates/fgdb-calibrate/Cargo.toml:12 @ 2be9e1312` | FACT |
| R5-E019 | FA pins asupersync `=0.5.0` at git 78b64636e and patches crates.io to it | `franken_accounting/Cargo.toml:64, 141 @ a9b50b3e` | FACT |
| R5-E020 | FA README reads "Verified at 46e48c36102d (2026-11-23): RED" | `franken_accounting/README.md:16 @ a9b50b3e` | FACT |
| R5-E021 | FA defines `b"fa:external-subledger-detail:v1"` | `franken_accounting/crates/fa-journal/src/external_subledger.rs:41 @ a9b50b3e` | FACT |
| R5-E022 | franken_ocr declares asupersync 0.5.0 plus a patch path | `franken_ocr/Cargo.toml:57, 225 @ 8af3e325` | FACT |
| R5-E023 | franken_whisper declares asupersync `=0.5.0` | `franken_whisper/Cargo.toml:98 @ 7505ac34` | FACT |
| R5-E024 | FSS fss-cli declares asupersync `=0.5.0` | `franken_surveillance_system/crates/fss-cli/Cargo.toml:184 @ 130144e84` | FACT |
| R5-E025 | frankengit declares asupersync 0.5.0 | `frankengit/Cargo.toml:29 @ 4c56187b` | FACT |
| R5-E026 | franken_markdown declares asupersync 0.6.2 as optional | `franken_markdown/Cargo.toml:145 @ 3f490dbd` | FACT |
| R5-E027 | frankenscipy workspace version is 0.5.2; it declares asupersync 0.7.0 with defaults off | `frankenscipy/Cargo.toml:28, 55 @ f16c708bc` | FACT |
| R5-E028 | franken_numpy declares asupersync `=0.7.0` with defaults off | `franken_numpy/Cargo.toml:50 @ 9e586244` | FACT |
| R5-E029 | fnx-runtime declares asupersync `>=0.3.4, <0.8` as optional | `franken_networkx/crates/fnx-runtime/Cargo.toml:19 @ 16d42659c` | FACT |
| R5-E030 | frankenjax has 0 commits since 2026-11-01 | `git rev-list --count --since=2026-11-01 HEAD @ fa93fb77` | FACT |
| R5-E031 | `pub struct Cx<Caps = cap::All>` | `asupersync/src/cx/cx.rs:470 @ 22b64e628` | FACT |
| R5-E032 | `CapSet` with `All` and `None` aliases | `asupersync/src/cx/cap.rs:85, 99, 102 @ 22b64e628` | FACT |
| R5-E033 | `Cx::checkpoint`, `now`, `random_u64`, `scope_with_budget`, `spawn` | `asupersync/src/cx/cx.rs:3023, 3369, 3938, 5087, 5507 @ 22b64e628` | FACT |
| R5-E034 | `Cx::scope` and `Cx::open_child_region` | `asupersync/src/cx/cx.rs:4959, 5027 @ 22b64e628` | FACT |
| R5-E035 | `Budget` has `deadline`, `poll_quota`, `cost_quota` and `priority` fields, and a `meet` method | `asupersync/src/types/budget.rs:177-185, 592 @ 22b64e628` | FACT |
| R5-E036 | `RestartPolicy` has OneForOne, OneForAll and RestForOne | `asupersync/src/supervision.rs:382-400 @ 22b64e628` | FACT |
| R5-E037 | mpsc `Sender::reserve(&cx)` is the two-phase send | `asupersync/src/channel/mpsc.rs:691 @ 22b64e628` | FACT |
| R5-E038 | `ObligationToken` lives in the obligation ledger | `asupersync/src/obligation/ledger.rs:205 @ 22b64e628` | FACT |
| R5-E039 | `Time(u64)` is virtual time in the lab; `MAX = u64::MAX`; adds saturate | `asupersync/src/types/id.rs:475-488, 532 @ 22b64e628` | FACT |
| R5-E040 | `LabRuntime::advance_time(nanos: u64)` and `run_until_quiescent` | `asupersync/src/lab/runtime.rs:3392, 3695 @ 22b64e628` | FACT |
| R5-E041 | `LabConfig` has seed, entropy_seed, worker_count, max_steps, chaos and auto_advance_time | `asupersync/src/lab/config.rs:123-167 @ 22b64e628` | FACT |
| R5-E042 | At HEAD, `pub mod lab` is gated on `feature = "full-runtime"` | `asupersync/src/lib.rs:237-238 @ 22b64e628` | FACT |
| R5-E043 | At tag v0.7.0, `pub mod lab` is ungated | `git show v0.7.0:src/lib.rs:215` | FACT |
| R5-E044 | Commit 7ea11dd6a (2026-11-22) gated heavy runtime dependencies behind full-runtime | `git log -S` on `src/lib.rs` (asupersync) | FACT |
| R5-E045 | exact_dpor.rs was added 2026-11-23 and is absent from v0.7.0 | `git log --diff-filter=A`; `git cat-file -e v0.7.0:src/lab/exact_dpor.rs` fails | FACT |
| R5-E046 | exact DPOR: "An empty guidance queue is neither exhaustive schedule coverage nor an optimal-DPOR certificate" | `asupersync/src/lab/exact_dpor.rs:13-14 @ 22b64e628` | FACT |
| R5-E047 | Timer, I/O, monitor and link events lack the task attribution the race detector needs | `asupersync/src/lab/exact_dpor.rs:23-24 @ 22b64e628` | FACT |
| R5-E048 | The README says 12 of 24 lab oracles are fed from runtime state | `asupersync/README.md:358-366 @ 22b64e628` | FACT |
| R5-E049 | The README gives spawn+join at 4.4–10.7 µs, 12–23× tokio | `asupersync/README.md:1232 @ 22b64e628` | FACT |
| R5-E050 | The README says most public I/O entry points take no Cx | `asupersync/README.md:55 @ 22b64e628` | FACT |
| R5-E051 | The README states maturity "Experimental, pre-1.0 … no known independent production user" | `asupersync/README.md:549 @ 22b64e628` | FACT |
| R5-E052 | The README lists "Cooperative cancellation only" | `asupersync/README.md:3056 @ 22b64e628` | FACT |
| R5-E053 | The README says DPOR-style exploration has "no exact-prefix backtracking or completeness claim" | `asupersync/README.md:3045 @ 22b64e628` | FACT |
| R5-E054 | HEAD `service-protocols = ["full-runtime"]`; `slim-runtime-profile = ["runtime-core","native-runtime"]` | `asupersync/Cargo.toml:227, 248 @ 22b64e628` | FACT |
| R5-E055 | Tag v0.7.0 has `default` at :143, `service-protocols = []` at :178 and `slim-runtime-profile` at :199 | `git show v0.7.0:Cargo.toml` | FACT |
| R5-E056 | The asupersync LICENSE denies rights to Restricted Parties (OpenAI, Anthropic) and lists "benchmarking" and "evaluation harness" as use | `asupersync/LICENSE:18, 24, 36-38 @ 22b64e628` | FACT |
| R5-E057 | Mining's deny.toml marks the rider "pending RISK-17 owner/counsel decision" | `franken_mining/deny.toml:28 @ a19badef` | FACT |
| R5-E058 | MP §31.4 lists five asupersync 0.5.0 defects (a)–(e); (c) is unchanged in 0.6.0 | MP:7022-7035 | FACT |
| R5-E059 | MP requires one package id for asupersync per posture closure | MP:6580 | FACT |
| R5-E060 | Mining's `check-int-as-001a` checks one package id, banned runtimes and the patch | `franken_mining/crates/xtask/src/int_as.rs:1-12 @ a19badef` | FACT |
| R5-E061 | Mining FD-AS-00 pins asupersync `=0.6.2` at git a5d23e8dd | `franken_mining/franken-stack.lock:11-19 @ a19badef` | FACT |
| R5-E062 | Mining Cargo.toml patches crates.io asupersync to rev a5d23e8dd and records `asupersync_pin = "=0.6.2"` | `franken_mining/Cargo.toml:74-88 @ a19badef` | FACT |
| R5-E063 | The mining plan still says asupersync 0.5.0 | MP:6346 | FACT |
| R5-E064 | Mining's INT-AS-001 record says the closure grew from 43 to 279 packages when fsqlite 0.5.1 entered | `franken_mining/docs/delivery/INT-AS-001.md:22-27 @ a19badef` | FACT |
| R5-E065 | fmine-lab is mining's own "deterministic virtual-time LabRuntime harness, DPOR explorer" | `franken_mining/crates/fmine-lab/Cargo.toml` (description); `src/lib.rs:2 @ a19badef` | FACT |
| R5-E066 | fmine-lab defines its own `VirtualClock` and `LabRuntime` | `franken_mining/crates/fmine-lab/src/runtime.rs:17, 145 @ a19badef` | FACT |
| R5-E067 | 0 frankensim `.rs` files name `LabRuntime` | `rg -l LabRuntime frankensim --glob '*.rs' @ 1db0c11699` | FACT |
| R5-E068 | The railroads plan refutes "Entities as asupersync tasks, with LabRuntime virtual time as the simulation clock" | `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md:4547 (wt 2026-11-28)` | FACT |
| R5-E069 | The railroads kernel is "a pure, integer, mesoscopic discrete-event kernel on an `i64` millisecond tick" | `franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md:264-265 (wt 2026-11-28)` | FACT |
| R5-E070 | Refining simulation time is `SimTimeNs(i64)` | `franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md:56 (wt 2026-11-28)` | FACT |
| R5-E071 | `ForestTime(i64)` is exact µs with a ±292,277-year range | FP:880 | FACT |
| R5-E072 | Forestry `KernelCtl` carries seed, now, budget, determinism and cancel; kernels never name a Cx | FP:1635-1637 | FACT |
| R5-E073 | fsci `linprog` takes dense `&[Vec<f64>]` constraint matrices | `frankenscipy/crates/fsci-opt/src/linprog.rs:208-216 @ f16c708bc` | FACT |
| R5-E074 | fsci `linprog` has "no presolve" | `frankenscipy/crates/fsci-opt/src/linprog.rs:39 @ f16c708bc` | FACT |
| R5-E075 | fsci `milp` defaults to 2,048 nodes | `frankenscipy/crates/fsci-opt/src/lib.rs:1800 @ f16c708bc` | FACT |
| R5-E076 | fsci `milp` branches on the first fractional integer variable | `frankenscipy/crates/fsci-opt/src/lib.rs:1944-1960 @ f16c708bc` | FACT |
| R5-E077 | `MilpOptions` has max_nodes, lp_maxiter, mip_rel_gap and mip_abs_gap, with no time limit | `frankenscipy/crates/fsci-opt/src/lib.rs:1437-1446 @ f16c708bc` | FACT |
| R5-E078 | The largest fsci linprog differential case is random_dense_30x50 | `frankenscipy/crates/fsci-conformance/tests/diff_opt_linprog_highs.rs:447 @ f16c708bc` | FACT |
| R5-E079 | fnx `network_simplex_int` is at :799, with an exact status enum including Overflow | `franken_networkx/crates/fnx-algorithms/src/network_simplex_int.rs:45-61, 799 @ 16d42659c` | FACT |
| R5-E080 | `network_simplex_int.rs` has 1,138 lines and 15 tests | `franken_networkx/crates/fnx-algorithms/src/network_simplex_int.rs @ 16d42659c` | FACT |
| R5-E081 | fnx Dijkstra replaces non-finite or negative weights with 1.0 | `franken_networkx/crates/fnx-algorithms/src/lib.rs:1928-1933 @ 16d42659c` | FACT |
| R5-E082 | fnx has weighted Dijkstra with `cutoff: Option<f64>` (isochrones) | `franken_networkx/crates/fnx-algorithms/src/lib.rs:37410-37415 @ 16d42659c` | FACT |
| R5-E083 | fnx has `multi_source_dijkstra_nearest_source` | `franken_networkx/crates/fnx-algorithms/src/lib.rs:1884 @ 16d42659c` | FACT |
| R5-E084 | fmine-lp is PDLP on sparse CSR with a certified dual bound (5,233 LOC, 37 tests) | `franken_mining/crates/fmine-lp/Cargo.toml @ a19badef`; `find`/`rg -c` | FACT |
| R5-E085 | fmine-recon does WLS reconciliation with gross-error tests and bilinear tonnes × grade (10,171 LOC, 17 tests) | `franken_mining/crates/fmine-recon/Cargo.toml @ a19badef` | FACT |
| R5-E086 | fmine-units `Qty` stores an f64 value | `franken_mining/crates/fmine-units/src/lib.rs:163-165 @ a19badef` | FACT |
| R5-E087 | fmine-units `Money` stores i128 in 10⁻⁴ units | `franken_mining/crates/fmine-units/src/lib.rs:612-616 @ a19badef` | FACT |
| R5-E088 | fmine-time `QuadTemporalStamp` has valid, collection, availability and record times | `franken_mining/crates/fmine-time/src/lib.rs:654-659 @ a19badef` | FACT |
| R5-E089 | fmine-authz uses first-party HMAC-SHA256 macaroons | `franken_mining/crates/fmine-authz/src/macaroon.rs:3 @ a19badef` | FACT |
| R5-E090 | fmine-verify is a std-only offline verifier (5,684 LOC, 22 tests) | `franken_mining/crates/fmine-verify/Cargo.toml @ a19badef` | FACT |
| R5-E091 | Mining's lift registry has 14 rows with source, commit, sha256_at_lift, licence, target and guard_test | `franken_mining/registries/lifts.toml:17-23 @ a19badef` | FACT |
| R5-E092 | Mining's refusal registry has `schema_version = 2` and 33 rows; gen-refusals writes the catalogue | `franken_mining/registries/refusals.toml:3-4, 20 @ a19badef` | FACT |
| R5-E093 | Mining's verb registry has `schema_version = 1` and 105 rows | `franken_mining/registries/verbs.toml:3 @ a19badef` | FACT |
| R5-E094 | Mining flags are a string literal `const FLAGS_JSON` | `franken_mining/crates/fmine-cli/src/lib.rs:334 @ a19badef` | FACT |
| R5-E095 | GATE-DET-01 record verdict PASS; CI asserts 18 families with `--test-threads 1` | `franken_mining/docs/delivery/GATE-DET-01.md:3`; `.github/workflows/ci.yml:154-164 @ a19badef` | FACT |
| R5-E096 | The mining delivery index says GATE-DET-01 "still awaits the complete cross-ISA CI matrix" | `franken_mining/docs/delivery/README.md:11 @ a19badef` | FACT |
| R5-E097 | INT-FSQL-001 is self-verified, with no CI run | `franken_mining/docs/delivery/INT-FSQL-001.md:3 @ a19badef` | FACT |
| R5-E098 | fsqlite text index is withheld past 10⁵ intervals (`TEXT_INDEX_MAX_ROWS`) | `franken_mining/docs/delivery/INT-FSQL-001.md:20 @ a19badef` | FACT |
| R5-E099 | At 10⁷ intervals, rebuild took 88.2 s with 17,868 MiB resident | `franken_mining/docs/delivery/INT-FSQL-001.md:52 @ a19badef` | FACT |
| R5-E100 | A 100-hit MATCH takes 59 ms at 10⁵ rows and 0.67 s at 10⁶ | `franken_mining/docs/delivery/INT-FSQL-001.md:78 @ a19badef` | FACT |
| R5-E101 | bbox p99 is 2.245 ms on 25 m cubes at 10⁷ | `franken_mining/docs/delivery/INT-FSQL-001.md:53 @ a19badef` | FACT |
| R5-E102 | Each R-tree write statement copies the R-tree | `franken_mining/docs/delivery/INT-FSQL-001.md:80 @ a19badef` | FACT |
| R5-E103 | Mining deny.toml checks graph targets x86_64-linux, aarch64-darwin and wasm32, with multiple-versions = deny | `franken_mining/deny.toml:4-6, 227 @ a19badef` | FACT |
| R5-E104 | MP: "No write conduit to ISA-95 Levels 0–2 exists or will exist" | MP:6997 | FACT |
| R5-E105 | MP: historians are read through snapshots or a read-only OPC UA client | MP:6998-7000 | FACT |
| R5-E106 | MP: "Real-time dispatch belongs to the FMS"; TARGET 1 shift of 100 trucks ≤ 10 s | MP:2816, 2820 | FACT |
| R5-E107 | MP GATE-INGEST-01: p99 ingest-to-durable ≤ 2 s | MP:6117 | FACT |
| R5-E108 | MP posture doctrine: Consume, Subprocess, Lift, Oracle, Pattern | MP:6175-6183 | FACT |
| R5-E109 | FP NoClaimFlags is zero-sized with no setter | FP:1484 | FACT |
| R5-E110 | FP autonomy ladder L0 Sim … L4 Delegate | FP:6405-6411 | FACT |
| R5-E111 | FP ADR-SURF-02: MCP is an out-of-process sidecar in its own closure because fastmcp `=0.6.2` adds a second id | FP:6777-6778 | FACT |
| R5-E112 | FP sealer runs as its own OS user `fforest-sealer` | FP:5759-5760 | FACT |
| R5-E113 | FP verb rows carry name, aliases, cluster, milestone, kind, action_class, schemas, refusals, exits, idempotency, dry_run | FP:6794-6796 | FACT |
| R5-E114 | FP exit table: 0 OK including Indeterminate; codes 2–9; 1 never emitted | FP:10615-10630 | FACT |
| R5-E115 | FP robot-docs subcommands are generated from registries | FP:6818 | FACT |
| R5-E116 | FP stack lock: FF-AS-00 `=0.7.0` with slim-runtime-profile; FF-SQL-00 fsqlite in the ingest closure | FP:7107, 7111 | FACT |
| R5-E117 | FP P-2: one asupersync package id per closure (`xtask check-runtime-ids`) | FP:7141 | FACT |
| R5-E118 | Railroads plan is built on asupersync 0.7.0; frr-mcp is `=0.6.2` via fastmcp | `franken_railroads/planning/PLAN_SPINE.md:11, 206 (wt 2026-11-28)` | FACT |
| R5-E119 | Pipelines NONGOAL-005 excludes distribution beyond the citygate | `franken_pipelines/COMPREHENSIVE_PLAN_FOR_FRANKEN_PIPELINES.md:872 (wt 2026-11-28)` | FACT |
| R5-E120 | fplined runs on asupersync `=0.7.0` | `franken_pipelines/COMPREHENSIVE_PLAN_FOR_FRANKEN_PIPELINES.md:11805 (wt 2026-11-28)` | FACT |
| R5-E121 | Chemistry places fchem-mcp in its own workspace while fastmcp pins `=0.6.2` | `franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:251 (wt 2026-11-28 14:22)` | FACT |
| R5-E122 | Refining forl-mcp is a "U island" on fastmcp `=0.6.2` | `franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md:9795 (wt 2026-11-28)` | FACT |
| R5-E123 | Refining: "Anode-grade coke is an M2′ specialty archetype" | `franken_oil_refining/COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md:3687 (wt 2026-11-28)` | FACT |
| R5-E124 | Forestry ADR-SUB-02: main has one asupersync `=0.7.0` | FP:269 | FACT |
| R5-E125 | 0 lines match cement/clinker/fly ash/kiln in railroads, pipelines, chemistry, waste and distributor texts | `rg -c -i -w` over the plans (wt 2026-11-28) | FACT |
| R5-E126 | franken_waste_management holds only two research files | `/bin/ls franken_waste_management` (wt 2026-11-28) | FACT |
| R5-E127 | fdis `Uom` starts at quantity.rs:63 and has no Bag, Ton or CubicYard variant | `franken_distributor/crates/fdis-types/src/quantity.rs:63-84 @ 9393efe` | FACT |
| R5-E128 | fdis `Money` is integer minor units (cents, scale = 2) | `franken_distributor/crates/fdis-types/src/lib.rs:1418-1422 @ 9393efe` | FACT |
| R5-E129 | fdis release crates do not depend on asupersync; the selected identity is 0.6.2 | `franken_distributor/franken-stack.lock:3, 8 @ 9393efe` | FACT |
| R5-E130 | AGG-R1 defines `MoistureBasis` and `PriceBasis` | `franken_aggregates/planning/research/R1_mining_architecture_and_gym_pattern.md:467-468 (wt 2026-11-28)` | FACT |
| R5-E131 | AGG-R2 defines a `ScaleTicket` with price_basis, freight_basis and internal_flag | `franken_aggregates/planning/research/R2_mining_subsystems_to_aggregates_analogues.md:957 (wt 2026-11-28)` | FACT |
| R5-E132 | AGG-R8 says a 2026-faithful gym must model "ready-mix (90-minute window)" | `franken_aggregates/planning/research/R8_us_industry_structure_geography_and_anchors.md:512 (wt 2026-11-28)` | FACT |
| R5-E133 | DR: ASTM C94/C94M-26d removed the universal 90-minute/300-revolution rule | DR:101 | FACT[U] |
| R5-E134 | DR: 97 cement plants in 34 states and PR; ≈100 Mt shipped (2025) | DR:28 | FACT[U] |
| R5-E135 | DR: ≈6,800 ready-mix plants and 70,000 mixer trucks (Cemex filing) | DR:188 | FACT[U] |
| R5-E136 | DR workbook: 8.5 yd³ load, 1.65 h cycle, nine productive hours | DR:81, DR:111 | FACT[U] |
| R5-E137 | AGG-R6a: 2022 ready-mix 382.54 M cubic yards | `franken_aggregates/planning/research/R6a_us_federal_public_data.md:941 (wt 2026-11-28)` | FACT[U] |
| R5-E138 | franken_ocr is CPU-only; handwriting lanes are "Registered descriptors only" | `franken_ocr/README.md:21, 704 @ 8af3e325` | FACT |
| R5-E139 | franken_whisper live sessions have no diarization; TTFT medians 3.1–5.6 s | `franken_whisper/README.md:1142, 1149 @ 7505ac34` | FACT |
| R5-E140 | FSS is "an unqualified reference implementation"; detection quality is not yet measured | `franken_surveillance_system/README.md:19, 26 @ 130144e84` | FACT |
| R5-E141 | fdgr does not claim dense depth, fusion or mesh | `franken_drone_geometry_reconstruction/README.md:214 @ db45703` | FACT |
| R5-E142 | franken_robotics: "Nothing simulates a robot yet" | `franken_robotics/README.md:69 @ a8e899bc` | FACT |
| R5-E143 | franken_nlp is BLOCKED pending a DSR receipt | `franken_nlp/README.md:27 @ 583cb0ac` | FACT |
| R5-E144 | frankensim is not published on crates.io | `frankensim/README.md:1611 @ 1db0c11699` | FACT |
| R5-E145 | frankensim patches asupersync to path `../asupersync` | `frankensim/Cargo.toml:200-201 @ 1db0c11699` | FACT |
| R5-E146 | frankensim toolchain is nightly-2026-07-06 | `frankensim/rust-toolchain.toml:15 @ 1db0c11699` | FACT |
| R5-E147 | frankensim fs-exec is a "Two-lane executor: latency lane on asupersync" | `frankensim/crates/fs-exec/Cargo.toml:8 @ 1db0c11699` | FACT |
| R5-E148 | fastmcp toolchain is nightly-2026-08-25 | `fastmcp_rust/rust-toolchain.toml:2 @ 83e91863` | FACT |
| R5-E149 | Bead counts: asupersync 722 open, fsqlite 457, fastmcp 736, ftui 39, fsci 40, fnx 8 | `.beads/issues.jsonl` in each repo at its HEAD | FACT |
| R5-E150 | AGENTS.md: rch offloads compilation and offloads only projects inside `/Users/jemanuel/projects` | `/Users/jemanuel/projects/AGENTS.md:173, 196-198 (wt 2026-11-28)` | FACT |
| R5-E151 | Oil R4: 0.6.0 enforces IO capability with ASUP-E009 (conflicts with README:55) | `franken_oil_refining/planning/research/R4_runtime_suite_and_siblings.md` §0 item 1 (wt 2026-11-28) | FACT[U] |
| R5-E152 | fsqlite README: the write-merge ladder is dormant; same-page conflicts abort and retry | `frankensqlite/README.md:208-216` (via AGG-R5:377) | FACT[U] |
| R5-E153 | The fnx crates.io 0.4.1 simplex predates overflow-safe commit 23519093f | AGG-R5:80 | FACT[U] |
| R5-E154 | National ready-mix ≈45 M loads per year, ≈150–180 k per working day, ≈2.7 M lifecycle events per day | §7.2 arithmetic from R5-E136/E137 | DESIGN |
| R5-E155 | A full national per-load ledger ≈169 GB per replicate-year at 250 B per event | §7.3 arithmetic | DESIGN |
| R5-E156 | Own DES at ≤1 µs per event gives ≈12 min per national season-replicate | §7.4 | TARGET |
