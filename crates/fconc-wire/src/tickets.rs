//! Delivery tickets, computed from what happened to each load (`FMT-TICKET-1`; plan §9.3 and §9.5).
//!
//! [`project`] walks a [`LoadBook`] and gives every ticket that was printed. A second ticket for a load is a new
//! revision, and it names the digest of the one before. Neither a new ticket nor a split makes concrete younger: the
//! age runs from the batch's first contact of water and cement, through every part and every later order. What was added
//! before a split is shared among the parts by their masses.
//!
//! The walk refuses a story that can't be true: events out of order, more concrete returned than the truck held, or
//! parts that don't add up to the load. A late discharge is not refused. It happened, and the answer says so.

use crate::Json;
use crate::decode::{WireDecodeError, parse_strict_json};
use crate::records::{
    ADDED, Fields, FreshProperty, LoadBook, LoadEvent, LoadRecord, MixDesign, RETURN_REASONS, RejectReason,
    ReturnDisposition, Stamped, StatedTerm, TicketVolume, WORLDS, World, added, bad, id, meant, num, or_null,
    read_tested, tested, word,
};
use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::conduct::{
    AnchorEvent, CheckStage, ClockAnchor, ConductError, DischargeCheck, DischargeTerm, LoadClock, LoadReading,
    check_sim_discharge,
};
use fconc_core::ids::{
    BatchId, CustomerId, DriverId, LoadId, LotId, MixVersionId, OrderId, PlantId, ProjectId, SampleId, TicketId,
    TruckId,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::ReturnReason;
use fconc_core::time::ConcreteTime;
use std::collections::{BTreeMap, BTreeSet};

type Result<T> = std::result::Result<T, WireDecodeError>;

/// Water or an admixture that was added after batching.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Addition {
    /// The lot, for an admixture.
    pub lot: Option<LotId>,
    /// Micrograms.
    pub mass_ug: i128,
    /// When.
    pub at: ConcreteTime,
    /// Who asked for it, if known.
    pub by: Option<String>,
    /// Their initials, if they signed.
    pub initials: Option<String>,
}

/// A test of the fresh concrete.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SiteTest {
    /// When.
    pub at: ConcreteTime,
    /// What was tested.
    pub property: FreshProperty,
    /// The value, in the property's own unit.
    pub value: i128,
    /// The sample, if it has an id.
    pub sample: Option<SampleId>,
}

/// Concrete that was not placed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unplaced {
    /// Micrograms.
    pub mass_ug: i128,
    /// Why.
    pub reason: ReturnReason,
    /// What became of it.
    pub disposition: ReturnDisposition,
}

/// One revision of a delivery ticket, with everything that is known up to the next one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeliveryTicket {
    /// The kind of world.
    pub world: World,
    /// The ticket.
    pub ticket: TicketId,
    /// The revision, counted from 1 through all tickets of the load.
    pub rev: u16,
    /// The digest of the revision before.
    pub supersedes: Option<ContentHash>,
    /// The load, after the loads that it was split from, oldest first.
    pub genealogy: Vec<LoadId>,
    /// The order.
    pub order: OrderId,
    /// The order's revision.
    pub order_rev: u16,
    /// Who ordered, if known.
    pub customer: Option<CustomerId>,
    /// What for, if known.
    pub project: Option<ProjectId>,
    /// The plant.
    pub plant: PlantId,
    /// The truck.
    pub truck: TruckId,
    /// The driver.
    pub driver: DriverId,
    /// The batch that the concrete came from.
    pub batch: BatchId,
    /// The mix design.
    pub mix: MixVersionId,
    /// The producer's code for it, if printed.
    pub code: Option<String>,
    /// The volume that the ticket states.
    pub volume: TicketVolume,
    /// Micrograms on the truck when the ticket was printed.
    pub mass_ug: i128,
    /// When water first met cement.
    pub first_contact: ConcreteTime,
    /// When the ticket was printed.
    pub issued: ConcreteTime,
    /// When the truck left the plant.
    pub left: Option<ConcreteTime>,
    /// When it reached the site.
    pub arrived: Option<ConcreteTime>,
    /// When discharge began.
    pub pour_started: Option<ConcreteTime>,
    /// When it ended.
    pub discharged: Option<ConcreteTime>,
    /// The volume that the site signed for.
    pub received: Option<TicketVolume>,
    /// The drum's turns since first contact, at the last reading.
    pub revolutions: Option<u32>,
    /// How long the load may be discharged.
    pub discharge: StatedTerm,
    /// Water added after batching.
    pub water: Vec<Addition>,
    /// Admixtures added after batching.
    pub admixtures: Vec<Addition>,
    /// Tests of the fresh concrete.
    pub tests: Vec<SiteTest>,
    /// Why the site did not take the load, if it did not.
    pub rejected: Option<RejectReason>,
    /// The concrete that was not placed, if there was any.
    pub returned: Option<Unplaced>,
    /// The number of an electronic ticket, if there is one.
    pub e_ticket_ref: Option<String>,
    /// The digest of the load's events up to the next revision, as `FMT-LOADEV-1` writes them.
    pub source_digest: ContentHash,
}

const KEYS: [&str; 34] = [
    "schema",
    "world",
    "ticket_id",
    "rev",
    "supersedes",
    "load_genealogy",
    "order_id",
    "order_rev",
    "customer_id",
    "project_id",
    "plant_id",
    "truck_id",
    "driver_id",
    "batch_id",
    "mix_version_id",
    "mix_code",
    "quantity",
    "mass_ug",
    "batch_time_us",
    "issued_us",
    "leave_plant_us",
    "arrive_site_us",
    "discharge_start_us",
    "discharge_end_us",
    "received",
    "drum_revolutions",
    "discharge_limit",
    "water_added",
    "admixture_added",
    "site_tests",
    "rejected",
    "returned",
    "e_ticket_ref",
    "source_digest",
];

impl Addition {
    fn json(&self) -> Json {
        let mut pairs = vec![("at_us", num(self.at.0))];
        pairs.extend(added(self.lot, self.mass_ug, self.by.as_ref(), self.initials.as_ref()));
        Json::obj(pairs)
    }

    fn read(value: &Json, admixture: bool) -> Result<Self> {
        let keys = [&["at_us"][..], &ADDED[usize::from(!admixture)..]].concat();
        let f = Fields::new(value, "an addition", &keys)?;
        Ok(Self {
            lot: if admixture { Some(f.id("lot_id")?) } else { None },
            mass_ug: f.mass("mass_ug")?,
            at: f.time("at_us")?,
            by: f.maybe("requested_by", Fields::text)?,
            initials: f.maybe("initials", Fields::text)?,
        })
    }
}

impl DeliveryTicket {
    /// The ticket as `FMT-TICKET-1`, in its one canonical form.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let time = |time: Option<ConcreteTime>| or_null(time.map(|time| time.0));
        let additions = |list: &[Addition]| Json::Arr(list.iter().map(Addition::json).collect());
        let test = |test: &SiteTest| {
            let mut pairs = vec![("at_us", num(test.at.0))];
            pairs.extend(tested(test.property, test.value, test.sample));
            Json::obj(pairs)
        };
        let unplaced = |returned: &Unplaced| {
            Json::obj(vec![
                ("mass_ug", num(returned.mass_ug)),
                ("reason_code", word(&RETURN_REASONS, &returned.reason)),
                ("disposition", returned.disposition.json()),
            ])
        };
        Json::obj(vec![
            ("schema", Json::str("FMT-TICKET-1")),
            ("world", word(&WORLDS, &self.world)),
            ("ticket_id", num(self.ticket)),
            ("rev", num(self.rev)),
            ("supersedes", or_null(self.supersedes.map(|digest| digest.to_hex()))),
            ("load_genealogy", Json::Arr(self.genealogy.iter().map(num).collect())),
            ("order_id", num(self.order)),
            ("order_rev", num(self.order_rev)),
            ("customer_id", or_null(self.customer)),
            ("project_id", or_null(self.project)),
            ("plant_id", num(self.plant)),
            ("truck_id", num(self.truck)),
            ("driver_id", num(self.driver)),
            ("batch_id", num(self.batch)),
            ("mix_version_id", Json::Str(self.mix.digest().to_hex())),
            ("mix_code", or_null(self.code.as_ref())),
            ("quantity", self.volume.json()),
            ("mass_ug", num(self.mass_ug)),
            ("batch_time_us", num(self.first_contact.0)),
            ("issued_us", num(self.issued.0)),
            ("leave_plant_us", time(self.left)),
            ("arrive_site_us", time(self.arrived)),
            ("discharge_start_us", time(self.pour_started)),
            ("discharge_end_us", time(self.discharged)),
            ("received", self.received.map_or(Json::Null, TicketVolume::json)),
            ("drum_revolutions", or_null(self.revolutions)),
            ("discharge_limit", self.discharge.json()),
            ("water_added", additions(&self.water)),
            ("admixture_added", additions(&self.admixtures)),
            ("site_tests", Json::Arr(self.tests.iter().map(test).collect())),
            ("rejected", self.rejected.as_ref().map_or(Json::Null, RejectReason::json)),
            ("returned", self.returned.as_ref().map_or(Json::Null, unplaced)),
            ("e_ticket_ref", or_null(self.e_ticket_ref.as_ref())),
            ("source_digest", Json::Str(self.source_digest.to_hex())),
        ])
    }

    /// The digest of the canonical form, which the next revision names.
    #[must_use]
    pub fn digest(&self) -> ContentHash {
        hash_bytes(self.to_json().encode().as_bytes())
    }

    /// Reads a ticket.
    ///
    /// # Errors
    ///
    /// Exit 8 for another form, or times that run backwards. 102 without a discharge term, 175 or 172 for a number, and
    /// 229 without a mix version.
    pub fn decode_json(text: &str) -> Result<Self> {
        let value = parse_strict_json(text)?;
        let f = Fields::new(&value, "FMT-TICKET-1", &KEYS)?;
        if f.text("schema")? != "FMT-TICKET-1" {
            return Err(bad("\"schema\" must be FMT-TICKET-1"));
        }
        let Some(mix) = f.maybe("mix_version_id", Fields::hash)? else {
            return Err(WireDecodeError::refused(RefusalCode::MixVersionMissing, "the ticket names no mix version"));
        };
        let ticket = Self {
            world: f.word("world", &WORLDS)?,
            ticket: f.id("ticket_id")?,
            rev: f.short("rev")?,
            supersedes: f.maybe("supersedes", Fields::hash)?,
            genealogy: f.list("load_genealogy", id)?,
            order: f.id("order_id")?,
            order_rev: f.short("order_rev")?,
            customer: f.maybe("customer_id", Fields::id)?,
            project: f.maybe("project_id", Fields::id)?,
            plant: f.id("plant_id")?,
            truck: f.id("truck_id")?,
            driver: f.id("driver_id")?,
            batch: f.id("batch_id")?,
            mix: MixVersionId::from_persisted_digest(mix),
            code: f.maybe("mix_code", Fields::text)?,
            volume: TicketVolume::read(f.get("quantity")?)?,
            mass_ug: f.mass("mass_ug")?,
            first_contact: f.time("batch_time_us")?,
            issued: f.time("issued_us")?,
            left: f.maybe("leave_plant_us", Fields::time)?,
            arrived: f.maybe("arrive_site_us", Fields::time)?,
            pour_started: f.maybe("discharge_start_us", Fields::time)?,
            discharged: f.maybe("discharge_end_us", Fields::time)?,
            received: f.maybe("received", |f, key| TicketVolume::read(f.get(key)?))?,
            revolutions: f.maybe("drum_revolutions", Fields::count)?,
            discharge: StatedTerm::read(f.get("discharge_limit")?)?,
            water: f.list("water_added", |value| Addition::read(value, false))?,
            admixtures: f.list("admixture_added", |value| Addition::read(value, true))?,
            tests: f.list("site_tests", |value| {
                let f = Fields::new(value, "a site test", &["at_us", "property", "value", "unit", "sample_id"])?;
                let (property, value, sample) = read_tested(&f)?;
                Ok(SiteTest { at: f.time("at_us")?, property, value, sample })
            })?,
            rejected: f.maybe("rejected", |f, key| RejectReason::read(f.get(key)?))?,
            returned: f.maybe("returned", |f, key| {
                let f = Fields::new(f.get(key)?, "returned concrete", &["mass_ug", "reason_code", "disposition"])?;
                Ok(Unplaced {
                    mass_ug: f.mass("mass_ug")?,
                    reason: f.word("reason_code", &RETURN_REASONS)?,
                    disposition: ReturnDisposition::read(f.get("disposition")?)?,
                })
            })?,
            e_ticket_ref: f.maybe("e_ticket_ref", Fields::text)?,
            source_digest: f.hash("source_digest")?,
        };
        ticket.holds()?;
        Ok(ticket)
    }

    fn holds(&self) -> Result<()> {
        if self.rev == 0 || (self.rev == 1) != self.supersedes.is_none() {
            return Err(bad("revision 1 supersedes nothing, and every later one names the one before"));
        }
        if self.genealogy.is_empty() {
            return Err(bad("a ticket names its load"));
        }
        let trip = [self.left, self.arrived, self.pour_started, self.discharged];
        let times: Vec<_> = std::iter::once(self.first_contact).chain(trip.into_iter().flatten()).collect();
        if !times.is_sorted() || self.issued < self.first_contact {
            return Err(bad("the ticket's times run backwards"));
        }
        Ok(())
    }
}

/// Whether a discharge kept the ticket's term, and by how much. A refused one says why.
pub type Checked = std::result::Result<DischargeCheck, ConductError>;

/// Whether a refused check means that a limit was passed. Any other reason means that the limit could not be compared.
#[must_use]
pub fn past_limit(error: &ConductError) -> bool {
    error.reason.starts_with("discharge exceeds the stated ")
}

/// A ticket, and how its load stood against its discharge term.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Projected {
    /// The ticket.
    pub ticket: DeliveryTicket,
    /// Micrograms that the design gives for the ticket's volume, without anything added later. The ticket's own mass
    /// is what the scale said, and how far apart the two may be is not decided here.
    pub design_ug: i128,
    /// When discharge began, if it did.
    pub at_start: Option<Checked>,
    /// When it ended, if it did.
    pub at_end: Option<Checked>,
}

/// Every ticket of a book.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Projection {
    /// The tickets, load by load in the book's order, and each load's oldest first.
    pub tickets: Vec<Projected>,
    /// The loads that never got one.
    pub without: Vec<LoadId>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Stage {
    Start,
    Allocated,
    Batched,
    Ticketed,
    Departed,
    Arrived,
    Pouring,
    Discharged,
    Rejected,
    Returned,
    Split,
    Washed,
}

/// The concrete itself, which outlives tickets, orders and splits.
#[derive(Clone, Debug)]
struct Concrete {
    batch: BatchId,
    first_contact: ConcreteTime,
    mass_ug: i128,
    names: BTreeSet<String>,
}

/// What a split hands to a part.
#[derive(Clone, Debug)]
struct Part {
    concrete: Concrete,
    reading: LoadReading,
    promised: Option<OrderId>,
    water: Vec<Addition>,
    admixtures: Vec<Addition>,
    tests: Vec<SiteTest>,
}

/// The readings of one trip that a discharge term's clock may start at.
#[derive(Clone, Copy, Debug, Default)]
struct Trip {
    departed: Option<LoadReading>,
    arrived: Option<LoadReading>,
    poured: Option<LoadReading>,
}

#[derive(Clone, Copy, Debug)]
struct Ordered {
    order: OrderId,
    rev: u16,
    customer: Option<CustomerId>,
    project: Option<ProjectId>,
}

/// What the loads of a book share.
struct Shared<'a> {
    book: &'a LoadBook,
    versions: BTreeMap<MixVersionId, &'a MixDesign>,
    tickets: BTreeMap<TicketId, LoadId>,
    batches: BTreeSet<BatchId>,
}

/// One load on its way.
struct Walk {
    genealogy: Vec<LoadId>,
    stage: Stage,
    last: LoadReading,
    concrete: Option<Concrete>,
    order: Option<Ordered>,
    seat: Option<(PlantId, TruckId, DriverId)>,
    /// The order that takes a load which another did not.
    next_order: Option<OrderId>,
    /// For a part, the order that the whole load had a ticket for.
    promised: Option<OrderId>,
    trip: Trip,
    water: Vec<Addition>,
    admixtures: Vec<Addition>,
    tests: Vec<SiteTest>,
    tickets: Vec<Projected>,
    parts: Vec<(LoadId, Part)>,
}

fn reused(what: impl std::fmt::Display) -> WireDecodeError {
    WireDecodeError::refused(RefusalCode::IdReuse, format!("{what} stands for two things"))
}

impl Shared<'_> {
    /// The design of a ticket's mix version. Refuses 229 when it is not here, when its code meant another one, or when
    /// the batch does not hold that design's materials.
    fn design(
        &self,
        mix: MixVersionId,
        code: Option<&str>,
        at: ConcreteTime,
        names: &BTreeSet<String>,
    ) -> Result<&MixDesign> {
        let refuse = |what: String| Err(WireDecodeError::refused(RefusalCode::MixVersionMissing, what));
        let version = mix.digest().to_hex();
        let Some(design) = self.versions.get(&mix).copied() else {
            return refuse(format!("no mix design here has the version {version}"));
        };
        if let Some(code) = code {
            match meant(&self.book.mixes, code, at).map(|design| design.version()) {
                Some(meant) if meant == mix => {}
                Some(meant) => {
                    let meant = meant.digest().to_hex();
                    return refuse(format!("the code {code:?} meant {meant} at that time, not {version}"));
                }
                None => return refuse(format!("the code {code:?} meant no design at that time")),
            }
        }
        if let Some(name) = names.iter().find(|name| !design.has(name)) {
            return refuse(format!("the batch holds {name:?}, which the mix version {version} does not"));
        }
        if let Some(missing) = design.constituents.iter().find(|each| !names.contains(&each.name)) {
            return refuse(format!("the batch lacks {:?}, which the mix version {version} holds", missing.name));
        }
        Ok(design)
    }
}

impl Walk {
    fn new(genealogy: Vec<LoadId>, part: Option<Part>) -> Self {
        let mut walk = Self {
            genealogy,
            stage: Stage::Start,
            last: LoadReading { at: ConcreteTime(i64::MIN), revolutions: None },
            concrete: None,
            order: None,
            seat: None,
            next_order: None,
            promised: None,
            trip: Trip::default(),
            water: Vec::new(),
            admixtures: Vec::new(),
            tests: Vec::new(),
            tickets: Vec::new(),
            parts: Vec::new(),
        };
        if let Some(part) = part {
            // A part holds concrete from its start, so it can't be batched.
            walk.stage = Stage::Batched;
            walk.last = part.reading;
            walk.concrete = Some(part.concrete);
            walk.promised = part.promised;
            (walk.water, walk.admixtures, walk.tests) = (part.water, part.admixtures, part.tests);
        }
        walk
    }

    /// The stage after an event, or none where it can't happen.
    fn after(&self, event: &LoadEvent) -> Option<Stage> {
        use LoadEvent as E;
        use Stage as S;
        let stage = self.stage;
        let aboard = matches!(stage, S::Batched | S::Ticketed | S::Departed | S::Arrived);
        match event {
            E::Ordered { .. } => (aboard || matches!(stage, S::Start | S::Allocated | S::Returned)).then_some(stage),
            E::Allocated { .. } if stage == S::Start => Some(S::Allocated),
            E::Allocated { .. } => matches!(stage, S::Allocated | S::Batched | S::Returned).then_some(stage),
            E::Batched { .. } => (stage == S::Allocated).then_some(S::Batched),
            E::Ticketed { .. } if stage == S::Batched => Some(S::Ticketed),
            E::Ticketed { .. } if stage == S::Returned => self.next_order.map(|_| S::Ticketed),
            E::Ticketed { .. } => aboard.then_some(stage),
            E::Departed => (stage == S::Ticketed).then_some(S::Departed),
            E::Arrived => (stage == S::Departed).then_some(S::Arrived),
            E::PourStarted => (stage == S::Arrived).then_some(S::Pouring),
            E::WaterAdded { .. } | E::AdmixtureAdded { .. } => (aboard || stage == S::Pouring).then_some(stage),
            E::Sampled { .. } | E::Tested { .. } => {
                (aboard || matches!(stage, S::Pouring | S::Discharged | S::Rejected)).then_some(stage)
            }
            E::Discharged { .. } => (stage == S::Pouring).then_some(S::Discharged),
            E::Rejected { .. } => matches!(stage, S::Arrived | S::Pouring).then_some(S::Rejected),
            E::Returned { .. } => (aboard || matches!(stage, S::Discharged | S::Rejected)).then_some(S::Returned),
            // A refused load first gets a new destination, which its ticket then names.
            E::Split { .. } => aboard.then_some(S::Split),
            E::Washed => {
                (stage == S::Discharged || stage == S::Returned && self.next_order.is_none()).then_some(S::Washed)
            }
        }
    }

    fn step(&mut self, shared: &mut Shared<'_>, stamped: &Stamped) -> Result<()> {
        let Stamped { reading, event } = stamped;
        let Some(next) = self.after(event) else {
            return Err(bad(format!("{} can't follow at the stage {:?}", event.name(), self.stage)));
        };
        if reading.at < self.last.at {
            return Err(bad(format!("{} is earlier than the event before it", event.name())));
        }
        if let (Some(turns), Some(before)) = (reading.revolutions, self.last.revolutions)
            && turns < before
        {
            return Err(bad(format!("{} has fewer drum turns than were read before it", event.name())));
        }
        self.stage = next;
        self.last = LoadReading { at: reading.at, revolutions: reading.revolutions.or(self.last.revolutions) };
        if let Some(last) = self.tickets.last_mut() {
            last.ticket.revolutions = self.last.revolutions;
        }
        self.apply(shared, *reading, event)
    }

    fn apply(&mut self, shared: &mut Shared<'_>, reading: LoadReading, event: &LoadEvent) -> Result<()> {
        let at = reading.at;
        // `after` lets the events below happen only to a load that holds concrete, and those of a trip only to one
        // with a ticket.
        let empty = || bad("the load holds no concrete");
        let ticket = self.tickets.last_mut().map(|last| &mut last.ticket);
        match event {
            LoadEvent::Ordered { order, rev, customer, project } => {
                if self.order.is_some_and(|old| old.order == *order && old.rev >= *rev) {
                    return Err(bad("a changed order needs a higher revision"));
                }
                let other = self.order.map_or(self.promised, |old| Some(old.order)).is_some_and(|old| old != *order);
                if other && self.concrete.is_some() && self.next_order != Some(*order) {
                    return Err(bad("batched concrete goes to another order only when its return says so"));
                }
                self.order = Some(Ordered { order: *order, rev: *rev, customer: *customer, project: *project });
            }
            LoadEvent::Allocated { plant, truck, driver } => self.seat = Some((*plant, *truck, *driver)),
            LoadEvent::Batched { batch, first_contact, components, .. } => {
                if !shared.batches.insert(*batch) {
                    return Err(reused(batch));
                }
                if *first_contact > at {
                    return Err(bad("a batch can't be recorded before its water met its cement"));
                }
                self.concrete = Some(Concrete {
                    batch: *batch,
                    first_contact: *first_contact,
                    mass_ug: total(components.iter().map(|each| each.mass_ug))?,
                    names: components.iter().map(|each| each.name.clone()).collect(),
                });
            }
            LoadEvent::Ticketed { .. } => return self.print(shared, at, event),
            LoadEvent::Departed => {
                self.trip.departed = Some(reading);
                ticket.ok_or_else(empty)?.left = Some(at);
            }
            LoadEvent::Arrived => {
                self.trip.arrived = Some(reading);
                ticket.ok_or_else(empty)?.arrived = Some(at);
            }
            LoadEvent::PourStarted => {
                self.trip.poured = Some(reading);
                ticket.ok_or_else(empty)?.pour_started = Some(at);
                let checked = self.check(reading);
                self.tickets.last_mut().ok_or_else(empty)?.at_start = checked;
            }
            LoadEvent::Discharged { volume } => {
                let ticket = ticket.ok_or_else(empty)?;
                ticket.discharged = Some(at);
                ticket.received = Some(*volume);
                let checked = self.check(reading);
                self.tickets.last_mut().ok_or_else(empty)?.at_end = checked;
            }
            LoadEvent::WaterAdded { mass_ug, by, initials } => {
                let concrete = self.concrete.as_mut().ok_or_else(empty)?;
                concrete.mass_ug = total([concrete.mass_ug, *mass_ug])?;
                self.water.push(Addition {
                    lot: None,
                    mass_ug: *mass_ug,
                    at,
                    by: by.clone(),
                    initials: initials.clone(),
                });
                if let Some(ticket) = ticket {
                    ticket.water.clone_from(&self.water);
                }
            }
            LoadEvent::AdmixtureAdded { lot, mass_ug, by, initials } => {
                let concrete = self.concrete.as_mut().ok_or_else(empty)?;
                concrete.mass_ug = total([concrete.mass_ug, *mass_ug])?;
                let lot = Some(*lot);
                self.admixtures.push(Addition {
                    lot,
                    mass_ug: *mass_ug,
                    at,
                    by: by.clone(),
                    initials: initials.clone(),
                });
                if let Some(ticket) = ticket {
                    ticket.admixtures.clone_from(&self.admixtures);
                }
            }
            LoadEvent::Sampled { .. } | LoadEvent::Washed => {}
            LoadEvent::Tested { property, value, sample } => {
                self.tests.push(SiteTest { at, property: *property, value: *value, sample: *sample });
                if let Some(ticket) = ticket {
                    ticket.tests.clone_from(&self.tests);
                }
            }
            LoadEvent::Rejected { reason } => ticket.ok_or_else(empty)?.rejected = Some(reason.clone()),
            LoadEvent::Returned { mass_ug, reason, disposition } => {
                let concrete = self.concrete.as_mut().ok_or_else(empty)?;
                if *mass_ug > concrete.mass_ug {
                    let held = concrete.mass_ug;
                    return Err(bad(format!("{mass_ug} ug came back from a truck that held {held}")));
                }
                concrete.mass_ug = *mass_ug;
                if let ReturnDisposition::Reassign { order } = disposition {
                    if self.order.map(|old| old.order).or(self.promised) == Some(*order) {
                        return Err(bad("concrete that an order did not take goes to another one"));
                    }
                    self.next_order = Some(*order);
                }
                if let Some(ticket) = ticket {
                    ticket.returned =
                        Some(Unplaced { mass_ug: *mass_ug, reason: *reason, disposition: disposition.clone() });
                }
            }
            LoadEvent::Split { children } => {
                let concrete = self.concrete.as_ref().ok_or_else(empty)?;
                let parts = total(children.iter().map(|(_, mass)| *mass))?;
                if children.len() < 2 || parts != concrete.mass_ug {
                    let held = concrete.mass_ug;
                    return Err(bad(format!("{} parts of {parts} ug don't make up a load of {held}", children.len())));
                }
                let (mut given, mut divided) = (0, Vec::new());
                for (load, mass_ug) in children {
                    let share = |list: &[Addition]| shares(list, given, given + mass_ug, parts);
                    divided.push((
                        *load,
                        Part {
                            concrete: Concrete { mass_ug: *mass_ug, ..concrete.clone() },
                            reading: self.last,
                            promised: self.tickets.last().map(|last| last.ticket.order).or(self.promised),
                            water: share(&self.water)?,
                            admixtures: share(&self.admixtures)?,
                            tests: self.tests.clone(),
                        },
                    ));
                    given += mass_ug;
                }
                self.parts = divided;
            }
        }
        Ok(())
    }

    /// How the load stands against the ticket in force.
    fn check(&self, reading: LoadReading) -> Option<Checked> {
        let (concrete, term) = (self.concrete.as_ref()?, self.tickets.last()?.ticket.discharge.term);
        let stated = match term.clock() {
            ClockAnchor::FirstContact => None,
            ClockAnchor::Stated(event) => match event {
                AnchorEvent::Departed => self.trip.departed,
                AnchorEvent::Arrived => self.trip.arrived,
                AnchorEvent::PourStarted => self.trip.poured,
            }
            .map(|reading| (event, reading)),
        };
        let clock = LoadClock { first_contact: concrete.first_contact, stated };
        let against = |term: &DischargeTerm| check_sim_discharge(Some(term), clock, reading, CheckStage::Discharge);
        let checked = against(&term);
        if checked.as_ref().is_err_and(|error| !past_limit(error)) {
            // The turns are compared first. A load whose turns nobody read can be past its time all the same.
            let time =
                DischargeTerm::new(term.source(), term.edition(), term.valid(), term.clock(), term.limit_min(), None);
            if let Ok(Err(late)) = time.map(|term| against(&term))
                && past_limit(&late)
            {
                return Some(Err(late));
            }
        }
        Some(checked)
    }

    fn print(&mut self, shared: &mut Shared<'_>, at: ConcreteTime, event: &LoadEvent) -> Result<()> {
        let LoadEvent::Ticketed { ticket, rev, mix, code, volume, discharge, e_ticket_ref } = event else {
            return Err(bad("only a ticket is printed"));
        };
        let (Some(concrete), Some(order), Some(seat)) = (&self.concrete, self.order, self.seat) else {
            return Err(bad("a ticket needs an order, a truck and concrete before it"));
        };
        if self.next_order.is_some_and(|next| next != order.order) {
            return Err(bad("the load was given to another order than its next ticket's"));
        }
        if usize::from(*rev) != self.tickets.len() + 1 {
            return Err(bad(format!("ticket {} of this load has the revision {rev}", self.tickets.len() + 1)));
        }
        let load = *self.genealogy.last().ok_or_else(|| bad("a ticket names its load"))?;
        if shared.tickets.insert(*ticket, load).is_some_and(|other| other != load) {
            return Err(reused(ticket));
        }
        let design_ug = shared.design(*mix, code.as_deref(), at, &concrete.names)?.mass_of(*volume)?;
        if self.next_order.take().is_some() {
            self.trip = Trip::default();
        }
        let time = |reading: Option<LoadReading>| reading.map(|reading| reading.at);
        let ticket = DeliveryTicket {
            world: shared.book.world,
            ticket: *ticket,
            rev: *rev,
            supersedes: self.tickets.last().map(|last| last.ticket.digest()),
            genealogy: self.genealogy.clone(),
            order: order.order,
            order_rev: order.rev,
            customer: order.customer,
            project: order.project,
            plant: seat.0,
            truck: seat.1,
            driver: seat.2,
            batch: concrete.batch,
            mix: *mix,
            code: code.clone(),
            volume: *volume,
            mass_ug: concrete.mass_ug,
            first_contact: concrete.first_contact,
            issued: at,
            left: time(self.trip.departed),
            arrived: time(self.trip.arrived),
            pour_started: None,
            discharged: None,
            received: None,
            revolutions: self.last.revolutions,
            discharge: discharge.clone(),
            water: self.water.clone(),
            admixtures: self.admixtures.clone(),
            tests: self.tests.clone(),
            rejected: None,
            returned: None,
            e_ticket_ref: e_ticket_ref.clone(),
            source_digest: hash_bytes(b""),
        };
        self.tickets.push(Projected { ticket, design_ug, at_start: None, at_end: None });
        Ok(())
    }

    fn go(mut self, shared: &mut Shared<'_>, record: &LoadRecord) -> Result<Self> {
        for (index, stamped) in record.events.iter().enumerate() {
            if matches!(stamped.event, LoadEvent::Ticketed { .. }) {
                self.seal(&record.events[..index]);
            }
            self.step(shared, stamped).map_err(|error| WireDecodeError {
                detail: format!("{}, event {}: {}", record.load, index + 1, error.detail),
                ..error
            })?;
        }
        self.seal(&record.events);
        Ok(self)
    }

    /// Gives the ticket in force the digest of the events that it tells.
    fn seal(&mut self, events: &[Stamped]) {
        if let Some(last) = self.tickets.last_mut() {
            let events = Json::Arr(events.iter().map(Stamped::json).collect());
            last.ticket.source_digest = hash_bytes(events.encode().as_bytes());
        }
    }
}

fn total(masses: impl IntoIterator<Item = i128>) -> Result<i128> {
    let sum = masses.into_iter().try_fold(0_i128, i128::checked_add);
    sum.ok_or_else(|| WireDecodeError::refused(RefusalCode::QuantityOverflow, "the masses do not fit 128 bits"))
}

/// What the concrete from `from` to `until`, of `whole` micrograms, got of each addition. All parts together get all.
fn shares(list: &[Addition], from: i128, until: i128, whole: i128) -> Result<Vec<Addition>> {
    let before = |addition: &Addition, mass: i128| {
        let product = addition.mass_ug.checked_mul(mass);
        product.map(|product| product / whole).ok_or_else(|| {
            WireDecodeError::refused(RefusalCode::QuantityOverflow, "an addition's share does not fit 128 bits")
        })
    };
    let mut shares = Vec::new();
    for addition in list {
        let mass_ug = before(addition, until)? - before(addition, from)?;
        if mass_ug > 0 {
            shares.push(Addition { mass_ug, ..addition.clone() });
        }
    }
    Ok(shares)
}

/// The loads that `load` was split from, oldest first, and `load` last.
fn genealogy(load: LoadId, parents: &BTreeMap<LoadId, LoadId>) -> Result<Vec<LoadId>> {
    let mut line = vec![load];
    let mut young = load;
    while let Some(parent) = parents.get(&young) {
        if line.contains(parent) {
            return Err(bad(format!("{load} is split from itself")));
        }
        line.push(*parent);
        young = *parent;
    }
    line.reverse();
    Ok(line)
}

/// Every ticket of the book, from its loads' events.
///
/// # Errors
///
/// Exit 8 for a story that can't be true. 229 for a ticket whose mix version is not the one that was batched, or has no
/// design in the book, 231 for an id that stands for two things, and 172 when a mass overflows.
pub fn project(book: &LoadBook) -> Result<Projection> {
    let mut records = BTreeMap::new();
    for record in &book.loads {
        if records.insert(record.load, record).is_some() {
            return Err(reused(record.load));
        }
    }
    let mut parents = BTreeMap::new();
    for record in &book.loads {
        for stamped in &record.events {
            let LoadEvent::Split { children } = &stamped.event else { continue };
            for (child, _) in children {
                if !records.contains_key(child) {
                    return Err(bad(format!("{} was split into {child}, which has no record", record.load)));
                }
                if parents.insert(*child, record.load).is_some() {
                    return Err(reused(child));
                }
            }
        }
    }
    let mut shared = Shared {
        book,
        versions: book.mixes.iter().map(|mix| (mix.design.version(), &mix.design)).collect(),
        tickets: BTreeMap::new(),
        batches: BTreeSet::new(),
    };
    let mut parts: BTreeMap<LoadId, Part> = BTreeMap::new();
    let mut walked = BTreeMap::new();
    for record in &book.loads {
        let line = genealogy(record.load, &parents)?;
        for (depth, load) in line.iter().enumerate() {
            if walked.contains_key(load) {
                continue;
            }
            let walk = Walk::new(line[..=depth].to_vec(), parts.remove(load)).go(&mut shared, records[load])?;
            parts.extend(walk.parts);
            walked.insert(*load, walk.tickets);
        }
    }
    for record in &book.loads {
        for stamped in &record.events {
            // Its tickets would show the age of the new batch and not of the old concrete in it.
            if let LoadEvent::Returned { disposition: ReturnDisposition::FreshReuse { batch }, .. } = &stamped.event
                && shared.batches.contains(batch)
            {
                let what = format!("{batch} holds concrete of {}, and no ticket can say so yet", record.load);
                return Err(bad(what));
            }
        }
    }
    let mut projection = Projection { tickets: Vec::new(), without: Vec::new() };
    for record in &book.loads {
        match walked.remove(&record.load) {
            Some(tickets) if !tickets.is_empty() => projection.tickets.extend(tickets),
            _ => projection.without.push(record.load),
        }
    }
    Ok(projection)
}
