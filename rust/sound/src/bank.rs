//! The sound banks of Wwise (.bnk): their sound files, and the objects that say what an event plays.
//!
//! A bank is a row of parts, each with a tag and a size: BKHD its version, DIDX where in DATA each sound file lies, HIRC
//! the objects. Two versions are read, and each is that of one game: 0x87 of Anno 1800 (Wwise 2019.2, bank_135.rs) and
//! 0xAC of Anno 117 (Wwise 2025.1.3, bank_172.rs). The fields are those of the parser wwiser.
use std::collections::HashMap;
use std::ops::Range;

use crate::bytes::Reader;
use crate::curves::{Curve, Drives, Filter, Ramp, Usual};
use crate::echo::{EQUALISER, Equaliser};
use crate::{bank_135, bank_172};

pub const VERSION_1800: u32 = 0x87;
pub const VERSION_117: u32 = 0xac;

/// The type numbers of the objects in HIRC.
pub mod kinds {
    /// Of Anno 1800 only: what a state changes in a node. Anno 117 has that in the node itself.
    pub const STATE: u8 = 1;
    pub const SOUND: u8 = 2;
    pub const ACTION: u8 = 3;
    pub const EVENT: u8 = 4;
    pub const RANDOM: u8 = 5;
    pub const SWITCH: u8 = 6;
    pub const MIXER: u8 = 7;
    pub const BUS: u8 = 8;
    pub const BLEND: u8 = 9;
    pub const ATTENUATION: u8 = 14;
    /// An effect that several use, and one of its own. Read for Anno 1800 only.
    pub const EFFECTS: [u8; 2] = [16, 17];
    /// A bus for echoes (`echo`). Read for Anno 1800 only.
    pub const ECHOES: u8 = 18;
}

/// The source that plays nothing for a while instead of a file.
const SILENCE: u32 = 0x0065_0002;

/// The properties of an object that are used here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop {
    /// Decibels.
    Volume,
    /// How often it plays; 0: for ever.
    Loop,
    /// Seconds before it starts.
    InitialDelay,
    /// Milliseconds before an action starts something.
    Delay,
    /// Percent of the times that an action does something.
    Probability,
    /// Cents.
    Pitch,
    BusVolume,
    MakeupGain,
    OutputBusVolume,
    /// The number of the object with its curves by distance.
    Attenuation,
    /// By how much those curves are longer: the engine divides the distance by it (Anno 117, 0x144fd7c85, 0x14506a56f).
    Stretch,
    /// How much it takes away, 0 to 100.
    Filter(Filter),
    /// How much louder the high tones are as a whole (Anno 117).
    Shelf,
    /// How much it counts when too many play, 0 to 100, and what is added to that far away (Anno 1800).
    Rank,
    RankAfar,
    /// Set to a side, -100 left to 100 right (Anno 1800).
    Across,
    /// The same from -100 behind to 100 in front, and percent of what is in front that the speaker in the middle has.
    Along,
    Centre,
    /// Decibels: the level of a copy to one of the buses for echoes (`echo`, Anno 1800).
    Send(u8),
    /// Percent that its place counts, the rest is the set side (Anno 1800).
    Share,
}

/// A property as one version of the banks numbers it. *whole*: its bytes are a whole number.
pub(crate) struct Numbered {
    pub number: u8,
    pub prop: Prop,
    pub whole: bool,
}

/// How quiet no sound is before `Bank::with_silence` tells it.
const UNTOLD: f64 = f64::NEG_INFINITY;

/// What counts for a property that no bank gives. All others are sums, which begin at 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unsaid {
    /// Percent of the times that an action does something.
    pub chance: f64,
    /// How often a sound plays.
    pub loops: i64,
    /// The decibels that a curve gives for no sound at all.
    pub silent: f64,
    /// Percent that the place of a sound counts. None: a game whose banks are not asked for it.
    pub share: Option<f64>,
    /// `Prop::Stretch`. None: a game whose banks are not asked for it.
    pub stretch: Option<f64>,
    /// `Prop::Rank` and `Prop::RankAfar`. None: as above.
    pub ranks: [Option<f64>; 2],
}

impl Unsaid {
    /// From the table of the exe, which has one value for each number. *table* gives those of the numbers.
    pub(crate) fn read(
        silent: f64,
        known: &[Numbered],
        table: impl FnOnce(&[u8]) -> Result<Vec<u32>, String>,
    ) -> Result<Self, String> {
        let numbers: Vec<u8> = known.iter().map(|own| own.number).collect();
        let all = table(&numbers)?;
        let (mut chance, mut loops, mut share, mut stretch) = (None, None, None, None);
        let mut ranks = [None; 2];
        for (own, raw) in known.iter().zip(all) {
            match own.prop {
                Prop::Probability => chance = Some(f32::from_bits(raw).into()),
                Prop::Loop => loops = Some((raw as i32).into()),
                Prop::Share => share = Some(f32::from_bits(raw).into()),
                Prop::Stretch => stretch = Some(f32::from_bits(raw).into()),
                Prop::Rank => ranks[0] = Some(f32::from_bits(raw).into()),
                Prop::RankAfar => ranks[1] = Some(f32::from_bits(raw).into()),
                _ if raw != 0 => {
                    return Err(format!("the property {:#x} begins at {raw:#x}", own.number));
                }
                _ => {}
            }
        }
        let found = chance.zip(loops).map(|(chance, loops)| Self {
            chance,
            loops,
            silent,
            share,
            stretch,
            ranks,
        });
        found.ok_or_else(|| "not in the table".into())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Props {
    own: Vec<(Prop, f64)>,
    /// What each start draws anew, from the first to the second.
    ranges: Vec<(Prop, [f64; 2])>,
}

impl Props {
    pub(crate) fn read(from: &mut Reader, known: &[Numbered]) -> Result<Self, String> {
        let mut read = Self::one_value(from, known)?;
        let numbers = numbers(from)?;
        for number in numbers {
            let raw = [from.u32()?, from.u32()?];
            if let Some(own) = known.iter().find(|own| own.number == number) {
                let value = |raw: u32| match own.whole {
                    true => (raw as i32).into(),
                    false => f32::from_bits(raw).into(),
                };
                read.ranges.push((own.prop, raw.map(value)));
            }
        }
        Ok(read)
    }

    /// Those with one value; a bus has no others.
    pub(crate) fn one_value(from: &mut Reader, known: &[Numbered]) -> Result<Self, String> {
        let mut read = Self::default();
        for number in numbers(from)? {
            let raw = from.u32()?;
            if let Some(own) = known.iter().find(|own| own.number == number) {
                let value = if own.whole { raw.into() } else { f32::from_bits(raw).into() };
                read.own.push((own.prop, value));
            }
        }
        Ok(read)
    }

    #[cfg(test)]
    pub fn made(own: &[(Prop, f64)], ranges: &[(Prop, [f64; 2])]) -> Self {
        Self { own: own.to_vec(), ranges: ranges.to_vec() }
    }

    pub fn get(&self, prop: Prop) -> Option<f64> {
        self.own.iter().rev().find(|own| own.0 == prop).map(|own| own.1)
    }

    pub fn range(&self, prop: Prop) -> Option<[f64; 2]> {
        self.ranges.iter().rev().find(|own| own.0 == prop).map(|own| own.1)
    }
}

fn numbers(from: &mut Reader) -> Result<Vec<u8>, String> {
    let count = from.u8()?;
    from.bytes(count.into()).map(<[u8]>::to_vec)
}

/// Where a sound takes what it plays.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Source {
    pub plugin: u32,
    /// 0: in the bank; 1: its beginning is there, all of it in a file; 2: in a file.
    pub stream: u8,
    pub media: u32,
    /// Seconds of the source that plays nothing.
    pub silence: Option<f64>,
    /// Its file lies in the folder of a language (0x14401b5fb of Anno1800.exe puts that before the name).
    pub is_speech: bool,
    /// Anno 117: it shakes the gamepad and sounds nowhere.
    pub is_motion: bool,
}

impl Source {
    /// Why it is made by a plugin and gives nothing to hear; None: it has a file, or a silence with a length.
    pub fn is_no_sound(&self) -> Option<&'static str> {
        match self.plugin {
            _ if self.is_motion => Some("only shakes the gamepad"),
            SILENCE if self.silence.is_none() => {
                Some("is a silence whose length its bank does not say")
            }
            _ => None,
        }
    }
}

/// How a container goes through its sounds.
#[derive(Clone, Debug, PartialEq)]
pub struct Turns {
    /// 0: for ever.
    pub loops: u16,
    pub loops_range: [i16; 2],
    /// Milliseconds.
    pub transition: f64,
    pub transition_range: [f64; 2],
    pub avoid_repeat: u16,
    pub transition_mode: u8,
    /// 1: each is played once before any is played again.
    pub random_mode: u8,
    /// 0: at random, 1: in order.
    pub mode: u8,
    pub flags: u8,
    /// What it plays, with the weight of each.
    pub playlist: Vec<(u32, i32)>,
}

/// The upper byte of an action that jumps to another place in what is playing.
const JUMPS: u16 = 0x1e00;

/// Where such an action goes: to `base` and what is drawn between the two others on top of it (Anno1800.exe 0x144a923a0
/// reads it, 0x15998fc30 draws).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Jump {
    /// A share of the length, else milliseconds.
    pub is_share: bool,
    pub base: f64,
    pub range: [f64; 2],
}

impl Jump {
    /// What an action of that *kind* has behind its properties; None: it is of another kind.
    pub(crate) fn read(kind: u16, from: &mut Reader) -> Result<Option<Self>, String> {
        if kind & 0xff00 != JUMPS {
            return Ok(None);
        }
        let is_share = from.u8()? != 0;
        let (base, range) = (from.f32()?, [from.f32()?, from.f32()?]);
        Ok(Some(Self { is_share, base, range }))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Sound(Source),
    Action {
        kind: u16,
        target: u32,
        jump: Option<Jump>,
    },
    Event(Vec<u32>),
    Random(Turns),
    /// Which nodes each switch plays, who turns it, and the one that is on where the game says nothing. None: not found.
    Switch {
        by: Option<By>,
        usual: Option<u32>,
        switches: Vec<(u32, Vec<u32>)>,
        /// It looks again while it plays, and how each of its nodes comes and goes then. None: it does not, or that is not
        /// read (Anno 117).
        fades: Option<Vec<(u32, Fade)>>,
    },
    Mixer,
    /// The curves of its layers act on the children that they name.
    Blend {
        children: Vec<u32>,
        curves: Vec<(u32, Vec<Curve>)>,
    },
    Bus,
    /// What a distance does to a sound, by curves that name no parameter; none: everywhere the same. And its cone.
    Attenuation(Vec<Curve>, Option<Cone>),
    /// What a state adds.
    State(Vec<Added>),
    /// What changes all that goes through a bus. None: of a kind that was not read.
    Effect(Option<Equaliser>),
}

/// Where a sound goes to it is as loud as it is, beside that it is quieter: cone.rs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cone {
    /// Whole ones, in degrees: up to the first nothing changes, from the second on all of it.
    pub angles: [f64; 2],
    /// Decibels.
    pub outside: f64,
    /// What the filters take away there, 0 to 100: of the high tones and of the low ones.
    pub takes: [f64; 2],
}

/// How a node of a switch that turns while it plays comes and goes, evenly. Anno1800.exe reads it at 0x144a6b8a7.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fade {
    /// It goes on where the new switch plays it, too (0x144a6bcf5 and 0x144a6a7f9).
    pub stays: bool,
    /// Seconds in which it goes (0x144a6bd9d); without them it is cut off.
    pub out: f64,
    /// Seconds in which it comes (0x144a6a953).
    pub comes: f64,
}

/// Who turns a switch, by the number of the group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// A state, which is the same for all that sounds.
    State(u32),
    /// What each object has of its own.
    Object(u32),
}

impl By {
    /// *kind*: as a container has it in both versions; the engines make it out at 0x144a6acc8 (Anno1800.exe) and
    /// 0x156048f90 (Anno117.exe).
    pub(crate) fn of(kind: u8, group: u32) -> Self {
        if kind == 1 { Self::State(group) } else { Self::Object(group) }
    }
}

/// So much more of it.
pub type Added = (Drives, f64);

/// What a state changes in a node.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// That object says it, a `What::State`.
    By(u32),
    Of(Vec<Added>),
}

/// What the states of a group change in a node.
#[derive(Clone, Debug, PartialEq)]
pub struct ByState {
    pub group: u32,
    pub changes: Vec<(u32, Change)>,
}

/// A group of switches that go by a value: from which on each is the one, in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Steps {
    pub parameter: u32,
    pub steps: Vec<(f64, u32)>,
}

impl Steps {
    /// The switch that is on at *value*; None: it has none.
    pub fn at(&self, value: f64) -> Option<u32> {
        let passed = self.steps.iter().take_while(|own| own.0 <= value).last();
        passed.or(self.steps.first()).map(|own| own.1)
    }
}

/// How loud a node is at a distance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reach {
    /// As the one above it.
    #[default]
    Inherited,
    /// The same everywhere.
    Everywhere,
    /// As that object says, a `What::Attenuation`.
    By(u32),
}

/// Where a sound plays, by the bits 5 and 6 of its first byte. Anno1800.exe 0x1449f2d10 fills the places: 2 goes over
/// the ears of the object (0x144a57a80, 0x144a30780) and takes where they are and how they are turned, the others the
/// object itself; 1 and 2 add the path (0x1449f33a9).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Around {
    /// It has no place.
    #[default]
    Nowhere,
    Object,
    /// On a path beside the object.
    OnObject,
    /// On a path beside the ear, wherever the object is.
    OnEar,
}

/// The ways a sound goes beside where it plays: to the right, up, ahead, and the milliseconds from there on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    pub mode: u8,
    pub change: i32,
    pub points: Vec<([f64; 3], i32)>,
    /// The first point and how many.
    pub lists: Vec<(u32, u32)>,
    pub spreads: Vec<[f64; 3]>,
}

/// What a node says of where its sounds play (Anno1800.exe 0x144a02530).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Placing {
    pub around: Around,
    /// 0: a set side alone counts, 1: the place too, 2: the place and how the object is turned.
    pub by_place: u8,
    pub fades: bool,
    /// How a set side is made; 0: not at all.
    pub panning: u8,
    pub path: Option<Path>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub id: u32,
    pub what: What,
    pub props: Props,
    /// 0: none. That of a bus is a bus.
    pub parent: u32,
    pub bus: u32,
    pub reach: Reach,
    /// None: as the one above it.
    pub placing: Option<Placing>,
    pub curves: Vec<Curve>,
    pub states: Vec<ByState>,
    pub crowd: Crowd,
    pub sends: Sends,
    /// The effects of a bus that are not left out, by their numbers.
    pub effects: Vec<u32>,
    /// Where it lies in the bank.
    pub(crate) body: Range<usize>,
}

/// What a node says of too many sounds at once (`limits`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Crowd {
    /// 0: any number.
    pub most: u16,
    pub older_stay: bool,
    pub can_wait: bool,
    pub for_all: bool,
    /// The limits of those above it do not count for it.
    pub alone: bool,
    /// Its own ranks count, not those of the one above it.
    pub has_rank: bool,
    /// `Prop::RankAfar` counts.
    pub by_distance: bool,
    /// The number for `limits::Below`; None: as the one above it. The topmost always has one.
    pub below: Option<u8>,
    pub usual_below: u8,
}

impl Crowd {
    /// The last bytes of a node before its states: six, read at 0x144a15270 of Anno1800.exe. *rank*: the byte behind
    /// its parent, read at 0x144a021ff.
    pub(crate) fn of_node(from: &mut Reader, rank: u8) -> Result<Self, String> {
        let flags = from.u8()?;
        from.skip(1)?; // how it goes on when it is heard again
        let most = from.u16()? & MOST;
        let usual_below = from.u8()? & 0xf;
        from.skip(1)?;
        Ok(Self {
            most,
            older_stay: flags & 1 != 0,
            can_wait: flags & 2 != 0,
            for_all: flags & 4 != 0,
            alone: flags & 8 != 0,
            has_rank: rank & 1 != 0,
            by_distance: rank & 2 != 0,
            below: (flags & 16 != 0).then_some(usual_below),
            usual_below,
        })
    }

    /// Those of a bus: three bytes, read at 0x144a2b07e of Anno1800.exe. It has one limit for all objects.
    fn of_bus(from: &mut Reader) -> Result<Self, String> {
        let flags = from.u8()?;
        Ok(Self {
            most: from.u16()? & MOST,
            older_stay: flags & 1 != 0,
            can_wait: flags & 2 != 0,
            for_all: true,
            alone: flags & 4 != 0,
            ..Self::default()
        })
    }
}

/// The bits of a limit.
const MOST: u16 = 0x3ff;

/// To which buses for echoes copies of its sounds go (`echo`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sends {
    /// It says so itself and does not ask the one above it.
    pub is_own: bool,
    /// 0: none.
    pub buses: [u32; 4],
}

/// What every node of a tree has.
#[derive(Default)]
pub(crate) struct Node {
    pub props: Props,
    pub parent: u32,
    pub bus: u32,
    pub reach: Reach,
    /// None: as the one above it.
    pub placing: Option<Placing>,
    pub curves: Vec<Curve>,
    pub states: Vec<ByState>,
    pub crowd: Crowd,
    pub sends: Sends,
    pub effects: Vec<u32>,
}

impl Node {
    pub fn with(self, what: What) -> Object {
        let Self { props, parent, bus, reach, placing, curves, states, crowd, sends, effects } =
            self;
        let (id, body) = (0, 0..0);
        Object {
            id,
            what,
            props,
            parent,
            bus,
            reach,
            placing,
            curves,
            states,
            crowd,
            sends,
            effects,
            body,
        }
    }
}

/// What the bank of the buses says for all sounds.
#[derive(Default)]
pub struct Settings {
    /// The values of the game by their number.
    pub values: HashMap<u32, Usual>,
    /// The groups of switches that go by one of them.
    pub follows: HashMap<u32, Steps>,
    /// Decibels: what is not louder than that is not played.
    pub quietest: Option<f64>,
    /// Of several values for a filter the highest counts, not their sum.
    pub is_highest: bool,
}

pub struct Bank {
    pub name: String,
    pub version: u32,
    data: Vec<u8>,
    /// Where the sound file with that number lies in *data*.
    media: HashMap<u32, Range<usize>>,
    pub objects: Vec<Object>,
    by_id: HashMap<u32, usize>,
    pub settings: Settings,
}

impl Bank {
    pub fn read(data: Vec<u8>, name: &str) -> Result<Self, String> {
        Self::parsed(data, name).map_err(|why| format!("{name}: {why}"))
    }

    /// No bank says how quiet no sound is: that is in the exe.
    pub fn with_silence(mut self, silent: f64) -> Self {
        for own in &mut self.objects {
            own.curves.iter_mut().for_each(|curve| curve.silent = silent);
            if let What::Blend { curves, .. } = &mut own.what {
                curves.iter_mut().flat_map(|own| &mut own.1).for_each(|own| own.silent = silent);
            }
        }
        self
    }

    fn parsed(data: Vec<u8>, name: &str) -> Result<Self, String> {
        let (mut version, mut starts, mut objects) = (0, 0, 0..0);
        let (mut listed, mut settings) = (Vec::new(), Settings::default());
        let mut parts = Reader::new(&data);
        while parts.at + 8 <= data.len() {
            let tag = parts.bytes(4)?;
            let size = parts.u32()? as usize;
            let body = parts.at;
            let mut part = Reader::new(parts.bytes(size)?);
            match tag {
                b"BKHD" => version = part.u32()?,
                b"DIDX" => {
                    for _ in 0..size / 12 {
                        listed.push((part.u32()?, part.u32()? as usize, part.u32()? as usize));
                    }
                }
                b"DATA" => starts = body,
                b"HIRC" => objects = body..body + size,
                b"STMG" => settings = Settings::read(&mut part, version)?,
                _ => {}
            }
        }
        let media = listed.into_iter().filter(|_| starts > 0);
        let media = media.map(|(id, at, size)| (id, starts + at..starts + at + size)).collect();
        let mut own = Self {
            name: name.to_owned(),
            version,
            media,
            objects: Vec::new(),
            by_id: HashMap::new(),
            settings,
            data,
        };
        if !objects.is_empty() {
            own.read_objects(objects)?;
        }
        Ok(own)
    }

    /// One of those *objects*, each with its number.
    #[cfg(test)]
    pub(crate) fn made(objects: Vec<Object>, settings: Settings) -> Self {
        let by_id = objects.iter().enumerate().map(|(at, own)| (own.id, at)).collect();
        let (name, media) = Default::default();
        Self { name, version: 0, data: Vec::new(), media, objects, by_id, settings }
    }

    fn read_objects(&mut self, place: Range<usize>) -> Result<(), String> {
        let read = match self.version {
            VERSION_1800 => bank_135::object,
            VERSION_117 => bank_172::object,
            other => return Err(format!("the objects of the version {other:#x} are not known")),
        };
        let mut all = Reader::new(&self.data[place.clone()]);
        for _ in 0..all.u32()? {
            let kind = all.u8()?;
            let size = all.u32()? as usize;
            let start = place.start + all.at;
            let mut inside = Reader::new(all.bytes(size)?);
            let id = inside.u32()?;
            let told = |why: String| format!("the object {id} of type {kind}: {why}");
            let Some(found) = read(kind, &mut inside).map_err(told)? else { continue };
            let body = start..start + size;
            // Of two with one number the later one is meant.
            match self.by_id.get(&id) {
                Some(&at) => self.objects[at] = Object { id, body, ..found },
                None => {
                    self.by_id.insert(id, self.objects.len());
                    self.objects.push(Object { id, body, ..found });
                }
            }
        }
        Ok(())
    }

    pub fn get(&self, id: u32) -> Option<&Object> {
        self.by_id.get(&id).map(|&at| &self.objects[at])
    }

    pub(crate) fn get_mut(&mut self, id: u32) -> Option<&mut Object> {
        self.by_id.get(&id).map(|&at| &mut self.objects[at])
    }

    pub(crate) fn body(&self, own: &Object) -> &[u8] {
        &self.data[own.body.clone()]
    }

    /// The sound file with that number, as far as the bank has it.
    pub fn media(&self, id: u32) -> Option<&[u8]> {
        self.data.get(self.media.get(&id)?.clone())
    }
}

impl Settings {
    /// The part STMG. Its readers: Anno1800.exe 0x144a0d7a0 (the value at 0x144a0dba6, how it follows a change
    /// 0x144a22140), Anno117.exe 0x145004590 (0x145004a5d, 0x144fdf400). The quietest is set at 0x1449f04a0 and
    /// 0x155fad390 and compared with every voice at 0x1449f4830 and 0x14505fc60. A switch that goes by a value:
    /// 0x144a25110 and 0x144fde130.
    ///
    /// How filters add up only Anno117.exe is told, first of all: 1 is the highest, 0 the sum. It is asked where the
    /// values come together, 0x14503691c, 0x145036aa9 and 0x14503544b, and the highest is found at 0x145060bdc.
    fn read(from: &mut Reader, version: u32) -> Result<Self, String> {
        let (is_highest, behind) = match version {
            VERSION_1800 => (false, 4),
            VERSION_117 => (from.u16()? == 1, 8),
            other => return Err(format!("the values of the version {other:#x} are not known")),
        };
        let quietest = Some(from.f32()?);
        from.skip(behind)?;
        // The times in which the states of a group change.
        for _ in 0..from.u32()? {
            from.skip(8)?;
            let changes = from.u32()? as usize;
            from.skip(12 * changes)?;
        }
        let count = 0..from.u32()?;
        let group = |_| {
            let (number, parameter) = (from.u32()?, from.u32()?);
            from.skip(1)?;
            let steps = from.list(|own| {
                let step = (own.f32()?, own.u32()?);
                own.skip(4)?; // the shape between two: none
                Ok(step)
            })?;
            Ok((number, Steps { parameter, steps }))
        };
        let follows = count.map(group).collect::<Result<_, String>>()?;
        let count = from.u32()?;
        let one = |_| {
            let (number, value) = (from.u32()?, from.f32()?);
            let ramp = Ramp::of(from.u32()?, [from.f32()?, from.f32()?]);
            Ok((number, Usual { value, ramp, built_in: from.u8()? }))
        };
        let values = (0..count).map(one).collect::<Result<_, String>>()?;
        Ok(Self { values, follows, quietest, is_highest })
    }
}

/// The object with that number; of two banks that have one the later is meant.
pub fn object<'a>(banks: &[&'a Bank], id: u32) -> Option<&'a Object> {
    banks.iter().rev().find_map(|own| own.get(id))
}

/// The curves of a node. *drives*: what the number of a property stands for in this version.
pub(crate) fn curves(
    from: &mut Reader,
    drives: impl Fn(u32) -> Drives,
) -> Result<Vec<Curve>, String> {
    let count = from.u16()?;
    let one = |_| {
        let parameter = from.u32()?;
        from.skip(2)?;
        let drives = drives(from.var()?);
        from.skip(4)?;
        let scaling = from.u8()?;
        let points = (0..from.u16()?).map(|_| point(from)).collect::<Result<_, _>>()?;
        Ok(Curve { parameter, drives, scaling, points, silent: UNTOLD })
    };
    (0..count).map(one).collect()
}

/// Which properties the states of a node change; that is told once more with each change.
pub(crate) fn skip_changed(from: &mut Reader) -> Result<(), String> {
    for _ in 0..from.var()? {
        from.var()?;
        from.skip(2)?;
    }
    Ok(())
}

/// The numbers of all changed properties stand before their values, in both versions.
pub(crate) fn added(
    from: &mut Reader,
    drives: impl Fn(u32) -> Drives,
) -> Result<Vec<Added>, String> {
    let numbers = (0..from.u16()?).map(|_| from.u16()).collect::<Result<Vec<_>, _>>()?;
    numbers.into_iter().map(|own| Ok((drives(own.into()), from.f32()?))).collect()
}

fn point(from: &mut Reader) -> Result<(f64, f64, u32), String> {
    Ok((from.f32()?, from.f32()?, from.u32()?))
}

/// The end of a container whose layers fade over with the values of the game.
pub(crate) fn blend(
    from: &mut Reader,
    own_curves: impl Fn(&mut Reader) -> Result<Vec<Curve>, String>,
) -> Result<What, String> {
    let children = from.list(Reader::u32)?;
    let mut acting: Vec<(u32, Vec<Curve>)> = Vec::new();
    for _ in 0..from.u32()? {
        from.skip(4)?;
        let curves = own_curves(from)?;
        let parameter = from.u32()?;
        from.skip(1)?;
        for _ in 0..from.u32()? {
            let child = from.u32()?;
            let points = from.list(point)?;
            let mut all = curves.clone();
            if !points.is_empty() {
                all.push(Curve {
                    parameter,
                    drives: Drives::Fade,
                    scaling: 0,
                    points,
                    silent: UNTOLD,
                });
            }
            match acting.iter_mut().find(|own| own.0 == child) {
                Some(own) => own.1.extend(all),
                None => acting.push((child, all)),
            }
        }
    }
    from.skip(1)?;
    Ok(What::Blend { children, curves: acting })
}

/// Where the node is in the world, and more that is not used here; both versions have it so. None: where the one above
/// it is; else whether it is less loud further away.
pub(crate) fn place(from: &mut Reader) -> Result<(Option<Placing>, Sends), String> {
    let place = from.u8()?;
    let mut own = Placing { panning: place >> 2 & 3, ..Placing::default() };
    if place & 3 == 3 {
        let how = from.u8()?;
        own.by_place = how & 3;
        own.fades = how & 8 != 0;
        own.around = match place >> 5 & 3 {
            0 => Around::Object,
            1 => Around::OnObject,
            2 => Around::OnEar,
            _ => return Err("it has a place of a kind that is not known".into()),
        };
        if own.around != Around::Object {
            own.path = Some(path(from)?);
        }
    }
    let flags = from.u8()?;
    let mut sends = Sends { is_own: flags & 4 != 0, ..Sends::default() };
    if flags & 8 != 0 {
        sends.buses = [from.u32()?, from.u32()?, from.u32()?, from.u32()?];
    }
    from.skip(4)?;
    Ok(((place & 1 != 0).then_some(own), sends))
}

fn path(from: &mut Reader) -> Result<Path, String> {
    let (mode, change) = (from.u8()?, from.i32()?);
    let point =
        |from: &mut Reader| Ok::<_, String>(([from.f32()?, from.f32()?, from.f32()?], from.i32()?));
    let points = (0..from.u32()?).map(|_| point(from)).collect::<Result<_, _>>()?;
    let count = from.u32()?;
    let lists =
        (0..count).map(|_| Ok((from.u32()?, from.u32()?))).collect::<Result<_, String>>()?;
    let spread = |_| Ok([from.f32()?, from.f32()?, from.f32()?]);
    let spreads = (0..count).map(spread).collect::<Result<_, String>>()?;
    Ok(Path { mode, change, points, lists, spreads })
}

impl Reach {
    /// *place*: what `place` read.
    pub(crate) fn of(place: Option<&Placing>, props: &Props) -> Self {
        let by = props.get(Prop::Attenuation).map_or(Self::Everywhere, |own| Self::By(own as u32));
        match place {
            None => Self::Inherited,
            Some(own) if own.fades => by,
            Some(_) => Self::Everywhere,
        }
    }
}

/// The rest of a mixing bus up to its curves: where it is, what it lowers while it sounds and its effects of so many
/// bytes, with *more* behind them.
pub(crate) fn skip_bus(from: &mut Reader, effect: usize, more: usize) -> Result<Crowd, String> {
    let (_, crowd, effects) = bus(from)?;
    if effects > 0 {
        from.skip(1 + effect * usize::from(effects))?;
    }
    from.skip(more)?;
    Ok(crowd)
}

/// The same up to its effects: where copies of all that goes through it go, its limit and how many effects it has.
pub(crate) fn bus(from: &mut Reader) -> Result<(Sends, Crowd, u8), String> {
    let (_, sends) = place(from)?;
    let crowd = Crowd::of_bus(from)?;
    from.skip(13)?;
    let lowered = from.u32()? as usize;
    from.skip(18 * lowered)?;
    Ok((sends, crowd, from.u8()?))
}

/// An effect of Anno 1800: which one, and its settings. What values of the game change of those while it plays is not
/// read: the two equalisers that echoes go through have nothing of it.
pub(crate) fn effect(from: &mut Reader) -> Result<What, String> {
    let (plugin, size) = (from.u32()?, from.u32()? as usize);
    let mut own = Reader::new(from.bytes(size)?);
    let is_known = plugin == EQUALISER;
    let effect = is_known.then(|| Equaliser::read(&mut own)).transpose()?;
    Ok(What::Effect(effect))
}

/// The cone and the curves by distance: each of the *uses* has one, or -1 for none.
pub(crate) fn attenuation(from: &mut Reader, uses: &[Drives]) -> Result<What, String> {
    let mut cone = None;
    if from.u8()? & 1 != 0 {
        let angles = [from.f32()?, from.f32()?];
        cone = Some(Cone { angles, outside: from.f32()?, takes: [from.f32()?, from.f32()?] });
    }
    let numbers = from.bytes(uses.len())?.to_vec();
    let count = from.u8()?;
    let one = |_| {
        let scaling = from.u8()?;
        let points = (0..from.u16()?).map(|_| point(from)).collect::<Result<_, _>>()?;
        Ok::<_, String>(Curve {
            parameter: 0,
            drives: Drives::Other,
            scaling,
            points,
            silent: UNTOLD,
        })
    };
    let all = (0..count).map(one).collect::<Result<Vec<_>, _>>()?;
    let used = uses.iter().zip(numbers).filter(|own| *own.0 != Drives::Other);
    let used = used
        .filter_map(|(&drives, at)| Some(Curve { drives, ..all.get(usize::from(at))?.clone() }));
    Ok(What::Attenuation(used.collect(), cone))
}

/// The settings of a source that is a plugin; the seconds of the one that plays nothing.
pub(crate) fn silence(from: &mut Reader, plugin: u32) -> Result<Option<f64>, String> {
    if plugin == 0 || plugin & 0xf != 2 {
        return Ok(None);
    }
    let size = from.u32()? as usize;
    let mut own = Reader::new(from.bytes(size)?);
    if plugin == SILENCE && size >= 4 { own.f32().map(Some) } else { Ok(None) }
}

/// How a container goes through its sounds, up to its playlist.
pub(crate) fn turns(from: &mut Reader) -> Result<Turns, String> {
    Ok(Turns {
        loops: from.u16()?,
        loops_range: [from.i16()?, from.i16()?],
        transition: from.f32()?,
        transition_range: [from.f32()?, from.f32()?],
        avoid_repeat: from.u16()?,
        transition_mode: from.u8()?,
        random_mode: from.u8()?,
        mode: from.u8()?,
        flags: from.u8()?,
        playlist: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_that_is_none_gives_nothing() {
        let known = [
            Numbered { number: 3, prop: Prop::Pitch, whole: false },
            Numbered { number: 4, prop: Prop::Probability, whole: false },
            Numbered { number: 9, prop: Prop::Loop, whole: true },
        ];
        let read = |all: [u32; 3]| {
            Unsaid::read(-99.0, &known, |numbers| {
                assert_eq!(numbers, [3, 4, 9]);
                Ok(all.to_vec())
            })
        };
        let half = 50.0_f32.to_bits();
        assert_eq!(
            read([0, half, 2]),
            Ok(Unsaid {
                chance: 50.0,
                loops: 2,
                silent: -99.0,
                share: None,
                stretch: None,
                ranks: [None; 2]
            })
        );
        assert!(read([half, half, 2]).is_err());
    }

    #[test]
    fn what_a_distance_does_can_have_a_cone() {
        let floats =
            |all: &[f32]| all.iter().flat_map(|own| own.to_le_bytes()).collect::<Vec<u8>>();
        // Two uses, of which the second has no curve; one curve with one point.
        let curves =
            [&[0, 255, 1, 2, 1, 0][..], &floats(&[50.0, -9.0]), &4_u32.to_le_bytes()].concat();
        let read = |all: Vec<u8>| {
            let mut from = Reader::new(&all);
            let Ok(What::Attenuation(own, cone)) =
                attenuation(&mut from, &[Drives::Volume, Drives::Width])
            else {
                panic!("not read")
            };
            assert_eq!(
                (own.len(), own[0].drives, &own[0].points[..]),
                (1, Drives::Volume, &[(50.0, -9.0, 4)][..])
            );
            assert!(from.u8().is_err(), "all of it is read");
            cone
        };
        assert_eq!(read([&[0][..], &curves].concat()), None);
        let cone = read([&[1][..], &floats(&[115.0, 250.0, -12.0, 20.0, 0.0]), &curves].concat());
        assert_eq!(cone, Some(Cone { angles: [115.0, 250.0], outside: -12.0, takes: [20.0, 0.0] }));
    }
}
