//! The project's own forecast tapes, read, checked and imported; and every way a forecast must not count.

use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_core::sha256::sha256;
use fconc_ledger::durable::verify;
use fconc_ledger::preledger::{Book, ImportError, Standing, import, read};
use fconc_ledger::witness::{Verifier, base64};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

const FIXTURE: &str = include_str!("fixtures/preledger_tokens.json");

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static ID: AtomicU32 = AtomicU32::new(0);
        let name = format!("fconc-preledger-{}-{}", std::process::id(), ID.fetch_add(1, Ordering::Relaxed));
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let (mut files, mut folders) = (BTreeMap::new(), vec![self.0.clone()]);
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    let body = fs::read(&path).unwrap();
                    files.insert(path, body);
                }
            }
        }
        files
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn forecasts() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../archive/forecasts")
}

/// A tape and its witness file.
fn tape(name: &str) -> (String, String) {
    let body = |end: &str| fs::read_to_string(forecasts().join(format!("{name}{end}"))).unwrap();
    (body(".jsonl"), body(".witness.jsonl"))
}

fn text<'a>(row: &'a Json, key: &str) -> &'a str {
    match row.get(key) {
        Some(Json::Str(value)) => value,
        other => panic!("{key}: {other:?}"),
    }
}

/// The line with one of its fields replaced.
fn with(line: &str, key: &str, value: &str) -> String {
    let Json::Obj(mut pairs) = Json::parse(line).unwrap() else { panic!("{line}") };
    pairs.iter_mut().find(|(name, _)| name == key).unwrap().1 = Json::str(value);
    Json::Obj(pairs).encode()
}

/// The forecast's line with `from` replaced in the forecast, and the digest that then belongs to it.
fn rewritten(line: &str, from: &str, to: &str) -> String {
    let row = Json::parse(line).unwrap().get("registration").unwrap().encode();
    let changed = row.replacen(from, to, 1);
    assert_ne!(changed, row, "{from}");
    let digest: String = sha256(changed.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect();
    format!("{{\"registration\":{changed},\"sha256\":\"{digest}\"}}")
}

fn refused(result: Result<Book, ImportError>) -> String {
    let error = result.unwrap_err();
    assert_eq!((error.refusal(), error.exit()), (Some(RefusalCode::DigestMismatch), 8), "{error}");
    error.to_string()
}

#[test]
fn every_forecast_of_the_project_counts() {
    let mut verifier = Verifier::digicert();
    let (mut tapes, mut lanes) = (0, BTreeMap::new());
    for entry in fs::read_dir(forecasts()).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        let Some(name) = name.strip_suffix(".jsonl").filter(|name| !name.ends_with(".witness")) else { continue };
        let (lines, witnesses) = tape(name);
        match read(&lines, &witnesses, &mut verifier) {
            Err(error) => {
                // The sealed test designs, which are no forecasts.
                assert!(name.starts_with("day1") && matches!(error, ImportError::NotATape(_)), "{name}: {error}");
                assert_eq!((error.refusal(), error.exit()), (None, 2));
            }
            Ok(book) => {
                tapes += 1;
                let late = lines.lines().filter(|line| line.contains("\"counted\":\"Late\"")).count();
                for (lane, count) in book.lanes() {
                    assert_eq!((count.registrations, count.late), (lines.lines().count(), late), "{name}");
                    assert_eq!((count.counted, count.unwitnessed), (count.registrations - late, 0), "{name}");
                    assert!(!count.targets.is_empty());
                    lanes.insert(lane.to_owned(), count.registrations);
                }
            }
        }
    }
    assert!(tapes >= 7 && lanes["RL-CON-08"] >= 166, "{tapes} {lanes:?}");
}

/// The lines that `fixtures/preledger_tokens.py` minted, with the verdict of the project's other verifier.
#[test]
fn a_made_up_authority_s_tokens_get_the_reference_s_verdicts() {
    let fixture = Json::parse(FIXTURE).unwrap();
    let root = base64(text(&fixture, "root")).unwrap();
    let digest = text(&fixture, "forecast");
    let tape = tape("rl-con-03").0;
    let first = tape.lines().next().unwrap();
    assert!(first.contains(digest));
    let Some(Json::Arr(lines)) = fixture.get("lines") else { panic!("no lines") };
    let mut verdicts = BTreeMap::new();
    for line in lines {
        let (name, record) = (text(line, "name"), line.get("record").unwrap().encode());
        let mut verifier = Verifier::new("fixture", &root).unwrap();
        let found = match read(first, &record, &mut verifier) {
            Ok(book) => match book.standing(digest).unwrap() {
                Standing::Counted => "Witnessed",
                Standing::Unwitnessed => "Unwitnessed",
                Standing::Late => "Late",
            },
            Err(ImportError::Refused(_)) => "Refused",
            Err(error) => panic!("{name}: {error}"),
        };
        assert_eq!(found, text(line, "verdict"), "{name}");
        *verdicts.entry(found).or_insert(0) += 1;
    }
    assert_eq!(verdicts, BTreeMap::from([("Refused", 10), ("Unwitnessed", 3), ("Witnessed", 4)]));
    // The authority that the project uses knows nothing of these.
    let record = lines[0].get("record").unwrap().encode();
    assert!(refused(read(first, &record, &mut Verifier::digicert())).contains("the timestamp is from"));
    let posing = with(&record, "tsa", "digicert");
    assert!(refused(read(first, &posing, &mut Verifier::digicert())).contains("pinned root"));
}

/// A flipped bit is noticed, or it lies in a part that no signature covers and no answer uses.
#[test]
fn a_damaged_token_never_says_anything_else() {
    let witnesses = tape("rl-con-03").1;
    let line = Json::parse(witnesses.lines().next().unwrap()).unwrap();
    let token = base64(text(&line, "token")).unwrap();
    let hex = text(&line, "registration_sha256");
    let digest: Vec<u8> = (0..32).map(|n| u8::from_str_radix(&hex[2 * n..2 * n + 2], 16).unwrap()).collect();
    let digest: [u8; 32] = digest.try_into().unwrap();
    let nonce = text(&line, "nonce").parse().unwrap();
    let whole = Verifier::digicert().check(&token, &digest, nonce).unwrap();
    let mut noticed = 0;
    for at in (0..token.len()).step_by(29) {
        let mut damaged = token.clone();
        damaged[at] ^= 1 << (at % 8);
        match Verifier::digicert().check(&damaged, &digest, nonce) {
            Ok(stamp) => assert_eq!(stamp, whole, "byte {at}"),
            Err(_) => noticed += 1,
        }
    }
    assert!(noticed * 3 > token.len() / 29 * 2, "{noticed}");
    for cut in [0, 1, token.len() / 2, token.len() - 1] {
        assert!(Verifier::digicert().check(&token[..cut], &digest, nonce).is_err());
    }
    assert!(Verifier::digicert().check(&token, &digest, nonce ^ 1).is_err());
    assert!(Verifier::digicert().check(&token, &[7; 32], nonce).is_err());
}

#[test]
fn an_altered_tape_is_refused_and_an_unsigned_forecast_does_not_count() {
    let mut verifier = Verifier::digicert();
    let (lines, witnesses) = tape("rl-con-01");
    let line: Vec<&str> = lines.lines().take(2).collect();
    let witness = |digest: &str| witnesses.lines().find(|line| line.contains(digest)).unwrap();
    let digests = [0, 1].map(|n| text(&Json::parse(line[n]).unwrap(), "sha256").to_owned());

    // Without its timestamp, a forecast has only its own word for the time.
    let book = read(line[0], "", &mut verifier).unwrap();
    assert_eq!(book.standing(&digests[0]), Some(Standing::Unwitnessed));
    assert_eq!(book.standing(&digests[1]), None);
    assert_eq!(book.get(&digests[0]).unwrap().lane, "RL-CON-01");
    let book = read(line[0], witness(&digests[0]), &mut verifier).unwrap();
    assert_eq!(book.standing(&digests[0]), Some(Standing::Counted));

    let mut whine = |tape: &str, witnesses: &str| refused(read(tape, witnesses, &mut verifier));
    // Another forecast's timestamp, and a timestamp for a forecast that isn't there.
    let borrowed = with(witness(&digests[0]), "registration_sha256", &digests[1]);
    assert!(whine(line[1], &borrowed).contains("another registration"));
    assert!(whine(line[1], witness(&digests[0])).contains("not on the tape"));
    // A changed number, with the old digest and with its own.
    let (from, to) = ("\"level\":\"0.5\",\"value\":\"", "\"level\":\"0.5\",\"value\":\"9");
    assert!(whine(&line[0].replacen(from, to, 1), "").contains("digest"));
    assert!(whine(&rewritten(line[0], from, to), "").contains("cross"));
    // A later cutoff than the lane's rule gives, and a line written after its cutoff that doesn't say so.
    let later = rewritten(line[0], "\"information_cutoff\":\"2026-12-15", "\"information_cutoff\":\"2027-03-15");
    assert!(whine(&later, "").contains("information_cutoff does not follow"));
    let after = rewritten(line[0], "\"recorded_at\":\"2026-12-01", "\"recorded_at\":\"2026-12-16");
    assert!(whine(&after, "").contains("contradict"));
    // Written before its input was fetched.
    let early = rewritten(line[0], "\"recorded_at\":\"2026-12-01", "\"recorded_at\":\"2026-11-01");
    assert!(whine(&early, "").contains("fetched after"));
    // A second forecast of the same series, to pick from once the outcome is known.
    let second = rewritten(line[0], "\"level\":\"0.9\",\"value\":\"", "\"level\":\"0.9\",\"value\":\"1");
    assert!(whine(&format!("{}\n{second}\n", line[0]), "").contains("already has another forecast"));
    // The same value in another spelling, and a line that is something else.
    assert!(whine(&line[0].replacen(':', ": ", 1), "").contains("the one form"));
    assert!(whine(line[0], "{\"schema\":\"preledger-witness/2\"}").contains("neither"));
    assert!(whine(line[0], "{\"schema\":\"preledger-witness/1\"}").contains("the witness file, line 1"));

    let late = rewritten(&after, "\"counted\":\"Unwitnessed\"", "\"counted\":\"Late\"");
    let digest = text(&Json::parse(&late).unwrap(), "sha256").to_owned();
    assert_eq!(read(&late, "", &mut verifier).unwrap().standing(&digest), Some(Standing::Late));
}

#[test]
fn a_cell_keeps_the_original_lines_and_takes_each_once() {
    let scratch = Scratch::new();
    let cell = scratch.0.join("cell");
    let mut verifier = Verifier::digicert();
    let (lines, witnesses) = tape("rl-con-04");
    let (count, stamps) = (lines.lines().count(), witnesses.lines().count());

    // First without timestamps, then with them: the second import brings only what is new.
    let first = import(&cell, &lines, "", &mut verifier).unwrap();
    assert_eq!((first.created, first.registrations, first.timestamps, first.known), (true, count, 0, 0));
    assert_eq!(first.book.lanes()["RL-CON-04"].unwitnessed, count);
    let second = import(&cell, &lines, &witnesses, &mut verifier).unwrap();
    assert_eq!((second.created, second.registrations, second.timestamps, second.known), (false, 0, stamps, count));
    assert_eq!((second.checkpoint.seq, second.book.lanes()["RL-CON-04"].counted), (2, count));
    let again = import(&cell, &lines, &witnesses, &mut verifier).unwrap();
    assert_eq!((again.registrations, again.timestamps, again.known), (0, 0, count + stamps));
    assert_eq!(again.checkpoint, second.checkpoint);
    assert_eq!(verify(&cell).unwrap(), second.checkpoint);
    let stored: Vec<u8> = scratch.files().into_values().flatten().collect();
    let first_line = lines.lines().next().unwrap().as_bytes();
    assert!(stored.windows(first_line.len()).any(|part| part == first_line), "the line is there as it was written");

    // Another lane joins; a rewritten forecast doesn't, and leaves every byte as it was.
    let (other, others) = tape("rl-con-07-rmx");
    let third = import(&cell, &other, &others, &mut verifier).unwrap();
    assert_eq!(third.checkpoint.seq, 3);
    assert_eq!(third.book.lanes().keys().copied().collect::<Vec<_>>(), ["RL-CON-04", "RL-CON-07"]);
    let before = scratch.files();
    let changed =
        rewritten(lines.lines().next().unwrap(), "\"level\":\"0.9\",\"value\":\"", "\"level\":\"0.9\",\"value\":\"1");
    let error = import(&cell, &changed, "", &mut verifier).unwrap_err();
    assert_eq!(error.refusal(), Some(RefusalCode::DigestMismatch));
    assert_eq!(scratch.files(), before);

    // Nor does a refused tape leave a new cell behind.
    let unused = scratch.0.join("unused");
    let borrowed = with(others.lines().next().unwrap(), "nonce", "1");
    assert!(import(&unused, &other, &borrowed, &mut verifier).is_err());
    assert!(!unused.exists());
}
