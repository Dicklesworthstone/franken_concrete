//! Read-only pinned civil-time projection (`fconc time project`; `GATE-TZ-01`, plan §8.10–§8.11).
//!
//! Uses `fconc_core::time::SiteCivilTime` directly with zero host-tzdb fallback. Every exact
//! timestamp, namespace, and offset is parsed from canonical base-10 strings via bounded strict
//! JSON loading (`scenario::load` + `ExactInt` / `parse_exact_u64`).

use super::{CliError, Json, JsonDocument, VerbOutput, scenario};
use fconc_core::ids::{IdMint, Plant};
use fconc_core::time::{
    CalendarRef, CivilRules, ConcreteTime, FoldRule, GapRule, Interval, LocalDateTime, OffsetTransition,
    SiteCivilTime, TimeError,
};
use fconc_wire::decode::{WireDecodeError, parse_exact_u64};
use fconc_wire::exchange::ExactInt;

fn time_err(err: TimeError) -> CliError {
    CliError::domain(err.refusal(), err.to_string())
}

fn wire_err(err: WireDecodeError) -> CliError {
    CliError { exit: err.exit, code: err.refusal, also: Vec::new(), what: err.detail }
}

fn req_str<'a>(obj: &'a Json, key: &str) -> Result<&'a str, CliError> {
    match obj.get(key) {
        Some(Json::Str(s)) => Ok(s.as_str()),
        _ => Err(CliError::usage(format!("field {key:?} must be a JSON string"))),
    }
}

fn req_exact(obj: &Json, key: &str) -> Result<i128, CliError> {
    let val = obj.get(key).ok_or_else(|| CliError::usage(format!("missing required exact integer field {key:?}")))?;
    ExactInt::from_json(val, key).map(|v| v.0).map_err(wire_err)
}

fn req_i64(obj: &Json, key: &str) -> Result<i64, CliError> {
    i64::try_from(req_exact(obj, key)?).map_err(|_| time_err(TimeError::Overflow))
}

fn req_i32(obj: &Json, key: &str) -> Result<i32, CliError> {
    i32::try_from(req_exact(obj, key)?).map_err(|_| time_err(TimeError::InvalidCivilTime))
}

fn req_u8(obj: &Json, key: &str) -> Result<u8, CliError> {
    u8::try_from(req_exact(obj, key)?).map_err(|_| time_err(TimeError::InvalidCivilTime))
}

fn req_u32(obj: &Json, key: &str) -> Result<u32, CliError> {
    u32::try_from(req_exact(obj, key)?).map_err(|_| time_err(TimeError::InvalidCivilTime))
}

fn req_u64(obj: &Json, key: &str) -> Result<u64, CliError> {
    let val = obj.get(key).ok_or_else(|| CliError::usage(format!("missing required exact integer field {key:?}")))?;
    parse_exact_u64(val, key).map_err(wire_err)
}

const UTC_TO_CIVIL_FIELDS: &[&str] = &[
    "schema",
    "site_namespace",
    "zone",
    "tzdb",
    "support_start_us",
    "support_end_us",
    "initial_offset_s",
    "fold_rule",
    "gap_rule",
    "transitions",
    "mode",
    "utc_us",
];

const CIVIL_TO_UTC_FIELDS: &[&str] = &[
    "schema",
    "site_namespace",
    "zone",
    "tzdb",
    "support_start_us",
    "support_end_us",
    "initial_offset_s",
    "fold_rule",
    "gap_rule",
    "transitions",
    "mode",
    "local",
    "stated_offset_s",
];

pub(super) fn project(args: &[String]) -> Result<VerbOutput, CliError> {
    let source = scenario::load(args)?;
    let input_digest = source.digest.to_hex();
    let root = &source.value;
    if !matches!(root, Json::Obj(_)) {
        return Err(CliError::usage("input must be a JSON object"));
    }
    if req_str(root, "schema")? != "fconc.time.project.v1" {
        return Err(CliError::usage("schema must be \"fconc.time.project.v1\""));
    }
    let mode = req_str(root, "mode")?;
    match mode {
        "utc_to_civil" => scenario::object(root, "input", UTC_TO_CIVIL_FIELDS)?,
        "civil_to_utc" => scenario::object(root, "input", CIVIL_TO_UTC_FIELDS)?,
        other => return Err(CliError::usage(format!("mode {other:?} must be \"utc_to_civil\" or \"civil_to_utc\""))),
    }

    let site_ns = req_u64(root, "site_namespace")?;
    if site_ns == 0 {
        return Err(CliError::usage("field \"site_namespace\" must be a nonzero unsigned 64-bit exact integer"));
    }
    let plant = IdMint::new(site_ns)?.mint::<Plant>()?;
    let zone = req_str(root, "zone")?;
    let tzdb = req_str(root, "tzdb")?;
    let support_start = ConcreteTime::from_micros(req_i64(root, "support_start_us")?);
    let support_end = ConcreteTime::from_micros(req_i64(root, "support_end_us")?);
    let interval = Interval::new(support_start, support_end).map_err(time_err)?;
    let initial_offset_s = req_i32(root, "initial_offset_s")?;

    let fold = match req_str(root, "fold_rule")? {
        "earlier" => FoldRule::Earlier,
        "require_source_offset" => FoldRule::RequireSourceOffset,
        other => {
            return Err(CliError::usage(format!(
                "fold_rule {other:?} must be \"earlier\" or \"require_source_offset\""
            )));
        }
    };
    let gap = match req_str(root, "gap_rule")? {
        "refuse" => GapRule::Refuse,
        "source_offset" => GapRule::SourceOffset,
        other => {
            return Err(CliError::usage(format!("gap_rule {other:?} must be \"refuse\" or \"source_offset\"")));
        }
    };

    let raw_transitions = scenario::array(scenario::required(root, "transitions")?, "input.transitions")?;
    let mut transitions = Vec::with_capacity(raw_transitions.len());
    for (idx, item) in raw_transitions.iter().enumerate() {
        let ctx = format!("input.transitions[{idx}]");
        scenario::object(item, &ctx, &["at_us", "offset_after_s"])?;
        transitions.push(OffsetTransition {
            at: ConcreteTime::from_micros(req_i64(item, "at_us")?),
            offset_after_seconds: req_i32(item, "offset_after_s")?,
        });
    }

    let table = SiteCivilTime::new(
        CalendarRef::Site(plant),
        zone,
        tzdb,
        interval,
        initial_offset_s,
        transitions,
        CivilRules { fold, gap },
    )
    .map_err(time_err)?;

    let proj = match mode {
        "utc_to_civil" => {
            let utc = ConcreteTime::from_micros(req_i64(root, "utc_us")?);
            table.project(utc).map_err(time_err)?
        }
        "civil_to_utc" => {
            let loc_obj =
                root.get("local").ok_or_else(|| CliError::usage("civil_to_utc requires \"local\" object"))?;
            scenario::object(
                loc_obj,
                "input.local",
                &["year", "month", "day", "hour", "minute", "second", "microsecond"],
            )?;
            let local = LocalDateTime::new(
                req_i32(loc_obj, "year")?,
                req_u8(loc_obj, "month")?,
                req_u8(loc_obj, "day")?,
                req_u8(loc_obj, "hour")?,
                req_u8(loc_obj, "minute")?,
                req_u8(loc_obj, "second")?,
                req_u32(loc_obj, "microsecond")?,
            )
            .map_err(time_err)?;
            let stated_offset = match root.get("stated_offset_s") {
                None | Some(Json::Null) => None,
                Some(val) => {
                    let raw_off = ExactInt::from_json(val, "stated_offset_s").map_err(wire_err)?.0;
                    Some(i32::try_from(raw_off).map_err(|_| time_err(TimeError::InvalidCivilTime))?)
                }
            };
            table.resolve(local, stated_offset).map_err(time_err)?
        }
        _ => unreachable!("mode validated above"),
    };

    let (year, month, day, hour, minute, second, microsecond) = proj.local.fields();
    let civil_date = proj.date.iso_date();
    let civil_month = proj.month.iso_month();
    Ok(VerbOutput::TimeProject(JsonDocument(Json::obj(vec![
        ("schema", Json::str("fconc.time.project.out.v1")),
        ("scope", Json::str("SimPinnedCivilTime")),
        ("input_digest", Json::str(&input_digest)),
        ("mode", Json::str(mode)),
        ("zone", Json::str(&proj.pin.zone)),
        ("tzdb_version", Json::str(&proj.pin.tzdb_version)),
        ("table_digest", Json::str(&proj.pin.table_digest.to_hex())),
        ("utc_us", Json::Str(proj.utc.micros().to_string())),
        ("offset_seconds", Json::Str(proj.offset_seconds.to_string())),
        ("civil_date", Json::str(&civil_date)),
        ("civil_month", Json::str(&civil_month)),
        (
            "local",
            Json::obj(vec![
                ("year", Json::Str(year.to_string())),
                ("month", Json::Str(month.to_string())),
                ("day", Json::Str(day.to_string())),
                ("hour", Json::Str(hour.to_string())),
                ("minute", Json::Str(minute.to_string())),
                ("second", Json::Str(second.to_string())),
                ("microsecond", Json::Str(microsecond.to_string())),
            ]),
        ),
        ("source_resolved_gap", Json::Bool(proj.source_resolved_gap)),
        (
            "limitations",
            Json::Arr(vec![
                Json::str("Uses only the caller-supplied pinned transition table; never consults host tzdb."),
                Json::str("Synthetic Sim projection; does not authenticate real site tzdb provenance."),
            ]),
        ),
    ]))))
}
