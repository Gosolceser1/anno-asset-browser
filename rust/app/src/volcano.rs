//! The volcano of Anno 117 that stands behind a building and throws its rocks at it. That it does,
//! how large it is there and where the rocks fly is a look of the viewer
//! (`anno_effects::eruption`); the mountain, its smoke and lava, the rocks that turn, the smoke
//! behind them and how one bursts are the game's.
//!
//! NOT DRAWN: the lights at the crater, and the hills beside the mountain. The game's rumble goes with the shaking
//! of the show (`What::Erupts`).
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use anno_effects::eruption::{self, KINDS, Seen};
use anno_effects::shape::{Way, length, minus};
use anno_files::cfg::{Node, resolved};
use anno_files::daylight::Hour;
use anno_files::emitter::{Emitter, played};
use anno_files::game::Game;
use anno_files::parts::{Parts, Wish, with_mounts};
use anno_files::sequence::{Play, Sequences};
use anno_render::fetched::Rounds;
use anno_render::gl::Gl;
use anno_render::matrix::{Matrix, times};
use anno_render::particles::{Particles, Stands};
use anno_render::renderer::{Frame, Renderer};
use anno_render::scene::Settings;
use anno_render::sun_shadow::SunShadow;
use anno_render::trail::Trail;

use crate::artillery::{around, missing, placed as corners};
use crate::bringing::Bringing;
use crate::explosions::{Blows, Kind};
use crate::figure::{Figure, GONE, Reads};
use crate::flung::Flights;
use crate::guns::posed;
use crate::named::Names;
use crate::shipped::placed;
use crate::smoke::{Around, Smoke};
use crate::window::say;

// Which ones they are is the viewer's choice: the only volcano of the game, the rocks that it
// throws in it, and how these burst there.
const SCENE: &str = "data/dlc01/graphics/roman/environment/volcano/volcano_main_performance_01.cfg";
/// The part of it that is the mountain; the others are green hills beside it.
const MOUNTAIN: &str = "roman_dlc01_volcano_mesh_04_a.cfg";
/// What comes out of the crater before it erupts.
const CALM: &str = "data/dlc01/graphics/library/effects/smoke/smoke_volcano_small_01.cfg";
/// Two small ones, and a large one that turns slowly with two more beside it.
pub const ROCKS: [&str; KINDS] = [
    "data/dlc01/graphics/library/effects/smoke/smoke_volcano_rock_01.cfg",
    "data/dlc01/graphics/library/effects/smoke/smoke_volcano_rock_03.cfg",
    "data/dlc01/graphics/library/effects/smoke/smoke_volcano_rock_04.cfg",
];
const BURSTS: &str = "data/dlc01/graphics/library/effects/impact/impact_ground_big_01.cfg";
/// Their names in the game's tables: the eruption, and a rock in the air.
const ERUPTS: &str = "Work Attack";
const FLIES: &str = "Neutral Idle";
/// What is thrown out of the crater, in the names of the files of effects.
const LAVA: &str = "lava";

const COMES: f64 = 2.0; // seconds until all of it is seen,
const GOES: f64 = 2.5; // and it is gone after one part in so many of the way home
const CALMS: f64 = 1.5; // seconds of the eruption after which one no longer sees the calm smoke
const WIDE: f64 = 14.0; // times half the thickness of a rock: so wide it bursts
const BEHIND: f64 = 1.6; // times as far as the mountain reaches the camera sees: its smoke is there
const LOOKS: usize = 600; // tenths of a second of the eruption in which the first lava is looked for

/// Where the lava comes from, and when it does for the first time: all that the plan of the show
/// needs to know. The rest is read when it is wanted.
pub fn numbers(game: &Game, names: &Names) -> Result<eruption::Volcano, String> {
    let (scene, erupts) = scene(game, names)?;
    let effects = played(SCENE, &scene, erupts, game);
    let lava: Vec<&Emitter> = effects.iter().filter(|own| own.file.contains(LAVA)).collect();
    if lava.is_empty() {
        return Err(missing("the lava of the volcano"));
    }
    let mean = |axis: usize| {
        lava.iter().map(|own| own.place.position[axis]).sum::<f64>() / lava.len() as f64
    };
    let begins = |own: &&Emitter| {
        (0..=LOOKS).map(|at| 0.1 * at as f64).find(|at| own.run.since(*at).is_some())
    };
    let throws = lava.iter().filter_map(begins).reduce(f64::min);
    let throws = throws.ok_or_else(|| missing("when the volcano throws lava"))?;
    // The viewer sees the game from the other side (`model::is_mirrored`).
    Ok(eruption::Volcano { crater: [-mean(0), mean(1), mean(2)], throws })
}

/// The scene with the volcano, and the number of its eruption.
fn scene(game: &Game, names: &Names) -> Result<(Node, i64), String> {
    let root = root(game, SCENE)?;
    let erupts = sequence(names, &root, ERUPTS)?;
    Ok((root, erupts))
}

fn root(game: &Game, cfg: &str) -> Result<Node, String> {
    Ok(Node::read(&String::from_utf8_lossy(&game.bytes(&game.loaded_cfg(cfg))?)))
}

fn sequence(names: &Names, root: &Node, name: &str) -> Result<i64, String> {
    names.first(&Sequences::read(root), name).ok_or_else(|| missing(name))
}

/// One kind of rock.
struct Rock {
    figure: Figure,
    /// Its largest piece: the bone, about what it turns, and half of how thick it is.
    largest: usize,
    middle: Way,
    thick: f64,
    smoke: Option<Smoke>,
}

impl Rock {
    fn read(reads: &mut Reads, cfg: &str, names: &Names) -> Result<Self, String> {
        let game = reads.game;
        let flies = sequence(names, &root(game, cfg)?, FLIES)?;
        let figure = Figure::read(reads, cfg, &[], Some(flies))?;
        let (largest, middle, thick) = largest(&figure).ok_or_else(|| missing(cfg))?;
        let play = Play { sequence: Some(flies), ..Play::default() };
        let wish = Wish { play, variant: 0, ground: 0.0, random: &|| 0 };
        let smoke = Smoke::of(&with_mounts(cfg, &[], &wish, game), game);
        Ok(Self { figure, largest, middle, thick, smoke })
    }
}

/// The largest piece of a rock: its bone, the place about which it turns, and half its thickness.
fn largest(figure: &Figure) -> Option<(usize, Way, f64)> {
    let mut bones = Vec::new();
    figure.pose(0.0, &mut bones);
    let one = |bone: usize| {
        let here = figure.stands_at(&bones[bone]);
        let mut alone = vec![GONE; bones.len()];
        alone[bone] = here;
        // The corners of the others are all in one place then.
        let all: Vec<Way> = figure.corners(&alone).filter(|own| *own != [0.0; 3]).collect();
        if all.is_empty() {
            return None;
        }
        let block = around(&all);
        let sides: f64 = (0..3).map(|axis| block.high[axis] - block.low[axis]).sum();
        Some((bone, [here[12], here[13], here[14]], sides / 6.0))
    };
    (0..bones.len()).filter_map(one).reduce(|a, b| if b.2 > a.2 { b } else { a })
}

/// Read beside the drawing, when it is wanted for the first time.
pub struct Files {
    mountain: Figure,
    rocks: Vec<Rock>,
    /// Where the mountain is around the middle of its crater, on the ground, and how far it
    /// reaches from there.
    stands: Matrix,
    reaches: f64,
    crater: Way,
    erupts: Smoke,
    calm: Option<Smoke>,
    bursts: Kind,
}

/// A matrix of the game as one sees it: left and right the other way round.
fn seen(own: &Matrix) -> Matrix {
    let mut own = *own;
    for at in [1, 2, 4, 8, 12] {
        own[at] = -own[at];
    }
    own
}

fn moved(by: Way) -> Matrix {
    placed(by, 1.0, 0.0, 1.0)
}

impl Files {
    pub fn read(folder: &Path) -> Result<Self, String> {
        let game = &Game::shared(folder)?;
        let reads = &mut Reads::new(game)?;
        let names = Names::of_117(game)?;
        let (scene, erupts) = scene(game, &names)?;
        let crater = numbers(game, &names)?.crater;
        let part = scene
            .entries("files", "FILE")
            .find(|own| own.value("filename").to_lowercase().ends_with(MOUNTAIN))
            .ok_or_else(|| missing(MOUNTAIN))?;
        let mountain = Figure::read(reads, &resolved("", part.value("filename")), &[], None)?;
        let on_ground = moved([-crater[0], 0.0, -crater[2]]);
        let stands = times(&on_ground, &seen(&part.place(0).0.matrix()));
        let reaches = corners(&mountain, 0.0)
            .into_iter()
            .map(|own| {
                let [x, y, z, _] = anno_render::matrix::moved(&stands, own);
                length([x, y, z])
            })
            .fold(0.0, f64::max);
        let mut rocks = Vec::new();
        for cfg in ROCKS {
            rocks.push(Rock::read(reads, cfg, &names)?);
        }
        for figure in rocks.iter().map(|own| &own.figure).chain([&mountain]) {
            figure.left_out.iter().for_each(|why| say(&format!("the volcano: {why}")));
        }
        let effects = played(SCENE, &scene, erupts, game);
        let erupts = Smoke::of(&Parts { effects, ..Parts::default() }, game);
        let erupts = erupts.ok_or_else(|| missing("the eruption of the volcano"))?;
        let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
        let calm = Smoke::of(&with_mounts(CALM, &[], &wish, game), game);
        let bursts = Kind::read(BURSTS, game)?;
        Ok(Self { mountain, rocks, stands, reaches, crater, erupts, calm, bursts })
    }

    fn figures(&self) -> Vec<&Figure> {
        [&self.mountain].into_iter().chain(self.rocks.iter().map(|own| &own.figure)).collect()
    }

    /// What smokes and burns, but the bursts.
    fn effects(&self) -> impl Iterator<Item = &Smoke> {
        let rocks = self.rocks.iter().filter_map(|own| own.smoke.as_ref());
        [&self.erupts].into_iter().chain(&self.calm).chain(rocks)
    }

    fn effects_mut(&mut self) -> impl Iterator<Item = &mut Smoke> {
        let rocks = self.rocks.iter_mut().filter_map(|own| own.smoke.as_mut());
        [&mut self.erupts].into_iter().chain(&mut self.calm).chain(rocks)
    }
}

/// What the show says of it in one picture.
pub struct Now {
    /// Where the middle of the crater would be on the ground, how many times as large as in its
    /// file it is, and the rocks that have left it.
    pub stands: Way,
    pub larger: f64,
    pub rocks: Vec<(Seen, eruption::Rock)>,
    /// The second of the eruption, less than 0 before that, and the share of the way home that is
    /// over.
    pub played: f64,
    pub gone_home: f64,
}

/// On the card.
pub struct Volcano {
    files: Files,
    renderer: Renderer,
    /// The second at which it was first drawn, those since then, and how much of it is seen.
    came: Option<f64>,
    there: f64,
    shown: f64,
    drawn: Vec<Vec<[f32; 16]>>,
    /// The rocks in the air, for the shadow, and whether the last picture had one.
    casts: Vec<[f32; 16]>,
    had_shadow: bool,
    /// The smoke behind each rock that has flown, and how long one run of it takes.
    trails: Vec<Vec<(Trail, f64)>>,
    now: Option<Now>,
}

impl Volcano {
    /// Of what is on the card now.
    fn new(files: Files, renderer: Renderer) -> Self {
        Self {
            files,
            renderer,
            came: None,
            there: 0.0,
            shown: 0.0,
            drawn: Vec::new(),
            casts: Vec::new(),
            had_shadow: false,
            trails: Vec::new(),
            now: None,
        }
    }

    /// It is not wanted any more.
    pub fn leave(&mut self) {
        (self.came, self.now, self.shown) = (None, None, 0.0);
        self.drawn.clear();
        self.casts.clear();
        self.trails.clear();
    }

    /// All of it in that picture, at the second *real* of the window.
    pub fn step(&mut self, now: Now, real: f64) {
        self.drawn.clear();
        self.casts.clear();
        self.there = real - *self.came.get_or_insert(real);
        self.shown = (self.there / COMES).min(1.0) * (1.0 - GOES * now.gone_home).max(0.0);
        if self.shown > 0.0 {
            let (figures, shown) = (self.files.figures(), self.shown);
            let whole = placed(now.stands, now.larger, 0.0, 1.0);
            let mountain = times(&whole, &self.files.stands);
            self.drawn.push(posed(&figures, 0, 0.0, &mountain, shown));
            for (own, _) in &now.rocks {
                let rock = &self.files.rocks[own.kind];
                let mut bones = posed(&figures, 1 + own.kind, own.turns, &flown(own, rock), shown);
                let first: usize = figures[..1 + own.kind].iter().map(|own| own.bones).sum();
                let of_it = first..first + rock.figure.bones;
                if own.flies {
                    casts(&mut self.casts, &bones, of_it);
                } else {
                    // What flew beside it is dust.
                    let beside = of_it.filter(|bone| *bone != first + rock.largest);
                    beside.for_each(|bone| bones[bone] = nowhere());
                }
                self.drawn.push(bones);
            }
        }
        self.now = Some(now);
    }

    /// The rocks where they are in this picture, for their shadows, and whether that is another
    /// than before. None: there is none.
    pub fn casts(&mut self) -> Option<(&mut Renderer, bool)> {
        let has = !self.casts.is_empty();
        if !std::mem::replace(&mut self.had_shadow, has) && !has {
            return None;
        }
        if has {
            self.renderer.pose(&self.casts);
        } else {
            let many = self.files.figures().iter().map(|own| own.bones).sum();
            self.renderer.pose(&vec![nowhere(); many]);
        }
        Some((&mut self.renderer, true))
    }

    /// How far from the *eye* its end is, None: it is not there.
    pub fn reaches(&self, eye: Way) -> Option<f64> {
        let now = self.now.as_ref().filter(|_| self.shown > 0.0)?;
        Some(length(minus(now.stands, eye)) + BEHIND * now.larger * self.files.reaches)
    }

    /// Its smoke and lava, what the rocks leave behind them and how they burst. So many trails
    /// there are *before* its own in what `Particles::follow` gets.
    pub fn smoke(&mut self, before: usize, hour: &Hour, wind: Blows) -> Vec<Stands> {
        let (mut found, shown) = (Vec::new(), self.shown);
        let Some(now) = self.now.as_ref().filter(|_| shown > 0.0) else { return found };
        let around = |now: f64| Around { now, hour, wind, cut: None, rises: None };
        let whole = placed(now.stands, now.larger, 0.0, 1.0);
        let mut add = |all: Vec<Stands>, matrix: &Matrix, left: f64| {
            found.extend(all.into_iter().filter(|_| left > 0.0).map(|mut one| {
                one.matrix = times(matrix, &one.matrix);
                one.tint[3] *= left;
                one
            }));
        };
        let [x, high, z] = self.files.crater;
        if now.played >= 0.0 {
            let all = self.files.erupts.now(&around(now.played), |_| None);
            add(all, &times(&whole, &moved([-x, 0.0, -z])), shown);
        }
        let calms = 1.0 - (now.played / CALMS).clamp(0.0, 1.0);
        if let Some(calm) = self.files.calm.as_mut().filter(|_| calms > 0.0) {
            let all = calm.now(&around(self.there), |_| None);
            add(all, &times(&whole, &moved([0.0, high, 0.0])), shown * calms);
        }
        let mut first = before;
        for (own, rock) in &now.rocks {
            if now.played >= rock.hits {
                let (matrix, slower) = burst(&self.files.bursts, rock, now.stands[1]);
                if let Some((seconds, left)) =
                    self.files.bursts.goes(now.played - rock.hits, slower)
                {
                    let all = self.files.bursts.now(&around(seconds), &matrix, left);
                    add(all, &moved([0.0; 3]), shown);
                }
            }
            let stands = flown(own, &self.files.rocks[own.kind]);
            let Some(smoke) = &mut self.files.rocks[own.kind].smoke else { continue };
            while self.trails.len() <= own.number {
                self.trails.push(Vec::new());
            }
            let trails = &mut self.trails[own.number];
            if trails.is_empty() {
                *trails = smoke.new_trails();
            }
            let mut all = smoke.now(&around(now.played - rock.flies), |_| None);
            for one in &mut all {
                let matrix = times(&stands, &one.matrix);
                if let Some(at) = one.how.left {
                    if let Some((trail, lasts)) = trails.get_mut(at) {
                        trail.follow(one.seconds / lasts.max(1e-6), &matrix, [0.0; 3]);
                    }
                    one.how.left = Some(first + at);
                }
            }
            first += trails.len();
            add(all, &stands, shown);
        }
        found
    }

    /// The ways of what the rocks leave behind, as `smoke` has numbered them.
    pub fn trails(&self) -> impl Iterator<Item = &Trail> {
        let many = self.now.as_ref().map_or(0, |own| own.rocks.len());
        self.trails.iter().take(many).flatten().map(|own| &own.0)
    }

    /// The stones that fly where a rock bursts, for the next picture of the *flights*.
    pub fn throws(&self, flights: &mut Flights) {
        let Some(now) = self.now.as_ref().filter(|_| self.shown > 0.0) else { return };
        for (_, rock) in now.rocks.iter().filter(|own| now.played >= own.1.hits) {
            let (matrix, slower) = burst(&self.files.bursts, rock, now.stands[1]);
            if let Some((seconds, left)) = self.files.bursts.goes(now.played - rock.hits, slower) {
                let when = (seconds, left * self.shown);
                self.files.bursts.throws(flights, &matrix, when, now.stands[1]);
            }
        }
    }

    /// Draw it, with what *settings* says of camera and light. *sun*: the shadow of the building.
    pub fn draw(
        &mut self,
        (settings, sun): (&Settings, Option<&SunShadow>),
        view: &Matrix,
    ) -> Result<(), String> {
        self.renderer.under(sun);
        let frame = Frame { settings, scrolled: 0.0 };
        for bones in &self.drawn {
            self.renderer.pose(bones);
            self.renderer.draw_solid(&frame)?;
            let nothing = |_: &_| Settings::new();
            self.renderer.draw_blended(&frame, view, |own| own.middle, nothing, None)?;
        }
        Ok(())
    }
}

fn nowhere() -> [f32; 16] {
    GONE.map(|own| own as f32)
}

/// One rock of each kind can throw its shadow: the first in the air, which is the next to land.
/// It has these *bones* of all.
fn casts(found: &mut Vec<[f32; 16]>, bones: &[[f32; 16]], of_it: std::ops::Range<usize>) {
    found.resize(bones.len(), nowhere());
    if found[of_it.clone()].iter().all(|own| *own == nowhere()) {
        found[of_it.clone()].copy_from_slice(&bones[of_it]);
    }
}

/// The matrix of a *rock* that is seen so; it keeps one side ahead all the way.
fn flown(own: &Seen, rock: &Rock) -> Matrix {
    let turn = own.way[0].atan2(own.way[2]);
    let mut stands = placed(own.place, own.thick / rock.thick.max(1e-6), turn, 1.0);
    for axis in 0..3 {
        let off: f64 = (0..3).map(|at| stands[4 * at + axis] * rock.middle[at]).sum();
        stands[12 + axis] -= off;
    }
    stands
}

/// How a *rock* bursts: `Kind::at`. It throws up earth, so it does that on the *ground* under where
/// the rock lands, not on a roof.
fn burst(own: &Kind, rock: &eruption::Rock, ground: f64) -> (Matrix, f64) {
    let [x, _, z] = rock.end;
    own.at([x, ground, z], Some(WIDE * rock.thick), rock.flies)
}

/// The *projection* of a camera that sees at least so *far*.
pub fn sees_far(mut projection: Matrix, far: f64) -> Matrix {
    let [deep, away] = [projection[10], projection[14]];
    // Without perspective it reaches far enough.
    if projection[11] == 0.0 || away / (deep + 1.0) >= far {
        return projection;
    }
    let near = away / (deep - 1.0);
    projection[10] = (far + near) / (near - far);
    projection[14] = 2.0 * far * near / (near - far);
    projection
}

/// What is on its way to the card, one thing in a round: the mountain and the rocks, then the
/// pictures of each effect and the effect itself.
struct Making {
    files: Files,
    /// The mountain and the rocks: on their way, and then there.
    comes: Option<Bringing>,
    renderer: Option<Renderer>,
    /// How many effects are there, and how many pictures of the next one.
    effects: usize,
    pictures: usize,
}

impl Making {
    /// In the thread of a Card.
    fn new(files: Files) -> Result<Self, String> {
        let comes = Some(Bringing::new(&files.figures())?);
        Ok(Self { files, comes, renderer: None, effects: 0, pictures: 0 })
    }

    fn gl(&self) -> Option<&Gl> {
        let comes = self.comes.as_ref().map(|own| &own.renderer);
        comes.or(self.renderer.as_ref()).map(Renderer::gl)
    }

    /// Whether the driver builds nothing that `goes_on` would wait for.
    fn is_built(&self) -> bool {
        self.comes.as_ref().is_none_or(|own| !own.is_begun() || own.is_built())
    }

    /// Bring one more thing; its effects go *to* the others, if there are any. false: all is there.
    fn goes_on(
        &mut self,
        (to, flights): &mut (&mut Option<Particles>, &mut Flights),
    ) -> Result<bool, String> {
        if let Some(comes) = &mut self.comes {
            if !comes.goes_on(&self.files.figures(), "the volcano")? {
                self.renderer = self.comes.take().map(Bringing::ends).transpose()?;
                // The card has them now, and they are large.
                self.files.mountain.pictures.clear();
                self.files.rocks.iter_mut().for_each(|own| own.figure.pictures.clear());
            }
            return Ok(true);
        }
        let (Some(to), Some(renderer)) = (to.as_mut(), &self.renderer) else { return Ok(false) };
        let gl = renderer.gl();
        let bursts = &self.files.bursts.smoke;
        let next = self.files.effects().nth(self.effects).unwrap_or(bursts);
        if let Some((path, file)) = next.files().nth(self.pictures) {
            to.ahead(gl, path, file);
            self.pictures += 1;
            return Ok(true);
        }
        let Some(own) = self.files.effects_mut().nth(self.effects) else {
            self.files.bursts.add(gl, (to, flights));
            to.has_all();
            return Ok(false);
        };
        own.add(gl, to);
        own.is_on_card();
        (self.effects, self.pictures) = (self.effects + 1, 0);
        Ok(true)
    }

    fn ends(self) -> Option<Volcano> {
        Some(Volcano::new(self.files, self.renderer?))
    }
}

/// The volcano as it comes: it is read when a show wants it for the first time, and goes to the
/// card one thing after the other.
#[derive(Default)]
pub struct Coming {
    told: Option<Receiver<Result<Files, String>>>,
    making: Option<Making>,
    rounds: Rounds,
    own: Option<Volcano>,
    /// It could not be read: the show goes on without it.
    failed: bool,
}

impl Coming {
    /// Begin to read it, if that has not begun.
    pub fn wanted(&mut self, folder: Option<&PathBuf>) {
        if self.is_late() || self.own.is_some() || self.failed {
            return;
        }
        self.told = folder.cloned().map(|folder| {
            let (tell, told) = mpsc::channel();
            // When nobody waits for it any more it is not needed.
            thread::spawn(move || tell.send(Files::read(&folder)).ok());
            told
        });
    }

    /// Whether it is still being read, or on its way.
    pub fn is_late(&self) -> bool {
        self.told.is_some() || self.making.is_some()
    }

    /// Bring it to the card once it is read; *waits*: until it is.
    pub fn comes(&mut self, mut to: (&mut Option<Particles>, &mut Flights), waits: bool) {
        while self.goes_on(&mut to, waits) && waits {}
        let Some(told) = &self.told else { return };
        let came = match waits {
            true => told.recv().unwrap_or_else(|_| Err("reading it failed".into())),
            false => match told.try_recv() {
                Ok(came) => came,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => Err("reading it failed".into()),
            },
        };
        self.told = None;
        let made = came.and_then(Making::new).map_err(|why| self.fails(&why));
        self.making = made.ok();
        while self.goes_on(&mut to, waits) && waits {}
    }

    fn fails(&mut self, why: &str) {
        say(&format!("no volcano: {why}"));
        self.failed = true;
    }

    /// The next thing of it, once the card has ended with the last one; false: there is none.
    fn goes_on(&mut self, to: &mut (&mut Option<Particles>, &mut Flights), waits: bool) -> bool {
        let Some(making) = &mut self.making else { return false };
        let is_free = making.gl().is_none_or(|gl| self.rounds.is_over(gl));
        if !waits && !(is_free && making.is_built()) {
            return true;
        }
        match making.goes_on(to) {
            Ok(true) => {
                making.gl().into_iter().for_each(|gl| self.rounds.begins(gl));
                return true;
            }
            Ok(false) => self.own = self.making.take().and_then(Making::ends),
            Err(why) => {
                self.making = None;
                self.fails(&why);
            }
        }
        false
    }

    pub fn now(&mut self) -> Option<&mut Volcano> {
        self.own.as_mut()
    }

    pub fn is_there(&self) -> Option<&Volcano> {
        self.own.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_camera_that_sees_further_sees_the_rest_as_before() {
        let (near, far) = (0.5, 900.0);
        let mut own: Matrix = [0.0; 16];
        (own[0], own[5], own[11]) = (1.2, 2.4, -1.0);
        (own[10], own[14]) = ((far + near) / (near - far), 2.0 * far * near / (near - far));
        let deep = |own: &Matrix, at: f64| (own[10] * -at + own[14]) / at;
        assert_eq!(sees_far(own, 800.0), own);
        let further = sees_far(own, 5000.0);
        assert!((deep(&further, 5000.0) - 1.0).abs() < 1e-9);
        assert!((deep(&further, near) + 1.0).abs() < 1e-9);
        assert_eq!((further[0], further[5], further[11]), (own[0], own[5], own[11]));
    }

    #[test]
    #[ignore = "reads the game"]
    fn the_volcano_of_the_game_is_there() {
        let games = std::env::var("ANNO_GAMES").expect("ANNO_GAMES");
        let folder = Path::new(games.split(';').nth(1).unwrap());
        let began = std::time::Instant::now();
        let game = Game::open(folder).unwrap();
        let opened = began.elapsed().as_secs_f64();
        let names = Names::of_117(&game).unwrap();
        let own = numbers(&game, &names).unwrap();
        let known = began.elapsed().as_secs_f64();
        println!("VOLCANO {own:?}: opened in {opened:.2} s, its numbers {:.3} s", known - opened);
        let files = Files::read(folder).unwrap();
        let took = began.elapsed().as_secs_f64() - known;
        let points = corners(&files.mountain, 0.0);
        assert!(!points.is_empty());
        let mut low = [f64::INFINITY; 3];
        let mut high = [f64::NEG_INFINITY; 3];
        let mut below = 0;
        for point in &points {
            let at = anno_render::matrix::moved(&files.stands, *point);
            for axis in 0..3 {
                low[axis] = low[axis].min(at[axis]);
                high[axis] = high[axis].max(at[axis]);
            }
            below += usize::from(at[1] <= 0.0);
        }
        println!(
            "VOLCANO non-blended corners at t=0 relative to foot before stage scaling: \
             {low:?} .. {high:?}, {below}/{} at or below foot, crater height {}",
            points.len(),
            files.crater[1]
        );
        let sizes = |own: &Figure| {
            let pictures: usize = own.pictures.values().map(Vec::len).sum();
            (own.numbers.len(), pictures as f64 / 1e6)
        };
        println!(
            "VOLCANO read in {took:.2} s; the mountain {:?} numbers and MB, reaches {:.0}, {:?}",
            sizes(&files.mountain),
            files.reaches,
            files.mountain.left_out
        );
        for own in &files.rocks {
            let trails = own.smoke.as_ref().map_or(0, |own| own.new_trails().len());
            println!(
                "VOLCANO a rock: {:?}, bone {} of {}, middle {:.2?}, half thick {:.2}, {trails} \
                 trails, {:?}",
                sizes(&own.figure),
                own.largest,
                own.figure.bones,
                own.middle,
                own.thick,
                own.figure.left_out
            );
        }
        println!(
            "VOLCANO a rock bursts {:.1} wide for {:.1} s",
            files.bursts.wide,
            files.bursts.lasts()
        );
        assert!(own.crater[1] > 100.0 && (1.0..3.0).contains(&own.throws));
        assert!(files.rocks.iter().all(|own| own.thick > 0.2 && own.smoke.is_some()));
        assert!(files.calm.is_some());
    }
}
