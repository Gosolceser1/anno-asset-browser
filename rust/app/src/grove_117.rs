//! The trees of a work area while its building works, as Anno 117 has it (`anno_files::felling_117`): with each
//! production one is felled, a stump stands in its place, and then a small tree.
//!
//! Ours alone: the building makes what it makes at 100 %, it has worked for a third of the time that a tree takes when it
//! is opened, and everything begins again before the first of the felled trees has its full size: how it gets that is not
//! known. All tiles are as likely as each other; the game looks from any tile on for the next one that is free.
use anno_files::felling_117::Felling;

use crate::dice::Dice;
use crate::grove::{Grove, Life, Round, Stands};

/// *tiles*: how many are for a tree; each has a grown one when it begins. *cycle*: how long a production takes. *grows*:
/// how long a tree takes, and how large it is before.
pub fn of(
    tiles: usize,
    radius: f64,
    cycle: f64,
    grows: [f64; 2],
    felling: Felling,
    dice: &Dice,
) -> Grove {
    let ([grows, small], way) = (grows, felling.way(radius));
    let begins = -grows / 3.0;
    let lasts = grows + begins;
    let chance = || f64::from(dice.roll()) / (f64::from(u32::MAX) + 1.0);
    let tree = Life::still(1.0, lasts);
    let (mut lives, mut rounds) = (Vec::new(), Vec::<Round>::new());
    let mut stands = vec![tree; tiles];
    let mut leaves = begins + chance() * cycle;
    while leaves < lasts && tiles > 0 {
        let arrives = leaves + way;
        let on_way = || rounds.iter().filter(|own| own.arrives > leaves);
        let free: Vec<usize> =
            (0..tiles).filter(|own| on_way().all(|other| other.tile != *own)).collect();
        let Some(&tile) = free.get((chance() * free.len() as f64) as usize) else { break };
        let worker = (0..).find(|own| on_way().all(|other| other.worker != *own)).unwrap_or(0);
        // Each is felled once: it begins anew before one can be felled again.
        let is_grown = stands[tile].planted.is_none();
        let fells = is_grown.then_some(arrives);
        if is_grown {
            let regrows = arrives + felling.stump_stands(grows);
            lives.push(Stands {
                tile,
                is_stump: false,
                life: Life { cleared: Some(arrives), ..tree },
            });
            let stump = Life { planted: Some(arrives), cleared: Some(regrows), ..tree };
            lives.push(Stands { tile, is_stump: true, life: stump });
            stands[tile] = Life { planted: Some(regrows), size: small, ..tree };
        }
        rounds.push(Round { worker, tile, leaves, arrives, fells, home: arrives });
        leaves += cycle;
    }
    let left = stands.into_iter().enumerate();
    lives.extend(left.map(|(tile, life)| Stands { tile, is_stump: false, life }));
    Grove::told_from_0(lives, rounds, lasts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::game::Game;

    #[test]
    #[ignore = "needs the installed game: ANNO_117"]
    fn a_felled_tree_leaves_a_stump_and_then_a_small_one() {
        let game = Game::open(std::env::var("ANNO_117").unwrap().as_ref()).unwrap();
        let felling = Felling::read(&game).unwrap();
        let own = of(190, 8.0, 60_000.0, [1_800_000.0, 0.15], felling, &Dice::fixed("grove"));
        println!("{}; {} lives", own.told(), own.lives.len());
        own.each_tile_has_one(190);
        let lasts = own.lasts;
        let is_whole =
            |own: &&Round| own.fells.is_some_and(|own| (0.0..lasts - 400_000.0).contains(&own));
        let round = own.rounds.iter().find(is_whole).unwrap();
        let (tile, cut) = (round.tile, round.fells.unwrap());
        assert_eq!(cut - round.leaves, felling.way(8.0));
        assert_eq!(own.on(tile, cut - 1.0), Some((false, 1.0)));
        assert_eq!(own.on(tile, cut + 1.0), Some((true, 1.0)));
        assert_eq!(own.on(tile, cut + 359_000.0), Some((true, 1.0)));
        assert_eq!(own.on(tile, cut + 361_000.0), Some((false, 0.15)));
    }
}
