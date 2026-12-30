//! How far twelve federal rules, laws and standards that touch cement and concrete had got on a day, as it was known on a
//! day: the stage, what moved its days, what is pending, and what binds because of it (plan §23.1 to §23.5, BD-035).
//!
//! `registries/regulatory_instruments.toml` holds the facts, each with its document, and `tools/twin/status_table.py`
//! makes `archive/twin/status.json` of it, which is compiled in. `fconc_core::instrument` works out the answer.

use super::binding::{days, or_null, wire};
use super::plants::{field, items, text};
use super::{CliError, Json, JsonDocument, VerbOutput, options};
use fconc_core::instrument::{Cited, Holds, Instruments, Pending, Reached, Stands, Status, Supposed};

const TABLE: &str = include_str!("../../../../archive/twin/status.json");
const LIMITATION: &str = "This says what the stored documents say about twelve rules, laws and standards, never whether anybody complies. Many more bind a plant: `fconc reg binding` names the limits for a kiln one by one, and a state, a city, a permit or a contract can ask for more than is here. A change whose `source` is null rests on what others wrote about it, since its document could not be stored. The dates come from the web editions of the Federal Register and the Code of Federal Regulations, which are not the official ones; each document carries its address and a digest. A day after `checked` is answered by what was known on `checked`. With --if-final the answer supposes that a proposal was made final as it was proposed, which nobody has done; a final rule can say something else. This is no legal advice.";

/// The table as JSON, for the documents, and as the core reads it.
struct Table<'t> {
    raw: &'t Json,
    all: Instruments<'t>,
}

impl Table<'_> {
    fn source(&self, cited: Cited) -> Json {
        let mut rows = items(field(self.raw, "documents")).iter();
        let document = rows.find(|row| text(field(row, "id")) == cited.doc).expect("the table holds what it cites");
        Json::obj(vec![("quote", Json::str(cited.quote)), ("document", document.clone())])
    }

    fn source_or_null(&self, cited: Option<Cited>) -> Json {
        cited.map_or(Json::Null, |cited| self.source(cited))
    }

    /// What is written about some of the table's conditions.
    fn what(&self, places: &[usize]) -> Json {
        Json::Arr(places.iter().map(|place| Json::str(self.all.conditions[*place].what)).collect())
    }

    fn stage(&self, fact: &Reached) -> [(&'static str, Json); 4] {
        [
            ("stage", Json::str(fact.name)),
            ("since", Json::str(fact.from)),
            ("recorded", Json::str(fact.known)),
            ("source", self.source(fact.source)),
        ]
    }

    fn modifiers(&self, status: &Status) -> Json {
        let changes = status.changes.iter().map(|change| {
            Json::obj(vec![
                ("kind", Json::str(change.kind)),
                ("says", Json::str(change.says)),
                ("stage", Json::Null),
                ("from", Json::str(change.from)),
                ("until", or_null(change.until)),
                ("recorded", Json::str(change.known)),
                ("source", self.source_or_null(change.source)),
            ])
        });
        let pending = status.pending.iter().map(|action| {
            Json::obj(vec![
                ("kind", Json::str("PendingAction")),
                ("says", Json::str(action.says)),
                ("stage", Json::str(action.stage)),
                ("from", Json::str(action.known)),
                ("until", or_null(action.closed)),
                ("recorded", Json::str(action.known)),
                ("source", self.source(action.source)),
            ])
        });
        Json::Arr(changes.chain(pending).collect())
    }

    /// What is pending about a duty, and what it would do to the conditions of that duty.
    fn watched(&self, action: &Pending, duty: &Holds) -> Json {
        let ours = |places: &[usize]| -> Vec<usize> {
            let needed = |place: &&usize| duty.duty.routes.iter().any(|route| route.needs.contains(place));
            places.iter().filter(needed).copied().collect()
        };
        Json::obj(vec![
            ("stage", Json::str(action.stage)),
            ("says", Json::str(action.says)),
            ("recorded", Json::str(action.known)),
            ("would_end", self.what(&ours(&action.ends))),
            ("would_reword", self.what(&ours(&action.rewrites))),
            ("source", self.source(action.source)),
        ])
    }

    fn condition(&self, one: &Stands) -> Json {
        let (value, reason) = wire(one.value);
        Json::obj(vec![
            ("what", Json::str(one.needed.what)),
            ("value", value),
            ("reason", reason),
            ("source", self.source_or_null(one.basis)),
        ])
    }

    fn duty(&self, now: &Holds) -> Json {
        let (binds, reason) = wire(now.binds);
        let paths = now.routes.iter().map(|(route, value, conditions)| {
            let (value, reason) = wire(*value);
            Json::obj(vec![
                ("kind", Json::str(route.kind)),
                ("route", or_null(route.name)),
                ("value", value),
                ("reason", reason),
                ("conditions", Json::Arr(conditions.iter().map(|one| self.condition(one)).collect())),
            ])
        });
        let next = now.next.map_or(Json::Null, |(day, then)| {
            let (binds, reason) = wire(then);
            Json::obj(vec![("day", Json::str(day)), ("binds", binds), ("reason", reason)])
        });
        let binding = Json::obj(vec![
            ("binds", binds),
            ("reason", reason),
            ("paths", Json::Arr(paths.collect())),
            ("needs", Json::Arr(now.needs.iter().map(|words| Json::str(words)).collect())),
            ("enforcement", Json::str(if now.paused.is_some() { "Paused" } else { "Active" })),
            ("paused_by", self.source_or_null(now.paused)),
            ("watch", Json::Arr(now.watch.iter().map(|action| self.watched(action, now)).collect())),
            ("next", next),
        ]);
        Json::obj(vec![
            ("id", Json::str(now.duty.id)),
            ("asks", Json::str(now.duty.asks)),
            ("who", Json::str(now.duty.who)),
            ("binding", binding),
        ])
    }

    fn instrument(&self, now: &Status) -> Json {
        let mut status = now.stage.map_or_else(
            || ["stage", "since", "recorded", "source"].map(|key| (key, Json::Null)).to_vec(),
            |fact| self.stage(fact).to_vec(),
        );
        status.push(("modifiers", self.modifiers(now)));
        Json::obj(vec![
            ("id", Json::str(now.instrument.id)),
            ("name", Json::str(now.instrument.name)),
            ("cite", Json::str(now.instrument.cite)),
            ("told_from", Json::str(now.instrument.first)),
            ("status", Json::obj(status)),
            ("duties", Json::Arr(now.duties.iter().map(|duty| self.duty(duty)).collect())),
        ])
    }
}

/// The proposal that the question takes for final, if there is one.
fn supposed<'t>(
    all: &'t Instruments<'t>,
    record: &str,
    document: Option<&str>,
    from: Option<&'t str>,
) -> Result<Option<Supposed<'t>>, CliError> {
    let (document, from) = match (document, from) {
        (None, None) => return Ok(None),
        (Some(document), Some(from)) => (document, from),
        _ => {
            return Err(CliError::usage(
                "--if-final names a pending document and --from the day from which it is to count; give both or neither",
            ));
        }
    };
    let Some(action) = all.open(record).find(|action| action.source.doc == document) else {
        let open: Vec<&str> = all.open(record).map(|action| action.source.doc).collect();
        return Err(CliError::usage(format!(
            "{document:?} was not pending on {record}; pending were {}",
            if open.is_empty() { "none".to_owned() } else { open.join(", ") }
        )));
    };
    if !all.is_day(from) {
        return Err(CliError::usage(format!("--from {from:?} is no day; write it as 2027-06-01")));
    }
    if from <= record {
        return Err(CliError::usage(format!(
            "On {record} {document} was still pending, so it cannot count from {from}; take a later --from"
        )));
    }
    Ok(Some(Supposed { action, from }))
}

/// `fconc reg status`.
pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["instrument", "valid", "record", "if-final", "from"], &[])?;
    let raw = Json::parse(TABLE).expect("the compiled table is JSON");
    let table = Table { raw: &raw, all: Instruments::read(&raw).expect("the compiled table can be read") };
    let (_, valid, record) = days(&raw, opts.optional("valid"), opts.optional("record"))?;
    let asked = opts.optional("instrument");
    let instruments: Vec<_> =
        table.all.instruments.iter().filter(|one| asked.is_none_or(|asked| asked == one.id)).collect();
    if instruments.is_empty() {
        let ids: Vec<&str> = table.all.instruments.iter().map(|one| one.id).collect();
        return Err(CliError::usage(format!(
            "No instrument is called {:?}; there are {}",
            asked.unwrap_or_default(),
            ids.join(", ")
        )));
    }
    let supposed = supposed(&table.all, record, opts.optional("if-final"), opts.optional("from"))?;
    let shown = supposed.map_or(Json::Null, |one| {
        Json::obj(vec![
            ("says", Json::str(one.action.says)),
            ("from", Json::str(one.from)),
            ("ends", table.what(&one.action.ends)),
            ("rewords", table.what(&one.action.rewrites)),
            ("source", table.source(one.action.source)),
        ])
    });
    let answers =
        instruments.iter().map(|one| table.instrument(&table.all.status(one, valid, record, supposed))).collect();
    let given = |key: &'static str| (key, field(&raw, key).clone());
    Ok(VerbOutput::RegStatus(JsonDocument(Json::obj(vec![
        ("scope", Json::str("FederalRules")),
        given("last_evidence_us"),
        given("credit"),
        given("checked"),
        ("valid", Json::str(valid)),
        ("record", Json::str(record)),
        ("supposed", shown),
        ("instruments", Json::Arr(answers)),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}
