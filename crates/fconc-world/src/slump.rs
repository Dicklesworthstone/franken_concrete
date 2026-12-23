//! What a site does about a load's slump, on days whose sites test it (plan §44.29, BD-116).
//!
//! The plant aims at the ordered slump for the mean way out. A site takes a load within ASTM C94's inch of it. A load
//! that is too stiff gets water once, and is tested again when that is mixed in. How fast slump is lost and what water
//! gives back were measured in truck mixers, by two different studies.
//!
//! `reference/slump.py` is a second implementation.

use crate::day::{Day, YARD};
use crate::draws::{Stream, between, draw, share};
use crate::load::{Setting, TARGET_UM, TOLERANCE_UM, slump};

/// Seconds of mixing after water goes in: 30 turns of the drum (ASTM C94/C94M-20, 12.7), at 12 a minute, which is
/// assumed.
pub const MIXING: i64 = 150;
/// How much of the mix's water the plant keeps back for the site, in thousandths of a pound per cubic yard: 5% of
/// 302 lb, as in one of the Texas trials below. Assumed.
pub const HELD: i64 = 15_000;
const INCH_UM: i64 = 25_400;
/// NRMCA, CIP 26 (2014), p. 1, "a rule of thumb that works reasonably well": 10 lb of water for each cubic yard raise
/// the slump by an inch.
const POUNDS_PER_INCH: i64 = 10;
/// CTR 1117-1 (Texas, 1988), figures 4.1 to 4.4, pp. 45-48, with the water of tables 3.1 to 3.4, pp. 32-35: concrete of
/// 90 to 99 °F in truck mixers, tested before and after water went in. Each is (pounds for each cubic yard, quarter
/// inches gained). The first eight are of 5 sacks of cement, the others of 7.
pub const GAINS: [(i64, i64); 18] = [
    (12, 7),
    (24, 14),
    (12, 5),
    (12, 2),
    (24, 6),
    (12, 16),
    (12, 5),
    (12, 10),
    (15, 12),
    (29, 12),
    (15, 7),
    (15, 19),
    (15, 11),
    (15, 11),
    (24, 7),
    (15, 13),
    (15, 14),
    (15, 8),
];

/// The slump after `turning` seconds in the drum, when it was `first` after five minutes, at 4 turns a minute and
/// without retarder.
///
/// A site has to decide outside the measured minutes too, and there the nearest of them stands in. No truck on the
/// days' maps gets there.
#[must_use]
pub fn left(first: i64, turning: i64) -> i64 {
    slump(&Setting::default(), first, turning.clamp(300, 7200)).expect("these minutes and this speed were measured")
}

/// The slump after five minutes of a load that has `slump` after `turning` seconds.
#[must_use]
pub fn back(slump: i64, turning: i64) -> i64 {
    slump * 1_000_000 / left(1_000_000, turning)
}

/// How far the slump that a plant gives a load is from what it wanted.
pub(crate) fn off(day: &Day, order: usize, number: u64) -> i64 {
    between(draw(day.seed, Stream::Slump, day.orders[order].key, number), -TOLERANCE_UM, TOLERANCE_UM)
}

/// The slump after five minutes that `plant` gives a load, so that it arrives with the ordered one, or nearly.
#[must_use]
pub fn first(day: &Day, plant: usize, order: usize, number: u64) -> i64 {
    let way = YARD + day.plants[plant].out_mean(day.orders[order].site);
    back(TARGET_UM, way) + off(day, order, number)
}

/// Whether a site takes the load.
#[must_use]
pub fn fits(first: i64, turning: i64) -> bool {
    (left(first, turning) - TARGET_UM).abs() <= TOLERANCE_UM
}

/// Whether the load is so stiff that water would help.
#[must_use]
pub fn stiff(first: i64, turning: i64) -> bool {
    left(first, turning) < TARGET_UM - TOLERANCE_UM
}

/// The water that a site adds to a stiff load, in thousandths of a pound per cubic yard: what the rule asks for, and
/// no more than the plant kept back.
#[must_use]
pub fn dose(first: i64, turning: i64) -> i64 {
    HELD.min((TARGET_UM - left(first, turning)) * 1000 * POUNDS_PER_INCH / INCH_UM)
}

/// What the slump after five minutes would have been, had the load always had the slump that the site's water gives it
/// after `turning` seconds. The load's own draw picks one of [`GAINS`].
#[must_use]
pub fn after_water(day: &Day, order: usize, number: u64, first: i64, turning: i64) -> i64 {
    let which = share(draw(day.seed, Stream::Water, day.orders[order].key, number), GAINS.len() as i64);
    wetter(first, turning, GAINS[which as usize])
}

/// The same with one gain, which is (pounds for each cubic yard, quarter inches gained).
fn wetter(first: i64, turning: i64, (pounds, quarters): (i64, i64)) -> i64 {
    back(left(first, turning) + dose(first, turning) * quarters * INCH_UM / (4000 * pounds), turning)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers of `reference/test_slump.py`, by hand: a load of 2 in after an hour wants 1.94 in more. The rule
    /// says 19.4 lb and the plant kept back 15. The truck that gained 1.25 in from 12 lb makes that 1.56 in.
    #[test]
    fn water_by_hand() {
        let first = back(2 * INCH_UM, 3600);
        assert_eq!(dose(first, 3600), HELD);
        let after = left(wetter(first, 3600, (12, 5)), 3600);
        assert!((after - 2 * INCH_UM - 25 * INCH_UM / 16).abs() < 20, "{after} micrometres");
        let first = back(TARGET_UM - INCH_UM / 4, 3600);
        assert!((dose(first, 3600) - 2_500).abs() < 3, "a quarter of an inch short takes 2.5 lb");
    }

    /// 1.35 inches for a gallon of 8.345 lb in each cubic yard, on average.
    #[test]
    fn the_gains_have_the_mean_of_their_figures() {
        let inches = GAINS.map(|(pounds, quarters)| quarters as f64 / 4.0 / (pounds as f64 / 8.345));
        assert!((inches.iter().sum::<f64>() / 18.0 - 1.35).abs() < 0.005, "{inches:?}");
    }
}
