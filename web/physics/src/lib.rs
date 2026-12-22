//! The moving parts of franken-concrete.com, for the browser.
//!
//! Each part is stepped by the FrankenSim crate that owns its physics, except
//! where its own page says that the solver is ours. This crate chooses the
//! inputs and reads the results. Every module lists its sources.

pub mod boom;
pub mod bridge;
pub mod crane;
pub mod drive;
pub mod drum;
pub mod grains;
pub mod road;
pub mod slump;
pub mod trees;
pub mod truck;
#[cfg(target_arch = "wasm32")]
mod web;

use fs_machine::MachineFrameSpec;
use fs_machine::gears::InvoluteGearSpec;

/// Points along the working flank of a gear tooth as `x, y` pairs [m], from
/// `fs-machine`'s involute, for the page to hold its drawn teeth against. The
/// involute starts on the base circle at angle zero.
///
/// # Errors
/// FrankenSim's own refusal, in words.
pub fn flank(
    teeth: usize,
    module_m: f64,
    pressure_rad: f64,
    internal: bool,
    steps: usize,
) -> Result<Vec<f64>, String> {
    let gear = InvoluteGearSpec {
        id: format!("z{teeth}"),
        frame: MachineFrameSpec::default(),
        teeth,
        module_m,
        pressure_angle_rad: pressure_rad,
        profile_shift: 0.0,
        addendum_coeff: 1.0,
        dedendum_coeff: 1.25,
        face_width_m: 0.06,
        is_internal: internal,
    };
    gear.validate().map_err(|e| e.to_string())?;
    let base = gear.base_radius_m();
    let roll = |r: f64| ((r / base).powi(2) - 1.0).max(0.0).sqrt();
    let (a, b) = (roll(gear.tip_radius_m()), roll(gear.root_radius_m()));
    let (from, to) = (a.min(b), a.max(b));
    let mut out = Vec::with_capacity(2 * steps + 2);
    for k in 0..=steps.max(1) {
        let t = from + (to - from) * k as f64 / steps.max(1) as f64;
        let (p, _) = gear.involute_flank_point(t).map_err(|e| e.to_string())?;
        out.extend(p);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    /// Every point of an involute lies where a taut string off the base circle
    /// puts it, and the flank ends on the tip circle.
    #[test]
    fn a_flank_unwinds_from_its_base_circle() {
        let (teeth, module, pressure) = (17, 0.0035, 20.0_f64.to_radians());
        let flank = crate::flank(teeth, module, pressure, false, 24).unwrap();
        let base = 0.5 * module * teeth as f64 * pressure.cos();
        for p in flank.chunks_exact(2) {
            let r = p[0].hypot(p[1]);
            let string = (r * r - base * base).max(0.0).sqrt() / base;
            let angle = string - string.atan();
            assert!((p[1].atan2(p[0]).abs() - angle).abs() < 1e-9);
        }
        let end = flank[flank.len() - 2].hypot(flank[flank.len() - 1]);
        assert!((end - 0.5 * module * (teeth as f64 + 2.0)).abs() < 1e-12);
    }
}
