//! The trees of a work area while its building works, as Anno 117 has it (`anno_files::felling_117`): with each
//! production one is felled: it falls over and fades, a stump stands in its place, and then a small tree that grows.
//!
//! Ours alone: the building makes what it makes at 100 %, it has worked for a third of the time that a tree takes when it
//! is opened, and everything begins again before the first of the felled trees could be felled again. All tiles are as likely
//! as each other; the game looks from any tile on for the next one that is free. To which side a tree falls is decided by
//! our chance; the game works it out of its place in the session, and all sides are as likely there too.
use anno_files::felling_117::Felling;
use anno_files::woodcutters::Does;

use crate::dice::Dice;
use crate::grove::{Cut, Falls, Grove, Life, Round, Stands};

/// *tiles*: how many are for a tree; each has a grown one when it begins. *cycle*: how long a production takes. *grows*:
/// how long a tree takes, and how large it is before. Who gathers is there for as long as who fells
/// (0x143d40780), and leaves the tree as it is.
pub fn of(
    tiles: usize,
    radius: f64,
    cycle: f64,
    grows: [f64; 2],
    felling: Felling,
    does: Does,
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
        if is_grown && does == Does::Fells {
            let side = chance() * std::f64::consts::TAU;
            let cut = Cut { at: arrives, side, falls: Falls::Of117(felling) };
            let regrows = arrives + felling.stump_stands(grows);
            lives.push(Stands {
                tile,
                is_stump: false,
                life: Life { cut: Some(cut), cleared: Some(arrives + felling.lies()), ..tree },
            });
            let stump = Life { planted: Some(arrives), cleared: Some(regrows), ..tree };
            lives.push(Stands { tile, is_stump: true, life: stump });
            // As large as if it had begun with nothing so much earlier.
            let began = regrows - small * grows;
            stands[tile] = Life { planted: Some(regrows), grows: Some([began, grows]), ..tree };
        }
        rounds.push(Round { worker, tile, leaves, arrives, works: fells, home: arrives });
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
        let own = of(
            190,
            8.0,
            60_000.0,
            [1_800_000.0, 0.15],
            felling,
            Does::Fells,
            &Dice::fixed("grove"),
        );
        println!("{}; {} lives", own.told(), own.lives.len());
        own.each_tile_has_one(190);
        let lasts = own.lasts;
        let is_whole =
            |own: &&Round| own.works.is_some_and(|own| (0.0..lasts - 400_000.0).contains(&own));
        let round = own.rounds.iter().find(is_whole).unwrap();
        let (tile, cut) = (round.tile, round.works.unwrap());
        assert_eq!(cut - round.leaves, felling.way(8.0));
        assert_eq!(own.on(tile, cut - 1.0), Some((false, 1.0)));
        assert_eq!(own.on(tile, cut + 1.0), Some((true, 1.0)));
        assert_eq!(own.on(tile, cut + 359_000.0), Some((true, 1.0)));
        let large = |since: f64| own.on(tile, cut + since).filter(|own| !own.0).unwrap().1;
        assert!((large(360_001.0) - 0.15).abs() < 1e-5);
        assert!((large(399_000.0) - 0.15 - 39.0 / 1800.0).abs() < 1e-9);
        let falls = |own: &&Stands| own.tile == tile && own.life.cut.is_some();
        let life = own.lives.iter().find(falls).unwrap().life;
        let is_there = |since: f64| life.is_there((cut + since) / 1000.0);
        assert_eq!((is_there(-1000.0), is_there(1400.0)), (1.0, 1.0));
        assert!((is_there(1914.2) - 0.5).abs() < 1e-3);
        assert!(life.stands((cut + 1500.0) / 1000.0)[5].abs() < 1e-6);
        assert_eq!(life.stands((cut + 2500.0) / 1000.0), crate::figure::GONE);
    }
}
