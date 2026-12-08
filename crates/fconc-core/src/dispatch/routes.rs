//! Generate dispatch alternatives from a qualified route, a home-plant truck shift and service durations.
use super::{Instance, Kind, Load, Pour, Trip, invalid};
use crate::time::{ConcreteTime as Time, Span};
use crate::units::Result;
use std::collections::{BTreeMap, BTreeSet};

/// Supplied loaded travel and empty return times for a plant–site pair.
pub struct Route {
    /// Origin and return plant.
    pub plant: String,
    /// Site pump served.
    pub pump: String,
    /// Departure to site arrival.
    pub outbound: Span,
    /// End of site washout to arrival back at the plant.
    pub inbound: Span,
}

/// A truck's offered batch starts in a single home-plant shift.
pub struct Shift {
    /// Truck starts and returns to this plant.
    pub plant: String,
    /// Latest time by which the truck must have completed return and turnaround.
    pub end: Time,
    /// Plant turnaround after returning from the job.
    pub turnaround: Span,
    /// Absolute start alternatives. The shared book prevents simultaneous acceptance of incompatible starts.
    pub starts: Vec<Time>,
}

/// Supplied truck/route qualification for this load.
pub struct Qualification {
    /// Registered route identity.
    pub route: String,
    /// Registered truck identity.
    pub truck: String,
    /// Supplied effective payload ceiling on this route, whole yd³.
    pub max_yd3: u64,
}

/// Untimed load request in a route-based scenario.
pub struct LoadRequest {
    /// Identity within this pour.
    pub id: String,
    /// Indivisible load volume.
    pub volume_yd3: u64,
    /// Plant bay occupation.
    pub batching: Span,
    /// Pump occupation.
    pub unloading: Span,
    /// On-truck washout after discharge.
    pub washout: Span,
    /// Alternatives for additional site waiting after arrival and the order's opening.
    pub site_holds: Vec<Span>,
    /// Permitted combinations of truck and route.
    pub eligible: Vec<Qualification>,
}

/// Derived clocks identifying the route and the timing consequences of a chosen alternative.
pub struct Trace {
    /// The plan-time conduct gate result when a ticketed scenario supplied one.
    pub ticket: Option<super::tickets::Evidence>,
    /// Loaded and empty travel route.
    pub route: String,
    /// Physical arrival at site, before waiting for the order opening or additional hold.
    pub arrived: Time,
    /// Supplied discretionary hold added after site arrival and order opening.
    pub added_hold: Span,
    /// Earliest departure back to the plant after washout.
    pub washed: Time,
    /// Back at the home plant, before turnaround.
    pub back: Time,
}

/// Counts partition the attempted qualification × offered start × site hold combinations.
#[derive(Default)]
pub struct Counts {
    /// Included in the downstream finite scheduling instance.
    pub generated: usize,
    /// Above the supplied payload limit.
    pub payload: usize,
    /// Batch start precedes the decision time and is not an allowed verified history identity.
    pub past: usize,
    /// Start is outside the remaining shift or ready time exceeds shift end.
    pub shift: usize,
    /// Discharge completes after the order's closing time.
    pub site: usize,
}

/// Generated alternatives plus clocks in identical pour/load/alternative order.
pub struct Expanded {
    /// Ready for the standard capacity, continuity, insertion, exchange and oracle logic.
    pub instance: Instance,
    /// Route provenance indexed exactly like the generated instance.
    pub traces: Vec<Vec<Vec<Trace>>>,
    /// Generation diagnostics.
    pub counts: Counts,
}

/// Opaque identities from a physically replayed original selection or a private replan checkpoint.
///
/// Obtain this through [`super::replan::route_history`] or [`super::replan::Report::route_history`].
/// It permits a prior candidate to be regenerated for current qualification after its batch start;
/// it neither changes its immutable history nor grants permission to schedule a past trip.
#[derive(Clone, Debug)]
pub struct History {
    pub(super) as_of: Time,
    // Generated alternative ids encode route/truck/batch/hold with length-prefixed names.
    pub(super) candidates: BTreeSet<(String, String, String)>,
}

/// Construct all candidates defined by the supplied start and hold grids. Large expansions refuse atomically.
pub fn expand(
    input: Instance<LoadRequest>,
    routes: BTreeMap<String, Route>,
    shifts: BTreeMap<String, Shift>,
) -> Result<Expanded> {
    expand_inner(input, routes, shifts, None)
}

/// Regenerate verified prior candidates as well as ordinary future route alternatives.
///
/// Only identities in the opaque history token may pass the before-decision filter. All current
/// route, shift, payload and site checks still apply; downstream ticket/load qualification remains
/// mandatory for a qualified replay. Changed timings are retained as current evidence, allowing the
/// replan kernel to hold a changed frozen trip without rewriting its original chronology.
pub fn expand_with_history(
    input: Instance<LoadRequest>,
    routes: BTreeMap<String, Route>,
    shifts: BTreeMap<String, Shift>,
    history: &History,
) -> Result<Expanded> {
    if input.as_of < history.as_of {
        return Err(invalid("route expansion must not precede the verified history decision"));
    }
    expand_inner(input, routes, shifts, Some(history))
}

fn alternative_id(route: &str, truck: &str, start: Time, hold: i64) -> String {
    format!("{}:{}|{}:{}@{}+{}", route.len(), route, truck.len(), truck, start.0, hold)
}

fn expand_inner(
    input: Instance<LoadRequest>,
    routes: BTreeMap<String, Route>,
    shifts: BTreeMap<String, Shift>,
    history: Option<&History>,
) -> Result<Expanded> {
    if routes.len() > 512 || shifts.len() > 512 || input.pours.len() > 128 {
        return Err(invalid("route instance exceeds 512 routes, 512 shifts or 128 pours"));
    }
    for (id, route) in &routes {
        if id.trim().is_empty() || route.outbound.0 < 0 || route.inbound.0 < 0 {
            return Err(invalid("route needs a nonblank id and nonnegative travel times"));
        }
        input.require(&route.plant, Kind::Plant)?;
        input.require(&route.pump, Kind::Pump)?;
    }
    for (truck, shift) in &shifts {
        input.require(truck, Kind::Truck)?;
        input.require(&shift.plant, Kind::Plant)?;
        if shift.turnaround.0 < 0
            || shift.starts.len() > 512
            || shift.starts.iter().collect::<BTreeSet<_>>().len() != shift.starts.len()
        {
            return Err(invalid("truck needs a nonnegative turnaround and at most 512 unique batch starts"));
        }
    }
    let mut counts = Counts::default();
    let mut work = 0usize;
    let mut total_loads = 0;
    let mut pours = Vec::new();
    let mut traces = Vec::new();
    for p in input.pours {
        if p.loads.is_empty() || p.loads.len() > 64 {
            return Err(invalid("each pour needs 1..=64 loads"));
        }
        total_loads += p.loads.len();
        if total_loads > 256 {
            return Err(invalid("route instance exceeds 256 loads"));
        }
        let mut loads = Vec::new();
        let mut pour_traces = Vec::new();
        for l in p.loads {
            if l.volume_yd3 == 0 || l.batching.0 <= 0 || l.unloading.0 <= 0 || l.washout.0 < 0 {
                return Err(invalid(
                    "load requires positive volume, batch and discharge times and nonnegative washout",
                ));
            }
            let distinct_holds: BTreeSet<_> = l.site_holds.iter().map(|s| s.0).collect();
            if distinct_holds.len() != l.site_holds.len()
                || distinct_holds.is_empty()
                || distinct_holds.len() > 32
                || distinct_holds.first().is_some_and(|v| *v < 0)
            {
                return Err(invalid("expected 1..=32 distinct nonnegative site holds"));
            }
            let mut alternatives = Vec::new();
            let mut selected_traces = Vec::new();
            let mut qualifications = BTreeSet::new();
            for q in &l.eligible {
                let route = routes.get(&q.route).ok_or_else(|| invalid(format!("unknown route {:?}", q.route)))?;
                let shift =
                    shifts.get(&q.truck).ok_or_else(|| invalid(format!("unknown truck shift {:?}", q.truck)))?;
                if q.max_yd3 == 0 || !qualifications.insert((&q.route, &q.truck)) {
                    return Err(invalid("duplicate truck/route pair or zero payload ceiling"));
                }
                if shift.plant != route.plant || route.pump != p.pump {
                    return Err(invalid("qualified route must connect this truck's home plant to this pour's pump"));
                }
                let size = shift.starts.len() * distinct_holds.len();
                work = work.checked_add(size).ok_or_else(|| invalid("route expansion too large"))?;
                if work > 65_536 {
                    return Err(invalid("route expansion exceeds 65536 start/hold combinations"));
                }
                if l.volume_yd3 > q.max_yd3 {
                    counts.payload += size;
                    continue;
                }
                for &start in &shift.starts {
                    let included_holds: Vec<_> = distinct_holds
                        .iter()
                        .copied()
                        .filter(|&hold| {
                            start >= input.as_of
                                || history.is_some_and(|h| {
                                    h.candidates.contains(&(
                                        p.id.clone(),
                                        l.id.clone(),
                                        alternative_id(&q.route, &q.truck, start, hold),
                                    ))
                                })
                        })
                        .collect();
                    counts.past += distinct_holds.len() - included_holds.len();
                    if included_holds.is_empty() {
                        continue;
                    }
                    if start >= shift.end {
                        counts.shift += included_holds.len();
                        continue;
                    }
                    let depart = start.checked_add(l.batching)?;
                    let arrived = depart.checked_add(route.outbound)?;
                    for hold in included_holds {
                        let discharge = arrived.max(*p.window.start()).checked_add(Span(hold))?;
                        let finish = discharge.checked_add(l.unloading)?;
                        if finish > *p.window.end() {
                            counts.site += 1;
                            continue;
                        }
                        let washed = finish.checked_add(l.washout)?;
                        let back = washed.checked_add(route.inbound)?;
                        let returned = back.checked_add(shift.turnaround)?;
                        if returned > shift.end {
                            counts.shift += 1;
                            continue;
                        }
                        counts.generated += 1;
                        if counts.generated > 2048 {
                            return Err(invalid("route expansion exceeds 2048 feasible timing alternatives"));
                        }
                        // Length prefixes preserve identity even when names contain separator characters.
                        let id = alternative_id(&q.route, &q.truck, start, hold);
                        alternatives.push(Trip {
                            id,
                            plant: route.plant.clone(),
                            truck: q.truck.clone(),
                            batch: start,
                            depart,
                            discharge,
                            finish,
                            returned,
                        });
                        selected_traces.push(Trace {
                            ticket: None,
                            route: q.route.clone(),
                            arrived,
                            added_hold: Span(hold),
                            washed,
                            back,
                        });
                    }
                }
            }
            loads.push(Load { id: l.id, volume_yd3: l.volume_yd3, alternatives });
            pour_traces.push(selected_traces);
        }
        pours.push(Pour { id: p.id, pump: p.pump, window: p.window, max_gap_us: p.max_gap_us, loads });
        traces.push(pour_traces);
    }
    Ok(Expanded {
        instance: Instance { as_of: input.as_of, resources: input.resources, commitments: input.commitments, pours },
        traces,
        counts,
    })
}
