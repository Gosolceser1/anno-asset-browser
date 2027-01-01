//! Where a game hears from, and what its sounds learn of that.
//!
//! The ear is not where the camera is but further down its line of sight: the higher the camera is and the more steeply
//! it looks down, the nearer to the ground. Anno1800.exe has the rule at 0x14026a280 and tells the sounds at 0x140269540;
//! Anno117.exe has it at 0x142d0efd0 and tells them at 0x142d0e130. Both turn the ear as the camera looks (0x140269776
//! and 0x142d0e42c). For each object the engine of the sounds adds how far it is from the ear and on which side
//! (Anno1800.exe 0x144a58220, 0x144a30500).
//!
//! Left out, as no shipped curve follows them: how fast the ear moves, which both games tell as three more values.
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use anno_files::cfg::Node;

use crate::bank::Around;
use crate::clip::RATE;
use crate::code::Code;
use crate::cone;
use crate::crowd::Seat;
use crate::curves::{Curve, Drives, Usual, Values, built_in, sum};
use crate::echo;
use crate::filter;
use crate::index::gather;
use crate::side::{self, AHEAD, AS_IT_IS, From, Heard, Sides};
use crate::speakers::Speakers;
use crate::surroundings::Cells;
use crate::timeline::Placed;

/// The number in the curves of `bank::What::Attenuation`, which name none: how far the object is.
const FAR: u32 = 0;
/// The part of an asset that has the numbers of the ear.
pub const SESSION: &str = "sessionsoundconfig";
const MILLISECONDS: f64 = 1000.0;
/// `Placing::by_place` of what is heard as the object is turned (Anno1800.exe 0x144a2f0ac).
const TURNED: u8 = 2;

type Point = [f64; 3];

/// Where the camera is and where it looks. The ground is at 0 and y goes up; who looks along -z has x on the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub place: Point,
    /// One long.
    pub ahead: Point,
    /// How far the picture goes to each side and up at a depth of 1. None: not known, or it has no perspective.
    pub edges: Option<[f64; 2]>,
}

/// What the asset SessionSoundConfig says about the ear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Session {
    /// It is at least at this part of the camera's height.
    pub part: f64,
    pub exponent: f64,
    /// Between these angles it goes up from there to the camera; 0 looks straight down.
    pub angles: [f64; 2],
    /// Below the first height the angle counts alone, from the second on it does not count.
    pub heights: [f64; 2],
    pub highest: f64,
}

impl Session {
    /// *own*: what the asset says; *usual*: files that hold what counts where it says nothing, the later the more.
    pub fn of(own: &Node, usual: &[&Node]) -> Result<Self, String> {
        let mut levels = Vec::new();
        usual.iter().for_each(|file| gather(file, SESSION, &mut levels));
        levels.push(own);
        let value = |name: &str| {
            let found = levels.iter().rev().find_map(|one| one.number(&name.to_lowercase()));
            found.ok_or_else(|| format!("{name} is in no file"))
        };
        Ok(Self {
            part: value("ListenerPositionInterpolationValue")?,
            exponent: value("ListenerPositionExponent")?,
            angles: [value("ListenerMinCameraAngle")?, value("ListenerMaxCameraAngle")?],
            heights: [value("ListenerCameraHeightLow")?, value("ListenerCameraTransitionHeight")?],
            highest: value("ListenerMaxHeight")?,
        })
    }
}

/// Under which numbers the sounds know what a game tells them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Told {
    /// How high the camera is; both games tell it under two numbers.
    pub height: [u32; 2],
    /// The same above the ground.
    pub above: u32,
    pub ear: u32,
    pub ear_above: u32,
    /// Degrees; 0: the camera looks straight down.
    pub angle: u32,
}

/// The rule of one game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    pub session: Session,
    pub told: Told,
    /// Anno 117: an ear that is as near as that to the camera's height goes one step ahead.
    pub near: Option<f64>,
    /// How fast a glide of `curves::Ramp` closes in.
    pub bend: f64,
}

/// Where the number of the asset is: mov edx, number; mov rax, [rcx]; call [rax+18h]; test rax, rax; je.
pub fn asset(code: &Code, address: u64) -> Result<i64, String> {
    code.number(address, "ba????????488b01ff50184885c00f84")
}

fn length(own: Point) -> f64 {
    own.iter().map(|own| own * own).sum::<f64>().sqrt()
}

fn dot(one: Point, other: Point) -> f64 {
    (0..3).map(|axis| one[axis] * other[axis]).sum()
}

/// Where an object is that sounds. All that have the same one go with it.
#[derive(Clone, Debug, Default)]
pub struct Stands {
    at: std::sync::Arc<Mutex<Point>>,
    /// It is one of several that the game may play as one: where it is heard follows the ear.
    seat: Option<Seat>,
}

impl std::convert::From<Point> for Stands {
    fn from(own: Point) -> Self {
        Self { at: std::sync::Arc::new(Mutex::new(own)), seat: None }
    }
}

impl std::convert::From<Seat> for Stands {
    fn from(own: Seat) -> Self {
        Self { seat: Some(own.clone()), ..own.begins().into() }
    }
}

impl Stands {
    pub fn now(&self) -> Point {
        *self.at.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn moves(&self, to: Point) {
        *self.at.lock().unwrap_or_else(PoisonError::into_inner) = to;
    }

    /// Go where that *ear* hears it. Whether it is heard.
    fn follows(&self, ear: Option<Point>) -> bool {
        let Some(seat) = &self.seat else { return true };
        let at = seat.at(ear);
        at.into_iter().for_each(|at| self.moves(at));
        at.is_some()
    }

    pub(crate) fn is(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.at, &other.at)
    }
}

impl View {
    /// To the right, up and ahead.
    pub(crate) fn axes(&self) -> [Point; 3] {
        let ahead = self.ahead;
        let right = [-ahead[2], 0.0, ahead[0]];
        let right = right.map(|own| own / length(right).max(f64::MIN_POSITIVE));
        let up = [
            right[1] * ahead[2] - right[2] * ahead[1],
            right[2] * ahead[0] - right[0] * ahead[2],
            right[0] * ahead[1] - right[1] * ahead[0],
        ];
        [right, up, ahead]
    }
}

fn angle(ahead: Point) -> f64 {
    (-ahead[1]).clamp(-1.0, 1.0).acos().to_degrees()
}

impl Rule {
    /// The ear of that camera.
    fn ear(&self, view: &View) -> Point {
        let Session { part, exponent, angles, heights, highest } = self.session;
        let (place, ahead) = (view.place, view.ahead);
        let height = place[1];
        let between = |own: f64, [low, high]: [f64; 2]| (own - low) / (high - low);
        let angle = angle(ahead);
        let by_angle = if angle > angles[1] || ahead[1] > 0.0 {
            1.0
        } else if angle < angles[0] {
            0.0
        } else {
            between(angle, angles).powf(exponent)
        };
        let by_height = if height < heights[0] {
            1.0
        } else if height >= heights[1] {
            0.0
        } else {
            1.0 - between(height, heights)
        };
        let share = ((1.0 - part) * by_angle + part) * by_height + (1.0 - by_height) * part;
        // Without ground in sight Anno 117 leaves the ear at the height of the camera.
        let sees_ground = ahead[1] < 0.0 && height > 0.0;
        let mut own = height;
        if sees_ground || self.near.is_none() {
            own = height * share;
        }
        if self.near.is_some_and(|near| (own - height).abs() < near) {
            own += ahead[1];
        }
        // Along the line of sight; without a slope that leads nowhere.
        let at = |own: f64| {
            let steps = (height - own) / ahead[1];
            let found = [place[0] - ahead[0] * steps, own, place[2] - ahead[2] * steps];
            if found.iter().all(|own| own.is_finite()) { found } else { place }
        };
        let found = at(own);
        if found[1] > highest { at(highest) } else { found }
    }

    /// The numbers of all that goes with the camera.
    fn numbers(&self) -> [u32; 7] {
        let Told { height: [first, second], above, ear, ear_above, angle } = self.told;
        [FAR, first, second, above, ear, ear_above, angle]
    }
}

/// What the banks say about the two values that the engine of the sounds itself gives.
#[derive(Clone, Copy, Debug, Default)]
struct Built {
    distance: Option<u32>,
    azimuth: Option<u32>,
}

/// What the sounds of a game hear from the camera of the picture.
pub struct Hearing {
    rule: Rule,
    usual: HashMap<u32, Usual>,
    built: Built,
    /// As a gain: what is not louder is not played (0x1449f4830 of Anno1800.exe, 0x14505fc60 of Anno117.exe).
    quietest: f64,
    /// None: nothing was in the picture yet.
    view: Mutex<Option<View>>,
    /// What lies around in the scene that is shown.
    cells: Mutex<Option<Cells>>,
}

impl Hearing {
    /// *usual*: the values of the game that its banks name. *quietest*: in decibels.
    pub fn new(rule: Rule, usual: HashMap<u32, Usual>, quietest: Option<f64>) -> Self {
        let of = |kind: u8| usual.iter().find(|own| own.1.built_in == kind).map(|own| *own.0);
        let built = Built { distance: of(built_in::DISTANCE), azimuth: of(built_in::AZIMUTH) };
        let quietest = quietest.map_or(0.0, |own| 10_f64.powf(own / 20.0));
        let (view, cells) = Default::default();
        Self { rule, usual, built, quietest, view, cells }
    }

    /// The camera of the picture is there now.
    pub fn looks(&self, view: View) {
        *self.view.lock().unwrap_or_else(PoisonError::into_inner) = Some(view);
    }

    /// That lies around from now on.
    pub(crate) fn is_among(&self, cells: Option<Cells>) {
        *self.cells.lock().unwrap_or_else(PoisonError::into_inner) = cells;
    }

    #[cfg(test)]
    pub(crate) fn ear(&self, view: &View) -> Point {
        self.rule.ear(view)
    }

    /// The numbers of the values that go with the camera.
    pub fn numbers(&self) -> Vec<u32> {
        let built = [self.built.distance, self.built.azimuth];
        self.rule.numbers().into_iter().chain(built.into_iter().flatten()).collect()
    }

    /// What the sounds of an object at *place* follow at that *view*.
    pub fn values(&self, view: &View, place: Point) -> Values {
        let (ear, told) = (self.rule.ear(view), &self.rule.told);
        let (height, way) = (view.place[1], [0, 1, 2].map(|axis| place[axis] - ear[axis]));
        // The ground is at 0, so that a height is also one above it.
        let mut found: Values = [
            (FAR, length(way)),
            (told.height[0], height),
            (told.height[1], height),
            (told.above, height),
            (told.ear, ear[1]),
            (told.ear_above, ear[1]),
            (told.angle, angle(view.ahead)),
        ]
        .into();
        found.extend(self.built.distance.map(|own| (own, length(way))));
        let [right, _, _] = view.axes();
        let side = dot(way, right).atan2(dot(way, view.ahead)).to_degrees();
        found.extend(self.built.azimuth.map(|own| (own, side)));
        if let Some(own) = &*self.cells.lock().unwrap_or_else(PoisonError::into_inner) {
            found.extend(own.known(view, ear).iter().map(|own| (*own.0, *own.1)));
        }
        found
    }

    fn now(&self, place: Point) -> Option<Values> {
        let view = *self.view.lock().unwrap_or_else(PoisonError::into_inner);
        view.map(|view| self.values(&view, place))
    }

    /// Where the ear is. None: nothing was in the picture yet.
    pub(crate) fn hears_from(&self) -> Option<Point> {
        let view = *self.view.lock().unwrap_or_else(PoisonError::into_inner);
        view.map(|view| self.rule.ear(&view))
    }

    /// Where *own* sounds now, for the ear; None: it has no place, or nothing was in the picture yet.
    fn from(&self, own: &Placed, numbers: &side::Numbers) -> Option<From> {
        let view = (*self.view.lock().unwrap_or_else(PoisonError::into_inner))?;
        let placing = &own.voice.side.placing;
        let beside = own.beside;
        let counts = placing.by_place != 0;
        let (axes, place) = (view.axes(), own.place.now());
        match placing.around {
            Around::Nowhere => None,
            Around::OnEar => Some(From { way: beside, turned: None, ahead: AHEAD, counts }),
            Around::Object | Around::OnObject => {
                let (ear, beside) = (self.rule.ear(&view), numbers.beside(beside));
                let way = [0, 1, 2].map(|axis| place[axis] + beside[axis] - ear[axis]);
                let own = numbers.turned(axes);
                let turned = (placing.by_place == TURNED).then_some(own);
                Some(From { way: axes.map(|axis| dot(way, axis)), turned, ahead: own[2], counts })
            }
        }
    }

    /// The value of that number for an object at *place* now. None: nothing tells it.
    pub fn value(&self, number: u32, place: Point) -> Option<f64> {
        let view = (*self.view.lock().unwrap_or_else(PoisonError::into_inner))?;
        let cells = self.cells.lock().unwrap_or_else(PoisonError::into_inner);
        let own = cells.as_ref().and_then(|own| own.value(number, &view, self.rule.ear(&view)));
        drop(cells);
        own.or_else(|| self.values(&view, place).get(&number).copied())
    }

    /// What *curves* add to one property for an object at *place* now.
    pub fn adds(&self, curves: &[Curve], of: Drives, place: Point) -> f64 {
        sum(curves, of, &self.now(place).unwrap_or_default())
    }
}

/// How loud those *curves* leave a sound: 1 as it is.
pub fn loud(curves: &[Curve], values: &Values) -> f64 {
    let own: f64 = [Drives::Volume, Drives::Fade].iter().map(|&of| sum(curves, of, values)).sum();
    10_f64.powf(own / 20.0)
}

/// *gain* with those *curves*; 0: too quiet to be played.
fn loud_enough(quietest: Option<f64>, gain: f64, curves: &[Curve], values: &Values) -> f64 {
    let Some(quietest) = quietest else { return gain };
    let own = if curves.is_empty() { gain } else { gain * loud(curves, values) };
    if own > quietest { own } else { 0.0 }
}

/// How a sound is heard.
#[derive(Clone, Debug, PartialEq)]
pub struct Now {
    /// 0: too quiet to be played.
    pub loud: f64,
    /// No: another sound is played for it, and it takes nobody's place (`crowd`).
    pub is_there: bool,
    /// What its filters take away.
    pub takes: Vec<f64>,
    pub sides: Sides,
    /// How loud each of its copies for echoes is; 0 as above.
    pub echoes: Vec<f64>,
}

/// The values of the objects that sound together, as they follow the camera from block to block.
#[derive(Default)]
pub struct Ears {
    hearing: Option<std::sync::Arc<Hearing>>,
    /// None: not found, and nothing goes through a filter.
    pub filters: Option<filter::Numbers>,
    /// None: not found or not known for the game, and each channel is heard as it is.
    pub sides: Option<side::Numbers>,
    /// What it plays on; a film and Blender have two.
    pub on: Speakers,
    /// None: as with the sides, and where a sound goes to does not count.
    pub cones: Option<cone::Numbers>,
    /// None: as with the sides, and there are no echoes.
    pub echoes: Option<echo::Numbers>,
    places: Vec<(Stands, Values)>,
}

impl Ears {
    /// *hearing*: None where the rule was not found, and every sound is as loud as near by.
    pub fn new(hearing: Option<std::sync::Arc<Hearing>>, filters: Option<filter::Numbers>) -> Self {
        Self { hearing, filters, ..Self::default() }
    }

    /// So many seconds go by.
    pub fn go_on(&mut self, seconds: f64) {
        let Some(own) = &self.hearing else { return };
        for (place, values) in &mut self.places {
            let Some(wanted) = own.now(place.now()) else { continue };
            for (number, wanted) in wanted {
                let ramp = own.usual.get(&number).map_or_else(Default::default, |own| own.ramp);
                let now = values.entry(number).or_insert(wanted);
                *now = ramp.after(*now, wanted, seconds, own.rule.bend);
            }
        }
    }

    /// How that sound is heard now.
    pub fn hears(&mut self, own: &Placed) -> Now {
        let (hearing, set) = (self.hearing.clone(), &own.voice.side);
        let is_there = own.place.follows(hearing.as_ref().and_then(|own| own.hears_from()));
        let (numbers, cones, is_filtered) = (self.sides, self.cones, self.filters.is_some());
        let echoes = self.echoes.filter(|_| is_there);
        let from = hearing.as_ref().zip(numbers.as_ref());
        let from = from.and_then(|(hearing, numbers)| hearing.from(own, numbers));
        let known = self.values(&own.place);
        // One beside the object is as far away as it is itself.
        let mut beside = Values::new();
        let values = match from.filter(|_| set.placing.path.is_some()) {
            Some(from) => {
                beside.clone_from(known);
                beside.insert(FAR, length(from.way));
                &beside
            }
            None => known,
        };
        let (share, outside) = match (from, cones, &set.cone) {
            (Some(from), Some(numbers), Some(cone)) => {
                (numbers.share(cone, from.way, from.ahead), cone.outside)
            }
            _ => (0.0, 0.0),
        };
        let takes = own.voice.takes.at(own.drawn, share, values);
        let takes = if is_filtered { takes } else { Vec::new() };
        let quietest = hearing.as_ref().map(|own| own.quietest);
        let gain = own.gain * 10_f64.powf(share * outside / 20.0);
        let loud = loud_enough(quietest, gain, &own.voice.live, values);
        let loud = if is_there { loud } else { 0.0 };
        let echoes = echoes.map_or_else(Vec::new, |numbers| {
            let of = |echo: &echo::Echo| {
                let gain = if echo.is_of_bus { gain } else { own.gain };
                let loud = echo.loud(gain, &numbers, values);
                if quietest.is_none_or(|own| loud > own) { loud } else { 0.0 }
            };
            own.voice.echoes.iter().map(of).collect()
        });
        let Some(numbers) = numbers else {
            return Now { loud, is_there, takes, sides: AS_IT_IS, echoes };
        };
        // How high it is does not count for how wide it is (0x144a2efd7).
        let flat = from.map_or(0.0, |own| own.way[0].hypot(own.way[2]));
        let at = |curve: &Option<Curve>| curve.as_ref().map_or(0.0, |own| own.at(flat));
        let heard = Heard {
            is_mono: own.is_mono,
            is_panned: set.placing.panning != 0,
            across: set.across,
            along: set.along,
            centre: set.centre,
            share: set.share.unwrap_or_default(),
            width: at(&set.width),
            focus: at(&set.focus),
            from,
        };
        let sides = numbers.sides(&heard, &self.on);
        Now { loud, is_there, takes, sides, echoes }
    }

    /// How far the camera is from *place*, as the curves by distance have it. None: not known.
    pub fn far(&mut self, place: &Stands) -> Option<f64> {
        self.values(place).get(&FAR).copied()
    }

    /// What the sounds of an object at *place* follow now.
    pub fn values(&mut self, place: &Stands) -> &Values {
        let now = place.now();
        let known = self.places.iter().position(|one| one.0.is(place));
        // Those that begin where another stands share its values.
        let is_like = |one: &(Stands, Values)| {
            one.0.seat.is_none() && place.seat.is_none() && one.0.now() == now
        };
        let known = known.or_else(|| self.places.iter().position(is_like));
        let at = known.unwrap_or_else(|| {
            let own = self.hearing.as_ref().and_then(|own| own.now(now));
            self.places.push((place.clone(), own.unwrap_or_default()));
            self.places.len() - 1
        });
        &self.places[at].1
    }
}

/// What makes `Rule::bend` of the number by which Anno 1800 divides: the samples of a block go in, and milliseconds.
pub fn bend_by_samples(own: f64) -> f64 {
    own * f64::from(RATE) / MILLISECONDS
}

/// The same for Anno 117, which has the part of the time instead.
pub fn bend_by_part(own: f64) -> f64 {
    1.0 / (own * MILLISECONDS)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn rule() -> Rule {
        let session = Session {
            part: 0.2,
            exponent: 3.0,
            angles: [10.0, 80.0],
            heights: [6.0, 24.0],
            highest: 30.0,
        };
        let told = Told { height: [1, 2], above: 3, ear: 4, ear_above: 5, angle: 6 };
        Rule { session, told, near: None, bend: 5.0 }
    }

    /// A camera so high that looks so many degrees up from straight down, along -z.
    fn view(height: f64, angle: f64) -> View {
        let (sin, cos) = angle.to_radians().sin_cos();
        View { place: [0.0, height, 10.0], ahead: [0.0, -cos, -sin], edges: None }
    }

    fn near(one: Point, other: Point) -> bool {
        (0..3).all(|axis| (one[axis] - other[axis]).abs() < 1e-9)
    }

    #[test]
    fn a_high_camera_hears_near_the_ground() {
        let own = rule();
        // From 24 m on the angle does not count: a fifth of the height, on the line of sight.
        assert!(near(own.ear(&view(50.0, 45.0)), [0.0, 10.0, -30.0]));
        assert!(near(own.ear(&view(50.0, 0.0)), [0.0, 10.0, 10.0]));
        // Never higher than 30 m.
        assert!(near(own.ear(&view(200.0, 45.0)), [0.0, 30.0, -160.0]));
    }

    #[test]
    fn a_low_and_flat_camera_hears_where_it_is() {
        let own = rule();
        assert!(near(own.ear(&view(3.0, 85.0)), [0.0, 3.0, 10.0]));
        assert!(near(own.ear(&view(3.0, 0.0)), [0.0, 0.6, 10.0]));
        // Halfway between the heights the angle counts half: 0.5 * 1 + 0.5 * 0.2.
        assert!((own.ear(&view(15.0, 85.0))[1] - 9.0).abs() < 1e-9);
        // One that looks up or level.
        assert!(near(own.ear(&view(3.0, 100.0)), [0.0, 3.0, 10.0]));
        assert!(near(own.ear(&view(3.0, 90.0)), [0.0, 3.0, 10.0]));
    }

    #[test]
    fn anno_117_goes_a_step_ahead() {
        let own = Rule { near: Some(0.1), ..rule() };
        let ahead = view(3.0, 85.0).ahead;
        let found = own.ear(&view(3.0, 85.0));
        assert!(near(found, [0.0, 3.0 + ahead[1], 10.0 + ahead[2]]));
        // Without ground in sight it is at the camera, but no higher than any other (0x142d0f3ed).
        let up = view(20.0, 100.0);
        assert!(near(own.ear(&up), [0.0, 20.0 + up.ahead[1], 10.0 + up.ahead[2]]));
        assert!((own.ear(&view(50.0, 100.0))[1] - 30.0).abs() < 1e-9);
    }

    fn hearing() -> Hearing {
        let built = |built_in| Usual { built_in, ..Usual::default() };
        let slow = Usual { ramp: crate::curves::Ramp::Rate([80.0; 2]), ..Usual::default() };
        let usual = HashMap::from([(8, built(1)), (9, built(2)), (1, slow)]);
        Hearing::new(rule(), usual, Some(-50.0))
    }

    #[test]
    fn a_sound_comes_from_its_side() {
        let own = std::sync::Arc::new(hearing());
        let mut ears = Ears::new(Some(own.clone()), None);
        let at = |point| crate::timeline::tests::beside(point, [0.0; 3], 1).pull(9.0).remove(0);
        let [middle, right, left_one] = [0.0, 10.0, -10.0].map(|own| at([own, 0.0, 0.0]));
        // Nobody looked yet, and nobody knows the numbers.
        assert_eq!(ears.hears(&right).sides, AS_IT_IS);
        // Along -z from 10 m away, so that x is to the right.
        own.looks(view(3.0, 90.0));
        assert_eq!(ears.hears(&right).sides, AS_IT_IS);
        ears.sides = Some(crate::side::tests::numbers());
        let both = |own: Now| [0, 1].map(|to| own.sides[0][to] + own.sides[1][to]);
        let mut now = |own| both(ears.hears(own));
        let [[m_left, m_right], [r_left, r_right], [l_left, l_right]] =
            [now(&middle), now(&right), now(&left_one)];
        assert!(m_left > 0.0 && (m_left - m_right).abs() < 1e-3, "{m_left} {m_right}");
        assert!(r_right > m_right && r_left < m_left, "{r_left} {r_right}");
        assert!(l_left > m_left && l_right < m_right, "{l_left} {l_right}");
        // It goes from the left to the right.
        left_one.place.moves([20.0, 0.0, 0.0]);
        let [now_left, now_right] = both(ears.hears(&left_one));
        assert!(now_right > now_left, "{now_left} {now_right}");
        // Behind the camera the sides change places when it turns round.
        own.looks(View { place: [0.0, 3.0, -10.0], ahead: [0.0, 0.0, 1.0], edges: None });
        let [left, right] = both(ears.hears(&right));
        assert!(left > right, "{left} {right}");
    }

    #[test]
    fn a_sound_that_goes_up_is_quieter_from_beside_it() {
        let own = std::sync::Arc::new(hearing());
        let mut ears = Ears::new(Some(own.clone()), None);
        let mut sound = crate::timeline::tests::beside([0.0; 3], [0.0; 3], 1).pull(9.0).remove(0);
        // From a camera 3 m high and 10 m away that looks ahead, and from under one 50 m high.
        let views = [view(3.0, 90.0), view(50.0, 0.0)];
        let heard = |ears: &mut Ears| {
            views.map(|view| {
                own.looks(view);
                20.0 * (ears.hears(&sound).loud / sound.gain).log10()
            })
        };
        assert_eq!(heard(&mut ears), [0.0; 2]);
        (ears.sides, ears.cones) = (Some(side::tests::numbers()), Some(cone::tests::numbers()));
        assert_eq!(heard(&mut ears), [0.0; 2], "it has no cone");
        let cone = crate::bank::Cone { angles: [115.0, 250.0], outside: -12.0, takes: [0.0; 2] };
        std::sync::Arc::make_mut(&mut sound.voice).side.cone = Some(cone);
        let heard = |ears: &mut Ears| {
            views.map(|view| {
                own.looks(view);
                20.0 * (ears.hears(&sound).loud / sound.gain).log10()
            })
        };
        // The angle of the first is 73.3 degrees, and the cone goes from 57.5 to 125.
        let [low, above] = heard(&mut ears);
        assert!((low + 12.0 * (73.3 - 57.5) / 67.5).abs() < 0.4, "{low}");
        assert_eq!(above, 0.0);
        ears.cones = None;
        assert_eq!(heard(&mut ears), [0.0; 2], "nobody knows its numbers");
    }

    #[test]
    fn an_object_has_its_distance_and_its_side() {
        let own = hearing();
        let mut numbers = own.numbers();
        numbers.sort_unstable();
        assert_eq!(numbers, [0, 1, 2, 3, 4, 5, 6, 8, 9]);
        let view = view(3.0, 90.0);
        let right = own.values(&view, [5.0, 3.0, 10.0]);
        assert!((right[&9] - 90.0).abs() < 1e-9 && (right[&8] - 5.0).abs() < 1e-9);
        assert_eq!((right[&FAR], right[&3]), (right[&8], 3.0));
        let ahead = own.values(&view, [0.0, 3.0, 0.0]);
        assert!(ahead[&9].abs() < 1e-9 && (ahead[&FAR] - 10.0).abs() < 1e-9);
        assert!((own.values(&view, [-5.0, 3.0, 5.0])[&9] + 45.0).abs() < 1e-9);
    }

    fn loud_at(ears: &mut Ears, gain: f64, curves: &[Curve], place: Point) -> f64 {
        let quietest = ears.hearing.as_ref().map(|own| own.quietest);
        loud_enough(quietest, gain, curves, ears.values(&place.into()))
    }

    #[test]
    fn a_sound_follows_the_camera() {
        let points = vec![(0.0, 0.0, 4), (40.0, -40.0, 4)];
        let by = |parameter| {
            let points = points.clone();
            Curve { parameter, drives: Drives::Volume, scaling: 0, points, silent: -99.0 }
        };
        let own = std::sync::Arc::new(hearing());
        let mut ears = Ears::new(Some(own.clone()), None);
        own.looks(view(20.0, 0.0));
        let place = [0.0, 0.0, 10.0];
        assert!((loud_at(&mut ears, 1.0, &[by(3)], place) - 0.1).abs() < 1e-9);
        own.looks(view(40.0, 0.0));
        ears.go_on(0.05);
        assert!((loud_at(&mut ears, 1.0, &[by(3)], place) - 0.01).abs() < 1e-9);
        // At 50 decibels below full it is no longer played.
        assert_eq!(loud_at(&mut ears, 0.3, &[by(3)], place), 0.0);
        // This one goes 80 in a second: 4 of the 20 metres.
        assert!(
            (loud_at(&mut ears, 1.0, &[by(1)], place) - 10_f64.powf(-24.0 / 20.0)).abs() < 1e-9
        );
        assert_eq!(
            (loud_at(&mut ears, 0.5, &[], place), loud_at(&mut ears, 0.001, &[], place)),
            (0.5, 0.0)
        );
        assert_eq!(loud_at(&mut Ears::default(), 0.001, &[by(3)], place), 0.001);
    }
}
