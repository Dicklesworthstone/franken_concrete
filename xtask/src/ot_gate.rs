//! GATE-OT-01, M0 leg (plan §28.7; INV-OT-1, INV-OT-2). `check-ot-verbs` runs parts (a) and (c):
//! - **(a)** every verb row with a reach at or below L2, or an unknown reach, uses conduit `None` or `Human`
//!   (INV-OT-1), and every row agrees with its action class;
//! - **(c)** every compiled route (`fconc_wire::verbs::ALL`) has a registry row, and no row or action class can
//!   run in the Real world.
//!
//! `check-ot-crates` runs part (b): no package in `Cargo.lock` carries an OT protocol name (INV-OT-2). It also
//! scans fconc-* non-test sources for network APIs. That scan is a static stand-in for part (c)'s sandbox proof
//! that egress is unreachable, which is not run here.

use crate::qty_gate::production_lines;
use crate::toml::{self, Value, get};

use super::{CheckRun, violation};

const REACH: (&str, &str, i32) = ("GATE-OT-01", "ReachConduitViolation", 8);
const ROW: (&str, &str, i32) = ("GATE-OT-01", "OtRegistryRowInvalid", 8);
const REAL: (&str, &str, i32) = ("GATE-OT-01", "RealHandlerReachable", 8);
const CRATE: (&str, &str, i32) = ("GATE-OT-01", "OtCrateInClosure", 8);
const NET: (&str, &str, i32) = ("GATE-OT-01", "NetworkApiInSource", 8);

/// `OtLevel` values INV-OT-1 restricts: at or below L2, or unknown. The registry's `"None"` (no verified reach)
/// is read as unknown, so it fails closed; a row escapes the restriction only by naming `NoReach`, L3 or L4.
pub const RESTRICTED_REACH: [&str; 5] = ["L0Field", "L1Control", "L2Supervisory", "Unknown", "None"];
/// `OtLevel` values INV-OT-1 does not restrict.
pub const FREE_REACH: [&str; 3] = ["L3Operations", "L4Business", "NoReach"];
/// `Conduit` variants (plan §28.5); a registry value is a variant name, optionally followed by `:` and detail.
pub const CONDUITS: [&str; 5] = ["None", "Human", "Incumbent", "FaDraft", "SimHarness"];
/// `WorldKind` values (plan §8).
pub const WORLDS: [&str; 4] = ["Sim", "Replay", "Shadow", "Real"];
/// OT protocol names. A package matches when one appears in its name with `-` and `_` removed. This is a name list,
/// not a protocol detector: a crate that speaks an OT protocol under another name escapes it.
pub const OT_NAMES: [&str; 15] = [
    "modbus", "opcua", "dnp3", "bacnet", "ethercat", "profinet", "profibus", "iec61850", "iec60870", "iec104",
    "s7comm", "snap7", "canopen", "ethernetip", "sparkplug",
];
/// Network APIs the static egress scan names.
pub const NET_APIS: [&str; 8] = [
    "std::net", "TcpStream", "TcpListener", "UdpSocket", "UnixStream", "UnixListener", "UnixDatagram", "ToSocketAddrs",
];

/// The files that may name `UnixStream` or `UnixListener`: the sealer's own socket (plan §27.8 puts the sealer in a
/// separate process, reached over a local socket) and `fconc doctor`, which asks the sealer there. Internet APIs stay
/// forbidden in these files too.
pub const LOCAL_IPC_FILES: [&str; 4] = [
    "crates/fconc-sealer/src/ipc.rs", "crates/fconc-sealer/src/ipc/durable.rs", "crates/fconc-sealer/src/main.rs",
    "crates/fconc-cli/src/app/doctor.rs",
];

fn s<'a>(keys: &'a [(String, Value)], key: &str) -> Option<&'a str> {
    match get(keys, key) {
        Some(Value::Str(v)) => Some(v),
        _ => None,
    }
}

fn arr<'a>(keys: &'a [(String, Value)], key: &str) -> Option<&'a [String]> {
    match get(keys, key) {
        Some(Value::Arr(v)) => Some(v),
        _ => None,
    }
}

fn conduit_variant(conduit: &str) -> &str {
    conduit.split([':', '{', ' ']).next().unwrap_or_default()
}

fn tally(values: &[String]) -> String {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for v in values {
        match counts.iter_mut().find(|(k, _)| *k == v) {
            Some((_, n)) => *n += 1,
            None => counts.push((v, 1)),
        }
    }
    counts.iter().map(|(k, n)| format!("{k} x{n}")).collect::<Vec<_>>().join(", ")
}

/// Parts (a) and (c) over the verb registry, the action-class registry and the compiled route names.
///
/// # Errors
/// Either registry is outside the TOML subset.
pub fn check_ot_verbs(verbs: &str, classes: &str, compiled: &[&str]) -> Result<CheckRun, String> {
    let verbs = toml::parse(verbs).map_err(|e| format!("registries/verbs.toml: {e}"))?;
    let classes = toml::parse(classes).map_err(|e| format!("registries/action_classes.toml: {e}"))?;
    let mut run = CheckRun::default();
    let mut class_rows = Vec::new();
    let mut real = 0;
    for (_, keys) in classes.tables.iter().filter(|(t, _)| t == "action_class") {
        let (Some(name), Some(worlds), Some(conduit)) = (s(keys, "name"), arr(keys, "worlds"), s(keys, "conduit")) else {
            run.violations.push(violation(ROW, "an action class lacks name, worlds or conduit".to_owned()));
            continue;
        };
        if worlds.iter().any(|w| w == "Real") {
            real += 1;
            run.violations.push(violation(REAL, format!("action class {name} lists the Real world")));
        }
        class_rows.push((name, worlds, conduit));
    }
    let (mut reaches, mut conduits, mut worlds_seen, mut names, mut inv) = (vec![], vec![], vec![], vec![], 0);
    let rows: Vec<_> = verbs.tables.iter().filter(|(t, _)| t == "verb").map(|(_, k)| k).collect();
    for keys in &rows {
        let name = s(keys, "name").unwrap_or("<unnamed>");
        let fields = (s(keys, "action_class"), arr(keys, "worlds"), s(keys, "conduit"), s(keys, "ot_reach_min_verified"));
        let (Some(class), Some(worlds), Some(conduit), Some(reach)) = fields else {
            run.violations.push(violation(
                ROW,
                format!("verb {name} lacks action_class, worlds, conduit or ot_reach_min_verified"),
            ));
            continue;
        };
        names.push(name);
        reaches.push(reach.to_owned());
        conduits.push(conduit.to_owned());
        worlds_seen.extend(worlds.iter().cloned());
        let variant = conduit_variant(conduit);
        if !RESTRICTED_REACH.contains(&reach) && !FREE_REACH.contains(&reach) {
            run.violations.push(violation(ROW, format!("verb {name}: reach {reach:?} is not an OtLevel")));
        }
        if !CONDUITS.contains(&variant) {
            run.violations.push(violation(ROW, format!("verb {name}: conduit {conduit:?} is not a Conduit variant")));
        }
        if !FREE_REACH.contains(&reach) && !matches!(variant, "None" | "Human") {
            inv += 1;
            run.violations.push(violation(
                REACH,
                format!("verb {name}: reach {reach} with conduit {conduit} (INV-OT-1 allows only None or Human)"),
            ));
        }
        for w in worlds.iter().filter(|w| !WORLDS.contains(&w.as_str())) {
            run.violations.push(violation(ROW, format!("verb {name}: world {w:?} is not a WorldKind")));
        }
        if worlds.iter().any(|w| w == "Real") {
            real += 1;
            run.violations.push(violation(REAL, format!("verb {name} lists the Real world")));
        }
        match class_rows.iter().find(|(n, _, _)| *n == class) {
            None => run.violations.push(violation(ROW, format!("verb {name}: action class {class} has no row"))),
            Some((_, cw, cc)) => {
                if *cc != conduit {
                    run.violations.push(violation(
                        ROW,
                        format!("verb {name}: conduit {conduit} differs from action class {class}'s {cc}"),
                    ));
                }
                for w in worlds.iter().filter(|w| !cw.contains(w)) {
                    run.violations.push(violation(
                        ROW,
                        format!("verb {name}: world {w} is not among action class {class}'s worlds"),
                    ));
                }
            }
        }
    }
    let unrouted: Vec<&&str> = compiled.iter().filter(|c| !names.contains(c)).collect();
    for c in &unrouted {
        run.violations.push(violation(REAL, format!("compiled route {c:?} has no registry row, so its worlds are undeclared")));
    }
    run.step("rows", format!("{} verb rows, {} action classes", rows.len(), class_rows.len()));
    run.arith.push((
        "INV-OT-1".to_owned(),
        format!(
            "{} verb rows and {} action classes; {inv} pair a reach at or below L2, or unknown, with a conduit other than None or Human; pass rule: 0",
            rows.len(),
            class_rows.len()
        ),
    ));
    run.arith.push((
        "declared".to_owned(),
        format!(
            "reach: {} (\"None\" is read as unknown, so INV-OT-1 applies); conduits: {}",
            tally(&reaches),
            tally(&conduits)
        ),
    ));
    run.arith.push((
        "routes".to_owned(),
        format!(
            "{} of {} compiled routes (fconc_wire::verbs::ALL) have a registry row; worlds declared: {}; {real} rows or action classes list Real; pass rule: all and 0",
            compiled.len() - unrouted.len(),
            compiled.len(),
            tally(&worlds_seen)
        ),
    ));
    Ok(run)
}

/// The package names in a `Cargo.lock`.
#[must_use]
pub fn lock_packages(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut in_package = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_package = line == "[[package]]";
        } else if in_package && let Some(name) = line.strip_prefix("name = \"").and_then(|r| r.strip_suffix('"')) {
            names.push(name.to_owned());
        }
    }
    names
}

/// Part (b) over `Cargo.lock`, and the static network-API scan over `(path, text)` sources (only paths under a
/// `src/` directory count; comment lines and lines after a file's first `#[cfg(test)]` are skipped).
#[must_use]
pub fn check_ot_crates(lock: &str, files: &[(String, String)]) -> CheckRun {
    let mut run = CheckRun::default();
    let packages = lock_packages(lock);
    let mut matched = 0;
    for p in &packages {
        let bare: String = p.chars().filter(|c| *c != '-' && *c != '_').collect::<String>().to_ascii_lowercase();
        if let Some(n) = OT_NAMES.iter().find(|n| bare.contains(**n)) {
            matched += 1;
            run.violations.push(violation(CRATE, format!("Cargo.lock: package {p} carries the OT protocol name {n} (INV-OT-2)")));
        }
    }
    let mut scanned = 0;
    let mut uses = 0;
    for (path, text) in files.iter().filter(|(p, _)| p.contains("/src/")) {
        scanned += 1;
        let allow_local_unix_ipc = LOCAL_IPC_FILES.contains(&path.as_str());
        for (n, line) in production_lines(text) {
            if let Some(api) = NET_APIS.iter().find(|a| {
                !(allow_local_unix_ipc && (**a == "UnixStream" || **a == "UnixListener")) && line.contains(**a)
            }) {
                uses += 1;
                run.violations.push(violation(NET, format!("{path}:{n}: `{api}` (a network API in production code)")));
            }
        }
    }
    run.step("closure", format!("{} packages in Cargo.lock", packages.len()));
    run.arith.push((
        "closure".to_owned(),
        format!(
            "{} packages in Cargo.lock ({}); {matched} carry one of {} OT protocol names; pass rule: 0",
            packages.len(),
            packages.join(", "),
            OT_NAMES.len()
        ),
    ));
    run.arith.push((
        "egress".to_owned(),
        format!(
            "{uses} network API uses in {scanned} fconc-* non-test sources; pass rule: 0. This is a static stand-in: the sandbox proof that egress is unreachable (part c) is not run"
        ),
    ));
    run
}
