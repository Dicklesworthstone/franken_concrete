//! Exact ready-mix batch water accounting and chronological water transfers.
use super::{CliError, decimal, integer, options};
use fconc_core::gaterec::json::Json;
use fconc_core::units::Rational;
use fconc_core::water::{AggregateMoisture, BatchWaterInput, UptakeTiming, WaterBatch, WaterTransfer};
use fconc_wire::output::JsonDocument;
use fconc_wire::quality::rational;
use fconc_wire::verbs::VerbOutput;

pub(super) fn balance(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(
        args,
        &[
            "cementitious-kg",
            "metered-kg",
            "ice-kg",
            "admixture-water-kg",
            "wash-water-kg",
            "wash-solids-kg",
            "aggregates",
            "uptake",
            "events",
        ],
        &[],
    )?;
    let timing = match opts.required("uptake")? {
        "immediate" => UptakeTiming::Immediate,
        "delayed" => UptakeTiming::Delayed,
        _ => return Err(CliError::usage("--uptake requires immediate or delayed")),
    };
    let fraction = |text: &str, name: &str| match decimal(text, "aggregates")? {
        value if value > Rational::ONE => Err(CliError::usage(format!(
            "--aggregates: a {name} of {text} is more water than stone; give a fraction of the oven-dry mass, 0.04 for 4%"
        ))),
        value => Ok(value),
    };
    let mut aggregates = Vec::new();
    let raw = opts.required("aggregates")?;
    if raw != "none" {
        for row in raw.split(';') {
            let mut fields = row.split(':');
            let (Some(dry), Some(moisture), Some(absorption), None) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                return Err(CliError::usage(
                    "--aggregates requires oven_dry_kg:moisture_fraction:absorption_fraction rows, or none",
                ));
            };
            aggregates.push(AggregateMoisture {
                oven_dry_kg: decimal(dry, "aggregates")?,
                moisture: fraction(moisture, "moisture")?,
                absorption: fraction(absorption, "absorption")?,
            });
        }
    }
    let source = |name: &str| opts.optional(name).map(|value| decimal(value, name)).transpose();
    let input = BatchWaterInput {
        cementitious_kg: opts.quantity("cementitious-kg")?,
        metered_kg: source("metered-kg")?,
        ice_kg: source("ice-kg")?,
        admixture_water_kg: source("admixture-water-kg")?,
        wash_water_kg: source("wash-water-kg")?,
        wash_solids_kg: source("wash-solids-kg")?,
        aggregates,
    };
    let mut batch = WaterBatch::new(input, timing)?;
    if let Some(events) = opts.optional("events") {
        for event in events.split(';') {
            apply_event(&mut batch, event)?;
        }
    }
    let kg = |value: Rational| rational(value.into(), "kg");
    let phases = batch.phases();
    Ok(VerbOutput::BatchWater(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("aggregate_correction", kg(batch.aggregate_correction_kg())),
        ("dosage_water", kg(batch.dosage_water_kg())),
        ("dosage_w_cm", rational(batch.dosage_wcm()?.into(), "kg/kg")),
        ("total_water", kg(batch.total_water_kg())),
        (
            "phases",
            Json::obj(vec![
                ("mobile", kg(phases.mobile_kg)),
                ("absorbed", kg(phases.absorbed_kg)),
                ("ice", kg(phases.ice_kg)),
                ("bound", kg(phases.bound_kg)),
                ("bleed", kg(phases.bleed_kg)),
                ("evaporated", kg(phases.evaporated_kg)),
            ]),
        ),
        ("wash_solids", kg(phases.wash_solids_kg)),
        (
            "limitation",
            Json::str("Assumed batch quantities and transfer sequence. Dosage w/cm describes composition only."),
        ),
    ]))))
}

fn apply_event(batch: &mut WaterBatch, event: &str) -> Result<(), CliError> {
    let mut fields = event.split(':');
    let name = fields.next().unwrap_or_default();
    let transfer = match name {
        "melt" => WaterTransfer::MeltIce,
        "bind" => WaterTransfer::Bind,
        "bleed" => WaterTransfer::Bleed,
        "evaporate" => WaterTransfer::Evaporate,
        "uptake" => {
            let index = integer(fields.next().unwrap_or_default(), "events")?;
            let aggregate = index
                .checked_sub(1)
                .and_then(|n| usize::try_from(n).ok())
                .ok_or_else(|| CliError::usage("uptake requires a one-based aggregate index"))?;
            WaterTransfer::AggregateUptake { aggregate }
        }
        "field" => {
            let (Some(record), Some(authority), Some(amount), None) =
                (fields.next(), fields.next(), fields.next(), fields.next())
            else {
                return Err(CliError::usage("field water requires field:record:authority:kg"));
            };
            return Ok(batch.add_field_water(record, authority, decimal(amount, "events")?)?);
        }
        _ => {
            return Err(CliError::usage("Unknown water event; expected melt, bind, bleed, evaporate, uptake or field"));
        }
    };
    let (Some(amount), None) = (fields.next(), fields.next()) else {
        return Err(CliError::usage("Water transfers require a single mass in kg after their operands"));
    };
    Ok(batch.transfer(transfer, decimal(amount, "events")?)?)
}
