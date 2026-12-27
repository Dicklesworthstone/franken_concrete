//! `fconc yield causes` (plan §12.3, GATE-YIELD-PLANT-01): which cause fits a plant's cement and water differences.

use super::gym::{num, or_null};
use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::units::Rational;
use fconc_core::yield_audit::calibration::CheckPoint;
use fconc_core::yield_causes::{
    Cause, DrawDown, Finding, Fresh, FreshTest, Metered, Range, Reading, Records, Report, ScaleTest, Seen, State,
    causes, percent,
};
use fconc_ledger::register::from_utc;

const LIMITATION: &str = "This weighs records that you supplied against each other; nobody has checked them. A pattern in silo readings fits several causes, so a cause is Shown only by the measurement that separates it, and only as well as that measurement was made. The ranges hold 99 times in 100 if the errors of the readings are independent, and about 94 times if they last for days. A level sensor that drifts through the period looks like a scale that is off or like short deliveries. A test shows the scale of its day. What is said of the other days, and of the dosing with them, takes for granted that no second fault, such as short deliveries or a drifting level sensor, cancels the scale's own in the readings. NotSeen is no proof that nothing is wrong: the cause may be small, or another one may cancel it, as a scale that shows too much cancels short deliveries.";

const DAY_US: i64 = 86_400_000_000;

fn text<'a>(value: &'a Json, key: &str) -> Result<&'a str, CliError> {
    let text = s::text(s::required(value, key)?, key)?;
    if text.trim().is_empty() {
        return Err(CliError::usage(format!("{key} must not be empty")));
    }
    Ok(text)
}

/// A field that may be left out or null.
fn given<'a>(value: &'a Json, key: &str) -> Option<&'a Json> {
    value.get(key).filter(|value| **value != Json::Null)
}

fn number(value: &Json, key: &str) -> Result<Rational, CliError> {
    s::rational(s::required(value, key)?, key)
}

fn day(value: &Json, key: &str) -> Result<i64, CliError> {
    let day = text(value, key)?;
    from_utc(&format!("{day}T00:00:00Z"))
        .map(|at| at.div_euclid(DAY_US))
        .ok_or_else(|| CliError::usage(format!("{key} must be a day of the calendar like 2026-09-01, not {day:?}")))
}

fn reading((at, row): (usize, &Json)) -> Result<Reading, CliError> {
    let context = format!("readings[{at}]");
    let zero = Rational::integer(0);
    if at == 0 {
        s::object(row, &context, &["day", "stock_lb"])?;
        let (day, stock_lb) = (day(row, "day")?, number(row, "stock_lb")?);
        return Ok(Reading { day, stock_lb, received_lb: zero, other_lb: zero, batched_lb: zero, designed_lb: zero });
    }
    s::object(row, &context, &["day", "stock_lb", "received_lb", "other_lb", "batched_lb", "designed_lb"])?;
    Ok(Reading {
        day: day(row, "day")?,
        stock_lb: number(row, "stock_lb")?,
        received_lb: number(row, "received_lb")?,
        other_lb: given(row, "other_lb").map_or(Ok(zero), |other| s::rational(other, "other_lb"))?,
        batched_lb: number(row, "batched_lb")?,
        designed_lb: number(row, "designed_lb")?,
    })
}

fn scale_test(v: &Json) -> Result<ScaleTest, CliError> {
    let fields = [
        "day",
        "evidence",
        "adjusted_in_period",
        "same_on",
        "capacity_lb",
        "test_weights_lb",
        "error_lb",
        "batches_from_lb",
        "batches_to_lb",
        "points",
    ];
    s::object(v, "scale_test", &fields)?;
    let Json::Bool(adjusted_in_period) = s::required(v, "adjusted_in_period")? else {
        return Err(CliError::usage("adjusted_in_period must be true or false"));
    };
    let point = |point: &Json| {
        s::object(point, "scale_test.points[]", &["applied_lb", "indicated_lb", "substitution_ref"])?;
        Ok::<_, CliError>(CheckPoint {
            applied_lb: number(point, "applied_lb")?,
            indicated_lb: number(point, "indicated_lb")?,
            substitution_ref: given(point, "substitution_ref")
                .map(|text| s::text(text, "substitution_ref").map(str::to_owned))
                .transpose()?,
        })
    };
    Ok(ScaleTest {
        day: day(v, "day")?,
        adjusted_in_period: *adjusted_in_period,
        same_on: given(v, "same_on").map(|_| day(v, "same_on")).transpose()?,
        evidence: text(v, "evidence")?.to_owned(),
        capacity_lb: number(v, "capacity_lb")?,
        test_weights_lb: number(v, "test_weights_lb")?,
        error_lb: number(v, "error_lb")?,
        batches_from_lb: number(v, "batches_from_lb")?,
        batches_to_lb: number(v, "batches_to_lb")?,
        points: s::array(s::required(v, "points")?, "points")?.iter().map(point).collect::<Result<_, _>>()?,
    })
}

fn draw_down(v: &Json) -> Result<DrawDown, CliError> {
    let fields = ["day", "evidence", "before_lb", "after_lb", "reading_error_lb", "weighed_lb", "weighed_error_lb"];
    s::object(v, "draw_down", &fields)?;
    Ok(DrawDown {
        day: day(v, "day")?,
        evidence: text(v, "evidence")?.to_owned(),
        before_lb: number(v, "before_lb")?,
        after_lb: number(v, "after_lb")?,
        reading_error_lb: number(v, "reading_error_lb")?,
        weighed_lb: number(v, "weighed_lb")?,
        weighed_error_lb: number(v, "weighed_error_lb")?,
    })
}

fn fresh_test(v: &Json) -> Result<FreshTest, CliError> {
    let weighed = ["pcf", "air_percent", "airfree_pcf"];
    let counted = ["metered_gal_per_yd3", "metered_error_gal_per_yd3"];
    let own = ["day", "load", "ticket_gal_per_yd3"];
    let fields: Vec<&str> = own.into_iter().chain(counted).chain(weighed).collect();
    s::object(v, "fresh_tests[]", &fields)?;
    text(v, "load")?;
    let fresh = if weighed.iter().any(|key| given(v, key).is_some()) {
        Some(Fresh {
            pcf: number(v, "pcf")?,
            air_percent: number(v, "air_percent")?,
            airfree_pcf: number(v, "airfree_pcf")?,
        })
    } else {
        None
    };
    let metered = if counted.iter().any(|key| given(v, key).is_some()) {
        Some(Metered { gal_per_yd3: number(v, counted[0])?, error_gal_per_yd3: number(v, counted[1])? })
    } else {
        None
    };
    Ok(FreshTest { day: day(v, "day")?, ticket_gal_per_yd3: number(v, "ticket_gal_per_yd3")?, fresh, metered })
}

fn seen(seen: Seen) -> Json {
    Json::str(match seen {
        Seen::Above => "Above",
        Seen::Below => "Below",
        Seen::No => "No",
    })
}

fn share(finding: Option<&Finding>) -> Json {
    finding.map_or(Json::Null, |found| {
        Json::obj(vec![
            ("percent", Json::Str(percent(&found.best))),
            ("low", Json::Str(percent(&found.range.low))),
            ("high", Json::Str(percent(&found.range.high))),
            ("seen", seen(found.seen)),
            ("least_percent", Json::Str(percent(&found.least))),
        ])
    })
}

fn gallons(finding: Option<&Finding>) -> Json {
    finding.map_or(Json::Null, |found| {
        Json::obj(vec![
            ("gal_per_yd3", Json::Str(found.best.decimal(1))),
            ("low", Json::Str(found.range.low.decimal(1))),
            ("high", Json::Str(found.range.high.decimal(1))),
            ("seen", seen(found.seen)),
            ("least_gal_per_yd3", Json::Str(found.least.decimal(1))),
        ])
    })
}

fn measured(range: Option<&Range>) -> Json {
    range.map_or(Json::Null, |range| {
        Json::obj(vec![("low", Json::Str(percent(&range.low))), ("high", Json::Str(percent(&range.high)))])
    })
}

fn pounds(value: Rational) -> Json {
    Json::Str(fconc_core::wide_lp::Long::from(value).decimal(0))
}

fn cause((cause, state): (Cause, State)) -> Json {
    let (name, what, settled_by) = match cause {
        Cause::Scale => (
            "scale",
            "The batch scale shows more or less cement than it weighs out.",
            "`scale_test`: test weights of a tenth of the scale's capacity or more, over the weights of its batches. A second test at the other end of the period (`same_on`) shows that the scale was the same then too",
        ),
        Cause::DeliveriesOrLosses => (
            "deliveries_or_losses",
            "Deliveries do not weigh what their tickets say, cement leaves the silo past the scale, or the level sensor drifts.",
            "`scale_test` first, which takes the scale out; then check-weigh the delivery trucks, and compare the level sensor with an empty or full silo",
        ),
        Cause::Silo => (
            "silo",
            "The cement in the silo is lighter or heavier than its level is taken for.",
            "`draw_down`: cement drawn out of the silo and weighed, between two readings",
        ),
        Cause::Dosing => (
            "dosing",
            "The batches really get more or less cement than the mix designs ask for.",
            "`scale_test`: only a tested scale tells what went in. With one test the readings must agree with it; `same_on` makes it sharper",
        ),
        Cause::FieldWater => (
            "field_water",
            "Water went into tested loads after batching and stands on no ticket.",
            "`metered_gal_per_yd3` in every tested load: what the truck's water meter counted into the drum. To rule water out, the weight of the concrete as well, on enough days that it leaves room for no more than 2 gallons",
        ),
    };
    let state = match state {
        State::Shown => "Shown",
        State::RuledOut => "RuledOut",
        State::Indeterminate => "Indeterminate",
        State::NotSeen => "NotSeen",
        State::Unknown => "Unknown",
    };
    Json::obj(vec![
        ("cause", Json::str(name)),
        ("state", Json::str(state)),
        ("what", Json::str(what)),
        ("settled_by", Json::str(settled_by)),
    ])
}

/// `fconc yield causes`.
pub(super) fn run(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    let v = &input.value;
    let fields = [
        "schema",
        "plant",
        "silo",
        "batch_scale",
        "cement_usd_per_ton",
        "readings",
        "scale_test",
        "draw_down",
        "fresh_tests",
    ];
    s::object(v, "input", &fields)?;
    if text(v, "schema")? != "fconc.yield.causes.v1" {
        return Err(CliError::usage("expected fconc.yield.causes.v1"));
    }
    let names = ["plant", "silo", "batch_scale"].map(|key| text(v, key).map(|name| (key, Json::str(name))));
    let rows = s::array(s::required(v, "readings")?, "readings")?;
    let tests = given(v, "fresh_tests").map_or(Ok(&[][..]), |tests| s::array(tests, "fresh_tests"))?;
    let readings = rows.iter().enumerate().map(reading).collect::<Result<Vec<_>, _>>()?;
    let days = match (rows.first(), rows.last()) {
        (Some(first), Some(last)) => [text(first, "day")?, text(last, "day")?],
        _ => return Err(CliError::usage("readings must not be empty")),
    };
    let records = Records {
        plant: text(v, "plant")?.trim().to_owned(),
        period: days.join(" to "),
        readings,
        scale_test: given(v, "scale_test").map(scale_test).transpose()?,
        draw_down: given(v, "draw_down").map(draw_down).transpose()?,
        fresh_tests: tests.iter().map(fresh_test).collect::<Result<_, _>>()?,
    };
    let price = given(v, "cement_usd_per_ton").map(|price| s::rational(price, "cement_usd_per_ton")).transpose()?;
    if price.is_some_and(|price| price <= Rational::integer(0)) {
        return Err(CliError::usage("cement_usd_per_ton must be above 0"));
    }
    let report = causes(&records)?;
    let mut out = vec![("scope", Json::str("Sim")), ("input_digest", Json::Str(input.digest.to_hex()))];
    for name in names {
        out.push(name?);
    }
    out.push(("causes", Json::Arr(report.causes.into_iter().map(cause).collect())));
    out.push((
        "period",
        Json::obj(vec![
            ("from", Json::str(days[0])),
            ("to", Json::str(days[1])),
            ("days", num(records.readings[records.readings.len() - 1].day - records.readings[0].day)),
            ("readings", num(records.readings.len())),
        ]),
    ));
    out.extend(answer(&report, price)?);
    out.push(("limitation", Json::str(LIMITATION)));
    Ok(VerbOutput::YieldCauses(JsonDocument(Json::obj(out))))
}

fn answer(report: &Report, price: Option<Rational>) -> Result<Vec<(&'static str, Json)>, CliError> {
    let totals = &report.totals;
    let excess = totals.used_lb.checked_sub(totals.designed_lb)?;
    let usd = price.map(|price| excess.checked_mul(price)?.checked_div(Rational::integer(2_000))).transpose()?;
    let patterns = report.patterns.as_ref();
    let water = report.water.as_ref().map_or(Json::Null, |water| {
        Json::obj(vec![
            ("tests", num(water.tests)),
            ("by_weight", gallons(water.by_weight.as_ref())),
            ("metered_loads", num(water.metered)),
            ("loads_over", num(water.over)),
            ("metered_gal_per_yd3", or_null(water.metered_mean.as_ref().map(|mean| mean.decimal(1)))),
            ("not_metered", gallons(water.not_metered.as_ref())),
        ])
    });
    let noise = report.noise.as_ref().map_or(Json::Null, |noise| {
        Json::obj(vec![
            ("noise_percent", Json::Str(percent(&noise.likeliest.into()))),
            ("at_least_percent", Json::Str(percent(&noise.at_least.into()))),
            ("attribution", Json::str(if noise.refused { "refused" } else { "allowed" })),
        ])
    });
    let dosing = report.dosing.as_ref();
    Ok(vec![
        (
            "totals",
            Json::obj(vec![
                ("received_lb", pounds(totals.received_lb)),
                ("other_lb", pounds(totals.other_lb)),
                ("batched_lb", pounds(totals.batched_lb)),
                ("designed_lb", pounds(totals.designed_lb)),
                ("stock_change_lb", pounds(totals.stock_change_lb)),
                ("used_lb", pounds(totals.used_lb)),
                ("batched_less_used_lb", pounds(totals.batched_lb.checked_sub(totals.used_lb)?)),
                ("used_less_designed_lb", pounds(excess)),
                ("used_less_designed_usd", usd.map_or(Json::Null, pounds)),
            ]),
        ),
        (
            "readings",
            patterns.map_or(Json::Null, |found| {
                Json::obj(vec![
                    ("error_lb", Json::Str(found.error_lb.decimal(0))),
                    ("lasting", Json::Str(found.lasting.decimal(2))),
                ])
            }),
        ),
        ("with_batching", share(patterns.map(|found| &found.with_batching))),
        ("with_stock", share(patterns.and_then(|found| found.with_stock.as_ref()))),
        ("scale_test", measured(report.scale.as_ref())),
        ("draw_down", measured(report.density.as_ref())),
        (
            "dosing",
            Json::obj(vec![
                ("batched_percent", Json::Str(percent(&report.batched_over_designed))),
                ("low", or_null(dosing.map(|range| percent(&range.low)))),
                ("high", or_null(dosing.map(|range| percent(&range.high)))),
            ]),
        ),
        ("water", water),
        ("noise_rule", noise),
    ])
}
