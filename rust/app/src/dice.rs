//! Which prop a container of Anno 1800 shows, or none. The game takes the address of the container
//! in memory, scrambled (0x141cbc9f0), so every number is as likely as any other and no file says
//! which one it is. Here each container has its number by its place in its model: it keeps that as
//! long as the program runs, as it does in the game while its building stands.
use std::cell::Cell;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher, RandomState};
use std::sync::OnceLock;

/// None: the same in every run.
static OF_THIS_RUN: OnceLock<Option<RandomState>> = OnceLock::new();

/// Two pictures of an object can be compared only when both have the same props. Before the first
/// roll.
pub fn same_in_every_run() {
    let _ = OF_THIS_RUN.set(None);
}

/// The numbers of the containers of one model, in the order in which it asks for them.
pub struct Dice {
    model: String,
    asked: Cell<u32>,
    /// The same numbers in every run.
    is_fixed: bool,
}

impl Dice {
    pub fn of(model: &str) -> Self {
        Self { model: model.to_lowercase(), asked: Cell::new(0), is_fixed: false }
    }

    /// For a file that is written: made again it has the same props and people, so that it can be
    /// compared with what became of it.
    pub fn fixed(model: &str) -> Self {
        Self { is_fixed: true, ..Self::of(model) }
    }

    pub fn roll(&self) -> u32 {
        let turn = self.asked.replace(self.asked.get() + 1);
        let of_this_run = OF_THIS_RUN.get_or_init(|| Some(RandomState::new()));
        let Some(of_this_run) = of_this_run.as_ref().filter(|_| !self.is_fixed) else {
            let own = BuildHasherDefault::<DefaultHasher>::default();
            return own.hash_one((&self.model, turn)) as u32;
        };
        of_this_run.hash_one((&self.model, turn)) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_keeps_its_numbers_and_they_differ_from_each_other() {
        let (one, again, other) = (Dice::of("a.cfg"), Dice::of("A.cfg"), Dice::of("b.cfg"));
        let rolls = |own: &Dice| (0..100).map(|_| own.roll()).collect::<Vec<_>>();
        let first = rolls(&one);
        assert_eq!(first, rolls(&again));
        assert_ne!(first, rolls(&other));
        let low = first.iter().filter(|&&own| own % 100 < 50).count();
        assert!((20..80).contains(&low), "{low} of 100 are below the middle");
    }
}
