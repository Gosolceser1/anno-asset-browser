//! What one does in the build mode and is heard then: turning, taking up, refusing. Each building
//! has lists of its own for that, by the action (`SoundEmitter/ConstructionSounds`).
//!
//! When the games play which, read again in both exes by the checks chat on 2026-12-30 (sound.md,
//! "Job 208"): refused is event 1 (Anno 1800 0x140b2f0d9, Anno 117 0x143505718), a move begun 2
//! (0x140b2ae72, 0x142fda061), given back 18 (0x140b2a78b; Anno 117 has none), turned a sound of
//! the whole game in Anno 1800 (0x140b42b40) and event 30 in Anno 117 (0x1434fd6e5), leaving 15 in
//! Anno 117 (0x143509a41). Setting down is told by the picture (`picture/set_down.rs`).
use std::time::Instant;

use anno_sound::happens::{What, Whose};

use crate::heard;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// It may not stand there.
    Refused,
    MoveBegun,
    /// The one that was moved stands where it was.
    GivenBack,
    Copied,
    Turned,
    /// What was in the hand is put away.
    Left,
    /// A building that stands there was clicked.
    Selected,
    /// A street was laid.
    Laid,
    /// One was begun, or got a point that it goes through; and that was taken back.
    Point,
    PointGone,
}

/// One of them, and where: x and z in the scene.
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub act: Act,
    pub whose: Whose,
    pub place: [f64; 2],
}

impl Act {
    /// None: `anno_sound` has no such list yet.
    fn what(self) -> Option<What> {
        match self {
            Self::Laid => Some(What::Built),
            _ => None,
        }
    }
}

impl Cue {
    /// Let it be heard now, on ground of that *level*.
    pub fn sounds(self, level: f64) {
        let Some(what) = self.act.what() else { return };
        let [x, z] = self.place;
        heard::happens(heard::Noise {
            number: 0,
            whose: Some(self.whose),
            what,
            place: [x, level, z],
            loud: 1.0,
            lasts: 0.0,
            at: Instant::now(),
        });
    }
}
