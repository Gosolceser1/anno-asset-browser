//! The ground that a building or a module takes on the grid of the game, and what its asset says of
//! where it may stand. Both games, each by its own files; nothing here is read in an exe.
//!
//! The shape is `BuildBlocker` of the .ifo beside the .cfg (`markers`): one or more outlines around
//! the middle of the piece, a tile being 1 x 1. A tile is taken when its middle lies inside. The
//! middle of a piece lies on a line between tiles or on the middle of one, for x and z apart
//! (`work_area::is_whole`), and so its tiles are told by their middles, from that of the piece.
//!
//! Turned by `Direction` d, a point (x, z) comes to (x cos d - z sin d, x sin d + z cos d): so
//! `layouts` has it for both games. That it holds for the tiles too is tested with every farm that
//! the games ship: the pieces fall on one grid, and none stands on another; and with all lopsided
//! buildings of the maps: turned the other way round, many more stand on each other.
//!
//! What it may stand on (`Building`): in Anno 1800 one of the names of `TerrainType`, in Anno 117
//! one or more in `TerrainType2`, and there also `CanBeBuildOnAreasWithState`. They are given as
//! they stand there. The spot that some need is in `whole_building`, how far a module may be from
//! its building in `modules` (`Owner::radius`).
//!
//! `BuildModePlacement` of Anno 117 names three grids: `AllowXZ`, `AllowAQ00`, `AllowAQ10`. NOT
//! KNOWN: which of the last two is which. What the cities of the game show (INFERRED, nothing here
//! uses it; the test looks): a farm that stands an eighth of a turn to the map has its modules on
//! lines half the root of 2 apart, and a piece n tiles wide takes the nearest whole number of such
//! steps, so 3 for 2 tiles, 4 for 3, 6 for 4. `Ground` is that of the straight grid alone.
use std::collections::HashMap;

use crate::catalogue::sources;
use crate::cfg::Node;
use crate::game::{Game, Which};
use crate::inherited::{Assets, defaults};
use crate::markers::{BUILDS, Markers};
use crate::modules::Part;
use crate::whole_building::{Spots, Stand};
use crate::work_area::is_whole;

const TAGS: &[u8] = b"<Building>\n<Building />\n<Blocking>\n<Blocking />";

/// The tiles of a piece that is not turned.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ground {
    /// The middle of each, x and z, from the middle of the piece.
    pub tiles: Vec<[f64; 2]>,
    /// Whether the middle of the piece lies on a line between tiles, along x and along z.
    pub is_on_line: [bool; 2],
    /// The outlines run along the lines of the tiles, so that these are all of the ground.
    pub is_exact: bool,
    pub outlines: Vec<Vec<[f64; 2]>>,
}

/// Whether the *place* lies in the *outline*.
fn is_in(outline: &[[f64; 2]], [x, z]: [f64; 2]) -> bool {
    let ends = outline.iter().zip(outline.iter().cycle().skip(1));
    let past = ends.filter(|&(&[ax, az], &[bx, bz])| {
        (az > z) != (bz > z) && x < ax + (z - az) / (bz - az) * (bx - ax)
    });
    past.count() % 2 == 1
}

fn area(outline: &[[f64; 2]]) -> f64 {
    let ends = outline.iter().zip(outline.iter().cycle().skip(1));
    ends.map(|([ax, az], [bx, bz])| ax * bz - bx * az).sum::<f64>().abs() / 2.0
}

impl Ground {
    /// None: the .ifo beside the *cfg* names no ground, or one that lies on no grid.
    pub fn read(cfg: &str, game: &Game) -> Option<Self> {
        Self::of(&Markers::read(cfg, game))
    }

    pub fn of(markers: &Markers) -> Option<Self> {
        let is_on_line = is_whole(markers)?;
        let outlines: Vec<Vec<[f64; 2]>> =
            markers.of_kind(BUILDS).filter(|own| area(own) > 0.0).cloned().collect();
        let (mut tiles, mut is_exact) = (Vec::<[f64; 2]>::new(), true);
        for own in &outlines {
            let ends = |axis: usize| {
                let all = own.iter().map(|own| own[axis]);
                let least = all.clone().fold(f64::INFINITY, f64::min);
                let first = if is_on_line[axis] { 0.5 } else { 0.0 };
                let most = all.fold(f64::NEG_INFINITY, f64::max);
                let from = (least - first).ceil() as i64;
                (from..).map(move |own| own as f64 + first).take_while(move |own| *own < most)
            };
            let all = ends(0).flat_map(|x| ends(1).map(move |z| [x, z]));
            let its: Vec<[f64; 2]> = all.filter(|place| is_in(own, *place)).collect();
            let straight = own.iter().zip(own.iter().cycle().skip(1));
            is_exact &= straight.into_iter().all(|(a, b)| a[0] == b[0] || a[1] == b[1])
                && its.len() as f64 == area(own);
            tiles.extend(its.into_iter().filter(|own| !tiles.contains(own)).collect::<Vec<_>>());
        }
        (!tiles.is_empty()).then_some(Self { tiles, is_on_line, is_exact, outlines })
    }

    /// The same after so many quarters of `Direction`.
    pub fn turned(&self, quarters: i32) -> Self {
        let turn = |[x, z]: [f64; 2]| match quarters.rem_euclid(4) {
            0 => [x, z],
            1 => [-z, x],
            2 => [-x, -z],
            _ => [z, -x],
        };
        let [x, z] = self.is_on_line;
        Self {
            tiles: self.tiles.iter().map(|own| turn(*own)).collect(),
            is_on_line: if quarters % 2 == 0 { [x, z] } else { [z, x] },
            is_exact: self.is_exact,
            outlines: self
                .outlines
                .iter()
                .map(|own| own.iter().map(|own| turn(*own)).collect())
                .collect(),
        }
    }
}

/// What an asset says of where it may stand.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rule {
    /// The kinds of ground, one of which it needs: `Terrain`, `Coast`, ... in Anno 1800,
    /// `NormalLand`, `Marsh`, ... in Anno 117.
    pub grounds: Vec<String>,
    /// Anno 117: whose the land has to be, `FullyClaimed` and the like.
    pub states: Vec<String>,
    /// Another building may not stand where it does (`BlocksBuilding`).
    pub blocks: bool,
    /// `PlazaSize`: above 0 many of it are laid in one go, as the fields of a farm. What the number
    /// itself means is not looked up.
    pub plaza: u32,
    /// Anno 117: whether it may stand on the grids `AllowXZ`, `AllowAQ00`, `AllowAQ10`.
    pub grids: Option<[bool; 3]>,
    /// Its modules may stand elsewhere in the same harbour (`AllowModulesInSameHarbor`).
    pub same_harbour: bool,
}

/// A building or a module as it is laid.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Piece<'a> {
    pub guid: i64,
    /// What each of its looks takes. None: its .ifo names no ground, as for the pieces that Anno
    /// 117 puts into a field with a drawn border (`Module::folder`).
    pub looks: Vec<(&'a str, Option<Ground>)>,
    /// None: its asset is no building.
    pub rule: Option<&'a Rule>,
    /// The spot that it needs.
    pub stands_on: Option<&'a Stand>,
}

/// The rules of all assets that are buildings, by their numbers.
#[derive(Clone, Debug, Default)]
pub struct Rules {
    pub all: HashMap<i64, Rule>,
}

fn names(own: Option<&Node>, tag: &str) -> Vec<String> {
    let all = own.map_or("", |own| own.value(tag)).split(';').map(str::trim);
    all.filter(|own| !own.is_empty()).map(String::from).collect()
}

fn is_said(own: Option<&Node>, tag: &str) -> bool {
    own.is_some_and(|own| own.value(tag).trim() == "1")
}

impl Rules {
    /// Err: what of the game was not readable.
    pub fn read(game: &Game) -> Result<Self, String> {
        let from = sources(game.which);
        let text = game.bytes(from.assets)?;
        let fails = |path: &str| format!("{path}: not readable");
        let mut assets = Assets::read(&text, TAGS).ok_or_else(|| fails(from.assets))?;
        let all = defaults(game).ok_or_else(|| fails(from.properties))?;
        let part = |path| Part::new(path, game, &all);
        let (building, blocking) = (part("building")?, part("blocking")?);
        let (module, owner) = (part("buildingmodule")?, part("moduleowner")?);
        assets.with_templates(&building.usual, |_| true);
        let mut found = Self::default();
        for line in assets.with_tag() {
            // Only `usual` says whether it is one: the defaults are there for all.
            if assets.whole(&line, &["building"], &building.usual).is_none() {
                continue;
            }
            let own = building.of(&mut assets, &line);
            let own = own.as_ref();
            let its = blocking.of(&mut assets, &line);
            let plaza = module.of(&mut assets, &line);
            let plaza = plaza.and_then(|own| own.value("plazasize").trim().parse().ok());
            let ground = match game.which {
                Which::Anno1800 => "terraintype",
                Which::Anno117 => "terraintype2",
            };
            let grids = own.and_then(|own| own.child("buildmodeplacement"));
            let grids = grids.filter(|_| game.which == Which::Anno117);
            let rule = Rule {
                grounds: names(own, ground),
                states: names(own, "canbebuildonareaswithstate"),
                blocks: is_said(its.as_ref(), "blocksbuilding"),
                plaza: plaza.unwrap_or(0),
                grids: grids.map(|own| {
                    ["allowxz", "allowaq00", "allowaq10"].map(|tag| is_said(Some(own), tag))
                }),
                same_harbour: is_said(
                    owner.of(&mut assets, &line).as_ref(),
                    "allowmodulesinsameharbor",
                ),
            };
            found.all.insert(line[0], rule);
        }
        Ok(found)
    }

    pub fn of(&self, guid: i64) -> Option<&Rule> {
        self.all.get(&guid)
    }

    /// All of it for the asset *guid* with those *files*: an `Owner` or one of its modules. Reads
    /// the .ifo of each file.
    pub fn piece<'a>(
        &'a self,
        guid: i64,
        files: &'a [String],
        spots: &'a Spots,
        game: &Game,
    ) -> Piece<'a> {
        let looks = files.iter().map(|own| (own.as_str(), Ground::read(own, game))).collect();
        Piece { guid, looks, rule: self.of(guid), stands_on: spots.stands.get(&guid) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layouts::{Layout, cities, islands, stamps};
    use crate::modules::Owners;
    use std::collections::HashSet;
    use std::path::Path;
    use std::time::Instant;

    fn ground(outlines: &[&[[f64; 2]]]) -> Option<Ground> {
        let outlines = outlines.iter().map(|own| (BUILDS, own.to_vec())).collect();
        Ground::of(&Markers { outlines, ..Markers::default() })
    }

    #[test]
    fn tiles_are_those_whose_middle_is_inside() {
        // Two along x, one along z.
        let own = ground(&[&[[-1.0, -0.5], [1.0, -0.5], [1.0, 0.5], [-1.0, 0.5]]]).unwrap();
        assert_eq!(own.tiles, [[-0.5, 0.0], [0.5, 0.0]]);
        assert_eq!((own.is_on_line, own.is_exact), ([true, false], true));
        // An angle, and a second outline that covers a part of the first.
        let angle: &[[f64; 2]] =
            &[[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [1.0, 1.0], [1.0, 2.0], [0.0, 2.0]];
        let own = ground(&[angle, &[[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]]]).unwrap();
        assert_eq!((own.tiles.len(), own.is_exact), (4, true));
        let slanted = ground(&[&[[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]]]).unwrap();
        assert!(!slanted.is_exact);
        assert_eq!((ground(&[]), ground(&[&[[0.0, 0.0], [0.3, 0.0], [0.3, 1.0]]])), (None, None));
    }

    #[test]
    fn four_quarters_lead_back() {
        let own = ground(&[&[[0.0, -0.5], [3.0, -0.5], [3.0, 0.5], [0.0, 0.5]]]).unwrap();
        let once = own.turned(1);
        assert_eq!(once.tiles, [[0.0, 0.5], [0.0, 1.5], [0.0, 2.5]]);
        assert_eq!((once.is_on_line, own.turned(-3)), ([false, true], once.clone()));
        assert_eq!(once.turned(3).tiles, own.tiles);
    }

    /// How the pieces of the farms lie, seen from their buildings.
    #[derive(Debug, Default)]
    struct Told {
        fits: usize,
        off_grid: usize,
        overlaps: usize,
        /// In the same place as one before it: the file of the game has it twice.
        double: usize,
        slanted: usize,
        unread: usize,
    }

    /// Whether *at* is a whole number of *steps*, a hundredth more or less.
    fn is_step(at: f64, steps: f64) -> bool {
        (at / steps - (at / steps).round()).abs() < 0.02
    }

    fn is_quarter(turn: f32) -> bool {
        is_step(f64::from(turn), std::f64::consts::FRAC_PI_2)
    }

    fn tell(all: &[Layout], owners: &Owners, game: &Game) -> Told {
        let mut told = Told::default();
        let mut grounds: HashMap<String, Option<Ground>> = HashMap::new();
        let mut of = |cfg: &str| {
            grounds.entry(cfg.into()).or_insert_with(|| Ground::read(cfg, game)).clone()
        };
        for layout in all {
            let owner = owners.numbered(layout.owner).unwrap();
            let Some(own) = owner.files.first().and_then(|own| of(own)) else {
                told.unread += layout.placed.len();
                continue;
            };
            let first = own.tiles[0];
            let mut taken = own.tiles;
            for (at, one) in layout.placed.iter().enumerate() {
                let ([x, _, z], turn) = layout.beside(one);
                if layout.placed[..at].iter().any(|own| own.place == one.place) {
                    told.double += 1;
                    continue;
                }
                if !is_quarter(turn) {
                    told.slanted += 1;
                    continue;
                }
                let Some(its) = layout.file(owners, one).and_then(|own| of(own)) else {
                    told.unread += 1;
                    continue;
                };
                let quarters = (turn / std::f32::consts::FRAC_PI_2).round() as i32;
                let mut its = its.turned(quarters).tiles;
                for own in &mut its {
                    *own = [own[0] + f64::from(x), own[1] + f64::from(z)];
                }
                let is_on = |axis: usize| is_step(its[0][axis] - first[axis], 1.0);
                let is_over = its.iter().any(|[x, z]| {
                    taken.iter().any(|[a, b]| (x - a).abs() < 0.98 && (z - b).abs() < 0.98)
                });
                told.off_grid += usize::from(!(is_on(0) && is_on(1)));
                told.overlaps += usize::from(is_over);
                told.fits += usize::from(!is_over && is_on(0) && is_on(1));
                taken.extend(its);
            }
        }
        told
    }

    /// The steps that a piece takes of a slanted grid, by how many tiles it is wide.
    fn slanted_steps(own: &Ground) -> [f64; 2] {
        [0, 1].map(|axis| {
            let all = || own.outlines.iter().flatten().map(|own| own[axis]);
            let wide = all().fold(f64::MIN, f64::max) - all().fold(f64::MAX, f64::min);
            (wide * 2.0_f64.sqrt()).round()
        })
    }

    /// On the lines of the slanted grid, off them, and on another piece.
    fn tell_slanted(all: &[Layout], owners: &Owners, game: &Game) -> [usize; 3] {
        let mut told = [0; 3];
        for layout in all {
            let owner = owners.numbered(layout.owner).unwrap();
            let own = slanted_steps(&Ground::read(&owner.files[0], game).unwrap());
            let mut taken = vec![([0.0; 2], own)];
            for one in &layout.placed {
                let ([x, _, z], turn) = layout.beside(one);
                if !is_quarter(turn) {
                    continue;
                }
                let its = Ground::read(layout.file(owners, one).unwrap(), game).unwrap();
                let quarters = (turn / std::f32::consts::FRAC_PI_2).round() as i32;
                let steps = slanted_steps(&its.turned(quarters));
                let at = [x, z].map(|own| f64::from(own) * 2.0_f64.sqrt());
                // From the first line of the one to the first line of the other.
                let is_on = |axis: usize| is_step(at[axis] - (steps[axis] - own[axis]) / 2.0, 1.0);
                told[usize::from(!(is_on(0) && is_on(1)))] += 1;
                let is_over = taken.iter().any(|(place, other)| {
                    let near = |axis: usize| {
                        (at[axis] - place[axis]).abs() + 0.05 < (steps[axis] + other[axis]) / 2.0
                    };
                    near(0) && near(1)
                });
                told[2] += usize::from(is_over);
                taken.push((at, steps));
            }
        }
        told
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn the_farms_of_the_games_stand_on_one_grid() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(Path::new(folder)).unwrap();
            let owners = Owners::read(&game).unwrap();
            let all = [stamps, cities, islands].map(|read| read(&game, &owners)).concat();
            let (straight, slanted): (Vec<_>, Vec<_>) =
                all.into_iter().partition(|own| is_quarter(own.turn));
            let told = tell(&straight, &owners, &game);
            println!("GRID {:?} straight: {} farms, {told:?}", game.which, straight.len());
            assert_eq!((told.off_grid, told.overlaps, told.unread), (0, 0, 0));
            let told = tell_slanted(&slanted, &owners, &game);
            println!(
                "GRID {:?} slanted: {} farms, on its lines, off them, on another: {told:?}",
                game.which,
                slanted.len()
            );
        }
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn buildings_and_modules_say_their_ground() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(Path::new(folder)).unwrap();
            let clock = Instant::now();
            let rules = Rules::read(&game).unwrap();
            println!("RULES {:?}: {} in {:.2?}", game.which, rules.all.len(), clock.elapsed());
            let mut many: HashMap<String, usize> = HashMap::new();
            for own in rules.all.values() {
                *many.entry(format!("on {}", own.grounds.join(";"))).or_default() += 1;
                *many.entry(format!("state {}", own.states.join(";"))).or_default() += 1;
                *many.entry(format!("grids {:?}", own.grids)).or_default() += 1;
                *many.entry(format!("plaza {}", own.plaza)).or_default() += 1;
                *many.entry(format!("blocks {}", own.blocks)).or_default() += 1;
                assert!(!own.grounds.is_empty());
            }
            let mut many: Vec<_> = many.into_iter().collect();
            many.sort_unstable();
            many.iter().for_each(|(what, many)| println!("  {many} {what}"));
            let owners = Owners::read(&game).unwrap();
            let modules = || owners.all.iter().flat_map(|own| &own.modules);
            let files = owners.all.iter().flat_map(|own| &own.files);
            for (what, all) in [
                ("owners", files.collect::<HashSet<_>>()),
                (
                    "modules",
                    modules()
                        .filter(|own| own.folder.is_none())
                        .flat_map(|own| &own.files)
                        .collect(),
                ),
                (
                    "pieces of drawn fields",
                    modules()
                        .filter(|own| own.folder.is_some())
                        .flat_map(|own| &own.files)
                        .collect(),
                ),
            ] {
                let read: Vec<_> = all.iter().map(|own| (own, Ground::read(own, &game))).collect();
                let none = read.iter().filter(|own| own.1.is_none());
                let rough =
                    read.iter().filter(|own| own.1.as_ref().is_some_and(|own| !own.is_exact));
                println!("GROUND {what}: {} files", read.len());
                if what.starts_with("pieces") {
                    println!("  none: {}", none.count());
                } else {
                    none.for_each(|own| println!("  none: {}", own.0));
                }
                println!("  not along the lines: {}", rough.count());
            }
            let spots = Spots::read(&game).unwrap();
            let clock = Instant::now();
            let (mut pieces, mut differ, mut on_spot) = (0, Vec::new(), 0);
            for (guid, files, name) in
                owners.all.iter().map(|own| (own.guid, &own.files, &own.name)).chain(
                    modules()
                        .filter(|own| own.folder.is_none())
                        .map(|own| (own.guid, &own.files, &own.name)),
                )
            {
                let own = rules.piece(guid, files, &spots, &game);
                pieces += 1;
                on_spot += usize::from(own.stands_on.is_some());
                if own.looks.windows(2).any(|two| {
                    let tiles = |own: &Option<Ground>| own.as_ref().map(|own| own.tiles.len());
                    tiles(&two[0].1) != tiles(&two[1].1)
                }) {
                    differ.push(name);
                }
            }
            println!("PIECES {pieces} in {:.2?}, {on_spot} need a spot", clock.elapsed());
            println!("  looks of different size: {differ:?}");
            let unknown = modules().filter(|own| rules.of(own.guid).is_none());
            unknown.for_each(|own| println!("  no rule: {} {}", own.guid, own.name));
        }
    }
}
