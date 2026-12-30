//! The building that one is about to place: a second model in the same picture, which goes with the
//! mouse. How it looks says its game (`planned::Hold`): as it always is where it may stand, as a plan
//! when one places plans, and where it may not stand in Anno 1800 as a coloured hologram and in Anno
//! 117 with its surface in the colour of the region.
//!
//! It has a light of its own hour, a shadow on itself and all of its materials. NOT there: its
//! shadow on what stands beside it and the other way round, and its smoke.
use anno_effects::shape::{Pose, Spin};
use anno_files::scene::Stand;
use anno_render::gl::Gl;

use crate::camera::Matrix;
use crate::daylight::Day;
use crate::model::Model;
use crate::pieces::Pieces;
use crate::planned::{Held, Hold};
use crate::shown::Shown;
use crate::wishes::Time;

use super::Scene;
use super::bound::{self, Bound};

pub(super) struct InHand {
    model: Shown,
    pieces: Pieces,
    day: Option<Day>,
    /// The hour that the day has made last.
    time: Option<Time>,
    /// The lowest and the highest corner at home.
    ends: [[f64; 3]; 2],
    held: Held,
    /// It is elsewhere, or looks otherwise, than in the last picture; and whether it was there yet.
    is_new: bool,
    has_come: bool,
    /// What it has bound for all pictures, while the scene has its own there (`bound`).
    card: bound::Card,
    bound: Bound,
}

/// How each of so many pieces stands there: all of them turn about the middle of the building.
fn poses(count: usize, [x, y, z, turn]: [f64; 4]) -> Vec<Pose> {
    let spin = (turn != 0.0).then_some(Spin { axis: [0.0, 1.0, 0.0], pivot: [0.0; 3] });
    vec![Pose { way: [x, y, z], angle: turn, faded: 0.0, spin }; count]
}

/// The place of the *eye* as the building sees it that stands there: at home it is still.
fn as_at_home([x, y, z]: [f64; 3], [ax, ay, az, turn]: [f64; 4]) -> [f64; 3] {
    let ([x, z], (sin, cos)) = ([x - ax, z - az], turn.sin_cos());
    [x * cos - z * sin, y - ay, x * sin + z * cos]
}

impl InHand {
    fn new(mut model: Model) -> Result<Self, String> {
        let card = bound::Card::new()?;
        let before = card.now();
        let pieces = Pieces::new(&mut model).ok_or("the model has no pieces")?;
        model.carries(&pieces.split.numbers);
        let ends = [model.low, model.high];
        let mut day = model.day.take();
        let made = Shown::new(model, &pieces, day.as_mut());
        let bound = card.change(&before);
        let mut model = made?;
        // Else those of its lamps would follow the mouse later than it.
        model.shadows_at_once(true);
        let held = Held::default();
        Ok(Self {
            model,
            pieces,
            day,
            time: None,
            ends,
            held,
            is_new: true,
            has_come: false,
            card,
            bound,
        })
    }

    /// Do that with its own bound to the card, and give the scene back what it had there.
    fn alone<T>(&mut self, does: impl FnOnce(&mut Self) -> T) -> T {
        let before = self.card.change(&self.bound);
        let done = does(self);
        self.bound = self.card.change(&before);
        done
    }

    /// The light of that hour.
    fn sees(&mut self, wishes: &crate::wishes::Wishes, time: Time) -> Result<(), String> {
        if let Some(day) = self.day.as_mut().filter(|_| self.time != Some(time)) {
            day.makes(time, true);
            if let Some(own) = day.brings_sky() {
                self.model.sky_comes(own);
            }
            self.time = Some(time);
        }
        self.model.seen(wishes, self.day.as_ref().and_then(|own| own.at(time)))
    }
}

impl Scene {
    /// One takes that building into the hand; None: one places it or lets it go. It is seen from
    /// the first `moves_hand` on.
    pub fn takes_in_hand(&mut self, own: Option<Model>) -> Result<(), String> {
        self.held = None; // it gives back what it has on the card before the next one comes
        self.held = own.map(InHand::new).transpose()?.map(Box::new);
        self.sees_hand()
    }

    /// It stands there now, as it would stand in the scene that is made when it is placed, and may
    /// or may not stand there.
    pub fn moves_hand(&mut self, own: &Stand, hold: Hold) {
        let level = self.ground;
        let Some(hand) = &mut self.held else { return };
        let held = Held { hold, stands: [own.x, level, own.z, own.turn.to_radians()] };
        hand.is_new |= hand.held != held || !hand.has_come;
        (hand.held, hand.has_come) = (held, true);
    }

    /// For a single picture: the lines of its plan are there.
    pub fn waits_for_hand(&mut self) -> Result<(), String> {
        self.steps_hand(self.last.unwrap_or(0.0))?;
        self.held.iter_mut().for_each(|own| own.alone(|own| own.model.waits_for_plan()));
        Ok(())
    }

    /// The hour and all else that the user wishes for the scene goes for it too.
    pub(super) fn sees_hand(&mut self) -> Result<(), String> {
        let (wishes, time) = (self.wishes, self.time);
        match &mut self.held {
            Some(own) => own.alone(|own| own.sees(&wishes, time)),
            None => Ok(()),
        }
    }

    /// Go on to *now*; whether there is another picture of it.
    pub(super) fn steps_hand(&mut self, now: f64) -> Result<bool, String> {
        let (lived, pace) = (self.lived, self.model.pace);
        let (holds_sun, bright) = (self.model.holds_sun, self.model.bright);
        let (size, side) = (self.model.blasts.1, self.model.blasts.2);
        let stands = self.camera.stands();
        let wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
        let Some(hand) = self.held.as_mut().filter(|own| own.has_come) else { return Ok(false) };
        hand.alone(|hand| {
            let is_new = std::mem::take(&mut hand.is_new);
            let place = hand.held.stands;
            if is_new {
                let all = poses(hand.pieces.blocks.len(), place);
                hand.model.take(&hand.pieces, &all, None, &[], None)?;
                if hand.model.holds(hand.held, hand.ends).is_none() {
                    crate::journal::tells("NOT DRAWN: the look in the hand: its plan is not known");
                }
            }
            let own = &mut hand.model;
            (own.pace, own.holds_sun, own.bright) = (pace, holds_sun, bright);
            own.blasts = (Vec::new(), size, side);
            own.ticks(now);
            own.goes_on_planned(now);
            if let Some((eye, angle)) = stands {
                let eye = as_at_home(eye, place);
                own.looked_at(eye, angle);
                // Nothing of it is left out: what is too far away was chosen for where it is at home.
                own.leaves_small(eye, angle, true);
            }
            own.live(lived);
            own.swings(wind, None);
            Ok(is_new || own.is_planned() || own.lives())
        })
    }

    /// The shadows on it, before the picture begins.
    pub(super) fn shines_hand(
        &mut self,
        (projection, view): (&Matrix, &Matrix),
        size: [i32; 2],
    ) -> Result<(), String> {
        let of = &self.model;
        let (camera, unlit) = ((of.eye, of.shifted, of.straight), of.unlit);
        let Some(hand) = self.held.as_mut().filter(|own| own.has_come) else { return Ok(()) };
        hand.alone(|hand| {
            let own = &mut hand.model;
            (own.eye, own.shifted, own.straight) = camera;
            own.unlit = unlit;
            own.has_samples(None);
            own.shine(projection, view, size, Vec::new(), |_| ())
        })
    }

    /// Draw it over all that is solid already.
    pub(super) fn draws_hand(&mut self, projection: &Matrix, view: &Matrix) -> Result<(), String> {
        let Some(hand) = self.held.as_mut().filter(|own| own.has_come) else { return Ok(()) };
        crate::trace::mark(&mut self.trace, "the building in hand");
        let is_plain = self.wishes.is_plain();
        let finish = &mut self.finish;
        let behind = |gl: &Gl| match is_plain {
            true => Err("lines need no copy".into()),
            false => Ok([finish.copy_scene(gl)?, finish.copy_depth(gl)?]),
        };
        hand.alone(|hand| {
            let rest = hand.model.draw(projection, view)?;
            hand.model.draw_through(rest, projection, view, behind)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_effects::turn::shift;

    /// Its pieces, the lines of its plan and the scene that is made of it later go the same way.
    #[test]
    fn it_stands_where_the_scene_will_have_it() {
        let stands = [3.0, 0.5, -7.0, 0.5 * std::f64::consts::PI];
        let own = poses(1, stands)[0];
        let spin = own.spin.unwrap();
        let point = [2.0, 1.0, 1.0];
        let gone = shift(&spin.axis, own.angle, &spin.pivot, &point);
        let now: [f64; 3] = std::array::from_fn(|at| point[at] + gone[at] + own.way[at]);
        // x cos + z sin, -x sin + z cos: `turned` in files/src/scene.rs and `stands` in the shader.
        let wanted = [3.0 + 1.0, 1.5, -7.0 - 2.0];
        assert!((0..3).all(|at| (now[at] - wanted[at]).abs() < 1e-12), "{now:?}");
        let home = as_at_home(now, stands);
        assert!((0..3).all(|at| (home[at] - point[at]).abs() < 1e-12), "{home:?}");
        assert_eq!(poses(1, [1.0, 0.0, 0.0, 0.0])[0].spin, None);
    }
}
