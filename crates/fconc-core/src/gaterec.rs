//! `fconc-core::gaterec`: the gate record (FMT-GATEREC-1; plan §36.2 rule 10; IR-29).
//!
//! Every gate run writes a **run log** and a **gate record**.
//!
//! - The run log is JSON lines, one [`RunLogEvent`] per step, each line canonical and numbered by `seq`. It opens
//!   with `start` (gate, leg, command line, [`ToolchainPin`]), carries `input`, `seed`, `step` and `arith` events,
//!   and closes with exactly one `verdict`.
//! - The gate record is one canonical JSON object derived from the log alone: gate and leg, the [`GateVerdict`],
//!   the command line, input digests with capture times, seeds, the toolchain pin, the arithmetic, and the BLAKE3
//!   digest, length and event count of the run log.
//!
//! The record is never assembled separately: [`GateRun::finish`] writes the log and then derives the record with
//! [`GateRecord::from_run_log`], the same function a checker uses. [`verify`] recomputes a record from its log and
//! compares bytes, so an edited record or an edited log fails (FX-GATEREC-01). This is how §0.5's condition 4 is
//! checked.
//!
//! Persisted bytes carry no wall-clock time (INV-LEDGER-4): capture times are data about inputs, supplied by the
//! caller. The same gate run therefore writes the same bytes every time.

pub mod harness;
pub mod json;

use crate::blake3::{ContentHash, hash_bytes};
use crate::det::{ToolchainChannel, ToolchainPin};
use core::fmt;
use json::{Json, JsonError};

/// The format id written into every record.
pub const FORMAT: &str = "FMT-GATEREC-1";
/// The format version. A change to the bytes is a new version.
pub const FORMAT_VERSION: i128 = 1;

/// How a gate run ended (plan §36.2 rule 10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GateVerdict {
    /// The pass rule held.
    Pass,
    /// The pass rule failed. A `Fail` is terminal only through the kill that reads it (rule 8).
    Fail,
    /// Too little evidence to decide, under the registered design that allows it (FMT-POWER-1).
    InsufficientEvidence {
        /// The registered design, such as a FMT-POWER-1 row id.
        design: String,
    },
    /// The gate did not run, for a stated reason (a data-conditional gate whose data has not arrived).
    NotRun {
        /// Why it did not run.
        reason: String,
    },
}

impl GateVerdict {
    /// The variant name, as written on the wire.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Pass => "Pass",
            Self::Fail => "Fail",
            Self::InsufficientEvidence { .. } => "InsufficientEvidence",
            Self::NotRun { .. } => "NotRun",
        }
    }

    fn to_json(&self) -> Json {
        match self {
            Self::Pass | Self::Fail => Json::obj(vec![("kind", Json::str(self.kind()))]),
            Self::InsufficientEvidence { design } => {
                Json::obj(vec![("kind", Json::str(self.kind())), ("design", Json::str(design))])
            }
            Self::NotRun { reason } => Json::obj(vec![("kind", Json::str(self.kind())), ("reason", Json::str(reason))]),
        }
    }

    fn from_json(v: &Json, at: Loc) -> Result<Self, GateRecError> {
        let kind = field_str(v, "kind", at)?;
        let verdict = match kind.as_str() {
            "Pass" => Self::Pass,
            "Fail" => Self::Fail,
            "InsufficientEvidence" => {
                Self::InsufficientEvidence { design: nonempty(field_str(v, "design", at)?, "design", at)? }
            }
            "NotRun" => Self::NotRun { reason: nonempty(field_str(v, "reason", at)?, "reason", at)? },
            _ => return Err(GateRecError::Invalid { at, what: format!("unknown verdict kind {kind:?}") }),
        };
        Ok(verdict)
    }
}

/// One input the gate read: its name, the BLAKE3 digest of its bytes, and when it was captured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputDigest {
    /// The input's name within the gate, such as `matdb/seed-v1/cement.toml`.
    pub name: String,
    /// BLAKE3 of the input's bytes.
    pub blake3: ContentHash,
    /// When the input was captured, in microseconds since the Unix epoch (UTC). Data about the input, not the run.
    pub captured_unix_us: i64,
}

/// One seed the gate used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seed {
    /// The seed's name, such as `world` or `bootstrap`.
    pub name: String,
    /// Its value.
    pub value: u64,
}

/// One line of the gate's arithmetic: the computation behind the verdict, as text (rule 10: "with its arithmetic").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arithmetic {
    /// What is computed, such as `n_per_arm`.
    pub name: String,
    /// The computation and its result, such as `(1.95996 + 0.84162)^2 / 0.09 = 87.2 -> 88`.
    pub text: String,
}

/// One event of a run log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunLogEvent {
    /// The first event: which gate and leg ran, how, and with which compiler.
    Start {
        /// Gate id, such as `GATE-LEDGER-01`.
        gate: String,
        /// The leg or milestone, such as `M0`.
        leg: String,
        /// The command line, one argument per element.
        command: Vec<String>,
        /// The compiler that built the gate.
        toolchain: ToolchainPin,
    },
    /// An input was read.
    Input(InputDigest),
    /// A seed was drawn or fixed.
    Seed(Seed),
    /// A step ran (log only; bound into the record through the log digest).
    Step {
        /// The step's name.
        name: String,
        /// What it did or found.
        detail: String,
    },
    /// A line of arithmetic.
    Arith(Arithmetic),
    /// The last event.
    Verdict(GateVerdict),
}

impl RunLogEvent {
    fn tag(&self) -> &'static str {
        match self {
            Self::Start { .. } => "start",
            Self::Input(_) => "input",
            Self::Seed(_) => "seed",
            Self::Step { .. } => "step",
            Self::Arith(_) => "arith",
            Self::Verdict(_) => "verdict",
        }
    }

    /// The canonical line for this event at position `seq`, without the newline.
    #[must_use]
    pub fn to_line(&self, seq: u64) -> String {
        let mut pairs = vec![("seq", Json::Int(i128::from(seq))), ("ev", Json::str(self.tag()))];
        match self {
            Self::Start { gate, leg, command, toolchain } => {
                pairs.push(("gate", Json::str(gate)));
                pairs.push(("leg", Json::str(leg)));
                pairs.push(("command", Json::Arr(command.iter().map(|a| Json::str(a)).collect())));
                pairs.push(("toolchain", toolchain_json(toolchain)));
            }
            Self::Input(d) => {
                pairs.push(("name", Json::str(&d.name)));
                pairs.push(("blake3", Json::str(&d.blake3.to_hex())));
                pairs.push(("captured_unix_us", Json::Int(i128::from(d.captured_unix_us))));
            }
            Self::Seed(s) => {
                pairs.push(("name", Json::str(&s.name)));
                pairs.push(("value", Json::Int(i128::from(s.value))));
            }
            Self::Step { name, detail } => {
                pairs.push(("name", Json::str(name)));
                pairs.push(("detail", Json::str(detail)));
            }
            Self::Arith(a) => {
                pairs.push(("name", Json::str(&a.name)));
                pairs.push(("text", Json::str(&a.text)));
            }
            Self::Verdict(v) => pairs.push(("verdict", v.to_json())),
        }
        Json::obj(pairs).encode()
    }

    fn from_json(v: &Json, at: Loc) -> Result<(u64, Self), GateRecError> {
        let seq = field_u64(v, "seq", at)?;
        let ev = field_str(v, "ev", at)?;
        let (event, keys): (Self, &[&str]) = match ev.as_str() {
            "start" => (
                Self::Start {
                    gate: gate_id(field_str(v, "gate", at)?, at)?,
                    leg: nonempty(field_str(v, "leg", at)?, "leg", at)?,
                    command: command(v, at)?,
                    toolchain: toolchain_from(field(v, "toolchain", at)?, at)?,
                },
                &["seq", "ev", "gate", "leg", "command", "toolchain"],
            ),
            "input" => (
                Self::Input(InputDigest {
                    name: nonempty(field_str(v, "name", at)?, "name", at)?,
                    blake3: digest(field_str(v, "blake3", at)?, at)?,
                    captured_unix_us: field_i64(v, "captured_unix_us", at)?,
                }),
                &["seq", "ev", "name", "blake3", "captured_unix_us"],
            ),
            "seed" => (
                Self::Seed(Seed {
                    name: nonempty(field_str(v, "name", at)?, "name", at)?,
                    value: field_u64(v, "value", at)?,
                }),
                &["seq", "ev", "name", "value"],
            ),
            "step" => (
                Self::Step {
                    name: nonempty(field_str(v, "name", at)?, "name", at)?,
                    detail: field_str(v, "detail", at)?,
                },
                &["seq", "ev", "name", "detail"],
            ),
            "arith" => (
                Self::Arith(Arithmetic {
                    name: nonempty(field_str(v, "name", at)?, "name", at)?,
                    text: nonempty(field_str(v, "text", at)?, "text", at)?,
                }),
                &["seq", "ev", "name", "text"],
            ),
            "verdict" => {
                (Self::Verdict(GateVerdict::from_json(field(v, "verdict", at)?, at)?), &["seq", "ev", "verdict"])
            }
            other => return Err(GateRecError::Invalid { at, what: format!("unknown event {other:?}") }),
        };
        if v.keys() != keys {
            return Err(GateRecError::Invalid { at, what: format!("fields {:?}, expected {keys:?}", v.keys()) });
        }
        Ok((seq, event))
    }
}

/// Where in a file a problem is: a run-log line (1-based) or the record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loc {
    /// Line `n` of the run log.
    LogLine(usize),
    /// The run log as a whole.
    Log,
    /// The gate record.
    Record,
}

impl fmt::Display for Loc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LogLine(n) => write!(f, "run log line {n}"),
            Self::Log => f.write_str("run log"),
            Self::Record => f.write_str("gate record"),
        }
    }
}

/// Why a run log or gate record was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GateRecError {
    /// Not valid UTF-8.
    NotUtf8 {
        /// Which file.
        at: Loc,
    },
    /// Not JSON of the supported subset.
    Json {
        /// Which line or file.
        at: Loc,
        /// The parser's complaint.
        err: JsonError,
    },
    /// Valid JSON, but not the one canonical spelling.
    NonCanonical {
        /// Which line or file.
        at: Loc,
    },
    /// Valid canonical JSON that breaks a rule of the format.
    Invalid {
        /// Which line or file.
        at: Loc,
        /// The rule broken.
        what: String,
    },
    /// The record's run-log digest is not the digest of the log supplied.
    LogDigestMismatch {
        /// Digest the record claims.
        claimed: String,
        /// Digest of the log bytes.
        actual: String,
    },
    /// The record is not byte-identical to the record recomputed from the log.
    RecordMismatch {
        /// First differing byte offset.
        offset: usize,
    },
}

impl fmt::Display for GateRecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotUtf8 { at } => write!(f, "{at}: not UTF-8"),
            Self::Json { at, err } => write!(f, "{at}: {err}"),
            Self::NonCanonical { at } => write!(f, "{at}: not the canonical encoding"),
            Self::Invalid { at, what } => write!(f, "{at}: {what}"),
            Self::LogDigestMismatch { claimed, actual } => {
                write!(f, "the record names run log {claimed}, but the log supplied hashes to {actual}")
            }
            Self::RecordMismatch { offset } => {
                write!(f, "the record differs from the one recomputed from its run log, first at byte {offset}")
            }
        }
    }
}

impl std::error::Error for GateRecError {}

/// The run log's identity inside a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunLogRef {
    /// BLAKE3 of the log's bytes.
    pub blake3: ContentHash,
    /// Length in bytes.
    pub bytes: u64,
    /// Number of events (lines).
    pub events: u64,
}

/// A gate record (FMT-GATEREC-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateRecord {
    /// Gate id.
    pub gate: String,
    /// Leg or milestone.
    pub leg: String,
    /// The verdict.
    pub verdict: GateVerdict,
    /// The command line.
    pub command: Vec<String>,
    /// Inputs, in the order read.
    pub inputs: Vec<InputDigest>,
    /// Seeds, in the order used.
    pub seeds: Vec<Seed>,
    /// The compiler.
    pub toolchain: ToolchainPin,
    /// The arithmetic, in order.
    pub arithmetic: Vec<Arithmetic>,
    /// The run log this record was derived from.
    pub run_log: RunLogRef,
}

impl GateRecord {
    /// Derives the record from a run log alone.
    ///
    /// # Errors
    /// The first rule the log breaks, with its line: bad UTF-8, a missing final newline, an empty line, JSON
    /// outside the subset, a non-canonical line, an out-of-order `seq`, a first event other than `start`, a second
    /// `start`, a repeated input, seed or arithmetic name, an event after the verdict, or no verdict.
    pub fn from_run_log(log: &[u8]) -> Result<Self, GateRecError> {
        let text = core::str::from_utf8(log).map_err(|_| GateRecError::NotUtf8 { at: Loc::Log })?;
        if text.is_empty() {
            return Err(invalid(Loc::Log, "empty run log: no start event"));
        }
        if !text.ends_with('\n') {
            return Err(invalid(Loc::Log, "the last line has no newline"));
        }
        let mut head: Option<(String, String, Vec<String>, ToolchainPin)> = None;
        let (mut inputs, mut seeds, mut arithmetic) =
            (Vec::<InputDigest>::new(), Vec::<Seed>::new(), Vec::<Arithmetic>::new());
        let mut verdict: Option<GateVerdict> = None;
        let mut events = 0u64;
        for (idx, line) in text[..text.len() - 1].split('\n').enumerate() {
            let at = Loc::LogLine(idx + 1);
            if line.is_empty() {
                return Err(invalid(at, "empty line"));
            }
            let v = Json::parse(line).map_err(|err| GateRecError::Json { at, err })?;
            if v.encode() != line {
                return Err(GateRecError::NonCanonical { at });
            }
            let (seq, ev) = RunLogEvent::from_json(&v, at)?;
            if seq != events {
                return Err(invalid(at, &format!("seq {seq}, expected {events}")));
            }
            events += 1;
            if verdict.is_some() {
                return Err(invalid(at, "event after the verdict"));
            }
            match ev {
                RunLogEvent::Start { gate, leg, command, toolchain } => {
                    if head.is_some() {
                        return Err(invalid(at, "second start event"));
                    }
                    head = Some((gate, leg, command, toolchain));
                }
                _ if head.is_none() => return Err(invalid(at, "the first event must be start")),
                RunLogEvent::Input(d) => {
                    if inputs.iter().any(|e| e.name == d.name) {
                        return Err(invalid(at, &format!("input {:?} read twice", d.name)));
                    }
                    inputs.push(d);
                }
                RunLogEvent::Seed(s) => {
                    if seeds.iter().any(|e| e.name == s.name) {
                        return Err(invalid(at, &format!("seed {:?} given twice", s.name)));
                    }
                    seeds.push(s);
                }
                RunLogEvent::Step { .. } => {}
                RunLogEvent::Arith(a) => {
                    if arithmetic.iter().any(|e| e.name == a.name) {
                        return Err(invalid(at, &format!("arithmetic {:?} given twice", a.name)));
                    }
                    arithmetic.push(a);
                }
                RunLogEvent::Verdict(v) => verdict = Some(v),
            }
        }
        let (gate, leg, command, toolchain) = head.ok_or_else(|| invalid(Loc::Log, "no start event"))?;
        let verdict = verdict.ok_or_else(|| invalid(Loc::Log, "no verdict: the run did not finish"))?;
        Ok(Self {
            gate,
            leg,
            verdict,
            command,
            inputs,
            seeds,
            toolchain,
            arithmetic,
            run_log: RunLogRef { blake3: hash_bytes(log), bytes: log.len() as u64, events },
        })
    }

    /// The record's canonical bytes: one JSON object and a newline.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let v = Json::obj(vec![
            ("format", Json::str(FORMAT)),
            ("version", Json::Int(FORMAT_VERSION)),
            ("gate", Json::str(&self.gate)),
            ("leg", Json::str(&self.leg)),
            ("verdict", self.verdict.to_json()),
            ("command", Json::Arr(self.command.iter().map(|a| Json::str(a)).collect())),
            (
                "inputs",
                Json::Arr(
                    self.inputs
                        .iter()
                        .map(|d| {
                            Json::obj(vec![
                                ("name", Json::str(&d.name)),
                                ("blake3", Json::str(&d.blake3.to_hex())),
                                ("captured_unix_us", Json::Int(i128::from(d.captured_unix_us))),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "seeds",
                Json::Arr(
                    self.seeds
                        .iter()
                        .map(|s| {
                            Json::obj(vec![("name", Json::str(&s.name)), ("value", Json::Int(i128::from(s.value)))])
                        })
                        .collect(),
                ),
            ),
            ("toolchain", toolchain_json(&self.toolchain)),
            (
                "arithmetic",
                Json::Arr(
                    self.arithmetic
                        .iter()
                        .map(|a| Json::obj(vec![("name", Json::str(&a.name)), ("text", Json::str(&a.text))]))
                        .collect(),
                ),
            ),
            (
                "run_log",
                Json::obj(vec![
                    ("blake3", Json::str(&self.run_log.blake3.to_hex())),
                    ("bytes", Json::Int(i128::from(self.run_log.bytes))),
                    ("events", Json::Int(i128::from(self.run_log.events))),
                ]),
            ),
        ]);
        let mut out = v.encode().into_bytes();
        out.push(b'\n');
        out
    }

    /// The run-log digest a record's bytes claim, read without trusting the rest of the record.
    ///
    /// # Errors
    /// When the bytes are not a canonical record.
    pub fn claimed_log_digest(record: &[u8]) -> Result<ContentHash, GateRecError> {
        let at = Loc::Record;
        let text = core::str::from_utf8(record).map_err(|_| GateRecError::NotUtf8 { at })?;
        let body = text.strip_suffix('\n').ok_or_else(|| invalid(at, "no final newline"))?;
        let v = Json::parse(body).map_err(|err| GateRecError::Json { at, err })?;
        if v.encode() != body {
            return Err(GateRecError::NonCanonical { at });
        }
        if field_str(&v, "format", at)? != FORMAT {
            return Err(invalid(at, "not an FMT-GATEREC-1 record"));
        }
        digest(field_str(field(&v, "run_log", at)?, "blake3", at)?, at)
    }

    /// The BLAKE3 digest of the record's canonical bytes, which a summary or a kill cites.
    #[must_use]
    pub fn digest(&self) -> ContentHash {
        hash_bytes(&self.encode())
    }
}

/// Checks a record against its run log: the record must be byte-identical to the record recomputed from the log.
///
/// # Errors
/// [`GateRecError::LogDigestMismatch`] when the record names another log, [`GateRecError::RecordMismatch`] when
/// it names this log but differs anywhere else, or the log's own error when the log is malformed.
pub fn verify(record: &[u8], log: &[u8]) -> Result<GateRecord, GateRecError> {
    if let Ok(claimed) = GateRecord::claimed_log_digest(record) {
        let actual = hash_bytes(log);
        if claimed != actual {
            return Err(GateRecError::LogDigestMismatch { claimed: claimed.to_hex(), actual: actual.to_hex() });
        }
    }
    let recomputed = GateRecord::from_run_log(log)?;
    let bytes = recomputed.encode();
    if bytes != record {
        let offset = bytes.iter().zip(record).position(|(a, b)| a != b).unwrap_or(bytes.len().min(record.len()));
        return Err(GateRecError::RecordMismatch { offset });
    }
    Ok(recomputed)
}

/// Writes a run log event by event and derives the record from it when the run finishes.
#[derive(Debug)]
pub struct GateRun {
    log: String,
    seq: u64,
    gate: String,
    last_step: String,
}

impl GateRun {
    /// Opens a run log with its `start` event.
    ///
    /// # Errors
    /// A malformed gate id, an empty leg or an empty command line.
    pub fn start(gate: &str, leg: &str, command: &[String], toolchain: ToolchainPin) -> Result<Self, GateRecError> {
        let at = Loc::LogLine(1);
        gate_id(gate.to_owned(), at)?;
        nonempty(leg.to_owned(), "leg", at)?;
        if command.is_empty() || command.iter().any(String::is_empty) {
            return Err(invalid(at, "the command line is empty or has an empty argument"));
        }
        let mut run = Self { log: String::new(), seq: 0, gate: gate.to_owned(), last_step: "start".to_owned() };
        run.push(&RunLogEvent::Start {
            gate: gate.to_owned(),
            leg: leg.to_owned(),
            command: command.to_vec(),
            toolchain,
        });
        Ok(run)
    }

    fn push(&mut self, ev: &RunLogEvent) {
        self.log.push_str(&ev.to_line(self.seq));
        self.log.push('\n');
        self.seq += 1;
    }

    /// Records an input by hashing its bytes; returns the digest.
    pub fn input(&mut self, name: &str, bytes: &[u8], captured_unix_us: i64) -> ContentHash {
        let blake3 = hash_bytes(bytes);
        self.input_digest(name, blake3, captured_unix_us);
        blake3
    }

    /// Records an input whose digest is already known.
    pub fn input_digest(&mut self, name: &str, blake3: ContentHash, captured_unix_us: i64) {
        self.last_step = format!("input {name}");
        self.push(&RunLogEvent::Input(InputDigest { name: name.to_owned(), blake3, captured_unix_us }));
    }

    /// Records a seed.
    pub fn seed(&mut self, name: &str, value: u64) {
        self.last_step = format!("seed {name}");
        self.push(&RunLogEvent::Seed(Seed { name: name.to_owned(), value }));
    }

    /// Records a step.
    pub fn step(&mut self, name: &str, detail: &str) {
        self.last_step = name.to_owned();
        self.push(&RunLogEvent::Step { name: name.to_owned(), detail: detail.to_owned() });
    }

    /// Records a line of arithmetic.
    pub fn arith(&mut self, name: &str, text: &str) {
        self.last_step = format!("arith {name}");
        self.push(&RunLogEvent::Arith(Arithmetic { name: name.to_owned(), text: text.to_owned() }));
    }

    /// The gate this run is for.
    #[must_use]
    pub fn gate(&self) -> &str {
        &self.gate
    }

    /// The name of the last event written, for error messages that name the step that failed.
    #[must_use]
    pub fn last_step(&self) -> &str {
        &self.last_step
    }

    /// Writes the verdict and derives the record from the finished log.
    ///
    /// # Errors
    /// Whatever [`GateRecord::from_run_log`] refuses: a repeated name, an empty field, or an empty verdict reason.
    pub fn finish(mut self, verdict: GateVerdict) -> Result<Finished, GateRecError> {
        self.push(&RunLogEvent::Verdict(verdict));
        let log = self.log.into_bytes();
        let record = GateRecord::from_run_log(&log)?;
        let record_bytes = record.encode();
        Ok(Finished { log, record, record_bytes })
    }
}

/// A finished run: the log, the record derived from it, and the record's bytes.
#[derive(Clone, Debug)]
pub struct Finished {
    /// The run log's bytes.
    pub log: Vec<u8>,
    /// The record.
    pub record: GateRecord,
    /// The record's canonical bytes.
    pub record_bytes: Vec<u8>,
}

fn invalid(at: Loc, what: &str) -> GateRecError {
    GateRecError::Invalid { at, what: what.to_owned() }
}

fn field<'a>(v: &'a Json, key: &str, at: Loc) -> Result<&'a Json, GateRecError> {
    v.get(key).ok_or_else(|| invalid(at, &format!("missing field {key:?}")))
}

fn field_str(v: &Json, key: &str, at: Loc) -> Result<String, GateRecError> {
    match field(v, key, at)? {
        Json::Str(s) => Ok(s.clone()),
        _ => Err(invalid(at, &format!("field {key:?} must be a string"))),
    }
}

fn field_int(v: &Json, key: &str, at: Loc) -> Result<i128, GateRecError> {
    match field(v, key, at)? {
        Json::Int(i) => Ok(*i),
        _ => Err(invalid(at, &format!("field {key:?} must be an integer"))),
    }
}

fn field_u64(v: &Json, key: &str, at: Loc) -> Result<u64, GateRecError> {
    u64::try_from(field_int(v, key, at)?).map_err(|_| invalid(at, &format!("field {key:?} out of u64 range")))
}

fn field_i64(v: &Json, key: &str, at: Loc) -> Result<i64, GateRecError> {
    i64::try_from(field_int(v, key, at)?).map_err(|_| invalid(at, &format!("field {key:?} out of i64 range")))
}

fn nonempty(s: String, key: &str, at: Loc) -> Result<String, GateRecError> {
    if s.is_empty() { Err(invalid(at, &format!("field {key:?} is empty"))) } else { Ok(s) }
}

/// A gate or fixture id: `[A-Z][A-Z0-9]*` then one or more `-[A-Za-z0-9]+` segments (`GATE-LEDGER-01`, `B6-ACC-01`).
fn gate_id(s: String, at: Loc) -> Result<String, GateRecError> {
    let mut parts = s.split('-');
    let first = parts.next().unwrap_or("");
    let head_ok = first.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && first.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    let rest: Vec<&str> = parts.collect();
    let rest_ok =
        !rest.is_empty() && rest.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric()));
    if head_ok && rest_ok { Ok(s) } else { Err(invalid(at, &format!("{s:?} is not a gate id"))) }
}

fn digest(s: String, at: Loc) -> Result<ContentHash, GateRecError> {
    // Lower-case hex only, so a digest has one spelling.
    if s.len() == 64
        && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && let Some(h) = ContentHash::from_hex(&s)
    {
        return Ok(h);
    }
    Err(invalid(at, &format!("{s:?} is not a lower-case 64-digit BLAKE3 hex digest")))
}

fn command(v: &Json, at: Loc) -> Result<Vec<String>, GateRecError> {
    match field(v, "command", at)? {
        Json::Arr(items) if !items.is_empty() => items
            .iter()
            .map(|a| match a {
                Json::Str(s) if !s.is_empty() => Ok(s.clone()),
                _ => Err(invalid(at, "command arguments must be non-empty strings")),
            })
            .collect(),
        _ => Err(invalid(at, "field \"command\" must be a non-empty array")),
    }
}

fn toolchain_json(t: &ToolchainPin) -> Json {
    Json::obj(vec![
        ("channel", Json::str(t.channel.as_str())),
        ("version", Json::str(&t.version)),
        ("target", Json::str(&t.target)),
    ])
}

fn toolchain_from(v: &Json, at: Loc) -> Result<ToolchainPin, GateRecError> {
    let channel = field_str(v, "channel", at)?;
    let channel =
        ToolchainChannel::from_wire(&channel).ok_or_else(|| invalid(at, &format!("unknown channel {channel:?}")))?;
    if v.keys() != ["channel", "version", "target"] {
        return Err(invalid(at, "toolchain fields must be channel, version, target"));
    }
    Ok(ToolchainPin {
        channel,
        version: nonempty(field_str(v, "version", at)?, "version", at)?,
        target: nonempty(field_str(v, "target", at)?, "target", at)?,
    })
}

#[cfg(test)]
mod tests;
