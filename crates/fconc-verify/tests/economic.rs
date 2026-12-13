//! The standalone verifier distinguishes hash integrity from economic semantic validity.

use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::econ::{
    DatedCause, DatedDiscount, EconomicEvent, ExactMoney, ExposureKey, ExposureTransition, LossComponent,
    MonetaryBasis, PartyOrProject,
};
use fconc_core::gaterec::json::Json;
use fconc_core::money::{Currency, PriceBasis, PriceYear};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::ConcreteTime;
use fconc_core::units::Rational;
use fconc_ledger::durable::DurableJournal;
use fconc_ledger::economic::{EconomicJournal, Event, Opening, Record};
use fconc_ledger::journal::{CellId, Principal, Stream, WorldKind};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Directory(PathBuf);

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(args: &[&str], expected_exit: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc-verify")).args(args).output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(expected_exit), "{args:?}\n{stdout}");
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    Json::parse(stdout.trim()).unwrap()
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, at: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, files);
            } else {
                files.insert(path.strip_prefix(root).unwrap().to_owned(), fs::read(path).unwrap());
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(root, root, &mut files);
    files
}

#[test]
fn standalone_economic_verification_replays_operands_and_binds_the_independent_checkpoint_without_writes() {
    let directory = Directory(std::env::temp_dir().join(format!("fconc-economic-verify-{}", std::process::id())));
    fs::create_dir(&directory.0).unwrap();
    let path = directory.0.join("economic cell");
    let path_arg = path.to_str().unwrap();
    let segment = hash_bytes(b"economic verifier segment");
    let segment_arg = segment.to_hex();
    let author = Principal::Service(hash_bytes(b"economic verifier author"));
    let basis = MonetaryBasis::new(
        Currency::Cad,
        PriceYear::Real { base_year: 2020, deflator: "captured-CPI".to_owned() },
        PriceBasis::FobPlant,
    );
    let mut writer = EconomicJournal::create(
        &path,
        CellId::MIN,
        segment,
        author,
        Opening { anchor: ConcreteTime::from_micros(0), basis: basis.clone() },
    )
    .unwrap();
    let first = Event {
        id: hash_bytes(b"first operation"),
        event: EconomicEvent::new(
            DatedDiscount::new(ConcreteTime::from_micros(0), Rational::ONE).unwrap(),
            DatedCause::new(hash_bytes(b"cause"), ConcreteTime::from_micros(0)),
            ExposureTransition::Recognize {
                key: ExposureKey::new(
                    hash_bytes(b"placement"),
                    LossComponent::Warranty,
                    ConcreteTime::from_micros(0),
                    ConcreteTime::from_micros(100),
                    PartyOrProject::Project(hash_bytes(b"project")),
                )
                .unwrap(),
                value: ExactMoney::from_major(Rational::new(7, 3).unwrap(), basis).unwrap(),
            },
        ),
    };
    let checkpoint = writer.append(writer.writer(), author, &first).unwrap().checkpoint;
    drop(writer);
    let before = snapshot(&path);
    let cell = checkpoint.cell.to_string();
    let seq = checkpoint.seq.to_string();
    let last = checkpoint.last.to_hex();
    let root = checkpoint.root.to_hex();
    let args = ["economic", path_arg, &segment_arg, "--checkpoint", &cell, &seq, &last, &root];
    let report = run(&args, 0);
    assert_eq!(report.get("verified"), Some(&Json::Bool(true)));
    assert_eq!(report.get("checkpoint_matched"), Some(&Json::Bool(true)));
    assert_eq!(report.get("event_count"), Some(&Json::str("1")));
    assert_eq!(report.get("root"), Some(&Json::Str(root)));
    let money = report.get("money").unwrap();
    assert_eq!(money.get("currency"), Some(&Json::str("CAD")));
    assert_eq!(money.get("basis"), Some(&Json::str("fob_plant")));
    assert_eq!(money.get("price_year").unwrap().get("deflator"), Some(&Json::str("captured-CPI")));
    let totals = report.get("totals_quanta").unwrap();
    assert_eq!(totals.get("open_liability_pv").unwrap().get("numerator"), Some(&Json::str("7000000")));
    assert_eq!(totals.get("open_liability_pv").unwrap().get("denominator"), Some(&Json::str("3")));
    assert_eq!(totals.get("reconciliation_residual").unwrap().get("numerator"), Some(&Json::str("0")));
    let mismatch =
        run(&["economic", path_arg, &segment_arg, "--checkpoint", &cell, "0", &last, &checkpoint.root.to_hex()], 8);
    assert_eq!(mismatch.get("refusal"), Some(&Json::Str(RefusalCode::RestoreFrontierMismatch.to_string())));
    run(&["economic", path_arg, &segment_arg, "--checkpoint", "01", &seq, &last, &checkpoint.root.to_hex()], 2);
    assert_eq!(snapshot(&path), before);

    // An opaque writer can publish valid byte hashes around a forbidden duplicate exposure.
    // Generic integrity verification succeeds; semantic economic verification must refuse.
    let mut opaque = DurableJournal::open(&path).unwrap();
    let renamed = Event { id: ContentHash([99; 32]), event: first.event };
    opaque
        .append(
            opaque.writer(),
            author,
            Stream { world: WorldKind::Sim, segment },
            &Record::Event(renamed).encode().unwrap(),
        )
        .unwrap();
    drop(opaque);
    let before = snapshot(&path);
    assert_eq!(run(&["ledger", path_arg], 0).get("verified"), Some(&Json::Bool(true)));
    let refused = run(&["economic", path_arg, &segment_arg], i32::from(RefusalCode::ExposureDoubleCounted.exit()));
    assert_eq!(refused.get("verified"), Some(&Json::Bool(false)));
    assert_eq!(refused.get("refusal"), Some(&Json::Str(RefusalCode::ExposureDoubleCounted.to_string())));
    assert!(refused.get("totals_quanta").is_none());
    assert_eq!(snapshot(&path), before);
}
