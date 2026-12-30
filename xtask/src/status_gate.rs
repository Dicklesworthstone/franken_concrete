//! GATE-REG-01 and GATE-REG-02 (plan §23.9, BD-035): `check-instruments` and `check-pending`.
//!
//! The plan has twelve cases of rules, laws and standards whose stage alone would mislead. The first gate asks
//! `fconc_core::instrument`, the code behind `fconc reg status`, for each of them on three days, by what was known on
//! two, and compares with answers that were typed by hand from the documents. The second holds the plan's rule that
//! nothing pending binds: with the proposal to end the reports to EPA out, the tax credit for stored carbon keeps its
//! value and shows the proposal in `watch`. No answer about any instrument may change when all pending actions are taken
//! out of the table. The proposal must also matter: taken for final, it leaves the credit open.
//!
//! Not checked here: whether the quotes stand in their documents, which `tools/twin/test_status_table.py` does, and
//! every other day, for which `crates/fconc-core/tests/instrument.rs` has a second reading.

use fconc_core::gaterec::json::Json;
use fconc_core::instrument::{Instruments, Status, Supposed};
use fconc_core::status::Tri;

use super::{CheckRun, violation};

/// The table that `fconc reg status` is compiled with.
pub const TABLE: &str = "archive/twin/status.json";
/// The plan's cases, typed by hand.
pub const CASES: &str = "fixtures/regulatory/status_cases.json";
/// The code under test.
pub const SOURCES: [&str; 2] = ["crates/fconc-core/src/instrument.rs", "crates/fconc-core/src/status.rs"];

const UNREAD: (&str, &str, i32) = ("GATE-REG-01", "TableUnread", 8);
const DIFFERS: (&str, &str, i32) = ("GATE-REG-01", "CaseDiffers", 8);
const COUNT: (&str, &str, i32) = ("GATE-REG-01", "CasesMissing", 8);
const PENDING_UNREAD: (&str, &str, i32) = ("GATE-REG-02", "TableUnread", 8);
const BINDS: (&str, &str, i32) = ("GATE-REG-02", "PendingBinds", 8);
const UNWATCHED: (&str, &str, i32) = ("GATE-REG-02", "PendingUnwatched", 8);

/// The case of the plan: the tax credit, the duty that rests on the reports, and the proposal to end them.
const CREDIT: (&str, &str, &str) = ("carbon-capture-credit", "stored", "2025-17923");
/// Days on which the proposal was out: the day after it, and the last day of the documents.
const OUT: [&str; 2] = ["2025-09-17", "2026-12-28"];

fn text<'a>(row: &'a Json, key: &str) -> Option<&'a str> {
    word(row.get(key)?)
}

fn word(value: &Json) -> Option<&str> {
    if let Json::Str(text) = value { Some(text) } else { None }
}

fn list<'a>(row: &'a Json, key: &str) -> Option<&'a [Json]> {
    items(row.get(key)?)
}

fn items(value: &Json) -> Option<&[Json]> {
    if let Json::Arr(rows) = value { Some(rows) } else { None }
}

/// Yes or No, or the reason why it is open.
const fn told(value: Tri) -> &'static str {
    match value {
        Tri::Yes => "Yes",
        Tri::No => "No",
        Tri::Indeterminate(reason) => reason.wire(),
    }
}

/// The stage, the kinds of the changes in order, and how each duty binds, in one line.
fn line(stage: Option<&str>, mut kinds: Vec<&str>, duties: &[(&str, &str)]) -> String {
    kinds.sort_unstable();
    let duties: Vec<String> = duties.iter().map(|(id, binds)| format!("{id} {binds}")).collect();
    format!("{}; {}; {}", stage.unwrap_or("no stage"), kinds.join(" "), duties.join(", "))
}

fn found(status: &Status) -> String {
    let changes = status.changes.iter().map(|change| change.kind);
    let kinds = changes.chain(status.pending.iter().map(|_| "PendingAction")).collect();
    let duties: Vec<_> = status.duties.iter().map(|now| (now.duty.id, told(now.binds))).collect();
    line(status.stage.map(|fact| fact.name), kinds, &duties)
}

/// What a case wants on the day `valid`, as known on the day `record`, both by their places in the lists.
fn wanted(case: &Json, record: usize, valid: usize) -> Option<String> {
    let at = |value| items(items(value)?.get(record)?)?.get(valid);
    let kinds = items(at(case.get("modifiers")?)?)?.iter().map(word).collect::<Option<Vec<_>>>()?;
    let Json::Obj(binds) = case.get("binds")? else { return None };
    let duties = binds.iter().map(|(id, value)| Some((id.as_str(), word(at(value)?)?))).collect::<Option<Vec<_>>>()?;
    Some(line(word(at(case.get("stage")?)?), kinds, &duties))
}

/// The days asked about, the days on which that was known, and the cases.
type Cases<'a> = (Vec<&'a str>, Vec<&'a str>, &'a [Json]);

fn cases(cases: &Json) -> Option<Cases<'_>> {
    let days = |key| list(cases, key)?.iter().map(word).collect::<Option<Vec<_>>>();
    Some((days("valid")?, days("record")?, list(cases, "cases")?))
}

/// GATE-REG-01 over the text of [`TABLE`] and of [`CASES`].
#[must_use]
pub fn check_instruments(table: &str, typed: &str) -> CheckRun {
    let mut run = CheckRun::default();
    let (table, typed) = (Json::parse(table).ok(), Json::parse(typed).ok());
    let all = table.as_ref().and_then(|table| Instruments::read(table).ok());
    let (Some(all), Some((valid, record, cases))) = (all, typed.as_ref().and_then(cases)) else {
        run.violations.push(violation(UNREAD, format!("{TABLE} or {CASES} cannot be read")));
        return run;
    };
    let mut compared = 0;
    for case in cases {
        let id = text(case, "id").unwrap_or_default();
        let number = text(case, "case").unwrap_or_default();
        let Some(instrument) = all.instruments.iter().find(|one| one.id == id && one.case == number) else {
            run.violations.push(violation(DIFFERS, format!("{number}: the table has no {id:?}")));
            continue;
        };
        for (r, record) in record.iter().enumerate() {
            for (v, valid) in valid.iter().enumerate() {
                let days = all.is_day(valid) && all.is_day(record);
                let found = if days { found(&all.status(instrument, valid, record, None)) } else { String::new() };
                let wanted = wanted(case, r, v);
                if wanted.as_ref() != Some(&found) {
                    let what =
                        format!("{number} {id} on {valid}, known on {record}: {wanted:?} wanted, {found:?} found");
                    run.violations.push(violation(DIFFERS, what));
                }
                compared += 1;
            }
        }
    }
    if (cases.len(), valid.len(), record.len()) != (12, 3, 2) {
        let what = format!("{} cases, {} days, {} records; 12, 3 and 2 wanted", cases.len(), valid.len(), record.len());
        run.violations.push(violation(COUNT, what));
    }
    run.step("cases", format!("{compared} answers compared with those typed by hand"));
    run.arith.push(("answers".to_owned(), "12 cases x 3 days x 2 records = 72 answers".to_owned()));
    run
}

/// GATE-REG-02 over the text of [`TABLE`].
#[must_use]
pub fn check_pending(table: &str) -> CheckRun {
    let mut run = CheckRun::default();
    let table = Json::parse(table).ok();
    let Some(all) = table.as_ref().and_then(|table| Instruments::read(table).ok()) else {
        run.violations.push(violation(PENDING_UNREAD, format!("{TABLE} cannot be read")));
        return run;
    };
    let (id, duty, document) = CREDIT;
    let credit = all.instruments.iter().find(|one| one.id == id);
    for day in OUT {
        let status = credit.map(|credit| all.status(credit, day, day, None));
        let now = status.as_ref().and_then(|status| status.duties.iter().find(|now| now.duty.id == duty));
        let binds = now.map(|now| told(now.binds));
        if binds != Some("Yes") {
            run.violations.push(violation(BINDS, format!("{id}, {duty} on {day}: Yes wanted, {binds:?} found")));
        }
        let watched = now.is_some_and(|now| now.watch.iter().any(|action| action.source.doc == document));
        if !watched {
            run.violations.push(violation(UNWATCHED, format!("{id}, {duty} on {day}: {document} is not in `watch`")));
        }
    }
    run.step("credit", format!("{id}, {duty}: Yes on {} days, with {document} in `watch`", OUT.len()));

    let last = OUT[1];
    let supposed = all.open(last).find(|action| action.source.doc == document);
    let supposed = supposed.map(|action| Supposed { action, from: "2027-06-01" });
    let then = credit.zip(supposed).map(|(credit, supposed)| all.status(credit, "2027-06-01", last, Some(supposed)));
    let then = then.as_ref().and_then(|status| status.duties.iter().find(|now| now.duty.id == duty));
    let open = then.is_some_and(|now| matches!(now.binds, Tri::Indeterminate(_)));
    if !open {
        let what =
            format!("{document} taken for final from 2027-06-01 changes nothing about {duty}, so watching it is idle");
        run.violations.push(violation(UNWATCHED, what));
    }
    run.step("matters", format!("{document} taken for final would leave {duty} open"));

    let mut without = all.clone();
    without.pending.clear();
    let mut compared = 0;
    let mut watched = 0;
    for (one, alone) in all.instruments.iter().zip(&without.instruments) {
        // Every day on which a pending action came out, and the last day.
        for day in all.pending.iter().map(|action| action.known).chain([last]) {
            let (now, then) = (all.status(one, day, day, None), without.status(alone, day, day, None));
            let stages = (now.stage.map(|fact| fact.name), then.stage.map(|fact| fact.name));
            if stages.0 != stages.1 {
                run.violations.push(violation(BINDS, format!("{} on {day}: the stage hangs on {stages:?}", one.id)));
            }
            for (duty, other) in now.duties.iter().zip(&then.duties) {
                if duty.binds != other.binds {
                    let what = format!("{}, {} on {day}: a pending action changes `binds`", one.id, duty.duty.id);
                    run.violations.push(violation(BINDS, what));
                }
                watched += duty.watch.len();
                compared += 1;
            }
        }
    }
    if watched == 0 {
        run.violations.push(violation(UNWATCHED, "no duty has anything in `watch`".to_owned()));
    }
    run.step(
        "without",
        format!("{compared} answers with and without the pending actions; {watched} have one in `watch`"),
    );
    let duties: usize = all.instruments.iter().map(|one| one.duties.len()).sum();
    let days = all.pending.len() + 1;
    run.arith.push(("answers".to_owned(), format!("{duties} duties x {days} days = {compared} answers")));
    run
}
