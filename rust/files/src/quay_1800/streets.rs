//! The streets of Anno 1800 as a player lays them: from the tiles to the piece on each of them. A street, a canal and the
//! paving under a quay are all assets with `Street`, and one rule of the game picks for all of them (0x140c68f00,
//! 0x140c6aaa0, 0x140c6a3c0; the head of `quay_1800.rs` tells it). Rails have a rule of their own (`rails.rs`).
//!
//! What one sees of a picture (0x140c660a0):
//! - a flat square of 1 x 1 on the ground with one cell of the picture of the street's .cfg (0x141dc5f60). The game leaves
//!   a rim out so that the neighbours do not shine in: U = column / columns + rim + (1 / columns - 2 rim) u with
//!   rim = texels / (256 columns), V the same with the rows (0x141dc8219, 0x141dcaa55);
//! - over it the prop that stands in that cell of the .cfg (0x141dc7350);
//! - with `RenderCfgAdditionInsteadOfDecal` neither, but the .cfg of that number in `CfgAdditionAtlas`, about the middle of
//!   the tile and turned with it (0x140c6d340).
use std::collections::{HashMap, HashSet};

use super::rails::Kind;
use super::{Quays, Street};
use crate::cfg::{Node, Place};
use crate::game::Game;
use crate::inherited::{self, Assets};
use crate::program::Program;

/// Takes how many texels of a cell are left out on each side, before it divides them by the texels of the picture; and
/// just before it, how many bits a number of cells goes up to be texels.
const RIM: (u64, &str) = (
    0x1_41DC_81FE,
    "f3 0f 10 1d ?? ?? ?? ?? 0f 28 cb f3 0f 5e c8 66 41 0f 6e c1 0f 5b c0 f3 0f 5e d8 f3 0f 11 5b 28",
);
const CELL: (u64, &str) = (0x1_41DC_81CB, "83 e1 7f c1 e1 ?? 44 0f b6 43 22 41 8b c0 83 e0 7f");

/// What lies on one tile.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub tile: [i32; 2],
    pub street: i64,
    /// The number of the cell, row by row.
    pub picture: u8,
    /// How many quarters against the clock, x to the right and z up.
    pub turn: u32,
    /// The part of the picture that lies on the ground: left, top, right, bottom, from 0 to 1. None: nothing does.
    pub cell: Option<[f64; 4]>,
    /// What stands there, with its place on the raster of the map.
    pub stands: Option<(String, Place)>,
}

/// The pieces, the .cfg whose first decal has the picture of each street, and what cannot be laid.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Way {
    pub pieces: Vec<Piece>,
    pub looks: HashMap<i64, String>,
    pub notes: Vec<String>,
}

/// All streets of the game.
#[derive(Default)]
pub struct Streets {
    own: Quays,
    stations: Option<HashSet<i64>>,
    /// Names requested from a building's .ifo by its logistic node.
    pub sockets: Option<(String, Vec<String>)>,
    work_blocks: HashMap<i64, bool>,
    /// The rim of a cell, as a part of the cell. None: NOT FOUND.
    rim: Option<f64>,
}

// Street reader slot 3 clears the whole word at +0x58, including IsGroundDecal at
// +0x5e, when there is no base. Verify both the zero and its store for absent tags.
fn decal_default(program: &Program) -> Option<bool> {
    let (start, _) = program.located(0x1_420E_B49F, "33 ff c6 43 10 00 48 89 7b 18 48 85 c9")?;
    let (store, _) = program.located(0x1_420E_B4F2, "48 89 7b 58 48 89 7b 60 66 89 7b 68")?;
    (store.checked_sub(start)? == 0x53).then_some(false)
}

fn blocks(street: &Node, default: Option<bool>) -> Option<bool> {
    match street.child("isgrounddecal").map(|tag| tag.text.trim()) {
        Some("1") => Some(false),
        Some("0") => Some(true),
        Some(_) => None,
        None => default.map(|decal| !decal),
    }
}

fn rim(program: &Program) -> Option<f64> {
    let (at, code) = program.located(RIM.0, RIM.1)?;
    let way = i32::from_le_bytes(code.get(4..8)?.try_into().ok()?);
    let texels = f32::from_le_bytes(program.exactly((at + 8).checked_add_signed(way.into())?)?);
    let bits = *program.located(CELL.0, CELL.1)?.1.get(5)?;
    Some(f64::from(texels) / f64::from(1_u32.checked_shl(bits.into())?))
}

/// Why nothing is seen of a street without a .cfg.
const UNSEEN: &str = "has no picture: the game draws nothing of it";

/// The turn of a tile as one of an object: a quarter against the clock from above (0x141dc7523).
fn turned(turn: u32) -> [f64; 4] {
    let half = -f64::from(turn) * std::f64::consts::FRAC_PI_4;
    [0.0, half.sin(), 0.0, half.cos()]
}

impl Street {
    fn cell(&self, picture: u8, rim: f64) -> Option<[f64; 4]> {
        let (rows, columns, own) = (self.rows, self.columns, usize::from(picture));
        if own >= rows.checked_mul(columns)? {
            return None;
        }
        let (row, column) = ((own / columns) as f64, (own % columns) as f64);
        let (rows, columns) = (rows as f64, columns as f64);
        Some([
            (column + rim) / columns,
            (row + rim) / rows,
            (column + 1.0 - rim) / columns,
            (row + 1.0 - rim) / rows,
        ])
    }
}

// CLogisticNode loads the base name and the prefix, then appends the loop index.
// See ground-water-and-placement.md, Rails inside buildings. Verify the two loads,
// the initializer and the inclusive loop bound before reading either name.
fn sockets(program: &Program) -> Option<(String, Vec<String>)> {
    let string = |at, signature, start: usize| {
        let (at, bytes) = program.located(at, signature)?;
        let jump = i32::from_le_bytes(bytes.get(start..start + 4)?.try_into().ok()?);
        program.text((at + start as u64 + 4).checked_add_signed(i64::from(jump))?)
    };
    let base = string(0x1_410F_1CA2, "48 8d 05 ?? ?? ?? ?? 48 89 44 24 40 4c 8d 44 24 40", 3)?;
    let prefix = string(0x1_410F_2190, "f2 0f 10 05 ?? ?? ?? ?? f2 0f 11 45 bf 0f b6 05", 4)?;
    let (zero, _) = program.located(0x1_410F_2153, "45 33 ff")?;
    let (init, first) = program.located(0x1_410F_2163, "48 89 81 c8 00 00 00 41 8d 7f ??")?;
    let (_, last) = program.located(0x1_410F_2324, "ff c7 83 ff ?? 7f 4c e9 40 fe ff ff")?;
    let range = first[10]..=last[4];
    if init.checked_sub(zero)? != 0x10 || range.is_empty() {
        return None;
    }
    Some((base, range.map(|number| format!("{prefix}{number}")).collect()))
}

impl Streets {
    /// From assets.xml, the *text*. None: not readable.
    pub fn read(text: &[u8], game: &Game) -> Option<Self> {
        if game.which != crate::game::Which::Anno1800 {
            return None;
        }
        let program = Program::open(&game.exe()).ok();
        let default = program.as_ref().and_then(decal_default);
        let mut work_blocks = HashMap::new();
        let usual = inherited::usual(game, &["street"])?;
        let rest = inherited::defaults(game)?;
        let (numbers, rails) = (super::Numbers::read(game), super::rails(game));
        let mut own = Quays { numbers, rails, ..Quays::default() };
        // A crossing with rails has no mapping.
        for tag in [&b"<DecalMapping>"[..], b"<IsRenderedExternally>"] {
            let mut assets = Assets::read(text, tag)?;
            assets.with_templates(&usual, |_| true);
            for line in assets.with_tag() {
                let Some(street) = assets.whole(&line, &["street"], &usual) else { continue };
                if let Some(blocked) = blocks(&street, default) {
                    work_blocks.insert(line[0], blocked);
                }
                own.streets.insert(line[0], Street::of(&street));
            }
        }
        own.fills(inherited::default(&rest, "defaultvalues", "street"));
        let rim = program.as_ref().and_then(rim);
        let sockets = program.as_ref().and_then(sockets);
        // TrainStation is a property. A refinery also has rail sockets, but
        // it cannot serve as the station simply because it has a base marker.
        let stations = || {
            let usual = inherited::usual(game, &["trainstation"])?;
            let mut assets = Assets::read(text, b"<TrainStation")?;
            assets.with_templates(&usual, |_| true);
            Some(
                assets
                    .with_tag()
                    .into_iter()
                    .filter_map(|line| {
                        assets.whole(&line, &["trainstation"], &usual)?;
                        line.first().copied()
                    })
                    .collect(),
            )
        };
        Some(Self { own, work_blocks, rim, sockets, stations: stations() })
    }

    /// A scene stores only the CFG. Mixed station and non-station identities
    /// cannot be resolved from that alone.
    pub fn is_train_station(&self, ids: &[i64]) -> Option<bool> {
        let stations = self.stations.as_ref()?;
        let first = stations.contains(ids.first()?);
        ids.iter().all(|id| stations.contains(id) == first).then_some(first)
    }

    /// A track or crossing that is actually drawn on the map.
    pub fn is_rail(&self, guid: i64) -> bool {
        self.own.streets.get(&guid).is_some_and(Street::is_laid_rail)
    }

    /// Carry the track's regional picture into the building, without copying a road
    /// or pipe crossing into it. Ambiguous definitions give no answer.
    pub fn plain_rail(&self, guid: i64) -> Option<i64> {
        let rail = self.own.streets.get(&guid).filter(|own| own.is_laid_rail())?;
        let plain = |own: &Street| !own.crosses.is_road && !own.crosses.is_pipe;
        if plain(rail) {
            return Some(guid);
        }
        let mut matches = self
            .own
            .streets
            .iter()
            .filter(|(_, own)| own.cfg == rail.cfg && own.is_laid_rail() && plain(own));
        let found = *matches.next()?.0;
        matches.next().is_none().then_some(found)
    }

    /// Anno 1800 free-area productivity rejects a street unless it is a ground decal.
    /// See free-area.md. Unknown streets and unreadable flags give None. This does
    /// not decide whether the renderer hides grass.
    pub fn blocks_work_area(&self, guid: i64) -> Option<bool> {
        self.work_blocks.get(&guid).copied()
    }

    /// Every street, by its number.
    pub fn all(&self) -> Vec<i64> {
        let mut all: Vec<i64> = self.own.streets.keys().copied().collect();
        all.sort_unstable();
        all
    }

    /// The street that lies where *one* and *other* cross, if one of them is a rail. None: the game has none. The game takes
    /// the one of the region whose tags say what the two say together, with the higher `Quality` (0x14f5947e0, 0x14203d770).
    /// Ours: no region is asked for, but the one with the .cfg of the rail is of its region.
    pub fn crossing(&self, one: i64, other: i64) -> Option<i64> {
        let [one, other] = [one, other].map(|own| self.own.streets.get(&own));
        let (one, other) = (one?, other?);
        let rail = [one, other].into_iter().find(|own| own.is_laid_rail())?;
        let (a, b) = (one.crosses, other.crosses);
        let together = Kind {
            is_road: a.is_road || b.is_road,
            quality: [a, b]
                .iter()
                .filter(|own| own.is_road)
                .map(|own| own.quality)
                .max()
                .unwrap_or(0),
            is_harbour: a.is_harbour || b.is_harbour,
            is_pipe: a.is_pipe || b.is_pipe,
        };
        if !together.is_road && !together.is_pipe {
            return None;
        }
        let fits = |own: &&i64| {
            let street = &self.own.streets[own];
            let kind = street.crosses;
            let is_same = Kind { quality: together.quality, ..kind } == together;
            let is_as_good = !kind.is_road || kind.quality == together.quality;
            street.is_laid_rail() && street.cfg == rail.cfg && is_same && is_as_good
        };
        self.own.streets.keys().filter(fits).min().copied()
    }

    /// What lies on each tile of *tiles*, which say of which street they are: x and z on the raster of the map. Tiles of
    /// other streets beside one another have to be asked for together, as they change each other.
    pub fn lay(&self, tiles: &HashMap<[i32; 2], i64>, game: &Game) -> Way {
        self.lay_joined(tiles, None, game)
    }

    /// The same; *joins*: between which two neighbours a rail leads, in any order. None: between all that lie side by side.
    pub fn lay_joined(
        &self,
        tiles: &HashMap<[i32; 2], i64>,
        joins: Option<&HashSet<[[i32; 2]; 2]>>,
        game: &Game,
    ) -> Way {
        let mut found = Way::default();
        let joins: Option<HashSet<_>> =
            joins.map(|all| all.iter().map(|own| own.map(|[x, z]| (x, z))).collect());
        let streets = tiles.iter().map(|(own, street)| ((own[0], own[1]), *street)).collect();
        let picks = self.own.picks(&streets, joins.as_ref(), &mut found.notes, game);
        if self.rim.is_none() {
            found.notes.push("which part of a street's picture is seen is NOT FOUND".into());
        }
        let mut props = HashMap::new();
        for (tile, own) in picks {
            let street = &self.own.streets[&own.street];
            let picture = own.picture;
            let mut place = Place {
                position: [f64::from(tile.0) + 0.5, 0.0, f64::from(tile.1) + 0.5],
                rotation: turned(own.turn),
                ..Place::default()
            };
            let mut piece = Piece {
                tile: [tile.0, tile.1],
                street: own.street,
                picture,
                turn: own.turn,
                cell: None,
                stands: None,
            };
            if street.is_of_cfgs {
                let file = street.additions.get(usize::from(picture));
                piece.stands = file.filter(|own| game.has(own)).map(|own| (own.clone(), place));
                if piece.stands.is_none() {
                    found.notes.push(format!(
                        "the street {}: its CfgAdditionAtlas has no .cfg for the picture {picture}",
                        own.street
                    ));
                }
            } else if street.cfg.is_empty() {
                // The tile gets the look 0, that of no .cfg (0x140c662cf), and what sets a look up does nothing for that one
                // (0x141dc8077). So it is with the ground under bridges and courtyards: what one sees is the bridge.
                found.notes.push(format!("the street {} {UNSEEN}", own.street));
            } else {
                piece.cell = self.rim.and_then(|rim| street.cell(picture, rim));
                let props = props.entry(own.street).or_insert_with(|| street.props(game));
                piece.stands = props.get(&picture.into()).map(|(file, inner)| {
                    place.then(*inner);
                    (file.clone(), place)
                });
                found.looks.entry(own.street).or_insert_with(|| street.cfg.clone());
            }
            found.pieces.push(piece);
        }
        found.notes.sort();
        found.notes.dedup();
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue;
    use crate::game::Which;
    use crate::quay_1800::{ELSEWHERE, NO_RAIL};
    use std::path::Path;

    #[test]
    fn work_area_distinguishes_ground_decals_from_unknown_flags() {
        let street = Node::read;
        assert_eq!(blocks(&street(""), None), None);
        assert_eq!(blocks(&street(""), Some(false)), Some(true));
        for (value, wanted) in [("0", Some(true)), ("1", Some(false)), ("2", None), ("", None)] {
            let node = street(&format!("<IsGroundDecal>{value}</IsGroundDecal>"));
            assert_eq!(blocks(&node, Some(false)), wanted);
        }
        assert_eq!(Streets::default().blocks_work_area(123), None);
    }

    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn work_area_classifies_installed_streets() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(Path::new(folder)).unwrap();
            if game.which != Which::Anno1800 {
                assert!(Streets::read(&[], &game).is_none());
                continue;
            }
            let text = game.bytes(catalogue::sources(game.which).assets).unwrap();
            let own = Streets::read(&text, &game).unwrap();
            for id in own.all() {
                let street = &own.own.streets[&id];
                let blocks = own.blocks_work_area(id).unwrap();
                println!("{id} {blocks} rail={} {}", street.is_rail, street.cfg);
            }
            // Ordinary streets and laid rails, including a crossing.
            for id in [101308, 101309, 1010136, 1010165, 117729] {
                assert_eq!(own.blocks_work_area(id), Some(true));
            }
            // Quay paving, base under rails, and a decal sharing 117729's CFG.
            for id in [100446, 1010584, 117730] {
                assert_eq!(own.blocks_work_area(id), Some(false));
            }
        }
    }

    #[test]
    fn a_cell_lies_inside_its_part_of_the_picture() {
        let street = Street { rows: 9, columns: 4, ..Street::default() };
        let near = |own: [f64; 4], wanted: [f64; 4]| {
            assert!(own.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-12), "{own:?}");
        };
        near(street.cell(0, 0.0).unwrap(), [0.0, 0.0, 0.25, 1.0 / 9.0]);
        near(street.cell(5, 0.25).unwrap(), [1.25 / 4.0, 1.25 / 9.0, 1.75 / 4.0, 1.75 / 9.0]);
        assert_eq!((street.cell(36, 0.0), Street::default().cell(0, 0.0)), (None, None));
    }

    /// The shapes that a player lays, each with its tiles.
    fn shapes() -> Vec<(&'static str, Vec<[i32; 2]>)> {
        let row = |many: i32| (0..many).map(|x| [x, 0]);
        let up = |x: i32, many: i32| (1..=many).map(move |z| [x, z]);
        let down = |x: i32, many: i32| (1..=many).map(move |z| [x, -z]);
        vec![
            ("one tile", vec![[0, 0]]),
            ("straight", row(5).collect()),
            ("upright", up(0, 5).collect()),
            ("bend", row(3).chain(up(2, 3)).collect()),
            ("T", row(5).chain(up(2, 2)).collect()),
            ("X", row(5).chain(up(2, 2)).chain(down(2, 2)).collect()),
            ("two wide", row(4).chain((0..4).map(|x| [x, 1])).collect()),
            ("square", (0..9).map(|own| [own % 3, own / 3]).collect()),
        ]
    }

    fn turned_alike(own: &Streets, game: &Game, street: i64, (name, tiles): (&str, &[[i32; 2]])) {
        let lay = |tiles: &[[i32; 2]]| -> HashMap<[i32; 2], (u8, u32)> {
            let all = tiles.iter().map(|own| (*own, street)).collect();
            own.lay(&all, game)
                .pieces
                .iter()
                .map(|own| (own.tile, (own.picture, own.turn)))
                .collect()
        };
        let first = lay(tiles);
        let ends = |[x, z]: [i32; 2]| {
            let beside = [[x + 1, z], [x, z + 1], [x - 1, z], [x, z - 1]];
            beside.map(|own| tiles.contains(&own))
        };
        for quarters in 1..4 {
            let turn = |at: [i32; 2]| (0..quarters).fold(at, |[x, z], _| [-z, x]);
            let then = lay(&tiles.iter().map(|own| turn(*own)).collect::<Vec<_>>());
            for (tile, (picture, was)) in &first {
                let (now, is) = then[&turn(*tile)];
                // A piece that looks alike from two sides or from all may lie either way.
                let [right, up, left, down] = ends(*tile);
                let same = match (right == left && up == down, right == up) {
                    (true, true) => 1,
                    (true, false) => 2,
                    _ => 4,
                };
                let is_as_far = (was + quarters) % same == is % same;
                assert!(now == *picture && is_as_far, "{street} {name} {tile:?} by {quarters}");
            }
        }
    }

    /// Anno 1800 has no slanted streets: tiles that touch at a corner only look as each does alone.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn tiles_that_touch_at_a_corner_do_not_join() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(Path::new(folder)).unwrap();
            if game.which != Which::Anno1800 {
                continue;
            }
            let text = game.bytes(catalogue::sources(game.which).assets).unwrap();
            let own = Streets::read(&text, &game).unwrap();
            let (mut many, mut joined) = (0, Vec::new());
            for street in own.all() {
                let lay = |tiles: &[[i32; 2]]| {
                    let all = tiles.iter().map(|own| (*own, street)).collect();
                    let found = own.lay(&all, &game).pieces;
                    found.iter().map(|own| (own.picture, own.turn)).collect::<Vec<_>>()
                };
                let alone = lay(&[[0, 0]]);
                let Some(first) = alone.first() else { continue };
                many += 1;
                for tiles in [[[0, 0], [1, 1], [2, 2]], [[0, 2], [1, 1], [2, 0]]] {
                    let all = lay(&tiles);
                    if all.iter().any(|own| own.0 != first.0) {
                        joined.push((street, first.0, all));
                    }
                }
            }
            println!("{many} streets; another picture at a corner: {joined:?}");
            assert!(many > 0);
        }
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn every_street_of_the_game_has_a_piece_for_every_shape() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(Path::new(folder)).unwrap();
            if game.which != Which::Anno1800 {
                continue;
            }
            let text = game.bytes(catalogue::sources(game.which).assets).unwrap();
            let own = Streets::read(&text, &game).unwrap();
            println!("{} streets, rim {:?}", own.all().len(), own.rim);
            let mut faults = HashMap::<String, usize>::new();
            let (mut good, mut flat, mut stands, mut unseen) = (0, 0, 0, 0);
            for street in own.all() {
                let (mut is_good, mut is_told) = (true, true);
                // A crossing has no picture for one tile and for the middle of an X: each is asked for by itself below.
                let of = &own.own.streets[&street];
                let is_crossing = of.is_laid_rail() && (of.crosses.is_road || of.crosses.is_pipe);
                for (name, tiles) in shapes() {
                    let all: HashMap<_, _> = tiles.iter().map(|own| (*own, street)).collect();
                    let way = own.lay(&all, &game);
                    if is_crossing && ["one tile", "X", "square"].contains(&name) {
                        assert_eq!(way.pieces.len() + 1, all.len(), "{street} {name}");
                        assert!(way.notes.iter().all(|own| own.ends_with(NO_RAIL)));
                        continue;
                    }
                    is_good &= way.pieces.len() == all.len() && way.notes.is_empty();
                    let is_why = |own: &String| own.ends_with(ELSEWHERE) || own.ends_with(UNSEEN);
                    is_told &= !way.notes.is_empty() && way.notes.iter().all(is_why);
                    way.notes.into_iter().for_each(|own| *faults.entry(own).or_default() += 1);
                    flat += way.pieces.iter().filter(|own| own.cell.is_some()).count();
                    stands += way.pieces.iter().filter(|own| own.stands.is_some()).count();
                    if [1000178, 1010136, 112842].contains(&street) {
                        let mut all: Vec<_> = way.pieces.iter().collect();
                        all.sort_by_key(|own| (own.tile[1], own.tile[0]));
                        let all: Vec<_> =
                            all.iter().map(|own| (own.tile, own.picture, own.turn)).collect();
                        println!("{street} {name}: {all:?}");
                    }
                }
                good += usize::from(is_good);
                unseen += usize::from(is_told);
                // Two whose pieces nothing changes by chance: a shape turned by quarters has the same pieces, turned as far.
                if [1000178, 1010136].contains(&street) {
                    for (name, tiles) in shapes() {
                        turned_alike(&own, &game, street, (name, &tiles));
                    }
                }
            }
            println!(
                "{good} streets have a piece everywhere; {flat} flat, {stands} with an object"
            );
            let mut faults: Vec<_> = faults.into_iter().collect();
            faults.sort();
            faults.iter().for_each(|own| println!("  {} times: {}", own.1, own.0));
            // Dirt, stone and a pipe over the rails of Europe and of Africa; two streets make no crossing.
            let crosses =
                [(1000178, 1010136), (1010136, 1010035), (1000178, 119035), (1010035, 119035)];
            let crosses = crosses.map(|(one, other)| own.crossing(one, other));
            assert_eq!(crosses, [1010165, 1010183, 273697, 273698].map(Some));
            assert_eq!(own.crossing(1000178, 1010035), None);
            // Two tracks side by side, each pulled by itself: no tile of one leads to the other.
            let rails = (0..4).flat_map(|x| [[x, 0], [x, 1]]).map(|own| (own, 1010136)).collect();
            let joins = (0..3).flat_map(|x| [0, 1].map(|z| [[x + 1, z], [x, z]])).collect();
            let way = own.lay_joined(&rails, Some(&joins), &game);
            let ends = way.pieces.iter().filter(|own| own.picture == 2).count();
            let straight = way.pieces.iter().filter(|own| own.picture == 1).count();
            assert_eq!((ends, straight), (4, 4));
            assert_eq!(own.crossing(1010136, 1010136), None);
            // Each is laid, or the game itself draws nothing of it.
            assert!(good > 0 && good + unseen == own.all().len(), "{good} and {unseen}");
        }
    }
}
