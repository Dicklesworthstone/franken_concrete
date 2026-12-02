//! Run with `cargo run -p fconc-core --example field_adjustment`.
//! Simulate an adjustment on the remaining load under a fictional order.

use fconc_core::adjustment::{
    ActualWaterAdded, AdjustmentBook, AdjustmentLocation, AdjustmentMode, AdjustmentPermit, AdjustmentProtocol,
    DeliveryWaterTruth, RemainingLoad, WaterIncrement,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::{Rational, Result};
use fconc_core::water::{BatchWaterInput, UptakeTiming, WaterBatch};

fn main() -> Result<()> {
    let kg = Rational::integer;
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
        UptakeTiming::Immediate,
    )?;
    let mut physical = DeliveryWaterTruth::new(kg(1000), &batch)?;
    let protocol = AdjustmentProtocol {
        source: "sim-order/546".into(),
        edition: "demo-1".into(),
        mode: AdjustmentMode::Incremental { max_discharged_fraction: Rational::new(1, 10)? },
        max_wcm: Rational::new(1, 2)?,
        max_total_kg: Some(kg(12)),
        authorizers: vec!["purchaser".into()],
        permits: vec![AdjustmentPermit {
            location: AdjustmentLocation::Site,
            automated: false,
            earliest_s: 0,
            latest_s: 3600,
            increment_max_kg: Some(kg(10)),
        }],
        min_mixing_revs: 30,
    };
    let mut observed = AdjustmentBook::new(protocol, RemainingLoad::new(kg(1000), kg(100), kg(40))?)?;
    observed.discharge_mixed(kg(100))?;
    physical.discharge_mixed(kg(100))?;

    let first = WaterIncrement {
        record: "ticket/1".into(),
        authority: "purchaser".into(),
        kg: kg(5),
        location: AdjustmentLocation::Site,
        automated: false,
        elapsed_s: 500,
    };
    observed.admit(first.clone())?;
    physical.observe(ActualWaterAdded {
        record: "scale/1".into(),
        authority: Some(first.authority.clone()),
        kg: kg(5),
    })?;
    println!(
        "First increment accepted. Mixing-speed revolutions due = {}, representative sample due = {}",
        observed.mixing_revs_due(),
        observed.sample_due()
    );
    observed.record_mixing_revolutions("ticket/1", 30)?;
    observed.representative_sample("sample/1")?;

    // The remaining 90 kg of binder permits 45 kg of dosage. Five more would bring it to 46.
    let second = WaterIncrement { record: "ticket/2".into(), elapsed_s: 600, ..first };
    let refusal = observed.admit(second).expect_err("second increment must exceed the remaining allowance");
    assert_eq!(refusal.code, RefusalCode::UnauthorizedWater);
    println!("Second increment refused: {refusal}");
    // The subsequent physical measurement still reaches truth even without an authorizing record.
    physical.observe(ActualWaterAdded { record: "scale/2".into(), authority: None, kg: kg(5) })?;
    println!(
        "Authorized remaining dosage w/cm = {}; physical remaining dosage w/cm = {}",
        observed.remaining().wcm()?,
        physical.remaining().wcm()?
    );
    Ok(())
}
