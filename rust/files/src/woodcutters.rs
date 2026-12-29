//! Who goes out from a building to the trees around it, and what they do there: the woodcutters of
//! Anno 1800, and who gathers for its planters. What trees, tiles and times there are:
//! `work_area`, `felling_1800`.
//!
//! The way through the assets, in both games: the region's `FeedbackDescription` lists the
//! buildings (`WoodcutterConfig/WoodcutterBuildings`), each with a class
//! (`WoodcutterFeedbackClass`); the class lists the units as for the carts (`carts`), and each unit
//! has its .cfg.
//!
//! What one does in Anno 1800, read in its exe on 2026-12-29:
//! - Nobody is sent to a tree that still grows when they would arrive (0x140d61500).
//! - They set off so that they are there a while before the tree is cut (0x1418876c0: 5000 ms,
//!   `WAITS`; before that they wait), work until it is cut, and go home at once (0x1418873f6).
//! - What they play is said by a kind (0x140d61484): 1 is for a tree that is cut (`CutTree` of the
//!   asset, or a tree of another kind), 0 for a tile without a tree, 2 for a building that cuts
//!   none but shows how it gathers. At the tree each kind has a place of its own in the table of
//!   sequences (0x14f7bdc90); on the way 0 and 1 have the usual walk (0x14186d112).
//! - They stop 0.15 of a tile before the tree and turn to it (0x141887461).
//! - Their speed is that of the walk in their .cfg, times `UnitScaleFactor` (0x140c06510;
//!   `street_units`): 0.3 tiles a second, by which the game reckons how long the way takes, too.
//!
//! What Anno 117 plays there is not read yet: `plays` says NOT FOUND.
use std::collections::HashMap;

use crate::assets::{Reading, Wanted};
use crate::carts::{Look, looks, regions, usual_weight};
use crate::facts::entry::Reader;
use crate::game::{Game, Which};
use crate::operands::{loads, written};
use crate::program::Program;
use crate::{assets, catalogue, states_1800, street_units};

const LIST: &str = "feedbacksessiondescription/woodcutterconfig/woodcutterbuildings";

/// Takes the place of the walk, between the jumps of its neighbours.
const WALKS: (u64, &str) = (0x1_4186_D10A, "8d47ffe9????????b8????????e9????????bf09000000");
/// Takes the place of what is played at the tree: for kind 2, 1 and 0.
const FELLS: (u64, &str) = (
    0x1_4F7B_DCA6,
    "85d2743883ea01741c83fa01753bba????????4531c0e8????????c64370044883c4205bc3ba????????4531c0\
     e8????????c64370044883c4205bc3ba????????4531c0",
);
/// Adds to the time of the way how long they are there before the tree is cut.
const WAITS: (u64, &str) = (0x1_4188_786E, "488d8a????????4c3bc17d");
/// The square of how far from the tree they stop.
const STOPS: (u64, &str) = (0x1_4188_7452, "f30f58c8f30f1005????????0f2fc10f86");

/// How they move, in Anno 1800.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plays {
    /// The numbers of the sequences: on the way, and at a tree that is cut.
    pub walks: i64,
    pub fells: i64,
    /// So many thousandths of a second they are at the tree before it falls,
    pub waits: f64,
    /// and so far from it they stop, in tiles.
    pub stops: f64,
}

/// Who goes out, by building.
#[derive(Debug, Default)]
pub struct Woodcutters {
    looks: HashMap<i64, Vec<Look>>,
    pub plays: Option<Plays>,
    /// How large the game draws them, against their models; None: NOT FOUND.
    pub size: Option<f64>,
    /// What of the game was not found.
    pub lost: Vec<String>,
}

fn plays(game: &Game, raw: &[u8]) -> Result<Plays, String> {
    if game.which != Which::Anno1800 {
        return Err("NOT FOUND: what a woodcutter of Anno 117 plays".into());
    }
    let program = Program::open(&game.exe())?;
    let found = || {
        let [walks] = written(&program, WALKS.0, WALKS.1, [9])?;
        let [fells] = written(&program, FELLS.0, FELLS.1, [38])?;
        let [waits] = written(&program, WAITS.0, WAITS.1, [3])?;
        let [stops] = loads(&program, STOPS.0, STOPS.1, [12])?;
        Some((
            [walks, fells].map(u32::from_le_bytes),
            f64::from(i32::from_le_bytes(waits)),
            stops.sqrt(),
        ))
    };
    let (places, waits, stops) = found().ok_or("NOT FOUND: what a woodcutter plays")?;
    let [walks, fells] = states_1800::numbers(places, game, &catalogue::sequence_ids(raw))?;
    Ok(Plays { walks, fells, waits, stops })
}

impl Woodcutters {
    /// Err: what of the game was not readable.
    pub fn read(game: &Game) -> Result<Self, String> {
        let from = catalogue::sources(game.which).assets;
        let raw = game.bytes(from)?;
        let wanted = Wanted::new(b"", b"<WoodcutterConfig>").ok_or("no tags")?;
        let all = assets::entries(&raw, &wanted, Reading::Bytes);
        let all = all.ok_or_else(|| format!("{from}: not readable"))?;
        let reader = Reader::new(game, &raw, &all)?;
        let usual = usual_weight(game);
        let mut found: HashMap<i64, Vec<Look>> = HashMap::new();
        for region in regions(&raw, &all, &reader) {
            let Some(described) = region.linked("region/feedbackdescription") else { continue };
            for own in described.items(LIST) {
                let number = |name: &str| own.get(name)?.trim().parse::<i64>().ok();
                let (Some(building), Some(class)) =
                    (number("building"), number("woodcutterfeedbackclass"))
                else {
                    continue;
                };
                let Some(class) = reader.entry(class) else { continue };
                // A building of several regions has those of the first.
                found.entry(building).or_insert_with(|| looks(&class, usual, &reader, game));
            }
        }
        let (plays, size) = (plays(game, &raw), street_units::size(game.which, &raw));
        let small = size.is_none().then(|| "NOT FOUND: how large the game draws them".to_owned());
        let lost = plays.as_ref().err().cloned().into_iter().chain(small).collect();
        Ok(Self { looks: found, plays: plays.ok(), size, lost })
    }

    /// Who goes out from that *building*; empty: nobody.
    pub fn of(&self, building: i64) -> &[Look] {
        self.looks.get(&building).map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cfg::Node;
    use crate::sequence::Sequences;

    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn the_huts_have_their_woodcutters() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let own = Woodcutters::read(&game).unwrap();
            println!("CUTS {:?} {:?} {:?} {:?}", game.which, own.plays, own.size, own.lost);
            let mut all: Vec<_> = own.looks.iter().collect();
            all.sort_by_key(|own| own.0);
            for (building, looks) in &all {
                println!("  {building}: {looks:?}");
                assert!(!looks.is_empty());
            }
            let hut = if game.which == Which::Anno1800 { 1010266 } else { 2878 };
            assert!(!own.of(hut).is_empty() && own.of(1).is_empty());
            let Some(plays) = own.plays else {
                assert_eq!(game.which, Which::Anno117);
                continue;
            };
            assert_eq!((plays.walks, plays.fells, plays.waits), (2000, 3000, 5000.0));
            assert!((plays.stops - 0.15).abs() < 1e-6);
            for look in all.iter().flat_map(|own| own.1) {
                let text = game.bytes(&game.loaded_cfg(&look.file)).unwrap();
                let has = Sequences::read(&Node::read(&String::from_utf8_lossy(&text))).all;
                let speed = has.iter().find(|own| own.id == plays.walks).map(|own| own.speed);
                let fells = has.iter().any(|own| own.id == plays.fells);
                println!("  {}: walks at {speed:?}, fells: {fells}", look.file);
            }
        }
    }
}
