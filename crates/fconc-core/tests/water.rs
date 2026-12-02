//! Batch dosage and water custody known answers for §18.6.
use fconc_core::refusal::RefusalCode;
use fconc_core::units::Rational;
use fconc_core::water::{AggregateMoisture, BatchWaterInput, UptakeTiming, WaterBatch, WaterTransfer};

fn kg(n: i128) -> Rational {
    Rational::integer(n)
}

fn r(n: i128, d: i128) -> Rational {
    Rational::new(n, d).unwrap()
}

fn sources() -> BatchWaterInput {
    BatchWaterInput {
        cementitious_kg: kg(400),
        metered_kg: Some(kg(150)),
        ice_kg: Some(kg(8)),
        admixture_water_kg: Some(kg(2)),
        wash_water_kg: Some(kg(10)),
        wash_solids_kg: Some(kg(3)),
        aggregates: vec![
            // Surface moisture from sand adds 20 kg above SSD.
            AggregateMoisture { oven_dry_kg: kg(500), moisture: r(6, 100), absorption: r(2, 100) },
            // Coarse aggregate is 10 kg below SSD.
            AggregateMoisture { oven_dry_kg: kg(1000), moisture: r(1, 100), absorption: r(2, 100) },
        ],
    }
}

#[test]
fn signed_ssd_dosage_counts_every_source_and_melt_is_not_a_second_dose() {
    let mut batch = WaterBatch::new(sources(), UptakeTiming::Immediate).unwrap();
    assert_eq!(batch.aggregate_correction_kg(), kg(10));
    assert_eq!(batch.dosage_water_kg(), kg(180));
    assert_eq!(batch.dosage_wcm().unwrap(), r(45, 100));
    assert_eq!(batch.total_water_kg(), kg(210));
    assert_eq!(batch.phases().mobile_kg, kg(172));
    assert_eq!(batch.phases().absorbed_kg, kg(30));
    assert_eq!(batch.phases().wash_solids_kg, kg(3));
    assert_eq!(batch.phases().ice_kg, kg(8));
    batch.transfer(WaterTransfer::MeltIce, kg(8)).unwrap();
    assert_eq!(batch.phases().mobile_kg, kg(180));
    assert_eq!(batch.phases().ice_kg, kg(0));
    assert_eq!(batch.dosage_wcm().unwrap(), r(45, 100));
    assert_eq!(batch.phases().total_water_kg().unwrap(), kg(210));
}

#[test]
fn delayed_uptake_is_lot_bounded_and_does_not_revise_dosage() {
    let mut batch = WaterBatch::new(sources(), UptakeTiming::Delayed).unwrap();
    let full = WaterBatch::new(sources(), UptakeTiming::Immediate).unwrap();
    assert_eq!(batch.phases().mobile_kg, kg(182));
    assert_eq!(batch.phases().absorbed_kg, kg(20));
    assert_eq!(batch.remaining_uptake_kg(), &[kg(0), kg(10)]);
    assert_eq!(batch.dosage_wcm(), full.dosage_wcm());
    assert_ne!(batch.phases(), full.phases());
    batch.transfer(WaterTransfer::AggregateUptake { aggregate: 1 }, r(7, 2)).unwrap();
    assert_eq!(batch.remaining_uptake_kg(), &[kg(0), r(13, 2)]);
    assert_eq!(batch.phases().mobile_kg, r(357, 2));
    let before = batch.clone();
    for (index, amount) in [(0, kg(1)), (1, kg(7)), (2, kg(1))] {
        assert_eq!(
            batch.transfer(WaterTransfer::AggregateUptake { aggregate: index }, amount).unwrap_err().code,
            RefusalCode::ConservationViolation
        );
        assert_eq!(batch, before);
    }
    batch.transfer(WaterTransfer::AggregateUptake { aggregate: 1 }, r(13, 2)).unwrap();
    assert_eq!(batch.phases(), full.phases());
    assert_eq!(batch.phases().total_water_kg().unwrap(), full.total_water_kg());
    assert_eq!(batch.dosage_water_kg(), kg(180));
}

#[test]
fn ten_thousand_drying_binding_and_bleed_transfers_close_and_preserve_dosage() {
    let mut batch = WaterBatch::new(sources(), UptakeTiming::Immediate).unwrap();
    let mut state = 0x5b68_a2d1u32;
    for _ in 0..10_000 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let transfer = match state % 3 {
            0 => WaterTransfer::Evaporate,
            1 => WaterTransfer::Bleed,
            _ => WaterTransfer::Bind,
        };
        let amount = r(i128::from(1 + (state >> 16) % 5), 1000);
        batch.transfer(transfer, amount).unwrap();
        assert_eq!(batch.phases().total_water_kg().unwrap(), kg(210));
        assert_eq!(batch.dosage_wcm().unwrap(), r(45, 100));
    }
    assert!(batch.phases().mobile_kg < kg(172));
    assert!(batch.phases().evaporated_kg > kg(0));
    assert!(batch.phases().bleed_kg > kg(0));
    assert!(batch.phases().bound_kg > kg(0));
}

#[test]
fn equal_meter_and_different_solids_or_absorption_have_distinct_states() {
    let original = WaterBatch::new(sources(), UptakeTiming::Immediate).unwrap();
    let mut solids = sources();
    solids.wash_solids_kg = Some(kg(5));
    let solids = WaterBatch::new(solids, UptakeTiming::Immediate).unwrap();
    assert_ne!(solids.phases(), original.phases());
    assert_eq!(solids.total_water_kg(), original.total_water_kg());
    assert_eq!(solids.dosage_wcm(), original.dosage_wcm());

    let mut at_ssd = sources();
    at_ssd.aggregates[1].absorption = r(1, 100);
    let at_ssd = WaterBatch::new(at_ssd, UptakeTiming::Immediate).unwrap();
    assert_eq!(at_ssd.total_water_kg(), original.total_water_kg());
    assert_eq!(at_ssd.dosage_water_kg(), kg(190));
    assert_eq!(at_ssd.phases().mobile_kg, kg(182));
}

#[test]
fn missing_sources_physical_impossibilities_and_rational_overflow_refuse() {
    let mut unavailable = sources();
    unavailable.metered_kg = None;
    let mut missing_ice = sources();
    missing_ice.ice_kg = None;
    let mut missing_admixture = sources();
    missing_admixture.admixture_water_kg = None;
    let mut missing_wash = sources();
    missing_wash.wash_water_kg = None;
    let mut missing_solids = sources();
    missing_solids.wash_solids_kg = None;
    for input in [unavailable, missing_ice, missing_admixture, missing_wash, missing_solids] {
        assert_eq!(
            WaterBatch::new(input, UptakeTiming::Immediate).unwrap_err().code,
            RefusalCode::WaterSourcesIncomplete
        );
    }
    let mut input = sources();
    input.cementitious_kg = kg(0);
    assert_eq!(WaterBatch::new(input, UptakeTiming::Immediate).unwrap_err().code, RefusalCode::OutsideValidityBox);

    let mut batch = WaterBatch::new(sources(), UptakeTiming::Delayed).unwrap();
    let before = batch.clone();
    for (kind, amount) in
        [(WaterTransfer::MeltIce, kg(9)), (WaterTransfer::Bind, kg(183)), (WaterTransfer::Bleed, kg(-1))]
    {
        assert_eq!(batch.transfer(kind, amount).unwrap_err().code, RefusalCode::ConservationViolation);
        assert_eq!(batch, before);
    }
    assert_eq!(batch.add_field_water("r", "a", kg(i128::MAX)).unwrap_err().code.number(), 172);
    assert_eq!(batch, before);
}

#[test]
fn wet_lots_can_fund_dry_lots_even_when_batched_last_and_ice_is_not_mobile() {
    let mut input = sources();
    input.aggregates.reverse();
    input.metered_kg = Some(kg(0));
    input.admixture_water_kg = Some(kg(0));
    input.wash_water_kg = Some(kg(0));
    let batch = WaterBatch::new(input.clone(), UptakeTiming::Immediate).unwrap();
    assert_eq!(batch.phases().mobile_kg, kg(10));

    input.aggregates.pop();
    input.ice_kg = Some(kg(20));
    assert_eq!(
        WaterBatch::new(input.clone(), UptakeTiming::Immediate).unwrap_err().code,
        RefusalCode::ConservationViolation
    );
    let mut batch = WaterBatch::new(input, UptakeTiming::Delayed).unwrap();
    batch.transfer(WaterTransfer::MeltIce, kg(10)).unwrap();
    batch.transfer(WaterTransfer::AggregateUptake { aggregate: 0 }, kg(10)).unwrap();
    assert_eq!(batch.phases().mobile_kg, kg(0));
    assert_eq!(batch.dosage_water_kg(), kg(10));
}

#[test]
fn recorded_addition_is_conserved_idempotent_and_conflicts_leave_no_effect() {
    let mut batch = WaterBatch::new(sources(), UptakeTiming::Immediate).unwrap();
    batch.add_field_water("delivery/1", "protocol/A", r(5, 2)).unwrap();
    assert_eq!(batch.dosage_water_kg(), r(365, 2));
    assert_eq!(batch.phases().mobile_kg, r(349, 2));
    assert_eq!(batch.total_water_kg(), r(425, 2));
    assert_eq!(batch.phases().total_water_kg().unwrap(), batch.total_water_kg());
    let before = batch.clone();
    batch.add_field_water("delivery/1", "protocol/A", r(5, 2)).unwrap();
    assert_eq!(batch, before);
    for (record, authority, quantity) in [
        ("delivery/1", "protocol/A", kg(3)),
        ("delivery/1", "protocol/B", r(5, 2)),
        ("", "protocol/A", kg(1)),
        ("delivery/2", "  ", kg(1)),
        ("delivery/2", "protocol/A", kg(-1)),
    ] {
        assert_eq!(
            batch.add_field_water(record, authority, quantity).unwrap_err().code,
            RefusalCode::UnauthorizedWater
        );
        assert_eq!(batch, before);
    }
    assert_eq!(batch.field_additions().len(), 1);
}
