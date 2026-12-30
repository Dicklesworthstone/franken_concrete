//! Which federal rules a cement plant or a ready-mixed concrete plant is under on a day, as it was known on a day (plan
//! §23.7, §44.44, BD-131).
//!
//! `registries/regulatory_status.toml` holds the rules, each fact with its document, and `tools/twin/rules_table.py`
//! makes `archive/twin/rules.json` of it, which is compiled in. This module turns a rule's facts into the conditions of
//! `fconc_core::status` and asks that what binds by its dates. Then it asks whom the rule means: which waste the kiln
//! burns, whether it was modified, and which of two limits on dust counts. `tools/twin/rules_table.py` works the same
//! answers out from the dates alone, and `tests/reg_binding.rs` holds this module to them.

use super::plants::{field, items, text};
use super::{CliError, options};
use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_core::ids::{IdMint, Source};
use fconc_core::refusal::RefusalCode;
use fconc_core::status::{
    Binding, CondInput, Condition, DependencyPath, Enforcement, IndeterminateReason, InstrumentRef, Known, LegalStage,
    Obligation, PathKind, Pause, Tri, and3,
};
use fconc_core::time::{CalendarRef, CivilDate, ConcreteTime};
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;
use std::collections::BTreeSet;

const TABLE: &str = include_str!("../../../../archive/twin/rules.json");
const VALUED: [&str; 7] = ["site", "valid", "record", "kiln-begun", "kiln-modified", "burns-waste", "rule"];
/// What stands for every ready-mixed concrete plant: these rules ask nothing about a single one.
const READY_MIX: &str = "ready-mix";
/// The subject of the rules on silica dust.
const SILICA: &str = "silica dust at work";
/// The last class of kilns has no end.
const OPEN: &str = "9999-12-31";
/// The days on which the yearly report is due: March 31, or the Monday after if that is a Sunday or a Saturday.
const USUAL: [&str; 3] = ["03-31", "04-01", "04-02"];
const MISSING: Tri = Tri::Indeterminate(IndeterminateReason::MissingFacts);
const LIMITATION: &str = "This says what a rule asks and on whom it falls, never whether a plant complies. A plant's permit and its state can ask for more, and neither is here. Left out are the limits on opacity, on clinker coolers, dryers, mills and open piles of clinker, what a kiln has to do while it starts and stops, and all duties to monitor and test. A kiln that burns hazardous waste has limits of its own (40 CFR 63 subpart EEE), and so has one that burns other solid waste (40 CFR 60 subparts CCCC and DDDD); those are not here. EPA's first version of the latter, of March 21, 2011, which a court put in force in January 2012 and EPA replaced in February 2013, is left out too: for a day between, it could have taken such a kiln out of the limits shown. From June 14, 1999, to June 14, 2002, an old kiln is shown under the older of two dust limits, until it had to meet the newer; the text can also be read so that the older one fell away at once. A limit binds a new kiln from the day it starts, if that is later than the day given. `site` shows EPA's record of today; for an earlier day it is assumed that the plant was the same. EPA lists the rule for cement kilns under its program for major sources or under the one for smaller ones, and that is how the two are told apart here. The dates come from the Federal Register's own web edition, which is not the official one; `sources` and each document carry the address and a digest. Silica: a cement plant is in MSHA's register of mines, and its limit is MSHA's; a plant for ready-mixed concrete is OSHA's. A cement terminal away from the plant is not in this table. Drivers have more limits than the one here; `fconc dispatch hos` works those out. This is no legal advice.";

/// What is not known about a kiln or a plant and decides about a rule: its place in the list, and its words.
type Needs = BTreeSet<(u8, String)>;
const BEGUN: (u8, &str) = (0, "the day on which work on the kiln began (--kiln-begun)");
const WORK: (u8, &str) =
    (1, "the day of the last change to the kiln that raised what it gives off, if there was one (--kiln-modified)");
const KILN: (u8, &str) = (2, "whether the plant has a kiln: none is reported to EPA");
const BURNS: (u8, &str) = (3, "which waste the kiln burns, if any (--burns-waste)");
const LEAVES: u8 = 4;
const CLASS: (u8, &str) = (5, "whether the plant is a major source of hazardous air pollutants");
const MEETS: u8 = 6;
const ONLY: u8 = 7;

/// What burning a waste does to a rule for a kiln.
enum Waste<'a> {
    Under,
    Left,
    /// It hangs on something else.
    Hangs(&'a str),
}

/// How a rule stands for a kiln on a day.
struct Stand<'a> {
    binds: bool,
    needs: Needs,
    /// The day of work on the kiln that counts: when it was begun, or modified.
    counts: &'a str,
    /// Whether it counts only if there was a change that nobody told of.
    unknown: bool,
    /// The rules whose limit on the same thing counts instead, or will once it is met.
    to: Vec<&'a str>,
}

/// What a person asks.
struct Question<'a> {
    table: &'a Json,
    calendar: CalendarRef,
    valid: &'a str,
    record: &'a str,
    /// The plant's row, or none for ready-mixed concrete.
    site: Option<&'a Json>,
    begun: Option<&'a str>,
    /// The day of the last change that raised what the kiln gives off, or "no".
    modified: Option<&'a str>,
    /// "hazardous", "other" or "no".
    burns: Option<&'a str>,
    rule: Option<&'a str>,
}

/// A value that the table leaves null where nothing is known.
fn given<'a>(row: &'a Json, key: &str) -> Option<&'a str> {
    match field(row, key) {
        Json::Null => None,
        value => Some(text(value)),
    }
}

fn is_true(row: &Json, key: &str) -> bool {
    field(row, key) == &Json::Bool(true)
}

pub(super) fn date(calendar: CalendarRef, iso: &str) -> Option<CivilDate> {
    let shaped = |(n, byte): (usize, u8)| if n == 4 || n == 7 { byte == b'-' } else { byte.is_ascii_digit() };
    if iso.len() != 10 || !iso.bytes().enumerate().all(shaped) {
        return None;
    }
    CivilDate::new(iso[..4].parse().ok()?, iso[5..7].parse().ok()?, iso[8..].parse().ok()?, calendar).ok()
}

/// The days from the first one of 1970 to a later one.
fn days_since_1970(date: &CivilDate) -> i64 {
    let early = i64::from(date.month() <= 2);
    // A year that begins in March, so that the leap day is its last.
    let (year, month) = (i64::from(date.year()) - early, i64::from(date.month()) + 12 * early - 3);
    let days = 365 * year + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + i64::from(date.day()) - 1;
    days - 719_468
}

/// The first moment of a day of 1970 or later, by UTC.
pub(super) fn midnight(date: &CivilDate) -> ConcreteTime {
    ConcreteTime::from_micros(days_since_1970(date) * 86_400_000_000)
}

/// One thing that is not known.
fn need((place, words): (u8, &str)) -> (u8, String) {
    (place, words.to_owned())
}

/// Whether a rule or a fact is about kilns begun on a day.
fn covers(row: &Json, begun: &str) -> bool {
    given(row, "begun_after").is_none_or(|limit| limit < begun)
        && given(row, "begun_upto").is_none_or(|limit| begun <= limit)
}

fn instrument(name: &str) -> InstrumentRef {
    InstrumentRef(hash_bytes(name.as_bytes()))
}

/// How a value of three stands in an answer, and why if it is open.
pub(super) fn wire(value: Tri) -> (Json, Json) {
    match value {
        Tri::Yes => (Json::str("Yes"), Json::Null),
        Tri::No => (Json::str("No"), Json::Null),
        Tri::Indeterminate(reason) => (Json::str("Indeterminate"), Json::str(reason.wire())),
    }
}

pub(super) fn or_null(value: Option<&str>) -> Json {
    value.map_or(Json::Null, Json::str)
}

/// The one value that all have, if they have one.
fn shared<'a>(mut values: impl Iterator<Item = Option<&'a str>>) -> Option<&'a str> {
    let first = values.next()??;
    values.all(|value| value == Some(first)).then_some(first)
}

impl<'a> Question<'a> {
    fn day(&self, iso: &str) -> CivilDate {
        date(self.calendar, iso).expect("the table's days are days")
    }

    fn who(&self) -> &'static str {
        if self.site.is_some() { "cement-plant" } else { READY_MIX }
    }

    /// The facts about a rule that were known, with their places in the table.
    fn facts(&self, rule: &'a Json) -> impl Iterator<Item = (usize, &'a Json)> {
        items(field(rule, "facts")).iter().enumerate().filter(|(_, fact)| text(field(fact, "known")) <= self.record)
    }

    /// The proposals on a subject that were made and not yet answered.
    fn proposals(&self, topic: &Json) -> impl Iterator<Item = &'a Json> {
        items(field(self.table, "proposals")).iter().filter(move |row| {
            text(field(row, "known")) <= self.record
                && given(row, "closed").is_none_or(|closed| closed > self.record)
                && given(row, "who").is_none_or(|who| who == self.who())
                && items(field(row, "topics")).contains(topic)
        })
    }

    /// What a rule says to kilns begun on one day. When a date changes, the whole state is told again with the day on
    /// which that became known: to `status`, a later word governs, but an earlier end would still count. A rule that
    /// came back after its end is a second path. Each proposal is a path of its own that never binds.
    fn obligation(&self, rule: &'a Json, begun: &str) -> Obligation {
        let mut spells: Vec<Vec<Known>> = vec![Vec::new()];
        let mut pauses = Vec::new();
        let (mut from, mut until) = (None, None);
        for (_, fact) in self.facts(rule).filter(|(_, fact)| covers(fact, begun)) {
            let known = self.day(text(field(fact, "known")));
            let recorded = midnight(&known);
            if is_true(fact, "again") {
                spells.push(Vec::new());
                (from, until) = (None, None);
            }
            let inputs = spells.last_mut().expect("there is always a first");
            let (start, end) = (given(fact, "met_from"), given(fact, "met_until"));
            if start.is_some() || end.is_some() {
                (from, until) = (start.or(from), end.or(until));
                let ends = until.filter(|end| *end != "never");
                for (day, stage) in [(from, LegalStage::Effective), (ends, LegalStage::Superseded)] {
                    inputs.extend(
                        day.map(|day| Known { input: CondInput::Stage { stage, from: self.day(day) }, recorded }),
                    );
                }
            }
            if let Some(day) = given(fact, "stayed_from") {
                let input = CondInput::Stay { from: self.day(day), to: None, verified: true };
                inputs.push(Known { input, recorded });
            }
            if let Some(day) = given(fact, "paused_from") {
                pauses.push(Pause { source: instrument(text(field(fact, "doc"))), from: self.day(day), recorded });
            }
            if is_true(fact, "dropped") {
                inputs.push(Known { input: CondInput::Stage { stage: LegalStage::Withdrawn, from: known }, recorded });
            }
        }
        let path = |name: &str, inputs| DependencyPath {
            kind: PathKind::Primary,
            conditions: vec![Condition { instrument: instrument(name), inputs }],
        };
        let mut paths: Vec<DependencyPath> = spells
            .into_iter()
            .filter(|spell| !spell.is_empty())
            .map(|spell| path(text(field(rule, "id")), spell))
            .collect();
        for proposal in self.proposals(field(rule, "topic")) {
            let known = self.day(text(field(proposal, "known")));
            let recorded = midnight(&known);
            let input = CondInput::Stage { stage: LegalStage::Proposed, from: known };
            paths.push(path(text(field(proposal, "doc")), vec![Known { input, recorded }]));
        }
        Obligation { paths, pauses }
    }

    fn binding(&self, rule: &'a Json, begun: &str, on: &str) -> Binding {
        self.obligation(rule, begun).binding_at(&self.day(on), midnight(&self.day(self.record)))
    }

    /// Whether a rule's dates let it bind kilns begun on a day.
    fn dates(&self, rule: &'a Json, begun: &str, on: &str) -> bool {
        covers(rule, begun) && self.binding(rule, begun, on).binds == Tri::Yes
    }

    /// The classes of kilns, each by the last day that is too early for it and by its own last day.
    fn classes(&self) -> impl Iterator<Item = (&'a str, &'a str)> {
        let limits = items(field(self.table, "limits")).iter().map(text);
        std::iter::once("").chain(limits.clone()).zip(limits.chain([OPEN]))
    }

    /// The classes of kilns that can be there: one day of beginning for each.
    fn kinds(&self) -> Vec<&'a str> {
        if let Some(begun) = self.begun {
            return vec![begun];
        }
        self.classes().filter(|(after, _)| *after < self.valid).map(|(_, upto)| upto).collect()
    }

    fn rows(&self, name: &str) -> &'a [Json] {
        items(field(self.table, name))
    }

    /// The rows of a list that were known and hold on a day.
    fn told(&self, name: &str, on: &str) -> impl Iterator<Item = &'a Json> {
        self.rows(name)
            .iter()
            .filter(move |row| text(field(row, "known")) <= self.record && text(field(row, "from")) <= on)
    }

    /// What burning a waste does to a rule for a kiln.
    fn waste(&self, rule: &Json, begun: &str, on: &str, burning: &str) -> Waste<'a> {
        // "no" comes after every day.
        let modified = |row: &Json| {
            given(row, "modified_after").zip(self.modified).is_some_and(|(after, day)| after < day && day <= on)
        };
        let about = self.told("leaves", on).filter(|row| {
            text(field(rule, "id")).starts_with(text(field(row, "rules")))
                && text(field(row, "waste")) == burning
                && (modified(row) || covers(row, begun))
        });
        about.last().map_or(Waste::Under, |row| {
            if given(row, "by").is_some_and(|by| by <= on) {
                Waste::Left
            } else {
                Waste::Hangs(text(field(row, "needs")))
            }
        })
    }

    /// Whether a rule means a kiln begun on `begun`, whatever other rules say: what must be known for that, the day of
    /// work that counts, and whether that work is a change that nobody told of.
    fn falls(&self, rule: &'a Json, begun: &'a str, on: &str, burning: &str) -> Option<(Needs, &'a str, bool)> {
        let mut needs = Needs::new();
        let work = given(rule, "work");
        let only = work == Some("only");
        let (counts, unknown) = if !only && self.dates(rule, begun, on) {
            (begun, false)
        } else if work.is_none() || (only && covers(rule, begun)) {
            return None;
        } else {
            let tried = match self.modified {
                // A kiln was not modified before the day on which it was.
                Some(day) => Vec::from_iter((day <= on).then_some(day)),
                None => {
                    needs.insert(need(WORK));
                    let later = self.classes().filter(|(after, upto)| *upto > begun && *after < self.valid);
                    later.map(|(_, upto)| upto).collect()
                }
            };
            (tried.into_iter().find(|day| self.dates(rule, day, on))?, self.modified.is_none())
        };
        if let Some(site) = self.site {
            if is_true(rule, "kiln") && !is_true(site, "kiln") && self.begun.is_none() {
                needs.insert(need(KILN));
            }
            match self.waste(rule, begun, on, burning) {
                Waste::Under => {}
                Waste::Left => return None,
                Waste::Hangs(words) => {
                    needs.insert(need((LEAVES, words)));
                }
            }
            if is_true(rule, "major") {
                match given(site, "source") {
                    Some("area") => return None,
                    Some("major") => {}
                    _ => {
                        needs.insert(need(CLASS));
                    }
                }
            }
        }
        if let Some(fact) = given(rule, "only_if") {
            needs.insert((ONLY, format!("whether {fact}")));
        }
        Some((needs, counts, unknown))
    }

    /// How a rule stands for a kiln: as it does for each waste that it may burn, if that is all the same.
    fn stands(&self, rule: &'a Json, begun: &'a str, on: &str) -> Stand<'a> {
        let listed = self.site.into_iter().flat_map(|site| items(field(site, "waste")));
        let may = listed.map(|code| if text(code) == "CAAMACTEEE" { "hazardous" } else { "other" });
        let wastes: Vec<&str> = match self.burns {
            Some(waste) => vec![waste],
            None => std::iter::once("no").chain(may).collect(),
        };
        let mut cases: Vec<Stand> = wastes.iter().map(|waste| self.stands_if(rule, begun, on, waste)).collect();
        let bound = cases.iter().filter(|case| case.binds);
        let mut needs: Needs = bound.flat_map(|case| case.needs.iter().cloned()).collect();
        if cases.iter().any(|case| case.binds != cases[0].binds || case.needs != cases[0].needs) {
            needs.insert(need(BURNS));
        }
        let to = cases.iter().flat_map(|case| case.to.iter().copied()).collect();
        let first = cases.iter().position(|case| case.binds).unwrap_or(0);
        Stand { needs, to, ..cases.swap_remove(first) }
    }

    /// The same for a kiln that burns one waste, after the rules of the other part of the Code had their say, where
    /// both limit dust.
    fn stands_if(&self, rule: &'a Json, begun: &'a str, on: &str, burning: &str) -> Stand<'a> {
        let Some((mut needs, counts, unknown)) = self.falls(rule, begun, on, burning) else {
            return Stand { binds: false, needs: Needs::new(), counts: begun, unknown: false, to: Vec::new() };
        };
        let (mut to, mut free) = (Vec::new(), false);
        let said = self.told("overlap", on).last().map(|row| text(field(row, "counts")));
        if let (Some(said), Some(place)) = (said, given(rule, "dust")) {
            let new = is_true(rule, "new_kilns");
            for other in self.rows("rules") {
                let Some(theirs) = given(other, "dust").filter(|_| is_true(other, "new_kilns") != new) else {
                    continue;
                };
                if !(if said == "part 63" { new } else { theirs > place }) {
                    continue;
                }
                let Some((theirs, _, _)) = self.falls(other, begun, on, burning) else { continue };
                let name = text(field(other, "id"));
                to.push(name);
                let unsure: Vec<_> = theirs.difference(&needs).cloned().collect();
                if said == "stronger, once met" {
                    let words =
                        format!("whether the kiln meets {name}, the stronger limit: once it does, this one falls away");
                    needs.insert((MEETS, words));
                } else if unsure.is_empty() {
                    free = true;
                }
                needs.extend(unsure);
            }
        }
        if free {
            needs.clear();
        }
        Stand { binds: !free, needs, counts, unknown, to }
    }

    /// Whether a rule binds a kiln for all that is known of its age.
    fn sure(&self, rule: &'a Json, begun: &'a str, on: &str) -> bool {
        let stand = self.stands(rule, begun, on);
        stand.binds && !stand.unknown
    }

    /// The days on which a rule can begin or end, by its own dates, by those of the rules that it gives way to, and by
    /// the change to the kiln.
    fn turns(&self, rule: &'a Json) -> BTreeSet<&'a str> {
        let dust = given(rule, "dust").is_some();
        let about: Vec<&Json> = self
            .rows("rules")
            .iter()
            .filter(|row| std::ptr::eq(*row, rule) || (dust && given(row, "dust").is_some()))
            .collect();
        let mut days: BTreeSet<&str> = self.modified.into_iter().filter(|day| *day != "no").collect();
        for row in &about {
            for (_, fact) in self.facts(row) {
                days.extend(["met_from", "met_until", "stayed_from"].iter().filter_map(|key| given(fact, key)));
            }
        }
        days.remove("never");
        if dust {
            days.extend(self.told("overlap", OPEN).map(|row| text(field(row, "from"))));
        }
        for row in self.told("leaves", OPEN) {
            if about.iter().any(|rule| text(field(rule, "id")).starts_with(text(field(row, "rules")))) {
                days.extend(["from", "by"].iter().filter_map(|key| given(row, key)));
            }
        }
        days
    }

    /// Those kilns by when they were begun, as spans of days; null if they are all that can be there, or none.
    fn span(&self, kinds: &[&str], some: &[&str]) -> Json {
        if some == kinds || some.is_empty() {
            return Json::Null;
        }
        let mut spans: Vec<(&str, &str)> = Vec::new();
        for (after, upto) in self.classes().filter(|(_, upto)| some.contains(upto)) {
            match spans.last_mut() {
                Some(last) if last.1 == after => last.1 = upto,
                _ => spans.push((after, upto)),
            }
        }
        let open = |day: &str| kinds.last().is_some_and(|last| *last == day);
        let shown = spans.into_iter().map(|(after, upto)| {
            Json::obj(vec![
                ("begun_after", or_null((!after.is_empty()).then_some(after))),
                ("begun_upto", or_null((!open(upto)).then_some(upto))),
            ])
        });
        Json::Arr(shown.collect())
    }

    /// The last day that was known for `key`, for kilns begun on one day, and the place of its fact.
    fn last(&self, rule: &'a Json, begun: &str, key: &str) -> Option<(usize, &'a str)> {
        let about = self.facts(rule).filter(|(_, fact)| covers(fact, begun));
        about.filter_map(|(place, fact)| given(fact, key).map(|day| (place, day))).last()
    }

    fn document(&self, id: &str) -> Json {
        let rows = items(field(self.table, "documents"));
        rows.iter().find(|row| text(field(row, "id")) == id).expect("the table holds what it cites").clone()
    }

    fn cited(&self, fact: &Json) -> Json {
        Json::obj(vec![
            ("known", field(fact, "known").clone()),
            ("quote", field(fact, "quote").clone()),
            ("document", self.document(text(field(fact, "doc")))),
        ])
    }

    /// One rule as it stands on the day asked about, or none if it neither binds nor is stayed.
    fn row(&self, rule: &'a Json, kinds: &[&'a str]) -> Option<Json> {
        let stands: Vec<Stand> = kinds.iter().map(|begun| self.stands(rule, begun, self.valid)).collect();
        let bound: Vec<&Stand> = stands.iter().filter(|stand| stand.binds).collect();
        let stay = self.last(rule, kinds[0], "stayed_from").filter(|(_, day)| *day <= self.valid);
        if bound.is_empty() && stay.is_none() && self.rule.is_none() {
            return None;
        }
        let mut needs: Needs = bound.iter().flat_map(|stand| stand.needs.iter().cloned()).collect();
        if !bound.is_empty() && stands.iter().any(|s| s.binds != stands[0].binds || s.needs != stands[0].needs) {
            needs.insert(need(BEGUN));
        }
        let binds =
            and3(if bound.is_empty() { Tri::No } else { Tri::Yes }, if needs.is_empty() { Tri::Yes } else { MISSING });
        let yes: Vec<&'a str> =
            kinds.iter().zip(&stands).filter(|(_, s)| s.binds && !s.unknown).map(|(begun, _)| *begun).collect();
        let turns = self.turns(rule);
        let since = |begun: &&'a str| {
            turns.iter().rev().filter(|day| **day <= self.valid).take_while(|day| self.sure(rule, begun, day)).last()
        };
        let until =
            |begun: &&'a str| turns.iter().filter(|day| **day > self.valid).find(|day| !self.sure(rule, begun, day));
        // The rule's own words, and the last word on each of its days.
        let mut places = BTreeSet::from([0]);
        for stand in if bound.is_empty() { stands.iter().collect() } else { bound } {
            let keys = ["met_from", "met_until", "stayed_from", "paused_from"];
            places.extend(keys.iter().filter_map(|key| self.last(rule, stand.counts, key)).map(|(place, _)| place));
        }
        let shown = self.facts(rule).filter(|(place, _)| self.rule.is_some() || places.contains(place));
        let documents = shown.map(|(_, fact)| self.cited(fact)).collect();
        let to = self.rows("rules").iter().map(|row| text(field(row, "id")));
        let to: Vec<Json> = to.filter(|id| stands.iter().any(|stand| stand.to.contains(id))).map(Json::str).collect();
        let gives_way = self.told("overlap", self.valid).last().filter(|_| !to.is_empty()).map_or(Json::Null, |row| {
            Json::obj(vec![
                ("to", Json::Arr(to)),
                ("known", field(row, "known").clone()),
                ("quote", field(row, "quote").clone()),
                ("document", self.document(text(field(row, "doc")))),
            ])
        });
        let enforcement = match self.binding(rule, kinds[0], self.valid).enforcement {
            Enforcement::Active => "Active",
            Enforcement::Paused(_) => "Paused",
        };
        let (binds, reason) = wire(binds);
        Some(Json::obj(vec![
            ("id", field(rule, "id").clone()),
            ("topic", field(rule, "topic").clone()),
            ("asks", field(rule, "asks").clone()),
            ("cite", field(rule, "cite").clone()),
            ("binds", binds),
            ("reason", reason),
            ("needs", Json::Arr(needs.iter().map(|(_, words)| Json::str(words)).collect())),
            ("kilns", self.span(kinds, &yes)),
            ("gives_way", gives_way),
            ("since", or_null(shared(yes.iter().map(|begun| since(begun).copied())))),
            ("until", or_null(shared(yes.iter().map(|begun| until(begun).copied())))),
            ("stayed_from", or_null(stay.map(|(_, day)| day))),
            ("enforcement", Json::str(enforcement)),
            ("documents", Json::Arr(documents)),
        ]))
    }

    /// What will begin or end after the day asked about, by what was known.
    fn ahead(&self, rule: &'a Json, kinds: &[&'a str]) -> Vec<(&'a str, Json)> {
        let bound =
            |on: &str| -> Vec<&'a str> { kinds.iter().filter(|begun| self.sure(rule, begun, on)).copied().collect() };
        let mut before = bound(self.valid);
        let mut turns = Vec::new();
        for day in self.turns(rule).into_iter().filter(|day| *day > self.valid) {
            let after = bound(day);
            let gone: Vec<&str> = before.iter().filter(|kind| !after.contains(kind)).copied().collect();
            let new: Vec<&str> = after.iter().filter(|kind| !before.contains(kind)).copied().collect();
            for (change, some) in [("ends", gone), ("begins", new)] {
                if !some.is_empty() {
                    let turn = Json::obj(vec![
                        ("day", Json::str(day)),
                        ("change", Json::str(change)),
                        ("id", field(rule, "id").clone()),
                        ("topic", field(rule, "topic").clone()),
                        ("asks", field(rule, "asks").clone()),
                        ("kilns", self.span(kinds, &some)),
                    ]);
                    turns.push((day, turn));
                }
            }
            before = after;
        }
        turns
    }

    /// The greenhouse gas reports for the year before the day asked about and for its own.
    fn reports(&self) -> Vec<Json> {
        let known = |name: &str| -> Vec<&'a Json> {
            let rows = self.rows("reports").iter().filter(|row| text(field(row, "year")) == name);
            let facts = rows.flat_map(|row| items(field(row, "facts")));
            facts.filter(|fact| text(field(fact, "known")) <= self.record).collect()
        };
        let year: i64 = self.valid[..4].parse().expect("the day was checked");
        let mut due = Vec::new();
        for year in (year - 1).max(2010)..=year {
            let own = known(&year.to_string());
            // The first year's day was in the rule itself; every other word on a single year moved it.
            let moved = own.len() > usize::from(year == 2010);
            let (day, facts) = own.last().map_or_else(
                || {
                    let usual = format!("{}-{}", year + 1, USUAL[0]);
                    let weekday = (days_since_1970(&self.day(&usual)) + 3) % 7;
                    let mut facts = known("each");
                    let weekend = known("weekend");
                    let holds = weekend.iter().any(|fact| text(field(fact, "code_from")) <= usual.as_str());
                    if weekday < 5 || !holds {
                        return (usual, facts);
                    }
                    facts.extend(weekend);
                    let later = usize::try_from(7 - weekday).expect("a weekend has two days");
                    (format!("{}-{}", year + 1, USUAL[later]), facts)
                },
                |fact| (text(field(fact, "due")).to_owned(), vec![*fact]),
            );
            due.push(Json::obj(vec![
                ("for_year", Json::Str(year.to_string())),
                ("due", Json::Str(day)),
                ("moved", Json::Bool(moved)),
                ("documents", Json::Arr(facts.iter().map(|fact| self.cited(fact)).collect())),
            ]));
        }
        due
    }

    /// The answer: the rules, what is ahead, the open proposals, the reports due, and whom the rules mean.
    fn answer(&self) -> [(&'static str, Json); 5] {
        let kinds = self.kinds();
        let ours: Vec<&Json> = self
            .rows("rules")
            .iter()
            .filter(|rule| text(field(rule, "who")) == self.who())
            .filter(|rule| self.rule.is_none_or(|id| text(field(rule, "id")) == id))
            .collect();
        let (mut rules, mut ahead, mut watched) = (Vec::new(), Vec::new(), BTreeSet::new());
        for rule in ours {
            watched.extend(self.binding(rule, kinds[0], self.valid).watch);
            if self.facts(rule).next().is_some() {
                rules.extend(self.row(rule, &kinds));
                ahead.extend(self.ahead(rule, &kinds));
            }
        }
        // By day, and on one day in the order of the table, a rule's end before its beginning.
        ahead.sort_by_key(|(day, _)| *day);
        let watch =
            self.rows("proposals").iter().filter(|row| watched.contains(&instrument(text(field(row, "doc"))))).map(
                |row| {
                    let copied = ["known", "topics", "says"].map(|key| (key, field(row, key).clone()));
                    let mut shown = copied.to_vec();
                    shown.push(("document", self.document(text(field(row, "doc")))));
                    Json::obj(shown)
                },
            );
        let watch = Json::Arr(watch.collect());
        let is = |row: &Json, id: &str| text(field(row, "id")).starts_with(id);
        let reports = if rules.iter().any(|row| is(row, "ghgrp-cement")) { self.reports() } else { Vec::new() };
        let reach = self.rows("reach").iter().filter(|row| text(field(row, "known")) <= self.record).filter(|row| {
            items(field(row, "rules")).iter().any(|start| rules.iter().any(|rule| is(rule, text(start))))
        });
        let reach = reach.map(|row| {
            Json::obj(vec![
                ("says", field(row, "says").clone()),
                ("quote", field(row, "quote").clone()),
                ("document", self.document(text(field(row, "doc")))),
            ])
        });
        let reach = Json::Arr(reach.collect());
        [
            ("rules", Json::Arr(rules)),
            ("ahead", Json::Arr(ahead.into_iter().map(|(_, turn)| turn).collect())),
            ("watch", watch),
            ("reports", Json::Arr(reports)),
            ("reach", reach),
        ]
    }
}

/// The calendar of the table, and the two days of a question, if the registry covers them.
pub(super) fn days<'a>(
    table: &Json,
    valid: Option<&'a str>,
    record: Option<&'a str>,
) -> Result<(CalendarRef, &'a str, &'a str), CliError> {
    let (Some(valid), Some(record)) = (valid, record) else {
        return Err(CliError::domain(
            RefusalCode::SingleTimeQuery,
            "A rule can change after a day, and then the answer for that day changes too. Give both the day you ask \
             about (--valid) and the day on which it was known (--record), as in --valid 2014-06-30 --record 2012-01-01",
        ));
    };
    let source = IdMint::new(1).and_then(|mut mint| mint.mint::<Source>()).expect("one source has a number");
    let calendar = CalendarRef::Publisher(source);
    let (first, checked) = (text(field(table, "first")), text(field(table, "checked")));
    for (name, value) in [("valid", valid), ("record", record)] {
        if date(calendar, value).is_none() {
            return Err(CliError::usage(format!("--{name} {value:?} is no day; write it as 2026-12-25")));
        }
        if value < first {
            return Err(CliError::usage(format!("--{name} {value} is before {first}, where this registry begins")));
        }
    }
    if record > checked {
        return Err(CliError::usage(format!(
            "--record {record} is after {checked}, the last day on which the documents were looked through; what came \
             out since is not in this build. Take --record {checked}"
        )));
    }
    Ok((calendar, valid, record))
}

/// The federal limits on silica dust at a place under MSHA or under OSHA, as `fconc reg binding` tells them.
pub(super) fn silica(mine: bool, valid: Option<&str>, record: Option<&str>) -> Result<Json, CliError> {
    let table = Json::parse(TABLE).expect("the compiled table is JSON");
    let (calendar, valid, record) = days(&table, valid, record)?;
    // These rules ask nothing about a single plant, so the first cement plant stands for every place under MSHA.
    let site = items(field(&table, "sites")).first().filter(|_| mine);
    let question =
        Question { table: &table, calendar, valid, record, site, begun: None, modified: None, burns: None, rule: None };
    let kinds = question.kinds();
    let ours = question.rows("rules").iter().filter(|rule| {
        text(field(rule, "topic")) == SILICA
            && text(field(rule, "who")) == question.who()
            && question.facts(rule).next().is_some()
    });
    Ok(Json::Arr(ours.filter_map(|rule| question.row(rule, &kinds)).collect()))
}

pub(super) fn binding(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &VALUED, &[])?;
    let table = Json::parse(TABLE).expect("the compiled table is JSON");
    let site = opts.required("site")?;
    let (calendar, valid, record) = days(&table, opts.optional("valid"), opts.optional("record"))?;
    let found = items(field(&table, "sites")).iter().find(|row| text(field(row, "id")) == site);
    if found.is_none() && site != READY_MIX {
        return Err(CliError::usage(format!(
            "No cement plant has MSHA id {site:?}; run fconc twin plants for the ids, or take --site {READY_MIX}"
        )));
    }
    let begun = opts.optional("kiln-begun");
    let modified = opts.optional("kiln-modified");
    let burns = opts.optional("burns-waste");
    if found.is_none() && (begun.is_some() || modified.is_some() || burns.is_some()) {
        return Err(CliError::usage(format!(
            "--kiln-begun, --kiln-modified and --burns-waste are about a kiln; {READY_MIX} has none"
        )));
    }
    if let Some(begun) = begun {
        if date(calendar, begun).is_none() {
            return Err(CliError::usage(format!("--kiln-begun {begun:?} is no day; write it as 1978-05-01")));
        }
        if begun > valid {
            return Err(CliError::usage(format!(
                "On {valid} nobody had begun a kiln of {begun}; take a later --valid"
            )));
        }
    }
    if let Some(modified) = modified.filter(|word| *word != "no") {
        if date(calendar, modified).is_none() {
            return Err(CliError::usage(format!("--kiln-modified {modified:?} is no day and not no")));
        }
        if modified > valid || begun.is_some_and(|begun| modified < begun) {
            return Err(CliError::usage(format!(
                "--kiln-modified {modified} must lie between the beginning of the kiln and the day asked about"
            )));
        }
    }
    if let Some(other) = burns.filter(|word| !["hazardous", "other", "no"].contains(word)) {
        return Err(CliError::usage(format!("--burns-waste is hazardous, other or no, not {other:?}")));
    }
    let rule = opts.optional("rule");
    let question = Question { table: &table, calendar, valid, record, site: found, begun, modified, burns, rule };
    if let Some(id) = rule {
        let rows = items(field(&table, "rules")).iter().filter(|row| text(field(row, "who")) == question.who());
        let ids: Vec<&str> = rows.map(|row| text(field(row, "id"))).collect();
        if !ids.contains(&id) {
            return Err(CliError::usage(format!(
                "No rule for this site is called {id:?}; there are {}",
                ids.join(", ")
            )));
        }
        let row = question.rows("rules").iter().find(|row| text(field(row, "id")) == id).expect("it is there");
        let first = text(field(&items(field(row, "facts"))[0], "known"));
        if first > record {
            return Err(CliError::usage(format!(
                "On {record} nobody could know {id}: the first document about it is of {first}"
            )));
        }
    }
    let given = |key: &'static str| (key, field(&table, key).clone());
    let mut output = vec![
        ("scope", Json::str("FederalRules")),
        given("last_evidence_us"),
        given("credit"),
        given("sources"),
        given("checked"),
        ("site", found.map_or_else(|| Json::obj(vec![("id", Json::str(READY_MIX))]), Clone::clone)),
        ("valid", Json::str(valid)),
        ("record", Json::str(record)),
        ("kiln_begun", or_null(begun)),
        ("kiln_modified", or_null(modified)),
        ("burns_waste", or_null(burns)),
    ];
    output.extend(question.answer());
    output.push(("limitation", Json::str(LIMITATION)));
    Ok(VerbOutput::RegBinding(JsonDocument(Json::obj(output))))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWERS: &str = include_str!("../../../../fixtures/twin/rules_answers.json");

    fn publisher() -> CalendarRef {
        CalendarRef::Publisher(IdMint::new(1).unwrap().mint::<Source>().unwrap())
    }

    /// Every rule for every class of kilns, on each of 18 days as known on each of 18 days, against the program that
    /// works from the dates alone.
    #[test]
    fn each_rule_binds_as_the_dates_say() {
        let (table, answers) = (Json::parse(TABLE).unwrap(), Json::parse(ANSWERS).unwrap());
        let days: Vec<&str> = items(field(&answers, "days")).iter().map(text).collect();
        let classes: Vec<&str> = items(field(&table, "limits")).iter().map(text).chain([OPEN]).collect();
        let (mut asked, mut bound) = (0, 0);
        for rule in items(field(&table, "rules")) {
            let rows = items(field(field(&answers, "grid"), text(field(rule, "id"))));
            assert_eq!(rows.len(), classes.len());
            for (begun, row) in classes.iter().zip(rows) {
                let mut wanted = text(row).chars();
                for record in &days {
                    for valid in &days {
                        let site = items(field(&table, "sites")).first();
                        let question = Question {
                            table: &table,
                            calendar: publisher(),
                            valid,
                            record,
                            site,
                            begun: None,
                            modified: None,
                            burns: None,
                            rule: None,
                        };
                        let binds = question.dates(rule, begun, valid);
                        assert_eq!(binds, wanted.next() == Some('y'), "{rule:?} begun {begun}, {valid} by {record}");
                        asked += 1;
                        bound += i32::from(binds);
                    }
                }
                assert_eq!(wanted.next(), None);
            }
        }
        assert!(asked > 50_000 && bound > 10_000, "{asked} {bound}");
    }

    #[test]
    fn a_day_is_read_strictly_and_counted_from_1970() {
        let calendar = publisher();
        for wrong in ["2026-1-01", "2026-02-30", "26-01-01", "2026/01/01", "2026-01-01 ", "", "２6-01-01"] {
            assert_eq!(date(calendar, wrong), None, "{wrong}");
        }
        for (iso, days) in [("1970-01-01", 0), ("2000-02-29", 11_016), ("2000-03-01", 11_017), ("2026-12-25", 20_812)] {
            assert_eq!(midnight(&date(calendar, iso).unwrap()).micros(), days * 86_400_000_000, "{iso}");
        }
    }
}
