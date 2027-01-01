//! A show that plays: a building that is put together or taken apart, and the camera that films
//! it.
use std::sync::Arc;

use anno_effects::aim::{Artillery, Gun, Stage};
use anno_effects::air::{Air, Wave};
use anno_effects::apart::{self, Apart, Weapons};
use anno_effects::barrage::{self, Barrage, Cannon, level};
use anno_effects::breaks::{Breaks, Whole};
use anno_effects::chunks::turned;
use anno_effects::collisions::{Collisions, bare, filled};
use anno_effects::dust::around;
use anno_effects::eruption::Seen;
use anno_effects::eruption_ride;
use anno_effects::falling::{Landing, landing};
use anno_effects::film_camera::{FilmCamera, Plays};
use anno_effects::first_sign;
use anno_effects::groups::{Group, Site};
use anno_effects::inside::Room;
use anno_effects::manner::Manner;
use anno_effects::nearing::Nearing;
use anno_effects::outlying::{On, Stays, Thing, carried, one_person, outlying};
use anno_effects::pace;
use anno_effects::pushed::{self, Floors, Stander};
use anno_effects::raid_ride;
use anno_effects::rigid_bodies::Job;
use anno_effects::ruins::Ruins;
use anno_effects::scene::smooth;
use anno_effects::shape::{Block, Pose, Way, minus, plus};
use anno_effects::shell_ride::{Ride, View};
use anno_effects::shots::{EFFECTS, Shot};
use anno_effects::small::Lights;
use anno_effects::stone::Stone;
use anno_effects::together::{self, Together};
use anno_effects::volley;
use anno_files::game::Which;
use anno_sound::happens::What;
use anno_sound::slowed::Gone;

use crate::airship;
use crate::carried::{Moved, Stand};
use crate::guns;
use crate::noises::{AHEAD, By, Moment, Moments, thuds};
use crate::pieces::Pieces;
use crate::slow_sounds;
use crate::volcano;

const SPARE: f64 = 0.05; // seconds before the first one falls
const THERE: f64 = 0.2; // seconds that the camera is there before the first shot falls
/// How hard a heavy piece that is only lifted off sounds beside one that falls, and the least of a light one.
const LOOSE: f64 = 0.3;
const LIGHTEST: f64 = 0.3;
const BACK: f64 = 0.95; // time that runs so fast after a slow motion is back
/// Seconds in which the work in a building is silent once it breaks, and is heard again when all is still.
const BREAKS: f64 = 0.4;
const RESTS: f64 = 0.8;
/// From that share of the way home on it is heard again.
const NEARLY_HOME: f64 = 0.9;

/// The guns of a show.
struct Row {
    ride: Ride,
    places: Vec<Way>,
    away: [f64; 2],
    fires: Vec<f64>,
    hits: Vec<guns::Hit>,
}

/// The second of each piece at which it falls.
fn lets_go(own: &Apart) -> impl Iterator<Item = f64> + '_ {
    own.flight.ways.iter().filter_map(|own| own.core().lets_go)
}

/// How it is heard to stand there at the end: repaired after a show that wrecked it, else like one that is put down.
fn stands_again(plan: &Plan) -> What {
    let is_wrecked = match plan {
        Plan::Together(own) => !own.blasts.is_empty(),
        Plan::Apart(own) => {
            own.explodes().is_some() || own.sinks().is_some() || lets_go(own).next().is_some()
        }
    };
    if is_wrecked { What::Repaired } else { What::Built }
}

/// All of it that is heard.
fn moments(plan: &Plan) -> Vec<Moment> {
    let mut found = Vec::new();
    let mut comes =
        |number, at, from, what, place| found.push(Moment::new(number, at, from, what, place));
    let whole = site_of(plan).scene.whole.middle();
    let own = match plan {
        Plan::Together(own) => {
            // The first blast tears it apart, and what stands again is one that was repaired.
            let first = own.blasts.first().into_iter();
            first.for_each(|own| comes(0, own.at, By::House, What::Explodes, whole));
            comes(1, own.stands_at(), By::House, stands_again(plan), whole);
            found.extend(implodes(own, whole));
            return found;
        }
        Plan::Apart(own) => own,
    };
    // They hit as good as together: one sound is enough, more would only be cut off.
    if let Some((at, place)) = own.volley().and_then(|own| own.first_hit()) {
        comes(0, at, By::Shell, What::Impact, place);
    }
    if let Some((at, place)) = own.volley().and_then(|own| own.first_comes()) {
        comes(0, at, By::Shell, What::Launch, place);
    }
    let all = own.barrage().into_iter().flat_map(|own| &own.shells);
    for (number, own) in all.enumerate() {
        comes(number, own.fires, By::Shell, What::Launch, own.muzzle);
        comes(number, own.hits, By::Shell, What::Impact, own.end);
    }
    // The game's airship lets go of all in one attack: one sound more, at the ship (0x140cfcf08).
    let first =
        own.raid().and_then(|own| own.bombs.iter().min_by(|a, b| a.drops.total_cmp(&b.drops)));
    if let Some(own) = first {
        comes(0, own.drops, By::Bomb, What::Volley, own.from);
    }
    let all = own.raid().into_iter().flat_map(|own| &own.bombs);
    for (number, own) in all.enumerate() {
        comes(number, own.drops, By::Bomb, What::Launch, own.from);
        comes(number, own.hits, By::Bomb, What::Impact, own.end);
    }
    let all = own.eruption().into_iter().flat_map(|own| &own.rocks);
    for (number, own) in all.enumerate() {
        comes(number, own.flies, By::Rock, What::Launch, own.from);
        comes(number, own.hits, By::Rock, What::Impact, own.end);
    }
    let falls = lets_go(own).fold(f64::INFINITY, f64::min);
    let falls = own.sinks().map_or(falls, |sinks| falls.min(sinks));
    // One sound for all of it: that of an explosion has the falling in it.
    let (at, what) = match own.explodes() {
        Some(at) => (at, What::Explodes),
        None => (falls, if own.is_shot() { What::Shot } else { What::Ruined }),
    };
    if at.is_finite() {
        comes(0, at, By::House, what, whole);
    }
    found
}

/// An explosion that runs backwards swells up from when on its pieces fly back, until all shuts at once.
fn implodes(own: &Together, place: Way) -> Option<Moment> {
    if !own.is_backwards() {
        return None;
    }
    let all = (0..own.groups.len()).flat_map(|number| own.landings(number, -1.0, own.seconds()));
    let hits = own.clock.shown(all.max_by(|one, two| one.hard.total_cmp(&two.hard))?.at);
    let before = (2..).map(|own| hits - f64::from(own) * 0.02).take_while(|at| *at > 0.0);
    let begins = before.take_while(|at| own.clock.runs(*at) > BACK).last()?;
    let own = Moment::new(0, own.clock.played(begins), By::House, What::Implodes, place);
    Some(Moment { lasts: hits - begins, ..own })
}

/// All that lands, docks or shuts in it, at its second before it is slowed down.
fn landed(plan: &Plan) -> Vec<Landing> {
    match plan {
        Plan::Together(own) => {
            let all = 0..own.groups.len();
            all.flat_map(|number| own.landings(number, -1.0, own.seconds())).collect()
        }
        Plan::Apart(own) => {
            let all = 0..own.groups.len();
            let hits = all.flat_map(|number| own.landings(number, -1.0, own.times.returns));
            // What goes and hits nothing is heard when it comes loose.
            let gone = own.flight.ways.iter().map(|own| own.core());
            let gone = gone.filter(|own| own.strikes.is_empty()).map(|own| {
                let hard = LOOSE * own.weight.clamp(LIGHTEST, 1.0);
                landing(&own.block, own.starts, hard, own.scene.ground, 0.0)
            });
            hits.chain(gone).collect()
        }
    }
}

impl Row {
    fn of(barrage: &Barrage, whole: &Block) -> Option<Self> {
        let toward = barrage.away.map(|own| -own);
        Some(Self {
            ride: Ride::of(barrage, whole)?,
            places: barrage::row(whole, barrage.ground, toward, barrage.size),
            away: barrage.away,
            fires: barrage.shells.iter().map(|own| own.fires).collect(),
            hits: barrage
                .shells
                .iter()
                .map(|own| guns::Hit {
                    at: own.hits,
                    place: own.end,
                    ground: barrage.ground,
                    thick: own.thick,
                })
                .collect(),
        })
    }
}

/// The camera under what comes from above.
enum Under {
    Airship(raid_ride::Ride),
    Rocks(eruption_ride::Ride),
}

impl Under {
    fn of(plan: &Plan) -> Option<Self> {
        let Plan::Apart(own) = plan else { return None };
        let scene = &own.site.scene;
        if let Some(own) = own.eruption() {
            return eruption_ride::Ride::of(own, &scene.whole, scene.toward).map(Self::Rocks);
        }
        let own = raid_ride::Ride::of(own.raid()?, &scene.whole, scene.ground, scene.toward);
        own.map(Self::Airship)
    }

    /// The second of the last hit.
    fn hits(&self) -> f64 {
        match self {
            Self::Airship(own) => own.hits(),
            Self::Rocks(own) => own.hits(),
        }
    }

    fn at(&self, seconds: f64, since: f64, last: View) -> View {
        match self {
            Self::Airship(own) => own.at(seconds, since, last),
            Self::Rocks(own) => own.at(seconds, since, last),
        }
    }
}

fn site_of(plan: &Plan) -> &Site {
    match plan {
        Plan::Together(own) => &own.site,
        Plan::Apart(own) => &own.site,
    }
}

enum Plan {
    Together(Box<Together>),
    Apart(Box<Apart>),
}

/// What the film camera sees of the model: all that stands on its ground, or an *open* one as its
/// pieces are laid out (`stage_of` in app/exploded_shows.py). *room*: that inside.
pub fn stage_of(site: &Site, open: Option<Vec<Block>>, room: Option<Arc<Room<'static>>>) -> Stage {
    let whole = site.scene.whole;
    let mut closed = site.stands;
    closed.low[1] = whole.low[1];
    let blocks = open.filter(|own| !own.is_empty()).unwrap_or_else(|| vec![closed]);
    let block = around(&blocks).unwrap_or(closed);
    let ground = level(&block, site.scene.ground);
    Stage { block, ground, blocks, room, whole: Some(whole), gun: None, begins: None }
}

/// What hits what: the *job* is for the card.
struct Falls {
    collisions: Collisions,
    job: Option<Job>,
    bodies: usize,
}

pub struct Show {
    pub name: &'static str,
    moments: Moments,
    /// The time in which its sounds run, None is as always.
    slowed: Option<Gone>,
    /// The second of the show at which the building breaks.
    breaks_at: f64,
    /// What was taken apart is told to stand again.
    stands_again: bool,
    plan: Plan,
    /// The guns that shell it, and the gun of the game.
    guns: Option<Row>,
    cannon: Option<Cannon>,
    under: Option<Under>,
    /// What of it is in chunks, and where these are.
    pub ruins: Ruins,
    /// The people among the small things whom it has thrown over, and how.
    pub thrown: Vec<(usize, Pose)>,
    /// What those who walk stand on by now.
    pub floors: Floors,
    /// What falls onto each other, until the film of that is there.
    falls: Option<Falls>,
    /// The last second at which it could go on without the film of what falls.
    stood: Option<f64>,
    /// When it began; None: it waits until the camera is there.
    began: Option<f64>,
    /// What comes from far away until then, and the second up to which it has come.
    coming: Option<(Nearing, f64)>,
    /// When the user started it, and the seconds from the last picture until it begins.
    asked: Option<f64>,
    left: f64,
}

/// How many of them put a building together.
pub fn together() -> usize {
    together::STYLES.len()
}

/// All, whichever game has them: first those that put a building together.
pub fn names() -> impl Iterator<Item = &'static str> {
    names_of(None)
}

/// Those that *which* game has, None: any. Only Anno 1800 has airships, and only Anno 117 a
/// volcano.
pub fn names_of(which: Option<Which>) -> impl Iterator<Item = &'static str> {
    let is_there = move |own: &&str| match which {
        Some(Which::Anno1800) => *own != pace::ERUPTS,
        Some(Which::Anno117) => *own != pace::BOMBED,
        None => true,
    };
    let first = together::STYLES.iter().map(|own| own.name);
    first.chain(apart::STYLES.iter().map(|own| own.name)).filter(is_there)
}

/// The yaw from which the show with that *name* is filmed, on the whole, when the *front* of the
/// model is at that one.
pub fn side_of(name: &str, front: f64) -> Option<f64> {
    let shot = EFFECTS.iter().find(|own| own.0 == name)?.1;
    Some(front + shot.facing(front).side())
}

impl Show {
    /// *toward*: the unit way (x, z) to the camera. None for a name that there is not.
    /// *stone*: how its walls break. *weapons*: those of the game.
    pub fn new(
        name: &str,
        pieces: &Pieces,
        toward: [f64; 2],
        manner: &Manner,
        stone: &Stone,
        weapons: Weapons,
    ) -> Option<Self> {
        let model = pieces.model(toward);
        let mut plan = match Together::new(name, &model, manner) {
            Some(own) => Plan::Together(Box::new(own)),
            None => Plan::Apart(Box::new(Apart::new(
                name,
                &model,
                manner,
                weapons,
                Some(&pieces.points),
            )?)),
        };
        let site = site_of(&plan);
        // Cloth comes down as it is: it has no stone inside.
        let spared = &pieces.bodies | &pieces.soft;
        let whole = Whole {
            blocks: &pieces.blocks,
            triangles: pieces.split.piece_of.len(),
            storeys: pieces.split.stories.values().map(|own| own.pieces.len()).max().unwrap_or(1),
            spared: &spared,
            size: site.scene.size,
        };
        let (breaks, falls) = match &mut plan {
            Plan::Together(own) => (Breaks::of_together(own, &whole, stone), None),
            Plan::Apart(own) => {
                let breaks = Breaks::of_apart(own, &whole, stone);
                let blocks = pieces.blocks.as_slice();
                let flight = &own.flight;
                let falls = |piece: usize| {
                    let way = flight.pieces.get(piece).and_then(|own| own.way);
                    way.is_some_and(|way| flight.ways[way].core().lets_go.is_some())
                };
                let mut chunks = std::collections::BTreeMap::new();
                for own in &breaks.pieces {
                    let on = pieces.points.get(own.piece).map_or(&[][..], Vec::as_slice);
                    if let Some(cells) = breaks.cells(own.piece) {
                        let boxes = filled(cells, on).into_iter().zip(bare(cells, on));
                        chunks.insert(own.piece, boxes.collect::<Vec<_>>());
                    }
                }
                let on = |own: &Thing| {
                    let whole = blocks.get(own.host).filter(|_| falls(own.host)).ok_or(Stays)?;
                    let chunk = breaks.chunk_at(own.host, own.base.middle());
                    let chunk = chunk.and_then(|at| chunks.get(&own.host)?.get(at));
                    let whole = On { block: *whole, is_chunk: false };
                    let of = |&(block, is_bare): &(Block, bool)| {
                        (!is_bare).then_some(On { block, is_chunk: true })
                    };
                    Ok(chunk.map_or(Some(whole), of))
                };
                let is_somebody = |own: &Thing| pieces.crowd.contains(&own.number);
                let things = pieces.things().map(|own| {
                    let block = if is_somebody(&own) { one_person(&own.block) } else { own.block };
                    Thing { block, ..own }
                });
                let beside = outlying(things, on, whole.size);
                let is_beam = |piece: usize| falls(piece) && breaks.cells(piece).is_none();
                let things = pieces.things().filter(|own| !is_somebody(own));
                let broad = carried(blocks, things, &beside, is_beam);
                // A rope or a rail that falls on its own would make its chunk as large as itself.
                let points = pieces.points_without(&beside);
                let falls = Collisions::new(
                    own,
                    (&broad, &points, &pieces.soft),
                    &beside,
                    &pieces.people,
                    &breaks,
                    stone,
                );
                (breaks, falls)
            }
        };
        let falls = falls.map(|(collisions, job)| Falls {
            collisions,
            bodies: job.bodies.len(),
            job: Some(job),
        });
        let name = names().find(|own| *own == name)?;
        let under = Under::of(&plan);
        let guns = match &plan {
            Plan::Apart(own) => {
                own.barrage().and_then(|own| Row::of(own, &site_of(&plan).scene.whole))
            }
            Plan::Together(_) => None,
        };
        let (clock, breaks_at) = match &plan {
            Plan::Together(own) => (&own.clock, f64::NEG_INFINITY),
            Plan::Apart(own) => {
                let starts = own.flight.ways.iter().map(|own| own.core().starts);
                (&own.times.clock, starts.fold(f64::INFINITY, f64::min))
            }
        };
        let seconds = match &plan {
            Plan::Together(own) => own.seconds(),
            Plan::Apart(own) => own.seconds(),
        };
        let slowed = slow_sounds::of(|own| clock.runs(own), seconds);
        let mut heard = moments(&plan);
        if falls.is_none() {
            heard.extend(thuds(landed(&plan)));
        }
        Some(Self {
            name,
            moments: Moments::new(heard),
            slowed,
            breaks_at,
            stands_again: false,
            plan,
            guns,
            cannon: weapons.cannon,
            under,
            ruins: Ruins::new(breaks),
            thrown: Vec::new(),
            floors: Floors::default(),
            falls,
            stood: None,
            began: None,
            coming: None,
            asked: None,
            left: 0.0,
        })
    }

    /// What the card has to work out for it, once.
    pub fn job(&mut self) -> Option<Job> {
        self.falls.as_mut()?.job.take()
    }

    /// That is the film of it.
    pub fn filmed_falls(&mut self, film: Vec<f32>) {
        if let (Plan::Apart(own), Some(falls)) = (&mut self.plan, self.falls.take()) {
            self.ruins.filmed(own, falls.collisions, film, falls.bodies);
            self.moments.adds(thuds(landed(&self.plan)));
        }
    }

    /// Stand still while something would fall already, but its film is not there yet.
    pub fn holds(&mut self, now: f64) {
        let (Plan::Apart(own), Some(falls)) = (&self.plan, &self.falls) else { return };
        let latest = falls.collisions.first_falls() - SPARE;
        if own.times.moment(self.gone(now)).0 > latest {
            self.began = self.stood.map(|gone| now - gone);
        } else {
            self.stood = Some(self.gone(now));
        }
    }

    /// Eight moments that say the most of it, in seconds since it began, and one just after its
    /// end, for whoever looks it through (strips.rs).
    pub fn looked_at(&self) -> Vec<f64> {
        let ends = self.seconds();
        let between = |a: f64, b: f64| 0.5 * (a + b);
        let hardest = |until: f64| {
            let all = (0..self.groups().len()).flat_map(|own| self.landings(own, 0.0, until));
            all.max_by(|a, b| a.hard.total_cmp(&b.hard)).map(|own| own.at)
        };
        match &self.plan {
            Plan::Apart(own) => {
                let (clock, still) = (&own.times.clock, own.times.returns);
                let first = clock.shown(own.cut_from).min(still);
                let heavy = hardest(still).map(|at| clock.shown(at));
                let heavy = heavy.unwrap_or(between(first, still)).clamp(first, still);
                vec![
                    first + 0.15,
                    between(first, heavy).max(first + 0.2),
                    heavy.max(first + 0.2) + 0.1,
                    between(heavy, still).max(first + 0.4),
                    still - 0.05,
                    between(still, ends),
                    ends - 0.02,
                    ends + 0.5,
                ]
            }
            Plan::Together(own) => {
                let shares = [0.03, 0.18, 0.36, 0.54, 0.72, 0.99].map(|share| share * own.calm);
                shares.into_iter().chain([ends - 0.02, ends + 0.5]).collect()
            }
        }
    }

    /// The guns that shell it, after so many *seconds*.
    pub fn guns(&self, seconds: f64) -> Option<guns::Row<'_>> {
        let (Plan::Apart(own), Some(guns)) = (&self.plan, &self.guns) else { return None };
        let (played, gone_home) = own.times.moment(seconds);
        let (places, away, fires, hits) = (&guns.places, guns.away, &guns.fires, &guns.hits);
        Some(guns::Row { places, away, fires, hits, played, gone_home })
    }

    /// The airship over it, after so many *seconds*.
    pub fn airship(&self, seconds: f64) -> Option<airship::Now> {
        let Plan::Apart(own) = &self.plan else { return None };
        let (raid, (played, gone_home)) = (own.raid()?, own.times.moment(seconds));
        let came = self.coming.map_or(0.0, |own| -own.0.first());
        let scene = &own.site.scene;
        let ground = barrage::level(&scene.whole, scene.ground);
        let hit = raid.bombs.iter().filter(|own| own.hits <= played);
        Some(airship::Now {
            place: raid.ship(played),
            way: raid.way,
            falling: own.bombs(seconds),
            hits: hit.map(|own| ([own.end[0], ground, own.end[2]], own.larger, own.hits)).collect(),
            played,
            flies: played - own.times.moment(came).0,
            gone_home,
        })
    }

    /// The volcano behind it at the second *now*. Before it begins only its calm smoke is there.
    pub fn volcano(&self, now: f64) -> Option<volcano::Now> {
        let Plan::Apart(own) = &self.plan else { return None };
        let (eruption, (played, gone_home)) = (own.eruption()?, own.times.moment(self.gone(now)));
        let played = if self.began.is_some_and(|began| now >= began) { played } else { -1.0 };
        let with = |own: Seen| (own, eruption.rocks[own.number]);
        Some(volcano::Now {
            stands: eruption.stands,
            larger: eruption.larger,
            rocks: eruption.at(played).into_iter().map(with).collect(),
            played,
            gone_home,
        })
    }

    /// Whether it needs the volcano.
    pub fn erupts(&self) -> bool {
        matches!(&self.plan, Plan::Apart(own) if own.eruption().is_some())
    }

    /// The clouds of a whirlwind.
    pub fn twister(&self, seconds: f64) -> Vec<anno_effects::twister::Cloud> {
        match &self.plan {
            Plan::Apart(own) => own.twister(seconds),
            Plan::Together(own) => own.twister(seconds),
        }
    }

    /// What draws the dust along that it raises.
    pub fn draws(&self) -> Option<anno_effects::drawn::Drawn> {
        match &self.plan {
            Plan::Apart(own) => own.draws(),
            Plan::Together(own) => own.draws(),
        }
    }

    /// How far the black hole has shut then, 0 to 1.
    pub fn closes(&self, seconds: f64) -> f64 {
        if let Plan::Apart(own) = &self.plan { own.closes(seconds) } else { 0.0 }
    }

    /// The black hole as it is then.
    pub fn hole(&self, seconds: f64) -> Option<anno_effects::apart::Hole> {
        let Plan::Apart(own) = &self.plan else { return None };
        own.hole(seconds)
    }

    /// The shots that are in the air then.
    pub fn flying(&self, seconds: f64) -> Vec<volley::Shot> {
        match &self.plan {
            Plan::Apart(own) => own.shots(seconds).unwrap_or_default(),
            Plan::Together(_) => Vec::new(),
        }
    }

    /// The shot that films it, and where, with the *room* inside.
    pub fn filmed(&self, room: Option<Arc<Room<'static>>>) -> Option<(Shot, Stage)> {
        let shot = EFFECTS.iter().find(|own| own.0 == self.name)?.1;
        let breaks = matches!(self.plan, Plan::Apart(_));
        let mut shot = if room.is_some() { shot.looks_in(breaks) } else { shot };
        if let Some(first) = self.first_shot() {
            shot.early = (first - THERE).clamp(0.0, shot.comes);
        }
        let mut stage = stage_of(self.site(), None, room);
        stage.gun = self.cannon.map(|own| {
            let gun = move |place, away| Gun {
                middle: own.middle_at(place, away),
                muzzle: own.muzzle_at(place, away),
                size: own.size(),
            };
            Arc::new(gun) as Artillery
        });
        stage.begins = self.under.as_ref().map(|own| own.at(0.0, -1.0, [[0.0; 3]; 2]));
        Some((shot, stage))
    }

    /// The second at which the first shot, bomb or rock is on its way, None: none comes from far
    /// away.
    pub fn first_shot(&self) -> Option<f64> {
        let Plan::Apart(own) = &self.plan else { return None };
        let fires = own.barrage().and_then(|own| own.shells.first()).map(|own| own.fires);
        let drops = || own.raid().and_then(|own| own.bombs.first()).map(|own| own.drops);
        let flies = || own.eruption().and_then(|own| own.rocks.first()).map(|own| own.flies);
        let first = fires.or_else(drops).or_else(flies);
        first.map(|first| own.times.clock.shown(first))
    }

    /// Go on to the second *now* while it waits: what breaks begins only when the *camera* is
    /// there, and what comes from far away does that meanwhile.
    pub fn waits_for(&mut self, camera: &FilmCamera, now: f64) {
        if self.began.is_some() {
            return;
        }
        self.asked.get_or_insert(now);
        let films = camera.begins_in().unwrap_or(0.0);
        // A mountain is there already.
        let until = camera.begins_in().filter(|_| !self.erupts());
        if let (None, Some(until), Some(_)) = (self.coming, until, self.first_shot()) {
            self.coming = Some((Nearing::new(until), now));
        }
        // No effect begins before the camera has gone round the model (`shows_round` in
        // app/film_camera.py): what is put together stands there whole until then, and what is
        // taken apart also waits until the camera is where its shot begins.
        let is_there = match self.plan {
            Plan::Together(_) => !camera.shows_round(),
            Plan::Apart(_) => camera.there(),
        };
        let left = self.coming.as_mut().map_or(0.0, |(own, last)| {
            own.step(until, now - std::mem::replace(last, now));
            own.left()
        });
        self.left = films.max(left);
        if is_there && left <= 0.0 {
            self.began = Some(now + left);
        }
    }

    /// While it waits: the seconds since the user started it, and how hard its first sign shakes
    /// the building (`first_sign`). None: it has begun, or nobody has started it.
    pub fn sign(&self, now: f64) -> Option<(f64, f64)> {
        let since = now - self.asked.filter(|_| self.began.is_none())?;
        Some((since, first_sign::strength(since, self.left)))
    }

    pub fn begin(&mut self, now: f64) {
        self.began.get_or_insert(now);
    }

    /// What the lamps of the building do at the second *now*.
    pub fn lights(&self, now: f64) -> Lights {
        let seconds = self.gone(now);
        match &self.plan {
            Plan::Together(own) => Lights::GoOn { seconds, calm: own.calm },
            Plan::Apart(own) => {
                let breaks = || own.times.clock.shown(own.cut_from);
                let sign = self.sign(now).map(|own| (own.0, first_sign::breaks()));
                let (seconds, breaks) = sign.unwrap_or_else(|| (seconds, breaks()));
                Lights::Flicker { seconds, breaks }
            }
        }
    }

    /// The seconds since it began.
    pub fn gone(&self, now: f64) -> f64 {
        self.began.map_or(0.0, |began| now - began)
    }

    /// The same for what comes from far away: before it begins, less than none.
    pub fn nears(&self, now: f64) -> f64 {
        let left = || self.coming.map_or(0.0, |own| own.0.left());
        self.began.map_or_else(|| -left(), |began| now - began)
    }

    pub fn seconds(&self) -> f64 {
        match &self.plan {
            Plan::Together(own) => own.seconds(),
            Plan::Apart(own) => own.seconds(),
        }
    }

    pub fn is_apart(&self) -> bool {
        matches!(self.plan, Plan::Apart(_))
    }

    pub fn site(&self) -> &Site {
        site_of(&self.plan)
    }

    /// What moves in one.
    pub fn groups(&self) -> &[Group] {
        match &self.plan {
            Plan::Together(own) => &own.groups,
            Plan::Apart(own) => &own.groups,
        }
    }

    /// What the group with that *number* hits after the second *before* and up to *now*.
    pub fn landings(&self, number: usize, before: f64, now: f64) -> Vec<Landing> {
        match &self.plan {
            Plan::Together(own) => own.landings(number, before, now),
            Plan::Apart(own) => own.landings(number, before, now),
        }
    }

    /// Whether that *piece* raises dust where it breaks loose; what comes has nothing to.
    pub fn bursts(&self, piece: usize) -> bool {
        let Plan::Apart(own) = &self.plan else { return false };
        let way = own.flight.pieces.get(piece).and_then(|own| own.way);
        way.is_some_and(|way| own.flight.ways[way].core().bursts)
    }

    /// The share of the way home that is over.
    pub fn gone_home(&self, seconds: f64) -> f64 {
        match &self.plan {
            Plan::Together(_) => 0.0,
            Plan::Apart(own) => own.times.moment(seconds).1,
        }
    }

    /// How much time is slowed down then: 1 is as fast as ever, 0 stands still.
    pub fn pace(&self, seconds: f64) -> f64 {
        match &self.plan {
            Plan::Together(own) => own.clock.runs(seconds),
            Plan::Apart(own) => own.times.clock.runs(seconds),
        }
    }

    /// How hard the ground shakes all the time, 0 to 1.
    pub fn rumbles(&self, seconds: f64) -> f64 {
        match &self.plan {
            Plan::Together(own) => own.rumbles(seconds),
            Plan::Apart(own) => own.rumbles(seconds),
        }
    }

    /// How fast time runs then for what flies along with it, such as dust.
    pub fn runs(&self, seconds: f64) -> f64 {
        let clock = match &self.plan {
            Plan::Together(own) => &own.clock,
            Plan::Apart(own) => &own.times.clock,
        };
        clock.runs(seconds) / clock.longer
    }

    /// The explosions of the game that throw the pieces up.
    pub fn explosions(&self) -> &[anno_effects::coming::Blast] {
        match &self.plan {
            Plan::Together(own) => &own.blasts,
            Plan::Apart(_) => &[],
        }
    }

    /// The blasts that are on their way then, for the shaders.
    pub fn blasts(&self, seconds: f64) -> Vec<[f64; 4]> {
        let waves = match &self.plan {
            Plan::Together(own) => own.waves(seconds),
            Plan::Apart(own) => own.waves(seconds),
        };
        waves.iter().map(Wave::row).collect()
    }

    /// Which share of what comes down has already let go then; it mends on the way back.
    pub fn wear(&self, seconds: f64) -> f64 {
        let Plan::Apart(own) = &self.plan else { return 0.0 };
        let (now, home) = own.times.moment(seconds);
        let free = own.flight.ways.iter().filter_map(|own| own.core().lets_go);
        let (gone, all) =
            free.fold((0, 0), |(gone, all), at| (gone + usize::from(at <= now), all + 1));
        (1.0 - home) * f64::from(gone as u32) / f64::from(all.max(1))
    }

    /// The pieces whose panes have burst by then: glass goes first, when the cracks begin, and at
    /// the latest when the piece falls. None while the building is on its way home.
    pub fn shatters(&self, seconds: f64) -> Vec<usize> {
        let (Plan::Apart(own), Some(now)) = (&self.plan, self.played(seconds)) else {
            return Vec::new();
        };
        if self.gone_home(seconds) > 0.0 {
            return Vec::new();
        }
        let bursts = |piece: &usize| {
            let falls = || own.flight.ways[own.flight.pieces[*piece].way?].core().lets_go;
            own.cracks(*piece).map(|[begins, _]| begins).or_else(falls).is_some_and(|at| at <= now)
        };
        (0..own.flight.pieces.len()).filter(bursts).collect()
    }

    /// `Apart::burnt`.
    pub fn burnt(&self, before: f64, now: f64) -> Vec<(Way, f64)> {
        if let Plan::Apart(own) = &self.plan { own.burnt(before, now) } else { Vec::new() }
    }

    /// What banners feel of its blows then (`Air::flaps`).
    pub fn flaps(&self, seconds: f64) -> Vec<[f64; 4]> {
        self.played(seconds).map(|own| self.blown().flaps(own)).unwrap_or_default()
    }

    /// The waves that plants feel then: those of its blows, and the ground that shakes.
    pub fn sways(&self, seconds: f64) -> Vec<[f64; 4]> {
        let waves = self.played(seconds).map(|own| self.blown().shaken(own)).unwrap_or_default();
        waves.iter().map(Wave::row).collect()
    }

    fn blown(&self) -> &Air {
        match &self.plan {
            Plan::Together(own) => &own.air,
            Plan::Apart(own) => &own.air,
        }
    }

    /// Its second before it is slowed down, which its blows are told in; None: it runs back, and all is still.
    pub fn played(&self, seconds: f64) -> Option<f64> {
        match &self.plan {
            Plan::Together(own) => Some(own.clock.played(seconds)),
            Plan::Apart(own) if seconds > own.times.returns => None,
            Plan::Apart(own) => Some(own.times.clock.played(seconds)),
        }
    }

    /// What of it is heard from the second *now* on until a little later, each with the seconds
    /// until then.
    pub fn sounds(&mut self, now: f64) -> Vec<(Moment, f64)> {
        let mut own = std::mem::take(&mut self.moments);
        let gone = self.gone(now);
        let mut come = own.come(|more| self.played(gone + more));
        self.moments = own;
        // Time runs back there, so that it is no moment of the show itself.
        let left = self.seconds() - gone;
        if matches!(self.plan, Plan::Apart(_)) && left < AHEAD && !self.stands_again {
            self.stands_again = true;
            let place = site_of(&self.plan).scene.whole.middle();
            let own = Moment::new(1, gone + left, By::House, stands_again(&self.plan), place);
            come.push((own, left.max(0.0)));
        }
        come
    }

    /// The time in which its sounds run, None is as always.
    pub fn slowed(&self) -> Option<&Gone> {
        self.slowed.as_ref()
    }

    /// How much of the work in the building is heard then, 0 to 1: nothing works that is in pieces. Ours.
    pub fn works(&self, seconds: f64) -> f64 {
        match &self.plan {
            Plan::Together(own) => smooth((seconds - own.calm) / RESTS),
            Plan::Apart(own) => {
                let (played, home) = own.times.moment(seconds);
                let breaks = smooth((played - self.breaks_at) / BREAKS);
                (1.0 - breaks).max(smooth((home - NEARLY_HOME) / (1.0 - NEARLY_HOME)))
            }
        }
    }

    /// Where what is shot, dropped or thrown is at the second *now*, each with its number among what is heard.
    pub fn in_the_air(&self, now: f64) -> Vec<(usize, Way)> {
        let Plan::Apart(own) = &self.plan else { return Vec::new() };
        let played = own.times.moment(self.nears(now)).0;
        let share = |begins: f64, hits: f64| {
            let share = (played - begins) / (hits - begins);
            (0.0..1.0).contains(&share).then_some(share)
        };
        let shells = own.barrage().into_iter().flat_map(|barrage| {
            let place =
                |own: &barrage::Shell| Some(barrage.along(own, share(own.fires, own.hits)?));
            barrage.shells.iter().map(place).enumerate().collect::<Vec<_>>()
        });
        let bombs = own.raid().into_iter().flat_map(|own| &own.bombs);
        let bombs = bombs.map(|own| Some(own.along(share(own.drops, own.hits)?))).enumerate();
        let rocks = own.eruption().into_iter().flat_map(|own| &own.rocks);
        let rocks = rocks.map(|own| Some(own.along(share(own.flies, own.hits)?))).enumerate();
        let first = own.volley().and_then(|own| {
            let ((begins, from), (hits, to)) = (own.first_comes()?, own.first_hit()?);
            let share = share(begins, hits)?;
            Some((
                0,
                Some(std::array::from_fn(|axis| from[axis] + (to[axis] - from[axis]) * share)),
            ))
        });
        let all = shells.chain(bombs).chain(rocks).chain(first);
        all.filter_map(|own| Some((own.0, own.1?))).collect()
    }

    /// What the track of the gun's own sequence lets one hear while it fires. *tells*: see `Artillery::tells`.
    pub fn guns_tell(&mut self, tells: &[(f64, i64)]) {
        let Plan::Apart(own) = &self.plan else { return };
        let shells = own.barrage().into_iter().flat_map(|own| own.shells.iter().enumerate());
        let all = shells.flat_map(|(number, own)| {
            tells.iter().map(move |(after, sound)| {
                let (at, from) = (own.fires + after, By::Track(*sound));
                Moment::new(number, at, from, What::Plays, own.muzzle)
            })
        });
        // Of a shot that comes from out of the picture only what it leaves with.
        let last = tells.iter().max_by(|one, two| one.0.total_cmp(&two.0));
        let first = own.volley().and_then(|own| own.first_comes()).zip(last);
        let first = first.map(|((at, place), (_, sound))| {
            Moment::new(0, at, By::Track(*sound), What::Plays, place)
        });
        self.moments.adds(all.chain(first).collect());
    }

    /// The sounds of it, each once.
    pub fn needs(&self) -> Vec<(By, What)> {
        let mut own = self.moments.needs();
        // What falls is known only once the card has worked it out.
        let more =
            [What::Built, What::Repaired, What::Lands, What::Knocks].map(|own| (By::House, own));
        let more = more.into_iter().filter(|_| matches!(self.plan, Plan::Apart(_)));
        let more: Vec<_> = more.filter(|more| !own.contains(more)).collect();
        own.extend(more);
        own
    }

    /// How fast time runs then, and the wind that its blows make at a place (x, z).
    pub fn air(&self, seconds: f64) -> (f64, impl Fn([f64; 2]) -> [f64; 2] + '_) {
        let (air, clock, waves) = match &self.plan {
            Plan::Together(own) => (&own.air, &own.clock, own.waves(seconds)),
            Plan::Apart(own) => (&own.air, &own.times.clock, own.waves(seconds)),
        };
        (clock.runs(seconds), move |place| air.push(&waves, place))
    }

    /// The *triangles* where they hang in the middle of the slowest moment of a show that takes the
    /// model apart, with what broke and fell onto others: what the film camera needs for its way
    /// between them. *piece_of*: the piece of each. None: the show takes nothing apart. What is
    /// seen now has to be asked for again after that (`at`).
    pub fn hangs(&mut self, triangles: &[[Way; 3]], piece_of: &[u32]) -> Option<Vec<[Way; 3]>> {
        let Plan::Apart(own) = &self.plan else {
            return None;
        };
        let (mut poses, seconds) = (Vec::new(), own.times.clock.stands());
        own.at(seconds, &mut poses);
        self.ruins.at_apart(own, seconds, &mut poses);
        let floor = own.cut_at(seconds);
        let moved = Moved { poses: &poses, thrown: &[], ruins: Some(&self.ruins), floor };
        let hang = |(&corners, &piece): (&[Way; 3], &u32)| {
            let now = Stand::on(corners[0], piece as usize, None).now(&moved);
            let goes = |own: Way| plus(now.place, turned(minus(own, corners[0]), now.turn));
            (now.share > 0.0).then(|| corners.map(goes))
        };
        Some(triangles.iter().zip(piece_of).filter_map(hang).collect())
    }

    /// Write down where the pieces are after so many *seconds*; the height under which what has
    /// moved is not drawn. *standers*: the people it can throw over.
    pub fn at(&mut self, seconds: f64, standers: &[Stander], poses: &mut Vec<Pose>) -> Option<f64> {
        match &self.plan {
            Plan::Together(own) => {
                own.at(seconds, poses);
                self.ruins.at_together(own, seconds, poses);
                if let Some(then) = own.plays(seconds) {
                    let calm = own.clock.played(own.calm);
                    pushed::push(
                        &own.rise,
                        standers,
                        &mut self.floors,
                        [then, 0.0, calm],
                        poses,
                        &mut self.thrown,
                    );
                }
                own.cut_at(seconds)
            }
            Plan::Apart(own) => {
                own.at(seconds, poses);
                self.ruins.at_apart(own, seconds, poses);
                self.ruins.topple(own, seconds, standers, poses);
                if let Some((then, gone)) = own.times.at(seconds).filter(|_| seconds > 0.0) {
                    let calm = own.times.clock.played(own.times.returns);
                    pushed::push(
                        &own.flight,
                        standers,
                        &mut self.floors,
                        [then, gone, calm],
                        poses,
                        &mut self.thrown,
                    );
                }
                own.cut_at(seconds)
            }
        }
    }
}

impl Plays for Show {
    fn told(&self, seconds: f64) -> f64 {
        match &self.plan {
            Plan::Together(own) => own.told(seconds),
            Plan::Apart(own) => own.told(seconds),
        }
    }
    fn calm(&self) -> f64 {
        match &self.plan {
            Plan::Together(own) => own.calm,
            Plan::Apart(own) => own.calm,
        }
    }
    /// The camera goes with the first shell or bomb.
    fn ride(&self, seconds: f64, last: View) -> View {
        if let (Plan::Apart(own), Some(under)) = (&self.plan, &self.under) {
            let clock = &own.times.clock;
            let since = seconds - clock.shown(under.hits());
            return under.at(clock.played(seconds), since, last);
        }
        let (Plan::Apart(own), Some(guns)) = (&self.plan, &self.guns) else { return last };
        guns.ride.at(own.times.clock.played(seconds), last, own.times.last())
    }
}

#[cfg(test)]
#[path = "show_numbers.rs"]
mod numbers;
