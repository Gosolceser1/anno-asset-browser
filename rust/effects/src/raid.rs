//! An airship flies over a building and drops bombs on it, one after the other: each one ends at
//! the roof that it breaks, and the last one brings down what is left. How it flies and when it
//! drops is a look of the viewer. Times are seconds of the show, before it is slowed down.
use crate::barrage::{chosen, meets};
use crate::groups::{Group, largest};
use crate::scene::{Scene, Strike};
use crate::shape::{Block, Way, length, minus};
use crate::targets::{Sight, way_down};
use crate::volley::Strikes;

const ACROSS: f64 = 150.0; // degrees from the way to the camera: it comes over that, goes away
// over the building and shows its belly and one side
const OVER: f64 = 0.55; // of the building's diagonal: so far over its top the ship flies at least,
const CLEAR: f64 = 0.8; // and so many times as far as the ship is high
const FAST: f64 = 0.22; // of its own length that the ship flies in a second: it is heavy
const FIRST: f64 = 4.2; // seconds until the first bomb leaves it: one sees it come
const APART: f64 = 1.1; // between two,
const LAST: f64 = 2.0; // and before the last one
const FALLS: [f64; 2] = [1.8, 2.6]; // seconds that a bomb falls, at least and at the most
const PULL: f64 = 0.9; // of the building's diagonal, a second and a second: how fast it falls
const SHAFT: f64 = 0.42; // of the ship's height under its middle: there the bombs come out
const HARD: [f64; 2] = [0.45, 1.0]; // how hard a small one hits, and the last one
const LARGER: f64 = 1.6; // the last one beside the others
const SPREADS: f64 = 0.05; // seconds between two pieces that one bomb takes with it
const DIVES: f64 = 80.0; // degrees at which it comes: so the roof is seen from there

/// An airship of the game and what it drops, each around its own middle and as large as the game
/// has it. The nose of the ship is along z.
#[derive(Clone, Copy, Debug)]
pub struct Airship {
    pub ship: Block,
    pub bomb: Block,
}

/// One bomb: where it leaves the ship and where it ends, and when.
#[derive(Clone, Copy, Debug)]
pub struct Bomb {
    pub from: Way,
    pub end: Way,
    pub drops: f64,
    pub hits: f64,
    /// How many times as large as the game's it is, and half of how thick then.
    pub larger: f64,
    pub thick: f64,
}

/// A bomb in the air: where its foot is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Falling {
    pub place: Way,
    pub larger: f64,
}

pub struct Raid {
    pub bombs: Vec<Bomb>,
    pub strikes: Strikes,
    /// The level unit way (x, z) in which the ship flies, and how fast.
    pub way: [f64; 2],
    pub speed: f64,
    /// How high and how long the ship is.
    pub tall: f64,
    pub long: f64,
    /// Where its middle is when the first bomb leaves it.
    over: Way,
}

impl Raid {
    /// Of that *airship* over the *groups* of
    /// the *scene*, *held* by those, with these *points*.
    pub fn new(
        groups: &[Group],
        held: &[Vec<usize>],
        scene: &Scene,
        points: &[Vec<Way>],
        airship: &Airship,
    ) -> Self {
        let whole = scene.whole;
        let (middle, diagonal) = (whole.middle(), whole.diagonal());
        let sides =
            |own: &Block| -> Way { std::array::from_fn(|axis| own.high[axis] - own.low[axis]) };
        let ([_, tall, long], [wide, _, deep]) = (sides(&airship.ship), sides(&airship.bomb));
        // It comes from behind the camera on one side, and flies away on the other.
        let turned = scene.toward[0].atan2(scene.toward[1]) + ACROSS.to_radians();
        let way = [turned.sin(), turned.cos()];
        let speed = FAST * long;
        let high = whole.high[1] + (OVER * diagonal).max(CLEAR * tall);
        let mut chosen = chosen(groups, held, scene);
        // As it flies over them.
        let along = |own: Way| (own[0] - middle[0]) * way[0] + (own[2] - middle[2]) * way[1];
        let at = |number: usize| along(groups[number].block.middle());
        chosen.sort_by(|a, b| at(a.0).total_cmp(&at(b.0)));
        let taken: Vec<usize> = chosen.iter().flat_map(|own| own.1.iter().copied()).collect();
        let rest: Vec<usize> = (0..groups.len()).filter(|own| !taken.contains(own)).collect();
        if let Some(heaviest) = largest(rest.iter().copied(), |&own| groups[own].weight) {
            chosen.push((heaviest, rest));
        }
        let sight =
            Sight::new(points, way_down(way.map(|own| -own), DIVES.to_radians()), scene.size);
        let last = chosen.len().saturating_sub(1);
        let mut drops = FIRST;
        let turns: Vec<f64> = (0..chosen.len())
            .map(|number| {
                if number > 0 {
                    drops += if number == last { LAST } else { APART };
                }
                drops
            })
            .collect();
        // Over the middle of the building it is halfway between the first bomb and the last one:
        // a bomb goes on as fast as the ship flew, so it leaves it before that.
        let leaves = high - SHAFT * tall;
        let time = |end: f64| {
            (2.0 * (leaves - end).max(0.0) / (PULL * diagonal)).sqrt().clamp(FALLS[0], FALLS[1])
        };
        let halfway = 0.5 * (FIRST + turns.last().copied().unwrap_or(FIRST)) + time(middle[1]);
        let back = speed * (halfway - FIRST);
        let over = [middle[0] - way[0] * back, high, middle[2] - way[1] * back];
        let (bombs, strikes) = (Vec::new(), Strikes::new());
        let mut own = Self { bombs, strikes, way, speed, tall, long, over };
        for (number, ((target, mut taken), drops)) in chosen.into_iter().zip(turns).enumerate() {
            let block = &groups[target].block;
            let end = sight.middle_of(target, scene.ground).unwrap_or_else(|| meets(block, scene));
            let mut from = own.ship(drops);
            from[1] = leaves;
            let larger = if number == last { LARGER } else { 1.0 };
            let bomb = Bomb {
                from,
                end,
                drops,
                hits: drops + time(end[1]),
                larger,
                thick: 0.5 * larger * wide.max(deep),
            };
            let way = bomb.way(1.0);
            let far = |&other: &usize| length(minus(groups[other].block.middle(), end));
            taken.sort_by(|a, b| far(a).total_cmp(&far(b)));
            for (turn, other) in taken.into_iter().enumerate() {
                let met = other == target;
                let late = if met { 0.0 } else { SPREADS * turn.min(6) as f64 };
                let hard = HARD[usize::from(number == last)];
                let strike = Strike { hard, place: met.then_some(end), way };
                own.strikes.insert(other, (bomb.hits + late, strike));
            }
            own.bombs.push(bomb);
        }
        own
    }

    /// Where the middle of the ship is then.
    pub fn ship(&self, seconds: f64) -> Way {
        let far = self.speed * (seconds - FIRST);
        let [x, y, z] = self.over;
        [x + self.way[0] * far, y, z + self.way[1] * far]
    }

    /// The bombs that are in the air then.
    pub fn at(&self, seconds: f64) -> Vec<Falling> {
        let flies = |bomb: &Bomb| {
            let share = (seconds - bomb.drops) / (bomb.hits - bomb.drops);
            let falls = 0.0 < share && share < 1.0;
            falls.then(|| Falling { place: bomb.along(share), larger: bomb.larger })
        };
        self.bombs.iter().filter_map(flies).collect()
    }
}

impl Bomb {
    /// Where it is after that *share* of its fall: level it goes on evenly, down faster and
    /// faster.
    pub fn along(&self, share: f64) -> Way {
        let on =
            |axis: usize, share: f64| self.from[axis] + (self.end[axis] - self.from[axis]) * share;
        [on(0, share), on(1, share * share), on(2, share)]
    }

    /// The unit way in which it falls then: its nose goes down as it does.
    pub fn way(&self, share: f64) -> Way {
        let [x, y, z] = minus(self.end, self.from);
        let way = [x, 2.0 * y * share, z];
        let long = length(way);
        if long < 1e-9 { [0.0, -1.0, 0.0] } else { way.map(|own| own / long) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weights::carriers;

    #[test]
    fn each_bomb_leaves_the_ship_and_ends_on_what_it_breaks() {
        let block = |low: f64, high: f64, wide: f64| Block {
            low: [-wide, low, -wide],
            high: [wide, high, wide],
        };
        let blocks = [block(0.0, 3.0, 4.0), block(3.0, 6.0, 3.9), block(6.0, 6.5, 1.0)];
        let groups: Vec<Group> = blocks
            .iter()
            .enumerate()
            .map(|(number, own)| Group {
                number,
                pieces: vec![number],
                block: *own,
                reach: *own,
                weight: [1.0, 0.8, 0.1][number],
            })
            .collect();
        let whole = block(0.0, 6.5, 4.0);
        let size = whole.diagonal();
        let scene = Scene { whole, ground: 0.0, size, toward: [0.0, 1.0], throws: Vec::new() };
        let ship = Block { low: [-2.0, -3.0, -7.0], high: [2.0, 3.0, 7.0] };
        let bomb = Block { low: [-0.1, -0.3, -0.1], high: [0.1, 0.3, 0.1] };
        let points = crate::targets::on_boxes(&blocks);
        let own = Raid::new(&groups, &carriers(&blocks), &scene, &points, &Airship { ship, bomb });
        assert_eq!(own.strikes.len(), 3, "nothing is left standing");
        for bomb in &own.bombs {
            assert!(bomb.from[1] < own.ship(bomb.drops)[1] && bomb.from[1] > whole.high[1]);
            assert!(length(minus(bomb.along(1.0), bomb.end)) < 1e-9);
            assert!(bomb.way(1.0)[1] < bomb.way(0.1)[1], "its nose goes down");
        }
        assert!(own.at(0.0).is_empty() && !own.at(own.bombs[0].drops + 0.5).is_empty());
        assert!(own.ship(0.0)[2] > 4.0 && own.ship(12.0)[2] < -4.0, "it does not fly over it");
    }
}
