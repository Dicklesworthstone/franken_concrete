//! Bounded whole-pour exchanges among tentative assignments. Hard occupancy is always replayed first.
use super::{Constraint, Instance, ReservationBook, Result, Selection, Time, insert, invalid, place, volume};

/// A newly admitted pour and the incumbent whose tentative itinerary changed to admit it.
pub struct Exchange {
    /// Input index of the admitted tender.
    pub admitted: usize,
    /// Input index of the rerouted incumbent, or None when a prior exchange already freed capacity.
    pub rerouted: Option<usize>,
}

/// Feasible alternative to the initial insertion schedule.
pub struct Repair {
    /// Final complete itineraries, indexed in original input order.
    pub selection: Selection,
    /// Served volume after all accepted exchanges.
    pub volume_yd3: u128,
    /// Successful admissions in execution order.
    pub exchanges: Vec<Exchange>,
    /// A per-exchange or overall work budget truncated at least one search.
    pub budget_limited: bool,
}

fn overlaps(a: Time, b: Time, c: Time, d: Time) -> bool {
    a < d && c < b
}

// An incumbent can help only if one of its occupied phases could block a candidate for the target.
fn could_free(input: &Instance, target: usize, incumbent: usize, old: &[usize]) -> bool {
    let a = &input.pours[target];
    let b = &input.pours[incumbent];
    if b.loads.iter().all(|l| l.alternatives.len() == 1) {
        return false;
    }
    b.loads.iter().zip(old).any(|(load, &choice)| {
        let taken = &load.alternatives[choice];
        a.loads.iter().flat_map(|l| &l.alternatives).any(|t| {
            (t.plant == taken.plant && overlaps(t.batch, t.depart, taken.batch, taken.depart))
                || (t.truck == taken.truck && overlaps(t.batch, t.returned, taken.batch, taken.returned))
                || (a.pump == b.pump && overlaps(t.discharge, t.finish, taken.discharge, taken.finish))
        })
    })
}

fn retain_other_pours(
    input: &Instance,
    frozen: &ReservationBook,
    selection: &Selection,
    omit: usize,
) -> Result<ReservationBook> {
    let mut book = frozen.clone();
    for (p, selected) in selection.iter().enumerate() {
        if p == omit {
            continue;
        }
        if let Some(picks) = selected {
            let pour = &input.pours[p];
            let mut finish = None;
            for (l, &t) in picks.iter().enumerate() {
                book =
                    place(&book, p, pour, l, t, finish)?.ok_or_else(|| invalid("retained itinerary failed replay"))?;
                finish = Some(pour.loads[l].alternatives[t].finish);
            }
        }
    }
    Ok(book)
}

pub(super) fn improve(
    input: &Instance,
    frozen: &ReservationBook,
    mut book: ReservationBook,
    priority: &[usize],
    order: &[Vec<Vec<usize>>],
    initial: &Selection,
    constraint: &mut Constraint<'_>,
) -> Result<Repair> {
    let initial_volume =
        initial.iter().zip(&input.pours).filter(|(selected, _)| selected.is_some()).map(|(_, pour)| volume(pour)).sum();
    let mut result =
        Repair { selection: initial.clone(), volume_yd3: initial_volume, exchanges: Vec::new(), budget_limited: false };
    let mut remaining = 8_192usize;
    for &target in priority {
        if result.selection[target].is_some() || input.pours[target].loads.iter().any(|l| l.alternatives.is_empty()) {
            continue;
        }
        // Retry directly on the current calendar. A previous exchange may have opened a different slot,
        // or insertion may have consumed its overall budget on earlier tenders.
        let direct = insert(input, &book, &[target], order, &mut remaining, &result.selection, constraint)?;
        result.budget_limited |= direct.exhausted;
        if let Some((next, picks)) = direct.fit {
            book = next;
            result.selection[target] = Some(picks);
            result.volume_yd3 += volume(&input.pours[target]);
            result.exchanges.push(Exchange { admitted: target, rerouted: None });
            continue;
        }
        for &incumbent in priority {
            let Some(old) = &result.selection[incumbent] else {
                continue;
            };
            // Shared driver clocks can couple trips that occupy different trucks, plants and pumps.
            // The physical overlap shortcut is valid only for an unconstrained capacity-only schedule.
            let can_reroute = input.pours[incumbent].loads.iter().any(|load| load.alternatives.len() > 1);
            if !can_reroute || (constraint.check.is_none() && !could_free(input, target, incumbent, old)) {
                continue;
            }
            // Charge each retained load replay and each candidate probe, so even dense calendars terminate.
            let replay_cost: usize = 1 + result.selection.iter().flatten().map(Vec::len).sum::<usize>() - old.len();
            if remaining <= replay_cost {
                result.budget_limited = true;
                return Ok(result);
            }
            remaining -= replay_cost;
            let base = retain_other_pours(input, frozen, &result.selection, incumbent)?;
            let attempt =
                insert(input, &base, &[target, incumbent], order, &mut remaining, &result.selection, constraint)?;
            result.budget_limited |= attempt.exhausted;
            if let Some((next, mut picks)) = attempt.fit {
                let replacement = picks.split_off(input.pours[target].loads.len());
                let rerouted = (old != &replacement).then_some(incumbent);
                book = next;
                result.selection[target] = Some(picks);
                result.selection[incumbent] = Some(replacement);
                result.volume_yd3 += volume(&input.pours[target]);
                result.exchanges.push(Exchange { admitted: target, rerouted });
                break;
            }
        }
    }
    Ok(result)
}
