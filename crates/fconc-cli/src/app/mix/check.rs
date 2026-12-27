//! Verify the original mix constraints and cost proof without rerunning the optimizer.
use super::{
    BUDGET_REASON, Certificate, CliError, DualBound, Json, JsonDocument, Kind, Mix, Program, R, RefusalCode,
    VerbOutput, array, checked_bound, exact, output, parse, qty, rejected, s, text,
};
use fconc_core::units::UnitError;
use fconc_core::units::rational::{Resolution, quantize_half_even};
use fconc_core::wide_lp;
use std::collections::BTreeMap;

fn load_file(path: &str) -> Result<s::ScenarioInput, CliError> {
    s::load(&["--input".into(), path.into()])
}

// Object member order is not a semantic field. Arrays (including canonical material order) are ordered.
fn equal(a: &Json, b: &Json) -> bool {
    match (a, b) {
        (Json::Obj(left), Json::Obj(right)) => {
            left.len() == right.len()
                && left.iter().all(|(key, value)| b.get(key).is_some_and(|other| equal(value, other)))
        }
        (Json::Arr(left), Json::Arr(right)) => {
            left.len() == right.len() && left.iter().zip(right).all(|(value, other)| equal(value, other))
        }
        _ => a == b,
    }
}

fn point(mix: &Mix, data: &Json, saved: bool) -> Result<Vec<R>, CliError> {
    let mut draws = BTreeMap::new();
    for draw in array(data, "draws")? {
        if !saved {
            s::object(draw, "recipe draw", &["material", "dry_kg"])?;
        }
        if draws.insert(text(draw, "material")?, qty(draw, "dry_kg")?).is_some() {
            return Err(CliError::usage("duplicate material in recipe draws"));
        }
    }
    if draws.len() != mix.materials.len() {
        return Err(CliError::usage("provide exactly one dry draw for every scenario material"));
    }
    let mut result =
        mix.materials
            .iter()
            .map(|material| {
                draws.get(material.id.as_str()).copied().ok_or_else(|| {
                    CliError::usage(format!("recipe has no draw for scenario material {:?}", material.id))
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
    result.push(qty(data, "metered_water_kg")?);
    Ok(result)
}

fn multipliers(names: &[String], proof: &Json) -> Result<Vec<R>, CliError> {
    let positions: BTreeMap<_, _> = names.iter().enumerate().map(|(i, name)| (name.as_str(), i)).collect();
    let mut weights = vec![R::ZERO; names.len()];
    let mut seen = vec![false; names.len()];
    for row in array(proof, "row_multipliers")? {
        s::object(row, "certificate multiplier", &["row", "multiplier"])?;
        let i = *positions.get(text(row, "row")?).ok_or_else(|| rejected("unknown mix certificate row"))?;
        if seen[i] {
            return Err(rejected("duplicate mix certificate row"));
        }
        seen[i] = true;
        weights[i] = qty(row, "multiplier")?;
    }
    Ok(weights)
}

struct Saved {
    point: Vec<R>,
    optimal: bool,
    lower: Option<R>,
}

fn verify_saved(
    value: &Json,
    mix: &Mix,
    program: &Program,
    names: &[String],
    digest: &str,
    year: u16,
) -> Result<Saved, CliError> {
    let envelope = fconc_wire::decode::decode_envelope(&value.encode()).map_err(|error| CliError {
        exit: error.exit,
        code: error.refusal,
        also: Vec::new(),
        what: error.detail,
    })?;
    if envelope.verb != "mix solve"
        || !matches!(envelope.status.as_str(), "ok" | "degraded")
        || envelope.world_kind != "Sim"
    {
        return Err(rejected("expected a successful or degraded Sim mix solve envelope"));
    }
    let data = s::required(&envelope.raw, "data")?;
    let common = output::common(mix, digest, year);
    for (key, expected) in &common {
        if !data.get(key).is_some_and(|actual| equal(actual, expected)) {
            return Err(rejected(format!("saved result {key} differs from the original scenario or supported scope")));
        }
    }
    let mut allowed: Vec<_> = common.iter().map(|(key, _)| *key).collect();
    allowed.extend(["batch", "solve_status", "verified_optimal"]);
    if envelope.status == "ok" {
        allowed.extend(["minimum_cost_usd", "certificate"]);
    } else {
        allowed.extend(["incumbent_cost_usd", "budget_code", "lower_bound", "gap_usd", "degraded_reason"]);
    }
    s::object(data, "saved mix result", &allowed)?;
    let batch = s::required(data, "batch")?;
    let point = point(mix, batch, true)?;
    let reconstructed = mix.batch(&point)?;
    if !equal(batch, &output::batch(mix, &reconstructed)) {
        return Err(rejected("saved physical masses, water, source properties or cost differ from the original mix"));
    }
    let (optimal, lower) = if envelope.status == "ok" {
        if text(data, "solve_status")? != "VerifiedOptimal" || data.get("verified_optimal") != Some(&Json::Bool(true)) {
            return Err(rejected("completed solve has inconsistent optimality status"));
        }
        let cost = qty(data, "minimum_cost_usd")?;
        let proof = s::required(data, "certificate")?;
        s::object(proof, "optimality certificate", &["dual_lower_bound_usd", "gap_usd", "row_multipliers"])?;
        if cost != reconstructed.cost_usd
            || qty(proof, "dual_lower_bound_usd")? != cost
            || qty(proof, "gap_usd")? != R::ZERO
        {
            return Err(rejected("saved optimum, lower bound or zero gap disagrees with the recomputed cost"));
        }
        let proof = Certificate::Optimal { point: point.clone(), weights: multipliers(names, proof)?, cost };
        wide_lp::verify(program, &proof)?;
        (true, Some(cost))
    } else {
        if text(data, "solve_status")? != "FeasibleIncumbent"
            || text(data, "budget_code")? != RefusalCode::SolveBudgetExhausted.to_string()
            || text(data, "degraded_reason")? != BUDGET_REASON
            || data.get("verified_optimal") != Some(&Json::Bool(false))
            || qty(data, "incumbent_cost_usd")? != reconstructed.cost_usd
        {
            return Err(rejected("interrupted solve has inconsistent budget, cost or optimality claims"));
        }
        let lower = s::required(data, "lower_bound")?;
        let gap = s::required(data, "gap_usd")?;
        if lower == &Json::Null {
            if gap != &Json::Null {
                return Err(rejected("an unknown lower bound cannot support a reported optimality gap"));
            }
            (false, None)
        } else {
            s::object(lower, "lower-bound proof", &["value_usd", "row_multipliers"])?;
            let bound = checked_bound(
                program,
                DualBound { value: qty(lower, "value_usd")?, weights: multipliers(names, lower)? },
            )?;
            if bound.value > reconstructed.cost_usd
                || s::rational(gap, "gap_usd")? != reconstructed.cost_usd.checked_sub(bound.value)?
            {
                return Err(rejected("saved gap does not match the independently verified lower bound and cost"));
            }
            (false, Some(bound.value))
        }
    };
    Ok(Saved { point, optimal, lower })
}

/// The value to so many decimals, a half to the even digit.
pub(in crate::app) fn rounded(value: R, places: usize) -> Result<Json, UnitError> {
    let scale = R::integer((0..places).fold(1, |all, _| all * 10));
    let units = quantize_half_even(value.checked_mul(scale)?, Resolution { quantum: 1 })?.output;
    let digits = format!("{:0>1$}", units.unsigned_abs(), places + 1);
    let (whole, part) = digits.split_at(digits.len() - places);
    Ok(Json::Str(format!("{}{whole}.{part}", if units < 0 { "-" } else { "" })))
}

/// What the recipe makes by itself. Rounded kilograms never fill the volume or hold the water exactly, so those two are
/// told and not judged; the other limits are judged with the water that is really there.
fn as_batched(mix: &Mix, point: &[R], others: bool) -> Result<Json, UnitError> {
    let mut water = point[mix.materials.len()];
    let (mut mass, mut solids, mut binder, mut scm) = (water, R::ZERO, R::ZERO, R::ZERO);
    for (material, &dry) in mix.materials.iter().zip(point) {
        let mut own = dry;
        match material.kind {
            Kind::Aggregate { moisture, absorption } => {
                water = water.checked_add(dry.checked_mul(moisture.checked_sub(absorption)?)?)?;
                mass = mass.checked_add(dry.checked_mul(moisture)?)?;
                own = dry.checked_mul(R::ONE.checked_add(absorption)?)?;
            }
            Kind::Cement => binder = binder.checked_add(dry)?,
            Kind::Scm => {
                binder = binder.checked_add(dry)?;
                scm = scm.checked_add(dry)?;
            }
            Kind::Filler => {}
        }
        mass = mass.checked_add(dry)?;
        solids = solids.checked_add(own.checked_div(material.density_kg_m3)?)?;
    }
    let paste = solids.checked_add(water.checked_div(mix.water_density_kg_m3)?)?;
    let volume = paste.checked_div(R::ONE.checked_sub(mix.air_fraction)?)?;
    let share = |part: R| if binder > R::ZERO { rounded(part.checked_div(binder)?, 3) } else { Ok(Json::Null) };
    let wet = water > mix.max_water_cementitious_ratio.checked_mul(binder)?;
    Ok(Json::obj(vec![
        ("volume_m3", rounded(volume, 4)?),
        ("yield_percent", rounded(volume.checked_mul(R::integer(100))?.checked_div(mix.volume_m3)?, 2)?),
        ("dosage_water_kg", rounded(water, 2)?),
        ("dosage_water_off_kg", rounded(water.checked_sub(mix.dosage_water_kg)?, 2)?),
        ("cementitious_kg", rounded(binder, 2)?),
        ("water_cementitious_ratio", share(water)?),
        ("scm_fraction", share(scm)?),
        ("batched_mass_kg", rounded(mass, 1)?),
        ("meets_other_limits", Json::Bool(others && water >= R::ZERO && !wet)),
    ]))
}

pub(in super::super) fn check(args: &[String]) -> Result<VerbOutput, CliError> {
    let args = super::super::options(args, &["input", "recipe"], &[])?;
    let input = load_file(args.required("input")?)?;
    let recipe = load_file(args.required("recipe")?)?;
    let (mix, year, _) = parse(&input.value)?;
    let (names, program) = mix.constraints()?;
    let saved = if recipe.value.get("schema").is_some() {
        s::object(&recipe.value, "mix recipe", &["schema", "draws", "metered_water_kg"])?;
        if text(&recipe.value, "schema")? != "fconc.mix.recipe.v1" {
            return Err(CliError::usage("expected fconc.mix.recipe.v1 or a saved mix solve envelope"));
        }
        Saved { point: point(&mix, &recipe.value, false)?, optimal: false, lower: None }
    } else {
        verify_saved(&recipe.value, &mix, &program, &names, &input.digest.to_hex(), year).map_err(|error| {
            // Syntactically malformed exact values keep 175. A structurally altered proof is a rejected proof.
            if error.exit == 2 { rejected(error.what) } else { error }
        })?
    };
    let audit = program.inspect(&saved.point)?;
    let mut rows = names
        .iter()
        .zip(&audit.slacks)
        .map(|(name, slack)| {
            Json::obj(vec![
                ("row", Json::str(name)),
                ("slack", exact(*slack)),
                ("satisfied", Json::Bool(*slack >= R::ZERO)),
            ])
        })
        .collect::<Vec<_>>();
    for (i, &value) in saved.point.iter().enumerate() {
        let name = if i < mix.materials.len() {
            format!("material[{i}].nonnegative")
        } else {
            "metered_water.nonnegative".into()
        };
        rows.push(Json::obj(vec![
            ("row", Json::str(&name)),
            ("slack", exact(value)),
            ("satisfied", Json::Bool(value >= R::ZERO)),
        ]));
    }
    let batch = if audit.feasible { output::batch(&mix, &mix.batch(&saved.point)?) } else { Json::Null };
    let judged = names.iter().zip(&audit.slacks).filter(|(name, _)| {
        !["absolute_volume.", "dosage_water.", "water_cementitious."].iter().any(|row| name.starts_with(row))
    });
    let others = judged.map(|(_, slack)| slack).chain(&saved.point).all(|value| *value >= R::ZERO);
    // Only numbers too long for `i128` can go wrong here, and they take nothing from the verdict above.
    let made = as_batched(&mix, &saved.point, others).unwrap_or(Json::Null);
    let gap = saved.lower.map(|lower| audit.objective.checked_sub(lower)).transpose()?;
    let mut fields = output::common(&mix, &input.digest.to_hex(), year);
    fields.extend([
        ("recipe_digest", Json::Str(recipe.digest.to_hex())),
        ("feasible", Json::Bool(audit.feasible)),
        ("verified_optimal", Json::Bool(saved.optimal)),
        ("candidate_cost_usd", exact(audit.objective)),
        ("verified_lower_bound_usd", saved.lower.map_or(Json::Null, exact)),
        ("gap_usd", gap.map_or(Json::Null, exact)),
        ("batch", batch),
        ("as_batched", made),
        ("constraints", Json::Arr(rows)),
    ]);
    Ok(VerbOutput::MixCheck(JsonDocument(Json::obj(fields))))
}
