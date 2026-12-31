//! Where the pieces of an exploded view are, moment by moment (`step` and `_place` of
//! app/exploded_motion.py). The state stays here from picture to picture; Python takes it back
//! only to do what the user asks for.
pub mod alone;
mod hand;
pub mod named;
mod opened;
mod picked;

use std::collections::HashMap;

use crate::boxes::Ends;
use crate::breaking::{Apart, Told as BreaksTold};
use crate::cutting::split::Split;
use crate::floors::{Rise, lifted, share_at};
use crate::flying::{CrewTold, Flying, Scene, Told as FlightTold, Walker};
use crate::lists::{List, Way};
use crate::turning::{Lift, Point, Push, Spin, Turn, adrift, ease, lean};

const PARTS_APART: f64 = 0.5;
const HEAD_START: f64 = 0.6;
const QUICKNESS: f64 = 9.0;
const LONGEST_STEP: f64 = 0.05;
const SETTLED: f64 = 0.0005;
const MIN_STEP: f64 = 0.004;
const LEANS: f64 = 0.001;
const TURN_SECONDS: f64 = 0.5;
const FADED: f64 = 0.85;
const STILL: Point = [0.0; 3];

/// Of a floor that is taken off (app/peeled_floors.py): seconds until it is, and how far up.
const PEEL_SECONDS: f64 = 0.5;
const PEEL_RISES: f64 = 0.2;

/// Of each number its way, None for what has none of its own.
pub type Ways = Vec<Option<Point>>;
pub type Turns = Vec<Option<Turn>>;

/// The turn of one number.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Turned {
    pub turn: Turn,
    pub number: u32,
}

/// One direction's way for every piece (exploded_motion.Plan).
#[repr(C)]
pub struct PlanTold {
    apart: List<Point>,
    room: List<Point>,
    inside: List<Point>,
    part_waits: List<f64>,
    piece_waits: List<f64>,
    /// What bursts off the floors: the way of pieces, and how all of it turns.
    fronts: List<Way>,
    spins: List<Spin>,
    /// Of each floor the piece that stays, when something flies off it.
    clouds: List<u32>,
    parts_move: u32,
    pieces_move: u32,
    /// Whether something bursts off the floors, a small thing too.
    bursts: u32,
}

#[derive(Default)]
struct Plan {
    apart: Vec<Point>,
    room: Vec<Point>,
    inside: Vec<Point>,
    part_waits: Vec<f64>,
    piece_waits: Vec<f64>,
    fronts: Vec<Way>,
    spins: Vec<Spin>,
    clouds: Vec<u32>,
    parts_move: bool,
    pieces_move: bool,
    bursts: bool,
}

/// Whether anything is elsewhere now, whether only what hangs in the air is, and whether the
/// chunks are.
#[derive(Default)]
struct Placed {
    changed: bool,
    drifted: bool,
    broke: bool,
}

/// The numbers of the state that are no lists. A time that is not known is no number.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Clock {
    pub shown: f64,
    pub target: f64,
    pub speed: f64,
    /// 0 to 1, from the last arrangement to this one.
    pub turn: f64,
    pub hand_share: f64,
    pub adrift: f64,
    pub last: f64,
    pub air_at: f64,
    pub peeled_shown: f64,
    pub peeled: f64,
    /// The seconds that an effect has played.
    pub flown: f64,
}

#[repr(C)]
pub struct LiftTold {
    toward: Point,
    front: [f64; 4],
    share: f64,
    out: u32,
    /// So many of the numbers in the list after those of the lifts before.
    count: u32,
}

#[repr(C)]
pub struct PushTold {
    speed: Point,
    glides: f64,
    least: f64,
    count: u32,
}

/// All that Python hands over: the state, and what the user chose.
#[repr(C)]
pub struct StateTold {
    clock: Clock,
    rise: List<Rise>,
    /// What it has now, and what it had at the last arrangement.
    offsets: List<Point>,
    faded: List<f64>,
    things: List<Way>,
    turns: List<Turned>,
    rooted: List<Point>,
    rooted_things: List<Way>,
    left: List<Point>,
    left_faded: List<f64>,
    left_things: List<Way>,
    tipped: List<Turned>,
    hand: List<Way>,
    lifts: List<LiftTold>,
    lift_numbers: List<u32>,
    pushes: List<PushTold>,
    push_numbers: List<u32>,
    /// How many floors are over that of a piece that can be taken off.
    levels: List<Way>,
    hidden: List<u32>,
    /// What is open alone: the ways of pieces and their waits; the ways of its small things.
    alone: List<Way>,
    off: List<Way>,
    /// The small things that come off the walls, as far as their part is shown, with the wait
    /// of their floor.
    front_things: List<Way>,
    /// Whether one part is open alone, whether of it one small thing is shown, and whether what
    /// is on the walls comes off.
    part_alone: u32,
    thing_alone: u32,
    shows_fronts: u32,
    diagonal: f64,
}

/// What a step tells: for Python, which reads the lists only when it needs them.
#[repr(C)]
pub struct Answer {
    pub clock: Clock,
    pub rise_now: f64,
    pub moves: u32,
    /// Put all where it is now.
    pub changed: u32,
    pub drifted: u32,
    pub rises: u32,
    /// How many numbers have a turn.
    pub turned: u32,
    /// Whether an effect plays.
    pub flies: u32,
    /// Whether the chunks of what broke are elsewhere, and how many pieces are in chunks.
    pub broke: u32,
    pub apart: u32,
}

/// The lists for Python, valid until the next step.
#[repr(C)]
pub struct View {
    offsets: List<Point>,
    faded: List<f64>,
    arranged: List<Point>,
    rooted: List<Point>,
    things: List<Way>,
    came_off: List<Way>,
    rooted_things: List<Way>,
    hand: List<Way>,
    /// Of small things how much is gone, as the last number of each.
    gone: List<Way>,
    turns: List<Turned>,
    /// Of what was clicked or pushed and still moves: its place in the list that was told, with
    /// its share or its speed.
    lifts: List<Way>,
    pushes: List<Way>,
}

#[derive(Default)]
struct Lists {
    things: Vec<Way>,
    came_off: Vec<Way>,
    rooted_things: Vec<Way>,
    hand: Vec<Way>,
    gone: Vec<Way>,
    turns: Vec<Turned>,
    lifts: Vec<Way>,
    pushes: Vec<Way>,
}

#[derive(Default)]
pub struct Motion {
    pieces: usize,
    /// Of all numbers: the pieces, then the small things.
    count: usize,
    plan: Plan,
    clock: Clock,
    rise: Option<Rise>,
    pub offsets: Vec<Point>,
    pub faded: Vec<f64>,
    pub things: Ways,
    pub turns: Turns,
    arranged: Vec<Point>,
    came_off: Ways,
    rooted: Vec<Point>,
    rooted_things: Ways,
    left: Vec<Point>,
    left_faded: Vec<f64>,
    left_things: Ways,
    tipped: Turns,
    hand: Ways,
    lifts: Vec<Lift>,
    pushes: Vec<Push>,
    levels: Vec<Way>,
    pub hidden: Vec<u32>,
    /// Of each number how much of it an effect has taken away.
    gone: Vec<f64>,
    flying: Option<Flying>,
    alone: Vec<Way>,
    off: Vec<Way>,
    front_things: Vec<Way>,
    part_alone: bool,
    thing_alone: bool,
    shows_fronts: bool,
    diagonal: f64,
    lists: Lists,
    /// Where small things are that walk, before they are moved off their places.
    pub rooms: HashMap<usize, Ends>,
}

impl Motion {
    /// The box of that small thing at its own place.
    pub fn room_of(&self, split: &Split, number: usize) -> Option<Ends> {
        let thing = split.things.get(number.checked_sub(split.boxes.len())?)?;
        Some(self.rooms.get(&number).copied().unwrap_or(thing.room))
    }
}

fn moved(point: Point, way: Point) -> Point {
    std::array::from_fn(|axis| point[axis] + way[axis])
}

fn scaled(way: Point, share: f64) -> Point {
    way.map(|value| value * share)
}

fn between(old: Point, new: Point, share: f64) -> Point {
    std::array::from_fn(|axis| old[axis] + (new[axis] - old[axis]) * share)
}

/// The share of its way of what waits *wait*, when all are at *amount*.
fn started(amount: f64, wait: f64) -> f64 {
    ease((amount * (1.0 + HEAD_START) - wait * HEAD_START).clamp(0.0, 1.0))
}

pub fn listed(ways: &Ways) -> Vec<Way> {
    let found = ways.iter().zip(0..).filter_map(|(&way, number)| Some((way?, number)));
    found.map(|(way, number)| Way { way, more: 0.0, number }).collect()
}

fn spread(ways: &[Way], count: usize) -> Option<Ways> {
    let mut found = vec![None; count];
    for own in ways {
        *found.get_mut(own.number as usize)? = Some(own.way);
    }
    Some(found)
}

/// The *numbers* in turn, *counts* of them for each; None when they do not come out even.
fn shared_out(numbers: &[u32], counts: impl Iterator<Item = u32>) -> Option<Vec<Vec<u32>>> {
    let mut rest = numbers;
    let found: Option<Vec<_>> = counts
        .map(|count| {
            let (own, more) = rest.split_at_checked(count as usize)?;
            rest = more;
            Some(own.to_vec())
        })
        .collect();
    found.filter(|_| rest.is_empty())
}

impl Plan {
    /// The amounts of the parts and of the pieces in them.
    fn stages(&self, amount: f64) -> (f64, f64) {
        match (self.parts_move, self.pieces_move) {
            (false, _) => (1.0, amount),
            (true, false) => (amount, 0.0),
            _ => (
                (amount / PARTS_APART).min(1.0),
                ((amount - PARTS_APART) / (1.0 - PARTS_APART)).max(0.0),
            ),
        }
    }

    /// The way of each piece at *amount*, without what bursts off the floors.
    fn offsets(&self, amount: f64) -> Vec<Point> {
        let (first, second) = self.stages(amount);
        let second = if self.bursts { lifted(second) } else { second };
        let opened = ease(second);
        (0..self.apart.len())
            .map(|piece| {
                let part = started(first, self.part_waits[piece]);
                let own = started(second, self.piece_waits[piece]);
                let way = between(self.apart[piece], self.room[piece], opened);
                moved(scaled(way, part), scaled(self.inside[piece], own))
            })
            .collect()
    }

    fn rising(&self, rise: &Rise) -> Vec<Point> {
        let part = rise.part();
        (0..self.room.len())
            .map(|piece| {
                let floor = rise.floor(self.piece_waits[piece]);
                moved(scaled(self.room[piece], part), scaled(self.inside[piece], floor))
            })
            .collect()
    }
}

impl Motion {
    pub fn new(pieces: usize, count: usize) -> Motion {
        Motion { pieces, count: count.max(pieces), ..Motion::default() }
    }

    /// Another direction: *told* is its plan.
    ///
    /// # Safety
    /// All lists are as long as they say and stay unchanged during the call.
    pub unsafe fn take_plan(&mut self, told: &PlanTold) -> Option<()> {
        // SAFETY: the caller of this function promises that the lists of *told* are as long as they
        // say and stay unchanged during the call; the plan keeps copies.
        let plan = unsafe {
            Plan {
                apart: told.apart.read()?.to_vec(),
                room: told.room.read()?.to_vec(),
                inside: told.inside.read()?.to_vec(),
                part_waits: told.part_waits.read()?.to_vec(),
                piece_waits: told.piece_waits.read()?.to_vec(),
                fronts: told.fronts.read()?.to_vec(),
                spins: told.spins.read()?.to_vec(),
                clouds: told.clouds.read()?.to_vec(),
                parts_move: told.parts_move != 0,
                pieces_move: told.pieces_move != 0,
                bursts: told.bursts != 0,
            }
        };
        let lengths = [plan.apart.len(), plan.room.len(), plan.inside.len()];
        let waits = [plan.part_waits.len(), plan.piece_waits.len()];
        let fits = lengths.iter().chain(&waits).all(|&length| length == self.pieces)
            && plan.fronts.iter().all(|own| (own.number as usize) < self.pieces)
            && plan.clouds.iter().all(|&piece| (piece as usize) < self.pieces)
            && plan.spins.iter().all(|spin| (spin.number as usize) < self.count);
        self.plan = fits.then_some(plan)?;
        Some(())
    }

    /// Go on from the state that is *told*.
    ///
    /// # Safety
    /// As for `take_plan`.
    pub unsafe fn take_state(&mut self, told: &StateTold) -> Option<()> {
        let count = self.count;
        let turns = |own: &List<Turned>| {
            let mut found = vec![None; count];
            // SAFETY: a list of *told*: the caller promises that it is as long as it says and
            // unchanged during the call.
            for own in unsafe { own.read() }? {
                *found.get_mut(own.number as usize)? = Some(own.turn);
            }
            Some(found)
        };
        // SAFETY: a list of *told*: the caller promises that it is as long as it says and unchanged
        // during the call.
        let ways = |own: &List<Way>| spread(unsafe { own.read() }?, count);
        let pieces_of = |own: &List<Way>| {
            // SAFETY: a list of *told*: the caller promises that it is as long as it says and
            // unchanged during the call.
            let own = unsafe { own.read() }?;
            own.iter().all(|one| (one.number as usize) < self.pieces).then(|| own.to_vec())
        };
        let all = |own: &List<Point>| {
            // SAFETY: a list of *told*: the caller promises that it is as long as it says and
            // unchanged during the call.
            unsafe { own.read() }.filter(|own| own.len() == self.pieces).map(|own| own.to_vec())
        };
        let shares = |own: &List<f64>| {
            // SAFETY: a list of *told*: the caller promises that it is as long as it says and
            // unchanged during the call.
            unsafe { own.read() }.filter(|own| own.len() == self.pieces).map(|own| own.to_vec())
        };
        // SAFETY: a list of *told*, as the caller promises: as long as it says; it is copied.
        let (lifts, pushes) = unsafe { (told.lifts.read()?, told.pushes.read()?) };
        let lift_numbers =
            // SAFETY: a list of *told*, as the caller promises: as long as it says; it is copied.
            shared_out(unsafe { told.lift_numbers.read() }?, lifts.iter().map(|own| own.count))?;
        let push_numbers =
            // SAFETY: a list of *told*, as the caller promises: as long as it says; it is copied.
            shared_out(unsafe { told.push_numbers.read() }?, pushes.iter().map(|own| own.count))?;
        if push_numbers.iter().flatten().any(|&number| number as usize >= count) {
            return None;
        }
        let state = Motion {
            pieces: self.pieces,
            count,
            plan: Plan::default(),
            clock: told.clock,
            // SAFETY: a list of *told*, as the caller promises: as long as it says; it is copied.
            rise: unsafe { told.rise.read() }?.first().copied(),
            offsets: all(&told.offsets)?,
            faded: shares(&told.faded)?,
            things: ways(&told.things)?,
            turns: turns(&told.turns)?,
            arranged: Vec::new(),
            came_off: Vec::new(),
            // SAFETY: a list of *told*, as the caller promises: as long as it says; it is copied.
            rooted: unsafe { told.rooted.read() }?.to_vec(),
            rooted_things: ways(&told.rooted_things)?,
            left: all(&told.left)?,
            left_faded: shares(&told.left_faded)?,
            left_things: ways(&told.left_things)?,
            tipped: turns(&told.tipped)?,
            hand: ways(&told.hand)?,
            lifts: lifts
                .iter()
                .zip(lift_numbers)
                .zip(0..)
                .map(|((own, numbers), place)| Lift {
                    place,
                    numbers,
                    toward: own.toward,
                    front: own.front,
                    share: own.share,
                    out: own.out != 0,
                })
                .collect(),
            pushes: pushes
                .iter()
                .zip(push_numbers)
                .zip(0..)
                .map(|((own, pieces), place)| Push {
                    place,
                    pieces,
                    speed: own.speed,
                    glides: own.glides,
                    least: own.least,
                })
                .collect(),
            levels: pieces_of(&told.levels)?,
            // SAFETY: a list of *told*, as the caller promises: as long as it says; it is copied.
            hidden: unsafe { told.hidden.read() }?.to_vec(),
            gone: vec![0.0; count],
            flying: None,
            alone: pieces_of(&told.alone)?,
            // SAFETY: a list of *told*, as the caller promises: as long as it says; it is copied.
            off: unsafe { told.off.read() }?.to_vec(),
            // SAFETY: a list of *told*, as the caller promises: as long as it says; it is copied.
            front_things: unsafe { told.front_things.read() }?.to_vec(),
            part_alone: told.part_alone != 0,
            thing_alone: told.thing_alone != 0,
            shows_fronts: told.shows_fronts != 0,
            diagonal: told.diagonal,
            lists: Lists::default(),
            rooms: HashMap::new(),
        };
        if state.off.iter().chain(&state.front_things).any(|own| own.number as usize >= count) {
            return None;
        }
        let (plan, flying) = (std::mem::take(&mut self.plan), self.flying.take());
        *self = Motion { plan, flying, ..state };
        Some(())
    }

    /// The effect that plays from now on, None for none.
    pub fn fly(&mut self, told: Option<&FlightTold>) -> Option<()> {
        self.flying = match told {
            Some(told) => Some((told.pieces == self.pieces).then(|| Flying::new(told))?),
            None => None,
        };
        Some(())
    }

    /// Who is on the ground and what hangs while the effect plays.
    ///
    /// # Safety
    /// As for `take_plan`.
    pub unsafe fn take_crew(&mut self, told: &CrewTold) -> Option<()> {
        // SAFETY: it asks for what this function asks of its own caller.
        unsafe { self.flying.as_mut()?.take_crew(told, self.count, self.clock.flown) }
    }

    /// What breaks in it.
    ///
    /// # Safety
    /// As for `take_plan`.
    pub unsafe fn take_breaks(&mut self, told: &BreaksTold) -> Option<()> {
        // SAFETY: it asks for what this function asks of its own caller.
        unsafe { self.flying.as_mut()?.take_breaks(told) }
    }

    /// What is in chunks now, and how that lay as the way home began.
    pub fn apart(&self) -> Option<(&Apart, Option<&Apart>)> {
        let broken = self.flying.as_ref()?.broken.as_ref()?;
        Some((&broken.now, broken.lay.as_ref()))
    }

    /// Of each of *walkers* whether it is in the air.
    pub fn off(&self, walkers: &[Walker], found: &mut [u8]) {
        for (own, found) in walkers.iter().zip(found) {
            *found = own.is_off(&self.offsets, &self.things, &self.turns).into();
        }
    }

    /// Move on to the moment *now* (seconds). What hangs in the air moves all the time while the
    /// picture *plays*.
    /// An effect stands still while it *waits*. None when it could not be worked out.
    pub fn step(&mut self, now: f64, plays: bool, waits: bool) -> Option<Answer> {
        let last = self.clock.last;
        let seconds = if last.is_nan() { 0.0 } else { (now - last).min(LONGEST_STEP) };
        let first = if seconds == 0.0 { MIN_STEP } else { seconds };
        let mut moves = match &mut self.rise {
            None => self.glide(seconds),
            Some(rise) => {
                rise.now += seconds;
                let goes_on = rise.now < rise.seconds;
                self.clock.shown = if goes_on { rise.shown() } else { self.clock.target };
                if !goes_on {
                    self.rise = None;
                }
                true
            }
        };
        moves |= self.peel(seconds);
        if self.clock.turn < 1.0 {
            self.clock.turn = (self.clock.turn + seconds / TURN_SECONDS).min(1.0);
            moves = true;
        }
        if self.clock.hand_share < 1.0 {
            self.clock.hand_share -= seconds / TURN_SECONDS;
            moves = true;
            if self.clock.hand_share <= 0.0 {
                self.hand.fill(None);
                self.clock.hand_share = 1.0;
            }
        }
        for lift in &mut self.lifts {
            moves |= lift.step(first);
        }
        self.lifts.retain(|lift| lift.out || lift.share != 0.0);
        moves |= self.glide_on(first);
        if let Some(flying) = &self.flying {
            moves = true;
            if !waits {
                self.clock.flown += seconds;
            }
            if self.clock.flown >= flying.lasts {
                self.flying = None;
            }
        }
        // A rest does not count as time once it starts to move again.
        self.clock.last = if moves { now } else { f64::NAN };
        let drifts = plays && self.hangs();
        if drifts && !self.clock.air_at.is_nan() {
            self.clock.adrift += (now - self.clock.air_at).min(LONGEST_STEP);
        }
        self.clock.air_at = if drifts { now } else { f64::NAN };
        if self.clock.shown == 0.0 {
            self.clock.adrift = 0.0;
        }
        let Placed { changed, drifted, broke } =
            if moves || drifts { self.place()? } else { Placed::default() };
        Some(Answer {
            clock: self.clock,
            rise_now: self.rise.map_or(f64::NAN, |rise| rise.now),
            moves: moves.into(),
            changed: changed.into(),
            drifted: drifted.into(),
            rises: self.rise.is_some().into(),
            turned: self.turns.iter().flatten().count() as u32,
            flies: self.flying.is_some().into(),
            broke: broke.into(),
            apart: self.apart().map_or(0, |(now, _)| now.numbers.len() as u32),
        })
    }

    /// The amount follows its target smoothly: a critically damped spring.
    fn glide(&mut self, seconds: f64) -> bool {
        let clock = &mut self.clock;
        let away = clock.shown - clock.target;
        if away.abs() < SETTLED && clock.speed.abs() < SETTLED {
            (clock.shown, clock.speed) = (clock.target, 0.0);
            return away != 0.0;
        }
        let fall = (-QUICKNESS * seconds).exp();
        let pull = (clock.speed + QUICKNESS * away) * seconds;
        clock.speed = (clock.speed - QUICKNESS * pull) * fall;
        clock.shown = (clock.target + (away + pull) * fall).clamp(0.0, 1.0);
        true
    }

    /// The floors that are taken off.
    fn peel(&mut self, seconds: f64) -> bool {
        let Clock { peeled, peeled_shown: shown, .. } = &mut self.clock;
        if shown == peeled {
            return false;
        }
        let way = seconds / PEEL_SECONDS;
        *shown = if *shown < *peeled { peeled.min(*shown + way) } else { peeled.max(*shown - way) };
        true
    }

    /// What a hand let go glides on, while it hangs in the air.
    fn glide_on(&mut self, seconds: f64) -> bool {
        let hangs = !self.pushes.is_empty() && self.hangs();
        let (hand, mut moves) = (&mut self.hand, false);
        self.pushes.retain_mut(|push| match push.step(seconds).filter(|_| hangs) {
            None => false,
            Some(way) => {
                moves = true;
                for &piece in &push.pieces {
                    let own = &mut hand[piece as usize];
                    *own = Some(moved(own.unwrap_or(STILL), way));
                }
                true
            }
        });
        moves
    }

    /// The share of the flight now of what bursts off a floor that waits *wait*.
    pub(crate) fn front_share(&self, wait: f64) -> f64 {
        self.front_share_at(wait, self.clock.shown, self.rise.as_ref())
    }

    fn front_share_at(&self, wait: f64, amount: f64, rise: Option<&Rise>) -> f64 {
        match rise {
            Some(rise) => rise.front(wait),
            None if self.part_alone => share_at(amount, wait),
            None if self.plan.pieces_move => share_at(self.plan.stages(amount).1, wait),
            None => share_at(amount, wait),
        }
    }

    /// Whether pieces hang in the air that have burst off their floor.
    fn hangs(&self) -> bool {
        self.flying.is_none()
            && self.clock.target != 0.0
            && !self.part_alone
            && self
                .plan
                .clouds
                .iter()
                .any(|&stays| self.front_share(self.plan.piece_waits[stays as usize]) != 0.0)
    }

    /// The way and the faded share of each piece at this amount, once turned.
    fn ways(&self, amount: f64, rise: Option<&Rise>) -> (Vec<Point>, Vec<f64>) {
        if !self.part_alone || rise.is_some() {
            let mut found = match rise {
                Some(rise) => self.plan.rising(rise),
                None => self.plan.offsets(amount),
            };
            for own in &self.plan.fronts {
                let piece = own.number as usize;
                let part = self.front_share_at(self.plan.piece_waits[piece], amount, rise);
                found[piece] = moved(found[piece], scaled(own.way, part));
            }
            return (found, vec![0.0; self.pieces]);
        }
        let (mut found, mut faded) = (vec![STILL; self.pieces], vec![FADED; self.pieces]);
        if self.thing_alone {
            return (found, faded);
        }
        let up = if self.shows_fronts && self.plan.bursts { lifted(amount) } else { amount };
        for own in &self.alone {
            let piece = own.number as usize;
            (found[piece], faded[piece]) = (scaled(own.way, started(up, own.more)), 0.0);
            let front = self.plan.fronts.iter().find(|front| front.number == own.number);
            if let Some(front) = front.filter(|_| self.shows_fronts) {
                let off = share_at(amount, own.more);
                found[piece] = moved(found[piece], scaled(front.way, off));
            }
        }
        (found, faded)
    }

    /// How far each small thing is off its piece now, without the hand.
    fn things_off(&self) -> Ways {
        let mut found = vec![None; self.count];
        if self.off.is_empty() {
            for own in self.front_things.iter().filter(|_| self.shows_fronts) {
                let share = self.front_share(own.more);
                if share != 0.0 {
                    found[own.number as usize] = Some(scaled(own.way, share));
                }
            }
        } else {
            let share = started(self.clock.shown, 0.0);
            for own in &self.off {
                found[own.number as usize] = Some(scaled(own.way, share));
            }
        }
        if self.clock.turn < 1.0 {
            let turned = ease(self.clock.turn);
            for (own, &old) in found.iter_mut().zip(&self.left_things) {
                if own.is_some() || old.is_some() {
                    *own = Some(between(old.unwrap_or(STILL), own.unwrap_or(STILL), turned));
                }
            }
        }
        found
    }

    /// The turns of this moment, and how far each of those is off its way: only what flies off
    /// the floors is tipped over and hangs in the air.
    fn turned(&self) -> (Turns, Ways) {
        let (turn, mut found) = (self.clock.turn, vec![None; self.count]);
        let mut off = vec![None; self.count];
        if turn < 1.0 {
            found.clone_from(&self.tipped);
            for own in found.iter_mut().flatten() {
                own.angle *= 1.0 - ease(turn);
            }
        }
        if self.part_alone || self.plan.clouds.is_empty() {
            return (found, off);
        }
        let mut flown: Vec<(f64, f64, f64)> = Vec::new();
        for spin in &self.plan.spins {
            let (_, part, leans) = match flown.iter().find(|own| own.0 == spin.wait) {
                Some(&known) => known,
                None => {
                    let part = self.front_share(spin.wait) * ease(turn);
                    flown.push((spin.wait, part, lean(part)));
                    (spin.wait, part, lean(part))
                }
            };
            if part > LEANS {
                let (way, angle) = adrift(spin, self.clock.adrift);
                let angle = leans * spin.most + part * angle;
                let mut own = Turn { axis: spin.axis, angle, pivot: spin.pivot };
                let mut way = scaled(way, part);
                for lift in self.lifts.iter().filter(|lift| lift.numbers.contains(&spin.number)) {
                    (own, way) = lift.moved(spin, own, way);
                }
                found[spin.number as usize] = Some(own);
                off[spin.number as usize] = Some(way);
            }
        }
        (found, off)
    }

    /// Put all where it is now.
    fn place(&mut self) -> Option<Placed> {
        let (mut found, mut faded) = self.ways(self.clock.shown, self.rise.as_ref());
        let clock = self.clock;
        if clock.turn < 1.0 {
            let share = ease(clock.turn);
            for (own, &old) in found.iter_mut().zip(&self.left) {
                *own = between(old, *own, share);
            }
            for (own, &old) in faded.iter_mut().zip(&self.left_faded) {
                *own = old + (*own - old) * share;
            }
        }
        self.arranged.clone_from(&found);
        let mut flown = vec![None; self.count];
        self.gone.fill(0.0);
        let mut broke = false;
        // While an effect plays the camera frames the closed model.
        if let Some(flying) = &mut self.flying {
            broke = flying.pieces(
                clock.flown,
                &mut Scene {
                    found: &mut found,
                    faded: &mut faded,
                    things: &mut Vec::new(),
                    gone: &mut self.gone,
                    turns: &mut flown,
                },
            )?;
        } else if clock.peeled != 0.0 || clock.peeled_shown != 0.0 {
            for own in &self.levels {
                let (piece, share) =
                    (own.number as usize, (clock.peeled_shown - own.more).clamp(0.0, 1.0));
                if share != 0.0 {
                    found[piece][1] += PEEL_RISES * self.diagonal * ease(share);
                    faded[piece] = faded[piece].max(ease(share));
                }
            }
        }
        let mut things = self.things_off();
        self.came_off.clone_from(&things);
        let share = ease(clock.hand_share);
        for (number, way) in self.hand.iter().enumerate() {
            let Some(way) = way.map(|way| scaled(way, share)) else { continue };
            match found.get_mut(number) {
                Some(own) => *own = moved(*own, way),
                None => things[number] = Some(moved(things[number].unwrap_or(STILL), way)),
            }
        }
        if let Some(flying) = &mut self.flying {
            let any = flying.crew(
                clock.flown,
                &mut Scene {
                    found: &mut found,
                    faded: &mut faded,
                    things: &mut things,
                    gone: &mut self.gone,
                    turns: &mut flown,
                },
            )?;
            if any {
                // Broken off, they walk back from there.
                self.came_off.clone_from(&things);
            }
        }
        for &number in &self.hidden {
            if let Some(own) = faded.get_mut(number as usize) {
                *own = 1.0;
            }
        }
        let (turns, off) = match &self.flying {
            Some(_) => (flown, vec![None; self.count]),
            None => self.turned(),
        };
        // Before this both are of the same moment; the shares do not change after it.
        let same = turns.iter().zip(&self.turns).all(|(new, old)| new.is_some() == old.is_some());
        let drifts =
            found == self.rooted && things == self.rooted_things && faded == self.faded && same;
        self.rooted.clone_from(&found);
        self.rooted_things.clone_from(&things);
        for (number, way) in off.iter().enumerate() {
            let Some(way) = *way else { continue };
            match found.get_mut(number) {
                Some(own) => *own = moved(*own, way),
                None => things[number] = Some(moved(things[number].unwrap_or(STILL), way)),
            }
        }
        let changed = found != self.offsets
            || faded != self.faded
            || things != self.things
            || turns != self.turns;
        (self.offsets, self.faded, self.things, self.turns) = (found, faded, things, turns);
        Some(Placed { changed, drifted: changed && drifts, broke })
    }

    /// The numbers of all that has a turn, in order.
    pub fn turned_numbers(&self) -> Vec<u32> {
        self.turns.iter().zip(0..).filter_map(|(turn, number)| turn.map(|_| number)).collect()
    }

    /// The ways of all small things, each with how much of it is gone.
    pub fn moved_things(&self) -> Vec<Way> {
        let mut found = listed(&self.things);
        for own in &mut found {
            own.more = self.gone[own.number as usize];
        }
        found
    }

    /// All lists as Python reads them.
    pub fn view(&mut self) -> View {
        let turned = self.turns.iter().zip(0..);
        self.lists = Lists {
            things: listed(&self.things),
            came_off: listed(&self.came_off),
            rooted_things: listed(&self.rooted_things),
            hand: listed(&self.hand),
            gone: self.moved_things().into_iter().filter(|own| own.more != 0.0).collect(),
            turns: turned
                .filter_map(|(&turn, number)| Some(Turned { turn: turn?, number }))
                .collect(),
            lifts: self
                .lifts
                .iter()
                .map(|own| Way { way: STILL, more: own.share, number: own.place })
                .collect(),
            pushes: self
                .pushes
                .iter()
                .map(|own| Way { way: own.speed, more: 0.0, number: own.place })
                .collect(),
        };
        let lists = &self.lists;
        View {
            offsets: List::of(&self.offsets),
            faded: List::of(&self.faded),
            arranged: List::of(&self.arranged),
            rooted: List::of(&self.rooted),
            things: List::of(&lists.things),
            came_off: List::of(&lists.came_off),
            rooted_things: List::of(&lists.rooted_things),
            hand: List::of(&lists.hand),
            gone: List::of(&lists.gone),
            turns: List::of(&lists.turns),
            lifts: List::of(&lists.lifts),
            pushes: List::of(&lists.pushes),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_pieces() -> Motion {
        let still = vec![STILL; 2];
        let plan = Plan {
            apart: still.clone(),
            room: still.clone(),
            inside: vec![[0.0, 4.0, 0.0], STILL],
            part_waits: vec![0.0; 2],
            piece_waits: vec![0.0, 1.0],
            pieces_move: true,
            ..Plan::default()
        };
        let clock = Clock {
            target: 1.0,
            turn: 1.0,
            hand_share: 1.0,
            last: f64::NAN,
            air_at: f64::NAN,
            ..Clock::default()
        };
        Motion {
            plan,
            clock,
            offsets: still.clone(),
            faded: vec![0.0; 2],
            things: vec![None; 3],
            turns: vec![None; 3],
            hand: vec![None; 3],
            gone: vec![0.0; 3],
            ..Motion::new(2, 3)
        }
    }

    #[test]
    fn it_opens_and_rests_there() {
        let (mut motion, mut now) = (two_pieces(), 1.0);
        while motion.step(now, true, false).unwrap().moves != 0 {
            now += 0.02;
            assert!(now < 5.0);
        }
        assert_eq!(motion.offsets, [[0.0, 4.0, 0.0], STILL]);
        assert_eq!(motion.step(now + 1.0, true, false).unwrap().changed, 0);
    }

    #[test]
    fn what_a_hand_moved_stays_and_a_small_thing_has_its_own_way() {
        let mut motion = two_pieces();
        motion.clock.target = 0.0;
        motion.hand[1] = Some([1.0, 0.0, 0.0]);
        motion.hand[2] = Some([0.0, 0.0, 2.0]);
        motion.place();
        assert_eq!(motion.offsets, [STILL, [1.0, 0.0, 0.0]]);
        assert_eq!(motion.things[2], Some([0.0, 0.0, 2.0]));
        assert_eq!(motion.arranged[1], STILL);
    }

    #[test]
    fn numbers_that_do_not_come_out_even_are_refused() {
        assert_eq!(shared_out(&[1, 2, 3], [2, 1].into_iter()), Some(vec![vec![1, 2], vec![3]]));
        assert_eq!(shared_out(&[1, 2, 3], [2].into_iter()), None);
        assert_eq!(shared_out(&[1], [2].into_iter()), None);
        assert!(spread(&[Way { way: STILL, more: 0.0, number: 3 }], 3).is_none());
    }
}
