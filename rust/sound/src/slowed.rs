//! Sounds in a time that runs slower: they last longer and are as much deeper, as a film has them that is shown slowly.
//! The viewer's own, for its shows: no game slows a sound down.
use std::f64::consts::PI;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::clip::{Frame, RATE};
use crate::mixer::Mixer;
use crate::speakers::{Each, Wide};

/// After so many real seconds so many have gone in that time.
pub type Gone = Arc<dyn Fn(f64) -> f64 + Send + Sync>;

/// For so many samples it is taken as even.
const PART: usize = 120;
/// Hertz: nobody hears what is deeper, but a speaker would move.
const LOWEST: f64 = 25.0;
/// Between the samples of a sound that is slowed down there is nothing that it had: all above that share of what is left of
/// its tones is taken away, but not where time runs as always.
const TONES: f64 = 0.4;
/// When what is mixed next is heard so many seconds before or after what was mixed last, it is set anew.
const APART: f64 = 0.03;

/// How the time of all runs that have the same one.
#[derive(Clone, Default)]
pub struct Runs(Arc<Mutex<Option<(Gone, Instant)>>>);

impl Runs {
    /// Since that moment it runs so; None: as always.
    pub fn sets(&self, own: Option<(Gone, Instant)>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = own;
    }

    fn now(&self) -> Option<(Gone, Instant)> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// Takes away what is above some hertz, on all speakers.
#[derive(Clone, Copy, Default)]
struct Pole(Each);

impl Pole {
    fn low(&mut self, own: Each, share: f64) -> Each {
        std::array::from_fn(|side| {
            let more = (own[side] - self.0[side]) * share;
            let low = self.0[side] + more;
            self.0[side] = low + more;
            low
        })
    }
}

fn share(hertz: f64) -> f64 {
    let own = (PI * (hertz / f64::from(RATE)).min(0.49)).tan();
    own / (1.0 + own)
}

fn smooth(share: f64) -> f64 {
    let own = share.clamp(0.0, 1.0);
    own * own * (3.0 - 2.0 * own)
}

/// The curve through four samples, between the second and the third.
fn between(own: &[Each], share: f64) -> Each {
    std::array::from_fn(|side| {
        let [a, b, c, d] = [0, 1, 2, 3].map(|at| own[at][side]);
        let bent = share * (3.0 * (b - c) + d - a) + 2.0 * a - 5.0 * b + 4.0 * c - d;
        b + 0.5 * share * (c - a + share * bent)
    })
}

fn seconds(from: Instant, to: Instant) -> f64 {
    let (later, sooner) = (to.saturating_duration_since(from), from.saturating_duration_since(to));
    later.as_secs_f64() - sooner.as_secs_f64()
}

/// What a mixer plays, in such a time.
#[derive(Default)]
pub struct Slowed {
    runs: Runs,
    time: Option<(Gone, Instant)>,
    /// When the next block is heard.
    from: Option<Instant>,
    /// The samples of the mixer around the next one, and where that is among them.
    kept: Vec<Each>,
    at: f64,
    lows: [Pole; 4],
    deep: [Pole; 2],
}

impl Slowed {
    pub fn new(runs: &Runs) -> Self {
        Self { runs: runs.clone(), ..Self::default() }
    }

    /// The next block is heard then.
    pub fn place(&mut self, heard: Instant) {
        let follows = |own: &Instant| seconds(*own, heard).abs() <= APART;
        self.from = Some(self.from.filter(follows).unwrap_or(heard));
        self.time = self.runs.now();
    }

    /// So many seconds of its time go by between the begin of the next block and that moment.
    pub fn left(&self, at: Instant) -> f64 {
        let from = self.from.unwrap_or(at);
        let own = match &self.time {
            Some((gone, began)) => gone(seconds(*began, at)) - gone(seconds(*began, from)),
            None => seconds(from, at),
        };
        own.max(0.0)
    }

    /// For two speakers.
    pub fn render(&mut self, mixer: &mut Mixer, count: usize, volume: f64) -> Vec<Frame> {
        self.wide(mixer, count, volume).into_iter().map(|own| [own[0], own[1]]).collect()
    }

    /// For the speakers that *mixer* plays on.
    pub fn wide(&mut self, mixer: &mut Mixer, count: usize, volume: f64) -> Vec<Wide> {
        let from = self.from;
        let lasts = |count: usize| count as f64 / f64::from(RATE);
        self.from = from.map(|own| own + Duration::from_secs_f64(lasts(count)));
        if self.time.is_none() && self.kept.is_empty() {
            return mixer.wide(count, volume);
        }
        // Where each part of the block begins, in samples of the mixer.
        let parts = count.div_ceil(PART);
        let begins = |part: usize| (part * PART).min(count);
        let gone = |samples: usize| match (&self.time, from) {
            (Some((gone, began)), Some(from)) => gone(seconds(*began, from) + lasts(samples)),
            _ => lasts(samples),
        };
        let first = gone(0);
        let places: Vec<f64> =
            (0..=parts).map(|own| (gone(begins(own)) - first).max(0.0) * f64::from(RATE)).collect();
        if self.kept.is_empty() {
            (self.kept, self.at) = (vec![Each::default()], 1.0);
        }
        let ends = self.at + places[parts];
        let needs = (ends as usize + 3).saturating_sub(self.kept.len());
        if needs > 0 {
            self.kept.extend(mixer.wide(needs, volume).into_iter().map(|own| own.map(f64::from)));
        }
        let mut found = Vec::with_capacity(count);
        for part in 0..parts {
            let long = begins(part + 1) - begins(part);
            let pace = (places[part + 1] - places[part]) / long as f64;
            let (low, plain) = (share(TONES * f64::from(RATE) * pace), smooth((pace - 0.5) / 0.4));
            for number in 0..long {
                let at = self.at + places[part] + pace * number as f64;
                let own = between(&self.kept[at as usize - 1..], at.fract());
                let dull = self.lows.iter_mut().fold(own, |own, pole| pole.low(own, low));
                let own = std::array::from_fn(|side| dull[side] + (own[side] - dull[side]) * plain);
                let own = self.deep.iter_mut().fold(own, |own, pole| {
                    let deep = pole.low(own, share(LOWEST));
                    std::array::from_fn(|side| own[side] - deep[side])
                });
                found.push(own.map(|own| own.round() as i16));
            }
        }
        let over = ends as usize - 1;
        self.kept.drain(..over);
        self.at = ends - over as f64;
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chance::tests::voice;
    use crate::clip::Clip;
    use crate::ear::Ears;
    use crate::mixer::Makes;
    use crate::timeline::{Clips, Owner, Timeline};
    use crate::tree::Playback;

    const LOUD: f64 = 10_000.0;

    /// A tone of so many hertz that lasts so long.
    fn tone(hertz: f64, lasts: f64) -> Makes {
        let own = Playback { items: vec![(0.0, voice(1))], notes: vec![] };
        let wave =
            |at: usize| (LOUD * (2.0 * PI * hertz * at as f64 / f64::from(RATE)).sin()) as i16;
        let frames = (0..(lasts * f64::from(RATE)) as usize).map(|at| [wave(at); 2]).collect();
        let clip = Clip { rate: RATE, frames, is_mono: false };
        Arc::new(move |start| {
            let clip = clip.clone();
            let clips: Clips = Arc::new(move |_| Some(clip.clone()));
            Timeline::new(&own, start, None, clips, Owner::default())
        })
    }

    fn at_once(gone: Gone) -> (Slowed, Instant) {
        let (runs, now) = (Runs::default(), Instant::now());
        runs.sets(Some((gone, now)));
        let mut own = Slowed::new(&runs);
        own.place(now);
        (own, now)
    }

    /// How often it goes through nothing upwards, and how high it gets, in a second from *from* on.
    fn heard(own: &[Frame], from: f64) -> (usize, i16) {
        let from = (from * f64::from(RATE)) as usize;
        let own = &own[from..from + RATE as usize];
        let ups = own.windows(2).filter(|own| own[0][0] < 0 && own[1][0] >= 0).count();
        (ups, own.iter().map(|own| own[0]).max().unwrap())
    }

    fn renders(own: &mut Slowed, mixer: &mut Mixer, seconds: f64) -> Vec<Frame> {
        let blocks = (seconds * f64::from(RATE)) as usize / 2400;
        (0..blocks).flat_map(|_| own.render(mixer, 2400, 1.0)).collect()
    }

    #[test]
    fn a_tone_is_as_much_deeper_and_longer_as_time_is_slower() {
        for (pace, hertz) in [(1.0, 440.0), (0.5, 1000.0), (0.1, 4000.0), (0.015, 8000.0)] {
            let (mut own, _) = at_once(Arc::new(move |seconds| pace * seconds));
            let mut mixer = Mixer::new(vec![tone(hertz, 1.0)(0.0)], Ears::default());
            let found = renders(&mut own, &mut mixer, 2.0 + 1.0 / pace.max(0.5));
            let (ups, most) = heard(&found, 0.0);
            assert!((ups as f64 - pace * hertz).abs() <= 2.0, "{pace}: {ups}");
            let most = f64::from(most) / LOUD;
            assert!((0.4..1.15).contains(&most), "{pace}: {most}");
            if pace >= 0.5 {
                // It is over after its second, which lasts longer.
                assert!(heard(&found, 1.0 / pace + 0.2).1.abs() < 40, "{pace}");
            }
        }
    }

    #[test]
    fn as_always_it_is_what_the_mixer_plays() {
        let (mut own, _) = at_once(Arc::new(|seconds| seconds));
        let mixer = || Mixer::new(vec![tone(700.0, 1.0)(0.0)], Ears::default());
        let slowed = renders(&mut own, &mut mixer(), 0.5);
        let plain = mixer().render(slowed.len(), 1.0);
        let apart = slowed
            .iter()
            .zip(&plain)
            .skip(4800)
            .map(|(a, b)| (i32::from(a[0]) - i32::from(b[0])).abs());
        // Only what is too deep to be heard is taken away, which moves a tone a little.
        assert!(apart.max().unwrap() < 800);
        // And one without such a time is just that.
        let mut own = Slowed::default();
        assert_eq!(own.render(&mut mixer(), 2400, 1.0), plain[..2400]);
    }

    #[test]
    fn what_comes_in_slow_motion_comes_in_its_moment() {
        // From a second on it runs ten times slower, for two seconds.
        let gone =
            |own: f64| own.min(1.0) + 0.1 * (own - 1.0).clamp(0.0, 2.0) + (own - 3.0).max(0.0);
        let (mut own, now) = at_once(Arc::new(gone));
        let mut mixer = Mixer::new(vec![], Ears::default());
        let left = own.left(now + Duration::from_secs_f64(2.5));
        assert!((left - 1.15).abs() < 1e-9, "{left}");
        mixer.start(1, tone(2000.0, 1.0), false, left);
        let found = renders(&mut own, &mut mixer, 4.0);
        let first =
            found.iter().position(|own| own[0].abs() > 300).unwrap() as f64 / f64::from(RATE);
        assert!((first - 2.5).abs() < 0.005, "{first}");
        // It is deep first, and then as always.
        let ups = |from: f64, to: f64| {
            let own = &found[(from * f64::from(RATE)) as usize..(to * f64::from(RATE)) as usize];
            own.windows(2).filter(|own| own[0][0] < 0 && own[1][0] >= 0).count() as f64
                / (to - from)
        };
        assert!((ups(2.55, 2.95) - 200.0).abs() < 10.0 && (ups(3.05, 3.45) - 2000.0).abs() < 10.0);
    }

    #[test]
    fn time_that_stands_still_is_silent() {
        let (mut own, _) = at_once(Arc::new(|own: f64| own.min(0.3)));
        let mut mixer = Mixer::new(vec![tone(300.0, 2.0)(0.0)], Ears::default());
        let found = renders(&mut own, &mut mixer, 2.0);
        assert!(found[4800..12_000].iter().any(|own| own[0] > 9000));
        assert!(found[24_000..].iter().all(|own| own[0].abs() < 30));
        assert!(!mixer.is_over());
    }
}
