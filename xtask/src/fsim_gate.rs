//! GATE-TWIN-HEAT-01 and GATE-TWIN-KILN-01 (plan §44.23 and §44.24; BD-109, BD-111): `check-twin-heat` and
//! `check-twin-kiln`.
//!
//! FrankenSim is not in this workspace, so nothing here solves a column or a kiln again. `tools/fsim_job.py` builds
//! `workers/fsim` on a build machine, runs its tests there and brings back what it solved. [`BUILDER`] keeps these
//! files with the digest of each file of the worker that made them, and refuses once one of those has changed.
//!
//! Each gate asks that every test of that run passed, names the ones that its pass rule rests on, and works out from
//! the kept solutions, with a program of its own, what can be worked out without the solver: that the heat adds up,
//! how far the columns are from the numpy model, and how long the clinker stays in the kiln.
//!
//! That the solutions fit the measurements is not claimed. The table prints how far off they are.

use fconc_core::gaterec::json::Json;

use super::{CheckRun, violation};
use crate::plants_gate::{list, rebuilt_and_tested, text};

const HEAT: &str = "GATE-TWIN-HEAT-01";
const KILN: &str = "GATE-TWIN-KILN-01";

/// Keeps the solutions and builds the table; with `--check` it compares and writes nothing.
pub const BUILDER: &str = "tools/twin/heat_table.py";
/// The table's tests.
pub const TESTS: &str = "tools/twin/test_heat_table.py";
/// The table that `fconc twin heat` compiles in.
pub const TABLE: &str = "archive/twin/heat.json";
/// The outcome of every test of the worker, a line each.
pub const OUTCOMES: &str = "archive/twin/fsim/tests.txt";
/// The two columns.
pub const COLUMNS: [&str; 2] = ["austin-column-8", "austin-column-9"];
/// The two kilns.
pub const KILNS: [&str; 2] = ["kiln-elizabeth", "kiln-mugher"];
/// What both gates read besides the builder and its tests.
pub const INPUTS: [&str; 14] = [
    TABLE,
    OUTCOMES,
    "archive/twin/fsim/made_from.json",
    "archive/twin/fsim/austin-column-8.json",
    "archive/twin/fsim/austin-column-9.json",
    "archive/twin/fsim/kiln-elizabeth-solid.json",
    "archive/twin/fsim/kiln-mugher-solid.json",
    "workers/fsim/CONTRACT.md",
    "workers/fsim/cases/austin-column-8.json",
    "workers/fsim/cases/austin-column-9.json",
    "workers/fsim/cases/kiln-elizabeth.json",
    "workers/fsim/cases/kiln-mugher.json",
    "workers/fsim/reference/austin-column-8-lod1.json",
    "workers/fsim/reference/austin-column-9-lod1.json",
];
/// The tests [`TESTS`] holds.
pub const TESTS_NEEDED: usize = 20;
/// The tests the worker holds.
pub const WORKER_TESTS: usize = 31;

/// The worker's tests that GATE-TWIN-HEAT-01's pass rule names: both exact answers, the numpy model with the printed
/// errors, half the step and twice the cells, and FX-TWIN-HEAT-01.
pub const HEAT_RESTS_ON: [&str; 5] = [
    "an_insulated_section_warms_as_the_adiabatic_equation_says",
    "a_cooling_block_follows_the_exact_series",
    "both_columns_agree_with_the_numpy_model_and_the_contract_prints_their_errors",
    "the_defaults_are_converged_and_the_heat_adds_up",
    "a_wrong_unit_no_sunlight_or_a_turned_section_breaks_the_agreement",
];
/// The worker's tests that GATE-TWIN-KILN-01's pass rule names, the last two for FX-TWIN-KILN-01.
pub const KILN_RESTS_ON: [&str; 5] = [
    "heat_in_is_heat_out",
    "residence_time_is_the_published_formula",
    "two_streams_match_the_textbook_in_both_directions",
    "a_kiln_without_its_brick_does_not_have_the_published_shell",
    "a_kiln_that_runs_the_wrong_way_misses_the_counterflow_answer",
];

/// The furthest that a thermometer may be from the numpy model, °F (root mean square).
const FROM_NUMPY_F: f64 = 0.5;
/// How much of a column's heat may be unaccounted for.
const COLUMN_HEAT: f64 = 1e-6;
/// How much of a kiln's heat may be unaccounted for.
const KILN_HEAT: f64 = 1e-3;

/// GATE-TWIN-HEAT-01 over what the two scripts printed and the bytes of [`INPUTS`] as (path, bytes).
#[must_use]
pub fn check_twin_heat(
    rebuild: &Result<String, String>,
    tests: &Result<String, String>,
    files: &[(String, Vec<u8>)],
) -> CheckRun {
    let mut run = rebuilt_and_tested(HEAT, TABLE, TESTS_NEEDED, rebuild, tests, bytes(files, TABLE));
    worker_passed(&mut run, HEAT, &HEAT_RESTS_ON, files);
    let (mut thermometers, mut worst) = (0, (0.0, String::new()));
    for name in COLUMNS {
        let solved = parsed(files, &format!("archive/twin/fsim/{name}.json"));
        let numpy = parsed(files, &format!("workers/fsim/reference/{name}-lod1.json"));
        let heat = solved.get("heat_kj").unwrap_or(&Json::Null);
        let [released, stored, lost] = ["released", "stored", "lost_to_air"].map(|key| number(text(heat, key)));
        adds_up(&mut run, HEAT, name, released, stored + lost, COLUMN_HEAT * released);
        for sensor in list(&solved, "sensors") {
            let place = text(sensor, "name");
            let ours = series(text(sensor, "temperature_c")).iter().map(|c| c * 1.8 + 32.0).collect::<Vec<f64>>();
            let theirs = series(text(numpy.get("f").unwrap_or(&Json::Null), place));
            let off = if ours.len() == theirs.len() { rms(&ours, &theirs) } else { f64::NAN };
            thermometers += 1;
            if off.is_nan() || off > FROM_NUMPY_F {
                let detail = format!("{name}, {place}: {off:.2} F over {} and {} hours", ours.len(), theirs.len());
                run.violations.push(violation((HEAT, "FarFromTheNumpyModel", 8), detail));
            }
            if off > worst.0 {
                worst = (off, format!("{name}, {place}"));
            }
        }
    }
    let shown: usize = cases(files, "column").iter().map(|case| list(case, "thermometers").len()).sum();
    if thermometers != 32 || shown != thermometers {
        let detail = format!("{thermometers} thermometers in the solutions and {shown} in {TABLE}");
        run.violations.push(violation((HEAT, "ThermometerMissing", 8), detail));
    }
    run.arith.push((
        "numpy model".to_owned(),
        format!(
            "{thermometers} thermometers, the furthest {:.2} F (rms) at {}; pass rule: 32, none beyond {FROM_NUMPY_F}",
            worst.0, worst.1
        ),
    ));
    run
}

/// GATE-TWIN-KILN-01 over what the two scripts printed and the bytes of [`INPUTS`] as (path, bytes).
#[must_use]
pub fn check_twin_kiln(
    rebuild: &Result<String, String>,
    tests: &Result<String, String>,
    files: &[(String, Vec<u8>)],
) -> CheckRun {
    let mut run = rebuilt_and_tested(KILN, TABLE, TESTS_NEEDED, rebuild, tests, bytes(files, TABLE));
    worker_passed(&mut run, KILN, &KILN_RESTS_ON, files);
    let shown = cases(files, "kiln");
    for name in KILNS {
        let solved = parsed(files, &format!("archive/twin/fsim/{name}-solid.json"));
        let case = parsed(files, &format!("workers/fsim/cases/{name}.json"));
        let heat = solved.get("heat_kj_per_kg").unwrap_or(&Json::Null);
        let sum = |keys: &[&str]| keys.iter().map(|key| number(text(heat, key))).sum::<f64>();
        let (given, taken) = (sum(&["fuel", "air", "meal", "dust"]), sum(&["gas", "clinker", "shell"]));
        adds_up(&mut run, KILN, name, given, taken, KILN_HEAT * sum(&["fuel", "air"]));

        // 1.77 √A L / (S D N): angle of repose and slope in degrees, width inside the brick, turns a minute.
        let input = |key: &str| {
            let found = list(&case, "inputs").iter().find(|input| text(input, "name") == key);
            found.map_or(f64::NAN, |input| number(text(input, "value")))
        };
        let slope = (input("slope_percent") / 100.0).atan().to_degrees();
        let inside = input("shell_diameter_m") - 2.0 * (input("shell_thickness_m") + input("brick_thickness_m"));
        let turns = number(text(&solved, "rpm"));
        let minutes = 1.77 * input("repose_deg").sqrt() * input("length_m") / (slope * inside * turns);
        let told = number(text(&solved, "residence_min"));
        let line = format!("{name}: {minutes:.2} min by the formula, {told:.2} in the solution");
        if (minutes - told).is_nan() || (minutes - told).abs() > 0.01 {
            run.violations.push(violation((KILN, "ResidenceTimeWrong", 8), line.clone()));
        }
        run.arith.push((format!("residence {name}"), format!("{line}; pass rule: within 0.01")));

        // Every published stretch of the shell stands in the table with what was computed for it.
        let published = series(text(case.get("shell").unwrap_or(&Json::Null), "celsius")).len();
        let rows = shown.iter().find(|shown| text(shown, "id") == name).map_or(&[][..], |shown| list(shown, "shell"));
        let gaps = rows.iter().map(|row| number(text(row, "computed_c")) - number(text(row, "measured_c")));
        let widest = gaps.fold(0.0, |far: f64, gap| if gap.abs() > far.abs() || gap.is_nan() { gap } else { far });
        let line = format!("{name}: {} of {published} stretches, the furthest off by {widest:+.0} C", rows.len());
        if published == 0 || rows.len() != published || widest.is_nan() {
            run.violations.push(violation((KILN, "ShellErrorMissing", 8), line.clone()));
        }
        run.arith.push((format!("shell {name}"), format!("{line}; pass rule: each is printed, no limit on the error")));
    }
    run
}

/// Every test of the worker passed, those that the pass rule rests on among them.
fn worker_passed(run: &mut CheckRun, gate: &'static str, rests_on: &[&str], files: &[(String, Vec<u8>)]) {
    let told = String::from_utf8_lossy(bytes(files, OUTCOMES)).into_owned();
    let outcomes: Vec<(&str, &str)> = told.lines().filter_map(|line| line.split_once(' ')).collect();
    let failed: Vec<&str> = outcomes.iter().filter(|(_, how)| *how != "ok").map(|(name, _)| *name).collect();
    let absent: Vec<&&str> = rests_on.iter().filter(|need| !outcomes.iter().any(|(name, _)| name == *need)).collect();
    if outcomes.len() < WORKER_TESTS || !failed.is_empty() || !absent.is_empty() {
        let detail = format!("{} tests in {OUTCOMES}; failed: {failed:?}; not there: {absent:?}", outcomes.len());
        run.violations.push(violation((gate, "WorkerTestFailed", 8), detail));
    }
    run.arith.push((
        "worker".to_owned(),
        format!(
            "{} of {} tests passed on FrankenSim; the pass rule rests on {}",
            outcomes.len() - failed.len(),
            outcomes.len(),
            rests_on.join(", ")
        ),
    ));
}

/// The heat that came in is the heat that went out or stayed.
fn adds_up(run: &mut CheckRun, gate: &'static str, name: &str, given: f64, taken: f64, limit: f64) {
    let line = format!("{name}: {given:.3} against {taken:.3}, which may differ by {limit:.3}");
    // The solution is kept to three decimals, so each of the numbers added here can be off by half of the last one.
    if (given - taken).is_nan() || (given - taken).abs() > limit + 0.004 {
        run.violations.push(violation((gate, "HeatDoesNotAddUp", 8), line.clone()));
    }
    run.arith.push((format!("heat {name}"), line));
}

/// The table's cases of one kind.
fn cases(files: &[(String, Vec<u8>)], kind: &str) -> Vec<Json> {
    list(&parsed(files, TABLE), "cases").iter().filter(|case| text(case, "kind") == kind).cloned().collect()
}

fn bytes<'a>(files: &'a [(String, Vec<u8>)], path: &str) -> &'a [u8] {
    files.iter().find(|(name, _)| name.ends_with(path)).map_or(&[], |(_, bytes)| bytes.as_slice())
}

fn parsed(files: &[(String, Vec<u8>)], path: &str) -> Json {
    Json::parse(&String::from_utf8_lossy(bytes(files, path))).unwrap_or(Json::Null)
}

/// A number of the worker, not a number where there is none.
fn number(word: &str) -> f64 {
    word.parse().unwrap_or(f64::NAN)
}

fn series(words: &str) -> Vec<f64> {
    words.split_whitespace().map(number).collect()
}

fn rms(ours: &[f64], theirs: &[f64]) -> f64 {
    let squares: f64 = ours.iter().zip(theirs).map(|(a, b)| (a - b) * (a - b)).sum();
    (squares / ours.len() as f64).sqrt()
}
