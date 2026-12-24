//! FMT-CERT-1: what an answer needs so that anybody can work it out again (plan §12.4; ADR-LEDGER-04, INV-LEDGER-3 and
//! -5; GATE-LEDGER-01).
//!
//! A certificate holds the command, the digest of every file that it read, the rules its arithmetic follows, and the
//! digest of the answer. It proves nothing by itself, since anyone can write one. A replay is what counts: it gives the
//! same bytes, or it refuses 221.
//!
//! `reference/certificate.py` reads and checks certificates a second time, without this code.

use crate::cas::{Cas, CasRef};
use fconc_core::blake3::ContentHash;
use fconc_core::det::{ToolchainChannel, ToolchainPin};
use fconc_core::gaterec::json::Json;
use fconc_core::numprof::{DeterminismClass, NumericProfile, verify_certificate_profile};
use fconc_core::refusal::RefusalCode;
use fconc_core::units::exact::Rational;

/// The name of the format, which every certificate carries.
pub const FORMAT: &str = "FMT-CERT-1";
const LIMITATION: &str = "A certificate says how an answer was worked out, not that its inputs are true or that anybody approved it. Nobody has signed it, and it names no time.";

/// Why a certificate or a replay is refused. Without a code, the text is no certificate at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertificateError {
    /// The registered refusal: 220, 221, 222 or 241.
    pub code: Option<RefusalCode>,
    /// What is wrong.
    pub why: String,
}

impl CertificateError {
    fn refused(code: RefusalCode, why: impl Into<String>) -> Self {
        Self { code: Some(code), why: why.into() }
    }
    fn unreadable(why: impl Into<String>) -> Self {
        Self { code: None, why: why.into() }
    }
}

/// The digest and the length of some bytes, as the object store (FMT-CAS-1) gives them.
#[must_use]
pub fn reference(bytes: &[u8]) -> CasRef {
    Cas::default().put(bytes)
}

/// A file that the command read, and the option that named it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    /// The option without its dashes, such as `input`.
    pub option: String,
    /// The path as it was given.
    pub path: String,
    /// The file's digest and length.
    pub body: CasRef,
}

/// How a command ended, and the digest of the `data` of its envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    /// The exit class: 0, or 4 for a degraded answer.
    pub exit: u8,
    /// Digest and length of the canonical JSON of `data`.
    pub body: CasRef,
}

/// Everything that a replay needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificate {
    /// The words of the command after `fconc`.
    pub command: Vec<String>,
    /// The digest of the program that gave the answer. Another build may still give the same one.
    pub build: ContentHash,
    /// The files that the command read, in the order of its options.
    pub inputs: Vec<Input>,
    /// How far the answer is promised to be the same elsewhere.
    pub determinism: DeterminismClass,
    /// The rules of its arithmetic, and the compiler and machine type that it ran on.
    pub profile: NumericProfile,
    /// The answer.
    pub answer: Answer,
}

/// The rules for `class` on this machine and compiler. Only the two classes that hold on every machine are registered:
/// no answer of `fconc` may rest on the platform's own mathematics.
///
/// # Errors
/// 220 for any other class.
pub fn profile(class: DeterminismClass, toolchain: ToolchainPin) -> Result<NumericProfile, CertificateError> {
    match class {
        DeterminismClass::Exact => Ok(NumericProfile::exact(toolchain)),
        DeterminismClass::BitwisePortable => NumericProfile::bitwise_portable(toolchain, Rational::from_integer(0))
            .map_err(|error| CertificateError::refused(error.code, error.detail)),
        DeterminismClass::DeterministicPerIsa | DeterminismClass::ThreadVariant => Err(CertificateError::refused(
            RefusalCode::DeterminismClassExceeded,
            format!("no numeric profile is registered for the class {}", class.as_str()),
        )),
    }
}

impl Certificate {
    fn body(&self) -> Vec<(&'static str, Json)> {
        let digest =
            |body: CasRef| vec![("bytes", Json::Str(body.len.to_string())), ("root", Json::Str(body.root.to_hex()))];
        let inputs = self.inputs.iter().map(|input| {
            let mut fields = vec![("option", Json::str(&input.option)), ("path", Json::str(&input.path))];
            fields.extend(digest(input.body));
            Json::obj(fields)
        });
        let mut answer = vec![("exit", Json::Str(self.answer.exit.to_string()))];
        answer.extend(digest(self.answer.body));
        vec![
            ("format", Json::str(FORMAT)),
            ("command", Json::Arr(self.command.iter().map(|word| Json::str(word)).collect())),
            ("build", Json::Str(self.build.to_hex())),
            ("inputs", Json::Arr(inputs.collect())),
            ("determinism", Json::str(self.determinism.as_str())),
            (
                "numeric_profile",
                Json::obj(vec![
                    ("digest", Json::Str(self.profile.digest().to_hex())),
                    ("record", self.profile.canonical_json()),
                ]),
            ),
            ("answer", Json::obj(answer)),
            ("anchor", Json::Null),
            ("limitation", Json::str(LIMITATION)),
        ]
    }

    /// The certificate's own digest: the one a `CertificateRef` holds.
    #[must_use]
    pub fn root(&self) -> ContentHash {
        reference(Json::obj(self.body()).encode().as_bytes()).root
    }

    /// The certificate as FMT-CERT-1, with its own digest last.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let mut fields = self.body();
        fields.push(("certificate", Json::Str(self.root().to_hex())));
        Json::obj(fields)
    }

    /// Reads a certificate for a replay on `runner`, this machine's type.
    ///
    /// # Errors
    /// 241 without a registered numeric profile and its digest; 220 for a class that the profile does not give; 222 for
    /// anything that was changed after the certificate was made. No code for text that is no certificate.
    pub fn read(value: &Json, runner: &str) -> Result<Self, CertificateError> {
        if value.get("format") != Some(&Json::str(FORMAT)) {
            return Err(CertificateError::unreadable(format!("this is no certificate: \"format\" must be {FORMAT}")));
        }
        let class = text(value, "determinism")?;
        let determinism = DeterminismClass::from_wire(class)
            .ok_or_else(|| CertificateError::unreadable(format!("{class:?} is no determinism class")))?;
        let numeric = value.get("numeric_profile");
        let recorded = numeric.and_then(|both| both.get("digest")).and_then(hash);
        let known = numeric.and_then(|both| both.get("record")).and_then(registered);
        verify_certificate_profile(determinism, known.as_ref(), recorded, runner)
            .map_err(|error| CertificateError::refused(error.code, error.detail))?;
        let Some(profile) = known else { unreachable!("a missing profile was refused") };
        let read = Self {
            command: list(value, "command")?.iter().map(|word| string(word, "command")).collect::<Result<_, _>>()?,
            build: root(value, "build")?,
            inputs: list(value, "inputs")?
                .iter()
                .map(|row| {
                    Ok(Input {
                        option: text(row, "option")?.to_owned(),
                        path: text(row, "path")?.to_owned(),
                        body: body(row)?,
                    })
                })
                .collect::<Result<_, CertificateError>>()?,
            determinism,
            profile,
            answer: {
                let row = value.get("answer").ok_or_else(|| missing("answer"))?;
                let exit = text(row, "exit")?;
                let exit = [0, 4]
                    .into_iter()
                    .find(|class: &u8| class.to_string() == exit)
                    .ok_or_else(|| CertificateError::unreadable("only an answer with exit 0 or 4 has a certificate"))?;
                Answer { exit, body: body(row)? }
            },
        };
        // What was read has to give the text back, its own digest included. So no field can be added, left out or edited.
        if read.to_json() != *value {
            return Err(CertificateError::refused(
                RefusalCode::DigestMismatch,
                "the certificate was changed after it was made, or a later version of the program made it",
            ));
        }
        Ok(read)
    }

    /// Whether the files are still the ones that the command read.
    ///
    /// # Errors
    /// 222, naming the first file that differs.
    pub fn same_inputs(&self, now: &[Input]) -> Result<(), CertificateError> {
        if self.inputs.len() != now.len() {
            return Err(CertificateError::refused(
                RefusalCode::DigestMismatch,
                format!("the command reads {} files, and the certificate has {}", now.len(), self.inputs.len()),
            ));
        }
        match self.inputs.iter().zip(now).find(|(then, now)| then != now) {
            None => Ok(()),
            Some((then, now)) => Err(CertificateError::refused(
                RefusalCode::DigestMismatch,
                format!(
                    "--{} {:?} has {} bytes with digest {}; the certificate was made with {} bytes and {}",
                    now.option, now.path, now.body.len, now.body.root, then.body.len, then.body.root
                ),
            )),
        }
    }

    /// Whether a replay gave the same answer.
    ///
    /// # Errors
    /// 221 if it did not.
    pub fn same_answer(&self, now: &Answer, build: ContentHash) -> Result<(), CertificateError> {
        if self.answer == *now {
            return Ok(());
        }
        let program = if build == self.build { "the very same program" } else { "another build of the program" };
        Err(CertificateError::refused(
            RefusalCode::ReplayMismatch,
            format!(
                "{program} gives another answer: exit {}, {} bytes, digest {}; the certificate has exit {}, {} bytes, {}",
                now.exit, now.body.len, now.body.root, self.answer.exit, self.answer.body.len, self.answer.body.root
            ),
        ))
    }
}

/// The registered profile that this record spells out, if it is one.
fn registered(record: &Json) -> Option<NumericProfile> {
    let pin = record.get("toolchain")?;
    let word = |name: &str| pin.get(name).and_then(|value| string(value, name).ok());
    let toolchain = ToolchainPin {
        channel: ToolchainChannel::from_wire(&word("channel")?)?,
        version: word("version")?,
        target: word("target")?,
    };
    [DeterminismClass::Exact, DeterminismClass::BitwisePortable]
        .into_iter()
        .filter_map(|class| profile(class, toolchain.clone()).ok())
        .find(|known| known.canonical_json() == *record)
}

fn missing(name: &str) -> CertificateError {
    CertificateError::unreadable(format!("the certificate has no {name:?}"))
}

fn string(value: &Json, name: &str) -> Result<String, CertificateError> {
    match value {
        Json::Str(text) => Ok(text.clone()),
        _ => Err(CertificateError::unreadable(format!("{name:?} must hold text"))),
    }
}

fn text<'a>(value: &'a Json, name: &str) -> Result<&'a str, CertificateError> {
    match value.get(name) {
        Some(Json::Str(text)) => Ok(text),
        Some(_) => Err(CertificateError::unreadable(format!("{name:?} must be text"))),
        None => Err(missing(name)),
    }
}

fn list<'a>(value: &'a Json, name: &str) -> Result<&'a [Json], CertificateError> {
    match value.get(name) {
        Some(Json::Arr(items)) => Ok(items),
        Some(_) => Err(CertificateError::unreadable(format!("{name:?} must be a list"))),
        None => Err(missing(name)),
    }
}

fn hash(value: &Json) -> Option<ContentHash> {
    match value {
        Json::Str(hex) => ContentHash::from_hex(hex),
        _ => None,
    }
}

fn root(value: &Json, name: &str) -> Result<ContentHash, CertificateError> {
    let digest = value.get(name).ok_or_else(|| missing(name))?;
    hash(digest).ok_or_else(|| CertificateError::unreadable(format!("{name:?} must be a digest of 64 hex digits")))
}

fn body(value: &Json) -> Result<CasRef, CertificateError> {
    let len = text(value, "bytes")?;
    let len = len.parse().map_err(|_| CertificateError::unreadable(format!("{len:?} is no number of bytes")))?;
    Ok(CasRef { root: root(value, "root")?, len })
}
