//! Audit a supplied recipe or independently verify the primal/dual result in a rawmix solve envelope.
use super::{CliError, Json, JsonDocument, VerbOutput, options, rawmix, scenario as s};
use fconc_core::solver::lp::{Certificate, rawmix::Blend};
use fconc_core::{refusal::RefusalCode, units::Rational as R};
use std::collections::BTreeMap;

fn exact(x: R) -> Json {
    Json::obj(vec![("numerator", Json::Str(x.num().to_string())), ("denominator", Json::Str(x.den().to_string()))])
}
fn qty(o: &Json, k: &str) -> Result<R, CliError> {
    s::rational(s::required(o, k)?, k)
}
fn text<'a>(v: &'a Json, k: &str) -> Result<&'a str, CliError> {
    s::text(s::required(v, k)?, k)
}
fn rejected(s: &str) -> CliError {
    CliError::domain(RefusalCode::CertificateRejected, s)
}
fn load_file(path: &str) -> Result<s::ScenarioInput, CliError> {
    s::load(&["--input".into(), path.into()])
}

fn draws(blend: &Blend, rows: &Json, from_solver: bool) -> Result<Vec<R>, CliError> {
    let mut by_lot = BTreeMap::new();
    for r in s::array(rows, "draws")? {
        let fields: &[&str] =
            if from_solver { &["lot", "dry_tonnes", "custody", "loi_ref"] } else { &["lot", "dry_tonnes"] };
        s::object(r, "draw", fields)?;
        let id = text(r, "lot")?;
        if from_solver {
            let lot =
                blend.lots.iter().find(|lot| lot.id == id).ok_or_else(|| rejected("unknown lot in solver envelope"))?;
            if text(r, "custody")? != lot.custody || text(r, "loi_ref")? != lot.loi_ref {
                return Err(rejected("lot evidence references differ from the bound scenario"));
            }
        }
        if by_lot.insert(id, qty(r, "dry_tonnes")?).is_some() {
            return Err(CliError::usage("duplicate candidate lot"));
        }
    }
    if by_lot.len() != blend.lots.len() {
        return Err(CliError::usage("specify exactly one dry draw per scenario lot"));
    }
    blend
        .lots
        .iter()
        .map(|l| {
            by_lot.get(l.id.as_str()).copied().ok_or_else(|| CliError::usage(format!("missing candidate lot {}", l.id)))
        })
        .collect()
}

fn verify_proof(
    p: &fconc_core::solver::lp::Program,
    names: &[String],
    point: &[R],
    solver: &Json,
) -> Result<(), CliError> {
    let c = s::required(solver, "certificate")?;
    let cost = qty(solver, "minimum_cost_usd")?;
    if text(c, "status")? != "VerifiedOptimal"
        || qty(c, "dual_lower_bound_usd")? != cost
        || qty(c, "gap_usd")? != R::ZERO
    {
        return Err(rejected("solver envelope has inconsistent objective claims"));
    }
    let positions: BTreeMap<_, _> = names.iter().enumerate().map(|(i, n)| (n.as_str(), i)).collect();
    let mut weights = vec![R::ZERO; names.len()];
    let mut seen = vec![false; names.len()];
    for row in s::array(s::required(c, "row_multipliers")?, "row_multipliers")? {
        s::object(row, "multiplier", &["row", "multiplier"])?;
        let i = *positions.get(text(row, "row")?).ok_or_else(|| rejected("unknown certificate row"))?;
        if seen[i] {
            return Err(rejected("duplicate certificate row"));
        }
        seen[i] = true;
        weights[i] = qty(row, "multiplier")?;
    }
    p.verify(&Certificate::Optimal { point: point.to_vec(), weights, cost })?;
    Ok(())
}

pub(super) fn check(args: &[String]) -> Result<VerbOutput, CliError> {
    let args = options(args, &["input", "recipe"], &[])?;
    let input = load_file(args.required("input")?)?;
    let recipe = load_file(args.required("recipe")?)?;
    let (blend, outer, year, _) = rawmix::parse(&input.value)?;
    let (names, program) = match &outer {
        Some(set) => blend.outer_constraints(set)?,
        None => blend.constraints()?,
    };
    let (point, optimal) = if recipe.value.get("schema").is_some() {
        s::object(&recipe.value, "candidate recipe", &["schema", "draws"])?;
        if text(&recipe.value, "schema")? != "fconc.rawmix.recipe.v1" {
            return Err(CliError::usage("unknown candidate recipe schema"));
        }
        (draws(&blend, s::required(&recipe.value, "draws")?, false)?, false)
    } else {
        let envelope = fconc_wire::decode::decode_envelope(&recipe.value.encode()).map_err(|e| CliError {
            exit: e.exit,
            code: e.refusal,
            what: e.detail,
        })?;
        if envelope.verb != "rawmix solve" || envelope.status != "ok" || envelope.world_kind != "Sim" {
            return Err(rejected("expected a successful Sim rawmix solve envelope"));
        }
        let data = s::required(&envelope.raw, "data")?;
        if text(data, "input_digest")? != input.digest.to_hex() {
            return Err(rejected("solution was issued for different scenario bytes"));
        }
        let scope = if outer.is_some() { "ConservativeOuter" } else { "TestedMembers" };
        if text(data, "scope")? != "Sim"
            || text(data, "certificate_scope")? != scope
            || text(data, "basis")? != text(&input.value, "basis")?
            || text(data, "lsf_convention")? != text(&input.value, "lsf_convention")?
            || text(data, "nominal_usd_year")? != year.to_string()
            || qty(data, "total_dry_t")? != blend.tonnes
        {
            return Err(rejected("solution scope, basis, year or tonnage differs from the bound scenario"));
        }
        let point = draws(&blend, s::required(data, "draws")?, true)?;
        verify_proof(&program, &names, &point, data)?;
        (point, true)
    };
    let audit = program.inspect(&point)?;
    let mut rows = Vec::new();
    for (name, slack) in names
        .into_iter()
        .zip(audit.slacks)
        .chain(point.iter().enumerate().map(|(i, v)| (format!("lot[{i}].nonnegative"), *v)))
    {
        rows.push(Json::obj(vec![
            ("row", Json::str(&name)),
            ("slack", exact(slack)),
            ("satisfied", Json::Bool(slack >= R::ZERO)),
        ]));
    }
    let scope = if outer.is_some() { "ConservativeOuter" } else { "TestedMembers" };
    Ok(VerbOutput::RawmixCheck(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("recipe_digest", Json::Str(recipe.digest.to_hex())),
        ("certificate_scope", Json::str(scope)),
        ("nominal_usd_year", Json::Str(year.to_string())),
        ("feasible_on_set", Json::Bool(audit.feasible)),
        ("verified_optimal", Json::Bool(optimal)),
        ("draw_cost_usd", exact(audit.objective)),
        ("constraints", Json::Arr(rows)),
    ]))))
}
