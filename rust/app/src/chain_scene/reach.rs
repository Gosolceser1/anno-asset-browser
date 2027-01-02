//! The automatic layout paints one kind of road. Search its final tiles from
//! plot to plot before making the carts. A dock's unloading offset, the park
//! position and the viewer's preference for fewer bends are not street costs.
use super::{Chains, Game, Stand, Tiles, Trip, Which};
use anno_files::footprints::Ground;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub(super) mod storage;

type Point = [i64; 2];
type Plot = BTreeSet<Point>;
const STEP: i64 = 4; // viewer scene coordinates are quarters
fn centre(p: Point) -> [f64; 2] {
    p.map(|n| n as f64 / STEP as f64)
}

fn plot(stand: &Stand, game: &Game) -> Option<Plot> {
    let ground = Ground::read(&stand.cfg, game)?;
    if !ground.is_exact || !stand.turn.is_finite() || !stand.x.is_finite() || !stand.z.is_finite() {
        return None;
    }
    // Same transform as Ground::of in the scene, same rounding as streets::tiles.
    // Farm layouts may retain tiny fractions from a saved quarter turn.
    let (sin, cos) = stand.turn.to_radians().sin_cos();
    let tiles: Plot = ground
        .tiles
        .iter()
        .map(|&[x, z]| {
            let at = [stand.x - x * cos + z * sin, stand.z + x * sin + z * cos];
            at.map(|v| (v * STEP as f64).round() as i64)
        })
        .collect();
    let aligned = tiles.iter().flatten().all(|n| n.rem_euclid(STEP) == STEP / 2);
    (aligned && tiles.len() == ground.tiles.len()).then_some(tiles)
}

fn neighbours([x, z]: Point) -> [Point; 4] {
    [[x - STEP, z], [x + STEP, z], [x, z - STEP], [x, z + STEP]]
}

fn contact(p: Point, plot: &Plot) -> Option<Point> {
    if plot.contains(&p) {
        return None;
    }
    neighbours(p).into_iter().find(|q| plot.contains(q))
}

/// Equal entered costs on the viewer's single street type. All starting
/// squares cost zero. This is not the island planner for mixed surfaces.
fn shortest(roads: &Tiles, from: &Plot, to: &Plot) -> Option<Vec<Point>> {
    let mut seen = BTreeMap::new();
    let mut queue = VecDeque::new();
    for &p in roads.keys().filter(|&&p| contact(p, from).is_some()) {
        seen.insert(p, None);
        queue.push_back(p);
    }
    while let Some(p) = queue.pop_front() {
        if contact(p, to).is_some() {
            let mut path: Vec<_> = std::iter::successors(Some(p), |prev| seen[prev]).collect();
            path.reverse();
            return Some(path);
        }
        for q in neighbours(p) {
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
    plots: [&Plot; 2],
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
    if old.first().and_then(|&p| contact(p, from)).is_some()
        && old.last().and_then(|&p| contact(p, to)).is_some()
        && (limit == 0 || distance * u64::from(cost) <= u64::from(limit))
    {
        return Ok(());
    }
    // Viewer animation: start on the shared edge. Keeping the old gate can
    // send a cart right through its building to a road on the opposite side.
    let inside = contact(path[0], from).ok_or("no loading edge")?;
    let face = [0, 1].map(|i| (inside[i] + path[0][i]) / 2);
    way.clear();
    way.push(centre(face));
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
            plot(stand, game)
        })
        .collect();
    for trip in trips.iter_mut() {
        let bounds = street.and_then(|&id| chains.carts.road_cost_1800(trip.maker, id));
        let ways = std::mem::take(&mut trip.ways);
        let targets = std::mem::take(&mut trip.to);
        for (mut way, to) in ways.into_iter().zip(targets) {
            let check = match (bounds, &plots[trip.from], &plots[to]) {
                (Some((limit, cost)), Some(a), Some(b)) => {
                    way_within(tiles, [a, b], &mut way, limit, cost)
                }
                _ => Err("UNKNOWN producer reach, street cost or plot".to_string()),
            };
            // A single cart returns to its loading point before the next leg.
            let check = check.and_then(|()| {
                if trip.ways.first().is_some_and(|prev| prev.first() != way.first()) {
                    return Err("preview trips need different loading points".to_string());
                }
                Ok(())
            });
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
        let left = &Plot::from([[2, 2]]);
        let right = &Plot::from([[22, 2]]);
        let roads: Tiles = (1..5).map(|i| ([i * STEP + 2, 2], 1)).collect();
        let mut way = vec![[0.5, 0.5], [1.5, 0.5], [1.5, 1.5], [4.5, 1.5], [4.5, 0.5]];
        assert!(way_within(&roads, [left, right], &mut way, 35, 12).is_err());
        // A long detour is replaced by the shorter route on the laid roads.
        way_within(&roads, [left, right], &mut way, 36, 12).unwrap();
        assert_eq!(way, [[1., 0.5], [1.5, 0.5], [4.5, 0.5]]);
        assert!(way_within(&roads, [left, right], &mut way, 24, 8).is_ok());
        assert!(way_within(&roads, [left, right], &mut way, 0, 12).is_ok());
        let mut broken = roads;
        broken.remove(&[10, 2]);
        assert!(way_within(&broken, [left, right], &mut way, 0, 12).is_err());
    }

    #[test]
    fn loading_edge_follows_the_chosen_road_and_respects_notches() {
        let plot = Plot::from([[2, 2], [2, 6], [2, 10], [6, 2], [10, 2]]);
        assert_eq!(contact([14, 10], &plot), None);
        assert_eq!(contact([6, 10], &plot), Some([2, 10]));
        assert_eq!(contact([2, 6], &plot), None);
        let dest = Plot::from([[14, 10]]);
        let roads = Tiles::from([([6, 10], 1), ([10, 10], 1)]);
        let mut way = vec![[0., 2.5], [-0.5, 2.5], [2.5, 2.5]];
        way_within(&roads, [&plot, &dest], &mut way, 12, 12).unwrap();
        assert_eq!(way, [[1., 2.5], [1.5, 2.5], [2.5, 2.5]]);
    }

    #[test]
    fn a_shared_road_tile_costs_nothing_but_a_corner_is_not_an_entrance() {
        let left = &Plot::from([[2, 2]]);
        let right = &Plot::from([[10, 2]]);
        assert!(shortest(&Tiles::from([([6, 6], 1)]), left, right).is_none());
        assert_eq!(shortest(&Tiles::from([([6, 2], 1)]), left, right), Some(vec![[6, 2]]));
    }
}
