//! `kiln ash`: what the ash of a kiln's fuels does to its clinker (plan §44.45, BD-132).
use fconc_core::gaterec::json::Json;
use std::path::Path;
use std::process::Command;

const EXAMPLE: &str = include_str!("../../../fixtures/kiln/ash.json");
/// The questions and answers of `tools/twin/clinker_table.py`: thirteen measured burns, the example and four odd ones.
const ANSWERS: &str = include_str!("../../../fixtures/twin/clinker_answers.json");

fn run(case: &str, input: &str, status: i32) -> Json {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("kiln-ash-{case}.json"));
    std::fs::write(&path, input).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_fconc")).args(["kiln", "ash", "--input"]).arg(path).output().unwrap();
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

#[test]
fn the_program_answers_as_the_table_does() {
    let known = Json::parse(ANSWERS).unwrap();
    let known = items(&known);
    assert_eq!(known.len(), 18);
    for (n, one) in known.iter().enumerate() {
        let out = run(&format!("known-{n}"), &field(one, &["question"]).encode(), 0);
        for part in ["feed", "fires"] {
            assert_eq!(field(&out, &["data", part]), field(one, &["data", part]), "question {n}, {part}");
        }
    }
}

#[test]
fn the_example_shows_what_a_change_of_fuel_does() {
    let out = run("example", EXAMPLE, 0);
    let data = field(&out, &["data"]);
    let fires = items(field(data, &["fires"]));
    let of = |n: usize, name: &str| thousandths(field(&fires[n], &[name]));
    // Two coals, two cokes with coal, and gas: without ash the clinker keeps the feed's lime saturation.
    assert_eq!(field(&fires[4], &["id"]), &Json::str("natural gas"));
    assert_eq!(field(&fires[4], &["lsf"]), field(data, &["feed", "lsf"]));
    assert_eq!(of(4, "ash_kg_per_t"), 0);
    for n in 0..4 {
        assert!(of(n, "ash_kg_per_t") > 0 && of(n, "lsf") < of(4, "lsf"));
        assert!(of(n, "feed_lsf_for_target") > of(4, "feed_lsf_for_target"), "ash needs a feed with more lime");
    }
    assert_eq!(field(&fires[4], &["feed_lsf_for_target"]), field(data, &["target_lsf"]));
    // Coke is clean or not: with 11% ash it leaves more than the coal whose place it takes.
    assert!(of(2, "ash_kg_per_t") < of(0, "ash_kg_per_t") && of(0, "ash_kg_per_t") < of(3, "ash_kg_per_t"));
}

#[test]
fn a_feed_with_the_told_saturation_gives_the_clinker_that_was_wanted() {
    let first = run("wanted", EXAMPLE, 0);
    let coal = &items(field(&first, &["data", "fires"]))[0];
    let wanted = thousandths(field(coal, &["feed_lsf_for_target"]));
    // Same feed, its lime set to that saturation: 100 CaO = LSF x (2.8 SiO2 + 1.18 Al2O3 + 0.65 Fe2O3).
    let cao = wanted * (280 * 13_500 + 118 * 3_100 + 65 * 2_050) / 10_000_000;
    let feed = EXAMPLE.replace("\"cao\": \"43.0\"", &format!("\"cao\": \"{}.{:03}\"", cao / 1000, cao % 1000));
    assert_ne!(feed, EXAMPLE);
    let again = run("wanted-again", &feed, 0);
    let lsf = thousandths(field(&items(field(&again, &["data", "fires"]))[0], &["lsf"]));
    assert!((lsf - 95_000).abs() <= 100, "{lsf}");
}

/// Worked by hand: 3 GJ/t from a fuel of 30 GJ/t with 20% ash leaves 20 kg per tonne; five oxides fill the clinker.
#[test]
fn an_ash_worked_by_hand() {
    let out = run(
        "hand",
        r#"{"schema":"fconc.kiln.ash.v1","heat_basis":"Gross","heat_gj_per_t":"3","major_pct":"100",
            "feed":{"cao":"70","sio2":"20","al2o3":"6","fe2o3":"4","mgo":"0"},
            "fires":[{"id":"one","fuels":[{"id":"coal","heat_share_pct":"100","gj_per_t":"30","ash_pct":"20",
            "ash":{"cao":"0","sio2":"60","al2o3":"30","fe2o3":"10","mgo":"0"}}]}]}"#,
        0,
    );
    let fire = &items(field(&out, &["data", "fires"]))[0];
    let number = |path: &[&str]| thousandths(field(fire, path));
    assert_eq!(number(&["ash_kg_per_t"]), 20_000);
    // 98 t of feed and 2 t of ash: CaO 68.6, SiO2 19.6 + 1.2, Al2O3 5.88 + 0.6, Fe2O3 3.92 + 0.2.
    for (path, wanted) in [
        (&["clinker", "cao"][..], 68_600),
        (&["clinker", "sio2"], 20_800),
        (&["clinker", "al2o3"], 6_480),
        (&["clinker", "fe2o3"], 4_120),
        (&["lsf"], 100_100),
        (&["sm"], 1_960),
        (&["am"], 1_570),
        (&["phases", "c3s"], 71_800),
        (&["phases", "c2s"], 5_500),
        (&["phases", "c3a"], 10_200),
        (&["phases", "c4af"], 12_500),
        (&["from_ash", "cao_pct"], 0),
    ] {
        assert_eq!(number(path), wanted, "{path:?}");
    }
}

fn exit(case: &str, from: &str, to: &str, status: i32, said: &str) {
    let input = EXAMPLE.replacen(from, to, 1);
    assert_ne!(input, EXAMPLE, "{case} changes nothing");
    let out = run(case, &input, status);
    let words = out.encode();
    assert!(words.contains(said), "{case}: {words}");
}

#[test]
fn a_heat_without_its_basis_is_refused_and_so_is_a_fuel_without_heat_or_ash() {
    for (case, from, to) in [
        ("net", "\"Gross\"", "\"Net\""),
        ("no-basis", "\"heat_basis\": \"Gross\",", ""),
        ("no-heat", "\"gj_per_t\": \"52\",", ""),
        ("no-ash", ",\n          \"ash_pct\": \"0\"", ""),
    ] {
        exit(case, from, to, 3, "FCONC-REF-183");
    }
}

#[test]
fn malformed_questions_are_usage_errors_that_say_what_is_wrong() {
    for (case, from, to, said) in [
        ("schema", "kiln.ash.v1", "kiln.ash.v2", "schema must be"),
        ("coal", "WY-SUB", "WY-LIG", "no coal"),
        ("shares", "\"heat_share_pct\": \"50\"", "\"heat_share_pct\": \"30\"", "add up to 100"),
        ("heat", "\"heat_gj_per_t\": \"4.4\"", "\"heat_gj_per_t\": \"44\"", "from 2 to 12"),
        ("target", "\"target_lsf\": \"95\"", "\"target_lsf\": \"0.95\"", "from 60 to 120"),
        ("oxide", "\"sio2\": \"13.5\"", "\"sio2\": \"0\"", "the feed needs some"),
        ("sum", "\"cao\": \"43.0\"", "\"cao\": \"90\"", "more than 102%"),
        ("ashes", "\"ash_pct\": \"0\"", "\"ash_pct\": \"5\"", "give the ash's oxides"),
        ("twice", "\"Powder River coal\"", "\"Kentucky coal\"", "two fires are called"),
        ("field", "\"target_lsf\"", "\"target\"", "Unknown field"),
        ("negative", "\"mgo\": \"2.0\"", "\"mgo\": \"-2.0\"", "from 0 to 100"),
        ("a-third", "\"4.4\"", "{\"numerator\":\"1\",\"denominator\":\"3\"}", "from 2 to 12"),
        ("long", "\"4.4\"", "\"4.4000000000000000000000000000000000001\"", "too many digits"),
        ("limestone", "\"sio2\": \"13.5\"", "\"sio2\": \"5\"", "from 60 to 150"),
    ] {
        exit(case, from, to, 2, said);
    }
    exit("number", "\"4.4\"", "4.4", 3, "FCONC-REF-175");
}

#[test]
fn the_alkalis_are_told_if_all_of_them_are_known() {
    let salted = EXAMPLE
        .replacen("\"mgo\": \"2.0\"", "\"mgo\": \"2.0\", \"k2o\": \"0.60\", \"na2o\": \"0.10\"", 1)
        .replacen("\"mgo\": \"1.24\"", "\"mgo\": \"1.24\", \"k2o\": \"1.20\", \"na2o\": \"0.70\"", 1);
    let out = run("salted", &salted, 0);
    let fires = items(field(&out, &["data", "fires"]));
    let of = |n: usize, name: &str| thousandths(field(&fires[n], &["alkalis", name]));
    // With gas only the feed brings any, and coal ash is richer in potassium than the feed.
    assert!(of(4, "k2o_pct") > 600 && of(0, "k2o_pct") > of(4, "k2o_pct"));
    for n in 0..5 {
        assert!((of(n, "na2oeq_pct") - of(n, "na2o_pct") - of(n, "k2o_pct") * 658 / 1000).abs() <= 14);
    }
    let plain = run("not-salted", EXAMPLE, 0);
    assert_eq!(field(&items(field(&plain, &["data", "fires"]))[0], &["alkalis"]), &Json::Null);

    let half = salted.replacen(", \"na2o\": \"0.10\"", "", 1);
    assert!(run("half-salted", &half, 2).encode().contains("both k2o and na2o"));
    let ash =
        "\"ash_pct\": \"9\", \"ash\": {\"cao\":\"5\",\"sio2\":\"50\",\"al2o3\":\"25\",\"fe2o3\":\"8\",\"mgo\":\"1\"}";
    let untold = salted.replacen("\"ash_pct\": \"0\"", ash, 1);
    assert_ne!(untold, salted);
    assert!(run("untold", &untold, 2).encode().contains("natural gas"));
}

#[test]
fn a_fuel_that_is_nearly_all_ash_leaves_no_room_for_the_feed() {
    let fuel = "\"gj_per_t\": \"5\", \"ash_pct\": \"60\", \"ash\": {\"cao\":\"20\",\"sio2\":\"40\",\"al2o3\":\"20\",\"fe2o3\":\"10\",\"mgo\":\"10\"}";
    let input = EXAMPLE.replacen("\"gj_per_t\": \"52\",\n          \"ash_pct\": \"0\"", fuel, 1).replacen(
        "\"heat_gj_per_t\": \"4.4\"",
        "\"heat_gj_per_t\": \"12\"",
        1,
    );
    assert!(input.contains("\"60\"") && input.contains("\"12\""));
    // Also when the analysis names other oxides than the five.
    let empty = input.replace(
        "\"20\",\"sio2\":\"40\",\"al2o3\":\"20\",\"fe2o3\":\"10\",\"mgo\":\"10\"",
        "\"0\",\"sio2\":\"0\",\"al2o3\":\"0\",\"fe2o3\":\"0\",\"mgo\":\"0\"",
    );
    assert_ne!(empty, input);
    for (case, input) in [("all-ash", input), ("other-ash", empty)] {
        let out = run(case, &input, 2);
        assert!(out.encode().contains("no room for the feed"), "{case}");
    }
}

#[test]
fn an_endless_fraction_is_rounded_once() {
    let third = EXAMPLE.replacen("\"4.4\"", "{\"numerator\":\"10\",\"denominator\":\"3\"}", 1);
    let near = EXAMPLE.replacen("\"4.4\"", "\"3.3333\"", 1);
    let answer = |case: &str, input: &str| field(&run(case, input, 0), &["data", "fires"]).encode();
    assert_eq!(answer("third", &third), answer("near", &near));
}

#[test]
fn the_schema_names_every_coal_of_the_table() {
    let table = Json::parse(include_str!("../../../archive/twin/clinker.json")).unwrap();
    let out =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["robot-docs", "schema", "FMT-KILN-ASH-IN-1"]).output().unwrap();
    let words = String::from_utf8(out.stdout).unwrap();
    let mut coals = Vec::new();
    for coal in items(field(&table, &["coals"])) {
        let Json::Str(id) = field(coal, &["id"]) else { panic!("a coal without a name") };
        coals.push(id.as_str());
    }
    let named =
        |word: &&str| word.ends_with("-BIT") || word.ends_with("-SUB") || word.ends_with("-LIG") || *word == "PETCOKE";
    let mut said: Vec<_> = words.split(|c: char| !c.is_ascii_uppercase() && c != '-').filter(named).collect();
    said.sort_unstable();
    said.dedup();
    coals.sort_unstable();
    assert_eq!(said, coals);
}
