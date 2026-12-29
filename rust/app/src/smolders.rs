//! The smoke that the game lets rise from the ruin of an object (`as_ruin::smokes`), over the
//! heap that a show leaves of it: from its last landing until the pieces go home. How many, which
//! and where the game says; that it comes in a show, and how it goes, is our own. An object
//! whose asset names no such smoke has none here either.
use anno_effects::home::soft;
use anno_effects::shape::Block;
use anno_files::daylight::Hour;
use anno_files::game::Game;
use anno_files::mounts::Mount;
use anno_render::gl::Gl;
use anno_render::matrix::Matrix;
use anno_render::particles::{Particles, Stands};

use crate::as_ruin;
use crate::dice::Dice;
use crate::explosions::Kind;
use crate::flung::Flights;
use crate::model::is_mirrored;
use crate::pieces::Pieces;
use crate::smoke::Around;
use crate::window::say;

/// So often the dice are thrown for places on the heap, and so high what makes one is at least, of
/// the highest piece.
const THROWS: usize = 24;
const HEAP: f64 = 0.4;

/// It is gone when so much of the way home is over: nothing burns under what stands again.
const GONE: f64 = 0.35;

pub struct Smolders {
    /// Each file of them once, and where it rises.
    kinds: Vec<(Kind, Vec<Matrix>)>,
    /// Where the same dice could have put them as well.
    others: Vec<Matrix>,
}

impl Smolders {
    /// None: what is left of the file *cfg* does not smoke.
    pub fn read(game: &Game, cfg: &str) -> Option<Self> {
        let dice = Dice::of(&format!("{cfg} smolders"));
        let mut places: Vec<(String, Vec<Matrix>)> = Vec::new();
        let seen = |own: &Mount| {
            let matrix = own.place.matrix();
            if is_mirrored(game.which) { mirrored(matrix) } else { matrix }
        };
        let throws = || as_ruin::smokes(cfg, game, &|| dice.roll());
        for own in throws() {
            let matrix = seen(&own);
            match places.iter_mut().find(|one| one.0 == own.cfg) {
                Some(one) => one.1.push(matrix),
                None => places.push((own.cfg, vec![matrix])),
            }
        }
        if places.is_empty() {
            return None;
        }
        let others = (0..THROWS).flat_map(|_| throws()).map(|own| seen(&own)).collect();
        let tells = |why: &String| say(&format!("NOT DRAWN: the smoke of a heap: {why}"));
        let read = |(cfg, places): (String, Vec<Matrix>)| {
            Some((Kind::read(&cfg, game).inspect_err(tells).ok()?, places))
        };
        let kinds: Vec<_> = places.into_iter().filter_map(read).collect();
        (!kinds.is_empty()).then_some(Self { kinds, others })
    }

    /// The game lets it rise anywhere on the ground plan, also from the empty part of a quay. That
    /// is right for a ruin that stands; what falls down makes a heap where the high *pieces* are.
    pub fn rises_from(&mut self, pieces: &Pieces) {
        let heap = pieces.high(HEAP);
        let mut others =
            std::mem::take(&mut self.others).into_iter().filter(|own| is_on(&heap, own));
        for place in self.kinds.iter_mut().flat_map(|own| &mut own.1) {
            if !is_on(&heap, place)
                && let Some(other) = others.next()
            {
                *place = other;
            }
        }
    }

    /// Bring them to the card.
    pub fn add(&mut self, gl: &Gl, (to, flights): (&mut Particles, &mut Flights)) {
        self.kinds.iter_mut().for_each(|own| own.0.add(gl, (to, flights)));
    }

    /// What is seen of it so many *seconds* after the last landing, the share *home* of the way
    /// home over.
    pub fn now(&mut self, seconds: f64, home: f64) -> Vec<Stands> {
        let left = left(home);
        if left <= 0.0 {
            return Vec::new();
        }
        let hour = Hour::plain(false);
        let around = Around { now: seconds, hour: &hour, wind: None, cut: None, rises: None };
        let mut found = Vec::new();
        for (kind, places) in &mut self.kinds {
            for matrix in places.iter() {
                found.extend(kind.now(&around, matrix, left));
            }
        }
        found
    }
}

/// Whether that *place* is on the plan of one of these blocks.
fn is_on(heap: &[Block], place: &Matrix) -> bool {
    let at = [f64::from(place[12]), f64::from(place[14])];
    heap.iter().any(|own| {
        [0, 2].iter().zip(at).all(|(&axis, at)| (own.low[axis]..=own.high[axis]).contains(&at))
    })
}

/// How much of it is left on the way home.
fn left(home: f64) -> f64 {
    1.0 - soft((home / GONE).clamp(0.0, 1.0))
}

/// The same place where the viewer has x the other way round.
fn mirrored(mut own: Matrix) -> Matrix {
    // S * M * S with S = diag(-1, 1, 1, 1): what is in it is mirrored already.
    for at in [1, 2, 3, 4, 8, 12] {
        own[at] = -own[at];
    }
    own
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn it_is_gone_before_the_pieces_are_home() {
        assert_eq!(left(0.0), 1.0);
        assert!((0.1..0.9).contains(&left(0.5 * GONE)));
        assert_eq!((left(GONE), left(1.0)), (0.0, 0.0));
    }

    #[test]
    fn a_place_is_on_the_heap_or_beside_it() {
        let heap = [Block { low: [1.0, 0.0, 1.0], high: [3.0, 5.0, 2.0] }];
        let at = |x, z| {
            let mut own = [0.0; 16];
            (own[12], own[14]) = (x, z);
            own
        };
        assert!(is_on(&heap, &at(2.0, 1.5)));
        assert!(!is_on(&heap, &at(2.0, 2.5)) && !is_on(&heap, &at(0.5, 1.5)));
        assert!(!is_on(&[], &at(2.0, 1.5)));
    }

    #[test]
    fn a_mirrored_place_is_on_the_other_side_and_turned_the_other_way() {
        let mut own = [0.0; 16];
        for at in [0, 5, 10, 15] {
            own[at] = 1.0;
        }
        (own[0], own[10]) = (0.8, 0.8);
        (own[2], own[8]) = (-0.6, 0.6);
        (own[12], own[14]) = (3.0, 4.0);
        let found = mirrored(own);
        assert_eq!((found[12], found[14]), (-3.0, 4.0));
        assert_eq!((found[0], found[2], found[8], found[10]), (0.8, 0.6, -0.6, 0.8));
        assert_eq!(mirrored(found), own);
    }

    /// Reads the installed games.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn the_smoke_of_every_ruin_can_be_drawn() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(Path::new(folder)).unwrap();
            let (mut has, mut none, mut most) = (0, Vec::new(), 0);
            let ruins = game.ruins().unwrap();
            for (cfg, ruin) in ruins.iter().filter(|own| !own.1.smokes.is_empty()) {
                match Smolders::read(&game, cfg) {
                    Some(own) => {
                        has += 1;
                        most = most.max(own.kinds.iter().map(|own| own.1.len()).sum::<usize>());
                    }
                    None if ruin.count[0] > 0 => none.push(cfg),
                    None => {}
                }
            }
            println!(
                "SMOLDERS {:?}: {has} smoke, at most {most} at once; not: {none:?}",
                game.which
            );
            assert!(has > 0);
        }
    }
}
