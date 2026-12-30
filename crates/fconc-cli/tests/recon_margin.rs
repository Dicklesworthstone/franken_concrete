//! `fconc recon margin` (plan §22.9, BD-035): the plan's three loads to the cent (GATE-MKT-02), and four books against
//! the answers of `tools/recon/margin.py`, which is other code. The rules one by one are in
//! `crates/fconc-wire/tests/margin.rs`.

use fconc_core::gaterec::json::Json;
use fconc_wire::decode::decode_envelope;
use std::path::{Path, PathBuf};
use std::process::Command;

fn fconc(args: &[&str]) -> (i32, Json) {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    decode_envelope(&raw).unwrap();
    (output.status.code().unwrap(), Json::parse(&raw).unwrap())
}

fn at<'a>(value: &'a Json, path: &str) -> &'a Json {
    path.split('.').fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("{path}: no {key}")))
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("not a list: {}", value.encode()) };
    items
}

fn text(value: &Json) -> &str {
    let Json::Str(text) = value else { panic!("not a text: {}", value.encode()) };
    text
}

/// Cents, which may be negative.
fn cents(value: &Json) -> i128 {
    let digits = text(value).replacen('.', "", 1);
    assert_eq!(digits.len() + 1, text(value).len());
    digits.parse().unwrap()
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures").join(name)
}

fn read(name: &str) -> String {
    std::fs::read_to_string(fixture(name)).unwrap()
}

fn file(name: &str, content: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("recon-margin-{name}.json"));
    std::fs::write(&path, content).unwrap();
    path
}

fn margin(loads: &Path, billing: &Path, costs: &Path, revenue: &str) -> (i32, Json) {
    let [loads, billing, costs] = [loads, billing, costs].map(|path| path.to_str().unwrap());
    fconc(&["recon", "margin", "--loads", loads, "--billing", billing, "--costs", costs, "--revenue", revenue])
}

/// Without the sentences, which the other program does not write.
fn plain(row: &Json) -> Json {
    let Json::Obj(pairs) = row else { panic!("not an object: {}", row.encode()) };
    Json::Obj(pairs.iter().filter(|(key, _)| key != "not_known").cloned().collect())
}

/// The loads, the bills and the costs of each book that the other program answered.
const BOOKS: [(&str, [&str; 3]); 4] = [
    ("plan", ["recon/plan_loads.json", "recon/plan_billing.json", "recon/plan_costs.json"]),
    ("morning", ["tickets/morning.json", "recon/morning.json", "recon/costs.json"]),
    ("drawn", ["recon/drawn_loads.json", "recon/drawn_billing.json", "recon/costs.json"]),
    ("busy", ["recon/busy_loads.json", "recon/drawn_billing.json", "recon/costs.json"]),
];

#[test]
fn another_program_comes_to_the_same_answers() {
    let theirs = Json::parse(&read("recon/margin_answers.json")).unwrap();
    for (book, [loads, billing, costs]) in BOOKS {
        for revenue in ["billed", "agreed"] {
            let (exit, mine) = margin(&fixture(loads), &fixture(billing), &fixture(costs), revenue);
            assert_eq!(exit, 0, "{}", mine.encode());
            let (mine, theirs) = (at(&mine, "data"), at(at(&theirs, book), revenue));
            assert_eq!(text(at(mine, "revenue")), revenue);
            assert_eq!(at(mine, "summary").encode(), at(theirs, "summary").encode(), "{book} {revenue}");
            for part in ["customers", "orders", "batches"] {
                let (mine, theirs) = (items(at(mine, part)), items(at(theirs, part)));
                assert_eq!(mine.len(), theirs.len(), "{book} {revenue} {part}");
                // One by one, so that a difference is easy to read.
                for (mine, theirs) in mine.iter().zip(theirs) {
                    assert_eq!(plain(mine).encode(), theirs.encode(), "{book} {revenue} {part}");
                }
            }
            // An open batch says why, and one that is not open has nothing to say.
            for row in items(at(mine, "batches")) {
                let open = *at(row, "left_usd") == Json::Null;
                assert_eq!(items(at(row, "not_known")).is_empty(), !open, "{}", row.encode());
            }
        }
    }
}

#[test]
fn the_plans_loads_come_out_to_the_cent() {
    let [loads, billing, costs] = BOOKS[0].1.map(fixture);
    let (exit, answer) = margin(&loads, &billing, &costs, "billed");
    assert_eq!(exit, 0, "{}", answer.encode());
    let rows = items(at(&answer, "data.batches"));
    let of = |row: usize, field: &str| text(at(&rows[row], field)).to_owned();
    // KAT-CON-13: 8.5 yd3 x ($185 - $112) - 1.65 h x $78 = $491.80, which is $298.06 for each hour of the truck.
    assert_eq!((of(0, "delivered_yd3"), of(0, "truck_min")), ("8.5".to_owned(), "99.0".to_owned()));
    assert_eq!(cents(at(&rows[0], "left_usd")), 85 * (185 - 112) * 10 - 165 * 78);
    assert_eq!((of(0, "left_usd"), of(0, "left_usd_per_truck_hour")), ("491.80".to_owned(), "298.06".to_owned()));
    // 7 yd3 in 2.4 hours.
    assert_eq!(cents(at(&rows[1], "left_usd")), 700 * (185 - 112) - 240 * 78);
    assert_eq!(of(1, "left_usd"), "323.80");
    // The short load: a bill of $913 of which $30 were conceded.
    assert_eq!((of(2, "charged_usd"), of(2, "credited_usd")), ("913.00".to_owned(), "30.00".to_owned()));
    assert_eq!(cents(at(&rows[2], "left_usd")), 88_300 - 400 * 112 - 215 * 78);
}

#[test]
fn nothing_is_lost_between_the_batches_and_the_sums() {
    for (_, [loads, billing, costs]) in BOOKS {
        let (_, answer) = margin(&fixture(loads), &fixture(billing), &fixture(costs), "billed");
        let data = at(&answer, "data");
        let all = |field: &str| cents(at(at(data, "summary"), field));
        let sum = |part: &str, field: &str| items(at(data, part)).iter().map(|row| cents(at(row, field))).sum::<i128>();
        assert_eq!(
            all("left_usd"),
            all("charged_usd") - all("credited_usd") - all("materials_usd") - all("truck_usd") - all("other_usd")
        );
        for part in ["orders", "customers"] {
            assert_eq!(sum(part, "left_usd") + cents(at(data, "summary.between_orders.left_usd")), all("left_usd"));
        }
        // Every invoice line and every credit is somewhere.
        let bills = Json::parse(&read(billing)).unwrap();
        let lines = items(at(&bills, "invoices")).iter().flat_map(|invoice| items(at(invoice, "lines")));
        let billed: i128 = lines.map(|line| cents(at(line, "usd"))).sum();
        let credited: i128 = items(at(&bills, "credits")).iter().map(|credit| cents(at(credit, "usd"))).sum();
        assert_eq!(all("charged_usd") + cents(at(data, "summary.not_counted.charged_usd")), billed);
        assert_eq!(all("credited_usd") + cents(at(data, "summary.not_counted.credited_usd")), credited);
    }
}

#[test]
fn a_saved_simulated_day_can_be_read_as_it_is() {
    let seed = "31";
    let (exit, day) = fconc(&["gym", "loads", "--seed", seed, "--events", "yes"]);
    assert_eq!(exit, 0, "{}", day.encode());
    let loads = file("day", &day.encode());
    // The simulated day begins at 0 us, long before the clock of these bills.
    let (exit, late) = margin(&loads, &fixture("recon/plan_billing.json"), &fixture("recon/plan_costs.json"), "billed");
    assert_eq!(exit, 8);
    assert!(text(at(&late, "data.error")).contains("the clock has no reading"), "{}", late.encode());
    let bills = read("recon/plan_billing.json")
        .replace("1781326800000000", "0")
        .replace("2026-06-13T00:00", "1970-01-01T00:00");
    let bills = file("bills-of-the-day", &bills);
    let (exit, answer) = margin(&loads, &bills, &fixture("recon/plan_costs.json"), "billed");
    assert_eq!(exit, 0, "{}", answer.encode());
    let batches = items(at(&answer, "data.batches"));
    assert!(batches.len() > 20, "{}", batches.len());
    // Nobody billed them, so each settled one lost what it cost.
    let settled: Vec<_> = batches.iter().filter(|row| *at(row, "left_usd") != Json::Null).collect();
    assert!(!settled.is_empty() && settled.iter().all(|row| cents(at(row, "left_usd")) < 0));
}

#[test]
fn what_cannot_be_reckoned_is_refused() {
    let [loads, billing, costs] = BOOKS[1].1.map(fixture);
    let refusal = |answer: &Json| answer.get("refusal").map(Json::encode).unwrap_or_default();
    let compact = |name: &str| Json::parse(&read(name)).unwrap().encode();
    let real = |place: usize, name: &str| {
        let text = compact(BOOKS[1].1[place]).replacen("\"world\":\"Sim\"", "\"world\":\"Real\"", 1);
        file(name, &text)
    };
    for (name, [loads, billing, costs]) in [
        ("loads", [&real(0, "real-loads"), &billing, &costs]),
        ("bills", [&loads, &real(1, "real-bills"), &costs]),
        ("costs", [&loads, &billing, &real(2, "real-costs")]),
    ] {
        let (exit, answer) = margin(loads, billing, costs, "billed");
        assert_eq!(exit, 2, "{name}");
        assert!(refusal(&answer).contains("FCONC-REF-320"), "{name}: {}", answer.encode());
    }
    let bare = compact("recon/costs.json").replacen("\"usd\":\"155.00\"", "\"usd\":155", 1);
    let (exit, answer) = margin(&loads, &billing, &file("bare", &bare), "billed");
    assert!(exit == 3 && refusal(&answer).contains("FCONC-REF-175"), "{}", answer.encode());
    assert_eq!(margin(&loads, &billing, &billing, "billed").0, 8);
    assert_eq!(margin(&loads, &billing, Path::new("no/such/file.json"), "billed").0, 5);
    assert_eq!(margin(&loads, &billing, &costs, "hoped").0, 2);
    let [loads, billing] = [&loads, &billing].map(|path| path.to_str().unwrap());
    assert_eq!(fconc(&["recon", "margin", "--loads", loads, "--billing", billing]).0, 2);
}
