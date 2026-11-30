//! Toy fixtures for ADR-UNIT-12 and ADR-ID-01/03. These tables are bounded synthetic inputs, not a tzdb release.

use fconc_core::ids::{IdMint, Plant};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{
    CalendarRef, CivilDate, CivilMonth, CivilRules, ConcreteTime, FoldRule, GapRule, Interval, LocalDateTime,
    OffsetTransition, QuadStamp, SiteCivilTime, Span, TimeError,
};

fn time(micros: i64) -> ConcreteTime {
    ConcreteTime::from_micros(micros)
}

fn calendar(namespace: u64) -> CalendarRef {
    CalendarRef::Site(IdMint::new(namespace).unwrap().mint::<Plant>().unwrap())
}

fn local(year: i32, month: u8, day: u8, hour: u8, minute: u8) -> LocalDateTime {
    LocalDateTime::new(year, month, day, hour, minute, 0, 0).unwrap()
}

fn fixed(offset: i32) -> SiteCivilTime {
    SiteCivilTime::new(
        calendar(1),
        "Etc/Fixture",
        "fixture-v1",
        Interval::new(time(i64::MIN), time(i64::MAX)).unwrap(),
        offset,
        vec![],
        CivilRules { fold: FoldRule::RequireSourceOffset, gap: GapRule::Refuse },
    )
    .unwrap()
}

fn us_site(west: bool, rules: CivilRules) -> SiteCivilTime {
    let (namespace, zone, offset, spring, fall) = if west {
        (2, "America/Los_Angeles", -28_800, 1_710_064_800_000_000, 1_730_624_400_000_000)
    } else {
        (1, "America/New_York", -18_000, 1_710_054_000_000_000, 1_730_613_600_000_000)
    };
    SiteCivilTime::new(
        calendar(namespace),
        zone,
        "fixture-2024",
        Interval::new(time(1_704_067_200_000_000), time(1_735_689_600_000_000)).unwrap(),
        offset,
        vec![
            OffsetTransition { at: time(spring), offset_after_seconds: offset + 3600 },
            OffsetTransition { at: time(fall), offset_after_seconds: offset },
        ],
        rules,
    )
    .unwrap()
}

#[test]
fn time_arithmetic_refuses_overflow_and_preserves_minimum_subtraction() {
    assert_eq!(time(i64::MAX).checked_add(Span::from_micros(1)).unwrap_err().code, RefusalCode::TimeOverflow);
    assert_eq!(time(i64::MIN).checked_sub(Span::from_micros(1)).unwrap_err().code, RefusalCode::TimeOverflow);
    assert_eq!(time(i64::MIN).checked_sub(Span::from_micros(i64::MIN)), Ok(time(0)));
    assert_eq!(time(i64::MAX).duration_since(time(i64::MIN)).unwrap_err().code, RefusalCode::TimeOverflow);
    assert_eq!(Span::from_days(i64::MAX).unwrap_err().code, RefusalCode::TimeOverflow);
    assert_eq!(Span::from_micros(i64::MIN).checked_mul(-1).unwrap_err().code, RefusalCode::TimeOverflow);
    assert_eq!(Span::from_seconds(-60).unwrap(), Span::from_minutes(-1).unwrap());
    assert_eq!(TimeError::Overflow.refusal(), RefusalCode::TimeOverflow);
    assert_eq!(TimeError::Overflow.refusal().exit(), 3);
    for value in [i64::MIN, -1, 0, 1, i64::MAX] {
        assert_eq!(ConcreteTime::from_le_bytes(time(value).to_le_bytes()), time(value));
    }
}

#[test]
fn interval_is_nonempty_half_open_and_does_not_order_different_calendars() {
    assert_eq!(Interval::new(time(1), time(1)), Err(TimeError::InvalidInterval));
    let interval = Interval::new(time(1), time(3)).unwrap();
    assert!(!interval.contains(&time(0)));
    assert!(interval.contains(&time(1)));
    assert!(interval.contains(&time(2)));
    assert!(!interval.contains(&time(3)));
    let date = CivilDate::new(2024, 2, 29, calendar(1)).unwrap();
    let other = CivilDate::new(2024, 3, 1, calendar(2)).unwrap();
    assert_eq!(date.checked_cmp(&other), Err(TimeError::CalendarMismatch));
    assert_eq!(Interval::new(date, other), Err(TimeError::CalendarMismatch));
    let a = CivilMonth::new(2024, 2, calendar(1)).unwrap();
    let b = CivilMonth::new(2024, 3, calendar(2)).unwrap();
    assert_eq!(a.partial_cmp(&b), None);
}

#[test]
fn bitemporal_view_checks_both_availability_and_journal_anchor() {
    let stamp = QuadStamp {
        valid_from: time(10),
        valid_to: time(10),
        collected: time(20),
        available: time(30),
        recorded: time(40),
    };
    assert!(stamp.visible_as_of(time(30), time(40)));
    assert!(!stamp.visible_as_of(time(29), time(40)));
    assert!(!stamp.visible_as_of(time(30), time(39)));
    let backfill = QuadStamp { valid_from: time(0), valid_to: time(0), ..stamp };
    assert_eq!(
        backfill.ensure_visible_as_of(time(10), time(100)).unwrap_err().code,
        RefusalCode::AvailableAfterDecision
    );
    assert_eq!(TimeError::Unavailable.refusal().number(), 206);
}

#[test]
fn utc_known_answers_cover_epoch_negative_time_leap_century_and_microseconds() {
    let utc = fixed(0);
    for (micros, fields) in [
        (0, (1970, 1, 1, 0, 0, 0, 0)),
        (-1, (1969, 12, 31, 23, 59, 59, 999_999)),
        (951_827_696_000_123, (2000, 2, 29, 12, 34, 56, 123)),
        (-2_203_891_200_000_000, (1900, 3, 1, 0, 0, 0, 0)),
    ] {
        let projection = utc.project(time(micros)).unwrap();
        assert_eq!(projection.local.fields(), fields);
        assert_eq!(utc.resolve(projection.local, None).unwrap().utc, time(micros));
    }
    assert_eq!(CivilDate::new(1900, 2, 29, calendar(1)), Err(TimeError::InvalidCivilDate));
    assert_eq!(CivilDate::new(2000, 2, 29, calendar(1)).unwrap().iso_date(), "2000-02-29");
    assert!(CivilDate::new(2100, 2, 29, calendar(1)).is_err());
    assert!(LocalDateTime::new(2024, 1, 1, 0, 0, 60, 0).is_err());
    assert!(LocalDateTime::new(2024, 1, 1, 0, 0, 0, 1_000_000).is_err());
}

#[test]
fn every_day_in_a_gregorian_era_matches_an_independent_calendar_walk() {
    let utc = fixed(0);
    let mut expected_year = 2000;
    let mut expected_month = 1;
    let mut expected_day = 1;
    // 2000-01-01 at the Unix epoch offset, then walk all 146097 days in a Gregorian 400-year era.
    let start = time(946_684_800_000_000);
    for day in 0..146_097 {
        let instant = start.checked_add(Span::from_days(day).unwrap()).unwrap();
        let projection = utc.project(instant).unwrap();
        assert_eq!(projection.local.fields(), (expected_year, expected_month, expected_day, 0, 0, 0, 0));
        assert_eq!(utc.resolve(projection.local, None).unwrap().utc, instant);
        let leap = expected_year % 4 == 0 && (expected_year % 100 != 0 || expected_year % 400 == 0);
        let length = match expected_month {
            2 => {
                if leap {
                    29
                } else {
                    28
                }
            }
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        expected_day += 1;
        if expected_day > length {
            expected_day = 1;
            expected_month += 1;
        }
        if expected_month > 12 {
            expected_month = 1;
            expected_year += 1;
        }
    }
    assert_eq!((expected_year, expected_month, expected_day), (2400, 1, 1));
}

#[test]
fn civil_days_span_23_and_25_hours_at_two_us_sites() {
    for west in [false, true] {
        let site = us_site(west, CivilRules { fold: FoldRule::Earlier, gap: GapRule::Refuse });
        for (month, first, next, hours) in [(3, 10, 11, 23), (11, 3, 4, 25)] {
            let start = site.resolve(local(2024, month, first, 0, 0), None).unwrap().utc;
            let end = site.resolve(local(2024, month, next, 0, 0), None).unwrap().utc;
            assert_eq!(end.duration_since(start).unwrap(), Span::from_hours(hours).unwrap());
        }
    }
}

#[test]
fn folds_use_registered_earlier_rule_or_explicit_source_offset() {
    for west in [false, true] {
        let earlier = us_site(west, CivilRules { fold: FoldRule::Earlier, gap: GapRule::Refuse });
        let strict = us_site(west, CivilRules { fold: FoldRule::RequireSourceOffset, gap: GapRule::Refuse });
        let standard = if west { -28_800 } else { -18_000 };
        let reading = local(2024, 11, 3, 1, 30);
        let first = earlier.resolve(reading, None).unwrap();
        let second = earlier.resolve(reading, Some(standard)).unwrap();
        assert_eq!(first.offset_seconds, standard + 3600);
        assert_eq!(second.utc.duration_since(first.utc).unwrap(), Span::from_hours(1).unwrap());
        assert_eq!(strict.resolve(reading, None), Err(TimeError::AmbiguousCivilTime));
        assert_eq!(strict.resolve(reading, Some(standard)).unwrap().utc, second.utc);
        assert_eq!(strict.resolve(reading, Some(0)), Err(TimeError::AmbiguousCivilTime));
        assert_eq!(earlier.project(first.utc).unwrap().local, earlier.project(second.utc).unwrap().local);
    }
    assert_eq!(TimeError::AmbiguousCivilTime.refusal().number(), 238);
}

#[test]
fn gaps_never_normalize_without_a_registered_source_offset_rule() {
    let reading = local(2024, 3, 10, 2, 30);
    let strict = us_site(false, CivilRules { fold: FoldRule::Earlier, gap: GapRule::Refuse });
    let sourced = us_site(false, CivilRules { fold: FoldRule::Earlier, gap: GapRule::SourceOffset });
    assert_eq!(strict.resolve(reading, None), Err(TimeError::AmbiguousCivilTime));
    assert_eq!(strict.resolve(reading, Some(-18_000)), Err(TimeError::AmbiguousCivilTime));
    assert_eq!(sourced.resolve(reading, None), Err(TimeError::AmbiguousCivilTime));
    assert_eq!(sourced.resolve(reading, Some(0)), Err(TimeError::AmbiguousCivilTime));
    let resolved = sourced.resolve(reading, Some(-18_000)).unwrap();
    assert!(resolved.source_resolved_gap);
    assert_eq!(resolved.local, reading);
    assert_eq!(resolved.offset_seconds, -18_000);
    assert_eq!(resolved.utc, time(1_710_055_800_000_000));
    assert_ne!(sourced.project(resolved.utc).unwrap().local, reading);
}

#[test]
fn transition_boundaries_are_exact_and_negative_adjustment_crosses_mis_month() {
    let site = us_site(false, CivilRules { fold: FoldRule::Earlier, gap: GapRule::Refuse });
    let spring = time(1_710_054_000_000_000);
    assert_eq!(
        site.project(spring.checked_sub(Span::from_micros(1)).unwrap()).unwrap().local.fields(),
        (2024, 3, 10, 1, 59, 59, 999_999)
    );
    assert_eq!(site.project(spring).unwrap().local.fields(), (2024, 3, 10, 3, 0, 0, 0));
    let first = site.project(time(1_709_271_000_000_000)).unwrap(); // Mar 1, 00:30 local.
    let adjusted = site.project(first.utc.checked_add(Span::from_hours(-1).unwrap()).unwrap()).unwrap();
    assert_eq!(first.month.iso_month(), "2024-03");
    assert_eq!(adjusted.month.iso_month(), "2024-02");
    assert_eq!(adjusted.date.iso_date(), "2024-02-29");
}

#[test]
fn pin_and_interval_are_mandatory_and_rule_edits_change_reproduction_identity() {
    let interval = Interval::new(time(0), time(10_000_000)).unwrap();
    let rules = CivilRules { fold: FoldRule::Earlier, gap: GapRule::Refuse };
    let make = |version: &str, offset| {
        SiteCivilTime::new(calendar(1), "Etc/Fixture", version, interval, offset, vec![], rules)
    };
    assert_eq!(make("", 0), Err(TimeError::UnpinnedCalendar));
    assert_eq!(TimeError::UnpinnedCalendar.refusal().number(), 237);
    let original = make("v1", 0).unwrap();
    let changed = make("v2", 3600).unwrap();
    assert_ne!(original.pin().table_digest, changed.pin().table_digest);
    assert_ne!(original.project(time(0)).unwrap().local, changed.project(time(0)).unwrap().local);
    assert_eq!(original.project(time(10_000_000)), Err(TimeError::OutsideCalendarInterval));
    assert_eq!(original.project(time(-1)), Err(TimeError::OutsideCalendarInterval));
    let transitions = vec![
        OffsetTransition { at: time(1), offset_after_seconds: 3600 },
        OffsetTransition { at: time(1), offset_after_seconds: 0 },
    ];
    assert_eq!(
        SiteCivilTime::new(calendar(1), "Etc/Fixture", "v1", interval, 0, transitions, rules),
        Err(TimeError::InvalidTransitionTable)
    );
    assert_eq!(make("v1", 86_400), Err(TimeError::InvalidCivilTime));
    assert_eq!(make("v1", -86_400), Err(TimeError::InvalidCivilTime));
    assert_eq!(make("v1", i32::MIN), Err(TimeError::InvalidCivilTime));
}
