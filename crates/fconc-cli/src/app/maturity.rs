//! Audit a supplied simulated curing history and mix-specific strength calibration.
use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::maturity::{self, Applicability, Calibration, Clock, Curing, Exposure, Range};
use fconc_core::units::Rational;

fn text(v: &Json, key: &str) -> Result<String, CliError> {
    Ok(s::text(s::required(v, key)?, key)?.to_owned())
}
fn q(v: &Json, key: &str) -> Result<Rational, CliError> {
    s::rational(s::required(v, key)?, key)
}
fn time(v: &Json, key: &str) -> Result<i64, CliError> {
    i64::try_from(s::integer(s::required(v, key)?, key)?)
        .map_err(|_| CliError::usage(format!("{key} exceeds i64 microseconds")))
}
fn range(v: &Json, key: &str) -> Result<Range, CliError> {
    let r = s::required(v, key)?;
    s::object(r, key, &["low", "high"])?;
    Ok(Range { low: q(r, "low")?, high: q(r, "high")? })
}
fn clock(v: &Json) -> Result<Clock, CliError> {
    s::object(v, "clock", &["kind", "datum_c", "reference_c"])?;
    if text(v, "kind")? != "NurseSaul" {
        return Err(CliError::usage("this simulation requires a NurseSaul clock"));
    }
    Ok(Clock { datum_c: q(v, "datum_c")?, reference_c: q(v, "reference_c")? })
}
fn exposure(v: &Json) -> Result<Exposure, CliError> {
    s::object(v, "exposure", &["start_us", "end_us", "logger", "temperature_c", "curing"])?;
    let curing = match v.get("curing") {
        None | Some(Json::Null) => None,
        Some(c) => {
            s::object(c, "curing", &["record", "regime", "internal_rh"])?;
            Some(Curing { record: text(c, "record")?, regime: text(c, "regime")?, internal_rh: q(c, "internal_rh")? })
        }
    };
    Ok(Exposure {
        start_us: time(v, "start_us")?,
        end_us: time(v, "end_us")?,
        logger: text(v, "logger")?,
        temperature_c: q(v, "temperature_c")?,
        curing,
    })
}

fn calibration(v: &Json) -> Result<Calibration, CliError> {
    s::object(
        v,
        "calibration",
        &[
            "kind",
            "evidence",
            "mix_version",
            "clock",
            "w_cm",
            "age_hours",
            "equivalent_hours",
            "temperature_c",
            "regime",
            "internal_rh",
            "ultimate_psi",
            "tau_hours",
            "error_psi",
        ],
    )?;
    if text(v, "kind")? != "Hyperbolic" {
        return Err(CliError::usage("expected Hyperbolic calibration"));
    }
    Ok(Calibration {
        evidence: text(v, "evidence")?,
        mix_version: text(v, "mix_version")?,
        clock: clock(s::required(v, "clock")?)?,
        w_cm: range(v, "w_cm")?,
        age_hours: range(v, "age_hours")?,
        equivalent_hours: range(v, "equivalent_hours")?,
        temperature_c: range(v, "temperature_c")?,
        regime: text(v, "regime")?,
        internal_rh: range(v, "internal_rh")?,
        ultimate_psi: q(v, "ultimate_psi")?,
        tau_hours: q(v, "tau_hours")?,
        error_psi: q(v, "error_psi")?,
    })
}

fn exact(n: Rational) -> Json {
    Json::obj(vec![("numerator", Json::Str(n.num().to_string())), ("denominator", Json::Str(n.den().to_string()))])
}

pub(super) fn replay(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    let v = &input.value;
    s::object(
        v,
        "audit",
        &["schema", "mix_version", "dosage_w_cm", "first_contact_us", "as_of_us", "clock", "history", "calibration"],
    )?;
    if text(v, "schema")? != "fconc.maturity.applicability.v1" {
        return Err(CliError::usage("expected fconc.maturity.applicability.v1"));
    }
    let raw_history = s::array(s::required(v, "history")?, "history")?;
    let history = raw_history.iter().map(exposure).collect::<Result<Vec<_>, _>>()?;
    let cal = match v.get("calibration") {
        None | Some(Json::Null) => None,
        Some(c) => Some(calibration(c)?),
    };
    let a = maturity::audit(
        &text(v, "mix_version")?,
        q(v, "dosage_w_cm")?,
        time(v, "first_contact_us")?,
        time(v, "as_of_us")?,
        clock(s::required(v, "clock")?)?,
        &history,
        cal.as_ref(),
    )?;
    let trace = raw_history
        .iter()
        .zip(&a.trace)
        .map(|(raw, step)| {
            Json::obj(vec![
                ("observation", raw.clone()),
                ("cumulative_degree_hours", exact(step.degree_hours)),
                ("cumulative_equivalent_hours", exact(step.equivalent_hours)),
            ])
        })
        .collect();
    let decision = match a.applicability {
        Applicability::Supported { psi, bounds_psi } => Json::obj(vec![
            ("state", Json::str("SupportedSimEstimate")),
            ("psi", exact(psi)),
            ("low_psi", exact(bounds_psi.low)),
            ("high_psi", exact(bounds_psi.high)),
        ]),
        Applicability::Refused { code, reason, exposure } => Json::obj(vec![
            ("state", Json::str("Refused")),
            ("refusal", Json::str(&format!("FCONC-REF-{}", code.number()))),
            ("reason", Json::str(reason)),
            ("exposure_index", exposure.map(|i| Json::Str(i.to_string())).unwrap_or(Json::Null)),
        ]),
    };
    Ok(VerbOutput::MaturityApplicability(JsonDocument(Json::obj(vec![
        ("scope", Json::str("Sim")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        (
            "clock",
            Json::obj(vec![
                ("basis", s::required(v, "clock")?.clone()),
                ("first_contact_us", s::required(v, "first_contact_us")?.clone()),
                ("as_of_us", s::required(v, "as_of_us")?.clone()),
                ("age_hours", exact(a.age_hours)),
                ("degree_hours", exact(a.final_clock.degree_hours)),
                ("equivalent_hours", exact(a.final_clock.equivalent_hours)),
            ]),
        ),
        ("exposures", Json::Arr(trace)),
        (
            "applicability",
            Json::obj(vec![
                ("mix_version", s::required(v, "mix_version")?.clone()),
                ("dosage_w_cm", s::required(v, "dosage_w_cm")?.clone()),
                ("calibration", v.get("calibration").cloned().unwrap_or(Json::Null)),
                ("estimate", decision),
            ]),
        ),
        (
            "limitation",
            Json::str(
                "Simulated model estimate using supplied logger, curing and calibration evidence. It carries no release authority and is not a specimen acceptance result.",
            ),
        ),
    ]))))
}
