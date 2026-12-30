## 30. Postures, closures, pins, one runtime id, agent provenance

### 30.1 What it owns and the decisions it serves

- **Owns.** The posture of every suite dependency; the closure topology; the pin policy and
  `franken-stack.lock`; the one-runtime-id rule; the `KernelCtl` boundary between kernels and the runtime; the
  agent-provenance record stamped into every receipt (§30.7). Also the four qualification closures (production,
  test, lab, release) and their exact commands, the reviewed transitive-closure allowlist
  `registries/closure.toml` (FMT-CLOSURE-1), and the DSR release and qualification contract (ADR-SUB-13)
  (GPR A10, A11, A15; IR-23).
- **Decisions served.**
  - What "built on asupersync and the franken suite" means in code (ADR-SUB-06; MOR C004, C008).
  - Which pin moves are allowed, and never during a confirmation campaign.
  - Which packages, features and toolchains each closure may contain, and who may publish a qualified artifact.
- **Base facts.**
  - FACT: the suite resolves five asupersync identities. 0.7.0 (frankensqlite HEAD, frankenscipy, the fnx range,
    frankensim's working-tree lock); 0.6.2 (fastmcp-rust 0.14.0, crates.io fsqlite 0.5.1, franken_mining);
    0.5.0 (franken_accounting, franken_ocr, franken_whisper); unreleased HEAD reached by frankensim's path; and
    the separate `franken_kernel::Cx` type (E193, E130, `asupersync/franken_kernel/src/lib.rs:528`).
  - FACT (MOR C008, VERIFIED): with main on 0.7.0, "fastmcp-rust 0.14.0, crates.io fsqlite 0.5.1 and FA each
    force a second package id. So MCP needs its own closure or process, and FA must run out of process, unless
    upstream pins move."
  - FACT (MOR C009, VERIFIED): no frankensim crate is on crates.io; fs-qty needs `generic_const_exprs` on
    `nightly-2026-07-06`; manifests use `../../../` sibling paths; its three asupersync records disagree.
  - FACT (owner, 2026-11-28): asupersync and the rest of the franken suite are the owner's own projects. The owner
    is the licensor, so the rider in the suite's LICENSE text (MOR C005) places no condition on this program (IR-13).
  - FACT (local cargo registry, read 2026-11-28): serde_json 1.0.154's manifest has the normal dependencies
    itoa 1.0, memchr 2 (defaults off), serde_core 1.0.220 (defaults off) and zmij 1.0, plus optional indexmap and
    foldhash behind `preserve_order`. serde 1.0.229 depends on serde_core `=1.0.229`; with `derive` it adds
    serde_derive, whose host-only proc-macro closure is proc-macro2, quote, syn 3 and unicode-ident
    (`serde_json-1.0.154`, `serde-1.0.229`, `serde_derive-1.0.229`, `proc-macro2-1.0.107` and `syn-3.0.9`
    `Cargo.toml`). A literal `{serde, serde_json}` allowlist therefore admits no real serde_json build (GPR A10).
  - FACT (working tree, 2026-11-28; GPR A11 read the same at v0.7.0): `asupersync/frankenlab/Cargo.toml` declares
    one `[[bin]]` (`src/main.rs`; there is no `[lib]`). It depends on `asupersync = { version = "0.7.0", path =
    "..", features = ["test-internals", "scenario-files"] }` without `default-features = false`, and the default
    list (`Cargo.toml:143`) includes `nightly-outcome-try`. Both selected features reach `full-runtime`
    (`test-internals` `:264` through `service-protocols` `:227`; `scenario-files` `:332`). At HEAD `build.rs:63-80`
    probes the compiler and drops the `Try` impls on stable with a warning; whether the tag has that probe is FACT[U].
  - FACT (DSR working tree, 2026-11-28; GPR A15 read it at `e8c45e1f`): `repos.d/<tool>.yaml` "is the build
    authority" (`build_cmd`, `targets`, `target_triples`, `artifact_naming`, `release_contract`). `repos.yaml` "is
    the registry", and its quality gates hold `required_checks`. "`dsr repos validate` fails on divergence", and
    "Required checks still run with `--skip-checks`; `--dry-run` records the exact programs without executing
    them" (`README.md:2030-2072`). Every run keeps the SHA-256 of its exact `repos.d` bytes (`:872-886`), and
    releases carry Minisign signatures and syft SBOMs (`:41`). The README calls DSR "Fallback release
    infrastructure for when GitHub Actions is throttled" and lists "You don't use GitHub Actions" under "When dsr
    might not be ideal" (`:9`, `:109-112`). FC uses only its native `build_cmd` path (ADR-SUB-13; OPEN-DSR-NATIVE).

**Pins re-verified at HEAD on 2026-11-28 (read-only `git`, `sed`, `rg`, `shasum`).**

- **asupersync `76ad00d6d`** (v0.7.0-248; B1 read -240). No tag past `v0.7.0`; the tag is `d6364ac476b5`.
  - Tag `Cargo.toml`: `default` at `:143` lists `proc-macros`, `nightly-outcome-try`, `runtime-core`,
    `native-runtime`, `process`, `service-protocols`; `nightly-outcome-try = []` `:149`;
    `slim-runtime-profile` `:199`; `sqlite` `:336`; `kafka` `:354`; the string `full-runtime` occurs 0 times.
  - Tag `src/lib.rs:215`: `pub mod lab;` ungated. HEAD `src/lib.rs:237-238`: gated by `full-runtime`.
  - `git cat-file -e v0.7.0:src/lab/exact_dpor.rs` fails: the module is not in the tag.
- **frankenscipy `620d9a77e`** (moved). `crates/fsci-linalg/src/lib.rs:1` is still `#![feature(portable_simd)]`.
- **frankensim `32190942d`** (+3 commits past `09fa00f3`; none touches `AGENTS.md`, `data/matdb`, `xtask`,
  `fs-matdb`, `fs-qty`, `fs-material` comminution or healing, `fs-exec` or the toolchain).
  - `AGENTS.md:262-265` holds the menu rule verbatim; it entered in `4c99070825` on 2026-11-09.
  - `rg '\tbounded\t' data/matdb/seed-v1`: 2 rows, both in `breath-woodwind-exhaled-coltman1966-nederveen1969/
    properties.tsv` (`:19`, `:24`); `xtask/src/matdb_pack.rs:2161` rejects any kind but unstated|absolute|relative.
  - `crates/fs-material/src/comminution.rs:68` `MINIMUM_PRODUCT_M = 70.0e-6`; refusal text at `:199-200`.
  - seed-v1 has 923 tracked entries and 873 pack directories, as in E147.
- **fastmcp_rust `83e918637`** (unchanged). `Cargo.toml:44` `asupersync = { version = "=0.6.2" }`;
  toolchain `nightly-2026-08-25`.
- **frankensqlite `5830c5f72`** (v0.5.1-650; B1 read -626). `Cargo.toml:218` registry `asupersync 0.7.0`,
  `default-features = false`; no `[patch]`.
- **franken_accounting `1a8b673b9`** (+2 past `a9b50b3e`). README:16 RED; `=0.5.0` at `Cargo.toml:64`; 13 units;
  the unrealized-profit gap at `crates/fa/src/consolidation.rs:206`; `registries/exit_codes.toml` present.
- **franken_mining `c21d06fe9`** (+34). `asupersync_pin = "=0.6.2"` now at `Cargo.toml:80`; the lifted sources
  are unchanged except one `fmine-verify` test file.
- **franken_networkx `dfc2aab08`.** `network_simplex_int.rs` is 1,138 lines, unchanged since `efbec544`.
- **LICENSE.** SHA-256 `32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509` at every HEAD above
  and at frankentui `48d7963b2`. franken_aggregates and franken_forestry have no root LICENSE file.

Every pin below names the commit it was read at. A HEAD move is a drift record, never a silent re-pin (P-8).

### 30.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Copy the sibling topology (H-B1-A) | SURVIVE, amended | the closure skeleton of §30.5 | ADJ §3 |
| Maximal consume of FrankenSim (H-B1-B) | KILL | fs-* never linked outside worker-fsim | C009; ADJ §3 |
| Copy mining: lift-only, runtime unused (H-B1-C) | KILL | `lifts.toml` row format kept as Pattern | E050–E051 |
| Closed std-only core + suite shell (H-B1-D) | SURVIVE, amended | core/shell split; sealer its own crate | ADJ §3 |
| DES on LabRuntime, one task per event | REJECT | LabRuntime for protocol tests only | C010; R5:95-104 |
| Main on `nightly-2026-08-31` | REJECT | main on stable 1.95 | ADJ §3; E103 |
| `ingest/` as fsqlite fallback only | REJECT | `ingest/` permanent from M0 | ADJ §3 |
| Gating gym runs by model family under the suite rider (R-04, A-07, A-08) | STRUCK | provenance only (§30.7) | IR-13 |
| frankenlab as a dev-dependency library of `fconc-labtests` | REJECT | pinned CLI in the lab closure | GPR A11 |
| A literal direct `{serde, serde_json}` allowlist | AMEND | reviewed, fully pinned transitive closure | GPR A10 |
| "Resolver 2 keeps dev features out of builds" as the separation | REJECT | four closures, exact commands | GPR A11 |
| GitHub Actions for CI or release | REJECT | DSR native `build_cmd` only (ADR-SUB-13) | GPR A15 |

### 30.3 Decisions

- **ADR-SUB-01: one asupersync identity in main, from the registry.** Main consumes crates.io asupersync `=0.7.0`
  (tag `d6364ac476b5`) with `default-features = false`, no `[patch]` and no path or git source. fsqlite requires
  "one Asupersync package version AND source" (`frankensqlite/Cargo.toml:211-217`), and a path checkout labelled
  0.7.0 is really an unreleased HEAD (E130). Source identity is the only way a version string means one `Cx`.
- **ADR-SUB-02: main on stable Rust 1.95, edition 2024.** asupersync builds on stable with its default features
  and its stable lane checks Rust 1.95.0; "The one nightly-only piece is `?` on `Outcome`, from the default
  `nightly-outcome-try` feature" (`asupersync/README.md:899-911` at HEAD; E103). frankensqlite and franken_mining
  crates carry zero `#![feature(` attributes (ADJ §8 receipt). fsci is the only nightly blocker and it is
  Oracle-only (`fsci-linalg/src/lib.rs:1`). Nightly is confined to the closures whose upstreams pin it.
- **ADR-SUB-03: features come from the tag, never HEAD.** The M0 feature list is read from
  `git show v0.7.0:Cargo.toml` and recorded in row FC-AS-00. Selected: `proc-macros` (the stable lane's minimal
  subset) and `process` (child-process support for workers). Banned in main: `nightly-outcome-try`,
  `slim-runtime-profile`, `sqlite`, `kafka`. The slim profile is banned because, by the tag's own comment,
  "Existing selections retain their surface unless another consumer in the same Cargo graph opts into this
  profile" (`v0.7.0:Cargo.toml:196-197`): selecting it anywhere in main shrinks what fsqlite sees.
- **ADR-SUB-04: `lab` is dev-only, and frankenlab is never a Cargo dependency** (GPR A11; IR-23). Only the dev
  crate `fconc-labtests` names `asupersync::lab`. It takes registry asupersync `=0.7.0` with
  `default-features = false` and main's two features; at the tag `pub mod lab;` is ungated (`src/lib.rs:215`), so
  it needs nothing more, and the use ban is enforced by `xtask check-stack-use`. After a pin move where `lab`
  needs `full-runtime` (HEAD `src/lib.rs:237-238`), `fconc-labtests` adds exactly that feature as a reviewed
  test-closure row (FMT-CLOSURE-1). frankenlab is bin-only and keeps asupersync's defaults (§30.1). It runs only as
  a pinned external CLI in the lab closure (§30.5), on Cx-free scenario and trace files that `fconc-labtests`
  exports. FACT[U] (GPR A11, Cargo resolver documentation): resolver 2 activates dev-dependency features whenever
  a target that needs them is built (tests, examples, benches, `--all-targets`), and features unify across every
  workspace member selected in one invocation. So `cargo test --workspace` builds every main crate against the
  union, and only per-closure qualification (ADR-SUB-11) keeps the closures apart.
- **ADR-SUB-05: no exact-DPOR claim from 0.7.0.** `src/lab/exact_dpor.rs` is not in the tag (E108), and the
  tagged explorer "is not certified DPOR coverage of every reachable equivalence class" (E110). Lab evidence is
  stated as seed-sweep determinism over registered seeds with the oracles a `LabRuntime` report feeds: 12 of 24
  (E110). Never "all interleavings".
- **ADR-SUB-06: "built on asupersync" means a real call path.** The admission witness is option (b) of MOR C004:
  at least one non-test `asupersync::Cx` call site reached by a normal command (`fconc doctor`), the aggregates
  sibling's INT-AS-001 rule. Option (a), transitive linkage only, is what mining shipped and is rejected
  (E050–E051). Option (c), the DES on LabRuntime, is rejected: one spawn+join per event costs 4.4–10.7 s per
  10⁶ events (MOR C010, VERIFIED, measured 1,837 commits before the tag). This is what the brief asks for, so
  OPEN-AS-MEANING is closed.
- **ADR-SUB-07: kernels never see a `Cx`.** Kernels take a std-only `KernelCtl` (§30.6). A `Cx` is never
  serialized, never stored in a `fconc-wire` type, never passed to a core crate, never crosses a process.
- **ADR-SUB-08: `ingest/` is a permanent closure.** `fconc-mirror` and `fconc-ingest` run under a non-agent OS
  account that holds operator API keys and parses untrusted downloads behind the per-operation `SourceRights`
  and `LicenceObligations` screen (§33, ADR-DATA-02; the tiers T1–T4 are only a summary column). The closure
  exists for trust and keys, so it stays even if fsqlite joins main (ADJ §3).
- **ADR-SUB-09: fsqlite enters main only by H-FSQL-GIT.** `fconc-projection` consumes frankensqlite at git
  `5a171382` with registry asupersync `=0.7.0`, if one scratch build shows one package id. Otherwise
  KILL-FSQL-MAIN moves projections to the ingest workspace on crates.io `fsqlite =0.5.1` (asupersync 0.6.2), and
  main keeps no fsqlite edge. The CAS ledger stays the authority either way; projections are rebuildable.
- **ADR-SUB-10: no model-family gate.** The suite is the owner's (IR-13). The runner's and every author's
  `AgentProvenance` is recorded on each receipt so results compare across families and versions; no admission,
  scoring or promotion path reads it (§30.7).
- **ADR-SUB-11: four qualification closures, each with exact commands** (GPR A11; IR-23). Production, test, lab
  and release are qualified separately per target triple (§30.5 table). Why: a feature scan of `fconc-*` sources
  cannot see a nightly feature a dependency selects, and Cargo unifies features per invocation, so "the stable
  closure" is only defined by the command that builds it. The stable profiles (production, test, release) must
  have zero unstable features in their entire effective closure, read from `cargo metadata` resolve nodes, not
  from attributes. Nightly lives only in the closures whose upstreams pin it: lab, mcp, worker-fsim, oracle.
- **ADR-SUB-12: the dependency allowlist is a reviewed, fully pinned transitive closure** (GPR A10; IR-23).
  `registries/closure.toml` holds one FMT-CLOSURE-1 row per package per closure: exact version, source and
  `Cargo.lock` checksum, purpose, selected features, target conditions, kind (normal, build, host proc-macro),
  SPDX licence and licence-file digest, the core crates allowed to reach it, reviewer and date, and any accepted
  exception with its owner and expiry. Admission evaluates `cargo metadata --locked --filter-platform <triple>`
  for each closure's exact command and feature set against those rows. The human-readable closure tables are
  generated from the same file (`xtask gen-closure-table`), so the prose cannot drift from what admission reads.
  Why: a direct-dependency list says nothing about what links, and a literal transitive list that omits itoa,
  memchr, serde_core and zmij is unattainable (§30.1) and would be demoted under pressure.
- **ADR-SUB-13: DSR is the build, qualification and release authority; no GitHub Actions** (GPR A15; IR-23).
  doodlestein_self_releaser is the owner's own tool. `repos.d/fconc.yaml` is the build authority: source snapshot
  and submodule identity, toolchains, target triples, native host routing, the exact `build_cmd` per triple,
  artifact naming, archive format and the `release_contract` with its Minisign key file. `repos.yaml` registers
  every foundational gate under `required_checks`, so `--skip-checks` cannot omit it. The repository has no
  `.github/workflows/` file (`xtask check-no-workflows`), and DSR's workflow-reuse path is never used. A
  qualification record counts only as a DSR required-check receipt; `rch` builds are development offload, never
  qualification. Release and qualification receipts bind the same source commit, toolchain hashes, closure
  digest and numeric-profile digest (P2 §12), and a released artifact verifies offline with `fconc-verify`.
  Revocation is a signed row in `registries/releases.toml` that the verifier honours (UA-DSR-2). This ADR is the
  project's written DSR-only policy, because AGENTS.md is not edited (lead ruling). Builds, qualification and
  releases run only through DSR, and the repository has no GitHub Actions workflows. Governance scanning is
  `xtask check-no-workflows` (526), a required check.

### 30.4 Postures (spine §S8)

| Posture | Meaning | Applied to |
|---|---|---|
| Consume | Cargo dependency, exact pin, real call site | asupersync; fsqlite (H-FSQL-GIT); fastmcp (mcp); ftui (M2) |
| Lift | file copied under a `lifts.toml` row | frankensim det/BLAKE3/Philox; fmine-ledger, -lp; fnx simplex |
| Data | pinned corpus read as files, digest-checked | matdb seed-v1 @ `09fa00f3`; FQ exchange objects (later) |
| Worker | binary over subprocess + JSON; rev, binary, exit-table digests | `fa`/`fad`, worker-fsim, focr, fw |
| Oracle | dev-only; produces fixtures, never answers | HiGHS; fsci `=0.5.1`; fnx-algorithms `=0.4.1`; SciPy; frankenlab; frankensim `xtask matdb-pack` (pinned binary only, no FC closure) |
| Pattern | ideas and shapes only; nothing copied | franken_kernel family; FM gen, authz, refusals; FQ now; forestry |

- **FrankenSim is never Consume.** It is Lift (det, BLAKE3, Philox from the origin, one hop), Data, Worker,
  Pattern and Oracle (pinned binary only, no FC closure). The Oracle use is GATE-MATDB-01's M1 reference:
  frankensim's `xtask matdb-pack` runs as a pinned binary in frankensim's own checkout at the P-9 pin, outside
  every FC Cargo closure, so INV-SUB-6 and 518 hold (IR-27 F08). A move to Consume needs
  GATE-FC-FSIM-RECONV (§32.9).
- **franken_aggregates is Pattern now, Data by reference later** (§35). No shared crate in v1 (H-B1-G KILL).
- **franken_accounting is Worker only** (§35.3). No `fa` or `fa-*` package in any FC lock (INV-FAB-1).

### 30.5 Closures and the five identities

| Closure | Workspace | asupersync identity | Toolchain | Members |
|---|---|---|---|---|
| core (subset of main) | `franken_concrete/` | none | stable 1.95 | the 9 core crates (§31.4) |
| main (shell) | `franken_concrete/` | registry `=0.7.0` | stable 1.95 | core + `-runtime`, `-cli`, `-projection` |
| ingest (permanent) | `ingest/` | 0.6.2 via `fsqlite =0.5.1`, if used | its own | `fconc-mirror`, `fconc-ingest` |
| mcp (M2) | `mcp/` | `=0.6.2` via `fastmcp-rust =0.14.0` | `nightly-2026-08-25` | `fconc-mcp` → `fconc-wire` only |
| worker-fsim (M1 heat, §44.23; M2 matdb) | `workers/fsim/` | frankensim's own (path) | `nightly-2026-07-06` | `fconc-fsim-worker` |
| workers | none (binaries) | any (0.5.0 today) | any | `fa`/`fad`, focr, fw |
| oracle (dev) | `oracle/` | any | any | HiGHS, fsci, fnx-algorithms, SciPy, NetworkX; frankensim's `xtask matdb-pack` is invoked as an external pinned binary, never a member (INV-SUB-6) |
| lab (dev) | `lab/` | frankenlab's own (`0.7.0` tag, defaults on) | the tag's nightly | frankenlab binary |

**The five identities and their closures.**
1. Registry `=0.7.0`: main, owned by `fconc-runtime`; the only id a `fconc` or `fconcd` process holds.
2. 0.6.2 through crates.io `fsqlite =0.5.1`: the ingest workspace, and only if its staging store needs SQL.
3. `=0.6.2` through `fastmcp-rust =0.14.0`: the mcp sidecar, a separate process speaking FMT-ENV-1 to the CLI
   socket. It links `fconc-wire` and nothing else from FC.
4. frankensim's path checkout of asupersync HEAD: worker-fsim only, a separate binary that emits exchange objects.
5. `franken_kernel::Cx`: Pattern only, never linked by any FC closure.

Workers bring their own runtimes in their own processes and are not FC closures. Wire records are Cx-free, so no
`Cx` of any identity crosses a process boundary (INV-SUB-4). The lab closure builds frankenlab from the tag
`d6364ac476b5` (or crates.io `=0.7.0` if it is published, FACT[U]) in its own Cargo graph. Its asupersync shares
identity 1's version but not its feature set, lockfile or process, so INV-SUB-2 holds per closure.

**Qualification closures and their exact commands** (ADR-SUB-11; DESIGN; T is each triple registered in
`repos.d/fconc.yaml`, at least `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin`, the two ISAs of P2
ADR-LEDGER-04):

- **production** (stable 1.95). Build: `cargo +1.95.0 build --locked --release --target T -p fconc-cli
  -p fconc-sealer -p fconc-verify`. Feature tree: `cargo +1.95.0 tree --locked --target T` with the same `-p`
  set and `-e normal,build,features`. Must hold: exactly the reviewed production rows, 0 unstable features and
  one asupersync id.
- **test** (stable 1.95). Build: `cargo +1.95.0 test --locked --workspace --all-targets --target T`. Feature
  tree: `cargo +1.95.0 tree --locked --target T --workspace -e normal,build,dev,features`. Must hold: production
  rows plus reviewed test rows, 0 unstable features, and no frankenlab anywhere.
- **lab** (the tag's pinned nightly). Build: `cargo +<tag toolchain> install --locked --root lab/bin frankenlab`
  at the tag. Its tree is recorded, not gated for nightly. Must hold: its own process, reading only Cx-free files
  that `fconc-labtests` exports; its binary digest is pinned like a Worker's (P-6).
- **release** (stable 1.95). `dsr build fconc --dry-run`, then `dsr release fconc <version>`. Each `build_cmd` is
  `cargo build --locked --release` for one registered target, with programs of the production roots and no other flag;
  `check-closure` holds `release/dsr/plan.json` to that. Must hold: DSR's recorded command program equals the
  registered one, and the closure digest equals the production qualification of the same commit.
- `xtask check-closure --closure <c> --target T` runs the feature-tree command and compares it with the rows.
- `cargo check --workspace` and `cargo build --all-targets` are not substitutes: each is qualified as the closure
  its selection actually builds, or not cited.
- "Unstable feature" means a feature in `registries/unstable_features.toml` (seeded with `nightly-outcome-try`),
  a crate whose `rust-version` or build script requires nightly, or any `#![feature(` reached in the closure.
  It is evaluated on the resolved feature set, whether or not a stable compiler's probe would deactivate it.

### 30.6 Types and interfaces (DESIGN)

```rust
// fconc-core (core, std-only). Kernels see this, never a Cx.
pub struct KernelCtl<'a> {
    pub seed: PhiloxKey,              // keyed by (scenario, replicate, company, site, entity, event_kind, seq)
    pub now: ConcreteTime,            // checked i64 µs; overflow is an error, never saturation
    pub budget: WorkBudget,           // pivots / events / iterations: host-independent
    pub determinism: DeterminismClass,
    pub cancel: &'a dyn CancelProbe,  // the shell implements it with Cx::checkpoint()
}
pub trait CancelProbe { fn should_stop(&self) -> bool; }

// franken-stack.lock row (FMT-STACK-LOCK-1; mining's schema plus closure and call_site_gate).
pub struct StackRow {
    pub id: String,                   // FC-AS-00, FC-FSQL-00, FC-FSIM-00, FC-FA-00, …
    pub name: String, pub posture: Posture, pub pin: Pin, pub closure: ClosureId,
    pub confined_to: Vec<CrateName>, pub admission_gate: GateId, pub fallback: String,
    pub licence_sha256: [u8; 32], pub licence_sha256_without_line3: [u8; 32],
}
pub enum Pin { Registry { exact: String }, Git { rev: String },
               Binary { rev: String, binary_sha256: [u8; 32], exit_table_sha256: [u8; 32],
                        refusal_catalog_sha256: Option<[u8; 32]> } }   // FA: §35.6 keys on its FA-REF codes

// registries/closure.toml row (FMT-CLOSURE-1; GPR A10; ADR-SUB-12). Prose closure tables are generated from it.
pub struct ClosureRow {
    pub closure: ClosureId,               // Production | Test | Lab | Release | Ingest | Mcp | WorkerFsim | Oracle
    pub package: String, pub version: String, pub source: PkgSource, pub checksum: [u8; 32], // Cargo.lock
    pub kind: DepKind,                    // Normal | Build | HostProcMacro
    pub features: BTreeSet<String>,       // exactly the resolved set; a new feature is a new review
    pub targets: TargetCond, pub purpose: String,
    pub reachable_from: Vec<CrateName>,   // e.g. the serde closure only through fconc-wire (P2 ADR-LEDGER-02)
    pub licence_spdx: String, pub licence_sha256: [u8; 32],
    pub review: Review,                   // reviewer, date, the command whose tree admitted it
    pub exception: Option<Exception>,     // owner, reason, expiry milestone; never silent
}
```

**Built** (`fconc_core::kernel`): `KernelCtl` holds the budget and the cancellation. The other three fields are not in it:
a kernel takes its seed and its hour as arguments, and the numeric class stands on the certificate. A step is an hour of
a mill's year, one play of a kiln's year, one day with one dispatcher, or a pivot of the exact solver: some thousand
events at most. The shell of the command line answers it from a clock, with the registry's
`default_timeout_s` or the option `--timeout-s`, for the six commands that play many days or years. A kernel that is
stopped gives nothing, so that no answer depends on a machine's speed. Only the solver shows its incumbent (§31.6), and the
command line gives that one a budget of pivots and no clock. `fconcd` will answer the probe with `Cx::checkpoint()`.

**Region tree in `fconcd`** (DESIGN; capability rows illustrative, exact entry points confirmed at M0 against
`Cx`, `restrict`, `checkpoint`, `scope_with_budget` and `open_child_region`, E113):
- `ProcessRegion` → `CompanyRegion{company}` (rest-for-one supervision).
- Children: `LedgerWriterRegion` (single writer), `WorldRegion` (drives the Cx-free DES; `KernelCtl.cancel` polls
  `checkpoint()` every ≤ 10⁴ events), `ReplicateRegion` (fan-out; seeds are inputs), `AgentSessionRegion`
  (`Budget{deadline, poll_quota, cost_quota}` with cost charged in simulated µs, E114), `SolverRegion` (cancel
  returns incumbent, bound and certificate), `ProjectionRegion` (hands `&Cx` to fsqlite: same package and source),
  `WorkerBridgeRegion` (`fa`/`fad`, worker-fsim, focr, fw), `OperationsRegion` (CLI socket, MCP socket, doctor).
- `fconc-sealer` runs under its own OS user with no asupersync and speaks a std `UnixStream` protocol.
- Region close waits for children, and obligations are tracked with runtime leak detection (E112, E115). FC uses
  them for "a batched load is delivered, returned or wasted" and for agent-session teardown.

### 30.7 Agent provenance, not a licence gate (IR-13)

- **The fact.** asupersync, frankensqlite, frankensim and matdb, franken_mining, franken_accounting, fastmcp_rust,
  ftui and fnx are the owner's own projects (owner, 2026-11-28). The rider in their LICENSE text names Anthropic and
  OpenAI (C005), but the owner is the licensor, so it places no condition on this program. The gym evaluates agents
  of every model family, Claude- and GPT-family agents included, in discovery and in confirmation.
- **No gate.** There is no ruling file, no admission function, no rider manifest and no rider refusal. Block
  260–269 is unassigned.
- **Provenance instead** (FMT-PROV-1; DESIGN). The record exists so results can be compared across families and
  model versions, which is one of the things the gym is for:

```rust
// fconc-core::receipt (M0, AP; IR-28 G04): homed with the receipt it is stamped into (P4 §27.4); P5A owns the fields
pub enum AgentClass { Agent, Human, ScriptedBaseline, Undeclared }
pub struct AgentProvenance {
    pub class: AgentClass,
    pub provider: Option<String>,   // e.g. "anthropic", "openai", "google"
    pub model_id: Option<String>,   // as the provider names it, including its version or snapshot date
    pub harness: Option<String>,    // e.g. "claude-code", "codex-cli", "gemini-cli", with its version
}
```

  - Every enrolment carries the runner's record. Every `PolicyArtifact`, `ConfigArtifact`, `RivalPolicy` and
    `PlanArtifact` carries its author's. The sealer stamps both into the receipt (FMT-RECEIPT-1).
  - `Undeclared` is accepted and printed on the receipt. It never refuses.
  - Results pool by family only at a matching `model_id`, because providers update models under one name (RISK-01).
  - INV-PROV-1: no admission, scoring or promotion path reads the record (`xtask check-provenance-unread`).
  - On the wire, the records travel in the envelope's `ProvenanceBlock { runner, authors }`, which §30.10 defines
    with the other `Extensions` blocks (P4 §29.5).
- **FC's own licence** is the owner's choice (OPEN-LIC-FC-OWN; default: the suite text, byte-identical).
- **Third-party licences stay real and stay gated.** Public data, benchmark instances and external tools belong to
  third parties. The per-operation `SourceRights` and `LicenceObligations` of §33 (ADR-DATA-02) govern them; the
  tiers T1–T4 are a summary column that no guard reads.

### 30.8 Pin policy, invariants and guards

**Pin policy** (B1 §6.4, amended by ADJ §3):
- **P-1.** `=` for every crates.io dependency, a full git rev for every git dependency, no floating branches.
  Rows live in `franken-stack.lock` (FMT-STACK-LOCK-1).
- **P-2.** One asupersync package id per closure per target (INV-SUB-2).
- **P-3.** Source as well as version: registry only in main, no `[patch]` to a path or git source.
- **P-4.** Features from the tag (ADR-SUB-03).
- **P-5.** Toolchains: main and core stable 1.95; mcp `nightly-2026-08-25`; worker-fsim `nightly-2026-07-06`;
  oracle and workers as their upstreams pin. Bumps are deliberate, never to a floating nightly.
- **P-6.** Workers pinned by git rev, binary digest and exit-table digest; FA also by its refusal-catalog digest
  (§35.6). The frankenlab binary of the lab closure is pinned the same way.
- **P-7.** Lifts from the origin, one hop: `{source_repo, path, commit, sha256_at_lift, licence, licence_sha256,
  target, guard_test}`, extending `franken_mining/registries/lifts.toml`'s row.
- **P-8.** A pin move is a bead carrying a closure diff. Pins freeze for the life of a
  confirmation campaign; the core binary digest is in every receipt.
- **P-9.** Data pins: matdb seed-v1 at frankensim `09fa00f3` plus per-pack BLAKE3; FQ corpora by id plus digest.
- **P-10.** Any Lift/Worker → Consume move for an fs-* crate requires GATE-FC-FSIM-RECONV.

**Invariants** (DESIGN; each has an `xtask` check):
- **INV-SUB-1 (closed core; GPR A10; IR-23).** Every core crate's effective closure, per target and per
  qualification closure (§30.5), equals its reviewed FMT-CLOSURE-1 rows (ADR-SUB-12). The admitted rows are std,
  other core crates and the serde closure of §30.1 (serde, serde_core, serde_json, itoa, memchr, zmij; host-only
  serde_derive, proc-macro2, quote, syn, unicode-ident), reachable only through `fconc-wire`, because serde
  appears only in FMT-ENV-1 (P2 ADR-LEDGER-02). `fconc-core` itself is std-only. serde_json's `preserve_order`
  and `arbitrary_precision` stay off in core: exact integers travel as decimal strings (GATE-WIRE-LOSSLESS-01).
  Never admitted: asupersync, fsqlite*, fastmcp*, ftui*, rayon, tokio, nalgebra, any crate with a `links` key or
  a native build, and any network or runtime crate (`xtask check-core-closure`).
- **INV-SUB-2 (one id).** Exactly one asupersync package id per closure per target, from `cargo metadata` per
  target and never `--target all`. In main its source is the crates.io registry (`xtask check-runtime-ids`).
- **INV-SUB-3 (real use).** Only `fconc-runtime` and `fconc-projection` name asupersync in `[dependencies]`;
  `fconc-labtests` names it in `[dev-dependencies]`. Only `fconc-runtime` builds the runtime or opens regions.
  At least one non-test `asupersync::Cx` call site is reached by `fconc doctor` (`xtask check-stack-use`).
- **INV-SUB-4 (Cx locality).** A `Cx` never crosses a process, never appears in a `fconc-wire` type, and never
  reaches a core crate. Kernels take `KernelCtl`.
- **INV-SUB-5 (who scores).** Only `fconc-sealer` computes scores. A receipt carries the core binary digest, the
  world-spec digest, the artifact digest, the sealed-seed commitment, both `AgentProvenance` records (§30.7), the
  production-closure digest (FMT-CLOSURE-1) and the numeric-profile digest of its certificate class (P2 §12;
  IR-23).
- **INV-SUB-6 (FrankenSim).** No frankensim crate appears in any FC Cargo closure except worker-fsim's.
- **INV-SUB-7 (provenance).** Every lift has a `lifts.toml` row; every Data corpus a pinned digest; every worker
  a git rev, binary digest and exit-table digest.
- **INV-PROV-1.** Every enrolment and artifact carries an `AgentProvenance` record that the sealer stamps into the
  receipt. No admission, scoring or promotion path reads it (`xtask check-provenance-unread`; IR-13).
- **INV-SUB-8 (stable closures are stable; GPR A11).** The production, test and release closures of every target
  contain zero unstable features in their resolved feature sets (§30.5), wherever in the closure they are
  selected (`xtask check-closure`).
- **INV-SUB-9 (one release authority; GPR A15).** Every qualification record is a DSR required-check receipt and
  every released artifact a DSR artifact whose receipt binds the qualified commit, toolchains and closure digest.
  The repository holds no `.github/workflows/` file (`xtask check-no-workflows`).
- **G-STACK-LAB.** `asupersync::lab` appears only under `fconc-labtests`; frankenlab appears in no FC Cargo graph
  and runs only as the pinned lab-closure binary.
- **G-STACK-NIGHTLY.** Zero `#![feature(` in any `fconc-*` crate of main. This source scan is necessary, not
  sufficient: INV-SUB-8 covers what dependencies select.
- INV-SUB-2, INV-SUB-4 and INV-SUB-5 implement spine INV-P7, INV-P5 and INV-P1.

### 30.9 Refusals (block 510–529)

| Code | Name | Exit | Fires when | Fix |
|---|---|---|---|---|
| FCONC-REF-510 | SecondRuntimeId | 8 | > 1 asupersync id in a closure, or main lacks `=0.7.0` | isolate the dep |
| FCONC-REF-511 | RuntimeSourceNotRegistry | 8 | main's asupersync from a path, git or `[patch]` | registry only |
| FCONC-REF-512 | BannedRuntimeFeature | 8 | a banned feature selected in main | remove (ADR-SUB-03) |
| FCONC-REF-513 | CxOutsideRuntime | 8 | `Cx` in a core crate, wire type or kernel signature | take `KernelCtl` |
| FCONC-REF-514 | CoreClosureViolation | 8 | a forbidden package in a core crate's closure | move it to the shell |
| FCONC-REF-515 | FeatureGateInFconc | 8 | `#![feature(` in a main `fconc-*` crate | remove it |
| FCONC-REF-516 | LiftDrift | 8 | lifted file's SHA-256 differs from its row | re-lift or record |
| FCONC-REF-517 | DependencyRowIncomplete | 8 | no exact pin, licence digest or stack-lock row | complete the row |
| FCONC-REF-518 | FrankenSimLinked | 8 | an fs-* crate outside worker-fsim | Data or the worker |
| FCONC-REF-519 | PinMoveInCampaign | 6 | a pin moves during an open confirmation campaign | close or void it |
| FCONC-REF-520 | NoRealCallSite | 8 | INT-AS-001 census finds no reached `Cx` call | route `doctor` via a region |
| FCONC-REF-521 | WorkerPinDrift | 6 | worker rev, binary or exit-table digest differs | install the pinned worker |
| FCONC-REF-522 | ClosureCrossing | 8 | main depends on an ingest, mcp, worker or oracle crate | use exchange files |
| FCONC-REF-523 | SealerLinked | 8 | an agent-facing binary's closure has `fconc-sealer` | use the sealer socket |
| FCONC-REF-524 | UnstableFeatureInStableClosure | 8 | an unstable feature resolved in a production, test or release closure | isolate its closure |
| FCONC-REF-525 | ClosureRowUnreviewed | 8 | package, version, source, feature or target off its reviewed row; an expired exception | review the row |
| FCONC-REF-526 | WorkflowOrForeignRelease | 8 | a `.github/workflows/` file, or an artifact released outside DSR | remove; release by DSR |
| FCONC-REF-527 | RequiredCheckMissing | 8 | a foundational gate not in `required_checks`, or a record with no DSR receipt | register the check |
| FCONC-REF-528 | ReleaseBindingMismatch | 8 | receipts bind different source, toolchain or closure hashes; a revoked artifact | re-qualify the commit |

- Block 260–269 is unassigned; it held the retired rider codes (IR-13).

### 30.10 Verbs and what an agent sees

| Verb | Kind | Returns |
|---|---|---|
| `fconc doctor [--json]` | read | toolchain, runtime id per closure, call-site witness, OPENs |
| `fconc substrate status [--closure c]` | read | stack-lock rows, pins, admission state, drift since last record |
| `fconc substrate drift [--record]` | read; `--record` prepares | sibling HEAD moves and the rows each touches |
| `fconc substrate closure [--closure c] [--target t]` | read | reviewed rows, resolved tree, unstable features, diff |
| `fconc release status [<version>]` | read | DSR receipts, bound hashes, signature and revocation state |

- **Envelope fields** (FMT-ENV-1): `provenance{runner, authors}` (FMT-PROV-1) and
  `substrate{runtime_id, toolchain, core_digest, closure_digest, numeric_profile}` on every receipt-bearing
  response. They are the first two of P5A's four blocks in P4 §29.5's `Extensions`, which come in the order
  provenance, substrate, seam, fa, after P5B's lane fields. §35.7 defines the other two.

```rust
// fconc-wire::envelope (P4 §29.5 `Extensions`; DESIGN). Each value has one location (IR-26 L1).
pub struct ProvenanceBlock { pub runner: AgentProvenance, pub authors: Vec<AgentProvenance> }  // FMT-PROV-1
pub struct SubstrateBlock { pub runtime_id: String,          // the one asupersync id (INT-AS-001)
                            pub toolchain: ToolchainPin,     // fconc-core::det (P2 §12.4)
                            pub core_digest: Digest32,       // the core binary (INV-SUB-5)
                            pub closure_digest: Digest32,    // the reviewed closure (GATE-CORE-01)
                            pub numeric_profile: Digest32 }  // P2 §12.4's NumericProfile, by digest
```

- **`next_actions`.** After 510–528: none for agents; the fix is a lead bead.
- **Worlds.** In Sim, Replay, Shadow and Real an agent may run every verb above; all are reads. In no world may
  an agent edit a pin, an allowlist or a lift row. `doctor` never blocks a build; only the gated
  activities are refused.

### 30.11 Gates, bets and kills

| Gate | When | Pass rule |
|---|---|---|
| INT-AS-001 | M0 | 1 id per closure per target; registry source in main; ≥ 1 non-test `Cx` call site via `doctor` |
| GATE-CORE-01 | M0 | each core crate's closure, per target and closure, equals its reviewed rows; PX-SUB-01 refuses |
| GATE-CLOSURE-01 | M0 | production, test, release closures on every target: 0 unstable features; PX-SUB-02, -03 refuse |
| GATE-REL-DSR-01 | M0 | DSR validate, dry-run, required checks, receipt binding and offline verify, parts (a)–(f) below |
| GATE-MAIN-STABLE-01 | M0 | `cargo +1.95.0 check --workspace` green for main; 0 `#![feature(` in `fconc-*` crates |
| GATE-LIFT-01 | M0 | every lifted file: header, row, SHA-256 equal at source@commit, passing guard test |
| GATE-PROV-01 | M0 | every golden receipt carries both provenance records; `check-provenance-unread` finds 0 readers |
| GATE-LAB-01 | M1 | `fconc-labtests` seeds 0…999 on the 12 fed oracles: 0 obligation leaks, 0 divergent traces; the lab closure builds frankenlab and replays one trace that `fconc-labtests` exports |
| GATE-SUB-DRIFT-01 | quarterly | a dated drift record; every sibling HEAD move decided (re-pin bead or "no effect") |

- **GATE-CORE-01 detail (M0; GPR A10).** For every core crate, target and qualification closure, the tree from the
  §30.5 command equals the reviewed FMT-CLOSURE-1 rows. The intentionally admitted serde closure passes.
  PX-SUB-01, a fixture crate that adds a transitive runtime, network or `links` native library to `fconc-ledger`,
  must refuse 525 or 514. The closure table in this plan regenerates byte-identically from `registries/closure.toml`.
- **GATE-CLOSURE-01 detail (M0; GPR A11).** On every registered triple, the production, test and release
  closures resolve 0 unstable features by the exact §30.5 commands. PX-SUB-02, a dev-dependency on asupersync with
  defaults on (so `nightly-outcome-try` is selected), and PX-SUB-03, frankenlab as a dev-dependency, must each fail
  with 524. The lab closure is checked in M1, with the seed sweep (§44.8).
- **GATE-REL-DSR-01 detail (M0; GPR A15).**
  - (a) `dsr repos validate` passes, and PX-REL-01, a contradictory source or target declaration, fails it.
  - (b) `dsr build fconc --dry-run` emits exactly the registered command program and manifests (digest-equal).
  - (c) Every gate the gate registry marks foundational (at least the M0 substrate and epistemic-core rows of
    §41.1) is in `required_checks`. PX-REL-02 runs with `--skip-checks`; a receipt set missing any required check
    fails with 527.
  - (d) The qualification and release receipts of one commit bind equal source, toolchain and closure hashes; a
    planted toolchain swap fails with 528.
  - (e) A signed test artifact verifies offline with `fconc-verify` and with `dsr release verify`.
  - (f) 0 files under `.github/workflows/`.
  - **Built** (`tools/release.py`, `release/dsr/`): `plan` does (a), (b) and (c) with the owner's `dsr`, on a clean clone
    and with settings of its own; it runs where `dsr` is installed, so not on a worker. The required checks are one
    complete run and `qualify`, which needs a passing record of that commit from every gate in force. `receipt` binds a
    built file for (d); toolchain and profile digests name the machine type, so each type needs its own qualification.
    `fconc-verify signature` checks Minisign's signature for (e). Not done: a release, and `dsr release verify` on one.
- **BET-B1-1 (H-FSQL-GIT).** fsqlite git `5a171382` plus registry `=0.7.0` give one id. Falsifier:
  `cargo tree -i asupersync -e normal` per target shows two ids, or the scratch build fails. Tested once in M0
  Week 1; an `rch` scratch build is evidence for the bet, and the qualification record is DSR's (ADR-SUB-13).
  frankensqlite HEAD `5830c5f72` keeps the same `:218` declaration; the pin moves by bead.
- **BET-B1-2.** Main and core build on stable 1.95. Falsifier: any crate in main needs `#![feature]`, or any
  stable closure resolves an unstable feature (INV-SUB-8).
- **BET-B1-7.** The next asupersync release keeps `lab` behind `full-runtime`. Either way only `fconc-labtests`
  changes.

**Kill dispositions (IR-21; GPR R18, EM-28, A22).** Each kill states its class, its quarantine scope, the fallback
that ships as a first-class state with its own tests, the residual exit criteria and the reentry evidence.
Reentry is always a new versioned qualification record; the failure record is never deleted. The rules of IR-28
G01 hold for every kill in §30–§35:
- A residual exit is §36.4's default unless the kill names stricter criteria: the disposition is recorded, the
  quarantine is in force, and the gates the fallback depends on are green. It is never the failed gate's own
  pass rule or the negation of the trigger.
- What reopens the question is labelled Reentry.
- No kill fires with class `InsufficientEvidence`. An inconclusive result is an IE verdict (no kill), with the
  fallback named.

- **KILL-AS.** Trigger: INT-AS-001 fails after one fix cycle at M0. Class `ImplementationDefect` (FC's or the
  tag's). Quarantine: the "built on asupersync" claim (ADR-SUB-06) and the region-tree features; `doctor` prints
  `runtime: std-fallback`. Fallback: `fconcd` on std threads and sockets, keeping the region and obligation
  vocabulary as types; it is the state `RuntimeState::StdFallback`, with its own cancellation, teardown and
  obligation-accounting tests. Residual exit: M0 exits with the failure recorded, the fallback green and the claim
  withdrawn from robot-docs. Reentry: a passing INT-AS-001 record at the next asupersync release or FC fix (the
  debt bead).
- **KILL-FSQL-MAIN.** Trigger: BET-B1-1 fails. Class `PolicyIneligible`: a second package id breaks INV-SUB-2.
  Quarantine: fsqlite in main only. Fallback: `fconc-projection` in the ingest workspace on `=0.5.1`, the state
  `ProjectionHome::Ingest`, rebuilt through exchange files and tested by GATE-LEDGER-01. Residual exit:
  GATE-LEDGER-01 green with projections in ingest. Reentry: UA-FSQL-1 lands and BET-B1-1 passes as a new record.
- **KILL-CORE** (rewritten; GPR A10; IR-21). Trigger: reviewing the core closure costs > 10% of M0 effort, or
  blocks M0 exit. M0 effort is the agent-hours recorded on the M0 beads (IR-28 G11), so the 10% is of that figure,
  and the review's own hours are recorded on its bead. Class `BudgetExceeded`. GATE-CORE-01 never becomes a
  warning: the closure is a foundational integrity rule, and the old demotion is withdrawn. What narrows is
  scope. A package that cannot be reviewed in time enters as an exception row with owner, reason and an M1
  expiry, and a core crate that reaches an unreviewed package loses scoring authority: the sealer refuses to load
  it (525), so no score from that crate survives. Fallback: the reviewed closure plus the listed exceptions, each
  printed on every receipt. Residual exit: the fallback's own gate, GATE-CORE-01 green on the reviewed rows plus
  the listed exceptions (§36.4's default, with that gate named). Reentry: each exception closes by a new
  GATE-CORE-01 record without it; an expired exception refuses (525).
  INV-SUB-4 and the stable toolchain (spine §S8) stay binding.

### 30.12 OPEN items

| OPEN | Question | Owner | Due | Fail-closed default |
|---|---|---|---|---|
| OPEN-LIC-FC-OWN | FC's own LICENSE | owner | M0 | the suite text, byte-identical |
| OPEN-FSQL | fsqlite in main or in ingest | FC lead | M0 Week 1 | ingest workspace |
| OPEN-NAME-FC | reserve `fconc-*` on crates.io | owner | M0 | do not publish; recheck names |
| OPEN-AS-NEXT | the next asupersync release (lab gate, DPOR) | asupersync | at release | stay on `=0.7.0` |
| OPEN-DSR-NATIVE | DSR's native path with no workflow file (UA-DSR-1) | owner (DSR) | M0 | release nothing; never GHA |

OPEN-TOOLCHAIN is closed by ADR-SUB-02. OPEN-RIDER-FC and OPEN-SUB-ED25519 are closed by IR-13, and
OPEN-AS-MEANING by the brief (ADR-SUB-06).

### 30.13 What it does not claim

- No claim of asupersync production maturity; it describes itself as "Experimental, pre-1.0" (E116).
- No claim of exhaustive schedule coverage from LabRuntime, and no DPOR certificate.
- No claim that any closure has been qualified: no cargo or DSR command was run for this plan. The serde and
  frankenlab facts are manifest readings, not builds.

## 31. Crate atlas and scope control

### 31.1 What it owns and the decisions it serves

- **Owns.** The crate list and its milestones (spine §S8, binding: names and counts are not changed here); the
  module-to-future-crate map; the dependency law between layers; what every `CONTRACT.md` must state; the `xtask`
  governance checks; GATE-SCOPE-01; the solver admission registry `registries/solvers.toml` and refusals 450–459;
  the crate-maturity registry `registries/atlas.toml` (FMT-ATLAS-1) and its milestone-DAG check (GPR A13; IR-21).
- **Decisions served.** Where a capability lives; when a module becomes a crate; whether crate A may depend on
  crate B; whether a capability may be called Implemented (§0.5, spine §S4).
- **Base facts.** R-07 upholds the cap of ≤ 12 main plus 2 ingest crates through M1 and folds B6's five crates
  in (ADJ R-07). ADJ §3 (H-B1-D AMEND) makes `fconc-sealer` a standalone std-only crate and binary and puts the
  M2 model broker in the shell as `fconc-broker`.

### 31.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| B1's map with the sealer as a bin of `fconc-gym` | AMEND | sealer is its own crate | ADJ §3 |
| Per-pass crates (`fconc-physics`, `-ticket`, `-reg`, `-fence`, `-score`, …) | FOLD | modules of the 12 | R-07 |
| One shared wire crate with franken_aggregates | KILL (v1) | `fconc-wire::agg` | H-B1-G |
| fsci-opt consumed in the shell | DEFER | Oracle only | OPEN-FSCI |
| A general MILP in production | KILL | std-only bounded B&B | R-02 |
| A crate per subsystem from M0 | REJECT | ≤ 12 + 2 through M1 | R-07 |

### 31.3 Decisions

- **ADR-ATLAS-01: three layers, edges point down.** Core (std plus `serde`) holds everything a score depends on.
  The shell (asupersync) serves agents and humans. Edge closures (ingest, mcp, workers, worker-fsim, oracle) talk
  to main only by exchange files, sockets or subprocess JSON. A core crate never depends on a shell crate.
- **ADR-ATLAS-02: modules carry their future crate.** Each module in §S8 is written with its `→ crate, unlock`
  boundary. `xtask check-modules` refuses an import that the future crate's dependency set would not allow, so
  each split is a file move with no API change.
- **ADR-ATLAS-03: the sealer is unreachable from agent binaries.** `fconc-sealer` holds seed roots, sealed world
  packs, scorer secrets, the α-ledger and every E[L]. No agent-facing binary (`fconc`, `fconcd`, `fconc-mcp`,
  `fconc-broker`, `fconc-tui`) has it in its closure. Secrets and truth parameters are runtime inputs owned by
  the sealer's OS user, never compiled constants in any crate.
- **ADR-ATLAS-04: solvers are admitted per problem family.** `registries/solvers.toml` names, per family, the
  production solver in `fconc-solve`, its oracle and its gate. HiGHS, fsci and fnx-algorithms are Oracle only
  (R-02). fsci stays out of main: `fsci-linalg/src/lib.rs:1` is `#![feature(portable_simd)]` at `620d9a77e`.
- **ADR-ATLAS-05: every crate ships `CONTRACT.md`.** It states inputs, outputs, invariants, refusals and
  no-claims (spine §S4 item 2). Every refusal a crate emits appears under its name in `registries/refusals.toml`.
- **ADR-ATLAS-06: every crate states its contract maturity per milestone, and the atlas is dependency-checked**
  (GPR A13; IR-21). The levels are `DeclaredInterface | ToyFixture | IndependentVerifier | AdmittedProduction`.
  A crate, verb or gate introduced at milestone M may depend only on what has the required level by M.
  `xtask check-atlas-dag` generates the DAG from FMT-ATLAS-1 rows and refuses an unsatisfiable edge (535); it feeds
  GATE-MS-DAG-01 (P7 §41). Why: the earlier atlas had an M0 sealer depending on M1 crates, an M0 ledger gate
  needing the M1 projection, and M1 matdb parity needing the M2 worker. The intent was always staged maturity;
  the table now says so, and no capability moves later.

### 31.4 The atlas with contract expectations

The table is spine §S8. "Contract" lists what that crate's `CONTRACT.md` must commit to beyond the five headings.

| # | Crate | Layer, from | Contract must state |
|---|---|---|---|
| 1 | `fconc-core` | core M0 | checked `ConcreteTime` (i64 µs); integer masses; exact `Money`; `KernelCtl`; the shared types every crate may name (IR-28 G04): `receipt` (`Receipt`, `CertScope`, `DeterminismClaim`, `ReceiptDisposition` and their ids; FMT-RECEIPT-1; P4 §27.4; and `AgentProvenance`, FMT-PROV-1, §30.7), `conduct` (`DischargeTerm`, `TermSource`, `ClockAnchor`, `AnchorEvent`, `RejectReason`, `ReturnReason`, `ReturnDisposition`; P3B §19.12), `seam` (`SeamOwnership`; §35.4), `units` (`Co2Origin`, P2 §8.8; `BalanceKind` and `ReactionExtent`, P2 §12.4), `ids` (`CertificateRef`, `AnchorRef`, `LotId`; P2 §9.4, §12.4), `time` (`AnchoredTime`, `BiTime`, `CivilDate`, `CivilMonth`; P2 §12.4) and `det` (`ToolchainPin`; P2 §12.4). This list names the shared types; spine §S8 row 1 is the full module list |
| 2 | `fconc-wire` | core M0 | Cx-free versioned types; FMT-ENV-1; FQ, FA, fsim exchange; P2 ADR-UNIT-14 codec; `fa_intent` holds the FA types that both the `fa{}` block and P3C's journal name (`IdemKey`, `SlotKey`, `FaCode`, `FaReceiptRef`, `EnvKind`, `FaFailureKind`, `FaOutcome`, `FaIntentStateKind`, `CommitState`, `Retry`; §35.4), so no wire type names the ledger |
| 3 | `fconc-ledger` | core M0 | CAS plus hash chain; register before resolve; one writer; conservation; `genealogy` (`GenNode`, `GenEdge`; P2 §12.6, ADR-GEN-01) |
| 4 | `fconc-materials` | core M0 | matdb reader and receipts; licence screen; rung-0 cards with validity (§32); the `carbon` module (P3C §24; → `fconc-carbon` M2) |
| 5 | `fconc-solve` | core M1 | `SolveOutcome<S>` with certificates; `WorkBudget` only; no wall clock |
| 6 | `fconc-world` | core M0 (toy day engine, §44.10), M1 | kernels pure in (inputs, `KernelCtl`); no secret constants |
| 7 | `fconc-gym` | core M1 | interpreter, baselines, foils, exploit registry; no score outside the sealer |
| 8 | `fconc-sealer` | core bin M0 | own OS user; std `UnixStream`; no network; holds seeds, truth, E[L] |
| 9 | `fconc-verify` | core M0 | offline re-check of certificates, receipts, manifests, releases; no shell crate |
| 10 | `fconc-runtime` | shell M0 | sole asupersync `=0.7.0` owner; the region tree of §30.6; worker bridges |
| 11 | `fconc-cli` | shell M0 | generated verbs; `robot-docs`; `doctor`; bins `fconc`, `fconcd` |
| 12 | `fconc-projection` | shell M1 | fsqlite projections rebuildable from the ledger |
| — | `fconc-mirror`, `-ingest` | ingest M0 | non-agent OS account; per-operation `SourceRights` screen (tiers a summary); exchange files into main; `fconc-ingest::quarantine`, the only landing place for incumbent exports (P4 §28.7, INV-OT-3) |
| — | `xtask`, `fconc-labtests` | dev M0 | governance checks; LabRuntime tests; never a production dependency |

**Contract maturity by milestone** (ADR-ATLAS-06; DESIGN; generated from `registries/atlas.toml`). DI is
`DeclaredInterface`, TF `ToyFixture`, IV `IndependentVerifier`, AP `AdmittedProduction`; "—" adds nothing.

| Crate | M0 | M1 | M2 |
|---|---|---|---|
| `fconc-core` | AP, including the `receipt` types with `AgentProvenance` (FMT-PROV-1), the `conduct` and `seam` types, `units::{Co2Origin, BalanceKind, ReactionExtent}`, `ids::{CertificateRef, AnchorRef, LotId}`, `time::{AnchoredTime, BiTime, CivilDate, CivilMonth}` and `det::ToolchainPin` (IR-28 G04, D6); the versioned `sealed`, `world_iface` and `solve_iface` traits as DI | — | — |
| `fconc-wire` | AP: `envelope` (FMT-ENV-1), `records` (FMT-TICKET-1, FMT-LOADEV-1), `exchange`, `agg` and P2's codec; DI: `fa_intent` (its types, §35.4), `fsim` | — | TF: `fa_intent` against the scripted FA double (GATE-OUTBOX-CRASH-01 (a)); AP: `fsim` (the worker) |
| `fconc-ledger` | AP: `cas`, `journal`, `mmr`, `forecast_registry` (it imports the Week-1 pre-ledger tape) and `conservation` | AP: `genealogy` (`GenNode`; P2 §12.6) for the physical chain (GATE-GEN-01; its financial leg is M3) | — |
| `fconc-sealer` | AP: admission, key custody, commitments, transcripts, receipts; TF: toy-world scoring | AP scoring via world, gym, solve | — |
| `fconc-verify` | IV: receipts, manifests, replay, releases, in-memory projection rebuild | IV: §31.6 certificates | — |
| `fconc-solve` | DI: `SolveOutcome` and certificate types in core | AP: raw mix, mix, network flow | AP: campaign, B&B |
| `fconc-world`, `fconc-gym` | DI: traits in core; TF: toy kernels as sealer fixture data, and the day engine of §44.10 | AP | — |
| `fconc-materials` | AP: the reader | AP: rung-0 cards; AP: `carbon` (P3C §24; the M1 `sustain` verbs are generated from it) | `carbon` splits into `fconc-carbon` and keeps AP (ADR-ATLAS-02) |
| `fconc-runtime` | AP: `regions`, `budgets`, `supervise` (INT-AS-001); DI: `fa_bridge`, `fsim_bridge` | — | TF: `fa_bridge` against the scripted FA double (IR-28 G06); AP: `fsim_bridge`. At M3 `fa_bridge` splits into `fconc-fa-bridge`, whose row starts there |
| `fconc-cli` | AP: the generated verbs of every module at its required level (`gen-verbs`), `robot-docs`, `doctor`; bins `fconc`, `fconcd` | — (verbs grow with their modules) | — |
| `fconc-projection` | none (the `fconc-verify` rebuild is the M0 check) | AP: fsqlite projections | — |
| `fconc-mirror`, `fconc-ingest` | AP: first-print archive, per-operation `SourceRights` screen (GATE-DATA-01, -02); TF: entity resolution on golden fixtures | AP: census compile and entity resolution (GATE-TWIN-ER-01; M2 under P5B's KILL-WEDGE-SPLIT) | — |
| `xtask`, `fconc-labtests` | AP: `xtask` governance checks | AP: `fconc-labtests` seed sweep and lab closure (GATE-LAB-01) | — |
| `fconc-gym::company` (module → `fconc-company` M4) | none | TF: `DecisionCard`, `PlanOfRecord` graph, R4 pack P1–P24, CAP-COMPANY fixtures | TF (IV M3; AP M4) |
| `fconc-fsim-worker` | none | TF: heat in placed concrete, never consumed (§44.23). GATE-MATDB-01 uses the Oracle reference (§30.4; IR-27 F08) | AP: the worker |
| M2–M4 crates (`fconc-claim`, `-authz`, `-authd`, `-physics`, `-quality`, `-carbon`, `-broker`, `-tui`, `fconc-mcp`; `fconc-fa-bridge`, `fconc-precast`; `fconc-capital`, `fconc-company`) | none (their source modules' rows) | none | each M2 crate keeps its source module's level when it splits (ADR-ATLAS-02); `fconc-mcp` AP on GATE-WIRE-LOSSLESS-01 leg (b). M3 and M4 crates have their own `atlas.toml` rows from their milestone |

- The M0 sealer runs GATE-SEAL-01 and emits golden receipts on toy worlds loaded as fixture data, scored by a toy
  scorer that M1 replaces through the same `sealed` interface. No secret is a compiled constant (ADR-ATLAS-03).
  The receipt types come from `fconc-core::receipt`, so this needs no M1 crate (IR-28 G04).
- GATE-LEDGER-01's M0 projection rebuild is `fconc-verify`'s in-memory rebuild from the journal; from M1 the
  fsqlite projection is rebuilt and digest-compared too (INV-LEDGER-2).
- GATE-MATDB-01 at M1 compares FC's reader with frankensim's own compiler at the P-9 pin, run as a pinned binary
  in frankensim's own checkout, outside every FC Cargo closure (Oracle posture, §30.4); from M2 the comparison
  runs through `fconc-fsim-worker`, whose matdb reader exists only from M2.
- `fconc-gym::company` (IR-27 F03) is a module, so the M1 crate count is unchanged. It holds
  `DecisionCard`, the `PlanOfRecord` graph, the R4 pack computations P1–P24 (for GATE-BOOKS-KAT-01) and
  CAP-COMPANY's liquidity, financing and option fixtures. Its maturity is P01 §5.4's: ToyFixture at M1–M2,
  IndependentVerifier at M3 and AdmittedProduction at M4, when it splits into `fconc-company`. The Network-scale
  capital desks stay in `fconc-capital` and `fconc-company` (M4), and the projection stays in
  `fconc-ledger::journal`.
- **The `gen-verbs` rule** (it replaces "a verb is generated only for a crate that is AP", which no verify verb
  met). A verb is generated when its backing module reaches the maturity the verb's registry row requires at the
  current milestone:
  - `AdmittedProduction` for a verb that writes, scores, prepares an effect or returns an answer;
  - `IndependentVerifier` for a read-only verify or re-check verb, such as P5B's `fconc mirror verify` and
    §31.7's `fconc solve verify` (`fconc-verify`: IV at M0 and M1);
  - a capability's verbs also need the engineering status its `ReleaseContract` names (P4 ADR-AUTH-10).

  Every verb's row tags its milestone and backing module. A refusal whose `fix_cmd` verb is not yet generated
  carries `fix_cmd: null` and its `fix_hint` (P2 INV-ENV-3; P4 §27.20). Examples of the tags:
  - `fconc-gym::company` is TF at M1–M2 and IV at M3, so its `fconc company …` answer verbs ship at M4, when it
    is AP.
  - `fconc id evidence <id> [--facet <f>]` (P2 §9.7) is read-only, but it returns an answer (the facet's evidence
    items), so it needs AP. Its backing module is `fconc-core::ids` (AP at M0) over the identity records that
    `fconc-ingest`'s entity resolution exports, which is AP at M1 (M2 under P5B's KILL-WEDGE-SPLIT). The verb is
    therefore generated at M1. Until then, a `next_actions` entry or `fix_cmd` that names it is null, with its
    `fix_hint`.
  - The M1 `fconc sustain …` verbs come from `fconc-materials::carbon` (AP at M1; P3C §24), and so does P3C
    §24.7's M2 `fconc capital stagegate <id>`, after the module becomes `fconc-carbon`.
  - `fconc score explain <receipt> --constraints` (P3C §26.7) is M4, backed by `fconc-gym::score`.

**Dependency law** (DESIGN; `xtask check-layers` and `check-atlas-dag`):
- `fconc-core` depends on std only. `fconc-wire` on core. `fconc-ledger` on core and wire.
- `fconc-materials` on core, wire and ledger: `licence_screen` reads `SourceRights` and `Right` from
  `fconc-wire::exchange` (IR-28 G04). `fconc-solve` on core. Certificate types live in `fconc-core`, so
  `fconc-verify` re-checks them without depending on `fconc-solve`.
- Types that cross the wire or that more than one crate names live in `fconc-core` (IR-28 G04), and the owning
  crate keeps the logic. The receipt types are in `fconc-core::receipt`, so the M0 sealer, `fconc-verify` and
  `fconc-world` read them without depending on `fconc-gym`, which keeps the scoring. The discharge types are in
  `fconc-core::conduct`, so FMT-LOADEV-1 in `fconc-wire::records` names them without depending on
  `fconc-world`, which keeps the conduct logic in `rmx`. `SeamOwnership` is in `fconc-core::seam`, so
  `fconc-world::kiln` and the seam adapter both read it.
- `fconc-world` on core, materials and solve. `fconc-gym` on core, ledger, world, solve and materials.
- `fconc-sealer` on core, wire and ledger from M0, and on world, gym, materials and solve from M1; at M0 it
  reaches them only through the DI traits in `fconc-core` (GPR A13). `fconc-verify` on core, ledger and wire.
- `fconc-runtime` on core, wire, ledger and asupersync. `fconc-cli` on runtime and any core crate except the
  sealer. `fconc-projection` on ledger, runtime and fsqlite.

**After M1** (spine §S8 rows M2–M4 and worker):
- M2 adds eight main crates (`fconc-claim`, `-authz`, `-authd`, `-physics`, `-quality`, `-carbon`, `-broker`,
  `-tui`), one mcp crate (`fconc-mcp`) and the worker crate `fconc-fsim-worker`. Main grows from 12 to 20.
- M3 adds `fconc-fa-bridge` and `fconc-precast` (22). M4 adds `fconc-capital` and `fconc-company` (24);
  `fconc-company` is the split of the `fconc-gym::company` module.
- Each new crate is the split of a module that already exists (ADR-ATLAS-02), so the count grows without new
  boundaries being invented.

### 31.5 Governance checks (`xtask`)

| Check | Enforces | Gate |
|---|---|---|
| `check-runtime-ids` | INV-SUB-2, per closure per target | INT-AS-001 |
| `check-core-closure` | INV-SUB-1, ADR-SUB-12 | GATE-CORE-01 |
| `check-closure` | INV-SUB-8, per closure per target, by the §30.5 commands | GATE-CLOSURE-01 |
| `check-no-workflows` | INV-SUB-9; required-check registration in `repos.yaml` | GATE-REL-DSR-01 |
| `check-atlas-dag` | ADR-ATLAS-06: no edge to a crate below its required maturity | GATE-ATLAS-DAG-01 |
| `check-wire-lossless` | no exact field typed as a JSON number (P2 ADR-UNIT-14) | GATE-WIRE-LOSSLESS-01 |
| `check-suite-schemas` | FMT-SUITE-1 versions, compatibility, migrations; no Cx in a schema | GATE-SUITE-CONF-01 |
| `check-stack-use` | INV-SUB-3, G-STACK-LAB, the `doctor` call-site witness | INT-AS-001 |
| `check-lifts` | INV-SUB-7, P-7 | GATE-LIFT-01 |
| `check-provenance-unread` | INV-PROV-1: no admission, scoring or promotion path reads `AgentProvenance` | GATE-PROV-01 |
| `check-scope` | the crate count and the WIP alarm | GATE-SCOPE-01 |
| `check-contracts` | `CONTRACT.md` headings; refusal-to-crate rows | GATE-CONTRACT-01 |
| `check-layers`, `check-modules` | the dependency law; module boundaries | GATE-CONTRACT-01 |
| `check-sealer-isolation` | ADR-ATLAS-03 on every agent-facing binary | GATE-SEAL-01 (§27) |
| `check-fa-link` | INV-FAB-1 | GATE-FA-02 |
| `check-fq-schema` | FC's FQ schema copy against pinned sibling digests | GATE-FQ-IFACE-00 |
| `matdb-parity` | FC reader against frankensim's `xtask matdb-pack` (pinned Oracle binary M1, worker M2) | GATE-MATDB-01 |
| `gen-refusals`, `gen-verbs`, `gen-flags`, `gen-closure-table` | generated registries; the one-ZST flags | GATE-CONTRACT-01 |

### 31.6 Solver admission and refusals (block 450–459)

```rust
// fconc-solve (core). Every solver returns this; fconc-verify re-checks every certificate in checked, reduced
// rationals under a bit-length budget (GPR A14; IR-23). A negative or unbounded claim without its certificate
// is unrepresentable: the oracle and plug-in boundary maps it to Unknown and refuses 458.
pub enum SolveOutcome<S> {
    Optimal    { sol: S, cert: OptimalityCert },        // primal + dual (or potentials), equal objectives
    Feasible   { sol: S, bound: Bound, cert: FeasibilityCert }, // a gap is claimed only against Bound::Verified
    Infeasible { cert: InfeasibilityCert },             // LpFarkas{y} | ClosedTree{leaves} | NetworkCut{s_set}
    Unbounded  { point: S, ray: Ray, cert: UnboundednessCert }, // feasible point + improving ray (family form)
    NoFeasibleFound { explored: SearchSummary, bound: Option<Bound> }, // incomplete search; never "infeasible"
    BudgetExhausted { incumbent: S, bound: Bound },     // WorkBudget hit or shell cancel, with an incumbent
    Unknown    { claimed: ClaimedKind, reason: UnknownReason, incumbent: Option<S>, bound: Option<Bound> },
    Refused(Refusal),                                   // NaN, bad weight, overflow, size cap
}
pub enum Bound {
    Verified  { value: Rational, cert: BoundCert },      // rational dual bound, or a closed subtree's bound
    Heuristic { value: f64, source: BoundSource },       // Lagrangian subgradient, PDLP f64 dual, …; never a gap
}
pub enum UnknownReason { ExactVerifyBudget, CertificateRejected, NumericalTrouble, UncertifiedClaim }
```

**Certificate forms per family** (DESIGN; every check is exact rational arithmetic, normalized to lowest terms,
with a registered bit-length and pivot budget whose exhaustion yields `Unknown{ExactVerifyBudget}` and 457):
- **LP optimal.** Primal x and dual y with Ax ⋚ b, bounds, sign-correct dual feasibility of the reduced costs and
  cᵀx = bᵀy (or the bound-shifted form), all exact.
- **LP infeasible.** A Farkas ray: for {Ax ≤ b}, y ≥ 0 with yᵀA = 0 and yᵀb < 0 (bounded variables enter as rows).
- **LP unbounded.** A feasible point x₀ and a ray r with Ar ≤ 0, bounds respected and cᵀr < 0 (minimization).
- **B&B (bounded, std-only).** A closed branch tree whose every leaf carries an LP Farkas ray (infeasible leaf), an
  integer-feasible incumbent, or a verified dual bound ≥ the incumbent (pruned leaf); optimality and infeasibility
  are both claims about the whole closed tree (Pattern: VIPR-style MIP certificates, FACT[U]).
- **MILP unbounded.** An integer-feasible point plus a ray scaled to integers on the integer coordinates, so
  x₀ + k·r is feasible for every k ∈ ℕ and the objective decreases.
- **Network simplex.** Optimal: node potentials with every reduced cost of the right sign. Infeasible: a node set
  S whose net supply exceeds the capacity of the arcs leaving it (a cut certificate).
- **PDLP and decomposition.** `Feasible` with a rationally re-checked primal and a `Bound` that is `Verified`
  only when its dual is rationally re-checked; otherwise the bound is `Heuristic` and no gap is claimed.

| Family | Production solver (`fconc-solve`) | Oracle | Gate |
|---|---|---|---|
| raw mix; mix proportioning | f64 simplex + exact rational re-check of the basis | HiGHS, fsci | GATE-SOLVE-01 |
| FC-2 campaign | outage enumeration × lifted PDLP + fix-and-relax; B&B residue | HiGHS MILP | GATE-SOLVE-02 |
| silos, vessels, beds, siting ≤ 200 binaries | std-only bounded B&B under `WorkBudget` | HiGHS MILP | GATE-SOLVE-03 |
| replenishment; national flow | lifted integer network simplex | fnx, HiGHS LP | H-NS-SCALE-A/B |
| FC-1 dispatch | rolling insertion/repair; `assign`; exact small oracles | fsci assignment | §19 |

| Code | Name | Exit | Fires when | Fix |
|---|---|---|---|---|
| FCONC-REF-450 | SolverUnadmitted | 3 | solver not admitted for the family | use the admitted solver |
| FCONC-REF-451 | SolveBudgetExhausted | 4 | `WorkBudget` hit; incumbent and bound returned | raise budget or accept |
| FCONC-REF-452 | GapAboveBound | 4 | verified gap above the claim's registered bound | label `heuristic` |
| FCONC-REF-453 | CertificateRejected | 8 | `fconc-verify` cannot re-check the certificate | report a solver defect |
| FCONC-REF-454 | InfeasibleCertified | 3 | empty feasible set, proved by a verified Farkas ray, cut or closed tree | relax the named rows |
| FCONC-REF-455 | SolverInputRefused | 3 | NaN, bad or missing weight, overflow, size cap | fix the named input |
| FCONC-REF-456 | OracleAnswerCited | 3 | an oracle output offered as an answer | use the production solver |
| FCONC-REF-457 | ExactVerifyBudget | 4 | exact re-check exceeds its arithmetic budget | label it unverified |
| FCONC-REF-458 | UncertifiedNegativeOutcome | 8 | "infeasible" or "unbounded" without a verifiable certificate | report `NoFeasibleFound`/`Unknown` |
| FCONC-REF-459 | HeuristicBoundAsVerified | 3 | a `Heuristic` bound cited as a gap, optimality or "exact" claim | cite it as heuristic |

Codes 460–469 are reserved for the §19–§21 solver refusals, 470–479 are the FC-2 supply-chain solver refusals
(§13–§17; IR-01), and 480–499 are unassigned. Missing weights are never
defaulted. The 42 `unwrap_or(1.0)` sites in `fnx-algorithms/src/lib.rs` at `efbec544` (B1:174; E178) are the
silent-default class that 455 refuses.

### 31.7 What an agent sees and may do

- **Verbs.** `fconc atlas list` (crates, layers, milestones, contract digests); `fconc atlas check` (runs the
  read-only checks and returns refusals with file and line); `fconc contract show <crate>`;
  `fconc solve rawmix|campaign|flow|site --budget <n>` (returns `SolveOutcome` and the certificate digest);
  `fconc solve verify <cert>` (the rational re-check alone, offline); `fconc solve explain <id>` (read only: the
  rows of an infeasibility certificate's Farkas ray or cut, or a closed tree's leaves, with their names; M1, with
  `fconc-solve`).
- **Envelope fields.** `solve{family, solver_id, outcome, gap, bound_kind ∈ Verified|Heuristic, cert_digest,
  budget_used}` and
  `contract{crate, digest, implemented_parts}`, where `implemented_parts` counts the seven parts of §0.5.
- **`next_actions`.** After 451 or `NoFeasibleFound`: re-run with `--budget` doubled, or accept the incumbent as
  `heuristic`; never report infeasibility. After 454: `fconc solve explain <id>` lists the rows in the Farkas
  certificate or the closed tree's leaves. After 456: the admitted solver's verb. After 457 or 458:
  `fconc solve verify <cert> --budget <n>`, and the outcome stays `Unknown` until it passes.
- **Worlds.** Solver verbs run in Sim, Replay and Shadow as agent-side planning. In Real they produce advice
  only, and a plan citing a solve must cite its certificate. No world lets an agent edit `solvers.toml`.

### 31.8 Gates, kills and OPEN items

| Gate | When | Pass rule and arithmetic |
|---|---|---|
| GATE-SCOPE-01 | M0–M1, every PR | main ≤ 12 (9 core + 3 shell) and ingest ≤ 2; `xtask`, labtests excluded |
| GATE-SCOPE-01 (after M1) | rolling 14 days | ≤ 8 main crates with commits; a breach warns (exit 4), never fails |
| GATE-CONTRACT-01 | M0, every PR | every crate has the five headings; 0 unowned refusals; 0 layer violations |
| GATE-ATLAS-DAG-01 | M0, every PR | 0 unsatisfiable atlas edges; FX-ATLAS-DAG-01 rejected on each old edge (535) |
| GATE-SOLVE-01 | M1 | smoke: 100 random raw-mix and mix LPs vs HiGHS, 100/100, \|Δobj\| ≤ 10⁻⁹ relative; plus the six families below |
| GATE-SOLVE-CERT-01 | M1 | ≥ 1,000 certificate mutants: 1,000/1,000 rejected; 458, 459 and 457 fire as specified |
| GATE-SOLVE-02 | M2 | 50 sampled FC-2 campaign instances vs HiGHS: ≥ 40/50 within a 2% gap; IE bands and the n = 100 resample below |
| GATE-SOLVE-03 | M2 | 50 registered B&B instances vs HiGHS: ≥ 45/50 within the stated gap; IE bands and the n = 100 resample below |
| H-NS-SCALE-A | M1 | lifted network simplex, one core: ≤ 1 s at 10⁴ nodes and 10⁵ arcs (B1:604) |
| H-NS-SCALE-B | M2 | warm-started multi-product national solve, 4.3 × 10⁴ nodes, 1.25 × 10⁶ arcs: ≤ 60 s |

- **GATE-SOLVE-01 families (M1; GPR A14).** Besides the smoke set, ≥ 20 instances each of infeasible, unbounded,
  degenerate, ill-conditioned (κ ≥ 10¹⁰), zero-objective and tiny-pivot (|pivot| < 10⁻¹²) LPs. Every returned
  certificate re-checks exactly; 0 negative outcomes pass without a certificate. The exactness claim is the
  rational re-check: the oracle comparison is a smoke check and never establishes it.
- **GATE-SOLVE-CERT-01 (M1; GPR A14).** A registered corpus of ≥ 1,000 mutants: a flipped dual sign, a perturbed
  primal that breaks one row, a shifted objective bound, a leaf removed from a closed tree, a ray with one
  Ar ≤ 0 row broken, and a `Heuristic` bound relabelled `Verified`. All are rejected, including mutants whose
  objective still equals the oracle's. Every uncertified negative outcome refuses 458; every heuristic bound cited
  as a gap refuses 459; rational re-checks normalize to lowest terms and stop at their budget with 457.
- **Arithmetic** (binomial; recomputed with `python3 -I`):
  - GATE-SOLVE-01 passes with P = 0.999¹⁰⁰ = 0.905 at a true per-instance rate of 99.9%, and 0.366 at 99%: it
    demands an exact solver.
  - GATE-SOLVE-CERT-01: 0 missed of 1,000 bounds the miss rate below 1 − 0.05^(1/1000) = 0.299% (one-sided 95%,
    DERIVATION).
  - GATE-SOLVE-02 passes with P = 0.991, 0.584 and 0.079 at true rates 0.9, 0.8 and 0.7.
  - GATE-SOLVE-03 passes with P = 0.962, 0.616, 0.219 and 0.048 at true rates 0.95, 0.90, 0.85 and 0.80.
  - H-NS-SCALE-B (TARGET) is set on the multi-product solve, not one single-commodity pass. B1:605's 30 s per
    pass at 30 subgradient iterations × 3 products would take 15–45 min (X2 premise 4; H-B1-J AMEND, ADJ §3).
    The 60 s on 4 cores is X2's proposed budget.
  - **Inconclusive versus failed** (GPR EM-28; IR-21; IR-28 G09; one-sided Clopper–Pearson upper bounds, exact
    binomial, DERIVATION, `python3 -I`). GATE-SOLVE-02 and GATE-SOLVE-03 are statistical rate gates, not
    known-answer gates, so their registry rows allow `InsufficientEvidence`. Each claim has one α ledger
    (IR-28 G02, D1): one-sided on the shortfall, spent as α_i = 2α₁/[i(i+1)] with α₁ = 0.025, so the total is
    0.05. The first sample of 50 spends α₁ = 0.025, the upper tail of a two-sided 95% interval, and the resample
    of 100 spends α₂ = 0.0083.
    - GATE-SOLVE-02 (registered rate 0.80). At n = 50 it passes at k ≥ 40 within the gap. k ≤ 33 has an upper
      bound below 0.80 (k = 33: 0.788), so the shortfall is established; 34 ≤ k ≤ 39 (k = 34: upper 0.805) is
      `InsufficientEvidence`. At n = 100 it passes at k ≥ 80, the shortfall is established at k ≤ 69 (k = 69:
      upper 0.796 at α_2; k = 70: 0.804), and 70 ≤ k ≤ 79 is `InsufficientEvidence`.
    - GATE-SOLVE-03 (registered rate 0.90). At n = 50 it passes at k ≥ 45; k ≤ 40 (upper 0.8997) establishes the
      shortfall and 41 ≤ k ≤ 44 is `InsufficientEvidence`. At n = 100 it passes at k ≥ 90, k ≤ 81 (upper 0.894;
      k = 82: 0.902) establishes the shortfall, and 82 ≤ k ≤ 89 is `InsufficientEvidence`.
    - A first `InsufficientEvidence` draws a fresh registered sample of 100, not the kill. That sample runs before
      the M2 review, and its outcome is the gate's M2 record.
    - A second `InsufficientEvidence` is terminal: an IE verdict (no kill; IR-28 G01). That family's "within the
      gap" claim stays refused, its plans ship as `CertLevel::VerifiedGap{gap}` (KILL-DECOMP's fallback, tested
      by GATE-SOLVE-CERT-01), and nothing else is quarantined.
  - **Power register** (FMT-POWER-1; IR-28 G02; `ie_allowed` for both gates). The design is n = 50, then a fresh 100;
    α as above; and a planning alternative 0.10 below the registered rate. GATE-SOLVE-02 establishes the shortfall at
    a true 0.70 with P = 0.316 at n = 50 and 0.451 at n = 100; at n = 100 it passes with P = 0.999 at 0.90 and 0.559
    at 0.80. GATE-SOLVE-03 establishes it at a true 0.80 with P = 0.556 and 0.638; at n = 100 it passes with P = 0.989
    at 0.95 and 0.583 at 0.90. The record prints the achieved n and the design power. A run below its registered n is
    not terminal: it continues to n, or KILL-DECOMP fires as `BudgetExceeded`.
- **KILL-DECOMP** (IR-21; IR-28 G09). Trigger: GATE-SOLVE-02 or GATE-SOLVE-03 fails at M2 with the shortfall
  established (on the sample of 50 or the resample of 100, bands above), or a run cannot reach its registered n
  by the M2 review. Class `ImplementationDefect` if any certificate is rejected, else `BudgetExceeded`: verified
  gaps above the claimed bound within the registered `WorkBudget`, or a run short of its n. Quarantine: the
  failed family's "within the gap" claims only (the 2% campaign claim for GATE-SOLVE-02; the stated-gap B&B
  claim for silos, vessels, beds and siting for GATE-SOLVE-03); the other families keep theirs. On
  `ImplementationDefect` no "exact" or gap claim that cites that family's certificates survives (§36.4, typed
  quarantine). Fallback: that family's plans ship labelled `heuristic` with their verified bound and gap
  printed, the state `CertLevel::VerifiedGap{gap}`, tested by GATE-SOLVE-CERT-01; an ADR chooses between
  UA-FSCI-1 and a MILP worker outside the core. Residual exit: the default (§36.4), with GATE-SOLVE-CERT-01 as
  the fallback's gate, so M2 exits with the Campaign desk and the B&B consumers advising on verified-gap plans.
  Reentry: the gate passes on a fresh registered sample, as a new record on the same α ledger.
- **Scope breach.** A PR that fails GATE-SCOPE-01 is refused (530). The only path past it is a lead ADR that
  amends spine §S8.
- **OPEN-FSCI.** Consume fsci-opt in the shell? Owner: FC lead; due M2; default: Oracle only.

| Code | Name | Exit | Fires when | Fix |
|---|---|---|---|---|
| FCONC-REF-530 | CrateCapExceeded | 8 | GATE-SCOPE-01 count exceeded through M1 | keep it a module |
| FCONC-REF-531 | ContractIncomplete | 8 | a `CONTRACT.md` heading missing, or a refusal with no owner | complete it |
| FCONC-REF-532 | LayerViolation | 8 | an edge points up a layer or across a module boundary | move the code |
| FCONC-REF-533 | WipAlarm | 4 | after M1, > 8 main crates changed in 14 days | finish before starting |
| FCONC-REF-534 | ImplementedUnbacked | 8 | "Implemented" claimed with < 7 parts | say "exists" or "planned" |
| FCONC-REF-535 | MilestonePrerequisiteUnavailable | 8 | an edge to a crate below its required maturity at that milestone | stage it (DI/TF/IV) |

**No-claims.** The atlas claims no build has run (no cargo was executed for this plan), no performance figure,
and no crates.io reservation. "Implemented" is claimed only through `implemented_parts = 7`. A
`DeclaredInterface` or `ToyFixture` level is never reported as a capability. No solver outcome is "exact",
"optimal" or "infeasible" without its re-checked certificate.

## 32. FrankenSim and the matdb cementitious expansion (UA-FSIM-*)

### 32.1 What it owns and the decisions it serves

- **Owns.** FC's matdb reader and `MaterialReceipt`; the FC-private `cemdb/` packs in seed-v1's TSV grammar and
  their `fconc_ext.tsv` extension (FMT-CEMDB-EXT-1); `registries/matdb_aliases.toml`; the KAT-FSIM suite; the
  worker-fsim lane; the UA-FSIM register. Also claim-level admission with correlation groups and joint
  constraints (ADR-MATDB-04; GPR A18) and the per-operation rights screen for packs (ADR-MATDB-05; GPR A16).
- **Decisions served.** Which material number a kernel may use, inside which validity box; what goes upstream
  and what stays FC-native; whether FC may ever Consume an fs-* crate; which claims of a pack a given consumer
  may use, and for which operation. This is the substrate under CAP-MATLAB (IR-25), whose experiments target
  the specific unadmitted claims in a consumer's dependency set.
- **Base facts.**
  - FACT: "the accepted work is the menu …: compile repairs, Component implementations for existing physics
    owners, adapters, the kernel slices, card data, and oracle tests for existing leaf laws"
    (`frankensim/AGENTS.md:262-265` @ `32190942d`; MOR C016).
  - FACT (MOR C017, PARTIALLY SUPPORTED as corrected): card data and oracle tests are on the menu; 24 seed-v1
    manifests landed 2026-11-10 to 11-25; "MINING_*-style Markdown guides are not named on the menu or in the
    bead", so guide acceptance "needs maintainer confirmation"; new cement leaf laws are not clearly on the menu.
  - FACT (MOR C020, E144–E164): seed-v1 holds zero clinker-phase and zero SCM packs; 6,218 of 6,397 property rows
    (97.20%) carry `unstated` uncertainty; `compression-strength` (12 manifests) and `compressive-strength` (22)
    coexist; Bogue is biased against the certified SRM (KAT-4).
  - FACT: the uncorrected Bond model refuses P80 < 70 µm (`fs-material/src/comminution.rs:68`, text at
    `:199-200`; E138).
  - FACT (frankensim working tree, 2026-11-28, not the P-9 pin): material-tsv-v1 admits `observation`,
    `scalar`, `curve`, `uncertainty`, `validity`, `frame` and `joint` records, and a `joint` record carries an
    observation, a block id, members, a covariance and an optional correlation (`xtask/src/matdb_pack.rs:17-24`,
    `:547-554`). Across seed-v1's TSVs there are 0 `joint` records and 2,735 `observation` records; uncertainty
    kinds are unstated 6,218, absolute 172, relative 5 and bounded 2, which is 6,397 rows (an `awk` count over
    `data/matdb/seed-v1`). So the grammar can carry correlation, the corpus carries none, and an absent `joint`
    record means "correlation unstated", never "independent" (GPR A18).

### 32.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Laws upstream as new leaf laws | REJECT | laws stay FC-native in `fconc-materials` | C017; C018 |
| Guides as the first upstream deliverable | AMEND | non-blocking CAP ask UA-FSIM-21 | C017; ADJ §3 |
| Card data and oracle tests upstream | SURVIVE | the upstream contribution | C016 |
| Consume fs-matdb or fs-material | KILL (until gate) | Data read by FC's own reader | C009 |
| `StandardConformance` evidence colour | DROP | UA-FSIM-20 withdrawn | ADJ §3 |
| Restricted sources (Life-365, ConcreteWorks) | Pattern | no code or data copied | C019 |

### 32.3 Decisions

- **ADR-MATDB-01: the routing rule.** Card data and oracle tests go upstream as packs and tests. Laws (Bogue,
  hydration α(t_e), strength–age, the fine-grinding correction) stay FC-native, rung 0, each with a validity box.
  Packs not yet accepted live in FC-private `cemdb/`, same grammar. Sources with restrictive terms are Pattern;
  CEMDATA18 terms are OPEN (C019).
- **ADR-MATDB-02: the reader contract.** FC reads `seed-v1/<pack>/{manifest,properties,interface}.tsv` at the
  P-9 pin, never compiled binaries (E152). It hashes each pack with BLAKE3 and refuses whatever the upstream
  compiler refuses. A `bounded` uncertainty row is refused as `matdb_pack.rs:2161` refuses it, never coerced to
  `absolute`. The two such rows are in `breath-woodwind-…/properties.tsv:19,24`, a pack FC does not consume.
  `unstated` uncertainty yields NoClaim for that claim only (KAT-14; ADR-MATDB-04). Every value used yields a
  `MaterialReceipt{pack, blake3, row, claim, alias_applied, validity_box, admission, rights, origin}`, where
  `rights` is the digest of the pack's `LicenceObligations` and `SourceRights` (ADR-MATDB-05) and `origin` is
  `Upstream{pin}` or `CemdbLocal` (KILL-UPSTREAM).
- **ADR-MATDB-03: the worker-fsim lane.** FrankenSim physics FC needs (conduction truth surfaces, solute
  transport, rheology) runs in `fconc-fsim-worker` (`workers/fsim/`, M2; its first program, §44.23, is M1 and is
  only shown, never consumed) and returns signed exchange objects, verified on import (550). Each object's certificate is a P2 FMT-CERT-1 with its determinism class and the
  digest of the `NumericProfile` it ran under; one without that digest refuses P2's 241 (P2 X8). Consume needs
  GATE-FC-FSIM-RECONV.
- **ADR-MATDB-04: admission is per claim, and uncertainty composes** (GPR A18). Each claim carries an admission
  status `Bounded{representation} | Unbounded | Unstated`, its support (S5), method (S3), correlation group (S2,
  or the upstream `joint` block where one exists) and the joint constraints it takes part in: an oxide analysis
  lies on the composition simplex (each fraction ≥ 0, Σ oxides + LOI = 1 within the stated closure) and a phase
  set must balance its oxides. Every consumer (a card, kernel or sealed-world parameter) declares a claim
  dependency set. A pack is usable for that consumer when every claim in the set is admitted, so one unsupported
  claim no longer withholds an unrelated well-supported scalar; a missing claim is never substituted from another
  pack or a default (553). Three uncertainties stay separate through every transform: source (the claim's own),
  transformation (interpolation and model discrepancy, from the card's validity box and fit residuals) and
  decision (the consumer's propagated output). Claims in one correlation group are sampled jointly, never as
  independent marginals. When their correlation is unstated, the pair counts as one specimen's evidence, and a
  bound needing independence refuses (552). Why: shared specimens, batches, calibrations and literature fits make
  marginal draws produce impossible chemistry and intervals that are too narrow.
- **ADR-MATDB-05: pack rights are an obligation set plus a per-operation rights matrix** (GPR A16). This
  replaces the one-dimensional licence class. The types are P5B's, from §33.5 INV-DATA-2, so a pack and a public
  source are screened by one definition:
  - `SourceRights` gives each pack source a matrix over the nine `Operation`s: access, internal analysis,
    commercial analysis, adaptation, caching for reuse, redistribution of the source, publication of a produced
    work, redistribution of a database and redistribution of a derived database. Each cell is a `Right`:
    `Granted | GrantedWith{obligations} | RequiresPermission{grant} | Unknown | Denied{basis}`.
  - `WorkKind` separates source material, database, derived database, collective database and produced work,
    where the licence does.
  - A derived value carries `LicenceObligations`: the union of every contributing source's attribution, notice,
    share-alike, non-commercial and contractual obligations, never a maximum, and the per-operation meet of their
    rights.
  - Confidentiality is a separate `ConfLabel` (IR-15), not a rung.
  - An operation whose met right is `Denied`, `Unknown`, or `RequiresPermission` with no recorded grant refuses
    on the matdb lane (548), which owns every matdb-pack rights refusal (IR-27 F09). The data-lane
    analogues are P5B's 253 (`Denied` or ungranted) and 275 (`Unknown`), both exit 3 like 548. An `Unknown` is
    never replaced by a stricter but unrelated label.
  - FC's own use of a pack in sealed worlds, calibration or product advice is commercial analysis by default, so
    an NC source needs a recorded permission grant.
- **INV-MATDB-1.** Every material number in a kernel input traces to a `MaterialReceipt` or an FC-native law with
  a registered validity box. No literal constant stands in for a pack value.
- **INV-MATDB-2.** A query outside a card's validity box, across reference sets, or through an unregistered alias
  refuses; it never extrapolates (KAT-3, KAT-9, KAT-13).
- **INV-MATDB-3.** A consumer uses only claims in its declared dependency set, and only when each is admitted;
  claims in one correlation group are drawn jointly and stay inside their joint constraints (ADR-MATDB-04).
- **INV-MATDB-4.** Every output's obligation set is the union of its sources' sets, and every operation on it is
  evaluated per source in the rights matrix (ADR-MATDB-05).

### 32.4 P0 card families (packs plus oracle tests)

| Family | Content | Licence | KATs | Ask |
|---|---|---|---|---|
| KILN_FUELS | 14 fuels, 40 CFR 98 Table C-1, Subpart H constants | US Gov, public domain | KAT-10, -11 | UA-FSIM-13 |
| CALCINATION | NBS-1989 CO₂(g); calcite and CaO high-T cp | NBS/NIST | KAT-1, -2, -3, -12, -18, -19 | UA-FSIM-2a |
| HYDRATION | isothermal calorimetry series; equivalent-age oracle | per pack | KAT-5 | UA-FSIM-6 |
| STRENGTH_AGE | UCI compressive strength; BOxCrete | CC BY 4.0 (E339); MIT (E340) | KAT-13, -15 | UA-FSIM-11 |

Zenodo pack licences are FACT[U] until read (X2 §2.4). UCI and BOxCrete are the guaranteed P0 strength sources.
Guides such as `CEMENT_KILN_FUELS.md` go with the packs as optional documentation (UA-FSIM-21); no gate or
milestone waits on a guide.

### 32.5 Known-answer tests (canonical ids KAT-FSIM-nn = R3 §6.4 KAT-nn; 18–21 are FC's, GPR D10, D15)

| KAT | Asserts | Expected (anchor) |
|---|---|---|
| 1, 2 | single-set calcination ΔH°₂₉₈; CO₂/CaO, CO₂/MgO | 178.321 kJ/mol (mixed 178.308); 0.784799; 1.091928 |
| 3 | a mixed-reference reaction refuses or is declared mixed | refusal (545) |
| 4 | Bogue on SRM 2686a oxides vs certified QXRD | C₂S 13.78 vs 18.68 ± 1.42: −4.90, **outside U** |
| 5 | `ShiftedMobility` = C1074 equivalent age (40 kJ/mol, 293.15 K) | 2.85230 d isothermal; 1.78733 d ramp |
| 6, 16 | Fick erfc, D = 10⁻¹² m²/s, x = 50 mm; D(t) with m = 0 | 0.20813 at 25 yr; 0.37344 at 50 yr; equality |
| 7, 8 | Buckingham–Reiner identities; Janssen asymptote | identities; 147.10 kPa |
| 9 | Bond domain at a 40 µm product | refusal, exact upstream message |
| 10, 11 | Table C-1 products; Eq. H-3 on SRM 2686a with ncCaO = ncMgO = 0 (unknown for the SRM) | petcoke 3,386.6 kg/t; 555.63 kg CO₂/t; 544.71 at 1 mass-% ncMgO (P3A KAT-KILN-03) |
| 12 | calcite-derived CaO contribution only (all CaO from calcite, 298.15 K, nothing else) | 2.038 GJ/t clinker |
| 13, 14, 17 | cross-w/c and cross-age refuse; `unstated` → NoClaim; no static from dynamic modulus | refusals |
| 15 | ACI 209 strength–age, a = 4.0 d, b = 0.85 | f(28)/f₂₈ = 1.0072, not renormalized |
| 18 | KAT-12's feed with the same final oxides, 0.50 points of its CaO non-carbonate | 2.0221 GJ/t (−0.0159) |
| 19 | KAT-12's feed with MgO 4.81% from magnesite: separate heat and CO₂ terms | +0.1200 GJ/t; +0.052522 t CO₂/t |
| 20 | aging D(s) = D₀(s/t₀)^−m, Θ = ∫D ds, ages 1 → 25 yr, C_i = 0; m = 0, 0.5, 1 | Θ = 24, 8, 3.218876 D₀·yr; C/C_s = 0.19890, 0.02607, 0.00045 |
| 21 | KAT-20's terminal shortcut D(25) × 24 yr at m = 0.5 | 4.8 D₀·yr, C/C_s = 0.00407: must fail against 0.02607 |

- **KAT-4 is mandatory and asserts disagreement.** The probe (`b1_known_answers.py`, `python3 -I`) gives C₃S
  64.24 vs 63.35 ± 1.29 (inside U), C₂S −4.90 and C₃A +1.17 points (both **outside U**), C₄AF 11.11 vs
  10.76 ± 1.44 (inside). The test passes only if FC labels Bogue output as a *potential* composition and refuses
  to report it as a phase measurement (544).
- **KAT-5 is an equivalent-age oracle, not a maturity claim.** MOR C015 (PARTIALLY SUPPORTED, as corrected):
  "The dose r_ref·∫dt/a_T with the Arrhenius shift … is algebraically the C1074 equivalent-age (Arrhenius/FHP)
  integral when r_ref = 1 s⁻¹. Evaluating that kernel reproduces R3's closed-form KAT-5 targets … What is
  missing is an executed test of the Rust code, coefficients, and the Nurse-Saul (linear) form." Until that
  test runs upstream (UA-FSIM-6), FC computes equivalent age with its own kernel, uses `ShiftedMobility` only as
  the oracle it is compared against, and refuses to cite it as a maturity method (547).
- **KAT-12 is the calcite-derived CaO contribution, not a duty** (GPR D10; DERIVATION, `python3 -I`). For SRM
  2686a (CaO 64.09%, MgO 4.81%), 0.6409 × 10⁶ g ÷ 56.0774 g/mol × 178.321 kJ/mol = 2.038003 GJ/t clinker. The
  stated assumption is that all stipulated CaO arises from calcite at the reference temperature and every other
  reaction is excluded. It is never reported as total chemical duty, net clinker reaction heat or kiln duty (554).
  - KAT-18: two feeds with the same final oxides but 0.50 points of non-carbonate CaO in one differ by
    0.0159 GJ/t, so an oxide analysis alone does not fix the calcination term.
  - KAT-19: magnesite adds 0.120047 GJ/t of heat and 0.0481 × 1.091928 = 0.052522 t CO₂/t clinker. Its
    ΔrH° = 100.591 kJ/mol is FACT[U] (NBS-1982 ΔfH°: MgCO₃ −1,095.8, MgO −601.70, CO₂ −393.509 kJ/mol) until the
    CALCINATION card pins it from one reference set (UA-FSIM-2a, -5; KAT-3); the KAT asserts the separate term and
    re-derives its value from the card.
  - Clinker-phase formation, dehydroxylation, free moisture, sensible heat, phase changes, losses and heat
    recovery are separate terms of the reaction-extent ledger, which P3A §14 owns. The KAT is its oracle, and
    P3A's KAT-KILN-04 (10% of the CaO non-carbonate: 1.834 GJ/t) is checked against the same kernel.
  - KAT-1, -2, -12, -18 and -19 use the formula registry's one atomic-weight table (IR-22): CaO 56.0774, MgO
    40.3044 and CO₂ 44.0095 g/mol. So KAT-2's CO₂/CaO pin is 44.0095/56.0774 = 0.784799 (DERIVATION). The earlier
    pin, 0.784771, was the value at Ca 40.08 (P3A §14.4); against the registry it must now fail.
- **KAT-20 and KAT-21 extend KAT-16 to nonzero aging** (GPR D15). The m = 0 equality cannot catch the likely
  mistake, inserting the terminal instantaneous D(t) into D × t. For spatially uniform D(s) = D₀(s/t₀)^−m the
  clock is Θ = ∫D(s)ds. Together they are P3B's FX-MAT-CHLORIDE-01, one fixture owned by §18.7 (ADR-MAT-16) and
  run here as the KAT-FSIM oracle: against FC's kernel now, and against UA-FSIM-4 when it lands. It states
  exposure start (material age 1 yr), end (25 yr), a fixed C_s and zero initial chloride, with D₀ = 10⁻¹² m²/s at
  t₀ = 1 yr and x = 50 mm. The m = 1 limit is ln 25 = 3.21888 D₀·yr, and Θ approaches it from above as
  m → 1⁻: m = 0.999 gives 3.22406 and m = 0.9999 gives 3.21939 D₀·yr (DERIVATION). Typed
  `InstantaneousDiffusivity` and `ApparentDiffusivity` keep a fitted apparent coefficient from entering as D(t).
  Nonlinear binding, spatial variation and a varying C_s stay separate numerical tests.
- **Bond and raw meal.** The probe fits RRSB through two sieve residues (R90/R200, FACT[U] industry practice).
  10%/1.0% gives P80 = 59.6 µm and 12%/1.5% gives 65.2 µm: both refused. 15%/2.0% gives 75.1 µm and 18%/2.5%
  gives 84.2 µm: inside. Raw meal straddles the 70 µm boundary; finished cement (Blaine 350–450 m²/kg, FACT[U])
  is always below it. FC never calls Bond outside its domain (543). Fine grinding is FC-native (§15) until
  UA-FSIM-7 lands.

### 32.6 Schema asks without blocking

FC implements S1–S7 (B1 §6.8.4, extended) in `cemdb/<pack>/fconc_ext.tsv`, header `fconc.cemdb-ext.v2`, so the
matdb compiler, which refuses unknown records, never sees them:
- S1: each source's `SourceRights` matrix, `WorkKind` and obligation set (ADR-MATDB-05), replacing v1's licence
  class with its commercial and derivative flags (GPR A16; UA-FSIM-9).
- S2: distribution family, coverage factor k and correlation group, with the group's covariance where known.
- S3: method precision (UA-FSIM-8). S4: the alias table with a ratchet (UA-FSIM-11).
- S5: measurand support (specimen, in-place, material). S6: derived-claim provenance.
- S7 (new; GPR A18): per-claim admission status and joint constraints (the composition simplex, oxide–phase
  balance), so claim-level admission (ADR-MATDB-04) reads them without touching upstream TSVs.

The rights screen evaluates `(source, operation)` for every contributing source. It refuses an operation whose
met right is `Denied`, `Unknown` or an ungranted `RequiresPermission` (548). The old rule "NC or ND allowed for
internal Sim" is withdrawn (GPR A16): NonCommercial concerns the purpose of the use, and FC's internal use is
commercial analysis by default. A
no-derivatives term is read per operation, since it does not forbid every private adaptation. Paid or restricted
terms set caching per grant, never by a universal no-cache rule (E153, E155). v1 files are read as v2 with S1's
cells `Unknown` and S7 absent, so every v1 claim stays refused until reviewed.

### 32.7 Upstream asks (UA-FSIM-*, R3 §9 numbering; menu fit per C016/C017)

| Ask | Type | Priority | Content |
|---|---|---|---|
| UA-FSIM-13, -2a, -11, -6 | CARD, ORC | P0 | fuels; calcination; aliases; oracle tests incl. KAT-5, -6, -7, -9 |
| UA-FSIM-12, -9 | INFRA | P0, P1 | one asupersync id, no `../../../`; machine-readable licence |
| UA-FSIM-5, -17, -8 | CARD | P1 | clinker-phase thermochemistry; SCM composition; method precision (with FQ) |
| UA-FSIM-14, -18, -15 | CARD (+ORC) | P2–P3 | refractories k(T); NASA-9 NO, NO₂, HCl; bulk solids and Janssen |
| UA-FSIM-19 | INFRA | P2 | register matdb-query, comminution, shifted-mobility maturity |
| UA-FSIM-1, -2b, -3, -4 | CAP | after v1 | hydration source; calcination endpoint; aging creep; D(t, T) |
| UA-FSIM-7, -10, -16 | CAP | after v1 | fine grinding; mixed convection; pumping lubrication layer |
| UA-FSIM-20 | — | withdrawn | `StandardConformance` colour (ADJ §3) |
| UA-FSIM-21 | CAP | non-blocking | `CEMENT_*` guides as pack documentation; optional |
| UA-FSIM-22 | INFRA | P2 | document or remove the 2 `bounded` rows the compiler rejects |
| UA-FSIM-23 | CARD, INFRA | P1 | `joint` records and per-claim admission (S7) in cementitious packs; decode the §35.10 corpus |
| UA-FSIM-24 | CARD (+ORC) | P1 | single-set ΔH°_r for clay dehydroxylation, clinker-phase formation and magnesite decomposition |
| UA-FSIM-25 | CARD | P2 | SCM family cards: silica fume (C1240), ground-glass pozzolan (C1866), metakaolin/calcined clay, harvested ash |

R5's `TestMethodContext` ask (R5 UA-FSIM-1) folds into UA-FSIM-8. No UA-FSIM ask blocks an FC milestone.
UA-FSIM-24 is P3A's OPEN-KILN-7 (E144: matdb has a calcination reaction and none of the others). Each enthalpy
comes from one reference set, like KAT-1, so the reaction-extent ledger (P3A §14) can sum the terms without a
mixed-reference refusal (545). KAT-19's magnesite term then re-derives its value from the card. Until then P3A
keeps the calcite term only. UA-FSIM-25 is P3A's OPEN-SCM-5 under ADR-SCM-04: each family gets its own card,
with its composition, reactivity evidence and standard pin. Generic SCM composition (UA-FSIM-17) does not stand
in for them, and until the cards land the families stay `Uncalibrated` in FC, with no claim.

### 32.8 What an agent sees and may do

- **Verbs.** `fconc matdb query <key> [--axes …]` (value, uncertainty, validity box, receipt);
  `fconc matdb packs [--consumed]`; `fconc matdb verify` (digest parity, KAT refusals);
  `fconc kat run [--family …]`; `fconc fsim submit|status|import <job>` (M2, the worker lane).
- **Envelope.** `material{receipt_digest, pack, claim, alias_applied, validity_box, admission, correlation_group,
  rights{obligations[], source_rights_digest}, origin, claim_status}`; `claim_status ∈ {Value, NoClaim, Refused}`, per
  claim. `fconc matdb deps <consumer>` lists a consumer's claim dependency set and the admission of each claim.
- **`next_actions`.** After 542: the nearest in-box query, or the FC-native law that covers the point. After 543:
  the FC finish-grinding card. After 546: `fconc matdb query` with the canonical key from the alias table. After
  548: the `Unknown`, `Denied` or ungranted right and the permission grant that would cover it. After 551: the
  unadmitted claim and, where CAP-MATLAB applies, the `EvidencePlan` that would admit it (CAP-OBSERVE, §34).
- **Worlds.** Reads in every world. Sealed worlds substitute sealer-held truth parameters behind the same verbs,
  and a receipt names the world, so a Sim value is never cited as Real evidence. No agent writes `cemdb/` or the
  alias table; additions are lead beads with a refusal test.

| Code | Name | Exit | Fires when | Fix |
|---|---|---|---|---|
| FCONC-REF-540 | MatdbPackDigestMismatch | 8 | a pack's BLAKE3 differs from its pin | re-pin by bead |
| FCONC-REF-541 | BoundedUncertaintyRow | 3 | a `bounded` row is queried | wait for UA-FSIM-22 |
| FCONC-REF-542 | OutsideValidityDomain | 3 | the query leaves the card's validity box | in-box query or FC law |
| FCONC-REF-543 | BondDomainRefused | 3 | Bond is called with P80 < 70 µm | FC fine-grinding card |
| FCONC-REF-544 | BoguePotentialAsPhase | 3 | Bogue output reported as a measured phase | label it potential |
| FCONC-REF-545 | MixedReferenceSet | 3 | a derived value mixes reference sets (KAT-3) | single-set inputs |
| FCONC-REF-546 | AliasUnregistered | 3 | a key variant has no signed alias row | use the canonical key |
| FCONC-REF-547 | ShiftedMobilityAsMaturity | 3 | cited as a maturity method | FC equivalent-age kernel |
| FCONC-REF-548 | MatdbRightNotPermitted | 3 | a source's met right for the operation is Denied, Unknown or ungranted | record a grant or drop |
| FCONC-REF-549 | FalseFriendSource | 3 | a non-cementitious pack matched by name | cite the right pack |
| FCONC-REF-550 | WorkerExchangeUnverified | 8 | worker-fsim object fails signature or digest | re-run pinned worker |
| FCONC-REF-551 | ClaimDependencyUnadmitted | 3 | a claim in the consumer's dependency set is Unstated, Unbounded or refused | admit or measure it |
| FCONC-REF-552 | CorrelatedClaimsAsIndependent | 3 | claims of one correlation group combined as independent | sample the group jointly |
| FCONC-REF-553 | ClaimSubstitution | 3 | a missing claim filled from another pack or a default | declare and admit it |
| FCONC-REF-554 | PartialThermoTermAsTotal | 3 | KAT-12's calcite term reported as total duty, net reaction heat or kiln duty | use the full ledger |

### 32.9 Gates, kills and OPEN items

| Gate | When | Pass rule |
|---|---|---|
| GATE-MATDB-01 | M1 | 100% of *consumed* packs digest-equal to frankensim's compiler (pinned Oracle binary); KAT-13, -14, -17 refuse |
| GATE-MATDB-CLAIM-01 | M1 | FX-MATDB-CORR-01, -JOINT-01, -SUBSET-01 and -SUBST-01 pass as stated below |
| GATE-MATDB-LIC-01 | M1 | FX-LIC-MIX-01, -NC-01, -ODBL-01, -CACHE-01 and -UNK-01 pass; 0 coerced rights cells |
| GATE-KAT-FSIM-01 | M1 | all 21 KATs pass at their tolerances; KAT-4 records disagreement outside U |
| GATE-UPSTREAM-01 | M1 | the KILN_FUELS packs and one oracle test proposed upstream; response tracked |
| GATE-FC-FSIM-RECONV | any Consume | one asupersync id equal to FC's; no `../../../`; FC toolchain; pinnable alone |

- **GATE-MATDB-01 at M1 and M2** (GPR A13). At M1 the reference is frankensim's own `xtask matdb-pack` at the
  P-9 pin, run as a pinned binary in frankensim's own checkout outside every FC Cargo closure (Oracle posture,
  §30.4; INV-SUB-6); from M2 it runs through `fconc-fsim-worker` (§31.4). cemdb packs must also
  compile under the upstream compiler, so the local fallback stays grammar-equal (KILL-UPSTREAM).
- **GATE-MATDB-CLAIM-01 fixtures (M1; GPR A18).**
  - FX-MATDB-CORR-01: two strength measurements from one specimen with correlation unstated. The pair must count
    as one specimen's evidence, and a bound that halves the variance as if independent refuses 552.
  - FX-MATDB-JOINT-01: 10⁴ joint draws of an SRM 2686a-style oxide analysis. Every draw lies on the composition
    simplex (each fraction ≥ 0, Σ oxides + LOI = 1 within the stated closure); independent marginals refuse 552.
  - FX-MATDB-SUBSET-01: a pack with one admitted claim and one unrelated `unstated` claim serves a consumer whose
    dependency set excludes the second and refuses 551 for a consumer that includes it.
  - FX-MATDB-SUBST-01: a consumer missing a claim may not draw it from another pack or a default (553).
- **GATE-MATDB-LIC-01 fixtures (M1; GPR A16).**
  - FX-LIC-MIX-01: an output mixing CC BY, ODbL and contract-restricted sources carries the union of all their
    obligations.
  - FX-LIC-NC-01: internal commercial analysis of an NC source refuses 548 unless a separate permission record
    covers that operation.
  - FX-LIC-ODBL-01: an ODbL source used for a permitted produced work reaches the produced-work cell (permitted,
    with attribution and notice), not an undifferentiated forbidden ancestor.
  - FX-LIC-CACHE-01: caching is evaluated per source and operation; one source's no-cache term does not bind
    another's.
  - FX-LIC-UNK-01: an Unknown cell stays Unknown, and the operation refuses 548 naming that cell.

**Kill dispositions (IR-21; GPR R18, EM-28; IR-28 G01 as stated in §30.11).**

- **KILL-UPSTREAM** (rewritten; GPR R18). Trigger: the owner's frankensim work declines the first P0
  packs-and-test proposal, or has not landed it by M2. A declined guide never triggers it. Class `MissingAccess`
  for a delay, `PolicyIneligible` for a decline. Quarantine: the claim "upstream-accepted card" only, never the
  cementitious capability. Receipts carry `origin = CemdbLocal`, and nothing claims upstream qualification.
  Fallback: the cementitious cards in `cemdb/`, in the same grammar. This is the first-class state
  `MatdbOrigin::CemdbLocal`, with its own tests: upstream-compiler parity on the cemdb packs (GATE-MATDB-01), the
  KAT-FSIM suite, and GATE-MATDB-CLAIM-01 and -LIC-01. Residual exit: M2 exits with every consumed cementitious
  claim admitted from cemdb and labelled local. The asks stay open. Reentry: upstream lands the packs at a new
  pin; GATE-MATDB-01 then shows cemdb ≡ upstream digest-equal and the KATs re-run, as a new record that moves
  `origin` to `Upstream{pin}`. The decline or delay record stays.
- **KILL-FC-FSIM-CONSUME** (IR-21). Trigger: GATE-FC-FSIM-RECONV not met by M3. Class `PolicyIneligible`: Consume
  would break INV-SUB-2 or P-5. Quarantine: the Consume posture only. Fallback: Lift, Data and Worker, already
  gated by INV-SUB-6, GATE-LIFT-01 and 550. Residual exit: the default (§36.4), with the fallback's gates named:
  the disposition is recorded, no fs-* crate is consumed, and INV-SUB-6's check, GATE-LIFT-01 and the worker's
  550 verification are green. Reentry: GATE-FC-FSIM-RECONV passes at any later pin, as a new record; "for good" is
  withdrawn.
- **OPEN-MATDB-CAP.** Do cement leaf laws go into matdb after the v1 freeze? Owner: the owner, through the
  frankensim session; default: FC-native.
- **OPEN-FSQTY-0831.** Does fs-qty build on `nightly-2026-08-31`? Owner: FC lead at M2; default: the worker keeps
  `nightly-2026-07-06`.

**No-claims.** No upstream acceptance is claimed. No calibration of any FC-native law is claimed beyond its
KAT. Bogue numbers are potential compositions. Matdb support is pinned at `09fa00f3` and drifts only by bead.

## 35. Sibling seams: the franken_aggregates interface (UA-FQ-*), the franken_accounting bridge (UA-FA-*), other upstream asks

### 35.1 What it owns and the decisions it serves

- **Owns.** `fconc-wire::agg`, FC's own copy of four by-reference objects; the `CustodyTransferEvent →
  AggCustodyReceipt` adapter; the seam's use of P2's canonical `Mass` and of the shared `MoistureBasisBridge`
  (ADR-FQ-03; GPR A07, EM-09); `BinMoistureState`; `registries/seam_ownership.toml`; the golden fixtures. On the FA
  side: `fconc-runtime::fa_bridge` (crate `fconc-fa-bridge` at M3), the signed, durable intent outbox (FMT-FAINTENT-1;
  ADR-FAB-06; GPR A20), the versioned FA capability matrix (FMT-FACAP-1; GPR A19), the structured exit translation,
  and `fconc-wire::fa_intent`, which holds the FA types that the books side also names (`FaOutcome`, `IdemKey` and the
  rest; §35.4). Across the suite: the semantic-substrate schemas, their conformance packs and the end-to-end test of
  P2's lossless integer codec (§35.10; GPR A23, A08; IR-23). Book semantics are §25's.
- **Decisions served.** What crosses each seam and who owns it; who owns a pit that ships kiln feed and
  aggregate; how an FC fact becomes an FA summary; which asks FC files with which sibling.
- **Base facts.**
  - FACT: the sibling plan (`~/projects/franken_aggregates/COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md`,
    15,730 lines, SHA-256 `200515776dd12ece…`, 2026-11-28 19:26; not a git repository) contains franken_concrete,
    FrankenConcrete and fconc 0 times and "kiln" 0 times (`grep -c -i`). It excludes "cement and lime operations,
    except as competing demand for stone" (NONGOAL-5, `:617`); crushed stone goes "17 % cement" (`:283`).
  - FACT (MOR C041, VERIFIED): the boundaries are consistent and no shared interface contract exists; "Joint pits
    that ship both kiln feed and aggregate are an unassigned overlap, not a contradiction". C042 poses the
    ownership question.
  - FACT: `CustodyTransferEvent` (`:3600-3612`) has `lot_id`, `origin_entity_id`, `from_node`/`to_node:
    CustodyNodeId`, `as_weighed_wet_st: MeasuredOrAbsent<Qty>`, `moisture_claim`, `reconciled_dry_st`,
    `end_use_class` (an IRC §613 field, `:3518`) and `ticket_ref`. It has no product id, destination site or
    internal-transfer flag. `occurred_at` is a logical `AggTime{tick, phase, sequence}` (`:1184`).
  - FACT: sibling units are `TonUnit{Short, Metric}`, `MassState{AsWeighedWet, OvenDry, Ssd}`,
    `MoistureFractionBasis{WetBasis, DryBasis}` and `Qty{amount: ExactRatio, unit, state, denominator}`
    (`:1172-1182`).
  - FACT (MOR C040, REJECTED as a conflict): the DOJ "90-minute window" is a purchaser-stated limit, which
    C94/C94M-21 allows (E260); "a seam should model discharge limits per order". The sibling now holds the figure
    only in a source row (`:15710`).
  - FACT (MOR C013, PARTIALLY SUPPORTED): FA "cannot hold tonne or yd³ balances"; within one book its
    consolidation "does derive intercompany eliminations", but it does not eliminate unrealized profit on
    intercompany inventory, consolidate across books, or post eliminations. FA is RED (`README.md:16`) and pins
    asupersync `=0.5.0` (`Cargo.toml:64`) at `1a8b673b9`. Its `registries/exit_codes.toml` (schema 1) defines
    0 and 2–8; "`1` is never emitted".
  - FACT at the pin `1a8b673b9` (the lead re-read these files there with `git show` on 2026-11-29; GPR A19 read the
    same files at `f32c64a6`). The pinned catalog digest catches any later drift (507).
    Exit 4 means "Environment or open failure: no book, daemon unreachable, key file missing or wrong permissions,
    toolchain" (`exit_codes.toml:31-34`). `refusal_catalog.toml` has 157 refusal rows, each with one exit class:
    refusal 95, safety 22, conflict 12, usage 12, verification 11, foundation 3, environment 2. One numeric exit
    therefore covers different commit states. FA-REF-153 INTERNAL_PANIC (exit 5) says "a write either committed before
    the panic or did not" (`:349`). FA-REF-032 IDEMPOTENCY_CONFLICT (`:267`) and FA-REF-033 EQUIVALENCE_UNVERIFIABLE
    (`:275`, "resubmit the exact prepared bytes to get the recorded outcome") are both exit 6, as are FA-REF-052
    ALREADY_REVERSED and FA-REF-062 ALREADY_RESOLVED (`:451`, `:492`), whose effect already exists. The intercompany
    refusal text says unrealized profit "consolidation does not eliminate yet (fa-76hy)"
    (`crates/fa/src/consolidation.rs:206`).

### 35.2 Verdicts on method

| Candidate | Verdict | Role | Anchor |
|---|---|---|---|
| Shared wire crate with franken_aggregates | KILL (v1) | revisit after GATE-FQ-IFACE-01 | H-B1-G |
| By-reference exchange objects | SURVIVE, amended | the seam; FC owns bin moisture | H-B1-H |
| Mirror `CustodyTransferEvent` field for field | REJECT | an adapter with derived fields | X2 L13a; ADJ §3 |
| A seam-wide 90-minute default | REJECT | per-order limit, no default | C040; ADJ R-01 |
| FA linked as a crate | KILL | subprocess Worker only | C008; R4 §1.4 |
| Per-ticket FA posting | REJECT | monthly summaries | R4 §3; B7 503 |
| `MassLb(i64)` receipts with whole-pound rounding | REJECT (retired) | canonical `Mass` + `QuantizationEvent` | GPR A07; P2 ADR-UNIT-01 |
| FA exit translation by number alone | AMEND | (exit, FA-REF code) → commit state, retry | GPR A19 |
| A shared std-only suite types crate now | DEFER | schemas and conformance packs first (§35.10) | GPR A23; H-B1-G |

### 35.3 Decisions

- **ADR-FQ-01: by reference, no shared code.** FC reads content-addressed objects from a read-only `exchange/`
  root in the sibling's layout, `exchange/<format-id>/<digest>/` (`:11221`), and writes only to its own root. In
  gym worlds the sealer's exogenous aggregates service emits the same four objects, so the seam runs from M0.
- **ADR-FQ-02: an adapter, not a mirror.** `AggCustodyReceipt` is derived from `CustodyTransferEvent`. The three
  missing fields come from FC-side registries: `destination_site` from the `to_node` row in `seam_ownership.toml`;
  `internal_transfer` from whether `origin_entity_id` belongs to the FC company; `product_id` from the lot's
  product row. A field that cannot be derived refuses (568); nothing is guessed. UA-FQ-8 asks for them upstream.
- **ADR-FQ-03: FQ masses enter canonical `Mass` directly, with one shared `MoistureBasisBridge`** (GPR A07, EM-09;
  IR-23). `MassLb(i64)` is removed from the seam and from every FC type: P2 ADR-UNIT-01 rejected it, and it had
  returned here. A sibling `Qty{amount: ExactRatio, unit, state, denominator}` enters as `Mass(i128 µg)` by
  checked exact rational multiplication: 1 st = 907,184,740,000 µg, 1 t = 10¹², 1 lb = 453,592,370 and
  1 kg = 10⁹. This agrees with UA-FA-1's ST→KG 90718474/100000 (= 45359237/50000).
  - When the product lies on the µg lattice the conversion is `Exact`. When it does not (⅓ st is
    907,184,740,000/3 µg), the bridge records a `QuantizationEvent` (P2 §8/§12 owns the type) with resolution
    1 µg, the half-even rule, the input rational, the output and the residual.
  - A conservation-preserving split assigns the final quantum by a registered deterministic rule, so 1 µg split
    three ways posts 1, 0 and 0. A known quantization residual is never a physical-residual case (P2 ADR-CONS-01).
  - Source measurement precision stays as the source's uncertainty (P2 ADR-UNIT-05: ± half the last printed digit
    when undeclared), and no new pound rounding is imposed. A pound figure is a display projection at a declared
    `Resolution` (P2 ADR-UNIT-03). Intermediates are checked: an overflowing product refuses and never saturates,
    and a rational carries a size budget.
  - Moisture uses one `MoistureBasisBridge`, shared with P2 §8.5. It converts ratios only, between
    `MoistureFraction::DryBasis` (water over dry solids) and `WetBasis` (water over wet total): m_d = m_w/(1 − m_w)
    for m_w ∈ [0, 1), and m_w = m_d/(1 + m_d) for m_d ≥ 0, on exact rationals. So 5% wet basis is 1/19 = 5.263%
    dry basis (DERIVATION). A ratio conversion never converts a mass. A mass split needs a ratio and a declared
    mass state: dry solids D = W − M_water when the water mass is measured, or D = W × (1 − m_w) with a
    `QuantizationEvent` when it is not. An out-of-domain ratio, or a ratio bridge applied to a mass, refuses
    (570). No implicit cast exists (561, 565).
- **ADR-FQ-04: no time limit crosses the seam.** Fresh-concrete age and discharge limits are FC contract terms:
  each order carries `purchaser_discharge_limit_min: Option<u16>` or a producer-stated limit printed on the ticket.
  The seam has no global default (564); 90 min is a typical purchaser value in scenario priors only.
- **ADR-FQ-05: joint pits follow the parcel's custody destination.** See §35.5.
- **ADR-FAB-01: FA is a subprocess.** `fa --json` and `fad` run as a Worker at a pinned rev with binary and
  exit-table digests (P-6). No `fa*` package in any FC lock (INV-FAB-1, R4 INV-FCONC-ACCT-1). FA ticks come
  only from its `DaemonClock` (`fa-time/src/instant.rs:209, 239`; R4-E027), so Sim books need UA-FA-14 or
  explicit reversals. M0–M1 have no FA dependency (B7 §6.7).
- **ADR-FAB-02: a signed, durable outbox and one structured exit translation.** Every posting is an FMT-FAINTENT-1
  intent in FC's ledger, keyed `fconc1:<book>:<slot_kind>:<site|market>:<family>:<period>:g<gen>:p<part>`, with a
  BLAKE3 MMR `source_digest`, ≤ 128 rows, ≤ 32 legs and ≤ 8 KiB (R4 §3). FA outcomes translate by the structured
  table in §35.6 (ADR-FAB-05). The outbox survives a crash at every boundary (ADR-FAB-06). The idempotency key and
  the identical-byte retry are the core of the design and are kept unchanged.
- **ADR-FAB-03: FA carries what C013 allows.** Reviewed money summaries, plus HOUR and EACH statistical
  quantities. Tonne and yd³ balances, UPI eliminations and cross-book consolidation stay in FC's books layer
  (§25), labelled "not FA-booked", until UA-FA-1 and UA-FA-3 land. FA does not run in every episode (R-09).
  This boundary is corroborated by FA's own source (§35.1; GPR A19) and is kept. A treatment is posted through
  FA only when its FMT-FACAP-1 row has passed its joint fixture (P3C ADR-BOOKS-06; IR-26). `internal_transfer`
  alone never decides JV, minority or consolidation-basis treatment (P3C X9).
- **ADR-FAB-04: FA treatments are admitted capability by capability** (GPR A19; IR-26 L2). There is one FA
  capability matrix: `registries/fa_capabilities.toml` (FMT-FACAP-1), gated by GATE-FA-CAP-01 (M3). P3C's
  FMT-FA-CAP-1 is retired into it. It is a versioned matrix, and each row gives:
  - the capability, and for a financial treatment its P3C `FinTreatment` variant;
  - its source evidence (`path:line @ rev`);
  - the joint FC+FA fixture it needs, and the books-side evidence: a P3C GATE-BOOKS-FACAP-01 fixture with its pack
    oracle, computed to the cent;
  - its admitted scope, the fallback and the owning work item;
  - its IR-21 `maturity`: `DeclaredInterface | ToyFixture | IndependentVerifier | AdmittedProduction`.

  P5A owns the file, its seam columns and the transport rows. P3C §25.3 contributes the treatment rows.
  Maturity moves only by gate:
  - to `ToyFixture` when the joint fixture runs against the scripted FA double;
  - to `IndependentVerifier` when FA's certificate at the pinned rev matches the books-side pack oracle
    (GATE-BOOKS-FACAP-01 together with GATE-FA-CAP-01);
  - never to `AdmittedProduction` in this program (IR-11).

  A treatment moves from §25's local pack into FA only after its fixture passes at the pinned rev. An FA
  treatment claimed before then refuses 576 at the seam, and 576's fix is the local pack. A report that claims a
  treatment above its row refuses P3C's 771. Physical custody, legal title, intercompany relationship,
  consolidation perimeter, transfer price and unrealized margin are six separate fields. The seam's
  `internal_transfer` boolean decides none of the treatments for joint ventures, minority ownership or a different
  consolidation basis.
- **ADR-FAB-05: FA outcomes translate by (exit, FA-REF code), not by number** (GPR A19). The bridge pins
  `exit_codes.toml` and `refusal_catalog.toml` by digest (P-6). Each pair maps to an FC exit, a `CommitState
  {NotCommitted, Committed, Unknown}` and a `Retry {Never, AfterOperatorFix, AfterBackoff{max}, ReconcileFirst}`.
  Unknown commit state always reconciles before any retry, and the only reconciliation is identical-byte
  resubmission. That returns the recorded outcome (FA-REF-033's documented semantics), and UA-FA-11's key lookup
  replaces it when it lands. A pair outside the pinned tables is exit 9 (508).
- **ADR-FAB-06: the outbox and FC's exchange root are crash-consistent** (GPR A20; IR-23). P2's ADR-LEDGER-06
  owns the four-step commit protocol (stage, root-last publish, journal, outbox) and its recovery classes. This
  ADR is the FA side that P2 assigns to §35. It refines P2's `OutboxState` into one state machine, P5A's
  `FaIntentState` (§35.4; renamed from `OutboxState` so the two crates' types never share a name, IR-28 G04),
  whose every transition is a journal entry: `Prepared → Staged → Committed → Submitted{attempt, request_digest} →
  Posted{fa_ref} | Refused{fa_code} | Unknown → Reconciled`. P2's `Pending` is the first three states, `Sent` is
  `Submitted`, `Acked` is `Posted` or `Refused`, and `Unknown` is the same state. The rules:
  - The request digest is journaled before `fa` is exec'd, so a crash between FA's commit and FC's read of the
    response leaves `Submitted` with no outcome. Restart maps that to `Unknown` and reconciles.
  - Staged objects that no committed root references are P2's `InterruptedPublish` orphans. Recovery (`fconc
    ledger recover`) moves them to `orphans/` with a receipt; it never deletes them and never posts them. Until
    it runs, reads of that cell refuse P2's 240. A named root whose digest mismatches is P2's `Corruption` (222,
    exit 8), and the two are never confused (P2 X8).
  - An FC exchange object is published as stage → fsync → rename of its `<digest>/` directory → fsync of the
    parent, so a partial directory never carries a final name.
  - The outbox signing key has backup, rotation records and restore verification. A restored host re-verifies old
    intents with the retired public key.
  - Each intent records the tz-database version that mapped its civil `<period>` (P2 §8.10), so replay under a
    newer tzdb keeps the period.
  - A restored snapshot that meets FA entries under `fconc1:` keys it has no record of reconciles forward first,
    and posts nothing until it has (572). It never rewrites the FA book; a frontier that cannot be reconciled is
    P2's 239.

**The FA capability matrix** (FMT-FACAP-1 rows; DESIGN; IR-26 L2). Evidence is FACT at FA `1a8b673b9`, or
at FA `3b22d3de6` where marked "wt" (the working tree, read 2026-11-29). The bridge's pin decides. Fixtures run
at the pinned rev, M3. Maturity is shown as the level now → the M3 target, in §31.4's abbreviations; a
treatment row is named by its P3C `FinTreatment` variant.

| Capability | Source evidence | Joint fixture | Books-side evidence (P3C) | Admitted scope | Fallback | Maturity | Work item |
|---|---|---|---|---|---|---|---|
| `SingleEntityJournal`: money summaries, one book | `fa --json` intents (R4 §3) | FX-FA-POST-01 | §25 pack receipt | monthly money summaries | FC local ledger | DI → IV | BD-047 |
| HOUR, EACH statistical quantities (transport) | C013 | FX-FA-STAT-01 | — | statistical only | FC local | DI → IV | BD-047 |
| tonne and yd³ balances (transport) | absent (C013) | FX-FA-MASS-01 | — | none | §25, "not FA-booked" | DI | UA-FA-1 |
| `OneBookIntercompany`: elimination | C013; wt `fa-verify/src/report/consolidation.rs:1-5` | FX-FA-IC-01 | §25 pack receipt | one book, money | §25 | DI → IV | UA-FA-3 |
| `IcInventoryUpi` | absent: `consolidation.rs:206`; wt `consolidation.rs:6-7` | FX-FA-UPI-01 | FX-BOOKS-FA-CAP-01 | none | §25 local UPI | DI | UA-FA-3 |
| `CrossBookConsolidation` | absent (C013); wt `consolidation.rs:6` | FX-FA-XBOOK-01 | §25 pack receipt | none | §25 | DI | UA-FA-3 |
| `NonControllingInterest` | wt one-book, single-parent tree: `fa-statements/src/concordat.rs:351-352`, `consolidation.rs:5-9` | FX-FA-NCI-01 | FX-BOOKS-FA-CAP-02 | none until the fixture passes | §25, labelled | DI → IV | UA-FA-21 |
| `OwnershipChange` (mid-period) | wt valid-time ownership replay, `consolidation.rs:3` | FX-FA-NCI-01 | FX-BOOKS-FA-CAP-02 | none | §25 | DI → IV | UA-FA-21 |
| `Goodwill` | absent: wt `consolidation.rs:6`; `web/engine/src/group.rs:689` | FX-FA-NCI-01, acquisition leg | FX-BOOKS-FA-CAP-05 (GATE-BOOKS-FACAP-01) | none | §25 pack, or 771 | DI | UA-FA-21 |
| `PreAcquisitionRetainedEarnings` | wt `concordat.rs:349-350` (eliminated against the investment) | FX-FA-NCI-01, acquisition leg | FX-BOOKS-FA-CAP-05 (GATE-BOOKS-FACAP-01) | none | §25 pack, or 771 | DI → IV | UA-FA-21 |
| `EquityMethodJv` | bases only: wt `registries/relationship_bases.toml:64-76`; no method found | FX-FA-JV-01 | FX-BOOKS-FA-CAP-04 (GATE-BOOKS-FACAP-01) | none | §25 pack, or 771 | DI | UA-FA-21 |
| `FxTranslationCta` | absent at `1a8b673b9`; wt translation in fa-registers, CTA posting open (`group.rs:7-11`) | FX-FA-FX-01 | FX-BOOKS-FA-CAP-03 | none | FC | DI | UA-FA-18 |
| identical-byte resubmission → recorded outcome (transport) | FA-REF-033 fix (`refusal_catalog.toml:275`) | FX-FA-RECON-01 | FX-BOOKS-FA-COMMIT-01 | reconciliation | hold `Unknown`; a human | DI → IV | UA-FA-11 |
| simulation-clock books (transport) | absent (ADR-FAB-01) | — | — | none | Sim books in FC | DI | UA-FA-14 |

- **The fixtures.**
  - FX-FA-UPI-01 holds intercompany inventory still on hand at period end, a later external resale and a
    partial return.
  - FX-FA-NCI-01 holds a partially owned entity and an ownership change mid-period. Its acquisition leg buys a
    subsidiary above book value, so goodwill and the elimination of pre-acquisition retained earnings each
    appear as a separate line.
  - FX-FA-JV-01 holds a 50% joint venture and a 30% associate under the equity method. The investment line
    moves by the share of profit, less dividends received, and no line-by-line consolidation is allowed. It
    must refuse 771 while its row is below `IndependentVerifier`.
  - FX-FA-RECON-01 kills the bridge after FA commits and before FC reads the response. It then requires one FA
    entry and an FC `Reconciled` state (GPR A19).
  - Each joint fixture has a P3C books-side oracle (FX-BOOKS-FA-CAP-01 to -05; FX-BOOKS-FA-COMMIT-01), and a
    GATE-BOOKS-FACAP-01 pass is that row's evidence (P3C R2-X1, R3-X1).
- **What the wt evidence changes.** At `3b22d3de6`, one-book consolidation derives eliminations and NCI from the
  authenticated journal. The pre-acquisition equity of a subsidiary is eliminated against the investment. Goodwill,
  inventory-profit elimination and cross-book translation are outside that method (`consolidation.rs:5-7`). So
  the NCI, ownership-change and pre-acquisition rows may reach `IndependentVerifier` at M3 once their fixtures
  pass. The UPI, cross-book, goodwill and equity-method rows stay `DeclaredInterface` until the upstream work lands.
  None of these rows is admitted before its fixture passes, whatever the source shows.

### 35.4 Types (DESIGN)

```rust
// fconc-wire::agg (core). Field names follow the sibling where it defines them; no fquarry-* dependency.
pub struct AggCustodyReceipt {
    pub event_id: ExchangeId, pub ticket_id: Option<String>, pub lot_id: String,
    pub origin_entity_id: String, pub from_node: String, pub to_node: String,
    pub product_id: String,               // derived (ADR-FQ-02) until UA-FQ-8
    pub destination_site: SiteId,         // derived from to_node
    pub internal_transfer: bool,          // derived from origin_entity_id; decides no consolidation treatment
    pub as_weighed_wet: Option<SeamMass>, // None when MeasuredOrAbsent::Absent; canonical Mass (ADR-FQ-03)
    pub dry_matter: Option<SeamMass>,     // from reconciled_dry_st, or derived by the bridge with its event
    pub water: Option<WaterTerm>,         // measured water mass, or a moisture ratio with its basis
    pub moisture_claim: MoistureClaimRef, // (MassState, MoistureFraction basis, claim id)
    pub end_use_class: Option<String>,    // carried, never read as destination
    pub occurred_at: ConcreteTime,        // AggTime mapped through the corpus clock map, else 568
    pub bridge: UnitBridgeId,
}
pub struct SeamMass {                     // MassLb(i64) is retired (GPR A07; IR-23)
    pub mass: Mass,                       // P2 ADR-UNIT-01: i128 µg
    pub source: SourceQuantity,           // the sibling's exact ExactRatio and TonUnit, byte for byte
    pub measurement: Option<Representation>,       // source precision, kept; never re-rounded
    pub quantization: Option<QuantizationEventId>, // only when the rational lies off the µg lattice
}
pub enum WaterTerm { Mass(SeamMass), Ratio { value: Ratio, basis: MoistureFraction /* DryBasis | WetBasis */ } }
// AggPropertyRef, AggOffer, AggSupplyEvent and FC-owned BinMoistureState keep B1 §6.9's fields; their masses are
// SeamMass too.

// fconc-runtime::fa_bridge (ADR-FAB-05, -06). Every transition is a journal entry. `FaIntentState` was P5A's
// `OutboxState`; P2's `OutboxState` keeps its name (IR-28 G04).
pub enum FaIntentState { Prepared, Staged, Committed, Submitted { attempt: u16, request_digest: Digest32 },
                         Posted { fa_ref: String }, Refused { fa_code: FaCode }, Unknown,
                         Reconciled { recorded_outcome: Digest32 } }
pub struct FaTranslation { pub fa_exit: u8, pub fa_ref: Option<String>, pub fc_exit: u8,
                           pub commit: CommitState, pub retry: Retry, pub tzdb_version: String,
                           pub books: FaOutcome }   // the books-side view of the same row (P3C §25.4 cites it)

// fconc-wire::fa_intent (IR-28 G04). The types that both the fa{} block and P3C's journal carry live here, so
// FMT-ENV-1 never names the shell crate and no wire type names fconc-ledger (wire depends on core only, §31.4).
// Each is defined once; P3C §25.4 and fconc-runtime::fa_bridge cite them.
pub enum FaIntentStateKind { Prepared, Staged, Committed, Submitted, Posted, Refused, Unknown, Reconciled }
                                          // fieldless wire name for the fa{} block (§35.7; IR-27 F26, IR-28 G05)
pub enum CommitState { NotCommitted, Committed, Unknown }                       // ADR-FAB-05
pub enum Retry { Never, AfterOperatorFix, AfterBackoff { max: u16 }, ReconcileFirst }  // ADR-FAB-05
pub struct SlotKey { pub book: String, pub slot_kind: String, pub scope: String /* site or market */,
                     pub family: String, pub period: String }   // ADR-FAB-02's key without g<gen>:p<part>
pub struct IdemKey { pub slot: SlotKey, pub gen: u32, pub part: u16 }   // the one FA idempotency key type;
    // its text form is fconc1:<book>:<slot_kind>:<site|market>:<family>:<period>:g<gen>:p<part> (ADR-FAB-02)
pub struct FaCode(pub String);            // an FA law or refusal code as FA prints it, e.g. "FA-REF-001"
pub struct FaReceiptRef { pub recorded_outcome: Digest32 }   // FA's recorded outcome bytes, by digest
pub enum EnvKind { KeyPermissions, Registry, NoBook, Toolchain, DaemonUnreachable }   // FA exit 4 (§35.6)
pub enum FaFailureKind { Env(EnvKind), BridgeDefect, Foundation, IdempotencyConflict, Conflict, StaleApproval,
                         Safety }                                                // §35.6 (P5A R2-1)
pub enum FaOutcome { Committed { receipt: FaReceiptRef }, LawRefusal { fa_code: FaCode, cell: SlotKey },
                     Retryable { kind: FaFailureKind, after: Span /* fconc-core::time */ },
                     NonRetryable { kind: FaFailureKind }, Unknown }
    // Unknown carries no key: the enclosing journal row or fa{} block holds the one IdemKey, and `fconc effect
    // reconcile <key>` settles it before any retry with identical bytes (ADR-FAB-05). History: these types were
    // P3C §25.4's, in its fconc-ledger::journal block, until round 2c, with `LawRefusal { fa_code: u16, .. }` and
    // `Unknown { key: IdemKey }`; FaIntentState::Refused's fa_code was a String.

// fconc-core::seam (core; IR-28 G04). P3A's `KilnFeedNode` (fconc-world::kiln) and the seam adapter both name it,
// so it lives in core with its ids; rows load from registries/seam_ownership.toml.
pub struct SeamOwnership { pub pit: PitId, pub node: String, pub role: PitRole /* KilnFeed | Aggregate */,
                           pub owner: Sibling /* Fc | Fq */, pub allocation: Option<CoProductAllocationRef> }
pub enum PitRole { KilnFeed, Aggregate }
pub enum Sibling { Fc, Fq }
```

### 35.5 Ownership and joint pits

| Object | Owner | Other side |
|---|---|---|
| aggregate measurement keys, method precision, product identity, approvals | FQ | FC references by `AggPropertyRef` |
| custody receipts, delivered moisture, offers, supply events | FQ | seeds `BinMoistureState`; offers as Contract |
| bin moisture at batching; batch-water correction; concrete-response cards | FC | FQ supplies inputs |
| fresh-concrete age and discharge limits | FC | nothing crosses |
| kiln-feed chemistry (LSF, SM, AM), blending, raw mix (§13) | FC | FQ supplies parcels into the kiln-feed node |

**Joint-pit rule** (DESIGN; proposed to the sibling as UA-FQ-9):
- A pit that ships only captive kiln feed is wholly FC's (§13). A pit that ships only aggregate is wholly FQ's.
- In a co-product pit, FQ owns extraction, the shared mine plan and custody up to transfer. FC owns everything
  from the transfer into a registered kiln-feed stockpile node onward. The `to_node` decides, not the pit.
- Bench allocation between kiln feed and aggregate is a `CoProductAllocation` object owned by FQ; FC supplies a
  kiln-feed spec window and a demand curve as inputs.
- Until the sibling accepts the rule, a co-product pit enters FC worlds as an exogenous kiln-feed supply from the
  sealer's aggregates service. A world spec naming one pit in both roles without `SeamOwnership` rows refuses
  (566).

### 35.6 Transport, fixtures and the FA exit table

- **Fixtures.** `fixtures/fq/<object>/row-01…10.json` per object, each with its expected decode digest. Every
  mass in them is a canonical decimal-string µg value (P2 ADR-UNIT-14).
- **Seam mass fixtures** (GPR A07, EM-09; GATE-FQ-MASS-01):
  - FX-FQ-MASS-01: round trips through `SeamMass` for tonne, short ton, pound and kilogram sources. They include
    values below one pound (1 µg, 1 g, 0.5 lb) and annual-scale aggregates such as 10⁹ st = 9.0718474 × 10²⁰ µg,
    which exceeds u64::MAX (DERIVATION). Every exact source comes back byte-identical.
  - FX-FQ-MASS-02: ⅓ st and a 1 µg three-way split emit `QuantizationEvent`s and conserve the total exactly.
  - FX-FQ-MOIST-01: wet ↔ dry ratio round trips on exact rationals. m_w = 1, m_w < 0, and a ratio bridge applied
    to a mass each refuse 570.
  - FX-FQ-CONS-01: quarry dispatch → FC receipt → silo inventory → a partial return to the quarry. The physical
    residual is exactly 0; every quantization difference is a `QuantizationEvent` and opens no residual case.
- **FA exits** (ADR-FAB-05; `exit_codes.toml` and `refusal_catalog.toml` digests pinned; codes FACT at the FA
  working tree, §35.1, and re-verified at the pin `1a8b673b9` before the bridge relies on them):

| FA exit | FA-REF examples | Commit state | Retry | Books view (`FaOutcome`, §35.4) | FC exit |
|---|---|---|---|---|---|
| 0 | — | Committed | — | `Committed{receipt}` | 0 |
| 2 usage | malformed intent, unknown code | NotCommitted | Never: a bridge defect, not the agent's | `NonRetryable{BridgeDefect}` | 5 |
| 3 refusal | accounting law, e.g. FA-REF-001 UNBALANCED | NotCommitted | Never; fix, then a new generation | `LawRefusal{fa_code, cell}` | 3, law and cell passed |
| 4 environment | FA-REF-155 key permissions; FA-REF-159 registry; no book; toolchain | NotCommitted | AfterOperatorFix | `NonRetryable{kind}`: operator fix, then resubmit | 4, stays queued |
| 4 environment | daemon unreachable at connect, before any request byte is sent (FA's structured exit, UA-FA-22) | NotCommitted | AfterBackoff | `Retryable{kind, after}` | 4, stays queued |
| 4 environment | daemon unreachable otherwise: the request may have been read and the response is lost | Unknown | ReconcileFirst, then AfterBackoff | `Unknown` | 9 |
| 5 foundation | FA-REF-153 INTERNAL_PANIC | Unknown | ReconcileFirst | `Unknown` | 9 |
| 5 foundation | FA-REF-116 BLOB_MISSING; FA-REF-134 REPLAY_UNSUPPORTED | NotCommitted | AfterOperatorFix | `NonRetryable{Foundation}` | 5 |
| 6 conflict | FA-REF-032 IDEMPOTENCY_CONFLICT | NotCommitted | Never with these bytes | `NonRetryable{IdempotencyConflict}` | 6 (509), new `g<n+1>` |
| 6 conflict | FA-REF-018, -030, -122, -123, -031, -186, -034 | NotCommitted | AfterBackoff: re-plan, re-read | `Retryable{Conflict, after}` | 6 |
| 6 conflict | FA-REF-022 STALE_APPROVAL | NotCommitted | AfterOperatorFix: re-approve | `NonRetryable{StaleApproval}` | 6 |
| 6 conflict | FA-REF-052, -062 (already reversed or resolved) | Committed | Never; read the recorded outcome | `Committed{receipt}` | 0 after reconcile |
| 6 conflict | FA-REF-033 EQUIVALENCE_UNVERIFIABLE | Unknown | ReconcileFirst: resubmit the exact bytes | `Unknown` | 6, then the recorded outcome |
| 7 safety | SoD, period law, capability | NotCommitted | Never by an agent; a human | `NonRetryable{Safety}` | 7 |
| 8 verification | FA-REF-121 ACCUMULATOR_DRIFT, -127, -150 and the other 8 | Unknown | Never; that book's queue halts for a human | `Unknown`, human-gated | 8 |
| other code, an uncatalogued FA-REF, a signal or a timeout | — | Unknown | ReconcileFirst | `Unknown` | 9 (508) |

- **Exit 4 is split three ways** (P3C X8).
  - A failure before any request byte reaches FA is `NotCommitted`. It is `Retryable{kind, after}` with a
    backoff, or `NonRetryable{kind}` when an operator must fix the environment first (FA's exit 4 meaning: no
    book, daemon unreachable, key file, toolchain; `exit_codes.toml:31-34` at `1a8b673b9`).
  - A drop after FA may have read the request is `Unknown`, held under the intent's `IdemKey`.
  - FA's `--json` exit must say which case it was (UA-FA-22). Until it does, every "daemon unreachable" is
    `Unknown`, which is safe because reconciliation precedes any retry. The `kind` names come from §35.4's `EnvKind`.
- **A lost response is `Unknown`, under the intent's key, and it is never re-posted** (P3C X8; FX-BOOKS-FA-COMMIT-01
  with FX-FA-RECON-01).
  - Reconciliation runs by idempotency key before any retry, through P2's one verb, `fconc effect reconcile
    <key>`. An FA key dispatches to the bridge's reconcile path.
  - The path submits the identical bytes under the same key. FA answers with its recorded outcome and never
    books a second entry. When UA-FA-11 lands, a read-only lookup by key replaces the resubmission.
  - New bytes, or a new key for the same slot, are a new generation and never a retry (509).
- The FA-REF examples are FACT at the pin `1a8b673b9` (§35.1; re-read 2026-11-29). The pinned catalog digest makes
  the table exact at the bridge's rev, and a catalog drift is 507.
- **Load** (R4 §3): 102 summaries per book-month, about 945 s of `fa` time per year and 17 h of human review per
  month. Sim episodes use FC's exact local ledger; FA runs in Shadow and Real books and in sampled fidelity runs
  (GATE-FIDELITY-SAMPLE-01, §25).

### 35.7 What an agent sees and may do

- **Verbs.** `fconc exchange import|verify|list`; `fconc seam fq status` (pins, drift, fixture results,
  ownership rows); `fconc books bridge status` (FA pin, exit-table and catalog digests, capability matrix, queue);
  `fconc books outbox list` (read only: intents, states, orphans and `Unknown` keys); `fconc suite conformance
  [--sibling s]` (§35.10).
  - Reconciliation has one public verb, P2's `fconc effect reconcile <key>`. An FA idempotency key dispatches to
    the bridge's reconcile path (P2 ADR-LEDGER-06; P2 R2-X3). `fconc books outbox reconcile` is not a verb.
  - Crash recovery is P2's `fconc ledger recover`. It replays the outbox journal with the CAS journal, moves
    orphans to `orphans/`, maps a `Submitted` intent with no outcome to `Unknown`, and posts nothing.
- **Envelope.** `seam{object, exchange_digest, bridge_id, derived_fields[], quantization_events[], plan_digest}` and
  `fa{intent_key, state, fa_exit, fa_ref, commit_state, retry, books}`, where `state` is the fieldless
  `FaIntentStateKind` (§35.4) and `books` is `FaOutcome` (§35.4; IR-28 G05). Each value has one location (IR-26 L1):
  `fa_ref` (the posting reference, `None` on a refusal) appears only at `fa.fa_ref`, an FA law code only inside
  `books`, the key only at `fa.intent_key`, and the
  FC exit only at the top-level `exit`, so the block has no `fc_exit` (`FaTranslation.fc_exit` stays bridge-internal).
  These are the last two of P5A's four blocks in P4 §29.5's `Extensions` (provenance, substrate, seam, fa; §30.10):

```rust
// fconc-wire::envelope (P4 §29.5 `Extensions`; DESIGN)
pub enum SeamObjectKind { AggCustodyReceipt, AggPropertyRef, AggOffer, AggSupplyEvent }  // the four FQ objects
pub struct SeamBlock { pub object: SeamObjectKind, pub exchange_digest: Digest32, pub bridge_id: UnitBridgeId,
                       pub derived_fields: Vec<String>,          // ADR-FQ-02's derived fields, by name
                       pub quantization_events: Vec<QuantizationEventId>, pub plan_digest: Digest32 }
pub struct FaBlock { pub intent_key: IdemKey,                    // the one key; books never repeats it
                     pub state: FaIntentStateKind, pub fa_exit: u8, pub fa_ref: Option<String>,
                     pub commit_state: CommitState, pub retry: Retry, pub books: FaOutcome /* §35.4 */ }
```
- **`next_actions`.** After 566: `fconc seam fq status --pit <id>` and the missing `SeamOwnership` row (a lead
  bead). After 509, exit 9, 571 or 572: `fconc effect reconcile <key>`. After 503: the monthly summary verb
  in §25. After 576: the capability row and its fixture. After P2's 175: re-send the integer as a canonical
  decimal string, or drop the duplicate key.
- **Worlds.** Sim and Replay read sealer-emitted objects; Shadow reads the sibling's exchange root; Real imports
  need a human-signed corpus pin. FA intents go to scratch books in Sim, and are prepared, never posted, by an
  agent in Shadow and Real; posting needs the §28 authorization. No agent edits ownership rows or fixtures.

| Code | Name | Exit | Fires when | Fix |
|---|---|---|---|---|
| FCONC-REF-500 | FaLinkRefused | 8 | an `fa*` package in an FC lock | use the subprocess bridge |
| FCONC-REF-501 | AuthoritativeBalanceUncertified | 3 | FA balance cited as authority, no certificate | attach it |
| FCONC-REF-502 | EvidenceTripleMissing | 3 | an intent lacks its evidence triple (R4 §3) | complete the triple |
| FCONC-REF-503 | PerTicketPosting | 3 | a per-ticket or per-load FA posting | post the summary |
| FCONC-REF-507 | FaPinDrift | 6 | FA rev, binary or exit-table digest differs | install the pin |
| FCONC-REF-508 | FaExitUntranslated | 9 | an (exit, FA-REF) pair outside the pinned tables, a signal or a timeout | reconcile by key |
| FCONC-REF-509 | FaOutboxReplayMismatch | 6 | the same intent key with different bytes | new generation `g<n+1>` |
| FCONC-REF-560 | AggSchemaDrift | 8 | FC's schema copy differs from the pinned sibling digest | review, re-pin |
| FCONC-REF-561 | SilentUnitConversion | 3 | a mass crosses without a recorded bridge | name the bridge |
| FCONC-REF-562 | AggPropertyRefUnresolved | 8 | a reference resolves to no pinned pack row | re-pin the corpus |
| FCONC-REF-563 | TimeLimitFromSeam | 3 | a time limit read from a seam object | use the order's limit |
| FCONC-REF-564 | SeamDefaultDischargeLimit | 3 | a global discharge default at import | per-order limit |
| FCONC-REF-565 | MoistureBasisUnbridged | 3 | moisture without state and fraction basis | name both |
| FCONC-REF-566 | JointPitUnassigned | 3 | one pit in both roles without ownership rows | add the rows |
| FCONC-REF-567 | ExchangeWriteOutsideRoot | 7 | a write outside FC's own `exchange/` root | write to FC's root |
| FCONC-REF-568 | AdapterFieldMissing | 3 | a derived field or the clock map is missing | add the registry row |
| FCONC-REF-569 | RetiredMassRepresentation | 8 | `MassLb` or any non-canonical mass type in a seam, wire or suite schema | use `SeamMass` |
| FCONC-REF-570 | MoistureRatioDomain | 3 | m_w ∉ [0, 1), m_d < 0, or a ratio bridge applied to a mass | declare state and ratio |
| FCONC-REF-571 | OutboxStateRegression | 6 | an outbox transition that skips or reverses a state | recover, then reconcile |
| FCONC-REF-572 | RestoredSnapshotBehindBook | 6 | a restored FC snapshot meets FA entries under unknown `fconc1:` keys | reconcile first |
| FCONC-REF-575 | SchemaCompatUndeclared | 8 | a suite schema changes without its compatibility class and migration | declare both |
| FCONC-REF-576 | FaCapabilityUnadmitted | 3 | an FA treatment claimed before its capability fixture passes | use the §25 local pack |

Codes 504–506 are reserved and never reused: their book semantics live in §25's 750–799 block. 510–528 are §30's,
530–535 §31's, 540–554 §32's. 573, 574 and 577–579 are unassigned, because a wire encoding refuses P2's 175.
580–589 are reserved for other workers and 590–599 for MCP (§29).

### 35.8 Gates, kills and OPEN items

| Gate | When | Pass rule and arithmetic |
|---|---|---|
| GATE-FQ-IFACE-00 | each milestone, warn | schema copy diffed against the pinned plan digest; field-level report |
| GATE-FQ-IFACE-01 | when sibling code exists; M3 at the latest, else KILL-FQ-BYREF fires (IR-28 G08) | 10/10 rows per object (40/40) decode identically in both repos |
| GATE-FA-02 | M0, every PR | 0 `fa*` packages in every FC lock (`cargo metadata`) |
| GATE-FQ-MASS-01 | M0 | FX-FQ-MASS-01, -02, FX-FQ-MOIST-01, FX-FQ-CONS-01 pass; 0 `MassLb` in FC types; PX-SEAM-02 refuses |
| GATE-OUTBOX-CRASH-01 | M2 (a), M3 (b) | kill at every boundary; clean-host restore: same frontier, 0 lost or duplicate posts |
| INT-FA-001 | M3 | each intent kind round-trips; identical resubmission is idempotent; a byte change gives 509 |
| GATE-FAB-EXIT-01 | M3 | every (exit, FA-REF) pair in the pinned tables, plus signal and timeout, maps as in §35.6 |
| GATE-FA-CAP-01 | M3 | every FMT-FACAP-1 row complete with maturity; IV only on a pack-oracle match; 0 576 or 771 violations |

- **GATE-FQ-IFACE-01 arithmetic.** At a 95% per-row match rate, 10 rows pass with P = 0.95¹⁰ = 0.599 and all 40
  with 0.95⁴⁰ = 0.1285; at 99%, 0.99⁴⁰ = 0.669. The gate is meant to fail on any mismatch, so a miss is drift.
- **GATE-FQ-MASS-01 (M0; GPR A07, EM-09).** The four seam fixtures of §35.6 pass. `xtask check-suite-schemas`
  finds 0 `MassLb` or other non-canonical mass types in `fconc-wire`, the FQ schema copy or any suite schema.
  FX-FQ-CONS-01's physical residual is exactly 0 and its quantization events sum to the recorded residuals.
- **GATE-OUTBOX-CRASH-01** (GPR A20; IR-23). It is the FA leg of P2's GATE-CRASH-01 and reuses its fault
  injector. The harness kills the process at every commit boundary of ADR-FAB-06: after the stage write, after
  fsync, after the rename, after the journal append, after `fa` starts, after FA commits but before the response
  is read, and after the response but before the journal append.
  - (a) M2, with P2's outbox leg: FC's exchange root and outbox journal run against a scripted FA double in Sim.
    Restart, and a restore on a clean host from backup, reach the same ledger frontier and certificates. No
    orphan is posted or deleted.
  - Both stages run FX-OUTBOX-CRASH-01: 10³ kills at each of the seven boundaries, as P2's FX-CRASH-01 does.
  - (b) M3, against the pinned `fa`: the same boundaries give exactly one FA entry per intent key and 0 lost
    intents. A restored old snapshot meeting a newer FA book frontier refuses 572 and then reconciles. A negative
    adjustment dated in a daylight-saving fold at month end maps to the same `<period>` under the recorded tzdb
    version and under a newer one (FX-OUTBOX-TZ-01).
- **GATE-FA-CAP-01 (M3; GPR A19; IR-26 L2).** It gates the one FA capability matrix of §35.3. Its pass rule:
  - Every row is complete, including its maturity, and every treatment row names its P3C books-side evidence.
  - FX-FA-UPI-01, FX-FA-NCI-01, FX-FA-JV-01, FX-FA-FX-01 and FX-FA-RECON-01 run.
  - A row reaches `IndependentVerifier` only when its joint fixture matches the P3C pack oracle to the cent,
    and GATE-BOOKS-FACAP-01 passes.
  - An FA treatment claimed before its fixture passes refuses 576 at the seam, and a report claiming a treatment
    above its row refuses P3C's 771. Each has 0 violations over the M3 corpus.

**Kill dispositions (IR-21; IR-28 G01 as stated in §30.11).**

- **KILL-FQ-BYREF.** Trigger: sibling ids churn across two revisions after M1, or no sibling revision with stable
  ids exists by M3 (IR-28 G08), so GATE-FQ-IFACE-01 has no sibling code to run against. Class `MissingAccess`
  in both cases: there are no stable ids to reference. Quarantine: by-reference resolution (`AggPropertyRef`)
  only. Fallback: the state `SeamMode::Copied`, diffed by GATE-FQ-IFACE-00 at every milestone. FC holds the
  values it uses in `cemdb/agg/`, laid out by its schema copy (the pinned plan digest), and each value names
  where it came from:
  - *Churn* (sibling revisions exist, but their ids are unstable): FC copies the values with provenance
    `CopiedFrom{sibling rev, row}` and keeps the references as Oracle.
  - *No sibling code by M3*: there is no revision to copy from, so nothing is `CopiedFrom`. FC enters the values
    from its own evidence (supplier submittals, its own tests or public data) with provenance
    `FcSourced{source, receipt}`, and it holds no sibling references.

  Residual exit: the default (§36.4), with the fallback's checks named: every held value carries one of the two
  provenances, and GATE-FQ-IFACE-00's diff is recorded. A fired kill is GATE-FQ-IFACE-01's terminal record
  at M3. Reentry: two consecutive sibling revisions with stable ids and a passing GATE-FQ-IFACE-01, as a new
  record, restore `SeamMode::ByReference`.
- **PX-SEAM-01** (planted, GATE-FQ-IFACE-01 and §27). A fixture row whose `as_weighed_wet_st` is read as lb with
  no bridge must refuse with 561; a pass on that row fails the gate.
- **PX-SEAM-02** (planted, GATE-FQ-MASS-01). A receipt that rounds a metric-tonne source to whole pounds, the
  retired `MassLb` path, must refuse 569. On a 1 t lot that path manufactures 2,205 − 2,204.622622 = 0.377378 lb
  (171.18 g) of residual (DERIVATION); if that residual passes as physical, the gate fails.
- **KILL-FA-LOOP** (§25, B7) governs FA's place in the loop; this section adds no second kill.
- **OPEN-FQ-SCHEMA**: freeze of the four objects (UA-FQ-1); owner: sibling; default: FC's copy and GATE-FQ-IFACE-00.
- **OPEN-FQ-WD**: who owns `agg-concrete-water-demand-v1`; default: FC-native card, the sibling's as Oracle.
- **OPEN-FQ-JOINTPIT**: acceptance of UA-FQ-9; owner: both leads; default: exogenous kiln-feed supply.
- **OPEN-FA-PIN**: FA off asupersync 0.5.0 (UA-FA-19); owner: FA; default: Worker regardless of its pin.

### 35.9 Upstream asks

| Ask | To | Content |
|---|---|---|
| UA-FQ-1 | franken_aggregates | freeze std+serde exchange formats for the four objects, with SG basis and FM |
| UA-FQ-3 | franken_aggregates | contract-parameterized discharge limits, no global window |
| UA-FQ-4 | franken_aggregates | per-ticket moisture with basis, sampling time and point; gradation sample id |
| UA-FQ-5 | franken_aggregates | a seeded supply-disruption feed |
| UA-FQ-6 | aggregates + forestry | a shared geo/CRS and haul-graph crate |
| UA-FQ-7 | franken_aggregates | aggregate thermal conductivity, heat capacity, modulus; a lightweight (C330) class |
| UA-FQ-8 | franken_aggregates | `product_id`, `destination_site`, `internal_transfer` on `CustodyTransferEvent` |
| UA-FQ-9 | franken_aggregates | adopt the joint-pit rule and `CoProductAllocation` (§35.5) |
| UA-FQ-10 | aggregates + frankensim | a joint `METHOD_PRECISION` family (with UA-FSIM-8) |
| UA-FA-1…3 | FA | ST, TONNE, YD3, M3, GJ, MMBTU, KWH units; registered feed dimensions; UPI and cross-book |
| UA-FA-4, -5 | FA | authenticated SoD and delegated review; post cost flat in book size |
| UA-FA-6…10 | FA | book-tax reason codes; UoP depletion; document kinds; custom dimensions; `Recognize` |
| UA-FA-11, -12, -16 | FA | lookup by idempotency key; CloseRun cap > 16; `PostBatch` with feed members |
| UA-FA-13…15, -17, -18 | FA | dollar-value LIFO; sim-clock TimeEvidence; `grant`; registry hygiene; FX and CTA |
| UA-FA-19, -20 | FA | move off asupersync 0.5.0; publish schema digests; `exit_codes.toml` is the contract |
| UA-FA-21 | FA | goodwill and equity-method JVs and associates; NCI beyond one book and a single-parent tree |
| UA-FA-22 | FA | name the FA-REF code and commit state in every non-zero `--json` exit; decode the suite corpus |
| UA-FQ-11 | franken_aggregates | carry masses as the suite's canonical `Mass` and moisture through `MoistureBasisBridge` |
| UA-DSR-1, -2 | DSR | a documented workflow-free native release mode; signed release revocation records |
| UA-AS-1 | asupersync | keep `lab` usable without `full-runtime` or document it; feed the 12 unfed oracles |
| UA-FSQL-1, UA-FMCP-1, UA-FSEARCH-1 | suite | fsqlite on `^0.7` or a blessed git rev; fastmcp, frankensearch on 0.7 |
| UA-FNX-1, UA-FSCI-1 | fnx, fsci | overflow-safe simplex, refuse bad weights; sparse `linprog`/`milp` with limits |
| UA-FMINE-1…3 | franken_mining | lift-stable tags; plan tables from the lock; flags as a zero-sized type |
| UA-FRR-1…5 | railroads | cement commodities; pneumatic hopper; terminal facility; `PerTon` fixtures; shipper API |
| UA-FDIS-1…3 | franken_distributor | `Uom::Bag` with mass basis; bagged cement SKUs; a Money scale crosswalk |
| UA-FCHEM-1, -2 | franken_chemistry | admixture scope ruling; clinker oxides in the thermochem path |
| UA-FPLINE-1, -2, UA-FWM-1 | pipelines, waste | kiln demand node; IT curtailment feed; TDF/SRF/RDF and CKD |
| UA-FORL-1, -2, UA-FFOREST-1, -2 | refining, forestry | `PetcokeLot`; coker outages; kiln-fuel residue; time crate |
| UA-FOCR-1, UA-FW-1, UA-FSS-1 | ocr, whisper, cctv | handwritten ticket fields; radio audio; mixer-truck classes |

UA-FQ-n keep R5/B1's UA-AGG-n numbers; UA-AGG-2 (prefix) is resolved as `fquarry`. UA-FA-1…18 are R4 §3's;
UA-FA-19 and -20 are R5's UA-FA-1 and -3, renumbered; R5's UA-FA-2 folds into UA-FA-7 and -9. UA-FA-21, -22,
UA-FQ-11 and UA-DSR-1, -2 are new (GPR A19, A07, A23, A15). Other asks keep R5 §4.3 numbering. None blocks a
milestone: each has a tested FC-side fallback.

**No-claims.** No agreement with either sibling is claimed; every FQ field is a copy pinned to a plan digest. No
FA booking of tonne or yd³ balances, consolidated profit or UPI is claimed. No legal or tax reading of
`end_use_class` is made. No FA capability is claimed beyond its matrix row, and no crash-consistency property is
claimed before GATE-OUTBOX-CRASH-01 records it.

### 35.10 The suite semantic substrate and the lossless wire (GPR A23, A08; IR-23)

- **Owns.** `suite-schemas/` in FC's repository. It holds versioned, runtime-independent schemas (FMT-SUITE-1)
  for the concepts that recur across aggregates, concrete, accounting, simulation and mining:
  - exact quantities and their bases;
  - time and vintage (`QuadStamp`);
  - source and claim identity;
  - custody and title events;
  - provenance and uncertainty representations;
  - obligation sets and per-operation rights (P5B's `LicenceObligations`, `SourceRights`), and P2's `ConfLabel`;
  - verification envelopes.

  It also holds their conformance packs, and it runs P2's lossless integer codec (ADR-UNIT-14, refusal 175) end
  to end across every hop that FC does not control.
- **Decisions served.** Whether two suite programs mean the same thing by a quantity, a claim or a custody event,
  and whether a value survives every JSON hop between agents, sidecars and siblings unchanged.
- **ADR-SUITE-01: schemas and conformance packs first, with no shared runtime** (GPR A23).
  - The schemas are data: one versioned file per concept, with its compatibility class `Backward | Forward |
    Full | Breaking` and a migration for every Breaking change.
  - Each conformance pack holds encoded objects with their expected decode digests and verification verdicts.
  - No schema names a `Cx`, a scheduler, a region or any other runtime type: INV-SUB-4 extends to schemas.
  - Each sibling proves conformance in its own process, at its own independently pinned runtime (0.5.0, 0.6.2 and
    0.7.0 today). The process isolation of §30.5 is the mechanism.
  - A shared std-only types crate stays killed for v1 (H-B1-G). Once GATE-SUITE-CONF-01 passes in two siblings, a
    lead ADR may propose one tiny std-only crate per concept, which each sibling pins on its own.
  - Why: frankensqlite main is on asupersync 0.7 while its published release uses 0.6.2, and fastmcp pins 0.6.2
    (§30.1; GPR A23). Version alignment is not available, but agreement on types is.
- **ADR-SUITE-02: P2's codec holds on every hop, and certificate bytes are never re-serialized** (GPR A08;
  IR-23).
  - The codec is P2's ADR-UNIT-14 and FMT-QTY-1's JSON projection. Every exact integer is a JSON string matching
    `-?(0|[1-9][0-9]*)` and not `-0`, with its unit and basis beside it, and a violation refuses 175. Exact
    integers include masses in µg, energy in 10⁻⁸ J, money in 10⁻⁴ minor units, ids and sequence numbers. P5A
    adds no second codec and no second refusal code.
  - P5A applies the codec to the boundaries it owns: `fconc-wire` types (FMT-ENV-1), the MCP sidecar's tool
    inputs and results, exchange objects, FA intents and suite schemas. `xtask check-wire-lossless` rejects an
    exact field typed as a JSON number in any of them.
  - The one exception is P4's ADR-SURF-06: the envelope's `v` and `exit` stay JSON numbers, because they are
    `u8` values that the spine fixes (§S10), far inside 2⁵³. The check allows exactly those two fields. Estimates
    that are floats stay JSON numbers with their stated precision, unless a certificate binds their bits.
  - The grammar also excludes whitespace, an exponent, `+`, a leading zero and `-0` (the regex alone admits
    "-0"; P2 ADR-UNIT-14 bars it). FC's decoder enforces that, and so does the sidecar's from M2.
  - Certificate-bearing payloads are byte-preserved. No intermediary parses and re-serializes them; they travel
    as their canonical bytes plus a digest.
  - An f64 whose bits a certificate binds travels as its 16-hex-digit IEEE-754 pattern, beside a display decimal.
  - Why: P2 sets the scale. 2⁵³ µg ≈ 9,007 t, 2⁵³ × 10⁻⁸ J ≈ 90.07 MJ and 2⁵³ money quanta ≈ $9.007 × 10⁹
    (DERIVATION, `python3 -I`), all ordinary in a national twin or a company book. The loss happens at hops that
    no FC codec runs in: a JavaScript `Number` in an agent client, or a re-serializing proxy. fastmcp's
    `arbitrary_precision` helps that one Rust process and nothing downstream of it (GPR A08).

```rust
// suite-schemas registry row (FMT-SUITE-1; DESIGN).
pub struct SuiteSchema {
    pub concept: Concept, pub version: SemVer, pub compat: Compat, pub migration: Option<MigrationRef>,
    pub digest: Digest32, pub conformance_pack: CasRef,
    pub runtime_free: bool,               // checked: no Cx, region, scheduler or handle type anywhere in it
}
pub enum Compat { Backward, Forward, Full, Breaking }
pub struct ExactInt(pub i128);            // serializes only as a canonical decimal string (P2 ADR-UNIT-14)
```

- **Fixtures for GATE-WIRE-LOSSLESS-01.** The gate is staged by what exists (ADR-ATLAS-06; IR-27 F07):
  - **Leg (a), M0.** Rust → JSON → a JavaScript client in the oracle closure → JSON → Rust, through the CLI's
    JSON and FC's decoder only. It runs every FX-WIRE-MCP-01 case, its control and FX-WIRE-MCP-02.
  - **Leg (b), M2.** The same corpus through the `fconc-mcp` sidecar (mcp closure, M2), including the sidecar's
    own refusals for FX-WIRE-MCP-02.
  - **Leg (c), M3.** P4's workbench payloads (the workbench is M3).
  - FX-WIRE-MCP-01 carries P2's FX-WIRE-INT-01 cases plus industrial quantities through Rust → JSON → (from M2,
    the MCP sidecar →) a JavaScript client in the oracle closure → JSON → Rust, and the bytes must be identical.
    - P2's cases: 2⁵³ + 1 = "9007199254740993"; u64::MAX + 1 = "18446744073709551616";
      i128::MIN = "-170141183460469231731687303715884105728"; i128::MAX =
      "170141183460469231731687303715884105727"; and −1 µg.
    - Industrial quantities: 1 st = "907184740000" µg; 10⁹ st = "907184740000000000000" µg, which exceeds u64::MAX
      (DERIVATION); a −10⁹ st return.
  - Its negative control sends 2⁵³ + 1 as a JSON number. The JavaScript leg reads 9007199254740992, and FC's
    decoder must refuse the message (175) rather than accept the altered value.
  - FX-WIRE-MCP-02 adds the encodings P2's list does not name: "+1", "1e3", " 1", and a duplicate key at depth 3.
    It also repeats P2's "-0" and "007" for the sidecar leg. Each must refuse 175 at FC's decoder (M0) and at
    the sidecar's (M2).
  - Both fixtures also run through P4's schemas (P4 request), each at its leg: the agency, clock and gym fields
    of P4 ADR-SURF-06 on leg (a) as each verb exists (gym verbs from M1), the §29 MCP tool inputs and results on
    leg (b), and the workbench payloads on leg (c). P4 uses P2's 175 for a bad encoding, so no projection-specific
    code is added.
- **Fixtures for GATE-SUITE-CONF-01.**
  - FX-SUITE-CONF-01: one corpus decodes and verifies identically in FC and in each sibling consumer that has
    code. It holds custody receipts, a claim with uncertainty, an obligation set, a verification envelope and a
    `QuadStamp`.
  - FX-SUITE-CONF-02: a `MassLb`-typed field in any schema fails before a product release (569), and a schema
    change without its compatibility class fails (575).
  - FX-SUITE-CONF-03: a schema naming a `Cx` fails (513).

| Gate | When | Pass rule |
|---|---|---|
| GATE-WIRE-LOSSLESS-01 | (a) M0 CLI/JS; (b) M2 sidecar; (c) M3 workbench | each leg: FX-WIRE-MCP-01 byte-identical, control caught; FX-WIRE-MCP-02 all refuse 175 |
| GATE-SUITE-CONF-01 | M0 FC side; M2–M3 sibling legs as code exists | FX-SUITE-CONF-01…03; every schema has compat, digest |

- Both gates are DSR required checks (ADR-SUB-13), so a suite-wide type mismatch fails before any release.
- **CAP-GENEALOGY runs on these schemas** (IR-25). The FQ custody receipt (§35.4), the batch and load records, the
  claim identity and the FA intent key with its recorded outcome (§35.6) are suite concepts. So the chain from
  lot to batch, load, placement, test, disposition, invoice, claim and cash is one typed chain whose links are
  digests. The genealogy debugger (P2 §12, P3C §25) walks it and names the first link where two runs diverge. A
  link across a sibling counts only when that sibling's GATE-SUITE-CONF-01 leg passes; otherwise it is shown as
  FC's copy, with its pin.
- **OPEN-SUITE-HOME.** Where does `suite-schemas/` live once two siblings conform: FC's repository or a separate
  repository of the owner's? Owner: the owner; due M2; default: FC's repository, read by siblings by digest.
- **No-claims.** No sibling conformance is claimed. Until each sibling runs it, FC's corpus is shown to decode in
  FC only.

```PART-REGISTERS
ADR-SUB-01 | main consumes crates.io asupersync =0.7.0, defaults off, no patch, path or git source | §30.3
ADR-SUB-02 | main and core build on stable Rust 1.95, edition 2024 | §30.3
ADR-SUB-03 | runtime features read from the v0.7.0 tag: proc-macros and process; four features banned | §30.3
ADR-SUB-04 | lab only in fconc-labtests with defaults off; frankenlab only as a pinned lab-closure CLI (GPR A11) | §30.3
ADR-SUB-05 | no exact-DPOR claim from 0.7.0; lab evidence is seed-sweep determinism only | §30.3
ADR-SUB-06 | "built on asupersync" means a reached non-test Cx call site (MOR C004 option b) | §30.3
ADR-SUB-07 | kernels take a std-only KernelCtl and never see a Cx | §30.3
ADR-SUB-08 | ingest/ is a permanent closure under a non-agent OS account | §30.3
ADR-SUB-09 | fsqlite enters main only if H-FSQL-GIT yields one asupersync package id | §30.3
ADR-SUB-10 | no model-family gate; AgentProvenance recorded on receipts, read by no admission path | §30.3
ADR-SUB-11 | production, test, lab and release closures qualified separately with exact commands (GPR A11) | §30.3
ADR-SUB-12 | the allowlist is a reviewed, fully pinned transitive closure in registries/closure.toml (GPR A10) | §30.3
ADR-SUB-13 | DSR is the build, qualification and release authority; no GitHub Actions workflows (GPR A15) | §30.3
INV-SUB-1 | each core crate's closure equals its reviewed FMT-CLOSURE-1 rows; serde closure only via fconc-wire | §30.8
INV-SUB-2 | exactly one asupersync package id per closure per target; registry source in main | §30.8
INV-SUB-3 | only fconc-runtime and fconc-projection name asupersync; doctor reaches a real Cx call | §30.8
INV-SUB-4 | a Cx never crosses a process, enters a wire type or reaches a core crate | §30.8
INV-SUB-5 | only fconc-sealer scores; receipts carry core, spec, artifact, seed, closure and numeric-profile digests | §30.8
INV-SUB-6 | no frankensim crate in any FC Cargo closure except worker-fsim's | §30.8
INV-SUB-7 | every lift, corpus and worker carries a provenance row and digest | §30.8
INV-PROV-1 | every enrolment and artifact carries AgentProvenance; no admission, scoring or promotion path reads it | §30.8
INV-SUB-8 | production, test and release closures resolve zero unstable features on every target (GPR A11) | §30.8
INV-SUB-9 | every qualification record is a DSR required-check receipt; no .github/workflows file (GPR A15) | §30.8
G-STACK-LAB | asupersync::lab only under fconc-labtests; frankenlab in no FC Cargo graph | §30.8
G-STACK-NIGHTLY | zero #![feature( attributes in main fconc-* crates; necessary, not sufficient (INV-SUB-8) | §30.8
FCONC-REF-510 | SecondRuntimeId: more than one asupersync id in a closure, or main lacks =0.7.0 (exit 8) | §30.9
FCONC-REF-511 | RuntimeSourceNotRegistry: main's asupersync from a path, git or patch source (exit 8) | §30.9
FCONC-REF-512 | BannedRuntimeFeature: a banned asupersync feature selected in main (exit 8) | §30.9
FCONC-REF-513 | CxOutsideRuntime: a Cx in a core crate, wire type or kernel signature (exit 8) | §30.9
FCONC-REF-514 | CoreClosureViolation: a forbidden package in a core crate's closure (exit 8) | §30.9
FCONC-REF-515 | FeatureGateInFconc: #![feature( in a main fconc-* crate (exit 8) | §30.9
FCONC-REF-516 | LiftDrift: a lifted file's SHA-256 differs from its lifts.toml row (exit 8) | §30.9
FCONC-REF-517 | DependencyRowIncomplete: no exact pin, licence digest or stack-lock row (exit 8) | §30.9
FCONC-REF-518 | FrankenSimLinked: an fs-* crate in an FC closure other than worker-fsim (exit 8) | §30.9
FCONC-REF-519 | PinMoveInCampaign: a pin moves during an open confirmation campaign (exit 6) | §30.9
FCONC-REF-520 | NoRealCallSite: INT-AS-001 finds no reached Cx call site (exit 8) | §30.9
FCONC-REF-521 | WorkerPinDrift: worker rev, binary or exit-table digest differs (exit 6) | §30.9
FCONC-REF-522 | ClosureCrossing: main depends on an ingest, mcp, worker or oracle crate (exit 8) | §30.9
FCONC-REF-523 | SealerLinked: an agent-facing binary's closure contains fconc-sealer (exit 8) | §30.9
FCONC-REF-524 | UnstableFeatureInStableClosure: an unstable feature in a production, test or release closure (exit 8) | §30.9
FCONC-REF-525 | ClosureRowUnreviewed: a package, feature, source or target off its reviewed row, or expired (exit 8) | §30.9
FCONC-REF-526 | WorkflowOrForeignRelease: a .github/workflows file, or an artifact released outside DSR (exit 8) | §30.9
FCONC-REF-527 | RequiredCheckMissing: a foundational gate not in required_checks, or no DSR receipt (exit 8) | §30.9
FCONC-REF-528 | ReleaseBindingMismatch: receipts bind different source, toolchain or closure hashes (exit 8) | §30.9
INT-AS-001 | M0: one runtime id per closure per target, registry source, a reached Cx call site | §30.11
GATE-CORE-01 | M0: each core crate's closure per target and closure equals its reviewed rows; PX-SUB-01 refuses | §30.11
GATE-CLOSURE-01 | M0: production, test, release closures resolve 0 unstable features; PX-SUB-02, -03 refuse | §30.11
GATE-REL-DSR-01 | M0: DSR validate, exact dry-run, required checks under --skip-checks, binding, offline verify | §30.11
PX-SUB-01 | planted: a transitive runtime, network or links-native crate under fconc-ledger must refuse 525/514 | §30.11
PX-SUB-02 | planted: a dev-dependency on asupersync with defaults on (nightly-outcome-try) must refuse 524 | §30.11
PX-SUB-03 | planted: frankenlab as a dev-dependency must refuse 524 | §30.11
PX-REL-01 | planted: a contradictory DSR source or target declaration must fail dsr repos validate | §30.11
PX-REL-02 | planted: a --skip-checks run missing a required-check receipt must refuse 527 | §30.11
GATE-MAIN-STABLE-01 | M0: main checks on Rust 1.95.0 with zero feature attributes in fconc-* crates | §30.11
GATE-LIFT-01 | M0: every lifted file has header, row, matching SHA-256 at origin and a guard test | §30.11
GATE-PROV-01 | M0: every golden receipt carries both provenance records; 0 readers of AgentProvenance | §30.11
GATE-LAB-01 | M1: lab seeds 0-999 on the 12 fed oracles, no leaks, no divergent traces; the lab closure replays one trace | §30.11
GATE-SUB-DRIFT-01 | quarterly: a dated sibling drift record with every HEAD move decided | §30.11
BET-B1-1 | H-FSQL-GIT: fsqlite git 5a171382 plus registry =0.7.0 resolve to one id | §30.11
BET-B1-2 | main and core build on stable 1.95 | §30.11
BET-B1-7 | the next asupersync release keeps lab behind full-runtime | §30.11
KILL-AS | ImplementationDefect: INT-AS-001 fails after one fix cycle; StdFallback state; reentry by new record | §30.11
KILL-FSQL-MAIN | PolicyIneligible: BET-B1-1 fails; projections in ingest on =0.5.1; reentry after UA-FSQL-1 | §30.11
KILL-CORE | BudgetExceeded: review over 10% of M0 bead agent-hours (IR-28 G11); reviewed exception rows, never a warning (GPR A10; IR-21) | §30.11
OPEN-RIDER-FC | closed (IR-13): the suite is the owner's own; no rider gate | §30.12
OPEN-AS-MEANING | closed by the brief: real runtime use, option (b) (ADR-SUB-06) | §30.12
OPEN-SUB-ED25519 | closed with the rider (IR-13); no ed25519 in the core | §30.12
OPEN-LIC-FC-OWN | FC's own LICENSE text | §30.12
OPEN-FSQL | fsqlite in main or in ingest; default ingest | §30.12
OPEN-NAME-FC | reserving fconc-* names on crates.io | §30.12
OPEN-AS-NEXT | the next asupersync release (lab gate, DPOR); default stay on =0.7.0 | §30.12
OPEN-TOOLCHAIN | main toolchain; closed by ADR-SUB-02 | §30.12
OPEN-DSR-NATIVE | DSR's native path with no workflow file; default release nothing, never GitHub Actions | §30.12
FMT-PROV-1 | AgentProvenance: class, provider, model id, harness; stamped into every receipt | §30.7
FMT-STACK-LOCK-1 | franken-stack.lock row: posture, pin, closure, gate, fallback and licence digests | §30.6
FMT-CLOSURE-1 | registries/closure.toml row: package, pin, checksum, kind, features, targets, licence, review | §30.6
ADR-ATLAS-01 | three layers (core, shell, edge closures); edges point down only | §31.3
ADR-ATLAS-02 | each module carries its future crate boundary; splits are file moves | §31.3
ADR-ATLAS-03 | fconc-sealer is unreachable from every agent-facing binary | §31.3
ADR-ATLAS-04 | solvers admitted per problem family in registries/solvers.toml | §31.3
ADR-ATLAS-05 | every crate ships CONTRACT.md with the five headings | §31.3
ADR-ATLAS-06 | every crate states DI/TF/IV/AP maturity per milestone; the atlas DAG is checked (GPR A13; IR-21) | §31.3
FMT-ATLAS-1 | registries/atlas.toml row: crate, layer, milestone, maturity per milestone, dependencies | §31.4
FCONC-REF-450 | SolverUnadmitted: a solver not admitted for the problem family (exit 3) | §31.6
FCONC-REF-451 | SolveBudgetExhausted: WorkBudget hit; incumbent and bound returned (exit 4) | §31.6
FCONC-REF-452 | GapAboveBound: verified gap above the registered bound (exit 4) | §31.6
FCONC-REF-453 | CertificateRejected: fconc-verify cannot re-check the certificate (exit 8) | §31.6
FCONC-REF-454 | InfeasibleCertified: empty feasible set proved by a verified Farkas ray, cut or closed tree (exit 3) | §31.6
FCONC-REF-455 | SolverInputRefused: NaN, bad or missing weight, overflow or size cap (exit 3) | §31.6
FCONC-REF-456 | OracleAnswerCited: an oracle output offered as an answer (exit 3) | §31.6
FCONC-REF-457 | ExactVerifyBudget: exact re-check exceeds its arithmetic budget (exit 4) | §31.6
FCONC-REF-458 | UncertifiedNegativeOutcome: infeasible or unbounded without a verifiable certificate (exit 8) | §31.6
FCONC-REF-459 | HeuristicBoundAsVerified: a heuristic bound cited as a gap, optimality or exact claim (exit 3) | §31.6
FCONC-REF-530 | CrateCapExceeded: GATE-SCOPE-01 crate count exceeded through M1 (exit 8) | §31.8
FCONC-REF-531 | ContractIncomplete: a CONTRACT.md heading or a refusal owner missing (exit 8) | §31.8
FCONC-REF-532 | LayerViolation: a dependency edge points up a layer or across a module boundary (exit 8) | §31.8
FCONC-REF-533 | WipAlarm: after M1, more than 8 main crates changed in 14 days (exit 4) | §31.8
FCONC-REF-534 | ImplementedUnbacked: "Implemented" claimed with fewer than 7 parts (exit 8) | §31.8
FCONC-REF-535 | MilestonePrerequisiteUnavailable: an edge to a crate below its required maturity (exit 8) | §31.8
GATE-SCOPE-01 | through M1: main ≤ 12 and ingest ≤ 2 crates; after M1 a ≤ 8 WIP alarm | §31.8
GATE-CONTRACT-01 | every crate has CONTRACT.md headings; no unowned refusals or layer violations | §31.8
GATE-ATLAS-DAG-01 | M0, every PR: 0 unsatisfiable atlas edges; FX-ATLAS-DAG-01 rejected on each old edge | §31.8
FX-ATLAS-DAG-01 | the pre-revision atlas; its M0 sealer, M0 projection, M1 worker and M0 MCP/workbench wire edges each refuse 535 | §31.8
GATE-SOLVE-01 | M1: 100/100 smoke LPs vs HiGHS plus six adversarial families with exact certificates | §31.8
GATE-SOLVE-CERT-01 | M1: 1,000/1,000 certificate mutants rejected; 458, 459 and 457 fire (GPR A14) | §31.8
GATE-SOLVE-02 | M2: ≥ 40/50 FC-2 campaign instances within 2% of HiGHS; IE band, n = 100 resample, a second IE is terminal | §31.8
GATE-SOLVE-03 | M2: ≥ 45/50 bounded B&B instances within the stated gap of HiGHS; IE band, n = 100 resample, a second IE is terminal | §31.8
KILL-DECOMP | ImplementationDefect or BudgetExceeded once a GATE-SOLVE-02 or -03 shortfall is established; VerifiedGap fallback | §31.8
OPEN-FSCI | consume fsci-opt in the shell; default Oracle only | §31.8
ADR-MATDB-01 | routing: card data and oracle tests upstream, laws FC-native, cemdb for the rest | §32.3
ADR-MATDB-02 | the reader contract: TSV at the pin, BLAKE3, upstream refusals, bounded rows refused | §32.3
ADR-MATDB-03 | FrankenSim physics only through the worker-fsim lane; Consume needs RECONV | §32.3
ADR-MATDB-04 | claim-level admission with correlation groups, joint constraints and consumer dependency sets (GPR A18) | §32.3
ADR-MATDB-05 | pack rights use P5B's SourceRights and LicenceObligations per operation; Unknown stays Unknown (GPR A16) | §32.3
INV-MATDB-1 | every kernel material number traces to a MaterialReceipt or a boxed FC-native law | §32.3
INV-MATDB-2 | out-of-box, cross-reference-set and unaliased queries refuse, never extrapolate | §32.3
INV-MATDB-3 | a consumer uses only admitted claims of its dependency set; correlated claims are drawn jointly | §32.3
INV-MATDB-4 | an output's obligations are the union of its sources'; every operation is screened per source | §32.3
FMT-CEMDB-EXT-1 | cemdb/<pack>/fconc_ext.tsv, header fconc.cemdb-ext.v2 (S1-S7: rights, correlation, admission) | §32.6
KAT-FSIM-18 | KAT-12's feed with 0.50 points of non-carbonate CaO: 2.0221 GJ/t (GPR D10) | §32.5
KAT-FSIM-19 | KAT-12's feed with MgO from magnesite: +0.1200 GJ/t and +0.052522 t CO2/t (GPR D10) | §32.5
KAT-FSIM-20 | aging chloride, ages 1 to 25 yr, m = 0, 0.5, 1: Theta 24, 8, 3.218876 D0 yr; C/Cs 0.19890, 0.02607, 0.00045 | §32.5
KAT-FSIM-21 | the terminal shortcut 4.8 D0 yr (C/Cs 0.00407) must fail against 0.02607 at m = 0.5 (GPR D15) | §32.5
FCONC-REF-540 | MatdbPackDigestMismatch: a pack's BLAKE3 differs from its pin (exit 8) | §32.8
FCONC-REF-541 | BoundedUncertaintyRow: a bounded uncertainty row is queried (exit 3) | §32.8
FCONC-REF-542 | OutsideValidityDomain: the query leaves the card's validity box (exit 3) | §32.8
FCONC-REF-543 | BondDomainRefused: Bond called with P80 below 70 µm (exit 3) | §32.8
FCONC-REF-544 | BoguePotentialAsPhase: Bogue output reported as a measured phase (exit 3) | §32.8
FCONC-REF-545 | MixedReferenceSet: a derived value mixes thermochemical reference sets (exit 3) | §32.8
FCONC-REF-546 | AliasUnregistered: a key variant without a signed alias row (exit 3) | §32.8
FCONC-REF-547 | ShiftedMobilityAsMaturity: ShiftedMobility cited as a maturity method (exit 3) | §32.8
FCONC-REF-548 | MatdbRightNotPermitted: a matdb pack's met right is Denied, Unknown or ungranted; sole matdb rights code (exit 3) | §32.8
FCONC-REF-549 | FalseFriendSource: a non-cementitious pack matched by name (exit 3) | §32.8
FCONC-REF-550 | WorkerExchangeUnverified: a worker-fsim object fails signature or digest (exit 8) | §32.8
FCONC-REF-551 | ClaimDependencyUnadmitted: a claim in the consumer's dependency set is not admitted (exit 3) | §32.8
FCONC-REF-552 | CorrelatedClaimsAsIndependent: claims of one correlation group combined as independent (exit 3) | §32.8
FCONC-REF-553 | ClaimSubstitution: a missing claim filled from another pack or a default (exit 3) | §32.8
FCONC-REF-554 | PartialThermoTermAsTotal: KAT-12's calcite term reported as total duty or kiln duty (exit 3) | §32.8
GATE-MATDB-01 | M1: consumed packs digest-equal to frankensim's compiler (pinned Oracle binary; worker from M2) | §32.9
GATE-MATDB-CLAIM-01 | M1: FX-MATDB-CORR-01, -JOINT-01, -SUBSET-01, -SUBST-01 pass (GPR A18) | §32.9
GATE-MATDB-LIC-01 | M1: FX-LIC-MIX-01, -NC-01, -ODBL-01, -CACHE-01, -UNK-01 pass; no coerced rights (GPR A16) | §32.9
FX-MATDB-CORR-01 | two measurements from one specimen, correlation unstated, count as one specimen | §32.9
FX-MATDB-JOINT-01 | 10^4 joint oxide draws all lie on the composition simplex; marginals refuse 552 | §32.9
FX-MATDB-SUBSET-01 | a pack with one admitted and one unrelated unstated claim serves only consumers excluding it | §32.9
FX-MATDB-SUBST-01 | a missing claim drawn from another pack or a default refuses 553 | §32.9
FX-LIC-MIX-01 | a CC BY + ODbL + contract-restricted output carries the union of obligations | §32.9
FX-LIC-NC-01 | internal commercial analysis of an NC source refuses 548 without a separate permission | §32.9
FX-LIC-ODBL-01 | an ODbL source in a permitted produced work reaches the produced-work cell | §32.9
FX-LIC-CACHE-01 | caching is evaluated per source and operation | §32.9
FX-LIC-UNK-01 | an Unknown rights cell stays Unknown and the operation refuses 548 naming it | §32.9
GATE-KAT-FSIM-01 | M1: all 21 KATs at tolerance; KAT-4 records Bogue outside U | §32.9
GATE-UPSTREAM-01 | M1: KILN_FUELS packs and one oracle test proposed upstream | §32.9
GATE-FC-FSIM-RECONV | before any fs-* Consume: one id, no ../../../ paths, FC toolchain, pinnable alone | §32.9
KILL-UPSTREAM | MissingAccess or PolicyIneligible: P0 packs declined or not landed by M2; CemdbLocal state, reentry at a new pin | §32.9
KILL-FC-FSIM-CONSUME | PolicyIneligible: RECONV not met by M3; Lift, Data and Worker until a new RECONV record | §32.9
OPEN-MATDB-CAP | do cement leaf laws go into matdb after the v1 freeze (owner) | §32.9
OPEN-FSQTY-0831 | does fs-qty build on nightly-2026-08-31 | §32.9
UA-FSIM-1 | hydration heat source on local equivalent age coupled into fs-conduction (CAP) | §32.7
UA-FSIM-2a | calcination cards: NBS-1989 CO2(g); calcite and CaO high-T cp (CARD, P0) | §32.7
UA-FSIM-2b | MineralReaction::CalciteCalcination endpoint (CAP) | §32.7
UA-FSIM-3 | aging viscoelastic creep and shrinkage law (CAP) | §32.7
UA-FSIM-4 | D(t, T) solute transport, surface build-up, threshold, carbonation (CAP) | §32.7
UA-FSIM-5 | clinker-phase thermochemistry cards from redistributable sources (CARD, P1) | §32.7
UA-FSIM-6 | oracle tests for existing leaf laws: KAT-5, -6, -7, -9 (ORC, P0) | §32.7
UA-FSIM-7 | fine-grinding regime below 70 µm or a VRM/separator card (CAP) | §32.7
UA-FSIM-8 | method-precision pack family, joint with aggregates (CARD, P1) | §32.7
UA-FSIM-9 | machine-readable licence class (INFRA, P1) | §32.7
UA-FSIM-10 | mixed-convection combination rule (CAP) | §32.7
UA-FSIM-11 | canonical alias table for property and axis keys with a ratchet (P0) | §32.7
UA-FSIM-12 | one asupersync identity in frankensim; no ../../../ paths (INFRA) | §32.7
UA-FSIM-13 | 40 CFR 98 Table C-1 fuel packs and Subpart H constants (CARD, P0) | §32.7
UA-FSIM-14 | refractory brick and castable cards with k(T) (CARD, P2) | §32.7
UA-FSIM-15 | bulk-solids cards and a Janssen oracle (CARD+ORC, P3) | §32.7
UA-FSIM-16 | concrete-pumping lubrication-layer law (CAP) | §32.7
UA-FSIM-17 | SCM composition and reactivity cards (CARD, P1) | §32.7
UA-FSIM-18 | NASA-9 NO, NO2, HCl and alkali chloride vapour (CARD, P2) | §32.7
UA-FSIM-19 | register matdb-query, comminution, shifted-mobility maturity levels (INFRA) | §32.7
UA-FSIM-20 | StandardConformance colour; withdrawn | §32.7
UA-FSIM-21 | CEMENT_* guides as pack documentation; non-blocking CAP | §32.7
UA-FSIM-22 | document or remove the 2 bounded rows the compiler rejects (INFRA) | §32.7
UA-FSIM-23 | joint records and per-claim admission in cementitious packs; decode the suite corpus (CARD, INFRA) | §32.7
UA-FSIM-24 | single-set reaction enthalpy: clay dehydroxylation, clinker-phase formation, magnesite (P3A OPEN-KILN-7) | §32.7
UA-FSIM-25 | SCM family cards: silica fume C1240, ground glass C1866, metakaolin or calcined clay, harvested ash | §32.7
ADR-FQ-01 | the aggregates seam is by reference through exchange roots, no shared code | §35.3
ADR-FQ-02 | AggCustodyReceipt is adapted from CustodyTransferEvent with derived fields | §35.3
ADR-FQ-03 | FQ masses enter canonical Mass exactly; off-lattice values emit a QuantizationEvent; MassLb removed | §35.3
ADR-FQ-04 | no time limit crosses the seam; per-order purchaser_discharge_limit_min | §35.3
ADR-FQ-05 | joint pits: ownership follows the parcel's custody destination | §35.3
ADR-FAB-01 | franken_accounting runs only as a pinned subprocess Worker | §35.3
ADR-FAB-02 | FA postings are signed, durable outbox intents with one structured exit translation | §35.3
ADR-FAB-03 | FA carries money summaries and HOUR/EACH; a treatment only after its FMT-FACAP-1 row passes its fixture | §35.3
ADR-FAB-04 | one FA capability matrix (IR-26 L2): rows with evidence, fixtures, scope, fallback, owner, IR-21 maturity | §35.3
ADR-FAB-05 | FA outcomes translate by (exit, FA-REF code) to FC exit, commit state and retry (GPR A19) | §35.3
ADR-FAB-06 | the outbox state machine and exchange-root publish are crash-consistent (GPR A20) | §35.3
INV-FAB-1 | no fa or fa-* package in any FC lock | §35.3
FMT-FAINTENT-1 | the FA intent: slot key grammar, MMR source_digest, row, leg and size limits | §35.3
FMT-FACAP-1 | the one FA matrix (IR-26 L2; absorbs P3C FMT-FA-CAP-1): capability or FinTreatment, evidence, fixtures, scope, fallback, maturity, work item | §35.3
FX-FA-POST-01 | joint FC+FA fixture: monthly money summary posting in one book | §35.3
FX-FA-STAT-01 | joint fixture: HOUR and EACH statistical quantities | §35.3
FX-FA-MASS-01 | joint fixture: tonne and yd3 balances; refuses until UA-FA-1 | §35.3
FX-FA-IC-01 | joint fixture: intercompany elimination within one book | §35.3
FX-FA-UPI-01 | joint fixture: intercompany inventory on hand at period end, external resale, partial return | §35.3
FX-FA-XBOOK-01 | joint fixture: cross-book consolidation; refuses until UA-FA-3 | §35.3
FX-FA-NCI-01 | joint fixture: partial ownership, a mid-period ownership change, and an acquisition leg with goodwill and pre-acquisition RE | §35.3
FX-FA-RECON-01 | joint fixture: the bridge dies after FA commits, before FC reads; one entry, FC Reconciled | §35.3
FX-FA-FX-01 | joint fixture: FX translation and CTA; refuses until UA-FA-18 | §35.3
FCONC-REF-500 | FaLinkRefused: an fa* package in an FC lock (exit 8) | §35.7
FCONC-REF-501 | AuthoritativeBalanceUncertified: FA balance cited as authority, no certificate (exit 3) | §35.7
FCONC-REF-502 | EvidenceTripleMissing: an FA intent lacks its evidence triple (exit 3) | §35.7
FCONC-REF-503 | PerTicketPosting: a per-ticket or per-load FA posting (exit 3) | §35.7
FCONC-REF-507 | FaPinDrift: FA rev, binary or exit-table digest differs (exit 6) | §35.7
FCONC-REF-508 | FaExitUntranslated: an (exit, FA-REF) pair outside the pinned tables, signal or timeout (exit 9) | §35.7
FCONC-REF-509 | FaOutboxReplayMismatch: one intent key with different bytes (exit 6) | §35.7
FCONC-REF-560 | AggSchemaDrift: FC's schema copy differs from the pinned sibling digest (exit 8) | §35.7
FCONC-REF-561 | SilentUnitConversion: a mass crosses without a recorded bridge (exit 3) | §35.7
FCONC-REF-562 | AggPropertyRefUnresolved: a reference resolves to no pinned pack row (exit 8) | §35.7
FCONC-REF-563 | TimeLimitFromSeam: a time limit read from a seam object (exit 3) | §35.7
FCONC-REF-564 | SeamDefaultDischargeLimit: a global discharge default at import (exit 3) | §35.7
FCONC-REF-565 | MoistureBasisUnbridged: moisture without mass state and fraction basis (exit 3) | §35.7
FCONC-REF-566 | JointPitUnassigned: one pit in both roles without SeamOwnership rows (exit 3) | §35.7
FCONC-REF-567 | ExchangeWriteOutsideRoot: a write outside FC's own exchange root (exit 7) | §35.7
FCONC-REF-568 | AdapterFieldMissing: a derived adapter field or the clock map is missing (exit 3) | §35.7
FCONC-REF-569 | RetiredMassRepresentation: MassLb or another non-canonical mass type in a seam or schema (exit 8) | §35.7
FCONC-REF-570 | MoistureRatioDomain: a moisture ratio out of domain, or a ratio bridge applied to a mass (exit 3) | §35.7
FCONC-REF-571 | OutboxStateRegression: an outbox transition skips or reverses a state (exit 6) | §35.7
FCONC-REF-572 | RestoredSnapshotBehindBook: a restored snapshot meets unknown fconc1 keys in FA (exit 6) | §35.7
FCONC-REF-575 | SchemaCompatUndeclared: a suite schema changes without compatibility class and migration (exit 8) | §35.7
FCONC-REF-576 | FaCapabilityUnadmitted: an FA treatment claimed before its capability fixture passes (exit 3) | §35.7
GATE-FQ-IFACE-00 | each milestone, warn: schema copy diffed against the pinned sibling plan digest | §35.8
GATE-FQ-IFACE-01 | sibling code exists, M3 at the latest (else KILL-FQ-BYREF): 10/10 golden rows per object decode identically (40/40) | §35.8
GATE-FA-02 | M0: zero fa* packages in every FC lock | §35.8
INT-FA-001 | M3: each intent kind round-trips; identical resubmission idempotent; changed bytes give 509 | §35.8
GATE-FAB-EXIT-01 | M3: every pinned (exit, FA-REF) pair, signal and timeout maps per the structured table | §35.8
GATE-FQ-MASS-01 | M0: the four seam mass fixtures pass; 0 MassLb in FC types; PX-SEAM-02 refuses (GPR A07) | §35.8
GATE-OUTBOX-CRASH-01 | FA leg of P2 GATE-CRASH-01: M2 against an FA double, M3 against pinned fa (GPR A20) | §35.8
FX-OUTBOX-CRASH-01 | kill at each of 7 outbox boundaries, then restart and clean-host restore; one FA entry per key | §35.8
GATE-FA-CAP-01 | M3: every FMT-FACAP-1 row complete with maturity; IV only on a pack-oracle match; 576 and 771 hold | §35.8
PX-SEAM-01 | planted: a short-ton value read as lb with no bridge must refuse with 561 | §35.8
PX-SEAM-02 | planted: whole-pound rounding of a tonne source (the MassLb path) must refuse 569 | §35.8
FX-FQ-MASS-01 | t, st, lb, kg round trips through SeamMass, from 1 ug to 10^9 st, byte-identical | §35.6
FX-FQ-MASS-02 | one-third st and a 1 ug three-way split emit QuantizationEvents and conserve exactly | §35.6
FX-FQ-MOIST-01 | exact wet/dry ratio round trips; out-of-domain ratios and ratio-on-mass refuse 570 | §35.6
FX-FQ-CONS-01 | dispatch, receipt, inventory, partial return: physical residual exactly 0 | §35.6
FX-OUTBOX-TZ-01 | a DST-fold negative adjustment maps to the same period under the recorded and a newer tzdb | §35.8
KILL-FQ-BYREF | MissingAccess: sibling ids churn across two revisions after M1, or no stable-id revision by M3; Copied state (CopiedFrom values on churn, FcSourced with no sibling code), reentry on stable ids | §35.8
OPEN-FQ-SCHEMA | freeze of the four aggregates exchange objects | §35.8
OPEN-FQ-WD | ownership of agg-concrete-water-demand-v1 | §35.8
OPEN-FQ-JOINTPIT | sibling acceptance of the joint-pit rule | §35.8
OPEN-FA-PIN | FA moving off asupersync 0.5.0 | §35.8
UA-FQ-1 | freeze std+serde exchange formats for the four objects with SG basis and FM | §35.9
UA-FQ-3 | contract-parameterized discharge limits, no global window | §35.9
UA-FQ-4 | per-ticket delivered moisture with basis, sampling time and point; gradation sample id | §35.9
UA-FQ-5 | a seeded supply-disruption feed | §35.9
UA-FQ-6 | a shared geo/CRS and haul-graph crate with forestry | §35.9
UA-FQ-7 | aggregate thermal and elastic properties; a lightweight C330 class | §35.9
UA-FQ-8 | product_id, destination_site and internal_transfer on CustodyTransferEvent | §35.9
UA-FQ-9 | adopt the joint-pit ownership rule and CoProductAllocation | §35.9
UA-FQ-10 | a joint METHOD_PRECISION family with frankensim | §35.9
UA-FA-1 | mass, volume and energy units with exact ST->KG and YD3->M3 laws | §35.9
UA-FA-2 | CLI feed rows accept registered dimension kinds | §35.9
UA-FA-3 | posted eliminations with UPI; cross-book consolidation and intercompany pairs | §35.9
UA-FA-4 | authenticated SoD and delegated reviewer | §35.9
UA-FA-5 | posting cost flat in book size | §35.9
UA-FA-6 | registry-driven book-to-book reason codes | §35.9
UA-FA-7 | UoP depletion schedules and schedule supersession | §35.9
UA-FA-8 | cement and concrete document kinds | §35.9
UA-FA-9 | custom dimension kinds (truck, mix design, job, tax jurisdiction) | §35.9
UA-FA-10 | multi-period Recognize releases | §35.9
UA-FA-11 | look up a committed entry by idempotency key | §35.9
UA-FA-12 | CloseRun task cap above 16 and task generation | §35.9
UA-FA-13 | dollar-value LIFO pools | §35.9
UA-FA-14 | non-attesting simulation-clock TimeEvidence for scratch books | §35.9
UA-FA-15 | confirm grant semantics or add a government_award kind | §35.9
UA-FA-16 | PostBatch with external-feed members | §35.9
UA-FA-17 | registry hygiene: dormant clause and scoreboard counts | §35.9
UA-FA-18 | native FX translation and CTA posting | §35.9
UA-FA-19 | move off asupersync 0.5.0 | §35.9
UA-FA-20 | publish schema digests; exit_codes.toml is the contract | §35.9
UA-FA-21 | goodwill and equity-method JVs and associates in consolidation; NCI beyond one book and a single-parent tree | §35.9
FX-FA-JV-01 | joint fixture: a 50% JV and a 30% associate under the equity method; refuses 771 below IV | §35.3
UA-FA-22 | name the FA-REF code and commit state in every non-zero --json exit; decode the suite corpus | §35.9
UA-FQ-11 | carry masses as the suite's canonical Mass and moisture through MoistureBasisBridge | §35.9
UA-DSR-1 | document a workflow-free native release mode as first-class | §35.9
UA-DSR-2 | signed release revocation records honoured by verifiers | §35.9
UA-AS-1 | keep lab usable without full-runtime or document it; feed the 12 unfed oracles | §35.9
UA-FSQL-1 | publish fsqlite on asupersync ^0.7 or bless git-rev consumption | §35.9
UA-FMCP-1 | move fastmcp_rust to asupersync 0.7.x | §35.9
UA-FSEARCH-1 | move frankensearch to asupersync ^0.7 | §35.9
UA-FNX-1 | publish the overflow-safe simplex; refuse bad weights | §35.9
UA-FSCI-1 | sparse linprog/milp with presolve, time limit, gap, QP and a rayon-free mode | §35.9
UA-FMINE-1 | lift-stable tags for fmine-time, -ledger, -flow, -recon, -verify | §35.9
UA-FMINE-2 | regenerate mining plan tables from the lock | §35.9
UA-FMINE-3 | replace const FLAGS_JSON with a zero-sized type | §35.9
UA-FRR-1 | rail commodity rows for cement, clinker, fly ash, slag, gypsum | §35.9
UA-FRR-2 | a pneumatic covered-hopper car type | §35.9
UA-FRR-3 | the cement terminal as a transload or industry facility | §35.9
UA-FRR-4 | PerTon tariff fixtures for unit-train and manifest lanes | §35.9
UA-FRR-5 | a shipper-side wire crate or published API | §35.9
UA-FDIS-1 | Uom::Bag with mass basis, ShortTon and CubicYard | §35.9
UA-FDIS-2 | a bagged cement, premix and mortar SKU family | §35.9
UA-FDIS-3 | a Money scale crosswalk across suite repos | §35.9
UA-FCHEM-1 | rule on admixture scope | §35.9
UA-FCHEM-2 | admissibility of clinker oxide species in the thermochem path | §35.9
UA-FPLINE-1 | a kiln as an industrial demand node with direct connect | §35.9
UA-FPLINE-2 | an IT curtailment feed and hub gas-day price | §35.9
UA-FWM-1 | TDF, SRF, RDF supply, CKD and CCR outlets for cement kilns | §35.9
UA-FORL-1 | a PetcokeLot spec priced FOB refinery per short ton | §35.9
UA-FORL-2 | coker outage and turnaround events as a seeded feed | §35.9
UA-FFOREST-1 | an industrial kiln-fuel residue-outlet card | §35.9
UA-FFOREST-2 | a shared suite time crate | §35.9
UA-FOCR-1 | handwritten ticket fields and form extraction for tickets and mill certs | §35.9
UA-FW-1 | narrowband two-way-radio evaluation and live speaker attribution | §35.9
UA-FSS-1 | mixer-truck, chute and dust-plume classes with detection quality | §35.9
ADR-SUITE-01 | suite schemas and conformance packs first; no runtime type in a schema; no shared crate in v1 (GPR A23) | §35.10
ADR-SUITE-02 | P2's integer codec on every FC hop incl. MCP; certificate bytes never re-serialized (GPR A08) | §35.10
FMT-SUITE-1 | suite-schemas row: concept, version, compatibility class, migration, digest, conformance pack | §35.10
GATE-WIRE-LOSSLESS-01 | staged: (a) M0 CLI/JS, FC decoder; (b) M2 MCP sidecar; (c) M3 workbench; control refuses 175 | §35.10
GATE-SUITE-CONF-01 | M0 FC side, M2-M3 sibling legs: one corpus decodes identically; MassLb and Cx schemas fail | §35.10
FX-WIRE-MCP-01 | P2's wire cases plus 10^9 st through a JS client (M0), then MCP (M2), with a JSON-number control | §35.10
FX-WIRE-MCP-02 | +1, 1e3, leading space, -0, 007, depth-3 duplicate key refuse 175 at FC (M0) and the sidecar (M2) | §35.10
FX-SUITE-CONF-01 | one suite corpus decodes and verifies identically in FC and every sibling with code | §35.10
FX-SUITE-CONF-02 | a MassLb-typed field fails 569; a schema change without its compatibility class fails 575 | §35.10
FX-SUITE-CONF-03 | a schema naming a Cx fails 513 | §35.10
OPEN-SUITE-HOME | where suite-schemas lives once two siblings conform; default FC's repository | §35.10
```
