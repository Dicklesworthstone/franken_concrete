//! Standalone `fconc-sealer` binary (`ADR-GYM-02`, `INV-P1`).

use fconc_core::blake3::hash_bytes;
use fconc_core::gaterec::json::Json;
use fconc_sealer::ipc::{DurableSealer, drop_dir, prove, send_request, serve as serve_clients};
use fconc_sealer::separation::share;
use fconc_sealer::{SealerConfig, verify_secret_dir_permissions, verify_secret_file_permissions};
use std::convert::Infallible;
use std::path::Path;
use std::process::ExitCode;

/// How long a result is held back after its admission, and what it is charged, unless `--horizon-us` says otherwise.
const HORIZON_US: u64 = 300_000_000;

fn check_socket_parent(socket_path: &Path) -> Result<(), (u8, String)> {
    use std::os::unix::fs::PermissionsExt;

    let parent = socket_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| (8u8, "socket path must have an explicit parent directory".to_owned()))?;
    let meta = std::fs::symlink_metadata(parent)
        .map_err(|e| (8u8, format!("cannot inspect socket parent {:?}: {e}", parent)))?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err((8u8, format!("socket parent {:?} must be a real directory", parent)));
    }
    // A world-searchable parent permits an unrelated local user to reach a newly bound socket before any post-bind
    // chmod can take effect. A client who may write in it can put another program in the sealer's place.
    if meta.permissions().mode() & 0o027 != 0 {
        return Err((8u8, format!("socket parent {parent:?} must be closed to others, and to writing by its group")));
    }
    Ok(())
}

fn serve(socket_path: &Path, secret_dir: &Path, horizon_us: u64) -> Result<Infallible, (u8, String)> {
    use std::os::unix::fs::FileTypeExt;

    // Verify directory and key-file custody BEFORE reading any secret material (code 601, exit 7).
    verify_secret_dir_permissions(secret_dir).map_err(|e| (e.exit, e.to_string()))?;
    let secret_file = secret_dir.join("sealer.key");
    verify_secret_file_permissions(&secret_file).map_err(|e| (e.exit, e.to_string()))?;
    let key_meta =
        std::fs::symlink_metadata(&secret_file).map_err(|e| (5u8, format!("cannot stat sealer.key: {e}")))?;
    if key_meta.len() == 0 || key_meta.len() > 65_536 {
        return Err((7u8, format!("sealer.key inside {:?} must be 1..=65536 bytes", secret_dir)));
    }
    let bytes = std::fs::read(&secret_file).map_err(|e| (5u8, format!("cannot read sealer.key: {e}")))?;
    if bytes.is_empty() || bytes.len() > 65_536 {
        return Err((7u8, format!("sealer.key inside {:?} must be 1..=65536 bytes", secret_dir)));
    }
    let secret = *hash_bytes(&bytes).as_bytes();
    let config = SealerConfig::from_secret_dir(secret_dir, secret, horizon_us).map_err(|e| (e.exit, e.to_string()))?;
    check_socket_parent(socket_path)?;
    let service =
        DurableSealer::open(secret_dir, &drop_dir(socket_path), config).map_err(|err| (err.exit(), err.to_string()))?;
    if let Ok(meta) = std::fs::symlink_metadata(socket_path) {
        if meta.file_type().is_socket() {
            std::fs::remove_file(socket_path)
                .map_err(|e| (5u8, format!("cannot remove stale unix socket {:?}: {e}", socket_path)))?;
        } else {
            return Err((5u8, format!("refusing to overwrite non-socket path {:?}", socket_path)));
        }
    }
    let listener = std::os::unix::net::UnixListener::bind(socket_path)
        .map_err(|e| (5u8, format!("cannot bind unix socket {:?}: {e}", socket_path)))?;
    // Restrict group access to explicitly provisioned peers. The parent
    // directory was checked before bind to close the pre-chmod exposure window.
    share(socket_path, 0o660).map_err(|e| (8u8, format!("cannot share the socket {socket_path:?}: {e}")))?;
    Err((8, format!("sealer socket accept failed: {}", serve_clients(&listener, service))))
}

/// The sealer's status, with this process's user measured by it.
fn status(socket_path: &Path) -> std::io::Result<String> {
    let proof = prove(socket_path)?;
    send_request(socket_path, &format!(r#"{{"op":"status","token":"{}"}}"#, proof.token))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let run = |socket: &str, dir: &str, horizon_us: u64| {
        let Err((exit, msg)) = serve(Path::new(socket), Path::new(dir), horizon_us);
        eprintln!("{}", Json::obj(vec![("ok", Json::Bool(false)), ("error", Json::str(&msg))]).encode());
        ExitCode::from(exit)
    };
    match words.as_slice() {
        ["serve", "--socket", socket, "--secret-dir", dir] => run(socket, dir, HORIZON_US),
        ["serve", "--socket", socket, "--secret-dir", dir, "--horizon-us", us] => match us.parse() {
            Ok(horizon_us) => run(socket, dir, horizon_us),
            Err(_) => usage(),
        },
        ["status", "--socket", socket] => match status(Path::new(socket)) {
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
        _ => usage(),
    }
}

fn usage() -> ExitCode {
    eprintln!(
        "usage: fconc-sealer <serve --socket PATH --secret-dir DIR [--horizon-us N] | status --socket PATH>\n\
         The sealer itself measures whether a client is another user; no option sets that."
    );
    ExitCode::from(2)
}

#[cfg(test)]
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
        for mode in [0o700, 0o710, 0o750] {
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(mode)).unwrap();
            assert!(check_socket_parent(&dir.join("sealer.sock")).is_ok());
        }
        std::fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn parents_that_others_may_enter_or_the_group_may_change_are_refused() {
        let dir = temporary_directory("world");
        for mode in [0o701, 0o704, 0o705, 0o755, 0o777, 0o770, 0o720] {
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
