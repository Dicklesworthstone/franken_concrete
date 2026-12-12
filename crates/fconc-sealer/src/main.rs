//! Standalone `fconc-sealer` binary (`ADR-GYM-02`, `INV-P1`).

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_sealer::{
    SealerConfig, SeparationStatus, verify_secret_dir_permissions, verify_secret_file_permissions,
};
use std::path::Path;
use std::process::ExitCode;

#[cfg(unix)]
fn check_socket_parent(socket_path: &Path) -> Result<(), (u8, String)> {
    use std::os::unix::fs::PermissionsExt;

    let parent = socket_path.parent().filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| (8u8, "socket path must have an explicit parent directory".to_owned()))?;
    let meta = std::fs::symlink_metadata(parent)
        .map_err(|e| (8u8, format!("cannot inspect socket parent {:?}: {e}", parent)))?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err((8u8, format!("socket parent {:?} must be a real directory", parent)));
    }
    // A world-searchable parent permits an unrelated local user to reach a
    // newly bound socket before any post-bind chmod can take effect.
    if meta.permissions().mode() & 0o007 != 0 {
        return Err((8u8, format!("socket parent {:?} must deny all other-user permissions", parent)));
    }
    Ok(())
}

#[cfg(unix)]
fn serve(socket_path: &Path, secret_dir: &Path, separated: bool) -> Result<(), (u8, String)> {
    use std::os::unix::fs::FileTypeExt;

    // Verify directory and key-file custody BEFORE reading any secret material (code 601, exit 7).
    verify_secret_dir_permissions(secret_dir).map_err(|e| (e.exit, e.to_string()))?;
    let secret_file = secret_dir.join("sealer.key");
    verify_secret_file_permissions(&secret_file).map_err(|e| (e.exit, e.to_string()))?;
    let key_meta = std::fs::symlink_metadata(&secret_file)
        .map_err(|e| (5u8, format!("cannot stat sealer.key: {e}")))?;
    if key_meta.len() == 0 || key_meta.len() > 65_536 {
        return Err((7u8, format!("sealer.key inside {:?} must be 1..=65536 bytes", secret_dir)));
    }
    let bytes = std::fs::read(&secret_file).map_err(|e| (5u8, format!("cannot read sealer.key: {e}")))?;
    if bytes.is_empty() || bytes.len() > 65_536 {
        return Err((7u8, format!("sealer.key inside {:?} must be 1..=65536 bytes", secret_dir)));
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
    let mut engine = fconc_sealer::ipc::DurableSealer::open(secret_dir, config)
        .map_err(|err| (err.exit(), err.to_string()))?;
    check_socket_parent(socket_path)?;
    if let Ok(meta) = std::fs::symlink_metadata(socket_path) {
        if meta.file_type().is_socket() {
            std::fs::remove_file(socket_path)
                .map_err(|e| (5u8, format!("cannot remove stale unix socket {:?}: {e}", socket_path)))?;
        } else {
            return Err((
                5u8,
                format!("refusing to overwrite non-socket path {:?}", socket_path),
            ));
        }
    }
    let listener = std::os::unix::net::UnixListener::bind(socket_path)
        .map_err(|e| (5u8, format!("cannot bind unix socket {:?}: {e}", socket_path)))?;
    // Restrict group access to explicitly provisioned peers. The parent
    // directory was checked before bind to close the pre-chmod exposure window.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(socket_path, std::fs::Permissions::from_mode(0o660))
            .map_err(|e| (8u8, format!("cannot restrict socket permissions {:?}: {e}", socket_path)))?;
    }
    for incoming in listener.incoming() {
        let mut stream = incoming.map_err(|e| (8u8, format!("sealer socket accept failed: {e}")))?;
        // A failed response may leave the client's commit outcome uncertain;
        // the durable journal remains authoritative for idempotent retries.
        if let Err(e) = engine.serve_connection(&mut stream) {
            eprintln!("sealer connection closed without a complete response: {e}");
        }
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

#[cfg(all(test, unix))]
mod socket_security_tests {
    use super::check_socket_parent;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    fn temporary_directory(label: &str) -> PathBuf {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("fconc-sealer-{label}-{}-{id}", std::process::id()));
        std::fs::create_dir(&dir).expect("create fixture directory");
        dir
    }

    #[test]
    fn private_and_group_only_parents_are_allowed() {
        let dir = temporary_directory("private");
        for mode in [0o700, 0o750, 0o770] {
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(mode)).unwrap();
            assert!(check_socket_parent(&dir.join("sealer.sock")).is_ok());
        }
        std::fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn world_accessible_parents_are_refused() {
        let dir = temporary_directory("world");
        for mode in [0o701, 0o704, 0o705, 0o755, 0o777] {
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(mode)).unwrap();
            let err = check_socket_parent(&dir.join("sealer.sock")).unwrap_err();
            assert_eq!(err.0, 8);
        }
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn symlinked_parent_is_refused_even_when_target_is_private() {
        let dir = temporary_directory("link");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        let link = dir.join("alias");
        std::os::unix::fs::symlink(&dir, &link).unwrap();
        assert_eq!(check_socket_parent(&link.join("sealer.sock")).unwrap_err().0, 8);
        std::fs::remove_file(link).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
