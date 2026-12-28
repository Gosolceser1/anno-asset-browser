//! The flight of the camera into a building that is open from above: app/inside_flight.py.
use std::borrow::Cow;
use std::f64::consts::TAU;

use crate::scene::smooth;
use crate::shape::{Way, shorter};
use crate::space::apart;
use crate::told::Numbers;

const FAST: f64 = 0.27; // of how far it is from the middle it flies a second: slowly inside, and
const NEAR: f64 = 0.45; // there as if it were at least so many heights of the stands off
const LEAST: f64 = 17.0; // seconds it takes,
const MOST: f64 = 26.0; // and at the most
const STEPS: usize = 240; // places on it that are worked out before
const LOW: f64 = 0.16; // of the depth over the floor: about as high as who sits in the front
const OVER: f64 = 0.22; // of the depth over the rim
const CLEAR: f64 = 0.07; // of the depth: at least so far over whatever is below it
const RUNS: f64 = 0.62; // of the half length of the floor: so far from the middle it is down
const SMOOTH: usize = 9; // places on both sides over which that way is evened
const AHEAD: f64 = 0.07; // of the whole time: so far ahead it looks
const ENTERS: [f64; 2] = [0.02, 0.9]; // of the time until it is down: until the first it looks at
// the whole, from the second on ahead
const TURNS: [f64; 2] = [0.0, 1.05]; // of the time from there to the rim: it turns from the first
// on, and at the second it looks back
const OUTWARDS: [f64; 5] = [1.0, 1.2, 1.5, 1.8, 2.2]; // of the way to the rim: how high is it?
const ROOM: f64 = 0.12; // of the half width of the floor: so far around it nothing is in the way
const STEEPEST: f64 = 0.62; // radians: it looks down no more than that
const SETTLED: f64 = 0.9; // of the time: from then on it looks at what the next shot looks at
const EVENS: usize = 12; // its looks are the mean of so many on both sides
const DOWN: f64 = 0.22; // of the depth: so far over the floor is what it looks at then

/// The room inside, see open_middle.Room, and how high it is over each square of the ground.
pub struct Room<'a> {
    pub(crate) middle: [f64; 2],
    pub(crate) axis: [f64; 2],
    pub(crate) floor_long: f64,
    pub(crate) floor_wide: f64,
    pub(crate) rim_long: f64,
    pub(crate) rim_wide: f64,
    pub(crate) floor: f64,
    pub(crate) rim: f64,
    pub(crate) lane: f64,
    pub(crate) low: [f64; 2],
    pub(crate) size: f64,
    pub(crate) wide: usize,
    pub(crate) deep: usize,
    pub(crate) heights: Cow<'a, [f64]>,
}

impl<'a> Room<'a> {
    pub fn told(numbers: &mut Numbers, heights: impl Into<Cow<'a, [f64]>>) -> Option<Self> {
        let heights = heights.into();
        let (middle, axis) = (numbers.some()?, numbers.some()?);
        let [floor_long, floor_wide, rim_long, rim_wide, floor, rim, lane] = numbers.some()?;
        let (low, [size]) = (numbers.some()?, numbers.some()?);
        let (wide, deep) = (numbers.count()?, numbers.count()?);
        if wide == 0 || deep == 0 || wide * deep != heights.len() {
            return None;
        }
        #[rustfmt::skip]
        return Some(Self {
            middle, axis, floor_long, floor_wide, rim_long, rim_wide, floor, rim, lane, low, size,
            wide, deep, heights,
        });
    }

    /// How high the highest thing at that place is, minus infinity beside the model.
    fn top(&self, x: f64, z: f64) -> f64 {
        let at = |value: f64, low: f64, many: usize| {
            (1 + ((value - low) / self.size) as i64).clamp(0, many as i64 - 1) as usize
        };
        self.heights[at(z, self.low[1], self.deep) * self.wide + at(x, self.low[0], self.wide)]
    }

    /// Whether somebody *there* sees its floor: nothing stands before the middle of that, or before
    /// one of the lanes beside what is built there.
    pub fn shows_floor(&self, there: Way) -> bool {
        let ([x, z], [east, north]) = (self.middle, self.axis);
        [self.lane, -self.lane].into_iter().any(|aside| {
            let (x, z) = (x - aside * north, z + aside * east);
            (1..STEPS).all(|step| {
                let on = |a: f64, b: f64| a + (b - a) * step as f64 / STEPS as f64;
                let over = on(self.floor + DOWN * (self.rim - self.floor), there[1]);
                self.top(on(x, there[0]), on(z, there[2])) <= over
            })
        })
    }

    /// The yaw of the camera before the end where it goes in, to come out at the side of *yaw*.
    pub fn entry(&self, yaw: f64) -> f64 {
        let [east, north] = self.axis;
        let out = 1.0_f64.copysign(east * yaw.sin() + north * yaw.cos());
        (-out * east).atan2(-out * north)
    }

    /// How high it is around the floor: its rim is the lowest place of that.
    fn stands(&self) -> f64 {
        let ([x, z], [east, north]) = (self.middle, self.axis);
        let (long, wide) = (self.rim_long, self.rim_wide);
        let mut tops = [(long, 0.0), (-long, 0.0), (0.0, wide), (0.0, -wide)].map(
            |(along, aside): (f64, f64)| {
                let top = |out: f64| {
                    self.top(
                        x + out * (along * east - aside * north),
                        z + out * (along * north + aside * east),
                    )
                };
                OUTWARDS.into_iter().map(top).fold(f64::NEG_INFINITY, f64::max)
            },
        );
        tops.sort_by(f64::total_cmp);
        self.rim.max(0.5 * (tops[1] + tops[2]))
    }
}

/// The place after that *share* of a smooth way through the *points* (Catmull-Rom).
fn through(points: &[Way], share: f64) -> Way {
    let last = points.len() - 1;
    let number = ((share * last as f64) as usize).min(last - 1);
    let part = share * last as f64 - number as f64;
    let near = [number.saturating_sub(1), number, number + 1, (number + 2).min(last)];
    let [a, b, c, d] = near.map(|at| points[at]);
    std::array::from_fn(|axis| {
        let (p, q, r, s) = (a[axis], b[axis], c[axis], d[axis]);
        0.5 * (2.0 * q
            + (r - p) * part
            + (2.0 * p - 5.0 * q + 4.0 * r - s) * part * part
            + (3.0 * q - p - 3.0 * r + s) * part.powi(3))
    })
}

/// The numbers of those around *at*, so many on both sides, as far as there are any.
fn around(at: usize, by: usize) -> std::ops::RangeInclusive<usize> {
    at.saturating_sub(by)..=(at + by).min(STEPS)
}

/// The way through a Room; what it looks at there at both ends is in *sees*.
pub struct Inside {
    way: Vec<Way>,
    /// The seconds after which it is at each place.
    gone: Vec<f64>,
    /// (yaw, pitch) at evenly spread moments.
    looks: Vec<[f64; 2]>,
    heart: Way,
    sees: [Way; 2],
    depth: f64,
    pub seconds: f64,
}

impl Inside {
    /// It comes from the place *first* outside and goes to *last*.
    pub fn new(room: &Room, first: Way, last: Way, sees: Option<[Way; 2]>) -> Self {
        let (depth, middle) = (room.stands() - room.floor, room.middle);
        let ([mut east, mut north], mut side) = (room.axis, room.lane);
        if (last[0] - middle[0]) * east + (last[2] - middle[1]) * north < 0.0 {
            // It leaves at the end where it has to go.
            (east, north, side) = (-east, -north, -side);
        }
        let place = |along: f64, high: f64, by: f64| {
            let x = middle[0] + along * east - side * by * north;
            [x, high, middle[1] + along * north + side * by * east]
        };
        let (over, low) = (room.floor + (1.0 + OVER) * depth, room.floor + LOW * depth);
        let down = RUNS * room.floor_long;
        let points = [
            first,
            place(-room.rim_long, over, 0.6),
            place(-down, low, 1.0),
            place(0.0, low, 1.0),
            place(down, low, 1.0),
            place(room.rim_long, over, 0.6),
            last,
        ];
        let way = (0..=STEPS).map(|number| through(&points, number as f64 / STEPS as f64));
        let way = lifted(room, way.collect(), CLEAR * depth);
        let heart = [middle[0], room.floor + DOWN * depth, middle[1]];
        let mut gone = vec![0.0];
        for pair in way.windows(2) {
            let far = (NEAR * depth).max(apart(pair[0], heart));
            gone.push(gone[gone.len() - 1] + apart(pair[0], pair[1]) / (FAST * far));
        }
        let whole = gone[STEPS];
        let share = |number: usize| gone[STEPS * number / (points.len() - 1)] / whole;
        let (down, out) = (share(2), share(5));
        let sees = sees.unwrap_or([heart; 2]);
        let seconds = whole.clamp(LEAST, MOST);
        let mut found = Self { way, gone, looks: Vec::new(), heart, sees, depth, seconds };
        let side = if side > 0.0 { 1.0 } else { -1.0 };
        found.looks = found.all_looks((-east).atan2(-north), side, down, out);
        found
    }

    /// The place after that *share* of its time.
    fn place(&self, share: f64) -> Way {
        let far = share.clamp(0.0, 1.0) * self.gone[STEPS];
        let next = self.gone.partition_point(|&seconds| seconds <= far);
        let at = next.saturating_sub(1).min(STEPS - 1);
        let takes = self.gone[at + 1] - self.gone[at];
        let part = (far - self.gone[at]) / if takes == 0.0 { 1.0 } else { takes };
        let (a, b) = (self.way[at], self.way[at + 1]);
        std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * part)
    }

    /// (yaw, pitch) at evenly spread moments of the way, from what it looks at to the camera. It
    /// turns over the *side* where the middle is, after it is *down* and until it goes *out* over
    /// the rim, both shares of the time; *along*: its yaw when it looks along the floor.
    fn all_looks(&self, along: f64, side: f64, down: f64, out: f64) -> Vec<[f64; 2]> {
        // Only one turn: neither what is right below nor the way it goes past the middle counts.
        let from = |eye: Way, seen: Way| (eye[0] - seen[0]).atan2(eye[2] - seen[2]);
        let comes = from(self.place(0.0), self.sees[0]);
        let along = comes + shorter(along - comes);
        let mut back = shorter(from(self.place(1.0), self.sees[1]) - along);
        if back * side < 0.0 && back.abs() > 0.3 {
            back += side * TAU; // over that side, whatever is shorter
        }
        let look = |number: usize| {
            let share = number as f64 / STEPS as f64;
            let eye = self.place(share);
            let pitch = |seen: Way| {
                let level = (eye[0] - seen[0]).hypot(eye[2] - seen[2]);
                (eye[1] - seen[1]).atan2(level).min(STEEPEST)
            };
            let whole = pitch(self.whole(share, down, out));
            let ahead = pitch(self.place((share + AHEAD).min(1.0)));
            let goes = smooth((share / down - ENTERS[0]) / (ENTERS[1] - ENTERS[0]));
            let turns = smooth(((share - down) / (out - down) - TURNS[0]) / (TURNS[1] - TURNS[0]));
            let yaw = comes + (along - comes) * goes + back * turns;
            [yaw, whole + (ahead - whole) * goes * (1.0 - turns)]
        };
        let mut found: Vec<[f64; 2]> = (0..=STEPS).map(look).collect();
        for _time in 0..2 {
            let even = |at: usize| {
                let mut sum = [0.0; 2];
                for number in at..=at + 2 * EVENS {
                    let own = found[number.saturating_sub(EVENS).min(STEPS)];
                    sum = [sum[0] + own[0], sum[1] + own[1]];
                }
                sum.map(|value| value / (2 * EVENS + 1) as f64)
            };
            found = (0..=STEPS).map(even).collect();
        }
        found
    }

    /// What it looks at when not ahead: the middle of the room between *down* and *out*, and at
    /// both ends what the shots before and after look at.
    fn whole(&self, share: f64, down: f64, out: f64) -> Way {
        let begins = 1.0 - smooth(share / down);
        let ends = smooth((share - out) / (SETTLED - out));
        let ([first, last], heart) = (self.sees, self.heart);
        std::array::from_fn(|axis| {
            let own = heart[axis];
            own + (first[axis] - own) * begins + (last[axis] - own) * ends
        })
    }

    /// The camera's place, its yaw, its pitch, and how far away what it looks at is, after that
    /// *share* of its way.
    pub fn at(&self, share: f64) -> [f64; 6] {
        let ([x, y, z], on) = (self.place(share), share * STEPS as f64);
        let at = (on as usize).min(STEPS - 1);
        let (a, b, part) = (self.looks[at], self.looks[at + 1], on - at as f64);
        let far = apart([x, y, z], self.heart).max(0.5 * self.depth);
        [x, y, z, a[0] + (b[0] - a[0]) * part, a[1] + (b[1] - a[1]) * part, far]
    }
}

/// The *way* so high that nothing is in it, and even again.
fn lifted(room: &Room, way: Vec<Way>, clear: f64) -> Vec<Way> {
    let aside = ROOM * room.floor_wide;
    let need = |&[x, y, z]: &Way| {
        let near = [-1.0, 0.0, 1.0].map(|i| {
            [-1.0, 0.0, 1.0]
                .map(|j| room.top(x + i * aside, z + j * aside))
                .into_iter()
                .fold(f64::NEG_INFINITY, f64::max)
        });
        (near.into_iter().fold(f64::NEG_INFINITY, f64::max) + clear - y).max(0.0)
    };
    let needs: Vec<f64> = way.iter().map(need).collect();
    // As much as the most around, so that evening it does not cut a corner.
    let most = |at: usize| needs[around(at, SMOOTH)].iter().copied().fold(0.0, f64::max);
    let lifts: Vec<f64> = (0..=STEPS).map(most).collect();
    let even = |at: usize| {
        let own = &lifts[around(at, SMOOTH)];
        // It begins and ends where it has to.
        let share = (at.min(STEPS - at) as f64 / SMOOTH as f64).min(1.0);
        own.iter().sum::<f64>() / own.len() as f64 * share
    };
    way.iter().enumerate().map(|(at, &[x, y, z])| [x, y + even(at), z]).collect()
}
