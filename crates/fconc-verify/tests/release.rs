//! The `release` command on real files: it hashes the released file, and it takes its gates from the registry.

use fconc_core::gaterec::json::Json;
use fconc_core::sha256::sha256;
use fconc_verify::release::RequiredGates;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

struct Directory(PathBuf);

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Directory {
    fn write(&self, name: &str, bytes: &[u8]) -> String {
        let path = self.0.join(name);
        fs::write(&path, bytes).unwrap();
        path.to_str().unwrap().to_owned()
    }
}

fn run(args: &[&str], expected_exit: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc-verify")).args(args).output().unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(expected_exit), "{args:?}\n{stdout}");
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    Json::parse(stdout.trim()).unwrap()
}

fn receipt(own: (&str, Json)) -> String {
    let hash = |digit: &str| Json::Str(digit.repeat(64));
    let runner = Json::obj(vec![("class", Json::str("Undeclared"))]);
    Json::obj(vec![
        ("source_commit", Json::str("d080f1a")),
        ("toolchain_hash", hash("1")),
        ("closure_digest", hash("2")),
        ("numeric_profile_digest", hash("3")),
        own,
        ("runner", runner),
        ("authors", Json::Arr(Vec::new())),
    ])
    .encode()
}

fn passed(gates: &BTreeSet<String>) -> String {
    receipt(("passed_gates", Json::Arr(gates.iter().map(|gate| Json::str(gate)).collect())))
}

/// A file that the real `minisign` signed, with the key of that signature and with another one.
#[test]
fn a_signature_is_checked_with_the_key_that_the_caller_names() {
    let fixture = |name: &str| format!("{}/../../fixtures/release/{name}", env!("CARGO_MANIFEST_DIR"));
    let (key, other) = (fixture("test-key.pub"), fixture("other-key.pub"));
    let (signature, file) = (fixture("signed.txt.minisig"), fixture("signed.txt"));
    let good = run(&["signature", &key, &signature, &file], 0);
    assert_eq!(good.get("key"), Some(&Json::str("0E537D3C91E46F25")));
    assert_eq!(good.get("trusted_comment"), Some(&Json::str("fconc test signature")));
    for (key, signature, file) in [
        (&other, &signature, &file),
        (&key, &signature, &other),
        (&key, &fixture("legacy.minisig"), &file),
        (&key, &file, &file),
    ] {
        let refused = run(&["signature", key, signature, file], 8);
        assert_eq!(refused.get("refusal"), Some(&Json::str("FCONC-REF-526")));
    }
    // A key that cannot be read is no foreign release, an absent file is no verdict, and three names are needed.
    assert_eq!(run(&["signature", &signature, &signature, &file], 8).get("refusal"), Some(&Json::Null));
    run(&["signature", &key, &signature, &fixture("absent")], 5);
    run(&["signature", &key, &signature], 2);
}

#[test]
fn release_hashes_the_file_and_needs_every_gate_of_the_milestone() {
    let dir = Directory(std::env::temp_dir().join(format!("fconc-release-verify-{}", std::process::id())));
    fs::create_dir(&dir.0).unwrap();
    // The verifier itself stands in for the released program: a real binary of some megabytes.
    let program = fs::read(env!("CARGO_BIN_EXE_fconc-verify")).unwrap();
    let digest: String = sha256(&program).iter().map(|byte| format!("{byte:02x}")).collect();
    let required = RequiredGates::current().unwrap();
    // The list is the registry's: every id with a leg in force now, which M0 has more than fifty of.
    assert_eq!(required.milestone, "M0");
    assert!(required.gates.len() > 50 && required.gates.contains("GATE-HEAD-GREEN-01"), "{required:?}");

    let file = dir.write("fconc", &program);
    let release = dir.write("release.json", receipt(("artifact_sha256", Json::str(&digest))).as_bytes());
    let full = dir.write("qualification.json", passed(&required.gates).as_bytes());

    let good = run(&["release", &full, &release, &file], 0);
    assert_eq!(good.get("verified"), Some(&Json::Bool(true)));
    assert_eq!(good.get("artifact_sha256"), Some(&Json::str(&digest)));
    assert_eq!(good.get("gates_required"), Some(&Json::Str(required.gates.len().to_string())));

    // One changed bit in the file.
    let mut changed = program.clone();
    *changed.last_mut().unwrap() ^= 1;
    let changed = dir.write("fconc-changed", &changed);
    let refused = run(&["release", &full, &release, &changed], 8);
    assert_eq!(refused.get("refusal"), Some(&Json::str("FCONC-REF-222")));

    // A receipt that names no gate, and one that lacks a single gate, with no gate named on the command line.
    let mut one_short = required.gates.clone();
    one_short.remove("GATE-HEAD-GREEN-01");
    for gates in [BTreeSet::new(), one_short] {
        let short = dir.write("short.json", passed(&gates).as_bytes());
        let refused = run(&["release", &short, &release, &file], 8);
        assert_eq!(refused.get("refusal"), Some(&Json::str("FCONC-REF-527")));
        let Some(Json::Str(why)) = refused.get("error") else { panic!("{refused:?}") };
        assert!(why.contains("GATE-HEAD-GREEN-01"), "{why}");
    }
    // A gate can be added, not removed; a revoked file and a missing one refuse; the file is not optional.
    let extra = run(&["release", &full, &release, &file, "GATE-NOT-RUN-01"], 8);
    assert_eq!(extra.get("refusal"), Some(&Json::str("FCONC-REF-527")));
    let revoked = dir.write("revoked.txt", format!("# withdrawn\n{digest}\n").as_bytes());
    let revoked = run(&["release", &full, &release, &file, "--revocations", &revoked], 8);
    assert_eq!(revoked.get("refusal"), Some(&Json::str("FCONC-REF-526")));
    run(&["release", &full, &release, dir.0.join("absent").to_str().unwrap()], 5);
    run(&["release", &full, &release], 2);
}
