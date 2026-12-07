//! End-to-end rolling revisions preserve history, scope and exact byte bindings.
use fconc_core::gaterec::json::Json;
use std::path::PathBuf;
use std::process::Command;

fn fixture(name: &str) -> Json {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../fixtures/dispatch/{name}.json"));
    Json::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn field<'a>(value: &'a mut Json, key: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("object") };
    &mut fields.iter_mut().find(|(name, _)| name == key).unwrap().1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("array") };
    items
}

fn array(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(items) = value else { panic!("array") };
    items
}

fn first_load(value: &mut Json) -> &mut Json {
    field(&mut array(field(value, "pours"))[0], "loads")
}

fn invoke(name: &str, bytes: &str, exit: i32) -> Json {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("dispatch-replan-{name}.json"));
    std::fs::write(&path, bytes).unwrap();
    let output =
        Command::new(env!("CARGO_BIN_EXE_fconc")).args(["dispatch", "replan", "--input"]).arg(path).output().unwrap();
    assert_eq!(output.status.code(), Some(exit), "{}", String::from_utf8_lossy(&output.stdout));
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    Json::parse(std::str::from_utf8(&output.stdout).unwrap()).unwrap()
}

fn run(name: &str, input: &Json, exit: i32) -> Json {
    invoke(name, &input.encode(), exit)
}

fn revisions(result: &Json) -> &[Json] {
    items(result.get("data").unwrap().get("revisions").unwrap())
}

fn trips(revision: &Json, pour: usize) -> &[Json] {
    items(items(revision.get("pours").unwrap())[pour].get("trips").unwrap())
}

#[test]
fn outage_reroutes_the_tentative_load_and_releases_trucks_at_exact_return() {
    let doc = fixture("replan");
    let out = run("outage", &doc, 0);
    let rows = revisions(&out);
    assert_eq!(rows.len(), 3);
    for (i, (discharged, warm)) in [("0", "0"), ("16", "2"), ("24", "0")].into_iter().enumerate() {
        assert_eq!(rows[i].get("complete_pour_yd3"), Some(&Json::str("24")));
        assert_eq!(rows[i].get("discharged_yd3"), Some(&Json::str(discharged)));
        assert_eq!(rows[i].get("warm_started_pours"), Some(&Json::str(warm)));
        assert_eq!(rows[i].get("dispatch_withheld"), Some(&Json::Bool(false)));
        assert_eq!(rows[i].get("budget_limited"), Some(&Json::Bool(false)));
    }
    let first = trips(&rows[0], 0);
    assert_eq!(first[0].get("alternative"), Some(&Json::str("departed")));
    assert_eq!(first[0].get("batch_us"), Some(&Json::str("0")));
    assert_eq!(first[1].get("plant"), Some(&Json::str("alternate")));
    assert_eq!(first[0].get("finish_us"), first[1].get("discharge_us"));
    assert_eq!(trips(&rows[0], 1)[0].get("batch_us"), first[0].get("return_us"));
    let changes = items(rows[0].get("changes").unwrap());
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].get("load"), Some(&Json::str("second")));
    assert_eq!(changes[0].get("replacement").unwrap().get("alternative"), Some(&Json::str("replacement")));
    assert!(items(rows[2].get("pours").unwrap()).iter().all(|p| p.get("status") == Some(&Json::str("Completed"))));
    assert_eq!(items(rows[2].get("frozen").unwrap()).len(), 3);
    // The completed snapshot has no offered alternatives; its trips come from retained history.
    assert_eq!(trips(&rows[2], 0)[0], first[0]);
}

#[test]
fn a_held_partial_pour_recovers_without_losing_or_double_booking_its_first_load() {
    let out = run("recovery", &fixture("replan_recovery"), 0);
    let rows = revisions(&out);
    let held = &items(rows[0].get("pours").unwrap())[0];
    assert_eq!(held.get("status"), Some(&Json::str("Held")));
    assert_eq!(held.get("trips"), Some(&Json::Null));
    assert_eq!(items(held.get("holds").unwrap())[0].get("reason"), Some(&Json::str("NoFeasibleContinuation")));
    assert_eq!(rows[0].get("complete_pour_yd3"), Some(&Json::str("0")));
    assert_eq!(rows[0].get("discharged_yd3"), Some(&Json::str("8")));
    assert_eq!(rows[1].get("complete_pour_yd3"), Some(&Json::str("24")));
    assert_eq!(rows[1].get("discharged_yd3"), Some(&Json::str("8")));
    assert_eq!(trips(&rows[1], 0)[1].get("alternative"), Some(&Json::str("recovered")));
    assert_eq!(trips(&rows[1], 1)[0].get("alternative"), Some(&Json::str("after-return")));
    let history = &items(rows[0].get("frozen").unwrap())[0];
    assert_eq!(history, &items(rows[1].get("frozen").unwrap())[0]);
}

#[test]
fn downtime_conflicting_with_started_capacity_withholds_all_new_dispatch() {
    let mut doc = fixture("replan");
    array(field(&mut doc, "revisions")).truncate(1);
    let current = field(&mut array(field(&mut doc, "revisions"))[0], "scenario");
    array(field(current, "commitments")).push(Json::obj(vec![
        ("resource", Json::str("A")),
        ("start_us", Json::str("60000000")),
        ("end_us", Json::str("180000000")),
        ("slots", Json::str("1")),
    ]));
    let out = run("conflict", &doc, 0);
    let result = &revisions(&out)[0];
    assert_eq!(result.get("dispatch_withheld"), Some(&Json::Bool(true)));
    for pour in items(result.get("pours").unwrap()) {
        assert_eq!(pour.get("status"), Some(&Json::str("Held")));
        assert_eq!(pour.get("trips"), Some(&Json::Null));
        assert!(
            items(pour.get("holds").unwrap())
                .iter()
                .any(|h| { h.get("reason") == Some(&Json::str("FrozenCapacityConflict")) })
        );
    }
    assert_eq!(items(result.get("frozen").unwrap())[0].get("trip").unwrap().get("batch_us"), Some(&Json::str("0")));
}

#[test]
fn explicit_frozen_loads_preserve_their_original_trip_and_require_unique_selected_identities() {
    let mut doc = fixture("replan");
    array(field(&mut doc, "revisions")).truncate(1);
    let fixed = Json::obj(vec![("pour", Json::str("deck")), ("load", Json::str("second"))]);
    *field(&mut array(field(&mut doc, "revisions"))[0], "frozen") = Json::Arr(vec![fixed.clone()]);
    let out = run("explicit-frozen", &doc, 0);
    let result = &revisions(&out)[0];
    let history = items(result.get("frozen").unwrap());
    assert_eq!(history.len(), 2);
    assert_eq!(history[1].get("reason"), Some(&Json::str("Explicit")));
    let trip = history[1].get("trip").unwrap();
    assert_eq!(trip.get("load"), Some(&Json::str("second")));
    assert_eq!(trip.get("alternative"), Some(&Json::str("original")));
    assert_eq!(trip.get("plant"), Some(&Json::str("plant")));
    assert_eq!(trip.get("batch_us"), Some(&Json::str("120000000")));
    // The alternative plant could serve this load, but the explicit commitment forbids that change.
    assert_eq!(result.get("dispatch_withheld"), Some(&Json::Bool(true)));
    assert_eq!(result.get("complete_pour_yd3"), Some(&Json::str("0")));
    for pour in items(result.get("pours").unwrap()) {
        assert_eq!(pour.get("status"), Some(&Json::str("Held")));
        assert_eq!(pour.get("trips"), Some(&Json::Null));
    }
    let deck = &items(result.get("pours").unwrap())[0];
    assert!(items(deck.get("holds").unwrap()).iter().any(|hold| {
        hold.get("load") == Some(&Json::str("second"))
            && hold.get("reason") == Some(&Json::str("FrozenCapacityConflict"))
    }));

    let mut duplicate = doc.clone();
    array(field(&mut array(field(&mut duplicate, "revisions"))[0], "frozen")).push(fixed);
    run("duplicate-frozen", &duplicate, 2);

    let mut unknown = doc.clone();
    let frozen = array(field(&mut array(field(&mut unknown, "revisions"))[0], "frozen"));
    *field(&mut frozen[0], "load") = Json::str("unknown");
    assert!(run("unknown-frozen", &unknown, 3).get("refusal").unwrap().encode().contains("606"));

    let mut unselected = doc;
    *field(&mut array(field(&mut unselected, "selection"))[0], "trips") = Json::Null;
    assert!(run("unselected-frozen", &unselected, 3).get("refusal").unwrap().encode().contains("606"));
}

#[test]
fn bounded_search_reports_a_held_continuation_limit_with_its_frozen_history() {
    // The core's search_truncation fixture has six loads, eight choices per remaining load,
    // and a final discharge outside the order window. The search limit cannot prove infeasibility.
    let trip = |id: &str, start: i64| {
        Json::obj(vec![
            ("id", Json::str(id)),
            ("plant", Json::str("plant")),
            ("truck", Json::str("A")),
            ("batch_us", Json::Str(start.to_string())),
            ("depart_us", Json::Str((start + 1).to_string())),
            ("discharge_us", Json::Str((start + 2).to_string())),
            ("finish_us", Json::Str((start + 4).to_string())),
            ("return_us", Json::Str((start + 6).to_string())),
        ])
    };
    let mut doc = fixture("replan");
    let initial = field(&mut doc, "initial");
    *field(initial, "pours") = Json::Arr(vec![Json::obj(vec![
        ("id", Json::str("large")),
        ("pump", Json::str("pump")),
        ("opens_us", Json::str("0")),
        ("closes_us", Json::str("200")),
        ("max_gap_us", Json::Null),
        (
            "loads",
            Json::Arr(
                (0..6)
                    .map(|i| {
                        Json::obj(vec![
                            ("id", Json::Str(i.to_string())),
                            ("volume_yd3", Json::str("8")),
                            ("alternatives", Json::Arr(vec![trip("old", i * 10)])),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])]);
    let mut current = initial.clone();
    *field(&mut current, "as_of_us") = Json::str("1");
    for (i, load) in array(first_load(&mut current)).iter_mut().enumerate().skip(1) {
        *field(load, "alternatives") = Json::Arr(
            (0..8).map(|j| trip(&j.to_string(), if i == 5 { 210 } else { i as i64 * 10 })).collect(),
        );
    }
    *field(&mut doc, "selection") = Json::Arr(vec![Json::obj(vec![
        ("pour", Json::str("large")),
        (
            "trips",
            Json::Arr(
                (0..6)
                    .map(|i| Json::obj(vec![("load", Json::Str(i.to_string())), ("alternative", Json::str("old"))]))
                    .collect(),
            ),
        ),
    ])]);
    *field(&mut doc, "revisions") = Json::Arr(vec![Json::obj(vec![
        ("id", Json::str("limited")),
        ("scenario", current),
        ("freeze_until_us", Json::str("1")),
        ("frozen", Json::Arr(vec![])),
    ])]);
    let out = run("search-limit", &doc, 0);
    let result = &revisions(&out)[0];
    assert_eq!(result.get("budget_limited"), Some(&Json::Bool(true)));
    assert_eq!(result.get("dispatch_withheld"), Some(&Json::Bool(false)));
    assert_eq!(result.get("complete_pour_yd3"), Some(&Json::str("0")));
    assert_eq!(result.get("discharged_yd3"), Some(&Json::str("0")));
    let held = &items(result.get("pours").unwrap())[0];
    assert_eq!(held.get("status"), Some(&Json::str("Held")));
    assert_eq!(held.get("trips"), Some(&Json::Null));
    assert_eq!(held.get("wait_reason"), Some(&Json::str("SearchLimit")));
    assert_eq!(items(held.get("holds").unwrap())[0].get("reason"), Some(&Json::str("ContinuationSearchLimit")));
    let history = items(result.get("frozen").unwrap());
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].get("reason"), Some(&Json::str("Started")));
    assert_eq!(history[0].get("trip").unwrap().get("load"), Some(&Json::str("0")));
    assert_eq!(history[0].get("trip").unwrap().get("batch_us"), Some(&Json::str("0")));
    assert_eq!(history[0].get("trip").unwrap().get("return_us"), Some(&Json::str("6")));
}

#[test]
fn withdrawn_future_starts_never_become_executed_history_just_because_time_passes() {
    let mut doc = fixture("replan");
    let initial = field(&mut doc, "initial");
    array(first_load(initial)).truncate(1);
    let first = &mut array(first_load(initial))[0];
    let trip = &mut array(field(first, "alternatives"))[0];
    for (key, value) in [
        ("batch_us", "600000000"),
        ("depart_us", "660000000"),
        ("discharge_us", "720000000"),
        ("finish_us", "840000000"),
        ("return_us", "960000000"),
    ] {
        *field(trip, key) = Json::str(value);
    }
    let mut restored = initial.clone();
    let mut withdrawn = initial.clone();
    array(field(&mut array(first_load(&mut withdrawn))[0], "alternatives")).clear();
    *field(&mut withdrawn, "as_of_us") = Json::str("60000000");
    *field(&mut restored, "as_of_us") = Json::str("1200000000");
    array(field(&mut array(field(&mut doc, "selection"))[0], "trips")).truncate(1);
    *field(&mut doc, "revisions") = Json::Arr(vec![
        Json::obj(vec![
            ("id", Json::str("withheld")),
            ("scenario", withdrawn),
            ("freeze_until_us", Json::str("660000000")),
            ("frozen", Json::Arr(vec![])),
        ]),
        Json::obj(vec![
            ("id", Json::str("elapsed")),
            ("scenario", restored),
            ("freeze_until_us", Json::str("1200000000")),
            ("frozen", Json::Arr(vec![])),
        ]),
    ]);
    let out = run("future", &doc, 0);
    let row = &revisions(&out)[1];
    assert_eq!(row.get("discharged_yd3"), Some(&Json::str("0")));
    assert_eq!(row.get("complete_pour_yd3"), Some(&Json::str("0")));
    let pour = &items(row.get("pours").unwrap())[0];
    assert_eq!(pour.get("status"), Some(&Json::str("Held")));
    assert!(
        items(pour.get("holds").unwrap()).iter().any(|h| h.get("reason") == Some(&Json::str("FrozenStartUnconfirmed")))
    );
}

#[test]
fn selection_uses_names_and_current_alternative_order_cannot_rewrite_frozen_history() {
    let mut doc = fixture("replan");
    array(field(&mut array(field(&mut doc, "selection"))[0], "trips")).reverse();
    for revision in array(field(&mut doc, "revisions")) {
        let current = field(revision, "scenario");
        for pour in array(field(current, "pours")) {
            for load in array(field(pour, "loads")) {
                array(field(load, "alternatives")).reverse();
            }
        }
        array(field(current, "pours")).reverse();
    }
    let out = run("reordered", &doc, 0);
    assert_eq!(trips(&revisions(&out)[0], 1)[1].get("alternative"), Some(&Json::str("replacement")));
    assert_eq!(trips(&revisions(&out)[2], 1)[0].get("batch_us"), Some(&Json::str("0")));
}

#[test]
fn malformed_selection_exact_values_and_revision_limits_are_refused() {
    let original = fixture("replan");
    let mut doc = original.clone();
    let selected = array(field(&mut doc, "selection"));
    selected.push(selected[0].clone());
    run("duplicate-selection", &doc, 2);
    let mut doc = original.clone();
    array(field(&mut array(field(&mut doc, "selection"))[0], "trips")).pop();
    run("missing-selection", &doc, 2);
    let mut doc = original.clone();
    *field(&mut array(field(&mut doc, "revisions"))[0], "freeze_until_us") = Json::Int(60_000_000);
    assert!(run("numeric-clock", &doc, 3).get("refusal").unwrap().encode().contains("175"));
    let mut doc = original.clone();
    let first = array(field(&mut doc, "revisions"))[0].clone();
    *field(&mut doc, "revisions") = Json::Arr(vec![first; 33]);
    run("too-many", &doc, 2);
    let duplicate = original.encode().replacen("\"schema\":", "\"schema\":\"duplicate\",\"schema\":", 1);
    assert!(invoke("duplicate-key", &duplicate, 3).get("refusal").unwrap().encode().contains("175"));
}

#[test]
fn invalid_original_timelines_and_selected_load_identity_changes_refuse() {
    let mut doc = fixture("replan");
    let loads = array(first_load(field(&mut doc, "initial")));
    let mut conflict = array(field(&mut loads[0], "alternatives"))[0].clone();
    *field(&mut conflict, "id") = Json::str("original");
    *field(&mut loads[1], "alternatives") = Json::Arr(vec![conflict]);
    assert!(run("original-conflict", &doc, 3).get("refusal").unwrap().encode().contains("606"));
    let mut doc = fixture("replan");
    let current = field(&mut array(field(&mut doc, "revisions"))[0], "scenario");
    *field(&mut array(first_load(current))[0], "volume_yd3") = Json::str("9");
    assert!(run("identity-rewrite", &doc, 3).get("refusal").unwrap().encode().contains("606"));
}

#[test]
fn replay_is_deterministic_and_binds_exact_source_bytes_at_the_same_path() {
    let raw = fixture("replan").encode();
    let first = invoke("byte-binding", &raw, 0);
    assert_eq!(first, invoke("byte-binding", &raw, 0));
    let changed = invoke("byte-binding", &(raw + "\n"), 0);
    assert_ne!(first.get("anchor").unwrap().get("data_hash"), changed.get("anchor").unwrap().get("data_hash"));
    assert_ne!(first.get("data").unwrap().get("input_digest"), changed.get("data").unwrap().get("input_digest"));
    assert_eq!(revisions(&first), revisions(&changed));
    assert_eq!(first.get("epistemic").unwrap().get("decision_grade"), Some(&Json::Bool(false)));
}
