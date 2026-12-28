//! How far the mouse wheel turned, in lines: a touchpad or a fine wheel turns less than a line at
//! a time, and what is left over counts for the next one.

use std::cell::Cell;

/// What Windows tells of one notch of a usual wheel (WHEEL_DELTA), and the lines that it moves.
const NOTCH: i32 = 120;
pub const LINES: i32 = 3;

#[derive(Default)]
pub struct Wheel {
    rest: Cell<i32>,
}

impl Wheel {
    /// *word*: of the message. The lines, up is more than 0; often none.
    pub fn turns(&self, word: usize) -> isize {
        let by = i32::from((word >> 16) as u16 as i16);
        let rest = self.rest.get();
        // The other way: what was left over is no longer meant.
        let all = if rest.signum() * by.signum() < 0 { by } else { rest + by };
        let line = NOTCH / LINES;
        self.rest.set(all % line);
        (all / line) as isize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(by: i16) -> usize {
        usize::from(by as u16) << 16
    }

    #[test]
    fn small_steps_add_up_and_a_notch_is_three_lines() {
        let own = Wheel::default();
        assert_eq!([120, -120, 240].map(|by| own.turns(word(by))), [3, -3, 6]);
        assert_eq!([15, 15, 15, 15, 15, 15].map(|by| own.turns(word(by))), [0, 0, 1, 0, 0, 1]);
        // 10 are left over. The other way it begins anew.
        assert_eq!([20, -30, -10].map(|by| own.turns(word(by))), [0, 0, -1]);
    }
}
