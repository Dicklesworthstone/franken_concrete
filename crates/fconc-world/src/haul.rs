//! The least that goods must travel from where they start to where they are used (plan §44.26, BD-113).
//!
//! [`least_haul`] moves every ton from an origin to a place for the fewest ton-metres, in whole numbers. Its answer
//! need not be trusted: [`Plan::proven`] checks that the plan ships and delivers every ton, and works out from the
//! origins' values a floor that no plan can beat. The plan is the least when its haul equals that floor.
//!
//! An origin may have several sites, each able to ship any part of its tons. A distance is the straight line through
//! the ground between two points on the earth, so no road or railway is shorter.
//! `tools/twin/haul_table.py` solves the same problem a second time.

use std::collections::{BTreeMap, VecDeque};

/// A point on the earth, in whole metres from its centre along three axes.
pub type Point = [i64; 3];

/// The whole metres between two points, rounded down.
#[must_use]
pub fn metres(a: Point, b: Point) -> i64 {
    let square: u64 = a.iter().zip(b).map(|(p, q)| p.abs_diff(q).pow(2)).sum();
    i64::try_from(square.isqrt()).expect("the root of a 64-bit number fits")
}

/// For each origin, the metres from its nearest site to each place. An origin without a site has no row to give.
#[must_use]
pub fn costs(origins: &[Vec<Point>], places: &[Point]) -> Option<Vec<Vec<i64>>> {
    let nearest = |sites: &Vec<Point>, place: &Point| sites.iter().map(|site| metres(*site, *place)).min();
    origins.iter().map(|sites| places.iter().map(|place| nearest(sites, place)).collect()).collect()
}

/// `total` split into whole parts in proportion to `weights`; what rounding leaves goes to the largest remainders, and
/// of equal ones to the first. `None` if the weights add up to nothing or one of these numbers is negative.
#[must_use]
pub fn shares(total: i64, weights: &[i64]) -> Option<Vec<i64>> {
    let whole: i64 = weights.iter().sum();
    if whole <= 0 || total < 0 || weights.iter().any(|w| *w < 0) {
        return None;
    }
    let mut parts: Vec<i64> = weights.iter().map(|w| total * w / whole).collect();
    let mut order: Vec<usize> = (0..weights.len()).collect();
    order.sort_by_key(|i| (std::cmp::Reverse(total * weights[*i] % whole), *i));
    let left = usize::try_from(total - parts.iter().sum::<i64>()).ok()?;
    for i in order.into_iter().take(left) {
        parts[i] += 1;
    }
    Some(parts)
}

/// What each origin ships where, and what an origin is worth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// For each origin, the tons it ships to each place it serves.
    pub sent: Vec<BTreeMap<usize, i64>>,
    /// What one more ton at an origin saves, in ton-metres, if the origin worth least ships one ton less.
    pub values: Vec<i64>,
}

impl Plan {
    /// The ton-metres of the plan.
    #[must_use]
    pub fn haul(&self, cost: &[Vec<i64>]) -> i64 {
        self.sent.iter().zip(cost).flat_map(|(places, row)| places.iter().map(move |(j, tons)| tons * row[*j])).sum()
    }

    /// True if the plan ships every origin's tons, meets every demand, and has the haul of the floor that follows from
    /// its values: whatever the values are, no plan can travel less than that floor.
    #[must_use]
    pub fn proven(&self, cost: &[Vec<i64>], supply: &[i64], demand: &[i64]) -> bool {
        if self.sent.len() != supply.len() || self.values.len() != supply.len() || cost.len() != supply.len() {
            return false;
        }
        let mut met = vec![0; demand.len()];
        for (places, tons) in self.sent.iter().zip(supply) {
            for (j, sent) in places {
                if *sent <= 0 || *j >= met.len() {
                    return false;
                }
                met[*j] += sent;
            }
            if places.values().sum::<i64>() != *tons {
                return false;
            }
        }
        let served = |(j, tons): (usize, &i64)| {
            tons * cost.iter().zip(&self.values).map(|(row, value)| row[j] + value).min().unwrap_or(0)
        };
        let floor = demand.iter().enumerate().map(served).sum::<i64>()
            - supply.iter().zip(&self.values).map(|(tons, value)| tons * value).sum::<i64>();
        met == demand && self.haul(cost) == floor
    }
}

/// The state of the search: who serves what, and what it would cost to change that.
struct Search<'a> {
    cost: &'a [Vec<i64>],
    sent: Vec<BTreeMap<usize, i64>>,
    /// `hand[i][k]` is what it costs for `k` to take one ton over from `i`, and the place where that is cheapest.
    hand: Vec<Vec<Option<(i64, usize)>>>,
}

impl Search<'_> {
    /// Origin `i` serves `tons` more at a place, or fewer, and its row of `hand` follows.
    fn give(&mut self, i: usize, place: usize, tons: i64) {
        let held = self.sent[i].get(&place).copied().unwrap_or(0);
        let now = held + tons;
        if now == 0 {
            self.sent[i].remove(&place);
        } else {
            self.sent[i].insert(place, now);
        }
        let mine = &self.cost[i];
        for (k, theirs) in self.cost.iter().enumerate() {
            let best = &mut self.hand[i][k];
            if k == i {
                continue;
            }
            if held == 0 {
                let new = (theirs[place] - mine[place], place);
                if best.is_none_or(|old| new < old) {
                    *best = Some(new);
                }
            } else if now == 0 && best.is_some_and(|(_, at)| at == place) {
                *best = self.sent[i].keys().map(|j| (theirs[*j] - mine[*j], *j)).min();
            }
        }
    }

    /// Shortens the distances through chains of changes, and says from which origin each one is then reached.
    fn chains(&self, dist: &mut [Option<i64>]) -> Vec<Option<usize>> {
        let mut before = vec![None; dist.len()];
        let mut changed: VecDeque<usize> = (0..dist.len()).filter(|i| dist[*i].is_some()).collect();
        while let Some(i) = changed.pop_front() {
            let Some(so_far) = dist[i] else { continue };
            for (k, step) in self.hand[i].iter().enumerate() {
                let Some((step, _)) = step else { continue };
                if dist[k].is_none_or(|old| so_far + step < old) {
                    dist[k] = Some(so_far + step);
                    before[k] = Some(i);
                    if !changed.contains(&k) {
                        changed.push_back(k);
                    }
                }
            }
        }
        before
    }
}

/// The plan with the fewest ton-metres, or `None` when the two sides do not add up to the same tons, one of them is
/// negative, or nothing is shipped. `cost` has a row for each origin and a column for each place.
///
/// One place after another is served over the cheapest chain of changes: an origin with tons to spare takes a place
/// over from another origin, which then serves the next one. Such a plan stays the least for the places served so far.
#[must_use]
pub fn least_haul(cost: &[Vec<i64>], supply: &[i64], demand: &[i64]) -> Option<Plan> {
    let n = supply.len();
    let shaped = cost.len() == n && cost.iter().all(|row| row.len() == demand.len());
    let total: i64 = supply.iter().sum();
    if !shaped || total <= 0 || total != demand.iter().sum::<i64>() || supply.iter().chain(demand).any(|t| *t < 0) {
        return None;
    }
    let mut spare = supply.to_vec();
    let mut search = Search { cost, sent: vec![BTreeMap::new(); n], hand: vec![vec![None; n]; n] };
    let mut order: Vec<usize> = (0..demand.len()).collect();
    order.sort_by_key(|j| (std::cmp::Reverse(demand[*j]), *j));
    for j in order {
        let mut need = demand[j];
        while need > 0 {
            let mut dist: Vec<Option<i64>> = cost.iter().map(|row| Some(row[j])).collect();
            let before = search.chains(&mut dist);
            let end = (0..n).filter(|i| spare[*i] > 0).min_by_key(|i| (dist[*i], *i))?;
            // The chain runs back from the origin with tons to spare to the one that serves this place.
            let (mut moves, mut last) = (Vec::new(), end);
            while let Some(i) = before[last] {
                moves.push((i, last, search.hand[i][last]?.1));
                last = i;
            }
            let held = moves.iter().map(|(i, _, place)| search.sent[*i][place]).min().unwrap_or(need);
            let tons = need.min(spare[end]).min(held);
            for (i, k, place) in moves {
                search.give(i, place, -tons);
                search.give(k, place, tons);
            }
            search.give(last, j, tons);
            spare[end] -= tons;
            need -= tons;
        }
    }
    // An origin that ships nothing gives nothing up, so the values are counted from the one worth least that ships.
    let ships: Vec<usize> = (0..n).filter(|i| !search.sent[*i].is_empty()).collect();
    let from = |origin: usize| {
        let mut dist = vec![None; n];
        dist[origin] = Some(0);
        search.chains(&mut dist);
        dist.into_iter().collect::<Option<Vec<i64>>>()
    };
    let first = from(*ships.first()?)?;
    let least = ships.into_iter().max_by_key(|i| (first[*i], std::cmp::Reverse(*i)))?;
    let values = from(least)?.into_iter().map(|d| -d).collect();
    Some(Plan { sent: search.sent, values })
}

#[cfg(test)]
mod tests {
    use super::{Plan, costs, least_haul, metres, shares};
    use std::collections::BTreeMap;

    /// The fewest ton-metres of all plans, by trying every way to serve one ton after another.
    fn tried(cost: &[Vec<i64>], supply: &mut [i64], demand: &[i64], j: usize, served: i64) -> i64 {
        if j == demand.len() {
            return 0;
        }
        if served == demand[j] {
            return tried(cost, supply, demand, j + 1, 0);
        }
        let mut best = i64::MAX;
        for i in 0..supply.len() {
            if supply[i] > 0 {
                supply[i] -= 1;
                let rest = tried(cost, supply, demand, j, served + 1);
                best = best.min(rest.saturating_add(cost[i][j]));
                supply[i] += 1;
            }
        }
        best
    }

    /// Small problems from a fixed rule, with ties, an origin that ships nothing and a place that takes nothing.
    fn small(seed: i64) -> (Vec<Vec<i64>>, Vec<i64>, Vec<i64>) {
        let mut state = seed * 7919 + 11;
        let mut next = |below: i64| {
            state = (state * 48271) % 2_147_483_647;
            state % below
        };
        let cost: Vec<Vec<i64>> = (0..3).map(|_| (0..4).map(|_| next(6)).collect()).collect();
        let (mut supply, mut demand) = (vec![0; 3], vec![0; 4]);
        for _ in 0..7 {
            supply[usize::try_from(next(3)).unwrap()] += 1;
            demand[usize::try_from(next(4)).unwrap()] += 1;
        }
        (cost, supply, demand)
    }

    #[test]
    fn no_other_plan_travels_less() {
        for seed in 0..60 {
            let (cost, supply, demand) = small(seed);
            let plan = least_haul(&cost, &supply, &demand).unwrap();
            assert!(plan.proven(&cost, &supply, &demand), "{seed}: {plan:?}");
            assert_eq!(plan.haul(&cost), tried(&cost, &mut supply.clone(), &demand, 0, 0), "{seed}");
        }
    }

    #[test]
    fn a_value_is_what_one_more_ton_saves() {
        // Two origins on a line of three places: each ton moved from the far one to the near one saves 90 metres.
        let cost = vec![vec![10, 20, 100], vec![100, 110, 5]];
        let plan = least_haul(&cost, &[2, 3], &[2, 2, 1]).unwrap();
        let more = least_haul(&cost, &[3, 2], &[2, 2, 1]).unwrap();
        assert_eq!(plan.haul(&cost) - more.haul(&cost), 90);
        assert_eq!(plan.values, [90, 0]);
    }

    #[test]
    fn a_far_origin_that_ships_nothing_does_not_spoil_the_proof() {
        let cost = vec![vec![1, 9], vec![9, 1], vec![50, 50]];
        let plan = least_haul(&cost, &[1, 1, 0], &[1, 1]).unwrap();
        assert!(plan.haul(&cost) == 2 && plan.proven(&cost, &[1, 1, 0], &[1, 1]), "{plan:?}");
    }

    #[test]
    fn a_plan_that_is_not_the_least_or_not_whole_is_not_proven() {
        let cost = vec![vec![1, 9], vec![9, 1]];
        let least = least_haul(&cost, &[1, 1], &[1, 1]).unwrap();
        assert!(least.proven(&cost, &[1, 1], &[1, 1]));
        let crossed = Plan { sent: vec![BTreeMap::from([(1, 1)]), BTreeMap::from([(0, 1)])], ..least.clone() };
        assert!(!crossed.proven(&cost, &[1, 1], &[1, 1]));
        let short = Plan { sent: vec![BTreeMap::from([(0, 1)]), BTreeMap::new()], ..least.clone() };
        assert!(!short.proven(&cost, &[1, 1], &[1, 1]));
        let wrong = Plan { values: vec![50, 0], ..least };
        assert!(!wrong.proven(&cost, &[1, 1], &[1, 1]));
    }

    #[test]
    fn sides_that_do_not_match_have_no_plan() {
        let cost = vec![vec![1, 2]];
        assert_eq!(least_haul(&cost, &[3], &[1, 1]), None);
        assert_eq!(least_haul(&cost, &[2], &[3, -1]), None);
        assert_eq!(least_haul(&cost, &[0], &[0, 0]), None);
        assert_eq!(least_haul(&cost, &[1, 1], &[1, 1]), None);
    }

    #[test]
    fn shares_add_up() {
        assert_eq!(shares(10, &[1, 1, 1]), Some(vec![4, 3, 3]));
        assert_eq!(shares(7, &[3, 0, 5, 2]), Some(vec![2, 0, 4, 1]));
        assert_eq!(shares(0, &[2, 3]), Some(vec![0, 0]));
        assert_eq!(shares(5, &[0, 0]), None);
        assert_eq!(shares(5, &[4, -1]), None);
    }

    #[test]
    fn a_distance_is_a_straight_line() {
        assert_eq!(metres([0, 0, 0], [3, 4, 12]), 13);
        // From pole to pole through the ground, not around it.
        assert_eq!(metres([0, 0, 6_356_752], [0, 0, -6_356_752]), 12_713_504);
        let near = costs(&[vec![[0, 0, 0], [10, 0, 0]]], &[[9, 0, 0], [1, 0, 0]]);
        assert_eq!(near, Some(vec![vec![1, 1]]));
        assert_eq!(costs(&[Vec::new()], &[[0, 0, 0]]), None);
    }
}
