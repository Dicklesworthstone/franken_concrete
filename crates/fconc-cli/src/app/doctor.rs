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
        Some(path) => examine(std::path::Path::new(path)),
    };
    let reason = match (runtime_ok, sealer.state) {
        (false, _) => "The runtime probe failed, and no sealer is known to run as a separate user.",
        (true, "separated") => "The sealer runs as a separate user; entering a program and scoring its policy there are not built.",
        (true, "unmeasured") => "The sealer answers, but whether it is separate could not be measured.",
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

/// Reads a sealer's status line. `other_owner` is whether its socket belongs to another user than this process: what
/// a sealer says about itself counts only where that agrees.
fn read_status(line: &str, other_owner: bool) -> Sealer {
    let status = match fconc_wire::decode::parse_strict_json(line.trim()) {
        Ok(status) => status,
        Err(error) => return not_a_sealer(&error.detail),
    };
    if status.get("ok") != Some(&Json::Bool(true)) {
        return not_a_sealer("its status is not `ok`");
    }
    let (state, reason) = match (status.get("sealer"), status.get("separation")) {
        (Some(Json::Str(said)), Some(Json::Str(found))) if said == "absent" => {
            ("absent", format!("The sealer looked at a file that this program made for it and found: {found}."))
        }
        (Some(Json::Str(said)), _) if said == "separated" && other_owner => (
            "separated",
            "The sealer found this program to be another user, and its socket belongs to another user.".to_owned(),
        ),
        (Some(Json::Str(said)), _) if said == "separated" => {
            ("unmeasured", "The sealer says `separated`, but its socket belongs to this very user.".to_owned())
        }
        _ => return not_a_sealer("its status does not say `separated` or `absent`"),
    };
    Sealer { state, reason, status: Some(status) }
}

fn not_a_sealer(why: &str) -> Sealer {
    let reason = format!("Something answered on the socket, but not a sealer: {why}");
    Sealer { state: "unreachable", reason, status: None }
}

/// Lets the sealer measure whether this process is another user (plan §44.7): it names a file, this process creates
/// it in the folder beside the socket, and the sealer looks at who owns it. The file is removed again.
#[cfg(unix)]
fn examine(socket: &std::path::Path) -> Sealer {
    use std::os::unix::fs::MetadataExt;

    let unreachable =
        |error| Sealer { state: "unreachable", reason: format!("No answer from {socket:?}: {error}"), status: None };
    let line = match ask(socket, "{\"op\":\"challenge\"}") {
        Ok(line) => line,
        Err(error) => return unreachable(error),
    };
    let asked = fconc_wire::decode::parse_strict_json(line.trim()).unwrap_or(Json::Null);
    // Whoever answers on the socket must not choose where this process writes, or what: only a new file with random
    // digits for a name and for its content.
    let field = |key: &str, before: &str, digits: usize| match asked.get(key) {
        Some(Json::Str(value))
            if value.strip_prefix(before).is_some_and(|random| {
                random.len() == digits && random.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            }) =>
        {
            Some(value.as_str())
        }
        _ => None,
    };
    let (Some(file), Some(content), Some(token)) =
        (field("file", "proof-", 32), field("content", "", 64), field("token", "", 64))
    else {
        return not_a_sealer("it does not say how to show which user this is");
    };
    let path = socket.with_file_name("drop").join(file);
    let own = create(&path, content);
    let status = ask(socket, &format!("{{\"op\":\"status\",\"token\":\"{token}\"}}"));
    if own.is_ok() {
        // The sealer clears it away too.
        let _ = std::fs::remove_file(&path);
    }
    match (own, status) {
        (Ok(own), Ok(line)) => {
            let owner = std::fs::symlink_metadata(socket).map(|meta| meta.uid());
            read_status(&line, owner.is_ok_and(|uid| uid != own))
        }
        (Err(error), Ok(line)) => {
            let reason = format!("The sealer answers, but this program cannot create {path:?} for it: {error}");
            Sealer { state: "unmeasured", reason, status: read_status(&line, false).status }
        }
        (_, Err(error)) => unreachable(error),
    }
}

#[cfg(not(unix))]
fn examine(_socket: &std::path::Path) -> Sealer {
    let reason = "A sealer's socket needs a Unix system.".to_owned();
    Sealer { state: "unreachable", reason, status: None }
}

/// Creates a new file that everybody may read, in a real folder and not behind a link, and returns its owner.
#[cfg(unix)]
fn create(path: &std::path::Path, content: &str) -> std::io::Result<u32> {
    use std::io::Write;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    if !path.parent().map(std::fs::symlink_metadata).transpose()?.is_some_and(|folder| folder.is_dir()) {
        return Err(std::io::Error::new(std::io::ErrorKind::NotADirectory, "its folder is a link or no folder"));
    }
    let mut file = std::fs::File::create_new(path)?;
    file.set_permissions(std::fs::Permissions::from_mode(0o644))?;
    file.write_all(content.as_bytes())?;
    Ok(file.metadata()?.uid())
}

/// Sends one request and returns the answer's first line, at most 64 KiB of it, within five seconds a step.
#[cfg(unix)]
fn ask(socket: &std::path::Path, request: &str) -> std::io::Result<String> {
    use std::io::{BufRead, BufReader, Error, ErrorKind, Read, Write};

    let wait = Some(std::time::Duration::from_secs(5));
    let mut stream = std::os::unix::net::UnixStream::connect(socket)?;
    stream.set_read_timeout(wait)?;
    stream.set_write_timeout(wait)?;
    stream.write_all(format!("{request}\n").as_bytes())?;
    let mut line = String::new();
    BufReader::new(stream.take(64 * 1024)).read_line(&mut line)?;
    if line.is_empty() { Err(Error::new(ErrorKind::UnexpectedEof, "it closed without a word")) } else { Ok(line) }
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
    fn a_sealers_own_word_counts_only_when_its_socket_belongs_to_another_user() {
        let (yes, no) = (
            r#"{"ok":true,"sealer":"separated","separation":"separated"}"#,
            r#"{"ok":true,"sealer":"absent","separation":"same-user"}"#,
        );
        for (line, other_owner, state) in [
            (yes, true, "separated"),
            (yes, false, "unmeasured"),
            (no, true, "absent"),
            (no, false, "absent"),
            (r#"{"ok":true,"sealer":"absent"}"#, true, "unreachable"),
            (r#"{"ok":true,"sealer":"certified","separation":"separated"}"#, true, "unreachable"),
            (r#"{"ok":false,"sealer":"separated","separation":"separated"}"#, true, "unreachable"),
            (r#"{"ok":true,"sealer":"absent","sealer":"separated"}"#, true, "unreachable"),
            ("hello", true, "unreachable"),
        ] {
            let sealer = read_status(line, other_owner);
            assert_eq!(sealer.state, state, "{line}");
            assert_eq!(sealer.status.is_some(), state != "unreachable", "{line}");
        }
    }
}
