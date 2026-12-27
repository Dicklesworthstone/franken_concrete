//! Delivery tickets (plan §9.5, BD-007): `load tickets` computes them from what happened to each load, and
//! `gym loads --events yes` writes what happened to the loads of a simulated day in the form that it reads.

use super::gym::{num, or_null};
use super::{CliError, Json, JsonDocument, VerbOutput, scenario};
use fconc_core::conduct::{ClockAnchor, DischargeTerm, TermSource};
use fconc_core::ids::{
    Batch, Driver, Id, IdKind, IdMint, Load as LoadKind, Lot, Order, Plant, RuleEdition, Ticket, Truck,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::ReturnReason;
use fconc_core::time::{ConcreteTime, Interval};
use fconc_core::units::MoistureState;
use fconc_core::units::rational::{Resolution, mul_div, quantize_half_even};
use fconc_wire::decode::WireDecodeError;
use fconc_wire::records::{
    Constituent, FreshProperty, LoadBook, LoadEvent, LoadRecord, MixCode, MixDesign, RejectReason, ReturnDisposition,
    Stamped, StatedTerm, TicketVolume, VolumeUnit, Weighed, World,
};
use fconc_wire::tickets::{Checked, Projected, past_limit, project};
use fconc_wire::verbs::Verb;
use fconc_world::day::{Day, LIMIT};
use fconc_world::load::{Load, MIX};
use fconc_world::play::{Event, What};
use std::collections::{BTreeMap, BTreeSet};

const LIMITATION: &str = "The tickets say what the supplied events say. Nobody has checked the events, who recorded them or a scale. The limit is the one that each ticket states, and is measured at the start and at the end of discharge, because contracts differ in which counts. No load is released, billed or accepted by this.";

fn wire(error: WireDecodeError) -> CliError {
    CliError { exit: error.exit, code: error.refusal, also: Vec::new(), what: error.detail }
}

/// `fconc load tickets`.
pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let source = scenario::load(args)?;
    // A saved answer of `fconc gym loads --events yes` holds the events in its data.
    let of_a_day = source.value.get("verb") == Some(&Json::str(Verb::GymLoads.spec().name));
    let saved = of_a_day.then(|| source.value.get("data")?.get("load_events")).flatten();
    let book = LoadBook::from_json(saved.unwrap_or(&source.value)).map_err(wire)?;
    if book.world != World::Sim {
        return Err(CliError::domain(
            RefusalCode::VerbNotAllowed,
            "load tickets reads simulated loads only: \"world\" must be Sim",
        ));
    }
    let all = project(&book).map_err(wire)?;
    let count = |which: fn(&Projected) -> &Option<Checked>, kept: Option<bool>| {
        num(all.tickets.iter().filter(|each| which(each).as_ref().is_some_and(|c| within(c) == kept)).count())
    };
    // Every return of every load, also of one that never had a ticket.
    let returned = |only_given_on: bool| {
        let mut masses = book.loads.iter().flat_map(|load| &load.events).filter_map(|stamped| match &stamped.event {
            LoadEvent::Returned { mass_ug, disposition, .. } => {
                let given_on = matches!(disposition, ReturnDisposition::Reassign { .. });
                (given_on || !only_given_on).then_some(*mass_ug)
            }
            _ => None,
        });
        let sum = masses.try_fold(0_i128, i128::checked_add);
        sum.map(num)
            .ok_or_else(|| CliError::domain(RefusalCode::QuantityOverflow, "the returned masses do not fit 128 bits"))
    };
    let output = Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(source.digest.to_hex())),
        (
            "summary",
            Json::obj(vec![
                ("loads", num(book.loads.len())),
                ("tickets", num(all.tickets.len())),
                ("started_within_limit", count(|each| &each.at_start, Some(true))),
                ("started_past_limit", count(|each| &each.at_start, Some(false))),
                ("started_unchecked", count(|each| &each.at_start, None)),
                ("ended_within_limit", count(|each| &each.at_end, Some(true))),
                ("ended_past_limit", count(|each| &each.at_end, Some(false))),
                ("ended_unchecked", count(|each| &each.at_end, None)),
                ("rejected", num(all.tickets.iter().filter(|each| each.ticket.rejected.is_some()).count())),
                ("returned_ug", returned(false)?),
                ("given_to_another_order_ug", returned(true)?),
            ]),
        ),
        (
            "mixes",
            Json::Arr(
                book.mixes
                    .iter()
                    .map(|mix| {
                        Json::obj(vec![
                            ("code", Json::str(&mix.code)),
                            ("from_us", num(mix.valid.start().0)),
                            ("until_us", num(mix.valid.end().0)),
                            ("mix_version_id", Json::Str(mix.design.version().digest().to_hex())),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("tickets", Json::Arr(all.tickets.iter().map(shown).collect())),
        ("without_ticket", Json::Arr(all.without.iter().map(num).collect())),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::LoadTickets(JsonDocument(output)))
}

/// Whether the limit was kept, or nothing when something was missing to compare.
fn within(checked: &Checked) -> Option<bool> {
    match checked {
        Ok(_) => Some(true),
        Err(error) => past_limit(error).then_some(false),
    }
}

fn shown(each: &Projected) -> Json {
    let ticket = &each.ticket;
    let stand = |at: Option<ConcreteTime>, checked: &Option<Checked>| {
        let (Some(at), Some(checked)) = (at, checked) else { return Json::Null };
        let mut pairs = vec![
            ("age_us", num(i128::from(at.0) - i128::from(ticket.first_contact.0))),
            ("within_limit", within(checked).map_or(Json::Null, Json::Bool)),
        ];
        match checked {
            Ok(check) => pairs.extend([
                ("remaining_us", or_null(check.remaining_time.map(|span| span.0))),
                ("remaining_revolutions", or_null(check.remaining_revolutions)),
            ]),
            Err(error) => {
                pairs.extend([("refusal", Json::Str(error.code.to_string())), ("why", Json::str(error.reason))]);
            }
        }
        Json::obj(pairs)
    };
    Json::obj(vec![
        ("digest", Json::Str(ticket.digest().to_hex())),
        ("design_ug", num(each.design_ug)),
        ("at_discharge_start", stand(ticket.pour_started, &each.at_start)),
        ("at_discharge_end", stand(ticket.discharged, &each.at_end)),
        ("ticket", ticket.to_json()),
    ])
}

/// Whole micrograms, half to even: a thousandth of a pound is 453,592.37 of them.
fn micrograms(thousandths: i64) -> Result<i128, CliError> {
    let exact = mul_div(i128::from(thousandths), 453_592_370, 1000)?;
    Ok(quantize_half_even(exact, Resolution { quantum: 1 })?.output)
}

fn at(seconds: i64) -> ConcreteTime {
    ConcreteTime(seconds * 1_000_000)
}

fn ids<K: IdKind>(mint: &mut IdMint, count: usize) -> Result<Vec<Id<K>>, CliError> {
    (0..count).map(|_| mint.mint().map_err(CliError::from)).collect()
}

/// The mix of the toy's day, under the one code that it has all day.
fn mix(valid: Interval<ConcreteTime>) -> Result<MixCode, CliError> {
    let constituent = |(name, pounds, _): (&str, i64, i64)| {
        Ok(Constituent {
            name: name.to_owned(),
            class: "not stated by the source".to_owned(),
            source: None,
            mass_ug: micrograms(1000 * pounds)?,
            moisture: MoistureState::AsBatched,
        })
    };
    let design = MixDesign {
        constituents: MIX.into_iter().map(constituent).collect::<Result<_, CliError>>()?,
        admixtures: Vec::new(),
        specified_psi: Some(4000),
        required_average_psi: None,
        at_days: Some(28),
        specifications: vec!["NRMCA LCA Benchmark V3.0 (2019), table B5, Pacific Northwest".to_owned()],
    };
    Ok(MixCode { code: "PNW-4000".to_owned(), valid, design })
}

/// What happened to each load of a played day, from its log and its concrete.
///
/// Times run from the day's midnight. The toy does not count the drum's turns while a truck loads, so no event has
/// any. Its trucks have one driver each, and its orders no customer.
pub(super) fn events(day: &Day, log: &[Event], loads: &[Load]) -> Result<LoadBook, CliError> {
    let mut mint = IdMint::new(1)?;
    let plants = ids::<Plant>(&mut mint, day.plants.len())?;
    let trucks = ids::<Truck>(&mut mint, day.trucks.len())?;
    let drivers = ids::<Driver>(&mut mint, day.trucks.len())?;
    let orders = ids::<Order>(&mut mint, day.orders.len())?;
    let lots = ids::<Lot>(&mut mint, MIX.len())?;
    let edition = mint.mint::<RuleEdition>()?;
    let valid = Interval::new(at(0), at(48 * 3600)).map_err(|_| CliError::usage("a day has a length"))?;
    let mix = mix(valid)?;
    let version = mix.design.version();
    // The simulated purchasers refuse a load by this rule, so it is the term that they state and no default.
    let minutes = u16::try_from(LIMIT / 60).ok();
    let term = DischargeTerm::new(TermSource::Purchaser, edition, valid, ClockAnchor::FirstContact, minutes, None)
        .map_err(|error| CliError::domain(error.code, error.reason))?;
    let concrete: BTreeMap<_, _> = loads.iter().map(|load| ((load.order, load.number), load)).collect();
    let mut told: BTreeMap<(usize, u64), (i128, LoadRecord)> = BTreeMap::new();
    let mut refused = BTreeMap::new();
    let mut cancelled = BTreeSet::new();
    for event in log {
        let Some(order) = event.order else { continue };
        if event.what == What::Cancelled {
            cancelled.insert(order);
        }
        let Some(number) = event.load else { continue };
        // A truck whose order was cancelled in the line never got any concrete.
        let Some(load) = concrete.get(&(order, number)) else { continue };
        let volume = TicketVolume { thousandths: u32::try_from(500 * load.volume).unwrap_or(0), unit: VolumeUnit::Yd3 };
        let slump = || {
            let seen = load.readings.iter().find(|r| r.at == event.at && r.what == Some(event.what));
            let value = seen.filter(|_| day.tests).and_then(|r| r.slump.ok());
            value.map(|um| LoadEvent::Tested { property: FreshProperty::Slump, value: i128::from(um), sample: None })
        };
        let new = match event.what {
            What::Sent => {
                let (Some(plant), Some(truck)) = (event.plant, event.truck) else { continue };
                let record = LoadRecord { load: mint.mint::<LoadKind>()?, events: Vec::new() };
                let (_, record) = told.entry((order, number)).or_insert((0, record));
                let ordered = LoadEvent::Ordered { order: orders[order], rev: 1, customer: None, project: None };
                record.events.push(stamped(at(day.orders[order].called), ordered));
                vec![LoadEvent::Allocated { plant: plants[plant], truck: trucks[truck], driver: drivers[truck] }]
            }
            What::Loading => {
                let Some((aboard, _)) = told.get_mut(&(order, number)) else { continue };
                let mut components = Vec::new();
                for (((name, _, _), lot), weight) in MIX.into_iter().zip(&lots).zip(load.weighed) {
                    let (name, mass_ug) = (name.to_owned(), micrograms(weight)?);
                    *aboard += mass_ug;
                    components.push(Weighed { name, lot: *lot, mass_ug, moisture: MoistureState::AsBatched });
                }
                let scale = event.plant.map_or_else(|| "scale".to_owned(), |plant| format!("scale of plant {plant}"));
                vec![LoadEvent::Batched {
                    batch: mint.mint::<Batch>()?,
                    scale,
                    first_contact: at(event.at),
                    components,
                }]
            }
            What::Loaded => vec![LoadEvent::Ticketed {
                ticket: mint.mint::<Ticket>()?,
                rev: 1,
                mix: version,
                code: Some(mix.code.clone()),
                volume,
                discharge: StatedTerm { term, edition: "C94-21".to_owned() },
                e_ticket_ref: None,
            }],
            What::Left => vec![LoadEvent::Departed],
            What::Arrived => vec![LoadEvent::Arrived],
            What::Watered => {
                let mass_ug = micrograms(load.water_added)?;
                if let Some((aboard, _)) = told.get_mut(&(order, number)) {
                    *aboard += mass_ug;
                }
                let water = LoadEvent::WaterAdded { mass_ug, by: Some("site".to_owned()), initials: None };
                slump().into_iter().chain([water]).collect()
            }
            What::Pouring => slump().into_iter().chain([LoadEvent::PourStarted]).collect(),
            What::Poured => vec![LoadEvent::Discharged { volume }],
            What::Washed => vec![LoadEvent::Washed],
            What::Refused if cancelled.contains(&order) => {
                refused.insert((order, number), ReturnReason::OrderCancelled);
                Vec::new()
            }
            What::Refused => {
                let batched = told.get(&(order, number)).and_then(|(_, record)| began(record));
                if batched.is_some_and(|began| at(event.at).0 - began.0 > at(LIMIT).0) {
                    refused.insert((order, number), ReturnReason::PastTerm);
                    vec![LoadEvent::Rejected { reason: RejectReason::PastTerm }]
                } else {
                    refused.insert((order, number), ReturnReason::SiteRejected);
                    let reason = RejectReason::FreshPropertyOutOfSpec { property: FreshProperty::Slump, sample: None };
                    slump().into_iter().chain([LoadEvent::Rejected { reason }]).collect()
                }
            }
            What::Disposed => {
                let reason = refused.get(&(order, number)).copied().unwrap_or(ReturnReason::Uncoded);
                let mass_ug = told.get(&(order, number)).map_or(0, |(aboard, _)| *aboard);
                vec![LoadEvent::Returned { mass_ug, reason, disposition: ReturnDisposition::Disposal { permit: None } }]
            }
            _ => continue,
        };
        if let Some((_, record)) = told.get_mut(&(order, number)) {
            record.events.extend(new.into_iter().map(|new| stamped(at(event.at), new)));
        }
    }
    let loads = told.into_values().map(|(_, record)| record).collect();
    Ok(LoadBook { world: World::Sim, mixes: vec![mix], loads })
}

/// When the load's batching began.
fn began(record: &LoadRecord) -> Option<ConcreteTime> {
    record.events.iter().find_map(|stamped| match &stamped.event {
        LoadEvent::Batched { first_contact, .. } => Some(*first_contact),
        _ => None,
    })
}

fn stamped(at: ConcreteTime, event: LoadEvent) -> Stamped {
    Stamped { reading: fconc_core::conduct::LoadReading { at, revolutions: None }, event }
}
