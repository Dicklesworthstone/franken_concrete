//! Complete bounded supplied-input returned-concrete replay with immutable receipts.
mod input;
mod render;

use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::returns::Book;

const LIMITATION: &str = "Supplied Sim declarations and handoff receipts only. Source, purchaser, custody, freshness and permit authority are not authenticated. Terminal batch/processor/reclaimer contributions are not modeled finished products, younger complete batches, salvage revenue or operational releases. Physical water is distinct from dosage water. No blending, reaction/phase evolution, strength, driver HOS, legal-load admission, durable execution, cash settlement or authority to actuate is established.";

pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let source = s::load(args)?;
    let (_, output) = evaluate(&source.value, &source.digest.to_hex(), "ExactContainingInputBytes")?;
    Ok(VerbOutput::LoadReturns(JsonDocument(output)))
}

/// Replay the same complete inventory for a standalone audit or a containing supplied dispatch snapshot.
pub(super) fn evaluate(value: &Json, digest: &str, digest_scope: &str) -> Result<(Book, Json), CliError> {
    let scenario = input::parse(value)?;
    let mut book = Book::new(scenario.as_of, scenario.basis, scenario.opening)?;
    let mut events = Vec::new();
    let mut unique = 0_usize;
    let mut duplicates = 0_usize;
    let mut refused = 0_usize;
    for event in scenario.events {
        let application = book.apply(event.clone())?;
        if application.replayed {
            duplicates += 1;
        } else {
            unique += 1;
            refused += usize::from(application.outcome.is_err());
        }
        events.push(render::event(&event, &application));
    }
    let lots = book.lots().values().map(|lot| render::lot(&book, lot, &scenario.terms)).collect::<Result<_, _>>()?;
    let custody = book
        .occupied_trucks()?
        .into_iter()
        .map(|(truck, mass)| Json::obj(vec![("truck", Json::Str(truck)), ("mass_ug", Json::Str(mass.to_string()))]))
        .collect();
    let authorities = book
        .authorities()
        .values()
        .map(|usage| {
            Json::obj(vec![
                ("authority", render::authority(&usage.authority)),
                ("used_mass_ug", Json::Str(usage.used_mass_ug.to_string())),
            ])
        })
        .collect();
    let money = s::required(value, "money")?.clone();
    let output = Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::str(digest)),
        ("input_digest_scope", Json::str(digest_scope)),
        ("evaluation", Json::str("CompletedReplayAudit")),
        ("permission_to_release", Json::Bool(false)),
        ("supplied", value.clone()),
        ("as_of_us", Json::Str(scenario.as_of.0.to_string())),
        ("last_observed_us", Json::Str(book.clock().0.to_string())),
        ("money", money),
        ("unique_events", Json::Str(unique.to_string())),
        ("duplicate_events", Json::Str(duplicates.to_string())),
        ("refused_events", Json::Str(refused.to_string())),
        ("events", Json::Arr(events)),
        ("lots", Json::Arr(lots)),
        ("custody", Json::Arr(custody)),
        ("balances", render::balance(&book.balance()?)?),
        ("charges", Json::Arr(book.charges().iter().map(render::charge).collect())),
        ("wash_water", Json::Arr(book.water().iter().map(render::water).collect())),
        ("authorities", Json::Arr(authorities)),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok((book, output))
}
