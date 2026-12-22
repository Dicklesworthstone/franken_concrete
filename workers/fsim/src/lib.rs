//! Two pieces of real physics for the twin, solved with FrankenSim: the heat of hydration in placed concrete
//! (`CONTRACT.md`) and a cement kiln along its length (`KILN.md`). Those two files have the equations, the sources and
//! how far the answers are from what was measured.

pub mod blocks;
pub mod case;
pub mod heat;
pub mod hydration;
pub mod kiln;
pub mod kiln_case;
pub mod lining;
pub mod section;
pub mod weather;

use case::{Case, fahrenheit};
use section::{Problem, Run, Settings};

/// Solves a case with one of its input sets, through its own weather.
///
/// # Errors
/// An input set the case does not have, or what the solver refuses.
pub fn solve_case(case: &Case, inputs: &str, settings: &Settings, hours: usize) -> Result<Run, String> {
    let named = case.inputs.iter().find(|(name, _)| name == inputs);
    let (_, given) = named.ok_or_else(|| format!("{} has no inputs named {inputs}", case.name))?;
    let air = |t| case.weather.at(t);
    let problem = Problem { half: case.half, mix: case.mix, inputs: *given, placed_k: case.placed_k, air: Some(&air) };
    section::solve(&problem, settings, hours).map_err(|e| e.to_string())
}

/// Hourly temperature at a sensor, F.
#[must_use]
pub fn sensor_f(run: &Run, at: [f64; 2]) -> Vec<f64> {
    run.hours.iter().map(|state| fahrenheit(run.read(&state.kelvin, at))).collect()
}

/// How far `got` is from `want` over the hours both cover: root mean square, and mean (positive when `got` is warmer).
#[must_use]
pub fn error(got: &[f64], want: &[f64]) -> (f64, f64) {
    let gaps: Vec<f64> = got.iter().zip(want).map(|(a, b)| a - b).collect();
    let n = gaps.len() as f64;
    ((gaps.iter().map(|g| g * g).sum::<f64>() / n).sqrt(), gaps.iter().sum::<f64>() / n)
}

/// The warmest hour of an hourly series, as `123.6 at 49 h`.
#[must_use]
pub fn peak(hourly: &[f64]) -> String {
    let (at, top) = hourly.iter().enumerate().fold((0, f64::MIN), |m, (i, &t)| if t > m.1 { (i, t) } else { m });
    format!("{top:.1} at {} h", at + 1)
}

/// One line for each sensor: the root mean square and mean error, F, and both peaks, over the hours the sensor worked.
#[must_use]
pub fn table(case: &Case, run: &Run) -> String {
    let line = |s: &case::Sensor| {
        let mut got = sensor_f(run, s.at);
        got.truncate(s.seen_f.len());
        let (rms, mean) = error(&got, &s.seen_f);
        format!("| {} | {rms:.1} | {mean:+.1} | {} | {} |\n", s.name, peak(&got), peak(&s.seen_f))
    };
    case.sensors.iter().map(line).collect()
}
