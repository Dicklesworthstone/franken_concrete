//! What this program can do here and now: every line comes from a check made while the command runs.

use super::{CliError, options};
use fconc_core::det::{ToolchainChannel, ToolchainPin};
use fconc_core::gaterec::json::Json;
use fconc_wire::output::JsonDocument;
use fconc_wire::verbs::{ALL, VerbOutput};

/// What asking the sealer's socket gave.
struct Sealer {
    state: &'static str,
    reason: String,
    /// The sealer's own status, when one answered.
    status: Option<Json>,
}

pub(super) fn run(args: &[String]) -> Result<(VerbOutput, Option<&'static str>), CliError> {
    let options = options(args, &["sealer-socket"], &[])?;
    let pin = ToolchainPin::current();
    let pin_matches = pin.channel == ToolchainChannel::Stable && pin.version == "1.95.0";
    let (runtime, runtime_ok) = match fconc_runtime::doctor_probe() {
        Ok(report) => (report.to_json(), true),
        Err(err) => (fconc_runtime::DoctorProbeReport::std_fallback(err.detail).to_json(), false),
    };
    let sealer = match options.optional("sealer-socket") {
        None => Sealer {
            state: "not configured",
            reason: "No sealer was asked: give its socket with --sealer-socket PATH.".to_owned(),
            status: None,
        },
        Some(path) => match ask(path) {
            Ok(line) => read_status(&line),
            Err(error) => {
                Sealer { state: "unreachable", reason: format!("No answer from {path:?}: {error}"), status: None }
            }
        },
    };
    let reason = match (runtime_ok, sealer.state) {
        (false, _) => "The runtime probe failed, and no sealer is known to run as a separate user.",
        (true, "unmeasured") => {
            "The sealer states that it is separated; nothing has measured that, so no result counts as sealed."
        }
        (true, "absent") => "The sealer that answered does not run as a separate user.",
        (true, "unreachable") => "The sealer's socket gave no usable answer.",
        (true, _) => "No sealer was asked.",
    };
    let ledger = "Local journal, CAS and MMR verification, retained-checkpoint restore checks and recovery of an \
                  interrupted store are available (fconc ledger).";
    let document = Json::obj(vec![
        ("status", Json::str("Degraded")),
        ("runtime", runtime),
        (
            "sealer",
            Json::obj(vec![
                ("state", Json::str(sealer.state)),
                ("reason", Json::Str(sealer.reason)),
                ("answer", sealer.status.clone().unwrap_or(Json::Null)),
            ]),
        ),
        ("ledger", Json::obj(vec![("state", Json::str("LocalDurableStoreAvailable")), ("reason", Json::str(ledger))])),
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
        ("available", available(runtime_ok, pin_matches, sealer.status.is_some())),
    ]);
    Ok((VerbOutput::Doctor(JsonDocument(document)), Some(reason)))
}

/// The checks that passed just now, then the commands compiled into this program.
fn available(runtime: bool, pinned: bool, sealer_answered: bool) -> Json {
    let checks = [
        (runtime, "check: asupersync runtime probe"),
        (pinned, "check: pinned toolchain"),
        (sealer_answered, "check: a sealer answers on its socket"),
    ];
    let passed = checks.into_iter().filter(|(ok, _)| *ok).map(|(_, name)| Json::str(name));
    Json::Arr(passed.chain(ALL.iter().map(|verb| Json::Str(format!("fconc {}", verb.spec().name)))).collect())
}

/// Reads a sealer's status line. A sealer that calls itself separated says what its operator set, which nothing has
/// measured (plan §44.7), so that is never repeated as a fact.
fn read_status(line: &str) -> Sealer {
    let unusable = |why: &str| Sealer {
        state: "unreachable",
        reason: format!("Something answered on the socket, but not a sealer: {why}"),
        status: None,
    };
    let status = match fconc_wire::decode::parse_strict_json(line.trim()) {
        Ok(status) => status,
        Err(error) => return unusable(&error.detail),
    };
    if status.get("ok") != Some(&Json::Bool(true)) {
        return unusable("its status is not `ok`");
    }
    let (state, reason) = match status.get("sealer") {
        Some(Json::Str(said)) if said == "absent" => ("absent", "The sealer says it does not run as a separate user."),
        Some(Json::Str(said)) if said == "separated" => {
            ("unmeasured", "The sealer says `separated` because its operator set that; nothing has measured it.")
        }
        _ => return unusable("its status does not say `separated` or `absent`"),
    };
    Sealer { state, reason: reason.to_owned(), status: Some(status) }
}

/// Sends one status request and returns the answer's first line, at most 64 KiB of it, within five seconds a step.
#[cfg(unix)]
fn ask(path: &str) -> std::io::Result<String> {
    use std::io::{BufRead, BufReader, Error, ErrorKind, Read, Write};

    let wait = Some(std::time::Duration::from_secs(5));
    let mut stream = std::os::unix::net::UnixStream::connect(path)?;
    stream.set_read_timeout(wait)?;
    stream.set_write_timeout(wait)?;
    stream.write_all(b"{\"op\":\"status\"}\n")?;
    let mut line = String::new();
    BufReader::new(stream.take(64 * 1024)).read_line(&mut line)?;
    if line.is_empty() { Err(Error::new(ErrorKind::UnexpectedEof, "it closed without a word")) } else { Ok(line) }
}

#[cfg(not(unix))]
fn ask(_path: &str) -> std::io::Result<String> {
    Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "a sealer's socket needs a Unix system"))
}

#[cfg(test)]
mod tests {
    use super::{available, read_status};
    use fconc_core::gaterec::json::Json;

    #[test]
    fn only_checks_that_passed_are_listed_as_available() {
        let names = |list: Json| {
            let Json::Arr(items) = list else { panic!("a list") };
            items.into_iter().map(|item| if let Json::Str(name) = item { name } else { panic!("a name") })
        };
        let checks = |list| names(list).filter(|name| name.starts_with("check:")).collect::<Vec<_>>();
        assert_eq!(
            checks(available(true, true, true)),
            ["check: asupersync runtime probe", "check: pinned toolchain", "check: a sealer answers on its socket"]
        );
        assert_eq!(checks(available(false, true, false)), ["check: pinned toolchain"]);
        assert!(names(available(false, false, false)).any(|name| name == "fconc doctor"));
    }

    #[test]
    fn a_sealers_own_word_is_never_repeated_as_a_measurement() {
        for (line, state) in [
            (r#"{"ok":true,"sealer":"separated"}"#, "unmeasured"),
            (r#"{"ok":true,"sealer":"absent"}"#, "absent"),
            (r#"{"ok":true,"sealer":"certified"}"#, "unreachable"),
            (r#"{"ok":false,"sealer":"absent"}"#, "unreachable"),
            (r#"{"ok":true,"sealer":"absent","sealer":"separated"}"#, "unreachable"),
            ("hello", "unreachable"),
        ] {
            let sealer = read_status(line);
            assert_eq!(sealer.state, state, "{line}");
            assert_eq!(sealer.status.is_some(), state != "unreachable", "{line}");
        }
    }
}
