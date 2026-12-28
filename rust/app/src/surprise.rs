//! A show for each object that is opened: another one each time, as cards that are drawn from a
//! shuffled pile, so that none comes again before all others had their turn.
use anno_crowd::hologram::STYLES;

use crate::dice::Dice;
use crate::planned;
use crate::show;

pub struct Surprises {
    dice: Dice,
    pile: Vec<&'static str>,
    last: Option<&'static str>,
}

impl Default for Surprises {
    fn default() -> Self {
        Self { dice: Dice::of("surprises"), pile: Vec::new(), last: None }
    }
}

impl Surprises {
    /// Plays the next one that *plays*; what it is called. None: this object has none.
    pub fn next(&mut self, mut plays: impl FnMut(&'static str) -> bool) -> Option<&'static str> {
        for _ in 0..2 * all().count() {
            let name = self.draws()?;
            if plays(name) {
                return Some(name);
            }
        }
        None
    }

    fn draws(&mut self) -> Option<&'static str> {
        if self.pile.is_empty() {
            self.pile = all().collect();
            for at in (1..self.pile.len()).rev() {
                self.pile.swap(at, self.dice.roll() as usize % (at + 1));
            }
            // The first of a new pile is not the last of the one before.
            if self.pile.last().copied() == self.last {
                self.pile.reverse();
            }
        }
        self.last = self.pile.pop();
        self.last
    }
}

fn all() -> impl Iterator<Item = &'static str> {
    let blueprints = planned::NAMES.into_iter();
    STYLES.iter().map(|own| own.name).chain(blueprints).chain(show::names())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_have_their_turn_before_one_comes_again() {
        let (mut own, many) = (Surprises::default(), all().count());
        let mut before = None;
        for _ in 0..20 {
            let mut names: Vec<_> = (0..many).filter_map(|_| own.next(|_| true)).collect();
            assert_ne!(names.first().copied(), before);
            before = names.last().copied();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), many);
        }
    }

    #[test]
    fn one_that_does_not_fit_is_left_out() {
        let mut own = Surprises::default();
        assert_eq!(own.next(|_| false), None);
        let wanted = STYLES[0].name;
        assert_eq!(own.next(|name| name == wanted), Some(wanted));
    }
}
