//! Canonical handlers for Sim arithmetic and local ledger diagnostics; all read-only but `ledger recover-apply`,
//! `ledger backup`, `ledger restore`, `forecast import-preledger` and `forecast register`.
mod approvals;
mod binding;
mod calibration;
mod certificate;
mod claims;
mod closings;
mod conservation;
mod cores;
mod cost;
mod docks;
mod doctor;
mod econ;
mod fleet;
mod forecast;
mod guide;
mod gym;
mod gym_day;
mod investigation;
mod jurisdiction;
mod quality_season;
mod kiln;
mod kiln_ash;
mod kiln_carbon;
mod kiln_line;
mod kiln_stock;
mod kiln_year;
mod limit;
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
mod early;
mod energy;
mod shock;
mod source_availability;
mod sources;
mod time;
mod air;
mod ash;
mod bids;
mod haul;
mod heat;
mod margin;
mod market;
mod mill;
mod mill_bill;
mod mirror;
mod months;
mod owners;
mod plants;
mod pour;
mod price;
mod preledger;
mod rail;
mod readymix;
mod register;
mod recon;
mod reg_status;
mod results;
mod route;
mod salt;
mod setting;
mod stock;
mod stops;
mod swing;
mod target;
mod terminals;
mod tickets;
mod trends;
mod twin;
mod units;
mod wait;
mod weather;
mod yield_audit;
mod yield_causes;
mod dispatch_plan;
mod rawmix;
mod mix;
mod mix_change;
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
use fconc_core::gaterec::json::Json;
use fconc_core::kernel::Stopped;
use fconc_core::ids::{
    Claim, ExternalDetermination, GraphEdition, IdError, IdMint, Lab, Mix, Project, Protocol, RuleEdition, Sample,
    Specimen, Test,
};
use fconc_core::refusal::{RETIRED, RefusalCode};
use fconc_core::time::{ConcreteTime, Span};
use fconc_core::units::Rational;
use fconc_wire::envelope::Envelope;
use fconc_wire::evidence::DeriveOutput;
use fconc_wire::output::{
    ForecastLanes, JsonDocument, RefusalOutput, commands_that_explain, refusal_json, registry_json, schema_json,
};
use fconc_wire::quality::{EvaluateOutput, FcrOutput};
use fconc_wire::verbs::{ALL, Verb, VerbOutput};
use std::collections::{BTreeMap, BTreeSet};

const DAY_US: i64 = 86_400_000_000;

#[derive(Debug)]
struct CliError {
    exit: u8,
    code: Option<RefusalCode>,
    /// What else failed, in the order of the guards.
    also: Vec<RefusalCode>,
    what: String,
}
impl CliError {
    fn usage(what: impl Into<String>) -> Self {
        Self { exit: 2, code: None, also: Vec::new(), what: what.into() }
    }
    fn domain(code: RefusalCode, what: impl Into<String>) -> Self {
        Self { exit: code.exit(), code: Some(code), also: Vec::new(), what: what.into() }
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
            None => Self { exit: 5, code: None, also: Vec::new(), what: format!("Cannot initialize a fixture ID namespace: {error}") },
        }
    }
}
impl From<Stopped> for CliError {
    fn from(stopped: Stopped) -> Self {
        Self::domain(stopped.refusal_code(), stopped.to_string())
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
    let remaining = guide::asked(&remaining).unwrap_or(remaining);
    let (verb, tail) = match route(&remaining) {
        Ok(value) => value,
        Err(error) => {
            let envelope = Envelope::failure("cli", error.exit, error.code, &error.what, &build, &input);
            return finish(envelope.with_help(&guide::toward(&remaining)));
        }
    };
    if let Some(world) = world
        && world != "Sim"
    {
        return failure(
            verb.spec().name,
            CliError::domain(
                RefusalCode::VerbNotAllowed,
                format!("This build provides the Sim surface only; requested world was {world:?}."),
            ),
            &build,
            &input,
        );
    }
    match dispatch(verb, tail, &build) {
        Err(error) if verb == Verb::RobotDocs => {
            let envelope = Envelope::failure(verb.spec().name, error.exit, error.code, &error.what, &build, &input);
            finish(envelope.with_help(&guide::toward(tail)))
        }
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
        && matches!(
            ledger_verb,
            Verb::LedgerVerify
                | Verb::LedgerRestoreVerify
                | Verb::LedgerAnchor
                | Verb::LedgerRecover
                | Verb::LedgerRecoverApply
                | Verb::LedgerBackup
                | Verb::LedgerRestore
                | Verb::ForecastImportPreledger
                | Verb::ForecastRegister
                | Verb::ForecastResults
        )
    {
        return finish(Envelope::ledger_failure(ledger_verb, error.exit, error.code, &error.what, build, input));
    }
    let envelope = Envelope::failure(verb, error.exit, error.code, &error.what, build, input);
    finish(envelope.with_also_failed(&error.also))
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
        if args[0].starts_with('-') {
            return CliError::usage(format!(
                "{:?} stands where a command belongs; fconc robot-docs guide lists every command",
                args[0]
            ));
        }
        let words: Vec<_> = args.iter().map(String::as_str).take_while(|word| !word.starts_with('-')).collect();
        CliError::usage(guide::unknown_command(&words))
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
            .ok_or_else(|| CliError::usage(format!("Missing required option --{name}")))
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
            return Err(CliError::usage(guide::unknown_option(name, valued, switches)));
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
        [] | ["guide"] => Ok(guide::guide()),
        ["schema", id] => {
            schema_json(id).ok_or_else(|| {
                // The formats that an input file names in its field `schema` are told in the help of their commands.
                let told = commands_that_explain(id);
                let hint = match told.as_slice() {
                    [] => "each command's help names its schemas".to_owned(),
                    names => format!("it is told in robot-docs {}", names.join(", robot-docs ")),
                };
                CliError::usage(format!("No implemented schema is registered as {id:?}; {hint}"))
            })
        }
        ["file", path] => guide::file(path)
            .ok_or_else(|| CliError::usage(format!("{path:?} is no example's input file; robot-docs COMMAND names them"))),
        ["exit-codes"] => Ok(Json::obj(vec![(
            "exits",
            Json::Arr(
                [
                    (0u8, "OK", "The question is answered in `data`, also when the answer is no."),
                    (2, "Usage", "The words, an option or the input file are not as the command takes them; nothing was worked out. `data.error` says what is wrong."),
                    (3, "Domain-law refusal", "A rule of the trade or of evidence forbids an answer to this input. `refusal.what` says which and why."),
                    (4, "Degraded", "There is an answer in `data` and it can be used, but it is partial or unfinished; `data.degraded_reason` says why."),
                    (5, "Foundation I/O", "A file, a folder or the system failed, not the question."),
                    (6, "Conflict or stale", "Another program is writing there, or an interrupted write must be recovered first; try again after that."),
                    (7, "Safety or authorization", "An approval that this needs is missing."),
                    (8, "Verification failure", "A digest, a certificate or a saved answer does not agree with what it should."),
                    (9, "Outcome unknown; never retry blindly", "Nobody knows whether something was done; no command of this program ends so."),
                ]
                .into_iter()
                .map(|(code, meaning, tells)| {
                    Json::obj(vec![
                        ("code", Json::Int(i128::from(code))),
                        ("meaning", Json::str(meaning)),
                        ("tells", Json::str(tells)),
                    ])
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
        ["file"] => Err(CliError::usage("robot-docs file requires the PATH of an example's input file")),
        ["schema"] => Err(CliError::usage("robot-docs schema requires an ID; each command's help names its schemas")),
        _ => guide::about(&words).ok_or_else(|| {
            // `robot-docs twin pour surplus`: everything before the surplus is right. After a group it may be a slip.
            // Nothing that robot-docs answers has more than two words.
            let right = [2, 1].into_iter().find(|&count| {
                count < words.len()
                    && (count > 1 || !guide::is_group(words[0]))
                    && robot_docs_view(&args[..count]).is_ok()
            });
            CliError::usage(match right {
                Some(count) => format!(
                    "robot-docs {} takes nothing after it; leave out {:?}",
                    words[..count].join(" "),
                    words[count..].join(" ")
                ),
                None => format!(
                    "robot-docs takes guide, a command, a group of commands, file PATH, schema ID, exit-codes or \
                     refusals. {}",
                    guide::unknown_command(&words)
                ),
            })
        }),
    }
}

/// Runs one command. `build` is the digest of this program, which a certificate names.
fn dispatch(verb: Verb, args: &[String], build: &str) -> Result<(VerbOutput, Option<&'static str>), CliError> {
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
                        Json::str(Verb::ForecastCalibration.spec().examples[0]),
                        Json::str(Verb::Certify.spec().examples[0]),
                        Json::str("fconc robot-docs"),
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
        Verb::Doctor => return doctor::run(args),
        Verb::RobotDocs => VerbOutput::RobotDocs(JsonDocument(robot_docs_view(args)?)),
        Verb::RefusalExplain => {
            if args.len() != 1 {
                let got = if args.is_empty() { String::new() } else { format!("; got {:?}", args.join(" ")) };
                return Err(CliError::usage(format!(
                    "refusal explain requires one active code, such as 131 or FCONC-REF-131{got}"
                )));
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
        Verb::KilnAsh => kiln_ash::ash(args)?,
        Verb::KilnCarbon => kiln_carbon::run(args)?,
        Verb::KilnLine => kiln_line::line(args)?,
        Verb::KilnStock => limit::within(verb, args, kiln_stock::stock)?,
        Verb::KilnYear => limit::within(verb, args, kiln_year::year)?,
        Verb::MillBill => limit::within(verb, args, mill_bill::bill)?,
        Verb::MillHours => mill::hours(args)?,
        Verb::MillYear => limit::within(verb, args, mill::year)?,
        Verb::BatchWater => water::balance(args)?,
        Verb::YieldAudit => yield_audit::replay(args)?,
        Verb::YieldCauses => yield_causes::run(args)?,
        Verb::DispatchPlan => dispatch_plan::plan(args)?,
        Verb::DispatchReplan => dispatch_plan::replan(args)?,
        Verb::DispatchSimulate => return dispatch_plan::simulate(args),
        Verb::DispatchEconomics => return dispatch_plan::economics(args),
        Verb::TwinBounds => return twin::bounds(args),
        Verb::TwinPlants => plants::plants(args)?,
        Verb::ClaimAssess => claims::assess(args)?,
        Verb::TwinOwners => owners::owners(args)?,
        Verb::TwinTerminals => terminals::terminals(args)?,
        Verb::TwinDocks => docks::docks(args)?,
        Verb::TwinAsh => ash::ash(args)?,
        Verb::TwinClosings => closings::closings(args)?,
        Verb::TwinMarket => market::market(args)?,
        Verb::TwinTrends => trends::trends(args)?,
        Verb::TwinBids => bids::bids(args)?,
        Verb::TwinAir => air::air(args)?,
        Verb::TwinHaul => haul::haul(args)?,
        Verb::TwinHeat => heat::heat(args)?,
        Verb::TwinShock => shock::shock(args)?,
        Verb::TwinRail => rail::rail(args)?,
        Verb::TwinRoute => route::route(args)?,
        Verb::TwinStops => stops::stops(args)?,
        Verb::TwinStock => stock::stock(args)?,
        Verb::TwinPrice => price::price(args)?,
        Verb::TwinCost => cost::cost(args)?,
        Verb::TwinEnergy => energy::energy(args)?,
        Verb::TwinSwing => swing::swing(args)?,
        Verb::TwinRun => months::run(args)?,
        Verb::TwinPour => pour::pour(args)?,
        Verb::TwinReadymix => readymix::readymix(args)?,
        Verb::TwinWeather => weather::weather(args)?,
        Verb::GymPlay => gym::play(args)?,
        Verb::GymLoads => gym::loads(args)?,
        Verb::GymCompare => limit::within(verb, args, gym::compare)?,
        Verb::GymFleet => fleet::fleet(args)?,
        Verb::GymDay => limit::within(verb, args, gym_day::run)?,
        Verb::GymEnv => gym::env(args, &mut std::io::stdin().lock(), &mut std::io::stdout().lock())?,
        Verb::RawmixSolve => return rawmix::solve(args),
        Verb::MixSolve => return mix::solve(args),
        Verb::MixCheck => mix::check(args)?,
        Verb::MixChange => mix_change::change(args)?,
        Verb::MixWait => wait::wait(args)?,
        Verb::MixSalt => salt::salt(args)?,
        Verb::MixSetting => setting::setting(args)?,
        Verb::QualityTarget => target::target(args)?,
        Verb::QualityEarly => early::early(args)?,
        Verb::RegBinding => binding::binding(args)?,
        Verb::RegJurisdiction => jurisdiction::run(args)?,
        Verb::RegStatus => reg_status::run(args)?,
        Verb::UnitsConvert => units::convert(args)?,
        Verb::UnitsBridges => units::bridges(args)?,
        Verb::UnitsExplain => units::explain(args)?,
        Verb::MixCompare => mix_compare::compare(args)?,
        Verb::MixMatchRisk => mix_risk::match_risk(args)?,
        Verb::MaturityApplicability => maturity::replay(args)?,
        Verb::RawmixCheck => rawmix_check::check(args)?,
        Verb::RawmixClinker => rawmix::clinker(args)?,
        Verb::MarketReserve => market_reserve::compare(args)?,
        Verb::DispatchReservations => reservations::replay(args)?,
        Verb::LoadCheck => load::check(args)?,
        Verb::LoadAdjust => adjustment::run(args)?,
        Verb::LoadLimits => load_limits::run(args)?,
        Verb::LoadReturns => load_returns::run(args)?,
        Verb::LoadTickets => tickets::run(args)?,
        Verb::ReconRun => recon::run(args)?,
        Verb::ReconMargin => margin::run(args)?,
        Verb::DriverClocks => driver_clocks::run(args)?,
        Verb::QualityFcr => quality_fcr(args)?,
        Verb::QualityEvaluate => quality_evaluate(args)?,
        Verb::QualityCores => cores::check(args)?,
        Verb::QualityInvestigate => investigation::replay(args)?,
        Verb::QualityApprovals => approvals::approvals(args)?,
        Verb::QualitySeason => quality_season::replay(args)?,
        Verb::EvidenceDerive => evidence_derive(args)?,
        Verb::ForecastScore => forecast::score(args)?,
        Verb::ForecastReplay => scorecard::replay(args)?,
        Verb::ForecastCalibration => calibration::judge(args)?,
        Verb::ForecastImportPreledger => preledger::run(args)?,
        Verb::ForecastRegister => register::run(args)?,
        Verb::ForecastResults => results::run(args)?,
        Verb::EconReplay => econ::replay(args)?,
        Verb::SourcesAudit => sources::audit(args)?,
        Verb::SourcesAvailability => source_availability::inspect(args)?,
        Verb::MirrorCatalog => mirror::catalog(args)?,
        Verb::MirrorRights => mirror::rights(args)?,
        Verb::MirrorClocks => mirror::clocks(args)?,
        Verb::MirrorVerify => return mirror::verify(args),
        Verb::LedgerAudit => conservation::audit(args)?,
        Verb::LedgerVerify => ledger::check(args)?,
        Verb::LedgerAnchor => ledger::anchored(args)?,
        Verb::LedgerRestoreVerify => ledger::restore_verified(args)?,
        Verb::LedgerRecover => ledger::preview(args)?,
        Verb::LedgerRecoverApply => ledger::apply(args)?,
        Verb::LedgerBackup => ledger::back_up(args)?,
        Verb::LedgerRestore => ledger::restored(args)?,
        Verb::Certify => certificate::certify(args, build)?,
        Verb::Replay => certificate::replay(args, build)?,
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
                .map_err(|err| CliError { exit: 5, code: None, also: Vec::new(), what: format!("Cannot read {path:?}: {err}") })?;
            if bytes.len() > 4 * 1024 * 1024 {
                return Err(CliError::usage("Envelope input exceeds 4 MiB verification limit"));
            }
            String::from_utf8(bytes)
                .map_err(|err| CliError { exit: 8, code: None, also: Vec::new(), what: format!("Input {path:?} is not valid UTF-8: {err}") })?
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
            also: Vec::new(),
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
        also: Vec::new(),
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
        value => return Err(CliError::usage(format!("Unknown evidence transform {value:?}"))),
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
            also: Vec::new(),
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
