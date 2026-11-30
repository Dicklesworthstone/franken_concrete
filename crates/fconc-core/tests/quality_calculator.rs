//! Additional exact calculator boundaries and replayable M0 arithmetic records.
//! The canonical acceptance engine and its protocol/obligation tests live in acceptance.rs.
//! These tests call that engine; no second implementation of the physical formulas is used.

use fconc_core::acceptance::{
    AcceptanceError, AcceptanceProtocol, Branch, CalculationMode, Cure, FcrBasis, FcrBranch, ProtocolSpec, Psi,
    QualityTrigger, SeriesKey, SpecimenAssignment, SpecimenDisposition, SpecimenPopulation, SpecimenResult,
    SpecimenRole, SpecimenSize, StrengthTest, TestPlan, TestPlanSpec, evaluate_criterion, required_average_strength,
    trend_episodes,
};
use fconc_core::det::ToolchainPin;
use fconc_core::gaterec::harness::{GateSpec, run_pair};
use fconc_core::gaterec::{GateRun, GateVerdict, verify};
use fconc_core::ids::{
    Claim, ExternalDetermination, GraphEdition, IdMint, Lab, Mix, Project, Protocol, RuleEdition, Sample, Specimen,
    Test,
};
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::exact::Rational;
use std::path::PathBuf;

const DAY_US: i64 = 86_400_000_000;

fn p(value: &str) -> Psi {
    Psi::new(fconc_core::units::Rational::parse_decimal(value).unwrap().into()).unwrap()
}

fn basis(mint: &mut IdMint, standard_deviation: Psi, observations: u16) -> FcrBasis {
    FcrBasis::documented(
        mint.mint::<RuleEdition>().unwrap(),
        standard_deviation,
        observations,
        mint.mint::<Claim>().unwrap(),
    )
    .unwrap()
}

fn protocol(mint: &mut IdMint, fc: &str, size: SpecimenSize, tolerance_us: i64) -> AcceptanceProtocol {
    AcceptanceProtocol::pin(
        ProtocolSpec {
            id: mint.mint::<Protocol>().unwrap(),
            version: 1,
            criterion: mint.mint::<RuleEdition>().unwrap(),
            graph: mint.mint::<GraphEdition>().unwrap(),
            approval: mint.mint::<ExternalDetermination>().unwrap(),
            series: SeriesKey {
                project: mint.mint::<Project>().unwrap(),
                family: mint.mint::<Mix>().unwrap(),
                specified_strength: p(fc),
            },
            test_age: Span::from_micros(28 * DAY_US),
            age_tolerance: Span::from_micros(tolerance_us),
            reporting_lag: Span::from_micros(0),
            population: SpecimenPopulation {
                size,
                cure: Cure::StandardCured,
                lab: mint.mint::<Lab>().unwrap(),
                method: mint.mint::<RuleEdition>().unwrap(),
            },
            invalidation_reasons: Vec::new(),
            pinned_at: ConcreteTime::from_micros(0),
        },
        CalculationMode::Sim,
    )
    .unwrap()
}

fn plan(mint: &mut IdMint, protocol: &AcceptanceProtocol, order: i64, count: usize) -> TestPlan {
    let sampled_at = ConcreteTime::from_micros(order);
    TestPlan::register(
        protocol,
        TestPlanSpec {
            test: mint.mint::<Test>().unwrap(),
            sample: mint.mint::<Sample>().unwrap(),
            first_contact_at: sampled_at,
            sampled_at,
            registered_at: sampled_at,
            assignments: (0..count)
                .map(|_| SpecimenAssignment {
                    specimen: mint.mint::<Specimen>().unwrap(),
                    age: protocol.spec().test_age,
                    role: SpecimenRole::Acceptance,
                    population: protocol.spec().population,
                })
                .collect(),
        },
    )
    .unwrap()
}

fn measurements(plan: &TestPlan, values: &[&str], age_offset_us: i64) -> Vec<SpecimenResult> {
    assert_eq!(plan.spec().assignments.len(), values.len());
    plan.spec()
        .assignments
        .iter()
        .zip(values)
        .map(|(assignment, value)| {
            let broken_at = plan
                .spec()
                .first_contact_at
                .checked_add(assignment.age)
                .unwrap()
                .checked_add(Span::from_micros(age_offset_us))
                .unwrap();
            SpecimenResult {
                specimen: assignment.specimen,
                broken_at,
                reported_at: broken_at,
                disposition: SpecimenDisposition::Measured(p(value)),
            }
        })
        .collect()
}

fn test(mint: &mut IdMint, protocol: &AcceptanceProtocol, order: i64, values: &[&str]) -> StrengthTest {
    let plan = plan(mint, protocol, order, values.len());
    plan.assemble(measurements(&plan, values, 0)).unwrap()
}

fn series(mint: &mut IdMint, protocol: &AcceptanceProtocol, values: &[&str]) -> Vec<StrengthTest> {
    values.iter().enumerate().map(|(index, value)| test(mint, protocol, index as i64 + 1, &[value, value])).collect()
}

fn assert_refusal(error: AcceptanceError, number: u16, exit: u8) {
    assert_eq!(error.refusal_code().number(), number, "{error}");
    assert_eq!(error.refusal_code().exit(), exit, "{error}");
}

#[test]
fn finite_record_floors_keep_every_decimal_and_published_formula_candidate() {
    let mut mint = IdMint::new(301).unwrap();
    for (observations, factor, floor) in
        [(15, 116, "4883.8336"), (20, 108, "4788.3968"), (25, 103, "4728.7488"), (30, 100, "4692.96")]
    {
        let result =
            required_average_strength(p("4000"), basis(&mut mint, p("512"), observations), CalculationMode::Sim)
                .unwrap();
        assert_eq!(result.sample_factor(), Some(Rational::new(factor, 100).unwrap()));
        assert_eq!(result.required_average(), p(floor));
        assert_eq!(result.margin().value(), p(floor).value().checked_sub(p("4000").value()).unwrap());
    }
    let result = required_average_strength(p("4000"), basis(&mut mint, p("512"), 30), CalculationMode::Sim).unwrap();
    assert_eq!(result.three_test_average_branch(), Some(p("4686.08").value()));
    assert_eq!(result.individual_test_branch(), Some(p("4692.96").value()));
    assert_eq!(result.branch(), FcrBranch::IndividualTest);
}

#[test]
fn fractional_no_record_boundaries_use_the_declared_table() {
    let mut mint = IdMint::new(302).unwrap();
    let basis = FcrBasis::no_record(mint.mint::<RuleEdition>().unwrap());
    for (fc, expected) in
        [("2999.99", "3999.99"), ("3000", "4200"), ("5000", "6200"), ("5000.01", "6200.011"), ("6000", "7300")]
    {
        let result = required_average_strength(p(fc), basis, CalculationMode::Sim).unwrap();
        assert_eq!(result.required_average(), p(expected));
        assert_eq!(result.branch(), FcrBranch::NoRecord);
        assert_eq!(result.sample_factor(), None);
        assert_eq!(result.three_test_average_branch(), None);
        assert_eq!(result.individual_test_branch(), None);
    }
}

#[test]
fn exact_crossover_and_twenty_fractional_foil_control_pairs() {
    let mut mint = IdMint::new(303).unwrap();
    let crossover = Psi::new(Rational::new(50_000, 99).unwrap()).unwrap();
    let result = required_average_strength(p("4000"), basis(&mut mint, crossover, 30), CalculationMode::Sim).unwrap();
    assert_eq!(result.branch(), FcrBranch::Both);
    for index in 0..20 {
        let fc = Psi::from_integer(3_000 + index * 200).unwrap();
        let sd = Psi::from_integer(350 + index * 37).unwrap();
        let result = required_average_strength(fc, basis(&mut mint, sd, 30), CalculationMode::Sim).unwrap();
        let tiny = Rational::new(1, 1_000_000_000_000).unwrap();
        let below = Psi::new(result.required_average().value().checked_sub(tiny).unwrap()).unwrap();
        assert_refusal(result.check_target(below).unwrap_err(), 131, 3);
        result.check_target(result.required_average()).unwrap();
        result.check_target(Psi::new(result.required_average().value().checked_add(tiny).unwrap()).unwrap()).unwrap();
    }
}

#[test]
fn fractional_individual_thresholds_are_inclusive_on_both_sides_of_five_thousand() {
    let mut mint = IdMint::new(304).unwrap();
    for (fc, at, below) in [
        ("4000", "3500", "3499.999999999999"),
        ("5000", "4500", "4499.999999999999"),
        ("5000.01", "4500.009", "4500.008999999999"),
        ("6000", "5400", "5399.999999999999"),
    ] {
        let protocol = protocol(&mut mint, fc, SpecimenSize::Cyl6x12, 0);
        let tests = series(&mut mint, &protocol, &[at, below]);
        let results = evaluate_criterion(&protocol, &tests).unwrap();
        assert!(results[0].single_ok);
        assert!(results[0].triggers.is_empty());
        assert!(!results[1].single_ok);
        assert_eq!(results[1].triggers, [QualityTrigger::IndividualTestDeficiency { test: tests[1].id() }]);
    }
}

#[test]
fn tests_have_equal_weight_and_fractional_means_remain_exact() {
    let mut mint = IdMint::new(305).unwrap();
    let six = protocol(&mut mint, "4000", SpecimenSize::Cyl6x12, 0);
    let tests = [
        test(&mut mint, &six, 1, &["3000", "3000"]),
        test(&mut mint, &six, 2, &["4000", "4000", "4000", "4000"]),
        test(&mut mint, &six, 3, &["5000", "5000", "5000", "5000", "5000", "5000"]),
    ];
    let results = evaluate_criterion(&six, &tests).unwrap();
    assert_eq!(results[2].running_avg3, Some(p("4000")));
    assert_eq!(results[2].avg_ok, Some(true));
    let four = protocol(&mut mint, "4000", SpecimenSize::Cyl4x8, 0);
    let tests: Vec<_> = (1..=3).map(|order| test(&mut mint, &four, order, &["3999", "4000", "4000"])).collect();
    let results = evaluate_criterion(&four, &tests).unwrap();
    let expected = Psi::new(Rational::new(11_999, 3).unwrap()).unwrap();
    assert_eq!(results[2].mean, expected);
    assert_eq!(results[2].running_avg3, Some(expected));
    assert_eq!(results[2].avg_ok, Some(false));
}

#[test]
fn protocol_age_tolerance_is_explicit_and_inclusive_at_one_microsecond() {
    let mut mint = IdMint::new(306).unwrap();
    let protocol = protocol(&mut mint, "4000", SpecimenSize::Cyl6x12, 1);
    let plan = plan(&mut mint, &protocol, 1, 2);
    for offset in [-1, 0, 1] {
        plan.assemble(measurements(&plan, &["4000", "4000"], offset)).unwrap();
    }
    for offset in [-2, 2] {
        assert_refusal(plan.assemble(measurements(&plan, &["4000", "4000"], offset)).unwrap_err(), 132, 3);
    }
}

#[test]
fn passing_windows_do_not_split_overlapping_low_trend_episodes() {
    let mut mint = IdMint::new(307).unwrap();
    let protocol = protocol(&mut mint, "4000", SpecimenSize::Cyl6x12, 0);
    let tests = series(&mut mint, &protocol, &["3000", "4500", "4000", "4500", "3000"]);
    let results = evaluate_criterion(&protocol, &tests).unwrap();
    assert_eq!(results[2].avg_ok, Some(false));
    assert_eq!(results[3].avg_ok, Some(true));
    assert_eq!(results[4].avg_ok, Some(false));
    let episodes = trend_episodes(&results);
    assert_eq!(episodes.len(), 1);
    assert_eq!(episodes[0].windows().len(), 2);
    assert_eq!(episodes[0].tests().len(), 5);
    let separate =
        series(&mut mint, &protocol, &["3950", "3950", "3950", "5000", "5000", "5000", "3950", "3950", "3950"]);
    assert_eq!(trend_episodes(&evaluate_criterion(&protocol, &separate).unwrap()).len(), 2);
}

fn fcr_gate(run: &mut GateRun, planted: bool) -> GateVerdict {
    let fixtures = [("4000", "412", "4552.08"), ("4000", "512", "4692.96"), ("6000", "700", "7031")];
    run.input("synthetic-plan-formula-fixtures", b"4000,412,4552.08;4000,512,4692.96;6000,700,7031", 0);
    run.step(
        "scope",
        "Exact calculator subset only; no statistical intervals or printed-table reconciliation claimed.",
    );
    let mut mint = IdMint::new(308).unwrap();
    let mut mismatches = 0;
    for (fc, sd, expected) in fixtures {
        let result = required_average_strength(p(fc), basis(&mut mint, p(sd), 30), CalculationMode::Sim).unwrap();
        let expected = if planted && sd == "512" { "4686.08" } else { expected };
        mismatches += usize::from(result.required_average() != p(expected));
        run.arith(
            &format!("fc-{fc}-s-{sd}"),
            &format!("max(exact formula candidates) = {}; expected {expected} psi", result.required_average(),),
        );
    }
    for index in 0..20 {
        let sd = Psi::from_integer(350 + index * 37).unwrap();
        let result = required_average_strength(p("4000"), basis(&mut mint, sd, 30), CalculationMode::Sim).unwrap();
        let below =
            Psi::new(result.required_average().value().checked_sub(Rational::new(1, 100).unwrap()).unwrap()).unwrap();
        let refused = matches!(result.check_target(below), Err(error) if error.refusal_code().number() == 131 && error.refusal_code().exit() == 3);
        mismatches += usize::from(!refused);
        mismatches += usize::from(result.check_target(result.required_average()).is_err());
    }
    run.arith("controls", "20 sub-floor targets must refuse 131; 20 exactly-at-floor targets must pass");
    run.arith("mismatches", &format!("{mismatches}; required = 0"));
    if mismatches == 0 { GateVerdict::Pass } else { GateVerdict::Fail }
}

fn criterion_gate(run: &mut GateRun, planted: bool) -> GateVerdict {
    run.input(
        "synthetic-plan-criterion-fixtures",
        b"fc4000:3500-pass,3499-deficient,3950x3-trend;fc6000:5400-pass,5399-deficient;4x8-pair-ref130",
        0,
    );
    let mut mint = IdMint::new(309).unwrap();
    let mut mismatches = 0;
    for (fc, at, below) in [("4000", "3500", "3499"), ("6000", "5400", "5399")] {
        let protocol = protocol(&mut mint, fc, SpecimenSize::Cyl6x12, 0);
        let tests = series(&mut mint, &protocol, &[at, below]);
        let results = evaluate_criterion(&protocol, &tests).unwrap();
        mismatches += usize::from(results[0].single_ok == planted);
        mismatches += usize::from(results[1].single_ok);
        mismatches +=
            usize::from(!matches!(results[1].triggers.as_slice(), [QualityTrigger::IndividualTestDeficiency { .. }]));
        run.arith(
            &format!("threshold-{fc}"),
            &format!("{at} psi meets inclusive single-test threshold; {below} psi emits IndividualTestDeficiency",),
        );
    }
    let four = protocol(&mut mint, "4000", SpecimenSize::Cyl4x8, 0);
    let three = plan(&mut mint, &four, 1, 3);
    let mut too_few = three.spec().clone();
    too_few.assignments.pop();
    let refused = matches!(TestPlan::register(&four, too_few),
        Err(error) if error.refusal_code().number() == 130 && error.refusal_code().exit() == 3);
    mismatches += usize::from(!refused);
    let six = protocol(&mut mint, "4000", SpecimenSize::Cyl6x12, 0);
    let tests = series(&mut mint, &six, &["3950", "3950", "3950"]);
    let trend = evaluate_criterion(&six, &tests).unwrap();
    mismatches += usize::from(!trend.iter().all(|result| result.single_ok));
    mismatches +=
        usize::from(!matches!(trend[2].triggers.as_slice(), [QualityTrigger::StrengthTrendNonconformance { .. }]));
    mismatches +=
        usize::from(trend[2].obligations.len() != 1 || trend[2].obligations[0].branch() != Branch::ProcessCorrection);
    run.arith("trend", "(3950 + 3950 + 3950)/3 = 3950 < 4000; each 3950 >= 3500; only process correction");
    run.arith("assembly", "2 cylinders < 3 required for 4x8: FCONC-REF-130, exit 3");
    run.arith("mismatches", &format!("{mismatches}; required = 0"));
    if mismatches == 0 { GateVerdict::Pass } else { GateVerdict::Fail }
}

#[test]
fn calculator_records_replay_and_planted_errors_fail() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/gate-records/quality_calculator");
    for (gate, leg, check) in [
        ("GATE-QUAL-FCR-01", "M0-exact-calculator-subset", fcr_gate as fn(&mut GateRun, bool) -> GateVerdict),
        ("GATE-QUAL-CRIT-01", "M0", criterion_gate as fn(&mut GateRun, bool) -> GateVerdict),
    ] {
        let spec = GateSpec {
            gate: gate.to_owned(),
            leg: leg.to_owned(),
            command: [
                "cargo",
                "test",
                "-p",
                "fconc-core",
                "--test",
                "quality_calculator",
                "calculator_records_replay_and_planted_errors_fail",
            ]
            .map(str::to_owned)
            .to_vec(),
            toolchain: ToolchainPin::current(),
        };
        let pair = run_pair(&root, &spec, |record| check(record, false), |record| check(record, true)).unwrap();
        for case in [&pair.positive, &pair.negative] {
            let record = std::fs::read(&case.record_path).unwrap();
            let log = std::fs::read(&case.log_path).unwrap();
            assert_eq!(verify(&record, &log).unwrap(), case.record);
            eprintln!("{}", case.record_path.display());
        }
        let first = std::fs::read(&pair.positive.record_path).unwrap();
        let repeated = run_pair(&root, &spec, |record| check(record, false), |record| check(record, true)).unwrap();
        assert_eq!(first, std::fs::read(&repeated.positive.record_path).unwrap());
    }
}
