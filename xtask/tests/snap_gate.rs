//! `check-snap` (GATE-SNAP-01, in part) over the committed fly ash, cement market, trends, bid and air tables, and
//! each way it must fail.

use std::path::{Path, PathBuf};

use fconc_core::det::ToolchainPin;
use fconc_core::gaterec::harness::GateSpec;
use xtask::plants_gate::run_script;
use xtask::snap_gate::{AIR_BUILDER, AIR_TABLE, AIR_TESTS, check_air};
use xtask::snap_gate::{BIDS_BUILDER, BIDS_TABLE, BIDS_TESTS, check_bids};
use xtask::snap_gate::{BUILDER, TABLE, TESTS, check_snap, together};
use xtask::snap_gate::{MARKET_BUILDER, MARKET_TABLE, MARKET_TESTS, check_market};
use xtask::snap_gate::{TRENDS_BUILDER, TRENDS_TABLE, TRENDS_TESTS, check_trends};
use xtask::write_record;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn failures(run: &xtask::CheckRun) -> Vec<&str> {
    run.violations.iter().map(|v| v.name).collect()
}

/// Each table's check counts its `tests`, and a record refuses a name that comes twice.
#[test]
fn the_five_checks_fit_in_one_record() {
    let table = |path: &str| std::fs::read(root().join(path)).unwrap();
    let (built, ran) = (Ok(String::new()), Ok("Ran 99 tests in 1.0s\n\nOK\n".to_owned()));
    let run = together([
        ("ash", check_snap(&built, &ran, &table(TABLE))),
        ("market", check_market(&built, &ran, &table(MARKET_TABLE))),
        ("trends", check_trends(&built, &ran, &table(TRENDS_TABLE))),
        ("bids", check_bids(&built, &ran, &table(BIDS_TABLE))),
        ("air", check_air(&built, &ran, &table(AIR_TABLE))),
    ]);
    // Nothing was rebuilt here, and that is all that is wrong.
    assert_eq!(failures(&run), ["TableNotRebuilt"; 5]);
    let spec = GateSpec {
        gate: "GATE-SNAP-01".to_owned(),
        leg: "M1".to_owned(),
        command: vec!["check-snap".to_owned()],
        toolchain: ToolchainPin::current(),
    };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("snap-one-record");
    let inputs = [("ash".to_owned(), table(TABLE))];
    let out = write_record(&dir, &spec, "check-snap", &inputs, &run).unwrap();
    let counts: Vec<&str> =
        out.record.arithmetic.iter().map(|a| a.name.as_str()).filter(|name| name.ends_with("tests")).collect();
    assert_eq!(counts, ["ash tests", "market tests", "trends tests", "bids tests", "air tests"]);
}

#[test]
fn the_committed_ash_table_passes_and_every_planted_failure_is_named() {
    let table = std::fs::read(root().join(TABLE)).unwrap();
    let rebuild = run_script(&root(), &[BUILDER, "--check"]);
    let tests = run_script(&root(), &[TESTS]);
    let run = check_snap(&rebuild, &tests, &table);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert_eq!(run.exit(), 0);

    let written = String::from_utf8(table.clone()).unwrap();
    let planted = |old: &str, new: &str| {
        let changed = written.replacen(old, new, 1);
        assert_ne!(changed, written, "{old}");
        check_snap(&rebuild, &tests, changed.as_bytes())
    };

    // An empty cell written as a zero leaves every sum as it was; only the rebuild shows it.
    let barry = "\"landfill\":null,\"ponds\":null,\"disposed_offsite\":null,\"sold\":\"31.7\"";
    let zero = barry.replacen("null", "\"0\"", 1);
    assert_eq!(failures(&planted(barry, &zero)), ["TableNotRebuilt"]);

    // A hundred tons more sold at one plant than its state and the nation add up to.
    let run = planted(barry, &barry.replace("31.7", "31.8"));
    assert_eq!(failures(&run), ["TableNotRebuilt", "AshTotalsWrong"]);
    assert_eq!(run.violations[1].detail, "sold: plants Some(109313), states Some(109312), nation Some(109312)");

    // A second decimal, which EIA never gives, is no amount.
    let run = planted(barry, &barry.replace("31.7", "31.70"));
    assert_eq!(failures(&run), ["TableNotRebuilt", "AshRowsWrong", "AshTotalsWrong"]);
    assert!(run.violations[1].detail.contains("without full rows: [\"3\"]"), "{}", run.violations[1].detail);

    // One id written over another.
    let run = planted("\"eia_id\":\"26\"", "\"eia_id\":\"3\"");
    assert_eq!(failures(&run), ["TableNotRebuilt", "AshRowsWrong"]);
    assert!(run.violations[1].detail.contains("206 plants, 205 distinct EIA ids"), "{}", run.violations[1].detail);

    // A file that is no table at all, and a test file that ran too little.
    let run = check_snap(&rebuild, &tests, b"{}\n");
    assert_eq!(failures(&run), ["TableNotRebuilt", "AshRowsWrong", "AshTotalsWrong"]);
    let few = Ok("Ran 16 tests in 1.0s\n\nOK (skipped=3)\n".to_owned());
    assert_eq!(failures(&check_snap(&rebuild, &few, &table)), ["TestsDidNotRun"]);
}

#[test]
fn the_committed_market_table_passes_and_every_planted_failure_is_named() {
    let table = std::fs::read(root().join(MARKET_TABLE)).unwrap();
    let rebuild = run_script(&root(), &[MARKET_BUILDER, "--check"]);
    let tests = run_script(&root(), &[MARKET_TESTS]);
    let run = check_market(&rebuild, &tests, &table);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let said = |name: &str| run.arith.iter().find(|(n, _)| n == name).map(|(_, text)| text.as_str());
    assert_eq!(
        said("market rows"),
        Some("59 destinations in 52 states, 20 months; pass rule: each month a number or withheld")
    );
    assert_eq!(said("market sums"), Some("64 sums agree, the widest gap 494 t"));

    let written = String::from_utf8(table.clone()).unwrap();
    let planted = |old: &str, new: &str| {
        let changed = written.replacen(old, new, 1);
        assert_ne!(changed, written, "{old}");
        check_market(&rebuild, &tests, changed.as_bytes())
    };
    // The clinker that USGS withholds for Puerto Rico, written as zeros: every sum stays, only the rebuild shows it.
    let withheld = format!("[{}]", ["null"; 20].join(","));
    let zeros = format!("[{}]", ["\"0\""; 20].join(","));
    assert_eq!(failures(&planted(&withheld, &zeros)), ["TableNotRebuilt"]);

    // One month of Ohio's portland cement, a ton more than the state adds up to.
    let ohio = r#"{"destination":"Ohio","state":"OH","estimated":[],"portland":["18469""#;
    let run = planted(ohio, &ohio.replace("18469", "18470"));
    assert_eq!(failures(&run), ["TableNotRebuilt", "MarketTotalsWrong"]);
    assert_eq!(run.violations[1].detail, "OH cement: Some(1) t apart, at most 0");

    // A number with a fraction, and a port with a ton too many.
    let run = planted(ohio, &ohio.replace("18469", "18469.5"));
    assert_eq!(failures(&run), ["TableNotRebuilt", "MarketRowsWrong", "MarketTotalsWrong"]);
    assert!(run.violations[1].detail.contains("[\"Ohio portland\"]"), "{}", run.violations[1].detail);
    let run = planted(r#""month":"13158""#, r#""month":"13159""#);
    assert_eq!(failures(&run), ["TableNotRebuilt", "MarketTotalsWrong"]);
    assert_eq!(run.violations[1].detail, "imports by port, month: Some(1) t apart, at most 0");

    let run = check_market(&rebuild, &tests, b"{}\n");
    assert_eq!(failures(&run), ["TableNotRebuilt", "MarketRowsWrong", "MarketTotalsWrong"]);
}

#[test]
fn the_committed_trends_table_passes_and_every_planted_failure_is_named() {
    let table = std::fs::read(root().join(TRENDS_TABLE)).unwrap();
    let rebuild = run_script(&root(), &[TRENDS_BUILDER, "--check"]);
    let tests = run_script(&root(), &[TRENDS_TESTS]);
    let run = check_trends(&rebuild, &tests, &table);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert!(
        run.arith.contains(&("trends sums".to_owned(), "7 sums agree in every month".to_owned())),
        "{:?}",
        run.arith
    );

    let written = String::from_utf8(table.clone()).unwrap();
    let planted = |old: &str, new: &str| {
        let changed = written.replacen(old, new, 1);
        assert_ne!(changed, written, "{old}");
        check_trends(&rebuild, &tests, changed.as_bytes())
    };
    // An index moved by a thousandth: only the rebuild shows it.
    assert_eq!(failures(&planted("\"348.820\"", "\"348.821\"")), ["TableNotRebuilt"]);
    // A withheld month written as zero, and an index without its decimals.
    let run = planted("null,null,null,\"66328\"", "\"0\",null,null,\"66328\"");
    assert_eq!(failures(&run), ["TableNotRebuilt", "TrendsRowsWrong"]);
    assert!(run.violations[1].detail.contains("[\"805430\"]"), "{}", run.violations[1].detail);
    assert_eq!(failures(&planted("\"348.820\"", "\"348\"")), ["TableNotRebuilt", "TrendsRowsWrong"]);
    // A ton too many in the east, and two million dollars too many in the country.
    let run = planted("\"124831\"", "\"124832\"");
    assert_eq!(failures(&run), ["TableNotRebuilt", "TrendsTotalsWrong"]);
    assert_eq!(run.violations[1].detail, "rail: Some(1) apart, at most 0");
    let run = planted("[\"196874\"", "[\"196876\"");
    assert_eq!(failures(&run), ["TableNotRebuilt", "TrendsTotalsWrong"]);

    let run = check_trends(&rebuild, &tests, b"{}\n");
    assert_eq!(failures(&run), ["TableNotRebuilt", "TrendsRowsWrong", "TrendsTotalsWrong"]);
}

#[test]
fn the_committed_bids_table_passes_and_every_planted_failure_is_named() {
    let table = std::fs::read(root().join(BIDS_TABLE)).unwrap();
    let rebuild = run_script(&root(), &[BIDS_BUILDER, "--check"]);
    let tests = run_script(&root(), &[BIDS_TESTS]);
    let run = check_bids(&rebuild, &tests, &table);
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    assert!(run.arith.contains(&("bids sums".to_owned(), "613 sums agree".to_owned())), "{:?}", run.arith);

    let written = String::from_utf8(table.clone()).unwrap();
    let planted = |old: &str, new: &str| {
        let changed = written.replacen(old, new, 1);
        assert_ne!(changed, written, "{old}");
        check_bids(&rebuild, &tests, changed.as_bytes())
    };
    // The first row is the bases of 1993: 19 bids from 60 to 105 dollars, half of them up to 73.
    assert_eq!(failures(&planted("\"median\":\"73.00\"", "\"median\":\"73.01\"")), ["TableNotRebuilt"]);
    let run = planted("\"median\":\"73.00\"", "\"median\":\"173.00\"");
    assert_eq!(failures(&run), ["TableNotRebuilt", "BidsRowsWrong"]);
    assert!(run.violations[1].detail.contains("[\"bases 1993\"]"), "{}", run.violations[1].detail);
    assert_eq!(failures(&planted("\"73.00\"", "\"73\"")), ["TableNotRebuilt", "BidsRowsWrong"]);
    // A bid too many in one group, which is then one too many in all, and a recent bid that is left out.
    let run = planted("\"year\":\"1993\",\"bids\":\"19\"", "\"year\":\"1993\",\"bids\":\"20\"");
    assert_eq!(failures(&run), ["TableNotRebuilt", "BidsTotalsWrong"]);
    assert!(run.violations[1].detail.starts_with("bases 1993 bids: Some(1) apart, at most 0; all bids: "));
    let start = written.find("\"recent\":[[").unwrap() + "\"recent\":[".len();
    let end = start + written[start..].find("],").unwrap() + "],".len();
    let run = check_bids(&rebuild, &tests, format!("{}{}", &written[..start], &written[end..]).as_bytes());
    assert_eq!(failures(&run), ["TableNotRebuilt", "BidsRowsWrong"]);

    let run = check_bids(&rebuild, &tests, b"{}\n");
    assert_eq!(failures(&run), ["TableNotRebuilt", "BidsRowsWrong", "BidsTotalsWrong"]);
}

#[test]
fn the_committed_air_table_passes_and_every_planted_failure_is_named() {
    let table = std::fs::read(root().join(AIR_TABLE)).unwrap();
    let rebuild = run_script(&root(), &[AIR_BUILDER, "--check"]);
    let tests = run_script(&root(), &[AIR_TESTS]);
    let run = check_air(&rebuild, &tests, &table);
    assert!(run.violations.is_empty(), "{:?}", run.violations);

    let written = String::from_utf8(table.clone()).unwrap();
    let planted = |old: &str, new: &str| {
        let changed = written.replacen(old, new, 1);
        assert_ne!(changed, written, "{old}");
        check_air(&rebuild, &tests, changed.as_bytes())
    };
    // A last inspection a day later: only the rebuild shows it.
    let run = planted("\"last\":\"2026-05-28\"", "\"last\":\"2026-05-29\"");
    assert_eq!(failures(&run), ["TableNotRebuilt"]);
    // One failed test more than the plant's list holds.
    let foreman = "{\"passed\":\"26\",\"failed\":\"2\",\"no_result\":\"11\"}";
    let run = planted(foreman, &foreman.replace("\"2\"", "\"3\""));
    assert_eq!(failures(&run), ["TableNotRebuilt", "AirRowsWrong", "AirTotalsWrong"]);
    assert!(run.violations[1].detail.contains("[\"0300256\"]"), "{}", run.violations[1].detail);
    // A settlement that three plants share: a dollar more at one of them makes it a second settlement.
    let run = planted("\"1460942.30\"", "\"1460943.30\"");
    assert_eq!(failures(&run), ["TableNotRebuilt", "AirTotalsWrong"]);
    assert!(run.violations[1].detail.contains("settlements come to"), "{}", run.violations[1].detail);

    let run = check_air(&rebuild, &tests, b"{}\n");
    assert_eq!(failures(&run), ["TableNotRebuilt", "AirRowsWrong", "AirTotalsWrong"]);
}
