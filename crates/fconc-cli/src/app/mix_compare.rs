//! Supplied-Sim comparison of documented required-average floors on a common acceptance scope.

use super::{CliError, Json, JsonDocument, VerbOutput, scenario as s};
use fconc_core::acceptance::{
    AcceptanceComparisonScope, AcceptanceMix, CalculationMode, CementEquivalent, CementResponseAssumption,
    ComparisonAt, ComparisonSupport, Cure, FcrBasis, FcrBranch, FcrRecord, FcrResult, NominalCementPrice, Psi,
    SpecimenPopulation, SpecimenSize, compare_at_acceptance,
};
use fconc_core::ids::{Claim, Id, IdKind, IdMint, Lab, Mix, MixVersionId, Project, Protocol, RuleEdition};
use fconc_core::refusal::RefusalCode;
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::{Rational as InputRational, exact::Rational};
use std::collections::BTreeMap;

const LIMITATION: &str = "Supplied Sim comparison of documented required-average floors on identical declared acceptance scopes. The canonical plan formulas and sample factors remain ToyFixture FACT[U]. Common scope and fcr floors do not prove equal stochastic acceptance probabilities, validate the supplied dispersion records, admit a protocol, qualify a mix or issue acceptance. Cement and cost results are signed equivalents under an explicitly supplied common linear response and nominal price, not actual material savings or approved mix recipes.";
const CRITERION: &str = "ACI318-19-26.12.3.1";
const FCR_RULE: &str = "Plan20.3.FCR";

pub(super) struct LocalIds {
    mint: IdMint,
    names: BTreeMap<(&'static str, String), u128>,
}

impl LocalIds {
    pub(super) fn new() -> Result<Self, CliError> {
        Ok(Self { mint: IdMint::new(731)?, names: BTreeMap::new() })
    }

    pub(super) fn named<K: IdKind>(&mut self, value: &Json, key: &str) -> Result<Id<K>, CliError> {
        let label = label(value, key, 128)?;
        let key = (K::NAME, label);
        if let Some(raw) = self.names.get(&key) {
            return Ok(Id::from_persisted_bytes(raw.to_le_bytes())?);
        }
        let id = self.mint.mint::<K>()?;
        self.names.insert(key, id.raw());
        Ok(id)
    }
}

fn unmatched(detail: &str) -> CliError {
    CliError::domain(RefusalCode::MixChangeUnmatched, detail)
}

fn text<'a>(value: &'a Json, key: &str) -> Result<&'a str, CliError> {
    s::text(s::required(value, key)?, key)
}

fn label(value: &Json, key: &str, max: usize) -> Result<String, CliError> {
    let value = text(value, key)?;
    if value.trim().is_empty() || value.len() > max {
        return Err(unmatched(&format!("{key} must be nonblank and at most {max} bytes")));
    }
    Ok(value.to_owned())
}

fn count(value: &Json, key: &str) -> Result<u16, CliError> {
    u16::try_from(s::integer(s::required(value, key)?, key)?)
        .map_err(|_| unmatched(&format!("{key} must fit an unsigned 16-bit count")))
}

fn micros(value: &Json, key: &str) -> Result<i64, CliError> {
    i64::try_from(s::integer(s::required(value, key)?, key)?)
        .map_err(|_| CliError::domain(RefusalCode::TimeOverflow, format!("{key} exceeds i64 microseconds")))
}

fn days(value: &Json, key: &str) -> Result<Span, CliError> {
    let value = s::rational(s::required(value, key)?, key)?.checked_mul(InputRational::from_integer(86_400_000_000))?;
    if value.denominator() != 1 {
        return Err(unmatched(&format!("{key} must have whole-microsecond resolution")));
    }
    Ok(Span::from_micros(
        i64::try_from(value.numerator())
            .map_err(|_| CliError::domain(RefusalCode::TimeOverflow, format!("{key} exceeds i64 microseconds")))?,
    ))
}

fn strength(value: &Json, key: &str) -> Result<Psi, CliError> {
    Ok(Psi::new(s::rational(s::required(value, key)?, key)?.into())?)
}

fn scope(value: &Json, ids: &mut LocalIds) -> Result<AcceptanceComparisonScope, CliError> {
    s::object(
        value,
        "scope",
        &[
            "project",
            "family",
            "protocol",
            "protocol_version",
            "criterion",
            "fcr_rule",
            "specified_psi",
            "age_days",
            "age_tolerance_days",
            "specimen",
            "support",
        ],
    )?;
    if text(value, "criterion")? != CRITERION || text(value, "fcr_rule")? != FCR_RULE {
        return Err(unmatched(
            "only the named toy ACI318-19-26.12.3.1 criterion and Plan20.3.FCR expressions are supported",
        ));
    }
    let specimen = s::required(value, "specimen")?;
    s::object(specimen, "specimen", &["size", "cure", "lab", "method", "sampling_point"])?;
    let size = match text(specimen, "size")? {
        "6x12" => SpecimenSize::Cyl6x12,
        "4x8" => SpecimenSize::Cyl4x8,
        _ => return Err(unmatched("specimen size must be 6x12 or 4x8")),
    };
    let cure = match text(specimen, "cure")? {
        "StandardCured" => Cure::StandardCured,
        "FieldCured" => Cure::FieldCured,
        _ => return Err(unmatched("specimen cure must name a supported curing regime")),
    };
    let support = s::required(value, "support")?;
    s::object(support, "support", &["population", "start_us", "end_us"])?;
    Ok(AcceptanceComparisonScope {
        project: ids.named::<Project>(value, "project")?,
        family: ids.named::<Mix>(value, "family")?,
        protocol: ids.named::<Protocol>(value, "protocol")?,
        protocol_version: count(value, "protocol_version")?,
        criterion: ids.named::<RuleEdition>(value, "criterion")?,
        fcr_rule: ids.named::<RuleEdition>(value, "fcr_rule")?,
        specified_strength: strength(value, "specified_psi")?,
        test_age: days(value, "age_days")?,
        age_tolerance: days(value, "age_tolerance_days")?,
        population: SpecimenPopulation {
            size,
            cure,
            lab: ids.named::<Lab>(specimen, "lab")?,
            method: ids.named::<RuleEdition>(specimen, "method")?,
        },
        sampling_point: label(specimen, "sampling_point", 128)?,
        support: ComparisonSupport {
            population: label(support, "population", 256)?,
            start: ConcreteTime::from_micros(micros(support, "start_us")?),
            end: ConcreteTime::from_micros(micros(support, "end_us")?),
        },
    })
}

pub(super) fn mix(value: &Json, ids: &mut LocalIds) -> Result<AcceptanceMix, CliError> {
    s::object(value, "mix", &["mix", "mix_version", "scope", "dispersion", "mean_strength_psi"])?;
    if value.get("mean_strength_psi").is_some() {
        return Err(unmatched(
            "a supplied mean-strength comparison is not a documented required-average-floor comparison",
        ));
    }
    let scope = scope(s::required(value, "scope")?, ids)?;
    let record = value.get("dispersion").ok_or_else(|| unmatched("both mixes need documented dispersion records"))?;
    s::object(record, "dispersion", &["kind", "rule", "standard_deviation_psi", "observations", "record"])?;
    if text(record, "kind")? != "Documented" {
        return Err(unmatched(
            "matched comparison requires documented standard deviations and counts, not a no-record route",
        ));
    }
    for key in ["rule", "standard_deviation_psi", "observations", "record"] {
        if record.get(key).is_none() {
            return Err(unmatched(
                "a documented dispersion record needs rule, standard deviation, count and evidence identity",
            ));
        }
    }
    let dispersion = FcrBasis::documented(
        ids.named::<RuleEdition>(record, "rule")?,
        strength(record, "standard_deviation_psi")?,
        count(record, "observations")?,
        ids.named::<Claim>(record, "record")?,
    )?;
    Ok(AcceptanceMix {
        mix: ids.named::<Mix>(value, "mix")?,
        version: MixVersionId::from_persisted_digest(s::hash(s::required(value, "mix_version")?, "mix_version")?),
        scope,
        dispersion,
    })
}

pub(super) fn response(value: Option<&Json>, ids: &mut LocalIds) -> Result<Option<CementResponseAssumption>, CliError> {
    let Some(value) = value.filter(|value| **value != Json::Null) else { return Ok(None) };
    s::object(value, "cement_response", &["material", "volume_basis", "psi_per_lb_per_yd3", "evidence", "price"])?;
    if text(value, "material")? != "Cement" || text(value, "volume_basis")? != "YieldedConcreteYd3" {
        return Err(unmatched("cement response must explicitly use Cement pounds per yielded cubic yard of concrete"));
    }
    let price = if let Some(price) = value.get("price").filter(|price| **price != Json::Null) {
        s::object(price, "cement price", &["currency", "basis", "year", "usd_per_lb", "evidence"])?;
        if text(price, "currency")? != "USD" || text(price, "basis")? != "Nominal" {
            return Err(unmatched(
                "cement price must state a common nominal USD/lb basis; conversions are not inferred",
            ));
        }
        Some(NominalCementPrice {
            usd_per_lb: s::rational(s::required(price, "usd_per_lb")?, "usd_per_lb")?.into(),
            year: count(price, "year")?,
            evidence: ids.named::<Claim>(price, "evidence")?,
        })
    } else {
        None
    };
    Ok(Some(CementResponseAssumption {
        psi_per_lb_per_yd3: s::rational(s::required(value, "psi_per_lb_per_yd3")?, "psi_per_lb_per_yd3")?.into(),
        evidence: ids.named::<Claim>(value, "evidence")?,
        price,
    }))
}

pub(super) fn exact(value: Rational) -> Json {
    Json::obj(vec![
        ("numerator", Json::Str(value.numerator().to_string())),
        ("denominator", Json::Str(value.denominator().to_string())),
    ])
}

pub(super) fn calculation(value: FcrResult, input: &Json) -> Result<Json, CliError> {
    let FcrRecord::Documented { standard_deviation, observations, .. } = value.basis().record() else {
        return Err(unmatched("comparison result unexpectedly lacks a documented record"));
    };
    let branch = match value.branch() {
        FcrBranch::ThreeTestAverage => "ThreeTestAverage",
        FcrBranch::IndividualTest => "IndividualTest",
        FcrBranch::Both => "Both",
        FcrBranch::NoRecord => "NoRecord",
    };
    Ok(Json::obj(vec![
        ("mix", s::required(input, "mix")?.clone()),
        ("mix_version", s::required(input, "mix_version")?.clone()),
        ("record", s::required(s::required(input, "dispersion")?, "record")?.clone()),
        ("standard_deviation_psi", exact(standard_deviation.value())),
        ("observations", Json::Str(observations.to_string())),
        ("sample_factor", value.sample_factor().map_or(Json::Null, exact)),
        ("three_test_average_psi", value.three_test_average_branch().map_or(Json::Null, exact)),
        ("individual_test_psi", value.individual_test_branch().map_or(Json::Null, exact)),
        ("required_average_psi", exact(value.required_average().value())),
        ("margin_psi", exact(value.margin().value())),
        ("governing_branch", Json::str(branch)),
        ("source_status", Json::str(value.source_status())),
        ("source", Json::str(value.source())),
    ]))
}

pub(super) fn cement(value: Option<CementEquivalent>, supplied: Option<&Json>) -> Json {
    let Some(value) = value else { return Json::Null };
    Json::obj(vec![
        ("evidence_class", Json::str("Assumed")),
        ("supplied_response", supplied.cloned().unwrap_or(Json::Null)),
        ("reduction_lb_per_yd3", exact(value.reduction_lb_per_yd3())),
        ("reduction_usd_per_yd3", value.reduction_usd_per_yd3().map_or(Json::Null, exact)),
        ("actual_savings_established", Json::Bool(false)),
    ])
}

pub(super) fn compare(args: &[String]) -> Result<VerbOutput, CliError> {
    let input = s::load(args)?;
    let value = &input.value;
    s::object(value, "mix comparison", &["schema", "at", "reference", "candidate", "cement_response"])?;
    if text(value, "schema")? != "fconc.mix.compare.v1" {
        return Err(CliError::usage("unsupported mix comparison schema"));
    }
    if text(value, "at")? != "Acceptance" {
        return Err(unmatched("mix compare requires at=Acceptance; mean-only comparisons refuse 111"));
    }
    let mut ids = LocalIds::new()?;
    let reference_input = s::required(value, "reference")?;
    let candidate_input = s::required(value, "candidate")?;
    let reference = mix(reference_input, &mut ids)?;
    let candidate = mix(candidate_input, &mut ids)?;
    let response_input = value.get("cement_response");
    let result = compare_at_acceptance(
        &reference,
        &candidate,
        ComparisonAt::Acceptance,
        response(response_input, &mut ids)?,
        CalculationMode::Sim,
    )?;
    let output = Json::obj(vec![
        ("schema", Json::str("FMT-MIX-COMPARE-OUT-1")),
        ("scope", Json::str("Sim")),
        ("maturity", Json::str("ToyFixture")),
        ("input_digest", Json::Str(input.digest.to_hex())),
        ("comparison_kind", Json::str("MatchedRequiredAverageFloor")),
        ("acceptance_probability_status", Json::str("NotEvaluated")),
        ("reference_kind", Json::str("FileLocalSyntheticLabels")),
        ("matched_scope", s::required(reference_input, "scope")?.clone()),
        ("reference", calculation(result.reference(), reference_input)?),
        ("candidate", calculation(result.candidate(), candidate_input)?),
        ("difference_direction", Json::str("ReferenceMinusCandidate")),
        ("required_average_reduction_psi", exact(result.required_average_reduction_psi())),
        ("cement_equivalent", cement(result.cement(), response_input)),
        ("limitations", Json::str(LIMITATION)),
    ]);
    Ok(VerbOutput::MixCompare(JsonDocument(output)))
}
