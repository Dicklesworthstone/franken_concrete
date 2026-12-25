//! `forecast calibration` against its Python reference, on made-up forecasts and on the real replays.

use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

const REFERENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../fconc-ledger/reference/calibration.py");
const REPLAYS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../archive/forecasts/replays");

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

fn rows<'a>(value: &'a Json, path: &[&str]) -> &'a [Json] {
    let Json::Arr(rows) = at(value, path) else { panic!("{path:?} is no list") };
    rows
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

fn read(path: &Path) -> Json {
    Json::parse(&std::fs::read_to_string(path).expect("the file is there")).expect("JSON")
}

/// A whole number of the reference as the command prints a fraction with so many digits. Null stays null.
fn decimal(value: &Json, digits: usize) -> Json {
    let value = match value {
        Json::Int(value) => *value,
        Json::Null => return Json::Null,
        other => panic!("not a number: {}", other.encode()),
    };
    let (whole, sign) = (10_i128.pow(digits as u32), if value < 0 { "-" } else { "" });
    let text = format!("{sign}{}.{:0digits$}", value.abs() / whole, value.abs() % whole);
    Json::str(text.trim_end_matches('0').trim_end_matches('.'))
}

fn same_part(ours: &Json, theirs: &Json, about: &str) {
    for name in ["verdict", "fault"] {
        assert_eq!(at(ours, &[name]), at(theirs, &[name]), "{about}: {name}");
    }
    let ends = match at(theirs, &["interval"]) {
        Json::Arr(ends) => Json::Arr(ends.iter().map(|end| decimal(end, 6)).collect()),
        none => none.clone(),
    };
    assert_eq!(at(ours, &["interval"]), &ends, "{about}: interval");
}

fn same_row(ours: &Json, theirs: &Json, about: &str) {
    for (name, other) in [("periods", "periods"), ("open_periods", "open"), ("outcomes", "outcomes")] {
        assert_eq!(at(ours, &[name]), &decimal(at(theirs, &[other]), 0), "{about}: {name}");
    }
    for name in ["verdict", "method"] {
        assert_eq!(at(ours, &[name]), at(theirs, &[name]), "{about}: {name}");
    }
    let once = at(theirs, &["method"]) == &Json::str("ClopperPearson");
    let holds = if once { "OnePlannedReading" } else { "EveryReading" };
    assert_eq!(at(ours, &["holds_for"]), &Json::str(holds), "{about}");
    same_part(at(ours, &["range"]), at(theirs, &["range"]), &format!("{about}: range"));
    assert_eq!(at(ours, &["range", "held"]), &decimal(at(theirs, &["range", "held"]), 0), "{about}: held");
    let (lines, others) = (rows(ours, &["quantiles"]), rows(theirs, &["quantiles"]));
    assert_eq!(lines.len(), others.len(), "{about}");
    for (line, other) in lines.iter().zip(others) {
        let about = format!("{about}: quantile {}", at(line, &["level"]).encode());
        assert_eq!(at(line, &["level"]), &decimal(at(other, &["level"]), 6), "{about}");
        same_part(line, other, &about);
        for name in ["under", "up_to"] {
            assert_eq!(at(line, &[name]), &decimal(at(other, &[name]), 0), "{about}: {name}");
        }
    }
    let (score, other) = (at(ours, &["score"]), at(theirs, &["score"]));
    if other == &Json::Null {
        assert_eq!(score, &Json::Null, "{about}: score");
        return;
    }
    for (name, field) in [
        ("mean_width", "width"),
        ("mean_loss", "loss"),
        ("baseline_mean_loss", "baseline_loss"),
        ("difference", "difference"),
        ("standard_error", "standard_error"),
    ] {
        assert_eq!(at(score, &[name]), &decimal(at(other, &[field]), 12), "{about}: {name}");
    }
}

/// Every number of a report, and the period that set off each alarm.
fn same(document: &Json, answer: &Json, theirs: &Json, about: &str) {
    let ours = at(answer, &["data"]);
    assert_eq!(at(ours, &["verdict"]), at(theirs, &["verdict"]), "{about}");
    for name in ["independent_periods", "baseline"] {
        assert_eq!(at(ours, &[name]), at(document, &[name]), "{about}: {name}");
    }
    same_row(at(ours, &["whole"]), at(theirs, &["whole"]), about);
    let (strata, others) = (rows(ours, &["strata"]), rows(theirs, &["strata"]));
    assert_eq!(strata.len(), others.len(), "{about}");
    for (row, other) in strata.iter().zip(others) {
        assert_eq!(at(row, &["name"]), at(other, &["name"]), "{about}");
        same_row(row, other, about);
    }
    if at(theirs, &["support"]) == &Json::Null {
        assert_eq!(at(ours, &["support"]), &Json::Null, "{about}");
    } else {
        for (name, digits) in [("asked", 0), ("forecast", 0), ("share", 6)] {
            let other = decimal(at(theirs, &["support", name]), digits);
            assert_eq!(at(ours, &["support", name]), &other, "{about}: {name}");
        }
    }
    let (alarms, others) = (rows(ours, &["monitors"]), rows(theirs, &["monitors"]));
    let specs = rows(document, &["monitors"]);
    assert_eq!([alarms.len(), others.len()], [specs.len(); 2], "{about}");
    for ((row, other), spec) in alarms.iter().zip(others).zip(specs) {
        assert_eq!(at(row, &["watches"]), at(spec, &["watches"]), "{about}");
        for (name, field) in [("false_alarm_budget", "budget"), ("stake", "stake"), ("highest_stake", "highest")] {
            assert_eq!(at(row, &[name]), &decimal(at(other, &[field]), 12), "{about}: {name}");
        }
        assert_eq!(at(row, &["periods"]), &decimal(at(other, &["periods"]), 0), "{about}");
        let first = match at(other, &["fired"]) {
            Json::Int(number) => {
                at(&rows(document, &["periods"])[usize::try_from(*number).expect("a place")], &["issued_us"]).clone()
            }
            _ => Json::Null,
        };
        assert_eq!(at(row, &["alarm"]), &Json::Bool(first != Json::Null), "{about}");
        assert_eq!(at(row, &["alarm_at_issued_us"]), &first, "{about}");
    }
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
/// The promised levels in thousandths: a range alone, three quantiles, or five with a second range inside.
const LEVELS: [&[u64]; 3] = [&[], &[100, 500, 900], &[50, 250, 400, 750, 950]];

/// Where an outcome falls, in thousandths of the forecast's distribution: as promised, too high, too low, too near the
/// middle or too far from it.
fn leaning(place: u64, lean: u64) -> u64 {
    match lean {
        0 => place,
        1 => (place + 150).min(999),
        2 => place.saturating_sub(150),
        3 => 200 + place * 3 / 5,
        _ => (place * 3 / 2).saturating_sub(250).min(999),
    }
}

/// `of` outcomes against `levels`. `together`, all fall in one place.
fn made_up_cell(dice: &mut Dice, levels: &[u64], of: u64, lean: u64, scored: bool) -> Json {
    let together = dice.roll(2) == 0;
    let steps = dice.roll(3) == 0; // outcomes may hit a quantile
    let mut place = dice.roll(1_000);
    let places: Vec<u64> = (0..of)
        .map(|_| {
            place = if together { place } else { dice.roll(1_000) };
            leaning(place, lean)
        })
        .collect();
    let counts = |limit: &dyn Fn(u64) -> u64| {
        Json::Arr(
            levels.iter().map(|level| number(places.iter().filter(|at| **at < limit(*level)).count() as u64)).collect(),
        )
    };
    let mut fields = vec![("of", number(of))];
    if levels.is_empty() {
        fields.push(("held", number(places.iter().filter(|at| **at < 800).count() as u64)));
    } else {
        fields.push(("under", counts(&|level| if steps { level - 40 } else { level })));
        fields.push(("up_to", counts(&|level| level)));
    }
    if scored {
        for name in ["width", "loss", "baseline_loss"] {
            fields.push((name, Json::str(&format!("{}.{:06}", dice.roll(3 * of), dice.roll(1_000_000)))));
        }
    }
    Json::obj(fields)
}

/// Made-up forecasts: with or without quantiles, strata, losses, monitors, late outcomes and missing ones.
fn made_up(seed: u64) -> Json {
    let mut dice = Dice(seed);
    let levels = LEVELS[dice.roll(3) as usize];
    let names = &["mild", "hot", "cold", "wet"][..dice.roll(5) as usize];
    let strata = names
        .iter()
        .map(|name| Json::obj(vec![("name", Json::str(name)), ("least_periods", number(dice.roll(30)))]))
        .collect();
    let (single, late, scored) = (dice.roll(3) == 0, dice.roll(2) == 0, dice.roll(2) == 0);
    let lean = dice.roll(5);
    let count = dice.roll(if single { 60 } else { 120 });
    let mut total = 0;
    let periods = (0..count)
        .map(|n| {
            let mut cells = Vec::new();
            for name in if names.is_empty() { ALL } else { names } {
                if names.len() < 2 || cells.is_empty() || dice.roll(3) == 0 {
                    let of = if single && names.len() < 2 { 1 } else { 1 + dice.roll(40) };
                    total += of;
                    cells.push((*name, made_up_cell(&mut dice, levels, of, lean, scored)));
                }
            }
            let known = if !late {
                number(100 * n + 100)
            } else if dice.roll(100) == 0 {
                Json::Null
            } else {
                number(100 * n + 1 + dice.roll(900))
            };
            Json::obj(vec![("issued_us", number(100 * n)), ("resolved_us", known), ("cells", Json::obj(cells))])
        })
        .collect();
    let budget = Json::str(["0.01", "0.05", "0.2"][dice.roll(3) as usize]);
    let first = 1 + dice.roll(4);
    let watched = if levels.is_empty() { &["Range"][..] } else { &["Side", "Range"] };
    let monitors = (first..)
        .zip(watched.iter().take(dice.roll(3) as usize))
        .map(|(instance, what)| {
            Json::obj(vec![
                ("watches", Json::str(what)),
                ("filtration", Json::str("the periods before")),
                ("increments", Json::str("the share seen")),
                ("budget", budget.clone()),
                ("instance", number(instance)),
                ("restart", Json::str("the next instance")),
            ])
        })
        .collect();
    let promise = if levels.is_empty() {
        Json::obj(vec![("range", Json::str("0.8"))])
    } else {
        let levels = levels.iter().map(|level| Json::str(&format!("0.{level:03}"))).collect();
        Json::obj(vec![("quantiles", Json::Arr(levels))])
    };
    let baseline = Json::obj(vec![("name", Json::str("made up too")), ("lags", number(dice.roll(12)))]);
    let forecast = total + dice.roll(5);
    let support = Json::obj(vec![("asked", number(forecast + 1 + dice.roll(50))), ("forecast", number(forecast))]);
    Json::obj(vec![
        ("schema", Json::str("FMT-CALIBRATION-IN-2")),
        ("subject", Json::str("made up")),
        ("promise", promise),
        ("confidence", Json::str(["0.9", "0.95", "0.654321"][dice.roll(3) as usize])),
        ("claim", Json::Null),
        ("independent_periods", Json::Bool(late)),
        ("least_periods", number(dice.roll(40))),
        ("strata", Json::Arr(strata)),
        ("baseline", if scored { baseline } else { Json::Null }),
        ("support", if dice.roll(2) == 0 { support } else { Json::Null }),
        ("monitors", Json::Arr(monitors)),
        ("periods", Json::Arr(periods)),
    ])
}

#[test]
fn a_hundred_made_up_reports_equal_the_references() {
    let folder = Folder::new("made-up");
    let documents: Vec<Json> = (0..100).map(made_up).collect();
    let paths: Vec<PathBuf> =
        documents.iter().enumerate().map(|(n, document)| folder.file(&format!("{n}.json"), document)).collect();
    let theirs = reference(&paths);
    assert_eq!(theirs.len(), documents.len());
    let mut seen = std::collections::BTreeSet::new();
    for (n, ((document, path), other)) in documents.iter().zip(&paths).zip(&theirs).enumerate() {
        same(document, &fconc(path, 0), other, &format!("document {n}"));
        let whole = at(other, &["whole"]);
        seen.insert(at(other, &["verdict"]).encode());
        seen.insert(at(whole, &["method"]).encode());
        seen.insert(format!("range {}", at(whole, &["range", "fault"]).encode()));
        for line in rows(whole, &["quantiles"]) {
            seen.insert(format!("quantile {}", at(line, &["fault"]).encode()));
        }
        for (alarm, spec) in rows(other, &["monitors"]).iter().zip(rows(document, &["monitors"])) {
            let state = if at(alarm, &["fired"]) == &Json::Null { "quiet" } else { "alarm" };
            seen.insert(format!("{} {state}", at(spec, &["watches"]).encode()));
        }
        seen.insert(format!("losses {}", at(whole, &["score"]) != &Json::Null));
    }
    let wanted = [
        "\"Betting\"",
        "\"Calibrated\"",
        "\"ClopperPearson\"",
        "\"InsufficientEvidence\"",
        "\"Miscalibrated\"",
        "\"Range\" alarm",
        "\"Range\" quiet",
        "\"Side\" alarm",
        "\"Side\" quiet",
        "losses false",
        "losses true",
        "quantile \"TooHigh\"",
        "quantile \"TooLow\"",
        "quantile null",
        "range \"TooNarrow\"",
        "range \"TooWide\"",
        "range null",
    ];
    let missing: Vec<&str> = wanted.into_iter().filter(|name| !seen.contains(*name)).collect();
    assert!(missing.is_empty(), "no document shows {missing:?}");
}

/// What the five rules would have done on past quarters and months: every range is too narrow.
#[test]
fn the_replayed_rules_hold_less_than_they_promise() {
    let names = ["rl-con-08", "rl-con-01", "rl-con-02", "rl-con-01-wx", "rl-con-02-wx"];
    let paths = names.map(|name| Path::new(REPLAYS).join(format!("{name}.json")));
    for ((path, other), name) in paths.iter().zip(reference(&paths)).zip(names) {
        let answer = fconc(path, 0);
        same(&read(path), &answer, &other, name);
        let data = at(&answer, &["data"]);
        assert_eq!(at(data, &["whole", "range", "fault"]), &Json::str("TooNarrow"), "{name}");
        assert_eq!(at(data, &["skill_count"]), &Json::str("0"), "{name}");
        if name == "rl-con-08" {
            let ends = vec![Json::str("0.6927"), Json::str("0.7606")];
            assert_eq!(at(data, &["whole", "range", "interval"]), &Json::Arr(ends));
            let fired = rows(data, &["monitors"]).iter().map(|row| at(row, &["alarm"]).clone()).collect::<Vec<_>>();
            assert_eq!(fired, [Json::Bool(true), Json::Bool(false)]);
        }
    }
}

#[test]
fn a_document_that_promises_too_much_is_refused() {
    let folder = Folder::new("refused");
    let good = read(&Path::new(REPLAYS).join("rl-con-08.json"));
    let with = |changes: &[(&str, Json)]| {
        let Json::Obj(mut fields) = good.clone() else { panic!("not an object") };
        for (name, value) in changes {
            fields.iter_mut().find(|(key, _)| key == name).expect("a field of the document").1 = value.clone();
        }
        Json::Obj(fields)
    };
    let monitor = |watches: &str| {
        Json::obj(vec![
            ("watches", Json::str(watches)),
            ("filtration", Json::str("before")),
            ("budget", Json::str("0.01")),
        ])
    };
    let range = ("promise", Json::obj(vec![("range", Json::str("0.8"))]));
    let bare = [range, ("baseline", Json::Null), ("support", Json::Null), ("monitors", Json::Arr(Vec::new()))];
    let period = |issued: u64, resolved: u64| {
        let cell = Json::obj(vec![("of", number(2)), ("held", number(1))]);
        let cells = Json::obj(vec![("all", cell)]);
        Json::obj(vec![("issued_us", number(issued)), ("resolved_us", number(resolved)), ("cells", cells)])
    };
    let plain = |periods: Vec<Json>| {
        let mut changes = bare.to_vec();
        changes.push(("periods", Json::Arr(periods)));
        with(&changes)
    };
    fconc(&folder.file("plain", &plain(vec![period(1, 10), period(10, 30)])), 0);
    for (name, document, code) in [
        ("claim", with(&[("claim", Json::str("Calibrated"))]), 247),
        ("monitor", with(&[("monitors", Json::Arr(vec![monitor("Range")]))]), 248),
        ("overlap", plain(vec![period(1, 20), period(10, 30)]), 217),
        ("float", with(&[("least_periods", Json::Int(20))]), 175),
    ] {
        let answer = fconc(&folder.file(name, &document), 3);
        assert_eq!(at(&answer, &["refusal", "code"]), &Json::str(&format!("FCONC-REF-{code}")), "{name}");
    }
    let levels = |levels: &[&str]| {
        let levels = levels.iter().map(|level| Json::str(level)).collect();
        with(&[("promise", Json::obj(vec![("quantiles", Json::Arr(levels))]))])
    };
    let stratum = Json::obj(vec![("name", Json::str("winter")), ("least_periods", number(1))]);
    for (name, document) in [
        ("schema", with(&[("schema", Json::str("FMT-CALIBRATION-IN-1"))])),
        ("decimals", with(&[("confidence", Json::str("0.1234567"))])),
        ("one-level", levels(&["0.5"])),
        ("two-levels", levels(&["0.1", "0.9"])),
        ("far-apart", levels(&["-170000000000000000000000000000000", "170000000000000000000000000000000"])),
        ("order", plain(vec![period(10, 11), period(1, 2)])),
        ("stratum", with(&[("strata", Json::Arr(vec![stratum]))])),
        ("watches", with(&[("monitors", Json::Arr(vec![monitor("Ranges")]))])),
        ("losses", with(&[("baseline", Json::Null)])),
    ] {
        fconc(&folder.file(name, &document), 2);
    }
    fconc(&folder.file("honest", &with(&[("claim", Json::str("Miscalibrated"))])), 0);
}
