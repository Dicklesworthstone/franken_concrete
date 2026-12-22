//! When a legal stage takes effect (plan §44.15, item 2; P3C §23.3 ADR-REG-02, INV-REG-1).
use fconc_core::blake3::ContentHash;
use fconc_core::ids::{IdMint, SourceId};
use fconc_core::status::{
    CondInput, Condition, DependencyPath, IndeterminateReason, InstrumentRef, Known, LegalStage, Obligation, PathKind,
    Tri,
};
use fconc_core::time::{CalendarRef, CivilDate, ConcreteTime};

const MISSING: Tri = Tri::Indeterminate(IndeterminateReason::MissingFacts);

fn calendar(seed: u64) -> CalendarRef {
    let source: SourceId = IdMint::new(seed).unwrap().mint().unwrap();
    CalendarRef::Publisher(source)
}

/// 1 January of `year` in one calendar.
fn day(year: i32) -> CivilDate {
    CivilDate::new(year, 1, 1, calendar(1)).unwrap()
}

/// A stage dated 1 January of `year`, recorded at `recorded`.
fn stage(stage: LegalStage, year: i32, recorded: i64) -> Known {
    Known { input: CondInput::Stage { stage, from: day(year) }, recorded: ConcreteTime(recorded) }
}

fn binds(inputs: &[Known], year: i32, record: i64) -> Tri {
    let condition = Condition { instrument: InstrumentRef(ContentHash([1; 32])), inputs: inputs.to_vec() };
    let path = DependencyPath { kind: PathKind::Primary, conditions: vec![condition] };
    Obligation { paths: vec![path], pauses: vec![] }.binding_at(&day(year), ConcreteTime(record)).binds
}

const ENDINGS: [LegalStage; 5] = [
    LegalStage::Vacated,
    LegalStage::Repealed,
    LegalStage::Withdrawn,
    LegalStage::Superseded,
    LegalStage::Voluntary,
];

#[test]
fn an_ending_stage_ends_a_rule_on_its_own_date_and_not_when_it_is_recorded() {
    for ending in ENDINGS {
        let inputs = [stage(LegalStage::Effective, 2020, 10), stage(ending, 2030, 20)];
        assert_eq!(binds(&inputs, 2026, 15), Tri::Yes, "{ending:?}: not recorded yet");
        assert_eq!(binds(&inputs, 2026, 20), Tri::Yes, "{ending:?}: recorded, and four years away");
        assert_eq!(binds(&inputs, 2029, 99), Tri::Yes, "{ending:?}: a year away");
        assert_eq!(binds(&inputs, 2030, 20), Tri::No, "{ending:?}: from its date");
        assert_eq!(binds(&inputs, 2031, 15), Tri::Yes, "{ending:?}: nobody knew at that record time");
        assert_eq!(binds(&inputs, 2019, 99), Tri::No, "{ending:?}: before the rule started");
    }
}

#[test]
fn a_repeal_input_and_a_repealed_stage_with_one_date_agree_on_every_date() {
    let start = stage(LegalStage::Final, 2020, 10);
    let input = Known { input: CondInput::Repeal { effective: day(2030) }, recorded: ConcreteTime(20) };
    for year in 2018..2034 {
        for record in [10, 19, 20, 21] {
            assert_eq!(
                binds(&[start.clone(), stage(LegalStage::Repealed, 2030, 20)], year, record),
                binds(&[start.clone(), input.clone()], year, record),
                "{year} as known at {record}"
            );
        }
    }
}

#[test]
fn a_future_ending_alone_says_nothing_about_today() {
    let alone = [stage(LegalStage::Superseded, 2030, 10)];
    assert_eq!(binds(&alone, 2026, 10), MISSING, "when it started is not recorded");
    assert_eq!(binds(&alone, 2030, 10), Tri::No);
    let proposed = [stage(LegalStage::Proposed, 2024, 5), stage(LegalStage::Withdrawn, 2030, 10)];
    assert_eq!(binds(&proposed, 2026, 10), Tri::No, "a proposal is not in force");
}

#[test]
fn a_corrected_start_date_still_replaces_the_earlier_one() {
    let inputs = [stage(LegalStage::Effective, 2020, 10), stage(LegalStage::Effective, 2028, 20)];
    assert_eq!(binds(&inputs, 2026, 10), Tri::Yes);
    assert_eq!(binds(&inputs, 2026, 20), Tri::No, "the start was moved to 2028");
    assert_eq!(binds(&inputs, 2028, 20), Tri::Yes);
}

#[test]
fn a_rule_revived_after_it_ended_binds_again() {
    let inputs = [
        stage(LegalStage::Effective, 2020, 10),
        stage(LegalStage::Superseded, 2022, 20),
        stage(LegalStage::Effective, 2024, 30),
    ];
    assert_eq!(binds(&inputs, 2023, 20), Tri::No);
    assert_eq!(binds(&inputs, 2025, 30), Tri::Yes);
}

#[test]
fn an_ending_dated_in_another_calendar_cannot_be_compared() {
    let elsewhere = CivilDate::new(2030, 1, 1, calendar(2)).unwrap();
    let ending = Known {
        input: CondInput::Stage { stage: LegalStage::Superseded, from: elsewhere },
        recorded: ConcreteTime(20),
    };
    assert_eq!(binds(&[stage(LegalStage::Effective, 2020, 10), ending], 2026, 20), MISSING);
}
