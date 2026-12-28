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
use crate::sky_ahead::{Ahead, Even};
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
    /// The skies on it, where the game makes them as it goes (Anno 117).
    ahead: Option<Ahead>,
    /// The light of the sky that was seen last.
    even: Option<Even>,
}

#[derive(Clone)]
pub struct Day {
    /// The first is that of the day itself.
    hours: Vec<Timed>,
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

    /// The way from one time to another; None: it jumps. *on*: the way that it is on, and at which hour.
    pub fn way(&self, [from, to]: [Time; 2], on: Option<(&Way, f64)>) -> Option<Way> {
        let (kept, clock, rule) = self.glides.as_ref()?;
        let hour = |time: Time| Some(clock.times.iter().find(|own| own.0 == time.name())?.1);
        // The day of this program is the hour of the document.
        let light = |time| if time == Time::Day { kept.day() } else { None };
        let start = on.map_or_else(|| hour(from), |own| Some(own.1))?;
        let lights = [light(from).filter(|_| on.is_none()), light(to)];
        let glide = rule.way(clock, [start, hour(to)?], lights);
        let even = || Some(self.at(from)?.light.sky.map(|own| own.map(f64::from)));
        let even = on.and_then(|own| own.0.even).or_else(even);
        let ahead = match kept {
            Kept::Anno1800(_) => None,
            Kept::Anno117(own, _) => Some(Ahead::new(own.clone(), clock.clone(), glide, even?)),
        };
        Some(Way { glide, to, ahead, even })
    }

    /// The light so many *seconds* after its begin, and the hour. None: it is over.
    pub fn on(&self, way: &mut Way, seconds: f64) -> Option<(Timed, f64)> {
        let (kept, clock, _) = self.glides.as_ref()?;
        let (hour, part) = way.glide.at(clock, seconds)?;
        let (which, day, skies, comes) = match (kept, &mut way.ahead) {
            (Kept::Anno1800(own), _) => {
                let day = own.at(Some(part)).ok()?;
                (Which::Anno1800, day, own.skies(Some(part)), None)
            }
            (Kept::Anno117(own, _), Some(ahead)) => {
                let (mut day, now) = (own.at(Some(part)), ahead.at(seconds));
                way.even = Some(now.even);
                daylight_117::lit(&mut day, now.even);
                (Which::Anno117, day, now.skies, now.new)
            }
            _ => return None,
        };
        let table = self.tables.as_ref().map(|(first, own)| {
            let share =
                day.color_tables.iter().find(|own| own.0 == *first).map_or(0.0, |own| own.1);
            own.mixed(share)
        });
        let end = self.at(way.to)?;
        let moment = day.moment;
        let is_night = moment.is_some_and(|own| !own.is_day);
        let timed = Timed {
            time: way.to,
            // People and sounds have the hour that is wanted at once (0x14f464830 sets it first).
            hour: Hour { moment, is_night, period: end.hour.period },
            light: Light::of(which, &day),
            skies: Some(skies),
            comes,
            environment: None,
            wind: end.wind,
            table,
            eye: None,
        };
        Some((timed, hour))
    }

    /// The light at that time; None: it was not read.
    pub fn at(&self, time: Time) -> Option<&Timed> {
        self.hours.iter().find(|own| own.time == time)
    }

    /// The same for *finish*, which has had `bring`. *way*: that it is on, so many seconds.
    pub fn grades(&self, gl: &Gl, finish: &mut Finish, timed: &Timed, way: Option<(&Way, f64)>) {
        let share = way.map_or(1.0, |(own, gone)| (gone / own.glide.seconds()).clamp(0.0, 1.0));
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
