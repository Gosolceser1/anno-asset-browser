//! What something that floats throws up in a show instead of dust: water where a piece goes under,
//! splinters where one breaks away or lands on what is still there. When, where and how large is
//! the viewer's own. That a piece which falls does it once, at its place, when it comes under the
//! water is the games' own rule for their debris: Anno1800.exe 0x141e82870 (the mark at
//! 0x141e835c7, the effect at 0x141e83c63), Anno117.exe 0x1425b16a0 (0x1425b22b8, 0x1425b29dd).
use crate::dust::{Body, Dust, Scenery};
use crate::shape::{Block, Pose, Way, length, plus};
use crate::small::LIGHT;
use crate::turn;

/// The water at an object that the games put on it: at its own height 0.
pub const LEVEL: f64 = 0.0;
// Of the model's diagonal:
const SLOW: f64 = 0.04; // in a second: what sinks slower throws up nothing,
const FASTEST: f64 = 0.5; // and from there on a splash is as large as it gets
const LEAST: f64 = 0.06; // the narrowest splash,
pub const MOST: f64 = 0.4; // and the widest
const SPLINTERS: f64 = 0.14; // the widest cloud of splinters
const WIDER: f64 = 1.5; // than what falls in
const SOFTLY: f64 = 0.6; // of its size, where it comes down slowly
const ROW: usize = 4; // at the most in so many places along a mast
const AGAIN: f64 = 1.0; // seconds: before that a piece only bobs
const AT_ONCE: usize = 6; // the largest of one picture,
const TOGETHER: usize = 48; // and so many in all

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    Water,
    Wood,
}

/// One of them: where it stands, how wide it is and when it began, by the clock of the dust.
#[derive(Clone, Copy, Debug)]
pub struct Splash {
    pub of: Of,
    pub place: Way,
    pub wide: f64,
    pub began: f64,
}

/// How high the middle of a body was in the last picture, and when it last went under.
#[derive(Clone, Copy)]
struct Was {
    high: f64,
    under: f64,
}

#[derive(Default)]
pub struct Wet {
    pub live: Vec<Splash>,
    was: Vec<Was>,
}

/// Where the middle of *block* is in that *pose*.
fn middle(block: &Block, pose: &Pose) -> Way {
    let own = block.middle();
    let turned = pose.spin.map_or([0.0; 3], |spin| spin.shift(pose.angle, own));
    plus(plus(own, turned), pose.way)
}

impl Wet {
    /// Go on to the picture in which the pieces have those *poses*, *seconds* after the last one;
    /// the *dust* has made the same step. *home*: the share of the way home that is over; *lasts*:
    /// the seconds of a splash, and of splinters.
    pub fn step(
        &mut self,
        (scene, dust): (&Scenery, &Dust),
        poses: &[Pose],
        home: f64,
        seconds: f64,
        lasts: [f64; 2],
    ) {
        let (clock, size) = (dust.clock(), scene.whole.diagonal());
        self.live.retain(|own| clock - own.began < lasts[usize::from(own.of == Of::Wood)]);
        let now = |own: &Body| {
            let pose = &poses[own.pieces[0]];
            (pose, middle(&own.block, pose))
        };
        if self.was.len() != scene.bodies.len() {
            let was = |own| Was { high: now(own).1[1], under: f64::NEG_INFINITY };
            self.was = scene.bodies.iter().map(was).collect();
        }
        let mut found: Vec<(Of, Way, f64)> = Vec::new();
        for (number, body) in scene.bodies.iter().enumerate() {
            let (pose, at) = now(body);
            let was = &mut self.was[number];
            let before = std::mem::replace(&mut was.high, at[1]);
            if home > 0.0 || seconds <= 0.0 || pose.faded >= 1.0 {
                continue;
            }
            let fast = (before - at[1]) / seconds / size;
            let hits = dust.hits.iter().filter(|own| own.0 == number).map(|own| own.1);
            let lands = hits.filter(|own| own.hard >= LIGHT).last();
            let is_down = lands.is_some_and(|own| own.place[1] <= LEVEL);
            if before > LEVEL && (at[1] <= LEVEL && fast > SLOW || is_down) {
                if clock - std::mem::replace(&mut was.under, clock) > AGAIN {
                    let share = SOFTLY + (1.0 - SOFTLY) * (fast / FASTEST).clamp(0.0, 1.0);
                    let all = along(&body.block, pose, at, size).into_iter();
                    found.extend(all.map(|(place, wide)| (Of::Water, place, share * wide)));
                }
            } else if let Some(own) = lands.filter(|_| !is_down) {
                let hard = own.hard / scene.strongest.max(own.hard);
                let wide = 2.0 * own.half[0].max(own.half[1]) * hard;
                found.push((Of::Wood, own.place, wide));
            }
        }
        for &number in dust.left.iter().filter(|_| home <= 0.0) {
            let block = &scene.bodies[number].block;
            let [x, _, z] = block.middle();
            if block.low[1] > LEVEL {
                found.push((Of::Wood, [x, block.low[1], z], block.diagonal()));
            }
        }
        let wide = |own: &(Of, Way, f64)| match own.0 {
            Of::Water => own.2.clamp(LEAST * size, MOST * size),
            Of::Wood => own.2.clamp(LEAST * size, SPLINTERS * size),
        };
        found.sort_by(|one, other| wide(other).total_cmp(&wide(one)));
        let room = TOGETHER.saturating_sub(self.live.len()).min(AT_ONCE);
        let new = found.iter().take(room);
        self.live.extend(new.map(|own| Splash {
            of: own.0,
            place: own.1,
            wide: wide(own),
            began: clock,
        }));
    }
}

/// (where, how wide) the water comes up at *block* that goes under with that *pose*, its middle
/// *at*: once, or several times along what is long and lies.
fn along(block: &Block, pose: &Pose, [x, _, z]: Way, size: f64) -> Vec<(Way, f64)> {
    let half: Way = std::array::from_fn(|axis| 0.5 * (block.high[axis] - block.low[axis]));
    let longest = (0..3).max_by(|&one, &other| half[one].total_cmp(&half[other])).unwrap_or(0);
    let mut way = [0.0; 3];
    way[longest] = half[longest];
    if let Some(spin) = pose.spin {
        way = plus(way, turn::shift(&spin.axis, pose.angle, &[0.0; 3], &way));
    }
    let long = 2.0 * length([way[0], 0.0, way[2]]);
    let thick = half.iter().sum::<f64>() - half[longest]; // the middle of the two others, whole
    let wide = (WIDER * thick).max(LEAST * size);
    let many = ((long / wide).round() as usize).clamp(1, ROW);
    let wide = wide.max(long / many as f64);
    let share = |at: usize| 2.0 * (at as f64 + 0.5) / many as f64 - 1.0;
    let place = |at| [x + share(at) * way[0], LEVEL, z + share(at) * way[2]];
    (0..many).map(|at| (place(at), wide)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dust::{Moment, bodies};
    use crate::raised::Like;
    use crate::shape::UPRIGHT;

    fn floats(blocks: &[Block]) -> Scenery {
        let whole = Block { low: [-5.0, -1.0, -2.0], high: [5.0, 9.0, 2.0] };
        let alone: Vec<Vec<usize>> = (0..blocks.len()).map(|own| vec![own]).collect();
        let like = |number| Like { number, lasts: 3.0, out: 2.0 };
        Scenery {
            blocks: blocks.to_vec(),
            whole,
            ground: -1.0,
            bodies: bodies(blocks, &alone, whole.diagonal()),
            breaks: vec![false; blocks.len()],
            strongest: 1.0,
            apart: true,
            likes: [like(0), like(1)],
        }
    }

    /// Lets the pieces fall as *way* says for each second; what has come up in the end.
    fn falls(scene: &Scenery, way: impl Fn(f64) -> f64, home: f64) -> Vec<Splash> {
        let (mut wet, mut dust, mut found) = (Wet::default(), Dust::default(), Vec::new());
        for step in 0..=60 {
            let poses: Vec<Pose> = scene
                .blocks
                .iter()
                .map(|_| Pose::new([0.0, way(f64::from(step) * 0.05), 0.0], 0.0, 0.0))
                .collect();
            let ways: Vec<Way> = poses.iter().map(|own| own.way).collect();
            let now = Moment { ways: &ways, faded: &vec![0.0; ways.len()], hits: &[], home };
            dust.step(scene, &now, 0.05, 0.0, |_| false, &mut || 0.5);
            wet.step((scene, &dust), &poses, home, 0.05, [9.0; 2]);
            let clock = dust.clock();
            found.extend(wet.live.iter().filter(|own| own.began == clock).copied());
        }
        found
    }

    #[test]
    fn what_falls_into_the_water_splashes_once_and_what_floats_never() {
        let mast = Block { low: [-0.2, 2.0, -0.2], high: [0.2, 6.0, 0.2] };
        let hull = Block { low: [-5.0, -1.0, -2.0], high: [5.0, 0.8, 2.0] };
        let scene = floats(&[mast, hull]);
        let all = falls(&scene, |at| -4.0 * at * at, 0.0);
        assert_eq!(all.len(), 1, "{all:?}");
        assert!(all[0].of == Of::Water && all[0].place == [0.0, LEVEL, 0.0]);
        assert!(falls(&scene, |_| 0.0, 0.0).is_empty(), "nothing moves");
        // It bobs up and down where it went under.
        let bobs = |at: f64| if at < 1.0 { -4.0 * at * at } else { -4.0 + 0.3 * (9.0 * at).sin() };
        assert_eq!(falls(&scene, bobs, 0.0).len(), 1);
        assert!(falls(&scene, |at| -4.0 * at * at, 0.5).is_empty(), "on its way home");
    }

    #[test]
    fn a_mast_that_lies_throws_up_water_all_along() {
        let mast = Block { low: [-0.2, 0.0, -0.2], high: [0.2, 8.0, 0.2] };
        let lies = Pose::turned(
            [0.0; 3],
            crate::shape::about([0.0, 0.0, 1.0], std::f64::consts::FRAC_PI_2),
            mast.middle(),
        );
        let all = along(&mast, &lies, [1.0, 0.0, 3.0], 13.0);
        assert_eq!(all.len(), ROW);
        assert!(all.iter().all(|own| (own.0[2] - 3.0).abs() < 1e-9 && own.0[1] == LEVEL));
        let far = all.iter().map(|own| own.0[0] - 1.0).fold(0.0, f64::max);
        assert!((far - 3.0).abs() < 1e-9, "{far}");
        let stands = Pose::turned([0.0; 3], crate::shape::about(UPRIGHT, 1.0), mast.middle());
        assert_eq!(along(&mast, &stands, [0.0; 3], 13.0).len(), 1);
    }
}
