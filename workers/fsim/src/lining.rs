//! Steady heat through the brick and the steel of a kiln, in three dimensions, solved by FrankenSim's `fs-conduction`.
//!
//! The kiln turns, so every side of it is alike. The mesh is one thin sector of the wall over the whole length of the
//! kiln, and no heat crosses its two cut faces or its two ends. Heat enters the hot face at a given rate for each cell
//! of the kiln, moves outwards and also along the wall, and leaves the shell as fast as the shell's temperature says.

use fs_alloc::{ArenaConfig, ArenaPool};
use fs_conduction::fixtures::structured_tets;
use fs_conduction::{
    BoundaryFace, ConductionError, ConductionMesh, ConductionProblem, ConductivityModel, ConductivityTable,
    ElementMaterials, InitialGuess, LinearConfig, MaterialId, MaterialTable, Nonlinearity, ScalarField, SolveConfig,
    StopRule, ThermalBc, ThermalBoundaryBuilder,
};
use fs_exec::{Budget, CancelGate, Cx, ExecMode, StreamKey};
use fs_math::det::{cos, sin};

/// Conductivity of magnesite-spinel brick, W/(m K), at temperatures in C: US patent 4,833,109. It is held level outside
/// them, because the patent tested nothing there.
pub const BRICK: ([f64; 6], [f64; 6]) =
    ([266.0, 404.0, 543.0, 682.0, 821.0, 960.0], [4.59, 3.55, 3.36, 3.49, 3.71, 3.72]);
/// Conductivity of the steel shell, W/(m K). Assumed; it is about a hundredth of the wall's resistance.
pub const STEEL: f64 = 45.0;

/// The angle of the sector, rad.
const SECTOR: f64 = 0.05;
/// Layers of tetrahedra along each cell of the kiln.
const ALONG: usize = 2;
/// Layers through the brick.
const THROUGH: usize = 8;
/// The shell has settled when none of it moves by more than this, K.
const AGREED_K: f64 = 1e-4;
const MOST_TURNS: usize = 30;

/// The meshed wall.
pub struct Lining {
    mesh: ConductionMesh,
    materials: ElementMaterials,
    brick: ConductivityModel,
    radii: Vec<f64>,
    cells: usize,
    /// Tetrahedra in the mesh.
    pub elements: usize,
}

/// Temperatures of the wall.
#[derive(Clone, Debug)]
pub struct Warm {
    /// Mean temperature of the hot face over each cell of the kiln, K.
    pub hot: Vec<f64>,
    /// Mean temperature of the shell over each cell, K.
    pub shell: Vec<f64>,
    /// Heat that leaves the whole shell, W.
    pub out_w: f64,
}

fn brick() -> Result<ConductivityModel, ConductionError> {
    let (celsius, k) = BRICK;
    let mut knots = vec![(200.0, k[0])];
    knots.extend(celsius.iter().zip(k).map(|(c, k)| (c + 273.15, k)));
    knots.push((3300.0, k[5]));
    Ok(ConductivityModel::isotropic(ConductivityTable::declared_curve(knots)?))
}

impl Lining {
    /// Meshes a wall from its three radii, m: the hot face, the back of the brick and the outside of the shell. With
    /// the first two equal it is bare steel.
    ///
    /// # Errors
    /// What `fs-conduction` refuses.
    pub fn new([hot, back, outside]: [f64; 3], length: f64, cells: usize) -> Result<Self, ConductionError> {
        let bricks = if back > hot { THROUGH } else { 0 };
        let steels = if back > hot { 1 } else { 2 };
        let line = |from: f64, to: f64, n: usize| (0..n).map(move |i| from + (to - from) * i as f64 / n as f64);
        let radii: Vec<f64> = line(hot, back, bricks).chain(line(back, outside, steels)).chain([outside]).collect();
        let layers = cells * ALONG;
        let place = |i: usize, j: usize, k: usize| {
            let angle = SECTOR * j as f64;
            [radii[i] * cos(angle), radii[i] * sin(angle), length * k as f64 / layers as f64]
        };
        let (complex, positions) = structured_tets([radii.len() - 1, 1, layers], &place);
        let ring = 2 * (layers + 1);
        let of = |tet: &[u32; 4]| {
            let inner = tet.iter().map(|&v| v as usize / ring).min().unwrap_or(0);
            MaterialId(u32::from(inner >= bricks))
        };
        let assigned: Vec<MaterialId> = complex.tets.iter().map(of).collect();
        let elements = assigned.len();
        let steel = ConductivityModel::isotropic_declared(STEEL)?;
        let table = MaterialTable::new([(MaterialId(0), brick()?), (MaterialId(1), steel)])?;
        let materials = ElementMaterials::new(table, assigned)?;
        let mesh = ConductionMesh::new(complex, positions)?;
        Ok(Self { mesh, materials, brick: brick()?, radii, cells, elements })
    }

    /// Radial and axial position of a vertex, counted in grid lines.
    fn place(&self, vertex: usize) -> (usize, usize) {
        let line = self.cells * ALONG + 1;
        (vertex / (2 * line), vertex % line)
    }

    /// The means over each cell of a field on one of the two faces.
    fn along(&self, field: &[f64], radius: usize) -> Vec<f64> {
        let line = self.cells * ALONG + 1;
        let at = |k: usize| 0.5 * (field[(2 * radius) * line + k] + field[(2 * radius + 1) * line + k]);
        let mean = |cell: usize| {
            let first = cell * ALONG;
            (0..ALONG).map(|k| 0.5 * (at(first + k) + at(first + k + 1))).sum::<f64>() / ALONG as f64
        };
        (0..self.cells).map(mean).collect()
    }

    /// Solves the wall for the heat that enters each cell of the kiln, W per metre of its length.
    ///
    /// `leaving` is the heat lost by a square metre of shell at a temperature in kelvin; it must grow with temperature.
    /// The solve starts from a guess of the hot face's and the shell's temperature in each cell.
    ///
    /// # Errors
    /// What `fs-conduction` refuses, or a shell that does not settle.
    pub fn solve(
        &self,
        into: &[f64],
        guess: [&[f64]; 2],
        leaving: &dyn Fn(f64) -> f64,
    ) -> Result<Warm, ConductionError> {
        let n = self.mesh.positions().len();
        let (inner, last) = (self.radii[0], self.radii.len() - 1);
        let start = |v: usize| {
            let (i, k) = self.place(v);
            let cell = (k / ALONG).min(self.cells - 1);
            let depth = (self.radii[i] - inner) / (self.radii[last] - inner);
            guess[0][cell] * (1.0 - depth) + guess[1][cell] * depth
        };
        let on = |face: &BoundaryFace, radius: usize| face.vertices.iter().all(|&v| self.place(v as usize).0 == radius);
        let cell_of =
            |face: &BoundaryFace| face.vertices.iter().map(|&v| self.place(v as usize).1).min().unwrap_or(0) / ALONG;
        // A sector's flat faces are narrower than its arcs, all by one factor, so the heat of a whole turn is this many
        // times the sector's.
        let turns = std::f64::consts::PI / sin(SECTOR / 2.0);
        let source = ScalarField::uniform("heat made in the wall", 0.0)?;
        let (gate, pool) = (CancelGate::new(), ArenaPool::new(ArenaConfig::default()));
        let mut kelvin: Vec<f64> = (0..n).map(start).collect();
        for turn in 0..MOST_TURNS {
            // Heat lost by the shell, as a straight line through its present temperature (Newton's method).
            let (mut film, mut felt) = (vec![1.0; n], vec![300.0; n]);
            for v in (0..n).filter(|&v| self.place(v).0 == last) {
                let t = kelvin[v];
                film[v] = (leaving(t + 0.01) - leaving(t - 0.01)) / 0.02;
                felt[v] = t - leaving(t) / film[v];
            }
            let to_air = ThermalBc::Robin {
                htc: ScalarField::nodal("slope of the shell's loss", n, film)?,
                t_ref: ScalarField::nodal("temperature of no loss", n, felt)?,
            };
            let mut faces = ThermalBoundaryBuilder::new(&self.mesh).region("shell", |f| on(f, last), to_air)?;
            for (cell, watts) in into.iter().enumerate() {
                let inwards = ThermalBc::neumann(-watts / (2.0 * std::f64::consts::PI * inner))?;
                faces = faces.region(&format!("hot face {cell}"), |f| on(f, 0) && cell_of(f) == cell, inwards)?;
            }
            let boundary = faces.adiabatic_remainder().finish()?;
            let problem = ConductionProblem {
                mesh: &self.mesh,
                boundary: &boundary,
                material: &self.brick,
                element_materials: Some(&self.materials),
                source: &source,
            };
            let config = SolveConfig {
                nonlinearity: Nonlinearity::FixedPoint { relaxation: 1.0, max_backtracks: 10 },
                stop: StopRule { residual_rtol: 1e-9, max_iterations: 60, ..StopRule::default() },
                // The solver fails if the residual that it works out afresh at the end is above this, however little.
                linear: LinearConfig { tolerance: 1e-10, ..LinearConfig::default() },
                initial: InitialGuess::Free(kelvin.clone()),
            };
            let key = StreamKey { seed: 0, kernel_id: 0, tile: 0, iteration: turn as u64 };
            let solved = pool.scope(|arena| {
                let cx = Cx::new(&gate, arena, key, Budget::INFINITE, ExecMode::Deterministic);
                fs_conduction::solve(&cx, problem, config)
            })?;
            let moved = (0..n).filter(|&v| self.place(v).0 == last).map(|v| (solved.temperature[v] - kelvin[v]).abs());
            let moved = moved.fold(0.0, f64::max);
            kelvin = solved.temperature;
            if moved <= AGREED_K {
                let out_w = solved.report.energy.robin_out_w * turns;
                return Ok(Warm { hot: self.along(&kelvin, 0), shell: self.along(&kelvin, last), out_w });
            }
        }
        Err(ConductionError::Config {
            parameter: "shell temperature",
            what: format!("the shell still moves after {MOST_TURNS} turns"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heat::{Table, between};

    const RADII: [f64; 3] = [1.75, 1.975, 2.0];

    /// With one heat flow all along the wall, the drop through the brick follows from the integral of its conductivity.
    ///
    /// Every cell of the mesh is cut into tetrahedra the same way round, so at the two ends of the wall the corners
    /// carry unequal shares of the heat. Two other programs, which share no code with this one, are off by 0.21% and
    /// 0.11% there and by 0.04% in between.
    #[test]
    fn an_even_wall_matches_the_exact_radial_answer() {
        let wall = Lining::new(RADII, 10.0, 5).unwrap();
        let film = |t: f64| 40.0 * (t - 300.0);
        let watts = 1.2e5;
        let warm = wall.solve(&[watts; 5], [&[1300.0; 5], &[500.0; 5]], &film).unwrap();
        let around = 2.0 * std::f64::consts::PI;
        let shell = 300.0 + watts / (around * RADII[2] * 40.0);
        let back = shell + watts * (RADII[2] / RADII[1]).ln() / (around * STEEL);
        let table = Table::integral(|t| between(&BRICK.0, &BRICK.1, t - 273.15));
        for (cell, (hot, outer)) in warm.hot.iter().zip(&warm.shell).enumerate() {
            assert!((outer - shell).abs() < 0.05, "shell {outer} K, not {shell}");
            let carried = around * (table.at(*hot) - table.at(back)) / (RADII[1] / RADII[0]).ln();
            let limit = if cell == 0 || cell == 4 { 2.5e-3 } else { 5e-4 };
            assert!((carried / watts - 1.0).abs() < limit, "cell {cell}: {hot} K carries {carried} W/m, not {watts}");
        }
        assert!((warm.out_w / (watts * 10.0) - 1.0).abs() < 1e-7, "{} W leave", warm.out_w);
    }

    /// Where the heat flow steps up, some of it spreads along the wall to the cooler side.
    #[test]
    fn heat_spreads_along_the_wall_across_a_step() {
        let wall = Lining::new(RADII, 4.0, 40).unwrap();
        let film = |t: f64| 40.0 * (t - 300.0);
        let into: Vec<f64> = (0..40).map(|i| if i < 20 { 5e4 } else { 1.5e5 }).collect();
        let shell = |watts: f64| 300.0 + watts / (2.0 * std::f64::consts::PI * RADII[2] * 40.0);
        let hot: Vec<f64> = into.iter().map(|w| 400.0 + w / 200.0).collect();
        let cold: Vec<f64> = into.iter().map(|&w| shell(w)).collect();
        let warm = wall.solve(&into, [&hot, &cold], &film).unwrap();
        assert!((warm.out_w / (into.iter().sum::<f64>() * 0.1) - 1.0).abs() < 1e-7, "{} W leave", warm.out_w);
        // It rises from cell to cell. Only the last one lies a little lower, because of how the end of the mesh is cut.
        let rises: Vec<f64> = warm.shell.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(rises[..38].iter().all(|&rise| rise > 0.0) && rises[38].abs() < 0.1, "{rises:?}");
        // At the step the shell is half-way up; two metres away it is as if there were no step.
        let middle = 0.5 * (warm.shell[19] + warm.shell[20]);
        assert!((middle - 0.5 * (shell(5e4) + shell(1.5e5))).abs() < 0.2, "{middle} K at the step");
        assert!(warm.shell[19] - shell(5e4) > 20.0 && (warm.shell[0] - shell(5e4)).abs() < 0.2, "{:?}", warm.shell);
    }

    #[test]
    fn bare_steel_is_a_wall_too() {
        let wall = Lining::new([1.975, 1.975, 2.0], 10.0, 4).unwrap();
        let warm = wall.solve(&[1e5; 4], [&[600.0; 4], &[600.0; 4]], &|t| 40.0 * (t - 300.0)).unwrap();
        let drop = 1e5 * (2.0_f64 / 1.975).ln() / (2.0 * std::f64::consts::PI * STEEL);
        assert!((warm.hot[1] - warm.shell[1] - drop).abs() < 0.01, "{} K, not {drop}", warm.hot[1] - warm.shell[1]);
    }
}
