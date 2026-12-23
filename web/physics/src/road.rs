//! A road surface to drive over. This is our own code; FrankenSim has no road.
//!
//! ISO 8608 describes a road by how much roughness it has at each wavelength:
//! `G(n) = G0 (n / 0.1)^-2` for `n` from 0.011 to 2.83 cycles a metre, with `G0`
//! of 64e-6 m^3 in the middle of class B (<https://www.iso.org/standard/71202.html>).
//! The heights here are a sum of waves with that spectrum. Left and right wheel
//! tracks follow a surface that is equally rough in every direction, which fixes
//! how alike they are at each wavelength (Kamash and Robson, Journal of Sound
//! and Vibration 54, 1977, <https://doi.org/10.1016/0022-460X(77)90412-6>): `x K1(x)` with `x = 2 pi n` times the track.
//!
//! A tyre rides on the mean over its contact patch. As in the International
//! Roughness Index, that is a moving average over 250 mm (Sayers, Transportation
//! Research Record 1501, 1995,
//! <https://onlinepubs.trb.org/Onlinepubs/trr/1995/1501/1501-001.pdf>).

const TAU: f64 = core::f64::consts::TAU;
const PI: f64 = core::f64::consts::PI;

/// `G0` in the middle of class B, a good road [m^3].
pub const CLASS_B: f64 = 64.0e-6;
/// Wavenumbers that ISO 8608 covers [cycles/m].
const LEAST: f64 = 0.011;
const MOST: f64 = 2.83;
/// The road repeats after this far [m], and is kept at this many points.
pub const LAP: f64 = 512.0;
const POINTS: usize = 8_192;
const PATCH: f64 = 0.25;

/// Which wheels meet a bump.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Both,
    Left,
    Right,
}

/// Something raised or sunk across the road: a smooth hump of this height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bump {
    /// Middle of the hump along the road, its whole length and its height [m].
    /// A negative height is a hole.
    pub at_m: f64,
    pub length_m: f64,
    pub height_m: f64,
    pub side: Side,
}

/// Height of the road under the left and the right wheels.
#[derive(Debug, Clone)]
pub struct Road {
    tracks: [Vec<f64>; 2],
    pub bumps: Vec<Bump>,
}

/// How alike two tracks are at `x = 2 pi n * track`: `x K1(x)`, one when they are
/// close and nothing when they are far apart against the wavelength.
fn likeness(x: f64) -> f64 {
    // K1(x) is the integral of exp(-x cosh t) cosh t. Even steps are enough.
    const STEP: f64 = 0.05;
    let mut sum = 0.5 * (-x).exp();
    for k in 1..200 {
        let c = (STEP * f64::from(k)).cosh();
        if x * c > 700.0 {
            break;
        }
        sum += (-x * c).exp() * c;
    }
    (x * sum * STEP).min(1.0)
}

/// A small generator of even numbers from 0 to 1 (SplitMix64).
fn evenly(seed: u32) -> impl FnMut() -> f64 {
    let mut state = u64::from(seed) ^ 0x5bf0_3635_dcf2_9e21;
    move || {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1_u64 << 53) as f64
    }
}

impl Road {
    /// A road of roughness `g0` [m^3] whose wheel tracks are `track_m` apart.
    /// Nothing at all makes it flat.
    #[must_use]
    pub fn new(g0: f64, track_m: f64, seed: u32) -> Self {
        let mut tracks = [vec![0.0; POINTS], vec![0.0; POINTS]];
        if g0 > 0.0 {
            let mut even = evenly(seed);
            let first = (LEAST * LAP).ceil() as usize;
            let last = (MOST * LAP).floor() as usize;
            for wave in first..=last {
                let n = wave as f64 / LAP;
                let patch = PI * n * PATCH;
                let height = (2.0 * g0 * (0.1 / n).powi(2) / LAP).sqrt() * patch.sin() / patch;
                let alike = likeness(TAU * n * track_m);
                let own = (1.0 - alike * alike).sqrt();
                let (a, b) = (TAU * even(), TAU * even());
                // Go round the circle one point at a time.
                let (turn_s, turn_c) = (TAU * wave as f64 / POINTS as f64).sin_cos();
                let (mut p, mut q) = ([a.cos(), a.sin()], [b.cos(), b.sin()]);
                let turn = |v: [f64; 2]| {
                    [
                        v[0] * turn_c - v[1] * turn_s,
                        v[0] * turn_s + v[1] * turn_c,
                    ]
                };
                let [left, right] = &mut tracks;
                for (l, r) in left.iter_mut().zip(right.iter_mut()) {
                    *l += height * p[0];
                    *r += height * (alike * p[0] + own * q[0]);
                    p = turn(p);
                    q = turn(q);
                }
            }
        }
        Self {
            tracks,
            bumps: Vec::new(),
        }
    }

    /// Height [m] and slope of the road `at` metres along, under the left (0) or
    /// the right (1) wheels.
    #[must_use]
    pub fn under(&self, side: usize, at: f64) -> (f64, f64) {
        let track = &self.tracks[side.min(1)];
        let u = (at / LAP).rem_euclid(1.0) * POINTS as f64;
        let i = u.floor();
        let t = u - i;
        let p = |k: usize| track[(i as usize + POINTS - 1 + k) % POINTS];
        let (a, b, c, d) = (p(0), p(1), p(2), p(3));
        // A smooth curve through the points on either side.
        let (c1, c2, c3) = (
            0.5 * (c - a),
            a - 2.5 * b + 2.0 * c - 0.5 * d,
            0.5 * (d - a) + 1.5 * (b - c),
        );
        let mut height = b + t * (c1 + t * (c2 + t * c3));
        let mut slope = (c1 + t * (2.0 * c2 + t * 3.0 * c3)) * POINTS as f64 / LAP;
        for bump in &self.bumps {
            let met = match bump.side {
                Side::Both => true,
                Side::Left => side == 0,
                Side::Right => side == 1,
            };
            let x = (at - bump.at_m) / bump.length_m;
            if met && x.abs() < 0.5 {
                height += bump.height_m * 0.5 * (1.0 + (TAU * x).cos());
                slope -= bump.height_m * PI / bump.length_m * (TAU * x).sin();
            }
        }
        (height, slope)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mean square height between two wavelengths is the area under ISO's
    /// line, and it is read back here by projecting the road on each wave.
    #[test]
    fn the_road_is_as_rough_as_class_b() {
        let road = Road::new(CLASS_B, 1.95, 4);
        for (from, to) in [(0.02, 0.05), (0.05, 0.2), (0.2, 0.8)] {
            let mut power = [0.0; 2];
            let waves = (from * LAP) as usize..(to * LAP) as usize;
            for wave in waves.clone() {
                for (side, power) in power.iter_mut().enumerate() {
                    let (mut re, mut im) = (0.0, 0.0);
                    for (k, h) in road.tracks[side].iter().enumerate() {
                        let (s, c) = (TAU * (wave * k % POINTS) as f64 / POINTS as f64).sin_cos();
                        re += h * c;
                        im += h * s;
                    }
                    let amplitude = 2.0 * re.hypot(im) / POINTS as f64;
                    *power += 0.5 * amplitude * amplitude;
                }
            }
            let line: f64 = waves
                .map(|w| {
                    let n = w as f64 / LAP;
                    let patch = PI * n * PATCH;
                    CLASS_B * (0.1 / n).powi(2) / LAP * (patch.sin() / patch).powi(2)
                })
                .sum();
            println!(
                "{from} to {to} cycles/m: left {:.2} mm, right {:.2} mm, class B {:.2} mm",
                power[0].sqrt() * 1e3,
                power[1].sqrt() * 1e3,
                line.sqrt() * 1e3
            );
            assert!((power[0] / line - 1.0).abs() < 1e-6);
            // The right track is part the left's waves and part its own.
            assert!((power[1] / line - 1.0).abs() < 0.35);
        }
    }

    /// Long waves lift both wheels together and short ones do not. K1(1) is 0.60191.
    #[test]
    fn long_waves_cross_the_road_and_short_ones_do_not() {
        assert!((likeness(1.0) - 0.601_907_2).abs() < 1e-6);
        assert!(likeness(0.02) > 0.998 && likeness(12.0) < 1e-3);
    }

    /// The slope is the slope of the height, bump and all.
    #[test]
    fn slopes_match_heights() {
        let mut road = Road::new(CLASS_B, 1.95, 9);
        road.bumps.push(Bump {
            at_m: 40.0,
            length_m: 3.7,
            height_m: 0.075,
            side: Side::Left,
        });
        for k in 0..400 {
            let at = 38.0 + 0.0101 * f64::from(k);
            for side in 0..2 {
                let e = 1e-5;
                let by_hand = (road.under(side, at + e).0 - road.under(side, at - e).0) / (2.0 * e);
                assert!((by_hand - road.under(side, at).1).abs() < 1e-5, "at {at}");
            }
        }
        assert!(road.under(0, 40.0).0 - road.under(1, 40.0).0 > 0.05);
    }
}
