//! `fconc certify` runs a command and writes down what is needed to run it again; `fconc replay` runs it again and
//! refuses when the answer is another one (plan §12.4, INV-LEDGER-3).

use super::{CliError, dispatch, limit, options, route, scenario};
use fconc_core::blake3::{ContentHash, hash_bytes};
use fconc_core::det::ToolchainPin;
use fconc_core::gaterec::json::Json;
use fconc_core::numprof::DeterminismClass;
use fconc_core::refusal::RefusalCode;
use fconc_ledger::certificate::{Answer, Certificate, CertificateError, Input, profile, reference};
use fconc_wire::envelope::Envelope;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::{Verb, VerbOutput};

const LIMITATION: &str = "The same command gave the same bytes again. That does not say that the inputs are true or that the method is right.";

pub(super) fn certify(args: &[String], build: &str) -> Result<VerbOutput, CliError> {
    let (verb, tail) = certifiable(args)?;
    let inputs = files(verb, tail)?;
    let answer = answer(verb, tail, &inputs, build)?;
    let determinism = class(verb);
    let certificate = Certificate {
        command: args.to_vec(),
        build: digest(build),
        inputs,
        determinism,
        profile: profile(determinism, ToolchainPin::current()).map_err(refused)?,
        answer,
    };
    Ok(VerbOutput::Certify(JsonDocument(certificate.to_json())))
}

pub(super) fn replay(args: &[String], build: &str) -> Result<VerbOutput, CliError> {
    let parsed = options(args, &["certificate"], &[])?;
    let bytes = scenario::bytes("certificate", parsed.required("certificate")?)?;
    let source = std::str::from_utf8(&bytes).map_err(|_| CliError::usage("--certificate must contain UTF-8 JSON"))?;
    let value = Json::parse(source).map_err(|error| {
        CliError::domain(RefusalCode::NonCanonicalExactInteger, format!("Invalid certificate JSON: {error}"))
    })?;
    // A saved answer of `fconc certify` holds the certificate as its data.
    let saved = (value.get("verb") == Some(&Json::str(Verb::Certify.spec().name))).then(|| value.get("data")).flatten();
    let here = ToolchainPin::current().target;
    let certificate = Certificate::read(saved.unwrap_or(&value), &here).map_err(refused)?;
    let (verb, tail) = certifiable(&certificate.command)?;
    if certificate.determinism.exceeds(class(verb)) {
        return Err(CliError::domain(
            RefusalCode::DeterminismClassExceeded,
            format!("fconc {} gives {} answers, no stronger ones", verb.spec().name, class(verb).as_str()),
        ));
    }
    certificate.same_inputs(&files(verb, tail)?).map_err(refused)?;
    let answer = match answer(verb, &limit::patient(verb, tail)?, &certificate.inputs, build) {
        Ok(answer) => answer,
        // The files were read just now, so the program itself says something else than it did.
        Err(error) if error.exit != 5 => {
            return Err(CliError::domain(
                RefusalCode::ReplayMismatch,
                format!("The certificate has an answer, and this program refuses the command: {}", error.what),
            ));
        }
        Err(error) => return Err(error),
    };
    certificate.same_answer(&answer, digest(build)).map_err(refused)?;
    Ok(VerbOutput::Replay(JsonDocument(Json::obj(vec![
        ("scope", Json::str("ReplayOnly")),
        ("input_digest", Json::Str(hash_bytes(&bytes).to_hex())),
        ("certificate", Json::Str(certificate.root().to_hex())),
        ("command", Json::Arr(certificate.command.iter().map(|word| Json::str(word)).collect())),
        ("same_answer", Json::Bool(true)),
        ("answer_exit", Json::Str(answer.exit.to_string())),
        ("answer_bytes", Json::Str(answer.body.len.to_string())),
        ("answer_root", Json::Str(answer.body.root.to_hex())),
        ("files_checked", Json::Str(certificate.inputs.len().to_string())),
        ("determinism", Json::str(certificate.determinism.as_str())),
        ("certified_on", Json::str(&certificate.profile.toolchain.target)),
        ("replayed_on", Json::Str(here)),
        ("same_program", Json::Bool(certificate.build == digest(build))),
        ("limitation", Json::str(LIMITATION)),
    ]))))
}

/// The command in these words, if its answers can have a certificate.
fn certifiable(words: &[String]) -> Result<(Verb, &[String]), CliError> {
    if words.first().is_none_or(|word| word.starts_with('-')) {
        return Err(CliError::usage("Name the command to certify, such as: fconc certify quality fcr --fc-psi 4000"));
    }
    let (verb, tail) = route(words)?;
    match barred(verb) {
        None => Ok((verb, tail)),
        Some(why) => Err(CliError::usage(format!("fconc {} can have no certificate: {why}", verb.spec().name))),
    }
}

/// Why no answer of this command can have a certificate.
const fn barred(verb: Verb) -> Option<&'static str> {
    Some(match verb {
        Verb::Certify | Verb::Replay => "it is about a certificate itself",
        Verb::Doctor => "it describes this machine, and another one rightly says something else",
        Verb::GymEnv => "it is a talk over standard input; gym play and gym compare give days that can be certified",
        Verb::LedgerVerify
        | Verb::LedgerRestoreVerify
        | Verb::LedgerAnchor
        | Verb::LedgerRecover
        | Verb::MirrorVerify
        | Verb::ForecastResults => "it reads a whole folder, and a certificate names single files",
        Verb::LedgerRecoverApply
        | Verb::LedgerBackup
        | Verb::LedgerRestore
        | Verb::ForecastImportPreledger
        | Verb::ForecastRegister => "it writes",
        _ => return None,
    })
}

/// How far a command's answers are the same everywhere. All arithmetic is in whole numbers and fractions, except the
/// matrix inverse of `twin bounds`, which uses only operations that IEEE 754 defines to the last bit.
/// `xtask check-certificates` looks for other uses of floating point.
const fn class(verb: Verb) -> DeterminismClass {
    match verb {
        Verb::TwinBounds => DeterminismClass::BitwisePortable,
        _ => DeterminismClass::Exact,
    }
}

/// The options of a command that name a file, by its registry row: `--input PATH`, `--hours FILE`.
fn file_options(verb: Verb) -> Vec<&'static str> {
    let mut found = Vec::new();
    for line in verb.spec().arguments {
        let words: Vec<_> = line.split_whitespace().collect();
        for pair in words.windows(2) {
            // "instead of --air-f; FILE is …" names no option.
            if let Some(name) = pair[0].strip_prefix("--")
                && name.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'-')
                && matches!(pair[1], "PATH" | "FILE")
            {
                found.push(name);
            }
        }
    }
    found
}

/// The files that these words name, as they are now.
fn files(verb: Verb, tail: &[String]) -> Result<Vec<Input>, CliError> {
    let names = file_options(verb);
    let mut found = Vec::new();
    for (index, word) in tail.iter().enumerate() {
        let Some(body) = word.strip_prefix("--") else { continue };
        let (name, path) = match body.split_once('=') {
            Some((name, path)) => (name, Some(path)),
            None => (body, tail.get(index + 1).map(String::as_str)),
        };
        // An option without its value is left to the command, which says so as `options` does.
        if let Some(path) = path.filter(|path| !(path.is_empty() || path.starts_with("--")))
            && names.contains(&name)
        {
            let body = reference(&scenario::bytes(name, path)?);
            found.push(Input { option: name.to_owned(), path: path.to_owned(), body });
        }
    }
    Ok(found)
}

/// Runs the command on files that must stay as they are.
fn answer(verb: Verb, tail: &[String], inputs: &[Input], build: &str) -> Result<Answer, CliError> {
    let (output, reason) = dispatch(verb, tail, build)?;
    if files(verb, tail)? != inputs {
        return Err(CliError {
            exit: 5,
            code: None,
            also: Vec::new(),
            what: "A file changed while the command ran".to_owned(),
        });
    }
    let envelope = match reason {
        Some(reason) => Envelope::degraded(output, build, &[], reason),
        None => Envelope::success(output, build, &[]),
    };
    Ok(Answer { exit: envelope.exit(), body: reference(envelope.data().encode().as_bytes()) })
}

fn digest(build: &str) -> ContentHash {
    let Some(digest) = ContentHash::from_hex(build) else { unreachable!("the program's own digest") };
    digest
}

fn refused(error: CertificateError) -> CliError {
    match error.code {
        Some(code) => CliError::domain(code, error.why),
        None => CliError::usage(error.why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fconc_wire::verbs::ALL;

    /// Whatever a certifiable command reads besides its words has to be in the certificate.
    #[test]
    fn every_input_of_a_certifiable_command_is_a_named_file() {
        for verb in ALL.iter().copied().filter(|verb| barred(*verb).is_none()) {
            let spec = verb.spec();
            assert_eq!(spec.kind, "read", "{} writes", spec.name);
            assert!(!spec.arguments.iter().any(|line| line.contains("stdin")), "{} reads stdin", spec.name);
            for name in file_options(verb) {
                assert!(!matches!(name, "store" | "repo" | "objects"), "{} reads a folder", spec.name);
            }
        }
        assert_eq!(file_options(Verb::MixCheck), ["input", "recipe"]);
        assert_eq!(file_options(Verb::GymLoads), ["hours"]);
        assert_eq!(file_options(Verb::EnvelopeVerify), ["file"]);
    }

    /// `certify` passes the refusal of its command on, so it may end in every way that such a command may.
    #[test]
    fn certify_registers_every_exit_and_refusal_that_a_certifiable_command_has() {
        let row = Verb::Certify.spec();
        for spec in ALL.iter().filter(|verb| barred(**verb).is_none()).map(|verb| verb.spec()) {
            for exit in spec.exits {
                assert!(row.exits.contains(exit), "{} may exit {exit}", spec.name);
            }
            for code in spec.refusals {
                assert!(row.refusals.contains(code), "{} may refuse {code}", spec.name);
            }
        }
    }
}
