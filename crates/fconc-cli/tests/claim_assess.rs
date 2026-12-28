//! `fconc claim assess` against the ids that `tools/twin/kiln_claims.py` works out from EPA's files, and the refusals
//! that a wrong use of a claim gets.

use fconc_core::blake3::hash_domain;
use fconc_core::gaterec::json::Json;
use std::process::Command;

const CLAIMS: &str = include_str!("../../../archive/twin/kiln_claims.json");
const PLANTS: &str = include_str!("../../../archive/twin/plants.json");
/// EPA's answer was read on the first day, and its workbook on the second.
const READ: &str = "2026-11-30";
const OPENED: &str = "2026-12-23";

fn assess(args: &[&str], exit: i32) -> Json {
    let out = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["claim", "assess"]).args(args).output().unwrap();
    let said = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(exit), "{args:?}: {said}");
    fconc_wire::decode::decode_envelope(said.trim()).unwrap();
    Json::parse(said.trim()).unwrap()
}

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("no {key} in {}", value.encode())))
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("a list: {}", value.encode()) };
    items
}

fn text(value: &Json) -> &str {
    let Json::Str(text) = value else { panic!("a text: {}", value.encode()) };
    text
}

/// The codes of a refusal, first the one that counts, and what it says.
fn refused(args: &[&str]) -> (Vec<u16>, String) {
    let said = assess(args, 3);
    let refusal = at(&said, &["refusal"]);
    let codes = [at(refusal, &["code"])].into_iter().chain(items(at(refusal, &["also_failed"])));
    let codes = codes.map(|code| text(code).strip_prefix("FCONC-REF-").unwrap().parse().unwrap()).collect();
    (codes, text(at(refusal, &["what"])).to_owned())
}

/// The digest of a record under the domain that its kind has.
fn id(domain: &str, record: &Json) -> String {
    hash_domain(domain, record.encode().as_bytes()).to_hex()
}

/// The plants of the table with the number of their kiln report, if they sent one for 2023.
fn plants() -> Vec<(String, Option<Json>)> {
    let (plants, claims) = (Json::parse(PLANTS).unwrap(), Json::parse(CLAIMS).unwrap());
    let kilns = items(at(&claims, &["kilns"]));
    let report = |plant: &Json| {
        let site = at(plant, &["epa"]).get("E-GGRT").map(|site| at(site, &["id"]).clone())?;
        kilns.iter().find(|kiln| *at(kiln, &["ghgrp_id"]) == site).cloned()
    };
    items(at(&plants, &["plants"]))
        .iter()
        .map(|plant| (text(at(plant, &["msha_id"])).to_owned(), report(plant)))
        .collect()
}

#[test]
fn every_plant_has_the_claim_that_the_other_program_made_of_it() {
    let claims = Json::parse(CLAIMS).unwrap();
    let missing = items(at(&claims, &["none_found", "plants"]));
    let (mut with, mut without) = (0, 0);
    for (plant, kiln) in plants() {
        let data = at(&assess(&["--plant", &plant], 0), &["data"]).clone();
        let mine = text(at(&data, &["assessment", "claim"])).to_owned();
        assert_eq!(mine, id("org.frankenconcrete.claim.v1", at(&data, &["claim"])), "{plant}");
        assert_eq!(
            text(at(&data, &["digest"])),
            id("org.frankenconcrete.claim-assessment.v1", at(&data, &["assessment"]))
        );
        let state = text(at(&data, &["assessment", "state"]));
        if let Some(kiln) = kiln {
            with += 1;
            let ids = items(at(&kiln, &["claims"]));
            assert_eq!((mine.as_str(), state), (text(&ids[5]), "Known"), "{plant}");
            assert_eq!(at(&data, &["assessment", "colour"]), &Json::str("Derived"));
            // The check is of this very claim, by the row that the table names.
            assert_eq!(at(&data, &["check", "assessment", "of"]), &Json::Str(mine));
            assert_eq!(at(&data, &["check", "assessment", "agrees"]), &Json::Bool(true));
            let row = format!("row {}:", text(at(&kiln, &["workbook_row"])));
            assert!(text(at(&data, &["check", "place", "locator"])).contains(&row), "{plant}");
            // Three gases by EPA's weights, in a sum of whole micrograms.
            let grams = |tonnes: &Json| -> f64 { text(tonnes).parse().unwrap() };
            let [co2, methane, oxide] = items(at(&kiln, &["tonnes"])) else { panic!("three gases") };
            let sum = grams(co2) + 25.0 * grams(methane) + 298.0 * grams(oxide);
            assert!((grams(at(&data, &["tonnes"])) - sum).abs() < 1e-6 * sum.max(1.0), "{plant}: {sum}");
            // Before the workbook was opened nobody knew how often a figure is misread, and nothing had been checked.
            let early = at(&assess(&["--plant", &plant, "--as-of", READ], 0), &["data"]).clone();
            assert_eq!(text(at(&early, &["assessment", "claim"])), text(&ids[3]), "{plant}");
            assert_eq!((at(&early, &["claim", "risk"]), at(&early, &["check"])), (&Json::Null, &Json::Null));
        } else {
            without += 1;
            let listed = missing.iter().map(items).find(|pair| text(&pair[0]) == plant).unwrap();
            assert_eq!((mine.as_str(), state), (text(&listed[1]), "Unknown"), "{plant}");
            for path in [&["tonnes"][..], &["check"], &["assessment", "colour"]] {
                assert_eq!(at(&data, path), &Json::Null, "{plant} {path:?}");
            }
        }
    }
    // The other 3 of the 91 reports are from plants that have closed since.
    assert_eq!((with, without), (88, 12));
}

#[test]
fn what_may_be_decided_depends_on_the_day() {
    let ask = |day| ["--plant", "2300284", "--for", "decide", "--as-of", day];
    // Nobody had read the report yet, and it told no risk either.
    let (codes, what) = refused(&ask("2026-11-29"));
    assert_eq!(codes, [206, 402]);
    assert_eq!(
        what,
        "It could not be known on 2026-11-29: EPA's answer was read on 2026-11-30. It does not tell its risk, so \
         nothing may be decided by it."
    );
    for day in [READ, "2026-12-22"] {
        assert_eq!(refused(&ask(day)).0, [402], "{day}");
    }
    for day in [OPENED, "2027-06-01"] {
        let said = assess(&ask(day), 0);
        assert_eq!(text(at(&said, &["data", "used_for"])), "decide");
        let Json::Arr(risk) = at(&said, &["data", "claim", "risk"]) else { panic!("it tells its risk") };
        assert!(text(&risk[1]).ends_with(" eps 1/93"));
    }
    // Without a day it is the last one on which something was read.
    let (now, then) = (assess(&["--plant", "2300284"], 0), assess(&["--plant", "2300284", "--as-of", OPENED], 0));
    assert_eq!(at(&now, &["data"]), at(&then, &["data"]));
    assert_eq!(text(at(&now, &["data", "tonnes"])), "2966781.118");
}

#[test]
fn one_wrong_use_has_one_refusal_and_the_rest_beside_it() {
    let reported = ["--plant", "2300284", "--taken-for"];
    let cases = [
        ("reported-co2", 164, "together as CO2, not about the CO2 that the plant reported to EPA."),
        ("reported-n2o", 164, "not about the nitrous oxide that the plant reported to EPA."),
        ("kiln-co2", 405, "That is something else than the CO2 that a kiln gave off: a report is no measurement."),
    ];
    for (name, code, says) in cases {
        let (codes, what) = refused(&[&reported[..], &[name]].concat());
        assert_eq!(codes, [code], "{name}");
        assert!(what.ends_with(says), "{what}");
    }
    // None found is no zero, and it is not about a report.
    let none = ["--plant", "0405976", "--for", "decide"];
    assert_eq!(refused(&none).0, [402, 207]);
    let worst = [&none[..], &["--taken-for", "reported-co2e", "--as-of", "2026-11-01"]].concat();
    let (codes, what) = refused(&worst);
    assert_eq!(codes, [405, 206, 402]);
    assert_eq!(
        what,
        "The claim is about the CO2 that a kiln gave off. That is something else than the three gases that the plant \
         reported to EPA, together as CO2: a report is no measurement. It could not be known on 2026-11-01: EPA's \
         answer was read on 2026-11-30. It does not tell its risk, so nothing may be decided by it."
    );
    // The order in which the options are given changes nothing.
    let turned = ["--as-of", "2026-11-01", "--taken-for", "reported-co2e", "--for", "decide", "--plant", "0405976"];
    assert_eq!(refused(&turned), (codes, what));
    // A refusal that comes before any claim is looked at stands alone, and it has the exit of a wrong call.
    let real = assess(&["--plant", "2300284", "--world", "Real"], 2);
    assert_eq!(text(at(&real, &["refusal", "code"])), "FCONC-REF-320");
    assert!(items(at(&real, &["refusal", "also_failed"])).is_empty());
}

#[test]
fn words_that_are_no_plant_day_or_use_are_named() {
    for (args, says) in [
        (&[][..], "Missing required option --plant"),
        (&["--plant", "9999999"], "No plant has MSHA id \"9999999\"; run fconc twin plants for the ids in this build"),
        (
            &["--plant", "2300284", "--as-of", "2026-02-30"],
            "--as-of \"2026-02-30\" is no day since 1970; write it as 2026-12-23",
        ),
        (
            &["--plant", "2300284", "--as-of", "1969-12-31"],
            "--as-of \"1969-12-31\" is no day since 1970; write it as 2026-12-23",
        ),
        (&["--plant", "2300284", "--for", "sell"], "--for takes show or decide, not \"sell\""),
        (
            &["--plant", "2300284", "--taken-for", "clinker"],
            "--taken-for takes one of reported-co2e, reported-co2, reported-methane, reported-n2o, kiln-co2, not \"clinker\"",
        ),
    ] {
        assert_eq!(text(at(&assess(args, 2), &["data", "error"])), says);
    }
}
