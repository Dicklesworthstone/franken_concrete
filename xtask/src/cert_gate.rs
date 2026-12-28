//! GATE-LEDGER-01's certificates (plan §12.4–§12.5; INV-LEDGER-3). `check-certificates` runs the real `fconc`:
//!
//! - The registered certificates (`fixtures/certificates/registered.jsonl`, at least 100 different commands) are stored
//!   in a ledger. `fconc ledger backup` copies it, the ledger is deleted, and `fconc ledger restore` makes another one
//!   from the backup (FX-RESTORE-01). It must have the same checkpoint and the same bytes.
//! - Every certificate read from that restored ledger is replayed. The program has to give the very bytes that the
//!   certificate was made from.
//! - Every example in `registries/verbs.toml` whose command can have a certificate gets one and is replayed by a second
//!   process, so a new command cannot stay outside. The commands that can have none are named in `LEFT_OUT`.
//! - Planted breaks are refused: another answer (221), an edited certificate and a changed file (222), a promise that
//!   floating point is exact (220), no numeric profile (241), a restore of another checkpoint (239) and one from a
//!   damaged backup (222).
//! - Only `twin bounds` reaches a kernel with floating point, so the other commands may promise `Exact`.
//!
//! The first 100 certificates were made by `reference/certificate.py` from answers that the program gave on a worker at
//! e9743d0. When an answer changes on purpose, its new certificate is in the file that this check leaves beside the
//! records; put it in by hand and say why in the commit.
//!
//! It replays on the machine it runs on. The plan's second machine type needs a run there.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use fconc_core::blake3::hash_bytes;
use fconc_core::det::ToolchainPin;
use fconc_core::gaterec::json::Json;
use fconc_core::numprof::DeterminismClass;
use fconc_ledger::certificate::{Answer, Certificate, CertificateError, profile, reference};
use fconc_ledger::durable::DurableJournal;
use fconc_ledger::journal::{CellId, Principal, Stream, WorldKind};
use fconc_wire::verbs::{ALL, Verb};

use super::ledger_gate::Scratch;
use super::ot_gate::words;
use super::qty_gate::production_lines;
use super::{CheckRun, violation};

const REPLAY: (&str, &str, i32) = ("GATE-LEDGER-01", "CertificateDoesNotReplay", 8);
const FEW: (&str, &str, i32) = ("GATE-LEDGER-01", "TooFewCertificates", 8);
const NONE: (&str, &str, i32) = ("GATE-LEDGER-01", "CommandWithoutCertificate", 8);
const RESTORE: (&str, &str, i32) = ("GATE-LEDGER-01", "RestoredLedgerDiffers", 8);
const PLANT: (&str, &str, i32) = ("GATE-LEDGER-01", "PlantedBreakAccepted", 8);
const FLOAT: (&str, &str, i32) = ("GATE-LEDGER-01", "FloatBehindAnExactPromise", 8);

/// The registered certificates, one per line.
pub const REGISTERED: &str = "fixtures/certificates/registered.jsonl";
/// What this check reads besides the sources of the `fconc-*` crates and the commands' own files.
pub const SOURCES: [&str; 2] = [REGISTERED, "registries/verbs.toml"];
/// The pass rule's number of registered certificates.
pub const LEAST: usize = 100;
/// How many breaks are planted.
const PLANTS: usize = 7;
/// The commands that can have no certificate: they are about certificates or about this machine, talk over standard
/// input, read a whole folder, or write.
pub const LEFT_OUT: [&str; 15] = [
    "certify",
    "replay",
    "doctor",
    "gym env",
    "ledger verify",
    "ledger restore-verify",
    "ledger anchor",
    "ledger recover",
    "ledger recover-apply",
    "ledger backup",
    "ledger restore",
    "forecast import-preledger",
    "forecast register",
    "forecast results",
    "mirror verify",
];
/// How production code names the kernels with floating point (GATE-QTY-EXACT-01's `KERNELS`). `capest` calls `twin`, and
/// of `numprof` only these four functions calculate.
const KERNELS: [&str; 9] = [
    "fconc_core::twin",
    "fconc_core::identity",
    "fconc_core::capest",
    "stats::",
    "LogScoreRule",
    "canonicalize_float",
    "sum_sequential",
    "sum_pairwise",
    "decide_threshold",
];
/// The same modules in a group: `use fconc_core::{twin, units}`.
const GROUPED: [&str; 3] = ["twin", "identity", "capest"];
/// The one name from such a module that may stand anywhere, imported alone: the digest of a disclosure, with which nothing
/// is calculated. Every claim carries it.
const DIGEST: &str = "use fconc_core::identity::ClusterId;";
/// The files that may: the one command whose promise is weaker, and the ledger's score, which no command uses.
const KERNEL_USERS: [&str; 3] = [
    "crates/fconc-cli/src/app/twin.rs",
    "crates/fconc-ledger/src/log_score.rs",
    "crates/fconc-ledger/src/forecast_registry.rs",
];

/// One certificate that was replayed.
#[derive(Clone, Debug)]
pub struct Replayed {
    /// Its command.
    pub command: String,
    /// The machine type that gave the certified answer.
    pub certified_on: String,
    /// Whether the same build replayed it.
    pub same_program: bool,
    /// Why the replay does not count.
    pub wrong: Option<String>,
}

/// Everything that the program said.
#[derive(Clone, Debug, Default)]
pub struct Found {
    /// How many registered certificates were stored in a ledger and backed up.
    pub stored: usize,
    /// How the ledger that was restored from the backup differs from the first.
    pub restored_wrong: Option<String>,
    /// The registered certificates, as the restored ledger holds them.
    pub registered: Vec<Replayed>,
    /// The program's own certificates of the registry's examples.
    pub examples: Vec<Replayed>,
    /// Examples whose command is refused, as their registry row allows: there is no answer to certify.
    pub refused: usize,
    /// Examples of `LEFT_OUT` that were refused a certificate.
    pub left_out: usize,
    /// Planted breaks: what, the refusal that is right, and the one that came.
    pub plants: Vec<(String, u16, Option<u16>)>,
    /// The program's own certificates, one per line, to register from.
    pub fresh: String,
}

/// One answer of `fconc`.
struct Said {
    exit: i32,
    json: Json,
}

impl Said {
    fn refusal(&self) -> Option<u16> {
        match self.json.get("refusal")?.get("code")? {
            Json::Str(code) => code.strip_prefix("FCONC-REF-")?.parse().ok(),
            _ => None,
        }
    }
    fn data(&self, name: &str) -> Option<&Json> {
        self.json.get("data")?.get(name)
    }
    fn error(&self) -> String {
        match self.data("error") {
            Some(Json::Str(error)) => format!("exit {}: {error}", self.exit),
            _ => format!("exit {} without an error", self.exit),
        }
    }
}

fn fconc(program: &Path, folder: &Path, args: &[String]) -> Result<Said, String> {
    let shown = || format!("fconc {}", args.join(" "));
    let out = Command::new(program).current_dir(folder).args(args).output().map_err(|e| format!("{}: {e}", shown()))?;
    let json = Json::parse(String::from_utf8_lossy(&out.stdout).trim()).map_err(|e| format!("{}: {e}", shown()))?;
    Ok(Said { exit: out.status.code().unwrap_or(-1), json })
}

/// Does `work` on every item, four at a time, and keeps their order.
fn four<T: Sync, R: Send>(items: &[T], work: impl Fn(usize, &T) -> Result<R, String> + Sync) -> Result<Vec<R>, String> {
    let next = AtomicUsize::new(0);
    let some = || {
        let mut mine = Vec::new();
        loop {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(at) else { return Ok::<_, String>(mine) };
            mine.push((at, work(at, item)?));
        }
    };
    let parts: Vec<_> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..4).map(|_| scope.spawn(some)).collect();
        threads.into_iter().map(|thread| thread.join().unwrap_or_else(|_| Err("a thread failed".to_owned()))).collect()
    });
    let mut all = Vec::new();
    for part in parts {
        all.extend(part?);
    }
    all.sort_by_key(|(at, _)| *at);
    Ok(all.into_iter().map(|(_, done)| done).collect())
}

fn command(certificate: &Json) -> String {
    let Some(Json::Arr(words)) = certificate.get("command") else { return "(no command)".to_owned() };
    let words = words.iter().map(|word| if let Json::Str(word) = word { word.as_str() } else { "?" });
    words.collect::<Vec<_>>().join(" ")
}

/// `fconc replay` on the text of one certificate.
fn replay(program: &Path, folder: &Path, scratch: &Path, name: &str, text: &str) -> Result<Said, String> {
    let path = scratch.join(name);
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    let path = path.to_str().ok_or("the scratch folder's name is not UTF-8")?.to_owned();
    fconc(program, folder, &["replay".to_owned(), "--certificate".to_owned(), path])
}

/// Replays one certificate and compares what comes back with what it says.
fn replayed(program: &Path, root: &Path, scratch: &Path, name: &str, text: &str) -> Result<Replayed, String> {
    let certificate = Json::parse(text).map_err(|e| format!("{REGISTERED}: {e}"))?;
    let said = replay(program, root, scratch, name, text)?;
    let same = said.data("same_answer") == Some(&Json::Bool(true))
        && said.data("certificate") == certificate.get("certificate")
        && said.data("answer_root") == certificate.get("answer").and_then(|answer| answer.get("root"));
    Ok(Replayed {
        command: command(&certificate),
        certified_on: match said.data("certified_on") {
            Some(Json::Str(target)) => target.clone(),
            _ => "unknown".to_owned(),
        },
        same_program: said.data("same_program") == Some(&Json::Bool(true)),
        wrong: match (said.exit, same) {
            (0, true) => None,
            (0, false) => Some("the replay reports another certificate or answer".to_owned()),
            _ => Some(said.error()),
        },
    })
}

/// What an example of the registry gave.
enum Example {
    Certified(String, Replayed),
    Refused,
    LeftOut,
    Wrong(Replayed),
}

fn example(program: &Path, root: &Path, scratch: &Path, name: &str, verb: Verb, line: &str) -> Result<Example, String> {
    let spec = verb.spec();
    let mut args = words(line);
    let Some(first) = args.first_mut() else { return Err(format!("{} has an empty example", spec.name)) };
    first.clear();
    first.push_str("certify");
    // `fconc` alone means `fconc triage`; `certify` wants the name.
    if args.len() == 1 {
        args.extend(spec.name.split(' ').map(str::to_owned));
    }
    let said = fconc(program, root, &args)?;
    let left_out = LEFT_OUT.contains(&spec.name);
    if left_out && said.exit == 2 {
        return Ok(Example::LeftOut);
    }
    if said.exit == 0
        && !left_out
        && let Some(certificate) = said.json.get("data")
    {
        let text = certificate.encode();
        let replayed = replayed(program, root, scratch, name, &text)?;
        return Ok(Example::Certified(text, replayed));
    }
    if said.refusal().is_some_and(|code| spec.refusals.contains(&code)) && !left_out {
        return Ok(Example::Refused);
    }
    let wrong = if left_out { format!("exit {}, though it can have no certificate", said.exit) } else { said.error() };
    let nowhere = Replayed {
        command: args[1..].join(" "),
        certified_on: "nowhere".to_owned(),
        same_program: false,
        wrong: Some(wrong),
    };
    Ok(Example::Wrong(nowhere))
}

/// Breaks one certificate in every way that a replay has to notice.
fn plants(program: &Path, root: &Path, lines: &[&str]) -> Result<Vec<(String, u16, Option<u16>)>, String> {
    let scratch = Scratch::new()?;
    let here = ToolchainPin::current().target;
    let read = |line: &str| {
        let value = Json::parse(line).map_err(|e| e.to_string())?;
        let certificate = Certificate::read(&value, &here).map_err(|e: CertificateError| e.why)?;
        Ok::<_, String>((value, certificate))
    };
    let mut with_file = None;
    let mut with_floats = None;
    for line in lines {
        let (value, certificate) = read(line)?;
        if certificate.determinism == DeterminismClass::BitwisePortable {
            with_floats = Some(certificate);
        } else if with_file.is_none() && certificate.inputs.len() == 1 {
            with_file = Some((value, certificate));
        }
    }
    let (value, good) = with_file.ok_or("no registered certificate has one file")?;
    let floats = with_floats.ok_or("no registered certificate is BitwisePortable")?;

    let another = Certificate { answer: Answer { exit: 0, body: reference(b"another answer") }, ..good.clone() };
    let exact = profile(DeterminismClass::Exact, floats.profile.toolchain.clone()).map_err(|e| e.why)?;
    let raised = Certificate { determinism: DeterminismClass::Exact, profile: exact, ..floats };
    let Json::Obj(fields) = &value else { return Err("a certificate is an object".to_owned()) };
    let without = |name: &str| Json::Obj(fields.iter().filter(|(field, _)| field != name).cloned().collect()).encode();
    let edited = value.encode().replacen("\"exit\":\"0\"", "\"exit\":\"4\"", 1);

    // The same relative path in a folder of its own, where the file has one byte more.
    let path = &good.inputs[0].path;
    let changed = scratch.0.join(path);
    let folder = changed.parent().ok_or("the file is in no folder")?;
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut bytes = std::fs::read(root.join(path)).map_err(|e| format!("{path}: {e}"))?;
    bytes.push(b'\n');
    std::fs::write(&changed, bytes).map_err(|e| format!("{}: {e}", changed.display()))?;

    [
        ("another answer", 221, another.to_json().encode(), root),
        ("an edited certificate", 222, edited, root),
        ("a file with one more byte", 222, value.encode(), scratch.0.as_path()),
        ("an exact promise for floating point", 220, raised.to_json().encode(), root),
        ("no numeric profile", 241, without("numeric_profile"), root),
    ]
    .into_iter()
    .map(|(what, right, text, folder)| {
        let said = replay(program, folder, &scratch.0, "plant.json", &text)?;
        Ok((what.to_owned(), right, said.refusal()))
    })
    .collect()
}

/// The registered certificates after a backup and a restore.
struct Carried {
    /// The restored ledger's bodies, in order.
    lines: Vec<String>,
    /// What went wrong on the way.
    wrong: Option<String>,
    /// The two breaks planted here.
    plants: Vec<(String, u16, Option<u16>)>,
}

/// Stores the lines in a ledger, has `fconc` copy it, deletes it, and has another process make a ledger from the copy.
fn through_a_backup(program: &Path, root: &Path, lines: &[&str]) -> Result<Carried, String> {
    let scratch = Scratch::new()?;
    let place = |name: &str| {
        let path = scratch.0.join(name);
        path.to_str().map(str::to_owned).ok_or("the scratch folder's name is not UTF-8")
    };
    let (old, backups, new) = (place("old")?, place("backups")?, place("new")?);
    let stream = Stream { world: WorldKind::Sim, segment: hash_bytes(REGISTERED.as_bytes()) };
    let mut ledger = DurableJournal::create(&old, CellId::MIN).map_err(|e| format!("a new ledger: {e}"))?;
    for line in lines {
        let author = Principal::Service(hash_bytes(b"check-certificates"));
        ledger.append(ledger.writer(), author, stream, line.as_bytes()).map_err(|e| format!("append: {e}"))?;
    }
    // Kept here, apart from the backup.
    let kept = ledger.checkpoint().map_err(|e| format!("checkpoint: {e}"))?;
    drop(ledger);

    let ledger = |verb: &str, options: &[(&str, &str)]| {
        let mut args = vec!["ledger".to_owned(), verb.to_owned()];
        args.extend(options.iter().flat_map(|(name, value)| [format!("--{name}"), (*value).to_owned()]));
        fconc(program, root, &args)
    };
    let io = |e: std::io::Error| format!("the ledger's scratch folder: {e}");
    let failed = |what: &str, said: &Said, plants| {
        Ok(Carried { lines: Vec::new(), wrong: Some(format!("fconc ledger {what}: {}", said.error())), plants })
    };
    std::fs::create_dir(&backups).map_err(io)?;
    let said = ledger("backup", &[("store", &old), ("to", &backups)])?;
    if said.exit != 0 {
        return failed("backup", &said, Vec::new());
    }
    let Some(Json::Str(file)) = said.data("file") else { return Err("fconc ledger backup names no file".to_owned()) };
    std::fs::remove_dir_all(&old).map_err(io)?;

    let (cell, seq) = (kept.cell.to_string(), kept.seq.to_string());
    let (last, right) = (kept.last.to_hex(), kept.root.to_hex());
    let restore = |root: &str| {
        let places: [(&str, &str); 2] = [("from", &backups), ("store", &new)];
        let checkpoint: [(&str, &str); 4] = [("cell", &cell), ("seq", &seq), ("last", &last), ("root", root)];
        ledger("restore", &[places.as_slice(), &checkpoint].concat())
    };
    let another = restore(&"0".repeat(64))?.refusal();
    let good = std::fs::read(file).map_err(io)?;
    let mut damaged = good.clone();
    damaged[good.len() / 2] ^= 1;
    std::fs::write(file, damaged).map_err(io)?;
    let broken = restore(&right)?.refusal();
    std::fs::write(file, good).map_err(io)?;
    let plants = vec![
        ("a restore of another checkpoint".to_owned(), 239, another),
        ("a restore from a damaged backup".to_owned(), 222, broken),
    ];

    let said = restore(&right)?;
    if said.exit != 0 {
        return failed("restore", &said, plants);
    }
    let restored = DurableJournal::open(&new).map_err(|e| format!("the restored ledger: {e}"))?;
    let journal = restored.journal().map_err(|e| format!("the restored ledger: {e}"))?;
    let mut back = Vec::new();
    for (_, body) in journal.projection().entries(stream) {
        let mut bytes = Vec::new();
        journal
            .cas()
            .chunks(*body, |part| bytes.extend_from_slice(part))
            .map_err(|code| format!("a body: {code:?}"))?;
        back.push(String::from_utf8(bytes).map_err(|e| format!("a restored certificate: {e}"))?);
    }
    let wrong = if journal.checkpoint() != kept {
        Some("the restored ledger has another checkpoint".to_owned())
    } else if back != lines {
        Some("the restored ledger has other certificates".to_owned())
    } else {
        None
    };
    Ok(Carried { lines: back, wrong, plants })
}

/// Asks the program at `program`, from the workspace's root.
///
/// # Errors
///
/// When the program cannot be started or prints something else than JSON, or a registered line is no certificate.
pub fn ask(root: &Path, program: &Path, registered: &str) -> Result<Found, String> {
    let scratch = Scratch::new()?;
    let lines: Vec<&str> = registered.lines().collect();
    let mut carried = through_a_backup(program, root, &lines)?;
    let mut planted = plants(program, root, &lines)?;
    planted.append(&mut carried.plants);
    let mut found = Found {
        stored: lines.len(),
        restored_wrong: carried.wrong,
        registered: four(&carried.lines, |at, line| replayed(program, root, &scratch.0, &format!("r{at}.json"), line))?,
        plants: planted,
        ..Found::default()
    };
    let examples: Vec<(Verb, &str)> =
        ALL.iter().flat_map(|verb| verb.spec().examples.iter().map(|line| (*verb, *line))).collect();
    let asked =
        four(&examples, |at, (verb, line)| example(program, root, &scratch.0, &format!("e{at}.json"), *verb, line))?;
    for one in asked {
        match one {
            Example::Certified(text, replayed) => {
                found.fresh.push_str(&text);
                found.fresh.push('\n');
                found.examples.push(replayed);
            }
            Example::Refused => found.refused += 1,
            Example::LeftOut => found.left_out += 1,
            Example::Wrong(replayed) => found.examples.push(replayed),
        }
    }
    Ok(found)
}

/// Production lines outside `fconc-core` that reach a kernel with floating point where only `twin bounds` may.
#[must_use]
pub fn kernel_users(files: &[(String, String)]) -> Vec<String> {
    let outside = |path: &str| path.contains("/src/") && !path.starts_with("crates/fconc-core/");
    let mut found = Vec::new();
    for (path, text) in files.iter().filter(|(path, _)| outside(path) && !KERNEL_USERS.contains(&path.as_str())) {
        let mut group = false;
        for (number, line) in production_lines(text) {
            let start = line.find("fconc_core::{");
            group |= start.is_some();
            let names = if group { &line[start.unwrap_or(0)..] } else { "" };
            group &= !line.contains(';');
            let mut names = names.split(|c: char| !(c.is_alphanumeric() || c == '_'));
            let kernel =
                KERNELS.iter().any(|kernel| line.contains(kernel)) || names.any(|name| GROUPED.contains(&name));
            if kernel && line.trim() != DIGEST {
                found.push(format!("{path}:{number}: {}", line.trim()));
            }
        }
    }
    found
}

/// GATE-LEDGER-01's certificates, over what the program said and the sources that name a kernel.
#[must_use]
pub fn check_certificates(found: &Found, users: &[String]) -> CheckRun {
    let mut run = CheckRun::default();
    let wrong = |replays: &[Replayed]| replays.iter().filter(|one| one.wrong.is_some()).count();
    let different: BTreeSet<_> = found.registered.iter().map(|one| one.command.as_str()).collect();
    let here = ToolchainPin::current().target;
    let elsewhere = found.registered.iter().filter(|one| one.certified_on != here).count();
    let other = found.registered.iter().filter(|one| !one.same_program).count();
    run.step("restored", format!("{} certificates stored in a ledger, copied by fconc and restored", found.stored));
    run.step("registered", format!("{} registered certificates replayed on fconc on {here}", found.registered.len()));
    run.step("examples", format!("{} examples of the registry certified, then replayed", found.examples.len()));
    run.step("plants", format!("{} broken certificates replayed", found.plants.len()));
    run.arith.push((
        "restored".to_owned(),
        format!(
            "{} registered certificates stored in a ledger, which fconc backed up; the ledger deleted and another made from the backup, on the same machine: {} certificates in it, {}; pass rule: all of them, with the same checkpoint and the same bytes",
            found.stored,
            found.registered.len(),
            found.restored_wrong.as_deref().unwrap_or("nothing differs")
        ),
    ));
    run.arith.push((
        "registered".to_owned(),
        format!(
            "{} registered certificates of {} different commands replayed from the restored ledger on {here}, {other} of them made by another build and {elsewhere} on another machine type: not the same bytes {}; pass rule: at least {LEAST} different commands, 0",
            found.registered.len(),
            different.len(),
            wrong(&found.registered)
        ),
    ));
    run.arith.push((
        "examples".to_owned(),
        format!(
            "{} examples of the registry have a certificate that a second process replays: wrong {}; {} are refused by their own command and {} belong to the {} commands that can have none; pass rule: at least one, 0",
            found.examples.len(),
            wrong(&found.examples),
            found.refused,
            found.left_out,
            LEFT_OUT.len()
        ),
    ));
    let missed: Vec<_> = found.plants.iter().filter(|(_, right, came)| *came != Some(*right)).collect();
    run.arith.push((
        "planted breaks".to_owned(),
        format!(
            "{} planted, {} not refused with their own code; pass rule: {PLANTS}, 0",
            found.plants.len(),
            missed.len()
        ),
    ));
    run.arith.push((
        "floating point".to_owned(),
        format!("{} lines reach a kernel with floating point outside twin bounds; pass rule: 0", users.len()),
    ));
    if found.restored_wrong.is_some() || found.registered.len() != found.stored {
        let wrong = found.restored_wrong.clone();
        let detail = wrong.unwrap_or_else(|| format!("{} of {} came back", found.registered.len(), found.stored));
        run.violations.push(violation(RESTORE, detail));
    }
    if different.len() < LEAST {
        let detail = format!("{} different commands; the rule is {LEAST}", different.len());
        run.violations.push(violation(FEW, detail));
    }
    if found.examples.is_empty() {
        run.violations.push(violation(NONE, "no example of the registry was certified".to_owned()));
    }
    if found.plants.len() != PLANTS {
        run.violations.push(violation(PLANT, format!("{} breaks were planted, not {PLANTS}", found.plants.len())));
    }
    for (kind, replays) in [(REPLAY, &found.registered), (NONE, &found.examples)] {
        for (one, why) in replays.iter().filter_map(|one| one.wrong.as_ref().map(|why| (one, why))) {
            run.violations.push(violation(kind, format!("fconc {}: {why}", one.command)));
        }
    }
    for (what, right, came) in missed {
        let came = came.map_or_else(|| "no code".to_owned(), |code| code.to_string());
        run.violations.push(violation(PLANT, format!("{what}: {came}, not {right}")));
    }
    for line in users {
        run.violations.push(violation(FLOAT, line.clone()));
    }
    run
}
