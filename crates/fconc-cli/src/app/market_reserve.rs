//! Simulate the two competing uses of a paid plant-capacity option.
use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::money::{Currency, Money, PriceBasis, PriceYear};
use fconc_core::reservation::market::{self, BreakEven, PlantWindow, Position, Terms};
use fconc_core::reservation::{Holder, Status};
use fconc_core::time::{ConcreteTime, Interval};
use fconc_core::units::Rational;
use std::cmp::Ordering;

fn exact(value: Rational) -> Json {
    Json::obj(vec![
        ("numerator", Json::Str(value.num().to_string())),
        ("denominator", Json::Str(value.den().to_string())),
    ])
}

fn money(value: &Money) -> Result<Json, CliError> {
    Ok(exact(market::major(value)?))
}

fn instant(value: &Json, key: &str) -> Result<ConcreteTime, CliError> {
    i64::try_from(s::integer(s::required(value, key)?, key)?)
        .map(ConcreteTime)
        .map_err(|_| CliError::usage(format!("{key} exceeds i64 microseconds")))
}

fn window(value: &Json) -> Result<PlantWindow, CliError> {
    s::object(
        value,
        "plant_window",
        &["resource", "volume_yd3", "offered_at_us", "exercise_at_us", "expires_us", "start_us", "end_us"],
    )?;
    Ok(PlantWindow {
        plant: s::text(s::required(value, "resource")?, "resource")?.to_string(),
        volume_yd3: u64::try_from(s::integer(s::required(value, "volume_yd3")?, "volume_yd3")?)
            .map_err(|_| CliError::usage("volume_yd3 must fit a nonnegative u64"))?,
        offered_at: instant(value, "offered_at_us")?,
        exercise_at: instant(value, "exercise_at_us")?,
        expires: instant(value, "expires_us")?,
        service: Interval::new(instant(value, "start_us")?, instant(value, "end_us")?)
            .map_err(|_| CliError::usage("expected start_us < end_us"))?,
    })
}

fn terms(value: &Json) -> Result<(Terms, u16), CliError> {
    s::object(
        value,
        "terms",
        &[
            "nominal_usd_year",
            "option_fee",
            "credit_on_conversion",
            "gross_delivery_invoice",
            "fulfillment_cost",
            "salvage_margin",
            "firm_margin",
        ],
    )?;
    let year = u16::try_from(s::integer(s::required(value, "nominal_usd_year")?, "nominal_usd_year")?)
        .ok()
        .filter(|y| *y > 0)
        .ok_or_else(|| CliError::usage("nominal_usd_year must be a positive u16"))?;
    let amount = |key| -> Result<Money, CliError> {
        Ok(Money::from_major(
            s::rational(s::required(value, key)?, key)?,
            Currency::Usd,
            PriceYear::Nominal { year },
            PriceBasis::Delivered,
        )?)
    };
    let Json::Bool(credit) = s::required(value, "credit_on_conversion")? else {
        return Err(CliError::usage("credit_on_conversion must be boolean"));
    };
    Ok((
        Terms {
            fee: amount("option_fee")?,
            credit_on_conversion: *credit,
            gross_invoice: amount("gross_delivery_invoice")?,
            fulfillment_cost: amount("fulfillment_cost")?,
            salvage_margin: amount("salvage_margin")?,
            firm_margin: amount("firm_margin")?,
        },
        year,
    ))
}

fn position(state: &Position, volume: u64) -> Json {
    let (order, expires) = match &state.holder {
        Holder::Order(id) => (Json::str(id), Json::Null),
        Holder::Reservation { expires } => (Json::Null, Json::Str(expires.0.to_string())),
    };
    let status = match state.status {
        Status::Reserved => "Reserved",
        Status::Ordered => "Ordered",
        Status::Expired => "Expired",
        Status::Cancelled => "Cancelled",
    };
    Json::obj(vec![
        ("at_us", Json::Str(state.at.0.to_string())),
        ("allocation_id", Json::str(&state.allocation_id)),
        ("status", Json::str(status)),
        ("order", order),
        ("expires_us", expires),
        ("allocated_yd3", Json::Str((volume - state.available_yd3).to_string())),
        ("available_yd3", Json::Str(state.available_yd3.to_string())),
    ])
}

pub(super) fn compare(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    let doc = &input.value;
    s::object(doc, "market reserve", &["schema", "plant_window", "terms", "award_probabilities"])?;
    if s::text(s::required(doc, "schema")?, "schema")? != "fconc.market.reserve.v1" {
        return Err(CliError::usage("expected fconc.market.reserve.v1"));
    }
    let window = window(s::required(doc, "plant_window")?)?;
    let (terms, year) = terms(s::required(doc, "terms")?)?;
    let report = market::compare(&window, &terms)?;
    let probabilities = s::array(s::required(doc, "award_probabilities")?, "award_probabilities")?;
    if probabilities.is_empty() {
        return Err(CliError::usage("supply at least one award probability"));
    }
    let mut valuations = Vec::with_capacity(probabilities.len());
    for p in probabilities {
        let p = s::rational(p, "award_probability")?;
        let value = report.at(p)?;
        let choice = match value.ordering {
            Ordering::Less => "Firm",
            Ordering::Equal => "Tie",
            Ordering::Greater => "Reserve",
        };
        valuations.push(Json::obj(vec![
            ("award_probability", exact(p)),
            ("expected_reserve_margin", exact(value.reserve_margin)),
            ("choice", Json::str(choice)),
        ]));
    }
    let (kind, probability) = match report.break_even()? {
        BreakEven::At(p) => ("At", exact(p)),
        BreakEven::All => ("All", Json::Null),
        BreakEven::None => ("None", Json::Null),
    };
    let volume = window.volume_yd3;
    Ok(VerbOutput::MarketReserve(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("resource", Json::str(&window.plant)),
        ("volume_yd3", Json::Str(volume.to_string())),
        ("nominal_usd_year", Json::Str(year.to_string())),
        (
            "reserved",
            Json::obj(vec![
                ("position", position(&report.reserved, volume)),
                ("nonrefundable_fee_cash", money(&report.fee_cash)?),
                ("delivered_revenue", money(&report.delivered_revenue_at_booking)?),
            ]),
        ),
        (
            "converted",
            Json::obj(vec![
                ("position", position(&report.converted, volume)),
                ("gross_invoice_if_fulfilled", money(&terms.gross_invoice)?),
                ("fee_credit_if_fulfilled", money(&report.invoice_credit)?),
                ("invoice_balance_if_fulfilled", money(&report.invoice_balance)?),
                ("margin_if_fulfilled", money(&report.converted_margin)?),
            ]),
        ),
        (
            "expired",
            Json::obj(vec![
                ("position", position(&report.expired, volume)),
                ("retained_fee_cash", money(&report.fee_cash)?),
                ("salvage_margin", money(&terms.salvage_margin)?),
                ("margin", money(&report.expired_margin)?),
            ]),
        ),
        (
            "firm",
            Json::obj(vec![
                ("position", position(&report.firm, volume)),
                ("margin_if_fulfilled", money(&report.firm_margin)?),
            ]),
        ),
        ("break_even", Json::obj(vec![("kind", Json::str(kind)), ("probability", probability)])),
        ("valuations", Json::Arr(valuations)),
    ]))))
}
