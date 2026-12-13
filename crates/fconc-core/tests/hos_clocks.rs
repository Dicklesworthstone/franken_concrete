//! Known-answer clock, exception and history boundaries for ADR-RMX-05.

use fconc_core::hos::{
    ConstructionRestart, Cycle, DriverClock, Duty, FindingKind, RulePin, SUPPORTED_EDITION, Segment, ShortHaul,
    WaitLocation, audit, work_units, work_units_for,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as Time, Interval, Span};
use fconc_core::units::Rational;

const M: i64 = 60_000_000;
const H: i64 = 60 * M;
const D: i64 = 24 * H;

fn interval(start: i64, end: i64) -> Interval<Time> {
    Interval::new(Time(start), Time(end)).unwrap()
}

fn complete(entries: &[(i64, i64, Duty)], decision: i64) -> DriverClock {
    let start = entries.first().unwrap().0;
    let end = entries.last().unwrap().1;
    DriverClock {
        driver: "driver-17".into(),
        as_of: Time(decision),
        coverage: interval(start, end),
        rule: Some(RulePin {
            id: "federal-property-2025".into(),
            source:
                "https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol5/xhtml/CFR-2025-title49-vol5-part395.html"
                    .into(),
            edition: SUPPORTED_EDITION.into(),
            valid: interval(start, end + 1),
        }),
        cycle: Some(Cycle::SixtyInSeven),
        carrier_day_origin: Some(Time(0)),
        records_evidence: Some("complete-supplied-records".into()),
        reporting_location: "plant-A".into(),
        segments: entries
            .iter()
            .enumerate()
            .map(|(index, (start, end, duty))| Segment {
                id: format!("record-{index}"),
                interval: interval(*start, *end),
                duty: *duty,
                max_air_miles: Some(Rational::ZERO),
                evidence: format!("supplied-log-{index}"),
            })
            .collect(),
        short_haul: Vec::new(),
        ready_mixed: Some(true),
        construction_restart: None,
    }
}

fn ordinary(chunks: &[(Duty, i64)]) -> DriverClock {
    let mut entries = vec![(-34 * H, 0, Duty::OffDuty)];
    let mut cursor = 0;
    for (duty, duration) in chunks {
        entries.push((cursor, cursor + duration, *duty));
        cursor += duration;
    }
    complete(&entries, 0)
}

fn has(clock: &DriverClock, kind: FindingKind, historical: bool) -> bool {
    audit(clock).unwrap().findings.iter().any(|finding| finding.kind == kind && finding.historical == historical)
}

#[test]
fn ordinary_other_work_break_and_decision_snapshot_are_exact() {
    let mut clock = ordinary(&[
        (Duty::OnDuty, H),
        (Duty::Driving, 4 * H),
        (Duty::Waiting { location: WaitLocation::Jobsite, other_work: true }, 30 * M),
        (Duty::Driving, 4 * H),
        (Duty::OnDuty, 30 * M),
        (Duty::Driving, H),
    ]);
    clock.as_of = Time(2 * H);
    let result = audit(&clock).unwrap();
    assert!(result.admissible, "{:?}", result.findings);
    assert_eq!(result.at_decision.driving, Span(H));
    assert_eq!(result.at_decision.window_left, Some(Span(12 * H)));
    assert_eq!(result.at_decision.cycle_on_duty, Some(Span(2 * H)));
    assert_eq!(result.at_end.driving, Span(9 * H));
    assert_eq!(result.at_end.driving_left, Some(Span(2 * H)));
    assert_eq!(result.at_end.window_left, Some(Span(3 * H)));
    assert_eq!(result.at_end.cycle_on_duty, Some(Span(11 * H)));
    assert_eq!(result.at_end.cycle_left, Some(Span(49 * H)));
    let special = result.exceptions.iter().find(|item| item.kind == "ReadyMixWaiting30").unwrap();
    assert!(
        !special.eligible,
        "other work fails the specific waiting provision, but ordinary non-driving still qualifies"
    );
}

#[test]
fn eleven_hours_and_fourteen_hour_window_allow_exact_endpoint_only() {
    let eleven = ordinary(&[(Duty::Driving, 8 * H), (Duty::OnDuty, 30 * M), (Duty::Driving, 3 * H)]);
    assert!(audit(&eleven).unwrap().admissible);
    let eleven_plus = ordinary(&[(Duty::Driving, 8 * H), (Duty::OnDuty, 30 * M), (Duty::Driving, 3 * H + 1)]);
    assert!(has(&eleven_plus, FindingKind::DrivingLimit, false));
    let fourteen =
        ordinary(&[(Duty::OnDuty, 3 * H), (Duty::Driving, 8 * H), (Duty::OnDuty, 30 * M), (Duty::Driving, 150 * M)]);
    assert!(audit(&fourteen).unwrap().admissible);
    let fourteen_plus = ordinary(&[
        (Duty::OnDuty, 3 * H),
        (Duty::Driving, 8 * H),
        (Duty::OnDuty, 30 * M),
        (Duty::Driving, 150 * M + 1),
    ]);
    assert!(has(&fourteen_plus, FindingKind::WindowLimit, false));
}

#[test]
fn break_is_thirty_consecutive_non_driving_minutes_after_eight_driving_hours() {
    assert!(audit(&ordinary(&[(Duty::Driving, 8 * H)])).unwrap().admissible);
    assert!(has(&ordinary(&[(Duty::Driving, 8 * H + 1)]), FindingKind::BreakRequired, false));
    assert!(has(
        &ordinary(&[(Duty::Driving, 8 * H), (Duty::OnDuty, 29 * M), (Duty::Driving, 1)]),
        FindingKind::BreakRequired,
        false
    ));
    let mixed =
        ordinary(&[(Duty::Driving, 8 * H), (Duty::OffDuty, 15 * M), (Duty::OnDuty, 15 * M), (Duty::Driving, 1)]);
    let result = audit(&mixed).unwrap();
    assert!(result.admissible, "{:?}", result.findings);
    assert_eq!(result.at_end.driving, Span(8 * H + 1));
    assert_eq!(result.at_end.driving_since_break, Span(1));
}

#[test]
fn historical_violation_can_reset_but_planned_violation_cannot_be_erased() {
    let mut clock = ordinary(&[(Duty::Driving, 12 * H), (Duty::OffDuty, 10 * H), (Duty::Driving, H)]);
    clock.as_of = Time(22 * H);
    let result = audit(&clock).unwrap();
    assert!(result.admissible, "{:?}", result.findings);
    assert!(has(&clock, FindingKind::DrivingLimit, true));
    assert_eq!(result.at_end.driving, Span(H));
    clock.as_of = Time(0);
    assert!(!audit(&clock).unwrap().admissible, "later planned rest cannot erase earlier planned illegal driving");
}

#[test]
fn an_over_limit_span_crossing_the_decision_has_a_future_finding() {
    let mut clock = ordinary(&[(Duty::Driving, 12 * H)]);
    clock.as_of = Time(11 * H + H / 2);
    let result = audit(&clock).unwrap();
    assert!(!result.admissible);
    let future =
        result.findings.iter().find(|item| item.kind == FindingKind::DrivingLimit && !item.historical).unwrap();
    assert_eq!(future.at, clock.as_of);
    assert_eq!(future.until, Time(12 * H));
    assert!(result.findings.iter().any(|item| item.kind == FindingKind::DrivingLimit && item.historical));
}

#[test]
fn future_rest_does_not_reset_the_current_snapshot_early() {
    let mut clock = ordinary(&[(Duty::Driving, H), (Duty::OffDuty, 10 * H), (Duty::Driving, H)]);
    clock.as_of = Time(10 * H);
    let result = audit(&clock).unwrap();
    assert!(result.admissible);
    assert_eq!(result.at_decision.driving, Span(H));
    assert_eq!(result.at_decision.shift_start, Some(Time(0)));
    assert_eq!(result.at_decision.window_left, Some(Span(4 * H)));
    assert_eq!(result.at_end.driving, Span(H));
    assert_eq!(result.at_end.shift_start, Some(Time(11 * H)));
}

#[test]
fn a_daily_rest_one_microsecond_short_of_ten_hours_does_not_reset() {
    let mut clock = ordinary(&[(Duty::Driving, H), (Duty::OffDuty, 10 * H - 1), (Duty::Driving, H)]);
    clock.as_of = Time(11 * H - 1);
    assert_eq!(audit(&clock).unwrap().at_end.driving, Span(2 * H));
    let mut exact = ordinary(&[(Duty::Driving, H), (Duty::OffDuty, 10 * H), (Duty::Driving, H)]);
    exact.as_of = Time(11 * H);
    assert_eq!(audit(&exact).unwrap().at_end.driving, Span(H));
}

#[test]
fn no_initial_daily_or_cycle_allowance_is_invented() {
    let clock = complete(&[(0, H, Duty::Driving)], 0);
    let result = audit(&clock).unwrap();
    assert!(!result.admissible);
    assert_eq!(result.refusal, Some(RefusalCode::HosLimit));
    assert!(has(&clock, FindingKind::DailyRestUnknown, false));
    assert!(has(&clock, FindingKind::HistoryUnknown, false));
    assert_eq!(result.at_decision.driving_left, None);
    assert_eq!(result.at_decision.cycle_left, None);
}

#[test]
fn complete_cycle_coverage_does_not_require_an_initial_restart() {
    let mut entries = Vec::new();
    for day in -6..0 {
        entries.push((day * D, day * D + 8 * H, Duty::OnDuty));
        entries.push((day * D + 8 * H, (day + 1) * D, Duty::OffDuty));
    }
    entries.push((0, H, Duty::Driving));
    let clock = complete(&entries, 0);
    let result = audit(&clock).unwrap();
    assert!(result.admissible, "{:?}", result.findings);
    assert_eq!(result.at_end.cycle_on_duty, Some(Span(49 * H)));
    let short = complete(&[(-10 * H, 0, Duty::OffDuty), (0, H, Duty::Driving)], 0);
    assert!(has(&short, FindingKind::HistoryUnknown, false));
    assert!(!has(&short, FindingKind::DailyRestUnknown, false));
}

#[test]
fn sixty_seven_and_seventy_eight_cycles_have_distinct_exact_limits() {
    let mut entries = Vec::new();
    for day in -7..0 {
        let duty = if day == -7 { 8 * H } else { 10 * H };
        entries.push((day * D, day * D + duty, Duty::OnDuty));
        entries.push((day * D + duty, (day + 1) * D, Duty::OffDuty));
    }
    entries.push((0, 2 * H, Duty::Driving));
    let mut clock = complete(&entries, 0);
    assert!(has(&clock, FindingKind::CycleLimit, false));
    clock.cycle = Some(Cycle::SeventyInEight);
    let seventy = audit(&clock).unwrap();
    assert!(seventy.admissible, "{:?}", seventy.findings);
    assert_eq!(seventy.at_end.cycle_on_duty, Some(Span(70 * H)));
    assert_eq!(seventy.at_end.cycle_left, Some(Span(0)));
    entries.last_mut().unwrap().1 += 1;
    let mut one_tick_over = complete(&entries, 0);
    one_tick_over.cycle = Some(Cycle::SeventyInEight);
    assert!(has(&one_tick_over, FindingKind::CycleLimit, false));
}

#[test]
fn cycle_uses_carrier_days_and_splits_driving_at_the_day_boundary() {
    let mut entries = Vec::new();
    let mut cursor = -6 * D;
    for _ in 0..6 {
        entries.push((cursor, cursor + 10 * H, Duty::OnDuty));
        entries.push((cursor + 10 * H, cursor + D, Duty::OffDuty));
        cursor += D;
    }
    // One microsecond of work prevents the 14h prior rest and current rest from
    // accidentally becoming a 34h restart. The full current daily rest still qualifies.
    entries.push((0, 1, Duty::OnDuty));
    entries.push((1, D - 1, Duty::OffDuty));
    entries.push((D - 1, D + 1, Duty::Driving));
    let clock = complete(&entries, D - 1);
    let result = audit(&clock).unwrap();
    let cycle: Vec<_> = result.findings.iter().filter(|item| item.kind == FindingKind::CycleLimit).collect();
    assert_eq!(cycle.len(), 1, "{:?}", result.findings);
    assert_eq!(cycle[0].at, Time(D - 1));
    assert_eq!(cycle[0].until, Time(D));
    assert_eq!(result.at_end.cycle_on_duty, Some(Span(50 * H + 3)));
}

#[test]
fn carrier_day_boundaries_use_the_supplied_origin_before_the_unix_epoch() {
    let offset = -3 * D + 6 * H;
    let mut entries = Vec::new();
    for day in -6..0 {
        entries.push((offset + day * D, offset + day * D + 10 * H, Duty::OnDuty));
        entries.push((offset + day * D + 10 * H, offset + (day + 1) * D, Duty::OffDuty));
    }
    entries.push((offset, offset + 1, Duty::OnDuty));
    entries.push((offset + 1, offset + D - 1, Duty::OffDuty));
    entries.push((offset + D - 1, offset + D + 1, Duty::Driving));
    let mut clock = complete(&entries, offset + D - 1);
    clock.carrier_day_origin = Some(Time(6 * H));
    let result = audit(&clock).unwrap();
    let cycle: Vec<_> = result.findings.iter().filter(|item| item.kind == FindingKind::CycleLimit).collect();
    assert_eq!(cycle.len(), 1, "{:?}", result.findings);
    assert_eq!(cycle[0].at, Time(offset + D - 1));
    assert_eq!(cycle[0].until, Time(offset + D));
    assert_eq!(result.at_end.cycle_on_duty, Some(Span(50 * H + 3)));
}

#[test]
fn ordinary_restart_requires_the_complete_thirty_four_hours() {
    let short = complete(&[(-34 * H + 1, 0, Duty::OffDuty), (0, H, Duty::Driving)], 0);
    assert!(has(&short, FindingKind::HistoryUnknown, false));
    let exact = ordinary(&[(Duty::Driving, H)]);
    assert!(audit(&exact).unwrap().admissible);
}

fn short_haul(radius: i128, wait: i64) -> DriverClock {
    let mut clock = ordinary(&[
        (Duty::OnDuty, H),
        (Duty::Driving, 8 * H),
        (Duty::Waiting { location: WaitLocation::Jobsite, other_work: false }, wait),
        (Duty::Driving, 3 * H),
        (Duty::OnDuty, 2 * H - wait),
        (Duty::OffDuty, H),
    ]);
    for segment in &mut clock.segments {
        segment.max_air_miles = Some(Rational::new(radius, 1).unwrap());
    }
    clock.short_haul.push(ShortHaul {
        duty_start: Time(0),
        returned_at: Some(Time(13 * H)),
        released_at: Some(Time(14 * H)),
        return_location: Some("plant-A".into()),
        records_evidence: Some("retained-time-records".into()),
    });
    clock
}

#[test]
fn short_haul_149_150_151_and_29_30_minute_fallback() {
    for radius in [149, 150] {
        let result = audit(&short_haul(radius, 29 * M)).unwrap();
        assert!(result.admissible, "{:?}", result.findings);
        assert!(result.exceptions.iter().any(|item| item.kind == "ShortHaul150" && item.eligible));
    }
    let failed = short_haul(151, 29 * M);
    assert!(has(&failed, FindingKind::BreakRequired, false));
    let fallback = audit(&short_haul(151, 30 * M)).unwrap();
    assert!(fallback.admissible, "{:?}", fallback.findings);
    assert!(fallback.exceptions.iter().any(|item| item.kind == "ShortHaul150" && !item.eligible));
}

#[test]
fn short_haul_needs_whole_tour_radius_actual_start_and_bound_return() {
    let mut clock = short_haul(149, 29 * M);
    clock.short_haul[0].duty_start = Time(H);
    assert!(has(&clock, FindingKind::BreakRequired, false));
    clock.short_haul[0].duty_start = Time(0);
    clock.short_haul[0].return_location = Some("another-plant".into());
    assert!(has(&clock, FindingKind::BreakRequired, false));
    clock.short_haul[0].return_location = Some("plant-A".into());
    clock.segments[1].max_air_miles = None;
    assert!(has(&clock, FindingKind::BreakRequired, false));
    clock.segments[1].max_air_miles = Some(Rational::ZERO);
    clock.short_haul[0].released_at = Some(Time(14 * H + 1));
    assert!(has(&clock, FindingKind::BreakRequired, false));
}

fn construction_clock(rest: i64) -> DriverClock {
    let mut clock = complete(&[(-rest, 0, Duty::OffDuty), (0, H, Duty::Driving)], 0);
    clock.construction_restart = Some(ConstructionRestart {
        evidence: "verified-construction-scope".into(),
        valid: clock.coverage,
        primarily_construction: Some(true),
        active_sites: Some(true),
        no_placarded_hazmat: Some(true),
        radius_limit_air_miles: Some(Rational::new(75, 1).unwrap()),
        radius_rule: Some("49-CFR-395.2-construction-materials".into()),
    });
    clock
}

#[test]
fn construction_restart_needs_24_hours_and_every_qualification_fact() {
    assert!(audit(&construction_clock(24 * H)).unwrap().admissible);
    assert!(has(&construction_clock(24 * H - 1), FindingKind::HistoryUnknown, false));
    for missing in 0..5 {
        let mut clock = construction_clock(24 * H);
        let claim = clock.construction_restart.as_mut().unwrap();
        match missing {
            0 => claim.primarily_construction = None,
            1 => claim.active_sites = Some(false),
            2 => claim.no_placarded_hazmat = Some(false),
            3 => claim.radius_rule = None,
            4 => clock.segments[1].max_air_miles = Some(Rational::new(76, 1).unwrap()),
            _ => unreachable!(),
        }
        let result = audit(&clock).unwrap();
        assert!(!result.admissible);
        assert!(result.exceptions.iter().any(|item| item.kind == "ConstructionRestart24" && !item.eligible));
    }
    let mut fallback = construction_clock(34 * H);
    fallback.construction_restart.as_mut().unwrap().no_placarded_hazmat = None;
    assert!(
        audit(&fallback).unwrap().admissible,
        "failed exception must preserve independently valid ordinary restart"
    );
}

#[test]
fn changing_future_construction_facts_does_not_change_the_decision_snapshot() {
    let baseline = construction_clock(24 * H);
    let established = audit(&baseline).unwrap();
    assert_eq!(established.at_decision.cycle_left, Some(Span(60 * H)));
    let mut outside_radius = baseline.clone();
    outside_radius.segments[1].max_air_miles = Some(Rational::new(76, 1).unwrap());
    let outside = audit(&outside_radius).unwrap();
    assert!(!outside.admissible);
    assert_eq!(outside.at_decision, established.at_decision);
    let mut unknown = baseline.clone();
    unknown.segments[1].duty = Duty::Unknown;
    let unsupported = audit(&unknown).unwrap();
    assert!(!unsupported.admissible);
    assert_eq!(unsupported.at_decision, established.at_decision);
}

#[test]
fn future_effective_construction_qualification_cannot_authorize_a_past_restart() {
    let mut clock = construction_clock(24 * H);
    clock.construction_restart.as_mut().unwrap().valid = interval(0, H);
    let result = audit(&clock).unwrap();
    assert!(!result.admissible);
    assert_eq!(result.at_decision.cycle_left, None);
    assert!(result.exceptions.iter().any(|item| item.kind == "ConstructionRestart24" && !item.eligible));
}

#[test]
fn unknown_history_may_be_cleared_by_proven_restarts_but_not_by_assumption() {
    let complete_reset =
        complete(&[(-35 * H, -34 * H, Duty::Unknown), (-34 * H, 0, Duty::OffDuty), (0, H, Duty::Driving)], 0);
    assert!(audit(&complete_reset).unwrap().admissible);
    let only_daily =
        complete(&[(-11 * H, -10 * H, Duty::Unknown), (-10 * H, 0, Duty::OffDuty), (0, H, Duty::Driving)], 0);
    assert!(!has(&only_daily, FindingKind::DailyRestUnknown, false));
    assert!(has(&only_daily, FindingKind::HistoryUnknown, false));
    let future_unknown = ordinary(&[(Duty::Unknown, H)]);
    assert!(!audit(&future_unknown).unwrap().admissible);
}

#[test]
fn missing_pins_records_and_unsupported_editions_are_explicit_105() {
    let base = ordinary(&[(Duty::Driving, H)]);
    let mut clock = base.clone();
    clock.rule = None;
    assert!(has(&clock, FindingKind::RuleUnknown, false));
    clock = base.clone();
    clock.rule.as_mut().unwrap().edition = "1995".into();
    assert!(has(&clock, FindingKind::RuleUnknown, false));
    clock = base.clone();
    clock.rule.as_mut().unwrap().valid = interval(-34 * H, H - 1);
    assert!(has(&clock, FindingKind::RuleOutsideSupport, false));
    clock = base.clone();
    clock.records_evidence = None;
    assert!(has(&clock, FindingKind::HistoryUnknown, false));
    clock = base.clone();
    clock.carrier_day_origin = None;
    assert!(has(&clock, FindingKind::CycleUnknown, false));
}

#[test]
fn other_work_after_limits_is_not_itself_an_illegal_driving_finding() {
    let clock = ordinary(&[(Duty::OnDuty, 63 * H)]);
    let result = audit(&clock).unwrap();
    assert!(result.admissible, "{:?}", result.findings);
    assert_eq!(result.at_end.cycle_left, Some(Span(0)));
    assert_eq!(result.at_end.window_left, Some(Span(0)));
}

#[test]
fn malformed_coverage_is_an_input_error_and_work_charge_saturates() {
    let mut clock = ordinary(&[(Duty::Driving, H)]);
    clock.segments[1].interval = interval(1, H);
    assert_eq!(audit(&clock).unwrap_err().code, RefusalCode::InfeasibleAction);
    let mut duplicate = ordinary(&[(Duty::Driving, H)]);
    duplicate.segments[1].id = duplicate.segments[0].id.clone();
    assert_eq!(audit(&duplicate).unwrap_err().code, RefusalCode::InfeasibleAction);
    assert_eq!(work_units(&duplicate), work_units_for(2, 0));
    assert_eq!(work_units_for(usize::MAX, usize::MAX), usize::MAX);
}
