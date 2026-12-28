//! The colour of the dust: that of what breaks, out of its textures. The twin of
//! app/dust_colour.py.
//!
//! The games' files give their dust one colour, made for green meadows and streets; on the
//! viewer's dark ground that looks green. Real dust is what the thing is made of, with some dry
//! earth in it. The viewer's own choice, as are the shares below.
use std::collections::HashMap;

use anno_files::rdp::Rdp;
use anno_render::unpacked::Pixels;

use crate::model::Model;
use crate::pieces::Pieces;

pub type Color = [f64; 3];

const LOOKS: usize = 48; // triangles of a piece that are looked at
const EARTHY: f64 = 0.7; // how much of it is dry earth, which lies on everything
const GAMMA: f64 = 2.2;
const PIXELS: u32 = 64; // a side of the texture's copy that is looked at: dust has one colour
const CLEAR: u8 = 64; // of the alpha: what is less is a hole
const EARTH: Color = [1.42, 0.93, 0.45]; // as bright as grey; the sky's light makes it greyer
const GREY: f64 = 0.05; // a tint whose colours differ by less has none
const OWN: f64 = 0.25; // how far a piece's dust is from that of the whole building
const CREAM: Color = [1.08, 1.00, 0.80]; // the dust of lime, as bright as grey
const LIGHT: f64 = 1.7; // at least so bright: dark dust looks like smoke

fn brightness([red, green, blue]: Color) -> f64 {
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

fn toward(one: Color, other: Color, share: f64) -> Color {
    std::array::from_fn(|at| one[at] + (other[at] - one[at]) * share)
}

/// The dust of something of a colour (0 to 1, as on the screen), as a tint for light, as bright
/// as grey. It is red to yellow, never green or blue like moss or slate.
fn of_dust(shown: Color) -> Color {
    let light = shown.map(|own| own.powf(GAMMA));
    let grey = brightness(light);
    if grey <= 1e-4 {
        return EARTH;
    }
    let mut sorted = light.map(|own| own / grey);
    sorted.sort_by(|a, b| b.total_cmp(a));
    let [red, green, blue] = sorted;
    let found = toward([red, green.min(0.5 * (red + blue)), blue], EARTH, EARTHY);
    found.map(|own| own / brightness(found))
}

/// The tint for dust of the colour *wanted* (`of_dust`), where the game's file has the tint
/// *own*. A grey one (Anno 117) means that the picture itself has the colour of earth.
fn tint(own: Color, wanted: Color) -> Color {
    let (low, high) = own.iter().fold((f64::MAX, 0.0_f64), |(a, b), &c| (a.min(c), b.max(c)));
    let (mut bright, mut wanted) = (brightness(own).max(LIGHT), wanted);
    if high - low < GREY * high {
        wanted = std::array::from_fn(|at| wanted[at] / EARTH[at]);
        bright /= brightness(wanted);
    }
    wanted.map(|value| bright * value)
}

/// The mean colour, for light, of what an *effect* draws with the *picture* before its tint.
/// None: nothing of it can be seen.
pub fn of_effect(effect: &Rdp, picture: &[u8]) -> Option<Color> {
    let pixels = Pixels::read(picture, PIXELS)?.own.into_iter().map(|[red, green, blue, there]| {
        let light = [red, green, blue].map(|own| (f64::from(own) / 255.0).powf(GAMMA));
        (light, f64::from(there))
    });
    let drawn = effect.ticks.iter().map(|own| {
        let [red, green, blue, there] = own.color;
        ([red, green, blue], there)
    });
    let (seen, own) = (weighted(pixels)?, weighted(drawn).unwrap_or([1.0; 3]));
    Some(std::array::from_fn(|at| seen[at] * own[at]))
}

fn weighted(all: impl Iterator<Item = (Color, f64)>) -> Option<Color> {
    let (sum, whole) = all.fold(([0.0; 3], 0.0), |(sum, whole), (own, weight): (Color, f64)| {
        (std::array::from_fn(|at| sum[at] + own[at] * weight), whole + weight)
    });
    (whole > 0.0).then(|| sum.map(|own| own / whole))
}

/// How the dust of a game is tinted.
pub struct Tints {
    /// That of the game's construct dust, as which all other dust looks.
    pub own: Color,
    /// What it shows before its tint.
    pub shows: Color,
    /// So much paler than what breaks it is.
    pub paler: f64,
}

impl Tints {
    fn of(&self, wanted: Color) -> Color {
        let tinted = tint(self.own, toward(wanted, CREAM, self.paler));
        std::array::from_fn(|at| tinted[at] * self.shows[at])
    }

    /// What the dust shows of some *bodies* of pieces, each a little nearer to what itself is
    /// made of than to the whole building. *made*: `of_pieces`.
    pub fn of_bodies<'a>(
        &self,
        made: &[(Option<Color>, f64)],
        bodies: impl Iterator<Item = &'a Vec<usize>>,
    ) -> Vec<Color> {
        let of_body = |own: &Vec<usize>| {
            let parts = own.iter().filter_map(|&piece| made.get(piece));
            weighted(parts.filter_map(|own| Some((own.0?, own.1)))).map_or(EARTH, of_dust)
        };
        let own: Vec<Color> = bodies.map(of_body).collect();
        let whole = weighted(own.iter().map(|&own| (own, 1.0))).unwrap_or(EARTH);
        own.into_iter().map(|own| self.of(toward(whole, own, OWN))).collect()
    }
}

/// The tint with which an effect that *shows* a colour before it looks as *wanted*.
pub fn over(wanted: Color, shows: Color) -> Color {
    std::array::from_fn(|at| wanted[at] / shows[at].max(1e-3))
}

/// The mean colour of each piece as the screen shows it, and how many triangles it has. None:
/// it has no colour that can be read.
pub fn of_pieces(model: &Model, pieces: &Pieces) -> Vec<(Option<Color>, f64)> {
    let mut of: Vec<Vec<usize>> = vec![Vec::new(); pieces.blocks.len()];
    for (triangle, &piece) in pieces.split.piece_of.iter().enumerate() {
        of[piece as usize].push(triangle);
    }
    let mut material = vec![0; pieces.split.piece_of.len()];
    for own in &model.blocks {
        let triangles = own.corners.start as usize / 3..own.corners.end as usize / 3;
        material[triangles].fill(own.material);
    }
    let mut read: HashMap<&str, Option<Pixels>> = HashMap::new();
    let mut color = |triangle: usize| {
        let look = &model.looks[material[triangle]];
        let shown = look.color.map(|own| own.max(0.0).powf(1.0 / GAMMA));
        let Some(name) = &look.diffuse else { return Some(shown) };
        let open = || model.pictures.get(name).and_then(|own| Pixels::read(own, PIXELS));
        let pixels = read.entry(name).or_insert_with(open).as_ref()?;
        let corners = [0, 1, 2].map(|corner| {
            let from = model.first_like[triangle * 3 + corner] as usize * model.each + 3;
            [0, 1].map(|axis| f64::from(model.numbers[from + axis]))
        });
        // Its corners, the middles of its sides, and its own.
        let looked = [
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.5, 0.5, 0.0],
            [0.0, 0.5, 0.5],
            [0.5, 0.0, 0.5],
            [1.0 / 3.0; 3],
        ];
        let seen = looked.map(|shares| {
            pixels.at([0, 1].map(|axis| (0..3).map(|at| shares[at] * corners[at][axis]).sum()))
        });
        let there = seen.iter().filter(|own| own[3] >= CLEAR).map(|&[red, green, blue, _]| {
            ([red, green, blue].map(|own| f64::from(own) / 255.0), 1.0)
        });
        weighted(there).map(|own| std::array::from_fn(|at| (own[at] * shown[at]).min(1.0)))
    };
    let mean = |own: Vec<usize>| {
        let step = (own.len() / LOOKS).max(1);
        let found = own.iter().step_by(step).filter_map(|&triangle| Some((color(triangle)?, 1.0)));
        (weighted(found), own.len() as f64)
    };
    of.into_iter().map(mean).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dust_is_never_green() {
        let [red, green, blue] = of_dust([0.2, 0.6, 0.3]);
        assert!(red > green && green > blue);
        assert!((brightness([red, green, blue]) - 1.0).abs() < 1e-9);
        assert_eq!(of_dust([0.0; 3]), EARTH);
    }
}
