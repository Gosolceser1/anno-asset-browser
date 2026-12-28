//! A volcano behind a building erupts and throws its rocks at it: some land beside it, each of the
//! others breaks what it hits, and the last and largest one brings down what is left. The
//! mountain, its eruption and its rocks are the game's. How far away it stands, how large it is
//! there and which rock flies when is a look of the viewer. Lengths are shares of the building's
//! diagonal, times are seconds of the show, before it is slowed down; it erupts from 0 on.
use crate::barrage::{chosen, level, meets};
use crate::groups::{Group, largest};
use crate::home::soft;
use crate::scene::{Scene, Strike};
use crate::shape::{Way, length, minus};
use crate::targets::{Sight, way_down};
use crate::volley::Strikes;

const FAR: f64 = 18.0; // from the building to the mountain,
const HIGH: f64 = 5.5; // whose crater is so high over the ground
const ASIDE: f64 = 22.0; // degrees: so far beside the building one sees it
const PULL: f64 = 1.2; // a second and a second: how fast what flies falls, the same for all
const STEEP: [f64; 3] = [41.0, 36.0, 46.0]; // degrees at which one after the other leaves it,
const LOBBED: f64 = 47.0; // and the last one
const LATER: f64 = 0.1; // seconds after the first lava the first one leaves it,
const APART: [f64; 3] = [0.8, 0.65, 0.95]; // so many between two, one after the other,
const LAST: f64 = 2.1; // and before the last one
const THICK: f64 = 0.03; // half of how thick a rock is,
const LARGER: f64 = 1.75; // and the last one beside the others
const HARD: [f64; 2] = [0.45, 1.0]; // how hard a small one hits, and the last one
const SPREADS: f64 = 0.05; // seconds between two pieces that one rock takes with it
/// Where those that miss land: how far from the middle of the building, and how many degrees
/// from the way to the mountain. None does that behind the camera or before it.
const MISSES: [[f64; 2]; 5] =
    [[1.15, -68.0], [0.95, 52.0], [1.55, -30.0], [1.05, 96.0], [1.35, -104.0]];
/// Which of them miss: the first two, and then every other one, as long as there are any.
const FIRST_MISS: usize = 2;
const ROLLS: f64 = 0.22; // so far one rolls on where it lands,
const STOPS: f64 = 1.1; // for so many seconds,
const HOPS: f64 = 0.05; // and so high it comes off the ground once more
const SINKS: f64 = 0.35; // of half its thickness: so deep it lies in the ground then
const GOES_THROUGH: f64 = 0.45; // seconds from the roof to the ground under it
/// How many different ones there are: the last one is the largest.
pub const KINDS: usize = 3;

/// A volcano of the game, in metres as its file has it: its foot is at the height 0.
#[derive(Clone, Copy, Debug)]
pub struct Volcano {
    /// Where the smoke and the lava come out of it.
    pub crater: Way,
    /// The second of its eruption at which it throws something for the first time.
    pub throws: f64,
}

/// One rock: where it leaves the mountain and where it lands, and when.
#[derive(Clone, Copy, Debug)]
pub struct Rock {
    pub from: Way,
    pub end: Way,
    pub flies: f64,
    pub hits: f64,
    /// Which of the game's it is, and half of how thick.
    pub kind: usize,
    pub thick: f64,
    /// It lands beside the building.
    pub misses: bool,
    /// Four times how high it goes over the straight way, in the middle of it.
    rises: f64,
    /// Where it lies in the end.
    pub lies: Way,
}

/// A rock as one sees it: where its middle is, which way it goes, and how long it has turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub number: usize,
    pub kind: usize,
    pub place: Way,
    pub way: Way,
    pub thick: f64,
    pub turns: f64,
    pub flies: bool,
}

pub struct Eruption {
    pub rocks: Vec<Rock>,
    pub strikes: Strikes,
    /// Where the middle of the crater would be on the ground, and how many times as large as in
    /// its file the mountain is.
    pub stands: Way,
    pub larger: f64,
    /// The level unit way (x, z) from the building to it.
    pub away: [f64; 2],
}

impl Eruption {
    /// Of that *volcano* behind the *groups* of the *scene*, *held* by those, with these *points*.
    pub fn new(
        groups: &[Group],
        held: &[Vec<usize>],
        scene: &Scene,
        points: &[Vec<Way>],
        volcano: &Volcano,
    ) -> Self {
        let (whole, ground) = (scene.whole, level(&scene.whole, scene.ground));
        let ([x, _, z], diagonal) = (whole.middle(), whole.diagonal());
        let away = turned(scene.toward.map(|own| -own), ASIDE);
        let far = |[to_x, to_z]: [f64; 2], far: f64| {
            [x + far * diagonal * to_x, ground, z + far * diagonal * to_z]
        };
        let stands = far(away, FAR);
        let from = [stands[0], ground + HIGH * diagonal, stands[2]];
        let larger = HIGH * diagonal / volcano.crater[1].max(1e-6);
        let mut chosen = chosen(groups, held, scene);
        let taken: Vec<usize> = chosen.iter().flat_map(|own| own.1.iter().copied()).collect();
        let rest: Vec<usize> = (0..groups.len()).filter(|own| !taken.contains(own)).collect();
        if let Some(heaviest) = largest(rest.iter().copied(), |&own| groups[own].weight) {
            chosen.push((heaviest, rest));
        }
        // They see the building from where they come: from behind it, and from above.
        let down = (HIGH * diagonal / (FAR * diagonal)).atan() + STEEP[0].to_radians();
        let seen = Scene { toward: away, ..scene.clone() };
        let sight = Sight::new(points, way_down(away, down), scene.size);
        let mut own = Self { rocks: Vec::new(), strikes: Strikes::new(), stands, larger, away };
        let mut flies = volcano.throws + LATER;
        let (last, mut misses) = (chosen.len().saturating_sub(1), MISSES.iter());
        for (number, (target, mut taken)) in chosen.into_iter().enumerate() {
            let is_last = number == last;
            let many = if number == 0 { FIRST_MISS } else { 1 };
            for &[off, turn] in misses.by_ref().take(many) {
                let end = far(turned(away, turn), off);
                own.throws((from, end), flies, (diagonal, false), true);
                flies += APART[own.rocks.len() % APART.len()];
            }
            if is_last && number > 0 {
                flies += LAST;
            }
            let block = &groups[target].block;
            let end = sight.middle_of(target, scene.ground).unwrap_or_else(|| meets(block, &seen));
            let rock = own.throws((from, end), flies, (diagonal, is_last), false);
            flies += APART[own.rocks.len() % APART.len()];
            let way = rock.way(1.0);
            let near = |&other: &usize| length(minus(groups[other].block.middle(), end));
            taken.sort_by(|a, b| near(a).total_cmp(&near(b)));
            for (turn, other) in taken.into_iter().enumerate() {
                let met = other == target;
                let late = if met { 0.0 } else { SPREADS * turn.min(6) as f64 };
                let hard = HARD[usize::from(is_last)];
                let strike = Strike { hard, place: met.then_some(end), way };
                own.strikes.insert(other, (rock.hits + late, strike));
            }
        }
        own
    }

    /// One more rock from the crater to its *end*; it leaves it at the second *flies*.
    fn throws(
        &mut self,
        (from, end): (Way, Way),
        flies: f64,
        (diagonal, is_last): (f64, bool),
        misses: bool,
    ) -> Rock {
        let number = self.rocks.len();
        let steep = if is_last { LOBBED } else { STEEP[number % STEEP.len()] };
        let (flat, down) = ((end[0] - from[0]).hypot(end[2] - from[2]), from[1] - end[1]);
        let rises = flat * steep.to_radians().tan() + down;
        let kind = if is_last { KINDS - 1 } else { number % (KINDS - 1) };
        let thick = THICK * diagonal * if is_last { LARGER } else { 1.0 };
        let ground = self.stands[1] + (1.0 - SINKS) * thick;
        let mut rock = Rock {
            from,
            end,
            flies,
            hits: flies + (2.0 * rises / (PULL * diagonal)).sqrt(),
            kind,
            thick,
            misses,
            rises,
            lies: [end[0], ground, end[2]],
        };
        if misses {
            rock.end[1] = ground;
            let [x, _, z] = rock.way(1.0);
            let flat = x.hypot(z).max(1e-9);
            rock.lies[0] += ROLLS * diagonal * x / flat;
            rock.lies[2] += ROLLS * diagonal * z / flat;
        }
        self.rocks.push(rock);
        rock
    }

    /// All rocks that have left the mountain by then: in the air, and where they lie.
    pub fn at(&self, seconds: f64) -> Vec<Seen> {
        let all = self.rocks.iter().enumerate();
        all.filter_map(|(number, own)| own.at(seconds).map(|seen| Seen { number, ..seen }))
            .collect()
    }

    /// The first rock that breaks something, and the last one.
    pub fn first_hit(&self) -> Option<&Rock> {
        self.rocks.iter().find(|own| !own.misses)
    }

    pub fn last(&self) -> Option<&Rock> {
        self.rocks.last()
    }
}

/// A level unit way (x, z), turned by so many *degrees*.
fn turned([x, z]: [f64; 2], degrees: f64) -> [f64; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [x * cos + z * sin, z * cos - x * sin]
}

impl Rock {
    /// Where it is after that *share* of its flight.
    pub fn along(&self, share: f64) -> Way {
        let on = |axis: usize| self.from[axis] + (self.end[axis] - self.from[axis]) * share;
        [on(0), on(1) + self.rises * share * (1.0 - share), on(2)]
    }

    /// The unit way in which it flies then.
    pub fn way(&self, share: f64) -> Way {
        let [x, y, z] = minus(self.end, self.from);
        let way = [x, y + self.rises * (1.0 - 2.0 * share), z];
        let long = length(way).max(1e-9);
        way.map(|own| own / long)
    }

    /// How it is seen then; None: it is still in the mountain.
    fn at(&self, seconds: f64) -> Option<Seen> {
        let since = seconds - self.flies;
        if since <= 0.0 {
            return None;
        }
        let lasts = self.hits - self.flies;
        let (kind, thick) = (self.kind, self.thick);
        let seen = Seen {
            number: 0,
            kind,
            place: self.from,
            way: self.way(1.0),
            thick,
            turns: since,
            flies: true,
        };
        if since < lasts {
            let share = since / lasts;
            return Some(Seen { place: self.along(share), way: self.way(share), ..seen });
        }
        // It turns ever slower while it rolls out, or while it goes through the storeys.
        let ends = if self.misses { STOPS } else { GOES_THROUGH };
        let share = ((since - lasts) / ends).min(1.0);
        let gone = 1.0 - (1.0 - share) * (1.0 - share);
        let mut place: Way =
            std::array::from_fn(|axis| self.end[axis] + (self.lies[axis] - self.end[axis]) * gone);
        if self.misses {
            let hop = (share / 0.6).min(1.0);
            let high = HOPS * length(minus(self.lies, self.end)) / ROLLS;
            place[1] += 4.0 * high * hop * (1.0 - hop) * (1.0 - soft(share));
        }
        Some(Seen { place, turns: lasts + 0.5 * ends * gone, flies: false, ..seen })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::shape::Block;
    use crate::weights::carriers;

    pub const VOLCANO: Volcano = Volcano { crater: [0.0, 125.0, 0.0], throws: 1.9 };

    /// A house of three storeys, and what a volcano in that direction *toward* the camera does.
    pub fn house(toward: [f64; 2]) -> (Eruption, Block, Vec<Way>, usize) {
        let block = |low: f64, high: f64, wide: f64| Block {
            low: [-wide, low, -0.8 * wide],
            high: [wide, high, 0.8 * wide],
        };
        let blocks = [block(0.0, 3.0, 4.0), block(3.0, 6.0, 3.9), block(6.0, 6.5, 1.0)];
        let group = |(number, own): (usize, &Block)| Group {
            number,
            pieces: vec![number],
            block: *own,
            reach: *own,
            weight: [1.0, 0.8, 0.1][number],
        };
        let groups: Vec<_> = blocks.iter().enumerate().map(group).collect();
        let whole = block(0.0, 6.5, 4.0);
        let size = whole.diagonal();
        let scene = Scene { whole, ground: 0.0, size, toward, throws: Vec::new() };
        let points = crate::targets::on_boxes(&blocks);
        let own = Eruption::new(&groups, &carriers(&blocks), &scene, &points, &VOLCANO);
        (own, whole, points.concat(), groups.len())
    }

    #[test]
    fn each_rock_flies_out_of_the_crater_and_all_fall_alike() {
        let (own, whole, _, many) = house([0.0, 1.0]);
        let size = whole.diagonal();
        assert_eq!(own.strikes.len(), many, "something is left standing");
        assert!(own.rocks.iter().filter(|own| own.misses).count() >= FIRST_MISS);
        assert!((own.larger * VOLCANO.crater[1] - HIGH * size).abs() < 1e-9);
        for rock in &own.rocks {
            assert_eq!(rock.along(0.0), rock.from);
            assert!(length(minus(rock.along(1.0), rock.end)) < 1e-9);
            let lasts = rock.hits - rock.flies;
            let step = 0.01;
            let [a, b, c] = [0.5 - step, 0.5, 0.5 + step].map(|share| rock.along(share)[1]);
            let falls = (2.0 * b - a - c) / (step * lasts).powi(2);
            assert!((falls - PULL * size).abs() < 1e-6 * size, "{falls}");
            assert!(rock.way(0.0)[1] > 0.4 && rock.way(1.0)[1] < -0.6, "{:?}", rock.way(1.0));
            assert!(rock.lies[1] < rock.thick, "it does not lie on the ground");
        }
        let first = own.rocks[0].flies;
        assert!(first > VOLCANO.throws && first < VOLCANO.throws + 0.3);
        assert!(own.rocks.windows(2).all(|two| two[0].flies < two[1].flies));
        assert!(own.last().is_some_and(|own| !own.misses && own.kind == KINDS - 1));
    }

    #[test]
    fn what_misses_goes_past_the_building_and_not_near_the_camera() {
        for toward in [[0.0, 1.0], [1.0, 0.0], [-0.6, 0.8]] {
            let (own, whole, _, _) = house(toward);
            let size = whole.diagonal();
            for rock in own.rocks.iter().filter(|own| own.misses) {
                for at in 0..=600 {
                    let seconds = rock.flies + 0.012 * (at as f64 + 1.0);
                    let Seen { place, .. } = rock.at(seconds).unwrap();
                    let out = |axis: usize| {
                        let (low, high) = (whole.low[axis], whole.high[axis]);
                        (low - place[axis]).max(place[axis] - high).max(0.0)
                    };
                    let off = length([out(0), out(1), out(2)]);
                    assert!(off > rock.thick, "it goes through a wall at {seconds}");
                    let before = place[0] * toward[0] + place[2] * toward[1];
                    assert!(before < 1.3 * size, "it flies into the camera");
                }
            }
        }
    }

    #[test]
    fn from_the_first_lava_to_the_last_hit_something_is_in_the_air_and_nothing_leaps() {
        let (own, whole, _, _) = house([0.0, 1.0]);
        let (first, last) = (own.rocks[0].flies, own.last().unwrap().hits);
        let mut before: Option<Vec<Seen>> = None;
        for at in 0..((last + 3.0) * 60.0) as usize {
            let seconds = at as f64 / 60.0;
            let all = own.at(seconds);
            let flies = all.iter().any(|own| own.flies);
            assert!(flies || !(first + 0.1..last - 0.1).contains(&seconds), "{seconds}");
            for (was, now) in before.iter().flatten().zip(&all) {
                let far = length(minus(was.place, now.place)) / whole.diagonal();
                assert!(60.0 * far < 9.0, "{seconds}: a rock leaps, {:.1}", 60.0 * far);
                assert!(now.turns >= was.turns);
            }
            before = Some(all);
        }
        let ends = before.unwrap();
        let lies = |seen: &Seen| length(minus(seen.place, own.rocks[seen.number].lies));
        assert!(ends.iter().all(|seen| lies(seen) < 1e-9));
    }
}
