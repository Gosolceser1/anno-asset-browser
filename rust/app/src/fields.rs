//! A building with what was built for it, as the game itself ships that arrangement
//! (`anno_files::layouts`): the fields around a farm, the wings of the Palace, the enclosures of a
//! zoo. It becomes a scene of objects, the building first and unturned in the middle.
use anno_files::game::Game;
use anno_files::layouts::{Drawn, Layout, Layouts, Placed};
use anno_files::modules::Owners;
use anno_files::program::Program;
use anno_files::scene::Stand;

use crate::field_workers::{self, Fields, Triangle};
use crate::model::Model;
use crate::plays::Picks;
use crate::shelf::Shelf;
use fences::{Fences, Grid};
use pieces::{Folder, Piece, Rules};

mod fences;
mod pieces;

/// The limit of a farm that counts its fields.
const MAIN: &str = "main";

pub struct Farm {
    pub stands: Vec<Stand>,
    /// The file of the game that has this arrangement.
    pub from: String,
    /// What of it is not drawn, and why.
    pub lacks: Vec<String>,
    /// The ground that people work on.
    pub fields: Fields,
}

impl Farm {
    /// That of the building with the file *cfg*: of all that the game ships the one with the most
    /// modules. None: it has no modules, or the game ships no arrangement of it.
    pub fn of(game: &Game, owners: &Owners, layouts: &Layouts, cfg: &str) -> Option<Self> {
        let all = layouts.of(game, owners, cfg);
        let many = |own: &&Layout| own.placed.len() + own.drawn.len();
        let most = all.iter().map(many).max()?;
        let own = all.into_iter().find(|own| many(own) == most)?;
        Some(Self::of_drawn(game, owners, own, cfg))
    }

    /// The same of a layout that is handed over: one that the user drew (`desk/plot.rs`).
    pub fn of_drawn(game: &Game, owners: &Owners, own: &Layout, cfg: &str) -> Self {
        let rules =
            own.drawn.first().map(|_| Program::open(&game.exe()).and_then(|exe| Rules::read(&exe)));
        Self::made(own, owners, cfg, rules)
    }

    /// *rules*: how the pieces of a drawn field are laid. None: there is no such field or fence.
    fn made(
        own: &Layout,
        owners: &Owners,
        cfg: &str,
        rules: Option<Result<Rules, String>>,
    ) -> Self {
        let mut stands = vec![Stand { cfg: cfg.into(), ..Stand::default() }];
        let (mut unshipped, mut heights) = (0, 0);
        let mut fields = Fields { owner: own.owner, ..Fields::default() };
        let modules = owners.numbered(own.owner).map_or(&[][..], |own| &own.modules);
        for one in &own.placed {
            let Some(file) = own.file(owners, one) else {
                unshipped += 1;
                continue;
            };
            let ([x, y, z], turn) = own.beside(one);
            // Whoever stands on a slope of the island: a scene is flat.
            heights += usize::from(y != 0.0);
            stands.push(stand(file, [x, z], turn));
            let module = modules.iter().find(|own| own.guid == one.guid);
            if module.is_some_and(|own| own.kind == MAIN) {
                fields.stands.extend(stands.last().cloned());
            }
        }
        let (mut bare, mut directed) = (0, 0);
        for field in own.drawn.iter().filter(|own| !own.is_fence) {
            let module = owners.numbered(own.owner);
            let module =
                module.and_then(|own| own.modules.iter().find(|own| own.guid == field.guid));
            let (Some(module), Some(Ok(rules))) = (module, &rules) else {
                bare += field.covers.chunks(4).filter(|own| own.contains(&true)).count();
                continue;
            };
            let is_slant = field.is_diagonal && module.is_directed;
            directed += usize::from(is_slant && module.diagonal.is_empty());
            let files = if is_slant && !module.diagonal.is_empty() {
                &module.diagonal
            } else {
                &module.files
            };
            let folder = Folder::new(rules, module.is_directed, files);
            let (found, left) = folder.laid(&field.covers, field.size[0], corner(own, field));
            bare += left;
            fields.drawn.push(parts(own, field));
            stands.extend(found.iter().map(|piece| {
                let ([x, _, z], turn) = own.beside(&placed(field, piece));
                stand(&files[piece.file], [x, z], turn)
            }));
        }
        let (mut bald, mut corners, mut open) = (0, 0, 0);
        for (at, one) in own.drawn.iter().enumerate() {
            let files = owners.fences.get(&one.guid);
            let (Some(files), Some(Ok(rules))) = (files, &rules) else {
                bald += usize::from(one.is_fence);
                continue;
            };
            let same = own.drawn.iter().enumerate();
            // The game asks only for the building (0x14b022300, +0x14); that ground and fields are apart is INFERRED.
            let same = same.filter(|(other, own)| *other != at && own.is_fence == one.is_fence);
            let same: Vec<_> = same.map(|(_, one)| grid(own, one)).collect();
            let fences = Fences::new(rules, files);
            corners += fences.others;
            let (found, left) = fences.around(&grid(own, one), &same);
            open += left;
            stands.extend(found.iter().map(|piece| {
                let ([x, _, z], turn) = own.beside(&placed(one, piece));
                stand(&files[piece.file], [x, z], turn)
            }));
        }
        let lacks = [
            (unshipped, "modules without a file of their own"),
            (bare, "tiles of drawn fields that no piece fits on"),
            (
                directed,
                "fields laid slantwise whose pieces for that were NOT FOUND: their rows run straight",
            ),
            (bald, "fences around pastures whose pieces nobody names"),
            (corners, "files of fences that are for corners or have other names"),
            (open, "stretches of a fence that no piece is short enough for"),
            (heights, "differences in height: here all stand on the building's level"),
        ];
        let lacks = lacks.into_iter().filter(|own| own.0 > 0);
        let mut lacks: Vec<_> = lacks.map(|(many, what)| format!("{many} {what}")).collect();
        lacks.extend(rules.and_then(Result::err));
        Self { stands, from: own.from.clone(), lacks, fields }
    }
}

fn stand(cfg: &str, [x, z]: [f32; 2], turn: f32) -> Stand {
    Stand {
        cfg: cfg.into(),
        x: -f64::from(x), // the picture is mirrored (`Stand::place`)
        z: f64::from(z),
        turn: f64::from(turn).to_degrees(),
        farm: 0,
    }
}

/// The parts that the *field* covers (`fences` says how they lie), as the building sees them.
fn parts(own: &Layout, field: &Drawn) -> Vec<Triangle> {
    let covered = field.covers.iter().enumerate().filter(|own| *own.1);
    let parts = covered.map(|(at, _)| {
        let (row, tile, part) = (at / field.size[0], at % field.size[0] / 4, at % 4);
        let [x, z] = [field.corner[0] + tile as f32, field.corner[1] + row as f32];
        let [one, other] = [[1, 2], [2, 3], [3, 0], [0, 1]][part];
        let corner = |at: usize| [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]][at];
        [corner(one), corner(other), [0.5, 0.5]].map(|[right, down]| {
            let [x, _, z] = own.seen([x + right, 0.0, z + down]);
            [f64::from(x), f64::from(z)]
        })
    });
    parts.collect()
}

/// The tile of the island that the grid of the *field* begins with.
fn corner(own: &Layout, field: &Drawn) -> [i32; 2] {
    [own.stands[0] + field.corner[0], own.stands[2] + field.corner[1]].map(|own| own.round() as i32)
}

fn grid<'a>(own: &Layout, field: &'a Drawn) -> Grid<'a> {
    Grid { covers: &field.covers, wide: field.size[0], corner: corner(own, field) }
}

/// A piece of the *field* as a module that somebody put there.
fn placed(field: &Drawn, piece: &Piece) -> Placed {
    let ([x, z], [right, down]) = (field.corner, piece.place);
    let turn = f32::from(piece.eighths) * std::f32::consts::FRAC_PI_4;
    Placed { guid: field.guid, place: [x + right, 0.0, z + down], turn, ..Placed::default() }
}

/// A ground laid from the pieces *files* over the parts that *covers* names (`Field`), *wide* tiles in a row, with its
/// middle in the middle. Also how many tiles stay without a piece. The rule is that of a farm's field
/// (0x142637630 has one caller, which goes through quays, patterns and fields alike: `assets-and-packages.md`).
pub fn ground(
    game: &Game,
    files: &[String],
    is_directed: bool,
    covers: &[bool],
    wide: usize,
) -> Result<(Vec<Stand>, usize), String> {
    let rules = Program::open(&game.exe()).and_then(|exe| Rules::read(&exe))?;
    let (found, bare) = Folder::new(&rules, is_directed, files).laid(covers, wide, [0, 0]);
    let tiles = wide / 4;
    let middle = [tiles, covers.len() / wide].map(|own| own as f32 / 2.0);
    let one = |piece: &Piece| {
        let turn = f32::from(piece.eighths) * std::f32::consts::FRAC_PI_4;
        stand(&files[piece.file], [0, 1].map(|at| piece.place[at] - middle[at]), turn)
    };
    Ok((found.iter().map(one).collect(), bare))
}

/// That building with it, for --fields and for a test.
pub fn opened(shelf: &Shelf, cfg: &str, picks: Picks) -> Result<Model, String> {
    let owners = shelf.modules()?;
    let farm = Farm::of(&shelf.game, owners, &shelf.layouts, cfg);
    let missing = || format!("NOT FOUND: an arrangement that the game ships for {cfg}");
    let farm = farm.ok_or_else(missing)?;
    crate::journal::tells(&format!("{} objects, arranged as in {}", farm.stands.len(), farm.from));
    farm.lacks.iter().for_each(|own| crate::journal::tells(&format!("NOT DRAWN: {own}")));
    let (workers, said) = match shelf.field_hands() {
        Ok(hands) => field_workers::of(&shelf.game, hands, &farm.fields, cfg),
        Err(why) => (Vec::new(), vec![format!("NOT DRAWN: who works on the fields: {why}")]),
    };
    said.iter().for_each(|own| crate::journal::tells(own));
    shelf.scene_with(&farm.stands, &workers, picks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::modules::{Module, Owner};

    /// How long one waits for a building with its modules and one with its ground, the first time and again.
    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn what_belongs_to_a_building_is_read_once() {
        let shelf = |game: &str| Shelf::read(std::env::var(game).unwrap().as_ref()).unwrap();
        let farm = "data/graphics/buildings/production/agriculture_04/agriculture_04.cfg";
        let yard = "data/graphics/buildings/production/agriculture_05/agriculture_05.cfg";
        let wool = "data/base/graphics/celtic/buildings/production/marsh/aurochs/marsh_aurochs.cfg";
        let wood =
            "data/base/graphics/roman_celtic/buildings/production/forest/wood/forest_wood.cfg";
        for (game, with, ground) in [("ANNO_1800", farm, yard), ("ANNO_117", wool, wood)] {
            let shelf = shelf(game);
            for time in 1..4 {
                for (what, opens) in
                    [(with, opened as fn(&_, &_, _) -> _), (ground, crate::areas::opened)]
                {
                    let clock = std::time::Instant::now();
                    let own = opens(&shelf, what, Picks::default());
                    println!("{game} {time}: {:.2} s, {what}", clock.elapsed().as_secs_f64());
                    assert!(own.is_ok(), "{what}: {:?}", own.err());
                }
            }
        }
    }

    /// All farms with drawn fields that Anno 117 ships.
    #[test]
    #[ignore = "needs the installed game: ANNO_117"]
    fn every_tile_of_the_drawn_fields_has_a_piece() {
        let shelf = Shelf::read(std::env::var("ANNO_117").unwrap().as_ref()).unwrap();
        let owners = shelf.modules().unwrap();
        for cfg in owners.all.iter().filter_map(|own| own.files.first()) {
            let own = Farm::of(&shelf.game, owners, &shelf.layouts, cfg);
            if let Some(own) = own {
                println!("{cfg}: {} objects, {:?}", own.stands.len(), own.lacks);
                assert!(!own.lacks.iter().any(|own| own.contains("no piece")), "{cfg}");
            }
            // The same with all of its rows laid slantwise.
            for own in shelf.layouts.of(&shelf.game, owners, cfg).into_iter().take(1) {
                let mut own = own.clone();
                own.drawn.iter_mut().for_each(|own| own.is_diagonal = true);
                let rules = Program::open(&shelf.game.exe()).and_then(|exe| Rules::read(&exe));
                let slant = Farm::made(&own, owners, cfg, Some(rules));
                assert!(
                    !slant
                        .lacks
                        .iter()
                        .any(|own| own.contains("no piece") || own.contains("slantwise")),
                    "{cfg}"
                );
            }
        }
        let modules: Vec<_> = owners
            .all
            .iter()
            .flat_map(|own| &own.modules)
            .filter(|own| own.folder.is_some())
            .collect();
        let none = modules.iter().filter(|own| own.files.is_empty()).count();
        let slant: Vec<_> =
            modules.iter().filter(|own| own.is_directed).map(|own| own.diagonal.len()).collect();
        println!(
            "{} drawn modules, {none} without a piece; pieces of those with a direction: {slant:?}",
            modules.len()
        );
        println!(
            "{} fences, {} without a piece",
            owners.fences.len(),
            owners.fences.values().filter(|own| own.is_empty()).count()
        );
        assert!(!slant.contains(&0));
    }

    #[test]
    #[ignore = "needs the installed game: ANNO_1800"]
    fn anno_1800_has_no_drawn_fields() {
        let shelf = Shelf::read(std::env::var("ANNO_1800").unwrap().as_ref()).unwrap();
        let owners = shelf.modules().unwrap();
        assert!(owners.fences.is_empty());
        assert!(
            owners
                .all
                .iter()
                .flat_map(|own| &own.modules)
                .all(|own| !own.is_directed && own.diagonal.is_empty())
        );
    }

    #[test]
    fn a_field_stands_where_the_farm_sees_it() {
        let looks = vec!["field.cfg".to_owned()];
        let module = Module { guid: 7, looks: looks.clone(), files: looks, ..Module::default() };
        let mut owners = Owners::default();
        owners.all.push(Owner { guid: 1, modules: vec![module], ..Owner::default() });
        let field = |guid, place| Placed { guid, place, ..Placed::default() };
        let quarter = std::f32::consts::FRAC_PI_2;
        let own = Layout {
            owner: 1,
            turn: quarter,
            placed: vec![field(7, [0.0, 0.0, 3.0]), field(8, [1.0, 2.0, 0.0])],
            ..Layout::default()
        };
        let farm = Farm::made(&own, &owners, "farm.cfg", None);
        let [house, field] = &farm.stands[..] else { panic!("{:?}", farm.stands) };
        assert_eq!((house.cfg.as_str(), house.x, house.z, house.turn), ("farm.cfg", 0.0, 0.0, 0.0));
        assert!((field.x + 3.0).abs() < 1e-5 && field.z.abs() < 1e-5);
        assert!((field.turn - 270.0).abs() < 1e-4);
        // In the game's own space it is at the place that the layout has for it.
        assert!((field.place().position[0] - 3.0).abs() < 1e-5);
        assert_eq!(farm.lacks, ["1 modules without a file of their own"]);
    }
}
