//! The whirlwind itself: a column of dust that turns, narrow on the ground and wide above, and
//! carries the pieces with it. Each cloud goes up round and round and comes again below. All of
//! it is the viewer's own; how a cloud looks says the dust of the game.
use std::f64::consts::TAU;

use crate::scene::{Scene, smooth};
use crate::shape::Way;

const CLOUDS: usize = 96;
const RISES: f64 = 2.4; // seconds in which a cloud gets from the ground to the top
const TURNS: f64 = 2.0; // and how often it goes round meanwhile, if it were as fast all the way;
const SLOWER: f64 = 0.35; // but the wider the column the slower it is: so much is lost at the top
const APART: f64 = 0.618_033_988_749_895; // of a turn, and of its time: no two go together
// Of the model's size:
const HIGH: f64 = 0.95;
const WIDE: [f64; 2] = [0.05, 0.33]; // on the ground and at the top
const LARGE: [f64; 2] = [0.055, 0.12]; // half of how wide a cloud is, there and there
const SWAYS: f64 = 0.05; // so far its top is blown aside
const COMES: f64 = 0.12; // shares of its way up in which a cloud comes
const GOES: f64 = 0.35; // and goes
const THICK: f64 = 0.55;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cloud {
    pub place: Way,
    /// Half of how wide it is, and how thick, 0 to 1.
    pub size: f64,
    pub thick: f64,
    pub turn: f64,
    /// Seconds since it came up from the ground.
    pub age: f64,
}

/// The clouds at the second *clock* of the wind; *shown*: how much of it is there, 0 to 1.
pub fn clouds(scene: &Scene, clock: f64, shown: f64) -> Vec<Cloud> {
    if shown <= 0.0 {
        return Vec::new();
    }
    let between = |[low, top]: [f64; 2], share: f64| (low + (top - low) * share) * scene.size;
    let one = |number: usize| {
        let own = number as f64 * APART;
        let up = (clock / RISES + own).rem_euclid(1.0);
        let angle = TAU * (own + TURNS * (up - SLOWER * up * up));
        let high = scene.ground + HIGH * scene.size * up;
        let [x, y, z] = scene.around(between(WIDE, up.powf(1.2)), angle, high);
        let blown = SWAYS * scene.size * up;
        let place = [
            x + blown * (1.3 * clock + 2.5 * up).sin(),
            y,
            z + blown * (1.1 * clock + 2.0 * up).cos(),
        ];
        let there = smooth(up / COMES) * (1.0 - smooth((up - 1.0 + GOES) / GOES));
        let (size, age) = (between(LARGE, up), RISES * up);
        Cloud { place, size, thick: THICK * there * shown, turn: TAU * own, age }
    };
    (0..CLOUDS).map(one).filter(|own| own.thick > 0.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::{Block, length, minus};

    fn scene() -> Scene {
        let whole = Block { low: [-2.0, 0.0, -1.0], high: [2.0, 3.0, 1.0] };
        let size = whole.diagonal();
        Scene { whole, ground: 0.0, size, toward: [0.0, 1.0], throws: Vec::new() }
    }

    #[test]
    fn no_cloud_leaps_while_it_is_seen_and_all_stand_over_the_ground() {
        let scene = scene();
        let far = |at: f64| -> Vec<Cloud> { clouds(&scene, at, 1.0) };
        for step in 0..400 {
            let at = f64::from(step) * 0.02;
            let (one, next) = (far(at), far(at + 0.02));
            assert!(one.iter().all(|own| own.place[1] >= 0.0 && own.thick <= THICK));
            for own in one.iter().filter(|own| own.thick > 0.02 && own.age < RISES - 0.02) {
                let near = |other: &&Cloud| (other.age - own.age - 0.02).abs() < 1e-9;
                let other = next.iter().find(near).expect("it goes on");
                let moved = length(minus(other.place, own.place));
                assert!(moved < 0.05 * scene.size, "{moved} at {at}");
            }
        }
    }

    #[test]
    fn it_is_narrow_below_and_wide_above_and_gone_when_nothing_of_it_is_shown() {
        let scene = scene();
        let all = clouds(&scene, 3.0, 1.0);
        let wide = |low: f64, high: f64| {
            let own = all.iter().filter(|own| (low..high).contains(&(own.place[1] / scene.size)));
            own.map(|own| own.place[0].hypot(own.place[2])).fold(0.0, f64::max)
        };
        assert!(wide(0.0, 0.2) < 0.5 * wide(0.6, 1.0));
        assert!(clouds(&scene, 3.0, 0.0).is_empty());
    }
}
