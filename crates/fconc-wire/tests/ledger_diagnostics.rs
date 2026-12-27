//! Existing interrupted publications are visible to ledger readers without widening calculator effects.

use fconc_core::noclaim::NoClaimFlags;
use fconc_core::refusal::RefusalCode;
use fconc_wire::Json;
use fconc_wire::envelope::Envelope;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::{Verb, VerbOutput};

const BUILD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

#[test]
fn every_ledger_result_binds_its_inspected_payload_without_upgrading_the_evidence_clock() {
    let variants: [fn(JsonDocument) -> VerbOutput; 10] = [
        VerbOutput::LedgerVerify,
        VerbOutput::LedgerRestoreVerify,
        VerbOutput::LedgerAnchor,
        VerbOutput::LedgerRecover,
        VerbOutput::LedgerRecoverApply,
        VerbOutput::LedgerBackup,
        VerbOutput::LedgerRestore,
        VerbOutput::ForecastImportPreledger,
        VerbOutput::ForecastRegister,
        VerbOutput::ForecastResults,
    ];
    for wrap in variants {
        let first = Envelope::success(
            wrap(JsonDocument(Json::obj(vec![("checkpoint", Json::str("first snapshot"))]))),
            BUILD,
            b"identical path arguments",
        )
        .to_json();
        let second = Envelope::success(
            wrap(JsonDocument(Json::obj(vec![("checkpoint", Json::str("later snapshot"))]))),
            BUILD,
            b"identical path arguments",
        )
        .to_json();
        assert_ne!(first.get("anchor").unwrap().get("data_hash"), second.get("anchor").unwrap().get("data_hash"));
        assert_eq!(second.get("anchor").unwrap().get("as_of"), Some(&Json::str("0")));
        assert_eq!(second.get("epistemic").unwrap().get("weakest_class"), Some(&Json::str("Assumed")));
        assert_eq!(second.get("epistemic").unwrap().get("origins"), Some(&Json::Arr(vec![Json::str("Synthetic")])));
    }
}

#[test]
fn only_registered_ledger_diagnostics_can_report_an_existing_interrupted_publication() {
    let declared = [
        Verb::LedgerVerify,
        Verb::LedgerRestoreVerify,
        Verb::LedgerAnchor,
        Verb::LedgerRecoverApply,
        Verb::LedgerBackup,
        Verb::LedgerRestore,
        Verb::ForecastImportPreledger,
        Verb::ForecastRegister,
        Verb::ForecastResults,
    ];
    for verb in declared {
        let envelope = Envelope::ledger_failure(
            verb,
            9, // The registered refusal owns the exit, even if the caller supplies the wrong one.
            Some(RefusalCode::InterruptedPublishUnrecovered),
            "existing interruption",
            BUILD,
            b"inspect",
        );
        assert_eq!(envelope.exit(), 6);
        let wire = envelope.to_json();
        assert_eq!(wire.get("status"), Some(&Json::str("refused")));
        assert_eq!(wire.get("refusal").unwrap().get("code"), Some(&Json::str("FCONC-REF-240")));
        assert_eq!(wire.get("effect_state").unwrap().get("state"), Some(&Json::str("partial_recoverable")));
        assert_eq!(wire.get("receipts"), Some(&Json::Arr(Vec::new())));
        let epistemic = wire.get("epistemic").unwrap();
        assert_eq!(epistemic.get("decision_grade"), Some(&Json::Bool(false)));
        assert_eq!(NoClaimFlags::verify(epistemic.get("no_claim").unwrap()), Ok(NoClaimFlags));
    }
    let ordinary = Envelope::failure(
        "ledger verify",
        6,
        Some(RefusalCode::InterruptedPublishUnrecovered),
        "wrong constructor",
        BUILD,
        b"",
    );
    assert_eq!(ordinary.exit(), 8);
    for verb in fconc_wire::verbs::ALL {
        if declared.contains(verb) {
            continue;
        }
        let undeclared = Envelope::ledger_failure(
            *verb,
            6,
            Some(RefusalCode::InterruptedPublishUnrecovered),
            "this verb does not declare an interrupted-publication refusal",
            BUILD,
            b"",
        );
        assert_eq!(undeclared.exit(), 8, "{}", verb.spec().name);
        let wire = undeclared.to_json();
        assert_eq!(wire.get("refusal"), Some(&Json::Null));
        assert_eq!(wire.get("effect_state").unwrap().get("state"), Some(&Json::str("none")));
    }
}

#[test]
fn ledger_diagnostics_never_admit_unknown_effects() {
    for verb in [
        Verb::LedgerVerify,
        Verb::LedgerRestoreVerify,
        Verb::LedgerAnchor,
        Verb::LedgerRecover,
        Verb::LedgerRecoverApply,
        Verb::LedgerBackup,
        Verb::LedgerRestore,
        Verb::ForecastImportPreledger,
        Verb::ForecastRegister,
        Verb::ForecastResults,
    ] {
        for number in [315, 508] {
            let envelope =
                Envelope::ledger_failure(verb, 9, RefusalCode::from_number(number), "invalid effect", BUILD, b"");
            assert_eq!(envelope.exit(), 8);
            assert_eq!(envelope.to_json().get("effect_state").unwrap().get("state"), Some(&Json::str("none")));
        }
    }
}
