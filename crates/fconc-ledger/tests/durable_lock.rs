//! Keep the fork/exec lock probe in its own integration-test process.
//!
//! A child can briefly inherit other threads' locked file descriptions between
//! fork and exec, keeping those locks alive after their parent handles close.
//! Sharing this process with reopen tests would introduce unrelated lock races.

use fconc_core::refusal::RefusalCode;
use fconc_ledger::durable::DurableJournal;
use fconc_ledger::journal::CellId;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct TestDirectory(PathBuf);

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, at: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for child in fs::read_dir(at).unwrap() {
            let path = child.unwrap().path();
            if path.is_dir() {
                visit(root, &path, files);
            } else {
                files.insert(path.strip_prefix(root).unwrap().to_path_buf(), fs::read(path).unwrap());
            }
        }
    }
    let mut files = BTreeMap::new();
    visit(root, root, &mut files);
    files
}

#[test]
fn separate_process_cannot_acquire_an_active_cell() {
    if let Some(path) = std::env::var_os("FCONC_DURABLE_LOCK_PROBE") {
        let error = DurableJournal::open(PathBuf::from(path)).unwrap_err();
        assert_eq!(error.refusal(), Some(RefusalCode::WriterFenced));
        assert_eq!(error.exit(), 6);
        return;
    }
    let directory = TestDirectory(std::env::temp_dir().join(format!("fconc-lock-{}", std::process::id())));
    let disk = DurableJournal::create(&directory.0, CellId::MIN).unwrap();
    let checkpoint = disk.checkpoint().unwrap();
    let before = snapshot(&directory.0);
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "separate_process_cannot_acquire_an_active_cell", "--nocapture"])
        .env("FCONC_DURABLE_LOCK_PROBE", &directory.0)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(snapshot(&directory.0), before);
    drop(disk);
    assert!(directory.0.join("writer.lock").is_file());
    let reopened = DurableJournal::open(&directory.0).unwrap();
    assert_eq!(reopened.checkpoint().unwrap(), checkpoint);
}
