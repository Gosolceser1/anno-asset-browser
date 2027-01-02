//! OURS: a player may build a warehouse beside the road. Try free sites on
//! this preview's existing network. This does not create transport orders.
use super::{Plot, Point, Tiles, centre, contact, neighbours, plot};
use crate::chain_scene::{Chain, Chains, Ground, Kind, Shelf, Stand, Which};
use std::collections::{BTreeMap, VecDeque};

/// A work area can already have an access road terminating one cell short
/// of the actual plot because the viewer reserved an overhanging mesh.
/// Extend only the adjacent street, never through another plot or module.
pub(in crate::chain_scene) fn join(
    shelf: &Shelf,
    chains: &Chains,
    chain: &Chain,
    kinds: &[Kind],
    places: &[Vec<Vec<Stand>>],
    roads: &mut Tiles,
) -> Option<Vec<crate::chain_land::Free>> {
    if shelf.which() != Which::Anno1800 {
        return None;
    }
    let &street = roads.values().next()?;
    if !roads.values().all(|s| *s == street) {
        return None;
    }
    let areas = shelf.areas().ok()?;
    let lands: Vec<_> = kinds
        .iter()
        .zip(places)
        .filter_map(|(k, g)| Some((k.land?, g)))
        .flat_map(|(l, g)| g.iter().map(move |one| (l, [one[0].x, one[0].z])))
        .collect();
    let all: Vec<_> = places.iter().flatten().flatten().collect();
    let mut markers = std::collections::HashMap::new();
    let mut updated = None;
    for (kind, group) in kinds.iter().zip(places) {
        let Some(stage) = chain.stages.get(kind.stage) else { continue };
        if kind.land.is_none() || chains.carts.road_cost_1800(stage.building.guid, street).is_none()
        {
            continue;
        }
        for one in group {
            let Some(own) = plot(&one[0], &shelf.game) else { continue };
            let edge = rim(&own);
            if edge.iter().any(|p| roads.contains_key(p)) {
                continue;
            }
            let options =
                edge.iter().filter(|&&p| neighbours(p).iter().any(|q| roads.contains_key(q)));
            for &p in options {
                let tile = shift(Ground { x: [-0.5, 0.5], z: [-0.5, 0.5] }, p);
                let clear = all.iter().all(|s| {
                    let own = markers
                        .entry(s.cfg.as_str())
                        .or_insert_with(|| crate::chain_scene::Markers::read(&s.cfg, &shelf.game));
                    Ground::of(own, None, s).is_some_and(|g| !overlaps(tile, g))
                });
                if !clear {
                    continue;
                }
                let ways: Vec<_> =
                    roads.keys().copied().chain([p]).map(|q| vec![centre(q); 2]).collect();
                let free = crate::chain_land::counted(shelf, areas, &lands, &all, &ways);
                if free.len() == lands.len() && free.iter().all(crate::chain_land::Free::is_enough)
                {
                    roads.insert(p, street);
                    updated = Some(free);
                    break;
                }
            }
        }
    }
    updated
}

/// The same static search budget as the other street contacts. First
/// square free, then the uniform cost of the region's painted road.
fn distances(roads: &Tiles, from: &Plot, (limit, cost): (u32, u32)) -> BTreeMap<Point, u32> {
    let mut seen = BTreeMap::new();
    let mut queue = VecDeque::new();
    for &p in roads.keys().filter(|&&p| contact(p, from).is_some()) {
        seen.insert(p, 0u32);
        queue.push_back(p);
    }
    while let Some(p) = queue.pop_front() {
        let Some(next) = seen[&p].checked_add(cost) else { continue };
        if limit != 0 && next > limit {
            continue;
        }
        for q in neighbours(p) {
            if roads.contains_key(&q) && !seen.contains_key(&q) {
                seen.insert(q, next);
                queue.push_back(q);
            }
        }
    }
    seen
}

fn rim(tiles: &Plot) -> Plot {
    tiles.iter().flat_map(|&p| neighbours(p)).filter(|p| !tiles.contains(p)).collect()
}

fn overlaps(a: Ground, b: Ground) -> bool {
    let cross = |[l, h]: [f64; 2], [x, y]: [f64; 2]| l < y && h > x;
    cross(a.x, b.x) && cross(a.z, b.z)
}

fn shift(g: Ground, [x, z]: Point) -> Ground {
    let [x, z] = centre([x, z]);
    Ground { x: g.x.map(|n| n + x), z: g.z.map(|n| n + z) }
}

struct Site {
    at: Point,
    area: Ground,
    costs: Vec<Option<u32>>,
}

fn square(at: Point) -> Ground {
    shift(Ground { x: [-0.5, 0.5], z: [-0.5, 0.5] }, at)
}

/// Viewer layout. A street island can end between two plots with no
/// warehouse space. Try the fewest additional tiles from the reachable
/// part of the street first. A new store still stays outside work areas.
fn extend(
    reached: &BTreeMap<Point, u32>,
    (limit, cost): (u32, u32),
    reserved: &[Ground],
    occupied: &[Ground],
    (edge, size): (&Plot, Ground),
    existing: &[Point],
    delivery: &BTreeMap<Point, u32>,
) -> Option<(Vec<Point>, Option<Point>)> {
    let span = occupied
        .iter()
        .chain(reserved)
        .fold(Ground::NONE, |area, g| area.with([g.x[0], g.z[0]]).with([g.x[1], g.z[1]]));
    let mut queue = VecDeque::new();
    let mut best = reached.clone();
    for (&p, &spent) in reached {
        queue.push_back((p, spent, Vec::new()));
    }
    while let Some((p, spent, mut path)) = queue.pop_front() {
        let Some(next) = spent.checked_add(cost) else { continue };
        if limit != 0 && next > limit {
            continue;
        }
        for q in neighbours(p) {
            // Stay within the existing preview, even for unbounded producers.
            if !overlaps(square(q), span)
                || best.get(&q).is_some_and(|&n| n <= next)
                || occupied.iter().any(|&g| overlaps(square(q), g))
            {
                continue;
            }
            best.insert(q, next);
            path.push(q);
            if existing.iter().any(|a| edge.contains(&[q[0] - a[0], q[1] - a[1]]))
                || neighbours(q).iter().any(|t| {
                    delivery.get(t).is_some_and(|&rest| {
                        limit == 0
                            || next
                                .checked_add(cost)
                                .and_then(|n| n.checked_add(rest))
                                .is_some_and(|total| total <= limit)
                    })
                })
            {
                return Some((path, None));
            }
            for &[x, z] in edge {
                let at = [q[0] - x, q[1] - z];
                let area = shift(size, at);
                if !reserved.iter().chain(occupied).any(|&g| overlaps(area, g))
                    && !path.iter().any(|&tile| overlaps(area, square(tile)))
                {
                    return Some((path, Some(at)));
                }
            }
            queue.push_back((q, next, path.clone()));
            path.pop();
        }
    }
    None
}

/// The viewer prefers the most newly served producers, then the lowest
/// total street cost. Ties keep the first coordinate in scene order.
fn choose(sites: &mut Vec<Site>, missing: &[bool]) -> Option<Site> {
    let score = |site: &Site| {
        let costs =
            site.costs.iter().zip(missing).filter_map(|(&cost, &need)| cost.filter(|_| need));
        (costs.clone().count(), std::cmp::Reverse(costs.map(u64::from).sum::<u64>()))
    };
    let (index, (count, _)) =
        sites.iter().enumerate().rev().map(|(i, s)| (i, score(s))).max_by_key(|t| t.1)?;
    if count == 0 {
        return None;
    }
    let chosen = sites.remove(index);
    sites.retain(|s| !overlaps(chosen.area, s.area));
    Some(chosen)
}

pub(in crate::chain_scene) fn place(
    shelf: &Shelf,
    chains: &Chains,
    (chain, region): (&Chain, &str),
    kinds: &[Kind],
    places: &[Vec<Vec<Stand>>],
    (roads, shares): (&mut Tiles, &mut Vec<crate::chain_land::Free>),
    said: &mut Vec<String>,
) -> Vec<Stand> {
    let game = &shelf.game;
    if game.which != Which::Anno1800 || roads.is_empty() {
        return Vec::new();
    }
    let Some(&street) = roads.values().next().filter(|id| roads.values().all(|v| v == *id)) else {
        said.push("NOT DRAWN: warehouse access on mixed street types".into());
        return Vec::new();
    };
    let mut routes = Vec::new();
    let mut suppliers = Vec::new();
    let mut taken = Vec::new();
    for (kind, group) in kinds.iter().zip(places) {
        let source = chain.stages.get(kind.stage);
        for one in group {
            let Some(stand) = one.first() else { continue };
            if let Some(land) = kind.land {
                let ends = |v| [v - land.reach, v + land.reach];
                taken.push(Ground { x: ends(stand.x), z: ends(stand.z) });
            }
            let Some(stage) = source.filter(|s| !s.works.makes.is_empty()) else { continue };
            let id = stage.building.guid;
            if stage
                .next
                .is_some_and(|i| super::super::railway::rail(shelf, &chain.stages[i]).is_some())
            {
                continue;
            }
            let Some(cost) = chains.carts.road_cost_1800(id, street) else {
                said.push(format!("NOT DRAWN: warehouse reach for {id} unknown"));
                continue;
            };
            let Some(foot) = plot(stand, game) else {
                said.push(format!("NOT DRAWN: warehouse contact for {id} unknown"));
                continue;
            };
            routes.push((id, distances(roads, &foot, cost)));
            suppliers.push((foot, cost));
        }
    }
    if routes.is_empty() {
        return Vec::new();
    }
    let Some((name, cfg)) = chains.warehouse_1800(region).filter(|(_, cfg)| game.has(cfg)) else {
        said.push(format!("NOT DRAWN: no ordinary street warehouse found in {region}"));
        return Vec::new();
    };
    let mut store = Stand { cfg: cfg.into(), ..Stand::default() };
    let g = Ground::of_all(std::slice::from_ref(&store), game);
    store.x = -g.x[0];
    store.z = -g.z[0];
    let Some(own) = plot(&store, game) else {
        said.push(format!("NOT DRAWN: no aligned warehouse footprint for {}", name.guid));
        return Vec::new();
    };
    let size = Ground::of_all(std::slice::from_ref(&store), game);
    let reserved = std::mem::take(&mut taken);
    for stand in places.iter().flatten().flatten() {
        taken.push(Ground::of_all(std::slice::from_ref(stand), game));
    }
    taken.extend(roads.keys().copied().map(square));
    let edge = rim(&own);
    let offsets: Plot =
        roads.keys().flat_map(|&[x, z]| edge.iter().map(move |&[a, b]| [x - a, z - b])).collect();
    let mut sites = Vec::new();
    for at in offsets {
        let area = shift(size, at);
        if reserved.iter().chain(&taken).any(|&g| overlaps(area, g)) {
            continue;
        }
        let points: Vec<_> = edge
            .iter()
            .map(|p| [p[0] + at[0], p[1] + at[1]])
            .filter(|p| roads.contains_key(p))
            .collect();
        let costs = routes
            .iter()
            .map(|(_, r)| points.iter().filter_map(|p| r.get(p).copied()).min())
            .collect();
        sites.push(Site { at, area, costs });
    }
    let mut offsets = Vec::new();
    let mut missing = vec![true; routes.len()];
    while let Some(site) = choose(&mut sites, &missing) {
        offsets.push(site.at);
        taken.push(site.area);
        for (i, own) in site.costs.iter().enumerate() {
            if own.is_some() {
                missing[i] = false;
            }
        }
    }
    let closest = |costs: &BTreeMap<Point, u32>, offsets: &[Point]| {
        offsets
            .iter()
            .enumerate()
            .filter_map(|(i, a)| {
                let cost =
                    edge.iter().filter_map(|p| costs.get(&[p[0] + a[0], p[1] + a[1]])).min()?;
                Some((*cost, i))
            })
            .min()
    };
    for (index, (source, bounds)) in suppliers.iter().enumerate() {
        if !missing[index] {
            continue;
        }
        let reachable = distances(roads, source, *bounds);
        if closest(&reachable, &offsets).is_some() {
            continue;
        }
        let plots: Plot = offsets
            .iter()
            .flat_map(|a| own.iter().map(move |p| [a[0] + p[0], a[1] + p[1]]))
            .collect();
        let delivery = distances(roads, &plots, *bounds);
        let Some((path, extra)) =
            extend(&reachable, *bounds, &reserved, &taken, (&edge, size), &offsets, &delivery)
        else {
            continue;
        };
        if !reserved.is_empty()
            && path.iter().any(|&q| reserved.iter().any(|&g| overlaps(square(q), g)))
        {
            let Ok(areas) = shelf.areas() else { continue };
            let lands: Vec<_> = kinds
                .iter()
                .zip(places)
                .filter_map(|(k, g)| Some((k.land?, g)))
                .flat_map(|(l, g)| g.iter().map(move |one| (l, [one[0].x, one[0].z])))
                .collect();
            let all: Vec<_> = places.iter().flatten().flatten().collect();
            let ways: Vec<_> = roads.keys().chain(&path).map(|&q| vec![centre(q); 2]).collect();
            let free = crate::chain_land::counted(shelf, areas, &lands, &all, &ways);
            if free.len() != lands.len() || !free.iter().all(crate::chain_land::Free::is_enough) {
                said.push(format!(
                    "Warehouse road for {} rejected to protect the work area",
                    routes[index].0
                ));
                continue;
            }
            *shares = free;
        }
        if let Some(at) = extra {
            offsets.push(at);
            taken.push(shift(size, at));
        }
        said.push(format!(
            "Warehouse access for {} adds {} street tiles",
            routes[index].0,
            path.len()
        ));
        for p in path {
            roads.insert(p, street);
            taken.push(square(p));
        }
    }
    let stores: Vec<_> = offsets
        .iter()
        .map(|&at| {
            let [x, z] = centre(at);
            Stand { x: store.x + x, z: store.z + z, ..store.clone() }
        })
        .collect();
    let nearest: Vec<_> = suppliers
        .iter()
        .map(|(source, bounds)| closest(&distances(roads, source, *bounds), &offsets))
        .collect();
    let uncovered = nearest.iter().filter(|v| v.is_none()).count();
    let n = routes.len();
    said.push(format!(
        "Warehouse access: {} × {}. {}/{n} producers in road range. No orders simulated.",
        stores.len(),
        name.name,
        n - uncovered
    ));
    for (i, target) in nearest.into_iter().enumerate() {
        if let Some((cost, index)) = target {
            let (x, z) = (stores[index].x, stores[index].z);
            said.push(format!(
                "Warehouse {} at ({x},{z}), supplier {} via {cost} street cost units",
                name.guid, routes[i].0
            ));
        } else {
            said.push(format!(
                "NOT DRAWN: no free warehouse site in road range for {} on this layout",
                routes[i].0
            ));
        }
    }
    stores
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn site_selection_prefers_coverage_then_shortest_reach_and_reserves_space() {
        let site = |x, costs| Site {
            at: [x, 0],
            area: Ground { x: [x as f64, x as f64 + 2.], z: [0., 2.] },
            costs,
        };
        let mut sites = vec![
            site(0, vec![Some(1), None]),
            site(1, vec![Some(3), Some(4)]),
            site(3, vec![Some(5), Some(4)]),
        ];
        assert_eq!(choose(&mut sites, &[true, true]).unwrap().at, [1, 0]);
        assert_eq!(sites.len(), 1);
        assert_eq!(sites[0].at, [3, 0]);
        assert!(choose(&mut sites, &[false, false]).is_none());
    }

    #[test]
    fn a_gap_to_an_existing_warehouse_counts_both_sides_and_checks_obstacles() {
        let reached = BTreeMap::from([([2, 2], 12)]);
        let delivery = BTreeMap::from([([14, 2], 24)]);
        let mut occupied = vec![square([2, 2]), square([14, 2])];
        let try_gap = |limit, blocked: &[Ground]| {
            extend(
                &reached,
                (limit, 12),
                &[],
                blocked,
                (&Plot::new(), Ground::NONE),
                &[],
                &delivery,
            )
        };
        assert_eq!(try_gap(72, &occupied), Some((vec![[6, 2], [10, 2]], None)));
        assert!(try_gap(71, &occupied).is_none());
        occupied.push(square([10, 2]));
        assert!(try_gap(0, &occupied).is_none());
    }

    #[test]
    fn a_detached_or_expensive_road_cannot_supply_a_warehouse() {
        let source = Plot::from([[2, 2]]);
        let roads = Tiles::from([([6, 2], 1), ([10, 2], 1), ([14, 2], 1), ([22, 2], 1)]);
        let got = distances(&roads, &source, (12, 12));
        assert_eq!(got, BTreeMap::from([([6, 2], 0), ([10, 2], 12)]));
        assert_eq!(distances(&roads, &source, (0, 12)).len(), 3);
        assert!(rim(&source).contains(&[6, 2]));
        assert!(!rim(&source).contains(&[6, 6]));
    }

    #[test]
    #[ignore = "installed 1800 chain assets"]
    fn toys_and_light_bulbs_have_warehouse_access() {
        let shelf = Shelf::read(std::env::var("ANNO_1800").unwrap().as_ref()).unwrap();
        let chains = Chains::read(&shelf.game).unwrap();
        for (id, count, coverage) in [(137596, 4, "15/15"), (500017, 1, "5/5"), (500506, 0, "")] {
            let region = &chains.regions(id)[0].id;
            let (store, cfg) = chains.warehouse_1800(region).unwrap();
            assert_eq!(store.guid, 1010371);
            let (whole, roads) =
                crate::chain_scene::with_streets(&shelf, &chains, id, Default::default()).unwrap();
            let stores: Vec<_> = whole.stands.iter().filter(|s| s.cfg == cfg).collect();
            println!(
                "CHAIN {id}: {} objects, {} roads, {} carts, {} stores",
                whole.stands.len(),
                roads.len(),
                whole.goes.len(),
                stores.len()
            );
            for line in whole.said.iter().filter(|s| {
                s.to_lowercase().contains("warehouse")
                    || s.contains("free")
                    || s.contains("Extended")
            }) {
                println!("{line}");
            }
            assert_eq!(stores.len(), count);
            if id == 137596 {
                let (previous, old_roads) = crate::chain_scene::for_scene(
                    &shelf,
                    &chains,
                    id,
                    Default::default(),
                    Some(whole.stands.len() - count),
                )
                .unwrap();
                assert_eq!(previous.stands, whole.stands[..previous.stands.len()]);
                assert_eq!(roads.len(), old_roads.len() + 1);
                assert!(old_roads.iter().all(|(p, id)| roads.get(p) == Some(id)));
                let (&new, guid) = roads.iter().find(|(p, _)| !old_roads.contains_key(*p)).unwrap();
                println!("Added street {guid} at {new:?}");
                assert!(neighbours(new).iter().any(|p| old_roads.get(p) == Some(guid)));
                assert!(!whole.said.iter().any(|s| s.contains("NOT ENOUGH")));
                let mut all: Vec<_> = whole
                    .stands
                    .iter()
                    .cloned()
                    .map(|s| (s, crate::cast::Opening::default()))
                    .collect();
                crate::areas::in_scene(&shelf, &mut all, &roads, &[], &whole.goes);
                let mut checked = 0;
                for (s, opening) in &all {
                    for mount in &opening.mounts {
                        let [x, _, z] = mount.place.position;
                        let [x, z] = crate::field_workers::there(s, [x, z]);
                        let cell = [-x, z].map(|v| {
                            v.floor() as i64 * super::super::STEP + super::super::STEP / 2
                        });
                        assert!(!roads.contains_key(&cell), "{cell:?}");
                        checked += 1;
                    }
                }
                assert!(checked > 0);
                println!("Checked {checked} work-area mounts against {} street tiles", roads.len());
            }
            if count > 0 {
                assert!(
                    whole
                        .said
                        .iter()
                        .any(|s| s.starts_with("Warehouse access: ") && s.contains(coverage))
                );
            }
            if id == 500017 {
                let old = whole.stands.len() - count;
                let (saved, laid) = crate::chain_scene::for_scene(
                    &shelf,
                    &chains,
                    id,
                    Default::default(),
                    Some(old),
                )
                .unwrap();
                assert_eq!(saved.stands, whole.stands[..old]);
                assert_eq!(laid, roads);
                assert_eq!(saved.goes.len(), whole.goes.len());
            }
            for store in stores {
                let mask = plot(store, &shelf.game).unwrap();
                assert!(mask.is_disjoint(&roads.keys().copied().collect()));
                assert!(rim(&mask).iter().any(|p| roads.contains_key(p)));
            }
        }
    }
}
