//! GATE-CRASH-01, M0 leg in part (plan P2.md:1835; GPR A20; IR-23): FX-CRASH-01 for the durable journal and CAS,
//! with a real writer process killed mid-publish.
//!
//! FX-CRASH-01 kills the writer at every boundary of the publish (each flush and each rename), 10³ runs per
//! boundary. [`points`] does that, and works out what a power failure may leave at each boundary. This file kills a real
//! writer process (SIGKILL through `Child::kill`) at seeded random times, which also reaches the moments between two
//! boundaries, during start-up and in `open`:
//!
//! - xtask starts `xtask crash-writer DIR SEED`. It opens the store, prints `ready`, then appends seeded bodies of
//!   0–8 KiB until killed, printing each acknowledged checkpoint. Two kills in three come 0–20 ms after `ready`;
//!   the third comes 0–20 ms after the spawn, during start-up or `open`'s own epoch publication.
//! - After each kill, `recovery_plan` must classify the store as Clean or interrupted, never a refusal (0 false
//!   Corruption), and an interrupted store must refuse `DurableJournal::open` with 240 (exit 6). The checkpoint must
//!   be the last acknowledged one, or the one append after it whose prefix is that checkpoint: the prior or the new
//!   frontier, never a mix and never a lost acknowledged append. Recovery must then leave a store that `verify`,
//!   `restore_verify` and a reopen accept.
//! - Half of the interrupted stores are first given to `xtask crash-recover DIR`, itself killed 0–20 ms after its
//!   spawn. The checkpoint must survive that, and recovery must succeed when retried.
//! - At least one kill must leave an interrupted publication, or the run exercised nothing.
//! - Each store takes 10 kills and is then replaced by an empty one, so every full-store verification stays small.
//! - `fconc-verify` reads each killed store too. It must call it whole or interrupted as `recovery_plan` does, and
//!   whole after the recovery. At the end, it rebuilds the last store from its rows and objects.
//! - Planted, on copies of the final store: a flipped bit in the last row's body root object and a flipped bit in a
//!   committed journal row each refuse 222 (exit 8) at `recovery_plan`, as Corruption and not an interruption;
//!   recovery against an older checkpoint refuses 239 (exit 8).
//!
//! A writer lock refused 224 is retried for up to a second (`ledger_gate::settled`): in a multi-threaded test binary
//! a child forked by another thread shares the lock's file description until it execs.
//!
//! Kill times are not deterministic, so the record holds only what the pass rule fixes. Which files each kill left
//! (the publish phase it landed in) is returned for printing and not recorded.
//!
//! FX-RESTORE-01's backup and restore are in `cert_gate`. Not built: its sealed key and FA frontier, and a real power
//! cut.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Duration;

use fconc_core::blake3::ContentHash;
use fconc_ledger::durable::{self, DurableJournal, RecoveryPlan, StoreError, recovery_plan};
use fconc_ledger::journal::{Checkpoint, Journal, JournalEntry, Principal, Stream, WorldKind};

use super::ledger_gate::{self, BUSY_RETRIES, Scratch, settled, store_busy};
use super::units_gate::Rng;
use super::{CheckRun, violation};

pub mod points;

const STATE: (&str, &str, i32) = ("GATE-CRASH-01", "CrashStateNotClassified", 8);
const FRONTIER: (&str, &str, i32) = ("GATE-CRASH-01", "FrontierNeitherPriorNorNew", 8);
const RECOVERY: (&str, &str, i32) = ("GATE-CRASH-01", "RecoveryFailed", 8);
const WRITER: (&str, &str, i32) = ("GATE-CRASH-01", "WriterFailed", 8);
const UNEXERCISED: (&str, &str, i32) = ("GATE-CRASH-01", "NoKillLandedMidPublish", 8);
const REBUILD: (&str, &str, i32) = ("GATE-CRASH-01", "VerifierRefusedStore", 8);
const ACCEPTED: (&str, &str, i32) = ("GATE-CRASH-01", "PlantedCorruptionAccepted", 8);
const CODE: (&str, &str, i32) = ("GATE-CRASH-01", "WrongRefusalCode", 8);
// Refusals compared by number, with their exits.
const DIGEST_MISMATCH: (u16, u8) = (222, 8);
const FRONTIER_MISMATCH: (u16, u8) = (239, 8);
const INTERRUPTED: (u16, u8) = (240, 6);

/// The pass rule's kills.
pub const KILLS: u32 = 400;
/// The fixed seed of the kill times and bodies.
pub const SEED: u64 = 0xC4A5_0001_5EED_0001;
/// The code whose behaviour this gate checks, the contract it is read against, and the second reader.
pub const SOURCES: [&str; 5] = [
    "crates/fconc-ledger/CONTRACT.md",
    "crates/fconc-ledger/src/durable/mod.rs",
    "crates/fconc-ledger/src/durable/recovery.rs",
    "crates/fconc-ledger/src/durable/format.rs",
    "crates/fconc-verify/src/ledger.rs",
];

const SEGMENT: ContentHash = ContentHash([0xC4; 32]);
/// Kills per store; each store starts empty.
const PER_STORE: u32 = 10;
const AUTHOR: ContentHash = ContentHash([0x5E; 32]);

/// Recovery as the gate drives it: quarantine back to the given checkpoint.
pub type RecoverFn = dyn Fn(&Path, Checkpoint) -> Result<(), StoreError>;

// ---------------------------------------------------------------------------------------------------------------
// The child processes.

/// `xtask crash-writer DIR SEED`: open the store, print `ready`, then append seeded bodies until killed, printing
/// `ack SEQ LAST ROOT` after each acknowledged append. Exit 3 if the store does not open, 4 if an append fails.
#[must_use]
pub fn writer_child(dir: &Path, seed: u64) -> i32 {
    let mut d = match settled(|| DurableJournal::open(dir), store_busy) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("crash-writer: open: {e}");
            return 3;
        }
    };
    let mut out = std::io::stdout().lock();
    if writeln!(out, "ready").and_then(|()| out.flush()).is_err() {
        return 5;
    }
    let mut rng = Rng(seed);
    let stream = Stream { world: WorldKind::Sim, segment: SEGMENT };
    for _ in 0..100_000 {
        let n = match rng.range(0, 2) {
            0 => rng.range(0, 64),
            1 => rng.range(64, 1_024),
            _ => rng.range(1_024, 8_192),
        };
        let body = ledger_gate::bytes(&mut rng, n as usize);
        match d.append(d.writer(), Principal::Service(AUTHOR), stream, &body) {
            Ok(c) => {
                if writeln!(out, "ack {} {} {}", c.seq, c.last, c.root).and_then(|()| out.flush()).is_err() {
                    return 5;
                }
            }
            Err(e) => {
                eprintln!("crash-writer: append: {e}");
                return 4;
            }
        }
    }
    0
}

/// `xtask crash-recover DIR`: recover the store to the checkpoint its own plan names. Exit 3 on any refusal.
#[must_use]
pub fn recover_child(dir: &Path) -> i32 {
    match settled(|| recovery_plan(dir).and_then(|plan| durable::recover(dir, plan.checkpoint)), store_busy) {
        Ok(_) => 0,
        Err(e) => {
            eprintln!("crash-recover: {e}");
            3
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The harness.

#[derive(Default)]
struct Tally {
    kills: u32,
    acks: u64,
    prior: u32,
    new: u32,
    states: BTreeMap<String, u32>,
    interrupted: u32,
    open_refused: u32,
    killed_recoveries: u32,
    plants: [u32; 2],
    problems: Vec<((&'static str, &'static str, i32), String)>,
    counts: BTreeMap<&'static str, u32>,
}

impl Tally {
    fn problem(&mut self, kind: (&'static str, &'static str, i32), detail: String) {
        let n = self.counts.entry(kind.1).or_default();
        *n += 1;
        if *n <= 5 {
            self.problems.push((kind, detail));
        }
    }

    fn n(&self, kind: (&str, &str, i32)) -> u32 {
        self.counts.get(kind.1).copied().unwrap_or(0)
    }

    fn plant(&mut self, what: &str, got: Result<(), StoreError>, want: (u16, u8)) {
        let ok = match got.err().map(|e| code(&e)) {
            None => {
                self.problem(ACCEPTED, format!("{what} was accepted"));
                false
            }
            Some(g) if g != want => {
                self.problem(CODE, format!("{what} refused {} (exit {}), not {} (exit {})", g.0, g.1, want.0, want.1));
                false
            }
            Some(_) => true,
        };
        self.plants[usize::from(ok)] += 1;
    }
}

fn code(e: &StoreError) -> (u16, u8) {
    (e.refusal().map_or(0, |c| c.number()), e.exit())
}

/// The files a kill left, named by the publish phase that writes them, and which frontier survived.
fn state(plan: &RecoveryPlan, new: bool) -> String {
    let mut parts: Vec<&str> = plan
        .orphan_files
        .iter()
        .map(|f| {
            let s = f.to_string_lossy();
            if s == "HEAD.next" {
                "HEAD.next"
            } else if s.ends_with("pending") {
                "pending marker"
            } else if s.starts_with("staging") {
                "staged object"
            } else if s.starts_with("objects") {
                "unreferenced object"
            } else {
                "other file"
            }
        })
        .collect();
    if plan.tail_bytes > 0 {
        parts.push("journal tail");
    }
    parts.sort_unstable();
    parts.dedup();
    let files = if parts.is_empty() { "clean".to_owned() } else { parts.join(" + ") };
    format!("{} frontier, {files}", if new { "new" } else { "prior" })
}

fn spawn(exe: &Path, args: &[&str]) -> Result<Child, String> {
    Command::new(exe)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn {}: {e}", exe.display()))
}

fn hex(s: &str) -> Option<ContentHash> {
    let b = s.as_bytes();
    if b.len() != 64 {
        return None;
    }
    let mut out = [0_u8; 32];
    for (o, pair) in out.iter_mut().zip(b.chunks_exact(2)) {
        *o = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(ContentHash(out))
}

/// The last complete `ack` line, and how many complete ones there were.
fn last_ack(lines: &str, cell: NonZeroU64) -> (Option<Checkpoint>, u64) {
    let (mut last, mut n) = (None, 0);
    for line in lines.split_inclusive('\n').filter(|l| l.ends_with('\n')) {
        if let ["ack", seq, l, r] = line.split_whitespace().collect::<Vec<_>>()[..]
            && let (Ok(seq), Some(l), Some(r)) = (seq.parse(), hex(l), hex(r))
        {
            last = Some(Checkpoint { cell, seq, last: l, root: r });
            n += 1;
        }
    }
    (last, n)
}

/// One kill of the writer, then classification and recovery. Returns the recovered checkpoint.
fn one_kill(
    rng: &mut Rng,
    t: &mut Tally,
    exe: &Path,
    dir: &Path,
    before: Checkpoint,
    recover: &RecoverFn,
) -> Result<Checkpoint, String> {
    let d = dir.to_string_lossy();
    let mut child = spawn(exe, &["crash-writer", &d, &rng.next_u64().to_string()])?;
    let mut stdout = BufReader::new(child.stdout.take().ok_or("no writer stdout")?);
    let mut seen = String::new();
    if rng.range(0, 2) > 0 {
        let _ = stdout.read_line(&mut seen);
    }
    thread::sleep(Duration::from_micros(rng.range(0, 20_000) as u64));
    let _ = child.kill();
    let status = child.wait().map_err(|e| e.to_string())?;
    let _ = stdout.read_to_string(&mut seen);
    t.kills += 1;
    if let Some(c) = status.code() {
        let mut err = String::new();
        if let Some(mut s) = child.stderr.take() {
            let _ = s.read_to_string(&mut err);
        }
        t.problem(WRITER, format!("kill {}: the writer exited {c} by itself: {}", t.kills, err.trim()));
    }
    let (ack, n) = last_ack(&seen, before.cell);
    t.acks += n;
    let acked = ack.unwrap_or(before);
    let plan = settled(|| recovery_plan(dir), store_busy).map_err(|e| {
        t.problem(STATE, format!("kill {}: recovery_plan refused the killed store: {e}", t.kills));
        format!("unclassified state: {e}")
    })?;
    let got = plan.checkpoint;
    let new = got != acked;
    if new && got.seq != acked.seq + 1 {
        t.problem(FRONTIER, format!("kill {}: recovered seq {} after acknowledged {}", t.kills, got.seq, acked.seq));
    }
    *t.states.entry(state(&plan, new)).or_default() += 1;
    if let Err(e) = ledger_gate::same_verdict(dir, got, plan.is_clean()) {
        t.problem(STATE, format!("kill {}: {e}, but recovery_plan: {}", t.kills, state(&plan, new)));
    }
    if !plan.is_clean() {
        t.interrupted += 1;
        match settled(|| DurableJournal::open(dir), store_busy) {
            Ok(_) => t.problem(RECOVERY, format!("kill {}: an interrupted store opened without recovery", t.kills)),
            Err(e) if code(&e) == INTERRUPTED => t.open_refused += 1,
            Err(e) => t.problem(CODE, format!("kill {}: an interrupted store refused open with {e}", t.kills)),
        }
        if rng.range(0, 1) == 0 {
            let mut r = spawn(exe, &["crash-recover", &d])?;
            thread::sleep(Duration::from_micros(rng.range(0, 20_000) as u64));
            let _ = r.kill();
            let _ = r.wait();
            t.killed_recoveries += 1;
            match settled(|| recovery_plan(dir), store_busy) {
                Ok(p) if p.checkpoint == got => {}
                Ok(p) => t.problem(
                    RECOVERY,
                    format!("kill {}: a killed recovery moved seq {} to {}", t.kills, got.seq, p.checkpoint.seq),
                ),
                Err(e) => t.problem(STATE, format!("kill {}: after a killed recovery, the plan refused: {e}", t.kills)),
            }
        }
    }
    settled(|| recover(dir, got), store_busy).map_err(|e| {
        t.problem(RECOVERY, format!("kill {}: recover refused: {e}", t.kills));
        format!("recover: {e}")
    })?;
    match settled(|| durable::verify(dir).and_then(|v| durable::restore_verify(dir, got).map(|r| (v, r))), store_busy) {
        Ok((v, r)) if v == got && r == got => {}
        Ok(_) => t.problem(RECOVERY, format!("kill {}: the recovered store verifies another checkpoint", t.kills)),
        Err(e) => {
            t.problem(RECOVERY, format!("kill {}: the recovered store does not verify: {e}", t.kills));
            return Err(format!("verify: {e}"));
        }
    }
    if let Err(e) = ledger_gate::same_verdict(dir, got, true) {
        t.problem(RECOVERY, format!("kill {}: after the recovery, {e}", t.kills));
    }
    // Never a mix: the rows end at `got`, and on a new frontier their prefix is the acknowledged checkpoint.
    let store = settled(|| DurableJournal::open(dir), store_busy).map_err(|e| format!("reopen: {e}"))?;
    let rows = store.journal().map_err(|e| e.to_string())?.rows().to_vec();
    drop(store);
    let cell = before.cell.get();
    let prefix = usize::try_from(acked.seq).ok().and_then(|k| rows.get(..k));
    if ledger_gate::own_checkpoint(cell, &rows) != ledger_gate::cp(got)
        || (new && prefix.map(|p| ledger_gate::own_checkpoint(cell, p)) != Some(ledger_gate::cp(acked)))
    {
        t.problem(FRONTIER, format!("kill {}: the recovered rows are not the prior or the new frontier", t.kills));
    }
    if new {
        t.new += 1;
    } else {
        t.prior += 1;
    }
    Ok(got)
}

/// The final store, rebuilt from its bytes by `fconc-verify`. Returns its rows.
fn rebuilt(t: &mut Tally, dir: &Path, cell: NonZeroU64) -> Option<Vec<Vec<u8>>> {
    let store = match settled(|| DurableJournal::open(dir), store_busy) {
        Ok(s) => s,
        Err(e) => {
            t.problem(REBUILD, format!("the final store does not open: {e}"));
            return None;
        }
    };
    let journal = store.journal().ok()?;
    let rows = journal.rows().to_vec();
    let want = ledger_gate::own_checkpoint(cell.get(), &rows);
    let same = ledger_gate::objects(journal.cas()).is_ok_and(|o| ledger_gate::verify(want, &rows, &o).is_ok());
    if !same || ledger_gate::cp(journal.checkpoint()) != want {
        t.problem(REBUILD, "the final store does not rebuild in fconc-verify".to_owned());
    }
    Some(rows)
}

/// Planted corruption on copies of the final store, and recovery against an older checkpoint.
fn plants(
    rng: &mut Rng,
    t: &mut Tally,
    scratch: &Path,
    dir: &Path,
    cell: NonZeroU64,
    rows: &[Vec<u8>],
) -> Result<(), String> {
    let last = rows.last().ok_or("the final store has no rows")?;
    let root = JournalEntry::decode(last).map_err(|c| format!("row refused {}", c.number()))?.body.root;
    let copy = scratch.join("plant-root");
    ledger_gate::copy_tree(dir, &copy)?;
    let object = copy.join("objects").join(root.to_hex());
    ledger_gate::flip(&object, rng.range(0, 1 << 16) as usize, rng.range(0, 7) as u8)?;
    t.plant(
        "a flipped bit in the last row's body root",
        settled(|| recovery_plan(&copy), store_busy).map(drop),
        DIGEST_MISMATCH,
    );
    let copy = scratch.join("plant-row");
    ledger_gate::copy_tree(dir, &copy)?;
    let k = rng.range(0, rows.len() as i128 - 1) as usize;
    let offset: usize = rows[..k].iter().map(|r| 4 + r.len()).sum::<usize>() + 4;
    let at = offset + rng.range(0, rows[k].len() as i128 - 1) as usize;
    ledger_gate::flip(&copy.join("journal"), at, rng.range(0, 7) as u8)?;
    t.plant(
        "a flipped bit in a committed row",
        settled(|| recovery_plan(&copy), store_busy).map(drop),
        DIGEST_MISMATCH,
    );
    let older = Journal::new(cell).checkpoint();
    t.plant(
        "recovery against an older checkpoint",
        settled(|| durable::recover(dir, older), store_busy).map(drop),
        FRONTIER_MISMATCH,
    );
    Ok(())
}

/// GATE-CRASH-01's M0 journal-and-CAS leg in part: `kills` kills of `exe crash-writer`. Returns the run and the
/// timing-dependent account of what the kills left, which is printed and not recorded.
#[must_use]
pub fn check_crash(seed: u64, kills: u32, exe: &Path) -> (CheckRun, String) {
    check_crash_with(seed, kills, exe, &|dir, c| durable::recover(dir, c).map(drop))
}

/// [`check_crash`] with recovery made through `recover`.
#[must_use]
pub fn check_crash_with(seed: u64, kills: u32, exe: &Path, recover: &RecoverFn) -> (CheckRun, String) {
    let mut run = CheckRun::default();
    let fail = |mut run: CheckRun, e: String| {
        run.violations.push(violation(RECOVERY, e));
        (run, String::new())
    };
    let scratch = match Scratch::new() {
        Ok(s) => s,
        Err(e) => return fail(run, format!("no scratch directory: {e}")),
    };
    let cell = NonZeroU64::MIN;
    run.steps.push(("kills".to_owned(), format!("{kills} kills of a writer process at seeded random times")));
    let mut t = Tally::default();
    let mut rng = Rng(seed);
    let (mut dir, mut acked) = (PathBuf::new(), Journal::new(cell).checkpoint());
    for i in 0..kills {
        // A fresh store every PER_STORE kills keeps each full-store verification small.
        if i % PER_STORE == 0 {
            dir = scratch.0.join(format!("cell-{}", i / PER_STORE));
            if let Err(e) = DurableJournal::create(&dir, cell) {
                return fail(run, format!("create a store: {e}"));
            }
            acked = Journal::new(cell).checkpoint();
        }
        match one_kill(&mut rng, &mut t, exe, &dir, acked, recover) {
            Ok(c) => acked = c,
            Err(_) => break,
        }
    }
    // The last store gets three appends of xtask's own, so the rebuild and the plants always have rows.
    match settled(|| DurableJournal::open(&dir), store_busy) {
        Ok(mut d) => {
            let stream = Stream { world: WorldKind::Sim, segment: SEGMENT };
            for n in 0..3_u8 {
                if let Err(e) = d.append(d.writer(), Principal::Service(AUTHOR), stream, &[n; 100]) {
                    t.problem(RECOVERY, format!("the last store refused an append after recovery: {e}"));
                }
            }
        }
        Err(e) => t.problem(RECOVERY, format!("the last store does not open after recovery: {e}")),
    }
    if t.interrupted == 0 {
        t.problem(UNEXERCISED, format!("none of {} kills left an interrupted publication", t.kills));
    }
    match rebuilt(&mut t, &dir, cell) {
        Some(rows) => {
            if let Err(e) = plants(&mut rng, &mut t, &scratch.0, &dir, cell, &rows) {
                t.problem(REBUILD, format!("planted corruption: {e}"));
            }
        }
        None => t.problem(REBUILD, "no final store to plant corruption in".to_owned()),
    }
    run.arith.push((
        "kills".to_owned(),
        format!(
            "{} kills (SIGKILL) of `xtask crash-writer`, two in three 0–20 ms into appending and one in three 0–20 ms \
             after the spawn, with half the interrupted stores' recoveries killed too: states not classified Clean \
             or interrupted (false Corruption), or not by fconc-verify too, {}, frontiers neither the last acknowledged nor its successor {}, \
             recoveries, verifies or reopens refused {}, interrupted stores that opened or refused with a code other \
             than 240 {}, writers that stopped on their own {}; at least one kill left an interrupted publication: \
             {}; pass rule: {kills} kills, all 0, yes",
            t.kills,
            t.n(STATE),
            t.n(FRONTIER),
            t.n(RECOVERY),
            t.n(CODE),
            t.n(WRITER),
            if t.interrupted > 0 { "yes" } else { "no" }
        ),
    ));
    run.arith.push((
        "rebuild".to_owned(),
        format!("the final store rebuilt from its bytes by fconc-verify: refused {}; pass rule: 0", t.n(REBUILD)),
    ));
    run.arith.push((
        "planted".to_owned(),
        format!(
            "a flipped bit in the last row's body root object and in a committed row refused 222 (exit 8) at \
             recovery_plan, and recovery against an older checkpoint refused 239 (exit 8): {}/{}; pass rule: 3/3",
            t.plants[1],
            t.plants[0] + t.plants[1]
        ),
    ));
    let states = t.states.iter().map(|(s, n)| format!("{s} {n}")).collect::<Vec<_>>().join("; ");
    let seen = format!(
        "{} kills, {} acknowledged appends: prior frontier {}, new frontier {}; interrupted {} (open refused 240 on \
         {}), killed recoveries {}, busy-lock retries {}; states: {states}",
        t.kills,
        t.acks,
        t.prior,
        t.new,
        t.interrupted,
        t.open_refused,
        t.killed_recoveries,
        BUSY_RETRIES.load(std::sync::atomic::Ordering::Relaxed)
    );
    for (kind, detail) in t.problems {
        run.violations.push(violation(kind, detail));
    }
    (run, seen)
}
