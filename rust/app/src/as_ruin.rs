//! An object as the ruin that is left of it ("As a ruin" in the player bar), as each game does it
//! when the health is gone.
//!
//! - Anno 1800, `CPropertyAttackable::DeactivateToRuinState` 0x140cf0090: raises one more bit
//!   (`Placed::ruin`) and bit 2 of `+0x3c`, with which 0x140d56aab takes the people away.
//! - Anno 117, `RuinStateHelper::EnterRuinState` 0x1437b09a0: shows the file that the asset
//!   names, without the people: 0x143724ed6 to 0x143724eee, by `HasRuinState`.
//!
//! In Anno 1800 the building falls down then: a MODEL without IgnoreRuinState and the props of a
//! PROPCONTAINER are gone, and the decals darker (`anno_files::parts`; 0x141caaf31, 0x141cbd122 and
//! 0x141c9d794, read 2026-12-28).
//!
//! Then the smoke rises, 0x140cf46fd to 0x140cf4a30 and 0x1437b1ec4 to 0x1437b21fa: along the
//! axes of the world, turned about the upright one. All read 2026-12-27.
//! NOT DONE: in Anno 1800 smoke looks up to 25 times for land, or water for what stands there
//! (0x140cf4790 to 0x140cf4838): there is no island around an object here.
use std::f64::consts::TAU;

use anno_files::catalogue::Catalogue;
use anno_files::cfg::Place;
use anno_files::game::{Game, Which};
use anno_files::markers::{Marker, Markers};
use anno_files::mounts::Mount;
use anno_files::program::Program;
use anno_files::ruins::Ruin;

use crate::plays::Picks;

/// What `SequenceIDs` of Anno 1800 calls the sequence of number 0 in its table, `+0xea0` of the
/// settings.
const DEFAULT: &str = "default";
/// Takes the number below which a volume is none and two numbers are the same, and compares with
/// it. Read again 2026-12-29 in both games.
fn nothing(which: Which) -> (u64, &'static str) {
    match which {
        Which::Anno1800 => {
            (0x1_40CA_A9D8, "f3 0f 10 1d ?? ?? ?? ?? 0f 2f d8 76 ?? 41 0f 10 87 58 03 00 00")
        }
        Which::Anno117 => {
            (0x1_4339_7315, "c5 fa 10 25 ?? ?? ?? ?? c5 f8 2f e0 76 ?? c4 c1 7c 10 85 b8 0b 00 00")
        }
    }
}

/// None: NOT FOUND in the program.
fn least(game: &Game) -> Option<f64> {
    let program = Program::open(&game.exe()).ok()?;
    let (at, pattern) = nothing(game.which);
    let (at, code) = program.located(at, pattern)?;
    let way = i32::from_le_bytes(code.get(4..8)?.try_into().ok()?);
    let own = program.exactly((at + 8).checked_add_signed(way.into())?)?;
    Some(f32::from_le_bytes(own).into())
}

/// What the game shows of a ruin.
#[derive(Debug, PartialEq)]
pub struct AsRuin {
    /// What stands there: in Anno 117 a file of its own.
    pub file: String,
    /// The bits that are raised with those of an intact building.
    pub raised: u32,
    pub smokes: Vec<Mount>,
}

impl AsRuin {
    /// Its smoke, and what *others* the game puts on the object. NOT FOUND: whether Anno 1800
    /// takes the guns of a ruin away; they stay (31 objects). Anno 117 shows another file, with
    /// none of the places that they have: so all 4 whose building has guns or archers.
    pub fn mounts(&self, others: &[Mount], game: &Game) -> Vec<Mount> {
        let stay = if game.which == Which::Anno1800 { others } else { &[] };
        stay.iter().chain(&self.smokes).cloned().collect()
    }
}

/// The sequence that Anno 1800 lets a ruin play, once more with each smoke: 0x140cf4740 and
/// 0x140cf4a92. Anno 117 starts one too (0x1437b222a), once for each smoke: action 0, info 0,
/// variant 1 (0x146c657b4), which 0x1547fdb80 (protected part, read 2026-12-31) makes the number 0.
/// None of the 17 files that its assets name for a ruin has a sequence 0, so nothing is started.
pub fn starts(picks: Picks, game: &Game, catalogue: &Catalogue) -> Option<i64> {
    if picks.is_ruin { started(game.which, &catalogue.sequences) } else { None }
}

fn started(which: Which, sequences: &[(String, i64)]) -> Option<i64> {
    match which {
        Which::Anno1800 => sequences.iter().find(|own| own.0 == DEFAULT).map(|own| own.1),
        Which::Anno117 => None,
    }
}

/// None: the user did not pick it, or the *file* has no ruin.
pub fn of(file: &str, picks: Picks, game: &Game, roll: &dyn Fn() -> u32) -> Option<AsRuin> {
    if !picks.is_ruin {
        return None;
    }
    let tells = |why: &str| {
        crate::journal::tells(&format!("NOT FOUND: {file} as a ruin: {why}: it is shown whole"));
    };
    let ruins = game.ruins().map_err(tells).ok()?;
    let Some(ruin) = ruins.get(&file.to_lowercase()) else {
        tells("no asset says what is left of it");
        return None;
    };
    let (own, raised) = match game.which {
        Which::Anno1800 => (file.to_owned(), game.placed().map_err(tells).ok()?.ruin),
        Which::Anno117 => {
            let Some(own) = ruin.mesh.clone() else {
                tells("its asset names no file for it");
                return None;
            };
            (own, 0)
        }
    };
    Some(AsRuin { file: own, raised, smokes: smokes(file, game, roll) })
}

/// The smoke that rises from what is left of the *file*, by the dice of *roll*; none where the
/// game has none.
pub fn smokes(file: &str, game: &Game, roll: &dyn Fn() -> u32) -> Vec<Mount> {
    let ruin = game.ruins().ok().and_then(|all| all.get(&file.to_lowercase()));
    let Some(ruin) = ruin.filter(|own| !own.smokes.is_empty()) else { return Vec::new() };
    let Some(least) = least(game) else {
        crate::journal::tells("NOT FOUND: when a box counts as none: no ruin has smoke");
        return Vec::new();
    };
    let Some(size) = size(&Markers::read(file, game).boxes, least) else {
        crate::journal::tells(&format!("NOT FOUND: how large {file} is: its ruin has no smoke"));
        return Vec::new();
    };
    rising(ruin, size, roll)
}

/// From the middle to the sides, in X and Z: the MeshBoundingBox of the .ifo, and the BoundingBox
/// where that is none or was left as it is made. 0x140caa9e3 to 0x140caab0c of Anno 1800,
/// 0x143397321 to 0x143397424 of Anno 117.
/// *least*: see `nothing`.
fn size(boxes: &[Marker], least: f64) -> Option<[f64; 2]> {
    let of = |kind: &str| boxes.iter().rfind(|own| own.kind == kind);
    let is = |all: [f64; 3], one: f64| all.iter().all(|own| (own - one).abs() < least);
    let is_none = |own: &&Marker| {
        own.half.iter().product::<f64>().abs() < least || is(own.half, 1.0) && is(own.place, 0.0)
    };
    let own = of("MeshBoundingBox").filter(|own| !is_none(own)).or_else(|| of("BoundingBox"));
    own.map(|own| [own.half[0], own.half[2]])
}

fn rising(ruin: &Ruin, size: [f64; 2], roll: &dyn Fn() -> u32) -> Vec<Mount> {
    let share = || f64::from(roll()) / f64::from(u32::MAX);
    let one_of = |many: usize| ((roll() as u64 * many as u64) >> 32) as usize;
    let [least, most] = ruin.count;
    if ruin.smokes.is_empty() || least > most {
        return Vec::new();
    }
    // The half in X alone is the games' own:
    // 0x140cf45aa and 0x140cf45ba, 0x1437b1e41 and 0x1437b1e53.
    let far = [size[0] * 0.5, size[1]].map(|own| own * (1.0 - ruin.border));
    let one = |number: usize| {
        let [x, z] = far.map(|own| own * (2.0 * share() - 1.0));
        let turn = share() * TAU / 2.0;
        Mount {
            cfg: ruin.smokes[one_of(ruin.smokes.len())].clone(),
            place: Place {
                position: [x, 0.0, z],
                rotation: [0.0, turn.sin(), 0.0, turn.cos()],
                ..Place::default()
            },
            joint: None,
            label: format!("smoke {} of the ruin", number + 1),
        }
    };
    (0..least + one_of(most - least + 1)).map(one).collect()
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn marker(kind: &'static str, half: [f64; 3]) -> Marker {
        let (place, turn) = ([0.0; 3], [0.0, 0.0, 0.0, 1.0]);
        Marker { kind, name: kind.into(), place, turn, half }
    }

    #[test]
    fn the_box_of_the_mesh_counts_unless_it_is_none() {
        let whole = marker("BoundingBox", [4.0, 5.0, 6.0]);
        let of = |half| size(&[whole.clone(), marker("MeshBoundingBox", half)], 1e-6);
        assert_eq!(of([1.0, 2.0, 3.0]), Some([1.0, 3.0]));
        assert_eq!(of([0.0, 2.0, 3.0]), Some([4.0, 6.0]));
        assert_eq!(of([1.0; 3]), Some([4.0, 6.0])); // as the game makes it
        assert_eq!(size(std::slice::from_ref(&whole), 1e-6), Some([4.0, 6.0]));
        assert_eq!(size(&[], 1e-6), None);
    }

    #[test]
    fn only_a_ruin_of_anno_1800_starts_the_default_sequence() {
        let all = [("idle01".to_owned(), 1000), (DEFAULT.to_owned(), 7)];
        assert_eq!(started(Which::Anno1800, &all), Some(7));
        assert_eq!(started(Which::Anno1800, &all[..1]), None);
        assert_eq!(started(Which::Anno117, &all), None);
    }

    #[test]
    fn so_many_smokes_rise_and_none_beyond_the_border() {
        let dice = Cell::new(1_u32);
        let roll = || {
            dice.set(dice.get().wrapping_mul(1_664_525).wrapping_add(1_013_904_223));
            dice.get()
        };
        let files = ["a.cfg".to_owned(), "b.cfg".to_owned()];
        let ruin = Ruin { smokes: files.to_vec(), count: [1, 3], border: 0.2, ..Ruin::default() };
        let all: Vec<_> = (0..300).map(|_| rising(&ruin, [10.0, 10.0], &roll)).collect();
        for many in 1..=3 {
            assert!(all.iter().any(|own| own.len() == many), "{many}");
        }
        assert!(all.iter().all(|own| (1..=3).contains(&own.len())));
        let each: Vec<_> = all.iter().flatten().collect();
        for file in &files {
            assert!(each.iter().any(|own| own.cfg == *file));
        }
        let far =
            |axis: usize| each.iter().map(|own| own.place.position[axis].abs()).fold(0.0, f64::max);
        assert!((3.8..=4.0).contains(&far(0)) && (7.6..=8.0).contains(&far(2)));
        assert_eq!(far(1), 0.0);
        let none = Ruin { count: [0, 0], ..ruin };
        assert!(rising(&none, [10.0, 10.0], &roll).is_empty());
    }

    /// Every object of both games that has a look as a ruin.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn each_ruin_of_the_games_looks_like_one() {
        use anno_files::cfg::Node;
        use anno_files::parts::{Around, Unseen, Wish, whole};
        use anno_files::ruins;
        use anno_files::sequence::{Play, Sequences};

        use crate::dice::Dice;

        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let looks = |own: &&str| {
                let Ok(bytes) = game.bytes(own) else { return false };
                let root = Node::read(&String::from_utf8_lossy(&bytes));
                ruins::is_shown(own, &Sequences::read(&root), &game).unwrap()
            };
            let all: Vec<&str> =
                game.ruins().unwrap().keys().map(|own| &own[..]).filter(looks).collect();
            // In a few only the rubble moves up to its place: coastal_01.
            let (mut alike, mut smoking) = (Vec::new(), 0);
            let (mut fallen, mut empty, mut hanging) = (0, Vec::new(), Vec::new());
            for file in &all {
                let dice = Dice::fixed(file);
                let picks = Picks { is_ruin: true, ..Picks::default() };
                let own = of(file, picks, &game, &|| dice.roll()).unwrap();
                assert!(own.smokes.iter().all(|smoke| game.has(&smoke.cfg)), "{file}");
                smoking += usize::from(!own.smokes.is_empty());
                let mut meshes = |file: &str, placed| {
                    let play = Play { placed, ..Play::default() };
                    let wish = Wish { play, variant: 0, ground: 0.0, random: &|| 0 };
                    let found = whole(file, &Around::default(), &wish, &game);
                    if found.all.is_empty() {
                        empty.push(file.to_owned());
                    }
                    let of = |why| found.left_out.iter().filter(move |own| own.why == why).count();
                    fallen += of(Unseen::Collapsed);
                    if placed != 0 && of(Unseen::Hangs) > 0 {
                        hanging.push(format!("{file}: {}", of(Unseen::Hangs)));
                    }
                    found
                        .all
                        .into_iter()
                        .map(|own| (own.mesh, own.entry, own.materials, own.place))
                        .collect::<Vec<_>>()
                };
                if meshes(file, 0) == meshes(&own.file, own.raised) {
                    alike.push(file);
                }
            }
            assert_eq!(alike, Vec::<&&str>::new());
            println!("RUINS {:?}: {}, {smoking} smoke", game.which, all.len());
            println!("RUINS fallen {fallen}; empty {empty:?}; hanging {hanging:#?}");
            assert_eq!(fallen > 0, game.which == Which::Anno1800);
            let dims = game.ruin_dims();
            println!("RUINS decals x {dims:?}");
            assert_eq!(dims.is_ok(), game.which == Which::Anno1800);
            assert!(!all.is_empty());
        }
    }
}
