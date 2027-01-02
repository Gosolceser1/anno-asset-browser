//! OURS: the viewer lays tracks in place of a player. Follow only a railway
//! named between stages of the production chain. The product handoff identifies
//! its endpoints, the railway's immediate customer is the intermediate stop.
use super::{Chain, Ground, Kind, Markers, Shelf, Stage, Stand, Streets, Tiles, Which};
use crate::streets::{Streets::Anno1800, rail_tile};

pub(super) fn rail(shelf: &Shelf, stage: &Stage) -> Option<i64> {
    if shelf.which() != Which::Anno1800 || stage.look.is_some() {
        return None;
    }
    let Anno1800(types) = shelf.streets()? else { return None };
    let guid = stage.building.guid;
    (types.plain_rail(guid) == Some(guid)).then_some(guid)
}

pub(super) fn lay(
    shelf: &Shelf,
    chain: &Chain,
    kinds: &[Kind],
    places: &[Vec<Vec<Stand>>],
    tiles: &mut Tiles,
    said: &mut Vec<String>,
) {
    for (index, stage) in chain.stages.iter().enumerate() {
        let Some(guid) = rail(shelf, stage) else { continue };
        let mut ends = std::collections::BTreeSet::new();
        for (i, source) in chain.stages.iter().enumerate() {
            if source.next == Some(index) && !source.hands.is_empty() {
                ends.insert(i);
                ends.extend(source.hands.iter().map(|hand| hand.to));
            }
        }
        let at = |i| kinds.iter().position(|k| k.stage == i).map(|j| &places[j]);
        let link = || {
            let station = at(stage.next?)?;
            let [stop] = station.as_slice() else { return None };
            let customers = ends.into_iter().map(at).collect::<Option<Vec<_>>>()?;
            let mut stops = vec![stop.first()?];
            stops.extend(customers.into_iter().flatten().filter_map(|one| one.first()));
            let Some(Anno1800(types)) = shelf.streets() else { return None };
            let (base, names) = types.sockets.as_ref()?;
            let sockets = |stand: &&Stand| {
                let markers = Markers::read(&stand.cfg, &shelf.game);
                let tile = |name: &String| {
                    let mark =
                        markers.boxes.iter().find(|m| m.kind == "Dummy" && m.name == *name)?;
                    // Automatic columns start at whole tile boundaries.
                    rail_tile([2, 2], stand, mark.place)
                };
                let anchor = tile(base)?;
                let exits = names.iter().map_while(tile).collect::<Vec<_>>();
                Some((anchor, exits))
            };
            let nodes = stops.iter().map(sockets).collect::<Option<Vec<_>>>()?;
            let held = |stand: &Stand| {
                // Other outlines can protrude over the rail exit. Reserve the
                // actual plot and its quays and water instead of a box around all
                // markers. A missing plot must not give a route through a building.
                let markers = Markers::read(&stand.cfg, &shelf.game);
                let mut own = Ground::of(&markers, Some(super::BUILDS), stand)?;
                for kind in ["WaterBlocker", "QuayArea", "InvisibleQuayArea"] {
                    if let Some(g) = Ground::of(&markers, Some(kind), stand) {
                        own = own.with([g.x[0], g.z[0]]).with([g.x[1], g.z[1]]);
                    }
                }
                Some([own.x, own.z])
            };
            let mut grounds =
                places.iter().flatten().flatten().map(held).collect::<Option<Vec<_>>>()?;
            // Never overwrite a road, even where a junction picture exists.
            grounds.extend(tiles.keys().map(|p| {
                p.map(|v| {
                    let middle = v as f64 / 4.;
                    [middle - 0.5, middle + 0.5]
                })
            }));
            let exits = nodes.iter().map(|(_, exits)| exits.as_slice()).collect::<Vec<_>>();
            let route = route(&grounds, &exits, guid)?;
            let stands: Vec<_> = stops.into_iter().cloned().collect();
            let tracks = crate::streets::tracks(types, &stands, &route, None, &shelf.game)?;
            nodes
                .iter()
                .all(|(anchor, _)| tracks.tiles.contains_key(anchor))
                .then_some((route, nodes.len()))
        };
        match link() {
            Some((route, count)) => {
                said.push(format!(
                    "{} tiles of {} to {count} buildings (viewer layout)",
                    route.len(),
                    stage.building.name
                ));
                said.push("NOT DRAWN: Trains. The viewer does not simulate dispatch.".into());
                tiles.extend(route);
            }
            None => said
                .push(format!("NOT DRAWN: no complete socket route for {}", stage.building.name)),
        }
    }
}

fn route(grounds: &[[[f64; 2]; 2]], exits: &[&[[i64; 2]]], guid: i64) -> Option<Tiles> {
    let (station, others) = exits.split_first()?;
    let [start] = **station else { return None };
    let mut network = Streets::between(grounds);
    let point = |p: [i64; 2]| p.map(|v| v as f64 / 4.);
    for ports in others {
        let options = ports.iter().filter_map(|&end| {
            if end == start {
                return None;
            }
            let mut test = network.clone();
            let way = test.way(point(start), point(end))?;
            // A nearest free tile is not sufficient. Both ends must be the named tiles.
            if way[1] != point(start) || way[way.len() - 2] != point(end) {
                return None;
            }
            Some(test)
        });
        network = options.min_by_key(|own| own.laid().len())?;
    }
    let tiles = network.laid().into_iter().map(|p| (p.map(|v| (4. * v) as i64), guid));
    (!others.is_empty()).then(|| tiles.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_track_reaches_each_named_exit_and_goes_round_an_occupied_tile() {
        let grounds = [[[0., 1.], [0., 1.]], [[2., 3.], [0., 1.]], [[4., 5.], [0., 1.]]];
        let station = &[[6, 2]];
        let blocked = &[[10, 2]];
        let right = &[[14, 2]];
        let far = &[[18, 6]];
        assert!(route(&grounds, &[station, blocked], 7).is_none());
        assert!(route(&grounds, &[station, &[[14, 3]]], 7).is_none());
        let rails = route(&grounds, &[station, right, far], 7).unwrap();
        for tile in [station, right, far] {
            assert_eq!(rails.get(&tile[0]), Some(&7));
        }
        assert!(!rails.contains_key(&blocked[0]));
    }

    #[test]
    #[ignore = "reads Anno 1800"]
    fn electricity_uses_the_harbour_and_not_the_oil_store() {
        use anno_files::whole_chain::Chains;
        let games = std::env::var("ANNO_GAMES").unwrap();
        let shelf = Shelf::read(games.split(';').next().unwrap().as_ref()).unwrap();
        let chains = Chains::read(&shelf.game).unwrap();
        let (whole, tiles) =
            super::super::with_streets(&shelf, &chains, 500506, Default::default()).unwrap();
        assert!(!tiles.is_empty(), "{:?}", whole.said);
        assert!(tiles.values().all(|guid| *guid == 1010136));
        assert!(whole.goes.is_empty());
        let Some(Anno1800(types)) = shelf.streets() else { panic!() };
        let tracks =
            crate::streets::tracks(types, &whole.stands, &tiles, None, &shelf.game).unwrap();
        let chain = chains.whole(500506).unwrap();
        let mut reached = std::collections::BTreeSet::from([*tiles.keys().next().unwrap()]);
        loop {
            let previous = reached.len();
            for edge in &tracks.joins {
                if edge.iter().any(|p| reached.contains(p)) {
                    reached.extend(edge);
                }
            }
            if previous == reached.len() {
                break;
            }
        }
        assert_eq!(reached.len(), tracks.tiles.len());
        for (id, expected) in [(101331, 3), (100780, 1), (100783, 1), (100784, 1)] {
            let stage = chain.stages.iter().find(|s| s.building.guid == id).unwrap();
            let cfg = stage.look.unwrap();
            let members = whole.stands.iter().filter(|one| one.cfg == cfg);
            assert_eq!(members.clone().count(), expected);
            let markers = Markers::read(cfg, &shelf.game);
            let base = markers.boxes.iter().find(|b| b.name == "railroadbase01");
            assert_eq!(base.is_none(), id == 100784);
            for stand in members {
                if let Some(base) = base {
                    let p = rail_tile([2, 2], stand, base.place).unwrap();
                    assert!(!tiles.contains_key(&p) && reached.contains(&p));
                }
            }
        }
    }
}
