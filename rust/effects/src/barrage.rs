//! Shells from guns far away, one after the other: each one ends at the wall that it breaks, and
//! the last and largest one brings down what is left: app/shelling.py. Lengths are shares of the
//! model's diagonal, times are seconds of the show, before it is slowed down.
use std::collections::BTreeSet;

use crate::groups::{Group, largest};
use crate::scene::{Scene, Strike};
use crate::shape::{Block, Way, length, minus};
use crate::targets::{Sight, way_down};
use crate::volley::{Shot, Strikes};
use crate::weights::turned_over;

const FAR: f64 = 12.0; // diagonals of the building: so far away the guns are,
const FAR_OF_GUN: f64 = 30.0; // or sizes of a gun, if that is more
const ANGLE: f64 = 27.5; // degrees at which they shoot when the game does not say it
const MUZZLE: f64 = 0.2; // of the building's height: from so high then
const RAISES: f64 = 2.6; // seconds until the first shot: the gun gets ready
const FLIES: f64 = 4.0; // a shell needs from there to the building
const FIRST: f64 = 3.8; // after the first shot, until the camera is back from it,
const APART: f64 = 1.2; // between two,
const LAST: f64 = 1.8; // and before the last one
const SMALL: usize = 4; // so many before the last one, at the most
const TAKES: f64 = 0.22; // of all the weight: no small one knocks off more than that
const THICK: f64 = 0.015; // half of how thick a shell is,
const LARGER: f64 = 1.7; // and the last one beside it
const HARD: [f64; 2] = [0.35, 1.0]; // how hard a small one hits, and the last one
const SPREADS: f64 = 0.05; // seconds between two pieces that one shell takes with it
const ROW: f64 = 1.5; // sizes of a gun from one to the next: they stand side by side

/// A gun of the game in its own space: where the shell leaves it, the unit *way* out of its
/// barrel, the *angle* in radians, and its box.
#[derive(Clone, Copy, Debug)]
pub struct Cannon {
    pub muzzle: Way,
    pub way: Way,
    pub angle: f64,
    pub block: Block,
}

impl Cannon {
    pub fn size(&self) -> f64 {
        self.block.diagonal()
    }

    /// Where *point* of it is when it fires in the level unit way *toward* (x, z).
    fn turned(&self, point: Way, toward: [f64; 2]) -> Way {
        let flat = self.way[0].hypot(self.way[2]);
        let flat = if flat == 0.0 { 1.0 } else { flat };
        let (x, z) = (self.way[0] / flat, self.way[2] / flat);
        let turn = x * toward[0] + z * toward[1];
        let spin = z * toward[0] - x * toward[1];
        [turn * point[0] + spin * point[2], point[1], turn * point[2] - spin * point[0]]
    }

    /// The same of a gun that stands at *place*.
    pub fn at(&self, place: Way, point: Way, toward: [f64; 2]) -> Way {
        let turned = self.turned(point, toward);
        std::array::from_fn(|axis| turned[axis] + place[axis])
    }

    pub fn muzzle_at(&self, place: Way, toward: [f64; 2]) -> Way {
        self.at(place, self.muzzle, toward)
    }

    pub fn middle_at(&self, place: Way, toward: [f64; 2]) -> Way {
        self.at(place, self.block.middle(), toward)
    }
}

/// How high the ground is on which the guns stand and the model in the box *whole* is looked at:
/// what reaches under the height 0, the ground of the games, stands in that.
pub fn level(whole: &Block, ground: f64) -> f64 {
    if ground < 0.0 && 0.0 < whole.high[1] { 0.0 } else { ground }
}

/// How far a gun of that *size* stands from what has that *diagonal*.
pub fn far(diagonal: f64, size: f64) -> f64 {
    (FAR * diagonal).max(FAR_OF_GUN * size)
}

/// Where the gun of that *number*, so large, stands: from the model in the direction *toward* (x,
/// z). The first is in the middle of the row.
fn stands(whole: &Block, ground: f64, toward: [f64; 2], number: usize, size: f64) -> Way {
    let ([x, _, z], far) = (whole.middle(), far(whole.diagonal(), size));
    let side = if number % 2 == 1 { -1.0 } else { 1.0 };
    let aside = ROW * size * number.div_ceil(2) as f64 * side;
    [x + toward[0] * far + toward[1] * aside, ground, z + toward[1] * far - toward[0] * aside]
}

/// Where the guns of that *size* stand, all that there can be: none comes later into the picture.
pub fn row(whole: &Block, ground: f64, toward: [f64; 2], size: f64) -> Vec<Way> {
    (0..=SMALL).map(|number| stands(whole, ground, toward, number, size)).collect()
}

/// One of the guns and its shell: where it stands, where the shell leaves it and where it ends,
/// the unit way out of the barrel, and when it fires and hits.
#[derive(Clone, Copy, Debug)]
pub struct Shell {
    pub place: Way,
    pub muzzle: Way,
    pub out: Way,
    pub end: Way,
    pub fires: f64,
    pub hits: f64,
    /// Half of how thick it is.
    pub thick: f64,
}

pub struct Barrage {
    pub shells: Vec<Shell>,
    pub strikes: Strikes,
    /// The level unit way (x, z) from the guns to the building.
    pub away: [f64; 2],
    /// Of one gun.
    pub size: f64,
    pub cannon: Option<Cannon>,
    /// How steeply a shell goes up.
    pub steep: f64,
    pub diagonal: f64,
    pub ground: f64,
}

impl Barrage {
    /// At the *groups* of the *scene*, *held* by those, with these *points*; *cannon*: of the
    /// game, None without.
    pub fn new(
        groups: &[Group],
        held: &[Vec<usize>],
        scene: &Scene,
        points: &[Vec<Way>],
        cannon: Option<Cannon>,
    ) -> Self {
        let (whole, ground) = (scene.whole, level(&scene.whole, scene.ground));
        let angle = cannon.map_or(ANGLE.to_radians(), |cannon| cannon.angle);
        let mut chosen = chosen(groups, held, scene);
        let taken: BTreeSet<usize> = chosen.iter().flat_map(|own| own.1.iter().copied()).collect();
        let rest: Vec<usize> = (0..groups.len()).filter(|own| !taken.contains(own)).collect();
        // The heaviest one low down: with that all comes down.
        if let Some(heaviest) = largest(rest.iter().copied(), |&own| groups[own].weight) {
            chosen.push((heaviest, rest));
        }
        let (toward, away) = (scene.toward, scene.toward.map(|value| -value));
        let sight = Sight::new(points, way_down(toward, angle), scene.size);
        let (size, diagonal) = (cannon.map_or(0.0, |own| own.size()), whole.diagonal());
        let mut own = Self {
            shells: Vec::new(),
            strikes: Strikes::new(),
            away,
            size,
            cannon,
            steep: angle.tan(),
            diagonal,
            ground,
        };
        let (mut fires, last) = (RAISES, chosen.len().saturating_sub(1));
        for (number, (target, mut taken)) in chosen.into_iter().enumerate() {
            if number > 0 {
                let pause = if number == last { LAST } else { APART };
                fires += pause.max(if number == 1 { FIRST } else { 0.0 });
            }
            let place = stands(&whole, ground, toward, number, size);
            let block = &groups[target].block;
            let high = [place[0], ground + MUZZLE * scene.height(), place[2]];
            let thick = THICK * diagonal * if number == last { LARGER } else { 1.0 };
            let shell = Shell {
                place,
                muzzle: cannon.map_or(high, |own| own.muzzle_at(place, away)),
                out: cannon.map_or(way_down(toward, -angle), |own| own.turned(own.way, away)),
                end: sight.middle_of(target, scene.ground).unwrap_or(meets(block, scene)),
                fires,
                hits: fires + FLIES,
                thick,
            };
            let way = unit(minus(shell.end, own.along(&shell, 0.98)));
            let far = |&other: &usize| length(minus(groups[other].block.middle(), shell.end));
            taken.sort_by(|a, b| far(a).total_cmp(&far(b)));
            for (turn, other) in taken.into_iter().enumerate() {
                let met = other == target;
                let late = if met { 0.0 } else { SPREADS * turn.min(6) as f64 };
                let hard = HARD[usize::from(number == last)];
                let strike = Strike { hard, place: met.then_some(shell.end), way };
                own.strikes.insert(other, (shell.hits + late, strike));
            }
            own.shells.push(shell);
        }
        own
    }

    /// Where that *shell* is after that *share* of its flight.
    pub fn along(&self, shell: &Shell, share: f64) -> Way {
        let (first, end) = (shell.muzzle, shell.end);
        let [x, y, z] = std::array::from_fn(|axis| first[axis] + (end[axis] - first[axis]) * share);
        let flat = (end[0] - first[0]).hypot(end[2] - first[2]);
        [x, y + self.steep * flat * share * (1.0 - share), z]
    }

    /// Those that are in the air then.
    pub fn at(&self, seconds: f64) -> Vec<Shot> {
        let flies = |shell: &Shell| {
            let share = (seconds - shell.fires) / FLIES;
            if share <= 0.0 || share >= 1.0 {
                return None;
            }
            let place = self.along(shell, share);
            let way = unit(minus(self.along(shell, share + 1e-3), place));
            Some(Shot {
                place,
                way,
                flown: far(self.diagonal, self.size) * share,
                thick: shell.thick,
            })
        };
        self.shells.iter().filter_map(flies).collect()
    }
}

/// The point of *block* that a shell gets to first, when others are in the way of it all.
pub(crate) fn meets(block: &Block, scene: &Scene) -> Way {
    let (middle, [x, z]) = (block.middle(), scene.toward);
    let far =
        |axis: usize, way: f64| 0.5 * (block.high[axis] - block.low[axis]) / way.abs().max(1e-6);
    let reach = far(0, x).min(far(2, z));
    [middle[0] + x * reach, middle[1].max(scene.ground), middle[2] + z * reach]
}

fn unit(way: Way) -> Way {
    let long = length(way);
    if long == 0.0 { way } else { way.map(|value| value / long) }
}

/// (a group, all that comes down with it) for the small shells: what one of them can knock off,
/// from the top down, one time more to the left, one time more to the right.
pub(crate) fn chosen(
    groups: &[Group],
    held: &[Vec<usize>],
    scene: &Scene,
) -> Vec<(usize, Vec<usize>)> {
    let carried = turned_over(held);
    let above = |number: usize| {
        let (mut found, mut next) = (BTreeSet::new(), carried[number].clone());
        while let Some(own) = next.pop() {
            if found.insert(own) {
                next.extend(&carried[own]);
            }
        }
        found
    };
    let whole: f64 = groups.iter().map(|own| own.weight).sum();
    let whole = if whole == 0.0 { 1.0 } else { whole };
    let (all, [x, z]) = (scene.whole.middle(), scene.toward);
    let middle = |number: usize| groups[number].block.middle();
    let right = |number: usize| {
        let own = middle(number);
        (own[0] - all[0]) * z - (own[2] - all[2]) * x > 0.0
    };
    let mut free: Vec<(usize, BTreeSet<usize>)> = (0..groups.len())
        .filter(|&number| middle(number)[1] > scene.ground + 0.15 * scene.height())
        .map(|number| (number, above(number)))
        .filter(|(number, above)| {
            let on_it: f64 = above.iter().map(|&other| groups[other].weight).sum();
            groups[*number].weight + on_it <= TAKES * whole
        })
        .collect();
    free.sort_by(|a, b| groups[b.0].weight.total_cmp(&groups[a.0].weight));
    let (mut found, mut taken) = (Vec::<(usize, Vec<usize>)>::new(), BTreeSet::new());
    for (number, mut own) in free {
        own.insert(number);
        let near = found.iter().any(|&(other, _)| {
            let apart = (middle(number)[1] - middle(other)[1]).abs();
            right(number) == right(other) && apart < 0.25 * scene.height()
        });
        if found.len() < SMALL && !near && own.is_disjoint(&taken) {
            taken.extend(own.iter().copied());
            found.push((number, own.into_iter().collect()));
        }
    }
    found.sort_by(|a, b| middle(b.0)[1].total_cmp(&middle(a.0)[1]));
    found
}
