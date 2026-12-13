//! Reconcile a supplied plant period without modifying ticket or stock evidence.
use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::units::Rational;
use fconc_core::yield_audit::calibration::{self, CalibrationAudit, CheckPoint, Estimate, ScaleCurve};
use fconc_core::yield_audit::{self, Bounds, Direction, Load, LoadYield, Stock, Support, WeighedCement};
use std::collections::BTreeMap;

fn text(value: &Json, key: &str) -> Result<String, CliError> {
    Ok(s::text(s::required(value, key)?, key)?.to_owned())
}

fn quantity(value: &Json, key: &str) -> Result<Rational, CliError> {
    s::rational(s::required(value, key)?, key)
}

fn time(value: &Json, key: &str) -> Result<i64, CliError> {
    i64::try_from(s::integer(s::required(value, key)?, key)?)
        .map_err(|_| CliError::usage(format!("{key} exceeds the supported microsecond range")))
}

fn bounds(value: &Json, key: &str) -> Result<Bounds, CliError> {
    let v = s::required(value, key)?;
    s::object(v, key, &["low", "high"])?;
    Ok(Bounds { low: quantity(v, "low")?, high: quantity(v, "high")? })
}

fn support(v: &Json) -> Result<Support, CliError> {
    s::object(v, "support", &["plant", "silo", "start_us", "end_us"])?;
    Ok(Support {
        plant: text(v, "plant")?,
        silo: text(v, "silo")?,
        start_us: time(v, "start_us")?,
        end_us: time(v, "end_us")?,
    })
}

fn load(v: &Json) -> Result<Load, CliError> {
    s::object(
        v,
        "load",
        &[
            "id",
            "batched_us",
            "gross_lb",
            "tare_lb",
            "components",
            "design_cement_lb",
            "ticketed_yd3",
            "measured_pcf",
            "reference_pcf",
        ],
    )?;
    let mut components_lb = BTreeMap::new();
    for row in s::array(s::required(v, "components")?, "components")? {
        s::object(row, "component", &["id", "lb"])?;
        if components_lb.insert(text(row, "id")?, quantity(row, "lb")?).is_some() {
            return Err(CliError::usage("a component id appears more than once in a load"));
        }
    }
    Ok(Load {
        id: text(v, "id")?,
        batched_us: time(v, "batched_us")?,
        gross_lb: quantity(v, "gross_lb")?,
        tare_lb: quantity(v, "tare_lb")?,
        components_lb,
        design_cement_lb: quantity(v, "design_cement_lb")?,
        ticketed_yd3: quantity(v, "ticketed_yd3")?,
        measured_pcf: quantity(v, "measured_pcf")?,
        reference_pcf: quantity(v, "reference_pcf")?,
    })
}

fn stock(v: &Json) -> Result<Stock, CliError> {
    s::object(v, "stock", &["opening_lb", "closing_lb", "receipts_lb", "other_withdrawals_lb"])?;
    Ok(Stock {
        opening_lb: bounds(v, "opening_lb")?,
        closing_lb: bounds(v, "closing_lb")?,
        receipts_lb: quantity(v, "receipts_lb")?,
        other_withdrawals_lb: quantity(v, "other_withdrawals_lb")?,
    })
}

fn weighed(v: &Json) -> Result<WeighedCement, CliError> {
    s::object(v, "weighed_cement", &["evidence", "instrument", "support", "load_ids", "net_lb"])?;
    let load_ids = s::array(s::required(v, "load_ids")?, "load_ids")?
        .iter()
        .map(|id| s::text(id, "load id").map(str::to_owned))
        .collect::<Result<_, _>>()?;
    Ok(WeighedCement {
        evidence: text(v, "evidence")?,
        instrument: text(v, "instrument")?,
        support: support(s::required(v, "support")?)?,
        load_ids,
        net_lb: bounds(v, "net_lb")?,
    })
}

fn exact(x: Rational) -> Json {
    Json::obj(vec![("numerator", Json::Str(x.num().to_string())), ("denominator", Json::Str(x.den().to_string()))])
}

fn range(x: Bounds) -> Json {
    Json::obj(vec![("low", exact(x.low)), ("high", exact(x.high))])
}

fn comparison(x: Bounds) -> Json {
    let direction = match x.direction() {
        Direction::Above => "Above",
        Direction::Below => "Below",
        Direction::Equal => "Equal",
        Direction::NonIdentifiable => "NonIdentifiable",
    };
    Json::obj(vec![("difference_lb", range(x)), ("direction", Json::str(direction))])
}

fn yield_row(raw: &Json, result: &LoadYield) -> Json {
    Json::obj(vec![
        ("observations", raw.clone()),
        ("batch_lb", exact(result.batch_lb)),
        ("indicated_components_lb", exact(result.indicated_components_lb)),
        ("net_minus_components_lb", exact(result.mass_residual_lb)),
        ("measured_yd3", exact(result.measured_yd3)),
        ("reference_yd3", exact(result.reference_yd3)),
        ("reference_minus_measured_yd3", exact(result.density_difference_yd3)),
        ("ticket_minus_measured_yd3", exact(result.ticket_shortage_yd3)),
        ("relative_yield", exact(result.relative_yield)),
    ])
}

fn scale_curve(v: &Json) -> Result<ScaleCurve, CliError> {
    s::object(
        v,
        "calibration",
        &[
            "id",
            "plant",
            "scale",
            "checked_us",
            "valid_from_us",
            "valid_until_us",
            "capacity_lb",
            "test_weights_lb",
            "error_lb",
            "drift_lb_per_day",
            "points",
        ],
    )?;
    let mut points = Vec::new();
    for p in s::array(s::required(v, "points")?, "checkweight points")? {
        s::object(p, "checkweight", &["applied_lb", "indicated_lb", "substitution_ref"])?;
        points.push(CheckPoint {
            applied_lb: quantity(p, "applied_lb")?,
            indicated_lb: quantity(p, "indicated_lb")?,
            substitution_ref: p
                .get("substitution_ref")
                .map(|x| s::text(x, "substitution_ref").map(str::to_owned))
                .transpose()?,
        });
    }
    Ok(ScaleCurve {
        id: text(v, "id")?,
        plant: text(v, "plant")?,
        scale: text(v, "scale")?,
        checked_us: time(v, "checked_us")?,
        valid_from_us: time(v, "valid_from_us")?,
        valid_until_us: time(v, "valid_until_us")?,
        capacity_lb: quantity(v, "capacity_lb")?,
        test_weights_lb: quantity(v, "test_weights_lb")?,
        error_lb: quantity(v, "error_lb")?,
        drift_lb_per_day: quantity(v, "drift_lb_per_day")?,
        points,
    })
}

fn calibrated_report(raw_curves: &Json, audit: CalibrationAudit) -> Json {
    let loads = audit
        .loads
        .iter()
        .map(|row| {
            let result = match &row.estimate {
                Estimate::Supported { nominal_lb, net_lb } => Json::obj(vec![
                    ("state", Json::str("Supported")),
                    ("nominal_lb", exact(*nominal_lb)),
                    ("cement_lb", range(*net_lb)),
                ]),
                Estimate::Unverified(reason) => Json::obj(vec![
                    ("state", Json::str("Unverified")),
                    ("refusal", Json::str("FCONC-REF-110")),
                    ("reason", Json::str(reason)),
                ]),
            };
            Json::obj(vec![
                ("load", Json::str(&row.load)),
                ("curve", row.curve.as_deref().map(Json::str).unwrap_or(Json::Null)),
                ("result", result),
            ])
        })
        .collect();
    let totals = match audit.period {
        None => Json::Null,
        Some(p) => Json::obj(vec![
            ("cement_lb", range(p.cement_lb)),
            ("indicated_minus_calibrated", comparison(p.indicated_minus_calibrated_lb)),
            ("calibrated_minus_design", comparison(p.calibrated_minus_design_lb)),
            ("stock_minus_calibrated", comparison(p.stock_minus_calibrated_lb)),
            ("weighed_minus_calibrated", p.weighed_minus_calibrated_lb.map(comparison).unwrap_or(Json::Null)),
            (
                "weighing_agreement",
                p.weighed_minus_calibrated_lb
                    .map(|difference| match difference.direction() {
                        Direction::Above | Direction::Below => Json::str("Disjoint"),
                        Direction::Equal | Direction::NonIdentifiable => Json::str("Overlap"),
                    })
                    .unwrap_or(Json::Null),
            ),
        ]),
    };
    Json::obj(vec![("curves", raw_curves.clone()), ("loads", Json::Arr(loads)), ("totals", totals)])
}

pub(super) fn replay(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    let v = &input.value;
    s::object(v, "audit", &["schema", "support", "batch_scale", "stock", "loads", "weighed_cement", "calibrations"])?;
    if s::text(s::required(v, "schema")?, "schema")? != "fconc.yield.audit.v1" {
        return Err(CliError::usage("expected fconc.yield.audit.v1"));
    }
    let raw_loads = s::array(s::required(v, "loads")?, "loads")?;
    let loads = raw_loads.iter().map(load).collect::<Result<Vec<_>, _>>()?;
    let evidence = match v.get("weighed_cement") {
        None | Some(Json::Null) => None,
        Some(e) => Some(weighed(e)?),
    };
    let support = support(s::required(v, "support")?)?;
    let scale = text(v, "batch_scale")?;
    let stock = stock(s::required(v, "stock")?)?;
    let (audit, calibration) = match v.get("calibrations") {
        None | Some(Json::Null) => (yield_audit::reconcile(&support, &scale, &loads, &stock, evidence.as_ref())?, None),
        Some(raw) => {
            let curves = s::array(raw, "calibrations")?.iter().map(scale_curve).collect::<Result<Vec<_>, _>>()?;
            let (audit, c) =
                calibration::reconcile_with_curves(&support, &scale, &loads, &stock, evidence.as_ref(), &curves)?;
            (audit, Some((raw, c)))
        }
    };
    let separation = if let Some(r) = &audit.separated {
        Json::obj(vec![
            ("evidence", s::required(v, "weighed_cement")?.clone()),
            ("indication_minus_weighed", comparison(r.indication_minus_weighed_lb)),
            ("weighed_minus_design", comparison(r.weighed_minus_design_lb)),
            ("stock_minus_weighed", comparison(r.stock_minus_weighed_lb)),
        ])
    } else if let Some(p) = calibration.as_ref().and_then(|(_, c)| c.period.as_ref()) {
        Json::obj(vec![
            ("state", Json::str("CheckweightEstimate")),
            ("indicated_minus_calibrated", comparison(p.indicated_minus_calibrated_lb)),
            ("calibrated_minus_design", comparison(p.calibrated_minus_design_lb)),
        ])
    } else {
        Json::obj(vec![
            ("state", Json::str("NonIdentifiable")),
            (
                "next_action",
                Json::str("Supply independent weighed cement with matching plant, silo, period and load coverage."),
            ),
        ])
    };
    let mut period = vec![
        ("support", s::required(v, "support")?.clone()),
        ("batch_scale", s::required(v, "batch_scale")?.clone()),
        ("stock", s::required(v, "stock")?.clone()),
        ("indicated_cement_lb", exact(audit.indicated_cement_lb)),
        ("design_cement_lb", exact(audit.design_cement_lb)),
        ("indicated_minus_design_lb", exact(audit.indicated_minus_design_lb)),
        ("stock_use_lb", range(audit.stock_use_lb)),
        ("stock_minus_indicated_lb", range(audit.stock_minus_indicated_lb)),
        ("separation", separation),
    ];
    if let Some((raw, c)) = calibration {
        period.push(("calibration", calibrated_report(raw, c)));
    }
    Ok(VerbOutput::YieldAudit(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("loads", Json::Arr(raw_loads.iter().zip(&audit.yields).map(|(raw, y)| yield_row(raw, y)).collect())),
        ("period", Json::obj(period)),
        (
            "limitation",
            Json::str(
                "Exact arithmetic on supplied observations and uncertainty bounds. The independent weighing covers cement entering the named loads. Instrument identity and calibration are caller-supplied. A discrepancy alone cannot establish its cause.",
            ),
        ),
    ]))))
}
