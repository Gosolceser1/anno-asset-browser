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
    /// How often each thing sounds, and how loud at least and at most.
    counts: BTreeMap<String, (usize, f64, f64)>,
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

    fn counts(&mut self, what: What, loud: f64, found: &[Event]) {
        let names: Vec<_> = found.iter().map(|own| own.name.as_str()).collect();
        let names = if names.is_empty() { "NOTHING TO PLAY".into() } else { names.join(" + ") };
        let own = self.counts.entry(format!("{what:?} ({names})")).or_insert((0, loud, loud));
        *own = (own.0 + 1, own.1.min(loud), own.2.max(loud));
    }

    fn begins(&mut self, noise: &Noise) {
        let found = self.finds(noise.whose.clone(), noise.what).to_vec();
        self.counts(noise.what, noise.loud, &found);
        let at = self.now + noise.at.saturating_duration_since(Instant::now());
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
                self.counts(told.what, told.loud, &found);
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
    fn told(self, name: &str, calm: f64) -> (String, usize, Vec<u8>) {
        let clip = Clip { rate: RATE, frames: self.all.into(), is_mono: false };
        let (fine, parts) = (louds(&clip, 0.05), louds(&clip, PART));
        let most = fine.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let loudest = fine.iter().position(|own| *own == most).unwrap_or(0);
        // The longest silence before all lies still.
        let (mut silent, mut longest) = (0, (0, 0));
        for (at, own) in fine.iter().enumerate().take((calm / 0.05) as usize) {
            silent = if *own < SILENT { silent + 1 } else { 0 };
            longest = longest.max((silent, at));
        }
        let count = |(what, (many, least, most)): (&String, &(usize, f64, f64))| {
            format!("{many} x {what} at {least:.2} to {most:.2}")
        };
        let counts: Vec<_> = self.counts.iter().map(count).collect();
        let parts: Vec<_> = parts.iter().map(|own| format!("{:.0}", own.max(-99.0))).collect();
        let line = format!(
            "{name}: {:.1} s, still at {calm:.1} s; loudest {most:.0} dB at {:.2} s; {} samples cut off; \
             silent for {:.1} s until {:.1} s\n  {}\n  dB each half second: {}",
            clip.seconds(),
            0.05 * loudest as f64,
            self.cut,
            0.05 * longest.0 as f64,
            0.05 * longest.1 as f64,
            if counts.is_empty() { "NOTHING IS HEARD".into() } else { counts.join("; ") },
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
        let (line, wide, tones) = band.told(name, calm);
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
