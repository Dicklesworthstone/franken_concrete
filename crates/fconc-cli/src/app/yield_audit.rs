//! Reconcile a supplied plant period without modifying ticket or stock evidence.
use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::units::Rational;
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

pub(super) fn replay(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    let v = &input.value;
    s::object(v, "audit", &["schema", "support", "batch_scale", "stock", "loads", "weighed_cement"])?;
    if s::text(s::required(v, "schema")?, "schema")? != "fconc.yield.audit.v1" {
        return Err(CliError::usage("expected fconc.yield.audit.v1"));
    }
    let raw_loads = s::array(s::required(v, "loads")?, "loads")?;
    let loads = raw_loads.iter().map(load).collect::<Result<Vec<_>, _>>()?;
    let evidence = match v.get("weighed_cement") {
        None | Some(Json::Null) => None,
        Some(e) => Some(weighed(e)?),
    };
    let audit = yield_audit::reconcile(
        &support(s::required(v, "support")?)?,
        &text(v, "batch_scale")?,
        &loads,
        &stock(s::required(v, "stock")?)?,
        evidence.as_ref(),
    )?;
    let separation = if let Some(r) = &audit.separated {
        Json::obj(vec![
            ("evidence", s::required(v, "weighed_cement")?.clone()),
            ("indication_minus_weighed", comparison(r.indication_minus_weighed_lb)),
            ("weighed_minus_design", comparison(r.weighed_minus_design_lb)),
            ("stock_minus_weighed", comparison(r.stock_minus_weighed_lb)),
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
    let period = Json::obj(vec![
        ("support", s::required(v, "support")?.clone()),
        ("batch_scale", s::required(v, "batch_scale")?.clone()),
        ("stock", s::required(v, "stock")?.clone()),
        ("indicated_cement_lb", exact(audit.indicated_cement_lb)),
        ("design_cement_lb", exact(audit.design_cement_lb)),
        ("indicated_minus_design_lb", exact(audit.indicated_minus_design_lb)),
        ("stock_use_lb", range(audit.stock_use_lb)),
        ("stock_minus_indicated_lb", range(audit.stock_minus_indicated_lb)),
        ("separation", separation),
    ]);
    Ok(VerbOutput::YieldAudit(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("loads", Json::Arr(raw_loads.iter().zip(&audit.yields).map(|(raw, y)| yield_row(raw, y)).collect())),
        ("period", period),
        (
            "limitation",
            Json::str(
                "Exact arithmetic on supplied observations and uncertainty bounds. The independent weighing covers cement entering the named loads. Instrument identity and calibration are caller-supplied. A discrepancy alone cannot establish its cause.",
            ),
        ),
    ]))))
}
