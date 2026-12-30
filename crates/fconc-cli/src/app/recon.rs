//! `fconc recon run` (plan §19.11, BD-041): what the invoices left out or charged too much, held against the tickets.

use super::gym::{num, or_null};
use super::{CliError, Json, JsonDocument, VerbOutput, options, scenario};
use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::refusal::RefusalCode;
use fconc_wire::billing::{Billing, written};
use fconc_wire::decode::{WireDecodeError, parse_strict_json};
use fconc_wire::recon::{Item, Report, Seen, Sums, Unsettled, dollars, reconcile};
use fconc_wire::records::{LoadBook, World};
use fconc_wire::verbs::Verb;

const LIMITATION: &str = "This compares records that you supplied, and nobody has checked them. An item says that a bill and a contract, as they were typed in, do not fit a ticket; whether to bill, credit or ask is for people to decide. Water, mixes and strength are not judged here, and a charge for a cancelled order is not known to it. Only simulated loads are read.";

pub(super) fn wire(error: WireDecodeError) -> CliError {
    CliError { exit: error.exit, code: error.refusal, also: Vec::new(), what: error.detail }
}

pub(super) fn read(option: &str, path: &str) -> Result<(String, ContentHash), CliError> {
    let bytes = scenario::bytes(option, path)?;
    let digest = hash_bytes(&bytes);
    let text = String::from_utf8(bytes).map_err(|_| CliError::usage(format!("--{option} must contain UTF-8 JSON")))?;
    Ok((text, digest))
}

/// The loads of a `FMT-LOADEV-1` document, or those that a saved answer of `fconc gym loads --events yes` holds in its
/// data.
pub(super) fn simulated(text: &str) -> Result<LoadBook, CliError> {
    let value = parse_strict_json(text).map_err(wire)?;
    let of_a_day = value.get("verb") == Some(&Json::str(Verb::GymLoads.spec().name));
    let saved = of_a_day.then(|| value.get("data")?.get("load_events")).flatten();
    LoadBook::from_json(saved.unwrap_or(&value)).map_err(wire)
}

/// `fconc recon run`.
pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["loads", "billing"], &[])?;
    let (loads, loads_digest) = read("loads", opts.required("loads")?)?;
    let (billing, billing_digest) = read("billing", opts.required("billing")?)?;
    let book = simulated(&loads)?;
    let billing = Billing::decode_json(&billing).map_err(wire)?;
    if book.world != World::Sim || billing.world != World::Sim {
        return Err(CliError::domain(
            RefusalCode::VerbNotAllowed,
            "recon run reads simulated loads and bills only: \"world\" must be Sim in both files",
        ));
    }
    let report = reconcile(&book, &billing).map_err(wire)?;
    let items = report.items.iter().map(|item| shown(item, &billing)).collect::<Result<_, _>>()?;
    let mut plants: Vec<_> = report.plants.iter().map(|(plant, sums)| (plant.to_string(), sums)).collect();
    plants.sort_by(|a, b| a.0.cmp(&b.0));
    let output = Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(loads_digest.to_hex())),
        ("billing_digest", Json::Str(billing_digest.to_hex())),
        ("summary", summary(&report)),
        ("contracts", Json::Arr(report.contracts.iter().map(|(name, sums)| part("contract_id", name, sums)).collect())),
        ("plants", Json::Arr(plants.iter().map(|(name, sums)| part("plant_id", name, sums)).collect())),
        ("items", Json::Arr(items)),
        (
            "conceded",
            Json::Arr(
                report
                    .conceded
                    .iter()
                    .map(|each| {
                        Json::obj(vec![
                            ("credit_id", Json::str(&each.credit)),
                            ("ticket_id", num(each.ticket)),
                            ("charge", Json::str(&each.charge)),
                            ("usd", usd(each.cents)),
                            ("cause", Json::str(each.cause)),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("unsettled", Json::Arr(report.unsettled.iter().map(open).collect())),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::ReconRun(JsonDocument(output)))
}

fn usd(cents: i128) -> Json {
    Json::Str(dollars(cents))
}

/// Thousandths as a decimal without zeros at its end.
pub(super) fn decimal(thousandths: u64) -> Json {
    let text = format!("{}.{:03}", thousandths / 1000, thousandths % 1000);
    Json::Str(text.trim_end_matches('0').trim_end_matches('.').to_owned())
}

fn sums(of: &Sums) -> Vec<(&'static str, Json)> {
    vec![
        ("delivered", num(of.delivered)),
        ("yd3", decimal(of.yards)),
        ("undercharged_usd", usd(of.undercharged)),
        ("overcharged_usd", usd(of.overcharged)),
        ("to_ask_usd", usd(of.to_ask)),
        ("conceded_usd", usd(of.conceded)),
    ]
}

fn part(key: &'static str, name: &str, of: &Sums) -> Json {
    let mut pairs = vec![(key, Json::str(name))];
    pairs.extend(sums(of));
    Json::obj(pairs)
}

fn summary(report: &Report) -> Json {
    let all = &report.all;
    // Tenths of a cent for each cubic yard, half up.
    let yards = i128::from(all.yards);
    let each = (yards > 0).then(|| (all.undercharged * 20_000 + yards) / (2 * yards));
    let mut pairs = vec![("tickets", num(report.tickets))];
    pairs.extend(sums(all));
    pairs.extend([
        ("undercharged_usd_per_yd3", or_null(each.map(|each| format!("{}.{:03}", each / 1000, each % 1000)))),
        ("billed_usd", usd(report.billed)),
        ("credited_usd", usd(report.credited)),
        ("items", num(report.items.len())),
        ("unsettled", num(report.unsettled.len())),
    ]);
    Json::obj(pairs)
}

fn shown(item: &Item, billing: &Billing) -> Result<Json, CliError> {
    let seen = |each: &Seen| {
        let (day, of_day) = billing.local(each.at).map_err(wire)?;
        let seconds = of_day / 1_000_000;
        let time = format!("{:02}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60);
        Ok(Json::obj(vec![
            ("load_id", num(each.load)),
            ("event", Json::str(each.event)),
            ("at_us", num(each.at.0)),
            ("local", Json::Str(format!("{}T{time}", written(day)))),
        ]))
    };
    let events = item.events.iter().map(seen).collect::<Result<_, CliError>>()?;
    let line = |(invoice, number): &(String, usize)| {
        Json::obj(vec![("invoice_id", Json::str(invoice)), ("line", num(number))])
    };
    let due = item.due.map(|(least, most)| Json::obj(vec![("least", usd(least)), ("most", usd(most))]));
    Ok(Json::obj(vec![
        ("kind", Json::str(item.kind.name())),
        ("side", Json::str(item.kind.side().name())),
        ("usd", item.cents.map_or(Json::Null, usd)),
        ("charge", or_null(item.charge.as_ref())),
        ("contract_id", or_null(item.contract.as_ref())),
        ("order_id", or_null(item.order)),
        ("plant_id", or_null(item.plant)),
        ("ticket_ids", Json::Arr(item.tickets.iter().map(num).collect())),
        ("due_usd", due.unwrap_or(Json::Null)),
        ("billed_usd", usd(item.billed)),
        ("why", Json::str(&item.why)),
        ("events", Json::Arr(events)),
        ("invoice_lines", Json::Arr(item.lines.iter().map(line).collect())),
        ("credit_ids", Json::Arr(item.credits.iter().map(|credit| Json::str(credit)).collect())),
    ]))
}

fn open(each: &Unsettled) -> Json {
    Json::obj(vec![
        ("load_id", num(each.load)),
        ("ticket_id", or_null(each.ticket)),
        ("charge", or_null(each.charge.as_ref())),
        ("billed_usd", usd(each.billed)),
        ("why", Json::str(&each.why)),
    ])
}
