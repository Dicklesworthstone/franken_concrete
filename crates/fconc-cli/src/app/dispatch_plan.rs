//! Plan complete simulated pours from a supplied finite set of qualified trip alternatives.
mod drivers;
mod economics;
mod execution_drivers;
mod execution_load_limits;
mod execution_tickets;
mod load_limits;
mod replan;
mod returns;
mod routes;
mod simulate;
mod simulation;
mod tickets;

pub(super) fn economics(args: &[String]) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    economics::run(args)
}

use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::dispatch::routes::{Counts, History, Trace};
use fconc_core::dispatch::{self, Commitment, Instance, Kind, Load, Pour, Selection, Trip, WaitReason};
use fconc_core::time::{ConcreteTime as Time, Interval};
use fconc_core::units::Rational;
use std::collections::BTreeMap;

fn string(row: &Json, field: &str) -> Result<String, CliError> {
    Ok(s::text(s::required(row, field)?, field)?.to_owned())
}

fn count(value: &Json, field: &str) -> Result<u64, CliError> {
    u64::try_from(s::integer(value, field)?).map_err(|_| CliError::usage(format!("{field} must fit a u64")))
}

fn instant(row: &Json, field: &str) -> Result<Time, CliError> {
    i64::try_from(s::integer(s::required(row, field)?, field)?)
        .map(Time)
        .map_err(|_| CliError::usage(format!("{field} must fit i64 microseconds")))
}

fn window(row: &Json, start: &str, end: &str) -> Result<Interval<Time>, CliError> {
    Interval::new(instant(row, start)?, instant(row, end)?)
        .map_err(|_| CliError::usage(format!("expected {start} < {end}")))
}

fn rows<T>(row: &Json, field: &str, read: impl Fn(&Json) -> Result<T, CliError>) -> Result<Vec<T>, CliError> {
    s::array(s::required(row, field)?, field)?.iter().map(read).collect()
}

fn trip(row: &Json) -> Result<Trip, CliError> {
    s::object(
        row,
        "trip",
        &["id", "plant", "truck", "batch_us", "depart_us", "discharge_us", "finish_us", "return_us"],
    )?;
    Ok(Trip {
        id: string(row, "id")?,
        plant: string(row, "plant")?,
        truck: string(row, "truck")?,
        batch: instant(row, "batch_us")?,
        depart: instant(row, "depart_us")?,
        discharge: instant(row, "discharge_us")?,
        finish: instant(row, "finish_us")?,
        returned: instant(row, "return_us")?,
    })
}

fn load(row: &Json) -> Result<Load, CliError> {
    s::object(row, "load", &["id", "volume_yd3", "alternatives"])?;
    Ok(Load {
        id: string(row, "id")?,
        volume_yd3: count(s::required(row, "volume_yd3")?, "volume_yd3")?,
        alternatives: rows(row, "alternatives", trip)?,
    })
}

fn pour<L>(row: &Json, read_load: impl Fn(&Json) -> Result<L, CliError>) -> Result<Pour<L>, CliError> {
    s::object(row, "pour", &["id", "pump", "opens_us", "closes_us", "max_gap_us", "loads"])?;
    let max_gap_us = match s::required(row, "max_gap_us")? {
        Json::Null => None,
        v => Some(count(v, "max_gap_us")?),
    };
    Ok(Pour {
        id: string(row, "id")?,
        pump: string(row, "pump")?,
        window: window(row, "opens_us", "closes_us")?,
        max_gap_us,
        loads: rows(row, "loads", read_load)?,
    })
}

fn commitment(row: &Json) -> Result<Commitment, CliError> {
    s::object(row, "commitment", &["resource", "start_us", "end_us", "slots"])?;
    Ok(Commitment {
        resource: string(row, "resource")?,
        window: window(row, "start_us", "end_us")?,
        slots: count(s::required(row, "slots")?, "slots")?,
    })
}

fn instance<L>(doc: &Json, read_load: impl Fn(&Json) -> Result<L, CliError>) -> Result<Instance<L>, CliError> {
    let mut resources = BTreeMap::new();
    for row in s::array(s::required(doc, "resources")?, "resources")? {
        s::object(row, "resource", &["id", "kind", "slots"])?;
        let kind = match string(row, "kind")?.as_str() {
            "plant" => Kind::Plant,
            "truck" => Kind::Truck,
            "pump" => Kind::Pump,
            _ => return Err(CliError::usage("resource kind must be plant, truck or pump")),
        };
        let slots = count(s::required(row, "slots")?, "slots")?;
        if resources.insert(string(row, "id")?, (kind, slots)).is_some() {
            return Err(CliError::usage("duplicate resource id"));
        }
    }
    Ok(Instance {
        as_of: instant(doc, "as_of_us")?,
        resources,
        commitments: rows(doc, "commitments", commitment)?,
        pours: rows(doc, "pours", |p| pour(p, &read_load))?,
    })
}

fn itinerary(load: &Load, idx: usize, trace: Option<&Trace>) -> Json {
    trip_output(&load.id, load.volume_yd3, &load.alternatives[idx], trace)
}

fn trip_output(load: &str, volume_yd3: u64, t: &Trip, trace: Option<&Trace>) -> Json {
    let mut fields = vec![
        ("load", Json::str(load)),
        ("volume_yd3", Json::Str(volume_yd3.to_string())),
        ("alternative", Json::str(&t.id)),
        ("plant", Json::str(&t.plant)),
        ("truck", Json::str(&t.truck)),
        ("batch_us", Json::Str(t.batch.0.to_string())),
        ("depart_us", Json::Str(t.depart.0.to_string())),
        ("discharge_us", Json::Str(t.discharge.0.to_string())),
        ("finish_us", Json::Str(t.finish.0.to_string())),
        ("return_us", Json::Str(t.returned.0.to_string())),
    ];
    if let Some(t) = trace {
        if let Some(check) = &t.ticket {
            fields.push(("ticket_forecast", tickets::evidence(check)));
        }
        fields.push(("route", Json::str(&t.route)));
        fields.push(("arrive_site_us", Json::Str(t.arrived.0.to_string())));
        fields.push(("added_site_hold_us", Json::Str(t.added_hold.0.to_string())));
        fields.push(("washout_done_us", Json::Str(t.washed.0.to_string())));
        fields.push(("back_at_plant_us", Json::Str(t.back.0.to_string())));
    }
    Json::obj(fields)
}

fn schedule(
    input: &Instance,
    picks: &Selection,
    waits: Option<&[Option<WaitReason>]>,
    traces: Option<&[Vec<Vec<Trace>>]>,
) -> Json {
    Json::Arr(
        input
            .pours
            .iter()
            .zip(picks)
            .enumerate()
            .map(|(i, (pour, selected))| {
                let mut fields = vec![("pour", Json::str(&pour.id)), ("pump", Json::str(&pour.pump))];
                if let Some(trips) = selected {
                    fields.push(("status", Json::str("Scheduled")));
                    fields.push((
                        "trips",
                        Json::Arr(
                            pour.loads
                                .iter()
                                .zip(trips)
                                .enumerate()
                                .map(|(j, (l, t))| itinerary(l, *t, traces.map(|c| &c[i][j][*t])))
                                .collect(),
                        ),
                    ));
                } else {
                    fields.push(("status", Json::str("Waitlisted")));
                    if let Some(reason) = waits.and_then(|w| w[i]) {
                        fields.push((
                            "wait_reason",
                            Json::str(match reason {
                                WaitReason::InfeasibleWithPriorBookings => "InfeasibleWithPriorBookings",
                                WaitReason::SearchLimit => "SearchLimit",
                            }),
                        ));
                    }
                }
                Json::obj(fields)
            })
            .collect(),
    )
}

type TripIdentity = (String, String, String);

struct PreparedSnapshot {
    model: Instance,
    generation: Option<(Vec<Vec<Vec<Trace>>>, Counts)>,
    ticket_report: Option<fconc_core::dispatch::tickets::Summary>,
    load_report: Option<Json>,
    return_report: Option<Json>,
    return_state: Option<returns::PreparedInventory>,
    drivers: Option<drivers::Prepared>,
    original_trips: BTreeMap<TripIdentity, Trip>,
}

fn original_trips(model: &Instance) -> BTreeMap<TripIdentity, Trip> {
    model
        .pours
        .iter()
        .flat_map(|pour| {
            pour.loads.iter().flat_map(move |load| {
                load.alternatives
                    .iter()
                    .map(move |trip| ((pour.id.clone(), load.id.clone(), trip.id.clone()), trip.clone()))
            })
        })
        .collect()
}

fn prepare_snapshot(
    doc: &Json,
    digest: &str,
    history: Option<&History>,
    driver_history: Option<&drivers::History>,
    return_history: Option<&returns::History>,
) -> Result<PreparedSnapshot, CliError> {
    let mut ticket_report = None;
    let mut load_report = None;
    let mut return_report = None;
    let mut return_state = None;
    let mut drivers = None;
    let original;
    let (model, generation) = match string(doc, "schema")?.as_str() {
        "fconc.dispatch.plan.v1" => {
            s::object(doc, "dispatch plan", &["schema", "as_of_us", "resources", "commitments", "pours"])?;
            let model = instance(doc, load)?;
            original = original_trips(&model);
            (model, None)
        }
        schema @ ("fconc.dispatch.routes.v1"
        | "fconc.dispatch.ticketed-routes.v1"
        | "fconc.dispatch.load-qualified-routes.v1"
        | "fconc.dispatch.return-qualified-routes.v1"
        | "fconc.dispatch.driver-qualified-routes.v1") => {
            let is_driver_qualified = schema == "fconc.dispatch.driver-qualified-routes.v1";
            let is_return_qualified = is_driver_qualified || schema == "fconc.dispatch.return-qualified-routes.v1";
            let is_load_qualified = is_return_qualified || schema == "fconc.dispatch.load-qualified-routes.v1";
            let is_ticketed = schema != "fconc.dispatch.routes.v1";
            let mut fields = vec!["schema", "as_of_us", "resources", "commitments", "routes", "shifts", "pours"];
            if is_ticketed {
                fields.push("tickets");
            }
            if is_load_qualified {
                fields.extend(["route_segments", "load_evidence"]);
            }
            if is_return_qualified {
                if history.is_some() && return_history.is_none() {
                    return Err(CliError::usage(
                        "rolling returned custody requires its verified inventory and trip history",
                    ));
                }
                fields.push("returned_inventory");
            }
            if is_driver_qualified {
                if history.is_some() && driver_history.is_none() {
                    return Err(CliError::usage("rolling staffed dispatch requires its verified driver history"));
                }
                fields.extend(["driver_clocks", "driver_assignments"]);
            }
            s::object(doc, "route dispatch", &fields)?;
            let mut expansion = routes::read(doc, history)?;
            original = original_trips(&expansion.instance);
            if is_driver_qualified {
                drivers = Some(match driver_history {
                    None => drivers::prepare(&expansion, doc, digest)?,
                    Some(_) => drivers::prepare_with_history(&expansion, doc, digest, driver_history)?,
                });
            }
            let inventory = if is_return_qualified {
                Some(returns::prepare_rolling(
                    &expansion,
                    s::required(doc, "returned_inventory")?,
                    digest,
                    return_history,
                )?)
            } else {
                None
            };
            if is_load_qualified {
                let (qualified, ticket, load) = load_limits::qualify(expansion, tickets::read(doc)?, doc, digest)?;
                expansion = qualified;
                if let Some(inventory) = inventory {
                    let (qualified, report) = returns::qualify_ref(expansion, &inventory, &load)?;
                    expansion = qualified;
                    return_report = Some(report);
                    return_state = Some(inventory);
                }
                ticket_report = Some(ticket);
                load_report = Some(load);
            } else if is_ticketed {
                let (qualified, report) = fconc_core::dispatch::tickets::qualify(expansion, tickets::read(doc)?)?;
                expansion = qualified;
                ticket_report = Some(report);
            }
            (expansion.instance, Some((expansion.traces, expansion.counts)))
        }
        _ => {
            return Err(CliError::usage(
                "expected fconc.dispatch.plan.v1, fconc.dispatch.routes.v1, fconc.dispatch.ticketed-routes.v1, fconc.dispatch.load-qualified-routes.v1, fconc.dispatch.return-qualified-routes.v1 or fconc.dispatch.driver-qualified-routes.v1",
            ));
        }
    };
    Ok(PreparedSnapshot {
        model,
        generation,
        ticket_report,
        load_report,
        return_report,
        return_state,
        drivers,
        original_trips: original,
    })
}

pub(super) fn plan(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    let PreparedSnapshot { model, generation, ticket_report, load_report, return_report, drivers, .. } =
        prepare_snapshot(&input.value, &input.digest.to_hex(), None, None, None)?;
    let traces = generation.as_ref().map(|(v, _)| v.as_slice());
    let report = match &drivers {
        Some(prepared) => drivers::plan(prepared, &model)?,
        None => dispatch::plan(&model)?,
    };
    let load_qualified = load_report.is_some();
    let return_qualified = return_report.is_some();
    let render_schedule = |picks: &Selection, waits: Option<&[Option<WaitReason>]>| -> Result<Json, CliError> {
        let result = schedule(&model, picks, waits, traces);
        let result = if load_qualified { load_limits::link_schedule(result) } else { result };
        let result = if return_qualified { returns::link_schedule(result) } else { result };
        match &drivers {
            Some(prepared) => drivers::link_schedule(prepared, result),
            None => Ok(result),
        }
    };
    let oracle = if let Some(opt) = &report.optimum {
        let diff = opt.volume_yd3 - report.volume_yd3;
        // At most 256 u64 load volumes fit comfortably in the exact i128 representation.
        let gap = Rational::new(diff as i128, opt.volume_yd3.max(1) as i128)?;
        let mut fields = vec![
            ("status", Json::str("Exact")),
            ("combinations", Json::Str(opt.combinations.to_string())),
            ("served_yd3", Json::Str(opt.volume_yd3.to_string())),
            ("gap_yd3", Json::Str(diff.to_string())),
            (
                "relative_gap",
                Json::obj(vec![
                    ("numerator", Json::Str(gap.num().to_string())),
                    ("denominator", Json::Str(gap.den().to_string())),
                ]),
            ),
            ("pours", render_schedule(&opt.selection, None)?),
        ];
        if let Some(prepared) = &drivers {
            fields.push(("driver_schedule", drivers::selection_audit(prepared, &model, &opt.selection)?));
        }
        Json::obj(fields)
    } else {
        Json::obj(vec![("status", Json::str("OutsideEnumerationBudget"))])
    };
    let repair = &report.repair;
    let moves = repair
        .exchanges
        .iter()
        .map(|exchange| {
            Json::obj(vec![
                ("admitted", Json::str(&model.pours[exchange.admitted].id)),
                ("rerouted", exchange.rerouted.map(|p| Json::str(&model.pours[p].id)).unwrap_or(Json::Null)),
            ])
        })
        .collect();
    let mut repair_fields = vec![
        ("policy", Json::str("BoundedWholePourExchange")),
        ("served_yd3", Json::Str(repair.volume_yd3.to_string())),
        ("gain_yd3", Json::Str((repair.volume_yd3 - report.volume_yd3).to_string())),
        (
            "oracle_gap_yd3",
            report
                .optimum
                .as_ref()
                .map(|opt| Json::Str((opt.volume_yd3 - repair.volume_yd3).to_string()))
                .unwrap_or(Json::Null),
        ),
        ("budget_limited", Json::Bool(repair.budget_limited)),
        ("exchanges", Json::Arr(moves)),
        ("pours", render_schedule(&repair.selection, None)?),
    ];
    if let Some(prepared) = &drivers {
        repair_fields.push(("driver_schedule", drivers::selection_audit(prepared, &model, &repair.selection)?));
    }
    let repair_json = Json::obj(repair_fields);
    let mut fields = vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("objective", Json::str("MaximizeWholePourVolumeYd3")),
        ("served_yd3", Json::Str(report.volume_yd3.to_string())),
        ("pours", render_schedule(&report.selection, Some(&report.wait))?),
        ("oracle", oracle),
        ("repair", repair_json),
    ];
    fields.push((
        "conduct_scope",
        Json::str(if drivers.is_some() {
            "SuppliedJointDriverHoursWithReturnCustodyTicketAndLoadChecks"
        } else if return_qualified {
            "SuppliedReturnCustodyAtDecisionAndTicketLoadChecksAtPlannedDeparture"
        } else if load_qualified {
            "SuppliedTicketAndLoadChecksAtPlannedDeparture"
        } else if ticket_report.is_some() {
            "SuppliedTicketForecastAtPlannedDeparture"
        } else {
            "TimingAndCapacityOnly"
        }),
    ));
    if let Some(ticket) = ticket_report {
        fields.push(("ticket_qualification", tickets::summary(&ticket)));
    }
    if let Some(load) = load_report {
        fields.push(("permission_to_release", Json::Bool(false)));
        fields.push(("load_qualification", load));
    }
    if let Some(inventory) = return_report {
        fields.push(("return_qualification", inventory));
    }
    if let Some(prepared) = &drivers {
        fields.push(("driver_qualification", drivers::summary(prepared)?));
        fields.push(("driver_schedule", drivers::selection_audit(prepared, &model, &report.selection)?));
    }
    if let Some((_, c)) = generation {
        fields.push((
            "generation",
            Json::obj(vec![
                ("generated", Json::Str(c.generated.to_string())),
                ("above_payload", Json::Str(c.payload.to_string())),
                ("before_decision", Json::Str(c.past.to_string())),
                ("outside_shift", Json::Str(c.shift.to_string())),
                ("outside_site_window", Json::Str(c.site.to_string())),
            ]),
        ));
    }
    Ok(VerbOutput::DispatchPlan(JsonDocument(Json::obj(fields))))
}

pub(super) fn replan(args: &[String]) -> Result<VerbOutput, CliError> {
    replan::run(args)
}

pub(super) fn simulate(args: &[String]) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    simulate::run(args)
}
