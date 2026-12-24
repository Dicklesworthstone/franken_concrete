//! `fconc certify` and `fconc replay` on the real binary: certificates that a second implementation accepts, and the
//! refusal of everything that is no repetition.

use fconc_core::det::ToolchainPin;
use fconc_core::gaterec::json::Json;
use fconc_core::numprof::DeterminismClass;
use fconc_ledger::certificate::{Answer, Certificate, profile, reference};
use std::path::{Path, PathBuf};
use std::process::Command;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const EXPOSURES: [&str; 4] = ["econ", "replay", "--input", "fixtures/econ/multi_exposure.json"];

/// A folder that is gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("fconc-certificates-{name}-{}", std::process::id()));
        std::fs::create_dir(&path).expect("a new folder");
        Self(path)
    }
    fn write(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, text).expect("written");
        path.to_str().expect("a UTF-8 folder for temporary files").to_owned()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn fconc_in(folder: &Path, args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_fconc")).current_dir(folder).args(args).output().expect("fconc runs");
    (out.status.code().expect("fconc exits with a code"), String::from_utf8(out.stdout).expect("UTF-8"))
}

fn fconc(args: &[&str]) -> (i32, String) {
    fconc_in(Path::new(ROOT), args)
}

fn data(stdout: &str) -> Json {
    Json::parse(stdout.trim()).expect("an envelope").get("data").expect("data").clone()
}

fn certified(command: &[&str]) -> (i32, String) {
    let mut args = vec!["certify"];
    args.extend(command);
    fconc(&args)
}

fn certify(command: &[&str]) -> Json {
    let (exit, stdout) = certified(command);
    assert_eq!(exit, 0, "{stdout}");
    data(&stdout)
}

/// Replays this text as a certificate; the exit, and the refusal's number.
fn replay(folder: &Folder, text: &str) -> (i32, Option<String>) {
    replay_in(folder, Path::new(ROOT), text)
}

fn replay_in(folder: &Folder, from: &Path, text: &str) -> (i32, Option<String>) {
    let path = folder.write("certificate.json", text);
    let (exit, stdout) = fconc_in(from, &["replay", "--certificate", &path]);
    let envelope = Json::parse(stdout.trim()).expect("an envelope");
    let code = match envelope.get("refusal").and_then(|refusal| refusal.get("code")) {
        Some(Json::Str(code)) => Some(code.clone()),
        _ => None,
    };
    (exit, code)
}

fn read(value: &Json) -> Certificate {
    Certificate::read(value, &ToolchainPin::current().target).unwrap_or_else(|error| panic!("{}", error.why))
}

fn refused(code: u16) -> (i32, Option<String>) {
    (8, Some(format!("FCONC-REF-{code}")))
}

/// The reference reads the certificate, the files and the answer itself, with a hash function of its own.
#[test]
fn a_second_implementation_makes_the_same_certificate() {
    let folder = Folder::new("reference");
    let target = ToolchainPin::current().target;
    let script = "crates/fconc-ledger/reference/certificate.py";
    let bounds = ["twin", "bounds", "--input", "fixtures/twin/district_bounds.json"];
    let cores = ["quality", "cores", "--fc-psi", "4000", "--cores", "2999.9999,3600.0001,3600"];
    for command in [&EXPOSURES[..], &bounds[..], &cores[..]] {
        let (exit, answer) = fconc(command);
        assert_eq!(exit, 0, "{answer}");
        let answer = folder.write("answer.json", &answer);
        let certificate = certify(command).encode();
        let saved = folder.write("own.json", &certificate);
        let python = |args: &[&str]| {
            let out =
                Command::new("python3").current_dir(ROOT).args(["-I", script]).args(args).output().expect("python3");
            let said = String::from_utf8_lossy(&out.stderr).into_owned();
            assert!(out.status.success(), "{args:?}: {}{said}", String::from_utf8_lossy(&out.stdout));
            String::from_utf8(out.stdout).expect("UTF-8")
        };
        let made = python(&[&["make", &answer, &target, "--"][..], command].concat());
        assert_eq!(made.trim(), certificate);
        python(&["check", &saved, "--answer", &answer]);
    }
}

#[test]
fn a_replay_accepts_the_same_answer_and_nothing_else() {
    let folder = Folder::new("replay");
    let value = certify(&EXPOSURES);
    let own = value.encode();

    // The certificate, and the saved answer of `certify` as a whole.
    let path = folder.write("own.json", &own);
    let (exit, stdout) = fconc(&["replay", "--certificate", &path]);
    assert_eq!(exit, 0, "{stdout}");
    let said = data(&stdout);
    assert_eq!(said.get("same_answer"), Some(&Json::Bool(true)));
    assert_eq!(said.get("same_program"), Some(&Json::Bool(true)));
    assert_eq!(said.get("files_checked"), Some(&Json::str("1")));
    assert_eq!(said.get("certificate"), value.get("certificate"));
    let whole = certified(&EXPOSURES).1;
    assert_eq!(replay(&folder, &whole), (0, None));

    // Forgeries whose own digest is right.
    let good = read(&value);
    let forged = |certificate: Certificate| certificate.to_json().encode();
    let another = Answer { body: reference(b"another answer"), ..good.answer };
    assert_eq!(replay(&folder, &forged(Certificate { answer: another, ..good.clone() })), refused(221));
    let degraded = Answer { exit: 4, ..good.answer };
    assert_eq!(replay(&folder, &forged(Certificate { answer: degraded, ..good.clone() })), refused(221));
    let mut other_file = good.clone();
    other_file.inputs[0].body = reference(b"{}");
    assert_eq!(replay(&folder, &forged(other_file)), refused(222));
    assert_eq!(replay(&folder, &forged(Certificate { inputs: Vec::new(), ..good.clone() })), refused(222));
    // A command that the program refuses has no answer, whatever the certificate says.
    let command = ["quality", "fcr", "--fc-psi", "4000", "--sd-psi", "600", "--tests", "30", "--target-psi", "4897.99"];
    let impossible = Certificate { command: command.map(str::to_owned).to_vec(), inputs: Vec::new(), ..good.clone() };
    assert_ne!(fconc(&command).0, 0);
    assert_eq!(replay(&folder, &forged(impossible)), refused(221));

    // Edits after the fact, and text that is no certificate.
    assert_eq!(replay(&folder, &own.replace("multi_exposure", "fx_disc_01")), refused(222));
    assert_eq!(replay(&folder, &own.replace("\"numeric_profile\"", "\"numeric\"")), refused(241));
    assert_eq!(replay(&folder, "{}"), (2, None));
    assert_eq!(replay(&folder, "not JSON"), (3, Some("FCONC-REF-175".to_owned())));

    // Floating point is the same on every machine, but it is not exact.
    let bounds = read(&certify(&["twin", "bounds", "--input", "fixtures/twin/district_bounds.json"]));
    assert_eq!(bounds.determinism, DeterminismClass::BitwisePortable);
    let exact = profile(DeterminismClass::Exact, bounds.profile.toolchain.clone()).expect("registered");
    let raised = Certificate { determinism: DeterminismClass::Exact, profile: exact, ..bounds };
    assert_eq!(replay(&folder, &forged(raised)), refused(220));
}

/// Paths are read from the current folder: another file there is a changed one, and no file is an I/O failure.
#[test]
fn a_replay_reads_the_files_again() {
    let folder = Folder::new("files");
    let own = certify(&EXPOSURES).encode();
    assert_eq!(replay_in(&folder, &folder.0, &own), (5, None));
    let source = std::fs::read_to_string(Path::new(ROOT).join(EXPOSURES[3])).expect("the fixture");
    std::fs::create_dir_all(folder.0.join("fixtures/econ")).expect("a folder");
    folder.write(EXPOSURES[3], &source);
    assert_eq!(replay_in(&folder, &folder.0, &own), (0, None));
    folder.write(EXPOSURES[3], &format!("{source}\n"));
    assert_eq!(replay_in(&folder, &folder.0, &own), refused(222));
}

#[test]
fn what_cannot_be_repeated_gets_no_certificate() {
    for command in [
        &[][..],
        &["--help"],
        &["doctor"],
        &["gym", "env"],
        &["certify", "triage"],
        &["replay", "--certificate", "fixtures/certificates/econ_exposures.json"],
        &["ledger", "verify", "--store", "./toy-ledger"],
        &["ledger", "recover-apply", "--store", "./toy-ledger"],
        &["forecast", "import-preledger", "--store", "./forecast-cell"],
        &["mirror", "verify", "--repo", "."],
        &["no", "such", "command"],
        &["econ", "replay", "--input="],
        &["econ", "replay", "--input", "--input"],
    ] {
        let (exit, stdout) = certified(command);
        assert_eq!(exit, 2, "{command:?}: {stdout}");
    }
    // A refusal of the command is passed on, with its code and exit.
    let command = ["quality", "fcr", "--fc-psi", "4000", "--sd-psi", "600", "--tests", "30", "--target-psi", "4897.99"];
    let refusal = |stdout: &str| Json::parse(stdout.trim()).expect("an envelope").get("refusal").cloned();
    let (exit, itself) = fconc(&command);
    let (same, passed_on) = certified(&command);
    assert_eq!(exit, 3, "{itself}");
    assert_eq!((same, refusal(&passed_on)), (exit, refusal(&itself)));
}
