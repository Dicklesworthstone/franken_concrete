//! `rawmix clinker`: the cheapest raw mix for a wanted clinker (plan §44.46, BD-133).
use fconc_core::gaterec::json::Json;
use std::path::Path;
use std::process::Command;

const EXAMPLE: &str = include_str!("../../../fixtures/rawmix/clinker.json");
/// Questions and answers of `tools/twin/clinker_mix.py`, which has a solver of its own: the example, five odd ones and
/// twelve drawn at random.
const ANSWERS: &str = include_str!("../../../fixtures/rawmix/clinker_answers.json");

fn run(case: &str, input: &str, status: i32) -> Json {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("rawmix-clinker-{case}.json"));
    std::fs::write(&path, input).unwrap();
    let out =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["rawmix", "clinker", "--input"]).arg(path).output().unwrap();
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

fn words(v: &Json) -> &str {
    match v {
        Json::Str(text) => text,
        other => panic!("{} is no text", other.encode()),
    }
}

#[test]
fn the_program_finds_the_recipes_that_another_solver_finds() {
    let known = Json::parse(ANSWERS).unwrap();
    let (mut mixes, mut none) = (0, 0);
    for (n, one) in items(&known).iter().enumerate() {
        let wanted = items(field(one, &["fires"]));
        let some = wanted.iter().any(|fire| field(fire, &["feasible"]) == &Json::Bool(true));
        let out = run(&format!("known-{n}"), &field(one, &["question"]).encode(), if some { 0 } else { 3 });
        if some {
            assert_eq!(field(&out, &["data", "fires"]), field(one, &["fires"]), "question {n}");
            mixes += 1;
            continue;
        }
        // No fire has a mix: the refusal names the limits, and where each of them alone would let one through.
        none += 1;
        assert_eq!(field(&out, &["refusal", "code"]), &Json::str("FCONC-REF-454"), "question {n}");
        let said = words(field(&out, &["refusal", "what"]));
        for fire in wanted {
            for row in items(field(fire, &["conflict"])) {
                let limit = words(field(row, &["limit"]));
                let told = match field(row, &["enough_alone"]) {
                    Json::Null => format!("{limit} cannot mend it alone"),
                    value => format!("{limit} alone would do at {}", words(value)),
                };
                assert!(said.contains(&told), "question {n}: {told} is not in {said}");
            }
        }
    }
    assert!(mixes > 5 && none > 2, "{mixes} and {none}");
}

#[test]
fn a_recipe_uses_up_no_more_than_there_is_and_costs_what_it_says() {
    let out = run("sums", EXAMPLE, 0);
    let tenths = |v: &Json| words(v).replace('.', "").parse::<i64>().unwrap();
    let prices = [12, 9, 5, 18, 14];
    for fire in items(field(&out, &["data", "fires"])) {
        let recipe = items(field(fire, &["recipe"]));
        let cost: i64 = recipe.iter().zip(prices).map(|(row, usd)| tenths(field(row, &["dry_t"])) * usd).sum();
        let told = words(field(fire, &["usd"])).parse::<i64>().unwrap();
        // Five amounts, each rounded to a tenth of a tonne.
        assert!((cost - 10 * told).abs() <= 40, "{cost} and {told}");
        for (row, stock) in recipe.iter().zip([6_000, 25_000, 60_000, 4_000, 4_000]) {
            assert!(tenths(field(row, &["dry_t"])) <= 10 * stock);
        }
    }
}

fn exit(case: &str, from: &str, to: &str, status: i32, said: &str) {
    let input = EXAMPLE.replacen(from, to, 1);
    assert_ne!(input, EXAMPLE, "{case} changes nothing");
    let words = run(case, &input, status).encode();
    assert!(words.contains(said), "{case}: {words}");
}

#[test]
fn a_basis_or_a_pile_without_papers_is_refused() {
    for (case, from, to, code) in [
        ("basis", "OvenDryMassPercent", "LossFreeMassPercent", "FCONC-REF-177"),
        ("convention", "Uncorrected_2.8S_1.18A_0.65F", "Corrected", "FCONC-REF-177"),
        ("ignition", "sim-assay-1", "", "FCONC-REF-177"),
        ("custody", "sim-receipt-1", " ", "FCONC-REF-179"),
        ("heat", "\"Gross\"", "\"Net\"", "FCONC-REF-183"),
        ("number", "\"30000\"", "30000", "FCONC-REF-175"),
    ] {
        exit(case, from, to, 3, code);
    }
    let (head, tail) = EXAMPLE.split_once("\"members\": [").unwrap();
    let fires = tail.find("\"fires\"").unwrap();
    let empty = format!("{head}\"members\": [], {}", &tail[fires..]);
    assert!(run("no-members", &empty, 3).encode().contains("FCONC-REF-178"));
}

#[test]
fn malformed_questions_are_usage_errors_that_say_what_is_wrong() {
    let assay = "{\"lot\": \"sand\", \"cao\": \"0.87\"";
    for (case, from, to, said) in [
        ("schema", "rawmix.clinker.v1", "rawmix.solve.v1", "schema must be"),
        ("window", "\"low\": \"94\"", "\"low\": \"99\"", "low above its high"),
        ("clinker", "\"30000\"", "\"0.5\"", "from 1 to 1000000000"),
        ("price", "\"usd_per_dry_t\": \"12\"", "\"usd_per_dry_t\": \"-12\"", "usd_per_dry_t"),
        ("twice", "\"id\": \"sand\"", "\"id\": \"quarry stone\"", "an id of its own"),
        ("other-lot", assay, "{\"lot\": \"gravel\", \"cao\": \"0.87\"", "has no assay of lot"),
        ("sum", assay, "{\"lot\": \"sand\", \"cao\": \"10.87\"", "more than 102%"),
        (
            "water",
            "{\"lot\": \"sand\", \"cao\": \"0.87\", \"sio2\": \"93.70\"",
            "{\"lot\": \"sand\", \"cao\": \"0.87\", \"sio2\": \"3.70\"",
            "at least 10%",
        ),
        ("half-salts", "\"k2o\": \"2.57\", ", "", "both k2o and na2o"),
        ("no-salts", "\"k2o\": \"2.57\", \"na2o\": \"0.38\", ", "", "needs its analysis in every assay"),
        ("sulfur", "\"clinker_mgo_pct\"", "\"feed_cl_pct\"", "needs its analysis in every assay"),
        ("limit", "\"clinker_mgo_pct\"", "\"clinker_tio2_pct\"", "Unknown field"),
        ("member", "\"July 2006\"", "\"April 2006\"", "two members"),
        (
            "support",
            "one sample of each material (D. W. Swart, thesis, Auburn University, 2007, tables 4.1 and 4.3, burn 1)",
            " ",
            "support of its samples",
        ),
        ("year", "\"2026\"", "\"0\"", "nominal_usd_year"),
        ("coal", "WY-SUB", "WY-LIG", "no coal"),
    ] {
        exit(case, from, to, 2, said);
    }
    // An ash without its alkalis cannot be held against a limit on them.
    let ash =
        "\"ash_pct\": \"9\", \"ash\": {\"cao\":\"5\",\"sio2\":\"50\",\"al2o3\":\"25\",\"fe2o3\":\"8\",\"mgo\":\"1\"}";
    exit("salty-ash", "\"ash_pct\": \"0\"", ash, 2, "of the ash of every fuel of fire");
}

/// Two stones and gas, worked by hand: lime at 50% CaO and clay with 198.1% of lime at a saturation of 100.
#[test]
fn a_mix_worked_by_hand() {
    let out = run(
        "hand",
        r#"{"schema":"fconc.rawmix.clinker.v1","basis":"OvenDryMassPercent","lsf_convention":"Uncorrected_2.8S_1.18A_0.65F",
            "heat_basis":"Gross","heat_gj_per_t":"4","major_pct":"100","nominal_usd_year":"2026","clinker_t":"1000",
            "windows":{"lsf":{"low":"90","high":"95"},"sm":{"low":"1","high":"3"},"am":{"low":"1","high":"3"}},
            "lots":[{"id":"L","available_dry_t":"9000","usd_per_dry_t":"4","custody":"a","loi_ref":"b"},
                    {"id":"C","available_dry_t":"9000","usd_per_dry_t":"10","custody":"c","loi_ref":"d"}],
            "members":[{"id":"m","support":"s","assays":[
                {"lot":"C","cao":"0","sio2":"60","al2o3":"20","fe2o3":"10","mgo":"0"},
                {"lot":"L","cao":"50","sio2":"0","al2o3":"0","fe2o3":"0","mgo":"0"}]}],
            "fires":[{"id":"gas","fuels":[{"id":"gas","heat_share_pct":"100","gj_per_t":"52","ash_pct":"0"}]}]}"#,
        0,
    );
    // 1.88195 t of lime to a tonne of clay: 3.7639 t of L and 2.78195 t of clinker, for (4 x 3.7639 + 10) dollars.
    let fire = &items(field(&out, &["data", "fires"]))[0];
    let recipe = items(field(fire, &["recipe"]));
    assert_eq!(field(&recipe[0], &["dry_kg_per_t"]), &Json::str("1353.0"));
    assert_eq!(field(&recipe[1], &["dry_t"]), &Json::str("359.5"));
    assert_eq!(field(fire, &["usd_per_t"]), &Json::str("9.006"));
    assert_eq!(field(fire, &["usd"]), &Json::str("9006"));
    let member = &items(field(fire, &["members"]))[0];
    assert_eq!(field(member, &["alone_usd_per_t"]), &Json::str("9.006"));
    assert_eq!(field(member, &["lsf"]), &Json::str("95.0"));
    assert_eq!(field(member, &["feed", "lsf"]), &Json::str("95.0"));
    assert_eq!((field(member, &["alkalis"]), field(member, &["feed", "so3_pct"])), (&Json::Null, &Json::Null));
    let worth = items(field(fire, &["worth"]));
    assert_eq!(worth.len(), 1);
    assert_eq!(field(&worth[0], &["limit"]), &Json::str("windows.lsf.high"));
    assert_eq!(field(&worth[0], &["loosened_to"]), &Json::str("96.0"));
}
