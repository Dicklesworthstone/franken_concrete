use super::*;
use crate::ids::{IdMint, RuleEdition};

const MINUTE: i64 = 60_000_000;

fn term(anchor: ClockAnchor, minutes: Option<u16>, revs: Option<u16>) -> DischargeTerm {
    let edition = IdMint::new(1).unwrap().mint::<RuleEdition>().unwrap();
    let valid = Interval::new(ConcreteTime::EPOCH, ConcreteTime(i64::MAX)).unwrap();
    DischargeTerm::new(TermSource::Purchaser, edition, valid, anchor, minutes, revs).unwrap()
}

fn reading(at: i64, revs: Option<u32>) -> LoadReading {
    LoadReading { at: ConcreteTime(at), revolutions: revs }
}

fn release(time: i64, latency: i64, revs: Option<u32>, latency_revs: Option<u32>) -> CheckStage {
    CheckStage::Release { to_discharge: Span(time), latency: Span(latency), to_discharge_revs: revs, latency_revs }
}

fn first_contact() -> LoadClock {
    LoadClock { first_contact: ConcreteTime::EPOCH, stated: None }
}

fn refusal(result: Result<DischargeCheck, ConductError>, code: RefusalCode) {
    let error = result.unwrap_err();
    assert_eq!(error.code, code, "{}", error.reason);
    assert_eq!(error.code.exit(), 3);
}

#[test]
fn predicted_boundary_includes_latency_and_checks_each_limit() {
    let term = term(ClockAnchor::FirstContact, Some(60), Some(100));
    let current = reading(50 * MINUTE, Some(70));
    let check = |time, latency, revs, latency_revs| {
        check_sim_discharge(Some(&term), first_contact(), current, release(time, latency, revs, latency_revs))
    };
    let exact = check(9 * MINUTE, MINUTE, Some(20), Some(10)).unwrap();
    assert_eq!(exact.remaining_time, Some(Span::ZERO));
    assert_eq!(exact.remaining_revolutions, Some(0));
    refusal(check(9 * MINUTE, MINUTE + 1, Some(20), Some(10)), RefusalCode::LoadPastSpecAge);
    refusal(check(9 * MINUTE, MINUTE, Some(20), Some(11)), RefusalCode::LoadPastSpecAge);
    refusal(check(9 * MINUTE, MINUTE, Some(20), None), RefusalCode::DischargeTermUnmet);
    refusal(check(-1, MINUTE, Some(0), Some(0)), RefusalCode::DischargeTermUnmet);
}

#[test]
fn exact_boundary_and_one_tick_late_at_actual_discharge() {
    let term = term(ClockAnchor::FirstContact, Some(1), None);
    let check = |at| check_sim_discharge(Some(&term), first_contact(), reading(at, None), CheckStage::Discharge);
    assert_eq!(check(MINUTE).unwrap().remaining_time, Some(Span::ZERO));
    refusal(check(MINUTE + 1), RefusalCode::DischargeTermUnmet);
}

#[test]
fn stated_anchor_changes_term_age_and_turns_but_retains_material_age() {
    let term = term(ClockAnchor::Stated(AnchorEvent::Arrived), Some(2), Some(5));
    let clock = LoadClock { first_contact: ConcreteTime::EPOCH, stated: Some((AnchorEvent::Arrived, reading(40 * MINUTE, Some(200)))) };
    let check = |at, revs| check_sim_discharge(Some(&term), clock, reading(at, revs), CheckStage::Discharge);
    let exact = check(42 * MINUTE, Some(205)).unwrap();
    assert_eq!(exact.physical_age, Span(42 * MINUTE));
    assert_eq!(exact.term_age, Span(2 * MINUTE));
    assert_eq!(exact.term_revolutions, Some(5));
    refusal(check(42 * MINUTE + 1, Some(204)), RefusalCode::DischargeTermUnmet);
    refusal(check(42 * MINUTE, Some(206)), RefusalCode::DischargeTermUnmet);
    refusal(check(42 * MINUTE, Some(199)), RefusalCode::DischargeTermUnmet);
    refusal(check(MINUTE, Some(205)), RefusalCode::DischargeTermUnmet);
    for stated in [None, Some((AnchorEvent::Departed, reading(40 * MINUTE, Some(200))))] {
        refusal(check_sim_discharge(Some(&term), LoadClock { stated, ..clock }, reading(42 * MINUTE, Some(201)), CheckStage::Discharge), RefusalCode::DischargeTermUnmet);
    }
}

#[test]
fn revolution_only_limits_never_supply_an_implicit_time_limit() {
    let term = term(ClockAnchor::FirstContact, None, Some(7));
    let check = |revs| check_sim_discharge(Some(&term), first_contact(), reading(200 * MINUTE, revs), CheckStage::Discharge);
    assert_eq!(check(Some(7)).unwrap().remaining_time, None);
    refusal(check(Some(8)), RefusalCode::DischargeTermUnmet);
    refusal(check(None), RefusalCode::DischargeTermUnmet);
    let result = check_sim_discharge(Some(&term), first_contact(), reading(0, Some(7)), release(0, 0, Some(u32::MAX), Some(u32::MAX)));
    refusal(result, RefusalCode::LoadPastSpecAge);
}

#[test]
fn missing_terms_limits_and_coverage_fail_closed() {
    let template = term(ClockAnchor::FirstContact, Some(0), None);
    let valid = Interval::new(ConcreteTime(100), ConcreteTime(200)).unwrap();
    let build = |minutes| DischargeTerm::new(template.source(), template.edition(), valid, template.clock(), minutes, None);
    let missing = build(None).unwrap_err();
    assert_eq!(missing.code, RefusalCode::DischargeTermUnmet);
    assert_eq!(missing.code.exit(), 3);
    refusal(check_sim_discharge(None, first_contact(), reading(0, None), CheckStage::Discharge), RefusalCode::DischargeTermUnmet);
    let bounded = build(Some(1)).unwrap();
    let check = |now, stage| check_sim_discharge(Some(&bounded), first_contact(), reading(now, None), stage);
    check(100, CheckStage::Discharge).unwrap();
    check(199, CheckStage::Discharge).unwrap();
    refusal(check(99, CheckStage::Discharge), RefusalCode::DischargeTermUnmet);
    refusal(check(200, CheckStage::Discharge), RefusalCode::DischargeTermUnmet);
    refusal(check(150, release(49, 1, None, None)), RefusalCode::DischargeTermUnmet);
}

#[test]
fn instant_overflow_refuses_instead_of_wrapping() {
    let term = term(ClockAnchor::FirstContact, None, Some(0));
    let result = check_sim_discharge(Some(&term), first_contact(), reading(i64::MAX - 1, Some(0)), release(1, 1, Some(0), Some(0)));
    refusal(result, RefusalCode::TimeOverflow);
}

#[test]
fn predicted_arrival_within_the_charged_horizon_is_a_valid_release_anchor() {
    let term = term(ClockAnchor::Stated(AnchorEvent::Arrived), Some(1), Some(5));
    let check = |anchor_time, anchor_revs| {
        let clock = LoadClock { first_contact: ConcreteTime(0), stated: Some((AnchorEvent::Arrived, reading(anchor_time, Some(anchor_revs)))) };
        check_sim_discharge(Some(&term), clock, reading(20 * MINUTE, Some(50)), release(9 * MINUTE, MINUTE, Some(9), Some(1)))
    };
    let result = check(29 * MINUTE, 55).unwrap();
    assert_eq!(result.physical_age, Span(30 * MINUTE));
    assert_eq!(result.term_age, Span(MINUTE));
    assert_eq!(result.term_revolutions, Some(5));
    refusal(check(30 * MINUTE + 1, 55), RefusalCode::DischargeTermUnmet);
    refusal(check(29 * MINUTE, 49), RefusalCode::DischargeTermUnmet);
    refusal(check(29 * MINUTE, 61), RefusalCode::DischargeTermUnmet);
}
