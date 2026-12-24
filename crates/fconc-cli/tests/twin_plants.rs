//! `fconc twin plants` against the archived table, with every distance computed again another way.

use fconc_core::gaterec::json::Json;
use std::process::Command;

const TABLE: &str = include_str!("../../../archive/twin/plants.json");

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["twin", "plants"]).args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(raw.trim()).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{raw}");
    Json::parse(raw.trim()).unwrap()
}

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key}: {}", value.encode()))
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array expected") };
    values
}

fn text(value: &Json) -> &str {
    let Json::Str(value) = value else { panic!("string expected") };
    value
}

/// The rates of latitude, longitude and heading per metre along a WGS84 geodesic.
fn slope(lat: f64, heading: f64) -> [f64; 3] {
    let e2 = (2.0 - 1.0 / 298.257_223_563) / 298.257_223_563;
    let w = 1.0 - e2 * lat.sin().powi(2);
    let n = 6_378_137.0 / w.sqrt();
    let m = n * (1.0 - e2) / w;
    [heading.cos() / m, heading.sin() / (n * lat.cos()), lat.tan() * heading.sin() / n]
}

/// Metres between two points in degrees, by shooting geodesics from the first until one ends at the second. The
/// table was made with Vincenty's series, which this does not use.
fn metres(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (lat1, lon1, lat2, lon2) = (a.0.to_radians(), a.1.to_radians(), b.0.to_radians(), b.1.to_radians());
    let end = |heading: f64, length: f64| {
        let (mut lat, mut lon, mut heading, step) = (lat1, lon1, heading, length / 60.0);
        for _ in 0..60 {
            let k1 = slope(lat, heading);
            let k2 = slope(lat + step / 2.0 * k1[0], heading + step / 2.0 * k1[2]);
            let k3 = slope(lat + step / 2.0 * k2[0], heading + step / 2.0 * k2[2]);
            let k4 = slope(lat + step * k3[0], heading + step * k3[2]);
            let mean = |i: usize| step / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
            (lat, lon, heading) = (lat + mean(0), lon + mean(1), heading + mean(2));
        }
        (lat, lon)
    };
    let east = lon2 - lon1;
    let mut heading = (east.sin() * lat2.cos()).atan2(lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * east.cos());
    let half = ((lat2 - lat1) / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (east / 2.0).sin().powi(2);
    let mut length = 2.0 * 6_371_000.0 * half.sqrt().asin();
    for _ in 0..12 {
        let (lat, lon) = end(heading, length);
        let miss = (lat2 - lat, lon2 - lon);
        if miss.0.abs().max(miss.1.abs()) < 1e-12 {
            return length;
        }
        let (turned, longer) = (end(heading + 1e-6, length), end(heading, length + 1.0));
        let j = [(turned.0 - lat) / 1e-6, longer.0 - lat, (turned.1 - lon) / 1e-6, longer.1 - lon];
        let det = j[0] * j[3] - j[1] * j[2];
        heading += (miss.0 * j[3] - j[1] * miss.1) / det;
        length += (j[0] * miss.1 - j[2] * miss.0) / det;
    }
    panic!("no geodesic between {a:?} and {b:?}")
}

fn position(plant: &Json) -> (f64, f64) {
    (text(field(plant, "latitude")).parse().unwrap(), text(field(plant, "longitude")).parse().unwrap())
}

#[test]
fn the_list_holds_every_plant_and_says_that_it_is_observed_public_data() {
    let response = run(&[], 0);
    let data = field(&response, "data");
    let archived = Json::parse(TABLE).unwrap();
    let (shown, all) = (items(field(data, "plants")), items(field(&archived, "plants")));
    assert_eq!((shown.len(), all.len()), (100, 100));
    assert_eq!(field(data, "plants_in_table"), &Json::str("100"));
    for (short, full) in shown.iter().zip(all) {
        for key in short.keys() {
            assert_eq!(short.get(key), full.get(key), "{key}");
        }
    }
    assert_eq!(field(data, "nearest"), &Json::Null);
    let count = |key: &str| -> u32 {
        items(field(data, "districts")).iter().map(|d| text(field(d, key)).parse::<u32>().unwrap()).sum()
    };
    assert_eq!((count("usgs_plants"), count("kiln_reports")), (93, 91));
    let nation = field(data, "nation");
    let balance = ["co2_per_clinker", "process_co2_per_clinker", "left_for_fuel"].map(|key| text(field(nation, key)));
    assert_eq!(balance, ["0.850", "0.527", "0.323"]);
    let epistemic = field(&response, "epistemic");
    assert_eq!(field(epistemic, "origins"), &Json::Arr(vec![Json::str("ObservedPublic")]));
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
}

#[test]
fn a_state_selects_its_plants_and_a_state_without_any_is_an_empty_list() {
    let shown = |state: &str| -> Vec<String> {
        let response = run(&["--state", state], 0);
        items(field(field(&response, "data"), "plants")).iter().map(|p| text(field(p, "msha_id")).to_owned()).collect()
    };
    // Harleyville's two, Holly Hill, and nothing else.
    assert_eq!(shown("SC"), ["3800007", "3800014", "3800305"]);
    assert!(shown("VT").is_empty());
}

#[test]
fn a_plant_shows_its_stacks_with_hours_fuels_and_quarters() {
    // Mitchell, Indiana: a fourth kiln, monitored from April 2023, and three without a monitor.
    let response = run(&["--id=1200063"], 0);
    let [plant] = items(field(field(&response, "data"), "plants")) else { panic!("one plant expected") };
    let [stack] = items(field(plant, "stacks_2023")) else { panic!("one stack expected") };
    let shown = ["stack", "from", "hours", "co2_t", "fuels"].map(|key| text(field(stack, key)));
    assert_eq!(shown, ["Kiln 4 Stack", "2023-04-23", "4888", "670041", "Natural Gas"]);
    let quarters: Vec<&str> = items(field(stack, "co2_by_quarter_t")).iter().map(text).collect();
    assert_eq!(quarters, ["0", "148355.72", "302733.98", "218951.29"]);
    let rest = field(plant, "unmonitored_2023");
    assert_eq!((items(field(rest, "kilns")).len(), text(field(rest, "co2_t"))), (3, "81040.4"));
    let years = items(field(plant, "co2_by_year_t"));
    assert_eq!(years.len(), 14);
    assert_eq!(items(&years[13]).iter().map(text).collect::<Vec<_>>(), ["2023", "751081.4"]);
}

#[test]
fn usgss_districts_follow_the_state_or_the_plant_asked_for() {
    let shown = |args: &[&str]| -> Vec<(String, String)> {
        let response = run(args, 0);
        let districts = items(field(field(&response, "data"), "districts")).iter();
        districts.map(|d| (text(field(d, "district")).into(), text(field(d, "co2_per_clinker")).into())).collect()
    };
    let expected = |rows: &[(&str, &str)]| -> Vec<(String, String)> {
        rows.iter().map(|(name, ratio)| ((*name).to_owned(), (*ratio).to_owned())).collect()
    };
    let texas = [("Texas, northern", "0.772"), ("Texas, southern", "0.898")];
    assert_eq!(shown(&["--state", "TX"]), expected(&texas));
    assert_eq!(shown(&["--id", "2300284"]), expected(&[("Missouri", "0.784")]));
    // Tampa only grinds, so it has no kiln report and belongs to no district here.
    assert!(shown(&["--id", "0800159"]).is_empty());
    assert!(shown(&["--state", "VT"]).is_empty());
}

#[test]
fn one_plant_shows_where_every_cell_came_from() {
    let response = run(&["--id=2300284"], 0);
    let data = field(&response, "data");
    let [plant] = items(field(data, "plants")) else { panic!("one plant expected") };
    assert_eq!(text(field(plant, "name")), "Amrize Ste Genevieve Plant");
    assert_eq!(text(field(field(plant, "co2_2023_t"), "tonnes")), "2960358.3");
    assert_eq!(field(plant, "kiln"), &Json::str("observed"));
    // EPA's workbook adds the methane and the nitrous oxide, in the digits of its binary fractions.
    let check = field(plant, "co2_2023_check");
    assert_eq!(field(check, "agrees"), &Json::Bool(true));
    assert_eq!(text(field(check, "workbook_co2e_t")), "2966781.1179999998");
    assert_ne!(text(field(check, "claim")), text(field(check, "assessment")));
    assert_eq!(text(field(data, "last_evidence_us")), "1798049618301714", "the workbook is the youngest source here");
    // Tampa only grinds and sent no kiln report.
    let tampa = run(&["--id", "0800159"], 0);
    assert_eq!(text(field(field(&tampa, "data"), "last_evidence_us")), "1797984819482027");
    let without = &items(field(field(&tampa, "data"), "plants"))[0];
    assert_eq!(field(without, "co2_2023_check"), &Json::Null);
    // EPA has reports from 91 of the 93 plants with kilns that USGS counts, so having found none says something.
    let search = field(without, "kiln_search");
    assert_eq!(
        ["plants_found", "usgs_plants", "share_found"].map(|key| text(field(search, key))),
        ["91", "93", "91/93"]
    );
    assert_eq!(text(field(search, "claim")).len(), 64);
    assert_eq!(field(plant, "kiln_search"), &Json::Null);
    // This one has a kiln that stood cold all year, and reported so: zero tonnes is a report.
    let cold = run(&["--id", "5400120"], 0);
    let cold = &items(field(field(&cold, "data"), "plants"))[0];
    assert_eq!(text(field(field(cold, "co2_2023_t"), "tonnes")), "0");
    assert_eq!(field(cold, "kiln_search"), &Json::Null);
    assert_eq!(field(field(cold, "co2_2023_check"), "agrees"), &Json::Bool(true));
    assert!(text(field(plant, "row")).parse::<u32>().unwrap() > 1);
    for quarter in items(field(plant, "mill_hours")) {
        let [quarter, hours, people, row] = items(quarter) else { panic!("four cells expected") };
        assert_eq!(text(quarter).len(), 6);
        for number in [hours, people, row] {
            text(number).parse::<u64>().unwrap();
        }
    }
    for source in ["MSHA-01", "MSHA-02", "EPA-01", "EPA-09", "EPA-16", "USGS-05"] {
        assert_eq!(text(field(field(field(data, "sources"), source), "sha256")).len(), 64);
    }
}

#[test]
fn every_distance_shown_equals_an_independent_computation_to_a_metre() {
    let archived = Json::parse(TABLE).unwrap();
    let plants = items(field(&archived, "plants"));
    let distances = field(&archived, "distances_m");
    let mut withheld = Vec::new();
    for (i, (row, a)) in items(field(distances, "rows")).iter().zip(plants).enumerate() {
        assert_eq!(items(row).len(), i);
        for (shown, b) in items(row).iter().zip(plants) {
            let exact = metres(position(a), position(b));
            if shown == &Json::Null {
                assert!(exact < 1000.0);
                withheld.push((text(field(b, "msha_id")), text(field(a, "msha_id")), exact.round()));
            } else {
                assert!((exact - text(shown).parse::<f64>().unwrap()).abs() < 1.0, "{a:?} {b:?} {exact}");
            }
        }
    }
    assert_eq!(withheld, [("3800007", "3800305", 26.0)]);
}

#[test]
fn neighbours_come_nearest_first_and_two_ids_in_one_spot_have_no_distance() {
    let response = run(&["--id", "3800305"], 0);
    let data = field(&response, "data");
    let nearest = items(field(data, "nearest"));
    assert_eq!(nearest.len(), 99);
    assert_eq!(text(field(&nearest[0], "msha_id")), "3800007");
    assert_eq!(field(&nearest[0], "metres"), &Json::Null);
    let metres: Vec<u64> = nearest[1..].iter().map(|n| text(field(n, "metres")).parse().unwrap()).collect();
    assert!(metres.is_sorted());
    assert_eq!(text(field(&nearest[1], "msha_id")), "3800014");
    let [plant] = items(field(data, "plants")) else { panic!("one plant expected") };
    assert!(field(plant, "notes").encode().contains("MSHA id 3800007 has the same position to within 1 km"));
}

#[test]
fn unknown_ids_and_malformed_selections_are_usage_errors() {
    // An abandoned plant (Dragon, Maine) is not in the table, though its last kiln report is shown as closed.
    for args in [
        &["--id", "1700022"][..],
        &["--id", ""],
        &["--state", "Texas"],
        &["--state", "tx"],
        &["--region", "TX"],
        &["--state", "TX", "--id", "2300284"],
        &["TX"],
    ] {
        run(args, 2);
    }
    let response = run(&[], 0);
    assert!(field(field(&response, "data"), "kilns_closed").encode().contains("\"msha_id\":\"1700022\""));
    run(&["--world", "Real"], 2);
}
