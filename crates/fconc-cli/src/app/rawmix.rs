//! Solve an exact, finite-support pre-fuel raw-mix scenario in the Sim world.
mod budget;
mod clinker;
mod outer;

pub(super) use clinker::clinker;

use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::solver::lp::rawmix::outer::OuterBox;
use fconc_core::solver::lp::{
    SolveOutcome,
    rawmix::{Assay, Band, Blend, Lot, MODULI, Member},
};
use fconc_core::wide_lp::{self, Long, Proof};
use fconc_core::{refusal::RefusalCode, units::Rational as R};
use std::collections::BTreeMap;

fn text<'a>(o: &'a Json, k: &str) -> Result<&'a str, CliError> {
    s::text(s::required(o, k)?, k)
}
fn qty(o: &Json, k: &str) -> Result<R, CliError> {
    s::rational(s::required(o, k)?, k)
}
fn array<'a>(o: &'a Json, k: &str) -> Result<&'a [Json], CliError> {
    s::array(s::required(o, k)?, k)
}
pub(super) fn exact(r: R) -> Json {
    whole(&r.into())
}
/// The number in full, however long it is.
pub(super) fn whole(value: &Long) -> Json {
    let (above, below) = value.digits();
    Json::obj(vec![("numerator", Json::Str(above)), ("denominator", Json::Str(below))])
}
/// The number to three decimals.
pub(super) fn about(value: &Long) -> Json {
    Json::Str(value.decimal(3))
}

fn lot(o: &Json) -> Result<Lot, CliError> {
    s::object(o, "lot", &["id", "available_dry_t", "usd_per_dry_t", "custody", "loi_ref"])?;
    Ok(Lot {
        id: text(o, "id")?.into(),
        tonnes: qty(o, "available_dry_t")?,
        cost: qty(o, "usd_per_dry_t")?,
        custody: text(o, "custody")?.into(),
        loi_ref: text(o, "loi_ref")?.into(),
    })
}
fn member(o: &Json) -> Result<Member, CliError> {
    s::object(o, "member", &["id", "support", "assays"])?;
    let mut assays = BTreeMap::new();
    for a in array(o, "assays")? {
        s::object(a, "dry assay", &["lot", "cao", "sio2", "al2o3", "fe2o3"])?;
        let assay =
            Assay { cao: qty(a, "cao")?, sio2: qty(a, "sio2")?, al2o3: qty(a, "al2o3")?, fe2o3: qty(a, "fe2o3")? };
        if assays.insert(text(a, "lot")?.to_string(), assay).is_some() {
            return Err(CliError::usage("duplicate lot in joint assay member"));
        }
    }
    Ok(Member { id: text(o, "id")?.into(), support: text(o, "support")?.into(), assays })
}

fn weights(names: &[String], values: &[Long]) -> Json {
    let nothing = Long::from(R::ZERO);
    Json::Arr(
        names
            .iter()
            .zip(values)
            .filter(|(_, v)| **v != nothing)
            .map(|(name, v)| Json::obj(vec![("row", Json::str(name)), ("multiplier", whole(v))]))
            .collect(),
    )
}

pub(super) fn parse(d: &Json) -> Result<(Blend, Option<OuterBox>, u16, u32), CliError> {
    s::object(
        d,
        "rawmix solve",
        &[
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
    )?;
    if text(d, "schema")? != "fconc.rawmix.solve.v1" {
        return Err(CliError::usage("expected fconc.rawmix.solve.v1"));
    }
    if text(d, "basis")? != "OvenDryMassPercent" || text(d, "lsf_convention")? != "Uncorrected_2.8S_1.18A_0.65F" {
        return Err(CliError::domain(
            RefusalCode::OxideBasisUndeclared,
            "expected oven-dry oxide mass percentages and the registered uncorrected 1.18 convention",
        ));
    }
    let outer = match text(d, "set_kind")? {
        "AdmittedFinite" if d.get("outer_box").is_none() => None,
        "ConservativeOuter" if d.get("members").is_none() => Some(outer::read(s::required(d, "outer_box")?)?),
        _ => {
            return Err(CliError::domain(
                RefusalCode::FeasibilitySetUnstated,
                "declare one finite assay set or one independent outer box",
            ));
        }
    };
    let year = u16::try_from(s::integer(s::required(d, "nominal_usd_year")?, "nominal_usd_year")?)
        .ok()
        .filter(|v| *v > 0)
        .ok_or_else(|| CliError::usage("nominal_usd_year must be a positive year"))?;
    let budget = u32::try_from(s::integer(s::required(d, "max_pivots")?, "max_pivots")?)
        .ok()
        .filter(|v| *v <= 2048)
        .ok_or_else(|| CliError::usage("max_pivots must be in 0..=2048"))?;
    let windows = s::required(d, "windows")?;
    s::object(windows, "windows", &MODULI)?;
    let mut bands = [Band { low: R::ZERO, high: R::ZERO }; 3];
    let mut floors = [R::ZERO; 3];
    for (i, name) in MODULI.iter().enumerate() {
        let w = s::required(windows, name)?;
        s::object(w, name, &["low", "high", "min_denominator_pct"])?;
        bands[i] = Band { low: qty(w, "low")?, high: qty(w, "high")? };
        floors[i] = qty(w, "min_denominator_pct")?;
    }
    let blend = Blend {
        tonnes: qty(d, "dry_tonnes")?,
        windows: bands,
        floor_pct: floors,
        lots: array(d, "lots")?.iter().map(lot).collect::<Result<_, _>>()?,
        members: if outer.is_none() {
            array(d, "members")?.iter().map(member).collect::<Result<_, _>>()?
        } else {
            Vec::new()
        },
    };
    Ok((blend, outer, year, budget))
}

fn draws(blend: &Blend, point: &[Long]) -> Json {
    let values = blend
        .lots
        .iter()
        .zip(point)
        .map(|(lot, draw)| {
            Json::obj(vec![
                ("lot", Json::str(&lot.id)),
                ("dry_tonnes", whole(draw)),
                ("about_t", about(draw)),
                ("custody", Json::str(&lot.custody)),
                ("loi_ref", Json::str(&lot.loi_ref)),
            ])
        })
        .collect();
    Json::Arr(values)
}

pub(super) fn solve(args: &[String]) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    let input = s::load(args)?;
    let d = &input.value;
    let (blend, outer_box, year, budget) = parse(d)?;
    let (proof, rows, finite_checks, box_report) = if let Some(ref domain) = outer_box {
        let solved = match wide_lp::blend_in_box(&blend, domain, budget)? {
            SolveOutcome::Complete(solution) => solution,
            SolveOutcome::Budget(point) => return budget::report(&blend, point, &input.digest.to_hex(), year, true),
        };
        (solved.proof, solved.rows, Vec::new(), Some(outer::evidence(domain, solved.checks)))
    } else {
        let solved = match wide_lp::blend(&blend, budget)? {
            SolveOutcome::Complete(solution) => solution,
            SolveOutcome::Budget(point) => return budget::report(&blend, point, &input.digest.to_hex(), year, false),
        };
        (solved.proof, solved.rows, solved.checks, None)
    };
    let (point, multipliers, cost) = match proof {
        Proof::Optimal { point, weights, cost } => (point, weights, cost),
        Proof::Infeasible { weights: y } => {
            let scope = if outer_box.is_some() {
                "ConservativeInfeasible: the supplied outer box and stocks admit no robust blend. Physical infeasibility is unproven."
            } else {
                "No blend satisfies the supplied members and stocks."
            };
            return Err(CliError::domain(
                RefusalCode::InfeasibleCertified,
                format!("{scope} Verified Farkas multipliers (zero rows omitted): {}", weights(&rows, &y).encode()),
            ));
        }
        Proof::Unbounded { .. } => {
            return Err(CliError::domain(
                RefusalCode::CertificateRejected,
                "finite stock blend unexpectedly unbounded",
            ));
        }
    };
    let members = blend
        .members
        .iter()
        .zip(finite_checks)
        .map(|(m, vals)| {
            let moduli = MODULI
                .iter()
                .zip(vals)
                .map(|(name, (v, den))| {
                    (*name, Json::obj(vec![("value", whole(&v)), ("denominator_pct", whole(&den))]))
                })
                .collect();
            Json::obj(vec![
                ("member", Json::str(&m.id)),
                ("support", Json::str(&m.support)),
                ("moduli", Json::obj(moduli)),
            ])
        })
        .collect();
    let evidence = match box_report {
        Some(report) => ("outer_box", report),
        None => ("members", Json::Arr(members)),
    };
    let fields = vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("certificate_scope", Json::str(if outer_box.is_some() { "ConservativeOuter" } else { "TestedMembers" })),
        ("basis", Json::str("OvenDryMassPercent")),
        ("lsf_convention", Json::str(text(d, "lsf_convention")?)),
        ("nominal_usd_year", Json::Str(year.to_string())),
        ("total_dry_t", exact(blend.tonnes)),
        ("minimum_cost_usd", whole(&cost)),
        ("about_usd", about(&cost)),
        ("draws", draws(&blend, &point)),
        evidence,
        (
            "certificate",
            Json::obj(vec![
                ("status", Json::str("VerifiedOptimal")),
                ("dual_lower_bound_usd", whole(&cost)),
                ("gap_usd", exact(R::ZERO)),
                ("row_multipliers", weights(&rows, &multipliers)),
            ]),
        ),
        (
            "limitation",
            Json::str(if outer_box.is_some() {
                "Pre-fuel Sim result for the supplied independent bounds. Fuel ash, minor species, population coverage and equipment control are outside this scenario."
            } else {
                "Pre-fuel dry blend for the supplied assay members. Fuel ash, minor species, population coverage and equipment control are outside this scenario."
            }),
        ),
    ];
    Ok((VerbOutput::RawmixSolve(JsonDocument(Json::obj(fields))), None))
}
