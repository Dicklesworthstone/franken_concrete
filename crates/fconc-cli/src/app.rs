//! Read-only canonical handlers for Sim arithmetic and local ledger integrity diagnostics.
mod conservation;
mod cores;
mod econ;
mod forecast;
mod gym;
mod investigation;
mod quality_season;
mod kiln;
mod ledger;
mod load;
mod adjustment;
mod load_limits;
mod load_returns;
mod driver_clocks;
mod market_reserve;
mod reservations;
mod scenario;
mod scorecard;
mod source_availability;
mod sources;
mod time;
mod ash;
mod plants;
mod terminals;
mod twin;
mod yield_audit;
mod dispatch_plan;
mod rawmix;
mod mix;
mod mix_compare;
mod mix_risk;
mod maturity;
mod rawmix_check;
mod water;

use fconc_core::acceptance::{
    AcceptanceError, AcceptanceProtocol, CalculationMode, Cure, FcrBasis, ProtocolSpec, Psi, SeriesKey,
    SpecimenAssignment, SpecimenDisposition, SpecimenPopulation, SpecimenResult, SpecimenRole, SpecimenSize, TestPlan,
    TestPlanSpec, evaluate_criterion, required_average_strength, trend_episodes,
};
use fconc_core::blake3::hash_bytes;
use fconc_core::claim::{EvidenceClassKind, TransformKind};
use fconc_core::det::{ToolchainChannel, ToolchainPin};
use fconc_core::gaterec::json::Json;
use fconc_core::ids::{
    Claim, ExternalDetermination, GraphEdition, IdError, IdMint, Lab, Mix, Project, Protocol, RuleEdition, Sample,
    Specimen, Test,
};
use fconc_core::refusal::{RETIRED, RefusalCode};
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::Rational;
use fconc_wire::envelope::Envelope;
use fconc_wire::evidence::DeriveOutput;
use fconc_wire::output::{ForecastLanes, JsonDocument, RefusalOutput, refusal_json, registry_json, schema_json};
use fconc_wire::quality::{EvaluateOutput, FcrOutput};
use fconc_wire::verbs::{ALL, Verb, VerbOutput};
use std::collections::{BTreeMap, BTreeSet};

const DAY_US: i64 = 86_400_000_000;

#[derive(Debug)]
struct CliError {
    exit: u8,
    code: Option<RefusalCode>,
    what: String,
}
impl CliError {
    fn usage(what: impl Into<String>) -> Self {
        Self { exit: 2, code: None, what: what.into() }
    }
    fn domain(code: RefusalCode, what: impl Into<String>) -> Self {
        Self { exit: code.exit(), code: Some(code), what: what.into() }
    }
}
impl From<fconc_core::units::UnitError> for CliError {
    fn from(error: fconc_core::units::UnitError) -> Self {
        Self::domain(error.refusal_code(), error.to_string())
    }
}

fn decimal(value: &str, name: &str) -> Result<Rational, CliError> {
    Rational::parse_decimal(value).map_err(|error| CliError::domain(error.refusal_code(), format!("--{name}: {error}")))
}

impl From<IdError> for CliError {
    fn from(error: IdError) -> Self {
        match error.refusal() {
            Some(code) => Self::domain(code, format!("Cannot allocate a fixture ID: {error}")),
            None => Self { exit: 5, code: None, what: format!("Cannot initialize a fixture ID namespace: {error}") },
        }
    }
}
impl From<AcceptanceError> for CliError {
    fn from(error: AcceptanceError) -> Self {
        Self::domain(error.refusal_code(), error.to_string())
    }
}

/// Run arguments without the executable name; return one JSON envelope and its canonical exit code.
pub fn run(args: &[String]) -> (String, u8) {
    // The canonical JSON array preserves argument boundaries and original order.
    let mut input = b"fconc-cli-argv-v1\0".to_vec();
    input.extend_from_slice(Json::Arr(args.iter().map(|arg| Json::str(arg)).collect()).encode().as_bytes());
    let build = match std::env::current_exe().and_then(std::fs::read) {
        Ok(bytes) => hash_bytes(&bytes).to_hex(),
        Err(error) => {
            // The empty hash is a sentinel only on an explicit I/O error, never a successful claim.
            return finish(Envelope::failure(
                "cli",
                5,
                None,
                &format!("Cannot read the running executable for its build digest: {error}"),
                &hash_bytes(&[]).to_hex(),
                &input,
            ));
        }
    };
    let (remaining, world) = match globals(args) {
        Ok(value) => value,
        Err(error) => return failure("cli", error, &build, &input),
    };
    let (verb, tail) = match route(&remaining) {
        Ok(value) => value,
        Err(error) => return failure("cli", error, &build, &input),
    };
    if let Some(world) = world
        && world != "Sim"
    {
        return failure(
            verb.spec().name,
            CliError::domain(
                RefusalCode::VerbNotAllowed,
                format!("This build provides the Sim read-only surface only; requested world was {world:?}."),
            ),
            &build,
            &input,
        );
    }
    match dispatch(verb, tail) {
        Ok((output, Some(reason))) => finish(Envelope::degraded(output, &build, &input, reason)),
        Ok((output, None)) => finish(Envelope::success(output, &build, &input)),
        Err(error) => failure(verb.spec().name, error, &build, &input),
    }
}
fn finish(envelope: Envelope) -> (String, u8) {
    (envelope.encode(), envelope.exit())
}
fn failure(verb: &str, error: CliError, build: &str, input: &[u8]) -> (String, u8) {
    if let Some(ledger_verb) = fconc_wire::verbs::lookup(verb)
        && matches!(ledger_verb, Verb::LedgerVerify | Verb::LedgerRestoreVerify | Verb::LedgerRecover)
    {
        return finish(Envelope::ledger_failure(ledger_verb, error.exit, error.code, &error.what, build, input));
    }
    finish(Envelope::failure(verb, error.exit, error.code, &error.what, build, input))
}

fn globals(args: &[String]) -> Result<(Vec<String>, Option<String>), CliError> {
    let mut remaining = Vec::new();
    let mut world = None;
    let mut json = false;
    let mut index = 0;
    while index < args.len() {
        let argument = &args[index];
        if argument == "--json" {
            if json {
                return Err(CliError::usage("--json may be supplied only once"));
            }
            json = true;
        } else if argument.starts_with("--json=") {
            return Err(CliError::usage("--json is a switch and takes no value"));
        } else if argument == "--world" || argument.starts_with("--world=") {
            if world.is_some() {
                return Err(CliError::usage("--world may be supplied only once"));
            }
            let value = if let Some(value) = argument.strip_prefix("--world=") {
                value.to_owned()
            } else {
                index += 1;
                args.get(index).cloned().ok_or_else(|| CliError::usage("--world requires a value"))?
            };
            if value.is_empty() || value.starts_with("--") {
                return Err(CliError::usage("--world requires a value; this build supports Sim"));
            }
            world = Some(value);
        } else {
            remaining.push(argument.clone());
        }
        index += 1;
    }
    Ok((remaining, world))
}

fn route(args: &[String]) -> Result<(Verb, &[String]), CliError> {
    if args.is_empty() {
        return Ok((Verb::Triage, args));
    }
    if matches!(args[0].as_str(), "--help" | "-h" | "help") {
        return Ok((Verb::RobotDocs, &args[1..]));
    }
    let mut best: Option<(Verb, usize)> = None;
    for verb in ALL {
        let words: Vec<_> = verb.spec().name.split_whitespace().collect();
        if args.len() >= words.len()
            && words.iter().zip(args).all(|(word, arg)| *word == arg.as_str())
            && best.as_ref().is_none_or(|(_, length)| words.len() > *length)
        {
            best = Some((*verb, words.len()));
        }
    }
    best.map(|(verb, length)| (verb, &args[length..])).ok_or_else(|| {
        CliError::usage(format!("Unknown command {:?}; run fconc robot-docs for the registered verbs", args[0]))
    })
}

struct Options {
    values: BTreeMap<String, String>,
    switches: BTreeSet<String>,
}
impl Options {
    fn required(&self, name: &str) -> Result<&str, CliError> {
        self.values
            .get(name)
            .map(String::as_str)
            .ok_or_else(|| CliError::usage(format!("Missing required option --{name}; run fconc robot-docs")))
    }
    fn optional(&self, name: &str) -> Option<&str> {
        self.values.get(name).map(String::as_str)
    }
    fn quantity(&self, name: &str) -> Result<Rational, CliError> {
        decimal(self.required(name)?, name)
    }
    fn switch(&self, name: &str) -> bool {
        self.switches.contains(name)
    }
}
fn options(args: &[String], valued: &[&str], switches: &[&str]) -> Result<Options, CliError> {
    let mut result = Options { values: BTreeMap::new(), switches: BTreeSet::new() };
    let mut seen = BTreeSet::new();
    let mut index = 0;
    while index < args.len() {
        let token = &args[index];
        let body = token
            .strip_prefix("--")
            .ok_or_else(|| CliError::usage(format!("Unexpected positional argument {token:?}")))?;
        let (name, inline) = match body.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (body, None),
        };
        if !valued.contains(&name) && !switches.contains(&name) {
            return Err(CliError::usage(format!("Unknown option --{name}; run fconc robot-docs")));
        }
        if !seen.insert(name.to_owned()) {
            return Err(CliError::usage(format!("Option --{name} may be supplied only once")));
        }
        if switches.contains(&name) {
            if inline.is_some() {
                return Err(CliError::usage(format!("--{name} is a switch and takes no value")));
            }
            result.switches.insert(name.to_owned());
        } else {
            let value = if let Some(value) = inline {
                value.to_owned()
            } else {
                index += 1;
                args.get(index).cloned().ok_or_else(|| CliError::usage(format!("--{name} requires a value")))?
            };
            if value.is_empty() || value.starts_with("--") {
                return Err(CliError::usage(format!("--{name} requires a value")));
            }
            result.values.insert(name.to_owned(), value);
        }
        index += 1;
    }
    Ok(result)
}
fn no_options(args: &[String]) -> Result<(), CliError> {
    options(args, &[], &[]).map(|_| ())
}
fn parse_psi(text: &str, option: &str) -> Result<Psi, CliError> {
    let rational = Rational::parse_decimal(text)
        .map_err(|error| CliError::domain(error.refusal_code(), format!("--{option}: {error}")))?;
    Psi::new(rational.into()).map_err(|error| CliError::domain(error.refusal_code(), format!("--{option}: {error}")))
}
fn integer(text: &str, option: &str) -> Result<u128, CliError> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) || (text.len() > 1 && text.starts_with('0')) {
        return Err(CliError::usage(format!("--{option} requires a nonnegative canonical decimal integer")));
    }
    text.parse().map_err(|_| CliError::usage(format!("--{option} exceeds the supported integer range")))
}
fn duration(text: &str, option: &str, micros_per_unit: i64, allow_zero: bool) -> Result<Span, CliError> {
    let units = integer(text, option)?;
    if units == 0 && !allow_zero {
        return Err(CliError::usage(format!("--{option} must be greater than zero")));
    }
    let micros = i64::try_from(units).ok().and_then(|units| units.checked_mul(micros_per_unit)).ok_or_else(|| {
        CliError::domain(RefusalCode::TimeOverflow, format!("--{option} exceeds the time representation"))
    })?;
    Ok(Span::from_micros(micros))
}

fn duration_days(text: &str, option: &str) -> Result<Span, CliError> {
    let days = Rational::parse_decimal(text)
        .map_err(|error| CliError::domain(error.refusal_code(), format!("--{option}: {error}")))?;
    if days <= Rational::from_integer(0) {
        return Err(CliError::usage(format!("--{option} must be greater than zero")));
    }
    let micros = days
        .checked_mul(Rational::from_integer(i128::from(DAY_US)))
        .map_err(|error| CliError::domain(error.refusal_code(), format!("--{option}: {error}")))?;
    if micros.denominator() != 1 {
        return Err(CliError::domain(
            RefusalCode::QuantizationUnreceipted,
            format!("--{option} does not resolve to a whole microsecond; silent time rounding is refused"),
        ));
    }
    let micros = i64::try_from(micros.numerator()).map_err(|_| {
        CliError::domain(RefusalCode::TimeOverflow, format!("--{option} exceeds the time representation"))
    })?;
    Ok(Span::from_micros(micros))
}

fn robot_docs_view(args: &[String]) -> Result<Json, CliError> {
    let words: Vec<_> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["schema", id] => {
            schema_json(id).ok_or_else(|| CliError::usage(format!("No implemented schema is registered as {id:?}")))
        }
        ["exit-codes"] => Ok(Json::obj(vec![(
            "exits",
            Json::Arr(
                [
                    (0u8, "OK"),
                    (2, "Usage"),
                    (3, "Domain-law refusal"),
                    (4, "Degraded"),
                    (5, "Foundation I/O"),
                    (6, "Conflict or stale"),
                    (7, "Safety or authorization"),
                    (8, "Verification failure"),
                    (9, "Outcome unknown; never retry blindly"),
                ]
                .into_iter()
                .map(|(code, meaning)| {
                    Json::obj(vec![("code", Json::Int(i128::from(code))), ("meaning", Json::str(meaning))])
                })
                .collect(),
            ),
        )])),
        ["refusals"] => Ok(Json::obj(vec![
            ("active", Json::Arr(RefusalCode::ALL.iter().copied().map(refusal_json).collect())),
            ("retired", Json::Arr(RETIRED.iter().map(|number| Json::Str(format!("FCONC-REF-{number:03}"))).collect())),
            (
                "scope",
                Json::str("Registered meanings include future capabilities; capabilities lists executable verbs."),
            ),
        ])),
        _ => Err(CliError::usage("robot-docs accepts guide, schema ID, exit-codes, or refusals")),
    }
}

fn dispatch(verb: Verb, args: &[String]) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    let output = match verb {
        Verb::Triage => {
            no_options(args)?;
            VerbOutput::Triage(JsonDocument(Json::obj(vec![
                ("status", Json::str("M0ArithmeticAvailable")),
                (
                    "scope",
                    Json::str(
                        "Sim calculations, supplied scenario replays and local ledger diagnostics; no operational release",
                    ),
                ),
                (
                    "start",
                    Json::Arr(vec![
                        Json::str("fconc quality fcr --fc-psi 4000 --sd-psi 512 --tests 30"),
                        Json::str(
                            "fconc quality evaluate --fc-psi 4000 --tests '3950,3950;3950,3950;3950,3950' --specimen 6x12 --age-days 28 --protocol-age-days 28",
                        ),
                        Json::str(Verb::KilnClinker.spec().examples[0]),
                        Json::str(Verb::BatchWater.spec().examples[0]),
                        Json::str(Verb::LoadCheck.spec().examples[0]),
                        Json::str(Verb::ForecastScore.spec().examples[0]),
                        Json::str(Verb::ForecastLanes.spec().examples[0]),
                        Json::str(Verb::EconReplay.spec().examples[0]),
                        Json::str(Verb::LedgerAudit.spec().examples[0]),
                        Json::str(Verb::SourcesAudit.spec().examples[0]),
                        Json::str(Verb::SourcesAvailability.spec().examples[0]),
                        Json::str(Verb::QualityInvestigate.spec().examples[0]),
                        Json::str(Verb::QualitySeason.spec().examples[0]),
                        Json::str(Verb::ForecastReplay.spec().examples[0]),
                        Json::str("fconc robot-docs"),
                    ]),
                ),
                (
                    "quality_season",
                    Json::Arr(vec![
                        Json::str("quality season --input PATH accepts FMT-QUALITY-SEASON-1: an immutable protocol, season_start_us, season_end_us, as_of_us, the complete roster of preassigned TestPlans and separately dated reports. All exact times, counts and strengths are strings. See fixtures/quality/season_delayed_report.json and season_report_runout.json."),
                        Json::str("Protocol fields: id, version, criterion, graph, approval, project, family, specified_psi, test_age_us, age_tolerance_us, reporting_lag_us, specimen (6x12 or 4x8), lab, method, invalidation_reasons and pinned_at_us. The bounded evaluator uses standard-cured specimens and records supplied authorities without authenticating them."),
                        Json::str("Each roster entry has test, sample, first_contact_at_us, sampled_at_us, registered_at_us and assignments. An assignment has specimen, role (Acceptance, Reserve, Contingency or Companion) and age_us. A report has test and specimens; each observation has specimen, broken_at_us, reported_at_us and exactly one strength_psi or invalidation {reason,evidence,determination}. Unreported tests remain in the roster."),
                        Json::str("Reports become visible only when their complete retained observation set is available at as_of_us. The three-test windows follow the complete sample-ordered roster; a missing middle report blocks its windows instead of splicing later tests together. Report deadlines remain explicit after season end and overdue results are retained."),
                        Json::str("Individual deficiencies and low-trend episodes have separate cases and obligations. Late windows can join existing trend episodes; merge aliases preserve earlier case identities. One connected episode has one process-correction case. This reporting continuation does not settle investigations, infer economic losses, grant acceptance or supply a sealed-world promotion gate."),
                    ]),
                ),
                (
                    "unimplemented",
                    Json::Arr(
                        [
                            "runtime-backed ledger supervision",
                            "attached separate-OS-user sealer daemon",
                            "operational dispatch",
                            "skill-counted forecast registrations",
                        ]
                        .iter()
                        .map(|value| Json::str(value))
                        .collect(),
                    ),
                ),
            ])))
        }
        Verb::Capabilities => {
            no_options(args)?;
            VerbOutput::Capabilities(JsonDocument(registry_json()))
        }
        Verb::Doctor => {
            no_options(args)?;
            let pin = ToolchainPin::current();
            let pin_matches = pin.channel == ToolchainChannel::Stable && pin.version == "1.95.0";
            let (runtime_json, runtime_ok) = match fconc_runtime::doctor_probe() {
                Ok(report) => (report.to_json(), true),
                Err(err) => (
                    fconc_runtime::DoctorProbeReport::std_fallback(err.detail).to_json(),
                    false,
                ),
            };
            let document = Json::obj(vec![
                ("status", Json::str("Degraded")),
                ("runtime", runtime_json),
                (
                    "sealer",
                    Json::obj(vec![
                        ("state", Json::str("NotIntegrated")),
                        ("reason", Json::str("No separate-OS-user fconc-sealer daemon is attached to this CLI session.")),
                    ]),
                ),
                (
                    "ledger",
                    Json::obj(vec![
                        ("state", Json::str("LocalDurableStoreAvailable")),
                        (
                            "reason",
                            Json::str(
                                "Local journal/CAS/MMR verification, retained-checkpoint restore checks and read-only recovery preview are available; recovery apply is a Rust API.",
                            ),
                        ),
                    ]),
                ),
                (
                    "toolchain",
                    Json::obj(vec![
                        ("channel", Json::str(pin.channel.as_str())),
                        ("version", Json::str(&pin.version)),
                        ("target", Json::str(&pin.target)),
                        ("required", Json::str("stable 1.95.0")),
                        ("matches_pin", Json::Bool(pin_matches)),
                    ]),
                ),
                (
                    "available",
                    Json::Arr(vec![
                        Json::str("asupersync =0.7.0 current-thread runtime probe (reached Cx call site)"),
                        Json::str("exact fcr arithmetic"),
                        Json::str("exact criterion evaluation"),
                        Json::str("exact three-core assessment arithmetic"),
                        Json::str("evidence-class derivation"),
                        Json::str("load ticket limit checks"),
                        Json::str("order-bound load-water admission replay with independent physical water observations"),
                        Json::str("clinker process factors and carbonate calcination with capture"),
                        Json::str("batch water dosage and phase balances"),
                        Json::str("exact absolute-volume concrete mix optimization and independent recipe/proof checks"),
                        Json::str("matched acceptance-scope comparisons of documented required-average floors and explicitly assumed cement equivalents"),
                        Json::str("exact supplied twin feasible-set bounds with independently verified endpoint or infeasibility certificates"),
                        Json::str("rolling dispatch replanning with frozen trip history and partial-pour recovery"),
                        Json::str("event-driven finite dispatch simulation with revealed orders, outages and executed-phase totals"),
                        Json::str("deterministic route-phase dispatch simulation with actual physical queues and retained truck custody"),
                        Json::str("actual-release measured-load and permit checks composed with independent discharge-ticket admission"),
                        Json::str("execution-derived service and returned-material loss exposures with exact dated cash settlement"),
                        Json::str("exact quantile, interval, Brier and unclipped log forecast scores"),
                        Json::str("strict FMT-ENV-1 envelope and epistemic fragment verification"),
                        Json::str("local durable ledger verification and recovery preview"),
                        Json::str("verified public forecast lane inventory"),
                        Json::str("exact additive economic exposure and dated cash replay"),
                        Json::str("conserved molecular transitions and raw observational residuals"),
                        Json::str("paired forecast scorecards with complete declared denominators"),
                        Json::str("operation-specific source rights, inherited notices and confidentiality audits"),
                        Json::str("pinned civil-time projection with DST gap/fold rules"),
                    ]),
                ),
            ]);
            let reason = if runtime_ok {
                "Runtime shell (asupersync =0.7.0) and local durable ledger diagnostics are active; separate-OS-user sealer isolation remains unattached."
            } else {
                "Runtime probe failed and separate-OS-user sealer isolation remains unattached."
            };
            return Ok((VerbOutput::Doctor(JsonDocument(document)), Some(reason)));
        }
        Verb::RobotDocs => {
            if !(args.is_empty() || args.len() == 1 && args[0] == "guide") {
                return Ok((VerbOutput::RobotDocs(JsonDocument(robot_docs_view(args)?)), None));
            }
            VerbOutput::RobotDocs(JsonDocument(Json::obj(vec![
                ("registry", registry_json()),
                ("invocation", Json::str("fconc <verb> [options]; every response is JSON")),
                (
                    "global_options",
                    Json::Arr(vec![
                        Json::str("--json is optional and may appear anywhere"),
                        Json::str("--world Sim is optional; every other world is refused"),
                        Json::str("duplicate and unknown options are usage errors"),
                        Json::str("--name=value and --name value are both supported"),
                    ]),
                ),
                (
                    "twin_bounds_inputs",
                    Json::Arr(vec![
                        Json::str("twin bounds --input PATH accepts fconc.twin.bounds.v1 with a common PeriodOutput basis, finite nonnegative asset bounds, disclosures, requested linear functionals and max_pivots_per_endpoint."),
                        Json::str("The basis pins Clinker or Cement, MetricTonne, a nonempty period and population. A disclosure supplies an exact operator, value, noise_variance, provenance_cluster and scope_evidence; these declarations do not authenticate physical support."),
                        Json::str("Copies sharing a provenance cluster are fitted once and must agree on operator, value and noise. Only zero-noise disclosures constrain exact feasible-set bounds; positive-noise observations remain likelihood information."),
                        Json::str("CertifiedBounds contains exact lower/upper endpoints and independently checked original-row optimal certificates for the functional and its negative. InfeasibleCertified carries a verified Farkas contradiction; neither a missing vertex nor a budget limit proves infeasibility."),
                        Json::str("Incomplete queries report only verified endpoint or incumbent progress, no interval and no data-identifiability status, and degrade the command to exit 4. A certified infeasible supplied model is a completed audit with exit 0."),
                        Json::str("Data identifiability describes the fitted observation operator and remains separate from physical interval width, posterior contraction and empirical calibration. No prior is accepted; a noisy observed coordinate can be statistically identified while its feasible-set interval stays wide."),
                        Json::str("The district_bounds.json fixture bounds A at [800,1500], B at [500,1200], A+B at [2000,2000], A-B at [-400,1000] and noisy C at [0,1000] metric tonnes. This supplied Sim calculation is not an observed plant-output estimate, a sealed twin or permission to act."),
                    ]),
                ),
                (
                    "dispatch_load_qualification_inputs",
                    Json::Arr(vec![
                        Json::str(
                            "dispatch plan accepts fconc.dispatch.load-qualified-routes.v1 with the ticketed-route fields plus route_segments and load_evidence.",
                        ),
                        Json::str(
                            "Each route_segments entry names a declared route and its segment sequence. Each load_evidence entry names pour, load, route, truck, batch_us, added_site_hold_us and volume_yd3, and contains an exact fconc.load.limits.v1 audit.",
                        ),
                        Json::str(
                            "Audit vehicle, route sequence, departure time and requested volume must match the generated candidate. Permit scope must cover its truck, every declared segment and the whole loaded outbound interval; expiry exactly at arrival is allowed.",
                        ),
                        Json::str(
                            "Every original candidate retains independent load and ticket outcomes. Only candidates passing both reach insertion, exchange repair and the exact comparator; a failed required load withholds the whole pour.",
                        ),
                        Json::str(
                            "Selected trips carry stable load_audit_ref identities. The complete supplied input and all nested audits remain bound to the containing file's input_digest. At most 8192 load constraints are evaluated across all candidate evidence.",
                        ),
                        Json::str(
                            "Missing evidence withholds the candidate; duplicate or unmatched evidence identities refuse the request. The supplied Sim audit does not authenticate evidence, establish complete route law or driver HOS, or grant operational release.",
                        ),
                    ]),
                ),
                (
                    "dispatch_return_qualification_inputs",
                    Json::Arr(vec![
                        Json::str("dispatch plan also accepts fconc.dispatch.return-qualified-routes.v1: every load-qualified-route field plus returned_inventory containing a complete fconc.load.returns.v1 replay."),
                        Json::str("The final return-book clock must equal the dispatch as_of_us. Every original source truck, including terminal source history, must be an exact registered one-slot truck."),
                        Json::str("Active Returned, Quarantined and Reassigned material withholds every fresh-batch candidate on its source truck with 866. Expiry, partial cleanup and refused disposal keep the remaining material in custody; no future cleanup time is inferred."),
                        Json::str("All original candidates retain independent custody, load and ticket outcomes. Only their intersection reaches insertion, repair and the exact comparator. Selected trips link both load_audit_ref and return_audit_ref by unchanged identities."),
                        Json::str("return_qualification retains per-truck lot witnesses, combined candidate verdicts and the full inventory replay. The embedded inventory digest identifies the containing dispatch input bytes, not a separately encoded nested object."),
                        Json::str("Use fixtures/dispatch/return_qualified_routes.json and return_cleared_routes.json to compare a truck carrying expired material with an explicitly permitted and source-job-charged cleanup. Clearance removes only this custody exclusion; shifts, routes and other commitments remain binding."),
                        Json::str("This is supplied Sim custody at one new-batch decision. Past candidate starts and rolling use are rejected; inventory completeness, execution, legal authority and driver HOS are not established, and permission_to_release remains false."),
                    ]),
                ),
                (
                    "load_limits_inputs",
                    Json::Arr(vec![
                        Json::str("load limits --input PATH accepts fconc.load.limits.v1 with units, context, gross components, required_constraints and every supplied constraint."),
                        Json::str("Units are explicit lb, ft and yd3. Gross adds certified tare, batch-scale observations, retained material and fuel/water exactly once, with conservative absolute uncertainties and evidence references."),
                        Json::str("Every bridge, axle-group, gross, GVWR, posting, permit and drum constraint remains binding. Bridge limits use nearest-500-lb rounding with a pinned tie rule, table edition and measured-spacing convention."),
                        Json::str("Missing required constraints, evidence, rule editions, route law, axle configuration or rounding policies remain Indeterminate and refuse admission with 103. Invalid vehicle, route or half-open time permit scope refuses 104."),
                        Json::str("Independent axle-group observations must admit consistent nonnegative axle masses and composed gross. Measured bridge spans must fit one axle layout, and repeated drum volumes must intersect. Contradictory observations cannot produce admission."),
                        Json::str("CompletedAudit preserves compliant, exceeded and indeterminate checks and every supplied input. Its admissible flag covers only the declared Sim rules and manifest; permission_to_release is always false."),
                    ]),
                ),
                (
                    "load_returns_inputs",
                    Json::Arr(vec![
                        Json::str("load returns --input PATH accepts fconc.load.returns.v1 with as_of_us, money, opening_lots and events. See fixtures/returns/lifecycle.json for a complete replay."),
                        Json::str("Wet mass and contained physical_water_ug are canonical microgram integer strings; physical water is included in wet mass and is not SSD dosage. Density supplies derived volume only. Opening balances name unique source loads, original jobs, trucks, first contact, source evidence and exact carrying costs."),
                        Json::str("Splits consume the entire parent into exact mass/water partitions and conserve carrying cost. Children retain source lineage, first contact, the inclusive fresh_until deadline and lifetime drum-turn limits. Expiry creates no children or money and preserves truck custody; explicit quarantine also preserves that custody in its child."),
                        Json::str("Reassignment requires an independently accepting order and its explicit discharge term. Actual delivery checks the stored term and authority again without spending quantity twice. FirstContact and already observed named anchors are supported; an unconfirmed future named anchor refuses."),
                        Json::str("Fresh reuse, stabilization and secondary-product transfers require source evidence plus destination-scoped authority. Disposal/reclaim remain available to expired or quarantined material under scoped permits. Every authority budget is shared across descendants; conflicting definitions refuse."),
                        Json::str("Terminal batch/processor/reclaimer transfers are supplied material contributions, not modeled fresh batches or recovered-product yields. External wash water has a separate measured inflow and separately permitted terminal outflow. Incurred charges must name the original source job and remain separate from carrying cost."),
                        Json::str("Exact semantic event retries preserve their first outcome without consuming inventory, authority budget or money twice. Refused requests preserve material/cost state while monotone time and valid cumulative-turn observations remain recorded. A changed event identity payload refuses 231."),
                        Json::str("CompletedReplayAudit retains every event outcome, immutable genealogy, custody, conservation balances, job charges, water streams, authority use and full supplied input. permission_to_release is false; source authenticity, actual execution, material quality and operational ledger posting are outside this supplied Sim replay."),
                    ]),
                ),
                (
                    "dispatch_driver_qualification",
                    Json::Arr(vec![
                        Json::str("dispatch plan also accepts fconc.dispatch.driver-qualified-routes.v1: every return-qualified field plus driver_clocks and driver_assignments. Each roster entry holds a complete fconc.driver.clocks.v1 clock and explicit available on-duty intervals at the exact planning decision."),
                        Json::str("Each assignment names an original generated candidate by pour, load, route, truck, batch_us and added_site_hold_us, plus driver, maximum air-mile radius and evidence. Duplicate, unmatched or rewritten identities refuse. Missing assignments withhold affected schedules."),
                        Json::str("The generated outbound and return legs are driving; batching, site service and turnaround remain on-duty. Trips may replace only declared available OnDuty time; fixed work and rest remain unchanged. Every selected trip occupies its driver through complete return and turnaround."),
                        Json::str("Insertion, repair and the exact comparator all audit complete chronological driver schedules. A driver can neither run overlapping trucks nor spend the same remaining duty allowance independently on multiple pours. Repair can reroute an incumbent even when its truck, plant and pump do not conflict."),
                        Json::str("driver_qualification retains original candidate bindings and baseline clocks; driver_schedule contains selected assignments and reconstructed-clock audits separately for insertion, repair and oracle. Selected trips carry driver and stable driver_audit_ref links. One supplied driver is supported per generated timing."),
                        Json::str("This mode is a supplied new-batch Sim decision. Driver records, applicable law, inventory completeness and actual execution are not authenticated; permission_to_release is false. Both rolling replan formats reject driver-qualified snapshots until duty-history continuity is bound."),
                    ]),
                ),
                (
                    "driver_clocks_inputs",
                    Json::Arr(vec![
                        Json::str("driver clocks --input PATH accepts fconc.driver.clocks.v1: one identified driver, exact decision and coverage, a supplied federal property-carrier rule pin, 60/7 or 70/8 cycle, carrier-day origin and complete ordered duty intervals. See fixtures/hos/driver_clocks_ordinary.json and driver_clocks_short_haul.json."),
                        Json::str("Every instant and duration is a canonical integer string in microseconds. Segments partition coverage without gaps or overlap; missing support stays unknown. Fixed daily-rest, driving, elapsed-window, non-driving-break and cumulative-duty rules cannot be raised by input configuration."),
                        Json::str("Carrier days are consecutive designated 24-hour periods. Air-mile radius is a supplied geodesic upper bound from the normal reporting location, independent of road travel time and distance. A short-haul claim includes return/release clocks and retained-record evidence."),
                        Json::str("Ordinary thirty-minute breaks may combine non-driving statuses, including other on-duty work. The specific ready-mix waiting provision and construction restart have separate eligibility reports; an unproven exception never removes independent ordinary limits."),
                        Json::str("CompletedAudit retains historical and planned findings, exception eligibility and exact clocks at the decision and planned end. Failed planned admission carries 105; a completed audit remains a successful calculation. Recorded evidence is supplied, not authenticated; permission_to_release is false. Split-sleeper extensions, adverse/emergency relief and general intrastate rules are outside this profile."),
                    ]),
                ),
                (
                    "load_adjust_inputs",
                    Json::Arr(vec![
                        Json::str("load adjust --input PATH accepts fconc.load.adjust.v1 with a versioned protocol, independent measured/physical starting quantities and an ordered receipt stream."),
                        Json::str("Protocols are Forbidden, SingleBeforeDischarge or Incremental with an inclusive discharged-fraction bound. Authorizers, location/channel/time windows, per-increment caps, cumulative water, remaining binder and w/cm are checked independently."),
                        Json::str("admit, mixing, sample and measured_discharge update only the measured book. actual_add and actual_discharge update only physical truth, even when an addition was unauthorized."),
                        Json::str("Mixing revolutions are cumulative since the named increment. Representative samples name their increment. Repeated semantic receipts preserve the first outcome without changing either state; conflicting receipt reuse refuses 107."),
                        Json::str("Every event id is a nonblank stable reference of at most 1024 UTF-8 bytes. Physical water sources require explicit quantities, including zero for known absence; missing or null sources refuse 198."),
                        Json::str("Per-event protocol refusals remain visible in a completed audit alongside actual physical changes. Top-level success means the supplied replay completed; permission_to_actuate is always false."),
                        Json::str("Discharge is homogeneous. Empty-load w/cm is null. The command adds no phase-evolution, strength, source-authentication or field-qualification claims."),
                    ]),
                ),
                (
                    "dispatch_replan_inputs",
                    Json::Arr(vec![
                        Json::str("dispatch replan --input PATH accepts fconc.dispatch.replan.v1 or fconc.dispatch.qualified-replan.v1 with initial, selection and 1..=32 ordered revisions."),
                        Json::str("Legacy replay uses finite fconc.dispatch.plan.v1 snapshots. Qualified replay requires fconc.dispatch.load-qualified-routes.v1 for the initial snapshot and every revision; qualification cannot be downgraded. Each initial pour is explicitly selected by stable load/alternative names or waitlisted with trips=null."),
                        Json::str("Each revision supplies a unique id, a complete scenario, an exact freeze_until_us string and explicit frozen pour/load identities. Decision clocks cannot move backward; each freeze horizon must be at or after its decision time."),
                        Json::str("Started, completed, imminent and explicitly frozen trips retain their original phases. Keep downtime and other work in commitments; do not book retained trips again."),
                        Json::str("A held partial pour retains discharged volume and occupied capacity and can resume when a feasible continuation returns. A withdrawn future start is never treated as executed just because the clock advances."),
                        Json::str("Outputs distinguish complete-pour volume from discharged volume, preserve hold/search-limit reasons, and globally withhold new dispatch when retained capacity conflicts."),
                        Json::str("Qualified replay applies all supplied ticket and measured-load checks before every revision. Only identities from the verified initial selection or private prior checkpoint can regenerate past starts; current evidence must match those historical candidates and the valid future candidates."),
                        Json::str("Historical admitting audits remain distinct from current eligibility audits, with snapshot identities and canonical snapshot digests. A newly invalid fixed candidate holds its pour while its original occupancy and history remain recorded."),
                        Json::str("The command verifies the original timetable and uses only internally produced checkpoints between revisions. It does not accept caller-authored checkpoints or establish evidence authenticity, complete route law, driver HOS, actual execution or dispatch permission."),
                    ]),
                ),
                (
                    "dispatch_route_simulation_inputs",
                    Json::Arr(vec![
                        Json::str("dispatch simulate --input PATH accepts fconc.dispatch.simulate.routes.v1 with a routes-only snapshot, insertion or repair strategy, and an exact until_us horizon."),
                        Json::str("Optional delays add nonnegative batching, outbound, unloading and inbound microseconds per pour/load. Outages close complete resources over half-open intervals. Cancellations name a pour and at_us. desk_ranks orders simultaneous acquisitions by rank, then stable identities."),
                        Json::str("The initial feasible schedule remains separate from actual batching, travel, pump service, washout and return events. Completed resources release before same-tick cancellations/outages and new acquisitions."),
                        Json::str("Already batched undelivered material remains in truck custody; elapsed planned return times do not free that truck. requested_yd3 equals delivered_yd3 plus retained_yd3 plus unbatched_yd3 at every reported stop."),
                        Json::str("EventLimit and WorkLimit produce degraded exit 4 with the complete partial state. Horizon and blocked states preserve unresolved loads. All exact quantities are canonical decimal strings, and the result binds the exact input bytes."),
                        Json::str("This slice is TimingAndCapacityOnly with permission_to_release=false. Qualified ticket/load/return/driver snapshots refuse rather than silently losing their checks. Actual delayed phases do not recheck planned shift ends, driver hours, discharge terms or measured-load limits. It is not a sealed traffic world or operational release."),
                    ]),
                ),
                (
                    "dispatch_ticketed_simulation_inputs",
                    Json::Arr(vec![
                        Json::str("dispatch simulate --input PATH also accepts fconc.dispatch.simulate.ticketed.v1: an unchanged route-mode simulation document plus exactly one ticket per requested pour/load."),
                        Json::str("Each ticket declares a dated edition, source, validity interval, clock anchor, start assessment, explicit minute/revolution limits, immutable observed first_contact or batch_start, and independent actual-event readings and release_forecast."),
                        Json::str("Release admission uses actual batch completion and a nominal route forecast from that instant, without future realized disruptions. Pump admission uses actual arrival, queue and discharge-start clocks. Exact equality passes; failure 101 retains at the plant, and failure 102 returns undischarged material in truck custody."),
                        Json::str("Revolution readings name actual departure_revs, arrival_revs and discharge_revs. Release forecasts separately supply to_discharge_revs and any future stated_anchor_revs; planned ticket alternatives are never substituted for actual readings."),
                        Json::str("The report binds ticket contracts, gate decisions, exact clock/counter snapshots and causal physical event indices. Finish assessment refuses explicitly. TimingCapacityAndSuppliedDischargeTerms remains supplied Sim data with permission_to_release=false; measured-load, driver-hours and source authentication are outside this mode."),
                    ]),
                ),
                (
                    "dispatch_actual_load_qualification_inputs",
                    Json::Arr(vec![
                        Json::str("dispatch simulate --input PATH also accepts fconc.dispatch.simulate.load-qualified.v1 with exactly schema, simulation, route_segments and load_evidence. simulation is the complete existing ticketed wrapper over an unqualified route snapshot."),
                        Json::str("route_segments rows name a route and its ordered segments. Each load_evidence row names pour, load, route, volume_yd3, observed_at_us, available_at_us and valid_until_us, and contains an unchanged fconc.load.limits.v1 audit."),
                        Json::str("Release requires batch_completed <= observed_at <= available_at <= actual_departure < valid_until. The audit time, selected truck, route sequence and requested volume must bind actual execution; planned context is never rewritten into passing evidence."),
                        Json::str("The existing exact load auditor checks all supplied gross, axle, bridge, GVWR, posting, drum and permit constraints. Permits must cover the half-open journey from actual departure through nominal arrival; expiry exactly at arrival passes. Future realized travel delay or outages do not enter this prediction."),
                        Json::str("Missing, stale, unavailable, misbound or noncompliant evidence holds the load at the plant, retains all completed material and truck custody, and creates no departure or ready event. Ticket and load verdicts remain independent; a passing ticket may share the Held event with a refused load check."),
                        Json::str("load_checks preserve actual batch/release clocks, nominal arrival, source_event, unchanged standalone audit or error, binding findings and refusal. Checks appear only when their owning event commits within both budgets; bounded prefixes contain no future actual check."),
                        Json::str("The containing input_digest binds every nested audit; load_audit_digest_scope is ContainingDispatchInputFile. A separate canonical result_digest binds normalized declarations and execution. The simulation_load_limits.json fixture retains all 8 cubic yards when release at minute 7 would reach nominal arrival at minute 9 after permit expiry at minute 8."),
                        Json::str("This mode reports TimingCapacitySuppliedDischargeTermsAndActualReleaseLoadLimits and permission_to_release=false. Availability, freshness and legal scope remain supplied declarations; actual future journey validity, source authentication, complete route law and driver HOS remain outside this mode."),
                    ]),
                ),
                (
                    "dispatch_actual_driver_qualification_inputs",
                    Json::Arr(vec![
                        Json::str("dispatch simulate --input PATH also accepts fconc.dispatch.simulate.driver-qualified.v1 with exactly schema, simulation, driver_clocks and driver_assignments. simulation is the complete measured-load-qualified wrapper."),
                        Json::str("Each driver_clocks row supplies history as fconc.driver.clocks.v1 ending exactly at the initial decision, staffed_until_us, standby_max_air_miles (explicit null allowed), and evidence. Each driver_assignments row binds an original pour/load to driver, selected truck, route, max_air_miles and evidence."),
                        Json::str("One driver is acquired with actual batching and stays occupied until actual Ready. Explicit staffed continuation is OnDuty; unsupported idle continuation is Unknown. Elapsed physical travel is Driving, while elapsed truck outages are OnDuty. No automatic rest, relief driver or handoff is invented."),
                        Json::str("Batch, actual departure and actual site-return admission each audit the observed prefix plus only the nominal next driving leg. Future realized delays/outages and initial future short-haul return/release claims cannot establish admission. Ignored claims are reported, and ordinary rules remain independently available."),
                        Json::str("A failed departure holds all batched material at the plant. A failed return creates DriverHeld at the site, retaining the driver, truck and any undisposed material without a fabricated Returned or Ready event. Already completed delivery remains delivered."),
                        Json::str("driver_checks bind their effective clock, independent audit, stage and nominal leg to a committed source_event. Budget prefixes expose no check for an uncommitted event. Final driver_states retain observed clocks and current occupancy; input/result digests bind declarations and execution."),
                        Json::str("The simulation_driver_hours.json fixture has eight minutes left in the driving window. Nominal batching and outbound travel pass initially, but a five-minute batch delay makes actual minute-seven departure project minute-nine arrival and refuse 105. Ticket/load checks pass and all eight cubic yards remain on the truck."),
                        Json::str("TimingCapacitySuppliedDischargeTermsLoadLimitsAndActualDriverHours remains supplied Sim data with permission_to_release=false. Later realized driving excursions remain visible in observed clocks; source authentication, full rule discovery, relief policy and real dispatch remain outside this mode."),
                    ]),
                ),
                (
                    "dispatch_simulation_inputs",
                    Json::Arr(vec![
                        Json::str("dispatch simulate --input PATH accepts fconc.dispatch.simulate.v1: initial finite plan snapshot, until_us, budget and ordered events."),
                        Json::str("budget requires exact max_records and max_decisions strings. Events carry unique id, at_us and kind: release_order with order, cancel_unstarted with pour, or block_resource with commitment."),
                        Json::str("Completed resources release before same-time reveals; reveals revalidate the schedule before batch acquisition. Only acquired trips generate physical completion events."),
                        Json::str("cancel_unstarted withdraws only unstarted loads. Acquired trips retain their supplied phases. This timing/capacity simulation does not dispose of returned material or provide load/HOS/quality admission."),
                        Json::str("A complete clock horizon may still contain waitlisted orders. Exit 4 reports the last committed event tick when a record or decision budget ends the run."),
                    ]),
                ),
                (
                    "dispatch_economics_inputs",
                    Json::Arr(vec![
                        Json::str("dispatch economics --input PATH accepts fconc.dispatch.economics.v1 containing a route-mode, ticketed, load-qualified or driver-qualified route simulation and a complete economic contract."),
                        Json::str("Every requested pour/load needs terms: promised_by_us, initial service/return valuations, delay quanta per microsecond, unserved/cancellation charges and retained-return quanta per cubic yard."),
                        Json::str("The contract preserves project, covered period and monetary axes. Positive discount knots start at the decision with factor one and use exact interpolation without extrapolation."),
                        Json::str("Actual lifecycle events drive the same exposure identities through recognition, remeasurement and release. payments remain explicit full settlements after final outcomes. Optional partial_payments add remaining_quanta for the unpaid loss; zero remainder stays open. All payments for one load/component need distinct dates, and final settlement follows every installment. A budget-limited boundary defers same-time cash and remaining marks."),
                        Json::str("Ticketed, load-qualified and driver-qualified execution use the same internally admitted physical run. Admission refusal affects losses only through actual contractual outcome events; no refusal code, driver hour or stranded truck is itself priced. The hashed execution retains complete declarations, gate checks and observed driver states independently of every economic price or payment."),
                        Json::str("A delivered load whose return is refused keeps its material exposure released and its service outcome final. A loaded truck stranded before delivery retains its unresolved material mark until an implemented final event. Valid service installments never clear custody, and later cash dates never advance observed driver clocks."),
                        Json::str("Outputs retain the execution, every causal posting, open obligations, actual cash and an exact zero-residual PV reconciliation. Supplied additive losses do not establish profit, a policy score, sealer qualification or dispatch permission."),
                    ]),
                ),
                (
                    "mix_comparison_inputs",
                    Json::Arr(vec![
                        Json::str("mix compare --input PATH accepts fconc.mix.compare.v1 with at=Acceptance, reference and candidate documented dispersion records, and an optional cement_response assumption."),
                        Json::str("Both scopes must match project, continuing family, protocol/version, criterion and fcr rule, specified strength, age/tolerance, specimen geometry/cure/lab/method, sampling point and common population/time support. File-local labels and supplied MixVersionId digests are not authenticated records."),
                        Json::str("The existing exact required_average_strength calculation runs for each documented record and retains sample count/factor, both formula branches, governing branch, floor and margin. Mean-only comparisons, unmatched scopes and conflicting use of one record identity refuse 111."),
                        Json::str("Differences are ReferenceMinusCandidate. The fixture changes sd from 512 to 412 psi with 30 observations, changes the governing branch from IndividualTest to ThreeTestAverage, and reduces the required-average floor from 4692.96 to 4552.08 psi, an exact 140.88 psi difference."),
                        Json::str("Only a supplied positive Cement response per YieldedConcreteYd3 produces an equivalent cement delta. The fixture's 8 psi per lb/yd3 gives 17.61 lb/yd3; its supplied nominal 2026 USD 0.077/lb price gives USD 1.35597/yd3. Missing response or price leaves the corresponding quantity absent; increases remain negative deltas."),
                        Json::str("The report declares MatchedRequiredAverageFloor, acceptance_probability_status=NotEvaluated and actual_savings_established=false. This supplied Sim floor comparison does not establish probability equality, authenticate dispersion records, qualify a mix, issue acceptance or close GATE-QC-MATCH-01."),
                    ]),
                ),
                (
                    "mix_risk_inputs",
                    Json::Arr(vec![
                        Json::str("mix match-risk --input PATH accepts fconc.mix.match-risk.v1 with at=AcceptanceProbability, a common exact target_probability, the existing reference/candidate scope and dispersion records, and complete reference_law/candidate_law declarations."),
                        Json::str("Each law binds id, mix_version, evidence and an identical strictly increasing sampled_at_us schedule. A path has id, positive exact probability and signed offsets_psi for every test. Weights sum exactly to one, and every position has zero expected offset; incoherent or oversized laws refuse 111."),
                        Json::str("Every supplied whole-series path is checked against every individual-strength and overlapping three-test criterion. An exact weighted critical-mean quantile is combined with the documented required-average floor and nonnegative-strength support bound; no independence or normality is assumed."),
                        Json::str("Outputs preserve the target, achieved probabilities, overshoot, trigger intersection, binding constraints, each path threshold and dependence diagnostics. Effective counts describe model variance only. Both sides meet a common minimum target; their achieved probabilities can differ."),
                        Json::str("The dependence fixture keeps marginal sd at 512 psi but changes independent paths to common variation: at 99% target the required mean rises from 4692.96 to 5024 psi. The variance fixture retains common dependence while reducing sd to 412 psi and lowers the required mean from 5024 to 4824 psi."),
                        Json::str("ExactConditionalOnSuppliedLaw remains a supplied Sim model, with empirical_calibration=NotAssessed and no generalization to unlisted paths. Optional explicit cement response and price assumptions derive signed equivalents; this result does not authenticate records, establish actual savings or issue operational acceptance."),
                    ]),
                ),
                (
                    "mix_inputs",
                    Json::Arr(vec![
                        Json::str("mix solve --input PATH accepts fconc.mix.solve.v1; mix check additionally requires --recipe PATH with fconc.mix.recipe.v1 or a saved solve envelope."),
                        Json::str("Pin FullDeficitAbsorption and a nominal USD year. Use exact decimal strings or numerator/denominator string objects for quantities."),
                        Json::str("Cement, Scm and Filler use DryParticle density. Aggregate uses SSD density, oven-dry stock, and oven-dry moisture/absorption fractions."),
                        Json::str("The solver checks absolute volume, dosage water, finite stocks, minimum cementitious content, maximum water/cementitious ratio and maximum SCM fraction."),
                        Json::str("A complete optimum includes an independently verified original-row dual certificate. Budget exit 4 keeps a checked feasible batch and only a verified lower bound/gap when available."),
                        Json::str("The checker does not rerun optimization. It reports every original row and nonnegativity slack; a well-formed infeasible recipe is a completed audit with feasible=false."),
                        Json::str("Saved results must match exact scenario bytes, complete reconstructed masses and source properties, and their original-row proof. These supplied Sim results confer no material qualification or batching permission."),
                    ]),
                ),
                (
                    "quality_inputs",
                    Json::Arr(vec![
                        Json::str(
                            "Strength options are exact decimal psi strings, never binary floating-point values.",
                        ),
                        Json::str(
                            "Documented records support 15, 20, 25, or at least 30 tests; no interpolation is assumed.",
                        ),
                        Json::str(
                            "--no-record selects a separate table and cannot be combined with --sd-psi or --tests.",
                        ),
                        Json::str(
                            "quality evaluate takes semicolon-separated tests of comma-separated specimen strengths.",
                        ),
                        Json::str(
                            "Evaluation input order is chronological sample order; every supplied specimen is used.",
                        ),
                        Json::str(
                            "Evaluation specimens are standard-cured toy fixtures of the explicit --specimen size.",
                        ),
                        Json::str(
                            "--age-days and --protocol-age-days are exact positive decimals with whole-microsecond resolution; --tolerance-seconds is a nonnegative integer and defaults to zero.",
                        ),
                        Json::str(
                            "Protocol ages are 7, 28, 56 or 90 days; the actual age may differ within the explicit tolerance.",
                        ),
                        Json::str(
                            "Protocol, approval, lab, source and specimen IDs are synthetic fixture references, not verified evidence.",
                        ),
                        Json::str(
                            "Every supplied specimen is preassigned in the synthetic test plan and contributes to its mean.",
                        ),
                        Json::str("At least two 6x12 or three 4x8 specimens form one test."),
                        Json::str(
                            "quality cores takes exactly three in-place core strengths; its mean and minimum predicates are independent mathematical results.",
                        ),
                    ]),
                ),
                (
                    "forecast_inputs",
                    Json::Arr(vec![
                        Json::str(
                            "forecast score uses --rule quantile|winkler|wis|brier|categorical and --outcome. Scalar rules also require an explicit --unit label shared by every prediction and outcome; no unit conversion is performed.",
                        ),
                        Json::str(
                            "--quantiles 'LEVEL:VALUE:WEIGHT;...' requires strictly increasing levels in (0,1), nondecreasing values, and nonnegative weights with at least one positive weight. The score is a weighted pinball sum, without weight normalization.",
                        ),
                        Json::str(
                            "--rule winkler requires --alpha, --lower and --upper; alpha is the miscoverage probability in (0,1), and lower must not exceed upper.",
                        ),
                        Json::str(
                            "--rule wis requires --median and --intervals 'ALPHA:LOWER:UPPER;...'. Alphas strictly increase; intervals nest from widest to narrowest and contain the median. WIS divides the half-weighted median error plus alpha/2-weighted interval scores by K+0.5.",
                        ),
                        Json::str(
                            "--rule brier requires --probability and --outcome 0|1. --rule categorical requires --probabilities P0,P1,... and a zero-based --outcome index; at least two class probabilities must sum to exactly one.",
                        ),
                        Json::str(
                            "Binary Brier is (p-y)^2. Categorical Brier sums squared errors across every class, so the two-class categorical score is twice the corresponding binary score.",
                        ),
                        Json::str(
                            "Numeric inputs are exact decimals, without exponent, fraction or nonfinite syntax. Lists have at most 1024 entries; empty entries and flags for another rule are rejected.",
                        ),
                        Json::str(
                            "--unit starts with an ASCII letter and uses at most 64 letters, digits, _, ., /, ^ or -; examples are index_points, tonne and kg/m^3. Probability scores are dimensionless and do not accept --unit.",
                        ),
                        Json::str(
                            "All scores are lower-is-better hypothetical calculations. A finite quantile grid is not CRPS. Log scoring, witnessed registration, observed resolution and skill inference remain unavailable.",
                        ),
                    ]),
                ),
                (
                    "ledger_inputs",
                    Json::Arr(vec![
                        Json::str(
                            "Create the documented disposable Sim fixture with: cargo run --locked -p fconc-ledger --example durable_journal -- ./toy-ledger. The directory must not already exist.",
                        ),
                        Json::str(
                            "ledger verify --store PATH reads a local cell under a shared lock, rebuilds its committed journal/CAS/MMR and refuses uncommitted bytes. It never opens a writer or advances the writer epoch.",
                        ),
                        Json::str(
                            "ledger restore-verify requires --store PATH --cell N --seq N --last HASH --root HASH. Use all four components of an independently retained checkpoint; do not obtain the expected checkpoint from the backup being checked.",
                        ),
                        Json::str(
                            "Cell is a nonzero u64, sequence is a u64 including zero, and both hashes have exactly 64 hex digits. Counts are canonical decimal strings in JSON; output hashes are lowercase.",
                        ),
                        Json::str(
                            "ledger recover --store PATH is a read-only preview. It reports the committed checkpoint, uncommitted journal tail and orphan filenames; --apply is not implemented and is rejected before store access.",
                        ),
                        Json::str(
                            "Apply is available only through fconc_ledger::durable::recover(path, expected_checkpoint). It rechecks the complete checkpoint under an exclusive writer lock and archives interrupted bytes with a receipt before removal.",
                        ),
                        Json::str(
                            "An interrupted store makes verify/restore-verify refuse FCONC-REF-240, exit 6, with partial_recoverable describing the existing publication. Recovery preview itself succeeds without performing that recovery.",
                        ),
                        Json::str(
                            "Committed corruption refuses 222/exit 8, a held writer lock refuses 224/exit 6, and a restored frontier mismatch refuses 239/exit 8. Missing/unreadable store paths are foundation I/O failures.",
                        ),
                        Json::str(
                            "Orphan paths are relative to the store. relative_path is null for non-UTF-8 names; encoded_path_hex preserves their platform OsStr bytes. Path strings are data, never generated shell commands.",
                        ),
                        Json::str(
                            "These checks do not execute domain certificates, authenticate principals, verify witness anchors, reconcile external systems or authorize operational activity.",
                        ),
                    ]),
                ),
                (
                    "scenario_inputs",
                    Json::Arr(vec![
                        Json::str(
                            "econ replay, ledger audit and forecast replay accept --input PATH. Run the examples from the repository root; complete inputs are in fixtures/econ, fixtures/conservation and fixtures/forecast.",
                        ),
                        Json::str(
                            "Inputs are regular UTF-8 JSON files up to 4 MiB, with arrays up to 4096 items. Duplicate and unknown fields are refused. Exact amounts and times use canonical decimal strings; rationals may use already reduced numerator/denominator string objects.",
                        ),
                        Json::str(
                            "econ replay version 1 takes anchor_us, money {currency,nominal_year,basis} and ordered events. Events recognize, remeasure, partial_settle, settle or release an exposure; actual payment IDs, dates and amounts remain separate from valuations.",
                        ),
                        Json::str(
                            "partial_settle requires a nonempty cash array and remaining_value_major, the explicit current valuation of the unpaid obligation excluding those payments. It preserves the original exposure identity and Open state, even when the remaining value is zero. A later settle or release closes the exposure. Each payment keeps its own date and discount; see fixtures/econ/partial_settlement.json.",
                        ),
                        Json::str(
                            "Economic version and nominal_year are bounded JSON integers. Present values retain rational monetary quanta; supplementary major-unit output can be null when only its display denominator exceeds the exact size budget.",
                        ),
                        Json::str(
                            "ledger audit uses schema fconc.conservation.scenario.v1 with species formulas, reaction rows, opening stocks, transitions, quantizations and observations. Every touched species and element must close; raw observations are preserved and causal attribution is not invented.",
                        ),
                        Json::str(
                            "forecast replay uses schema FMT-FORECAST-REPLAY-1. Every expected series/period cell needs candidate and baseline registrations and a resolution field, explicitly null when unresolved. Partial periods have no complete mean; the full-panel mean requires every outcome.",
                        ),
                        Json::str(
                            "Original forecast registration/build/source SHA-256 references are preserved. Supplied labels and first-print declarations are unverified; replay contributes zero skill and performs no inference.",
                        ),
                        Json::str(
                            "Successful envelopes bind the exact input-file digest and complete replay output, so reusing a path cannot hide changed inputs. All three commands are read-only and retain conservative Sim claim limits.",
                        ),
                    ]),
                ),
                (
                    "investigation_inputs",
                    Json::Arr(vec![
                        Json::str(
                            "quality investigate --input PATH accepts the FMT-QUALITY-INVESTIGATION-1 marker with protocol, test and ordered events. Complete examples are fixtures/quality/investigation_no_core.json, investigation_cores.json and investigation_follow_up.json.",
                        ),
                        Json::str(
                            "protocol requires label, version (u16 decimal string), graph, specified_psi, age_days and specimen (6x12 or 4x8). test requires label, element, age_days and specimens, each with label and strength_psi. Quantities are exact decimal strings or canonical rational objects.",
                        ),
                        Json::str(
                            "The supplied graph label is a case-scope reference; the implementation executes the bounded individual-deficiency graph. IDs are file-local synthetic references. Protocol pin time is zero; sampling and assignment time is one microsecond; curing is standard, with zero age tolerance and reporting lag.",
                        ),
                        Json::str(
                            "Every event has action and only the operands for that action: validity {finding,determination}; structural {finding,evidence,determination}; ndt {evidence,determination}; cores {cores,disposition,determination}; additional_tests {disposition,evidence,determination}; remediation {evidence,determination}; skip {branch}; close {determination}.",
                        ),
                        Json::str(
                            "Element evidence is {element,claim}. A cores event needs exactly three {specimen,strength_psi,evidence} observations, distinct from the original acceptance specimens. Each supplied label is retained in the complete input and synthetic identity map.",
                        ),
                        Json::str(
                            "Each determination is null or {id,scope,branch,evidence,rationale}. scope requires protocol, version, graph, test and element. evidence is an array of claim labels. Missing or empty determinations refuse 871; mismatched case scope refuses 234. References are supplied, not authenticated authority.",
                        ),
                        Json::str(
                            "Branches are ValidityReview, StructuralCalc, ComparativeNdt, Cores, AdditionalTests, Remediation and Closure. Validity finding is LowStrengthConfirmed or TestInvalidated; structural finding is AdequacyNotSignificantlyReduced or SignificantlyReduced.",
                        ),
                        Json::str(
                            "Core disposition is NoFurtherAction, AdditionalTestsRequired or RemediationRequired. Additional-testing disposition is NoFurtherAction or RemediationRequired. Core arithmetic alone does not select a disposition, close a branch or authorize acceptance.",
                        ),
                        Json::str(
                            "The output retains the original test, every case finding, exact core assessment, ordered trace, pending mandatory branches and complete supplied input. An invalidated test remains visible. Exact repeated events are idempotent, while changed findings and skipped mandatory obligations refuse.",
                        ),
                        Json::str(
                            "This is a read-only supplied Sim replay. It opens no durable case, authenticates no engineering report and does not execute remediation. Successful envelopes bind the exact file bytes and complete result; all decision and operational claim limits remain false.",
                        ),
                    ]),
                ),
                (
                    "availability_inputs",
                    Json::Arr(vec![
                        Json::str(
                            "sources availability --input PATH accepts fconc.sources.availability.v1 with source, as_of_us, clocks, events, archive, support_requests and assertions. The complete example is fixtures/sources/availability.json.",
                        ),
                        Json::str(
                            "clocks requires regulatory_effective_us, reporting_deadline_us and publication_policy, with explicit nulls when absent. A publication policy is {registered_at_us,window,evidence}; its registration must precede the reporting deadline. Every window is {start_us,end_us}, an exact half-open UTC interval.",
                        ),
                        Json::str(
                            "Events use kind and at_us. Fetch additionally requires response {status,api_error,schema_valid,records,zero_evidence,withheld} and published_at_us. Status and record counts are canonical integer strings; evidence is a lowercase 64-digit content reference or null where permitted.",
                        ),
                        Json::str(
                            "ExpirePublicationWindow is an explicit event and requires a preregistered elapsed window. TemporarilyUnavailable, AccessRegression and Discontinued require evidence. FormallyRepealed additionally requires rule and effective_us. A deadline alone never retires a source.",
                        ),
                        Json::str(
                            "Fetch failures take precedence over purported zeros. An empty successful response is NotYetPublished unless it carries true-zero evidence or a withholding marker. An observed release needs its publication timestamp. Late recovery is retained without erasing expiry; repeal or discontinuation remains retired.",
                        ),
                        Json::str(
                            "archive has kind, audited_at_us and evidence. AuthenticVintages adds coverage; Partial adds coverage and ordered nonoverlapping gaps; ProspectiveOnly adds since_us. Historical coverage cannot extend beyond the audit, and an audit cannot postdate the scenario cutoff.",
                        ),
                        Json::str(
                            "Each support request is {support,as_of_us,capture}. A capture is null or {support,published_at_us,captured_at_us,first_print,evidence}. All supplied captures must support the requested interval, be first prints, and satisfy publication <= capture <= as-of. Prospective-only admission requires an actual capture published since collection began.",
                        ),
                        Json::str(
                            "Each assertion requires facet, claim, catalog_digest, searched_at_us, exclusions, coverage and supersedes. Facets are Identity, Capacity, RealizedProduction, Flows and OwnershipStatus. Claim is NoComprehensiveSeriesFound, SeriesAvailable or {kind:SparseOnly,count:positive integer string}. Coverage is exact and between zero and one.",
                        ),
                        Json::str(
                            "Assertions are scoped to the source, facet, searched catalog, search date and exclusions; they never establish universal absence. supersedes is null, an exact current-head digest or previous. Revisions retain immutable prior bytes and cannot move search time backwards. Exact retries never roll back a current head.",
                        ),
                        Json::str(
                            "Every supplied event, policy registration, archive audit and assertion search must be available by as_of_us. Individual support failures remain visible as admitted=false with refusal 278 while a complete audit exits 0. The output preserves the input and reports all five clocks, history, archive checks and assertion hashes.",
                        ),
                        Json::str(
                            "This command does not fetch, write, verify evidence, register a policy or establish forecast skill. Metadata and references remain supplied and unverified. Its exact file digest and complete result bind the conservative Sim envelope.",
                        ),
                    ]),
                ),
                (
                    "source_inputs",
                    Json::Arr(vec![
                        Json::str(
                            "sources audit --input PATH accepts schema fconc.sources.rights.v1, sources, output_work_kind and request. Complete examples are fixtures/sources/attribution.json and unhashed_terms.json.",
                        ),
                        Json::str(
                            "Every sources item has source (a supplied ASCII catalog key), work_kind, terms_sha256 (64 lowercase SHA-256 hex digits or null), matrix and conf. All supplied sources are treated as ancestors; missing real ancestry is not authenticated.",
                        ),
                        Json::str(
                            "work_kind and output_work_kind are SourceMaterial, Database, DerivedDatabase, CollectiveDatabase or ProducedWork. The requested sharing operation must match the output kind.",
                        ),
                        Json::str(
                            "Matrix keys are Access, InternalAnalysis, CommercialAnalysis, Adaptation, CacheForReuse, RedistributeSource, PublishProducedWork, RedistributeDatabase and RedistributeDerivedDatabase. Missing operations are Unknown; missing terms makes permissive non-Access rights Unknown.",
                        ),
                        Json::str(
                            "A right is the string Granted or Unknown, or an object with kind. GrantedWith needs obligations; RequiresPermission needs grant (SHA-256 reference or null); Denied needs basis. Granted and Unknown objects accept only kind.",
                        ),
                        Json::str(
                            "Each obligation is an object with kind and operands: Attribution {notice}, ShareAlike {licence,scope}, NonCommercialPurpose, NoSharedAdaptation, CacheLimit {max_age_us}, KeyHolderOnly {env}, ContractualUse {contract}, KeepNotice {text}. Digests are lowercase SHA-256 references; cache ages are canonical u64 decimal strings.",
                        ),
                        Json::str(
                            "request requires operation, purpose (Commercial or NonCommercial) and destination. Commercial internal analysis must select CommercialAnalysis, not InternalAnalysis. Optional fields are output_licence, notice, grants, cache_age_us, available_credentials, accepted_contracts and shared_adaptation. No credential values are read.",
                        ),
                        Json::str(
                            "notice is an array of {source,obligation}. grants is an array of {reference,source,operation,terms_sha256,waived_obligations}; each permission is scoped to one source, operation and terms. available_credentials lists names, and accepted_contracts lists contract digests.",
                        ),
                        Json::str(
                            "conf and destination are Public or objects with optional tenants, firms, cbi_sources (arrays of labels), personal_data (boolean) and embargo_until_us (i64 decimal string or null). CBI source names must occur in sources. Labels are synthetic fixture references, not identity admission.",
                        ),
                        Json::str(
                            "A successful audit exits 0 even when admitted is false: inspect violations for every blocked ancestor and operation_rights for all nine meets. No requested access, cache or publication is executed. Parser or invalid-ancestry errors use the enclosing refusal.",
                        ),
                        Json::str(
                            "All source rights, grants, terms, ancestry and labels are supplied and unverified. Repeated identical ancestors deduplicate; conflicting records under the same key refuse. The output retains the input digest and every inherited obligation.",
                        ),
                    ]),
                ),
                (
                    "limits",
                    Json::Arr(vec![
                        Json::str("Finite-record factors and the no-record table remain FACT[U], pending OPEN-QUAL-3."),
                        Json::str(
                            "Low results emit mathematical triggers; they do not issue acceptance or structural sign-off.",
                        ),
                        Json::str(
                            "The core API and supplied case replay support a bounded Sim individual-deficiency investigation and additive exposure accounting. Source/authority verification, general graph execution and automatic linkage between those domains remain unimplemented.",
                        ),
                    ]),
                ),
            ])))
        }
        Verb::RefusalExplain => {
            if args.len() != 1 {
                return Err(CliError::usage("refusal explain requires one active code, such as 131 or FCONC-REF-131"));
            }
            let text = args[0].strip_prefix("FCONC-REF-").unwrap_or(&args[0]);
            let number = u16::try_from(integer(text, "code")?)
                .map_err(|_| CliError::usage("Refusal code is outside the registered range"))?;
            let code = RefusalCode::from_number(number)
                .ok_or_else(|| CliError::usage(format!("No active refusal is registered as FCONC-REF-{number}")))?;
            VerbOutput::RefusalExplain(RefusalOutput(code))
        }
        Verb::ForecastLanes => {
            no_options(args)?;
            VerbOutput::ForecastLanes(ForecastLanes)
        }
        Verb::KilnClinker => kiln::clinker(args)?,
        Verb::KilnCalcine => kiln::calcine(args)?,
        Verb::BatchWater => water::balance(args)?,
        Verb::YieldAudit => yield_audit::replay(args)?,
        Verb::DispatchPlan => dispatch_plan::plan(args)?,
        Verb::DispatchReplan => dispatch_plan::replan(args)?,
        Verb::DispatchSimulate => return dispatch_plan::simulate(args),
        Verb::DispatchEconomics => return dispatch_plan::economics(args),
        Verb::TwinBounds => return twin::bounds(args),
        Verb::TwinPlants => plants::plants(args)?,
        Verb::TwinTerminals => terminals::terminals(args)?,
        Verb::TwinAsh => ash::ash(args)?,
        Verb::GymPlay => gym::play(args)?,
        Verb::GymLoads => gym::loads(args)?,
        Verb::GymCompare => gym::compare(args)?,
        Verb::GymEnv => gym::env(args, &mut std::io::stdin().lock(), &mut std::io::stdout().lock())?,
        Verb::RawmixSolve => return rawmix::solve(args),
        Verb::MixSolve => return mix::solve(args),
        Verb::MixCheck => mix::check(args)?,
        Verb::MixCompare => mix_compare::compare(args)?,
        Verb::MixMatchRisk => mix_risk::match_risk(args)?,
        Verb::MaturityApplicability => maturity::replay(args)?,
        Verb::RawmixCheck => rawmix_check::check(args)?,
        Verb::MarketReserve => market_reserve::compare(args)?,
        Verb::DispatchReservations => reservations::replay(args)?,
        Verb::LoadCheck => load::check(args)?,
        Verb::LoadAdjust => adjustment::run(args)?,
        Verb::LoadLimits => load_limits::run(args)?,
        Verb::LoadReturns => load_returns::run(args)?,
        Verb::DriverClocks => driver_clocks::run(args)?,
        Verb::QualityFcr => quality_fcr(args)?,
        Verb::QualityEvaluate => quality_evaluate(args)?,
        Verb::QualityCores => cores::check(args)?,
        Verb::QualityInvestigate => investigation::replay(args)?,
        Verb::QualitySeason => quality_season::replay(args)?,
        Verb::EvidenceDerive => evidence_derive(args)?,
        Verb::ForecastScore => forecast::score(args)?,
        Verb::ForecastReplay => scorecard::replay(args)?,
        Verb::EconReplay => econ::replay(args)?,
        Verb::SourcesAudit => sources::audit(args)?,
        Verb::SourcesAvailability => source_availability::inspect(args)?,
        Verb::LedgerAudit => conservation::audit(args)?,
        Verb::LedgerVerify => ledger::check(args)?,
        Verb::LedgerRestoreVerify => ledger::restore(args)?,
        Verb::LedgerRecover => ledger::preview(args)?,
        Verb::EnvelopeVerify => envelope_verify(args)?,
        Verb::TimeProject => time::project(args)?,
    };
    Ok((output, None))
}

fn envelope_verify(args: &[String]) -> Result<VerbOutput, CliError> {
    let opts = options(args, &["file", "json-input"], &["epistemic-fragment"])?;
    let raw = match (opts.optional("file"), opts.optional("json-input")) {
        (Some(path), None) => {
            let bytes = std::fs::read(path)
                .map_err(|err| CliError { exit: 5, code: None, what: format!("Cannot read {path:?}: {err}") })?;
            if bytes.len() > 4 * 1024 * 1024 {
                return Err(CliError::usage("Envelope input exceeds 4 MiB verification limit"));
            }
            String::from_utf8(bytes)
                .map_err(|err| CliError { exit: 8, code: None, what: format!("Input {path:?} is not valid UTF-8: {err}") })?
        }
        (None, Some(text)) => {
            if text.len() > 4 * 1024 * 1024 {
                return Err(CliError::usage("Envelope input exceeds 4 MiB verification limit"));
            }
            text.to_owned()
        }
        (Some(_), Some(_)) => return Err(CliError::usage("Supply either --file or --json-input, not both")),
        (None, None) => return Err(CliError::usage("envelope verify requires --file PATH or --json-input JSON")),
    };
    let input_digest = hash_bytes(raw.as_bytes()).to_hex();
    if opts.switch("epistemic-fragment") {
        let ep = fconc_wire::decode::decode_epistemic_fragment(&raw).map_err(|err| CliError {
            exit: err.exit,
            code: err.refusal,
            what: err.detail,
        })?;
        return Ok(VerbOutput::EnvelopeVerify(JsonDocument(Json::obj(vec![
            ("verified", Json::Bool(true)),
            ("mode", Json::str("epistemic_fragment")),
            ("input_digest", Json::str(&input_digest)),
            ("v", Json::Null),
            ("contract_version", Json::Null),
            ("verb", Json::Null),
            ("status", Json::Null),
            ("exit", Json::Null),
            ("world_kind", Json::Null),
            ("effect_state", Json::Null),
            ("refusal_code", Json::Null),
            ("weakest_class", Json::str(&ep.weakest_class)),
            ("next_actions_count", Json::str("0")),
            ("receipts_count", Json::str("0")),
        ]))));
    }
    let decoded = fconc_wire::decode::decode_envelope(&raw).map_err(|err| CliError {
        exit: err.exit,
        code: err.refusal,
        what: err.detail,
    })?;
    Ok(VerbOutput::EnvelopeVerify(JsonDocument(Json::obj(vec![
        ("verified", Json::Bool(true)),
        ("mode", Json::str("envelope")),
        ("input_digest", Json::str(&input_digest)),
        ("v", Json::Int(i128::from(decoded.v))),
        ("contract_version", Json::str(&decoded.contract_version)),
        ("verb", Json::str(&decoded.verb)),
        ("status", Json::str(&decoded.status)),
        ("exit", Json::Int(i128::from(decoded.exit))),
        ("world_kind", Json::str(&decoded.world_kind)),
        ("effect_state", Json::str(decoded.effect_state.wire())),
        (
            "refusal_code",
            decoded.refusal_code.map_or(Json::Null, |code| Json::Str(code.to_string())),
        ),
        ("weakest_class", Json::str(&decoded.epistemic.weakest_class)),
        ("next_actions_count", Json::Str(decoded.next_actions_count.to_string())),
        ("receipts_count", Json::Str(decoded.receipts_count.to_string())),
    ]))))
}

fn evidence_derive(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["transform", "inputs"], &[])?;
    let transform = match options.required("transform")? {
        "copy" => TransformKind::Copy,
        "exact-conversion" => TransformKind::ExactConversion,
        "arithmetic" => TransformKind::Arithmetic,
        "aggregation" => TransformKind::Aggregation,
        "regulatory-formula" => TransformKind::RegulatoryFormula,
        "estimated-bridge" => TransformKind::EstimatedBridge,
        "model-calibrated" => TransformKind::Model { validated: true },
        "model-uncalibrated" => TransformKind::Model { validated: false },
        "transfer" => TransformKind::Transfer,
        "elicitation" => TransformKind::Elicitation,
        "assumption" => TransformKind::Assumption,
        "extraction" => TransformKind::Extraction,
        value => return Err(CliError::usage(format!("Unknown evidence transform {value:?}; run fconc robot-docs"))),
    };
    let inputs = options
        .required("inputs")?
        .split(',')
        .map(|name| {
            EvidenceClassKind::ALL.iter().copied().find(|class| class.name() == name).ok_or_else(|| {
                CliError::usage(format!("Unknown evidence class {name:?}; use its exact registered name"))
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let output = DeriveOutput::new(transform, inputs)
        .map_err(|error| CliError::domain(error.refusal_code(), error.to_string()))?;
    Ok(VerbOutput::EvidenceDerive(output))
}

fn quality_fcr(args: &[String]) -> Result<VerbOutput, CliError> {
    let options = options(args, &["fc-psi", "sd-psi", "tests", "target-psi"], &["no-record"])?;
    let fc = parse_psi(options.required("fc-psi")?, "fc-psi")?;
    // These identities are scoped to one disposable Sim fixture, never admitted evidence.
    let mut mint = IdMint::new(1)?;
    let rule = mint.mint::<RuleEdition>()?;
    let basis = if options.switch("no-record") {
        if options.optional("sd-psi").is_some() || options.optional("tests").is_some() {
            return Err(CliError::usage("--no-record cannot be combined with --sd-psi or --tests"));
        }
        FcrBasis::no_record(rule)
    } else {
        let sd = parse_psi(options.required("sd-psi")?, "sd-psi")?;
        let tests = u16::try_from(integer(options.required("tests")?, "tests")?)
            .map_err(|_| CliError::usage("--tests exceeds 65535 documented tests"))?;
        FcrBasis::documented(rule, sd, tests, mint.mint::<Claim>()?)?
    };
    let target = options.optional("target-psi").map(|text| parse_psi(text, "target-psi")).transpose()?;
    let result = required_average_strength(fc, basis, CalculationMode::Sim)?;
    if let Some(target) = target
        && let Err(error) = result.check_target(target)
    {
        return Err(CliError {
            exit: error.refusal_code().exit(),
            code: Some(error.refusal_code()),
            what: format!(
                "Target {} psi is below the required average strength {} psi: specified strength {} psi plus exact margin {} psi.",
                strength_text(target),
                strength_text(result.required_average()),
                strength_text(fc),
                strength_text(result.margin()),
            ),
        });
    }
    Ok(VerbOutput::QualityFcr(FcrOutput { result, target }))
}
fn quality_evaluate(args: &[String]) -> Result<VerbOutput, CliError> {
    let options =
        options(args, &["fc-psi", "tests", "specimen", "age-days", "protocol-age-days", "tolerance-seconds"], &[])?;
    let fc = parse_psi(options.required("fc-psi")?, "fc-psi")?;
    let size = match options.required("specimen")? {
        "6x12" => SpecimenSize::Cyl6x12,
        "4x8" => SpecimenSize::Cyl4x8,
        _ => return Err(CliError::usage("--specimen must be 6x12 or 4x8")),
    };
    let age = duration_days(options.required("age-days")?, "age-days")?;
    let protocol_age = duration_days(options.required("protocol-age-days")?, "protocol-age-days")?;
    let tolerance =
        duration(options.optional("tolerance-seconds").unwrap_or("0"), "tolerance-seconds", 1_000_000, true)?;
    // All references, including the approval, are synthetic fixture IDs. This creates no authority record.
    let mut mint = IdMint::new(1)?;
    let protocol = AcceptanceProtocol::pin(
        ProtocolSpec {
            id: mint.mint::<Protocol>()?,
            version: 1,
            criterion: mint.mint::<RuleEdition>()?,
            graph: mint.mint::<GraphEdition>()?,
            approval: mint.mint::<ExternalDetermination>()?,
            series: SeriesKey { project: mint.mint::<Project>()?, family: mint.mint::<Mix>()?, specified_strength: fc },
            test_age: protocol_age,
            age_tolerance: tolerance,
            reporting_lag: Span::from_micros(0),
            population: SpecimenPopulation {
                size,
                cure: Cure::StandardCured,
                lab: mint.mint::<Lab>()?,
                method: mint.mint::<RuleEdition>()?,
            },
            invalidation_reasons: Vec::new(),
            pinned_at: ConcreteTime::from_micros(0),
        },
        CalculationMode::Sim,
    )?;
    let mut tests = Vec::new();
    for (index, row) in options.required("tests")?.split(';').enumerate() {
        if row.trim().is_empty() {
            return Err(CliError::usage("--tests contains an empty test; separate tests with semicolons"));
        }
        let mut strengths = Vec::new();
        for value in row.split(',') {
            let value = value.trim();
            if value.is_empty() {
                return Err(CliError::usage("--tests contains an empty specimen strength"));
            }
            strengths.push(parse_psi(value, "tests")?);
        }
        let order = i64::try_from(index).map_err(|_| CliError::usage("Too many chronological tests"))?;
        let sampled_at = ConcreteTime::from_micros(order);
        let mut assignments = Vec::with_capacity(strengths.len());
        for _ in &strengths {
            assignments.push(SpecimenAssignment {
                specimen: mint.mint::<Specimen>()?,
                age: protocol_age,
                role: SpecimenRole::Acceptance,
                population: protocol.spec().population,
            });
        }
        let plan = TestPlan::register(
            &protocol,
            TestPlanSpec {
                test: mint.mint::<Test>()?,
                sample: mint.mint::<Sample>()?,
                first_contact_at: sampled_at,
                sampled_at,
                registered_at: sampled_at,
                assignments,
            },
        )?;
        let broken_at = sampled_at.checked_add(age).map_err(|error| {
            CliError::domain(
                RefusalCode::TimeOverflow,
                format!("Specimen break time exceeds the time representation: {error}"),
            )
        })?;
        let specimens = plan
            .spec()
            .assignments
            .iter()
            .zip(strengths)
            .map(|(assignment, strength)| SpecimenResult {
                specimen: assignment.specimen,
                broken_at,
                reported_at: broken_at,
                disposition: SpecimenDisposition::Measured(strength),
            })
            .collect();
        tests.push(plan.assemble(specimens)?);
    }
    let results = evaluate_criterion(&protocol, &tests)?;
    let trend_episodes = trend_episodes(&results);
    Ok(VerbOutput::QualityEvaluate(EvaluateOutput { protocol, results, trend_episodes }))
}
fn strength_text(strength: Psi) -> String {
    // Exact decimal formatting; nonterminating fractions retain their rational spelling.
    let rational = strength.value();
    let numerator = rational.numerator() as u128;
    let denominator = rational.denominator() as u128;
    let mut remainder = numerator % denominator;
    let mut result = (numerator / denominator).to_string();
    if remainder == 0 {
        return result;
    }
    result.push('.');
    for _ in 0..128 {
        let mut next = 0u128;
        let mut digit = 0u8;
        // Each addition is below 2 * i128::MAX; 10 * remainder need not fit.
        for _ in 0..10 {
            next += remainder;
            if next >= denominator {
                next -= denominator;
                digit += 1;
            }
        }
        result.push(char::from(b'0' + digit));
        remainder = next;
        if remainder == 0 {
            return result;
        }
    }
    rational.to_string()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refusal_numbers_have_exact_decimal_spelling() {
        for value in ["0", "4000", "4692.96", "0.000001", "170141183460469231731687303715884105727"] {
            assert_eq!(strength_text(parse_psi(value, "test").unwrap()), value);
        }
        assert_eq!(strength_text(Psi::new(Rational::new(1, 3).unwrap().into()).unwrap()), "1/3");
    }
}
