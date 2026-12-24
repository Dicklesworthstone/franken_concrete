//! The two legs of GATE-CRASH-01 that know at which step the writer stopped (FX-CRASH-01).
//!
//! **Killed.** `xtask crash-stop DIR SEED BODY` holds one store for every step of an append and stops each writer right
//! after its own step: a write, a flush, a rename or a removal. The parent then kills it (SIGKILL). The step decides
//! whether the append counts: from the renaming of the head on it does. The store must say the same, and recover.
//!
//! **Without power.** A killed process leaves all it wrote in the system's cache, and a power failure doesn't. So the
//! gate looks at the store after each step of an append, and of a recovery, and works out what the disk may hold:
//! - everything that was flushed;
//! - each name made or removed since the last flush of its folder, or not, one independently of the other;
//! - a file since its last flush as it was, as it is, half written, or with zeros for the rest.
//!
//! Each of these must recover to the checkpoint that counts, and a recovery may lose no uncommitted byte. To show that a
//! missing flush would be noticed, the gate leaves out one kind at a time ([`APPEND_NEEDS`], [`RECOVERY_NEEDS`]); some
//! state must then fail.
//!
//! This is a model of a disk, stricter than the file systems in use. No power is cut. It does not cover a disk that
//! reports a flush it did not make, or one that damages what it holds.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::num::NonZeroU64;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError, mpsc};
use std::thread;
use std::time::Duration;

use fconc_ledger::cas::CHUNK_SIZE;
use fconc_ledger::durable::{self, Boundary, DurableJournal, RecoveryBoundary, StoreError, recovery_plan};
use fconc_ledger::journal::{Checkpoint, Principal, Stream, WorldKind};

use super::{AUTHOR, CODE, FRONTIER, INTERRUPTED, RECOVERY, SEGMENT, STATE, WRITER, code, hex, spawn};
use crate::ledger_gate::{self, Scratch, settled, store_busy};
use crate::units_gate::Rng;
use crate::{CheckRun, violation};

const UNNOTICED: (&str, &str, i32) = ("GATE-CRASH-01", "MissingFlushNotNoticed", 8);

/// The pass rule's kills at each step.
pub const ROUNDS: u32 = 1_000;
/// The flushes without which an append can lose or damage what it acknowledged.
pub const APPEND_NEEDS: [&str; 5] =
    ["ObjectSynced", "ObjectsDirectorySynced", "JournalSynced", "HeadSynced", "HeadDirectorySynced"];
/// The flushes without which a recovery can lose the bytes that it sets aside.
pub const RECOVERY_NEEDS: [&str; 4] = ["CopySynced", "ReceiptSynced", "ArchiveDirectorySynced", "ArchiveParentSynced"];

const STREAM: Stream = Stream { world: WorldKind::Sim, segment: SEGMENT };
/// How long a stopped writer waits to be killed, and its parent for it.
const PATIENCE: Duration = Duration::from_secs(120);
/// More bytes than all the stores that stand in the memory folder at one time.
const ROOM: usize = 1 << 26;
/// The most states tried after one step. Where there are more, this many are drawn, and two of them are fixed: only what
/// was flushed, and all that was written.
const STATES: usize = 512;

type Problem = ((&'static str, &'static str, i32), String);

/// What a body adds to a store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Body {
    /// One object.
    Small,
    /// Nothing: the store has the same body already.
    Repeated,
    /// Three objects: two parts and their list.
    Large,
}

impl Body {
    const ALL: [Self; 3] = [Self::Small, Self::Repeated, Self::Large];

    fn name(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Repeated => "repeated",
            Self::Large => "large",
        }
    }

    fn objects(self) -> usize {
        match self {
            Self::Small => 1,
            Self::Repeated => 0,
            Self::Large => 3,
        }
    }

    /// The second body of a store whose first one has 16 bytes.
    fn bytes(self, rng: &mut Rng, first: &[u8]) -> Vec<u8> {
        match self {
            Self::Small => {
                let length = rng.range(17, 8_192) as usize;
                ledger_gate::bytes(rng, length)
            }
            Self::Repeated => first.to_vec(),
            Self::Large => ledger_gate::bytes(rng, CHUNK_SIZE + 17),
        }
    }
}

/// The steps of an append with this many new objects, in the order that the store's contract gives.
fn steps(objects: usize) -> Vec<Boundary> {
    use Boundary::*;
    let mut steps = vec![PendingWritten, PendingSynced, StagingDirectorySynced];
    for _ in 0..objects {
        steps.extend([ObjectWritten, ObjectSynced]);
    }
    steps.push(StagingDirectorySynced);
    steps.extend(std::iter::repeat_n(ObjectRenamed, objects));
    steps.extend([ObjectsDirectorySynced, StagingDirectorySynced]);
    steps.extend([FrameLengthWritten, JournalWritten, JournalSynced]);
    steps.extend([HeadWritten, HeadSynced, HeadRenamed, HeadDirectorySynced]);
    steps.extend([PendingRemoved, StagingDirectorySynced]);
    steps
}

fn place(steps: &[Boundary], step: Boundary) -> usize {
    steps.iter().position(|other| *other == step).unwrap_or(usize::MAX)
}

/// A folder in memory where the system has one with room in it. Neither leg depends on what a real flush does.
///
/// A worker's memory folder can be over its quota. Then a folder can still be made there, and writing to it fails.
fn in_memory() -> Result<Scratch, String> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let name = format!("fconc-gate-crash-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let path = Path::new("/dev/shm").join(name);
    if fs::create_dir(&path).is_err() {
        return Scratch::new();
    }
    let (memory, trial) = (Scratch(path.clone()), path.join("trial"));
    let room = fs::write(&trial, vec![1_u8; ROOM]).is_ok() && fs::remove_file(&trial).is_ok();
    if room { Ok(memory) } else { Scratch::new() }
}

/// Classifies what an interruption left, recovers it and opens it again. Returns whether the append after `before`
/// counts, and whether the store was clean.
fn examine(store: &Path, before: Checkpoint) -> Result<(bool, bool), Problem> {
    let plan = settled(|| recovery_plan(store), store_busy)
        .map_err(|e| (STATE, format!("recovery_plan refused the store: {e}")))?;
    let got = plan.checkpoint;
    ledger_gate::same_verdict(store, got, plan.is_clean())
        .map_err(|e| (STATE, format!("{e}, and recovery_plan says otherwise")))?;
    if !plan.is_clean() {
        match settled(|| DurableJournal::open(store), store_busy) {
            Ok(_) => return Err((RECOVERY, "an interrupted store opened without recovery".to_owned())),
            Err(e) if code(&e) == INTERRUPTED => {}
            Err(e) => return Err((CODE, format!("an interrupted store refused open with {e}"))),
        }
    }
    settled(|| durable::recover(store, got), store_busy).map_err(|e| (RECOVERY, format!("recover refused: {e}")))?;
    settled(|| durable::restore_verify(store, got), store_busy)
        .map_err(|e| (RECOVERY, format!("the recovered store does not verify: {e}")))?;
    let cell = settled(|| DurableJournal::open(store), store_busy)
        .map_err(|e| (RECOVERY, format!("the recovered store does not open: {e}")))?;
    let rows = cell.journal().map_err(|e| (RECOVERY, e.to_string()))?.rows();
    let own = |rows: &[Vec<u8>]| ledger_gate::own_checkpoint(before.cell.get(), rows);
    let new = got != before;
    let prefix = usize::try_from(before.seq).ok().and_then(|length| rows.get(..length));
    let follows = got.seq == before.seq + 1 && prefix.is_some_and(|rows| own(rows) == ledger_gate::cp(before));
    if own(rows) != ledger_gate::cp(got) || (new && !follows) {
        return Err((FRONTIER, "the recovered rows end at neither checkpoint".to_owned()));
    }
    Ok((new, plan.is_clean()))
}

// ---------------------------------------------------------------------------------------------------------------
// Killed.

/// Says where the writer stopped and waits to be killed.
fn stopped(tell: &mpsc::Sender<Result<String, String>>, line: String) -> ! {
    let _ = tell.send(Ok(line));
    loop {
        thread::park();
    }
}

/// Makes a store, appends to it, and stops a second append right after step `stop`, or after its return.
fn write_until(
    store: &Path,
    seed: u64,
    stop: usize,
    body: Body,
    tell: &mpsc::Sender<Result<String, String>>,
) -> Result<(), StoreError> {
    let mut rng = Rng(seed ^ ((stop as u64) << 32));
    let mut cell = DurableJournal::create(store, NonZeroU64::MIN)?;
    let first = ledger_gate::bytes(&mut rng, 16);
    let before = cell.append(cell.writer(), Principal::Service(AUTHOR), STREAM, &first)?;
    let line = |at: &str| format!("{stop} {at} {} {} {}", before.seq, before.last, before.root);
    let second = body.bytes(&mut rng, &first);
    let mut step = 0;
    cell.append_with(cell.writer(), Principal::Service(AUTHOR), STREAM, &second, &mut |at| {
        if step == stop {
            stopped(tell, line(&format!("{at:?}")));
        }
        step += 1;
        Ok(())
    })?;
    stopped(tell, line("Returned"))
}

/// `xtask crash-stop DIR SEED BODY`: one store in `DIR` for each step of an append, and one more whose append returns.
/// Prints a line for each writer once it has stopped, then `stopped`, and waits. Exit 2 for an unknown body, 4 if a
/// writer failed, 5 if nobody reads, 6 if nobody kills it.
#[must_use]
pub fn stop_child(dir: &Path, seed: u64, body: &str) -> i32 {
    let Some(body) = Body::ALL.into_iter().find(|known| known.name() == body) else {
        eprintln!("crash-stop: no such body: {body}");
        return 2;
    };
    let writers = steps(body.objects()).len() + 1;
    let (tell, told) = mpsc::channel();
    for stop in 0..writers {
        let (tell, store) = (tell.clone(), dir.join(stop.to_string()));
        thread::spawn(move || {
            if let Err(e) = write_until(&store, seed, stop, body, &tell) {
                let _ = tell.send(Err(format!("writer {stop}: {e}")));
            }
        });
    }
    let mut out = io::stdout().lock();
    for _ in 0..writers {
        let said = told.recv_timeout(PATIENCE).unwrap_or_else(|_| Err("a writer never stopped".to_owned()));
        let line = match said {
            Ok(line) => line,
            Err(e) => {
                eprintln!("crash-stop: {e}");
                return 4;
            }
        };
        if writeln!(out, "{line}").is_err() {
            return 5;
        }
    }
    if writeln!(out, "stopped").and_then(|()| out.flush()).is_err() {
        return 5;
    }
    thread::sleep(PATIENCE);
    6
}

/// One kill of `crash-stop`. For each of its writers, the step it had taken and what was wrong with its store.
fn kill_round(exe: &Path, dir: &Path, seed: u64, body: Body) -> Result<Vec<(String, Option<Problem>)>, Problem> {
    let writer = |what: String| (WRITER, format!("{} body, seed {seed}: {what}", body.name()));
    fs::create_dir(dir).map_err(|e| writer(e.to_string()))?;
    let mut child =
        spawn(exe, &["crash-stop", &dir.to_string_lossy(), &seed.to_string(), body.name()]).map_err(writer)?;
    let stdout = child.stdout.take().ok_or_else(|| writer("no output".to_owned()))?;
    let lines: Vec<String> =
        BufReader::new(stdout).lines().map_while(Result::ok).take_while(|line| line != "stopped").collect();
    let _ = child.kill();
    let status = child.wait().map_err(|e| writer(e.to_string()))?;
    if let Some(exit) = status.code() {
        let mut why = String::new();
        if let Some(mut stderr) = child.stderr.take() {
            let _ = stderr.read_to_string(&mut why);
        }
        return Err(writer(format!("the writers exited {exit} by themselves: {}", why.trim())));
    }
    let steps = steps(body.objects());
    let (counts, clean) = (place(&steps, Boundary::HeadRenamed), place(&steps, Boundary::PendingRemoved));
    let mut out = Vec::new();
    for line in &lines {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [stop, at, seq, last, root] = words[..] else { return Err(writer(format!("it printed {line:?}"))) };
        let (Ok(stop), Ok(seq), Some(last), Some(root)) = (stop.parse::<usize>(), seq.parse(), hex(last), hex(root))
        else {
            return Err(writer(format!("it printed {line:?}")));
        };
        let expected = steps.get(stop).map_or_else(|| "Returned".to_owned(), |step| format!("{step:?}"));
        if at != expected {
            return Err(writer(format!("step {stop} is {at}, and the contract has {expected}")));
        }
        let before = Checkpoint { cell: NonZeroU64::MIN, seq, last, root };
        let problem = match examine(&dir.join(stop.to_string()), before) {
            Ok(found) if found == (stop >= counts, stop >= clean) => None,
            Ok((new, clean)) => {
                let what = format!("killed after {at}: the append counts: {new}; nothing was left over: {clean}");
                Some((FRONTIER, what))
            }
            Err((kind, what)) => Some((kind, format!("killed after {at}: {what}"))),
        };
        out.push((expected, problem));
    }
    if out.len() != steps.len() + 1 {
        return Err(writer(format!("{} of {} writers stopped", out.len(), steps.len() + 1)));
    }
    let _ = fs::remove_dir_all(dir);
    Ok(out)
}

/// `rounds` kills with a small body, a tenth as many with a repeated one and one with a large one. Returns how many
/// writers were killed after each step.
fn killed(seed: u64, rounds: u32, exe: &Path) -> Result<(BTreeMap<String, u32>, Vec<Problem>), String> {
    let (memory, disk) = (in_memory()?, Scratch::new()?);
    let repeated = rounds.div_ceil(10);
    let next = AtomicU32::new(0);
    let all: Mutex<(BTreeMap<String, u32>, Vec<Problem>)> = Mutex::default();
    let workers = thread::available_parallelism().map_or(1, |n| n.get().min(8));
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let round = next.fetch_add(1, Ordering::Relaxed);
                    // The large body doesn't fit in every system's memory folder.
                    let (body, base) = match round {
                        n if n < rounds => (Body::Small, &memory.0),
                        n if n < rounds + repeated => (Body::Repeated, &memory.0),
                        n if n == rounds + repeated => (Body::Large, &disk.0),
                        _ => return,
                    };
                    let result =
                        kill_round(exe, &base.join(round.to_string()), seed.wrapping_add(u64::from(round)), body);
                    let mut all = all.lock().unwrap_or_else(PoisonError::into_inner);
                    match result {
                        Ok(stops) => {
                            for (at, problem) in stops {
                                *all.0.entry(at).or_insert(0) += 1;
                                all.1.extend(problem);
                            }
                        }
                        Err(problem) => all.1.push(problem),
                    }
                }
            });
        }
    });
    Ok(all.into_inner().unwrap_or_else(PoisonError::into_inner))
}

// ---------------------------------------------------------------------------------------------------------------
// Without power.

/// What a name stands for: a folder, or a file by the number it got when it was first seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Node {
    Folder,
    File(usize),
}

/// A store's folders with the names in each, and its files' contents.
#[derive(Clone, Debug, Default)]
struct Tree {
    folders: BTreeMap<String, BTreeMap<String, Node>>,
    files: BTreeMap<usize, Vec<u8>>,
}

fn below(folder: &str, name: &str) -> String {
    if folder.is_empty() { name.to_owned() } else { format!("{folder}/{name}") }
}

/// Reads the folder `at` into `tree`. `numbers` remembers which number each inode has.
fn read_tree(at: &Path, folder: &str, numbers: &mut BTreeMap<u64, usize>, tree: &mut Tree) -> io::Result<()> {
    let mut entries = fs::read_dir(at)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    let mut names = BTreeMap::new();
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let metadata = entry.metadata()?;
        let node = if metadata.is_dir() {
            read_tree(&entry.path(), &below(folder, &name), numbers, tree)?;
            Node::Folder
        } else {
            let next = numbers.len();
            let number = *numbers.entry(metadata.ino()).or_insert(next);
            tree.files.insert(number, fs::read(entry.path())?);
            Node::File(number)
        };
        names.insert(name, node);
    }
    tree.folders.insert(folder.to_owned(), names);
    Ok(())
}

/// What a step flushes: the contents of files by their path, or the names in folders.
#[derive(Clone, Copy)]
enum Flush {
    Files(fn(&str) -> bool),
    Names(fn(&str) -> bool),
}

fn flush_of_append(step: Boundary) -> Option<Flush> {
    Some(match step {
        Boundary::PendingSynced => Flush::Files(|path| path == "staging/pending"),
        Boundary::ObjectSynced => Flush::Files(|path| path.starts_with("staging/") && path != "staging/pending"),
        Boundary::JournalSynced => Flush::Files(|path| path == "journal"),
        Boundary::HeadSynced => Flush::Files(|path| path == "HEAD.next"),
        Boundary::StagingDirectorySynced => Flush::Names(|folder| folder == "staging"),
        Boundary::ObjectsDirectorySynced => Flush::Names(|folder| folder == "objects"),
        Boundary::HeadDirectorySynced => Flush::Names(str::is_empty),
        _ => return None,
    })
}

fn flush_of_recovery(step: RecoveryBoundary) -> Option<Flush> {
    Some(match step {
        RecoveryBoundary::CopySynced => {
            Flush::Files(|path| path.starts_with("orphans/") && !path.ends_with("/receipt.next"))
        }
        RecoveryBoundary::ReceiptSynced => Flush::Files(|path| path.ends_with("/receipt.next")),
        RecoveryBoundary::JournalSynced => Flush::Files(|path| path == "journal"),
        RecoveryBoundary::ArchiveParentSynced => Flush::Names(|folder| folder == "orphans"),
        RecoveryBoundary::ArchiveDirectorySynced => Flush::Names(|folder| folder.starts_with("orphans/")),
        RecoveryBoundary::ObjectsDirectorySynced => Flush::Names(|folder| folder == "objects"),
        RecoveryBoundary::StagingDirectorySynced => Flush::Names(|folder| folder == "staging"),
        RecoveryBoundary::CellDirectorySynced => Flush::Names(str::is_empty),
        _ => return None,
    })
}

/// A step that was taken, and the store after it.
struct Step {
    name: String,
    flush: Option<Flush>,
    tree: Tree,
}

/// A store as it may be when the power is back: the content of each path, and `None` for a folder.
type State = BTreeMap<String, Option<Vec<u8>>>;

/// What the disk may hold: every value of each name and of each file since its last flush, the flushed one first.
struct Disk {
    names: BTreeMap<(String, String), Vec<Option<Node>>>,
    files: BTreeMap<usize, Vec<Vec<u8>>>,
}

fn keep_last<T>(values: &mut Vec<T>) {
    values.drain(..values.len().saturating_sub(1));
}

/// The different values, the flushed one first, and the place of the present one.
fn different<T: Clone + PartialEq>(values: &[T]) -> (Vec<T>, usize) {
    let mut out: Vec<T> = Vec::new();
    for value in values {
        if !out.contains(value) {
            out.push(value.clone());
        }
    }
    let now = out.iter().position(|value| values.last() == Some(value)).unwrap_or(0);
    (out, now)
}

impl Disk {
    /// A disk that holds this tree and nothing else.
    fn holding(tree: &Tree) -> Self {
        let mut disk = Self { names: BTreeMap::new(), files: BTreeMap::new() };
        disk.see(tree);
        disk.names.values_mut().for_each(keep_last);
        disk.files.values_mut().for_each(keep_last);
        disk
    }

    /// Takes in the tree after one more step.
    fn see(&mut self, tree: &Tree) {
        for (folder, names) in &tree.folders {
            for name in names.keys() {
                self.names.entry((folder.clone(), name.clone())).or_insert_with(|| vec![None]);
            }
        }
        for ((folder, name), values) in &mut self.names {
            let now = tree.folders.get(folder).and_then(|names| names.get(name)).copied();
            if values.last() != Some(&now) {
                values.push(now);
            }
        }
        for (number, body) in &tree.files {
            let values = self.files.entry(*number).or_insert_with(|| vec![Vec::new()]);
            if values.last() != Some(body) {
                values.push(body.clone());
            }
        }
    }

    fn flush(&mut self, what: Flush) {
        match what {
            Flush::Names(of) => {
                self.names.iter_mut().filter(|((folder, _), _)| of(folder)).for_each(|(_, values)| keep_last(values));
            }
            Flush::Files(of) => {
                for ((folder, name), values) in &self.names {
                    if let Some(Some(Node::File(number))) = values.last()
                        && of(&below(folder, name))
                        && let Some(bodies) = self.files.get_mut(number)
                    {
                        keep_last(bodies);
                    }
                }
            }
        }
    }

    /// Every state the disk may be in, or [`STATES`] of them.
    fn states(&self, rng: &mut Rng) -> BTreeSet<State> {
        let names: Vec<_> = self.names.iter().map(|(name, values)| (name, different(values))).collect();
        let files: Vec<_> = self
            .files
            .iter()
            .map(|(number, values)| {
                let (mut bodies, now) = different(values);
                if let [old, .., new] = &values[..]
                    && old.len() < new.len()
                {
                    bodies.push(new[..(old.len() + new.len()) / 2].to_vec());
                    let mut zeros = old.clone();
                    zeros.resize(new.len(), 0);
                    bodies.push(zeros);
                }
                (*number, (bodies, now))
            })
            .collect();
        let sizes: Vec<(usize, usize)> = names
            .iter()
            .map(|(_, (options, now))| (options.len(), *now))
            .chain(files.iter().map(|(_, (options, now))| (options.len(), *now)))
            .collect();
        let all = sizes.iter().fold(1_usize, |product, (size, _)| product.saturating_mul(*size));
        let drawn = all > STATES;
        let mut out = BTreeSet::new();
        for n in 0..all.min(STATES) {
            let mut rest = n;
            let mut pick = sizes.iter().map(|(size, now)| match n {
                0 if drawn => 0,
                1 if drawn => *now,
                _ if drawn => rng.range(0, *size as i128 - 1) as usize,
                _ => {
                    let choice = rest % size;
                    rest /= size;
                    choice
                }
            });
            let mut folders: BTreeMap<&str, Vec<(&str, Node)>> = BTreeMap::new();
            for (((folder, name), (options, _)), choice) in names.iter().zip(pick.by_ref()) {
                if let Some(node) = options[choice] {
                    folders.entry(folder).or_default().push((name, node));
                }
            }
            let bodies: BTreeMap<usize, &Vec<u8>> =
                files.iter().zip(pick).map(|((number, (options, _)), choice)| (*number, &options[choice])).collect();
            let mut state = State::new();
            let mut open = vec![String::new()];
            while let Some(folder) = open.pop() {
                for (name, node) in folders.get(folder.as_str()).into_iter().flatten() {
                    let path = below(&folder, name);
                    match node {
                        Node::Folder => {
                            open.push(path.clone());
                            state.insert(path, None);
                        }
                        Node::File(number) => {
                            state.insert(path, Some(bodies.get(number).map_or_else(Vec::new, |body| (*body).clone())));
                        }
                    }
                }
            }
            out.insert(state);
        }
        out
    }
}

/// Stores as the disk may hold them, each examined once.
struct Examined<'a> {
    scratch: &'a Path,
    before: Checkpoint,
    known: BTreeMap<State, Result<(bool, bool), Problem>>,
}

impl Examined<'_> {
    fn ask(&mut self, state: &State) -> Result<(bool, bool), Problem> {
        if let Some(known) = self.known.get(state) {
            return known.clone();
        }
        let store = self.scratch.join(format!("state-{}", self.known.len()));
        let written = fs::create_dir(&store).and_then(|()| {
            // A folder's path comes before the paths in it.
            state.iter().try_for_each(|(path, body)| match body {
                None => fs::create_dir(store.join(path)),
                Some(body) => fs::write(store.join(path), body),
            })
        });
        let found = match written {
            Ok(()) => examine(&store, self.before),
            Err(e) => Err((WRITER, format!("a state could not be written: {e}"))),
        };
        let _ = fs::remove_dir_all(&store);
        self.known.insert(state.clone(), found.clone());
        found
    }
}

/// Goes through the steps with the flushes called `omitted` left out. Asks `judge` about every state that the disk may
/// be in after each step, and returns how many there were. Ends at the first problem if a flush is left out.
fn without_power(
    start: &Tree,
    trace: &[Step],
    omitted: Option<&str>,
    judge: &mut dyn FnMut(usize, &State) -> Option<Problem>,
) -> (usize, Vec<Problem>) {
    let (mut disk, mut rng) = (Disk::holding(start), Rng(super::SEED));
    let (mut count, mut problems) = (0, Vec::new());
    for (n, step) in trace.iter().enumerate() {
        disk.see(&step.tree);
        if let Some(flush) = step.flush.filter(|_| omitted != Some(step.name.as_str())) {
            disk.flush(flush);
        }
        for state in disk.states(&mut rng) {
            count += 1;
            if let Some((kind, what)) = judge(n, &state) {
                problems.push((kind, format!("power lost after {}: {what}", step.name)));
                if omitted.is_some() {
                    return (count, problems);
                }
            }
        }
    }
    (count, problems)
}

/// What the leg without power found.
struct Powerless {
    /// Steps and states, of an append and of a recovery.
    append: (usize, usize),
    recovery: (usize, usize),
    /// The flushes whose absence was noticed.
    noticed: Vec<&'static str>,
    problems: Vec<Problem>,
}

fn snapshot(store: &Path, numbers: &mut BTreeMap<u64, usize>) -> io::Result<Tree> {
    let mut tree = Tree::default();
    read_tree(store, "", numbers, &mut tree)?;
    Ok(tree)
}

fn powerless() -> Result<Powerless, String> {
    let said = |e: StoreError| e.to_string();
    let scratch = in_memory()?;
    let mut rng = Rng(super::SEED);
    let (first, second) = (ledger_gate::bytes(&mut rng, 16), ledger_gate::bytes(&mut rng, 300));
    let author = Principal::Service(AUTHOR);

    let store = scratch.0.join("append");
    let mut cell = DurableJournal::create(&store, NonZeroU64::MIN).map_err(said)?;
    let before = cell.append(cell.writer(), author, STREAM, &first).map_err(said)?;
    let mut numbers = BTreeMap::new();
    let start = snapshot(&store, &mut numbers).map_err(|e| e.to_string())?;
    let (mut trace, mut taken) = (Vec::new(), Vec::new());
    cell.append_with(cell.writer(), author, STREAM, &second, &mut |at| {
        taken.push(at);
        trace.push(Step { name: format!("{at:?}"), flush: flush_of_append(at), tree: snapshot(&store, &mut numbers)? });
        Ok(())
    })
    .map_err(said)?;
    drop(cell);
    let renamed = place(&taken, Boundary::HeadRenamed);
    let mut examined = Examined { scratch: &scratch.0, before, known: BTreeMap::new() };
    // Between the renaming of the head and the flush of its folder either checkpoint may be the one that counts.
    let mut judge = |step: usize, state: &State| match examined.ask(state) {
        Ok((new, _)) if step == renamed || new == (step > renamed) => None,
        Ok((true, _)) => Some((FRONTIER, "an append counts before its head was renamed".to_owned())),
        Ok((false, _)) => Some((FRONTIER, "an acknowledged append is lost".to_owned())),
        Err(problem) => Some(problem),
    };
    let (states, mut problems) = without_power(&start, &trace, None, &mut judge);
    let append = (trace.len(), states);
    let mut noticed = Vec::new();
    for name in APPEND_NEEDS {
        if !without_power(&start, &trace, Some(name), &mut judge).1.is_empty() {
            noticed.push(name);
        }
    }

    // A recovery after an append that stopped with its head written: a marker, an object, a row and a head are left.
    let store = scratch.0.join("recovery");
    let mut cell = DurableJournal::create(&store, NonZeroU64::MIN).map_err(said)?;
    let before = cell.append(cell.writer(), author, STREAM, &first).map_err(said)?;
    let committed = fs::metadata(store.join("journal")).map_err(|e| e.to_string())?.len() as usize;
    let interrupted = cell.append_with(cell.writer(), author, STREAM, &second, &mut |at| {
        if at == Boundary::HeadWritten { Err(io::Error::other("stopped")) } else { Ok(()) }
    });
    if interrupted.is_ok() {
        return Err("an append that was stopped went through".to_owned());
    }
    drop(cell);
    let left = settled(|| recovery_plan(&store), store_busy).map_err(said)?;
    if left.orphan_files.len() != 3 || left.tail_bytes == 0 {
        return Err(format!("the stopped append left {left:?}"));
    }
    let mut numbers = BTreeMap::new();
    let start = snapshot(&store, &mut numbers).map_err(|e| e.to_string())?;
    // Each thing left over: its path, the content there, and the bytes that the archive must have once that is gone.
    let mut originals = Vec::new();
    for path in left.orphan_files.iter().map(|path| path.to_string_lossy().into_owned()).chain(["journal".to_owned()]) {
        let whole = fs::read(store.join(&path)).map_err(|e| e.to_string())?;
        let part = if path == "journal" { whole[committed..].to_vec() } else { whole.clone() };
        originals.push((path, whole, part));
    }
    let mut trace: Vec<Step> = Vec::new();
    let recovered = durable::recover_with(&store, before, &mut |at| {
        let tree = snapshot(&store, &mut numbers)?;
        trace.push(Step { name: format!("{at:?}"), flush: flush_of_recovery(at), tree });
        Ok(())
    });
    recovered.map_err(said)?;
    let archive = fs::read_dir(store.join("orphans")).map_err(|e| e.to_string())?.next();
    let archive = archive.ok_or("the recovery left no archive")?.map_err(|e| e.to_string())?.path();
    let receipt = fs::read(archive.join("receipt")).map_err(|e| e.to_string())?;
    let mut examined = Examined { scratch: &scratch.0, before, known: BTreeMap::new() };
    let mut judge = |_: usize, state: &State| match examined.ask(state) {
        Ok((false, _)) => lost(state, &originals, &receipt)
            .map(|path| (RECOVERY, format!("the uncommitted bytes of {path} are neither in place nor in an archive"))),
        Ok((true, _)) => Some((FRONTIER, "a recovery promoted an append".to_owned())),
        Err(problem) => Some(problem),
    };
    let (states, more) = without_power(&start, &trace, None, &mut judge);
    let recovery = (trace.len(), states);
    problems.extend(more);
    for name in RECOVERY_NEEDS {
        if !without_power(&start, &trace, Some(name), &mut judge).1.is_empty() {
            noticed.push(name);
        }
    }
    Ok(Powerless { append, recovery, noticed, problems })
}

/// The first thing left over that is neither where it was nor in an archive with its whole receipt.
fn lost<'a>(state: &State, originals: &'a [(String, Vec<u8>, Vec<u8>)], receipt: &[u8]) -> Option<&'a str> {
    let complete = |path: &str| {
        path.starts_with("orphans/")
            && !path.ends_with(".next")
            && path.rsplit_once('/').is_some_and(
                |(archive, _)| matches!(state.get(&below(archive, "receipt")), Some(Some(found)) if found == receipt),
            )
    };
    let kept = |bytes: &Vec<u8>| state.iter().any(|(path, body)| body.as_ref() == Some(bytes) && complete(path));
    originals
        .iter()
        .find(|(path, whole, part)| state.get(path) != Some(&Some(whole.clone())) && !kept(part))
        .map(|(path, ..)| path.as_str())
}

/// Adds both legs to the gate's run: `rounds` kills after each step, and the power lost after each. Returns what
/// happened at each step, for printing.
pub fn check_points(run: &mut CheckRun, seed: u64, rounds: u32, exe: &Path) -> String {
    let (at, problems) = killed(seed, rounds, exe).unwrap_or_else(|e| (BTreeMap::new(), vec![(WRITER, e)]));
    let names: BTreeSet<String> =
        steps(1).iter().map(|step| format!("{step:?}")).chain(["Returned".to_owned()]).collect();
    let least = names.iter().map(|name| at.get(name).copied().unwrap_or(0)).min().unwrap_or(0);
    let all: u32 = at.values().sum();
    run.step("stopped", format!("{all} writers stopped after a known step and killed"));
    run.arith.push((
        "named kills".to_owned(),
        format!(
            "{all} writers stopped right after a step of an append and killed (SIGKILL), at least {least} after each of the {} kinds of step: stores whose checkpoint, state or recovery is not what the step implies {}; pass rule: at least {rounds}, 0",
            names.len(),
            problems.len()
        ),
    ));
    if least < rounds {
        run.violations.push(violation(WRITER, format!("a step had only {least} kills, not {rounds}")));
    }
    for (kind, what) in problems.into_iter().take(10) {
        run.violations.push(violation(kind, what));
    }

    let found = match powerless() {
        Ok(found) => found,
        Err(e) => {
            run.violations.push(violation(WRITER, format!("without power: {e}")));
            return format!("{at:?}");
        }
    };
    let needed = APPEND_NEEDS.len() + RECOVERY_NEEDS.len();
    run.step("without power", format!("{} states of the disk", found.append.1 + found.recovery.1));
    run.arith.push((
        "power loss".to_owned(),
        format!(
            "{} states that the disk may be in after the {} steps of an append and {} after the {} steps of a recovery, from what was flushed: refused, counting the wrong checkpoint, or without an uncommitted byte {}; pass rule: 0",
            found.append.1,
            found.append.0,
            found.recovery.1,
            found.recovery.0,
            found.problems.len()
        ),
    ));
    run.arith.push((
        "missing flushes".to_owned(),
        format!(
            "with one kind of flush left out ({}; {}), some state fails: {} of {needed}; pass rule: all",
            APPEND_NEEDS.join(", "),
            RECOVERY_NEEDS.join(", "),
            found.noticed.len()
        ),
    ));
    for name in APPEND_NEEDS.into_iter().chain(RECOVERY_NEEDS).filter(|name| !found.noticed.contains(name)) {
        run.violations.push(violation(UNNOTICED, format!("leaving out {name} breaks no state")));
    }
    for (kind, what) in found.problems.into_iter().take(10) {
        run.violations.push(violation(kind, what));
    }
    format!("{at:?}")
}
