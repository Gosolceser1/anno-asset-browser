//! The camera that rides with a shell: app/shell_ride.py. Times are seconds of the effect.
use std::f64::consts::PI;

use crate::aim::Gun;
use crate::barrage::Barrage;
use crate::shape::{Block, Way, length, minus};
use crate::told::Numbers;

const BEHIND: f64 = 1.15; // sizes of the gun from its middle to the camera,
const BESIDE: f64 = 0.62;
const OVER: f64 = -0.1;
const FROM_MUZZLE: f64 = 0.35; // it looks between the middle of the gun and its muzzle
const CREEPS: f64 = 0.12; // of the way to the gun it comes nearer until that fires
const LEAST: f64 = 0.12; // sizes of the gun over the ground
const PULLED: f64 = 1.5; // seconds until it is right behind the shell
const ROUND: f64 = 1.05; // sizes of the gun: so far out it swings meanwhile, past the smoke
const BACK: f64 = 13.0; // so far behind the shell, in halves of its thickness,
const ASIDE: f64 = 2.6;
const ABOVE: f64 = 3.4;
const SEES: f64 = 0.5; // it looks so much at the building and else along the way of the shell
const SWINGS: [f64; 2] = [0.68, 0.06]; // seconds before the hit in which it swings to the side,
const SIDE: f64 = PI / 3.0; // so far round,
const WALL: f64 = 0.36; // and of the building's diagonal it is away then
const LOOKS_ON: f64 = 0.35; // so far between the shell and the wall it looks
const LETS_GO: f64 = 0.03; // seconds: about four times that long, around the hit, it brakes
const STAYS: f64 = 0.09; // seconds after the hit: until then it stays,
const GOES_BACK: f64 = 3.9; // and then it is back
const NEARER: f64 = 0.05; // so much nearer it comes until all has come down
const HIGH: f64 = 0.03; // of the building's diagonal: it is never lower over the ground

/// Where a camera is, and what it looks at.
pub type View = [Way; 2];

/// The first shell, its gun, and the building that it hits.
pub struct Ride {
    /// The middle and the diagonal of the building, and how high the ground is.
    middle: Way,
    diagonal: f64,
    ground: f64,
    /// The level way (x, z) from the building to the gun.
    toward: [f64; 2],
    /// Where the gun stands, its middle, its muzzle and its size.
    place: Way,
    gun: Way,
    muzzle: Way,
    size: f64,
    fires: f64,
    hits: f64,
    thick: f64,
    /// The way of the shell: from where, to where, and how steeply it goes up.
    from: Way,
    to: Way,
    steep: f64,
}

pub fn ease(share: f64) -> f64 {
    crate::home::soft(share)
}

pub(crate) fn softly(share: f64) -> f64 {
    crate::scene::smooth(share)
}

pub(crate) fn mix(a: Way, b: Way, share: f64) -> Way {
    std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * share)
}

pub(crate) fn unit(way: Way) -> Way {
    let long = length(way);
    if long == 0.0 { way } else { way.map(|value| value / long) }
}

/// The unit way between two unit ways.
pub(crate) fn turned(first: Way, second: Way, share: f64) -> Way {
    unit(mix(first, second, share))
}

/// Beside a gun of that *size* at *place*, *toward* which one looks from the building.
pub fn beside(place: Way, gun: Way, muzzle: Way, size: f64, toward: [f64; 2]) -> View {
    let away = toward.map(|value| -value);
    let side = [-away[1], away[0]];
    let on = |axis: usize| size * (BESIDE * side[axis] - BEHIND * away[axis]);
    let high = (place[1] + LEAST * size).max(gun[1] + OVER * size);
    [[gun[0] + on(0), high, gun[2] + on(1)], mix(gun, muzzle, FROM_MUZZLE)]
}

impl Ride {
    pub fn told(numbers: &mut Numbers) -> Option<Self> {
        let (middle, [diagonal, ground]) = (numbers.some()?, numbers.some()?);
        let (toward, place, gun, muzzle) =
            (numbers.some()?, numbers.some()?, numbers.some()?, numbers.some()?);
        let [size, fires, hits, thick] = numbers.some()?;
        let (from, to, [steep]) = (numbers.some()?, numbers.some()?, numbers.some()?);
        #[rustfmt::skip]
        return Some(Self {
            middle, diagonal, ground, toward, place, gun, muzzle, size, fires, hits, thick, from,
            to, steep,
        });
    }

    /// With the first shell of the *barrage* at the building in the box *whole*.
    pub fn of(barrage: &Barrage, whole: &Block) -> Option<Self> {
        let shell = barrage.shells.first()?;
        let (place, ground, diagonal) = (shell.place, barrage.ground, whole.diagonal());
        let gun = barrage.cannon.map(|own| {
            let (middle, muzzle) =
                (own.middle_at(place, barrage.away), own.muzzle_at(place, barrage.away));
            Gun { middle, muzzle, size: own.size() }
        });
        let Gun { middle, muzzle, size } = gun.unwrap_or_else(|| Gun::missing(place, diagonal));
        Some(Self {
            middle: whole.middle(),
            diagonal,
            ground,
            toward: barrage.away.map(|own| -own),
            place,
            gun: middle,
            muzzle,
            size,
            fires: shell.fires,
            hits: shell.hits,
            thick: shell.thick,
            from: shell.muzzle,
            to: shell.end,
            steep: barrage.steep,
        })
    }

    fn along(&self, share: f64) -> Way {
        let [x, y, z] = mix(self.from, self.to, share);
        let flat = (self.to[0] - self.from[0]).hypot(self.to[2] - self.from[2]);
        [x, y + self.steep * flat * share * (1.0 - share), z]
    }

    /// Where the shell is, and its unit way. After the hit it stays where it went in.
    fn shell(&self, seconds: f64) -> (Way, Way) {
        let share = ((seconds - self.fires) / (self.hits - self.fires)).clamp(0.0, 1.0);
        let here = self.along(share);
        (here, unit(minus(self.along(share + 1e-3), here)))
    }

    /// The second at which the shell was where the camera goes with it: always the same one until
    /// it nears the wall, and never later than the hit.
    fn follows(&self, seconds: f64) -> f64 {
        let left = (self.hits - seconds) / LETS_GO;
        if left > 30.0 { seconds } else { self.hits - LETS_GO * left.exp().ln_1p() }
    }

    /// (eye, unit way it looks, how far from the shell it is) with the shell.
    fn behind(&self, seconds: f64) -> (Way, Way, f64) {
        let (shell, way) = self.shell(self.follows(seconds));
        let flat = unit([way[0], 0.0, way[2]]);
        let side = [-flat[2], 0.0, flat[0]];
        let swings = softly((seconds - self.hits + SWINGS[0]) / (SWINGS[0] - SWINGS[1]));
        let mut near: Way = std::array::from_fn(|axis| -BACK * way[axis] + ASIDE * side[axis]);
        near[1] += ABOVE;
        let close = self.thick * length(near);
        let (sin, cos) = (SIDE * swings).sin_cos();
        let mut behind: Way = std::array::from_fn(|axis| -flat[axis] * cos + side[axis] * sin);
        behind[1] += 0.25;
        let out = turned(unit(near), unit(behind), swings);
        let far = (close.ln() + swings * (WALL * self.diagonal / close).max(1.0).ln()).exp();
        let mut eye: Way = std::array::from_fn(|axis| shell[axis] + out[axis] * far);
        eye[1] = eye[1].max(self.ground + HIGH * self.diagonal);
        let ahead = turned(way, unit(minus(self.middle, eye)), SEES);
        let wall = mix(shell, self.along(1.0), LOOKS_ON);
        (eye, turned(ahead, unit(minus(wall, eye)), swings), length(minus(eye, shell)))
    }

    /// The View at the gun, so much of the way nearer to it that it *creeps*.
    fn at_gun(&self, creeps: f64) -> View {
        let [eye, at] = beside(self.place, self.gun, self.muzzle, self.size, self.toward);
        let near = mix(eye, at, CREEPS * creeps);
        [[near[0], eye[1], near[2]], at]
    }

    fn past_the_smoke(&self, eye: Way, pulled: f64) -> Way {
        let ([x, z], out) = (self.toward, ROUND * self.size * (PI * pulled).sin());
        [eye[0] + z * out, eye[1], eye[2] - x * out]
    }

    /// The View at that second of an effect that *ends* then; *last*: that of the whole building.
    pub fn at(&self, seconds: f64, last: View, ends: f64) -> View {
        if seconds <= self.fires {
            return self.at_gun(ease(seconds / self.fires));
        }
        let [eye, at] = self.at_gun(1.0);
        let pulled = ease((seconds - self.fires) / PULLED);
        let (mut there, mut looks, mut far) = self.behind(seconds);
        if pulled < 1.0 {
            let (shell, _) = self.shell(seconds);
            // It turns to the shell at once, and follows it then.
            let turns = ease((seconds - self.fires) / (0.6 * PULLED));
            let here = self.past_the_smoke(mix(eye, there, pulled), pulled);
            let first = turned(unit(minus(at, eye)), unit(minus(shell, here)), turns);
            looks = turned(first, looks, pulled);
            far = ((1.0 - pulled) * length(minus(at, eye)).ln() + pulled * far.ln()).exp();
            there = here;
        }
        let back = softly((seconds - self.hits - STAYS) / (GOES_BACK - STAYS));
        if back > 0.0 {
            let rest = ease((seconds - self.hits) / (ends - self.hits).max(1e-6));
            let (end, whole) = (mix(last[0], last[1], NEARER * rest), last[1]);
            looks = turned(looks, unit(minus(whole, end)), back);
            far = ((1.0 - back) * far.ln() + back * length(minus(end, whole)).ln()).exp();
            there = mix(there, end, back);
        }
        [there, std::array::from_fn(|axis| there[axis] + looks[axis] * far)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At a house, a person and a newspaper, all with a gun of the same size: it turned with more
    /// than 200 degrees a second at the smallest, as the way of the shell was shorter than the gun.
    #[test]
    fn it_turns_calmly_with_a_shell_at_something_small() {
        for (diagonal, most) in [(12.0, 75.0), (2.0, 75.0), (0.3, 75.0)] {
            let size = 1.6;
            let far = crate::barrage::far(diagonal, size);
            let (from, to) = ([0.0, 1.0, far - 0.8], [0.0, 0.3 * diagonal, 0.3 * diagonal]);
            let ride = Ride {
                middle: [0.0, 0.4 * diagonal, 0.0],
                diagonal,
                ground: 0.0,
                toward: [0.0, 1.0],
                place: [0.0, 0.0, far],
                gun: [0.0, 0.6, far],
                muzzle: from,
                size,
                fires: 2.6,
                hits: 6.6,
                thick: 0.015 * diagonal,
                from,
                to,
                steep: 0.5,
            };
            let last = [[diagonal, diagonal, 1.5 * diagonal], [0.0, 0.4 * diagonal, 0.0]];
            let way = |seconds: f64| {
                let [eye, at] = ride.at(seconds, last, 14.0);
                unit(minus(at, eye))
            };
            // Until it swings aside before the hit.
            let turns = |picture: i32| {
                let now = f64::from(picture) / 60.0;
                60.0 * length(minus(way(now + 1.0 / 60.0), way(now))).to_degrees()
            };
            let fastest = (0..340).map(turns).fold(0.0, f64::max);
            println!("{diagonal}: {fastest:.0} degrees a second");
            assert!(fastest < most, "{diagonal}: {fastest:.0}");
        }
    }
}
