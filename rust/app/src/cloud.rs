//! One soft cloud out of a game's own churning dust: all dust is built from it. The twin of
//! app/dust_cloud.py.
//!
//! The game puffs its particles out of one spot, where they are small, many and dense. A cloud
//! that rolls over the ground has no such spot, so the small ones are faded out; how wide what is
//! left looks, and how dense, is measured in it. Particles, pictures and movement stay the game's.
use anno_effects::billows::Course;
use anno_effects::raised::{self, Grain, Like};
use anno_files::rdp::Rdp;

const YOUNG: f64 = 0.4; // of the largest: a particle is not seen below,
const GROWN: f64 = 0.75; // and all there above
const MOMENTS: usize = 24; // of the effect that are measured
pub const DENSE: f64 = 0.96; // what the middle of the thickest cloud hides of what is behind it

pub struct Cloud {
    /// Without its small particles, and without the shade that it throws on itself: each cloud
    /// had its own dark side, and many of them were a row of balls.
    pub effect: Rdp,
    /// Half of the width that one sees, and its middle, in the effect's own size.
    pub half: f64,
    pub middle: [f64; 3],
    /// How many times as dense as in the file it is at its thickest.
    pub denser: f64,
}

impl Cloud {
    /// None where nothing of the *effect* can be seen.
    pub fn new(mut effect: Rdp) -> Option<Self> {
        let largest = effect.ticks.iter().map(|own| own.scale[0]).fold(0.0, f64::max);
        if largest <= 0.0 {
            return None;
        }
        for own in &mut effect.ticks {
            let share = (own.scale[0] / largest - YOUNG) / (GROWN - YOUNG);
            own.color[3] *= anno_effects::scene::smooth(share);
        }
        effect.self_occlusion = false;
        let there: Vec<_> = (0..MOMENTS)
            .flat_map(|moment| effect.live(effect.duration() * moment as f64 / MOMENTS as f64))
            .map(|own| own.tick)
            .filter(|own| own.color[3] > 0.0)
            .collect();
        let whole: f64 = there.iter().map(|own| own.color[3]).sum();
        if whole <= 0.0 {
            return None;
        }
        let mean = |value: &dyn Fn(&anno_files::rdp::Tick) -> f64| {
            there.iter().map(|own| own.color[3] * value(own)).sum::<f64>() / whole
        };
        let middle: [f64; 3] = std::array::from_fn(|axis| mean(&|own| own.place[axis]));
        let away = |own: &anno_files::rdp::Tick, axis: usize| own.place[axis] - middle[axis];
        let spread = mean(&|own| away(own, 0).powi(2) + away(own, 2).powi(2)).sqrt();
        let wide = 0.5 * mean(&|own| own.scale[0]);
        // What lies before the middle, as if each particle thinned out evenly to its edge.
        let before = there.iter().map(|own| {
            let far = (0..3).map(|axis| away(own, axis).powi(2)).sum::<f64>().sqrt();
            own.color[3] * (1.0 - far / (0.5 * own.scale[0]).max(1e-6)).max(0.0)
        });
        let before = before.sum::<f64>() / MOMENTS as f64;
        let densest = there.iter().map(|own| own.color[3]).fold(0.0, f64::max);
        let denser = (-(1.0 - DENSE).ln() / before.max(1e-6)).min(1.0 / densest);
        Some(Self { effect, half: spread + 0.7 * wide, middle, denser })
    }

    /// Where it is drawn so that its middle is at *place*, *size* half as wide as one sees it,
    /// *tall* of that upward, and turned by *turn*: column by column.
    pub fn matrix(&self, place: [f64; 3], size: f64, turn: f64, tall: f64) -> [f64; 16] {
        let scale = size / self.half;
        let (sin, cos) = turn.sin_cos();
        let columns = [
            [cos * scale, 0.0, -sin * scale],
            [0.0, scale * tall, 0.0],
            [sin * scale, 0.0, cos * scale],
        ];
        let mut found = [0.0; 16];
        for axis in 0..3 {
            for (number, column) in columns.iter().enumerate() {
                found[4 * number + axis] = column[axis];
            }
            let off: f64 = (0..3).map(|own| columns[own][axis] * self.middle[own]).sum();
            found[12 + axis] = place[axis] - off;
        }
        found[15] = 1.0;
        found
    }
}

/// How the dust of the *effect* goes, which plays so many times *slower* than its file says, as
/// the course with that *number*; None without particles.
pub fn course(effect: &Rdp, slower: f64, number: usize) -> Option<(Course, Like)> {
    let grains = |share: f64| {
        let live = effect.live(effect.duration() * share).into_iter();
        live.map(|own| Grain {
            place: own.tick.place,
            wide: own.tick.scale[0],
            high: own.tick.scale[1],
            thick: own.tick.color[3],
        })
        .collect()
    };
    let found = raised::course(effect.center, grains)?;
    let out = found.0.last()?[0];
    Some((found, Like { number, lasts: effect.duration() * slower, out }))
}
