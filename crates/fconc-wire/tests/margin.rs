//! What a batch left over (plan §22.1 and §22.9, BD-035): each rule by hand on one load, and every form that a document
//! of costs may not have. The whole answers are compared with another program's in
//! `crates/fconc-cli/tests/recon_margin.rs`.

use fconc_core::refusal::RefusalCode;
use fconc_wire::Json;
use fconc_wire::billing::Billing;
use fconc_wire::margin::{Costs, Margin, Revenue, Row, margin};
use fconc_wire::recon::dollars;
use fconc_wire::records::{LoadBook, LoadEvent};

const MORNING: &str = include_str!("../../../fixtures/tickets/morning.json");
const BILLS: &str = include_str!("../../../fixtures/recon/morning.json");
const COSTS: &str = include_str!("../../../fixtures/recon/costs.json");
/// The day of the invented morning begins here.
const MIDNIGHT: i64 = 1_781_326_800_000_000;
const MINUTE: i64 = 60_000_000;

/// A document without spaces, after these changes.
fn changed(text: &str, changes: &[(&str, &str)]) -> String {
    let mut text = Json::parse(text).unwrap().encode();
    for (old, new) in changes {
        assert!(text.contains(old), "{old}");
        text = text.replace(old, new);
    }
    text
}

fn costs(changes: &[(&str, &str)]) -> Costs {
    Costs::decode_json(&changed(COSTS, changes)).unwrap()
}

/// The morning's second load alone: nine cubic yards that truck 3 loaded at 08:06, brought in 25 minutes from 08:10 on
/// and had unloaded at 09:05.
fn one() -> LoadBook {
    let mut book = LoadBook::decode_json(MORNING).unwrap();
    book.loads.retain(|record| record.load.to_string().ends_with("1f"));
    book
}

/// The same load once more with other ids and the same truck, so many minutes later.
fn and_again(book: &mut LoadBook, minutes: i64) {
    let mut text = one().to_json().encode();
    for (kind, old, new) in [("load", "1f", "f1"), ("ticket", "1e", "f2"), ("batch", "1d", "f3")] {
        let id = |end: &str| format!("{kind}:000000000000000100000000000000{end}");
        assert!(text.contains(&id(old)), "{kind}");
        text = text.replace(&id(old), &id(new));
    }
    let mut later = LoadBook::decode_json(&text).unwrap().loads.remove(0);
    for stamped in &mut later.events {
        stamped.reading.at.0 += minutes * MINUTE;
    }
    book.loads.push(later);
}

fn billed(book: &LoadBook, costs: &Costs) -> Margin {
    margin(book, &Billing::decode_json(BILLS).unwrap(), costs, Revenue::Billed).unwrap()
}

fn agreed(book: &LoadBook, bills: &[(&str, &str)]) -> Margin {
    let bills = Billing::decode_json(&changed(BILLS, bills)).unwrap();
    margin(book, &bills, &costs(&[]), Revenue::Agreed).unwrap()
}

/// Minutes that the trucks were away for each batch, and why where nobody can tell.
fn minutes(found: &Margin) -> Vec<Result<i128, &str>> {
    let told = |row: &Row| row.time.map(|time| time / i128::from(MINUTE));
    found.batches.iter().map(|row| told(row).ok_or_else(|| row.open[0].as_str())).collect()
}

#[test]
fn one_load_by_hand() {
    let found = billed(&one(), &costs(&[]));
    let row = &found.batches[0];
    // 59 minutes from its loading to its end, 25 back, and 10 at the plant: 94 minutes at $78 an hour are $122.20.
    assert_eq!((row.time, row.truck), (Some(94 * i128::from(MINUTE)), Some(12_220)));
    assert_eq!(row.site, 30 * i128::from(MINUTE));
    // Short tons: 1.63473 of cement at $155, 0.70060 of slag cement at $120, 5.56862 of sand at $18, 8.11620 of stone
    // at $22 and 1.19012 of water at $1.50 are $618.03. Pounds: 2.25450 of air entrainer at $0.95 and 1.5 of what
    // was added on the way at $1.60 are $4.54.
    assert_eq!((row.materials, row.other), (Some(62_257), Some(3000)));
    assert_eq!((row.charged, row.credited, row.yards), (Some(113_700), 0, 9000));
    assert_eq!(row.left, Some(113_700 - 12_220 - 62_257 - 3000));
    // $362.23 in 94 minutes, and for nine cubic yards.
    assert_eq!((found.all.each_hour(), found.all.each_yard()), (Some(23_121), Some(4025)));
    // The other tickets' lines and credits are in no batch of this book.
    assert_eq!((dollars(found.not_counted.0), dollars(found.not_counted.1)), ("3012.00".into(), "1037.00".into()));
}

#[test]
fn a_truck_that_is_loaded_again_was_not_away_any_longer() {
    for (later, first) in [
        (200, Ok(94)),
        // Loaded again 11 minutes after it was done: it can't have taken 35 more.
        (70, Ok(70)),
        (59, Ok(59)),
        (58, Err("truck:00000000000000010000000000000003 was loaded again before it was done")),
    ] {
        let mut book = one();
        and_again(&mut book, later);
        assert_eq!(minutes(&billed(&book, &costs(&[]))), [first, Ok(94)], "{later} minutes later");
    }
}

#[test]
fn a_part_in_another_truck_costs_that_trucks_time_too() {
    let mut book = LoadBook::decode_json(MORNING).unwrap();
    let divided = |book: &LoadBook| agreed(book, &[]).batches.remove(3);
    assert_eq!(
        divided(&book).open,
        [
            "ticket:00000000000000010000000000000029: no record says that the load was unloaded, refused or brought back",
            "no record says when truck:00000000000000010000000000000002 was done"
        ]
    );
    // The second part ends as the first did, at 10:45.
    let part = |book: &LoadBook, end: &str| book.loads.iter().position(|record| record.load.to_string().ends_with(end));
    let (first, second) = (part(&book, "25").unwrap(), part(&book, "26").unwrap());
    let events = &book.loads[first].events;
    let mut end = events[events.len() - 2..].to_vec();
    // It arrived with 120 turns of its drum.
    for (stamped, (minute, turns)) in end.iter_mut().zip([(635, 130), (645, 160)]) {
        stamped.reading.at.0 = MIDNIGHT + minute * MINUTE;
        stamped.reading.revolutions = Some(turns);
        if let LoadEvent::Discharged { volume } = &mut stamped.event {
            volume.thousandths = 4000;
        }
    }
    book.loads[second].events.extend(end);
    let row = divided(&book);
    assert!(row.open.is_empty(), "{:?}", row.open);
    // The truck that loaded all: 51 minutes from 09:34 on, 22 back, 10 at the plant. The other one: 66 minutes from
    // 09:39 on, 45 back.
    assert_eq!(row.time, Some((51 + 22 + 10 + 66 + 45) * i128::from(MINUTE)));
    assert_eq!((row.yards, row.site), (10_000, (23 + 15) * i128::from(MINUTE)));
    // Ten cubic yards at $121, twice the haul and twice the Saturday.
    assert_eq!(row.charged, Some(121_000 + 2 * 2500 + 2 * 5000));
}

#[test]
fn a_lots_own_price_comes_before_its_names() {
    // 1.482997 tonnes of cement at $100, instead of 1.63473 short tons at $155.
    let lot =
        r#"{"name":null,"lot_id":"lot:0000000000000001000000000000000a","usd":"100","per":"tonne"},{"name":"cement""#;
    let found = billed(&one(), &costs(&[(r#"{"name":"cement""#, lot)]));
    assert_eq!(found.batches[0].materials, Some(62_257 - 25_338 + 14_830));
}

#[test]
fn what_is_not_known_leaves_a_batch_open() {
    let why = |book: &LoadBook, costs: &Costs| {
        let found = billed(book, costs);
        let row = &found.batches[0];
        assert_eq!((row.left, found.all.open, found.all.charged), (None, 1, 0));
        // An invoice for an open batch is told apart, so that all invoices are accounted for.
        assert_eq!(dollars(found.not_counted.0), "4149.00");
        row.open.clone()
    };
    assert_eq!(
        why(&one(), &costs(&[(r#""name":"water""#, r#""name":"steam""#)])),
        [r#"the costs have no price for "water" (lot:0000000000000001000000000000000e)"#]
    );
    assert_eq!(
        why(&one(), &costs(&[("lot:00000000000000010000000000000010", "lot:00000000000000010000000000000099")])),
        ["the costs have no price for lot:00000000000000010000000000000010"]
    );
    let each_yard =
        r#""each_yd3":[{"cost":"power","mix_code":null,"usd":"0.7"},{"cost":"fibre","mix_code":"5000","usd":"9"}]"#;
    let by_yard = costs(&[(r#""each_yd3":[]"#, each_yard)]);
    // Nine cubic yards at $0.70. The other cost is for another mix.
    assert_eq!(billed(&one(), &by_yard).batches[0].other, Some(3630));
    let metric = one().to_json().encode().replace(r#""unit":"yd3""#, r#""unit":"m3""#);
    let told = why(&LoadBook::decode_json(&metric).unwrap(), &by_yard);
    assert_eq!(told.last().unwrap(), "no ticket says how many cubic yards were batched");
}

#[test]
fn the_same_tickets_under_another_price_book() {
    // Its contract says $121 for a cubic yard, $25 for the haul and $50 on a Saturday.
    assert_eq!(agreed(&one(), &[]).batches[0].charged, Some(9 * 12_100 + 2500 + 5000));
    let dearer = agreed(&one(), &[(r#""usd_per_yd3":"121.00""#, r#""usd_per_yd3":"130.255""#)]);
    // $1,172.295 may be billed as either cent; the lower one counts.
    assert_eq!(dearer.batches[0].charged, Some(117_229 + 2500 + 5000));
    let row = &agreed(&one(), &[(r#""mix_code":"4000-AE""#, r#""mix_code":"3000""#)]).batches[0];
    assert_eq!((row.charged, row.left, row.open.len()), (None, None, 1));
    assert!(row.open[0].starts_with("ticket:0000000000000001000000000000001e, concrete: "), "{:?}", row.open);
    let row = &agreed(&one(), &[(r#""until":"2027-01-01""#, r#""until":"2026-06-13""#)]).batches[0];
    assert_eq!((row.charged, row.left), (None, None));
    assert_eq!(row.open, ["ticket:0000000000000001000000000000001e: no contract covers it"]);
}

#[test]
fn the_charge_for_a_small_order_is_in_no_batch() {
    // One of the morning's loads alone, with a contract that has a clause for orders below ten cubic yards.
    let small = |end: &str| {
        let mut book = LoadBook::decode_json(MORNING).unwrap();
        book.loads.retain(|record| record.load.to_string().ends_with(end));
        let last = (r#"{"up_to_yd3":"5.75","usd":"25.00"}"#, r#"{"up_to_yd3":"9.5","usd":"40.00"}"#);
        agreed(&book, &[(r#""below_yd3":"6""#, r#""below_yd3":"10""#), last])
    };
    // A site refused this one, and another took 7.5 cubic yards of it for its own order.
    let found = small("23");
    let batch = found.batches[0].left.unwrap();
    assert!(found.orders.is_empty() && found.customers.is_empty());
    // The charge for that order has no other place than beside the batch.
    assert_eq!((found.between, found.all.left), ((1, batch + 4000), batch + 4000));
    // Nine cubic yards that went to one order: its sums have the charge.
    let found = small("1f");
    let batch = found.batches[0].left.unwrap();
    assert_eq!((found.orders[0].2.left, found.customers[0].2.left), (batch + 4000, batch + 4000));
    assert_eq!((found.between, found.all.left), ((0, 0), batch + 4000));
}

#[test]
fn a_cost_beyond_128_bits_is_refused() {
    let dear = [(r#""usd":"155.00","per":"short_ton""#, r#""usd":"999999999.9999","per":"lb""#)];
    let heavy = one().to_json().encode().replace("1482996666912", "100000000000000");
    let bills = Billing::decode_json(BILLS).unwrap();
    assert!(margin(&one(), &bills, &costs(&dear), Revenue::Billed).is_ok());
    let heavy = LoadBook::decode_json(&heavy).unwrap();
    let error = margin(&heavy, &bills, &costs(&dear), Revenue::Billed).unwrap_err();
    assert_eq!(error.refusal, Some(RefusalCode::QuantityOverflow), "{}", error.detail);
}

#[test]
fn a_document_of_another_form_is_refused() {
    let exact = Some(RefusalCode::NonCanonicalExactInteger);
    let cement = r#"{"name":"cement","lot_id":null,"usd":"155.00","per":"short_ton"}"#;
    let twice = format!("{cement},{cement}");
    for (old, new, exit, code) in [
        ("fconc.recon.costs.v1", "fconc.recon.costs.v2", 8, None),
        (r#""world":"Sim""#, r#""world":"Toy""#, 8, None),
        (r#""world":"Sim""#, r#""world":"Sim","more":null"#, 8, None),
        (r#""world":"Sim""#, r#""world":"Sim","world":"Sim""#, 3, exact),
        (r#""each_yd3":[]"#, r#""each_yard":[]"#, 8, None),
        (cement, twice.as_str(), 8, None),
        (r#""name":"cement""#, r#""name":null"#, 8, None),
        (r#""name":null"#, r#""name":"more air""#, 8, None),
        (r#""per":"short_ton""#, r#""per":"ton""#, 8, None),
        (r#""usd":"155.00""#, r#""usd":155"#, 3, exact),
        (r#""usd":"155.00""#, r#""usd":"-155.00""#, 8, None),
        (r#""usd":"155.00""#, r#""usd":"155.00001""#, 8, None),
        (r#""usd":"155.00""#, r#""usd":"1000000000""#, 8, None),
        (r#""plant_min":"10""#, r#""plant_min":null"#, 3, exact),
        (r#""each_batch":[{"#, r#""each_batch":[{"cost":"plant","usd":"1"},{"#, 8, None),
        (r#""each_batch":[{"#, r#""each_batch":[{"mix_code":null,"#, 8, None),
    ] {
        let text = Json::parse(COSTS).unwrap().encode();
        assert!(text.contains(old), "{old}");
        let error = Costs::decode_json(&text.replacen(old, new, 1)).unwrap_err();
        assert_eq!((error.exit, error.refusal), (exit, code), "{new}: {}", error.detail);
    }
    // One name for two costs of a cubic yard is fine when they are for two mixes.
    let two = r#""each_yd3":[{"cost":"a","mix_code":null,"usd":"1"},{"cost":"a","mix_code":"5000","usd":"1"}]"#;
    assert_eq!(costs(&[(r#""each_yd3":[]"#, two)]).each_yard.len(), 2);
}
