//! `fconc gym day` against `crates/fconc-world/reference/day.py`, which reads the same files with other code and plays
//! them with its own engine (plan §44.53, BD-140).

use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

const DAY: &str = include_str!("../../../fixtures/gym/day.json");

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/gym").join(name)
}

fn run(file: &Path, args: &[&str], exit: i32) -> Json {
    let out = Command::new(env!("CARGO_BIN_EXE_fconc"))
        .args(["gym", "day", "--input"])
        .arg(file)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(exit), "{file:?} {args:?}: {}", String::from_utf8_lossy(&out.stdout));
    Json::parse(std::str::from_utf8(&out.stdout).unwrap()).unwrap()
}

fn saved(case: &str, text: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("gym-day-{case}.json"));
    std::fs::write(&path, text).unwrap();
    path
}

/// The twin's lines, each cut into its words.
fn twin(late: bool, file: &Path, args: &[&str]) -> Vec<Vec<String>> {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../fconc-world/reference/day.py");
    let late: &[&str] = if late { &["late"] } else { &[] };
    let out = Command::new("python3").args(["-I", script]).args(late).arg("own").arg(file).args(args).output().unwrap();
    assert!(out.status.success(), "day.py {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).unwrap();
    text.lines().map(|line| line.split(' ').map(str::to_owned).collect()).collect()
}

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("no {key} in {}", value.encode())))
}

fn rows(value: &Json) -> &[Json] {
    let Json::Arr(rows) = value else { panic!("a list: {}", value.encode()) };
    rows
}

fn text(value: &Json) -> &str {
    let Json::Str(text) = value else { panic!("a text: {}", value.encode()) };
    text
}

/// A number of the twin as the answer shows it. The twin writes `-` for null.
fn shown(word: &str, how: &dyn Fn(i64) -> String) -> Json {
    if word == "-" { Json::Null } else { Json::Str(how(word.parse().unwrap())) }
}

fn minutes(seconds: i64) -> String {
    ((seconds + 30) / 60).to_string()
}

fn clock(seconds: i64) -> String {
    format!("{:02}:{:02}", seconds / 3600, seconds / 60 % 60)
}

fn plain(value: i64) -> String {
    value.to_string()
}

/// Tenths for each of so many days, halves upwards.
fn a_day(days: i64, unit: i64) -> impl Fn(i64) -> String {
    move |sum| {
        let tenths = (20 * sum + unit * days) / (2 * unit * days);
        format!("{}.{}", tenths / 10, tenths % 10)
    }
}

type Shown<'a> = (&'a [&'a str], &'a dyn Fn(i64) -> String);

/// The figures of all orders together, in the order of the twin's words.
fn whole_day_is_equal(ours: &Json, words: &[String], days: i64) {
    let (hours, yards) = (a_day(days, 3600), a_day(days, 2));
    let fields: [Shown; 10] = [
        (&["crews_wait_hours_a_day"], &hours),
        (&["crews_wait_minutes", "half_of_days"], &minutes),
        (&["crews_wait_minutes", "nine_in_ten_days"], &minutes),
        (&["days_gap_too_long"], &plain),
        (&["days_load_refused"], &plain),
        (&["days_not_all_poured"], &plain),
        (&["truck_hours_a_day"], &hours),
        (&["most_trucks_out"], &plain),
        (&["last_truck_home"], &clock),
        (&["yd3_not_poured_a_day"], &yards),
    ];
    assert_eq!(words.len(), fields.len(), "{words:?}");
    for ((path, how), word) in fields.iter().zip(words) {
        assert_eq!(at(ours, path), &shown(word, how), "{path:?}");
    }
}

/// Every figure of every order, for each dispatcher, with a stop, a late call and late sites.
#[test]
fn the_other_engine_tells_the_same_of_each_order() {
    let fields: [Shown; 9] = [
        (&["first_pour_late_minutes", "half_of_days"], &minutes),
        (&["first_pour_late_minutes", "nine_in_ten_days"], &minutes),
        (&["crew_waits_minutes", "half_of_days"], &minutes),
        (&["crew_waits_minutes", "nine_in_ten_days"], &minutes),
        (&["days_gap_too_long"], &plain),
        (&["days_load_refused"], &plain),
        (&["days_not_all_poured"], &plain),
        (&["ends", "half_of_days"], &clock),
        (&["ends", "nine_in_ten_days"], &clock),
    ];
    for (name, dispatcher, late) in [
        ("day.json", "punctual", false),
        ("day_stop.json", "punctual", true),
        ("day_stop.json", "rolling", false),
        ("day.json", "nearest", false),
    ] {
        let file = fixture(name);
        let sites = if late { "yes" } else { "no" };
        let answer = run(&file, &["--days", "30", "--dispatcher", dispatcher, "--late-sites", sites], 0);
        let lines = twin(late, &file, &["30", dispatcher]);
        let orders = rows(at(&answer, &["data", "orders"]));
        assert_eq!(lines.len(), orders.len() + 1);
        for (number, order) in orders.iter().enumerate() {
            assert_eq!(lines[number].len(), fields.len() + 1);
            for ((path, how), word) in fields.iter().zip(&lines[number][1..]) {
                let what = format!("{name}, {dispatcher}, {path:?} of {}", text(at(order, &["id"])));
                assert_eq!(at(order, path), &shown(word, how), "{what}");
            }
        }
        whole_day_is_equal(at(&answer, &["data", "day"]), &lines[orders.len()][1..], 30);
    }
}

/// The same trucks, plants and minutes for every load of the day on which everything takes its average.
#[test]
fn the_other_engine_keeps_the_same_timetable() {
    let file = fixture("day_stop.json");
    let answer = run(&file, &["--days", "10"], 0);
    let log = twin(false, &file, &["average", "punctual"]);
    let loadings = log.iter().filter(|event| event[1] == "loading");
    let table = rows(at(&answer, &["data", "timetable"]));
    let plants = ["north", "south"];
    let mut compared = 0;
    for (row, loading) in table.iter().zip(loadings) {
        let order = rows(at(&answer, &["data", "orders"]))[loading[3].parse::<usize>().unwrap()].clone();
        assert_eq!(at(row, &["order"]), at(&order, &["id"]));
        assert_eq!(text(at(row, &["load"])).parse::<u64>().unwrap(), loading[4].parse::<u64>().unwrap() + 1);
        assert_eq!(text(at(row, &["plant"])), plants[loading[5].parse::<usize>().unwrap()]);
        for (field, what) in [
            ("loads", "loading"),
            ("leaves", "left"),
            ("arrives", "arrived"),
            ("pours", "pouring"),
            ("poured", "poured"),
            ("back", "back"),
        ] {
            let mine = |event: &&Vec<String>| event[1] == what && event[3..5] == loading[3..5];
            let word = log.iter().find(mine).map_or("-", |event| event[0].as_str());
            assert_eq!(at(row, &[field]), &shown(word, &clock), "{field} of {}", row.encode());
            compared += 1;
        }
    }
    assert_eq!(compared, 6 * 65);
}

/// In the second file the only early truck is the first to go. The day begins when it would have come all the same.
#[test]
fn the_other_engine_finds_the_same_for_fewer_and_more_trucks() {
    let mut early = DAY.to_owned();
    for (from, to) in [
        (r#""north", "count": "4", "on_duty": "05:30""#, r#""north", "count": "1", "on_duty": "05:30""#),
        (r#""south", "count": "4", "on_duty": "05:30""#, r#""south", "count": "3", "on_duty": "06:32""#),
        (r#""north", "count": "4", "on_duty": "06:30""#, r#""north", "count": "3", "on_duty": "06:32""#),
        (r#""south", "count": "3", "on_duty": "06:30""#, r#""south", "count": "3", "on_duty": "06:32""#),
    ] {
        assert_eq!(early.matches(from).count(), 1, "{from}");
        early = early.replace(from, to);
    }
    for (file, dispatcher, days) in
        [(fixture("day.json"), "punctual", 12), (saved("one-early-truck", &early), "nearest", 20)]
    {
        let count = days.to_string();
        let args = ["--days", count.as_str(), "--fleets", "yes", "--dispatcher", dispatcher];
        let answer = run(&file, &args, 0);
        let lines = twin(false, &file, &["fleets", dispatcher, &count]);
        let fleets = rows(at(&answer, &["data", "fleets"]));
        assert_eq!((fleets.len(), lines.len()), (7, 7));
        for (fleet, line) in fleets.iter().zip(&lines) {
            assert_eq!(text(at(fleet, &["trucks"])), line[0]);
            let spread: i64 = rows(at(fleet, &["of_each_row"])).iter().map(|n| text(n).parse::<i64>().unwrap()).sum();
            assert_eq!(spread.to_string(), line[0]);
            whole_day_is_equal(fleet, &line[1..], days);
        }
        let of_the_early = text(&rows(at(&fleets[0], &["of_each_row"]))[0]);
        assert_eq!(of_the_early, if dispatcher == "nearest" { "0" } else { "3" });
        let waits: Vec<f64> =
            fleets.iter().map(|fleet| text(at(fleet, &["crews_wait_hours_a_day"])).parse().unwrap()).collect();
        assert!(waits[0] > 2.0 * waits[4], "with 60% of the trucks the crews wait: {waits:?}");
        // The day itself is the row with all of its trucks.
        for field in ["trucks", "truck_hours_a_day", "crews_wait_hours_a_day"] {
            assert_eq!(at(&fleets[4], &[field]), at(&answer, &["data", "day", field]));
        }
    }
}

/// One truck, one plant and one load, worked out by hand. The dispatcher wants the truck there 6 minutes early: 07:00
/// less 6, 20 of driving, 11 in the yard and 6 of loading is 06:17, and it looks every 5 minutes. 10 yd³ pour in
/// 960 × 20 / 17 = 1,129 seconds. The way back takes 1,391 seconds.
#[test]
fn one_load_by_hand() {
    let file = saved(
        "one",
        r#"{"schema": "fconc.gym.day.v1", "truck_holds_yd3": "10", "closes": "12:00", "plants": [{"id": "yard"}],
            "trucks": [{"plant": "yard", "count": "1", "on_duty": "05:30"}],
            "orders": [{"id": "wall", "start": "07:00", "yd3": "10", "begin_within_minutes": "90",
                        "drive_minutes": {"yard": "20"}}]}"#,
    );
    let answer = run(&file, &["--days", "10"], 0);
    let [row] = rows(at(&answer, &["data", "timetable"])) else { panic!("one load") };
    let times = ["loads", "leaves", "arrives", "pours", "poured", "back"].map(|field| text(at(row, &[field])));
    assert_eq!(times, ["06:20", "06:37", "06:57", "07:00", "07:18", "07:50"]);
    assert_eq!((text(at(row, &["truck"])), text(at(row, &["yd3"]))), ("yard 1", "10"));
    assert_eq!(at(&answer, &["data", "orders"]).encode().matches("\"days_gap_too_long\":null").count(), 1);
}

/// A plant that stands still for six hours is given up after two, and a site four hours away is planned for in time. Both
/// loads are worked out by hand: 11:00 less 6, 30, 11 and 6 minutes is 10:07, and 12:00 less 6, 240, 11 and 6 is 07:37.
#[test]
fn a_long_stop_and_a_long_drive_are_planned_for() {
    let stop = saved(
        "long-stop",
        r#"{"schema": "fconc.gym.day.v1", "truck_holds_yd3": "10", "closes": "18:00",
            "plants": [{"id": "near"}, {"id": "far"}],
            "trucks": [{"plant": "near", "count": "2", "on_duty": "05:30"},
                       {"plant": "far", "count": "2", "on_duty": "05:30"}],
            "orders": [{"id": "wall", "start": "11:00", "yd3": "10", "begin_within_minutes": "90",
                        "drive_minutes": {"near": "10", "far": "30"}}],
            "stops": [{"plant": "near", "from": "08:00", "to": "14:00"}]}"#,
    );
    let drive = saved(
        "long-drive",
        r#"{"schema": "fconc.gym.day.v1", "truck_holds_yd3": "10", "closes": "18:00", "plants": [{"id": "yard"}],
            "trucks": [{"plant": "yard", "count": "2", "on_duty": "05:30"}],
            "orders": [{"id": "dam", "start": "12:00", "yd3": "10", "begin_within_minutes": "400",
                        "drive_minutes": {"yard": "240"}}]}"#,
    );
    for dispatcher in ["punctual", "rolling"] {
        for (file, plant, loads, pours) in [(&stop, "far", "10:10", "11:00"), (&drive, "yard", "07:40", "12:00")] {
            let answer = run(file, &["--days", "10", "--dispatcher", dispatcher], 0);
            let [row] = rows(at(&answer, &["data", "timetable"])) else { panic!("one load") };
            let told = ["plant", "loads", "pours"].map(|field| text(at(row, &[field])));
            assert_eq!(told, [plant, loads, pours], "{dispatcher}");
        }
    }
}

/// All trucks stand at a plant that is too far, and none is driven to the near one. The crew waits from 08:00 until the
/// plants close at 18:00, and the answer says so instead of showing a day without waiting.
#[test]
fn a_crew_that_gets_nothing_waits_all_day() {
    let file = saved(
        "nothing",
        r#"{"schema": "fconc.gym.day.v1", "truck_holds_yd3": "10", "closes": "18:00",
            "plants": [{"id": "near"}, {"id": "far"}],
            "trucks": [{"plant": "far", "count": "3", "on_duty": "05:30"}],
            "orders": [{"id": "wall", "start": "08:00", "yd3": "30", "begin_within_minutes": "60",
                        "drive_minutes": {"near": "15", "far": "50"}}]}"#,
    );
    let answer = run(&file, &["--days", "10"], 0);
    let order = &rows(at(&answer, &["data", "orders"]))[0];
    assert_eq!(text(at(order, &["crew_waits_minutes", "half_of_days"])), "600");
    assert_eq!(text(at(order, &["days_not_all_poured"])), "10");
    let day = at(&answer, &["data", "day"]);
    assert_eq!(text(at(day, &["crews_wait_hours_a_day"])), "10.0");
    assert_eq!(text(at(day, &["yd3_not_poured_a_day"])), "30.0");
    for never in
        [at(order, &["ends", "half_of_days"]), at(order, &["with_mean_times", "ends"]), at(day, &["last_truck_home"])]
    {
        assert_eq!(never, &Json::Null);
    }
    assert!(rows(at(&answer, &["data", "timetable"])).is_empty());
}

/// The north plant is 38 minutes from the bridge deck, whose limit is 60 minutes from loading: with 17 minutes at the
/// plant it leaves 5, and 6 are wanted.
#[test]
fn a_plant_that_is_too_far_never_loads() {
    let answer = run(&fixture("day.json"), &["--days", "10"], 0);
    let deck = &rows(at(&answer, &["data", "orders"]))[2];
    assert_eq!(
        (text(at(deck, &["id"])), at(deck, &["plants_too_far"]).encode().as_str()),
        ("bridge deck", "[\"north\"]")
    );
    let loads: Vec<_> = rows(at(&answer, &["data", "timetable"]))
        .iter()
        .filter(|row| at(row, &["order"]) == at(deck, &["id"]))
        .map(|row| text(at(row, &["plant"])))
        .collect();
    assert_eq!(loads, ["south"; 9]);
}

#[test]
fn a_day_that_cannot_be_played_is_refused_by_name() {
    let changed = |case: &str, from: &str, to: &str| {
        assert!(DAY.contains(from), "{case}: the example has no {from}");
        saved(case, &DAY.replacen(from, to, 1))
    };
    for (case, from, to, exit, code, words) in [
        ("no-limit", r#""begin_within_minutes": "90", "#, "", 3, "FCONC-REF-102", "no limit is assumed"),
        (
            "too-far",
            r#""begin_within_minutes": "60""#,
            r#""begin_within_minutes": "40""#,
            3,
            "FCONC-REF-101",
            "No plant can reach \"bridge deck\" in time",
        ),
        ("twice", "driveway B", "driveway A", 3, "FCONC-REF-231", "orders has \"driveway A\" twice"),
        ("number", r#""yd3": "18""#, r#""yd3": 18"#, 3, "FCONC-REF-175", "must be an exact decimal string"),
        ("tenth", r#""yd3": "18""#, r#""yd3": "18.1""#, 2, "", "in steps of 0.5"),
        ("clock", r#""start": "07:30""#, r#""start": "7:30""#, 2, "", "must be a time like"),
        ("closed", r#""start": "14:00""#, r#""start": "20:00""#, 2, "", "when the plants are closed"),
        ("sign", r#""start": "07:30""#, r#""start": "+7:30""#, 2, "", "must be a time like"),
        (
            "plant",
            r#"{"plant": "north", "count": "4", "on_duty": "06:30"}"#,
            r#"{"plant": "east", "count": "4", "on_duty": "06:30"}"#,
            2,
            "",
            "is not one of the plants",
        ),
        ("way", r#", "south": "12""#, "", 2, "", "has no drive_minutes from \"south\""),
        ("field", r#""closes""#, r#""close""#, 2, "", "Unknown field day.close"),
    ] {
        let answer = run(&changed(case, from, to), &["--days", "10"], exit);
        if code.is_empty() {
            assert_eq!(at(&answer, &["refusal"]), &Json::Null, "{case}");
            assert!(text(at(&answer, &["data", "error"])).contains(words), "{case}: {}", answer.encode());
        } else {
            assert_eq!(text(at(&answer, &["refusal", "code"])), code, "{case}");
            assert!(text(at(&answer, &["refusal", "what"])).contains(words), "{case}: {}", answer.encode());
        }
    }
}
