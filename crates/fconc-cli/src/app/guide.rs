//! What `fconc robot-docs` tells about the commands: a short guide to all of them, everything about one, and the list of
//! one group. It is made of the registry, the schemas and the notes at the end of this file, so it cannot differ from
//! what the commands do. A mistyped command or option is answered with the ones that were probably meant.

use fconc_core::gaterec::json::Json;
use fconc_core::refusal::RefusalCode;
use fconc_wire::output::{registry_json, schema_json, verb_json};
use fconc_wire::verbs::{ALL, Verb};

/// The commands that each list of notes belongs to.
const NOTES_OF: [(&str, &[Verb]); 26] = [
    ("twin_bounds_inputs", &[Verb::TwinBounds]),
    ("dispatch_load_qualification_inputs", &[Verb::DispatchPlan]),
    ("dispatch_return_qualification_inputs", &[Verb::DispatchPlan]),
    ("load_limits_inputs", &[Verb::LoadLimits]),
    ("load_returns_inputs", &[Verb::LoadReturns]),
    ("dispatch_driver_qualification", &[Verb::DispatchPlan]),
    ("driver_clocks_inputs", &[Verb::DriverClocks]),
    ("load_adjust_inputs", &[Verb::LoadAdjust]),
    ("dispatch_replan_inputs", &[Verb::DispatchReplan]),
    ("dispatch_route_simulation_inputs", &[Verb::DispatchSimulate]),
    ("dispatch_ticketed_simulation_inputs", &[Verb::DispatchSimulate]),
    ("dispatch_actual_load_qualification_inputs", &[Verb::DispatchSimulate]),
    ("dispatch_actual_driver_qualification_inputs", &[Verb::DispatchSimulate]),
    ("dispatch_simulation_inputs", &[Verb::DispatchSimulate]),
    ("dispatch_economics_inputs", &[Verb::DispatchEconomics]),
    ("mix_comparison_inputs", &[Verb::MixCompare]),
    ("mix_risk_inputs", &[Verb::MixMatchRisk]),
    ("mix_inputs", &[Verb::MixSolve, Verb::MixCheck]),
    ("quality_inputs", &[Verb::QualityFcr, Verb::QualityEvaluate, Verb::QualityCores]),
    ("forecast_inputs", &[Verb::ForecastScore]),
    (
        "ledger_inputs",
        &[
            Verb::LedgerVerify,
            Verb::LedgerRestoreVerify,
            Verb::LedgerAnchor,
            Verb::LedgerRecover,
            Verb::LedgerRecoverApply,
            Verb::LedgerBackup,
            Verb::LedgerRestore,
            Verb::ForecastImportPreledger,
            Verb::ForecastRegister,
            Verb::ForecastResults,
        ],
    ),
    ("scenario_inputs", &[Verb::EconReplay, Verb::LedgerAudit, Verb::ForecastReplay, Verb::ForecastCalibration]),
    ("investigation_inputs", &[Verb::QualityInvestigate]),
    ("availability_inputs", &[Verb::SourcesAvailability]),
    ("source_inputs", &[Verb::SourcesAudit]),
    ("quality_season_inputs", &[Verb::QualitySeason]),
];

macro_rules! compiled {
    ($($path:literal),* $(,)?) => { &[$(($path, include_str!(concat!("../../../../", $path)))),*] };
}

/// The input files of the registry's examples, so that whoever has only this program can look at one and run it.
const FILES: &[(&str, &str)] = compiled![
    "archive/forecasts/replays/rl-con-08.json",
    "archive/forecasts/terms.json",
    "fixtures/adjustment/forbidden.json",
    "fixtures/adjustment/incremental.json",
    "fixtures/adjustment/partial_discharge.json",
    "fixtures/adjustment/single_before_discharge.json",
    "fixtures/batch/causes.json",
    "fixtures/batch/causes_settled.json",
    "fixtures/batch/yield_audit.json",
    "fixtures/certificates/econ_exposures.json",
    "fixtures/conservation/calcination_capture.json",
    "fixtures/conservation/kiln_carbon.json",
    "fixtures/conservation/observed_scale_bias.json",
    "fixtures/dispatch/driver_qualified_replan.json",
    "fixtures/dispatch/driver_qualified_routes.json",
    "fixtures/dispatch/economics.json",
    "fixtures/dispatch/economics_cancellation.json",
    "fixtures/dispatch/economics_driver_installments.json",
    "fixtures/dispatch/economics_load_installments.json",
    "fixtures/dispatch/economics_ticketed_queue.json",
    "fixtures/dispatch/load_qualified_routes.json",
    "fixtures/dispatch/plan.json",
    "fixtures/dispatch/qualified_replan.json",
    "fixtures/dispatch/replan.json",
    "fixtures/dispatch/replan_recovery.json",
    "fixtures/dispatch/reservations.json",
    "fixtures/dispatch/return_cleared_routes.json",
    "fixtures/dispatch/return_intake_replan.json",
    "fixtures/dispatch/return_qualified_routes.json",
    "fixtures/dispatch/routes.json",
    "fixtures/dispatch/simulate.json",
    "fixtures/dispatch/simulation.json",
    "fixtures/dispatch/simulation_cancellation.json",
    "fixtures/dispatch/simulation_driver_hours.json",
    "fixtures/dispatch/simulation_load_limits.json",
    "fixtures/dispatch/simulation_ticketed_queue.json",
    "fixtures/dispatch/simulation_ticketed_release.json",
    "fixtures/dispatch/ticketed_routes.json",
    "fixtures/econ/fx_disc_01.json",
    "fixtures/econ/multi_exposure.json",
    "fixtures/econ/partial_settlement.json",
    "fixtures/env/fx-env-ex-01.json",
    "fixtures/forecast/paired_replay.json",
    "fixtures/forecast/round_guess.json",
    "fixtures/gym/day.json",
    "fixtures/gym/day_stop.json",
    "fixtures/hos/driver_clocks_ordinary.json",
    "fixtures/hos/driver_clocks_short_haul.json",
    "fixtures/kiln/ash.json",
    "fixtures/kiln/line.json",
    "fixtures/kiln_carbon/average_dry_kiln.json",
    "fixtures/kiln_carbon/two_kilns.json",
    "fixtures/kiln_stock/before_the_season.json",
    "fixtures/kiln_stock/in_the_overhaul.json",
    "fixtures/kiln_stock/one_of_two_stands.json",
    "fixtures/kiln_year/cold_region.json",
    "fixtures/kiln_year/two_kilns_florida.json",
    "fixtures/kiln_year/two_kilns_michigan.json",
    "fixtures/kiln_year/warm_region.json",
    "fixtures/load_limits/binding_group.json",
    "fixtures/load_limits/bridge_4_axle.json",
    "fixtures/load_limits/bridge_5_axle.json",
    "fixtures/load_limits/bridge_tie.json",
    "fixtures/load_limits/scoped_permit.json",
    "fixtures/market/reservation.json",
    "fixtures/mill/bill.json",
    "fixtures/mill/hours.json",
    "fixtures/mill/hours_repair.json",
    "fixtures/mix/absolute_volume.json",
    "fixtures/mix/recipe.json",
    "fixtures/quality/approvals.json",
    "fixtures/quality/curing_applicability.json",
    "fixtures/quality/investigation_cores.json",
    "fixtures/quality/investigation_follow_up.json",
    "fixtures/quality/investigation_no_core.json",
    "fixtures/quality/matched_comparison.json",
    "fixtures/quality/matched_risk_dependence.json",
    "fixtures/quality/matched_risk_variance.json",
    "fixtures/quality/season_delayed_report.json",
    "fixtures/quality/season_report_runout.json",
    "fixtures/rawmix/clinker.json",
    "fixtures/rawmix/finite.json",
    "fixtures/rawmix/five_lots.json",
    "fixtures/rawmix/outer_box.json",
    "fixtures/rawmix/recipe.json",
    "fixtures/recon/costs.json",
    "fixtures/recon/morning.json",
    "fixtures/regulatory/workplaces.json",
    "fixtures/returns/intake.json",
    "fixtures/returns/lifecycle.json",
    "fixtures/sources/attribution.json",
    "fixtures/sources/availability.json",
    "fixtures/sources/unhashed_terms.json",
    "fixtures/tickets/morning.json",
    "fixtures/time/chicago_dst_projection.json",
    "fixtures/twin/capacity_bounds.json",
    "fixtures/twin/district_bounds.json",
    "fixtures/units/kiln_co2.json",
    "fixtures/units/ssd_sand.json",
];

/// One of those files, byte for byte.
pub(super) fn file(path: &str) -> Option<Json> {
    let (path, text) = FILES.iter().find(|(name, _)| *name == path)?;
    let takes: Vec<&str> =
        ALL.iter().map(|verb| verb.spec()).filter(|spec| named(spec.examples, path)).map(|spec| spec.name).collect();
    Some(Json::obj(vec![
        ("path", Json::str(path)),
        ("commands", texts(&takes)),
        ("bytes", Json::Str(text.len().to_string())),
        ("text", Json::str(text)),
        ("how_to_use", Json::str("Save `text` as a file, change what is yours, and give its path to the command.")),
    ]))
}

/// Whether one of these command lines names the file.
fn named(examples: &[&str], path: &str) -> bool {
    examples.iter().any(|line| line.split_whitespace().any(|word| word == path))
}

fn words(verb: Verb) -> Vec<&'static str> {
    verb.spec().name.split_whitespace().collect()
}

fn texts(lines: &[&str]) -> Json {
    Json::Arr(lines.iter().map(|line| Json::str(line)).collect())
}

/// The first word that several commands share, with those commands.
fn group(word: &str) -> Vec<Verb> {
    let found: Vec<Verb> = ALL.iter().copied().filter(|verb| words(*verb).first() == Some(&word)).collect();
    if found.iter().any(|verb| verb.spec().name == word) { Vec::new() } else { found }
}

/// What to read first. It names every command and stays under the 32,768 bytes that one read may take (plan §29.6).
pub(super) fn guide() -> Json {
    let registry = registry_json();
    let part = |name: &str| registry.get(name).cloned().unwrap_or(Json::Null);
    let short = |verb: &Verb| {
        Json::obj(vec![("name", Json::str(verb.spec().name)), ("summary", Json::str(verb.spec().summary))])
    };
    Json::obj(vec![
        (
            "how_to_read_on",
            texts(&[
                "fconc robot-docs COMMAND tells everything about one command: its options, examples, usual mistakes, input and output fields, and when it refuses. fconc COMMAND --help answers the same.",
                "fconc robot-docs GROUP lists the commands that begin with one word, such as twin or gym, with their options and an example of each.",
                "fconc robot-docs file PATH shows an example's input file, whole; the help of a command names its files in `example_files`.",
                "fconc robot-docs schema ID gives the fields of one input or output, fconc robot-docs exit-codes the exits, and fconc refusal explain CODE one refusal.",
                "fconc capabilities gives the whole registry and fconc robot-docs refusals every refusal. Both are long.",
            ]),
        ),
        ("invocation", Json::str("fconc COMMAND [options]; every response is JSON")),
        ("global_options", global_options()),
        (
            "registry",
            Json::obj(vec![
                ("milestone", part("milestone")),
                ("scope", part("scope")),
                ("verbs", Json::Arr(ALL.iter().map(short).collect())),
            ]),
        ),
        (
            "limits",
            texts(&[
                "Finite-record factors and the no-record table remain FACT[U], pending OPEN-QUAL-3.",
                "Low results emit mathematical triggers; they do not issue acceptance or structural sign-off.",
                "The core API and supplied case replay support a bounded Sim individual-deficiency investigation and additive exposure accounting. Source/authority verification, general graph execution and automatic linkage between those domains remain unimplemented.",
            ]),
        ),
    ])
}

fn global_options() -> Json {
    texts(&[
        "--json is optional and may appear anywhere",
        "--world Sim is optional; every other world is refused",
        "duplicate and unknown options are usage errors",
        "--name=value and --name value are both supported",
        "--help after a command shows its help and runs nothing",
    ])
}

/// Everything about one command, or the list of one group; none if the words name neither.
pub(super) fn about(asked: &[&str]) -> Option<Json> {
    // `robot-docs "twin pour"` asks for the same as without the quotes.
    let asked: Vec<&str> = asked.iter().flat_map(|word| word.split_whitespace()).collect();
    if let Some(verb) = ALL.iter().copied().find(|verb| words(*verb) == asked) {
        return Some(command(verb));
    }
    let [word] = asked[..] else { return None };
    let found = group(word);
    let short = |verb: &Verb| {
        let spec = verb.spec();
        Json::obj(vec![
            ("name", Json::str(spec.name)),
            ("summary", Json::str(spec.summary)),
            ("arguments", texts(spec.arguments)),
            ("example", spec.examples.first().map_or(Json::Null, |example| Json::str(example))),
        ])
    };
    (!found.is_empty()).then(|| {
        Json::obj(vec![
            ("group", Json::str(word)),
            ("commands", Json::Arr(found.iter().map(short).collect())),
            ("how_to_read_on", Json::str("fconc robot-docs COMMAND tells everything about one of them.")),
        ])
    })
}

fn command(verb: Verb) -> Json {
    /// The parts of a schema that are the same in every schema; they stand here once.
    const SHARED: [&str; 4] = ["exact_quantity", "integers", "scope", "commands"];
    let spec = verb.spec();
    let schema = |id: &str| match schema_json(id) {
        Some(Json::Obj(fields)) => fields,
        _ => Vec::new(),
    };
    let own =
        |id: &str| Json::Obj(schema(id).into_iter().filter(|(name, _)| !SHARED.contains(&name.as_str())).collect());
    let refusal = |code: RefusalCode| {
        Json::obj(vec![
            ("code", Json::Str(code.to_string())),
            ("name", Json::str(code.name())),
            ("meaning", Json::str(code.meaning())),
            ("exit", Json::Int(i128::from(code.exit()))),
        ])
    };
    let mut fields = match verb_json(verb) {
        Json::Obj(fields) => fields,
        _ => Vec::new(),
    };
    for (name, value) in &mut fields {
        if name == "refusals" {
            let codes = spec.refusals.iter().filter_map(|number| RefusalCode::from_number(*number));
            *value = Json::Arr(codes.map(refusal).collect());
        }
    }
    let files = FILES
        .iter()
        .filter(|(path, _)| named(spec.examples, path))
        .map(|(path, text)| Json::obj(vec![("path", Json::str(path)), ("bytes", Json::Str(text.len().to_string()))]));
    fields.push(("example_files".to_owned(), Json::Arr(files.collect())));
    // A command without a file of its own has no fields but the arguments that stand above; they may be explained.
    let listed = texts(spec.arguments);
    let input = match own(spec.input_schema) {
        Json::Obj(input) if input.iter().any(|(name, value)| name == "fields" && *value == listed) => {
            input.into_iter().filter(|(name, _)| name == "explained").collect()
        }
        Json::Obj(input) => input,
        _ => Vec::new(),
    };
    fields.push(("input".to_owned(), if input.is_empty() { Json::Null } else { Json::Obj(input) }));
    // Which report has which of these fields stands only in `robot-docs schema ID`: here one read must hold everything.
    let mut output = own(spec.output_schema);
    if let Json::Obj(parts) = &mut output {
        parts.retain(|(name, _)| name != "variants");
    }
    fields.push(("output".to_owned(), output));
    for (name, value) in schema(spec.output_schema) {
        if matches!(name.as_str(), "exact_quantity" | "integers") {
            fields.push((name, value));
        }
    }
    let theirs = |topic: &str| NOTES_OF.iter().any(|(name, verbs)| *name == topic && verbs.contains(&verb));
    fields.push((
        "notes".to_owned(),
        Json::Obj(
            notes()
                .into_iter()
                .filter(|(topic, _)| theirs(topic))
                .map(|(topic, text)| (topic.to_owned(), text))
                .collect(),
        ),
    ));
    fields.push(("global_options".to_owned(), global_options()));
    Json::Obj(fields)
}

/// `COMMAND … --help` asks about the command; the answer is `robot-docs COMMAND`, and nothing else on the line counts.
///
/// No option takes a value that begins with two hyphens, so `--help` is never one. `-h` could be, and is a question
/// only straight after the command.
pub(super) fn asked(args: &[String]) -> Option<Vec<String>> {
    let typed = args.iter().take_while(|arg| !arg.starts_with('-')).count();
    if typed == 0 || !(args.iter().any(|arg| arg == "--help") || args.get(typed).is_some_and(|arg| arg == "-h")) {
        return None;
    }
    // What follows a command's own words, such as the code of `refusal explain`, is no part of its name.
    let known = (1..=typed).rev().find(|count| {
        let start: Vec<&str> = args[..*count].iter().map(String::as_str).collect();
        ALL.iter().any(|verb| words(*verb) == start)
    });
    let asked = args[..known.unwrap_or(typed)].iter().cloned();
    Some(std::iter::once(Verb::RobotDocs.spec().name.to_owned()).chain(asked).collect())
}

/// Whether one slip of the hand lies between two words: a letter too many, too few or wrong, or two that changed places.
fn one_slip(typed: &str, meant: &str) -> bool {
    let (typed, meant): (Vec<char>, Vec<char>) = (typed.chars().collect(), meant.chars().collect());
    let same = typed.iter().zip(&meant).take_while(|(left, right)| left == right).count();
    match (&typed[same..], &meant[same..]) {
        ([], []) => true,
        ([_, left @ ..], [_, right @ ..]) if left == right => true,
        ([a, b, left @ ..], [c, d, right @ ..]) if a == d && b == c && left == right => true,
        ([_, left @ ..], right) if left == right => true,
        (left, [_, right @ ..]) => left == right,
        _ => false,
    }
}

/// `--fc_psi` and `twin-pour` are `--fc-psi` and `twin pour`.
fn plain(word: &str) -> String {
    word.to_ascii_lowercase().replace(['_', ' '], "-")
}

/// The commands that were probably meant: one slip away, or with their first word left out.
fn meant(typed: &[&str]) -> Vec<Verb> {
    let near = |count: usize| {
        let said = plain(&typed[..count].join(" "));
        ALL.iter().copied().filter(|verb| one_slip(&said, &plain(verb.spec().name))).collect::<Vec<_>>()
    };
    for count in (1..=typed.len().min(2)).rev() {
        let found = near(count);
        if !found.is_empty() {
            return found;
        }
    }
    // `twin fleet` and `fleet` for `gym fleet`.
    let last = typed.iter().take(2).next_back().map(|word| plain(word)).unwrap_or_default();
    ALL.iter().copied().filter(|verb| words(*verb).get(1).is_some_and(|word| one_slip(&last, word))).collect()
}

/// Whether this one word stands for several commands.
pub(super) fn is_group(word: &str) -> bool {
    !group(word).is_empty()
}

/// What to say to words that name no command.
pub(super) fn unknown_command(typed: &[&str]) -> String {
    let names = |verbs: &[Verb]| verbs.iter().map(|verb| verb.spec().name).collect::<Vec<_>>();
    let said = typed.iter().take(2).copied().collect::<Vec<_>>().join(" ");
    let members = typed.first().map(|word| group(word)).unwrap_or_default();
    if let ([word], false) = (typed, members.is_empty()) {
        return format!("{word:?} is a group of commands: {}", names(&members).join(", "));
    }
    if let Some(verb) = ALL.iter().find(|verb| typed.first() == Some(&verb.spec().name)) {
        let name = verb.spec().name;
        return format!("{name:?} came as one word, with quotes. Leave them out: fconc {name}");
    }
    let near = meant(typed);
    if !near.is_empty() {
        return format!("Unknown command {said:?}. Did you mean {}?", names(&near).join(" or "));
    }
    if !members.is_empty() {
        return format!("Unknown command {said:?}. The group has: {}", names(&members).join(", "));
    }
    format!("Unknown command {said:?}; fconc robot-docs guide lists every command")
}

/// The words after `robot-docs` that help whoever typed this: the command meant, its group, or the guide.
pub(super) fn toward(typed: &[String]) -> Vec<&'static str> {
    let typed: Vec<&str> = typed.iter().map(String::as_str).take_while(|word| !word.starts_with('-')).collect();
    let members = typed.first().map(|word| group(word)).unwrap_or_default();
    let alone = typed.len() == 1 && !members.is_empty();
    match (meant(&typed).as_slice(), members.first()) {
        ([one], _) if !alone => words(*one),
        (_, Some(member)) => vec![words(*member)[0]],
        _ => vec!["guide"],
    }
}

/// What to say to an option that the command does not take: the ones probably meant, and all that it takes.
pub(super) fn unknown_option(typed: &str, valued: &[&str], switches: &[&str]) -> String {
    let takes: Vec<&str> = valued.iter().chain(switches).copied().collect();
    let said = plain(typed);
    // `--thickness` for `--thickness-ft`, or the other way round.
    let part = |long: &str, short: &str| long.strip_prefix(short).is_some_and(|rest| rest.starts_with('-'));
    let near: Vec<String> = takes
        .iter()
        .filter(|name| one_slip(&said, name) || part(name, &said) || part(&said, name))
        .map(|name| format!("--{name}"))
        .collect();
    let all: Vec<String> = takes.iter().map(|name| format!("--{name}")).collect();
    let mut text = format!("Unknown option --{typed}.");
    if !near.is_empty() {
        text.push_str(&format!(" Did you mean {}?", near.join(" or ")));
    }
    text.push_str(&if all.is_empty() {
        " This command takes no options.".to_owned()
    } else {
        format!(" This command takes {}.", all.join(", "))
    });
    text
}

/// What the options and input files of some commands mean, beyond the lists of their schemas.
fn notes() -> Vec<(&'static str, Json)> {
    vec![
        (
            "twin_bounds_inputs",
            Json::Arr(vec![
                Json::str(
                    "twin bounds --input PATH accepts fconc.twin.bounds.v1 with a common PeriodOutput or Capacity basis, finite nonnegative asset bounds, disclosures, requested linear functionals and max_pivots_per_endpoint.",
                ),
                Json::str(
                    "The basis pins Clinker or Cement, MetricTonne, a nonempty period and population. A disclosure supplies an exact operator, value, noise_variance, provenance_cluster and scope_evidence; these declarations do not authenticate physical support.",
                ),
                Json::str(
                    "Copies sharing a provenance cluster are fitted once and must agree on operator, value and noise. Only zero-noise disclosures constrain exact feasible-set bounds; positive-noise observations remain likelihood information.",
                ),
                Json::str(
                    "CertifiedBounds contains exact lower/upper endpoints and independently checked original-row optimal certificates for the functional and its negative. InfeasibleCertified carries a verified Farkas contradiction; neither a missing vertex nor a budget limit proves infeasibility.",
                ),
                Json::str(
                    "Incomplete queries report only verified endpoint or incumbent progress, no interval and no data-identifiability status, and degrade the command to exit 4. A certified infeasible supplied model is a completed audit with exit 0.",
                ),
                Json::str(
                    "Data identifiability describes the fitted observation operator and remains separate from physical interval width, posterior contraction and empirical calibration. No prior is accepted; a noisy observed coordinate can be statistically identified while its feasible-set interval stays wide.",
                ),
                Json::str(
                    "The district_bounds.json fixture bounds A at [800,1500], B at [500,1200], A+B at [2000,2000], A-B at [-400,1000] and noisy C at [0,1000] metric tonnes. This supplied Sim calculation is not an observed plant-output estimate, a sealed twin or permission to act.",
                ),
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
                Json::str(
                    "dispatch plan also accepts fconc.dispatch.return-qualified-routes.v1: every load-qualified-route field plus returned_inventory containing a complete fconc.load.returns.v1 replay.",
                ),
                Json::str(
                    "The final return-book clock must equal the dispatch as_of_us. Every original source truck, including terminal source history, must be an exact registered one-slot truck.",
                ),
                Json::str(
                    "Active Returned, Quarantined and Reassigned material withholds every fresh-batch candidate on its source truck with 866. Expiry, partial cleanup and refused disposal keep the remaining material in custody; no future cleanup time is inferred.",
                ),
                Json::str(
                    "All original candidates retain independent custody, load and ticket outcomes. Only their intersection reaches insertion, repair and the exact comparator. Selected trips link both load_audit_ref and return_audit_ref by unchanged identities.",
                ),
                Json::str(
                    "return_qualification retains per-truck lot witnesses, combined candidate verdicts and the full inventory replay. The embedded inventory digest identifies the containing dispatch input bytes, not a separately encoded nested object.",
                ),
                Json::str(
                    "Use fixtures/dispatch/return_qualified_routes.json and return_cleared_routes.json to compare a truck carrying expired material with an explicitly permitted and source-job-charged cleanup. Clearance removes only this custody exclusion; shifts, routes and other commitments remain binding.",
                ),
                Json::str(
                    "This is supplied Sim custody at one new-batch decision. Candidate starts before the decision are left out and counted in generation.before_decision; inventory completeness, execution, legal authority and driver HOS are not established, and permission_to_release remains false.",
                ),
            ]),
        ),
        (
            "load_limits_inputs",
            Json::Arr(vec![
                Json::str(
                    "load limits --input PATH accepts fconc.load.limits.v1 with units, context, gross components, required_constraints and every supplied constraint.",
                ),
                Json::str(
                    "Units are explicit lb, ft and yd3. Gross adds certified tare, batch-scale observations, retained material and fuel/water exactly once, with conservative absolute uncertainties and evidence references.",
                ),
                Json::str(
                    "Every bridge, axle-group, gross, GVWR, posting, permit and drum constraint remains binding. Bridge limits use nearest-500-lb rounding with a pinned tie rule, table edition and measured-spacing convention.",
                ),
                Json::str(
                    "Missing required constraints, evidence, rule editions, route law, axle configuration or rounding policies remain Indeterminate and refuse admission with 103. Invalid vehicle, route or half-open time permit scope refuses 104.",
                ),
                Json::str(
                    "Independent axle-group observations must admit consistent nonnegative axle masses and composed gross. Measured bridge spans must fit one axle layout, and repeated drum volumes must intersect. Contradictory observations cannot produce admission.",
                ),
                Json::str(
                    "CompletedAudit preserves compliant, exceeded and indeterminate checks and every supplied input. Its admissible flag covers only the declared Sim rules and manifest; permission_to_release is always false.",
                ),
            ]),
        ),
        (
            "load_returns_inputs",
            Json::Arr(vec![
                Json::str(
                    "load returns --input PATH accepts fconc.load.returns.v1 with as_of_us, money, opening_lots and events. See fixtures/returns/lifecycle.json for a complete replay.",
                ),
                Json::str(
                    "Wet mass and contained physical_water_ug are canonical microgram integer strings; physical water is included in wet mass and is not SSD dosage. Density supplies derived volume only. Opening balances name unique source loads, original jobs, trucks, first contact, source evidence and exact carrying costs.",
                ),
                Json::str(
                    "Splits consume the entire parent into exact mass/water partitions and conserve carrying cost. Children retain source lineage, first contact, the inclusive fresh_until deadline and lifetime drum-turn limits. Expiry creates no children or money and preserves truck custody; explicit quarantine also preserves that custody in its child.",
                ),
                Json::str(
                    "Reassignment requires an independently accepting order and its explicit discharge term. Actual delivery checks the stored term and authority again without spending quantity twice. FirstContact and already observed named anchors are supported; an unconfirmed future named anchor refuses.",
                ),
                Json::str(
                    "Fresh reuse, stabilization and secondary-product transfers require source evidence plus destination-scoped authority. Disposal/reclaim remain available to expired or quarantined material under scoped permits. Every authority budget is shared across descendants; conflicting definitions refuse.",
                ),
                Json::str(
                    "Terminal batch/processor/reclaimer transfers are supplied material contributions, not modeled fresh batches or recovered-product yields. External wash water has a separate measured inflow and separately permitted terminal outflow. Incurred charges must name the original source job and remain separate from carrying cost.",
                ),
                Json::str(
                    "Exact semantic event retries preserve their first outcome without consuming inventory, authority budget or money twice. Refused requests preserve material/cost state while monotone time and valid cumulative-turn observations remain recorded. A changed event identity payload refuses 231.",
                ),
                Json::str(
                    "CompletedReplayAudit retains every event outcome, immutable genealogy, custody, conservation balances, job charges, water streams, authority use and full supplied input. permission_to_release is false; source authenticity, actual execution, material quality and operational ledger posting are outside this supplied Sim replay.",
                ),
            ]),
        ),
        (
            "dispatch_driver_qualification",
            Json::Arr(vec![
                Json::str(
                    "dispatch plan also accepts fconc.dispatch.driver-qualified-routes.v1: every return-qualified field plus driver_clocks and driver_assignments. Each roster entry holds a complete fconc.driver.clocks.v1 clock and explicit available on-duty intervals at the exact planning decision.",
                ),
                Json::str(
                    "Each assignment names an original generated candidate by pour, load, route, truck, batch_us and added_site_hold_us, plus driver, maximum air-mile radius and evidence. Duplicate, unmatched or rewritten identities refuse. Missing assignments withhold affected schedules.",
                ),
                Json::str(
                    "The generated outbound and return legs are driving; batching, site service and turnaround remain on-duty. Trips may replace only declared available OnDuty time; fixed work and rest remain unchanged. Every selected trip occupies its driver through complete return and turnaround.",
                ),
                Json::str(
                    "Insertion, repair and the exact comparator all audit complete chronological driver schedules. A driver can neither run overlapping trucks nor spend the same remaining duty allowance independently on multiple pours. Repair can reroute an incumbent even when its truck, plant and pump do not conflict.",
                ),
                Json::str(
                    "driver_qualification retains original candidate bindings and baseline clocks; driver_schedule contains selected assignments and reconstructed-clock audits separately for insertion, repair and oracle. Selected trips carry driver and stable driver_audit_ref links. One supplied driver is supported per generated timing.",
                ),
                Json::str(
                    "This mode is a supplied new-batch Sim decision. Driver records, applicable law, inventory completeness and actual execution are not authenticated; permission_to_release is false. dispatch replan takes such snapshots in fconc.dispatch.qualified-replan.v1, not in fconc.dispatch.replan.v1.",
                ),
            ]),
        ),
        (
            "driver_clocks_inputs",
            Json::Arr(vec![
                Json::str(
                    "driver clocks --input PATH accepts fconc.driver.clocks.v1: one identified driver, exact decision and coverage, a supplied federal property-carrier rule pin, 60/7 or 70/8 cycle, carrier-day origin and complete ordered duty intervals. See fixtures/hos/driver_clocks_ordinary.json and driver_clocks_short_haul.json.",
                ),
                Json::str(
                    "Every instant and duration is a canonical integer string in microseconds. Segments partition coverage without gaps or overlap; missing support stays unknown. Fixed daily-rest, driving, elapsed-window, non-driving-break and cumulative-duty rules cannot be raised by input configuration.",
                ),
                Json::str(
                    "Carrier days are consecutive designated 24-hour periods. Air-mile radius is a supplied geodesic upper bound from the normal reporting location, independent of road travel time and distance. A short-haul claim includes return/release clocks and retained-record evidence.",
                ),
                Json::str(
                    "Ordinary thirty-minute breaks may combine non-driving statuses, including other on-duty work. The specific ready-mix waiting provision and construction restart have separate eligibility reports; an unproven exception never removes independent ordinary limits.",
                ),
                Json::str(
                    "CompletedAudit retains historical and planned findings, exception eligibility and exact clocks at the decision and planned end. Failed planned admission carries 105; a completed audit remains a successful calculation. Recorded evidence is supplied, not authenticated; permission_to_release is false. Split-sleeper extensions, adverse/emergency relief and general intrastate rules are outside this profile.",
                ),
            ]),
        ),
        (
            "load_adjust_inputs",
            Json::Arr(vec![
                Json::str(
                    "load adjust --input PATH accepts fconc.load.adjust.v1 with a versioned protocol, independent measured/physical starting quantities and an ordered receipt stream.",
                ),
                Json::str(
                    "Protocols are Forbidden, SingleBeforeDischarge or Incremental with an inclusive discharged-fraction bound. Authorizers, location/channel/time windows, per-increment caps, cumulative water, remaining binder and w/cm are checked independently.",
                ),
                Json::str(
                    "admit, mixing, sample and measured_discharge update only the measured book. actual_add and actual_discharge update only physical truth, even when an addition was unauthorized.",
                ),
                Json::str(
                    "Mixing revolutions are cumulative since the named increment. Representative samples name their increment. Repeated semantic receipts preserve the first outcome without changing either state; conflicting receipt reuse refuses 107.",
                ),
                Json::str(
                    "Every event id is a nonblank stable reference of at most 1024 UTF-8 bytes. Physical water sources require explicit quantities, including zero for known absence; missing or null sources refuse 198.",
                ),
                Json::str(
                    "Per-event protocol refusals remain visible in a completed audit alongside actual physical changes. Top-level success means the supplied replay completed; permission_to_actuate is always false.",
                ),
                Json::str(
                    "Discharge is homogeneous. Empty-load w/cm is null. The command adds no phase-evolution, strength, source-authentication or field-qualification claims.",
                ),
            ]),
        ),
        (
            "dispatch_replan_inputs",
            Json::Arr(vec![
                Json::str(
                    "dispatch replan --input PATH accepts fconc.dispatch.replan.v1 or fconc.dispatch.qualified-replan.v1 with initial, selection and 1..=32 ordered revisions.",
                ),
                Json::str(
                    "Legacy replay uses finite fconc.dispatch.plan.v1 snapshots. Qualified replay requires fconc.dispatch.load-qualified-routes.v1, return-qualified-routes.v1 or driver-qualified-routes.v1 for the initial snapshot and every revision; qualification cannot be downgraded. Each initial pour is explicitly selected by stable load/alternative names or waitlisted with trips=null.",
                ),
                Json::str(
                    "Each revision supplies a unique id, a complete scenario, an exact freeze_until_us string and explicit frozen pour/load identities. Decision clocks cannot move backward; each freeze horizon must be at or after its decision time.",
                ),
                Json::str(
                    "Started, completed, imminent and explicitly frozen trips retain their original phases. Keep downtime and other work in commitments; do not book retained trips again.",
                ),
                Json::str(
                    "A held partial pour retains discharged volume and occupied capacity and can resume when a feasible continuation returns. A withdrawn future start is never treated as executed just because the clock advances.",
                ),
                Json::str(
                    "Outputs distinguish complete-pour volume from discharged volume, preserve hold/search-limit reasons, and globally withhold new dispatch when retained capacity conflicts.",
                ),
                Json::str(
                    "Qualified replay applies all supplied ticket and measured-load checks before every revision. Only identities from the verified initial selection or private prior checkpoint can regenerate past starts; current evidence must match those historical candidates and the valid future candidates.",
                ),
                Json::str(
                    "Historical admitting audits remain distinct from current eligibility audits, with snapshot identities and canonical snapshot digests. A newly invalid fixed candidate holds its pour while its original occupancy and history remain recorded.",
                ),
                Json::str(
                    "The command verifies the original timetable and uses only internally produced checkpoints between revisions. It does not accept caller-authored checkpoints or establish evidence authenticity, complete route law, actual execution or dispatch permission. Drivers' hours are checked with driver-qualified snapshots only.",
                ),
            ]),
        ),
        (
            "dispatch_route_simulation_inputs",
            Json::Arr(vec![
                Json::str(
                    "dispatch simulate --input PATH accepts fconc.dispatch.simulate.routes.v1 with a routes-only snapshot, insertion or repair strategy, and an exact until_us horizon.",
                ),
                Json::str(
                    "Optional delays add nonnegative batching, outbound, unloading and inbound microseconds per pour/load. Outages close complete resources over half-open intervals. Cancellations name a pour and at_us. desk_ranks orders simultaneous acquisitions by rank, then stable identities.",
                ),
                Json::str(
                    "The initial feasible schedule remains separate from actual batching, travel, pump service, washout and return events. Completed resources release before same-tick cancellations/outages and new acquisitions.",
                ),
                Json::str(
                    "Already batched undelivered material remains in truck custody; elapsed planned return times do not free that truck. requested_yd3 equals delivered_yd3 plus retained_yd3 plus unbatched_yd3 at every reported stop.",
                ),
                Json::str(
                    "EventLimit and WorkLimit produce degraded exit 4 with the complete partial state. Horizon and blocked states preserve unresolved loads. All exact quantities are canonical decimal strings, and the result binds the exact input bytes.",
                ),
                Json::str(
                    "This slice is TimingAndCapacityOnly with permission_to_release=false. Qualified ticket/load/return/driver snapshots refuse rather than silently losing their checks. Actual delayed phases do not recheck planned shift ends, driver hours, discharge terms or measured-load limits. It is not a sealed traffic world or operational release.",
                ),
            ]),
        ),
        (
            "dispatch_ticketed_simulation_inputs",
            Json::Arr(vec![
                Json::str(
                    "dispatch simulate --input PATH also accepts fconc.dispatch.simulate.ticketed.v1: an unchanged route-mode simulation document plus exactly one ticket per requested pour/load.",
                ),
                Json::str(
                    "Each ticket declares a dated edition, source, validity interval, clock anchor, start assessment, explicit minute/revolution limits, immutable observed first_contact or batch_start, and independent actual-event readings and release_forecast.",
                ),
                Json::str(
                    "Release admission uses actual batch completion and a nominal route forecast from that instant, without future realized disruptions. Pump admission uses actual arrival, queue and discharge-start clocks. Exact equality passes. A load that fails before departure stays at the plant; one that fails at the site goes back undischarged in the truck's custody. The stage decides that, not the code.",
                ),
                Json::str(
                    "Revolution readings name actual departure_revs, arrival_revs and discharge_revs. Release forecasts separately supply to_discharge_revs and any future stated_anchor_revs; planned ticket alternatives are never substituted for actual readings.",
                ),
                Json::str(
                    "The report binds ticket contracts, gate decisions, exact clock/counter snapshots and causal physical event indices. Finish assessment refuses explicitly. TimingCapacityAndSuppliedDischargeTerms remains supplied Sim data with permission_to_release=false; measured-load, driver-hours and source authentication are outside this mode.",
                ),
            ]),
        ),
        (
            "dispatch_actual_load_qualification_inputs",
            Json::Arr(vec![
                Json::str(
                    "dispatch simulate --input PATH also accepts fconc.dispatch.simulate.load-qualified.v1 with exactly schema, simulation, route_segments and load_evidence. simulation is the complete existing ticketed wrapper over an unqualified route snapshot.",
                ),
                Json::str(
                    "route_segments rows name a route and its ordered segments. Each load_evidence row names pour, load, route, volume_yd3, observed_at_us, available_at_us and valid_until_us, and contains an unchanged fconc.load.limits.v1 audit.",
                ),
                Json::str(
                    "Release requires batch_completed <= observed_at <= available_at <= actual_departure < valid_until. The audit time, selected truck, route sequence and requested volume must bind actual execution; planned context is never rewritten into passing evidence.",
                ),
                Json::str(
                    "The existing exact load auditor checks all supplied gross, axle, bridge, GVWR, posting, drum and permit constraints. Permits must cover the half-open journey from actual departure through nominal arrival; expiry exactly at arrival passes. Future realized travel delay or outages do not enter this prediction.",
                ),
                Json::str(
                    "Missing, stale, unavailable, misbound or noncompliant evidence holds the load at the plant, retains all completed material and truck custody, and creates no departure or ready event. Ticket and load verdicts remain independent; a passing ticket may share the Held event with a refused load check.",
                ),
                Json::str(
                    "load_checks preserve actual batch/release clocks, nominal arrival, source_event, unchanged standalone audit or error, binding findings and refusal. Checks appear only when their owning event commits within both budgets; bounded prefixes contain no future actual check.",
                ),
                Json::str(
                    "The containing input_digest binds every nested audit; load_audit_digest_scope is ContainingDispatchInputFile. A separate canonical result_digest binds normalized declarations and execution. The simulation_load_limits.json fixture retains all 8 cubic yards when release at minute 7 would reach nominal arrival at minute 9 after permit expiry at minute 8.",
                ),
                Json::str(
                    "This mode reports TimingCapacitySuppliedDischargeTermsAndActualReleaseLoadLimits and permission_to_release=false. Availability, freshness and legal scope remain supplied declarations; actual future journey validity, source authentication, complete route law and driver HOS remain outside this mode.",
                ),
            ]),
        ),
        (
            "dispatch_actual_driver_qualification_inputs",
            Json::Arr(vec![
                Json::str(
                    "dispatch simulate --input PATH also accepts fconc.dispatch.simulate.driver-qualified.v1 with exactly schema, simulation, driver_clocks and driver_assignments. simulation is the complete measured-load-qualified wrapper.",
                ),
                Json::str(
                    "Each driver_clocks row supplies history as fconc.driver.clocks.v1 ending exactly at the initial decision, staffed_until_us, standby_max_air_miles (explicit null allowed), and evidence. Each driver_assignments row binds an original pour/load to driver, selected truck, route, max_air_miles and evidence.",
                ),
                Json::str(
                    "One driver is acquired with actual batching and stays occupied until actual Ready. Explicit staffed continuation is OnDuty; unsupported idle continuation is Unknown. Elapsed physical travel is Driving, while elapsed truck outages are OnDuty. No automatic rest, relief driver or handoff is invented.",
                ),
                Json::str(
                    "Batch, actual departure and actual site-return admission each audit the observed prefix plus only the nominal next driving leg. Future realized delays/outages and initial future short-haul return/release claims cannot establish admission. Ignored claims are reported, and ordinary rules remain independently available.",
                ),
                Json::str(
                    "A failed departure holds all batched material at the plant. A failed return creates DriverHeld at the site, retaining the driver, truck and any undisposed material without a fabricated Returned or Ready event. Already completed delivery remains delivered.",
                ),
                Json::str(
                    "driver_checks bind their effective clock, independent audit, stage and nominal leg to a committed source_event. Budget prefixes expose no check for an uncommitted event. Final driver_states retain observed clocks and current occupancy; input/result digests bind declarations and execution.",
                ),
                Json::str(
                    "The simulation_driver_hours.json fixture has eight minutes left in the driving window. Nominal batching and outbound travel pass initially, but a five-minute batch delay makes actual minute-seven departure project minute-nine arrival and refuse 105. Ticket/load checks pass and all eight cubic yards remain on the truck.",
                ),
                Json::str(
                    "TimingCapacitySuppliedDischargeTermsLoadLimitsAndActualDriverHours remains supplied Sim data with permission_to_release=false. Later realized driving excursions remain visible in observed clocks; source authentication, full rule discovery, relief policy and real dispatch remain outside this mode.",
                ),
            ]),
        ),
        (
            "dispatch_simulation_inputs",
            Json::Arr(vec![
                Json::str(
                    "dispatch simulate --input PATH accepts fconc.dispatch.simulate.v1: initial finite plan snapshot, until_us, budget and ordered events.",
                ),
                Json::str(
                    "budget requires exact max_records and max_decisions strings. Events carry unique id, at_us and kind: release_order with order, cancel_unstarted with pour, or block_resource with commitment.",
                ),
                Json::str(
                    "Completed resources release before same-time reveals; reveals revalidate the schedule before batch acquisition. Only acquired trips generate physical completion events.",
                ),
                Json::str(
                    "cancel_unstarted withdraws only unstarted loads. Acquired trips retain their supplied phases. This timing/capacity simulation does not dispose of returned material or provide load/HOS/quality admission.",
                ),
                Json::str(
                    "A complete clock horizon may still contain waitlisted orders. Exit 4 reports the last committed event tick when a record or decision budget ends the run.",
                ),
            ]),
        ),
        (
            "dispatch_economics_inputs",
            Json::Arr(vec![
                Json::str(
                    "dispatch economics --input PATH accepts fconc.dispatch.economics.v1 containing a route-mode, ticketed, load-qualified or driver-qualified route simulation and a complete economic contract.",
                ),
                Json::str(
                    "Every requested pour/load needs terms: promised_by_us, initial service/return valuations, delay quanta per microsecond, unserved/cancellation charges and retained-return quanta per cubic yard.",
                ),
                Json::str(
                    "The contract preserves project, covered period and monetary axes. Positive discount knots start at the decision with factor one and use exact interpolation without extrapolation.",
                ),
                Json::str(
                    "Actual lifecycle events drive the same exposure identities through recognition, remeasurement and release. payments remain explicit full settlements after final outcomes. Optional partial_payments add remaining_quanta for the unpaid loss; zero remainder stays open. All payments for one load/component need distinct dates, and final settlement follows every installment. A budget-limited boundary defers same-time cash and remaining marks.",
                ),
                Json::str(
                    "Ticketed, load-qualified and driver-qualified execution use the same internally admitted physical run. Admission refusal affects losses only through actual contractual outcome events; no refusal code, driver hour or stranded truck is itself priced. The hashed execution retains complete declarations, gate checks and observed driver states independently of every economic price or payment.",
                ),
                Json::str(
                    "A delivered load whose return is refused keeps its material exposure released and its service outcome final. A loaded truck stranded before delivery retains its unresolved material mark until an implemented final event. Valid service installments never clear custody, and later cash dates never advance observed driver clocks.",
                ),
                Json::str(
                    "Outputs retain the execution, every causal posting, open obligations, actual cash and an exact zero-residual PV reconciliation. Supplied additive losses do not establish profit, a policy score, sealer qualification or dispatch permission.",
                ),
            ]),
        ),
        (
            "mix_comparison_inputs",
            Json::Arr(vec![
                Json::str(
                    "mix compare --input PATH accepts fconc.mix.compare.v1 with at=Acceptance, reference and candidate documented dispersion records, and an optional cement_response assumption.",
                ),
                Json::str(
                    "Both scopes must match project, continuing family, protocol/version, criterion and fcr rule, specified strength, age/tolerance, specimen geometry/cure/lab/method, sampling point and common population/time support. File-local labels and supplied MixVersionId digests are not authenticated records.",
                ),
                Json::str(
                    "The existing exact required_average_strength calculation runs for each documented record and retains sample count/factor, both formula branches, governing branch, floor and margin. Mean-only comparisons, unmatched scopes and conflicting use of one record identity refuse 111.",
                ),
                Json::str(
                    "Differences are ReferenceMinusCandidate. The fixture changes sd from 512 to 412 psi with 30 observations, changes the governing branch from IndividualTest to ThreeTestAverage, and reduces the required-average floor from 4692.96 to 4552.08 psi, an exact 140.88 psi difference.",
                ),
                Json::str(
                    "Only a supplied positive Cement response per YieldedConcreteYd3 produces an equivalent cement delta. The fixture's 8 psi per lb/yd3 gives 17.61 lb/yd3; its supplied nominal 2026 USD 0.077/lb price gives USD 1.35597/yd3. Missing response or price leaves the corresponding quantity absent; increases remain negative deltas.",
                ),
                Json::str(
                    "The report declares MatchedRequiredAverageFloor, acceptance_probability_status=NotEvaluated and actual_savings_established=false. This supplied Sim floor comparison does not establish probability equality, authenticate dispersion records, qualify a mix, issue acceptance or close GATE-QC-MATCH-01.",
                ),
            ]),
        ),
        (
            "mix_risk_inputs",
            Json::Arr(vec![
                Json::str(
                    "mix match-risk --input PATH accepts fconc.mix.match-risk.v1 with at=AcceptanceProbability, a common exact target_probability, the existing reference/candidate scope and dispersion records, and complete reference_law/candidate_law declarations.",
                ),
                Json::str(
                    "Each law binds id, mix_version, evidence and an identical strictly increasing sampled_at_us schedule. A path has id, positive exact probability and signed offsets_psi for every test. Weights sum exactly to one, and every position has zero expected offset; incoherent or oversized laws refuse 111.",
                ),
                Json::str(
                    "Every supplied whole-series path is checked against every individual-strength and overlapping three-test criterion. An exact weighted critical-mean quantile is combined with the documented required-average floor and nonnegative-strength support bound; no independence or normality is assumed.",
                ),
                Json::str(
                    "Outputs preserve the target, achieved probabilities, overshoot, trigger intersection, binding constraints, each path threshold and dependence diagnostics. Effective counts describe model variance only. Both sides meet a common minimum target; their achieved probabilities can differ.",
                ),
                Json::str(
                    "The dependence fixture keeps marginal sd at 512 psi but changes independent paths to common variation: at 99% target the required mean rises from 4692.96 to 5024 psi. The variance fixture retains common dependence while reducing sd to 412 psi and lowers the required mean from 5024 to 4824 psi.",
                ),
                Json::str(
                    "ExactConditionalOnSuppliedLaw remains a supplied Sim model, with empirical_calibration=NotAssessed and no generalization to unlisted paths. Optional explicit cement response and price assumptions derive signed equivalents; this result does not authenticate records, establish actual savings or issue operational acceptance.",
                ),
            ]),
        ),
        (
            "mix_inputs",
            Json::Arr(vec![
                Json::str(
                    "mix solve --input PATH accepts fconc.mix.solve.v1; mix check additionally requires --recipe PATH with fconc.mix.recipe.v1 or a saved solve envelope.",
                ),
                Json::str(
                    "Pin FullDeficitAbsorption and a nominal USD year. Use exact decimal strings or numerator/denominator string objects for quantities.",
                ),
                Json::str(
                    "Cement, Scm and Filler use DryParticle density. Aggregate uses SSD density, oven-dry stock, and oven-dry moisture/absorption fractions.",
                ),
                Json::str(
                    "The solver checks absolute volume, dosage water, finite stocks, minimum cementitious content, maximum water/cementitious ratio and maximum SCM fraction.",
                ),
                Json::str(
                    "A complete optimum includes an independently verified original-row dual certificate. Budget exit 4 keeps a checked feasible batch. Its lower bound is then 0, for no price may be negative, so the gap is the whole cost.",
                ),
                Json::str(
                    "The checker does not rerun optimization. It reports every original row and nonnegativity slack; a well-formed infeasible recipe is a completed audit with feasible=false.",
                ),
                Json::str(
                    "Saved results must match exact scenario bytes, complete reconstructed masses and source properties, and their original-row proof. These supplied Sim results confer no material qualification or batching permission.",
                ),
            ]),
        ),
        (
            "quality_inputs",
            Json::Arr(vec![
                Json::str("Strength options are exact decimal psi strings, never binary floating-point values."),
                Json::str("Documented records support 15, 20, 25, or at least 30 tests; no interpolation is assumed."),
                Json::str("--no-record selects a separate table and cannot be combined with --sd-psi or --tests."),
                Json::str("quality evaluate takes semicolon-separated tests of comma-separated specimen strengths."),
                Json::str("Evaluation input order is chronological sample order; every supplied specimen is used."),
                Json::str("Evaluation specimens are standard-cured toy fixtures of the explicit --specimen size."),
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
                    "All scores are lower-is-better hypothetical calculations. A finite quantile grid is not CRPS. Log scoring and skill inference remain unavailable. forecast register shows when a forecast was made, and forecast results scores registered forecasts against published figures.",
                ),
            ]),
        ),
        (
            "ledger_inputs",
            Json::Arr(vec![
                Json::str(
                    "forecast import-preledger --store PATH makes a ledger folder where there is none and fills it with the project's published forecasts.",
                ),
                Json::str(
                    "ledger verify --store PATH reads a local cell under a shared lock, rebuilds its committed journal/CAS/MMR and refuses uncommitted bytes. It never opens a writer or advances the writer epoch.",
                ),
                Json::str(
                    "ledger restore-verify requires --store PATH --cell N --seq N --last HASH --root HASH. Use all four components of an independently retained checkpoint; do not obtain the expected checkpoint from the backup being checked.",
                ),
                Json::str(
                    "ledger anchor --store PATH prints the checkpoint as one line, anchor.text, and the request that has a time stamp authority sign it. Later, --anchor FILE --token FILE with that line and the authority's answer show whether the store still begins with the entries that were signed; 239 means that it does not. Only ledger anchor looks at time stamps. A checkpoint that you wrote down does the same for you; a signed one also convinces others.",
                ),
                Json::str(
                    "Cell is a nonzero u64, sequence is a u64 including zero, and both hashes have exactly 64 hex digits. Counts are canonical decimal strings in JSON; output hashes are lowercase.",
                ),
                Json::str(
                    "ledger recover --store PATH is a read-only preview. It reports the committed checkpoint, uncommitted journal tail and orphan filenames, and takes no --apply.",
                ),
                Json::str(
                    "ledger recover-apply --store PATH --cell N --seq N --last HASH --root HASH performs it, given the checkpoint that the preview printed; any other refuses 239. It rechecks the complete checkpoint under an exclusive writer lock and archives interrupted bytes with a receipt before removal.",
                ),
                Json::str(
                    "ledger backup --store PATH --to DIR copies the committed history into one file in an existing folder, reads it back and prints the checkpoint. Keep all four parts of it somewhere else. ledger restore --from DIR --store NEW --cell N --seq N --last HASH --root HASH makes a new cell from the file. It replaces nothing, and refuses 239 when the folder has only other checkpoints of that cell.",
                ),
                Json::str(
                    "forecast import-preledger --tape PATH --store PATH checks a tape under archive/forecasts and its signed timestamps, then adds the lines that the cell lacks. If any line is wrong it writes nothing. ledger verify checks such a cell like any other, and forecast results --store PATH scores its forecasts against the figures that are out.",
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
                    "These checks do not execute domain certificates, authenticate principals, reconcile external systems or authorize operational activity.",
                ),
            ]),
        ),
        (
            "scenario_inputs",
            Json::Arr(vec![
                Json::str(
                    "econ replay, ledger audit, forecast replay and forecast calibration accept --input PATH. Run the examples from the repository root; complete inputs are in fixtures/econ, fixtures/conservation, fixtures/forecast and archive/forecasts/replays.",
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
                    "An optional carbon section names the period, what the masses are per (denominator), the origin of the CO2 that each reaction makes, and the state of the carbon in each stock: feed, clinker, gas, captured, stored or product:STREAM. The answer's carbon then holds the kilograms of carbon in each state and the CO2 of every movement by origin. See fixtures/conservation/kiln_carbon.json.",
                ),
                Json::str(
                    "forecast replay uses schema FMT-FORECAST-REPLAY-1. Every expected series/period cell needs candidate and baseline registrations and a resolution field, explicitly null when unresolved. Partial periods have no complete mean; the full-panel mean requires every outcome.",
                ),
                Json::str(
                    "forecast calibration uses schema FMT-CALIBRATION-IN-2. promise holds the share that a range should hold, or the levels of the quantiles that the forecasts give. Each period has one cell for every stratum: how many outcomes there are (of), and how many the range held (held), or how many lie below each quantile (under) and at or below it (up_to). resolved_us is null while an outcome is missing. Without strata the one key is all. With a baseline, a cell also has the sums of the widths and of both losses. Each period counts once, whatever its number of outcomes. fault says how a promise fails: TooNarrow, TooWide, TooHigh, TooLow or Unsteady. A claim that the outcomes do not bear out is refused with 247. See archive/forecasts/replays/rl-con-08.json; tools/week1/lane_report.py writes such a file from a settled tape.",
                ),
                Json::str(
                    "Original forecast registration/build/source SHA-256 references are preserved. Supplied labels and first-print declarations are unverified; replay contributes zero skill and performs no inference.",
                ),
                Json::str(
                    "Successful envelopes bind the exact input-file digest and complete replay output, so reusing a path cannot hide changed inputs. All four commands are read-only and retain conservative Sim claim limits.",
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
                    "archive has kind, audited_at_us and evidence. AuthenticVintages adds coverage; Partial adds coverage and nonoverlapping gaps; ProspectiveOnly adds since_us. Historical coverage cannot extend beyond the audit, and an audit cannot postdate the scenario cutoff.",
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
            "quality_season_inputs",
            Json::Arr(vec![
                Json::str(
                    "quality season --input PATH accepts FMT-QUALITY-SEASON-1: an immutable protocol, season_start_us, season_end_us, as_of_us, the complete roster of preassigned TestPlans and separately dated reports. All exact times, counts and strengths are strings. See fixtures/quality/season_delayed_report.json and season_report_runout.json.",
                ),
                Json::str(
                    "Protocol fields: id, version, criterion, graph, approval, project, family, specified_psi, test_age_us, age_tolerance_us, reporting_lag_us, specimen (6x12 or 4x8), lab, method, invalidation_reasons and pinned_at_us. The bounded evaluator uses standard-cured specimens and records supplied authorities without authenticating them.",
                ),
                Json::str(
                    "Each roster entry has test, sample, first_contact_at_us, sampled_at_us, registered_at_us and assignments. An assignment has specimen, role (Acceptance, Reserve, Contingency or Companion) and age_us. A report has test and specimens; each observation has specimen, broken_at_us, reported_at_us and exactly one strength_psi or invalidation {reason,evidence,determination}. Unreported tests remain in the roster.",
                ),
                Json::str(
                    "Reports become visible only when their complete retained observation set is available at as_of_us. The three-test windows follow the complete sample-ordered roster; a missing middle report blocks its windows instead of splicing later tests together. Report deadlines remain explicit after season end and overdue results are retained.",
                ),
                Json::str(
                    "Individual deficiencies and low-trend episodes have separate cases and obligations. Late windows can join existing trend episodes; merge aliases preserve earlier case identities. One connected episode has one process-correction case. This reporting continuation does not settle investigations, infer economic losses, grant acceptance or supply a sealed-world promotion gate.",
                ),
            ]),
        ),
    ]
}
