//! Temperature, hydration and equivalent age through a placed section, hour by hour.
//!
//! A quarter of the section is meshed with tetrahedra, one layer deep, with no heat crossing the two planes of symmetry
//! or the two ends. FrankenSim's `fs-conduction` advances the temperature by backward Euler. Each step repeats until the
//! heat of hydration and the temperature it causes agree, so the heat added is exactly the hydration that happened.

use fs_alloc::{ArenaConfig, ArenaPool};
use fs_conduction::fixtures::{on_box_face, structured_tets};
use fs_conduction::transient::VolumetricHeatCapacity;
use fs_conduction::transient::backward_euler::{BackwardEuler, StepConfig};
use fs_conduction::{
    ConductionError, ConductionMesh, ConductionProblem, ConductivityModel, ElementMaterials, LinearConfig, MaterialId,
    MaterialTable, ScalarField, ThermalBc, ThermalBoundaryBuilder,
};
use fs_exec::{Budget, CancelGate, Cx, ExecMode, StreamKey};

use crate::hydration::{Inputs, Mix};
use crate::weather::{Air, SIGMA, convection};

/// How finely to solve, and the two surface properties the source does not measure.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// Cells across the half depth. They are finest at the outer faces.
    pub cells: usize,
    /// Time step, h.
    pub step_h: f64,
    /// Share of the sunlight that the forms absorb.
    pub absorptivity: f64,
    /// Emissivity of the forms for heat radiation.
    pub emissivity: f64,
}

impl Default for Settings {
    /// 16 cells, quarter-hour steps, absorptivity 0.45 and emissivity 0.88.
    fn default() -> Self {
        Self { cells: 16, step_h: 0.25, absorptivity: 0.45, emissivity: 0.88 }
    }
}

/// The section to solve.
pub struct Problem<'a> {
    /// Half width and half depth, m, measured from the outer faces.
    pub half: [f64; 2],
    /// The mix.
    pub mix: Mix,
    /// Hydration and thermal inputs.
    pub inputs: Inputs,
    /// Temperature when placed, K.
    pub placed_k: f64,
    /// The air around it at a time in hours after placement, or `None` for a perfectly insulated section.
    pub air: Option<&'a dyn Fn(f64) -> Air>,
}

/// The state of the section at one time. Fields are listed along the depth within each step of the width.
#[derive(Clone, Debug)]
pub struct State {
    /// Hours after placement.
    pub t_h: f64,
    /// Temperature, K.
    pub kelvin: Vec<f64>,
    /// Equivalent age, h.
    pub age_h: Vec<f64>,
}

/// The heat account of a run, J for the quarter section and layer solved.
#[derive(Clone, Copy, Debug, Default)]
pub struct Heat {
    /// Released by hydration.
    pub released: f64,
    /// Kept in the concrete.
    pub stored: f64,
    /// Given to the air.
    pub lost: f64,
    /// The largest amount by which any one step failed to balance.
    pub worst_step: f64,
}

/// A finished run.
#[derive(Clone, Debug)]
pub struct Run {
    /// Grid lines across the width and the depth, m from the outer faces.
    pub lines: [Vec<f64>; 2],
    /// One state per hour, from the first.
    pub hours: Vec<State>,
    /// The heat account.
    pub heat: Heat,
    /// Tetrahedra in the mesh.
    pub elements: usize,
    /// The most passes any step took to agree.
    pub most_passes: usize,
}

impl Run {
    /// A field's value at a point given by its distances from the outer faces.
    #[must_use]
    pub fn read(&self, field: &[f64], at: [f64; 2]) -> f64 {
        let find = |lines: &[f64], v: f64| {
            let i = lines.partition_point(|&line| line <= v).clamp(1, lines.len() - 1) - 1;
            (i, ((v - lines[i]) / (lines[i + 1] - lines[i])).clamp(0.0, 1.0))
        };
        let ((i, u), (j, v)) = (find(&self.lines[0], at[0]), find(&self.lines[1], at[1]));
        let n = self.lines[1].len();
        let along = |i: usize| field[i * n + j] * (1.0 - v) + field[i * n + j + 1] * v;
        along(i) * (1.0 - u) + along(i + 1) * u
    }
}

/// Thickness of the one layer of cells, m. No heat moves along the member, so it changes only the shape of the cells.
const LAYER: f64 = 0.05;
/// Two passes agree when no temperature moves by more than this, K.
const AGREED_K: f64 = 1e-5;
const MOST_PASSES: usize = 40;

/// `n + 1` lines from 0 to `length`, whose spacing grows from 0.4 to 1.6 times the average.
fn lines(n: usize, length: f64) -> Vec<f64> {
    let share = |i: usize| i as f64 / n as f64;
    (0..=n).map(|i| if i == n { length } else { length * share(i) * (0.4 + 0.6 * share(i)) }).collect()
}

/// Solves the section for a whole number of hours.
///
/// # Errors
/// What `fs-conduction` refuses, or a step whose passes do not agree.
pub fn solve(p: &Problem<'_>, s: &Settings, hours: usize) -> Result<Run, ConductionError> {
    let across = ((s.cells as f64 * p.half[0] / p.half[1]).round() as usize).max(1);
    let grid = [lines(across, p.half[0]), lines(s.cells, p.half[1])];
    let (complex, positions) =
        structured_tets([across, s.cells, 1], &|i, j, k| [grid[0][i], grid[1][j], LAYER * k as f64]);
    let tets = complex.tets.clone();
    let mesh = ConductionMesh::new(complex, positions)?;
    let n = mesh.positions().len();
    let (mix, inputs) = (&p.mix, &p.inputs);
    let linear = LinearConfig { tolerance: 1e-11, ..LinearConfig::default() };
    let config = StepConfig { linear, energy_tolerance_j: 0.05 };
    let per_hour = (1.0 / s.step_h).round() as usize;
    let dt_s = 3600.0 / per_hour as f64;

    let (gate, pool) = (CancelGate::new(), ArenaPool::new(ArenaConfig::default()));
    let mut kelvin = vec![p.placed_k; n];
    let mut before = kelvin.clone();
    let (mut age, mut alpha) = (vec![0.0; n], vec![0.0; n]);
    let mut run = Run {
        lines: grid,
        hours: Vec::with_capacity(hours),
        heat: Heat::default(),
        elements: tets.len(),
        most_passes: 0,
    };
    for step in 0..hours * per_hour {
        let air = p.air.map(|air| air((step as f64 + 0.5) / per_hour as f64));
        let capacity =
            kelvin.iter().zip(&alpha).map(|(&t, &a)| VolumetricHeatCapacity::declared(inputs.capacity(mix, a, t)));
        let capacity = capacity.collect::<Result<Vec<_>, _>>()?;
        let id = |e: usize| MaterialId(e as u32);
        let of_element = tets.iter().enumerate().map(|(e, tet)| {
            let mean = tet.iter().map(|&v| alpha[v as usize]).sum::<f64>() / 4.0;
            Ok((id(e), ConductivityModel::isotropic_declared(inputs.conductivity_at(mean))?))
        });
        let table = MaterialTable::new(of_element.collect::<Result<Vec<_>, ConductionError>>()?)?;
        let materials = ElementMaterials::new(table, (0..tets.len()).map(id).collect())?;
        let fallback = ConductivityModel::isotropic_declared(inputs.conductivity)?;

        let mut guess: Vec<f64> = kelvin.iter().zip(&before).map(|(&now, &then)| 2.0 * now - then).collect();
        let mut passes = 0;
        let (solved, new_age, new_alpha) = loop {
            passes += 1;
            let warmth = |i: usize| 0.5 * (inputs.rate(kelvin[i]) + inputs.rate(guess[i]));
            let new_age: Vec<f64> = (0..n).map(|i| age[i] + warmth(i) * dt_s / 3600.0).collect();
            let new_alpha: Vec<f64> = new_age.iter().map(|&a| inputs.degree(a)).collect();
            let watts = |i: usize| mix.cementitious * inputs.heat * (new_alpha[i] - alpha[i]) / dt_s;
            let source = ScalarField::nodal("heat of hydration", n, (0..n).map(watts).collect())?;
            let mut faces = ThermalBoundaryBuilder::new(&mesh);
            if let Some(air) = air {
                let film: Vec<f64> = guess.iter().map(|&t| film(t, &air, s.emissivity)).collect();
                // Absorbed sunlight acts on a face as warmer air does.
                let felt = film.iter().map(|h| air.kelvin + s.absorptivity * air.sun / h).collect();
                let to_air = ThermalBc::Robin {
                    htc: ScalarField::nodal("film coefficient", n, film)?,
                    t_ref: ScalarField::nodal("air temperature", n, felt)?,
                };
                let outer = |v: &u32| mesh.positions()[*v as usize];
                faces = faces.region(
                    "outer faces",
                    |f| (0..2).any(|axis| f.vertices.iter().all(|v| on_box_face(outer(v)[axis], 0.0))),
                    to_air,
                )?;
            }
            let boundary = faces.adiabatic_remainder().finish()?;
            let problem = ConductionProblem {
                mesh: &mesh,
                boundary: &boundary,
                material: &fallback,
                element_materials: Some(&materials),
                source: &source,
            };
            let key = StreamKey { seed: 0, kernel_id: 0, tile: 0, iteration: step as u64 };
            let solved = pool.scope(|arena| {
                let cx = Cx::new(&gate, arena, key, Budget::INFINITE, ExecMode::Deterministic);
                BackwardEuler::nodal(&cx, &mesh, &capacity)?.advance(&cx, problem, None, &kelvin, dt_s, config)
            })?;
            let moved = solved.temperature.iter().zip(&guess).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
            if moved <= AGREED_K {
                break (solved, new_age, new_alpha);
            }
            if passes == MOST_PASSES {
                return Err(ConductionError::Config {
                    parameter: "time step",
                    what: format!(
                        "heat and temperature still differ by {moved} K after {passes} passes; shorten the step"
                    ),
                });
            }
            guess.clone_from(&solved.temperature);
        };
        run.most_passes = run.most_passes.max(passes);
        run.heat.released += solved.source_w * dt_s;
        run.heat.stored += solved.stored_energy_change_j;
        run.heat.lost += solved.robin_out_w * dt_s;
        run.heat.worst_step = run.heat.worst_step.max(solved.energy_residual_j.abs());
        before = std::mem::replace(&mut kelvin, solved.temperature);
        (age, alpha) = (new_age, new_alpha);
        if (step + 1).is_multiple_of(per_hour) {
            // The two ends of the layer differ only by how the cells are cut: keep their mean.
            let mean = |v: &[f64]| v.as_chunks::<2>().0.iter().map(|[one, other]| 0.5 * (one + other)).collect();
            let t_h = ((step + 1) / per_hour) as f64;
            run.hours.push(State { t_h, kelvin: mean(&kelvin), age_h: mean(&age) });
        }
    }
    Ok(run)
}

/// Convection plus heat radiation to surroundings at air temperature, W/(m2 K). Steel forms add no resistance
/// (FHWA/TX-06/0-4563-1, p. 26).
fn film(surface: f64, air: &Air, emissivity: f64) -> f64 {
    let mean = 0.5 * (surface + air.kelvin);
    convection(air.wind) + 4.0 * emissivity * SIGMA * mean * mean * mean
}
