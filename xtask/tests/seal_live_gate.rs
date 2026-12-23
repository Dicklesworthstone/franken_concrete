//! GATE-SEAL-LIVE-01 over the output of test runs: it passes only when a second user's attack ran and was refused.

use fconc_core::gaterec::GateVerdict;
use xtask::CheckRun;
use xtask::sealer_gate::{OWN_USER, SECOND_USER, check_seal_live};

fn ok(names: &[&str]) -> Result<String, String> {
    Ok(names.iter().map(|name| format!("test {name} ... ok\n")).collect())
}

fn failed(run: &CheckRun) -> Vec<&str> {
    assert_eq!((run.verdict(), run.exit()), (GateVerdict::Fail, 8));
    run.violations.iter().map(|v| v.detail.as_str()).collect()
}

#[test]
fn a_pass_needs_the_second_user() {
    let run = check_seal_live(&ok(&OWN_USER), Some(&ok(&SECOND_USER)));
    assert_eq!((run.verdict(), run.exit(), run.steps.len()), (GateVerdict::Pass, 0, OWN_USER.len() + SECOND_USER.len()));

    let run = check_seal_live(&ok(&OWN_USER), None);
    let GateVerdict::NotRun { reason } = run.verdict() else { panic!("{:?}", run.verdict()) };
    assert!(reason.contains("OPEN-SEAL-HOST"), "{reason}");
    assert_eq!(run.exit(), 4);
}

#[test]
fn an_attack_that_got_through_or_did_not_run_fails_even_without_a_second_user() {
    for second in [None, Some(ok(&SECOND_USER))] {
        for word in ["FAILED", "ignored"] {
            let own = ok(&OWN_USER).unwrap().replace(&format!("{} ... ok", OWN_USER[2]), &format!("{} ... {word}", OWN_USER[2]));
            let run = check_seal_live(&Ok(own), second.as_ref());
            assert_eq!(failed(&run), [format!("{}: {word}", OWN_USER[2])]);
        }
    }
    // cargo prints a reason after `ignored`, so the attack that needs a second user never counts by itself.
    let ignored = Ok(format!("test {} ... ignored, needs a sealer that another user runs\n", SECOND_USER[0]));
    assert_eq!(failed(&check_seal_live(&ok(&OWN_USER), Some(&ignored))).len(), 1);
    assert_eq!(failed(&check_seal_live(&ok(&OWN_USER), Some(&Err("cargo could not start".to_owned())))), [
        "cargo could not start"
    ]);
    assert_eq!(failed(&check_seal_live(&Ok(String::new()), None)).len(), OWN_USER.len());
}
