//! Strict input for caller-supplied observations, uncertainty, constraints and rule pins.
use super::{CliError, Json, limits as l, s};
use fconc_core::units::exact::Rational;

fn text<'a>(object: &'a Json, key: &str) -> Result<&'a str, CliError> {
    s::text(s::required(object, key)?, key)
}

fn qty(object: &Json, key: &str) -> Result<Rational, CliError> {
    let value = s::rational(s::required(object, key)?, key)?;
    Rational::new(value.num(), value.den()).map_err(|error| CliError::domain(error.refusal_code(), error.to_string()))
}

fn optional<T>(
    object: &Json,
    key: &str,
    read: impl FnOnce(&Json) -> Result<T, CliError>,
) -> Result<Option<T>, CliError> {
    match object.get(key) {
        None | Some(Json::Null) => Ok(None),
        Some(value) => read(value).map(Some),
    }
}

fn names(object: &Json, key: &str) -> Result<Vec<String>, CliError> {
    s::array(s::required(object, key)?, key)?.iter().map(|value| s::text(value, key).map(str::to_owned)).collect()
}

fn axle(value: &Json, key: &str) -> Result<u8, CliError> {
    u8::try_from(s::integer(value, key)?).map_err(|_| CliError::usage(format!("{key} must fit a nonnegative u8")))
}

fn time(object: &Json, key: &str) -> Result<i64, CliError> {
    i64::try_from(s::integer(s::required(object, key)?, key)?)
        .map_err(|_| CliError::usage(format!("{key} must fit i64 UTC microseconds")))
}

fn observation(object: &Json) -> Result<l::Observation, CliError> {
    s::object(object, "observation", &["value", "uncertainty", "evidence"])?;
    Ok(l::Observation {
        value: qty(object, "value")?,
        uncertainty: qty(object, "uncertainty")?,
        evidence: optional(object, "evidence", |value| s::text(value, "evidence").map(str::to_owned))?,
    })
}

fn rule(object: &Json) -> Result<l::RulePin, CliError> {
    s::object(object, "rule pin", &["id", "edition", "source", "precedence"])?;
    Ok(l::RulePin {
        id: text(object, "id")?.into(),
        edition: text(object, "edition")?.into(),
        source: text(object, "source")?.into(),
        precedence: names(object, "precedence")?,
    })
}

fn tie(value: &str) -> Result<l::TieRule, CliError> {
    match value {
        "HalfDown" => Ok(l::TieRule::HalfDown),
        "HalfUp" => Ok(l::TieRule::HalfUp),
        "HalfEven" => Ok(l::TieRule::HalfEven),
        _ => Err(CliError::usage("tie must be HalfDown, HalfUp or HalfEven")),
    }
}

fn spacing(object: &Json) -> Result<l::SpacingConvention, CliError> {
    match text(object, "kind")? {
        "MeasuredInterval" => {
            s::object(object, "spacing convention", &["kind"])?;
            Ok(l::SpacingConvention::MeasuredInterval)
        }
        "WholeFeetFloor" => {
            s::object(object, "spacing convention", &["kind"])?;
            Ok(l::SpacingConvention::WholeFeetFloor)
        }
        "WholeFeetNearest" => {
            s::object(object, "spacing convention", &["kind", "tie"])?;
            Ok(l::SpacingConvention::WholeFeetNearest(tie(text(object, "tie")?)?))
        }
        _ => {
            Err(CliError::usage("spacing convention kind must be MeasuredInterval, WholeFeetFloor or WholeFeetNearest"))
        }
    }
}

fn rounding(object: &Json) -> Result<l::BridgeRounding, CliError> {
    s::object(object, "bridge rounding", &["tie", "table_edition"])?;
    Ok(l::BridgeRounding { tie: tie(text(object, "tie")?)?, table_edition: text(object, "table_edition")?.into() })
}

fn limit(object: &Json) -> Result<l::Limit, CliError> {
    match text(object, "kind")? {
        "Fixed" => {
            s::object(object, "fixed limit", &["kind", "value"])?;
            Ok(l::Limit::Fixed(qty(object, "value")?))
        }
        "Bridge" => {
            s::object(object, "bridge limit", &["kind", "spacing_ft", "rounding", "spacing_convention"])?;
            Ok(l::Limit::Bridge(l::BridgeRule {
                spacing_ft: observation(s::required(object, "spacing_ft")?)?,
                rounding: optional(object, "rounding", rounding)?,
                spacing_convention: optional(object, "spacing_convention", spacing)?,
            }))
        }
        _ => Err(CliError::usage("limit.kind must be Fixed or Bridge")),
    }
}

fn scope(object: &Json) -> Result<l::CheckScope, CliError> {
    match text(object, "kind")? {
        "Gross" => {
            s::object(object, "gross scope", &["kind"])?;
            Ok(l::CheckScope::Gross)
        }
        "AxleGroup" => {
            s::object(object, "axle-group scope", &["kind", "first", "last"])?;
            Ok(l::CheckScope::AxleGroup {
                first: axle(s::required(object, "first")?, "first")?,
                last: axle(s::required(object, "last")?, "last")?,
            })
        }
        "DrumVolume" => {
            s::object(object, "drum-volume scope", &["kind"])?;
            Ok(l::CheckScope::DrumVolume)
        }
        _ => Err(CliError::usage("scope.kind must be Gross, AxleGroup or DrumVolume")),
    }
}

fn kind(value: &str) -> Result<l::CheckKind, CliError> {
    match value {
        "Bridge" => Ok(l::CheckKind::Bridge),
        "Axle" => Ok(l::CheckKind::Axle),
        "Gross" => Ok(l::CheckKind::Gross),
        "GVWR" => Ok(l::CheckKind::Gvwr),
        "Posting" => Ok(l::CheckKind::Posting),
        "Permit" => Ok(l::CheckKind::Permit),
        "Drum" => Ok(l::CheckKind::Drum),
        _ => Err(CliError::usage("constraint.kind must be Bridge, Axle, Gross, GVWR, Posting, Permit or Drum")),
    }
}

fn permit(object: &Json) -> Result<l::PermitScope, CliError> {
    s::object(object, "permit scope", &["evidence", "vehicle", "route_segments", "valid_from_us", "valid_until_us"])?;
    Ok(l::PermitScope {
        evidence: optional(object, "evidence", |value| s::text(value, "permit evidence").map(str::to_owned))?,
        vehicle: text(object, "vehicle")?.into(),
        route_segments: names(object, "route_segments")?,
        valid_from_micros: time(object, "valid_from_us")?,
        valid_until_micros: time(object, "valid_until_us")?,
    })
}

fn constraint(object: &Json) -> Result<l::Constraint, CliError> {
    s::object(object, "constraint", &["id", "kind", "scope", "rule", "limit", "observation", "permit"])?;
    Ok(l::Constraint {
        id: text(object, "id")?.into(),
        kind: kind(text(object, "kind")?)?,
        scope: scope(s::required(object, "scope")?)?,
        rule: optional(object, "rule", rule)?,
        limit: optional(object, "limit", limit)?,
        observation: optional(object, "observation", observation)?,
        permit: optional(object, "permit", permit)?,
    })
}

fn context(object: &Json) -> Result<l::AuditContext, CliError> {
    s::object(object, "context", &["vehicle", "route_segments", "at_us", "axle_count", "route_rule"])?;
    Ok(l::AuditContext {
        vehicle: text(object, "vehicle")?.into(),
        route_segments: names(object, "route_segments")?,
        at_micros: time(object, "at_us")?,
        axle_count: optional(object, "axle_count", |value| axle(value, "axle_count"))?,
        route_rule: optional(object, "route_rule", rule)?,
    })
}

fn gross(object: &Json) -> Result<l::GrossObservation, CliError> {
    s::object(object, "gross", &["tare", "batches", "retained", "fuel_water"])?;
    Ok(l::GrossObservation {
        tare: optional(object, "tare", observation)?,
        batches: s::array(s::required(object, "batches")?, "batch observations")?
            .iter()
            .map(observation)
            .collect::<Result<_, _>>()?,
        retained: optional(object, "retained", observation)?,
        fuel_water: optional(object, "fuel_water", observation)?,
    })
}

pub(super) fn parse(document: &Json) -> Result<l::AuditInput, CliError> {
    s::object(
        document,
        "load limits",
        &["schema", "units", "context", "gross", "required_constraints", "constraints"],
    )?;
    if text(document, "schema")? != "fconc.load.limits.v1" {
        return Err(CliError::usage("expected fconc.load.limits.v1"));
    }
    let units = s::required(document, "units")?;
    s::object(units, "units", &["mass", "spacing", "volume"])?;
    for (key, expected) in [("mass", "lb"), ("spacing", "ft"), ("volume", "yd3")] {
        if text(units, key)? != expected {
            return Err(CliError::usage(format!("units.{key} must explicitly pin {expected}")));
        }
    }
    Ok(l::AuditInput {
        context: context(s::required(document, "context")?)?,
        gross: gross(s::required(document, "gross")?)?,
        required_constraints: names(document, "required_constraints")?,
        constraints: s::array(s::required(document, "constraints")?, "constraints")?
            .iter()
            .map(constraint)
            .collect::<Result<_, _>>()?,
    })
}
