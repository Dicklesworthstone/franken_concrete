//! The end-to-end harness every gate's e2e test writes through (BD-090).
//!
//! [`run_case`] runs one case of a gate, writes `<stem>.runlog.jsonl` and `<stem>.gaterec.json` into a directory,
//! reads both back from disk and verifies the pair. [`run_pair`] runs a gate's positive case (expected `Pass`) and
//! its negative case (a planted defect, expected `Fail`), writes both records whatever happens, and only then
//! checks the verdicts. A failure names the gate, the case and the last step written. [`Summary`] collects one
//! canonical line per case: the gate, verdict, record and log digests, command, inputs and seeds.

use super::json::Json;
use super::{GateRecError, GateRecord, GateRun, GateVerdict, verify};
use crate::blake3::{ContentHash, hash_bytes};
use crate::det::ToolchainPin;
use core::fmt;
use std::path::{Path, PathBuf};

/// What every case of one gate leg shares.
#[derive(Clone, Debug)]
pub struct GateSpec {
    /// Gate id.
    pub gate: String,
    /// Leg or milestone.
    pub leg: String,
    /// The command line that runs the gate.
    pub command: Vec<String>,
    /// The compiler.
    pub toolchain: ToolchainPin,
}

/// One case's result, after the files were written, read back and verified.
#[derive(Clone, Debug)]
pub struct CaseOutcome {
    /// The case name, such as `positive`.
    pub case: String,
    /// Where the run log was written.
    pub log_path: PathBuf,
    /// Where the record was written.
    pub record_path: PathBuf,
    /// The record, recomputed from the log read back from disk.
    pub record: GateRecord,
    /// BLAKE3 of the record's bytes.
    pub record_digest: ContentHash,
    /// The last event written before the verdict.
    pub last_step: String,
}

/// Both cases of a gate leg.
#[derive(Clone, Debug)]
pub struct PairOutcome {
    /// The positive case.
    pub positive: CaseOutcome,
    /// The negative case.
    pub negative: CaseOutcome,
}

/// Why the harness stopped.
#[derive(Debug)]
pub enum HarnessError {
    /// A file could not be written or read.
    Io {
        /// The file.
        path: PathBuf,
        /// The error.
        err: std::io::Error,
    },
    /// The gate's spec, or the record it wrote, was refused.
    Record {
        /// Gate id.
        gate: String,
        /// Case name.
        case: String,
        /// Last step written.
        step: String,
        /// The refusal.
        err: GateRecError,
    },
    /// A case ended with the wrong verdict.
    UnexpectedVerdict {
        /// Gate id.
        gate: String,
        /// Case name.
        case: String,
        /// The verdict the case must reach.
        expected: &'static str,
        /// The verdict it reached.
        got: String,
        /// Last step written before the verdict.
        step: String,
    },
    /// A case name outside `[A-Za-z0-9_-]+`.
    BadCaseName(String),
}

impl fmt::Display for HarnessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, err } => write!(f, "{}: {err}", path.display()),
            Self::Record { gate, case, step, err } => write!(f, "{gate} case {case}, after step {step:?}: {err}"),
            Self::UnexpectedVerdict { gate, case, expected, got, step } => {
                write!(f, "{gate} case {case}: expected {expected}, got {got} (last step {step:?})")
            }
            Self::BadCaseName(c) => write!(f, "case name {c:?} must match [A-Za-z0-9_-]+"),
        }
    }
}

impl std::error::Error for HarnessError {}

fn file_safe(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect()
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), HarnessError> {
    let tmp = path.with_extension("partial");
    let io = |err| HarnessError::Io { path: path.to_path_buf(), err };
    std::fs::write(&tmp, bytes).map_err(io)?;
    std::fs::rename(&tmp, path).map_err(io)
}

fn read(path: &Path) -> Result<Vec<u8>, HarnessError> {
    std::fs::read(path).map_err(|err| HarnessError::Io { path: path.to_path_buf(), err })
}

/// Runs one case and writes its run log and record into `dir`, then reads both back and verifies them.
///
/// # Errors
/// A bad case name, a refused spec or log, or an I/O error.
pub fn run_case(
    dir: &Path,
    spec: &GateSpec,
    case: &str,
    body: impl FnOnce(&mut GateRun) -> GateVerdict,
) -> Result<CaseOutcome, HarnessError> {
    if case.is_empty() || !case.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Err(HarnessError::BadCaseName(case.to_owned()));
    }
    let rec_err = |step: &str, err| HarnessError::Record {
        gate: spec.gate.clone(),
        case: case.to_owned(),
        step: step.to_owned(),
        err,
    };
    std::fs::create_dir_all(dir).map_err(|err| HarnessError::Io { path: dir.to_path_buf(), err })?;
    let mut run = GateRun::start(&spec.gate, &spec.leg, &spec.command, spec.toolchain.clone())
        .map_err(|e| rec_err("start", e))?;
    let verdict = body(&mut run);
    let last_step = run.last_step().to_owned();
    let done = run.finish(verdict).map_err(|e| rec_err(&last_step, e))?;
    let stem = format!("{}__{}__{case}", file_safe(&spec.gate), file_safe(&spec.leg));
    let log_path = dir.join(format!("{stem}.runlog.jsonl"));
    let record_path = dir.join(format!("{stem}.gaterec.json"));
    write_atomic(&log_path, &done.log)?;
    write_atomic(&record_path, &done.record_bytes)?;
    let (log, rec) = (read(&log_path)?, read(&record_path)?);
    let record = verify(&rec, &log).map_err(|e| rec_err(&last_step, e))?;
    Ok(CaseOutcome { case: case.to_owned(), log_path, record_path, record_digest: hash_bytes(&rec), record, last_step })
}

/// Runs a gate's positive case (must `Pass`) and negative case (a planted defect; must `Fail`). Both records are
/// written before either verdict is checked.
///
/// # Errors
/// Any [`run_case`] error, or [`HarnessError::UnexpectedVerdict`] naming the gate, case and last step.
pub fn run_pair(
    dir: &Path,
    spec: &GateSpec,
    positive: impl FnOnce(&mut GateRun) -> GateVerdict,
    negative: impl FnOnce(&mut GateRun) -> GateVerdict,
) -> Result<PairOutcome, HarnessError> {
    let positive = run_case(dir, spec, "positive", positive)?;
    let negative = run_case(dir, spec, "negative", negative)?;
    for (o, expected) in [(&positive, GateVerdict::Pass), (&negative, GateVerdict::Fail)] {
        if o.record.verdict != expected {
            return Err(HarnessError::UnexpectedVerdict {
                gate: spec.gate.clone(),
                case: o.case.clone(),
                expected: expected.kind(),
                got: o.record.verdict.kind().to_owned(),
                step: o.last_step.clone(),
            });
        }
    }
    Ok(PairOutcome { positive, negative })
}

/// A summary log: one canonical JSON line per case.
#[derive(Clone, Debug, Default)]
pub struct Summary {
    lines: String,
}

impl Summary {
    /// An empty summary.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds one case.
    pub fn add(&mut self, o: &CaseOutcome) {
        let r = &o.record;
        let line = Json::obj(vec![
            ("gate", Json::str(&r.gate)),
            ("leg", Json::str(&r.leg)),
            ("case", Json::str(&o.case)),
            ("verdict", Json::str(r.verdict.kind())),
            ("record_blake3", Json::str(&o.record_digest.to_hex())),
            ("run_log_blake3", Json::str(&r.run_log.blake3.to_hex())),
            ("command", Json::Arr(r.command.iter().map(|a| Json::str(a)).collect())),
            (
                "inputs",
                Json::Arr(
                    r.inputs
                        .iter()
                        .map(|d| {
                            Json::obj(vec![("name", Json::str(&d.name)), ("blake3", Json::str(&d.blake3.to_hex()))])
                        })
                        .collect(),
                ),
            ),
            (
                "seeds",
                Json::Arr(
                    r.seeds
                        .iter()
                        .map(|s| {
                            Json::obj(vec![("name", Json::str(&s.name)), ("value", Json::Int(i128::from(s.value)))])
                        })
                        .collect(),
                ),
            ),
            ("last_step", Json::str(&o.last_step)),
        ]);
        self.lines.push_str(&line.encode());
        self.lines.push('\n');
    }

    /// The summary's bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.lines.as_bytes()
    }

    /// Writes the summary.
    ///
    /// # Errors
    /// An I/O error.
    pub fn write(&self, path: &Path) -> Result<(), HarnessError> {
        write_atomic(path, self.lines.as_bytes())
    }
}
