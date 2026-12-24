//! Days on real ground (plan §44.28, BD-115): `reference/day.py` plays them to the same log, sites follow the new
//! homes, and a table with a gap is refused. `tests/rules.rs` holds the same days to every rule of the engine.

use fconc_core::gaterec::json::Json;
use fconc_world::day::{Day, Point};
use fconc_world::ground::Ground;
use fconc_world::play::Event;
use fconc_world::policy::{Dispatcher, Nearest, Punctual, Rolling, play};
use fconc_world::score::score;
use std::collections::BTreeMap;
use std::process::Command;

const TABLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../archive/twin/ground.json");

fn table() -> Json {
    Json::parse(&std::fs::read_to_string(TABLE).expect("the ground is in the repository")).expect("it is JSON")
}

fn ground() -> Ground {
    Ground::read(&table()).expect("it has plants, homes and roads")
}

/// The reference's log of one day and its line of money.
fn reference(seed: u64, dispatcher: &str) -> String {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/reference/day.py");
    let args = ["-I", script, "on", TABLE, "play", &seed.to_string(), dispatcher];
    let out = Command::new("python3").args(args).output().expect("python3 runs");
    assert!(out.status.success(), "day.py failed:\n{}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).expect("day.py prints text")
}

fn equal(seed: u64, name: &str, dispatcher: &mut dyn Dispatcher) {
    let game = play(Day::on(&ground(), seed), dispatcher).expect("both dispatchers keep the rules");
    let expected = reference(seed, name);
    let mut lines = expected.lines();
    for event in game.log() {
        assert_eq!(Some(event.to_string().as_str()), lines.next(), "{name}, day {seed}");
    }
    let last = lines.next().expect("the reference ends with the money");
    let cents = score(game.day(), game.log()).total();
    let dollars: f64 = last.split_whitespace().rev().nth(1).and_then(|text| text.parse().ok()).expect("dollars");
    assert_eq!((dollars * 100.0).round() as i64, cents, "{name}, day {seed}: {last}");
}

#[test]
fn nearest_plays_as_the_reference_does() {
    for seed in 1..9 {
        equal(seed, "nearest", &mut Nearest);
    }
}

#[test]
fn rolling_plays_as_the_reference_does() {
    equal(1, "rolling", &mut Rolling::default());
}

#[test]
fn punctual_plays_as_the_reference_does() {
    equal(1, "punctual", &mut Punctual::default());
}

/// As many trucks and orders for each plant as in the toy, and every road is one of the table's.
#[test]
fn a_day_has_the_real_plants_and_roads() {
    let ground = ground();
    let day = Day::on(&ground, 3);
    assert_eq!((day.plants.len(), day.trucks.len()), (7, 81));
    assert!((23..=39).contains(&day.orders.len()));
    let plants: Vec<_> = day.trucks.iter().map(|truck| truck.plant).collect();
    assert!((0..7).all(|plant| (11..=12).contains(&plants.iter().filter(|at| **at == plant).count())));
    let Json::Arr(homes) = table().get("homes").expect("homes").clone() else { panic!("a list") };
    let roads: BTreeMap<Point, Vec<i64>> = homes
        .iter()
        .map(|home| {
            let Json::Arr(row) = home else { panic!("a row") };
            let Json::Arr(roads) = &row[4] else { panic!("roads") };
            (Point { x: whole(&row[0]), y: whole(&row[1]) }, roads.iter().map(whole).collect())
        })
        .collect();
    for order in &day.orders {
        let found: Vec<i64> = day.plants.iter().map(|plant| plant.road(order.site)).collect();
        assert_eq!(found, roads[&order.site]);
    }
}

fn whole(value: &Json) -> i64 {
    let Json::Int(value) = value else { panic!("a whole number") };
    i64::try_from(*value).expect("small")
}

/// Of the sites of 2,000 days, as many lie west of the middle as new homes do, within 4 standard errors. So for south.
#[test]
fn sites_follow_the_new_homes() {
    let ground = ground();
    let sites: Vec<Point> =
        (0..2_000).flat_map(|seed| Day::on(&ground, seed).orders.into_iter().map(|order| order.site)).collect();
    let Json::Arr(homes) = table().get("homes").expect("homes").clone() else { panic!("a list") };
    let n = sites.len() as f64;
    for axis in [0, 1] {
        let new: i64 = homes
            .iter()
            .map(|home| if let Json::Arr(row) = home { (whole(&row[axis]), whole(&row[2])) } else { panic!("a row") })
            .filter(|(at, _)| *at < 0)
            .map(|(_, new)| new)
            .sum();
        let share = new as f64 / ground.new_homes() as f64;
        let found = sites.iter().filter(|site| [site.x, site.y][axis] < 0).count() as f64 / n;
        let error = (share * (1.0 - share) / n).sqrt();
        assert!((found - share).abs() < 4.0 * error, "{found} of the sites for {share} of the new homes");
    }
}

/// Both dispatchers' logs are of the same day: what arrives is theirs, what is ordered is not.
#[test]
fn the_toy_day_is_another_day() {
    let logs = |day: Day| -> Vec<Event> { play(day, &mut Nearest).expect("keeps the rules").log().to_vec() };
    assert_ne!(logs(Day::on(&ground(), 1)), logs(Day::new(1)));
}

#[test]
fn a_table_with_a_gap_is_refused() {
    let read = |text: &str| Ground::read(&Json::parse(text).expect("JSON"));
    let good = r#"{"plants":[{"at":[0,0]},{"at":[5,5]}],"homes":[[1,2,10,"a",[3,4]],[2,2,1,"b",[5,6]]]}"#;
    assert_eq!(read(good).expect("a small ground").new_homes(), 11);
    for (from, to) in [
        (r#"{"at":[0,0]},"#, ""),                 // two roads for one plant
        ("[3,4]", "[3]"),                         // a plant without a road
        ("[3,4]", "[3,-4]"),                      // a road below zero
        ("[2,2,1", "[1,2,1"),                     // two homes in one spot
        ("1,2,10", "1,2,0"),                      // a row without a new home
        ("1,2,10", "1,2,9999999999"),             // more homes than a draw can choose from
        (r#""homes""#, r#""houses""#),            // no homes
        (r#"{"at":[0,0]}"#, r#"{"at":[0,0,0]}"#), // a point in space
    ] {
        let bad = good.replacen(from, to, 1);
        assert_ne!(bad, good);
        assert_eq!(read(&bad), None, "{bad}");
    }
    assert_eq!(read(r#"{"plants":[],"homes":[]}"#), None);
}
