# xtask CONTRACT

Dev-layer governance checks (plan §31.5). No production crate depends on `xtask` (ADR-ATLAS-01); the atlas lists
it under `dev`, and GATE-SCOPE-01 does not count it. Built so far: `check-scope` (both legs), `check-contracts`,
`check-layers`, `check-modules`, `check-refusals` (GATE-REF-01's registry leg), `check-lifts` (GATE-LIFT-01),
`check-units` (GATE-UNIT-01), `check-stable` (GATE-MAIN-STABLE-01), `check-fcr` (GATE-QUAL-FCR-01),
`check-criterion` (GATE-QUAL-CRIT-01), `check-obligations` (GATE-QC-LB-01's M0 toy leg), `check-tz`
(GATE-TZ-01), `check-qty` (GATE-QTY-EXACT-01), `check-ot-verbs` and `check-ot-crates` (GATE-OT-01's M0 leg),
`check-core-closure` (GATE-CORE-01), `check-ticket-limit` (GATE-TICKET-LIMIT-01), `check-atlas-dag` (GATE-ATLAS-DAG-01),
`check-fa-link` (GATE-FA-02), `check-capsule` (GATE-CAPSULE-01: reproduction + `FMT-CAPSULE-1` conclusion ledger),
`check-closure` (GATE-CLOSURE-01's production, test and release legs), `check-spec-exec` (GATE-SPEC-EXEC-01),
`check-ms-dag` (GATE-MS-DAG-01), `check-kill-coherence` (GATE-KILL-COHERENCE-01), `check-numprof`
(GATE-NUMPROF-01), `check-fq-schema` (GATE-FQ-IFACE-00), `check-sealer-isolation` (GATE-SEAL-01 M0 leg),
`gen-refusals`, `gen-closure-table` (byte-identical `registries/closure_table.md`, enforced by `check-core-closure`),
`check-mirror` (GATE-DATA-02), `check-twin-table` (GATE-TWIN-TABLE-01), `check-twin-close` (GATE-TWIN-CLOSE-01's M1 leg), `check-twin-term` (GATE-TWIN-TERM-01), `check-snap` (GATE-SNAP-01, in part),
`check-twin-wx` (GATE-TWIN-WX-01), `check-twin-haul` (GATE-TWIN-HAUL-01), `check-twin-heat` (GATE-TWIN-HEAT-01),
`check-twin-kiln` (GATE-TWIN-KILN-01), `check-twin-rmx` (GATE-TWIN-RMX-01),
`check-tape-settle` (GATE-TAPE-SETTLE-01), `check-solve` (GATE-SOLVE-01), `check-think-time` (GATE-TIME-01: a kept
transcript of a program outside is played again on the engine, and has the times that the reference gave it),
`check-price-replay` (GATE-MKT-02: what the plan's three loads leave over, from the bills and from the contracts alone),
`check-process-co2` (GATE-CO2-01: the CO2 of clinker's stone by hand, by `fconc-core` and by `fconc kiln carbon`'s code),
`check-jurisdiction` (GATE-REG-03: MSHA or OSHA by the words of their agreement of 1979),
`check-instruments` (GATE-REG-01: twelve rules, laws and standards on three days, by what was known on two),
`check-pending` (GATE-REG-02: nothing that is announced or proposed binds),
`check-rec-keep` (GATE-REC-KEEP-01), and `check-all`. Outside
`check-all` are `check-head-green`, `check-tape-ops`, `check-gym-loop` (GATE-LOOP-01),
`check-day-rules` (GATE-DSP-INVAR-01), `check-twin-load` (GATE-TWIN-LOAD-01),
`check-day-ceiling` (GATE-DSP-CEIL-01), `check-ot-egress` (GATE-OT-01), `check-certificates` (GATE-LEDGER-01),
`check-robot-docs` (GATE-ROBOT-01) and
`check-seal-live` (GATE-SEAL-LIVE-01).
`tools/head_green.py` runs the four of the dispatch day as steps of their own, so a green run has their records too.
The last one exits 4 with the verdict `NotRun` while no other user runs a sealer for it. `check-atlas-dag` also checks
`registries/solvers.toml` (`ADR-ATLAS-04`).
`sha256` is lifted from franken_mining; `sha1` is original.

## Inputs

- `registries/atlas.toml` (FMT-ATLAS-1): `current_milestone`, then one `[[crate]]` row per crate with `name`,
  `layer` (`core`, `shell`, `ingest`, `dev`), `milestone`, `deps` (workspace crates it may depend on, `M1:x` for an
  edge that opens at M1) and `external` (third-party crates it may depend on); and one `[[module]]` row per module
  that will leave its crate (`crate`, `module`, `future`, `milestone`; spine §S8's arrows).
- `registries/gates.toml` (FMT-GATE-1): one `[[gate]]` row per leg. `from`, `until` and `commands` choose the leg in
  force at `current_milestone`; its `leg` names the record.
- `registries/refusals.toml` has four kinds of table:
  - `[[exit]]`: the exit classes (App. H.7).
  - `[[effect_state]]`: each state's name and wire name.
  - `[[block]]`: the owner blocks (App. I.1).
  - `[[refusal]]`: one row per code, with `code`, `name`, `meaning`, `section`, `status` (`active` or `retired`),
    `exit`, `effect_state`, `fix_cmd`, `fix_hint`, `fix_source`, and `crate` for the single originating owner.
    Optional `forwarded_by` names only downstream crates explicitly permitted to propagate that code.

  The file was imported once from the plan by `planning/tools/registries/import_refusals.py`. It is now the source.
  Some names, meanings and fix hints were added afterwards because the plan lacks them; they are marked
  `name_authored = true`, `meaning_authored = true` or `fix_source = "authored:…"`. The importer's `--check` therefore no longer matches the file.
- `crates/fconc-core/src/refusal.rs`, which `check-refusals` compares with a fresh generation.
- `registries/lifts.toml` (P-7). Each `[[lift]]` row has `source_repo`, `path`, `commit`, `sha256_at_lift`,
  `licence`, `licence_sha256`, `target`, `changes` and `guard_tests`.
- For `check-lifts`, the upstream bytes come from one of two places:
  - By default, the lift proofs in `registries/lift-proofs/<source_repo>/<object id>`. These are the raw git objects
    from each row's commit down to its file and to `LICENSE`, written by
    `planning/tools/registries/export_lift_proofs.py`.
  - With `--upstream DIR`, `git show <commit>:<path>` in `DIR/<source_repo>`.
- `registries/bridges.toml` (§8.2): one `[[bridge]]` row per bridge with `id`, `from`, `to`, `method`, `rule` and
  `constant` for a regulatory bridge, `evidence` and `usable`.
- `registries/kills.toml` (§36.4): one `[[kill]]` row per kill with `id`, `section`, `milestone`, `reads`,
  `trigger`, `class`, `bound`, `quarantine`, `fallback`, `fallback_gates`, `residual_exit`, `reentry` and `ie_only`.
  The reader refuses an unknown or `InsufficientEvidence` class, a `NoMaterialBenefitAtPrecision` row without a
  bound, an empty `fallback_gates` and a repeated id. `xtask::kills` also hosts the typed IR-21 evaluators for
  every M0 kill (`KILL-UNIT-1`, `KILL-CORE`, `KILL-AS`, `KILL-FSQL-MAIN`, `KILL-DATA-LIC`, `KILL-DATA-GHGRP`,
  `KILL-CONS-1`, `KILL-GYM-SEAL`) and `KILL-KILN-1`.
- For `check-units`, the planted-error corpus and controls in `src/units_gate.rs`, and a fixed round-trip seed
  (`0x00c0ffeef0c00001`) and count (10⁶ per pair) in `main.rs`.
- For `check-stable`, `rust-toolchain.toml`, the sources of every `fconc-*` crate, and the `ToolchainPin` that
  `fconc-core` recorded when it was built.
- The workspace, from `cargo metadata --format-version 1 --no-deps --offline`.
- From M2 on, for the after-M1 leg: `git log` of the 14 days up to the HEAD commit's committer time.
- Each crate's `CONTRACT.md`, `build.rs` and `src/**/*.rs`.

The registries are read by a strict TOML subset (`xtask::toml`): basic strings, integers, booleans, one-line
string arrays, `[[array]]` tables and comments. Anything else is refused with its line number.

## Outputs

- One gate record and run log per check (FMT-GATEREC-1, through `fconc-core::gaterec::harness`), in
  `target/gate-records/` or `--records DIR`, as case `check-scope`, `check-contracts`, `check-layers`,
  `check-modules`, `check-refusals`, `check-lifts`, `check-units` or `check-stable` of the leg in force. Every file read is an input with its BLAKE3; repository files carry capture time
  0, since their digest identifies them (INV-LEDGER-4).
- One stderr line per violation, `FCONC-REF-nnn Name (exit n): detail`. The registry leg's lines read
  `GATE-REF-01 RegistryDisagreement (exit 8): detail` instead. The arithmetic and verdict go to stdout.
- `gen-refusals` writes `crates/fconc-core/src/refusal.rs`; with `--stdout` it prints the file instead.
- Exit status (plan App. H.7; never 1): the largest exit class among the violations, so 0 clean, 4 a warning,
  8 a failure; 2 on bad usage; 5 when a registry, manifest, `cargo metadata` or `git` cannot be read.
- Verdict: `Fail` when any violation is above the warning class, else `Pass`. A WIP alarm (exit 4) warns and
  never fails (§31.8).

## Invariants

1. **The atlas is the allowlist.** A workspace crate without an atlas row is refused, whatever the count.
2. **Through M1, main = core + shell ≤ 12 and ingest ≤ 2** (spine §S8; ADJ R-07). Dev crates are not counted. An
   atlas row for a crate from M2 on is refused through M1.
3. **After M1, at most 8 main crates have commits in the 14 days up to HEAD.** The window is
   (HEAD − 14 days, HEAD], measured from HEAD's committer time, so the record depends on the repository, not on
   the wall clock. A breach warns with 533.
4. **Every normal and build edge is listed** in the atlas row of the crate that has it, open at the current
   milestone: workspace edges in `deps`, third-party edges in `external`. Dev-dependencies are exempt.
5. **No file that stays in a crate uses a module that will leave it** (ADR-ATLAS-02): no `crate::m`, no
   `crate::{…, m, …}`, no `self::m` or `super::m` from a top-level file, and no `m::` path in the crate root other
   than its `mod m;`. After the split the new crate depends on its host, so the host cannot depend back.
6. **Every crate has the five `##` headings:** Inputs, Outputs, Invariants, Refusals, What it does not claim
   (ADR-ATLAS-05; matched without regard to case).
7. **Every refusal has one originating owner; forwarding requires an explicit per-code declaration.** A source
   reference is allowed in the row's `crate` or a listed `forwarded_by` crate with a direct normal path
   dependency on that owner. Every declared forwarding edge must connect two workspace members, even when
   no source currently references the code. Build, dev, non-path and transitive dependencies grant no
   forwarding permission. This covers a literal `FCONC-REF-nnn` and a `RefusalCode::Name` path, whose name
   is looked up in the registry. The generated enum names every variant, so it is not scanned.
8. **The record is written whatever the verdict,** and each check is a pure function of what it read.
9. **GATE-REF-01, registry leg.** The leg fails unless all of the following hold.
   - Codes are unique, and each lies in exactly one owner block.
   - Every active code has:
     - an exit from the exit table, other than 0 and 1;
     - an effect state from the table;
     - a CamelCase name that no other code uses;
     - a `meaning`, which says when the code is refused and names no exit;
     - a `fix_cmd` (a `fconc` command) or a `fix_hint`.
   - Exit 9 occurs exactly for `EffectUnknown`.
   - A retired code carries no exit, effect state, owner or forwarding crates.
   - Forwarding declarations have an owner and contain no empty, duplicate or self-forwarding crate names.
   - The exit table has no exit 1.
   - The effect states are §11.3's three, with §11.4's wire names.
   - `refusal.rs` equals a fresh generation, byte for byte.
10. **GATE-LIFT-01.** The gate fails unless every row:
    - has a 40-digit commit and two 64-digit SHA-256s, all lower-case hex;
    - names guard tests, each a file that holds a `#[test]`;
    - has a lifted file whose first line is `//! Provenance: <source_repo> <path> @ <commit>; licence <licence>;`;
    - matches upstream: the SHA-256 of the file and of `LICENSE` at the commit equal the row's values.

    In proof mode, the commit, each tree on the path and the blob must hash, with git's SHA-1 object ids, to the
    id that reached them. A source file whose first line is a provenance header must have a row.
11. **GATE-UNIT-01.** The gate fails unless all of the following hold:
    - `registries/bridges.toml` and `fconc-core`'s `BRIDGES` hold the same rows, field for field;
    - each of the 59 planted basis errors is refused with its expected code;
    - each of the 12 positive controls (the same calls on agreeing bases) succeeds;
    - each of the four pairs of `Exact` bridges returns the starting value bit for bit on 10⁶ seeded random values.

    The record also carries KILL-UNIT-1's evaluation from its `kills.toml` row. Plain dimensional units catch the
    caught cases expecting 160, and the kill fires at 0 extra catches. When it fires, the record states its class
    and bound, quarantine, fallback, whether the fallback gate (this one) is green and so whether the default
    residual exit holds, and its reentry evidence. Firing the kill does not fail the gate. The row's `in_force` says
    that the kill is in force already: the basis was never made a type, so the corpus tries only the fallback. The
    record then gives that reason, whatever the corpus catches.

    The mass pairs go oven-dry, then wet or SSD, then oven-dry, at a 1 µg resolution. That direction is exact
    because the factor is at least 1, so the rounding error comes back smaller than half a µg. The reverse
    direction is not claimed.

12. **GATE-MAIN-STABLE-01.** The gate fails unless `rust-toolchain.toml` pins `channel = "1.95.0"`, `fconc-core`'s
    `ToolchainPin` records stable rustc 1.95.0, and no `fconc-*` source file has an inner attribute (a line starting
    `#!`) that names `feature(` once whitespace is removed. That covers `#![feature(…)]` and
    `#![cfg_attr(…, feature(…))]`; a doc comment or a string that mentions one is not an attribute.
13. **The acceptance gates** run `fconc_core::acceptance` in `CalculationMode::Sim` on fixtures transcribed from
    plan §20.7, §20.9 and §20.14, not from that module's tests.
    - **GATE-QUAL-FCR-01** fails unless all of the following hold:
      - 14 f′cr values and their branches are exact: E242/E243 at s 412, 512 and 700; the seven Snell rows (the
        plan's formula column); f′c 6,000 at s 512 and 700; and the crossover at s 505 and 506.
      - Each printed Snell row is within one 10-psi printed step of the formula. The record names any row outside
        half a step. Today that is s 650: 5014.5 against a printed 5020.
      - On 20 cells (five f′c × four s, n cycling 15/20/25/30), FOIL-ACC-MIN at f′cr − 0.01 psi is refused 131,
        and NC-GYM-1 at f′cr is accepted.
      - FX-QC-SDINT-01's seven derivations equal the plan's values at their stated places. These are the two 90%
        intervals at 0.01 psi, 2.3263/√3 at 7 places, and Φ(−1.34) and Φ(−692.96/512) in percent at 4 places.
        They come from `acceptance::stats`: an `f64` kernel whose results are converted exactly and quantized
        half-even under a `QuantizationEvent` (INV-UNIT-2).
    - **GATE-QUAL-CRIT-01** fails unless:
      - a 4×8 pair and a single 6×12 refuse 130, while a 4×8 trio and a 6×12 pair assemble;
      - each of eight series yields exactly its expected `(test, trigger)` list. The series cover the −500 psi and
        0.90f′c boundaries (inclusive; 1 psi and 0.5 psi below fail), an average exactly at f′c, and
        FX-QC-BRANCH-01 and -02.
      - Every trigger carries its obligations: a trend carries mandatory process correction only, and a single
        low test carries a mandatory validity review with cores never mandatory.
    - **GATE-QC-LB-01 (M0)** fails unless FX-QC-BRANCH-01…04 pass on the evaluator and the obligation algebra.
      FX-QC-BRANCH-02 also requires 116 on skipping the validity review and 871 on resolving it bare.
      FX-QC-BRANCH-03 closes on validity, calculation and closure determinations with no core taken.
      FX-QC-BRANCH-04 turns three failing windows over five tests into one episode.
14. **GATE-TZ-01** runs `fconc_core::time::SiteCivilTime` on FX-TZ-01. The tables are built in the gate from the
    US statutory rules and labelled as fixtures; every expected UTC instant comes from a year-and-month day walk
    in the gate, not from the module's day arithmetic. It fails unless all of the following hold:
    - At Chicago and Denver in 2026, the operating days of 8 March and 1 November and the HOS days that start at
      an authored 05:00 on 7 March and 31 October have 23 and 25 elapsed hours, with the UTC bounds the walk gives.
    - A 02:30 reading in the spring gap refuses 238, unless the table registers the source-offset gap rule and the
      source states an offset. A 01:30 reading in the fall fold takes the earlier instant, or the stated offset,
      and refuses 238 under the rule that requires an offset. Each transition applies its new offset inclusively.
    - Every quarter hour across both transitions at both sites (1,152 instants) projects to the offset the
      statutory rule gives, and resolves back to the same instant.
    - One zone label over 2006, and over 2007 before and after the Energy Policy Act edit, gives different
      projections, day lengths and gap refusals with distinct pins, and a rebuilt table reproduces its pin.
    - A −2.5 t adjustment at 23:30 local on 31 October (1 November in UTC) falls in the October MIS month.
    - An empty or padded pin refuses 237. Disordered transitions and projections outside the table's support
      refuse 171.
15. **GATE-QTY-EXACT-01** runs `fconc_core::units::exact`. It fails unless all of the following hold:
    - The plan's known answers are exact. FX-QTY-ALLOC-01 gives parts (1, 0, 0) with residuals (2/3, −1/3, −1/3).
      FX-QTY-MOIST-01 gives 943,396,226,415 µg dry with a 5/53 µg residual, and 10¹² µg back. FX-QTY-PRICE-01 gives
      20,435,185,183,680,000 money quanta through the widened path; the plain i128 product overflows. FX-QTY-NEG-01
      gives ±2 for ±2.5. FX-WIRE-INT-01's extremes round-trip as strings, and a JSON number, `-0` and `007` refuse
      175.
    - 10⁶ seeded chains of allocation (2 to 4 weights), moisture and price steps conserve. Parts sum to the
      whole, residuals sum to zero, every receipt's output minus its residual is its input, and nothing wraps.
    - No fconc-* non-test source calls an `f64` rounding method (`.round()`, `.round_ties_even()`, `.floor()`,
      `.ceil()`, `.trunc()`): that would be a rounding without a `QuantizationEvent` (173). No source outside a
      registered kernel (`acceptance/stats.rs`) uses `f64` or `f32` (INV-UNIT-2). Comment lines, and lines after a
      file's first `#[cfg(test)]`, are not scanned.
16. **GATE-OT-01 (M0 leg)** has two commands.
    - `check-ot-verbs` runs parts (a) and (c) over `registries/verbs.toml`, `registries/action_classes.toml` and
      the compiled route table `fconc_wire::verbs::ALL`:
      - A verb whose reach is at or below L2, or unknown, uses conduit `None` or `Human` (INV-OT-1). The
        registry's `"None"` reach is read as unknown, so it fails closed; a row escapes the rule only by naming
        `NoReach`, `L3Operations` or `L4Business`.
      - Every reach is an `OtLevel`, every conduit a `Conduit` variant and every world a `WorldKind`. Each verb's
        conduit equals its action class's, and its worlds are among the class's.
      - Every compiled route has a registry row, and no row or action class lists `Real`.
    - `check-ot-crates` runs part (b): no `Cargo.lock` package carries an OT protocol name (INV-OT-2). It also
      fails on a network API (`std::net`, `TcpStream`, `UdpSocket` and the like) in fconc-* production code.
    - `check-ot-egress` runs part (c)'s sandbox proof and needs Linux; elsewhere it records `NotRun`. Every example of
      the registry runs on the real `fconc` under `tools/no_network.py`, where the kernel ends a program that opens a
      socket other than a local one. None may be ended that way, and each must end as its registry row allows. Before
      that, programs that do open a socket are tried in the same sandbox and must be ended.
17. **GATE-CORE-01** (`check-core-closure`) reads `cargo metadata --locked --offline --filter-platform <triple>`
    for each target in `registries/closure.toml`. The atlas's core crates come from their `core` layer rows, and
    only those in the workspace are walked.
    - Each core crate has a production closure (normal and build edges) and a test closure (which adds the
      crate's own dev edges).
    - Every package outside the workspace must match a reviewed FMT-CLOSURE-1 row on all of: closure, package,
      version, source, `Cargo.lock` checksum, kind (`Normal`, `Build`, `HostProcMacro`), exact resolved
      features, target and reaching core crate.
    - The row's exception must not have expired.
    - A row that no closure reaches also refuses 525, because the closure must equal its rows.
    - A package refuses 514 whatever its row says if its name is on the never-admitted list (the runtime, SQL,
      MCP and TUI suites, rayon, nalgebra, and network or async-runtime crates), if it has a `links` key, or if
      it builds through `cc`, `cmake`, `pkg-config`, `bindgen` or `vcpkg`.
18. **GATE-TICKET-LIMIT-01** (`check-ticket-limit`) checks that no code path constructs a default
    `DischargeTerm`. C94-21 removed the 1½-hour default, so a limit is always stated by a source (ADR-RMX-03).
    - **Static:** in fconc-* production sources, none of these: `Default` derived or implemented for
      `DischargeTerm`; a call to `DischargeTerm::default`; a public field; a constant or static term; or a
      `DischargeTerm::new` call whose minute or revolution limit is an integer literal.
    - **Known answers over `fconc_core::conduct`:** a term stating no limit refuses 102. A missing term refuses
      102 at release and at discharge. A stated 90-minute term passes at 90 minutes and refuses one microsecond
      later.
19. **GATE-ATLAS-DAG-01** (`check-atlas-dag`) reads each atlas row's `maturity`, which is `"M<n>:<level>"` entries
    over DI, TF, IV and AP, `none` before the first entry.
    - Every row states maturity, and none states a level before its own milestone.
    - Every edge opens at the later of its row's milestone and its own. The target must have at least
      DeclaredInterface there, or the edge refuses 535.
    - FX-ATLAS-DAG-01 (the pre-revision atlas) refuses each old edge in the gate's test.
20. **GATE-FA-02** (`check-fa-link`) reads every `Cargo.lock` in the checkout (skipping `target` and dot
    directories). A package named `fa`, `fa-*` or `fa_*`, in any case, refuses 500: franken_accounting is reached
    only through the subprocess bridge (INV-FAB-1). A checkout with no lock fails `NoLockFound`.
21. **GATE-CAPSULE-01, reproduction half** (`check-capsule`) reads the recompute set from
    `planning/integrate/gpr/scripts/RUN_INDEX.md`. It re-runs each script under `python3 -I -S` from the checkout.
    The registered tolerance: every decimal float in stdout is rewritten at 12 significant digits (`{:.11e}`), and
    the first 16 hex digits of the sha256 of that text must equal the pinned digest. The reference host's exact
    digest is reported, not required, because glibc and Apple libm differ in the last bit of `erf` and `exp`. A
    listed script that is missing fails `ScriptMissing`, a non-zero exit fails `ScriptFailed`, and a different
    digest fails `OutputChanged`. The lint-tools table is not read.
22. **GATE-CLOSURE-01, all but the lab leg** (`check-closure`) reads `cargo metadata` for every target in
    `registries/closure.toml`. The production closure is rooted at `fconc-cli` (and `fconc-sealer`,
    `fconc-verify` once they exist) over normal and build edges. The test closure is every workspace member with its
    own dev edges. Any of these in either closure refuses 524:
    - a resolved feature listed in `registries/unstable_features.toml` (seeded with `nightly-outcome-try`);
    - frankenlab;
    - a `rust-version` past `rust-toolchain.toml`'s channel;
    - a line that starts a crate-level feature attribute in the package's `src/` or `build.rs`, or
      `RUSTC_BOOTSTRAP` in its `build.rs`.

    Two asupersync identities in a production closure fail `SecondAsupersyncIdentity`. The release leg reads
    `release/dsr/plan.json`: each of these targets once, `cargo build --locked --release`, only programs of the
    production roots, no other flag, and only three harmless environment names. Anything else could resolve what the
    production closure does not, and fails `ReleaseBuildsOtherClosure`.
23. **GATE-FCST-SIZE-01, M0 leg on simulated lanes** (`check-fcst-size`) re-runs `tools/week1/forecast_size.py`
    from seed 1 at alpha 1/120 and 1/40 under `python3 -I -S` (FX-INF-NULL-01: 10⁴ null replications in each of
    six regimes). It recomputes K_i, the smallest count whose exact Binomial(10⁴, alpha_i) CDF raised to the sixth
    power reaches 0.99, in f64, and the plan's derivation around it. A changed derivation fails
    `PlanDerivationChanged`, a regime whose fresh null rejections exceed K_i fails `OversizedUnderNull`, a run that
    does not finish with 0 or 4 or prints no JSON fails `ScriptFailed`, and a receipt that disagrees with the
    recomputation fails `ReceiptDisagrees`. That covers the script digest, band, calibration flag, power,
    shortfall label, exit code and FX-INF-SMALLT-01's 8 time units. Power below 0.80 is reported, not failed.
    The gate runs the script's defaults (24 months, 19 districts, lag 3). The lanes' sealed Day-1 receipts come
    from a frozen copy of the script (`archive/forecasts/inference-size/ff601859…py`), which
    `tools/week1/day1_testspec.py` re-runs itself; this gate does not.
24. **GATE-FLAGS-01** (`check-flags`) reads the eight claim-limit names from `NoClaimFlags::NAMES`, so no gate
    source holds them. Every file under `crates/`, `xtask/`, `tools/`, `registries/` and `.github/` that holds one
    fails `FlagLiteralOutsideNoclaim`, except `fconc-core/src/noclaim.rs`, which must hold each exactly once
    (`NoclaimSiteChanged`), and `fconc-core/tests/golden/noclaim.json`, whose bytes must equal the encoder's,
    followed by at most one newline (`GoldenDiffers`). In two real `fconc-wire` envelopes, encoded and parsed again,
    every one-flag-true and one-flag-missing variant must be refused by the product verifier with exit 8, or it fails
    `BadEnvelopeAccepted`. The verifier must admit the unmodified flags (`EncodedFlagsRefused`), so one that refuses
    everything fails, and an empty envelope list fails `EnvelopeUnreadable`. No envelope decoder exists yet, so
    whole-envelope refusal is not tested.
    `check-rel-dsr` (GATE-REL-DSR-01) looks only for workflow files and for the verifier's receipts. The rehearsal with
    `dsr` is `python3 -I tools/release.py plan`, because the workers have no `dsr`.
25. **GATE-LEDGER-01, certificates** (`check-certificates`, outside `check-all`) runs the real `fconc`. It stores the
    registered certificates, at least 100 different commands, in a ledger, has `fconc ledger backup` copy it, deletes it,
    and has `fconc ledger restore` make another from the copy (FX-RESTORE-01, on one machine). The new ledger must have
    the same checkpoint and the same bytes, and the certificates are replayed from it to the same answers. It certifies
    each example of the registry whose command can have a certificate, and a second process replays it. Seven planted
    breaks must be refused with their own codes, and only `twin bounds` may reach a kernel with floating point. It leaves
    the program's
    own certificates in `certificates.jsonl` beside the records: when an answer changes on purpose, its new line comes
    from there.
26. **GATE-ROBOT-01** (`check-robot-docs`, outside `check-all`) runs a client on the real `fconc` that reads
    `robot-docs` and `capabilities` and nothing else of the project
    (`crates/fconc-cli/tests/outside/docs_client.py`). It must do at least 20 tasks: at least 5 the usual way, 5 from a
    refusal to the answer, 3 about the version of an answer or a file. Then a word is hidden from the help for each
    task, and the client must stop and name that word; one that went on would have known it from somewhere else. The
    client was written by somebody who knows the program, so this says nothing about how often a language model gets
    there (GATE-AGENT-01).

## Refusals

- **FCONC-REF-530 CrateCapExceeded (exit 8):** a crate outside the atlas, a post-M1 crate through M1, more than
  12 main or 2 ingest crates.
- **FCONC-REF-531 ContractIncomplete (exit 8):** a crate with no `CONTRACT.md`, a missing heading, a refusal code
  with no row, or a row naming another crate.
- **FCONC-REF-532 LayerViolation (exit 8):** a dependency edge the atlas does not allow at the current milestone,
  or a use of a module that will leave its crate from code that stays.
- **FCONC-REF-533 WipAlarm (exit 4):** after M1, more than 8 main crates changed in the 14 days up to HEAD.
- **FCONC-REF-516 LiftDrift (exit 8):**
  - an upstream file or `LICENSE` whose SHA-256 differs from the row;
  - a lifted file that is missing or whose header does not match its row;
  - a provenance header with no row.
- **FCONC-REF-515 FeatureGateInFconc (exit 8):** an inner attribute that enables a feature in an `fconc-*` crate,
  named by file and line. `GATE-MAIN-STABLE-01 ToolchainNotPinned` and `BuiltOffPin` (exit 8) are the gate's
  other failures.
- **FCONC-REF-517 DependencyRowIncomplete (exit 8):** a lift row field of the wrong form, or a missing guard test.
- An upstream that cannot be read (a missing or corrupt proof object, or `git show` failing) is exit 5. No record
  is written then, because the comparison did not run.
- **GATE-REF-01 RegistryDisagreement (exit 8):** each failure of the registry leg. These are gate failures, not
  registered codes: the plan assigns no code to the registry leg.
- **GATE-UNIT-01 (exit 8):** `PlantedErrorMissed` (a planted error accepted, or refused with another code),
  `ControlRefused`, `BridgeRoundTripBroken`, `BridgeRegistryDisagreement` and `KillRowMissing`. These are gate failures, not
  registered codes. A `bridges.toml` or `kills.toml` that does not parse is exit 5.
- **The acceptance gates (exit 8)** fail with gate names, not registered codes. GATE-QUAL-FCR-01 uses
  `KnownAnswerMismatch`, `PrintedRowMismatch`, `FoilNotRefused`, `LegalPolicyRefused` and `DerivationMismatch`.
  GATE-QUAL-CRIT-01 uses `CriterionFixtureFailed`, and GATE-QC-LB-01 uses `BranchFixtureFailed`.
- **GATE-TZ-01 (exit 8)** fails with `CivilTimeFixtureFailed`, naming the site and the case.
- **GATE-QTY-EXACT-01 (exit 8)** fails with `KnownAnswerMismatch`, `ConservationBroken`, `UnreceiptedRounding`
  (naming the file and line, and 173) or `FloatOutsideKernel`.
- **GATE-CAPSULE-01 (exit 8)** fails with `ScriptMissing`, `ScriptFailed` or `OutputChanged`, naming the script.
- **GATE-TICKET-LIMIT-01 (exit 8)** fails with `DefaultDischargeTerm`, naming the file and line, or
  `KnownAnswerMismatch`.
- **FCONC-REF-524 UnstableFeatureInStableClosure (exit 8):** an unstable feature, frankenlab, a too-new
  `rust-version` or a nightly marker in a production or test closure (GATE-CLOSURE-01).
- **FCONC-REF-500 FaLinkRefused (exit 8):** a package named `fa`, `fa-*` or `fa_*` in an FC lock (GATE-FA-02).
- **FCONC-REF-535 MilestonePrerequisiteUnavailable (exit 8):** an atlas edge whose target has no contract where
  the edge opens, a row without maturity, or a row claiming a contract before its milestone (GATE-ATLAS-DAG-01).
- **FCONC-REF-514 CoreClosureViolation (exit 8):** a never-admitted, `links`-key or native-build package in a core
  crate's closure (GATE-CORE-01).
- **FCONC-REF-525 ClosureRowUnreviewed (exit 8):** a package in a core closure off its reviewed row or with an
  expired exception, or a reviewed row no closure reaches (GATE-CORE-01).
- **GATE-OT-01 (exit 8)** fails with `ReachConduitViolation` (INV-OT-1), `RealHandlerReachable`,
  `OtRegistryRowInvalid`, `OtCrateInClosure` (INV-OT-2) or `NetworkApiInSource`.

## What it does not claim

- **Other generated files.** `gen-refusals` generates `fconc-core::refusal` from the registry. Nothing yet
  generates the plan's prose tables (App. I.2) from it (§36.2 rule 10), and `gen-verbs`, `gen-flags` and
  `gen-closure-table` are not built. `registries/atlas.toml` and `gates.toml` are hand-written.
- **That a lift's commit is in upstream history.** In proof mode the bytes are bound to the commit id, but whether
  upstream contains that commit is checked only with `--upstream` against a real checkout. SHA-1 is used here to
  detect drift, not to resist a chosen-prefix collision.
- **That every main crate compiles on 1.95.0.** The plan's pass rule includes `cargo +1.95.0 check --workspace`.
  `check-stable` does not run cargo. The toolchain it reads is the one that built `fconc-core`, the only main crate
  today, and the workspace-wide build is the `cargo clippy` and `cargo test` run beside it, under the pinned
  toolchain.
- **That the acceptance fixtures are field truth.** They are the plan's known answers and toy cases.
  FACT[U] inputs (k(n), the no-record table) are refused outside Sim by the module itself. GATE-QC-LB-01's M1
  leg (20 planted cases over five trigger types) is not built. The plan's rendering line ("the code requires
  steps; the building official judges significance") stands in `quality evaluate`'s answer, where a test of
  `fconc-cli` holds it; this gate does not check it.
- **That "to their printed rounding" holds strictly for Snell.** At s 650 the formula gives 5014.5 and Snell
  prints 5020, which is more than half a 10-psi step. The gate's printed-row rule is one step.
- **That civil projections match on both ISAs.** FX-TZ-01 asks for identical projections on two ISAs. The
  record carries a BLAKE3 digest of the round-trip projections; a second ISA's run is not made here.
- **That every FX-WIRE-INT-01 and §8.11 leg is built.** A duplicate key is rejected by the strict JSON parser,
  but no wire input surface exists to refuse it with 175. 227 (a quantization residual opening a
  physical-residual case) is not checked, because no physical-residual case exists in code yet.
- **That the rounding scan understands Rust.** It matches text. A float-to-integer `as` cast without a rounding
  call, or a test module before production code in a file, would escape it.
- **That egress is unreachable.** Part (c) asks a sandbox to prove it, and none is run. The network-API scan is
  a static stand-in: it matches text in fconc-* production code and would miss a dependency that opens a
  socket.
- **That the OT name list detects OT protocols.** It is 15 protocol names matched against package names. A
  crate that speaks Modbus under another name escapes it. Today the lock file holds only the five workspace
  crates.
- **That the ticket-limit scan understands Rust.** It matches text. A default built through a helper function
  that returns a literal, or a literal limit inside a string or macro, would escape it. Fields are checked for
  `pub` only, and a `tests.rs` module file is treated as test code.
- **That every closure is qualified.** GATE-CLOSURE-01 checks the production and test closures, and that the release
  plan builds nothing else. It does not see what `dsr` really runs on a release day. The lab closure (frankenlab built
  at its tag, replaying a trace from `fconc-labtests`) is not built; it belongs to GATE-LAB-01. Shell rows are not compared; GATE-CORE-01
  compares core crates only. A feature attribute behind `cfg_attr` is not evaluated. A crate whose library lives
  outside `src/` is not scanned for markers.
- **That the review capsule is complete.** Only the reproduction half runs. The ledger listing each old
  conclusion as changed, survived or unsupported does not exist, so an unlisted conclusion is not caught, and
  `registries/capsule/` (FMT-CAPSULE-1) is not built. A change past the 12th significant digit of a float is not
  caught. The canonicaliser matches text, so a number glued to a letter, digit, `.` or `_` is compared exactly.
- **That the atlas maturity is the plan's table in full.** It is crate-level. Module-level entries (fconc-wire's
  `fa_intent` at DI, fconc-runtime's `fa_bridge` at DI) are not encoded, and the required level for every crate
  edge is DeclaredInterface. Gate, kill, and verb milestone availability and acyclicity are checked by
  `check-ms-dag` (GATE-MS-DAG-01).
- **That every closure is checked.** GATE-CORE-01 walks the core crates' production and test closures only.
  The release, lab, ingest, mcp and worker closures are not checked. `gen-closure-table`, which regenerates the
  plan's closure table from `registries/closure.toml`, is not built.
- **That the serde closure passes on the real tree.** No core crate depends on serde yet, so the registry has no
  rows and the admitted-serde pass is shown only on a metadata fixture. PX-SUB-01 is a metadata fixture in the
  gate's test, not a crate in the workspace.
- **GATE-OT-01's M1 legs.** The honeypot writes refused with 330, the 12 legitimate flows and `doctor`'s
  `ot: read-only-exports` line are BD-031's, and are not built.
- **That the fixture tables are a tzdb release.** They follow the US statutory rule dates, which Python's
  `zoneinfo` confirms for both zones in 2006, 2007 and 2026. Their pin labels name fixtures, not tzdb editions.
- **That a fired kill's quarantine is enforced at runtime everywhere.** `check-kill-coherence` (GATE-KILL-COHERENCE-01)
  simulates firing every kill, every `ie_only` record, and every `ie_allowed` gate against `registries/gates.toml`,
  while runtime claim-store enforcement remains M1+ work.
- **That the planted errors are a sample of real ones.** The 59 cases were written for this gate over the plan's
  families (ton, price, capacity, moisture, material, specimen, CO₂, population, water, support, volume). They
  were not drawn from field errors. A checker that catches these 59 can still miss an error of a kind not
  planted. The corpus checks the code by number, so `units_gate.rs` names codes without emitting them.
- **That guard tests pass.** `check-lifts` checks that they exist; `cargo test --workspace` runs them.
- **That a lifted file is the upstream file plus its declared `changes`.** Only the header and the upstream hashes
  are compared.
- **That the authored entries are right.** The 40 authored names, 39 authored meanings and 76 authored fix hints
  are drafts written from the rule that each code enforces. No domain reviewer has read them, and the check only tests
  that they exist.
- **GATE-REF-01's M1 live effect-timeout leg.** The M0 envelope leg (`check-ref-envelope`) covers robot-docs
  parity, the never-exit-1 invariant, exit-9/EffectUnknown bijection, `FX-ENV-EPI-01`, and single-location refusal
  decoding; live effect-timeout `FX-REF-EFFECT-01` waits on M1 effect-bearing verbs.
- **The module scan is textual.** It reads paths, not resolved names: a `use` through a re-export or a macro is
  not seen, and a comment naming `crate::m` counts. Modules under `src/` only; `super::super::m` is not followed.
- **The WIP leg has not run on this repository's history.** It is not in force until M2; its tests use synthetic
  commits and a git repository built with fixed commit times.
- **Closure review.** `external` says which third-party crates may be named. Whether their transitive closure is
  admitted is ADR-SUB-12's `registries/closure.toml`.
- **Refusal semantics.** The refusal check finds code strings in source; it does not prove a code is emitted
  where its row says. GATE-REF-01's registry leg checks that the registry and the enum agree. Agreement with the
  docs and with the exits commands actually return is its envelope leg.
