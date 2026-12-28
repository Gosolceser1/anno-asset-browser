//! What a hit of Anno 117 throws up: the models in the file of its effect, whose pieces fly by
//! pictures of movement (`crate::flying`), at as many places at a time as there are hits. The dust
//! of the same file is `crate::smoke`. The hits of Anno 1800 are particles alone. NOT DRAWN: the
//! shadow of these pieces.
use anno_files::game::Game;
use anno_files::parts::{Wish, with_mounts};
use anno_files::sequence::Play;
use anno_render::matrix::Matrix;
use anno_render::renderer::{Frame, Renderer};
use anno_render::scene::Settings;
use anno_render::sun_shadow::SunShadow;

use crate::figure::{Figure, GONE, Reads};
use crate::flying;
use crate::guns::{posed, renderer_of};
use crate::window::say;

pub struct Flung {
    figure: Figure,
    /// The bone, the middle and half of the size of each piece.
    pieces: Vec<(usize, [f64; 3], f64)>,
    /// Which of the `Flights` it is, once it is on the card.
    number: Option<usize>,
}

/// Those on the card.
#[derive(Default)]
pub struct Flights {
    /// Each with the bones of every hit in this picture.
    all: Vec<(Renderer, Vec<Vec<[f32; 16]>>)>,
}

const FALLS: f64 = 1.5; // seconds that a piece may fall on, times how much larger a hit is

impl Flung {
    /// That of the file *cfg* in its *sequence*. None: it throws nothing, or that is told.
    pub fn read(game: &Game, cfg: &str, sequence: Option<i64>) -> Option<Self> {
        let play = Play { sequence, ..Play::default() };
        let wish = Wish { play, variant: 0, ground: 0.0, random: &|| 0 };
        if !with_mounts(cfg, &[], &wish, game).all.iter().any(flying::may) {
            return None;
        }
        let figure =
            Reads::new(game).and_then(|mut own| Figure::read(&mut own, cfg, &[], sequence));
        let tells = |why: &String| say(&format!("NOT DRAWN: the pieces of {cfg}: {why}"));
        let mut figure = figure.inspect_err(tells).ok()?;
        figure.left_out.iter().for_each(|why| say(&format!("{cfg}: {why}")));
        figure.falls_on();
        let pieces = figure.pieces();
        (!pieces.is_empty()).then_some(Self { figure, pieces, number: None })
    }

    /// How many pieces one hit throws.
    #[cfg(test)]
    pub fn many(&self) -> usize {
        self.pieces.len()
    }

    /// The seconds after which none is in the air any more.
    pub fn lasts(&self) -> f64 {
        self.figure.flies_for() + FALLS
    }

    /// Bring it to the card, in the thread of a Card.
    pub fn add(&mut self, to: &mut Flights) {
        match renderer_of(&[&self.figure], "a hit") {
            Ok(own) => {
                self.number = Some(to.all.len());
                to.all.push((own, Vec::new()));
            }
            Err(why) => say(&format!("NOT DRAWN: the pieces of a hit: {why}")),
        }
    }

    /// In the next picture of the *flights* one hit stands at *matrix*, began so many *seconds* ago
    /// and is *shown* so much. What comes under *floor* is not seen any more. *most*: half of how
    /// large a piece may be; a larger one is drawn smaller, and flies where it does in the game.
    pub fn show(
        &self,
        flights: &mut Flights,
        matrix: &Matrix,
        (seconds, shown): (f64, f64),
        floor: f64,
        most: f64,
    ) {
        let Some((_, drawn)) = self.number.and_then(|own| flights.all.get_mut(own)) else { return };
        let mut bones = posed(&[&self.figure], 0, seconds, matrix, shown);
        for &(bone, middle, half) in &self.pieces {
            let ([x, y, z], own) = (middle, bones[bone].map(f64::from));
            if own[1] * x + own[5] * y + own[9] * z + own[13] < floor {
                bones[bone] = GONE.map(|own| own as f32);
                continue;
            }
            let large = half * own[0].hypot(own[1]).hypot(own[2]);
            if large > most {
                bones[bone] = smaller(&own, middle, most / large).map(|own| own as f32);
            }
        }
        drawn.push(bones);
    }
}

/// The matrix *own* of a piece that is so many times as *large* around its *middle*.
fn smaller(own: &Matrix, middle: [f64; 3], large: f64) -> Matrix {
    let mut found = *own;
    for row in 0..3 {
        for axis in 0..3 {
            found[4 * axis + row] *= large;
            found[12 + row] += (1.0 - large) * own[4 * axis + row] * middle[axis];
        }
    }
    found
}

impl Flights {
    /// Draw those of this picture, with what *settings* says of camera and light. *sun*: the shadow
    /// of the rest.
    pub fn draw(
        &mut self,
        (settings, sun): (&Settings, Option<&SunShadow>),
        view: &Matrix,
    ) -> Result<(), String> {
        let frame = Frame { settings, scrolled: 0.0 };
        for (renderer, drawn) in self.all.iter_mut().filter(|own| !own.1.is_empty()) {
            renderer.under(sun);
            for bones in drawn.drain(..) {
                renderer.pose(&bones);
                renderer.draw_solid(&frame)?;
                renderer.draw_blended(&frame, view, |own| own.middle, |_| Settings::new(), None)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_smaller_piece_stays_at_its_place() {
        let own: Matrix = std::array::from_fn(|at| if at % 4 == 3 { 0.0 } else { at as f64 * 0.7 });
        let at = |own: &Matrix, [x, y, z]: [f64; 3]| -> [f64; 3] {
            std::array::from_fn(|i| own[i] * x + own[4 + i] * y + own[8 + i] * z + own[12 + i])
        };
        let (middle, corner) = ([1.0, 2.0, -3.0], [1.5, 2.0, -3.0]);
        let small = smaller(&own, middle, 0.5);
        for i in 0..3 {
            let (whole, half) = (at(&own, corner)[i] - at(&own, middle)[i], at(&small, corner)[i]);
            assert!((at(&small, middle)[i] - at(&own, middle)[i]).abs() < 1e-9);
            assert!((half - at(&small, middle)[i] - 0.5 * whole).abs() < 1e-9);
        }
    }
}
