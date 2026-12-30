//! Discovery outputs derived from the executable verb registry and generated refusal enum.

use crate::{
    Json,
    fields::EXPLAINED,
    verbs::{ALL, Verb},
};
use fconc_core::refusal::RefusalCode;

/// A discovery or read-only diagnostic document; physical quality outputs use their own typed structures.
#[derive(Clone, Debug)]
pub struct JsonDocument(pub Json);

impl JsonDocument {
    /// The discovery result.
    #[must_use]
    pub fn to_json(&self) -> Json {
        self.0.clone()
    }
}

/// Reproducible inventory compiled from replayed forecast tapes and verified RFC 3161 sidecars.
#[derive(Clone, Debug)]
pub struct ForecastLanes;

impl ForecastLanes {
    /// The offline catalog ships with the binary. The workspace tests rebuild it from the source records.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::parse(include_str!("../../../archive/forecasts/lanes.json")).expect("validated forecast lane catalog")
    }
}

/// An explanation of a code, not an occurrence of that refusal.
#[derive(Clone, Debug)]
pub struct RefusalOutput(pub RefusalCode);

impl RefusalOutput {
    /// The registered exit/effect semantics of the explained code.
    #[must_use]
    pub fn to_json(&self) -> Json {
        refusal_json(self.0)
    }
}

pub(crate) fn refusal_fields(code: RefusalCode, also: &[RefusalCode]) -> Vec<(&'static str, Json)> {
    // Only a complete, already-registered, argument-free discovery command is executable here.
    // Other registry templates may need IDs or required fields: keep them descriptive, never substitute input.
    let fix = match code.fix_cmd() {
        Some("fconc capabilities --json") => {
            Json::obj(vec![("verb", Json::str("capabilities")), ("argv", Json::Arr(vec![Json::str("--json")]))])
        }
        _ => Json::Null,
    };
    vec![
        ("code", Json::Str(code.to_string())),
        ("name", Json::str(code.name())),
        ("fix_cmd", fix),
        ("also_failed", Json::Arr(also.iter().map(|code| Json::Str(code.to_string())).collect())),
    ]
}

/// Render the generated refusal metadata without laundering its exit into the enclosing command.
#[must_use]
pub fn refusal_json(code: RefusalCode) -> Json {
    Json::obj(vec![
        ("code", Json::Str(code.to_string())),
        ("name", Json::str(code.name())),
        ("meaning", Json::str(code.meaning())),
        ("exit", Json::Int(i128::from(code.exit()))),
        ("effect_state", Json::str(code.effect_state().wire())),
        ("fix_cmd_template", code.fix_cmd().filter(|fix| runnable(fix)).map_or(Json::Null, Json::str)),
        ("fix_hint", hint(code).map_or(Json::Null, Json::str)),
        ("section", Json::str(code.section())),
    ])
}

/// All executable commands, including examples, schemas and reachable failures.
#[must_use]
pub fn registry_json() -> Json {
    Json::obj(vec![
        ("milestone", Json::str("M0")),
        (
            "scope",
            Json::str(
                "Read-only Sim calculators and supplied economic, conservation and paired forecast replays, a compiled public forecast archive, source-rights and availability audits, complete supplied quality investigations, local ledger integrity diagnostics, and commands that repair an interrupted local ledger, back one up, restore one, and keep the project's real forecasts in one; sealer integration is pending.",
            ),
        ),
        (
            "verbs",
            Json::Arr(
                ALL.iter()
                    .map(|verb| verb_json(*verb))
                    .collect(),
            ),
        ),
    ])
}

/// One executable command, as the registry has it.
#[must_use]
pub fn verb_json(verb: Verb) -> Json {
    let spec = verb.spec();
    Json::obj(vec![
        ("name", Json::str(spec.name)),
        ("summary", Json::str(spec.summary)),
        ("kind", Json::str(spec.kind)),
        ("worlds", Json::Arr(vec![Json::str("Sim")])),
        ("input_schema", Json::str(spec.input_schema)),
        ("output_schema", Json::str(spec.output_schema)),
        ("arguments", Json::Arr(spec.arguments.iter().map(|v| Json::str(v)).collect())),
        ("examples", Json::Arr(spec.examples.iter().map(|v| Json::str(v)).collect())),
        ("mistakes", Json::Arr(spec.mistakes.iter().map(|v| Json::str(v)).collect())),
        ("next_action", Json::str(spec.next_action)),
        (
            "refusals",
            Json::Arr(
                spec.refusals.iter().map(|n| Json::Str(format!("FCONC-REF-{n:03}"))).collect(),
            ),
        ),
        ("exits", Json::Arr(spec.exits.iter().map(|n| Json::Int(i128::from(*n))).collect())),
    ])
}

/// The commands whose explanations name a word in backticks, such as the `schema` of one of several input formats.
#[must_use]
pub fn commands_that_explain(word: &str) -> Vec<&'static str> {
    let quoted = format!("`{word}`");
    let schemas: Vec<&str> = EXPLAINED
        .iter()
        .filter(|(_, texts)| texts.iter().any(|(_, text)| text.contains(&quoted)))
        .flat_map(|(schemas, _)| schemas.iter().copied())
        .collect();
    ALL.iter()
        .map(|verb| verb.spec())
        .filter(|spec| schemas.contains(&spec.input_schema) || schemas.contains(&spec.output_schema))
        .map(|spec| spec.name)
        .collect()
}

/// Whether a fix in the registry is a command that this program has. Many name commands of the plan that are not built.
pub(crate) fn runnable(fix: &str) -> bool {
    let words: Vec<&str> = fix.split_whitespace().collect();
    let Some((&"fconc", rest)) = words.split_first() else { return false };
    let named = |verb: &&Verb| rest.starts_with(&verb.spec().name.split_whitespace().collect::<Vec<_>>());
    let Some(verb) = ALL.iter().find(named) else { return false };
    // An option that the command does not take makes the whole fix useless.
    let taken = |option: &str| {
        verb.spec().arguments.iter().any(|argument| argument.split([' ', '[', ']', '|', '(', ')']).any(|word| word == option))
    };
    let options = rest.iter().filter(|word| word.starts_with("--") && **word != "--json").all(|option| taken(option));
    // `robot-docs` has a view for each group and each command, and few others. The plan names more.
    let view = match rest {
        ["robot-docs", "schema", id, ..] => schema_json(id).is_some(),
        ["robot-docs", about @ ..] if !about.is_empty() => {
            let about = about.join(" ");
            let names = |verb: &Verb| {
                let name = verb.spec().name;
                name == about || name.split_once(' ').is_some_and(|(group, _)| group == about)
            };
            ["guide", "exit-codes", "refusals"].contains(&about.as_str()) || ALL.iter().any(names)
        }
        _ => true,
    };
    options && view
}

/// The registry's words on how to mend a refusal, unless they send the user to a command that this program lacks.
pub(crate) fn hint(code: RefusalCode) -> Option<&'static str> {
    code.fix_hint()
        .filter(|hint| hint.split('`').skip(1).step_by(2).filter(|quoted| quoted.starts_with("fconc ")).all(runnable))
}

/// Machine-readable shape notes for the implemented schemas.
#[must_use]
pub fn schema_json(id: &str) -> Option<Json> {
    let known = id == "FMT-ENV-1"
        || ALL.iter().any(|verb| {
            let spec = verb.spec();
            spec.input_schema == id || spec.output_schema == id
        });
    if !known {
        return None;
    }
    let descriptions: &[&str] = match id {
        "FMT-QUALITY-SEASON-IN-1" => &["schema", "protocol", "season_start_us", "season_end_us", "as_of_us", "roster", "reports"],
        "FMT-QUALITY-SEASON-OUT-1" => &[
            "schema", "scope", "input_digest", "writes_performed", "season_start_us", "season_end_us",
            "as_of_us", "report_horizon_us", "status", "protocol", "tests", "cases", "case_aliases",
            "case_events", "synthetic_identity_map", "limitations",
        ],
        "FMT-QUALITY-INVESTIGATION-OUT-1" => &[
            "scope",
            "maturity",
            "input_digest",
            "writes_performed",
            "status",
            "case_scope",
            "specified_strength",
            "original_test",
            "validity_finding",
            "structural_finding",
            "core_disposition",
            "follow_up_disposition",
            "core_assessment",
            "branches",
            "pending_mandatory",
            "event_count",
            "trace",
            "synthetic_identity_map",
            "supplied",
            "limitations",
        ],
        "FMT-SOURCES-AVAILABILITY-OUT-1" => &[
            "schema",
            "scope",
            "provenance_status",
            "input_digest",
            "input_digest_algorithm",
            "writes_performed",
            "source",
            "as_of_us",
            "lifecycle",
            "clocks_through_us",
            "clocks",
            "history",
            "archive",
            "support_results",
            "assertions",
            "current_assertions",
            "input",
            "limitations",
        ],
        "FMT-SOURCES-AUDIT-OUT-1" => &[
            "schema",
            "scope",
            "provenance_status",
            "input_digest",
            "input_digest_algorithm",
            "writes_performed",
            "source_count",
            "sources",
            "request",
            "output_work_kind",
            "requested_operation",
            "admitted",
            "effective_right",
            "operation_rights",
            "obligations",
            "violations",
            "limitations",
        ],
        "FMT-ECON-REPLAY-OUT-1" => &[
            "scope",
            "input_status",
            "input_digest",
            "anchor_us",
            "last_event_us",
            "money",
            "events_applied",
            "exposure_count",
            "cash_flow_count",
            "totals",
            "exposures",
            "cash_flows",
            "limitation",
        ],
        "FMT-LEDGER-AUDIT-OUT-1" => &[
            "scope",
            "input_digest",
            "writes_performed",
            "molecular_unit",
            "elemental_unit",
            "energy_quantum",
            "delivery_quantum",
            "inventory",
            "transitions",
            "quantizations",
            "observations",
            "carbon",
            "limitations",
        ],
        "FMT-FORECAST-SCORECARD-1" => &[
            "schema",
            "scope",
            "provenance_status",
            "input_digest",
            "input_digest_algorithm",
            "rule",
            "direction",
            "differential",
            "normalization",
            "aggregation",
            "sample_unit",
            "inference",
            "skill_count",
            "limitation",
            "lane",
            "candidate_protocol",
            "baseline_protocol",
            "target_unit",
            "expected_series",
            "expected_periods",
            "expected_pairs",
            "resolved_pairs",
            "unresolved_pairs",
            "registered_periods",
            "complete_periods",
            "incomplete_periods",
            "rows",
            "periods",
            "complete_panel_mean",
        ],
        "FMT-CERT-1" => &[
            "format",
            "command",
            "build",
            "inputs",
            "determinism",
            "numeric_profile",
            "answer",
            "anchor",
            "limitation",
            "certificate",
        ],
        "FMT-REPLAY-OUT-1" => &[
            "scope",
            "input_digest",
            "certificate",
            "command",
            "same_answer",
            "answer_exit",
            "answer_bytes",
            "answer_root",
            "files_checked",
            "determinism",
            "certified_on",
            "replayed_on",
            "same_program",
            "limitation",
        ],
        "FMT-CALIBRATION-OUT-2" => &[
            "scope",
            "subject",
            "input_digest",
            "promise",
            "confidence",
            "independent_periods",
            "baseline",
            "verdict",
            "whole",
            "strata",
            "support",
            "monitors",
            "skill_count",
            "limitation",
        ],
        "FMT-FORECAST-LANES-OUT-1" => {
            &["scope", "last_evidence_us", "counting_basis", "mis_listing_source", "inputs", "lanes"]
        }
        "FMT-QUALITY-FCR-OUT-1" => &[
            "scope",
            "maturity",
            "rule",
            "source",
            "table_evidence",
            "specified_strength",
            "basis",
            "k_n",
            "trend_candidate",
            "individual_candidate",
            "required_strength",
            "margin",
            "governing",
            "target",
            "target_meets_floor",
        ],
        "FMT-QUALITY-EVALUATE-OUT-1" => {
            &["scope", "rule", "protocol", "tests", "trend_episode_count", "trend_episodes", "limitation"]
        }
        "FMT-QUALITY-CORES-OUT-1" => &[
            "scope",
            "maturity",
            "measurand",
            "source",
            "reference_status",
            "case_scope",
            "specified_strength",
            "cores",
            "mean",
            "minimum",
            "mean_threshold",
            "minimum_threshold",
            "mean_meets_threshold",
            "minimum_meets_threshold",
        ],
        "FMT-LEDGER-VERIFY-OUT-1" | "FMT-LEDGER-RESTORE-VERIFY-OUT-1" => &[
            "scope",
            "store",
            "store_state",
            "writes_performed",
            "checkpoint",
            "expected_checkpoint",
            "checks",
            "limitation",
        ],
        "FMT-LEDGER-ANCHOR-OUT-1" => &[
            "scope",
            "store",
            "writes_performed",
            "checkpoint",
            "anchor",
            "authority",
            "held",
            "limitation",
        ],
        "FMT-FORECAST-IMPORT-OUT-1" => &[
            "scope",
            "store",
            "created",
            "input_digest",
            "witness_digest",
            "replayed",
            "added_registrations",
            "added_timestamps",
            "already_held",
            "checkpoint",
            "lanes",
            "limitation",
        ],
        "FMT-FORECAST-REGISTER-OUT-1" => &[
            "scope",
            "lane",
            "period",
            "cutoff",
            "release",
            "terms",
            "input_digest",
            "next",
            "counted",
            "late",
            "unwitnessed",
            "forecasts",
            "authority",
            "kept",
            "limitation",
        ],
        "FMT-FORECAST-RESULTS-OUT-1" => &[
            "scope",
            "store",
            "checkpoint",
            "figures",
            "scored",
            "methods",
            "forecasts",
            "forecasts_left_out",
            "not_scored",
            "limitation",
        ],
        "FMT-LEDGER-RECOVER-APPLY-OUT-1" => &[
            "scope",
            "store",
            "store_state",
            "writes_performed",
            "checkpoint",
            "receipt",
            "archive",
            "archived_files",
            "archived_journal_bytes",
            "limitation",
        ],
        "FMT-LEDGER-BACKUP-OUT-1" => &[
            "scope",
            "store",
            "file",
            "bytes",
            "writes_performed",
            "same_disk",
            "checkpoint",
            "checks",
            "keep",
            "limitation",
        ],
        "FMT-LEDGER-RESTORE-OUT-1" => &[
            "scope",
            "folder",
            "store",
            "store_state",
            "writes_performed",
            "checkpoint",
            "expected_checkpoint",
            "checks",
            "limitation",
        ],
        "FMT-LEDGER-RECOVER-OUT-1" => &[
            "scope",
            "store",
            "store_state",
            "preview_only",
            "writes_performed",
            "checkpoint",
            "committed_journal_bytes",
            "tail_bytes",
            "orphan_files",
            "path_encoding",
            "needs_recovery",
            "apply_via",
            "recovery_scope",
            "limitation",
        ],
        "FMT-FORECAST-SCORE-OUT-1" => &[
            "scope",
            "maturity",
            "source",
            "rule",
            "target_unit",
            "forecast",
            "outcome",
            "score",
            "normalization",
            "direction",
            "limitation",
        ],
        "FMT-KILN-ASH-IN-1" => {
            &["schema", "heat_basis", "heat_gj_per_t", "major_pct", "feed", "target_lsf", "fires"]
        }
        "FMT-KILN-ASH-OUT-1" => &[
            "scope",
            "input_digest",
            "credit",
            "heat_gj_per_t",
            "major_pct",
            "target_lsf",
            "feed",
            "fires",
            "checks",
            "limitation",
        ],
        "FMT-KILN-CARBON-IN-1" => &["schema", "year", "cement_short_tons", "kilns"],
        "FMT-KILN-CARBON-OUT-1" => &[
            "scope",
            "input_digest",
            "year",
            "plant",
            "among_plants",
            "kilns",
            "assumed",
            "report",
            "credit",
            "limitation",
        ],
        "FMT-KILN-STOCK-IN-1" => &[
            "schema", "today", "kiln", "overhaul", "clinker_store", "clinker_bought", "clinker_offered", "mills",
            "cement_silos", "sales",
        ],
        "FMT-KILN-STOCK-OUT-1" => &[
            "scope", "input_digest", "credit", "today", "until", "runs_percent", "plays", "plan", "without_overhaul",
            "starts", "moves", "offered", "one_plant", "played_with", "region", "limitation",
        ],
        "FMT-KILN-YEAR-IN-1" => &[
            "schema", "kiln", "overhaul", "clinker_store", "mills", "cement_silos", "sales",
        ],
        "FMT-KILN-YEAR-OUT-1" => &[
            "scope", "input_digest", "credit", "runs_percent", "kiln_makes_tons", "sales_need_tons", "best", "yours",
            "nearly_as_good", "without_overhaul_short_tons", "stores", "one_plant", "starts", "ways", "played_with",
            "region", "limitation",
        ],
        "FMT-KILN-LINE-IN-1" => &["schema", "heat_basis", "like", "line", "changes"],
        "FMT-KILN-LINE-OUT-1" => &[
            "scope",
            "input_digest",
            "credit",
            "line",
            "heat_by_elements_gj_per_t",
            "cases",
            "checks",
            "limitation",
        ],
        "FMT-KILN-CLINKER-OUT-1" => &["scope", "route", "basis", "result", "limitation"],
        "FMT-KILN-CALCINE-OUT-1" => &["scope", "solids", "co2", "carbon", "limitation"],
        "FMT-MARKET-RESERVE-IN-1" => &["schema", "plant_window", "terms", "award_probabilities"],
        "FMT-MARKET-RESERVE-OUT-1" => &[
            "scope",
            "input_digest",
            "resource",
            "volume_yd3",
            "nominal_usd_year",
            "reserved",
            "converted",
            "expired",
            "firm",
            "break_even",
            "valuations",
        ],
        "FMT-YIELD-AUDIT-IN-1" => {
            &["schema", "support", "batch_scale", "stock", "loads", "weighed_cement", "calibrations"]
        }
        "FMT-YIELD-AUDIT-OUT-1" => &["scope", "input_digest", "loads", "period", "limitation"],
        "FMT-YIELD-CAUSES-IN-1" => &[
            "schema", "plant", "silo", "batch_scale", "cement_usd_per_ton", "readings", "scale_test", "draw_down",
            "fresh_tests",
        ],
        "FMT-YIELD-CAUSES-OUT-1" => &[
            "scope", "input_digest", "plant", "silo", "batch_scale", "causes", "period", "totals", "readings",
            "with_batching", "with_stock", "scale_test", "draw_down", "dosing", "water", "noise_rule", "limitation",
        ],
        "FMT-MIX-SOLVE-IN-1" | "FMT-MIX-CHECK-IN-1" => &[
            "schema", "water_model", "nominal_usd_year", "volume_m3", "air_fraction",
            "dosage_water_kg", "water_density_kg_m3", "water_usd_per_kg",
            "minimum_cementitious_kg", "max_water_cementitious_ratio", "max_scm_fraction",
            "materials", "max_pivots",
        ],
        "FMT-MIX-SOLVE-OUT-1" => &[
            "scope", "input_digest", "nominal_usd_year", "water_model", "limits",
            "solve_status", "verified_optimal", "batch", "limitation",
        ],
        "FMT-MIX-CHECK-OUT-1" => &[
            "scope", "input_digest", "recipe_digest", "nominal_usd_year", "water_model", "limits",
            "feasible", "verified_optimal", "candidate_cost_usd", "verified_lower_bound_usd",
            "gap_usd", "batch", "as_batched", "constraints", "limitation",
        ],
        "FMT-MIX-COMPARE-IN-1" => &["schema", "at", "reference", "candidate", "cement_response"],
        "FMT-MIX-COMPARE-OUT-1" => &[
            "schema", "scope", "maturity", "input_digest", "comparison_kind", "acceptance_probability_status",
            "reference_kind", "matched_scope", "reference", "candidate", "difference_direction",
            "required_average_reduction_psi", "cement_equivalent", "limitations",
        ],
        "FMT-MIX-MATCH-RISK-IN-1" => &[
            "schema", "at", "target_probability", "reference", "candidate", "reference_law", "candidate_law",
            "cement_response",
        ],
        "FMT-MIX-MATCH-RISK-OUT-1" => &[
            "schema", "scope", "law_scope", "probability_semantics", "matching_rule", "input_digest",
            "target_probability", "matched_scope", "series_test_count", "reference", "candidate",
            "achieved_probabilities_equal", "difference_direction", "required_mean_reduction_psi",
            "documented_floor_reduction_psi", "cement_equivalent", "empirical_calibration",
            "generalizes_to_unlisted_paths", "limits", "limitations",
        ],
        "FMT-TWIN-BOUNDS-IN-1" => &[
            "schema", "basis", "assets", "disclosures", "functionals", "max_pivots_per_endpoint",
        ],
        "FMT-TWIN-BOUNDS-OUT-1" => &[
            "scope", "input_digest", "basis", "assets", "supplied_disclosures", "fitted_provenance_clusters",
            "constraints", "implicit_nonnegativity", "max_pivots_per_endpoint", "results", "capacity_years",
            "limitation",
        ],
        "FMT-TWIN-OWNERS-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "since", "through", "on", "plant", "sales", "held", "record",
            "counts", "limitation",
        ],
        "FMT-CLAIM-ASSESS-OUT-1" => &[
            "scope", "last_evidence_us", "plant", "as_of", "taken_for", "used_for", "tonnes", "assessment", "digest",
            "claim", "check", "limitation",
        ],
        "FMT-TWIN-PLANTS-OUT-1" => &[
            "scope", "last_evidence_us", "sources", "plants_in_table", "plants", "nearest", "nation", "districts",
            "kilns_closed", "limitation",
        ],
        "FMT-TWIN-TERMINALS-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "terminals_in_table", "terminals", "states", "left_out",
            "limitation",
        ],
        "FMT-TWIN-DOCKS-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "year", "ships", "docks_in_table", "docks", "districts",
            "limitation",
        ],
        "FMT-TWIN-ASH-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "year", "unit", "asked", "national", "states",
            "plants_in_table", "plants", "limitation",
        ],
        "FMT-TWIN-CLOSINGS-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "edition", "unit", "near", "within_km", "late_years",
            "sellers", "sold_2025", "left", "overdue_sold_2025", "idle_sold_2025", "by_coal", "plants",
            "others", "others_made_2025", "other_plants", "record", "limitation",
        ],
        "FMT-TWIN-MARKET-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "edition", "unit", "months", "nation", "states",
            "destinations", "clinker_made", "shipped_from", "imports", "clinker_imports", "limitation",
        ],
        "FMT-TWIN-TRENDS-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "prices", "construction", "canada_sales",
            "canada_rail", "limitation",
        ],
        "FMT-TWIN-AIR-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "nation", "rules", "plants", "limitation",
        ],
        "FMT-TWIN-BIDS-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "source", "first_bid", "last_bid", "bids", "left_out",
            "recent_from", "groups", "sizes", "items", "limitation",
        ],
        "FMT-MIRROR-CATALOG-OUT-1" => &["scope", "last_evidence_us", "sources_in_registry", "sources", "limitation"],
        "FMT-MIRROR-RIGHTS-OUT-1" => &[
            "scope", "last_evidence_us", "asked", "sources", "operation", "allowed", "right", "obligations", "quotes",
            "limitation",
        ],
        "FMT-MIRROR-CLOCKS-OUT-1" => &["scope", "last_evidence_us", "asked", "at", "files", "limitation"],
        "FMT-MIRROR-VERIFY-OUT-1" => &[
            "scope", "input_digest", "input_digest_algorithm", "good", "not_checked", "lost", "files", "limitation",
        ],
        "FMT-TWIN-HAUL-OUT-1" => &[
            "scope", "last_evidence_us", "months", "credit", "sources", "county_tons", "without", "tons", "haul_tm",
            "haul_tm_with_all", "mean_km", "within", "origins", "states", "counties", "checks", "limitation",
        ],
        "FMT-TWIN-HEAT-OUT-1" => &["scope", "last_evidence_us", "credit", "made_with", "cases", "limitation"],
        "FMT-TWIN-SHOCK-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "months", "demand", "loss", "origins", "checks",
            "limitation",
        ],
        "FMT-TWIN-RAIL-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "years", "from", "to", "moves_tons", "moves", "regions",
            "totals", "prices", "checks", "limitation",
        ],
        "FMT-TWIN-ROUTE-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "rates", "assumed", "county_tons", "from", "to", "ways",
            "nation", "places", "within", "cheapest_for", "terminals", "markets", "map", "checks", "limitation",
        ],
        "FMT-TWIN-STOCK-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "ends", "districts", "years", "stopped", "left_out",
            "checks", "limitation",
        ],
        "FMT-TWIN-SWING-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "year", "freight", "use", "areas", "origins", "left_out",
            "left_out_percent", "at_odds", "swung", "checks", "limitation",
        ],
        "FMT-TWIN-RUN-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "starts", "areas", "districts", "run", "checks",
            "limitation",
        ],
        "FMT-TWIN-POUR-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "reports", "rule", "spread", "tested", "told", "pours",
            "checks", "limitation",
        ],
        "FMT-MIX-CHANGE-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "reports", "rule", "width", "aci", "tested", "early",
            "told", "swaps", "mixes", "checks", "limitation",
        ],
        "FMT-REG-JURISDICTION-IN-1" => &["schema", "places"],
        "FMT-REG-JURISDICTION-OUT-1" => &[
            "scope", "input_digest", "msha", "osha", "open", "places", "valid", "record", "silica", "agreement",
            "credit", "limitation",
        ],
        "FMT-REG-STATUS-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "checked", "valid", "record", "supposed", "instruments", "limitation",
        ],
        "FMT-REG-BINDING-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "checked", "site", "valid", "record", "kiln_begun",
            "kiln_modified", "burns_waste", "rules", "ahead", "watch", "reports", "reach", "limitation",
        ],
        "FMT-MIX-SALT-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "rule", "tested", "told", "mixes", "checks", "limitation",
        ],
        "FMT-UNITS-CONVERT-IN-1" | "FMT-UNITS-EXPLAIN-IN-1" => &["q", "dim", "unit", "basis"],
        "FMT-UNITS-CONVERT-OUT-1" => &[
            "given",
            "result",
            "bridges",
            "free_water",
            "quantity",
            "quantity_needs",
            "receipts",
            "input_digest",
            "limitation",
        ],
        "FMT-UNITS-BRIDGES-OUT-1" => &["bridges", "units", "limitation"],
        "FMT-UNITS-EXPLAIN-OUT-1" => &[
            "dimension",
            "given",
            "in_units",
            "largest",
            "quantity",
            "quantity_needs",
            "adds_up",
            "why_not",
            "bridges",
            "receipts",
            "input_digest",
            "limitation",
        ],
        "FMT-QUALITY-TARGET-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "tested", "added_psi", "told", "needs",
            "needs_in_known_months", "rule_kept", "wander", "by_month", "by_required", "checks", "limitation",
        ],
        "FMT-QUALITY-EARLY-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "left_out", "tested", "rule", "told", "by_age", "by_month",
            "by_year", "by_strength", "misses", "checks", "limitation",
        ],
        "FMT-MIX-SETTING-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "rule", "tested", "times_as_long", "told", "checks",
            "limitation",
        ],
        "FMT-MIX-WAIT-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "rule", "tested", "times_as_long", "told", "mixes",
            "checks", "limitation",
        ],
        "FMT-TWIN-ENERGY-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "fuels", "stone_t_co2_per_t", "kilns", "power", "carbon",
            "swapped", "at_odds", "checks", "limitation",
        ],
        "FMT-TWIN-COST-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "year", "cement", "not_made", "concrete", "states",
            "checks", "limitation",
        ],
        "FMT-TWIN-PRICE-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "districts", "nation", "rows", "at_odds", "checks",
            "limitation",
        ],
        "FMT-TWIN-STOPS-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "kilns", "lengths", "again", "back", "plant", "stop",
            "year", "checks", "limitation",
        ],
        "FMT-TWIN-READYMIX-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "checks", "states", "columns", "places", "limitation",
        ],
        "FMT-TWIN-WEATHER-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "source", "year", "plants", "stations", "day", "limitation",
        ],
        "FMT-GYM-PLAY-OUT-1" => &[
            "scope", "ground", "seed", "dispatcher", "rules", "opens", "closes", "plants", "trucks", "orders", "stops",
            "log", "money", "ceiling", "bad_luck", "limitation",
        ],
        "FMT-GYM-LOADS-OUT-1" => &[
            "scope", "ground", "seed", "dispatcher", "setting", "materials", "summary", "loads", "reasons", "sources",
            "limitation",
        ],
        "FMT-GYM-COMPARE-OUT-1" => &[
            "scope", "ground", "first", "second", "seeds", "seeds_are_for", "days", "mean_first", "mean_second",
            "mean_difference", "interval_95", "deviation", "pairing_gain", "mean_ceiling", "mean_bad_luck",
            "share_of_the_way", "second_worse_on", "lines", "each_day", "rules", "limitation",
        ],
        "FMT-GYM-ENV-OUT-1" => &["scope", "ground", "days", "alarm", "rules", "limitation"],
        "FMT-MILL-BILL-IN-1" => &[
            "schema", "tariff_from", "year", "mill", "silo", "periods", "any_hour_usd_per_kw", "hours", "holidays",
        ],
        "FMT-MILL-BILL-OUT-1" => &[
            "scope", "input_digest", "tariff_from", "year", "periods", "ways", "run_if_silo_holds", "limitation",
        ],
        "FMT-MILL-HOURS-IN-1" => &["schema", "mill", "silo", "hours"],
        "FMT-MILL-HOURS-OUT-1" => &[
            "scope", "input_digest", "busy_percent", "left_counts_at_usd_per_mwh", "plan", "until_full", "saves_usd",
            "runs_empty_at", "hours", "limitation",
        ],
        "FMT-MILL-YEAR-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "areas", "plans", "told", "by_year", "limitation",
        ],
        "FMT-GYM-DAY-IN-1" => &[
            "schema", "truck_holds_yd3", "closes", "load_minutes", "yard_minutes", "wash_minutes", "plants", "trucks",
            "orders", "stops",
        ],
        "FMT-GYM-DAY-OUT-1" => &[
            "scope", "input_digest", "dispatcher", "days", "late_sites", "means", "day", "orders", "timetable",
            "fleets", "limitation",
        ],
        "FMT-GYM-FLEET-OUT-1" => &[
            "scope", "last_evidence_us", "credit", "sources", "survey", "costs", "days", "usual_yards_a_day",
            "years", "working_days", "told", "areas", "seasons", "columns", "grid", "checks", "limitation",
        ],
        "FMT-DISPATCH-ECONOMICS-IN-1" => &["schema", "simulation", "contract"],
        "FMT-DISPATCH-ECONOMICS-OUT-1" => &[
            "schema", "scope", "conduct_scope", "accounting_scope", "permission_to_release", "input_digest",
            "result_digest", "result_digest_domain", "planning", "execution", "money", "economic_horizon_us",
            "payment_horizon_inclusive", "exposure_count", "open_exposure_count", "unresolved_outcome_count",
            "outcomes", "postings", "exposures", "cash_flows", "applied_payments", "deferred_payments",
            "totals", "supplied", "limitations",
        ],
        "FMT-DISPATCH-SIMULATE-IN-1" => &["schema", "initial", "until_us", "events", "budget"],
        "FMT-DISPATCH-SIMULATE-OUT-1" => &[
            "schema", "scope", "conduct_scope", "permission_to_release", "input_digest",
            "started_at_us", "as_of_us", "until_us", "stop", "pending_at_us", "work", "batched_yd3",
            "discharged_yd3", "returned_yd3", "cancelled_pours", "executions", "decisions",
            "trace", "trace_digest", "trace_digest_algorithm", "limitations",
        ],
        "FMT-DISPATCH-REPLAN-IN-1" => &["schema", "initial", "selection", "revisions"],
        "FMT-DISPATCH-REPLAN-OUT-1" => &[
            "scope", "input_digest", "history_basis", "conduct_scope", "initial_as_of_us",
            "initial_pours", "revisions",
        ],
        "FMT-DISPATCH-PLAN-IN-1" => &["schema", "as_of_us", "resources", "commitments", "pours"],
        "FMT-DISPATCH-PLAN-OUT-1" => &[
            "scope",
            "input_digest",
            "objective",
            "served_yd3",
            "pours",
            "oracle",
            "repair",
            "conduct_scope",
        ],
        "FMT-RAWMIX-SOLVE-IN-1" => &[
            "schema",
            "basis",
            "lsf_convention",
            "set_kind",
            "nominal_usd_year",
            "dry_tonnes",
            "windows",
            "lots",
            "members",
            "outer_box",
            "max_pivots",
        ],
        "FMT-RAWMIX-SOLVE-OUT-1" => &[
            "scope",
            "input_digest",
            "certificate_scope",
            "basis",
            "lsf_convention",
            "nominal_usd_year",
            "total_dry_t",
            "draws",
        ],
        "FMT-QUALITY-APPROVALS-IN-1" => &["schema", "approvals", "uses"],
        "FMT-QUALITY-APPROVALS-OUT-1" => {
            &["scope", "input_digest", "issued_by_fc", "approvals", "uses", "uncovered", "limitation"]
        }
        "FMT-MATURITY-APPLICABILITY-IN-1" => {
            &["schema", "mix_version", "dosage_w_cm", "first_contact_us", "as_of_us", "clock", "history", "calibration"]
        }
        "FMT-MATURITY-APPLICABILITY-OUT-1" => {
            &["scope", "input_digest", "clock", "exposures", "applicability", "limitation"]
        }
        "FMT-RAWMIX-CLINKER-IN-1" => &[
            "schema",
            "basis",
            "lsf_convention",
            "heat_basis",
            "heat_gj_per_t",
            "major_pct",
            "nominal_usd_year",
            "clinker_t",
            "windows",
            "limits",
            "lots",
            "members",
            "fires",
        ],
        "FMT-RAWMIX-CLINKER-OUT-1" => &[
            "scope",
            "input_digest",
            "credit",
            "certificate_scope",
            "nominal_usd_year",
            "clinker_t",
            "heat_gj_per_t",
            "major_pct",
            "fires",
            "limitation",
        ],
        "FMT-RAWMIX-CHECK-IN-1" => &[
            "schema", "basis", "lsf_convention", "set_kind", "nominal_usd_year", "dry_tonnes", "windows", "lots",
            "members", "outer_box", "max_pivots",
        ],
        "FMT-RAWMIX-CHECK-OUT-1" => &[
            "scope",
            "input_digest",
            "recipe_digest",
            "certificate_scope",
            "nominal_usd_year",
            "feasible_on_set",
            "verified_optimal",
            "draw_cost_usd",
            "constraints",
        ],
        "FMT-DISPATCH-RESERVATIONS-OUT-1" => &[
            "scope",
            "input_digest",
            "as_of_us",
            "applied_events",
            "duplicate_events",
            "allocations",
            "availability",
            "limitation",
        ],
        "FMT-BATCH-WATER-OUT-1" => &[
            "scope",
            "aggregate_correction",
            "dosage_water",
            "dosage_w_cm",
            "total_water",
            "phases",
            "wash_solids",
            "limitation",
        ],
        "FMT-LOAD-LIMITS-IN-1" => &[
            "schema", "units", "context", "gross", "required_constraints", "constraints",
        ],
        "FMT-LOAD-LIMITS-OUT-1" => &[
            "scope", "input_digest", "evaluation", "rule_scope", "permission_to_release", "units",
            "verdict", "admissible", "admission_refusal", "gross_lb", "findings", "constraints",
            "supplied", "limitation",
        ],
        "FMT-LOADEV-1" => &["schema", "world", "mixes", "loads"],
        "FMT-LOAD-TICKETS-OUT-1" => &[
            "scope", "input_digest", "summary", "mixes", "tickets", "without_ticket", "limitation",
        ],
        "FMT-RECON-RUN-IN-1" => &["schema", "world", "clock", "contracts", "invoices", "credits"],
        "FMT-RECON-RUN-OUT-1" => &[
            "scope", "input_digest", "billing_digest", "summary", "contracts", "plants", "items", "conceded",
            "unsettled", "limitation",
        ],
        "FMT-RECON-MARGIN-IN-1" => &["schema", "world", "materials", "truck", "each_batch", "each_yd3"],
        "FMT-RECON-MARGIN-OUT-1" => &[
            "scope", "input_digest", "billing_digest", "costs_digest", "revenue", "summary", "customers", "orders",
            "batches", "limitation",
        ],
        "FMT-LOAD-RETURNS-IN-1" => &["schema", "as_of_us", "money", "opening_lots", "events"],
        "FMT-LOAD-RETURNS-OUT-1" => &[
            "scope", "input_digest", "input_digest_scope", "evaluation", "permission_to_release",
            "custody_history_complete", "custody_history_scope", "inventory_completeness_authenticated",
            "supplied", "as_of_us", "last_observed_us", "money", "events", "lots", "custody", "balances", "charges",
            "wash_water", "authorities", "unique_events", "duplicate_events", "refused_events", "limitation",
        ],
        "FMT-DRIVER-CLOCKS-IN-1" => &[
            "schema", "driver", "as_of_us", "coverage", "rule", "cycle", "carrier_day_origin_us",
            "records_evidence", "reporting_location", "segments", "short_haul", "ready_mixed", "construction_restart",
        ],
        "FMT-DRIVER-CLOCKS-OUT-1" => &[
            "scope", "input_digest", "input_digest_scope", "evaluation", "rule_scope", "permission_to_release",
            "supplied", "driver", "as_of_us", "evaluated_through_us", "admissible", "admission_refusal",
            "findings", "exceptions", "at_decision", "at_end", "limitation",
        ],
        "FMT-LOAD-ADJUST-IN-1" => &["schema", "protocol", "measured", "physical", "events"],
        "FMT-LOAD-ADJUST-OUT-1" => &[
            "scope", "input_digest", "evaluation", "permission_to_actuate", "protocol", "initial",
            "unique_events", "duplicate_events", "refused_measured_events", "events", "measured",
            "physical", "admitted_records", "sample_receipts", "actual_additions", "limitation",
        ],
        "FMT-LOAD-CHECK-OUT-1" => &[
            "scope",
            "stage",
            "source",
            "edition",
            "clock",
            "valid_from_us",
            "valid_until_us",
            "limit_min",
            "limit_revs",
            "physical_age_us",
            "term_age_us",
            "term_revolutions",
            "remaining_us",
            "remaining_revolutions",
        ],

        "FMT-EVIDENCE-DERIVE-OUT-1" => &[
            "scope",
            "rule",
            "inputs",
            "transform",
            "ceiling",
            "weakest_input",
            "output_class",
            "binding_constraint",
            "limitation",
        ],
        "FMT-ENVELOPE-VERIFY-OUT-1" => &[
            "verified",
            "mode",
            "input_digest",
            "v",
            "contract_version",
            "verb",
            "status",
            "exit",
            "world_kind",
            "effect_state",
            "refusal_code",
            "weakest_class",
            "next_actions_count",
            "receipts_count",
        ],
        "FMT-TIME-PROJECT-OUT-1" => &[
            "schema",
            "scope",
            "input_digest",
            "mode",
            "zone",
            "tzdb_version",
            "table_digest",
            "utc_us",
            "offset_seconds",
            "civil_date",
            "civil_month",
            "local",
            "source_resolved_gap",
            "limitations",
        ],
        "FMT-ENV-1" => &[
            "v",
            "contract_version",
            "verb",
            "status",
            "exit",
            "world",
            "anchor",
            "data",
            "epistemic",
            "effect_state",
            "refusal",
            "next_actions",
            "receipts",
            "x-fconc-untrusted",
        ],
        "FMT-ORIENT-OUT-1" => &["status", "scope", "start", "unimplemented"],
        "FMT-CAPABILITIES-OUT-1" => &["milestone", "scope", "verbs"],
        "FMT-DOCTOR-OUT-1" => &["status", "runtime", "sealer", "ledger", "toolchain", "available"],
        "FMT-REFUSAL-OUT-1" => {
            &["code", "name", "meaning", "exit", "effect_state", "fix_cmd_template", "fix_hint", "section"]
        }
        "FMT-ECON-REPLAY-IN-1" => &[
            "version", "anchor_us", "money", "events",
        ],
        "FMT-LEDGER-AUDIT-IN-1" => &[
            "schema", "species", "reactions", "opening", "transitions", "quantizations", "observations", "carbon",
        ],
        "FMT-FORECAST-REPLAY-1" => &[
            "schema", "lane", "candidate_protocol", "baseline_protocol", "expected_series", "expected_periods",
            "pairs",
        ],
        "FMT-FORECAST-REGISTER-IN-1" => &[
            "schema", "forecaster", "learning_protocol", "build_sha256", "input_snapshot_sha256", "input_captured_at",
            "recorded_at", "posted_release_at", "forecasts",
        ],
        "FMT-CALIBRATION-IN-2" => &[
            "schema", "subject", "promise", "confidence", "claim", "independent_periods", "least_periods", "strata",
            "baseline", "support", "monitors", "periods",
        ],
        "FMT-SOURCES-AUDIT-IN-1" => &[
            "schema", "sources", "output_work_kind", "request",
        ],
        "FMT-QUALITY-INVESTIGATION-IN-1" => &[
            "schema", "protocol", "test", "events",
        ],
        "FMT-SOURCES-AVAILABILITY-IN-1" => &[
            "schema", "source", "as_of_us", "clocks", "events", "archive", "support_requests", "assertions",
        ],
        "FMT-TIME-PROJECT-IN-1" => &[
            "schema", "site_namespace", "zone", "tzdb", "support_start_us", "support_end_us", "initial_offset_s",
            "fold_rule", "gap_rule", "transitions", "mode", "utc_us", "local", "stated_offset_s",
        ],
        "FMT-DISPATCH-RESERVATIONS-IN-1" => &[
            "schema", "initial_us", "resources", "events", "queries",
        ],
        // Without an --input file of its own, a command takes what stands on its command line.
        _ => ALL.iter().find(|verb| verb.spec().input_schema == id).map(|verb| verb.spec().arguments).unwrap_or_default(),
    };
    let mut fields = vec![
        ("id", Json::str(id)),
        ("fields", Json::Arr(descriptions.iter().map(|v| Json::str(v)).collect())),
        (
            "exact_quantity",
            Json::obj(vec![
                ("numerator", Json::str("canonical signed i128 decimal string")),
                ("denominator", Json::str("canonical positive i128 decimal string; gcd reduced")),
                (
                    "unit",
                    Json::str(
                        "psi, ratio, declared forecast units, molecular moles, atom-moles, or explicitly named monetary/physical quanta",
                    ),
                ),
            ]),
        ),
        (
            "integers",
            Json::str(
                "Exact counts and microseconds are canonical decimal strings. v, exit and economic input version are bounded JSON numbers; economic nominal_year is a JSON integer in 1..=9999.",
            ),
        ),
        (
            "scope",
            Json::str(
                "Read-only Sim calculations, supplied scenario replays, local ledger diagnostics, and commands of kind `write` that repair, import to, back up and restore a local ledger; no decision-grade or operational authority.",
            ),
        ),
        (
            "commands",
            Json::Arr(
                ALL.iter()
                    .filter(|verb| {
                        let spec = verb.spec();
                        spec.input_schema == id || spec.output_schema == id
                    })
                    .map(|verb| Json::str(verb.spec().name))
                    .collect(),
            ),
        ),
    ];
    if let Some(variants) = dispatch_simulation_schema(id, descriptions) {
        fields.push(("variants", variants));
    }
    let conditional = conditional_fields(id);
    if !conditional.is_empty() {
        let names = |names: &[&str]| Json::Arr(names.iter().map(|name| Json::str(name)).collect());
        let cases = conditional
            .iter()
            .map(|(when, fields)| Json::obj(vec![("when", Json::str(when)), ("fields", names(fields))]));
        fields.push(("conditional_fields", Json::Arr(cases.collect())));
    }
    let explained: Vec<(&str, Json)> = EXPLAINED
        .iter()
        .filter(|(schemas, _)| schemas.contains(&id))
        .flat_map(|(_, texts)| texts.iter())
        .map(|(name, text)| (*name, Json::str(text)))
        .collect();
    if !explained.is_empty() {
        fields.push(("explained", Json::obj(explained)));
    }
    // `certify` exits 4 only with a refusal of the command that it runs.
    if id != "FMT-CERT-1"
        && ALL.iter().any(|verb| verb.spec().output_schema == id && verb.spec().exits.contains(&4))
    {
        fields.push(("degraded", Json::str(
            "A degraded answer (exit 4) also has `degraded_reason`, in words.",
        )));
    }
    if id == "FMT-ROBOT-DOCS-OUT-1" {
        fields.push(("answers", Json::str(
            "`guide` has every command's name and summary in `registry.verbs`. A command's name gives its row of the registry, with each refusal explained, the fields of its `input` and `output`, and `example_files` and `notes`. A group's name, such as twin, gives its `commands`. `file PATH` has the `text` of an example's input file. `schema ID` has `fields` and notes on them, `exit-codes` has `exits`, and `refusals` has `active` and `retired`.",
        )));
    }
    if id == "FMT-DISPATCH-ECONOMICS-IN-1" {
        fields.push(("simulation_variants", Json::Arr(vec![
            Json::str("fconc.dispatch.simulate.routes.v1"),
            Json::str("fconc.dispatch.simulate.ticketed.v1"),
            Json::str("fconc.dispatch.simulate.load-qualified.v1"),
            Json::str("fconc.dispatch.simulate.driver-qualified.v1"),
        ])));
        fields.push(("optional_contract_fields", Json::Arr(vec![Json::str("partial_payments")])));
        fields.push(("partial_payments", Json::str(
            "Each installment has the complete payment fields plus nonnegative exact remaining_quanta for unpaid loss, excluding its cash. A zero remainder stays open. Full and partial schedules share 512 records and unique cash IDs; one load/component has distinct dates and its full settlement follows all installments. Both require an actual final outcome and defer together at incomplete event ticks.",
        )));
    }
    if matches!(id, "FMT-TWIN-BOUNDS-IN-1" | "FMT-TWIN-BOUNDS-OUT-1") {
        fields.push(("model", Json::str(
            "Finite nonnegative PeriodOutput in MetricTonne on one supplied Clinker or Cement product, period and population. Only zero-noise disclosures become exact equalities. Matching provenance clusters fit once; conflicting coefficients, values or noise refuse.",
        )));
        fields.push(("capacities", Json::str(
            "The basis may instead be {quantity: \"Capacity\", measure, population}. A measure has product (Clinker or Cement), kind (Nameplate, Permitted, Demonstrated, SustainableEffective or Saleable), ton (Metric, Short or Unstated), per (Hour, Day or Year), total_over_days (a whole number for a total over a period, null for a rate), operating_hours_per_year (null if the source does not state them) and scope, in words. Every asset and disclosure then needs the `year` of its figure and may name its own `measure`; without one it is in the basis's. A total over a period is turned into a rate through its source's operating hours, which have to be the basis's too; any other difference refuses 166, 162 or 171. Bounds are in the basis's units, and `capacity_years` names the first and the last year of the figures; it is null for PeriodOutput.",
        )));
        fields.push(("limits", Json::str(
            "1..=32 assets; at most 128 supplied disclosures and 128 resulting inequalities; 1..=32 functionals; at most 4096 pivots per endpoint and 16384 requested pivots across the command.",
        )));
        fields.push(("result_states", Json::Arr(vec![
            Json::str("CertifiedBounds: exact lower and upper interval, data_identifiability and independently verified optimal certificates for the functional and its negative."),
            Json::str("InfeasibleCertified: verified Farkas certificate and row refusal 454; interval and data_identifiability are null. Completed audit, exit 0."),
            Json::str("Incomplete: row refusal 451 and verified endpoint/incumbent progress only; interval and data_identifiability are null. Any incomplete query degrades the envelope to exit 4."),
        ])));
        fields.push(("identifiability", Json::str(
            "Observation-operator identification is separate from exact feasible-set width. Positive-noise observations may statistically identify a coordinate without a point-valued feasible set; posterior_contraction remains null and empirical_calibration is NotAssessed.",
        )));
    }
    if id == "FMT-TWIN-OWNERS-OUT-1" {
        fields.push(("on", Json::str(
            "Null with --id or --company. Who controlled the plants that stood on `day`, the company with most plants first. `plants` is how many stood, and each entry of `at` is [MSHA's number, the plant's name today, state]. `shared` lists the plants for which MSHA names more than one owner on that day; they are counted under each of these companies, and once in `plants`. Each `(a person)` is another person.",
        )));
        fields.push(("plant", Json::str(
            "Only with --id. `spells` are the times in which nothing changed, oldest first: `controller` is MSHA's name for who stood behind the plant, `companies` the companies that this name stands for, and `operator` the one that ran it. `from` and `to` are the first and the last day; a null `from` is older than MSHA's record and a null `to` means still. Two spells over the same days are two companies that own the plant together. `plant_from` and `plant_to` are the first and last day on which the number stands for a cement plant that can run, as far as known, and `span_note` tells why it begins or ends there. `listed` is false for a plant that `twin plants` no longer has.",
        )));
        fields.push(("sales", Json::str(
            "Only with --id. The changes of owner that USGS tells of there. `from` and `to` are the days between which it was completed by the Survey's `words` in the document `of`, on that page of the PDF; if these tell only of an agreement, `done` has the passage from which `to` comes, and `to` is null where there is none. `part` is `share` where a partner's share in the plant changed hands, and `whole` where control of the plant or of a company passed to the buyer. `msha_has` is the day on which MSHA's record changes to the buyer, and `days` how far it lies outside of that time, below 0 if too early (without a `to`, the days since `from`). Both are null if it does not change within two years; `there_before` then tells whether MSHA had the buyer there already. For companies that were sold whole, the Survey does not name each plant, and these are the plants that MSHA had under the company before.",
        )));
        fields.push(("held", Json::str(
            "Only with --company. Every spell with these letters in MSHA's name of the controller, in one of its `companies` or in the name of the operator, by MSHA's number.",
        )));
        fields.push(("record", Json::str(
            "How MSHA's days fit the changes of owner that USGS tells of. `plants` counts each plant of each sale in which control passed (a plant sold twice counts twice), `plants_dated_to_31_days` those of them whose sale the Survey dates to a month or less, `sales` these sales by their worst plant, and `shares` the plants of which a partner's share changed hands. `in_time` lie in the time that the Survey gives, `within_31_days` and `within_a_year` hold these too, `farther` are one to two years off, and for `never` MSHA's record does not change to the buyer; `there_before` of these had the buyer already. `announced_only` are sales that the Survey never has as done; they are in no other number. Left out are parents that bought the rest of their own subsidiary, because the controller stays the same, and plants that had closed before they were sold.",
        )));
        fields.push(("counts", Json::str(
            "Null with --id or --company. How many plants and companies there were at the end of a year by MSHA's record and by the Survey's count, both with Puerto Rico and without plants of aluminous cement. `whose` is a company if only its plants were counted. The Survey counts plants that ran; MSHA may keep one for years after its last cement, or write it off sooner.",
        )));
    }
    if id == "FMT-TWIN-PLANTS-OUT-1" {
        fields.push(("plants_fields", Json::str(
            "Without --id each plant is a short row. `msha_id` is its mine id, for --id; `name`, `operator`, `state` and `county` are MSHA's, and so are `latitude` and `longitude`. `stands` is the better point: where EPA's registry puts the plant, `from` which of its lists. `position` is `confirmed` if EPA has it within 5 km of MSHA's point, `disputed` if not (`position_doubt_m` says how far apart) and `unchecked` if EPA has no such site. `status` is MSHA's word, such as `Active`. `shown_as` is `quarry` for a site that MSHA codes as cement and types as a quarry, with almost no mill hours; else `cement plant`. `kiln` is `observed` if it reported CO2 of the cement process to EPA for 2023; `none reported` proves nothing. `co2_2023_t.tonnes` is that CO2. With --id the one plant is its whole record: `row` is its line in Mines.txt; `mill_hours` rows are [quarter, hours, average employees, line in MinesProdQuarterly.txt]; each `epa` link names its EPA id, the evidence for it (toxics id, company, place within 5 km, town, county, or the same EPA site as another link) and its lines in the EPA files; `co2_2023_t.row` counts rows of the greenhouse-gas file from 0.",
        )));
        fields.push(("districts", Json::str(
            "The 2023 kiln reports beside USGS's own count of clinker plants, by USGS district: those of the state asked for, or with --id the plant's own. `usgs_*` are cells of table 5 of the 2023 yearbook, in thousand tonnes; null is withheld. `co2_per_clinker` is tonnes of reported CO2 per tonne of USGS's clinker, `left_for_fuel` is what remains after 0.527 from the limestone (equation H-3 of 40 CFR 98.83, common clinker), and `gj_per_t_if` is the heat in that remainder if one fuel had given all of it (table C-1 of 40 CFR 98). `stopped_reporting` lists plants there that sent kiln reports in earlier years and none for 2023, with the last year of a report and the last with CO2 above zero.",
        )));
        fields.push(("nation", Json::str(
            "The same balance for the country. USGS's clinker leaves out Puerto Rico, which it withholds. `biogenic_co2_2023_t` is the kilns' CO2 from biomass, which EPA counts apart, and `other_fuel_co2_2023_t` what the same plants report for fuel burned outside the kiln reports (subpart C). Neither is in `co2_2023_t`.",
        )));
        fields.push(("stacks_2023", Json::str(
            "Only with --id: every stack with a CO2 monitor in 2023, in the plant's own words: running hours, tonnes of CO2 for the year with biomass in it, the part from biomass, the four quarters, the fuels, and the dates monitored. A stack is not always one kiln. `rows` count EPA's file from 0, one per quarter. `unmonitored_2023` names kilns that ran without a monitor and the CO2 left for them. `co2_by_year_t` is every kiln report since 2010 as [year, tonnes].",
        )));
        fields.push(("emissions_2023", Json::str(
            "Only with --id: what EPA's 2023 National Emissions Inventory lists for the plant's EIS id, for ten pollutants, in the file's own digits and units (TON is a short ton, LB a pound). `row` is the line in the inventory. A pollutant without a row is not listed there and is not zero. `outlier` is EPA's own flag with the limit it used: `Low` and `High` for the range it gives that facility, `National` for its limit on every facility.",
        )));
        fields.push(("co2_2023_check", Json::str(
            "Only with --id: the kiln report held against the workbook that EPA published later, or null without a report. `workbook_co2e_t` is the cell in `workbook_row`: CO2, methane and nitrous oxide together, in tonnes as CO2. `agrees` means that the three gases of the report add up to it within a gram. `claim` and `assessment` are the ids of the report as a claim and of its check, both in archive/twin/kiln_claims.json. Both figures are the plant's own.",
        )));
        fields.push(("kiln_search", Json::str(
            "Only with --id: for a plant without a kiln report, how good that search is, or null with a report. EPA has reports from `plants_found` plants with kilns and USGS counts `usgs_plants`, so the search finds `share_found` of them. The absence of a report is not a report of zero tonnes. `claim` is its id in archive/twin/kiln_claims.json.",
        )));
        fields.push(("listed_by", Json::str(
            "`MSHA industry code`: primary SIC 324100 and not abandoned. `EPA kiln report`: MSHA codes the id as another industry, its name says cement, and it is the only match for a 2023 kiln report that no coded plant explains.",
        )));
        fields.push(("nearest", Json::str(
            "Only with --id: every other plant and its distance in whole metres on the WGS84 ellipsoid, nearest first, from the point in `stands`: EPA's registered site, or MSHA's `latitude` and `longitude` where EPA has none. `stands.from` names the list. Null metres would mean two ids in one spot, so one published position is wrong; no pair of this build is.",
        )));
    }
    if id == "FMT-FORECAST-IMPORT-OUT-1" {
        fields.push(("lanes_fields", Json::str(
            "Everything the cell holds after the import, by lane. `counted`: written, and its digest signed by the timestamp authority, before the forecast's cutoff. `late`: written at or after the cutoff. `unwitnessed`: no timely timestamp. The three add up to `registrations`. `targets` are the months or quarters forecast.",
        )));
        fields.push(("digests", Json::str(
            "`input_digest` and `witness_digest` are the SHA-256 of the two files. The cell keeps every line as it was, so each forecast's own `sha256` stays its identity.",
        )));
    }
    if id == "FMT-TWIN-TERMINALS-OUT-1" {
        fields.push(("terminals_fields", Json::str(
            "Without --id each terminal is a short row. With --id the one terminal is its whole record: every name it has had, with the newest date of each, and `sources`, one per record behind the row. `row` is a line of EPA's facility file, or a place in Tennessee's list counted from 0; `joined` says why a second record is the same place.",
        )));
        fields.push(("status", Json::str(
            "`closed`: the newest record that says so says the site is shut, and `status_from` names it. `reported`: no record says that. `last_reported` is the newest date any record gives; null means that none is dated.",
        )));
        fields.push(("states", Json::str(
            "`coverage` is `Incomplete` for every state. `found` counts the rows here, and is null and not 0 where there are none. `own_list` says what the state's own list of approved cement would add and why it is not used.",
        )));
        fields.push(("left_out", Json::str(
            "Records whose name looks like a cement terminal's and that are not in the table, each with the reason: a cement plant, another product, a duplicate name or a company that is no terminal.",
        )));
    }
    if id == "FMT-TWIN-ASH-OUT-1" {
        fields.push(("plants_fields", Json::str(
            "Without --id each power plant is a short row; `sold` and `total` add its kinds of fly ash. With --id the one plant is its whole record: `ash` has one entry per kind (standard boilers, dry flue-gas scrubbing, fluidized beds) with where it went, `burned_mmbtu` the heat of each fuel by EIA's code, and `rows` the rows and lines behind it.",
        )));
        fields.push(("amounts", Json::str(
            "Thousand short tons in the year shown. Null is a cell EIA left empty and is not zero. A negative `stored_onsite` or `stored_offsite` is ash taken back out of storage. `sold_or_used_offsite` is EIA's column `Used Offsite`.",
        )));
        fields.push(("main_coal", Json::str(
            "The coal that gave the plant most heat that year: BIT bituminous, SUB subbituminous, LIG lignite, WC waste coal, RC refined coal. Null means it burned none, so its ash is from the fuels in `burned_mmbtu`, or from coal of earlier years.",
        )));
        fields.push(("asked", Json::str(
            "How many plants EIA's schedule lists, and how the ones outside the table answered: no byproducts, only zeros, or nothing.",
        )));
        fields.push(("metres_from_inventory", Json::str(
            "Only with --id: metres between the registry's position and the one in EPA's 2023 emissions inventory; null if the inventory does not hold the plant. Over 5 km the plant's `notes` say so, and one of the two is wrong.",
        )));
    }
    if id == "FMT-TWIN-CLOSINGS-OUT-1" {
        fields.push(("left", Json::str(
            "For the end of each year: what the units that still burn coal then sold in 2025, in thousand short tons and in percent of `sold_2025`, and how many of the `sellers` have such a unit. A unit stops at the end of the year in which it is due to close or to turn to gas, `late_years` later. `sold` takes the closings of EPA's newest list; by EPA's account it holds those that owners had filed with EIA by April 2025 for 2030 or sooner. `sold_if_announced` also takes the years of EPA's list of June 2024, which held other announcements too, for units without a year in the newest, if the year is still ahead; some owners have changed them since. 2025 is what already happened: units that burned coal from January to September 2026 are left.",
        )));
        fields.push(("overdue_sold_2025", Json::str(
            "What units sold in 2025 that were due to stop by the end of that year and burned coal in 2026 all the same. It is counted in `left` in every year, because no year is known for them.",
        )));
        fields.push(("idle_sold_2025", Json::str(
            "What units sold in 2025 that burned no coal from January to September 2026 although no plan had ended them by then. It is not counted in `left`. Some have turned to gas early, others may be out for repair.",
        )));
        fields.push(("plants", Json::str(
            "Plants that burned coal and sold fly ash in 2025. With --near all within the distance, the nearest first, `km` from the middle of the county; without it only those with a unit that stops by 2030, is overdue or idle. An entry of `stops` is the last year on coal, the percent of the plant's capacity, and `due` (in the newest list), `announced` (only in that of June 2024) or `idle`. `made_2025` is all the fly ash the plant accounted for. `coal_in_epa_list` is false where EPA's newest list has no coal unit of a plant that burned coal: it counts some that can burn both among the gas units (Brunner Island, North Omaha) and leaves out power made for a works (Archer Daniels Midland in Decatur). They count as running on. One closing is missed that way: unit 4 of Lawrence in Kansas, 2028 in June 2024.",
        )));
        fields.push(("main_coal", Json::str(
            "The coal that gave the plant most heat in 2025: BIT bituminous, SUB subbituminous, LIG lignite, WC waste coal, RC refined coal.",
        )));
        fields.push(("others", Json::str(
            "How many plants burned coal in 2025 and are not among the `sellers`, because EIA has no sale of their fly ash. With --near they are listed in `other_plants`, the nearest first. `sold_2025` is 0 where that is what EIA has, and null where it has no figure. `made_2025` is the fly ash the plant accounted for, null if it gave no account; `others_made_2025` is the sum of what is known. Nothing is claimed about whether it can be had.",
        )));
        fields.push(("record", Json::str(
            "`on_time`: of the capacity that a list had due in a year, how much had stopped by its end or sooner; `due_gw` is summed over the lists, `due_gw_each_unit_once` is not. Then how much of the capacity past its date, and of that without a plan, stopped each year. `judged`: earlier lists against the coal burned afterwards. `unit_error` is the mean squared error for single units by capacity, `near_percent` the usual miss (root of the mean square) of the coal capacity left within 300 km of a cement plant with a kiln, in percent of what stood there, and `near_mean_percent` its mean, positive where too much was told to be left. `chances`, `one_rate` and `nobody_stops` are the rules that the plans as they stand were held against; `chances` did as well on single units and worse near the cement plants. `by_edition` tells how the plans of each list did by themselves up to four years ahead, and the mean miss for the end of the list's own year, of the next, and so on. `by_years_ahead` is the same miss of the plans by how far ahead they looked; eight of ten cases lay within `eight_of_ten_percent`. These cases overlap, since neighbouring cement plants see the same power plants. `heat_not_joined_percent` is the coal burned by units that were not found in that list.",
        )));
    }
    if id == "FMT-TWIN-TRENDS-OUT-1" {
        fields.push(("months_order", Json::str(
            "Each part has its own `months`, oldest first, and each list in its `rows` has one entry per month. Construction shows the latest five months and the same month a year earlier, which comes first.",
        )));
        fields.push(("prices_fields", Json::str(
            "`base` is the month or year that the index calls 100. `change_pct` compares the latest month with the same month a year before. `preliminary` months can still be revised, and `revised_since_october` are those whose index is no longer the one in BLS's report for October 2026.",
        )));
        fields.push(("construction_fields", Json::str(
            "`owner` is all, private or public. `month` is what was spent in the month and `annual_rate` the bureau's seasonally adjusted yearly rate; `change_pct` compares `ytd` with `ytd_a_year_before`. Kinds that the bureau folds into an owner's total have no row of their own. `error_pct` is the coefficient of variation of the latest month, null where the bureau gives none. `rows` are the row numbers in the release's three tables.",
        )));
        fields.push(("quality", Json::str(
            "Statistics Canada's symbols: A excellent, B very good, C good, D acceptable, E use with caution, F too unreliable to publish, x withheld for confidentiality.",
        )));
    }
    if matches!(id, "FMT-MIRROR-CATALOG-OUT-1" | "FMT-MIRROR-RIGHTS-OUT-1") {
        fields.push(("right_values", Json::str(
            "Granted; GrantedWith, if the obligations are met; RequiresPermission, from the publisher; Unknown, no sentence found that settles it; Denied. Only the first two allow the use.",
        )));
    }
    if id == "FMT-MIRROR-CATALOG-OUT-1" {
        fields.push(("held", Json::str(
            "`files` and `bytes` count what was fetched, `first` and `last` say when, and `lost` how many of the files no longer exist. `extracts` are smaller files made from a fetched one, and `failed_fetches` tries that brought no file. Sources fetched together count the same file each.",
        )));
    }
    if id == "FMT-MIRROR-RIGHTS-OUT-1" {
        fields.push(("quotes", Json::str(
            "Every sentence that the registry cites for these sources. `grants_this` marks those that allow the operation asked about. `page_file` is the stored page they were read from, and `page_sha256` its hash. Of several sources, the strictest decides `right`.",
        )));
    }
    if id == "FMT-MIRROR-CLOCKS-OUT-1" {
        fields.push(("files_fields", Json::str(
            "One row for each line of the capture manifest, oldest first. `kind` is Fetch, Extract (made from fetched files) or FailedFetch. `covers` is the period that the publisher reports on: 2026-10, 2010/2023, or ../2026-11-25 for a register with everything up to its last change; a file of several series has one for each. If the capture recorded none, it was read from the file, and `covers_from` says where. `published` is the release, one time or one for each series. `last_changed` is the server's Last-Modified time. `captured` is when the project got the file; a date without a time counts from the end of that day.",
        )));
        fields.push(("at_that_time", Json::str(
            "With --at, null for a failed fetch. InHand: captured by then. SameBytesOnline: captured later, but unchanged on the server since before then. FetchedLater: published by then but captured later, so a revision can be in it. ChangedSince: the server changed it after that time. NotYetPublished: released after that time. NotRecorded: captured later, and nothing says when it appeared. Only InHand is safe for a replay.",
        )));
    }
    if id == "FMT-MIRROR-VERIFY-OUT-1" {
        fields.push(("files_fields", Json::str(
            "One row for each file of the capture manifest. `state` is Good, NotChecked (kept outside the repository, and --objects was not given) or Lost (recorded as lost, with the cause in `loss`). `checked_by` names the hash that agreed: SHA-256, or BLAKE3 for a file over 64 MiB. A missing file refuses SnapshotMissingFromCas and a changed one DigestMismatch; either refusal names all the files.",
        )));
    }
    if id == "FMT-TWIN-AIR-OUT-1" {
        fields.push(("plants_fields", Json::str(
            "Without --id each plant is a short row: `evaluations` counts the full inspections and dates the last, `test_results` counts stack tests, and `high_priority` the violations that EPA ranks highest, with those not marked resolved as `open`. `no_result` is a test that is pending, incomplete or without a result.",
        )));
        fields.push(("plant_lists", Json::str(
            "With --id, each list oldest first and each row ending with its line in EPA's file. `tests`: [year, passed, failed, no result]. `failed_tests`: [day, pollutant, line]. `violations`: [first day, day resolved, `high priority` or `other`, pollutants, line]. `actions`: [day, kind, case, penalty in dollars, sources in the case, line]. Null is a cell that EPA leaves empty.",
        )));
        fields.push(("records", Json::str(
            "The plant's entries in ICIS-Air. `linked_by` says whether EPA's own registry id connects it or a comparison by hand of the county and the operator's name. `violation_now` is EPA's word for the present state.",
        )));
        fields.push(("rules", Json::str(
            "Only with --id: the names of the federal rules in the plant's `rules`.",
        )));
        fields.push(("nation_fields", Json::str(
            "All plants of the table together. `penalties_usd` counts each case, day and amount once, though several plants can show it.",
        )));
    }
    if id == "FMT-TWIN-BIDS-OUT-1" {
        fields.push(("price_fields", Json::str(
            "Dollars for a cubic yard in place. `dollars_per_yd3` is all dollars over all cubic yards, so large jobs weigh most. `low`, `median` and `high` are the bids a quarter, half and three quarters of the way up the sorted prices, each bid counting once.",
        )));
        fields.push(("groups_fields", Json::str(
            "Without --item: six kinds of work in each year, and in `sizes` the bids from `recent_from` on by the cubic yards asked for. With --item both are null.",
        )));
        fields.push(("items_fields", Json::str(
            "Without --item each item is a short row. With --item CODE the one item has `years` and `recent`, a row for each bid from `recent_from` on: [day the bids were opened, Caltrans district, contract, cubic yards asked for, dollars per cubic yard].",
        )));
        fields.push(("left_out", Json::str(
            "How many bids for the same items are not in the table: those in square feet, metres, pieces or another unit that is no volume of concrete in cubic yards or metres, and those at no price.",
        )));
    }
    if id == "FMT-TWIN-MARKET-OUT-1" {
        fields.push(("months_order", Json::str(
            "Every list of months has one entry per entry of `months`, in its order. Null is a month that USGS withheld because it would show one company's data; it is not zero.",
        )));
        fields.push(("nation_fields", Json::str(
            "`cement` is `portland` plus `blended`, without `masonry`. `ytd` adds this year's months, `ytd_a_year_before` the same months a year earlier, and `change_pct` compares them. `type_il_ytd` is the portland-limestone cement within this year's `blended`. `shipped_from_us_plants` and `shipped_from_import_terminals` add up to `cement`.",
        )));
        fields.push(("states_fields", Json::str(
            "Without --state each state is a short row. With --state the one state has its months and `destinations` holds the parts USGS divides it into; else `destinations` is null. `estimated` names the kinds of cement for which USGS estimated what some companies did not report.",
        )));
        fields.push(("districts", Json::str(
            "`clinker_made` and `shipped_from` are by USGS's districts, which can hold several states. With --state they are the districts that contain it, so their tons may be other states' too.",
        )));
        fields.push(("imports_fields", Json::str(
            "Cement and clinker of the edition's month and of the year to date: `t` metric tons, `usd` their value with freight and insurance to the port, `usd_per_t` one by the other, null without tons. A customs district is where goods cleared. `from` divides its month by country. With --state only the state's customs districts are shown. `clinker_imports` is the clinker within `imports`.",
        )));
    }
    if id == "FMT-TWIN-HAUL-OUT-1" {
        fields.push(("haul_fields", Json::str(
            "`haul_tm` is the least haul in ton-metres, proven for this answer; `haul_tm_with_all` is the same with every origin shipping, and `mean_km` the haul of an average ton. `within` counts the tons that travel at most `km` kilometres.",
        )));
        fields.push(("origins_fields", Json::str(
            "`kind` is `plants` for one of USGS's districts and `port` for a customs district. `value_km` is the haul that one more ton there would save, if the origin worth least shipped one ton less. `more` is what a port lands beyond its usual tons, only with --without.",
        )));
        fields.push(("states_fields", Json::str(
            "`from` lists who serves the state in the least plan, the largest first. It is no record of real deliveries. `counties` has the same for each county, only with --state. `county_tons` says how a county's tons are known: `ModelBasedDisaggregation` is the total of a state, or of one of USGS's areas in it, split by people, which no independent county figure has confirmed.",
        )));
        fields.push(("checks", Json::str(
            "The model against numbers it was not given; null with --without. `ports`: how many tons of imports land where customs saw them if they may land at any port, and how many if they simply go to the port nearest to their users. `prices`: the rank correlation of `value_km` with USGS's 2023 district prices, and what it would need to be more than chance. `areas`: of the tons of the five states that USGS divides, how many a split by people alone puts in another area, and how many a split by jobs at ready-mix plants. `ready_mix_jobs`: the least haul if tons follow the jobs at ready-mix plants instead of people, and how many tons that moves to another county. `any_spread`: the least haul if an area's cement could be used in any of its counties.",
        )));
    }
    if id == "FMT-TWIN-ROUTE-OUT-1" {
        fields.push(("question_fields", Json::str(
            "With --from and --to the answer is `ways`; with --to alone `places`, the cheapest first; with --from alone `within`, `cheapest_for`, `terminals`, `markets` and `map`; without either `nation`, all `places`, each with its `within` and `cheapest_for`, and `map`. What a question does not ask for is null. `from` and `to` repeat the place and the county, and `assumed` the terminal's charge and the percentages.",
        )));
        fields.push(("ways_fields", Json::str(
            "A way is by `truck` all the way, or by `rail` or `barge` for `km` to a `terminal` and on by truck for `truck_km`. `dollars_per_t` is per metric ton at rates of 2024, with what --terminal adds. `terminal_may_cost` is what a terminal could charge in all before the truck is as cheap; it is below 0 where the truck is cheaper even if the terminal is free. It is null where no road from the place to the county was measured. Roads were measured up to 600 km from a plant or port and 240 km from a terminal; a carrier that needs a longer one is left out, so `ways` can be empty. A `ship` crosses a lake or the sea, for which there is no public rate, so its cost is null.",
        )));
        fields.push(("reach_fields", Json::str(
            "`within`: the tons used in the counties that a place can bring cement to for so many dollars per ton. `cheapest_for`: the counties to which nobody else can bring it for less. `markets` lists the largest 25 of these. `terminals` lists up to 25 terminals on the place's own cheapest ways, with the counties and tons behind each.",
        )));
        fields.push(("map_fields", Json::str(
            "One row for each county that is reached: its code, `dollars_per_t`, the way, the id of the place and the id of the terminal, null for a truck all the way. With --from it is that place's cheapest way to each county, and without either end the cheapest from any place.",
        )));
        fields.push(("nation_fields", Json::str(
            "What it would cost if every county took the cheapest way there is, and how much would come by which carrier. No plant's capacity is counted, so this is no picture of who supplies whom; `checks.ways` sets it beside USGS's tons by carrier.",
        )));
        fields.push(("rates_fields", Json::str(
            "Each carrier has lines of cost in thousandths of a dollar per metric ton: `fixed` and `per_1000_km`, each line up to `to_km` kilometres. `years` gives each carrier's rates of other years in percent of those of `year`.",
        )));
        fields.push(("checks", Json::str(
            "The table beside numbers that it was not made from. `rail_miles`: the miles that waybills give between two regions over those of the map. `rail_chosen`: the tons that did go by rail between two regions, the percentage for which the train costs at most so many dollars more than the truck, and the percentage for which it is the cheaper way if trucks cost so many percent. `barge_line`: how far USDA's rates lie from the line, in dollars. `road`: kilometres by road over the straight line. `ways`: the share of each carrier if all took the cheapest way, for several charges at the terminal, and what USGS counted.",
        )));
    }
    if id == "FMT-TWIN-STOCK-OUT-1" {
        fields.push(("district_fields", Json::str(
            "`usual` has thirteen rows, one for each of `ends`: the end of the December before and of each month. Each row has the lower quarter, the middle and the upper quarter of the district's `years`, in days of that year's mean shipments. `season` is the part of the squares, in percent, by which the months of a year follow those of the other years better than a straight line between the counts; under zero they mislead. `otherwise` is the most days that the middle of a month moves if clinker counts for no more cement than in the middle of all years and what is missing goes by shipments. `lowest` and `highest` name the months with the least and the most stock where `season` is at least 50 and where both halves of the years and this other way agree to within a month. Elsewhere they are null. `least` is the lowest stock at the end of any month of its years: days, year and month.",
        )));
        fields.push(("year_fields", Json::str(
            "`years` is null without --district or --year. `cement` and `clinker` are USGS's counts at the end of the year before and of the year, in metric tons. `cement_per_clinker` is all the cement that the district made over the clinker of its own that it used, so clinker from elsewhere makes it high. `stock` is cement and clinker as tons of cement at each of `ends`: the first and the last are the counts, and those between add the clinker made, take away the cement `shipped`, and share out what is then `unexplained` over the days of the year. `clinker_made` and `cement_shipped` have the twelve months in metric tons, and `kilns` is USGS's number for the year, with those that stood all year but could be restarted within six months. `days` is `stock` over the year's mean shipments. Each year has a ratio and shipments of its own, so the same count can differ between the end of one year and the start of the next, in `days` by a lot when shipments change. `left_out` lists the years without an account: a `WithheldMonth`, or a count with `StocksOfNoDistrict` in it.",
        )));
        fields.push(("stopped", Json::str(
            "Null without --kilns. The year's path if so many of the district's kilns (`kilns` `of` those it had) had stood still for so many `months` `from` one on, each with an equal share of the month's clinker, while shipments and all else stayed as they were. `clinker_lost` and `cement_lost`, the cement that a kiln's own clinker usually gives (at most `checks.cement_per_clinker.median` for a ton), are in metric tons. `stock` and `days` are as in the year, and under zero they say what would be missing. `under_least` is the first month at whose end the days are fewer than the district's `least`, and `empty` the first at whose end nothing is left; both are null if there is none. `least` is itself worked out, so a few days under it mean little.",
        )));
        fields.push(("checks", Json::str(
            "`clinker_twice`: the year's clinker in the yearbook against the sum of the monthly reports, the median difference and the worst years in percent. `cement_per_clinker`: the middle, the lowest and the highest. `unexplained`: its size in percent of the year's shipments, in the median and in the years where it is largest. `totals`: the districts' stocks against USGS's own total. Errors in days of shipments, as `median` and root mean square (`rms`): `hidden`, if a count is left out and the flows, or a straight line, between its neighbors must find it; `ahead`, if the flows run on for a year without a count at the end, or the last count is just repeated; `season`, for all months by the `usual` ones of the other years and by a straight line. `lost_sales`: tons shipped less in six months per ton of clinker lost in them, with `low` stock before, under the usual one of that month, and with `high`, the number of such times, and the difference with its standard error if years or districts are left out in turn.",
        )));
    }
    if id == "FMT-TWIN-SWING-OUT-1" {
        fields.push(("rule", Json::str(
            "Each area's demand is split among the sources by a pull of each source and by freight. Of two sources that are alike, the one that is `freight` dollars a ton nearer sells e (2.718) times as much. For each point of its capacity that a district of kilns uses less than in `year`, it pulls as if its cement were a hundredth of `use` dollars a ton cheaper. The pulls are those with which every source sends in `year` what it really sent.",
        )));
        fields.push(("areas", Json::str(
            "Pairs of USGS's area of destination and the metric tons of cement that went there in `year`: portland, blended and masonry. Alaska, Hawaii and Puerto Rico are not in the rule.",
        )));
        fields.push(("origin_fields", Json::str(
            "`kind` is kilns (a district of USGS) or port (a customs district). `tons` are of clinker made, or of cement and clinker imported, in `year`; `capacity` is what the district's kilns can make in a year, and null for a port. `miss` is the source's mean error in percent of its mean tons, in years that the rule was not fitted on. The customs districts in `left_out` have no terminal in fconc twin route; they brought `left_out_percent` of the imports since 2004.",
        )));
        fields.push(("swung", Json::str(
            "Null unless --percent is given. `demand` is all areas' tons before and after. `clinker` and `imports` are the sums of all districts and of all ports. `kilns_part` is how many percent of the change of demand the kilns take. Of each source: tons `before` and `after`, and `use` of a district's capacity before and after in percent. `too_full` names districts that would have to make more than their capacity.",
        )));
        fields.push(("at_odds", Json::str(
            "Tons of the last yearbook that contradict its own sum: what it `printed`, and what is `used` here, from the yearbook before.",
        )));
        fields.push(("checks", Json::str(
            "`fits`: the rule fitted on some years and judged on the others. A question is a pair of years up to five apart: given the first year and only each area's demand and each district's capacity in the later one, what did each source send? `misplaced` is the sum of all errors in percent of all tons, for `this` rule and for others: `no_change`; `in_step`, all move like the nation's demand; `follow`, kilns move by that part of it and ports take the rest; `freight_alone`, idle kilns pull no harder. `all_clinker` and `all_imports` are the errors of the two sums in percent of them, for each rule. `years_worse` names those of the `later_years` in which another rule misplaced fewer tons than this one. `near`: pairs of `freight` and `use` that misplace nearly as little over all years, with that percent, and by how many percent the kilns would make less by them if all demand fell by 20%. `other_places`: the least and the most that is misplaced in each half if the sources trade their places. `swings`: change in percent between two years, by this rule and in truth. `not_asked`: what is misplaced in the early and the late half by `this` rule, if the ports' own prices count in full, and if districts keep the capacity of the first year; all three with `freight` and `use` as fitted on all years.",
        )));
    }
    if id == "FMT-TWIN-RUN-OUT-1" {
        fields.push(("rule", Json::str(
            "The run knows the months before its start, and then only what each area wants. An area splits that among 18 districts of kilns and the ports by how strongly each pulls and by freight: of two sources that are alike, one that is `freight` dollars a ton nearer sells e (2.718) times as much. The pulls are those with which every source sent in the twelve months before the start what it really sent. For each percent that a district sells less than in the same months of that year, it pulls as if its cement were a hundredth of `use` dollars a ton cheaper. What counts is a mean, which each month moves by one part in `memory`. Its kilns make as much clinker as in those twelve months, spread over the months as in up to five years before; for each percent that its sales of the last three months are under those of the same months before the start, they make a percent less.",
        )));
        fields.push(("starts", Json::str(
            "The years in whose January a run can start with --start. The run without it starts in the month after the record.",
        )));
        fields.push(("district_fields", Json::str(
            "`miss` is the district's mean error in percent, of a year's sales and of a year's clinker, in runs whose numbers were fitted on other years.",
        )));
        fields.push(("run", Json::str(
            "All in metric tons of portland and blended cement, and of clinker. `demand` is what the areas want in each of `months`, `kilns` what the plants with kilns ship, `imports` what comes from abroad by ship, train or truck, `clinker` what the kilns make, and `districts` splits kilns (`sold`) and `clinker`. `freight`, `use` and `memory` are the numbers of this run, and `fitted_on` the first and the last year in whose January the runs began that they were fitted on: other years, if this one starts in 2006 to 2014 or in 2016 to 2024. `known` is for how many months the demand is on record; for the others it repeats the month a year before. `really` is what USGS counted, null for months that it has not counted yet and where it withheld a district's clinker, as in two months of 2022. `years` has the sums of both years and compares them with `beside`: the twelve months before the start (`the_year_before`), or with --percent the same run without it (`the_run_without_the_change`). The areas take one to three percent less than is shipped, because some goes to Alaska, Hawaii, Puerto Rico and abroad. `too_full` names districts that would have to make more clinker in a year than their kilns could in the last yearbook before the start.",
        )));
        fields.push(("checks", Json::str(
            "`fits`: the numbers fitted on the runs that start in some years and judged on those of others, for the first and the second year of the runs. `misplaced` is the sum of all errors, of each district and of the imports in each month, in percent of all tons, for `this` rule and for others: `same`, as in the year before the start; `in_step`, all move like the nation's demand; `follow`, kilns move by that part of it and imports take the rest; `freight_alone`, the pulls stay as they are. `clinker` is the same for the clinker of each district and month, where `usual` is the mean of five years, whatever is sold. `off`: the mean and the largest error of the sums of the first and of the second year, in percent, by each rule. `runs`: this rule's error in every run, with its sign. `part`: the errors of the clinker if the kilns followed their sales by that part and not in full, of all months and of the yearly sums, for the runs of each half. `demand`: how far the nation's demand lay under and over that before the start, at most, in percent. `near`: other numbers that misplace nearly as little over all runs, as `freight`, `use`, `memory`, that percent, and the change of the kilns' sales in the second year, in percent, if all demand fell by 20%. `stocks`: the median error in days of sales if the change of a district's counted stock over two years is told by what it makes and does not sell in a run, and if no change is expected.",
        )));
    }
    if id == "FMT-TWIN-POUR-OUT-1" {
        fields.push(("rule", Json::str(
            "Heat flows through a cross-section to air of one temperature, through the forms and blankets, and into 5 ft of soil under a footing. Each cell hardens by the equations of Riding et al. (2012), faster and with more heat the warmer it is. `heat` and `speed` are the fitted parts of what these equations say, and `blanket` is how a layer of blankets sold as R 5 held back heat, against R 1 (1 h·ft²·°F/BTU); all three in percent. A round column is worked out as the square that cools as slowly.",
        )));
        fields.push(("spread", Json::str(
            "Eight of ten measured pours were between `cooler_f` and `hotter_f` °F hotter than was said: at each end the widest that `told` and `command` in `checks.rules` give for Iowa and for the pours elsewhere. `worst_f` is by how much the worst of them got hotter.",
        )));
        fields.push(("tested", Json::str(
            "The least and the most of each input among the 59 pours whose peak is known. `cementitious_lb` is cement, ash, slag and silica fume in a cubic yard, `water_ratio` the water for a pound of it, and `air_f` the mean of the four days after placing.",
        )));
        fields.push(("told", Json::str(
            "Null without options. `pour` repeats the question; `aggregate_lb` fills the cubic yard with 5% air, `wind_m_s` is the mean of the tested pours or that of the month at `station`. `peak_f` is the hottest place inside and `peak_hour` the hours after placing. `eight_of_ten_f` adds the two ends of `spread`. `tight_blanket_f` is the peak if blankets hold back all of the R 5 that they are sold as, and null without --blanket. `quick_rule_f` is the trade's quick rule: the placing temperature and 0.16 °F for each pound of cement or what counts as cement. `place_at_most_f` is the warmest whole °F at which the concrete can be placed so that the upper end of `eight_of_ten_f` stays at or under `limit_f`; null if 32 °F is too warm for that, and 110 is the most that is tried. `beyond` lists the inputs outside of `tested`. `curve_f` is the hottest place every six hours, until a day after the peak. `section` is null without --section. Its `cells_f` hold a temperature for each cell of the cross-section at the hours of `curve_f`, in rows from the top down and in each row from the side to the middle; `across_ft` and `down_ft` say where the middles of the cells lie. The other half of the width, and of a member with air all round also the lower half, is the same. Without --wide-ft a row has one cell. The cells of a round column are those of the square that cools as slowly. The hottest place lies between cells, so it is a little warmer than any of them.",
        )));
        fields.push(("pours", Json::str(
            "The measured pours, null with options. `measured_f` is the highest temperature that the report gives, and `hour` its time after placing began, null if it is not told; a thermometer often shows its highest for hours, and then the middle of them counts; `at_least` marks one whose thermometers could read no higher. `told_f` and `told_hour` are by the rule with numbers that were fitted on the other group, Iowa's or the pours elsewhere, and only from what this command asks for, with the air as it was measured and silica fume counted as cement. `command_f` is what this command says. `published_f` is by the equations as published, and `quick_f` by the quick rule. `concreteworks_f` is what the engineers' program ConcreteWorks said, where the report tells it, else null; `checks.concreteworks` compares it with this rule, apart for the pours whose concrete had its heat measured in a calorimeter before. `report` is a key of `reports`, and `read_from` says where in it.",
        )));
        fields.push(("checks", Json::str(
            "Errors are told minus measured: `off` in the mean, `rms` their usual size, for the 36 pours in Iowa and the 23 others whose peak is known. `fits`: the numbers that fit each group and all pours best, with the errors of the peak in °F and of its hour; two hours count as much as one degree. `rules`: each way to tell the peak; `told_in_full` is `told` with the analyses of the pour's own cement and ash, its soil and its wind. `hour`: by how many hours the command misses the time of the peak, in the median and at most. `limit`: of the pours that went over 160 °F how many each way would have `let_pass`, and of the others how many it would have `held_back`. `difference`: the largest difference in °F between the middle and 3 inches behind the side in Iowa, measured and worked out; `rms_if_always_the_mean` is the error of whoever always says the mean. `left_out`: measured pours of the same reports that are not in the list, with the reason. `near`: other numbers (heat, speed, blanket) that fit nearly as well, and from where to where the peaks then go for the five questions in fixtures/twin/pour_answers.json.",
        )));
    }
    if id == "FMT-MIX-CHANGE-OUT-1" {
        fields.push(("rule", Json::str(
            "ln(strength at 28 days) falls by `water` for each pound of water over a pound of what counts as cement. A pound of slag counts as `slag_percent` of a pound of cement, a pound of Class F ash as `ash_percent`. Only the change from the tested mix to the new one is worked out this way.",
        )));
        fields.push(("width", Json::str(
            "Half the width of `eight_of_ten_psi` in ln(strength): `blends` between two mixes with slag or ash, `cement_alone` where one mix or both have neither, but never less than `of_change` times the change that is told. It stays that wide for a small change, because even nearly equal mixes of one laboratory often came out a tenth apart. Each number is the smallest that holds eight of ten tested changes: `blends` in every kind of change in `checks.by_change` in the studies, `of_change` in the large ones, `cement_alone` in the ash swaps and between Wisconsin's mixes of cement alone, whose air and admixtures differ too. The numbers were then set against the 43 `mixes`: seven of ten had to lie inside for each kind, and `blends` was widened a little for that.",
        )));
        fields.push(("aci", Json::str(
            "Strength at 28 days by water ratio for concrete without entrained air, from the table in ACI 211.1; between its rows, and beyond them, ln(strength) goes in a straight line.",
        )));
        fields.push(("tested", Json::str(
            "The least and the most of each input among the measured mixes, rounded outward; what lies outside is refused. `cementitious_lb` is cement, slag and ash in a cubic yard, `water_ratio` the water for a pound of it, and the percents are shares of it; these five are for blends. Mixes of cement alone have their own two rows. `ash_percent_from_cement_alone` is the share of ash if the other mix is cement alone. The last two rows are how much the water ratio changed, between two mixes of cement alone and in every other tested change.",
        )));
        fields.push(("early", Json::str(
            "How much of its strength at 28 days a blend had after 3, 5 and 14 days at 22 °C, in percent: the least, the middle and the most of so many `mixes` with slag of one laboratory, by the share of cement.",
        )));
        fields.push(("told", Json::str(
            "Null without options. `tested` and `new` are the two mixes in pounds for a cubic yard. `by` is `rule`, or `aci_table` where both are cement alone. `expected_psi` is the tested strength times the change that this tells, `eight_of_ten_psi` the two ends between which about eight of ten tested changes ended or more, and `change_percent` the change. `aci_table_psi` is the same change by ACI's table, which knows only the water ratio. `cement_change_lb` is the cement added, or saved if below zero. `early` is the row for the new mix's share of cement, null without slag. `need` is null without --need-psi. In it `least_for_expected` and `least_for_low_end` are the fewest pounds of cement, slag and ash, with the new mix's water and shares, for which `expected_psi` or the low end reaches the strength, null if none in the tested range does. `is_fewest_tried` is true where that is the lower end of the tested range, so that still less might do.",
        )));
        fields.push(("swaps", Json::str(
            "Null with options. Cement alone beside a blend of the same materials in US reports: `measured_percent` is how much stronger or weaker the blend was at 28 days, `told_percent` what the rule says. Often more than the blend changed: `cementitious_change_percent` in its pounds, the two water ratios, and `air_points` in its air (null if not printed). `alike` is true where the pounds stayed within 2%, the water ratio within 0.01 and the air within 1.5 points. The command refuses those with slag, and those with more ash than `tested` has.",
        )));
        fields.push(("mixes", Json::str(
            "Null with options. The 43 mixes of one laboratory in Illinois that judge the rule, in pounds for a cubic yard, with their strengths after 3, 5, 14 and 28 days (`psi`). No number of the rule was fitted on them, but its form was chosen after a look at them.",
        )));
        fields.push(("checks", Json::str(
            "Errors are ln(told/measured) times 100, about percent: the root of their mean square, where every study counts the same. `rule` is the rule; `aci` ACI's table for the same change; `water_ratio` the rule without weights for slag and ash, which has `water_ratio_alone` for its `water`; `none` that nothing changes. `pairs` is how many pairs of mixes were compared, `of` in how many studies or groups. `in_range` is how many percent of the changes ended inside of `eight_of_ten_psi`; in `studies`, `cement_to_ash` and `cement_alone` the range was fitted on these same changes. `direction` is how often the rule had the sign right where it told a tenth or more, `mean` the mean error, above 0 where the answer is too strong. `weaker` has the changes that were told as 5% weaker or more: their mean error, and how many percent ended `below` the low end and `above` the high end. `fitted_on`: how many mixes the numbers were fitted on, what was left out and why, the numbers that Yeh's tests alone and the studies alone give, and the range that the studies and that the 43 `mixes` ask for. `studies`: changes inside studies, told by numbers that were fitted without that study. `boxcrete`: between the 43 `mixes`. `by_change`: where mainly one thing changes, and in `large` where the rule tells more than a third less or half more. `cement_to_ash`, `cement_to_slag`, `cement_to_both`: the `swaps`, of which the first leaves out the one with half ash; `least_percent` and `most_percent` are measured, in the so many swaps that are `alike`. `cement_alone`: between mixes without slag and ash in Wisconsin, and `cement_alone_yeh` in Yeh's tests; here `in_range` and `weaker` are ACI's table's. `recipe_alone`: a strength told from a recipe with nothing tested, by a rule fitted on Yeh's tests and by ACI's table; `between` is how far studies lie apart, and `within` how far off the rule is inside one.",
        )));
    }
    if id == "FMT-KILN-ASH-IN-1" {
        fields.push(("heat_basis", Json::str("Gross: the kiln's heat and every fuel's heating value are the higher heating value.")));
        fields.push(("heat_gj_per_t", Json::str("The heat that the kiln takes for a tonne of clinker, in GJ, from 2 to 12. U.S. dry kilns took 4.1 to 4.8 in 2023 (twin energy).")));
        fields.push(("major_pct", Json::str("If wanted, how many percent of the clinker the five oxides come to; the rest is alkalis, sulfur and traces. Without it, what thirteen burns came to.")));
        fields.push(("feed", Json::str("The kiln's feed: {cao, sio2, al2o3, fe2o3, mgo} in percent, with or without its loss on ignition; only their proportions count. If you want the clinker's alkalis, give `k2o` and `na2o` too, here and for every ash that you describe yourself.")));
        fields.push(("target_lsf", Json::str("If wanted, the clinker's lime saturation to aim at, from 60 to 120. Lime saturation is 100 CaO / (2.8 SiO2 + 1.18 Al2O3 + 0.65 Fe2O3).")));
        fields.push(("fires", Json::str(
            "The choices of fuels to compare. Each has `id` and `fuels`, and each fuel `id` and `heat_share_pct`, its share of the kiln's heat; the shares of a fire add up to 100. A fuel is described by `gj_per_t`, `ash_pct` and `ash` {cao, sio2, al2o3, fe2o3, mgo, and if wanted k2o and na2o}, the oxides in percent of the ash; a fuel without ash needs no `ash`. Or `coal` names one of the table, and what you give beside it goes before the table's. The table has CO-BIT, IN-BIT, KY-BIT, OH-BIT, PA-BIT, UT-BIT, VA-BIT, WV-BIT (bituminous coal by the state of the mine), MT-SUB, WY-SUB (subbituminous), ND-LIG (lignite) and PETCOKE, which stands for a coke with next to no ash. Heating value and ash go together: both dry or both as received.",
        )));
    }
    if id == "FMT-KILN-ASH-OUT-1" {
        fields.push(("feed", Json::str("The feed's lime saturation `lsf`, silica ratio `sm`, SiO2 / (Al2O3 + Fe2O3), and alumina ratio `am`, Al2O3 / Fe2O3.")));
        fields.push(("fires", Json::str(
            "What each choice of fuels does. `fuels` has each fuel's heat and ash as they were used, with the kilograms of fuel and of ash per tonne of clinker, and `ash_kg_per_t` is the ash of all. `clinker` holds its oxides in percent, `lsf`, `sm` and `am` its ratios, and `phases` alite c3s, belite c2s, aluminate c3a and ferrite c4af in percent by Bogue, null where his rule does not hold: with alumina below 0.64 of iron, or with so little or so much lime that a phase would be below nothing. `from_ash` is the part of the clinker's CaO and MgO that came with the ash and so gave off no carbon dioxide: `kiln clinker` takes it as --cao-noncarbonate-pct and --mgo-noncarbonate-pct. `feed_lsf_for_target` is the lime saturation that the feed needs for the clinker to get `target_lsf`, and null without a target or where no lime gives it. `alkalis` has the clinker's K2O, Na2O and Na2O + 0.658 K2O in percent, and is null if the feed was given without them.",
        )));
        fields.push(("checks", Json::str(
            "The rule on `burns` of about three days each at one kiln in Alabama, 2006 to 2009. Errors are told less measured, in points of the clinker's lime saturation: `mean`, `rms` the root of the mean square, and `apart` what is left of it without the mean. `ash_left_out` takes the feed's saturation for the clinker's. The heat per tonne was not printed: `at_plant_heat` takes `plant_heat`, from the rates of the one burn on coal alone, and `at_us_heat` takes `us_heat`, the middle for U.S. dry kilns in 2007. `always_the_mean` is how far off it would be to name the mean of the clinkers every time. `second_laboratory` has the burns that another laboratory measured too, and how far apart the two laboratories lie. `alkalis` says the same of the clinker's K2O and of Na2O + 0.658 K2O, in percent of the clinker, with `found_of_told_pct`, how much of the potassium or alkalis told was found.",
        )));
    }
    if id == "FMT-QUALITY-APPROVALS-IN-1" {
        fields.push(("approvals", Json::str(
            "Each has `id`; `kind` (MixApproval, SourceApproval, EpdVerification or Qualification); `subject`, the exact name with its version; `issuer` {kind, name}, where kind is Human, Organization, Agent or Service; `conditions`, a list of words that a use must meet; `valid_from` and `valid_through`, its first and its last day; `document`, the SHA-256 or BLAKE3 of the letter or list in 64 hexadecimal digits; `verified` {by, record}, where by is Signature or VerifyAgainstSource, or null if nobody checked the document; `on_file`, the day on which it came to you; `revocations`, a list of {document, effective, on_file}. Days are written as 2026-12-25.",
        )));
        fields.push(("uses", Json::str(
            "Each has `id`; `needs`, one of the kinds above or Dispatch; `subject`; `meets`, the conditions that it meets, in the approval's own words; `on`, the day of the use; and, if wanted, `known_on`, the day whose knowledge counts, which is otherwise the day of the use.",
        )));
    }
    if id == "FMT-QUALITY-APPROVALS-OUT-1" {
        fields.push(("approvals", Json::str(
            "The approvals of the file. `recorded` is false, with a `refusal` and `why`, for one that software issued, that nobody verified, or that ends before it begins; such a one covers nothing.",
        )));
        fields.push(("uses", Json::str(
            "`covered` is true if an approval of the kind that the use needs covers it. `covered_by` then names each such approval with `through`, its last day, and `revoked_from`, the day of a revocation that is on file and still ahead. Otherwise `why_not` tells of each approval of the same kind or for the same subject what keeps it from covering the use; it is empty if there is none.",
        )));
    }
    if id == "FMT-REG-BINDING-OUT-1" {
        fields.push(("site", Json::str(
            "The plant as the public records of today show it. `kiln` is true if it reports a kiln's CO2 to EPA. `source` is \"major\" or \"area\" (a smaller source of hazardous air pollutants) by the program under which EPA lists the rule for cement kilns, \"both\" if it lists it under both, and null if under none; `new_kiln_rule` is true if EPA lists the standard for new kilns (40 CFR 60 subpart F). `waste` holds EPA's codes for the rules on burning hazardous waste (CAAMACTEEE) and other solid waste (CAANSPSDDDD).",
        )));
        fields.push(("rules", Json::str(
            "The rules that bind on the day `valid`, by what was known on the day `record`, those that would if a fact were as it is not known to be, and those under a court's stay. `binds` is Yes, No or Indeterminate, with its `reason`. `needs` lists the facts that are missing. `asks` and `cite` are in the words of `checked`, not of `record`. `kilns`, where it is not null, says which kilns the rule binds by the day on which work on them began (built new or rebuilt), in one or more spans: after `begun_after`, up to and with `begun_upto`, null where the span has no such end. A kiln that was modified can fall under it too; then `needs` asks for that day. `gives_way`, where it is not null, names rules whose limit on the same thing counts instead of this one, or will once the kiln meets it, with the words that say so. `since` is the first day from which the rule has held without a break, and `until` the first on which it no longer does, at the latest (some old limits end sooner for a kiln that certifies that it meets the new ones); null where kilns differ or no end was known. `stayed_from` is the first day of a stay whose end was not known. `enforcement` is Paused if the agency had said that it is not enforcing the rule, which changes nothing about `binds`. `documents` are the rule's own words and the last word on each of its days; with --rule, every document on it that was out. In each, `known` is the day from which it could be known (some documents tell of a law or a court's order of an earlier day than their own), `quote` its words, and `document` where to read them; `sha256` is the digest of the text as it was read.",
        )));
        fields.push(("ahead", Json::str(
            "What will begin or end after `valid`, by what was known on `record`, in the order of days. `kilns` as in `rules`. What only a modified kiln would be under is left out unless --kiln-modified gives the day.",
        )));
        fields.push(("watch", Json::str(
            "Proposals on these subjects that were out on the day `record` and had not been answered by a final rule. A proposal binds nobody.",
        )));
        fields.push(("reports", Json::str(
            "For cement plants: when the yearly report of greenhouse gases for the year before `valid` and for its own year is due, by what was known. `moved` is true if a rule moved the day for that one year. A usual day on a weekend is told as the Monday after, since the rule says so. `documents` holds the words. Empty before the report was asked for.",
        )));
        fields.push(("reach", Json::str(
            "What the documents that were out on `record` say about whom these rules mean.",
        )));
    }
    if id == "FMT-MIX-SALT-OUT-1" {
        fields.push(("rule", Json::str(
            "Chloride at a depth x after t years is `surface_percent` times erfc(x / 2 / sqrt(D t)). The logarithm of D, in 1e-12 m²/s, is `level`, plus `water_ratio` for each 1.00 that the water ratio lies above `from_water_ratio`, plus `silica`, `ash` and `slag`, each times its percent over `…_counts_to_percent` and at most once, minus `years` times the logarithm of t. D is the coefficient that, held from the first day to that age, gives the profile at that age; do not use it for later years. `half_width` and `ratio_half_width` are the ranges of a depth and of `new_over_old`, on the scale of logarithms.",
        )));
        fields.push(("tested", Json::str(
            "The least and the most of each input behind the rule; what lies outside is refused (190). Water ratios are told for each kind of mix apart. `silica_percent`, `ash_percent` and `slag_percent` hold for mixes that have any; none at all is fine.",
        )));
        fields.push(("told", Json::str(
            "Null without options. `mix` and `new` are the two mixes; `level_lb` is the level in pounds of chloride in a cubic yard. In `by_age`, `expected_in` is how deep the level lies, in inches, with `low_in` and `high_in` around it, and null means deeper than `deepest_in` of `rule`, where nothing shows whether the rule holds. `reaches_cover` tells after how many years, rounded up to a tenth, the level is at the cover: `soonest` by the high end of the depth, `latest` by the low end. Null there means not within 20 years, and `at_most` that it was there at 2 years or before. `new_over_old` is how many times as deep the level lies in the new mix, at any age, with its range; if that holds 1, the two cannot be told apart.",
        )));
        fields.push(("mixes", Json::str(
            "Null with options. The concretes behind the rule: `coefficient` is the mean of the fitted ones between the two ages, and `told_over_fitted` how many times that the rule tells. For most bridges of Florida the water is the most that the specification allowed.",
        )));
        fields.push(("checks", Json::str(
            "In `left_out` each region is judged by a rule that was fitted without it. `off` is the usual miss of the depth in about percent (the root of the mean square of ln(told/measured) times 100) over mixes, and `mean` is above 0 where the depth told was too great; `off_where_known` leaves out cores in which the level lay deeper than anybody measured, or somewhere between two distant samples. `in_range` and `outside` count the cores by the range, and `cannot_tell` those that were too short or too coarsely cut. `right` of `pairs` is how often the better of two mixes was named. `one_for_all` knows no mix, and `life_365` takes the coefficient of that program's manual. `coefficients` is the same for the coefficients, and for the ratio of two depths; `choices` shows what was chosen by such trials, and what the others gave. `splash` has panels above the water that nothing was fitted on, `cracks` how many cores beside and on cracks still held 0.4% deeper than 2 inches, and `decks` the coefficients of road decks in Virginia, in 1e-12 m²/s.",
        )));
    }
    if id == "FMT-QUALITY-TARGET-OUT-1" {
        fields.push(("sources", Json::str(
            "Weekly lists of a state's cylinder breaks. A `test` is the average of two or more cylinders of one sample, broken 28 to 31 days after they were made; a mix is a design number with its required strength. Left out are `tests_without_a_design_number`, whose cell for the design is empty, and `tests_of_bag_mix_grout_and_the_like`, which have a word there. `of_these_below_required_percent` of the first fell below the required strength itself, beside `tests_below_required_percent` of those that count. `names_and_digests` names a file of this repository that lists every list with its address and SHA-256.",
        )));
        fields.push(("tested", Json::str(
            "The averages and deviations of the records behind the table, without the outer hundredth on either side. `month_change_percent` is how much more the months of a job were worth than those of its record. A deviation or a change of months outside is refused (190); an average or a specified strength outside is not.",
        )));
        fields.push(("added_psi", Json::str(
            "Margins are counted in spreads: the square root of the squares of the record's deviation and of this many psi. Counted in deviations alone, records of 500 to 750 psi would be told too few low results and uneven ones too many. `added_psi` and `by_deviation` in `checks` show how it was chosen and how well it does.",
        )));
        fields.push(("told", Json::str(
            "Null without options. `spread_psi` is the record's spread. `rule` is the least average that the usual rule asks for, as in `quality fcr`, rounded up; `one_in_100` the least at which no more than 1 test and 1 average of three in 100 came out low, never below the rule's; `yours` is --mean-psi. `by_aim` goes up from the rule's in steps of 200 psi. In each row `deviations` is the margin over the specified strength in deviations of the record, and `spreads` the same in spreads (in the job's month, if the months are known). `low_tests_percent` is the share of tests more than 500 psi (above 5,000 psi: a tenth) below the specified strength, `low_averages_percent` that of averages of three tests in a row below it, and `jobs_of_10` and `jobs_of_30` tell how many jobs of so many tests had at least one. With --record-months and --job-month the record's average is first moved by what `by_month` says that these months are worth, and the shares are those of `needs_in_known_months`.",
        )));
        fields.push(("least_cost", Json::str(
            "In `told`; null without prices. For each price of a low test, the aim at which the stronger concrete (over the rule's aim) and the low tests and averages cost least together, looked for every 10 psi from the rule's aim up to 4,000 psi more; `at_most` is true if the search ended there. Costs are for a cubic yard; `low_usd_per_yd3_at_rule` is what the low ones cost at the rule's aim. It takes for granted that every low test costs the same.",
        )));
        fields.push(("needs", Json::str(
            "For each length of a record, the margins in spreads that kept low tests and low averages to 1 in 100 in the 30 tests after it. `from` and `to` hold the middle 90 of 100 answers when the mixes are drawn again at random.",
        )));
        fields.push(("needs_in_known_months", Json::str(
            "The same where the months of the record and of each later test are known, and the record's average is moved by what they are worth. What a month is worth comes from the same tests; with the other half of the mixes it comes to the same.",
        )));
        fields.push(("rule_kept", Json::str(
            "What followed where each mix is taken as sold for the highest strength that the usual rule allows after its record: `seen_percent` of the tests, averages and jobs in the 10 or 30 tests after it, with the middle 90 of 100 when the mixes are drawn again, and what independent normal tests would have given.",
        )));
        fields.push(("wander", Json::str(
            "Why the rule's margins are not enough. `job_average_strays` is how far the average of a job lies from that of its record, in deviations of the record (root of the mean square), beside what chance alone gives. `neighbours` is how much two tests of a mix have in common that lie so many tests apart. `within_14_days_months_known` tells the same for tests of one day and for tests 1 to 14 days apart, on the same contract and on two. Whether what they share comes from the plant, the crew or the laboratory, the lists cannot tell. `two_cylinders_apart_percent` is how far two cylinders of one sample differ on average.",
        )));
        fields.push(("by_month", Json::str(
            "How much stronger or weaker the same mix tested, by the month in which it was made, in percent of its average. `told` uses it only with --record-months and --job-month.",
        )));
        fields.push(("by_required", Json::str(
            "What the state required and what the mixes reached. `jobs_of_30_after_30` is how much each class adds to the shares after a record of 30. `deviation_within_a_mix_psi` is the median over mixes with 15 tests or more, and `below_required_percent` the share of tests below the required strength itself.",
        )));
        fields.push(("checks", Json::str(
            "`added_psi`: how much worse low results are told if so many psi are added, by mixes that the shares do not come from, and between which numbers the best one lies when the mixes are drawn again. `by_deviation`: the jobs after a record of 30, from even to uneven records, with the share of low averages after the rule, its range, and what the table tells, counted in deviations and in spreads. `by_season`: the same jobs by how much weaker or stronger their months are than the record's, with the share of averages beyond the margin for 1 in 100; what a month is worth comes from the other half of the mixes here. `strays_with_months_known`: `job_average_strays` without the season. `later_years`: margins and months taken from the earlier years only, and how often the tests of the later years came out lower; `added_psi` was chosen with all years in view. `in_random_order`: the margins if the tests of each mix are dealt out again without regard to their days, in a dozen deals. `one_test_a_day`: with the first test of each day on each contract only. `one_contract_at_a_time`: with records and jobs from one contract. `averages_on_one_contract`: the margin where three tests in a row are from one contract.",
        )));
    }
    if id == "FMT-QUALITY-EARLY-OUT-1" {
        fields.push(("sources", Json::str(
            "Weekly lists of a state's cylinder breaks. A pair is the early break of a sample, 1 to 14 days after it was made, and the test of the same sample at 28 to 31 days, with two cylinders or more; a sample broken early on several days gives as many pairs. Cylinders labelled 121 and 121E are one sample, and those of one age are one break. Mixes without a design number are left out. `names_and_digests` names a file of this repository that lists every list with its address and SHA-256.",
        )));
        fields.push(("left_out", Json::str(
            "`without_a_28_day_test` counts early breaks whose sample has no test of two cylinders at 28 to 31 days in the lists. `of_these_weak` are those that reached less than eight tenths of the specified strength after six days or more, and `weak_ones_kept` the same among the pairs: of half of the weak ones the end is not known. `more_than_a_fifth_lost` counts pairs that would have lost more than a fifth of their strength; one of the two numbers must be wrong. `specified_stronger` counts pairs specified above 5,000 psi: their level is `level_of_these_psi`, and that of the other pairs in the same years `level_of_others_then_psi`.",
        )));
        fields.push(("tested", Json::str(
            "The specified strengths among the pairs, and how many pairs the highest of them has. Stronger concretes are refused (190), and so are ages above 14 days and breaks weaker than `least_psi` or stronger than `most_psi` of their age in `by_age`.",
        )));
        fields.push(("rule", Json::str(
            "The strength still to come is `level_psi` times the factor of the month (`by_month`) times ln(28 / age), however strong the concrete is. The level is that of the newest year, and `from_psi` and `to_psi` hold the middle 90 of 100 when that year's contracts are drawn again; `years` of memory did best in `checks`. `own_pairs_weight` is how many pairs of one's own weigh as much as the lists.",
        )));
        fields.push(("told", Json::str(
            "Null without options. `level_psi` is the level used, and `own_pairs` the asker's own one, if pairs were given. `gain_psi` is what is still to come and `expected_psi` the strength at 28 days; eight of ten samples lay in `eight_of_ten_psi`. `below_specified_percent` is the share of past samples whose miss would leave this one below the specified strength, and `more_than_500_below_percent` the same for 500 psi less, where a single test counts as failed under the usual rule. `early_break_needed` is the least break at this age that brings the first share down to 10, 5 and 1 percent, or null if that is weaker than every break seen at this age. `weak_breaks` stands beside a break after six days or more that is below eight tenths of the specified strength: how many samples with such a break had a forecast, how many low tests their chances add up to, and how many came. `aci_209_psi` is what the printed curve t / (4 + 0.85 t) makes of the break; at 7 days that is the rule of 70 percent.",
        )));
        fields.push(("by_age", Json::str(
            "For each age of the early break: `log` is ln(28 / age) and `root` its square root, by which the misses grow. `least_psi` and `most_psi` are the weakest and the strongest break seen. `gain_psi` is the average gain to 28 days, and `level_psi` the level that this age alone would give.",
        )));
        fields.push(("by_month", Json::str(
            "The factor on the level by the month in which the sample was made: a wave over the year, fitted on all pairs. Cylinders made in winter gain more after the early break.",
        )));
        fields.push(("by_year", Json::str(
            "The level of each year alone; `from_psi` and `to_psi` hold the middle 90 of 100 when the year's contracts are drawn again.",
        )));
        fields.push(("by_strength", Json::str(
            "7-day breaks from the weakest tenth to the strongest: the average gain to 28 days in psi stays about the same, and in percent of the early break it more than halves.",
        )));
        fields.push(("misses", Json::str(
            "How far samples ended from what they were told, in psi for each unit of `root`, when each year was told from what had been known before it began. `below_per_million` counts them at `first_psi` and every `apart_psi` from there. `worst_percent` is the miss that so many percent of the samples fell short of, and `best_10_percent_psi` the one that a tenth went beyond. `ended_below_percent` is how many ended below the strength told, most of them by a little.",
        )));
        fields.push(("checks", Json::str(
            "`rivals`: contracts told by a level and months that were fitted without them, beside the two printed curves of ACI 209 and fib Model Code 2010; `on_average_psi` above 0 means that too much was told. The last two rows are the weakest and the strongest quarter of the 7-day breaks. `years_back`: how many years of memory tell the next year best. `inside_eight_of_ten`: how many samples of each age ended in the range. `chances`: every pair is asked for nine strengths, from 1,000 psi under the required one to 3,000 over it; `told_percent` comes from the misses of the other years, `seen_percent` is what came. By year, by age and for the weakest tenth only the questions told 5 to 95 percent count. `warned`: the pairs with a chance of 5 percent or more at the strength that was required, and at 250 and 500 psi above it, and the others; `low_told` adds the chances up, and `low_samples_seen` counts a sample once that was broken early twice. `weak_breaks`: the same for breaks below eight tenths of the required strength after six days or more, by samples. `odd_breaks`: how much of an unusual 7-day break of a mix is still there at 28 days. `own_pairs`: what the pairs of the same mix add to the lists. `elsewhere`: the same rule, not refitted, on concretes of laboratories in other places; `level_psi` there is their own.",
        )));
    }
    if id == "FMT-MIX-SETTING-OUT-1" {
        fields.push(("rule", Json::str(
            "An hour at T kelvins counts as exp(-1000 · `kj_per_mol` / 8.314 · (1/T - 1/T0)) hours at `counted_at_f`, whose kelvins are T0. The hours are added up until they make those of the laboratory's test. One number stands for all mixes and for both sets. `range_percent` is how wide the range is: 150 means up to 1.5 times as many of these hours, or as many divided by 1.5. It is the narrowest, in steps of 5, that holds nine of ten tests of each set, colder and warmer than 73 °F. `between_shortest_percent` and `between_longest_percent` are the ends of the range for the time between the sets, in percent of the time told.",
        )));
        fields.push(("tested", Json::str(
            "What the command answers for; the rest is refused (190). `concrete_f`, `initial_hours` and `final_hours` are the least and the most among the tests, the two sets in the test from which the others of a mix are told. `lab_f` is how warm the mortar in the laboratory may have been, about as ASTM C403 has it; some of the tests behind the rule began cooler.",
        )));
        fields.push(("times_as_long", Json::str(
            "How many times as long as at 73 °F concrete needs to set, by its own temperature: by this rule, by the rule of thumb that 20 °F less doubles the time (`double_per_20f`), and by the same law with the number that is usual for strength (`kj_41_5`). The ready-mix association prints the rule of thumb for cold weather only; that 20 °F more halve the time is this project's reading of it.",
        )));
        fields.push(("told", Json::str(
            "Null without options. `lab` repeats the times that were given. `by_temperature` tells both sets of this mix at steady temperatures. With a temperature, `expected` tells when each set comes, in hours from the mixing on, and `earliest` and `latest` are the ends of the range. `between_hours` is the time from the initial to the final set, with a range of its own. `other_rules` is what the two others say. In `concrete_f` the last temperature holds on.",
        )));
        fields.push(("checks", Json::str(
            "Errors are ln(told/measured) times 100, about percent: `off` is the root of their mean square, and `mean` is above 0 where too long a time was told. `all` counts every document once, and `laboratories_only` leaves out the paving sites; `no_correction` takes the laboratory's times as they stand. `in_range` counts the tests between `earliest` and `latest`, the one beside `tests` and `mixes` those of all documents, `sooner_than_range` and `later_than_range` those that set before or after. `in_laboratories` and `at_paving_sites` count every test once. In `by_document`, `coldest_f` and `warmest_f` are the ends of the tests' temperatures, `others` how far off the other rules are, and `left_out` judges a document by the number and the range that the others give; the `left_out` and `left_out_in_range` beside it are that for all documents. `by_side` parts the tests by set, colder and warmer than 73 °F, and has every document once in `each_document_once`. `between` is about the time from initial to final set. `keiths_cements` compares ten mixes with two cements, the one of 1.0% alkalis with more water reducer; most of their temperatures are assumed. `two_numbers`: one number for colder and one for warmer concrete, or one for each set, and how far off they are on documents left out. `own_second_test`: how far off a number is that a second test of the same mix gives, asked for the same side of 73 °F or for the other, beside this rule on the same tests (`own_number`, `rule`).",
        )));
    }
    if id == "FMT-MIX-WAIT-OUT-1" {
        fields.push(("rule", Json::str(
            "A day at F °F counts as (F - `datum_f`) / (`lab_f` - `datum_f`) days in the laboratory. The days are added up, and the strength at that age is read from the laboratory's tests, on a straight line against the logarithm of age between two of them. This is Nurse and Saul's rule with a datum of 32 °F; nothing in it is fitted. Nothing is told below `floor_percent` of the strength at 28 days, or above `warm_ceiling_percent` of it if the concrete ever has `warm_f` or more. `half_width` is half the width of the range in ln(strength).",
        )));
        fields.push(("tested", Json::str(
            "The least and the most of each input behind the rule; what lies outside is refused. `lab_age_over_age_before` is how many times older the laboratory's concrete may be in one test than in the test before.",
        )));
        fields.push(("times_as_long", Json::str(
            "How many times as long as at 73 °F concrete needs for the same strength, by its own temperature: by this rule, and by two others that are much used, Nurse and Saul's with the older datum of 14 °F and Arrhenius's with 41.5 kJ/mol.",
        )));
        fields.push(("told", Json::str(
            "Null without options. `in_lab`, `expected` and `low_end` are the hours, and the days rounded up to a tenth, after which the strength is reached: at 73 °F, at the temperatures given, and there with room for 18% less strength than told. `at_most` is true where the first strength that can be told is already enough, so it may have been enough sooner. `low_end` is null where, with that room, the strength lies beyond the laboratory's last test, or above the limit for warm concrete. `other_rules` are `expected` by two other rules. `by_day` lists some days with the temperature of the day, the age in the laboratory that they stand for, the strength told, and 18% less; it leaves out what cannot be told. `concrete_f` repeats the temperatures; the last holds on.",
        )));
        fields.push(("mixes", Json::str(
            "Null with options. The mixes behind the rule: how many tests at 73 °F and how many colder or warmer, their strength at 28 days, and how far off the rule was, in all and in the cold (below 68 °F). NISTIR 4819, NBSIR 81-2244 and NRMCA 2008 tested mortar, Wade and Nixon concrete.",
        )));
        fields.push(("checks", Json::str(
            "Errors are ln(told/measured) times 100, about percent: `off` is the root of their mean square, `mean` is above 0 where too much was told. `within` is the percent of the tests inside the range, `less_than_low_end` how many had less strength than its low end. `by_rule`: this rule, the plain age (`no_correction`) and the two others on the same tests, cold (below 68 °F) and warm. The rule, the floor and the range were chosen on `chosen_on`, four laboratory sets, and then judged on `judged_on`: mortar that was moved from the cold or the heat to 73 °F, whose strengths had been seen before, and cylinders of a girder and of four bridge decks. Afterwards some tests that had been overlooked were added, and the limit for warm concrete was set on all of them; `warm_end` are the warm tests that it leaves out, with the strength that the rule would have told, and `less_than_the_limit` counts those that had less than the limit. `by_share`: why there is a floor; warm tests above their limit are in it too. `fewer_lab_tests`: if the laboratory had tested only at about these ages. `in_place` are tests of the bridge decks themselves, told apart: cores are drilled out, and the force of a pullout is turned into a strength.",
        )));
    }
    if id == "FMT-TWIN-ENERGY-OUT-1" {
        fields.push(("fuel_fields", Json::str(
            "`gj` is the higher heating value of one `unit` and `kg_co2_per_gj` the CO2 of that heat, each at the low and at the high end, from EPA's table C-1 (40 CFR 98). `between` names the substances of that table, one or two. A mixture of the two by weight lies between the ends. The pairs of numbers in `kilns` and `carbon` are these two ends; those in `swapped` and `checks.fall` are the least and the most that the ends allow.",
        )));
        fields.push(("kiln_fields", Json::str(
            "`kilns` is wet, dry, both (plants that can run either kind or went from wet to dry in that year, which USGS counts as dry from 2011 on) or all. Until 2012 `plants` has some in it that made nothing all year. `clinker`, coal, petcoke, tires and solid waste are metric tons, oil and liquid waste thousand litres, and gas thousand cubic metres. `gj_per_t` and `fuel_co2_per_t` are per metric ton of clinker. `from_gas` and `from_waste` are parts of the heat in percent; tires count as waste. 2003 has Puerto Rico in it, and no other year has.",
        )));
        fields.push(("power_fields", Json::str(
            "`kwh_per_t` is all power that the plants used, their own included, over the cement that they made. `all` are the plants with kilns, and in 2008 to 2016 one or two grinding plants that report with them; `grinding` are the others without a kiln, but for those that only make masonry cement or grind much slag.",
        )));
        fields.push(("carbon_fields", Json::str(
            "Metric tons of CO2: of the `fuel`, of the `stone` (`stone_t_co2_per_t` times the clinker) and both `together`; `per_t` is per ton of clinker. `epa` is what the plants outside Puerto Rico reported, from all their fuel and stone, with the CO2 of biomass by itself; `plants` are those that gave 25,000 tons or more. `fuel_apart` is the part of it that was reported as fuel outside the kiln's total, in percent. It is null before 2010. `middle_off` is how far the middle of `together` is from EPA's sum, in percent.",
        )));
        fields.push(("swapped", Json::str(
            "Null unless --replace, --with and --percent are given. `less` of the one fuel and `more` of the other in their units, the heat that moves in TJ, the change of the year's CO2 in metric tons, and that in percent of the middle of `together`.",
        )));
        fields.push(("at_odds", Json::str(
            "Rows of the last yearbook in which USGS's own numbers contradict each other by more than 2%: what it `printed`, what follows `by_the_rest`, and what is `used` here.",
        )));
        fields.push(("checks", Json::str(
            "`epa`: in how many of the `years` EPA's sum is `inside` the range, how far the middle is from it in percent, in the mean without signs and with them (`middle_above`), and in the worst year; `lime` is where the middle of the last year would be, in percent, with 60 or 67% of lime in the clinker instead of 65%. `part_load`: by how many percent the heat per ton of dry kilns, at both ends, and the power per ton rise if the country's kilns are ten points less full than the year before, each with its standard error. `fall`: why the CO2 of the fuel per ton of clinker changed between two years, in kg, the least and the most if oil and the wastes were at either end in either year: other `kinds` of kilns, other `heat` per ton within a kind, other `fuels`, and the `whole`.",
        )));
    }
    if id == "FMT-TWIN-PRICE-OUT-1" {
        fields.push(("district_fields", Json::str(
            "`off_mean` is how far, in percent, the district's price was from the mean of the 18 districts of the 48 states: as a mean over all years, over those to 2012, and since. `freight_from_sea` is what it costs, in dollars of 2024 per metric ton, to bring cement to the district's plants from the seaport that can do it for least, as a mean over the plants, and `seaport` the port that is best for most of them. They are null for Alaska and Hawaii, and for the importers that USGS put in no district.",
        )));
        fields.push(("row_fields", Json::str(
            "`price` is USGS's average in dollars of the year per metric ton at the mill or terminal, imported cement included, `against_nation` its distance from the nation's in percent, `shipped` metric tons to final customers and `value` dollars. `rounded` is true where the value has three digits or fewer, which USGS mostly prints where a part is estimated. `kilns`, `capacity` (metric tons of clinker that they could make in the year without the days of routine maintenance), `made` (clinker) and `use` (made over capacity, in percent) are null in 2003 and where there are no such districts. A kiln that ran for one day counts for the year. `nation` has the same for every year, with the `use` that USGS prints.",
        )));
        fields.push(("at_odds", Json::str(
            "Rows of a yearbook in which USGS's own numbers contradict each other, with today's `district`: what it `printed`, what follows `by_the_rest`, and what is `used` here. A price is more than a dollar from value over tons, and then `value` is doubtful. Or a capacity asks for a use more than a point from the printed one.",
        )));
        fields.push(("checks", Json::str(
            "`without` and `with` are errors in percent for what was left out in turn, if a rule is not used and if it is. `error` is a standard error; `error_by_year` lets all districts of a year go together, `error_by_district` all years of a district. `index`: the nation's price and BLS's producer price index for cement (WPU1322), as changes from the year before in percent, how far they are apart, and both over the `whole_time`. `total`: how far the rows are from USGS's total, in percent, and the worst year. `revised`: how many prices moved by more than 1% when the next yearbook printed them again, and the most. `sea`: by how many percent districts are dearer for ten dollars more of `freight_from_sea`, over all years and in each of the `years`, with the error; districts were left out. `pull`: the part of its distance from the mean that a district loses in so many `years`, if so many more are `skipped` before the change is measured; districts were left out. `full_kilns`: by how many percent more a price rises for ten points more of `use`, for `districts` against the mean of the year and for the `nation` from one year to the next; years were left out.",
        )));
    }
    if id == "FMT-TWIN-STOPS-OUT-1" {
        fields.push(("kilns_fields", Json::str(
            "The two kilns with an hourly record: `hours` of record, those in which the kiln `ran` (burned fuel), and its `stops`. Stops that begin or end outside the record are not counted. `lengths` counts the stops of both by the hours that they lasted, `[from, to]`, says how many of them began in the `slump` of 2009 and 2010, and adds up the hours that they `stood`; a null has no upper end.",
        )));
        fields.push(("again", Json::str(
            "The chance in percent that a kiln stops again `within` so many hours of a start.",
        )));
        fields.push(("back_fields", Json::str(
            "One row per kiln and length of the stop before (`stood`, in hours from and to). Of the `starts`, the kiln stopped `again` before its gas flow was back at nine tenths of the level before the stop, or it was `seen` to come back within 72 hours, and of a few the end is not known. `half` and `nine_tenths` are hours after the start until the flow was at that part of the level: the quarter of the starts that were soonest, the middle, and the slowest quarter. In `gaps` of them the meter had missed hours, so they may have been back sooner. `lost` is the median of the full-flow hours that the start itself cost.",
        )));
        fields.push(("question_fields", Json::str(
            "What a question does not ask for is null. `plant` (--plant) lists the plant's kiln stacks with a CO2 monitor: `hours` holds the year, the hours that the stack ran, and their part of the year in percent, which is null where the report covers a part of the year. `stop` (--hours): the stops `as_long` as that or longer, `of` all, how many of them began in the `slump`, how many come in 8,760 hours of record (`a_year`), and the rows of `back` for such a stop. `year` (--year): each part of that year on record, `from` a day and for so many `hours`, of which the kiln `ran` some, and its `stops` as `[hours after the start of the part, hours stood]`. A stop that the start or end of a part cuts off may have been longer.",
        )));
        fields.push(("checks", Json::str(
            "The record beside numbers that it was not made from. `totals`: the hours that each filing states for its quarter, and the quarters that `differ`. `ravena`: a third plant's hours of a year here and in its greenhouse gas report. `country`: the part of each year that US stacks with one kiln ran, in percent, and `glens_falls` among them; `idle` stacks did not run at all and are left out, and `percentiles` are the 5th, 25th, 50th, 75th and 95th. `shared`: the means of the `years` in which Glens Falls is in both, and the part of the `warm` months (May to September, by the filings) and of the `cold` ones (the rest of its yearly report) that it ran.",
        )));
    }
    if id == "FMT-TWIN-RAIL-OUT-1" {
        fields.push(("regions_fields", Json::str(
            "A region is a city with the counties around it. `code` is the Board's, and `plants` counts the cement plants in its counties; it is null outside the United States. `from` and `to` repeat the regions that were asked for. The list `regions` is null in an answer about a region.",
        )));
        fields.push(("moves_fields", Json::str(
            "One row for each pair of regions that the Board named for loads on one bill from start to end, the largest first. `miles` is the mean length of the haul by rail. `years` has one entry per entry of `years`, in its order: metric `tons`, the standard `error` of the sample, `filled`, the part of the tons that is guessed from a waybill's cars, and the number of sampled `waybills`. Null is a year in which the Board named no such load; there may have been some. `moves_tons` adds the rows shown, year by year.",
        )));
        fields.push(("totals_fields", Json::str(
            "All cement that ended on a railroad in a year. `both_named`, `only_from_named`, `only_to_named` and `none_named` split it by which ends the Board named. `in_moves` is the part of `both_named` that the rows of `moves` hold; the rest came on a new bill from another railroad, which starts only where the two meet. `last_bills` and `first_bills` are the tons on the last and the first of such bills. The totals count the last ones, and at most the difference of the two may be counted twice. `from_abroad` and `to_abroad` are to and from Canada and Mexico where named.",
        )));
        fields.push(("prices_fields", Json::str(
            "Dollars billed per metric ton in one year, by the miles of the load. Railroads may disguise what a contract pays; `checks.railroads` sets the sample's dollars a ton beside those of the railroads' own reports.",
        )));
        fields.push(("checks", Json::str(
            "The sample beside numbers from elsewhere. `usgs`: tons that USGS's yearbook says left plants and terminals by rail. `railroads`: what the six largest railroads reported themselves. `map`: `twin shock` guesses from distance who supplies whom. If cement is made or landed where it boards the train and used where it leaves it, `beyond_percent` is the part of the rail tons that the guess lacks: for the reach it uses, `reach_km`, for others, and for a map in which distance does not count (`any`). Often it goes on by truck, so this is no proof. `ends_beyond` counts the regions that got more by rail than the map sends them in all, `no_source` the tons left out because they start where the map has no plant or port, and `largest_gaps` names the worst of the last year.",
        )));
    }
    if id == "FMT-TWIN-SHOCK-OUT-1" {
        fields.push(("months", Json::str(
            "The months of the change, of the twelve that the answer can use. Without a change they are all twelve, and `demand` and `loss` are null.",
        )));
        fields.push(("demand", Json::str(
            "Only with --state: the tons it took in those months, and `change`, the tons more (or less, with a minus sign). The `change` of all `origins` adds up to it.",
        )));
        fields.push(("loss", Json::str(
            "Only with --district: `clinker_lost`, what the stopped kilns would have made; `shipped_less`, how much less cement the district ships for it in those months and the five after them, `by_month`; `low` and `high`, two standard errors on each side, for how well past months pin that down. The rest comes from stocks or bought clinker, or is missed in later months.",
        )));
        fields.push(("origins_fields", Json::str(
            "One row for each of USGS's 18 districts and one for `imports`; with --district only that district. `shipped` is what USGS reported for those months. `kilns_used_percent` is the clinker made in them, of what the district's `kilns` can make in as many days. `days_of_maintenance` is the average of a kiln in 2023. `clinker_stock` and `cement_stock` are metric tons at the end of 2023; Michigan's cement includes stock that USGS could place in no district. These five are null for `imports`.",
        )));
        fields.push(("checks", Json::str(
            "How well this works. `demand`: the mean error in percent of a guess at a district's monthly shipments, from the same month of the `year_before` alone, with the `nation`'s growth, or with a `map` that has the totals of 2015. Its reach was chosen on the years to 2015, so the errors `from_2016` are on months it had not seen. `loss`: tons shipped less for each ton of clinker lost, to 2015 and since 2016, each with its standard error in `spread`; the answers use the later rate, which no later year can test; `unseen`, what the older rate explains of the later years; `neighbours`, whether it helps to let the map hand the lost sales to others, on the months in which every district's clinker is known; `before`, what is there already in the three months before. `kilns`: whether USGS's months fit its yearbook's kilns.",
        )));
    }
    if id == "FMT-TWIN-READYMIX-OUT-1" {
        fields.push(("places_fields", Json::str(
            "Null without --state or --county. Each place is a row with the cells that `columns` names. `county` is a five-digit code. `portable` is true for a plant that moves. `signs` says what shows the place in use: `air`, an air permit in operation; `water`, a water permit in force; `emissions`, an entry in operation in the emissions inventory; `toxics`, one that is active in the toxics register. `epa_ids` are its ids in EPA's registry, where several can stand for one plant. Null is a cell that EPA lacks or that cannot be right.",
        )));
        fields.push(("states_fields", Json::str(
            "`places` counts the list, `portable` and `no_position` some of it. `census` is the ready-mix establishments with payroll in 2023, null where Census has no row; one can run several plants. `osha` counts the addresses of the ready-mix plants that reported their injuries of 2024 to OSHA, and `osha_found` those that are in this list.",
        )));
        fields.push(("checks", Json::str(
            "`list` is the length of the list, which is no count of the country's plants. The rest sets it against two sources it was not made from. `osha.found` is a lower bound, because an address written differently is missed. `signs` counts EPA's sites with a ready-mix code by what their records say, and how many stand at one of OSHA's plants, which were at work in 2024: `alive` sites are in the list, also those that another record marks as shut.",
        )));
    }
    if id == "FMT-TWIN-WEATHER-OUT-1" {
        fields.push(("plants_fields", Json::str(
            "`station` is the nearest one with a complete year and `metres` its distance over the ground. `nearer_incomplete` names nearer stations that lack hours or whose humidity sensor failed. `no_station_because` says why a plant has none.",
        )));
        fields.push(("stations_fields", Json::str(
            "Without --id each station is a short row. With --id it is the whole record: `misread` counts readings left out as impossible, `months` holds January to December in degrees C and m/s, with `cold_h` the hours up to 40 F and `hot_h` those above 90 F, and `hourly_sha256` is the digest of archive/twin/weather/<station>.txt.",
        )));
        fields.push(("day", Json::str(
            "Only with --day and --hours; else null. `hours` has a row for each full hour from midnight, standard time: [hour, temperature in C, dew point in C, wind in m/s, evaporation in lb/ft2/h]. The last is null without --concrete-f. Null is a reading that the station does not have. `cracks_likelier_h` counts the hours above 0.2 lb/ft2/h and `cracks_unlikely_h` those below 0.1, the limits of the Portland Cement Association.",
        )));
    }
    if id == "FMT-GYM-PLAY-OUT-1" {
        fields.push(("log", Json::str(
            "One row per event: [second, event, truck, order, load, plant, half cubic yards], with null for a column that does not apply.",
        )));
        fields.push(("money", Json::str(
            "Whole cents. Sales are positive, costs are negative, and total is the sum of the other lines.",
        )));
        fields.push(("orders", Json::str(
            "`start` is the time ordered and `ready` when the crew can begin, which is later only with --late-sites. `called` is when the order became known and `cancelled` when it was called off, or null. `road_m` is the road distance to each plant.",
        )));
    }
    if matches!(id, "FMT-GYM-PLAY-OUT-1" | "FMT-GYM-LOADS-OUT-1" | "FMT-GYM-COMPARE-OUT-1" | "FMT-GYM-ENV-OUT-1") {
        fields.push(("ground", Json::str(
            "Null for the toy's square. With --ground: the real county, the credit due, `checks` of roads against straight lines, and the plants by EPA id and address in the order of their numbers. Sites lie where homes were built since 2020: `new_homes` is Census's estimate for the county, and `new_homes_margin` its 90% margin.",
        )));
        if id != "FMT-GYM-LOADS-OUT-1" {
            fields.push(("rules", Json::str(
                "What every day has in common. A truck holds `truck_holds` half cubic yards. Loading it takes `mean_batch_s`, the yard after that `mean_yard_s`, pouring a full load `mean_pour_s` and washing at the site `mean_wash_s`, each on average; emptying a refused load at the plant takes `dispose_s`. A site refuses a load whose pouring has not begun `refused_after_s` after its loading began. A pause longer than `cold_joint_after_s` inside a pour makes a cold joint. The money is in cents: `price_yd3` for a yard poured; `material_yd3` for a yard batched, `truck_hour` for a truck with its driver from the start of its loading until it is back and empty, `overtime_hour` more for what lies beyond `overtime_after_s` of the shift, `crew_hour` for a crew that waits, `cold_joint` each, `dumping_yd3` for a yard refused and `short_yd3` for a yard ordered and never poured. With --slump-test yes also the ordered slump `slump_um`, how far off a site takes it (`slump_tolerance_um`) and `water_mixing_s`, how long added water is mixed; with --late-sites yes `mean_late_s`.",
            )));
        }
        fields.push(("order_sizes", Json::str(
            "`orders` in `rules`, or in the `setting` of gym loads. `saudi`: the order sizes of one Saudi plant, in trucks of 8.5 cubic yards. `us`: more and smaller orders, 29 cubic yards on average, in trucks of 10, so that a load is the average US one of 2023, 8.5; how the sizes spread is assumed. A day needs as much concrete with either, on average.",
        )));
        fields.push(("slump_test", Json::str(
            "In `rules`, or in the `setting` of gym loads. With --slump-test yes a site takes only concrete within an inch of the ordered 4 in, and the plant aims at that for the mean way out. A load that is too stiff gets water once (the event `watered`), is mixed for 150 seconds and tested again. One that is still off is refused, and so is one that is too wet.",
        )));
        fields.push(("late_sites", Json::str(
            "In `rules`, or in the `setting` of gym loads. With --late-sites yes a site is ready some time after the ordered one, about 10 minutes on average and an hour at most. Trucks that come before wait, and the crew's waiting counts from then. The event `ready` tells it, and nothing before.",
        )));
        fields.push(("think_time", Json::str(
            "In `rules`, or in the `setting` of gym loads. `no`: the day waits while a dispatcher thinks. Otherwise the world goes on for `answer_ms` and `token_ms` for each token before an answer is carried out, rounded up to a second. A token is `bytes_a_token` bytes of the step as JSON without blanks, and of its `thoughts`; a part counts whole. These are assumptions, and no model was timed.",
        )));
    }
    if id == "FMT-GYM-FLEET-OUT-1" {
        fields.push(("costs", Json::str(
            "Dollars. `own_year` is what a truck costs a year whether it runs or stands, and `paid_hour` an hour of a driver with the truck, fuel and repairs. Both are worked out from `survey`: delivery cost by the yard, times yards by truck or by driver hour. `crew_hour` is what an hour of a waiting crew costs and `joint_cost` a cold joint; both are assumed, and they decide how many trucks are worth having.",
        )));
        fields.push(("told", Json::str(
            "Null without options. `yards_a_day` is what the business pours on an average working day of the year. `dispatcher` is who sends the trucks: `punctual` plans all loads of the next hours so that crews neither wait nor stop, `nearest` serves each order from the plant nearest to it, first come first served, by the clock. `trucks` is the fleet with which its year earns most. The second number of each of `other_fleets` is how many dollars a year such a fleet earns less, in whole ten thousands; other days would move it by some ten thousands (`quarters_of_the_days` in `checks`). `nearly_as_good` are the fewest and the most trucks that lose no more than one truck costs a year. A row of `months` holds the month, its demand in percent of the year's average working day, the cubic yards poured on a working day, and how many drivers come. `yards_a_truck_year`, `paid_hours_a_truck_year`, `yards_a_paid_hour`, `loads_a_driver_day` and `out_percent_of_paid_time` can be held against a real business; the last is the share of the paid time between a truck's loading and its return, with every wait on the way. `without_seasons` is the best fleet if every month were alike.",
        )));
        fields.push(("areas", Json::str(
            "Null with options. The best fleet of a business of the usual size in each area, [area, trucks, cubic yards a truck and year] with the dispatcher `punctual`, then trucks and yards with `nearest`. The fewest yards with `punctual` come first.",
        )));
        fields.push(("seasons", Json::str(
            "Null with options. For each area the cement of each month by working day, in percent of the average working day of its year, in the mean of `years`. `working_days` are Mondays to Fridays without seven holidays.",
        )));
        fields.push(("grid", Json::str(
            "Null with options. The simulated days, by `columns`: means of so many `days`, the same ones for every fleet and both dispatchers. `demand_percent` is what such days pour with trucks enough, against the usual days. `cents` is what a day earns before drivers and trucks are paid, `paid_s` and `road_s` are seconds, `yards` and `loads` are hundredths, and `crew_cents` and `joint_cents` are what waiting crews and cold joints cost.",
        )));
        fields.push(("checks", Json::str(
            "`measured` is what US producers and one study of US deliveries report; the share of paid time is worked out from the survey. `without_seasons` is the best fleet if every month were alike. `planning` holds the best fleets of three dispatchers on usual days and what each pours; `rolling` plans too, but less well than `punctual`. With the best fleet of `punctual`, `nearest` earns so many dollars a day less, and so many of them go to waiting crews and cold joints. `nation` is cubic yards for each truck and year if the concrete of every area were delivered by businesses of the usual size with their best fleets, then the mean of the areas' numbers by their cement, and the first number with the other dispatcher and with other costs. `quarters_of_the_days` gives the answers of 50 days each, and for two areas what four trucks fewer and four more than the best fleet of all days lose by them. `single_months` lets a fleet meet every month of twelve years, each against its own year, in place of their mean. `seasons_of_2004_to_2013` tells by how many percent an area's yards for each truck change at most with the seasons of those years.",
        )));
    }
    if matches!(id, "FMT-GYM-PLAY-OUT-1" | "FMT-GYM-COMPARE-OUT-1" | "FMT-GYM-ENV-OUT-1") {
        fields.push(("thinking", Json::str(
            "Only with --think-time. `answers` were carried out after `seconds` of thinking in all, those of refused steps included. `lapsed` counts the loads that were not sent, because their order was called off or the plants closed while the dispatcher thought. In gym compare each is [first, second] over all days, `tokens` is what each thought before an answer, and `allows` whether it planned for the second in which its answer takes effect instead of the one in which it was asked.",
        )));
    }
    if matches!(id, "FMT-GYM-PLAY-OUT-1" | "FMT-GYM-ENV-OUT-1") {
        fields.push(("ceiling", Json::str(
            "Whole cents. `bad_luck` is what the day's drawn times cost its trucks beyond their means; below zero, the day was lucky. total plus bad_luck is at most `ceiling` for every dispatcher, so over many days nobody without foresight averages more than the ceiling. It may lie above what is possible.",
        )));
    }
    if id == "FMT-GYM-LOADS-OUT-1" {
        fields.push(("load", Json::str(
            "`volume` is in half cubic yards. `wanted` and `weighed` are thousandths of a pound in the order of `materials`, `density` is g/m3, `water_left` is the thousandths of a pound of water that the site may still add on arrival, and `water_added` what it did add. `air` is the air when loading ended, in thousandths of a degree F, or null. `in_tolerance` is the slump when the pour began, or null.",
        )));
        fields.push(("readings", Json::str(
            "[second, event or null, seconds since batching began, thousandths of a drum turn, slump in micrometres, temperature in thousandths of a degree F, yield stress in thousandths of a pascal]. A value its source does not cover is {\"unknown\":REASON}, with REASON explained in `reasons`.",
        )));
        fields.push(("temperature", Json::str(
            "Needs --concrete-f, and --air-f or the measured day of --plant, --day and --hours. Up to 40 F of air, --concrete-f is the concrete at the end of loading; above 90 F, it is the first reading on site, 15 minutes after batching. Between the two, no source was found.",
        )));
    }
    if id == "FMT-LOADEV-1" {
        fields.push(("numbers", Json::str(
            "Whole numbers in text. Every field is there, and null where it is not known. Masses are micrograms, times microseconds, and an id is its kind, a colon and 32 hex digits, such as `load:...`. A volume is {\"thousandths\":N,\"unit\":\"yd3\"|\"m3\"}. `world` is Sim, Replay, Shadow or Real.",
        )));
        fields.push(("mixes", Json::str(
            "What each of the producer's mix codes meant from `from_us` until `until_us`: {code, from_us, until_us, design}. `design` is {constituents, admixtures, specified_psi, required_average_psi, at_days, specifications}, and a material {name, class, source, mass_ug_per_yd3, moisture}, with OvenDry, Ssd or AsBatched. The mix version is the BLAKE3 digest of the design, its lists sorted by name. A code that means two designs at once refuses 230.",
        )));
        fields.push(("loads", Json::str(
            "{load_id, events}, oldest first. Each event is {at_us, revolutions, event} and its own fields: Ordered {order_id, rev, customer_id, project_id}; Allocated {plant_id, truck_id, driver_id}; Batched {batch_id, scale_id, first_contact_us, components of {name, lot_id, mass_ug, moisture}}; Ticketed {ticket_id, rev, mix_version_id, mix_code, quantity, discharge_limit, e_ticket_ref}; WaterAdded {mass_ug, requested_by, initials}; AdmixtureAdded, which has a lot_id too; Sampled {sample_id}; Tested {property, value, unit, sample_id}; Discharged {quantity}; Rejected {reason}; Returned {mass_ug, reason_code, disposition of {code, permit}}; Split {children of {load_id, mass_ug}}; and Departed, Arrived, PourStarted and Washed, which have none. `revolutions` counts the drum's turns since first contact.",
        )));
        fields.push(("discharge_limit", Json::str(
            "{source, source_id, edition, edition_id, valid_from_us, valid_until_us, clock, limit_min, limit_revolutions}. `source` is Purchaser, ProducerSet, or Specification with its source_id; `clock` is FirstContact, Departed, Arrived or PourStarted; `edition` is a dated edition of ASTM C94, such as C94-21. Without a limit or an edition it refuses 102: no limit is assumed.",
        )));
    }
    if id == "FMT-LOAD-TICKETS-OUT-1" {
        fields.push(("tickets", Json::str(
            "{digest, design_ug, at_discharge_start, at_discharge_end, ticket}. `ticket` is a FMT-TICKET-1 document, `digest` its BLAKE3 digest, and `supersedes` in a later revision the digest of the one before. Each `at_...` is null until it happened, and then {age_us, within_limit} with remaining_us and remaining_revolutions, or with refusal and why. `within_limit` is null, and the load counts as unchecked, when the limit could not be compared: a reading such as the drum's turns was missing, or the term was not in force then. `design_ug` is what the design gives for the stated volume, beside the ticket's `mass_ug` from the scale; no tolerance is applied. The age counts from the batch's first contact of water and cement, also after a split, a new ticket or another order.",
        )));
        fields.push(("without_ticket", Json::str(
            "The loads that never got a ticket. A load that was split before its ticket is one of them.",
        )));
        fields.push(("returned", Json::str(
            "In `summary`: `returned_ug` is every return of every load, also of loads without a ticket. `given_to_another_order_ug` is the part of it that was given to another order.",
        )));
    }
    if id == "FMT-GYM-COMPARE-OUT-1" {
        fields.push(("means", Json::str(
            "Cents a day. mean_difference, interval_95 and deviation are of second minus first on the same days. The interval is 1.96 standard errors each way, and null below 30 days.",
        )));
        fields.push(("pairing_gain", Json::str(
            "How many times larger the variance of the difference would be if the two dispatchers had played different days. Null when their difference never varies.",
        )));
        fields.push(("share_of_the_way", Json::str(
            "`mean_ceiling` is a mean that no dispatcher without foresight can pass, in cents a day, and `mean_bad_luck` is what the drawn times cost [first, second] beyond their means. share_of_the_way is how far the second goes from the first towards the ceiling, in percent, with the bad luck taken out. The best dispatcher possible may lie below the ceiling, so the share of what is possible is this or more. Null unless the second earns more.",
        )));
        fields.push(("rows", Json::str(
            "`each_day` is [seed, first, second] and `lines` is [line, first, second] summed over the days, all in whole cents.",
        )));
    }
    if id == "FMT-GYM-ENV-OUT-1" {
        fields.push(("alarm", Json::str(
            "A stake that starts at 1 and is bet, before anybody can know them, on the times of every load sent and every pour begun: a load sent earlier than usual on a slow trip wins, and so does a next truck kept away from a slow pour. `stake` is where it ended and `highest` the most it was. Of 100 dispatchers that know no time in advance, at most 1 ever reaches `fires_at`, whatever they do. `days` counts each seed of this session once: a day played again is marked `repeat` and left out, and a day given up runs on without orders and counts. It sees foresight only in the timing of loads, and only within one session.",
        )));
        fields.push(("replies", Json::str(
            "{\"seen\":VIEW} at a decision, {\"refused\":WHY} when the rules forbid the actions, {\"error\":WHY} for a line that is not a request, {\"done\":DAY} at the end of a day, with its money, `ceiling` and `bad_luck`. Only seen and done follow a change.",
        )));
        fields.push(("seen", Json::str(
            "VIEW has now, closes, plants (x, y, stopped, line), trucks (phase, since, plant, on_duty, full, load) and orders (order, x, y, volume, start, ready, called, cancelled, sent, poured, wanted, pouring, and road_m, the metres by road to each plant). `ready` is false until the crew can begin. It holds only what has happened. Whole numbers are strings: seconds since midnight, metres and half cubic yards.",
        )));
        fields.push(("seen.trucks[].phase", Json::str(
            "`off_duty` (the shift has not begun), `idle` (empty at its plant: only such a truck can be sent), `in_line` (waits for the loading bay), `loading`, `in_the_yard`, `driving_out`, `waiting` (loaded, at the site), `pouring`, `washing`, `leaving` (washed: you may choose the plant), `driving_back`, `disposing` (empties refused concrete at the plant). `since` is when that began. `plant` is where the truck is, or else the plant that it last left or is driving to. `on_duty` is when its shift begins, `full` whether there is concrete in the drum, and `load` the last load: its `order`, its `number` among that order's loads, its `volume`, and `batched`, when its loading began, or null.",
        )));
        fields.push(("seen.orders[]", Json::str(
            "`volume` is what was ordered, `sent` what is on its way or was poured, `poured` what is in the forms, and `wanted` what may still be sent. `start` is the time ordered, `called` when the order came in, and `pouring` the truck that pours now, or null. A plant's `line` are the trucks that wait for its loading bay, the first one first, without the one inside; `stopped` says that it cannot load now.",
        )));
        fields.push(("decisions", Json::str(
            "A step's actions are taken together or not at all. An empty step waits. A truck that is leaving a site and is not mentioned drives back to the plant it came from. With --think-time the actions are checked against the view that was answered and carried out when the thinking is over, so plan for that second and not for `now`; `last_answer` in the next view says after how many seconds that was, and which trucks' loads lapsed. A refused step changes nothing, and the next one takes its time too.",
        )));
    }
    if matches!(id, "FMT-MIX-COMPARE-IN-1" | "FMT-MIX-COMPARE-OUT-1") {
        fields.push(("matching", Json::str(
            "at=Acceptance; both sides share project, family, protocol/version, criterion/fcr rule, specified strength, age/tolerance, specimen geometry/cure/lab/method, sampling point and population/time support. Mean-only, unmatched or conflicting documented records refuse 111.",
        )));
        fields.push(("calculation", Json::str(
            "Documented required-average floors use the existing exact sample factor and both formula branches. Outputs retain the governing branch and signed ReferenceMinusCandidate difference; acceptance_probability_status is NotEvaluated.",
        )));
        fields.push(("cement_equivalent", Json::str(
            "Optional supplied positive Cement response on YieldedConcreteYd3; optional nonnegative nominal USD price with explicit year. No implicit response, price or unit conversion. Derived quantities remain Assumed and actual_savings_established is false.",
        )));
    }
    if matches!(id, "FMT-MIX-MATCH-RISK-IN-1" | "FMT-MIX-MATCH-RISK-OUT-1") {
        fields.push(("matching", Json::str(
            "at=AcceptanceProbability; both sides retain the exact documented acceptance scope from mix compare and share a strictly increasing sample schedule inside that support. Each finite joint law binds its mix version and a supplied evidence label.",
        )));
        fields.push(("joint_law", Json::str(
            "Each law contains id, mix_version, evidence, sampled_at_us and paths. Each path contains id, a strictly positive exact probability and one signed offsets_psi value per sample. Weights sum exactly to one and each position has exactly zero expected offset. Paths preserve all supplied dependence and overlapping three-test windows; neither independence nor normality is inferred.",
        )));
        fields.push(("calculation", Json::str(
            "The minimum mean is the maximum of the exact weighted path-threshold quantile, documented required-average floor and nonnegative physical-strength support bound. Both sides meet the same minimum target; achieved probabilities and overshoot remain explicit and need not be equal. Individual deficiencies, trend nonconformances and their intersection remain separate events.",
        )));
        fields.push(("bounded_input", Json::str(
            "Per law: 1..=1024 positive-weight paths, 1..=128 chronological tests and at most 32768 path/test offsets. Oversized or incoherent laws refuse 111 with no partial probability. Canonical exact arithmetic is checked; no probability renormalization or distributional extrapolation occurs.",
        )));
        fields.push(("interpretation", Json::str(
            "ExactConditionalOnSuppliedLaw in Sim. Dependence diagnostics and variance-equivalent effective counts do not authenticate records or count independent calibration units. Optional common Cement response and nominal USD price yield signed assumed equivalents; empirical calibration, unlisted paths, actual savings and operational acceptance remain unestablished.",
        )));
    }
    Some(Json::obj(fields))
}

/// Fields that a document has only in some cases, all of a case's fields together: (when, fields).
fn conditional_fields(id: &str) -> &'static [(&'static str, &'static [&'static str])] {
    match id {
        "FMT-GYM-LOADS-OUT-1" => &[("--hours names a file", &["input_digest"]), ("--events yes", &["load_events"])],
        "FMT-GYM-PLAY-OUT-1" | "FMT-GYM-COMPARE-OUT-1" => {
            &[("--think-time half, yes or double", &["thinking"])]
        }
        "FMT-MIX-SOLVE-OUT-1" => &[
            ("the least cost is proved (solve_status VerifiedOptimal)", &["minimum_cost_usd", "certificate"]),
            (
                "the pivots ran out (solve_status FeasibleIncumbent)",
                &["incumbent_cost_usd", "budget_code", "lower_bound", "gap_usd"],
            ),
        ],
        "FMT-RAWMIX-SOLVE-IN-1" => {
            &[("set_kind is AdmittedFinite", &["members"]), ("set_kind is ConservativeOuter", &["outer_box"])]
        }
        "FMT-RAWMIX-SOLVE-OUT-1" => &[
            ("the least cost is proved", &["minimum_cost_usd", "about_usd", "certificate", "limitation"]),
            ("the least cost is proved for TestedMembers", &["members"]),
            ("the least cost is proved for a ConservativeOuter box", &["outer_box"]),
            (
                "the pivots ran out",
                &[
                    "solve_status", "budget_code", "verified_optimal", "incumbent_cost_usd", "dual_lower_bound_usd",
                    "gap_usd", "bound_basis",
                ],
            ),
        ],
        "FMT-DISPATCH-PLAN-IN-1" => &[
            ("schema is any of the *routes.v1 ones, which generate each load's trips", &["routes", "shifts"]),
            (
                "schema is ticketed-, load-qualified-, return-qualified- or driver-qualified-routes.v1",
                &["tickets"],
            ),
            (
                "schema is load-qualified-, return-qualified- or driver-qualified-routes.v1",
                &["route_segments", "load_evidence"],
            ),
            ("schema is return-qualified- or driver-qualified-routes.v1", &["returned_inventory"]),
            ("schema is driver-qualified-routes.v1", &["driver_clocks", "driver_assignments"]),
        ],
        "FMT-DISPATCH-PLAN-OUT-1" => &[
            ("the input gave routes and shifts", &["generation"]),
            ("the input gave tickets", &["ticket_qualification"]),
            ("the input gave load evidence", &["permission_to_release", "load_qualification"]),
            ("the input gave a returned inventory", &["return_qualification"]),
            ("the input gave driver clocks", &["driver_qualification", "driver_schedule"]),
        ],
        "FMT-DISPATCH-REPLAN-OUT-1" => &[(
            "the input's schema is fconc.dispatch.qualified-replan.v1",
            &["input_digest_scope", "permission_to_release", "replay_work", "initial_snapshot", "limitation"],
        )],
        "FMT-DISPATCH-ECONOMICS-OUT-1" => &[(
            "contract.partial_payments is nonempty; each keeps the original payment fields and explicit remaining_quanta",
            &["applied_partial_payments", "deferred_partial_payments"],
        )],
        _ => &[],
    }
}

fn dispatch_simulation_schema(id: &str, finite_fields: &[&str]) -> Option<Json> {
    let (finite_schema, route_schema, route_fields, ticketed_schema, ticketed_fields):
        (&str, &str, &[&str], &str, &[&str]) = match id {
        "FMT-DISPATCH-SIMULATE-IN-1" => (
            "fconc.dispatch.simulate.v1",
            "fconc.dispatch.simulate.routes.v1",
            &[
                "schema", "snapshot", "strategy", "until_us", "delays", "outages", "cancellations", "desk_ranks",
                "max_events", "max_work",
            ],
            "fconc.dispatch.simulate.ticketed.v1",
            &["schema", "simulation", "tickets"],
        ),
        "FMT-DISPATCH-SIMULATE-OUT-1" => (
            "fconc.dispatch.simulation-report.v1",
            "fconc.dispatch.simulate.routes.report.v1",
            &[
                "schema", "scope", "conduct_scope", "permission_to_release", "execution_model", "input_digest",
                "result_digest", "result_digest_domain", "planning", "execution_policy", "as_of_us", "until_us",
                "stopped_at_us", "stop", "budget_limited", "work", "volume_balance", "loads", "events", "supplied",
            ],
            "fconc.dispatch.simulate.ticketed.report.v1",
            &[
                "schema", "scope", "conduct_scope", "permission_to_release", "execution_model", "input_digest",
                "result_digest", "result_digest_domain", "planning", "execution_policy", "as_of_us", "until_us",
                "stopped_at_us", "stop", "budget_limited", "work", "volume_balance", "loads", "events",
                "ticket_assessment", "release_prediction", "ticket_contracts", "ticket_checks", "supplied",
            ],
        ),
        _ => return None,
    };
    let variant = |schema: &str, fields: &[&str]| {
        Json::obj(vec![
            ("schema", Json::str(schema)),
            ("fields", Json::Arr(fields.iter().map(|field| Json::str(field)).collect())),
        ])
    };
    let (load_schema, load_fields): (&str, &[&str]) = match id {
        "FMT-DISPATCH-SIMULATE-IN-1" => (
            "fconc.dispatch.simulate.load-qualified.v1",
            &["schema", "simulation", "route_segments", "load_evidence"],
        ),
        "FMT-DISPATCH-SIMULATE-OUT-1" => (
            "fconc.dispatch.simulate.load-qualified.report.v1",
            &[
                "schema", "scope", "conduct_scope", "permission_to_release", "execution_model", "input_digest",
                "result_digest", "result_digest_domain", "planning", "execution_policy", "as_of_us", "until_us",
                "stopped_at_us", "stop", "budget_limited", "work", "volume_balance", "loads", "events",
                "ticket_assessment", "release_prediction", "ticket_contracts", "ticket_checks", "load_prediction",
                "load_audit_digest_scope", "route_segments", "load_evidence", "load_checks", "supplied", "limitation",
            ],
        ),
        _ => return None,
    };
    let (driver_schema, driver_fields): (&str, &[&str]) = match id {
        "FMT-DISPATCH-SIMULATE-IN-1" => (
            "fconc.dispatch.simulate.driver-qualified.v1",
            &["schema", "simulation", "driver_clocks", "driver_assignments"],
        ),
        "FMT-DISPATCH-SIMULATE-OUT-1" => (
            "fconc.dispatch.simulate.driver-qualified.report.v1",
            &[
                "schema", "scope", "conduct_scope", "permission_to_release", "execution_model", "input_digest",
                "result_digest", "result_digest_domain", "planning", "execution_policy", "as_of_us", "until_us",
                "stopped_at_us", "stop", "budget_limited", "work", "volume_balance", "loads", "events",
                "ticket_assessment", "release_prediction", "ticket_contracts", "ticket_checks", "load_prediction",
                "load_audit_digest_scope", "route_segments", "load_evidence", "load_checks",
                "driver_execution_model", "driver_prediction", "driver_audit_digest_scope",
                "driver_clocks", "driver_assignments", "driver_checks", "driver_states", "supplied", "limitation",
            ],
        ),
        _ => return None,
    };
    Some(Json::Arr(vec![
        variant(finite_schema, finite_fields),
        variant(route_schema, route_fields),
        variant(ticketed_schema, ticketed_fields),
        variant(load_schema, load_fields),
        variant(driver_schema, driver_fields),
    ]))
}
