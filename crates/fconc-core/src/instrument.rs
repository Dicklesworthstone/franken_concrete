//! How far a federal rule, a law or a standard had got on a day, what had moved its days, and what binds because of it
//! (plan §23.3 ADR-REG-01 and -02, §23.5 INV-REG-1 to -4, BD-035).
//!
//! A stage alone does not say what binds. A rule can be final and stayed while an older one still counts; it can bind in
//! steps; a document that binds nobody can stand in a contract. So a [`Status`] keeps apart the stage, the changes that
//! moved a day or an edition, what is pending, and for each [`Duty`] what binds, by [`crate::status`]: a duty holds if
//! one of its paths does, and a path holds if everything it needs does. What is announced or proposed only stands in
//! `watch`, a pause in enforcement in `paused`, and a missing fact leaves the answer open.
//!
//! The facts come from a table that `tools/twin/status_table.py` builds from documents. That program reads them on its
//! own, and `tests/instrument.rs` compares the two. Whether anybody keeps to a rule is no question here.

use std::collections::BTreeSet;

use crate::blake3::hash_bytes;
use crate::gaterec::json::Json;
use crate::ids::{IdMint, Source};
use crate::status::{
    Absent, CondInput, Condition, IndeterminateReason, InstrumentRef, Known, LegalStage, Tri, binds_of,
};
use crate::time::{CalendarRef, CivilDate, ConcreteTime};

/// Stands for a day that will not come. It sorts after every day.
const NEVER: &str = "never";
const STAGES: [(&str, LegalStage); 9] = [
    ("Planned", LegalStage::Planned),
    ("Proposed", LegalStage::Proposed),
    ("Final", LegalStage::Final),
    ("Effective", LegalStage::Effective),
    ("Vacated", LegalStage::Vacated),
    ("Repealed", LegalStage::Repealed),
    ("Withdrawn", LegalStage::Withdrawn),
    ("Superseded", LegalStage::Superseded),
    ("Voluntary", LegalStage::Voluntary),
];
const SAYS: [(&str, Says); 8] = [
    ("met_from", Says::MetFrom),
    ("met_until", Says::MetUntil),
    ("stayed_from", Says::Stayed),
    ("paused_from", Says::Paused),
    ("voluntary", Says::Voluntary),
    ("outside", Says::Outside),
    ("absent", Says::Absent),
    ("edition", Says::Edition),
];

/// The document that says something, and its words.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cited<'a> {
    /// The document's id in the table.
    pub doc: &'a str,
    /// Its words.
    pub quote: &'a str,
}

/// A stage that an instrument reached or was to reach.
#[derive(Clone, Copy, Debug)]
pub struct Reached<'a> {
    /// The day from which that could be known.
    pub known: &'a str,
    /// The stage's name.
    pub name: &'a str,
    /// The stage.
    pub stage: LegalStage,
    /// The day on which it begins, or "never" where a document took the day back.
    pub from: &'a str,
    /// What says so.
    pub source: Cited<'a>,
}

/// Something that moved a day or an edition without changing the stage.
#[derive(Clone, Copy, Debug)]
pub struct Change<'a> {
    /// The day from which it could be known.
    pub known: &'a str,
    /// One of the plan's modifiers, by name.
    pub kind: &'a str,
    /// What it is about; of changes about the same thing, the last one that has begun counts.
    pub about: &'a str,
    /// The first day on which it counts.
    pub from: &'a str,
    /// The first day on which it is over.
    pub until: Option<&'a str>,
    /// In a sentence.
    pub says: &'a str,
    /// What says so, or none if no document could be stored.
    pub source: Option<Cited<'a>>,
}

/// One way in which a duty can hold.
#[derive(Clone, Debug)]
pub struct Route<'a> {
    /// The plan's name for the kind of path.
    pub kind: &'a str,
    /// What the path runs through, where a duty has more than one.
    pub name: Option<&'a str>,
    /// The places of its conditions in [`Instruments::conditions`]. All must hold.
    pub needs: Vec<usize>,
}

/// What an instrument asks or grants.
#[derive(Clone, Debug)]
pub struct Duty<'a> {
    /// Its name in the instrument.
    pub id: &'a str,
    /// What is asked or granted.
    pub asks: &'a str,
    /// Of whom, or to whom.
    pub who: &'a str,
    /// The paths. One that holds is enough.
    pub routes: Vec<Route<'a>>,
}

/// A rule, a law or a standard.
#[derive(Clone, Debug)]
pub struct Instrument<'a> {
    /// Its name in the table.
    pub id: &'a str,
    /// The plan's number for it.
    pub case: &'a str,
    /// Its name.
    pub name: &'a str,
    /// Where it stands.
    pub cite: &'a str,
    /// The day from which the table tells its story.
    pub first: &'a str,
    /// Its stages.
    pub stages: Vec<Reached<'a>>,
    /// Its changes.
    pub changes: Vec<Change<'a>>,
    /// Its duties.
    pub duties: Vec<Duty<'a>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Says {
    MetFrom,
    MetUntil,
    Stayed,
    Paused,
    Voluntary,
    Outside,
    Absent,
    Edition,
}

/// What a document says about a condition, or what would have to be known.
#[derive(Clone, Copy, Debug)]
pub struct Fact<'a> {
    /// The day from which it could be known.
    pub known: &'a str,
    says: Says,
    /// A day, or the words for what is missing.
    pub value: &'a str,
    /// What says so.
    pub source: Option<Cited<'a>>,
}

/// Something that paths rest on.
#[derive(Clone, Debug)]
pub struct Needed<'a> {
    /// Its name in the table.
    pub id: &'a str,
    /// In a sentence.
    pub what: &'a str,
    facts: Vec<Fact<'a>>,
}

/// An action that was announced or proposed.
#[derive(Clone, Debug)]
pub struct Pending<'a> {
    /// The day from which it could be known.
    pub known: &'a str,
    /// Planned or Proposed.
    pub stage: &'a str,
    /// What it would change.
    pub says: &'a str,
    /// What says so.
    pub source: Cited<'a>,
    /// The day on which it was finished or dropped.
    pub closed: Option<&'a str>,
    instruments: Vec<&'a str>,
    /// The places of the conditions that it would end.
    pub ends: Vec<usize>,
    /// The places of the conditions that it would word anew.
    pub rewrites: Vec<usize>,
}

/// The table that `fconc reg status` is compiled with.
#[derive(Clone, Debug)]
pub struct Instruments<'a> {
    calendar: CalendarRef,
    /// The first day about which anything is told.
    pub first: &'a str,
    /// The last day on which the documents were looked through.
    pub checked: &'a str,
    /// The instruments.
    pub instruments: Vec<Instrument<'a>>,
    /// What their paths rest on.
    pub conditions: Vec<Needed<'a>>,
    /// What is or was pending.
    pub pending: Vec<Pending<'a>>,
}

/// A pending action that is taken as final from a day, for the sake of the question.
#[derive(Clone, Copy, Debug)]
pub struct Supposed<'t> {
    /// The action.
    pub action: &'t Pending<'t>,
    /// The day.
    pub from: &'t str,
}

/// A condition on a day.
#[derive(Clone, Copy, Debug)]
pub struct Stands<'t> {
    /// The condition.
    pub needed: &'t Needed<'t>,
    /// Whether it holds.
    pub value: Tri,
    /// The last document about it that was known.
    pub basis: Option<Cited<'t>>,
}

/// A duty on a day.
#[derive(Clone, Debug)]
pub struct Holds<'t> {
    /// The duty.
    pub duty: &'t Duty<'t>,
    /// Whether it holds.
    pub binds: Tri,
    /// Each path's value with its conditions; none before the instrument's first day.
    pub routes: Vec<(&'t Route<'t>, Tri, Vec<Stands<'t>>)>,
    /// What would have to be known where the answer is open.
    pub needs: Vec<&'t str>,
    /// The document that says that nobody enforces it.
    pub paused: Option<Cited<'t>>,
    /// What is pending about it.
    pub watch: Vec<&'t Pending<'t>>,
    /// The next day on which `binds` differs, by what is known.
    pub next: Option<(&'t str, Tri)>,
}

/// An instrument on a day.
#[derive(Clone, Debug)]
pub struct Status<'t> {
    /// The instrument.
    pub instrument: &'t Instrument<'t>,
    /// The stage that began last.
    pub stage: Option<&'t Reached<'t>>,
    /// The changes that counted.
    pub changes: Vec<&'t Change<'t>>,
    /// The actions about it that were pending.
    pub pending: Vec<&'t Pending<'t>>,
    /// Its duties.
    pub duties: Vec<Holds<'t>>,
}

fn text<'a>(row: &'a Json, key: &str) -> Result<&'a str, String> {
    optional(row, key)?.ok_or_else(|| format!("{key} is missing"))
}

fn optional<'a>(row: &'a Json, key: &str) -> Result<Option<&'a str>, String> {
    match row.get(key) {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Str(text)) => Ok(Some(text)),
        Some(_) => Err(format!("{key} is no text")),
    }
}

fn list<'a>(row: &'a Json, key: &str) -> Result<&'a [Json], String> {
    match row.get(key) {
        Some(Json::Arr(rows)) => Ok(rows),
        _ => Err(format!("{key} is no list")),
    }
}

/// Every row of a list, read by `read`.
fn each<'a, T>(row: &'a Json, key: &str, read: impl Fn(&'a Json) -> Result<T, String>) -> Result<Vec<T>, String> {
    list(row, key)?.iter().map(read).collect()
}

fn word(value: &Json) -> Result<&str, String> {
    if let Json::Str(text) = value { Ok(text) } else { Err("a name is no text".to_owned()) }
}

fn cited(row: &Json) -> Result<Option<Cited<'_>>, String> {
    Ok(optional(row, "doc")?.zip(optional(row, "quote")?).map(|(doc, quote)| Cited { doc, quote }))
}

fn sourced(row: &Json) -> Result<Cited<'_>, String> {
    cited(row)?.ok_or_else(|| "a fact has no document".to_owned())
}

/// The places of the conditions that a list names.
fn places(row: &Json, key: &str, names: &[&str]) -> Result<Vec<usize>, String> {
    let place = |name: &str| names.iter().position(|other| *other == name).ok_or_else(|| format!("no {name}"));
    each(row, key, |value| place(word(value)?))
}

fn date(calendar: CalendarRef, iso: &str) -> Option<CivilDate> {
    let shaped = |(n, byte): (usize, u8)| if n == 4 || n == 7 { byte == b'-' } else { byte.is_ascii_digit() };
    if iso.len() != 10 || !iso.bytes().enumerate().all(shaped) {
        return None;
    }
    CivilDate::new(iso[..4].parse().ok()?, iso[5..7].parse().ok()?, iso[8..].parse().ok()?, calendar).ok()
}

impl<'a> Instruments<'a> {
    /// Reads the table.
    ///
    /// # Errors
    /// What is wrong with a table that `tools/twin/status_table.py` did not make.
    pub fn read(table: &'a Json) -> Result<Self, String> {
        let source = IdMint::new(1).and_then(|mut mint| mint.mint::<Source>()).map_err(|error| format!("{error:?}"))?;
        let calendar = CalendarRef::Publisher(source);
        let day = |row: &'a Json, key: &str| {
            let iso = text(row, key)?;
            if iso == NEVER || date(calendar, iso).is_some() { Ok(iso) } else { Err(format!("{iso:?} is no day")) }
        };
        let conditions = each(table, "conditions", |row| {
            let facts = each(row, "facts", |fact| {
                let name = text(fact, "says")?;
                let says = SAYS.iter().find(|(other, _)| *other == name).ok_or_else(|| format!("no {name}"))?.1;
                let open = matches!(says, Says::Absent | Says::Edition);
                let value = if open { text(fact, "value")? } else { day(fact, "value")? };
                Ok(Fact { known: day(fact, "known")?, says, value, source: cited(fact)? })
            })?;
            Ok(Needed { id: text(row, "id")?, what: text(row, "what")?, facts })
        })?;
        let names: Vec<&str> = conditions.iter().map(|one| one.id).collect();
        let instruments = each(table, "instruments", |row| {
            let stages = each(row, "stages", |fact| {
                let name = text(fact, "stage")?;
                let stage = STAGES.iter().find(|(other, _)| *other == name).ok_or_else(|| format!("no {name}"))?.1;
                let (known, from) = (day(fact, "known")?, day(fact, "from")?);
                Ok(Reached { known, name, stage, from, source: sourced(fact)? })
            })?;
            let changes = each(row, "changes", |fact| {
                Ok(Change {
                    known: day(fact, "known")?,
                    kind: text(fact, "kind")?,
                    about: text(fact, "about")?,
                    from: day(fact, "from")?,
                    until: optional(fact, "until")?.map(|_| day(fact, "until")).transpose()?,
                    says: text(fact, "says")?,
                    source: cited(fact)?,
                })
            })?;
            let duties = each(row, "duties", |duty| {
                let routes = each(duty, "paths", |path| {
                    let needs = places(path, "needs", &names)?;
                    Ok(Route { kind: text(path, "kind")?, name: optional(path, "route")?, needs })
                })?;
                Ok(Duty { id: text(duty, "id")?, asks: text(duty, "asks")?, who: text(duty, "who")?, routes })
            })?;
            Ok(Instrument {
                id: text(row, "id")?,
                case: text(row, "case")?,
                name: text(row, "name")?,
                cite: text(row, "cite")?,
                first: day(row, "first")?,
                stages,
                changes,
                duties,
            })
        })?;
        let pending = each(table, "pending", |row| {
            Ok(Pending {
                known: day(row, "known")?,
                stage: text(row, "stage")?,
                says: text(row, "says")?,
                source: sourced(row)?,
                closed: optional(row, "closed")?.map(|_| day(row, "closed")).transpose()?,
                instruments: each(row, "instruments", word)?,
                ends: places(row, "ends", &names)?,
                rewrites: places(row, "rewrites", &names)?,
            })
        })?;
        let (first, checked) = (day(table, "first")?, day(table, "checked")?);
        Ok(Self { calendar, first, checked, instruments, conditions, pending })
    }

    /// Whether these are the letters of a day, as in 2026-12-28.
    #[must_use]
    pub fn is_day(&self, iso: &str) -> bool {
        date(self.calendar, iso).is_some()
    }

    fn day(&self, iso: &str) -> CivilDate {
        date(self.calendar, iso).expect("a day was checked before")
    }

    /// Only the order of the times at which something was known counts, so a day's digits will do.
    fn moment(&self, iso: &str) -> ConcreteTime {
        let day = self.day(iso);
        ConcreteTime::from_micros(i64::from(day.year()) * 10_000 + i64::from(day.month()) * 100 + i64::from(day.day()))
    }

    /// The actions that were known and not finished on a day.
    pub fn open(&self, record: &str) -> impl Iterator<Item = &Pending<'a>> {
        self.pending
            .iter()
            .filter(move |action| action.known <= record && action.closed.is_none_or(|closed| closed > record))
    }

    /// Whether a condition holds on a day, by what was known on a day.
    fn holds(&self, needed: &Needed, valid: &str, record: &str, ended: Option<&str>) -> Tri {
        let (mut from, mut until) = (None, None);
        let mut inputs = Vec::new();
        let mut edition = false;
        for fact in needed.facts.iter().filter(|fact| fact.known <= record) {
            let recorded = self.moment(fact.known);
            let stage = |stage, day| CondInput::Stage { stage, from: self.day(day) };
            let told: Vec<CondInput> = match fact.says {
                Says::MetFrom | Says::MetUntil => {
                    // A later word governs, but an earlier end would still count, so both days are told again.
                    let last = if fact.says == Says::MetFrom { &mut from } else { &mut until };
                    *last = Some(fact.value);
                    let ends = until.filter(|day| *day != NEVER).map(|day| stage(LegalStage::Superseded, day));
                    from.map(|day| stage(LegalStage::Effective, day)).into_iter().chain(ends).collect()
                }
                Says::Outside => vec![stage(LegalStage::Withdrawn, fact.value)],
                Says::Voluntary => vec![stage(LegalStage::Voluntary, fact.value)],
                Says::Stayed => vec![CondInput::Stay { from: self.day(fact.value), to: None, verified: true }],
                Says::Absent => vec![CondInput::EvidenceAbsent(Absent::NoHashedSource)],
                Says::Edition => {
                    edition = true;
                    Vec::new()
                }
                Says::Paused => Vec::new(),
            };
            inputs.extend(told.into_iter().map(|input| Known { input, recorded }));
        }
        if let Some(day) = ended {
            let input = CondInput::Repeal { effective: self.day(day) };
            inputs.push(Known { input, recorded: self.moment(record) });
        }
        let condition = Condition { instrument: InstrumentRef(hash_bytes(needed.id.as_bytes())), inputs };
        match condition.at(&self.day(valid), self.moment(record)) {
            Tri::Indeterminate(_) if edition => Tri::Indeterminate(IndeterminateReason::Edition),
            value => value,
        }
    }

    fn stands<'t>(&'t self, place: usize, valid: &str, record: &str, supposed: Option<Supposed>) -> Stands<'t> {
        let needed = &self.conditions[place];
        let ended = supposed.filter(|one| one.action.ends.contains(&place)).map(|one| one.from);
        let mut known = needed.facts.iter().filter(|fact| fact.known <= record && fact.says != Says::Paused).rev();
        let basis = known.find_map(|fact| fact.source);
        Stands { needed, value: self.holds(needed, valid, record, ended), basis }
    }

    /// A duty on a day of its instrument's story.
    fn told<'t>(&'t self, duty: &'t Duty<'t>, valid: &str, record: &str, supposed: Option<Supposed>) -> Holds<'t> {
        let routes: Vec<_> = duty
            .routes
            .iter()
            .map(|route| {
                let found: Vec<Stands> =
                    route.needs.iter().map(|place| self.stands(*place, valid, record, supposed)).collect();
                let value = binds_of(&[found.iter().map(|one| one.value).collect::<Vec<_>>()]);
                (route, value, found)
            })
            .collect();
        let binds = binds_of(&routes.iter().map(|(_, value, _)| vec![*value]).collect::<Vec<_>>());
        let places: BTreeSet<usize> = duty.routes.iter().flat_map(|route| route.needs.iter().copied()).collect();
        let facts = places.iter().flat_map(|place| &self.conditions[*place].facts);
        let known: Vec<&Fact> = facts.filter(|fact| fact.known <= record).collect();
        let paused = known.iter().rev().find(|fact| fact.says == Says::Paused && fact.value <= valid);
        let open = known.iter().filter(|fact| matches!(fact.says, Says::Absent | Says::Edition));
        Holds {
            duty,
            binds,
            routes,
            needs: open.filter(|_| matches!(binds, Tri::Indeterminate(_))).map(|fact| fact.value).collect(),
            paused: paused.and_then(|fact| fact.source),
            watch: self
                .open(record)
                .filter(|action| action.ends.iter().chain(&action.rewrites).any(|place| places.contains(place)))
                .collect(),
            next: None,
        }
    }

    /// The next day on which a duty binds otherwise, by what is known.
    fn next<'t>(
        &'t self,
        now: &Holds<'t>,
        valid: &str,
        record: &str,
        supposed: Option<Supposed<'t>>,
    ) -> Option<(&'t str, Tri)> {
        let needs = now.duty.routes.iter().flat_map(|route| &route.needs);
        let known = needs.flat_map(|place| &self.conditions[*place].facts).filter(|fact| fact.known <= record);
        let dated = known.filter(|fact| !matches!(fact.says, Says::Absent | Says::Edition | Says::Paused));
        let days: BTreeSet<&str> = dated.map(|fact| fact.value).chain(supposed.map(|one| one.from)).collect();
        let mut later = days.into_iter().filter(|day| *day > valid && *day != NEVER);
        later.find_map(|day| {
            let then = self.told(now.duty, day, record, supposed).binds;
            (then != now.binds).then_some((day, then))
        })
    }

    /// An instrument on the day `valid`, by what was known on the day `record`; both must be days ([`Self::is_day`]).
    ///
    /// Before the instrument's first day nothing is told of it: it has no stage, and every duty is open.
    #[must_use]
    pub fn status<'t>(
        &'t self,
        instrument: &'t Instrument<'t>,
        valid: &str,
        record: &str,
        supposed: Option<Supposed<'t>>,
    ) -> Status<'t> {
        let told = valid >= instrument.first;
        // The last word on each stage's day; of the stages that have begun, the one that began last, and of two that
        // began on one day the one further on.
        let last = |fact: &&Reached| {
            let mut later = instrument.stages.iter().filter(|other| other.stage == fact.stage && other.known <= record);
            later.next_back().is_some_and(|other| std::ptr::eq(other, *fact))
        };
        let begun = instrument.stages.iter().filter(|fact| told && fact.from <= valid).filter(last);
        let stage = begun.max_by_key(|fact| (fact.from, fact.stage));
        let counts = |change: &&Change| {
            let mut same = instrument.changes.iter().filter(|other| {
                (other.kind, other.about) == (change.kind, change.about) && other.known <= record && other.from <= valid
            });
            let newest = same.next_back().is_some_and(|other| std::ptr::eq(other, *change));
            newest && change.until.is_none_or(|until| valid < until)
        };
        let pending = |action: &&Pending| {
            let over = action.closed.filter(|closed| *closed <= record);
            action.instruments.contains(&instrument.id)
                && action.known <= record
                && action.known <= valid
                && over.is_none_or(|closed| valid < closed)
        };
        let duties = instrument.duties.iter().map(|duty| {
            let mut now = self.told(duty, valid, record, supposed);
            if told {
                now.next = self.next(&now, valid, record, supposed);
            } else {
                now.binds = Tri::Indeterminate(IndeterminateReason::MissingFacts);
                (now.routes, now.needs, now.paused) = (Vec::new(), Vec::new(), None);
            }
            now
        });
        Status {
            instrument,
            stage,
            changes: instrument.changes.iter().filter(|_| told).filter(counts).collect(),
            pending: self.pending.iter().filter(|_| told).filter(pending).collect(),
            duties: duties.collect(),
        }
    }
}
