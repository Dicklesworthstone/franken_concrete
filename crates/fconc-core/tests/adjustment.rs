//! Known answers for FX-RMX-WATER-01…04 and INV-RMX-7.
use fconc_core::adjustment::*;
use fconc_core::refusal::RefusalCode;
use fconc_core::units::Rational;
use fconc_core::water::{BatchWaterInput, UptakeTiming, WaterBatch};

fn kg(n: i128) -> Rational {
    Rational::integer(n)
}
fn r(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}
fn incremental() -> AdjustmentMode {
    AdjustmentMode::Incremental { max_discharged_fraction: r(1, 10) }
}
fn protocol(mode: AdjustmentMode) -> AdjustmentProtocol {
    AdjustmentProtocol {
        source: "order/A".into(),
        edition: "v1".into(),
        mode,
        max_wcm: r(1, 2),
        max_total_kg: Some(kg(12)),
        authorizers: vec!["buyer".into()],
        permits: vec![AdjustmentPermit {
            location: AdjustmentLocation::Site,
            automated: false,
            earliest_s: 5,
            latest_s: 100,
            increment_max_kg: Some(kg(6)),
        }],
        min_mixing_revs: 30,
    }
}
fn book(mode: AdjustmentMode) -> AdjustmentBook {
    AdjustmentBook::new(protocol(mode), RemainingLoad::new(kg(1000), kg(100), kg(40)).unwrap()).unwrap()
}
fn inc(id: u64, add: Rational) -> WaterIncrement {
    WaterIncrement {
        record: format!("measurement/{id}"),
        authority: "buyer".into(),
        kg: add,
        location: AdjustmentLocation::Site,
        automated: false,
        elapsed_s: 10,
    }
}
fn assert_refused(book: &mut AdjustmentBook, increment: WaterIncrement) {
    let before = book.clone();
    assert_eq!(book.admit(increment).unwrap_err().code, RefusalCode::UnauthorizedWater);
    assert_eq!(*book, before);
}

#[test]
fn two_increments_mix_and_resample_against_the_remaining_allowance() {
    let mut book = book(incremental());
    book.admit(inc(0, kg(5))).unwrap();
    assert_eq!(book.remaining().mass_kg(), kg(1005));
    assert_eq!(book.mixing_revs_due(), 30);
    assert!(book.sample_due());
    for _ in 0..2 {
        book.record_mixing_revolutions("measurement/0", 29).unwrap();
        assert_eq!(book.mixing_revs_due(), 1);
    }
    assert!(book.representative_sample("post/0").is_err());
    assert_refused(&mut book, inc(1, kg(5)));
    book.record_mixing_revolutions("measurement/0", 30).unwrap();
    book.representative_sample("post/0").unwrap();
    book.admit(inc(1, kg(5))).unwrap();
    assert_eq!(book.remaining().mass_kg(), kg(1010));
    assert_eq!(book.remaining().wcm().unwrap(), r(1, 2));
    assert_eq!(book.cumulative_kg(), kg(10));
    let before = book.clone();
    book.admit(inc(1, kg(5))).unwrap();
    assert_eq!(book, before);
    assert_refused(&mut book, inc(1, kg(4)));
    assert!(book.record_mixing_revolutions("measurement/0", 30).is_err());
    assert_eq!(book.mixing_revs_due(), 30);
    book.record_mixing_revolutions("measurement/1", 30).unwrap();
    assert!(book.representative_sample("post/0").is_err());
    let pending = book.clone();
    book.record_sample_for("measurement/0", "post/0").unwrap();
    assert_eq!(book, pending);
    assert!(book.record_sample_for("measurement/0", "late-prior-sample").is_err());
    assert_eq!(book, pending);
    assert_eq!(book.representative_samples()[0].after_increment, "measurement/0");
    assert!(book.discharge_mixed(kg(1010)).is_err());
    book.discharge_mixed(kg(1)).unwrap();
    assert!(book.sample_due());
    book.representative_sample("post/1").unwrap();
    book.discharge_mixed(kg(100)).unwrap();
    assert_eq!(book.remaining().cementitious_kg(), kg(90));
    assert_eq!(book.remaining().water_kg(), kg(45));
    assert_eq!(book.cumulative_kg(), kg(10));
}
#[test]
fn small_preliminary_discharge_preserves_eligibility_and_scales_remaining_binder() {
    let mut at_limit = book(incremental());
    at_limit.discharge_mixed(kg(100)).unwrap();
    assert_eq!(at_limit.remaining().cementitious_kg(), kg(90));
    assert_eq!(at_limit.remaining().water_kg(), kg(36));
    at_limit.admit(inc(1, kg(5))).unwrap();
    at_limit.record_mixing_revolutions("measurement/1", 30).unwrap();
    // Five would fit the full-load allowance. The remaining 90 kg of binder permits only four.
    assert_refused(&mut at_limit, inc(2, kg(5)));
    at_limit.admit(inc(2, kg(4))).unwrap();
    let mut late = book(incremental());
    late.discharge_mixed(kg(101)).unwrap();
    assert_refused(&mut late, inc(1, kg(1)));
}
#[test]
fn twenty_excess_sequences_refuse_at_the_first_crossing() {
    for n in 1..=20 {
        let mut b = book(incremental());
        let step = r(1, n);
        for id in 0..10 * n {
            let increment = inc(id as u64, step);
            let record = increment.record.clone();
            b.admit(increment).unwrap();
            b.record_mixing_revolutions(&record, 30).unwrap();
        }
        assert_eq!(b.remaining().wcm().unwrap(), r(1, 2));
        assert_refused(&mut b, WaterIncrement { record: "crossing".into(), ..inc(0, step) });
    }
}
#[test]
fn single_before_discharge_and_order_specific_time_place_authority_and_total() {
    let mut single = book(AdjustmentMode::SingleBeforeDischarge);
    single.admit(inc(0, kg(1))).unwrap();
    single.record_mixing_revolutions("measurement/0", 30).unwrap();
    assert_refused(&mut single, inc(1, kg(1)));
    let mut sampled = book(AdjustmentMode::SingleBeforeDischarge);
    sampled.discharge_mixed(r(1, 10)).unwrap();
    assert_refused(&mut sampled, inc(0, kg(1)));

    let mut p = protocol(incremental());
    p.max_total_kg = Some(kg(2));
    let mut b = AdjustmentBook::new(p, RemainingLoad::new(kg(1000), kg(100), kg(40)).unwrap()).unwrap();
    let base = inc(0, kg(1));
    for bad in [
        WaterIncrement { record: " ".into(), ..base.clone() },
        WaterIncrement { authority: "unlisted".into(), ..base.clone() },
        WaterIncrement { location: AdjustmentLocation::Plant, ..base.clone() },
        WaterIncrement { automated: true, ..base.clone() },
        WaterIncrement { elapsed_s: 4, ..base.clone() },
        WaterIncrement { elapsed_s: 101, ..base.clone() },
        WaterIncrement { kg: kg(7), ..base.clone() },
        WaterIncrement { kg: kg(-1), ..base.clone() },
    ] {
        assert_refused(&mut b, bad);
    }
    b.admit(inc(0, kg(2))).unwrap();
    b.record_mixing_revolutions("measurement/0", 30).unwrap();
    assert_refused(&mut b, inc(1, r(1, 1000)));
}

#[test]
fn forbidden_actual_addition_changes_only_physical_truth_and_replays_after_split_do_not_redose() {
    let zero = Some(kg(0));
    let batch = WaterBatch::new(
        BatchWaterInput {
            cementitious_kg: kg(100),
            metered_kg: Some(kg(40)),
            ice_kg: zero,
            admixture_water_kg: zero,
            wash_water_kg: zero,
            wash_solids_kg: zero,
            aggregates: vec![],
        },
        UptakeTiming::Delayed,
    )
    .unwrap();
    let mut b = book(AdjustmentMode::Forbidden);
    let mut physical = DeliveryWaterTruth::new(kg(1000), &batch).unwrap();
    b.discharge_mixed(kg(100)).unwrap();
    physical.discharge_mixed(kg(100)).unwrap();
    assert_refused(&mut b, inc(1, kg(5)));
    let event = ActualWaterAdded { record: "hose/1".into(), authority: None, kg: kg(5) };
    physical.observe(event.clone()).unwrap();
    assert_eq!(physical.remaining().wcm().unwrap(), r(41, 90));
    assert_eq!(physical.mobile_kg(), kg(41));
    assert_eq!(physical.remaining().mass_kg(), kg(905));
    assert_eq!(b.remaining().wcm().unwrap(), r(2, 5));
    physical.discharge_mixed(kg(181)).unwrap();
    let before = physical.clone();
    physical.observe(event.clone()).unwrap();
    assert!(physical.observe(ActualWaterAdded { kg: kg(6), ..event.clone() }).is_err());
    assert_eq!(physical, before);
    assert_eq!(physical.mobile_kg(), r(164, 5));
    assert_eq!(physical.remaining().cementitious_kg(), kg(72));
    physical.discharge_mixed(kg(724)).unwrap();
    physical.observe(event).unwrap();
    assert_eq!(physical.mobile_kg(), kg(0));
    assert!(physical.observe(ActualWaterAdded { record: "after".into(), authority: None, kg: kg(1) }).is_err());
}
