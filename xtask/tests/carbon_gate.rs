//! GATE-CO2-01 over the compiled table, and each way it must fail.

use std::path::Path;

use xtask::carbon_gate::{TABLE, check_process_co2};

fn failures(from: &str, to: &str) -> Vec<&'static str> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let text = std::fs::read_to_string(root.join(TABLE)).unwrap();
    assert!(text.contains(from), "{from}");
    let run = check_process_co2(&text.replacen(from, to, 1));
    assert_eq!(run.exit(), if run.violations.is_empty() { 0 } else { 8 }, "{:?}", run.violations);
    let mut names: Vec<_> = run.violations.iter().map(|violation| violation.name).collect();
    names.dedup();
    names
}

#[test]
fn the_plans_four_numbers_come_out() {
    assert_eq!(failures("", ""), [""; 0]);
}

#[test]
fn another_ratio_in_the_table_is_noticed() {
    assert_eq!(failures("\"lime_ratio\": \"0.785\"", "\"lime_ratio\": \"0.7848\""), ["FactorDiffers"]);
    assert_eq!(failures("\"magnesia_ratio\": \"1.092\"", "\"magnesia_ratio\": \"1.0919\""), ["FactorDiffers"]);
    // A short ton as the law has it, and not as equation H-2 has it.
    assert_eq!(failures("\"2000/2205\"", "\"0.90718474\""), ["TonsDiffer"]);
}

#[test]
fn a_table_that_cannot_be_read_is_no_pass() {
    assert_eq!(failures("\"lime_ratio\"", "\"lime\""), ["RuleUnread"]);
    assert_eq!(failures("\"2000/2205\"", "\"2000/0\""), ["RuleUnread"]);
    assert_eq!(failures("{", ""), ["RuleUnread"]);
}
