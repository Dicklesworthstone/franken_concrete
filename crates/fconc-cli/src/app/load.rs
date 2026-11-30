//! Read-only discharge-term calculation for a synthetic ticket. All CLI clocks are
//! measured in microseconds from first cement–water contact, fixed at fixture time zero.

use super::{CliError, Json, JsonDocument, Options, VerbOutput, duration, integer, options};
use fconc_core::conduct::{AnchorEvent, CheckStage, ClockAnchor, ConductError, DischargeTerm, LoadClock, LoadReading, TermSource, check_sim_discharge};
use fconc_core::ids::{IdMint, RuleEdition, Source};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime, Interval, Span};

fn term_error(reason: &str) -> CliError {
    CliError::domain(RefusalCode::DischargeTermUnmet, reason)
}

fn optional_count<T: TryFrom<u128>>(opts: &Options, name: &str) -> Result<Option<T>, CliError> {
    opts.optional(name).map(|value| {
        let count = integer(value, name)?;
        T::try_from(count).map_err(|_| CliError::usage(format!("--{name} exceeds its supported count range")))
    }).transpose()
}

fn micros(opts: &Options, name: &str) -> Result<Span, CliError> {
    duration(opts.required(name)?, name, 1, true)
}

fn check_error(error: ConductError) -> CliError { CliError::domain(error.code, error.reason) }

fn measured(value: Option<impl ToString>) -> Json {
    value.map_or(Json::Null, |v| Json::Str(v.to_string()))
}

pub(super) fn check(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &[
        "stage", "source", "edition", "valid-from-us", "valid-until-us", "limit-min", "limit-revs",
        "at-us", "at-revs", "anchor", "anchor-us", "anchor-revs", "to-discharge-us", "latency-us",
        "to-discharge-revs", "latency-revs",
    ], &[])?;
    let mut mint = IdMint::new(1)?;
    let source_name = opts.optional("source").ok_or_else(|| term_error("a term needs its source"))?;
    let source = match source_name {
        "purchaser" => TermSource::Purchaser,
        "producer-set" => TermSource::ProducerSet,
        "specification" => TermSource::Specification(mint.mint::<Source>()?),
        _ => return Err(term_error("the source must be purchaser, producer-set (purchaser silent), or specification")),
    };
    // The label pins which synthetic edition this invocation describes. No standards text is consulted.
    let edition = opts.optional("edition").ok_or_else(|| term_error("the order lacks a dated C94 edition"))?;
    let pinned = edition.strip_prefix("C94-").is_some_and(|suffix| {
        let bytes = suffix.as_bytes();
        matches!(bytes, [a, b] if a.is_ascii_digit() && b.is_ascii_digit())
            || matches!(bytes, [a, b, c] if a.is_ascii_digit() && b.is_ascii_digit() && c.is_ascii_lowercase())
    });
    if !pinned {
        return Err(term_error("supply the dated toy edition label as C94-YY with an optional lowercase revision"));
    }
    let from = opts.optional("valid-from-us").map(|s| duration(s, "valid-from-us", 1, true)).transpose()?.unwrap_or(Span::ZERO);
    let until = micros(&opts, "valid-until-us")?;
    let valid = Interval::new(ConcreteTime(from.0), ConcreteTime(until.0)).map_err(|_| term_error("term validity must be a nonempty half-open interval"))?;
    let anchor_name = opts.optional("anchor").unwrap_or("first-contact");
    let anchor = match anchor_name {
        "first-contact" => ClockAnchor::FirstContact,
        "departed" => ClockAnchor::Stated(AnchorEvent::Departed),
        "arrived" => ClockAnchor::Stated(AnchorEvent::Arrived),
        "pour-started" => ClockAnchor::Stated(AnchorEvent::PourStarted),
        _ => return Err(CliError::usage("--anchor must be first-contact, departed, arrived, or pour-started")),
    };
    let stated = match anchor {
        ClockAnchor::FirstContact => {
            if opts.optional("anchor-us").is_some() || opts.optional("anchor-revs").is_some() {
                return Err(CliError::usage("first-contact is the time and revolution origin; other anchor readings require a stated event"));
            }
            None
        }
        ClockAnchor::Stated(event) => {
            let us = opts.optional("anchor-us").ok_or_else(|| term_error("the named clock needs its --anchor-us event time"))?;
            Some((event, LoadReading { at: ConcreteTime(duration(us, "anchor-us", 1, true)?.0), revolutions: optional_count(&opts, "anchor-revs")? }))
        }
    };
    let term = DischargeTerm::new(source, mint.mint::<RuleEdition>()?, valid, anchor, optional_count(&opts, "limit-min")?, optional_count(&opts, "limit-revs")?).map_err(check_error)?;
    let current = LoadReading { at: ConcreteTime(micros(&opts, "at-us")?.0), revolutions: optional_count(&opts, "at-revs")? };
    let stage_name = opts.required("stage")?;
    let stage = match stage_name {
        "release" => CheckStage::Release { to_discharge: micros(&opts, "to-discharge-us")?, latency: micros(&opts, "latency-us")?, to_discharge_revs: optional_count(&opts, "to-discharge-revs")?, latency_revs: optional_count(&opts, "latency-revs")? },
        "discharge" => {
            if ["to-discharge-us", "latency-us", "to-discharge-revs", "latency-revs"].iter().any(|key| opts.optional(key).is_some()) {
                return Err(CliError::usage("an actual discharge uses only observed readings; forecast flags require --stage release"));
            }
            CheckStage::Discharge
        }
        _ => return Err(CliError::usage("--stage must be release or discharge")),
    };
    let result = check_sim_discharge(Some(&term), LoadClock { first_contact: ConcreteTime::EPOCH, stated }, current, stage).map_err(check_error)?;
    Ok(VerbOutput::LoadCheck(JsonDocument(Json::obj(vec![
        ("scope", Json::str("SimToy")), ("stage", Json::str(stage_name)), ("source", Json::str(source_name)),
        ("edition", Json::str(edition)), ("clock", Json::str(anchor_name)),
        ("valid_from_us", Json::Str(from.0.to_string())), ("valid_until_us", Json::Str(until.0.to_string())),
        ("limit_min", measured(term.limit_min())), ("limit_revs", measured(term.limit_revs())),
        ("physical_age_us", Json::Str(result.physical_age.0.to_string())), ("term_age_us", Json::Str(result.term_age.0.to_string())),
        ("term_revolutions", measured(result.term_revolutions)), ("remaining_us", measured(result.remaining_time.map(Span::micros))),
        ("remaining_revolutions", measured(result.remaining_revolutions)),
    ]))))
}
