//! The kiln against answers that do not come from it: a textbook heat exchanger, a second program, and two plants.

use std::sync::OnceLock;

use fconc_core::gaterec::json::Json;
use fconc_fsim_worker::kiln::{Exchanger, Kiln, Wall};
use fconc_fsim_worker::kiln_case::KilnCase;

const ELIZABETH: &str = include_str!("../cases/kiln-elizabeth.json");
const MUGHER: &str = include_str!("../cases/kiln-mugher.json");

fn case(text: &str) -> KilnCase {
    KilnCase::read(text).unwrap()
}

/// Elizabeth fitted to its own shell, and Mugher with Elizabeth's lining and nothing fitted.
fn plants(wall: Wall) -> &'static [Kiln; 2] {
    static RADIAL: OnceLock<[Kiln; 2]> = OnceLock::new();
    static SOLID: OnceLock<[Kiln; 2]> = OnceLock::new();
    let kept = if wall == Wall::Radial { &RADIAL } else { &SOLID };
    kept.get_or_init(|| {
        let mut elizabeth = Kiln::new(&case(ELIZABETH), 120, wall).unwrap();
        elizabeth.fit(true).unwrap();
        let mut mugher = Kiln::new(&case(MUGHER), 120, wall).unwrap();
        mugher.with_wall_of(elizabeth.profile.as_ref().unwrap()).unwrap();
        [elizabeth, mugher]
    })
}

const BED_IN_K: f64 = 1100.0;
const STREAMS: Exchanger =
    Exchanger { gas_w_k: 3.0e4, bed_w_k: 4.5e4, to_top: 1.2e3, from_top: 4.0e3, gas_in_k: 1500.0 };

/// The share of the greatest possible drop that the gas makes in a kiln with an exchanger's laws.
fn cooled(cells: usize, with_the_gas: bool) -> f64 {
    let mut case = case(MUGHER);
    case.inputs.meal_c = BED_IN_K - 273.15;
    let mut kiln = Kiln::new(&case, cells, Wall::Radial).unwrap().as_exchanger(STREAMS);
    if with_the_gas {
        kiln = kiln.bed_with_the_gas();
    }
    kiln.solve().unwrap();
    (STREAMS.gas_in_k - 273.15 - kiln.gas_c()[cells - 1]) / (STREAMS.gas_in_k - BED_IN_K)
}

/// The same share from the textbook formula for the effectiveness of an exchanger.
fn exact(with_the_gas: bool) -> f64 {
    let e = STREAMS;
    let units = 66.0 / (1.0 / e.to_top + 1.0 / e.from_top) / e.gas_w_k;
    let ratio = e.gas_w_k / e.bed_w_k;
    if with_the_gas {
        return (1.0 - (-units * (1.0 + ratio)).exp()) / (1.0 + ratio);
    }
    let left = (-units * (1.0 - ratio)).exp();
    (1.0 - left) / (1.0 - ratio * left)
}

#[test]
fn two_streams_match_the_textbook_in_both_directions() {
    for with_the_gas in [false, true] {
        let [coarse, middle, fine] = [60, 120, 240].map(|n| cooled(n, with_the_gas) - exact(with_the_gas));
        assert!(fine.abs() < 0.004, "{fine}");
        // First order in the length of a cell, and what is left goes to zero.
        assert!((coarse / middle - 2.0).abs() < 0.05 && (middle / fine - 2.0).abs() < 0.05, "{coarse} {middle} {fine}");
        assert!((2.0 * fine - middle).abs() < 2e-5, "{}", 2.0 * fine - middle);
    }
}

/// The published shells cannot catch a kiln whose bed runs with the gas (`KILN.md`), so the exact answer has to.
#[test]
fn a_kiln_that_runs_the_wrong_way_misses_the_counterflow_answer() {
    let miss = cooled(240, true) - exact(false);
    assert!(miss < -0.15, "{miss}");
}

/// `reference/kiln1d.py` was written first, in another language, with another linear solver. With the same simple wall
/// the two must agree cell by cell, for a fitted kiln and for a blind one.
#[test]
fn the_radial_kiln_is_the_reference_kiln() {
    let references = [include_str!("../reference/kiln-elizabeth.json"), include_str!("../reference/kiln-mugher.json")];
    for (kiln, reference) in plants(Wall::Radial).iter().zip(references) {
        let reference = Json::parse(reference).unwrap();
        let series = |json: &Json| -> Vec<f64> {
            let Json::Str(text) = json else { panic!("not a series") };
            text.split(' ').map(|v| v.parse().unwrap()).collect()
        };
        let same = |name: &str, got: &[f64], within: f64| {
            let want = series(reference.get(name).unwrap_or_else(|| panic!("the reference has no {name}")));
            assert_eq!(got.len(), want.len(), "{name}");
            for (i, (g, w)) in got.iter().zip(&want).enumerate() {
                assert!((g - w).abs() <= within, "{} {name}, cell {i}: {g} is not {w}", kiln.case.name);
            }
        };
        let [depth, fill, speed] = kiln.bed_shape();
        same("x_m", &kiln.x, 1e-4);
        same("bed_depth_m", depth, 2e-6);
        same("fill", fill, 2e-6);
        same("bed_m_s", speed, 2e-6);
        same("rpm", &[kiln.rpm], 1e-4);
        same("residence_min", &[kiln.minutes], 1e-3);
        same("residence_saeman_min", &[kiln.saeman_minutes], 1e-3);
        same("gas_c", &kiln.gas_c(), 0.05);
        same("bed_c", &kiln.bed_c(), 0.05);
        same("bed_surface_c", &kiln.bed_surface_c(), 0.05);
        same("wall_c", &kiln.wall_c(), 0.05);
        same("shell_c", &kiln.shell_by_cell_c(), 0.05);
        same("gas_m_s", &kiln.gas_m_s(), 1e-3);
        same("co2_mol_s", &kiln.co2_mol_s(), 1e-2);
        same("wall_resistance_m2k_w", &kiln.resistance, 5e-5);
        same("discharge_c", &[kiln.discharge_c()], 0.03);
        same("o2_dry_pct", &[kiln.o2_dry_pct()], 1e-3);
        same("unexplained_share_of_fuel", &[kiln.unexplained], 5e-5);
        for (which, name) in ["calcite", "belite", "aluminates", "alite"].iter().enumerate() {
            let want = series(reference.get("reacted").unwrap().get(name).unwrap());
            for (g, w) in kiln.reacted(which).iter().zip(&want) {
                assert!((g - w).abs() < 2e-4, "{name}: {g} is not {w}");
            }
        }
    }
}

#[test]
fn heat_in_is_heat_out() {
    for wall in [Wall::Radial, Wall::Solid] {
        for kiln in plants(wall) {
            let left = kiln.balance();
            assert!(left.abs() < 1e-6, "{} {wall:?}: {left}", kiln.case.name);
        }
    }
}

/// The steel, and heat that moves along the wall, change the shell by a few degrees at the edges of the fitted zones.
/// The heat that enters the wall is what the rest of the kiln sees, and that hardly moves.
#[test]
fn a_solid_wall_smooths_the_shell_and_leaves_the_kiln_alone() {
    let [radial, solid] = [Wall::Radial, Wall::Solid].map(|w| &plants(w)[1]);
    let most = |a: Vec<f64>, b: Vec<f64>| a.iter().zip(&b).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    let shell = most(radial.shell_by_cell_c(), solid.shell_by_cell_c());
    let gas = most(radial.gas_c(), solid.gas_c());
    let roughness = |t: Vec<f64>| t.windows(2).map(|w| (w[1] - w[0]) * (w[1] - w[0])).sum::<f64>();
    println!("greatest difference: shell {shell:.2} C, gas {gas:.2} C");
    assert!(shell > 0.5 && shell < 30.0, "{shell}");
    assert!(gas < 3.0, "{gas}");
    assert!(roughness(solid.shell_by_cell_c()) < roughness(radial.shell_by_cell_c()));
}

#[test]
fn residence_time_is_the_published_formula() {
    let kiln = Kiln::new(&case(MUGHER), 60, Wall::Radial).unwrap();
    let slope = 0.035_f64.atan().to_degrees();
    let by_hand = 1.77 * 40.0_f64.sqrt() * 66.0 / (slope * (4.4 - 2.0 * 0.23) * 3.855);
    assert!((kiln.minutes - by_hand).abs() < 1e-9, "{} is not {by_hand}", kiln.minutes);
    assert!((kiln.saeman_minutes / kiln.minutes - 1.13).abs() < 0.03, "{}", kiln.saeman_minutes);
}

/// The gate's first wrong kiln: with or without its coating, bare steel cannot have the shell that was published.
#[test]
fn a_kiln_without_its_brick_does_not_have_the_published_shell() {
    let mut whole = Kiln::new(&case(MUGHER), 60, Wall::Radial).unwrap();
    whole.fit(false).unwrap();
    let fitted = whole.profile.unwrap();
    let mut bare = case(MUGHER);
    bare.inputs.brick_thickness_m = 0.0;
    for coating in [1.0, 0.0] {
        let mut wall = fitted.clone();
        wall.resistance.iter_mut().for_each(|r| *r *= coating);
        let mut kiln = Kiln::new(&bare, 60, Wall::Solid).unwrap();
        kiln.with_wall_of(&wall).unwrap();
        let (rms, _) = kiln.shell_error();
        assert!(rms > 1.5 * kiln.case.shell.spread(), "{rms} C with {coating} of the coating");
    }
}

#[test]
fn an_answer_that_did_not_settle_is_an_error() {
    let mut kiln = Kiln::new(&case(MUGHER), 60, Wall::Radial).unwrap();
    kiln.most_turns = 3;
    assert!(kiln.solve().unwrap_err().contains("no steady state found"));
    let mut lost = case(MUGHER);
    lost.inputs.secondary_air_c = f64::NAN;
    assert!(Kiln::new(&lost, 60, Wall::Radial).unwrap().solve().is_err());
}
