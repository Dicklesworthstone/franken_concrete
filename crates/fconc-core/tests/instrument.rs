//! Twelve federal rules, laws and standards, read here and by `tools/twin/status_table.py` (plan §23, BD-035).

use fconc_core::gaterec::json::Json;
use fconc_core::instrument::{Holds, Instruments, Status, Supposed};
use fconc_core::status::Tri;

const TABLE: &str = include_str!("../../../archive/twin/status.json");
const ANSWERS: &str = include_str!("../../../fixtures/regulatory/status_answers.json");
const CASES: &str = include_str!("../../../fixtures/regulatory/status_cases.json");

fn text<'a>(row: &'a Json, key: &str) -> &'a str {
    word(row.get(key).unwrap())
}

fn word(value: &Json) -> &str {
    if let Json::Str(text) = value { text } else { panic!("{value:?} is no text") }
}

fn items(value: &Json) -> &[Json] {
    if let Json::Arr(rows) = value { rows } else { panic!("{value:?} is no list") }
}

fn list<'a>(row: &'a Json, key: &str) -> &'a [Json] {
    items(row.get(key).unwrap())
}

const fn told(value: Tri) -> (&'static str, Option<&'static str>) {
    match value {
        Tri::Yes => ("Yes", None),
        Tri::No => ("No", None),
        Tri::Indeterminate(reason) => ("Indeterminate", Some(reason.wire())),
    }
}

fn or_null(value: Option<&str>) -> Json {
    value.map_or(Json::Null, Json::str)
}

/// A duty's answer in the form of the other program.
fn duty(now: &Holds) -> Json {
    let (binds, reason) = told(now.binds);
    let paths = now.routes.iter().map(|(_, value, _)| Json::str(told(*value).0)).collect();
    let next = now.next.map_or(Json::Null, |(day, then)| Json::Arr(vec![Json::str(day), Json::str(told(then).0)]));
    Json::obj(vec![
        ("id", Json::str(now.duty.id)),
        ("binds", Json::str(binds)),
        ("reason", or_null(reason)),
        ("paths", Json::Arr(paths)),
        ("enforcement", Json::str(if now.paused.is_some() { "Paused" } else { "Active" })),
        ("watch", Json::Arr(now.watch.iter().map(|action| Json::str(action.source.doc)).collect())),
        ("next", next),
    ])
}

/// The changes and the pending actions, as pairs of a kind and a sentence, in order.
fn modifiers(status: &Status) -> Vec<(String, String)> {
    let changes = status.changes.iter().map(|change| (change.kind.to_owned(), change.says.to_owned()));
    let pending = status.pending.iter().map(|action| ("PendingAction".to_owned(), action.says.to_owned()));
    let mut found: Vec<_> = changes.chain(pending).collect();
    found.sort();
    found
}

/// Every instrument on every day of the other program's answers, suppositions among them.
#[test]
fn both_readings_of_the_facts_agree() {
    let (table, answers) = (Json::parse(TABLE).unwrap(), Json::parse(ANSWERS).unwrap());
    let instruments = Instruments::read(&table).unwrap();
    let mut compared = 0;
    for row in items(&answers) {
        let (valid, record) = (text(row, "valid"), text(row, "record"));
        let supposed = match row.get("supposed").unwrap() {
            Json::Null => None,
            words => {
                let (doc, from) = (word(&items(words)[0]), word(&items(words)[1]));
                let action = instruments.open(record).find(|action| action.source.doc == doc).unwrap();
                Some(Supposed { action, from })
            }
        };
        let rows = list(row, "instruments");
        assert_eq!(rows.len(), instruments.instruments.len());
        for (wanted, instrument) in rows.iter().zip(&instruments.instruments) {
            let status = instruments.status(instrument, valid, record, supposed);
            let pairs =
                modifiers(&status).into_iter().map(|(kind, says)| Json::Arr(vec![Json::Str(kind), Json::Str(says)]));
            let found = Json::obj(vec![
                ("id", Json::str(instrument.id)),
                ("stage", or_null(status.stage.map(|fact| fact.name))),
                ("modifiers", Json::Arr(pairs.collect())),
                ("duties", Json::Arr(status.duties.iter().map(duty).collect())),
            ]);
            assert_eq!(&found, wanted, "{} on {valid}, known on {record}", instrument.id);
            compared += 1;
        }
    }
    assert_eq!(compared, 12 * items(&answers).len());
    assert!(items(&answers).len() >= 30);
}

/// The plan's cases, typed by hand from the documents.
#[test]
fn the_twelve_cases_are_as_the_documents_have_them() {
    let (table, cases) = (Json::parse(TABLE).unwrap(), Json::parse(CASES).unwrap());
    let instruments = Instruments::read(&table).unwrap();
    let rows = list(&cases, "cases");
    assert_eq!(rows.len(), 12);
    for (n, row) in rows.iter().enumerate() {
        assert_eq!(text(row, "case"), format!("S{}", n + 1));
        let instrument = &instruments.instruments[n];
        assert_eq!((instrument.id, instrument.case), (text(row, "id"), text(row, "case")));
        for (r, record) in list(&cases, "record").iter().enumerate() {
            for (v, valid) in list(&cases, "valid").iter().enumerate() {
                let at = |value: &Json| items(&items(value)[r])[v].clone();
                let status = instruments.status(instrument, word(valid), word(record), None);
                let place = format!("{} on {}, known on {}", instrument.id, word(valid), word(record));
                assert_eq!(or_null(status.stage.map(|fact| fact.name)), at(row.get("stage").unwrap()), "{place}");
                let kinds = modifiers(&status).into_iter().map(|(kind, _)| Json::Str(kind)).collect();
                assert_eq!(Json::Arr(kinds), at(row.get("modifiers").unwrap()), "{place}");
                let binds = row.get("binds").unwrap();
                assert_eq!(binds.keys(), status.duties.iter().map(|now| now.duty.id).collect::<Vec<_>>(), "{place}");
                for now in &status.duties {
                    let (value, reason) = told(now.binds);
                    let wanted = at(binds.get(now.duty.id).unwrap());
                    assert_eq!(Json::str(reason.unwrap_or(value)), wanted, "{place}: {}", now.duty.id);
                }
            }
        }
    }
}

/// INV-REG-3: what is announced or proposed changes `watch` and nothing else.
#[test]
fn nothing_that_is_pending_binds() {
    let table = Json::parse(TABLE).unwrap();
    let instruments = Instruments::read(&table).unwrap();
    let mut without = instruments.clone();
    without.pending.clear();
    let mut watched = 0;
    for (instrument, alone) in instruments.instruments.iter().zip(&without.instruments) {
        for (valid, record) in
            [("2025-10-01", "2025-10-01"), ("2026-12-28", "2026-12-28"), ("2028-02-01", "2026-12-28")]
        {
            let (now, then) =
                (instruments.status(instrument, valid, record, None), without.status(alone, valid, record, None));
            assert_eq!(now.stage.map(|fact| fact.name), then.stage.map(|fact| fact.name));
            for (one, other) in now.duties.iter().zip(&then.duties) {
                assert_eq!((one.binds, one.next), (other.binds, other.next), "{}", instrument.id);
                assert!(other.watch.is_empty());
                watched += one.watch.len();
            }
        }
    }
    assert!(watched >= 20, "{watched}");
}

#[test]
fn a_table_that_says_no_day_is_refused() {
    for (from, to, wanted) in [
        ("\"from\": \"2026-04-08\"", "\"from\": \"2026-04-31\"", "is no day"),
        ("\"stage\": \"Voluntary\"", "\"stage\": \"Optional\"", "no Optional"),
        ("\"says\": \"stayed_from\"", "\"says\": \"stopped\"", "no stopped"),
        ("\"cite\": \"40 CFR 241\"", "\"cite\": 241", "cite"),
    ] {
        let changed = TABLE.replacen(from, to, 1);
        assert_ne!(changed, TABLE, "{from}");
        match Json::parse(&changed) {
            Ok(table) => assert!(Instruments::read(&table).unwrap_err().contains(wanted), "{to}"),
            // The reader of JSON takes no numbers at all where a text is wanted.
            Err(_) => assert_eq!(wanted, "cite"),
        }
    }
}
