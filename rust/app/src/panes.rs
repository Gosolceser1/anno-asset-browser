//! Where a model has glass that can burst. Anno 1800 paints what is lit at night, the panes and
//! the glass of its lanterns, into a picture of its own (cNightGlowMap): where that is not black
//! there is a pane. Anno 117 has no such picture of windows: its houses have shutters.
use std::collections::HashMap;

use anno_effects::shape::{Pose, Way, length, minus, plus};
use anno_effects::shards::{Pane, chosen};
use anno_files::game::Which;
use anno_render::unpacked::Pixels;

use crate::model::Model;
use crate::pieces::Pieces;

const PIXELS: u32 = 512; // a side of the picture that is looked at
const LIT: u8 = 24; // of 255: what is darker is no pane
const NET: f64 = 0.02; // of the diagonal: so far apart are two places that are looked at,
const WIDEST: usize = 24; // and so many beside each other on one triangle at the most

/// The places on the panes of each piece, and how many shards come out of each of them.
#[derive(Default)]
pub struct Panes {
    pub of: Vec<Vec<Pane>>,
    pub each: usize,
}

/// The shares of the corners at the places of a net with *wide* steps a side.
fn net(wide: usize) -> impl Iterator<Item = Way> {
    let side = wide as f64;
    let row = move |up: usize| {
        (0..wide - up).map(move |at| {
            let [a, b] = [(at as f64 + 1.0 / 3.0) / side, (up as f64 + 1.0 / 3.0) / side];
            [1.0 - a - b, a, b]
        })
    };
    (0..wide).flat_map(row)
}

impl Panes {
    pub fn of(model: &Model, pieces: &Pieces) -> Self {
        if model.which != Some(Which::Anno1800) {
            return Self::default();
        }
        let step = NET * pieces.whole().diagonal();
        let (from, each) =
            if model.rest.is_empty() { (&model.numbers, model.each) } else { (&model.rest, 3) };
        let mut read: HashMap<&str, Option<Pixels>> = HashMap::new();
        let mut all: Vec<(usize, Pane)> = Vec::new();
        for block in &model.blocks {
            let Some(name) = model.looks[block.material].night_glow.as_deref() else { continue };
            let open = || model.pictures.get(name).and_then(|own| Pixels::read(own, PIXELS));
            let Some(pixels) = read.entry(name).or_insert_with(open).as_ref() else { continue };
            for triangle in block.corners.start as usize / 3..block.corners.end as usize / 3 {
                let corners = [0, 1, 2].map(|at| model.first_like[3 * triangle + at] as usize);
                let places = corners.map(|own| {
                    std::array::from_fn::<_, 3, _>(|axis| f64::from(from[own * each + axis]))
                });
                let of = |own: usize, at: usize| f64::from(model.numbers[own * model.each + at]);
                let out: Way =
                    std::array::from_fn(|axis| corners.iter().map(|&own| of(own, 5 + axis)).sum());
                let long = length(out);
                if long < 1e-6 {
                    continue;
                }
                let sides = [[0, 1], [1, 2], [2, 0]];
                let side = sides.map(|[a, b]| length(minus(places[a], places[b])));
                let wide = side.into_iter().fold(0.0, f64::max) / step.max(1e-9);
                for shares in net((wide.ceil() as usize).clamp(1, WIDEST)) {
                    let mean = |of: &dyn Fn(usize) -> f64| -> f64 {
                        shares.iter().enumerate().map(|(at, share)| share * of(at)).sum()
                    };
                    let place = [0, 1].map(|axis| mean(&|at| of(corners[at], 3 + axis)));
                    let [red, green, blue, _] = pixels.at(place);
                    if red.max(green).max(blue) >= LIT {
                        let place = std::array::from_fn(|axis| mean(&|at| places[at][axis]));
                        let pane = Pane { place, out: out.map(|own| own / long) };
                        all.push((pieces.split.piece_of[triangle] as usize, pane));
                    }
                }
            }
        }
        let (step, each) = chosen(all.len());
        let mut found = Self { of: vec![Vec::new(); pieces.blocks.len()], each };
        for (piece, pane) in all.into_iter().step_by(step) {
            found.of[piece].push(pane);
        }
        found
    }

    /// Those of these *pieces* that are still over the ground, where the *poses* have them.
    pub fn at(&self, pieces: &[usize], poses: &[Pose]) -> Vec<Pane> {
        let of = |&piece: &usize| {
            let way = poses.get(piece).map_or([0.0; 3], |own| own.way);
            let there = move |own: &Pane| Pane { place: plus(own.place, way), out: own.out };
            self.of.get(piece).into_iter().flatten().map(there)
        };
        pieces.iter().flat_map(of).filter(|own| own.place[1] > 0.0).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pane_bursts_where_its_wall_is_by_then() {
        let pane = |high: f64| Pane { place: [1.0, high, 0.0], out: [1.0, 0.0, 0.0] };
        let own = Panes { of: vec![vec![pane(1.0), pane(3.0)]], each: 1 };
        let sunk = [Pose::new([0.0, -2.0, 0.5], 0.0, 0.0)];
        let there = Pane { place: [1.0, 1.0, 0.5], out: [1.0, 0.0, 0.0] };
        assert_eq!(own.at(&[0, 7], &sunk), [there], "the lower one is under the ground");
    }

    #[test]
    fn the_net_lies_in_its_triangle() {
        for wide in [1, 2, 5] {
            let all: Vec<Way> = net(wide).collect();
            assert_eq!(all.len(), wide * (wide + 1) / 2);
            for own in all {
                assert!(
                    own.iter().all(|&own| own > 0.0)
                        && (own.iter().sum::<f64>() - 1.0).abs() < 1e-9
                );
            }
        }
    }
}
