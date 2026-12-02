//! Exercise the public calculator routes, exact wire quantities and refusals.
use fconc_core::gaterec::json::Json;
use fconc_wire::verbs::Verb;
use std::process::Command;

fn run(args: &[&str], exit: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(exit), "{args:?}: {text}");
    Json::parse(text.trim()).unwrap()
}
fn q(data: &Json, key: &str, n: &str, d: &str, unit: &str) {
    let value = data.get(key).unwrap();
    assert_eq!(value.get("numerator"), Some(&Json::str(n)), "{key}");
    assert_eq!(value.get("denominator"), Some(&Json::str(d)), "{key}");
    assert_eq!(value.get("unit"), Some(&Json::str(unit)), "{key}");
}
fn example(verb: Verb) -> Vec<&'static str> {
    verb.spec().examples[0].split_whitespace().skip(1).collect()
}

#[test]
fn clinker_routes_return_distinct_reporting_and_physical_terms() {
    let mut args = example(Verb::KilnClinker);
    let env = run(&args, 0);
    let result = env.get("data").unwrap().get("result").unwrap();
    q(result, "process_factor", "52663", "100000", "t_CO2/t_clinker");
    assert!(result.get("gross_co2").is_none());
    args[3] = "carbonate-model";
    let env = run(&args, 0);
    let result = env.get("data").unwrap().get("result").unwrap();
    assert!(result.get("process_factor").is_none());
    for name in ["gross_co2", "calcite_reaction_heat", "magnesite_reaction_heat"] {
        assert!(result.get(name).is_some());
    }
    *args.last_mut().unwrap() = "2";
    assert!(run(&args, 8).encode().contains("FCONC-REF-184"));
}

#[test]
fn physical_capture_partitions_the_generated_gas() {
    let args = example(Verb::KilnCalcine);
    let env = run(&args, 0);
    let data = env.get("data").unwrap();
    let gas = data.get("co2").unwrap();
    q(gas, "gross", "88019", "2000", "kg");
    q(gas, "stack", "88019", "4000", "kg");
    q(gas, "stored", "88019", "4000", "kg");
    q(data.get("solids").unwrap(), "unreacted_calcite", "0", "1", "kg");
}

#[test]
fn batch_dosage_and_phase_inventory_follow_distinct_events() {
    let mut args = example(Verb::BatchWater);
    let env = run(&args, 0);
    let data = env.get("data").unwrap();
    q(data, "dosage_w_cm", "9", "20", "kg/kg");
    q(data, "aggregate_correction", "20", "1", "kg");
    q(data, "total_water", "200", "1", "kg");
    q(data.get("phases").unwrap(), "mobile", "170", "1", "kg");
    *args.last_mut().unwrap() = "bind:10;field:R1:buyer:8;field:R1:buyer:8;evaporate:1";
    let env = run(&args, 0);
    let data = env.get("data").unwrap();
    q(data, "dosage_w_cm", "47", "100", "kg/kg");
    q(data, "total_water", "208", "1", "kg");
    q(data.get("phases").unwrap(), "mobile", "177", "1", "kg");
    *args.last_mut().unwrap() = "bind:181";
    assert!(run(&args, 3).encode().contains("FCONC-REF-226"));
}

#[test]
fn delayed_uptake_keeps_the_ssd_dosage_and_missing_sources_are_refused() {
    let mut args = example(Verb::BatchWater);
    let pos = args.iter().position(|word| *word == "--aggregates").unwrap();
    args[pos + 1] = "1000:0.01:0.02";
    let pos = args.iter().position(|word| *word == "--uptake").unwrap();
    args[pos + 1] = "delayed";
    *args.last_mut().unwrap() = "uptake:1:6";
    let env = run(&args, 0);
    let data = env.get("data").unwrap();
    q(data, "dosage_w_cm", "3", "8", "kg/kg");
    q(data.get("phases").unwrap(), "mobile", "154", "1", "kg");
    q(data.get("phases").unwrap(), "absorbed", "16", "1", "kg");
    let start = args.iter().position(|word| *word == "--ice-kg").unwrap();
    args.drain(start..start + 2);
    assert!(run(&args, 3).encode().contains("FCONC-REF-198"));
}
