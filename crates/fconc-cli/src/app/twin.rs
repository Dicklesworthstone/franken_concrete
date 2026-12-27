//! Exact feasible-set bounds for a supplied common-basis simulated plant population.

use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::capest;
use fconc_core::refusal::RefusalCode;
use fconc_core::solver::lp::{Certificate, Incumbent};
use fconc_core::twin::{
    BoundModel, BoundProgress, BoundRow, BoundsOutcome, DataIdentifiability, Disclosure, Problem, TwinError,
};
use fconc_core::units::Rational as R;
use fconc_core::units::measure::{
    Capacity, CapacityKind, CapacityMeasure, CapacityProduct, CapacitySource, MassRateUnit, OperatingCalendar,
    PeriodSpec, TimeUnit, TonBasis, UncertaintySemantics,
};
use std::collections::BTreeSet;

const BUDGET_REASON: &str = "At least one twin endpoint exhausted its pivot budget. Incomplete queries retain only verified progress and have no identified interval or data-identifiability status.";
const LIMITATION: &str = "Supplied Sim period-output quantities on one product, unit and time basis. Exact totals and scope evidence are caller declarations, not authenticated disclosures or ScopeCompatProofs. Positive-noise observations affect operator rank but do not impose exact equalities. Intervals describe the physical feasible set, not posterior probability or empirical calibration. No measured plant output, EnSRF posterior, real-asset qualification or operational permission is established.";

const CAPACITY_LIMITATION: &str = "Supplied capacities, taken as they are: this command checks no permit, filing or yearbook. A figure counts only in the measure that basis.measure names. A total over a period becomes a rate through the operating hours that its own source states, and nothing else is converted: a figure for another product, kind or ton, other operating hours or another scope refuses. A capacity is not output and not demand. Intervals describe every set of capacities that fits the figures, not a probability, and no real plant's capacity is established.";

fn text<'a>(value: &'a Json, key: &str) -> Result<&'a str, CliError> {
    s::text(s::required(value, key)?, key)
}

fn identifier(value: &Json, key: &str) -> Result<String, CliError> {
    let id = text(value, key)?;
    if id.trim().is_empty() || id.len() > 256 {
        return Err(CliError::usage(format!("{key} must be nonempty and at most 256 bytes")));
    }
    Ok(id.to_owned())
}

fn vector(value: &Json, key: &str) -> Result<Vec<R>, CliError> {
    s::array(s::required(value, key)?, key)?.iter().map(|item| s::rational(item, key)).collect()
}

fn exact(value: R) -> Json {
    Json::obj(vec![
        ("numerator", Json::Str(value.num().to_string())),
        ("denominator", Json::Str(value.den().to_string())),
    ])
}

fn quantities(values: &[R]) -> Json {
    Json::Arr(values.iter().copied().map(exact).collect())
}

fn error(error: TwinError) -> CliError {
    let code = match error {
        TwinError::Overflow | TwinError::Quantization => RefusalCode::QuantityOverflow,
        TwinError::BudgetExhausted => RefusalCode::SolveBudgetExhausted,
        TwinError::Infeasible => RefusalCode::InfeasibleCertified,
        TwinError::CertificateRejected => RefusalCode::CertificateRejected,
        _ => RefusalCode::SolverInputRefused,
    };
    CliError::domain(code, format!("Twin input or bound could not be assessed: {error:?}"))
}

/// One of a list of words.
fn one_of<T: Copy, const N: usize>(value: &Json, key: &str, words: [(&str, T); N]) -> Result<T, CliError> {
    let given = text(value, key)?;
    words.iter().find(|(word, _)| *word == given).map(|(_, meant)| *meant).ok_or_else(|| {
        CliError::usage(format!("{key} is {given:?}; it must be one of {}", words.map(|(word, _)| word).join(", ")))
    })
}

/// A whole number of days, of hours or a year; or null, which stands for a source that does not state it.
fn stated(value: &Json, key: &str) -> Result<Option<u16>, CliError> {
    match s::required(value, key)? {
        Json::Null => Ok(None),
        given => u16::try_from(s::integer(given, key)?)
            .ok()
            .filter(|n| *n > 0)
            .map(Some)
            .ok_or_else(|| CliError::usage(format!("{key} must be from 1 to {}, or null", u16::MAX))),
    }
}

fn measure(value: &Json) -> Result<CapacityMeasure, CliError> {
    let fields = ["product", "kind", "ton", "per", "total_over_days", "operating_hours_per_year", "scope"];
    s::object(value, "measure", &fields)?;
    let kinds = [
        ("Nameplate", CapacityKind::Nameplate),
        ("Permitted", CapacityKind::Permitted),
        ("Demonstrated", CapacityKind::Demonstrated),
        ("SustainableEffective", CapacityKind::SustainableEffective),
        ("Saleable", CapacityKind::Saleable),
    ];
    let products = [("Clinker", CapacityProduct::Clinker), ("Cement", CapacityProduct::Cement)];
    let tons = [("Metric", TonBasis::Metric), ("Short", TonBasis::Short), ("Unstated", TonBasis::Unstated)];
    let times = [("Hour", TimeUnit::Hour), ("Day", TimeUnit::Day), ("Year", TimeUnit::Year)];
    let kind = one_of(value, "kind", kinds)?;
    let permitted = kind == CapacityKind::Permitted;
    let days = stated(value, "total_over_days")?;
    let hours = stated(value, "operating_hours_per_year")?;
    if hours.is_some_and(|hours| hours > 8_784) {
        return Err(CliError::usage("a year has at most 8784 operating hours"));
    }
    Ok(CapacityMeasure {
        product: one_of(value, "product", products)?,
        kind,
        reference_period: days.map_or(PeriodSpec::InstantRate, |days| PeriodSpec::PeriodTotal { days }),
        operating_calendar: hours.map_or(OperatingCalendar::NotStated, OperatingCalendar::HoursPerYear),
        units: MassRateUnit { ton: one_of(value, "ton", tons)?, per: one_of(value, "per", times)? },
        source_scope: identifier(value, "scope")?,
        uncertainty: UncertaintySemantics::Point,
        basis: if permitted { CapacitySource::PermitCeiling } else { CapacitySource::Unidentified },
    })
}

/// The measure in which every figure of a file has to stand, and the years that the figures are of.
struct Slot {
    measure: CapacityMeasure,
    years: Vec<u16>,
}

impl Slot {
    /// `key` of a row in the basis's measure, from the measure that the row names. `power` is 2 for a variance.
    fn figure(&mut self, row: &Json, key: &str, id: &str, power: u32) -> Result<R, CliError> {
        let own = match row.get("measure") {
            Some(named) => measure(named)?,
            None => self.measure.clone(),
        };
        let year = stated(row, "year")?.ok_or_else(|| CliError::usage(format!("{id} needs the year of its figure")))?;
        self.years.push(year);
        let refuse = |code: RefusalCode| {
            let why = match code {
                RefusalCode::CapacityBasisUnstated => "it is of another product or another kind of capacity",
                RefusalCode::TonBasisUnstated => "its ton is another one, or not stated",
                RefusalCode::SupportMismatch => {
                    "its period, operating hours or scope is another one; a total becomes a rate only if its source \
                     states the same operating hours"
                }
                _ => "it is too large to convert exactly",
            };
            CliError::domain(code, format!("{key} of {id} does not stand in basis.measure: {why}"))
        };
        let mut value = s::rational(s::required(row, key)?, key)?;
        for _ in 0..power {
            let estimate = capest::ingest(&Capacity { value, measure: own.clone() }, &own, year).map_err(refuse)?;
            value = estimate.export(&self.measure).map_err(refuse)?.0;
        }
        Ok(value)
    }
}

/// Checks the basis; for capacities, the measure that every figure has to stand in.
fn basis(value: &Json) -> Result<Option<Slot>, CliError> {
    if text(value, "quantity")? == "Capacity" {
        s::object(value, "basis", &["quantity", "measure", "population"])?;
        identifier(value, "population")?;
        let measure = measure(s::required(value, "measure")?)?;
        measure.units.ton.unit_id()?;
        return Ok(Some(Slot { measure, years: Vec::new() }));
    }
    s::object(value, "basis", &["quantity", "product", "unit", "period_start_us", "period_end_us", "population"])?;
    if text(value, "quantity")? != "PeriodOutput" || !matches!(text(value, "product")?, "Clinker" | "Cement") {
        return Err(CliError::domain(
            RefusalCode::CapacityBasisUnstated,
            "twin bounds requires one declared Clinker or Cement PeriodOutput basis, or Capacity with its measure; nameplate rates are not period output",
        ));
    }
    if text(value, "unit")? != "MetricTonne" {
        return Err(CliError::domain(RefusalCode::TonBasisUnstated, "this twin slice requires MetricTonne explicitly"));
    }
    let at = |key| -> Result<i64, CliError> {
        i64::try_from(s::integer(s::required(value, key)?, key)?)
            .map_err(|_| CliError::usage(format!("{key} exceeds i64 microseconds")))
    };
    if at("period_start_us")? >= at("period_end_us")? {
        return Err(CliError::domain(RefusalCode::SupportMismatch, "period output needs a nonempty common interval"));
    }
    identifier(value, "population")?;
    Ok(None)
}

fn row_names(model: &BoundModel, assets: &[String]) -> Vec<String> {
    model
        .row_sources
        .iter()
        .map(|row| match row {
            BoundRow::Capacity { plant } => format!("upper:{}", assets[*plant]),
            BoundRow::Disclosure { cluster, upper } => {
                format!("total:{}:{}", cluster.to_hex(), if *upper { "upper" } else { "lower" })
            }
        })
        .collect()
}

fn multipliers(values: &[R], rows: &[String]) -> Json {
    Json::Arr(
        rows.iter()
            .zip(values)
            .map(|(row, value)| Json::obj(vec![("row", Json::str(row)), ("weight", exact(*value))]))
            .collect(),
    )
}

fn point(values: &[R], assets: &[String]) -> Json {
    Json::Arr(
        assets
            .iter()
            .zip(values)
            .map(|(asset, value)| Json::obj(vec![("asset", Json::str(asset)), ("quantity", exact(*value))]))
            .collect(),
    )
}

fn proof(value: &Certificate, assets: &[String], rows: &[String]) -> Json {
    match value {
        Certificate::Optimal { point: x, weights, cost } => Json::obj(vec![
            ("kind", Json::str("Optimal")),
            ("point", point(x, assets)),
            ("row_multipliers", multipliers(weights, rows)),
            ("minimized_objective", exact(*cost)),
        ]),
        Certificate::Infeasible { weights } => {
            Json::obj(vec![("kind", Json::str("Farkas")), ("row_multipliers", multipliers(weights, rows))])
        }
        Certificate::Unbounded { .. } => unreachable!("finite-box bound model rejects unbounded certificates"),
    }
}

fn incumbent(value: &Incumbent, assets: &[String], rows: &[String]) -> Json {
    Json::obj(vec![
        ("point", point(&value.point, assets)),
        ("objective", exact(value.cost)),
        (
            "dual_lower_bound",
            value.lower_bound.as_ref().map_or(Json::Null, |bound| {
                Json::obj(vec![("value", exact(bound.value)), ("row_multipliers", multipliers(&bound.weights, rows))])
            }),
        ),
    ])
}

fn progress(value: &BoundProgress, assets: &[String], rows: &[String]) -> Json {
    match value {
        BoundProgress::Certified(p) => {
            Json::obj(vec![("state", Json::str("CertifiedEndpoint")), ("certificate", proof(p, assets, rows))])
        }
        BoundProgress::Budget { incumbent: value } => Json::obj(vec![
            ("state", Json::str("BudgetExhausted")),
            ("incumbent", value.as_ref().map_or(Json::Null, |i| incumbent(i, assets, rows))),
        ]),
    }
}

fn status(value: &DataIdentifiability) -> Json {
    match value {
        DataIdentifiability::IdentifiedFunctional => Json::obj(vec![("state", Json::str("IdentifiedFunctional"))]),
        DataIdentifiability::PartiallyIdentifiedSet { lo, hi } => Json::obj(vec![
            ("state", Json::str("PartiallyIdentifiedSet")),
            ("lower", exact((*lo).into())),
            ("upper", exact((*hi).into())),
        ]),
        DataIdentifiability::UnidentifiedDirection { nullspace } => Json::obj(vec![
            ("state", Json::str("UnidentifiedDirection")),
            (
                "nullspace",
                Json::Arr(
                    nullspace
                        .iter()
                        .map(|row| quantities(&row.iter().map(|x| (*x).into()).collect::<Vec<_>>()))
                        .collect(),
                ),
            ),
        ]),
    }
}

pub(super) fn bounds(args: &[String]) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    let input = s::load(args)?;
    let value = &input.value;
    s::object(value, "twin", &["schema", "basis", "assets", "disclosures", "functionals", "max_pivots_per_endpoint"])?;
    if text(value, "schema")? != "fconc.twin.bounds.v1" {
        return Err(CliError::usage("expected fconc.twin.bounds.v1"));
    }
    let mut slot = basis(s::required(value, "basis")?)?;
    // Only a capacity names its year and, where it is not the basis's, its measure.
    let more: &[&str] = if slot.is_some() { &["year", "measure"] } else { &[] };
    let fields = |always: &[&'static str]| [always, more].concat();
    let mut asset_names = Vec::new();
    let mut capacities = Vec::new();
    let mut ids = BTreeSet::new();
    for asset in s::array(s::required(value, "assets")?, "assets")? {
        s::object(asset, "asset", &fields(&["id", "upper"]))?;
        let id = identifier(asset, "id")?;
        if !ids.insert(id.clone()) {
            return Err(CliError::usage("asset ids must be unique"));
        }
        let upper = match &mut slot {
            Some(slot) => slot.figure(asset, "upper", &id, 1)?,
            None => s::rational(s::required(asset, "upper")?, "upper")?,
        };
        capacities.push(upper.into());
        asset_names.push(id);
    }
    let mut disclosures = Vec::new();
    ids.clear();
    for disclosure in s::array(s::required(value, "disclosures")?, "disclosures")? {
        let always = ["id", "coefficients", "value", "noise_variance", "provenance_cluster", "scope_evidence"];
        s::object(disclosure, "disclosure", &fields(&always))?;
        let id = identifier(disclosure, "id")?;
        if !ids.insert(id.clone()) {
            return Err(CliError::usage("disclosure ids must be unique, including separately named copies"));
        }
        identifier(disclosure, "scope_evidence")?;
        let (total, noise) = match &mut slot {
            Some(slot) => {
                (slot.figure(disclosure, "value", &id, 1)?, slot.figure(disclosure, "noise_variance", &id, 2)?)
            }
            None => (
                s::rational(s::required(disclosure, "value")?, "value")?,
                s::rational(s::required(disclosure, "noise_variance")?, "noise_variance")?,
            ),
        };
        disclosures.push(Disclosure {
            coefficients: vector(disclosure, "coefficients")?.into_iter().map(Into::into).collect(),
            value: total.into(),
            noise_var: noise.into(),
            cluster: s::hash(s::required(disclosure, "provenance_cluster")?, "provenance_cluster")?,
        });
    }
    let problem = Problem { capacities, disclosures };
    let mut queries = Vec::new();
    ids.clear();
    for functional in s::array(s::required(value, "functionals")?, "functionals")? {
        s::object(functional, "functional", &["id", "coefficients"])?;
        let id = identifier(functional, "id")?;
        if !ids.insert(id.clone()) {
            return Err(CliError::usage("functional ids must be unique"));
        }
        let coefficients: Vec<_> = vector(functional, "coefficients")?.into_iter().map(Into::into).collect();
        // Validate all queries before doing any optimization.
        problem.bound_model(&coefficients).map_err(error)?;
        queries.push((id, coefficients));
    }
    let budget = u32::try_from(s::integer(s::required(value, "max_pivots_per_endpoint")?, "max_pivots_per_endpoint")?)
        .map_err(|_| CliError::usage("max_pivots_per_endpoint must be a nonnegative u32"))?;
    if queries.is_empty()
        || queries.len() > 32
        || budget > 4096
        || u64::from(budget) * 2 * queries.len() as u64 > 16_384
    {
        return Err(CliError::domain(
            RefusalCode::SolverInputRefused,
            "require 1..=32 functionals, at most 4096 pivots per endpoint and at most 16384 total requested pivots",
        ));
    }
    let model = problem.bound_model(&queries[0].1).map_err(error)?;
    let rows = row_names(&model, &asset_names);
    let constraints = rows
        .iter()
        .zip(&model.minimum.rows)
        .map(|(name, row)| {
            Json::obj(vec![
                ("id", Json::str(name)),
                ("coefficients", quantities(&row.a)),
                ("upper_bound", exact(row.limit)),
            ])
        })
        .collect();
    let mut results = Vec::new();
    let mut degraded = None;
    for (id, coefficients) in queries {
        let outcome = problem.bounds_with_budget(&coefficients, budget).map_err(error)?;
        let mut fields = vec![
            ("id", Json::str(&id)),
            ("coefficients", quantities(&coefficients.iter().map(|x| (*x).into()).collect::<Vec<_>>())),
            ("posterior_contraction", Json::Null),
            ("empirical_calibration", Json::str("NotAssessed")),
        ];
        match outcome {
            BoundsOutcome::Certified(result) => fields.extend([
                ("state", Json::str("CertifiedBounds")),
                (
                    "interval",
                    Json::obj(vec![
                        ("lower", exact(result.lower.into())),
                        ("upper", exact(result.upper.into())),
                        ("semantics", Json::str("ExactFeasibleSet")),
                    ]),
                ),
                ("data_identifiability", status(&result.identifiability)),
                ("minimum_certificate", proof(&result.minimum, &asset_names, &rows)),
                ("negative_maximum_certificate", proof(&result.maximum, &asset_names, &rows)),
            ]),
            BoundsOutcome::Infeasible { certificate } => fields.extend([
                ("state", Json::str("InfeasibleCertified")),
                ("refusal", Json::str("FCONC-REF-454")),
                ("interval", Json::Null),
                ("data_identifiability", Json::Null),
                ("certificate", proof(&certificate, &asset_names, &rows)),
            ]),
            BoundsOutcome::Incomplete { minimum, maximum } => {
                degraded = Some(BUDGET_REASON);
                let feasible = [&minimum, &maximum].iter().any(|p| {
                    matches!(
                        p,
                        BoundProgress::Certified(Certificate::Optimal { .. })
                            | BoundProgress::Budget { incumbent: Some(_) }
                    )
                });
                fields.extend([
                    ("state", Json::str("Incomplete")),
                    ("refusal", Json::str("FCONC-REF-451")),
                    ("feasibility", Json::str(if feasible { "VerifiedFeasible" } else { "NotEstablished" })),
                    ("interval", Json::Null),
                    ("data_identifiability", Json::Null),
                    ("minimum", progress(&minimum, &asset_names, &rows)),
                    ("negative_maximum", progress(&maximum, &asset_names, &rows)),
                ]);
            }
        }
        results.push(Json::obj(fields));
    }
    let years = slot.as_ref().map_or(Json::Null, |slot| {
        let year = |year: Option<&u16>| year.map_or(Json::Null, |year| Json::Str(year.to_string()));
        Json::Arr(vec![year(slot.years.iter().min()), year(slot.years.iter().max())])
    });
    let output = Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("basis", s::required(value, "basis")?.clone()),
        ("assets", s::required(value, "assets")?.clone()),
        ("supplied_disclosures", s::required(value, "disclosures")?.clone()),
        (
            "fitted_provenance_clusters",
            Json::Arr(model.provenance_clusters.iter().map(|h| Json::Str(h.to_hex())).collect()),
        ),
        ("constraints", Json::Arr(constraints)),
        ("implicit_nonnegativity", Json::Bool(true)),
        ("max_pivots_per_endpoint", Json::Str(budget.to_string())),
        ("results", Json::Arr(results)),
        ("capacity_years", years),
        ("limitation", Json::str(if slot.is_some() { CAPACITY_LIMITATION } else { LIMITATION })),
    ]);
    Ok((VerbOutput::TwinBounds(JsonDocument(output)), degraded))
}
