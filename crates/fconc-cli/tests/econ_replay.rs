//! File-driven economic replay: exact outputs, lifecycle refusals and no durable effects.

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::NoClaimFlags;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

struct ScenarioFile(PathBuf);

impl ScenarioFile {
    fn new(value: &Json) -> Self {
        let id = NEXT_FILE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("fconc-econ-{}-{id}.json", std::process::id()));
        let file = Self(path);
        file.replace(value);
        file
    }

    fn replace(&self, value: &Json) {
        fs::write(&self.0, value.encode()).unwrap();
    }
}

impl Drop for ScenarioFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

struct Response {
    stdout: String,
    value: Json,
}

fn run(args: &[&str], expected_exit: i32) -> Response {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).args(args).output().expect("run economic replay");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 envelope");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(expected_exit), "{args:?}\n{stdout}\n{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    let value = Json::parse(stdout.trim()).expect("one complete JSON envelope");
    assert_eq!(value.get("exit"), Some(&Json::Int(i128::from(expected_exit))));
    assert_eq!(value.get("world").unwrap().get("effects_real"), Some(&Json::Bool(false)));
    assert_eq!(value.get("effect_state").unwrap().get("state"), Some(&Json::str("none")));
    let epistemic = value.get("epistemic").unwrap();
    assert_eq!(epistemic.get("decision_grade"), Some(&Json::Bool(false)));
    assert_eq!(NoClaimFlags::verify(epistemic.get("no_claim").unwrap()), Ok(NoClaimFlags));
    assert_eq!(value.get("receipts"), Some(&Json::Arr(Vec::new())));
    Response { stdout, value }
}

fn replay(path: &Path, expected_exit: i32) -> Response {
    let before = fs::read(path).unwrap();
    let response = run(&["econ", "replay", "--input", path.to_str().unwrap()], expected_exit);
    assert_eq!(fs::read(path).unwrap(), before, "replay cannot change its input");
    response
}

fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/econ").join(name)
}

fn fixture(name: &str) -> Json {
    Json::parse(&fs::read_to_string(fixture_path(name)).unwrap()).unwrap()
}

fn get_mut<'a>(value: &'a mut Json, name: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("expected an object") };
    &mut fields.iter_mut().find(|(key, _)| key == name).unwrap().1
}

fn events(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(events) = get_mut(value, "events") else { panic!("expected events") };
    events
}

fn data(response: &Response) -> &Json {
    response.value.get("data").unwrap()
}

fn exact_major(value: &Json, numerator: &str, denominator: &str) {
    let major = value.get("major").unwrap();
    assert_eq!(major.get("numerator"), Some(&Json::str(numerator)));
    assert_eq!(major.get("denominator"), Some(&Json::str(denominator)));
}

fn refuse(value: &Json, exit: i32, code: u16) -> Response {
    let file = ScenarioFile::new(value);
    let response = replay(&file.0, exit);
    assert_eq!(
        response.value.get("refusal").unwrap().get("code"),
        Some(&Json::str(&format!("FCONC-REF-{code}"))),
        "{}",
        response.stdout
    );
    response
}

#[test]
fn committed_multi_exposure_fixture_reconciles_and_retains_actual_cash_separately() {
    let path = fixture_path("multi_exposure.json");
    let response = replay(&path, 0);
    let data = data(&response);
    assert_eq!(response.value.get("verb"), Some(&Json::str("econ replay")));
    assert_eq!(data.get("scope"), Some(&Json::str("SimToy")));
    assert_eq!(data.get("input_status"), Some(&Json::str("SuppliedSimulationInputs")));
    assert_eq!(data.get("input_digest"), Some(&Json::Str(hash_bytes(&fs::read(path).unwrap()).to_hex())));
    assert_eq!(data.get("events_applied"), Some(&Json::str("9")));
    assert_eq!(data.get("exposure_count"), Some(&Json::str("4")));
    assert_eq!(data.get("cash_flow_count"), Some(&Json::str("2")));
    let totals = data.get("totals").unwrap();
    exact_major(totals.get("recognized_pv").unwrap(), "255", "1");
    exact_major(totals.get("remeasurement_pv").unwrap(), "1220", "21");
    exact_major(totals.get("release_pv").unwrap(), "-50", "1");
    exact_major(totals.get("settlement_residual_pv").unwrap(), "5900", "231");
    exact_major(totals.get("actual_cash").unwrap(), "290", "1");
    exact_major(totals.get("actual_cash_pv").unwrap(), "2900", "11");
    exact_major(totals.get("open_liability_pv").unwrap(), "25", "1");
    exact_major(totals.get("accounted_pv").unwrap(), "3175", "11");
    exact_major(totals.get("reconciliation_residual").unwrap(), "0", "1");
    let Json::Arr(exposures) = data.get("exposures").unwrap() else { panic!("exposures") };
    let find = |alias| exposures.iter().find(|exposure| exposure.get("alias") == Some(&Json::str(alias))).unwrap();
    assert_eq!(find("project-a-delay").get("state"), Some(&Json::str("Released")));
    assert_eq!(find("project-a-warranty").get("state"), Some(&Json::str("Open")));
    let repair = find("project-a-remediation");
    assert_eq!(repair.get("state"), Some(&Json::str("Settled")));
    assert_ne!(repair.get("id"), find("project-b-remediation").get("id"));
    let Json::Arr(history) = repair.get("history").unwrap() else { panic!("history") };
    assert_eq!(history.len(), 3);
    assert_eq!(history[1].get("kind"), Some(&Json::str("remeasure")));
    assert_eq!(history[1].get("cash_ids"), Some(&Json::Arr(Vec::new())));
    exact_major(history[1].get("actual_cash_pv").unwrap(), "0", "1");
}

#[test]
fn fx_disc_fixture_preserves_exact_non_lattice_present_value() {
    let response = replay(&fixture_path("fx_disc_01.json"), 0);
    let totals = data(&response).get("totals").unwrap();
    exact_major(totals.get("actual_cash_pv").unwrap(), "2000", "11");
    exact_major(totals.get("actual_cash").unwrap(), "200", "1");
    let quanta = totals.get("actual_cash_pv").unwrap().get("quanta").unwrap();
    assert_eq!(quanta.get("numerator"), Some(&Json::str("2000000000")));
    assert_eq!(quanta.get("denominator"), Some(&Json::str("11")));
}

#[test]
fn replay_is_deterministic_and_file_contents_change_the_envelope_binding() {
    let mut input = fixture("fx_disc_01.json");
    let file = ScenarioFile::new(&input);
    let first = replay(&file.0, 0);
    assert_eq!(first.stdout, replay(&file.0, 0).stdout);
    *get_mut(&mut events(&mut input)[0], "value_major") = Json::str("120");
    file.replace(&input);
    let changed = replay(&file.0, 0);
    assert_ne!(data(&first).get("input_digest"), data(&changed).get("input_digest"));
    assert_ne!(
        first.value.get("anchor").unwrap().get("data_hash"),
        changed.value.get("anchor").unwrap().get("data_hash")
    );
    // Recognition changes the posting decomposition, never actual cash or the exact final NPV.
    assert_eq!(
        data(&first).get("totals").unwrap().get("actual_cash_pv"),
        data(&changed).get("totals").unwrap().get("actual_cash_pv")
    );
}

#[test]
fn changing_alias_or_period_cannot_recognize_the_same_loss_twice() {
    let mut input = fixture("fx_disc_01.json");
    events(&mut input).truncate(1);
    let mut duplicate = events(&mut input)[0].clone();
    *get_mut(&mut duplicate, "exposure") = Json::str("a-new-alias");
    events(&mut input).push(duplicate.clone());
    refuse(&input, 8, 633);
    let period = get_mut(&mut duplicate, "period");
    *get_mut(period, "start_us") = Json::str("1");
    *get_mut(period, "end_us") = Json::str("31536000000002");
    events(&mut input)[1] = duplicate;
    refuse(&input, 8, 633);

    let mut input = fixture("fx_disc_01.json");
    let mut reopened = events(&mut input)[0].clone();
    *get_mut(&mut reopened, "exposure") = Json::str("reopened");
    *get_mut(&mut reopened, "at_us") = Json::str("31536000000000");
    *get_mut(&mut reopened, "discount") =
        Json::obj(vec![("numerator", Json::str("10")), ("denominator", Json::str("11"))]);
    events(&mut input).push(reopened);
    refuse(&input, 8, 633);
}

#[test]
fn future_causes_future_cash_and_inconsistent_anchor_discounts_refuse() {
    let mut input = fixture("fx_disc_01.json");
    *get_mut(get_mut(&mut events(&mut input)[0], "cause"), "at_us") = Json::str("1");
    refuse(&input, 3, 606);
    let mut input = fixture("fx_disc_01.json");
    *get_mut(&mut events(&mut input)[0], "discount") = Json::str("0.9");
    refuse(&input, 3, 161);
    let mut input = fixture("fx_disc_01.json");
    let Json::Arr(cash) = get_mut(&mut events(&mut input)[1], "cash") else { panic!("cash") };
    *get_mut(&mut cash[0], "paid_at_us") = Json::str("31536000000001");
    refuse(&input, 3, 169);
}

#[test]
fn actual_cash_requires_lattice_exactness_and_cannot_be_reused_across_exposures() {
    let mut input = fixture("fx_disc_01.json");
    let Json::Arr(cash) = get_mut(&mut events(&mut input)[1], "cash") else { panic!("cash") };
    *get_mut(&mut cash[0], "amount_major") = Json::str("0.0000001");
    refuse(&input, 3, 173);
    let mut input = fixture("multi_exposure.json");
    let Json::Arr(first_cash) = get_mut(&mut events(&mut input)[7], "cash") else { panic!("cash") };
    let payment_id = first_cash[0].get("id").unwrap().clone();
    let Json::Arr(last_cash) = get_mut(&mut events(&mut input)[8], "cash") else { panic!("cash") };
    *get_mut(&mut last_cash[0], "id") = payment_id;
    refuse(&input, 8, 633);
}

#[test]
fn malformed_exact_values_and_unimplemented_relations_cannot_be_silently_accepted() {
    let mut input = fixture("fx_disc_01.json");
    *get_mut(&mut events(&mut input)[0], "value_major") = Json::Int(100);
    refuse(&input, 3, 175);
    let mut input = fixture("fx_disc_01.json");
    *get_mut(&mut events(&mut input)[0], "discount") =
        Json::obj(vec![("numerator", Json::str("2")), ("denominator", Json::str("2"))]);
    refuse(&input, 3, 175);
    let mut input = fixture("fx_disc_01.json");
    let Json::Obj(fields) = &mut events(&mut input)[0] else { panic!("event") };
    fields.push(("relation".to_owned(), Json::str("alternative")));
    let file = ScenarioFile::new(&input);
    let rejected = replay(&file.0, 2);
    assert!(rejected.stdout.contains("relation"));
    let response = run(&["econ", "replay", "--input", file.0.to_str().unwrap(), "--apply"], 2);
    assert!(response.stdout.contains("apply"));
    let response = run(&["econ", "replay", "--input", file.0.to_str().unwrap(), "--world", "Real"], 2);
    assert_eq!(response.value.get("refusal").unwrap().get("code"), Some(&Json::str("FCONC-REF-320")));
}

#[test]
fn valid_rational_quanta_survive_an_unrepresentable_supplementary_major_display() {
    let mut input = fixture("fx_disc_01.json");
    events(&mut input).truncate(1);
    let tiny =
        Json::obj(vec![("numerator", Json::str("1")), ("denominator", Json::Str(format!("2{}", "0".repeat(35))))]);
    *get_mut(&mut events(&mut input)[0], "value_major") = tiny.clone();
    events(&mut input).push(Json::obj(vec![
        ("kind", Json::str("remeasure")),
        ("exposure", Json::str("remediation")),
        ("at_us", Json::str("5")),
        ("discount", Json::obj(vec![("numerator", Json::str("1")), ("denominator", Json::str("10000000"))])),
        ("value_major", tiny),
        ("cause", Json::obj(vec![("id", Json::Str("9".repeat(64))), ("at_us", Json::str("5"))])),
    ]));
    let file = ScenarioFile::new(&input);
    let response = replay(&file.0, 0);
    let liability = data(&response).get("totals").unwrap().get("open_liability_pv").unwrap();
    assert_eq!(liability.get("major"), Some(&Json::Null));
    assert_eq!(liability.get("quanta").unwrap().get("numerator"), Some(&Json::str("1")));
    assert_eq!(liability.get("quanta").unwrap().get("denominator"), Some(&Json::Str(format!("2{}", "0".repeat(36)))));
}

#[test]
fn installment_fixture_preserves_one_exposure_with_explicit_remaining_liability() {
    let response = replay(&fixture_path("partial_settlement.json"), 0);
    let data = data(&response);
    assert_eq!(data.get("exposure_count"), Some(&Json::str("1")));
    assert_eq!(data.get("cash_flow_count"), Some(&Json::str("2")));
    let totals = data.get("totals").unwrap();
    for (name, numerator) in [
        ("recognized_pv", "100"),
        ("settlement_residual_pv", "5"),
        ("actual_cash", "120"),
        ("actual_cash_pv", "105"),
        ("open_liability_pv", "0"),
        ("accounted_pv", "105"),
        ("reconciliation_residual", "0"),
    ] {
        exact_major(totals.get(name).unwrap(), numerator, "1");
    }
    let Json::Arr(exposures) = data.get("exposures").unwrap() else { panic!("exposures") };
    assert_eq!(exposures[0].get("state"), Some(&Json::str("Settled")));
    let Json::Arr(history) = exposures[0].get("history").unwrap() else { panic!("history") };
    assert_eq!(history.len(), 3);
    assert_eq!(history[1].get("kind"), Some(&Json::str("partial_settle")));
    exact_major(history[1].get("liability_before_pv").unwrap(), "100", "1");
    exact_major(history[1].get("liability_after_pv").unwrap(), "72", "1");
    exact_major(history[1].get("actual_cash_pv").unwrap(), "57", "2");
    exact_major(history[1].get("delta_pv").unwrap(), "1", "2");
    exact_major(history[2].get("actual_cash_pv").unwrap(), "153", "2");
}

#[test]
fn partial_settlement_keeps_zero_or_positive_remaining_estimates_open() {
    for remainder in ["80", "0"] {
        let mut input = fixture("partial_settlement.json");
        events(&mut input).truncate(2);
        *get_mut(&mut events(&mut input)[1], "remaining_value_major") = Json::str(remainder);
        let file = ScenarioFile::new(&input);
        let response = replay(&file.0, 0);
        let data = data(&response);
        assert_eq!(data.get("exposure_count"), Some(&Json::str("1")));
        assert_eq!(data.get("cash_flow_count"), Some(&Json::str("1")));
        let Json::Arr(exposures) = data.get("exposures").unwrap() else { panic!("exposures") };
        assert_eq!(exposures[0].get("state"), Some(&Json::str("Open")));
        exact_major(exposures[0].get("value").unwrap(), remainder, "1");
        exact_major(exposures[0].get("liability_pv").unwrap(), if remainder == "80" { "72" } else { "0" }, "1");
        let totals = data.get("totals").unwrap();
        exact_major(totals.get("actual_cash").unwrap(), "30", "1");
        exact_major(totals.get("actual_cash_pv").unwrap(), "57", "2");
        exact_major(totals.get("reconciliation_residual").unwrap(), "0", "1");
    }
}

#[test]
fn partial_settlement_requires_exact_remainder_and_fresh_correctly_dated_cash() {
    let mut input = fixture("partial_settlement.json");
    *get_mut(&mut events(&mut input)[1], "remaining_value_major") = Json::str("-1");
    refuse(&input, 3, 606);
    let mut input = fixture("partial_settlement.json");
    *get_mut(&mut events(&mut input)[1], "remaining_value_major") = Json::Int(80);
    refuse(&input, 3, 175);
    let mut input = fixture("partial_settlement.json");
    let Json::Obj(fields) = &mut events(&mut input)[1] else { panic!("event") };
    fields.retain(|(key, _)| key != "remaining_value_major");
    let file = ScenarioFile::new(&input);
    assert!(replay(&file.0, 2).stdout.contains("remaining_value_major"));

    let mut input = fixture("partial_settlement.json");
    let Json::Arr(first_cash) = get_mut(&mut events(&mut input)[1], "cash") else { panic!("cash") };
    let first_id = first_cash[0].get("id").unwrap().clone();
    let Json::Arr(last_cash) = get_mut(&mut events(&mut input)[2], "cash") else { panic!("cash") };
    *get_mut(&mut last_cash[0], "id") = first_id;
    refuse(&input, 8, 633);
    let mut input = fixture("partial_settlement.json");
    let Json::Arr(cash) = get_mut(&mut events(&mut input)[2], "cash") else { panic!("cash") };
    *get_mut(&mut cash[0], "paid_at_us") = Json::str("9999999");
    refuse(&input, 3, 169);
}
