//! The solver against answers that do not come from it.

use fconc_fsim_worker::hydration::{Inputs, Mix};
use fconc_fsim_worker::section::{Problem, Section, Settings, read, solve};
use fconc_fsim_worker::weather::Air;

const MIX: Mix = Mix { cementitious: 319.77, water: 137.17, aggregate: 1930.5 };
const LOD1: Inputs = Inputs {
    activation: 35_959.0,
    tau_h: 16.207,
    beta: 0.965,
    alpha_u: 0.748_46,
    heat: 448_776.0,
    conductivity: 3.184_552,
    aggregate_cp: 837.36,
};

/// With no way out for the heat, every point follows one ordinary differential equation. Here it is integrated by the
/// midpoint rule in steps of 0.36 s.
#[test]
fn an_insulated_section_warms_as_the_adiabatic_equation_says() {
    let problem = Problem { half: [0.5, 0.4], mix: MIX, inputs: LOD1, placed_k: 294.82, air: None };
    let settings = Settings { cells: 3, step_h: 1.0 / 12.0, ..Settings::default() };
    let run = solve(&problem, &settings, 96).unwrap();
    let (mut t, mut age, dt) = (294.82, 0.0, 1e-4);
    for hour in 1..=96 {
        for _ in 0..10_000 {
            let slope = |t: f64, age: f64| {
                let faster = LOD1.rate(t);
                let alpha = LOD1.degree(age);
                // d(alpha)/d(age), from alpha = au exp(-(tau/age)^beta).
                let gain = if age > 0.0 { alpha * LOD1.beta * (LOD1.tau_h / age).powf(LOD1.beta) / age } else { 0.0 };
                (MIX.cementitious * LOD1.heat * gain * faster / LOD1.capacity(&MIX, alpha, t), faster)
            };
            let (k1, a1) = slope(t, age);
            let (k2, a2) = slope(t + 0.5 * dt * k1, age + 0.5 * dt * a1);
            t += dt * k2;
            age += dt * a2;
        }
        let state = &run.hours[hour - 1];
        for (&kelvin, &aged) in state.kelvin.iter().zip(&state.age_h) {
            assert!((kelvin - t).abs() < 0.1, "hour {hour}: {kelvin} K, not {t}");
            assert!((aged / age - 1.0).abs() < 0.005, "hour {hour}: {aged} h of equivalent age, not {age}");
        }
    }
    assert!(t - 294.82 > 38.0, "the reference itself must warm: it reached {t} K");
    assert_eq!(run.heat.lost, 0.0);
}

/// A block with no cement heat, cooling into steady air, has an exact solution: the product of two slab series.
#[test]
fn a_cooling_block_follows_the_exact_series() {
    // No heat, a conductivity that hydration cannot change, and no radiation or sun.
    let inputs = Inputs { heat: 1e-9, alpha_u: 1e-12, ..LOD1 };
    let still = Air { kelvin: 280.0, wind: 0.0, sun: 0.0 };
    let half = [0.6, 0.4];
    let air = |_| still;
    let problem = Problem { half, mix: MIX, inputs, placed_k: 320.0, air: Some(&air) };
    let settings = Settings { cells: 20, step_h: 0.05, emissivity: 0.0, ..Settings::default() };
    let run = solve(&problem, &settings, 24).unwrap();
    let k = 1.33 * inputs.conductivity;
    let spread = k / inputs.capacity(&MIX, 0.0, 300.0);
    let film = 20.0 / 3.6;
    // One slab of half thickness `l`, a distance `x` from its middle, after `s` seconds.
    let slab = |l: f64, x: f64, s: f64| {
        let biot = film * l / k;
        (0..60).fold(0.0, |sum, n| {
            // The nth root of z tan z = biot, by bisection between n pi and n pi + pi / 2.
            let low = f64::from(n) * std::f64::consts::PI;
            let (mut a, mut b) = (low, low + std::f64::consts::FRAC_PI_2);
            for _ in 0..80 {
                let z = 0.5 * (a + b);
                if z * (z - low).tan() < biot {
                    a = z;
                } else {
                    b = z;
                }
            }
            let z = 0.5 * (a + b);
            let weight = 4.0 * z.sin() / (2.0 * z + (2.0 * z).sin());
            sum + weight * (z * x / l).cos() * (-z * z * spread * s / (l * l)).exp()
        })
    };
    for hour in [3, 12, 24] {
        let state = &run.hours[hour - 1];
        for at in [[0.6, 0.4], [0.0, 0.0], [0.0, 0.4], [0.3, 0.1]] {
            let s = 3600.0 * hour as f64;
            let exact = 280.0 + 40.0 * slab(half[0], half[0] - at[0], s) * slab(half[1], half[1] - at[1], s);
            let got = run.read(&state.kelvin, at);
            assert!((got - exact).abs() < 0.1, "hour {hour} at {at:?}: {got} K, not {exact}");
        }
    }
    let gone = run.heat.lost + run.heat.stored;
    assert!(gone.abs() < 1e-6 * run.heat.lost, "{gone} J unaccounted for of {}", run.heat.lost);
}

/// Halving the cells and the step moves a warm, windy, sunlit section very little, so the defaults are fine enough.
#[test]
fn the_defaults_are_converged_and_the_heat_adds_up() {
    let air = |t: f64| Air {
        kelvin: 288.0 + 8.0 * (t * std::f64::consts::PI / 12.0).sin(),
        wind: 3.0,
        sun: 200.0 * (t * std::f64::consts::PI / 12.0).sin().max(0.0),
    };
    let usual = Settings::default();
    let fine = Settings { cells: 2 * usual.cells, step_h: 0.5 * usual.step_h, ..usual };
    let run = |settings: &Settings| {
        let problem = Problem { half: [0.9, 0.6], mix: MIX, inputs: LOD1, placed_k: 295.0, air: Some(&air) };
        solve(&problem, settings, 48).unwrap()
    };
    let (coarse, fine) = std::thread::scope(|scope| {
        let other = scope.spawn(|| run(&fine));
        (run(&usual), other.join().unwrap())
    });
    for (a, b) in coarse.hours.iter().zip(&fine.hours) {
        for at in [[0.9, 0.6], [0.0254, 0.0254], [0.9, 0.1], [0.3, 0.2]] {
            let (x, y) = (coarse.read(&a.kelvin, at), fine.read(&b.kelvin, at));
            assert!((x - y).abs() < 0.25, "hour {} at {at:?}: {x} K against {y}", a.t_h);
        }
    }
    for run in [&coarse, &fine] {
        let h = run.heat;
        assert!((h.released - h.stored - h.lost).abs() < 1e-6 * h.released, "{h:?}");
        assert!(h.worst_step < 0.05 && h.released > 0.0 && h.lost > 0.0, "{h:?}");
    }
}

/// Hours taken one at a time are the hours of a whole run, to the last bit, and two sections do not disturb each other.
#[test]
fn a_section_advanced_hour_by_hour_is_the_same_run() {
    let air = |t: f64| Air { kelvin: 285.0 + 5.0 * (t / 4.0).sin(), wind: 2.0, sun: 100.0 };
    let settings = Settings { cells: 4, ..Settings::default() };
    let problem = |placed_k| Problem { half: [0.5, 0.4], mix: MIX, inputs: LOD1, placed_k, air: Some(&air) };
    let whole = solve(&problem(295.0), &settings, 12).unwrap();
    let mut one = Section::new(&problem(295.0), &settings).unwrap();
    let mut other = Section::new(&problem(305.0), &settings).unwrap();
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    for want in &whole.hours {
        let got = one.hour(Some(&air)).unwrap();
        let warmer = other.hour(Some(&air)).unwrap();
        assert_eq!((got.t_h, bits(&got.kelvin), bits(&got.age_h)), (want.t_h, bits(&want.kelvin), bits(&want.age_h)));
        let at = [0.5, 0.4];
        assert_eq!(read(one.lines(), &got.kelvin, at).to_bits(), whole.read(&want.kelvin, at).to_bits());
        assert!(read(other.lines(), &warmer.kelvin, at) > read(one.lines(), &got.kelvin, at), "hour {}", got.t_h);
    }
    assert_eq!(whole.hours.len(), 12);
    let (a, b) = (one.heat(), whole.heat);
    assert_eq!(bits(&[a.released, a.stored, a.lost]), bits(&[b.released, b.stored, b.lost]));
}
