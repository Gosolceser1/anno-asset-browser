//! The trees of a work area while its building works, as Anno 1800 has it (`anno_files::felling_1800`): one after another
//! is cut, falls over, is cleared away, and a new one grows in its place. The times and sizes are the game's; what chance
//! decides there is decided by ours.
//!
//! Ours alone: the building has worked for a while when it is opened, so that some trees are small already, and
//! everything begins again after `LASTS`. All of its workers are at work, as with every tile free.
use anno_files::felling_1800::Felling;
use anno_files::woodcutters::Does;
use anno_files::work_area::Works;

use crate::dice::Dice;
use crate::grove::{Cut, Falls, Grove, Life, Round, Stands};

/// So long it goes on until it begins again: half an hour.
const LASTS: f64 = 1_800_000.0;

/// What somebody does next, and when.
struct Worker {
    next: f64,
    goes_to: Option<usize>,
}

/// A new, unmodified plantation with no existing wood or clearing queue.
/// The show starts at CreateWorker, without a construction delay or tick rounding.
/// See docs/anno1800/gameplay/free-area.md, First dispatch.
pub struct Planting {
    pub workers: usize,
    pub base: usize,
    pub target: usize,
    pub stagger: f64,
    pub trip: f64,
    /// Placement time on the scene clock, in seconds. Negative when loading older trees.
    pub placed: f64,
}

impl Planting {
    /// Below target they seek bare ground. After that the game also accepts a tree.
    /// Tree choice uses the viewer's dice. No felling clip is used to represent planting.
    pub fn first(
        &self,
        tiles: usize,
        works: Works,
        rule: Felling,
        task: Does,
        dice: &Dice,
    ) -> Grove {
        let draw =
            |upper: f64| ((u64::from(dice.roll()) * (u64::from(upper as u32) + 1)) >> 32) as f64;
        let pause = works.pause;
        let half = (pause / 2.0).trunc();
        let start = |i| self.stagger * i as f64 + draw(pause);
        let mut ready: Vec<_> = (0..self.workers.min(tiles)).map(start).collect();
        let mut reserved = vec![0.0; tiles];
        let mut wood: Vec<Option<Life>> = vec![None; tiles];
        let (mut lives, mut rounds) = (Vec::new(), Vec::new());
        while let Some(worker) = (0..ready.len()).min_by(|a, b| ready[*a].total_cmp(&ready[*b])) {
            let leaves = ready[worker];
            if leaves >= LASTS {
                break;
            }
            let present = |tree: &Life| tree.planted.is_some_and(|at| at <= leaves);
            let below = wood.iter().flatten().filter(|tree| present(tree)).count() < self.target;
            if !below && worker >= self.base {
                ready[worker] = f64::INFINITY;
                continue;
            }
            let free = |&at: &usize| reserved[at] <= leaves && (!below || wood[at].is_none());
            let choices: Vec<_> = (0..tiles).filter(free).collect();
            if choices.is_empty() {
                ready[worker] = reserved
                    .iter()
                    .copied()
                    .filter(|time| *time > leaves)
                    .fold(f64::INFINITY, f64::min);
                continue;
            }
            let tile = choices[draw((choices.len() - 1) as f64) as usize];
            let arrives = leaves + self.trip;
            let at = arrives + half;
            let rest = || rule.rest + draw(pause - rule.rest);
            let planted = if let Some(mut life) = wood[tile] {
                if life.grows.is_some_and(|[start, duration]| arrives < start + duration) {
                    ready[worker] = at + rest();
                    reserved[tile] = at;
                    continue;
                }
                let home = at + half + self.trip;
                rounds.push(Round { worker, tile, leaves, arrives, works: Some(at), home });
                if task == Does::Gathers {
                    reserved[tile] = home;
                    ready[worker] = home + rest();
                    continue;
                }
                let side = std::f64::consts::TAU * f64::from(dice.roll()) / f64::from(u32::MAX);
                life.cut = Some(Cut { at, side, falls: Falls::Of1800(rule) });
                life.cleared = Some(at + half);
                lives.push(Stands { tile, is_stump: false, life });
                at + half
            } else {
                at
            };
            let began = planted - draw(works.growing / 2.0);
            let takes = works.growing + draw(works.growing / 2.0);
            let [small, big] = rule.sizes;
            let size = small + (big - small) * f64::from(dice.roll()) / f64::from(u32::MAX);
            let life = Life {
                planted: Some(planted),
                grows: Some([began, takes]),
                ..Life::still(size, f64::INFINITY)
            };
            wood[tile] = Some(life);
            reserved[tile] = planted + self.trip;
            ready[worker] = reserved[tile] + rest();
        }
        for (tile, tree) in wood.into_iter().enumerate() {
            if let Some(life) = tree {
                lives.push(Stands { tile, is_stump: false, life });
            }
        }
        on_scene_clock(Grove::told_from_0(lives, rounds, LASTS), self.placed)
    }
}

/// A later placement starts at the current animation second. A loaded site can be older
/// than the current scene, so its origin can be before zero.
fn on_scene_clock(mut story: Grove, placed: f64) -> Grove {
    let by = placed * 1000.0;
    for tree in &mut story.lives {
        let life = &mut tree.life;
        life.planted = life.planted.map(|at| at + by);
        life.cleared = life.cleared.map(|at| at + by);
        if let Some(grows) = &mut life.grows {
            grows[0] += by;
        }
        if let Some(cut) = &mut life.cut {
            cut.at += by;
        }
    }
    for round in &mut story.rounds {
        round.leaves += by;
        round.arrives += by;
        round.works = round.works.map(|at| at + by);
        round.home += by;
    }
    story.rounds.retain(|round| round.home > 0.);
    story.lasts += by.max(0.);
    story
}

/// *tiles*: how many are for a tree. Each has one when it begins. Who gathers takes as long as who
/// fells (0x140d5fce3, 0x140d5ff90), and leaves the tree as it is.
pub fn of(
    tiles: usize,
    radius: f64,
    works: &Works,
    felling: Felling,
    does: Does,
    dice: &Dice,
) -> Grove {
    let chance =
        |low: f64, high: f64| low + (high - low) * f64::from(dice.roll()) / f64::from(u32::MAX);
    let size = || chance(felling.sizes[0], felling.sizes[1]);
    let side = || chance(0.0, std::f64::consts::TAU);
    let mut stands: Vec<Life> = (0..tiles).map(|_| Life::still(size(), LASTS)).collect();
    let (mut lives, mut rounds) = (Vec::new(), Vec::new());
    // By then no tree is left that is as old as the others at the beginning only because all begin there.
    let begins = -2.0 * works.growing;
    let (way, half) = (felling.way(radius), works.pause / 2.0);
    let new = |_| Worker { next: begins + chance(0.0, works.pause), goes_to: None };
    let mut workers: Vec<Worker> = (0..works.workers.min(tiles)).map(new).collect();
    // Whoever is the first to leave: they choose in the order in which they do. A tree is cut later than it is
    // chosen, but nobody else goes to its tile until that worker is home.
    while let Some(worker) =
        (0..workers.len()).min_by(|a, b| workers[*a].next.total_cmp(&workers[*b].next))
    {
        let leaves = workers[worker].next;
        if leaves >= LASTS {
            break;
        }
        workers[worker].goes_to = None;
        let is_free = |own: &usize| workers.iter().all(|other| other.goes_to != Some(*own));
        let free: Vec<usize> = (0..tiles).filter(is_free).collect();
        let number = (chance(0.0, 1.0) * free.len() as f64) as usize;
        let Some(&tile) = free.get(number).or(free.last()) else { break };
        let arrives = leaves + way;
        let is_young = stands[tile].grows.is_some_and(|[began, takes]| arrives < began + takes);
        let (fells, home) = if is_young {
            (None, arrives + half)
        } else if does == Does::Gathers {
            (Some(arrives + half), arrives + 2.0 * half + way)
        } else {
            let (cut, planted) = (arrives + half, arrives + 2.0 * half);
            let old = &mut stands[tile];
            old.cut = Some(Cut { at: cut, side: side(), falls: Falls::Of1800(felling) });
            old.cleared = Some(planted);
            lives.push(Stands { tile, is_stump: false, life: *old });
            let began = planted - chance(0.0, works.growing / 2.0);
            let takes = works.growing + chance(0.0, works.growing / 2.0);
            *old = Life {
                planted: Some(planted),
                grows: Some([began, takes]),
                ..Life::still(size(), LASTS)
            };
            (Some(cut), planted + way)
        };
        rounds.push(Round { worker, tile, leaves, arrives, works: fells, home });
        let rest = chance(felling.rest, works.pause.max(felling.rest));
        workers[worker] = Worker { next: home + rest, goes_to: Some(tile) };
    }
    let left = stands.into_iter().enumerate();
    lives.extend(left.map(|(tile, life)| Stands { tile, is_stump: false, life }));
    Grove::told_from_0(lives, rounds, LASTS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::figure::GONE;
    use anno_files::game::Game;

    #[test]
    fn placing_in_a_running_scene_and_reopening_it_keep_the_same_growth() {
        let story = |placed| {
            let life = Life {
                planted: Some(40_000.),
                grows: Some([30_000., 100_000.]),
                ..Life::still(1., f64::INFINITY)
            };
            let tree = Stands { tile: 0, is_stump: false, life };
            let story = Grove::told_from_0(vec![tree], Vec::new(), LASTS);
            on_scene_clock(story, placed).lives[0].life
        };
        let late = story(500.);
        assert_eq!(late.stands(500.), GONE);
        assert_eq!(late.stands(539.999), GONE);
        assert_eq!(late.stands(540.)[5], 0.1);
        assert_eq!(late.stands(560.), story(-60.).stands(0.));
        assert_eq!(late.stands(560.)[5], 0.3);
        assert_eq!(late.stands(630.)[5], 1.);
    }

    #[test]
    #[ignore = "needs the installed game: ANNO_1800"]
    fn a_tile_has_one_tree_at_a_time_and_a_felled_one_grows_again() {
        let game = Game::open(std::env::var("ANNO_1800").unwrap().as_ref()).unwrap();
        let felling = Felling::read(&game).unwrap();
        let works = Works { growing: 480_000.0, pause: 10_000.0, workers: 3, forestation: None };
        let own = of(150, 9.0, &works, felling, Does::Fells, &Dice::fixed("grove"));
        println!("{}; {} lives", own.told(), own.lives.len());
        assert!(own.lives.iter().filter(|own| own.life.is_moving()).count() > 60);
        own.each_tile_has_one(150);
        let round = own.rounds.iter().find(|own| own.works.is_some_and(|own| own > 0.0)).unwrap();
        let cut = round.works.unwrap();
        let falls =
            |own: &&Stands| own.tile == round.tile && own.life.cut.is_some_and(|own| own.at == cut);
        let life = own.lives.iter().find(falls).unwrap().life;
        // The way up of the tree, upright before and flat after 1.5 seconds.
        let up = |now: f64| life.stands(now / 1000.0)[5] / life.size;
        assert!((up(cut) - 1.0).abs() < 1e-9);
        assert!(up(cut + 700.0) < 0.95 && up(cut + 1500.0).abs() < 1e-6);
        assert_eq!(life.stands((cut + 5000.0) / 1000.0 + 0.001), GONE);
        let own = of(150, 9.0, &works, felling, Does::Gathers, &Dice::fixed("grove"));
        assert!(own.lives.len() == 150 && own.rounds.len() > 20);
        assert!(own.rounds.iter().all(|own| own.works.is_some()));
        let own = of(150, 9.0, &works, felling, Does::Fells, &Dice::fixed("grove"));
        assert!(own.on(round.tile, cut + 5000.0).unwrap().1 < 0.5);
        assert!(own.on(round.tile, cut + 400_000.0).unwrap().1 > 0.4);
    }
}
