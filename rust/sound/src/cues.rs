//! The sounds that sequences begin, each at its moment of the picture (both games).
//!
//! An element of the type 3 in the track of a sequence begins the sound asset with its GUID at its time. Looped, or if
//! the asset itself is, it sounds until the sequence stops; else once in every pass. The clock is that of the picture.
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use anno_files::game::Which;
use anno_files::sequence::{Script, Sequence, Sounded};

use crate::clip::Frame;
use crate::ear::Ears;
use crate::mixer::{Makes, Mixer};
use crate::player::Feed;
use crate::speakers::{Speakers, Wide};

/// When a sequence begins one sound.
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub cfg: String,
    pub guid: i64,
    /// Seconds of its sequence.
    pub start: f64,
    pub is_looped: bool,
    /// Those of the whole sequence.
    pub length: f64,
    pub repeats: bool,
    pub speed: f64,
    /// When one that is looped stops; None: with the picture.
    pub end: Option<f64>,
    /// How much of the beginning is played only once.
    pub lead: f64,
    /// The person who makes it, a number of the caller's: they are silent while they are at home.
    pub who: Option<usize>,
}

/// Somebody at an object: their .cfg, its sequences, and what they do one after the other.
pub struct Acting {
    pub cfg: String,
    pub sequences: Vec<Sequence>,
    pub script: Script,
    pub who: usize,
}

impl Cue {
    /// One that begins with *sequence*, or at *start* of it.
    pub fn of(
        cfg: &str,
        sequence: Option<&Sequence>,
        guid: i64,
        start: f64,
        is_looped: bool,
    ) -> Self {
        Self {
            cfg: cfg.to_owned(),
            guid,
            start,
            is_looped,
            length: sequence.map_or(0.0, |own| own.length),
            repeats: sequence.is_none_or(|own| own.is_looped),
            speed: sequence.map_or(1.0, |own| own.speed),
            end: None,
            lead: 0.0,
            who: None,
        }
    }

    /// Where its sequence is after so many seconds of the picture.
    fn place(&self, seconds: f64) -> f64 {
        let own = seconds * self.speed;
        let period = self.length - self.lead;
        if self.length <= 0.0 || own < self.length || self.repeats && period <= 0.0 {
            own
        } else if self.repeats {
            self.lead + (own - self.lead).rem_euclid(period)
        } else {
            self.length
        }
    }

    /// The seconds of the picture from *from* to before *to* in which its sequence comes to *mark*.
    fn crossings(&self, mark: f64, [from, to]: [f64; 2]) -> Vec<f64> {
        let (from, to) = (from * self.speed, to * self.speed);
        let period = self.length - self.lead;
        if self.length <= 0.0 || !self.repeats || mark < self.lead || period <= 0.0 {
            return if from <= mark && mark < to { vec![mark / self.speed] } else { vec![] };
        }
        let first = ((from - mark) / period).floor().max(0.0);
        let all = (0..).map(|turn| mark + (first + f64::from(turn)) * period);
        let all = all.take_while(|&at| at < to).filter(|&at| at >= from);
        all.map(|at| at / self.speed).collect()
    }
}

/// The second of its sequence in which a sound begins. Anno 1800 begins a looped one with the sequence, whatever its
/// time says (0x141dbcd15; the clock leaves it out at 0x141dbc086). What Anno 117 does with its time is UNKNOWN.
fn begins(own: &Sounded, which: Which) -> f64 {
    if own.is_looped && which == Which::Anno1800 { 0.0 } else { own.start }
}

/// The cues of the sequence that a file plays.
pub fn of_sequence(cfg: &str, own: &Sequence, which: Which) -> Vec<Cue> {
    own.sounds
        .iter()
        .map(|one| Cue::of(cfg, Some(own), one.guid, begins(one, which), one.is_looped))
        .collect()
}

/// Those of somebody who plays several one after the other. A sequence runs on through what they do between two.
pub fn of_script(own: &Acting, which: Which) -> Vec<Cue> {
    let (length, lead) = (own.script.length, own.script.lead);
    let mut cues = Vec::new();
    for run in &own.script.runs {
        let Some(sequence) = own.sequences.iter().find(|one| one.id == run.sequence) else {
            continue;
        };
        let period = sequence.length / sequence.speed;
        for sound in &sequence.sounds {
            let mut first = run.since + begins(sound, which) / sequence.speed;
            let mut add = |start: f64, end: f64| {
                let own_cue = Cue::of(&own.cfg, None, sound.guid, start, sound.is_looped);
                let (end, who) = (Some(end), Some(own.who));
                cues.push(Cue { length, lead, end, who, ..own_cue });
            };
            if sound.is_looped {
                first = first.max(run.start);
                if first >= run.end {
                    continue;
                }
                if first < lead && lead < run.end {
                    // What sounds on from the lead begins again with every repeat.
                    add(first, lead);
                    first = lead;
                }
                add(first, run.end);
                continue;
            }
            let repeats = period > 0.0 && sequence.is_looped;
            if repeats {
                first += ((run.start - first) / period).ceil().max(0.0) * period;
            } else if first < run.start {
                continue;
            }
            let mut passes = 0;
            while first + f64::from(passes) * period < run.end {
                add(first + f64::from(passes) * period, run.end);
                passes += 1;
                if !repeats {
                    break;
                }
            }
        }
    }
    cues
}

/// Which cues begin and stop in a stretch of the picture.
struct Schedule {
    /// Each with whether it sounds until it is stopped.
    cues: Vec<(Cue, bool)>,
    running: HashSet<usize>,
}

impl Schedule {
    /// Those that already sound when the picture begins at that second.
    fn begin_again(&mut self, seconds: f64) -> Vec<usize> {
        let sounds = |cue: &Cue| match cue.end {
            None => cue.start < seconds * cue.speed,
            Some(end) => {
                (cue.start..end).contains(&cue.place(seconds)) && cue.start < cue.place(seconds)
            }
        };
        let all = self.cues.iter().enumerate();
        let own = all.filter(|(_, (cue, is_looped))| *is_looped && sounds(cue)).map(|own| own.0);
        let own: Vec<usize> = own.collect();
        self.running = own.iter().copied().collect();
        own
    }

    /// The second, the cue, and whether it begins, in their order.
    fn between(&mut self, span: [f64; 2]) -> Vec<(f64, usize, bool)> {
        let mut marks = Vec::new();
        for (number, (cue, is_looped)) in self.cues.iter().enumerate() {
            marks.extend(cue.crossings(cue.start, span).into_iter().map(|at| (at, number, true)));
            if let Some(end) = cue.end.filter(|_| *is_looped) {
                marks.extend(cue.crossings(end, span).into_iter().map(|at| (at, number, false)));
            }
        }
        marks.sort_by(|one, other| one.0.total_cmp(&other.0).then(one.2.cmp(&other.2)));
        marks.retain(|&(_, number, begins)| match (self.cues[number].1, begins) {
            (false, _) => true,
            (true, true) => self.running.insert(number),
            (true, false) => self.running.remove(&number),
        });
        marks
    }
}

/// Where the picture is, for the thread of the sound.
pub struct Clock(Mutex<Shown>);

#[derive(Clone)]
struct Shown {
    seconds: f64,
    when: Instant,
    speed: f64,
    /// Who is at home.
    gone: Arc<HashSet<usize>>,
    /// Who is not seen, because the camera is too far away.
    unseen: Arc<HashSet<usize>>,
}

impl Default for Clock {
    fn default() -> Self {
        let (gone, unseen) = Default::default();
        Self(Mutex::new(Shown { seconds: 0.0, when: Instant::now(), speed: 1.0, gone, unseen }))
    }
}

impl Clock {
    /// The picture is at that second now and runs so many times as fast as a clock.
    pub fn shows(&self, seconds: f64, speed: f64, gone: Arc<HashSet<usize>>) {
        let mut own = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        (own.seconds, own.when, own.speed, own.gone) = (seconds, Instant::now(), speed, gone);
    }

    /// Who is not seen makes no new sound; what they have begun goes on. Anno 1800 0x140d55e08 leaves out whoever's
    /// opacity is 0, and with them the start of their sound (0x140ed74a9); Anno 117 0x143723b24, 0x143c30f3d.
    pub fn hides(&self, unseen: Arc<HashSet<usize>>) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).unseen = unseen;
    }

    fn is_unseen(&self, who: usize) -> bool {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).unseen.contains(&who)
    }

    /// The second that is seen so many seconds from now, how fast it runs, and who is at home.
    fn ahead(&self, wait: f64) -> (f64, f64, Arc<HashSet<usize>>) {
        let own = self.0.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let since = own.when.elapsed().as_secs_f64() + wait;
        ((own.seconds + since * own.speed).max(0.0), own.speed, own.gone)
    }
}

/// Puts the cues on a mixer in step with the picture. What is mixed now is heard only when what waits before it was
/// played, so each block is asked which stretch of the picture will be seen then.
pub struct CueFeed {
    mixer: Mixer,
    schedule: Schedule,
    events: HashMap<(i64, String), Makes>,
    clock: Arc<Clock>,
    /// The second of the picture that what waits reaches.
    next: Option<f64>,
    speed: f64,
    gone: Arc<HashSet<usize>>,
}

/// If what waits is this far from the picture it is made anew: up to about so much both are felt as one. The
/// viewer's choice.
const APART: f64 = 0.06;

impl CueFeed {
    /// *cues*: each with whether it sounds until it is stopped. *events*: by asset and .cfg.
    pub fn new(
        cues: Vec<(Cue, bool)>,
        events: HashMap<(i64, String), Makes>,
        clock: Arc<Clock>,
        ears: Ears,
    ) -> Self {
        Self {
            mixer: Mixer::new(vec![], ears),
            schedule: Schedule { cues, running: HashSet::new() },
            events,
            clock,
            next: None,
            speed: 1.0,
            gone: Arc::default(),
        }
    }

    fn start(&mut self, number: usize, at: f64) {
        let (cue, is_looped) = &self.schedule.cues[number];
        if cue.who.is_some_and(|who| self.gone.contains(&who) || self.clock.is_unseen(who)) {
            return;
        }
        if let Some(own) = self.events.get(&(cue.guid, cue.cfg.clone())) {
            self.mixer.start(number, own.clone(), *is_looped, at);
        }
    }
}

impl Feed for CueFeed {
    fn render(&mut self, count: usize, volume: f64) -> Vec<Frame> {
        self.mixer.render(count, volume)
    }

    fn plays_on(&mut self, on: Speakers) {
        self.mixer.plays_on(on);
    }

    fn wide(&mut self, count: usize, volume: f64) -> Vec<Wide> {
        self.mixer.wide(count, volume)
    }

    fn fits(&mut self, waiting: f64) -> bool {
        let (heard, speed, gone) = self.clock.ahead(waiting);
        // The picture brakes and runs on by and by: what waits stays as long as it is still in time.
        let is_near = |next: f64| (heard - next).abs() <= APART * speed.max(self.speed);
        self.next.is_some_and(is_near) && gone == self.gone
    }

    fn begin_again(&mut self) {
        let next;
        (next, self.speed, self.gone) = self.clock.ahead(0.0);
        self.next = Some(next);
        self.mixer.stop(None);
        for number in self.schedule.begin_again(next) {
            self.start(number, self.mixer.seconds());
        }
    }

    fn place(&mut self, waiting: f64, block: f64) {
        let from = self.next.unwrap_or(0.0);
        let (to, speed, _) = self.clock.ahead(waiting + block);
        let to = to.max(from);
        (self.next, self.speed) = (Some(to), speed);
        for (at, number, begins) in self.schedule.between([from, to]) {
            if begins {
                self.start(number, self.mixer.seconds() + (at - from) / (to - from) * block);
            } else {
                self.mixer.stop(Some(number));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anno_files::sequence::{Run, Sounded};

    fn cue(start: f64, length: f64) -> Cue {
        Cue { length, ..Cue::of("a.cfg", None, 1, start, false) }
    }

    #[test]
    fn a_cue_comes_once_in_every_pass() {
        let own = cue(1.0, 4.0);
        assert_eq!(own.crossings(own.start, [0.0, 10.0]), [1.0, 5.0, 9.0]);
        assert_eq!(own.crossings(own.start, [5.0, 9.0]), [5.0]);
        let slow = Cue { speed: 0.5, ..own.clone() };
        assert_eq!(slow.crossings(slow.start, [0.0, 11.0]), [2.0, 10.0]);
        let once = Cue { repeats: false, ..own.clone() };
        assert_eq!(once.crossings(once.start, [0.0, 99.0]), [1.0]);
        let late = Cue { lead: 2.0, ..own };
        assert_eq!(late.crossings(1.0, [0.0, 99.0]), [1.0]);
        assert_eq!(late.crossings(3.0, [0.0, 8.0]), [3.0, 5.0, 7.0]);
    }

    #[test]
    fn one_that_is_looped_begins_once() {
        let looped = Cue { end: Some(3.0), ..cue(1.0, 4.0) };
        let mut own = Schedule { cues: vec![(looped, true)], running: HashSet::new() };
        assert!(own.begin_again(0.5).is_empty());
        assert_eq!(own.between([0.5, 6.0]), [(1.0, 0, true), (3.0, 0, false), (5.0, 0, true)]);
        assert!(own.between([6.0, 6.5]).is_empty());
        assert_eq!(own.begin_again(6.0), [0]);
        let whole = cue(1.0, 4.0);
        let mut own = Schedule { cues: vec![(whole, true)], running: HashSet::new() };
        assert_eq!(own.between([0.0, 20.0]), [(1.0, 0, true)]);
    }

    #[test]
    fn what_waits_stays_while_the_picture_brakes() {
        let clock = Arc::new(Clock::default());
        let mut own = CueFeed::new(vec![], HashMap::new(), clock.clone(), Ears::default());
        clock.shows(5.0, 1.0, Arc::default());
        own.begin_again();
        own.place(0.0, 0.05);
        assert!(own.fits(0.05));
        clock.shows(5.0, 0.9, Arc::default());
        assert!(own.fits(0.05));
        // But not when the picture leaps, or somebody goes home.
        clock.shows(5.0, 0.9, Arc::new(HashSet::from([1])));
        assert!(!own.fits(0.05));
        clock.shows(9.0, 0.9, Arc::default());
        assert!(!own.fits(0.05));
    }

    #[test]
    fn a_script_has_the_sounds_of_its_runs() {
        let sound = |guid, start, is_looped| Sounded { guid, start, is_looped };
        let sequence = Sequence {
            id: 7,
            speed: 1.0,
            is_looped: true,
            length: 2.0,
            clips: vec![],
            raised: vec![],
            effects: vec![],
            sounds: vec![sound(1, 0.5, false), sound(2, 0.0, true), sound(3, 0.5, true)],
            dims: false,
        };
        let runs = vec![Run { start: 1.0, end: 6.0, sequence: 7, since: 0.0 }];
        let script = Script { runs, lead: 3.0, length: 6.0 };
        let acting = Acting { cfg: "a.cfg".into(), sequences: vec![sequence], script, who: 4 };
        let of =
            |which| of_script(&acting, which).into_iter().map(|own| (own.guid, own.start, own.end));
        let own: Vec<_> = of(Which::Anno117).collect();
        assert_eq!(own[..2], [(1, 2.5, Some(6.0)), (1, 4.5, Some(6.0))]);
        assert_eq!(own[2..4], [(2, 1.0, Some(3.0)), (2, 3.0, Some(6.0))]);
        // A looped one of Anno 1800 does not wait for its time.
        let first = |which| of_sequence("a.cfg", &acting.sequences[0], which)[2].start;
        assert_eq!([Which::Anno1800, Which::Anno117].map(first), [0.0, 0.5]);
    }
}
