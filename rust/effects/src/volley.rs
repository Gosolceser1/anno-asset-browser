//! Shots that come in slow motion, leave rings in the air as in "The Matrix", and go into the
//! building: each one ends at the wall that it meets, and there it breaks first: app/shots.py.
//! Lengths are shares of the model's size.
use std::collections::HashMap;

use crate::scene::{Scene, Strike, chance};
use crate::shape::{Way, length};
use crate::targets::{Sight, way_down};

const COUNT: usize = 8; // how many
const FAST: f64 = 8.0; // a second
const SPREADS: f64 = 0.05; // seconds between the first one and the last one
const HIGH: f64 = 0.2; // of the building's height: none meets it lower than that
const ACROSS: f64 = 68.0; // degrees from the way to the camera: nearly across the picture
const FALLS: f64 = 15.0; // degrees: so steeply they come when the game does not say it
const SPRAYS: f64 = 0.05; // how much each one goes another way
const THICK: f64 = 0.011; // half of how thick one is
const FAR: f64 = 3.0; // how far off they start
const HARD: f64 = 0.5; // how hard one hits

/// Where the head of one is, its unit way, how far it has flown, half its thickness.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub place: Way,
    pub way: Way,
    pub flown: f64,
    pub thick: f64,
}

/// What is hit, the second at which it goes, and how.
pub type Strikes = HashMap<usize, (f64, Strike)>;

/// Where one ends, its unit way, and when.
struct Lane {
    place: Way,
    way: Way,
    hits: f64,
}

pub struct Volley {
    size: f64,
    lanes: Vec<Lane>,
    pub strikes: Strikes,
}

impl Volley {
    /// All shots at the building of the *scene*, on whose groups those *points* are; the first one
    /// hits at the second *hits*. *angle*: of the game's own guns.
    pub fn new(scene: &Scene, points: &[Vec<Way>], hits: f64, angle: Option<f64>) -> Self {
        let turned = scene.toward[0].atan2(scene.toward[1]) - ACROSS.to_radians();
        let falls = angle.unwrap_or(FALLS.to_radians());
        let way = way_down([turned.sin(), turned.cos()], falls);
        let sight = Sight::new(points, way, scene.size);
        let mut met = sight.spread(COUNT, scene.ground + HIGH * scene.height());
        if met.is_empty() {
            met = sight.spread(COUNT, f64::NEG_INFINITY);
        }
        let late = |number: usize| SPREADS * chance(number as f64, 5.0);
        let first = (0..met.len()).map(late).fold(f64::INFINITY, f64::min);
        let (mut lanes, mut strikes) = (Vec::new(), Strikes::new());
        for (number, (group, place)) in met.into_iter().enumerate() {
            let own: Way = std::array::from_fn(|axis| {
                way[axis] + SPRAYS * (chance(number as f64, 1.0 + axis as f64) - 0.5)
            });
            let long = length(own);
            let (own, at) = (own.map(|value| value / long), hits + late(number) - first);
            lanes.push(Lane { place, way: own, hits: at });
            if strikes.get(&group).is_none_or(|before| at < before.0) {
                strikes.insert(group, (at, Strike { hard: HARD, place: Some(place), way: own }));
            }
        }
        Self { size: scene.size, lanes, strikes }
    }

    /// When and where the first one hits.
    pub fn first_hit(&self) -> Option<(f64, Way)> {
        let first = self.lanes.iter().min_by(|one, two| one.hits.total_cmp(&two.hits));
        first.map(|own| (own.hits, own.place))
    }

    /// When and where that one is seen first.
    pub fn first_comes(&self) -> Option<(f64, Way)> {
        let first = self.lanes.iter().min_by(|one, two| one.hits.total_cmp(&two.hits))?;
        let far = FAR * self.size;
        let place = std::array::from_fn(|axis| first.place[axis] - first.way[axis] * far);
        Some((first.hits - FAR / FAST, place))
    }

    /// Those that are in the air then.
    pub fn at(&self, seconds: f64) -> Vec<Shot> {
        let flies = |lane: &Lane| {
            let far = FAST * (seconds - lane.hits);
            let place =
                std::array::from_fn(|axis| lane.place[axis] + lane.way[axis] * far * self.size);
            let (flown, thick) = ((far + FAR) * self.size, THICK * self.size);
            (-FAR < far && far < 0.0).then_some(Shot { place, way: lane.way, flown, thick })
        };
        self.lanes.iter().filter_map(flies).collect()
    }
}
