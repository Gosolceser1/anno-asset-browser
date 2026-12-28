//! The dust that something heavy raises, in stages as films build it: wisps at the seams where
//! it breaks, a burst from under it where it hits, puffs out of the openings of the walls, a
//! wave that rolls out over the ground, and a haze over the ruin; and what a broken piece draws
//! behind it. app/billows.py (`course`, `raised`) and app/dust_trails.py.
//!
//! How dust shoots out, is braked, rises, grows and thins out is measured in the open game's own
//! effects. How many clouds, how large, and that no two are alike are the viewer's.
use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::billows::{Billow, COMES, Course};
use crate::shape::{Block, Way, length, minus};

const MOMENTS: usize = 32; // of an effect that are looked at
const EVENED: usize = 4; // times each moment is evened out with the ones beside it
const SEEN: f64 = 0.03; // of its thickest: with less of it, what is left is no measure
const FOLLOWS: f64 = 0.7; // seconds that the middle comes later than the bank at the foot
const LONGER: [f64; 2] = [0.9, 1.2]; // times as long lasts what is in the middle, and at the edge
const PEAK: f64 = 0.5; // of the building's height: so high its mound is there,
const BANK: f64 = 0.3; // and at its edge
const LOWER: f64 = 1.2; // times as long lasts what stays on the ground,
const HIGHER: f64 = 0.75; // and what is on top
const HUGS: f64 = 0.2; // of the way that the game's puff climbs: a bank stays on the ground
const FLAT: f64 = 0.42; // of the building's height: no cloud of its wave begins larger
const ASKEW: f64 = 0.6; // radians that its way differs from straight out of the wall, at most
const UNEVEN: [f64; 2] = [0.65, 1.35]; // times as large, far and long as the others
const ROUND: f64 = 0.9; // of half its width: there dust comes out of a joint
const ALL_OVER: [f64; 2] = [0.05, 1.3]; // times as far go those in the middle, and at the edge
const GOLDEN: f64 = 0.618034; // so neighbours never stand equally far out
const APART: f64 = 1.7; // of their size: so far apart along the edge stand the clouds of a kind

// What a piece draws behind it:
const FAST: f64 = 0.1; // of the model's diagonal in a second: what is slower draws nothing
const STEP: f64 = 0.75; // of the size of a cloud: so far apart they lie on the way
const LEAVES: f64 = 1.1; // seconds until a third of what runs out of a piece is left
const LEAST: f64 = 0.12; // with less than this of it there is none
const SIZE: f64 = 0.06; // of the model's diagonal, half of the width for a piece as large
const DRAWN: f64 = 0.12; // seconds that a cloud still goes along with its piece
const LASTS: f64 = 0.55; // as in Kind
const THICK: f64 = 0.5;
const BEFORE: f64 = 0.6; // of COMES: it is there when the piece has just gone from there

/// A number from 0 to 1, always another one.
pub type Chance<'a> = &'a mut dyn FnMut() -> f64;

fn within(chance: Chance, [low, high]: [f64; 2]) -> f64 {
    low + (high - low) * chance()
}

/// A particle of an effect as it is at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Grain {
    pub place: Way,
    pub wide: f64,
    pub high: f64,
    pub thick: f64,
}

/// How the dust of an effect with that *center* goes, whose *grains* are given for each share of
/// its time; None without particles.
pub fn course(center: Way, grains: impl Fn(f64) -> Vec<Grain>) -> Option<Course> {
    let row = |moment: usize| {
        let there = grains(moment as f64 / MOMENTS as f64);
        let (mut found, mut whole) = ([0.0; 4], 0.0);
        for own in &there {
            let weight = own.thick * own.wide * own.high;
            whole += weight;
            found[0] += weight * (own.place[0] - center[0]).hypot(own.place[2] - center[2]);
            found[1] += weight * own.place[1];
            found[2] += weight * own.wide;
        }
        if whole <= 0.0 {
            return [0.0; 4];
        }
        let thick = there.iter().map(|own| own.thick).sum();
        [found[0] / whole, found[1] / whole, found[2] / whole, thick]
    };
    let rows: Vec<[f64; 4]> = (0..MOMENTS).map(row).collect();
    let most = rows.iter().map(|row| row[3]).fold(0.0, f64::max);
    let begins = rows.iter().position(|row| most > 0.0 && row[3] > SEEN * most)?;
    let (first, width) = (rows[begins], rows.iter().map(|row| row[2]).fold(0.0, f64::max));
    let (mut kept, mut furthest) = (first, 0.0_f64);
    let mut values: [Vec<f64>; 4] = Default::default();
    for row in &rows {
        if row[3] > SEEN * most {
            kept = *row;
        }
        furthest = furthest.max((kept[0] - first[0]) / width);
        let own = [furthest, (kept[1] - first[1]) / width, kept[2] / width, row[3] / most];
        for (list, value) in values.iter_mut().zip(own) {
            list.push(value);
        }
    }
    for (number, list) in values.iter_mut().enumerate() {
        list.push(if number == 3 { 0.0 } else { list[MOMENTS - 1] });
    }
    values[0] = braked(&values[0]);
    values.iter_mut().for_each(even);
    Some(Course((0..=MOMENTS).map(|at| std::array::from_fn(|of| values[of][at])).collect()))
}

/// Without the steps that come from particles which are born and die; both ends stay.
fn even(values: &mut Vec<f64>) {
    let last = values.len() - 1;
    for _time in 0..EVENED {
        let own = |at: usize| match at {
            0 => values[0], // it goes straight on before the first and after the last
            at if at == last => values[last],
            at => 0.25 * values[at - 1] + 0.5 * values[at] + 0.25 * values[at + 1],
        };
        *values = (0..=last).map(own).collect();
    }
}

/// *values*, which never fall, as those of something that is only braked, never pushed again:
/// the line drawn tight over them. So goes the front of a cloud.
fn braked(values: &[f64]) -> Vec<f64> {
    let mut kept: Vec<(usize, f64)> = Vec::new();
    for (at, &value) in values.iter().enumerate() {
        while let [.., (a, low), (b, high)] = kept[..] {
            if (high - low) * (at - a) as f64 > (value - low) * (b - a) as f64 {
                break;
            }
            kept.pop();
        }
        kept.push((at, value));
    }
    let mut found = Vec::with_capacity(values.len());
    for pair in kept.windows(2) {
        let ((a, low), (b, high)) = (pair[0], pair[1]);
        let long = (b - a) as f64;
        found.extend((a..b).map(|at| low + (high - low) * (at - a) as f64 / long));
    }
    found.extend(kept.last().map(|own| own.1));
    found
}

/// What clouds do that is not the same for all.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Does {
    Bursts,
    /// It stays closer to the ground.
    Creeps,
    /// It covers all the ground under the building.
    Rolls,
    /// It stands over the ruin.
    Hangs,
    /// It comes out of a joint.
    Joins,
}

/// Which of a game's effects they go like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Goes {
    /// The dust of an impact.
    Impact,
    /// That of a collapsing building.
    Collapse,
}

/// Clouds of a kind, all for the hardest hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    pub like: Goes,
    does: Does,
    /// So few to so many at once,
    few: f64,
    most: f64,
    /// half the width of one, of the model's diagonal,
    size: f64,
    /// how far it goes at the most, in its own widths,
    far: f64,
    /// how many times as long as in the game's effect,
    lasts: f64,
    thick: f64,
    /// and within how many seconds they all begin.
    late: f64,
}

#[allow(clippy::too_many_arguments)] // a table: see Kind
const fn kind(
    like: Goes,
    does: Does,
    few: f64,
    most: f64,
    size: f64,
    far: f64,
    lasts: f64,
    thick: f64,
    late: f64,
) -> Kind {
    Kind { like, does, few, most, size, far, lasts, thick, late }
}

use Does::{Bursts, Creeps, Hangs, Joins, Rolls};
use Goes::{Collapse, Impact};

/// Out of the floor that gives way.
pub const BREAKS: Kind = kind(Impact, Creeps, 4.0, 12.0, 0.055, 0.6, 0.8, 0.6, 0.45);
pub const LANDS: Kind = kind(Impact, Bursts, 5.0, 12.0, 0.085, 0.6, 0.9, 0.9, 0.2);
/// What falls into dust that is there.
pub const FEEDS: Kind = kind(Collapse, Creeps, 2.0, 6.0, 0.09, 0.35, 0.8, 0.5, 0.9);
/// What is put in its place.
pub const JOINTS: Kind = kind(Collapse, Joins, 2.0, 6.0, 0.05, 0.4, 0.3, 0.42, 0.1);
pub const ROLLS: Kind = kind(Impact, Rolls, 16.0, 40.0, 0.115, 1.1, 1.1, 1.0, 0.3);
/// Out of doors, windows and cracks.
pub const BURSTS: Kind = kind(Impact, Bursts, 4.0, 12.0, 0.07, 1.0, 0.8, 0.8, 0.3);
pub const HANGS: Kind = kind(Collapse, Hangs, 2.0, 6.0, 0.18, 0.6, 1.2, 0.2, 0.4);

/// A Course that clouds go like: its *number*, the seconds that it *lasts*, and how far out it
/// is at its end.
#[derive(Clone, Copy, Debug)]
pub struct Like {
    pub number: usize,
    pub lasts: f64,
    pub out: f64,
}

/// What raises dust.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    /// The middle of its foot, and half of its width and depth.
    pub place: Way,
    pub half: [f64; 2],
    /// 0 to 1.
    pub hard: f64,
    /// So high above that at most the clouds come out of it.
    pub tall: f64,
    /// How high the building is whose fall raises them.
    pub mound: f64,
}

/// (a place on the edge of what has that *half*, which way is out there), both x and z, after
/// that *share* of the way once round it.
fn on_edge([wide, deep]: [f64; 2], share: f64) -> ([f64; 2], f64) {
    let mut way = share * 4.0 * (wide + deep);
    if way < 2.0 * wide {
        return ([way - wide, -deep], -FRAC_PI_2);
    }
    way -= 2.0 * wide;
    if way < 2.0 * deep {
        return ([wide, way - deep], 0.0);
    }
    way -= 2.0 * deep;
    if way < 2.0 * wide {
        return ([wide - way, deep], FRAC_PI_2);
    }
    way -= 2.0 * wide;
    ([-wide, deep - way.min(2.0 * deep)], PI)
}

/// The clouds of the *kind*, which go *like* that, for a *hit* in a model with that *diagonal*.
pub fn raised(
    kind: &Kind,
    like: Like,
    hit: &Hit,
    diagonal: f64,
    clock: f64,
    chance: Chance,
) -> Vec<Billow> {
    let Hit { place, half, hard, tall, mound } = *hit;
    let mut size = kind.size * diagonal * (0.6 + 0.4 * hard);
    if mound > 0.0 {
        size = size.min(FLAT * mound); // of a long low house they were higher than the house
    }
    let along = 4.0 * (half[0] + half[1]) / (APART * size) * (0.3 + 0.7 * hard);
    let few = (kind.few * (0.4 + 0.6 * hard)).round_ties_even();
    let many = along.round_ties_even().max(few).min(kind.most);
    let first = chance();
    let one = |number: usize| {
        // Evenly round it, or there are heaps and gaps.
        let share = (first + (number as f64 + chance()) / many) % 1.0;
        let ([x, z], out) = on_edge(half, share);
        let out = out + within(chance, [-ASKEW, ASKEW]);
        let [own, mut far, mut long] = [(); 3].map(|()| within(chance, UNEVEN));
        let mut late = within(chance, [0.0, kind.late]);
        let (mut inside, mut mounts) = (1.0, 0.0);
        let climbs = match kind.does {
            Rolls | Hangs => HUGS,
            Creeps => 0.5,
            Bursts | Joins => 1.0,
        };
        match kind.does {
            Rolls => {
                // Evenly all over the ground under it.
                inside = ((number as f64 * GOLDEN + 0.15 * chance()) % 1.0).sqrt();
                far = ALL_OVER[0] + (ALL_OVER[1] - ALL_OVER[0]) * inside;
                late += FOLLOWS * (1.0 - inside);
                let up = chance().powi(2);
                long = LONGER[0] + (LONGER[1] - LONGER[0]) * inside;
                long *= LOWER + (HIGHER - LOWER) * up;
                let high = mound * hard * (PEAK + (BANK - PEAK) * inside);
                mounts = (high - 2.0 * size).max(0.0) * up;
            }
            Hangs => inside = chance().sqrt(),
            // Of a round building the corners of its box are in the empty air.
            Joins if half[0].min(half[1]) > 0.0 => {
                inside = ROUND / (x / half[0]).hypot(z / half[1]);
            }
            Joins | Bursts | Creeps => {}
        }
        // How it is braked is the game's, how far it gets is not: the brick dust of Anno 1800
        // flies so many widths that nothing was left where it hit.
        let goes = 2.0 * size * kind.far * (0.4 + 0.6 * hard) * far / like.out.max(1e-6);
        let high = place[1] + within(chance, [0.0, tall]);
        Billow {
            place: [place[0] + x * inside, high, place[2] + z * inside],
            out: [out.cos() * goes, out.sin() * goes],
            size: size * own,
            starts: clock + late,
            lasts: like.lasts * kind.lasts * (0.65 + 0.35 * hard) * long,
            thick: kind.thick * (0.2 + 0.8 * hard),
            turn: within(chance, [0.0, TAU]),
            sinks: 0.0,
            mounts,
            climbs,
            goes: f64::INFINITY,
            course: like.number as f64,
        }
    };
    (0..many as usize).map(one).collect()
}

/// A piece that flies: its number, its block where it is now, and whether one sees it.
#[derive(Clone, Copy, Debug)]
pub struct Flying {
    pub piece: usize,
    pub block: Block,
    pub seen: bool,
}

/// What a piece has behind it: where it was last, how far it has gone since its last cloud, and
/// when it began to move.
#[derive(Clone, Copy)]
struct Behind {
    was: Way,
    gone: f64,
    broke: Option<f64>,
}

/// What the pieces of one flight have left behind so far.
#[derive(Default)]
pub struct Trails {
    pieces: HashMap<usize, Behind>,
}

impl Trails {
    /// The clouds, which go *like* that, that the *pieces* of a model with that *diagonal* draw
    /// behind them in these *seconds* of a flight in which they are taken apart, each with the
    /// number of its piece.
    pub fn shed(
        &mut self,
        pieces: &[Flying],
        diagonal: f64,
        clock: f64,
        seconds: f64,
        like: Like,
        chance: Chance,
    ) -> Vec<(usize, Billow)> {
        let mut found = Vec::new();
        for own in pieces {
            let place = own.block.middle();
            let new = Behind { was: place, gone: 0.0, broke: None };
            let behind = self.pieces.entry(own.piece).or_insert(new);
            let way = minus(place, behind.was);
            let far = length(way);
            behind.was = place;
            if seconds <= 0.0 || far < FAST * diagonal * seconds || !own.seen {
                continue;
            }
            let broke = *behind.broke.get_or_insert(clock);
            let left = (-(clock - broke) / LEAVES).exp();
            let size = SIZE * diagonal * (own.block.diagonal() / diagonal).min(1.0).sqrt();
            behind.gone += far;
            if left < LEAST || behind.gone < STEP * size {
                continue;
            }
            behind.gone = 0.0;
            // Where the piece comes from, somewhere on that side of it.
            let mut at = place;
            for axis in 0..3 {
                let half = 0.5 * (own.block.high[axis] - own.block.low[axis]);
                let aside = within(chance, [-0.5, 0.5]) * half;
                at[axis] += aside - way[axis] / far * 0.6 * half;
            }
            found.push((
                own.piece,
                Billow {
                    place: at,
                    out: [way[0] / seconds * DRAWN, way[2] / seconds * DRAWN],
                    size: size * within(chance, UNEVEN),
                    starts: clock - BEFORE * COMES,
                    lasts: like.lasts * LASTS * within(chance, UNEVEN),
                    thick: THICK * left,
                    turn: within(chance, [0.0, TAU]),
                    sinks: 0.0,
                    mounts: 0.0,
                    climbs: 1.0,
                    goes: f64::INFINITY,
                    course: like.number as f64,
                },
            ));
        }
        found
    }
}
