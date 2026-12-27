//! `kiln line`: the heat that a whole kiln line takes (plan §44.47, BD-134).
use fconc_core::gaterec::json::Json;
use std::path::Path;
use std::process::Command;

const EXAMPLE: &str = include_str!("../../../fixtures/kiln/line.json");
/// The questions and answers of `tools/twin/kiln_line.py`: four lines, the example and two odd ones.
const ANSWERS: &str = include_str!("../../../fixtures/twin/kiln_line_answers.json");

fn run(case: &str, input: &str, status: i32) -> Json {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("kiln-line-{case}.json"));
    std::fs::write(&path, input).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["kiln", "line", "--input"]).arg(path).output().unwrap();
    let words = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(status), "{case}: {words}");
    Json::parse(&words).unwrap()
}

fn field<'a>(v: &'a Json, path: &[&str]) -> &'a Json {
    path.iter().fold(v, |v, k| v.get(k).unwrap_or_else(|| panic!("no {k} in {}", v.encode())))
}

fn items(v: &Json) -> &[Json] {
    match v {
        Json::Arr(items) => items,
        other => panic!("{} is no list", other.encode()),
    }
}

/// A decimal of the answer, in thousandths.
fn thousandths(v: &Json) -> i64 {
    let Json::Str(text) = v else { panic!("{} is no number", v.encode()) };
    let (sign, size) = text.strip_prefix('-').map_or((1, text.as_str()), |size| (-1, size));
    let (whole, part) = size.split_once('.').unwrap_or((size, ""));
    sign * format!("{whole}{part:0<3}").parse::<i64>().unwrap()
}

fn cases(answers: &Json) -> impl Iterator<Item = &Json> {
    items(answers).iter().flat_map(|one| items(field(one, &["data", "cases"])))
}

#[test]
fn the_program_answers_as_the_table_does() {
    let known = Json::parse(ANSWERS).unwrap();
    let known = items(&known);
    assert_eq!(known.len(), 7);
    for (n, one) in known.iter().enumerate() {
        let out = run(&format!("known-{n}"), &field(one, &["question"]).encode(), 0);
        for part in ["line", "heat_by_elements_gj_per_t", "cases"] {
            assert_eq!(field(&out, &["data", part]), field(one, &["data", part]), "question {n}, {part}");
        }
    }
}

/// What goes in comes out: the heat and the kilograms of every case, from the printed numbers alone.
#[test]
fn heat_and_mass_come_out_as_they_went_in() {
    let answers = Json::parse(ANSWERS).unwrap();
    let sum = |v: &Json| {
        let Json::Obj(rows) = v else { panic!("no object") };
        rows.iter().map(|(_, v)| thousandths(v)).sum::<i64>()
    };
    let mut seen = 0;
    for case in cases(&answers) {
        let (came, went) = (sum(field(case, &["heat_in_mj"])), sum(field(case, &["heat_out_mj"])));
        assert!((came - went).abs() <= 500, "{}: {came} and {went}", field(case, &["id"]).encode());
        let co2 = thousandths(field(case, &["co2_kg", "stone"])) + thousandths(field(case, &["co2_kg", "fuel"]));
        assert!(co2 < thousandths(field(case, &["exhaust", "kg"])));
        seen += 1;
    }
    assert_eq!(seen, 18);
    let example = &items(&answers)[4];
    let line = field(example, &["data", "line"]);
    let setting = |path: &[&str]| thousandths(field(line, path));
    for case in &items(field(example, &["data", "cases"]))[..1] {
        let of = |path: &[&str]| thousandths(field(case, path));
        let came = of(&["meal_fed_kg"])
            + of(&["kiln_fuel_kg"])
            + of(&["calciner_fuel_kg"])
            + setting(&["cooling_air_kg"])
            + setting(&["kiln_primary_air_kg"])
            + setting(&["calciner_primary_air_kg"]);
        let went = 1_000_000 + of(&["exhaust", "kg"]) + of(&["exhaust", "dust_kg"]) + of(&["cooler", "vent_kg"]);
        // The analyses of meal and coal come to 99.99% and 99.5%, and each number is rounded.
        assert!((came - went).abs() <= 1_500, "{came} and {went}");
    }
}

#[test]
fn the_example_shows_what_each_change_does() {
    let out = run("example", EXAMPLE, 0);
    let cases = items(field(&out, &["data", "cases"]));
    let more: Vec<_> =
        cases[1..].iter().map(|case| thousandths(field(case, &["more_than_the_line_mj"])) / 1000).collect();
    let [sixth, less, leaky, oxygen, cooler, wet] = more[..] else { panic!("{more:?}") };
    assert!(sixth < 0 && cooler < 0, "{more:?}");
    assert!(less > 0 && leaky > 0 && oxygen > 0 && wet > 0, "{more:?}");
    // The European reference document has about 60 less for a sixth stage and about 90 more for one less.
    assert!((sixth + 60).abs() <= 5 && (less - 90).abs() <= 5, "{more:?}");
    // Only the change of the cooler gets another one.
    let exchange = |n: usize| field(&cases[n], &["cooler", "exchange_pct"]);
    for n in [1, 2, 3, 4, 6] {
        assert_eq!(exchange(n), exchange(0));
    }
    assert!(thousandths(exchange(5)) > thousandths(exchange(0)));
    assert_eq!(field(&cases[5], &["cooler", "clinker_c"]), &Json::str("65"));
}

#[test]
fn an_own_line_needs_every_setting_and_like_fills_them() {
    let known = Json::parse(ANSWERS).unwrap();
    let whole = field(&items(&known)[2], &["data", "line"]).encode();
    let own = format!(r#"{{"schema":"fconc.kiln.line.v1","heat_basis":"Net","line":{whole}}}"#);
    let out = run("own", &own, 0);
    assert_eq!(field(&out, &["data", "cases"]), field(&items(&known)[2], &["data", "cases"]));
    let short = own.replace(r#""burning_c":"1450","#, "");
    assert_ne!(short, own);
    let out = run("short", &short, 2);
    assert!(field(&out, &["data", "error"]).encode().contains("burning_c"));
}

#[test]
fn what_makes_no_line_is_refused() {
    let ask = |line: &str| {
        format!(r#"{{"schema":"fconc.kiln.line.v1","heat_basis":"Net","like":"CEMCAP-GS","line":{{{line}}}}}"#)
    };
    let words = |case: &str, input: &str| field(&run(case, input, 2), &["data", "error"]).encode();
    for (case, line, part) in [
        ("stages", r#""cyclones_pct":["95","76"]"#, "for each stage"),
        ("air", r#""cooling_air_kg":"900""#, "more air than the cooler blows"),
        ("oxygen", r#""kiln_primary_air_kg":"900""#, "no hot air"),
        ("cold", r#""clinker_out_c":"20","air_c":"30""#, "clinker_out_c"),
        ("mud", r#""meal_water_pct":"15""#, "colder than 100"),
        ("lime", r#""meal":{"cao":"30","sio2":"20","al2o3":"5","fe2o3":"3","mgo":"1","loi":"36"}"#, "Bogue"),
        ("quicklime", r#""meal":{"cao":"55","sio2":"14","al2o3":"3","fe2o3":"2","mgo":"1","loi":"20"}"#, "carbonates"),
        ("fuel", r#""kiln_fuel":{"c":"70","gj_per_t":"27"}"#, "add up to about 100"),
        ("ash", r#""kiln_fuel":{"c":"80","h":"5","ash":"15","gj_per_t":"30"}"#, "ash_oxides"),
        ("unknown", r#""stages":"5""#, "Unknown field"),
        ("percent", r#""cyclones_pct":["0.95","0.86","0.86","0.86","0.76"]"#, "from 40 to 100"),
    ] {
        let said = words(case, &ask(line));
        assert!(said.contains(part), "{case}: {said}");
    }
    let like = words("like", &ask("").replace("CEMCAP-GS", "CEMCAP"));
    assert!(like.contains("CEMCAP-GS, CEMCAP-VDZ, ELIZABETH, MUGHER"), "{like}");
    // A change that cannot run is named.
    let change = EXAMPLE.replace(r#""kiln_o2_pct": "3.03""#, r#""kiln_o2_pct": "15""#);
    assert_ne!(change, EXAMPLE);
    assert!(words("change", &change).contains("a point more oxygen"));
    // A change keeps the line's cooler, so nothing else would notice that this one has no heat left to give.
    let walls = r#""losses_mj": {"tower": "19", "calciner": "96", "kiln": "180", "duct": "85", "cooler": "1800"}"#;
    let change = EXAMPLE.replace(r#""clinker_out_c": "64.9""#, walls);
    assert_ne!(change, EXAMPLE);
    assert!(words("cold-air", &change).contains("loses more heat"));
    let twice = EXAMPLE.replace("one stage less", "a sixth stage");
    assert!(words("twice", &twice).contains("two cases are called"));
}

#[test]
fn a_heating_value_needs_its_basis() {
    for (case, from, to) in
        [("gross", r#""heat_basis": "Net""#, r#""heat_basis": "Gross""#), ("no-heat", r#""gj_per_t": "21.23","#, "")]
    {
        let input = EXAMPLE.replace(from, to);
        assert_ne!(input, EXAMPLE);
        let out = run(case, &input, 3);
        assert_eq!(field(&out, &["refusal", "code"]), &Json::str("FCONC-REF-183"), "{case}");
    }
    let twice = EXAMPLE.replace(r#""like": "CEMCAP-GS","#, r#""like": "CEMCAP-GS", "like": "MUGHER","#);
    let out = run("duplicate", &twice, 3);
    assert_eq!(field(&out, &["refusal", "code"]), &Json::str("FCONC-REF-175"));
}
