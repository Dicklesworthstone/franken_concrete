//! Verify the private journal survives process loss and never returns uncommitted receipts.

use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_ledger::durable::{DurableJournal, StoreError, recover, recovery_plan, verify};
use fconc_ledger::journal::JournalEntry;
use fconc_sealer::SealerConfig;
use fconc_sealer::ipc::{DurableSealer, OpenError};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const COMMIT: &str = r#"{"op":"commit","campaign_id":"c","spec_digest":"0000000000000000000000000000000000000000000000000000000000000001","core_digest":"0000000000000000000000000000000000000000000000000000000000000002","closure_digest":"0000000000000000000000000000000000000000000000000000000000000003","numeric_profile_digest":"0000000000000000000000000000000000000000000000000000000000000004"}"#;
const QUOTE: &str = r#"{"op":"quote","campaign_id":"c","ttl_us":"3600000000"}"#;
const ADMIT: &str = r#"{"op":"admit","request_key":"a","campaign_id":"c","policy_digest":"0000000000000000000000000000000000000000000000000000000000000009","quote_id":"Q-c-000001","spec_digest":"0000000000000000000000000000000000000000000000000000000000000001","core_digest":"0000000000000000000000000000000000000000000000000000000000000002","closure_digest":"0000000000000000000000000000000000000000000000000000000000000003","numeric_profile_digest":"0000000000000000000000000000000000000000000000000000000000000004"}"#;
const FINAL: &str = r#"{"op":"finalize","request_key":"f","admission_key":"a"}"#;
const STATUS: &str = r#"{"op":"status"}"#;

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("fconc-durable-sealer-{}-{n}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn try_open(dir: &Path, key: u8, horizon_us: u64) -> Result<DurableSealer, OpenError> {
    DurableSealer::open(dir, &dir.join("drop"), SealerConfig::for_test([key; 32], horizon_us))
}

/// Results wait for nothing here; the engine's own tests hold them back.
fn open(dir: &Path) -> DurableSealer {
    try_open(dir, 17, 0).unwrap()
}

fn request(service: &mut DurableSealer, req: &str) -> String {
    let (mut client, mut server) = UnixStream::pair().unwrap();
    writeln!(client, "{req}").unwrap();
    service.serve_connection(&mut server).unwrap();
    let mut text = String::new();
    BufReader::new(client).read_line(&mut text).unwrap();
    text.trim_end().to_owned()
}

fn checked(service: &mut DurableSealer, req: &str) -> String {
    let text = request(service, req);
    assert_eq!(Json::parse(&text).unwrap().get("ok"), Some(&Json::Bool(true)), "{text}");
    text
}

fn refused(service: &mut DurableSealer, req: &str, code: &str) {
    let text = request(service, req);
    assert_eq!(Json::parse(&text).unwrap().get("refusal"), Some(&Json::str(code)), "{text}");
}

#[test]
fn worker() {
    let Some(dir) = std::env::var_os("FCONC_TEST_PRIVATE_STORE") else { return };
    let dir = Path::new(&dir);
    let mut service = open(dir);
    let phase = std::env::var("FCONC_TEST_SEALER_PHASE").unwrap();
    if phase == "admit" {
        checked(&mut service, COMMIT);
        checked(&mut service, QUOTE);
        fs::write(dir.join("admission-receipt"), checked(&mut service, ADMIT)).unwrap();
    } else {
        let (mut client, mut server) = UnixStream::pair().unwrap();
        writeln!(client, "{FINAL}").unwrap();
        drop(client);
        // The caller lost its connection before receiving the finalization receipt.
        assert!(service.serve_connection(&mut server).is_err());
    }
    // Deliberately exit without running destructors after the last acknowledgement.
    std::process::exit(0);
}

#[test]
fn restarts_recover_original_receipts_consumed_quotes_and_fencing() {
    let fixture = Fixture::new();
    let dir = &fixture.0;
    let run = |phase| {
        assert!(
            Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "worker"])
                .env("FCONC_TEST_PRIVATE_STORE", dir)
                .env("FCONC_TEST_SEALER_PHASE", phase)
                .status()
                .unwrap()
                .success()
        );
    };
    run("admit");
    let saved = fs::read_to_string(dir.join("admission-receipt")).unwrap();
    {
        let mut service = open(dir);
        assert!(matches!(try_open(dir, 17, 0), Err(OpenError::Store(StoreError::Refused(RefusalCode::WriterFenced)))));
        assert_eq!(checked(&mut service, ADMIT), saved);
        refused(&mut service, &ADMIT.replace("\"a\"", "\"new-key\""), "FCONC-REF-627");
        refused(&mut service, &ADMIT.replace("0009", "0008"), "FCONC-REF-625");
        let next_quote = checked(&mut service, QUOTE);
        assert_eq!(Json::parse(&next_quote).unwrap().get("quote_id"), Some(&Json::str("Q-c-000002")));
    }
    run("final");
    let mut service = open(dir);
    let recovered = checked(&mut service, FINAL);
    assert_eq!(Json::parse(&recovered).unwrap().get("transcript_seq"), Some(&Json::str("5")));
    assert_eq!(checked(&mut service, FINAL), recovered);
    refused(&mut service, &FINAL.replace("\"f\"", "\"other\""), "FCONC-REF-625");
    let status = Json::parse(&checked(&mut service, STATUS)).unwrap();
    assert_eq!(status.get("transcript_seq"), Some(&Json::str("5")));
    drop(service);
    assert_eq!(verify(dir.join("journal-v1")).unwrap().seq, 5);
}

#[test]
fn storage_failure_withholds_new_state_until_recovery_and_retry() {
    let fixture = Fixture::new();
    let dir = &fixture.0;
    let store = dir.join("journal-v1");
    let mut service = open(dir);
    let committed = checked(&mut service, COMMIT);
    fs::write(store.join("staging/pending"), b"interrupted").unwrap();
    refused(&mut service, QUOTE, "FCONC-REF-240");
    refused(&mut service, STATUS, "FCONC-REF-240");
    drop(service);
    assert!(matches!(
        try_open(dir, 17, 0),
        Err(OpenError::Store(StoreError::Refused(RefusalCode::InterruptedPublishUnrecovered)))
    ));
    let plan = recovery_plan(&store).unwrap();
    assert_eq!(plan.checkpoint.seq, 1);
    recover(&store, plan.checkpoint).unwrap();
    let mut service = open(dir);
    assert_eq!(checked(&mut service, COMMIT), committed);
    let quote = Json::parse(&checked(&mut service, QUOTE)).unwrap();
    assert_eq!(quote.get("quote_id"), Some(&Json::str("Q-c-000001")));
}

#[test]
fn restored_store_checks_configuration_and_replays_domain_receipts() {
    let fixture = Fixture::new();
    let dir = &fixture.0;
    let path = dir.join("journal-v1");
    let mut service = open(dir);
    checked(&mut service, COMMIT);
    drop(service);
    for (key, horizon_us) in [(18, 0), (17, 1)] {
        assert!(matches!(
            try_open(dir, key, horizon_us),
            Err(OpenError::Store(StoreError::Refused(RefusalCode::DigestMismatch)))
        ));
    }
    // The opaque storage layer can append a second copy with completely valid CAS and MMR.
    // The private state machine must reject it as a repeated operation, even with intact hashes.
    let mut store = DurableJournal::open(&path).unwrap();
    let journal = store.journal().unwrap();
    let row = JournalEntry::decode(&journal.rows()[0]).unwrap();
    let mut body = Vec::new();
    journal.cas().chunks(row.body, |chunk| body.extend_from_slice(chunk)).unwrap();
    store.append(store.writer(), row.author, row.stream, &body).unwrap();
    drop(store);
    assert_eq!(verify(&path).unwrap().seq, 2);
    assert!(matches!(try_open(dir, 17, 0), Err(OpenError::Store(StoreError::Refused(RefusalCode::DigestMismatch)))));
}

/// `\b` takes two bytes in a request and six in the journal, whose reader allows a record only so much.
#[test]
fn a_token_that_grows_in_the_journal_is_refused_and_the_journal_opens_again() {
    let fixture = Fixture::new();
    let mut service = open(&fixture.0);
    checked(&mut service, COMMIT);
    checked(&mut service, QUOTE);
    let with_token = |token: &str| ADMIT.replacen('{', &format!(r#"{{"token":"{token}","#), 1);
    for token in ["\\b".repeat(12_000), "a".repeat(63), "A".repeat(64), String::new()] {
        refused(&mut service, &with_token(&token), "FCONC-REF-175");
    }
    // A token of the right form that nobody gave out is recorded, and the admission is a discovery.
    let admitted = checked(&mut service, &with_token(&"a".repeat(64)));
    assert_eq!(Json::parse(&admitted).unwrap().get("separation"), Some(&Json::str("unknown-challenge")));
    drop(service);
    assert_eq!(checked(&mut open(&fixture.0), ADMIT), admitted);
}

/// A refusal repeats words of the request. It must fit into a socket's smallest usual buffer of 8 KiB.
#[test]
fn an_answer_stays_short_however_long_the_question_is() {
    let fixture = Fixture::new();
    let mut service = open(&fixture.0);
    let long = "\\b".repeat(30_000);
    for request_line in [format!(r#"{{"op":"{long}"}}"#), format!(r#"{{"op":"status","{long}":"x"}}"#)] {
        let answer = request(&mut service, &request_line);
        assert_eq!(Json::parse(&answer).unwrap().get("ok"), Some(&Json::Bool(false)));
        assert!(answer.len() < 8 * 1024, "{} bytes", answer.len());
    }
}

/// Changes one word inside the recorded request, with the storage layer's own digests made right again.
#[test]
fn a_changed_observation_in_a_well_formed_store_is_refused() {
    let rewritten = |from: &str, to: &str| {
        let (one, two) = (Fixture::new(), Fixture::new());
        let mut service = open(&one.0);
        for request in [COMMIT, QUOTE, ADMIT] {
            checked(&mut service, request);
        }
        drop(service);
        // Copy the rows into a second store, one word changed.
        drop(open(&two.0));
        let source = DurableJournal::open(one.0.join("journal-v1")).unwrap();
        let journal = source.journal().unwrap();
        let mut target = DurableJournal::open(two.0.join("journal-v1")).unwrap();
        for bytes in journal.rows() {
            let row = JournalEntry::decode(bytes).unwrap();
            let mut body = Vec::new();
            journal.cas().chunks(row.body, |chunk| body.extend_from_slice(chunk)).unwrap();
            let (header, record) = body.split_at(5 + 32 + 32);
            let record = String::from_utf8(record.to_vec()).unwrap().replace(from, to);
            target.append(target.writer(), row.author, row.stream, &[header, record.as_bytes()].concat()).unwrap();
        }
        drop(target);
        try_open(&two.0, 17, 0).map(drop)
    };
    assert!(rewritten("nothing of this", "is there").is_ok(), "an exact copy opens");
    for (from, to) in [
        (r#""separation":"no-proof""#, r#""separation":"separated""#),
        (r#""separation":"no-proof""#, r#""separation":"certain""#),
        (r#""now_us":"1"#, r#""now_us":"2"#),
        (r#""now_us":"1"#, r#""now_us":"0"#),
    ] {
        assert!(
            matches!(rewritten(from, to), Err(OpenError::Store(StoreError::Refused(RefusalCode::DigestMismatch)))),
            "{from} -> {to}"
        );
    }
}
