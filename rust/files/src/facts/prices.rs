//! What an asset costs, as its entry says it (`Cost`), for one that names no .cfg too: a street, a wall, a canal.
//! How the game makes the price of a whole street of it is with whoever asks.
use std::collections::HashMap;

use super::entry::{Entry, Reader};
use crate::assets::{self, Reading, Wanted};
use crate::catalogue;
use crate::game::Game;

const COSTS: &str = "cost/costs";
const PER: &str = "cost/itemspercost";

/// `Cost` of an asset, with what it inherits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Price {
    /// `ItemsPerCost`: so many are paid with one of these.
    pub per: i64,
    /// Of each of the `Costs` the number of the good, what the game shows for it, and how much. None of it is 0.
    pub goods: Vec<(i64, String, i64)>,
}

/// The prices of the assets *guids*. One is left out that is not there, or for which neither the entry nor the
/// usual values of the game say `ItemsPerCost`.
/// Reads all of assets.xml: call it once, for all of them.
pub fn prices(game: &Game, guids: &[i64]) -> Result<HashMap<i64, Price>, String> {
    of_each(game, guids, price)
}

/// What the game shows for the assets *guids*, in English. One is left out that is not there or has no such text.
/// Reads all of assets.xml: call it once, for all of them.
pub fn names(game: &Game, guids: &[i64]) -> Result<HashMap<i64, String>, String> {
    of_each(game, guids, |entry| Some(entry.name()).filter(|own| !own.is_empty()))
}

/// The English texts with the numbers *ids*, as the game's own lists of texts have them: a text of Anno 117 has a number
/// of its own and is no asset. One is left out that is not there.
/// Reads all of assets.xml: call it once, for all of them.
pub fn texts(game: &Game, ids: &[i64]) -> Result<HashMap<i64, String>, String> {
    let from = catalogue::sources(game.which);
    let raw = game.bytes(from.assets)?;
    let wanted = Wanted::new(b"", b"<Building>").ok_or("no tags")?;
    let entries = assets::entries(&raw, &wanted, Reading::Bytes);
    let entries = entries.ok_or_else(|| format!("{}: not readable", from.assets))?;
    let reader = Reader::new(game, &raw, &entries)?;
    let one = |id: &i64| Some((*id, reader.text(&id.to_string())?));
    Ok(ids.iter().filter_map(one).collect())
}

fn of_each<T>(
    game: &Game,
    guids: &[i64],
    says: impl Fn(&Entry) -> Option<T>,
) -> Result<HashMap<i64, T>, String> {
    let from = catalogue::sources(game.which);
    let raw = game.bytes(from.assets)?;
    let wanted = Wanted::new(b"", b"<Building>").ok_or("no tags")?;
    let entries = assets::entries(&raw, &wanted, Reading::Bytes);
    let entries = entries.ok_or_else(|| format!("{}: not readable", from.assets))?;
    let reader = Reader::new(game, &raw, &entries)?;
    let one = |guid: &i64| Some((*guid, says(&reader.entry(*guid)?)?));
    Ok(guids.iter().filter_map(one).collect())
}

fn price(entry: &Entry) -> Option<Price> {
    let per = entry.value(PER).parse().ok().filter(|own| *own > 0)?;
    let goods = entry.items(COSTS).into_iter().filter_map(|item| {
        let good = item.get("ingredient")?;
        let amount: i64 = item.get("amount")?.parse().ok().filter(|own| *own != 0)?;
        Some((good.parse().ok()?, entry.name_of(good), amount))
    });
    Some(Price { per, goods: goods.collect() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Which;

    /// The streets of both games, one with its own `ItemsPerCost` and a building without one.
    #[test]
    #[ignore = "needs the games (ANNO_GAMES)"]
    fn a_street_has_its_price() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let asked: &[i64] = match game.which {
                Which::Anno1800 => &[1000178, 25957, 1010343, 1],
                Which::Anno117 => &[149792, 153389, 41342, 1],
            };
            let found = prices(&game, asked).unwrap();
            for own in asked {
                println!("{:?} {own}: {:?}", game.which, found.get(own));
            }
            assert!(!found.contains_key(&1));
            // As the files say it: "Dirt Street" and "Aqueduct Egyptian Aqueduct MinGround Main".
            let (guid, per) = match game.which {
                Which::Anno1800 => (1000178, 4),
                Which::Anno117 => (149792, 2),
            };
            assert_eq!(found[&guid].per, per);
            assert!(found[&guid].goods.iter().all(|own| !own.1.is_empty() && own.2 > 0));
        }
    }

    /// What the game says where a radius overlaps: a text that is no building.
    #[test]
    #[ignore = "needs the games (ANNO_GAMES)"]
    fn a_text_is_told_by_its_number() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let id = match game.which {
                Which::Anno1800 => 13497,
                Which::Anno117 => -6_914_846_255_187_725_606,
            };
            let found = texts(&game, &[id, 1]).unwrap();
            println!("TEXT {:?}: {found:?}, as an asset {:?}", game.which, names(&game, &[id]));
            assert!(!found[&id].is_empty() && !found.contains_key(&1));
        }
    }

    /// The kinds of the tree tool: `brush::trees`.
    #[test]
    #[ignore = "needs the games (ANNO_GAMES)"]
    fn a_kind_of_tree_has_its_name() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let asked: Vec<i64> =
                crate::brush::trees(&game).unwrap().iter().map(|own| own.guid).collect();
            let found = names(&game, &asked).unwrap();
            println!("NAMES {:?}: {} of {} {found:?}", game.which, found.len(), asked.len());
            if game.which == Which::Anno1800 {
                assert_eq!(names(&game, &[415, 1]).unwrap()[&415], "Turpentine Trees");
            }
            assert!(!found.contains_key(&1));
        }
    }
}
