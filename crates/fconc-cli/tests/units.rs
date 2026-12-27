//! `fconc units`: known answers, each way through a bridge, and what is refused.
//!
//! The expected numbers were worked out apart from this code, with Python's `fractions.Fraction`.

use fconc_core::gaterec::json::Json;
use std::path::Path;
use std::process::Command;

const SAND: &str = "fixtures/units/ssd_sand.json";
const KILN: &str = "fixtures/units/kiln_co2.json";
const BATCH: &str = "--material aggregate --state ssd --support load,instant";

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn run(args: &[&str], expected: i32) -> Json {
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).current_dir(root()).arg("units").args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(raw.trim()).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{args:?}: {raw}");
    Json::parse(raw.trim()).unwrap()
}

/// `fconc units` with the words of `line`.
fn units(line: &str, expected: i32) -> Json {
    run(&line.split_whitespace().collect::<Vec<_>>(), expected)
}

fn at<'a>(value: &'a Json, path: &str) -> &'a Json {
    path.split('.').fold(value, |value, key| {
        value.get(key).unwrap_or_else(|| panic!("missing {key} of {path}: {}", value.encode()))
    })
}

fn text<'a>(value: &'a Json, path: &str) -> &'a str {
    let Json::Str(value) = at(value, path) else { panic!("{path} is no text") };
    value
}

fn items<'a>(value: &'a Json, path: &str) -> &'a [Json] {
    let Json::Arr(values) = at(value, path) else { panic!("{path} is no list") };
    values
}

/// The number, whether all of it is there, the exact fraction and the unit.
fn number(value: &Json, path: &str) -> (String, bool, String, String) {
    let part = |key: &str| text(value, &format!("{path}.{key}")).to_owned();
    let exact = at(value, &format!("{path}.decimal_is_exact")) == &Json::Bool(true);
    (part("decimal"), exact, format!("{}/{}", part("numerator"), part("denominator")), part("unit"))
}

fn is(value: &Json, path: &str, decimal: &str, exact: bool, fraction: &str, unit: &str) {
    assert_eq!(number(value, path), (decimal.to_owned(), exact, fraction.to_owned(), unit.to_owned()), "{path}");
}

fn converted(line: &str) -> Json {
    at(&units(&format!("convert {line}"), 0), "data").clone()
}

fn ids(value: &Json) -> Vec<&str> {
    items(value, "bridges").iter().map(|each| text(each, "id")).collect()
}

/// Why the command does not answer: the refusal's number and words, or the words of a usage error.
fn refused(line: &str, exit: i32) -> (String, String) {
    let answer = units(line, exit);
    if at(&answer, "refusal") == &Json::Null {
        return (String::new(), text(&answer, "data.error").to_owned());
    }
    (text(&answer, "refusal.code").to_owned(), text(&answer, "refusal.what").to_owned())
}

#[test]
fn units_and_rates_are_turned_exactly() {
    let answer = converted("--value 100 --from st --to t");
    is(&answer, "given", "100", true, "100/1", "st");
    is(&answer, "result", "90.718474", true, "45359237/500000", "t");
    assert_eq!(ids(&answer), ["exact-st-t"]);
    assert_eq!(at(&answer, "quantity"), &Json::Null);
    let needs: Vec<_> = items(&answer, "quantity_needs").iter().map(Json::encode).collect();
    assert_eq!(needs, ["\"--material\"", "\"--state\"", "\"--support\""]);
    // The names that `units bridges` gives the two tons are taken too.
    assert_eq!(converted("--value 100 --from ton:short --to ton:metric"), answer);

    let answer = converted("--value 564 --from lb/yd3 --to kg/m3");
    is(&answer, "result", "334.6079", false, "1332427586875/3982056552", "kg/m3");
    assert!(ids(&answer).is_empty());
    let answer = converted("--value 3.2 --from mmBtu/st --to MJ/t");
    is(&answer, "result", "3721.6", true, "18608/5", "MJ/t");
    assert_eq!(ids(&answer), ["exact-st-t"]);
    is(&converted("--value 120 --from kWh/st --to kWh/t"), "result", "132.2774", false, "6000000000/45359237", "kWh/t");
    is(&converted("--value 8 --from yd3 --to ft3"), "result", "216", true, "216/1", "ft3");
    is(&converted("--value -2.5 --from lb --to kg"), "result", "-1.133980925", true, "-45359237/40000000", "kg");
    is(&converted("--value 0 --from lb --to t"), "result", "0", true, "0/1", "t");
    // A very small number keeps the digits that count.
    is(&converted("--value 1 --from ug --to lb"), "result", "0.000000002204623", false, "1/453592370", "lb");
    is(&converted("--value 1 --from ug --to t"), "result", "0.000000000001", true, "1/1000000000000", "t");
}

#[test]
fn a_share_of_water_says_of_what() {
    let answer = converted("--value 0.05 --from fraction:wet --to fraction:dry");
    is(&answer, "result", "0.05263158", false, "1/19", "fraction:dry");
    assert_eq!(ids(&answer), ["moisture-wet-dry"]);
    let answer = converted("--value 0.25 --from fraction:dry --to fraction:wet");
    is(&answer, "result", "0.2", true, "1/5", "fraction:wet");
    assert_eq!(refused("convert --value 1 --from fraction:wet --to fraction:dry", 3).0, "FCONC-REF-163");
    // A percent is no share, and there is no water below none.
    for line in ["6 --from fraction:dry --to fraction:wet", "-0.1 --from fraction:dry --to fraction:dry"] {
        assert!(refused(&format!("convert --value {line}"), 2).1.contains("6% is 0.06"), "{line}");
    }
    assert!(refused("convert --value 0.05 --from fraction:wet --to lb", 2).1.contains("fraction:dry"));
    assert!(
        refused("convert --value 0.05 --from fraction:wet --to fraction:dry --moisture dry:0.1", 2)
            .1
            .contains("--moisture")
    );
}

#[test]
fn wet_sand_for_a_batch_and_the_water_that_it_brings() {
    // KA-CON-24: 1,300 lb SSD sand that absorbs 1.2% and holds 6% is 1,284.58 lb oven-dry with 61.66 lb of free water.
    let line = format!(
        "--value 1300 --from lb --to lb {BATCH} --to-state as_batched --moisture dry:0.06 --absorption dry:0.012"
    );
    let answer = converted(&line);
    is(&answer, "result", "1361.660", false, "88234088913/64798910", "lb");
    is(&answer, "free_water", "61.66008", false, "3995505913/64798910", "lb");
    assert_eq!(ids(&answer), ["mass-ssd-dry", "mass-dry-batched"]);
    assert_eq!(text(&answer, "quantity.q"), "617638622391");
    assert_eq!(text(&answer, "quantity.basis.moisture"), "AsBatched");
    assert_eq!(text(&answer, "quantity.basis.support.spatial"), "Load");
    assert!(items(&answer, "quantity_needs").is_empty());
    let receipts: Vec<_> = items(&answer, "receipts")
        .iter()
        .map(|each| {
            let part = |key: &str| text(each, key).to_owned();
            (part("cause"), part("output"), part("residual.numerator"), part("residual.denominator"))
        })
        .collect();
    let expected = [
        ("the oven-dry mass", "582677945652", "4", "23"),
        ("the free water", "27968541391", "37", "125"),
        ("the mass in its new state", "617638622391", "3", "25"),
    ];
    assert_eq!(receipts.len(), expected.len());
    for (found, (cause, output, over, under)) in receipts.iter().zip(expected) {
        assert_eq!((&*found.0, &*found.1, &*found.2, &*found.3), (cause, output, over, under));
    }

    // The same from the file, and once more from the file that the answer makes.
    let from_file = "--to lb --to-state as_batched --moisture dry:0.06 --absorption dry:0.012";
    let filed = converted(&format!("--input {SAND} {from_file}"));
    for key in ["result", "free_water", "quantity", "receipts", "bridges"] {
        assert_eq!(at(&filed, key), at(&answer, key), "{key}");
    }
    assert_eq!(text(&filed, "input_digest").len(), 64);
    let folder = std::env::temp_dir().join(format!("fconc-units-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("sand.json");
    std::fs::write(&path, at(&answer, "quantity").encode()).unwrap();
    let back = run(
        &[
            "convert",
            "--input",
            path.to_str().unwrap(),
            "--to",
            "lb",
            "--to-state",
            "ssd",
            "--moisture",
            "dry:0.06",
            "--absorption",
            "dry:0.012",
        ],
        0,
    );
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(&folder).unwrap();
    // Two roundings to a microgram, there and back, move 1,300 lb by at most a few micrograms.
    let quanta: i128 = text(&back, "data.quantity.q").parse().unwrap();
    assert!((quanta - 589_670_081_000).abs() <= 3, "{quanta}");
}

#[test]
fn sand_drier_than_ssd_takes_water_from_the_mix() {
    let answer = converted(&format!(
        "--value 1300 --from lb --to lb {BATCH} --to-state as_batched --moisture dry:0.005 --absorption dry:0.012"
    ));
    is(&answer, "free_water", "-8.992095", false, "-407874562/45359237", "lb");
    // 6% of the wet mass is 3/47 of the dry one.
    let wet = converted(&format!(
        "--value 1300 --from lb --to lb {BATCH} --to-state as_batched --moisture wet:0.06 --absorption dry:0.012"
    ));
    assert_eq!(ids(&wet), ["moisture-wet-dry", "mass-ssd-dry", "mass-dry-batched"]);
    let dry = converted(&format!("--value 1300 --from lb --to kg {BATCH} --to-state oven_dry --absorption dry:0.012"));
    assert_eq!(text(&dry, "quantity.q"), "582677945652");
    assert_eq!(at(&dry, "free_water"), &Json::Null);
}

#[test]
fn a_mass_yields_a_volume_by_its_unit_weight() {
    // KA-CON-23: 39,500 lb at 144 pcf is 10.16 yd³.
    let line = "--value 39500 --from lb --to yd3 --material concrete --state as_batched --support load,instant";
    let answer = converted(&format!("{line} --unit-weight-pcf 144"));
    is(&answer, "result", "10.15947", false, "9875/972", "yd3");
    assert_eq!(text(&answer, "quantity.q"), "7767468336000");
    assert_eq!(text(&answer, "quantity.basis.origin"), "FromMass");
    assert!(items(&answer, "receipts").is_empty(), "a whole number of quanta");
    let answer = converted(&format!("{} --unit-weight-pcf 145.3", line.replace("39500", "10000")));
    is(&answer, "result", "2.549005", false, "1948853860427/764554857984", "yd3");
    assert_eq!(text(&items(&answer, "receipts")[0], "residual.numerator"), "-431");
    assert_eq!(refused(&format!("convert {line}"), 3).0, "FCONC-REF-160");
    // Nothing weighs nothing, and 2,300 is a weight in kg/m³.
    for weight in ["0", "-144", "2300"] {
        assert!(refused(&format!("convert {line} --unit-weight-pcf {weight}"), 2).1.contains("lb/ft3"), "{weight}");
    }
    assert!(refused("convert --value 1 --from lb --to yd3 --unit-weight-pcf 144", 2).1.contains("--material"));
}

#[test]
fn what_does_not_fit_together_is_refused() {
    for (line, code, says) in [
        ("--value 1 --from ton --to t", "162", "2,000 lb"),
        ("--value 1 --from t --to tons", "162", "1,000 kg"),
        ("--value 1 --from lbs --to kg", "163", "yd3"),
        ("--value 1 --from lb --to yd3", "160", "--unit-weight-pcf"),
        ("--value 1 --from yd3 --to lb", "160", "mass"),
        ("--value 1 --from lb/yd3 --to kg", "160", "mass/volume"),
        ("--value 1 --from kWh/st --to kWh/m3", "160", "energy/mass"),
        ("--value 1,300 --from lb --to kg", "175", "--value"),
        ("--value 1e3 --from lb --to kg", "175", "--value"),
        ("--value 170141183460469231731687303715884105727 --from t --to ug", "172", ""),
        ("--value 1 --from st --to t --bridge subpart-h-st-t", "161", "shut"),
        ("--value 1 --from st --to t --bridge nobody", "163", "exact-st-t"),
        ("--value 1 --from t --to st --material co2 --state oven_dry --support plant,period", "161", "--input"),
    ] {
        let (found, what) = refused(&format!("convert {line}"), 3);
        assert_eq!(found, format!("FCONC-REF-{code}"), "{line}: {what}");
        assert!(what.contains(says), "{line}: {what}");
    }
    let batch = format!("--value 1300 --from lb --to lb {BATCH}");
    for (line, says) in [
        ("--value 1 --from lb".to_owned(), "--to"),
        ("--from lb --to kg".to_owned(), "--value"),
        ("--value 1 --from lb --to kg --bridge exact-st-t".to_owned(), "no bridge"),
        (
            "--value 1 --from lb --to kg --to-state ssd --absorption dry:0.01".to_owned(),
            "--material, --state, --support",
        ),
        ("--value 1 --from lb --to kg --moisture dry:0.01".to_owned(), "--to-state"),
        ("--value 1 --from lb --to kg --unit-weight-pcf 144".to_owned(), "volume"),
        ("--value 1 --from lb/yd3 --to kg/m3 --material concrete".to_owned(), "rate"),
        ("--value 1 --from kWh --to J --material fuel".to_owned(), "neither"),
        ("--value 1 --from yd3 --to m3 --state ssd".to_owned(), "moisture state"),
        (format!("{batch} --to-state ssd"), "already"),
        (format!("{batch} --to-state as_batched --moisture dry:0.06"), "--absorption"),
        (format!("{batch} --to-state as_batched --absorption dry:0.012"), "--moisture"),
        (format!("{batch} --to-state oven_dry --absorption 0.012"), "dry:SHARE"),
        (format!("{batch} --to-state oven_dry --absorption dry:1.2"), "6% is 0.06"),
        (format!("{batch} --to-state wet --absorption dry:0.012"), "as_batched"),
        (format!("{batch} --to-state oven_dry --moisture dry:0.06 --absorption dry:-0.012"), "6% is 0.06"),
        (format!("{batch} --to-state oven_dry --absorption dry:0.012 --moisture dry:-0.05"), "6% is 0.06"),
        (format!("--input {KILN} --to t --to-state as_batched --moisture dry:0.06"), "CO₂"),
        (format!("--input {KILN} --to m3 --unit-weight-pcf 100"), "origin"),
        ("--value 1 --from lb --to kg --support load".to_owned(), "load,instant"),
        ("--value 1 --from lb --to kg --support site,instant".to_owned(), "element"),
        ("--value 1 --from lb --to kg --material wood".to_owned(), "aggregate"),
        (format!("--input {SAND} --to kg --value 1"), "--value"),
        (format!("--input {SAND} --to kg --support load,instant"), "--support"),
    ] {
        let (code, what) = refused(&format!("convert {line}"), 2);
        assert!(code.is_empty() && what.contains(says), "{line}: {what}");
    }
    // A file that is not there, and one that holds something else.
    refused("convert --input fixtures/units/none.json --to kg", 5);
    refused("convert --input fixtures/tickets/morning.json --to kg", 8);
}

#[test]
fn an_amount_is_explained_in_every_unit() {
    let answer = units("explain --value 8 --from yd3", 0);
    let data = at(&answer, "data");
    assert_eq!(text(data, "dimension"), "volume");
    let rows: Vec<_> = items(data, "in_units").iter().map(|each| (text(each, "decimal"), text(each, "unit"))).collect();
    assert_eq!(rows, [("6116438863872", "1e-12m3"), ("6.116438863872", "m3"), ("8", "yd3"), ("216", "ft3")]);
    assert_eq!(text(data, "largest.decimal"), "222536266278004360011712035");
    assert_eq!(at(data, "adds_up"), &Json::Null);
    let bare: Vec<_> = items(data, "quantity_needs").iter().map(Json::encode).collect();
    assert_eq!(bare, ["\"--material\"", "\"--support\""]);
    // The largest amount is told, and one more does not fit.
    units("explain --value 222536266278004360011712035 --from yd3", 0);
    assert_eq!(refused("explain --value 222536266278004360011712036 --from yd3", 3).0, "FCONC-REF-172");
    assert!(refused("explain --value 1 --from lb/yd3", 2).1.contains("units convert"));
}

#[test]
fn a_volume_that_is_only_stated_does_not_add_up() {
    let answer = units("explain --value 8 --from yd3 --material concrete --support load,instant", 0);
    let data = at(&answer, "data");
    assert_eq!(text(data, "quantity.basis.origin"), "Reported");
    assert_eq!(at(data, "adds_up"), &Json::Bool(false));
    assert!(text(data, "why_not").contains("without its mass"), "{}", text(data, "why_not"));
    // Two fifths of a quantum are rounded away, and the receipt says so.
    let answer = units("explain --value 0.1 --from yd3 --material concrete --support load,instant", 0);
    let receipt = &items(&answer, "data.receipts")[0];
    assert_eq!((text(receipt, "output"), text(receipt, "residual.numerator")), ("76455485798", "2"));

    let answer = units(&format!("explain --input {SAND}"), 0);
    let data = at(&answer, "data");
    assert_eq!((at(data, "adds_up"), at(data, "why_not")), (&Json::Bool(true), &Json::Null));
    assert_eq!(ids(data), ["mass-ssd-dry"]);
    let in_tons = &items(data, "in_units")[4];
    assert_eq!((text(in_tons, "decimal"), text(in_tons, "unit")), ("0.65", "st"));

    let answer = units(&format!("explain --input {KILN}"), 0);
    let data = at(&answer, "data");
    assert_eq!(at(data, "adds_up"), &Json::Bool(true));
    assert_eq!(text(data, "quantity.basis.co2.origin.kind"), "Mixed");
    assert_eq!(text(&items(data, "in_units")[5], "decimal"), "861000");
    assert!(ids(data).is_empty(), "carbon dioxide is neither wet nor dry");
}

#[test]
fn the_bridges_and_units_are_those_of_the_library() {
    use fconc_core::units::UNITS;
    use fconc_core::units::bridge::BRIDGES;
    let answer = units("bridges", 0);
    let data = at(&answer, "data");
    assert_eq!(ids(data), BRIDGES.map(|each| each.id));
    let known: Vec<_> = items(data, "units").iter().map(|each| text(each, "id")).collect();
    assert_eq!(known, UNITS.map(|each| each.id));
    assert!(items(data, "units").iter().all(|each| !text(each, "name").is_empty()));
    let shut: Vec<_> = items(data, "bridges").iter().filter(|each| at(each, "usable") == &Json::Bool(false)).collect();
    assert_eq!(shut.len(), 1);
    assert_eq!((text(shut[0], "constant"), text(shut[0], "rule")), ("2000/2205", "40 CFR 98 Subpart H"));
    let answer = units("bridges --from moisture:ssd", 0);
    assert_eq!(ids(at(&answer, "data")), ["mass-ssd-dry"]);
    assert!(items(&units("bridges --from moisture:ssd --to ton:metric", 0), "data.bridges").is_empty());
    assert!(refused("bridges --from specimen:6x12", 2).1.contains("moisture:ssd"));
}
