//! From which side a sound comes: how loud each of its channels is left and right.
//!
//! Anno1800.exe 0x144a2ea60 makes two such tables and mixes them by the share of the place (0x144a2ed30): one from the
//! side that is set by hand (0x144a36fe0), one from where the sound is (0x144a38110). What has no place has the first
//! alone (0x144a2e890). Both are for two speakers here. For Anno 117 none of this is proven: its sounds stay as they are.
//!
//! The rays of one channel are four, INFERRED: 0x144a35590 rounds up to a multiple of four, by a number of the speakers
//! that protected code writes. With eight a side would differ by 0.006 in the mean and 0.08 at the most.
//!
//! How a ray is shared between left and right is the engine's rule for HEADPHONES (0x144a39304, when +0x54 of the output
//! is 1: 0x144a392fe). That we take it is a choice of ours: the start of the game sets 0, the rule for two speakers
//! (0x14401e7b5), nothing that can be read sets 1 (0x1449efad0 is never called), and the rule for speakers (0x144a33670)
//! needs the angles at which they stand. Protected code writes those: NOT FOUND. By that rule a sound from where a
//! speaker stands is on that side alone; by this one it is 6.6 dB louder there when it comes from 30 degrees.
use std::f64::consts::{FRAC_PI_2, PI};

use crate::code::Code;

/// To the right, up and ahead of the ear.
pub type Way = [f64; 3];

/// How loud the first and the second channel are on the left and on the right. One channel stands in a `Frame` twice, so
/// that its left lies in the first and its right in the second.
pub type Sides = [[f64; 2]; 2];

/// Every channel as it is.
pub const AS_IT_IS: Sides = [[1.0, 0.0], [0.0, 1.0]];

fn twice([left, right]: [f64; 2]) -> Sides {
    [[left, 0.0], [0.0, right]]
}

const RAYS: usize = 4;
pub const AHEAD: Way = [0.0, 0.0, 1.0];

/// The numbers of the exe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    /// What makes a part of percent.
    percent: f64,
    /// A side from -100 to 100 times the first and with the second is one from 0 to 1.
    hand: [f64; 2],
    /// One channel that no side is set for.
    even: f64,
    /// No ray counts as further behind than that where they are drawn together, and what is added to a sine under a line.
    least: f64,
    little: f64,
    /// The sine and the arc sine as the engine writes them: `Numbers::sine` and `Numbers::arc`.
    sine: [f64; 3],
    arc: [f64; 3],
    /// Of a ray by how far right it goes: times it, alone, and times its square.
    speakers: [f64; 3],
    /// How the game turns all that sounds: its right, its up and its ahead, as the picture has the axes.
    turned: [Way; 3],
}

impl Numbers {
    pub fn read(code: &Code) -> Result<Self, String> {
        let hand = code
            .piece(0x144A2E980, "f30f1015????????0f57fff3440f1086000100004c8bf0f30f101d????????")?;
        let hand = code.floats(&hand, [4, 27])?.map(f64::from);
        // mov dword ptr [rsi], number; mov edx, edi; mov dword ptr [rsi+4], the same.
        let even = code.number(0x144A38040, "c706????????8bd7c74604????????418bce")?;
        let by = code.float(0x144A38FE5, "f3440f1015????????450f57c9410f2ff1")?;
        let more = code.piece(0x144A3922B, "f30f103d????????ffc9f3440f1005????????8bd6")?;
        let [alone, by_square] = code.floats(&more, [4, 15])?.map(f64::from);
        let sine = "f30f5915????????0f5405????????0fc6ff00f30f59c2";
        let end = code.piece(0x144A333EA, "f30f5915????????f30f58d3f30f5815????????f30f5ec2")?;
        let [bend, little] = code.floats(&end, [4, 16])?.map(f64::from);
        let arc = code.piece(
            0x144A330D9,
            "0f280d????????0f55d80f56da0f28c30f59c30f59c80f580d????????0f59c80f580d????????0f59cb",
        )?;
        Ok(Self {
            percent: code.float(0x144A3829E, "f3440f1005????????f3410f59f081fa00020000")?,
            hand,
            even: f32::from_bits(even as u32).into(),
            least: code.float(0x144A334C4, "440f5f05????????0f59d3440f58442410")?,
            little,
            sine: [
                code.float(0x144A33292, "f30f591d????????0fc6c0000f29442430f30f104004")?,
                code.float(0x144A3338A, sine)?,
                bend,
            ],
            arc: code.floats(&arc, [3, 25, 35])?.map(f64::from),
            speakers: [by, alone, by_square],
            turned: turned(code)?,
        })
    }

    /// Where a point *beside* what sounds is in the picture, seen from there: a path of the banks counts to its right, up
    /// and ahead (0x1449f3692).
    pub fn beside(&self, own: Way) -> Way {
        [0, 1, 2].map(|axis| (0..3).map(|one| own[one] * self.turned[one][axis]).sum())
    }

    /// The same three axes for an ear with those *axes*.
    pub fn turned(&self, axes: [Way; 3]) -> [Way; 3] {
        self.turned.map(|own| axes.map(|axis| dot(own, axis)))
    }

    /// Those tables mixed. *across*: the side set by hand. *share*, *width*, *focus*: percent.
    pub fn sides(&self, own: &Heard) -> Sides {
        let set = self.set(own);
        let Some(from) = &own.from else { return set };
        let share = own.share * self.percent;
        if share >= 1.0 && from.counts {
            return self.placed(own, from);
        }
        let placed = if from.counts { self.placed(own, from) } else { set };
        [0, 1].map(|one| [0, 1].map(|to| share * placed[one][to] + (1.0 - share) * set[one][to]))
    }

    /// The side that is set by hand (0x144a37310).
    fn set(&self, own: &Heard) -> Sides {
        let right = (own.across * self.hand[0] + self.hand[1]).clamp(0.0, 1.0);
        let sides = [(1.0 - right).sqrt(), right.sqrt()];
        match (own.is_panned, own.is_mono) {
            // Two channels keep their sides, each as loud as its own (0x144a37b3a).
            (true, _) => twice(sides),
            (false, true) => twice([self.even; 2]),
            // The table 0x144f7c470.
            (false, false) => AS_IT_IS,
        }
    }

    /// By where it is (0x144a38f5d to 0x144a39516).
    fn placed(&self, own: &Heard, from: &From) -> Sides {
        let channels = if own.is_mono { 1 } else { 2 };
        let to = one_long(from.way).unwrap_or(AHEAD);
        let width = own.width * self.percent;
        let all = [0, 1].map(|channel| {
            if width <= 0.0 {
                return self.speaker(to).map(f64::sqrt);
            }
            let mut sum = [0.0; 2];
            for ray in 0..RAYS {
                let step = PI / (channels * RAYS) as f64;
                let angle = step * (RAYS as f64 - 1.0 - 2.0 * ray as f64);
                let ray = [angle.sin(), 0.0, angle.cos()];
                let left = 1.0 - own.focus * self.percent;
                let ray = if left == 1.0 { ray } else { self.drawn(ray, AHEAD, left) };
                // One channel is ahead of what sounds, two are at its sides (the table 0x144f7cc74).
                let ray = match (channels, channel) {
                    (1, _) => ray,
                    (_, 0) => [-ray[2], ray[1], ray[0]],
                    _ => [ray[2], ray[1], -ray[0]],
                };
                let ray = from.turned.map_or(ray, |own| {
                    [0, 1, 2].map(|axis| (0..3).map(|one| ray[one] * own[one][axis]).sum())
                });
                let found = self.speaker(self.drawn(ray, to, width));
                (0..2).for_each(|side| sum[side] += found[side]);
            }
            sum.map(|own| (own / RAYS as f64).sqrt())
        });
        if own.is_mono { twice(all[0]) } else { all }
    }

    /// A sine up to half a turn (0x144a33275 to 0x144a333f2).
    fn sine(&self, own: f64) -> f64 {
        let [first, second, bend] = self.sine;
        let near = own * first - own.abs() * (own * second);
        (near.abs() * near - near) * bend + near
    }

    /// The angle to a sine; at 1 it is 0.12 short of a right one (0x144a330d9 to 0x144a33100).
    fn arc(&self, own: f64) -> f64 {
        let square = own * own;
        ((self.arc[0] * square + self.arc[1]) * square + self.arc[2]) * own
    }

    /// *ray*, drawn toward *to* so that a *part* of the way is left. Up to a half at 0x144a33260 and 0x144a32d00, above it
    /// at 0x144a32e60 and 0x144a32ae0.
    fn drawn(&self, ray: Way, to: Way, part: f64) -> Way {
        let along = dot(ray, to);
        let beside = [0, 1, 2].map(|axis| ray[axis] - along * to[axis]);
        if part > 0.5 {
            let (far, whole) = (dot(beside, beside), along.clamp(-1.0, 1.0));
            // What goes straight there or straight away from it does so.
            let whole = if far > self.little { whole } else { whole.signum() };
            let up = (self.arc(whole) * part + (1.0 - part) * FRAC_PI_2).sin();
            let left = 1.0 - up * up;
            let scale = left / (left * far).max(self.little).sqrt();
            return [0, 1, 2].map(|axis| beside[axis] * scale + up * to[axis]);
        }
        let along = along.max(self.least) + 1.0 / (self.sine(part * PI) + self.little);
        one_long([0, 1, 2].map(|axis| beside[axis] + along * to[axis])).unwrap_or(to)
    }

    /// What a ray gives left and right, as squares (0x144a39304 to 0x144a39345).
    fn speaker(&self, ray: Way) -> [f64; 2] {
        let [by, alone, by_square] = self.speakers;
        let right = (by * ray[0] + alone - by_square * ray[0] * ray[0]).powi(2);
        [(1.0 - right).max(0.0), right]
    }
}

/// The game never tells how an object is turned: 0x1440206f0, which all of them go through, says each time that ahead is
/// (0, 1, 0), so up, and that its up is (0, 0, 1).
fn turned(code: &Code) -> Result<[Way; 3], String> {
    let own = "0f280d????????f30f114424400f57c00f114c2420f30f100d????????f30f11442430f30f114c2434";
    let own = code.piece(0x144020722, own)?;
    let [ahead @ .., first] = code.four(&own, 3)?.map(f64::from);
    let up = [first, 0.0, code.floats(&own, [25])?[0].into()];
    // Up times ahead, as for the ear (0x144a30f60).
    let right = [
        up[1] * ahead[2] - up[2] * ahead[1],
        up[2] * ahead[0] - up[0] * ahead[2],
        up[0] * ahead[1] - up[1] * ahead[0],
    ];
    // The picture of Anno 1800 has x the other way round.
    Ok([right, up, ahead].map(|[x, y, z]| [-x, y, z]))
}

pub fn dot(one: Way, other: Way) -> f64 {
    (0..3).map(|axis| one[axis] * other[axis]).sum()
}

fn one_long(own: Way) -> Option<Way> {
    let long = dot(own, own).sqrt();
    (long > 0.0).then(|| own.map(|own| own / long))
}

/// Where a sound comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct From {
    pub way: Way,
    /// How what sounds is turned: its right, its up and its ahead for the ear. None: as the ear.
    pub turned: Option<[Way; 3]>,
    /// Where it goes to, for the ear.
    pub ahead: Way,
    /// Its sides go by the place, not only its loudness.
    pub counts: bool,
}

/// What the ear hears of one sound now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    pub is_mono: bool,
    pub is_panned: bool,
    /// Set by hand, -100 left to 100 right.
    pub across: f64,
    /// Percent.
    pub share: f64,
    pub width: f64,
    pub focus: f64,
    /// None: it has no place.
    pub from: Option<From>,
}

#[cfg(test)]
pub(crate) mod tests {
    use std::f64::consts::FRAC_1_SQRT_2;

    use super::*;

    /// What the exe says.
    pub fn numbers() -> Numbers {
        Numbers {
            percent: 0.01,
            hand: [0.005, 0.5],
            even: 0.5_f64.sqrt(),
            least: -0.999,
            little: 1e-4,
            sine: [4.0 / PI, 4.0 / (PI * PI), 0.225],
            arc: [0.719088018, -0.35786, 1.08586502],
            speakers: [0.5, 0.707106769, 0.207106769],
            turned: [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
        }
    }

    impl Numbers {
        /// The most that one of them differs from the one of *other*.
        pub fn furthest(&self, other: &Self) -> f64 {
            let all = |own: &Self| {
                let single = [own.percent, own.even, own.least, own.little];
                let more = own.hand.iter().chain(&own.sine).chain(&own.arc).chain(&own.speakers);
                let more = more.chain(own.turned.iter().flatten());
                single.iter().chain(more).copied().collect::<Vec<_>>()
            };
            all(self)
                .iter()
                .zip(all(other))
                .map(|(one, other)| (one - other).abs())
                .fold(0.0, f64::max)
        }
    }

    fn heard(way: Way) -> Heard {
        let from = Some(From { way, turned: None, ahead: AHEAD, counts: true });
        Heard {
            is_mono: true,
            is_panned: true,
            across: 0.0,
            share: 100.0,
            width: 0.0,
            focus: 0.0,
            from,
        }
    }

    /// Left and right of one channel.
    fn one(own: Sides) -> [f64; 2] {
        assert_eq!([own[0][1], own[1][0]], [0.0; 2]);
        [own[0][0], own[1][1]]
    }

    fn near(one: f64, other: f64, most: f64) -> bool {
        (one - other).abs() < most
    }

    fn power(own: [f64; 2]) -> f64 {
        own[0] * own[0] + own[1] * own[1]
    }

    #[test]
    fn a_sound_comes_from_its_side() {
        let own = numbers();
        let ahead = one(own.sides(&heard([0.0, 0.0, 9.0])));
        assert!(near(ahead[0], FRAC_1_SQRT_2, 1e-4) && near(ahead[1], FRAC_1_SQRT_2, 1e-4));
        let right = one(own.sides(&heard([4.0, 0.0, 0.0])));
        assert!(right[0] < 1e-3 && near(right[1], 1.0, 1e-6));
        let left = one(own.sides(&heard([-4.0, 0.0, 0.0])));
        assert!(near(left[0], 1.0, 1e-6) && left[1] < 1e-3);
        // Behind is as ahead: two speakers cannot tell them apart.
        assert_eq!(own.sides(&heard([1.0, 0.0, -2.0])), own.sides(&heard([1.0, 0.0, 2.0])));
        // At the ear itself it is ahead.
        assert_eq!(one(own.sides(&heard([0.0; 3]))), ahead);
    }

    #[test]
    fn a_wide_sound_is_on_both_sides() {
        let own = numbers();
        let share = |width| {
            let found = one(own.sides(&Heard { width, ..heard([4.0, 0.0, 0.0]) }));
            assert!(near(power(found), 1.0, 0.03), "{width}: {found:?}");
            found[1] - found[0]
        };
        let all = [0.0, 10.0, 25.0, 50.0, 75.0, 100.0].map(share);
        assert!(all.windows(2).all(|own| own[0] > own[1]), "{all:?}");
        assert!(all[0] > 0.99 && all[5].abs() < 0.12, "{all:?}");
    }

    #[test]
    fn two_channels_keep_their_sides() {
        let own = numbers();
        let ahead = |width, focus| {
            own.sides(&Heard { is_mono: false, width, focus, ..heard([0.0, 0.0, 5.0]) })
        };
        let [left, right] = ahead(100.0, 0.0);
        assert!(
            left[0] > 0.85 && right[1] > 0.85 && near(left[0], right[1], 0.01),
            "{left:?} {right:?}"
        );
        // What the engine makes of a ray is not the same on both sides: 0.934 here and 0.928 there.
        assert!(near(left[0], 0.934, 1e-3) && near(right[1], 0.928, 1e-3));
        // A narrow one comes from one place, and drawn together it is further out.
        let [narrow, _] = ahead(0.0, 0.0);
        assert!(near(narrow[0], narrow[1], 1e-4));
        assert!(ahead(100.0, 60.0)[0][0] > left[0]);
    }

    #[test]
    fn the_set_side_counts_for_the_rest() {
        let own = numbers();
        let flat = |is_mono, is_panned, across| {
            own.sides(&Heard { from: None, is_mono, is_panned, across, ..heard([0.0; 3]) })
        };
        let quarter = one(flat(true, true, -50.0));
        assert!(near(quarter[0], 0.75_f64.sqrt(), 1e-9) && near(quarter[1], 0.5, 1e-9));
        assert_eq!(flat(false, false, -50.0), AS_IT_IS);
        assert!(near(flat(false, true, 0.0)[1][1], FRAC_1_SQRT_2, 1e-4));
        assert_eq!(one(flat(true, false, 100.0)), [numbers().even; 2]);
        let half = one(own.sides(&Heard { share: 50.0, across: -100.0, ..heard([4.0, 0.0, 0.0]) }));
        assert!(near(half[0], 0.5, 1e-3) && near(half[1], 0.5, 1e-3));
    }
}
