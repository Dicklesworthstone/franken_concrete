//! What a claim is worth on one day (ADR-CLAIM-07), and one refusal for one input (ADR-GUARD-05).

use fconc_core::blake3::hash_bytes;
use fconc_core::claim::{
    CalibrationStatus as Calibration, EvidenceClassKind as Class, EvidenceOrigin as Origin, ExecutionMode,
    KnowledgeState as State, SupportAxis, SupportId, SupportPoint, SupportRange,
};
use fconc_core::claim_day::{ClaimAssessment, Guard, Records, Refused, Use, may_be_used};
use fconc_core::claim_record::{
    Absence, Claim, Measurand, Method, Place, Principal, Reading, Statement, Subject, Support, Value,
};
use fconc_core::conf::{Compartment, ConfLabel, TenantRef};
use fconc_core::identity::ClusterId;
use fconc_core::refusal::RefusalCode as Code;
use fconc_core::time::{ConcreteTime, QuadStamp};
use fconc_core::units::exact::Rational;
use fconc_core::uu::{CombineRule, Key, UnmodeledRisk, UuComponent};

fn at(time: i64) -> ConcreteTime {
    ConcreteTime::from_micros(time)
}

fn place() -> Place {
    Place { sha256: [7; 32], locator: "row 3".to_owned() }
}

/// A statement about kiln 1 that could be known from `time` on.
fn says(measurand: Measurand, value: Value, time: i64) -> Statement {
    Statement {
        world: ExecutionMode::Replay,
        subject: Subject::Mine(1),
        stamp: QuadStamp {
            valid_from: at(0),
            valid_to: at(5),
            collected: at(time),
            available: at(time),
            recorded: at(time),
        },
        measurand,
        value,
        author: Principal::Program("the test".to_owned()),
    }
}

fn support() -> Support {
    let range = SupportRange::new(Rational::from_integer(10), Rational::from_integer(30)).unwrap();
    Support::new(SupportId::from_digest(hash_bytes(b"a model")), &[(SupportAxis::CuringTemperatureCelsius, range)])
        .unwrap()
}

fn point(degrees: i128) -> SupportPoint {
    let axis = (SupportAxis::CuringTemperatureCelsius, Rational::from_integer(degrees));
    SupportPoint::new(SupportId::from_digest(hash_bytes(b"a model")), &[axis]).unwrap()
}

fn claim(class: Class, value: i128, time: i64) -> Claim {
    let holds = (class == Class::ModelledCalibrated).then(support);
    let statement = says(Measurand::KilnCo2, Value::Micrograms(value), time);
    let cluster = ClusterId(hash_bytes(b"one report"));
    Claim::observe(statement, class, Origin::ObservedPublic, place(), cluster, ConfLabel::public(), holds).unwrap()
}

fn with_risk(claim: Claim) -> Claim {
    let class = Key(hash_bytes(b"figures of this kind"));
    let part = UuComponent::RefClass { class, eps: Rational::new(1, 93).unwrap() };
    claim.with_risk(UnmodeledRisk::new(vec![part], CombineRule::UnionBound).unwrap()).unwrap()
}

/// A look at the source at `time` that finds `value`.
fn check(claim: &Claim, value: i128, time: i64) -> Claim {
    let reading = Reading {
        value: Value::Micrograms(value),
        place: place(),
        cluster: ClusterId(hash_bytes(b"one report")),
        label: ConfLabel::public(),
        origin: Origin::ObservedPublic,
        method: Method::FoundByProgram("the test".to_owned()),
        reviewer: Principal::Program("the test".to_owned()),
        within: 0,
        uncertainty: "none that matters here".to_owned(),
        caveat: None,
        read_at: at(time),
    };
    claim.verify_against_source(reading).unwrap()
}

fn wanted(readers: &ConfLabel) -> Use<'_> {
    Use { measurand: Measurand::KilnCo2, decide: false, observed: true, point: None, readers }
}

#[test]
fn a_claim_stands_differently_as_checks_decisions_and_newer_claims_come_in() {
    let first = with_risk(claim(Class::ModelledCalibrated, 500, 10));
    let (agrees, differs) = (check(&first, 500, 20), check(&first, 501, 50));
    let newer = claim(Class::ModelledCalibrated, 501, 60).replacing(&first).unwrap();
    let adoption = first.adopt("run kiln 1", Principal::Human("the plant manager".to_owned()), at(30)).unwrap();
    let records = Records {
        // Another claim's records, and an order that does not follow time.
        claims: &[&newer, &differs, &agrees, &check(&newer, 9, 61)],
        adoptions: &[adoption.clone(), newer_adopted(&newer)],
        calibrations: &[
            (first.id(), Calibration::Miscalibrated, at(40)),
            (first.id(), Calibration::Calibrated, at(35)),
            (newer.id(), Calibration::Calibrated, at(41)),
        ],
    };
    assert_eq!(ClaimAssessment::on(&first, at(9), &records), Err(Code::AvailableAfterDecision));
    let known = Some(Class::ModelledCalibrated);
    let expected = [
        (10, State::Estimated, known, Calibration::NotAssessed, 0),
        (20, State::Estimated, known, Calibration::NotAssessed, 0),
        (30, State::Estimated, known, Calibration::NotAssessed, 1),
        (35, State::Estimated, known, Calibration::Calibrated, 1),
        // It did badly, so it is shown as a model that nobody has calibrated.
        (40, State::Estimated, Some(Class::ModelledUncalibrated), Calibration::Miscalibrated, 1),
        // The source says something else: no number is shown, and no class.
        (50, State::Conflicted, None, Calibration::Miscalibrated, 1),
        (60, State::Stale { since: at(60) }, None, Calibration::Miscalibrated, 1),
        (99, State::Stale { since: at(60) }, None, Calibration::Miscalibrated, 1),
    ];
    for (day, state, colour, calibration, adopted) in expected {
        let seen = ClaimAssessment::on(&first, at(day), &records).unwrap();
        assert_eq!((seen.claim(), seen.as_of()), (first.id(), at(day)));
        assert_eq!((seen.state(), seen.colour(), seen.calibration()), (state, colour, calibration), "day {day}");
        assert_eq!(seen.authority().len(), adopted, "day {day}");
        assert!(seen.authority().iter().all(|act| *act == adoption));
    }
    // What a decision saw stays what it was, whatever is written down later.
    let then = Records { claims: &[&agrees], adoptions: &[adoption], calibrations: &[] };
    let (saw, now) = (ClaimAssessment::on(&first, at(30), &then), ClaimAssessment::on(&first, at(30), &records));
    assert_eq!(saw.as_ref().unwrap().digest(), now.unwrap().digest());
    assert_ne!(saw.unwrap().digest(), ClaimAssessment::on(&first, at(40), &records).unwrap().digest());
    // Two checks at one moment: the one that found something else counts.
    let both = [check(&first, 500, 70), check(&first, 3, 70)];
    for claims in [[&both[0], &both[1]], [&both[1], &both[0]]] {
        let seen = ClaimAssessment::on(&first, at(70), &Records { claims: &claims, ..Records::default() }).unwrap();
        assert_eq!(seen.state(), State::Conflicted);
    }
    // A later check that agrees settles it again.
    let settled = [&both[1], &check(&first, 500, 71)];
    let seen = ClaimAssessment::on(&first, at(71), &Records { claims: &settled, ..Records::default() }).unwrap();
    assert_eq!(seen.state(), State::Estimated);
}

fn newer_adopted(newer: &Claim) -> fconc_core::claim_record::Adoption {
    let manager = Principal::Human("the plant manager".to_owned());
    with_risk(newer.clone()).adopt("run kiln 1", manager, at(1)).unwrap()
}

#[test]
fn the_state_follows_from_the_class_and_from_what_was_found() {
    let on = |claim: &Claim| ClaimAssessment::on(claim, at(10), &Records::default()).unwrap();
    for (class, state) in [
        (Class::Measured, State::Known),
        (Class::Derived, State::Known),
        (Class::ModelledCalibrated, State::Estimated),
        (Class::Elicited, State::Estimated),
        (Class::Assertion, State::Estimated),
    ] {
        let seen = on(&claim(class, 5, 10));
        assert_eq!((seen.state(), seen.colour()), (state, Some(class)));
    }
    let searched = Absence::A2SensitiveNone { q: Rational::new(91, 93).unwrap() };
    for absence in [searched, Absence::A0NotLooked] {
        let seen = on(&none_found(absence));
        assert_eq!((seen.state(), seen.colour()), (State::Unknown, None));
        assert!(seen.json().encode().contains("\"colour\":null,\"state\":\"Unknown\""));
    }
}

fn none_found(absence: Absence) -> Claim {
    let statement = says(Measurand::KilnCo2, Value::Absent(absence), 10);
    let cluster = ClusterId(hash_bytes(b"no report"));
    Claim::observe(statement, Class::Measured, Origin::ObservedPublic, place(), cluster, ConfLabel::public(), None)
        .unwrap()
}

#[test]
fn the_guards_stand_in_the_order_of_the_plan() {
    let names: Vec<&str> = Guard::ORDER.iter().map(|guard| guard.name()).collect();
    let plan = "G-BASIS-1, G-SUPPORT, G-MEAS-1, G-ORIGIN, G-ABS, G-UU, G-CONF, G-EXEC, G-CONS, G-STACK-1, flags";
    assert_eq!(names.join(", "), plan);
    assert!(Guard::ORDER.is_sorted());

    // One code of each guard, and two that no guard raises. The order in which they are found makes no difference.
    let sorted = [
        Code::DimensionMismatch,
        Code::NonAdditiveAggregation,
        Code::MeasurandFamilyCrossing,
        Code::AvailableAfterDecision,
        Code::AbsenceUntyped,
        Code::UuMissing,
        Code::ConfidentialityDowngrade,
        Code::NotObservableAsNumber,
        Code::ConservationViolation,
        Code::TypedVerdictForbidden,
        Code::FlagViolation,
        Code::LoadPastSpecAge,
        Code::AssertionAsLeaf,
    ];
    for (code, guard) in sorted.iter().zip(Guard::ORDER) {
        assert_eq!(Guard::of(*code), Some(guard));
    }
    assert_eq!([Guard::of(sorted[11]), Guard::of(sorted[12])], [None, None]);
    let mut state = 1_u64;
    for _ in 0..500 {
        let mut found: Vec<Code> = Vec::new();
        let mut expected = sorted.to_vec();
        for place in 0..sorted.len() {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            match (state >> 33) % 3 {
                0 => expected[place] = Code::MissingEvidenceClass, // left out below
                1 => found.insert((state >> 40) as usize % (found.len() + 1), sorted[place]),
                _ => found.extend([sorted[place]; 2]),
            }
        }
        expected.retain(|code| *code != Code::MissingEvidenceClass);
        let refused = Refused::of(found);
        let told: Vec<Code> = refused
            .iter()
            .flat_map(|refused| [refused.code()].into_iter().chain(refused.also().iter().copied()))
            .collect();
        assert_eq!(told, expected);
    }
    assert_eq!(Refused::of([]), None);
}

#[test]
fn each_guard_refuses_what_it_is_there_for() {
    let everybody = ConfLabel::public();
    let (none, usual) = (Records::default(), wanted(&everybody));
    let decide = Use { decide: true, ..usual };
    let refused = |claim: &Claim, day: i64, wanted: &Use<'_>| match may_be_used(claim, at(day), &none, wanted) {
        Ok(_) => Vec::new(),
        Err(refused) => [refused.code()].into_iter().chain(refused.also().iter().copied()).collect(),
    };
    let measured = claim(Class::Measured, 5, 10);
    let sure = with_risk(measured.clone());
    assert_eq!(refused(&measured, 10, &usual), []);
    assert_eq!(refused(&sure, 10, &decide), []);
    // A use that is allowed comes with the claim as it stood.
    let seen = may_be_used(&sure, at(10), &none, &decide).unwrap();
    assert_eq!(seen, ClaimAssessment::on(&sure, at(10), &none).unwrap());

    let other = |measurand| Use { measurand, ..usual };
    assert_eq!(refused(&measured, 10, &other(Measurand::ReportedCo2)), [Code::MeasurandFamilyCrossing]);
    assert_eq!(
        refused(&measured, 10, &other(Measurand::Wording)),
        [Code::DimensionMismatch, Code::MeasurandFamilyCrossing]
    );
    let statement = says(Measurand::ReportedCo2, Value::Micrograms(5), 10);
    let cluster = ClusterId(hash_bytes(b"one report"));
    let made = |statement, class, origin, label| {
        Claim::observe(statement, class, origin, place(), cluster, label, None).unwrap()
    };
    let reported = made(statement.clone(), Class::Measured, Origin::ObservedPublic, ConfLabel::public());
    assert_eq!(refused(&reported, 10, &other(Measurand::ReportedMethane)), [Code::MeasurandMismatch]);
    assert_eq!(refused(&reported, 10, &usual), [Code::MeasurandFamilyCrossing]);

    assert_eq!(refused(&measured, 9, &usual), [Code::AvailableAfterDecision]);
    let model = claim(Class::ModelledCalibrated, 5, 10);
    let (inside, outside) = (point(20), point(31));
    assert_eq!(refused(&model, 10, &Use { point: Some(&inside), ..usual }), []);
    assert_eq!(refused(&model, 10, &Use { point: Some(&outside), ..usual }), [Code::ValidityOutsideSupport]);
    assert_eq!(refused(&model, 10, &usual), [Code::ValidityOutsideSupport]);
    let kiln = says(Measurand::KilnCo2, Value::Micrograms(5), 10);
    let played = made(kiln.clone(), Class::Measured, Origin::Synthetic, ConfLabel::public());
    assert_eq!(refused(&played, 10, &usual), [Code::SyntheticToObserved]);
    assert_eq!(refused(&played, 10, &Use { observed: false, ..usual }), []);

    assert_eq!(refused(&none_found(Absence::A0NotLooked), 10, &usual), [Code::AbsenceUntyped]);
    let searched = none_found(Absence::A2SensitiveNone { q: Rational::new(91, 93).unwrap() });
    assert_eq!(refused(&searched, 10, &usual), []);
    assert_eq!(refused(&with_risk(searched), 10, &decide), [Code::NotObservableAsNumber]);
    assert_eq!(refused(&measured, 10, &decide), [Code::UuMissing]);
    let tenant = ConfLabel::of([Compartment::Tenant(TenantRef(hash_bytes(b"a producer")))], []);
    let private = made(kiln, Class::Measured, Origin::ObservedTenant, tenant.clone());
    assert_eq!(refused(&private, 10, &usual), [Code::ConfidentialityDowngrade]);
    assert_eq!(refused(&private, 10, &wanted(&tenant)), []);
    let word = with_risk(claim(Class::Assertion, 5, 10));
    assert_eq!(refused(&word, 10, &decide), [Code::AssertionAsLeaf]);
}

#[test]
fn an_input_that_fails_everywhere_has_one_refusal_and_the_rest_beside_it() {
    let everybody = ConfLabel::public();
    let tenant = ConfLabel::of([Compartment::Tenant(TenantRef(hash_bytes(b"a producer")))], []);
    let statement = says(Measurand::KilnCo2, Value::Absent(Absence::A0NotLooked), 10);
    let cluster = ClusterId(hash_bytes(b"no report"));
    let worst =
        Claim::observe(statement, Class::Assertion, Origin::Synthetic, place(), cluster, tenant, Some(support()))
            .unwrap();
    let wanted = Use { measurand: Measurand::Wording, decide: true, ..wanted(&everybody) };
    let early = may_be_used(&worst, at(9), &Records::default(), &wanted).unwrap_err();
    assert_eq!(early.code(), Code::DimensionMismatch);
    let rest = [
        Code::MeasurandFamilyCrossing,
        Code::AvailableAfterDecision,
        Code::ValidityOutsideSupport,
        Code::SyntheticToObserved,
        Code::AbsenceUntyped,
        Code::UuMissing,
        Code::ConfidentialityDowngrade,
        Code::AssertionAsLeaf,
    ];
    assert_eq!(early.also(), rest);
    // Once it can be known, its state can be judged too.
    let later = may_be_used(&worst, at(10), &Records::default(), &wanted).unwrap_err();
    assert!(!later.also().contains(&Code::AvailableAfterDecision));
    assert!(later.also().contains(&Code::NotObservableAsNumber));
}
