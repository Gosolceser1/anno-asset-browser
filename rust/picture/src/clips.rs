//! Which clips somebody shows at a moment, how far into each and how much of it: the twin of
//! rdm_skin.sequence_pose and clip_crossfade.layers, which say where their rules come from. The
//! sums stay in Python's order, so that both give the same numbers to the last digit.

const SAME: f64 = 0.0005; // clip_crossfade._SAME_MS

/// The number of a clip, the seconds into it and its share.
pub type Layer = (f64, f64, f64);

/// Python's remainder: it has the sign of *b*.
fn remainder(a: f64, b: f64) -> f64 {
    let rest = a % b;
    if rest != 0.0 && (rest < 0.0) != (b < 0.0) { rest + b } else { rest }
}

/// Adds up like Python's sum() since 3.12: what each step rounds off is kept and added at the end.
#[derive(Default)]
struct Sum {
    total: f64,
    lost: f64,
}

impl Sum {
    fn add(&mut self, value: f64) {
        let next = self.total + value;
        self.lost += if self.total.abs() >= value.abs() {
            (self.total - next) + value
        } else {
            (value - next) + self.total
        };
        self.total = next;
    }

    fn value(&self) -> f64 {
        self.total + self.lost
    }
}

/// Python's sum() of *values*.
pub fn added(values: impl Iterator<Item = f64>) -> f64 {
    let mut sum = Sum::default();
    values.for_each(|value| sum.add(value));
    sum.value()
}

/// rdm_skin.clip_time.
fn clip_time(local: f64, duration: f64, loops: f64) -> f64 {
    if duration <= 0.0 {
        0.0
    } else if loops == 0.0 || local / duration < loops {
        remainder(local, duration)
    } else {
        duration
    }
}

/// A clip that a sequence plays from *start* to *end*; *loops* None: it stands at its beginning.
pub struct Window {
    pub clip: u32,
    pub duration: f64,
    pub start: f64,
    pub end: f64,
    pub scale: f64,
    pub loops: Option<f64>,
    pub inside: Option<usize>, // the sequence that plays in it instead
}

impl Window {
    fn endless(&self) -> bool {
        self.inside.is_none() && self.loops == Some(0.0) && self.start == 0.0
    }
}

/// Only windows whose scale is not 0; *clip* is shown when there is none.
pub struct Sequence {
    pub clip: u32,
    pub speed: f64,
    pub length: f64,
    pub looped: bool,
    pub alone: bool,
    pub windows: Vec<Window>,
}

/// One play of an actor's record: from *since* on he is in *sequence* (its number in the CFG),
/// which plays as *plays*. *once*: after so many seconds it has ended; None: it repeats.
pub struct Step {
    pub start: f64,
    pub since: f64,
    pub sequence: i64,
    pub plays: usize,
    pub once: Option<f64>,
}

/// What an actor plays one after the other, seen up to *length* and then again from *lead*.
pub struct Record {
    pub steps: Vec<Step>,
    pub length: f64,
    pub lead: f64,
    pub blend: f64,
    pub floor: f64,
}

/// The clip that *sequences*[*number*] shows *elapsed* seconds in, and the seconds into it.
/// None when sequences play each other in a ring.
pub fn sequence_pose(sequences: &[Sequence], number: usize, elapsed: f64) -> Option<(u32, f64)> {
    let (mut number, mut elapsed) = (number, elapsed);
    for _ in 0..=sequences.len() {
        let sequence = sequences.get(number)?;
        match shown(sequence, elapsed) {
            Shown::Clip(clip, at) => return Some((clip, at)),
            Shown::Inside(inside, seconds) => (number, elapsed) = (inside, seconds),
        }
    }
    None
}

enum Shown {
    Clip(u32, f64),
    Inside(usize, f64),
}

fn shown(sequence: &Sequence, elapsed: f64) -> Shown {
    let Some(first) = sequence.windows.first() else {
        return Shown::Clip(sequence.clip, 0.0);
    };
    let mut t = elapsed.max(0.0) * sequence.speed;
    if sequence.alone {
        return Shown::Clip(first.clip, clip_time(t / first.scale, first.duration, 0.0));
    }
    let (unwrapped, length, looped) = (t, sequence.length, sequence.looped);
    if length > 0.0 {
        t = if looped { t % length } else { t.min(length) };
    }
    let mut live: Option<&Window> = None; // the later start wins, and the later of two equal ones
    for window in &sequence.windows {
        let mut end = if looped && window.endless() { 0.0 } else { window.end };
        if end <= 0.0 {
            end = if length > 0.0 { length } else { f64::INFINITY };
        }
        if t >= window.start
            && (t < end || (!looped && end >= length))
            && live.is_none_or(|known| window.start >= known.start)
        {
            live = Some(window);
        }
    }
    let window = match live {
        Some(window) => window,
        None => {
            // Between windows it keeps the clip it last started, before the first its beginning.
            let mut started: Option<&Window> = None;
            let mut earliest = first;
            for window in &sequence.windows {
                if window.start <= t && started.is_none_or(|known| window.start > known.start) {
                    started = Some(window);
                }
                if window.start < earliest.start {
                    earliest = window;
                }
            }
            match started {
                Some(window) => window,
                None => return Shown::Clip(earliest.clip, 0.0),
            }
        }
    };
    if let Some(inside) = window.inside {
        return Shown::Inside(inside, t - window.start);
    }
    let Some(loops) = window.loops else {
        return Shown::Clip(window.clip, 0.0);
    };
    if looped && window.endless() {
        return Shown::Clip(window.clip, clip_time(unwrapped / window.scale, window.duration, 0.0));
    }
    let loops = if loops == 0.0 && !looped { 1.0 } else { loops };
    Shown::Clip(window.clip, clip_time((t - window.start) / window.scale, window.duration, loops))
}

/// A step, when it began and the seconds it has played.
pub type Play = (usize, f64, f64);

impl Record {
    /// Put what is shown *elapsed* seconds in into *layers*, the newest first; shares sum to 1.
    /// *recent* is room to work in. None when the record cannot be played.
    pub fn layers(
        &self,
        sequences: &[Sequence],
        elapsed: f64,
        recent: &mut Vec<Play>,
        layers: &mut Vec<Layer>,
    ) -> Option<()> {
        layers.clear();
        self.plays(elapsed, recent)?;
        let mut sum = Sum::default();
        for place in 0..recent.len() {
            let weight = self.weight(recent, place, elapsed);
            sum.add(weight);
            if weight > 0.0 {
                let (step, _began, local) = recent[place];
                let (clip, at) = sequence_pose(sequences, self.steps[step].plays, local.max(0.0))?;
                layers.push((clip as f64, at, weight));
            }
        }
        let total = sum.value();
        if total > 0.0 {
            layers.iter_mut().for_each(|layer| layer.2 /= total);
        } else {
            let (step, _began, local) = recent[0];
            let (clip, at) = sequence_pose(sequences, self.steps[step].plays, local.max(0.0))?;
            layers.push((clip as f64, at, 1.0));
        }
        Some(())
    }

    /// clip_crossfade._plays, up to the first one that began before the blend.
    fn plays(&self, elapsed: f64, recent: &mut Vec<Play>) -> Option<()> {
        recent.clear();
        let (steps, last) = (&self.steps, self.steps.len().checked_sub(1)?);
        let at = if elapsed < self.length || self.length <= self.lead {
            elapsed
        } else {
            self.lead + (elapsed - self.lead) % (self.length - self.lead)
        };
        let period = self.length - self.lead;
        let mut passes =
            if period > 0.0 { ((elapsed - at) / period).round_ties_even() } else { 0.0 };
        let mut index = steps.partition_point(|step| step.start <= at).saturating_sub(1);
        let mut idle = 0;
        loop {
            let step = &steps[index];
            let offset = passes * period;
            if passes != 0.0 && step.since < self.lead {
                // The record's repeated part opens in the middle of this one.
                if steps[last].sequence == step.sequence {
                    index = last;
                    passes = if steps[last].since >= self.lead { passes - 1.0 } else { 0.0 };
                    idle += 1;
                    if idle > steps.len() + 1 {
                        return None;
                    }
                    continue;
                }
                recent.push((index, offset + self.lead, elapsed - offset - step.since));
                index = last;
                passes -= 1.0;
            } else {
                recent.push((index, offset + step.since, elapsed - offset - step.since));
                let since = step.since;
                while index > 0 && steps[index - 1].since == since {
                    index -= 1; // one play, cut where it was hidden
                }
                if passes != 0.0 && (index == 0 || since <= self.lead) {
                    index = last;
                    passes -= 1.0;
                } else if index == 0 {
                    return Some(());
                } else {
                    index -= 1;
                }
            }
            idle = 0;
            let &(_, began, _) = recent.last()?;
            if elapsed - began >= self.blend {
                return Some(());
            }
        }
    }

    /// clip_crossfade._weight.
    fn weight(&self, recent: &[Play], place: usize, elapsed: f64) -> f64 {
        if self.blend <= 0.0 {
            return if place > 0 { 0.0 } else { 1.0 };
        }
        let (step, began, _) = recent[place];
        let risen =
            |until: f64| (self.floor + (1.0 - self.floor) * (until - began) / self.blend).min(1.0);
        if place == 0 {
            return risen(elapsed);
        }
        let replaced = recent[place - 1].1;
        let gone = (elapsed - replaced) / self.blend;
        let ended =
            self.steps[step].once.is_some_and(|once| (replaced - began - once).abs() <= SAME);
        if gone >= 1.0 || ended {
            return 0.0;
        }
        let had = risen(replaced);
        had + (self.floor - had) * gone
    }
}
