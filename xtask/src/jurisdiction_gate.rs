//! GATE-REG-03 (plan §23.9, BD-035): `check-jurisdiction`.
//!
//! The plan names four workplaces and the agency of each by the agreement of 1979 between MSHA and OSHA, and says that
//! an owner or an industry code must not decide. The gate asks `fconc_core::jurisdiction`, the code behind `fconc reg
//! jurisdiction`, for all of them. It also holds the table that the command quotes from to OSHA's page of the agreement,
//! as it is stored: every clause must stand there word for word, and must be about the agency that the code names.
//!
//! Not checked here: every other combination of facts, for which `crates/fconc-core/tests/jurisdiction.rs` has a second
//! reading, and what the two agencies have decided about any real site.

use fconc_core::gaterec::json::Json;
use fconc_core::jurisdiction::{Activity, Agency, Clause, Facts, NO_FACTS, Side, admits, claim};
use fconc_core::refusal::RefusalCode;
use fconc_core::sha256::sha256;
use fconc_core::status::{IndeterminateReason, Tri};

use super::lifts::hex;
use super::{CheckRun, violation};

/// The table that `fconc reg jurisdiction` is compiled with.
pub const TABLE: &str = "archive/twin/agreement.json";
/// OSHA's page of the agreement.
pub const PAGE: &str = "archive/twin/extract-agreement/osha-mou-1979-03-29.html";
/// The code under test.
pub const SOURCES: [&str; 1] = ["crates/fconc-core/src/jurisdiction.rs"];

const UNREAD: (&str, &str, i32) = ("GATE-REG-03", "TableUnread", 8);
const WORDS: (&str, &str, i32) = ("GATE-REG-03", "WordsDiffer", 8);
const AGENCY: (&str, &str, i32) = ("GATE-REG-03", "AgencyDiffers", 8);
const GUESS: (&str, &str, i32) = ("GATE-REG-03", "GuessAccepted", 8);

/// A workplace: the work, whether on mine property, the side of the stockpile, the agency and the clause.
type Case = (&'static str, Activity, Tri, Option<Side>, Agency, Clause);

/// The plan's workplaces.
const PLANS: [Case; 7] = [
    ("a cement plant", Activity::CementPlant, Tri::Yes, None, Agency::Msha, Clause::CementPlant),
    ("a batch plant in town", Activity::ConcretePlant, Tri::No, None, Agency::Osha, Clause::ConcretePlant),
    ("a batch plant on mine property", Activity::ConcretePlant, Tri::Yes, None, Agency::Osha, Clause::ConcretePlant),
    ("a terminal off mine property", Activity::CementTerminal, Tri::No, None, Agency::Osha, Clause::ConcretePlant),
    (
        "ready-mix after the stockpile, on mine property",
        Activity::ConcretePlant,
        Tri::Yes,
        Some(Side::After),
        Agency::Osha,
        Clause::Stockpile,
    ),
    (
        "ready-mix after the stockpile, in town",
        Activity::ConcretePlant,
        Tri::No,
        Some(Side::After),
        Agency::Osha,
        Clause::Stockpile,
    ),
    ("the quarry beside it", Activity::Quarry, Tri::Yes, None, Agency::Msha, Clause::Mining),
];

fn text<'a>(row: &'a Json, key: &str) -> Option<&'a str> {
    match row.get(key)? {
        Json::Str(text) => Some(text),
        _ => None,
    }
}

/// The table's clauses: name, agency if the clause is about one, and words.
fn clauses(table: &Json) -> Option<Vec<(&str, Option<&str>, &str)>> {
    let Json::Arr(rows) = table.get("clauses")? else { return None };
    rows.iter().map(|row| Some((text(row, "id")?, text(row, "agency"), text(row, "words")?))).collect()
}

/// The gate over the text of [`TABLE`] and the bytes of [`PAGE`].
#[must_use]
pub fn check_jurisdiction(table: &str, page: &[u8]) -> CheckRun {
    let mut run = CheckRun::default();
    let table = Json::parse(table).ok();
    let read = table.as_ref().and_then(|table| Some((text(table.get("source")?, "sha256")?, clauses(table)?)));
    let Some((digest, clauses)) = read else {
        run.violations.push(violation(UNREAD, format!("{TABLE} has no clauses that can be read")));
        return run;
    };

    let found = hex(&sha256(page));
    if found != digest {
        run.violations
            .push(violation(WORDS, format!("{PAGE} has digest {found}, but the table was read from {digest}")));
    }
    let page = String::from_utf8_lossy(page).split_whitespace().collect::<Vec<_>>().join(" ");
    for (id, _, words) in &clauses {
        if !page.contains(&format!("<p>{words}</p>")) {
            run.violations.push(violation(WORDS, format!("{id}: the page has no paragraph {words:?}")));
        }
    }
    run.step("words", format!("{} clauses stand word for word in OSHA's page", clauses.len()));

    for (what, activity, on_mine_property, side, agency, clause) in PLANS {
        let claim = claim(Facts { activity: Some(activity), on_mine_property, side });
        let told = clauses.iter().find(|(id, _, _)| *id == clause.id()).and_then(|(_, agency, _)| *agency);
        let name = if agency == Agency::Msha { "MSHA" } else { "OSHA" };
        if claim.agency != agency || claim.basis != Some(clause) || told != Some(name) {
            let what = format!("{what}: {agency:?} by {clause:?} wanted, {claim:?} found, and the table has {told:?}");
            run.violations.push(violation(AGENCY, what));
        }
    }
    run.step("workplaces", format!("{} as the plan has them", PLANS.len()));

    for field in NO_FACTS {
        if admits(field) != Err(RefusalCode::JurisdictionFromOwnerOrNaics) {
            run.violations.push(violation(GUESS, format!("{field} is taken for a fact")));
        }
    }
    let unknown = Tri::Indeterminate(IndeterminateReason::MissingFacts);
    for facts in [
        Facts { activity: None, on_mine_property: Tri::Yes, side: None },
        Facts { activity: Some(Activity::CementTerminal), on_mine_property: unknown, side: None },
    ] {
        for agency in [Agency::Msha, Agency::Osha] {
            if claim(facts).agrees_with(agency) != Err(RefusalCode::JurisdictionWithoutBoundary) {
                run.violations.push(violation(GUESS, format!("{agency:?} is accepted for {facts:?}")));
            }
        }
    }
    run.step("guesses", format!("{} fields refused with 150, 4 bare names with 151", NO_FACTS.len()));
    run.arith.push((
        "workplaces and refusals".to_owned(),
        format!(
            "{} + {} + 4 = {} cases, 0 mismatches wanted",
            PLANS.len(),
            NO_FACTS.len(),
            PLANS.len() + NO_FACTS.len() + 4
        ),
    ));
    run
}
