//! Unit tests for FMT-GATEREC-1. The on-disk, end-to-end fixture is `tests/fx_gaterec_01.rs`.

use super::*;

fn pin() -> ToolchainPin {
    ToolchainPin::from_rustc_release("1.95.0", "2026-04-14", "aarch64-apple-darwin")
}

fn cmd() -> Vec<String> {
    ["cargo", "test", "-p", "fconc-core"].iter().map(|s| (*s).to_owned()).collect()
}

/// A run that uses every event kind.
fn sample(verdict: GateVerdict) -> Finished {
    let mut run = GateRun::start("GATE-LEDGER-01", "M0", &cmd(), pin()).unwrap();
    run.input("certs/batch-01.bin", b"hundred certificates", 1_764_000_000_000_000);
    run.seed("world", u64::MAX);
    run.step("replay", "100 of 100 certificates replayed; \"quoted\" and\nmultiline");
    run.arith("mismatches", "0 of 100 = 0 <= 0 allowed");
    run.finish(verdict).unwrap()
}

fn verdicts() -> Vec<GateVerdict> {
    vec![
        GateVerdict::Pass,
        GateVerdict::Fail,
        GateVerdict::InsufficientEvidence { design: "FMT-POWER-1/GATE-LEDGER-01".to_owned() },
        GateVerdict::NotRun { reason: "data clock: RY2025 not yet published".to_owned() },
    ]
}

#[test]
fn every_verdict_recomputes_byte_identically() {
    for v in verdicts() {
        let f = sample(v.clone());
        assert_eq!(f.record.verdict, v);
        let again = GateRecord::from_run_log(&f.log).unwrap();
        assert_eq!(again.encode(), f.record_bytes);
        assert_eq!(verify(&f.record_bytes, &f.log).unwrap(), f.record);
    }
}

#[test]
fn the_record_holds_what_the_format_requires() {
    let f = sample(GateVerdict::Pass);
    let r = &f.record;
    assert_eq!((r.gate.as_str(), r.leg.as_str()), ("GATE-LEDGER-01", "M0"));
    assert_eq!(r.command, cmd());
    assert_eq!(r.inputs.len(), 1);
    assert_eq!(r.inputs[0].blake3, crate::blake3::hash_bytes(b"hundred certificates"));
    assert_eq!(r.inputs[0].captured_unix_us, 1_764_000_000_000_000);
    assert_eq!(r.seeds, vec![Seed { name: "world".to_owned(), value: u64::MAX }]);
    assert_eq!(r.toolchain, pin());
    assert_eq!(r.arithmetic.len(), 1);
    assert_eq!(r.run_log.blake3, crate::blake3::hash_bytes(&f.log));
    assert_eq!(r.run_log.bytes, f.log.len() as u64);
    assert_eq!(r.run_log.events, 6);
    let text = String::from_utf8(f.record_bytes.clone()).unwrap();
    assert!(text.starts_with("{\"format\":\"FMT-GATEREC-1\",\"version\":1,\"gate\":\"GATE-LEDGER-01\""));
    assert!(text.ends_with("}\n") && text.matches('\n').count() == 1);
}

#[test]
fn the_same_run_writes_the_same_bytes() {
    let (a, b) = (sample(GateVerdict::Pass), sample(GateVerdict::Pass));
    assert_eq!((a.log, a.record_bytes), (b.log, b.record_bytes));
}

fn replace_once(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
    let s = String::from_utf8(bytes.to_vec()).unwrap();
    assert_eq!(s.matches(from).count(), 1, "{from:?} must occur once");
    s.replacen(from, to, 1).into_bytes()
}

#[test]
fn an_edited_record_fails() {
    let f = sample(GateVerdict::Fail);
    let forged = replace_once(&f.record_bytes, "{\"kind\":\"Fail\"}", "{\"kind\":\"Pass\"}");
    assert!(matches!(verify(&forged, &f.log), Err(GateRecError::RecordMismatch { .. })));
    let seed = replace_once(&f.record_bytes, "18446744073709551615", "18446744073709551614");
    assert!(matches!(verify(&seed, &f.log), Err(GateRecError::RecordMismatch { .. })));
    let mut extra = f.record_bytes.clone();
    extra.insert(extra.len() - 1, b' ');
    assert!(matches!(verify(&extra, &f.log), Err(GateRecError::RecordMismatch { .. })));
    let other = sample(GateVerdict::Pass);
    assert!(matches!(verify(&other.record_bytes, &f.log), Err(GateRecError::LogDigestMismatch { .. })));
}

#[test]
fn an_edited_log_fails() {
    let f = sample(GateVerdict::Fail);
    // A verdict flipped in the log no longer matches the digest the record names.
    let flipped = replace_once(&f.log, "{\"kind\":\"Fail\"}", "{\"kind\":\"Pass\"}");
    assert!(matches!(verify(&f.record_bytes, &flipped), Err(GateRecError::LogDigestMismatch { .. })));
    // So does an edited step, which the record holds only through that digest.
    let step = replace_once(&f.log, "100 of 100", "99 of 100");
    assert!(matches!(verify(&f.record_bytes, &step), Err(GateRecError::LogDigestMismatch { .. })));
    // A truncated log is refused on its own terms.
    let lines: Vec<&[u8]> = f.log.split_inclusive(|b| *b == b'\n').collect();
    let truncated: Vec<u8> = lines[..lines.len() - 1].concat();
    assert_eq!(GateRecord::from_run_log(&truncated), Err(invalid(Loc::Log, "no verdict: the run did not finish")));
}

fn refuse(log: &str) -> GateRecError {
    GateRecord::from_run_log(log.as_bytes()).unwrap_err()
}

const START: &str = "{\"seq\":0,\"ev\":\"start\",\"gate\":\"GATE-X-01\",\"leg\":\"M0\",\"command\":[\"x\"],\
                     \"toolchain\":{\"channel\":\"Stable\",\"version\":\"1.95.0\",\"target\":\"t\"}}";

fn log(lines: &[&str]) -> String {
    lines.iter().map(|l| format!("{l}\n")).collect()
}

#[test]
fn malformed_logs_are_refused_with_their_line() {
    let pass = |seq: u64| format!("{{\"seq\":{seq},\"ev\":\"verdict\",\"verdict\":{{\"kind\":\"Pass\"}}}}");
    let seed = |seq: u64, name: &str| format!("{{\"seq\":{seq},\"ev\":\"seed\",\"name\":\"{name}\",\"value\":1}}");
    assert_eq!(log(&[START, &pass(1)]).len(), START.len() + pass(1).len() + 2);
    assert!(GateRecord::from_run_log(log(&[START, &pass(1)]).as_bytes()).is_ok());

    assert_eq!(refuse(""), invalid(Loc::Log, "empty run log: no start event"));
    assert_eq!(refuse(START), invalid(Loc::Log, "the last line has no newline"));
    assert_eq!(refuse(&log(&[START, "", &pass(1)])), invalid(Loc::LogLine(2), "empty line"));
    assert_eq!(refuse(&log(&[&pass(0)])), invalid(Loc::LogLine(1), "the first event must be start"));
    assert_eq!(refuse(&log(&[START])), invalid(Loc::Log, "no verdict: the run did not finish"));
    assert_eq!(refuse(&log(&[START, &pass(2)])), invalid(Loc::LogLine(2), "seq 2, expected 1"));
    assert_eq!(refuse(&log(&[START, &pass(1), &seed(2, "a")])), invalid(Loc::LogLine(3), "event after the verdict"));
    assert_eq!(
        refuse(&log(&[START, &START.replace("\"seq\":0", "\"seq\":1"), &pass(2)])),
        invalid(Loc::LogLine(2), "second start event")
    );
    assert_eq!(
        refuse(&log(&[START, &seed(1, "a"), &seed(2, "a"), &pass(3)])),
        invalid(Loc::LogLine(3), "seed \"a\" given twice")
    );
    assert_eq!(
        refuse(&log(&[&START.replace(",\"leg\"", ", \"leg\""), &pass(1)])),
        GateRecError::NonCanonical { at: Loc::LogLine(1) }
    );
    assert!(matches!(refuse(&log(&[START, "{\"seq\":1,"])), GateRecError::Json { at: Loc::LogLine(2), .. }));
    assert_eq!(
        refuse(&log(&[START, "{\"seq\":1,\"ev\":\"note\"}"])),
        invalid(Loc::LogLine(2), "unknown event \"note\"")
    );
    assert!(matches!(
        refuse(&log(&[START, "{\"seq\":1,\"ev\":\"seed\",\"name\":\"a\",\"value\":1,\"x\":2}"])),
        GateRecError::Invalid { at: Loc::LogLine(2), .. }
    ));
    assert!(matches!(
        refuse(&log(&[START, "{\"seq\":1,\"ev\":\"seed\",\"name\":\"a\",\"value\":-1}"])),
        GateRecError::Invalid { at: Loc::LogLine(2), .. }
    ));
    let upper = format!(
        "{{\"seq\":1,\"ev\":\"input\",\"name\":\"a\",\"blake3\":\"{}\",\"captured_unix_us\":0}}",
        "AF1349B9F5F9A1A6A0404DEA36DCC9499BCB25C9ADC112B7CC9A93CAE41F3262"
    );
    assert!(matches!(refuse(&log(&[START, &upper, &pass(2)])), GateRecError::Invalid { at: Loc::LogLine(2), .. }));
    assert!(matches!(
        refuse(&log(&[&START.replace("GATE-X-01", "gate-x"), &pass(1)])),
        GateRecError::Invalid { at: Loc::LogLine(1), .. }
    ));
    assert!(matches!(
        refuse(&log(&[START, "{\"seq\":1,\"ev\":\"verdict\",\"verdict\":{\"kind\":\"NotRun\",\"reason\":\"\"}}"])),
        GateRecError::Invalid { at: Loc::LogLine(2), .. }
    ));
    assert_eq!(GateRecord::from_run_log(&[0xff, b'\n']), Err(GateRecError::NotUtf8 { at: Loc::Log }));
}

#[test]
fn the_writer_refuses_what_the_reader_refuses() {
    assert!(GateRun::start("not a gate", "M0", &cmd(), pin()).is_err());
    assert!(GateRun::start("GATE-X-01", "", &cmd(), pin()).is_err());
    assert!(GateRun::start("GATE-X-01", "M0", &[], pin()).is_err());
    let mut run = GateRun::start("GATE-X-01", "M0", &cmd(), pin()).unwrap();
    run.input("a", b"1", 0);
    run.input("a", b"2", 0);
    assert_eq!(run.finish(GateVerdict::Pass).unwrap_err(), invalid(Loc::LogLine(3), "input \"a\" read twice"));
    let run = GateRun::start("GATE-X-01", "M0", &cmd(), pin()).unwrap();
    assert!(run.finish(GateVerdict::InsufficientEvidence { design: String::new() }).is_err());
}

#[test]
fn gate_ids() {
    for ok in ["GATE-LEDGER-01", "FX-GATEREC-01", "B6-ACC-01", "GATE-REVIEW-01-CONC", "GATE-X-a1"] {
        assert!(gate_id(ok.to_owned(), Loc::Record).is_ok(), "{ok}");
    }
    for bad in ["GATE", "gate-x", "GATE-", "GATE--01", "-GATE-01", "GATE-0 1", "6B-ACC-01"] {
        assert!(gate_id(bad.to_owned(), Loc::Record).is_err(), "{bad}");
    }
}

#[test]
fn claimed_log_digest_reads_only_canonical_records() {
    let f = sample(GateVerdict::Pass);
    assert_eq!(GateRecord::claimed_log_digest(&f.record_bytes).unwrap(), f.record.run_log.blake3);
    assert!(GateRecord::claimed_log_digest(b"{\"format\":\"OTHER\"}\n").is_err());
    assert!(GateRecord::claimed_log_digest(&f.record_bytes[..f.record_bytes.len() - 1]).is_err());
}
