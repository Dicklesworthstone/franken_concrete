//! `fconc recon run` (plan §19.11, BD-041): against the answers of `tools/recon/leaks.py`, which is other code, and on a
//! whole simulated day of `fconc gym loads` whose bills are written here, first right and then with 20 mistakes.

use fconc_core::gaterec::json::Json;
use fconc_wire::decode::decode_envelope;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

/// In microseconds.
const MINUTE: i128 = 60_000_000;

fn fconc(args: &[&str]) -> (i32, Json, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    decode_envelope(&raw).unwrap();
    (output.status.code().unwrap(), Json::parse(&raw).unwrap(), raw)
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

fn number(value: &Json) -> i128 {
    text(value).parse().unwrap()
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures").join(name)
}

fn file(name: &str, content: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("recon-run-{name}.json"));
    std::fs::write(&path, content).unwrap();
    path
}

fn recon(loads: &Path, billing: &Path) -> (i32, Json) {
    let paths = [loads, billing].map(|path| path.to_str().unwrap());
    let (exit, answer, _) = fconc(&["recon", "run", "--loads", paths[0], "--billing", paths[1]]);
    (exit, answer)
}

/// Without the sentences, which the other program does not write.
fn plain(value: &Json) -> Json {
    match value {
        Json::Arr(values) => Json::Arr(values.iter().map(plain).collect()),
        Json::Obj(pairs) => {
            let kept = pairs.iter().filter(|(key, _)| key != "why");
            Json::Obj(kept.map(|(key, value)| (key.clone(), plain(value))).collect())
        }
        other => other.clone(),
    }
}

#[test]
fn another_program_comes_to_the_same_answers() {
    for (loads, billing, answer) in [
        ("tickets/morning.json", "recon/morning.json", "recon/morning_answer.json"),
        ("recon/drawn_loads.json", "recon/drawn_billing.json", "recon/drawn_answer.json"),
    ] {
        let (exit, mine) = recon(&fixture(loads), &fixture(billing));
        assert_eq!(exit, 0, "{}", mine.encode());
        let theirs = Json::parse(&std::fs::read_to_string(fixture(answer)).unwrap()).unwrap();
        for part in ["summary", "contracts", "plants", "items", "conceded", "unsettled"] {
            let (mine, theirs) = (plain(at(&mine, "data").get(part).unwrap()), theirs.get(part).unwrap());
            if let (Json::Arr(mine), Json::Arr(theirs)) = (&mine, theirs) {
                // One by one, so that a difference is easy to read.
                for (mine, theirs) in mine.iter().zip(theirs) {
                    assert_eq!(mine.encode(), theirs.encode(), "{billing} {part}");
                }
            }
            assert_eq!(mine.encode(), theirs.encode(), "{billing} {part}");
        }
    }
}

#[test]
fn the_morning_says_why_and_where_to_look() {
    let (_, answer) = recon(&fixture("tickets/morning.json"), &fixture("recon/morning.json"));
    let found = items(at(&answer, "data.items"));
    let why = |kind: &str, charge: &str| {
        let is = |item: &&Json| text(at(item, "kind")) == kind && *at(item, "charge") == Json::str(charge);
        text(at(found.iter().find(is).unwrap(), "why"))
    };
    assert_eq!(
        why("billed_short", "concrete"),
        "the site signed for 9 yd3 at $121.00 each; I-2 line 1 charges 9 x $118.00 = $1062.00"
    );
    assert_eq!(
        why("charge_missing", "waiting"),
        "it was unloaded 33 minutes after it arrived, and 30 are free; the rest costs $2.00 a minute; no line charges it"
    );
    assert_eq!(
        why("charge_missing", "after_hours"),
        "it arrived at 07:41 on a Saturday, outside of working hours; no line charges it"
    );
    assert_eq!(why("credit_without_cause", "haul"), "K-3 gives back $25.00 and does not say why");
    let whole = found.iter().find(|item| text(at(item, "kind")) == "ticket_not_billed").unwrap();
    assert_eq!(
        text(at(whole, "why")),
        "no invoice names the ticket, and at least this was due: after_hours $50.00, concrete $726.00, haul $25.00"
    );
}

#[test]
fn what_cannot_be_compared_is_refused() {
    let read = |name: &str| std::fs::read_to_string(fixture(name)).unwrap();
    let (loads, billing) = (fixture("tickets/morning.json"), fixture("recon/morning.json"));
    let bills = Json::parse(&read("recon/morning.json")).unwrap().encode();
    let story = Json::parse(&read("tickets/morning.json")).unwrap().encode();
    let real = |text: &str| text.replacen("\"world\":\"Sim\"", "\"world\":\"Real\"", 1);
    let code = |answer: &Json| answer.get("refusal").map(Json::encode).unwrap_or_default();
    for (name, loads, billing) in [
        ("real-bills", loads.clone(), file("real-bills", &real(&bills))),
        ("real-loads", file("real-loads", &real(&story)), billing.clone()),
    ] {
        let (exit, answer) = recon(&loads, &billing);
        assert_eq!(exit, 2, "{name}");
        assert!(code(&answer).contains("FCONC-REF-320"), "{name}: {}", answer.encode());
    }
    let bare = bills.replacen("\"usd\":\"972.00\"", "\"usd\":972", 1);
    let (exit, answer) = recon(&loads, &file("bare", &bare));
    assert!(exit == 3 && code(&answer).contains("FCONC-REF-175"), "{}", answer.encode());
    assert_eq!(recon(&loads, &loads).0, 8);
    assert_eq!(recon(&loads, Path::new("no/such/file.json")).0, 5);
    assert_eq!(fconc(&["recon", "run", "--loads", loads.to_str().unwrap()]).0, 2);
}

/// One delivered load of the simulated day.
struct Load {
    ticket: String,
    code: String,
    /// Thousandths of a cubic yard.
    yards: i128,
    /// Microseconds since midnight, and until it was empty.
    arrived: i128,
    stood: i128,
}

const PRICE: i128 = 121;
const HAUL: i128 = 25;

/// A contract over all orders of the day. A load costs $121 a cubic yard, $25 haul, $2 for each started minute that it
/// stood over the free ones, and $7.50 a cubic yard if it arrived late in the day.
struct Terms {
    midnight: i128,
    orders: BTreeSet<String>,
    codes: BTreeSet<String>,
    /// Minutes that are free, and the minute of the day from which on it is late.
    free: i128,
    late: i128,
}

impl Terms {
    /// The microseconds that a load stood over the free time.
    fn over(&self, load: &Load) -> i128 {
        (load.stood - self.free * MINUTE).max(0)
    }

    /// What a load costs, in cents.
    fn right(&self, load: &Load) -> BTreeMap<&'static str, i128> {
        let mut lines = BTreeMap::from([("concrete", load.yards * PRICE / 10), ("haul", HAUL * 100)]);
        if self.over(load) > 0 {
            lines.insert("waiting", (self.over(load) + MINUTE - 1) / MINUTE * 200);
        }
        if load.arrived >= self.late * MINUTE {
            lines.insert("after_hours", load.yards * 750 / 1000);
        }
        lines
    }
}

type Lines = Vec<(String, &'static str, i128)>;
type Credits = Vec<(String, &'static str, i128, &'static str)>;

fn document(terms: &Terms, lines: &Lines, credits: &Credits) -> String {
    let dollars = |cents: i128| format!("{}.{:02}", cents / 100, cents % 100);
    let orders = Json::Arr(terms.orders.iter().map(|order| Json::str(order)).collect()).encode();
    let price = |code: &String| {
        format!("{{\"mix_code\":{},\"from\":\"2026-01-01\",\"usd_per_yd3\":\"{PRICE}\"}}", Json::str(code).encode())
    };
    let (midnight, free) = (terms.midnight, terms.free);
    let late = format!("{:02}:{:02}", terms.late / 60, terms.late % 60);
    let line = |(ticket, charge, cents): &(String, &str, i128)| {
        let usd = dollars(*cents);
        format!(
            "{{\"ticket_id\":\"{ticket}\",\"charge\":\"{charge}\",\"quantity\":\"1\",\"usd_each\":\"{usd}\",\"usd\":\"{usd}\"}}"
        )
    };
    let credit = |(number, (ticket, charge, cents, cause)): (usize, &(String, &str, i128, &str))| {
        format!(
            "{{\"credit_id\":\"K-{number}\",\"ticket_id\":\"{ticket}\",\"charge\":\"{charge}\",\"usd\":\"{}\",\"cause\":{cause}}}",
            dollars(*cents)
        )
    };
    format!(
        "{{\"schema\":\"fconc.recon.billing.v1\",\"world\":\"Sim\",\
         \"clock\":[{{\"at_us\":\"{midnight}\",\"local\":\"2026-06-10T00:00\"}}],\
         \"contracts\":[{{\"contract_id\":\"C\",\"orders\":{orders},\"from\":\"2026-06-01\",\"until\":\"2026-07-01\",\
         \"prices\":[{}],\"short_load\":null,\
         \"waiting\":{{\"free_min\":\"{free}\",\"free_min_per_yd3\":\"0\",\"usd\":\"2\",\"per\":\"minute\"}},\
         \"winter\":null,\"after_hours\":{{\"after\":\"{late}\",\"before\":null,\"saturday\":false,\"sunday\":false,\
         \"usd\":\"7.50\",\"per\":\"yd3\"}},\"returned\":null,\"each_load\":[{{\"charge\":\"haul\",\"usd\":\"{HAUL}\"}}]}}],\
         \"invoices\":[{{\"invoice_id\":\"I\",\"lines\":[{}]}}],\"credits\":[{}]}}",
        terms.codes.iter().map(price).collect::<Vec<_>>().join(","),
        lines.iter().map(line).collect::<Vec<_>>().join(","),
        credits.iter().enumerate().map(credit).collect::<Vec<_>>().join(","),
    )
}

/// What GATE-RMX-RECON-01 asks of a tenant's records, asked here of a simulated day: nothing is flagged on a clean set
/// of bills, and of 20 planted leaks all are found, each on the right ticket with its amount and its evidence.
#[test]
fn twenty_leaks_planted_in_a_simulated_day_are_found_and_nothing_else() {
    let (exit, day, raw) = fconc(&["gym", "loads", "--seed", "3", "--slump-test", "yes", "--events", "yes"]);
    assert_eq!(exit, 0);
    let story = items(at(&day, "data.load_events.loads"));
    let mut loads = Vec::new();
    let mut orders = BTreeSet::new();
    for load in story {
        let events = items(at(load, "events"));
        let find = |name: &str| events.iter().find(|event| *at(event, "event") == Json::str(name));
        let order = text(at(find("Ordered").unwrap(), "order_id"));
        orders.insert(order.to_owned());
        if let (Some(arrived), Some(done)) = (find("Arrived"), find("Discharged")) {
            let (ticket, arrived) = (find("Ticketed").unwrap(), number(at(arrived, "at_us")));
            loads.push(Load {
                ticket: text(at(ticket, "ticket_id")).to_owned(),
                code: text(at(ticket, "mix_code")).to_owned(),
                yards: number(at(done, "quantity.thousandths")),
                arrived,
                stood: number(at(done, "at_us")) - arrived,
            });
        }
    }
    assert_eq!(loads.len(), 58);
    // The day's instants are taken as they are; its midnight is the start of a UTC day. Half of the loads stood longer
    // than what is free, and a third came late.
    let middle = |mut values: Vec<i128>, place: usize| {
        values.sort_unstable();
        values[place] / MINUTE
    };
    let midnight = loads.iter().map(|load| load.arrived).min().unwrap().div_euclid(1440 * MINUTE) * 1440 * MINUTE;
    loads.iter_mut().for_each(|load| load.arrived -= midnight);
    let terms = Terms {
        midnight,
        orders,
        codes: loads.iter().map(|load| load.code.clone()).collect(),
        free: middle(loads.iter().map(|load| load.stood).collect(), 29),
        late: middle(loads.iter().map(|load| load.arrived).collect(), 38),
    };
    let story = file("day", &raw);

    let lines = |but: &BTreeSet<usize>| -> Lines {
        let billed = loads.iter().enumerate().filter(|(place, _)| !but.contains(place));
        billed
            .flat_map(|(_, load)| {
                terms.right(load).into_iter().map(|(charge, cents)| (load.ticket.clone(), charge, cents))
            })
            .collect()
    };
    let clean = file("clean", &document(&terms, &lines(&BTreeSet::new()), &Vec::new()));
    let (exit, answer) = recon(&story, &clean);
    assert_eq!(exit, 0, "{}", answer.encode());
    assert!(items(at(&answer, "data.items")).is_empty(), "{}", at(&answer, "data.items").encode());
    assert!(items(at(&answer, "data.unsettled")).is_empty());
    assert_eq!(text(at(&answer, "data.summary.delivered")), "58");

    // Two tickets are forgotten; on 18 others one thing each is wrong.
    let forgotten = BTreeSet::from([5, 41]);
    let mut lines = lines(&forgotten);
    let mut credits: Credits = Vec::new();
    let mut planted: BTreeSet<(String, String, String, String)> = BTreeSet::new();
    let dollars = |cents: i128| format!("{}.{:02}", cents / 100, cents % 100);
    let mut plant = |load: &Load, kind: &str, charge: &str, cents: i128| {
        assert!(planted.insert((load.ticket.clone(), kind.to_owned(), charge.to_owned(), dollars(cents))));
    };
    for place in &forgotten {
        // The bills charge a started minute, and at least the full ones are due.
        let (load, sum) = (&loads[*place], terms.right(&loads[*place]).values().sum::<i128>());
        let started = if terms.over(load) % MINUTE > 0 { 200 } else { 0 };
        plant(load, "ticket_not_billed", "", sum - started);
    }
    let mut used = forgotten;
    let mut next = |has: &dyn Fn(&Load) -> bool| {
        let place = (0..loads.len()).find(|place| !used.contains(place) && has(&loads[*place])).expect("a load left");
        used.insert(place);
        &loads[place]
    };
    let drop_line = |lines: &mut Lines, load: &Load, charge: &str| {
        let before = lines.len();
        lines.retain(|line| line.0 != load.ticket || line.1 != charge);
        assert_eq!(lines.len() + 1, before);
    };
    let change = |lines: &mut Lines, load: &Load, charge: &str, cents: i128| {
        lines.iter_mut().find(|line| line.0 == load.ticket && line.1 == charge).unwrap().2 += cents;
    };
    for _ in 0..3 {
        let load = next(&|load| terms.over(load) >= MINUTE);
        drop_line(&mut lines, load, "waiting");
        plant(load, "charge_missing", "waiting", terms.over(load) / MINUTE * 200);
    }
    for _ in 0..3 {
        let load = next(&|load| load.arrived >= terms.late * MINUTE);
        drop_line(&mut lines, load, "after_hours");
        plant(load, "charge_missing", "after_hours", terms.right(load)["after_hours"]);
    }
    for _ in 0..2 {
        let load = next(&|_| true);
        drop_line(&mut lines, load, "haul");
        plant(load, "charge_missing", "haul", HAUL * 100);
    }
    for _ in 0..3 {
        // Last year's price: $3 less for each cubic yard.
        let load = next(&|_| true);
        change(&mut lines, load, "concrete", -(load.yards * 3 / 10));
        plant(load, "billed_short", "concrete", load.yards * 3 / 10);
    }
    for _ in 0..2 {
        // Half a cubic yard too much.
        let load = next(&|_| true);
        change(&mut lines, load, "concrete", 50 * PRICE);
        plant(load, "billed_over", "concrete", 50 * PRICE);
    }
    let twice = next(&|_| true);
    lines.push((twice.ticket.clone(), "haul", HAUL * 100));
    plant(twice, "billed_over", "haul", HAUL * 100);
    let calm = next(&|load| terms.over(load) == 0);
    lines.push((calm.ticket.clone(), "waiting", 1200));
    plant(calm, "not_due", "waiting", 1200);
    for (cause, kind) in [
        ("null", "credit_without_cause"),
        ("\"rejected\"", "credit_not_borne_out"),
        ("\"over_billed\"", "credit_not_borne_out"),
    ] {
        let load = next(&|_| true);
        credits.push((load.ticket.clone(), "concrete", 5000, cause));
        plant(load, kind, "concrete", 5000);
    }
    assert_eq!(planted.len(), 20);

    let (exit, answer) = recon(&story, &file("leaky", &document(&terms, &lines, &credits)));
    assert_eq!(exit, 0, "{}", answer.encode());
    let mut found = BTreeSet::new();
    for item in items(at(&answer, "data.items")) {
        let charge = if *at(item, "charge") == Json::Null { "" } else { text(at(item, "charge")) };
        let ticket = text(&items(at(item, "ticket_ids"))[0]);
        // Something to look at: an event, a line or a credit.
        let evidence = ["events", "invoice_lines", "credit_ids"].iter().any(|key| !items(at(item, key)).is_empty());
        assert!(evidence && !text(at(item, "why")).is_empty(), "{}", item.encode());
        let row = [ticket, text(at(item, "kind")), charge, text(at(item, "usd"))].map(str::to_owned);
        let [ticket, kind, charge, usd] = row;
        assert!(found.insert((ticket, kind, charge, usd)));
    }
    assert_eq!(found, planted);
}
