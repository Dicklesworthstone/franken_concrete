//! Patterns and causes worked out by hand, and what the records of a plant must be (plan §12.3).
use fconc_core::refusal::RefusalCode;
use fconc_core::units::Rational;
use fconc_core::yield_audit::calibration::CheckPoint;
use fconc_core::yield_causes::{
    Cause, DrawDown, Fresh, FreshTest, Metered, Range, Reading, Records, Report, ScaleTest, Seen, State, causes,
    percent,
};

fn n(value: i128) -> Rational {
    Rational::integer(value)
}

fn q(num: i128, den: i128) -> Rational {
    Rational::new(num, den).unwrap()
}

/// Nine readings without any error, of a scale that shows 100 pounds for each 99 and of cement that weighs 5/4 of what
/// its level is taken for: a reading moves by 4/5 of the book and by 1/125 of the cement batched.
fn exact() -> Records {
    let trucks = [100_000, 0, 150_000, 50_000, 0, 200_000, 0, 100_000];
    let batches = [60_000, 75_000, 90_000, 40_000, 85_000, 70_000, 95_000, 55_000];
    let mut stock = 160_000;
    let mut readings = vec![Reading {
        day: 100,
        stock_lb: n(stock),
        received_lb: n(0),
        other_lb: n(0),
        batched_lb: n(0),
        designed_lb: n(0),
    }];
    for (day, (truck, batch)) in (101..).zip(trucks.into_iter().zip(batches)) {
        stock += (truck - batch) * 4 / 5 + batch / 125;
        readings.push(Reading {
            day,
            stock_lb: n(stock),
            received_lb: n(truck),
            other_lb: n(0),
            batched_lb: n(batch),
            designed_lb: n(batch),
        });
    }
    Records {
        plant: "A".into(),
        period: "one".into(),
        readings,
        scale_test: None,
        draw_down: None,
        fresh_tests: Vec::new(),
    }
}

fn points(of: &[(i128, i128)]) -> Vec<CheckPoint> {
    let weights = |(applied, indicated): &(i128, i128)| CheckPoint {
        applied_lb: n(*applied),
        indicated_lb: n(*indicated),
        substitution_ref: (*applied > 1_000).then(|| "step".to_owned()),
    };
    of.iter().map(weights).collect()
}

fn test_weights() -> ScaleTest {
    ScaleTest {
        day: 104,
        adjusted_in_period: false,
        same_on: None,
        evidence: "weights".into(),
        capacity_lb: n(10_000),
        test_weights_lb: n(1_000),
        error_lb: n(2),
        batches_from_lb: n(4_000),
        batches_to_lb: n(6_000),
        points: points(&[(0, 0), (1_000, 1_010), (5_000, 5_050), (8_000, 8_080)]),
    }
}

fn state(report: &Report, cause: Cause) -> State {
    report.causes.iter().find(|row| row.0 == cause).unwrap().1
}

fn told(range: &Range) -> [String; 2] {
    [percent(&range.low), percent(&range.high)]
}

fn refused(records: &Records) -> RefusalCode {
    causes(records).unwrap_err().refusal_code()
}

#[test]
fn readings_without_error_give_back_both_shares_exactly() {
    let report = causes(&exact()).unwrap();
    let found = report.patterns.as_ref().unwrap();
    // 100 for each 99 is 1.0101...%, and 5/4 is a quarter more.
    assert_eq!(found.with_batching.best.digits(), ("1".into(), "99".into()));
    assert_eq!(found.with_batching.range, Range { low: q(1, 99).into(), high: q(1, 99).into() });
    assert_eq!(found.with_batching.seen, Seen::Above);
    let stock = found.with_stock.as_ref().unwrap();
    assert_eq!((stock.best.digits(), stock.seen), (("1".into(), "4".into()), Seen::Above));
    assert_eq!(found.error_lb.digits().0, "0");
    // Both patterns are plain to see, and still nothing is shown.
    for cause in [Cause::Scale, Cause::DeliveriesOrLosses, Cause::Silo, Cause::Dosing] {
        assert_eq!(state(&report, cause), State::Indeterminate, "{cause:?}");
    }
    assert_eq!(state(&report, Cause::FieldWater), State::Unknown);
}

#[test]
fn only_its_own_measurement_shows_a_cause() {
    let mut records = exact();
    records.scale_test = Some(test_weights());
    let report = causes(&records).unwrap();
    // 1% too much and 2 pounds of 4,000 more or less. What the scale explains is left to nobody else.
    assert_eq!(told(report.scale.as_ref().unwrap()), ["0.95", "1.05"]);
    assert_eq!(state(&report, Cause::Scale), State::Shown);
    assert_eq!(state(&report, Cause::DeliveriesOrLosses), State::NotSeen);
    // The batches show what the designs ask for, so really they got 1/1.0105 to 1/1.0095 of it.
    assert_eq!(told(report.dosing.as_ref().unwrap()), ["-1.04", "-0.94"]);
    assert_eq!((state(&report, Cause::Dosing), state(&report, Cause::Silo)), (State::Shown, State::Indeterminate));

    // A scale that is right on one day does not explain the pattern. It may have been off on the others.
    records.scale_test.as_mut().unwrap().points = points(&[(0, 0), (1_000, 1_000), (8_000, 8_000)]);
    let report = causes(&records).unwrap();
    assert_eq!(told(report.scale.as_ref().unwrap()), ["-0.05", "0.05"]);
    for cause in [Cause::Scale, Cause::DeliveriesOrLosses, Cause::Dosing] {
        assert_eq!(state(&report, cause), State::Indeterminate, "{cause:?}");
    }
    // As designed if the test holds for every day, and 1% less if the whole pattern is the scale's: 99/100 of it.
    assert_eq!(told(report.dosing.as_ref().unwrap()), ["-1.00", "0.05"]);
    // Right on two days far apart, it leaves the whole pattern to the deliveries, and the batches are as designed.
    let test = records.scale_test.as_mut().unwrap();
    (test.day, test.same_on) = (100, Some(108));
    let report = causes(&records).unwrap();
    assert_eq!(state(&report, Cause::Scale), State::RuledOut);
    assert_eq!(state(&report, Cause::DeliveriesOrLosses), State::Indeterminate);
    assert_eq!(state(&report, Cause::Dosing), State::RuledOut);

    // 200,000 pounds by the level, 1,000 more or less, that weighed 250,000, 500 more or less.
    records.draw_down = Some(DrawDown {
        day: 100,
        evidence: "scale house".into(),
        before_lb: n(210_000),
        after_lb: n(10_000),
        reading_error_lb: n(1_000),
        weighed_lb: n(250_000),
        weighed_error_lb: n(500),
    });
    let report = causes(&records).unwrap();
    assert_eq!(told(report.density.as_ref().unwrap()), ["24.13", "25.88"]);
    assert_eq!(state(&report, Cause::Silo), State::Shown);

    // 199,500/201,000 to 200,500/199,000: the level is right. The pattern in the readings then has another reason.
    records.draw_down.as_mut().unwrap().weighed_lb = n(200_000);
    let report = causes(&records).unwrap();
    assert_eq!(told(report.density.as_ref().unwrap()), ["-0.75", "0.75"]);
    assert_eq!(state(&report, Cause::Silo), State::RuledOut);

    // 1.5% heavier, 0.75 more or less: surely not 0 and still nothing to speak of. The readings alone say more.
    records.draw_down.as_mut().unwrap().weighed_lb = n(203_000);
    let report = causes(&records).unwrap();
    assert_eq!(told(report.density.as_ref().unwrap()), ["0.75", "2.26"]);
    assert_eq!(state(&report, Cause::Silo), State::Indeterminate);
}

/// 4% of air, and 150 pounds a cubic foot without it by the batch: with so much more water it weighs less.
fn site(day: i64, pcf: Rational, counted: Option<Rational>) -> FreshTest {
    FreshTest {
        day,
        ticket_gal_per_yd3: n(0),
        fresh: Some(Fresh { pcf, air_percent: n(4), airfree_pcf: n(150) }),
        metered: counted.map(|gal_per_yd3| Metered { gal_per_yd3, error_gal_per_yd3: q(1, 10) }),
    }
}

#[test]
fn light_concrete_hints_at_water_and_only_the_meter_shows_it() {
    let mut records = exact();
    // 148.75 without air: 27 x 0.96 x 1.25 / 86.35 cubic feet of water, 2.8068 gallons.
    let light = q(1_428, 10);
    records.fresh_tests = (100..104).map(|day| site(day, light, None)).collect();
    let report = causes(&records).unwrap();
    let found = report.water.as_ref().unwrap().by_weight.clone().unwrap();
    assert_eq!((found.best.decimal(4), found.seen), ("2.8068".into(), Seen::Above));
    assert_eq!(state(&report, Cause::FieldWater), State::Indeterminate);

    // Meters that counted nothing do not explain why the concrete is light: water may have come past them.
    records.fresh_tests = (100..104).map(|day| site(day, light, Some(n(0)))).collect();
    let report = causes(&records).unwrap();
    assert_eq!(state(&report, Cause::FieldWater), State::Indeterminate);
    assert_eq!(report.water.unwrap().not_metered.unwrap().seen, Seen::Above);
    // Concrete as heavy as its batch, 144 with its air, rules it out in these loads.
    records.fresh_tests = (100..104).map(|day| site(day, n(144), Some(n(0)))).collect();
    let water = causes(&records).unwrap();
    assert_eq!(state(&water, Cause::FieldWater), State::RuledOut);
    // The meters alone do not.
    for test in &mut records.fresh_tests {
        test.fresh = None;
    }
    assert_eq!(state(&causes(&records).unwrap(), Cause::FieldWater), State::NotSeen);
    records.fresh_tests = (100..104).map(|day| site(day, n(144), Some(n(0)))).collect();

    records.fresh_tests[2].metered.as_mut().unwrap().gal_per_yd3 = n(2);
    let report = causes(&records).unwrap();
    let water = report.water.as_ref().unwrap();
    assert_eq!((water.tests, water.metered, water.over, water.clean), (4, 4, 1, 3));
    assert_eq!(water.metered_mean.as_ref().unwrap().decimal(2), "0.50");
    assert_eq!(state(&report, Cause::FieldWater), State::Shown);

    // A count that may be off by as much as it found shows nothing and rules nothing out.
    records.fresh_tests[2].metered.as_mut().unwrap().error_gal_per_yd3 = n(2);
    let report = causes(&records).unwrap();
    assert_eq!((report.water.as_ref().unwrap().over, report.water.as_ref().unwrap().clean), (0, 3));
    assert_eq!(state(&report, Cause::FieldWater), State::NotSeen);

    // Water that the ticket names is no secret, by meter or by weight.
    for test in &mut records.fresh_tests {
        *test = FreshTest { ticket_gal_per_yd3: n(2), ..site(test.day, light, Some(n(2))) };
    }
    let report = causes(&records).unwrap();
    assert_eq!(report.water.as_ref().unwrap().by_weight.as_ref().unwrap().best.decimal(4), "0.8068");
    assert_eq!(report.water.as_ref().unwrap().over, 0);
}

#[test]
fn coarse_readings_say_nothing_in_either_direction() {
    let mut records = exact();
    for (at, reading) in records.readings.iter_mut().enumerate() {
        let off = if at % 2 == 0 { 60_000 } else { -60_000 };
        reading.stock_lb = reading.stock_lb.checked_add(n(off + 60_000)).unwrap();
    }
    let report = causes(&records).unwrap();
    assert!(report.noise.as_ref().unwrap().refused);
    for cause in [Cause::Scale, Cause::DeliveriesOrLosses, Cause::Silo, Cause::Dosing] {
        assert_eq!(state(&report, cause), State::Unknown, "{cause:?}");
    }
    // A measurement of its own does not need the readings.
    records.scale_test = Some(test_weights());
    let report = causes(&records).unwrap();
    assert_eq!(state(&report, Cause::Scale), State::Shown);
    assert_eq!(state(&report, Cause::DeliveriesOrLosses), State::Unknown);
}

#[test]
fn records_that_cannot_carry_an_answer_are_refused() {
    let with = |change: fn(&mut Records)| {
        let mut records = exact();
        records.scale_test = Some(test_weights());
        records.fresh_tests = vec![site(100, n(144), None)];
        change(&mut records);
        records
    };
    let outside = RefusalCode::OutsideValidityBox;
    assert!(causes(&with(|_| ())).is_ok());
    assert_eq!(refused(&with(|r| r.readings.truncate(7))), outside);
    assert_eq!(refused(&with(|r| r.readings[3].day = 102)), outside);
    assert_eq!(refused(&with(|r| r.readings[0].batched_lb = n(1))), outside);
    assert_eq!(refused(&with(|r| r.readings[2].batched_lb = n(-1))), outside);
    assert_eq!(refused(&with(|r| r.readings[2].batched_lb = q(1, 3))), outside);
    assert_eq!(refused(&with(|r| r.readings[2].batched_lb = n(10_000_001))), outside);
    assert_eq!(refused(&with(|r| r.readings.iter_mut().for_each(|reading| reading.designed_lb = n(0)))), outside);
    assert_eq!(refused(&with(|r| r.fresh_tests[0].fresh = None)), outside);
    assert_eq!(refused(&with(|r| r.fresh_tests[0].fresh.as_mut().unwrap().air_percent = n(25))), outside);
    assert_eq!(refused(&with(|r| r.fresh_tests[0].fresh.as_mut().unwrap().pcf = n(90))), outside);
    let elsewhen = RefusalCode::SupportMismatch;
    assert_eq!(refused(&with(|r| r.fresh_tests[0].day = 109)), elsewhen);
    assert_eq!(refused(&with(|r| r.scale_test.as_mut().unwrap().day = 99)), elsewhen);
    assert_eq!(refused(&with(|r| r.scale_test.as_mut().unwrap().adjusted_in_period = true)), elsewhen);
    assert_eq!(refused(&with(|r| r.scale_test.as_mut().unwrap().same_on = Some(107))), elsewhen);
    assert_eq!(refused(&with(|r| r.scale_test.as_mut().unwrap().same_on = Some(109))), elsewhen);
    let untested = RefusalCode::BatchToleranceExceeded;
    assert_eq!(refused(&with(|r| r.scale_test.as_mut().unwrap().evidence = " ".into())), untested);
    assert_eq!(refused(&with(|r| r.scale_test.as_mut().unwrap().test_weights_lb = n(999))), untested);
    assert_eq!(refused(&with(|r| r.scale_test.as_mut().unwrap().batches_to_lb = n(8_001))), untested);
    assert_eq!(refused(&with(|r| r.scale_test.as_mut().unwrap().batches_from_lb = n(0))), untested);
    assert_eq!(refused(&with(|r| r.scale_test.as_mut().unwrap().points[2].substitution_ref = None)), untested);
    assert_eq!(refused(&with(|r| r.scale_test.as_mut().unwrap().points.swap(1, 2))), untested);
    assert_eq!(refused(&with(|r| r.scale_test.as_mut().unwrap().error_lb = n(4_000))), untested);
}

#[test]
fn a_plant_that_does_the_same_every_day_shows_no_pattern() {
    let mut records = exact();
    for reading in &mut records.readings[1..] {
        (reading.received_lb, reading.batched_lb, reading.designed_lb) = (n(60_000), n(60_000), n(60_000));
    }
    let report = causes(&records).unwrap();
    assert!(report.patterns.is_none() && report.noise.is_none());
    assert_eq!(state(&report, Cause::Scale), State::Unknown);
    assert_eq!(state(&report, Cause::Dosing), State::Unknown);
}
