//! GATE-OT-01, M0 leg (plan §28.7; INV-OT-1, INV-OT-2). `check-ot-verbs` runs parts (a) and (c):
//! - **(a)** every verb row with a reach at or below L2, or an unknown reach, uses conduit `None` or `Human`
//!   (INV-OT-1), and every row agrees with its action class;
//! - **(c)** every compiled route (`fconc_wire::verbs::ALL`) has a registry row, and no row or action class can
//!   run in the Real world.
//!
//! `check-ot-crates` runs part (b): no package in `Cargo.lock` carries an OT protocol name (INV-OT-2). It also
//! scans fconc-* non-test sources for network APIs.
//!
//! `check-ot-egress` runs part (c)'s sandbox proof: every example in `registries/verbs.toml` runs on the real `fconc`
//! under `tools/no_network.py`, where the kernel ends a program that opens a network socket. None may be ended. First
//! the sandbox itself is tried on programs that do open one. It needs Linux.

use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::ledger_gate::Scratch;
use crate::qty_gate::production_lines;
use crate::toml::{self, Value, get};

use super::{CheckRun, violation};

const REACH: (&str, &str, i32) = ("GATE-OT-01", "ReachConduitViolation", 8);
const ROW: (&str, &str, i32) = ("GATE-OT-01", "OtRegistryRowInvalid", 8);
const REAL: (&str, &str, i32) = ("GATE-OT-01", "RealHandlerReachable", 8);
const CRATE: (&str, &str, i32) = ("GATE-OT-01", "OtCrateInClosure", 8);
const NET: (&str, &str, i32) = ("GATE-OT-01", "NetworkApiInSource", 8);
const REACHED: (&str, &str, i32) = ("GATE-OT-01", "NetworkSocketOpened", 8);
const LEAKS: (&str, &str, i32) = ("GATE-OT-01", "SandboxDoesNotHold", 8);
const UNPROVED: (&str, &str, i32) = ("GATE-OT-01", "ExampleNotRun", 8);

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
            "{uses} network API uses in {scanned} fconc-* non-test sources; pass rule: 0. check-ot-egress runs the commands without a network"
        ),
    ));
    run
}

/// The sandbox, from the workspace's root.
pub const SANDBOX: &str = "tools/no_network.py";
/// The signal that ends a program at a forbidden call (SIGSYS on Linux).
pub const ENDED_BY_FILTER: i32 = 31;
const WRITES_A_STORE: &str = "./forecast-cell";
const READS_A_STORE: &str = "./toy-ledger";
/// Where the examples put a backup of that store, and the store that they make from it.
const BACKUPS: &str = "./ledger-backups";
const RESTORED: &str = "./restored-ledger";

/// How a program ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// By itself, with this code.
    Exit(i32),
    /// By this signal.
    Signal(i32),
}

/// One program that was run, with what it printed on stderr.
#[derive(Clone, Debug)]
pub struct Ran {
    /// What it was.
    pub what: String,
    /// Every ending that is right.
    pub expected: Vec<Ended>,
    /// How it ended.
    pub ended: Ended,
    /// The end of its stderr.
    pub said: String,
}

fn ran(what: &str, expected: Vec<Ended>, command: &mut Command) -> Result<Ran, String> {
    use std::os::unix::process::ExitStatusExt;
    let out = command.output().map_err(|e| format!("{what}: {e}"))?;
    let ended = match (out.status.code(), out.status.signal()) {
        (Some(code), _) => Ended::Exit(code),
        (None, signal) => Ended::Signal(signal.unwrap_or(0)),
    };
    let said = String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("").to_owned();
    Ok(Ran { what: what.to_owned(), expected, ended, said })
}

/// Tries the sandbox on programs that open a socket.
///
/// # Errors
///
/// When Python cannot start.
pub fn try_sandbox(root: &Path) -> Result<Vec<Ran>, String> {
    let open = |family: &str| format!("import socket; socket.socket(socket.{family})");
    let parent = format!(
        "import subprocess, sys; sys.exit(subprocess.run([sys.executable, '-I', '-c', '{}']).returncode != -{ENDED_BY_FILTER})",
        open("AF_INET")
    );
    let (fine, ended) = (Ended::Exit(0), Ended::Signal(ENDED_BY_FILTER));
    [
        ("an internet socket without the sandbox", false, open("AF_INET"), fine),
        ("an internet socket", true, open("AF_INET"), ended),
        ("an IPv6 socket", true, open("AF_INET6"), ended),
        ("an internet socket in a program that the program starts", true, parent, fine),
        ("a local socket", true, open("AF_UNIX"), fine),
    ]
    .into_iter()
    .map(|(what, inside, code, expected)| {
        let mut command = Command::new("python3");
        if inside {
            command.arg("-I").arg(root.join(SANDBOX)).arg("python3");
        }
        ran(what, vec![expected], command.args(["-I", "-c", &code]))
    })
    .collect()
}

/// The words of a registry example: no shell runs it, and single quotes keep a word together.
pub(crate) fn words(example: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    for (n, part) in example.split('\'').enumerate() {
        if n % 2 == 1 {
            out.last_mut().expect("never empty").push_str(part);
            continue;
        }
        for (k, piece) in part.split(char::is_whitespace).enumerate() {
            if k > 0 {
                out.push(String::new());
            }
            out.last_mut().expect("never empty").push_str(piece);
        }
    }
    out.retain(|word| !word.is_empty());
    out
}

/// The restore example with the checkpoint of the one backup in the folder, since the registry's is of another store.
fn of_the_backup(backups: &Path, line: &str) -> String {
    match (fconc_ledger::archive::held(backups).as_deref(), line.split_once(" --cell ")) {
        (Ok([one]), Some((start, _))) => {
            format!("{start} --cell {} --seq {} --last {} --root {}", one.cell, one.seq, one.last, one.root)
        }
        _ => line.to_owned(),
    }
}

/// Runs every example of the compiled registry on `fconc` in the sandbox. They run in a new folder that links to the
/// workspace's files, so a store that one of them makes does not land in the workspace.
///
/// # Errors
///
/// When the folder cannot be made or a program cannot start.
pub fn run_examples(root: &Path, fconc: &Path) -> Result<Vec<Ran>, String> {
    let scratch = Scratch::new()?;
    let link = |from: &Path, to: &Path| {
        std::os::unix::fs::symlink(from, to).map_err(|e| format!("{}: {e}", to.display()))
    };
    for entry in std::fs::read_dir(root).map_err(|e| format!("{}: {e}", root.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        // Not a store or a backup that somebody made here by hand: the examples would write to it.
        if ![WRITES_A_STORE, READS_A_STORE, BACKUPS, RESTORED].iter().any(|made| made[2..] == *entry.file_name()) {
            link(&entry.path(), &scratch.0.join(entry.file_name()))?;
        }
    }
    let backups = scratch.0.join(BACKUPS);
    std::fs::create_dir(&backups).map_err(|e| format!("{}: {e}", backups.display()))?;
    let one = |example: &str, exits: &[u8]| {
        let mut command = Command::new("python3");
        command.arg("-I").arg(root.join(SANDBOX)).arg(fconc).args(words(example).get(1..).unwrap_or_default());
        // Exit 2 means that the program could not read its own example.
        let expected = exits.iter().filter(|exit| **exit != 2).map(|exit| Ended::Exit(i32::from(*exit))).collect();
        ran(example, expected, command.current_dir(&scratch.0))
    };
    let examples: Vec<(&str, &[u8])> = fconc_wire::verbs::ALL
        .iter()
        .map(|verb| verb.spec())
        .flat_map(|spec| spec.examples.iter().map(|example| (*example, spec.exits)))
        .collect();
    // The commands on a ledger get the store that the import makes, one after the other: they lock it.
    let (stores, rest): (Vec<_>, Vec<_>) = examples
        .into_iter()
        .partition(|(line, _)| [WRITES_A_STORE, READS_A_STORE, BACKUPS].iter().any(|store| line.contains(store)));
    let (makes, reads): (Vec<_>, Vec<_>) = stores.into_iter().partition(|(line, _)| line.contains(WRITES_A_STORE));
    let mut out = makes.iter().map(|(line, exits)| one(line, exits)).collect::<Result<Vec<_>, _>>()?;
    link(&scratch.0.join(WRITES_A_STORE), &scratch.0.join(READS_A_STORE))?;
    for (line, exits) in reads {
        // These two have to succeed, or the code that writes a backup and builds a store was not reached.
        let exits: &[u8] = if line.contains(BACKUPS) { &[0] } else { exits };
        let line = if line.contains(RESTORED) { of_the_backup(&backups, line) } else { line.to_owned() };
        out.push(one(&line, exits)?);
    }
    let next = AtomicUsize::new(0);
    let work = || {
        let mut mine = Vec::new();
        while let Some((line, exits)) = rest.get(next.fetch_add(1, Ordering::Relaxed)) {
            mine.push(one(line, exits)?);
        }
        Ok::<_, String>(mine)
    };
    let parts: Vec<Result<Vec<Ran>, String>> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..4).map(|_| scope.spawn(work)).collect();
        threads.into_iter().map(|thread| thread.join().unwrap_or_else(|_| Err("a thread failed".to_owned()))).collect()
    });
    for part in parts {
        out.extend(part?);
    }
    Ok(out)
}

/// Part (c)'s sandbox proof, over the trials of the sandbox and the examples that ran in it.
#[must_use]
pub fn check_ot_egress(trials: &[Ran], examples: &[Ran]) -> CheckRun {
    let mut run = CheckRun::default();
    let wrong = |ran: &Ran| !ran.expected.contains(&ran.ended);
    let detail = |ran: &Ran| format!("{}: {:?}, not {:?}: {}", ran.what, ran.ended, ran.expected, ran.said);
    let leaks: Vec<_> = trials.iter().filter(|ran| wrong(ran)).collect();
    let (opened, other): (Vec<_>, Vec<_>) =
        examples.iter().filter(|ran| wrong(ran)).partition(|ran| ran.ended == Ended::Signal(ENDED_BY_FILTER));
    run.step("sandbox", format!("{} programs that open a socket", trials.len()));
    run.step("examples", format!("{} examples of the registry, on fconc in the sandbox", examples.len()));
    run.arith.push((
        "sandbox".to_owned(),
        format!(
            "{} programs that open a socket, one of them outside the sandbox: ended wrongly {}; pass rule: at least one, 0",
            trials.len(),
            leaks.len()
        ),
    ));
    run.arith.push((
        "without a network".to_owned(),
        format!(
            "{} examples of the registry ran on fconc where the kernel ends a program that opens a network socket: ended by it {}, ended otherwise than their registry row allows {}; pass rule: at least one, 0, 0",
            examples.len(),
            opened.len(),
            other.len()
        ),
    ));
    if trials.is_empty() || examples.is_empty() {
        run.violations.push(violation(UNPROVED, "nothing was run".to_owned()));
    }
    for (kind, rans) in [(LEAKS, leaks), (REACHED, opened), (UNPROVED, other)] {
        for ran in rans {
            run.violations.push(violation(kind, detail(ran)));
        }
    }
    run
}
