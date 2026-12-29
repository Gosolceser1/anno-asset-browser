//! A building with what was built for it, as the game itself ships that arrangement
//! (`anno_files::layouts`): the fields around a farm, the wings of the Palace, the enclosures of a
//! zoo. It becomes a scene of objects, the building first and unturned in the middle.
use anno_files::game::Game;
use anno_files::layouts::{Layout, Layouts};
use anno_files::modules::Owners;
use anno_files::scene::Stand;

use crate::model::Model;
use crate::plays::Picks;
use crate::shelf::Shelf;

pub struct Farm {
    pub stands: Vec<Stand>,
    /// The file of the game that has this arrangement.
    pub from: String,
    /// What of it is not drawn, and why.
    pub lacks: Vec<String>,
}

impl Farm {
    /// That of the building with the file *cfg*: of all that the game ships the one with the most
    /// modules. None: it has no modules, or the game ships no arrangement of it.
    pub fn of(game: &Game, owners: &Owners, layouts: &Layouts, cfg: &str) -> Option<Self> {
        let all = layouts.of(game, owners, cfg);
        let many = |own: &&Layout| own.placed.len() + own.drawn.len();
        let most = all.iter().map(many).max()?;
        let own = all.into_iter().find(|own| many(own) == most)?;
        Some(Self::made(own, owners, cfg))
    }

    fn made(own: &Layout, owners: &Owners, cfg: &str) -> Self {
        let mut stands = vec![Stand { cfg: cfg.into(), ..Stand::default() }];
        let (mut unshipped, mut heights) = (0, 0);
        for one in &own.placed {
            let Some(file) = own.file(owners, one) else {
                unshipped += 1;
                continue;
            };
            let ([x, y, z], turn) = own.beside(one);
            // Whoever stands on a slope of the island: a scene is flat.
            heights += usize::from(y != 0.0);
            stands.push(Stand {
                cfg: file.into(),
                x: -f64::from(x), // the picture is mirrored (`Stand::place`)
                z: f64::from(z),
                turn: f64::from(turn).to_degrees(),
            });
        }
        let fences = own.drawn.iter().filter(|own| own.is_fence).count();
        let fields = own.drawn.len() - fences;
        let lacks = [
            (unshipped, "modules without a file of their own"),
            (fields, "fields with a drawn border: what the game puts on them is not in the file"),
            (fences, "fences around pastures"),
            (heights, "differences in height: here all stand on the building's level"),
        ];
        let lacks = lacks.into_iter().filter(|own| own.0 > 0);
        let lacks = lacks.map(|(many, what)| format!("{many} {what}")).collect();
        Self { stands, from: own.from.clone(), lacks }
    }
}

/// That building with it, for --fields and for a test.
pub fn opened(shelf: &Shelf, cfg: &str, picks: Picks) -> Result<Model, String> {
    let owners = shelf.modules()?;
    let farm = Farm::of(&shelf.game, owners, &shelf.layouts, cfg);
    let missing = || format!("NOT FOUND: an arrangement that the game ships for {cfg}");
    let farm = farm.ok_or_else(missing)?;
    crate::journal::tells(&format!("{} objects, arranged as in {}", farm.stands.len(), farm.from));
    farm.lacks.iter().for_each(|own| crate::journal::tells(&format!("NOT DRAWN: {own}")));
    shelf.scene(&farm.stands, picks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::layouts::Placed;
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
        let farm = Farm::made(&own, &owners, "farm.cfg");
        let [house, field] = &farm.stands[..] else { panic!("{:?}", farm.stands) };
        assert_eq!((house.cfg.as_str(), house.x, house.z, house.turn), ("farm.cfg", 0.0, 0.0, 0.0));
        assert!((field.x + 3.0).abs() < 1e-5 && field.z.abs() < 1e-5);
        assert!((field.turn - 270.0).abs() < 1e-4);
        // In the game's own space it is at the place that the layout has for it.
        assert!((field.place().position[0] - 3.0).abs() < 1e-5);
        assert_eq!(farm.lacks, ["1 modules without a file of their own"]);
    }
}
