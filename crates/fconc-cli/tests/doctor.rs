//! `fconc doctor` against the sealer's own program, running as its own process.
#![cfg(unix)]

use fconc_core::gaterec::json::Json;
use std::fs;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

const FCONC: &str = env!("CARGO_BIN_EXE_fconc");

/// A folder only this user can enter. Its path is short, because a socket's may hold only about 100 bytes.
struct Folder(PathBuf);

impl Folder {
    fn new(label: &str) -> Self {
        let path = PathBuf::from(format!("/tmp/fconc-doctor-{label}-{}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Sealer(Child);

impl Drop for Sealer {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Builds the sealer beside the `fconc` under test (Cargo builds only this package's own programs for a test).
fn sealer_program() -> PathBuf {
    let folder = Path::new(FCONC).parent().unwrap();
    let mut build = Command::new(env!("CARGO"));
    build.args(["build", "--locked", "-j", "1", "-p", "fconc-sealer", "--target-dir"]).arg(folder.parent().unwrap());
    if folder.ends_with("release") {
        build.arg("--release");
    }
    let output = build.current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    folder.join("fconc-sealer")
}

fn doctor(socket: Option<&Path>) -> Json {
    let mut command = Command::new(FCONC);
    command.arg("doctor");
    if let Some(path) = socket {
        command.arg("--sealer-socket").arg(path);
    }
    let output = command.output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(4), "{text}");
    Json::parse(text.trim()).unwrap().get("data").unwrap().clone()
}

fn state(data: &Json) -> &str {
    let Some(Json::Str(state)) = data.get("sealer").unwrap().get("state") else { panic!("{data:?}") };
    state
}

fn lists(data: &Json, name: &str) -> bool {
    let Some(Json::Arr(items)) = data.get("available") else { panic!("{data:?}") };
    items.contains(&Json::str(name))
}

const ANSWERS: &str = "check: a sealer answers on its socket";

#[test]
fn doctor_lets_the_running_sealer_measure_it_and_calls_its_own_user_absent() {
    let program = sealer_program();
    let folder = Folder::new("live");
    let socket = folder.0.join("sealer.sock");
    let secrets = folder.0.join("secret");
    fs::DirBuilder::new().mode(0o700).create(&secrets).unwrap();
    let mut options = fs::OpenOptions::new();
    let mut key = options.write(true).create_new(true).mode(0o600).open(secrets.join("sealer.key")).unwrap();
    std::io::Write::write_all(&mut key, b"a key for this test only").unwrap();
    drop(key);

    assert_eq!(state(&doctor(None)), "not configured");
    assert_eq!(state(&doctor(Some(&socket))), "unreachable");

    let mut serve = Command::new(&program);
    serve.arg("serve").arg("--socket").arg(&socket).arg("--secret-dir").arg(&secrets);
    let mut running = Sealer(serve.spawn().unwrap());
    let began = Instant::now();
    let data = loop {
        let data = doctor(Some(&socket));
        if state(&data) != "unreachable" {
            break data;
        }
        assert!(running.0.try_wait().unwrap().is_none(), "the sealer stopped: {data:?}");
        assert!(began.elapsed() < Duration::from_secs(60), "{data:?}");
        std::thread::sleep(Duration::from_millis(50));
    };
    // The sealer looked, and found its own user.
    assert_eq!(state(&data), "absent");
    let answer = data.get("sealer").unwrap().get("answer").unwrap();
    assert_eq!(answer.get("sealer"), Some(&Json::str("absent")));
    let Some(Json::Str(found)) = answer.get("separation") else { panic!("{data:?}") };
    assert!(["same-user", "administrator"].contains(&found.as_str()), "{data:?}");
    assert!(lists(&data, ANSWERS));
    assert_eq!(fs::read_dir(folder.0.join("drop")).unwrap().count(), 0, "doctor leaves nothing behind");
    drop(running);
    // The socket's file is still there; nobody answers on it.
    assert!(socket.exists());
    let data = doctor(Some(&socket));
    assert_eq!(state(&data), "unreachable");
    assert!(!lists(&data, ANSWERS));
}

/// A program of this very user that speaks a sealer's language and claims to be separated.
#[test]
fn doctor_does_not_believe_a_claim_that_the_sockets_owner_contradicts() {
    let status = r#"{"ok":true,"sealer":"separated","separation":"separated"}"#;
    let digits = "0123456789abcdef".repeat(4);
    let digits = digits.as_str();
    let proof = format!("proof-{}", &digits[..32]);
    let proof = proof.as_str();
    for (n, (file, content, shown)) in [
        (proof, digits, "unmeasured"),
        ("../escaped", digits, "unreachable"),
        ("", digits, "unreachable"),
        ("authorized-keys", digits, "unreachable"),
        (proof, "words of its own", "unreachable"),
    ]
    .into_iter()
    .enumerate()
    {
        let folder = Folder::new(&format!("liar{n}"));
        let socket = folder.0.join("liar.sock");
        fs::create_dir(folder.0.join("drop")).unwrap();
        let listener = UnixListener::bind(&socket).unwrap();
        let asked = format!(r#"{{"ok":true,"file":"{file}","content":"{content}","token":"{digits}"}}"#);
        let replies = if shown == "unmeasured" { vec![asked, status.to_owned()] } else { vec![asked] };
        let liar = std::thread::spawn(move || {
            for reply in replies {
                let (mut stream, _) = listener.accept().unwrap();
                let _ = std::io::Read::read(&mut stream, &mut [0u8; 256]).unwrap();
                std::io::Write::write_all(&mut stream, format!("{reply}\n").as_bytes()).unwrap();
            }
        });
        assert_eq!(state(&doctor(Some(&socket))), shown, "{file:?} {content:?}");
        liar.join().unwrap();
        assert!(!folder.0.join("escaped").exists(), "the other program chose where doctor writes");
        assert_eq!(fs::read_dir(folder.0.join("drop")).unwrap().count(), 0);
    }
}

#[test]
fn doctor_does_not_take_another_program_for_a_sealer() {
    let folder = Folder::new("other");
    let socket = folder.0.join("other.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let other = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut asked = [0u8; 64];
        let _ = std::io::Read::read(&mut stream, &mut asked).unwrap();
        std::io::Write::write_all(&mut stream, b"HTTP/1.1 400 Bad Request\r\n\r\n").unwrap();
    });
    assert_eq!(state(&doctor(Some(&socket))), "unreachable");
    other.join().unwrap();
}
