//! `fconc mirror` against the real source registry and the real archive.

use fconc_core::gaterec::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

const REGISTRY: &str = include_str!("../../../registries/sources.toml");
const MANIFEST: &str = include_str!("../../../archive/first-print/MANIFEST.jsonl");

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run(args: &[&str], expected: i32) -> Json {
    let output = Command::new(env!("CARGO_BIN_EXE_fconc")).arg("mirror").args(args).output().unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    let raw = String::from_utf8(output.stdout).unwrap();
    fconc_wire::decode::decode_envelope(raw.trim()).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{raw}");
    Json::parse(raw.trim()).unwrap()
}

fn field<'a>(value: &'a Json, key: &str) -> &'a Json {
    value.get(key).unwrap_or_else(|| panic!("missing {key}: {}", value.encode()))
}

fn items(value: &Json) -> &[Json] {
    let Json::Arr(values) = value else { panic!("array expected") };
    values
}

fn text(value: &Json) -> &str {
    let Json::Str(value) = value else { panic!("string expected") };
    value
}

fn number(value: &Json) -> u64 {
    text(value).parse().unwrap()
}

/// The manifest's rows that name a file, each with its store.
fn listed() -> Vec<(Json, bool)> {
    let rows = MANIFEST.lines().map(|line| Json::parse(line).unwrap());
    rows.filter(|row| matches!(row.get("path"), Some(Json::Str(_))))
        .map(|row| {
            let local = text(field(&row, "store")) == "local";
            (row, local)
        })
        .collect()
}

fn refusal(response: &Json) -> (&str, &str) {
    let refusal = field(response, "refusal");
    (text(field(refusal, "code")), text(field(refusal, "what")))
}

#[test]
fn the_catalog_lists_every_source_with_what_the_archive_holds() {
    let response = run(&["catalog"], 0);
    let data = field(&response, "data");
    let sources = items(field(data, "sources"));
    assert_eq!(sources.len(), REGISTRY.lines().filter(|line| line.trim() == "[[source]]").count());
    assert_eq!(number(field(data, "sources_in_registry")), sources.len() as u64);
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
    let source = |id: &str| sources.iter().find(|row| text(field(row, "source_id")) == id).unwrap();
    // The cement workbooks were fetched under the source's own id, the price files under a label of nine.
    for (id, name) in [("USGS-14", "USGS-14"), ("BLS-03", "BLS-01..08,14")] {
        let fetched = |row: &&(Json, bool)| {
            text(field(&row.0, "source_id")) == name && text(field(&row.0, "schema")) == "first-print-capture/1"
        };
        let expected = listed().iter().filter(fetched).count();
        assert!(expected > 0);
        assert_eq!(number(field(field(source(id), "held"), "files")), expected as u64, "{id}");
    }
    let held = field(source("EPA-01"), "held");
    assert_eq!((number(field(held, "files")), number(field(held, "lost"))), (2, 1));
    let rights = field(source("DOT-TN"), "rights");
    assert_eq!(text(field(rights, "CommercialAnalysis")), "Unknown");

    let family = run(&["catalog", "--family", "USGS-MIS"], 0);
    assert_eq!(items(field(field(&family, "data"), "sources")).len(), 2);
    run(&["catalog", "--family", "NOPE"], 2);
}

#[test]
fn rights_come_with_the_publishers_words() {
    let ask = |source: &str, op: &str| run(&["rights", "--source", source, "--op", op], 0);
    let response = ask("USGS-14", "CommercialAnalysis");
    let data = field(&response, "data");
    assert_eq!(field(data, "allowed"), &Json::Bool(true));
    let granting: Vec<&Json> =
        items(field(data, "quotes")).iter().filter(|quote| field(quote, "grants_this") == &Json::Bool(true)).collect();
    assert!(!granting.is_empty());
    for quote in granting {
        assert!(REGISTRY.contains(text(field(quote, "quote"))));
        assert!(repo().join(text(field(quote, "page_file"))).is_file());
    }

    // OpenStreetMap's share-alike term binds a database made from it.
    let response = ask("IND-11", "RedistributeDerivedDatabase");
    let data = field(&response, "data");
    assert_eq!((field(data, "allowed"), text(field(data, "right"))), (&Json::Bool(true), "GrantedWith"));
    assert!(items(field(data, "obligations")).contains(&Json::str("ShareAlikeOdbl")));

    // Tennessee's terms do not say, so the answer is no.
    let response = ask("DOT-TN", "CommercialAnalysis");
    let data = field(&response, "data");
    assert_eq!((field(data, "allowed"), text(field(data, "right"))), (&Json::Bool(false), "Unknown"));
    assert!(items(field(data, "quotes")).iter().all(|quote| field(quote, "grants_this") == &Json::Bool(false)));

    let response = ask("BLS-01..08,14", "Access");
    let data = field(&response, "data");
    assert_eq!((items(field(data, "sources")).len(), text(field(data, "right"))), (9, "Granted"));
    assert!(items(field(data, "obligations")).is_empty());
}

#[test]
fn an_unknown_source_is_refused_and_an_unknown_use_is_a_usage_error() {
    let response = run(&["rights", "--source", "USGS-999", "--op", "Access"], 3);
    assert_eq!(refusal(&response).0, "FCONC-REF-250");
    run(&["rights", "--source", "USGS-14", "--op", "Sell"], 2);
    run(&["rights", "--source", "USGS-14"], 2);
}

fn clocks(source: &str, at: &str) -> Vec<Json> {
    items(field(field(&run(&["clocks", "--source", source, "--at", at], 0), "data"), "files")).to_vec()
}

/// The one file captured at a time that begins with `captured`, with `part` in its address.
fn one<'a>(files: &'a [Json], captured: &str, part: &str) -> &'a Json {
    let named = |file: &&Json| {
        text(field(file, "captured")).starts_with(captured)
            && matches!(field(file, "url"), Json::Str(url) if url.contains(part))
    };
    let found: Vec<&Json> = files.iter().filter(named).collect();
    assert_eq!(found.len(), 1, "{captured} {part}");
    found[0]
}

/// What the answer says of that file at the time asked about.
fn state(files: &[Json], captured: &str, part: &str) -> String {
    text(field(one(files, captured, part), "at_that_time")).to_owned()
}

#[test]
fn a_file_is_in_hand_from_its_capture_on() {
    let at = "2026-12-06T04:48:40Z";
    let response = run(&["clocks", "--at", at], 0);
    let data = field(&response, "data");
    let files = items(field(data, "files"));
    assert_eq!(files.len(), MANIFEST.lines().count());
    assert_eq!(field(field(&response, "anchor"), "as_of"), field(data, "last_evidence_us"));
    // The manifest also has each capture's time as a number, which the command doesn't read.
    let captured: Vec<(String, i128)> = MANIFEST
        .lines()
        .map(|line| Json::parse(line).unwrap())
        .filter_map(|row| match (row.get("captured_unix_us"), row.get("path")) {
            (Some(Json::Int(us)), Some(Json::Str(_))) => Some((text(field(&row, "captured_at")).to_owned(), *us)),
            _ => None,
        })
        .collect();
    assert!(captured.len() > 30);
    let then = 1_796_532_520_000_000;
    assert!(captured.iter().any(|(_, us)| *us <= then) && captured.iter().any(|(_, us)| *us > then));
    for (stamp, us) in captured {
        let file = files.iter().find(|file| text(field(file, "captured")) == stamp).unwrap();
        assert_eq!(text(field(file, "at_that_time")) == "InHand", us <= then, "{stamp}");
    }
    // A date without a time counts from the end of its day.
    let end = |stamp: &str| if stamp.len() == 10 { format!("{stamp}T24") } else { stamp.to_owned() };
    let stamps: Vec<String> = files.iter().map(|file| end(text(field(file, "captured")))).collect();
    assert!(stamps.is_sorted(), "{stamps:?}");
    // Failed fetches brought nothing that anybody could have had.
    let failed: Vec<&Json> = files.iter().filter(|file| text(field(file, "kind")) == "FailedFetch").collect();
    assert!(!failed.is_empty());
    assert!(failed.iter().all(|file| field(file, "at_that_time") == &Json::Null && field(file, "path") == &Json::Null));
    assert_eq!(files.iter().filter(|file| field(file, "lost") == &Json::Bool(true)).count(), 1);
    // Without a time there is no answer about one.
    let all = run(&["clocks"], 0);
    let all = items(field(field(&all, "data"), "files"));
    assert!(all.len() == files.len() && all.iter().all(|file| field(file, "at_that_time") == &Json::Null));
}

#[test]
fn what_a_forecaster_could_have_had_is_told_from_what_came_later() {
    // USGS changed the August workbook last on 13 November; its page is made anew for each visit.
    let files = clocks("USGS-14", "2026-12-01T00:00:00Z");
    let first = one(&files, "2026-11-30", "mis-202608-cemen.xlsx");
    let second = one(&files, "2026-12-06", "mis-202608-cemen.xlsx");
    let page = one(&files, "2026-12-06", "cement-statistics");
    let states = [first, second, page].map(|file| text(field(file, "at_that_time")));
    assert_eq!(states, ["InHand", "SameBytesOnline", "ChangedSince"]);
    // The capture of 6 December recorded the period; the one of 30 November did not, so it was read from the file.
    for (file, place) in [(first, Json::str("the workbook's title")), (second, Json::Null)] {
        assert_eq!(field(file, "covers"), &Json::str("2026-08"));
        assert_eq!(field(file, "covers_from"), &place);
        assert_eq!(text(field(file, "last_changed")), "2026-11-13T16:15:40Z");
    }
    // A page of links covers no period, and the answer says so.
    assert_eq!(field(page, "covers"), &Json::Null);
    assert!(text(field(page, "covers_from")).contains("covers no period"));
    let all = clocks("MSHA-02", "2026-12-02T00:00:00Z");
    let hours = all.iter().find(|file| text(field(file, "kind")) == "Fetch").unwrap();
    assert_eq!(field(hours, "covers"), &Json::str("2000-Q1/2026-Q3"));
    assert!(text(field(hours, "covers_from")).contains("CAL_QTR"));
    // EPA's registry was changed on the server a week after its last entry.
    let all = clocks("EPA-01", "2026-12-23T00:00:00Z");
    let facilities = all.iter().find(|file| field(file, "lost") == &Json::Bool(false)).unwrap();
    assert_eq!(field(facilities, "covers"), &Json::str("../2026-11-30"));
    assert_eq!(text(field(facilities, "last_changed")), "2026-12-08T14:26:55Z");

    // The PPI for October came out on 13 November and the one for November on 15 December.
    let files = clocks("BLS-03", "2026-12-01T00:00:00Z");
    assert_eq!(state(&files, "2026-12-06", "ppi_11132026.htm"), "FetchedLater");
    assert_eq!(state(&files, "2026-12-22", "timeseries"), "NotYetPublished");
    let files = clocks("BLS-03", "2026-12-15T13:30:00Z");
    assert_eq!(state(&files, "2026-12-22", "timeseries"), "FetchedLater");

    // For two of these four series no release time is recorded, so nothing is said.
    let files = clocks("CA-01", "2026-12-10T00:00:00Z");
    assert_eq!(state(&files, "2026-12-22", "getData"), "NotRecorded");

    // A sample with a date and no time counts from the end of that day.
    for (at, expected) in [("2026-11-28T12:00:00Z", "NotRecorded"), ("2026-11-29T00:00:00Z", "InHand")] {
        assert_eq!(state(&clocks("BLS-01", at), "2026-11-28", "WPU1322"), expected);
    }

    // A label brings in what was fetched under one of its members, and the other way round.
    let (member, label) = (clocks("BLS-01", "2026-12-01T00:00:00Z"), clocks("BLS-01..08,14", "2026-12-01T00:00:00Z"));
    assert_eq!(member, label);

    let response = run(&["clocks", "--source", "USGS-999"], 3);
    assert_eq!(refusal(&response).0, "FCONC-REF-250");
    for bad in
        ["2026-12-01", "2026-12-01T00:00:00+01:00", "yesterday", "300000-01-01T00:00:00Z", "2026-02-31T00:00:00Z"]
    {
        run(&["clocks", "--at", bad], 2);
    }
}

#[test]
fn the_files_in_the_repository_are_the_ones_that_were_captured() {
    let repo = repo();
    let response = run(&["verify", "--repo", repo.to_str().unwrap()], 4);
    let data = field(&response, "data");
    let here = listed().iter().filter(|(_, local)| !local).count() as u64;
    assert!(here > 30);
    assert_eq!(number(field(data, "good")), here);
    let elsewhere = listed().len() as u64 - here;
    assert_eq!(number(field(data, "not_checked")) + number(field(data, "lost")), elsewhere);
    assert!(text(field(data, "degraded_reason")).contains("--objects"));
}

/// A checkout with one file in the repository and one in the object store.
struct Archive {
    root: PathBuf,
}

impl Archive {
    const DIGEST: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("fconc-mirror-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let archive = Self { root };
        archive.write(&format!("objects/{}/far.txt", Self::DIGEST), "hello");
        archive.write("archive/first-print/near.txt", "hello");
        archive.write("archive/first-print/losses.jsonl", "");
        archive.list("archive/first-print/near.txt");
        archive
    }

    fn write(&self, path: &str, body: &str) {
        let path = self.root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }

    /// A manifest with a file at `near` in the repository and one in the store.
    fn list(&self, near: &str) {
        let row = |path: &str, store: &str| {
            format!(
                r#"{{"schema":"first-print-capture/1","source_id":"USGS-14","captured_at":"2026-12-01T00:00:00Z","path":"{path}","store":"{store}","bytes":5,"sha256":"{}"}}"#,
                Self::DIGEST
            )
        };
        let far = format!("objects/{}/far.txt", Self::DIGEST);
        self.write("archive/first-print/MANIFEST.jsonl", &format!("{}\n{}\n", row(near, "repo"), row(&far, "local")));
    }

    fn verify(&self, objects: bool, expected: i32) -> Json {
        let store = self.root.join("objects");
        let mut args = vec!["verify", "--repo", self.root.to_str().unwrap()];
        if objects {
            args.extend(["--objects", store.to_str().unwrap()]);
        }
        run(&args, expected)
    }
}

impl Drop for Archive {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn a_missing_a_changed_and_a_lost_file_are_told_apart() {
    let archive = Archive::new("states");
    let far = format!("objects/{}/far.txt", Archive::DIGEST);
    assert_eq!(number(field(field(&archive.verify(true, 0), "data"), "good")), 2);
    assert_eq!(number(field(field(&archive.verify(false, 4), "data"), "not_checked")), 1);

    // Another text of the same length, then one of another length.
    for body in ["hellO", "hello, all"] {
        archive.write("archive/first-print/near.txt", body);
        let response = archive.verify(true, 8);
        let (code, what) = refusal(&response);
        assert!(code == "FCONC-REF-222" && what.contains("near.txt") && !what.contains("far.txt"), "{what}");
    }

    std::fs::remove_file(archive.root.join(&far)).unwrap();
    let response = archive.verify(true, 8);
    let (code, what) = refusal(&response);
    assert!(code == "FCONC-REF-272" && what.contains("near.txt") && what.contains("far.txt"), "{what}");

    archive.write("archive/first-print/near.txt", "hello");
    let loss = format!(r#"{{"sha256":"{}","cause":"The disk was wiped."}}"#, Archive::DIGEST);
    archive.write("archive/first-print/losses.jsonl", &loss);
    let response = archive.verify(true, 0);
    let data = field(&response, "data");
    assert_eq!((number(field(data, "good")), number(field(data, "lost"))), (1, 1));
}

#[test]
fn a_manifest_that_points_outside_the_checkout_is_not_followed() {
    let archive = Archive::new("outside");
    for path in ["../near.txt", "/etc/hosts", "archive/../../near.txt"] {
        archive.list(path);
        archive.verify(true, 8);
    }
    archive.write("archive/first-print/MANIFEST.jsonl", "{}\n");
    archive.verify(true, 8);
    std::fs::remove_file(archive.root.join("archive/first-print/MANIFEST.jsonl")).unwrap();
    archive.verify(true, 5);
}
