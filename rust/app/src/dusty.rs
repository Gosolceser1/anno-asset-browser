//! The dust of the shows: which effects of the open game it is made of, and what a show raises.
//! The twin of what app/floor_dust.py has round anno_effects::dust.
use std::f64::consts::TAU;

use anno_effects::billows::{self, Course};
use anno_effects::chips::COMES;
use anno_effects::drawn::{Drawn, Draws};
use anno_effects::dust::{Body, Dust, Falls, Floor, Moment, Scenery};
use anno_effects::dust::{around, bodies, clear_view};
use anno_effects::film_camera::Plays;
use anno_effects::first_sign;
use anno_effects::marks;
use anno_effects::raised::Like;
use anno_effects::shape::{Pose, Way, minus};
use anno_effects::small::{LIGHT, Thrown};
use anno_effects::twister;
use anno_effects::wet::{MOST, Wet};
use anno_files::cfg::Node;
use anno_files::game::{Game, Which};
use anno_files::particle_rules::ParticleRules;
use anno_render::gl::Gl;
use anno_render::particles::{How, Particles, Stands};
use anno_render::scars::{Lies, Scar};

use crate::cloud::{Cloud, DENSE, course};
use crate::colors::{Color, Tints, over};
use crate::debris::Throw;
use crate::flung::Flights;
use crate::model::is_mirrored;
use crate::pieces::Pieces;
use crate::shipped::{Shipped, placed};
use crate::show::Show;
use crate::site_dust::{SiteDust, larger, measures};
use crate::smolders::Smolders;
use crate::splashes::Splashes;

/// Which effects of a game the dust is made of, each a cfg and the effect in it: the viewer's
/// own choice.
struct Sources {
    /// The dust of building, whose tint all of it has.
    ring: &'static str,
    cloud: [&'static str; 2],
    impact: [&'static str; 2],
    collapse: [&'static str; 2],
    /// What the engine starts once at an object that falls: 1800 0x141cc461d, 117 0x1424d2867.
    burst: &'static str,
    /// So bright as our dust is beside it: ours lies in its own shade (`DustShade`), and that of
    /// the game's burst has none.
    shaded: f64,
    /// And so much of it is there: what falls has to be seen again soon.
    thin: f64,
    /// The stones that a hard hit throws up. Anno 117 has none like that.
    thrown: Option<[&'static str; 2]>,
    /// Bricks break into lumps, lime plaster and soft stone go to powder.
    thick: f64,
    /// So much paler than what breaks it is: Anno 117 builds of lime plaster and light stone.
    paler: f64,
}

const OF_1800: Sources = Sources {
    ring: "data/graphics/effects/feedback/construct_dust.cfg",
    cloud: [
        "data/dlc09/graphics/quest/quest_effects/big_dust_01.cfg",
        "fog_vehicle_track_dust_01_loop",
    ],
    impact: ["data/graphics/effects/military/explosions/impact_brick.cfg", "hit_brick_base_smoke"],
    collapse: ["data/graphics/effects/feedback/collapse_smoke.cfg", "dust_building_crumble_01"],
    burst: "data/graphics/effects/feedback/collapse_smoke.cfg",
    shaded: 0.35,
    thin: 0.45,
    thrown: Some([
        "data/graphics/effects/military/explosions/dust_explosion_stone.cfg",
        "explosion_rocks_large",
    ]),
    thick: 0.4,
    paler: 0.35,
};
const OF_117: Sources = Sources {
    ring: "data/base/graphics/engine/feedback/construct_dust.cfg",
    cloud: ["data/base/graphics/library/effects/air/dust_production_01.cfg", "dust_production_01"],
    impact: [
        "data/base/graphics/library/effects/air/dust_construction_small_01.cfg",
        "dust_construction_small_01",
    ],
    collapse: [
        "data/base/graphics/library/effects/earth/collapsing_building_small_01.cfg",
        "smoke_collapsing_small_01",
    ],
    burst: "data/base/graphics/engine/feedback/collapse_smoke.cfg",
    shaded: 0.5,
    thin: 0.8,
    thrown: None,
    thick: 1.0,
    paler: 0.6,
};

/// What the dust of a game is made of.
pub struct Stuff {
    which: Which,
    pub cloud: Cloud,
    courses: [Course; 2],
    likes: [Like; 2],
    thick: f64,
    tints: Tints,
    churns: Shipped,
    thrown: Option<Shipped>,
    burst: Shipped,
    shaded: f64,
    thin: f64,
    /// MeshRadius of the object: so many times as large the engine makes its burst.
    radius: f64,
    rules: ParticleRules,
    /// Of what the game puts on the water: they come up in a show instead of all dust.
    pub splashes: Option<Splashes>,
    /// The game's smoke over what is left of the object, where it has one.
    smolders: Option<Smolders>,
    /// What the game itself starts at its foot when it is planned and built.
    pub site: Option<SiteDust>,
}

impl Stuff {
    /// Read it from the *game*; what is missing there is an error, not a stand-in. *cfg*: the
    /// file of the object.
    pub fn new(game: &Game, cfg: &str) -> Result<Self, String> {
        let own = match game.which {
            Which::Anno1800 => &OF_1800,
            Which::Anno117 => &OF_117,
        };
        let read = |[cfg, name]: [&str; 2]| Shipped::read(game, cfg, Some(name));
        let like = |source: [&str; 2], number| {
            let own = read(source)?;
            let found = course(&own.effect, own.look.speed, number);
            found.ok_or(format!("{}: no particles", source[1]))
        };
        let ((impact, first), (collapse, second)) = (like(own.impact, 0)?, like(own.collapse, 1)?);
        let ring = Shipped::read(game, own.ring, None)?;
        let [red, green, blue, _] = ring.look.tint;
        let mut churns = read(own.cloud)?;
        let cloud = Cloud::new(churns.effect.clone());
        let cloud = cloud.ok_or("nothing of the game's dust can be seen")?;
        churns.effect = cloud.effect.clone();
        Ok(Self {
            which: game.which,
            cloud,
            courses: [impact, collapse],
            likes: [first, second],
            thick: own.thick,
            tints: Tints { own: [red, green, blue], shows: ring.shows, paler: own.paler },
            churns,
            thrown: own.thrown.map(read).transpose()?,
            burst: Shipped::read(game, own.burst, None)?,
            shaded: own.shaded,
            thin: own.thin,
            radius: radius(game, cfg),
            rules: ParticleRules::read(game, &mut Vec::new()),
            splashes: None,
            smolders: Smolders::read(game, cfg),
            site: SiteDust::read(game, cfg)
                .map_err(|why| {
                    crate::window::say(&format!("NOT DRAWN: the dust of building: {why}"))
                })
                .ok(),
        })
    }

    /// Which *pieces* make the heap that smokes.
    pub fn heap_of(&mut self, pieces: &Pieces) {
        self.smolders.iter_mut().for_each(|own| own.rises_from(pieces));
    }

    /// It is shown as a ruin: that smokes already.
    pub fn smokes_already(&mut self) {
        self.smolders = None;
    }

    pub fn likes(&self) -> [Like; 2] {
        self.likes
    }

    /// The tint of the dust of something made of these *pieces*.
    pub fn tints_of(&self, made: &Made, pieces: &Vec<usize>) -> Vec<Color> {
        self.tints.of_bodies(made, std::iter::once(pieces))
    }

    /// Bring it all to the card, in the order of `CLOUDS`, `BURST` and `STONES`; what hits throw
    /// to the *flights*.
    pub fn particles(&mut self, gl: &Gl, flights: &mut Flights) -> Result<Particles, String> {
        let mut found = Particles::new(gl, self.which)?;
        found.follows(gl, &self.rules);
        for own in [&self.churns, &self.burst].into_iter().chain(&self.thrown) {
            own.add(gl, &mut found)?;
        }
        self.splashes.iter_mut().for_each(|own| own.add(gl, (&mut found, flights)));
        self.smolders.iter_mut().for_each(|own| own.add(gl, (&mut found, flights)));
        self.site.iter_mut().for_each(|own| own.add(gl, (&mut found, flights)));
        Ok(found)
    }
}

/// Seconds before the last landing at which the heap begins to smoke: that takes a while to grow.
const EARLY: f64 = 1.5;

const CLOUDS: usize = 0;
const BURST: usize = 1;
const STONES: usize = 2;

/// By how much the engine makes the burst of that object larger (1800 0x141cc45f5, 117
/// 0x1424d2815): its radius when that is over 0, else not at all.
fn radius(game: &Game, cfg: &str) -> f64 {
    let read = || {
        let text = String::from_utf8_lossy(&game.bytes(cfg).ok()?).into_owned();
        Some(larger(measures(&Node::read(&text)).1))
    };
    let own = read().unwrap_or(1.0);
    crate::journal::tells(&format!("the game's dust of a collapse is {own} times as large"));
    own
}

/// A cloud in one picture.
pub struct Seen {
    pub matrix: [f64; 16],
    /// Red, green, blue and how much of it there is.
    pub tint: [f64; 4],
    /// The seconds that the effect has played.
    pub seconds: f64,
    /// Where it is, half of its width and what its middle hides: for its shade.
    pub shades: ([f64; 3], f64, f64),
}

impl Seen {
    /// For the card.
    pub fn stands(&self) -> Stands {
        let Self { matrix, tint, seconds, .. } = *self;
        Stands {
            effect: CLOUDS,
            matrix,
            tint,
            seconds,
            soft: true,
            afar: None,
            how: How { is_blown: false, ..How::default() }, // it goes the way of its billows
        }
    }
}

/// The colour of each piece (`colors::of_pieces`).
pub type Made = Vec<(Option<Color>, f64)>;

/// How high a cloud of a whirlwind is, a share of its width.
const FLAT: f64 = 0.85;
/// Times half the thickness of a burning rock: so far to each side the ground is burnt.
const BURNT: f64 = 5.0;

/// Numbers from 0 to 1 in the order of that *state*, the same in every run.
fn dice(state: &mut u64) -> impl FnMut() -> f64 + '_ {
    || {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        (*state >> 11) as f64 / (1_u64 << 53) as f64
    }
}

/// The dust of one show.
pub struct Raises {
    /// The tint of the dust of each body.
    tints: Vec<Color>,
    dust: Dust,
    scenery: Scenery,
    /// The number in the show of each body.
    groups: Vec<usize>,
    flown: f64,
    /// When the first hit came, by the clock of the dust: the game's burst starts with it.
    burst: Option<f64>,
    /// When nearly all of them had come, by the same clock: from then on the heap smokes.
    lies: Option<f64>,
    /// The share of the way home that is over.
    home: f64,
    chance: u64,
    /// The seconds of its first sign that are over, and how hard that shook the building then.
    signed: (f64, f64),
    /// Where dust comes out then, with the number of the body.
    cracks: Vec<(usize, Way)>,
    /// What was thrown off since the last picture.
    pub throws: Vec<Throw>,
    /// What comes up out of the water; None: it stands on the ground.
    wet: Option<Wet>,
    /// The clouds of a whirlwind now.
    twister: Vec<twister::Cloud>,
    /// What draws the dust along.
    drawn: Option<Drawn>,
}

impl Raises {
    pub fn new(show: &Show, pieces: &Pieces, stuff: &Stuff, made: &Made) -> Option<Self> {
        let site = show.site();
        let whole = around(&pieces.blocks)?;
        let together: Vec<_> = show.groups().iter().map(|own| own.pieces.clone()).collect();
        let bodies = bodies(&pieces.blocks, &together, whole.diagonal());
        let of = |own: &[usize]| together.iter().position(|other| other == own);
        let groups: Vec<usize> = bodies.iter().filter_map(|own| of(&own.pieces)).collect();
        let hits = |&own: &usize| show.landings(own, 0.0, show.calm()).into_iter();
        let strongest = groups.iter().flat_map(hits).map(|own| own.hard).fold(0.0, f64::max);
        let scenery = Scenery {
            blocks: pieces.blocks.clone(),
            whole,
            ground: site.scene.ground,
            breaks: bodies.iter().map(|own| show.bursts(own.pieces[0])).collect(),
            bodies,
            strongest,
            apart: show.is_apart(),
            likes: stuff.likes,
        };
        let tints = stuff.tints.of_bodies(made, scenery.bodies.iter().map(|own| &own.pieces));
        let chance = 0x9E37_79B9_7F4A_7C15;
        let (dust, throws) = (Dust::default(), Vec::new());
        let wet = stuff.splashes.as_ref().map(|_| Wet::default());
        let (twister, drawn) = (Vec::new(), show.draws());
        let on = |own: &Body| -> Vec<Way> {
            own.pieces.iter().filter_map(|&at| pieces.points.get(at)).flatten().copied().collect()
        };
        let points: Vec<Vec<Way>> = scenery.bodies.iter().map(on).collect();
        let boxes = scenery.bodies.iter().map(|own| &own.block);
        let boxes = boxes.zip(points.iter().map(Vec::as_slice));
        let cracks = first_sign::cracks(boxes, &scenery.whole, scenery.ground);
        Some(Self {
            tints,
            dust,
            scenery,
            groups,
            flown: 0.0,
            burst: None,
            lies: None,
            home: 0.0,
            chance,
            signed: (0.0, 0.0),
            cracks,
            throws,
            wet,
            twister,
            drawn,
        })
    }

    /// Go on to that second of the *show*, in which the pieces have those *poses*. How many
    /// seconds of the dust that is.
    pub fn step(&mut self, show: &Show, stuff: &Stuff, flown: f64, poses: &[Pose]) -> f64 {
        let (before, seconds) = (self.flown, (flown - self.flown).max(0.0));
        self.flown = flown;
        let ways: Vec<Way> = poses.iter().map(|own| own.way).collect();
        let faded: Vec<f64> = poses.iter().map(|own| own.faded).collect();
        let mut hits = Vec::new();
        for (body, &group) in self.groups.iter().enumerate() {
            hits.extend(show.landings(group, before, flown).into_iter().map(|hit| (body, hit)));
        }
        // What a black hole swallows does not collapse: that smoke would hang there after it has shut.
        let falls = self.drawn.is_none_or(|own| own.by != Draws::Hole);
        if self.scenery.apart && falls && !hits.is_empty() && self.wet.is_none() {
            self.burst.get_or_insert(self.dust.clock());
        }
        self.home = show.gone_home(flown);
        if self.burst.is_some() && self.lies.is_none() {
            let comes = |&own: &usize| !show.landings(own, flown + EARLY, show.calm()).is_empty();
            if !self.groups.iter().any(comes) {
                self.lies = Some(self.dust.clock());
            }
        }
        let now = Moment { ways: &ways, faded: &faded, hits: &hits, home: self.home };
        let has = |kind| kind == marks::Kind::Crack || stuff.which == Which::Anno1800;
        let mut chance = dice(&mut self.chance);
        let lasts = stuff.thrown.as_ref().map_or(0.0, Shipped::lasts);
        // In slow motion, and in a large building, it is slow too.
        let seconds = seconds * show.runs(flown);
        self.dust.step(&self.scenery, &now, seconds, lasts, has, &mut chance);
        let clock = self.dust.clock();
        for ([x, _, z], thick) in show.burnt(before, flown) {
            self.dust.marks.burns([x, z], BURNT * thick, clock, &mut chance);
        }
        drop(chance);
        if let Some((wet, own)) = self.wet.as_mut().zip(stuff.splashes.as_ref()) {
            // On the water nothing raises dust.
            self.dust.puffs.clear();
            self.dust.thrown.clear();
            let lasts = own.lasts(MOST * self.scenery.whole.diagonal());
            wet.step((&self.scenery, &self.dust), poses, now.home, seconds, lasts);
        }
        if let Some(own) = &mut self.drawn {
            own.closes = show.closes(flown);
            if own.closes >= 1.0 {
                self.dust.puffs.clear(); // or they were back when the hole opens again
            }
        }
        self.throws = self.thrown(show, before, flown);
        // On the water there is no dust to carry up.
        self.twister = if self.wet.is_none() { show.twister(flown) } else { Vec::new() };
        seconds
    }

    /// The dust of the show's first sign, *since* seconds after the click, which shakes the
    /// building so *hard*: out of its doors, windows and cracks, once.
    pub fn signs(&mut self, since: f64, hard: f64) {
        let (before, was) = std::mem::replace(&mut self.signed, (since, hard));
        if self.wet.is_some() {
            return; // on the water nothing raises dust
        }
        let still = vec![[0.0; 3]; self.scenery.blocks.len()];
        let faded = vec![0.0; still.len()];
        let now = Moment { ways: &still, faded: &faded, hits: &[], home: 0.0 };
        let shakes = was < first_sign::DUSTY && hard >= first_sign::DUSTY;
        let of = |&(body, point): &(usize, Way)| {
            let block = &self.scenery.bodies[body].block;
            let [x, _, z] = block.middle();
            let under = minus(point, [x, block.low[1], z]);
            Floor { body, falls: Falls::Trembles, under }
        };
        let cracks = self.cracks.iter().filter(|_| shakes);
        let floors: Vec<Floor> = cracks.map(of).collect();
        let seconds = (since - before).max(0.0);
        self.dust.opens(&self.scenery, &now, &floors, seconds, &mut dice(&mut self.chance));
    }

    /// What breaks off where something lands, and before it does while a building is put together.
    fn thrown(&self, show: &Show, before: f64, flown: f64) -> Vec<Throw> {
        let Scenery { bodies, apart, .. } = &self.scenery;
        let mut found: Vec<Throw> = Vec::new();
        for &(body, hit) in &self.dust.hits {
            let Body { pieces, block } = &bodies[body];
            let [x, _, z] = block.middle();
            found.push(Throw {
                pieces: pieces.clone(),
                block: *block,
                under: minus(hit.place, [x, block.low[1], z]),
                share: hit.dusty * hit.hard,
                stays: *apart,
                ahead: None,
            });
        }
        if *apart {
            return found;
        }
        for (body, &group) in self.groups.iter().enumerate() {
            let hits = show.landings(group, before + COMES, flown + COMES).into_iter();
            for hit in hits.filter(|own| own.hard >= LIGHT && !self.dust.rises(body)) {
                found.push(Throw {
                    pieces: bodies[body].pieces.clone(),
                    block: bodies[body].block,
                    under: [0.0; 3],
                    share: hit.dusty * hit.hard,
                    stays: false,
                    ahead: Some(COMES * show.runs(flown)),
                });
            }
        }
        found
    }

    /// How hard each of the bodies hit that came down since the last picture.
    pub fn landed(&self) -> &[f64] {
        self.dust.landed()
    }

    /// What lies on the ground now, after the share *home* of the way home.
    pub fn lies(&mut self, home: f64) -> Option<Lies> {
        if self.wet.is_some() {
            return None;
        }
        let color = self.color();
        let clock = self.dust.clock();
        let on = (&self.scenery.whole, self.scenery.ground);
        let own = self.dust.marks.now(clock, home, on, color)?;
        let scar = |own: &marks::Drawn| Scar {
            is_dent: own.kind == marks::Kind::Dent,
            place: own.place,
            room: own.room,
            turn: own.turn,
            shown: own.shown,
        };
        let marks::Lies { ground, middle, half, high, shown, color, .. } = own;
        let scars = own.marks.iter().map(scar).collect();
        Some(Lies { scars, ground, middle, half, high, shown, color })
    }

    /// The dust that the engine itself starts where an object falls: once, at its place. In the
    /// colour of all the other dust.
    fn burst(&self, stuff: &Stuff) -> Option<Stands> {
        let (own, clock) = (&stuff.burst, self.dust.clock());
        let since = clock - self.burst?;
        let side = if is_mirrored(stuff.which) { -1.0 } else { 1.0 };
        let [x, y, z] = own.stands.map(|at| at * stuff.radius);
        let [red, green, blue] = over(self.color(), own.shows).map(|one| one * stuff.shaded);
        (since < own.lasts()).then(|| Stands {
            effect: BURST,
            matrix: placed([side * x, y, z], own.scale * stuff.radius, 0.0, 1.0),
            tint: [red, green, blue, own.look.tint[3] * stuff.thin],
            seconds: own.time(since),
            soft: own.look.is_soft,
            afar: own.look.afar,
            how: How { is_blown: false, ..How::default() },
        })
    }

    /// The colour of the dust of the whole building.
    fn color(&self) -> Color {
        let many = self.tints.len().max(1) as f64;
        std::array::from_fn(|at| self.tints.iter().map(|own| own[at]).sum::<f64>() / many)
    }

    /// The splinters that fly now, for the next picture of the *flights*.
    pub fn throws(&self, stuff: &Stuff, flights: &mut Flights) {
        if let Some((wet, own)) = self.wet.as_ref().zip(stuff.splashes.as_ref()) {
            own.throws(&wet.live, self.dust.clock(), flights);
        }
    }

    /// The stones in the air now, and the game's own burst of dust, or the water.
    pub fn stones(&self, stuff: &mut Stuff) -> Vec<Stands> {
        if let Some((wet, own)) = self.wet.as_ref().zip(stuff.splashes.as_mut()) {
            return own.now(&wet.live, self.dust.clock());
        }
        let mut found: Vec<Stands> = self.burst(stuff).into_iter().collect();
        if let Some((own, lies)) = stuff.smolders.as_mut().zip(self.lies) {
            found.extend(own.now(self.dust.clock() - lies, self.home));
        }
        let Some(own) = &stuff.thrown else { return found };
        let clock = self.dust.clock();
        let one = |stone: &Thrown| {
            let scale = stone.size(own.effect.extents, own.scale) * own.scale;
            let [red, green, blue] = over(*self.tints.get(stone.body)?, own.shows);
            Some(Stands {
                effect: STONES,
                matrix: placed(stone.place, scale, stone.turn, 1.0),
                tint: [red, green, blue, own.look.tint[3]],
                seconds: own.time(clock - stone.starts),
                soft: own.look.is_soft,
                afar: own.look.afar,
                how: How { is_blown: false, ..How::default() }, // it goes the way of its billows
            })
        };
        found.extend(self.dust.thrown.iter().filter_map(one));
        found
    }

    /// The clouds as they are now.
    pub fn seen(&mut self, stuff: &Stuff, poses: &[Pose], air: Air) -> Vec<Seen> {
        let of = (&self.tints[..], self.drawn.as_ref());
        let mut found = seen(&mut self.dust, &self.scenery, of, stuff, poses, air);
        found.extend(self.twister.iter().filter_map(|own| self.whirls(stuff, own, air.0)));
        found
    }

    /// One cloud of a whirlwind, in the colour of the largest body's dust.
    fn whirls(&self, stuff: &Stuff, own: &twister::Cloud, yaw: f64) -> Option<Seen> {
        let Scenery { whole, ground, .. } = &self.scenery;
        let twister::Cloud { place, size, turn, age, .. } = *own;
        let thick = own.thick * stuff.thick * clear_view(whole, *ground, place, size, yaw);
        let [red, green, blue] = over(*self.tints.first()?, stuff.churns.shows);
        Some(Seen {
            matrix: stuff.cloud.matrix(place, size, turn, FLAT),
            tint: [red, green, blue, (stuff.cloud.denser * thick).min(1.0)],
            seconds: stuff.churns.time(age) + turn / TAU * stuff.cloud.effect.duration(),
            shades: (place, size, DENSE * thick.min(1.0)),
        })
    }
}

/// The side that the picture is seen from, and the way the wind blows, x and z.
pub type Air = (f64, [f64; 2]);

/// The clouds of the *dust* as they are now. *tints*: of the dust of each body, *drawn*: what draws it
/// along.
pub fn seen(
    dust: &mut Dust,
    scenery: &Scenery,
    (tints, drawn): (&[Color], Option<&Drawn>),
    stuff: &Stuff,
    poses: &[Pose],
    (yaw, wind): Air,
) -> Vec<Seen> {
    let (clock, Scenery { whole, ground, bodies, .. }) = (dust.clock(), scenery);
    let one = |puff: &mut anno_effects::dust::Puff| {
        let course = &stuff.courses[puff.billow.course as usize];
        let [x, y, z, size, thick, turn, tall] = billows::now(&puff.billow, course, clock, wind)?;
        let piece = bodies.get(puff.body)?.pieces[0];
        let way = poses.get(piece).map_or([0.0; 3], |own| own.way);
        let place = puff.lowered([x, y, z], way, *ground, clock);
        let (place, size, thick) = match drawn {
            Some(own) => {
                let age = clock - puff.billow.starts;
                let (place, [size, thick]) = own.along(place, [size, thick], age);
                (place, size, thick)
            }
            None => (place, size, thick),
        };
        let thick = thick * stuff.thick * clear_view(whole, *ground, place, size, yaw);
        let [red, green, blue] = over(*tints.get(puff.body)?, stuff.churns.shows);
        Some(Seen {
            matrix: stuff.cloud.matrix(place, size, turn, tall),
            tint: [red, green, blue, (stuff.cloud.denser * thick).min(1.0)],
            seconds: stuff.churns.time(clock - puff.billow.starts)
                + puff.billow.turn / TAU * stuff.cloud.effect.duration(),
            shades: (place, size, DENSE * thick.min(1.0)),
        })
    };
    dust.puffs.iter_mut().filter_map(one).collect()
}
