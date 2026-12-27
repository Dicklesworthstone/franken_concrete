//! Audit a supplied recipe or independently verify the cost claims in a rawmix solve envelope.
use super::rawmix::{self, about, exact, whole};
use super::{CliError, Json, JsonDocument, VerbOutput, options, scenario as s};
use fconc_core::solver::lp::{Program, rawmix::Blend};
use fconc_core::wide_lp::{self, Long, Proof};
use fconc_core::{refusal::RefusalCode, units::Rational as R};
use std::collections::BTreeMap;

fn qty(o: &Json, k: &str) -> Result<R, CliError> {
    s::rational(s::required(o, k)?, k)
}
/// As `qty`, but a fraction that `rawmix solve` wrote may be longer than 38 digits.
fn long(o: &Json, k: &str) -> Result<Long, CliError> {
    let value = s::required(o, k)?;
    match s::rational(value, k) {
        Err(error) if error.code == Some(RefusalCode::QuantityOverflow) && matches!(value, Json::Obj(_)) => {
            Ok(Long::read(text(value, "numerator")?, text(value, "denominator")?)?)
        }
        short => Ok(short?.into()),
    }
}
/// The rounded number beside an exact one, where the answer has it.
fn rounded(o: &Json, k: &str, value: &Long) -> Result<(), CliError> {
    match o.get(k) {
        Some(told) if *told != about(value) => Err(rejected("a rounded number differs from the exact one beside it")),
        _ => Ok(()),
    }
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

// Independently price the cheapest stock that meets demand before applying chemistry constraints.
fn stock_cost_floor(blend: &Blend) -> Result<R, CliError> {
    let mut lots: Vec<_> = blend.lots.iter().collect();
    lots.sort_by_key(|lot| lot.cost);
    let mut remaining = blend.tonnes;
    let mut cost = R::ZERO;
    for lot in lots {
        let draw = remaining.min(lot.tonnes);
        cost = cost.checked_add(draw.checked_mul(lot.cost)?)?;
        remaining = remaining.checked_sub(draw)?;
        if remaining == R::ZERO {
            return Ok(cost);
        }
    }
    Err(rejected("reported incumbent requires more stock than the original lots contain"))
}

fn draws(blend: &Blend, rows: &Json, from_solver: bool) -> Result<Vec<Long>, CliError> {
    let mut by_lot = BTreeMap::new();
    for r in s::array(rows, "draws")? {
        let fields: &[&str] =
            if from_solver { &["lot", "dry_tonnes", "about_t", "custody", "loi_ref"] } else { &["lot", "dry_tonnes"] };
        s::object(r, "draw", fields)?;
        let id = text(r, "lot")?;
        if from_solver {
            let lot =
                blend.lots.iter().find(|lot| lot.id == id).ok_or_else(|| rejected("unknown lot in solver envelope"))?;
            if text(r, "custody")? != lot.custody || text(r, "loi_ref")? != lot.loi_ref {
                return Err(rejected("lot evidence references differ from the bound scenario"));
            }
        }
        let draw = long(r, "dry_tonnes")?;
        rounded(r, "about_t", &draw)?;
        if by_lot.insert(id, draw).is_some() {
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
            by_lot.get(l.id.as_str()).cloned().ok_or_else(|| CliError::usage(format!("missing candidate lot {}", l.id)))
        })
        .collect()
}

fn verify_proof(p: &Program, names: &[String], point: &[Long], solver: &Json) -> Result<(), CliError> {
    let c = s::required(solver, "certificate")?;
    let cost = long(solver, "minimum_cost_usd")?;
    rounded(solver, "about_usd", &cost)?;
    if text(c, "status")? != "VerifiedOptimal"
        || long(c, "dual_lower_bound_usd")? != cost
        || qty(c, "gap_usd")? != R::ZERO
    {
        return Err(rejected("solver envelope has inconsistent objective claims"));
    }
    let positions: BTreeMap<_, _> = names.iter().enumerate().map(|(i, n)| (n.as_str(), i)).collect();
    let mut weights = vec![Long::from(R::ZERO); names.len()];
    let mut seen = vec![false; names.len()];
    for row in s::array(s::required(c, "row_multipliers")?, "row_multipliers")? {
        s::object(row, "multiplier", &["row", "multiplier"])?;
        let i = *positions.get(text(row, "row")?).ok_or_else(|| rejected("unknown certificate row"))?;
        if seen[i] {
            return Err(rejected("duplicate certificate row"));
        }
        seen[i] = true;
        weights[i] = long(row, "multiplier")?;
    }
    Ok(wide_lp::verify_long(p, &Proof::Optimal { point: point.to_vec(), weights, cost })?)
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
    let (point, optimal, budget_range) = if recipe.value.get("schema").is_some() {
        s::object(&recipe.value, "candidate recipe", &["schema", "draws"])?;
        if text(&recipe.value, "schema")? != "fconc.rawmix.recipe.v1" {
            return Err(CliError::usage("unknown candidate recipe schema"));
        }
        (draws(&blend, s::required(&recipe.value, "draws")?, false)?, false, None)
    } else {
        let envelope = fconc_wire::decode::decode_envelope(&recipe.value.encode()).map_err(|e| CliError {
            exit: e.exit,
            code: e.refusal,
            also: Vec::new(),
            what: e.detail,
        })?;
        if envelope.verb != "rawmix solve"
            || !matches!(envelope.status.as_str(), "ok" | "degraded")
            || envelope.world_kind != "Sim"
        {
            return Err(rejected("expected a Sim rawmix solve result with a recipe"));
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
        if envelope.status == "ok" {
            verify_proof(&program, &names, &point, data)?;
            (point, true, None)
        } else {
            if text(data, "solve_status")? != "FeasibleIncumbent"
                || text(data, "budget_code")? != RefusalCode::SolveBudgetExhausted.to_string()
                || data.get("verified_optimal") != Some(&Json::Bool(false))
                || data.get("minimum_cost_usd").is_some()
                || data.get("certificate").is_some()
            {
                return Err(rejected("inconsistent budget or optimality claim on interrupted solve"));
            }
            let lower = qty(data, "dual_lower_bound_usd")?;
            let cost = qty(data, "incumbent_cost_usd")?;
            if lower != stock_cost_floor(&blend)? || cost < lower || qty(data, "gap_usd")? != cost.checked_sub(lower)? {
                return Err(rejected("reported budget bound or gap differs from the original lot prices and stocks"));
            }
            (point, false, Some((lower, cost)))
        }
    };
    let (slacks, cost) = wide_lp::inspect(&program, &point)?;
    let feasible = !slacks.iter().chain(&point).any(Long::is_negative);
    if budget_range.is_some_and(|(_, told)| !feasible || cost != told.into()) {
        return Err(rejected("interrupted solve supplied an infeasible draw or incorrect cost"));
    }
    let own = (0..point.len()).map(|at| format!("lot[{at}].nonnegative")).zip(point);
    let rows = names.into_iter().zip(slacks).chain(own).map(|(name, slack)| {
        Json::obj(vec![
            ("row", Json::str(&name)),
            ("slack", whole(&slack)),
            ("satisfied", Json::Bool(!slack.is_negative())),
        ])
    });
    let rows = rows.collect();
    let scope = if outer.is_some() { "ConservativeOuter" } else { "TestedMembers" };
    let mut fields = vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("recipe_digest", Json::Str(recipe.digest.to_hex())),
        ("certificate_scope", Json::str(scope)),
        ("nominal_usd_year", Json::Str(year.to_string())),
        ("feasible_on_set", Json::Bool(feasible)),
        ("verified_optimal", Json::Bool(optimal)),
        ("draw_cost_usd", whole(&cost)),
        ("constraints", Json::Arr(rows)),
    ];
    if let Some((lower, cost)) = budget_range {
        fields.push(("dual_lower_bound_usd", exact(lower)));
        fields.push(("gap_usd", exact(cost.checked_sub(lower)?)));
    }
    Ok(VerbOutput::RawmixCheck(JsonDocument(Json::obj(fields))))
}
