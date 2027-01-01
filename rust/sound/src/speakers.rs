//! The speakers that Windows has set up, and the ring in which Anno 1800 takes them to stand around who listens.
//!
//! Read in the exe on 2026-12-31. The engine of the sounds has three angles, 45, 90 and 135 degrees (`0x1598a3cb0` writes
//! them, `0x1598b27d0` takes them over), and `0x144a34b30` makes the ring of them: in front left and right at the first
//! one, the centre ahead. Side speakers stand at the second angle when there are others behind, at the third; alone they
//! stand half way between the two. Two speakers count once more behind, at the third angle, each on its own side. The
//! tables of channels (`0x145e5cf70`) go round in the same order. What finds it again: the three numbers, one after another.
//!
//! Anno 117 has its angles from code that was not read: NOT FOUND, so it plays on two.
use std::f64::consts::{PI, TAU};

/// As many channels as there can be.
pub const MOST: usize = 8;
/// One number for each channel, in the order in which Windows has them.
pub type Each = [f64; MOST];
/// A sample of all channels.
pub type Wide = [i16; MOST];

const LEFT: u32 = 0x1;
const RIGHT: u32 = 0x2;
const CENTRE: u32 = 0x4;
const LOW: u32 = 0x8;
const BACKS: [u32; 2] = [0x10, 0x20];
const SIDES: [u32; 2] = [0x200, 0x400];
pub const STEREO: u32 = LEFT | RIGHT;

/// The channels of the speakers: left before right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Speakers {
    /// As Windows names them, a bit each.
    pub mask: u32,
    pub front: [usize; 2],
    pub centre: Option<usize>,
    pub sides: Option<[usize; 2]>,
    /// Only beside `sides`: two speakers behind and none at the sides count as those.
    pub backs: Option<[usize; 2]>,
}

impl Default for Speakers {
    fn default() -> Self {
        Self { mask: STEREO, front: [0, 1], centre: None, sides: None, backs: None }
    }
}

/// The left and right speakers in front are the first two channels of every arrangement that is known.
pub fn in_front([left, right]: [i16; 2]) -> Wide {
    let mut own = Wide::default();
    (own[0], own[1]) = (left, right);
    own
}

/// A speaker of the ring: where it stands, 0 ahead and to the right more, and its channel.
pub type Stand = (f64, usize);

impl Speakers {
    /// None: an arrangement for which no rule was read.
    pub fn of(mask: u32) -> Option<Self> {
        let at = |bit: u32| (mask & bit != 0).then(|| (mask & (bit - 1)).count_ones() as usize);
        let two = |own: [u32; 2]| Some([at(own[0])?, at(own[1])?]);
        let known =
            [BACKS, SIDES].iter().flatten().fold(STEREO | CENTRE | LOW, |all, own| all | own);
        let is_even = [BACKS, SIDES]
            .iter()
            .all(|own| two(*own).is_some() || own.iter().all(|own| at(*own).is_none()));
        let front = two([LEFT, RIGHT]).filter(|_| mask & !known == 0 && is_even)?;
        let (sides, backs) = match (two(SIDES), two(BACKS)) {
            (None, backs) => (backs, None),
            own => own,
        };
        Some(Self { mask, front, centre: at(CENTRE), sides, backs })
    }

    pub fn count(&self) -> usize {
        self.mask.count_ones() as usize
    }

    /// All of them round from the left behind to the right behind; the second number says how many.
    pub fn ring(&self, angles: [f64; 3], has_centre: bool) -> ([Stand; MOST], usize) {
        let [near, side, far] = angles;
        let mut right: [Option<(f64, usize, usize)>; 3] = [None; 3];
        right[0] = Some((near, self.front[0], self.front[1]));
        match (self.sides, self.backs) {
            (Some(sides), Some(backs)) => {
                right[1] = Some((side, sides[0], sides[1]));
                right[2] = Some((far, backs[0], backs[1]));
            }
            (Some(sides), None) => right[1] = Some(((side + far) / 2.0, sides[0], sides[1])),
            (None, _) => right[1] = Some((far, self.front[0], self.front[1])),
        }
        let (mut all, mut many) = ([(0.0, 0); MOST], 0);
        let lefts = right.iter().rev().flatten().map(|own| (-own.0, own.1));
        let centre = self.centre.filter(|_| has_centre).map(|own| (0.0, own));
        let rights = right.iter().flatten().map(|own| (own.0, own.2));
        for own in lefts.chain(centre).chain(rights) {
            all[many] = own;
            many += 1;
        }
        (all, many)
    }
}

/// In how many directions a wide sound goes for each of its *channels* (0x144a35590): as many as a half turn has of the
/// smallest gap between two *angles*, and *more*, and then up to a multiple of four.
pub fn rays(angles: [f64; 3], channels: usize, more: f64) -> usize {
    let [near, side, far] = angles;
    let gap = near.min(side - near).min(far - side).min(TAU - 2.0 * far);
    ((PI / gap / channels as f64 + more) as usize).next_multiple_of(4)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANGLES: [f64; 3] = [PI / 4.0, PI / 2.0, 3.0 * PI / 4.0];

    fn round(mask: u32) -> Vec<(i32, usize)> {
        let (all, many) = Speakers::of(mask).unwrap().ring(ANGLES, true);
        all[..many].iter().map(|own| ((own.0.to_degrees() * 10.0).round() as i32, own.1)).collect()
    }

    #[test]
    fn the_speakers_stand_in_a_ring() {
        assert_eq!(round(STEREO), [(-1350, 0), (-450, 0), (450, 1), (1350, 1)]);
        let six = [(-1125, 4), (-450, 0), (0, 2), (450, 1), (1125, 5)];
        // With speakers at the sides or behind: the same. The fourth channel is the one for low tones.
        assert_eq!((round(0x60f), round(0x3f)), (six.to_vec(), six.to_vec()));
        let eight = [(-1350, 4), (-900, 6), (-450, 0), (0, 2), (450, 1), (900, 7), (1350, 5)];
        assert_eq!(round(0x63f), eight);
        assert_eq!(round(0x603), [(-1125, 2), (-450, 0), (450, 1), (1125, 3)]);
        assert_eq!(round(0x7), [(-1350, 0), (-450, 0), (0, 2), (450, 1), (1350, 1)]);
        // One alone, one behind in the middle: not known.
        assert!([0x4, 0x70f, 0x103, 0x13].iter().all(|own| Speakers::of(*own).is_none()));
    }

    #[test]
    fn so_many_directions() {
        assert_eq!([1, 2].map(|own| rays(ANGLES, own, 1.01)), [8, 4]);
    }
}
