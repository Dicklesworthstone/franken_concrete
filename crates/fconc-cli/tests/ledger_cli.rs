//! Local store diagnostics preserve bytes and bind complete restore checkpoints; of these only `recover-apply` writes,
//! and only when it is given the exact checkpoint. `backup` and `restore` add a file or a store and change neither.

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::NoClaimFlags;
use fconc_ledger::durable::DurableJournal;
use fconc_ledger::journal::{CellId, Checkpoint, Principal, Stream, WorldKind};
use fconc_wire::verbs::Verb;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const STORE_VERBS: [Verb; 4] =
    [Verb::LedgerVerify, Verb::LedgerRestoreVerify, Verb::LedgerRecover, Verb::LedgerRecoverApply];

static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let serial = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("fconc-ledger-cli-{}-{serial}-{stamp}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn store(&self) -> PathBuf {
        self.0.join("toy ledger")
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Response {
    stdout: String,
    value: Json,
}

fn run(args: &[&str], exit: i32) -> Response {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().expect("run ledger diagnostic");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 envelope");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(exit), "fconc {args:?}\n{stdout}\n{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    let value = Json::parse(stdout.trim()).expect("one JSON envelope");
    assert_eq!(value.get("exit"), Some(&Json::Int(i128::from(exit))));
    assert_eq!(value.get("world").unwrap().get("effects_real"), Some(&Json::Bool(false)));
    let epistemic = value.get("epistemic").unwrap();
    assert_eq!(epistemic.get("decision_grade"), Some(&Json::Bool(false)));
    assert_eq!(NoClaimFlags::verify(epistemic.get("no_claim").unwrap()), Ok(NoClaimFlags));
    assert_eq!(value.get("receipts"), Some(&Json::Arr(Vec::new())));
    Response { stdout, value }
}

fn data(response: &Response) -> &Json {
    response.value.get("data").unwrap()
}

fn refusal(response: &Response, number: u16) {
    assert_eq!(
        response.value.get("refusal").unwrap().get("code"),
        Some(&Json::str(&format!("FCONC-REF-{number}"))),
        "{}",
        response.stdout
    );
}

fn effect(response: &Response, state: &str) {
    assert_eq!(response.value.get("effect_state").unwrap().get("state"), Some(&Json::str(state)));
}

fn fixture() -> (TestDirectory, Checkpoint) {
    let directory = TestDirectory::new();
    let mut store = DurableJournal::create(directory.store(), CellId::MIN).unwrap();
    let author = Principal::Service(hash_bytes(b"example-dispatcher"));
    let stream = Stream { world: WorldKind::Sim, segment: hash_bytes(b"toy-plant") };
    for body in [b"loaded".as_slice(), b"delivered".as_slice()] {
        store.append(store.writer(), author, stream, body).unwrap();
    }
    let checkpoint = store.checkpoint().unwrap();
    drop(store);
    (directory, checkpoint)
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn collect(root: &Path, at: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for child in fs::read_dir(at).unwrap() {
            let path = child.unwrap().path();
            if path.is_dir() {
                collect(root, &path, files);
            } else {
                files.insert(path.strip_prefix(root).unwrap().to_owned(), fs::read(path).unwrap());
            }
        }
    }
    let mut files = BTreeMap::new();
    collect(root, root, &mut files);
    files
}

fn check_checkpoint(value: &Json, checkpoint: Checkpoint) {
    assert_eq!(value.get("cell"), Some(&Json::str(&checkpoint.cell.get().to_string())));
    assert_eq!(value.get("seq"), Some(&Json::str(&checkpoint.seq.to_string())));
    assert_eq!(value.get("last"), Some(&Json::str(&checkpoint.last.to_hex())));
    assert_eq!(value.get("root"), Some(&Json::str(&checkpoint.root.to_hex())));
}

fn restore(path: &Path, checkpoint: Checkpoint, exit: i32) -> Response {
    given("restore-verify", path, checkpoint, exit)
}

fn given(verb: &str, path: &Path, checkpoint: Checkpoint, exit: i32) -> Response {
    run(
        &[
            "ledger",
            verb,
            "--store",
            path.to_str().unwrap(),
            "--cell",
            &checkpoint.cell.get().to_string(),
            "--seq",
            &checkpoint.seq.to_string(),
            "--last",
            &checkpoint.last.to_hex(),
            "--root",
            &checkpoint.root.to_hex(),
        ],
        exit,
    )
}

#[test]
fn verify_and_all_registered_ledger_examples_work_without_mutating_the_fixture() {
    let (directory, checkpoint) = fixture();
    assert_eq!(checkpoint.seq, 2);
    assert_eq!(checkpoint.last.to_hex(), "a169693130c590529a01f775ae50759dd26a40b3998df56f3537bde86664551f");
    assert_eq!(checkpoint.root.to_hex(), "e0e768578ed67bb754f86ad8ea4c19db3856db66bf60d42cbc72f49bb4ea075b");
    let path = directory.store();
    let before = snapshot(&path);
    for verb in STORE_VERBS {
        for example in verb.spec().examples {
            // Registry examples contain plain tokens; substitute the fixture path as one argv value.
            let args: Vec<_> = example
                .split_whitespace()
                .skip(1)
                .map(|word| if word == "./toy-ledger" { path.to_str().unwrap() } else { word })
                .collect();
            let response = run(&args, 0);
            assert_eq!(response.value.get("verb"), Some(&Json::str(verb.spec().name)));
            assert_eq!(data(&response).get("scope"), Some(&Json::str("LocalLedgerIntegrity")));
            assert_eq!(data(&response).get("store_state"), Some(&Json::str("Clean")));
            assert_eq!(data(&response).get("writes_performed"), Some(&Json::Bool(false)));
            check_checkpoint(data(&response).get("checkpoint").unwrap(), checkpoint);
            effect(&response, "none");
        }
    }
    assert_eq!(snapshot(&path), before, "read diagnostics must not change HEAD, epoch, journal, CAS or archives");
}

#[test]
fn restore_checks_cell_sequence_last_entry_and_mmr_root_independently() {
    let (directory, checkpoint) = fixture();
    let path = directory.store();
    let before = snapshot(&path);
    let response = restore(&path, checkpoint, 0);
    check_checkpoint(data(&response).get("expected_checkpoint").unwrap(), checkpoint);
    for wrong in [
        Checkpoint { cell: CellId::new(2).unwrap(), ..checkpoint },
        Checkpoint { seq: 1, ..checkpoint },
        Checkpoint { last: hash_bytes(b"wrong last entry"), ..checkpoint },
        Checkpoint { root: hash_bytes(b"wrong MMR frontier"), ..checkpoint },
    ] {
        let response = restore(&path, wrong, 8);
        refusal(&response, 239);
        effect(&response, "none");
    }
    assert_eq!(snapshot(&path), before);
}

#[test]
fn interrupted_store_preview_preserves_all_bytes_and_verify_retains_partial_recoverable() {
    let (directory, checkpoint) = fixture();
    let path = directory.store();
    let committed = fs::metadata(path.join("journal")).unwrap().len();
    OpenOptions::new().append(true).open(path.join("journal")).unwrap().write_all(b"tail\n").unwrap();
    fs::write(path.join("staging/pending"), b"interrupted pending record").unwrap();
    fs::write(path.join("objects/unreferenced"), b"uncommitted object").unwrap();
    fs::write(path.join("HEAD.next"), b"unfinished head").unwrap();
    let before = snapshot(&path);
    let response = run(&["ledger", "recover", "--store", path.to_str().unwrap()], 0);
    let result = data(&response);
    assert_eq!(result.get("store_state"), Some(&Json::str("InterruptedPublish")));
    assert_eq!(result.get("preview_only"), Some(&Json::Bool(true)));
    assert_eq!(result.get("needs_recovery"), Some(&Json::Bool(true)));
    assert_eq!(result.get("writes_performed"), Some(&Json::Bool(false)));
    assert_eq!(result.get("committed_journal_bytes"), Some(&Json::str(&committed.to_string())));
    assert_eq!(result.get("tail_bytes"), Some(&Json::str("5")));
    check_checkpoint(result.get("checkpoint").unwrap(), checkpoint);
    let Json::Arr(files) = result.get("orphan_files").unwrap() else { panic!("orphan filenames") };
    assert_eq!(files.len(), 3);
    assert_eq!(files[0].get("relative_path"), Some(&Json::str("HEAD.next")));
    assert_eq!(files[1].get("relative_path"), Some(&Json::str("objects/unreferenced")));
    assert_eq!(files[2].get("relative_path"), Some(&Json::str("staging/pending")));
    effect(&response, "none");

    let verify = run(&["ledger", "verify", "--store", path.to_str().unwrap()], 6);
    refusal(&verify, 240);
    effect(&verify, "partial_recoverable");
    let restored = restore(&path, checkpoint, 6);
    refusal(&restored, 240);
    effect(&restored, "partial_recoverable");
    run(&["ledger", "recover", "--store", path.to_str().unwrap(), "--apply"], 2);
    assert_eq!(snapshot(&path), before, "neither preview, refusal nor unsupported --apply may perform recovery");
}

#[test]
fn recovery_takes_the_exact_previewed_checkpoint_archives_every_loose_byte_and_refuses_any_other() {
    let (directory, checkpoint) = fixture();
    let path = directory.store();
    let committed = snapshot(&path);
    let journal = path.join("journal");
    OpenOptions::new().append(true).open(&journal).unwrap().write_all(b"tail\n").unwrap();
    fs::write(path.join("staging/pending"), b"interrupted pending record").unwrap();
    fs::write(path.join("objects/unreferenced"), b"uncommitted object").unwrap();
    let interrupted = snapshot(&path);
    for wrong in [
        Checkpoint { cell: CellId::new(2).unwrap(), ..checkpoint },
        Checkpoint { seq: 1, ..checkpoint },
        Checkpoint { last: hash_bytes(b"wrong last entry"), ..checkpoint },
        Checkpoint { root: hash_bytes(b"wrong MMR frontier"), ..checkpoint },
    ] {
        let response = given("recover-apply", &path, wrong, 8);
        refusal(&response, 239);
        effect(&response, "none");
    }
    run(&["ledger", "recover-apply", "--store", path.to_str().unwrap()], 2);
    assert_eq!(snapshot(&path), interrupted, "a refused recovery writes nothing");

    // The preview's own words are the command's arguments.
    let preview = run(&["ledger", "recover", "--store", path.to_str().unwrap()], 0);
    let shown = data(&preview).get("checkpoint").unwrap();
    let mut args = vec!["ledger", "recover-apply", "--store", path.to_str().unwrap()];
    for (option, part) in [("--cell", "cell"), ("--seq", "seq"), ("--last", "last"), ("--root", "root")] {
        let Some(Json::Str(value)) = shown.get(part) else { panic!("{part}") };
        args.extend([option, value.as_str()]);
    }
    let applied = run(&args, 0);
    let result = data(&applied);
    assert_eq!(result.get("writes_performed"), Some(&Json::Bool(true)));
    assert_eq!(result.get("archived_files"), Some(&Json::str("2")));
    assert_eq!(result.get("archived_journal_bytes"), Some(&Json::str("5")));
    check_checkpoint(result.get("checkpoint").unwrap(), checkpoint);
    let clock = applied.value.get("world").unwrap().get("clock").unwrap();
    assert_eq!(
        clock.get("charge_rule"),
        Some(&Json::str("registries/action_classes.toml#local_repair.charged_latency"))
    );

    // What was committed is as it was, every loose byte is in the archive, and the receipt names it.
    let (Some(Json::Str(archive)), Some(Json::Str(receipt))) = (result.get("archive"), result.get("receipt")) else {
        panic!("{}", applied.stdout)
    };
    assert_eq!(archive, &format!("orphans/{receipt}"));
    let mut after = snapshot(&path);
    let mut archived: Vec<Vec<u8>> = Vec::new();
    after.retain(|name, bytes| {
        let kept = !name.starts_with(archive);
        if !kept && !name.ends_with("receipt") {
            archived.push(bytes.clone());
        }
        kept
    });
    assert_eq!(after, committed);
    archived.sort();
    assert_eq!(archived, [b"interrupted pending record".to_vec(), b"tail\n".to_vec(), b"uncommitted object".to_vec()]);
    run(&["ledger", "verify", "--store", path.to_str().unwrap()], 0);

    // Again: there is nothing left to do, and nothing is written.
    let before = snapshot(&path);
    let again = run(&args, 0);
    assert_eq!(data(&again).get("writes_performed"), Some(&Json::Bool(false)));
    assert_eq!(data(&again).get("receipt"), Some(&Json::Null));
    assert_eq!(snapshot(&path), before);
}

/// The registry's two examples, one after the other: the new cell is the old one, byte for byte.
#[test]
fn a_backup_makes_the_same_cell_again_and_replaces_nothing() {
    let (directory, checkpoint) = fixture();
    let (store, backups, new) = (directory.store(), directory.0.join("backups"), directory.0.join("new ledger"));
    let words = |verb: Verb| -> Vec<String> {
        let example = verb.spec().examples[0].split_whitespace().skip(1);
        let place = |word: &str| match word {
            "./toy-ledger" => store.to_str().unwrap().to_owned(),
            "./ledger-backups" => backups.to_str().unwrap().to_owned(),
            "./restored-ledger" => new.to_str().unwrap().to_owned(),
            word => word.to_owned(),
        };
        example.map(place).collect()
    };
    let call = |words: &[String], exit| run(&words.iter().map(String::as_str).collect::<Vec<_>>(), exit);
    let (back_up, restore) = (words(Verb::LedgerBackup), words(Verb::LedgerRestore));
    let before = snapshot(&store);

    // The folder has to be there: a disk that is not mounted must not get a folder in its place.
    effect(&call(&back_up, 5), "none");
    assert!(!backups.exists());
    fs::create_dir(&backups).unwrap();
    // Nothing is there to restore yet.
    assert_eq!(call(&restore, 5).value.get("refusal"), Some(&Json::Null));

    let first = call(&back_up, 0);
    assert_eq!(data(&first).get("writes_performed"), Some(&Json::Bool(true)));
    check_checkpoint(data(&first).get("checkpoint").unwrap(), checkpoint);
    if cfg!(unix) {
        assert_eq!(data(&first).get("same_disk"), Some(&Json::Bool(true)));
    }
    let Some(Json::Str(file)) = data(&first).get("file") else { panic!("{}", first.stdout) };
    let copy = fs::read(file).unwrap();
    assert_eq!(data(&first).get("bytes"), Some(&Json::str(&copy.len().to_string())));
    let clock = first.value.get("world").unwrap().get("clock").unwrap();
    let class = "registries/action_classes.toml#local_copy.charged_latency";
    assert_eq!(clock.get("charge_rule"), Some(&Json::str(class)));
    let again = call(&back_up, 0);
    assert_eq!(data(&again).get("writes_performed"), Some(&Json::Bool(false)));
    assert_eq!((fs::read_dir(&backups).unwrap().count(), fs::read(file).unwrap()), (1, copy.clone()));
    assert_eq!(snapshot(&store), before, "a backup only reads the store");

    let made = call(&restore, 0);
    check_checkpoint(data(&made).get("checkpoint").unwrap(), checkpoint);
    assert_eq!(snapshot(&new), before, "the restored cell is the old one");
    // A second restore meets a store, and a store is never replaced.
    let refused = call(&restore, 5);
    assert!(refused.stdout.contains("replaces nothing"), "{}", refused.stdout);
    assert_eq!(snapshot(&new), before);

    // Another checkpoint of this cell, and another cell.
    fs::remove_dir_all(&new).unwrap();
    let with = |option: &str, value: &str| {
        let mut words = restore.clone();
        let at = words.iter().position(|word| word == option).unwrap();
        words[at + 1] = value.to_owned();
        words
    };
    let other = call(&with("--root", &"0".repeat(64)), 8);
    refusal(&other, 239);
    effect(&other, "none");
    assert!(!other.stdout.contains(&checkpoint.root.to_hex()), "a refusal does not give the missing digests away");
    refusal(&call(&with("--seq", "1"), 8), 239);
    assert_eq!(call(&with("--cell", "2"), 5).value.get("refusal"), Some(&Json::Null));
    call(&with("--cell", "0"), 2);

    // One changed bit in the file, at its start, in a row and at its end.
    for at in [0, copy.len() / 2, copy.len() - 1] {
        let mut damaged = copy.clone();
        damaged[at] ^= 1;
        fs::write(file, damaged).unwrap();
        refusal(&call(&restore, 8), 222);
        refusal(&call(&back_up, 8), 222);
    }
    fs::write(file, &copy).unwrap();
    assert!(!new.exists() && fs::read_dir(&directory.0).unwrap().count() == 2, "no refusal leaves anything");

    // A folder inside the store, and an interrupted store.
    let inside = store.join("orphans");
    run(&["ledger", "backup", "--store", store.to_str().unwrap(), "--to", inside.to_str().unwrap()], 2);
    fs::write(store.join("staging/pending"), b"interrupted").unwrap();
    let interrupted = call(&back_up, 6);
    refusal(&interrupted, 240);
    effect(&interrupted, "partial_recoverable");
}

#[cfg(unix)]
#[test]
fn preview_retains_non_utf8_orphan_names_without_lossy_replacement() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let (directory, _) = fixture();
    let path = directory.store();
    fs::write(path.join("staging").join(OsString::from_vec(b"odd-\xff".to_vec())), b"uncommitted").unwrap();
    let before = snapshot(&path);
    let response = run(&["ledger", "recover", "--store", path.to_str().unwrap()], 0);
    let Json::Arr(files) = data(&response).get("orphan_files").unwrap() else { panic!("orphan filenames") };
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].get("relative_path"), Some(&Json::Null));
    assert_eq!(files[0].get("encoded_path_hex"), Some(&Json::str("73746167696e672f6f64642dff")));
    assert_eq!(snapshot(&path), before);
}

#[test]
fn corruption_is_never_reported_as_an_interrupted_suffix_or_fixed_by_preview() {
    let (directory, checkpoint) = fixture();
    let path = directory.store();
    let object = fs::read_dir(path.join("objects")).unwrap().next().unwrap().unwrap().path();
    let mut bytes = fs::read(&object).unwrap();
    bytes[0] ^= 1;
    fs::write(object, bytes).unwrap();
    let before = snapshot(&path);
    for verb in ["verify", "recover"] {
        let response = run(&["ledger", verb, "--store", path.to_str().unwrap()], 8);
        refusal(&response, 222);
        effect(&response, "none");
    }
    refusal(&restore(&path, checkpoint, 8), 222);
    refusal(&given("recover-apply", &path, checkpoint, 8), 222);
    assert_eq!(snapshot(&path), before);
}

#[test]
fn held_writer_lock_refuses_readers_without_changing_the_store() {
    let directory = TestDirectory::new();
    let path = directory.store();
    let store = DurableJournal::create(&path, CellId::MIN).unwrap();
    let checkpoint = store.checkpoint().unwrap();
    let before = snapshot(&path);
    for verb in ["verify", "recover"] {
        let response = run(&["ledger", verb, "--store", path.to_str().unwrap()], 6);
        refusal(&response, 224);
        effect(&response, "none");
    }
    refusal(&restore(&path, checkpoint, 6), 224);
    refusal(&given("recover-apply", &path, checkpoint, 6), 224);
    assert_eq!(snapshot(&path), before);
    drop(store);
    run(&["ledger", "verify", "--store", path.to_str().unwrap()], 0);
}

#[test]
fn absent_store_is_foundation_io_and_is_not_implicitly_created() {
    let directory = TestDirectory::new();
    let path = directory.store();
    for verb in ["verify", "recover"] {
        let response = run(&["ledger", verb, "--store", path.to_str().unwrap()], 5);
        assert_eq!(response.value.get("refusal"), Some(&Json::Null));
        effect(&response, "none");
        assert!(!path.exists());
    }
}

#[test]
fn invalid_checkpoint_and_inapplicable_flags_fail_before_any_store_access() {
    let directory = TestDirectory::new();
    let path = directory.store();
    let path = path.to_str().unwrap();
    let zero_hash = "00".repeat(32);
    let valid = [
        "ledger",
        "restore-verify",
        "--store",
        path,
        "--cell",
        "1",
        "--seq",
        "0",
        "--last",
        &zero_hash,
        "--root",
        &zero_hash,
    ];
    for (index, invalid) in [
        (5, "0"),
        (5, "01"),
        (5, "18446744073709551616"),
        (7, "-1"),
        (7, "18446744073709551616"),
        (9, "abcd"),
        (9, "gg"),
        (11, "not-a-hash"),
    ] {
        let mut args = valid.to_vec();
        args[index] = invalid;
        run(&args, 2);
    }
    run(&valid[..10], 2);
    run(&["ledger", "verify"], 2);
    run(&["ledger", "verify", "--store", path, "--seq", "0"], 2);
    run(&["ledger", "verify", "--store", path, "--store", path], 2);
    run(&["ledger", "recover", "--store", path, "--apply"], 2);
    run(&["ledger", "recover", "--store", path, "--force"], 2);
    assert!(!Path::new(path).exists());
}

#[test]
fn all_ledger_schemas_and_doctor_truthfully_describe_the_bounded_surface() {
    for verb in STORE_VERBS.into_iter().chain([Verb::LedgerBackup, Verb::LedgerRestore]) {
        for schema in [verb.spec().input_schema, verb.spec().output_schema] {
            let response = run(&["robot-docs", "schema", schema], 0);
            assert_eq!(data(&response).get("id"), Some(&Json::str(schema)));
            let Json::Arr(fields) = data(&response).get("fields").unwrap() else { panic!("schema fields") };
            assert!(!fields.is_empty());
        }
    }
    let help = run(&["robot-docs", "ledger", "verify"], 0);
    assert!(data(&help).get("notes").is_some_and(|notes| notes.get("ledger_inputs").is_some()));
    let doctor = run(&["doctor"], 4);
    assert_eq!(data(&doctor).get("ledger").unwrap().get("state"), Some(&Json::str("LocalDurableStoreAvailable")));
    let runtime = data(&doctor).get("runtime").unwrap();
    assert_eq!(runtime.get("state"), Some(&Json::str("Integrated")));
    assert_eq!(runtime.get("asupersync_version"), Some(&Json::str("0.7.0")));
    assert_eq!(runtime.get("cx_checkpoint_ok"), Some(&Json::Bool(true)));
    assert_eq!(data(&doctor).get("sealer").unwrap().get("state"), Some(&Json::str("not configured")));
}

#[test]
fn repeated_reads_are_deterministic_and_non_sim_globals_refuse_without_writes() {
    let (directory, _) = fixture();
    let path = directory.store();
    let before = snapshot(&path);
    let args = ["ledger", "verify", "--store", path.to_str().unwrap()];
    assert_eq!(run(&args, 0).stdout, run(&args, 0).stdout);
    for world in ["Real", "Replay", "Shadow"] {
        let response = run(&["--world", world, "ledger", "verify", "--store", path.to_str().unwrap()], 2);
        refusal(&response, 320);
        effect(&response, "none");
    }
    assert_eq!(snapshot(&path), before);
}

#[test]
fn same_path_arguments_bind_changed_checkpoints_and_recovery_previews_to_different_data_hashes() {
    let (directory, _) = fixture();
    let path = directory.store();
    let args = ["ledger", "verify", "--store", path.to_str().unwrap()];
    let before = run(&args, 0);
    let mut writer = DurableJournal::open(&path).unwrap();
    writer
        .append(
            writer.writer(),
            Principal::Service(hash_bytes(b"example-dispatcher")),
            Stream { world: WorldKind::Sim, segment: hash_bytes(b"toy-plant") },
            b"third committed event",
        )
        .unwrap();
    drop(writer);
    let after = run(&args, 0);
    assert_ne!(
        before.value.get("anchor").unwrap().get("data_hash"),
        after.value.get("anchor").unwrap().get("data_hash")
    );

    let preview_args = ["ledger", "recover", "--store", path.to_str().unwrap()];
    let clean = run(&preview_args, 0);
    fs::write(path.join("staging/pending"), b"interrupted proposal").unwrap();
    let interrupted = run(&preview_args, 0);
    assert_ne!(
        clean.value.get("anchor").unwrap().get("data_hash"),
        interrupted.value.get("anchor").unwrap().get("data_hash")
    );
}
