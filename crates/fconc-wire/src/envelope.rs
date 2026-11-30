//! The read-only M0 subset of FMT-ENV-1. Status, exits and limits are computed here.

use crate::{Json, output, verbs::VerbOutput};
use fconc_core::blake3::hash_bytes;
use fconc_core::noclaim::NoClaimFlags;
use fconc_core::refusal::{EffectState, RefusalCode};

/// An immutable response with no effect and no authority-bearing receipt.
#[derive(Clone, Debug)]
pub struct Envelope {
    verb: String,
    data: Json,
    exit: u8,
    refusal: Option<RefusalCode>,
    what: Option<String>,
    build: String,
    input_hash: String,
}

impl Envelope {
    /// A successful calculation or discovery result for a registered verb.
    #[must_use]
    pub fn success(output: VerbOutput, build: &str, input: &[u8]) -> Self {
        Self {
            verb: output.verb().spec().name.to_owned(),
            data: output.to_json(),
            exit: 0,
            refusal: None,
            what: None,
            build: build.to_owned(),
            input_hash: hash_bytes(input).to_hex(),
        }
    }

    /// A useful but incomplete diagnostic. Partial output is distinct from an unknown effect.
    #[must_use]
    pub fn degraded(output: VerbOutput, build: &str, input: &[u8], reason: &str) -> Self {
        let mut result = Self::success(output, build, input);
        result.exit = 4;
        result.what = Some(reason.to_owned());
        if let Json::Obj(fields) = &mut result.data {
            fields.retain(|(name, _)| name != "degraded_reason");
            fields.push(("degraded_reason".to_owned(), Json::str(reason)));
        }
        result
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
            what: Some(what.to_owned()),
            build: build.to_owned(),
            input_hash: hash_bytes(input).to_hex(),
        }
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
        let mut reasons = Vec::new();
        if self.refusal.is_some() {
            reasons.push(Json::str("refusal_fired"));
        }
        reasons.extend(
            ["unmodeled_risk_missing", "class_below_modelled_calibrated", "synthetic_origin", "world_not_real"]
                .map(Json::str),
        );
        let refusal = self.refusal.map_or(Json::Null, |code| {
            let mut fields = output::refusal_fields(code);
            fields.extend(vec![
                ("retryable", Json::Bool(false)),
                ("what", Json::str(self.what.as_deref().unwrap_or(code.name()))),
                ("where", Json::Null),
                ("why", Json::Str(format!("registries/refusals.toml#{}", code))),
                ("requires_input", Json::Arr(Vec::new())),
                ("fix_hint", Json::str(code.fix_hint().or(code.fix_cmd()).unwrap_or("fconc robot-docs guide"))),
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
                            ("now", Json::str("0")),
                            ("mode", Json::str("paced")),
                            ("charged_us", Json::str("0")),
                            (
                                "charge_rule",
                                Json::str("registries/action_classes.toml#read_calculator.charged_latency"),
                            ),
                        ]),
                    ),
                ]),
            ),
            (
                "anchor",
                Json::obj(vec![
                    ("as_of", Json::str("0")),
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
                    ("decision_grade", Json::Bool(false)),
                    ("weakest_class", Json::str("Assumed")),
                    ("origins", Json::Arr(vec![Json::str("Synthetic")])),
                    ("validity_ok", Json::Bool(true)),
                    ("states", Json::Arr(Vec::new())),
                    ("uu", Json::Null),
                    ("calibration", Json::obj(vec![("kind", Json::str("NotAssessed"))])),
                    ("families", Json::Arr(Vec::new())),
                    ("absence", Json::Arr(Vec::new())),
                    ("determinations", Json::Arr(Vec::new())),
                    ("non_decision_reasons", Json::Arr(reasons)),
                    ("no_claim", NoClaimFlags.to_json()),
                ]),
            ),
            ("effect_state", Json::obj(vec![("occurrence", Json::Null), ("state", Json::str("none"))])),
            ("refusal", refusal),
            (
                "next_actions",
                Json::Arr(vec![Json::obj(vec![
                    ("verb", Json::str("robot-docs")),
                    ("argv", Json::Arr(vec![Json::str("guide")])),
                    ("why", Json::str("Inspect the implemented commands, exact units, and toy scope.")),
                    ("unlocks", Json::Arr(Vec::new())),
                ])]),
            ),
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
