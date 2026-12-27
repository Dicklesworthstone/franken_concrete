//! `fconc quality target` against the answers that `tools/twin/strength_table.py` works out from the same table.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const ANSWERS: &str = include_str!("../../../fixtures/twin/strength_answers.json");
const MIX: [&str; 6] = ["--fc-psi", "4000", "--sd-psi", "600", "--tests", "30"];

fn fconc(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(raw.trim()).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{args:?}: {raw}");
    Json::parse(raw.trim()).unwrap()
}

fn target(args: &[&str], expected: i32) -> Json {
    fconc(&[&["quality", "target"], args].concat(), expected)
}

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key}: {}", value.encode()))
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array expected") };
    values
}

fn text(value: &Json) -> &str {
    let Json::Str(value) = value else { panic!("string expected") };
    value
}

fn number(value: &Json) -> f64 {
    text(value).parse().unwrap()
}

/// What the command says about one mix.
fn told(args: &[&str]) -> Json {
    field(field(&target(args, 0), "data"), "told").clone()
}

fn aim(said: &Json, key: &str) -> f64 {
    number(field(field(said, key), "aim_psi"))
}

#[test]
fn it_gives_the_answers_of_the_program_that_built_the_table() {
    let answers = Json::parse(ANSWERS).unwrap();
    assert_eq!(items(&answers).len(), 12);
    for answer in items(&answers) {
        let args: Vec<&str> = items(field(answer, "args")).iter().map(text).collect();
        let (mine, expected) = (told(&args), field(answer, "data"));
        // Piece by piece, so that a difference is easy to read.
        for key in ["rule", "one_in_100", "yours", "by_aim", "least_cost"] {
            assert_eq!(field(&mine, key), field(expected, key), "{args:?} {key}");
        }
        assert_eq!(&mine, expected, "{args:?}");
    }
}

#[test]
fn the_rules_aim_is_the_one_of_quality_fcr_rounded_up() {
    for (fc, sd, tests) in [("4000", "600", "30"), ("3000", "801", "15"), ("5000", "450", "25"), ("6000", "700", "20")]
    {
        let exact = fconc(&["quality", "fcr", "--fc-psi", fc, "--sd-psi", sd, "--tests", tests], 0);
        let exact = field(field(&exact, "data"), "required_strength");
        let exact = number(field(exact, "numerator")) / number(field(exact, "denominator"));
        let said = told(&["--fc-psi", fc, "--sd-psi", sd, "--tests", tests]);
        assert!((0.0..1.0).contains(&(aim(&said, "rule") - exact)), "{fc} {sd} {tests}: {exact}");
    }
}

#[test]
fn without_options_it_shows_the_tests_behind_it() {
    let response = target(&[], 0);
    let data = field(&response, "data");
    assert_eq!(field(data, "told"), &Json::Null);
    assert_eq!(items(field(data, "needs")).len(), 4);
    for row in items(field(data, "needs")) {
        for kind in ["low_tests", "low_averages"] {
            let of = |key: &str| number(field(field(row, kind), key));
            assert!(of("from") <= of("spreads") && of("spreads") <= of("to"));
        }
    }
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_mix_that_is_only_asked_about_is_not_labelled_as_seen() {
    let response = target(&MIX, 0);
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("CounterfactualInference")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
}

#[test]
fn a_higher_aim_never_tests_low_more_often() {
    for (fc, sd, tests) in [("4000", "600", "30"), ("3000", "1200", "15"), ("9000", "900", "25")] {
        let said = told(&["--fc-psi", fc, "--sd-psi", sd, "--tests", tests]);
        let rows = items(field(&said, "by_aim"));
        assert_eq!(rows[0], *field(&said, "rule"));
        for pair in rows.windows(2) {
            for key in ["low_tests_percent", "low_averages_percent"] {
                assert!(number(field(&pair[1], key)) <= number(field(&pair[0], key)));
            }
            for job in ["jobs_of_10", "jobs_of_30"] {
                for key in ["with_low_tests_percent", "with_low_averages_percent"] {
                    assert!(number(field(field(&pair[1], job), key)) <= number(field(field(&pair[0], job), key)));
                }
            }
        }
        let kept = field(&said, "one_in_100");
        let most = number(field(kept, "low_tests_percent")).max(number(field(kept, "low_averages_percent")));
        assert!((0.95..=1.0).contains(&most), "{fc}: {most}");
        assert!(aim(&said, "one_in_100") > aim(&said, "rule"));
    }
}

#[test]
fn an_aim_of_ones_own_reads_the_same_table() {
    let said = told(&MIX);
    let row = &items(field(&said, "by_aim"))[3];
    let mine = told(&[&MIX[..], &["--mean-psi", text(field(row, "aim_psi"))]].concat());
    assert_eq!(field(&mine, "yours"), row);
    // The specified strength itself: about every other average is below it.
    let bare = told(&[&MIX[..], &["--mean-psi", "4000"]].concat());
    let half = number(field(field(&bare, "yours"), "low_averages_percent"));
    assert!((40.0..70.0).contains(&half), "{half}");
    // Far above everything that was measured nothing is left.
    let high = told(&[&MIX[..], &["--mean-psi", "9000"]].concat());
    assert_eq!(text(field(field(&high, "yours"), "low_tests_percent")), "0.00");
}

#[test]
fn a_record_from_the_cold_months_asks_for_more_in_july() {
    let of = |record: &str, job: &str| told(&[&MIX[..], &["--record-months", record, "--job-month", job]].concat());
    let (spring, summer) = (of("3,4,5", "7"), of("6,7,8", "7"));
    assert!(aim(&spring, "one_in_100") > aim(&summer, "one_in_100") + 300.0);
    // The rule does not know the months, and it stays the least.
    assert_eq!(aim(&spring, "rule"), aim(&summer, "rule"));
    let uneven = ["--fc-psi", "4000", "--sd-psi", "1200", "--tests", "30", "--record-months", "9", "--job-month", "11"];
    let autumn = told(&uneven);
    assert_eq!(field(&autumn, "one_in_100"), field(&autumn, "rule"));
    // Months that are worth the same change nothing, however often they are named.
    assert_eq!(field(&of("7", "7"), "one_in_100"), field(&of("7,7,7", "7"), "one_in_100"));
    assert_eq!(items(field(&spring, "record_months")).iter().map(text).collect::<Vec<_>>(), ["3", "4", "5"]);
    assert_eq!(field(&told(&MIX), "job_month"), &Json::Null);
}

#[test]
fn a_dearer_low_test_is_worth_a_higher_aim_and_the_rule_is_the_least() {
    let ask = |more: &[&str]| {
        let args = [&MIX[..], &["--usd-per-100-psi", "0.97", "--yd3-per-test", "100"], more].concat();
        field(field(&told(&args), "least_cost"), "by_price").clone()
    };
    let rows = ask(&["--low-test-usd", "0,500,5000,50000,500000"]);
    let mut before = 0.0;
    for row in items(&rows) {
        let over = number(field(row, "over_rule_psi"));
        assert!(over >= before);
        before = over;
        let together = number(field(row, "stronger_usd_per_yd3")) + number(field(row, "low_usd_per_yd3"));
        assert!(together <= number(field(row, "low_usd_per_yd3_at_rule")) + 0.011);
        assert!((number(field(row, "stronger_usd_per_yd3")) - over * 0.0097).abs() < 0.0051);
    }
    assert_eq!(text(field(&items(&rows)[0], "over_rule_psi")), "0");
    assert!(before > 500.0);
    // A low average that costs something besides never lowers the aim.
    let both = ask(&["--low-test-usd", "5000", "--low-average-usd", "5000"]);
    assert!(number(field(&items(&both)[0], "over_rule_psi")) > number(field(&items(&rows)[2], "over_rule_psi")));
}

#[test]
fn a_record_that_the_table_does_not_know_is_refused() {
    for (args, said) in [
        (["--fc-psi", "4000", "--sd-psi", "600", "--tests", "14"], "A record of 14 tests"),
        (["--fc-psi", "4000", "--sd-psi", "100", "--tests", "30"], "A deviation of 100 psi is outside"),
        (["--fc-psi", "4000", "--sd-psi", "5000", "--tests", "30"], "A deviation of 5000 psi is outside"),
    ] {
        let response = target(&args, 3);
        let refusal = field(&response, "refusal");
        assert_eq!(text(field(refusal, "code")), "FCONC-REF-190");
        assert!(text(field(refusal, "what")).contains(said), "{}", refusal.encode());
    }
    // No job behind the table lay so far from its record in the year.
    for (record, job, change) in [("1,2,3", "7", "-11.8%"), ("8", "2", "13.5%")] {
        let response = target(&[&MIX[..], &["--record-months", record, "--job-month", job]].concat(), 3);
        let refusal = field(&response, "refusal");
        assert_eq!(text(field(refusal, "code")), "FCONC-REF-190");
        assert!(text(field(refusal, "what")).contains(change), "{}", refusal.encode());
    }
    // Between two lengths the shorter one counts.
    let of = |tests: &str| told(&["--fc-psi", "4000", "--sd-psi", "600", "--tests", tests]);
    assert_eq!(of("22"), of("20"));
    assert_eq!(of("4000"), of("30"));
}

#[test]
fn what_it_does_not_know_is_a_usage_error() {
    for args in [
        &["--fc-psi", "4000"][..],
        &["--fc-psi", "1999", "--sd-psi", "600", "--tests", "30"],
        &["--fc-psi", "4000.5", "--sd-psi", "600", "--tests", "30"],
        &["--fc-psi", "4000", "--sd-psi", "0", "--tests", "30"],
        &["--mean-psi", "5000"],
    ] {
        target(args, 2);
    }
    for more in [
        &["--mean-psi", "3999"][..],
        &["--low-test-usd", "2000"],
        &["--low-test-usd", "2000", "--usd-per-100-psi", "0.97"],
        &["--usd-per-100-psi", "0.97", "--yd3-per-test", "100"],
        &["--low-average-usd", "100"],
        &["--low-test-usd", "2,000,", "--usd-per-100-psi", "0.97", "--yd3-per-test", "100"],
        &["--low-test-usd", "1,2,3,4,5,6,7,8,9", "--usd-per-100-psi", "0.97", "--yd3-per-test", "100"],
        &["--low-test-usd", "2000", "--usd-per-100-psi", "0.975", "--yd3-per-test", "100"],
        &["--low-test-usd", "2000", "--usd-per-100-psi", "0.97", "--yd3-per-test", "0"],
        &["--record-months", "1,2,3"],
        &["--job-month", "7"],
        &["--record-months", "1,13", "--job-month", "7"],
        &["--record-months", "", "--job-month", "7"],
        &["--record-months", "7", "--job-month", "0"],
        &["--air", "40"],
    ] {
        target(&[&MIX[..], more].concat(), 2);
    }
}
