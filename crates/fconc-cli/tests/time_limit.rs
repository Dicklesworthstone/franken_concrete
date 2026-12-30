//! `--timeout-s`: a command that plays many days or years ends at its time and tells no part of an answer (plan §30.6,
//! BD-008). The unit tests of `app/limit.rs` count the steps without a clock.

use fconc_core::gaterec::json::Json;
use fconc_wire::verbs::ALL;
use std::process::Command;

fn fconc(line: &str, exit: i32) -> Json {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/");
    let words: Vec<String> = line.split_whitespace().map(|word| word.replace('@', folder)).collect();
    let out = Command::new(env!("CARGO_BIN_EXE_fconc")).args(&words).output().unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(exit), "{line}: {said}");
    fconc_wire::decode::decode_envelope(said.trim()).unwrap();
    Json::parse(said.trim()).unwrap()
}

fn data(said: &Json) -> &Json {
    said.get("data").expect("an envelope has data")
}

fn error(said: &Json) -> &str {
    let Some(Json::Str(text)) = data(said).get("error") else { panic!("no error in {}", said.encode()) };
    text
}

/// 5,000 days with two planning dispatchers take far more than a second.
#[test]
fn a_long_comparison_ends_at_its_time() {
    let long = "gym compare --days 5000 --first punctual --second punctual --timeout-s 1";
    for line in [long.to_owned(), format!("certify {long}")] {
        let said = fconc(&line, 3);
        let Json::Obj(fields) = data(&said) else { panic!("data is an object") };
        assert_eq!(fields.len(), 1, "a part of an answer: {}", said.encode());
        assert!(error(&said).contains("after 1 s") && error(&said).contains("--timeout-s"), "{}", error(&said));
        assert!(said.get("refusal").expect("a refusal").encode().contains("FCONC-REF-624"), "{}", said.encode());
    }
}

/// The certificate names the seconds that its command had. A replay does not hold itself to them.
#[test]
fn a_replay_takes_the_time_it_needs() {
    let command = "gym compare --days 3 --timeout-s 60";
    let saved = concat!(env!("CARGO_TARGET_TMPDIR"), "/time-limit-certificate.json");
    std::fs::write(saved, fconc(&format!("certify {command}"), 0).encode()).unwrap();
    let said = fconc(&format!("replay --certificate {saved}"), 0);
    assert!(data(&said).get("command").expect("the command").encode().contains("\"60\""), "{}", said.encode());
}

/// With time enough the option changes nothing in the answer.
#[test]
fn more_time_gives_the_same_answer() {
    let line = "kiln year --input @kiln_year/cold_region.json";
    assert_eq!(data(&fconc(&format!("{line} --timeout-s 3600"), 0)), data(&fconc(line, 0)));
}

#[test]
fn the_commands_that_take_seconds_are_the_registered_ones() {
    let timed: Vec<&str> =
        ALL.iter().map(|verb| verb.spec()).filter(|x| x.timeout_s.is_some()).map(|x| x.name).collect();
    assert_eq!(timed, ["kiln year", "kiln stock", "mill bill", "mill year", "gym compare", "gym day"]);
    for name in timed {
        let said = fconc(&format!("{name} --timeout-s 0"), 2);
        assert!(error(&said).contains("--timeout-s takes whole seconds from 1 to 86400"), "{name}: {}", error(&said));
    }
    let said = fconc("mill hours --input @mill/hours.json --timeout-s 5", 2);
    assert!(error(&said).contains("--timeout-s"), "{}", error(&said));
}
