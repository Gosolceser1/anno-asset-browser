//! The building that one is about to place: a second model in the same picture, which goes with the
//! mouse. How it looks says its game (`planned::Hold`): as it always is where it may stand, as a plan
//! when one places plans, and where it may not stand in Anno 1800 as a coloured hologram and in Anno
//! 117 with its surface in the colour of the region.
//!
//! It has a light of its own hour, a shadow on itself and all of its materials. NOT there: its
//! shadow on what stands beside it and the other way round, and its smoke.
use std::time::Duration;

use anno_effects::shape::{Pose, Spin};
use anno_files::scene::Stand;
use anno_render::gl::Gl;

use crate::camera::Matrix;
use crate::daylight::Day;
use crate::model::Model;
use crate::pieces::Pieces;
use crate::planned::{Held, Hold};
use crate::shown::Shown;
use crate::site_dust::SiteDust;
use crate::turns::{self, Making};
use crate::wishes::Time;

use super::Scene;
use super::bound::{self, Bound, Middle};

pub(super) struct InHand {
    pub(super) model: Shown,
    pieces: Pieces,
    day: Option<Day>,
    /// The hour that the day has made last.
    time: Option<Time>,
    /// The lowest and the highest corner at home.
    pub(super) ends: [[f64; 3]; 2],
    pub(super) held: Held,
    /// Where it was set down since this scene was made (`set_down`): there it stands too.
    pub(super) downs: Vec<Held>,
    /// The dust of building it, which its game starts then.
    pub(super) dust: Option<SiteDust>,
    /// It is elsewhere, or looks otherwise, than in the last picture; and whether it was there yet.
    pub(super) is_new: bool,
    has_come: bool,
    /// What it did already for the first time, which takes longest: 1 it moved, 2 it has its
    /// shadows, 3 it is drawn. One of them comes with each picture.
    pub(super) begun: u8,
    /// What it has bound for all pictures, while the scene has its own there (`bound`).
    card: bound::Card,
    bound: Bound,
}

/// OURS: so much of each picture's time goes into a building that comes. At 160 pictures a second
/// one has 6.2 ms.
const TURN: Duration = Duration::from_millis(2);

/// `InHand::begun`.
const SHONE: u8 = 2;
pub(super) const DRAWN: u8 = 3;

/// The building that comes to the card a little with every picture, and what it is to do there.
#[derive(Default)]
pub(super) struct Coming {
    now: Option<Makes>,
    /// Another one was taken meanwhile; `Some(None)`: none is wanted any more.
    next: Option<Option<Box<Model>>>,
    /// Where `moves_hand` wants it.
    held: Option<Held>,
}

struct Makes {
    work: Making<InHand>,
    card: bound::Card,
    /// What it had bound when it stopped.
    bound: Bound,
    middle: Middle,
}

impl Makes {
    fn new(model: Box<Model>) -> Result<Self, String> {
        let card = bound::Card::new()?;
        let (bound, middle) = (card.now(), card.middle());
        Ok(Self { work: Making::begins(move || InHand::new(*model))?, card, bound, middle })
    }

    /// One turn, or all that is left; the scene has its own bound to the card again afterwards.
    fn goes(&mut self, lasts: Option<Duration>) -> Option<Result<InHand, String>> {
        // The first says what is active, before the second goes through the units.
        let middle = self.card.middle();
        let before = self.card.change(&self.bound);
        self.card.goes_on(&self.middle);
        let done = match lasts {
            Some(own) => self.work.goes(own),
            None => Some(self.work.ends()),
        };
        self.middle = self.card.middle();
        self.bound = self.card.change(&before);
        self.card.goes_on(&middle);
        done
    }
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
        let pieces = turns::beside(|| {
            let pieces = Pieces::new(&mut model)?;
            model.carries(&pieces.split.numbers);
            Some(pieces)
        });
        let pieces = pieces.ok_or("the model has no pieces")?;
        let ends = [model.low, model.high];
        let mut day = model.day.take();
        let dust = model.dust.take().and_then(|own| own.site);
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
            downs: Vec::new(),
            dust,
            is_new: true,
            has_come: false,
            begun: 0,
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

    /// It is at the mouse, or stands somewhere.
    fn is_seen(&self) -> bool {
        self.has_come || !self.downs.is_empty()
    }

    /// Whether it takes part in that step of a picture (`begun`).
    fn does(&self, step: u8) -> bool {
        self.is_seen() && self.begun >= step
    }

    /// Whether one that was set down still goes down at the second *now*.
    pub(super) fn goes_down(&self, now: f64) -> bool {
        let lasts = self.model.builds_for();
        let is_young =
            |own: &Held| matches!(own.hold, Hold::Down { since, .. } if now < since + lasts);
        self.downs.iter().any(is_young)
    }

    /// All places where it is drawn, that at the mouse last.
    fn places(&self) -> Vec<Held> {
        self.downs.iter().copied().chain(self.has_come.then_some(self.held)).collect()
    }

    /// From now on the model stands there and looks so; whether it plays.
    fn stands(&mut self, own: Held, is_new: bool, now: f64) -> Result<bool, String> {
        if is_new {
            let all = poses(self.pieces.blocks.len(), own.stands);
            self.model.take(&self.pieces, &all, None, &[], None)?;
            if self.model.holds(own, self.ends).is_none() {
                crate::journal::tells("NOT DRAWN: the look in the hand: its plan is not known");
            }
        }
        Ok(self.model.goes_on_planned(now))
    }

    /// The place of the *eye*, as the building at that place sees it.
    fn is_looked_at(&mut self, stands: Option<([f64; 3], f64)>, place: [f64; 4]) {
        if let Some((eye, angle)) = stands {
            let eye = as_at_home(eye, place);
            self.model.looked_at(eye, angle);
            // Nothing of it is left out: what is too far away was chosen for where it is at home.
            self.model.leaves_small(eye, angle, true);
        }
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
    /// the first `moves_hand` on, as soon as it has come to the card: that is done a little with
    /// every picture (`hand_comes`), and what fails then is told in the journal.
    pub fn takes_in_hand(&mut self, own: Option<Model>) -> Result<(), String> {
        // It gives back what it has on the card before the next one comes, but for what it was set
        // down as: that stands there until the next scene.
        if let Some(mut before) = self.held.take().filter(|own| !own.downs.is_empty()) {
            before.has_come = false;
            self.put.push(before);
        }
        self.coming.held = None;
        let own = own.map(Box::new);
        if self.coming.now.is_some() {
            self.coming.next = Some(own); // one that is begun has to be ended first
        } else {
            self.coming.now = own.map(Makes::new).transpose()?;
        }
        Ok(())
    }

    /// The next turn of a building that comes to the card, or with *at_once* all of it. Whether
    /// there is more to do.
    pub fn hand_comes(&mut self, at_once: bool) -> bool {
        while let Some(own) = &mut self.coming.now {
            let done = own.goes((!at_once).then_some(TURN));
            let Some(done) = done else { return true };
            self.coming.now = None;
            let came = match self.coming.next.take() {
                None => done.and_then(|own| self.has_come(own)),
                Some(None) => Ok(()),
                Some(Some(own)) => Makes::new(own).map(|own| self.coming.now = Some(own)),
            };
            if let Err(why) = came {
                crate::journal::tells(&format!("NOT DRAWN in the hand: {why}"));
            }
            if !at_once {
                return self.coming.now.is_some();
            }
        }
        false
    }

    /// Whoever wants to do something with it now waits until it has come.
    pub(super) fn hand_is_there(&mut self) {
        self.hand_comes(true);
    }

    /// Whether the building that was taken up is still on its way: so long nothing of it is drawn.
    #[expect(dead_code, reason = "called by picture/mouse.rs with window's next commit")]
    pub fn is_hand_coming(&self) -> bool {
        self.coming.now.is_some()
    }

    /// This scene goes: what still comes to its card does not come any more.
    pub fn gives_up_hand(&mut self) {
        self.coming = Coming::default();
    }

    /// It is on the card.
    fn has_come(&mut self, own: InHand) -> Result<(), String> {
        self.held = Some(Box::new(own));
        if let Some(hand) = &mut self.held {
            if let Some(held) = self.coming.held.take() {
                (hand.held, hand.has_come) = (held, true);
            }
            match (&mut hand.dust, &mut self.particles) {
                (Some(dust), Some(to)) => dust.add(self.model.gl(), (to, &mut self.flights)),
                _ => hand.dust = None, // nothing of this game's dust can be drawn
            }
        }
        self.sees_hand()
    }

    /// It stands there now, as it would stand in the scene that is made when it is placed, and may
    /// or may not stand there.
    pub fn moves_hand(&mut self, own: &Stand, hold: Hold) {
        let held = Held { hold, stands: [own.x, self.ground, own.z, own.turn.to_radians()] };
        let Some(hand) = &mut self.held else {
            self.coming.held = Some(held);
            return;
        };
        hand.is_new |= hand.held != held || !hand.has_come;
        (hand.held, hand.has_come) = (held, true);
    }

    /// It is not seen until the next `moves_hand`; what was set down of it stays.
    pub fn hides_hand(&mut self) {
        self.coming.held = None;
        if let Some(hand) = self.held.as_mut().filter(|own| own.has_come) {
            (hand.is_new, hand.has_come) = (true, false);
        }
    }

    /// For a single picture: the lines of its plan are there.
    pub fn waits_for_hand(&mut self) -> Result<(), String> {
        self.hand_is_there();
        self.held.iter_mut().for_each(|own| own.begun = DRAWN);
        self.steps_hand(self.last.unwrap_or(0.0))?;
        self.held.iter_mut().for_each(|own| own.alone(|own| own.model.waits_for_plan()));
        Ok(())
    }

    /// The hour and all else that the user wishes for the scene goes for it too.
    pub(super) fn sees_hand(&mut self) -> Result<(), String> {
        let (wishes, time) = (self.wishes, self.time);
        let mut hands = self.put.iter_mut().chain(self.held.iter_mut());
        hands.try_for_each(|own| own.alone(|own| own.sees(&wishes, time)))
    }

    pub(super) fn hands(&self) -> impl Iterator<Item = &InHand> {
        self.put.iter().chain(self.held.iter()).map(|own| &**own)
    }

    /// Go on to *now*; whether there is another picture of it.
    pub(super) fn steps_hand(&mut self, now: f64) -> Result<bool, String> {
        let comes = self.hand_comes(false);
        let (lived, pace) = (self.lived, self.model.pace);
        let (holds_sun, bright) = (self.model.holds_sun, self.model.bright);
        let (size, side) = (self.model.blasts.1, self.model.blasts.2);
        let stands = self.camera.stands();
        let mut wind = self.day.as_mut().and_then(|own| own.wind.as_mut());
        let is_dusty = |own: &SiteDust| own.is_seen(now);
        let mut goes = comes || self.settling.iter().any(is_dusty);
        for hand in self.put.iter_mut().chain(self.held.iter_mut()).filter(|own| own.is_seen()) {
            goes |= hand.dust.as_ref().is_some_and(is_dusty) || hand.begun < DRAWN;
            hand.begun = DRAWN.min(hand.begun + 1);
            goes |= hand.alone(|hand| {
                let Some(place) = hand.places().pop() else { return Ok(false) };
                let is_new = std::mem::take(&mut hand.is_new);
                let own = &mut hand.model;
                (own.pace, own.holds_sun, own.bright) = (pace, holds_sun, bright);
                own.blasts = (Vec::new(), size, side);
                own.ticks(now);
                let plays = hand.stands(place, is_new, now)?;
                hand.is_looked_at(stands, place.stands);
                let own = &mut hand.model;
                own.live(lived);
                own.swings(wind.as_deref_mut(), None);
                Ok::<_, String>(is_new || plays || own.lives() || hand.goes_down(now))
            })?;
        }
        Ok(goes)
    }

    /// The shadows on it, before the picture begins; where it stands more than once, `draws_hand`
    /// makes them for each place.
    pub(super) fn shines_hand(
        &mut self,
        (projection, view): (&Matrix, &Matrix),
        size: [i32; 2],
    ) -> Result<(), String> {
        let of = &self.model;
        let (camera, unlit) = ((of.eye, of.shifted, of.straight), of.unlit);
        for hand in self.put.iter_mut().chain(self.held.iter_mut()).filter(|own| own.does(SHONE)) {
            hand.alone(|hand| {
                let own = &mut hand.model;
                (own.eye, own.shifted, own.straight) = camera;
                own.unlit = unlit;
                own.has_samples(None);
                match hand.downs.is_empty() {
                    true => own.shine(projection, view, size, Vec::new(), |_| ()),
                    false => Ok(()),
                }
            })?;
        }
        Ok(())
    }

    /// Draw it over all that is solid already.
    pub(super) fn draws_hand(&mut self, projection: &Matrix, view: &Matrix) -> Result<(), String> {
        if !self.hands().any(|own| own.does(DRAWN)) {
            return Ok(());
        }
        crate::trace::mark(&mut self.trace, "the building in hand");
        let is_plain = self.wishes.is_plain();
        let (now, stands, size) =
            (self.last.unwrap_or(0.0), self.camera.stands(), self.camera.size);
        let size = size.map(|own| own as i32);
        let finish = &mut self.finish;
        let mut behind = |gl: &Gl| match is_plain {
            true => Err("lines need no copy".into()),
            false => Ok([finish.copy_scene(gl)?, finish.copy_depth(gl)?]),
        };
        for hand in self.put.iter_mut().chain(self.held.iter_mut()).filter(|own| own.does(DRAWN)) {
            hand.alone(|hand| {
                if hand.downs.is_empty() {
                    let rest = hand.model.draw(projection, view)?;
                    return hand.model.draw_through(rest, projection, view, &mut behind);
                }
                for place in hand.places() {
                    hand.stands(place, true, now)?;
                    hand.is_looked_at(stands, place.stands);
                    let into = hand.card.target();
                    hand.model.shine(projection, view, size, Vec::new(), |_| ())?;
                    hand.card.draws_into(&into);
                    let rest = hand.model.draw(projection, view)?;
                    hand.model.draw_through(rest, projection, view, &mut behind)?;
                }
                Ok(())
            })?;
        }
        Ok(())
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
