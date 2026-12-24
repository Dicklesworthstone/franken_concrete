//! What happened to each load of concrete, in order and by mass (`FMT-LOADEV-1`; plan §9.3 and §9.5).
//!
//! A [`LoadBook`] holds the loads of one world with the mix designs that their tickets name. Events are only appended.
//! The delivery ticket is computed from them ([`tickets`](mod@crate::tickets)), so it can't say anything else.
//!
//! A mix version is the digest of its design (ADR-ID-03). A producer's mix code only means a design from one date to
//! another, and never two at once. A ticket names the version, so a design that changes under an old code shows.
//!
//! This module checks the form. [`tickets::project`](crate::tickets::project) checks the order of events, the masses,
//! and that each ticket's mix version has its design here.

use crate::Json;
use crate::decode::{
    WireDecodeError, parse_exact_i64, parse_exact_i128, parse_exact_u16, parse_exact_u32, parse_strict_json,
};
use fconc_core::blake3::ContentHash;
use fconc_core::conduct::{AnchorEvent, ClockAnchor, DischargeTerm, LoadReading, TermSource, is_dated_c94_label};
use fconc_core::ids::{
    BatchId, CustomerId, DriverId, Id, IdKind, LoadId, LotId, MixVersionId, OrderId, PlantId, ProjectId, RuleEdition,
    SampleId, Source, TicketId, TruckId,
};
use fconc_core::refusal::RefusalCode;
use fconc_core::returns::ReturnReason;
use fconc_core::time::{ConcreteTime, Interval};
use fconc_core::units::MoistureState;
use fconc_core::units::rational::{Resolution, mul_div, quantize_half_even};
use std::collections::BTreeSet;

type Result<T> = std::result::Result<T, WireDecodeError>;

/// The longest text that a record may hold, in bytes.
const LONGEST_TEXT: usize = 1024;

pub(crate) fn bad(what: impl Into<String>) -> WireDecodeError {
    WireDecodeError::verification(what)
}

/// The names of a closed set of values, used both to write and to read them.
pub(crate) type Words<T> = [(&'static str, T)];

/// The name of `value`.
pub(crate) fn word<T: PartialEq>(words: &Words<T>, value: &T) -> Json {
    words.iter().find(|(_, each)| each == value).map_or(Json::Null, |(name, _)| Json::str(name))
}

pub(crate) fn num(value: impl ToString) -> Json {
    Json::Str(value.to_string())
}

pub(crate) fn or_null(value: Option<impl ToString>) -> Json {
    value.map_or(Json::Null, num)
}

/// A JSON object that may hold only the given keys.
pub(crate) struct Fields<'a> {
    what: &'static str,
    value: &'a Json,
}

impl<'a> Fields<'a> {
    pub(crate) fn new(value: &'a Json, what: &'static str, keys: &[&str]) -> Result<Self> {
        let Json::Obj(pairs) = value else {
            return Err(bad(format!("{what} must be an object")));
        };
        match pairs.iter().find(|(key, _)| !keys.contains(&key.as_str())) {
            Some((key, _)) => Err(bad(format!("{what} has no field {key:?}"))),
            None => Ok(Self { what, value }),
        }
    }

    pub(crate) fn get(&self, key: &str) -> Result<&'a Json> {
        self.value.get(key).ok_or_else(|| bad(format!("{} lacks {key:?}; what is not known is null", self.what)))
    }

    /// `None` for null.
    pub(crate) fn maybe<T>(&self, key: &str, read: impl FnOnce(&Self, &str) -> Result<T>) -> Result<Option<T>> {
        if *self.get(key)? == Json::Null { Ok(None) } else { read(self, key).map(Some) }
    }

    pub(crate) fn list<T>(&self, key: &str, read: impl FnMut(&'a Json) -> Result<T>) -> Result<Vec<T>> {
        match self.get(key)? {
            Json::Arr(items) => items.iter().map(read).collect(),
            _ => Err(bad(format!("{} {key:?} must be a list", self.what))),
        }
    }

    pub(crate) fn text(&self, key: &str) -> Result<String> {
        match self.get(key)? {
            Json::Str(text) if !text.trim().is_empty() && text.len() <= LONGEST_TEXT => Ok(text.clone()),
            _ => Err(bad(format!("{} {key:?} must be a text of 1 to {LONGEST_TEXT} bytes", self.what))),
        }
    }

    pub(crate) fn word<T: Copy>(&self, key: &str, words: &Words<T>) -> Result<T> {
        let found = match self.get(key)? {
            Json::Str(name) => words.iter().find(|(each, _)| each == name),
            _ => None,
        };
        found.map(|(_, value)| *value).ok_or_else(|| {
            let names: Vec<_> = words.iter().map(|(name, _)| *name).collect();
            bad(format!("{} {key:?} must be one of {}", self.what, names.join(", ")))
        })
    }

    pub(crate) fn time(&self, key: &str) -> Result<ConcreteTime> {
        parse_exact_i64(self.get(key)?, key).map(ConcreteTime)
    }

    pub(crate) fn whole(&self, key: &str) -> Result<i128> {
        parse_exact_i128(self.get(key)?, key)
    }

    /// Micrograms, more than none.
    pub(crate) fn mass(&self, key: &str) -> Result<i128> {
        match self.whole(key)? {
            mass if mass > 0 => Ok(mass),
            mass => Err(bad(format!("{} {key:?} must be more than 0, not {mass}", self.what))),
        }
    }

    pub(crate) fn count(&self, key: &str) -> Result<u32> {
        parse_exact_u32(self.get(key)?, key)
    }

    pub(crate) fn short(&self, key: &str) -> Result<u16> {
        parse_exact_u16(self.get(key)?, key)
    }

    pub(crate) fn hash(&self, key: &str) -> Result<ContentHash> {
        let Json::Str(hex) = self.get(key)? else {
            return Err(bad(format!("{} {key:?} must be a digest", self.what)));
        };
        ContentHash::from_hex(hex).ok_or_else(|| bad(format!("{} {key:?} must be 64 lowercase hex digits", self.what)))
    }

    pub(crate) fn id<K: IdKind>(&self, key: &str) -> Result<Id<K>> {
        id(self.get(key)?).map_err(|error| bad(format!("{} {key:?}: {}", self.what, error.detail)))
    }
}

/// An id as it is printed: its kind, a colon and 32 hex digits.
pub(crate) fn id<K: IdKind>(value: &Json) -> Result<Id<K>> {
    let found = if let Json::Str(text) = value { read_id(text) } else { None };
    found.ok_or_else(|| bad(format!("it must be a {} id: {}: and 32 hex digits", K::NAME, K::NAME)))
}

fn read_id<K: IdKind>(text: &str) -> Option<Id<K>> {
    let raw = u128::from_str_radix(text.strip_prefix(K::NAME)?.strip_prefix(':')?, 16).ok()?;
    let id = Id::from_persisted_bytes(raw.to_le_bytes()).ok()?;
    // One id has one spelling: no capitals, no sign and no missing zeros.
    (id.to_string() == text).then_some(id)
}

/// The kind of world that the records come from (ADR-ID-05: one format in all four).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum World {
    /// A simulation.
    Sim,
    /// A recorded past, played again.
    Replay,
    /// Real records, read beside the real operation.
    Shadow,
    /// The real operation.
    Real,
}

pub(crate) const WORLDS: [(&str, World); 4] =
    [("Sim", World::Sim), ("Replay", World::Replay), ("Shadow", World::Shadow), ("Real", World::Real)];

const MOISTURE: [(&str, MoistureState); 3] =
    [("OvenDry", MoistureState::OvenDry), ("Ssd", MoistureState::Ssd), ("AsBatched", MoistureState::AsBatched)];

/// The unit that a ticket's volume is stated in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VolumeUnit {
    /// Cubic yard.
    Yd3,
    /// Cubic metre.
    M3,
}

const VOLUME_UNITS: [(&str, VolumeUnit); 2] = [("yd3", VolumeUnit::Yd3), ("m3", VolumeUnit::M3)];

/// A volume as a ticket prints it. It is stated, and never summed as if it were conserved.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TicketVolume {
    /// Thousandths of the unit.
    pub thousandths: u32,
    /// The unit.
    pub unit: VolumeUnit,
}

impl TicketVolume {
    pub(crate) fn json(self) -> Json {
        Json::obj(vec![("thousandths", num(self.thousandths)), ("unit", word(&VOLUME_UNITS, &self.unit))])
    }

    pub(crate) fn read(value: &Json) -> Result<Self> {
        let f = Fields::new(value, "a volume", &["thousandths", "unit"])?;
        match f.count("thousandths")? {
            0 => Err(bad("a volume must be more than 0")),
            thousandths => Ok(Self { thousandths, unit: f.word("unit", &VOLUME_UNITS)? }),
        }
    }
}

/// One material of a mix design.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Constituent {
    /// Its name in the design, which a batch uses too.
    pub name: String,
    /// What it is: the standard it meets and its type, class or size.
    pub class: String,
    /// Where it comes from, if stated.
    pub source: Option<String>,
    /// Micrograms in a cubic yard of concrete.
    pub mass_ug: i128,
    /// The moisture state of that mass.
    pub moisture: MoistureState,
}

const CONSTITUENT: [&str; 5] = ["name", "class", "source", "mass_ug_per_yd3", "moisture"];

impl Constituent {
    fn json(&self) -> Json {
        Json::obj(vec![
            ("name", Json::str(&self.name)),
            ("class", Json::str(&self.class)),
            ("source", or_null(self.source.as_ref())),
            ("mass_ug_per_yd3", num(self.mass_ug)),
            ("moisture", word(&MOISTURE, &self.moisture)),
        ])
    }

    fn read(value: &Json) -> Result<Self> {
        let f = Fields::new(value, "a constituent", &CONSTITUENT)?;
        Ok(Self {
            name: f.text("name")?,
            class: f.text("class")?,
            source: f.maybe("source", Fields::text)?,
            mass_ug: f.mass("mass_ug_per_yd3")?,
            moisture: f.word("moisture", &MOISTURE)?,
        })
    }
}

/// A mix design: everything that makes it another mix when it changes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MixDesign {
    /// The materials weighed for a cubic yard.
    pub constituents: Vec<Constituent>,
    /// The admixtures dosed for it.
    pub admixtures: Vec<Constituent>,
    /// The specified strength in psi, if the mix has one.
    pub specified_psi: Option<u32>,
    /// The average strength that the design was proportioned for, in psi, if stated.
    pub required_average_psi: Option<u32>,
    /// The age in days at which both hold.
    pub at_days: Option<u16>,
    /// The specifications that it was designed to.
    pub specifications: Vec<String>,
}

const DESIGN: [&str; 6] =
    ["constituents", "admixtures", "specified_psi", "required_average_psi", "at_days", "specifications"];

impl MixDesign {
    /// The design in its one canonical form, with every list in order of name.
    #[must_use]
    pub fn body(&self) -> Json {
        let sorted = |list: &[Constituent]| {
            let mut list: Vec<_> = list.iter().collect();
            list.sort_by(|a, b| a.name.cmp(&b.name));
            Json::Arr(list.into_iter().map(Constituent::json).collect())
        };
        let mut specifications = self.specifications.clone();
        specifications.sort();
        Json::obj(vec![
            ("constituents", sorted(&self.constituents)),
            ("admixtures", sorted(&self.admixtures)),
            ("specified_psi", or_null(self.specified_psi)),
            ("required_average_psi", or_null(self.required_average_psi)),
            ("at_days", or_null(self.at_days)),
            ("specifications", Json::Arr(specifications.into_iter().map(Json::Str).collect())),
        ])
    }

    /// The digest that names this design. Any change of the design changes it; the order of its lists does not.
    #[must_use]
    pub fn version(&self) -> MixVersionId {
        MixVersionId::from_canonical_body(self.body().encode().as_bytes())
    }

    /// Micrograms of `volume` as designed, to the nearest and half to even.
    pub(crate) fn mass_of(&self, volume: TicketVolume) -> Result<i128> {
        let too_large = || WireDecodeError::refused(RefusalCode::QuantityOverflow, "the design's mass is too large");
        let mut masses = self.constituents.iter().chain(&self.admixtures).map(|each| each.mass_ug);
        let sum = masses.try_fold(0_i128, i128::checked_add).ok_or_else(too_large)?;
        // A cubic yard is 0.764554857984 cubic metres, exactly.
        let (times, over) = match volume.unit {
            VolumeUnit::Yd3 => (1, 1000),
            VolumeUnit::M3 => (1_000_000_000_000, 1000 * 764_554_857_984),
        };
        let thousandths = i128::from(volume.thousandths) * times;
        let mass = mul_div(sum, thousandths, over).map_err(|_| too_large())?;
        Ok(quantize_half_even(mass, Resolution { quantum: 1 }).map_err(|_| too_large())?.output)
    }

    /// Whether a batch may hold a material of this name.
    pub(crate) fn has(&self, name: &str) -> bool {
        self.constituents.iter().chain(&self.admixtures).any(|each| each.name == name)
    }

    fn read(value: &Json) -> Result<Self> {
        let f = Fields::new(value, "a mix design", &DESIGN)?;
        let design = Self {
            constituents: f.list("constituents", Constituent::read)?,
            admixtures: f.list("admixtures", Constituent::read)?,
            specified_psi: f.maybe("specified_psi", Fields::count)?,
            required_average_psi: f.maybe("required_average_psi", Fields::count)?,
            at_days: f.maybe("at_days", Fields::short)?,
            specifications: f.list("specifications", |value| match value {
                Json::Str(text) if !text.trim().is_empty() && text.len() <= LONGEST_TEXT => Ok(text.clone()),
                _ => Err(bad("a specification must be a text")),
            })?,
        };
        let mut names = BTreeSet::new();
        let twice = design.constituents.iter().chain(&design.admixtures).find(|each| !names.insert(&each.name));
        if let Some(twice) = twice {
            return Err(bad(format!("a mix design names {:?} twice", twice.name)));
        }
        if design.constituents.is_empty() {
            return Err(bad("a mix design needs its constituents"));
        }
        Ok(design)
    }
}

/// What a producer's mix code meant from one time to another.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MixCode {
    /// The code.
    pub code: String,
    /// From when on, and until when it meant this.
    pub valid: Interval<ConcreteTime>,
    /// The design.
    pub design: MixDesign,
}

impl MixCode {
    fn json(&self) -> Json {
        Json::obj(vec![
            ("code", Json::str(&self.code)),
            ("from_us", num(self.valid.start().0)),
            ("until_us", num(self.valid.end().0)),
            ("design", self.design.body()),
        ])
    }

    fn read(value: &Json) -> Result<Self> {
        let f = Fields::new(value, "a mix", &["code", "from_us", "until_us", "design"])?;
        Ok(Self {
            code: f.text("code")?,
            valid: interval(&f, "from_us", "until_us")?,
            design: MixDesign::read(f.get("design")?)?,
        })
    }
}

fn interval(f: &Fields<'_>, from: &str, until: &str) -> Result<Interval<ConcreteTime>> {
    Interval::new(f.time(from)?, f.time(until)?).map_err(|_| bad(format!("{from:?} must be before {until:?}")))
}

/// A term with the edition's printed name. The id alone does not say which edition it is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StatedTerm {
    /// The limits, who set them and what their clock starts at.
    pub term: DischargeTerm,
    /// The edition of ASTM C94, such as `C94-21`.
    pub edition: String,
}

const CLOCKS: [(&str, ClockAnchor); 4] = [
    ("FirstContact", ClockAnchor::FirstContact),
    ("Departed", ClockAnchor::Stated(AnchorEvent::Departed)),
    ("Arrived", ClockAnchor::Stated(AnchorEvent::Arrived)),
    ("PourStarted", ClockAnchor::Stated(AnchorEvent::PourStarted)),
];
const TERM: [&str; 9] = [
    "source",
    "source_id",
    "edition",
    "edition_id",
    "valid_from_us",
    "valid_until_us",
    "clock",
    "limit_min",
    "limit_revolutions",
];

impl StatedTerm {
    pub(crate) fn json(&self) -> Json {
        let (source, id) = match self.term.source() {
            TermSource::Purchaser => ("Purchaser", None),
            TermSource::ProducerSet => ("ProducerSet", None),
            TermSource::Specification(id) => ("Specification", Some(id)),
        };
        Json::obj(vec![
            ("source", Json::str(source)),
            ("source_id", or_null(id)),
            ("edition", Json::str(&self.edition)),
            ("edition_id", num(self.term.edition())),
            ("valid_from_us", num(self.term.valid().start().0)),
            ("valid_until_us", num(self.term.valid().end().0)),
            ("clock", word(&CLOCKS, &self.term.clock())),
            ("limit_min", or_null(self.term.limit_min())),
            ("limit_revolutions", or_null(self.term.limit_revs())),
        ])
    }

    /// Refuses 102 for a term that is missing, has no limit or names no dated edition. There is no usual limit to
    /// fall back on.
    pub(crate) fn read(value: &Json) -> Result<Self> {
        let unmet = |what: &str| WireDecodeError::refused(RefusalCode::DischargeTermUnmet, what);
        if *value == Json::Null {
            return Err(unmet("the ticket states no discharge term"));
        }
        let f = Fields::new(value, "a discharge term", &TERM)?;
        let id = f.maybe("source_id", Fields::id::<Source>)?;
        let source = match (f.text("source")?.as_str(), id) {
            ("Purchaser", None) => TermSource::Purchaser,
            ("ProducerSet", None) => TermSource::ProducerSet,
            ("Specification", Some(id)) => TermSource::Specification(id),
            _ => return Err(bad("\"source\" must be Purchaser, ProducerSet, or Specification with its \"source_id\"")),
        };
        let edition = f.text("edition")?;
        if !is_dated_c94_label(&edition) {
            return Err(unmet("the discharge term names no dated edition, such as C94-21"));
        }
        let term = DischargeTerm::new(
            source,
            f.id::<RuleEdition>("edition_id")?,
            interval(&f, "valid_from_us", "valid_until_us")?,
            f.word("clock", &CLOCKS)?,
            f.maybe("limit_min", Fields::short)?,
            f.maybe("limit_revolutions", Fields::short)?,
        );
        Ok(Self { term: term.map_err(|error| WireDecodeError::refused(error.code, error.reason))?, edition })
    }
}

/// A property that a site tests.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FreshProperty {
    /// ASTM C143 slump, in micrometres.
    Slump,
    /// ASTM C1611 slump flow, in micrometres.
    Spread,
    /// Air content, in millionths of the volume.
    Air,
    /// Temperature, in thousandths of a kelvin.
    Temperature,
    /// Density, in grams per cubic metre.
    Density,
}

/// Each property's name and the one unit that its values have.
const PROPERTIES: [(&str, FreshProperty, &str); 5] = [
    ("Slump", FreshProperty::Slump, "um"),
    ("Spread", FreshProperty::Spread, "um"),
    ("Air", FreshProperty::Air, "ppm"),
    ("Temperature", FreshProperty::Temperature, "mK"),
    ("Density", FreshProperty::Density, "g/m3"),
];

fn property(f: &Fields<'_>) -> Result<(FreshProperty, &'static str)> {
    let name = f.text("property")?;
    let found = PROPERTIES.iter().find(|(each, _, _)| *each == name);
    found
        .map(|(_, property, unit)| (*property, *unit))
        .ok_or_else(|| bad(format!("no site test has the name {name:?}")))
}

fn property_words(property: FreshProperty) -> (&'static str, &'static str) {
    let found = PROPERTIES.iter().find(|(_, each, _)| *each == property);
    found.map_or(("", ""), |(name, _, unit)| (*name, *unit))
}

/// Why a site did not take a load.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RejectReason {
    /// A test was outside the specification.
    FreshPropertyOutOfSpec {
        /// What was tested.
        property: FreshProperty,
        /// The sample, if it has an id.
        sample: Option<SampleId>,
    },
    /// The load was past its discharge term.
    PastTerm,
    /// Water was added that the rules did not allow.
    UnauthorizedWater,
    /// The ticket names another mix than the one ordered.
    WrongMix {
        /// The version that came.
        delivered: MixVersionId,
    },
    /// The ticket lacks something that it must state.
    TicketDeficient,
    /// The site gave another reason, or none.
    Uncoded {
        /// The digest of what the site wrote.
        evidence: ContentHash,
    },
}

impl RejectReason {
    pub(crate) fn json(&self) -> Json {
        let mut pairs = Vec::new();
        let code = match self {
            Self::FreshPropertyOutOfSpec { property, sample } => {
                pairs.push(("property", Json::str(property_words(*property).0)));
                pairs.push(("sample_id", or_null(*sample)));
                "FreshPropertyOutOfSpec"
            }
            Self::PastTerm => "PastTerm",
            Self::UnauthorizedWater => "UnauthorizedWater",
            Self::WrongMix { delivered } => {
                pairs.push(("delivered", Json::Str(delivered.digest().to_hex())));
                "WrongMix"
            }
            Self::TicketDeficient => "TicketDeficient",
            Self::Uncoded { evidence } => {
                pairs.push(("evidence", Json::Str(evidence.to_hex())));
                "Uncoded"
            }
        };
        pairs.insert(0, ("code", Json::str(code)));
        Json::obj(pairs)
    }

    pub(crate) fn read(value: &Json) -> Result<Self> {
        let all = ["code", "property", "sample_id", "delivered", "evidence"];
        let code = Fields::new(value, "a reason", &all)?.text("code")?;
        let only = |keys: &[&str]| {
            let mut allowed = vec!["code"];
            allowed.extend(keys);
            Fields::new(value, "this reason", &allowed)
        };
        match code.as_str() {
            "FreshPropertyOutOfSpec" => {
                let f = only(&["property", "sample_id"])?;
                Ok(Self::FreshPropertyOutOfSpec {
                    property: property(&f)?.0,
                    sample: f.maybe("sample_id", Fields::id)?,
                })
            }
            "PastTerm" => only(&[]).map(|_| Self::PastTerm),
            "UnauthorizedWater" => only(&[]).map(|_| Self::UnauthorizedWater),
            "WrongMix" => Ok(Self::WrongMix {
                delivered: MixVersionId::from_persisted_digest(only(&["delivered"])?.hash("delivered")?),
            }),
            "TicketDeficient" => only(&[]).map(|_| Self::TicketDeficient),
            "Uncoded" => Ok(Self::Uncoded { evidence: only(&["evidence"])?.hash("evidence")? }),
            _ => Err(bad(format!("no reason for a rejection has the code {code:?}"))),
        }
    }
}

pub(crate) const RETURN_REASONS: [(&str, ReturnReason); 5] = [
    ("Leftover", ReturnReason::Leftover),
    ("SiteRejected", ReturnReason::SiteRejected),
    ("PastTerm", ReturnReason::PastTerm),
    ("OrderCancelled", ReturnReason::OrderCancelled),
    ("Uncoded", ReturnReason::Uncoded),
];

/// What becomes of concrete that was not placed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReturnDisposition {
    /// It goes to another order that accepts it. Its age stays.
    Reassign {
        /// That order.
        order: OrderId,
    },
    /// It becomes part of a new batch.
    FreshReuse {
        /// That batch.
        batch: BatchId,
    },
    /// It is stabilized for later use.
    Stabilize,
    /// It is made into something else, such as blocks.
    SecondaryProduct,
    /// Its aggregate is washed out or crushed.
    AggregateReclaim,
    /// It is thrown away.
    Disposal {
        /// The permit, if one is recorded.
        permit: Option<String>,
    },
    /// Nobody has decided yet.
    Quarantined,
}

impl ReturnDisposition {
    pub(crate) fn json(&self) -> Json {
        let (code, detail) = match self {
            Self::Reassign { order } => ("Reassign", Some(("order_id", num(order)))),
            Self::FreshReuse { batch } => ("FreshReuse", Some(("batch_id", num(batch)))),
            Self::Stabilize => ("Stabilize", None),
            Self::SecondaryProduct => ("SecondaryProduct", None),
            Self::AggregateReclaim => ("AggregateReclaim", None),
            Self::Disposal { permit } => ("Disposal", Some(("permit", or_null(permit.as_ref())))),
            Self::Quarantined => ("Quarantined", None),
        };
        let mut pairs = vec![("code", Json::str(code))];
        pairs.extend(detail);
        Json::obj(pairs)
    }

    pub(crate) fn read(value: &Json) -> Result<Self> {
        let code = Fields::new(value, "a disposition", &["code", "order_id", "batch_id", "permit"])?.text("code")?;
        let only = |key: &str| Fields::new(value, "this disposition", &["code", key]);
        match code.as_str() {
            "Reassign" => Ok(Self::Reassign { order: only("order_id")?.id("order_id")? }),
            "FreshReuse" => Ok(Self::FreshReuse { batch: only("batch_id")?.id("batch_id")? }),
            "Stabilize" => only("code").map(|_| Self::Stabilize),
            "SecondaryProduct" => only("code").map(|_| Self::SecondaryProduct),
            "AggregateReclaim" => only("code").map(|_| Self::AggregateReclaim),
            "Disposal" => Ok(Self::Disposal { permit: only("permit")?.maybe("permit", Fields::text)? }),
            "Quarantined" => only("code").map(|_| Self::Quarantined),
            _ => Err(bad(format!("no disposition has the code {code:?}"))),
        }
    }
}

/// One material as the scale weighed it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Weighed {
    /// Its name in the mix design.
    pub name: String,
    /// The lot that it came from.
    pub lot: LotId,
    /// Micrograms.
    pub mass_ug: i128,
    /// The moisture state of that mass.
    pub moisture: MoistureState,
}

/// Something that happened to a load.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LoadEvent {
    /// The order that it is for was entered or changed.
    Ordered {
        /// The order.
        order: OrderId,
        /// Its revision.
        rev: u16,
        /// Who ordered, if known.
        customer: Option<CustomerId>,
        /// What for, if known.
        project: Option<ProjectId>,
    },
    /// It was given to a plant, a truck and a driver.
    Allocated {
        /// The plant.
        plant: PlantId,
        /// The truck.
        truck: TruckId,
        /// The driver.
        driver: DriverId,
    },
    /// It was batched. Its age starts when water first met cement.
    Batched {
        /// The batch.
        batch: BatchId,
        /// The scale that weighed it.
        scale: String,
        /// When water first met cement.
        first_contact: ConcreteTime,
        /// What the scale weighed.
        components: Vec<Weighed>,
    },
    /// A ticket was printed.
    Ticketed {
        /// The ticket.
        ticket: TicketId,
        /// Its revision, counted from 1 through all tickets of this load.
        rev: u16,
        /// The mix design that it names.
        mix: MixVersionId,
        /// The producer's code for it, if printed.
        code: Option<String>,
        /// The volume that it states.
        volume: TicketVolume,
        /// How long the load may be discharged.
        discharge: StatedTerm,
        /// The number of an electronic ticket, if there is one.
        e_ticket_ref: Option<String>,
    },
    /// The truck left the plant.
    Departed,
    /// It reached the site.
    Arrived,
    /// Discharge began.
    PourStarted,
    /// Water was added after batching.
    WaterAdded {
        /// Micrograms.
        mass_ug: i128,
        /// Who asked for it, if known.
        by: Option<String>,
        /// Their initials, if they signed.
        initials: Option<String>,
    },
    /// An admixture was added after batching.
    AdmixtureAdded {
        /// The lot that it came from.
        lot: LotId,
        /// Micrograms.
        mass_ug: i128,
        /// Who asked for it, if known.
        by: Option<String>,
        /// Their initials, if they signed.
        initials: Option<String>,
    },
    /// A sample was taken.
    Sampled {
        /// The sample.
        sample: SampleId,
    },
    /// The fresh concrete was tested.
    Tested {
        /// What was tested.
        property: FreshProperty,
        /// The value, in the property's own unit.
        value: i128,
        /// The sample, if it has an id.
        sample: Option<SampleId>,
    },
    /// Discharge ended.
    Discharged {
        /// The volume that the site signed for.
        volume: TicketVolume,
    },
    /// The site did not take the load.
    Rejected {
        /// Why.
        reason: RejectReason,
    },
    /// Concrete that was not placed got a new destination.
    Returned {
        /// Micrograms.
        mass_ug: i128,
        /// Why it was not placed.
        reason: ReturnReason,
        /// What becomes of it.
        disposition: ReturnDisposition,
    },
    /// The load was divided. The parts keep its age.
    Split {
        /// Each part, and its micrograms.
        children: Vec<(LoadId, i128)>,
    },
    /// The drum was washed out.
    Washed,
}

const ORDERED: [&str; 4] = ["order_id", "rev", "customer_id", "project_id"];
const ALLOCATED: [&str; 3] = ["plant_id", "truck_id", "driver_id"];
const BATCHED: [&str; 4] = ["batch_id", "scale_id", "first_contact_us", "components"];
const WEIGHED: [&str; 4] = ["name", "lot_id", "mass_ug", "moisture"];
const TICKETED: [&str; 7] =
    ["ticket_id", "rev", "mix_version_id", "mix_code", "quantity", "discharge_limit", "e_ticket_ref"];
const TESTED: [&str; 4] = ["property", "value", "unit", "sample_id"];

/// The fields that an event shares with the additions listed on a ticket.
pub(crate) const ADDED: [&str; 4] = ["lot_id", "mass_ug", "requested_by", "initials"];

/// `lot` only for an admixture.
pub(crate) fn added(
    lot: Option<LotId>,
    mass: i128,
    by: Option<&String>,
    initials: Option<&String>,
) -> Vec<(&'static str, Json)> {
    let mut pairs = Vec::new();
    pairs.extend(lot.map(|lot| ("lot_id", num(lot))));
    pairs.extend([("mass_ug", num(mass)), ("requested_by", or_null(by)), ("initials", or_null(initials))]);
    pairs
}

pub(crate) fn tested(property: FreshProperty, value: i128, sample: Option<SampleId>) -> Vec<(&'static str, Json)> {
    let (name, unit) = property_words(property);
    vec![
        ("property", Json::str(name)),
        ("value", num(value)),
        ("unit", Json::str(unit)),
        ("sample_id", or_null(sample)),
    ]
}

/// The property, its value and its sample. The unit must be the property's own.
pub(crate) fn read_tested(f: &Fields<'_>) -> Result<(FreshProperty, i128, Option<SampleId>)> {
    let (property, unit) = property(f)?;
    if f.text("unit")? != unit {
        return Err(bad(format!("{property:?} is stated in {unit}")));
    }
    Ok((property, f.whole("value")?, f.maybe("sample_id", Fields::id)?))
}

impl LoadEvent {
    /// Its name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Ordered { .. } => "Ordered",
            Self::Allocated { .. } => "Allocated",
            Self::Batched { .. } => "Batched",
            Self::Ticketed { .. } => "Ticketed",
            Self::Departed => "Departed",
            Self::Arrived => "Arrived",
            Self::PourStarted => "PourStarted",
            Self::WaterAdded { .. } => "WaterAdded",
            Self::AdmixtureAdded { .. } => "AdmixtureAdded",
            Self::Sampled { .. } => "Sampled",
            Self::Tested { .. } => "Tested",
            Self::Discharged { .. } => "Discharged",
            Self::Rejected { .. } => "Rejected",
            Self::Returned { .. } => "Returned",
            Self::Split { .. } => "Split",
            Self::Washed => "Washed",
        }
    }

    fn pairs(&self) -> Vec<(&'static str, Json)> {
        match self {
            Self::Ordered { order, rev, customer, project } => vec![
                ("order_id", num(order)),
                ("rev", num(rev)),
                ("customer_id", or_null(*customer)),
                ("project_id", or_null(*project)),
            ],
            Self::Allocated { plant, truck, driver } => {
                vec![("plant_id", num(plant)), ("truck_id", num(truck)), ("driver_id", num(driver))]
            }
            Self::Batched { batch, scale, first_contact, components } => {
                let weighed = |each: &Weighed| {
                    Json::obj(vec![
                        ("name", Json::str(&each.name)),
                        ("lot_id", num(each.lot)),
                        ("mass_ug", num(each.mass_ug)),
                        ("moisture", word(&MOISTURE, &each.moisture)),
                    ])
                };
                vec![
                    ("batch_id", num(batch)),
                    ("scale_id", Json::str(scale)),
                    ("first_contact_us", num(first_contact.0)),
                    ("components", Json::Arr(components.iter().map(weighed).collect())),
                ]
            }
            Self::Ticketed { ticket, rev, mix, code, volume, discharge, e_ticket_ref } => vec![
                ("ticket_id", num(ticket)),
                ("rev", num(rev)),
                ("mix_version_id", Json::Str(mix.digest().to_hex())),
                ("mix_code", or_null(code.as_ref())),
                ("quantity", volume.json()),
                ("discharge_limit", discharge.json()),
                ("e_ticket_ref", or_null(e_ticket_ref.as_ref())),
            ],
            Self::WaterAdded { mass_ug, by, initials } => added(None, *mass_ug, by.as_ref(), initials.as_ref()),
            Self::AdmixtureAdded { lot, mass_ug, by, initials } => {
                added(Some(*lot), *mass_ug, by.as_ref(), initials.as_ref())
            }
            Self::Sampled { sample } => vec![("sample_id", num(sample))],
            Self::Tested { property, value, sample } => tested(*property, *value, *sample),
            Self::Discharged { volume } => vec![("quantity", volume.json())],
            Self::Rejected { reason } => vec![("reason", reason.json())],
            Self::Returned { mass_ug, reason, disposition } => vec![
                ("mass_ug", num(mass_ug)),
                ("reason_code", word(&RETURN_REASONS, reason)),
                ("disposition", disposition.json()),
            ],
            Self::Split { children } => {
                let child =
                    |(load, mass): &(LoadId, i128)| Json::obj(vec![("load_id", num(load)), ("mass_ug", num(mass))]);
                vec![("children", Json::Arr(children.iter().map(child).collect()))]
            }
            Self::Departed | Self::Arrived | Self::PourStarted | Self::Washed => Vec::new(),
        }
    }

    fn read(name: &str, value: &Json, mixes: &[MixCode], at: ConcreteTime) -> Result<Self> {
        let only = |keys: &[&str]| {
            let mut allowed = vec!["at_us", "revolutions", "event"];
            allowed.extend(keys);
            Fields::new(value, "this event", &allowed)
        };
        Ok(match name {
            "Ordered" => {
                let f = only(&ORDERED)?;
                Self::Ordered {
                    order: f.id("order_id")?,
                    rev: f.short("rev")?,
                    customer: f.maybe("customer_id", Fields::id)?,
                    project: f.maybe("project_id", Fields::id)?,
                }
            }
            "Allocated" => {
                let f = only(&ALLOCATED)?;
                Self::Allocated { plant: f.id("plant_id")?, truck: f.id("truck_id")?, driver: f.id("driver_id")? }
            }
            "Batched" => {
                let f = only(&BATCHED)?;
                Self::Batched {
                    batch: f.id("batch_id")?,
                    scale: f.text("scale_id")?,
                    first_contact: f.time("first_contact_us")?,
                    components: f.list("components", |value| {
                        let f = Fields::new(value, "a weighed material", &WEIGHED)?;
                        Ok(Weighed {
                            name: f.text("name")?,
                            lot: f.id("lot_id")?,
                            mass_ug: f.mass("mass_ug")?,
                            moisture: f.word("moisture", &MOISTURE)?,
                        })
                    })?,
                }
            }
            "Ticketed" => {
                let f = only(&TICKETED)?;
                let code = f.maybe("mix_code", Fields::text)?;
                let Some(mix) = f.maybe("mix_version_id", Fields::hash)? else {
                    return Err(no_version(code.as_deref(), mixes, at));
                };
                Self::Ticketed {
                    ticket: f.id("ticket_id")?,
                    rev: f.short("rev")?,
                    mix: MixVersionId::from_persisted_digest(mix),
                    code,
                    volume: TicketVolume::read(f.get("quantity")?)?,
                    discharge: StatedTerm::read(f.get("discharge_limit")?)?,
                    e_ticket_ref: f.maybe("e_ticket_ref", Fields::text)?,
                }
            }
            "WaterAdded" => {
                let f = only(&ADDED[1..])?;
                Self::WaterAdded {
                    mass_ug: f.mass("mass_ug")?,
                    by: f.maybe("requested_by", Fields::text)?,
                    initials: f.maybe("initials", Fields::text)?,
                }
            }
            "AdmixtureAdded" => {
                let f = only(&ADDED)?;
                Self::AdmixtureAdded {
                    lot: f.id("lot_id")?,
                    mass_ug: f.mass("mass_ug")?,
                    by: f.maybe("requested_by", Fields::text)?,
                    initials: f.maybe("initials", Fields::text)?,
                }
            }
            "Sampled" => Self::Sampled { sample: only(&["sample_id"])?.id("sample_id")? },
            "Tested" => {
                let (property, value, sample) = read_tested(&only(&TESTED)?)?;
                Self::Tested { property, value, sample }
            }
            "Discharged" => Self::Discharged { volume: TicketVolume::read(only(&["quantity"])?.get("quantity")?)? },
            "Rejected" => Self::Rejected { reason: RejectReason::read(only(&["reason"])?.get("reason")?)? },
            "Returned" => {
                let f = only(&["mass_ug", "reason_code", "disposition"])?;
                Self::Returned {
                    mass_ug: f.mass("mass_ug")?,
                    reason: f.word("reason_code", &RETURN_REASONS)?,
                    disposition: ReturnDisposition::read(f.get("disposition")?)?,
                }
            }
            "Split" => Self::Split {
                children: only(&["children"])?.list("children", |value| {
                    let f = Fields::new(value, "a part", &["load_id", "mass_ug"])?;
                    Ok((f.id("load_id")?, f.mass("mass_ug")?))
                })?,
            },
            "Departed" => only(&[]).map(|_| Self::Departed)?,
            "Arrived" => only(&[]).map(|_| Self::Arrived)?,
            "PourStarted" => only(&[]).map(|_| Self::PourStarted)?,
            "Washed" => only(&[]).map(|_| Self::Washed)?,
            _ => return Err(bad(format!("no event has the name {name:?}"))),
        })
    }
}

/// What a code meant at a time.
#[must_use]
pub fn meant<'a>(mixes: &'a [MixCode], code: &str, at: ConcreteTime) -> Option<&'a MixDesign> {
    mixes.iter().find(|mix| mix.code == code && mix.valid.contains(&at)).map(|mix| &mix.design)
}

/// The refusal of a ticket that names no mix version. It says what the code meant that day, if it meant something.
fn no_version(code: Option<&str>, mixes: &[MixCode], at: ConcreteTime) -> WireDecodeError {
    let what = match code.map(|code| (code, meant(mixes, code, at))) {
        None => "the ticket names no mix version".to_owned(),
        Some((code, None)) => format!("the ticket names only the code {code:?}, which meant no design at that time"),
        Some((code, Some(design))) => {
            let version = design.version().digest().to_hex();
            format!("the ticket names only the code {code:?}; at that time it meant the mix version {version}")
        }
    };
    WireDecodeError::refused(RefusalCode::MixVersionMissing, what)
}

/// An event, when it happened, and the drum's turns since first contact, if they were read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stamped {
    /// The time and the turns.
    pub reading: LoadReading,
    /// The event.
    pub event: LoadEvent,
}

impl Stamped {
    pub(crate) fn json(&self) -> Json {
        let mut pairs = vec![
            ("at_us", num(self.reading.at.0)),
            ("revolutions", or_null(self.reading.revolutions)),
            ("event", Json::str(self.event.name())),
        ];
        pairs.extend(self.event.pairs());
        Json::obj(pairs)
    }

    fn read(value: &Json, mixes: &[MixCode]) -> Result<Self> {
        // Which other fields belong here depends on the event, and its reader knows them.
        let f = Fields { what: "an event", value };
        let at = f.time("at_us")?;
        let event = LoadEvent::read(&f.text("event")?, value, mixes, at)?;
        Ok(Self { reading: LoadReading { at, revolutions: f.maybe("revolutions", Fields::count)? }, event })
    }
}

/// One load, and what happened to it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadRecord {
    /// The load.
    pub load: LoadId,
    /// Its events, oldest first.
    pub events: Vec<Stamped>,
}

/// The loads of one world and the mixes that they are made to: a `FMT-LOADEV-1` document.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadBook {
    /// The kind of world.
    pub world: World,
    /// What the producer's mix codes meant, and when.
    pub mixes: Vec<MixCode>,
    /// The loads.
    pub loads: Vec<LoadRecord>,
}

impl LoadBook {
    /// The document, in the one form that decodes to this book.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let load = |record: &LoadRecord| {
            Json::obj(vec![
                ("load_id", num(record.load)),
                ("events", Json::Arr(record.events.iter().map(Stamped::json).collect())),
            ])
        };
        Json::obj(vec![
            ("schema", Json::str("FMT-LOADEV-1")),
            ("world", word(&WORLDS, &self.world)),
            ("mixes", Json::Arr(self.mixes.iter().map(MixCode::json).collect())),
            ("loads", Json::Arr(self.loads.iter().map(load).collect())),
        ])
    }

    /// Reads a document.
    ///
    /// # Errors
    ///
    /// Exit 8 for another form. 102 for a ticket without a discharge term, 175 or 172 for a number, 229 for a ticket
    /// without a mix version, and 230 for a mix code that means two designs at once.
    pub fn decode_json(text: &str) -> Result<Self> {
        Self::from_json(&parse_strict_json(text)?)
    }

    /// The same, from parsed JSON.
    ///
    /// # Errors
    ///
    /// As [`LoadBook::decode_json`].
    pub fn from_json(value: &Json) -> Result<Self> {
        let f = Fields::new(value, "FMT-LOADEV-1", &["schema", "world", "mixes", "loads"])?;
        if f.text("schema")? != "FMT-LOADEV-1" {
            return Err(bad("\"schema\" must be FMT-LOADEV-1"));
        }
        let world = f.word("world", &WORLDS)?;
        let mixes = f.list("mixes", MixCode::read)?;
        let mut by_date: Vec<_> = mixes.iter().collect();
        by_date.sort_by(|a, b| (&a.code, a.valid.start()).cmp(&(&b.code, b.valid.start())));
        for pair in by_date.windows(2) {
            if pair[0].code == pair[1].code && pair[1].valid.start() < pair[0].valid.end() {
                let what =
                    format!("the mix code {:?} has two meanings at {} us", pair[0].code, pair[1].valid.start().0);
                return Err(WireDecodeError::refused(RefusalCode::AliasOverwrite, what));
            }
        }
        let loads = f.list("loads", |value| {
            let f = Fields::new(value, "a load", &["load_id", "events"])?;
            Ok(LoadRecord { load: f.id("load_id")?, events: f.list("events", |event| Stamped::read(event, &mixes))? })
        })?;
        Ok(Self { world, mixes, loads })
    }
}
