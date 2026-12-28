//! The guns of a show on the card, the shells in the air, and their fire and smoke: the twin of
//! app/gun_crew.py and app/gun_smoke.py. The rings of a shot: `anno_render::rings`.
use crate::dice::Dice;
use anno_files::daylight::Hour;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use anno_effects::apart::Weapons;
use anno_effects::barrage::Cannon;
use anno_effects::shape::Way;
use anno_effects::volley::Shot;
use anno_render::earth::{Earth, Stand};
use anno_render::fetched::Rounds;
use anno_render::figure_shadow::FigureShadow;
use anno_render::gl::Gl;
use anno_render::matrix::{Matrix, times};
use anno_render::particles::{Particles, Stands};
use anno_render::renderer::{Frame, Renderer};
use anno_render::scene::{Block, Settings};
use anno_render::sun_shadow::SunShadow;
use anno_render::textures::Textures;
use anno_sound::happens::Whose;

use crate::airship::Airship;
use crate::artillery::{Artillery, Shell};
use crate::bringing::Bringing;
use crate::cloth::{Cloths, Laid};
use crate::figure::{Before, EACH, Figure, GONE, MORE};
use crate::flung::Flights;
use crate::noises::By;
use crate::shipped::{Shipped, placed};
use crate::volcano::{self, Volcano};

const SIDE: f64 = -1.0; // the view sees both games from the other side (`model::is_mirrored`)
const COMES: f64 = 0.6; // seconds until they are there,
const GOES: f64 = 4.0; // and they are gone after one part in so many of the way home
const TUMBLES: f64 = 9.0; // halves of its thickness that a round shell flies for each radian,
const SPINS: f64 = 26.0; // and one with a tip
const REACHES: f64 = 0.9; // of the gun's size: how far its fire and smoke reach
const LUMPS: f64 = 0.6; // times half the thickness of a stone: so large are the lumps of its hit at the most,
const TRAILS: f64 = 5.0; // times half the thickness of a shot: the same for what burns

const AROUND: f64 = 0.62; // of the gun's size: `earth::REACH` times that is covered with earth
const TILE: f64 = 0.8; // of the gun's size: how large the picture of the earth is laid

/// What the show says of its guns in one picture.
pub struct Row<'a> {
    /// Where all stand that there can be, and the level unit way (x, z) in which they fire.
    pub places: &'a [Way],
    pub away: [f64; 2],
    /// The second of each shot, that of the show now, and the share of the way home that is over.
    pub fires: &'a [f64],
    pub hits: &'a [Hit],
    pub played: f64,
    pub gone_home: f64,
}

/// Where and when a shell ends, and half of how thick it is.
#[derive(Clone, Copy)]
pub struct Hit {
    pub at: f64,
    pub place: Way,
    /// How high the ground lies under it.
    pub ground: f64,
    pub thick: f64,
}

/// A shot that a gun fired.
struct Fired {
    muzzle: Way,
    way: Way,
    at: f64,
}

pub struct Guns {
    pub cannon: Cannon,
    renderer: Renderer,
    own: Artillery,
    /// All stand in one direction, so one simulation is right for each of them.
    cloths: Option<Cloths>,
    /// The numbers of their effects for `particles::Stands`.
    blows: Vec<usize>,
    burns: Vec<usize>,
    /// The second at which they were first drawn.
    came: Option<f64>,
    /// The second from which on the building runs back: the show's own clock stands then.
    back: Option<f64>,
    fired: Vec<Fired>,
    /// Those that have hit, and the second of the show.
    hit: Vec<Hit>,
    played: f64,
    /// The earth under them and its picture, how much of it is seen and where they stand.
    earth: Option<(Earth, u32)>,
    shadow: FigureShadow,
    shown: f64,
    places: Vec<Way>,
    /// The bones of each thing that is drawn now.
    drawn: Vec<Vec<[f32; 16]>>,
    pub smoke: Vec<Stands>,
}

/// The figures one behind the other as one model: numbers, corners, blocks and pictures.
#[derive(Default)]
pub struct Joined {
    pub numbers: Vec<f32>,
    /// `figure::MORE` of each corner; empty: none hangs on more than four bones.
    pub more: Vec<f32>,
    pub first_like: Vec<u32>,
    pub blocks: Vec<Block>,
}

impl Joined {
    /// *looks*, *bones*: how many those before it have.
    pub fn add(&mut self, own: &Figure, looks: usize, bones: usize) {
        let (corners, begins) = (self.numbers.len() / crate::figure::EACH, self.first_like.len());
        self.numbers.extend_from_slice(&own.numbers);
        let added = self.numbers[corners * crate::figure::EACH..].chunks_exact_mut(16);
        added.for_each(|own| own[8..12].iter_mut().for_each(|joint| *joint += bones as f32));
        if !own.more.is_empty() || !self.more.is_empty() {
            self.more.resize(corners * MORE, 0.0);
            self.more.extend_from_slice(&own.more);
            self.more.resize(self.numbers.len() / crate::figure::EACH * MORE, 0.0);
            // Sets of four joints and their shares.
            for set in self.more[corners * MORE..].chunks_exact_mut(8) {
                set[..4].iter_mut().for_each(|joint| *joint += bones as f32);
            }
        }
        self.first_like.extend(own.first_like.iter().map(|at| at + corners as u32));
        self.blocks.extend(own.blocks.iter().cloned().map(|mut own| {
            own.material += looks;
            let first = begins as u32;
            own.corners = own.corners.start + first..own.corners.end + first;
            own
        }));
    }
}

/// *Figures* as one model on the card, in the thread of a Card; *what* they are, for the log.
pub fn renderer_of(figures: &[&Figure], what: &str) -> Result<Renderer, String> {
    let mut own = Bringing::new(figures)?;
    while own.goes_on(figures, what)? {}
    own.ends()
}

/// The matrices of all bones of such a model: the figure with that *number* stands at *stands*
/// and is *shown* so much, the others are not there.
pub fn posed(
    figures: &[&Figure],
    number: usize,
    seconds: f64,
    stands: &Matrix,
    shown: f64,
) -> Vec<[f32; 16]> {
    posed_after(figures, number, (seconds, None), stands, shown)
}

/// The same while it goes over from what it did *before*.
fn posed_after(
    figures: &[&Figure],
    number: usize,
    (seconds, before): (f64, Option<&Before>),
    stands: &Matrix,
    shown: f64,
) -> Vec<[f32; 16]> {
    let mut found = Vec::new();
    for (at, figure) in figures.iter().enumerate() {
        let mut bones = Vec::new();
        if at == number {
            figure.pose_after(before, seconds, &mut bones);
            let whole = figure.stands(stands);
            bones.iter_mut().filter(|own| **own != GONE).for_each(|own| {
                *own = times(&whole, own);
                own[3] = 1.0 - shown;
            });
        } else {
            bones.resize(figure.bones, GONE);
        }
        found.extend(bones.iter().map(|own| own.map(|part| part as f32)));
    }
    found
}

impl Guns {
    /// In the thread of a Card, whose *renderer* has their `figures`. Its effects go *to* the others.
    fn new(
        mut own: Artillery,
        renderer: Renderer,
        (to, flights): (Option<&mut Particles>, &mut Flights),
    ) -> Result<Self, String> {
        // The same corners as on the card: those of the second hang on the bones behind the first's.
        let mut both = Joined::default();
        both.add(&own.waits, 0, 0);
        both.add(&own.fires, 0, own.waits.bones);
        let laid = Laid { each: EACH, numbers: &both.numbers, again: &[] };
        let cloths = own.woven.take().and_then(|own| Cloths::new(own, &laid, SIDE));
        let (mut blows, mut burns) = (Vec::new(), Vec::new());
        if let Some(to) = to {
            let mut add = |all: &[Shipped]| {
                all.iter().map(|own| own.add(renderer.gl(), to)).collect::<Result<Vec<_>, _>>()
            };
            (blows, burns) = (add(&own.blows)?, add(&own.burns)?);
            own.hits.iter_mut().for_each(|own| own.add(renderer.gl(), (&mut *to, &mut *flights)));
        }
        let mut textures = Textures::new(renderer.gl(), None);
        let picture = own.earth.as_ref().and_then(|own| textures.shipped(renderer.gl(), own));
        let earth = picture.map(|own| Ok((Earth::new(renderer.gl())?, own)));
        let earth = earth.transpose().map_err(|why: String| format!("the earth: {why}"))?;
        let shadow = FigureShadow::new(renderer.gl())?;
        Ok(Self {
            cannon: own.cannon,
            renderer,
            own,
            cloths,
            blows,
            burns,
            came: None,
            back: None,
            fired: Vec::new(),
            hit: Vec::new(),
            played: 0.0,
            earth,
            shadow,
            shown: 0.0,
            places: Vec::new(),
            drawn: Vec::new(),
            smoke: Vec::new(),
        })
    }

    /// They are not wanted any more.
    pub fn leave(&mut self) {
        (self.came, self.back) = (None, None);
        self.shown = 0.0;
        self.fired.clear();
        self.hit.clear();
        self.drawn.clear();
        self.smoke.clear();
    }

    /// The matrices of all bones for one thing: the figure with that *number* of the three stands
    /// at *stands* and is *shown* so much, the others are not there.
    fn posed(
        &self,
        number: usize,
        plays: (f64, Option<&Before>),
        stands: &Matrix,
        shown: f64,
    ) -> Vec<[f32; 16]> {
        let figures = [&self.own.waits, &self.own.fires, &self.own.shell.figure];
        posed_after(&figures, number, plays, stands, shown)
    }

    /// All that is seen of them at the second *now*: the guns in their *row*, None for a show
    /// without them, and the shells that are *flying*.
    pub fn step(&mut self, row: Option<&Row>, flying: &[Shot], now: f64) {
        self.drawn.clear();
        self.smoke.clear();
        self.shown = 0.0;
        self.hit.clear();
        if let Some(row) = row {
            self.hit
                .extend(row.hits.iter().filter(|own| own.at <= row.played && row.gone_home <= 0.0));
            self.played = row.played;
            self.stand(row, now);
            self.blow(row);
        }
        for shot in flying {
            self.drawn.push(self.posed(2, (0.0, None), &self.own.shell.at(shot), 1.0));
            let room = TRAILS * shot.thick;
            let all = effects(&self.own.burns, &self.burns, shot.place, room, shot.way, now);
            self.smoke.extend(all);
        }
    }

    /// What is seen of the places that they have hit. The size of it is that of the game beside
    /// the shell, which is larger here. Those of Anno 1800 go off on the ground and as large as in
    /// the game; *wet*: that is water.
    pub fn bursts(
        &mut self,
        hour: &Hour,
        wind: Option<([f64; 2], f64, f64)>,
        wet: bool,
    ) -> Vec<Stands> {
        let mut found = Vec::new();
        for number in 0..self.hit.len() {
            let Some((which, matrix)) = self.burst(number, wet) else { continue };
            let gone = self.played - self.hit[number].at;
            found.extend(self.own.hits[which].struck((hour, wind), &matrix, gone));
        }
        found
    }

    /// Which of `Artillery::hits` is seen at the hit with that *number*, and its matrix.
    fn burst(&self, number: usize, wet: bool) -> Option<(usize, Matrix)> {
        let hit = &self.hit[number];
        let dice = Dice::of(&format!("hit {number}"));
        let drawn = dice.roll() as usize;
        let turn = f64::from(dice.roll() % 360).to_radians();
        let [x, _, z] = hit.place;
        let (which, matrix) = if self.own.is_117 {
            (drawn, placed(hit.place, hit.thick / self.own.shell.thick, turn, 1.0))
        } else {
            (usize::from(wet), placed([x, hit.ground, z], 1.0, turn, 1.0))
        };
        Some((which.checked_rem(self.own.hits.len())?, matrix))
    }

    /// The pieces that fly from the places that they have hit, for the next picture of the
    /// *flights*.
    pub fn throws(&self, flights: &mut Flights, wet: bool) {
        for (number, hit) in self.hit.iter().enumerate() {
            let Some((which, matrix)) = self.burst(number, wet) else { continue };
            let gone = self.played - hit.at;
            let bounds = (hit.ground, LUMPS * hit.thick);
            self.own.hits[which].throws_struck(flights, &matrix, gone, bounds);
        }
    }

    /// Their cloth goes on to the second *now* in that *wind*, x and z of the game.
    pub fn swings(&mut self, row: Option<&Row>, now: f64, wind: [f64; 2]) {
        let (Some(cloths), Some(row)) = (&mut self.cloths, row) else { return };
        let wind = in_front(&self.cannon, row.away, wind);
        cloths.step(&mut self.renderer, now, wind, None);
    }

    fn stand(&mut self, row: &Row, now: f64) {
        let came = *self.came.get_or_insert(now);
        let shown = ((now - came) / COMES).min(1.0) * (1.0 - GOES * row.gone_home).max(0.0);
        if shown <= 0.0 {
            return;
        }
        self.shown = shown;
        self.places.clear();
        self.places.extend_from_slice(row.places);
        self.back = if row.gone_home > 0.0 { self.back.or(Some(now)) } else { None };
        // Their crews go on while the building runs back.
        let played = row.played + self.back.map_or(0.0, |own| now - own);
        for (number, &place) in row.places.iter().enumerate() {
            let since = row.fires.get(number).map(|at| played - at + self.own.leaves);
            let waited = now - came + self.own.starts(number);
            let does = self.own.does(since.unwrap_or(-1.0), waited);
            let stands = turned(&self.cannon, place, row.away);
            let plays = (does.seconds, does.before.as_ref());
            self.drawn.push(self.posed(does.figure, plays, &stands, shown));
        }
    }

    /// The fire and the smoke of what has been fired, on the clock of the show.
    fn blow(&mut self, row: &Row) {
        for (&at, &place) in row.fires.iter().zip(row.places).skip(self.fired.len()) {
            if at > row.played {
                break;
            }
            let way = {
                let far = self.cannon.muzzle_at([0.0; 3], row.away);
                let mut on = self.cannon;
                on.muzzle = std::array::from_fn(|axis| on.muzzle[axis] + on.way[axis]);
                let on = on.muzzle_at([0.0; 3], row.away);
                std::array::from_fn(|axis| on[axis] - far[axis])
            };
            self.fired.push(Fired { muzzle: self.cannon.muzzle_at(place, row.away), way, at });
        }
        if row.gone_home > 0.0 {
            return;
        }
        let room = REACHES * self.cannon.size();
        for own in &self.fired {
            let since = row.played - own.at;
            let all = effects(&self.own.blows, &self.blows, own.muzzle, room, own.way, since);
            self.smoke.extend(all);
        }
    }

    /// Draw them, with what *settings* says of camera and light.
    /// *sun*: the shadow of the building.
    pub fn draw(
        &mut self,
        (settings, sun): (&Settings, Option<&SunShadow>),
        view: &Matrix,
    ) -> Result<(), String> {
        self.renderer.under(sun);
        let frame = Frame { settings, scrolled: 0.0 };
        if let (Some((earth, picture)), true) = (&mut self.earth, self.shown > 0.0) {
            let size = self.cannon.size();
            let (tall, tile, shown) = (AROUND * size, TILE * size, self.shown);
            let on = Stand { places: &self.places, tall, tile, shown };
            earth.draw(self.renderer.gl(), (settings, sun), *picture, &on);
            // They come first, before what flies.
            let guns = &self.drawn[..self.places.len().min(self.drawn.len())];
            self.shadow.draw(&mut self.renderer, guns, settings, &Stand { tall: size, ..on })?;
        }
        for bones in &self.drawn {
            self.renderer.pose(bones);
            self.renderer.draw_solid(&frame)?;
            // The pictures on the ground come first (`Turn`), then the plates of the gun itself; these are sorted as if
            // it stood in the middle of all and were not turned.
            self.renderer.draw_blended(
                &frame,
                view,
                |own| own.middle,
                |_: &Gl| Settings::new(),
                None,
            )?;
        }
        Ok(())
    }
}

/// The matrix of a gun at *place* that fires in the level unit way *away* (x, z).
fn turned(gun: &Cannon, place: Way, away: [f64; 2]) -> Matrix {
    let flat = gun.way[0].hypot(gun.way[2]);
    let flat = if flat == 0.0 { 1.0 } else { flat };
    let (x, z) = (gun.way[0] / flat, gun.way[2] / flat);
    let (turn, spin) = (x * away[0] + z * away[1], z * away[0] - x * away[1]);
    let [a, b, c] = place;
    [
        turn, 0.0, -spin, 0.0, //
        0.0, 1.0, 0.0, 0.0, //
        spin, 0.0, turn, 0.0, //
        a, b, c, 1.0,
    ]
}

/// A *wind* of the game as a gun that fires *away* feels it: in the space of its own file.
fn in_front(gun: &Cannon, away: [f64; 2], [x, z]: [f64; 2]) -> [f64; 2] {
    let own = turned(gun, [0.0; 3], away);
    let x = SIDE * x;
    [SIDE * (own[0] * x + own[2] * z), own[8] * x + own[10] * z]
}

/// *All* of a file at *place*, so that together they reach as far as *room*.
fn effects(
    all: &[Shipped],
    numbers: &[usize],
    place: Way,
    room: f64,
    way: Way,
    since: f64,
) -> Vec<Stands> {
    let far = |own: &Shipped| own.effect.extents.into_iter().fold(0.0, f64::max) * own.scale;
    let reach = all.iter().map(far).fold(1e-6, f64::max);
    let turn = way[0].atan2(way[2]);
    let one = |(own, &effect): (&Shipped, &usize)| Stands {
        effect,
        matrix: placed(place, room / reach * own.scale, turn, 1.0),
        tint: own.look.tint,
        seconds: own.time(since),
        soft: own.look.is_soft,
        afar: own.look.afar,
        how: Default::default(),
    };
    all.iter().zip(numbers).map(one).collect()
}

impl Shell {
    /// The matrix that puts it where *shot* is, its tip ahead. A round one tumbles as it flies,
    /// the other one spins about its way.
    fn at(&self, shot: &Shot) -> Matrix {
        let size = shot.thick / self.thick;
        let each = if self.is_round { TUMBLES } else { SPINS };
        let (s, c) = (shot.flown / each / shot.thick.max(1e-9)).sin_cos();
        let ahead = shot.way;
        let flat = ahead[0].hypot(ahead[2]);
        let flat = if flat == 0.0 { 1.0 } else { flat };
        let side = [ahead[2] / flat, 0.0, -ahead[0] / flat];
        let up = [ahead[1] * side[2], ahead[2] * side[0] - ahead[0] * side[2], -ahead[1] * side[0]];
        let turn = |a: Way, b: Way| -> [Way; 2] {
            let mix =
                |a: Way, b: Way, s: f64| std::array::from_fn(|axis| a[axis] * c + b[axis] * s);
            [mix(a, b, s), mix(b, a, -s)]
        };
        let (ahead, side, up) = if self.is_round {
            let [ahead, up] = turn(ahead, up); // over its side
            (ahead, side, up)
        } else {
            let [side, up] = turn(side, up);
            (ahead, side, up)
        };
        let x = ahead.map(|own| self.tip * size * own);
        let y = up.map(|own| size * own);
        let z = side.map(|own| -self.tip * size * own);
        let place: Way = std::array::from_fn(|axis| {
            // Its tip is where the shot is, and it is behind that.
            let middle = shot.place[axis] - 0.5 * self.long * size * shot.way[axis];
            middle - x[axis] * self.middle[0] - y[axis] * self.middle[1] - z[axis] * self.middle[2]
        });
        let mut found = [0.0; 16];
        for (column, own) in [x, y, z, place].into_iter().enumerate() {
            found[4 * column..4 * column + 3].copy_from_slice(&own);
        }
        found[15] = 1.0;
        found
    }
}

/// What the card draws of the guns.
fn figures(own: &Artillery) -> [&Figure; 3] {
    [&own.waits, &own.fires, &own.shell.figure]
}

/// Guns that are read and go to the card, one thing in a round.
struct Making {
    own: Artillery,
    comes: Bringing,
}

/// The guns as they come: they are read beside the drawing, which takes a while, and the picture
/// does not stand still either while the card gets them.
pub struct Battery {
    coming: Option<Receiver<Result<Artillery, String>>>,
    making: Option<Making>,
    rounds: Rounds,
    guns: Option<Guns>,
    /// On the card from its first show on.
    airship: Option<Airship>,
    /// That of the game in this folder.
    volcano: volcano::Coming,
    folder: Option<PathBuf>,
}

impl Battery {
    /// Of the game in *folder*, None: there are none.
    /// *struck*: see `Model::struck`.
    pub fn of(folder: Option<PathBuf>, struck: HashMap<i64, Vec<String>>) -> Self {
        let coming = folder.clone().map(|folder| {
            let (tell, told) = mpsc::channel();
            // When nobody waits for them any more they are not needed.
            thread::spawn(move || tell.send(Artillery::read(&folder, &struck)));
            told
        });
        let volcano = volcano::Coming::default();
        let rounds = Rounds::default();
        Self { coming, making: None, rounds, guns: None, airship: None, volcano, folder }
    }

    /// They, if they are there; *waits*: until they are.
    pub fn guns(
        &mut self,
        (to, flights): (&mut Option<Particles>, &mut Flights),
        waits: bool,
    ) -> Option<&mut Guns> {
        let failed = || Err("reading them failed".into());
        let came = self.coming.as_ref().and_then(|coming| match waits {
            true => Some(coming.recv().unwrap_or_else(|_| failed())),
            false => match coming.try_recv() {
                Ok(own) => Some(own),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => Some(failed()),
            },
        });
        if let Some(came) = came {
            self.coming = None;
            let making = came.and_then(|own| {
                let comes = Bringing::new(&figures(&own))?;
                Ok(Making { own, comes })
            });
            self.making = making.map_err(|why| Self::fails(&why)).ok();
        }
        while self.goes_on((&mut *to, &mut *flights), waits) && waits {}
        self.guns.as_mut()
    }

    fn fails(why: &str) {
        crate::window::say(&format!("no guns: {why}"));
    }

    /// The next thing of them, once the card has ended with the last one; false: there is none.
    fn goes_on(
        &mut self,
        (to, flights): (&mut Option<Particles>, &mut Flights),
        waits: bool,
    ) -> bool {
        let Some(Making { own, comes }) = &mut self.making else { return false };
        let is_built = !comes.is_begun() || comes.is_built();
        if !waits && !(is_built && self.rounds.is_over(comes.renderer.gl())) {
            return true;
        }
        match comes.goes_on(&figures(own), "a gun") {
            Ok(true) => {
                self.rounds.begins(comes.renderer.gl());
                return true;
            }
            Ok(false) => {
                let made = self.making.take().map(|Making { own, comes }| {
                    Guns::new(own, comes.ends()?, (to.as_mut(), flights))
                });
                self.guns = made.and_then(|own| own.map_err(|why| Self::fails(&why)).ok());
            }
            Err(why) => {
                self.making = None;
                Self::fails(&why);
            }
        }
        false
    }

    /// The asset of the game behind what is heard; None: the building itself.
    pub fn whose(&self, from: By) -> Option<Whose> {
        let own = self.guns.as_ref().map(|own| &own.own);
        // A number that is not there has no sound.
        let asset = |guid: Option<i64>| Whose::Asset(guid.unwrap_or_default());
        match from {
            By::Shell => Some(asset(own.map(|own| own.projectile))),
            By::Rock => Some(asset(own.and_then(|own| own.rock))),
            By::Bomb => Some(Whose::File(crate::airship::BOMB.into())),
            By::House => None,
        }
    }

    /// Whether they are still read or go to the card: a show with shots waits for them.
    pub fn is_coming(&mut self, to: (&mut Option<Particles>, &mut Flights)) -> bool {
        self.guns(to, false);
        self.coming.is_some() || self.making.is_some()
    }

    pub fn now(&mut self) -> Option<&mut Guns> {
        self.guns.as_mut()
    }

    /// The game's own weapons, as far as they are there; *waits*: until they are.
    pub fn weapons(&mut self, to: (&mut Option<Particles>, &mut Flights), waits: bool) -> Weapons {
        self.guns(to, waits);
        let Some(guns) = &self.guns else { return Weapons::default() };
        let (cannon, files) = (Some(guns.cannon), guns.own.airship.as_ref().map(|own| own.own));
        let airship = files.or(self.airship.as_ref().map(Airship::own));
        Weapons { cannon, airship, volcano: guns.own.volcano }
    }

    /// The airship, brought to the card when it is wanted for the first time.
    pub fn flies(&mut self, to: &mut Option<Particles>) {
        let files = self.guns.as_mut().and_then(|own| own.own.airship.take());
        if let Some(files) = files {
            let made = Airship::new(files, to.as_mut());
            self.airship =
                made.map_err(|why| crate::window::say(&format!("no airship: {why}"))).ok();
        }
    }

    pub fn airship(&mut self) -> Option<&mut Airship> {
        self.airship.as_mut()
    }

    /// Tell the sounds where the ship flies: how loud it is there and from which side it comes is
    /// the game's rule for this sound.
    pub fn hums(&self, now: &crate::airship::Now) {
        if self.airship.is_none() {
            return;
        }
        crate::heard::is_beside(crate::heard::Beside {
            whose: Whose::File(crate::airship::SHIP.into()),
            place: now.place,
            loud: now.shown(),
            when: std::time::Instant::now(),
        });
    }

    /// The volcano is wanted: it is read beside the drawing, which takes a while.
    pub fn erupts(&mut self) {
        self.volcano.wanted(self.folder.as_ref());
    }

    /// Bring it to the card once it is read; *waits*: until it is.
    pub fn brings(&mut self, to: (&mut Option<Particles>, &mut Flights), waits: bool) {
        self.volcano.comes(to, waits);
    }

    /// Whether the volcano is still being read.
    pub fn is_late(&self) -> bool {
        self.volcano.is_late()
    }

    pub fn volcano(&mut self) -> Option<&mut Volcano> {
        self.volcano.now()
    }

    /// The *projection* of a camera at *eye* that sees as far as they are.
    pub fn sees_far(&self, projection: Matrix, eye: Way) -> Matrix {
        let far = self.volcano.is_there().and_then(|own| own.reaches(eye));
        far.map_or(projection, |far| volcano::sees_far(projection, far))
    }

    /// What of them throws a shadow in this picture, and whether that is another than before.
    pub fn casts(&mut self) -> impl Iterator<Item = (&mut Renderer, bool)> {
        let ship = self.airship.as_mut().and_then(Airship::casts);
        ship.into_iter().chain(self.volcano.now().and_then(Volcano::casts))
    }

    pub fn leave(&mut self) {
        self.guns.iter_mut().for_each(Guns::leave);
        self.airship.iter_mut().for_each(Airship::leave);
        self.volcano.now().into_iter().for_each(Volcano::leave);
    }
}

#[cfg(test)]
mod tests {
    use anno_effects::shape::Block;

    use super::*;

    #[test]
    fn nobody_waits_for_a_reader_that_is_gone() {
        let (tell, told) = mpsc::channel();
        let mut own = Battery { coming: Some(told), ..Battery::of(None, HashMap::new()) };
        assert!(own.is_coming((&mut None, &mut Flights::default())));
        drop(tell);
        assert!(!own.is_coming((&mut None, &mut Flights::default())));
    }

    #[test]
    fn further_bones_keep_their_own_numbers() {
        let mut plain = Figure::default();
        plain.numbers = vec![0.0; 2 * EACH];
        let mut odd = Figure::default();
        (odd.numbers, odd.more) = (vec![0.0; EACH], vec![0.0; MORE]);
        odd.more[..8].copy_from_slice(&[3.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0]);
        let mut all = Joined::default();
        all.add(&plain, 0, 0);
        assert!(all.more.is_empty());
        all.add(&odd, 0, 7);
        all.add(&plain, 0, 9);
        assert_eq!(all.more.len(), 5 * MORE);
        assert_eq!(all.more[2 * MORE..][..5], [10.0, 7.0, 7.0, 7.0, 0.5]);
        assert!(all.more[..2 * MORE].iter().all(|own| *own == 0.0));
    }

    #[test]
    fn a_wind_that_blows_the_way_a_gun_fires_blows_from_behind_it() {
        let block = Block { low: [0.0; 3], high: [1.0; 3] };
        let gun = Cannon { muzzle: [0.0; 3], way: [0.0, 0.6, 0.8], angle: 0.5, block };
        for away in [[1.0, 0.0], [0.0, -1.0], [-0.6, 0.8]] {
            let [x, z] = in_front(&gun, away, [SIDE * away[0], away[1]]);
            assert!(x.abs() < 1e-12 && (z - 1.0).abs() < 1e-12, "{away:?}: {x} {z}");
        }
    }
}
