//! GATE-DATA-02 over the real manifest and the periods read from its files, and each way it must fail.

use std::path::{Path, PathBuf};

use xtask::mirror_gate::{CORE, MANIFEST, PERIODS, SCRIPT, TESTS, check_mirror};
use xtask::plants_gate::run_script;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn failures(run: &xtask::CheckRun) -> Vec<(&str, &str)> {
    run.violations.iter().map(|v| (v.name, v.detail.as_str())).collect()
}

/// The text with every `from` replaced, which must be there.
fn altered(text: &[u8], from: &str, to: &str) -> Vec<u8> {
    let written = String::from_utf8(text.to_vec()).unwrap();
    let changed = written.replace(from, to);
    assert_ne!(changed, written);
    changed.into_bytes()
}

#[test]
fn every_core_source_has_both_dates_and_every_planted_failure_is_named() {
    let periods = std::fs::read(root().join(PERIODS)).unwrap();
    let manifest = std::fs::read(root().join(MANIFEST)).unwrap();
    let rebuild = run_script(&root(), &[SCRIPT, "--check"]);
    let tests = run_script(&root(), &[TESTS]);
    let tool = |body: &str| vec![("tools/week1/capture.py".to_owned(), body.to_owned())];
    let check = |manifest: &[u8], body: &str| check_mirror(&rebuild, &tests, &periods, manifest, &tool(body));

    let run = check(&manifest, "https://www.usgs.gov/");
    assert_eq!(failures(&run), []);
    assert_eq!(run.exit(), 0);
    assert_eq!(run.steps.len(), CORE.len() + 1);

    // MSHA's files are dated only by their server, and say their period only in the table.
    let undated = altered(&manifest, "\"last_modified\": \"Tue, 01 Dec 2026 13:23:55 GMT\"", "\"last_modified\": null");
    assert_eq!(failures(&check(&undated, "")), [("SourceWithoutBothDates", "MSHA-02")]);
    let without = altered(&periods, "\"covers\": \"2000-Q1/2026-Q3\"", "\"covers\": null");
    let run = check_mirror(&rebuild, &tests, &without, &manifest, &tool(""));
    let named: Vec<&str> = run.violations.iter().map(|v| v.name).collect();
    assert_eq!(named, ["TableNotRebuilt", "SourceWithoutBothDates"]);

    let failed = "\"fetch_outcome\": \"QueryOrApiFailure\"";
    let vague = altered(&manifest, failed, "\"fetch_outcome\": \"Empty\"");
    let run = check(&vague, "");
    assert_eq!(run.violations.len(), String::from_utf8_lossy(&manifest).matches(failed).count());
    assert!(run.violations.iter().all(|v| v.name == "AnswerNotClassified"));

    let forbidden = "https://waterservices.usgs.gov/NWIS/iv/";
    assert_eq!(failures(&check(&manifest, forbidden)), [("ForbiddenService", "tools/week1/capture.py names nwis")]);
    let page = "https://www.usgs.gov/centers/national-minerals-information-center/cement-statistics-and-information";
    let moved = altered(&manifest, page, "https://hifld-geoplatform.example/cement");
    let run = check(&moved, "");
    assert!(!run.violations.is_empty() && run.violations.iter().all(|v| v.name == "ForbiddenService"));

    // Neither a key nor a user name may stand in an address, and the report doesn't repeat the key.
    for (address, name) in [
        ("https://api.example/data?get=CEMENT&KEY=0f3a", "key"),
        ("https://api.example/data?registrationKey=0f3a&year=2026", "registrationkey"),
        ("https://api.example/data?year=2026&access_token=0f3a", "access_token"),
        ("https://me:0f3a@api.example/data", "a user name"),
    ] {
        let run = check(&altered(&manifest, page, address), "");
        assert!(!run.violations.is_empty(), "{address}");
        for violation in &run.violations {
            assert_eq!(violation.name, "KeyInAddress", "{address}");
            assert!(violation.detail.ends_with(&format!(": {name}")), "{}", violation.detail);
            assert!(!violation.detail.contains("0f3a"));
        }
    }
    // A key's name in the path or after the question mark as a value is none.
    for address in
        ["https://api.example/keys/token.csv", "https://api.example/data?column=key", "https://a.example/@me"]
    {
        assert_eq!(failures(&check(&altered(&manifest, page, address), "")), [], "{address}");
    }

    let run = check(&manifest[..manifest.len() - 40], "");
    assert_eq!(run.violations.iter().map(|v| v.name).collect::<Vec<_>>(), ["ManifestUnreadable"]);
    let fewer = Ok("Ran 7 tests in 1.0s\n\nOK (skipped=2)\n".to_owned());
    let run = check_mirror(&rebuild, &fewer, &periods, &manifest, &tool(""));
    assert_eq!(run.violations.iter().map(|v| v.name).collect::<Vec<_>>(), ["TestsDidNotRun"]);
}
