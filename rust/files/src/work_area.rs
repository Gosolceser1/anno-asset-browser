//! The ground that a building works on: a woodcutter its trees, a beekeeper the meadow. Which
//! tiles lie in it, how much of it has to be free, and which trees the game puts there. Both games,
//! each by its own assets.xml and its own exe.
//!
//! The asset says it in `FreeAreaProductivity`: `InfluenceRadius`, `FreeAreaType`, and how much
//! is needed: a share in Anno 1800 (`NeededAreaPercent`), tiles in Anno 117 (`NeededArea`).
//! The trees stand with the region (`Region/Trees/<FreeAreaType>`: `GUID`, `PlantPercent`, `Prio`),
//! and a building names its regions (`Building/AssociatedRegions`). In Anno 1800 the list of trees
//! that a player may paint himself names the same assets (`ConstructionCategory` 502338, 502339,
//! 134880, 134879).
//!
//! Which tiles (read in both exes 2026-12-28), r being the whole part of the radius, never above
//! the largest nor below the least that the exe has: a tile whose middle is (x, z) from the middle
//! of the building lies in it
//! - in Anno 1800 (0x140d5ca40, the middle of the tile at 0x140d5d150) if x*x + z*z <= r*r;
//! - in Anno 117 (0x142d00f40) if x*x + z*z < r*r. A tile outside has a quarter in it, the triangle
//!   at one of its sides, if the tile past that side is inside and so is one past a side beside
//!   that one: it takes the steps off the rim.
//!
//! The middle of a building lies on a corner of four tiles, on the middle of a side or on that of a
//! tile, by how many tiles it covers; so x and z are whole or whole and a half.
//!
//! Left to the game, because the ground says it: a tile counts only if it is free and on the same
//! island. How trees are planted: `planted`; how they grow and are felled is not read here.
use std::collections::HashMap;

use crate::catalogue::sources;
use crate::cfg::{Node, resolved};
use crate::game::{Game, Which};
use crate::inherited::{Assets, defaults};
use crate::markers::{BUILDS, Markers};
use crate::modules::{Part, name};
use crate::operands::{loads, written};
use crate::program::Program;
use crate::ships::down;

const AREA: &str = "freeareaproductivity";
const REGION: &str = "region";
const TAGS: &[u8] = b"<FreeAreaProductivity>\n<FreeAreaProductivity />\n<Trees>";
/// The sides of a tile in the order of its quarters (0x142d01170 in Anno 117): x and z.
const SIDES: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

/// How much of the area has to be free for all that the building can make.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Needed {
    /// Anno 1800.
    Percent(f64),
    /// Anno 117.
    Tiles(f64),
}

/// What a region has for such an area.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trees {
    /// As `AssociatedRegions` names it.
    pub region: String,
    /// None: the region names no trees for it, as for the meadows of Anno 117.
    pub guid: Option<i64>,
    pub name: String,
    /// `PlantPercent`: None if the region does not say it.
    pub percent: Option<f64>,
    /// The objects of that asset, in its order; some stand there more than once.
    pub objects: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Area {
    pub guid: i64,
    pub name: String,
    pub files: Vec<String>,
    /// As the asset says it, in tiles.
    pub radius: f64,
    /// `FreeAreaType`, as it stands there.
    pub kind: String,
    /// None: not said.
    pub needed: Option<Needed>,
    pub cuts: bool,
    /// Anno 1800: whether it plants anew. None: the game has no such word.
    pub plants: Option<bool>,
    /// One for each region the building is for, as far as that has something for this kind.
    pub trees: Vec<Trees>,
}

/// A tile, or a part of it, in the area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tile {
    /// From the middle of the building: x and z.
    pub middle: [f64; 2],
    /// Its quarters at +x, +z, -x and -z.
    pub quarters: [bool; 4],
}

/// The numbers of the exe.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rule {
    which: Which,
    most: i32,
    least: i32,
    half: f64,
}

impl Rule {
    /// None: not found in the exe.
    fn read(game: &Game) -> Option<Self> {
        let program = Program::open(&game.exe()).ok()?;
        // Takes the radius, and the largest one if that is smaller; the least one likewise; where
        // the middle of a tile lies.
        let (most, least, half) = match game.which {
            Which::Anno1800 => (
                (0x1_40D5_CA20, "f30f2c4810b8????????3bc80f4cc14883c428c3", 6),
                (0x1_40D5_D00F, "bb????????443be3410f4fdc895dac33f6", 1),
                (0x1_40D5_D11A, "f3440f100d????????4c8b6424380f1f8400", 9),
            ),
            Which::Anno117 => (
                (0x1_4372_8257, "c5fa2cc8b8????????3bc80f4cc1488b5c2430", 5),
                (0x1_4372_9257, "bb????????3bfb0f4fdf8bc30fafc3", 1),
                (0x1_42D0_1080, "c4413057c9c57a1015????????8b742460", 13),
            ),
        };
        let whole = |(address, code, at)| {
            let [own] = written(&program, address, code, [at])?;
            Some(i32::from_le_bytes(own)).filter(|own| *own > 0)
        };
        let [half] = loads(&program, half.0, half.1, [half.2])?;
        Some(Self { which: game.which, most: whole(most)?, least: whole(least)?, half })
    }

    fn tiles(&self, radius: f64, is_whole: [bool; 2]) -> Vec<Tile> {
        // As the game cuts it: towards 0.
        let radius = (radius as i32).min(self.most).max(self.least);
        let past = is_whole.map(|own| if own { self.half } else { 0.0 });
        let middle = |x: i32, z: i32| [f64::from(x) + past[0], f64::from(z) + past[1]];
        let square = f64::from(radius * radius);
        let is_in = |x: i32, z: i32| {
            let [x, z] = middle(x, z);
            let own = x * x + z * z;
            if self.which == Which::Anno1800 { own <= square } else { own < square }
        };
        let quarters = |x: i32, z: i32| {
            if is_in(x, z) {
                return [true; 4];
            }
            if self.which == Which::Anno1800 {
                return [false; 4];
            }
            let past = SIDES.map(|[along, up]| is_in(x + along, z + up));
            std::array::from_fn(|own| past[own] && (past[(own + 1) % 4] || past[(own + 3) % 4]))
        };
        let all = (-radius..=radius).flat_map(|x| (-radius..=radius).map(move |z| (x, z)));
        let tiles = all.map(|(x, z)| Tile { middle: middle(x, z), quarters: quarters(x, z) });
        tiles.filter(|own| own.quarters.contains(&true)).collect()
    }
}

/// Whether the middle of a building lies on a line between tiles, along x and along z: its ground
/// (`BuildBlocker`) covers whole tiles, so the line is where its corners are a whole number away.
/// None: it has no ground, or one whose corners are neither whole nor half a tile away.
pub fn is_whole(markers: &Markers) -> Option<[bool; 2]> {
    let corners: Vec<[f64; 2]> = markers.of_kind(BUILDS).flatten().copied().collect();
    let along = |axis: usize| {
        let mut twice = corners.iter().map(|own| own[axis] * 2.0);
        let first = twice.next().filter(|own| own.fract() == 0.0)?;
        twice.all(|own| (own - first) % 2.0 == 0.0).then_some(first % 2.0 == 0.0)
    };
    Some([along(0)?, along(1)?])
}

/// All buildings of a game that have such an area.
#[derive(Clone, Debug)]
pub struct Areas {
    pub all: Vec<Area>,
    rule: Rule,
    by_file: HashMap<String, usize>,
}

/// The regions by their names, each with what it has for every kind of area.
type Regions = HashMap<String, HashMap<String, Trees>>;

fn regions(assets: &mut Assets, lines: &[Vec<i64>], part: &Part) -> Regions {
    let mut found = Regions::new();
    for line in lines {
        if assets.node(line[0]).is_none_or(|own| own.value("template") != "Region") {
            continue;
        }
        let Some(own) = part.of(assets, line) else { continue };
        let region = own.value("regionid").trim().to_owned();
        let mut kinds = HashMap::new();
        for kind in own.child("trees").into_iter().flat_map(|own| &own.children) {
            let guid = kind.value("guid").trim().parse::<i64>().ok().filter(|own| *own != 0);
            if guid.is_none() && kind.child("plantpercent").is_none() {
                continue;
            }
            let trees = guid.map(|own| assets.line(own)).unwrap_or_default();
            let objects = |own: &Node| {
                let list = down(own, &["values", "object", "variations"]);
                let files = list.into_iter().flat_map(|own| &own.children);
                let files = files.map(|own| own.value("filename").trim());
                files.filter(|own| !own.is_empty()).map(|own| resolved("", own)).collect()
            };
            let trees = Trees {
                region: region.clone(),
                guid,
                name: guid.map(|own| name(assets, own)).unwrap_or_default(),
                percent: kind.number("plantpercent"),
                objects: assets.first(&trees, objects),
            };
            kinds.insert(kind.name.clone(), trees);
        }
        found.insert(region.to_lowercase(), kinds);
    }
    found
}

impl Areas {
    /// None at all, for tests of others.
    #[cfg(test)]
    pub(crate) fn empty(which: Which) -> Self {
        let rule = Rule { which, most: 1, least: 1, half: 0.5 };
        Self { all: Vec::new(), rule, by_file: HashMap::new() }
    }

    /// Err: what of the game was not readable.
    pub fn read(game: &Game) -> Result<Self, String> {
        let rule = Rule::read(game).ok_or("how the game lays a work area: not found in the exe")?;
        let from = sources(game.which);
        let text = game.bytes(from.assets)?;
        let fails = |path: &str| format!("{path}: not readable");
        let mut assets = Assets::read(&text, TAGS).ok_or_else(|| fails(from.assets))?;
        let all = defaults(game).ok_or_else(|| fails(from.properties))?;
        let part = |path| Part::new(path, game, &all);
        let (area, building, region) = (part(AREA)?, part("building")?, part(REGION)?);
        assets.with_templates(&area.usual, |_| true);
        let lines = assets.with_tag();
        let regions = regions(&mut assets, &lines, &region);
        let mut found = Self { all: Vec::new(), rule, by_file: HashMap::new() };
        for line in lines {
            if assets.whole(&line, &[AREA], &area.usual).is_none() {
                continue;
            }
            let looks = assets.looks(&line).into_iter().flatten().filter(|own| game.has(own));
            let files: Vec<String> = looks.collect();
            let Some(own) = area.of(&mut assets, &line).filter(|_| !files.is_empty()) else {
                continue; // settings of the game that only have such a part
            };
            let Some(radius) = own.number("influenceradius").filter(|own| *own > 0.0) else {
                continue;
            };
            let kind = own.value("freeareatype").trim().to_owned();
            let is = |name: &str| own.child(name).map(|own| own.text.trim() == "1");
            let needed = match game.which {
                Which::Anno1800 => own.number("neededareapercent").map(Needed::Percent),
                Which::Anno117 => own.number("neededarea").map(Needed::Tiles),
            };
            let of = building.of(&mut assets, &line);
            let of = of.map(|own| own.value("associatedregions").to_lowercase());
            let (of, key) = (of.unwrap_or_default(), kind.to_lowercase());
            let trees = of.split(';').filter_map(|own| regions.get(own.trim())?.get(&key));
            for file in &files {
                found.by_file.entry(file.clone()).or_insert(found.all.len());
            }
            found.all.push(Area {
                guid: line[0],
                name: name(&mut assets, line[0]),
                files,
                radius,
                needed,
                cuts: is("cuttree").unwrap_or(false),
                plants: is("planttree"),
                trees: trees.cloned().collect(),
                kind,
            });
        }
        Ok(found)
    }

    /// The first that shows the file *cfg*, or the file under data/ that this one is a copy of.
    pub fn of(&self, cfg: &str) -> Option<&Area> {
        let cfg = cfg.to_lowercase();
        let from = || self.by_file.get(&format!("data/{}", cfg.strip_prefix("shared/")?));
        self.by_file.get(&cfg).or_else(from).map(|&own| &self.all[own])
    }

    /// The tiles of an *area* around a building whose middle lies as `is_whole` says.
    pub fn tiles(&self, area: &Area, is_whole: [bool; 2]) -> Vec<Tile> {
        self.rule.tiles(area.radius, is_whole)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(which: Which) -> Rule {
        Rule { which, most: 4, least: 1, half: 0.5 }
    }

    fn quarters(tiles: &[Tile]) -> usize {
        tiles.iter().flat_map(|own| own.quarters).filter(|own| *own).count()
    }

    #[test]
    fn a_tile_on_the_rim_counts_in_anno_1800_only() {
        let own = rule(Which::Anno1800);
        // One in the middle and one at each side; a radius of less than 1 is 1.
        assert_eq!(own.tiles(1.9, [false; 2]).len(), 5);
        assert_eq!(own.tiles(0.5, [false; 2]).len(), 5);
        // On a corner: the four around it, and with 2 the eight beside those.
        assert_eq!(own.tiles(1.0, [true; 2]).len(), 4);
        assert_eq!(own.tiles(2.0, [true; 2]).len(), 12);
        // None is larger than the largest.
        assert_eq!(own.tiles(9.0, [false; 2]), own.tiles(4.0, [false; 2]));
        assert!(own.tiles(4.0, [false; 2]).iter().all(|own| own.quarters == [true; 4]));
    }

    #[test]
    fn anno_117_fills_the_steps_of_the_rim_with_quarters() {
        let own = rule(Which::Anno117);
        assert_eq!(own.tiles(1.0, [false; 2]).len(), 1);
        // 3 x 3 whole tiles; past each side three that touch one of them, and none touches two.
        let tiles = own.tiles(2.0, [false; 2]);
        assert_eq!((tiles.len(), quarters(&tiles)), (9, 36));
        // Two at each side of a square of 2 x 2; each corner between them has two quarters.
        let tiles = own.tiles(2.0, [true; 2]);
        assert_eq!((tiles.len(), quarters(&tiles)), (12 + 4, 48 + 8));
        let corner = tiles.iter().find(|own| own.middle == [1.5, 1.5]).unwrap();
        assert_eq!(corner.quarters, [false, false, true, true]);
    }

    #[test]
    fn the_ground_says_where_the_middle_is() {
        let of = |corners: &[[f64; 2]]| {
            let outlines = vec![(BUILDS, corners.to_vec())];
            is_whole(&Markers { outlines, ..Markers::default() })
        };
        assert_eq!(of(&[[-2.0, -1.5], [2.0, 1.5]]), Some([true, false]));
        assert_eq!(of(&[[-2.0, -1.5], [1.5, 1.5]]), None);
        assert_eq!(of(&[[-1.9, 0.0], [2.0, 0.0]]), None);
        assert_eq!(of(&[]), None);
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn both_games_say_which_ground_a_building_works_on() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(std::path::Path::new(folder)).unwrap();
            let clock = std::time::Instant::now();
            let own = Areas::read(&game).unwrap();
            println!("read in {:.2} s: {:?}", clock.elapsed().as_secs_f64(), own.rule);
            let mut unclear = 0;
            for area in &own.all {
                let middle = is_whole(&Markers::read(&area.files[0], &game));
                unclear += usize::from(middle.is_none());
                let tiles = middle.map(|middle| own.tiles(area, middle));
                let count = tiles.as_ref().map(|own| quarters(own) as f64 / 4.0);
                let trees = area.trees.iter().map(|own| {
                    let has = own.objects.iter().filter(|own| game.has(own)).count();
                    (&own.region, own.guid, own.percent, own.objects.len(), has)
                });
                let trees = trees.collect::<Vec<_>>();
                let says = (area.guid, &area.name, area.radius, &area.kind);
                println!("{says:?} {:?} {middle:?} {count:?} {trees:?}", area.needed);
                assert!(own.of(&area.files[0]).is_some());
            }
            println!("{:?}: {} areas, {unclear} without a clear middle", game.which, own.all.len());
            let is_1800 = game.which == Which::Anno1800;
            assert_eq!(own.rule.most, if is_1800 { 30 } else { 20 });
            assert_eq!((own.rule.least, own.rule.half), (1, 0.5));
            let hut = own.all.iter().find(|own| own.guid == if is_1800 { 1010266 } else { 2878 });
            let trees = &hut.unwrap().trees;
            assert_eq!(trees[0].guid, Some(if is_1800 { 100721 } else { 27743 }));
        }
    }
}
