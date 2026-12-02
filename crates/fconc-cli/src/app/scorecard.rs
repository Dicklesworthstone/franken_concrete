//! Strict, read-only paired forecast replay. Caller provenance never becomes counted skill.

use super::CliError;
use super::scenario::{array, integer, load, object, rational, required, text};
use fconc_core::gaterec::json::Json;
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::{Rational, UnitError};
use fconc_ledger::forecast_registry::Quantile;
use fconc_ledger::forecast_registry::scorecard::{
    ForecastPair, PairedScores, PanelDesign, Period, PeriodFrequency, RegisteredQuantiles, RegistrationMetadata,
    ReplayReport, Resolution, ResolutionSpec, Sha256Ref, Target, VintageKind, evaluate,
};
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::VerbOutput;

pub(super) fn replay(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = load(args)?;
    let value = &input.value;
    object(
        value,
        "replay",
        &["schema", "lane", "candidate_protocol", "baseline_protocol", "expected_series", "expected_periods", "pairs"],
    )?;
    if field(value, "schema")? != "FMT-FORECAST-REPLAY-1" {
        return Err(CliError::usage("forecast replay requires schema FMT-FORECAST-REPLAY-1"));
    }
    let design = PanelDesign {
        lane: field(value, "lane")?.to_owned(),
        candidate_protocol: field(value, "candidate_protocol")?.to_owned(),
        baseline_protocol: field(value, "baseline_protocol")?.to_owned(),
        expected_series: array(required(value, "expected_series")?, "expected_series")?
            .iter()
            .map(|value| text(value, "expected_series").map(str::to_owned))
            .collect::<Result<_, _>>()?,
        expected_periods: array(required(value, "expected_periods")?, "expected_periods")?
            .iter()
            .map(|value| Period::parse(text(value, "expected_periods")?).map_err(domain))
            .collect::<Result<_, _>>()?,
    };
    let pairs = array(required(value, "pairs")?, "pairs")?.iter().map(parse_pair).collect::<Result<_, _>>()?;
    let report = evaluate(design, pairs).map_err(domain)?;
    Ok(VerbOutput::ForecastReplay(JsonDocument(encode(&report, &input.digest.to_hex()))))
}

fn domain(error: UnitError) -> CliError {
    CliError::domain(error.refusal_code(), error.to_string())
}

fn field<'a>(value: &'a Json, name: &str) -> Result<&'a str, CliError> {
    text(required(value, name)?, name)
}

fn micros(value: &Json, name: &str) -> Result<i64, CliError> {
    i64::try_from(integer(required(value, name)?, name)?)
        .map_err(|_| CliError::usage(format!("{name} must fit signed 64-bit microseconds")))
}

fn sha(value: &Json, name: &str) -> Result<Sha256Ref, CliError> {
    Sha256Ref::parse(field(value, name)?).map_err(domain)
}

fn parse_target(value: &Json) -> Result<Target, CliError> {
    object(value, "target", &["lane", "series", "period", "measurand", "unit", "support", "source", "vintage"])?;
    Ok(Target {
        lane: field(value, "lane")?.to_owned(),
        series: field(value, "series")?.to_owned(),
        period: Period::parse(field(value, "period")?).map_err(domain)?,
        measurand: field(value, "measurand")?.to_owned(),
        unit: field(value, "unit")?.to_owned(),
        support: field(value, "support")?.to_owned(),
        source: field(value, "source")?.to_owned(),
        vintage: field(value, "vintage")?.to_owned(),
    })
}

fn parse_registration(value: &Json) -> Result<RegisteredQuantiles, CliError> {
    object(
        value,
        "registration",
        &[
            "registration_sha256",
            "author",
            "protocol",
            "build_sha256",
            "target",
            "recorded_at_us",
            "information_cutoff_us",
            "input_available_at_us",
            "horizon_us",
            "quantiles",
        ],
    )?;
    let metadata = RegistrationMetadata {
        registration_sha256: sha(value, "registration_sha256")?,
        author: field(value, "author")?.to_owned(),
        protocol: field(value, "protocol")?.to_owned(),
        build_sha256: sha(value, "build_sha256")?,
        target: parse_target(required(value, "target")?)?,
        recorded_at: ConcreteTime::from_micros(micros(value, "recorded_at_us")?),
        information_cutoff: ConcreteTime::from_micros(micros(value, "information_cutoff_us")?),
        input_available_at: ConcreteTime::from_micros(micros(value, "input_available_at_us")?),
        horizon: Span::from_micros(micros(value, "horizon_us")?),
    };
    let quantiles = array(required(value, "quantiles")?, "quantiles")?
        .iter()
        .map(|value| {
            object(value, "quantile", &["level", "value", "weight"])?;
            Ok(Quantile {
                level: rational(required(value, "level")?, "quantile.level")?,
                value: rational(required(value, "value")?, "quantile.value")?,
                weight: rational(required(value, "weight")?, "quantile.weight")?,
            })
        })
        .collect::<Result<Vec<_>, CliError>>()?;
    RegisteredQuantiles::new(metadata, quantiles).map_err(domain)
}

fn parse_resolution(value: &Json) -> Result<Option<Resolution>, CliError> {
    if value == &Json::Null {
        return Ok(None);
    }
    object(
        value,
        "resolution",
        &["target", "snapshot_sha256", "vintage_kind", "published_at_us", "captured_at_us", "outcome"],
    )?;
    let vintage_kind = match field(value, "vintage_kind")? {
        "FirstPrint" => VintageKind::FirstPrint,
        "Revised" => VintageKind::Revised,
        _ => return Err(CliError::usage("resolution.vintage_kind requires FirstPrint or Revised")),
    };
    Resolution::new(ResolutionSpec {
        target: parse_target(required(value, "target")?)?,
        snapshot_sha256: sha(value, "snapshot_sha256")?,
        vintage_kind,
        published_at: ConcreteTime::from_micros(micros(value, "published_at_us")?),
        captured_at: ConcreteTime::from_micros(micros(value, "captured_at_us")?),
        outcome: rational(required(value, "outcome")?, "resolution.outcome")?,
    })
    .map(Some)
    .map_err(domain)
}

fn parse_pair(value: &Json) -> Result<ForecastPair, CliError> {
    object(value, "pair", &["candidate", "baseline", "resolution"])?;
    ForecastPair::new(
        parse_registration(required(value, "candidate")?)?,
        parse_registration(required(value, "baseline")?)?,
        parse_resolution(required(value, "resolution")?)?,
    )
    .map_err(domain)
}

fn exact(value: Rational, unit: &str) -> Json {
    Json::obj(vec![
        ("numerator", Json::str(&value.num().to_string())),
        ("denominator", Json::str(&value.den().to_string())),
        ("unit", Json::str(unit)),
    ])
}

fn count(value: usize) -> Json {
    Json::str(&value.to_string())
}

fn target(value: &Target) -> Json {
    Json::obj(vec![
        ("lane", Json::str(&value.lane)),
        ("series", Json::str(&value.series)),
        ("period", Json::str(&value.period.to_string())),
        ("measurand", Json::str(&value.measurand)),
        ("unit", Json::str(&value.unit)),
        ("support", Json::str(&value.support)),
        ("source", Json::str(&value.source)),
        ("vintage", Json::str(&value.vintage)),
    ])
}

fn registration(value: &RegisteredQuantiles) -> Json {
    let metadata = value.metadata();
    Json::obj(vec![
        ("registration_sha256", Json::str(&metadata.registration_sha256.to_hex())),
        ("author", Json::str(&metadata.author)),
        ("protocol", Json::str(&metadata.protocol)),
        ("build_sha256", Json::str(&metadata.build_sha256.to_hex())),
        ("target", target(&metadata.target)),
        ("recorded_at_us", Json::str(&metadata.recorded_at.micros().to_string())),
        ("information_cutoff_us", Json::str(&metadata.information_cutoff.micros().to_string())),
        ("input_available_at_us", Json::str(&metadata.input_available_at.micros().to_string())),
        ("horizon_us", Json::str(&metadata.horizon.micros().to_string())),
        (
            "quantiles",
            Json::Arr(
                value
                    .forecast()
                    .quantiles()
                    .iter()
                    .map(|point| {
                        Json::obj(vec![
                            ("level", exact(point.level, "ratio")),
                            ("value", exact(point.value, &metadata.target.unit)),
                            ("weight", exact(point.weight, "ratio")),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

fn resolution(value: &Resolution) -> Json {
    let spec = value.spec();
    Json::obj(vec![
        ("target", target(&spec.target)),
        ("snapshot_sha256", Json::str(&spec.snapshot_sha256.to_hex())),
        (
            "vintage_kind",
            Json::str(match spec.vintage_kind {
                VintageKind::FirstPrint => "FirstPrint",
                VintageKind::Revised => "Revised",
            }),
        ),
        ("published_at_us", Json::str(&spec.published_at.micros().to_string())),
        ("captured_at_us", Json::str(&spec.captured_at.micros().to_string())),
        ("outcome", exact(spec.outcome, &spec.target.unit)),
    ])
}

fn scores(value: Option<PairedScores>, unit: &str) -> Json {
    value.map_or(Json::Null, |value| {
        Json::obj(vec![
            ("candidate_loss", exact(value.candidate_loss, unit)),
            ("baseline_loss", exact(value.baseline_loss, unit)),
            ("baseline_minus_candidate", exact(value.baseline_minus_candidate, unit)),
        ])
    })
}

fn encode(report: &ReplayReport, input_digest: &str) -> Json {
    let unit = &report.rows[0].pair.candidate().metadata().target.unit;
    let resolved = report.resolved_pairs();
    let complete_periods = report.complete_periods();
    Json::obj(vec![
        ("schema", Json::str("FMT-FORECAST-SCORECARD-1")),
        ("scope", Json::str("ReplayOnly")),
        ("provenance_status", Json::str("SuppliedUnverified")),
        ("input_digest", Json::str(input_digest)),
        ("input_digest_algorithm", Json::str("BLAKE3")),
        ("rule", Json::str("QuantileScore")),
        ("direction", Json::str("LowerLossIsBetter")),
        ("differential", Json::str("baseline_loss - candidate_loss")),
        ("normalization", Json::str("Quantile weights are used exactly as supplied; no implicit normalization")),
        (
            "aggregation",
            Json::str(
                "Equal-weight series within each period, then equal-weight complete periods; panel mean requires every expected outcome",
            ),
        ),
        (
            "sample_unit",
            Json::str(match report.frequency() {
                PeriodFrequency::Month => "calendar_month",
                PeriodFrequency::Quarter => "calendar_quarter",
            }),
        ),
        ("inference", Json::str("NotPerformed")),
        ("skill_count", Json::str("0")),
        (
            "limitation",
            Json::str(
                "Supplied labels, timestamps and SHA-256 references are not authenticated registrations, witnesses or source bytes. Exact target-label equality does not establish physical measurand or support compatibility. Declared first prints remain unverified. Replay scores and calendar counts establish no forecast skill or independence.",
            ),
        ),
        ("lane", Json::str(&report.design.lane)),
        ("candidate_protocol", Json::str(&report.design.candidate_protocol)),
        ("baseline_protocol", Json::str(&report.design.baseline_protocol)),
        ("target_unit", Json::str(unit)),
        ("expected_series", Json::Arr(report.design.expected_series.iter().map(|series| Json::str(series)).collect())),
        (
            "expected_periods",
            Json::Arr(report.design.expected_periods.iter().map(|period| Json::str(&period.to_string())).collect()),
        ),
        ("expected_pairs", count(report.expected_pairs())),
        ("resolved_pairs", count(resolved)),
        ("unresolved_pairs", count(report.expected_pairs() - resolved)),
        ("registered_periods", count(report.periods.len())),
        ("complete_periods", count(complete_periods)),
        ("incomplete_periods", count(report.periods.len() - complete_periods)),
        (
            "rows",
            Json::Arr(
                report
                    .rows
                    .iter()
                    .map(|row| {
                        Json::obj(vec![
                            ("status", Json::str(if row.scores.is_some() { "ResolvedReplay" } else { "Unresolved" })),
                            ("candidate", registration(row.pair.candidate())),
                            ("baseline", registration(row.pair.baseline())),
                            ("resolution", row.pair.resolution().map_or(Json::Null, resolution)),
                            ("scores", scores(row.scores, unit)),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "periods",
            Json::Arr(
                report
                    .periods
                    .iter()
                    .map(|period| {
                        Json::obj(vec![
                            ("period", Json::str(&period.period.to_string())),
                            ("expected_pairs", count(period.expected_pairs)),
                            ("resolved_pairs", count(period.resolved_pairs)),
                            ("unresolved_pairs", count(period.expected_pairs - period.resolved_pairs)),
                            (
                                "unresolved_series",
                                Json::Arr(period.unresolved_series.iter().map(|series| Json::str(series)).collect()),
                            ),
                            ("resolved_subset_mean", scores(period.resolved_subset_mean, unit)),
                            ("complete_period_mean", scores(period.complete_period_mean, unit)),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("complete_panel_mean", scores(report.complete_panel_mean, unit)),
    ])
}
