//! How bright, how colourful and how busy the pictures of a mod are, beside those pictures of the
//! game's buildings that are most like them. This is the viewer's own, and no rule of a game.
//!
//! A bright wall must not be compared with bright pictures only, or every one would fit. So the
//! `KIN` pictures most like it are found without its brightness, its strength of colour and its
//! contrast: by its hues, and by how fine its pattern is. Then these three are compared. A value
//! outside of all that the kin have stands out. How often that happens to the game's own pictures
//! among each other is counted, too (`Judged::alarms`).
use std::collections::{BTreeSet, HashMap};
use std::sync::{Mutex, PoisonError};

use crate::game::Game;

/// So many of the game's pictures are the kin of one. Our own choice: of chance alone one of twenty
/// lies outside of what forty others have.
const KIN: usize = 40;
/// A picture is looked at with so many pixels a side at most.
pub const SIDE: u32 = 128;
/// Hues are sorted into so many parts of the circle, and one more for grey.
const HUES: usize = 8;
/// Weaker colours are grey, and from twice as strong on they are none: a difference that one
/// hardly sees (CIE Lab).
const GREY: f64 = 5.0;
/// So many steps from the finest pattern to the coarsest.
const STEPS: usize = 5;

/// Unpacks a picture of the game to its width and its pixels, at most `SIDE` a side.
pub type Unpack<'a> = &'a (dyn Fn(&[u8]) -> Option<(usize, Vec<[u8; 4]>)> + Sync);

pub const MEASURES: [&str; 3] = ["brightness", "contrast", "strength of colour"];

#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// `MEASURES`, each from 0 to about 100.
    pub own: [f64; 3],
    /// What makes it like another.
    kin: Vec<f64>,
}

/// CIE L*, a*, b* of a stored colour: sRGB, white D65.
fn lab(pixel: [u8; 4]) -> [f64; 3] {
    let [r, g, b] = [0, 1, 2].map(|at| {
        let own = f64::from(pixel[at]) / 255.0;
        if own <= 0.04045 { own / 12.92 } else { ((own + 0.055) / 1.055).powf(2.4) }
    });
    let bent = |own: f64| {
        if own > 0.008_856 { own.cbrt() } else { 7.787 * own + 16.0 / 116.0 }
    };
    let x = bent((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505);
    let y = bent(0.2126 * r + 0.7152 * g + 0.0722 * b);
    let z = bent((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089);
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

fn mean(all: &[f64]) -> f64 {
    all.iter().sum::<f64>() / all.len().max(1) as f64
}

fn variance(all: &[f64]) -> f64 {
    let middle = mean(all);
    all.iter().map(|own| (own - middle).powi(2)).sum::<f64>() / all.len().max(1) as f64
}

/// Half as many each way, each the mean of four.
fn halved(all: &[f64], across: usize) -> (Vec<f64>, usize) {
    let (wide, high) = (across / 2, all.len() / across / 2);
    let at = |x: usize, y: usize| all[y * across + x];
    let one = |x: usize, y: usize| {
        (at(2 * x, 2 * y) + at(2 * x + 1, 2 * y) + at(2 * x, 2 * y + 1) + at(2 * x + 1, 2 * y + 1))
            / 4.0
    };
    ((0..high).flat_map(|y| (0..wide).map(move |x| one(x, y))).collect(), wide)
}

impl Look {
    /// None: it is too small to say anything.
    pub fn of(across: usize, pixels: &[[u8; 4]]) -> Option<Self> {
        if across < 1 << STEPS || pixels.len() < across << STEPS {
            return None;
        }
        let all: Vec<[f64; 3]> = pixels.iter().map(|own| lab(*own)).collect();
        let light: Vec<f64> = all.iter().map(|own| own[0]).collect();
        let strength: Vec<f64> = all.iter().map(|own| own[1].hypot(own[2])).collect();
        let mut hues = [0.0; HUES + 1];
        for (own, strength) in all.iter().zip(&strength) {
            let turn = own[2].atan2(own[1]).rem_euclid(std::f64::consts::TAU);
            let part = turn / std::f64::consts::TAU * HUES as f64;
            // Between two parts it counts for both, and a weak colour also as grey: a small
            // difference must stay small.
            let coloured = (strength / GREY - 1.0).clamp(0.0, 1.0) / all.len() as f64;
            let next = part.fract();
            hues[part as usize % HUES] += coloured * (1.0 - next);
            hues[(part as usize + 1) % HUES] += coloured * next;
            hues[HUES] += 1.0 / all.len() as f64 - coloured;
        }
        let whole = variance(&light);
        let mut kin: Vec<f64> = hues.to_vec();
        let (mut level, mut wide, mut left) = (light.clone(), across, whole);
        for _ in 0..STEPS {
            (level, wide) = halved(&level, wide);
            let next = variance(&level).min(left);
            // The share of the pattern that is of this size.
            kin.push(if whole > 0.0 { (left - next) / whole } else { 0.0 });
            left = next;
        }
        Some(Self { own: [mean(&light), whole.sqrt(), mean(&strength)], kin })
    }

    fn away(&self, other: &Self) -> f64 {
        self.kin.iter().zip(&other.kin).map(|(own, other)| (own - other).powi(2)).sum()
    }

    /// How different the measures are, too, each as a part of 100.
    fn away_in_all(&self, other: &Self) -> f64 {
        let own = self.own.iter().zip(other.own);
        self.away(other) + own.map(|(own, other)| ((own - other) / 100.0).powi(2)).sum::<f64>()
    }
}

/// A measure of a picture and of its kin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Judged {
    pub own: f64,
    /// The least, the middle and the most of its kin.
    pub kin: [f64; 3],
    /// How many pictures of the game lie outside of what their own kin have.
    pub alarms: usize,
}

impl Judged {
    pub fn is_outside(&self) -> bool {
        self.own < self.kin[0] || self.own > self.kin[2]
    }
}

/// One picture of a mod.
#[derive(Clone, Debug, PartialEq)]
pub struct Painted {
    pub file: String,
    pub effect: String,
    /// In the order of `MEASURES`.
    pub measures: [Judged; 3],
    /// The picture of the game that is most like it by all these numbers, and among how many. It
    /// can show something else: a program does not see what is painted.
    pub nearest: String,
    pub of: usize,
}

/// The kin of *own* among *all*, without the one at *but*.
fn kin(own: &Look, all: &[(String, Look)], but: Option<usize>) -> Vec<usize> {
    let mut near: Vec<(f64, usize)> =
        (0..all.len()).filter(|at| Some(*at) != but).map(|at| (own.away(&all[at].1), at)).collect();
    near.sort_by(|one, other| one.0.total_cmp(&other.0).then(one.1.cmp(&other.1)));
    near.into_iter().take(KIN).map(|own| own.1).collect()
}

/// The least, the middle and the most of each measure.
fn ends(kin: &[usize], all: &[(String, Look)]) -> [[f64; 3]; 3] {
    std::array::from_fn(|measure| {
        let mut own: Vec<f64> = kin.iter().map(|at| all[*at].1.own[measure]).collect();
        own.sort_by(f64::total_cmp);
        [own[0], own[own.len() / 2], own[own.len() - 1]]
    })
}

/// How many of *all* lie outside of their own kin, by measure.
fn alarms(all: &[(String, Look)]) -> [usize; 3] {
    let mut found = [0; 3];
    for (at, (_, own)) in all.iter().enumerate() {
        let ends = ends(&kin(own, all, Some(at)), all);
        for measure in 0..3 {
            let [least, _, most] = ends[measure];
            found[measure] += usize::from(!(least..=most).contains(&own.own[measure]));
        }
    }
    found
}

/// What was read of pictures, each once.
pub struct Looks<'a> {
    unpack: Unpack<'a>,
    known: HashMap<String, Option<Look>>,
    /// The game's pictures that were compared last with each effect, and their `alarms`.
    alarms: HashMap<Vec<String>, [usize; 3]>,
}

impl<'a> Looks<'a> {
    pub fn new(unpack: Unpack<'a>) -> Self {
        Self { unpack, known: HashMap::new(), alarms: HashMap::new() }
    }

    fn reads<'b>(&mut self, all: impl Iterator<Item = &'b String>, game: &Game) {
        let left: BTreeSet<&String> = all.filter(|own| !self.known.contains_key(*own)).collect();
        let next = Mutex::new(left.into_iter());
        let unpack = self.unpack;
        let works = || {
            let mut found = Vec::new();
            loop {
                let own = next.lock().unwrap_or_else(PoisonError::into_inner).next();
                let Some(own) = own else { return found };
                let pixels = game.bytes(own).ok().and_then(|own| unpack(&own));
                let look = pixels.and_then(|(across, pixels)| Look::of(across, &pixels));
                found.push((own.clone(), look));
            }
        };
        // A picture of the largest size takes about 20 MB until it is unpacked.
        let cores = std::thread::available_parallelism().map_or(1, usize::from).min(8);
        let found: Vec<_> = std::thread::scope(|own| {
            let all: Vec<_> = (0..cores).map(|_| own.spawn(works)).collect();
            all.into_iter().flat_map(|own| own.join().unwrap_or_default()).collect()
        });
        self.known.extend(found);
    }

    /// The *own* pictures of a mod beside *others*, those of the game; each with its shader, for
    /// only pictures of the same shader are compared. Left out are those with too few others.
    pub fn judged(
        &mut self,
        own: &BTreeSet<(String, String)>,
        others: &BTreeSet<(String, String)>,
        game: &Game,
    ) -> Vec<Painted> {
        if own.is_empty() {
            return Vec::new();
        }
        self.reads(own.iter().chain(others).map(|own| &own.1), game);
        let mut found = Vec::new();
        let effects: BTreeSet<&String> = own.iter().map(|own| &own.0).collect();
        for effect in effects {
            let of = |all: &BTreeSet<(String, String)>| -> Vec<(String, Look)> {
                all.iter()
                    .filter(|own| own.0 == *effect)
                    .filter_map(|own| Some((own.1.clone(), self.known.get(&own.1)?.clone()?)))
                    .collect()
            };
            let (own, all) = (of(own), of(others));
            if all.len() <= KIN || own.is_empty() {
                continue;
            }
            let names: Vec<String> = all.iter().map(|own| own.0.clone()).collect();
            let alarms = *self.alarms.entry(names).or_insert_with(|| alarms(&all));
            for (file, look) in own {
                let ends = ends(&kin(&look, &all, None), &all);
                let far = |one: &&(String, Look)| look.away_in_all(&one.1);
                let first = all.iter().min_by(|one, other| far(one).total_cmp(&far(other)));
                found.push(Painted {
                    file,
                    effect: effect.clone(),
                    measures: std::array::from_fn(|at| Judged {
                        own: look.own[at],
                        kin: ends[at],
                        alarms: alarms[at],
                    }),
                    nearest: first.map(|own| own.0.clone()).unwrap_or_default(),
                    of: all.len(),
                });
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(color: [u8; 3], other: [u8; 3], wide: usize) -> Look {
        let of = |at: usize| {
            let own =
                if (at % 64 / wide + at / 64 / wide).is_multiple_of(2) { color } else { other };
            [own[0], own[1], own[2], 255]
        };
        Look::of(64, &(0..64 * 64).map(of).collect::<Vec<_>>()).unwrap()
    }

    #[test]
    fn a_picture_is_measured() {
        let white = plain([255; 3], [255; 3], 1);
        assert!((white.own[0] - 100.0).abs() < 0.1 && white.own[1] < 1e-6 && white.own[2] < 0.1);
        let grey = plain([0; 3], [255; 3], 1);
        assert!((grey.own[0] - 50.0).abs() < 0.1 && (grey.own[1] - 50.0).abs() < 0.1);
        // The strongest red of sRGB: L* 53, a strength of 105.
        let red = plain([255, 0, 0], [255, 0, 0], 1);
        assert!((red.own[0] - 53.2).abs() < 0.3 && (red.own[2] - 104.6).abs() < 0.6);
        assert!(Look::of(16, &[[0; 4]; 256]).is_none());
    }

    #[test]
    fn kin_are_found_by_hue_and_pattern_and_not_by_brightness() {
        let dark = plain([60, 30, 20], [70, 35, 25], 1);
        let bright = plain([200, 120, 90], [220, 130, 95], 1);
        let coarse = plain([60, 30, 20], [70, 35, 25], 8);
        let blue = plain([20, 30, 60], [25, 35, 70], 1);
        let near = dark.away(&bright);
        assert!(near < 0.1, "{near}");
        assert!(dark.away(&coarse) > 5.0 * near && dark.away(&blue) > 5.0 * near);
    }

    #[test]
    fn what_no_kin_has_stands_out() {
        let of = |at: usize| {
            let own = 60 + at as u8;
            (at.to_string(), plain([own; 3], [own + 10; 3], 1))
        };
        let all: Vec<_> = (0..KIN + 20).map(of).collect();
        let bright = plain([230; 3], [240; 3], 1);
        let own = ends(&kin(&bright, &all, None), &all)[0];
        assert!(bright.own[0] > own[2] && own[0] < own[1] && own[1] < own[2]);
        assert!(alarms(&all)[0] < all.len());
    }
}
