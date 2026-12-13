//! Strict exact-number input for a single supplied load and its ordered event receipts.
use super::{CliError, DeliveryWaterTruth, Event, Json, Operation, R, RefusalCode, RemainingLoad, exact, s};
use fconc_core::adjustment::{
    AdjustmentLocation, AdjustmentMode, AdjustmentPermit, AdjustmentProtocol, WaterIncrement,
};
use fconc_core::water::{AggregateMoisture, BatchWaterInput, UptakeTiming, WaterBatch};

pub(super) struct Scenario {
    pub(super) protocol: AdjustmentProtocol,
    pub(super) measured: RemainingLoad,
    pub(super) truth: DeliveryWaterTruth,
    pub(super) events: Vec<Event>,
}

fn text<'a>(object: &'a Json, key: &str) -> Result<&'a str, CliError> {
    s::text(s::required(object, key)?, key)
}

fn qty(object: &Json, key: &str) -> Result<R, CliError> {
    s::rational(s::required(object, key)?, key)
}

fn optional_qty(object: &Json, key: &str) -> Result<Option<R>, CliError> {
    match object.get(key) {
        None | Some(Json::Null) => Ok(None),
        Some(value) => s::rational(value, key).map(Some),
    }
}

fn boolean(object: &Json, key: &str) -> Result<bool, CliError> {
    match s::required(object, key)? {
        Json::Bool(value) => Ok(*value),
        _ => Err(CliError::usage(format!("{key} must be a boolean"))),
    }
}

fn count(object: &Json, key: &str) -> Result<u64, CliError> {
    u64::try_from(s::integer(s::required(object, key)?, key)?)
        .map_err(|_| CliError::usage(format!("{key} must fit a nonnegative u64")))
}

fn revolutions(object: &Json, key: &str) -> Result<u32, CliError> {
    u32::try_from(count(object, key)?).map_err(|_| CliError::usage(format!("{key} must fit a nonnegative u32")))
}

fn location(object: &Json) -> Result<AdjustmentLocation, CliError> {
    match text(object, "location")? {
        "Plant" => Ok(AdjustmentLocation::Plant),
        "InTransit" => Ok(AdjustmentLocation::InTransit),
        "Site" => Ok(AdjustmentLocation::Site),
        _ => Err(CliError::usage("location must be Plant, InTransit or Site")),
    }
}

fn protocol(object: &Json) -> Result<AdjustmentProtocol, CliError> {
    s::object(
        object,
        "adjustment protocol",
        &["source", "edition", "mode", "max_wcm", "max_total_kg", "authorizers", "permits", "min_mixing_revs"],
    )?;
    let value = s::required(object, "mode")?;
    let mode = match text(value, "kind")? {
        "Forbidden" => {
            s::object(value, "protocol mode", &["kind"])?;
            AdjustmentMode::Forbidden
        }
        "SingleBeforeDischarge" => {
            s::object(value, "protocol mode", &["kind"])?;
            AdjustmentMode::SingleBeforeDischarge
        }
        "Incremental" => {
            s::object(value, "protocol mode", &["kind", "max_discharged_fraction"])?;
            AdjustmentMode::Incremental { max_discharged_fraction: qty(value, "max_discharged_fraction")? }
        }
        _ => return Err(CliError::usage("mode.kind must be Forbidden, SingleBeforeDischarge or Incremental")),
    };
    let authorizers = s::array(s::required(object, "authorizers")?, "authorizers")?
        .iter()
        .map(|value| s::text(value, "authorizer").map(str::to_owned))
        .collect::<Result<_, _>>()?;
    let permits = s::array(s::required(object, "permits")?, "permits")?
        .iter()
        .map(|permit| {
            s::object(
                permit,
                "adjustment permit",
                &["location", "automated", "earliest_s", "latest_s", "increment_max_kg"],
            )?;
            Ok(AdjustmentPermit {
                location: location(permit)?,
                automated: boolean(permit, "automated")?,
                earliest_s: count(permit, "earliest_s")?,
                latest_s: count(permit, "latest_s")?,
                increment_max_kg: optional_qty(permit, "increment_max_kg")?,
            })
        })
        .collect::<Result<_, CliError>>()?;
    Ok(AdjustmentProtocol {
        source: text(object, "source")?.into(),
        edition: text(object, "edition")?.into(),
        mode,
        max_wcm: qty(object, "max_wcm")?,
        max_total_kg: optional_qty(object, "max_total_kg")?,
        authorizers,
        permits,
        min_mixing_revs: revolutions(object, "min_mixing_revs")?,
    })
}

fn physical(object: &Json) -> Result<DeliveryWaterTruth, CliError> {
    s::object(
        object,
        "physical batch",
        &[
            "mass_kg",
            "cementitious_kg",
            "metered_kg",
            "ice_kg",
            "admixture_water_kg",
            "wash_water_kg",
            "wash_solids_kg",
            "aggregates",
            "uptake",
        ],
    )?;
    let uptake = match text(object, "uptake")? {
        "Immediate" => UptakeTiming::Immediate,
        "Delayed" => UptakeTiming::Delayed,
        _ => return Err(CliError::usage("physical.uptake must be Immediate or Delayed")),
    };
    let aggregates = s::array(s::required(object, "aggregates")?, "physical aggregates")?
        .iter()
        .map(|lot| {
            s::object(lot, "aggregate moisture", &["oven_dry_kg", "moisture", "absorption"])?;
            Ok(AggregateMoisture {
                oven_dry_kg: qty(lot, "oven_dry_kg")?,
                moisture: qty(lot, "moisture")?,
                absorption: qty(lot, "absorption")?,
            })
        })
        .collect::<Result<_, CliError>>()?;
    let batch = WaterBatch::new(
        BatchWaterInput {
            cementitious_kg: qty(object, "cementitious_kg")?,
            metered_kg: optional_qty(object, "metered_kg")?,
            ice_kg: optional_qty(object, "ice_kg")?,
            admixture_water_kg: optional_qty(object, "admixture_water_kg")?,
            wash_water_kg: optional_qty(object, "wash_water_kg")?,
            wash_solids_kg: optional_qty(object, "wash_solids_kg")?,
            aggregates,
        },
        uptake,
    )?;
    Ok(DeliveryWaterTruth::new(qty(object, "mass_kg")?, &batch)?)
}

fn event(object: &Json) -> Result<Event, CliError> {
    let id = text(object, "id")?;
    if id.trim().is_empty() {
        return Err(CliError::domain(RefusalCode::UnauthorizedWater, "event id must name a stable receipt"));
    }
    // The active increment is included in every state snapshot. Bound its receipt size
    // so a small input cannot expand into gigabytes of repeated provenance.
    if id.len() > 1024 {
        return Err(CliError::usage("event id exceeds the 1024-byte receipt limit"));
    }
    let operation = match text(object, "kind")? {
        "admit" => {
            s::object(
                object,
                "admission request",
                &["kind", "id", "authority", "kg", "location", "automated", "elapsed_s"],
            )?;
            Operation::Admit(WaterIncrement {
                record: id.into(),
                authority: text(object, "authority")?.into(),
                kg: qty(object, "kg")?,
                location: location(object)?,
                automated: boolean(object, "automated")?,
                elapsed_s: count(object, "elapsed_s")?,
            })
        }
        "mixing" => {
            s::object(object, "mixing receipt", &["kind", "id", "increment", "revolutions"])?;
            Operation::Mixing {
                increment: text(object, "increment")?.into(),
                revolutions: revolutions(object, "revolutions")?,
            }
        }
        "sample" => {
            s::object(object, "representative sample", &["kind", "id", "increment"])?;
            Operation::Sample { increment: text(object, "increment")?.into() }
        }
        "measured_discharge" => {
            s::object(object, "measured discharge", &["kind", "id", "kg"])?;
            Operation::MeasuredDischarge(qty(object, "kg")?)
        }
        "actual_add" => {
            s::object(object, "actual water addition", &["kind", "id", "authority", "kg"])?;
            let authority = match s::required(object, "authority")? {
                Json::Null => None,
                value => {
                    let authority = s::text(value, "actual addition authority")?;
                    if authority.trim().is_empty() {
                        return Err(CliError::domain(
                            RefusalCode::UnauthorizedWater,
                            "an actual authority must be a nonblank reference or null when no authority exists",
                        ));
                    }
                    Some(authority.to_owned())
                }
            };
            Operation::ActualAdd { authority, kg: qty(object, "kg")? }
        }
        "actual_discharge" => {
            s::object(object, "actual discharge", &["kind", "id", "kg"])?;
            Operation::ActualDischarge(qty(object, "kg")?)
        }
        _ => return Err(CliError::usage("unknown load adjustment event kind")),
    };
    Ok(Event { id: id.into(), operation })
}

pub(super) fn parse(document: &Json) -> Result<Scenario, CliError> {
    s::object(document, "load adjustment", &["schema", "protocol", "measured", "physical", "events"])?;
    if text(document, "schema")? != "fconc.load.adjust.v1" {
        return Err(CliError::usage("expected fconc.load.adjust.v1"));
    }
    let measured = s::required(document, "measured")?;
    s::object(measured, "measured load", &["mass_kg", "cementitious_kg", "dosage_water_kg"])?;
    Ok(Scenario {
        protocol: protocol(s::required(document, "protocol")?)?,
        measured: RemainingLoad::new(
            qty(measured, "mass_kg")?,
            qty(measured, "cementitious_kg")?,
            qty(measured, "dosage_water_kg")?,
        )?,
        truth: physical(s::required(document, "physical")?)?,
        events: s::array(s::required(document, "events")?, "adjustment events")?
            .iter()
            .map(event)
            .collect::<Result<_, _>>()?,
    })
}

fn location_name(location: AdjustmentLocation) -> &'static str {
    match location {
        AdjustmentLocation::Plant => "Plant",
        AdjustmentLocation::InTransit => "InTransit",
        AdjustmentLocation::Site => "Site",
    }
}

pub(super) fn protocol_json(protocol: &AdjustmentProtocol) -> Json {
    let mode = match protocol.mode {
        AdjustmentMode::Forbidden => Json::obj(vec![("kind", Json::str("Forbidden"))]),
        AdjustmentMode::SingleBeforeDischarge => Json::obj(vec![("kind", Json::str("SingleBeforeDischarge"))]),
        AdjustmentMode::Incremental { max_discharged_fraction } => Json::obj(vec![
            ("kind", Json::str("Incremental")),
            ("max_discharged_fraction", exact(max_discharged_fraction)),
        ]),
    };
    let permits = protocol
        .permits
        .iter()
        .map(|permit| {
            Json::obj(vec![
                ("location", Json::str(location_name(permit.location))),
                ("automated", Json::Bool(permit.automated)),
                ("earliest_s", Json::Str(permit.earliest_s.to_string())),
                ("latest_s", Json::Str(permit.latest_s.to_string())),
                ("increment_max_kg", permit.increment_max_kg.map_or(Json::Null, exact)),
            ])
        })
        .collect();
    Json::obj(vec![
        ("source", Json::str(&protocol.source)),
        ("edition", Json::str(&protocol.edition)),
        ("mode", mode),
        ("max_wcm", exact(protocol.max_wcm)),
        ("max_total_kg", protocol.max_total_kg.map_or(Json::Null, exact)),
        ("authorizers", Json::Arr(protocol.authorizers.iter().map(|authority| Json::str(authority)).collect())),
        ("permits", Json::Arr(permits)),
        ("min_mixing_revs", Json::Str(protocol.min_mixing_revs.to_string())),
    ])
}
