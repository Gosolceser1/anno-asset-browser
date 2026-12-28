//! The camera of the volcano that throws its rocks at a building. It stands before the building,
//! low down, and has the mountain behind it in the picture; while the rocks fly it comes nearer
//! and goes a little to the side, so that one sees how far away that is. It follows the last rock
//! down to the roof, and goes back until the whole building is seen.
//! Times are seconds of the effect, which slows down at a hit; only the way back is as long as it
//! really takes: else the camera would stand still there.
use crate::eruption::{Eruption, Rock};
use crate::raid_ride::{between, kept, turned_by};
use crate::shape::{Block, Way, length, minus, plus};
use crate::shell_ride::{View, ease, softly, turned, unit};

const STANDS: [f64; 2] = [2.7, 2.2]; // diagonals of the building from it: first, and at the last hit
const GOES_ROUND: [f64; 2] = [7.0, -7.0]; // degrees round it meanwhile, on the side of the mountain
const LOW: f64 = 3.0; // degrees over the ground, seen from the building: one looks up at a tower,
const HIGHER: f64 = 12.0; // and so many more at what is flat: one looks into an arena
const FOOT: f64 = 17.5; // degrees under the middle of the picture the foot of the building is
const ASIDE: f64 = 0.42; // so far from it to the mountain the middle of the picture is
const LEANS: f64 = 0.65; // so much it looks after the last rock and else at the building
const GOES_OVER: f64 = 0.5; // of the flight of that: then it does
const EVENS: f64 = 0.6; // seconds before and after a moment over which that way is evened out: a
const OVER: i32 = 4; // rock falls past the last roofs faster than one can look; so many each way
const GOES_BACK: f64 = 5.4; // real seconds after the hit until it is back

pub struct Ride {
    rock: Rock,
    middle: Way,
    diagonal: f64,
    ground: f64,
    /// The crater, and how high over the ground the camera is, seen from the building.
    crater: Way,
    up: f64,
    /// The level unit way (x, z) from the building to the camera, and the side of it that the
    /// mountain is on: 1 or -1.
    toward: [f64; 2],
    side: f64,
}

impl Ride {
    /// None: nothing is thrown at the building.
    pub fn of(own: &Eruption, whole: &Block, toward: [f64; 2]) -> Option<Self> {
        let rock = *own.last()?;
        let wide = |axis: usize| whole.high[axis] - whole.low[axis];
        let ground = own.stands[1];
        let high = (whole.high[1] - ground).max(0.0);
        let flat = (1.0 - high / wide(0).max(wide(2)).max(1e-6)).clamp(0.0, 1.0);
        let [x, z] = own.away;
        Some(Self {
            rock,
            middle: whole.middle(),
            diagonal: whole.diagonal(),
            ground,
            crater: rock.from,
            up: (LOW + HIGHER * flat).to_radians(),
            toward,
            side: (toward[0] * z - toward[1] * x).signum(),
        })
    }

    /// The second at which the last rock hits.
    pub fn hits(&self) -> f64 {
        self.rock.hits
    }

    /// Where the last rock is: in the mountain until it flies.
    fn flies(&self, seconds: f64) -> Way {
        let Rock { flies, hits, .. } = self.rock;
        self.rock.along(((seconds - flies) / (hits - flies)).clamp(0.0, 1.0))
    }

    /// The View at that second, so many real ones *since* the last hit, before it less than none;
    /// *last*: that of the whole building.
    pub fn at(&self, seconds: f64, since: f64, last: View) -> View {
        let Rock { flies, hits, .. } = self.rock;
        let share = (seconds / hits).clamp(0.0, 1.0);
        let far = (STANDS[0] + (STANDS[1] - STANDS[0]) * share) * self.diagonal;
        let round = GOES_ROUND[0] + (GOES_ROUND[1] - GOES_ROUND[0]) * share;
        let (sin, cos) = (self.side * round).to_radians().sin_cos();
        let [x, z] = self.toward;
        let way = [x * cos + z * sin, z * cos - x * sin];
        let high = far * self.up.tan();
        let eye =
            [self.middle[0] + way[0] * far, self.ground + high, self.middle[2] + way[1] * far];
        // The foot of the building low in the picture, and the mountain beside it.
        let level = |to: Way| unit([to[0] - eye[0], 0.0, to[2] - eye[2]]);
        let flat = turned(level(self.middle), level(self.crater), ASIDE);
        let (sin, cos) = (FOOT.to_radians() - self.up).sin_cos();
        let wide = [flat[0] * cos, sin, flat[2] * cos];
        // Then the building, and what comes down on it.
        let house = minus(self.middle, eye);
        let near = (-OVER..=OVER).map(|step| EVENS * f64::from(step) / f64::from(OVER));
        let ways = near.map(|step| unit(minus(self.flies(seconds + step), eye)));
        let (to_house, to_rock) = (unit(house), unit(ways.fold([0.0; 3], plus)));
        let on: f64 = (0..3).map(|axis| to_house[axis] * to_rock[axis]).sum();
        let leans = kept(LEANS * on.clamp(-1.0, 1.0).acos());
        let close = turned_by(to_house, to_rock, leans);
        let goes = softly((seconds - flies) / (GOES_OVER * (hits - flies)));
        let (looks, long) = (turned(wide, close, goes), length(house));
        let own = [eye, std::array::from_fn(|axis| eye[axis] + looks[axis] * long)];
        let back = ease(since / GOES_BACK);
        if back > 0.0 { between(own, last, back) } else { own }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::Clock;
    use crate::eruption::tests::house;
    use crate::pace::erupted;

    /// Half of what a picture shows, up and down and to the sides.
    const HALF: [f64; 2] = [22.5, 36.4];

    /// How far a place is from the middle of the picture, a share of the way to its edges.
    fn off([eye, at]: View, place: Way) -> [f64; 2] {
        let ahead = unit(minus(at, eye));
        let side = unit([-ahead[2], 0.0, ahead[0]]);
        let up = [
            side[1] * ahead[2] - side[2] * ahead[1],
            side[2] * ahead[0] - side[0] * ahead[2],
            side[0] * ahead[1] - side[1] * ahead[0],
        ];
        let way = minus(place, eye);
        let along = |own: Way| (0..3).map(|axis| own[axis] * way[axis]).sum::<f64>();
        let deep = along(ahead).max(1e-9);
        let [high, wide] = HALF.map(|own| own.to_radians().tan());
        [along(up).abs() / deep / high, along(side).abs() / deep / wide]
    }

    #[test]
    fn building_and_mountain_are_in_the_picture_and_the_camera_turns_calmly() {
        for toward in [[0.0, 1.0], [0.6, -0.8], [-1.0, 0.0]] {
            let (own, whole, points, _) = house(toward);
            let (size, middle) = (whole.diagonal(), whole.middle());
            let ride = Ride::of(&own, &whole, toward).unwrap();
            let last = [[2.0 * size * toward[0], size, 2.0 * size * toward[1]], middle];
            let hits: Vec<_> =
                own.rocks.iter().filter(|own| !own.misses).map(|own| own.hits).collect();
            let clock = Clock::new(&erupted(&hits).unwrap(), 1.0);
            let hits = clock.shown(ride.hits());
            let mut before: Option<View> = None;
            for picture in 0..((hits + 6.0) * 60.0) as usize {
                let real = picture as f64 / 60.0;
                let seconds = clock.played(real);
                let view = ride.at(seconds, real - hits, last);
                let sees = |place: Way| off(view, place).iter().all(|own| *own < 1.0);
                let many = points.iter().filter(|own| sees(**own)).count();
                assert!(5 * many > 4 * points.len(), "{toward:?} {seconds:.2}: {many} of it");
                if seconds < ride.rock.flies {
                    assert!(sees(ride.crater), "{toward:?} {seconds:.2}: no mountain");
                }
                assert!(view[0][1] > 0.02 * size, "it is in the ground");
                if let Some(old) = before {
                    let (a, b) = (unit(minus(old[1], old[0])), unit(minus(view[1], view[0])));
                    let on: f64 = (0..3).map(|axis| a[axis] * b[axis]).sum();
                    let turns = 60.0 * on.clamp(-1.0, 1.0).acos().to_degrees();
                    assert!(
                        turns < 45.0,
                        "{toward:?} at {seconds:.2}: {turns:.0} degrees a second"
                    );
                }
                before = Some(view);
            }
        }
    }
}
