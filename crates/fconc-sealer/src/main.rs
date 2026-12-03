//! Standalone `fconc-sealer` binary (`ADR-GYM-02`, `INV-P1`).

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_sealer::{
    SealerConfig, SealerEngine, SeparationStatus, verify_secret_dir_permissions, verify_secret_file_permissions,
};
use std::path::Path;
use std::process::ExitCode;

#[cfg(unix)]
fn serve(socket_path: &Path, secret_dir: &Path, separated: bool) -> Result<(), (u8, String)> {
    // Verify directory and key-file custody BEFORE reading any secret material (code 601, exit 7).
    verify_secret_dir_permissions(secret_dir).map_err(|e| (e.exit, e.to_string()))?;
    let secret_file = secret_dir.join("sealer.key");
    verify_secret_file_permissions(&secret_file).map_err(|e| (e.exit, e.to_string()))?;
    let bytes = std::fs::read(&secret_file).map_err(|e| (5u8, format!("cannot read sealer.key: {e}")))?;
    if bytes.is_empty() {
        return Err((7u8, format!("sealer.key inside {:?} must be non-empty", secret_dir)));
    }
    let secret = *hash_bytes(&bytes).as_bytes();
    let config = SealerConfig::from_secret_dir(
        secret_dir,
        secret,
        "CANARY-SEALER-BIN-NEVER-EXPOSE",
        if separated { SeparationStatus::Separated } else { SeparationStatus::Absent },
        300_000_000,
    )
    .map_err(|e| (e.exit, e.to_string()))?;
    let mut engine = SealerEngine::new(config);
    if socket_path.exists() {
        let _ = std::fs::remove_file(socket_path);
    }
    let listener = std::os::unix::net::UnixListener::bind(socket_path)
        .map_err(|e| (5u8, format!("cannot bind unix socket {:?}: {e}", socket_path)))?;
    for mut stream in listener.incoming().flatten() {
        let _ = fconc_sealer::ipc::serve_connection(&mut engine, &mut stream);
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    #[cfg(unix)]
    match words.as_slice() {
        ["serve", "--socket", sock, "--secret-dir", dir] => match serve(Path::new(sock), Path::new(dir), false) {
            Ok(()) => ExitCode::from(0),
            Err((exit, msg)) => {
                eprintln!("{}", Json::obj(vec![("ok", Json::Bool(false)), ("error", Json::str(&msg))]).encode());
                ExitCode::from(exit)
            }
        },
        ["serve", "--socket", sock, "--secret-dir", dir, "--separated"] => {
            match serve(Path::new(sock), Path::new(dir), true) {
                Ok(()) => ExitCode::from(0),
                Err((exit, msg)) => {
                    eprintln!("{}", Json::obj(vec![("ok", Json::Bool(false)), ("error", Json::str(&msg))]).encode());
                    ExitCode::from(exit)
                }
            }
        }
        ["status", "--socket", sock] => match fconc_sealer::ipc::send_request(Path::new(sock), r#"{"op":"status"}"#) {
            Ok(resp) => {
                println!("{resp}");
                ExitCode::from(0)
            }
            Err(err) => {
                println!(
                    "{}",
                    Json::obj(vec![
                        ("ok", Json::Bool(false)),
                        ("sealer", Json::str("absent")),
                        ("error", Json::str(&err.to_string())),
                    ])
                    .encode()
                );
                ExitCode::from(5)
            }
        },
        _ => {
            eprintln!("usage: fconc-sealer <serve --socket PATH --secret-dir DIR [--separated] | status --socket PATH>");
            ExitCode::from(2)
        }
    }
    #[cfg(not(unix))]
    {
        let _ = words;
        eprintln!("fconc-sealer unix socket IPC requires a Unix host");
        ExitCode::from(5)
    }
}
