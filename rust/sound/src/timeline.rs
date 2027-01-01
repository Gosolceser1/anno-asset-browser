//! When each sound of an event begins. It is worked out only as far as it is asked for, so that what never ends costs
//! nothing; a sound is decoded when it begins.
//!
//! Left out: the effects and the ducking of the buses, the sends, and the curves of a fade from one sound into the next,
//! which only overlap.
use std::sync::{Arc, Mutex, PoisonError};

use crate::bank::Path;
use crate::chance::{Engine, Turn};
use crate::clip::{Clip, Frame};
use crate::curves::{Curve, Drives};
use crate::ear::{Hearing, Stands};
use crate::filter::Chain;
use crate::limits::Life;
use crate::tree::{Item, Playback, Row, Turned, Voice, Wait};

/// How a container goes from one sound to the next (AkTransitionMode).
mod transition {
    pub const CROSSFADES: [u8; 2] = [1, 2];
    pub const DELAY: u8 = 3;
    pub const RATE: u8 = 5;
}

/// A sound without length must not keep a loop running in one place.
const SHORTEST: f64 = 0.01;

/// Gives the sound of a voice; None: it cannot be read, and that was told.
pub type Clips = Arc<dyn Fn(&Voice) -> Option<Clip> + Send + Sync>;

/// A sound that begins at that second.
#[derive(Clone)]
pub struct Placed {
    pub start: f64,
    pub frames: Arc<[Frame]>,
    pub is_mono: bool,
    /// How loud it is without what follows the camera.
    pub gain: f64,
    /// What its start drew of `Voice::takes`.
    pub drawn: [f64; 2],
    /// Where the path of its place begins, with what its start drew of the spreads: to the right, up and ahead.
    pub beside: [f64; 3],
    pub voice: Arc<Voice>,
    /// Its filters: each time that it goes round it goes on through the same ones.
    pub chain: Arc<Mutex<Chain>>,
    /// The start that it belongs to.
    pub life: Arc<Life>,
    /// Where the object is that it sounds on.
    pub place: Stands,
    /// How the switches above it let it come and go.
    pub levels: Vec<Arc<Level>>,
}

impl Placed {
    /// How loud the switches leave it at that second.
    pub fn level(&self, at: f64) -> f64 {
        self.levels.iter().map(|own| own.at(at)).product()
    }

    /// Whether a switch has let it go for good.
    pub fn is_gone(&self, at: f64) -> bool {
        self.levels.iter().any(|own| own.gone().is_some_and(|end| end <= at))
    }
}

/// What a switch plays comes and goes evenly (Anno1800.exe, the curve 4 at 0x144a6a86a and 0x144a6bd90).
#[derive(Debug, Default)]
pub struct Level {
    /// From when on it comes, and in how many seconds.
    comes: [f64; 2],
    goes: Mutex<Option<[f64; 2]>>,
}

impl Level {
    fn goes(&self) -> Option<[f64; 2]> {
        *self.goes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// When it is silent for good.
    fn gone(&self) -> Option<f64> {
        self.goes().map(|[from, seconds]| from + seconds)
    }

    fn at(&self, at: f64) -> f64 {
        let share = |[from, seconds]: [f64; 2]| {
            if at >= from + seconds { 1.0 } else { ((at - from) / seconds).max(0.0) }
        };
        share(self.comes) * (1.0 - self.goes().map_or(0.0, share))
    }
}

/// The object that an event plays on.
#[derive(Clone)]
pub struct Owner {
    pub name: String,
    pub place: Stands,
    pub hearing: Option<Arc<Hearing>>,
    /// How loud all of it is: 1 as the game has it. Only a show of the viewer wants something else.
    pub loud: f64,
}

impl Default for Owner {
    fn default() -> Self {
        Self { name: String::new(), place: Stands::default(), hearing: None, loud: 1.0 }
    }
}

/// What one play of an event draws with.
#[derive(Clone)]
struct Play {
    engine: Option<Arc<Engine>>,
    clips: Clips,
    owner: Owner,
    levels: Vec<Arc<Level>>,
}

impl Play {
    fn between(&self, range: [f64; 2]) -> f64 {
        self.engine.as_ref().map_or(range[0], |own| own.between(range))
    }

    fn sum(&self, ranges: &[[f64; 2]]) -> f64 {
        ranges.iter().map(|&own| self.between(own)).sum()
    }

    /// Where a path begins: its first point, and as far from it as is drawn, first to the right, then ahead, then up
    /// (Anno1800.exe 0x144a58c70). One whose points are the same stays there (0x144a58b82).
    fn beside(&self, own: &Path) -> [f64; 3] {
        let mut place = own.points.first().map_or([0.0; 3], |own| own.0);
        let [right, ahead, up] = own.spreads.first().copied().unwrap_or_default();
        for (axis, far) in [(0, right), (2, ahead), (1, up)] {
            place[axis] += self.between([-far, far]);
        }
        place
    }

    fn wait(&self, own: &Wait) -> f64 {
        (own.least + self.between(own.range)).max(0.0)
    }

    fn whole(&self, range: [i64; 2]) -> i64 {
        self.engine.as_ref().map_or(range[0], |own| own.whole(range))
    }

    /// Seconds that the camera adds to the time between two sounds.
    fn later(&self, curves: &[Curve]) -> f64 {
        let own = self.owner.hearing.as_ref().filter(|_| !curves.is_empty());
        own.map_or(0.0, |own| own.adds(curves, Drives::Transition, self.owner.place.now()))
    }
}

enum Track {
    Voice(VoiceTrack),
    Layer(Vec<Track>, f64),
    Row(Box<RowTrack>),
    Turned(Box<TurnedTrack>),
}

/// A switch. It looks which one is on as often as it is asked for more.
struct TurnedTrack {
    own: Arc<Turned>,
    start: f64,
    from: f64,
    /// So far it was asked.
    asked: f64,
    /// The switch that is on; None: it has not begun.
    on: Option<Option<u32>>,
    /// Each with the number of its node.
    now: Vec<(usize, Node)>,
    /// Those that are going.
    earlier: Vec<Node>,
}

/// What a node of a switch plays, and how it comes and goes.
struct Node {
    track: Track,
    play: Play,
    level: Arc<Level>,
}

/// The samples of a sound, and whether they are of one channel.
type Samples = (Arc<[Frame]>, bool);

struct VoiceTrack {
    voice: Arc<Voice>,
    start: f64,
    gain: f64,
    drawn: [f64; 2],
    beside: [f64; 3],
    chain: Arc<Mutex<Chain>>,
    life: Arc<Life>,
    cents: f64,
    /// 0: for ever.
    loops: i64,
    count: i64,
    /// The share of its length at which it begins.
    from: f64,
    /// The seconds of it that are left out by that.
    gone: f64,
    /// Its seconds and samples, when it has begun.
    sound: Option<(f64, Option<Samples>)>,
}

/// A container.
struct RowTrack {
    row: Arc<Row>,
    turn: Turn,
    least_rate: f64,
    next: f64,
    /// For the next one, `VoiceTrack::from`: only the first has it.
    from: f64,
    now: Option<(f64, Track)>,
    /// Those that still sound while a later one plays.
    earlier: Vec<Track>,
    last_end: f64,
}

impl Track {
    fn new(item: &Item, start: f64, play: &Play) -> Self {
        Self::from(item, start, 0.0, play)
    }

    /// *from*: the share of its length at which that begins which sounds first.
    fn from(item: &Item, start: f64, from: f64, play: &Play) -> Self {
        let many = |own: &[Item], start| {
            Self::Layer(own.iter().map(|own| Self::from(own, start, from, play)).collect(), start)
        };
        match item {
            Item::Voice(voice) => {
                let loops_range = voice.loops_range;
                let mut loops = voice.loops;
                let start = start + play.wait(&voice.wait);
                let volume = voice.volume + play.sum(&voice.volume_ranges);
                let cents = voice.pitch + play.sum(&voice.pitch_ranges);
                let path = voice.side.placing.path.as_ref();
                if loops_range != [0; 2] {
                    loops = (loops + play.whole(loops_range)).max(0);
                }
                Self::Voice(VoiceTrack {
                    voice: voice.clone(),
                    start,
                    gain: play.owner.loud * 10_f64.powf(volume / 20.0),
                    drawn: voice.takes.ranges.each_ref().map(|own| play.sum(own)),
                    beside: path.map_or([0.0; 3], |own| play.beside(own)),
                    chain: Arc::default(),
                    life: Arc::default(),
                    cents,
                    loops,
                    count: 0,
                    from,
                    gone: 0.0,
                    sound: None,
                })
            }
            Item::Row(row) => {
                // Without the numbers of the game nothing is left to chance (Library::prepare).
                let Some(engine) = &play.engine else { return Self::Layer(vec![], start) };
                let turn = Turn::new(engine, row, &play.owner.name);
                let next = start + play.wait(&row.wait);
                Self::Row(Box::new(RowTrack {
                    row: row.clone(),
                    turn,
                    least_rate: engine.numbers.least_rate,
                    next,
                    from,
                    now: None,
                    earlier: Vec::new(),
                    last_end: next,
                }))
            }
            Item::Turned(own) => Self::Turned(Box::new(TurnedTrack {
                own: own.clone(),
                start: start + play.wait(&own.wait),
                from,
                asked: start,
                on: None,
                now: Vec::new(),
                earlier: Vec::new(),
            })),
            Item::Layer(wait, own) => many(own, start + play.wait(wait)),
            Item::Chance(percent, own) => {
                let happens = play.engine.as_ref().is_some_and(|own| own.happens(*percent));
                many(if happens { std::slice::from_ref(own) } else { &[] }, start)
            }
            Item::Jumps(to, own) => {
                let share = (to.base + play.between(to.range)).clamp(0.0, 1.0);
                Self::from(own, start, share, play)
            }
            Item::Late(range, own) => {
                many(std::slice::from_ref(own), start + play.whole(*range) as f64 / 1000.0)
            }
        }
    }

    /// Add what begins before *until*.
    fn pull(&mut self, until: f64, play: &Play, out: &mut Vec<Placed>) {
        match self {
            Self::Voice(own) => own.pull(until, play, out),
            Self::Layer(own, _) => own.iter_mut().for_each(|own| own.pull(until, play, out)),
            Self::Row(own) => own.pull(until, play, out),
            Self::Turned(own) => own.pull(until, play, out),
        }
    }

    /// When it ends, once that is known.
    fn end(&self) -> Option<f64> {
        match self {
            Self::Voice(own) => {
                if let Some(at) = own.life.over() {
                    return Some(at);
                }
                let (seconds, _) = own.sound.as_ref().filter(|_| own.loops != 0)?;
                (own.count >= own.loops)
                    .then_some(own.start - own.gone + own.loops as f64 * seconds)
            }
            Self::Layer(own, start) if own.is_empty() => Some(*start),
            Self::Layer(own, _) => own
                .iter()
                .map(Self::end)
                .try_fold(f64::NEG_INFINITY, |last, own| Some(last.max(own?))),
            Self::Row(own) => {
                let is_over = own.turn.is_over && own.now.is_none() && own.earlier.is_empty();
                is_over.then_some(own.last_end)
            }
            // Another switch may be on at any time.
            Self::Turned(_) => None,
        }
    }

    /// It never ends, and nothing keeps its copies from becoming more and more.
    fn is_unlimited(&self) -> bool {
        match self {
            Self::Voice(own) => self.is_endless() && own.voice.groups.is_empty(),
            Self::Layer(own, _) => own.iter().any(Self::is_unlimited),
            Self::Row(own) => {
                let mut sounding = own.earlier.iter().chain(own.now.iter().map(|own| &own.1));
                sounding.any(Self::is_unlimited)
            }
            Self::Turned(_) => true,
        }
    }

    fn is_endless(&self) -> bool {
        match self {
            Self::Voice(own) => own.loops == 0 && own.life.over().is_none(),
            Self::Layer(own, _) => own.iter().any(Self::is_endless),
            Self::Row(own) => {
                let mut sounding = own.earlier.iter().chain(own.now.iter().map(|own| &own.1));
                own.turn.is_endless() || sounding.any(Self::is_endless)
            }
            Self::Turned(_) => true,
        }
    }
}

impl VoiceTrack {
    fn pull(&mut self, until: f64, play: &Play, out: &mut Vec<Placed>) {
        if self.start >= until || self.life.over().is_some() {
            return;
        }
        if self.sound.is_none() {
            let frames =
                (play.clips)(&self.voice).map(|own| (own.pitched(self.cents), own.is_mono));
            let seconds = frames
                .as_ref()
                .map_or(0.0, |own| own.0.len() as f64 / f64::from(crate::clip::RATE));
            if frames.is_none() {
                self.loops = 1;
            }
            let long = seconds.max(SHORTEST);
            // One that never ends has the length of a round, any other that of all its rounds.
            self.gone = self.from * long * self.loops.max(1) as f64;
            let gone = (self.gone / long) as i64;
            if self.loops == 0 && gone > 0 {
                self.gone = 0.0; // the end of the round is where it begins
            } else {
                self.count = gone;
            }
            self.sound = Some((long, frames));
        }
        let Some((seconds, frames)) = &self.sound else { return };
        while self.loops == 0 || self.count < self.loops {
            let begins = self.start - self.gone + self.count as f64 * seconds;
            let start = begins.max(self.start);
            if start >= until {
                return;
            }
            let left_out = ((start - begins) * f64::from(crate::clip::RATE)).round() as usize;
            let rest = |own: &Arc<[Frame]>| match left_out {
                0 => own.clone(),
                _ => own[left_out.min(own.len())..].into(),
            };
            out.extend(frames.clone().map(|(frames, is_mono)| Placed {
                start,
                frames: rest(&frames),
                is_mono,
                gain: self.gain,
                drawn: self.drawn,
                beside: self.beside,
                voice: self.voice.clone(),
                chain: self.chain.clone(),
                life: self.life.clone(),
                place: play.owner.place.clone(),
                levels: play.levels.clone(),
            }));
            self.count += 1;
        }
    }
}

impl RowTrack {
    fn pull(&mut self, until: f64, play: &Play, out: &mut Vec<Placed>) {
        for mut own in std::mem::take(&mut self.earlier) {
            own.pull(until, play, out);
            match own.end() {
                Some(end) => self.last_end = self.last_end.max(end),
                None => self.earlier.push(own),
            }
        }
        loop {
            if self.now.is_none() && !self.turn.is_over && self.next < until {
                let from = std::mem::take(&mut self.from);
                let track = |own| (self.next, Track::from(&own, self.next, from, play));
                self.now = self.turn.next().map(track);
            }
            let Some((start, own)) = &mut self.now else { return };
            let start = *start;
            own.pull(until, play, out);
            let end = own.end();
            let has_rate = self.row.turns.transition_mode == transition::RATE;
            // Without a limit the copies would become more and more: the game has one for all sounds, which is not here.
            if end.is_none() && (!has_rate || own.is_unlimited()) {
                return;
            }
            match (end, self.now.take()) {
                (Some(end), _) => self.last_end = self.last_end.max(end),
                (None, own) => self.earlier.extend(own.map(|own| own.1)),
            }
            if !self.turn.is_over {
                self.next = self.following(start, end.unwrap_or(start), play);
            }
        }
    }

    /// When the next one begins after one that began at *start* and ends at *end*.
    fn following(&self, start: f64, end: f64, play: &Play) -> f64 {
        let turns = &self.row.turns;
        // The banks have it in milliseconds.
        let time = || {
            let own = turns.transition + play.between(turns.transition_range);
            (own / 1000.0 + play.later(&self.row.live)).max(0.0)
        };
        let next = match turns.transition_mode {
            transition::RATE => return start + time().max(self.least_rate),
            transition::DELAY => end + time(),
            own if transition::CROSSFADES.contains(&own) => start.max(end - time()),
            _ => end,
        };
        next.max(start + SHORTEST)
    }
}

impl TurnedTrack {
    /// Anno1800.exe 0x144a6a640: those that the new switch does not play go, and those come that the old one did not. At
    /// first all of them begin at once (0x144a6aa10).
    fn pull(&mut self, until: f64, play: &Play, out: &mut Vec<Placed>) {
        if self.start >= until {
            return;
        }
        let at = self.asked.max(self.start);
        let hearing = play.owner.hearing.as_ref();
        let value = hearing
            .and_then(|own| own.value(self.own.steps.parameter, play.owner.place.now()))
            .unwrap_or(self.own.value);
        let (on, nodes) = self.own.at(value);
        if self.on != Some(on) {
            let is_first = self.on.replace(on).is_none();
            let mut kept = Vec::new();
            for (node, own) in std::mem::take(&mut self.now) {
                let fade = self.own.nodes[node].1;
                if fade.stays && nodes.contains(&node) {
                    kept.push((node, own));
                } else {
                    *own.level.goes.lock().unwrap_or_else(PoisonError::into_inner) =
                        Some([at, fade.out.max(SHORTEST)]);
                    self.earlier.push(own);
                }
            }
            self.now = kept;
            for &node in nodes {
                let (Some(item), fade) = &self.own.nodes[node] else { continue };
                if self.now.iter().any(|own| own.0 == node) {
                    continue;
                }
                let comes = [at, if is_first { 0.0 } else { fade.comes }];
                let level = Arc::new(Level { comes, goes: Mutex::default() });
                let mut play = play.clone();
                play.levels.push(level.clone());
                let track = Track::from(item, at, self.from, &play);
                self.now.push((node, Node { track, play, level }));
            }
            self.from = 0.0;
        }
        self.earlier.retain(|own| own.level.gone().is_none_or(|end| end > at));
        for own in self.now.iter_mut().map(|own| &mut own.1).chain(&mut self.earlier) {
            own.track.pull(until, &own.play, out);
        }
        self.asked = until;
    }
}

/// Gives what begins at that second; None: nothing now.
pub type Next = Box<dyn FnMut(f64) -> Option<Timeline> + Send>;

/// One play after the other, each of an event of its own.
struct Later {
    /// Seconds between the end of one and the next.
    delay: f64,
    next: Next,
    now: Option<Box<Timeline>>,
    /// From then on the next one may begin.
    ready: f64,
    /// So far it was asked.
    asked: f64,
}

impl Later {
    fn pull(&mut self, until: f64, out: &mut Vec<Placed>) {
        if let Some(own) = &mut self.now {
            out.extend(own.pull(until));
            let Some(end) = own.end().filter(|&end| end < until) else { return };
            (self.now, self.ready) = (None, end + self.delay);
        }
        let at = self.ready.max(self.asked);
        if at < until {
            self.now = (self.next)(at).map(Box::new);
            out.extend(self.now.iter_mut().flat_map(|own| own.pull(until)));
        }
        self.asked = until;
    }
}

/// One play of an event, or of one after the other.
pub struct Timeline {
    play: Play,
    tracks: Vec<Track>,
    later: Option<Later>,
}

impl Timeline {
    /// *engine*: None where nothing is left to chance.
    pub fn new(
        own: &Playback,
        start: f64,
        engine: Option<Arc<Engine>>,
        clips: Clips,
        owner: Owner,
    ) -> Self {
        let play = Play { engine, clips, owner, levels: vec![] };
        let tracks = own.items.iter().map(|(wait, own)| Track::new(own, start + wait, &play));
        let tracks = tracks.collect();
        Self { play, tracks, later: None }
    }

    /// What *next* gives each time that the one before it is over for *delay* seconds. It never ends.
    pub fn again(delay: f64, next: Next) -> Self {
        let clips: Clips = Arc::new(|_| None);
        let play = Play { engine: None, clips, owner: Owner::default(), levels: vec![] };
        let later = Later { delay, next, now: None, ready: 0.0, asked: 0.0 };
        Self { play, tracks: Vec::new(), later: Some(later) }
    }

    /// What begins before *until* and was not given yet.
    pub fn pull(&mut self, until: f64) -> Vec<Placed> {
        let mut out = Vec::new();
        self.tracks.iter_mut().for_each(|own| own.pull(until, &self.play, &mut out));
        self.later.iter_mut().for_each(|own| own.pull(until, &mut out));
        out
    }

    /// When all of it ends; None: that is not known yet, or never.
    pub fn end(&self) -> Option<f64> {
        if self.later.is_some() {
            return None;
        }
        let ends = self.tracks.iter().map(|own| own.end().filter(|_| !own.is_endless()));
        ends.reduce(|last, own| Some(last?.max(own?))).unwrap_or(Some(0.0))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::bank::{Fade, Jump, Steps};
    use crate::chance::tests::{numbers, row, voice};
    use crate::clip::RATE;

    /// From 50 on the second of two comes in two seconds, and the first goes in one; a third stays.
    #[test]
    fn a_switch_turns_while_it_plays() {
        let fade = |stays| Fade { stays, out: 1.0, comes: 2.0 };
        let [first, second, third] = [1, 2, 3].map(|id| {
            let Item::Voice(own) = voice(id) else { panic!() };
            Some(Item::Voice(Arc::new(Voice { loops: 0, ..(*own).clone() })))
        });
        let own = |value| Turned {
            id: 9,
            wait: Wait::default(),
            steps: Steps { parameter: 7, steps: vec![(0.0, 10), (50.0, 20)] },
            value,
            switches: vec![(10, vec![0, 2]), (20, vec![1, 2])],
            back: vec![],
            nodes: vec![
                (first.clone(), fade(false)),
                (second.clone(), fade(false)),
                (third.clone(), fade(true)),
            ],
        };
        let mut all = play(Item::Turned(Arc::new(own(0.0))));
        let ids = |own: &[Placed]| own.iter().map(|own| own.voice.id).collect::<Vec<_>>();
        let begun = all.pull(1.0);
        assert_eq!((ids(&begun), all.end()), (vec![1, 3], None));
        let Track::Turned(track) = &mut all.tracks[0] else { panic!() };
        track.own = Arc::new(own(60.0));
        let more = all.pull(2.0);
        assert_eq!(ids(&more), [3, 2, 1]);
        // Halfway the first is half gone, the second a quarter there, and the third as loud as ever.
        assert_eq!([&begun[0], &more[1], &begun[1]].map(|own| own.level(1.5)), [0.5, 0.25, 1.0]);
        assert!(begun[0].is_gone(2.0) && !begun[1].is_gone(2.0) && more[1].level(3.0) == 1.0);
        assert_eq!(ids(&all.pull(2.7)), [3, 2]);
    }

    /// Every sound is a second long.
    fn play(item: Item) -> Timeline {
        let engine = Arc::new(Engine::seeded(numbers(), 3));
        let own = Playback { items: vec![(0.5, item)], notes: vec![] };
        let clips: Clips = Arc::new(|_| Some(Clip::silence(1.0)));
        Timeline::new(&own, 0.0, Some(engine), clips, Owner::default())
    }

    fn starts(own: &mut Timeline, until: f64) -> Vec<f64> {
        own.pull(until).iter().map(|own| (own.start * 1000.0).round() / 1000.0).collect()
    }

    #[test]
    fn one_after_the_other() {
        let mut own = play(Item::Row(Arc::new(row(1, 8, 1, 3))));
        assert_eq!(starts(&mut own, 1.6), [0.5, 1.5]);
        assert_eq!((own.end(), starts(&mut own, 9.0)), (None, vec![2.5]));
        assert_eq!(own.end(), Some(3.5));
    }

    #[test]
    fn what_comes_again_waits_for_the_last_one() {
        // Each comes half a second after it was asked for and is a second long; nothing is there before 1.0.
        let next: Next = Box::new(|at| {
            let engine = Arc::new(Engine::seeded(numbers(), 3));
            let own = Playback { items: vec![(0.5, voice(1))], notes: vec![] };
            let clips: Clips = Arc::new(|_| Some(Clip::silence(1.0)));
            (at >= 1.0).then(|| Timeline::new(&own, at, Some(engine), clips, Owner::default()))
        });
        let mut own = Timeline::again(2.0, next);
        let blocks = (1..=100).map(|own| f64::from(own) / 10.0);
        let found: Vec<f64> = blocks.flat_map(|until| starts(&mut own, until)).collect();
        assert_eq!((found, own.end()), (vec![1.5, 5.0, 8.5], None));
    }

    #[test]
    fn a_rate_does_not_wait_for_the_end() {
        let mut turns = row(1, 8, 0, 2);
        (turns.turns.transition_mode, turns.turns.transition) = (transition::RATE, 250.0);
        let mut own = play(Item::Row(Arc::new(turns)));
        assert_eq!(starts(&mut own, 1.3), [0.5, 0.75, 1.0, 1.25]);
        let mut turns = row(1, 8, 0, 2);
        (turns.turns.transition_mode, turns.turns.transition) = (transition::DELAY, 250.0);
        assert_eq!(starts(&mut play(Item::Row(Arc::new(turns))), 3.1), [0.5, 1.75, 3.0]);
    }

    #[test]
    fn a_layer_ends_with_its_last_sound() {
        let late = Item::Late([2000, 2000], Box::new(voice(2)));
        let mut own = play(Item::Layer(Wait::default(), vec![voice(1), late]));
        assert_eq!(starts(&mut own, 9.0), [0.5, 2.5]);
        assert_eq!(own.end(), Some(3.5));
        assert_eq!(play(Item::Chance(0.0, Box::new(voice(1)))).end(), Some(0.5));
        assert_eq!(own.tracks.len() * RATE as usize, 48_000);
    }

    /// The start, the length in hundredths of a second, of what begins at that share.
    fn jumped(item: Item, share: f64) -> (Vec<(f64, usize)>, Option<f64>) {
        let to = Jump { is_share: true, base: share, range: [0.0; 2] };
        let mut own = play(Item::Jumps(to, Box::new(item)));
        let hundredth = RATE as usize / 100;
        let found = own.pull(3.0).into_iter().map(|own| (own.start, own.frames.len() / hundredth));
        let rounded = found.map(|own| ((own.0 * 1000.0).round() / 1000.0, own.1)).collect();
        (rounded, own.end().map(|own| (own * 1000.0).round() / 1000.0))
    }

    #[test]
    fn a_jump_leaves_out_the_first_part_once() {
        let looped = |loops| {
            let Item::Voice(own) = voice(1) else { unreachable!() };
            Item::Voice(Arc::new(Voice { loops, ..(*own).clone() }))
        };
        // Without an end: a share of one round, and then whole rounds.
        assert_eq!(
            jumped(looped(0), 0.75),
            (vec![(0.5, 25), (0.75, 100), (1.75, 100), (2.75, 100)], None)
        );
        assert_eq!(jumped(looped(0), 1.0).0[0], (0.5, 100));
        // Four rounds: a share of them all.
        assert_eq!(jumped(looped(4), 0.625), (vec![(0.5, 50), (1.0, 100)], Some(2.0)));
        // Of a row only what sounds at that moment, not the next one.
        let own = jumped(Item::Row(Arc::new(row(1, 8, 1, 3))), 0.75).0;
        assert_eq!(own, [(0.5, 25), (0.75, 100), (1.75, 100)]);
    }

    /// One sound that plays beside its object, up to that far from the first point.
    pub fn beside(point: [f64; 3], spread: [f64; 3], loops: i64) -> Timeline {
        let Item::Voice(own) = voice(1) else { unreachable!() };
        let mut own = Voice { loops, ..(*own).clone() };
        let points = vec![(point, 5000), (point, 0)];
        let path = Path { points, lists: vec![(0, 2)], spreads: vec![spread], ..Path::default() };
        let around = crate::bank::Around::OnObject;
        own.side.placing.path = Some(path);
        (own.side.placing.around, own.side.placing.by_place) = (around, 1);
        own.side.share = Some(100.0);
        play(Item::Voice(Arc::new(own)))
    }

    #[test]
    fn a_start_draws_its_place() {
        // The spreads are those to the right, ahead and up, the point is to the right, up and ahead.
        let found = beside([1.0, 2.0, 30.0], [4.0, 8.0, 0.0], 3).pull(9.0);
        assert_eq!(found.len(), 3);
        let [right, up, ahead] = found[0].beside;
        assert!((right - 1.0).abs() <= 4.0 && right != 1.0 && up == 2.0, "{right} {up}");
        assert!((ahead - 30.0).abs() <= 8.0 && ahead != 30.0, "{ahead}");
        assert!(found.iter().all(|own| own.beside == found[0].beside), "each round keeps it");
    }
}
