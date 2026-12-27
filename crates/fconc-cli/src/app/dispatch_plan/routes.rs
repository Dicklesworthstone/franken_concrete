//! Strict route/shift input form for dispatch planning.
use super::{CliError, Json, count, instance, instant, rows, s, string};
use fconc_core::dispatch::routes::{
    Expanded, History, LoadRequest, Qualification, Route, Shift, expand, expand_with_history,
};
use fconc_core::time::{ConcreteTime, Span};
use std::collections::BTreeMap;

fn signed(value: &Json, field: &str) -> Result<i64, CliError> {
    i64::try_from(s::integer(value, field)?).map_err(|_| CliError::usage(format!("{field} must fit i64 microseconds")))
}
fn duration(row: &Json, field: &str) -> Result<Span, CliError> {
    Ok(Span(signed(s::required(row, field)?, field)?))
}

/// When a truck could start to load: each moment, or the first, the last and the step between them.
pub(super) fn starts(shift: &Json) -> Result<Vec<ConcreteTime>, CliError> {
    let given = s::required(shift, "batch_starts_us")?;
    if !matches!(given, Json::Obj(_)) {
        return rows(shift, "batch_starts_us", |v| Ok(ConcreteTime(signed(v, "batch start")?)));
    }
    s::object(given, "batch starts", &["from_us", "to_us", "every_us"])?;
    let (from, to, every) = (instant(given, "from_us")?.0, instant(given, "to_us")?.0, duration(given, "every_us")?.0);
    let steps = i128::from(to) - i128::from(from);
    if every <= 0 || steps < 0 {
        return Err(CliError::usage("batch_starts_us needs every_us above 0 and to_us not before from_us"));
    }
    if steps / i128::from(every) >= 512 {
        return Err(CliError::usage("batch_starts_us gives more than 512 starts; take a larger every_us"));
    }
    Ok((from..=to).step_by(usize::try_from(every).unwrap_or(usize::MAX)).map(ConcreteTime).collect())
}

fn request(row: &Json) -> Result<LoadRequest, CliError> {
    s::object(
        row,
        "route load",
        &["id", "volume_yd3", "batching_us", "unloading_us", "washout_us", "site_holds_us", "eligible"],
    )?;
    let eligible = rows(row, "eligible", |q| {
        s::object(q, "qualification", &["route", "truck", "max_yd3"])?;
        Ok(Qualification {
            route: string(q, "route")?,
            truck: string(q, "truck")?,
            max_yd3: count(s::required(q, "max_yd3")?, "max_yd3")?,
        })
    })?;
    Ok(LoadRequest {
        id: string(row, "id")?,
        volume_yd3: count(s::required(row, "volume_yd3")?, "volume_yd3")?,
        batching: duration(row, "batching_us")?,
        unloading: duration(row, "unloading_us")?,
        washout: duration(row, "washout_us")?,
        site_holds: rows(row, "site_holds_us", |v| Ok(Span(signed(v, "site hold")?)))?,
        eligible,
    })
}

pub(super) fn read(doc: &Json, history: Option<&History>) -> Result<Expanded, CliError> {
    let input = instance(doc, request)?;
    let mut routes = BTreeMap::new();
    for row in s::array(s::required(doc, "routes")?, "routes")? {
        s::object(row, "route", &["id", "plant", "pump", "outbound_us", "inbound_us"])?;
        let route = Route {
            plant: string(row, "plant")?,
            pump: string(row, "pump")?,
            outbound: duration(row, "outbound_us")?,
            inbound: duration(row, "inbound_us")?,
        };
        if routes.insert(string(row, "id")?, route).is_some() {
            return Err(CliError::usage("duplicate route id"));
        }
    }
    let mut shifts = BTreeMap::new();
    for row in s::array(s::required(doc, "shifts")?, "shifts")? {
        s::object(row, "truck shift", &["truck", "plant", "end_us", "turnaround_us", "batch_starts_us"])?;
        let shift = Shift {
            plant: string(row, "plant")?,
            end: instant(row, "end_us")?,
            turnaround: duration(row, "turnaround_us")?,
            starts: starts(row)?,
        };
        if shifts.insert(string(row, "truck")?, shift).is_some() {
            return Err(CliError::usage("duplicate truck shift"));
        }
    }
    Ok(match history {
        Some(history) => expand_with_history(input, routes, shifts, history)?,
        None => expand(input, routes, shifts)?,
    })
}
