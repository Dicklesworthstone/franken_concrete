//! What a producer's invoices left out, or charged too much (plan §19.11, BD-041).
//!
//! [`reconcile`] works out from the delivery tickets and the contracts what each load was worth, and holds the
//! invoices and the credit memos against it. Every [`Item`] names the clause, the events, the invoice lines and the
//! credits that it rests on. Nothing is estimated: where a record is missing, the answer says which.
//!
//! What is due is a span in cents, because contracts rarely say how a part of a cent or of a minute is rounded. An
//! invoice inside the span is right, and an item counts only what lies outside of it.

use crate::billing::{
    AFTER_HOURS, AfterHours, Billing, CONCRETE, Cause, Contract, Credit, Line, Per, RETURNED, Returned, SHORT_LOAD,
    ShortLoad, WAITING, WINTER, Waiting, Winter, civil, written,
};
use crate::decode::WireDecodeError;
use crate::records::{LoadBook, LoadEvent, LoadRecord, RETURN_REASONS, VolumeUnit, bad};
use crate::tickets::{Projected, past_limit, project};
use fconc_core::ids::{LoadId, OrderId, PlantId, TicketId};
use fconc_core::returns::ReturnReason;
use fconc_core::time::ConcreteTime;
use std::collections::{BTreeMap, BTreeSet};

type Result<T> = std::result::Result<T, WireDecodeError>;

const MINUTE: i128 = 60_000_000;
/// Loads are ordered and returned by the quarter of a cubic yard, in thousandths.
const QUARTER: i128 = 250;

/// Which way an item leans.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    /// The customer was charged too little.
    Undercharged,
    /// The customer was charged too much.
    Overcharged,
    /// Somebody must first say why.
    Ask,
}

impl Side {
    /// Its name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Undercharged => "undercharged",
            Self::Overcharged => "overcharged",
            Self::Ask => "ask",
        }
    }
}

/// What is wrong.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    /// The load was delivered, and no invoice names its ticket.
    TicketNotBilled,
    /// Another line charges the ticket, but none this.
    ChargeMissing,
    /// The lines charge less than was due.
    BilledShort,
    /// The credits for a wrong charge gave back more than was wrong.
    CreditTooLarge,
    /// The lines charge more than was due.
    BilledOver,
    /// Nothing was due.
    NotDue,
    /// No load ever had this ticket.
    NoSuchTicket,
    /// A credit does not say why it was given.
    CreditWithoutCause,
    /// The records contradict the reason of a credit.
    CreditNotBorneOut,
    /// Concrete came back, and nobody wrote down why.
    ReturnWithoutReason,
}

impl Kind {
    /// Its name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::TicketNotBilled => "ticket_not_billed",
            Self::ChargeMissing => "charge_missing",
            Self::BilledShort => "billed_short",
            Self::CreditTooLarge => "credit_too_large",
            Self::BilledOver => "billed_over",
            Self::NotDue => "not_due",
            Self::NoSuchTicket => "no_such_ticket",
            Self::CreditWithoutCause => "credit_without_cause",
            Self::CreditNotBorneOut => "credit_not_borne_out",
            Self::ReturnWithoutReason => "return_without_reason",
        }
    }

    /// Which way it leans.
    #[must_use]
    pub const fn side(self) -> Side {
        match self {
            Self::TicketNotBilled | Self::ChargeMissing | Self::BilledShort | Self::CreditTooLarge => {
                Side::Undercharged
            }
            Self::BilledOver | Self::NotDue | Self::NoSuchTicket => Side::Overcharged,
            Self::CreditWithoutCause | Self::CreditNotBorneOut | Self::ReturnWithoutReason => Side::Ask,
        }
    }
}

/// An event that an item rests on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Seen {
    /// The load.
    pub load: LoadId,
    /// The event's name.
    pub event: &'static str,
    /// When.
    pub at: ConcreteTime,
}

/// One thing to look at, with everything that it rests on.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Item {
    /// What is wrong.
    pub kind: Kind,
    /// By how many cents, where that is known.
    pub cents: Option<i128>,
    /// The charge. None for a whole ticket.
    pub charge: Option<String>,
    /// The contract that says what is due.
    pub contract: Option<String>,
    /// The order.
    pub order: Option<OrderId>,
    /// The plant.
    pub plant: Option<PlantId>,
    /// The tickets.
    pub tickets: Vec<TicketId>,
    /// The least and the most that was due, in cents.
    pub due: Option<(i128, i128)>,
    /// What the invoices charge, in cents.
    pub billed: i128,
    /// Why, in words.
    pub why: String,
    /// The events.
    pub events: Vec<Seen>,
    /// The invoice lines: the invoice and the line's place on it.
    pub lines: Vec<(String, usize)>,
    /// The credits.
    pub credits: Vec<String>,
}

/// Something that the records do not settle.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unsettled {
    /// The load.
    pub load: LoadId,
    /// Its ticket, if it has one.
    pub ticket: Option<TicketId>,
    /// The charge. None when no charge of the ticket can be checked.
    pub charge: Option<String>,
    /// What the invoices charge for it, in cents.
    pub billed: i128,
    /// What is missing.
    pub why: String,
}

/// A credit that was due to no error: money given away for a reason that the records bear out.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Conceded {
    /// The credit.
    pub credit: String,
    /// The ticket.
    pub ticket: TicketId,
    /// The charge.
    pub charge: String,
    /// Cents.
    pub cents: i128,
    /// `goodwill` or `late`.
    pub cause: &'static str,
}

/// The sums of one contract or one plant, in cents.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Sums {
    /// Delivered loads.
    pub delivered: usize,
    /// Thousandths of a cubic yard that the sites signed for.
    pub yards: u64,
    /// What customers were charged too little.
    pub undercharged: i128,
    /// What customers were charged too much.
    pub overcharged: i128,
    /// Credits that somebody must explain.
    pub to_ask: i128,
    /// Credits given for a reason other than a wrong charge.
    pub conceded: i128,
}

impl Sums {
    fn add(&mut self, item: &Item) {
        let cents = item.cents.unwrap_or(0);
        match item.kind.side() {
            Side::Undercharged => self.undercharged += cents,
            Side::Overcharged => self.overcharged += cents,
            Side::Ask => self.to_ask += cents,
        }
    }
}

/// What [`reconcile`] found.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    /// Tickets, each counted once however often it was printed.
    pub tickets: usize,
    /// All invoice lines, in cents.
    pub billed: i128,
    /// All credits, in cents.
    pub credited: i128,
    /// The sums of everything.
    pub all: Sums,
    /// Those of each contract.
    pub contracts: BTreeMap<String, Sums>,
    /// Those of each plant.
    pub plants: BTreeMap<PlantId, Sums>,
    /// What to look at.
    pub items: Vec<Item>,
    /// The credits that stand.
    pub conceded: Vec<Conceded>,
    /// What cannot be checked.
    pub unsettled: Vec<Unsettled>,
}

/// How a trip ended.
pub(crate) enum End {
    /// The site signed for so many thousandths of a cubic yard.
    Delivered(u32),
    /// It took nothing, for this reason.
    NotTaken(&'static str),
    /// Nobody can tell, for this reason.
    Open(&'static str),
}

/// One ticket, its load's events and the contract that covers it.
pub(crate) struct Trip<'a> {
    pub(crate) each: &'a Projected,
    pub(crate) record: &'a LoadRecord,
    pub(crate) end: End,
    pub(crate) contract: Option<usize>,
    /// The local day of the ticket, counted from 1970-01-01.
    day: i64,
}

/// What was due, and why.
pub(crate) struct Due {
    pub(crate) low: i128,
    high: i128,
    why: String,
    events: &'static [&'static str],
}

/// What was due, or what is missing to say it.
pub(crate) type Told = std::result::Result<Due, String>;

/// What a charge is counted for.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Group {
    Ticket(TicketId),
    /// An order under one of the contracts.
    Order(usize, OrderId),
}

/// The accounts, by what they are counted for and the name of the charge.
pub(crate) type Accounts<'a> = BTreeMap<(Group, &'a str), Account<'a>>;

#[derive(Default)]
pub(crate) struct Account<'a> {
    pub(crate) due: Option<Told>,
    lines: Vec<&'a Line>,
    /// Credits that take back a wrong charge.
    settled: Vec<&'a Credit>,
}

/// The whole numbers below and above `n / d`, for a positive `d`.
fn between(n: i128, d: i128) -> (i128, i128) {
    (n.div_euclid(d), -(-n).div_euclid(d))
}

/// An amount that is not negative, in dollars.
#[must_use]
pub fn dollars(cents: i128) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// A decimal in units of its `places`-th place, without zeros at its end.
fn trimmed(value: i128, places: u32) -> String {
    let unit = 10_i128.pow(places);
    let text = format!("{}.{:0width$}", value / unit, value % unit, width = places as usize);
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Ten-thousandths of a dollar, with the cents always written.
fn price(rate: i128) -> String {
    if rate % 100 == 0 { dollars(rate / 100) } else { trimmed(rate, 4) }
}

fn yards(thousandths: u32) -> String {
    trimmed(i128::from(thousandths), 3)
}

/// Minutes to the tenth below.
fn minutes(us: i128) -> String {
    trimmed(us * 10 / MINUTE, 1)
}

fn nothing(why: String, events: &'static [&'static str]) -> Due {
    Due { low: 0, high: 0, why, events }
}

/// `rate` for a load or for each of its cubic yards.
fn charged(rate: i128, per: Per, volume: i128) -> (i128, i128) {
    if per == Per::Yard { between(rate * volume, 100_000) } else { between(rate, 100) }
}

impl Trip<'_> {
    pub(crate) fn ticket(&self) -> TicketId {
        self.each.ticket.ticket
    }

    /// Its events from its ticket's print to the next ticket, and its arrival also when that came before the print.
    fn seen(&self, names: &[&str]) -> Vec<Seen> {
        let events = &self.record.events;
        let is_this =
            |event: &LoadEvent| matches!(event, LoadEvent::Ticketed { rev, .. } if *rev == self.each.ticket.rev);
        let from = events.iter().position(|stamped| is_this(&stamped.event)).unwrap_or(0);
        let own = events[from..]
            .iter()
            .enumerate()
            .take_while(|(place, stamped)| *place == 0 || !matches!(stamped.event, LoadEvent::Ticketed { .. }))
            .map(|(_, stamped)| stamped);
        // A ticket has an arrival from before its print only when that was on the same trip.
        let before = events[..from].iter().rev().find(|stamped| {
            stamped.event == LoadEvent::Arrived && self.each.ticket.arrived == Some(stamped.reading.at)
        });
        before
            .into_iter()
            .chain(own)
            .filter(|stamped| names.contains(&stamped.event.name()))
            .map(|stamped| Seen { load: self.record.load, event: stamped.event.name(), at: stamped.reading.at })
            .collect()
    }

    /// What a charge of this trip is counted for, or nothing when it cannot be checked.
    fn group(&self, billing: &Billing, charge: &str) -> Option<Group> {
        let contract = self.contract?;
        let by_order = billing.contracts[contract].short_load.as_ref().is_some_and(|rule| rule.per == Per::Order);
        match self.end {
            _ if charge == SHORT_LOAD && by_order => Some(Group::Order(contract, self.each.ticket.order)),
            End::Open(_) => None,
            End::Delivered(_) | End::NotTaken(_) => Some(Group::Ticket(self.ticket())),
        }
    }
}

/// Why a ticket that stands for two trips can't be checked.
const TWO_TRIPS: &str = "the load went to two places under this one number, and no bill says which of them it charges";

/// How the trip of a ticket ended. `replaced` says that the load got another ticket after it.
fn end(each: &Projected, record: &LoadRecord, replaced: bool) -> End {
    let ticket = &each.ticket;
    let divided = || record.events.iter().any(|stamped| matches!(stamped.event, LoadEvent::Split { .. }));
    match (ticket.received, &ticket.rejected) {
        (Some(volume), _) if volume.unit == VolumeUnit::Yd3 => End::Delivered(volume.thousandths),
        (Some(_), _) => End::Open("the site signed for cubic metres, and contracts here count cubic yards"),
        (None, Some(_)) if ticket.pour_started.is_some() => {
            End::Open("the site refused the rest while it was being unloaded, and no record says how much it kept")
        }
        (None, Some(_)) => End::NotTaken("the site refused the load"),
        (None, None) if ticket.returned.is_some() => End::NotTaken("the load came back without being unloaded"),
        (None, None) if replaced => End::NotTaken("another ticket replaced this one before the load was unloaded"),
        (None, None) if divided() => End::NotTaken("the load was divided, and its parts need tickets of their own"),
        (None, None) => End::Open("no record says that the load was unloaded, refused or brought back"),
    }
}

fn concrete(trip: &Trip<'_>, contract: &Contract, volume: u32) -> Told {
    let Some(code) = trip.each.ticket.code.as_deref() else {
        return Err("the ticket has no mix code to find a price by".to_owned());
    };
    let prices = contract.prices.iter().filter(|price| price.code == code && price.from <= trip.day);
    let Some(found) = prices.max_by_key(|price| price.from) else {
        let day = written(trip.day);
        return Err(format!("the contract has no price for the mix code {code:?} on {day}"));
    };
    let (low, high) = between(found.rate * i128::from(volume), 100_000);
    let why = format!("the site signed for {} yd3 at ${} each", yards(volume), price(found.rate));
    Ok(Due { low, high, why, events: &["Ticketed", "Discharged"] })
}

fn winter(trip: &Trip<'_>, rule: Winter, volume: u32) -> Due {
    let (_, month, day) = civil(trip.day);
    let today = (month, day);
    let cold = if rule.from <= rule.until {
        rule.from <= today && today < rule.until
    } else {
        rule.from <= today || today < rule.until
    };
    let on = written(trip.day);
    if !cold {
        return nothing(format!("{on} is outside of the contract's winter"), &["Ticketed"]);
    }
    let (low, high) = charged(rule.rate, Per::Yard, i128::from(volume));
    let why = format!("{on} is in the contract's winter: {} yd3 at ${} each", yards(volume), price(rule.rate));
    Due { low, high, why, events: &["Ticketed", "Discharged"] }
}

fn after_hours(arrived: (i64, i64), rule: AfterHours, volume: u32) -> Due {
    let (day, minute) = (arrived.0, arrived.1 / 60_000_000);
    // 1970-01-01 was a Thursday.
    let weekday = (day + 3).rem_euclid(7);
    let free_day = weekday == 5 && rule.saturday || weekday == 6 && rule.sunday;
    let odd_hour = rule.after.is_some_and(|after| minute >= after) || rule.before.is_some_and(|before| minute < before);
    let names = ["a Monday", "a Tuesday", "a Wednesday", "a Thursday", "a Friday", "a Saturday", "a Sunday"];
    let name = usize::try_from(weekday).ok().and_then(|weekday| names.get(weekday)).copied().unwrap_or("a day");
    let when = format!("it arrived at {:02}:{:02} on {name}", minute / 60, minute % 60);
    if !free_day && !odd_hour {
        return nothing(format!("{when}, within working hours"), &["Arrived"]);
    }
    let (low, high) = charged(rule.rate, rule.per, i128::from(volume));
    Due { low, high, why: format!("{when}, outside of working hours"), events: &["Arrived"] }
}

/// The charge for a truck that stood too long, and which tickets of its order were at the site before it.
fn waiting(trip: &Trip<'_>, rule: Waiting, volume: u32, trips: &[Trip<'_>]) -> Told {
    let ticket = &trip.each.ticket;
    let (Some(arrived), Some(done)) = (ticket.arrived, ticket.discharged) else {
        return Err("no record says when the truck arrived".to_owned());
    };
    let stood = i128::from(done.0) - i128::from(arrived.0);
    // Ten-thousandths of a minute, for the load or for each thousandth of a cubic yard.
    let free = (rule.free * MINUTE / 10_000).max(rule.free_per_yard * i128::from(volume) * MINUTE / 10_000_000);
    let events: &'static [&'static str] = &["Arrived", "Discharged"];
    let took = format!("it was unloaded {} minutes after it arrived, and {} are free", minutes(stood), minutes(free));
    if stood <= free {
        return Ok(nothing(took, events));
    }
    let (least, most) = between(stood - free, MINUTE);
    let cents = if rule.per == Per::Hour { 6000 } else { 100 };
    let (low, high) = (between(least * rule.rate, cents).0, between(most * rule.rate, cents).1);
    let unit = if rule.per == Per::Hour { "an hour" } else { "a minute" };
    let ahead: Vec<_> = trips
        .iter()
        .map(|other| &other.each.ticket)
        .filter(|other| other.order == ticket.order && other.ticket != ticket.ticket)
        .filter(|other| other.arrived.is_some_and(|at| at < arrived) && other.discharged.is_some_and(|at| at > arrived))
        .map(|other| other.ticket.to_string())
        .collect();
    let mut why = format!("{took}; the rest costs ${} {unit}", price(rule.rate));
    if !ahead.is_empty() {
        why.push_str(&format!(
            ". When it arrived, {} of the same order still stood there, so the producer may have sent it too early",
            ahead.join(" and ")
        ));
    }
    Ok(Due { low, high, why, events })
}

/// The charge for leftover concrete. Its volume follows from its share of the load's mass, so it is only known to the
/// quarter of a cubic yard on either side.
fn returned(trip: &Trip<'_>, rule: Returned) -> Told {
    let ticket = &trip.each.ticket;
    let Some(back) = &ticket.returned else {
        return Ok(nothing("nothing came back".to_owned(), &["Discharged"]));
    };
    let events: &'static [&'static str] = &["Ticketed", "Discharged", "Returned"];
    if back.reason != ReturnReason::Leftover {
        return Ok(nothing(format!("what came back was no leftover but {}", reason(back.reason)), events));
    }
    if ticket.volume.unit != VolumeUnit::Yd3 {
        return Err("the ticket states cubic metres, and contracts here count cubic yards".to_owned());
    }
    // To the thousandth first, so that a microgram does not move it by a quarter. Water that was added after the ticket
    // was printed can't make it more than the whole load.
    let stated = i128::from(ticket.volume.thousandths);
    let share = back.mass_ug.saturating_mul(2 * stated);
    let whole = ticket.mass_ug.max(1);
    let thousandths = (share.saturating_add(whole) / whole.saturating_mul(2)).min(stated);
    let (least, most) = between(thousandths, QUARTER);
    let (least, most) = (least * QUARTER, most * QUARTER);
    let from = i128::from(rule.from);
    let low = if least >= from && least > 0 { charged(rule.rate, rule.per, least).0 } else { 0 };
    let high = if most >= from { charged(rule.rate, rule.per, most).1 } else { 0 };
    let size = if least == most {
        format!("{} yd3", trimmed(least, 3))
    } else {
        format!("{} to {} yd3", trimmed(least, 3), trimmed(most, 3))
    };
    let unit = if rule.per == Per::Yard { "each" } else { "a load" };
    let why = format!("{size} came back as leftover, and the charge is ${} {unit}", price(rule.rate));
    Ok(Due { low, high, why, events })
}

fn reason(which: ReturnReason) -> &'static str {
    RETURN_REASONS.iter().find(|(_, each)| *each == which).map_or("unknown", |(name, _)| name)
}

fn short_load(rule: &ShortLoad, volume: u64) -> Told {
    let events: &'static [&'static str] = &["Discharged"];
    let what = if rule.per == Per::Order { "the order" } else { "the load" };
    let size = trimmed(i128::from(volume), 3);
    let below = u64::from(rule.below);
    if volume >= below {
        let why = format!("{what} came to {size} yd3, and only less than {} costs more", yards(rule.below));
        return Ok(nothing(why, events));
    }
    if let Some(rate) = rule.missing {
        let missing = i128::from(below - volume);
        let (low, high) = between(rate * missing, 100_000);
        let why = format!(
            "{what} came to {size} yd3, {} less than {}, at ${} each",
            trimmed(missing, 3),
            yards(rule.below),
            price(rate)
        );
        return Ok(Due { low, high, why, events });
    }
    let step = rule.steps.iter().find(|(up_to, _)| volume <= u64::from(*up_to));
    let Some((up_to, cents)) = step else {
        return Err(format!("{what} came to {size} yd3, and the contract's steps end below that"));
    };
    let why = format!("{what} came to {size} yd3, and up to {} yd3 cost ${} more", yards(*up_to), dollars(*cents));
    Ok(Due { low: *cents, high: *cents, why, events })
}

/// Everything that is counted for one delivered ticket.
fn dues<'a>(
    trip: &Trip<'_>,
    volume: u32,
    billing: &Billing,
    contract: &'a Contract,
    trips: &[Trip<'_>],
) -> Result<Vec<(&'a str, Told)>> {
    let mut all = vec![(CONCRETE, concrete(trip, contract, volume))];
    if let Some(rule) = contract.short_load.as_ref().filter(|rule| rule.per != Per::Order) {
        all.push((SHORT_LOAD, short_load(rule, u64::from(volume))));
    }
    if let Some(rule) = contract.waiting {
        all.push((WAITING, waiting(trip, rule, volume, trips)));
    }
    if let Some(rule) = contract.winter {
        all.push((WINTER, Ok(winter(trip, rule, volume))));
    }
    if let Some(rule) = contract.after_hours {
        let arrived = trip.each.ticket.arrived.map(|at| billing.local(at)).transpose()?;
        let due = arrived.map(|arrived| after_hours(arrived, rule, volume));
        all.push((AFTER_HOURS, due.ok_or_else(|| "no record says when the truck arrived".to_owned())));
    }
    if let Some(rule) = contract.returned {
        all.push((RETURNED, returned(trip, rule)));
    }
    for (charge, cents) in &contract.each_load {
        let why = format!("each delivered load costs ${} for {charge}", dollars(*cents));
        all.push((charge.as_str(), Ok(Due { low: *cents, high: *cents, why, events: &["Discharged"] })));
    }
    Ok(all)
}

/// What a line charges, in words, and what its own numbers give when they disagree.
fn told(line: &Line) -> String {
    let (invoice, number) = (&line.invoice, line.number);
    let product = format!("{} x ${}", trimmed(line.quantity, 4), price(line.each));
    // Hundred-millionths of a dollar.
    let exact = line.quantity * line.each;
    if (exact - line.cents * 1_000_000).abs() < 1_000_000 {
        format!("{invoice} line {number} charges {product} = ${}", dollars(line.cents))
    } else {
        let gives = dollars(exact / 1_000_000);
        format!("{invoice} line {number} charges ${}, though {product} is ${gives}", dollars(line.cents))
    }
}

fn billed(lines: &[&Line]) -> i128 {
    lines.iter().map(|line| line.cents).sum()
}

fn all_told(lines: &[&Line], settled: &[&Credit]) -> String {
    let mut parts: Vec<_> = lines.iter().map(|line| told(line)).collect();
    if parts.is_empty() {
        parts.push("no line charges it".to_owned());
    }
    parts.extend(settled.iter().map(|credit| format!("{} gives back ${}", credit.name, dollars(credit.cents))));
    parts.join(", ")
}

/// The books of one call.
pub(crate) struct Desk<'a> {
    billing: &'a Billing,
    pub(crate) trips: Vec<Trip<'a>>,
    by_ticket: BTreeMap<TicketId, usize>,
    /// The trips of each order under each contract.
    orders: BTreeMap<(usize, OrderId), Vec<usize>>,
    items: Vec<Item>,
    conceded: Vec<Conceded>,
    unsettled: Vec<Unsettled>,
}

impl<'a> Desk<'a> {
    pub(crate) fn new(book: &'a LoadBook, billing: &'a Billing, all: &'a [Projected]) -> Result<Self> {
        let records: BTreeMap<_, _> = book.loads.iter().map(|record| (record.load, record)).collect();
        let mut desk = Self {
            billing,
            trips: Vec::new(),
            by_ticket: BTreeMap::new(),
            orders: BTreeMap::new(),
            items: Vec::new(),
            conceded: Vec::new(),
            unsettled: Vec::new(),
        };
        let mut twice = BTreeSet::new();
        for (place, each) in all.iter().enumerate() {
            let ticket = &each.ticket;
            let load = ticket.genealogy.last().ok_or_else(|| bad("a ticket names its load"))?;
            let mut later =
                all[place + 1..].iter().take_while(|next| next.ticket.genealogy == ticket.genealogy).peekable();
            let replaced = later.peek().is_some();
            // A ticket that was printed again counts as it was printed last, unless its trip was over by then.
            if later.any(|next| next.ticket.ticket == ticket.ticket) {
                if ticket.received.is_none() && ticket.rejected.is_none() && ticket.returned.is_none() {
                    continue;
                }
                twice.insert(ticket.ticket);
            }
            let (day, _) = billing.local(ticket.issued)?;
            let covers = |contract: &Contract| {
                contract.from <= day && day < contract.until && contract.orders.contains(&ticket.order)
            };
            let found: Vec<_> = (0..billing.contracts.len()).filter(|at| covers(&billing.contracts[*at])).collect();
            if found.len() > 1 {
                let day = written(day);
                return Err(bad(format!("two contracts cover {} on {day}", ticket.order)));
            }
            let contract = found.first().copied();
            let at = desk.trips.len();
            desk.by_ticket.insert(ticket.ticket, at);
            if let Some(contract) = contract {
                desk.orders.entry((contract, ticket.order)).or_default().push(at);
            }
            let record = records[load];
            let end = if twice.contains(&ticket.ticket) { End::Open(TWO_TRIPS) } else { end(each, record, replaced) };
            desk.trips.push(Trip { each, record, end, contract, day });
        }
        Ok(desk)
    }

    /// What is due for every ticket and order that can be checked.
    pub(crate) fn accounts(&self) -> Result<Accounts<'a>> {
        let billing = self.billing;
        let mut accounts = Accounts::new();
        for trip in &self.trips {
            let (Some(contract), End::Delivered(volume)) = (trip.contract, &trip.end) else { continue };
            for (charge, due) in dues(trip, *volume, billing, &billing.contracts[contract], &self.trips)? {
                accounts.entry((Group::Ticket(trip.ticket()), charge)).or_default().due = Some(due);
            }
        }
        for (contract, order) in self.orders.keys() {
            let rule = billing.contracts[*contract].short_load.as_ref().filter(|rule| rule.per == Per::Order);
            let Some(rule) = rule else { continue };
            // The order's size is that of all its loads, also of those that came outside of this contract.
            let (mut volume, mut open, mut inside, mut outside) = (0, None, false, false);
            for trip in self.trips.iter().filter(|trip| trip.each.ticket.order == *order) {
                match trip.end {
                    End::Delivered(more) => volume += u64::from(more),
                    End::Open(_) => open = open.or(Some(trip.ticket())),
                    End::NotTaken(_) => continue,
                }
                if trip.contract == Some(*contract) { inside = true } else { outside = true }
            }
            if !inside {
                continue;
            }
            let due = if volume >= u64::from(rule.below) {
                short_load(rule, volume)
            } else if let Some(ticket) = open {
                Err(format!("the size of {order} is not known, because {ticket} is open"))
            } else if outside {
                Err(format!("{order} was a small one, and not all of its loads came under this contract"))
            } else {
                short_load(rule, volume)
            };
            accounts.entry((Group::Order(*contract, *order), SHORT_LOAD)).or_default().due = Some(due);
        }
        Ok(accounts)
    }

    fn item(&self, kind: Kind, cents: i128, at: Option<usize>, why: String) -> Item {
        let trip = at.map(|at| &self.trips[at]);
        let contract = trip.and_then(|trip| trip.contract);
        Item {
            kind,
            cents: Some(cents),
            charge: None,
            contract: contract.map(|at| self.billing.contracts[at].name.clone()),
            order: trip.map(|trip| trip.each.ticket.order),
            plant: trip.map(|trip| trip.each.ticket.plant),
            tickets: trip.map(Trip::ticket).into_iter().collect(),
            due: None,
            billed: 0,
            why,
            events: Vec::new(),
            lines: Vec::new(),
            credits: Vec::new(),
        }
    }

    fn unsettled(&mut self, at: usize, charge: Option<&str>, billed: i128, why: String) {
        let trip = &self.trips[at];
        let (load, ticket) = (trip.record.load, Some(trip.ticket()));
        self.unsettled.push(Unsettled { load, ticket, charge: charge.map(str::to_owned), billed, why });
    }

    /// Puts every invoice line where it counts.
    fn post_lines(&mut self, accounts: &mut Accounts<'a>) {
        let billing = self.billing;
        let mut loose: BTreeMap<usize, i128> = BTreeMap::new();
        for line in &billing.lines {
            let Some(at) = self.by_ticket.get(&line.ticket).copied() else {
                let why = format!("no load has {}, and {}", line.ticket, told(line));
                let mut item = self.item(Kind::NoSuchTicket, line.cents, None, why);
                item.tickets.push(line.ticket);
                item.charge = Some(line.charge.clone());
                item.billed = line.cents;
                item.lines.push((line.invoice.clone(), line.number));
                self.items.push(item);
                continue;
            };
            match self.trips[at].group(billing, &line.charge) {
                Some(group) => accounts.entry((group, line.charge.as_str())).or_default().lines.push(line),
                None => *loose.entry(at).or_default() += line.cents,
            }
        }
        for at in 0..self.trips.len() {
            let trip = &self.trips[at];
            let why = match (&trip.end, trip.contract) {
                (End::Open(why), _) => (*why).to_owned(),
                (End::Delivered(_) | End::NotTaken(_), None) => {
                    format!("no contract covers {} on {}", trip.each.ticket.order, written(trip.day))
                }
                _ => continue,
            };
            self.unsettled(at, None, loose.get(&at).copied().unwrap_or(0), why);
        }
    }

    /// Judges every credit: it takes back a wrong charge, was given for a reason that holds, or needs an answer.
    fn post_credits(&mut self, accounts: &mut Accounts<'a>) {
        let billing = self.billing;
        for credit in &billing.credits {
            let at = self.by_ticket.get(&credit.ticket).copied();
            let ask = |desk: &mut Self, kind, why: String| {
                let mut item = desk.item(kind, credit.cents, at, why);
                item.tickets = vec![credit.ticket];
                item.charge = Some(credit.charge.clone());
                item.credits.push(credit.name.clone());
                desk.items.push(item);
            };
            let (name, given) = (&credit.name, dollars(credit.cents));
            let Some(place) = at else {
                let why = format!("no load has {}, and {name} gives back ${given}", credit.ticket);
                ask(self, Kind::CreditNotBorneOut, why);
                continue;
            };
            // Mostly one trip; two where the load kept its ticket's number.
            let own: Vec<_> =
                self.trips.iter().map(|trip| trip.each).filter(|each| each.ticket.ticket == credit.ticket).collect();
            let mut checks = own.iter().flat_map(|each| [&each.at_start, &each.at_end]).flatten();
            let late = checks.any(|checked| checked.as_ref().is_err_and(past_limit));
            let refused = own.iter().any(|each| each.ticket.rejected.is_some());
            let against = match credit.cause {
                None => {
                    ask(self, Kind::CreditWithoutCause, format!("{name} gives back ${given} and does not say why"));
                    continue;
                }
                Some(Cause::Late) if !late => Some("its ticket's discharge limit was kept, or nobody could check it"),
                Some(Cause::Rejected) if !refused => Some("the site did not refuse the load"),
                Some(_) => None,
            };
            if let Some(against) = against {
                ask(self, Kind::CreditNotBorneOut, format!("{name} gives back ${given}, but {against}"));
                continue;
            }
            let cause = match credit.cause {
                Some(Cause::Goodwill) => Some("goodwill"),
                Some(Cause::Late) => Some("late"),
                _ => None,
            };
            if let Some(cause) = cause {
                self.conceded.push(Conceded {
                    credit: credit.name.clone(),
                    ticket: credit.ticket,
                    charge: credit.charge.clone(),
                    cents: credit.cents,
                    cause,
                });
                continue;
            }
            let Some(group) = self.trips[place].group(billing, &credit.charge) else {
                let why = format!("{name} gives back ${given}, and nothing says what was due");
                let same = |line: &&Line| line.ticket == credit.ticket && line.charge == credit.charge;
                let charged = billing.lines.iter().filter(same).map(|line| line.cents).sum();
                self.unsettled(place, Some(&credit.charge), charged, why);
                continue;
            };
            let account = accounts.entry((group, credit.charge.as_str())).or_default();
            let most = match &account.due {
                None => Some(0),
                Some(Ok(due)) => Some(due.high),
                Some(Err(_)) => None,
            };
            if credit.cause == Some(Cause::OverBilled) && most.is_some_and(|most| billed(&account.lines) <= most) {
                let why = format!("{name} gives back ${given}, but the invoices charge no more than was due");
                ask(self, Kind::CreditNotBorneOut, why);
                continue;
            }
            account.settled.push(credit);
        }
    }

    /// Holds one account's lines and credits against what was due.
    fn judge(&mut self, group: Group, charge: &str, account: &Account<'_>) {
        let places = match group {
            Group::Ticket(ticket) => vec![self.by_ticket[&ticket]],
            Group::Order(contract, order) => self.orders[&(contract, order)].clone(),
        };
        let billed = billed(&account.lines);
        let net = billed - account.settled.iter().map(|credit| credit.cents).sum::<i128>();
        let first = &self.trips[places[0]];
        let none;
        let due = match &account.due {
            Some(Err(why)) => {
                let why = why.clone();
                return self.unsettled(places[0], Some(charge), billed, why);
            }
            Some(Ok(due)) => due,
            None => {
                let why = match first.end {
                    End::NotTaken(why) => why.to_owned(),
                    _ => format!("the contract has no charge named {charge:?}"),
                };
                none = nothing(why, &["Ticketed", "Rejected", "Returned"]);
                &none
            }
        };
        let (kind, cents) = if net < due.low {
            let kind = if billed >= due.low {
                Kind::CreditTooLarge
            } else if account.lines.is_empty() {
                Kind::ChargeMissing
            } else {
                Kind::BilledShort
            };
            (kind, due.low - net)
        } else if net > due.high {
            (if due.high == 0 { Kind::NotDue } else { Kind::BilledOver }, net - due.high)
        } else {
            return;
        };
        let why = format!("{}; {}", due.why, all_told(&account.lines, &account.settled));
        let mut item = self.item(kind, cents, Some(places[0]), why);
        item.charge = Some(charge.to_owned());
        item.tickets = places.iter().map(|at| self.trips[*at].ticket()).collect();
        item.due = Some((due.low, due.high));
        item.billed = billed;
        item.events = places.iter().flat_map(|at| self.trips[*at].seen(due.events)).collect();
        item.lines = account.lines.iter().map(|line| (line.invoice.clone(), line.number)).collect();
        item.credits = account.settled.iter().map(|credit| credit.name.clone()).collect();
        self.items.push(item);
    }

    /// One item for a delivered ticket that no invoice names, with everything that was due for it.
    fn forgotten(&mut self, at: usize, dues: &[(&str, &Due)]) {
        let owed: Vec<_> = dues.iter().filter(|(_, due)| due.high > 0).collect();
        if owed.is_empty() {
            return;
        }
        let (low, high) = owed.iter().fold((0, 0), |sum, (_, due)| (sum.0 + due.low, sum.1 + due.high));
        let parts: Vec<_> = owed.iter().map(|(charge, due)| format!("{charge} ${}", dollars(due.low))).collect();
        let why = format!("no invoice names the ticket, and at least this was due: {}", parts.join(", "));
        let mut item = self.item(Kind::TicketNotBilled, low, Some(at), why);
        item.due = Some((low, high));
        item.events = self.trips[at].seen(&["Ticketed", "Arrived", "Discharged", "Returned"]);
        self.items.push(item);
    }

    fn judge_all(&mut self, accounts: &Accounts<'a>) {
        let named: BTreeSet<TicketId> = self.billing.lines.iter().map(|line| line.ticket).collect();
        let credited: BTreeSet<TicketId> = self.billing.credits.iter().map(|credit| credit.ticket).collect();
        let mut dues: BTreeMap<usize, Vec<(&str, &Due)>> = BTreeMap::new();
        for ((group, charge), account) in accounts {
            if let (Group::Ticket(ticket), Some(Ok(due))) = (group, &account.due)
                && !named.contains(ticket)
                && !credited.contains(ticket)
            {
                dues.entry(self.by_ticket[ticket]).or_default().push((*charge, due));
            } else {
                self.judge(*group, charge, account);
            }
        }
        for (at, dues) in dues {
            self.forgotten(at, &dues);
        }
        for at in 0..self.trips.len() {
            let trip = &self.trips[at];
            if trip.each.ticket.returned.as_ref().is_some_and(|back| back.reason == ReturnReason::Uncoded) {
                let events = trip.seen(&["Returned"]);
                let mut item = self.item(
                    Kind::ReturnWithoutReason,
                    0,
                    Some(at),
                    "concrete came back, and the record gives no reason, so nobody can be charged for it".to_owned(),
                );
                (item.cents, item.events) = (None, events);
                self.items.push(item);
            }
        }
    }

    /// Concrete that was batched and never got a ticket.
    fn without_ticket(&mut self, book: &LoadBook, without: &[LoadId]) {
        let is_part = |load: LoadId| {
            let mut events = book.loads.iter().flat_map(|record| &record.events);
            events.any(|stamped| match &stamped.event {
                LoadEvent::Split { children } => children.iter().any(|(child, _)| *child == load),
                _ => false,
            })
        };
        for record in book.loads.iter().filter(|record| without.contains(&record.load)) {
            let any = |name: &str| record.events.iter().any(|stamped| stamped.event.name() == name);
            // The tickets of a divided load are those of its parts.
            if any("Split") || !any("Batched") && !is_part(record.load) {
                continue;
            }
            let back = record.events.iter().find_map(|stamped| match &stamped.event {
                LoadEvent::Returned { reason: why, .. } => Some(format!(", and it came back as {}", reason(*why))),
                _ => None,
            });
            let why = format!("concrete was batched and no ticket was printed{}", back.unwrap_or_default());
            self.unsettled.push(Unsettled { load: record.load, ticket: None, charge: None, billed: 0, why });
        }
    }

    fn report(mut self) -> Report {
        // In the order of the loads, and what belongs to none of them last.
        let place = |ticket: Option<&TicketId>| {
            ticket.and_then(|ticket| self.by_ticket.get(ticket)).copied().unwrap_or(usize::MAX)
        };
        self.items.sort_by_key(|item| place(item.tickets.first()));
        self.unsettled.sort_by_key(|each| place(each.ticket.as_ref()));
        let mut report = Report {
            tickets: self.by_ticket.len(),
            billed: self.billing.lines.iter().map(|line| line.cents).sum(),
            credited: self.billing.credits.iter().map(|credit| credit.cents).sum(),
            all: Sums::default(),
            contracts: self.billing.contracts.iter().map(|each| (each.name.clone(), Sums::default())).collect(),
            plants: self.trips.iter().map(|trip| (trip.each.ticket.plant, Sums::default())).collect(),
            items: self.items,
            conceded: self.conceded,
            unsettled: self.unsettled,
        };
        // Every sum counts for the whole, for its contract and for its plant.
        let mut each = |contract: Option<&String>, plant: Option<PlantId>, change: &dyn Fn(&mut Sums)| {
            change(&mut report.all);
            if let Some(name) = contract
                && let Some(sums) = report.contracts.get_mut(name)
            {
                change(sums);
            }
            if let Some(plant) = plant
                && let Some(sums) = report.plants.get_mut(&plant)
            {
                change(sums);
            }
        };
        let of = |trip: &Trip<'_>| {
            let contract = trip.contract.map(|at| &self.billing.contracts[at].name);
            (contract, Some(trip.each.ticket.plant))
        };
        for trip in &self.trips {
            if let End::Delivered(volume) = trip.end {
                let (contract, plant) = of(trip);
                each(contract, plant, &|sums| {
                    sums.delivered += 1;
                    sums.yards += u64::from(volume);
                });
            }
        }
        for item in &report.items {
            each(item.contract.as_ref(), item.plant, &|sums| sums.add(item));
        }
        for given in &report.conceded {
            let (contract, plant) = of(&self.trips[self.by_ticket[&given.ticket]]);
            each(contract, plant, &|sums| sums.conceded += given.cents);
        }
        report
    }
}

/// Holds the invoices and credits of `billing` against the loads of `book`.
///
/// # Errors
///
/// As [`project`] for a story that can't be true. Exit 8 when the two come from different kinds of world, when two
/// contracts cover an order on the same day, or when the clock has no reading for a time.
pub fn reconcile(book: &LoadBook, billing: &Billing) -> Result<Report> {
    if book.world != billing.world {
        return Err(bad("the loads and the billing come from different kinds of world"));
    }
    let all = project(book)?;
    let mut desk = Desk::new(book, billing, &all.tickets)?;
    let mut accounts = desk.accounts()?;
    desk.post_lines(&mut accounts);
    desk.post_credits(&mut accounts);
    desk.judge_all(&accounts);
    desk.without_ticket(book, &all.without);
    Ok(desk.report())
}
