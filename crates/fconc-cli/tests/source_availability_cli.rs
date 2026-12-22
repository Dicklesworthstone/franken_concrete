//! End-to-end read-only source-clock, archive and scoped-assertion replay.
use fconc_core::blake3::{hash_bytes, hash_domain};
use fconc_core::gaterec::json::Json;
use fconc_core::noclaim::NoClaimFlags;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);
const FIXTURE: &str = include_str!("../../../fixtures/sources/availability.json");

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

fn string(value: &Json) -> &str {
    let Json::Str(value) = value else {
        panic!("expected string");
    };
    value
}

fn history_kinds(response: &Json) -> Vec<String> {
    let Json::Arr(records) = member(response, &["data", "history"]) else {
        panic!("history array");
    };
    records.iter().map(|record| string(record.get("kind").unwrap()).to_owned()).collect()
}

struct Input {
    directory: PathBuf,
    path: PathBuf,
    source: String,
}
impl Input {
    fn raw(source: String) -> Self {
        let directory = std::env::temp_dir().join(format!(
            "fconc-source-availability-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        std::fs::create_dir(&directory).unwrap();
        let path = directory.join("availability.json");
        std::fs::write(&path, &source).unwrap();
        Self { directory, path, source }
    }
    fn new(value: Json) -> Self {
        Self::raw(value.encode())
    }
    fn run(&self, extra: &[&str], exit: i32) -> Json {
        let output = Command::new(env!("CARGO_BIN_EXE_fconc"))
            .args(["sources", "availability", "--input"])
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
    fn replace(&mut self, value: &Json) {
        self.source = value.encode();
        std::fs::write(&self.path, &self.source).unwrap();
    }
}
impl Drop for Input {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

fn refuses(value: Json, code: &str) {
    let response = Input::new(value).run(&[], 3);
    assert_eq!(member(&response, &["refusal", "code"]), &Json::str(code));
}

#[test]
fn late_recovery_fixture_preserves_complete_history_clocks_and_partial_archive_findings() {
    let input = Input::new(fixture());
    let response = input.run(&[], 0);
    assert_eq!(member(&response, &["data", "lifecycle"]), &Json::str("Active"));
    assert_eq!(member(&response, &["data", "provenance_status"]), &Json::str("SuppliedUnverified"));
    assert_eq!(member(&response, &["data", "writes_performed"]), &Json::Bool(false));
    assert_eq!(member(&response, &["data", "input_digest"]), &Json::str(&hash_bytes(input.source.as_bytes()).to_hex()));
    assert_eq!(member(&response, &["data", "clocks", "regulatory_effective_us"]), &Json::str("1"));
    assert_eq!(member(&response, &["data", "clocks", "reporting_deadline_us"]), &Json::str("10"));
    assert_eq!(member(&response, &["data", "clocks", "expected_publication", "start_us"]), &Json::str("20"));
    assert_eq!(member(&response, &["data", "clocks", "last_successful_fetch_us"]), &Json::str("35"));
    assert_eq!(member(&response, &["data", "clocks", "observed_release_us"]), &Json::str("34"));
    assert_eq!(member(&response, &["data", "clocks_through_us"]), &Json::str("35"));
    assert_eq!(
        history_kinds(&response),
        ["Fetch", "PublicationWindowExpired", "Fetch", "Fetch", "LatePublication", "Active",]
    );
    assert_eq!(member(&response, &["data", "history", "2", "outcome", "kind"]), &Json::str("QueryOrApiFailure"));
    assert_eq!(member(&response, &["data", "support_results", "0", "admitted"]), &Json::Bool(true));
    assert_eq!(member(&response, &["data", "support_results", "1", "admitted"]), &Json::Bool(false));
    assert_eq!(member(&response, &["data", "support_results", "1", "refusal", "code"]), &Json::str("FCONC-REF-278"));
    assert_eq!(member(&response, &["data", "support_results", "2", "admitted"]), &Json::Bool(true));
    assert_eq!(member(&response, &["data", "input"]), &fixture());
}

#[test]
fn scoped_assertion_update_preserves_canonical_predecessor_and_exact_digests() {
    let response = Input::new(fixture()).run(&[], 0);
    let Json::Arr(assertions) = member(&response, &["data", "assertions"]) else {
        panic!("assertions array");
    };
    assert_eq!(assertions.len(), 2);
    let canonical = |index: usize| string(assertions[index].get("canonical_json").unwrap());
    let first = Json::parse(canonical(0)).unwrap();
    let second = Json::parse(canonical(1)).unwrap();
    let first_digest = string(assertions[0].get("digest").unwrap());
    let second_digest = string(assertions[1].get("digest").unwrap());
    assert_eq!(first.get("supersedes"), Some(&Json::Null));
    assert_eq!(second.get("supersedes"), Some(&Json::str(first_digest)));
    assert_eq!(member(&first, &["coverage", "numerator"]), &Json::str("1"));
    assert_eq!(member(&first, &["coverage", "denominator"]), &Json::str("5"));
    assert_eq!(member(&second, &["coverage", "numerator"]), &Json::str("3"));
    assert_eq!(member(&second, &["coverage", "denominator"]), &Json::str("10"));
    for record in assertions {
        let body = string(record.get("canonical_json").unwrap());
        assert_eq!(Json::parse(body).unwrap().encode(), body);
        assert_eq!(
            record.get("digest").unwrap(),
            &Json::str(&hash_domain("org.frankenconcrete.source-availability.assertion.v1", body.as_bytes()).to_hex()),
        );
    }
    assert_eq!(member(&response, &["data", "current_assertions", "0", "digest"]), &Json::str(second_digest));
    let mut earlier = fixture();
    let original = member(&earlier, &["assertions", "0"]).clone();
    set(&mut earlier, &["assertions"], Json::Arr(vec![original]));
    let earlier = Input::new(earlier).run(&[], 0);
    assert_eq!(member(&earlier, &["data", "assertions", "0", "canonical_json"]), &Json::str(canonical(0)));
    assert_eq!(member(&earlier, &["data", "assertions", "0", "digest"]), &Json::str(first_digest));
}

#[test]
fn query_errors_override_purported_zero_evidence_and_do_not_retire_or_set_success_clocks() {
    for (field, replacement) in
        [("status", Json::str("503")), ("api_error", Json::Bool(true)), ("schema_valid", Json::Bool(false))]
    {
        let mut value = fixture();
        let mut event = member(&value, &["events", "0"]).clone();
        set(&mut event, &["at_us"], Json::str("15"));
        set(&mut event, &["response", field], replacement);
        set(&mut event, &["response", "zero_evidence"], Json::str(&"2".repeat(64)));
        set(&mut value, &["events"], Json::Arr(vec![event]));
        let response = Input::new(value).run(&[], 0);
        assert_eq!(member(&response, &["data", "lifecycle"]), &Json::str("AtRisk"));
        assert_eq!(member(&response, &["data", "history", "0", "outcome", "kind"]), &Json::str("QueryOrApiFailure"));
        assert_eq!(member(&response, &["data", "clocks", "last_successful_fetch_us"]), &Json::Null);
        assert_eq!(member(&response, &["data", "clocks", "observed_release_us"]), &Json::Null);
        assert_eq!(history_kinds(&response), ["Fetch"]);
    }
}

#[test]
fn withheld_observations_remain_withheld_and_evidenced_zero_is_distinct() {
    let mut value = fixture();
    let mut event = member(&value, &["events", "0"]).clone();
    set(&mut event, &["at_us"], Json::str("15"));
    set(&mut event, &["response", "withheld"], Json::Bool(true));
    set(&mut value, &["events"], Json::Arr(vec![event.clone()]));
    let response = Input::new(value.clone()).run(&[], 0);
    assert_eq!(member(&response, &["data", "history", "0", "outcome", "kind"]), &Json::str("Withheld"));
    assert_eq!(member(&response, &["data", "lifecycle"]), &Json::str("AtRisk"));
    assert_eq!(member(&response, &["data", "clocks", "observed_release_us"]), &Json::Null);
    set(&mut event, &["response", "withheld"], Json::Bool(false));
    set(&mut event, &["response", "zero_evidence"], Json::str(&"6".repeat(64)));
    set(&mut event, &["published_at_us"], Json::str("14"));
    set(&mut value, &["events"], Json::Arr(vec![event]));
    let response = Input::new(value).run(&[], 0);
    assert_eq!(member(&response, &["data", "history", "0", "outcome", "kind"]), &Json::str("TrueZeroRecords"));
    assert_eq!(member(&response, &["data", "clocks", "observed_release_us"]), &Json::str("14"));
    assert_eq!(member(&response, &["data", "lifecycle"]), &Json::str("Active"));
}

#[test]
fn reporting_deadline_cannot_retire_a_source_or_be_copied_into_a_publication_instant() {
    let mut value = fixture();
    set(
        &mut value,
        &["events"],
        Json::Arr(vec![Json::obj(vec![("kind", Json::str("ExpirePublicationWindow")), ("at_us", Json::str("10"))])]),
    );
    refuses(value, "FCONC-REF-276");
    let mut value = fixture();
    set(&mut value, &["clocks", "publication_policy", "window", "start_us"], Json::str("10"));
    set(&mut value, &["clocks", "publication_policy", "window", "end_us"], Json::str("10"));
    refuses(value, "FCONC-REF-276");
    let mut value = fixture();
    set(&mut value, &["clocks", "publication_policy"], Json::Null);
    refuses(value, "FCONC-REF-276");
}

#[test]
fn future_events_policy_and_assertion_searches_cannot_enter_an_as_of_summary() {
    let mut value = fixture();
    set(&mut value, &["events", "3", "at_us"], Json::str("101"));
    refuses(value, "FCONC-REF-276");
    let mut value = fixture();
    set(&mut value, &["clocks", "reporting_deadline_us"], Json::str("200"));
    set(&mut value, &["clocks", "publication_policy", "registered_at_us"], Json::str("101"));
    refuses(value, "FCONC-REF-276");
    let mut value = fixture();
    set(&mut value, &["assertions", "1", "searched_at_us"], Json::str("101"));
    refuses(value, "FCONC-REF-277");
    let mut value = fixture();
    set(&mut value, &["archive", "audited_at_us"], Json::str("101"));
    refuses(value, "FCONC-REF-278");
    let mut value = fixture();
    set(&mut value, &["support_requests", "0", "as_of_us"], Json::str("101"));
    let response = Input::new(value).run(&[], 0);
    assert_eq!(member(&response, &["data", "support_results", "0", "admitted"]), &Json::Bool(false));
    assert_eq!(member(&response, &["data", "support_results", "0", "refusal", "code"]), &Json::str("FCONC-REF-278"));
}

#[test]
fn formal_repeal_does_not_erase_archived_support_or_reactivate_on_historical_access() {
    let mut value = fixture();
    let repeal = Json::obj(vec![
        ("kind", Json::str("FormallyRepealed")),
        ("at_us", Json::str("15")),
        ("rule", Json::str("supplied synthetic repeal")),
        ("effective_us", Json::str("22")),
        ("evidence", Json::str(&"6".repeat(64))),
    ]);
    let fetch = member(&value, &["events", "3"]).clone();
    set(&mut value, &["events"], Json::Arr(vec![repeal, fetch]));
    let response = Input::new(value.clone()).run(&[], 0);
    assert_eq!(member(&response, &["data", "lifecycle"]), &Json::str("Retired"));
    assert_eq!(member(&response, &["data", "support_results", "0", "admitted"]), &Json::Bool(true));
    assert!(!history_kinds(&response).iter().any(|kind| kind == "Active"));
    set(&mut value, &["events", "0", "effective_us"], Json::str("101"));
    assert_eq!(member(&Input::new(value.clone()).run(&[], 0), &["data", "lifecycle"]), &Json::str("Active"));
    set(&mut value, &["as_of_us"], Json::str("110"));
    assert_eq!(member(&Input::new(value).run(&[], 0), &["data", "lifecycle"]), &Json::str("Retired"));
}

#[test]
fn prospective_archive_requires_an_actual_matching_first_print_and_preserves_each_missing_row() {
    let mut value = fixture();
    set(
        &mut value,
        &["archive"],
        Json::obj(vec![
            ("kind", Json::str("ProspectiveOnly")),
            ("since_us", Json::str("30")),
            ("audited_at_us", Json::str("40")),
            ("evidence", Json::str(&"3".repeat(64))),
        ]),
    );
    let capture = Json::obj(vec![
        ("support", Json::obj(vec![("start_us", Json::str("0")), ("end_us", Json::str("10"))])),
        ("published_at_us", Json::str("34")),
        ("captured_at_us", Json::str("35")),
        ("first_print", Json::Bool(true)),
        ("evidence", Json::str(&"7".repeat(64))),
    ]);
    set(&mut value, &["support_requests", "0", "capture"], capture);
    let response = Input::new(value.clone()).run(&[], 0);
    assert_eq!(member(&response, &["data", "support_results", "0", "admitted"]), &Json::Bool(true));
    assert_eq!(member(&response, &["data", "support_results", "1", "admitted"]), &Json::Bool(false));
    assert_eq!(member(&response, &["data", "support_results", "2", "admitted"]), &Json::Bool(false));
    set(&mut value, &["support_requests", "0", "capture", "first_print"], Json::Bool(false));
    let response = Input::new(value.clone()).run(&[], 0);
    assert_eq!(member(&response, &["data", "support_results", "0", "admitted"]), &Json::Bool(false));
    set(
        &mut value,
        &["archive"],
        Json::obj(vec![
            ("kind", Json::str("AuthenticVintages")),
            ("coverage", Json::obj(vec![("start_us", Json::str("0")), ("end_us", Json::str("30"))])),
            ("audited_at_us", Json::str("40")),
            ("evidence", Json::str(&"3".repeat(64))),
        ]),
    );
    let response = Input::new(value).run(&[], 0);
    assert_eq!(member(&response, &["data", "support_results", "0", "admitted"]), &Json::Bool(false));
    assert_eq!(member(&response, &["data", "support_results", "1", "admitted"]), &Json::Bool(true));
}

#[test]
fn malformed_scope_and_supersession_never_replace_prior_assertions() {
    for (path, replacement) in [
        (vec!["assertions", "0", "supersedes"], Json::str("previous")),
        (vec!["assertions", "1", "facet"], Json::str("Capacity")),
        (vec!["assertions", "1", "searched_at_us"], Json::str("49")),
        (vec!["assertions", "0", "claim"], Json::str("no plant output exists")),
    ] {
        let mut value = fixture();
        set(&mut value, &path, replacement);
        refuses(value, "FCONC-REF-277");
    }
    let mut value = fixture();
    let Json::Obj(fields) = member(&value, &["assertions", "0"]) else {
        panic!("assertion object");
    };
    let without_exclusions = Json::Obj(fields.iter().filter(|(key, _)| key != "exclusions").cloned().collect());
    set(&mut value, &["assertions", "0"], without_exclusions);
    refuses(value, "FCONC-REF-277");
}

#[test]
fn changed_bytes_at_the_same_path_change_anchors_and_non_sim_is_refused() {
    let mut input = Input::new(fixture());
    let first = input.run(&[], 0);
    let mut changed = fixture();
    set(&mut changed, &["events", "3", "response", "records"], Json::str("8"));
    input.replace(&changed);
    let second = input.run(&[], 0);
    assert_ne!(member(&first, &["anchor", "data_hash"]), member(&second, &["anchor", "data_hash"]));
    assert_ne!(member(&first, &["data", "input_digest"]), member(&second, &["data", "input_digest"]));
    let refusal = input.run(&["--world", "Real"], 2);
    assert_eq!(member(&refusal, &["refusal", "code"]), &Json::str("FCONC-REF-320"));
}

#[test]
fn unknown_duplicate_and_noncanonical_fields_refuse_without_input_effects() {
    let source = FIXTURE.replacen("\"schema\":", "\"unexpected\": true, \"schema\":", 1);
    Input::raw(source).run(&[], 2);
    let source = FIXTURE.replacen("\"schema\":", "\"schema\": \"duplicate\", \"schema\":", 1);
    let response = Input::raw(source).run(&[], 3);
    assert_eq!(member(&response, &["refusal", "code"]), &Json::str("FCONC-REF-175"));
    let mut value = fixture();
    set(&mut value, &["events", "0", "response", "records"], Json::Int(0));
    refuses(value, "FCONC-REF-175");
}

/// Days from 1970-01-01 to an ISO date (Gregorian).
fn day(date: &Json) -> i64 {
    let part = |i: usize| string(date).split('-').nth(i).unwrap().parse::<i64>().unwrap();
    let (m, d) = (part(1), part(2));
    let y = part(0) - i64::from(m <= 2);
    365 * y + y / 4 - y / 100 + y / 400 + (153 * ((m + 9) % 12) + 2) / 5 + d - 1 - 719_468
}

/// The registered RY2025 policy for EPA's cement emissions file (OPEN-DATA-PUBLAG), on the committed files.
#[test]
fn the_ghgrp_delay_policy_follows_from_its_seven_dated_releases_and_only_its_window_end_retires_the_source() {
    const HISTORY: &str = include_str!("../../../archive/regulatory/EPA-09-RY2025/release-history.json");
    const POLICY: &str = include_str!("../../../archive/regulatory/EPA-09-RY2025/availability.json");
    let (history, policy) = (Json::parse(HISTORY.trim()).unwrap(), Json::parse(POLICY.trim()).unwrap());

    // The window is the shortest to the longest observed delay, from New York midnight (04:00 UTC in both months).
    let Json::Arr(releases) = member(&history, &["releases"]) else { panic!("releases") };
    let delays: Vec<i64> =
        releases.iter().map(|r| day(member(r, &["released"])) - day(member(r, &["deadline"]))).collect();
    assert_eq!(delays, [198, 185, 223, 189, 200, 188, 197]);
    let due = day(member(&history, &["ry2025", "deadline"]));
    let midnight = |d: i64, utc_hour: i64| ((d * 24 + utc_hour) * 3_600_000_000).to_string();
    let window = ["clocks", "publication_policy", "window"];
    assert_eq!(string(member(member(&policy, &window), &["start_us"])), midnight(due + 185, 4));
    assert_eq!(string(member(member(&policy, &window), &["end_us"])), midnight(due + 223 + 1, 4));
    assert_eq!(string(member(&policy, &["clocks", "reporting_deadline_us"])), midnight(due, 5));
    assert_eq!(
        string(member(&policy, &["clocks", "publication_policy", "evidence"])),
        hash_bytes(HISTORY.as_bytes()).to_hex()
    );

    // An empty answer before the window is not a zero and does not retire the source.
    let response = Input::raw(POLICY.to_owned()).run(&[], 0);
    assert_eq!(member(&response, &["data", "lifecycle"]), &Json::str("Active"));
    assert_eq!(member(&response, &["data", "clocks", "expected_publication"]), member(&policy, &window));
    assert_eq!(history_kinds(&response), ["Fetch"]);

    // The source retires at the end of the window and not one microsecond before.
    let expire = |at: i64| {
        let mut value = policy.clone();
        set(&mut value, &["as_of_us"], Json::str(&at.to_string()));
        let Json::Arr(mut events) = member(&value, &["events"]).clone() else { panic!("events") };
        events.push(Json::obj(vec![
            ("kind", Json::str("ExpirePublicationWindow")),
            ("at_us", Json::str(&at.to_string())),
        ]));
        set(&mut value, &["events"], Json::Arr(events));
        value
    };
    let end: i64 = string(member(member(&policy, &window), &["end_us"])).parse().unwrap();
    refuses(expire(end - 1), "FCONC-REF-276");
    let response = Input::new(expire(end)).run(&[], 0);
    assert_eq!(member(&response, &["data", "lifecycle"]), &Json::str("Retired"));
}
