//! From which side a sound comes: how loud each of its channels is on each speaker.
//!
//! Anno1800.exe 0x144a2ea60 makes two such tables and mixes them by the share of the place (0x144a2ed30): one from the
//! side that is set by hand (0x144a36fe0), one from where the sound is (0x144a38110). What has no place has the first
//! alone (0x144a2e890). For Anno 117 none of this is proven: its sounds stay as they are.
//!
//! A direction is shared between the two speakers it goes between (0x144a33670), the engine's rule for loudspeakers: the
//! start of the game sets 0 at +0x54 of the output (0x1598abac0, 0x14401e7b5), and only 1 there asks for the other rule,
//! for headphones (0x144a392fe). Until 2026-12-31 ours was that other one.
use std::f64::consts::{FRAC_PI_2, PI};

use crate::code::Code;
use crate::speakers::{self, Each, MOST, Speakers};

/// To the right, up and ahead of the ear.
pub type Way = [f64; 3];

/// How loud the first and the second channel are on each speaker. One channel stands in a `Frame` twice, so that only its
/// first counts.
pub type Sides = [Each; 2];

const NOTHING: Each = [0.0; MOST];

/// Two channels as they are; one of Anno 117 is on both sides so.
pub const AS_IT_IS: Sides = {
    let mut own = [NOTHING; 2];
    (own[0][0], own[1][1]) = (1.0, 1.0);
    own
};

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
    /// At which angles the speakers stand, as arcs.
    angles: [f64; 3],
    /// What is added before the directions of a wide sound are counted.
    more: f64,
    /// What each share of two neighbours has at least.
    shared: f64,
    /// With speakers at the sides and behind: of the way from behind to the front, 0 to 1, times the first and less one is
    /// in front, and the second less that is behind, each times the third.
    layers: [f64; 3],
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
        // mov dword ptr [rdx], number; mov dword ptr [rdx+4], number; mov dword ptr [rdx+8], number.
        let angles = "c702????????c74204????????c74208????????41c700????????c3";
        let angles = code.piece(0x1598A3CB0, angles)?;
        let angles =
            [2, 9, 16].map(|at| f64::from(f32::from_bits(angles.long(at) as u32)).to_radians());
        let layers = code.piece(0x144A3C62E, "f30f590d????????f30f1025????????")?;
        let [four, three] = code.floats(&layers, [4, 12])?.map(f64::from);
        let third = code.float(0x144A3C65F, "f30f5925????????f30f591d????????")?;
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
            angles,
            more: code.float(0x144A355DA, "0f28c6f30f59c1f30f5805????????f3480f2cf0")?,
            shared: code.float(0x144A33706, "f30f580d????????f30f581d????????f30f59c9")?,
            layers: [four, three, third],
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

    /// Those tables mixed. *across*, *along*: the side set by hand. *share*, *width*, *focus*, *centre*: percent.
    pub fn sides(&self, own: &Heard, on: &Speakers) -> Sides {
        let set = self.set(own, on);
        let Some(from) = &own.from else { return set };
        let share = own.share * self.percent;
        if share >= 1.0 && from.counts {
            return self.placed(own, from, on);
        }
        let placed = if from.counts { self.placed(own, from, on) } else { set };
        std::array::from_fn(|one| {
            std::array::from_fn(|to| share * placed[one][to] + (1.0 - share) * set[one][to])
        })
    }

    /// The side that is set by hand (0x144a37310). With x from left to right, y from behind to the front and c the share of
    /// the centre, each 0 to 1, the squares of how loud it is are, for one channel:
    /// - in front, times what the front has: right r = (1 - c) x up to the middle and (x - 1) c + x after it, centre
    ///   2 c min(x, 1 - x), left the rest of 1;
    /// - at the sides and behind, times what they have: right x, left 1 - x.
    ///
    /// What they have: two speakers are all in front. With speakers at the sides only, the front has y and they 1 - y
    /// (0x144a3c4b0). With others behind, the front has (4 y - 1) / 3 and those behind (3 - 4 y) / 3, neither below 0, and
    /// the sides the rest (0x144a3c620). Of two channels the first is left only and the second right only, without a centre.
    fn set(&self, own: &Heard, on: &Speakers) -> Sides {
        let centre = own.centre * self.percent;
        let mut all = [NOTHING; 2];
        if !own.is_panned {
            if !own.is_mono {
                // The tables from 0x144f7c470 on.
                (all[0][on.front[0]], all[1][on.front[1]]) = (1.0, 1.0);
                return all;
            }
            // 0x144a38040. The centre has its part only where there are just the three in front (0x144a38021).
            let middle = on.centre.filter(|_| on.sides.is_none());
            let each = middle.map_or(self.even, |_| ((1.0 - centre) / 2.0).sqrt());
            on.front.iter().for_each(|&to| all[0][to] = each);
            middle.iter().for_each(|&to| all[0][to] = centre.sqrt());
            return all;
        }
        let part = |own: f64| (own * self.hand[0] + self.hand[1]).clamp(0.0, 1.0);
        let (x, y) = (part(own.across), part(own.along));
        let [four, three, third] = self.layers;
        let front = match (on.sides, on.backs) {
            (None, _) => 1.0,
            (_, None) => y,
            _ => ((y * four - 1.0) * third).max(0.0),
        };
        let back = on.backs.map_or(0.0, |_| ((three - y * four) * third).max(0.0));
        let right = match on.centre {
            Some(_) if own.is_mono && x > 0.5 => (x - 1.0) * centre + x,
            Some(_) if own.is_mono => (1.0 - centre) * x,
            _ => x,
        };
        let middle = match on.centre {
            Some(_) if own.is_mono => 2.0 * centre * x.min(1.0 - x),
            _ => 0.0,
        };
        let second = usize::from(!own.is_mono);
        let mut sets = |to: [usize; 2], left: f64, right: f64| {
            (all[0][to[0]], all[second][to[1]]) = (left.max(0.0).sqrt(), right.max(0.0).sqrt());
        };
        sets(on.front, (1.0 - right - middle) * front, right * front);
        on.sides
            .iter()
            .for_each(|&to| sets(to, (1.0 - x) * (1.0 - front - back), x * (1.0 - front - back)));
        on.backs.iter().for_each(|&to| sets(to, (1.0 - x) * back, x * back));
        on.centre.iter().for_each(|&to| all[0][to] = (middle * front).sqrt());
        all
    }

    /// By where it is (0x144a38f5d to 0x144a39516): the mean of what its rays give each speaker, and the root of that.
    /// With a centre speaker and less than all of its share, that share goes round the ring with it and the rest without.
    fn placed(&self, own: &Heard, from: &From, on: &Speakers) -> Sides {
        let channels = if own.is_mono { 1 } else { 2 };
        let to = one_long(from.way).unwrap_or(AHEAD);
        let width = own.width * self.percent;
        let many = if width <= 0.0 { 1 } else { speakers::rays(self.angles, channels, self.more) };
        let share = own.centre * self.percent;
        let rings = match on.centre {
            Some(_) if share < 1.0 => [
                Some((Ring::new(self, on, true), share)),
                Some((Ring::new(self, on, false), 1.0 - share)),
            ],
            _ => [Some((Ring::new(self, on, true), 1.0)), None],
        };
        let mut all = [NOTHING; 2];
        for (channel, all) in all.iter_mut().enumerate().take(channels) {
            for ray in 0..many {
                let ray = match width <= 0.0 {
                    true => to,
                    false => self.ray(own, from, to, [ray, many], [channel, channels]),
                };
                rings
                    .iter()
                    .flatten()
                    .for_each(|(ring, share)| ring.shares(ray, *share, self.shared, all));
            }
            all.iter_mut().for_each(|own| *own = (*own / many as f64).sqrt());
        }
        // So narrow, both channels come from there, each with its part of it.
        if width <= 0.0 && channels == 2 {
            all[1] = all[0];
        }
        all
    }

    /// One of the rays of a wide sound, *number* and how many, for a *channel* and how many there are.
    fn ray(
        &self,
        own: &Heard,
        from: &From,
        to: Way,
        number: [usize; 2],
        channel: [usize; 2],
    ) -> Way {
        let step = PI / (channel[1] * number[1]) as f64;
        let angle = step * (number[1] as f64 - 1.0 - 2.0 * number[0] as f64);
        let ray = [angle.sin(), 0.0, angle.cos()];
        let left = 1.0 - own.focus * self.percent;
        let ray = if left == 1.0 { ray } else { self.drawn(ray, AHEAD, left) };
        // One channel is ahead of what sounds, two are at its sides (the table 0x144f7cc74).
        let ray = match (channel[1], channel[0]) {
            (1, _) => ray,
            (_, 0) => [-ray[2], ray[1], ray[0]],
            _ => [ray[2], ray[1], -ray[0]],
        };
        let ray = from.turned.map_or(ray, |own| {
            [0, 1, 2].map(|axis| (0..3).map(|one| ray[one] * own[one][axis]).sum())
        });
        self.drawn(ray, to, own.width * self.percent)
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
}

/// What two neighbours of the ring make of a direction, and their channels.
type Pair = ([f64; 4], [usize; 2]);

/// The speakers as `0x144a34b30` has them: for the neighbours (x, z) and (x', z') with D = x z' - z x' the four numbers
/// z' / D, -x' / D, -z / D and x / D. The first two with a direction give 1 at the one speaker and 0 at the other, the last
/// two the other way round.
struct Ring([Pair; MOST], usize);

impl Ring {
    fn new(numbers: &Numbers, on: &Speakers, has_centre: bool) -> Self {
        let (all, many) = on.ring(numbers.angles, has_centre);
        let pair = |at: usize| {
            let ((one, first), (other, second)) = (all[at % many], all[(at + 1) % many]);
            let [(x, z), (x2, z2)] = [one, other].map(f64::sin_cos);
            let whole = x * z2 - z * x2;
            ([z2 / whole, -x2 / whole, -z / whole, x / whole], [first, second])
        };
        Self(std::array::from_fn(pair), many)
    }

    /// 0x144a33670: the first neighbours between which *ray* goes share *whole* by the squares of both.
    fn shares(&self, ray: Way, whole: f64, least: f64, to: &mut Each) {
        let parts = |own: &Pair| {
            let [a, b, c, d] = own.0;
            [ray[0] * a + ray[2] * b, ray[0] * c + ray[2] * d]
        };
        let all = &self.0[..self.1];
        // Where it goes right through a speaker, rounding can leave it outside on both sides: then the nearest.
        let outside = |own: &[f64; 2]| -own[0].min(own[1]).min(0.0);
        let found = all.iter().map(|own| (parts(own), own.1));
        let Some((own, [first, second])) =
            found.min_by(|a, b| outside(&a.0).total_cmp(&outside(&b.0)))
        else {
            return;
        };
        let [p, q] = own.map(|own| (own.max(0.0) + least).powi(2));
        to[first] += whole * p / (p + q);
        to[second] += whole * q / (p + q);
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
    /// The same, -100 behind to 100 in front.
    pub along: f64,
    /// Percent.
    pub centre: f64,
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
            angles: [PI / 4.0, PI / 2.0, 3.0 * PI / 4.0],
            more: 1.00999999,
            shared: 1.1920929e-07,
            layers: [4.0, 3.0, 0.333333343],
            turned: [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
        }
    }

    impl Numbers {
        /// The most that one of them differs from the one of *other*.
        pub fn furthest(&self, other: &Self) -> f64 {
            let all = |own: &Self| {
                let single = [own.percent, own.even, own.least, own.little];
                let more = own.hand.iter().chain(&own.sine).chain(&own.arc).chain(&own.angles);
                let more = more.chain(&own.layers).chain([&own.more, &own.shared]);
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
            along: 0.0,
            centre: 0.0,
            share: 100.0,
            width: 0.0,
            focus: 0.0,
            from,
        }
    }

    /// Left and right of one channel.
    fn one(own: Sides) -> [f64; 2] {
        assert_eq!(own[1], NOTHING);
        assert!(own[0][2..].iter().all(|own| *own == 0.0));
        [own[0][0], own[0][1]]
    }

    /// On two speakers.
    fn hears(own: &Heard) -> Sides {
        numbers().sides(own, &Speakers::default())
    }

    fn near(one: f64, other: f64, most: f64) -> bool {
        (one - other).abs() < most
    }

    fn power(own: [f64; 2]) -> f64 {
        own[0] * own[0] + own[1] * own[1]
    }

    #[test]
    fn a_sound_comes_from_its_side() {
        let ahead = one(hears(&heard([0.0, 0.0, 9.0])));
        assert!(near(ahead[0], FRAC_1_SQRT_2, 1e-4) && near(ahead[1], FRAC_1_SQRT_2, 1e-4));
        let right = one(hears(&heard([4.0, 0.0, 0.0])));
        assert!(right[0] < 1e-3 && near(right[1], 1.0, 1e-6));
        let left = one(hears(&heard([-4.0, 0.0, 0.0])));
        assert!(near(left[0], 1.0, 1e-6) && left[1] < 1e-3);
        // Behind is as ahead: two speakers cannot tell them apart.
        let [back, front] = [-2.0, 2.0].map(|z| one(hears(&heard([1.0, 0.0, z]))));
        assert!(near(back[0], front[0], 1e-6) && near(back[1], front[1], 1e-6));
        // At the ear itself it is ahead.
        assert_eq!(one(hears(&heard([0.0; 3]))), ahead);
    }

    #[test]
    fn a_wide_sound_is_on_both_sides() {
        let share = |width| {
            let found = one(hears(&Heard { width, ..heard([4.0, 0.0, 0.0]) }));
            assert!(near(power(found), 1.0, 0.03), "{width}: {found:?}");
            found[1] - found[0]
        };
        let all = [0.0, 10.0, 25.0, 50.0, 75.0, 100.0].map(share);
        assert!(all[2..].windows(2).all(|own| own[0] > own[1]), "{all:?}");
        // A narrow one is between two speakers that are both the right one.
        assert!(all[..3].iter().all(|own| *own > 0.99) && all[5].abs() < 0.01, "{all:?}");
    }

    #[test]
    fn two_channels_keep_their_sides() {
        let ahead =
            |width, focus| hears(&Heard { is_mono: false, width, focus, ..heard([0.0, 0.0, 5.0]) });
        let [left, right] = ahead(100.0, 0.0);
        assert!(
            left[0] > 0.85 && right[1] > 0.85 && near(left[0], right[1], 0.01),
            "{left:?} {right:?}"
        );
        // Of four rays 22.5 and 67.5 degrees off the side, two are on it alone and two have 0.854 there; the engine's
        // way to take an arc sine moves them a little.
        let most = ((2.0 + 2.0 * 0.854) / 4.0_f64).sqrt();
        assert!(near(left[0], most, 0.01) && near(right[1], most, 0.01), "{left:?} {right:?}");
        // A narrow one comes from one place, and drawn together it is further out.
        let [narrow, _] = ahead(0.0, 0.0);
        assert!(near(narrow[0], narrow[1], 1e-4));
        assert!(ahead(100.0, 60.0)[0][0] > left[0]);
    }

    #[test]
    fn the_set_side_counts_for_the_rest() {
        let flat = |is_mono, is_panned, across| {
            hears(&Heard { from: None, is_mono, is_panned, across, ..heard([0.0; 3]) })
        };
        let quarter = one(flat(true, true, -50.0));
        assert!(near(quarter[0], 0.75_f64.sqrt(), 1e-9) && near(quarter[1], 0.5, 1e-9));
        assert_eq!(flat(false, false, -50.0), AS_IT_IS);
        assert!(near(flat(false, true, 0.0)[1][1], FRAC_1_SQRT_2, 1e-4));
        assert_eq!(one(flat(true, false, 100.0)), [numbers().even; 2]);
        let half = one(hears(&Heard { share: 50.0, across: -100.0, ..heard([4.0, 0.0, 0.0]) }));
        assert!(near(half[0], 0.5, 1e-3) && near(half[1], 0.5, 1e-3));
    }

    /// The squares of one channel on each speaker, in percent.
    fn on(mask: u32, own: &Heard) -> Vec<i32> {
        let on = Speakers::of(mask).unwrap();
        let [found, second] = numbers().sides(own, &on);
        assert_eq!(second, NOTHING);
        assert!(near(found.iter().map(|own| own * own).sum(), 1.0, 1e-6), "{found:?}");
        found[..on.count()].iter().map(|own| (own * own * 100.0).round() as i32).collect()
    }

    #[test]
    fn a_sound_goes_to_the_speakers_beside_its_way() {
        let at = |angle: f64| {
            let (x, z) = angle.to_radians().sin_cos();
            heard([x, 0.0, z])
        };
        // Front left and right, centre, low, behind, at the sides.
        assert_eq!(on(0x63f, &at(45.0)), [0, 100, 0, 0, 0, 0, 0, 0]);
        assert_eq!(on(0x63f, &at(67.5)), [0, 50, 0, 0, 0, 0, 0, 50]);
        assert_eq!(on(0x63f, &at(180.0)), [0, 0, 0, 0, 50, 50, 0, 0]);
        assert_eq!(on(0x3f, &at(-112.5)), [0, 0, 0, 0, 100, 0]);
        // Ahead the centre has what the banks give it, here nothing and then all of it.
        assert_eq!(on(0x3f, &at(0.0)), [50, 50, 0, 0, 0, 0]);
        assert_eq!(on(0x3f, &Heard { centre: 100.0, ..at(0.0) }), [0, 0, 100, 0, 0, 0]);
        assert_eq!(on(0x3f, &Heard { centre: 40.0, ..at(0.0) }), [30, 30, 40, 0, 0, 0]);
    }

    #[test]
    fn a_side_is_set_by_hand_on_all_speakers() {
        let set =
            |across, along, centre| Heard { from: None, across, along, centre, ..heard([0.0; 3]) };
        assert_eq!(on(0x603, &set(0.0, 0.0, 0.0)), [25; 4]);
        assert_eq!(on(0x3f, &set(0.0, 100.0, 100.0)), [0, 0, 100, 0, 0, 0]);
        assert_eq!(on(0x3f, &set(100.0, -100.0, 100.0)), [0, 0, 0, 0, 0, 100]);
        // Half of the way is at the sides where there are others behind.
        assert_eq!(on(0x63f, &set(-50.0, 0.0, 0.0)), [25, 8, 0, 0, 25, 8, 25, 8]);
        let flat = Heard { is_panned: false, ..set(9.0, 9.0, 40.0) };
        assert_eq!((on(0x7, &flat), on(0x3f, &flat)), (vec![30, 30, 40], vec![50, 50, 0, 0, 0, 0]));
    }
}
