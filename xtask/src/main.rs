//! `cargo run -p xtask -- <check> [--records DIR]`
//!
//! Checks: `check-scope` (GATE-SCOPE-01), `check-contracts`, `check-layers` and `check-modules` (GATE-CONTRACT-01),
//! `check-refusals` (GATE-REF-01), `check-lifts` (GATE-LIFT-01), `check-units` (GATE-UNIT-01), `check-stable`
//! (GATE-MAIN-STABLE-01), `check-fcr` (GATE-QUAL-FCR-01), `check-criterion` (GATE-QUAL-CRIT-01), `check-obligations`
//! (GATE-QC-LB-01, M0 toy), `check-tz` (GATE-TZ-01), `check-qty` (GATE-QTY-EXACT-01), `check-ot-verbs` and
//! `check-ot-crates` (GATE-OT-01), `check-core-closure` (GATE-CORE-01), `check-ticket-limit` (GATE-TICKET-LIMIT-01), `check-atlas-dag`
//! (GATE-ATLAS-DAG-01), `check-fa-link` (GATE-FA-02), `check-capsule`
//! (GATE-CAPSULE-01: reproduction + FMT-CAPSULE-1 ledger), `check-closure` (GATE-CLOSURE-01's production and test legs), `check-fcst-size`
//! (GATE-FCST-SIZE-01's M0 leg on simulated lanes), `check-flags` (GATE-FLAGS-01), `check-anchor` (GATE-ANCHOR-01),
//! `check-fcst` (GATE-FCST-01), `check-reg-notice` (GATE-REG-06), `check-cons` (GATE-CONS-01's M0 leg), `check-post`
//! (GATE-POST-01's M0 toy leg), `check-kiln` (GATE-KILN-SPECIES-01's M0 leg),
//! `check-score` (GATE-SCORE-01's M0 leg, Brier and quantile scores), `check-claim` (GATE-CLAIM-01's M0 leg,
//! the no-laundering rules on generated provenance DAGs), `check-ledger` (GATE-LEDGER-01's M0 leg, the journal
//! rebuilt by `fconc-verify`), `check-crash` (GATE-CRASH-01's M0 journal-and-CAS leg, a writer process killed
//! mid-publish and after each of its steps, and the states a power failure may leave; it runs this binary's hidden
//! `crash-writer DIR SEED`, `crash-stop DIR SEED BODY` and `crash-recover DIR`), `check-conf`
//! (GATE-CONF-LATTICE-01, the product confidentiality label), `check-reg-tri` (GATE-REG-05's M0 toy, three-valued
//! regulatory applicability), `check-uu` (GATE-UU-01's M0 toy, the UnmodeledRisk wrapper and Good–Turing admission),
//! `check-determ` (GATE-DETERM-01's M0 toy, recorded external determinations), `check-id-conf` (GATE-ID-CONF-01,
//! the identity evidence score), `check-twin-ident` (GATE-TWIN-IDENT-01's M0 toy, identifiability is not
//! contraction), `check-qc-prot` (GATE-QC-PROT-01's M0 toy algebra, the protocol run-out), `check-post-03`
//! (GATE-POST-03's M0 toy, exposure identity and the consequence-cache key), `check-stack` (GATE-STACK-01's M0
//! scan leg, no verdict types in `fconc-wire`), `check-econ` (GATE-ECON-01's M0 toy, the economic boundary),
//! `check-runtime-ids` (INT-AS-001, single crates.io `asupersync =0.7.0` + `Cx` confinement + doctor call site),
//! `check-env` (GATE-ENV-01, strict `FMT-ENV-1` envelope/epistemic verification), `check-wire-lossless`
//! (GATE-WIRE-LOSSLESS-01 leg a), `check-fq-mass` (GATE-FQ-MASS-01 FC side), `check-suite-conf`
//! (GATE-SUITE-CONF-01 FC side), `check-rel-dsr` (GATE-REL-DSR-01 M0 repo hygiene),
//! `check-data-avail` (GATE-DATA-AVAIL-01), `check-data-rights` (GATE-DATA-01), `check-mirror` (GATE-DATA-02), `check-rights-ev` (GATE-RIGHTS-EV-01),
//! `check-ref-envelope` (GATE-REF-01 envelope leg), `check-prov` (GATE-PROV-01), `check-twin-capm`
//! (GATE-TWIN-CAPM-01, the capacity measure on the twin's paths), `check-qc-recomp` (GATE-QC-RECOMP-01's M0
//! toy, the review capsule of the old-chain optima), `check-spec-exec` (GATE-SPEC-EXEC-01),
//! `check-ms-dag` (GATE-MS-DAG-01), `check-kill-coherence` (GATE-KILL-COHERENCE-01), `check-numprof`
//! (GATE-NUMPROF-01 M0 toy), `check-fq-schema` (GATE-FQ-IFACE-00 M0), `check-sealer-isolation`
//! (GATE-SEAL-01 M0 isolation/custody leg), `check-data-rho`
//! (GATE-DATA-RHO-01's M0 lane planning record, in part), `check-twin-close` (GATE-TWIN-CLOSE-01's M1 leg),
//! `check-twin-table` (GATE-TWIN-TABLE-01), `check-twin-term`
//! (GATE-TWIN-TERM-01), `check-snap` (GATE-SNAP-01, in part: ash, cement, trends, bids, air), `check-twin-wx`
//! (GATE-TWIN-WX-01), `check-twin-haul` (GATE-TWIN-HAUL-01), `check-twin-heat` (GATE-TWIN-HEAT-01), `check-twin-kiln`
//! (GATE-TWIN-KILN-01), `check-twin-rmx` (GATE-TWIN-RMX-01), `check-tape-settle`
//! (GATE-TAPE-SETTLE-01), `check-solve` (GATE-SOLVE-01, the exact solver against HiGHS and against fractions),
//! `check-think-time` (GATE-TIME-01, a kept transcript played again), `check-price-replay` (GATE-MKT-02, what the plan's three loads leave over),
//! `check-process-co2` (GATE-CO2-01, the CO2 of clinker's stone, worked out three ways),
//! `check-jurisdiction` (GATE-REG-03, MSHA or OSHA by their agreement of 1979),
//! `check-instruments` (GATE-REG-01, twelve rules, laws and standards on three days, by what was known on two),
//! `check-pending` (GATE-REG-02, nothing pending binds),
//! `check-rec-keep` (GATE-REC-KEEP-01, the records kept from whole runs) and `check-all`.
//! Nine checks are not part of `check-all`:
//! `check-head-green --run FILE --commit SHA` (GATE-HEAD-GREEN-01) judges a whole run that `tools/head_green.py`
//! made, `check-all` included;
//! `check-tape-ops [--now UTC]` (GATE-TAPE-OPS-01) checks what the forecast tapes owe, which changes with the clock;
//! `check-gym-loop` (GATE-LOOP-01) plays the 200 reported days of the first closed loop; `check-day-rules`
//! (GATE-DSP-INVAR-01) runs the day engine's property tests, which take minutes; `check-twin-load`
//! (GATE-TWIN-LOAD-01) runs the tests of each load's concrete, which compare it with the Python reference;
//! `check-day-ceiling` (GATE-DSP-CEIL-01) checks the ceiling on what a dispatcher can earn; `check-ot-egress`
//! (GATE-OT-01) runs every example of the registry without a network; `check-certificates` (GATE-LEDGER-01) replays
//! the registered certificates, and one for each example, on the real `fconc`; `check-robot-docs` (GATE-ROBOT-01) has
//! a client that knows only the program's own help do 20 tasks with it; and
//! `check-seal-live` (GATE-SEAL-LIVE-01) attacks the sealer that another user runs, or records that nobody runs one.
//! `--commit SHA` writes the commit id into each record as an input, which a kept record needs.
//! `registries/gates.toml` says
//! which leg of each gate is in force at the atlas's milestone. Each
//! check writes its gate record into DIR (default `target/gate-records`), prints one line per violation with its
//! `FCONC-REF` code, and exits with the largest exit class found: 0 clean, 4 warning, 8 failure; 2 bad usage, 5 when
//! a check cannot read what it needs (plan App. H.7; never 1).

use fconc_core::det::ToolchainPin;
use fconc_core::gaterec::harness::GateSpec;
use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use xtask::{
    Atlas, CheckRun, check_contracts, check_layers, check_modules, check_scope, check_wip, leg_in_force, lifts,
    acceptance_gate, head_gate, kills, load_commits, load_members, parse_gates, parse_refusals, refusals, source_files, stable, units_gate, write_record,
};

/// GATE-UNIT-01's round-trip seed and count per `Exact` bridge pair (plan §8.11: 10⁶ random quantities).
const UNIT_SEED: u64 = 0x00C0_FFEE_F0C0_0001;
const UNIT_TRIPS: u32 = 1_000_000;

/// Named file contents, each recorded as a gate-record input.
type Inputs = Vec<(String, Vec<u8>)>;

const USAGE: &str = "usage: cargo run -p xtask -- \
    <check-scope|check-contracts|check-layers|check-modules|check-refusals|check-ref-envelope|check-lifts|check-units|check-stable|check-fcr|check-criterion|check-obligations|check-tz|check-qty|check-ot-verbs|check-ot-crates|check-core-closure|check-ticket-limit|check-atlas-dag|check-fa-link|check-capsule|check-closure|check-fcst-size|check-flags|check-anchor|check-fcst|check-reg-notice|check-cons|check-post|check-kiln|check-score|check-claim|check-ledger|check-crash|check-conf|check-reg-tri|check-uu|check-determ|check-id-conf|check-twin-ident|check-qc-prot|check-post-03|check-stack|check-econ|check-runtime-ids|check-env|check-wire-lossless|check-fq-mass|check-fq-schema|check-suite-conf|check-rel-dsr|check-data-avail|check-data-rights|check-mirror|check-rights-ev|check-prov|check-twin-capm|check-qc-recomp|check-spec-exec|check-ms-dag|check-kill-coherence|check-numprof|check-sealer-isolation|check-data-rho|check-head-green|check-rec-keep|check-tape-ops|check-twin-table|check-twin-close|check-twin-term|check-snap|check-twin-wx|check-twin-haul|check-twin-heat|check-twin-kiln|check-twin-rmx|check-tape-settle|check-solve|check-think-time|check-price-replay|check-process-co2|check-jurisdiction|check-instruments|check-pending|check-gym-loop|check-day-rules|check-twin-load|check-day-ceiling|check-ot-egress|check-certificates|check-robot-docs|check-seal-live|check-all|gen-refusals|gen-closure-table> \
    [--records DIR] [--commit SHA] [--run FILE] [--now UTC] [--upstream DIR]";

fn read_bytes(p: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).display().to_string()
}

/// Builds `fconc` beside this program, for a check that runs it.
fn built_fconc(root: &Path) -> Result<PathBuf, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let build = ["build", "--locked", "-j", "1", "-p", "fconc-cli"];
    let built = std::process::Command::new(cargo).args(build).current_dir(root).status();
    if !built.map_err(|e| format!("cargo could not start: {e}"))?.success() {
        return Err("fconc did not build".to_owned());
    }
    let here = std::env::current_exe().map_err(|e| format!("this binary's path: {e}"))?;
    Ok(here.with_file_name("fconc"))
}

fn input(root: &Path, p: &Path) -> Result<(String, Vec<u8>), String> {
    Ok((format!("repo:{}", rel(root, p)), read_bytes(p)?))
}

/// Everything directly inside `dir`, sorted; empty when `dir` is absent.
fn files_in(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    out.sort();
    out
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn run() -> Result<i32, String> {
    let args: Vec<String> = std::env::args().collect();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().ok_or("no workspace root")?.to_path_buf();
    let records = match args.iter().position(|a| a == "--records") {
        Some(i) => PathBuf::from(args.get(i + 1).ok_or("--records needs a directory")?),
        None => root.join("target/gate-records"),
    };
    let commit = match args.iter().position(|a| a == "--commit") {
        Some(i) => Some(args.get(i + 1).filter(|c| head_gate::is_commit(c)).ok_or("--commit needs a full commit id")?),
        None => None,
    };
    // GATE-CRASH-01's child processes, which check-crash starts and kills.
    match (args.get(1).map(String::as_str), args.get(2)) {
        (Some("crash-writer"), Some(dir)) => {
            let seed = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
            return Ok(xtask::crash_gate::writer_child(Path::new(dir), seed));
        }
        (Some("crash-stop"), Some(dir)) => {
            let seed = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
            let body = args.get(4).map_or("", String::as_str);
            return Ok(xtask::crash_gate::points::stop_child(Path::new(dir), seed, body));
        }
        (Some("crash-recover"), Some(dir)) => return Ok(xtask::crash_gate::recover_child(Path::new(dir))),
        _ => {}
    }
    let wanted: &[&str] = match args.get(1).map(String::as_str).unwrap_or("") {
        "check-scope" => &["check-scope"],
        "check-contracts" => &["check-contracts"],
        "check-layers" => &["check-layers"],
        "check-modules" => &["check-modules"],
        "check-refusals" => &["check-refusals"],
        "check-ref-envelope" => &["check-ref-envelope"],
        "check-lifts" => &["check-lifts"],
        "check-units" => &["check-units"],
        "check-stable" => &["check-stable"],
        "check-fcr" => &["check-fcr"],
        "check-criterion" => &["check-criterion"],
        "check-obligations" => &["check-obligations"],
        "check-tz" => &["check-tz"],
        "check-qty" => &["check-qty"],
        "check-ot-verbs" => &["check-ot-verbs"],
        "check-ot-crates" => &["check-ot-crates"],
        "check-core-closure" => &["check-core-closure"],
        "check-ticket-limit" => &["check-ticket-limit"],
        "check-atlas-dag" => &["check-atlas-dag"],
        "check-fa-link" => &["check-fa-link"],
        "check-capsule" => &["check-capsule"],
        "check-closure" => &["check-closure"],
        "check-fcst-size" => &["check-fcst-size"],
        "check-flags" => &["check-flags"],
        "check-anchor" => &["check-anchor"],
        "check-fcst" => &["check-fcst"],
        "check-reg-notice" => &["check-reg-notice"],
        "check-cons" => &["check-cons"],
        "check-post" => &["check-post"],
        "check-kiln" => &["check-kiln"],
        "check-score" => &["check-score"],
        "check-claim" => &["check-claim"],
        "check-ledger" => &["check-ledger"],
        "check-crash" => &["check-crash"],
        "check-conf" => &["check-conf"],
        "check-reg-tri" => &["check-reg-tri"],
        "check-uu" => &["check-uu"],
        "check-determ" => &["check-determ"],
        "check-id-conf" => &["check-id-conf"],
        "check-twin-ident" => &["check-twin-ident"],
        "check-qc-prot" => &["check-qc-prot"],
        "check-post-03" => &["check-post-03"],
        "check-stack" => &["check-stack"],
        "check-econ" => &["check-econ"],
        "check-runtime-ids" => &["check-runtime-ids"],
        "check-env" => &["check-env"],
        "check-wire-lossless" => &["check-wire-lossless"],
        "check-fq-mass" => &["check-fq-mass"],
        "check-suite-conf" => &["check-suite-conf"],
        "check-rel-dsr" => &["check-rel-dsr"],
        "check-data-avail" => &["check-data-avail"],
        "check-data-rights" => &["check-data-rights"],
        "check-mirror" => &["check-mirror"],
        "check-prov" => &["check-prov"],
        "check-twin-capm" => &["check-twin-capm"],
        "check-qc-recomp" => &["check-qc-recomp"],
        "check-spec-exec" => &["check-spec-exec"],
        "check-ms-dag" => &["check-ms-dag"],
        "check-kill-coherence" => &["check-kill-coherence"],
        "check-numprof" => &["check-numprof"],
        "check-fq-schema" => &["check-fq-schema"],
        "check-sealer-isolation" => &["check-sealer-isolation"],
        "check-data-rho" => &["check-data-rho"],
        "check-head-green" => &["check-head-green"],
        "check-rec-keep" => &["check-rec-keep"],
        "check-tape-ops" => &["check-tape-ops"],
        "check-twin-table" => &["check-twin-table"],
        "check-twin-close" => &["check-twin-close"],
        "check-twin-term" => &["check-twin-term"],
        "check-snap" => &["check-snap"],
        "check-twin-wx" => &["check-twin-wx"],
        "check-twin-haul" => &["check-twin-haul"],
        "check-twin-heat" => &["check-twin-heat"],
        "check-twin-kiln" => &["check-twin-kiln"],
        "check-think-time" => &["check-think-time"],
        "check-price-replay" => &["check-price-replay"],
        "check-process-co2" => &["check-process-co2"],
        "check-jurisdiction" => &["check-jurisdiction"],
        "check-instruments" => &["check-instruments"],
        "check-pending" => &["check-pending"],
        "check-twin-rmx" => &["check-twin-rmx"],
        "check-tape-settle" => &["check-tape-settle"],
        "check-solve" => &["check-solve"],
        "check-rights-ev" => &["check-rights-ev"],
        "check-gym-loop" => &["check-gym-loop"],
        "check-day-rules" => &["check-day-rules"],
        "check-twin-load" => &["check-twin-load"],
        "check-day-ceiling" => &["check-day-ceiling"],
        "check-ot-egress" => &["check-ot-egress"],
        "check-certificates" => &["check-certificates"],
        "check-robot-docs" => &["check-robot-docs"],
        "check-seal-live" => &["check-seal-live"],
        "check-all" => &[
            "check-scope",
            "check-contracts",
            "check-layers",
            "check-modules",
            "check-refusals",
            "check-ref-envelope",
            "check-lifts",
            "check-units",
            "check-stable",
            "check-fcr",
            "check-criterion",
            "check-obligations",
            "check-tz",
            "check-qty",
            "check-ot-verbs",
            "check-ot-crates",
            "check-core-closure",
            "check-ticket-limit",
            "check-atlas-dag",
            "check-fa-link",
            "check-capsule",
            "check-closure",
            "check-fcst-size",
            "check-flags",
            "check-anchor",
            "check-fcst",
            "check-reg-notice",
            "check-cons",
            "check-post",
            "check-kiln",
            "check-score",
            "check-claim",
            "check-ledger",
            "check-crash",
            "check-conf",
            "check-reg-tri",
            "check-uu",
            "check-determ",
            "check-id-conf",
            "check-twin-ident",
            "check-qc-prot",
            "check-post-03",
            "check-stack",
            "check-econ",
            "check-runtime-ids",
            "check-env",
            "check-wire-lossless",
            "check-fq-mass",
            "check-suite-conf",
            "check-rel-dsr",
            "check-data-avail",
            "check-data-rights",
            "check-mirror",
            "check-prov",
            "check-twin-capm",
            "check-qc-recomp",
            "check-spec-exec",
            "check-ms-dag",
            "check-kill-coherence",
            "check-numprof",
            "check-fq-schema",
            "check-sealer-isolation",
            "check-data-rho",
            "check-twin-table",
            "check-twin-close",
            "check-twin-term",
            "check-snap",
            "check-twin-wx",
            "check-twin-haul",
            "check-twin-heat",
            "check-twin-kiln",
            "check-think-time",
            "check-price-replay",
            "check-process-co2",
            "check-jurisdiction",
            "check-instruments",
            "check-pending",
            "check-twin-rmx",
            "check-tape-settle",
            "check-solve",
            "check-rights-ev",
            "check-rec-keep",
        ],
        "gen-refusals" => {
            let reg = refusals::Registry::parse(&String::from_utf8_lossy(&read_bytes(
                &root.join("registries/refusals.toml"),
            )?))
            .map_err(|e| format!("registries/refusals.toml: {e}"))?;
            if args.iter().any(|a| a == "--stdout") {
                print!("{}", refusals::generate(&reg));
                return Ok(0);
            }
            let out = root.join(refusals::GENERATED);
            std::fs::write(&out, refusals::generate(&reg)).map_err(|e| format!("{}: {e}", out.display()))?;
            println!(
                "gen-refusals: wrote {} ({} codes)",
                refusals::GENERATED,
                reg.entries.iter().filter(|e| e.active).count()
            );
            return Ok(0);
        }
        "gen-closure-table" => {
            let reg_text = String::from_utf8_lossy(&read_bytes(&root.join("registries/closure.toml"))?).into_owned();
            let rendered = xtask::closure_gate::render_closure_table(&reg_text)
                .map_err(|e| format!("registries/closure.toml: {e}"))?;
            if args.iter().any(|a| a == "--stdout") {
                print!("{rendered}");
                return Ok(0);
            }
            let out = root.join(xtask::closure_gate::CLOSURE_TABLE_PATH);
            if args.iter().any(|a| a == "--check") {
                let on_disk = std::fs::read_to_string(&out).ok();
                if on_disk.as_deref() == Some(rendered.as_str()) {
                    println!("gen-closure-table: {} matches registries/closure.toml", xtask::closure_gate::CLOSURE_TABLE_PATH);
                    return Ok(0);
                }
                eprintln!("gen-closure-table: {} drifted from registries/closure.toml", xtask::closure_gate::CLOSURE_TABLE_PATH);
                return Ok(8);
            }
            std::fs::write(&out, rendered).map_err(|e| format!("{}: {e}", out.display()))?;
            println!("gen-closure-table: wrote {}", xtask::closure_gate::CLOSURE_TABLE_PATH);
            return Ok(0);
        }
        _ => {
            eprintln!("{USAGE}");
            return Ok(2);
        }
    };
    let atlas_path = root.join("registries/atlas.toml");
    let gates_path = root.join("registries/gates.toml");
    let atlas_in = input(&root, &atlas_path)?;
    let gates_in = input(&root, &gates_path)?;
    let atlas =
        Atlas::parse(&String::from_utf8_lossy(&atlas_in.1)).map_err(|e| format!("registries/atlas.toml: {e}"))?;
    let gates =
        parse_gates(&String::from_utf8_lossy(&gates_in.1)).map_err(|e| format!("registries/gates.toml: {e}"))?;
    let members = load_members(&root)?;
    let manifests: Inputs = std::iter::once(root.join("Cargo.toml"))
        .chain(members.iter().map(|m| m.dir.join("Cargo.toml")))
        .map(|p| input(&root, &p))
        .collect::<Result<_, String>>()?;
    let read = |p: &Path| std::fs::read_to_string(p).ok();
    let sources = || -> Inputs {
        let mut v = Vec::new();
        for m in &members {
            for p in std::iter::once(m.dir.join("CONTRACT.md")).chain(source_files(&m.dir)) {
                if let Ok(x) = input(&root, &p) {
                    v.push(x);
                }
            }
        }
        v
    };
    let mut worst = 0;
    for &cmd in wanted {
        let gate = match cmd {
            "check-scope" => "GATE-SCOPE-01",
            "check-refusals" | "check-ref-envelope" => "GATE-REF-01",
            "check-lifts" => "GATE-LIFT-01",
            "check-units" => "GATE-UNIT-01",
            "check-stable" => "GATE-MAIN-STABLE-01",
            "check-fcr" => "GATE-QUAL-FCR-01",
            "check-criterion" => "GATE-QUAL-CRIT-01",
            "check-obligations" => "GATE-QC-LB-01",
            "check-tz" => "GATE-TZ-01",
            "check-qty" => "GATE-QTY-EXACT-01",
            "check-ot-verbs" | "check-ot-crates" | "check-ot-egress" => "GATE-OT-01",
            "check-core-closure" => "GATE-CORE-01",
            "check-ticket-limit" => "GATE-TICKET-LIMIT-01",
            "check-atlas-dag" => "GATE-ATLAS-DAG-01",
            "check-fa-link" => "GATE-FA-02",
            "check-capsule" => "GATE-CAPSULE-01",
            "check-closure" => "GATE-CLOSURE-01",
            "check-fcst-size" => "GATE-FCST-SIZE-01",
            "check-flags" => "GATE-FLAGS-01",
            "check-anchor" => "GATE-ANCHOR-01",
            "check-fcst" => "GATE-FCST-01",
            "check-reg-notice" => "GATE-REG-06",
            "check-cons" => "GATE-CONS-01",
            "check-post" => "GATE-POST-01",
            "check-kiln" => "GATE-KILN-SPECIES-01",
            "check-score" => "GATE-SCORE-01",
            "check-claim" => "GATE-CLAIM-01",
            "check-ledger" | "check-certificates" => "GATE-LEDGER-01",
            "check-robot-docs" => "GATE-ROBOT-01",
            "check-crash" => "GATE-CRASH-01",
            "check-conf" => "GATE-CONF-LATTICE-01",
            "check-reg-tri" => "GATE-REG-05",
            "check-uu" => "GATE-UU-01",
            "check-determ" => "GATE-DETERM-01",
            "check-id-conf" => "GATE-ID-CONF-01",
            "check-twin-ident" => "GATE-TWIN-IDENT-01",
            "check-qc-prot" => "GATE-QC-PROT-01",
            "check-post-03" => "GATE-POST-03",
            "check-stack" => "GATE-STACK-01",
            "check-econ" => "GATE-ECON-01",
            "check-runtime-ids" => "INT-AS-001",
            "check-env" => "GATE-ENV-01",
            "check-wire-lossless" => "GATE-WIRE-LOSSLESS-01",
            "check-fq-mass" => "GATE-FQ-MASS-01",
            "check-suite-conf" => "GATE-SUITE-CONF-01",
            "check-rel-dsr" => "GATE-REL-DSR-01",
            "check-data-avail" => "GATE-DATA-AVAIL-01",
            "check-data-rights" => "GATE-DATA-01",
            "check-mirror" => "GATE-DATA-02",
            "check-prov" => "GATE-PROV-01",
            "check-twin-capm" => "GATE-TWIN-CAPM-01",
            "check-qc-recomp" => "GATE-QC-RECOMP-01",
            "check-spec-exec" => "GATE-SPEC-EXEC-01",
            "check-ms-dag" => "GATE-MS-DAG-01",
            "check-kill-coherence" => "GATE-KILL-COHERENCE-01",
            "check-numprof" => "GATE-NUMPROF-01",
            "check-fq-schema" => "GATE-FQ-IFACE-00",
            "check-sealer-isolation" => "GATE-SEAL-01",
            "check-data-rho" => "GATE-DATA-RHO-01",
            "check-head-green" => "GATE-HEAD-GREEN-01",
            "check-rec-keep" => "GATE-REC-KEEP-01",
            "check-tape-ops" => "GATE-TAPE-OPS-01",
            "check-twin-table" => "GATE-TWIN-TABLE-01",
            "check-twin-close" => "GATE-TWIN-CLOSE-01",
            "check-twin-term" => "GATE-TWIN-TERM-01",
            "check-snap" => "GATE-SNAP-01",
            "check-twin-wx" => "GATE-TWIN-WX-01",
            "check-twin-haul" => "GATE-TWIN-HAUL-01",
            "check-twin-heat" => "GATE-TWIN-HEAT-01",
            "check-twin-kiln" => "GATE-TWIN-KILN-01",
            "check-twin-rmx" => "GATE-TWIN-RMX-01",
            "check-tape-settle" => "GATE-TAPE-SETTLE-01",
            "check-solve" => "GATE-SOLVE-01",
            "check-rights-ev" => "GATE-RIGHTS-EV-01",
            "check-think-time" => "GATE-TIME-01",
            "check-price-replay" => "GATE-MKT-02",
            "check-process-co2" => "GATE-CO2-01",
            "check-jurisdiction" => "GATE-REG-03",
            "check-instruments" => "GATE-REG-01",
            "check-pending" => "GATE-REG-02",
            "check-gym-loop" => "GATE-LOOP-01",
            "check-day-rules" => "GATE-DSP-INVAR-01",
            "check-twin-load" => "GATE-TWIN-LOAD-01",
            "check-day-ceiling" => "GATE-DSP-CEIL-01",
            "check-seal-live" => "GATE-SEAL-LIVE-01",
            _ => "GATE-CONTRACT-01",
        };
        let row = leg_in_force(&gates, gate, cmd, atlas.current)?;
        let mut inputs: Inputs = vec![atlas_in.clone(), gates_in.clone()];
        if let Some(c) = commit {
            inputs.push((head_gate::COMMIT_INPUT.to_owned(), c.as_bytes().to_vec()));
        }
        let run: CheckRun = match (cmd, row.leg.as_str()) {
            ("check-scope", "after-M1") => {
                let (commits, head) = load_commits(&root)?;
                let dirs: Vec<(String, String)> =
                    members.iter().map(|m| (m.name.clone(), rel(&root, &m.dir))).collect();
                check_wip(&atlas, &dirs, &commits, head)
            }
            ("check-scope", _) => check_scope(&atlas, &members),
            ("check-layers", _) => check_layers(&atlas, &members),
            ("check-refusals", _) => {
                let refusals_in = input(&root, &root.join("registries/refusals.toml"))?;
                let generated = root.join(refusals::GENERATED);
                let reg = refusals::Registry::parse(&String::from_utf8_lossy(&refusals_in.1))
                    .map_err(|e| format!("registries/refusals.toml: {e}"))?;
                inputs.push(refusals_in);
                let on_disk = std::fs::read_to_string(&generated).ok();
                if let Ok(x) = input(&root, &generated) {
                    inputs.push(x);
                }
                refusals::check_refusals(&reg, on_disk.as_deref())
            }
            ("check-lifts", _) => {
                let lifts_in = input(&root, &root.join("registries/lifts.toml"))?;
                let rows = lifts::parse_lifts(&String::from_utf8_lossy(&lifts_in.1))
                    .map_err(|e| format!("registries/lifts.toml: {e}"))?;
                inputs.push(lifts_in);
                let upstream_dir = match args.iter().position(|a| a == "--upstream") {
                    Some(i) => Some(PathBuf::from(args.get(i + 1).ok_or("--upstream needs a directory")?)),
                    None => None,
                };
                let blobs = std::cell::RefCell::new(Vec::new());
                let upstream = |repo: &str, commit: &str, path: &str| -> Result<Vec<u8>, String> {
                    let Some(upstream_dir) = &upstream_dir else {
                        let dir = root.join(lifts::PROOFS).join(repo);
                        let object = |id: &str| {
                            let p = dir.join(id);
                            let b = std::fs::read(&p).ok()?;
                            blobs.borrow_mut().push((format!("repo:{}", rel(&root, &p)), b.clone()));
                            Some(b)
                        };
                        return lifts::blob_from_proof(&object, commit, path).map_err(|e| {
                            format!(
                                "{}/{repo}: {e}; run planning/tools/registries/export_lift_proofs.py",
                                lifts::PROOFS
                            )
                        });
                    };
                    let dir = upstream_dir.join(repo);
                    let out = std::process::Command::new("git")
                        .arg("-C")
                        .arg(&dir)
                        .args(["show", &format!("{commit}:{path}")])
                        .output()
                        .map_err(|e| format!("git in {}: {e}", dir.display()))?;
                    if !out.status.success() {
                        return Err(format!(
                            "cannot read {repo} {path} @ {commit} from {}: {}; pass --upstream DIR",
                            dir.display(),
                            String::from_utf8_lossy(&out.stderr).trim()
                        ));
                    }
                    blobs.borrow_mut().push((format!("upstream:{repo}@{commit}:{path}"), out.stdout.clone()));
                    Ok(out.stdout)
                };
                let files: Vec<(String, String)> = members
                    .iter()
                    .flat_map(|m| source_files(&m.dir))
                    .filter_map(|p| Some((rel(&root, &p), std::fs::read_to_string(&p).ok()?)))
                    .collect();
                let read_rel = |p: &str| std::fs::read_to_string(root.join(p)).ok();
                let run = lifts::check_lifts(&rows, &files, &read_rel, &upstream)?;
                for l in &rows {
                    if let Ok(x) = input(&root, &root.join(&l.target)) {
                        inputs.push(x);
                    }
                }
                for (name, bytes) in blobs.into_inner() {
                    if !inputs.iter().any(|(n, _)| *n == name) {
                        inputs.push((name, bytes));
                    }
                }
                run
            }
            ("check-units", _) => {
                let bridges_in = input(&root, &root.join(units_gate::BRIDGES_TOML))?;
                let kills_in = input(&root, &root.join(kills::KILLS_TOML))?;
                let text = String::from_utf8_lossy(&bridges_in.1).into_owned();
                let kill_rows = kills::parse_kills(&String::from_utf8_lossy(&kills_in.1))
                    .map_err(|e| format!("{}: {e}", kills::KILLS_TOML))?;
                inputs.push(bridges_in);
                inputs.push(kills_in);
                inputs.extend(sources());
                units_gate::check_units(&text, &kill_rows, UNIT_SEED, UNIT_TRIPS)
                    .map_err(|e| format!("{}: {e}", units_gate::BRIDGES_TOML))?
            }
            ("check-stable", _) => {
                let tc_in = input(&root, &root.join("rust-toolchain.toml"))?;
                let text = String::from_utf8_lossy(&tc_in.1).into_owned();
                inputs.push(tc_in);
                let mut files: Vec<(String, String)> = Vec::new();
                for m in members.iter().filter(|m| m.name.starts_with("fconc-")) {
                    for p in source_files(&m.dir) {
                        let x = input(&root, &p)?;
                        files.push((rel(&root, &p), String::from_utf8_lossy(&x.1).into_owned()));
                        inputs.push(x);
                    }
                }
                stable::check_stable(&text, &fconc_core::det::ToolchainPin::current(), &files)
                    .map_err(|e| format!("rust-toolchain.toml: {e}"))?
            }
            ("check-fcr", _) => {
                inputs.extend(sources());
                acceptance_gate::check_fcr(&acceptance_gate::fcr_cases(), &acceptance_gate::SNELL_PRINTED)
            }
            ("check-criterion", _) => {
                inputs.extend(sources());
                acceptance_gate::check_criterion(&acceptance_gate::series_cases())
            }
            ("check-obligations", _) => {
                inputs.extend(sources());
                acceptance_gate::check_obligations(&acceptance_gate::LB_PLAN)
            }
            ("check-tz", _) => {
                inputs.extend(sources());
                xtask::tz_gate::check_tz(&xtask::tz_gate::day_cases())
            }
            ("check-qty", _) => {
                let mut files: Vec<(String, String)> = Vec::new();
                for m in members.iter().filter(|m| m.name.starts_with("fconc-")) {
                    for p in source_files(&m.dir) {
                        let x = input(&root, &p)?;
                        files.push((rel(&root, &p), String::from_utf8_lossy(&x.1).into_owned()));
                        inputs.push(x);
                    }
                }
                xtask::qty_gate::check_qty(xtask::qty_gate::CHAINS, &files)
            }
            ("check-ot-verbs", _) => {
                let verbs = input(&root, &root.join("registries/verbs.toml"))?;
                let classes = input(&root, &root.join("registries/action_classes.toml"))?;
                let compiled: Vec<&str> = fconc_wire::verbs::ALL.iter().map(|v| v.spec().name).collect();
                let run = xtask::ot_gate::check_ot_verbs(
                    &String::from_utf8_lossy(&verbs.1),
                    &String::from_utf8_lossy(&classes.1),
                    &compiled,
                )?;
                inputs.push(verbs);
                inputs.push(classes);
                run
            }
            ("check-ot-crates", _) => {
                let lock = input(&root, &root.join("Cargo.lock"))?;
                let mut files: Vec<(String, String)> = Vec::new();
                for m in members.iter().filter(|m| m.name.starts_with("fconc-")) {
                    for p in source_files(&m.dir) {
                        let x = input(&root, &p)?;
                        files.push((rel(&root, &p), String::from_utf8_lossy(&x.1).into_owned()));
                        inputs.push(x);
                    }
                }
                let run = xtask::ot_gate::check_ot_crates(&String::from_utf8_lossy(&lock.1), &files);
                inputs.push(lock);
                run
            }
            ("check-fcst-size", _) => {
                use xtask::fsize_gate::{ALPHAS, SCRIPT, check_fcst_size, run_script};
                let script = input(&root, &root.join(SCRIPT))?;
                let runs: Vec<_> = ALPHAS.iter().map(|&d| (d, run_script(&root, d))).collect();
                let run = check_fcst_size(&script.1, &xtask::capsule_gate::python_version(), &runs);
                inputs.push(script);
                run
            }
            ("check-anchor", _) => {
                use xtask::anchor_gate::{INVENTORY, SCRIPT, check_anchor, check_publication, check_recount, recount, run_script};
                let inventory = input(&root, &root.join(INVENTORY))?;
                let folder = root.join("archive/forecasts");
                let tapes = xtask::anchor_gate::registration_tapes(&folder)?;
                let python = xtask::capsule_gate::python_version();
                let mut run = check_anchor(&inventory.1, &tapes, &python, &run_script(&root));
                check_recount(&mut run, &inventory.1, &recount(&folder, &tapes));
                check_publication(&mut run, &inventory.1);
                // The verified bytes: the gate script and its verifier, then every tape and witness file.
                for p in [SCRIPT, "tools/week1/witness.py", "tools/week1/fixture_pki.py"] {
                    inputs.push(input(&root, &root.join(p))?);
                }
                inputs.push(inventory);
                let mut tapes: Vec<PathBuf> = std::fs::read_dir(root.join("archive/forecasts"))
                    .map_err(|e| format!("archive/forecasts: {e}"))?
                    .filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
                    .collect();
                tapes.sort();
                for p in tapes {
                    inputs.push(input(&root, &p)?);
                }
                run
            }
            ("check-fcst", _) => {
                use xtask::fcst_gate::{INVENTORY, check_fcst, run_script};
                let inventory = input(&root, &root.join(INVENTORY))?;
                let python = xtask::capsule_gate::python_version();
                let read = |p: &str| std::fs::read(root.join(p)).ok();
                let run = check_fcst(&inventory.1, &read, &python, &run_script(&root));
                // The verified bytes: every Week-1 tool the script can load, the inventory, every tape and witness
                // file, the Day-1 size receipts and the frozen harness that made them.
                let listing = |dir: &str, keep: &dyn Fn(&str) -> bool| -> Result<Vec<PathBuf>, String> {
                    let mut out: Vec<PathBuf> = std::fs::read_dir(root.join(dir))
                        .map_err(|e| format!("{dir}: {e}"))?
                        .filter_map(|e| e.ok().map(|e| e.path()))
                        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(keep))
                        .collect();
                    out.sort();
                    Ok(out)
                };
                let mut files = listing("tools/week1", &|n| n.ends_with(".py") && !n.starts_with("test_"))?;
                files.push(root.join(INVENTORY));
                files.extend(listing("archive/forecasts", &|n| n.ends_with(".jsonl"))?);
                files.extend(listing("archive/forecasts/day1", &|n| n.ends_with(".size.json"))?);
                files.extend(listing("archive/forecasts/inference-size", &|n| n.ends_with(".py"))?);
                for p in files {
                    inputs.push(input(&root, &p)?);
                }
                run
            }
            ("check-reg-notice", _) => {
                use xtask::reg_notice_gate::{FIXTURE, MANIFEST, SCRIPT, check_reg_notice, pinned_paths, run_script};
                let fixture = input(&root, &root.join(FIXTURE))?;
                let manifest = input(&root, &root.join(MANIFEST))?;
                let python = xtask::capsule_gate::python_version();
                let read = |p: &str| std::fs::read(root.join(p)).ok();
                let run = check_reg_notice(&fixture.1, &manifest.1, &read, &python, &run_script(&root));
                // The verified bytes: the script, the fixture, the manifest and each pinned file that exists (a
                // missing one is already a violation).
                inputs.push(input(&root, &root.join(SCRIPT))?);
                for p in pinned_paths(&fixture.1) {
                    if let Ok(x) = input(&root, &root.join(&p)) {
                        inputs.push(x);
                    }
                }
                inputs.push(fixture);
                inputs.push(manifest);
                run
            }
            ("check-cons", _) => {
                use xtask::cons_gate::{COMMITS, SEED, SOURCES, check_cons};
                // The verified bytes: the conservation ledger, kiln and water sources the gate exercises.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_cons(SEED, COMMITS)
            }
            ("check-post", _) => {
                use xtask::post_gate::{PATHS, SEED, SOURCES, check_post};
                // The verified bytes: the exposure book and the money, time and rational code it rests on.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_post(SEED, PATHS)
            }
            ("check-kiln", _) => {
                use xtask::kiln_gate::carbon::{RECORDS, check_carbon};
                use xtask::kiln_gate::{DRAWS, FORMULA_SOURCES, SEED, SOURCES, check_kiln};
                // The verified bytes: kiln.rs, the ledger its fixture halves use, and the plan parts stating Eq. H-3.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                let mut texts = Vec::new();
                for p in FORMULA_SOURCES {
                    texts.push((p, String::from_utf8_lossy(&read_bytes(&root.join(p))?).into_owned()));
                }
                let mut run = check_kiln(SEED, DRAWS, &texts);
                let plan = String::from_utf8_lossy(&read_bytes(&root.join(RECORDS))?).into_owned();
                check_carbon(&mut run, SEED, DRAWS / 10, &plan);
                run
            }
            ("check-score", _) => {
                use xtask::score_gate::{DRAWS, SEED, SOURCES, check_score};
                // The verified bytes: the proper-score arithmetic and the rationals it rests on.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_score(SEED, DRAWS)
            }
            ("check-claim", _) => {
                use xtask::claim_gate::records::{ANSWER, Acts, PLANTS, TABLE, check_graphs, check_kilns, check_names};
                use xtask::claim_gate::{DAGS, SEED, check_claim};
                // The verified bytes: every source file of the crates, where the scan for text looks and where the
                // class rules and the claim records are; EPA's answer; the plant table; and the reference's ids.
                let mut files = Vec::new();
                for member in files_in(&root.join("crates")) {
                    for path in source_files(&member) {
                        files.push(input(&root, &path)?);
                    }
                }
                let (table, answer) = (input(&root, &root.join(TABLE))?, input(&root, &root.join(ANSWER))?);
                let plants = input(&root, &root.join(PLANTS))?;
                let mut run = check_claim(SEED, DAGS);
                check_kilns(&mut run, &table.1, &answer.1, &plants.1, &Acts::REAL);
                check_graphs(&mut run, SEED, DAGS, &Acts::REAL);
                check_names(&mut run, &files);
                inputs.extend(files);
                inputs.extend([table, answer, plants]);
                run
            }
            ("check-ledger", _) => {
                use xtask::ledger_gate::{JOURNALS, SEED, SOURCES, check_ledger};
                // The verified bytes: the ledger's journal, CAS, MMR, durable, archive and conserved-record code, and
                // the verifier and the contract it is written from.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_ledger(SEED, JOURNALS)
            }
            ("check-crash", _) => {
                use xtask::crash_gate::points::{ROUNDS, check_points};
                use xtask::crash_gate::{KILLS, SEED, SOURCES, check_crash};
                // The verified bytes: the durable store and its recovery, and the contract they are read against.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                let exe = std::env::current_exe().map_err(|e| format!("this binary's path: {e}"))?;
                let (mut run, seen) = check_crash(SEED, KILLS, &exe);
                println!("GATE-CRASH-01 check-crash (timing-dependent, not recorded): {seen}");
                let stops = check_points(&mut run, SEED, ROUNDS, &exe);
                println!("GATE-CRASH-01 check-crash, writers killed after each step: {stops}");
                run
            }
            ("check-conf", _) => {
                use xtask::conf_gate::{PAIRS, SEED, SOURCES, check_conf};
                // The verified bytes: the confidentiality label module.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_conf(SEED, PAIRS)
            }
            ("check-reg-tri", _) => {
                use xtask::reg_gate::{SOURCES, check_reg_tri};
                // The verified bytes: the three-valued status module.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_reg_tri()
            }
            ("check-uu", _) => {
                use xtask::uu_gate::{SAMPLES, SEED, SOURCES, check_uu};
                // The verified bytes: the UnmodeledRisk module.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_uu(SEED, SAMPLES)
            }
            ("check-determ", _) => {
                use xtask::determ_gate::{SOURCES, check_determ};
                // The verified bytes: the determinations module and the claim limits it renders.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_determ()
            }
            ("check-id-conf", _) => {
                use xtask::id_gate::{SEED, SETS, SOURCES, check_id_conf};
                // The verified bytes: the identity evidence module.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_id_conf(SEED, SETS)
            }
            ("check-twin-ident", _) => {
                use xtask::twin_gate::{SOURCES, check_twin_ident};
                // The verified bytes: the twin identifiability module.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_twin_ident()
            }
            ("check-qc-prot", _) => {
                use xtask::qcprot_gate::{DATES, SEED, SOURCES, check_qc_prot};
                // The verified bytes: the acceptance module and its toy protocol algebra.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_qc_prot(SEED, DATES)
            }
            ("check-post-03", _) => {
                use xtask::post03_gate::{SOURCES, check_post_03};
                // The verified bytes: the consequence-cache key and the exposure book.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_post_03()
            }
            ("check-stack", _) => {
                use xtask::stack_gate::{check_stack, wire_files};
                // The verified bytes: every fconc-wire source file, which is also what the scan reads.
                let mut files = Vec::new();
                for p in wire_files(&root) {
                    let x = input(&root, &p)?;
                    files.push((rel(&root, &p), x.1.clone()));
                    inputs.push(x);
                }
                check_stack(&files)
            }
            ("check-econ", _) => {
                use xtask::econ_gate::{SOURCES, check_econ};
                // The verified bytes: the economic boundary and the exact money it values in.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_econ()
            }
            ("check-runtime-ids", _) => {
                let closures = input(&root, &root.join("registries/closure.toml"))?;
                let (targets, _) = xtask::closure_gate::parse_rows(&String::from_utf8_lossy(&closures.1))
                    .map_err(|e| format!("registries/closure.toml: {e}"))?;
                inputs.push(closures);
                let mut metadata = Vec::new();
                for t in &targets {
                    metadata.push((t.clone(), xtask::closure_gate::metadata_for(&root, t)?));
                }
                let mut files = Vec::new();
                for m in members.iter().filter(|m| m.name.starts_with("fconc-")) {
                    for p in source_files(&m.dir) {
                        let x = input(&root, &p)?;
                        files.push((rel(&root, &p), String::from_utf8_lossy(&x.1).into_owned()));
                        inputs.push(x);
                    }
                }
                xtask::runtime_gate::check_runtime_ids(&metadata, &files)?
            }
            ("check-env", _) => {
                use xtask::env_gate::{SOURCES, check_env};
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                let ex_raw = String::from_utf8_lossy(&read_bytes(&root.join("fixtures/env/fx-env-ex-01.json"))?).into_owned();
                let epi_raw = String::from_utf8_lossy(&read_bytes(&root.join("fixtures/env/fx-env-epi-01.json"))?).into_owned();
                check_env(&ex_raw, &epi_raw)
            }
            ("check-wire-lossless", _) => {
                use xtask::wire_gate::{LOSSLESS_SOURCES, check_wire_lossless};
                for p in LOSSLESS_SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_wire_lossless()
            }
            ("check-fq-mass", _) => {
                use xtask::wire_gate::{FQ_MASS_SOURCES, check_fq_mass};
                for p in FQ_MASS_SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_fq_mass()
            }
            ("check-suite-conf", _) => {
                use xtask::wire_gate::{SUITE_CONF_SOURCES, check_suite_conf};
                for p in SUITE_CONF_SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_suite_conf()
            }
            ("check-rel-dsr", _) => {
                use xtask::rel_dsr_gate::{check_rel_dsr, workflow_files};
                let rel_path = root.join("crates/fconc-verify/src/release.rs");
                let src = if rel_path.exists() {
                    let x = input(&root, &rel_path)?;
                    let s = String::from_utf8_lossy(&x.1).into_owned();
                    inputs.push(x);
                    Some(s)
                } else {
                    None
                };
                check_rel_dsr(&workflow_files(&root), src.as_deref())
            }
            ("check-data-avail", _) => {
                use xtask::data_avail_gate::{SOURCES, check_data_avail};
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_data_avail()
            }
            ("check-data-rights", _) => {
                use xtask::data_rights_gate::{SOURCES, check_data_rights};
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                check_data_rights()
            }
            ("check-mirror", _) => {
                use xtask::mirror_gate::{MANIFEST, PERIODS, SCRIPT, TESTS, check_mirror};
                use xtask::plants_gate::run_script;
                let (manifest, periods) = (input(&root, &root.join(MANIFEST))?, input(&root, &root.join(PERIODS))?);
                let (mut folders, mut tools) = (vec![root.join("tools")], Vec::new());
                while let Some(folder) = folders.pop() {
                    for path in files_in(&folder) {
                        if path.is_dir() {
                            folders.push(path);
                        } else if path.extension().is_some_and(|kind| kind == "py") {
                            let (name, body) = input(&root, &path)?;
                            tools.push((name.clone(), String::from_utf8_lossy(&body).into_owned()));
                            inputs.push((name, body));
                        }
                    }
                }
                let rebuild = run_script(&root, &[SCRIPT, "--check"]);
                let run = check_mirror(&rebuild, &run_script(&root, &[TESTS]), &periods.1, &manifest.1, &tools);
                inputs.extend([manifest, periods]);
                run
            }
            ("check-rights-ev", _) => {
                use xtask::rights_ev_gate::{MANIFEST, REGISTRY, STORE, check_rights_ev};
                let (registry, manifest) = (input(&root, &root.join(REGISTRY))?, input(&root, &root.join(MANIFEST))?);
                let read = |p: &str| std::fs::read(root.join(p)).ok();
                let run = check_rights_ev(
                    &String::from_utf8_lossy(&registry.1),
                    &String::from_utf8_lossy(&manifest.1),
                    &read,
                );
                for p in files_in(&root.join(STORE)).iter().flat_map(|dir| files_in(dir)) {
                    inputs.push(input(&root, &p)?);
                }
                inputs.push(registry);
                inputs.push(manifest);
                run
            }
            ("check-ref-envelope", _) => {
                use xtask::ref_envelope_gate::{SOURCES, check_ref_envelope};
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                inputs.push(input(&root, &root.join("fixtures/env/fx-env-ex-01.json"))?);
                let epi_raw = String::from_utf8_lossy(&read_bytes(&root.join("fixtures/env/fx-env-epi-01.json"))?).into_owned();
                let ex_raw = String::from_utf8_lossy(&read_bytes(&root.join("fixtures/env/fx-env-ex-01.json"))?).into_owned();
                check_ref_envelope(&epi_raw, &ex_raw)
            }
            ("check-prov", _) => {
                let mut files = Vec::new();
                for m in members.iter().filter(|m| m.name.starts_with("fconc-")) {
                    for p in source_files(&m.dir) {
                        let x = input(&root, &p)?;
                        files.push((rel(&root, &p), String::from_utf8_lossy(&x.1).into_owned()));
                        inputs.push(x);
                    }
                }
                xtask::prov_gate::check_prov(&files)
            }
            ("check-twin-capm", _) => {
                use xtask::twincapm_gate::{SOURCES, Texts, check_twin_capm};
                // The verified bytes: the capacity estimate, the measure, the twin, and the two plan parts read.
                let mut texts = Vec::new();
                for p in SOURCES {
                    let x = input(&root, &root.join(p))?;
                    texts.push(String::from_utf8_lossy(&x.1).into_owned());
                    inputs.push(x);
                }
                // SOURCES order: capest, measure, twin, P2, P5B.
                check_twin_capm(&Texts { p2: &texts[3], measure: &texts[1], p5b: &texts[4], capest: &texts[0] })
            }
            ("check-head-green", _) => {
                let path = args.iter().position(|a| a == "--run").and_then(|i| args.get(i + 1));
                let path = path.ok_or("check-head-green needs --run FILE, the run.json of tools/head_green.py")?;
                let commit = commit.ok_or("check-head-green needs --commit SHA")?;
                let run_json = read_bytes(Path::new(path))?;
                let has_test = |p: &Path| std::fs::read_to_string(p).is_ok_and(|s| s.contains("#[test]"));
                let packages: Vec<(String, bool)> = members
                    .iter()
                    .map(|m| {
                        let tests = files_in(&m.dir.join("tests"));
                        (m.name.clone(), source_files(&m.dir).iter().chain(&tests).any(|p| has_test(p)))
                    })
                    .collect();
                let python = head_gate::python_steps(&root);
                let run = head_gate::check_head_green(&String::from_utf8_lossy(&run_json), commit, &packages, &python);
                inputs.push(("run.json".to_owned(), run_json));
                run
            }
            ("check-rec-keep", _) => {
                let issues_in = input(&root, &root.join(head_gate::CLOSED))?;
                let retired_in = input(&root, &root.join("planning/integrate/beads/retired.json"))?;
                let retired: Vec<String> = match Json::parse(&String::from_utf8_lossy(&retired_in.1)) {
                    Ok(Json::Obj(pairs)) => {
                        pairs.into_iter().filter_map(|(_, v)| if let Json::Str(id) = v { Some(id) } else { None }).collect()
                    }
                    _ => Vec::new(),
                };
                let mut files = std::collections::BTreeMap::new();
                for dir in files_in(&root.join(head_gate::KEPT)) {
                    for p in files_in(&dir) {
                        let name = format!("{}/{}", file_name(&dir), file_name(&p));
                        let x = input(&root, &p)?;
                        files.insert(name, x.1.clone());
                        inputs.push(x);
                    }
                }
                let issues = String::from_utf8_lossy(&issues_in.1).into_owned();
                inputs.extend([issues_in, retired_in]);
                head_gate::check_rec_keep(&issues, &retired, &gates, atlas.current, &files)
            }
            ("check-tape-ops", _) => {
                use xtask::tape_gate::{FIXTURE_CLOCKS, MISSES, SCRIPT, check_tape_ops, run_script};
                let now = match args.iter().position(|a| a == "--now") {
                    Some(i) => Some(args.get(i + 1).ok_or("--now needs a UTC time")?.as_str()),
                    None => None,
                };
                let dir = root.join("archive/forecasts");
                let tapes = xtask::anchor_gate::registration_tapes(&dir)?;
                let fixture = FIXTURE_CLOCKS.map(|t| run_script(&root, Some(t)));
                let run = check_tape_ops(&run_script(&root, now), &fixture, &tapes);
                // The verified bytes: the script, the captures it matched, the miss records and every tape.
                for p in [SCRIPT, MISSES, "archive/first-print/MANIFEST.jsonl"] {
                    inputs.push(input(&root, &root.join(p))?);
                }
                for p in files_in(&dir).iter().filter(|p| p.extension().is_some_and(|x| x == "jsonl")) {
                    inputs.push(input(&root, p)?);
                }
                run
            }
            ("check-twin-table", _) => {
                use xtask::plants_gate::{BUILDER, TABLE, TESTS, check_twin_table, run_script};
                let table = input(&root, &root.join(TABLE))?;
                let rebuild = run_script(&root, &[BUILDER, "--check"]);
                let run = check_twin_table(&rebuild, &run_script(&root, &[TESTS]), &table.1);
                // The verified bytes: the table, the scripts and the source lines kept in the repository.
                for p in [BUILDER, TESTS] {
                    inputs.push(input(&root, &root.join(p))?);
                }
                for folder in ["archive/twin/extract", "archive/twin/ghgrp"] {
                    for p in files_in(&root.join(folder)) {
                        inputs.push(input(&root, &p)?);
                    }
                }
                inputs.push(table);
                run
            }
            ("check-twin-close", _) => {
                // The verified bytes: the plant table, which `check-twin-table` rebuilds.
                let table = input(&root, &root.join(xtask::plants_gate::TABLE))?;
                let run = xtask::close_gate::check_twin_close(&table.1);
                inputs.push(table);
                run
            }
            ("check-twin-term", _) => {
                use xtask::plants_gate::run_script;
                use xtask::terminals_gate::{BUILDER, STATE_LISTS, TABLE, TESTS, check_twin_term};
                let table = input(&root, &root.join(TABLE))?;
                let rebuild = run_script(&root, &[BUILDER, "--check"]);
                let run = check_twin_term(&rebuild, &run_script(&root, &[TESTS]), &table.1);
                // The verified bytes: the table, the scripts, the source lines kept in the repository, the rights
                // that the build reads, and the plants that it tells terminals from.
                for p in [
                    BUILDER,
                    TESTS,
                    STATE_LISTS,
                    xtask::plants_gate::BUILDER,
                    xtask::plants_gate::TABLE,
                    "registries/sources.toml",
                ] {
                    inputs.push(input(&root, &root.join(p))?);
                }
                for p in files_in(&root.join("archive/twin/extract-terminals")) {
                    inputs.push(input(&root, &p)?);
                }
                inputs.push(table);
                run
            }
            ("check-snap", _) => {
                use xtask::plants_gate::run_script;
                use xtask::snap_gate::{AIR_BUILDER, AIR_EXTRACT, AIR_TABLE, AIR_TESTS, check_air, check_bids};
                use xtask::snap_gate::{BIDS_BUILDER, BIDS_EXTRACT, BIDS_TABLE, BIDS_TESTS};
                use xtask::snap_gate::{BUILDER, TABLE, TESTS, check_market, check_snap, check_trends};
                use xtask::snap_gate::{MARKET_BUILDER, MARKET_TABLE, MARKET_TESTS, MARKET_WORKBOOK};
                use xtask::snap_gate::{TRENDS_BUILDER, TRENDS_TABLE, TRENDS_TESTS, together};
                let table = input(&root, &root.join(TABLE))?;
                let rebuild = run_script(&root, &[BUILDER, "--check"]);
                let of_ash = check_snap(&rebuild, &run_script(&root, &[TESTS]), &table.1);
                let market = input(&root, &root.join(MARKET_TABLE))?;
                let rebuild = run_script(&root, &[MARKET_BUILDER, "--check"]);
                let of_market = check_market(&rebuild, &run_script(&root, &[MARKET_TESTS]), &market.1);
                let trends = input(&root, &root.join(TRENDS_TABLE))?;
                let rebuild = run_script(&root, &[TRENDS_BUILDER, "--check"]);
                let of_trends = check_trends(&rebuild, &run_script(&root, &[TRENDS_TESTS]), &trends.1);
                let bids = input(&root, &root.join(BIDS_TABLE))?;
                let rebuild = run_script(&root, &[BIDS_BUILDER, "--check"]);
                let of_bids = check_bids(&rebuild, &run_script(&root, &[BIDS_TESTS]), &bids.1);
                let air = input(&root, &root.join(AIR_TABLE))?;
                let rebuild = run_script(&root, &[AIR_BUILDER, "--check"]);
                let of_air = check_air(&rebuild, &run_script(&root, &[AIR_TESTS]), &air.1);
                let run = together([
                    ("ash", of_ash),
                    ("market", of_market),
                    ("trends", of_trends),
                    ("bids", of_bids),
                    ("air", of_air),
                ]);
                inputs.extend([market, trends, bids, air]);
                // The verified bytes: the tables, the scripts, one of them the plant table's, and the sources.
                // The builder of the trends pins the SHA-256 of each file it reads.
                let scripts = [BUILDER, TESTS, MARKET_BUILDER, MARKET_TESTS, TRENDS_BUILDER, TRENDS_TESTS];
                // The plant table says which plant a line of the air records belongs to.
                let plants = [xtask::plants_gate::BUILDER, xtask::plants_gate::TABLE, MARKET_WORKBOOK];
                let more = [BIDS_BUILDER, BIDS_TESTS, AIR_BUILDER, AIR_TESTS];
                for p in scripts.into_iter().chain(more).chain(plants) {
                    inputs.push(input(&root, &root.join(p))?);
                }
                for folder in ["archive/twin/extract-ash", BIDS_EXTRACT, AIR_EXTRACT] {
                    for p in files_in(&root.join(folder)) {
                        inputs.push(input(&root, &p)?);
                    }
                }
                inputs.push(table);
                run
            }
            ("check-twin-wx", _) => {
                use xtask::plants_gate::run_script;
                use xtask::weather_gate::{BUILDER, CONCRETE_F, HOTTEST, HOURLY, REFERENCE, TABLE, TESTS, check_twin_wx};
                let table = input(&root, &root.join(TABLE))?;
                let hours = files_in(&root.join(HOURLY));
                let hours: Inputs = hours.iter().map(|p| input(&root, p)).collect::<Result<_, _>>()?;
                let named: Vec<_> = hours.iter().map(|(p, b)| (file_name(Path::new(p)), b.clone())).collect();
                let rebuild = run_script(&root, &[BUILDER, "--check"]);
                let dried = run_script(&root, &[REFERENCE, "year", &format!("{HOURLY}/{HOTTEST}.txt"), CONCRETE_F]);
                let run = check_twin_wx(&rebuild, &run_script(&root, &[TESTS]), &dried, &table.1, &named);
                // The verified bytes: the table, the scripts, the hours, the stations that were examined, and the
                // plants and rights that the build reads.
                for p in [BUILDER, TESTS, REFERENCE, xtask::plants_gate::TABLE, "registries/sources.toml"] {
                    inputs.push(input(&root, &root.join(p))?);
                }
                for p in files_in(&root.join("archive/twin/extract-weather")) {
                    inputs.push(input(&root, &p)?);
                }
                inputs.extend(hours);
                inputs.push(table);
                run
            }
            ("check-twin-haul", _) => {
                use xtask::haul_gate::{BUILDER, INPUTS, TABLE, TESTS, check_twin_haul};
                use xtask::plants_gate::run_script;
                let table = input(&root, &root.join(TABLE))?;
                let rebuild = run_script(&root, &[BUILDER, "--check"]);
                let run = check_twin_haul(&rebuild, &run_script(&root, &[TESTS]), &table.1);
                for p in [BUILDER, TESTS].into_iter().chain(INPUTS) {
                    inputs.push(input(&root, &root.join(p))?);
                }
                inputs.push(table);
                run
            }
            ("check-twin-heat" | "check-twin-kiln", _) => {
                use xtask::fsim_gate::{BUILDER, INPUTS, TESTS, check_twin_heat, check_twin_kiln};
                use xtask::plants_gate::run_script;
                for p in INPUTS {
                    inputs.push(input(&root, &root.join(p))?);
                }
                let (rebuild, tests) = (run_script(&root, &[BUILDER, "--check"]), run_script(&root, &[TESTS]));
                let check = if cmd == "check-twin-heat" { check_twin_heat } else { check_twin_kiln };
                let run = check(&rebuild, &tests, &inputs);
                for p in [BUILDER, TESTS] {
                    inputs.push(input(&root, &root.join(p))?);
                }
                run
            }
            ("check-twin-rmx", _) => {
                use xtask::plants_gate::run_script;
                use xtask::readymix_gate::{BUILDER, INPUTS, TABLE, TESTS, check_twin_rmx};
                let table = input(&root, &root.join(TABLE))?;
                let rebuild = run_script(&root, &[BUILDER, "--check"]);
                let run = check_twin_rmx(&rebuild, &run_script(&root, &[TESTS]), &table.1);
                for p in [BUILDER, TESTS].into_iter().chain(INPUTS) {
                    inputs.push(input(&root, &root.join(p))?);
                }
                inputs.push(table);
                run
            }
            ("check-tape-settle", _) => {
                use xtask::plants_gate::run_script;
                use xtask::settle_gate::{LOGS, SCRIPT, TESTS, check_tape_settle};
                let mut logs = Vec::new();
                for p in files_in(&root.join(LOGS)) {
                    let log = input(&root, &p)?;
                    let tape = file_name(&p).trim_end_matches(".jsonl").to_owned();
                    logs.push((tape, String::from_utf8_lossy(&log.1).lines().count()));
                    inputs.push(log);
                }
                for p in [SCRIPT, TESTS, "archive/first-print/MANIFEST.jsonl"] {
                    inputs.push(input(&root, &root.join(p))?);
                }
                let verify = run_script(&root, &[SCRIPT, "verify"]);
                check_tape_settle(&verify, &run_script(&root, &[TESTS]), &logs)
            }
            ("check-solve", _) => {
                use xtask::plants_gate::run_script;
                use xtask::solve_gate::{BUILDER, FRACTIONS, PROBLEMS, TESTS, check_solve};
                let problems = input(&root, &root.join(PROBLEMS))?;
                let rebuild = run_script(&root, &[BUILDER, "--check"]);
                let run = check_solve(&rebuild, &run_script(&root, &[TESTS]), &problems.1);
                for p in [BUILDER, FRACTIONS, TESTS] {
                    inputs.push(input(&root, &root.join(p))?);
                }
                inputs.push(problems);
                run
            }
            ("check-think-time", _) => {
                use xtask::think_gate::{REFERENCE, TRANSCRIPT, check_think_time};
                let transcript = input(&root, &root.join(TRANSCRIPT))?;
                let run = check_think_time(&String::from_utf8_lossy(&transcript.1));
                for p in ["think.rs", "play.rs", "day.rs"] {
                    inputs.push(input(&root, &root.join("crates/fconc-world/src").join(p))?);
                }
                inputs.push(input(&root, &root.join(REFERENCE))?);
                inputs.push(transcript);
                run
            }
            ("check-price-replay", _) => {
                use xtask::price_gate::{FILES, check_price_replay};
                let mut texts = Vec::new();
                for p in FILES {
                    let file = input(&root, &root.join(p))?;
                    texts.push(String::from_utf8_lossy(&file.1).into_owned());
                    inputs.push(file);
                }
                for p in ["margin.rs", "recon.rs", "billing.rs"] {
                    inputs.push(input(&root, &root.join("crates/fconc-wire/src").join(p))?);
                }
                check_price_replay(&texts[0], &texts[1], &texts[2])
            }
            ("check-instruments", _) => {
                use xtask::status_gate::{CASES, SOURCES, TABLE, check_instruments};
                let (table, cases) = (input(&root, &root.join(TABLE))?, input(&root, &root.join(CASES))?);
                let run = check_instruments(&String::from_utf8_lossy(&table.1), &String::from_utf8_lossy(&cases.1));
                inputs.extend([table, cases]);
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                run
            }
            ("check-pending", _) => {
                use xtask::status_gate::{SOURCES, TABLE, check_pending};
                let table = input(&root, &root.join(TABLE))?;
                let run = check_pending(&String::from_utf8_lossy(&table.1));
                inputs.push(table);
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                run
            }
            ("check-jurisdiction", _) => {
                use xtask::jurisdiction_gate::{PAGE, SOURCES, TABLE, check_jurisdiction};
                let (table, page) = (input(&root, &root.join(TABLE))?, input(&root, &root.join(PAGE))?);
                let run = check_jurisdiction(&String::from_utf8_lossy(&table.1), &page.1);
                inputs.extend([table, page]);
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                run
            }
            ("check-process-co2", _) => {
                use xtask::carbon_gate::{SOURCES, TABLE, check_process_co2};
                let table = input(&root, &root.join(TABLE))?;
                let run = check_process_co2(&String::from_utf8_lossy(&table.1));
                inputs.push(table);
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                run
            }
            ("check-gym-loop" | "check-day-rules" | "check-twin-load" | "check-day-ceiling", _) => {
                use xtask::loop_gate::{REPORTED, check_day_ceiling, check_day_rules, check_twin_load};
                use xtask::loop_gate::{play_and_check, play_limits, run_tests};
                for dir in ["crates/fconc-world/src", "crates/fconc-world/tests", "crates/fconc-world/reference"] {
                    for p in files_in(&root.join(dir)).into_iter().filter(|p| p.is_file()) {
                        inputs.push(input(&root, &p)?);
                    }
                }
                if cmd == "check-day-rules" {
                    check_day_rules(&run_tests(&root, "rules"))
                } else if cmd == "check-twin-load" {
                    check_twin_load(&run_tests(&root, "loads"))
                } else if cmd == "check-day-ceiling" {
                    check_day_ceiling(&run_tests(&root, "toy_days"), &play_limits(REPORTED))
                } else {
                    let began = std::time::Instant::now();
                    play_and_check(&|| began.elapsed().as_secs_f64())
                }
            }
            ("check-ot-egress", _) => {
                use xtask::ot_gate::{SANDBOX, check_ot_egress, run_examples, try_sandbox};
                for p in [SANDBOX, "registries/verbs.toml", "Cargo.lock"] {
                    inputs.push(input(&root, &root.join(p))?);
                }
                if cfg!(target_os = "linux") {
                    check_ot_egress(&try_sandbox(&root)?, &run_examples(&root, &built_fconc(&root)?)?)
                } else {
                    let not_run = Some("the sandbox needs a Linux kernel".to_owned());
                    xtask::CheckRun { not_run, ..xtask::CheckRun::default() }
                }
            }
            ("check-certificates", _) => {
                use xtask::cert_gate::{REGISTERED, SOURCES, ask, check_certificates, kernel_users};
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                let mut files: Vec<(String, String)> = Vec::new();
                for m in members.iter().filter(|m| m.name.starts_with("fconc-")) {
                    for p in source_files(&m.dir) {
                        let x = input(&root, &p)?;
                        files.push((rel(&root, &p), String::from_utf8_lossy(&x.1).into_owned()));
                        inputs.push(x);
                    }
                }
                let registered = String::from_utf8(read_bytes(&root.join(REGISTERED))?)
                    .map_err(|e| format!("{REGISTERED}: {e}"))?;
                let found = ask(&root, &built_fconc(&root)?, &registered)?;
                // Beside the records: what to register when an answer changed on purpose.
                let fresh = records.with_file_name("certificates.jsonl");
                let folder = fresh.parent().ok_or("the records need a folder")?;
                std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
                std::fs::write(&fresh, &found.fresh).map_err(|e| format!("{}: {e}", fresh.display()))?;
                check_certificates(&found, &kernel_users(&files))
            }
            ("check-robot-docs", _) => {
                use xtask::docs_gate::{CLIENT, ask, check_robot_docs};
                inputs.push(input(&root, &root.join(CLIENT))?);
                for m in members.iter().filter(|m| m.name.starts_with("fconc-")) {
                    for p in source_files(&m.dir) {
                        inputs.push(input(&root, &p)?);
                    }
                }
                check_robot_docs(&ask(&root, &built_fconc(&root)?)?)
            }
            ("check-seal-live", _) => {
                use xtask::sealer_gate::{SECRET_DIR, SOCKET, SOURCES, check_seal_live, run_attacks};
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                let given = [SOCKET, SECRET_DIR].iter().all(|name| std::env::var_os(name).is_some());
                let second = given.then(|| run_attacks(&root, true));
                check_seal_live(&run_attacks(&root, false), second.as_ref())
            }
            ("check-data-rho", _) => {
                use xtask::datarho_gate::{LANES, RECORD, check_data_rho};
                let record = input(&root, &root.join(RECORD))?;
                let lanes = input(&root, &root.join(LANES))?;
                let read = |p: &str| std::fs::read(root.join(p)).ok();
                let (rec_text, lane_text) = (String::from_utf8_lossy(&record.1), String::from_utf8_lossy(&lanes.1));
                let run = check_data_rho(&rec_text, &lane_text, &read);
                // The verified bytes: the planning record, the Day-1 records and every archive evidence file.
                for p in xtask::datarho_gate::evidence_paths(&rec_text) {
                    inputs.push(input(&root, &root.join(p))?);
                }
                inputs.push(record);
                inputs.push(lanes);
                run
            }
            ("check-qc-recomp", _) => {
                use xtask::qcrecomp_gate::{KILLS, SOURCES, check_qc_recomp, run_capsule};
                let python = xtask::capsule_gate::python_version();
                let kills = input(&root, &root.join(KILLS))?;
                let run = check_qc_recomp(&python, &run_capsule(&root), &String::from_utf8_lossy(&kills.1));
                // The verified bytes: the capsule, the source models it reproduces, and the kill registry.
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                inputs.push(kills);
                run
            }
            ("check-spec-exec", _) => {
                use xtask::spec_exec_gate::{SOURCES, check_spec_exec};
                for p in SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                let verbs_raw = String::from_utf8_lossy(&read_bytes(&root.join("registries/verbs.toml"))?).into_owned();
                let ex_raw = String::from_utf8_lossy(&read_bytes(&root.join("fixtures/env/fx-env-ex-01.json"))?).into_owned();
                let epi_raw = String::from_utf8_lossy(&read_bytes(&root.join("fixtures/env/fx-env-epi-01.json"))?).into_owned();
                check_spec_exec(&verbs_raw, &ex_raw, &epi_raw)
            }
            ("check-ms-dag", _) => {
                let kills_in = input(&root, &root.join(kills::KILLS_TOML))?;
                let verbs_in = input(&root, &root.join("registries/verbs.toml"))?;
                let run = xtask::ms_dag_gate::check_ms_dag(
                    &String::from_utf8_lossy(&gates_in.1),
                    &String::from_utf8_lossy(&atlas_in.1),
                    &String::from_utf8_lossy(&kills_in.1),
                    &String::from_utf8_lossy(&verbs_in.1),
                )?;
                inputs.push(kills_in);
                inputs.push(verbs_in);
                run
            }
            ("check-kill-coherence", _) => {
                let kills_in = input(&root, &root.join(kills::KILLS_TOML))?;
                let run = xtask::kill_coherence_gate::check_kill_coherence(
                    &String::from_utf8_lossy(&kills_in.1),
                    &String::from_utf8_lossy(&gates_in.1),
                )?;
                inputs.push(kills_in);
                run
            }
            ("check-numprof", _) => {
                for p in xtask::numprof_gate::SOURCES {
                    inputs.push(input(&root, &root.join(p))?);
                }
                xtask::numprof_gate::check_numprof()
            }
            ("check-fq-schema", _) => {
                let pin_in = input(&root, &root.join("registries/fq_schema_pin.toml"))?;
                let agg_in = input(&root, &root.join("crates/fconc-wire/src/agg.rs"))?;
                let p5a_in = input(&root, &root.join("planning/plan_parts/P5A.md"))?;
                let run = xtask::fq_schema_gate::check_fq_schema(
                    &String::from_utf8_lossy(&pin_in.1),
                    &String::from_utf8_lossy(&p5a_in.1),
                )?;
                inputs.push(pin_in);
                inputs.push(agg_in);
                inputs.push(p5a_in);
                run
            }
            ("check-sealer-isolation", _) => {
                use xtask::sealer_gate::{SOURCES, SealerFiles, check_sealer_isolation};
                let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
                let meta_out = std::process::Command::new(cargo)
                    .args(["metadata", "--format-version", "1", "--offline", "--locked", "--manifest-path"])
                    .arg(root.join("Cargo.toml"))
                    .output()
                    .map_err(|e| format!("cargo metadata: {e}"))?;
                if !meta_out.status.success() {
                    return Err(format!("cargo metadata failed: {}", String::from_utf8_lossy(&meta_out.stderr)));
                }
                let metadata_json = String::from_utf8_lossy(&meta_out.stdout).into_owned();
                let mut non_sealer_sources = Vec::new();
                for m in members.iter().filter(|m| m.name.starts_with("fconc-") && m.name != "fconc-sealer") {
                    for p in source_files(&m.dir) {
                        let x = input(&root, &p)?;
                        non_sealer_sources.push((rel(&root, &p), String::from_utf8_lossy(&x.1).into_owned()));
                        if !inputs.iter().chain(manifests.iter()).any(|i| i.0 == x.0) {
                            inputs.push(x);
                        }
                    }
                }
                for p in SOURCES {
                    let x = input(&root, &root.join(p))?;
                    if !inputs.iter().chain(manifests.iter()).any(|i| i.0 == x.0) {
                        inputs.push(x);
                    }
                }
                let cargo_toml = String::from_utf8_lossy(&read_bytes(&root.join("crates/fconc-sealer/Cargo.toml"))?).into_owned();
                let lib_rs = String::from_utf8_lossy(&read_bytes(&root.join("crates/fconc-sealer/src/lib.rs"))?).into_owned();
                let main_rs = String::from_utf8_lossy(&read_bytes(&root.join("crates/fconc-sealer/src/main.rs"))?).into_owned();
                let battery_rs = String::from_utf8_lossy(&read_bytes(&root.join("crates/fconc-sealer/tests/seal_battery.rs"))?).into_owned();
                check_sealer_isolation(
                    &metadata_json,
                    &non_sealer_sources,
                    &SealerFiles { cargo_toml: &cargo_toml, lib_rs: &lib_rs, main_rs: &main_rs, battery_rs: &battery_rs },
                )?
            }
            ("check-flags", _) => {
                use xtask::flags_gate::{check_flags, product_verify, sample_envelopes, scanned_files};
                let mut files = Vec::new();
                for p in scanned_files(&root) {
                    let x = input(&root, &p)?;
                    files.push((rel(&root, &p), x.1.clone()));
                    // The atlas, the gate registry and the workspace manifests are already among every record's inputs.
                    if !inputs.iter().chain(manifests.iter()).any(|i| i.0 == x.0) {
                        inputs.push(x);
                    }
                }
                check_flags(&files, &sample_envelopes(), &product_verify)
            }
            ("check-closure", _) => {
                let unstable = input(&root, &root.join("registries/unstable_features.toml"))?;
                let closures = input(&root, &root.join("registries/closure.toml"))?;
                let toolchain = input(&root, &root.join("rust-toolchain.toml"))?;
                let release = input(&root, &root.join(xtask::closure_gate::RELEASE_PLAN))?;
                let (targets, _) = xtask::closure_gate::parse_rows(&String::from_utf8_lossy(&closures.1))
                    .map_err(|e| format!("registries/closure.toml: {e}"))?;
                let channel = String::from_utf8_lossy(&toolchain.1)
                    .lines()
                    .find_map(|l| l.trim().strip_prefix("channel = \"").and_then(|r| r.strip_suffix('"')).map(str::to_owned))
                    .ok_or("rust-toolchain.toml: no channel")?;
                let mut docs = Vec::new();
                for t in &targets {
                    docs.push((t.clone(), xtask::closure_gate::metadata_for(&root, t)?));
                }
                let mut run = xtask::closure_gate::check_stable_closures(
                    &String::from_utf8_lossy(&unstable.1),
                    &channel,
                    &docs,
                    |m| xtask::closure_gate::nightly_markers(std::path::Path::new(m)),
                )?;
                xtask::closure_gate::add_release_closure(&mut run, &String::from_utf8_lossy(&release.1), &docs)?;
                inputs.push(unstable);
                inputs.push(closures);
                inputs.push(toolchain);
                inputs.push(release);
                run
            }
            ("check-capsule", _) => {
                use xtask::capsule_gate::{
                    CAPSULE_CONCLUSIONS, CAPSULE_MANIFEST, SCRIPTS, check_capsule_full, python_version, recompute_set,
                    run_script,
                };
                let idx = input(&root, &root.join(SCRIPTS).join("RUN_INDEX.md"))?;
                let text = String::from_utf8_lossy(&idx.1).into_owned();
                inputs.push(idx);
                let manifest_in = input(&root, &root.join(CAPSULE_MANIFEST))?;
                let manifest_text = String::from_utf8_lossy(&manifest_in.1).into_owned();
                inputs.push(manifest_in);
                let concl_in = input(&root, &root.join(CAPSULE_CONCLUSIONS))?;
                let concl_text = String::from_utf8_lossy(&concl_in.1).into_owned();
                inputs.push(concl_in);
                for row in recompute_set(&text)? {
                    let p = root.join(SCRIPTS).join(&row.script);
                    if p.is_file() {
                        inputs.push(input(&root, &p)?);
                    }
                }
                let mut read_extra: std::collections::BTreeMap<String, Vec<u8>> = std::collections::BTreeMap::new();
                let run = check_capsule_full(
                    &text,
                    &manifest_text,
                    &concl_text,
                    &python_version(),
                    |s| run_script(&root, s),
                    |rel_path| {
                        let bytes = std::fs::read(root.join(rel_path)).ok()?;
                        read_extra.entry(rel_path.to_owned()).or_insert_with(|| bytes.clone());
                        Some(bytes)
                    },
                )?;
                for (rel_path, bytes) in read_extra {
                    let key = format!("repo:{rel_path}");
                    if !inputs.iter().any(|(k, _)| k == &key) {
                        inputs.push((key, bytes));
                    }
                }
                run
            }
            ("check-fa-link", _) => {
                let mut locks: Vec<(String, String)> = Vec::new();
                for p in xtask::fa_gate::fc_locks(&root) {
                    let x = input(&root, &p)?;
                    locks.push((rel(&root, &p), String::from_utf8_lossy(&x.1).into_owned()));
                    inputs.push(x);
                }
                xtask::fa_gate::check_fa_link(&locks)
            }
            ("check-atlas-dag", _) => {
                // The atlas is already among every record's inputs; also verify registries/solvers.toml (ADR-ATLAS-04).
                let mut run = xtask::atlas_gate::check_atlas_dag(&String::from_utf8_lossy(&atlas_in.1))
                    .map_err(|e| format!("registries/atlas.toml: {e}"))?;
                let solvers_in = input(&root, &root.join(xtask::atlas_gate::SOLVERS_TOML))?;
                let solvers_run =
                    xtask::atlas_gate::check_solvers_registry(&String::from_utf8_lossy(&solvers_in.1))
                        .map_err(|e| format!("registries/solvers.toml: {e}"))?;
                inputs.push(solvers_in);
                run.steps.extend(solvers_run.steps);
                run.arith.extend(solvers_run.arith);
                run.violations.extend(solvers_run.violations);
                run
            }
            ("check-ticket-limit", _) => {
                let mut files: Vec<(String, String)> = Vec::new();
                for m in members.iter().filter(|m| m.name.starts_with("fconc-")) {
                    for p in source_files(&m.dir) {
                        let x = input(&root, &p)?;
                        files.push((rel(&root, &p), String::from_utf8_lossy(&x.1).into_owned()));
                        inputs.push(x);
                    }
                }
                xtask::ticket_gate::check_ticket_limit(&files)
            }
            ("check-core-closure", _) => {
                let registry = input(&root, &root.join("registries/closure.toml"))?;
                let lock = input(&root, &root.join("Cargo.lock"))?;
                let table_path = root.join(xtask::closure_gate::CLOSURE_TABLE_PATH);
                let table_bytes = std::fs::read(&table_path).ok();
                let table_text = table_bytes.as_deref().map(|b| String::from_utf8_lossy(b).into_owned());
                let text = String::from_utf8_lossy(&registry.1).into_owned();
                let (targets, _) = xtask::closure_gate::parse_rows(&text).map_err(|e| format!("registries/closure.toml: {e}"))?;
                let mut docs = Vec::new();
                for t in &targets {
                    docs.push((t.clone(), xtask::closure_gate::metadata_for(&root, t)?));
                }
                let cores: Vec<String> =
                    atlas.crates.iter().filter(|c| c.layer == xtask::Layer::Core).map(|c| c.name.clone()).collect();
                let ingests: Vec<String> =
                    atlas.crates.iter().filter(|c| c.layer == xtask::Layer::Ingest).map(|c| c.name.clone()).collect();
                let run = xtask::closure_gate::check_core_closure_full(
                    &text,
                    &String::from_utf8_lossy(&lock.1),
                    &cores,
                    &ingests,
                    atlas.current,
                    &docs,
                    table_text.as_deref(),
                )?;
                inputs.push(registry);
                inputs.push(lock);
                if let Some(tb) = table_bytes {
                    inputs.push((format!("repo:{}", xtask::closure_gate::CLOSURE_TABLE_PATH), tb));
                }
                run
            }
            ("check-modules", _) => {
                inputs.extend(sources());
                check_modules(&atlas, &members, &read)
            }
            _ => {
                let refusals_in = input(&root, &root.join("registries/refusals.toml"))?;
                let refusals = parse_refusals(&String::from_utf8_lossy(&refusals_in.1))
                    .map_err(|e| format!("registries/refusals.toml: {e}"))?;
                inputs.push(refusals_in);
                inputs.extend(sources());
                check_contracts(&members, &refusals, &read)
            }
        };
        inputs.extend(manifests.iter().cloned());
        let spec = GateSpec {
            gate: gate.to_owned(),
            leg: row.leg.clone(),
            command: ["cargo", "run", "-p", "xtask", "--", cmd].map(str::to_owned).to_vec(),
            toolchain: ToolchainPin::current(),
        };
        let out = write_record(&records, &spec, cmd, &inputs, &run).map_err(|e| e.to_string())?;
        for v in &run.violations {
            eprintln!("{} {} (exit {}): {}", v.code, v.name, v.exit, v.detail);
        }
        for (_, a) in &run.arith {
            println!("{gate} {cmd}: {a}");
        }
        if let Some(why) = &run.not_run {
            println!("{gate} {cmd}: the deciding part did not run: {why}");
        }
        println!(
            "{gate} {cmd}: {} -> {} (record {})",
            out.record.verdict.kind(),
            out.record_path.display(),
            &out.record_digest.to_hex()[..16]
        );
        worst = worst.max(run.exit());
    }
    Ok(worst)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(5)),
        Err(e) => {
            eprintln!("xtask: {e}");
            ExitCode::from(5)
        }
    }
}
