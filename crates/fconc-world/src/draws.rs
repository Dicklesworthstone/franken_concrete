//! Random numbers fixed by their key alone, so two dispatchers meet the same orders, traffic and pours.

use fconc_core::blake3::hash_bytes;

/// What a number is for. The position in this list is part of the key, so new streams go at the end.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stream {
    /// How many orders the day has.
    Orders,
    /// A site's distance east of the middle; on real ground, the new home that it is.
    SiteX,
    /// A site's distance north of the middle.
    SiteY,
    /// An order's volume.
    Size,
    /// The time the customer asked for.
    Start,
    /// Whether an order comes in during the day.
    SameDay,
    /// When it comes in.
    Called,
    /// Whether an order will be cancelled.
    Cancels,
    /// When.
    Cancelled,
    /// Whether a plant will stop.
    Stops,
    /// When.
    Stopped,
    /// For how long.
    StopLength,
    /// Seconds in the loading bay.
    Batch,
    /// Seconds in the plant's yard after loading.
    Yard,
    /// Seconds from plant to site.
    Out,
    /// Seconds of discharge.
    Pour,
    /// Seconds of washing at the site.
    Wash,
    /// Seconds from site to plant.
    Back,
    /// A load's slump five minutes after loading.
    Slump,
    /// What the scale shows for one material of a load.
    Weight,
    /// Which measured gain a site's water has.
    Water,
    /// How long after the ordered time a site is ready.
    Ready,
}

/// A whole number below 2^32, uniform, fixed by its key.
#[must_use]
pub fn draw(seed: u64, stream: Stream, entity: u64, index: u64) -> u32 {
    let mut key = [0_u8; 40];
    key[..8].copy_from_slice(b"fcworld1");
    for (field, number) in key[8..].chunks_exact_mut(8).zip([seed, stream as u64, entity, index]) {
        field.copy_from_slice(&number.to_le_bytes());
    }
    let hash = hash_bytes(&key).0;
    u32::from_le_bytes([hash[0], hash[1], hash[2], hash[3]])
}

/// `part` of the way through `whole`, as a draw gives it: `whole * draw / 2^32`, rounded down.
#[must_use]
pub fn share(draw: u32, whole: i64) -> i64 {
    (i64::from(draw) * whole) >> 32
}

/// A number from `low` to `high`, both included.
#[must_use]
pub fn between(draw: u32, low: i64, high: i64) -> i64 {
    low + share(draw, high - low + 1)
}

/// The least and the most that [`around`] gives.
#[must_use]
pub fn ends(mean: i64, spread_ppm: i64) -> [i64; 2] {
    [1_000_000 - spread_ppm, 1_000_000 + spread_ppm].map(|share| mean * share / 1_000_000)
}

/// A number within `spread_ppm` millionths of `mean`, either way.
#[must_use]
pub fn around(draw: u32, mean: i64, spread_ppm: i64) -> i64 {
    let [low, high] = ends(mean, spread_ppm);
    between(draw, low, high)
}
