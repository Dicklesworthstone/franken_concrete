//! `fconc recon margin` (plan §22.9, BD-035): what each batch, order and customer left over.

use super::gym::{num, or_null};
use super::recon::{decimal, read, simulated, wire};
use super::{CliError, Json, JsonDocument, VerbOutput, options};
use fconc_core::refusal::RefusalCode;
use fconc_wire::billing::Billing;
use fconc_wire::margin::{Costs, Margin, Revenue, Row, Total, each_hour, margin};
use fconc_wire::recon::dollars;
use fconc_wire::records::World;

const LIMITATION: &str = "This adds up records and costs that you supplied, and nobody has checked them. What is left has to pay for the plant, the office and the owners; it is no profit. A truck's way back is taken to last as long as its longest way out. Concrete that came back is worth nothing here. An hour of a truck counts the same on a slack day and on a day when trucks are short. What a customer brings on other days, and whether to change a price, is for people to judge. Only simulated records are read.";

/// Cents that may be negative.
fn usd(cents: i128) -> Json {
    let sign = if cents < 0 { "-" } else { "" };
    Json::Str(format!("{sign}{}", dollars(cents.abs())))
}

fn maybe(cents: Option<i128>) -> Json {
    cents.map_or(Json::Null, usd)
}

/// Minutes to the tenth, a half upwards.
fn minutes(us: i128) -> Json {
    let tenths = (us + 3_000_000) / 6_000_000;
    Json::Str(format!("{}.{}", tenths / 10, tenths % 10))
}

fn sums(of: &Total) -> Vec<(&'static str, Json)> {
    vec![
        ("batches", num(of.batches)),
        ("open", num(of.open)),
        ("open_order_charges", num(of.open_fees)),
        ("delivered_yd3", decimal(of.yards)),
        ("charged_usd", usd(of.charged)),
        ("credited_usd", usd(of.credited)),
        ("materials_usd", usd(of.materials)),
        ("truck_min", minutes(of.time)),
        ("site_min", minutes(of.site)),
        ("truck_usd", usd(of.truck)),
        ("other_usd", usd(of.other)),
        ("left_usd", usd(of.left)),
        ("left_usd_per_truck_hour", maybe(of.each_hour())),
        ("left_usd_per_yd3", maybe(of.each_yard())),
    ]
}

fn summary(found: &Margin, revenue: Revenue) -> Json {
    let some = |(count, left): (usize, i128)| Json::obj(vec![("batches", num(count)), ("left_usd", usd(left))]);
    let mut pairs = sums(&found.all);
    pairs.push(("nothing_delivered", some(found.useless)));
    pairs.push(("between_orders", some(found.between)));
    let (charged, credited) = found.not_counted;
    let billed = Json::obj(vec![("charged_usd", usd(charged)), ("credited_usd", usd(credited))]);
    pairs.push(("not_counted", if revenue == Revenue::Billed { billed } else { Json::Null }));
    Json::obj(pairs)
}

fn batch(row: &Row) -> Json {
    let hourly = row.left.zip(row.time).and_then(|(left, time)| each_hour(left, time));
    Json::obj(vec![
        ("load_id", num(row.load)),
        ("order_ids", Json::Arr(row.orders.iter().map(num).collect())),
        ("ticket_ids", Json::Arr(row.tickets.iter().map(num).collect())),
        ("delivered_yd3", decimal(row.yards)),
        ("charged_usd", maybe(row.charged)),
        ("credited_usd", usd(row.credited)),
        ("materials_usd", maybe(row.materials)),
        ("truck_min", row.time.map_or(Json::Null, minutes)),
        ("site_min", minutes(row.site)),
        ("truck_usd", maybe(row.truck)),
        ("other_usd", maybe(row.other)),
        ("left_usd", maybe(row.left)),
        ("left_usd_per_truck_hour", maybe(hourly)),
        ("not_known", Json::Arr(row.open.iter().map(|why| Json::str(why)).collect())),
    ])
}

/// `fconc recon margin`.
pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["loads", "billing", "costs", "revenue"], &[])?;
    let (word, revenue) = match opts.optional("revenue") {
        None | Some("billed") => ("billed", Revenue::Billed),
        Some("agreed") => ("agreed", Revenue::Agreed),
        Some(_) => return Err(CliError::usage("--revenue must be billed or agreed")),
    };
    let (loads, loads_digest) = read("loads", opts.required("loads")?)?;
    let (billing, billing_digest) = read("billing", opts.required("billing")?)?;
    let (costs, costs_digest) = read("costs", opts.required("costs")?)?;
    let book = simulated(&loads)?;
    let billing = Billing::decode_json(&billing).map_err(wire)?;
    let costs = Costs::decode_json(&costs).map_err(wire)?;
    if [book.world, billing.world, costs.world].iter().any(|world| *world != World::Sim) {
        return Err(CliError::domain(
            RefusalCode::VerbNotAllowed,
            "recon margin reads simulated loads, bills and costs only: \"world\" must be Sim in all three files",
        ));
    }
    let found = margin(&book, &billing, &costs, revenue).map_err(wire)?;
    let customers = found.customers.iter().map(|(customer, orders, total)| {
        let mut pairs = vec![("customer_id", or_null(*customer)), ("orders", num(orders))];
        pairs.extend(sums(total));
        Json::obj(pairs)
    });
    let orders = found.orders.iter().map(|(order, customer, total)| {
        let mut pairs = vec![("order_id", num(order)), ("customer_id", or_null(*customer))];
        pairs.extend(sums(total));
        Json::obj(pairs)
    });
    let output = Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(loads_digest.to_hex())),
        ("billing_digest", Json::Str(billing_digest.to_hex())),
        ("costs_digest", Json::Str(costs_digest.to_hex())),
        ("revenue", Json::str(word)),
        ("summary", summary(&found, revenue)),
        ("customers", Json::Arr(customers.collect())),
        ("orders", Json::Arr(orders.collect())),
        ("batches", Json::Arr(found.batches.iter().map(batch).collect())),
        ("limitation", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::ReconMargin(JsonDocument(output)))
}
