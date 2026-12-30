//! `ledger anchor` on the README's small ledger, which a timestamp authority really signed on 27 December 2026
//! (`tools/week1/anchor_example.py`), and on ledgers that were changed afterwards.

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_ledger::anchor::Anchor;
use fconc_ledger::durable::DurableJournal;
use fconc_ledger::journal::{CellId, Principal, Stream, WorldKind};
use fconc_wire::verbs::Verb;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const ANCHOR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/ledger/toy_anchor.txt");
const TOKEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/ledger/toy_anchor.tsr");
const SIGNED: &str = "2026-12-27T00:30:01.000000Z";
const STORY: [&[u8]; 2] = [b"loaded", b"delivered"];

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("fconc-anchor-{}-{number}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    /// A ledger with these entries, by the names that the README's example uses.
    fn ledger(&self, name: &str, cell: u64, bodies: &[&[u8]]) -> String {
        let path = self.0.join(name);
        let mut store = DurableJournal::create(&path, CellId::new(cell).unwrap()).unwrap();
        append(&mut store, bodies);
        path.to_str().unwrap().to_owned()
    }

    fn file(&self, name: &str, bytes: &[u8]) -> String {
        let path = self.0.join(name);
        fs::write(&path, bytes).unwrap();
        path.to_str().unwrap().to_owned()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn append(store: &mut DurableJournal, bodies: &[&[u8]]) {
    let author = Principal::Service(hash_bytes(b"example-dispatcher"));
    let stream = Stream { world: WorldKind::Sim, segment: hash_bytes(b"toy-plant") };
    for body in bodies {
        store.append(store.writer(), author, stream, body).unwrap();
    }
}

fn run(args: &[&str], exit: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["ledger", "anchor"]).args(args).output().unwrap();
    let said = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(exit), "{args:?}\n{said}");
    Json::parse(said.trim()).unwrap()
}

fn at<'a>(value: &'a Json, path: &str) -> &'a Json {
    path.split('.').fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("no {key} of {path}")))
}

fn text<'a>(value: &'a Json, path: &str) -> &'a str {
    match at(value, path) {
        Json::Str(text) => text,
        other => panic!("{path} is {other:?}"),
    }
}

fn refused(args: &[&str], exit: i32, code: &str, words: &str) {
    let said = run(args, exit);
    assert_eq!(text(&said, "refusal.code"), code);
    assert!(text(&said, "refusal.what").contains(words), "{}", text(&said, "refusal.what"));
}

/// Every file of a folder with its bytes.
fn files(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            let bytes = fs::read(&path).unwrap();
            found.push((path, bytes));
        }
    }
    found.sort();
    found
}

#[test]
fn the_state_that_was_signed_is_found_again_and_later_entries_do_no_harm() {
    let folder = Folder::new();
    let store = folder.ledger("toy", 1, &STORY);
    let before = files(Path::new(&store));

    // Without an anchor it prints the line that was signed, and the request that was sent.
    let said = run(&["--store", &store], 0);
    assert_eq!(format!("{}\n", text(&said, "data.anchor.text")), fs::read_to_string(ANCHOR).unwrap());
    assert_eq!(at(&said, "data.held"), &Json::Null);
    let how = text(&said, "data.authority.how");
    assert!(how.starts_with("mkdir anchor-1-2 && ") && how.contains(text(&said, "data.authority.url")));
    assert!(how.ends_with(" -o anchor-1-2/anchor.tsr"));
    let line = text(&said, "data.anchor.text").to_owned();
    assert_eq!(text(&said, "data.anchor.digest"), Anchor::read(&line).unwrap().digest());

    let said = run(&["--store", &store, "--anchor", ANCHOR, "--token", TOKEN], 0);
    assert_eq!(text(&said, "data.held.signed_by"), SIGNED);
    assert_eq!(text(&said, "data.held.digest"), text(&said, "data.anchor.digest"));
    assert_eq!(text(&said, "data.held.entries_since"), "0");
    assert_eq!(at(&said, "data.held.age_days"), &Json::Null);
    assert_eq!(files(Path::new(&store)), before);

    let mut open = DurableJournal::open(&store).unwrap();
    append(&mut open, &[b"washed", b"returned"]);
    drop(open);
    let said = run(&["--store", &store, "--anchor", ANCHOR, "--token", TOKEN], 0);
    assert_eq!(text(&said, "data.held.entries_since"), "2");
    assert_eq!(text(&said, "data.held.checkpoint.seq"), "2");
    assert_eq!(text(&said, "data.checkpoint.seq"), "4");
    // The next line to be signed is that of the present state.
    assert_ne!(text(&said, "data.anchor.text"), line);
    assert_eq!(text(&said, "data.anchor.text"), text(&run(&["--store", &store], 0), "data.anchor.text"));
}

#[test]
fn the_registrys_examples_run_on_the_readmes_ledger() {
    let folder = Folder::new();
    let store = folder.ledger("toy", 1, &STORY);
    let examples = Verb::LedgerAnchor.spec().examples;
    assert_eq!(examples.len(), 2);
    for (example, age) in examples.iter().zip([None, Some("29")]) {
        let words: Vec<&str> = example.split_whitespace().skip(3).collect();
        let place = |word: &&str| match *word {
            "./toy-ledger" => store.clone(),
            "fixtures/ledger/toy_anchor.txt" => ANCHOR.to_owned(),
            "fixtures/ledger/toy_anchor.tsr" => TOKEN.to_owned(),
            word => word.to_owned(),
        };
        let words: Vec<String> = words.iter().map(place).collect();
        let said = run(&words.iter().map(String::as_str).collect::<Vec<_>>(), 0);
        let held = at(&said, "data.held");
        match age {
            Some(days) => assert_eq!(text(held, "age_days"), days),
            None => assert_eq!(held, &Json::Null),
        }
    }
}

#[test]
fn a_ledger_that_was_written_again_is_found_out() {
    let folder = Folder::new();
    // Each of these is whole in itself, and `ledger verify` has nothing against it.
    let ledgers: [(&str, u64, &[&[u8]]); 6] = [
        ("other-entry", 1, &[b"loaded", b"returned"]),
        ("other-order", 1, &[b"delivered", b"loaded"]),
        ("entry-gone", 1, &[b"loaded"]),
        ("entry-before", 1, &[b"ordered", b"loaded", b"delivered"]),
        ("other-cell", 2, &STORY),
        ("empty", 1, &[]),
    ];
    for (name, cell, bodies) in ledgers {
        let store = folder.ledger(name, cell, bodies);
        let args = ["--store", &store, "--anchor", ANCHOR, "--token", TOKEN];
        refused(&args, 8, "FCONC-REF-239", "does not begin with the 2 entries of cell 1");
        // That matters more than the age of the anchor.
        let late = [&args[..], &["--as-of", "2030-01-01T00:00:00Z", "--within", "1"]].concat();
        refused(&late, 8, "FCONC-REF-239", "does not begin with");
    }
}

#[test]
fn an_answer_to_something_else_is_no_proof() {
    let folder = Folder::new();
    let store = folder.ledger("toy", 1, &STORY);
    let other = folder.ledger("other", 1, &[b"loaded", b"returned"]);
    let line = text(&run(&["--store", &other], 0), "data.anchor.text").to_owned();
    let line = folder.file("other.txt", line.as_bytes());
    refused(
        &["--store", &other, "--anchor", &line, "--token", TOKEN],
        8,
        "FCONC-REF-222",
        "the ledger was not looked at",
    );
    let mut token = fs::read(TOKEN).unwrap();
    *token.last_mut().unwrap() ^= 1;
    let broken = folder.file("broken.tsr", &token);
    refused(&["--store", &store, "--anchor", ANCHOR, "--token", &broken], 8, "FCONC-REF-222", "no timestamp");
    let twice = fs::read_to_string(ANCHOR).unwrap().replace(r#""seq":"#, r#""seq":"1","seq":"#);
    let twice = folder.file("twice.txt", twice.as_bytes());
    refused(&["--store", &store, "--anchor", &twice, "--token", TOKEN], 3, "FCONC-REF-175", "--anchor");
}

#[test]
fn an_old_anchor_is_refused_after_the_registered_days_or_the_given_ones() {
    let folder = Folder::new();
    let store = folder.ledger("toy", 1, &STORY);
    let ask = |more: &[&str], exit| {
        run(&[&["--store", &store, "--anchor", ANCHOR, "--token", TOKEN][..], more].concat(), exit)
    };
    let days = |said: &Json| text(said, "data.held.age_days").to_owned();
    let within = |said: &Json| text(said, "data.held.within_days").to_owned();
    let said = ask(&["--as-of", "2027-01-26T00:30:01Z", "--within", "30"], 0);
    assert_eq!((days(&said), within(&said)), ("30".to_owned(), "30".to_owned()));
    let said = ask(&["--as-of", "2028-12-27T00:30:00Z", "--within", "800"], 0);
    assert_eq!((days(&said), within(&said)), ("730".to_owned(), "800".to_owned()));
    // Without a number of your own it is 31 days, to the second.
    let said = ask(&["--as-of", "2027-01-27T00:30:01Z"], 0);
    assert_eq!((days(&said), within(&said)), ("31".to_owned(), "31".to_owned()));
    let said = ask(&["--as-of", "2027-01-27T00:30:02Z"], 6);
    assert_eq!(text(&said, "refusal.code"), "FCONC-REF-225");
    assert!(text(&said, "refusal.what").contains("more than 31 days"));
    assert!(text(&said, "refusal.what").contains("the registered cadence"));
    // Without a time nothing is judged.
    let said = ask(&[], 0);
    assert_eq!((at(&said, "data.held.age_days"), at(&said, "data.held.within_days")), (&Json::Null, &Json::Null));
    let said = ask(&["--as-of", "2027-01-26T00:30:02Z", "--within", "30"], 6);
    assert_eq!(text(&said, "refusal.code"), "FCONC-REF-225");
    assert!(text(&said, "refusal.what").contains("more than 30 days"));
}

#[test]
fn half_a_question_is_a_usage_error() {
    let folder = Folder::new();
    let store = folder.ledger("toy", 1, &STORY);
    let whole = ["--store", &store, "--anchor", ANCHOR, "--token", TOKEN];
    let line = fs::read_to_string(ANCHOR).unwrap();
    let windows = folder.file("windows.txt", line.replace('\n', "\r\n").as_bytes());
    let nothing = folder.file("nothing.txt", line.replace(r#""seq":"2""#, r#""seq":"0""#).as_bytes());
    let empty = folder.ledger("empty", 1, &[]);
    for (more, words) in [
        (vec!["--store", &store, "--anchor", ANCHOR], "go together"),
        (vec!["--store", &store, "--token", TOKEN], "go together"),
        (vec!["--store", &store, "--within", "30"], "need --anchor"),
        ([&whole[..], &["--within", "30"]].concat(), "--within needs --as-of"),
        ([&whole[..], &["--as-of", "2026-12-27"]].concat(), "a time like"),
        ([&whole[..], &["--as-of", "300000-01-01T00:00:00Z"]].concat(), "a time like"),
        ([&whole[..], &["--as-of", "2027-02-31T00:00:00Z"]].concat(), "a time like"),
        ([&whole[..], &["--as-of", "2026-12-27T00:30:00Z"]].concat(), "before the anchor was signed"),
        ([&whole[..], &["--as-of", "2027-01-01T00:00:00Z", "--within", "4294967296"]].concat(), "number of days"),
        (vec!["--store", &store, "--anchor", TOKEN, "--token", TOKEN], "UTF-8"),
        (vec!["--store", &store, "--anchor", &windows, "--token", TOKEN], "one newline"),
        (vec!["--store", &store, "--anchor", &nothing, "--token", TOKEN], "one newline"),
        (vec!["--store", &empty], "no entries yet"),
        (vec![], "--store"),
    ] {
        let said = run(&more, 2);
        assert!(text(&said, "data.error").contains(words), "{more:?}: {}", text(&said, "data.error"));
    }
    let store = folder.0.join("nowhere").to_str().unwrap().to_owned();
    run(&["--store", &store], 5);
}
