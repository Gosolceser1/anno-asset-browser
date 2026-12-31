//! The light of a place in the model's game, and all that the game does with its finished light:
//! read while the model is read, and brought to the card when that is there.
use std::sync::{Arc, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use anno_files::banding;
use anno_files::clock::{Clock, Period};
use anno_files::color_table::{self, ColorTable, Tables};
use anno_files::contact_shadow_117::ContactRules;
use anno_files::daylight::{Daylight, Hour};
use anno_files::daylight_1800;
use anno_files::environment::{Cube, Environment, Skies};
use anno_files::eye_117;
use anno_files::game::{Game, Which};
use anno_files::hours::{Glide, Rule as HourRule};
use anno_files::material::Material;
use anno_files::occlusion::{self, Occlusion, Rule};
use anno_files::particle_shadow::ParticleShadow;
use anno_files::quality;
use anno_files::ripples_117::Ripples;
use anno_files::shadow::ShadowRules;
use anno_files::shadow_parts::{self, Noise};
use anno_files::sharpen_117::{self, Sharpen};
use anno_files::wind::{Turning, Wind, WindRules};
use anno_files::wind_pictures::WindPictures;
use anno_files::{bloom_117, bloom_1800, daylight_117, hours_117, hours_1800};
use anno_render::bloom::Bloom;
use anno_render::contact_shade;
use anno_render::corner_shade::defines;
use anno_render::curves::Curves;
use anno_render::finish::{Extras, Finish};
use anno_render::gl::Gl;
use anno_render::hlsl;
use anno_render::light::{Light, Model};
use anno_render::looks;
use anno_render::scene::Corner;
use anno_render::shimmer_117::Air;
use anno_render::sun_flare::Flare;
use anno_render::sun_parts::Cut;

use crate::cloudy;
use crate::sky_ahead::{Ahead, Even, RunningSky, between};
use crate::swaying::Fades;
use crate::window::say;
use crate::wishes::Time;

/// The shade in corners of a game.
#[derive(Clone)]
pub struct InCorners {
    pub which: Which,
    pub numbers: Occlusion,
    /// Its own shaders, as the card takes them.
    pub sources: Vec<String>,
    rule: Rule,
    /// Anno 117's contact shadows. None: NOT FOUND, and told.
    pub contact: Option<(ContactRules, String)>,
    /// How each material of the model takes part.
    pub parts: Vec<Corner>,
}

impl InCorners {
    fn read(game: &Game) -> Result<Self, String> {
        let numbers = occlusion::read(game)?;
        let sources = hlsl::sources(game, &defines(&numbers))?;
        let rule = Rule::read(game)?;
        let contact = || Ok::<_, String>((ContactRules::read(game)?, contact_shade::source(game)?));
        let contact = has_contact(game.which).then(|| told("the contact shadows", contact()));
        let (contact, parts) = (contact.flatten(), Vec::new());
        Ok(Self { which: game.which, numbers, sources, rule, contact, parts })
    }
}

/// Anno 1800 has no contact shadows, and Anno 117 has none at its lowest level of Shadow: 0x14a1ebbf8
/// takes the switch away (contact_shadow_117.rs).
fn has_contact(which: Which) -> bool {
    which == Which::Anno117 && quality::level(which, "Shadow") != Some(0)
}

/// A light document with all that stays the same through its day.
#[derive(Clone)]
enum Kept {
    Anno1800(Arc<daylight_1800::Kept>),
    /// And the part of the day that its day is shown at.
    Anno117(Arc<daylight_117::Kept>, f64),
}

impl Kept {
    fn open(game: &Game, name: &str, day: Option<f64>) -> Result<Self, Vec<String>> {
        Ok(match game.which {
            Which::Anno1800 => Self::Anno1800(daylight_1800::Kept::open(game, name)?.into()),
            // Without an hour the sun is at its highest.
            Which::Anno117 => {
                Self::Anno117(daylight_117::Kept::open(game, name)?.into(), day.unwrap_or(0.5))
            }
        })
    }

    /// The light at a part of the day; that of Anno 117 with its sky.
    fn at(&self, game: &Game, part: Option<f64>) -> Result<Daylight, Vec<String>> {
        match self {
            Self::Anno1800(own) => own.at(part),
            Self::Anno117(own, _) => Ok(own.whole(game, part)),
        }
    }

    /// Which pictures of the sky Anno 1800 blends then.
    fn skies(&self, part: Option<f64>) -> Option<Skies> {
        match self {
            Self::Anno1800(own) => Some(own.skies(part)),
            Self::Anno117(..) => None,
        }
    }

    /// The part of the day that its day is shown at.
    fn day(&self) -> Option<f64> {
        match self {
            Self::Anno1800(own) => own.own_hour(),
            Self::Anno117(_, part) => Some(*part),
        }
    }
}

/// The light of a time of the day.
#[derive(Clone)]
pub struct Timed {
    pub time: Time,
    pub hour: Hour,
    pub light: Light,
    /// The sky that shines back, until the card has it; Anno 1800 blends it out of its pictures.
    environment: Option<Environment>,
    pub skies: Option<Skies>,
    /// A sky on the way to another hour, for that place on the card.
    pub comes: Option<(usize, Cube)>,
    /// Before that, what is seen now goes into the first place.
    pub begins: bool,
    wind: Option<f64>,
    table: Option<ColorTable>,
    /// By day the land around decides, which is not there: only for an hour of the day.
    eye: Option<eye_117::Eye>,
}

impl Timed {
    /// *at*: the hour of the clock; None: as the document has it.
    fn read(
        game: &Game,
        name: &str,
        kept: &Kept,
        time: Time,
        at: Option<(f64, Period)>,
    ) -> Option<Self> {
        let is_117 = game.which == Which::Anno117;
        let what = format!("the light {name}, {}", time.name());
        let part = at.map(|own| own.0);
        let mut day = told(&what, kept.at(game, part))?;
        day.without.iter().for_each(|own| say(&format!("NOT FOUND, left out: {own}")));
        let hour = match (day.moment, at) {
            (Some(moment), Some((_, period))) => {
                Hour { moment: Some(moment), is_night: !moment.is_day, period }
            }
            _ => Hour::plain(false),
        };
        Some(Self {
            wind: day.wind_strength,
            environment: day.environment.take(),
            skies: kept.skies(part),
            comes: None,
            begins: false,
            time,
            hour,
            light: Light::of(game.which, &day),
            table: told("the colour table", color_table::read(game, &day.color_tables)).flatten(),
            eye: (is_117 && at.is_some())
                .then(|| told("the eye adaptation", eye_117::read(game)))
                .flatten(),
        })
    }
}

/// The way from one hour to another.
pub struct Way {
    glide: Glide,
    to: Time,
    skies: OnWay,
    /// The light of the sky that was seen last.
    even: Option<Even>,
    /// Where it is now: the hour, and the part of the day of its light.
    is_at: (f64, f64),
    /// The hour that it goes to, and which way around the day.
    end: (f64, f64),
    is_over: bool,
    /// `Day::bring` was called for it: the eye goes over from the light before. Without that it would begin anew with
    /// each step of a day that runs.
    pub brings: bool,
}

/// Its skies.
enum OnWay {
    /// Three pictures are blended (Anno 1800).
    Blended,
    /// They are made as it goes (Anno 117): to a known end, or behind a day that runs.
    Ahead(Box<Ahead>),
    Runs(Box<RunningSky>),
}

impl Way {
    /// Whether the card has to keep the sky that is seen now, for the first sky of the way to come out of it.
    pub fn begins_anew(&self) -> bool {
        matches!(self.skies, OnWay::Ahead(_))
    }

    /// Whether it has come to an hour that has no light of its own beforehand.
    pub fn is_over(&self) -> bool {
        self.is_over
    }

    /// What goes on when the next way is a small one.
    pub fn follows(self) -> Option<RunningSky> {
        if let OnWay::Runs(own) = self.skies { Some(*own) } else { None }
    }
}

const HOURS: f64 = 24.0;
/// So many steps without another hour, and the clock stands. OURS.
const RESTS: f64 = 3.0;

/// The hour of a *clock* so many thousandths of a second after midnight.
fn hour_after(clock: &Clock, thousandths: u32) -> Option<f64> {
    Some((f64::from(thousandths) / 1000.0 / clock.day? * HOURS).rem_euclid(HOURS))
}

/// The times that a game has names for, in thousandths of a second after midnight (`Time::At`). Empty: nothing says how
/// long its day is. Its Day is that of the clock; `Time::Day` keeps the hour that the document of the light has.
pub fn named_times(clock: &Clock) -> Vec<(Time, u32)> {
    let of = |time: Time| {
        let (_, hour) = clock.times.iter().find(|own| own.0 == time.name())?;
        Some((time, (hour / HOURS * clock.day? * 1000.0).round() as u32))
    };
    [Time::Dawn, Time::Day, Time::Dusk, Time::Night].into_iter().filter_map(of).collect()
}

#[derive(Clone)]
pub struct Day {
    /// The first is that of the day itself.
    hours: Vec<Timed>,
    /// The one of any other hour that was wanted last.
    held: Option<Timed>,
    /// Its document, the clock, and how an hour glides; of Anno 1800 also its three pictures of the sky.
    glides: Option<(Kept, Clock, HourRule)>,
    /// Of Anno 117, where day and night have a table each: the path of the first, and both.
    tables: Option<(String, Arc<Tables>)>,
    pictures: [Option<Arc<Environment>>; 3],
    /// How its sun casts shadows. None: not found, and told; then nothing casts any.
    pub shadow: Option<(ShadowRules, Cut)>,
    /// The same for the shade in corners.
    pub corners: Option<InCorners>,
    model: Model,
    bloom: Option<Bloom>,
    dirt: Option<Vec<u8>>,
    sharpen: Option<Sharpen>,
    /// The air over the hot ground of a province of Anno 117.
    air: Option<Air>,
    flare: Option<Arc<Flare>>,
    /// Of Anno 1800, against steps of colour, and how strong it is.
    curves: Option<Curves>,
    noise: Option<(Noise, f32)>,
    /// How its sun's shadow falls on smoke. None: NOT FOUND, and told.
    pub on_smoke: Option<ParticleShadow>,
    /// None: not found, and told; then nothing sways.
    pub wind: Option<Wind>,
    /// Of Anno 1800, whose shadows drift over all.
    pub clouds: Option<cloudy::Read>,
    /// What the wind of its plants reads.
    pub breeze: Option<(WindPictures, Option<Fades>)>,
    /// The ripples on the water of Anno 117, whose region says how rough its sea is.
    pub ripples: Option<Ripples>,
}

/// Every run has a wind from another side, as every session of the games; a check has the same.
fn drawn() -> u64 {
    if crate::told("--check").next().is_some() {
        return 1;
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    static FIRST: OnceLock<u64> = OnceLock::new();
    *FIRST.get_or_init(|| now.as_nanos() as u64)
}

/// What was read; what was not is told and left out.
fn told<T, E: std::fmt::Debug>(what: &str, read: Result<T, E>) -> Option<T> {
    read.map_err(|why| say(&format!("NOT FOUND, left out: {what}: {why:?}"))).ok()
}

impl Day {
    /// The light document *name* of the *game*, at all times that its *clock* has. *at*: the
    /// part of the day that its day is shown at; None: as the document has it.
    /// *turning*: when its wind turns.
    pub fn read(
        game: &Game,
        name: &str,
        clock: Option<&Clock>,
        at: Option<f64>,
        turning: Option<Turning>,
    ) -> Option<Self> {
        let is_117 = game.which == Which::Anno117;
        let whole = told(&format!("the light {name}"), Kept::open(game, name, at))?;
        let hour = |time: Time| {
            let (_, hour) = *clock?.times.iter().find(|own| own.0 == time.name())?;
            Some((time, Some((clock?.light(hour), clock?.period(hour)))))
        };
        let more = [Time::Dawn, Time::Dusk, Time::Night].into_iter().filter_map(hour);
        let day = (Time::Day, at.map(|own| (own, Period::plain(false))));
        let all: Vec<_> = [day].into_iter().chain(more).collect();
        let kept = &whole;
        // A document without a clock shows its day alone.
        let is_needed = |number: usize| {
            let at = |time: &(Time, Option<(f64, Period)>)| time.1.map(|own| own.0);
            let uses = |own: Skies| own.first == number || own.second == number && own.share > 0.0;
            all.iter().filter_map(|time| kept.skies(at(time))).any(uses) || all.len() > 1
        };
        let needed = [0, 1, 2].map(is_needed);
        let (hours, pictures) = std::thread::scope(|scope| {
            let read = |(time, at)| scope.spawn(move || Timed::read(game, name, kept, time, at));
            let all: Vec<_> = all.into_iter().map(read).collect();
            let picture = |number: usize| {
                let Kept::Anno1800(own) = kept else { return None };
                needed[number].then_some(())?;
                Some(scope.spawn(move || told("a picture of the sky", own.picture(game, number))))
            };
            let pictures = [0, 1, 2].map(picture);
            let hours: Vec<Timed> =
                all.into_iter().filter_map(|own| own.join().ok().flatten()).collect();
            (hours, pictures.map(|own| own?.join().ok().flatten().map(Arc::new)))
        });
        if hours.first().is_none_or(|own| own.time != Time::Day) {
            return None;
        }
        let bloom = if is_117 {
            told("the bloom", bloom_117::read(game, name)).map(Bloom::Anno117)
        } else {
            told("the bloom", bloom_1800::read(game, name)).map(Bloom::Anno1800)
        };
        let noise = || {
            let strength = banding::strength(game).ok_or("its strength")?;
            Ok::<_, String>((shadow_parts::noise(game)?, strength as f32))
        };
        let wind = || {
            let strength = hours[0].wind.ok_or("WindStrength")?;
            let rules = WindRules::read(game).ok_or("its numbers in the exe")?;
            let own = Wind::new(rules, turning, strength, drawn());
            let held = crate::told("--wind").next().and_then(|own| own.parse().ok());
            Ok::<_, &str>(held.map_or(own.clone(), |degrees| own.held(degrees)))
        };
        let wind = told("the wind", wind());
        let fades = if is_117 { Fades::read(game).map(Some) } else { Ok(None) };
        let breeze = WindPictures::read(game).and_then(|own| Ok((own, fades?)));
        let shadow = || Ok::<_, Vec<String>>((ShadowRules::read(game)?, Cut::read(game)?));
        let ripples = is_117.then(|| told("the ripples of the water", Ripples::read(game, name)));
        let tables = match &whole {
            Kept::Anno117(own, _) => own.color_tables().filter(|_| clock.is_some()),
            Kept::Anno1800(_) => None,
        };
        let tables = tables.and_then(|own| {
            let read = told("the colour tables", Tables::read(game, own))?;
            Some((own[0].to_owned(), Arc::new(read)))
        });
        let glides = clock.and_then(|clock| {
            let rule = if is_117 { hours_117::read(game, clock) } else { hours_1800::read(game) };
            Some((whole, clock.clone(), told("the way from one hour to another", rule)?))
        });
        Some(Self {
            glides,
            tables,
            pictures,
            wind,
            on_smoke: told("the sun's shadow on smoke", ParticleShadow::read(game)),
            breeze: told("what the wind of plants reads", breeze),
            clouds: (!is_117)
                .then(|| told("the shadows of clouds", cloudy::Read::of(game, name)))
                .flatten(),
            ripples: ripples.flatten(),
            shadow: told("the shadow of the sun", shadow()),
            corners: told("the shade in corners", InCorners::read(game)),
            hours,
            held: None,
            model: if is_117 { Model::Anno117 } else { Model::Anno1800 },
            bloom,
            dirt: is_117.then(|| told("the lens dirt", game.bytes(bloom_117::LENS_DIRT))).flatten(),
            sharpen: is_117.then(|| told("the sharpening", sharpen_117::read(game))).flatten(),
            air: None,
            flare: (!is_117 && !crate::stays("flare"))
                .then(|| told("the flare of the sun", Flare::read(game)))
                .flatten(),
            curves: told("the curves of its light", Curves::read(game)),
            noise: told("the noise", noise()),
        })
    }

    /// The air over its ground shimmers so strongly (`Regions::shimmer`), unless --still shimmer
    /// was asked for.
    pub fn shimmers(&mut self, game: &Game, strength: f64) {
        if strength != 0.0 && !crate::told("--still").any(|own| own == "shimmer") {
            self.air = told("the shimmering air", Air::read(game, strength));
        }
    }

    /// The model has those *materials*.
    pub fn falls_on(&mut self, materials: &[Material], game: &Game) {
        if let Some(own) = &mut self.corners {
            let part = |one| looks::corner(one, &own.rule, game.shaders());
            own.parts = materials.iter().map(part).collect();
        }
    }

    /// The skies that shine back, each with its time, for the card.
    pub fn skies(&mut self) -> Vec<(Time, Environment)> {
        let own = self.hours.iter_mut();
        own.filter_map(|own| Some((own.time, own.environment.take()?))).collect()
    }

    /// The three pictures of the sky of Anno 1800, for a card that blends them. None: it has none.
    pub fn pictures(&mut self) -> Option<[Option<Arc<Environment>>; 3]> {
        let own = std::mem::take(&mut self.pictures);
        own.iter().any(Option::is_some).then_some(own)
    }

    /// The way from one time to another; None: it jumps. *on*: the way that it is on. *rested*: what followed the last
    /// small way.
    pub fn way(
        &self,
        [from, to]: [Time; 2],
        on: Option<Way>,
        rested: Option<RunningSky>,
    ) -> Option<Way> {
        let (kept, clock, rule) = self.glides.as_ref()?;
        let hour = |time: Time| match time {
            Time::At(own) => hour_after(clock, own),
            _ => Some(clock.times.iter().find(|own| own.0 == time.name())?.1),
        };
        // The day of this program is the hour of the document.
        let light = |time| if time == Time::Day { kept.day() } else { None };
        let (start, first) = match &on {
            Some(own) => (own.is_at.0, Some(own.is_at.1)),
            None => (hour(from)?, light(from)),
        };
        let end = hour(to)?;
        let glide = rule.way(clock, [start, end], [first, light(to)]);
        let part = glide.light(clock, 0.0);
        let even = match on.as_ref().and_then(|own| own.even) {
            Some(own) => own,
            None => self.at(from)?.light.sky.map(|own| own.map(f64::from)),
        };
        // As long as from an hour to the same.
        let is_step = glide.seconds() <= rule.way(clock, [end, end], [None; 2]).seconds();
        let is_small = is_step && [from, to].iter().all(|own| matches!(own, Time::At(_)));
        let skies = match kept {
            Kept::Anno1800(_) => OnWay::Blended,
            Kept::Anno117(own, _) => {
                let is_first = on.is_none();
                let follows = on.and_then(Way::follows).or(rested).filter(|_| is_small);
                let begins = || {
                    let skies = self.at(from)?.skies.filter(|_| is_small && is_first)?;
                    Some(RunningSky::new(own.clone(), part, even, skies))
                };
                let ahead = || Ahead::new(own.clone(), clock.clone(), glide, even);
                let follows = follows.or_else(begins);
                follows.map_or_else(
                    || OnWay::Ahead(Box::new(ahead())),
                    |own| OnWay::Runs(Box::new(own)),
                )
            }
        };
        let (goes, even) = (between(part, glide.light(clock, f64::INFINITY)), Some(even));
        let (is_at, end) = ((start, part), (end, goes));
        Some(Way { glide, to, skies, even, is_at, end, is_over: false, brings: false })
    }

    /// The light so many *seconds* after its begin. None: it is over, and `at` has it.
    pub fn on(&self, way: &mut Way, seconds: f64) -> Option<Timed> {
        let (kept, clock, _) = self.glides.as_ref()?;
        let glides = way.glide.at(clock, seconds);
        // Another hour than the named ones was not read before: its light stays as it is at the end.
        if glides.is_none() && (way.is_over || !matches!(way.to, Time::At(_))) {
            return None;
        }
        let (hour, part) = glides.unwrap_or_else(|| (way.end.0, way.glide.light(clock, seconds)));
        way.is_at = (hour, part);
        let step = way.glide.seconds() / way.glide.steps();
        let rests = seconds > way.glide.seconds() + RESTS * step;
        let (which, mut day, skies, comes, begins, is_there) = match (kept, &mut way.skies) {
            (Kept::Anno1800(own), _) => {
                let day = own.at(Some(part)).ok()?;
                (Which::Anno1800, day, own.skies(Some(part)), None, false, true)
            }
            (Kept::Anno117(own, _), OnWay::Ahead(ahead)) => {
                let now = ahead.at(seconds);
                way.even = Some(now.even);
                let has_ended = ahead.has_ended(seconds);
                (Which::Anno117, own.at(Some(part)), now.skies, now.new, false, has_ended)
            }
            (Kept::Anno117(own, _), OnWay::Runs(follows)) => {
                let now = follows.at(part, way.end.1, rests);
                way.even = Some(now.even);
                let begins = now.new.is_some();
                let is_there = rests && follows.is_at(part);
                let new = now.new.map(|own| (1, own));
                (Which::Anno117, own.at(Some(part)), now.skies, new, begins, is_there)
            }
            _ => return None,
        };
        way.is_over = glides.is_none() && is_there;
        if let Some(even) = way.even.filter(|_| which == Which::Anno117) {
            daylight_117::lit(&mut day, even);
        }
        let end = self.at(way.to)?;
        let moment = day.moment;
        let is_night = moment.is_some_and(|own| !own.is_day);
        Some(Timed {
            time: way.to,
            // People and sounds have the hour that is wanted at once (0x14f464830 sets it first).
            hour: Hour { moment, is_night, period: end.hour.period },
            light: Light::of(which, &day),
            skies: Some(skies),
            comes,
            begins,
            environment: None,
            wind: end.wind,
            table: self.mixes(&day),
            eye: None,
        })
    }

    /// Its two colour tables, as that *day* mixes them. None: it has the same one all day.
    fn mixes(&self, day: &Daylight) -> Option<ColorTable> {
        let (first, own) = self.tables.as_ref()?;
        let share = day.color_tables.iter().find(|own| own.0 == *first).map_or(0.0, |own| own.1);
        Some(own.mixed(share))
    }

    /// The light at that time; None: it was not read, or not made (`makes`).
    pub fn at(&self, time: Time) -> Option<&Timed> {
        let held = self.held.as_ref().filter(|own| own.time == time);
        held.or_else(|| self.hours.iter().find(|own| own.time == time))
    }

    /// Whether there is a light for that time.
    pub fn knows(&self, time: Time) -> bool {
        let has_clock = || self.glides.as_ref().is_some_and(|own| own.1.day.is_some());
        self.at(time).is_some() || matches!(time, Time::At(_)) && has_clock()
    }

    /// Make the light of an hour without a name for `at`. *is_whole*: with its sky, which takes a tenth of a second in
    /// Anno 117; else a way there brings it.
    pub fn makes(&mut self, time: Time, is_whole: bool) {
        let made = self.made(time, is_whole);
        if made.is_some() {
            self.held = made;
        }
    }

    fn made(&self, time: Time, is_whole: bool) -> Option<Timed> {
        let Time::At(own) = time else { return None };
        let (kept, clock, _) = self.glides.as_ref()?;
        let hour = hour_after(clock, own)?;
        let part = clock.light(hour);
        let (which, day, skies, comes) = match kept {
            Kept::Anno1800(own) => {
                let day = told("the light of an hour", own.at(Some(part)))?;
                (Which::Anno1800, day, own.skies(Some(part)), None)
            }
            Kept::Anno117(own, _) => {
                let mut day = own.at(Some(part));
                let sky = is_whole.then(|| own.sky(Some(part)));
                sky.iter().for_each(|own| daylight_117::lit(&mut day, own.even));
                let skies = Skies { first: 0, second: 1, share: 0.0 };
                (Which::Anno117, day, skies, sky.map(|own| (0, own.shining)))
            }
        };
        let moment = day.moment;
        let is_night = moment.is_some_and(|own| !own.is_day);
        Some(self.dressed(Timed {
            time,
            hour: Hour { moment, is_night, period: clock.period(hour) },
            light: Light::of(which, &day),
            skies: Some(skies),
            comes,
            begins: false,
            environment: None,
            wind: day.wind_strength,
            table: self.mixes(&day),
            eye: None,
        }))
    }

    /// The sky of `makes`, once, for that place on the card.
    pub fn brings_sky(&mut self) -> Option<(usize, Cube)> {
        self.held.as_mut()?.comes.take()
    }

    /// The end of a way to an hour without a name, for `at`.
    pub fn holds(&mut self, own: Timed) {
        self.held = Some(self.dressed(own));
    }

    /// With what is the same at all hours of the clock.
    fn dressed(&self, own: Timed) -> Timed {
        let table = own.table.or_else(|| self.hours.first()?.table.clone());
        let eye = own.eye.or_else(|| self.hours.iter().find_map(|own| own.eye));
        Timed { table, eye, ..own }
    }

    /// The same for *finish*, which has had `bring`. *way*: that it is on, so many seconds.
    pub fn grades(&self, gl: &Gl, finish: &mut Finish, timed: &Timed, way: Option<(&Way, f64)>) {
        let share = way
            .filter(|own| own.0.brings)
            .map_or(1.0, |(own, gone)| (gone / own.glide.seconds()).clamp(0.0, 1.0));
        finish.goes(gl, share, timed.table.as_ref());
    }

    /// Let *finish* do from now on what this game does at that *time*.
    pub fn bring(&self, gl: &Gl, finish: &mut Finish, time: Time) {
        let Some(own) = self.at(time) else { return };
        let extras = Extras {
            model: self.model,
            curves: self.curves.clone(),
            table: own.table.as_ref(),
            bloom: self.bloom.clone(),
            dirt: self.dirt.as_deref(),
            sharpen: self.sharpen,
            air: self.air.clone().filter(|_| !own.hour.is_night),
            flare: self.flare.clone(),
            eye: own.eye,
        };
        finish.take(gl, Some(extras));
        if let Some((noise, strength)) = &self.noise {
            finish.take_noise(gl, noise, *strength, self.model);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shelf::Shelf;

    /// All that the light of an hour says, apart from its name and its sky's place on the card.
    fn said(own: &Timed) -> String {
        format!("{:?} {:?} {:?}", own.hour, own.light, own.wind)
    }

    #[test]
    #[ignore = "needs the installed games: ANNO_1800, ANNO_117"]
    fn any_hour_has_the_light_of_the_named_ones() {
        for game in ["ANNO_1800", "ANNO_117"] {
            let shelf = Shelf::read(std::env::var(game).unwrap().as_ref()).unwrap();
            let file = shelf
                .game
                .names()
                .find(|own| own.contains("/residence_tier01") && own.ends_with(".cfg"));
            let file = file.unwrap_or_default().to_owned();
            let (mut day, clock) = shelf.day_and_clock(&file).unwrap();
            let named = named_times(&clock);
            println!("{game}: {named:?}, {file}");
            assert_eq!(named.len(), 4);
            for (time, at) in named.iter().filter(|own| own.0 != Time::Day) {
                day.makes(Time::At(*at), true);
                let same = said(day.at(Time::At(*at)).unwrap()) == said(day.at(*time).unwrap());
                assert!(same, "{game} {time:?}");
            }
            // A whole day in steps of the game: how far the light moves at most in one of them.
            let whole = (clock.day.unwrap() * 1000.0) as u32;
            let light = |day: &Day, at| {
                let own = day.made(Time::At(at), false).unwrap();
                [own.light.sun, own.light.sun_color].map(|own| own.map(f64::from))
            };
            let far = |one: [f64; 3], two: [f64; 3]| {
                one.iter().zip(two).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max)
            };
            let (mut before, mut most) = (light(&day, 0), [(0.0, 0); 2]);
            for at in (100..=whole).step_by(100) {
                let now = light(&day, at);
                for kind in 0..2 {
                    let own = far(before[kind], now[kind]);
                    if own > most[kind].0 {
                        most[kind] = (own, at);
                    }
                }
                before = now;
            }
            let [then, now] = [most[0].1 - 100, most[0].1].map(|at| light(&day, at));
            println!("{game}: before and after that step: {then:?}, {now:?}");
            println!(
                "{game}: most in a step: towards the sun {:?}, its colour {:?}",
                most[0], most[1]
            );
        }
    }
}
