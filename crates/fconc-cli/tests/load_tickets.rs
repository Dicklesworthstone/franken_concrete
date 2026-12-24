//! `fconc load tickets` (plan §9.5, BD-007) on an invented morning, and on whole simulated days of `fconc gym loads`.

use fconc_core::gaterec::json::Json;
use fconc_wire::decode::decode_envelope;
use fconc_wire::tickets::DeliveryTicket;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const MORNING: &str = include_str!("../../../fixtures/tickets/morning.json");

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

fn file(name: &str, content: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("load-tickets-{name}.json"));
    std::fs::write(&path, content).unwrap();
    path
}

fn tickets(path: &Path) -> (i32, Json) {
    let (exit, answer, _) = fconc(&["load", "tickets", "--input", path.to_str().unwrap()]);
    (exit, answer)
}

#[test]
fn a_morning_gives_its_tickets_and_says_which_were_late() {
    let (exit, answer) = tickets(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/tickets/morning.json"));
    assert_eq!(exit, 0);
    let summary: Vec<_> = [
        "loads",
        "tickets",
        "started_within_limit",
        "started_past_limit",
        "started_unchecked",
        "ended_within_limit",
        "ended_past_limit",
        "ended_unchecked",
        "rejected",
        "returned_ug",
        "given_to_another_order_ug",
    ]
    .map(|key| number(at(&answer, &format!("data.summary.{key}"))))
    .to_vec();
    let given_on = 13_854_524_442_090;
    let returned = given_on + 865_907_777_630 + 5_198_508_754_476;
    assert_eq!(summary, [7, 6, 4, 0, 0, 3, 1, 0, 1, returned, given_on]);
    let mixes = items(at(&answer, "data.mixes"));
    assert_eq!(mixes.len(), 2);
    assert_eq!(at(&mixes[0], "code"), at(&mixes[1], "code"));
    assert_ne!(at(&mixes[0], "mix_version_id"), at(&mixes[1], "mix_version_id"));
    let rows = items(at(&answer, "data.tickets"));
    for row in rows {
        let ticket = DeliveryTicket::decode_json(&at(row, "ticket").encode()).unwrap();
        assert_eq!(at(row, "digest"), &Json::Str(ticket.digest().to_hex()));
    }
    assert_eq!(at(&rows[3], "ticket.supersedes"), at(&rows[2], "digest"));
    // 94 minutes after water met cement, two sites and two tickets ago.
    let end = at(&rows[3], "at_discharge_end");
    assert_eq!(number(at(end, "age_us")), 94 * 60_000_000);
    assert_eq!(at(end, "within_limit"), &Json::Bool(false));
    assert_eq!(text(at(end, "refusal")), "FCONC-REF-102");
    let start = at(&rows[3], "at_discharge_start");
    assert_eq!(number(at(start, "remaining_us")), 14 * 60_000_000);
    assert_eq!(items(at(&answer, "data.without_ticket")).len(), 2);
}

#[test]
fn what_cannot_be_a_ticket_is_refused() {
    let compact = Json::parse(MORNING).unwrap().encode();
    for (name, old, new, exit, code) in [
        ("real", "\"world\":\"Sim\"", "\"world\":\"Real\"", 2, Some("FCONC-REF-320")),
        ("alias", "\"until_us\":\"1781355600000000\"", "\"until_us\":\"1781355600000001\"", 3, Some("FCONC-REF-230")),
        ("edition", "\"edition\":\"C94-21\"", "\"edition\":\"C94\"", 3, Some("FCONC-REF-102")),
        ("number", "\"rev\":\"1\"", "\"rev\":1", 3, Some("FCONC-REF-175")),
        ("form", "\"world\":\"Sim\"", "\"world\":\"Sim\",\"more\":null", 8, None),
        ("code", "\"mix_code\":\"4000-AE\"", "\"mix_code\":\"5000\"", 3, Some("FCONC-REF-229")),
    ] {
        assert!(compact.contains(old), "{old}");
        let (got, answer) = tickets(&file(name, &compact.replacen(old, new, 1)));
        assert_eq!(got, exit, "{name}: {}", answer.encode());
        if let Some(code) = code {
            assert!(at(&answer, "refusal").encode().contains(code), "{name}: {}", answer.encode());
        }
    }
    assert_eq!(tickets(Path::new("no/such/file.json")).0, 5);
}

/// The slump that a load had when the site first tested it, and what became of it.
type Row = (i128, Option<i128>, Option<String>);

/// Each day's loads and its tickets, both by the program: the ticket's times, water and slump are the load's.
#[test]
fn a_simulated_day_gives_one_ticket_for_every_load_and_the_same_ages() {
    let (mut watered, mut refused, mut returned) = (0, 0, 0);
    for (seed, options) in [
        ("3", &["--slump-test", "yes"][..]),
        ("8", &["--dispatcher", "nearest"]),
        ("11", &["--orders", "us", "--late-sites", "yes", "--slump-test", "yes"]),
    ] {
        let words = [&["gym", "loads", "--seed", seed][..], options].concat();
        let (exit, plain, _) = fconc(&words);
        assert_eq!(exit, 0);
        let (exit, day, raw) = fconc(&[&words[..], &["--events", "yes"]].concat());
        assert_eq!(exit, 0);
        assert!(plain.get("data").unwrap().get("load_events").is_none());
        for (key, value) in match at(&plain, "data") {
            Json::Obj(pairs) => pairs,
            _ => unreachable!(),
        } {
            assert_eq!(value, at(&day, "data").get(key).unwrap(), "{key} stays as it was");
        }
        let saved = tickets(&file(&format!("day-{seed}"), &raw));
        assert_eq!(saved.0, 0, "{}", saved.1.encode());
        let events = tickets(&file(&format!("events-{seed}"), &at(&day, "data.load_events").encode()));
        for key in ["summary", "mixes", "tickets", "without_ticket"] {
            assert_eq!(at(&saved.1, "data").get(key), at(&events.1, "data").get(key));
        }

        let loads = items(at(&day, "data.loads"));
        let rows = items(at(&saved.1, "data.tickets"));
        assert!(items(at(&saved.1, "data.without_ticket")).is_empty());
        assert_eq!(rows.len(), loads.len());
        // From a load's readings: [second, event, seconds since batching began, turns, slump, ...].
        let of_load = |load: &Json| -> Row {
            let readings = items(at(load, "readings"));
            let find = |name: &str| readings.iter().find(|reading| items(reading)[1] == Json::str(name));
            let end = find("pouring").map(|reading| number(&items(reading)[2]));
            let gone = find("refused").map(|_| "refused".to_owned());
            (number(at(load, "water_added")), end, gone)
        };
        let of_ticket = |row: &Json| -> Row {
            let water =
                items(at(row, "ticket.water_added")).iter().map(|each| number(at(each, "mass_ug"))).sum::<i128>();
            let start = at(row, "at_discharge_start");
            let age = (*start != Json::Null).then(|| number(at(start, "age_us")) / 1_000_000);
            let gone = (*at(row, "ticket.returned") != Json::Null).then(|| "refused".to_owned());
            // Thousandths of a pound, to the nearest.
            ((water * 1000 + 226_796_185) / 453_592_370, age, gone)
        };
        let count = |rows: Vec<Row>| {
            let mut all: BTreeMap<Row, usize> = BTreeMap::new();
            for row in rows {
                *all.entry(row).or_insert(0) += 1;
            }
            all
        };
        let (left, right) = (count(loads.iter().map(of_load).collect()), count(rows.iter().map(of_ticket).collect()));
        assert_eq!(left, right, "seed {seed}");
        watered += left.keys().filter(|row| row.0 > 0).count();
        returned += left.keys().filter(|row| row.2.is_some()).count();
        refused += number(at(&saved.1, "data.summary.rejected"));
        for key in ["started_past_limit", "started_unchecked", "ended_unchecked"] {
            assert_eq!(number(at(&saved.1, &format!("data.summary.{key}"))), 0, "seed {seed}: {key}");
        }
        for row in rows {
            // The dispatchers never let a load be poured more than 90 minutes after batching began.
            assert_ne!(at(row, "at_discharge_start").get("within_limit"), Some(&Json::Bool(false)));
        }
    }
    assert!(watered > 0 && refused > 0 && returned > 0, "{watered} {refused} {returned}");
}
