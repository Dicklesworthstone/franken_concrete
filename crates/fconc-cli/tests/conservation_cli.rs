//! End-to-end conserved scenario replay, exact observations and failure atomicity.

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::NoClaimFlags;
use fconc_core::refusal::RefusalCode;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const CALCINATION: &str = include_str!("../../../fixtures/conservation/calcination_capture.json");
const KILN: &str = include_str!("../../../fixtures/conservation/kiln_carbon.json");
const BIAS: &str = include_str!("../../../fixtures/conservation/observed_scale_bias.json");
static SERIAL: AtomicU64 = AtomicU64::new(0);

struct Input(PathBuf);

impl Input {
    fn new(source: &str) -> Self {
        let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path =
            std::env::temp_dir().join(format!("fconc-conservation-{}-{serial}-{stamp}.json", std::process::id()));
        fs::write(&path, source).unwrap();
        Self(path)
    }

    fn write(&self, value: &Json) {
        fs::write(&self.0, value.encode()).unwrap();
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn run(input: &Input, expected_exit: u8) -> Json {
    let before = fs::read(&input.0).unwrap();
    let result =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["ledger", "audit", "--input"]).arg(&input.0).output().unwrap();
    let stdout = String::from_utf8(result.stdout).unwrap();
    assert_eq!(
        result.status.code(),
        Some(i32::from(expected_exit)),
        "{stdout}\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stderr.is_empty(), "{}", String::from_utf8_lossy(&result.stderr));
    assert_eq!(fs::read(&input.0).unwrap(), before, "read-only audit changed its source");
    let value = Json::parse(stdout.trim()).expect("one complete JSON envelope");
    assert_eq!(value.get("verb"), Some(&Json::str("ledger audit")));
    assert_eq!(value.get("world").unwrap().get("effects_real"), Some(&Json::Bool(false)));
    assert_eq!(value.get("effect_state").unwrap().get("state"), Some(&Json::str("none")));
    let epistemic = value.get("epistemic").unwrap();
    assert_eq!(epistemic.get("decision_grade"), Some(&Json::Bool(false)));
    assert_eq!(NoClaimFlags::verify(epistemic.get("no_claim").unwrap()), Ok(NoClaimFlags));
    assert_eq!(value.get("receipts"), Some(&Json::Arr(vec![])));
    value
}

fn field_mut<'a>(value: &'a mut Json, key: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("object") };
    &mut fields.iter_mut().find(|(name, _)| name == key).unwrap().1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array") };
    values
}

fn items_mut(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(values) = value else { panic!("array") };
    values
}

fn exact(value: &Json, numerator: &str, denominator: &str) {
    assert_eq!(value.get("numerator"), Some(&Json::str(numerator)));
    assert_eq!(value.get("denominator"), Some(&Json::str(denominator)));
}

fn refuse(value: &Json, code: RefusalCode) {
    let input = Input::new(&value.encode());
    let result = run(&input, code.exit());
    assert_eq!(result.get("refusal").unwrap().get("code"), Some(&Json::str(&code.to_string())));
    let data = result.get("data").unwrap();
    assert!(data.get("inventory").is_none(), "failure leaked partial replay inventory");
    assert!(data.get("transitions").is_none(), "failure leaked partial accepted transitions");
}

#[test]
fn calcination_capture_and_all_distinct_balance_kinds_replay_exactly() {
    let input = Input::new(CALCINATION);
    let result = run(&input, 0);
    let data = result.get("data").unwrap();
    assert_eq!(data.get("scope"), Some(&Json::str("SuppliedSimConservation")));
    assert_eq!(data.get("input_digest"), Some(&Json::Str(hash_bytes(CALCINATION.as_bytes()).to_hex())));
    assert_eq!(data.get("writes_performed"), Some(&Json::Bool(false)));
    let transitions = items(data.get("transitions").unwrap());
    assert_eq!(transitions.len(), 3);
    let calcination = &transitions[0];
    assert_eq!(calcination.get("energy_balances_checked"), Some(&Json::str("1")));
    assert_eq!(calcination.get("delivery_reconciliations_checked"), Some(&Json::str("1")));
    assert_eq!(calcination.get("balanced_journal_entries_checked"), Some(&Json::str("1")));
    let elements = items(calcination.get("element_balances").unwrap());
    assert_eq!(elements.len(), 3);
    for element in elements {
        assert_eq!(element.get("opening"), element.get("closing"));
    }
    let carbon = elements.iter().find(|value| value.get("element") == Some(&Json::str("C"))).unwrap();
    exact(carbon.get("closing").unwrap(), "10000000000", "1000869");
    let inventory = items(data.get("inventory").unwrap());
    let stored = inventory.iter().find(|value| value.get("compartment") == Some(&Json::str("Stored"))).unwrap();
    assert_eq!(stored.get("species"), Some(&Json::str("CO2")));
    exact(stored.get("moles").unwrap(), "10000000000", "1000869");
}

/// The expected fractions were worked out in Python from a well-mixed gas, not by this program.
#[test]
fn a_kilns_carbon_is_told_by_state_and_its_co2_by_origin() {
    assert_eq!(run(&Input::new(CALCINATION), 0).get("data").unwrap().get("carbon"), Some(&Json::Null));
    let result = run(&Input::new(KILN), 0);
    let carbon = result.get("data").unwrap().get("carbon").unwrap();
    exact(carbon.get("total").unwrap(), "4443959", "20000");
    let text = |row: &Json, key: &str| match row.get(key) {
        Some(Json::Str(text)) => text.clone(),
        other => panic!("{key}: {other:?}"),
    };
    let mass = |row: &Json| {
        let mass = row.get("mass").unwrap();
        assert_eq!(mass.get("unit"), Some(&Json::str("kg")));
        format!("{}/{}", text(mass, "numerator"), text(mass, "denominator"))
    };
    let states: Vec<_> =
        items(carbon.get("states").unwrap()).iter().map(|row| (text(row, "state"), mass(row))).collect();
    let want = [
        ("clinker", "120107/250000"),
        ("gas", "5645029/50000"),
        ("stored", "1080963/10000"),
        ("product:ckd", "360321/500000"),
    ];
    assert_eq!(states, want.map(|(state, mass)| (state.to_owned(), mass.to_owned())));
    let flows: Vec<_> = items(carbon.get("flows").unwrap())
        .iter()
        .map(|row| (text(row, "dir"), text(row, "origin"), mass(row)))
        .collect();
    let want = [
        ("captured", "process_raw_carbonate", "5017083/20000"),
        ("captured", "fossil_fuel", "2904627/20000"),
        ("captured", "biogenic_fuel", "88019/10000"),
        ("emitted", "process_raw_carbonate", "5017083/20000"),
        ("emitted", "fossil_fuel", "2904627/20000"),
        ("emitted", "biogenic_fuel", "88019/10000"),
        ("stored", "process_raw_carbonate", "45153747/184000"),
        ("stored", "fossil_fuel", "26141643/184000"),
        ("stored", "biogenic_fuel", "792171/92000"),
        ("leaked", "process_raw_carbonate", "5017083/920000"),
        ("leaked", "fossil_fuel", "2904627/920000"),
        ("leaked", "biogenic_fuel", "88019/460000"),
    ];
    assert_eq!(flows, want.map(|(dir, origin, mass)| (dir.to_owned(), origin.to_owned(), mass.to_owned())));

    // Without the origin of one fuel nothing is reported, and an unknown origin is no origin.
    let mut source = Json::parse(KILN).unwrap();
    let Json::Obj(origins) = field_mut(field_mut(&mut source, "carbon"), "origins") else { panic!("origins") };
    origins.retain(|(name, _)| name != "burn-coal");
    refuse(&source, RefusalCode::BasisMismatch);
    let mut source = Json::parse(KILN).unwrap();
    *field_mut(field_mut(field_mut(&mut source, "carbon"), "origins"), "burn-coal") = Json::str("unknown");
    refuse(&source, RefusalCode::BasisMismatch);
}

#[test]
fn observations_preserve_scale_bias_and_keep_rounding_separate() {
    let result = run(&Input::new(CALCINATION), 0);
    let observations = items(result.get("data").unwrap().get("observations").unwrap());
    assert_eq!(observations.len(), 2);
    exact(observations[0].get("raw_residual").unwrap(), "7", "1");
    exact(observations[0].get("physical_residual").unwrap(), "7", "1");
    let raw_inputs = items(observations[0].get("inputs").unwrap());
    exact(raw_inputs[0].get("raw").unwrap(), "1007", "1");
    assert_eq!(observations[0].get("attribution").unwrap().get("reason"), Some(&Json::str("NonIdentifiable")));
    exact(observations[1].get("raw_residual").unwrap(), "-1", "2");
    exact(observations[1].get("quantization_contribution").unwrap(), "-1", "2");
    exact(observations[1].get("physical_residual").unwrap(), "0", "1");
}

#[test]
fn changed_source_at_the_same_path_changes_both_digest_and_anchor() {
    let input = Input::new(BIAS);
    let before = run(&input, 0);
    let mut source = Json::parse(BIAS).unwrap();
    let observations = items_mut(field_mut(&mut source, "observations"));
    let inputs = items_mut(field_mut(&mut observations[0], "inputs"));
    *field_mut(&mut inputs[0], "raw") = Json::str("1008");
    input.write(&source);
    let after = run(&input, 0);
    assert_ne!(before.get("data").unwrap().get("input_digest"), after.get("data").unwrap().get("input_digest"));
    assert_ne!(before.get("anchor").unwrap().get("data_hash"), after.get("anchor").unwrap().get("data_hash"));
    let observations = items(after.get("data").unwrap().get("observations").unwrap());
    exact(observations[0].get("physical_residual").unwrap(), "8", "1");
}

#[test]
fn missing_product_deleted_carbon_and_unbalanced_reaction_are_complete_refusals() {
    let mut source = Json::parse(CALCINATION).unwrap();
    let transitions = items_mut(field_mut(&mut source, "transitions"));
    items_mut(field_mut(&mut transitions[0], "closing")).pop();
    refuse(&source, RefusalCode::ConservationViolation);
    let mut source = Json::parse(CALCINATION).unwrap();
    let transitions = items_mut(field_mut(&mut source, "transitions"));
    let closing = items_mut(field_mut(&mut transitions[2], "closing"));
    *field_mut(&mut closing[1], "moles") = Json::str("0");
    refuse(&source, RefusalCode::ConservationViolation);
    let mut source = Json::parse(CALCINATION).unwrap();
    let species = items_mut(field_mut(&mut source, "species"));
    *field_mut(field_mut(&mut species[0], "atoms"), "O") = Json::str("2");
    refuse(&source, RefusalCode::ConservationViolation);
}

#[test]
fn mixed_heating_basis_and_imbalanced_posting_refuse_without_material_output() {
    let mut source = Json::parse(CALCINATION).unwrap();
    let transitions = items_mut(field_mut(&mut source, "transitions"));
    let energy = items_mut(field_mut(&mut transitions[0], "energy"));
    let inputs = items_mut(field_mut(&mut energy[0], "inputs"));
    *field_mut(&mut inputs[0], "basis") = Json::str("LHV");
    refuse(&source, RefusalCode::BasisMismatch);
    let mut source = Json::parse(CALCINATION).unwrap();
    let transitions = items_mut(field_mut(&mut source, "transitions"));
    let journals = items_mut(field_mut(&mut transitions[0], "journals"));
    let postings = items_mut(field_mut(&mut journals[0], "postings"));
    *field_mut(&mut postings[1], "credit") = Json::str("99");
    refuse(&source, RefusalCode::ConservationViolation);
}

#[test]
fn forged_rounding_and_attempted_causal_attribution_are_distinct_refusals() {
    let mut source = Json::parse(CALCINATION).unwrap();
    let receipts = items_mut(field_mut(&mut source, "quantizations"));
    *field_mut(&mut receipts[0], "residual") = Json::str("0.5");
    refuse(&source, RefusalCode::QuantizationUnreceipted);
    let mut source = Json::parse(CALCINATION).unwrap();
    let observations = items_mut(field_mut(&mut source, "observations"));
    let inputs = items_mut(field_mut(&mut observations[1], "inputs"));
    *field_mut(&mut inputs[0], "raw") = Json::str("101");
    refuse(&source, RefusalCode::QuantizationAsPhysicalResidual);
    let mut source = Json::parse(BIAS).unwrap();
    let observations = items_mut(field_mut(&mut source, "observations"));
    let Json::Obj(fields) = &mut observations[0] else { panic!("observation") };
    fields.push(("attribution".into(), Json::str("field water")));
    refuse(&source, RefusalCode::NonIdentifiable);
}

#[test]
fn duplicate_event_and_noncanonical_exact_input_are_rejected() {
    let mut source = Json::parse(CALCINATION).unwrap();
    let transitions = items_mut(field_mut(&mut source, "transitions"));
    let duplicate = transitions[0].get("cause").unwrap().clone();
    *field_mut(&mut transitions[1], "cause") = duplicate;
    refuse(&source, RefusalCode::IdReuse);
    let mut source = Json::parse(CALCINATION).unwrap();
    let opening = items_mut(field_mut(&mut source, "opening"));
    *field_mut(&mut opening[0], "moles") =
        Json::obj(vec![("numerator", Json::str("2")), ("denominator", Json::str("2"))]);
    refuse(&source, RefusalCode::NonCanonicalExactInteger);
}

#[test]
fn an_unknown_adjustment_field_is_not_silently_accepted() {
    let mut source = Json::parse(CALCINATION).unwrap();
    let transitions = items_mut(field_mut(&mut source, "transitions"));
    let Json::Obj(fields) = &mut transitions[0] else { panic!("transition") };
    fields.push(("plug_adjustment".into(), Json::str("1")));
    let result = run(&Input::new(&source.encode()), 2);
    assert!(result.get("data").unwrap().get("inventory").is_none());
}
