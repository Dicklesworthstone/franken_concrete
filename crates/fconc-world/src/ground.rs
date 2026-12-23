//! Real ground for a day: real plants, the places where homes were built, and the metres by road between them (plan
//! §44.28, BD-115).
//!
//! `tools/twin/ground_table.py` builds the table that [`Ground::read`] takes. Orders, trucks, times and costs stay made
//! up; only the map is real. `reference/day.py` plays the same days on it, and `tests/ground.rs` requires equal logs.

use crate::day::{Plant, Point};
use crate::draws::share;
use fconc_core::gaterec::json::Json;
use std::collections::BTreeMap;
use std::sync::Arc;

/// A map to dispatch on.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ground {
    /// The plants, each with its roads to every home.
    pub plants: Vec<Plant>,
    /// Where homes were built, and how many.
    homes: Vec<(Point, i64)>,
}

fn whole(value: &Json) -> Option<i64> {
    if let Json::Int(value) = value { i64::try_from(*value).ok() } else { None }
}

fn items<'a>(table: &'a Json, key: &str) -> Option<&'a [Json]> {
    if let Some(Json::Arr(items)) = table.get(key) { Some(items) } else { None }
}

fn point(at: &[Json]) -> Option<Point> {
    let [x, y] = at else { return None };
    Some(Point { x: whole(x)?, y: whole(y)? })
}

impl Ground {
    /// The ground of a table: each plant has its point `at`, and each row of `homes` is `[x, y, new homes, name,
    /// [metres by road from each plant]]`. None without a plant or a row, for a row without new homes, for two rows in
    /// one spot, and for a row that does not have one road for each plant.
    #[must_use]
    pub fn read(table: &Json) -> Option<Self> {
        let at: Vec<Point> =
            items(table, "plants")?.iter().map(|plant| point(items(plant, "at")?)).collect::<Option<_>>()?;
        let mut roads = vec![BTreeMap::new(); at.len()];
        let mut homes = Vec::new();
        for home in items(table, "homes")? {
            let Json::Arr(row) = home else { return None };
            let [x, y, new, _, Json::Arr(metres)] = row.as_slice() else { return None };
            let (site, new) = (Point { x: whole(x)?, y: whole(y)? }, whole(new).filter(|new| *new > 0)?);
            if metres.len() != at.len() {
                return None;
            }
            for (road, metres) in roads.iter_mut().zip(metres) {
                if road.insert(site, whole(metres).filter(|metres| *metres >= 0)?).is_some() {
                    return None;
                }
            }
            homes.push((site, new));
        }
        // A share of the homes is taken in 64 bits, 32 of which are the draw's.
        let all = homes.iter().try_fold(0_i64, |sum, (_, new)| sum.checked_add(*new))?;
        if at.is_empty() || !(1..=i64::from(i32::MAX)).contains(&all) {
            return None;
        }
        let plants = at.into_iter().zip(roads).map(|(at, roads)| Plant { at, roads: Some(Arc::new(roads)) }).collect();
        Some(Self { plants, homes })
    }

    /// All the homes that were built there.
    #[must_use]
    pub fn new_homes(&self) -> i64 {
        self.homes.iter().map(|(_, new)| new).sum()
    }

    /// The place of one new home, each as likely.
    pub(crate) fn home(&self, draw: u32) -> Point {
        let mut home = share(draw, self.new_homes());
        for (site, new) in &self.homes {
            if home < *new {
                return *site;
            }
            home -= new;
        }
        unreachable!("a share of the homes is one of them")
    }
}
