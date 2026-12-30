//! GATE-MKT-02 over the plan's three loads, and each way it must fail.

use std::path::Path;

use xtask::price_gate::{FILES, check_price_replay};

/// The files' texts, the first one that has `from` with every `from` replaced.
fn failures(place: usize, from: &str, to: &str) -> Vec<&'static str> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut texts = FILES.map(|name| std::fs::read_to_string(root.join(name)).unwrap());
    assert!(from.is_empty() || texts[place].contains(from), "{from} is not in {}", FILES[place]);
    if !from.is_empty() {
        texts[place] = texts[place].replace(from, to);
    }
    let run = check_price_replay(&texts[0], &texts[1], &texts[2]);
    assert_eq!(run.exit(), if run.violations.is_empty() { 0 } else { 8 }, "{:?}", run.violations);
    let mut names: Vec<_> = run.violations.iter().map(|violation| violation.name).collect();
    names.dedup();
    names
}

#[test]
fn the_plans_loads_pass() {
    assert_eq!(failures(0, "", ""), [""; 0]);
}

#[test]
fn a_cent_a_minute_or_a_price_that_is_wrong_is_noticed() {
    // A bill with one cent more.
    assert_eq!(failures(1, "\"usd\": \"1572.50\"", "\"usd\": \"1572.51\""), ["CentsDiffer"]);
    // Materials that cost a dollar more for each cubic yard.
    assert_eq!(failures(2, "\"112.00\"", "\"113.00\""), ["CentsDiffer", "PriceBookReplayDiffers"]);
    // Contracts that no longer say what was billed.
    assert_eq!(failures(1, "\"usd_per_yd3\": \"185.00\"", "\"usd_per_yd3\": \"184.00\"")[0], "PriceBookReplayDiffers");
    // A truck that needs no time at the plant.
    assert_eq!(failures(2, "\"plant_min\": \"10\"", "\"plant_min\": \"0\"")[0], "CentsDiffer");
}

#[test]
fn a_file_that_cannot_be_read_is_no_pass() {
    assert_eq!(failures(0, "FMT-LOADEV-1", "FMT-LOADEV-9"), ["FixtureUnread"]);
    assert_eq!(failures(2, "fconc.recon.costs.v1", "fconc.recon.costs.v9"), ["FixtureUnread"]);
}
