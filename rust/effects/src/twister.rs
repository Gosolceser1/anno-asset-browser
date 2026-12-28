//! The whirlwind itself: a column of dust that turns, narrow on the ground and wide above, and
//! carries the pieces with it. Each cloud goes up round and round and comes again below. All of
//! it is the viewer's own; how a cloud looks says the dust of the game.
use std::f64::consts::TAU;

use crate::scene::{Scene, smooth};
use crate::shape::Way;

const CLOUDS: usize = 140;
const FOOT: usize = 40; // clouds more of the ring on the ground that it draws in
const RISES: f64 = 2.4; // seconds in which a cloud gets from the ground to the top
const TURNS: f64 = 2.0; // and how often it goes round meanwhile, if it were as fast all the way;
const SLOWER: f64 = 0.35; // but the wider the column the slower it is: so much is lost at the top
// Of a turn, and of its time: with two numbers that have nothing to do with each other the clouds
// are spread over all of the column. With one for both they stood in a single line that winds up.
const APART: [f64; 2] = [0.754_877_666_246_693, 0.569_840_290_998_053];
// Each cloud stands off that order by up to so much of a turn and of its time, goes up so much less
// or more, and is so much smaller or larger: in strict order they were a pattern like an egg box.
const STRAYS: [f64; 2] = [0.06, 0.05];
const TOPS: f64 = 0.14;
const SIZES: f64 = 0.3;
// Of the model's size:
const HIGH: f64 = 0.95;
const WIDE: [f64; 2] = [0.05, 0.33]; // on the ground and at the top
const LARGE: [f64; 2] = [0.055, 0.12]; // half of how wide a cloud is, there and there
const SWAYS: f64 = 0.05; // so far its top is blown aside
const COMES: f64 = 0.12; // shares of its way up in which a cloud comes
const GOES: f64 = 0.35; // and goes
const THICK: f64 = 0.3;
// The ring of dust on the ground: seconds in which a cloud of it is drawn in, and how often that goes
// round meanwhile, faster and faster; how far out it begins and ends, how high, how large.
const DRAWN: f64 = 1.6;
const ROUNDS: f64 = 0.8;
const RING: [f64; 2] = [0.36, 0.08];
const LOW: [f64; 2] = [0.03, 0.06];
const PUFFS: [f64; 2] = [0.05, 0.075];
const DUSTY: f64 = 0.35;

/// -1 to 1, without any order, the same each time for the cloud *number*.
fn stray(number: usize, salt: f64) -> f64 {
    let own = (number as f64 * 12.9898 + salt * 78.233).sin() * 43_758.545_3;
    2.0 * own.rem_euclid(1.0) - 1.0
}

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

/// The clouds at the second *clock* of the wind; *shown*: how much of it is there, 0 to 1; *brings*:
/// it carries the pieces home. Then these go round the other way (`Scene::whirled`), and so does it.
pub fn clouds(scene: &Scene, clock: f64, shown: f64, brings: bool) -> Vec<Cloud> {
    if shown <= 0.0 {
        return Vec::new();
    }
    let between = |[low, top]: [f64; 2], share: f64| (low + (top - low) * share) * scene.size;
    // How far one is on its way, and at which side of the column that began.
    let begun = |number: usize, long: f64| {
        let [turned, gone] = [0, 1].map(|at| {
            APART[at] * number as f64 + STRAYS[at] * stray(number, at as f64)
        });
        (turned.rem_euclid(1.0), (clock / long + gone).rem_euclid(1.0))
    };
    let sense = if brings { -1.0 } else { 1.0 };
    let rises = |number: usize| {
        let (turned, up) = begun(number, RISES);
        let angle = TAU * (turned + sense * TURNS * (up - SLOWER * up * up));
        let top = HIGH * (1.0 + TOPS * stray(number, 2.0));
        let high = scene.ground + top * scene.size * up;
        let [x, y, z] = scene.around(between(WIDE, up.powf(1.2)), angle, high);
        let blown = SWAYS * scene.size * up;
        let place = [
            x + blown * (1.3 * clock + 2.5 * up).sin(),
            y,
            z + blown * (1.1 * clock + 2.0 * up).cos(),
        ];
        let there = smooth(up / COMES) * (1.0 - smooth((up - 1.0 + GOES) / GOES));
        let size = between(LARGE, up) * (1.0 + SIZES * stray(number, 3.0));
        let age = RISES * up;
        Cloud { place, size, thick: THICK * there * shown, turn: TAU * turned, age }
    };
    let drawn_in = |number: usize| {
        let (turned, gone) = begun(number, DRAWN);
        let angle = TAU * (turned + sense * ROUNDS * gone * gone);
        let high = scene.ground + between(LOW, gone);
        let there = smooth(gone / 0.3) * (1.0 - smooth((gone - 0.7) / 0.3));
        Cloud {
            place: scene.around(between(RING, gone), angle, high),
            size: between(PUFFS, gone),
            thick: DUSTY * there * shown,
            turn: TAU * turned,
            age: DRAWN * gone,
        }
    };
    let all = (0..CLOUDS).map(rises).chain((CLOUDS..CLOUDS + FOOT).map(drawn_in));
    all.filter(|own| own.thick > 0.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::{Block, length, minus, plus, shorter};

    fn scene() -> Scene {
        let whole = Block { low: [-2.0, 0.0, -1.0], high: [2.0, 3.0, 1.0] };
        let size = whole.diagonal();
        Scene { whole, ground: 0.0, size, toward: [0.0, 1.0], throws: Vec::new() }
    }

    #[test]
    fn no_cloud_leaps_while_it_is_seen_and_all_stand_over_the_ground() {
        let scene = scene();
        let far = |at: f64| -> Vec<Cloud> { clouds(&scene, at, 1.0, false) };
        for step in 0..400 {
            let at = f64::from(step) * 0.02;
            let (one, next) = (far(at), far(at + 0.02));
            assert!(one.iter().all(|own| own.place[1] >= 0.0 && own.thick <= THICK.max(DUSTY)));
            for own in one.iter().filter(|own| own.thick > 0.02) {
                // Its turn says which one it is.
                let near = |other: &&Cloud| {
                    other.turn == own.turn && (other.age - own.age - 0.02).abs() < 1e-9
                };
                let other = next.iter().find(near).expect("it goes on");
                let moved = length(minus(other.place, own.place));
                assert!(moved < 0.05 * scene.size, "{moved} at {at}");
            }
        }
    }

    #[test]
    fn it_is_narrow_below_and_wide_above_and_gone_when_nothing_of_it_is_shown() {
        let scene = scene();
        let all = clouds(&scene, 3.0, 1.0, false);
        let wide = |low: f64, high: f64| {
            let own = all.iter().filter(|own| (low..high).contains(&(own.place[1] / scene.size)));
            own.map(|own| own.place[0].hypot(own.place[2])).fold(0.0, f64::max)
        };
        assert!(wide(2.0 * LOW[1], 0.25) < 0.6 * wide(0.6, 1.0));
        assert!(clouds(&scene, 3.0, 0.0, false).is_empty());
    }

    /// Else the pieces would fly against the wind that carries them.
    #[test]
    fn it_turns_with_the_pieces() {
        let scene = scene();
        let block = Block { low: [1.0, 0.0, 0.5], high: [1.5, 1.0, 0.7] };
        let side = |own: Way| own[2].atan2(own[0]);
        let turned = |from: f64, to: f64| shorter(to - from);
        let at = |left: f64| side(plus(block.middle(), scene.whirled(&block, left).0));
        for (brings, piece) in
            [(false, turned(at(0.5), at(0.51))), (true, turned(at(0.51), at(0.5)))]
        {
            let [one, next] = [3.0, 3.01].map(|at| clouds(&scene, at, 1.0, brings));
            let low = one.iter().find(|own| own.age > 0.5 && own.age < 1.0).unwrap();
            let same = |own: &&Cloud| own.turn == low.turn && own.age > low.age;
            let next = next.iter().find(same).unwrap();
            assert!(turned(side(low.place), side(next.place)) * piece > 0.0, "brings: {brings}");
        }
    }

    /// Else it is a line that winds up instead of a column.
    #[test]
    fn clouds_stand_on_all_its_sides_at_every_height() {
        let scene = scene();
        for step in 0..100 {
            let all = clouds(&scene, 0.13 * f64::from(step), 1.0, step % 2 == 0);
            for low in [0.15, 0.4, 0.65] {
                let at = |own: &&Cloud| (low..low + 0.25).contains(&(own.place[1] / scene.size));
                let own: Vec<_> = all.iter().filter(at).map(|own| own.place).collect();
                let middle = |axis: usize| own.iter().map(|own| own[axis]).sum::<f64>();
                let [x, z] = [0, 2].map(|axis| middle(axis) / own.len() as f64);
                let side = |own: &[f64; 3]| (own[2] - z).atan2(own[0] - x).rem_euclid(TAU);
                let sides = own.iter().map(|own| (6.0 * side(own) / TAU) as usize % 6);
                let sides: std::collections::BTreeSet<_> = sides.collect();
                assert_eq!(sides.len(), 6, "at {step}, from {low} up: {sides:?}");
            }
        }
    }
}
