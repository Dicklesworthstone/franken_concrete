//! Exact supplied-history driver-clock audit; observations and regime declarations remain unauthenticated.
use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::hos as h;
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime as Time, Interval, Span};
use fconc_core::units::Rational;

const SCHEMA: &str = "fconc.driver.clocks.v1";
const LIMITATION: &str = "Supplied Sim duty records and planned intervals under the fixed supported 2025 federal property-carrier rules. Record completeness, legal applicability, source editions, carrier-day boundaries, reporting locations, geodesic radii and exception eligibility are not authenticated. The planned suffix is not observed execution. No intrastate rule engine, split-sleeper extension, adverse-condition extension, passenger-carrier rules, driver identity verification or operational release is established.";

fn label(value: &Json, key: &str) -> Result<String, CliError> {
    let text = s::text(s::required(value, key)?, key)?;
    if text.trim().is_empty() || text.len() > 1024 {
        return Err(CliError::usage(format!("{key} must be nonblank and at most 1024 UTF-8 bytes")));
    }
    Ok(text.to_owned())
}

fn instant(value: &Json, key: &str) -> Result<Time, CliError> {
    i64::try_from(s::integer(s::required(value, key)?, key)?)
        .map(Time)
        .map_err(|_| CliError::domain(RefusalCode::TimeOverflow, format!("{key} exceeds i64 microseconds")))
}

fn optional_instant(value: &Json, key: &str) -> Result<Option<Time>, CliError> {
    match s::required(value, key)? {
        Json::Null => Ok(None),
        _ => instant(value, key).map(Some),
    }
}

fn optional_label(value: &Json, key: &str) -> Result<Option<String>, CliError> {
    match s::required(value, key)? {
        Json::Null => Ok(None),
        _ => label(value, key).map(Some),
    }
}

fn optional_rational(value: &Json, key: &str) -> Result<Option<Rational>, CliError> {
    match s::required(value, key)? {
        Json::Null => Ok(None),
        supplied => s::rational(supplied, key).map(Some),
    }
}

fn window(value: &Json, start: &str, end: &str) -> Result<Interval<Time>, CliError> {
    Interval::new(instant(value, start)?, instant(value, end)?)
        .map_err(|error| CliError::domain(error.refusal(), error.to_string()))
}

fn boolean(value: &Json, key: &str) -> Result<bool, CliError> {
    match s::required(value, key)? {
        Json::Bool(value) => Ok(*value),
        _ => Err(CliError::usage(format!("{key} must be a boolean"))),
    }
}

fn optional_boolean(value: &Json, key: &str) -> Result<Option<bool>, CliError> {
    match s::required(value, key)? {
        Json::Null => Ok(None),
        _ => boolean(value, key).map(Some),
    }
}

fn number(value: impl ToString) -> Json {
    Json::Str(value.to_string())
}

fn refusal(value: Option<RefusalCode>) -> Json {
    value.map_or(Json::Null, |code| Json::Str(code.to_string()))
}

fn rule(value: &Json) -> Result<Option<h::RulePin>, CliError> {
    if value == &Json::Null {
        return Ok(None);
    }
    s::object(
        value,
        "federal property-carrier rule pin",
        &["id", "source", "edition", "valid_from_us", "valid_until_us"],
    )?;
    Ok(Some(h::RulePin {
        id: label(value, "id")?,
        source: label(value, "source")?,
        edition: label(value, "edition")?,
        valid: window(value, "valid_from_us", "valid_until_us")?,
    }))
}

fn duty(value: &Json) -> Result<h::Duty, CliError> {
    let kind = label(value, "kind")?;
    if kind == "Waiting" {
        s::object(value, "waiting status", &["kind", "location", "other_work"])?;
        let location = match label(value, "location")?.as_str() {
            "Jobsite" => h::WaitLocation::Jobsite,
            "Terminal" => h::WaitLocation::Terminal,
            "Other" => h::WaitLocation::Other,
            _ => return Err(CliError::usage("waiting location must be Jobsite, Terminal or Other")),
        };
        return Ok(h::Duty::Waiting { location, other_work: boolean(value, "other_work")? });
    }
    s::object(value, "duty status", &["kind"])?;
    match kind.as_str() {
        "OffDuty" => Ok(h::Duty::OffDuty),
        "Sleeper" => Ok(h::Duty::Sleeper),
        "Driving" => Ok(h::Duty::Driving),
        "OnDuty" => Ok(h::Duty::OnDuty),
        "Unknown" => Ok(h::Duty::Unknown),
        _ => Err(CliError::usage("duty kind must be OffDuty, Sleeper, Driving, OnDuty, Waiting or Unknown")),
    }
}

fn segment(value: &Json) -> Result<h::Segment, CliError> {
    s::object(value, "duty segment", &["id", "start_us", "end_us", "duty", "max_air_miles", "evidence"])?;
    Ok(h::Segment {
        id: label(value, "id")?,
        interval: window(value, "start_us", "end_us")?,
        duty: duty(s::required(value, "duty")?)?,
        max_air_miles: optional_rational(value, "max_air_miles")?,
        evidence: label(value, "evidence")?,
    })
}

fn short_haul(value: &Json) -> Result<h::ShortHaul, CliError> {
    s::object(
        value,
        "short-haul tour",
        &["duty_start_us", "returned_at_us", "released_at_us", "return_location", "records_evidence"],
    )?;
    Ok(h::ShortHaul {
        duty_start: instant(value, "duty_start_us")?,
        returned_at: optional_instant(value, "returned_at_us")?,
        released_at: optional_instant(value, "released_at_us")?,
        return_location: optional_label(value, "return_location")?,
        records_evidence: optional_label(value, "records_evidence")?,
    })
}

fn construction(value: &Json) -> Result<Option<h::ConstructionRestart>, CliError> {
    if value == &Json::Null {
        return Ok(None);
    }
    s::object(
        value,
        "construction-materials restart declaration",
        &[
            "evidence",
            "valid_from_us",
            "valid_until_us",
            "primarily_construction",
            "active_sites",
            "no_placarded_hazmat",
            "radius_limit_air_miles",
            "radius_rule",
        ],
    )?;
    Ok(Some(h::ConstructionRestart {
        evidence: label(value, "evidence")?,
        valid: window(value, "valid_from_us", "valid_until_us")?,
        primarily_construction: optional_boolean(value, "primarily_construction")?,
        active_sites: optional_boolean(value, "active_sites")?,
        no_placarded_hazmat: optional_boolean(value, "no_placarded_hazmat")?,
        radius_limit_air_miles: optional_rational(value, "radius_limit_air_miles")?,
        radius_rule: optional_label(value, "radius_rule")?,
    }))
}

/// Strict shared decoder for a standalone driver or an embedded staffed-dispatch declaration.
pub(super) fn parse_input(value: &Json) -> Result<h::DriverClock, CliError> {
    s::object(
        value,
        "driver clocks",
        &[
            "schema",
            "driver",
            "as_of_us",
            "coverage",
            "rule",
            "cycle",
            "carrier_day_origin_us",
            "records_evidence",
            "reporting_location",
            "segments",
            "short_haul",
            "ready_mixed",
            "construction_restart",
        ],
    )?;
    if label(value, "schema")? != SCHEMA {
        return Err(CliError::usage("expected fconc.driver.clocks.v1"));
    }
    let coverage = s::required(value, "coverage")?;
    s::object(coverage, "complete duty coverage", &["start_us", "end_us"])?;
    let cycle = match s::required(value, "cycle")? {
        Json::Null => None,
        supplied => match s::text(supplied, "cycle")? {
            "SixtyInSeven" => Some(h::Cycle::SixtyInSeven),
            "SeventyInEight" => Some(h::Cycle::SeventyInEight),
            _ => return Err(CliError::usage("cycle must be SixtyInSeven, SeventyInEight or null")),
        },
    };
    let supplied_segments = s::array(s::required(value, "segments")?, "duty segments")?;
    if supplied_segments.len() > h::MAX_SEGMENTS {
        return Err(CliError::usage("driver clocks exceeds its complete duty-segment bound"));
    }
    let supplied_tours = s::array(s::required(value, "short_haul")?, "short-haul tours")?;
    if supplied_tours.len() > h::MAX_TOURS {
        return Err(CliError::usage("driver clocks exceeds 128 short-haul tours"));
    }
    Ok(h::DriverClock {
        driver: label(value, "driver")?,
        as_of: instant(value, "as_of_us")?,
        coverage: window(coverage, "start_us", "end_us")?,
        rule: rule(s::required(value, "rule")?)?,
        cycle,
        carrier_day_origin: optional_instant(value, "carrier_day_origin_us")?,
        records_evidence: optional_label(value, "records_evidence")?,
        reporting_location: label(value, "reporting_location")?,
        segments: supplied_segments.iter().map(segment).collect::<Result<_, _>>()?,
        short_haul: supplied_tours.iter().map(short_haul).collect::<Result<_, _>>()?,
        ready_mixed: optional_boolean(value, "ready_mixed")?,
        construction_restart: construction(s::required(value, "construction_restart")?)?,
    })
}

fn finding(value: &h::Finding) -> Json {
    let kind = match value.kind {
        h::FindingKind::RuleUnknown => "RuleUnknown",
        h::FindingKind::RuleOutsideSupport => "RuleOutsideSupport",
        h::FindingKind::HistoryUnknown => "HistoryUnknown",
        h::FindingKind::CycleUnknown => "CycleUnknown",
        h::FindingKind::DailyRestUnknown => "DailyRestUnknown",
        h::FindingKind::DrivingLimit => "DrivingLimit",
        h::FindingKind::WindowLimit => "WindowLimit",
        h::FindingKind::BreakRequired => "BreakRequired",
        h::FindingKind::CycleLimit => "CycleLimit",
    };
    Json::obj(vec![
        ("kind", Json::str(kind)),
        ("at_us", number(value.at.0)),
        ("until_us", number(value.until.0)),
        ("historical", Json::Bool(value.historical)),
        ("observed_us", optional_span(value.observed)),
        ("limit_us", optional_span(value.limit)),
        ("detail", Json::str(&value.detail)),
    ])
}

fn exception(value: &h::ExceptionAudit) -> Json {
    Json::obj(vec![
        ("kind", Json::str(&value.kind)),
        ("at_us", number(value.at.0)),
        ("until_us", number(value.until.0)),
        ("eligible", Json::Bool(value.eligible)),
        ("reasons", Json::Arr(value.reasons.iter().map(|reason| Json::str(reason)).collect())),
    ])
}

fn optional_span(value: Option<Span>) -> Json {
    value.map_or(Json::Null, |span| number(span.0))
}

fn clocks(value: &h::ClockState) -> Json {
    Json::obj(vec![
        ("at_us", number(value.at.0)),
        ("shift_start_us", value.shift_start.map_or(Json::Null, |time| number(time.0))),
        ("driving_us", number(value.driving.0)),
        ("driving_since_break_us", number(value.driving_since_break.0)),
        ("driving_left_us", optional_span(value.driving_left)),
        ("window_left_us", optional_span(value.window_left)),
        ("cycle_on_duty_us", optional_span(value.cycle_on_duty)),
        ("cycle_left_us", optional_span(value.cycle_left)),
    ])
}

/// Preserve supplied declarations and expose decision-only clocks separately from the planned suffix.
pub(super) fn render_audit(supplied: &Json, digest: &str, digest_scope: &str, report: &h::Audit) -> Json {
    Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::str(digest)),
        ("input_digest_scope", Json::str(digest_scope)),
        ("evaluation", Json::str("CompletedAudit")),
        ("rule_scope", Json::str("FixedFederalPropertyCarrierRules2025WithSuppliedPins")),
        ("permission_to_release", Json::Bool(false)),
        ("supplied", supplied.clone()),
        ("driver", Json::str(&report.driver)),
        ("as_of_us", number(report.as_of.0)),
        ("evaluated_through_us", number(report.evaluated_through.0)),
        ("admissible", Json::Bool(report.admissible)),
        ("admission_refusal", refusal(report.refusal)),
        ("findings", Json::Arr(report.findings.iter().map(finding).collect())),
        ("exceptions", Json::Arr(report.exceptions.iter().map(exception).collect())),
        ("at_decision", clocks(&report.at_decision)),
        ("at_end", clocks(&report.at_end)),
        ("limitation", Json::str(LIMITATION)),
    ])
}

fn encoded_rational(value: Option<Rational>) -> Json {
    value.map_or(Json::Null, |value| {
        Json::obj(vec![("numerator", number(value.num())), ("denominator", number(value.den()))])
    })
}

fn encoded_label(value: &Option<String>) -> Json {
    value.as_ref().map_or(Json::Null, |value| Json::str(value))
}

fn encoded_instant(value: Option<Time>) -> Json {
    value.map_or(Json::Null, |value| number(value.0))
}

fn encoded_duty(value: h::Duty) -> Json {
    match value {
        h::Duty::OffDuty => Json::obj(vec![("kind", Json::str("OffDuty"))]),
        h::Duty::Sleeper => Json::obj(vec![("kind", Json::str("Sleeper"))]),
        h::Duty::Driving => Json::obj(vec![("kind", Json::str("Driving"))]),
        h::Duty::OnDuty => Json::obj(vec![("kind", Json::str("OnDuty"))]),
        h::Duty::Unknown => Json::obj(vec![("kind", Json::str("Unknown"))]),
        h::Duty::Waiting { location, other_work } => Json::obj(vec![
            ("kind", Json::str("Waiting")),
            (
                "location",
                Json::str(match location {
                    h::WaitLocation::Jobsite => "Jobsite",
                    h::WaitLocation::Terminal => "Terminal",
                    h::WaitLocation::Other => "Other",
                }),
            ),
            ("other_work", Json::Bool(other_work)),
        ]),
    }
}

/// Encode the exact chronology actually audited, including a selected dispatch overlay.
pub(super) fn serialize_clock(value: &h::DriverClock) -> Json {
    let rule = value.rule.as_ref().map_or(Json::Null, |pin| {
        Json::obj(vec![
            ("id", Json::str(&pin.id)),
            ("source", Json::str(&pin.source)),
            ("edition", Json::str(&pin.edition)),
            ("valid_from_us", number(pin.valid.start().0)),
            ("valid_until_us", number(pin.valid.end().0)),
        ])
    });
    let cycle = value.cycle.map_or(Json::Null, |cycle| {
        Json::str(match cycle {
            h::Cycle::SixtyInSeven => "SixtyInSeven",
            h::Cycle::SeventyInEight => "SeventyInEight",
        })
    });
    let segments = value
        .segments
        .iter()
        .map(|segment| {
            Json::obj(vec![
                ("id", Json::str(&segment.id)),
                ("start_us", number(segment.interval.start().0)),
                ("end_us", number(segment.interval.end().0)),
                ("duty", encoded_duty(segment.duty)),
                ("max_air_miles", encoded_rational(segment.max_air_miles)),
                ("evidence", Json::str(&segment.evidence)),
            ])
        })
        .collect();
    let tours = value
        .short_haul
        .iter()
        .map(|tour| {
            Json::obj(vec![
                ("duty_start_us", number(tour.duty_start.0)),
                ("returned_at_us", encoded_instant(tour.returned_at)),
                ("released_at_us", encoded_instant(tour.released_at)),
                ("return_location", encoded_label(&tour.return_location)),
                ("records_evidence", encoded_label(&tour.records_evidence)),
            ])
        })
        .collect();
    let construction = value.construction_restart.as_ref().map_or(Json::Null, |claim| {
        Json::obj(vec![
            ("evidence", Json::str(&claim.evidence)),
            ("valid_from_us", number(claim.valid.start().0)),
            ("valid_until_us", number(claim.valid.end().0)),
            ("primarily_construction", claim.primarily_construction.map_or(Json::Null, Json::Bool)),
            ("active_sites", claim.active_sites.map_or(Json::Null, Json::Bool)),
            ("no_placarded_hazmat", claim.no_placarded_hazmat.map_or(Json::Null, Json::Bool)),
            ("radius_limit_air_miles", encoded_rational(claim.radius_limit_air_miles)),
            ("radius_rule", encoded_label(&claim.radius_rule)),
        ])
    });
    Json::obj(vec![
        ("schema", Json::str(SCHEMA)),
        ("driver", Json::str(&value.driver)),
        ("as_of_us", number(value.as_of.0)),
        (
            "coverage",
            Json::obj(vec![("start_us", number(value.coverage.start().0)), ("end_us", number(value.coverage.end().0))]),
        ),
        ("rule", rule),
        ("cycle", cycle),
        ("carrier_day_origin_us", encoded_instant(value.carrier_day_origin)),
        ("records_evidence", encoded_label(&value.records_evidence)),
        ("reporting_location", Json::str(&value.reporting_location)),
        ("segments", Json::Arr(segments)),
        ("short_haul", Json::Arr(tours)),
        ("ready_mixed", value.ready_mixed.map_or(Json::Null, Json::Bool)),
        ("construction_restart", construction),
    ])
}

pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let source = s::load(args)?;
    let request = parse_input(&source.value)?;
    let report = h::audit(&request)?;
    Ok(VerbOutput::DriverClocks(JsonDocument(render_audit(
        &source.value,
        &source.digest.to_hex(),
        "ExactContainingInputBytes",
        &report,
    ))))
}
