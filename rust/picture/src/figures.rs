//! People worked out ten times a second: the twin of app/pose_steps.py for its plain figures,
//! one skeleton that nothing carries and that carries nothing, with or without a timeline. That
//! file says what each rule is for; Python keeps all other figures.
use crate::clips::{Layer, Play, Record, Sequence, sequence_pose};
use crate::gates::{Gate, Kept};
use crate::joints::{Skeleton, Tracks};
use crate::matrix::{IDENTITY, Matrix, product};
use crate::motion::{Constants, Link, delta};
use crate::timeline::{Stand, Timeline, clock};
use crate::unit_scale::{Eye, Size};

const FLOATS: usize = 16; // a matrix in the card's tables
const HIDDEN: Matrix = [0.0; 16];
pub const MIRROR_X: Matrix =
    [-1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// *opacity* where it is worth noting (GlbModel._fade_actor).
fn half(opacity: f64) -> Option<f64> {
    (0.0 < opacity && opacity < 1.0).then_some(opacity)
}

/// pose_steps' own numbers, in this order.
#[derive(Clone, Copy)]
pub struct Limits {
    pub step: f64,
    pub long_step: f64,
    pub longest_step: f64,
    pub rests: f64,
    pub early: f64,
    pub turn: f64,
    pub way: f64,
    pub rush: f64,
    pub even: f64,
    pub jump: f64,
    pub waits: f64,
}

/// What a figure plays.
pub enum Plays {
    Nothing,
    Sequence(usize),
    Record(usize),
}

/// A clip on a skeleton: its first row in the card's tracks, None when it moves no joint there.
pub struct Bound {
    pub row: Option<f64>,
    pub duration: f64,
}

pub struct Figure {
    pub number: usize, // among all units, for its own moment within a step
    pub part: usize,
    pub first_place: usize,
    pub walker: Walker,
    pub plays: Plays,
    pub mode: f32,
    pub skeleton: usize,
    pub frame: Option<(Matrix, Matrix)>,
    pub size: Option<Size>,
    pub roots: Vec<Option<Matrix>>, // where each root stands as placed
    pub unused: Vec<[f64; 2]>,      // when his sequence does not use this thing, on the
    pub unused_clock: (f64, f64),   // clock of a record of this length and lead
    pub hung: Vec<Hung>,
    pub steady: bool, // else he is worked out for every picture (pose_steps.steady)
    pub state: State,
}

impl Figure {
    /// Whether he may follow the camera (Unit.sized).
    fn is_sized(&self) -> bool {
        self.size.is_some() || self.hung.iter().any(|thing| thing.walks)
    }

    fn is_gated(&self) -> bool {
        self.hung.iter().any(|thing| !thing.gates.is_empty())
    }
}

/// A thing on one of his bones, which the card carries along: only its fading is worked out.
pub struct Hung {
    pub place: usize,
    pub matrix: Matrix,
    pub walker: Walker,
    pub walks: bool,
    pub joint: usize,
    pub gates: Vec<Gate>,
    pub fades: bool, // whether its shaders can show it in part
}

impl Hung {
    /// How far its gates show it (CompositeRig._gates_open, _fade_slot).
    fn shown(&self, seconds: f64, days: &[f64], kept: &mut [Kept]) -> Option<f64> {
        let mut shown = 1.0;
        for (gate, own) in self.gates.iter().zip(kept) {
            let alpha = gate.alpha(seconds, days, own)?;
            if self.fades {
                shown *= alpha;
            } else if alpha <= 0.5 {
                return Some(0.0); // and the other gates stand still meanwhile
            }
        }
        Some(shown)
    }
}

/// Whose way somebody goes, and which night sends him home.
#[derive(Clone, Copy, Default)]
pub struct Walker {
    pub timeline: Option<usize>,
    pub night: Option<usize>,
}

/// A thing by itself that turns, swings or is driven about: worked out for every picture.
pub struct Thing {
    pub place: usize,
    pub walker: Walker,
    pub frame: Option<(Matrix, Matrix)>,
    pub size: Option<Size>,
    pub links: Vec<Link>,
    pub mirrored: bool,
    pub held: Option<f64>,
    pub lag: f64,
    pub once: bool, // was held just now, as State::once
}

#[derive(Default)]
pub struct State {
    due: f64,
    next: Option<Rows>,
    jumps: bool,
    each: bool, // worked out for every picture
    once: bool, // was held just now: is put where he stands once more
    long: f64,
    waits: f64,
    held: Option<f64>,
    lag: f64,
    kept: Vec<Kept>,  // by his gates, one after the other, and
    ahead: Vec<Kept>, // what they keep at the next step
}

#[derive(Clone, Default)]
struct Rows {
    stands: Vec<Option<Matrix>>,
    opacity: Option<f64>,
    hung: Vec<(bool, Option<f64>)>, // whether each thing on his bones shows, and how opaque
    layers: Vec<Layer>,             // here with the row in the tracks in place of the clip
    playing: bool,
}

/// The camera, how much of whom the night leaves, and when the camera moved last.
#[derive(Default)]
pub struct World {
    pub eye: Option<Eye>,
    pub out: Vec<f64>,
    pub days: Vec<f64>, // how far each kind of day gate shows its things
    pub moved: f64,
}

/// The tables of the card (pose_steps.PoseSteps._first and _second) and where each figure stands.
pub struct Tables<'a> {
    pub first: &'a mut [f32],
    pub second: &'a mut [f32],
    pub parts_at: usize,
    pub layers_at: usize,
    pub room: usize,
    pub epoch: f64,
    pub stands: &'a mut [f64],
    pub known: &'a mut [u8],
}

pub struct Figures {
    pub limits: Limits,
    pub units: usize,
    pub timelines: Vec<Timeline>,
    pub sequences: Vec<Sequence>,
    pub records: Vec<Record>,
    pub bound: Vec<Bound>,
    pub tracks: Tracks,
    pub skeletons: Vec<Skeleton>,
    pub world: World, // of the last picture
    pub figures: Vec<Figure>,
    pub things: Vec<Thing>,
    pub constants: Option<Constants>,
}

/// Why a picture could not be made.
pub enum Trouble {
    Room(usize), // somebody shows so many clips
    Broken,
}

struct Works<'a> {
    all: &'a Figures,
    world: &'a World,
}

impl Figures {
    /// All begin anew.
    pub fn start(&mut self, seconds: f64, tables: &mut Tables) -> Result<(), Trouble> {
        let (step, units, long) = (self.limits.step, self.units as f64, self.limits.long_step);
        self.each_state(|figure, state| {
            *state = State {
                due: seconds + step * (figure as f64 + 1.0) / units,
                each: state.held.is_none(),
                once: true,
                long: if state.long > 0.0 { state.long } else { long },
                held: state.held,
                lag: state.lag,
                kept: std::mem::take(&mut state.kept),
                ..State::default()
            };
        });
        self.things.iter_mut().for_each(|thing| thing.once = true);
        self.stand_all(seconds, tables)
    }

    fn each_state(&mut self, mut work: impl FnMut(usize, &mut State)) {
        for figure in &mut self.figures {
            work(figure.number, &mut figure.state);
        }
    }

    /// The next picture.
    pub fn go_on(&mut self, seconds: f64, tables: &mut Tables) -> Result<(), Trouble> {
        for at in 0..self.figures.len() {
            while self.figures[at].steady
                && self.figures[at].state.held.is_none()
                && self.figures[at].state.due <= seconds
            {
                self.step(at, seconds, tables)?;
            }
        }
        self.stand_all(seconds, tables)
    }

    fn step(&mut self, at: usize, seconds: f64, tables: &mut Tables) -> Result<(), Trouble> {
        let mut state = std::mem::take(&mut self.figures[at].state);
        let (works, figure) = (Works { all: self, world: &self.world }, &self.figures[at]);
        let limits = &self.limits;
        let share = 0.5 + 0.5 * (figure.number as f64 + 1.0) / self.units as f64;
        let made = (|| {
            let (begins, rows) = match state.next.take() {
                Some(rows) if !state.jumps => {
                    state.kept.clone_from(&state.ahead);
                    (state.due, rows)
                }
                _ => {
                    let now = own(&state, seconds);
                    (seconds, works.rows(figure, now, &mut state.kept)?)
                }
            };
            let late = seconds - begins > limits.step * 0.5;
            let soon = if late { seconds + limits.step * share } else { begins + limits.step };
            state.each = !works.look_ahead(figure, &mut state, &rows, begins, soon, share)?;
            Some((begins, rows))
        })();
        let written = match &made {
            None => Err(Trouble::Broken),
            Some(_) if state.each => Ok(()),
            Some((begins, rows)) => {
                let rate = 1.0 / (state.due - begins);
                tables.write(figure, rows, false, Some((begins - tables.epoch, rate))).and_then(
                    |()| tables.write(figure, state.next.as_ref().unwrap_or(rows), true, None),
                )
            }
        };
        self.figures[at].state = state;
        written
    }

    fn stand_all(&mut self, seconds: f64, tables: &mut Tables) -> Result<(), Trouble> {
        for at in 0..self.figures.len() {
            let state = &mut self.figures[at].state;
            if !(state.each || state.once) {
                continue;
            }
            let mut kept = std::mem::take(&mut state.kept);
            let (works, figure) = (Works { all: self, world: &self.world }, &self.figures[at]);
            let rows = works.rows(figure, own(&figure.state, seconds), &mut kept);
            self.figures[at].state.kept = kept;
            let rows = rows.ok_or(Trouble::Broken)?;
            tables.write(&self.figures[at], &rows, false, Some((0.0, 0.0)))?;
        }
        let works = Works { all: self, world: &self.world };
        for thing in self.things.iter().filter(|thing| thing.held.is_none() || thing.once) {
            let (matrix, opacity) = works.thing(thing, seconds).ok_or(Trouble::Broken)?;
            tables.place(false, thing.place, matrix, opacity, Some((0.0, 0.0)))?;
        }
        self.each_state(|_, state| state.once = false);
        self.things.iter_mut().for_each(|thing| thing.once = false);
        Ok(())
    }

    /// The camera moves again, or (*everybody*) some go home: long steps end soon, one after the
    /// other (PoseSteps._shorten).
    pub fn shorten(&mut self, seconds: f64, everybody: bool) {
        let (limits, units) = (self.limits, self.units.max(1) as f64);
        let apart = (limits.long_step - limits.step) / units;
        for figure in &mut self.figures {
            let concerned = figure.steady && (figure.is_sized() || everybody);
            let state = &mut figure.state;
            if concerned && state.held.is_none() && state.due > seconds + limits.long_step {
                state.due = seconds + limits.step + apart * (figure.number as f64 + 1.0);
                state.jumps = true;
            }
        }
    }

    /// Figure *at* stands still from *held* on, or goes on *lag* seconds behind the others; the
    /// things are counted on behind the last figure. *now*: the moment of the last picture; None
    /// when the next one begins anew.
    pub fn hold(&mut self, at: usize, held: Option<f64>, lag: f64, now: Option<f64>) -> Option<()> {
        if let Some(thing) = at.checked_sub(self.figures.len()) {
            let thing = self.things.get_mut(thing)?;
            (thing.held, thing.lag, thing.once) = (held, lag, held.is_some());
            return Some(());
        }
        let state = &mut self.figures.get_mut(at)?.state;
        (state.held, state.lag) = (held, lag);
        if let Some(now) = now {
            (state.each, state.once) = (held.is_none(), held.is_some());
            if held.is_none() {
                (state.due, state.next, state.waits, state.jumps) = (now, None, 0.0, false);
            }
        }
        Some(())
    }
}

impl Figures {
    /// The matrix that figure *at* gives its *joint* at any moment, seen as in the last picture.
    pub fn joint(&self, at: usize, joint: usize, seconds: f64) -> Option<Matrix> {
        self.joint_in(&self.rows_of(at, seconds)?, at, joint)
    }

    fn rows_of(&self, at: usize, seconds: f64) -> Option<Rows> {
        let (figure, works) = (self.figures.get(at)?, Works { all: self, world: &self.world });
        let mut kept = figure.state.kept.clone();
        works.rows(figure, own(&figure.state, seconds), &mut kept)
    }

    /// The same with the *rows* of the figure.
    fn joint_in(&self, rows: &Rows, at: usize, joint: usize) -> Option<Matrix> {
        let figure = self.figures.get(at)?;
        let skeleton = self.skeletons.get(figure.skeleton)?;
        let stand = rows.stands.get(*skeleton.roots.get(joint)?)?;
        if *stand == Some(HIDDEN) {
            return Some(HIDDEN);
        }
        let posed = skeleton.joint(joint, &self.tracks, &rows.layers, figure.mode == 0.0)?;
        Some(stand.map_or(posed, |place| product(&place, &posed)))
    }

    /// The matrix of the thing at *place*, which hangs on figure *at* or, behind the last one,
    /// stands by itself.
    pub fn loose(&self, at: usize, place: usize, seconds: f64) -> Option<Matrix> {
        if at < self.figures.len() {
            return self.loose_in(&self.rows_of(at, seconds)?, at, place);
        }
        let works = Works { all: self, world: &self.world };
        Some(works.thing(self.things.get(at - self.figures.len())?, seconds)?.0)
    }

    fn loose_in(&self, rows: &Rows, at: usize, place: usize) -> Option<Matrix> {
        let figure = self.figures.get(at)?;
        let number = figure.hung.iter().position(|thing| thing.place == place)?;
        if !rows.hung[number].0 {
            return Some(HIDDEN);
        }
        let thing = &figure.hung[number];
        Some(product(&self.joint_in(rows, at, thing.joint)?, &thing.matrix))
    }

    /// Many of both at once. *asked*: the figure, its joint or the place of a thing, and whether
    /// it is a thing (not 0). What a figure does is worked out once for all that follow each other.
    pub fn bones(&self, asked: &[[u32; 3]], seconds: f64, found: &mut [Matrix]) -> Option<()> {
        let mut last: Option<(usize, Rows)> = None;
        for (&[at, number, thing], matrix) in asked.iter().zip(found) {
            let (at, number) = (at as usize, number as usize);
            if at >= self.figures.len() {
                *matrix = self.loose(at, number, seconds)?;
                continue;
            }
            if last.as_ref().is_none_or(|(before, _)| *before != at) {
                last = Some((at, self.rows_of(at, seconds)?));
            }
            let rows = &last.as_ref()?.1;
            *matrix = if thing != 0 {
                self.loose_in(rows, at, number)?
            } else {
                self.joint_in(rows, at, number)?
            };
        }
        Some(())
    }
}

fn own(state: &State, seconds: f64) -> f64 {
    state.held.unwrap_or(seconds) - state.lag
}

impl Works<'_> {
    fn rows(&self, figure: &Figure, seconds: f64, kept: &mut Vec<Kept>) -> Option<Rows> {
        let (opacity, mut stand) = self.whereabouts(figure.walker, seconds)?;
        if self.is_unused(figure, seconds) {
            stand = Stand::Hidden;
        }
        let framed = self.moved(stand, &figure.frame, &figure.size);
        let mut hung = Vec::with_capacity(figure.hung.len());
        kept.resize(figure.hung.iter().map(|thing| thing.gates.len()).sum(), Kept::default());
        let mut left = &mut kept[..];
        for thing in &figure.hung {
            let (own, others) = left.split_at_mut(thing.gates.len());
            left = others;
            let shown = thing.shown(seconds, &self.world.days, own)?;
            let opacity = half(self.whereabouts(thing.walker, seconds)?.0);
            let both = match (half(shown), opacity) {
                (Some(gate), Some(own)) => Some(gate * own),
                (gate, own) => gate.or(own),
            };
            hung.push((shown > 0.0, both));
        }
        let hidden = stand == Stand::Hidden;
        let stands: Vec<_> = figure
            .roots
            .iter()
            .map(|root| match (&framed, root) {
                (None, _) => *root,
                (Some(_), _) if hidden => Some(HIDDEN),
                (Some(moved), None) => Some(*moved),
                (Some(moved), Some(base)) => Some(product(moved, base)),
            })
            .collect();
        let mut made = Rows { stands, opacity: half(opacity), hung, ..Rows::default() };
        if !made.stands.iter().all(|stand| stand.is_some_and(|matrix| matrix == HIDDEN)) {
            self.play(figure, seconds, &mut made)?;
        }
        Some(made)
    }

    fn whereabouts(&self, walker: Walker, seconds: f64) -> Option<(f64, Stand)> {
        let out = match walker.night {
            Some(night) => *self.world.out.get(night)?,
            None => 1.0,
        };
        if out <= 0.0 {
            return Some((0.0, Stand::Hidden));
        }
        let (opacity, stand) = match walker.timeline {
            Some(number) => self.all.timelines.get(number)?.moment(seconds),
            None => (1.0, Stand::Placed),
        };
        Some((opacity * out, stand))
    }

    /// How far he has moved from where he was placed, and is sized for the camera.
    fn moved(
        &self,
        stand: Stand,
        frame: &Option<(Matrix, Matrix)>,
        size: &Option<Size>,
    ) -> Option<Matrix> {
        let moved = match (stand, frame) {
            (Stand::Hidden, _) => return Some(HIDDEN),
            (Stand::Placed, _) => None,
            (Stand::Moved(delta), Some((there, back))) => {
                Some(product(&product(there, &delta), back))
            }
            (Stand::Moved(delta), None) => Some(delta),
        };
        match (size, &self.world.eye) {
            (Some(size), Some(eye)) => size.sized(eye, moved),
            _ => moved,
        }
    }

    /// Where a thing by itself is and how opaque (CompositeRig._own_delta, below its walker).
    fn thing(&self, thing: &Thing, seconds: f64) -> Option<(Matrix, Option<f64>)> {
        let seconds = thing.held.unwrap_or(seconds) - thing.lag;
        let (opacity, stand) = self.whereabouts(thing.walker, seconds)?;
        let mut own = IDENTITY;
        if !thing.links.is_empty() {
            own = delta(&thing.links, seconds, self.all.constants.as_ref()?);
        }
        if thing.mirrored {
            own = product(&MIRROR_X, &product(&own, &MIRROR_X));
        }
        let host = self.moved(stand, &thing.frame, &thing.size);
        Some((host.map_or(own, |host| product(&host, &own)), half(opacity)))
    }

    fn is_unused(&self, figure: &Figure, seconds: f64) -> bool {
        let (length, lead) = figure.unused_clock;
        let at = if length > 0.0 { clock(seconds.max(0.0), length, lead) } else { seconds };
        figure.unused.iter().any(|&[start, end]| start <= at && at < end)
    }

    /// PoseTables.shown_layers.
    fn play(&self, figure: &Figure, seconds: f64, made: &mut Rows) -> Option<()> {
        let layers = &mut made.layers;
        match figure.plays {
            Plays::Nothing => return Some(()),
            Plays::Sequence(number) => {
                let (clip, at) = sequence_pose(&self.all.sequences, number, seconds)?;
                layers.push((clip as f64, at, 1.0));
            }
            Plays::Record(number) => {
                let (record, mut recent) = (self.all.records.get(number)?, Vec::<Play>::new());
                record.layers(&self.all.sequences, seconds.max(0.0), &mut recent, layers)?;
            }
        }
        let others = crate::clips::added(layers[1..].iter().map(|layer| layer.2));
        layers[0].2 = 1.0 - others;
        let mut known = Vec::with_capacity(layers.len());
        for (place, &(clip, at, share)) in layers.iter().enumerate() {
            let bound = self.all.bound.get(clip as usize)?;
            match bound.row {
                Some(row) if place == 0 => known.push((row, at, share)),
                Some(row) => known.push((row, at.min(bound.duration).max(0.0), share)),
                None if place == 0 => break,
                None => {}
            }
        }
        made.playing = !known.is_empty();
        made.layers = known;
        Some(())
    }

    fn look_ahead(
        &self,
        figure: &Figure,
        state: &mut State,
        rows: &Rows,
        begins: f64,
        soon: f64,
        share: f64,
    ) -> Option<bool> {
        let limits = &self.all.limits;
        state.jumps = false;
        let mut lines: Vec<usize> = figure.walker.timeline.into_iter().collect();
        lines.extend(figure.hung.iter().filter_map(|thing| thing.walker.timeline));
        lines.dedup();
        let mut until =
            if lines.is_empty() && begins < state.waits { begins } else { f64::INFINITY };
        for &line in &lines {
            let line = self.all.timelines.get(line)?;
            until = until.min(line.straight_until(own(state, begins)) + state.lag);
        }
        if figure.is_gated() {
            until = begins;
        }
        let moves = figure.is_sized() && begins - self.world.moved < limits.rests;
        let long = if moves { limits.long_step } else { state.long };
        let longer = (until - limits.early).min(soon + (long - limits.step) * share);
        let ends = if longer > soon { &[longer, soon][..] } else { &[soon][..] };
        for &end in ends {
            state.due = end;
            state.ahead.clone_from(&state.kept);
            let then = own(state, end);
            let next = state.next.insert(self.rows(figure, then, &mut state.ahead)?);
            let alone = lines.is_empty() && end > soon;
            if self.straight(rows, next, end - begins)
                && (!alone || self.evenly(rows, next, end - begins))
            {
                if end > soon {
                    state.long = (2.0 * long).min(limits.longest_step);
                }
                return Some(true);
            }
            state.long = limits.long_step;
            if alone {
                state.waits = begins + limits.waits;
            }
        }
        if figure.is_gated() {
            return Some(false);
        }
        self.up_to_the_jump(figure, state, rows, begins, until)
    }

    fn up_to_the_jump(
        &self,
        figure: &Figure,
        state: &mut State,
        rows: &Rows,
        begins: f64,
        until: f64,
    ) -> Option<bool> {
        let jump = self.all.limits.jump;
        let next = state.next.as_ref()?;
        let begun = rows
            .layers
            .iter()
            .zip(&next.layers)
            .filter(|(own, then)| own.0 == then.0 && then.1 < own.1)
            .map(|(_, then)| state.due - then.1);
        let told = (until < state.due).then_some(until);
        let at =
            begun.chain(told).filter(|&at| at > begins + 4.0 * jump).fold(f64::INFINITY, f64::min);
        if at == f64::INFINITY {
            return Some(false);
        }
        let before = self.rows(figure, own(state, at - jump), &mut Vec::new())?;
        if !self.straight(rows, &before, at - begins) {
            return Some(false);
        }
        (state.due, state.next, state.jumps) = (at + jump, Some(before), true);
        Some(true)
    }

    fn straight(&self, rows: &Rows, next: &Rows, seconds: f64) -> bool {
        let limits = &self.all.limits;
        let places = rows.stands.iter().zip(&next.stands).all(|(a, b)| {
            let (a, b) = (a.unwrap_or(IDENTITY), b.unwrap_or(IDENTITY));
            let within = |at: &[usize], most: f64| at.iter().all(|&k| (a[k] - b[k]).abs() <= most);
            let there = |m: &Matrix| m[..3].iter().any(|&value| value != 0.0);
            (a == b && rows.opacity == next.opacity)
                || (there(&a)
                    && there(&b)
                    && within(&[0, 1, 2, 4, 5, 6, 8, 9, 10], limits.turn)
                    && within(&[12, 13, 14], limits.way))
        });
        places
            && rows.hung.iter().zip(&next.hung).all(|(own, then)| own == then || (own.0 && then.0))
            && rows.playing == next.playing
            && rows.layers.len() == next.layers.len()
            && rows.layers.iter().zip(&next.layers).all(|(own, then)| {
                own.0 == then.0 && (0.0..=limits.rush * seconds).contains(&(then.1 - own.1))
            })
    }

    fn evenly(&self, rows: &Rows, next: &Rows, seconds: f64) -> bool {
        rows.layers.len() <= 1
            && rows
                .layers
                .iter()
                .zip(&next.layers)
                .all(|(own, then)| (then.1 - own.1 - seconds).abs() <= self.all.limits.even)
    }
}

impl Tables<'_> {
    /// Put *rows* into the first table or (*following*) the one of the step after it. *time*: when
    /// the step began and how fast it goes.
    fn write(
        &mut self,
        figure: &Figure,
        rows: &Rows,
        following: bool,
        time: Option<(f64, f64)>,
    ) -> Result<(), Trouble> {
        if rows.layers.len() > self.room {
            return Err(Trouble::Room(rows.layers.len()));
        }
        let first = self.layers_at + figure.part * self.room * 4;
        let at = self.parts_at + figure.part * 4;
        let places = figure.first_place * FLOATS..(figure.first_place + rows.stands.len()) * FLOATS;
        let table = if following { &mut *self.second } else { &mut *self.first };
        if table.len() < first + rows.layers.len() * 4
            || self.parts_at < places.end
            || self.stands.len() < places.end
            || self.known.len() * FLOATS < places.end
        {
            return Err(Trouble::Broken);
        }
        for (number, stand) in rows.stands.iter().enumerate() {
            let place = figure.first_place + number;
            self.place(following, place, stand.unwrap_or(IDENTITY), rows.opacity, time)?;
            self.known[place] = stand.is_some() as u8;
            self.stands[place * FLOATS..(place + 1) * FLOATS]
                .copy_from_slice(&stand.unwrap_or(IDENTITY));
        }
        for (thing, &(shown, opacity)) in figure.hung.iter().zip(&rows.hung) {
            let matrix = if shown { thing.matrix } else { HIDDEN };
            self.place(following, thing.place, matrix, opacity, time)?;
        }
        let table = if following { &mut *self.second } else { &mut *self.first };
        let mode = if rows.playing { figure.mode } else { 2.0 }; // pose_tables.REST
        table[at..at + 4].copy_from_slice(&[
            (first / 4) as f32,
            rows.layers.len() as f32,
            mode,
            0.0,
        ]);
        for (row, layer) in table[first..].chunks_exact_mut(4).zip(&rows.layers) {
            row.copy_from_slice(&[layer.0 as f32, layer.1 as f32, layer.2 as f32, 0.0]);
        }
        Ok(())
    }

    /// Put one *matrix* there, with what its opacity lacks to 1 in the bottom row.
    fn place(
        &mut self,
        following: bool,
        place: usize,
        mut matrix: Matrix,
        opacity: Option<f64>,
        time: Option<(f64, f64)>,
    ) -> Result<(), Trouble> {
        let table = if following { &mut *self.second } else { &mut *self.first };
        let begin = place * FLOATS;
        if begin + FLOATS > self.parts_at.min(table.len()) {
            return Err(Trouble::Broken);
        }
        if let Some(opacity) = opacity {
            matrix[3] = 1.0 - opacity;
        }
        let row = &mut table[begin..begin + FLOATS];
        row.iter_mut().zip(matrix).for_each(|(to, value)| *to = value as f32);
        if let Some((began, rate)) = time {
            (row[7], row[11]) = (began as f32, rate as f32);
        }
        Ok(())
    }
}
