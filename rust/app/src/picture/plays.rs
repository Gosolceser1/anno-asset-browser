//! A show, a hologram or a film begins, goes on and ends.

use anno_crowd::hologram::BuildUp;
use anno_effects::film_camera::Playing;
use anno_effects::groups::Site;
use anno_effects::overlaps::{self, Overlaps};
use anno_effects::pace;
use anno_effects::shape::Block;
use anno_effects::shots::{ALONE, HOLOGRAMS, Shot};
use anno_files::game::Which;

use crate::chain_tour::NO_CARTS;
use crate::collider::Collider;
use crate::dusty::Raises;
use crate::heard;
use crate::opening::Opens;
use crate::planned;
use crate::show::{self, Show};
use crate::ways_in::NO_ROOM;

use super::Scene;

/// Keep the user's pan and current film pose without baking the last impact into them.
fn steady(
    camera: &mut crate::camera::Camera,
    lowered: &mut [f64; 2],
    thud: Option<&mut anno_effects::thud::Thud>,
    shaken: Option<&mut crate::camera_shake::CameraShake>,
) {
    for (axis, shift) in camera.pan.iter_mut().zip(std::mem::take(lowered)) {
        *axis -= shift;
    }
    camera.turned = [0.; 2];
    if let Some(thud) = thud {
        *thud = Default::default();
    }
    if let Some(shaken) = shaken {
        shaken.settle();
    }
}

const NOTHING_GOES: &str = "This object has no part that such a show could move.";
const NO_BLAST: &str = "This show needs an explosion of the game, and its files cannot be read.";

/// What to say while the game's own weapon for the show with that *name* is still read; None: it
/// needs none.
pub(super) fn comes(name: &str) -> Option<&'static str> {
    match name {
        pace::SHELLED | pace::FIRE => Some("The gun is on its way…"),
        pace::BOMBED => Some("The airship is on its way…"),
        pace::ERUPTS => Some("The volcano is on its way…"),
        _ => None,
    }
}

impl Scene {
    /// A shot that goes between the pieces: give the film camera those as they hang, once, so
    /// that it finds its way beside the picture (`film.look_for_way` in app/exploded_shows.py).
    /// Until that is found, and without a show that takes the model apart, it goes around.
    pub(super) fn looks_for_way(&mut self) {
        if !self.film.wants_way() {
            return;
        }
        // First it has to be known what falls onto what.
        if self.collider.as_ref().is_some_and(Collider::works) {
            return;
        }
        let hanging = &self.pieces.hanging;
        let hangs = self.show.as_mut().and_then(|own| own.hangs(&hanging.0, &hanging.1));
        if let Some(triangles) = hangs {
            self.film.look_for_way(move || triangles);
        }
    }

    /// For a check without a window: wait for the way that the film camera looks for.
    pub fn waits_for_way(&mut self) {
        self.film.waits_for_way();
    }

    /// Whether the film camera has its way between the pieces, and whether it films at all.
    pub fn flies_through(&self) -> bool {
        self.film.flies_through()
    }

    pub fn is_filming(&self) -> bool {
        self.film.plays()
    }

    /// Whether the picture is out of its place now, because of a blow or of ground that shakes.
    pub fn gives_way(&self) -> bool {
        self.lowered != [0.0; 2] || self.camera.turned != [0.0; 2]
    }

    /// Fly the shot of the camera that has that number.
    pub fn films(&mut self, number: usize, now: f64) -> bool {
        self.opening.does(&self.pieces.split, self.camera.yaw, Opens::Turntable(false));
        let shot = ALONE[number % ALONE.len()].1;
        if shot.inside && self.ways_in.room.is_none() {
            self.says = Some(NO_ROOM);
            return false;
        }
        if shot.tours && self.tour.is_none() {
            self.says = Some(NO_CARTS);
            return false;
        }
        self.film_alone(shot, now);
        if let Some(ride) = self.tour.clone().filter(|_| shot.tours) {
            // Then the carts are where they wait for each other.
            self.lived = ride.begins();
            self.film.tours(&self.camera.eye(), ride);
            return true;
        }
        if self.opening.is_home() {
            let subject = self.ways_in.subject;
            self.film.look_for_subject(move || subject);
        }
        true
    }

    fn film_alone(&mut self, shot: Shot, now: f64) {
        let site = Site::new(&self.pieces.model([0.0, 1.0]), &self.manner);
        let stage = show::stage_of(&site, self.opening.arranged(), self.ways_in.room.clone());
        self.camera.widens();
        let mut eye = self.camera.eye();
        self.film.play(&mut eye, shot, stage, Playing { alone: true, ..Playing::default() }, now);
        self.camera.follows(&eye);
    }

    /// Let the model appear as the hologram with that *name*; false when there is none.
    fn appears(&mut self, name: &str, now: f64) -> bool {
        let Block { low, high } = self.pieces.reach();
        let Some(own) = BuildUp::new(name, low, high) else { return false };
        if let Some(&(_, shot)) = HOLOGRAMS.iter().find(|own| own.0 == name && self.wishes.filmed) {
            let shot = Shot { seconds: own.style().seconds(), ..shot };
            self.film_alone(shot, now);
        }
        self.build_up = Some((own, now));
        true
    }

    /// The game of what is open.
    pub fn which(&self) -> Option<Which> {
        self.which
    }

    /// The same for the looks of its own game when it is planned.
    fn plans(&mut self, name: &str, now: f64) -> bool {
        let Block { low, high } = self.pieces.whole();
        let Some(seconds) = self.model.plans(name, now, [low, high]) else { return false };
        self.dusts_site(now);
        heard::needs(self.model.plans_need().into_iter().map(|own| (None, own.1)).collect());
        if self.wishes.filmed {
            self.film_alone(planned::shot(name, seconds), now);
        }
        true
    }

    /// The dust of building waits for the show that begins *now*, and none is in the air.
    fn dusts_site(&mut self, now: f64) {
        let site = self.stuff.as_mut().and_then(|own| own.site.as_mut());
        site.into_iter().for_each(|own| own.begins(now));
    }

    /// Begin the show with that *name*, one with shots as soon as the gun is there: the picture
    /// does not stand still for that.
    pub(super) fn asks_for(&mut self, name: &'static str, now: f64) -> bool {
        let to = (&mut self.particles, &mut self.flights);
        if let Some(says) = comes(name).filter(|_| self.battery.is_coming(to)) {
            (self.awaits, self.says) = (Some(name), Some(says));
            return true;
        }
        self.plays(name, now)
    }

    /// Begin the show or the hologram with that *name*; false when there is none.
    pub fn plays(&mut self, name: &str, now: f64) -> bool {
        self.awaits = None;
        if self.appears(name, now) || self.plans(name, now) {
            return true;
        }
        // Some need what only one game has.
        if !show::names_of(self.which()).any(|own| own == name) {
            return false;
        }
        // What comes from far away does so on the side that is filmed, or else on the user's.
        let side = show::side_of(name, self.front).filter(|_| self.wishes.filmed);
        let toward = side.map(|yaw| [yaw.sin(), yaw.cos()]).unwrap_or_else(|| {
            let (_, view) = self.camera.matrices();
            let long = view[2].hypot(view[10]).max(1e-9);
            [view[2] / long, view[10] / long]
        });
        self.battery.leave();
        self.explosions.leave();
        if [pace::BLAST, pace::BLASTS].contains(&name)
            && !self.explosions.prepare(self.model.gl(), (&mut self.particles, &mut self.flights))
        {
            self.says = Some(NO_BLAST);
            return false;
        }
        // Shots need the game's gun: they wait for it.
        let to = (&mut self.particles, &mut self.flights);
        let weapons = self.battery.weapons(to, comes(name).is_some());
        match name {
            pace::BOMBED => self.battery.flies(&mut self.particles),
            pace::ERUPTS => self.battery.erupts(),
            _ => {}
        }
        let show = Show::new(name, &self.pieces, toward, &self.manner, &self.stone, weapons);
        let Some(mut show) = show else {
            self.says = Some(NOTHING_GOES);
            return false;
        };
        steady(&mut self.camera, &mut self.lowered, self.thud.as_mut(), self.shaken.as_mut());
        show.guns_tell(self.battery.tells());
        let needs = show.needs().into_iter();
        heard::needs(needs.map(|own| (self.battery.whose(own.0), own.1)).collect());
        if let Some(collider) = &mut self.collider {
            collider.stop();
            if let Some(job) = show.job() {
                collider.begin(job);
            }
        }
        if let Some((shot, stage)) =
            show.filmed(self.ways_in.room.clone()).filter(|_| self.wishes.filmed)
        {
            self.camera.widens();
            let mut eye = self.camera.eye();
            let how = Playing {
                alone: false,
                front: Some(self.front),
                around: self.ways_in.goes_around(now),
            };
            self.film.play(&mut eye, shot, stage, how, now);
            self.camera.follows(&eye);
        }
        self.raises = self
            .stuff
            .as_ref()
            .and_then(|stuff| Raises::new(&show, &self.pieces, stuff, &self.made));
        self.swings.begins();
        self.swung = 0.0;
        self.debris.begin_show();
        (self.show, self.air) = (Some(show), None);
        // An open model closes first.
        self.opening.does(&self.pieces.split, self.camera.yaw, Opens::Together);
        true
    }

    /// End what plays before its time: the model stands there whole. Whether anything played.
    pub(super) fn skips(&mut self) -> bool {
        let awaited = self.awaits.take().is_some();
        if !self.is_playing() {
            return awaited;
        }
        self.ends();
        self.model.ends_plan();
        self.dusts_site(0.0);
        self.build_up = None;
        self.film.go_home();
        true
    }

    /// The show is over.
    pub(super) fn ends(&mut self) {
        (self.show, self.raises, self.air) = (None, None, None);
        self.model.gale = None;
        self.signs_now = None;
        heard::works(1.0);
        heard::is_over();
        self.clouds.clear();
        self.stones.clear();
        self.debris.ends();
        self.battery.leave();
        self.model.home();
        self.model.hold(self.lived, &[], &[], None, &[]);
    }

    /// Whether a show, a hologram or a blueprint of the game plays.
    pub fn is_playing(&self) -> bool {
        self.show.is_some() || self.build_up.is_some() || self.model.is_planned()
    }

    /// Find the lines of a plan now, and not while it plays; and read the volcano now.
    pub fn waits_for_plan(&mut self) {
        self.model.waits_for_plan();
        self.battery.brings((&mut self.particles, &mut self.flights), true);
    }

    /// Work out all collisions of the show now, and not while it plays; how deep things are in
    /// each other then.
    pub fn collides(&mut self) -> Option<Overlaps> {
        let (show, collider) = (self.show.as_mut()?, self.collider.as_mut()?);
        let job = collider.job()?.clone();
        let film = collider.finish()?;
        let found = overlaps::of(&job, film.poses());
        show.filmed_falls(film);
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_keeps_the_pan_but_not_the_impact() {
        let mut camera = crate::camera::Camera::new([0.; 3], 1.);
        let mut thud = anno_effects::thud::Thud::new();
        let mut shaken = crate::camera_shake::CameraShake::new(Default::default());
        let tick = 1. / 60.;
        let pan = [13., -14.];
        thud.slam(1., false);
        let down = thud.step(tick, 2400.).unwrap();
        for which in [Which::Anno1800, Which::Anno117] {
            let mut lowered = if which == Which::Anno1800 { [0., down] } else { [2., -1.] };
            camera.pan = [pan[0] + lowered[0], pan[1] + lowered[1]];
            camera.turned = [0.02, -0.04];
            match which {
                Which::Anno1800 => steady(&mut camera, &mut lowered, Some(&mut thud), None),
                Which::Anno117 => steady(&mut camera, &mut lowered, None, Some(&mut shaken)),
            }
            assert_eq!(camera.pan, pan);
            assert_eq!(camera.turned, [0.; 2]);
            assert_eq!(lowered, [0.; 2]);
        }
        assert_eq!(thud.step(0., 2400.), None);
        assert_eq!(thud.step(tick, 2400.), None);
        thud.slam(1., false);
        assert_eq!(thud.step(tick, 2400.), Some(down));
    }
}
