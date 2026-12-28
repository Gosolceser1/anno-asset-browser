//! Who is looked at in this picture. What moves is asked for its place, and that takes time: only so many have their
//! turn in one picture. The viewer's own way to save time; the games ask all.
use std::ops::Range;

const AT_ONCE: usize = 8; // in so many pictures all are looked at once

pub struct InTurn {
    /// Whose turn it is; None: nobody was looked at yet, and all are in the first picture.
    next: Option<usize>,
    /// The second of the last picture.
    second: f64,
}

impl Default for InTurn {
    fn default() -> Self {
        Self { next: None, second: f64::NAN }
    }
}

impl InTurn {
    /// Who of *all* is looked at in the picture of that *second*. While it stays the same one all are, for there may be
    /// no further picture that gives the others their turn.
    pub fn takes(&mut self, all: usize, second: f64) -> Range<usize> {
        let is_held = std::mem::replace(&mut self.second, second) == second;
        let Some(next) = self.next.filter(|_| !is_held) else {
            self.next = Some(0);
            return 0..all;
        };
        let first = if next < all { next } else { 0 };
        let end = (first + all.div_ceil(AT_ONCE)).min(all);
        self.next = Some(end);
        first..end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_get_their_turn() {
        let mut own = InTurn::default();
        let seen: Vec<_> = (0..7).map(|second| own.takes(9, f64::from(second))).collect();
        assert_eq!(seen, [0..9, 0..2, 2..4, 4..6, 6..8, 8..9, 0..2]);
        let seen = [6.0, 6.0, 7.0].map(|second| own.takes(9, second));
        assert_eq!(seen, [0..9, 0..9, 0..2]);
    }
}
