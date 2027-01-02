//! The automatic layout paints one kind of road. Search its final tiles from
//! plot to plot before making the carts. A dock's unloading offset, the park
//! position and the viewer's preference for fewer bends are not street costs.
use super::{BUILDS, Chains, Game, Ground, Markers, Stand, Tiles, Trip, Which};
use std::collections::{BTreeMap, VecDeque};

type Point = [i64; 2];
const STEP: i64 = 4; // viewer scene coordinates are quarters
fn centre(p: Point) -> [f64; 2] {
    p.map(|n| n as f64 / STEP as f64)
}

fn next_to(p: Point, g: Ground) -> bool {
    let [x, z] = centre(p);
    let along = |v: f64, [a, b]: [f64; 2]| v >= a.floor() && v < b.ceil();
    let touches = |v: f64, [a, b]: [f64; 2]| v == a.floor() - 0.5 || v == b.ceil() + 0.5;
    along(x, g.x) && touches(z, g.z) || along(z, g.z) && touches(x, g.x)
}

/// Equal entered costs on the viewer's single street type. All starting
/// squares cost zero. This is not the island planner for mixed surfaces.
fn shortest(roads: &Tiles, from: Ground, to: Ground) -> Option<Vec<Point>> {
    let mut seen = BTreeMap::new();
    let mut queue = VecDeque::new();
    for &p in roads.keys().filter(|&&p| next_to(p, from)) {
        seen.insert(p, None);
        queue.push_back(p);
    }
    while let Some(p @ [x, z]) = queue.pop_front() {
        if next_to(p, to) {
            let mut path: Vec<_> = std::iter::successors(Some(p), |prev| seen[prev]).collect();
            path.reverse();
            return Some(path);
        }
        for q in [[x - STEP, z], [x + STEP, z], [x, z - STEP], [x, z + STEP]] {
            if roads.contains_key(&q) && !seen.contains_key(&q) {
                seen.insert(q, Some(p));
                queue.push_back(q);
            }
        }
    }
    None
}

fn way_within(
    roads: &Tiles,
    plots: [Ground; 2],
    way: &mut Vec<[f64; 2]>,
    limit: u32,
    cost: u32,
) -> Result<(), String> {
    let [from, to] = plots;
    let Some(path) = shortest(roads, from, to) else {
        return Err("no street between the preview plots".into());
    };
    let entered = path.len() - 1;
    let spent = entered as u64 * u64::from(cost);
    if limit != 0 && spent > u64::from(limit) {
        return Err(format!(
            "shortest preview street uses {spent} cost units, producer reaches {limit}"
        ));
    }
    // Keep the existing choice of parking and stops where the trip fits.
    let tile = |p: &[f64; 2]| p.map(|v| (v.floor() * STEP as f64) as i64 + STEP / 2);
    let old: Vec<_> = way.iter().skip(1).map(tile).collect();
    let distance: u64 = old
        .windows(2)
        .map(|pair| pair[0][0].abs_diff(pair[1][0]) + pair[0][1].abs_diff(pair[1][1]))
        .sum::<u64>()
        / STEP as u64;
    if old.first().is_some_and(|&p| next_to(p, from))
        && old.last().is_some_and(|&p| next_to(p, to))
        && (limit == 0 || distance * u64::from(cost) <= u64::from(limit))
    {
        return Ok(());
    }
    // Only the animation uses the parking point. Keep corners of the actual road.
    way.truncate(1);
    way.push(centre(path[0]));
    for triple in path.windows(3) {
        if triple[0][0] != triple[2][0] && triple[0][1] != triple[2][1] {
            way.push(centre(triple[1]));
        }
    }
    if entered > 0 {
        way.push(centre(path[entered]));
    }
    Ok(())
}

pub(super) fn check(
    game: &Game,
    chains: &Chains,
    places: &[Vec<Vec<Stand>>],
    tiles: &Tiles,
    trips: &mut Vec<Trip>,
    said: &mut Vec<String>,
) {
    if game.which != Which::Anno1800 || trips.is_empty() {
        return;
    }
    let street = tiles.values().next().filter(|own| tiles.values().all(|v| v == *own));
    // The camera counts main buildings. The Info list also includes modules.
    let mut objects = Vec::new();
    let mut next = 1;
    let plots: Vec<_> = places
        .iter()
        .flatten()
        .map(|one| {
            objects.push(next);
            next += one.len();
            let stand = one.first()?;
            Ground::of(&Markers::read(&stand.cfg, game), Some(BUILDS), stand)
        })
        .collect();
    for trip in trips.iter_mut() {
        let bounds = street.and_then(|&id| chains.carts.road_cost_1800(trip.maker, id));
        let ways = std::mem::take(&mut trip.ways);
        let targets = std::mem::take(&mut trip.to);
        for (mut way, to) in ways.into_iter().zip(targets) {
            let check = match (bounds, plots[trip.from], plots[to]) {
                (Some((limit, cost)), Some(a), Some(b)) => {
                    way_within(tiles, [a, b], &mut way, limit, cost)
                }
                _ => Err("UNKNOWN producer reach, street cost or plot".to_string()),
            };
            match check {
                Ok(()) => {
                    trip.ways.push(way);
                    trip.to.push(to);
                }
                Err(why) => said.push(format!(
                    "NOT DRAWN: cart from {} (object {}) to object {}: {why}",
                    trip.maker, objects[trip.from], objects[to]
                )),
            }
        }
    }
    trips.retain(|trip| !trip.ways.is_empty());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_tile_is_free_and_the_limit_is_inclusive() {
        let left = Ground { x: [0., 1.], z: [0., 1.] };
        let right = Ground { x: [5., 6.], ..left };
        let roads: Tiles = (1..5).map(|i| ([i * STEP + 2, 2], 1)).collect();
        let mut way = vec![[0.5, 0.5], [1.5, 0.5], [1.5, 1.5], [4.5, 1.5], [4.5, 0.5]];
        assert!(way_within(&roads, [left, right], &mut way, 35, 12).is_err());
        // A long detour is replaced by the shorter route on the laid roads.
        way_within(&roads, [left, right], &mut way, 36, 12).unwrap();
        assert_eq!(way, [[0.5, 0.5], [1.5, 0.5], [4.5, 0.5]]);
        assert!(way_within(&roads, [left, right], &mut way, 24, 8).is_ok());
        assert!(way_within(&roads, [left, right], &mut way, 0, 12).is_ok());
        let mut broken = roads;
        broken.remove(&[10, 2]);
        assert!(way_within(&broken, [left, right], &mut way, 0, 12).is_err());
    }

    #[test]
    fn a_shared_road_tile_costs_nothing_but_a_corner_is_not_an_entrance() {
        let left = Ground { x: [0., 1.], z: [0., 1.] };
        let right = Ground { x: [2., 3.], ..left };
        assert!(shortest(&Tiles::from([([6, 6], 1)]), left, right).is_none());
        assert_eq!(shortest(&Tiles::from([([6, 2], 1)]), left, right), Some(vec![[6, 2]]));
    }
}
