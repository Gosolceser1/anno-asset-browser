//! How Anno 1800 varies what is built for a building: which of its looks a field has and how it is
//! turned, by the tile that it lies on.
//!
//! While a player pulls an area of fields the game asks 0x140b33930 for each tile (from 0x140b2d7a5,
//! the loop over the area), with the tile x, z of the map:
//!   look = hash(x + (z << 16) + `starts[0]`) % number of looks (0x140b339aa, 0x140b33b01),
//!   angle = angle before + (hash(x + (z << 16) + `starts[1]`) & 3) * 90 degrees
//!           * `BuildModeRandomRotation` / 90, to the nearest quarter (0x140b33a13 to 0x140b33adf),
//! where `hash` is that of the tiles of a quay (`quay_1800::mixed`). The look only when nothing in
//! `InfluencedByNeighbors` is named (0x140b3399d) and `BuildModeStartVariation` is -1 (0x140b339a6);
//! the angle only when `BuildModeRandomRotation` is not 0 (0x140b33a07). Read 2026-12-29. Used for
//! "Lay out its modules"; found again by the two numbers in `STARTS`.
//!
//! Ours: where the tile lies on a map is not known, so x and z are those of the scene.
use crate::cfg::Node;
use crate::game::Game;
use crate::program::Program;
use crate::quay_1800::mixed;
use crate::ships::is_on;

/// Take where the numbers of a tile begin: for its look, and for its turn.
const STARTS: [(u64, &str); 2] = [
    (0x1_40B3_39AA, "8d 95 ?? ?? ?? ?? c1 e1 10 03 d1 8b c2 c1 e0 0f f7 d0"),
    (0x1_40B3_3A13, "8d 8d ?? ?? ?? ?? 66 0f 6e ca 03 ce"),
];

/// What `Building` and `BuildingModule` of an asset say of how it is built; with the template and
/// properties.xml. Empty for Anno 117, whose rule is not looked up.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Built {
    /// `AllowChangeVariation`: the player may take the next look.
    pub changes: bool,
    /// `BuildModeStartVariation`: the look that it begins with; None (-1): none is said.
    pub starts: Option<usize>,
    /// `BuildModeRandomRotation`, in degrees: 90 turns it to any quarter, 180 half round or not.
    pub turns: i32,
    /// `BuildModeStartDirectionOffset`, in degrees.
    pub starts_turned: i32,
    /// `PlazaSize`: above 0 many are laid in one go.
    pub plaza: u32,
    /// `InfluencedByNeighbors`: by which of these beside it the look goes. By what rule is not read.
    pub influenced: Vec<i64>,
    /// The list of `GuidVariationLists` that it is in, itself among them: the next look is the next
    /// of these.
    pub instead: Vec<i64>,
}

impl Built {
    pub(crate) fn of(
        building: Option<&Node>,
        module: Option<&Node>,
        lists: &[Vec<i64>],
        guid: i64,
    ) -> Self {
        let number = |own: Option<&Node>, name: &str| -> Option<i32> {
            own?.value(name).trim().parse().ok()
        };
        let influenced = building.and_then(|own| own.child("influencedbyneighbors"));
        Self {
            changes: building.is_some_and(|own| is_on(own, "allowchangevariation")),
            starts: number(building, "buildmodestartvariation").and_then(|own| own.try_into().ok()),
            turns: number(building, "buildmoderandomrotation").unwrap_or(0),
            starts_turned: number(building, "buildmodestartdirectionoffset").unwrap_or(0),
            plaza: number(module, "plazasize").and_then(|own| own.try_into().ok()).unwrap_or(0),
            influenced: crate::modules::numbers(influenced, "building"),
            instead: lists.iter().find(|own| own.contains(&guid)).cloned().unwrap_or_default(),
        }
    }
}

/// The rule, with the numbers that stand only in the program.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldLooks {
    starts: [u32; 2],
}

impl FieldLooks {
    /// None: NOT FOUND in the program, or it is Anno 117.
    pub fn read(game: &Game) -> Option<Self> {
        if game.which != crate::game::Which::Anno1800 {
            return None;
        }
        let program = Program::open(&game.exe()).ok()?;
        let start = |(at, pattern): (u64, &str)| {
            let code = program.located(at, pattern)?.1;
            Some(u32::from_le_bytes(code.get(2..6)?.try_into().ok()?))
        };
        Some(Self { starts: [start(STARTS[0])?, start(STARTS[1])?] })
    }

    /// Which of *looks* what is *built* on that tile has. None: the game goes by another rule there.
    pub fn look(&self, built: &Built, tile: (i32, i32), looks: usize) -> Option<usize> {
        let is_free = built.influenced.is_empty() && built.starts.is_none();
        let looks = u32::try_from(looks).ok().filter(|own| *own > 0 && is_free)?;
        Some((mixed(tile, self.starts[0]) % looks) as usize)
    }

    /// How many quarters it is turned there beyond the way that the player holds it, 0 to 3.
    pub fn quarters(&self, built: &Built, tile: (i32, i32)) -> u8 {
        let own = f64::from(mixed(tile, self.starts[1]) & 3) * f64::from(built.turns) / 90.0;
        (own + 0.5).floor().rem_euclid(4.0) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Which;
    use crate::modules::Owners;

    const OWN: FieldLooks = FieldLooks { starts: [0xB0BF, 0x1617E] };

    #[test]
    fn a_field_looks_by_its_tile() {
        let field = Built { turns: 180, ..Built::default() };
        let looks = [(0, 0), (1, 0), (0, 1), (12, 18)].map(|own| OWN.look(&field, own, 7));
        assert_eq!(looks, [Some(1), Some(6), Some(0), Some(2)]);
        assert_eq!(OWN.look(&field, (0, 0), 0), None);
        let first = Built { starts: Some(0), ..Built::default() };
        let beside = Built { influenced: vec![7], ..Built::default() };
        assert_eq!([&first, &beside].map(|own| OWN.look(own, (0, 0), 7)), [None, None]);
        let all = |turns: i32| {
            let built = Built { turns, ..Built::default() };
            let mut found: Vec<_> = (-9..9)
                .flat_map(|x| (-9..9).map(move |z| (x, z)))
                .map(|own| OWN.quarters(&built, own))
                .collect();
            found.sort_unstable();
            found.dedup();
            found
        };
        assert_eq!([all(0), all(90), all(180)], [vec![0], vec![0, 1, 2, 3], vec![0, 2]]);
    }

    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn the_games_say_how_modules_are_built() {
        for game in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(game.as_ref()).unwrap();
            let owners = Owners::read(&game).unwrap();
            let mut all: Vec<_> = owners.all.iter().flat_map(|own| &own.modules).collect();
            all.sort_unstable_by_key(|own| own.guid);
            all.dedup_by_key(|own| own.guid);
            for own in &all {
                println!(
                    "BUILT {} {:?}: {} looks, {:?}",
                    own.guid,
                    own.name,
                    own.looks.len(),
                    own.built
                );
            }
            if game.which == Which::Anno117 {
                assert!(all.iter().all(|own| own.built == Built::default()));
                assert_eq!(FieldLooks::read(&game), None);
                continue;
            }
            assert_eq!(FieldLooks::read(&game), Some(OWN));
            // The asset of the grain field says 90 itself; for potatoes the template says 180. That no look is the
            // first stands in properties.xml.
            for (guid, turns) in [(1010270, 90), (1010273, 180)] {
                let field = all.iter().find(|own| own.guid == guid).unwrap();
                assert_eq!(
                    (field.built.turns, field.built.plaza, field.built.starts),
                    (turns, 20, None)
                );
            }
            let wing = all.iter().find(|own| own.guid == 249950).unwrap();
            assert_eq!(wing.built.instead, [249950, 269086, 269083, 269549, 269084, 269085]);
            let has_rule = |own: &&&crate::modules::Module| {
                own.looks.len() > 1 && OWN.look(&own.built, (0, 0), own.looks.len()).is_some()
            };
            println!(
                "SUM {} modules, {} with looks by the tile",
                all.len(),
                all.iter().filter(has_rule).count()
            );
        }
    }
}
