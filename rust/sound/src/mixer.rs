//! Adds up what sounds into blocks for the output.
use std::sync::{Arc, PoisonError};

use crate::clip::{Frame, RATE};
use crate::ear::{Ears, Now};
use crate::echo::Bus;
use crate::filter::Chain;
use crate::limiter::Limiter;
use crate::limits::{self, Fate, Playing};
use crate::side::Sides;
use crate::speakers::{Each, Speakers, Wide};
use crate::timeline::{Placed, Timeline};

/// Sounds of a sequence at once; the busiest one of Anno 117 begins 6 together. The viewer's choice.
const MOST: usize = 24;

/// So many samples after it was stopped a sound is silent: cut off at once it would click.
const FADES: usize = 2400;

/// Makes a play of an event that begins at that second.
pub type Makes = Arc<dyn Fn(f64) -> Timeline + Send + Sync>;

/// An event that was started while others play.
struct Live {
    key: usize,
    makes: Makes,
    repeats: bool,
    begun: f64,
    now: Timeline,
}

struct Active {
    start: i64,
    own: Placed,
    /// None: it belongs to what plays from the start.
    key: Option<usize>,
    /// How loud each channel was on each speaker at the end of the last block; None: it begins.
    loud: Option<Sides>,
    /// The same of each of its copies for echoes, and the filters that they go through.
    copies: Vec<Sides>,
    of_copies: Chain,
    /// It was stopped.
    ends: bool,
}

pub struct Mixer {
    /// What plays from the start.
    ambient: Vec<Timeline>,
    live: Vec<Live>,
    active: Vec<Active>,
    ears: Ears,
    /// Where the next block begins.
    frame: i64,
    /// How loud the last block was asked for.
    volume: Option<f64>,
    limiter: Limiter,
    /// Those that got something not long ago.
    buses: Vec<Bus>,
    #[cfg(test)]
    direct: Option<Vec<[f64; 3]>>,
}

fn frames(seconds: f64) -> i64 {
    (seconds * f64::from(RATE)).round_ties_even() as i64
}

impl Mixer {
    pub fn new(ambient: Vec<Timeline>, ears: Ears) -> Self {
        let (live, active, limiter) = (Vec::new(), Vec::new(), Limiter::default());
        let buses = Vec::new();
        Self {
            ambient,
            live,
            active,
            ears,
            frame: 0,
            volume: None,
            limiter,
            buses,
            #[cfg(test)]
            direct: None,
        }
    }

    /// Where the next block begins on its own clock.
    pub fn seconds(&self) -> f64 {
        self.frame as f64 / f64::from(RATE)
    }

    /// Begin an event at that second of its clock. *repeats*: it begins again each time that it ends.
    pub fn start(&mut self, key: usize, makes: Makes, repeats: bool, at: f64) {
        if self.live.len() >= MOST {
            self.live.remove(self.live.iter().position(|own| !own.repeats).unwrap_or(0));
        }
        let begun = at.max(self.seconds());
        let now = makes(begun);
        self.live.push(Live { key, makes, repeats, begun, now });
    }

    /// Stop those events; None: all of them.
    pub fn stop(&mut self, key: Option<usize>) {
        self.live.retain(|own| key.is_some_and(|key| own.key != key));
        for own in &mut self.active {
            own.ends |= own.key.is_some_and(|key| self.live.iter().all(|own| own.key != key));
        }
    }

    /// Whether all has been played.
    pub fn is_over(&self) -> bool {
        let now = self.seconds();
        let is_done = |own: &Timeline| own.end().is_some_and(|end| end <= now);
        self.active.is_empty() && self.live.is_empty() && self.ambient.iter().all(is_done)
    }

    /// So many sound now, or are too quiet to be heard.
    #[cfg(test)]
    pub(crate) fn count(&self) -> usize {
        self.active.len()
    }

    #[cfg(test)]
    pub(crate) fn trace_direct(&mut self) {
        self.direct = Some(Vec::new());
    }

    /// Positions with nonzero direct samples after voice gain and fades, before bus effects.
    #[cfg(test)]
    pub(crate) fn audible(&self) -> &[[f64; 3]] {
        self.direct.as_deref().unwrap_or_default()
    }

    /// Of each limited group how many are heard after the last block, for sounds on one object.
    #[cfg(test)]
    pub(crate) fn crowds(&self) -> Vec<(limits::Group, usize)> {
        let mut all: Vec<(limits::Group, Vec<*const limits::Life>)> = Vec::new();
        let is_heard = |own: &&Active| own.loud.iter().flatten().flatten().any(|own| *own > 0.0);
        for own in self.active.iter().filter(is_heard) {
            let life = std::sync::Arc::as_ptr(&own.own.life);
            for group in &own.own.voice.groups {
                let at = all.iter().position(|one| one.0.node == group.node);
                let at = at.unwrap_or_else(|| {
                    all.push((*group, vec![]));
                    all.len() - 1
                });
                if !all[at].1.contains(&life) {
                    all[at].1.push(life);
                }
            }
        }
        all.into_iter().map(|own| (own.0, own.1.len())).collect()
    }

    /// Which of them are too many now. *heard*: how each of them is heard.
    fn fates(&mut self, heard: &[Now]) -> Vec<Fate> {
        if self.active.iter().all(|own| own.own.voice.groups.is_empty()) {
            return vec![Fate::Stays; heard.len()];
        }
        let far: Vec<_> = self.active.iter().map(|own| self.ears.far(&own.own.place)).collect();
        let playing = self.active.iter().zip(heard).zip(far).map(|((own, now), far)| Playing {
            // One that was stopped fades out and is not counted, nor one that others are played for.
            groups: if own.ends || !now.is_there { &[] } else { &own.own.voice.groups },
            below: own.own.voice.below,
            rank: own.own.voice.rank.at(far),
            life: &own.own.life,
            place: &own.own.place,
            is_heard: now.loud > 0.0,
        });
        limits::judged(&playing.collect::<Vec<_>>())
    }

    /// What it plays from now on is for those speakers.
    pub fn plays_on(&mut self, on: Speakers) {
        self.ears.on = on;
    }

    /// For two speakers.
    pub fn render(&mut self, count: usize, volume: f64) -> Vec<Frame> {
        self.wide(count, volume).into_iter().map(|own| [own[0], own[1]]).collect()
    }

    /// For the speakers that it plays on.
    pub fn wide(&mut self, count: usize, volume: f64) -> Vec<Wide> {
        let (start, stop) = (self.frame, self.frame + count as i64);
        let (since, until) = (self.seconds(), stop as f64 / f64::from(RATE));
        self.ears.go_on(count as f64 / f64::from(RATE));
        let begun = |own: Placed, key| Active {
            start: frames(own.start),
            own,
            key,
            loud: None,
            copies: Vec::new(),
            of_copies: Chain::default(),
            ends: false,
        };
        // It changes evenly over the block.
        let before = self.volume.replace(volume).unwrap_or(volume);
        let volume = |number: usize| before + (volume - before) * number as f64 / count as f64;
        for own in &mut self.ambient {
            self.active.extend(own.pull(until).into_iter().map(|own| begun(own, None)));
        }
        self.live.retain_mut(|live| {
            loop {
                self.active
                    .extend(live.now.pull(until).into_iter().map(|own| begun(own, Some(live.key))));
                let Some(end) = live.now.end().filter(|&end| end < until) else { return true };
                if !live.repeats {
                    return false;
                }
                // One that is over where it begins waits for the next block.
                let is_empty = end <= live.begun;
                live.begun = if is_empty { until } else { end };
                live.now = (live.makes)(live.begun);
                if is_empty {
                    return true;
                }
            }
        });
        let mut mix: Vec<Each> = vec![Each::default(); count];
        let speakers = self.ears.on.count();
        let mut sounds = Vec::new();
        let mut copy: Vec<[f64; 2]> = Vec::new();
        self.buses.iter_mut().for_each(|own| own.begins(count));
        let hears = |own: &Active| self.ears.hears(&own.own);
        let all: Vec<Now> = self.active.iter().map(hears).collect();
        let fates = self.fates(&all);
        #[cfg(test)]
        if let Some(direct) = &mut self.direct {
            direct.clear()
        }
        let sounding = self.active.iter_mut().zip(&all).zip(&fates);
        for ((active, now), fate) in sounding {
            let Active { start: begins, own, loud, copies, of_copies, ends: is_stopped, .. } =
                active;
            let is_quiet = *fate != Fate::Stays;
            let now_loud = if is_quiet { 0.0 } else { now.loud };
            let with = |loud: f64, at: f64| {
                let own_loud = loud * own.level(at);
                now.sides.map(|own| own.map(|own| own * own_loud))
            };
            let (ends, begins_at) = (with(now_loud, until), since.max(own.start));
            let is_new = loud.is_none();
            let first = loud.replace(ends).unwrap_or_else(|| with(now_loud, begins_at));
            // From how loud to how loud each copy goes.
            let each = now.echoes.iter().map(|own| if is_quiet { 0.0 } else { *own });
            let before = std::mem::take(copies);
            let of_echoes: Vec<(Sides, Sides)> = each
                .enumerate()
                .map(|(number, loud)| {
                    let first = before.get(number).filter(|_| !is_new);
                    (first.copied().unwrap_or_else(|| with(loud, begins_at)), with(loud, until))
                })
                .collect();
            *copies = of_echoes.iter().map(|own| own.1).collect();
            let is_silent = |first: &Sides, ends: &Sides| {
                [first, ends].into_iter().flatten().flatten().all(|own| *own == 0.0)
            };
            let has_echo = of_echoes.iter().any(|own| !is_silent(&own.0, &own.1));
            let mut chain = own.chain.lock().unwrap_or_else(PoisonError::into_inner);
            if is_silent(&first, &ends) && !has_echo {
                // What is not played begins anew when it is heard again.
                *chain = Chain::default();
                *of_copies = Chain::default();
                continue;
            }
            let from = (start - *begins).max(0) as usize;
            let at = (*begins - start).max(0) as usize;
            sounds.clear();
            let heard = own.frames.iter().skip(from).take(count.saturating_sub(at));
            sounds.extend(heard.map(|own| own.map(f64::from)));
            if has_echo {
                copy.clone_from(&sounds);
            }
            if let Some(numbers) = self.ears.filters {
                chain.run(&mut sounds, &now.takes, &numbers);
                if has_echo {
                    // What is on the way to its own bus does not count for a copy.
                    of_copies.run(&mut copy, &now.takes[..now.takes.len().min(2)], &numbers);
                }
            }
            let fades = count.min(FADES);
            let heard = if *is_stopped { fades } else { count };
            let adds = |mix: &mut [Each], sounds: &[[f64; 2]], first: Sides, ends: Sides| {
                // From block to block it changes evenly.
                let step = |one: usize, to: usize| (ends[one][to] - first[one][to]) / count as f64;
                let more: Sides =
                    std::array::from_fn(|one| std::array::from_fn(|to| step(one, to)));
                let samples = mix.iter_mut().enumerate().take(heard).skip(at);
                for ((number, to), own) in samples.zip(sounds) {
                    let left = if *is_stopped { 1.0 - number as f64 / fades as f64 } else { 1.0 };
                    let volume = volume(number) * left;
                    for side in 0..speakers {
                        let gain = |one: usize| first[one][side] + more[one][side] * number as f64;
                        to[side] += volume * (own[0] * gain(0) + own[1] * gain(1));
                    }
                }
            };
            #[cfg(test)]
            if let Some(direct) = &mut self.direct {
                let mut isolated = vec![Each::default(); count];
                adds(&mut isolated, &sounds, first, ends);
                if isolated.iter().flatten().any(|x| *x != 0.0) {
                    let at = own.place.now();
                    if !direct.contains(&at) {
                        direct.push(at)
                    }
                }
            }
            adds(&mut mix, &sounds, first, ends);
            let Some(numbers) = self.ears.echoes.filter(|_| has_echo) else { continue };
            for (echo, (first, ends)) in own.voice.echoes.iter().zip(of_echoes) {
                if is_silent(&first, &ends) {
                    continue;
                }
                let known = self.buses.iter().position(|own| own.id == echo.bus);
                let bus = known.unwrap_or_else(|| {
                    let mut own = Bus::new(echo.bus, &echo.effects, &numbers);
                    own.begins(count);
                    self.buses.push(own);
                    self.buses.len() - 1
                });
                let sounds = if echo.is_of_bus { &sounds } else { &copy };
                adds(self.buses[bus].takes(), sounds, first, ends);
            }
        }
        self.buses.retain_mut(|own| own.gives(&mut mix, speakers));
        for (own, fate) in self.active.iter_mut().zip(&fates) {
            if *fate == Fate::Ends {
                own.own.life.ends(until);
                own.ends = true;
            }
        }
        let is_gone = |own: &Active| own.ends || own.own.is_gone(until);
        self.active.retain(|own| !is_gone(own) && own.start + own.own.frames.len() as i64 > stop);
        self.frame = stop;
        self.limiter.holds(&mut mix);
        mix.into_iter().map(|own| own.map(|own| own as i16)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chance::tests::voice;
    use crate::clip::Clip;
    use crate::tree::Playback;

    fn makes(value: i16, count: usize) -> Makes {
        let own = Playback { items: vec![(0.0, voice(1))], notes: vec![] };
        let clip = Clip { rate: RATE, frames: vec![[value, -value]; count].into(), is_mono: false };
        Arc::new(move |start| {
            let clip = clip.clone();
            let clips: crate::timeline::Clips = Arc::new(move |_| Some(clip.clone()));
            Timeline::new(&own, start, None, clips, crate::timeline::Owner::default())
        })
    }

    #[test]
    fn sounds_add_up_and_what_does_not_fit_is_taken_back() {
        let ambient = [makes(10_000, 700), makes(10_000, 300)].map(|own| own(0.0));
        let mut own = Mixer::new(ambient.into(), Ears::default());
        let first = own.render(500, 1.0);
        assert_eq!(
            (first[0], first[299], first[300]),
            ([20_000, -20_000], [20_000, -20_000], [10_000, -10_000])
        );
        // Half as loud, but not from one sample to the next.
        let next = own.render(500, 0.5);
        assert_eq!((next[0], next[100], next[200]), ([10_000, -10_000], [9_000, -9_000], [0, 0]));
        assert!(own.is_over());
        let ambient = [makes(20_000, 700), makes(20_000, 300)].map(|own| own(0.0));
        let first = Mixer::new(ambient.into(), Ears::default()).render(500, 1.0);
        assert!(first.iter().all(|own| own[0] < i16::MAX && own[1] > i16::MIN));
        assert!(first[..240].iter().all(|own| own[0] > 32_000));
    }

    #[test]
    fn one_that_repeats_begins_again_until_it_is_stopped() {
        let mut own = Mixer::new(vec![], Ears::default());
        own.start(3, makes(7, 480), true, 100.0 / f64::from(RATE));
        let heard = own.render(4800, 1.0);
        assert_eq!(heard[99], [0, 0]);
        assert!(heard[100..].iter().all(|own| *own == [7, -7]));
        assert!(own.render(4800, 1.0).iter().any(|own| own[0] == 7) && !own.is_over());
        own.stop(Some(4));
        assert!(!own.live.is_empty());
        own.stop(Some(3));
        // It fades, and then it is gone.
        let heard: Vec<i16> = own.render(4800, 1.0).iter().map(|own| own[0]).collect();
        assert!(heard[0] > 5 && heard.is_sorted_by(|a, b| a >= b));
        assert!(heard[FADES..].iter().all(|own| *own == 0) && own.is_over());
    }
}
