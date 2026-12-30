//! GATE-MKT-02 (plan §22.9, BD-035): `check-price-replay`.
//!
//! The plan works out three loads by hand (§22.1, KAT-CON-13): 8.5 cubic yards that leave $491.80, 7 that leave
//! $323.80, and a small load that is billed $913, of which $30 are conceded. The gate gives their tickets, contracts,
//! bills and costs to the code behind `fconc recon margin` and compares every cent with the plan's own arithmetic,
//! which stands here as whole numbers.
//!
//! It also replays the bills from the contracts and the tickets alone, with every invoice and credit taken away
//! (INV-MKT-3); a price that begins later must change none of them. And it raises a price, a truck's hour and the
//! concession one at a time: each must move the result by just as much as it should.
//!
//! Not checked here: that anybody pays these prices or has these costs. They are the plan's example.

use fconc_core::gaterec::json::Json;
use fconc_wire::billing::Billing;
use fconc_wire::margin::{Costs, Margin, Revenue, margin};
use fconc_wire::recon::dollars;
use fconc_wire::records::LoadBook;

use super::{CheckRun, violation};

/// The plan's loads, their contracts and bills, and their costs.
pub const FILES: [&str; 3] =
    ["fixtures/recon/plan_loads.json", "fixtures/recon/plan_billing.json", "fixtures/recon/plan_costs.json"];

const UNREAD: (&str, &str, i32) = ("GATE-MKT-02", "FixtureUnread", 8);
const DIFFERS: (&str, &str, i32) = ("GATE-MKT-02", "CentsDiffer", 8);
const REPLAY: (&str, &str, i32) = ("GATE-MKT-02", "PriceBookReplayDiffers", 8);
const BLIND: (&str, &str, i32) = ("GATE-MKT-02", "ChangeNotSeen", 8);

/// The plan's three loads: hundredths of a cubic yard, minutes of the truck, cents billed and conceded. The small one
/// is billed 4 cubic yards at $185, 2 missing ones at $40, 45 minutes at $100 an hour, and $12 and $6 of charges.
const LOADS: [(i128, i128, i128, i128); 3] = [
    (850, 99, 850 * 185, 0),
    (700, 144, 700 * 185, 0),
    (400, 129, 400 * 185 + 200 * 40 + 45 * 10_000 / 60 + 1200 + 600, 3000),
];
/// What the plan prints for them, in cents; it does not print the last one.
const PRINTED: [Option<i128>; 3] = [Some(49_180), Some(32_380), None];

/// Cents that a load leaves by hand: $112 of materials for each cubic yard, and $78 for each hour of the truck.
fn by_hand((yards, minutes, billed, conceded): (i128, i128, i128, i128)) -> i128 {
    billed - conceded - yards * 112 - minutes * 7800 / 60
}

/// The cents of one batch: sold for, given back, left.
fn cents(found: &Margin) -> Vec<Option<(i128, i128, i128)>> {
    found.batches.iter().map(|row| Some((row.charged?, row.credited, row.left?))).collect()
}

/// The gate over the texts of [`FILES`].
#[must_use]
pub fn check_price_replay(loads: &str, billing: &str, costs: &str) -> CheckRun {
    let mut run = CheckRun::default();
    let answer = |billing: &str, costs: &str, revenue: Revenue| {
        let bad = |error: fconc_wire::decode::WireDecodeError| error.detail;
        let book = LoadBook::decode_json(loads).map_err(bad)?;
        let (billing, costs) = (Billing::decode_json(billing).map_err(bad)?, Costs::decode_json(costs).map_err(bad)?);
        margin(&book, &billing, &costs, revenue).map_err(bad).map(|found| cents(&found))
    };
    let compact = |text: &str| Json::parse(text).map(|value| value.encode()).unwrap_or_default();
    let (billing, costs) = (compact(billing), compact(costs));

    let hand: Vec<_> = LOADS.iter().map(|load| Some((load.2, load.3, by_hand(*load)))).collect();
    match answer(&billing, &costs, Revenue::Billed) {
        Ok(found) if found == hand => {}
        Ok(found) => run.violations.push(violation(DIFFERS, format!("{found:?} here, {hand:?} by hand"))),
        Err(why) => {
            run.violations.push(violation(UNREAD, why));
            return run;
        }
    }
    for (load, printed) in LOADS.iter().zip(PRINTED) {
        if printed.is_some_and(|cents| cents != by_hand(*load)) {
            run.violations.push(violation(DIFFERS, format!("the plan prints {printed:?} for {load:?}")));
        }
    }
    run.step("the plan's loads", format!("{} loads, each part to the cent", LOADS.len()));

    // The book and the tickets alone.
    let bare = match Json::parse(&billing) {
        Ok(Json::Obj(pairs)) => Json::Obj(
            pairs
                .into_iter()
                .map(|(key, value)| {
                    let paper = key == "invoices" || key == "credits";
                    (key, if paper { Json::Arr(Vec::new()) } else { value })
                })
                .collect(),
        )
        .encode(),
        _ => String::new(),
    };
    let sold: Vec<_> = LOADS.iter().map(|load| Some((load.2, 0, by_hand(*load) + load.3))).collect();
    let row = r#"{"mix_code":"4000-AE","from":"2026-06-13","usd_per_yd3":"185.00"}"#;
    let later = format!(r#"{row},{{"mix_code":"4000-AE","from":"2026-06-14","usd_per_yd3":"201.00"}}"#);
    for (what, book) in [("the book alone", bare.clone()), ("a later price added", bare.replace(row, &later))] {
        let found = answer(&book, &costs, Revenue::Agreed);
        if found.as_ref() != Ok(&sold) || (what != "the book alone" && book == bare) {
            run.violations.push(violation(REPLAY, format!("{what}: {found:?}, and the bills say {sold:?}")));
        }
    }
    run.step("replay", "three bills from the contracts and the tickets, also after a later price was added");

    // One thing changed at a time, and the cents by which each load must move.
    let moves = |by: fn(&(i128, i128, i128, i128)) -> i128| LOADS.iter().map(by).collect::<Vec<_>>();
    let cases = [
        ("concrete at $184", Revenue::Agreed, true, ("185.00", "184.00"), moves(|load| -load.0)),
        ("a truck at $84 an hour", Revenue::Billed, false, ("78.00", "84.00"), moves(|load| -load.1 * 10)),
        ("a concession of $29", Revenue::Billed, true, ("30.00", "29.00"), moves(|load| load.3 / 30)),
    ];
    let tried = cases.len();
    for (what, revenue, of_bills, (old, new), by) in cases {
        let change = |text: &str, here: bool| {
            let quoted = |value: &str| format!("\"{value}\"");
            if here { text.replace(&quoted(old), &quoted(new)) } else { text.to_owned() }
        };
        let left = |billing: &str, costs: &str| {
            let rows = answer(billing, costs, revenue).unwrap_or_default();
            rows.into_iter().map(|row| row.map(|(_, _, left)| left)).collect::<Option<Vec<_>>>().unwrap_or_default()
        };
        let before = left(&billing, &costs);
        let after = left(&change(&billing, of_bills), &change(&costs, !of_bills));
        let found: Vec<_> = after.iter().zip(&before).map(|(after, before)| after - before).collect();
        if found != by {
            run.violations.push(violation(BLIND, format!("{what} moves {found:?} cents, and should move {by:?}")));
        }
    }
    run.step("one change at a time", format!("{tried} changes, each moves every load by its cents"));

    let shown: Vec<_> = LOADS.iter().map(|load| format!("${}", dollars(by_hand(*load)))).collect();
    run.arith.push((
        "left over".to_owned(),
        format!(
            "8.5 yd3 x ($185 - $112) - 99 min x $78/h = {}; 7 yd3 in 144 min {}; 4 yd3 in 129 min, billed $913.00 less \
             $30.00, {}",
            shown[0], shown[1], shown[2]
        ),
    ));
    run
}
