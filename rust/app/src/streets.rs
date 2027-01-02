//! The streets of a scene, as each game draws them. Which piece lies where says `anno_files`; here it becomes something to
//! draw.
//!
//! Anno 1800: each tile is a square of one metre on the ground with one cell of the street's picture. 0x141dca5b0 writes its
//! four corners. With dx and dz 0 or 1 from the corner of the tile with the lowest x and z, and r the rim of a cell:
//! - turn 0: (a, b) = (dx, 1 - dz); 1: (dz, dx); 2: (1 - dx, dz); 3: (1 - dz, 1 - dx);
//! - u = column / columns + r + a (1 / columns - 2 r), and v the same with b and the rows.
//!
//! It is found again by the switch over `(node + 0xC >> 25) & 3`. The picture is that of the first DECAL of the street's .cfg,
//! and its props stand on it.
//! Anno 117: all pieces are .cfg files, and stand there as they are.
//!
//! CLOSE: a street of Anno 1800 is drawn as a decal of its material. Its own shader is street.fx, which adds only the light
//! that runs over a street while it is built.
//! OURS: a scene has no map. So the first tile says how the raster lies, and the variation of the pictures, which goes by the
//! number of the tile on the map, is that of a street beside the middle of one.
use std::collections::{BTreeMap, BTreeSet, HashMap};

use anno_files::catalogue::sources;
use anno_files::cfg::{Node, Place};
use anno_files::game::{Game, Which};
use anno_files::markers::Markers;
use anno_files::material::{self, Material};
use anno_files::mounts::Mount;
use anno_files::quay_1800::streets as streets_1800;
use anno_files::rdm::{self, Mesh};
use anno_files::scene::{Joins, Stand};
use anno_files::street_bend::Bend;
use anno_files::streets_117::{self, Link};

/// The middle of each tile in the picture, x and z in quarters of a metre, and which street lies there
/// (`anno_files::scene::Kept::streets`).
pub type Tiles = BTreeMap<[i64; 2], i64>;

/// A tile, in quarters of a metre.
const TILE: i64 = 4;

/// Every two *tiles* that lie side by side, as if one pull had gone through all of them: how a scene without joins is laid.
/// A tile alone is in no pair.
pub fn joins_of(tiles: &Tiles) -> Joins {
    let beside = |&[x, z]: &[i64; 2]| [[[x, z], [x + TILE, z]], [[x, z], [x, z + TILE]]];
    tiles.keys().flat_map(beside).filter(|own| tiles.contains_key(&own[1])).collect()
}

/// Scene rail decals include the connection under the building. They never become
/// painted streets in the scene file. See ground-water-and-placement.md.
pub struct Tracks {
    pub tiles: Tiles,
    pub joins: Joins,
    // Index in the scene and its base, only when a named exit actually joined.
    stops: Vec<(usize, Option<[i64; 2]>)>,
}

/// World space in the game has positive map coordinates. Recover the tile there
/// before mirroring X. A negative scene coordinate must round down, not toward zero.
pub(crate) fn rail_tile(first: [i64; 2], stand: &Stand, position: [f64; 3]) -> Option<[i64; 2]> {
    let mut place = stand.place();
    place.then(Place { position, ..Place::default() });
    let [x, _, z] = place.position;
    // The street reader indexes tiles with i32. Avoid saturating float casts.
    let delta = |v: f64| {
        let n = (v + 0.5).floor();
        (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&n).then(|| n as i64 * TILE)
    };
    let [a, b] = first;
    Some([a.checked_sub(delta(x + a as f64 / 4.0)?)?, b.checked_add(delta(z - b as f64 / 4.0)?)?])
}

/// Bound the inner segment to the actual plot before allocating any tiles.
fn rail_bounds(first: [i64; 2], stand: &Stand, markers: &Markers) -> Option<[[i64; 2]; 2]> {
    let mut points = markers.of_kind(anno_files::markers::BUILDS).flatten();
    let tile = |&[x, z]: &[f64; 2]| rail_tile(first, stand, [x, 0., z]);
    let mut bounds = [tile(points.next()?)?; 2];
    for p in points {
        for (axis, n) in tile(p)?.into_iter().enumerate() {
            bounds[0][axis] = bounds[0][axis].min(n);
            bounds[1][axis] = bounds[1][axis].max(n);
        }
    }
    Some(bounds)
}

impl Tracks {
    /// Connectivity in the viewer's painted graph only. The game needs a
    /// valid order, available train and waypoint times before it can send one.
    pub fn status(&self, station: impl Fn(usize) -> Option<bool>) -> String {
        let mut stations = Vec::new();
        let mut stops = Vec::new();
        let mut unknown = 0;
        for &(i, base) in &self.stops {
            match station(i) {
                Some(true) => stations.push(base),
                Some(false) => stops.push(base),
                None => unknown += 1,
            }
        }
        let mut edges = BTreeMap::new();
        for &[a, b] in &self.joins {
            edges.entry(a).or_insert_with(Vec::new).push(b);
            edges.entry(b).or_insert_with(Vec::new).push(a);
        }
        let mut todo: Vec<_> = stations.iter().flatten().copied().collect();
        let mut seen = BTreeSet::new();
        while let Some(p) = todo.pop() {
            if seen.insert(p) {
                todo.extend(edges.get(&p).into_iter().flatten().copied());
            }
        }
        let count = stops.iter().flatten().filter(|p| seen.contains(*p)).count();
        let mut text = if stations.is_empty() {
            "No train station identified".to_string()
        } else if seen.is_empty() {
            "No rail joined to a train station".to_string()
        } else if stops.is_empty() {
            "No other rail stop identified".to_string()
        } else {
            let linked = stops.iter().flatten().count();
            let mut report = format!("{count}/{} stops connected to a station", stops.len());
            if linked > count {
                report.push_str(&format!(", {} on separate tracks", linked - count));
            }
            if linked < stops.len() {
                report.push_str(&format!(", {} without a rail join", stops.len() - linked));
            }
            report
        };
        if unknown > 0 {
            text.push_str(&format!(". Unknown rail roles: {unknown}"));
        }
        text.push_str(". The viewer does not simulate orders or dispatch trains.");
        text
    }

    /// Only a real rail edge at the named exit can connect an internal segment.
    /// Keep parallel tracks separate, including tracks beside the inside of the plot.
    fn connect(
        &mut self,
        base: [i64; 2],
        exit: [i64; 2],
        rail: i64,
        outside: &BTreeSet<[i64; 2]>,
        [low, high]: [[i64; 2]; 2],
    ) -> bool {
        let axis = match (base[0] == exit[0], base[1] == exit[1]) {
            (true, false) => 1,
            (false, true) => 0,
            _ => return false,
        };
        let distance = base[axis].abs_diff(exit[axis]);
        let in_plot = |point: [i64; 2]| (0..2).all(|i| (low[i]..=high[i]).contains(&point[i]));
        if !outside.contains(&exit) || !distance.is_multiple_of(TILE as u64) || !in_plot(base) {
            return false;
        }
        let step = if exit[axis] < base[axis] { TILE } else { -TILE };
        let mut inside = exit;
        inside[axis] += step;
        if !in_plot(inside) {
            return false;
        }
        let mut here = exit;
        let mut route = Vec::new();
        for _ in 0..distance / TILE as u64 {
            let mut next = here;
            next[axis] += step;
            if self.tiles.get(&next).is_some_and(|own| *own != rail) {
                return false;
            }
            route.push([here, next]);
            here = next;
        }
        for pair in route {
            self.tiles.insert(pair[1], rail);
            self.joins.insert(pair);
        }
        true
    }
}

pub fn tracks(
    own: &streets_1800::Streets,
    stands: &[Stand],
    tiles: &Tiles,
    joins: Option<&Joins>,
    game: &Game,
) -> Option<Tracks> {
    if game.which != Which::Anno1800 || !tiles.values().any(|&guid| own.is_rail(guid)) {
        return None;
    }
    let first = *tiles.keys().next()?;
    let mut found = Tracks {
        tiles: tiles.clone(),
        joins: joins.cloned().unwrap_or_else(|| joins_of(tiles)),
        stops: Vec::new(),
    };
    let Some((base, names)) = &own.sockets else {
        crate::window::say("NOT FOUND: the building rail dummy names");
        return Some(found);
    };
    let track = |key: &[i64; 2]| tiles.get(key).is_some_and(|&guid| own.is_rail(guid));
    let adjacent = |[a, b]: &[[i64; 2]; 2]| {
        matches!((a[0].abs_diff(b[0]), a[1].abs_diff(b[1])),
            (0, n) | (n, 0) if n == TILE as u64)
    };
    found.joins.retain(|pair| adjacent(pair) && pair.iter().all(track));
    let outside = found.joins.iter().flatten().copied().collect();
    for (index, stand) in stands.iter().enumerate() {
        let markers = Markers::read(&stand.cfg, game);
        let at = |name: &str| {
            let mark = markers.boxes.iter().find(|m| m.kind == "Dummy" && m.name == name)?;
            if !mark.place.iter().all(|v| v.is_finite()) {
                return None;
            }
            let tile = rail_tile(first, stand, mark.place);
            if tile.is_none() {
                crate::window::say(&format!("NOT DRAWN: {} invalid rail marker {name}", stand.cfg));
            }
            tile
        };
        let Some(anchor) = at(base) else { continue };
        let mut joined = false;
        let Some(bounds) = rail_bounds(first, stand, &markers) else {
            crate::window::say(&format!("NOT FOUND: {} rail plot bounds", stand.cfg));
            continue;
        };
        for name in names {
            let Some(exit) = at(name) else { break };
            let Some(&guid) = tiles.get(&exit).filter(|&&guid| own.is_rail(guid)) else {
                continue;
            };
            if !own
                .plain_rail(guid)
                .is_some_and(|rail| found.connect(anchor, exit, rail, &outside, bounds))
            {
                crate::window::say(&format!("NOT DRAWN: {} {name} rail link", stand.cfg));
            } else {
                joined = true;
            }
        }
        found.stops.push((index, joined.then_some(anchor)));
    }
    Some(found)
}

/// All streets of a game.
pub enum Streets {
    Anno1800(Box<streets_1800::Streets>),
    Anno117(streets_117::Streets),
}

/// All tiles of one street with their picture, in Anno 1800.
#[derive(Clone)]
pub struct Flat {
    pub materials: Vec<Material>,
    pub mesh: rdm::Model,
    /// The size of the whole picture, which the relief of the material goes by.
    pub scale: [f64; 3],
}

#[derive(Default)]
pub struct Laid {
    pub flats: Vec<Flat>,
    /// What stands there, from the middle of the scene.
    pub stands: Vec<Mount>,
    /// Anno 117: the pieces that are laid along a curve, by their .cfg.
    pub bends: Vec<(String, Bend)>,
    pub notes: Vec<String>,
}

/// One tile on the ground: its lowest x and z, and u and v of each corner.
type Square = ([f64; 2], [[f64; 2]; 4]);

/// How the corners of a tile go round.
const ROUND: [[f64; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

fn seen([left, top, right, bottom]: [f64; 4], turn: u32) -> [[f64; 2]; 4] {
    ROUND.map(|[x, z]| {
        let [a, b] = match turn % 4 {
            0 => [x, 1.0 - z],
            1 => [z, x],
            2 => [1.0 - x, z],
            _ => [1.0 - z, 1.0 - x],
        };
        [left + a * (right - left), top + b * (bottom - top)]
    })
}

fn mesh(squares: &[Square], scale: [f64; 3]) -> rdm::Model {
    let (mut positions, mut uvs, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for ([x, z], uv) in squares {
        let first = positions.len() as u32;
        let place =
            |[dx, dz]: [f64; 2]| [((x + dx) / scale[0]) as f32, 0.0, ((z + dz) / scale[2]) as f32];
        positions.extend(ROUND.map(place));
        uvs.extend(uv.map(|own| own.map(|own| own as f32)));
        indices.extend([0, 2, 1, 0, 3, 2].map(|own| first + own));
    }
    let mesh = Mesh {
        normals: vec![[0.0, 1.0, 0.0]; positions.len()],
        groups: vec![rdm::Group { material: 0, first: 0, count: indices.len() as u32 }],
        positions,
        uvs,
        indices,
        ..Mesh::default()
    };
    rdm::Model {
        meshes: vec![mesh],
        materials: Vec::new(),
        skeleton: Vec::new(),
        is_skinned: false,
    }
}

/// The material of the first decal of that .cfg, and half its size.
fn look(cfg: &str, game: &Game) -> Option<(Material, [f64; 3])> {
    let root = Node::read(&String::from_utf8_lossy(&game.bytes(cfg).ok()?));
    let entry = root.entries("decals", "DECAL").next()?;
    let mut own = material::of_decal(entry, cfg, game)?;
    own.origin.is_ground = true;
    let half = |axis: &str| entry.number(&format!("extents.{axis}")).map(f64::abs);
    let (wide, deep) = (half("x")?, half("z")?);
    (wide > 0.0 && deep > 0.0).then_some((own, [wide, 1.0, deep]))
}

/// The ways between *tiles* that touch: a side or, where no side leads there, a corner. Straight on it is one way, as long as
/// the street stays the same. A tile alone is a way to itself. A gate reaches from the tile before it to the one after it, whether
/// something lies there or not: each that is shipped is made for two tiles. In a row of them every second tile has one.
fn links(tiles: &BTreeMap<[i64; 2], i64>, is_gate: impl Fn(i64) -> bool) -> Vec<Link> {
    let is_there = |own: [i64; 2]| tiles.contains_key(&own);
    let goes = |[x, z]: [i64; 2], [a, b]: [i64; 2]| {
        let to = [x + a, z + b];
        let same = tiles.get(&to).is_some_and(|own| tiles.get(&[x, z]) == Some(own));
        (is_there([x, z]) && is_there(to))
            .then_some(same)
            .filter(|_| a == 0 || b == 0 || !is_there([x + a, z]) && !is_there([x, z + b]))
    };
    let is_gate = |own: [i64; 2]| tiles.get(&own).is_some_and(|own| is_gate(*own));
    let middle = |own: [i64; 2]| own.map(|own| own as f64 + 0.5);
    let mut found = Vec::new();
    let mut linked = BTreeSet::new();
    for way in [[1, 0], [0, 1], [1, 1], [1, -1]] {
        for (&at, &street) in tiles {
            let step = |many: i64| [at[0] + many * way[0], at[1] + many * way[1]];
            let Some(is_same) = goes(at, way) else { continue };
            linked.extend([at, step(1)]);
            // One that goes on from the tile before is in the way of that one, and so is the one behind a gate.
            let is_before = goes(step(-1), way).is_some();
            if is_before && is_gate(at) || is_same && goes(step(-1), way) == Some(true) {
                continue;
            }
            let mut last = 1;
            while let Some(is_same) = goes(step(last), way)
                && (is_same && tiles[&step(1)] == street && !is_gate(at) || is_gate(step(last)))
            {
                last += 1;
            }
            if !is_gate(at) && !is_gate(step(1)) {
                found.push(Link { from: middle(at), to: middle(step(last)), street });
                continue;
            }
            let first = -i64::from(is_gate(at));
            let until = last + i64::from(is_gate(step(last)));
            let link = |from: i64, to: i64, street| Link {
                from: middle(step(from)),
                to: middle(step(to)),
                street,
            };
            let street = if is_gate(at) { tiles[&at] } else { tiles[&step(1)] };
            let pairs = (first..until - 1).step_by(2);
            found.extend(pairs.map(|own| link(own, own + 2, street)));
            let beside = [at, step(last)].into_iter().find(|own| !is_gate(*own));
            let rest = beside.filter(|_| (until - first) % 2 == 1);
            found.extend(rest.map(|own| link(until - 1, until, tiles[&own])));
        }
    }
    let alone = tiles.iter().filter(|own| !linked.contains(own.0));
    found.extend(alone.map(|(&own, &street)| Link { from: middle(own), to: middle(own), street }));
    found
}

fn mount(cfg: &str, mut place: Place, [x, z]: [f64; 2]) -> Mount {
    place.position[0] += x;
    place.position[2] += z;
    Mount { cfg: cfg.into(), place, joint: None, label: "a street".into() }
}

impl Streets {
    /// Err: what was NOT FOUND.
    pub fn read(game: &Game) -> Result<Self, String> {
        let text = game.bytes(sources(game.which).assets).map_err(|why| why.to_string())?;
        let own = match game.which {
            Which::Anno1800 => {
                streets_1800::Streets::read(&text, game).map(Box::new).map(Self::Anno1800)
            }
            Which::Anno117 => streets_117::Streets::read(&text, game).map(Self::Anno117),
        };
        own.ok_or_else(|| "the streets of the game".into())
    }

    /// All of them as if one pull had gone through those that lie side by side, and nothing built beside them.
    pub fn lay(&self, tiles: &Tiles, game: &Game) -> Laid {
        self.lay_beside(tiles, None, &[], game)
    }

    /// The same; *joins*: between which two tiles a rail of Anno 1800 leads, as it was pulled; what is no rail does not ask for
    /// them, and neither does Anno 117. None: between all that lie side by side.
    /// *built*: the middles of the tiles of the houses' plots, in the space of the game. Anno 117 fills the ground between them
    /// and a slanted street.
    pub fn lay_beside(
        &self,
        tiles: &Tiles,
        joins: Option<&Joins>,
        built: &[[f64; 2]],
        game: &Game,
    ) -> Laid {
        let Some(first) = tiles.keys().next() else { return Laid::default() };
        // From the picture, which has x the other way round, to the game: tile + 0.5 + off.
        let there = |[x, z]: [i64; 2]| [-x as f64 / 4.0, z as f64 / 4.0];
        let off = there(*first).map(|own| (own - 0.5).rem_euclid(1.0));
        let tile = |own: &[i64; 2]| {
            let [x, z] = there(*own);
            [x - 0.5 - off[0], z - 0.5 - off[1]].map(|own| own.round() as i64)
        };
        let tiles = tiles.iter().map(|(own, street)| (tile(own), *street));
        match self {
            Self::Anno1800(own) => {
                let tiles = tiles.map(|(own, street)| (own.map(|own| own as i32), street));
                let pair = |own: &[[i64; 2]; 2]| own.map(|own| tile(&own).map(|own| own as i32));
                let joins = joins.map(|own| own.iter().map(pair).collect());
                flat(own.lay_joined(&tiles.collect(), joins.as_ref(), game), off, game)
            }
            Self::Anno117(own) => {
                // Only what is of one net meets: a hedge does not grow out of a street.
                let mut nets: BTreeMap<_, BTreeMap<[i64; 2], i64>> = BTreeMap::new();
                for (at, street) in tiles {
                    nets.entry(own.net(street)).or_default().insert(at, street);
                }
                let all = nets.values().flat_map(|all| links(all, |street| own.is_gate(street)));
                let all: Vec<_> = all.collect();
                let way = own.lay(&all);
                // A house half a tile beside the raster of the street touches none of its tiles whole.
                let on = |own: &[f64; 2]| {
                    let own = [0, 1].map(|axis| own[axis] - 0.5 - off[axis]);
                    let is_on = own.iter().all(|own| (own - own.round()).abs() < 0.1);
                    is_on.then(|| own.map(|own| own.round() as i64))
                };
                let beside = own.beside(&all, &built.iter().filter_map(on).collect());
                let notes = [way.notes, beside.notes].concat();
                let mut found = Laid { notes, ..Laid::default() };
                for own in way.pieces.into_iter().chain(beside.pieces) {
                    match own.bend {
                        Some(bend) => found.bends.push((own.cfg, bend.moved(off))),
                        None => found.stands.push(mount(&own.cfg, own.place, off)),
                    }
                }
                found
            }
        }
    }
}

/// The mesh of a piece whose part stands there by *place*, laid along the curve as the shader of the game does it. Its
/// corners lie then where the scene has them.
pub fn bent(own: &rdm::Model, place: &Place, bend: &Bend) -> rdm::Model {
    let mut own = own.clone();
    let matrix = place.matrix();
    let there = |[x, y, z]: [f64; 3], w: f64| -> [f64; 3] {
        [0, 1, 2].map(|at| {
            matrix[at] * x + matrix[4 + at] * y + matrix[8 + at] * z + matrix[12 + at] * w
        })
    };
    for mesh in &mut own.meshes {
        let along: Vec<f64> =
            mesh.positions.iter().map(|own| there(own.map(f64::from), 1.0)[2]).collect();
        for own in &mut mesh.positions {
            *own = bend.place(there(own.map(f64::from), 1.0)).map(|own| own as f32);
        }
        let turned = |own: [f32; 3], z: f64| {
            bend.turned(there(own.map(f64::from), 0.0), z).map(|own| own as f32)
        };
        for (own, z) in mesh.normals.iter_mut().zip(&along) {
            *own = turned(*own, *z);
        }
        for (own, z) in mesh.tangents.iter_mut().zip(&along) {
            let [x, y, z] = turned([own[0], own[1], own[2]], *z);
            *own = [x, y, z, own[3]];
        }
    }
    own
}

fn flat(way: streets_1800::Way, off: [f64; 2], game: &Game) -> Laid {
    let mut found = Laid { notes: way.notes, ..Laid::default() };
    let mut squares: HashMap<i64, Vec<Square>> = HashMap::new();
    for own in &way.pieces {
        if let Some((file, place)) = &own.stands {
            found.stands.push(mount(file, *place, off));
        }
        if let Some(cell) = own.cell {
            let at = [0, 1].map(|axis| f64::from(own.tile[axis]) + off[axis]);
            squares.entry(own.street).or_default().push((at, seen(cell, own.turn)));
        }
    }
    let mut squares: Vec<_> = squares.into_iter().collect();
    squares.sort_by_key(|own| own.0);
    for (street, squares) in squares {
        let Some((material, scale)) = way.looks.get(&street).and_then(|own| look(own, game)) else {
            found.notes.push(format!("the picture of the street {street} is NOT FOUND"));
            continue;
        };
        let mesh = mesh(&squares, scale);
        found.flats.push(Flat { materials: vec![material], mesh, scale });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separate_pulls_have_to_meet_even_when_both_stops_are_joined() {
        let mut own = Tracks {
            tiles: Tiles::new(),
            joins: [[[0, 0], [4, 0]], [[4, 4], [0, 4]]].into(),
            stops: vec![(0, Some([0, 0])), (1, Some([0, 4]))],
        };
        let station = |i| Some(i == 0);
        assert!(own.status(station).contains("1 on separate tracks"));
        own.joins.insert([[4, 4], [4, 0]]);
        assert!(own.status(station).starts_with("1/1 stops connected"));
        assert!(own.status(|_| None).contains("Unknown rail roles: 2"));
        own.stops[1].1 = None;
        assert!(own.status(station).contains("without a rail join"));
    }

    #[test]
    fn rail_exits_turn_on_the_same_shifted_grid_as_the_streets() {
        let first = [-21, 17];
        for (turn, expected) in [(0., [0, 12]), (90., [12, 0]), (180., [0, -12]), (270., [-12, 0])]
        {
            let stand = Stand { x: -1.25, z: -0.75, turn, ..Stand::default() };
            let [x, z] = rail_tile(first, &stand, [0., 0., 3.]).unwrap();
            assert_eq!([x + 5, z + 3], expected);
        }
    }

    #[test]
    fn a_side_track_and_a_removed_exit_do_not_create_a_rail_link() {
        let exit = [2, 14];
        let next = [2, 18];
        let base = [2, 2];
        let tiles: Tiles = [(exit, 1), (next, 1), ([6, 6], 1), ([6, 10], 1)].into();
        let joins: Joins = [[[6, 6], [6, 10]]].into();
        let mut own = Tracks { tiles: tiles.clone(), joins: joins.clone(), stops: Vec::new() };
        let bounds = [base, [6, 10]];
        assert!(!own.connect(base, exit, 1, &BTreeSet::new(), bounds));
        assert!(!own.connect(base, [6, 10], 1, &[[6, 10]].into(), bounds));
        assert_eq!(own.tiles, tiles);
        own.joins.insert([exit, next]);
        assert!(own.connect(base, exit, 1, &[exit, next].into(), bounds));
        assert_eq!(own.joins.len(), 5);
        assert_eq!(own.tiles.len(), 7);
        assert!(own.joins.contains(&[[2, 6], base]));
        assert!(own.joins.iter().all(|[a, b]| a[0] == b[0]));
    }

    #[test]
    fn invalid_rail_markers_never_add_a_partial_track() {
        let stand = Stand::default();
        for n in [1e30, -1e30, f64::NAN, f64::INFINITY] {
            assert_eq!(rail_tile([0, 0], &stand, [n, 0., 0.]), None);
        }
        let bounds = [[-12, -12], [12, 12]];
        let tiles = Tiles::from([([0, 4], 7)]);
        let mut own = Tracks { tiles: tiles.clone(), joins: Joins::new(), stops: Vec::new() };
        for (base, exit) in [
            ([0, 0], [0, 5]),
            ([0, 0], [0, 4_000_000_000]),
            ([0, 4_000_000_000], [0, 0]),
            ([0, 0], [0, 12]),
        ] {
            assert!(!own.connect(base, exit, 1, &[exit].into(), bounds));
            assert_eq!(own.tiles, tiles);
            assert!(own.joins.is_empty());
        }
    }

    #[test]
    #[ignore = "needs installed Anno 1800"]
    fn the_harbour_and_refinery_extend_only_a_connected_rail() {
        use anno_files::whole_chain::Chains;
        let game = Game::open(std::env::var("ANNO_1800").unwrap().as_ref()).unwrap();
        let Streets::Anno1800(own) = Streets::read(&game).unwrap() else { panic!() };
        let chains = Chains::read(&game).unwrap();
        let chain = chains.whole(500506).unwrap();
        let stand = |guid| {
            let stage = chain.stages.iter().find(|s| s.building.guid == guid).unwrap();
            Stand { cfg: stage.look.unwrap().into(), ..Stand::default() }
        };
        let catalogue = anno_files::catalogue::Catalogue::read(&game).unwrap();
        let sites = vec![stand(100783), Stand { x: 8.5, turn: 90., ..stand(101331) }];
        let tiles: Tiles = [10, 14, 18, 22].map(|x| ([x, 0], 1010136)).into();
        let mut scene = anno_files::scene::Kept {
            game: "1800".into(),
            stands: sites,
            joins: Some(joins_of(&tiles)),
            streets: tiles,
            ..Default::default()
        };
        let report = |s: &anno_files::scene::Kept| {
            let copy = anno_files::scene::Kept::read(&s.text()).unwrap();
            let rail =
                tracks(&own, &copy.stands, &copy.streets, copy.joins.as_ref(), &game).unwrap();
            rail.status(|i| {
                own.is_train_station(catalogue.assets_of(&copy.stands[i].cfg.to_lowercase()))
            })
        };
        let text = report(&scene);
        assert!(text.starts_with("1/1 stops connected"), "{text}");
        scene.joins.as_mut().unwrap().remove(&[[14, 0], [18, 0]]);
        let text = report(&scene);
        assert!(text.contains("1 on separate tracks"), "{text}");
        for (guid, from, next, inner) in [
            (101331, [0, 12], [0, 16], 3),
            (101331, [0, -12], [0, -16], 3),
            (100780, [0, -12], [0, -16], 3),
            (100783, [10, 0], [14, 0], 4),
            (100784, [10, 0], [14, 0], 0),
        ] {
            for turn in [0., 90., 180., 270.] {
                let mut site = stand(guid);
                site.turn = turn;
                let rotated = |[x, z]: [i64; 2]| {
                    let (s, c) = turn.to_radians().sin_cos();
                    let (x, z) = (x as f64, z as f64);
                    [(x * c + z * s).round() as i64, (z * c - x * s).round() as i64]
                };
                let tiles: Tiles = [from, next].map(|t| (rotated(t), 1010136)).into();
                let run =
                    |sites: &[Stand], joins| tracks(&own, sites, &tiles, joins, &game).unwrap();
                let laid = run(std::slice::from_ref(&site), None);
                assert_eq!(laid.tiles.len(), 2 + inner, "{guid} {turn}");
                assert_eq!(laid.joins.len(), 1 + inner);
                let none = Joins::new();
                assert_eq!(run(&[site], Some(&none)).tiles, tiles);
                assert_eq!(run(&[], None).tiles, tiles);
            }
        }
    }

    /// A tile turned by quarters is the unturned one turned against the clock from above, x to the right and z up.
    #[test]
    fn a_turned_tile_is_the_same_tile_turned() {
        let cell = [0.25, 0.5, 0.5, 0.75];
        let first = seen(cell, 0);
        // Its picture is upright: its left edge at the low x, its top at the high z.
        assert_eq!(first, [[0.25, 0.75], [0.5, 0.75], [0.5, 0.5], [0.25, 0.5]]);
        for turn in 1..4 {
            let own = seen(cell, turn);
            (0..4).for_each(|at| assert_eq!(own[(at + turn as usize) % 4], first[at], "{turn}"));
        }
    }

    #[test]
    fn straight_on_is_one_way() {
        let lay = |own: &[[i64; 2]]| links(&own.iter().map(|own| (*own, 7)).collect(), |_| false);
        let ends = |own: &[Link]| own.iter().map(|own| (own.from, own.to)).collect::<Vec<_>>();
        assert_eq!(ends(&lay(&[[0, 0]])), [([0.5, 0.5], [0.5, 0.5])]);
        assert_eq!(ends(&lay(&[[0, 0], [1, 0], [2, 0]])), [([0.5, 0.5], [2.5, 0.5])]);
        let bend = lay(&[[0, 0], [1, 0], [1, 1], [1, 2]]);
        assert_eq!(ends(&bend), [([0.5, 0.5], [1.5, 0.5]), ([1.5, 0.5], [1.5, 2.5])]);
        assert_eq!(ends(&lay(&[[0, 0], [1, 1], [2, 2]])), [([0.5, 0.5], [2.5, 2.5])]);
        assert_eq!(ends(&lay(&[[0, 1], [1, 0]])), [([0.5, 1.5], [1.5, 0.5])]);
        // Another street begins where the first one ends.
        let row = |own: &[i64]| -> Vec<_> {
            let tiles = own.iter().enumerate().map(|(at, own)| ([at as i64, 0], *own)).collect();
            let all = links(&tiles, |own| own == 9);
            all.iter().map(|own| (own.from[0] - 0.5, own.to[0] - 0.5, own.street)).collect()
        };
        assert_eq!(row(&[7, 7, 8, 8]), [(0.0, 1.0, 7), (1.0, 2.0, 7), (2.0, 3.0, 8)]);
        // A gate (9) has a way of its own from tile to tile beside it, also at an end.
        assert_eq!(row(&[7, 7, 9, 7]), [(0.0, 1.0, 7), (1.0, 3.0, 9)]);
        assert_eq!(row(&[7, 9, 7, 7]), [(0.0, 2.0, 9), (2.0, 3.0, 7)]);
        assert_eq!(row(&[7, 9, 9, 7]), [(0.0, 2.0, 9), (2.0, 3.0, 7)]);
        assert_eq!(row(&[7, 9, 9, 9, 7]), [(0.0, 2.0, 9), (2.0, 4.0, 9)]);
        assert_eq!(row(&[9, 7, 7]), [(-1.0, 1.0, 9), (1.0, 2.0, 7)]);
        assert_eq!(row(&[7, 9]), [(0.0, 2.0, 9)]);
    }

    #[test]
    fn all_that_lie_side_by_side_are_joined() {
        let tiles: Tiles = [[2, 2], [6, 2], [6, 6], [14, 2], [10, 10]].map(|own| (own, 7)).into();
        let all: Vec<_> = joins_of(&tiles).into_iter().collect();
        assert_eq!(all, [[[2, 2], [6, 2]], [[6, 2], [6, 6]]]);
    }

    /// Anno 1800: two rails side by side stay two where the pulls say so; an old scene is laid as before.
    #[test]
    #[ignore = "needs the installed game: ANNO_1800"]
    fn rails_lead_where_they_were_pulled() {
        let game = Game::open(std::env::var("ANNO_1800").unwrap().as_ref()).unwrap();
        let own = Streets::read(&game).unwrap();
        let Streets::Anno1800(all) = &own else { panic!() };
        let uvs = |tiles: &Tiles, joins: Option<&Joins>| {
            let laid = own.lay_beside(tiles, joins, &[], &game);
            laid.flats.iter().map(|own| format!("{:?}", own.mesh.meshes[0].uvs)).collect::<Vec<_>>()
        };
        let mut apart = Vec::new();
        for street in all.all() {
            let rows = (0..5).flat_map(|x| [[4 * x + 2, 2], [4 * x + 2, 6]]);
            let tiles: Tiles = rows.map(|own| (own, street)).collect();
            let all = joins_of(&tiles);
            assert_eq!(uvs(&tiles, None), uvs(&tiles, Some(&all)), "{street}");
            let along: Joins = all.into_iter().filter(|own| own[0][1] == own[1][1]).collect();
            if uvs(&tiles, None) != uvs(&tiles, Some(&along)) {
                apart.push(street);
            }
        }
        println!("streets that ask for the pulls: {apart:?}");
        assert!(!apart.is_empty());
    }

    /// Both games: each tile of a street lies where the scene says, with the cell of its picture worked out by hand.
    #[test]
    #[ignore = "needs the installed games: ANNO_1800, ANNO_117"]
    fn a_street_lies_where_the_scene_has_it() {
        let game = Game::open(std::env::var("ANNO_1800").unwrap().as_ref()).unwrap();
        let own = Streets::read(&game).unwrap();
        let way: Tiles = (0..5).map(|own| ([4 * own + 2, 2], 1000178)).collect();
        let laid = own.lay(&way, &game);
        assert_eq!((laid.flats.len(), laid.notes.len()), (1, 0), "{:?}", laid.notes);
        let Flat { mesh, scale, .. } = &laid.flats[0];
        let mesh = &mesh.meshes[0];
        assert_eq!((mesh.positions.len(), *scale), (20, [2.0, 1.0, 4.5]));
        let xs = mesh.positions.iter().map(|own| f64::from(own[0]) * scale[0]);
        let ends = xs.fold([9.0_f64, -9.0], |own, x| [own[0].min(x), own[1].max(x)]);
        assert_eq!(ends, [-5.0, 0.0]); // the picture has x the other way round
        // Each corner is 2.5 texels inside of its cell, 4 by 9 cells of 256 texels.
        for uv in &mesh.uvs {
            for (own, cells) in [(uv[0], 4.0_f64), (uv[1], 9.0)] {
                let texels = f64::from(own) * cells * 256.0;
                let far = (texels - (texels / 256.0).round() * 256.0).abs();
                assert!((far - 2.5).abs() < 0.01, "{own}: {far}");
            }
        }

        let game = Game::open(std::env::var("ANNO_117").unwrap().as_ref()).unwrap();
        let Streets::Anno117(all) = Streets::read(&game).unwrap() else { panic!() };
        let street = all.all()[0];
        let way: Tiles = (0..5).map(|own| ([4 * own + 2, 2], street)).collect();
        let laid = Streets::Anno117(all).lay(&way, &game);
        println!("{street}: {:?} {:?}", laid.stands, laid.notes);
        assert!(!laid.stands.is_empty());
        assert!(laid.stands.iter().all(|own| (-5.0..=0.0).contains(&own.place.position[0])));
    }

    /// Anno 1800, a picture straight from above (ANNO_PICTURE, a .tga of the scene ANNO_SCENE) without the ground of the
    /// region, whose grass is seen through the holes of a cell: each tile looks like the
    /// cell of its street's picture, in the turn it was given, more than like any other cell or turn.
    #[test]
    #[ignore = "needs the installed game and a picture: ANNO_1800, ANNO_SCENE, ANNO_PICTURE"]
    fn each_tile_of_the_picture_is_its_cell() {
        const SIDE: usize = 24; // so many places across a tile are looked at
        const BEHIND: [f64; 2] = [30.0, 0.0]; // the bare floor of the view, through the holes of a cell
        const SHIFTS: i32 = 3; // dots: the view leans by a degree
        let asked = |name: &str| std::env::var(name).unwrap();
        let game = Game::open(asked("ANNO_1800").as_ref()).unwrap();
        let text = std::fs::read_to_string(asked("ANNO_SCENE")).unwrap();
        let kept = anno_files::scene::Kept::read(&text).unwrap();
        let Streets::Anno1800(all) = Streets::read(&game).unwrap() else { panic!() };
        // As `lay` has it; the middles of this scene are halves of a tile.
        let tile = |own: &[i64; 2]| [(-own[0] - 2) / 4, (own[1] - 2).div_euclid(4)];
        let tiles =
            kept.streets.iter().map(|(own, street)| (tile(own).map(|own| own as i32), *street));
        let way = all.lay(&tiles.collect(), &game);

        let tga = std::fs::read(asked("ANNO_PICTURE")).unwrap();
        let size = |at: usize| usize::from(u16::from_le_bytes([tga[at], tga[at + 1]]));
        let (across, down, bytes) = (size(12), size(14), usize::from(tga[16] / 8));
        let is_upright = tga[17] & 0x20 != 0;
        // How bright it is, and whether it is earth or grass.
        let parts = |b: u8, g: u8, r: u8| {
            let [b, g, r] = [b, g, r].map(f64::from);
            [0.3 * r + 0.6 * g + 0.1 * b, r - g]
        };
        let shown = |x: f64, y: f64| {
            let (x, y) = (x as usize, y as usize);
            let y = if is_upright { y } else { down - 1 - y };
            let at = 18 + (y * across + x) * bytes;
            parts(tga[at], tga[at + 1], tga[at + 2])
        };
        // How a cell looks in a turn, at the same places as the tile.
        let places: Vec<[f64; 2]> = (0..SIDE * SIDE)
            .map(|own| [own % SIDE, own / SIDE].map(|own| (own as f64 + 0.5) / SIDE as f64))
            .collect();
        let mut pictures = HashMap::new();
        for (street, cfg) in &way.looks {
            let (material, _) = look(cfg, &game).unwrap();
            let file = game.bytes(material.diffuse.as_ref().unwrap()).unwrap();
            pictures.insert(*street, anno_render::unpacked::Pixels::read(&file, u32::MAX).unwrap());
        }
        // First all that is bright, then all that is earth or grass.
        let apart = |all: Vec<[f64; 2]>| -> Vec<f64> {
            (0..2).flat_map(|at| all.iter().map(move |own| own[at])).collect()
        };
        let looks = |street: i64, cell: [f64; 4], turn: u32| -> Vec<f64> {
            let own = &pictures[&street];
            let [a, b, _, d] = seen(cell, turn);
            let one = |[x, z]: &[f64; 2]| {
                let uv =
                    [0, 1].map(|axis| a[axis] + x * (b[axis] - a[axis]) + z * (d[axis] - a[axis]));
                // The mean of what one place covers.
                let mut sum = [0.0; 2];
                for step in 0..64 {
                    let off = [step % 8, step / 8].map(|own| f64::from(own - 4) * 1.3);
                    let at = |axis: usize, size: usize| {
                        (uv[axis] * size as f64 + off[axis]).clamp(0.0, size as f64 - 1.0) as usize
                    };
                    let [r, g, b, a] = own.own[at(1, own.down) * own.across + at(0, own.across)];
                    let a = f64::from(a) / 255.0;
                    let own = parts(b, g, r);
                    (0..2).for_each(|at| sum[at] += a * own[at] + (1.0 - a) * BEHIND[at]);
                }
                sum
            };
            apart(places.iter().map(one).collect())
        };
        let alike = |a: &[f64], b: &[f64]| {
            let mean = |own: &[f64]| own.iter().sum::<f64>() / own.len() as f64;
            let (mut both, mut one, mut other) = (0.0, 0.0, 0.0);
            for (a, b) in a.chunks(SIDE * SIDE).zip(b.chunks(SIDE * SIDE)) {
                let (first, second) = (mean(a), mean(b));
                for (a, b) in a.iter().zip(b) {
                    both += (a - first) * (b - second);
                    one += (a - first).powi(2);
                    other += (b - second).powi(2);
                }
            }
            both / (one * other).sqrt().max(1e-9)
        };
        let drawn: Vec<_> = way.pieces.iter().filter_map(|own| Some((own, own.cell?))).collect();
        let wanted: Vec<_> =
            drawn.iter().map(|(own, cell)| looks(own.street, *cell, own.turn)).collect();
        // A tile in the picture, which has x the other way round and z downwards; [middle x, middle y, size].
        let tile = |at: [i32; 2], [x, y, size]: [f64; 3], blur: i32| -> Vec<f64> {
            let one = |[a, b]: &[f64; 2]| {
                let (x, y) = (x - size * (f64::from(at[0]) + a), y + size * (f64::from(at[1]) + b));
                let mut sum = [0.0; 2];
                for step in 0..blur * blur {
                    let off = [step % blur, step / blur].map(|own| f64::from(own - blur / 2));
                    let own = shown(x + off[0], y + off[1]);
                    (0..2).for_each(|at| sum[at] += own[at]);
                }
                sum
            };
            apart(places.iter().map(one).collect())
        };
        let score = |from: [f64; 3]| {
            let one = |((own, _), wanted): (&(&streets_1800::Piece, [f64; 4]), &Vec<f64>)| {
                alike(&tile(own.tile, from, 1), wanted)
            };
            drawn.iter().zip(&wanted).map(one).sum::<f64>() / drawn.len() as f64
        };
        // Where the middle of the scene is in the picture and how large a tile: what fits best.
        let first = asked("ANNO_FROM");
        let first: Vec<f64> = first.split(',').map(|own| own.parse().unwrap()).collect();
        let mut best = ([first[0], first[1], first[2]], -1.0);
        for steps in [[8.0, 8.0, 0.8], [2.0, 2.0, 0.2], [0.5, 0.5, 0.05]] {
            let from = best.0;
            for step in 0..9 * 9 * 9 {
                let off = [step % 9 - 4, step / 9 % 9 - 4, step / 81 - 4];
                let own = [0, 1, 2].map(|at| from[at] + f64::from(off[at]) * steps[at]);
                let now = score(own);
                if now > best.1 {
                    best = (own, now);
                }
            }
        }
        println!("{:?}: {:.3} alike, {} tiles", best.0, best.1, drawn.len());
        let mut cells: HashMap<i64, Vec<[f64; 4]>> = HashMap::new();
        for (own, cell) in &drawn {
            let cells = cells.entry(own.street).or_default();
            if !cells.contains(cell) {
                cells.push(*cell);
            }
        }
        let (mut wrong, mut kinds) = (0, BTreeSet::new());
        for ((own, cell), wanted) in drawn.iter().zip(&wanted) {
            let wide = 2 * SHIFTS + 1;
            let shift = |step: i32| {
                let off = [step % wide, step / wide].map(|own| f64::from(own - SHIFTS));
                tile(own.tile, [best.0[0] + off[0], best.0[1] + off[1], best.0[2]], 3)
            };
            let seen: Vec<_> = (0..wide * wide).map(shift).collect();
            let alike =
                |wanted: &[f64]| seen.iter().map(|own| alike(own, wanted)).fold(-1.0, f64::max);
            let mine = alike(wanted);
            let mut other = (-1.0, [0.0; 4], 0);
            for own_cell in &cells[&own.street] {
                for turn in 0..4 {
                    if (own_cell, turn) != (cell, own.turn) {
                        let now = alike(&looks(own.street, *own_cell, turn));
                        if now > other.0 {
                            other = (now, *own_cell, turn);
                        }
                    }
                }
            }
            kinds.insert(format!("{} {cell:.3?} {}", own.street, own.turn));
            wrong += usize::from(mine <= other.0);
            println!(
                "{:?} {cell:.2?} turn {}: {mine:.3}, the next {:.3} {:.2?} turn {}",
                own.tile, own.turn, other.0, other.1, other.2
            );
        }
        let all = drawn.len();
        println!("{} kinds of cell and turn, {wrong} of {all} wrong", kinds.len());
        assert_eq!(wrong, 0);
    }
}
