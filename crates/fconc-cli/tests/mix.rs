//! Exact concrete proportions, independent recipe checks, and hostile saved-result boundaries.
use fconc_core::gaterec::json::Json;
use fconc_core::units::Rational as R;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

const INPUT: &str = include_str!("../../../fixtures/mix/absolute_volume.json");
const RECIPE: &str = include_str!("../../../fixtures/mix/recipe.json");

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mix").join(name)
}

fn temp(name: &str, raw: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("mix-{name}.json"));
    std::fs::write(&path, raw).unwrap();
    path
}

fn save(name: &str, value: &Json) -> PathBuf {
    temp(name, &value.encode())
}

fn invoke(verb: &str, input: &Path, recipe: Option<&Path>) -> (Json, i32) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_fconc"));
    command.args(["mix", verb, "--input"]).arg(input);
    if let Some(recipe) = recipe {
        command.arg("--recipe").arg(recipe);
    }
    let output = command.output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(&raw).unwrap();
    let value = Json::parse(&raw).unwrap();
    let exit = output.status.code().expect("command exited normally");
    assert_eq!(value.get("exit"), Some(&Json::Int(i128::from(exit))), "{raw}");
    assert_ne!(exit, 1, "{raw}");
    (value, exit)
}

fn run(verb: &str, input: &Path, recipe: Option<&Path>, expected: i32) -> Json {
    let (value, exit) = invoke(verb, input, recipe);
    assert_eq!(exit, expected, "{}", value.encode());
    value
}

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key} in {}", value.encode()))
}

fn field_mut<'a>(value: &'a mut Json, key: &str) -> &'a mut Json {
    let Json::Obj(fields) = value else { panic!("expected object for {key}") };
    &mut fields.iter_mut().find(|(name, _)| name.as_str() == key).expect("known field").1
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(items) = value else { panic!("expected array: {}", value.encode()) };
    items
}

fn items_mut(value: &mut Json) -> &mut Vec<Json> {
    let Json::Arr(items) = value else { panic!("expected array") };
    items
}

fn exact(numerator: i128, denominator: i128) -> Json {
    Json::obj(vec![
        ("numerator", Json::Str(numerator.to_string())),
        ("denominator", Json::Str(denominator.to_string())),
    ])
}

fn quantity(value: &Json) -> R {
    let Json::Str(n) = field(value, "numerator") else { panic!("exact numerator") };
    let Json::Str(d) = field(value, "denominator") else { panic!("exact denominator") };
    R::new(n.parse().unwrap(), d.parse().unwrap()).unwrap()
}

fn exact_value(value: R) -> Json {
    exact(value.num(), value.den())
}

fn assert_quantity(value: &Json, key: &str, numerator: i128, denominator: i128) {
    assert_eq!(field(value, key), &exact(numerator, denominator), "{key}");
}

fn assert_refusal(value: &Json, code: u16) {
    assert!(field(value, "refusal").encode().contains(&format!("FCONC-REF-{code}")), "{}", value.encode());
}

fn reject_saved(input: &Path, original: &Json, name: &str, change: impl FnOnce(&mut Json)) {
    let mut altered = original.clone();
    change(field_mut(&mut altered, "data"));
    let path = save(name, &altered);
    assert_refusal(&run("check", input, Some(&path), 8), 453);
}

fn reverse_object_fields(value: &mut Json) {
    match value {
        Json::Obj(fields) => {
            for (_, item) in fields.iter_mut() {
                reverse_object_fields(item);
            }
            fields.reverse();
        }
        Json::Arr(items) => {
            for item in items {
                reverse_object_fields(item);
            }
        }
        _ => {}
    }
}

#[test]
fn exact_optimum_reconciles_source_masses_water_volume_cost_and_independent_proof() {
    let input = fixture("absolute_volume.json");
    let solved = run("solve", &input, None, 0);
    assert_eq!(field(&solved, "status"), &Json::str("ok"));
    assert_eq!(field(&solved, "refusal"), &Json::Null);
    assert_eq!(field(field(&solved, "world"), "kind"), &Json::str("Sim"));
    let epistemic = field(&solved, "epistemic");
    assert_eq!(field(epistemic, "decision_grade"), &Json::Bool(false));
    let Json::Obj(flags) = field(epistemic, "no_claim") else { panic!("claim limits") };
    assert_eq!(flags.len(), 8);
    assert!(flags.iter().all(|(_, value)| value == &Json::Bool(false)));

    let data = field(&solved, "data");
    assert_eq!(field(data, "scope"), &Json::str("Sim"));
    assert_eq!(field(data, "water_model"), &Json::str("FullDeficitAbsorption"));
    assert_eq!(field(data, "nominal_usd_year"), &Json::str("2026"));
    assert_eq!(field(data, "solve_status"), &Json::str("VerifiedOptimal"));
    assert_eq!(field(data, "verified_optimal"), &Json::Bool(true));
    assert_quantity(data, "minimum_cost_usd", 11307, 250);
    let batch = field(data, "batch");
    for (key, n, d) in [
        ("metered_water_kg", 114, 1),
        ("dosage_water_kg", 150, 1),
        ("total_water_kg", 186, 1),
        ("cementitious_kg", 300, 1),
        ("water_cementitious_ratio", 1, 2),
        ("scm_fraction", 1, 2),
        ("batched_mass_kg", 2286, 1),
        ("volume_m3", 1, 1),
        ("cost_usd", 11307, 250),
    ] {
        assert_quantity(batch, key, n, d);
    }
    let draws = items(field(batch, "draws"));
    assert_eq!(draws.len(), 3);
    let scenario = Json::parse(INPUT).unwrap();
    for ((draw, material), dry) in draws.iter().zip(items(field(&scenario, "materials"))).zip([150, 150, 1800]) {
        assert_eq!(field(draw, "material"), field(material, "id"));
        assert_eq!(field(draw, "source"), field(material, "source"));
        assert_eq!(field(draw, "density_basis"), field(material, "density_basis"));
        assert_quantity(draw, "dry_kg", dry, 1);
    }
    assert_eq!(field(&draws[0], "mass_basis"), &Json::str("DryPowder"));
    assert_eq!(field(&draws[0], "ssd_kg"), &Json::Null);
    assert_eq!(field(&draws[2], "mass_basis"), &Json::str("OvenDry"));
    assert_quantity(&draws[2], "batched_kg", 1872, 1);
    assert_quantity(&draws[2], "ssd_kg", 1836, 1);
    assert_quantity(&draws[2], "free_water_kg", 36, 1);
    assert_quantity(&draws[2], "absolute_volume_m3", 18, 25);
    let certificate = field(data, "certificate");
    assert_eq!(field(certificate, "dual_lower_bound_usd"), field(data, "minimum_cost_usd"));
    assert_quantity(certificate, "gap_usd", 0, 1);
    assert!(!items(field(certificate, "row_multipliers")).is_empty());

    let saved = save("optimal-result", &solved);
    let checked = run("check", &input, Some(&saved), 0);
    let audit = field(&checked, "data");
    assert_eq!(field(audit, "feasible"), &Json::Bool(true));
    assert_eq!(field(audit, "verified_optimal"), &Json::Bool(true));
    assert_eq!(field(audit, "batch"), batch);
    assert_quantity(audit, "verified_lower_bound_usd", 11307, 250);
    assert_quantity(audit, "gap_usd", 0, 1);
    let constraints = items(field(audit, "constraints"));
    assert_eq!(constraints.len(), 17);
    assert!(constraints.iter().all(|row| field(row, "satisfied") == &Json::Bool(true)));
}

#[test]
fn dry_ssd_and_wet_aggregate_reconcile_and_a_tighter_water_ratio_increases_binder() {
    for (moisture, metered, batched, free) in [("0", 186, 1800, -36), ("0.02", 150, 1836, 0), ("0.04", 114, 1872, 36)] {
        let mut scenario = Json::parse(INPUT).unwrap();
        let stone = &mut items_mut(field_mut(&mut scenario, "materials"))[2];
        *field_mut(stone, "moisture") = Json::str(moisture);
        let input = save(&format!("moisture-{moisture}"), &scenario);
        let result = run("solve", &input, None, 0);
        let batch = field(field(&result, "data"), "batch");
        assert_quantity(batch, "metered_water_kg", metered, 1);
        assert_quantity(batch, "dosage_water_kg", 150, 1);
        assert_quantity(batch, "total_water_kg", 186, 1);
        assert_quantity(batch, "batched_mass_kg", 2286, 1);
        assert_quantity(batch, "volume_m3", 1, 1);
        let stone = &items(field(batch, "draws"))[2];
        assert_quantity(stone, "dry_kg", 1800, 1);
        assert_quantity(stone, "ssd_kg", 1836, 1);
        assert_quantity(stone, "batched_kg", batched, 1);
        assert_quantity(stone, "free_water_kg", free, 1);
    }
    let mut scenario = Json::parse(INPUT).unwrap();
    *field_mut(&mut scenario, "max_water_cementitious_ratio") = Json::str("0.4");
    let input = save("tighter-water-ratio", &scenario);
    let result = run("solve", &input, None, 0);
    let batch = field(field(&result, "data"), "batch");
    assert_quantity(batch, "cementitious_kg", 375, 1);
    assert_quantity(batch, "water_cementitious_ratio", 2, 5);
}

#[test]
fn plain_recipes_are_checked_by_material_identity_with_signed_slacks_and_no_optimality_claim() {
    let mut scenario = Json::parse(INPUT).unwrap();
    *field_mut(&mut scenario, "max_pivots") = Json::str("0");
    let input = save("audit-without-optimization", &scenario);
    let mut recipe = Json::parse(RECIPE).unwrap();
    let submitted = save("plain-recipe", &recipe);
    let report = run("check", &input, Some(&submitted), 0);
    let data = field(&report, "data");
    assert_eq!(field(data, "feasible"), &Json::Bool(true));
    assert_eq!(field(data, "verified_optimal"), &Json::Bool(false));
    assert_eq!(field(data, "verified_lower_bound_usd"), &Json::Null);
    assert_eq!(field(data, "gap_usd"), &Json::Null);
    assert_quantity(data, "candidate_cost_usd", 11307, 250);

    items_mut(field_mut(&mut recipe, "draws")).rotate_left(1);
    let submitted = save("permuted-recipe", &recipe);
    let permuted = run("check", &input, Some(&submitted), 0);
    assert_eq!(field(field(&permuted, "data"), "batch"), field(data, "batch"));

    *field_mut(&mut recipe, "metered_water_kg") = Json::str("115");
    let submitted = save("excess-dosage-recipe", &recipe);
    let invalid = run("check", &input, Some(&submitted), 0);
    let data = field(&invalid, "data");
    assert_eq!(field(data, "feasible"), &Json::Bool(false));
    assert_eq!(field(data, "batch"), &Json::Null);
    let failed: Vec<_> =
        items(field(data, "constraints")).iter().filter(|row| field(row, "satisfied") == &Json::Bool(false)).collect();
    assert_eq!(failed.len(), 1);
    assert_eq!(field(failed[0], "row"), &Json::str("dosage_water.upper"));
    assert_quantity(failed[0], "slack", -1, 1);

    *field_mut(&mut recipe, "metered_water_kg") = Json::str("-1");
    let submitted = save("negative-metered-recipe", &recipe);
    let invalid = run("check", &input, Some(&submitted), 0);
    let data = field(&invalid, "data");
    assert_eq!(field(data, "feasible"), &Json::Bool(false));
    let water = items(field(data, "constraints"))
        .iter()
        .find(|row| field(row, "row") == &Json::str("metered_water.nonnegative"))
        .unwrap();
    assert_eq!(field(water, "satisfied"), &Json::Bool(false));
    assert_quantity(water, "slack", -1, 1);
}

/// 151 kg of cement, 150 of SCM, 1,790 of dry stone and 115 of water: 0.716 m3 of stone, 0.05033 of cement, 0.06 of
/// SCM and 0.1508 of water (115 and 2% of the stone) are 0.97713 m3 without air and 0.99707 m3 with 2% of it.
#[test]
fn a_rounded_recipe_is_told_what_it_makes() {
    let input = fixture("absolute_volume.json");
    let recipe = |id: &str, kg: [&str; 4]| {
        let mut recipe = Json::parse(RECIPE).unwrap();
        for (draw, kg) in items_mut(field_mut(&mut recipe, "draws")).iter_mut().zip(&kg[..3]) {
            *field_mut(draw, "dry_kg") = Json::str(kg);
        }
        *field_mut(&mut recipe, "metered_water_kg") = Json::str(kg[3]);
        let saved = save(id, &recipe);
        field(&run("check", &input, Some(&saved), 0), "data").clone()
    };
    let told = |data: &Json, want: [&str; 8], meets: bool| {
        let made = field(data, "as_batched");
        let names = [
            "volume_m3",
            "yield_percent",
            "dosage_water_kg",
            "dosage_water_off_kg",
            "cementitious_kg",
            "water_cementitious_ratio",
            "scm_fraction",
            "batched_mass_kg",
        ];
        for (name, want) in names.into_iter().zip(want) {
            assert_eq!(field(made, name), &Json::str(want), "{name}");
        }
        assert_eq!(field(made, "meets_other_limits"), &Json::Bool(meets));
    };
    let exact = recipe("as-asked", ["150", "150", "1800", "114"]);
    assert_eq!(field(&exact, "feasible"), &Json::Bool(true));
    told(&exact, ["1.0000", "100.00", "150.00", "0.00", "300.00", "0.500", "0.500", "2286.0"], true);
    // More water than half the cementitious mass: 150.8 against 150.5.
    let wet = recipe("rounded-wet", ["151", "150", "1790", "115"]);
    assert_eq!(field(&wet, "feasible"), &Json::Bool(false));
    told(&wet, ["0.9971", "99.71", "150.80", "0.80", "301.00", "0.501", "0.498", "2277.6"], false);
    let dry = recipe("rounded-dry", ["151", "150", "1801", "113"]);
    assert_eq!(field(&dry, "feasible"), &Json::Bool(false));
    told(&dry, ["0.9997", "99.97", "149.02", "-0.98", "301.00", "0.495", "0.498", "2287.0"], true);
}

#[test]
fn stock_infeasibility_has_a_named_certificate_and_zero_budget_never_fabricates_a_batch() {
    let mut scenario = Json::parse(INPUT).unwrap();
    for material in &mut items_mut(field_mut(&mut scenario, "materials"))[..2] {
        *field_mut(material, "available_dry_kg") = Json::str("100");
    }
    let input = save("infeasible-stocks", &scenario);
    let refused = run("solve", &input, None, 3);
    assert_refusal(&refused, 454);
    let proof = field(&refused, "refusal").encode();
    assert!(proof.contains(".stock"), "{proof}");
    assert!(proof.contains("cementitious.minimum") || proof.contains("water_cementitious.maximum"), "{proof}");
    assert!(field(&refused, "data").get("batch").is_none());

    let mut scenario = Json::parse(INPUT).unwrap();
    *field_mut(&mut scenario, "max_pivots") = Json::str("0");
    let input = save("zero-pivot-budget", &scenario);
    let refused = run("solve", &input, None, 4);
    assert_refusal(&refused, 451);
    assert!(field(&refused, "data").get("batch").is_none());
    assert!(field(&refused, "data").get("minimum_cost_usd").is_none());
}

#[test]
fn budget_incumbents_keep_independently_checked_bounds_without_claiming_an_optimum() {
    let mut scenario = Json::parse(INPUT).unwrap();
    let mut found = None;
    for pivots in 1..=128 {
        *field_mut(&mut scenario, "max_pivots") = Json::Str(pivots.to_string());
        let input = save("budget-incumbent-input", &scenario);
        let (report, exit) = invoke("solve", &input, None);
        if exit == 4 && field(&report, "refusal") == &Json::Null {
            found = Some((input, report));
            break;
        }
        if exit == 0 {
            break;
        }
        assert_eq!(exit, 4, "{}", report.encode());
        assert_refusal(&report, 451);
    }
    let (input, result) = found.expect("the mix fixture must expose a verified feasible budget interruption");
    assert_eq!(field(&result, "status"), &Json::str("degraded"));
    let data = field(&result, "data");
    assert_eq!(field(data, "solve_status"), &Json::str("FeasibleIncumbent"));
    assert_eq!(field(data, "budget_code"), &Json::str("FCONC-REF-451"));
    assert_eq!(field(data, "verified_optimal"), &Json::Bool(false));
    assert!(data.get("minimum_cost_usd").is_none());
    assert!(data.get("certificate").is_none());
    let cost = quantity(field(data, "incumbent_cost_usd"));
    assert_eq!(field(data, "incumbent_cost_usd"), field(field(data, "batch"), "cost_usd"));
    let lower = field(data, "lower_bound");
    let bound = quantity(field(lower, "value_usd"));
    assert!(bound <= cost);
    assert_eq!(quantity(field(data, "gap_usd")), cost.checked_sub(bound).unwrap());

    let saved = save("budget-incumbent-result", &result);
    let checked = run("check", &input, Some(&saved), 0);
    let audit = field(&checked, "data");
    assert_eq!(field(audit, "feasible"), &Json::Bool(true));
    assert_eq!(field(audit, "verified_optimal"), &Json::Bool(false));
    assert_eq!(field(audit, "verified_lower_bound_usd"), field(lower, "value_usd"));
    assert_eq!(field(audit, "gap_usd"), field(data, "gap_usd"));
    assert_eq!(field(audit, "batch"), field(data, "batch"));

    reject_saved(&input, &result, "budget-false-optimum", |data| {
        *field_mut(data, "verified_optimal") = Json::Bool(true);
    });
    reject_saved(&input, &result, "budget-above-incumbent", |data| {
        *field_mut(field_mut(data, "lower_bound"), "value_usd") = exact_value(cost.checked_add(R::ONE).unwrap());
    });
    reject_saved(&input, &result, "budget-negative-gap", |data| {
        *field_mut(data, "gap_usd") = exact(-1, 1);
    });
    reject_saved(&input, &result, "budget-wrong-code", |data| {
        *field_mut(data, "budget_code") = Json::str("FCONC-REF-454");
    });
    reject_saved(&input, &result, "budget-wrong-reason", |data| {
        *field_mut(data, "degraded_reason") = Json::str("Optimality established.");
    });

    let mut unbounded_claim = result.clone();
    let data = field_mut(&mut unbounded_claim, "data");
    *field_mut(data, "lower_bound") = Json::Null;
    *field_mut(data, "gap_usd") = Json::Null;
    let saved = save("budget-without-lower-bound", &unbounded_claim);
    let checked = run("check", &input, Some(&saved), 0);
    let data = field(&checked, "data");
    assert_eq!(field(data, "feasible"), &Json::Bool(true));
    assert_eq!(field(data, "verified_optimal"), &Json::Bool(false));
    assert_eq!(field(data, "verified_lower_bound_usd"), &Json::Null);
    assert_eq!(field(data, "gap_usd"), &Json::Null);
    reject_saved(&input, &unbounded_claim, "budget-gap-without-bound", |data| {
        *field_mut(data, "gap_usd") = exact(0, 1);
    });
}

#[test]
fn saved_optimal_results_reject_forged_physics_metadata_costs_and_dual_proofs() {
    let input = fixture("absolute_volume.json");
    let solved = run("solve", &input, None, 0);
    reject_saved(&input, &solved, "forged-cost", |data| {
        *field_mut(data, "minimum_cost_usd") = exact(1, 1);
    });
    reject_saved(&input, &solved, "forged-total-water", |data| {
        *field_mut(field_mut(data, "batch"), "total_water_kg") = exact(185, 1);
    });
    reject_saved(&input, &solved, "forged-metered-water", |data| {
        *field_mut(field_mut(data, "batch"), "metered_water_kg") = exact(115, 1);
    });
    reject_saved(&input, &solved, "forged-air-limit", |data| {
        *field_mut(field_mut(data, "limits"), "air_fraction") = exact(0, 1);
    });
    reject_saved(&input, &solved, "forged-empty-proof", |data| {
        *field_mut(field_mut(data, "certificate"), "row_multipliers") = Json::Arr(vec![]);
    });
    reject_saved(&input, &solved, "forged-optimal-flag", |data| {
        *field_mut(data, "verified_optimal") = Json::Bool(false);
    });
    reject_saved(&input, &solved, "forged-price-year", |data| {
        *field_mut(data, "nominal_usd_year") = Json::str("2027");
    });
    reject_saved(&input, &solved, "forged-scope", |data| {
        *field_mut(data, "scope") = Json::str("Real");
    });
    reject_saved(&input, &solved, "forged-source", |data| {
        let draws = items_mut(field_mut(field_mut(data, "batch"), "draws"));
        *field_mut(&mut draws[0], "source") = Json::str("another/source");
    });
    reject_saved(&input, &solved, "forged-duplicate-proof-row", |data| {
        let multipliers = items_mut(field_mut(field_mut(data, "certificate"), "row_multipliers"));
        multipliers.push(multipliers[0].clone());
    });
    reject_saved(&input, &solved, "forged-negative-multiplier", |data| {
        let multipliers = items_mut(field_mut(field_mut(data, "certificate"), "row_multipliers"));
        *field_mut(&mut multipliers[0], "multiplier") = exact(-1, 1);
    });

    // Key order inside `data` carries no meaning, so a reordered result still verifies.
    let mut reordered = solved.clone();
    reverse_object_fields(field_mut(&mut reordered, "data"));
    let saved = save("reordered-saved-objects", &reordered);
    let report = run("check", &input, Some(&saved), 0);
    assert_eq!(field(field(&report, "data"), "verified_optimal"), &Json::Bool(true));

    // The envelope's own keys have one order (FMT-ENV-1), so reordering those is refused.
    let mut envelope = solved.clone();
    let Json::Obj(fields) = &mut envelope else { panic!("expected an envelope object") };
    fields.reverse();
    let saved = save("reordered-envelope", &envelope);
    let refused = run("check", &input, Some(&saved), 8);
    assert!(refused.encode().contains("is out of wire order"), "{}", refused.encode());
}

#[test]
fn malformed_exact_values_unknown_fields_and_ambiguous_materials_are_refused() {
    let canonical = Json::parse(INPUT).unwrap().encode();
    for (case, replacement) in [
        ("json-float", r#""volume_m3":1.0"#),
        ("json-exponent", r#""volume_m3":1e0"#),
        ("json-integer", r#""volume_m3":1"#),
        ("unreduced", r#""volume_m3":{"numerator":"2","denominator":"2"}"#),
    ] {
        let invalid = canonical.replace(r#""volume_m3":"1""#, replacement);
        assert_ne!(invalid, canonical);
        let input = temp(case, &invalid);
        assert_refusal(&run("solve", &input, None, 3), 175);
    }
    let duplicate = format!("{},\"volume_m3\":\"1\"}}", &canonical[..canonical.len() - 1]);
    let input = temp("duplicate-scenario-key", &duplicate);
    assert_refusal(&run("solve", &input, None, 3), 175);

    let mut unknown = Json::parse(INPUT).unwrap();
    let Json::Obj(fields) = &mut unknown else { panic!("scenario") };
    fields.push(("unknown".into(), Json::Bool(true)));
    let input = save("unknown-scenario-field", &unknown);
    assert_eq!(field(&run("solve", &input, None, 2), "refusal"), &Json::Null);

    for (case, index, basis) in [("aggregate-density-basis", 2, "DryParticle"), ("powder-density-basis", 0, "SSD")] {
        let mut scenario = Json::parse(INPUT).unwrap();
        let material = &mut items_mut(field_mut(&mut scenario, "materials"))[index];
        *field_mut(material, "density_basis") = Json::str(basis);
        let input = save(case, &scenario);
        assert_refusal(&run("solve", &input, None, 3), 455);
    }
    let mut scenario = Json::parse(INPUT).unwrap();
    *field_mut(&mut scenario, "water_model") = Json::str("IgnoreAbsorption");
    let input = save("unsupported-water-model", &scenario);
    assert_refusal(&run("solve", &input, None, 3), 455);

    let mut scenario = Json::parse(INPUT).unwrap();
    let materials = items_mut(field_mut(&mut scenario, "materials"));
    materials.push(materials[0].clone());
    let input = save("duplicate-material-source", &scenario);
    assert_refusal(&run("solve", &input, None, 3), 455);

    let mut scenario = Json::parse(INPUT).unwrap();
    *field_mut(&mut scenario, "nominal_usd_year") = Json::Int(2026);
    let input = save("numeric-price-year", &scenario);
    assert_refusal(&run("solve", &input, None, 3), 175);

    let input = fixture("absolute_volume.json");
    for case in ["duplicate", "unknown", "missing"] {
        let mut recipe = Json::parse(RECIPE).unwrap();
        let draws = items_mut(field_mut(&mut recipe, "draws"));
        match case {
            "duplicate" => {
                let duplicate = field(&draws[1], "material").clone();
                *field_mut(&mut draws[0], "material") = duplicate;
            }
            "unknown" => *field_mut(&mut draws[0], "material") = Json::str("missing-material"),
            "missing" => {
                draws.pop();
            }
            _ => unreachable!(),
        }
        let recipe = save(&format!("ambiguous-recipe-{case}"), &recipe);
        assert_eq!(field(&run("check", &input, Some(&recipe), 2), "refusal"), &Json::Null);
    }
}

#[test]
fn same_path_input_and_recipe_changes_are_bound_and_old_saved_results_cannot_be_reused() {
    let body = Json::parse(INPUT).unwrap().encode();
    let input = temp("anchored-scenario", &body);
    let recipe_body = Json::parse(RECIPE).unwrap().encode();
    let recipe = temp("anchored-recipe", &recipe_body);
    let original = run("solve", &input, None, 0);
    assert_eq!(run("solve", &input, None, 0), original);
    let saved = save("anchored-saved-result", &original);
    std::fs::write(&input, format!("{body}\n")).unwrap();
    let changed = run("solve", &input, None, 0);
    assert_eq!(field(field(&original, "data"), "batch"), field(field(&changed, "data"), "batch"));
    assert_ne!(field(field(&original, "data"), "input_digest"), field(field(&changed, "data"), "input_digest"));
    assert_ne!(field(field(&original, "anchor"), "data_hash"), field(field(&changed, "anchor"), "data_hash"));
    assert_refusal(&run("check", &input, Some(&saved), 8), 453);

    let before = run("check", &input, Some(&recipe), 0);
    std::fs::write(&recipe, format!("{recipe_body}\n")).unwrap();
    let after = run("check", &input, Some(&recipe), 0);
    assert_eq!(field(field(&before, "data"), "batch"), field(field(&after, "data"), "batch"));
    assert_ne!(field(field(&before, "data"), "recipe_digest"), field(field(&after, "data"), "recipe_digest"));
    assert_ne!(field(field(&before, "anchor"), "data_hash"), field(field(&after, "anchor"), "data_hash"));
}
