//! FX-GATEREC-01 (plan §36.2; BD-090): a gate record recomputes byte-identically from its run log alone, an edited
//! record or log fails, and the harness runs a gate's positive and negative e2e and writes both records.
//!
//! The gate exercised here is real: it checks the lifted BLAKE3 against known answers from `b3sum` (an
//! independent implementation). Its positive case uses the true table; its negative case plants one wrong digest,
//! which the gate must catch. Files are written under Cargo's per-test temp dir and left there for inspection.
//! Run with `--nocapture` to see the summary log.

use fconc_core::blake3::hash_bytes;
use fconc_core::det::ToolchainPin;
use fconc_core::gaterec::harness::{GateSpec, HarnessError, Summary, run_case, run_pair};
use fconc_core::gaterec::json::Json;
use fconc_core::gaterec::{GateRecError, GateRecord, GateRun, GateVerdict, verify};
use std::path::{Path, PathBuf};

/// A subset of tests/blake3_kat.rs's b3sum 1.8.7 vectors: empty, one chunk, a chunk boundary, a deep tree.
const VECTORS: &[(usize, &str)] = &[
    (0, "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"),
    (1024, "42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7"),
    (1025, "d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444"),
    (102400, "bc3e3d41a1146b069abffad3c0d44860cf664390afce4d9661f7902e7943e085"),
];
/// When the vectors were captured: 2026-11-29T00:00:00Z.
const CAPTURED_UNIX_US: i64 = 1_795_910_400_000_000;

fn table(planted: bool) -> Vec<(usize, String)> {
    let mut t: Vec<(usize, String)> = VECTORS.iter().map(|&(n, h)| (n, h.to_owned())).collect();
    if planted {
        // The planted defect: the last hex digit of the 1025-byte vector is changed.
        let h = &mut t[2].1;
        let last = if h.ends_with('4') { '5' } else { '4' };
        h.pop();
        h.push(last);
    }
    t
}

/// The gate: hash each pattern input and compare with the table. Pass rule: zero mismatches.
fn kat_gate(run: &mut GateRun, table: &[(usize, String)]) -> GateVerdict {
    let text: String = table.iter().map(|(n, h)| format!("{n} {h}\n")).collect();
    run.input("b3sum-1.8.7/vectors.txt", text.as_bytes(), CAPTURED_UNIX_US);
    let mut wrong = 0usize;
    for (n, want) in table {
        let input: Vec<u8> = (0..*n).map(|i| (i % 251) as u8).collect();
        let got = hash_bytes(&input).to_hex();
        let verdict = if &got == want { "match" } else { "MISMATCH" };
        wrong += usize::from(&got != want);
        run.step(&format!("len-{n}"), &format!("{verdict}: computed {got}, table {want}"));
    }
    run.arith("mismatches", &format!("{wrong} of {} vectors differ; pass rule: 0", table.len()));
    if wrong == 0 { GateVerdict::Pass } else { GateVerdict::Fail }
}

fn spec() -> GateSpec {
    GateSpec {
        gate: "FX-GATEREC-01".to_owned(),
        leg: "M0".to_owned(),
        command: ["cargo", "test", "-p", "fconc-core", "--test", "fx_gaterec_01"].map(str::to_owned).to_vec(),
        toolchain: ToolchainPin::current(),
    }
}

fn fresh_dir(name: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let dir = base.join(format!("{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn read(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn edit(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
    let s = String::from_utf8(bytes.to_vec()).unwrap();
    assert_eq!(s.matches(from).count(), 1, "{from:?} must occur exactly once");
    s.replacen(from, to, 1).into_bytes()
}

#[test]
fn fx_gaterec_01_end_to_end() {
    let dir = fresh_dir("fx-gaterec-01");
    let pair = run_pair(&dir, &spec(), |r| kat_gate(r, &table(false)), |r| kat_gate(r, &table(true)))
        .unwrap_or_else(|e| panic!("{e}"));
    let (pos, neg) = (&pair.positive, &pair.negative);
    eprintln!("records: {} and {}", pos.record_path.display(), neg.record_path.display());

    // Both records were written, and each recomputes byte-identically from its run log read back from disk.
    assert_eq!(pos.record.verdict, GateVerdict::Pass);
    assert_eq!(neg.record.verdict, GateVerdict::Fail);
    for o in [pos, neg] {
        let (rec, log) = (read(&o.record_path), read(&o.log_path));
        assert_eq!(GateRecord::from_run_log(&log).unwrap().encode(), rec, "{}", o.case);
        assert_eq!(verify(&rec, &log).unwrap(), o.record);
        assert_eq!(hash_bytes(&rec), o.record_digest);
        assert_eq!(o.record.toolchain, ToolchainPin::current());
        assert_eq!(o.record.inputs.len(), 1);
        assert_eq!(o.record.arithmetic.len(), 1);
        assert_eq!(o.record.run_log.events, 1 + 1 + VECTORS.len() as u64 + 1 + 1);
    }
    let (pos_rec, pos_log) = (read(&pos.record_path), read(&pos.log_path));
    let (neg_rec, neg_log) = (read(&neg.record_path), read(&neg.log_path));
    assert!(String::from_utf8(neg_log.clone()).unwrap().contains("\"name\":\"len-1025\",\"detail\":\"MISMATCH"));

    // A record checked against another run's log fails.
    assert!(matches!(verify(&pos_rec, &neg_log), Err(GateRecError::LogDigestMismatch { .. })));

    // An edited record fails: the negative case's Fail rewritten to Pass, on disk.
    let forged = edit(&neg_rec, "{\"kind\":\"Fail\"}", "{\"kind\":\"Pass\"}");
    let forged_path = dir.join("forged-verdict.gaterec.json");
    std::fs::write(&forged_path, &forged).unwrap();
    assert!(matches!(verify(&read(&forged_path), &neg_log), Err(GateRecError::RecordMismatch { .. })));

    // An edited log fails: the mismatch rewritten as a match, and the verdict flipped with it.
    let mut doctored =
        edit(&neg_log, "\"name\":\"len-1025\",\"detail\":\"MISMATCH", "\"name\":\"len-1025\",\"detail\":\"match");
    doctored = edit(&doctored, "{\"kind\":\"Fail\"}", "{\"kind\":\"Pass\"}");
    let doctored_path = dir.join("doctored.runlog.jsonl");
    std::fs::write(&doctored_path, &doctored).unwrap();
    assert!(matches!(verify(&neg_rec, &read(&doctored_path)), Err(GateRecError::LogDigestMismatch { .. })));

    // Reordered and truncated logs are refused on their own terms, before any record is consulted.
    let lines: Vec<&[u8]> = pos_log.split_inclusive(|b| *b == b'\n').collect();
    let mut swapped = lines.clone();
    swapped.swap(2, 3);
    assert!(matches!(
        GateRecord::from_run_log(&swapped.concat()),
        Err(GateRecError::Invalid { what, .. }) if what.starts_with("seq ")
    ));
    assert!(GateRecord::from_run_log(&lines[..lines.len() - 1].concat()).is_err());

    // The summary log binds each record by digest. A forger who rewrites log and record together produces a
    // self-consistent pair, but not the record the summary cites.
    let mut summary = Summary::new();
    summary.add(pos);
    summary.add(neg);
    let summary_path = dir.join("summary.jsonl");
    summary.write(&summary_path).unwrap();
    let text = String::from_utf8(read(&summary_path)).unwrap();
    eprint!("summary log ({}):\n{text}", summary_path.display());
    let rows: Vec<Json> = text.lines().map(|l| Json::parse(l).unwrap()).collect();
    assert_eq!(rows.len(), 2);
    for (row, o) in rows.iter().zip([pos, neg]) {
        assert_eq!(row.get("gate"), Some(&Json::str("FX-GATEREC-01")));
        assert_eq!(row.get("verdict"), Some(&Json::str(o.record.verdict.kind())));
        assert_eq!(row.get("record_blake3"), Some(&Json::str(&hash_bytes(&read(&o.record_path)).to_hex())));
    }
    let rewritten = GateRecord::from_run_log(&doctored).unwrap().encode();
    assert!(verify(&rewritten, &doctored).is_ok());
    assert_ne!(Some(&Json::str(&hash_bytes(&rewritten).to_hex())), rows[1].get("record_blake3"));
}

#[test]
fn the_harness_names_the_gate_and_step_that_failed() {
    let dir = fresh_dir("fx-gaterec-01-unexpected");
    // A positive case fed the planted table must not pass silently.
    let err = run_pair(&dir, &spec(), |r| kat_gate(r, &table(true)), |r| kat_gate(r, &table(true))).unwrap_err();
    match err {
        HarnessError::UnexpectedVerdict { gate, case, expected, got, step } => {
            assert_eq!(
                (gate.as_str(), case.as_str(), expected, got.as_str()),
                ("FX-GATEREC-01", "positive", "Pass", "Fail")
            );
            assert_eq!(step, "arith mismatches");
        }
        other => panic!("expected UnexpectedVerdict, got {other}"),
    }
    // Both records were written before the verdicts were checked.
    assert!(dir.join("FX-GATEREC-01__M0__positive.gaterec.json").is_file());
    assert!(dir.join("FX-GATEREC-01__M0__negative.gaterec.json").is_file());
    // A negative case that misses its planted defect fails too.
    let err = run_pair(&dir, &spec(), |r| kat_gate(r, &table(false)), |r| kat_gate(r, &table(false))).unwrap_err();
    assert!(matches!(err, HarnessError::UnexpectedVerdict { ref case, expected: "Fail", .. } if case == "negative"));
    assert!(matches!(run_case(&dir, &spec(), "../escape", |_| GateVerdict::Pass), Err(HarnessError::BadCaseName(_))));
}

#[test]
fn a_rerun_writes_identical_bytes() {
    let (a, b) = (fresh_dir("fx-gaterec-01-rerun-a"), fresh_dir("fx-gaterec-01-rerun-b"));
    let x = run_case(&a, &spec(), "positive", |r| kat_gate(r, &table(false))).unwrap();
    let y = run_case(&b, &spec(), "positive", |r| kat_gate(r, &table(false))).unwrap();
    assert_eq!(read(&x.log_path), read(&y.log_path));
    assert_eq!(read(&x.record_path), read(&y.record_path));
}

/// Golden bytes (ADR-LEDGER-02): tests/golden/sample.* were written by hand from the format, with digests from
/// `b3sum 1.8.7`, not generated by this crate. The writer must produce the log exactly, and the record recomputed
/// from it must equal the golden record.
#[test]
fn golden_run_log_and_record() {
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let (g_vec, g_log, g_rec) = (
        read(&golden.join("sample.vectors.txt")),
        read(&golden.join("sample.runlog.jsonl")),
        read(&golden.join("sample.gaterec.json")),
    );
    let pin = ToolchainPin::from_rustc_release("1.95.0", "2026-04-14", "x86_64-unknown-linux-gnu");
    let cmd: Vec<String> = ["fconc", "gate", "run", "FX-GATEREC-01"].map(str::to_owned).to_vec();
    let mut run = GateRun::start("FX-GATEREC-01", "M0", &cmd, pin).unwrap();
    run.input("vectors.txt", &g_vec, 1_764_374_400_000_000);
    run.seed("world", 42);
    run.step("len-0", "match");
    run.arith("mismatches", "0 of 1 vectors differ; pass rule: 0");
    let done = run.finish(GateVerdict::Pass).unwrap();
    assert_eq!(String::from_utf8(done.log).unwrap(), String::from_utf8(g_log.clone()).unwrap());
    assert_eq!(String::from_utf8(done.record_bytes).unwrap(), String::from_utf8(g_rec.clone()).unwrap());
    assert!(verify(&g_rec, &g_log).is_ok());
    assert_eq!(hash_bytes(&g_rec).to_hex(), "7ab3fd134623022ffc546f1eba7036ba860ede568822a10077d98aa8258af9cd");
}
