//! Anno 1800: which sequence of its .cfg a building plays in which state. Read again in the exe on
//! 2026-12-28 (job 106 in ANNO1800-ANIMATION-MAP.md).
//!
//! The FeedbackController of the building asks one thing: does it work, that is, is its present
//! productivity above 0 (0x140d56f70, +0x1F4)? Then 0x140d57080 picks the sequence out of the table
//! of `SequenceIDs`: `work01` if it does; `idle01` if not, whatever the reason (no goods, a full
//! store, nobody to work, paused); and for a shipyard that does not work but has something in hand
//! that is begun, `work03`. Two tags of the asset change that: `UpdateMeshSequence` 0 keeps what is
//! played, and `PauseMeshSequence` 1 keeps it too and stops its time while the building rests.
//!
//! The code has the places in that table, 4 bytes for each number of `SequenceType`, whose names
//! datasets.xml gives and whose numbers `SequenceIDs` in assets.xml. Found again by them, and
//! by the tag `PauseMeshSequence`, whose byte +0x12 the picker asks first.
use crate::cfg::Node;
use crate::game::Game;
use crate::operands::written;
use crate::program::Program;

const DATASETS: &str = "data/config/export/main/asset/datasets.xml";
/// Takes the place of what rests, and that of what works if it does.
const PICKS: (u64, &str) = (0x1_40D5_7191, "b9????????ba????????4084ff0f45ca488b15");
/// Takes the place of the shipyard's.
const BUILDS: (u64, &str) = (0x1_40D5_71E7, "8baa????????664439762c");
/// Takes a sequence out of the same table by its number in `SequenceType`: where the table begins.
const TABLE: (u64, &str) = (0x1_4106_9D5D, "8b9488????????488b4708");

/// The numbers of the sequences for each state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct States {
    pub works: i64,
    pub rests: i64,
    /// A shipyard with a ship that is begun, while it does not work.
    pub builds: i64,
}

impl States {
    /// *listed*: `catalogue::sequence_ids`. Err: what of the game was not found.
    pub fn read(game: &Game, listed: &[(String, i64)]) -> Result<Self, String> {
        let program = Program::open(&game.exe())?;
        let places = places(&program).ok_or("NOT FOUND: which sequence a building plays")?;
        let text = game.bytes(DATASETS)?;
        let names = types(&Node::read(&String::from_utf8_lossy(&text)));
        let number = |place: u32| {
            let name = names.iter().find(|own| own.1 == place).map(|own| own.0.to_lowercase())?;
            listed.iter().find(|own| own.0 == name).map(|own| own.1)
        };
        let number = |at: usize| {
            number(places[at]).ok_or_else(|| format!("NOT FOUND: the sequence {}", places[at]))
        };
        Ok(Self { rests: number(0)?, works: number(1)?, builds: number(2)? })
    }
}

/// The numbers in `SequenceType` of what rests, works and builds.
fn places(program: &Program) -> Option<[u32; 3]> {
    let [rests, works] = written(program, PICKS.0, PICKS.1, [1, 6])?;
    let [builds] = written(program, BUILDS.0, BUILDS.1, [2])?;
    let [table] = written(program, TABLE.0, TABLE.1, [3])?.map(u32::from_le_bytes);
    let place = |own| u32::from_le_bytes(own).checked_sub(table).filter(|own| own % 4 == 0);
    let all = [rests, works, builds].map(|own| place(own).map(|own| own / 4));
    Some([all[0]?, all[1]?, all[2]?])
}

/// The names of `SequenceType` with their numbers.
fn types(root: &Node) -> Vec<(String, u32)> {
    let mut sets = Vec::new();
    crate::parts::gather(root, "dataset", &mut sets);
    let Some(own) = sets.iter().find(|own| own.value("name") == "SequenceType") else {
        return Vec::new();
    };
    let mut items = Vec::new();
    crate::parts::gather(own, "item", &mut items);
    let named = |own: &&Node| Some((own.value("name").to_owned(), own.value("id").parse().ok()?));
    items.iter().filter_map(named).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::{sequence_ids, sources};
    use crate::game::Which;
    use crate::people::People;
    use crate::sequence::Sequences;

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn a_building_that_works_plays_another_one() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            if game.which != Which::Anno1800 {
                continue;
            }
            let listed = sequence_ids(&game.bytes(sources(game.which).assets).unwrap());
            let own = States::read(&game, &listed).unwrap();
            println!("STATES {own:?}");
            assert_eq!(own, States { works: 3000, rests: 1000, builds: 3002 });
            let people = People::read(&game, 1).unwrap();
            let (mut many, mut both, mut kept) = (0, 0, Vec::<&str>::new());
            for cfg in game.names().filter(|own| own.ends_with(".cfg")) {
                if !people.changes_at_work(cfg) {
                    kept.extend(
                        ["heavy_02.cfg", "processing_02.cfg"]
                            .iter()
                            .filter(|own| cfg.ends_with(*own)),
                    );
                    continue;
                }
                many += 1;
                let Ok(text) = game.bytes(cfg) else { continue };
                let all = Sequences::read(&Node::read(&String::from_utf8_lossy(&text))).all;
                let has = |id| all.iter().any(|one| one.id == id);
                both += usize::from(has(own.works) && has(own.rests));
            }
            println!("CHANGE {many} files, {both} have both; kept as they are: {kept:?}");
            assert!(both > 100 && kept.len() == 2);
        }
    }
}
