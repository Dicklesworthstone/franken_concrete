//! End-to-end investigation graphs, retained observations and scoped outside determinations.

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::NoClaimFlags;
use fconc_core::refusal::RefusalCode;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const NO_CORE: &str = include_str!("../../../fixtures/quality/investigation_no_core.json");
const CORES: &str = include_str!("../../../fixtures/quality/investigation_cores.json");
const FOLLOW_UP: &str = include_str!("../../../fixtures/quality/investigation_follow_up.json");
static SERIAL: AtomicU64 = AtomicU64::new(0);

struct Input(PathBuf);

impl Input {
    fn new(source: &str) -> Self {
        let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path =
            std::env::temp_dir().join(format!("fconc-investigation-{}-{serial}-{stamp}.json", std::process::id()));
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
    let result = Command::new(env!("CARGO_BIN_EXE_fconc"))
        .args(["quality", "investigate", "--input"])
        .arg(&input.0)
        .output()
        .unwrap();
    let stdout = String::from_utf8(result.stdout).unwrap();
    assert_eq!(
        result.status.code(),
        Some(i32::from(expected_exit)),
        "{stdout}\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stderr.is_empty(), "{}", String::from_utf8_lossy(&result.stderr));
    assert_eq!(fs::read(&input.0).unwrap(), before, "read-only investigation changed the scenario");
    let value = Json::parse(stdout.trim()).expect("one complete envelope");
    assert_eq!(value.get("verb"), Some(&Json::str("quality investigate")));
    assert_eq!(value.get("world").unwrap().get("effects_real"), Some(&Json::Bool(false)));
    assert_eq!(value.get("effect_state").unwrap().get("state"), Some(&Json::str("none")));
    assert_eq!(value.get("receipts"), Some(&Json::Arr(vec![])));
    let epistemic = value.get("epistemic").unwrap();
    assert_eq!(epistemic.get("decision_grade"), Some(&Json::Bool(false)));
    assert_eq!(NoClaimFlags::verify(epistemic.get("no_claim").unwrap()), Ok(NoClaimFlags));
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

fn event_mut<'a>(value: &'a mut Json, action: &str) -> &'a mut Json {
    items_mut(field_mut(value, "events"))
        .iter_mut()
        .find(|event| event.get("action") == Some(&Json::str(action)))
        .unwrap()
}

fn node<'a>(data: &'a Json, branch: &str) -> &'a Json {
    items(data.get("branches").unwrap()).iter().find(|node| node.get("branch") == Some(&Json::str(branch))).unwrap()
}

fn exact(value: &Json, numerator: &str, denominator: &str) {
    assert_eq!(value.get("numerator"), Some(&Json::str(numerator)));
    assert_eq!(value.get("denominator"), Some(&Json::str(denominator)));
    assert_eq!(value.get("unit"), Some(&Json::str("psi")));
}

fn refuse(value: &Json, code: RefusalCode) {
    let result = run(&Input::new(&value.encode()), code.exit());
    assert_eq!(result.get("refusal").unwrap().get("code"), Some(&Json::str(&code.to_string())));
    let data = result.get("data").unwrap();
    assert!(data.get("case_scope").is_none(), "failed replay emitted partial case state");
    assert!(data.get("branches").is_none(), "failed replay emitted partially resolved branches");
    assert!(data.get("core_assessment").is_none(), "failed replay emitted partial core assessment");
}

#[test]
fn calculation_route_closes_with_complete_original_evidence_and_no_core_set() {
    let result = run(&Input::new(NO_CORE), 0);
    let data = result.get("data").unwrap();
    assert_eq!(data.get("scope"), Some(&Json::str("SuppliedSimInvestigation")));
    assert_eq!(data.get("input_digest"), Some(&Json::Str(hash_bytes(NO_CORE.as_bytes()).to_hex())));
    assert_eq!(data.get("writes_performed"), Some(&Json::Bool(false)));
    assert_eq!(data.get("status"), Some(&Json::str("Closed")));
    assert_eq!(data.get("core_assessment"), Some(&Json::Null));
    assert_eq!(data.get("pending_mandatory"), Some(&Json::Arr(vec![])));
    assert_eq!(data.get("supplied"), Some(&Json::parse(NO_CORE).unwrap()));
    assert_eq!(node(data, "Cores").get("applicability"), Some(&Json::str("Inapplicable")));
    assert_eq!(node(data, "ComparativeNdt").get("state"), Some(&Json::str("Skipped")));
    assert_eq!(node(data, "Closure").get("state"), Some(&Json::str("Resolved")));
    let original = data.get("original_test").unwrap();
    exact(original.get("mean").unwrap(), "3499", "1");
    assert_eq!(items(original.get("specimens").unwrap()).len(), 2);
    assert_eq!(data.get("event_count"), Some(&Json::str("4")));
}

#[test]
fn complete_core_route_retains_exact_inclusive_predicates_and_explicit_disposition() {
    let result = run(&Input::new(CORES), 0);
    let data = result.get("data").unwrap();
    assert_eq!(data.get("status"), Some(&Json::str("Closed")));
    assert_eq!(node(data, "ComparativeNdt").get("state"), Some(&Json::str("Resolved")));
    assert_eq!(data.get("core_disposition"), Some(&Json::str("NoFurtherAction")));
    let core = data.get("core_assessment").unwrap();
    assert_eq!(core.get("measurand"), Some(&Json::str("InPlaceCore")));
    exact(core.get("mean").unwrap(), "3400", "1");
    exact(core.get("minimum").unwrap(), "3000", "1");
    assert_eq!(core.get("mean_meets_threshold"), Some(&Json::Bool(true)));
    assert_eq!(core.get("minimum_meets_threshold"), Some(&Json::Bool(true)));
    assert_eq!(items(core.get("cores").unwrap()).len(), 3);
    assert_eq!(data.get("original_test").unwrap().get("measurand"), Some(&Json::str("StandardCuredAcceptance")));
}

#[test]
fn follow_up_and_remediation_do_not_replace_the_original_low_core_set() {
    let result = run(&Input::new(FOLLOW_UP), 0);
    let data = result.get("data").unwrap();
    assert_eq!(data.get("status"), Some(&Json::str("Closed")));
    assert_eq!(data.get("core_disposition"), Some(&Json::str("AdditionalTestsRequired")));
    assert_eq!(data.get("follow_up_disposition"), Some(&Json::str("RemediationRequired")));
    for branch in ["AdditionalTests", "Remediation", "Closure"] {
        assert_eq!(node(data, branch).get("state"), Some(&Json::str("Resolved")));
    }
    let core = data.get("core_assessment").unwrap();
    exact(core.get("mean").unwrap(), "9500", "3");
    exact(core.get("minimum").unwrap(), "2500", "1");
    assert_eq!(core.get("mean_meets_threshold"), Some(&Json::Bool(false)));
    assert_eq!(core.get("minimum_meets_threshold"), Some(&Json::Bool(false)));
    assert_eq!(data.get("event_count"), Some(&Json::str("7")));
}

#[test]
fn an_open_case_reports_the_actual_outstanding_work() {
    let mut source = Json::parse(CORES).unwrap();
    items_mut(field_mut(&mut source, "events")).truncate(2);
    let result = run(&Input::new(&source.encode()), 0);
    let data = result.get("data").unwrap();
    assert_eq!(data.get("status"), Some(&Json::str("Open")));
    assert_eq!(data.get("pending_mandatory"), Some(&Json::Arr(vec![Json::str("Cores"), Json::str("Closure")])));
    assert_eq!(data.get("core_assessment"), Some(&Json::Null));
}

#[test]
fn invalidating_a_test_retains_every_original_observation() {
    let mut source = Json::parse(NO_CORE).unwrap();
    let events = items_mut(field_mut(&mut source, "events"));
    let closure = events.last().unwrap().clone();
    events.truncate(1);
    *field_mut(&mut events[0], "finding") = Json::str("TestInvalidated");
    events.push(closure);
    let result = run(&Input::new(&source.encode()), 0);
    let data = result.get("data").unwrap();
    assert_eq!(data.get("status"), Some(&Json::str("Closed")));
    assert_eq!(data.get("validity_finding"), Some(&Json::str("TestInvalidated")));
    assert_eq!(data.get("core_assessment"), Some(&Json::Null));
    exact(data.get("original_test").unwrap().get("mean").unwrap(), "3499", "1");
    assert_eq!(items(data.get("original_test").unwrap().get("specimens").unwrap()).len(), 2);
}

#[test]
fn identical_retries_are_idempotent_even_after_closure_but_replacement_is_refused() {
    for fixture in [NO_CORE, CORES, FOLLOW_UP] {
        let mut source = Json::parse(fixture).unwrap();
        let events = items_mut(field_mut(&mut source, "events"));
        let repeated = events.clone();
        let count = repeated.len();
        events.extend(repeated);
        let result = run(&Input::new(&source.encode()), 0);
        let trace = items(result.get("data").unwrap().get("trace").unwrap());
        assert!(trace[count..].iter().all(|row| row.get("changed") == Some(&Json::Bool(false))));
    }
    let mut source = Json::parse(NO_CORE).unwrap();
    let events = items_mut(field_mut(&mut source, "events"));
    let mut replacement = events[0].clone();
    *field_mut(&mut replacement, "finding") = Json::str("TestInvalidated");
    events.push(replacement);
    refuse(&source, RefusalCode::DeterminationOutOfScope);
}

#[test]
fn mandatory_branches_and_closing_determinations_cannot_be_omitted() {
    let mut source = Json::parse(CORES).unwrap();
    let events = items_mut(field_mut(&mut source, "events"));
    let closure = events.last().unwrap().clone();
    events.truncate(2);
    events.push(closure);
    refuse(&source, RefusalCode::ApplicableObligationSkipped);

    let mut source = Json::parse(FOLLOW_UP).unwrap();
    items_mut(field_mut(&mut source, "events")).retain(|event| event.get("action") != Some(&Json::str("remediation")));
    refuse(&source, RefusalCode::ApplicableObligationSkipped);

    let mut source = Json::parse(NO_CORE).unwrap();
    *field_mut(event_mut(&mut source, "close"), "determination") = Json::Null;
    refuse(&source, RefusalCode::BranchWithoutDetermination);

    let mut source = Json::parse(NO_CORE).unwrap();
    *field_mut(event_mut(&mut source, "skip"), "branch") = Json::str("Closure");
    refuse(&source, RefusalCode::ApplicableObligationSkipped);
}

#[test]
fn every_scope_axis_and_supporting_claim_are_checked() {
    for field in ["protocol", "version", "graph", "test", "element"] {
        let mut source = Json::parse(NO_CORE).unwrap();
        let determination = field_mut(event_mut(&mut source, "validity"), "determination");
        let scope = field_mut(determination, "scope");
        *field_mut(scope, field) = Json::str(if field == "version" { "2" } else { "another-case" });
        refuse(&source, RefusalCode::DeterminationOutOfScope);
    }
    let mut source = Json::parse(NO_CORE).unwrap();
    let determination = field_mut(event_mut(&mut source, "validity"), "determination");
    *field_mut(determination, "branch") = Json::str("Closure");
    refuse(&source, RefusalCode::DeterminationOutOfScope);

    let mut source = Json::parse(NO_CORE).unwrap();
    let determination = field_mut(event_mut(&mut source, "structural"), "determination");
    *field_mut(determination, "evidence") = Json::Arr(vec![Json::str("unrelated-evidence")]);
    refuse(&source, RefusalCode::DeterminationOutOfScope);
}

#[test]
fn acceptance_specimens_cannot_be_relabelled_as_cores_or_core_reports_dropped() {
    let mut source = Json::parse(CORES).unwrap();
    let cores = items_mut(field_mut(event_mut(&mut source, "cores"), "cores"));
    *field_mut(&mut cores[0], "specimen") = Json::str("cylinder-1");
    refuse(&source, RefusalCode::MeasurandMismatch);

    let mut source = Json::parse(CORES).unwrap();
    let determination = field_mut(event_mut(&mut source, "cores"), "determination");
    items_mut(field_mut(determination, "evidence")).pop();
    refuse(&source, RefusalCode::DeterminationOutOfScope);
}

#[test]
fn passing_individual_tests_and_wrong_ages_do_not_open_deficiency_cases() {
    let mut source = Json::parse(NO_CORE).unwrap();
    let specimens = items_mut(field_mut(field_mut(&mut source, "test"), "specimens"));
    for specimen in specimens {
        *field_mut(specimen, "strength_psi") = Json::str("3950");
    }
    refuse(&source, RefusalCode::TestAssemblyInvalid);

    let mut source = Json::parse(NO_CORE).unwrap();
    *field_mut(field_mut(&mut source, "test"), "age_days") = Json::str("27");
    refuse(&source, RefusalCode::AgeNotProtocolAge);
}

#[test]
fn strict_inputs_refuse_unknown_fields_duplicate_keys_and_noncanonical_exact_values() {
    let mut source = Json::parse(NO_CORE).unwrap();
    let Json::Obj(fields) = event_mut(&mut source, "close") else { panic!("event") };
    fields.push(("force".into(), Json::Bool(true)));
    run(&Input::new(&source.encode()), 2);

    let mut source = Json::parse(NO_CORE).unwrap();
    *field_mut(field_mut(&mut source, "protocol"), "version") = Json::Int(1);
    refuse(&source, RefusalCode::NonCanonicalExactInteger);

    let duplicated = NO_CORE.replacen("\"schema\":", "\"schema\": \"duplicate\", \"schema\":", 1);
    let result = run(&Input::new(&duplicated), RefusalCode::NonCanonicalExactInteger.exit());
    assert_eq!(
        result.get("refusal").unwrap().get("code"),
        Some(&Json::str(&RefusalCode::NonCanonicalExactInteger.to_string()))
    );
}

#[test]
fn file_changes_bind_both_source_and_envelope_even_when_the_case_path_is_unchanged() {
    let input = Input::new(NO_CORE);
    let before = run(&input, 0);
    let mut source = Json::parse(NO_CORE).unwrap();
    let determination = field_mut(event_mut(&mut source, "close"), "determination");
    *field_mut(determination, "rationale") = Json::str("A changed supplied closing rationale.");
    input.write(&source);
    let after = run(&input, 0);
    assert_ne!(before.get("data").unwrap().get("input_digest"), after.get("data").unwrap().get("input_digest"));
    assert_ne!(before.get("anchor").unwrap().get("data_hash"), after.get("anchor").unwrap().get("data_hash"));
}
