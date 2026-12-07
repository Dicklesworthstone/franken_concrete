//! Replay supplied measured admission evidence and independent physical water observations.
mod input;

use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::adjustment::{
    ActualWaterAdded, AdjustmentBook, AdjustmentProtocol, DeliveryWaterTruth, RemainingLoad, WaterIncrement,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::{Rational as R, UnitError};
use std::collections::BTreeMap;

const LIMITATION: &str = "Supplied Sim evidence only. A completed audit is not permission to add water, discharge or actuate equipment. Measured requests and physical observations are independent. Source authentication, strength and field qualification are not established. Discharge is homogeneous; this delivery episode supports water addition and discharge only.";

fn exact(value: R) -> Json {
    Json::obj(vec![
        ("numerator", Json::Str(value.num().to_string())),
        ("denominator", Json::Str(value.den().to_string())),
    ])
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Operation {
    Admit(WaterIncrement),
    Mixing { increment: String, revolutions: u32 },
    Sample { increment: String },
    MeasuredDischarge(R),
    ActualAdd { authority: Option<String>, kg: R },
    ActualDischarge(R),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Event {
    id: String,
    operation: Operation,
}

impl Event {
    fn kind(&self) -> &'static str {
        match &self.operation {
            Operation::Admit(_) => "admit",
            Operation::Mixing { .. } => "mixing",
            Operation::Sample { .. } => "sample",
            Operation::MeasuredDischarge(_) => "measured_discharge",
            Operation::ActualAdd { .. } => "actual_add",
            Operation::ActualDischarge(_) => "actual_discharge",
        }
    }
}

#[derive(Clone)]
struct Outcome {
    result: &'static str,
    admitted: Option<bool>,
    reason: Option<String>,
}

impl Outcome {
    fn measured(result: Result<(), UnitError>, admission: bool) -> Result<Self, CliError> {
        match result {
            Ok(()) => Ok(Self {
                result: if admission { "Admitted" } else { "Recorded" },
                admitted: admission.then_some(true),
                reason: None,
            }),
            Err(error) if error.code == RefusalCode::UnauthorizedWater => {
                Ok(Self { result: "Refused", admitted: admission.then_some(false), reason: Some(error.detail) })
            }
            Err(error) => Err(error.into()),
        }
    }

    fn observed() -> Self {
        Self { result: "Observed", admitted: None, reason: None }
    }
}

fn apply(event: &Event, book: &mut AdjustmentBook, truth: &mut DeliveryWaterTruth) -> Result<Outcome, CliError> {
    match &event.operation {
        Operation::Admit(increment) => Outcome::measured(book.admit(increment.clone()), true),
        Operation::Mixing { increment, revolutions } => {
            Outcome::measured(book.record_mixing_revolutions(increment, *revolutions), false)
        }
        Operation::Sample { increment } => Outcome::measured(book.record_sample_for(increment, &event.id), false),
        Operation::MeasuredDischarge(kg) => Outcome::measured(book.discharge_mixed(*kg), false),
        Operation::ActualAdd { authority, kg } => {
            // Never consult admission. An unauthorized physical addition still changes truth.
            truth.observe(ActualWaterAdded { record: event.id.clone(), authority: authority.clone(), kg: *kg })?;
            Ok(Outcome::observed())
        }
        Operation::ActualDischarge(kg) => {
            truth.discharge_mixed(*kg)?;
            Ok(Outcome::observed())
        }
    }
}

fn balances(remaining: RemainingLoad) -> Result<Vec<(&'static str, Json)>, CliError> {
    let wcm = if remaining.cementitious_kg() == R::ZERO { Json::Null } else { exact(remaining.wcm()?) };
    Ok(vec![
        ("mass_kg", exact(remaining.mass_kg())),
        ("cementitious_kg", exact(remaining.cementitious_kg())),
        ("dosage_water_kg", exact(remaining.water_kg())),
        ("wcm", wcm),
    ])
}

fn measured(book: &AdjustmentBook, protocol: &AdjustmentProtocol) -> Result<Json, CliError> {
    let remaining = book.remaining();
    let mut fields = balances(remaining)?;
    let margin = protocol.max_wcm.checked_mul(remaining.cementitious_kg())?.checked_sub(remaining.water_kg())?;
    let total = protocol.max_total_kg.map(|max| max.checked_sub(book.cumulative_kg())).transpose()?;
    fields.extend([
        ("cumulative_admitted_kg", exact(book.cumulative_kg())),
        ("wcm_margin_kg", exact(margin)),
        ("total_allowance_remaining_kg", total.map_or(Json::Null, exact)),
        ("mixing_revolutions_due", Json::Str(book.mixing_revs_due().to_string())),
        ("sample_due", Json::Bool(book.sample_due())),
        ("admitted_count", Json::Str(book.increments().len().to_string())),
        ("sample_count", Json::Str(book.representative_samples().len().to_string())),
        ("last_increment", book.increments().last().map_or(Json::Null, |increment| Json::str(&increment.record))),
    ]);
    Ok(Json::obj(fields))
}

fn physical(truth: &DeliveryWaterTruth) -> Result<Json, CliError> {
    let mut fields = balances(truth.remaining())?;
    fields.extend([
        ("mobile_kg", exact(truth.mobile_kg())),
        ("addition_count", Json::Str(truth.additions().len().to_string())),
    ]);
    Ok(Json::obj(fields))
}

pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let source = s::load(args)?;
    let scenario = input::parse(&source.value)?;
    let mut book = AdjustmentBook::new(scenario.protocol.clone(), scenario.measured)?;
    let mut truth = scenario.truth;
    let initial = Json::obj(vec![("measured", measured(&book, &scenario.protocol)?), ("physical", physical(&truth)?)]);
    let mut receipts: BTreeMap<String, (Event, Outcome)> = BTreeMap::new();
    let mut duplicate_count = 0_usize;
    let mut refused_count = 0_usize;
    let mut events = Vec::new();

    for event in scenario.events {
        let (outcome, duplicate) = if let Some((prior, outcome)) = receipts.get(&event.id) {
            if prior != &event {
                return Err(CliError::domain(
                    RefusalCode::UnauthorizedWater,
                    format!("conflicting adjustment event receipt {:?}", event.id),
                ));
            }
            duplicate_count += 1;
            (outcome.clone(), true)
        } else {
            let outcome = apply(&event, &mut book, &mut truth)?;
            refused_count += usize::from(outcome.reason.is_some());
            receipts.insert(event.id.clone(), (event.clone(), outcome.clone()));
            (outcome, false)
        };
        // A duplicate reports its original outcome and the current, unchanged state. In
        // particular, a discharge retry must never subtract another aliquot.
        events.push(Json::obj(vec![
            ("id", Json::str(&event.id)),
            ("kind", Json::str(event.kind())),
            ("duplicate", Json::Bool(duplicate)),
            ("result", Json::str(outcome.result)),
            ("admitted", outcome.admitted.map_or(Json::Null, Json::Bool)),
            (
                "refusal",
                if outcome.reason.is_some() {
                    Json::Str(RefusalCode::UnauthorizedWater.to_string())
                } else {
                    Json::Null
                },
            ),
            ("reason", outcome.reason.map_or(Json::Null, Json::Str)),
            ("measured", measured(&book, &scenario.protocol)?),
            ("physical", physical(&truth)?),
        ]));
    }
    let admitted = book.increments().iter().map(|increment| Json::str(&increment.record)).collect();
    let samples = book
        .representative_samples()
        .iter()
        .map(|sample| {
            Json::obj(vec![
                ("record", Json::str(&sample.record)),
                ("after_increment", Json::str(&sample.after_increment)),
            ])
        })
        .collect();
    let actual = truth
        .additions()
        .iter()
        .map(|addition| {
            Json::obj(vec![
                ("record", Json::str(&addition.record)),
                ("authority", addition.authority.as_ref().map_or(Json::Null, |authority| Json::str(authority))),
                ("kg", exact(addition.kg)),
            ])
        })
        .collect();
    Ok(VerbOutput::LoadAdjust(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(source.digest.to_hex())),
        ("evaluation", Json::str("CompletedAudit")),
        ("permission_to_actuate", Json::Bool(false)),
        ("protocol", input::protocol_json(&scenario.protocol)),
        ("initial", initial),
        ("unique_events", Json::Str(receipts.len().to_string())),
        ("duplicate_events", Json::Str(duplicate_count.to_string())),
        ("refused_measured_events", Json::Str(refused_count.to_string())),
        ("events", Json::Arr(events)),
        ("measured", measured(&book, &scenario.protocol)?),
        ("physical", physical(&truth)?),
        ("admitted_records", Json::Arr(admitted)),
        ("sample_receipts", Json::Arr(samples)),
        ("actual_additions", Json::Arr(actual)),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
