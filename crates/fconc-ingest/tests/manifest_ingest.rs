//! Live offline ingestion verification against the committed `registries/sources.toml` and
//! `archive/first-print/MANIFEST.jsonl` (`BD-003`, `GATE-DATA-02`, `INV-DATA-5`, `INV-DATA-6`).

use fconc_ingest::{SourceRegistry, VerifiedObservation, verify_capture_observations, verify_manifest_rows};
use std::path::Path;

#[test]
fn real_manifest_verifies_against_sources_registry_and_negative_controls_refuse() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    let sources_text = std::fs::read_to_string(repo_root.join("registries/sources.toml")).unwrap();
    let manifest_text = std::fs::read_to_string(repo_root.join("archive/first-print/MANIFEST.jsonl")).unwrap();
    let registry = SourceRegistry::parse_toml(&sources_text);
    assert!(registry.source_ids.len() >= 23, "every source with archived terms");

    let rows = verify_manifest_rows(&manifest_text, &registry, repo_root)
        .expect("committed MANIFEST.jsonl must validate against registries/sources.toml");
    // The original archive ends with its 25th entry, the derived MSHA extract.
    // Later operator polls append to this known-answer prefix.
    let original = manifest_text.lines().take(25).collect::<Vec<_>>().join("\n");
    let baseline = verify_manifest_rows(&original, &registry, repo_root).unwrap();
    assert_eq!(baseline.len(), 24);
    assert!(rows.starts_with(&baseline));

    // Unknown source_id refuses FCONC-REF-250.
    let bad_source = r#"{"schema":"first-print-capture/1","source_id":"UNKNOWN-99","fetch_outcome":"Records","bytes":10,"store":"local","path":"$BIG_SCRATCH/x"}"#;
    assert_eq!(verify_manifest_rows(bad_source, &registry, repo_root).unwrap_err().code, 250);

    // Missing repo object refuses FCONC-REF-272 (INV-DATA-5: no silent stand-in fallback).
    let missing_obj = r#"{"schema":"first-print-capture/1","source_id":"USGS-01","fetch_outcome":"Records","bytes":10,"store":"repo","path":"archive/first-print/does-not-exist.xlsx"}"#;
    assert_eq!(verify_manifest_rows(missing_obj, &registry, repo_root).unwrap_err().code, 272);

    // Unproven TrueZeroRecords and 0-byte Records refuse FCONC-REF-276 (INV-DATA-6).
    let bad_zero = r#"{"schema":"first-print-capture/1","source_id":"EPA-09","fetch_outcome":"TrueZeroRecords","bytes":2,"store":"local","path":"$BIG_SCRATCH/x"}"#;
    assert_eq!(verify_manifest_rows(bad_zero, &registry, repo_root).unwrap_err().code, 276);
    let empty_rec = r#"{"schema":"first-print-capture/1","source_id":"EPA-09","fetch_outcome":"Records","bytes":0,"store":"local","path":"$BIG_SCRATCH/x"}"#;
    assert_eq!(verify_manifest_rows(empty_rec, &registry, repo_root).unwrap_err().code, 276);

    // Duplicate JSON key refuses FCONC-REF-175.
    let dup_key = r#"{"schema":"first-print-capture/1","source_id":"USGS-01","source_id":"USGS-01","fetch_outcome":"Records","bytes":10,"store":"local","path":"$BIG_SCRATCH/x"}"#;
    assert_eq!(verify_manifest_rows(dup_key, &registry, repo_root).unwrap_err().code, 175);

    // Malformed JSON line refuses FCONC-REF-272 (never silently skipped).
    assert_eq!(verify_manifest_rows("{not valid json", &registry, repo_root).unwrap_err().code, 272);

    // Path traversal outside repo root refuses FCONC-REF-272.
    let traversal = r#"{"schema":"first-print-capture/1","source_id":"USGS-01","fetch_outcome":"Records","bytes":10,"store":"repo","path":"../../etc/passwd"}"#;
    assert_eq!(verify_manifest_rows(traversal, &registry, repo_root).unwrap_err().code, 272);

    // Invalid store value refuses FCONC-REF-272.
    let bad_store = r#"{"schema":"first-print-capture/1","source_id":"USGS-01","fetch_outcome":"Records","bytes":10,"store":"s3","path":"bucket/x"}"#;
    assert_eq!(verify_manifest_rows(bad_store, &registry, repo_root).unwrap_err().code, 272);

    // Non-64-hex evidence_sha256 on TrueZeroRecords refuses FCONC-REF-276.
    let bad_ev = r#"{"schema":"first-print-capture/1","source_id":"EPA-09","fetch_outcome":"TrueZeroRecords","bytes":2,"evidence_sha256":"short","store":"local","path":"$BIG_SCRATCH/x"}"#;
    assert_eq!(verify_manifest_rows(bad_ev, &registry, repo_root).unwrap_err().code, 276);

    // Unrecognized schema, RFC 8259 leading-zero numbers, and lone UTF-16 surrogates refuse FCONC-REF-272.
    let bad_schema = r#"{"schema":"first-print-capture/99","source_id":"USGS-01","fetch_outcome":"Records","bytes":10,"store":"local","path":"$BIG_SCRATCH/x"}"#;
    assert_eq!(verify_manifest_rows(bad_schema, &registry, repo_root).unwrap_err().code, 272);
    let leading_zero = r#"{"schema":"first-print-capture/1","source_id":"USGS-01","fetch_outcome":"Records","bytes":010,"store":"local","path":"$BIG_SCRATCH/x"}"#;
    assert_eq!(verify_manifest_rows(leading_zero, &registry, repo_root).unwrap_err().code, 272);
    let lone_surrogate = "{\"schema\":\"first-print-capture/1\",\"source_id\":\"USGS-01\",\"note\":\"\\uD800\",\"fetch_outcome\":\"Records\",\"bytes\":10,\"store\":\"local\",\"path\":\"$BIG_SCRATCH/x\"}";
    assert_eq!(verify_manifest_rows(lone_surrogate, &registry, repo_root).unwrap_err().code, 272);

    // Inline TOML comments after source_id parse cleanly.
    let commented = SourceRegistry::parse_toml("source_id = \"USGS-01\" # primary MIS\n");
    assert!(commented.source_ids.contains("USGS-01"));
}

#[test]
fn a_label_stands_for_registered_sources_only() {
    let label = "[[label]]\nlabel = \"BLS-01..08,14\"\nsources = [\"BLS-01\", \"BLS-14\"]\n";
    let both = SourceRegistry::parse_toml(&format!("source_id = \"BLS-01\"\nsource_id = \"BLS-14\"\n\n{label}"));
    assert_eq!(both.labels["BLS-01..08,14"], ["BLS-01", "BLS-14"]);
    assert!(both.require_registered("BLS-01..08,14").is_ok());
    // One of its sources is missing, it names none, or it is no label at all.
    let one = SourceRegistry::parse_toml(&format!("source_id = \"BLS-01\"\n\n{label}"));
    assert_eq!(one.require_registered("BLS-01..08,14").unwrap_err().code, 250);
    let none = SourceRegistry::parse_toml("[[label]]\nlabel = \"X\"\nsources = []\n");
    assert_eq!(none.require_registered("X").unwrap_err().code, 250);
    assert_eq!(both.require_registered("BLS-01..08").unwrap_err().code, 250);
}


#[test]
fn interrupted_poll_keeps_its_diagnostic_and_does_not_hide_the_next_response() {
    let registry = SourceRegistry::parse_toml("source_id = \"MSHA-01\"");
    let failure = r#"{"schema":"first-print-capture/1","source_id":"MSHA-01","store":null,"captured_at":"2026-12-01T16:18:33Z","captured_unix_us":1796141913000000,"detail":"HTTP 503","fetch_outcome":"QueryOrApiFailure"}"#;
    let response = r#"{"schema":"first-print-capture/1","source_id":"MSHA-01","fetch_outcome":"Records","store":"local","path":"$BIG_SCRATCH/object","bytes":30}"#;
    let manifest = format!("{failure}\n{response}\n");
    let root = Path::new(".");
    let observations = verify_capture_observations(&manifest, &registry, root).unwrap();
    assert!(matches!(&observations[..], [VerifiedObservation::TransportFailure { detail, .. }, VerifiedObservation::Stored(_)] if detail == "HTTP 503"));
    assert_eq!(verify_manifest_rows(&manifest, &registry, root).unwrap().len(), 1);
    for (mutant, code) in [
        (failure.replace("QueryOrApiFailure", "TrueZeroRecords"), 276),
        (failure.replace("HTTP 503", ""), 276),
        (failure.replace(r#""store":null"#, r#""store":null,"path":"lost.zip""#), 272),
        (failure.replace(r#""store":null"#, r#""store":null,"valid_period":"2026-10""#), 273),
    ] {
        assert_eq!(verify_capture_observations(&mutant, &registry, root).unwrap_err().code, code);
    }
}
