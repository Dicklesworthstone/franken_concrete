//! Source admission is a complete supplied-metadata audit, never permission inferred from a tier.

use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::NoClaimFlags;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
const FIXTURE: &str = include_str!("../../../fixtures/sources/attribution.json");

fn fixture() -> Json {
    Json::parse(FIXTURE).unwrap()
}

fn member<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    if path.is_empty() {
        return value;
    }
    let next = match value {
        Json::Obj(fields) => &fields.iter().find(|(key, _)| key == path[0]).unwrap().1,
        Json::Arr(values) => &values[path[0].parse::<usize>().unwrap()],
        _ => panic!("cannot descend into {value:?}"),
    };
    member(next, &path[1..])
}

fn set(value: &mut Json, path: &[&str], replacement: Json) {
    if path.is_empty() {
        *value = replacement;
        return;
    }
    let next = match value {
        Json::Obj(fields) => &mut fields.iter_mut().find(|(key, _)| key == path[0]).unwrap().1,
        Json::Arr(values) => &mut values[path[0].parse::<usize>().unwrap()],
        _ => panic!("cannot descend into {value:?}"),
    };
    set(next, &path[1..], replacement);
}

struct Input {
    directory: PathBuf,
    path: PathBuf,
    source: String,
}
impl Input {
    fn raw(source: String) -> Self {
        let directory = std::env::temp_dir().join(format!(
            "fconc-sources-audit-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("sources.json");
        std::fs::write(&path, &source).unwrap();
        Self { directory, path, source }
    }
    fn new(value: Json) -> Self {
        Self::raw(value.encode())
    }
    fn run(&self, extra: &[&str], exit: i32) -> Json {
        let output = Command::new(env!("CARGO_BIN_EXE_fconc"))
            .args(["sources", "audit", "--input"])
            .arg(&self.path)
            .args(extra)
            .current_dir(std::env::temp_dir())
            .output()
            .unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(output.status.code(), Some(exit), "{stdout}\n{}", String::from_utf8_lossy(&output.stderr));
        assert!(output.stderr.is_empty());
        assert_eq!(std::fs::read_to_string(&self.path).unwrap(), self.source);
        assert_eq!(std::fs::read_dir(&self.directory).unwrap().count(), 1);
        let response = Json::parse(stdout.trim()).unwrap();
        assert_eq!(member(&response, &["world", "effects_real"]), &Json::Bool(false));
        assert_eq!(member(&response, &["epistemic", "decision_grade"]), &Json::Bool(false));
        assert_eq!(NoClaimFlags::verify(member(&response, &["epistemic", "no_claim"])), Ok(NoClaimFlags));
        assert_eq!(member(&response, &["effect_state", "state"]), &Json::str("none"));
        response
    }
}
impl Drop for Input {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

fn violations(response: &Json) -> Vec<String> {
    let Json::Arr(rows) = member(response, &["data", "violations"]) else {
        panic!("violations array");
    };
    rows.iter()
        .map(|row| {
            let Json::Str(code) = row.get("code").unwrap() else {
                panic!("refusal string");
            };
            code.clone()
        })
        .collect()
}

#[test]
fn attribution_fixture_is_admitted_and_reports_every_operation_without_effects() {
    let response = Input::new(fixture()).run(&[], 0);
    assert_eq!(member(&response, &["data", "admitted"]), &Json::Bool(true));
    assert_eq!(member(&response, &["data", "source_count"]), &Json::str("1"));
    assert_eq!(member(&response, &["data", "provenance_status"]), &Json::str("SuppliedUnverified"));
    assert_eq!(member(&response, &["data", "writes_performed"]), &Json::Bool(false));
    assert_eq!(violations(&response), Vec::<String>::new());
    let Json::Arr(rows) = member(&response, &["data", "operation_rights"]) else {
        panic!("rights array");
    };
    assert_eq!(rows.len(), 9);
    let Json::Arr(obligations) = member(&response, &["data", "obligations"]) else {
        panic!("obligations array");
    };
    assert_eq!(obligations.len(), 1);
}

#[test]
fn inherited_notice_cannot_be_dropped_or_relabelled_to_another_source() {
    for notice in [
        Json::Arr(vec![]),
        Json::Arr(vec![Json::obj(vec![
            ("source", Json::str("a-different-source")),
            ("obligation", member(&fixture(), &["request", "notice", "0", "obligation"]).clone()),
        ])]),
    ] {
        let mut value = fixture();
        set(&mut value, &["request", "notice"], notice);
        let response = Input::new(value).run(&[], 0);
        assert_eq!(member(&response, &["data", "admitted"]), &Json::Bool(false));
        assert!(violations(&response).contains(&"FCONC-REF-274".to_owned()));
    }
}

#[test]
fn unhashed_terms_block_analysis_but_do_not_erase_access_or_explicit_denial() {
    let mut value = fixture();
    set(&mut value, &["sources", "0", "terms_sha256"], Json::Null);
    set(&mut value, &["request", "operation"], Json::str("InternalAnalysis"));
    let response = Input::new(value.clone()).run(&[], 0);
    assert_eq!(member(&response, &["data", "effective_right", "kind"]), &Json::str("Unknown"));
    assert!(violations(&response).contains(&"FCONC-REF-275".to_owned()));
    set(&mut value, &["request", "operation"], Json::str("Access"));
    assert_eq!(member(&Input::new(value.clone()).run(&[], 0), &["data", "admitted"]), &Json::Bool(true));
    set(
        &mut value,
        &["sources", "0", "matrix", "CommercialAnalysis"],
        Json::obj(vec![("kind", Json::str("Denied")), ("basis", Json::str("declared primary terms"))]),
    );
    set(&mut value, &["request", "operation"], Json::str("CommercialAnalysis"));
    let response = Input::new(value).run(&[], 0);
    assert_eq!(member(&response, &["data", "effective_right", "kind"]), &Json::str("Denied"));
    assert!(violations(&response).contains(&"FCONC-REF-253".to_owned()));
}

#[test]
fn public_grants_never_declassify_tenant_or_cbi_inputs() {
    for (conf, code) in [
        (Json::obj(vec![("tenants", Json::Arr(vec![Json::str("tenant-a")]))]), "FCONC-REF-211"),
        (Json::obj(vec![("cbi_sources", Json::Arr(vec![Json::str("open-table")]))]), "FCONC-REF-212"),
    ] {
        let mut value = fixture();
        set(&mut value, &["sources", "0", "conf"], conf);
        let response = Input::new(value).run(&[], 0);
        assert_eq!(member(&response, &["data", "admitted"]), &Json::Bool(false));
        assert!(violations(&response).contains(&code.to_owned()), "{response:?}");
    }
}

#[test]
fn distinct_ancestors_keep_distinct_notices_and_conflicting_duplicates_refuse() {
    let mut value = fixture();
    let first = member(&value, &["sources", "0"]).clone();
    let mut second = first.clone();
    set(&mut second, &["source"], Json::str("second-source"));
    set(&mut value, &["sources"], Json::Arr(vec![first.clone(), second]));
    let response = Input::new(value).run(&[], 0);
    assert_eq!(member(&response, &["data", "source_count"]), &Json::str("2"));
    let Json::Arr(obligations) = member(&response, &["data", "obligations"]) else {
        panic!("obligations array");
    };
    assert_eq!(obligations.len(), 2);
    assert!(violations(&response).contains(&"FCONC-REF-274".to_owned()));
    let mut value = fixture();
    let mut conflict = first.clone();
    set(&mut conflict, &["terms_sha256"], Json::str(&"33".repeat(32)));
    set(&mut value, &["sources"], Json::Arr(vec![first, conflict]));
    let response = Input::new(value).run(&[], 8);
    assert_eq!(member(&response, &["refusal", "code"]), &Json::str("FCONC-REF-222"));
}

#[test]
fn same_path_changed_content_changes_the_result_anchor_and_non_sim_is_refused() {
    let mut source = Input::new(fixture());
    let first = source.run(&[], 0);
    let mut altered = fixture();
    set(&mut altered, &["request", "notice"], Json::Arr(vec![]));
    std::fs::write(&source.path, altered.encode()).unwrap();
    source.source = altered.encode();
    let second = source.run(&[], 0);
    assert_ne!(member(&first, &["anchor", "data_hash"]), member(&second, &["anchor", "data_hash"]));
    assert_ne!(member(&first, &["data", "input_digest"]), member(&second, &["data", "input_digest"]));
    let response = source.run(&["--world", "Real"], 2);
    assert_eq!(member(&response, &["refusal", "code"]), &Json::str("FCONC-REF-320"));
}

#[test]
fn unknown_and_duplicate_fields_and_noncanonical_exact_counts_are_rejected() {
    let source = FIXTURE.replacen("\"schema\":", "\"unexpected\": true, \"schema\":", 1);
    Input::raw(source).run(&[], 2);
    let source = FIXTURE.replacen("\"schema\":", "\"schema\": \"duplicate\", \"schema\":", 1);
    let response = Input::raw(source).run(&[], 3);
    assert_eq!(member(&response, &["refusal", "code"]), &Json::str("FCONC-REF-175"));
    let mut value = fixture();
    let Json::Obj(fields) = (match &mut value {
        Json::Obj(root) => &mut root.iter_mut().find(|(name, _)| name == "request").unwrap().1,
        _ => panic!("root object"),
    }) else {
        panic!("request object");
    };
    fields.push(("cache_age_us".to_owned(), Json::Int(10)));
    let response = Input::new(value).run(&[], 3);
    assert_eq!(member(&response, &["refusal", "code"]), &Json::str("FCONC-REF-175"));
}

#[test]
fn commercial_purpose_cannot_avoid_a_denied_analysis_operation() {
    let mut value = fixture();
    set(
        &mut value,
        &["sources", "0", "matrix", "CommercialAnalysis"],
        Json::obj(vec![("kind", Json::str("Denied")), ("basis", Json::str("commercial use denied"))]),
    );
    set(&mut value, &["request", "operation"], Json::str("InternalAnalysis"));
    let response = Input::new(value).run(&[], 0);
    assert_eq!(member(&response, &["data", "admitted"]), &Json::Bool(false));
    assert!(violations(&response).contains(&"FCONC-REF-253".to_owned()));
}
