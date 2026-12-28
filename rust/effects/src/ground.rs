//! How the ground of a model takes part, all of it in one: app/moving_ground.py.
use std::f64::consts::TAU;

use crate::falling::Landing;
use crate::scene::{Scene, smooth};
use crate::shape::{Pose, STILL, Spin, UPRIGHT, Way, plus};

const FELT: f64 = 0.04; // what hits less hard is not felt,
pub const MOST_FELT: usize = 2; // and so many hits are at the most
const GIVES: f64 = 0.0065; // how far down the whole building knocks it,
const TIPS: f64 = 0.008; // and how far its edge goes down when that hits there
const BEATS: f64 = 1.5; // a second: how it swings after that,
const SETTLES: f64 = 0.24; // until about a third of that is left,
const OVER: f64 = 1.3; // and until all is over
const TOGETHER: f64 = 1.5; // as hard as so many times the whole building, at the most
const HEAVES: [f64; 3] = [0.006, 0.01, 0.01]; // how far an earthquake moves it up, and its edges
const QUAKING: [[f64; 2]; 3] = [[0.42, 0.61], [0.53, 0.35], [0.31, 0.47]]; // beats a second
const GROWS: f64 = 2.4; // seconds until it is as hard as it gets,
pub const CALMS: f64 = 0.7; // and until it is over
const GUSTS: f64 = 0.007; // how far its edge goes up where the storm comes from
pub const FLOATS: f64 = 0.05; // how high it floats without its weight,
const LEANS: f64 = 0.03; // and an edge over that
const HAULS: [f64; 3] = [0.025, 0.06, 0.05]; // how high gravity lifts it each time,
const TILTED: f64 = 0.5; // and its edge, a share of that
const SAGS: f64 = 0.03; // how far it sinks with the building that it swallows
const GOES: f64 = 1.7; // seconds it needs to go itself
const FADES: f64 = 0.6; // of that: from then on it fades
const UP: f64 = 0.9; // how high it is carried,
const TURNS: f64 = 0.75; // and how often it goes round then

/// How far the ground is off its place, what it turns about and by how much, and the share of it
/// that is not drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moved {
    pub way: Way,
    pub spin: Option<(Spin, f64)>,
    pub faded: f64,
}

impl Moved {
    /// The *pose* of a piece with that *middle* that goes with the ground, by a share *held*.
    pub fn carries(&self, pose: Pose, middle: Way, held: f64) -> Pose {
        let mut by = self.way;
        if let Some((spin, angle)) = self.spin {
            if pose.angle == 0.0 && held == 1.0 {
                return Pose { way: plus(pose.way, by), angle, spin: Some(spin), ..pose };
            }
            by = plus(by, spin.shift(angle, plus(middle, pose.way)));
        }
        Pose { way: plus(pose.way, by.map(|value| value * held)), ..pose }
    }
}

/// Something hits it: when, how hard, and the way (x, z) from its middle.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub at: f64,
    pub hard: f64,
    pub x: f64,
    pub z: f64,
}

/// What it does besides giving way to what hits it.
#[derive(Clone, Copy, Debug)]
pub enum Moves {
    Nothing,
    /// It heaves and rocks from that second on.
    Quaking(f64),
    Stormy,
    /// From when on it floats, when all has its weight again, and how long it falls.
    Weightless {
        begins: f64,
        crash: f64,
        falls: f64,
    },
    /// Gravity lifts it at each of these seconds, in so many, and slams it back.
    Hauled {
        lifts: [f64; 3],
        rises: f64,
        slams: f64,
        hammers: f64,
    },
    /// It sinks with the piece that has this way.
    Sagging(usize),
    /// Once all that stood on it is gone it is taken as well.
    Whirled,
    Lifted,
    Sucked,
}

pub struct Ground {
    pub moves: Moves,
    pub pivot: Way,
    /// Half of the diagonal of what it is wide.
    pub half: f64,
    /// When all else is over; of what is taken as the last: when it goes itself.
    pub ends: f64,
    pub hits: Vec<Hit>,
}

impl Ground {
    /// That of the *scene*, which *moves* so and is hit by those *strikes*.
    pub fn new(scene: &Scene, moves: Moves, strikes: Vec<Landing>, ends: f64) -> Self {
        Self::felt(scene, moves, strikes, ends, MOST_FELT)
    }

    /// The same, which feels the *most* hardest of them.
    pub fn felt(
        scene: &Scene,
        moves: Moves,
        mut strikes: Vec<Landing>,
        ends: f64,
        most: usize,
    ) -> Self {
        let ([x, _, z], whole) = (scene.whole.middle(), scene.whole);
        let half = 0.5 * (whole.high[0] - whole.low[0]).hypot(whole.high[2] - whole.low[2]);
        let half = if half == 0.0 { 1.0 } else { half };
        strikes.retain(|hit| hit.hard > FELT);
        strikes.sort_by(|a, b| b.hard.total_cmp(&a.hard));
        strikes.truncate(most);
        let hit = |own: &Landing| Hit {
            at: own.at,
            hard: own.hard,
            x: (own.place[0] - x) / half,
            z: (own.place[2] - z) / half,
        };
        let mut hits: Vec<Hit> = strikes.iter().map(hit).collect();
        hits.sort_by(|a, b| a.at.total_cmp(&b.at).then(a.hard.total_cmp(&b.hard)));
        Self { moves, pivot: [x, scene.ground, z], half, ends, hits }
    }

    /// One that nothing moves.
    pub fn still(scene: &Scene) -> Self {
        Self::new(scene, Moves::Nothing, Vec::new(), 0.0)
    }

    /// The second from which on it lies still again, whatever has hit it.
    pub fn over(&self) -> f64 {
        self.hits.last().map_or(0.0, |hit| hit.at + OVER)
    }

    /// The second at which it is gone itself, 0 for one that is not taken.
    pub fn is_gone(&self) -> f64 {
        match self.moves {
            Moves::Whirled | Moves::Lifted | Moves::Sucked => self.ends + GOES,
            _ => 0.0,
        }
    }

    /// Where it is then, None while it is at home; *sunk*: how much of the building with that way
    /// it has swallowed.
    pub fn at(&self, scene: &Scene, seconds: f64, sunk: impl Fn(usize) -> f64) -> Option<Moved> {
        if let Some((up, turned)) = self.taken(scene, seconds) {
            let share = self.gone(seconds);
            let spin = Spin { axis: UPRIGHT, pivot: self.pivot };
            let faded = ((share - FADES) / (1.0 - FADES)).clamp(0.0, 1.0);
            let way = [0.0, up * scene.size, 0.0];
            return Some(Moved { way, spin: Some((spin, TAU * turned)), faded });
        }
        let [up, x, z] = plus(self.knocked(seconds), self.moved(scene, seconds, sunk));
        let tips = x.hypot(z);
        if up.abs() < 1e-5 && tips < 1e-5 {
            return None;
        }
        // Turned about (z, 0, -x) by a positive angle the edge at (x, z) goes down.
        let spin = (tips > 1e-6).then(|| {
            let axis = [z / tips, 0.0, -x / tips];
            (Spin { axis, pivot: self.pivot }, -tips * scene.size / self.half)
        });
        Some(Moved { way: [0.0, up * scene.size, 0.0], spin, faded: 0.0 })
    }

    /// The share of its own way that is over, of what is taken last.
    fn gone(&self, seconds: f64) -> f64 {
        ((seconds - self.ends) / GOES).clamp(0.0, 1.0)
    }

    /// (how high up it is, how often it has gone round) when it goes itself.
    fn taken(&self, scene: &Scene, seconds: f64) -> Option<(f64, f64)> {
        let share = self.gone(seconds);
        if share == 0.0 {
            return None;
        }
        match self.moves {
            Moves::Whirled => Some((UP * share.powf(2.6), -TURNS * share.powf(2.2))),
            Moves::Lifted => Some((UP * share.powf(2.6), 0.0)),
            Moves::Sucked => {
                let high = (scene.whole.middle()[1] - scene.ground) / scene.size;
                Some((high * share.powf(2.6), -TURNS * share.powf(2.4)))
            }
            _ => None,
        }
    }

    /// (how far up it is, how far its edge goes up towards x, and towards z) by what has hit it:
    /// down there at once, and back with a swing.
    fn knocked(&self, seconds: f64) -> Way {
        let (mut found, mut felt) = (STILL, 0.0);
        for hit in &self.hits {
            let gone = seconds - hit.at;
            if gone <= 0.0 {
                break;
            }
            if gone < OVER {
                let hard = hit.hard.min((TOGETHER - felt).max(0.0));
                felt += hard;
                let fades = (-gone / SETTLES).exp() * (1.0 - gone / OVER);
                let swings = hard * fades * (TAU * BEATS * gone).sin();
                found[0] -= GIVES * swings;
                found[1] -= TIPS * swings * hit.x;
                found[2] -= TIPS * swings * hit.z;
            }
        }
        found
    }

    /// The same by the effect itself.
    fn moved(&self, scene: &Scene, seconds: f64, sunk: impl Fn(usize) -> f64) -> Way {
        let toward = scene.toward;
        match self.moves {
            Moves::Quaking(begins) => {
                let grows = smooth((seconds - begins) / GROWS);
                let hard = grows * smooth((self.ends + CALMS - seconds) / CALMS);
                let gone = TAU * (seconds - begins);
                std::array::from_fn(|at| {
                    let [a, b] = QUAKING[at];
                    let way = 0.5 * ((a * gone).sin() + (b * gone + at as f64).sin());
                    hard * HEAVES[at] * way
                })
            }
            Moves::Stormy => {
                let hard = smooth(seconds / 2.5) * smooth((self.ends - seconds) / CALMS);
                let far = GUSTS * hard * (0.5 + 0.5 * (4.2 * seconds).sin());
                [0.3 * far, -toward[1] * far, toward[0] * far]
            }
            Moves::Weightless { begins, crash, falls } => {
                let share = if seconds <= crash {
                    smooth((seconds - begins) / (crash - begins))
                } else {
                    (1.0 - ((seconds - crash) / falls).powi(2)).max(0.0)
                };
                [FLOATS * share, LEANS * share * toward[1], LEANS * share * -toward[0]]
            }
            Moves::Hauled { lifts, rises, slams, hammers } => {
                for (number, begins) in lifts.into_iter().enumerate() {
                    let gone = seconds - begins;
                    if 0.0 < gone && gone < rises + slams {
                        let share = if gone < rises {
                            smooth(gone / rises)
                        } else {
                            1.0 - ((gone - rises) / slams).powf(hammers)
                        };
                        let side = if number % 2 == 1 { 1.0 } else { -1.0 };
                        let far = HAULS[number] * share;
                        let edge = TILTED * far * side;
                        return [far, edge * toward[1], -edge * toward[0]];
                    }
                }
                STILL
            }
            Moves::Sagging(way) => [-SAGS * sunk(way), 0.0, 0.0],
            Moves::Nothing | Moves::Whirled | Moves::Lifted | Moves::Sucked => STILL,
        }
    }
}
