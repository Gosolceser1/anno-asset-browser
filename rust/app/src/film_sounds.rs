//! `--check <file> --sounds`: what every show lets one hear, for whoever cannot listen: what sounds how
//! often, how loud it gets and when, how long it is silent, how much of it is cut off; and beside the
//! file one picture for each show of its tones over the time, from 25 to 12,800 hertz, 50 columns a
//! second. With a part of a name behind it only those shows.
//!
//! It is what the window plays, by the same players, from the same places and with the same camera; only
//! the chance in it falls another way each time. The sounds of the object itself are not in it. A show
//! runs faster here than a clock, so that this has a clock of its own.
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use anno_effects::film_camera::Plays;
use anno_sound::around::Around;
use anno_sound::clip::{Clip, Frame, RATE};
use anno_sound::ear::Stands;
use anno_sound::happens::{GoesOn, Happens, Told, What, Whose};
use anno_sound::library::{Event, Library};
use anno_sound::mixer::Mixer;
use anno_sound::player::Feed;
use anno_sound::shape::{drawn, louds};
use anno_sound::slowed::Runs;

use crate::heard::{self, Beside, Noise};
use crate::picture::Scene;
use crate::show;
use crate::sounding::{Flying, lasting, shots};

/// Pictures a second, how many sounds are mixed for each, and when a show is given up that does not end.
const PACE: u32 = 60;
const EACH: usize = (RATE / PACE) as usize;
const LONGEST: u32 = PACE * 240;
/// What goes on ends when it was not told for so many pictures: as `LEFT` of the window.
const LEFT: u32 = 18;
/// Pictures that are still heard once the show is gone, unless all is silent before.
const AFTER: u32 = PACE * 6;
/// So many decibels below full it is silent, and so many seconds each number of the line stands for.
const SILENT: f64 = -50.0;
const PART: f64 = 0.5;
/// So many seconds of a sound are tried alone, and of those that come often only the first few.
const TRIED: usize = 4;
const TRIES: usize = 3;
/// A sound that was told so many seconds after its moment came late.
const LATE: f64 = 0.03;

/// How often a thing sounds, and how.
struct Count {
    many: usize,
    /// At least and at most.
    loud: [f64; 2],
    /// The loudest moment of it alone, in decibels, and how many seconds it takes until one hears it.
    most: f64,
    waits: f64,
    /// It came so many seconds after its moment.
    late: f64,
    first: f64,
}

/// What goes on, how loud it is, and in which picture that was told last.
struct Lasts {
    of: (Option<Whose>, What),
    plays: GoesOn,
    place: Stands,
    loud: f64,
    told: u32,
}

/// The player of the window without its output.
struct Band {
    library: Arc<Library>,
    house: Whose,
    volume: f64,
    known: HashMap<(Whose, What), Vec<Event>>,
    plays: Happens,
    tells: Sender<Told>,
    lasts: Vec<Lasts>,
    flying: Flying,
    runs: Runs,
    /// When the picture is seen, by its own clock.
    now: Instant,
    counts: BTreeMap<String, Count>,
    all: Vec<Frame>,
    cut: usize,
}

impl Band {
    fn new(library: &Arc<Library>, house: &Whose) -> Self {
        let runs = Runs::default();
        let (plays, tells) = Happens::new(library.ears(), &runs);
        Self {
            library: library.clone(),
            house: house.clone(),
            volume: 10_f64.powf(library.gain() / 20.0),
            known: HashMap::new(),
            plays,
            tells,
            lasts: Vec::new(),
            flying: Flying::default(),
            runs,
            now: Instant::now(),
            counts: BTreeMap::new(),
            all: Vec::new(),
            cut: 0,
        }
    }

    fn finds(&mut self, whose: Option<Whose>, what: What) -> &[Event] {
        let whose = whose.unwrap_or_else(|| self.house.clone());
        let library = &self.library;
        self.known
            .entry((whose, what))
            .or_insert_with_key(|own| library.happens(&own.0, own.1, &Around::default()))
    }

    /// *late*: so many seconds after its moment it was told.
    fn counts(&mut self, what: What, loud: f64, found: &[Event], place: [f64; 3], late: f64) {
        let names: Vec<_> = found.iter().map(|own| own.name.as_str()).collect();
        let names = if names.is_empty() { "NOTHING TO PLAY".into() } else { names.join(" + ") };
        let first = self.all.len() as f64 / f64::from(RATE);
        let own = self.counts.entry(format!("{what:?} ({names})")).or_insert(Count {
            many: 0,
            loud: [loud; 2],
            most: f64::NEG_INFINITY,
            waits: f64::INFINITY,
            late: 0.0,
            first,
        });
        own.many += 1;
        own.loud = [own.loud[0].min(loud), own.loud[1].max(loud)];
        own.late = own.late.max(late);
        if own.many > TRIES {
            return;
        }
        let makes = |own| self.library.makes_so_loud(own, "", place, loud)(0.0);
        let mut alone = Mixer::new(found.iter().map(makes).collect(), self.library.ears());
        let frames = alone.render(TRIED * RATE as usize, self.volume).into();
        let parts = louds(&Clip { rate: RATE, frames, is_mono: false }, 0.05);
        own.most = parts.iter().copied().fold(own.most, f64::max);
        if let Some(at) = parts.iter().position(|own| *own >= SILENT) {
            own.waits = own.waits.min(0.05 * at as f64);
        }
    }

    fn begins(&mut self, noise: &Noise) {
        let found = self.finds(noise.whose.clone(), noise.what).to_vec();
        let now = Instant::now();
        let late = now.saturating_duration_since(noise.at).as_secs_f64();
        self.counts(noise.what, noise.loud, &found, noise.place, late);
        let at = self.now + noise.at.saturating_duration_since(now);
        let noise = Noise { at, ..noise.clone() };
        // The player is there as long as its sender.
        let all = shots(&self.library, &found, &noise, &mut self.flying);
        all.into_iter().for_each(|own| _ = self.tells.send(own));
    }

    fn goes_on(&mut self, told: Vec<Beside>, picture: u32) {
        self.lasts.retain(|own| picture <= own.told + LEFT);
        for told in told {
            let is_it = |own: &Lasts| (&own.of.0, own.of.1) == told.of();
            if !self.lasts.iter().any(is_it) {
                let place = Stands::from(told.place);
                let found = self.finds(told.whose.clone(), told.what).to_vec();
                // It swells from nothing: tried as loud as it gets.
                self.counts(told.what, 1.0, &found, told.place, 0.0);
                let plays = lasting(&self.library, &found, &place, &self.runs);
                let Some(plays) = plays else { continue };
                let of = (told.whose.clone(), told.what);
                self.lasts.push(Lasts { of, plays, place, loud: 0.0, told: picture });
            }
            if let Some(own) = self.lasts.iter_mut().find(|own| is_it(own)) {
                own.place.moves(told.place);
                (own.loud, own.told) = (told.loud, picture);
            }
        }
    }

    /// One picture of the show further.
    fn hears(&mut self, picture: u32) {
        if let Some(view) = heard::now().and_then(|own| own.view) {
            self.library.looks(view);
        }
        let told = heard::noises();
        self.now += Duration::from_secs(1) / PACE;
        if let Some((gone, began)) = told.runs {
            let began = self.now.checked_sub(began.elapsed()).unwrap_or(began);
            self.runs.sets(gone.map(|own| (own, began)));
        }
        for (whose, what) in told.needs {
            self.finds(whose, what);
        }
        told.told.iter().for_each(|own| self.begins(own));
        self.goes_on(told.beside, picture);
        self.flying.moves(&told.flying);
        self.plays.heard_at(self.now);
        let first = self.plays.render(EACH, self.volume);
        let (now, volume) = (self.now, self.volume);
        let beside = self.lasts.iter_mut().map(|own| {
            own.plays.heard_at(now);
            own.plays.render(EACH, volume * own.loud)
        });
        let beside: Vec<_> = beside.collect();
        for (at, own) in first.into_iter().enumerate() {
            let more = |side: usize| beside.iter().map(|own| i32::from(own[at][side])).sum::<i32>();
            let sum = [0, 1].map(|side| i32::from(own[side]) + more(side));
            let is_whole = |own: &i32| own.unsigned_abs() < i16::MAX.unsigned_abs().into();
            self.cut += usize::from(!sum.iter().all(is_whole));
            let most = i32::from(i16::MAX);
            self.all.push(sum.map(|own| own.clamp(-most, most) as i16));
        }
    }

    /// Whether nothing sounds any more.
    fn is_over(&self) -> bool {
        self.plays.is_silent() && self.lasts.is_empty()
    }

    /// The line of it, and its picture.
    fn told(self, name: &str, calm: f64, ends_at: f64) -> (String, usize, Vec<u8>) {
        let clip = Clip { rate: RATE, frames: self.all.clone().into(), is_mono: false };
        let (fine, parts) = (louds(&clip, 0.05), louds(&clip, PART));
        let most = fine.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let loudest = fine.iter().position(|own| *own == most).unwrap_or(0);
        // The longest silence before all lies still.
        let (mut silent, mut longest) = (0, (0, 0));
        for (at, own) in fine.iter().enumerate().take((calm / 0.05) as usize) {
            silent = if *own < SILENT { silent + 1 } else { 0 };
            longest = longest.max((silent, at));
        }
        let count = |(what, own): (&String, &Count)| {
            let [least, most] = own.loud;
            let late = if own.late > LATE {
                format!(", LATE by {:.2} s", own.late)
            } else {
                String::new()
            };
            let heard = match own.most < SILENT {
                true => "SILENT".to_owned(),
                false => format!("alone {:.0} dB after {:.2} s", own.most, own.waits),
            };
            let (many, first) = (own.many, own.first);
            format!("{many} x {what} at {least:.2} to {most:.2} from {first:.1} s, {heard}{late}")
        };
        let last = fine.iter().rposition(|own| *own >= SILENT).map_or(0.0, |own| 0.05 * own as f64);
        let ends = if self.is_over() { "" } else { ", STILL SOUNDS when it was given up" };
        let counts: Vec<_> = self.counts.iter().map(count).collect();
        let parts: Vec<_> = parts.iter().map(|own| format!("{:.0}", own.max(-99.0))).collect();
        let line = format!(
            "{name}: {:.1} s, still at {calm:.1} s; loudest {most:.0} dB at {:.2} s; {} samples cut off; \
             silent for {:.1} s until {:.1} s; last heard at {last:.1} s, the show ends at {ends_at:.1} s{ends}\n  \
             {}\n  dB each half second: {}",
            clip.seconds(),
            0.05 * loudest as f64,
            self.cut,
            0.05 * longest.0 as f64,
            0.05 * longest.1 as f64,
            if counts.is_empty() { "NOTHING IS HEARD".into() } else { counts.join("\n  ") },
            parts.join(" "),
        );
        let (wide, tones) = drawn(&clip, 0.0, clip.seconds());
        (line, wide, tones)
    }
}

/// Play every show and tell what one hears.
pub fn told(scene: &mut Scene) -> Result<String, String> {
    let mut own = crate::told("--model");
    let (folder, file) = own.next().zip(own.next()).ok_or("--sounds needs a --model of a game")?;
    let library = Arc::new(Library::open(Path::new(&folder))?);
    let house = Whose::File(file.replace('\\', "/"));
    let beside = crate::told("--check").next().filter(|word| !word.starts_with("--"));
    let into = beside.map(|own| Path::new(&own).with_extension(""));
    if let Some(into) = &into {
        std::fs::create_dir_all(into).map_err(|why| format!("{}: {why}", into.display()))?;
    }
    let only = crate::told("--sounds").next().filter(|word| !word.starts_with("--"));
    heard::listens(true);
    let mut said = vec![format!("what one hears of every show of {file}")];
    let names: Vec<_> = show::names_of(scene.which()).enumerate().collect();
    for (number, name) in names {
        if only.as_ref().is_some_and(|own| !name.contains(own.as_str())) {
            continue;
        }
        heard::noises(); // of the one before
        if !scene.plays(name, 0.0) {
            said.push(format!("{name}: it cannot be played"));
            continue;
        }
        scene.collides();
        scene.waits_for_plan();
        if let Some(show) = scene.show.as_mut() {
            show.begin(0.0); // an open model closes first
        }
        let calm = scene.show.as_ref().map_or(0.0, |own| own.calm());
        let (mut band, mut picture, mut over) = (Band::new(&library, &house), 0, None);
        while picture < LONGEST {
            picture += 1;
            scene.step(f64::from(picture) / f64::from(PACE))?;
            band.hears(picture);
            let gone = scene.show.is_none().then(|| *over.get_or_insert(picture));
            if gone.is_some_and(|own| band.is_over() || picture > own + AFTER) {
                break;
            }
        }
        let (line, wide, tones) =
            band.told(name, calm, f64::from(over.unwrap_or(picture)) / f64::from(PACE));
        said.push(line);
        if let (Some(into), Some(png)) = (&into, anno_files::png::packed(&tones, wide, 1)) {
            let file = into.join(format!("{number:02} {}.png", name.replace([',', ':', ' '], "_")));
            std::fs::write(&file, png).map_err(|why| format!("{}: {why}", file.display()))?;
        }
    }
    heard::listens(false);
    said.extend(library.problems());
    Ok(said.join("\n"))
}
