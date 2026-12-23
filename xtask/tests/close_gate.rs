//! GATE-TWIN-CLOSE-01 over the committed plant table, and each way it must fail.

use std::path::Path;

use xtask::close_gate::check_twin_close;

fn table() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("archive/twin/plants.json");
    std::fs::read_to_string(path).unwrap()
}

/// The violations after one text of the table was replaced by another.
fn after(old: &str, new: &str) -> Vec<(&'static str, String)> {
    let written = table();
    let changed = written.replacen(old, new, 1);
    assert_ne!(changed, written, "{old} is not in the table");
    check_twin_close(changed.as_bytes()).violations.into_iter().map(|v| (v.name, v.detail)).collect()
}

fn names(found: &[(&'static str, String)]) -> Vec<&'static str> {
    found.iter().map(|(name, _)| *name).collect()
}

#[test]
fn the_kiln_co2_of_2023_fits_usgss_clinker() {
    let run = check_twin_close(table().as_bytes());
    assert!(run.violations.is_empty(), "{:?}", run.violations);
    let balance = &run.arith.iter().find(|(name, _)| name == "balance").unwrap().1;
    assert!(balance.contains("0.850 t of CO2 per t of clinker, less 0.527 from the limestone, leaves 0.323"));
    assert!(balance.contains(r#"[("petroleum coke", 333), ("bituminous coal", 366)]"#), "{balance}");
}

#[test]
fn a_plant_counted_twice_or_lost_breaks_the_sums() {
    // Ste. Genevieve's report under a second plant that filed none.
    let found = after(r#""co2_2023_t":null,"emissions"#, r#""co2_2023_t":{"tonnes":"2960358.3","row":"1"},"emissions"#);
    assert_eq!(names(&found), ["StacksMissed", "SumsMissed", "BalanceMissed", "ScopeUnnamed"]);
    let found = after(r#""co2_2023_t":{"tonnes":"2960358.3","#, r#""co2_2023_t":{"tonnes":"0","#);
    assert_eq!(names(&found), ["StacksMissed", "SumsMissed", "BalanceMissed"]);
}

#[test]
fn clinker_in_short_tons_breaks_the_balance() {
    let found = after(r#""usgs_clinker_kt":"76789""#, r#""usgs_clinker_kt":"84645""#);
    assert_eq!(names(&found), ["SumsMissed", "BalanceMissed"]);
    assert!(found[1].1.starts_with("0.771 t of CO2 per t of clinker"), "{}", found[1].1);
}

#[test]
fn a_stack_that_does_not_add_up_and_a_number_that_does_not_read_are_named() {
    let found = after(r#""co2_t":"670041""#, r#""co2_t":"670141""#);
    assert_eq!(names(&found), ["StacksMissed"]);
    assert!(found[0].1.contains("1200063 by -10000 hundredths of a tonne"), "{}", found[0].1);
    let found = after(r#""co2_t":"670041""#, r#""co2_t":"670,041""#);
    assert_eq!(names(&found), ["StacksMissed", "SumsMissed", "BalanceMissed", "ScopeUnnamed"]);
    assert!(found[0].1.contains("1200063 has a number that does not read"), "{}", found[0].1);
}

#[test]
fn a_gap_that_no_district_names_and_a_filled_in_withheld_cell_are_caught() {
    let florida = r#""states":["FL"],"usgs_plants":"7""#;
    assert_eq!(names(&after(florida, r#""states":["FL"],"usgs_plants":"6""#)), ["ScopeUnnamed"]);
    let island = r#""usgs_capacity_kt":null,"usgs_clinker_kt":null"#;
    assert_eq!(names(&after(island, r#""usgs_capacity_kt":null,"usgs_clinker_kt":"900""#)), ["ScopeUnnamed"]);
    assert_eq!(check_twin_close(b"not JSON").violations[0].name, "TableUnreadable");
}
