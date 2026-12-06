//! Verify the private journal survives process loss and never returns uncommitted receipts.
#![cfg(unix)]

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

const COMMIT: &str = r#"{"op":"commit","campaign_id":"c","spec_digest":"0000000000000000000000000000000000000000000000000000000000000001"}"#;
const QUOTE: &str = r#"{"op":"quote","campaign_id":"c","now_us":"10","ttl_us":"5"}"#;
const ADMIT: &str = r#"{"op":"admit","request_key":"a","campaign_id":"c","policy_digest":"0000000000000000000000000000000000000000000000000000000000000002","quote_id":"Q-c-000001","now_us":"12"}"#;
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

fn open(dir: &Path) -> DurableSealer {
    DurableSealer::open(dir, SealerConfig::for_test([17; 32], false)).unwrap()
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
        assert!(matches!(
            DurableSealer::open(dir, SealerConfig::for_test([17; 32], false)),
            Err(OpenError::Store(StoreError::Refused(RefusalCode::WriterFenced)))
        ));
        assert_eq!(checked(&mut service, ADMIT), saved);
        refused(&mut service, &ADMIT.replace("\"a\"", "\"new-key\""), "FCONC-REF-627");
        refused(&mut service, &ADMIT.replace("0002", "0003"), "FCONC-REF-625");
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
        DurableSealer::open(dir, SealerConfig::for_test([17; 32], false)),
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
    for wrong_config in [SealerConfig::for_test([18; 32], false), SealerConfig::for_test([17; 32], true)] {
        assert!(matches!(
            DurableSealer::open(dir, wrong_config),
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
    assert!(matches!(
        DurableSealer::open(dir, SealerConfig::for_test([17; 32], false)),
        Err(OpenError::Store(StoreError::Refused(RefusalCode::DigestMismatch)))
    ));
}
