//! GATE-REG-03 over the compiled table and the stored page, and each way it must fail.

use std::path::Path;

use xtask::jurisdiction_gate::{PAGE, TABLE, check_jurisdiction};

/// The names of what the gate finds after one change to the table and one to the page.
fn failures(table: [&str; 2], page: [&str; 2]) -> Vec<&'static str> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let read = |path: &str, [from, to]: [&str; 2]| {
        let text = std::fs::read_to_string(root.join(path)).unwrap();
        assert!(text.contains(from), "{from}");
        text.replacen(from, to, 1)
    };
    let run = check_jurisdiction(&read(TABLE, table), read(PAGE, page).as_bytes());
    assert_eq!(run.exit(), if run.violations.is_empty() { 0 } else { 8 }, "{:?}", run.violations);
    let mut names: Vec<_> = run.violations.iter().map(|violation| violation.name).collect();
    names.dedup();
    names
}

const SAME: [&str; 2] = ["", ""];

#[test]
fn the_plans_workplaces_have_their_agencies() {
    assert_eq!(failures(SAME, SAME), [""; 0]);
}

#[test]
fn other_words_are_noticed_in_the_table_and_in_the_page() {
    assert_eq!(failures(["alumina and cement plants", "alumina plants"], SAME), ["WordsDiffer"]);
    assert_eq!(failures(SAME, ["whether or not located on", "unless located on"]), ["WordsDiffer"]);
    // A change outside the clauses still makes it another page than the one that was read.
    assert_eq!(failures(SAME, ["Dated: March 29, 1979", "Dated: March 29, 1989"]), ["WordsDiffer"]);
}

#[test]
fn a_clause_of_the_other_agency_is_noticed() {
    assert_eq!(failures(["\"agency\": \"MSHA\"", "\"agency\": \"OSHA\""], SAME), ["AgencyDiffers"]);
    assert_eq!(failures(["\"id\": \"stockpile\"", "\"id\": \"heap\""], SAME), ["AgencyDiffers"]);
}

#[test]
fn a_table_that_cannot_be_read_is_no_pass() {
    assert_eq!(failures(["\"clauses\"", "\"rows\""], SAME), ["TableUnread"]);
    assert_eq!(failures(["{", ""], SAME), ["TableUnread"]);
}
