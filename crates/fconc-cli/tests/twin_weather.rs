//! `fconc twin weather`, and `fconc gym loads` in the air of a measured day, against the archived table and hours.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/weather.json");
/// Bozeman's airport, the station of the cement plant at Trident, Montana.
const BOZEMAN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../archive/twin/weather/USW00024132.txt");
/// Another station's file.
const HELENA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../archive/twin/weather/USW00024144.txt");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(raw.trim()).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{args:?}: {raw}");
    Json::parse(raw.trim()).unwrap()
}

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(value, |value, key| value.get(key).unwrap_or_else(|| panic!("no {key} in {}", value.encode())))
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array expected: {}", value.encode()) };
    values
}

fn text(value: &Json) -> &str {
    let Json::Str(value) = value else { panic!("string expected: {}", value.encode()) };
    value
}

#[test]
fn the_list_gives_every_plant_its_station_or_the_reason_for_none() {
    let answer = run(&["twin", "weather"], 0);
    let table = Json::parse(TABLE).unwrap();
    let (plants, archived) = (items(at(&answer, &["data", "plants"])), items(at(&table, &["plants"])));
    assert_eq!(plants.len(), 100);
    let with: Vec<&Json> = plants.iter().filter(|plant| at(plant, &["station"]) != &Json::Null).collect();
    assert_eq!(with.len(), archived.len());
    for plant in archived {
        let shown = with.iter().find(|shown| at(shown, &["msha_id"]) == at(plant, &["msha_id"])).unwrap();
        for key in plant.keys() {
            assert_eq!(at(shown, &[key]), at(plant, &[key]), "{key}");
        }
        assert_eq!(at(shown, &["no_station_because"]), &Json::Null);
    }
    let [ponce] = plants.iter().filter(|plant| at(plant, &["station"]) == &Json::Null).collect::<Vec<_>>()[..] else {
        panic!("one plant has no station")
    };
    assert_eq!(text(at(ponce, &["msha_id"])), "5400001");
    assert!(text(at(ponce, &["no_station_because"])).contains("San Juan"));
    assert_eq!(items(at(&answer, &["data", "stations"])).len(), items(at(&table, &["stations"])).len());
    assert_eq!(at(&answer, &["data", "day"]), &Json::Null);
    assert_eq!(at(&answer, &["epistemic", "origins"]), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(at(&answer, &["anchor", "as_of"]), at(&table, &["last_evidence_us"]));

    // Montana has two plants, and Vermont has none.
    let answer = run(&["twin", "weather", "--state", "MT"], 0);
    let ids: Vec<&str> = items(at(&answer, &["data", "plants"])).iter().map(|p| text(at(p, &["msha_id"]))).collect();
    assert_eq!((ids, items(at(&answer, &["data", "stations"])).len()), (vec!["2400014", "2400015"], 2));
    let answer = run(&["twin", "weather", "--state", "VT"], 0);
    assert!(items(at(&answer, &["data", "plants"])).is_empty() && items(at(&answer, &["data", "stations"])).is_empty());
}

#[test]
fn one_plant_shows_its_stations_whole_record_and_a_day_hour_by_hour() {
    let args = ["twin", "weather", "--id", "2400014", "--day", "2023-07-16", "--hours", BOZEMAN, "--concrete-f", "85"];
    let answer = run(&args, 0);
    let table = Json::parse(TABLE).unwrap();
    let [station] = items(at(&answer, &["data", "stations"])) else { panic!("one station expected") };
    let archived = items(at(&table, &["stations"])).iter().find(|s| at(s, &["station"]) == &Json::str("USW00024132"));
    assert_eq!(Some(station), archived);

    let day = at(&answer, &["data", "day"]);
    let rows = items(at(day, &["hours"]));
    assert_eq!(rows.len(), 24);
    let row = |hour: usize| items(&rows[hour]).iter().map(text).collect::<Vec<_>>();
    // Read by hand from the file: midnight at Bozeman is 07:00 UTC. The rates are `reference/weather.py`'s.
    assert_eq!(row(0), ["0", "14.4", "8.9", "1.5", "0.109"]);
    assert_eq!(row(8), ["8", "19.4", "10.6", "0.0", "0.046"]);
    assert_eq!(row(14), ["14", "31.1", "6.1", "5.1", "0.272"]);
    assert_eq!(row(23), ["23", "18.3", "8.9", "3.6", "0.194"]);
    assert_eq!((text(at(day, &["cracks_likelier_h"])), text(at(day, &["cracks_unlikely_h"]))), ("3", "5"));

    // Without the concrete's temperature there is nothing to dry, and the readings stay the same.
    let plain = run(&args[..8], 0);
    let plain = at(&plain, &["data", "day"]);
    assert_eq!((at(plain, &["concrete_f"]), at(plain, &["cracks_likelier_h"])), (&Json::Null, &Json::Null));
    for (plain, dried) in items(at(plain, &["hours"])).iter().zip(rows) {
        assert_eq!((&items(plain)[..4], &items(plain)[4]), (&items(dried)[..4], &Json::Null));
    }
}

#[test]
fn a_file_that_is_not_the_stations_is_refused() {
    let day = |hours: &str, expected: i32| {
        let twin = ["twin", "weather", "--id", "2400014", "--day", "2023-07-16", "--hours", hours];
        let gym = [
            "gym",
            "loads",
            "--seed",
            "3",
            "--plant",
            "2400014",
            "--day",
            "2023-07-16",
            "--hours",
            hours,
            "--concrete-f",
        ];
        [run(&twin, expected), run(&[&gym[..], &["60"]].concat(), expected)]
    };
    for refused in day(HELENA, 8) {
        assert_eq!(text(at(&refused, &["refusal", "code"])), "FCONC-REF-222");
    }
    // One digit of one hour changed.
    let spoiled = std::env::temp_dir().join(format!("fconc-weather-{}.txt", std::process::id()));
    std::fs::write(&spoiled, std::fs::read_to_string(BOZEMAN).unwrap().replacen('4', "5", 1)).unwrap();
    let path = spoiled.to_str().unwrap();
    day(path, 8);
    std::fs::remove_file(&spoiled).unwrap();
    day(path, 5);
}

#[test]
fn half_a_question_is_a_usage_error() {
    let day = ["--day", "2023-07-16", "--hours", BOZEMAN];
    for args in [
        &["--id", "0"][..],
        &["--state", "MT", "--id", "2400014"],
        &["--id", "2400014", "--day", "2023-07-16"],
        &["--id", "2400014", "--concrete-f", "85"],
        &["--id", "2400014", "--day", "2024-02-29", "--hours", BOZEMAN],
        &["--id", "2400014", day[0], day[1], day[2], day[3], "--concrete-f", "121"],
        &["--id", "5400001", day[0], day[1], day[2], day[3]],
        &day,
    ] {
        run(&[&["twin", "weather"][..], args].concat(), 2);
    }
    for args in [
        &["--plant", "2400014", day[0], day[1], day[2], day[3]][..],
        &["--plant", "2400014", day[0], day[1], day[2], day[3], "--concrete-f", "60", "--air-f", "20"],
        &["--plant", "2400014", "--concrete-f", "60"],
        &["--concrete-f", "60"],
    ] {
        run(&[&["gym", "loads", "--seed", "3"][..], args].concat(), 2);
    }
}

/// On 15 April 2023 the air at Bozeman rose from 30 °F at eight to 48 °F at four.
#[test]
fn a_load_meets_the_air_that_was_measured_in_its_hour() {
    let day = ["--day", "2023-04-15", "--hours", BOZEMAN];
    let gym = ["gym", "loads", "--seed", "1", "--dispatcher", "nearest", "--plant", "2400014", "--concrete-f", "60"];
    let answer = run(&[&gym[..], &day].concat(), 0);
    let weather = run(&[&["twin", "weather", "--id", "2400014"][..], &day].concat(), 0);
    assert_eq!(at(&answer, &["data", "input_digest"]), at(&weather, &["data", "day", "input_digest"]));
    let hours = items(at(&weather, &["data", "day", "hours"]));
    let mut cold = 0;
    let loads = items(at(&answer, &["data", "loads"]));
    for load in loads {
        let first = items(&items(at(load, &["readings"]))[0]);
        let ended: usize = text(&first[0]).parse().unwrap();
        let celsius: f64 = text(&items(&hours[(ended + 1800) / 3600])[1]).parse().unwrap();
        let air: f64 = text(at(load, &["air"])).parse().unwrap();
        assert!((air / 1000.0 - (celsius * 1.8 + 32.0)).abs() < 1e-6, "{celsius} C and {air}");
        // A load that met 40 °F or less starts at 60 °F; for milder air there is no source.
        if air <= 40_000.0 {
            cold += 1;
            assert_eq!(first[5], Json::str("60000"));
        } else {
            assert_eq!(first[5], Json::obj(vec![("unknown", Json::str("air"))]));
        }
    }
    assert!(cold > 0 && cold < loads.len(), "{cold} of {} loads in cold air", loads.len());
}
