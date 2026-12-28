//! The camera of the airship that drops bombs. It stands on the ground before the building: the
//! ship comes over its head into the picture. Then it follows the first bomb to the roof, and goes
//! back until the whole building is seen. What it looks at lies between the place that is hit and
//! what comes down on it, and never so far from both that none is in the picture.
//! Times are seconds of the effect, which slows down at a hit; only the way back is as long as it
//! really takes: else the camera would stand still there.
use crate::raid::{Bomb, Raid};
use crate::shape::{Block, Way, length, minus};
use crate::shell_ride::{View, ease, mix, softly, turned, unit};

const STANDS: f64 = 1.35; // diagonals of the building before it, at least,
const BEHIND: f64 = 0.8; // or so many lengths of the ship behind where that drops the first bomb
const LOW: f64 = 0.1; // of the building's diagonal over the ground
const SHIP: f64 = 0.62; // from there it looks so much at the ship and else at the building,
const DOWN: f64 = 0.55; // and with the bomb so much at the building and else at the bomb,
const KEEPS: f64 = 13.0; // but always about so many degrees at the most from the one it began with
const LEAVES: f64 = 0.9; // seconds before the first bomb falls it begins to go after that,
const FALLS_WITH: f64 = 0.9; // and after that share of its fall it is with it
const UNDER: f64 = 0.12; // of the ship's height: never nearer to it from below
const BEYOND: f64 = 9.0; // halves of its length: so far behind the bomb, but no nearer than
const NEAR: f64 = 0.7; // so much of the building's diagonal: else it has to turn too fast,
const WALL: f64 = 0.85; // and at the hit it is so many of those away
const RISES: [f64; 2] = [-10.0, 35.0]; // degrees over the bomb: when it falls, and when it hits
const SWINGS: f64 = 1.0; // seconds before the hit in which it goes off to there
const GOES_BACK: f64 = 4.5; // real seconds after the hit until it is back
const HIGH: f64 = 0.05; // of the building's diagonal: never lower over the ground

pub struct Ride {
    bomb: Bomb,
    whole: Block,
    ground: f64,
    /// The level unit way (x, z) from the building to the camera, and where that stands first.
    toward: [f64; 2],
    stands: Way,
    /// How the ship flies, a second.
    flies: [f64; 2],
    /// Under that height it is clear of the ship.
    under: f64,
}

/// From *a* to *b*: where it is, the way it looks, and how far off that is, each by itself.
pub(crate) fn between(a: View, b: View, share: f64) -> View {
    let eye = mix(a[0], b[0], share);
    let looks = |own: View| {
        let way = minus(own[1], own[0]);
        (unit(way), length(way).max(1e-9))
    };
    let ((from, near), (to, far)) = (looks(a), looks(b));
    let way = turned(from, to, share);
    let long = (near.ln() + (far.ln() - near.ln()) * share).exp();
    [eye, std::array::from_fn(|axis| eye[axis] + way[axis] * long)]
}

/// About that *angle* as long as it is small, and never more than KEEPS.
pub(crate) fn kept(angle: f64) -> f64 {
    let most = KEEPS.to_radians();
    angle / (1.0 + (angle / most).powi(4)).powf(0.25)
}

/// The unit way *first*, turned by *angle* towards *second*.
pub(crate) fn turned_by(first: Way, second: Way, angle: f64) -> Way {
    let on: f64 = (0..3).map(|axis| first[axis] * second[axis]).sum();
    let aside = unit(std::array::from_fn(|axis| second[axis] - first[axis] * on));
    let (sin, cos) = angle.sin_cos();
    std::array::from_fn(|axis| first[axis] * cos + aside[axis] * sin)
}

impl Ride {
    /// None: nothing falls.
    pub fn of(raid: &Raid, whole: &Block, ground: f64, toward: [f64; 2]) -> Option<Self> {
        let bomb = *raid.bombs.first()?;
        let ([x, _, z], diagonal) = (whole.middle(), whole.diagonal());
        let before = (bomb.from[0] - x) * toward[0] + (bomb.from[2] - z) * toward[1];
        let far = (STANDS * diagonal).max(before + BEHIND * raid.long);
        let stands = [x + toward[0] * far, ground + LOW * diagonal, z + toward[1] * far];
        let under = raid.ship(0.0)[1] - (0.5 + UNDER) * raid.tall;
        let flies = raid.way.map(|own| own * raid.speed);
        Some(Self { bomb, whole: *whole, ground, toward, stands, flies, under })
    }

    /// Where the first bomb is: in the ship until it falls.
    fn falls(&self, seconds: f64) -> Way {
        let Bomb { from, drops, hits, .. } = self.bomb;
        if seconds > drops {
            return self.bomb.along(((seconds - drops) / (hits - drops)).min(1.0));
        }
        let [x, z] = self.flies.map(|own| own * (seconds - drops));
        [from[0] + x, from[1], from[2] + z]
    }

    /// The camera behind the bomb, on the side from which the whole is filmed, and how far.
    fn behind(&self, seconds: f64, bomb: Way) -> (Way, f64) {
        let Bomb { drops, hits, thick, .. } = self.bomb;
        let swings = softly((seconds - hits + SWINGS) / SWINGS);
        let diagonal = self.whole.diagonal();
        let close = (BEYOND * thick).max(NEAR * diagonal);
        let wall = close.max(WALL * diagonal);
        let far = (close.ln() + (wall.ln() - close.ln()) * swings).exp();
        let fallen = softly((seconds - drops) / (hits - drops));
        let (up, out) = (RISES[0] + (RISES[1] - RISES[0]) * fallen).to_radians().sin_cos();
        let least = self.ground + HIGH * diagonal;
        let high = (bomb[1] + up * far).min(self.under).max(least);
        let [x, z] = self.toward.map(|own| own * out * far);
        ([bomb[0] + x, high, bomb[2] + z], far)
    }

    /// The second at which the first bomb hits.
    pub fn hits(&self) -> f64 {
        self.bomb.hits
    }

    /// The View at that second, so many real ones *since* that hit, before it less than none;
    /// *last*: that of the whole building.
    pub fn at(&self, seconds: f64, since: f64, last: View) -> View {
        let Bomb { drops, hits, end, .. } = self.bomb;
        let goes = ease((seconds - drops + LEAVES) / (LEAVES + FALLS_WITH * (hits - drops)));
        let bomb = self.falls(seconds);
        let (behind, far) = self.behind(seconds, bomb);
        let eye = mix(self.stands, behind, goes);
        let house = mix(self.whole.middle(), end, goes);
        let (house, bomb) = (minus(house, eye), minus(bomb, eye));
        let (to_house, to_bomb) = (unit(house), unit(bomb));
        let on: f64 = (0..3).map(|axis| to_house[axis] * to_bomb[axis]).sum();
        let apart = on.clamp(-1.0, 1.0).acos();
        let swings = softly((seconds - hits + SWINGS) / SWINGS);
        let (first, then) = (kept(SHIP * apart), apart - kept(DOWN * (1.0 - swings) * apart));
        let looks = turned_by(to_house, to_bomb, first + (then - first) * goes);
        let far = length(house) + (far.max(0.3 * self.whole.diagonal()) - length(house)) * goes;
        let own = [eye, std::array::from_fn(|axis| eye[axis] + looks[axis] * far)];
        let back = ease(since / GOES_BACK);
        if back > 0.0 { between(own, last, back) } else { own }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raid::Airship;
    use crate::scene::Scene;
    use crate::weights::carriers;

    const FIELD: f64 = 45.0; // degrees that a picture shows from its lower to its upper edge

    /// Degrees between the way in which one looks and the way to that place.
    fn off([eye, at]: View, place: Way) -> f64 {
        let (a, b) = (unit(minus(at, eye)), unit(minus(place, eye)));
        (0..3).map(|axis| a[axis] * b[axis]).sum::<f64>().clamp(-1.0, 1.0).acos().to_degrees()
    }

    #[test]
    fn the_building_or_what_falls_on_it_is_always_in_the_picture() {
        let block = |[low, high]: [f64; 2], wide: f64| Block {
            low: [-wide, low, -0.7 * wide],
            high: [wide, high, 0.7 * wide],
        };
        let blocks = [block([0.0, 2.0], 2.0), block([2.0, 4.0], 1.9)];
        let group = |(number, own): (usize, &Block)| crate::groups::Group {
            number,
            pieces: vec![number],
            block: *own,
            reach: *own,
            weight: 1.0,
        };
        let groups: Vec<_> = blocks.iter().enumerate().map(group).collect();
        let (whole, points) = (block([0.0, 4.0], 2.0), crate::targets::on_boxes(&blocks));
        let all = points.concat();
        let (size, middle) = (whole.diagonal(), whole.middle());
        let around = |half: [f64; 3]| Block { low: half.map(|own| -own), high: half };
        // A ship that is short beside the building, and one that is many times as long.
        for (long, toward) in
            [0.3, 0.75, 4.7].into_iter().zip([[0.0, 1.0], [0.6, -0.8], [1.0, 0.0]])
        {
            let ship = around([0.2, 0.18, 0.5].map(|own| own * long * size));
            let bomb = around([0.007, 0.007, 0.032].map(|own| own * long * size));
            let scene = Scene { whole, ground: 0.0, size, toward, throws: Vec::new() };
            let raid =
                Raid::new(&groups, &carriers(&blocks), &scene, &points, &Airship { ship, bomb });
            let ride = Ride::of(&raid, &whole, 0.0, toward).unwrap();
            let last = [[2.0 * size * toward[0], size, 2.0 * size * toward[1]], middle];
            let mut before: Option<View> = None;
            for picture in 0..60 * 12 {
                let seconds = picture as f64 / 60.0;
                let view = ride.at(seconds, seconds - ride.hits(), last);
                let sees = |place: Way| off(view, place) < 0.5 * FIELD;
                let part = all.iter().filter(|own| sees(**own)).count() as f64 / all.len() as f64;
                let falls = sees(ride.falls(seconds));
                assert!(part > 0.2 || falls, "{long} at {seconds:.2}: {part:.2}, {falls}");
                if let Some(old) = before {
                    let way = minus(old[1], old[0]);
                    let turned = off(view, std::array::from_fn(|axis| view[0][axis] + way[axis]));
                    assert!(60.0 * turned < 60.0, "{long} at {seconds:.2}: {:.0}", 60.0 * turned);
                }
                before = Some(view);
            }
        }
    }
}
