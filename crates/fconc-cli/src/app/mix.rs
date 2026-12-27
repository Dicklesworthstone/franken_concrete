//! Exact, moisture-aware absolute-volume proportions and independently checked recipes.
pub(super) mod check;
mod output;

use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::refusal::RefusalCode;
use fconc_core::solver::lp::mix::{Kind, Material, Mix};
use fconc_core::solver::lp::{Certificate, DualBound, Program, SolveOutcome};
use fconc_core::units::Rational as R;
use fconc_core::wide_lp;

pub(super) use check::check;

const WATER_MODEL: &str = "FullDeficitAbsorption";
const LIMITATION: &str = "Supplied Sim properties and project limits only. Material qualification, strength, workability, durability, source authentication and permission to batch are not established.";
const BUDGET_REASON: &str =
    "Pivot budget exhausted with a verified feasible batch. Optimality has not been established.";

fn text<'a>(o: &'a Json, k: &str) -> Result<&'a str, CliError> {
    s::text(s::required(o, k)?, k)
}
fn qty(o: &Json, k: &str) -> Result<R, CliError> {
    s::rational(s::required(o, k)?, k)
}
fn array<'a>(o: &'a Json, k: &str) -> Result<&'a [Json], CliError> {
    s::array(s::required(o, k)?, k)
}
fn exact(r: R) -> Json {
    Json::obj(vec![("numerator", Json::Str(r.num().to_string())), ("denominator", Json::Str(r.den().to_string()))])
}
fn rejected(detail: impl Into<String>) -> CliError {
    CliError::domain(RefusalCode::CertificateRejected, detail)
}

fn material(o: &Json) -> Result<Material, CliError> {
    s::object(
        o,
        "material",
        &[
            "id",
            "source",
            "kind",
            "density_basis",
            "density_kg_m3",
            "minimum_dry_kg",
            "available_dry_kg",
            "usd_per_dry_kg",
            "moisture",
            "absorption",
        ],
    )?;
    let fraction = |name: &str| match qty(o, name)? {
        value if value > R::ONE => Err(CliError::usage(format!(
            "material.{name} is a fraction of the oven-dry mass, 0.05 for 5%; more than 1 would be more water than stone"
        ))),
        value => Ok(value),
    };
    let kind = match text(o, "kind")? {
        "Cement" => Kind::Cement,
        "Scm" => Kind::Scm,
        "Filler" => Kind::Filler,
        "Aggregate" => Kind::Aggregate { moisture: fraction("moisture")?, absorption: fraction("absorption")? },
        _ => return Err(CliError::usage("material.kind must be Cement, Scm, Filler or Aggregate")),
    };
    let density_basis = if matches!(kind, Kind::Aggregate { .. }) {
        "SSD"
    } else {
        if o.get("moisture").is_some() || o.get("absorption").is_some() {
            return Err(CliError::usage("only an Aggregate may carry oven-dry moisture and absorption fractions"));
        }
        "DryParticle"
    };
    if text(o, "density_basis")? != density_basis {
        return Err(CliError::domain(
            RefusalCode::SolverInputRefused,
            format!(
                "this material requires a {density_basis} particle density; wet, bulk and unpinned bases cannot be substituted"
            ),
        ));
    }
    Ok(Material {
        id: text(o, "id")?.into(),
        source: text(o, "source")?.into(),
        kind,
        density_kg_m3: qty(o, "density_kg_m3")?,
        minimum_dry_kg: qty(o, "minimum_dry_kg")?,
        available_dry_kg: qty(o, "available_dry_kg")?,
        usd_per_dry_kg: qty(o, "usd_per_dry_kg")?,
    })
}

fn parse(d: &Json) -> Result<(Mix, u16, u32), CliError> {
    s::object(
        d,
        "mix scenario",
        &[
            "schema",
            "water_model",
            "nominal_usd_year",
            "volume_m3",
            "air_fraction",
            "dosage_water_kg",
            "water_density_kg_m3",
            "water_usd_per_kg",
            "minimum_cementitious_kg",
            "max_water_cementitious_ratio",
            "max_scm_fraction",
            "materials",
            "max_pivots",
        ],
    )?;
    if text(d, "schema")? != "fconc.mix.solve.v1" {
        return Err(CliError::usage("expected fconc.mix.solve.v1"));
    }
    if text(d, "water_model")? != WATER_MODEL {
        return Err(CliError::domain(
            RefusalCode::SolverInputRefused,
            "pin FullDeficitAbsorption; delayed aggregate uptake needs the separate water kernel",
        ));
    }
    let year = u16::try_from(s::integer(s::required(d, "nominal_usd_year")?, "nominal_usd_year")?)
        .ok()
        .filter(|v| *v > 0)
        .ok_or_else(|| CliError::usage("nominal_usd_year must be a positive year in 1..=65535"))?;
    let budget = u32::try_from(s::integer(s::required(d, "max_pivots")?, "max_pivots")?)
        .ok()
        .filter(|v| *v <= 2048)
        .ok_or_else(|| CliError::usage("max_pivots must be in 0..=2048"))?;
    let mix = Mix {
        volume_m3: qty(d, "volume_m3")?,
        air_fraction: qty(d, "air_fraction")?,
        dosage_water_kg: qty(d, "dosage_water_kg")?,
        water_density_kg_m3: qty(d, "water_density_kg_m3")?,
        water_usd_per_kg: qty(d, "water_usd_per_kg")?,
        minimum_cementitious_kg: qty(d, "minimum_cementitious_kg")?,
        max_water_cementitious_ratio: qty(d, "max_water_cementitious_ratio")?,
        max_scm_fraction: qty(d, "max_scm_fraction")?,
        materials: array(d, "materials")?.iter().map(material).collect::<Result<_, _>>()?,
    };
    Ok((mix, year, budget))
}

fn weights(names: &[String], values: &[R]) -> Json {
    Json::Arr(
        names
            .iter()
            .zip(values)
            .filter(|(_, value)| **value != R::ZERO)
            .map(|(name, value)| Json::obj(vec![("row", Json::str(name)), ("multiplier", exact(*value))]))
            .collect(),
    )
}

// Recheck a bound against the original rows; a claimed numeric lower bound alone is not a proof.
fn checked_bound(program: &Program, claimed: DualBound) -> Result<DualBound, CliError> {
    let bound = program
        .verified_lower_bound(claimed.weights)?
        .ok_or_else(|| rejected("lower-bound multipliers are not dual feasible on the original mix"))?;
    if bound.value != claimed.value {
        return Err(rejected("lower-bound value differs from its original-row proof"));
    }
    Ok(bound)
}

pub(super) fn solve(args: &[String]) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    let input = s::load(args)?;
    let (mix, year, budget) = parse(&input.value)?;
    let (names, program) = mix.constraints()?;
    let mut fields = output::common(&mix, &input.digest.to_hex(), year);
    let degraded = match wide_lp::solve(&program, budget)? {
        SolveOutcome::Complete(proof) => {
            wide_lp::verify(&program, &proof)?;
            let (point, multipliers, cost) = match proof {
                Certificate::Optimal { point, weights, cost } => (point, weights, cost),
                Certificate::Infeasible { weights: multipliers } => {
                    return Err(CliError::domain(
                        RefusalCode::InfeasibleCertified,
                        format!(
                            "No recipe satisfies the supplied volume, water, stocks and project limits. Verified Farkas multipliers (zero rows omitted): {}",
                            weights(&names, &multipliers).encode(),
                        ),
                    ));
                }
                Certificate::Unbounded { .. } => {
                    return Err(rejected("finite-stock nonnegative-cost mix unexpectedly unbounded"));
                }
            };
            let batch = mix.batch(&point)?;
            if batch.cost_usd != cost {
                return Err(rejected("reconstructed batch cost differs from the optimality proof"));
            }
            fields.extend([
                ("solve_status", Json::str("VerifiedOptimal")),
                ("verified_optimal", Json::Bool(true)),
                ("minimum_cost_usd", exact(cost)),
                ("batch", output::batch(&mix, &batch)),
                (
                    "certificate",
                    Json::obj(vec![
                        ("dual_lower_bound_usd", exact(cost)),
                        ("gap_usd", exact(R::ZERO)),
                        ("row_multipliers", weights(&names, &multipliers)),
                    ]),
                ),
            ]);
            None
        }
        SolveOutcome::Budget(incumbent) => {
            let batch = mix.batch(&incumbent.point)?;
            if batch.cost_usd != incumbent.cost {
                return Err(rejected("reconstructed batch cost differs from the interrupted search"));
            }
            let bound = incumbent.lower_bound.map(|value| checked_bound(&program, value)).transpose()?;
            let gap = bound.as_ref().map(|value| incumbent.cost.checked_sub(value.value)).transpose()?;
            if gap.is_some_and(|value| value < R::ZERO) {
                return Err(rejected("lower bound exceeds the verified incumbent's cost"));
            }
            fields.extend([
                ("solve_status", Json::str("FeasibleIncumbent")),
                ("budget_code", Json::Str(RefusalCode::SolveBudgetExhausted.to_string())),
                ("verified_optimal", Json::Bool(false)),
                ("incumbent_cost_usd", exact(incumbent.cost)),
                ("batch", output::batch(&mix, &batch)),
                (
                    "lower_bound",
                    bound.map_or(Json::Null, |value| {
                        Json::obj(vec![
                            ("value_usd", exact(value.value)),
                            ("row_multipliers", weights(&names, &value.weights)),
                        ])
                    }),
                ),
                ("gap_usd", gap.map_or(Json::Null, exact)),
            ]);
            Some(BUDGET_REASON)
        }
    };
    Ok((VerbOutput::MixSolve(JsonDocument(Json::obj(fields))), degraded))
}
