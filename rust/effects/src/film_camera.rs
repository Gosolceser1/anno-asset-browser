//! The film camera: while an effect plays, or alone, the camera moves as it does in films
//! (shots.rs), and then goes back to where the user had it. It lets go at once when somebody
//! else moves the camera: app/film_camera.py.
//!
//! A look of the viewer, not something the games do.
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use crate::aim::{
    Aim, EYES, GETS_CLOSE, LOOKS, NEAREST, Stage, along, axes, nothing_seen, off, picture_edge,
};
use crate::chain_ride;
use crate::flown::Flown;
use crate::home::soft;
use crate::inside::Inside;
use crate::shape::{Way, length, minus, plus, shorter};
use crate::shell_ride::{View, mix};
use crate::shots::{INTO, ROUND, Rig, Shot};
use crate::space::apart;
use crate::through;

const LEAVES: f64 = 2.6; // seconds back to the user's view,
const TURNS_HOME: f64 = 2.6; // and at least so many for each radian that it has to go round
const CIRCLE: f64 = 16.0; // seconds once around the model before an effect: one looks at it,
const GOES_OVER: f64 = 2.0; // and so long before that is over it already goes on to the shot
const COASTS: f64 = 0.45; // seconds in which it loses the speed it had when it sets off for a new
// place: one movement goes over into the next
const TOURS: f64 = 3.5; // seconds to where the way with the carts of a chain begins
const TURNS_TO: f64 = 3.3; // seconds to a shot for each radian that it has to go round, at least
const NEAR: f64 = 0.4; // of the way that takes the time of a shot: what is nearer takes less,
const SHORT: f64 = 0.35; // down to that share of it
const BLANK: f64 = 0.06; // of the looks on a way through the pieces show nothing at the most:
// what is so low or small that one is by it at once is gone around
const PASSES: f64 = 20.0; // about so many it needs on its way through an open building
const BEYOND: f64 = 0.8; // of the way to a gun it looks at the model and goes round it, away from
const TURNS_TO_GUN: f64 = 0.7; // it and past the gun; and from there it turns to that
const DRIFTS: f64 = 0.025; // radians a second that it goes on around the model behind a shell, and
const SETTLES: f64 = 0.75; // from that share of any other shot on: no picture stands quite still
const RESTS: f64 = 0.6; // seconds it still stands there when all is over,
const RESTS_IN: f64 = 2.5; // and so many where one looks into what stands there now
const SWAYS: f64 = 0.006; // of the picture's height: how far a hand that holds it moves,
const BEATS: [[[f64; 2]; 2]; 2] = [[[0.23, 1.0], [0.61, 0.5]], [[0.31, 0.7], [0.47, 0.6]]];
// (a second, how much) of that to the side, and up and down
const CLOSE: f64 = 0.35; // of the way to the model: how far off is what it looks at inside
const RAMPS: f64 = 0.25; // of the time of a shot it sets off, and as long it brakes
const SEEKS: f64 = 0.12; // of the time of a shot: from there the camera turns to something worth
const FINDS: f64 = 0.42; // seeing, is there,
const LETS_GO: f64 = 0.66; // and goes back to the whole model
const HEEDED: f64 = 0.7; // so much it turns there,
const CLOSER: f64 = 0.28; // and so much nearer it goes
const LONGEST_STEP: f64 = 0.05; // seconds: a slow picture does not make it jump
const HOUSE: f64 = 6.0; // the diagonal of a house: round what is larger one goes more slowly,
const LONGEST: f64 = 1.5; // but no more than so many times

/// The camera of the viewer, told anew before each call. Those above *wide* are moved.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub yaw: f64,
    pub pitch: f64,
    pub zoom: f64,
    /// Pixels that the picture is moved to the right and down.
    pub pan: [f64; 2],
    /// What it goes round.
    pub center: Way,
    /// The size of the picture.
    pub wide: f64,
    pub high: f64,
    /// How far it is from its center with this zoom.
    pub away: f64,
    /// Whether the user drags it,
    pub held: bool,
    /// whether the zoom is that of the whole model, by the viewer and not by the user,
    pub framed: bool,
    /// and how often the user has pressed a key or a button.
    pub touched: u64,
}

/// An effect that plays.
pub trait Plays {
    /// How much of it is told after so many seconds, 0 to 1.
    fn told(&self, seconds: f64) -> f64;
    /// The second from which on nothing moves any more.
    fn calm(&self) -> f64;
    /// The camera behind its first shell; *last*: that of the whole building.
    fn ride(&self, seconds: f64, last: View) -> View;
}

/// What the camera has in addition to the user's view: radians, the logarithm of the zoom, the
/// pixels that the picture is moved, how much the camera sways, and how far the point that it
/// goes round is moved: inside of the model it is not the middle of that.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Adds {
    yaw: f64,
    pitch: f64,
    zoom: f64,
    pan: [f64; 2],
    sways: f64,
    shift: Way,
}

impl Adds {
    fn with(&self, other: &Self, on: impl Fn(f64, f64) -> f64) -> Self {
        Self {
            yaw: on(self.yaw, other.yaw),
            pitch: on(self.pitch, other.pitch),
            zoom: on(self.zoom, other.zoom),
            pan: std::array::from_fn(|axis| on(self.pan[axis], other.pan[axis])),
            sways: on(self.sways, other.sways),
            shift: std::array::from_fn(|axis| on(self.shift[axis], other.shift[axis])),
        }
    }

    fn toward(&self, last: &Self, share: f64) -> Self {
        self.with(last, |a, b| a + (b - a) * share)
    }
}

/// The way of a shot after that *share* of its time: a quarter of that it sets off, a quarter it
/// brakes, and between those it goes evenly.
fn glide(share: f64) -> f64 {
    let share = share.clamp(0.0, 1.0);
    if share > 0.5 {
        return 1.0 - glide(1.0 - share);
    }
    let part = (share / RAMPS).min(1.0);
    (RAMPS * part.powi(3) * (1.0 - 0.5 * part) + (share - RAMPS).max(0.0)) / (1.0 - RAMPS)
}

/// What it does now.
struct Doing {
    shot: Shot,
    /// How far it is from the model where a Rig is not nearer, and the seconds until it is there.
    away: f64,
    comes: f64,
    /// Of the shot, and seconds since that is over.
    share: f64,
    stood: f64,
    /// The seconds that it drifts on when that is nearly over.
    drifts: f64,
    /// Whether the pieces of the effect have begun to fly.
    flies: bool,
    inside: Option<Inside>,
    /// Beside the gun of a shot that rides.
    at_gun: Option<View>,
    way: Option<(Flown, Vec<[f64; 2]>)>,
    ways: Option<Receiver<(Flown, Vec<[f64; 2]>)>>,
    /// Something that is worth seeing.
    subject: Option<Way>,
    subjects: Option<Receiver<Way>>,
    /// The way with the carts of a chain, and its last yaw: from there it goes the shorter way on.
    tour: Option<(chain_ride::Ride, f64)>,
}

impl Doing {
    /// How far it is on its way: it begins and ends softly. Through the pieces it goes the faster
    /// the slower they are, which is soft already.
    fn glides(&self) -> f64 {
        let (share, softly) = (self.share, glide(self.share));
        if self.shot.through { share + (softly - share) * soft(2.0 * share) } else { softly }
    }

    /// Radians: on in the direction in which the shot goes.
    fn drifted(&self) -> f64 {
        DRIFTS * self.drifts.copysign(self.shot.ends.around - self.shot.begins.around)
    }
}

/// What it does from when it takes the camera until the user has it again.
struct Films {
    aim: Aim,
    /// The (yaw, pitch, zoom) of the user, and as it left them.
    home: [f64; 3],
    left: [f64; 3],
    /// The pixels that the user had moved the picture down.
    down: f64,
    /// The yaw at which it has been around the model, and so many radians it goes for that.
    stops: f64,
    round: f64,
    /// The shots that come when it has been around the model.
    next: Vec<Shot>,
    touched: u64,
    /// Now, and when it set off for what it does now; the speed of it, and what it had then.
    adds: Adds,
    from: Adds,
    speed: Adds,
    had: Adds,
    /// The pixels it has moved the picture.
    moved: [f64; 2],
    /// None: it goes home.
    doing: Option<Doing>,
    /// Whether the viewer's own center is moved, not the picture: so it comes out of a model,
    /// and a mixture of both would swing.
    placed: bool,
    /// The seconds of a shot that plays alone, None with an effect.
    alone: Option<f64>,
    gone: f64,
    clock: f64,
    last: f64,
    /// The second of what lives in the picture.
    lives: f64,
}

/// The film camera of one viewer.
#[derive(Default)]
pub struct FilmCamera {
    films: Option<Films>,
}

/// How a shot is to be played.
#[derive(Clone, Copy, Default)]
pub struct Playing {
    /// For itself, or else along with the effect that begins next.
    pub alone: bool,
    /// The yaw before the front of the model, None for the one that the user has.
    pub front: Option<f64>,
    /// It first goes once around it, and through it if it is open from above.
    pub around: bool,
}

impl FilmCamera {
    /// Whether it has the camera, or is on its way home.
    pub fn plays(&self) -> bool {
        self.films.is_some()
    }

    /// Whether an effect that has to wait for the camera may begin.
    pub fn there(&self) -> bool {
        let Some(films) = &self.films else { return true };
        let Some(doing) = &films.doing else { return true };
        films.next.is_empty() && films.gone >= doing.comes - doing.shot.early
    }

    /// The seconds until then, as far as one knows that now. None: nobody films.
    pub fn begins_in(&self) -> Option<f64> {
        let films = self.films.as_ref()?;
        let doing = films.doing.as_ref()?;
        let Some(last) = films.next.last() else {
            return Some((doing.comes - doing.shot.early - films.gone).max(0.0));
        };
        let passes = if films.next.iter().any(|own| own.inside) { PASSES } else { 0.0 };
        Some(films.takes_to_show() - films.gone + passes + last.comes - last.early)
    }

    /// Whether the shot goes through what flies and nobody looks for its way yet: then
    /// `look_for_way` has to be called.
    pub fn wants_way(&self) -> bool {
        let doing = self.films.as_ref().and_then(|films| films.doing.as_ref());
        doing.is_some_and(|doing| doing.shot.through && doing.ways.is_none())
    }

    /// Keep the assembled model visible through an orbit, indoor pass or directed lead.
    pub fn introducing(&self) -> bool {
        self.films.as_ref().is_some_and(|films| {
            !films.next.is_empty()
                || (films.doing.as_ref().is_some_and(|doing| doing.shot.arc.is_some())
                    && !self.there())
        })
    }

    /// The show that it films is over. A shot that never saw it fly would wait for it for ever:
    /// it has seen all there was. One that still looks at the model has nothing to film any more.
    pub fn show_is_over(&mut self) {
        let Some(films) = &mut self.films else { return };
        if !films.next.is_empty() {
            films.go_home();
        } else if let Some(doing) = &mut films.doing {
            doing.flies = true;
        }
    }

    /// Whether it has its way between the pieces.
    pub fn flies_through(&self) -> bool {
        let doing = self.films.as_ref().and_then(|films| films.doing.as_ref());
        doing.is_some_and(|doing| doing.way.is_some())
    }

    /// Wait until the way that `look_for_way` looks for is found or given up: for a check without
    /// a window, whose seconds do not wait for anything. The window never waits.
    pub fn waits_for_way(&mut self) {
        let doing = self.films.as_mut().and_then(|films| films.doing.as_mut());
        let Some(doing) = doing.filter(|doing| doing.way.is_none() && doing.share == 0.0) else {
            return;
        };
        if let Some(way) = doing.ways.as_ref().and_then(|ways| ways.recv().ok()) {
            doing.way = Some(way);
        }
    }

    /// Film what is on the *stage* with *shot* from the second *now* on.
    pub fn play(&mut self, eye: &mut Eye, shot: Shot, stage: Stage, how: Playing, now: f64) {
        let Playing { alone, front, around } = how;
        let kept = self.films.take().and_then(|mut films| {
            if films.taken(eye) {
                films.back_to_middle(eye);
                return None;
            }
            Some(films)
        });
        let home = kept.as_ref().map_or([eye.yaw, eye.pitch, eye.zoom], |films| films.home);
        let mut faces = home[0] + front.map_or(0.0, |front| shorter(front - home[0]));
        if shot.arc.is_some() {
            // Stage the reveal on the side nearest the viewer, even when looking at the back.
            faces += FRAC_PI_2 * ((home[0] - faces) / FRAC_PI_2).round_ties_even();
        }
        let mut shot = shot.facing(faces);
        let open = stage.room.is_some();
        shot.inside &= open;
        let aim = Aim { stage: Arc::new(stage.over_ground()), faces, own: home[1] };
        shot = aim.over_rim(shot, [eye.wide, eye.high]);
        let mut films = match kept {
            Some(films) => Films { aim, next: Vec::new(), ..films },
            None => Films::new(aim, home, eye, now),
        };
        films.alone = alone.then_some(0.0);
        if shot.inside {
            films.goes_round(eye, vec![shot]);
        } else if around && shot.arc.is_none() && !shot.opening_ride {
            films.goes_round(eye, if open { vec![INTO, shot] } else { vec![shot] });
        } else {
            films.begin(eye, shot);
        }
        self.films = Some(films);
    }

    /// Find the way through the pieces beside the picture. *triangles*: what gives those as they
    /// hang there. Until it is found, or without one, it goes around.
    pub fn look_for_way<F>(&mut self, triangles: F)
    where
        F: FnOnce() -> Vec<[Way; 3]> + Send + 'static,
    {
        let Some(films) = &mut self.films else { return };
        let Some(doing) = &mut films.doing else { return };
        let (aim, shot, away) = (films.aim.clone(), doing.shot, doing.away);
        let (tell, told) = channel();
        doing.ways = Some(told);
        thread::spawn(move || {
            let ground = aim.stage.ground + EYES * aim.stage.high();
            let (first, last) = (aim.eye(&shot.begins, away), aim.eye(&shot.ends, away));
            let triangles = triangles();
            if let Some(found) = through::find(&triangles, ground, first, last) {
                let way = Flown::new(&found);
                let some = through::some(&triangles, ground);
                let looks = aim.looks_along(&way, &shot, away, &some);
                let blank = nothing_seen(&way, &looks, &some) as f64 / LOOKS as f64;
                if blank <= BLANK {
                    let _ = tell.send((way, looks)); // nobody waits when the shot is over
                }
            }
        });
    }

    /// Look beside the picture for something that is worth seeing: *subject* gives the place of
    /// the best. A shot that goes round the model looks at all of it.
    pub fn look_for_subject<F>(&mut self, subject: F)
    where
        F: FnOnce() -> Option<Way> + Send + 'static,
    {
        let doing = self.films.as_mut().and_then(|films| films.doing.as_mut());
        let Some(doing) = doing else { return };
        if (doing.shot.ends.around - doing.shot.begins.around).abs() > 0.5 * PI {
            return;
        }
        let (tell, told) = channel();
        doing.subjects = Some(told);
        thread::spawn(move || subject().map(|point| tell.send(point)));
    }

    /// The shot that plays goes with the carts of a chain. It is over when that is.
    pub fn tours(&mut self, eye: &Eye, ride: chain_ride::Ride) {
        let Some(films) = &mut self.films else { return };
        let first = films.adds_at(eye, 0.0, ride.at(ride.begins()));
        films.from.yaw = first.yaw + shorter(films.from.yaw - first.yaw);
        let turns = (first.yaw - films.from.yaw).abs();
        let Some(doing) = &mut films.doing else { return };
        doing.comes = TOURS.max(TURNS_TO * turns);
        doing.tour = Some((ride, first.yaw));
    }

    /// The second at which what lives in the picture is: carts and people have a clock of their own.
    pub fn lives(&mut self, seconds: f64) {
        if let Some(films) = &mut self.films {
            films.lives = seconds;
        }
    }

    /// Go back to the user's view.
    pub fn go_home(&mut self) {
        if let Some(films) = &mut self.films {
            films.go_home();
        }
    }

    /// Give the user's view back at once: somebody wants to know it.
    pub fn leave(&mut self, eye: &mut Eye) {
        if let Some(mut films) = self.films.take() {
            if films.taken(eye) {
                films.back_to_middle(eye);
            } else {
                films.set(eye, Adds::default());
            }
        }
    }

    /// Go on to the moment *now*, with the effect that plays and how many seconds that already
    /// does. True while it moves.
    pub fn step(&mut self, eye: &mut Eye, flight: Option<(&dyn Plays, f64)>, now: f64) -> bool {
        let Some(films) = &mut self.films else { return false };
        if films.taken(eye) {
            films.back_to_middle(eye);
            self.films = None;
            return false;
        }
        let seconds = (now - films.last).clamp(0.0, LONGEST_STEP); // a clock set back counts as 0
        films.last = now;
        films.gone += seconds;
        films.clock += seconds;
        let before = films.adds;
        let ends = films.moves(eye, flight, seconds);
        if seconds > 0.0 {
            let mut went = before.with(&films.adds, |a, b| b - a);
            went.yaw = shorter(went.yaw);
            films.speed = went.with(&went, |way, _| way / seconds);
        }
        if ends {
            self.films = None;
        }
        true
    }
}

impl Films {
    fn new(aim: Aim, home: [f64; 3], eye: &Eye, now: f64) -> Self {
        let nothing = Adds::default();
        Self {
            aim,
            home,
            left: home,
            down: eye.pan[1],
            stops: 0.0,
            round: 0.0,
            next: Vec::new(),
            touched: eye.touched,
            adds: nothing,
            from: nothing,
            speed: nothing,
            had: nothing,
            moved: [0.0; 2],
            doing: None,
            placed: false,
            alone: None,
            gone: 0.0,
            clock: 0.0,
            last: now,
            lives: 0.0,
        }
    }

    /// Go from here to where that Shot begins.
    fn begin(&mut self, eye: &Eye, shot: Shot) {
        self.sets_off();
        let faces = self.aim.faces;
        let starts = if shot.inside { self.stops } else { faces + shot.begins.around };
        let starts = starts - self.home[0];
        // The shorter way round to there.
        self.from.yaw = starts + shorter(self.from.yaw - starts);
        // A farm can have its center out in the fields, behind the shot of the building.
        // Panning around that center would ask for a negative camera distance. Move the
        // actual center for the entire shot, including the approach to a flythrough.
        let block = self.aim.stage.block;
        let outside = |i: usize| !(block.low[i]..=block.high[i]).contains(&eye.center[i]);
        self.placed = self.from.shift != [0.0; 3] || outside(0) || outside(2);
        let away = self.aim.far_enough(&shot, [eye.wide, eye.high]);
        let comes = self.takes(eye, &shot, away);
        let at_gun = shot.rides.then(|| {
            let side = faces + shot.side();
            self.aim.stage.beside_the_gun([side.sin(), side.cos()])
        });
        // To where it rides from it turns calmly too.
        let turns = at_gun.map_or(0.0, |own| {
            let way = minus(own[0], own[1]);
            shorter(way[0].atan2(way[2]) - self.home[0] - self.from.yaw).abs()
        });
        let comes = comes.max(TURNS_TO * turns / BEYOND);
        let inside = if shot.inside { self.goes_inside(eye, &shot, away) } else { None };
        self.doing = Some(Doing {
            shot,
            away,
            comes,
            share: 0.0,
            stood: 0.0,
            drifts: 0.0,
            flies: false,
            inside,
            at_gun,
            way: None,
            ways: None,
            subject: None,
            subjects: None,
            tour: None,
        });
    }

    /// The seconds until it is from here where that Shot begins: a short way is no pause, and a
    /// long one round the model is calm.
    fn takes(&self, eye: &Eye, shot: &Shot, away: f64) -> f64 {
        if shot.rides || shot.inside || self.alone.is_some() {
            return shot.comes;
        }
        let around = self.aim.faces - self.home[0] + shot.begins.around;
        let there = self.adds_of(eye, shot, away, shot.begins, None);
        // Down to the street it turns as calmly as round the model.
        let turns = (around - self.from.yaw).hypot(there.pitch - self.from.pitch);
        if self.had != Adds::default() && !self.placed {
            return shot.comes.max(TURNS_TO * turns); // it has to lose its speed
        }
        let near = turns
            + (self.from.zoom - there.zoom).abs()
            + apart(self.from.shift, there.shift) / away;
        (TURNS_TO * turns).max(shot.comes * (near / NEAR).clamp(SHORT, 1.0))
    }

    /// Around the model, from where it is now to before its front; then those shots. When it
    /// goes inside then, it is less than once around, to the other end.
    fn goes_round(&mut self, eye: &Eye, shots: Vec<Shot>) {
        self.next.clear();
        self.begin(eye, ROUND);
        (self.touched, self.stops) = (eye.touched, self.aim.faces);
        let enters = shots[0].inside;
        if let (true, Some(room)) = (enters, &self.aim.stage.room) {
            self.stops += shorter(room.entry(self.aim.faces) - self.aim.faces);
        }
        self.next = shots;
        let goes = shorter(self.stops - self.home[0] - self.from.yaw);
        self.round = goes + TAU.copysign(if enters { -goes } else { goes });
    }

    /// The way from here through the model to where the next shot begins.
    fn goes_inside(&self, eye: &Eye, shot: &Shot, away: f64) -> Option<Inside> {
        let (stage, ends) = (&self.aim.stage, self.next.first().unwrap_or(&INTO));
        let begins = Rig { around: self.stops - self.aim.faces, ..shot.begins };
        let far = self.aim.far_enough(ends, [eye.wide, eye.high]);
        Some(Inside::new(
            stage.room.as_ref()?,
            self.aim.eye(&begins, away),
            self.aim.eye(&ends.begins, far),
            Some([stage.point(shot.begins.looks), stage.point(ends.begins.looks)]),
        ))
    }

    /// The seconds that it shows the model, from outside or from inside, before it goes on.
    fn takes_to_show(&self) -> f64 {
        let inside = self.doing.as_ref().and_then(|doing| doing.inside.as_ref());
        let takes = inside.map_or(CIRCLE * self.round.abs() / TAU, |inside| inside.seconds);
        takes - GOES_OVER
    }

    /// Go on to the next shot if it is time for that: a key or a click ends all that is only to
    /// look at the model.
    fn goes_over(&mut self, eye: &Eye, seconds: f64) {
        if self.next.is_empty() {
            return;
        }
        if eye.touched != self.touched {
            self.next.drain(..self.next.len() - 1);
        } else {
            if self.gone < self.takes_to_show() {
                return;
            }
        }
        let shot = self.next.remove(0);
        self.begin(eye, shot);
        self.gone = seconds; // no picture without movement in between
    }

    /// See `FilmCamera::step`; whether that was all.
    fn moves(&mut self, eye: &mut Eye, flight: Option<(&dyn Plays, f64)>, seconds: f64) -> bool {
        self.goes_over(eye, seconds);
        if let Some(adds) = self.step_inside(eye) {
            self.set(eye, adds);
            return false;
        }
        if !self.next.is_empty() {
            let adds = self.step_round(eye);
            self.set(eye, adds);
            return false;
        }
        if !self.goes_on(flight, seconds) {
            if self.doing.is_some() {
                self.go_home();
                self.gone = seconds;
            }
            let share = glide(self.gone / LEAVES.max(TURNS_HOME * self.from.yaw.abs()));
            let adds = self.leaving().toward(&Adds::default(), share);
            self.set(eye, adds);
            return share == 1.0;
        }
        if let Some(adds) = self.step_shot(eye, flight) {
            self.set(eye, adds);
        }
        false
    }

    /// One step in the shot itself.
    fn step_shot(&mut self, eye: &Eye, flight: Option<(&dyn Plays, f64)>) -> Option<Adds> {
        let doing = self.doing.as_mut()?;
        // A way that is found when the shot has begun already is not taken: the camera would leap
        // from where it goes round to where the way is by then.
        if let Some(way) = doing.ways.as_ref().and_then(|ways| ways.try_recv().ok())
            && doing.share == 0.0
        {
            doing.way = Some(way);
        }
        let point = doing.subjects.as_ref().and_then(|subjects| subjects.try_recv().ok());
        if point.is_some() && doing.share < SEEKS {
            doing.subject = point;
        }
        let doing = self.doing.as_ref()?;
        let (shot, share) = (&doing.shot, doing.glides());
        let adds = if let Some((ride, last)) = &doing.tour {
            let own = self.adds_at(eye, shot.sways, ride.at(self.lives));
            let yaw = last + shorter(own.yaw - last);
            let own = Adds { yaw, ..own };
            let found = self.leaving().toward(&own, soft(self.gone / doing.comes));
            if let Some((_, last)) = self.doing.as_mut().and_then(|own| own.tour.as_mut()) {
                *last = yaw;
            }
            return Some(found);
        } else if let Some(at_gun) = doing.at_gun {
            return Some(self.adds_riding(eye, doing, at_gun, flight));
        } else if let (Some((way, looks)), true) = (&doing.way, doing.share > 0.0) {
            self.adds_through(eye, doing, way, looks, share)
        } else {
            let heeds = doing.subject.map(|point| (point, heeds(doing.share)));
            let mut rig = shot.at(share);
            if shot.arc.is_none() {
                rig.around += doing.drifted();
            }
            self.adds_of(eye, shot, doing.away, rig, heeds)
        };
        Some(self.leaving().toward(&adds, soft(self.gone / doing.comes)))
    }

    /// One step on the way through the model.
    fn step_inside(&self, eye: &Eye) -> Option<Adds> {
        let doing = self.doing.as_ref()?;
        let inside = doing.inside.as_ref().filter(|inside| self.gone < inside.seconds)?;
        let [x, y, z, yaw, pitch, away] = inside.at(glide(self.gone / inside.seconds));
        // As many whole turns on as the viewer is.
        let first = self.home[0] + self.from.yaw;
        let yaw = yaw + TAU * ((first - inside.at(0.0)[3]) / TAU).round_ties_even();
        let adds = self.adds_from(eye, doing.shot.sways, [x, y, z], [yaw, pitch], away);
        Some(self.leaving().toward(&adds, soft(self.gone / doing.comes)))
    }

    /// One step around the model.
    fn step_round(&self, eye: &Eye) -> Adds {
        let Some(Doing { shot, away, .. }) = &self.doing else { return self.adds };
        let left = self.round * (1.0 - glide(self.gone / CIRCLE * TAU / self.round.abs()));
        let rig = Rig { around: self.stops - self.aim.faces - left, ..shot.begins };
        let adds = self.adds_of(eye, shot, *away, rig, None);
        // Only how high and how far away it is changes meanwhile: the turn itself is even.
        let mut leaving = self.leaving();
        leaving.yaw = adds.yaw + leaving.yaw - self.from.yaw;
        leaving.toward(&adds, soft(self.gone / shot.comes))
    }

    /// Move on in the shot by *seconds*, or with the *flight*; false when it is over.
    fn goes_on(&mut self, flight: Option<(&dyn Plays, f64)>, seconds: f64) -> bool {
        let Some(doing) = &mut self.doing else { return false };
        if doing.shot.inside {
            return false; // that was all
        }
        let over = if let Some((ride, _)) = &doing.tour {
            self.lives >= ride.ends()
        } else if let Some(alone) = &mut self.alone {
            *alone += seconds;
            // Round what is large one goes more slowly.
            let longer = (self.aim.stage.block.diagonal() / HOUSE).sqrt().clamp(1.0, LONGEST);
            doing.share = (*alone / doing.shot.seconds / longer).min(1.0);
            doing.share == 1.0
        } else if let Some((flight, flown)) = flight {
            // Of one in which nothing moves all is told: 0 of 0 seconds, and the camera was nowhere.
            let told = flight.told(flown);
            (doing.flies, doing.share) = (true, if told.is_nan() { 1.0 } else { told });
            doing.drifts += seconds * soft((doing.share - SETTLES) / (1.0 - SETTLES));
            flown >= flight.calm()
        } else {
            doing.flies // else it has not begun yet
        };
        if over {
            doing.stood += seconds;
            if doing.shot.arc.is_some() {
                // Damage already includes its rest in the action clock.
                doing.share = 1.0;
                return doing.stood < doing.shot.hold;
            }
            doing.drifts += if flight.is_some() { 0.0 } else { seconds };
        }
        // With a flight that lies still it has already stood there.
        let rests = if flight.is_some() { 0.0 } else { RESTS };
        !over || doing.stood < if doing.shot.sees_floor[1] { RESTS_IN } else { rests }
    }

    /// From where it is now it goes to something else, the shorter way round.
    fn sets_off(&mut self) {
        self.from = Adds { yaw: shorter(self.adds.yaw), ..self.adds };
        (self.gone, self.had) = (0.0, self.speed);
    }

    fn go_home(&mut self) {
        if self.doing.is_some() {
            self.sets_off();
            self.doing = None;
            self.next.clear();
        }
    }

    /// Where it would be now if it only lost the speed that it had when it set off.
    fn leaving(&self) -> Adds {
        let on = COASTS * (1.0 - (-self.gone / COASTS).exp());
        self.from.with(&self.had, |a, b| a + on * b)
    }

    /// Whether somebody else has moved the camera. A window of another size is no such thing:
    /// the viewer has only framed the model anew.
    fn taken(&mut self, eye: &Eye) -> bool {
        if eye.zoom != self.left[2] && eye.framed {
            (self.home[2], self.left[2]) = (eye.zoom, eye.zoom);
        }
        eye.held || [eye.yaw, eye.pitch, eye.zoom] != self.left
    }

    /// Somebody has taken the camera while it was inside: they go round the model again.
    fn back_to_middle(&mut self, eye: &mut Eye) {
        eye.center = minus(eye.center, self.adds.shift);
        self.adds.shift = [0.0; 3];
    }

    /// Let the viewer have the user's view and *adds*.
    fn set(&mut self, eye: &mut Eye, adds: Adds) {
        let [yaw, pitch, zoom] = self.home;
        (eye.yaw, eye.pitch, eye.zoom) =
            (yaw + adds.yaw, pitch + adds.pitch, zoom * adds.zoom.exp());
        let hand = SWAYS * adds.sways * eye.high;
        let moved: [f64; 2] = std::array::from_fn(|axis| {
            let beat = |[beat, much]: [f64; 2]| much * (TAU * beat * self.clock).sin();
            adds.pan[axis] + hand * BEATS[axis].map(beat).iter().sum::<f64>()
        });
        for (axis, pan) in eye.pan.iter_mut().enumerate() {
            *pan += moved[axis] - self.moved[axis]; // others move the picture too
        }
        eye.center = plus(eye.center, minus(adds.shift, self.adds.shift));
        (self.adds, self.moved, self.left) = (adds, moved, [eye.yaw, eye.pitch, eye.zoom]);
    }

    /// Beside the gun, and behind its first shell once the *flight* plays; it stays where that
    /// has left it. The gun is far away, and there is nothing between it and the model. So the
    /// camera goes backwards there and looks at the model, until the gun is before it.
    fn adds_riding(
        &self,
        eye: &Eye,
        doing: &Doing,
        at_gun: View,
        flight: Option<(&dyn Plays, f64)>,
    ) -> Adds {
        let ends = &doing.shot.ends;
        let [there, heart] = match flight {
            None if doing.flies => return self.adds,
            None => at_gun,
            Some((flight, flown)) => {
                let ends = Rig { around: ends.around + DRIFTS * flown.max(0.0), ..*ends };
                let last = [self.aim.eye(&ends, doing.away), self.aim.stage.point(ends.looks)];
                flight.ride(flown, last)
            }
        };
        let sways = doing.shot.sways;
        let last = self.adds_at(eye, sways, [there, heart]);
        let share = self.gone / doing.comes;
        if share >= 1.0 {
            return last;
        }
        let model = self.adds_at(eye, sways, [there, self.aim.stage.block.middle()]);
        let leaving = self.leaving();
        let progress = soft(share / BEYOND);
        let mut back = leaving.toward(&model, progress);
        if self.aim.stage.gun.is_some() && self.aim.stage.begins.is_none() {
            // A gun can stand many building lengths away. Ease the distance itself:
            // interpolating log zoom concentrates the travel just before the turn.
            let from = (-leaving.zoom).exp();
            let to = (-model.zoom).exp();
            back.zoom = -(from + (to - from) * progress).ln();
        }
        let turn = soft((share - TURNS_TO_GUN) / (1.0 - TURNS_TO_GUN));
        let (here, away) = self.stands(eye, &back);
        let seen = back.toward(&last, turn);
        let looks = [self.home[0] + seen.yaw, self.home[1] + seen.pitch];
        let away = away * (back.zoom - seen.zoom).exp();
        let adds = self.adds_from(eye, seen.sways, mix(here, there, turn), looks, away);
        Adds { pan: seen.pan, ..adds }
    }

    /// For the camera to be at the first point of *view* and to look at the second.
    fn adds_at(&self, eye: &Eye, sways: f64, [there, heart]: View) -> Adds {
        let way = minus(there, heart);
        let (away, faces) = (length(way), self.aim.faces);
        let yaw = faces + shorter(way[0].atan2(way[2]) - faces);
        self.adds_from(eye, sways, there, [yaw, (way[1] / away).asin()], away)
    }

    /// Where the camera is with such *adds*, and how far from what it goes round.
    fn stands(&self, eye: &Eye, adds: &Adds) -> (Way, f64) {
        let away = self.own_away(eye) / adds.zoom.exp();
        let near = axes(self.home[0] + adds.yaw, self.home[1] + adds.pitch)[2];
        let center = plus(minus(eye.center, self.adds.shift), adds.shift);
        (off(center, near, away), away)
    }

    /// After that *share* of the time of the way between the pieces.
    fn adds_through(
        &self,
        eye: &Eye,
        doing: &Doing,
        way: &Flown,
        looks: &[[f64; 2]],
        share: f64,
    ) -> Adds {
        let on = share * LOOKS as f64;
        let at = (on as usize).min(LOOKS - 1);
        let (a, b, part) = (looks[at], looks[at + 1], on - at as f64);
        let turned: [f64; 2] = std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * part);
        let into = soft(share / GETS_CLOSE);
        let out = soft((share - 1.0 + GETS_CLOSE) / GETS_CLOSE);
        let focus = |rig: &Rig| doing.away * (1.0 - rig.nearer);
        let (first, last) = (focus(&doing.shot.begins), focus(&doing.shot.ends));
        let close = CLOSE * doing.away;
        let away = first + (close - first) * into + (last - close) * out;
        // It drifts on around the middle of the model.
        let (middle, on) = (self.aim.stage.block.middle(), doing.drifted());
        let ([x, high, z], (sin, cos)) = (way.at(share), on.sin_cos());
        let (x, z) = (x - middle[0], z - middle[2]);
        let there = [middle[0] + x * cos + z * sin, high, middle[2] - x * sin + z * cos];
        self.adds_from(eye, doing.shot.sways, there, [turned[0] + on, turned[1]], away)
    }

    /// For the camera to be at *there*, and to go round a point so far *away*.
    fn adds_from(
        &self,
        eye: &Eye,
        sways: f64,
        there: Way,
        [yaw, pitch]: [f64; 2],
        away: f64,
    ) -> Adds {
        let center = off(there, axes(yaw, pitch)[2], -away);
        Adds {
            yaw: yaw - self.home[0],
            pitch: pitch - self.home[1],
            zoom: (self.own_away(eye) / away).ln(),
            pan: [self.moved[0] - eye.pan[0], -self.down],
            sways,
            shift: minus(center, minus(eye.center, self.adds.shift)),
        }
    }

    /// How far away the camera is with the user's own zoom.
    fn own_away(&self, eye: &Eye) -> f64 {
        eye.away * eye.zoom / self.home[2]
    }

    /// For the camera to be at the Rig *rig* of *shot*; *heeds*: something that is worth seeing,
    /// and how much it looks at that.
    fn adds_of(
        &self,
        eye: &Eye,
        shot: &Shot,
        away: f64,
        mut rig: Rig,
        heeds: Option<(Way, f64)>,
    ) -> Adds {
        let mut looks = self.aim.stage.point(rig.looks);
        if let Some((subject, heeds)) = heeds.filter(|&(_, heeds)| heeds > 0.0) {
            looks = off(looks, minus(subject, looks), HEEDED * heeds);
            rig.nearer = 1.0 - (1.0 - rig.nearer) * (1.0 - CLOSER * heeds);
            rig.beside *= 1.0 - heeds;
        }
        let away = away * (1.0 - rig.nearer);
        let (yaw, pitch) = (self.aim.faces + rig.around, self.aim.pitch(&rig, away));
        let seen = axes(yaw, pitch);
        if self.placed {
            let there = off(looks, seen[2], away);
            let mut adds = self.adds_from(eye, shot.sways, there, [yaw, pitch], away);
            adds.pan[0] -= rig.beside * eye.wide;
            return adds;
        }
        // The viewer measures how far away the camera is from its own center.
        let way = plus(minus(looks, eye.center), self.adds.shift);
        let [right, up, near] = along(way, seen);
        // Never behind that: before what is tiny or flat its own way is shorter than the one there.
        let far = (away + near).max(NEAREST);
        let pixel = 2.0 * far * picture_edge() / eye.high;
        // To the side the card of an open model moves the picture too, up and down the thud.
        let aside = eye.pan[0] - self.moved[0];
        Adds {
            yaw: yaw - self.home[0],
            pitch: pitch - self.home[1],
            zoom: (self.own_away(eye) / far).ln(),
            pan: [-right / pixel - rig.beside * eye.wide - aside, up / pixel - self.down],
            sways: shot.sways,
            shift: [0.0; 3],
        }
    }
}

/// 0 to 1: how much it looks at its subject after that *share* of a shot.
fn heeds(share: f64) -> f64 {
    let (seeks, leaves) = (share - SEEKS, share - LETS_GO);
    soft(seeks / (FINDS - SEEKS)) * (1.0 - soft(leaves / (1.0 - LETS_GO)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::Block;
    use crate::shots::EFFECTS;

    /// An effect that takes so many seconds.
    struct Lasts(f64);

    impl Plays for Lasts {
        fn told(&self, seconds: f64) -> f64 {
            (seconds / self.0).clamp(0.0, 1.0)
        }
        fn calm(&self) -> f64 {
            self.0
        }
        fn ride(&self, _: f64, last: View) -> View {
            last
        }
    }

    fn eye() -> Eye {
        Eye {
            yaw: 0.8,
            pitch: 0.4,
            zoom: 1.0,
            pan: [0.0; 2],
            center: [0.0, 1.0, 0.0],
            wide: 1920.0,
            high: 1080.0,
            away: 8.0,
            held: false,
            framed: true,
            touched: 0,
        }
    }

    fn box_stage() -> Stage {
        let block = Block { low: [-2.0, 0.0, -2.0], high: [2.0, 3.0, 2.0] };
        Stage {
            block,
            ground: 0.0,
            blocks: vec![block],
            room: None,
            whole: None,
            gun: None,
            begins: None,
        }
    }

    fn effect(name: &str) -> Shot {
        EFFECTS.iter().find(|entry| entry.0 == name).unwrap().1
    }

    #[test]
    fn the_volcano_enters_the_same_ride_on_first_play_and_replay_and_yields_to_input() {
        let mut stage = box_stage();
        stage.begins = Some([[3.0, 2.0, 8.0], [0.0, 1.0, 0.0]]);
        let run = |around| {
            let (mut camera, mut view) = (FilmCamera::default(), eye());
            let how = Playing { alone: false, front: Some(view.yaw), around };
            let shot = effect("Under an erupting volcano");
            camera.play(&mut view, shot, stage.clone(), how, 0.0);
            assert!(camera.films.as_ref().unwrap().next.is_empty());
            assert!(!camera.there());
            let mut path = Vec::new();
            for tick in 0..=60 {
                camera.step(&mut view, None, tick as f64 / 60.0);
                path.push((view.yaw, view.pitch, view.zoom, view.center));
            }
            view.held = true;
            assert!(!camera.step(&mut view, None, 1.1));
            path
        };
        assert_eq!(run(true), run(false));
        for name in ["Bombed from an airship", "Shelled from far away"] {
            let (mut camera, mut view) = (FilmCamera::default(), eye());
            let how = Playing { alone: false, front: Some(view.yaw), around: true };
            camera.play(&mut view, effect(name), stage.clone(), how, 0.0);
            assert!(!camera.films.as_ref().unwrap().next.is_empty());
        }
    }

    #[test]
    fn whirlwind_rises_then_holds_the_reveal_on_first_play_and_replay() {
        let shot = effect("Whirlwind");
        let room = shot.looks_in(false);
        assert_eq!(shot.at(0.0), room.at(0.0));
        assert_eq!(shot.at(1.0), room.at(1.0));
        assert!((room.at(0.5).low + 1.0).abs() < 1e-9);
        let action = Lasts(8.0);
        let run = |around, side| {
            let (mut camera, mut view) = (FilmCamera::default(), eye());
            let home = view;
            let how = Playing { alone: false, front: Some(home.yaw + side), around };
            camera.play(&mut view, shot, box_stage(), how, 0.0);
            let mut began = None;
            let mut poses = Vec::new();
            for frame in 0..960 {
                let now = f64::from(frame) / 60.0;
                if !camera.introducing() {
                    began.get_or_insert(frame);
                }
                let seconds = f64::from(frame - began.unwrap_or(frame)) / 60.0;
                camera.step(&mut view, Some((&action, seconds)), now);
                view.away = home.away / view.zoom;
                poses.push([view.yaw, view.pitch, view.zoom]);
            }
            let start = began.unwrap() as usize;
            assert!(start > 0 && start < 180);
            assert_eq!(poses[0], [home.yaw, home.pitch, home.zoom]);
            assert!((poses[1][0] - home.yaw).abs() < 0.001);
            let (low, high, end) = (poses[start], poses[start + 240], poses[start + 480]);
            assert!(low[0] < high[0] && high[0] < end[0]);
            assert!(low[1] < high[1] && high[1] > end[1] && low[2] < end[2]);
            assert_eq!(poses[start + 540], end);
            assert_eq!(poses.last(), poses.first());
            assert!(!camera.plays());
            poses
        };
        assert_eq!(run(true, 0.0), run(false, 0.0));
        assert_eq!(run(true, PI), run(false, PI));
    }

    #[test]
    fn damage_shots_settle_before_release_and_frame_the_fall_differently() {
        for name in ["Blown up", "Collapsing into a heap"] {
            let shot = effect(name);
            let (mut camera, mut view) = (FilmCamera::default(), eye());
            let home = view;
            let how = Playing { alone: false, front: Some(home.yaw + PI), around: true };
            camera.play(&mut view, shot, box_stage(), how, 0.0);
            assert_eq!(shot.sways, 0.0);
            assert!(camera.begins_in().unwrap() < 3.0);
            let mut poses = Vec::new();
            let action = Lasts(4.0);
            for frame in 0..720 {
                let now = f64::from(frame) / 60.0;
                let seconds = (now - 4.0).max(0.0);
                camera.step(&mut view, Some((&action, seconds)), now);
                view.away = home.away / view.zoom;
                poses.push([view.yaw, view.pitch, view.zoom]);
            }
            let (held, moving) = (poses[240], poses[360]);
            assert_eq!(held, poses[200]);
            if name == "Blown up" {
                assert_eq!(held[0], moving[0]);
                assert!(moving[2] < held[2]);
            } else {
                assert!(moving[0] > held[0] && moving[1] < held[1]);
            }
            assert_eq!(poses.last(), poses.first());
        }
    }

    #[test]
    fn a_directed_lead_can_be_interrupted_and_other_spins_still_orbit() {
        for name in ["Whirlwind", "Orbit, docking one by one", "Carried off by a whirlwind"] {
            let (mut camera, mut view) = (FilmCamera::default(), eye());
            assert!(!camera.introducing());
            let how = Playing { alone: false, front: None, around: true };
            camera.play(&mut view, effect(name), box_stage(), how, 0.0);
            assert_eq!(camera.films.as_ref().unwrap().next.is_empty(), name == "Whirlwind");
            assert!(camera.introducing());
            view.held = true;
            assert!(!camera.step(&mut view, None, 0.1));
            assert!(!camera.introducing());
        }
    }

    /// A ground of Anno 117 all of whose parts lie under it: the camera was nowhere at all.
    #[test]
    fn it_has_a_place_also_before_what_has_no_size() {
        let block = Block { low: [0.0; 3], high: [0.0; 3] };
        let (blocks, room, whole, gun, begins) = (vec![block], None, None, None, None);
        let stage = Stage { block, ground: 0.0, blocks, room, whole, gun, begins };
        for (name, shot) in EFFECTS.iter().filter(|own| !own.1.rides && !own.1.inside) {
            let own = Eye { center: [0.0; 3], away: NEAREST, ..eye() };
            let (mut camera, mut eye) = (FilmCamera::default(), own);
            let how = Playing { alone: false, front: Some(0.8), around: false };
            camera.play(&mut eye, *shot, stage.clone(), how, 0.0);
            // And a show in which nothing moves lasts for no time.
            let show = Lasts(0.0);
            for picture in 1..300 {
                let now = f64::from(picture) / 60.0;
                let flight = (picture > 100).then_some((&show as &dyn Plays, 0.0));
                camera.step(&mut eye, flight, now);
                let all = [eye.yaw, eye.pitch, eye.zoom, eye.pan[0], eye.pan[1]];
                assert!(all.iter().all(|own| own.is_finite()), "{name}: {eye:?}");
                assert!(eye.zoom > 0.0, "{name}: {eye:?}");
            }
        }
    }

    #[test]
    fn an_off_center_earthquake_does_not_feed_the_near_limit_back_into_zoom() {
        let block = Block { low: [-1.0, 0.0, -1.0], high: [1.0, 2.0, 1.0] };
        let (blocks, room, whole, gun, begins) = (vec![block], None, None, None, None);
        let stage = Stage { block, ground: 0.0, blocks, room, whole, gun, begins };
        let shot = EFFECTS.iter().find(|own| own.0 == "Shaken down by an earthquake").unwrap().1;
        let mut eye = Eye { yaw: 0.0, center: [0.0, 1.0, 8.0], away: 24.0, ..eye() };
        let home = eye;
        let mut camera = FilmCamera::default();
        camera.play(&mut eye, shot, stage, Playing::default(), 0.0);
        // As in Camera::distance, the viewer will not come any closer than this.
        let closest = 0.2;
        for frame in 1..=180 {
            camera.step(&mut eye, None, f64::from(frame) / 60.0);
            assert!(eye.zoom > 0.0 && eye.zoom <= home.away / closest, "{eye:?}");
            eye.away = (home.away / eye.zoom).max(closest);
        }
    }

    #[test]
    fn the_approach_ends_at_the_start_of_an_off_center_flythrough() {
        let shot = EFFECTS.iter().find(|own| own.0 == crate::pace::THROUGH).unwrap().1;
        for x in [-6.0, 6.0] {
            let block = Block { low: [x, 0.0, -1.0], high: [x + 2.0, 2.0, 1.0] };
            let (blocks, room, whole, gun, begins) = (vec![block], None, None, None, None);
            let stage = Stage { block, ground: 0.0, blocks, room, whole, gun, begins };
            let (mut camera, mut eye) = (FilmCamera::default(), eye());
            let how = Playing { front: Some(eye.yaw), ..Playing::default() };
            camera.play(&mut eye, shot, stage, how, 0.0);
            let films = camera.films.as_ref().unwrap();
            let doing = films.doing.as_ref().unwrap();
            let start = films.aim.eye(&doing.shot.begins, doing.away);
            let home = eye.away;
            for frame in 1..=(doing.comes * 60.0).ceil() as usize {
                camera.step(&mut eye, None, frame as f64 / 60.0);
                eye.away = home / eye.zoom;
            }
            let arrived = off(eye.center, axes(eye.yaw, eye.pitch)[2], eye.away);
            assert!(length(minus(arrived, start)) < 1e-9, "{arrived:?} instead of {start:?}");
        }
    }

    #[test]
    fn backing_out_to_a_large_gun_has_no_late_surge() {
        let block = Block { low: [-1.5, 0.0, -1.5], high: [1.5, 4.0, 1.5] };
        let size = block.diagonal();
        let gun = move |place, _| crate::aim::Gun {
            middle: place,
            muzzle: plus(place, [0.0, 1.0, 0.0]),
            size,
        };
        let stage = Stage {
            block,
            blocks: vec![block],
            ground: 0.0,
            room: None,
            whole: None,
            gun: Some(Arc::new(gun)),
            begins: None,
        };
        let shot = EFFECTS.iter().find(|own| own.0 == crate::pace::SHELLED).unwrap().1;
        let (mut camera, mut eye) = (FilmCamera::default(), eye());
        let how = Playing { alone: false, front: Some(eye.yaw), around: false };
        let side = eye.yaw + shot.side();
        let [destination, _] = stage.beside_the_gun([side.sin(), side.cos()]);
        camera.play(&mut eye, shot, stage, how, 0.0);
        let home = eye.away;
        let place = |eye: &Eye| off(eye.center, axes(eye.yaw, eye.pitch)[2], eye.away);
        let (mut before, mut largest) = (place(&eye), 0.0_f64);
        for frame in 1..=(shot.comes * 60.0) as usize {
            camera.step(&mut eye, None, frame as f64 / 60.0);
            eye.away = home / eye.zoom;
            let now = place(&eye);
            largest = largest.max(length(minus(now, before)) / size);
            before = now;
        }
        assert!(length(minus(before, destination)) < 1e-9);
        assert!(largest <= 0.25, "largest step {largest} object sizes");
    }

    /// Also when it only has to go down or up: then it hurried, for it had nothing to go round.
    #[test]
    fn it_turns_calmly_to_every_shot() {
        let block = Block { low: [-2.0, 0.0, -2.0], high: [2.0, 3.0, 2.0] };
        let (blocks, room, whole, gun, begins) = (vec![block], None, None, None, None);
        let stage = Stage { block, ground: 0.0, blocks, room, whole, gun, begins };
        let looks = |eye: &Eye| axes(eye.yaw, eye.pitch)[2];
        for (name, shot) in EFFECTS.iter().filter(|own| !own.1.rides && !own.1.inside) {
            for front in [0.8, 2.0, 3.9] {
                let (mut camera, mut eye) = (FilmCamera::default(), eye());
                let how = Playing { alone: false, front: Some(front), around: false };
                camera.play(&mut eye, *shot, stage.clone(), how, 0.0);
                let (mut before, mut fastest) = (looks(&eye), 0.0_f64);
                for picture in 1..900 {
                    camera.step(&mut eye, None, f64::from(picture) / 60.0);
                    let now = looks(&eye);
                    fastest = fastest.max(60.0 * length(minus(now, before)).to_degrees());
                    before = now;
                }
                assert!(fastest < 40.0, "{name}, front {front}: {fastest:.0} degrees a second");
            }
        }
    }

    #[test]
    fn it_flies_to_the_carts_of_a_chain_without_a_leap() {
        use crate::chain_ride::{Leg, Ride, Stop};
        let stop = |x: f64| Stop { middle: [x, 0.0], size: 6.0, side: 1.0 };
        let leg = Leg { marks: vec![(12.0, [3.0, 4.0]), (30.0, [18.0, 4.0]), (32.0, [18.0, 2.0])] };
        // From all sides: one of them has the first building right behind it.
        for side in 0..48 {
            let (mut camera, mut eye) = (FilmCamera::default(), eye());
            eye.yaw = f64::from(side) * TAU / 48.0;
            let home = eye.yaw;
            let block = Block { low: [-4.0; 3], high: [24.0, 5.0, 8.0] };
            let (blocks, room, whole, gun, begins) = (vec![block], None, None, None, None);
            let stage = Stage { block, ground: 0.0, blocks, room, whole, gun, begins };
            let shot = crate::shots::ALONE.iter().find(|own| own.1.tours).unwrap().1;
            camera.play(&mut eye, shot, stage, Playing { alone: true, ..Playing::default() }, 0.0);
            let ride = Ride::new(vec![stop(0.0), stop(20.0)], vec![leg.clone()], 5.0).unwrap();
            camera.tours(&eye, ride);
            let (mut now, mut last) = (0.0, None);
            loop {
                now += 1.0 / 60.0;
                camera.lives(5.0 + now);
                if !camera.step(&mut eye, None, now) {
                    break;
                }
                let turned = last.map_or(0.0, |last| shorter(eye.yaw - last).abs());
                assert!(turned < 0.06, "from side {side}: {turned:.2} radians at {now:.2} s");
                last = Some(eye.yaw);
                assert!(now < 60.0, "it never ends");
            }
            assert!(now > 30.0 && shorter(eye.yaw - home).abs() < 1e-9);
        }
    }

    /// Whoever films an effect gives the user's view back, also when that has ended before the
    /// camera was there, or was ended.
    #[test]
    fn it_comes_home_from_every_effect() {
        let block = Block { low: [-2.0, 0.0, -2.0], high: [2.0, 3.0, 2.0] };
        let (blocks, room, whole, gun, begins) = (vec![block], None, None, None, None);
        let stage = Stage { block, ground: 0.0, blocks, room, whole, gun, begins };
        for around in [false, true] {
            for (begins, long) in [(20.0, 6.0), (0.0, 3.0), (0.0, 0.1)] {
                let (mut camera, mut eye) = (FilmCamera::default(), eye());
                let (home, effect) = ([eye.yaw, eye.pitch, eye.zoom], Lasts(long));
                let how = Playing { alone: false, front: Some(1.0), around };
                camera.play(&mut eye, EFFECTS[0].1, stage.clone(), how, 0.0);
                let (mut now, mut is_over) = (0.0, false);
                while camera.plays() && now < 60.0 {
                    now += 1.0 / 60.0;
                    let flown = now - begins;
                    if flown >= long && !std::mem::replace(&mut is_over, true) {
                        camera.show_is_over();
                    }
                    let plays = (flown < long).then_some((&effect as &dyn Plays, flown));
                    camera.step(&mut eye, plays, now);
                }
                let told = format!("around: {around}, from {begins} s on for {long} s");
                assert!(!camera.plays(), "{told}: it does not come home");
                for (own, was) in [eye.yaw, eye.pitch, eye.zoom].into_iter().zip(home) {
                    assert!((own - was).abs() < 1e-9, "{told}: {own} is not {was}");
                }
            }
        }
    }
}
