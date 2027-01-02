//! All sounds of a game that is open, and those of one object.
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use anno_files::cfg::Node;
use anno_files::game::{Game, Which};
use anno_files::markers::{BUILDS, Markers};
use anno_files::program::Program;
use anno_files::sequence::{Play, Script, Sequence, Sequences};

use crate::around::{Around, Situation};
use crate::bank::{Bank, Source};
use crate::books;
use crate::chance::Engine;
use crate::clip::{Clip, RATE};
use crate::crowd::{Crowd, Seat, Source as SeatSource};
use crate::cues::{self, Acting, Cue};
use crate::curves::Values;
use crate::ear::{Ears, Hearing, Stands, View};
use crate::happens::{What, Whose};
use crate::media::Sound;
use crate::mixer::{Makes, Mixer};
use crate::murmur::{Building, Crowds};
use crate::rules::{Picked, Playing, Rules, Shows, StandsIn};
use crate::rules_117;
use crate::rules_1800;
use crate::surroundings::Cells;
use crate::timeline::{self, Owner, Timeline};
use crate::tree::{self, Item, Playback, Rule};

/// Decoded sounds that are kept. The viewer's choice: a building of many layers plays about 85 in two minutes.
const KEPT: usize = 128;

type Clips = Vec<((u32, u8), Clip)>;

pub struct Library {
    game: Arc<Game>,
    rules: Box<dyn Rules>,
    engine: Option<Arc<Engine>>,
    /// None: how a sound follows the camera was not found.
    hearing: Option<Arc<Hearing>>,
    /// The numbers of the values that do.
    live: Vec<u32>,
    books: OnceLock<Option<books::Library>>,
    /// The one that was used last at the end.
    clips: Mutex<Clips>,
    /// What most objects have for something that happens: see `usual`.
    usual: Mutex<HashMap<What, Vec<i64>>>,
    /// What went wrong and was not told yet.
    problems: Mutex<Vec<String>>,
}

/// A sound asset that can be played.
#[derive(Clone)]
pub struct Event {
    pub name: String,
    pub is_looped: bool,
    pub voices: usize,
    /// So many decibels more than the game plays it: only where the viewer took it for something else.
    louder: f64,
    playback: Arc<Playback>,
    banks: Arc<Vec<Arc<Bank>>>,
}

impl Event {
    /// Of all that it begins only that recording; None: it has none.
    fn only(mut self, recording: u32) -> Option<Self> {
        let mut own = (*self.playback).clone();
        let items = own.items.into_iter();
        own.items = items.filter_map(|(at, own)| Some((at, own.only(recording)?))).collect();
        (self.voices, self.playback) = (own.voices().len(), Arc::new(own));
        (self.voices > 0).then_some(self)
    }
}

/// Somebody at an object.
#[derive(Clone, Debug)]
pub struct Somebody {
    pub cfg: String,
    /// What they play one after the other.
    pub script: Script,
    /// Their number, for the clock.
    pub who: usize,
}

/// What of an object is on show.
#[derive(Clone, Debug, Default)]
pub struct Asked {
    pub cfg: String,
    /// Where it stands in the picture.
    pub place: [f64; 3],
    /// In degrees.
    pub turn: f64,
    /// Where others of it stand, and how they are turned.
    pub also: Vec<([f64; 3], f64)>,
    /// The files of its own moving parts, without those of people, and the sequence that each plays (`Timed::plays`).
    pub files: Vec<(String, Option<i64>)>,
    /// What the object plays.
    pub play: Play,
    pub people: Vec<Somebody>,
}

/// The sounds of an object.
#[derive(Default)]
pub struct Set {
    /// What plays from the start.
    pub ambient: Vec<Timeline>,
    /// Each with whether it sounds until it is stopped.
    pub cues: Vec<(Cue, bool)>,
    pub events: HashMap<(i64, String), Makes>,
    /// The names of the sounds, and the list of each; "": a sequence begins it.
    pub names: Vec<(String, String)>,
    pub values: Values,
    pub notes: Vec<String>,
    /// The lists that wait for something to happen.
    pub extras: Vec<String>,
}

impl Set {
    /// Play *other* with it. What waits for something to happen is that of a single object.
    fn takes(&mut self, other: Self) {
        self.ambient.extend(other.ambient);
        self.cues.extend(other.cues);
        self.events.extend(other.events);
        self.names.extend(other.names);
        self.notes.extend(other.notes);
    }

    pub fn is_empty(&self) -> bool {
        let plays = |own: &(Cue, bool)| self.events.contains_key(&(own.0.guid, own.0.cfg.clone()));
        self.ambient.is_empty() && !self.cues.iter().any(plays)
    }
}

fn has_chance(all: &[Item]) -> bool {
    all.iter().any(Item::draws)
}

impl Library {
    pub fn open(folder: &Path) -> Result<Self, String> {
        let game = Game::shared(folder)?;
        let rules: Box<dyn Rules> = match game.which {
            Which::Anno1800 => Box::new(rules_1800::Sounds::read(game.clone())?),
            Which::Anno117 => Box::new(rules_117::Sounds::read(&game)?),
        };
        let engine = rules.numbers().map(|own| Arc::new(Engine::new(own)));
        let hearing = rules.hearing().map(Arc::new);
        let mut live = hearing.as_ref().map_or(vec![], |own| own.numbers());
        live.extend(rules.index().surroundings.iter().flat_map(|own| own.told()));
        let problems = Mutex::new(rules.notes());
        let (books, clips, usual) = (OnceLock::new(), Mutex::default(), Mutex::default());
        Ok(Self { game, rules, engine, hearing, live, books, clips, usual, problems })
    }

    /// The camera of the picture is there now.
    pub fn looks(&self, view: View) {
        self.hearing.iter().for_each(|own| own.looks(view));
    }

    /// What a mixer needs so that its sounds follow the camera.
    pub fn ears(&self) -> Ears {
        let mut own = Ears::new(self.hearing.clone(), self.rules.filters());
        (own.sides, own.cones) = (self.rules.sides(), self.rules.cones());
        own.echoes = self.rules.echoes();
        own
    }

    pub fn rules(&self) -> &dyn Rules {
        &*self.rules
    }

    /// How much louder its sounds are heard, in decibels.
    pub fn gain(&self) -> f64 {
        self.rules.gain()
    }

    /// What went wrong since the last call.
    pub fn problems(&self) -> Vec<String> {
        std::mem::take(&mut self.problems.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn tells(&self, why: String) {
        let mut all = self.problems.lock().unwrap_or_else(PoisonError::into_inner);
        if !all.contains(&why) {
            all.push(why);
        }
    }

    fn books(&self) -> Result<&books::Library, String> {
        let find = || books::Library::find(&Program::open(&self.game.exe()).ok()?);
        self.books.get_or_init(find).as_ref().ok_or("NOT FOUND: the codebooks in the exe".into())
    }

    /// Any sound file of the game.
    pub fn sound(&self, file: &[u8]) -> Result<Sound, String> {
        Sound::read(file, self.books()?)
    }

    fn read(&self, own: &Source, banks: &[Arc<Bank>]) -> Result<Clip, String> {
        let decode = |file: &[u8]| self.sound(file).map(|own| Clip::of(&own));
        if own.stream == 0
            && let Some(file) = banks.iter().rev().find_map(|bank| bank.media(own.media))
        {
            return decode(file);
        }
        let file = self.rules.file(own).ok_or("it is not in its bank")?;
        decode(&self.game.bytes(&file)?)
    }

    fn clip(&self, own: &Source, banks: &[Arc<Bank>]) -> Option<Clip> {
        if let Some(seconds) = own.silence {
            return Some(Clip::silence(seconds));
        }
        let key = (own.media, own.stream);
        let kept = || self.clips.lock().unwrap_or_else(PoisonError::into_inner);
        let mut all = kept();
        if let Some(at) = all.iter().position(|own| own.0 == key) {
            let own = all.remove(at);
            all.push(own.clone());
            return Some(own.1);
        }
        drop(all); // others can go on while this one is decoded
        let read = self.read(own, banks);
        let clip =
            read.map_err(|why| self.tells(format!("the sound {}: {why}", own.media))).ok()?;
        let mut all = kept();
        all.push((key, clip.clone()));
        if all.len() > KEPT {
            all.remove(0);
        }
        Some(clip)
    }

    /// What the game tells the sounds of an object with those *values* there and then.
    fn told(&self, values: &Values, around: &Around) -> Situation {
        let mut own = Situation { values: values.clone(), ..Situation::default() };
        self.rules.known().into_iter().for_each(|known| known.tells(around, &mut own));
        own
    }

    /// The sound asset *guid* on an object of which the game tells that.
    pub fn event(&self, guid: i64, told: &Situation, notes: &mut Vec<String>) -> Option<Event> {
        let Some(own) = self.rules.index().audio.get(&guid) else {
            notes.push(format!("{guid} is no sound"));
            return None;
        };
        let name = &own.name;
        let banks = self.rules.banks(own.event);
        let banks = banks.map_err(|why| notes.push(format!("{name}: {why}"))).ok()?;
        let all: Vec<&Bank> = banks.iter().map(|own| &**own).collect();
        let Some(unsaid) = self.rules.unsaid() else {
            notes.push(format!(
                "{name}: what the banks leave open is NOT FOUND in the exe, not played"
            ));
            return None;
        };
        let rule = Rule {
            live: &self.live,
            falls_back: self.rules.falls_back(),
            jumps: self.rules.jumps(),
            unsaid,
            highest_rank: self.rules.highest_rank(),
        };
        let playback = tree::playback(&all, own.event, told, rule);
        notes.extend(playback.notes.iter().map(|own| format!("{name}: {own}")));
        let items: Vec<Item> = playback.items.iter().map(|own| own.1.clone()).collect();
        if self.engine.is_none() && has_chance(&items) {
            notes.push(format!("{name}: how it is picked is NOT FOUND in the exe, not played"));
            return None;
        }
        Some(Event {
            name: name.clone(),
            is_looped: own.is_looped,
            voices: items.iter().map(|own| own.voices().len()).sum(),
            louder: 0.0,
            playback: Arc::new(playback),
            banks: Arc::new(banks),
        })
    }

    /// The asset, and which list of it has sounds for that.
    pub fn list_for(&self, whose: &Whose, what: What) -> Option<(i64, &'static str)> {
        let index = self.rules.index();
        let first = |guid: i64| {
            let has = |list: &&str| !index.sounds(guid, list).is_empty();
            Some((guid, self.rules.happens(guid, what).iter().copied().find(has)?))
        };
        match whose {
            Whose::Asset(guid) => first(*guid),
            Whose::File(cfg) => {
                index.assets_of(&cfg.to_lowercase()).iter().copied().find_map(first)
            }
            Whose::Sound(_) => None,
        }
    }

    /// The sounds that most objects of the game have for that, which therefore stand for those of the others in a show
    /// of the viewer.
    fn usual(&self, what: What) -> Vec<i64> {
        let mut known = self.usual.lock().unwrap_or_else(PoisonError::into_inner);
        let counts = || {
            let mut counts: HashMap<Vec<i64>, usize> = HashMap::new();
            for own in self.rules.index().shown.keys() {
                if let Some((guid, list)) = self.list_for(&Whose::File(own.clone()), what) {
                    *counts.entry(self.rules.index().sounds(guid, list)).or_default() += 1;
                }
            }
            // Of those that as many have the one with the smaller number, so that it is the same each time.
            counts.into_iter().map(|own| (own.1, std::cmp::Reverse(own.0))).max()
        };
        let known = known.entry(what).or_insert_with(|| counts().map_or(vec![], |own| own.1.0));
        known.clone()
    }

    /// The sounds of an asset for something that happens, ready to be played in time.
    pub fn happens(&self, whose: &Whose, what: What, around: &Around) -> Vec<Event> {
        let plain =
            |own: Vec<i64>| own.into_iter().map(|own| Picked::new(own, 0.0)).collect::<Vec<_>>();
        let (mut sounds, mut values, mut other) = (Vec::new(), Values::default(), None);
        let mut states = None;
        match (whose, self.list_for(whose, what)) {
            _ if what == What::Erupts => {
                let own = self.rules.eruption();
                sounds = plain(own.iter().map(|own| own.0).collect());
                states = own.map(|own| own.1.clone());
            }
            (Whose::Sound(own), _) => sounds = plain(vec![*own]),
            _ if self.rules.everywhere(what).is_some() => {
                sounds = plain(self.rules.everywhere(what).into_iter().collect());
            }
            (_, Some((own, list))) => {
                sounds = plain(self.rules.index().sounds(own, list));
                values = self.rules.values(own, what);
            }
            _ => match self.rules.stands_in(what) {
                StandsIn::Silence => {}
                StandsIn::Usual => sounds = plain(self.usual(what)),
                StandsIn::These(own, more) => (sounds, other) = (own.to_vec(), more),
            },
        }
        let (mut told, mut notes) = (self.told(&values, around), Vec::new());
        told.states.extend(states.into_iter().flatten());
        let event = |own: Picked| {
            let found = self.event(own.sound, &told, &mut notes)?;
            let found = Event { louder: own.louder, ..found };
            let Some(recording) = own.only else { return Some(found) };
            let (name, found) = (found.name.clone(), found.only(recording));
            if found.is_none() {
                notes.push(format!("{name}: its recording {recording} is NOT FOUND, not played"));
            }
            found
        };
        let mut events: Vec<Event> = sounds.into_iter().filter_map(event).collect();
        events.extend(other.into_iter().flat_map(|own| self.happens(whose, own, around)));
        notes.into_iter().for_each(|own| self.tells(own));
        events.iter().for_each(|own| self.warm(own));
        events
    }

    /// What begins that event on the object *owner* at *place*.
    pub fn makes(self: &Arc<Self>, own: &Event, owner: &str, place: impl Into<Stands>) -> Makes {
        self.makes_so_loud(own, owner, place, 1.0)
    }

    /// The same, but so *loud*: 1 is as the game has it.
    pub fn makes_so_loud(
        self: &Arc<Self>,
        own: &Event,
        owner: &str,
        place: impl Into<Stands>,
        loud: f64,
    ) -> Makes {
        let (library, banks) = (self.clone(), own.banks.clone());
        let clips: timeline::Clips = Arc::new(move |own| library.clip(&own.source, &banks));
        let (name, hearing) = (owner.to_owned(), self.hearing.clone());
        let loud = loud * 10_f64.powf(own.louder / 20.0);
        let owner = Owner { name, place: place.into(), hearing, loud };
        let (playback, engine) = (own.playback.clone(), self.engine.clone());
        Arc::new(move |start| {
            Timeline::new(&playback, start, engine.clone(), clips.clone(), owner.clone())
        })
    }

    /// The same from its end to its beginning: it swells up, and after so many seconds comes the blow with which it
    /// begins. For a show of the viewer in which an explosion runs backwards.
    pub fn makes_backwards(
        self: &Arc<Self>,
        own: &Event,
        place: impl Into<Stands>,
        (loud, seconds): (f64, f64),
    ) -> Option<Makes> {
        let plays = self.makes(own, "", [0.0; 3])(0.0);
        let mut mixer = Mixer::new(vec![plays], Ears::default());
        let mut frames = mixer.render((seconds * f64::from(RATE)) as usize, 1.0);
        frames.reverse();
        // It comes out of the silence.
        let rises = frames.len() / 2;
        for (number, own) in frames.iter_mut().enumerate().take(rises) {
            let share = (number as f64 / rises as f64).powi(2);
            *own = own.map(|own| (f64::from(own) * share) as i16);
        }
        let clip = Clip { rate: RATE, frames: frames.into(), is_mono: false };
        let clips: timeline::Clips = Arc::new(move |_| Some(clip.clone()));
        // All of it is one voice now, which gets quieter with the distance as the first one of them.
        let first = own.playback.voices().first().copied()?.clone();
        let (wait, loops, loops_range) = (tree::Wait::default(), 1, [0; 2]);
        let (volume_ranges, pitch_ranges) = (Vec::new(), Vec::new());
        let own = tree::Voice {
            wait,
            loops,
            loops_range,
            volume: 0.0,
            volume_ranges,
            pitch: 0.0,
            pitch_ranges,
            ..first
        };
        let playback =
            tree::Playback { items: vec![(0.0, Item::Voice(own.into()))], notes: vec![] };
        let (name, hearing) = (String::new(), self.hearing.clone());
        let owner = Owner { name, place: place.into(), hearing, loud };
        Some(Arc::new(move |start| {
            Timeline::new(&playback, start, None, clips.clone(), owner.clone())
        }))
    }

    /// Decode what a sequence is going to begin, as it has to come in time.
    fn warm(&self, own: &Event) {
        for item in &own.playback.items {
            for voice in item.1.voices().into_iter().take(KEPT / 8) {
                self.clip(&voice.source, &own.banks);
            }
        }
    }

    fn sequences(&self, cfg: &str) -> Option<Sequences> {
        let raw = self.game.bytes(cfg).ok()?;
        Some(Sequences::read(&Node::read(&String::from_utf8_lossy(&raw))))
    }

    fn acting(&self, own: &Somebody) -> Acting {
        let sequences = self.sequences(&own.cfg).map_or(Vec::new(), |own| own.all);
        Acting { cfg: own.cfg.clone(), sequences, script: own.script.clone(), who: own.who }
    }

    /// What an object shows that plays *play*, and its sequence.
    pub fn shows(&self, cfg: &str, play: &Play) -> (Shows, Option<Sequence>) {
        let Some(own) = self.sequences(cfg) else { return Default::default() };
        let plays = own.playing(play).and_then(|own| own.sequence);
        let shows =
            Shows { sequence: own.hands(play), owned: own.all.iter().map(|own| own.id).collect() };
        (shows, own.all.into_iter().find(|own| Some(own.id) == plays))
    }

    pub fn playing(&self, cfg: &str, shows: &Shows) -> Playing {
        self.rules.playing(&cfg.to_lowercase(), shows)
    }

    /// The sounds in some lists of an object, each with the list.
    fn of_lists(
        &self,
        cfg: &str,
        lists: &[&str],
        told: &Situation,
        set: &mut Set,
    ) -> Vec<(i64, Event)> {
        let index = self.rules.index();
        let mut found = Vec::new();
        for list in lists {
            for guid in index.sounds_of(&cfg.to_lowercase(), list) {
                let Some(own) = self.event(guid, told, &mut set.notes) else { continue };
                set.names.push((own.name.clone(), index.spelled(list)));
                found.push((guid, own));
            }
        }
        found
    }

    /// Every object contributes its own sounds, apart from loops already gathered into clusters.
    pub fn sets(self: &Arc<Self>, asked: &[Asked], around: &Around) -> Set {
        let mut all = Set::default();
        let gathered = self.gathered(asked, around, &mut all);
        if let [own] = asked {
            let mut own = self.set_without(own, around, &gathered);
            own.takes(all);
            self.murmurs(asked, around, &mut own);
            self.surrounds(asked, around, &mut own);
            return own;
        }
        for own in asked {
            all.takes(self.set_without(own, around, &gathered));
        }
        self.murmurs(asked, around, &mut all);
        self.surrounds(asked, around, &mut all);
        all
    }

    /// The ground on which an object stands for the ear: of each place of it its `BuildBlocker`.
    fn stands(&self, own: &Asked, kind: &str) -> Vec<Building> {
        let outlines = Markers::read(&own.cfg, &self.game).outlines;
        let blocker = outlines.iter().filter(|own| own.0 == BUILDS);
        let blocker: Vec<[f64; 2]> = blocker.flat_map(|own| own.1.iter().copied()).collect();
        let stands = [(own.place, own.turn)].into_iter().chain(own.also.iter().copied());
        stands.map(|(at, turn)| Building::new(kind.into(), &blocker, at, turn)).collect()
    }

    /// The one endless sound that follows what lies around the ear (`surroundings`).
    fn surrounds(self: &Arc<Self>, asked: &[Asked], around: &Around, set: &mut Set) {
        let (index, Some(hearing)) = (self.rules.index(), &self.hearing) else { return };
        hearing.is_among(None);
        let Some(rule) = index.surroundings.clone() else { return };
        let mut all = Vec::new();
        for own in asked {
            let Some(kind) = index.surrounds(&own.cfg.to_lowercase()) else { continue };
            let stands = self.stands(own, kind).into_iter();
            // One after the other around it.
            all.extend(stands.filter_map(|own| {
                let [one, two, three, four] = own.blocker?;
                Some((own.kind, [one, two, four, three]))
            }));
        }
        let event = rule.event;
        let Some(cells) = Cells::of(rule, &all) else { return };
        let told = self.told(&Values::default(), around);
        let Some(own) = self.event(event, &told, &mut set.notes) else { return };
        hearing.is_among(Some(cells));
        set.names.push((own.name.clone(), "EnvironmentEvent".into()));
        set.ambient.push(self.makes(&own, "", [0.0; 3])(0.0));
    }

    /// Let people murmur now and then at the buildings that the ear comes to (`murmur`).
    fn murmurs(self: &Arc<Self>, asked: &[Asked], around: &Around, set: &mut Set) {
        let index = self.rules.index();
        let (Some(rule), Some(engine)) = (index.murmurs.clone(), self.engine.clone()) else {
            return;
        };
        let Some(hearing) = self.hearing.clone() else { return };
        let mut all = Vec::new();
        for own in asked {
            let Some(kind) = index.murmur_of(&own.cfg.to_lowercase()) else { continue };
            all.extend(self.stands(own, kind));
        }
        let count = index.audio.get(&rule.count).map(|own| own.event);
        let delay = rule.delay;
        let Some(mut crowds) = Crowds::of(rule, &all) else { return };
        let told = self.told(&Values::default(), around);
        for guid in crowds.events() {
            let own = self.event(guid, &told, &mut set.notes);
            set.names.extend(own.map(|own| (own.name, "Murmur".into())));
        }
        let library = self.clone();
        let next = move |at| {
            let own = crowds.next(hearing.hears_from()?, &mut || engine.between([0.0, 1.0]))?;
            let mut told = told.clone();
            told.values.extend(count.map(|number| (number, own.count)));
            let event = library.event(own.event, &told, &mut Vec::new())?;
            Some(library.makes(&event, "", own.place)(at))
        };
        set.ambient.push(Timeline::again(delay, Box::new(next)));
    }

    /// Begin what several objects have and the game plays as one where they stand close together (`crowd`). Which
    /// sounds these are.
    fn gathered(self: &Arc<Self>, asked: &[Asked], around: &Around, set: &mut Set) -> HashSet<i64> {
        let index = self.rules.index();
        let mut found = HashSet::new();
        if self.game.which != Which::Anno1800
            || asked.iter().map(|own| 1 + own.also.len()).sum::<usize>() < 2
            || index.gathers.is_empty()
        {
            return found;
        }
        let mut values = Vec::new();
        type Places = Vec<([f64; 3], usize)>;
        let mut all: Vec<(i64, Places)> = Vec::new();
        for (number, own) in asked.iter().enumerate() {
            let playing = self.playing(&own.cfg, &self.shows(&own.cfg, &own.play).0);
            let sounds = playing.loops.iter();
            for guid in sounds.flat_map(|list| index.sounds_of(&own.cfg.to_lowercase(), list)) {
                if !index.gathers.contains_key(&guid) {
                    continue;
                }
                let places = [own.place].into_iter().chain(own.also.iter().map(|own| own.0));
                let places = places.map(|own| (own, number));
                match all.iter_mut().find(|own| own.0 == guid) {
                    Some(own) => own.1.extend(places),
                    None => all.push((guid, places.collect())),
                }
            }
            values.push(playing.values);
        }
        for (guid, places) in all {
            let rule = index.gathers[&guid];
            let crowd = Crowd::of(rule, places.iter().map(|own| own.0).collect());
            let Some(crowd) = crowd.map(Arc::new) else { continue };
            // Stage the entire event before suppressing its independent fallback. A failed
            // cluster or member must not leave partial timelines in the result.
            let mut staged = Set::default();
            let mut begins = |guid: i64,
                              values: &Values,
                              source: SeatSource,
                              owner: usize,
                              list: String| {
                let Some(own) = self.event(guid, &self.told(values, around), &mut set.notes) else {
                    return false;
                };
                staged.names.push((own.name.clone(), list));
                let cfg = &asked[owner].cfg;
                staged
                    .ambient
                    .push(self.makes(&own, cfg, Seat { crowd: crowd.clone(), source })(0.0));
                true
            };
            let together = crowd.groups().iter().enumerate().all(|(number, own)| {
                let all: Vec<&Values> = own.iter().map(|&own| &values[places[own].1]).collect();
                let list = format!("ClusterEvent of {}", all.len());
                begins(
                    rule.event,
                    &self.rules.together(&all),
                    SeatSource::Group(number),
                    places[own[0]].1,
                    list,
                )
            });
            if together
                && places.iter().enumerate().all(|(i, &(_, owner))| {
                    begins(guid, &values[owner], SeatSource::Member(i), owner, String::new())
                })
            {
                set.takes(staged);
                found.insert(guid);
            }
        }
        found
    }

    pub fn set(self: &Arc<Self>, asked: &Asked, around: &Around) -> Set {
        self.set_without(asked, around, &HashSet::new())
    }

    /// *gathered*: what is begun already.
    fn set_without(
        self: &Arc<Self>,
        asked: &Asked,
        around: &Around,
        gathered: &HashSet<i64>,
    ) -> Set {
        let mut set = Set::default();
        let (cfg, place) = (&asked.cfg[..], asked.place);
        let (shows, sequence) = self.shows(cfg, &asked.play);
        let playing = self.playing(cfg, &shows);
        let told = self.told(&playing.values, around);
        let loops = self.of_lists(cfg, &playing.loops, &told, &mut set);
        let once = self.of_lists(cfg, &playing.once, &told, &mut set);
        let alone = loops.iter().filter(|own| !gathered.contains(&own.0));
        let which = self.game.which;
        // Anno 1800 queues each active loop on its owning object. The scene groups equal
        // CFGs for lookup, but a loop outside a cluster still needs each emitter position.
        // See sound.md, "Independent Anno 1800 placements".
        for (_, event) in alone {
            set.ambient.push(self.makes(event, cfg, place)(0.0));
            if which == Which::Anno1800 && event.is_looped {
                for &(at, _) in &asked.also {
                    set.ambient.push(self.makes(event, cfg, at)(0.0));
                }
            }
        }
        let mut cues = sequence.as_ref().map_or(vec![], |own| cues::of_sequence(cfg, own, which));
        for (file, plays) in &asked.files {
            if plays.is_none() {
                continue;
            }
            let Some(own) = self.sequences(file) else { continue };
            let plays = own.all.iter().find(|own| Some(own.id) == *plays);
            cues.extend(plays.into_iter().flat_map(|own| cues::of_sequence(file, own, which)));
        }
        cues.extend(asked.people.iter().flat_map(|own| cues::of_script(&self.acting(own), which)));
        let begins = |own: &(i64, Event)| Cue::of(cfg, sequence.as_ref(), own.0, 0.0, false);
        cues.extend(once.iter().map(begins));
        let mut events: HashMap<i64, Option<Event>> =
            once.into_iter().map(|(guid, own)| (guid, Some(own))).collect();
        for cue in &cues {
            let own = events.entry(cue.guid).or_insert_with(|| {
                let own = self.event(cue.guid, &told, &mut set.notes)?;
                set.names.push((own.name.clone(), String::new()));
                Some(own)
            });
            let Some(own) = own else { continue };
            let key = (cue.guid, cue.cfg.clone());
            set.events.entry(key).or_insert_with(|| self.makes(own, &cue.cfg, place));
        }
        events.values().flatten().for_each(|own| self.warm(own));
        let is_looped = |cue: &Cue| {
            events.get(&cue.guid).is_some_and(|own| own.as_ref().is_some_and(|own| own.is_looped))
        };
        let is_looped = |cue: Cue| {
            let own = cue.is_looped || is_looped(&cue);
            (cue, own)
        };
        set.cues = cues.into_iter().map(is_looped).collect();
        let played: HashSet<&str> = self.rules.lists().iter().copied().collect();
        let index = self.rules.index();
        let extras = index.lists_of(&cfg.to_lowercase()).into_iter();
        let extras = extras.filter(|own| !played.contains(&own[..]));
        set.extras = extras.map(|own| index.spelled(&own)).collect();
        set.values = playing.values;
        set
    }

    /// The sounds of one of `Set::extras` of that object, once.
    pub fn extra(self: &Arc<Self>, asked: &Asked, list: &str, around: &Around) -> Vec<Timeline> {
        let cfg = &asked.cfg[..];
        let values = self.playing(cfg, &self.shows(cfg, &asked.play).0).values;
        let told = self.told(&values, around);
        let mut set = Set::default();
        let list = list.to_lowercase();
        let found = self.of_lists(cfg, &[&list], &told, &mut set);
        set.notes.into_iter().for_each(|own| self.tells(own));
        found.iter().map(|own| self.makes(&own.1, "", asked.place)(0.0)).collect()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::curves::{self, Drives};
    use crate::shape::{drawn, shape};
    use anno_files::clock::{Part, Period};

    #[test]
    #[ignore = "reads installed Anno 1800 sound banks via ANNO_1800"]
    fn scene_placements() {
        let folder = std::env::var("ANNO_1800").unwrap();
        let library = Arc::new(Library::open(Path::new(&folder)).unwrap());
        // Both active events stay outside their cluster radii at this spacing.
        let left = Asked {
            cfg: "data/graphics/buildings/production/heavy_04/heavy_04.cfg".into(),
            place: [-11., 0., 0.],
            ..Default::default()
        };
        let right = Asked { place: [11., 0., 0.], ..left.clone() };
        let mut both = left.clone();
        both.also.push((right.place, 0.));
        let around = Around::default();
        let set = library.sets(&[both], &around);
        let separate = library.sets(&[left.clone(), right.clone()], &around);
        assert_eq!(set.ambient.len(), separate.ambient.len());
        assert!(!set.names.iter().any(|(_, list)| list.starts_with("ClusterEvent")));
        let mut sample = placement_blocks(&library, set, &left, &right, 3., 4.);
        assert!(sample(-11.)[0] > 0);
        let centre = sample(0.);
        assert!(centre[2] > 0 && centre[3] > 0);
        assert!(sample(11.)[1] > 0);
        assert!(sample(100.)[3] < 12);
        assert!(sample(-11.)[0] > 0);
    }

    fn placement_blocks<'a>(
        library: &'a Library,
        set: Set,
        left: &'a Asked,
        right: &'a Asked,
        y: f64,
        z: f64,
    ) -> impl FnMut(f64) -> [usize; 4] + 'a {
        let mut mix = crate::mixer::Mixer::new(set.ambient, library.ears());
        mix.trace_direct();
        move |x| {
            library.looks(View {
                place: [x, y, z],
                ahead: [0., -0.6, -0.8],
                edges: Some([1., 0.6]),
            });
            let mut counts = [0; 4];
            for _ in 0..12 {
                let data = mix.render(2400, 1.);
                let signal = data.iter().flatten().any(|&value| value != 0);
                let a = mix.audible().contains(&left.place);
                let b = mix.audible().contains(&right.place);
                for (n, heard) in counts.iter_mut().zip([a, b, a && b, signal]) {
                    *n += usize::from(heard);
                }
            }
            println!("listener x={x}, blocks [left, right, both, output] {counts:?}");
            counts
        }
    }

    #[test]
    #[ignore = "reads installed Anno 1800 sound banks via ANNO_1800"]
    fn scene_cluster_members() {
        let folder = std::env::var("ANNO_1800").unwrap();
        let library = Arc::new(Library::open(Path::new(&folder)).unwrap());
        let left = Asked {
            cfg: "data/graphics/buildings/production/heavy_04/heavy_04.cfg".into(),
            place: [-4., 0., 0.],
            ..Default::default()
        };
        let right = Asked { place: [4., 0., 0.], ..left.clone() };
        let mut both = left.clone();
        both.also.push((right.place, 0.));
        both.also.extend([30., 36.].map(|x| ([x, 0., 0.], 0.)));
        let around = Around::default();
        let set = library.sets(&[both], &around);
        println!("events {:?}", set.names);
        assert!(set.names.iter().any(|(_, list)| list.starts_with("ClusterEvent")));
        let centre = placement_blocks(&library, set, &left, &right, 1.5, 2.)(0.);
        assert!(centre[2] > 0 && centre[3] > 0);
    }

    #[test]
    #[ignore = "reads installed Anno 1800 sound banks via ANNO_1800"]
    fn the_power_plant_contributes_after_four_other_buildings() {
        let folder = std::env::var("ANNO_1800").unwrap();
        let library = Arc::new(Library::open(Path::new(&folder)).unwrap());
        let buildings = [
            "production/heavy_10/heavy_10",
            "special/harbor_14/harbor_14_01",
            "special/harbor_15/harbor_15",
            "special/harbor_14/harbor_14_02",
            "public/electricity_01/electricity_01",
        ];
        let asked = buildings.map(|file| Asked {
            cfg: format!("data/graphics/buildings/{file}.cfg"),
            ..Default::default()
        });
        let around = Around::default();
        let alone = library.sets(&asked[4..], &around);
        let before = library.sets(&asked[..4], &around);
        let together = library.sets(&asked, &around);
        let unique: Vec<_> = alone.names.iter().filter(|n| !before.names.contains(n)).collect();
        println!("Power plant events {unique:?}");
        assert!(!unique.is_empty());
        assert!(unique.iter().all(|n| together.names.contains(n)));
    }

    /// The middle of each part of the day.
    fn periods() -> [Period; 4] {
        [(Part::Sunrise, 0.5), (Part::Day, 1.0), (Part::Sunset, 0.5), (Part::Night, 0.0)]
            .map(|(part, daylight)| Period { part, progress: 0.5, daylight })
    }

    /// So many metres high the camera is while an object is heard.
    const HEIGHTS: [f64; 7] = [3.0, 10.0, 20.0, 35.0, 60.0, 100.0, 200.0];

    /// It looks at what is at 0 from there: so many metres high, so many away on the ground.
    fn view(high: f64, away: f64) -> View {
        let long = high.hypot(away);
        View { place: [0.0, high, away], ahead: [0.0, -high / long, -away / long], edges: None }
    }

    fn span(own: [f64; 2], dots: usize) -> String {
        format!("{:.dots$}..{:.dots$}", own[0] + 0.0, own[1] + 0.0)
    }

    fn spans(own: &[[f64; 2]], dots: usize) -> String {
        let mut all: Vec<_> = own.iter().map(|own| format!("'{}'", span(*own, dots))).collect();
        all.sort();
        format!("[{}]", all.join(", "))
    }

    fn waits(own: &tree::Wait) -> String {
        format!("wait {:.3}+{}", own.least, span(own.range, 3))
    }

    /// A line for each node of a sound.
    fn told_tree(own: Option<&Item>, at: &str, lines: &mut Vec<String>) {
        let Some(own) = own else { return lines.push(format!("{at} -")) };
        let inside = |all: &[&Item], lines: &mut Vec<String>| {
            let all = all.iter().enumerate();
            all.for_each(|(number, own)| told_tree(Some(own), &format!("{at}.{number}"), lines));
        };
        match own {
            Item::Voice(own) => lines.push(format!(
                "{at} V {} media {} from {} lang {} silence {:.3} loops {}+{}..{} dB {:.2} +{} cents {:.1} +{} {}",
                own.id,
                own.source.media,
                own.source.stream,
                u8::from(own.source.is_speech),
                own.source.silence.unwrap_or(0.0),
                own.loops,
                own.loops_range[0],
                own.loops_range[1],
                own.volume + 0.0,
                spans(&own.volume_ranges, 2),
                own.pitch + 0.0,
                spans(&own.pitch_ranges, 1),
                waits(&own.wait)
            )),
            Item::Row(own) => {
                let turns = &own.turns;
                let weights: Vec<_> = own.choices.iter().map(|own| own.0).collect();
                lines.push(format!(
                    "{at} R {} random {} on {} loops {}+{}..{} between {:.1}+{} mode {} avoid {} shuffle {} over {} \
                     back {} global {} {} weights {weights:?}",
                    own.id,
                    u8::from(turns.mode == 0),
                    u8::from(own.is_continuous()),
                    turns.loops,
                    turns.loops_range[0],
                    turns.loops_range[1],
                    turns.transition,
                    span(turns.transition_range, 1),
                    turns.transition_mode,
                    turns.avoid_repeat,
                    turns.random_mode,
                    u8::from(own.starts_over()),
                    u8::from(own.turns_back()),
                    u8::from(own.is_global()),
                    waits(&own.wait)
                ));
                for (number, own) in own.choices.iter().enumerate() {
                    told_tree(own.1.as_ref(), &format!("{at}.{number}"), lines);
                }
            }
            Item::Layer(wait, own) => {
                lines.push(format!("{at} L {} of {}", waits(wait), own.len()));
                inside(&own.iter().collect::<Vec<_>>(), lines);
            }
            Item::Turned(own) => {
                lines.push(format!("{at} S {} {}", own.id, waits(&own.wait)));
                inside(&own.nodes.iter().filter_map(|own| own.0.as_ref()).collect::<Vec<_>>(), lines);
            }
            Item::Chance(share, own) => {
                lines.push(format!("{at} C {share:.3}"));
                inside(&[own], lines);
            }
            Item::Jumps(to, own) => {
                let [least, most] = to.range;
                lines.push(format!("{at} J {:.3}+{least:.3}..{most:.3}", to.base));
                inside(&[own], lines);
            }
            Item::Late(range, own) => {
                lines.push(format!("{at} T {}..{}", range[0], range[1]));
                inside(&[own], lines);
            }
        }
    }

    fn told_event(guid: i64, own: Option<&Event>, lines: &mut Vec<String>) {
        let Some(own) = own else { return lines.push(format!("EVENT {guid} NONE")) };
        lines.push(format!("EVENT {guid} {} looped {}", own.name, u8::from(own.is_looped)));
        for (number, (after, item)) in own.playback.items.iter().enumerate() {
            let at = format!("EVENT {guid} [{number}]");
            lines.push(format!("{at} after {after:.3}"));
            told_tree(Some(item), &at, lines);
        }
    }

    /// Which sounds of both games begin somewhere in the middle, and which actions of that kind are not played.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn sounds_begin_in_the_middle() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            let is_old = own.game.which == Which::Anno1800;
            let told = own.told(&Values::default(), &Around::default());
            let (mut jumping, mut lines) = (Vec::new(), Vec::new());
            let (mut not_played, mut all) = (0, 0);
            for &guid in own.rules().index().audio.keys() {
                let mut notes = Vec::new();
                let Some(event) = own.event(guid, &told, &mut notes) else { continue };
                all += 1;
                let left = |own: &&String| own.contains("0x1e03");
                let more = event.playback.notes.iter().filter(left).count();
                not_played += notes.iter().filter(left).count().max(more);
                let before = lines.len();
                told_event(guid, Some(&event), &mut lines);
                let has = lines[before..].iter().any(|own| own.contains(" J "));
                jumping.extend(has.then(|| event.name.clone()));
            }
            jumping.sort_unstable();
            println!("{folder}: {} of {all} jump, {not_played} not played", jumping.len());
            jumping.iter().for_each(|own| println!("  {own}"));
            assert_eq!(!jumping.is_empty(), is_old);
        }
    }

    /// ANNO_GAMES: folders of games, `;` between them. What the weapons and buildings of both games have, and what a show
    /// plays on what has nothing.
    #[test]
    #[ignore = "reads the installed games"]
    fn what_shows_have_to_play() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            let is_old = own.game.which == Which::Anno1800;
            let asks: &[(Whose, What)] = &if is_old {
                let file = |own: &str| Whose::File(own.into());
                let bomb = "data/graphics/effects/military/projectiles/projectile_bomb_01.cfg";
                let ship = "data/dlc11/graphics/vehicle/airships/airship_agile_medium/airship_agile_medium_attack.cfg";
                vec![
                    (Whose::Asset(101955), What::Launch),
                    (Whose::Asset(101955), What::Impact),
                    (file(bomb), What::Launch),
                    (file(bomb), What::Impact),
                    (file(bomb), What::Volley),
                    (file(ship), What::Moves),
                ]
            } else {
                let rock = "data/dlc01/graphics/library/effects/smoke/smoke_volcano_rock_01.cfg";
                let rock = || Whose::File(rock.into());
                // The stone of the onager has no launch: that sound stands in the track with which the onager fires.
                vec![
                    (Whose::Asset(26295), What::Launch),
                    (Whose::Asset(26295), What::Impact),
                    (Whose::Sound(50223), What::Launch),
                    (rock(), What::Launch),
                    (rock(), What::Impact),
                ]
            };
            for (whose, what) in asks {
                let found = own.happens(whose, *what, &Around::default());
                let names: Vec<_> =
                    found.iter().map(|own| (&own.name, own.is_looped, own.voices)).collect();
                eprintln!("{what:?} of {whose:?}: {names:?}");
                assert_eq!(
                    names.is_empty(),
                    (whose, what) == (&Whose::Asset(26295), &What::Launch)
                );
            }
            // How many of the objects have a sound for it, and from which list.
            let index = own.rules().index();
            let all: Vec<&String> =
                index.shown.keys().filter(|own| own.contains("/buildings/")).collect();
            let mut has_all = true;
            // What is played by an object that has none of its own.
            let nobody = Whose::Asset(0);
            // Only one of the two games has a volcano.
            let erupts = own.happens(&nobody, What::Erupts, &Around::default());
            eprintln!(
                "Erupts: {:?}",
                erupts.iter().map(|own| (&own.name, own.is_looped, own.voices)).collect::<Vec<_>>()
            );
            assert_eq!(erupts.iter().any(|own| own.voices > 0), !is_old);
            use What::{
                Blows, Built, Burns, Explodes, Knocks, Lands, Pulls, Repaired, Ruined, Shakes,
                Shot, Upgraded,
            };
            for what in [
                Built, Upgraded, Ruined, Shot, Explodes, Burns, Shakes, Lands, Knocks, Blows, Pulls,
            ] {
                let begins = std::time::Instant::now();
                let found = own.happens(&nobody, what, &Around::default());
                let took = begins.elapsed().as_millis();
                let names: Vec<_> = found
                    .iter()
                    .map(|own| (&own.name, own.is_looped, own.voices, own.louder))
                    .collect();
                eprintln!("{what:?} without a list: {names:?}, found in {took} ms");
                assert!(found.iter().any(|own| own.voices > 0), "{what:?} is silent");
            }
            for what in [Built, Upgraded, Ruined, Shot, Repaired, Explodes, Burns, Shakes] {
                let (mut lists, mut names) = (BTreeMap::new(), BTreeMap::new());
                for cfg in &all {
                    let whose = Whose::File((*cfg).clone());
                    let Some((guid, list)) = own.list_for(&whose, what) else { continue };
                    *lists.entry((list, index.has_ruin(guid))).or_insert(0) += 1;
                    for one in own.happens(&whose, what, &Around::default()) {
                        let known = names.entry(one.name.clone());
                        known.or_insert((0, one.voices, one.is_looped)).0 += 1;
                    }
                }
                let count: usize = lists.values().sum();
                let many = all.len();
                eprintln!("{what:?}: {count} of {many}; list and whether it has a ruin: {lists:?}");
                names.iter().for_each(|own| eprintln!("  {own:?}"));
                // Some only set a state, of the music: those have no voice. The ground of Anno 1800 never shakes, and in
                // Anno 117 nothing explodes.
                let is_heard = names.values().any(|own: &(usize, usize, bool)| own.1 > 0);
                has_all &= is_heard != (what == if is_old { Shakes } else { Explodes });
            }
            use What::{
                Copied, GivenBack, Left, MoveBegun, Moved, Refused, Selected, Turned, WayBegun,
                WayGivenUp,
            };
            // What a player hears while building: how many buildings, and how many streets, have which sound for it.
            let is_street =
                |own: &&i64| index.template_of.get(own).is_some_and(|own| own.as_str() == "Street");
            let streets: Vec<Whose> =
                index.template_of.keys().filter(is_street).map(|own| Whose::Asset(*own)).collect();
            let buildings: Vec<Whose> =
                all.iter().map(|own| Whose::File((**own).clone())).collect();
            for (what, all) in [
                (Refused, &buildings),
                (MoveBegun, &buildings),
                (Moved, &buildings),
                (GivenBack, &buildings),
                (Turned, &buildings),
                (Copied, &buildings),
                (Left, &buildings),
                (Selected, &buildings),
                (WayBegun, &streets),
                (WayGivenUp, &streets),
                (Built, &streets),
            ] {
                let mut names = BTreeMap::<String, usize>::new();
                for own_sounds in all.iter().map(|one| own.happens(one, what, &Around::default())) {
                    own_sounds.into_iter().for_each(|one| *names.entry(one.name).or_default() += 1);
                }
                eprintln!("{what:?} of {}: {names:?}", all.len());
                // The lists for these are empty in the shipped files: silent in the game too.
                let is_silent = what == if is_old { WayGivenUp } else { GivenBack };
                has_all &= names.is_empty() == is_silent;
            }
            eprintln!("problems {:?}", own.problems());
            assert!(has_all, "nothing to play");
        }
    }

    /// ANNO_GAMES as above. A ship of Anno 1800 that flies tells its speed, and no part of its hum is silent.
    #[test]
    #[ignore = "reads the installed games"]
    fn a_ship_that_flies_tells_its_speed() {
        let folders = std::env::var("ANNO_GAMES").unwrap();
        let own = Library::open(Path::new(folders.split(';').next().unwrap())).unwrap();
        assert!(own.game.which == Which::Anno1800);
        let ship = "data/dlc11/graphics/vehicle/airships/airship_agile_medium/airship_agile_medium_attack.cfg";
        let guid = own.rules().index().assets_of(ship)[0];
        let told = own.rules().values(guid, What::Moves);
        assert!(told.len() == 1 && told.values().all(|speed| *speed > 0.0), "{told:?}");
        assert!(own.rules().values(guid, What::Launch).is_empty());
        let found = own.happens(&Whose::File(ship.into()), What::Moves, &Around::default());
        let voices: Vec<_> = found.iter().map(|own| (&own.name, own.voices)).collect();
        println!("SHIP {guid}: {told:?} {voices:?}, problems {:?}", own.problems());
        assert!(!own.problems().iter().any(|own| own.contains("plays nothing")));
    }

    /// ANNO_GAMES as above. The voices in each language that can be picked: whether every recording that a
    /// sound names is there in that folder, and some of them read.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn the_voices_of_every_language_are_there() {
        use anno_files::language::{Languages, takes};
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let all = Languages::read(&game).unwrap();
            let mut firsts = HashSet::new();
            for name in &all.names {
                takes(game.which, Some((all.clone(), name.clone())));
                let own = Library::open(folder.as_ref()).unwrap();
                let told = own.told(&Values::new(), &Around::default());
                let (mut speech, mut events) = (HashMap::new(), 0);
                for (&guid, audio) in &own.rules().index().audio {
                    // Of the 22,613 of Anno 1800 only what people murmur: each is asked of its bank.
                    if game.which == Which::Anno1800 && !audio.name.starts_with("wwe_voc_mur") {
                        continue;
                    }
                    let Some(event) = own.event(guid, &told, &mut Vec::new()) else { continue };
                    let before = speech.len();
                    let voices = event.playback.voices();
                    let spoken = voices.iter().filter(|own| own.source.is_speech);
                    speech.extend(spoken.map(|own| (own.source.media, own.source)));
                    events += usize::from(speech.len() > before);
                }
                let mut speech: Vec<Source> = speech.into_values().collect();
                let all = speech.len();
                // The short ones of Anno 1800 lie whole in the bank.
                speech.retain(|source| own.rules().file(source).is_some());
                println!("{} of {all} in a bank", all - speech.len());
                speech.sort_unstable_by_key(|own| own.media);
                let file = |source: &Source| own.rules().file(source).unwrap();
                let lost = speech.iter().filter(|source| !own.game.has(&file(source))).count();
                let some: Vec<_> =
                    speech.iter().filter(|source| own.game.has(&file(source))).collect();
                assert!(some.len() > 100, "{name}: {} of {}", some.len(), speech.len());
                let mut seconds = 0.0;
                for source in some.iter().step_by(some.len() / 5).take(5) {
                    seconds += own.read(source, &[]).unwrap().seconds();
                }
                let first = file(some[0]);
                println!(
                    "VOICES {name}: {}, {} recordings of {events} sounds, {lost} not there, five last {seconds:.1} s",
                    first.rsplit('/').nth(1).unwrap(),
                    speech.len()
                );
                firsts.insert(first.rsplit('/').nth(1).unwrap().to_owned());
            }
            takes(game.which, None);
            assert_eq!(firsts.len(), 4);
        }
    }

    /// ANNO_GAMES as above. The numbers of the sides stand in the exe, and only Anno 1800 has them so far.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn the_sides_are_in_the_exe() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            let wanted = (own.game.which == Which::Anno1800).then(crate::side::tests::numbers);
            let found = own.rules().sides();
            assert_eq!(found.is_some(), wanted.is_some(), "{folder}: {:?}", own.problems());
            let far = found.zip(wanted).map(|(own, wanted)| own.furthest(&wanted));
            assert!(far.is_none_or(|own| own < 1e-6), "{folder}: {found:?}");
        }
    }

    /// ANNO_GAMES as above. Which sounds have copies for echoes that are played, and which ones are told and not played.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn what_has_an_echo() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            let is_1800 = own.game.which == Which::Anno1800;
            let far = own.rules().echoes().map(|own| own.furthest(&crate::echo::tests::numbers()));
            assert_eq!(far.map(|own| own < 1e-6), is_1800.then_some(true), "{far:?}");
            let told = own.told(&Values::new(), &Around::default());
            let mut count: std::collections::BTreeMap<String, (usize, String)> = Default::default();
            let (mut all, mut with) = (0, 0);
            for (&guid, audio) in &own.rules().index().audio {
                let Some(event) = own.event(guid, &told, &mut Vec::new()) else { continue };
                let notes = event.playback.notes.iter().filter(|own| own.contains("the echoes of"));
                for note in notes {
                    count.entry(format!("note: {note}")).or_default().0 += 1;
                }
                for voice in event.playback.voices() {
                    all += 1;
                    with += usize::from(!voice.echoes.is_empty());
                    let is_placed = voice.side.placing.by_place != 0;
                    for echo in &voice.echoes {
                        let of = if echo.is_of_bus { "of a bus" } else { "its own" };
                        let has = |of| echo.live.iter().any(|own| own.drives == of);
                        let far = if echo.is_of_bus { Drives::Volume } else { Drives::FarSend };
                        let name = format!(
                            "{} {of}, placed {is_placed}, by distance {}, send {:.0}",
                            echo.bus,
                            has(far),
                            echo.send
                        );
                        let entry = count.entry(name).or_default();
                        (entry.0, entry.1) =
                            (entry.0 + 1, format!("{} {:.1}", audio.name, echo.more));
                    }
                }
            }
            for (name, (count, one)) in count {
                println!("ECHO {name}: {count}, as {one}");
            }
            println!("ECHOES {folder}: {with} of {all} sounds");
            assert_eq!(with > 0, is_1800);
        }
    }

    /// ANNO_GAMES and ANNO_OBJECTS as above. What the echoes change in how loud an object is.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn how_loud_the_echoes_are() {
        const SECONDS: usize = 6;
        const BLOCK: usize = 2400;
        let count: usize = std::env::var("ANNO_OBJECTS").unwrap().parse().unwrap();
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Arc::new(Library::open(Path::new(folder)).unwrap());
            let mut all: Vec<_> = own.rules().index().shown.keys().cloned().collect();
            all.sort_unstable();
            all.retain(|cfg| {
                let lists = own.playing(cfg, &own.shows(cfg, &Play::default()).0).loops;
                lists.iter().any(|list| !own.rules().index().sounds_of(cfg, list).is_empty())
            });
            let mut took = [0.0; 2];
            for cfg in all.iter().step_by(all.len().div_ceil(count)) {
                let asked = Asked { cfg: cfg.clone(), ..Asked::default() };
                let mut heard = |has_echo: bool| {
                    own.engine.iter().for_each(|own| own.begins_again());
                    let set = own.set(&asked, &Around::default());
                    let mut ears = own.ears();
                    ears.echoes = ears.echoes.filter(|_| has_echo);
                    let mut mixer = crate::mixer::Mixer::new(set.ambient, ears);
                    let begun = std::time::Instant::now();
                    let blocks = SECONDS * crate::clip::RATE as usize / BLOCK;
                    let mut sound = Vec::new();
                    (0..blocks).for_each(|_| sound.extend(mixer.render(BLOCK, 1.0)));
                    took[usize::from(has_echo)] += begun.elapsed().as_secs_f64();
                    let each = || sound.iter().flatten().map(|own| f64::from(*own));
                    let sum: f64 = each().map(|own| own * own).sum();
                    let middle = (sum / (2 * sound.len()) as f64).sqrt() / f64::from(i16::MAX);
                    let most = each().fold(0.0, |most: f64, own| most.max(own.abs()));
                    [20.0 * middle.max(1e-6).log10(), most / f64::from(i16::MAX)]
                };
                for far in [10.0, 60.0] {
                    own.looks(view(far * 0.6, far * 0.8));
                    let (was, now) = (heard(false), heard(true));
                    let more = now[0] - was[0];
                    println!(
                        "LOUD {far} m: {:6.1} {more:+5.2} dB, most {:.2} {:.2} {cfg}",
                        was[0], was[1], now[1]
                    );
                    if own.game.which == Which::Anno117 {
                        assert_eq!(was, now, "{cfg}");
                    }
                }
            }
            println!("LOUD {folder}: took {:.2} s without, {:.2} with", took[0], took[1]);
        }
    }

    /// ANNO_GAMES as above. Which sounds have a cone, and how much quieter they are for the cameras of `HEIGHTS`, as far
    /// away on the ground as they are high and three times as far.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn what_goes_up_is_quieter_from_beside_it() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            let cones = own.rules().cones();
            let far = cones.map(|own| own.furthest(&crate::cone::tests::numbers()));
            let is_1800 = own.game.which == Which::Anno1800;
            assert_eq!(
                far.map(|own| own < 1e-6),
                is_1800.then_some(true),
                "{far:?} {:?}",
                own.problems()
            );
            let (hearing, index) = (own.hearing.clone().unwrap(), own.rules().index());
            let told = own.told(&Values::new(), &Around::default());
            let mut count: std::collections::BTreeMap<String, (usize, HashSet<i64>, String)> =
                Default::default();
            let mut all = 0;
            for (&guid, audio) in &index.audio {
                let Some(event) = own.event(guid, &told, &mut Vec::new()) else { continue };
                for voice in event.playback.voices() {
                    all += 1;
                    let Some(cone) = voice.side.cone else { continue };
                    let placing = &voice.side.placing;
                    let name = format!("{cone:?} {:?} by {}", placing.around, placing.by_place);
                    let entry = count.entry(name).or_default();
                    entry.0 += 1;
                    entry.1.insert(guid);
                    entry.2 = audio.name.clone();
                    let Some(numbers) = cones.filter(|_| entry.0 == 1) else { continue };
                    let heard = [1.0, 3.0].map(|far| {
                        HEIGHTS.map(|high| {
                            let way = hearing.ear(&view(high, high * far)).map(|own| -own);
                            let share = numbers.share(&cone, way, [0.0, 1.0, 0.0]);
                            format!("{:.1}", share * cone.outside)
                        })
                    });
                    println!("CONE {cone:?} from {HEIGHTS:?} m: {heard:?} dB");
                }
            }
            println!("SOUNDS {all}, {folder}");
            for (name, (voices, guids, one)) in count {
                println!("GOES {voices} voices, {} sounds, as {one}: {name}", guids.len());
            }
        }
    }

    /// ANNO_GAMES as above. Where the sounds of all objects play.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn where_the_sounds_of_objects_play() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            let index = own.rules().index();
            let mut lists: HashMap<i64, HashSet<&str>> = HashMap::new();
            for cfg in index.shown.keys() {
                for list in own.rules().lists() {
                    let found = index.sounds_of(cfg, list);
                    found.into_iter().for_each(|own| {
                        lists.entry(own).or_default().insert(*list);
                    });
                }
            }
            let mut count: std::collections::BTreeMap<String, (usize, HashSet<i64>, String)> =
                Default::default();
            for &guid in lists.keys() {
                let own_event =
                    own.event(guid, &own.told(&Values::new(), &Around::default()), &mut Vec::new());
                let Some(event) = own_event else { continue };
                for voice in event.playback.voices() {
                    let side = &voice.side;
                    if let Some(path) = &side.placing.path {
                        let first = path.points.first().map(|own| own.0);
                        let moves = path.points.iter().any(|own| Some(own.0) != first);
                        let spreads = path.spreads.iter().flatten().any(|own| *own != 0.0);
                        // Bit 1: it goes on when its last point is reached (0x144a58a1b).
                        let goes_on = path.points.len() > 2 || path.mode & 2 != 0 && spreads;
                        let is_ours = own.rules().sides().is_some();
                        assert!(!is_ours || !(moves || goes_on), "{guid}: {path:?}");
                        assert!(!is_ours || path.lists.len() == 1, "{guid}: {path:?}");
                    }
                    let path = side.placing.path.as_ref().map(|own| (own.points.clone(), own.mode));
                    let name = format!(
                        "{:?} by {} pan {} fades {} across {} share {:?} width {} focus {} path {}",
                        side.placing.around,
                        side.placing.by_place,
                        side.placing.panning,
                        side.placing.fades,
                        side.across,
                        side.share,
                        side.width.is_some(),
                        side.focus.is_some(),
                        path.map_or("none".into(), |own| format!("{own:?}")
                            [..90.min(format!("{own:?}").len())]
                            .to_owned()),
                    );
                    let entry = count.entry(name).or_default();
                    entry.0 += 1;
                    entry.1.insert(guid);
                    entry.2 = index.audio.get(&guid).map_or("", |own| &own.name[..]).to_owned();
                }
            }
            println!("SOUNDS {} of objects, {folder}", lists.len());
            for (name, (voices, guids, one)) in count {
                println!("PLAYS {voices} voices, {} sounds, as {one}: {name}", guids.len());
            }
        }
    }

    /// ANNO_GAMES as above. The sounds that objects have from the start and that the values make silent, at rest and at
    /// work, and those at work that no camera hears.
    #[test]
    #[ignore]
    fn the_sounds_that_are_silent() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            // Without the rules nobody works, and all of them rest.
            let lost: Vec<_> =
                own.problems().into_iter().filter(|own| own.contains("NOT FOUND")).collect();
            assert!(lost.is_empty(), "{folder}: {lost:?}");
            let index = own.rules().index();
            let mut found: HashMap<i64, (usize, Values)> = HashMap::new();
            for cfg in index.shown.keys() {
                let playing = own.playing(cfg, &Shows::default());
                for list in playing.loops {
                    index.sounds_of(cfg, list).into_iter().for_each(|own| {
                        found.entry(own).or_insert((0, playing.values.clone())).0 += 1;
                    });
                }
            }
            let mut all: Vec<_> = found.into_iter().collect();
            all.sort_unstable_by_key(|own| own.0);
            println!("SOUNDS {}", all.len());
            let hearing = own.hearing.clone().unwrap();
            let mut heard = [0; HEIGHTS.len()];
            let mut works_of = Vec::new();
            let own_silence = own.rules().unsaid().unwrap().silent;
            for (guid, (objects, rests)) in all {
                // What is 0 at rest is a percentage.
                let work = |own: (&u32, &f64)| (*own.0, if *own.1 == 0.0 { 100.0 } else { *own.1 });
                let works: Values = rests.iter().map(work).collect();
                let mut notes = Vec::new();
                let [rest, work] = [&rests, &works].map(|values| {
                    own.event(guid, &own.told(values, &Around::default()), &mut notes)
                });
                works_of.push((guid, works));
                let count = |own: &Option<Event>| own.as_ref().map_or(0, |own| own.voices);
                let name = index.audio.get(&guid).map_or("", |own| &own.name[..]);
                let voices = work.as_ref().map_or(vec![], |own| own.playback.voices());
                let hears = HEIGHTS.map(|high| {
                    let values = hearing.values(&view(high, high), [0.0; 3]);
                    voices.iter().any(|own| {
                        own.volume
                            + crate::curves::sum(&own.live, Drives::Volume, &values)
                            + crate::curves::sum(&own.live, Drives::Fade, &values)
                            > own_silence / 2.0
                    })
                });
                heard.iter_mut().zip(hears).for_each(|(sum, own)| *sum += usize::from(own));
                let (rest, work) = (count(&rest), count(&work));
                if rest == 0 || work == 0 {
                    println!(
                        "SILENT {guid} {name}: {objects} objects, {rest} at rest, {work} at work {notes:?}"
                    );
                } else if !hears.contains(&true) {
                    println!("NOWHERE {guid} {name}: {objects} objects, {work} at work {notes:?}");
                    for curve in voices.iter().flat_map(|own| &own.live) {
                        let adds = HEIGHTS.map(|high| {
                            let values = hearing.values(&view(high, high), [0.0; 3]);
                            curves::sum(std::slice::from_ref(curve), curve.drives, &values)
                        });
                        println!("    follows {}: {adds:?} dB", curve.parameter);
                    }
                } else if !hears[..3].contains(&true) {
                    println!("FAR {guid} {name}: {objects} objects, {hears:?}");
                }
            }
            println!("HEARD from {HEIGHTS:?} m: {heard:?}");
            by_place_and_time(&own, &works_of);
        }
    }

    /// How many of those sounds at work are silent in each region and part of the day, and which only there.
    fn by_place_and_time(own: &Library, all: &[(i64, Values)]) {
        let silent = |around: &Around| -> HashSet<i64> {
            let plays = |guid: i64, values: &Values| {
                own.event(guid, &own.told(values, around), &mut Vec::new())
                    .is_some_and(|own| own.voices > 0)
            };
            all.iter().filter(|own| !plays(own.0, &own.1)).map(|own| own.0).collect()
        };
        let always = silent(&Around::default());
        println!("SILENT where nobody tells the place and the time: {}", always.len());
        for region in own.rules().known().unwrap().names() {
            for period in periods() {
                let there = silent(&Around { region: Some(region.clone()), period: Some(period) });
                let mut only: Vec<_> = there.difference(&always).copied().collect();
                only.sort_unstable();
                let more = always.difference(&there).count();
                println!(
                    "SILENT {region} {:?}: {}, {more} of the others play, {only:?}",
                    period.part,
                    there.len()
                );
            }
        }
    }

    /// ANNO_GAMES as above. What counts where the banks say nothing stands in the exe of each game.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn what_the_banks_leave_open_is_in_the_exe() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            // 127 times what doubling is in decibels, as the exe has it.
            let is_1800 = own.game.which == Which::Anno1800;
            let silent = if is_1800 { -4096.0 } else { -f64::from(127.0 * 6.020_600_3_f32) };
            let wanted = crate::bank::Unsaid {
                chance: 100.0,
                loops: 1,
                silent,
                share: is_1800.then_some(100.0),
                stretch: (!is_1800).then_some(1.0),
                ranks: if is_1800 { [Some(50.0), Some(-10.0)] } else { [None; 2] },
            };
            assert_eq!(own.rules().unsaid(), Some(wanted), "{folder}: {:?}", own.problems());
        }
    }

    /// ANNO_GAMES as above; ANNO_OBJECTS: so many objects of each, spread over all that sound. What
    /// their filters leave of them so far from the ear: all of it and its high tones, in decibels,
    /// against the same without filters; then the time that both take.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn how_far_sounds_lose_their_high_tones() {
        use crate::filter::tests::{numbers, numbers_117};
        use crate::filter::{Chain, Numbers};
        const SECONDS: usize = 8;
        const BLOCK: usize = 2400;
        const QUIET: f64 = 0.5; // enough room, and still more than the steps of the output
        const FAR: [f64; 3] = [5.0, 50.0, 200.0];
        let count: usize = std::env::var("ANNO_OBJECTS").unwrap().parse().unwrap();
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Arc::new(Library::open(Path::new(folder)).unwrap());
            let found = own.rules().filters().unwrap();
            let wanted = if own.game.which == Which::Anno1800 { numbers() } else { numbers_117() };
            assert_eq!(found, wanted, "{folder}");
            let hearing = own.hearing.clone().unwrap();
            let far = |view: &View| hearing.values(view, [0.0; 3])[&0];
            let views = FAR.map(|wanted| {
                let mut away = wanted;
                for _ in 0..50 {
                    away *= wanted / far(&view(away * 0.6, away * 0.8));
                }
                view(away * 0.6, away * 0.8)
            });
            let mut all: Vec<_> = own.rules().index().shown.keys().cloned().collect();
            all.sort_unstable();
            all.retain(|cfg| {
                let lists = own.playing(cfg, &own.shows(cfg, &Play::default()).0).loops;
                lists.iter().any(|list| !own.rules().index().sounds_of(cfg, list).is_empty())
            });
            let mut took = [0.0; 2];
            for cfg in all.iter().step_by(all.len().div_ceil(count)) {
                let asked = Asked { cfg: cfg.clone(), ..Asked::default() };
                // The levels of all of it and of its tones above about 4 kHz.
                let mut heard = |filters: Option<Numbers>| {
                    own.engine.iter().for_each(|own| own.begins_again());
                    let set = own.set(&asked, &Around::default());
                    let mut ears = own.ears();
                    ears.filters = filters;
                    let mut mixer = crate::mixer::Mixer::new(set.ambient, ears);
                    let begun = std::time::Instant::now();
                    let blocks = SECONDS * crate::clip::RATE as usize / BLOCK;
                    let mut sound = Vec::new();
                    (0..blocks).for_each(|_| sound.extend(mixer.render(BLOCK, QUIET)));
                    took[usize::from(filters.is_some())] += begun.elapsed().as_secs_f64();
                    let mut sound: Vec<_> = sound.iter().map(|own| own.map(f64::from)).collect();
                    let level = |all: &[[f64; 2]]| {
                        let sum: f64 = all.iter().flatten().map(|own| own * own).sum();
                        let middle = (sum / (2 * all.len()) as f64).sqrt();
                        20.0 * (middle / QUIET / f64::from(i16::MAX)).max(1e-6).log10()
                    };
                    let whole = level(&sound);
                    Chain::default().run(&mut sound, &[0.0, 63.5], &found);
                    [whole, level(&sound)]
                };
                let mut told = Vec::new();
                for view in views {
                    own.looks(view);
                    let ([was, high_was], [now, high]) = (heard(None), heard(Some(found)));
                    let more = [now - was, high - high_was];
                    told.push(format!(
                        "{was:6.1} {:+6.1}, high {high_was:6.1} {:+6.1}",
                        more[0], more[1]
                    ));
                }
                println!("HIGH {} {cfg}", told.join(" | "));
            }
            let sounds = 3 * all.iter().step_by(all.len().div_ceil(count)).count() * SECONDS;
            let [plain, more] = took.map(|own| own * 1000.0 / sounds as f64);
            println!("TIME for each second: {plain:.2} ms, with filters {more:.2} ms");
            println!("PROBLEMS {:?}", own.problems());
        }
    }

    /// ANNO_GAMES as above. Each sound with a node whose curves by distance are longer than written, and by how much.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn which_sounds_are_heard_from_further_away() {
        use crate::bank::{Prop, Reach, object};
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            let mut told = Vec::new();
            for (guid, audio) in &own.rules().index().audio {
                let Some(event) = own.event(*guid, &Situation::default(), &mut Vec::new()) else {
                    continue;
                };
                let banks: Vec<&Bank> = event.banks.iter().map(|own| &**own).collect();
                let voices = event.playback.voices();
                let mut found: Vec<_> = voices
                    .iter()
                    .filter_map(|voice| {
                        let mut node = object(&banks, voice.id)?;
                        while node.reach == Reach::Inherited {
                            node = object(&banks, node.parent)?;
                        }
                        let is_far = matches!(node.reach, Reach::By(_));
                        node.props.get(Prop::Stretch).filter(|_| is_far)
                    })
                    .collect();
                let count = found.len();
                found.sort_by(f64::total_cmp);
                found.dedup();
                if !found.is_empty() {
                    told.push(format!(
                        "{guid} {}: {count} of {} voices, {found:?}",
                        audio.name,
                        voices.len()
                    ));
                }
            }
            told.sort_unstable();
            println!("STRETCH {:?}: {} sounds", own.game.which, told.len());
            told.iter().for_each(|own| println!("STRETCH {own}"));
        }
    }

    /// ANNO_GAMES as above; ANNO_WORDS: parts of names, with | between them. What to choose from: each sound called so,
    /// whether it goes on, how many voices it has, and how long and how loud they are at most; then the middle of what
    /// `shape` says of its first ones, with their own volume. ANNO_VALUES, if it is there: what the game tells them, as
    /// 3118680173=1|587070286=20. ANNO_DRAWS: a folder for a picture of the first one, its tones over the time.
    /// ANNO_MADE_OF: only those with a recording that is called so, as wind|gale.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn what_sounds_are_called_so() {
        /// What the makers of the game called each recording: the list that is shipped beside the banks says it.
        fn recordings(game: &Game) -> HashMap<u32, String> {
            let folder = "data/sound/generatedsoundbanks/windows";
            let raw = game.bytes(&format!("{folder}/soundbanksinfo.json")).unwrap();
            let text = String::from_utf8_lossy(&raw);
            let quoted = |own: &str| own.split('"').nth(1).map(String::from);
            let name = |own: &str| {
                let id = quoted(own)?.parse().ok()?;
                let called = quoted(own.split_once("\"ShortName\":")?.1)?;
                Some((id, called.rsplit(['\\', '/']).next()?.trim_end_matches(".wav").to_owned()))
            };
            text.split("\"Id\":").skip(1).filter_map(name).collect()
        }
        let made_of = std::env::var("ANNO_MADE_OF").unwrap_or_default().to_lowercase();
        let words = std::env::var("ANNO_WORDS").unwrap().to_lowercase();
        let values = std::env::var("ANNO_VALUES").unwrap_or_default();
        let value = |own: &str| {
            let (key, own) = own.split_once('=')?;
            Some((key.parse().ok()?, own.parse().ok()?))
        };
        let values = values.split('|').filter_map(value).collect();
        let told = Situation { values, ..Situation::default() };
        let draws = std::env::var("ANNO_DRAWS").ok();
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Library::open(Path::new(folder)).unwrap();
            let index = own.rules().index();
            let has = |name: String| words.split('|').any(|own| name.contains(own));
            let is_asked = |name: &str| has(name.to_lowercase());
            let mut all: Vec<_> = index.audio.iter().filter(|own| is_asked(&own.1.name)).collect();
            all.sort_unstable_by(|one, two| one.1.name.cmp(&two.1.name));
            println!("CALLED {folder}: {} of {}", all.len(), index.audio.len());
            let recordings = recordings(&own.game);
            println!("{} recordings have a name", recordings.len());
            for (guid, audio) in all {
                let Some(event) = own.event(*guid, &told, &mut Vec::new()) else { continue };
                let voices = event.playback.voices();
                let called = voices.iter().filter_map(|own| recordings.get(&own.source.media));
                let mut called: Vec<_> = called
                    .map(|own| own.trim_end_matches(|own: char| own.is_ascii_digit()))
                    .collect();
                called.sort_unstable();
                called.dedup();
                let is_wanted =
                    |name: &str| made_of.split('|').any(|own| name.to_lowercase().contains(own));
                called.retain(|name| is_wanted(name));
                if !made_of.is_empty() && called.is_empty() {
                    continue;
                }
                let clip = |voice: &crate::tree::Voice| own.clip(&voice.source, &event.banks);
                let clips = voices.iter().filter_map(|voice| clip(voice));
                let longest = clips.map(|own| own.seconds()).fold(0.0, f64::max);
                let loudest = voices.iter().map(|own| own.volume).fold(f64::NEG_INFINITY, f64::max);
                let (name, goes) = (&audio.name, if event.is_looped { "goes on" } else { "once" });
                let many = format!("{} voices, {longest:.1} s, {loudest:.0} dB", event.voices);
                if voices.len() < 9 {
                    for (number, voice) in voices.iter().enumerate() {
                        let Some(clip) = clip(voice) else { continue };
                        let (media, volume) = (voice.source.media, voice.volume);
                        let called = recordings.get(&media).map_or("no name", String::as_str);
                        let made = shape(&clip).map(|own| (own * 100.0).round() / 100.0);
                        println!(
                            "  voice {number}: {media} {called}, {volume:.0} dB, shape {made:?}"
                        );
                    }
                }
                let first =
                    voices.iter().take(12).filter_map(|voice| Some((clip(voice)?, voice.volume)));
                let first: Vec<_> = first.collect();
                if let Some((folder, (clip, volume))) = draws.as_ref().zip(first.first()) {
                    let (wide, all) = drawn(clip, *volume, 12.0);
                    let file =
                        format!("{folder}/{guid}_{}.png", &name[name.len().saturating_sub(40)..]);
                    std::fs::write(file, anno_files::png::packed(&all, wide, 1).unwrap()).unwrap();
                }
                let mut made: [Vec<f64>; 6] = Default::default();
                for (clip, volume) in first {
                    let [low, middle, high, at, until, loud] = shape(&clip);
                    let all = [low, middle, high, at, until, loud + volume];
                    made.iter_mut().zip(all).for_each(|(own, one)| own.push(one));
                }
                let [low, middle, high, at, until, loud] = made.map(|mut own| {
                    own.sort_unstable_by(f64::total_cmp);
                    own.get(own.len() / 2).copied().unwrap_or(f64::NAN)
                });
                let below = format!("below 120/500/2000 Hz {low:.2} {middle:.2} {high:.2}");
                let when = format!("loudest at {at:.2} s, over at {until:.2} s, {loud:.0} dB");
                called.truncate(8);
                println!(
                    "CALL {guid} {name}: {goes}, {many}; {below}; {when}; made of {}",
                    called.join(", ")
                );
            }
        }
    }

    /// ANNO_GAMES as above; ANNO_SOUNDS, if it is there: numbers of sounds, as 180585|147816:987780395 (of that only
    /// one recording), in place of what `stands_in` says. How loud what a show plays for each thing still is from so far away, in decibels below what fits.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn how_far_a_show_is_heard() {
        const FROM: [f64; 7] = [15.0, 30.0, 60.0, 90.0, 130.0, 200.0, 300.0];
        const QUIET: f64 = 0.1; // so that nothing is cut off
        let asked = std::env::var("ANNO_SOUNDS").unwrap_or_default();
        let number = |own: &str| own.parse::<i64>().ok();
        let sound = |own: &str| match own.split_once(':') {
            Some((sound, only)) => Some((number(sound)?, only.parse::<u32>().ok())),
            None => Some((number(own)?, None)),
        };
        let asked: Vec<_> = asked.split('|').filter_map(sound).collect();
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Arc::new(Library::open(Path::new(folder)).unwrap());
            println!("FAR {:?}: from {FROM:?} metres", own.game.which);
            use What::{Blows, Built, Explodes, Knocks, Lands, Pulls, Ruined, Shakes, Shot};
            let mut all: Vec<(String, Vec<Event>)> = Vec::new();
            if asked.is_empty() {
                for what in [Built, Ruined, Shot, Explodes, Shakes, Lands, Knocks, Blows, Pulls] {
                    let found = own.happens(&Whose::Asset(0), what, &Around::default());
                    all.push((format!("{what:?}"), found));
                }
            }
            for (sound, only) in &asked {
                let found = own.event(*sound, &Situation::default(), &mut Vec::new());
                let found =
                    found.and_then(|own| only.map_or(Some(own.clone()), |only| own.only(only)));
                all.extend(found.map(|own| (sound.to_string(), vec![own])));
            }
            for (what, found) in all {
                let level = |away: f64| {
                    own.looks(view(0.6 * away, 0.8 * away));
                    let makes = found.iter().map(|event| own.makes(event, "", [0.0; 3])(0.0));
                    let mut mixer = crate::mixer::Mixer::new(makes.collect(), own.ears());
                    let frames = mixer.render(3 * crate::clip::RATE as usize, QUIET);
                    let loud = frames.iter().flatten().map(|own| f64::from(*own).abs());
                    let most = loud.fold(0.0, f64::max) / QUIET / f64::from(i16::MAX);
                    format!("{:4.0}", 20.0 * most.max(1e-6).log10())
                };
                let names: Vec<_> = found.iter().map(|own| own.name.as_str()).collect();
                println!("FAR {what} {}: {}", FROM.map(level).join(" "), names.join(" + "));
            }
        }
    }

    /// ANNO_GAMES as above; ANNO_OBJECTS: so many objects of each, spread over all that sound. How loud they are, in
    /// decibels below what fits, without `Rules::gain`: the loudest moment and the middle, from three places.
    /// The containers that start one after another at a fixed rate, though what they started never ends.
    #[test]
    #[ignore = "needs ANNO_GAMES"]
    fn copies_that_never_end_stay_within_their_limit() {
        fn copies(own: &Item, all: &mut Vec<Arc<tree::Voice>>) {
            match own {
                Item::Row(row) if row.turns.transition_mode == 5 => {
                    let voices = row.choices.iter().filter_map(|own| own.1.as_ref());
                    let voices = voices.flat_map(Item::voices).filter(|own| own.loops == 0);
                    all.extend(voices.map(|own| Arc::new((*own).clone())));
                }
                Item::Layer(_, own) => own.iter().for_each(|own| copies(own, all)),
                Item::Late(_, own) | Item::Chance(_, own) => copies(own, all),
                _ => {}
            }
        }
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let library = Arc::new(Library::open(Path::new(folder)).unwrap());
            let told = library.told(&Values::default(), &Around::default());
            let mut guids: Vec<_> = library.rules.index().audio.keys().copied().collect();
            guids.sort_unstable();
            let (mut limited, mut all, mut found, mut most) = (0, 0, 0, 0);
            for guid in guids {
                let Some(own) = library.event(guid, &told, &mut vec![]) else { continue };
                let voices = own.playback.voices();
                all += voices.len();
                limited += voices.iter().filter(|own| !own.groups.is_empty()).count();
                let mut held = vec![];
                own.playback.items.iter().for_each(|own| copies(&own.1, &mut held));
                if held.is_empty() {
                    continue;
                }
                found += 1;
                let from = std::time::Instant::now();
                let mut mixer =
                    Mixer::new(vec![library.makes(&own, "", [0.0; 3])(0.0)], library.ears());
                let mut count = 0;
                for _ in 0..600 {
                    mixer.render(RATE as usize / 10, 1.0);
                    count = count.max(mixer.count());
                }
                let least = held.iter().flat_map(|own| &own.groups).map(|own| own.most).min();
                println!(
                    "{}: {count} at once, limit {least:?}, a minute in {:?}",
                    own.name,
                    from.elapsed()
                );
                most = most.max(count);
            }
            println!("{folder}: {limited} of {all} sounds have a limit, {found} events, {most}");
            let is_1800 = library.game.which == Which::Anno1800;
            assert_eq!(limited > 0, is_1800);
            assert!(most < 64);
        }
    }

    /// Every tenth sound with a limit, five times at once on one object.
    #[test]
    #[ignore = "needs ANNO_GAMES"]
    fn no_more_are_heard_than_may_play() {
        let folders = std::env::var("ANNO_GAMES").unwrap();
        let folder = folders.split(';').find(|own| own.contains("1800")).unwrap();
        let library = Arc::new(Library::open(Path::new(folder)).unwrap());
        let told = library.told(&Values::default(), &Around::default());
        let mut guids: Vec<_> = library.rules.index().audio.keys().copied().collect();
        guids.sort_unstable();
        let limited = guids.into_iter().filter_map(|own| library.event(own, &told, &mut vec![]));
        let is_limited =
            |own: &Event| own.playback.voices().iter().any(|own| !own.groups.is_empty());
        let limited: Vec<Event> = limited.filter(is_limited).collect();
        let (mut sounds, mut full, mut blocks) = (0, 0, 0);
        for own in limited.iter().step_by(10) {
            let place = Stands::from([0.0; 3]);
            let makes = library.makes(own, "", place);
            let mut mixer = Mixer::new((0..5).map(|_| makes(0.0)).collect(), library.ears());
            let mut was_full = false;
            for _ in 0..30 {
                mixer.render(RATE as usize / 10, 1.0);
                blocks += 1;
                for (group, count) in mixer.crowds() {
                    let is_let = group.can_wait; // one that goes on is counted too
                    assert!(count <= group.most || is_let, "{}: {count}, {group:?}", own.name);
                    was_full |= count == group.most;
                }
            }
            sounds += 1;
            full += usize::from(was_full);
        }
        println!(
            "{sounds} of {} limited sounds, {full} at their limit, {blocks} blocks",
            limited.len()
        );
        assert!(full > 0);
    }

    #[test]
    #[ignore]
    fn how_loud_objects_are() {
        const SECONDS: usize = 20;
        const BLOCK: usize = 4800;
        const QUIET: f64 = 0.01; // so that nothing is cut off
        let views = [(5.0, 9.0), (12.0, 21.0), (40.0, 60.0)];
        let count: usize = std::env::var("ANNO_OBJECTS").unwrap().parse().unwrap();
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Arc::new(Library::open(Path::new(folder)).unwrap());
            let mut all: Vec<_> = own.rules().index().shown.keys().cloned().collect();
            all.sort_unstable();
            all.retain(|cfg| {
                let lists = own.playing(cfg, &own.shows(cfg, &Play::default()).0).loops;
                lists.iter().any(|list| !own.rules().index().sounds_of(cfg, list).is_empty())
            });
            println!("OBJECTS {}", all.len());
            for cfg in all.iter().step_by(all.len().div_ceil(count)) {
                let asked = Asked { cfg: cfg.clone(), ..Asked::default() };
                let told = views.map(|(high, away)| {
                    own.looks(view(high, away));
                    let set = own.set(&asked, &Around::default());
                    let loops = set.ambient.len();
                    let mut mixer = crate::mixer::Mixer::new(set.ambient, own.ears());
                    let (mut most, mut sum) = (0.0_f64, 0.0);
                    for _ in 0..SECONDS * crate::clip::RATE as usize / BLOCK {
                        for own in mixer.render(BLOCK, QUIET).into_iter().flatten().map(f64::from) {
                            most = most.max(own.abs());
                            sum += own * own;
                        }
                    }
                    let level =
                        |own: f64| 20.0 * (own / QUIET / f64::from(i16::MAX)).max(1e-6).log10();
                    let middle = (sum / (2 * SECONDS * crate::clip::RATE as usize) as f64).sqrt();
                    format!("{loops}: {:6.1} {:6.1}", level(most), level(middle))
                });
                println!("LOUD {} {cfg}", told.join(" | "));
            }
            println!("PROBLEMS {:?}", own.problems());
        }
    }

    /// ANNO_GAMES: as above. Each building at which something is murmured, in the middle of the picture and looked at from
    /// near by: that it comes, how long it is, and not again while nobody goes away.
    #[test]
    #[ignore = "reads the installed games"]
    fn what_people_murmur() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Arc::new(Library::open(Path::new(folder)).unwrap());
            let index = own.rules().index();
            let Some(rule) = &index.murmurs else {
                assert_eq!(own.game.which, Which::Anno117, "{:?}", own.problems());
                continue;
            };
            println!("{rule:?}");
            let (mut kinds, mut silent) = (HashMap::new(), Vec::new());
            let mut all: Vec<_> = index.shown.keys().collect();
            all.sort_unstable();
            let mut heard = 0;
            for cfg in all {
                let Some(kind) = index.murmur_of(cfg) else { continue };
                let number = kinds.entry(kind.to_owned()).or_insert(0);
                *number += 1;
                if *number > 1 {
                    continue;
                }
                let asked = Asked { cfg: cfg.clone(), ..Asked::default() };
                // The cell under its middle is heard from half a cell beside it.
                own.looks(view(6.0, 6.0));
                let ear = own.hearing.as_ref().unwrap().hears_from().unwrap();
                let asked = Asked { place: [ear[0] + 4.0, 0.0, ear[2] - 4.0], ..asked };
                let mut set = Set::default();
                own.murmurs(&[asked], &Around::default(), &mut set);
                assert_eq!(set.ambient.len(), 1, "{cfg}: {:?}", set.notes);
                let begun: Vec<f64> = (1..=900)
                    .flat_map(|own| set.ambient[0].pull(f64::from(own) / 10.0))
                    .map(|own| own.start + own.frames.len() as f64 / f64::from(RATE))
                    .collect();
                match begun.iter().copied().reduce(f64::max) {
                    Some(end) => {
                        heard += 1;
                        println!("  {kind}: {} to {end:.1} s, {:?}", begun.len(), set.names);
                    }
                    None => {
                        silent.push(format!("{kind} {cfg} {:?} {:?}", set.names, set.notes));
                        let is_it = |own: &&i64| index.audio[*own].name == set.names[0].0;
                        let guid = *index.audio.keys().find(is_it).unwrap();
                        let told = own.told(&Values::default(), &Around::default());
                        let (event, mut lines) = (own.event(guid, &told, &mut vec![]), Vec::new());
                        told_event(guid, event.as_ref(), &mut lines);
                        println!("{}", lines.join("\n"));
                    }
                }
            }
            println!("{} buildings, {heard} kinds heard: {kinds:?}", kinds.values().sum::<i32>());
            println!("SILENT: {silent:#?}");
        }
    }

    /// ANNO_GAMES: as above. Of each kind of surroundings one building, looked at from above: that its noise is heard,
    /// and that nothing is where nobody knows how wide the picture is.
    #[test]
    #[ignore = "reads the installed games"]
    fn the_noise_of_a_place() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Arc::new(Library::open(Path::new(folder)).unwrap());
            let index = own.rules().index();
            let Some(rule) = &index.surroundings else {
                assert_eq!(own.game.which, Which::Anno117, "{:?}", own.problems());
                continue;
            };
            fn turned(own: &Item) -> usize {
                match own {
                    Item::Turned(own) => {
                        1 + own
                            .nodes
                            .iter()
                            .filter_map(|own| own.0.as_ref())
                            .map(turned)
                            .sum::<usize>()
                    }
                    Item::Row(own) => {
                        own.choices.iter().filter_map(|own| own.1.as_ref()).map(turned).sum()
                    }
                    Item::Layer(_, own) => own.iter().map(turned).sum(),
                    Item::Chance(_, own) | Item::Late(_, own) | Item::Jumps(_, own) => turned(own),
                    Item::Voice(_) => 0,
                }
            }
            let told = own.told(&Values::default(), &Around::default());
            for &guid in index.audio.keys() {
                let Some(event) = own.event(guid, &told, &mut Vec::new()) else { continue };
                let count: usize = event.playback.items.iter().map(|own| turned(&own.1)).sum();
                if count > 0 {
                    println!("  {guid} {}: {count} switches that turn", event.name);
                }
            }
            let mut kinds: HashMap<String, usize> = HashMap::new();
            let mut all: Vec<_> = index.shown.keys().collect();
            all.sort_unstable();
            for cfg in all {
                let Some(kind) = index.surrounds(cfg) else { continue };
                let number = kinds.entry(kind.to_owned()).or_default();
                *number += 1;
                if *number > 2 {
                    continue;
                }
                let high = View { edges: Some([0.6, 0.4]), ..view(30.0, 10.0) };
                own.looks(high);
                let ear = own.hearing.as_ref().unwrap().hears_from().unwrap();
                let place = [ear[0], 0.0, ear[2]];
                let asked = Asked { cfg: cfg.clone(), place, ..Asked::default() };
                let level = |edges: Option<[f64; 2]>| {
                    let mut set = Set::default();
                    own.engine.iter().for_each(|own| own.begins_again());
                    own.looks(View { edges, ..high });
                    let begun = std::time::Instant::now();
                    own.surrounds(std::slice::from_ref(&asked), &Around::default(), &mut set);
                    let made = begun.elapsed();
                    let (count, notes) = (set.ambient.len(), set.notes);
                    let mut mixer = Mixer::new(set.ambient, own.ears());
                    let mut slowest = [std::time::Duration::ZERO; 2];
                    let block = |number: usize| {
                        let begun = std::time::Instant::now();
                        let own = mixer.render(4800, 0.5);
                        let own_part = &mut slowest[number.min(1)];
                        *own_part = (*own_part).max(begun.elapsed());
                        own
                    };
                    let sound: Vec<_> = (0..40).flat_map(block).collect();
                    println!(
                        "    the slowest 100 ms took {slowest:?} (first, later), made in {made:?}"
                    );
                    let sum: f64 = sound.iter().flatten().map(|own| f64::from(*own).powi(2)).sum();
                    let level = (sum / (2 * sound.len()) as f64).sqrt() / f64::from(i16::MAX);
                    (20.0 * level.max(1e-6).log10(), count, notes)
                };
                let values = own.hearing.as_ref().unwrap();
                let (wide, unknown) = (level(Some([0.6, 0.4])), level(None));
                let told = values.values(&high, ear);
                let told: Vec<_> = rule.told().iter().filter_map(|own| told.get(own)).collect();
                let most = told.iter().fold(0.0_f64, |most, own| most.max(**own));
                println!("  {kind}: {wide:?}, unknown {:.0}, most {most:.0} % {cfg}", unknown.0);
            }
            println!("{kinds:?}");
        }
    }

    /// ANNO_GAMES: folders of games, `;` between them. Ten of each building side by side: from far away they sound as one,
    /// with the recording that the game has for that, and who stands between them hears the nearest alone.
    #[test]
    #[ignore = "reads the installed games"]
    fn many_that_are_alike_sound_as_one() {
        use anno_files::catalogue::{sequence_ids, sources};
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let own = Arc::new(Library::open(Path::new(folder)).unwrap());
            let index = own.rules().index();
            if own.game.which == Which::Anno117 {
                assert!(index.gathers.is_empty());
                continue;
            }
            let (mut count, mut lost, mut louder) = (0, Vec::new(), Vec::new());
            let mut kinds: HashMap<String, usize> = HashMap::new();
            for rule in index.gathers.values() {
                let own = format!("{} {} {}", rule.range, rule.count, rule.near);
                *kinds.entry(own).or_default() += 1;
            }
            println!("{} gather; range, count, near: {kinds:?}", index.gathers.len());
            let mut all: Vec<_> = index.shown.keys().cloned().collect();
            all.sort_unstable();
            // They are at work, as some are silent without that.
            let raw = own.game.bytes(sources(own.game.which).assets).unwrap();
            let sequence = sequence_ids(&raw).iter().find(|own| own.0 == "work01").map(|own| own.1);
            let play = Play { sequence, ..Play::default() };
            let only = std::env::var("ANNO_ONLY").unwrap_or_default();
            for cfg in all.into_iter().filter(|own| own.contains(&only)) {
                let lists = own.playing(&cfg, &own.shows(&cfg, &play).0).loops;
                let sounds = lists.iter().flat_map(|list| index.sounds_of(&cfg, list));
                let Some(guid) = sounds.into_iter().find(|own| index.gathers.contains_key(own))
                else {
                    continue;
                };
                let rule = index.gathers[&guid];
                count += 1;
                // In two rows, so close that all are in the range.
                let apart = rule.range / 4.0;
                let place =
                    |own: usize| ([(own / 2) as f64 * apart, 0.0, (own % 2) as f64 * apart], 0.0);
                let also: Vec<_> = (1..10).map(place).collect();
                let ten = Asked { cfg: cfg.clone(), also, play: play.clone(), ..Asked::default() };
                // Alone where the middle of the ten is.
                let place = [2.0 * apart, 0.0, 0.5 * apart];
                let one = Asked { place, also: vec![], ..ten.clone() };
                let level = |asked: &Asked, view: View| {
                    own.engine.iter().for_each(|own| own.begins_again());
                    own.looks(view);
                    let set = own.sets(std::slice::from_ref(asked), &Around::default());
                    let begun = set.ambient.len();
                    let mut mixer = Mixer::new(set.ambient, own.ears());
                    let sound: Vec<_> = (0..100).flat_map(|_| mixer.render(4800, 0.5)).collect();
                    let sum: f64 = sound.iter().flatten().map(|own| f64::from(*own).powi(2)).sum();
                    let level = (sum / (2 * sound.len()) as f64).sqrt() / f64::from(i16::MAX);
                    (20.0 * level.max(1e-6).log10(), begun, set.names, set.notes)
                };
                let far = view(20.0, 20.0);
                let (alone, were, _, _) = level(&one, far);
                let (together, are, names, notes) = level(&ten, far);
                let gathered = names.iter().filter(|own| own.1.starts_with("ClusterEvent")).count();
                if gathered == 0 {
                    lost.push(format!("{cfg}: {guid} {rule:?} {notes:?}"));
                    continue;
                }
                assert!(are > were, "{cfg}");
                // The same sound for all of them: silent only where chance or a wait keeps it so.
                if guid == rule.event && alone > -90.0 && together < alone - 10.0 {
                    println!("  LOWER {alone:.1} -> {together:.1} {cfg}");
                }
                if together < -90.0 && alone > -70.0 {
                    // Silent for these ten seconds: what it waits for, or how far it goes.
                    let event = own.event(rule.event, &Situation::default(), &mut vec![]);
                    let mut lines = vec![format!("  QUIET {alone:.1} -> {together:.1} {cfg}")];
                    told_event(rule.event, event.as_ref(), &mut lines);
                    lines.extend(notes.clone());
                    let voices = event.as_ref().map_or(vec![], |own| own.playback.voices());
                    let live = voices.iter().take(2).map(|own| format!("{:?}", own.live));
                    lines.extend(live);
                    println!("{}", lines.join("\n"));
                }
                louder.push((together - alone, format!("{alone:.1} -> {together:.1} {cfg}")));
            }
            louder.sort_by(|one, other| one.0.total_cmp(&other.0));
            println!("{count} objects, {} without a sound for all: {lost:#?}", lost.len());
            let middle = louder[louder.len() / 2].clone();
            let few = louder.len().min(8);
            println!("dB: {:?}\n {middle:?}", &louder[..few]);
            println!(" {:?}", &louder[louder.len() - few..]);
        }
    }
}
