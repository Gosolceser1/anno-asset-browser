//! What a street costs while it is pulled.
//!
//! Anno 1800 (0x140c5fa70, read again 2026-12-31): every tile that gets this kind counts one, a tile
//! that had it already counts nothing. The price is asked once for all of them (0x140b21620): of
//! each good
//!
//!   whole = (Amount * tiles, up to a whole number + ItemsPerCost - 1) / ItemsPerCost
//!
//! Anno 117 (0x142f59320, by the note of jobs 240 and 255): not the tiles but the steps between
//! them, S straight ones and D slanted ones: length = S + 1.41421354 * D. The number that is paid is
//! made of it in code that cannot be read; that of the game's other prices (0x1433fa2c0) is the one
//! above, with the length in place of the tiles. INFERRED for streets, so it says "about".
//!
//! What a replaced street gives back goes by the difficulty of a player (`ConstructionCostRefund`),
//! and there is none here: it is not counted, and said so.
use anno_files::facts::Price;

use super::street_way::Tile;

/// What a pull brings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Length {
    /// Tiles in Anno 1800, steps in Anno 117.
    straight: u32,
    slanted: u32,
    /// Another street goes for it.
    replaces: bool,
}

impl Length {
    /// Of the tiles *way*; *there*: the street that a tile has.
    pub fn of_tiles(way: &[Tile], guid: i64, there: impl Fn(&Tile) -> Option<i64>) -> Self {
        let new = || way.iter().map(&there).filter(|own| *own != Some(guid));
        Self {
            straight: new().count() as u32,
            slanted: 0,
            replaces: new().any(|own| own.is_some()),
        }
    }

    /// Of the steps from each tile of *way* to the next, if that lies beside it.
    pub fn of_steps(way: &[Tile], guid: i64, there: impl Fn(&Tile) -> Option<i64>) -> Self {
        let mut found = Self::default();
        for own in way.windows(2) {
            let far = [0, 1].map(|at| (own[0][at] - own[1][at]).abs());
            let had = [there(&own[0]), there(&own[1])];
            if far[0].max(far[1]) != 1 || had == [Some(guid); 2] {
                continue;
            }
            *(if far == [1, 1] { &mut found.slanted } else { &mut found.straight }) += 1;
            found.replaces |= had.iter().all(|own| own.is_some_and(|own| own != guid));
        }
        found
    }

    fn long(self) -> f32 {
        self.straight as f32 + std::f32::consts::SQRT_2 * self.slanted as f32
    }

    /// The line for the bar; "": nothing is paid.
    pub fn says(self, price: &Price, by_steps: bool) -> String {
        let long = self.long();
        if long == 0.0 || price.per <= 0 {
            return String::new();
        }
        let whole = |amount: i64| {
            let all = if by_steps {
                (amount as f32 * long).ceil() as i64
            } else {
                amount * i64::from(self.straight)
            };
            (all + price.per - 1) / price.per
        };
        let goods = price.goods.iter().filter(|own| own.2 > 0);
        let goods = goods.map(|(_, name, amount)| format!("{} {name}", whole(*amount)));
        let goods: Vec<String> = goods.collect();
        let paid = if goods.is_empty() { "free".into() } else { goods.join(", ") };
        let mut said = match (by_steps, self.straight) {
            (true, _) => format!("{long:.1} tiles long · about {paid}"),
            (false, 1) => format!("1 new tile · {paid}"),
            (false, many) => format!("{many} new tiles · {paid}"),
        };
        if self.replaces {
            said += ", without what the old street gives back";
        }
        said
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ten tiles of the first streets of both games, as the bar tells them.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn the_streets_of_the_games_have_a_price() {
        use super::super::street_way::Kinds;
        use anno_files::game::Game;
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let begins = std::time::Instant::now();
            let kinds = Kinds::read(&Game::open(folder.as_ref()).unwrap()).unwrap();
            println!("STREETS read in {:.1?}, {} prices", begins.elapsed(), kinds.prices.len());
            let unseen = kinds.kinds().filter(|own| own.is_unseen);
            let unseen: Vec<_> = unseen.map(|own| (own.guid, &own.name)).collect();
            println!("no piece for {} of {}: {unseen:?}", unseen.len(), kinds.kinds().count());
            // A wall and a hedge of Anno 117 keep their lines, its streets do not.
            if kinds.by_steps {
                assert!([27889, 92804].iter().all(|own| kinds.of(*own).unwrap().is_unseen));
            }
            for guid in [1000178, 1010035, 23996] {
                assert!(kinds.of(guid).is_none_or(|own| !own.is_unseen), "{guid}");
            }
            let way: Vec<Tile> = (0..10).map(|x| [x, 0]).collect();
            let mut said = 0;
            // Dirt Street and Stone Street; Paved Road.
            for guid in [1000178, 1010035, 23996] {
                let Some((kind, price)) = kinds.of(guid).zip(kinds.prices.get(&guid)) else {
                    continue;
                };
                let long = match kinds.by_steps {
                    true => Length::of_steps(&way, guid, |_| None),
                    false => Length::of_tiles(&way, guid, |_| None),
                };
                println!("STREETS {}: {}; {price:?}", kind.name, long.says(price, kinds.by_steps));
                said += 1;
            }
            assert!(said > 0, "{folder}");
        }
    }

    fn price(per: i64, amounts: &[(&str, i64)]) -> Price {
        Price { per, goods: amounts.iter().map(|own| (1, own.0.into(), own.1)).collect() }
    }

    #[test]
    fn tiles_are_paid_together_and_only_new_ones() {
        let way: Vec<Tile> = (0..6).map(|x| [x, 0]).collect();
        let coins = price(4, &[("Coins", 10)]);
        let none = Length::of_tiles(&way, 7, |_| None);
        assert_eq!(none.says(&coins, false), "6 new tiles · 15 Coins");
        // One is of this kind already: 5 * 10 / 4, up.
        let one = Length::of_tiles(&way, 7, |own| (own[0] == 0).then_some(7));
        assert_eq!(one.says(&coins, false), "5 new tiles · 13 Coins");
        let other = Length::of_tiles(&way, 7, |own| (own[0] == 0).then_some(8));
        assert!(other.says(&coins, false).ends_with("old street gives back"));
        assert_eq!(Length::of_tiles(&way, 7, |_| Some(7)).says(&coins, false), "");
    }

    #[test]
    fn steps_are_paid_by_their_length() {
        // The numbers of job 255: 3 straight steps and 2 slanted ones are 5.82842708 long.
        let way: Vec<Tile> = [[0, 0], [1, 0], [2, 0], [3, 0], [4, 1], [5, 2]].into();
        let own = Length::of_steps(&way, 7, |_| None);
        assert!((own.long() - 5.828_427).abs() < 1e-6);
        let paved = price(4, &[("Denarii", 40), ("Tiles", 1)]);
        // 233.137 is 234 up, and that by 4 is 59 up; 5.8 is 6, and that by 4 is 2.
        assert_eq!(own.says(&paved, true), "5.8 tiles long · about 59 Denarii, 2 Tiles");
        let slanted = Length::of_steps(&way[3..5], 7, |_| None);
        assert_eq!(slanted.says(&paved, true), "1.4 tiles long · about 15 Denarii, 1 Tiles");
        // A gap in the way is no step, and one tile alone has none.
        assert_eq!(Length::of_steps(&[[0, 0], [4, 0]], 7, |_| None), Length::default());
        assert_eq!(Length::of_steps(&way[..1], 7, |_| None).says(&paved, true), "");
        assert_eq!(Length::of_steps(&way, 7, |_| Some(7)), Length::default());
    }
}
