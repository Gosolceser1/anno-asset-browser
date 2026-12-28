//! The exploded view of the model on show: the slider, its direction and the turntable
//! (app/exploded_tool.py, app/turntable.py).
use std::collections::{BTreeSet, HashMap};
use std::f64::consts::TAU;
use std::rc::Rc;

use anno_crowd::boxes::Ends;
use anno_crowd::cutting::room::around;
use anno_crowd::cutting::split::Split;
use anno_crowd::motion::Motion;
use anno_crowd::motion::alone::{Alone, Place};
use anno_crowd::motion::named::{Key, Opened as Named};
use anno_crowd::opening::landings::{Event, Landings};
use anno_crowd::opening::plan::Plan;
use anno_crowd::opening::spread::Direction;
use anno_crowd::turning::Turn;
use anno_effects::shape::{Block, Pose, Spin};

use crate::camera::Camera;
use crate::naming::room::Room;
use crate::naming::rows::numbers;
use crate::opened_frame::OpenedFrame;
use crate::opening_shot::OpeningShot;

const ROUND_SECONDS: f64 = 45.0; // of the turntable
const LONGEST_STEP: f64 = 0.1; // seconds: a slow picture does not make it jump

const ONE_PIECE: &str = "This model is one single piece: there is nothing to take apart.";
const HOW_TO: &str = "Click anything to see its files, double-click to open it alone. \
                      On the card, a click copies a line and shows a texture large.";
const HOW_BACK: &str = "Esc, or a double-click beside it, goes back.";
const NO_FLOORS: &str = "Only a building in the Layers direction has floors to take off.";

/// What the user does with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Opens {
    /// The view itself, on or off.
    View(bool),
    /// So far, 0 to 1.
    To(f64),
    /// All of it, the floors that were taken off too.
    Together,
    /// So many more of the top floors off, or back on.
    Floors(i32),
    Toward(Direction),
    Turntable(bool),
    /// A double click on that piece or small thing, None: beside the model. One part, floor,
    /// piece or thing alone, or back again.
    Alone(Option<usize>),
    /// A click on the name of that part or floor: the same.
    Named(Key),
    /// Exactly that alone; when it is already, back out again.
    Place(Place),
    /// Whether that is hidden from now on.
    Hides(Place, bool),
    /// Nothing is hidden any more.
    Unhides,
    /// One step back out of that.
    Back,
    /// So many floors or parts further, alone.
    Beside(isize),
}

/// What the bar shows of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Opened {
    pub amount: f64,
    pub direction: Direction,
    pub turns: bool,
}

/// What stays when the same object is built anew, for another animation.
#[derive(Clone, Copy, Debug)]
pub struct Kept {
    is_on: bool,
    same: Option<(Opened, OpenedFrame, bool)>,
    /// Whether something was alone, and how far all was open before that.
    alone: (bool, f64),
}

impl Kept {
    pub const NOTHING: Self = Self { is_on: false, same: None, alone: (false, 0.0) };
}

pub struct Opening {
    /// The camera's own move while the floors lift off.
    shot: OpeningShot,
    is_on: bool,
    pub now: Opened,
    /// Each direction as it was first asked for, and the way to the right in the picture then.
    plans: HashMap<Direction, Rc<Plan>>,
    right: [f64; 3],
    plan: Option<Rc<Plan>>,
    motion: Motion,
    landings: Landings,
    alone: Alone,
    /// The pieces and small things that the user has hidden, and how often that has changed.
    hidden: BTreeSet<usize>,
    pub hides: u32,
    /// How far all was open before one part was alone.
    before: f64,
    /// A hand has moved something since the last picture.
    is_pulled: bool,
    /// What floors have just done.
    pub events: Vec<Event>,
    /// The pieces with their small things, and the box around all.
    reaches: Vec<Ends>,
    home: Ends,
    frame: OpenedFrame,
    /// Whether the camera frames the whole model, and not a part of it.
    frames_whole: bool,
    /// What the card and the names take beside the model.
    room: Room,
    /// The second of the last picture, for the turntable.
    last: Option<f64>,
    pub poses: Vec<Pose>,
    pub small: Vec<(usize, Pose)>,
}

/// The piece that a small thing is on, or the piece itself.
fn piece_of(split: &Split, number: usize) -> usize {
    let thing = number.checked_sub(split.boxes.len()).and_then(|own| split.things.get(own));
    thing.map_or(number, |own| own.piece)
}

fn pose(way: [f64; 3], turn: Option<Turn>, faded: f64) -> Pose {
    let spin = turn.map(|own| Spin { axis: own.axis, pivot: own.pivot });
    Pose { way, angle: turn.map_or(0.0, |own| own.angle), faded, spin }
}

impl Opening {
    /// Floors for buildings, which both games keep in folders of that name; anything else opens
    /// outward. *path*: that of its file.
    pub fn new(split: &Split, camera: &Camera, path: &str) -> Self {
        let path = path.replace('\\', "/").to_lowercase();
        let is_other = path.contains("/graphics/") && !path.contains("/buildings/");
        let direction = if is_other { Direction::Outward } else { Direction::Layers };
        let reaches = split.reaches();
        Self {
            shot: OpeningShot::default(),
            is_on: false,
            now: Opened { direction, ..Opened::default() },
            plans: HashMap::new(),
            right: [1.0, 0.0, 0.0],
            plan: None,
            motion: Motion::closed(split),
            landings: Landings::default(),
            alone: Alone::default(),
            hidden: BTreeSet::new(),
            hides: 0,
            before: 0.0,
            is_pulled: false,
            events: Vec::new(),
            home: around(&reaches).unwrap_or_default(),
            reaches,
            frame: OpenedFrame::new(camera),
            frames_whole: true,
            room: Room::default(),
            last: None,
            poses: Vec::new(),
            small: Vec::new(),
        }
    }

    pub fn keeps(&self, is_same: bool) -> Kept {
        let same = is_same.then_some((self.now, self.frame, self.frames_whole));
        Kept { is_on: self.is_on, same, alone: (self.alone.now.is_some(), self.before) }
    }

    /// Be as before, or, with another object, open that one too.
    /// *alone*: what was open alone, as this one has it; None: it is not here.
    pub fn takes_back(
        &mut self,
        split: &Split,
        yaw: f64,
        kept: Kept,
        alone: impl FnOnce(&Plan) -> Option<Place>,
    ) {
        self.is_on = kept.is_on;
        if let Some((now, frame, frames_whole)) = kept.same {
            (self.frame, self.frames_whole) = (frame, frames_whole);
            self.now = now;
            if kept.is_on {
                self.goes_along(split, yaw);
                let (was_alone, before) = kept.alone;
                let plan = self.plan.as_ref().filter(|_| was_alone);
                let place = plan.and_then(|plan| Some((plan, alone(plan)?)));
                let is_alone = place.is_some();
                if let Some((plan, place)) = place {
                    self.alone.opens(&mut self.motion, split, plan, Some(place));
                    self.before = before;
                }
                // Without it all parts are there, as they were before that.
                self.opens_to(if was_alone && !is_alone { before } else { now.amount }, true);
            }
        } else if kept.is_on {
            self.does(split, yaw, Opens::View(true));
        }
    }

    /// An effect is broken off: from those *poses* it goes on, and from where the small things
    /// are that it has *thrown*.
    pub fn begins_at<'a>(
        &mut self,
        split: &Split,
        poses: &[Pose],
        thrown: impl Iterator<Item = &'a (usize, Pose)>,
    ) {
        let own = |pose: &Pose| {
            let spin = pose.spin.filter(|_| pose.angle != 0.0);
            let turn = spin.map(|own| Turn { axis: own.axis, angle: pose.angle, pivot: own.pivot });
            (pose.way, pose.faded, turn)
        };
        let mut all: Vec<_> = poses.iter().map(own).collect();
        all.resize(split.boxes.len() + split.things.len(), ([0.0; 3], 0.0, None));
        for (number, pose) in thrown {
            all[*number] = own(pose);
        }
        self.motion.begins_at(&all);
        self.places();
    }

    /// Whether all is closed and stays so.
    pub fn is_home(&self) -> bool {
        self.motion.is_home() && self.hidden.is_empty()
    }

    /// The camera was set to the closed model.
    pub fn framed(&mut self, camera: &mut Camera) {
        (self.frame, self.frames_whole) = (OpenedFrame::new(camera), true);
        if !self.is_home() {
            self.frames(camera);
        }
    }

    /// The camera went to a part of it.
    pub fn looks_elsewhere(&mut self) {
        self.frames_whole = false;
    }

    /// The plan for that direction, along which it goes on. The camera is turned by *yaw*: what
    /// goes to the right goes there in the picture.
    fn goes_along(&mut self, split: &Split, yaw: f64) {
        let right = [yaw.cos(), 0.0, -yaw.sin()];
        if right != self.right {
            self.right = right;
            self.plans.remove(&Direction::Plans);
            self.plans.remove(&Direction::Diagonal);
        }
        let direction = self.now.direction;
        let plan = self
            .plans
            .entry(direction)
            .or_insert_with(|| Rc::new(Plan::new(split, direction, right)))
            .clone();
        let was_alone = self.alone.now.is_some();
        self.motion.goes_along(split, &plan);
        self.alone.turns(&mut self.motion);
        self.landings = Landings::new(split, &plan, direction, &self.motion);
        self.plan = Some(plan);
        if was_alone {
            self.opens_to(self.before, false); // it shows all parts again
        }
    }

    fn opens_to(&mut self, amount: f64, at_once: bool) {
        self.now.amount = amount;
        let all = self.plan.as_ref().filter(|_| self.alone.now.is_none());
        let floors = all.and_then(|own| own.stories());
        self.motion.open_to(amount, floors, at_once);
    }

    /// How far it opens at first: the floors at once, but not all pieces.
    fn at_first(&self) -> f64 {
        match &self.plan {
            Some(plan) if self.now.direction != Direction::Layers && !plan.beside => {
                plan.parts_apart()
            }
            _ => 1.0,
        }
    }

    /// How far it is taken apart, 0 to 1, where 1 is as far as it opens at first.
    pub fn how_open(&self) -> f64 {
        (self.motion.amount() / self.at_first().max(1e-6)).min(1.0)
    }

    /// Do what the user wants. What there is to say about it.
    pub fn does(&mut self, split: &Split, yaw: f64, own: Opens) -> Option<String> {
        let closes = matches!(own, Opens::Turntable(_) | Opens::View(false) | Opens::Together);
        if split.boxes.len() < 2 && !closes {
            self.is_on |= own == Opens::View(true);
            self.now.amount = 0.0;
            return Some(ONE_PIECE.into());
        }
        if self.plan.is_none() && !matches!(own, Opens::Toward(_) | Opens::Turntable(_)) {
            self.goes_along(split, yaw);
        }
        match own {
            Opens::View(true) => {
                self.is_on = true;
                self.opens_to(self.at_first(), false);
                return Some(HOW_TO.into());
            }
            Opens::View(false) => {
                (self.is_on, self.now.turns) = (false, false);
                self.sets_hidden(BTreeSet::new());
                self.shows_only(split, None);
                self.motion.takes_off(0);
                self.opens_to(0.0, false);
            }
            Opens::To(amount) => self.opens_to(amount.clamp(0.0, 1.0), false),
            Opens::Together => {
                self.sets_hidden(BTreeSet::new());
                self.shows_only(split, None);
                self.motion.takes_off(0);
                self.opens_to(0.0, false);
            }
            Opens::Floors(more) => return Some(self.takes_off(more)),
            Opens::Toward(direction) => {
                if direction != self.now.direction || self.plan.is_none() {
                    self.now.direction = direction;
                    self.goes_along(split, yaw);
                }
            }
            Opens::Turntable(on) => (self.now.turns, self.last) = (on, None),
            Opens::Alone(piece) => return self.steps(split, piece),
            Opens::Named(key) => return self.steps_to(split, key),
            Opens::Place(own) if self.alone.now == Some(own) => return self.steps(split, None),
            Opens::Place(own) => {
                self.goes_to(split, Some(own));
                return Some(HOW_BACK.into());
            }
            Opens::Hides(own, true) => {
                let own = self.plan.iter().flat_map(|plan| numbers(plan, own));
                let hidden = self.hidden.iter().copied().chain(own).collect();
                self.sets_hidden(hidden);
            }
            Opens::Hides(own, false) => self.unhides(split, own),
            Opens::Unhides => self.sets_hidden(BTreeSet::new()),
            Opens::Back if self.alone.now.is_some() => return self.steps(split, None),
            Opens::Back => {}
            Opens::Beside(by) => return self.goes_beside(split, by),
        }
        None
    }

    fn sets_hidden(&mut self, hidden: BTreeSet<usize>) {
        if hidden != self.hidden {
            self.motion.hides(hidden.iter().map(|&own| own as u32).collect());
            self.hidden = hidden;
            self.hides += 1;
            self.is_pulled = true; // the pieces are placed anew
        }
    }

    /// Draw *place* again, with the piece that a small thing is on and the small things on a
    /// piece; a floor that was taken off comes back with those below it.
    fn unhides(&mut self, split: &Split, place: Place) {
        let Some(plan) = &self.plan else { return };
        let host = |own: usize| piece_of(split, own);
        let own: BTreeSet<usize> = numbers(plan, place).into_iter().collect();
        let hosts: BTreeSet<usize> = own.iter().map(|&own| host(own)).collect();
        let stays =
            |one: &usize| !own.contains(one) && !hosts.contains(one) && !own.contains(&host(*one));
        let hidden = self.hidden.iter().copied().filter(stays).collect();
        while self.motion.taken_off() > 0 && hosts.iter().any(|&own| self.motion.is_gone(own)) {
            self.motion.takes_off(self.motion.taken_off() - 1);
        }
        self.sets_hidden(hidden);
    }

    /// Whether all of *place* is hidden or taken off.
    pub fn is_hidden(&self, split: &Split, place: Place) -> bool {
        let is_gone = |own: usize| self.hidden.contains(&own) || self.motion.is_gone(own);
        let own = self.plan.as_ref().map(|plan| numbers(plan, place)).unwrap_or_default();
        !own.is_empty() && own.into_iter().all(|own| is_gone(own) || is_gone(piece_of(split, own)))
    }

    /// While the view is on: how the model is taken apart, and how many floors are off.
    pub fn listed(&self) -> Option<(&Rc<Plan>, usize)> {
        self.plan.as_ref().filter(|_| self.is_on).map(|own| (own, self.motion.taken_off()))
    }

    /// What is open alone.
    pub fn alone(&self) -> Option<Place> {
        self.alone.now
    }

    /// All that a hand on *number* holds, a piece or a small thing; none: it is not open.
    pub fn held(&self, split: &Split, number: usize) -> Vec<usize> {
        let plan = self.plan.as_ref().filter(|_| self.is_on);
        plan.map(|plan| self.motion.held_with(split, plan, &self.alone, number)).unwrap_or_default()
    }

    /// A hand moves *pieces* on by *way*.
    pub fn pulls(&mut self, pieces: &[usize], way: [f64; 3]) {
        self.motion.pull(pieces, way);
        self.is_pulled = true;
    }

    /// What was clicked, a piece or a small thing, comes towards the *eye* of the camera while it
    /// hangs in the air; *toward*: the way there without perspective.
    pub fn lifts(
        &mut self,
        split: &Split,
        number: Option<usize>,
        toward: [f64; 3],
        eye: Option<[f64; 3]>,
    ) {
        if self.plan.is_some() {
            self.motion.lift(split, number, toward, eye);
        }
    }

    /// The first of what was taken out of the model towards the camera.
    pub fn lifted(&self) -> Option<usize> {
        self.motion.lifted()
    }

    /// It lets them go at that *speed*.
    pub fn pushes(&mut self, pieces: &[usize], speed: [f64; 3]) {
        self.motion.push(pieces, speed);
    }

    /// The part and floor that a piece or small thing is on.
    pub fn key_of(&self, split: &Split, number: usize) -> Option<Key> {
        let plan = self.plan.as_ref().filter(|_| self.is_on)?;
        let (part, unit) = plan.place_of(split, number)?;
        let mut held = self.held(split, number);
        let mut whole = plan.pieces_of((part, None));
        held.sort_unstable();
        whole.sort_unstable();
        // The whole part until the parts open.
        let is_whole = held == whole || plan.group.units[part].len() == 1;
        Some((part, (!is_whole).then_some(unit)))
    }

    fn shows_only(&mut self, split: &Split, place: Option<Place>) {
        if let Some(plan) = &self.plan {
            self.alone.opens(&mut self.motion, split, plan, place);
        }
    }

    /// Open what a double click on that *number* means alone, or go back.
    fn steps(&mut self, split: &Split, number: Option<usize>) -> Option<String> {
        let plan = self.plan.as_ref().filter(|_| self.is_on)?;
        let next = self.alone.next(&self.motion, split, plan, number);
        if next == self.alone.now {
            return None;
        }
        self.goes_to(split, next);
        next.map(|_| HOW_BACK.into())
    }

    fn steps_to(&mut self, split: &Split, key: Key) -> Option<String> {
        let plan = self.plan.as_ref().filter(|_| self.is_on)?;
        let next = self.alone.next_to(plan, Some(key));
        self.goes_to(split, next);
        next.map(|_| HOW_BACK.into())
    }

    /// All that the names need, while the model is open and they are wanted; the plan too.
    pub fn named<'a>(&'a self, split: &'a Split) -> Option<(Named<'a>, &'a Rc<Plan>)> {
        let plan = self.plan.as_ref().filter(|_| self.is_on && self.motion.target() > 0.0)?;
        Some((Named { split, plan, motion: &self.motion, alone: &self.alone }, plan))
    }

    /// Leave so many pixels free on the left and right of the open model; whether that moves.
    pub fn makes_room(&mut self, wanted: [f64; 2], now: f64, camera: &mut Camera) -> bool {
        let is_open = self.motion.amount() > 0.0;
        let moves = self.motion.amount() != self.motion.target() || self.motion.is_turning();
        let room = is_open.then_some(wanted);
        let changed = self.room.step(room, moves, camera.size[0], now);
        if changed {
            self.frames(camera);
        }
        changed
    }

    fn goes_to(&mut self, split: &Split, next: Option<Place>) {
        if self.alone.now.is_none() {
            self.before = self.motion.target();
        }
        self.shows_only(split, next);
        self.opens_to(if next.is_some() { 1.0 } else { self.before }, false);
    }

    /// The picture says the name of it too.
    fn goes_beside(&mut self, split: &Split, by: isize) -> Option<String> {
        let plan = self.plan.as_ref().filter(|_| self.is_on)?;
        let (place, rank, many) = self.alone.beside(&self.motion, plan, by)?;
        self.goes_to(split, Some(place));
        Some(format!("{rank} of {many}"))
    }

    fn takes_off(&mut self, more: i32) -> String {
        let most = self.motion.most_off();
        if most == 0 || !self.plan.as_ref().is_some_and(|own| own.floors) {
            return NO_FLOORS.into();
        }
        let more = if self.alone.now.is_some() { 0 } else { more };
        let floors = self.motion.taken_off().saturating_add_signed(more as isize);
        let off = self.motion.takes_off(floors);
        let all = most + 1;
        format!(
            "{off} of {all} floors taken off. Ctrl+Page Down takes one off, Ctrl+Page Up puts it \
             back."
        )
    }

    /// Go on to the second *now*, and the camera with it; whether the picture is another one.
    /// What hangs in the air moves while the picture *plays*; the film camera *films* or not.
    pub fn step(
        &mut self,
        now: f64,
        (plays, films): (bool, bool),
        camera: &mut Camera,
    ) -> Result<bool, String> {
        let mut changed = false;
        if self.now.turns {
            let last = self.last.replace(now);
            if let Some(last) = last.filter(|_| !camera.eye().held) {
                camera.yaw += (now - last).min(LONGEST_STEP) / ROUND_SECONDS * TAU;
            }
            changed = true;
        }
        if self.plan.is_none() {
            return Ok(changed);
        }
        let told = self.motion.step(now, plays, false).ok_or("the pieces cannot be placed")?;
        if self.shot.step(self.motion.lifts(), films, now, camera) {
            changed = true;
        }
        if told.moves != 0 {
            self.frames(camera);
        }
        let is_pulled = std::mem::take(&mut self.is_pulled);
        if told.changed != 0 || is_pulled || self.poses.is_empty() {
            self.places();
            self.events.extend(self.landings.events(&self.motion, self.alone.now.is_some()));
        }
        Ok(changed || is_pulled || told.moves != 0 || told.changed != 0)
    }

    /// Small things that walk are in these *rooms* now; the camera goes along with one that is
    /// alone.
    pub fn follows(&mut self, split: &Split, rooms: HashMap<usize, Ends>, camera: &mut Camera) {
        if rooms == self.motion.rooms {
            return;
        }
        self.motion.rooms = rooms;
        let Some(plan) = self.plan.clone() else { return };
        if self.alone.now.is_some_and(|own| own.thing.is_some()) {
            self.alone.follows(&self.motion, split, &plan);
            self.frames(camera);
        }
    }

    /// Where all pieces are now.
    fn places(&mut self) {
        let motion = &self.motion;
        let own = motion.offsets.iter().zip(&motion.faded).zip(&motion.turns);
        self.poses.clear();
        self.poses.extend(own.map(|((&way, &faded), &turn)| pose(way, turn, faded)));
        self.small.clear();
        let hidden = &self.hidden;
        let faded = |number| if hidden.contains(&number) { 1.0 } else { 0.0 };
        let small = motion.small();
        self.small.extend(small.map(|(at, way, turn)| (at, pose(way, turn, faded(at)))));
        // One that goes along with its piece is only listed to be hidden.
        for &number in hidden.range(self.reaches.len()..) {
            if !self.small.iter().any(|own| own.0 == number) {
                self.small.push((number, pose([0.0; 3], None, 1.0)));
            }
        }
    }

    /// The box around the pieces as they are now; None: all are at home.
    pub fn room(&self) -> Option<Block> {
        if self.is_home() {
            return None;
        }
        let way = |piece: usize| self.poses.get(piece).map_or([0.0; 3], |own| own.way);
        let moved =
            self.reaches.iter().enumerate().map(|(piece, own)| -> Ends {
                std::array::from_fn(|at| own[at] + way(piece)[at % 3])
            });
        let all: Vec<Ends> = moved.collect();
        let [a, b, c, d, e, f] = around(&all)?;
        Some(Block { low: [a, b, c], high: [d, e, f] })
    }

    /// The middle and the radius of the model *closed* as its pieces are laid out, for the ground
    /// under them: what flies in or was moved by hand does not count (`laid_out` of
    /// app/exploded_tool.py).
    pub fn laid_out(&self, closed: &Block) -> ([f64; 3], f64) {
        let (middle, radius) = (closed.middle(), 0.5 * closed.diagonal());
        let ends = self.plan.as_ref().and_then(|plan| {
            let open = self.motion.arranged_boxes(plan, &self.reaches);
            let open = self.alone.framed(&self.motion, open);
            Some((around(&open)?, around(&self.reaches)?))
        });
        let Some((now, home)) = ends else { return (middle, radius) };
        let [low, high] = [0, 3].map(|end| [0, 1, 2].map(|at| now[end + at] - home[end + at]));
        let grown = (0..3).map(|at| 0.5 * (high[at] - low[at])).fold(f64::MIN, f64::max);
        (std::array::from_fn(|at| middle[at] + 0.5 * (low[at] + high[at])), radius + grown)
    }

    /// Where the pieces of the open model are laid out, for the film camera, None: it is closed.
    pub fn arranged(&self) -> Option<Vec<Block>> {
        let plan = self.plan.as_ref().filter(|_| self.motion.amount() > 0.0)?;
        let open = self.motion.arranged_boxes(plan, &self.reaches);
        let block = |&[a, b, c, d, e, f]: &Ends| Block { low: [a, b, c], high: [d, e, f] };
        Some(self.alone.framed(&self.motion, open).iter().map(block).collect())
    }

    fn frames(&mut self, camera: &mut Camera) {
        let (Some(plan), true) = (&self.plan, self.frames_whole) else { return };
        let open = self.motion.arranged_boxes(plan, &self.reaches);
        let open = self.alone.framed(&self.motion, open);
        let close = self.alone.close(&self.motion);
        let part = self.motion.amount() / self.at_first();
        let taken = self.room.pixels(camera.size[0]).map(|own| own * part.min(1.0));
        self.frame.frames(camera, (&self.reaches, &self.home), &open, (part, close), taken);
    }
}
