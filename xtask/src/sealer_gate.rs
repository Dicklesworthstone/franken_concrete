//! `GATE-SEAL-01` (M0 leg; plan P4 §27.22, P5A §31.3 `ADR-ATLAS-03`): `check-sealer-isolation`.
//!
//! Enforces the M0 isolation and custody invariants of `fconc-sealer` without linking `fconc-sealer` into `xtask`
//! or any agent-facing binary:
//! 1. **ADR-ATLAS-03 binary/dependency unreachability:** inspects the resolved `cargo metadata` dependency graph and
//!    proves zero non-sealer workspace crates (`fconc-cli`, `fconc-verify`, `fconc-mirror`, `fconc-ingest`, etc.)
//!    reach `fconc-sealer` through any normal or build dependency path.
//! 2. **Source isolation:** scans every non-sealer crate's `src/` tree and verifies zero references to `fconc_sealer`.
//! 3. **Custody, zero-deps, privacy, and attack-battery checks:** verifies `crates/fconc-sealer/Cargo.toml` carries
//!    zero third-party dependencies (std-only, no `asupersync`), `src/main.rs` enforces `0o077` permissions on both
//!    secret directory and `sealer.key` before reading secrets, `src/lib.rs` defines the `compile_fail` secret-privacy
//!    doctest and redacted `Debug` implementation, and `tests/seal_battery.rs` defines at least 20 deterministic
//!    attacks.
//!
//! `GATE-SEAL-LIVE-01` (plan §44.7, §44.14, BD-096), `check-seal-live`: runs the sealer's own tests, which attack the
//! shipped program from its own user, and requires each of [`OWN_USER`] by name. The gate is about a second user, so
//! it then attacks the sealer named by [`SOCKET`] and [`SECRET_DIR`], which another user must run. Without one the
//! record says `NotRun`, and never `Pass`.
//!
//! Does not claim: M1+ `FX-NONINT-01` / `VoiLedger` / differencing attacks (`BD-064`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

use fconc_core::gaterec::json::Json;

use super::loop_gate::check_named;
use super::{CheckRun, violation};

/// Source inputs hashed into `GATE-SEAL-01`'s M0 `FMT-GATEREC-1` record (`Cargo.toml` is included via workspace manifests).
pub const SOURCES: [&str; 9] = [
    "crates/fconc-sealer/CONTRACT.md",
    "crates/fconc-sealer/src/lib.rs",
    "crates/fconc-sealer/src/ipc.rs",
    "crates/fconc-sealer/src/ipc/durable.rs",
    "crates/fconc-sealer/src/separation.rs",
    "crates/fconc-sealer/src/main.rs",
    "crates/fconc-sealer/tests/engine.rs",
    "crates/fconc-sealer/tests/restart.rs",
    "crates/fconc-sealer/tests/seal_battery.rs",
];

/// Names the socket of a sealer that another user runs.
pub const SOCKET: &str = "FCONC_SEAL_SOCKET";
/// Names that sealer's secret folder, which the attacks must not be able to read.
pub const SECRET_DIR: &str = "FCONC_SEAL_SECRET_DIR";

/// The attacks and measurements that need only one user.
pub const OWN_USER: [&str; 15] = [
    "the_sealers_own_user_gets_nothing_sealed",
    "a_receipt_over_the_socket_carries_six_pins_and_not_the_seed",
    "silent_and_slow_clients_delay_nobody",
    "a_full_house_of_silent_clients_delays_the_next_by_the_limit_at_most",
    "the_program_refuses_exposed_secrets_and_the_old_flag",
    "separation::tests::a_correct_answer_by_the_sealers_own_user_is_absent_and_serves_once",
    "separation::tests::a_challenge_that_is_too_old_or_invented_serves_nobody",
    "separation::tests::a_client_that_asks_for_many_challenges_takes_nobodys",
    "separation::tests::an_id_that_a_user_can_borrow_shows_nobody",
    "separation::tests::exposed_secrets_undo_only_a_separated_finding",
    "separation::tests::a_link_a_pipe_a_shared_file_or_other_words_are_absent_whoever_owns_them",
    "separation::tests::secrets_that_others_may_read_or_that_have_a_second_name_are_exposed",
    "a_closed_campaign_never_opens_again",
    "a_token_that_grows_in_the_journal_is_refused_and_the_journal_opens_again",
    "a_changed_observation_in_a_well_formed_store_is_refused",
];
/// The attack from a second user.
pub const SECOND_USER: [&str; 1] = ["a_second_user_gets_nothing"];

const NOT_REFUSED: (&str, &str, i32) = ("GATE-SEAL-LIVE-01", "AttackNotRefused", 8);

/// Runs the sealer's tests and returns what cargo printed: all of them, or only the one that needs a second user.
///
/// # Errors
///
/// When cargo cannot start.
pub fn run_attacks(root: &Path, second_user: bool) -> Result<String, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let mut command = std::process::Command::new(cargo);
    command.args(["test", "--locked", "-j", "1", "--no-fail-fast", "-p", "fconc-sealer"]);
    if second_user {
        command.args(["--test", "seal_battery", "--", "--ignored"]);
    }
    let out = command.current_dir(root).output().map_err(|e| format!("cargo could not start: {e}"))?;
    Ok(format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

/// `GATE-SEAL-LIVE-01` over what the two test runs printed. `second` is `None` when no other user runs a sealer.
#[must_use]
pub fn check_seal_live(own: &Result<String, String>, second: Option<&Result<String, String>>) -> CheckRun {
    let mut run = check_named(NOT_REFUSED, "one-user", &OWN_USER, own);
    match second {
        Some(printed) => {
            let other = check_named(NOT_REFUSED, "second-user", &SECOND_USER, printed);
            run.steps.extend(other.steps);
            run.arith.extend(other.arith);
            run.violations.extend(other.violations);
        }
        None => {
            run.not_run = Some(format!(
                "no sealer run by another user was named (OPEN-SEAL-HOST); start one there and set {SOCKET} and {SECRET_DIR}"
            ));
        }
    }
    run
}

const ISOLATION: (&str, &str, i32) = ("FCONC-REF-532", "LayerViolation", 8);
const CUSTODY: (&str, &str, i32) = ("GATE-SEAL-01", "SealerCustodyViolation", 8);

/// Minimum number of deterministic attacks required by P4 §27.22 (`GATE-SEAL-01`).
pub const MIN_ATTACK_COUNT: usize = 20;

/// Counts numbered deterministic attack entries (`Attack N` / `Attacks A-B`) in `//` comment lines of `seal_battery.rs`.
fn count_numbered_attacks(battery_rs: &str) -> usize {
    let mut ids = BTreeSet::new();
    for line in battery_rs.lines() {
        let trimmed = line.trim_start();
        if !trimmed.starts_with("//") {
            continue;
        }
        let Some(pos) = trimmed.find("Attack") else { continue };
        let rest = &trimmed[pos + "Attack".len()..];
        if let Some(after_s) = rest.strip_prefix("s ") {
            let token: String = after_s.chars().take_while(|c| c.is_ascii_digit() || *c == '-').collect();
            if let Some((a, b)) = token.split_once('-')
                && let (Ok(lo), Ok(hi)) = (a.parse::<usize>(), b.parse::<usize>())
                && lo <= hi
                && hi - lo <= 100
            {
                for n in lo..=hi {
                    ids.insert(n);
                }
            }
        } else if let Some(after_sp) = rest.strip_prefix(' ') {
            let digits: String = after_sp.chars().take_while(char::is_ascii_digit).collect();
            if let Ok(n) = digits.parse::<usize>() {
                ids.insert(n);
            }
        }
    }
    ids.len()
}

fn third_party_in_closure(
    start_id: &str,
    ws_set: &BTreeSet<String>,
    id_to_name: &BTreeMap<String, String>,
    edges: &BTreeMap<String, Vec<String>>,
) -> Vec<String> {
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    let mut foreign = Vec::new();
    visited.insert(start_id.to_owned());
    queue.push_back(start_id.to_owned());
    while let Some(curr) = queue.pop_front() {
        if let Some(nexts) = edges.get(&curr) {
            for next in nexts {
                if !ws_set.contains(next) {
                    foreign.push(id_to_name.get(next).cloned().unwrap_or_else(|| next.clone()));
                }
                if visited.insert(next.clone()) {
                    queue.push_back(next.clone());
                }
            }
        }
    }
    foreign.sort();
    foreign.dedup();
    foreign
}

struct ResolveGraph {
    id_to_name: BTreeMap<String, String>,
    ws_set: BTreeSet<String>,
    edges: BTreeMap<String, Vec<String>>,
}

fn parse_resolve_graph(metadata_json: &str) -> Result<ResolveGraph, String> {
    let doc = Json::parse(metadata_json).map_err(|e| format!("cargo metadata: {e}"))?;
    let Some(Json::Arr(pkgs)) = doc.get("packages") else {
        return Err("cargo metadata: missing packages array".to_owned());
    };
    let Some(Json::Arr(ws_members)) = doc.get("workspace_members") else {
        return Err("cargo metadata: missing workspace_members array".to_owned());
    };
    let ws_set: BTreeSet<String> = ws_members
        .iter()
        .filter_map(|v| match v {
            Json::Str(s) => Some(s.clone()),
            _ => None,
        })
        .collect();
    let mut id_to_name = BTreeMap::new();
    for p in pkgs {
        let (Some(Json::Str(id)), Some(Json::Str(name))) = (p.get("id"), p.get("name")) else {
            return Err("cargo metadata: package missing id or name".to_owned());
        };
        id_to_name.insert(id.clone(), name.clone());
    }
    let Some(resolve) = doc.get("resolve") else {
        return Err("cargo metadata: missing resolve section".to_owned());
    };
    let Some(Json::Arr(nodes)) = resolve.get("nodes") else {
        return Err("cargo metadata: missing resolve.nodes".to_owned());
    };
    let mut edges: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for node in nodes {
        let Some(Json::Str(id)) = node.get("id") else {
            return Err("cargo metadata: resolve node missing id".to_owned());
        };
        let mut deps = Vec::new();
        if let Some(Json::Arr(ds)) = node.get("deps") {
            for d in ds {
                let Some(Json::Str(pkg_id)) = d.get("pkg") else { continue };
                let non_dev = match d.get("dep_kinds") {
                    Some(Json::Arr(ks)) if !ks.is_empty() => ks.iter().any(|k| {
                        !matches!(k.get("kind"), Some(Json::Str(kind)) if kind == "dev")
                    }),
                    _ => true,
                };
                if non_dev {
                    deps.push(pkg_id.clone());
                }
            }
        }
        edges.insert(id.clone(), deps);
    }
    Ok(ResolveGraph { id_to_name, ws_set, edges })
}

fn reaches_sealer(
    start_id: &str,
    id_to_name: &BTreeMap<String, String>,
    edges: &BTreeMap<String, Vec<String>>,
) -> Option<Vec<String>> {
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    visited.insert(start_id.to_owned());
    queue.push_back((start_id.to_owned(), vec![id_to_name.get(start_id).cloned().unwrap_or_default()]));
    while let Some((curr, path)) = queue.pop_front() {
        if let Some(nexts) = edges.get(&curr) {
            for next in nexts {
                let name = id_to_name.get(next).cloned().unwrap_or_default();
                let mut next_path = path.clone();
                next_path.push(name.clone());
                if name == "fconc-sealer" {
                    return Some(next_path);
                }
                if visited.insert(next.clone()) {
                    queue.push_back((next.clone(), next_path));
                }
            }
        }
    }
    None
}

/// Texts of the sealer's own crate files checked by `check_sealer_isolation`.
pub struct SealerFiles<'a> {
    /// `crates/fconc-sealer/Cargo.toml`.
    pub cargo_toml: &'a str,
    /// `crates/fconc-sealer/src/lib.rs`.
    pub lib_rs: &'a str,
    /// `crates/fconc-sealer/src/main.rs`.
    pub main_rs: &'a str,
    /// `crates/fconc-sealer/tests/seal_battery.rs`.
    pub battery_rs: &'a str,
}

/// Runs `GATE-SEAL-01` (M0 isolation, custody, privacy, and attack-battery floor).
///
/// # Errors
/// Returns an error if `metadata_json` fails to parse.
pub fn check_sealer_isolation(
    metadata_json: &str,
    non_sealer_sources: &[(String, String)],
    sealer: &SealerFiles<'_>,
) -> Result<CheckRun, String> {
    let ResolveGraph { id_to_name, ws_set, edges } = parse_resolve_graph(metadata_json)?;
    let mut run = CheckRun::default();

    // 1. ADR-ATLAS-03: no non-sealer workspace crate reaches `fconc-sealer` in the resolved graph.
    let mut non_sealer_checked = 0usize;
    let mut sealer_present = false;
    for id in &ws_set {
        let name = id_to_name.get(id).map(String::as_str).unwrap_or("");
        if name == "fconc-sealer" {
            sealer_present = true;
            // Verify fconc-sealer has zero third-party deps across its entire transitive closure.
            for dep_name in third_party_in_closure(id, &ws_set, &id_to_name, &edges) {
                run.violations.push(violation(
                    CUSTODY,
                    format!("fconc-sealer closure links non-workspace dependency {dep_name:?} (must stay std-only)"),
                ));
            }
            continue;
        }
        non_sealer_checked += 1;
        if let Some(path) = reaches_sealer(id, &id_to_name, &edges) {
            run.violations.push(violation(
                ISOLATION,
                format!("ADR-ATLAS-03 breach: {name} reaches fconc-sealer via {}", path.join(" -> ")),
            ));
        }
    }
    if !sealer_present {
        run.violations.push(violation(CUSTODY, "fconc-sealer is missing from workspace_members".to_owned()));
    }
    run.step(
        "adr-atlas-03-graph",
        format!("{non_sealer_checked} non-sealer workspace crates verified unreachable from fconc-sealer"),
    );

    // 2. Source scan across every non-sealer workspace crate: 0 mentions of `fconc_sealer` or `fconc-sealer` crate import.
    let mut source_hits = 0usize;
    for (rel_path, content) in non_sealer_sources {
        if content.contains("fconc_sealer") {
            source_hits += 1;
            run.violations.push(violation(
                ISOLATION,
                format!("ADR-ATLAS-03 breach: non-sealer source {rel_path} references `fconc_sealer`"),
            ));
        }
    }
    run.step("non-sealer-sources", format!("{} files scanned, {source_hits} references to fconc_sealer", non_sealer_sources.len()));

    // 3. Sealer custody, privacy (`compile_fail` + redacted Debug), zero external deps, and >= 20 attacks.
    if sealer.cargo_toml.contains("asupersync") {
        run.violations.push(violation(CUSTODY, "crates/fconc-sealer/Cargo.toml references asupersync".to_owned()));
    }
    let has_compile_fail = sealer.lib_rs.contains("```compile_fail") && sealer.lib_rs.contains("sealer_secret");
    if !has_compile_fail {
        run.violations.push(violation(CUSTODY, "fconc-sealer/src/lib.rs lacks compile_fail secret-privacy doctest".to_owned()));
    }
    let has_redacted_debug = sealer.lib_rs.contains("impl fmt::Debug for SealerConfig")
        && sealer.lib_rs.contains("impl fmt::Debug for SealerEngine")
        && sealer.lib_rs.contains("[REDACTED]");
    if !has_redacted_debug {
        run.violations.push(violation(CUSTODY, "fconc-sealer/src/lib.rs lacks redacted Debug impls for SealerConfig and SealerEngine".to_owned()));
    }
    let perm_checks = sealer.lib_rs.matches("0o077").count();
    let lib_symlink_meta = sealer.lib_rs.matches("symlink_metadata").count();
    let dir_call = sealer.main_rs.find("verify_secret_dir_permissions(");
    let file_call = sealer.main_rs.find("verify_secret_file_permissions(");
    let earliest_read = sealer
        .main_rs
        .find("fs::read(")
        .into_iter()
        .chain(sealer.main_rs.find("File::open("))
        .min();
    let checked_before_read = matches!((dir_call, file_call, earliest_read), (Some(d), Some(f), Some(r)) if d < r && f < r);
    if perm_checks < 2 || lib_symlink_meta < 2 || !checked_before_read {
        run.violations.push(violation(
            CUSTODY,
            format!(
                "fconc-sealer must enforce 0o077 via symlink_metadata on dir and key file before any secret read (perm_checks={perm_checks}, lib_symlink_meta={lib_symlink_meta}, checked_before_read={checked_before_read})"
            ),
        ));
    }
    let has_battery_test = sealer.battery_rs.contains("#[test]");
    let exercises_ipc_and_codes = sealer.battery_rs.contains("send_request(")
        && ["601", "618", "625", "627", "222", "175"].iter().all(|c| sealer.battery_rs.contains(c));
    let attacks_counted = count_numbered_attacks(sealer.battery_rs);
    if !has_battery_test || !exercises_ipc_and_codes || attacks_counted < MIN_ATTACK_COUNT {
        run.violations.push(violation(
            CUSTODY,
            format!(
                "fconc-sealer/tests/seal_battery.rs has {attacks_counted} numbered attacks (has_test={has_battery_test}, ipc_and_codes={exercises_ipc_and_codes}); GATE-SEAL-01 requires >= {MIN_ATTACK_COUNT}"
            ),
        ));
    }
    run.step(
        "sealer-custody-and-battery",
        format!(
            "compile_fail={has_compile_fail}, redacted_debug={has_redacted_debug}, perm_checks={perm_checks}, checked_before_read={checked_before_read}, attacks={attacks_counted}>={MIN_ATTACK_COUNT}"
        ),
    );
    run.arith.push((
        "sealer_isolation".to_owned(),
        format!(
            "non-sealer crates isolated: {non_sealer_checked}; non-sealer source refs: {source_hits}; custody perm_checks: {perm_checks} (before_read={checked_before_read}); compile_fail: {has_compile_fail}; numbered attacks: {attacks_counted} (min {MIN_ATTACK_COUNT}); violations: {}; pass rule: 0 violations (separate OS-user UID provisioning is host-verified; M1 FX-NONINT-01/VoiLedger deferred to BD-064)",
            run.violations.len()
        ),
    ));
    Ok(run)
}
