//! `forecast calibration` against its Python reference, on made-up forecasts and on the real replay.

use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

const REFERENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../fconc-ledger/reference/calibration.py");
const REPLAY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../archive/forecasts/replays/rl-con-08.json");

/// A folder of its own for each test.
struct Folder(PathBuf);

impl Folder {
    fn new(test: &str) -> Self {
        let path = std::env::temp_dir().join(format!("fconc-calibration-{}-{test}", std::process::id()));
        std::fs::create_dir(&path).expect("a new folder");
        Self(path)
    }

    fn file(&self, name: &str, value: &Json) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, value.encode()).expect("a file can be written");
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("no {key} in {}", value.encode())))
}

fn fconc(path: &Path, exit: i32) -> Json {
    let out = Command::new(env!("CARGO_BIN_EXE_fconc"))
        .args(["forecast", "calibration", "--input"])
        .arg(path)
        .output()
        .expect("fconc runs");
    let text = String::from_utf8(out.stdout).expect("text");
    assert_eq!(out.status.code(), Some(exit), "{}: {text}", path.display());
    Json::parse(text.trim()).expect("JSON")
}

fn reference(paths: &[PathBuf]) -> Vec<Json> {
    let out = Command::new("python3").args(["-I", REFERENCE]).args(paths).output().expect("python3 runs");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).expect("text");
    text.lines().map(|line| Json::parse(line).expect("JSON")).collect()
}

/// A whole number of the reference as the command prints a fraction with so many digits.
fn decimal(value: &Json, digits: usize) -> Json {
    let Json::Int(value) = value else { panic!("not a number: {}", value.encode()) };
    let whole = 10_i128.pow(digits as u32);
    let text = format!("{}.{:0digits$}", value / whole, value % whole);
    Json::str(text.trim_end_matches('0').trim_end_matches('.'))
}

fn same_row(ours: &Json, theirs: &Json, about: &str) {
    for (name, other) in [("periods", "periods"), ("open_periods", "open"), ("outcomes", "outcomes"), ("held", "held")]
    {
        assert_eq!(at(ours, &[name]), &decimal(at(theirs, &[other]), 0), "{about}: {name}");
    }
    for name in ["verdict", "method"] {
        assert_eq!(at(ours, &[name]), at(theirs, &[name]), "{about}: {name}");
    }
    let once = at(theirs, &["method"]) == &Json::str("ClopperPearson");
    let holds = if once { "OnePlannedReading" } else { "EveryReading" };
    assert_eq!(at(ours, &["holds_for"]), &Json::str(holds), "{about}");
    let Json::Arr(ends) = at(theirs, &["interval"]) else { panic!("{about}: no interval") };
    let ends = ends.iter().map(|end| decimal(end, 6)).collect();
    assert_eq!(at(ours, &["interval"]), &Json::Arr(ends), "{about}: interval");
}

/// Every number of a report, and the period that set off its alarm.
fn same(document: &Json, answer: &Json, theirs: &Json, about: &str) {
    let ours = at(answer, &["data"]);
    assert_eq!(at(ours, &["verdict"]), at(theirs, &["verdict"]), "{about}");
    assert_eq!(at(ours, &["independent_periods"]), at(document, &["independent_periods"]), "{about}");
    same_row(at(ours, &["whole"]), at(theirs, &["whole"]), about);
    let (Json::Arr(strata), Json::Arr(others)) = (at(ours, &["strata"]), at(theirs, &["strata"])) else {
        panic!("{about}: no strata")
    };
    assert_eq!(strata.len(), others.len(), "{about}");
    for (row, other) in strata.iter().zip(others) {
        assert_eq!(at(row, &["name"]), at(other, &["name"]), "{about}");
        same_row(row, other, about);
    }
    let Some(other) = theirs.get("monitor") else {
        assert_eq!(at(ours, &["monitor"]), &Json::Null, "{about}");
        return;
    };
    let row = at(ours, &["monitor"]);
    for (name, field) in [("false_alarm_budget", "budget"), ("stake", "stake"), ("highest_stake", "highest")] {
        assert_eq!(at(row, &[name]), &decimal(at(other, &[field]), 12), "{about}: {name}");
    }
    assert_eq!(at(row, &["periods"]), &decimal(at(other, &["periods"]), 0), "{about}");
    let Json::Arr(periods) = at(document, &["periods"]) else { panic!("{about}: no periods") };
    let first = match at(other, &["fired"]) {
        Json::Int(number) => at(&periods[usize::try_from(*number).expect("a place")], &["issued_us"]).clone(),
        _ => Json::Null,
    };
    assert_eq!(at(row, &["alarm"]), &Json::Bool(first != Json::Null), "{about}");
    assert_eq!(at(row, &["alarm_at_issued_us"]), &first, "{about}");
}

/// Splitmix64.
struct Dice(u64);

impl Dice {
    /// From 0 to `below` − 1.
    fn roll(&mut self, below: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % below
    }
}

fn number(value: u64) -> Json {
    Json::str(&value.to_string())
}

/// The key of a document without strata.
const ALL: &[&str] = &["all"];

/// Made-up forecasts: with or without strata, a monitor, late outcomes and missing ones, single outcomes or many.
fn made_up(seed: u64) -> Json {
    let mut dice = Dice(seed);
    let names = &["mild", "hot", "cold", "wet"][..dice.roll(5) as usize];
    let strata = names
        .iter()
        .map(|name| Json::obj(vec![("name", Json::str(name)), ("least_periods", number(dice.roll(30)))]))
        .collect();
    let (single, late) = (dice.roll(3) == 0, dice.roll(2) == 0);
    let truth = [800, 780, 600, 950][dice.roll(4) as usize];
    let count = dice.roll(if single { 60 } else { 120 });
    let periods = (0..count)
        .map(|n| {
            let mut cells = Vec::new();
            for name in if names.is_empty() { ALL } else { names } {
                if names.len() < 2 || cells.is_empty() || dice.roll(3) == 0 {
                    let of = if single && names.len() < 2 { 1 } else { 1 + dice.roll(40) };
                    let together = dice.roll(2) == 0;
                    let fate = dice.roll(1_000) < truth;
                    let held = (0..of).filter(|_| if together { fate } else { dice.roll(1_000) < truth }).count();
                    cells.push((*name, Json::Arr(vec![number(held as u64), number(of)])));
                }
            }
            let known = if !late {
                number(100 * n + 100)
            } else if dice.roll(100) == 0 {
                Json::Null
            } else {
                number(100 * n + 1 + dice.roll(900))
            };
            Json::obj(vec![("issued_us", number(100 * n)), ("resolved_us", known), ("held", Json::obj(cells))])
        })
        .collect();
    let monitor = Json::obj(vec![
        ("filtration", Json::str("the periods before")),
        ("increments", Json::str("the share held")),
        ("budget", Json::str(["0.01", "0.05", "0.2"][dice.roll(3) as usize])),
        ("instance", number(1 + dice.roll(4))),
        ("restart", Json::str("the next instance")),
    ]);
    Json::obj(vec![
        ("schema", Json::str("FMT-CALIBRATION-IN-1")),
        ("subject", Json::str("made up")),
        ("level", Json::str("0.8")),
        ("confidence", Json::str(["0.9", "0.95", "0.654321"][dice.roll(3) as usize])),
        ("claim", Json::Null),
        ("independent_periods", Json::Bool(late)),
        ("least_periods", number(dice.roll(40))),
        ("strata", Json::Arr(strata)),
        ("monitor", if dice.roll(4) == 0 { Json::Null } else { monitor }),
        ("periods", Json::Arr(periods)),
    ])
}

#[test]
fn eighty_made_up_reports_equal_the_references() {
    let folder = Folder::new("made-up");
    let documents: Vec<Json> = (0..80).map(made_up).collect();
    let paths: Vec<PathBuf> =
        documents.iter().enumerate().map(|(n, document)| folder.file(&format!("{n}.json"), document)).collect();
    let theirs = reference(&paths);
    assert_eq!(theirs.len(), documents.len());
    let mut seen = std::collections::BTreeSet::new();
    for (n, ((document, path), other)) in documents.iter().zip(&paths).zip(&theirs).enumerate() {
        same(document, &fconc(path, 0), other, &format!("document {n}"));
        seen.insert(at(other, &["verdict"]).encode());
        seen.insert(at(other, &["whole", "method"]).encode());
        seen.insert(other.get("monitor").map_or("no monitor".into(), |row| {
            if at(row, &["fired"]) == &Json::Null { "quiet".into() } else { "alarm".into() }
        }));
    }
    assert_eq!(seen.len(), 8, "every verdict, both methods, and monitors with and without an alarm: {seen:?}");
}

#[test]
fn the_mill_hours_rule_holds_less_than_it_promises() {
    let path = PathBuf::from(REPLAY);
    let document = Json::parse(&std::fs::read_to_string(&path).expect("the replay is committed")).expect("JSON");
    let answer = fconc(&path, 0);
    same(&document, &answer, &reference(&[path])[0], "the real replay");
    let data = at(&answer, &["data"]);
    assert_eq!(at(data, &["verdict"]), &Json::str("Miscalibrated"));
    assert_eq!(at(data, &["whole", "interval"]), &Json::Arr(vec![Json::str("0.6944"), Json::str("0.7827")]));
    assert_eq!(at(data, &["skill_count"]), &Json::str("0"));
}

/// The rule of the two USGS lanes on every report since 2005, as USGS issued them.
#[test]
fn the_cement_shipment_ranges_hold_less_than_they_promise() {
    let folder = Path::new(REPLAY).parent().expect("a folder");
    let paths = ["rl-con-01.json", "rl-con-02.json"].map(|name| folder.join(name));
    for (path, other) in paths.iter().zip(reference(&paths)) {
        let document = Json::parse(&std::fs::read_to_string(path).expect("the replay is committed")).expect("JSON");
        let answer = fconc(path, 0);
        same(&document, &answer, &other, &path.display().to_string());
        assert_eq!(at(&answer, &["data", "verdict"]), &Json::str("Miscalibrated"), "{}", path.display());
    }
}

#[test]
fn a_document_that_promises_too_much_is_refused() {
    let folder = Folder::new("refused");
    let good = Json::parse(&std::fs::read_to_string(REPLAY).expect("the replay is committed")).expect("JSON");
    let with = |name: &str, value: Json| {
        let Json::Obj(mut fields) = good.clone() else { panic!("not an object") };
        fields.iter_mut().find(|(key, _)| key == name).expect("a field of the document").1 = value;
        Json::Obj(fields)
    };
    let monitor = Json::obj(vec![("filtration", Json::str("the quarters before")), ("budget", Json::str("0.01"))]);
    let period = |issued: u64, resolved: u64| {
        let held = Json::obj(vec![("all", Json::Arr(vec![number(1), number(2)]))]);
        Json::obj(vec![("issued_us", number(issued)), ("resolved_us", number(resolved)), ("held", held)])
    };
    for (name, document, code) in [
        ("claim", with("claim", Json::str("Calibrated")), 247),
        ("monitor", with("monitor", monitor), 248),
        ("overlap", with("periods", Json::Arr(vec![period(1, 20), period(10, 30)])), 217),
        ("float", with("least_periods", Json::Int(20)), 175),
    ] {
        let answer = fconc(&folder.file(name, &document), 3);
        assert_eq!(at(&answer, &["refusal", "code"]), &Json::str(&format!("FCONC-REF-{code}")), "{name}");
    }
    for (name, document) in [
        ("level", with("level", Json::str("0.1234567"))),
        ("order", with("periods", Json::Arr(vec![period(10, 11), period(1, 2)]))),
        (
            "stratum",
            with(
                "strata",
                Json::Arr(vec![Json::obj(vec![("name", Json::str("winter")), ("least_periods", number(1))])]),
            ),
        ),
    ] {
        fconc(&folder.file(name, &document), 2);
    }
    let honest = with("claim", Json::str("Miscalibrated"));
    fconc(&folder.file("honest", &honest), 0);
}
