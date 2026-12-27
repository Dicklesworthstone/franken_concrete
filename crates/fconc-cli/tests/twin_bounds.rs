//! End-to-end supplied twin bounds, physical infeasibility and independent original-row proof checks.

use fconc_core::gaterec::json::Json;
use fconc_core::solver::lp::{Certificate, Program, Row};
use fconc_core::units::Rational as R;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

const INPUT: &str = include_str!("../../../fixtures/twin/district_bounds.json");
const CAPACITIES: &str = include_str!("../../../fixtures/twin/capacity_bounds.json");

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key}: {}", value.encode()))
}

fn field_mut<'a>(value: &'a mut Json, key: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("object expected") };
    &mut fields.iter_mut().find(|(name, _)| name == key).unwrap().1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array expected") };
    values
}

fn items_mut(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(values) = value else { panic!("array expected") };
    values
}

fn text(value: &Json) -> &str {
    let Json::Str(value) = value else { panic!("string expected") };
    value
}

fn q(value: &Json) -> R {
    R::new(text(field(value, "numerator")).parse().unwrap(), text(field(value, "denominator")).parse().unwrap())
        .unwrap()
}

fn path(name: &str, raw: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("twin-bounds-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    path
}

fn run_raw(name: &str, raw: &str, expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc"))
        .args(["twin", "bounds", "--input"])
        .arg(path(name, raw))
        .output()
        .unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(&raw).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{raw}");
    let value = Json::parse(&raw).unwrap();
    assert_eq!(field(&value, "exit"), &Json::Int(i128::from(expected)));
    assert_ne!(expected, 1);
    value
}

fn run(name: &str, input: &Json, expected: i32) -> Json {
    run_raw(name, &input.encode(), expected)
}

fn refusal(value: &Json, code: u16) {
    assert!(field(value, "refusal").encode().contains(&format!("FCONC-REF-{code}")), "{}", value.encode());
}

fn certificate(value: &Json) -> Certificate {
    let weights = items(field(value, "row_multipliers")).iter().map(|m| q(field(m, "weight"))).collect();
    match text(field(value, "kind")) {
        "Optimal" => Certificate::Optimal {
            point: items(field(value, "point")).iter().map(|p| q(field(p, "quantity"))).collect(),
            weights,
            cost: q(field(value, "minimized_objective")),
        },
        "Farkas" => Certificate::Infeasible { weights },
        other => panic!("unexpected proof {other}"),
    }
}

fn program(data: &Json, result: &Json, negate: bool) -> Program {
    Program {
        cost: items(field(result, "coefficients"))
            .iter()
            .map(|x| {
                let value = q(x);
                if negate { value.checked_neg().unwrap() } else { value }
            })
            .collect(),
        rows: items(field(data, "constraints"))
            .iter()
            .map(|r| Row {
                a: items(field(r, "coefficients")).iter().map(q).collect(),
                limit: q(field(r, "upper_bound")),
            })
            .collect(),
    }
}

#[test]
fn fixture_reports_exact_intervals_and_independently_verifiable_certificates() {
    let first = run_raw("district", INPUT, 0);
    assert_eq!(first, run_raw("district", INPUT, 0));
    let data = field(&first, "data");
    assert_eq!(text(field(data, "scope")), "Sim");
    assert_eq!(text(field(data, "input_digest")), fconc_core::blake3::hash_bytes(INPUT.as_bytes()).to_hex());
    assert_eq!(items(field(data, "supplied_disclosures")).len(), 3);
    assert_eq!(items(field(data, "fitted_provenance_clusters")).len(), 2);
    assert_eq!(items(field(data, "constraints")).len(), 5);
    let expected = [(800, 1500), (500, 1200), (2000, 2000), (-400, 1000), (0, 1000)];
    for (result, (lower, upper)) in items(field(data, "results")).iter().zip(expected) {
        assert_eq!(text(field(result, "state")), "CertifiedBounds");
        let interval = field(result, "interval");
        assert_eq!((q(field(interval, "lower")), q(field(interval, "upper"))), (R::integer(lower), R::integer(upper)));
        let min = program(data, result, false);
        let max = program(data, result, true);
        let min_proof = certificate(field(result, "minimum_certificate"));
        let max_proof = certificate(field(result, "negative_maximum_certificate"));
        min.verify(&min_proof).unwrap();
        max.verify(&max_proof).unwrap();
        assert_eq!(field(result, "posterior_contraction"), &Json::Null);
        assert_eq!(text(field(result, "empirical_calibration")), "NotAssessed");
    }
    let results = items(field(data, "results"));
    assert_eq!(text(field(field(&results[2], "data_identifiability"), "state")), "IdentifiedFunctional");
    assert_eq!(text(field(field(&results[3], "data_identifiability"), "state")), "UnidentifiedDirection");
    // C is identified by its likelihood, but its noisy observation did not become an exact point.
    assert_eq!(text(field(field(&results[4], "data_identifiability"), "state")), "IdentifiedFunctional");
    assert_eq!(field(field(&first, "epistemic"), "decision_grade"), &Json::Bool(false));
    assert_eq!(text(field(field(&first, "epistemic"), "weakest_class")), "Assumed");
}

#[test]
fn infeasible_totals_retain_a_farkas_proof_and_no_identified_result() {
    let mut input = Json::parse(INPUT).unwrap();
    for row in &mut items_mut(field_mut(&mut input, "disclosures"))[..2] {
        *field_mut(row, "value") = Json::str("3000");
    }
    let envelope = run("infeasible", &input, 0);
    let data = field(&envelope, "data");
    for result in items(field(data, "results")) {
        assert_eq!(text(field(result, "state")), "InfeasibleCertified");
        assert_eq!(field(result, "interval"), &Json::Null);
        assert_eq!(field(result, "data_identifiability"), &Json::Null);
        assert_eq!(text(field(result, "refusal")), "FCONC-REF-454");
        program(data, result, false).verify(&certificate(field(result, "certificate"))).unwrap();
    }
}

#[test]
fn budget_exhaustion_cannot_turn_unproven_endpoints_into_identified_sets() {
    let mut input = Json::parse(INPUT).unwrap();
    *field_mut(&mut input, "max_pivots_per_endpoint") = Json::str("0");
    let envelope = run("no-feasible-yet", &input, 4);
    for result in items(field(field(&envelope, "data"), "results")) {
        assert_eq!(text(field(result, "state")), "Incomplete");
        assert_eq!(text(field(result, "feasibility")), "NotEstablished");
        assert_eq!(field(result, "interval"), &Json::Null);
        assert_eq!(field(result, "data_identifiability"), &Json::Null);
        assert_eq!(text(field(result, "refusal")), "FCONC-REF-451");
    }
    *field_mut(&mut input, "disclosures") = Json::Arr(vec![]);
    let envelope = run("feasible-without-optimality", &input, 4);
    for result in items(field(field(&envelope, "data"), "results")) {
        assert_eq!(text(field(result, "feasibility")), "VerifiedFeasible");
        assert_eq!(field(result, "interval"), &Json::Null);
        assert_eq!(field(result, "data_identifiability"), &Json::Null);
    }
}

#[test]
fn provenance_noise_conflicts_negative_limits_and_unbounded_request_sizes_refuse() {
    let mut input = Json::parse(INPUT).unwrap();
    *field_mut(&mut items_mut(field_mut(&mut input, "disclosures"))[1], "noise_variance") = Json::str("1");
    refusal(&run("conflicting-noise", &input, 3), 455);
    let mut input = Json::parse(INPUT).unwrap();
    *field_mut(&mut items_mut(field_mut(&mut input, "assets"))[0], "upper") = Json::str("-1");
    refusal(&run("negative-capacity", &input, 3), 455);
    let mut input = Json::parse(INPUT).unwrap();
    *field_mut(&mut input, "max_pivots_per_endpoint") = Json::str("4097");
    refusal(&run("per-solve-limit", &input, 3), 455);
    *field_mut(&mut input, "max_pivots_per_endpoint") = Json::str("4096");
    refusal(&run("aggregate-limit", &input, 3), 455);
}

#[test]
fn scope_exactness_and_unknown_fields_cannot_be_silently_coerced() {
    let mut input = Json::parse(INPUT).unwrap();
    *field_mut(field_mut(&mut input, "basis"), "unit") = Json::str("ShortTon");
    refusal(&run("ton-basis", &input, 3), 162);
    let mut input = Json::parse(INPUT).unwrap();
    *field_mut(field_mut(&mut input, "basis"), "quantity") = Json::str("NameplateRate");
    refusal(&run("quantity-basis", &input, 3), 166);
    let mut input = Json::parse(INPUT).unwrap();
    *field_mut(field_mut(&mut input, "basis"), "period_end_us") = Json::str("0");
    refusal(&run("empty-period", &input, 3), 171);
    let mut input = Json::parse(INPUT).unwrap();
    *field_mut(&mut items_mut(field_mut(&mut input, "assets"))[0], "upper") = Json::Int(1500);
    refusal(&run("numeric-quantity", &input, 3), 175);
    let mut input = Json::parse(INPUT).unwrap();
    let Json::Obj(fields) = field_mut(&mut input, "basis") else { unreachable!() };
    fields.push(("invented".into(), Json::Bool(true)));
    run("unknown-basis-field", &input, 2);
    let duplicate = INPUT.replacen("\"upper\": \"1500\"", "\"upper\": \"1500\", \"upper\": \"1\"", 1);
    refusal(&run_raw("duplicate-key", &duplicate, 3), 175);
}

#[test]
fn large_fractional_quantities_keep_their_original_precision() {
    let mut input = Json::parse(INPUT).unwrap();
    *field_mut(&mut input, "assets") =
        Json::Arr(vec![Json::obj(vec![("id", Json::str("large")), ("upper", Json::str("9007199254740993.5"))])]);
    *field_mut(&mut input, "disclosures") = Json::Arr(vec![]);
    *field_mut(&mut input, "functionals") =
        Json::Arr(vec![Json::obj(vec![("id", Json::str("large")), ("coefficients", Json::Arr(vec![Json::str("1")]))])]);
    let envelope = run("large-exact", &input, 0);
    let result = &items(field(field(&envelope, "data"), "results"))[0];
    assert_eq!(q(field(field(result, "interval"), "upper")), R::new(18014398509481987, 2).unwrap());
}

fn intervals(envelope: &Json) -> Vec<(R, R)> {
    items(field(field(envelope, "data"), "results"))
        .iter()
        .map(|result| {
            let interval = field(result, "interval");
            (q(field(interval, "lower")), q(field(interval, "upper")))
        })
        .collect()
}

/// Two of the four figures are totals of a year of 7,920 hours: 990,000 t is 3,000 t a day, and 2,310,000 t is 7,000.
#[test]
fn a_years_total_becomes_a_daily_rate_through_the_hours_that_its_source_states() {
    let by_total = run_raw("capacities", CAPACITIES, 0);
    let day = |n: i128| R::integer(n);
    assert_eq!(
        intervals(&by_total),
        [(day(2000), day(3300)), (day(1700), day(3000)), (day(700), day(2000)), (day(7000), day(7000))]
    );
    let years = field(field(&by_total, "data"), "capacity_years");
    assert_eq!(years, &Json::Arr(vec![Json::str("2021"), Json::str("2023")]));

    // The same file with those two figures as rates gives the same constraints and the same answers.
    let mut input = Json::parse(CAPACITIES).unwrap();
    for (list, row, key, rate) in [("assets", 1, "upper", "3000"), ("disclosures", 0, "value", "7000")] {
        let row = &mut items_mut(field_mut(&mut input, list))[row];
        *field_mut(row, key) = Json::str(rate);
        let Json::Obj(fields) = row else { unreachable!() };
        fields.retain(|(name, _)| name != "measure");
    }
    let by_rate = run("capacities-as-rates", &input, 0);
    for key in ["constraints", "results"] {
        assert_eq!(field(field(&by_total, "data"), key), field(field(&by_rate, "data"), key));
    }
    // Three plants that cannot make the district's figure get a proof of that, as with output, and no interval.
    let short = run_raw("capacities-too-small", &CAPACITIES.replacen("\"3300\"", "\"300\"", 1), 0);
    for result in items(field(field(&short, "data"), "results")) {
        assert_eq!(text(field(result, "state")), "InfeasibleCertified");
        program(field(&short, "data"), result, false).verify(&certificate(field(result, "certificate"))).unwrap();
    }
    // A question about output names no year, and its answer has none.
    assert_eq!(field(field(&run_raw("output-has-no-years", INPUT, 0), "data"), "capacity_years"), &Json::Null);
}

/// A copy of the district's figure as a rate stands beside the total: one source, told twice. Its variance is that of
/// the total over the square of 330 days, and any other one contradicts it.
#[test]
fn a_variance_goes_with_the_square_of_the_days() {
    for (case, copied, exit) in [("same", "4", 0), ("linear", "1320", 3), ("untouched", "435600", 3)] {
        let mut input = Json::parse(CAPACITIES).unwrap();
        let rows = items_mut(field_mut(&mut input, "disclosures"));
        *field_mut(&mut rows[0], "noise_variance") = Json::str("435600");
        let mut copy = rows[0].clone();
        for (key, value) in [("id", "district-in-a-day"), ("value", "7000"), ("noise_variance", copied)] {
            *field_mut(&mut copy, key) = Json::str(value);
        }
        let Json::Obj(fields) = &mut copy else { unreachable!() };
        fields.retain(|(name, _)| name != "measure");
        rows.push(copy);
        let envelope = run(&format!("variance-{case}"), &input, exit);
        if exit == 0 {
            assert_eq!(items(field(field(&envelope, "data"), "fitted_provenance_clusters")).len(), 1);
        } else {
            refusal(&envelope, 455);
        }
    }
}

#[test]
fn a_capacity_that_is_not_in_the_basiss_measure_is_refused_and_not_converted() {
    for (case, from, to, code) in [
        ("cement", "\"product\": \"Clinker\"", "\"product\": \"Cement\"", 166),
        ("permitted", "\"kind\": \"Nameplate\"", "\"kind\": \"Permitted\"", 166),
        ("short", "\"ton\": \"Metric\"", "\"ton\": \"Short\"", 162),
        ("unstated", "\"ton\": \"Metric\"", "\"ton\": \"Unstated\"", 162),
        ("no-hours", "\"operating_hours_per_year\": \"7920\"", "\"operating_hours_per_year\": null", 171),
        ("other-hours", "\"operating_hours_per_year\": \"7920\"", "\"operating_hours_per_year\": \"8000\"", 171),
        ("one-kiln", "\"scope\": \"all kilns of the plant\"", "\"scope\": \"kiln 2\"", 171),
        ("rate", "\"total_over_days\": \"365\"", "\"total_over_days\": null", 171),
    ] {
        // Only the measure of plant B's figure is changed: it is the second one in the file.
        let at = CAPACITIES.find("\"id\": \"B\"").unwrap();
        let (before, after) = CAPACITIES.split_at(at);
        assert!(after.contains(from), "{case}");
        let envelope = run_raw(&format!("capacity-{case}"), &[before, &after.replacen(from, to, 1)].concat(), 3);
        refusal(&envelope, code);
        assert!(field(&envelope, "refusal").encode().contains("upper of B"), "{case}: {}", envelope.encode());
    }
    // The basis itself needs a stated ton, and output has neither a year nor a measure of its own.
    let vague = CAPACITIES.replacen("\"ton\": \"Metric\"", "\"ton\": \"Unstated\"", 1);
    refusal(&run_raw("capacity-vague-basis", &vague, 3), 162);
    let dated = INPUT.replacen("\"upper\": \"1500\"", "\"upper\": \"1500\", \"year\": \"2023\"", 1);
    run_raw("output-with-a-year", &dated, 2);
    run_raw("capacity-without-a-year", &CAPACITIES.replacen(", \"year\": \"2021\"", "", 1), 2);
}
