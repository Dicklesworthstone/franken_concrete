//! `check-certificates` (GATE-LEDGER-01): what it lets pass and what it names. The command itself runs the real `fconc`;
//! here its findings are made up.

use xtask::cert_gate::{Found, LEAST, Replayed, check_certificates, kernel_users};

fn replayed(number: usize, wrong: Option<&str>) -> Replayed {
    Replayed {
        command: format!("quality fcr --fc-psi {}", 3000 + number),
        certified_on: "x86_64-unknown-linux-gnu".to_owned(),
        same_program: false,
        wrong: wrong.map(str::to_owned),
    }
}

fn good() -> Found {
    Found {
        stored: LEAST,
        restored_wrong: None,
        registered: (0..LEAST).map(|number| replayed(number, None)).collect(),
        examples: vec![replayed(0, None)],
        refused: 1,
        left_out: 9,
        plants: [221, 222, 222, 220, 241, 239, 222].map(|code| ("a break".to_owned(), code, Some(code))).to_vec(),
        fresh: String::new(),
    }
}

fn names(found: &Found, users: &[String]) -> Vec<&'static str> {
    check_certificates(found, users).violations.iter().map(|violation| violation.name).collect()
}

#[test]
fn certificates_that_replay_pass() {
    let run = check_certificates(&good(), &[]);
    assert!(run.violations.is_empty() && run.exit() == 0, "{:?}", run.violations);
    let registered = &run.arith.iter().find(|(name, _)| name == "registered").expect("a line").1;
    assert!(registered.contains("100 of them made by another build"), "{registered}");
    let restored = &run.arith.iter().find(|(name, _)| name == "restored").expect("a line").1;
    assert!(restored.contains("100 certificates in it, nothing differs"), "{restored}");
}

#[test]
fn every_way_to_fail_is_named() {
    let mut found = good();
    found.registered[7] = replayed(7, Some("exit 8: another answer"));
    let run = check_certificates(&found, &[]);
    assert_eq!(run.violations.len(), 1);
    assert_eq!(run.violations[0].name, "CertificateDoesNotReplay");
    assert_eq!(run.violations[0].detail, "fconc quality fcr --fc-psi 3007: exit 8: another answer");
    assert_eq!(run.exit(), 8);

    // A command that is registered twice counts once.
    let mut found = good();
    found.registered[7] = replayed(8, None);
    assert_eq!(names(&found, &[]), ["TooFewCertificates"]);

    // A restored ledger with another history, and one that lost a certificate.
    let mut found = good();
    found.restored_wrong = Some("the restored ledger has another checkpoint".to_owned());
    assert_eq!(names(&found, &[]), ["RestoredLedgerDiffers"]);
    let mut found = good();
    found.stored += 1;
    assert_eq!(names(&found, &[]), ["RestoredLedgerDiffers"]);

    let mut found = good();
    found.examples.push(replayed(1, Some("exit 5: no file")));
    assert_eq!(names(&found, &[]), ["CommandWithoutCertificate"]);
    found.examples.clear();
    assert_eq!(names(&found, &[]), ["CommandWithoutCertificate"]);

    // Accepted, refused with another code, and never planted.
    let mut found = good();
    found.plants[0].2 = None;
    found.plants[1].2 = Some(221);
    assert_eq!(names(&found, &[]), ["PlantedBreakAccepted", "PlantedBreakAccepted"]);
    found.plants = Vec::new();
    assert_eq!(names(&found, &[]), ["PlantedBreakAccepted"]);

    assert_eq!(names(&good(), &["a line".to_owned()]), ["FloatBehindAnExactPromise"]);
}

#[test]
fn a_command_that_reaches_floating_point_is_found() {
    let file = |path: &str, text: &str| (path.to_owned(), text.to_owned());
    let found = kernel_users(&[
        file("crates/fconc-cli/src/app/twin.rs", "use fconc_core::twin::Disclosure;\n"),
        file("crates/fconc-core/src/twin.rs", "use crate::acceptance::stats::quantize;\n"),
        file("crates/fconc-cli/src/app/mix.rs", "let a = 1;\nlet z = fconc_core::acceptance::stats::quantile(p);\n"),
        file("crates/fconc-cli/src/app/load.rs", "#[cfg(test)]\nuse fconc_core::twin::Disclosure;\n"),
        file("crates/fconc-cli/tests/twin.rs", "use fconc_core::twin::Disclosure;\n"),
        file("crates/fconc-world/src/a.rs", "use fconc_core::{twin::Disclosure, units};\nlet twin = 1;\n"),
        file(
            "crates/fconc-world/src/b.rs",
            "use fconc_core::{\n    refusal::RefusalCode,\n    capest,\n};\nlet twin = 1;\n",
        ),
        file("crates/fconc-world/src/c.rs", "use fconc_core::{conf, units::Rational as R};\nlet identity = 1;\n"),
        // A digest calculates nothing, but whoever takes it together with something else may.
        file("crates/fconc-cli/src/app/d.rs", "use fconc_core::identity::ClusterId;\n"),
        file("crates/fconc-cli/src/app/e.rs", "use fconc_core::identity::{ClusterId, score};\n"),
        file("crates/fconc-cli/src/app/f.rs", "use fconc_core::identity;\n"),
    ]);
    assert_eq!(found.len(), 5, "{found:?}");
    assert!(found[0].starts_with("crates/fconc-cli/src/app/mix.rs:2: "), "{found:?}");
    assert!(found[1].starts_with("crates/fconc-world/src/a.rs:1: "), "{found:?}");
    assert!(found[2].starts_with("crates/fconc-world/src/b.rs:3: "), "{found:?}");
    assert!(found[3].starts_with("crates/fconc-cli/src/app/e.rs:1: "), "{found:?}");
    assert!(found[4].starts_with("crates/fconc-cli/src/app/f.rs:1: "), "{found:?}");
}
