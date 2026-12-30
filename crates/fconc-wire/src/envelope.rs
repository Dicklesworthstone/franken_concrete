//! The read-only M0 subset of FMT-ENV-1. Status, exits and limits are computed here.

use crate::{
    Json, output,
    verbs::{Verb, VerbOutput},
};
use fconc_core::blake3::hash_bytes;
use fconc_core::claim::{
    AssessedEvidence, CalibrationStatus, EpistemicSummary, Evidence, EvidenceClassKind, EvidenceOrigin, ExecutionMode,
    KnowledgeState, SummaryContext, SummaryUse,
};
use fconc_core::noclaim::NoClaimFlags;
use fconc_core::refusal::{EffectState, RefusalCode};
use fconc_core::time::ConcreteTime;

/// An immutable read-only response with no authority-bearing receipt.
/// Ledger diagnostics may report an interrupted publication already present in the inspected store.
#[derive(Clone, Debug)]
pub struct Envelope {
    verb: String,
    data: Json,
    exit: u8,
    refusal: Option<RefusalCode>,
    /// What else failed beside the refusal, in the order of the guards.
    also_failed: Vec<RefusalCode>,
    what: Option<String>,
    build: String,
    input_hash: String,
    as_of: ConcreteTime,
    epistemic: EpistemicSummary,
    /// The words after `robot-docs` that a failure points to; empty for the ones that its verb gives.
    help: Vec<&'static str>,
}

impl Envelope {
    /// A successful calculation or discovery result for a registered verb.
    /// Supplied-file outputs carry `input_digest`; their full emitted data binds the anchor
    /// automatically, including any additional input digests or certificates.
    #[must_use]
    pub fn success(output: VerbOutput, build: &str, input: &[u8]) -> Self {
        Self::from_output(output, build, input, None)
    }

    fn from_output(output: VerbOutput, build: &str, input: &[u8], degraded_reason: Option<&str>) -> Self {
        let mut data = output.to_json();
        if let Some(reason) = degraded_reason
            && let Json::Obj(fields) = &mut data
        {
            fields.retain(|(name, _)| name != "degraded_reason");
            fields.push(("degraded_reason".to_owned(), Json::str(reason)));
        }
        let compiled_domain: Option<&[u8]> = match output {
            VerbOutput::ForecastLanes(_) => Some(b"\0fconc-compiled-lanes-v1\0"),
            VerbOutput::TwinPlants(_) => Some(b"\0fconc-compiled-plants-v1\0"),
            VerbOutput::ClaimAssess(_) => Some(b"\0fconc-compiled-claims-v1\0"),
            VerbOutput::TwinOwners(_) => Some(b"\0fconc-compiled-owners-v1\0"),
            VerbOutput::TwinTerminals(_) => Some(b"\0fconc-compiled-terminals-v1\0"),
            VerbOutput::TwinDocks(_) => Some(b"\0fconc-compiled-docks-v1\0"),
            VerbOutput::TwinAsh(_) => Some(b"\0fconc-compiled-ash-v1\0"),
            VerbOutput::TwinMarket(_) => Some(b"\0fconc-compiled-market-v1\0"),
            VerbOutput::TwinTrends(_) => Some(b"\0fconc-compiled-trends-v1\0"),
            VerbOutput::TwinBids(_) => Some(b"\0fconc-compiled-bids-v1\0"),
            VerbOutput::TwinAir(_) => Some(b"\0fconc-compiled-air-v1\0"),
            VerbOutput::TwinWeather(_) => Some(b"\0fconc-compiled-weather-v1\0"),
            VerbOutput::TwinHaul(_) => Some(b"\0fconc-compiled-haul-v1\0"),
            VerbOutput::TwinHeat(_) => Some(b"\0fconc-compiled-heat-v1\0"),
            VerbOutput::TwinShock(_) => Some(b"\0fconc-compiled-shock-v1\0"),
            VerbOutput::TwinRail(_) => Some(b"\0fconc-compiled-rail-v1\0"),
            VerbOutput::TwinRoute(_) => Some(b"\0fconc-compiled-route-v1\0"),
            VerbOutput::TwinStops(_) => Some(b"\0fconc-compiled-stops-v1\0"),
            VerbOutput::TwinStock(_) => Some(b"\0fconc-compiled-stock-v1\0"),
            VerbOutput::TwinPrice(_) => Some(b"\0fconc-compiled-price-v1\0"),
            VerbOutput::TwinCost(_) => Some(b"\0fconc-compiled-cost-v1\0"),
            VerbOutput::TwinEnergy(_) => Some(b"\0fconc-compiled-energy-v1\0"),
            VerbOutput::TwinSwing(_) => Some(b"\0fconc-compiled-swing-v1\0"),
            VerbOutput::TwinRun(_) => Some(b"\0fconc-compiled-run-v1\0"),
            VerbOutput::TwinPour(_) => Some(b"\0fconc-compiled-pour-v1\0"),
            VerbOutput::MixChange(_) => Some(b"\0fconc-compiled-mix-v1\0"),
            VerbOutput::GymFleet(_) => Some(b"\0fconc-compiled-fleet-v1\0"),
            VerbOutput::MixWait(_) => Some(b"\0fconc-compiled-ripe-v1\0"),
            VerbOutput::MixSalt(_) => Some(b"\0fconc-compiled-salt-v1\0"),
            VerbOutput::MixSetting(_) => Some(b"\0fconc-compiled-setting-v1\0"),
            VerbOutput::QualityTarget(_) => Some(b"\0fconc-compiled-strength-v1\0"),
            VerbOutput::QualityEarly(_) => Some(b"\0fconc-compiled-early-v1\0"),
            VerbOutput::MillYear(_) => Some(b"\0fconc-compiled-power-v1\0"),
            VerbOutput::RegBinding(_) => Some(b"\0fconc-compiled-rules-v1\0"),
            VerbOutput::RegStatus(_) => Some(b"\0fconc-compiled-status-v1\0"),
            VerbOutput::TwinClosings(_) => Some(b"\0fconc-compiled-closings-v1\0"),
            VerbOutput::TwinReadymix(_) => Some(b"\0fconc-compiled-readymix-v1\0"),
            VerbOutput::MirrorCatalog(_) | VerbOutput::MirrorRights(_) | VerbOutput::MirrorClocks(_) => {
                Some(b"\0fconc-compiled-sources-v1\0")
            }
            _ => None,
        };
        let (as_of, input_hash, epistemic) = if let Some(domain) = compiled_domain {
            let Some(Json::Str(through)) = data.get("last_evidence_us") else {
                unreachable!("validated archive view carries its evidence clock")
            };
            let as_of = ConcreteTime::from_micros(through.parse().expect("validated archive timestamp"));
            let mut anchored = input.to_vec();
            anchored.extend_from_slice(domain);
            anchored.extend_from_slice(data.encode().as_bytes());
            let asked_what_if = match output {
                VerbOutput::TwinStock(_) => data.get("stopped") != Some(&Json::Null),
                VerbOutput::TwinEnergy(_) => data.get("swapped") != Some(&Json::Null),
                VerbOutput::TwinSwing(_) => data.get("swung") != Some(&Json::Null),
                VerbOutput::RegStatus(_) => data.get("supposed") != Some(&Json::Null),
                VerbOutput::TwinPour(_)
                | VerbOutput::MixChange(_)
                | VerbOutput::MixWait(_)
                | VerbOutput::MixSalt(_)
                | VerbOutput::MixSetting(_)
                | VerbOutput::QualityTarget(_)
                | VerbOutput::QualityEarly(_) => data.get("told") != Some(&Json::Null),
                _ => false,
            };
            let (class, origin, state) = if asked_what_if
                || matches!(
                    output,
                    VerbOutput::TwinHaul(_)
                        | VerbOutput::TwinShock(_)
                        | VerbOutput::TwinRoute(_)
                        | VerbOutput::TwinRun(_)
                        | VerbOutput::GymFleet(_)
                        | VerbOutput::TwinClosings(_)
                        | VerbOutput::MillYear(_)
                ) {
                // Worked out from public records: a plan that nobody carried out, a change that never came, what plants
                // would sell if the listed closings came true and nothing else changed, what a way
                // would cost at grain's rates for trucks and barges and at the mean of the waybills for trains, months
                // that are run by a rule from what buyers want, a pour or a mix that is only asked about, a year of
                // simulated days, a proposal taken for a final rule, or a mill that nobody has at prices that were
                // made.
                (
                    EvidenceClassKind::ModelledUncalibrated,
                    EvidenceOrigin::CounterfactualInference,
                    KnowledgeState::Estimated,
                )
            } else if matches!(
                output,
                VerbOutput::TwinRail(_)
                    | VerbOutput::TwinStops(_)
                    | VerbOutput::TwinStock(_)
                    | VerbOutput::TwinPrice(_)
                    | VerbOutput::TwinCost(_)
                    | VerbOutput::TwinEnergy(_)
                    | VerbOutput::TwinSwing(_)
                    | VerbOutput::TwinPour(_)
                    | VerbOutput::MixChange(_)
                    | VerbOutput::MixWait(_)
                    | VerbOutput::MixSalt(_)
                    | VerbOutput::MixSetting(_)
                    | VerbOutput::QualityTarget(_)
                    | VerbOutput::QualityEarly(_)
            ) {
                // From a sample, of the railroads' waybills or two kilns of a hundred, or between two yearly counts, or
                // a survey that USGS or Census completed with estimates, or tons of fuel times a usual heat, or
                // measured peaks and strengths beside those that a rule gives.
                (EvidenceClassKind::Derived, EvidenceOrigin::ObservedPublic, KnowledgeState::Estimated)
            } else if matches!(output, VerbOutput::TwinHeat(_)) {
                // Physics solved from the inputs that reports print, beside what was measured there. How far off it is
                // was found out, and nothing was corrected for it.
                (EvidenceClassKind::ModelledUncalibrated, EvidenceOrigin::ObservedPublic, KnowledgeState::Estimated)
            } else if matches!(output, VerbOutput::ClaimAssess(_)) && data.get("tonnes") == Some(&Json::Null) {
                // A search that found nothing.
                (EvidenceClassKind::Measured, EvidenceOrigin::ObservedPublic, KnowledgeState::Unknown)
            } else {
                (EvidenceClassKind::Derived, EvidenceOrigin::ObservedPublic, KnowledgeState::Known)
            };
            let summary = descriptive_summary(class, origin, state, as_of, false);
            (as_of, hash_bytes(&anchored).to_hex(), summary)
        } else if matches!(
            output,
            VerbOutput::LedgerVerify(_)
                | VerbOutput::LedgerRestoreVerify(_)
                | VerbOutput::LedgerAnchor(_)
                | VerbOutput::LedgerRecover(_)
                | VerbOutput::LedgerRecoverApply(_)
                | VerbOutput::LedgerBackup(_)
                | VerbOutput::LedgerRestore(_)
                | VerbOutput::ForecastImportPreledger(_)
                | VerbOutput::ForecastRegister(_)
                | VerbOutput::ForecastResults(_)
        ) {
            // The same path and argv can inspect a different checkpoint or interruption on a later call.
            let mut anchored = input.to_vec();
            anchored.extend_from_slice(b"\0fconc-ledger-diagnostic-v1\0");
            anchored.extend_from_slice(data.encode().as_bytes());
            (ConcreteTime::EPOCH, hash_bytes(&anchored).to_hex(), calculator_summary(false))
        } else if data.get("input_digest").is_some() || matches!(output, VerbOutput::Certify(_)) {
            // A supplied file may change while its path and command line remain identical.
            // Every supplied-file result carries this marker. Binding by that contract keeps
            // newly registered scenario verbs covered without a second, stale verb allowlist.
            // Bind the complete emitted data, including extra file digests and degraded reasons.
            let mut anchored = input.to_vec();
            anchored.extend_from_slice(b"\0fconc-scenario-replay-v1\0");
            anchored.extend_from_slice(data.encode().as_bytes());
            (ConcreteTime::EPOCH, hash_bytes(&anchored).to_hex(), calculator_summary(false))
        } else {
            (ConcreteTime::EPOCH, hash_bytes(input).to_hex(), calculator_summary(false))
        };
        Self {
            verb: output.verb().spec().name.to_owned(),
            data,
            exit: if degraded_reason.is_some() { 4 } else { 0 },
            refusal: None,
            also_failed: Vec::new(),
            what: degraded_reason.map(str::to_owned),
            build: build.to_owned(),
            input_hash,
            as_of,
            epistemic,
            help: Vec::new(),
        }
    }

    /// A useful but incomplete diagnostic. Partial output is distinct from an unknown effect.
    /// On output-bound paths, `degraded_reason` is included before computing the anchor hash.
    #[must_use]
    pub fn degraded(output: VerbOutput, build: &str, input: &[u8], reason: &str) -> Self {
        Self::from_output(output, build, input, Some(reason))
    }

    /// A usage, foundation or registered domain failure. Read-only commands cannot report unknown effects.
    #[must_use]
    pub fn failure(verb: &str, exit: u8, code: Option<RefusalCode>, what: &str, build: &str, input: &[u8]) -> Self {
        let supported = code.is_none_or(|value| value.effect_state() == EffectState::NoEffect);
        let (exit, code, what) = if supported {
            (code.map_or(if matches!(exit, 2 | 5 | 6 | 7 | 8) { exit } else { 8 }, RefusalCode::exit), code, what)
        } else {
            (8, None, "a read-only calculator cannot emit an effect-bearing refusal")
        };
        Self {
            verb: verb.to_owned(),
            data: Json::obj(vec![("error", Json::str(what))]),
            exit,
            refusal: code,
            also_failed: Vec::new(),
            what: Some(what.to_owned()),
            build: build.to_owned(),
            input_hash: hash_bytes(input).to_hex(),
            as_of: ConcreteTime::EPOCH,
            epistemic: calculator_summary(code.is_some()),
            help: Vec::new(),
        }
    }

    /// The same refusal with what else failed for this input (ADR-GUARD-05). It changes neither the code nor the exit.
    /// Without a refusal there is nothing beside which these could stand, and they are dropped.
    #[must_use]
    pub fn with_also_failed(mut self, codes: &[RefusalCode]) -> Self {
        if let Some(refusal) = self.refusal {
            self.also_failed = codes.iter().copied().filter(|code| *code != refusal).collect();
        }
        self
    }

    /// The same failure, pointing to the help on these words, which name a registered command or group.
    #[must_use]
    pub fn with_help(mut self, words: &[&'static str]) -> Self {
        self.help = words.to_vec();
        self
    }

    /// A local ledger diagnostic may describe an existing partial publication declared by its verb.
    ///
    /// The compiled verb contract controls the admitted refusal and exit; this formatter does not originate
    /// a ledger-domain refusal. This does not admit unknown effects. Ordinary calculator failures
    /// keep the stricter constructor above; undeclared effects still become verification failures.
    #[must_use]
    pub fn ledger_failure(
        verb: Verb,
        exit: u8,
        code: Option<RefusalCode>,
        what: &str,
        build: &str,
        input: &[u8],
    ) -> Self {
        if let Some(refusal) = code
            && matches!(
                verb,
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
            && refusal.effect_state() == EffectState::PartialRecoverable
            && verb.spec().refusals.contains(&refusal.number())
            && verb.spec().exits.contains(&refusal.exit())
        {
            let mut result = Self::failure(verb.spec().name, refusal.exit(), None, what, build, input);
            result.exit = refusal.exit();
            result.refusal = Some(refusal);
            result.epistemic = calculator_summary(true);
            return result;
        }
        Self::failure(verb.spec().name, exit, code, what, build, input)
    }

    /// What the command answered, with the reason of a degraded answer.
    #[must_use]
    pub const fn data(&self) -> &Json {
        &self.data
    }

    /// How to mend a refusal: the registry's words, else its command if this program has it, else the command's help.
    fn fix_hint(&self, code: RefusalCode) -> String {
        let command = code.fix_cmd().filter(|fix| output::runnable(fix));
        let help = if crate::verbs::lookup(&self.verb).is_some() { self.verb.as_str() } else { "guide" };
        output::hint(code).or(command).map_or_else(|| format!("fconc robot-docs {help}"), str::to_owned)
    }

    /// The exact process exit class; never 1.
    #[must_use]
    pub const fn exit(&self) -> u8 {
        self.exit
    }

    /// The fourteen normative top-level fields, in order, with every optional field present as null.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let status = if self.refusal.is_some() {
            "refused"
        } else if self.exit == 0 {
            "ok"
        } else if self.exit == 4 {
            "degraded"
        } else {
            "failed"
        };
        let class = crate::verbs::lookup(&self.verb).map_or("read_calculator", |verb| verb.spec().action_class);
        let reasons = self.epistemic.reasons().iter().map(|reason| Json::str(reason.wire())).collect();
        let refusal = self.refusal.map_or(Json::Null, |code| {
            let mut fields = output::refusal_fields(code, &self.also_failed);
            fields.extend(vec![
                ("retryable", Json::Bool(false)),
                ("what", Json::str(self.what.as_deref().unwrap_or(code.name()))),
                ("where", Json::Null),
                ("why", Json::Str(format!("registries/refusals.toml#{}", code))),
                ("requires_input", Json::Arr(Vec::new())),
                ("fix_hint", Json::Str(self.fix_hint(code))),
                ("alternatives", Json::Arr(Vec::new())),
                ("docs", Json::str("robot-docs#refusals")),
            ]);
            Json::obj(fields)
        });
        Json::obj(vec![
            ("v", Json::Int(1)),
            ("contract_version", Json::str("1.1.0")),
            ("verb", Json::str(&self.verb)),
            ("status", Json::str(status)),
            ("exit", Json::Int(i128::from(self.exit))),
            (
                "world",
                Json::obj(vec![
                    ("kind", Json::str("Sim")),
                    ("instance", Json::str("W-M0-CALCULATOR")),
                    ("tenant", Json::Null),
                    ("campaign", Json::Null),
                    ("effects_real", Json::Bool(false)),
                    (
                        "clock",
                        Json::obj(vec![
                            ("now", Json::Str(self.as_of.micros().to_string())),
                            ("mode", Json::str("paced")),
                            ("charged_us", Json::str("0")),
                            (
                                "charge_rule",
                                Json::Str(format!("registries/action_classes.toml#{class}.charged_latency")),
                            ),
                        ]),
                    ),
                ]),
            ),
            (
                "anchor",
                Json::obj(vec![
                    ("as_of", Json::Str(self.as_of.micros().to_string())),
                    ("build", Json::str(&self.build)),
                    ("data_hash", Json::str(&self.input_hash)),
                    ("freshness", Json::str("current")),
                    ("stale_parents", Json::Arr(Vec::new())),
                ]),
            ),
            ("data", self.data.clone()),
            (
                "epistemic",
                Json::obj(vec![
                    ("decision_grade", Json::Bool(self.epistemic.decision_grade())),
                    ("weakest_class", Json::str(self.epistemic.weakest_class().name())),
                    (
                        "origins",
                        Json::Arr(self.epistemic.origins().iter().map(|origin| Json::str(origin.name())).collect()),
                    ),
                    ("validity_ok", Json::Bool(self.epistemic.validity_ok())),
                    ("states", Json::Arr(Vec::new())),
                    ("uu", Json::Null),
                    ("calibration", Json::obj(vec![("kind", Json::str(self.epistemic.calibration().name()))])),
                    ("families", Json::Arr(Vec::new())),
                    ("absence", Json::Arr(Vec::new())),
                    ("determinations", Json::Arr(Vec::new())),
                    ("non_decision_reasons", Json::Arr(reasons)),
                    ("no_claim", NoClaimFlags.to_json()),
                ]),
            ),
            (
                "effect_state",
                Json::obj(vec![
                    ("occurrence", Json::Null),
                    ("state", Json::str(self.refusal.map_or(EffectState::NoEffect, RefusalCode::effect_state).wire())),
                ]),
            ),
            ("refusal", refusal),
            ("next_actions", contextual_next_actions(self)),
            ("receipts", Json::Arr(Vec::new())),
            ("x-fconc-untrusted", Json::Obj(Vec::new())),
        ])
    }

    /// One JSON object, suitable for machine stdout.
    #[must_use]
    pub fn encode(&self) -> String {
        self.to_json().encode()
    }
}

fn contextual_next_actions(envelope: &Envelope) -> Json {
    if let Some(code) = envelope.refusal {
        return Json::Arr(vec![Json::obj(vec![
            ("verb", Json::str("refusal explain")),
            ("argv", Json::Arr(vec![Json::Str(code.to_string())])),
            ("why", Json::str("Inspect the registered refusal semantics, exit class, and remediation guidance.")),
            ("unlocks", Json::Arr(Vec::new())),
        ])]);
    }
    let registered = crate::verbs::lookup(&envelope.verb);
    // Whoever mistyped a command needs its help, which has the options, examples and usual mistakes.
    let own = registered.filter(|verb| envelope.exit == 2 && *verb != Verb::RobotDocs).map(|verb| verb.spec().name);
    let help: Vec<&str> = own.map_or_else(|| envelope.help.clone(), |name| name.split_whitespace().collect());
    if !help.is_empty() {
        return Json::Arr(vec![Json::obj(vec![
            ("verb", Json::str(Verb::RobotDocs.spec().name)),
            ("argv", Json::Arr(help.iter().map(|word| Json::str(word)).collect())),
            ("why", Json::str("Read what it takes, with examples and usual mistakes.")),
            ("unlocks", Json::Arr(Vec::new())),
        ])]);
    }
    if let Some(registered) = registered {
        let next = registered.spec().next_action;
        let parts: Vec<&str> = next.split_whitespace().collect();
        if let Some((first, rest)) = parts.split_first() {
            return Json::Arr(vec![Json::obj(vec![
                ("verb", Json::str(first)),
                ("argv", Json::Arr(rest.iter().map(|arg| Json::str(arg)).collect())),
                ("why", Json::str("Follow the verb's registered next discovery step.")),
                ("unlocks", Json::Arr(Vec::new())),
            ])]);
        }
    }
    Json::Arr(vec![Json::obj(vec![
        ("verb", Json::str("robot-docs")),
        ("argv", Json::Arr(vec![Json::str("guide")])),
        ("why", Json::str("Inspect the implemented commands, exact units, and toy scope.")),
        ("unlocks", Json::Arr(Vec::new())),
    ])])
}

/// Fixture inputs have declared assumptions, synthetic origin and no admitted risk wrapper. Use the
/// canonical floor even here, so a refusal or future state change cannot drift from the core rules.
/// These calculators do not persist Claim bodies; do not invent ClaimId/state pairs in FMT-ENV-1.
fn calculator_summary(refusal_fired: bool) -> EpistemicSummary {
    descriptive_summary(
        EvidenceClassKind::Assumed,
        EvidenceOrigin::Synthetic,
        KnowledgeState::Estimated,
        ConcreteTime::EPOCH,
        refusal_fired,
    )
}

fn descriptive_summary(
    class: EvidenceClassKind,
    origin: EvidenceOrigin,
    state: KnowledgeState,
    as_of: ConcreteTime,
    refusal_fired: bool,
) -> EpistemicSummary {
    let evidence = Evidence::leaf(class, origin, as_of, None);
    let assessment = AssessedEvidence::new(&evidence, state, CalibrationStatus::NotAssessed, None);
    EpistemicSummary::evaluate(
        &[assessment],
        SummaryContext {
            mode: ExecutionMode::Sim,
            use_kind: SummaryUse::Descriptive,
            refusal_fired,
            risk_present: false,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::{ForecastLanes, JsonDocument};

    const BUILD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const ARGV: &[u8] = b"same verb and input path";

    fn scenario(source: &[u8], result: &str) -> JsonDocument {
        JsonDocument(Json::obj(vec![
            ("input_digest", Json::Str(hash_bytes(source).to_hex())),
            ("result", Json::str(result)),
        ]))
    }

    fn anchored_hash(input: &[u8], domain: &[u8], data: &Json) -> String {
        hash_bytes(&[input, domain, data.encode().as_bytes()].concat()).to_hex()
    }

    #[test]
    fn supplied_file_outputs_bind_changed_bytes_and_results_at_the_same_path() {
        let variants: [fn(JsonDocument) -> VerbOutput; 28] = [
            VerbOutput::GymDay,
            VerbOutput::MillBill,
            VerbOutput::MillHours,
            VerbOutput::EconReplay,
            VerbOutput::LedgerAudit,
            VerbOutput::ForecastReplay,
            VerbOutput::ForecastCalibration,
            VerbOutput::SourcesAudit,
            VerbOutput::QualityInvestigate,
            VerbOutput::QualityApprovals,
            VerbOutput::KilnAsh,
            VerbOutput::KilnCarbon,
            VerbOutput::RegJurisdiction,
            VerbOutput::KilnLine,
            VerbOutput::KilnStock,
            VerbOutput::KilnYear,
            VerbOutput::SourcesAvailability,
            VerbOutput::EnvelopeVerify,
            VerbOutput::TimeProject,
            VerbOutput::DispatchReservations,
            VerbOutput::MarketReserve,
            VerbOutput::YieldAudit,
            VerbOutput::YieldCauses,
            VerbOutput::DispatchPlan,
            VerbOutput::RawmixSolve,
            VerbOutput::MaturityApplicability,
            VerbOutput::RawmixCheck,
            VerbOutput::RawmixClinker,
        ];
        for wrap in variants {
            let original = Envelope::success(wrap(scenario(b"{}", "same calculation")), BUILD, ARGV);
            let repeat = Envelope::success(wrap(scenario(b"{}", "same calculation")), BUILD, ARGV);
            // Whitespace changes the file's bytes but not its parsed scenario or computed result.
            let recaptured = Envelope::success(wrap(scenario(b"{ }\n", "same calculation")), BUILD, ARGV);
            let recomputed = Envelope::success(wrap(scenario(b"{}", "changed calculation")), BUILD, ARGV);
            assert_eq!(original.input_hash, repeat.input_hash, "{}", original.verb);
            assert_ne!(original.input_hash, recaptured.input_hash, "{} omitted source bytes", original.verb);
            assert_ne!(original.input_hash, recomputed.input_hash, "{} omitted result", original.verb);
            assert_eq!(
                original.input_hash,
                anchored_hash(ARGV, b"\0fconc-scenario-replay-v1\0", &original.data),
                "{} must retain the existing scenario domain",
                original.verb
            );
        }
    }

    #[test]
    fn a_digest_marker_binds_a_result_without_enumerating_its_verb() {
        // This variant has no special scenario branch. New verbs with the same field
        // must be covered by the output contract without edits to the envelope formatter.
        let first = Envelope::success(VerbOutput::LoadCheck(scenario(b"first input", "result")), BUILD, ARGV);
        let second = Envelope::success(VerbOutput::LoadCheck(scenario(b"second input", "result")), BUILD, ARGV);
        assert_ne!(first.input_hash, second.input_hash);
        assert_eq!(first.input_hash, anchored_hash(ARGV, b"\0fconc-scenario-replay-v1\0", &first.data));
    }

    #[test]
    fn a_second_input_file_and_nested_certificate_are_bound() {
        let output = |recipe: &[u8], multiplier: &str| {
            VerbOutput::RawmixCheck(JsonDocument(Json::obj(vec![
                ("input_digest", Json::Str(hash_bytes(b"fixed scenario").to_hex())),
                ("recipe_digest", Json::Str(hash_bytes(recipe).to_hex())),
                ("certificate", Json::obj(vec![("dual", Json::Arr(vec![Json::str(multiplier)]))])),
            ])))
        };
        let first = Envelope::success(output(b"first recipe", "3"), BUILD, ARGV);
        let recipe = Envelope::success(output(b"second recipe", "3"), BUILD, ARGV);
        let certificate = Envelope::success(output(b"first recipe", "4"), BUILD, ARGV);
        assert_ne!(first.input_hash, recipe.input_hash);
        assert_ne!(first.input_hash, certificate.input_hash);
    }

    #[test]
    fn degraded_scenarios_bind_the_final_emitted_reason_and_replace_stale_reasons() {
        let output = || VerbOutput::RawmixSolve(scenario(b"scenario", "feasible incumbent"));
        let complete = Envelope::success(output(), BUILD, ARGV);
        let first = Envelope::degraded(output(), BUILD, ARGV, "pivot budget exhausted");
        let repeat = Envelope::degraded(output(), BUILD, ARGV, "pivot budget exhausted");
        let changed = Envelope::degraded(output(), BUILD, ARGV, "different stopping reason");
        assert_ne!(first.input_hash, complete.input_hash);
        assert_eq!(first.input_hash, repeat.input_hash);
        assert_ne!(first.input_hash, changed.input_hash);
        assert_eq!(first.input_hash, anchored_hash(ARGV, b"\0fconc-scenario-replay-v1\0", &first.data));

        let mut stale = scenario(b"scenario", "feasible incumbent").0;
        let Json::Obj(fields) = &mut stale else { unreachable!() };
        fields.push(("degraded_reason".to_owned(), Json::str("stale reason")));
        let replaced =
            Envelope::degraded(VerbOutput::RawmixSolve(JsonDocument(stale)), BUILD, ARGV, "pivot budget exhausted");
        assert_eq!(replaced.input_hash, first.input_hash);
        assert_eq!(replaced.data, first.data);
        let wire = replaced.to_json();
        assert_eq!(wire.get("status"), Some(&Json::str("degraded")));
        assert_eq!(wire.get("exit"), Some(&Json::Int(4)));
        assert_eq!(wire.get("effect_state").unwrap().get("state"), Some(&Json::str("none")));
        assert_eq!(wire.get("epistemic").unwrap().get("decision_grade"), Some(&Json::Bool(false)));
    }

    #[test]
    fn existing_inventory_and_ledger_domains_keep_precedence() {
        let inventory = Envelope::success(VerbOutput::ForecastLanes(ForecastLanes), BUILD, ARGV);
        assert_eq!(inventory.input_hash, anchored_hash(ARGV, b"\0fconc-compiled-lanes-v1\0", &inventory.data));
        let diagnostics: [fn(JsonDocument) -> VerbOutput; 10] = [
            VerbOutput::LedgerVerify,
            VerbOutput::LedgerRestoreVerify,
            VerbOutput::LedgerAnchor,
            VerbOutput::LedgerRecover,
            VerbOutput::LedgerRecoverApply,
            VerbOutput::LedgerBackup,
            VerbOutput::LedgerRestore,
            VerbOutput::ForecastImportPreledger,
            VerbOutput::ForecastRegister,
            VerbOutput::ForecastResults,
        ];
        for wrap in diagnostics {
            // A future ledger diagnostic may expose a digest too; its established domain wins.
            let result = Envelope::success(wrap(scenario(b"stored snapshot", "checkpoint")), BUILD, ARGV);
            assert_eq!(result.input_hash, anchored_hash(ARGV, b"\0fconc-ledger-diagnostic-v1\0", &result.data));
            let degraded =
                Envelope::degraded(wrap(scenario(b"stored snapshot", "checkpoint")), BUILD, ARGV, "incomplete");
            assert_eq!(degraded.input_hash, anchored_hash(ARGV, b"\0fconc-ledger-diagnostic-v1\0", &degraded.data));
            assert_ne!(degraded.input_hash, result.input_hash);
        }
    }

    #[test]
    fn pure_invocations_keep_their_existing_hash_scheme() {
        let output = || VerbOutput::LoadCheck(JsonDocument(Json::obj(vec![("remaining_us", Json::str("1"))])));
        let first = Envelope::success(output(), BUILD, ARGV);
        let second = Envelope::success(output(), BUILD, b"different explicit arguments");
        assert_eq!(first.input_hash, hash_bytes(ARGV).to_hex());
        assert_ne!(first.input_hash, second.input_hash);
    }
}
