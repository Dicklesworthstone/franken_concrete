//! What each batch of concrete left over when its materials, its truck and its other costs are paid (plan §22.9,
//! BD-035).
//!
//! One batch is one row, with everything that became of it: a load that is divided or goes on to a second site stays
//! the concrete that was batched once, and its truck was away once. Materials are priced by what the scale weighed. A
//! truck counts from its loading until it is back.
//!
//! Each part of a batch's cost is rounded to the cent, a half upwards, and every sum adds these cents.

use crate::billing::{Billing, decimal, rate};
use crate::decode::{WireDecodeError, parse_strict_json};
use crate::recon::{Desk, End, Group};
use crate::records::{Fields, LoadBook, LoadEvent, LoadRecord, VolumeUnit, WORLDS, World, bad};
use crate::tickets::project;
use fconc_core::ids::{CustomerId, LoadId, LotId, OrderId, TicketId, TruckId};
use fconc_core::refusal::RefusalCode;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

type Result<T> = std::result::Result<T, WireDecodeError>;

const HOUR: i128 = 3_600_000_000;
/// Micrograms that a whole number of every unit makes up: 45,359,237 tonnes.
const COMMON: i128 = 45_359_237_000_000_000_000;
/// The units of a material's price, and how many of them are [`COMMON`].
const UNITS: [(&str, i128); 4] = [
    ("short_ton", COMMON / 907_184_740_000),
    ("tonne", COMMON / 1_000_000_000_000),
    ("lb", COMMON / 453_592_370),
    ("kg", COMMON / 1_000_000_000),
];

/// The price of one material.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Material {
    /// The one lot that has this price, or else the name says which material it is for.
    pub lot: Option<LotId>,
    /// The material's name on the batch record.
    pub name: Option<String>,
    /// Ten-thousandths of a dollar.
    pub rate: i128,
    /// How many of its units are [`COMMON`].
    share: i128,
}

/// A cost with a name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cost {
    /// Its name.
    pub name: String,
    /// The one mix code that has it, or all of them.
    pub code: Option<String>,
    /// Ten-thousandths of a dollar.
    pub rate: i128,
}

/// What concrete costs its producer: a `fconc.recon.costs.v1` document.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Costs {
    /// The kind of world that it comes from.
    pub world: World,
    /// The prices of materials. Without any, the weights are left aside.
    pub materials: Vec<Material>,
    /// Ten-thousandths of a dollar for an hour of a truck with its driver.
    pub hour: i128,
    /// Microseconds that a truck needs at the plant for each batch, besides the time from its loading on.
    pub at_plant: i128,
    /// What each batch costs besides.
    pub each_batch: Vec<Cost>,
    /// What each cubic yard costs besides.
    pub each_yard: Vec<Cost>,
}

impl Costs {
    /// Reads a document.
    ///
    /// # Errors
    ///
    /// Exit 8 for another form or a number out of range, and 175 for a number that is not written exactly or a key that
    /// comes twice.
    pub fn decode_json(text: &str) -> Result<Self> {
        let value = parse_strict_json(text)?;
        let keys = ["schema", "world", "materials", "truck", "each_batch", "each_yd3"];
        let f = Fields::new(&value, "fconc.recon.costs.v1", &keys)?;
        if f.text("schema")? != "fconc.recon.costs.v1" {
            return Err(bad("\"schema\" must be fconc.recon.costs.v1"));
        }
        let materials = f.list("materials", |value| {
            let f = Fields::new(value, "a material's price", &["name", "lot_id", "usd", "per"])?;
            let (name, lot) = (f.maybe("name", Fields::text)?, f.maybe("lot_id", Fields::id)?);
            if name.is_some() == lot.is_some() {
                return Err(bad("a material's price needs either name or lot_id, and null for the other"));
            }
            Ok(Material { lot, name, rate: rate(&f, "usd")?, share: f.word("per", &UNITS)? })
        })?;
        let mut seen = BTreeSet::new();
        if materials.iter().any(|each| !seen.insert((each.lot, &each.name))) {
            return Err(bad("a material has two prices"));
        }
        let truck = Fields::new(f.get("truck")?, "truck", &["usd_per_hour", "plant_min"])?;
        let costs = Self {
            world: f.word("world", &WORLDS)?,
            hour: rate(&truck, "usd_per_hour")?,
            // A ten-thousandth of a minute has 6,000 microseconds.
            at_plant: decimal(&truck, "plant_min", 4)? * 6_000,
            each_batch: f.list("each_batch", |value| {
                let f = Fields::new(value, "a cost of each batch", &["cost", "usd"])?;
                Ok(Cost { name: f.text("cost")?, code: None, rate: rate(&f, "usd")? })
            })?,
            each_yard: f.list("each_yd3", |value| {
                let f = Fields::new(value, "a cost of each cubic yard", &["cost", "mix_code", "usd"])?;
                Ok(Cost { name: f.text("cost")?, code: f.maybe("mix_code", Fields::text)?, rate: rate(&f, "usd")? })
            })?,
            materials,
        };
        for list in [&costs.each_batch, &costs.each_yard] {
            let mut seen = BTreeSet::new();
            if let Some(twice) = list.iter().find(|each| !seen.insert((&each.name, &each.code))) {
                return Err(bad(format!("the cost {:?} is there twice", twice.name)));
            }
        }
        Ok(costs)
    }

    /// The price of what was weighed, by its lot and else by its name.
    fn price(&self, lot: LotId, name: Option<&str>) -> Option<&Material> {
        let by_lot = self.materials.iter().find(|each| each.lot == Some(lot));
        by_lot.or_else(|| self.materials.iter().find(|each| each.name.is_some() && each.name.as_deref() == name))
    }
}

/// Where the money for a batch comes from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Revenue {
    /// The invoices less the credit memos.
    Billed,
    /// The least that the contract gives for its tickets.
    Agreed,
}

/// One batch. All money is in cents.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Row {
    /// The load that was batched.
    pub load: LoadId,
    /// The orders that its tickets name.
    pub orders: Vec<OrderId>,
    /// Its tickets, and those of its parts.
    pub tickets: Vec<TicketId>,
    /// Thousandths of a cubic yard that the sites signed for.
    pub yards: u64,
    /// What it was sold for.
    pub charged: Option<i128>,
    /// What was given back.
    pub credited: i128,
    /// What its materials cost.
    pub materials: Option<i128>,
    /// Microseconds that trucks spent on it.
    pub time: Option<i128>,
    /// Those that they stood at sites.
    pub site: i128,
    /// What the trucks cost.
    pub truck: Option<i128>,
    /// What everything else cost.
    pub other: Option<i128>,
    /// What is left. None when anything is not known.
    pub left: Option<i128>,
    /// What is not known, in words.
    pub open: Vec<String>,
}

/// The sums of some batches: only of those of which everything is known. All money is in cents.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Total {
    /// Batches, with those that are left out.
    pub batches: usize,
    /// Batches of which something is not known. They are in no sum below.
    pub open: usize,
    /// Charges for a whole order that nobody can work out.
    pub open_fees: usize,
    /// Thousandths of a cubic yard.
    pub yards: u64,
    /// What they were sold for.
    pub charged: i128,
    /// What was given back.
    pub credited: i128,
    /// Materials.
    pub materials: i128,
    /// Microseconds of trucks.
    pub time: i128,
    /// Those at sites.
    pub site: i128,
    /// Trucks.
    pub truck: i128,
    /// Everything else.
    pub other: i128,
    /// What is left.
    pub left: i128,
}

impl Total {
    fn add(&mut self, row: &Row) {
        self.batches += 1;
        let (Some(charged), Some(materials), Some(time), Some(truck), Some(other), Some(left)) =
            (row.charged, row.materials, row.time, row.truck, row.other, row.left)
        else {
            self.open += 1;
            return;
        };
        self.yards += row.yards;
        self.charged += charged;
        self.credited += row.credited;
        self.materials += materials;
        self.time += time;
        self.site += row.site;
        self.truck += truck;
        self.other += other;
        self.left += left;
    }

    fn fee(&mut self, fee: Option<i128>) {
        match fee {
            Some(cents) => {
                self.charged += cents;
                self.left += cents;
            }
            None => self.open_fees += 1,
        }
    }

    /// Cents that an hour of a truck left.
    #[must_use]
    pub fn each_hour(&self) -> Option<i128> {
        each_hour(self.left, self.time)
    }

    /// Cents that a cubic yard left.
    #[must_use]
    pub fn each_yard(&self) -> Option<i128> {
        (self.yards > 0).then(|| nearest(self.left * 1000, i128::from(self.yards)))
    }

    /// The least for an hour of a truck first, and what took no hour last.
    fn against(&self, other: &Self) -> Ordering {
        match (self.time > 0, other.time > 0) {
            (true, true) => (self.left * other.time).cmp(&(other.left * self.time)),
            (here, there) => there.cmp(&here),
        }
    }
}

/// What [`margin`] found.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Margin {
    /// Everything.
    pub all: Total,
    /// Batches of which nothing was delivered, and the cents that they left.
    pub useless: (usize, i128),
    /// Batches that went to more than one order or to none, and the cents that they left. No order's sums have them.
    pub between: (usize, i128),
    /// Cents on invoices and credits for batches of which something is not known, or for tickets that no load has.
    pub not_counted: (i128, i128),
    /// The orders of each customer and their sums, the least for an hour of a truck first.
    pub customers: Vec<(Option<CustomerId>, usize, Total)>,
    /// The sums of each order, the least for an hour of a truck first.
    pub orders: Vec<(OrderId, Option<CustomerId>, Total)>,
    /// The batches, in the order of their loads.
    pub batches: Vec<Row>,
}

/// The whole number next to `n / d` for a positive `d`, a half upwards.
fn nearest(n: i128, d: i128) -> i128 {
    (2 * n + d).div_euclid(2 * d)
}

/// The cents of each hour, when there is any time.
#[must_use]
pub fn each_hour(cents: i128, time: i128) -> Option<i128> {
    (time > 0).then(|| nearest(cents * HOUR, time))
}

/// A truck's time with one batch.
#[derive(Clone, Copy, Debug)]
struct Stay {
    truck: TruckId,
    since: i128,
    until: i128,
    /// Its longest way out.
    way: i128,
    /// Whether it loaded the batch itself.
    whole: bool,
    done: bool,
}

/// Adds one load's trucks, and gives the time that they stood at sites.
fn stays(record: &LoadRecord, whole: bool, all: &mut Vec<Stay>) -> i128 {
    let mut own: Vec<Stay> = Vec::new();
    let (mut left, mut arrived, mut site) = (None, None, 0);
    for stamped in &record.events {
        let at = i128::from(stamped.reading.at.0);
        if let LoadEvent::Allocated { truck, .. } = stamped.event {
            match own.last_mut() {
                Some(last) if !last.done => last.truck = truck,
                last => {
                    let whole = whole && last.is_none();
                    own.push(Stay { truck, since: at, until: at, way: 0, whole, done: false });
                }
            }
            continue;
        }
        let Some(last) = own.last_mut() else { continue };
        match stamped.event {
            LoadEvent::Batched { .. } => last.since = at,
            LoadEvent::Departed => (left, last.done) = (Some(at), false),
            LoadEvent::Arrived => {
                last.way = last.way.max(at - left.take().unwrap_or(at));
                arrived = Some(at);
            }
            LoadEvent::Discharged { .. }
            | LoadEvent::Rejected { .. }
            | LoadEvent::Returned { .. }
            | LoadEvent::Split { .. }
                if !last.done =>
            {
                last.way = last.way.max(at - left.take().unwrap_or(at));
                site += at - arrived.take().unwrap_or(at);
                (last.until, last.done) = (at, true);
            }
            _ => {}
        }
    }
    for stay in own {
        match all.iter_mut().find(|other| other.truck == stay.truck) {
            Some(both) => {
                both.since = both.since.min(stay.since);
                both.until = both.until.max(stay.until);
                both.way = both.way.max(stay.way);
                both.whole |= stay.whole;
                both.done &= stay.done;
            }
            None => all.push(stay),
        }
    }
    site
}

/// The loads of a book by their ids.
type Records<'a> = BTreeMap<LoadId, &'a LoadRecord>;

/// A load, and the parts that it was divided into, each before its own parts.
fn family<'a>(record: &'a LoadRecord, records: &Records<'a>, all: &mut Vec<&'a LoadRecord>) {
    all.push(record);
    for stamped in &record.events {
        if let LoadEvent::Split { children } = &stamped.event {
            for (child, _) in children {
                family(records[child], records, all);
            }
        }
    }
}

/// The mix code and the size on the first ticket of a load, or on those of its parts when it was divided before it had
/// one: thousandths of a cubic yard. False when a part never got one or it counts another unit.
fn sizes<'a>(record: &'a LoadRecord, records: &Records<'a>, all: &mut Vec<(Option<&'a str>, i128)>) -> bool {
    for stamped in &record.events {
        match &stamped.event {
            LoadEvent::Ticketed { code, volume, .. } => {
                all.push((code.as_deref(), i128::from(volume.thousandths)));
                return volume.unit == VolumeUnit::Yd3;
            }
            LoadEvent::Split { children } => {
                return children.iter().all(|(child, _)| sizes(records[child], records, all));
            }
            _ => {}
        }
    }
    false
}

/// The cents that a batch's materials cost, or the first that has no price.
fn materials(family: &[&LoadRecord], costs: &Costs) -> Result<std::result::Result<i128, String>> {
    if costs.materials.is_empty() {
        return Ok(Ok(0));
    }
    let mut sum = 0_i128;
    for stamped in family.iter().flat_map(|record| &record.events) {
        let weighed: Vec<_> = match &stamped.event {
            LoadEvent::Batched { components, .. } => {
                components.iter().map(|each| (each.lot, Some(each.name.as_str()), each.mass_ug)).collect()
            }
            LoadEvent::AdmixtureAdded { lot, mass_ug, .. } => vec![(*lot, None, *mass_ug)],
            _ => continue,
        };
        for (lot, name, mass_ug) in weighed {
            let Some(price) = costs.price(lot, name) else {
                let what = name.map_or_else(|| lot.to_string(), |name| format!("{name:?} ({lot})"));
                return Ok(Err(format!("the costs have no price for {what}")));
            };
            let cost = mass_ug.checked_mul(price.rate).and_then(|cost| cost.checked_mul(price.share));
            sum = cost.and_then(|cost| sum.checked_add(cost)).filter(|sum| *sum <= i128::MAX / 4).ok_or_else(|| {
                WireDecodeError::refused(RefusalCode::QuantityOverflow, "the cost of a batch does not fit 128 bits")
            })?;
        }
    }
    Ok(Ok(nearest(sum, COMMON * 100)))
}

/// The cents for everything but materials and trucks.
fn others(record: &LoadRecord, records: &Records<'_>, costs: &Costs) -> std::result::Result<i128, String> {
    // Ten-millionths of a dollar.
    let mut sum: i128 = costs.each_batch.iter().map(|cost| cost.rate * 1000).sum();
    if !costs.each_yard.is_empty() {
        let mut all = Vec::new();
        if !sizes(record, records, &mut all) {
            return Err("no ticket says how many cubic yards were batched".to_owned());
        }
        for (code, thousandths) in all {
            let for_it = |cost: &&Cost| cost.code.is_none() || cost.code.as_deref() == code;
            sum += costs.each_yard.iter().filter(for_it).map(|cost| cost.rate * thousandths).sum::<i128>();
        }
    }
    Ok(nearest(sum, 100_000))
}

/// The time of a batch's trucks until they are back at the plant, or why nobody can tell it.
fn away(
    number: usize,
    trucks: &[Stay],
    starts: &BTreeMap<TruckId, Vec<(i128, usize)>>,
    costs: &Costs,
) -> std::result::Result<i128, String> {
    let mut time = 0;
    for stay in trucks {
        if !stay.done {
            return Err(format!("no record says when {} was done", stay.truck));
        }
        // It comes home as slowly as it went out, but it is not away any longer once it is loaded again.
        let home = stay.way + if stay.whole { costs.at_plant } else { 0 };
        let others = starts[&stay.truck].iter().filter(|(start, of)| *of != number && *start >= stay.since);
        let home = match others.map(|(start, _)| *start).min() {
            Some(next) if next < stay.until => {
                return Err(format!("{} was loaded again before it was done", stay.truck));
            }
            Some(next) => home.min(next - stay.until),
            None => home,
        };
        time += stay.until - stay.since + home;
    }
    Ok(time)
}

/// What each batch of a book left over.
///
/// # Errors
///
/// Those of [`project`], exit 8 when two contracts cover one ticket, and 172 when a cost does not fit 128 bits.
pub fn margin(book: &LoadBook, billing: &Billing, costs: &Costs, revenue: Revenue) -> Result<Margin> {
    let projection = project(book)?;
    let desk = Desk::new(book, billing, &projection.tickets)?;
    let accounts = desk.accounts()?;
    let records: Records<'_> = book.loads.iter().map(|record| (record.load, record)).collect();
    let mut buyers: BTreeMap<OrderId, BTreeSet<Option<CustomerId>>> = BTreeMap::new();
    for stamped in book.loads.iter().flat_map(|record| &record.events) {
        if let LoadEvent::Ordered { order, customer, .. } = stamped.event {
            buyers.entry(order).or_default().insert(customer);
        }
    }
    // An order that two customers made is nobody's.
    let buyer = |order: &OrderId| {
        let names = buyers.get(order).filter(|names| names.len() == 1);
        names.and_then(|names| names.first().copied().flatten())
    };

    let batched =
        |record: &&LoadRecord| record.events.iter().any(|stamped| matches!(stamped.event, LoadEvent::Batched { .. }));
    let mut batches = Vec::new();
    let mut starts: BTreeMap<TruckId, Vec<(i128, usize)>> = BTreeMap::new();
    for (number, record) in book.loads.iter().filter(batched).enumerate() {
        let (mut loads, mut trucks) = (Vec::new(), Vec::new());
        family(record, &records, &mut loads);
        let site: i128 = loads.iter().enumerate().map(|(place, load)| stays(load, place == 0, &mut trucks)).sum();
        for stay in &trucks {
            starts.entry(stay.truck).or_default().push((stay.since, number));
        }
        batches.push((loads, trucks, site));
    }

    let mut rows = Vec::new();
    for (number, (loads, trucks, site)) in batches.iter().enumerate() {
        let mut open = Vec::new();
        let (mut orders, mut tickets, mut yards) = (Vec::new(), Vec::new(), 0);
        let mut agreed = Some(0);
        for load in loads {
            for trip in desk.trips.iter().filter(|trip| trip.record.load == load.load) {
                let (order, ticket) = (trip.each.ticket.order, trip.ticket());
                if !orders.contains(&order) {
                    orders.push(order);
                }
                if !tickets.contains(&ticket) {
                    tickets.push(ticket);
                }
                match trip.end {
                    End::Delivered(volume) => yards += u64::from(volume),
                    End::NotTaken(_) => {}
                    End::Open(why) => open.push(format!("{ticket}: {why}")),
                }
                if revenue == Revenue::Agreed && matches!(trip.end, End::Delivered(_)) {
                    if trip.contract.is_none() {
                        agreed = None;
                        open.push(format!("{ticket}: no contract covers it"));
                    }
                    let own = accounts.iter().filter(|((group, _), _)| *group == Group::Ticket(ticket));
                    for ((_, charge), account) in own {
                        match &account.due {
                            Some(Ok(due)) => agreed = agreed.map(|sum: i128| sum + due.low),
                            Some(Err(why)) => {
                                agreed = None;
                                open.push(format!("{ticket}, {charge}: {why}"));
                            }
                            None => {}
                        }
                    }
                }
            }
        }
        if tickets.is_empty() {
            let last = loads[0].events.iter().rev().find_map(|stamped| match stamped.event {
                LoadEvent::Ordered { order, .. } => Some(order),
                _ => None,
            });
            orders.extend(last);
        }
        let (charged, credited) = match revenue {
            Revenue::Billed => {
                let lines = billing.lines.iter().filter(|line| tickets.contains(&line.ticket));
                let credits = billing.credits.iter().filter(|credit| tickets.contains(&credit.ticket));
                (Some(lines.map(|line| line.cents).sum()), credits.map(|credit| credit.cents).sum())
            }
            Revenue::Agreed => (agreed, 0),
        };
        let mut known = |told: std::result::Result<i128, String>| match told {
            Ok(value) => Some(value),
            Err(why) => {
                open.push(why);
                None
            }
        };
        let materials = known(materials(loads, costs)?);
        let time = known(away(number, trucks, &starts, costs));
        let other = known(others(loads[0], &records, costs));
        let truck = time.map(|time| nearest(time * costs.hour, HOUR * 100));
        let left = match (charged, materials, truck, other) {
            (Some(charged), Some(materials), Some(truck), Some(other)) if open.is_empty() => {
                Some(charged - credited - materials - truck - other)
            }
            _ => None,
        };
        let load = loads[0].load;
        rows.push(Row {
            load,
            orders,
            tickets,
            yards,
            charged,
            credited,
            materials,
            time,
            site: *site,
            truck,
            other,
            left,
            open,
        });
    }

    // What a contract charges for a small order belongs to no batch.
    let mut fees: BTreeMap<OrderId, Vec<Option<i128>>> = BTreeMap::new();
    if revenue == Revenue::Agreed {
        for ((group, _), account) in &accounts {
            if let (Group::Order(_, order), Some(due)) = (group, &account.due) {
                fees.entry(*order).or_default().push(due.as_ref().ok().map(|due| due.low));
            }
        }
    }
    let (mut all, mut useless, mut between) = (Total::default(), (0, 0), (0, 0));
    let mut by_order: BTreeMap<OrderId, Total> = BTreeMap::new();
    for row in &rows {
        all.add(row);
        if let (0, Some(left)) = (row.yards, row.left) {
            useless = (useless.0 + 1, useless.1 + left);
        }
        match row.orders[..] {
            [order] => by_order.entry(order).or_default().add(row),
            _ => between = (between.0 + 1, between.1 + row.left.unwrap_or(0)),
        }
    }
    let mut by_buyer: BTreeMap<Option<CustomerId>, (usize, Total)> = BTreeMap::new();
    for row in &rows {
        if let [order] = row.orders[..] {
            by_buyer.entry(buyer(&order)).or_default().1.add(row);
        }
    }
    for order in by_order.keys() {
        by_buyer.entry(buyer(order)).or_default().0 += 1;
    }
    for (order, own) in fees {
        for fee in own {
            all.fee(fee);
            if let Some(total) = by_order.get_mut(&order) {
                total.fee(fee);
                by_buyer.entry(buyer(&order)).or_default().1.fee(fee);
            } else {
                between.1 += fee.unwrap_or(0);
            }
        }
    }
    let mut orders: Vec<_> = by_order.into_iter().map(|(order, total)| (order, buyer(&order), total)).collect();
    orders.sort_by(|a, b| a.2.against(&b.2).then_with(|| a.0.to_string().cmp(&b.0.to_string())));
    let mut customers: Vec<_> = by_buyer.into_iter().map(|(buyer, (count, total))| (buyer, count, total)).collect();
    let name = |buyer: Option<CustomerId>| (buyer.is_none(), buyer.map(|buyer| buyer.to_string()));
    customers.sort_by(|a, b| a.2.against(&b.2).then_with(|| name(a.0).cmp(&name(b.0))));

    let counted: BTreeSet<TicketId> =
        rows.iter().filter(|row| row.left.is_some()).flat_map(|row| row.tickets.iter().copied()).collect();
    let lines = billing.lines.iter().filter(|line| !counted.contains(&line.ticket)).map(|line| line.cents);
    let credits = billing.credits.iter().filter(|credit| !counted.contains(&credit.ticket)).map(|credit| credit.cents);
    let not_counted = (lines.sum(), credits.sum());
    Ok(Margin { all, useless, between, not_counted, customers, orders, batches: rows })
}
