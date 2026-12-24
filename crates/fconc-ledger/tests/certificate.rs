//! FMT-CERT-1 against certificates that `reference/certificate.py` made from answers of the compiled program: this crate
//! has to read them, find the same digests, and refuse every change.

use fconc_core::blake3::ContentHash;
use fconc_core::det::ToolchainPin;
use fconc_core::gaterec::json::Json;
use fconc_core::numprof::DeterminismClass;
use fconc_ledger::certificate::{Answer, Certificate, CertificateError, profile, reference};

const REGISTERED: &str = include_str!("../../../fixtures/certificates/registered.jsonl");
const ONE: &str = include_str!("../../../fixtures/certificates/econ_exposures.json");
const FILE: &[u8] = include_bytes!("../../../fixtures/econ/multi_exposure.json");
const HERE: &str = "x86_64-unknown-linux-gnu";

fn json(text: &str) -> Json {
    Json::parse(text.trim()).expect("JSON")
}

fn read(value: &Json) -> Result<Certificate, CertificateError> {
    Certificate::read(value, HERE)
}

fn code(result: Result<Certificate, CertificateError>) -> Option<u16> {
    result.expect_err("this must be refused").code.map(|code| code.number())
}

/// The certificate with one field replaced, or taken out with `None`.
fn with(name: &str, new: Option<Json>) -> Json {
    let Json::Obj(fields) = json(ONE) else { panic!("an object") };
    let changed = fields.into_iter().filter_map(|(field, old)| match &new {
        _ if field != name => Some((field, old)),
        Some(new) => Some((field, new.clone())),
        None => None,
    });
    Json::Obj(changed.collect())
}

#[test]
fn a_second_implementation_s_certificates_read_back_to_the_byte() {
    let mut commands = std::collections::BTreeSet::new();
    for line in REGISTERED.lines() {
        let certificate = read(&json(line)).unwrap_or_else(|error| panic!("{}: {line}", error.why));
        assert_eq!(certificate.to_json().encode(), line);
        assert!(commands.insert(certificate.command));
    }
    assert!(commands.len() >= 100, "{} commands", commands.len());

    let one = read(&json(ONE)).expect("a certificate");
    assert_eq!(one.command, ["econ", "replay", "--input", "fixtures/econ/multi_exposure.json"]);
    assert_eq!(one.inputs[0].body, reference(FILE));
    assert_eq!(one.root().to_hex(), "9cce5757aea10ff4ff226a21408246f55967baead77cf6cb634effe5fe25ed03");
}

#[test]
fn every_change_after_the_fact_is_refused() {
    let Json::Obj(fields) = json(ONE) else { panic!("an object") };
    for (name, value) in &fields {
        // Without its profile a certificate has a refusal of its own; without another field it is none.
        let left_out = code(read(&with(name, None)));
        match name.as_str() {
            "numeric_profile" => assert_eq!(left_out, Some(241)),
            "anchor" | "limitation" | "certificate" => assert_eq!(left_out, Some(222), "{name}"),
            _ => assert_eq!(left_out, None, "{name}"),
        }
        let changed = match (name.as_str(), value) {
            ("command", _) => Json::Arr(vec![Json::str("quality"), Json::str("fcr")]),
            ("build" | "certificate", _) => Json::Str(ContentHash([7; 32]).to_hex()),
            ("inputs", _) => Json::Arr(Vec::new()),
            ("anchor", _) => Json::str("anchored"),
            ("limitation", _) => Json::str("signed and sealed"),
            // The answer of another size; the classes, the profile and the format are below.
            ("answer", Json::Obj(answer)) => {
                let bytes = |(field, old): &(String, Json)| {
                    (field.clone(), if field == "bytes" { Json::str("11750") } else { old.clone() })
                };
                Json::Obj(answer.iter().map(bytes).collect())
            }
            _ => continue,
        };
        assert_eq!(code(read(&with(name, Some(changed)))), Some(222), "{name}");
    }
    assert_eq!(code(read(&with("format", Some(Json::str("FMT-CERT-2"))))), None);
    let mut more = fields;
    more.push(("approved_by".to_owned(), Json::str("somebody")));
    assert_eq!(code(read(&Json::Obj(more))), Some(222));
}

#[test]
fn a_promise_beyond_the_profile_is_refused() {
    let one = read(&json(ONE)).expect("a certificate");
    // An Exact profile gives more than BitwisePortable asks for, never the other way round.
    let weaker = Certificate { determinism: DeterminismClass::BitwisePortable, ..one.clone() };
    assert_eq!(read(&weaker.to_json()), Ok(weaker));
    let portable = profile(DeterminismClass::BitwisePortable, one.profile.toolchain.clone()).expect("registered");
    assert_eq!(code(read(&Certificate { profile: portable, ..one.clone() }.to_json())), Some(220));
    for class in [DeterminismClass::DeterministicPerIsa, DeterminismClass::ThreadVariant] {
        let refused = profile(class, ToolchainPin::current()).expect_err("only what holds everywhere is registered");
        assert_eq!(refused.code.map(|code| code.number()), Some(220));
    }
    let varies = Certificate { determinism: DeterminismClass::ThreadVariant, ..one };
    assert_eq!(code(read(&varies.to_json())), Some(220));

    // A profile that is changed in one rule is no registered one.
    let edited = json(&ONE.replace("\"fma\":\"Forbidden\"", "\"fma\":\"Allowed\""));
    assert_eq!(code(read(&edited)), Some(241));
}

#[test]
fn a_replay_tells_a_changed_file_from_another_answer() {
    let one = read(&json(ONE)).expect("a certificate");
    assert_eq!(one.same_inputs(&one.inputs), Ok(()));
    let mut now = one.inputs.clone();
    now[0].body = reference(b"{}");
    let changed = one.same_inputs(&now).expect_err("the file changed");
    assert_eq!(changed.code.map(|code| code.number()), Some(222));
    assert!(changed.why.contains("multi_exposure.json"), "{}", changed.why);
    assert!(one.same_inputs(&[]).is_err());

    assert_eq!(one.same_answer(&one.answer, one.build), Ok(()));
    let degraded = Answer { exit: 4, ..one.answer };
    let other = Answer { body: reference(b"another answer"), ..one.answer };
    for answer in [degraded, other] {
        let refused = one.same_answer(&answer, one.build).expect_err("another answer");
        assert_eq!(refused.code.map(|code| code.number()), Some(221));
        assert!(refused.why.contains("the very same program"), "{}", refused.why);
        assert!(one.same_answer(&answer, ContentHash([7; 32])).unwrap_err().why.contains("another build"));
    }
}
