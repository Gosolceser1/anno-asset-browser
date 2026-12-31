//! The archers who light the burning hole on the card: Shift+click while placing it. A joke of
//! the viewer's, played with the game's own files (`troop`). Anno 1800 has no archers, so nobody
//! comes there. The twin of the class Archers of app/volley.py.
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use anno_effects::shape::{Block, Way};
use anno_render::earth::{Earth, Stand};
use anno_render::figure_shadow::FigureShadow;
use anno_render::gl::Gl;
use anno_render::matrix::{Matrix, times};
use anno_render::particles::{Particles, Stands};
use anno_render::renderer::{Frame, Renderer};
use anno_render::scene::Settings;
use anno_render::sun_shadow::SunShadow;
use anno_render::textures::Textures;

use super::edge;
use super::fire::DYING;
use super::hole::Hole;
use super::points::{Solid, Triangle};
use super::troop::Troop;
use super::volley::{Archer, MANY, Volley, faces, line_up, pointed, sides, spots};
use crate::camera::Camera;
use crate::guns::{posed, renderer_of};

const FARTHER: [f64; 2] = [0.93, 0.6]; // a step of zooming out until all are seen, and at most
const ZOOMS: f64 = 0.5; // seconds for that
const BLADE: f64 = 0.05; // of the hole's radius: how near its middle the wall is looked for
const AROUND: f64 = 2.0; // the same for the spots of the others
const TILE: f64 = 5.0; // of an archer's height: how large the picture of the earth is laid
const WAITING: &str = "The archers are on their way ...";
const TOO_SMALL: &str = "The archers only shoot at buildings.";
const NOBODY: &str = "The archers did not come: the game's files for them were not found.";

/// What the card has of them.
struct Crew {
    troop: Troop,
    renderer: Renderer,
    earth: Option<(Earth, u32)>,
    shadow: FigureShadow,
    /// The numbers of what burns on an arrow, for `particles::Stands`.
    burns: Vec<usize>,
}

impl Crew {
    /// In the thread of a Card. What burns goes *to* the other effects.
    fn new(troop: Troop, to: Option<&mut Particles>) -> Result<Self, String> {
        let renderer = renderer_of(&[&troop.waits, &troop.shoots, &troop.arrow], "an archer")?;
        let mut textures = Textures::new(renderer.gl(), None);
        let picture = troop.earth.as_ref().and_then(|own| textures.shipped(renderer.gl(), own));
        let earth = picture.map(|own| Ok((Earth::new(renderer.gl())?, own)));
        let earth = earth.transpose().map_err(|why: String| format!("the earth: {why}"))?;
        let shadow = FigureShadow::new(renderer.gl())?;
        let burns = to.map_or(Ok(Vec::new()), |to| {
            troop.burns.iter().map(|own| own.0.add(renderer.gl(), to)).collect()
        })?;
        Ok(Self { troop, renderer, earth, shadow, burns })
    }

    fn draw(
        &mut self,
        (volley, seconds, gone): (&Volley, f64, f64),
        (settings, sun): (&Settings, Option<&SunShadow>),
        view: &Matrix,
    ) -> Result<(), String> {
        self.renderer.under(sun);
        let Troop { waits, shoots, arrow, drill, .. } = &self.troop;
        let (figures, shown) = ([waits, shoots, arrow], volley.shown(seconds));
        let mut drawn: Vec<Vec<[f32; 16]>> = Vec::new();
        for own in volley.stances(seconds) {
            let number = usize::from(own.shoots);
            drawn.push(posed(&figures, number, own.seconds, &own.matrix, shown));
        }
        let many = drawn.len();
        for own in volley.arrows(seconds, gone) {
            let stands = pointed(own.middle, own.way, drill.tip);
            drawn.push(posed(&figures, 2, 0.0, &stands, 1.0));
        }
        if let (Some((earth, picture)), true) = (&mut self.earth, shown > 0.0) {
            let places = volley.archers.map(|own| own.place);
            let (tall, tile) = (drill.tall, TILE * drill.tall);
            let on = Stand { places: &places, tall, tile, shown };
            earth.draw(self.renderer.gl(), (settings, sun), *picture, &on);
            self.shadow.draw(&mut self.renderer, &drawn[..many], settings, &on)?;
        }
        let frame = Frame { settings, scrolled: 0.0 };
        for bones in &drawn {
            self.renderer.pose(bones);
            self.renderer.draw_solid(&frame)?;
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

    /// The fire of the arrows. The trail ends where an arrow hits; its flame dies with the
    /// hole's.
    fn fires(&self, volley: &Volley, seconds: f64, gone: f64) -> Vec<Stands> {
        let mut found = Vec::new();
        for arrow in volley.arrows(seconds, gone) {
            // In the file, which is not mirrored as the model is, the tip is at +x.
            let stands = pointed(arrow.middle, arrow.way, 1.0);
            let left = (edge::SECONDS - arrow.sticks.unwrap_or(0.0)) / DYING;
            let all = self.troop.burns.iter().zip(&self.burns).enumerate();
            for (part, ((own, matrix), &effect)) in all {
                let is_trail = matrix[12] < 0.0;
                if left <= 0.0 || (is_trail && arrow.sticks.is_some()) {
                    continue;
                }
                let [red, green, blue, much] = own.look.tint;
                let phase = self.troop.steps.share(8 * arrow.number + part);
                let phase = if own.effect.looped { phase * own.effect.duration() } else { 0.0 };
                found.push(Stands {
                    effect,
                    matrix: times(&stands, matrix),
                    tint: [red, green, blue, much * left.min(1.0)],
                    seconds: own.time(arrow.flies) + phase,
                    soft: own.look.is_soft,
                    afar: own.look.afar,
                    how: Default::default(),
                });
            }
        }
        found
    }
}

/// What they know of the wall at which they are to shoot.
struct Walls {
    looks: Option<Way>,
    around: Vec<Triangle>,
}

/// What is there for one picture.
struct Shot {
    volley: Volley,
    began: f64,
    now: f64,
    /// How far the hole has burned open.
    gone: f64,
    aims: Option<Receiver<[Option<Way>; MANY - 1]>>,
    /// The zoom before and after they are in the picture.
    zoom: Option<[f64; 2]>,
}

/// The archers of one model: they are read when they are first called.
#[derive(Default)]
pub struct Archers {
    coming: Option<Receiver<Result<Option<Troop>, String>>>,
    crew: Option<Crew>,
    /// The place for which they are called and not there yet, and the wall there.
    target: Option<Way>,
    walls: Option<Receiver<Walls>>,
    shot: Option<Shot>,
    /// What the user is to be told.
    pub says: Option<&'static str>,
}

/// The model at which they shoot: its box, the open hole, and its walls.
pub struct Aim<'a> {
    pub block: Block,
    pub hole: Hole,
    pub solid: &'a dyn Fn() -> Solid,
}

impl Archers {
    /// Let them shoot at *target*. *folder*: of the open game.
    pub fn call(&mut self, target: Way, folder: Option<&PathBuf>) {
        self.dismiss();
        let Some(folder) = folder else { return };
        self.target = Some(target);
        if self.crew.is_none() {
            self.says = Some(WAITING);
            if self.coming.is_none() {
                let (tell, told) = mpsc::channel();
                let folder = folder.clone();
                // When nobody waits for them any more they are not needed.
                thread::spawn(move || tell.send(Troop::read(&folder)).ok());
                self.coming = Some(told);
            }
        }
    }

    pub fn dismiss(&mut self) {
        (self.target, self.walls, self.shot) = (None, None, None);
    }

    /// Whether they were called and have not begun.
    pub fn waits(&self) -> bool {
        self.target.is_some()
    }

    /// Whether the picture has to go on because of them.
    pub fn is_busy(&self) -> bool {
        self.waits() || self.shot.as_ref().is_some_and(|own| own.now < own.volley.ends())
    }

    /// Go on to the second *now*; whether the hole has to wait for them. *opened*: the share of
    /// its size that it has, None until it is lit.
    pub fn step(
        &mut self,
        aim: Aim,
        opened: Option<f64>,
        (camera, to): (&mut Camera, Option<&mut Particles>),
        now: f64,
    ) -> bool {
        self.arrive(to);
        self.begin(&aim, camera, now);
        if self.waits() {
            return true;
        }
        let Some(shot) = &mut self.shot else { return false };
        shot.now = (now - shot.began).max(0.0);
        shot.gone = opened.map_or(0.0, |own| own * aim.hole.radius);
        if let Some(found) = shot.aims.as_ref().and_then(|own| own.try_recv().ok()) {
            shot.aims = None;
            shot.volley.aims(&found, shot.now);
        }
        if let Some([before, after]) = shot.zoom {
            let share = (shot.now / ZOOMS).min(1.0);
            camera.zoom = before + (after - before) * share * share * (3.0 - 2.0 * share);
            shot.zoom = shot.zoom.filter(|_| share < 1.0);
        }
        shot.now < shot.volley.hits
    }

    /// Take what has been read.
    fn arrive(&mut self, to: Option<&mut Particles>) {
        let Some(came) = self.coming.as_ref().and_then(|own| own.try_recv().ok()) else { return };
        self.coming = None;
        match came.and_then(|own| own.map(|own| Crew::new(own, to)).transpose()) {
            Ok(Some(own)) => self.crew = Some(own),
            Ok(None) => {
                self.says = None; // Anno 1800: the hole burns without them
                self.dismiss();
            }
            Err(why) => {
                crate::window::say(&format!("no archers: {why}"));
                self.says = self.target.map(|_| NOBODY);
                self.dismiss();
            }
        }
    }

    /// Begin once they and the wall are known.
    fn begin(&mut self, aim: &Aim, camera: &mut Camera, now: f64) {
        let (Some(target), Some(crew)) = (self.target, &self.crew) else { return };
        let (drill, radius) = (crew.troop.drill, aim.hole.radius);
        if aim.block.high[1] - aim.block.low[1] < drill.tall {
            self.says = Some(TOO_SMALL); // people and animals, too
            self.dismiss();
            return;
        }
        let view = camera.matrices().1;
        let toward = [view[2], view[6], view[10]];
        let walls = self.walls.get_or_insert_with(|| {
            let (tell, told) = mpsc::channel();
            let solid = (aim.solid)();
            thread::spawn(move || {
                let blade = solid.near(target, [BLADE * radius; 3]);
                let looks = faces(&blade, target, toward);
                tell.send(Walls { looks, around: solid.near(target, [AROUND * radius; 3]) })
            });
            told
        });
        let walls = match walls.try_recv() {
            Ok(own) => own,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Walls { looks: None, around: Vec::new() },
        };
        let rows: Vec<_> = sides(toward, walls.looks)
            .into_iter()
            .map(|aside| line_up(&drill, target, toward, &aim.block, aside))
            .collect();
        let (archers, zoom) = in_sight(&rows, drill.tall, camera);
        let first = archers[0].flight;
        let way = first.at(first.seconds()).1;
        let (tell, told) = mpsc::channel();
        thread::spawn(move || tell.send(spots(&walls.around, target, radius, way)).ok());
        let volley = Volley::new(drill, target, archers);
        let zoom = (zoom != camera.zoom).then_some([camera.zoom, zoom]);
        self.shot = Some(Shot { volley, began: now, now: 0.0, gone: 0.0, aims: Some(told), zoom });
        (self.target, self.walls) = (None, None);
    }

    pub fn draw(
        &mut self,
        lit: (&Settings, Option<&SunShadow>),
        view: &Matrix,
    ) -> Result<(), String> {
        let (Some(crew), Some(shot)) = (&mut self.crew, &self.shot) else { return Ok(()) };
        crew.draw((&shot.volley, shot.now, shot.gone), lit, view)
    }

    pub fn fires(&self) -> Vec<Stands> {
        let (Some(crew), Some(shot)) = (&self.crew, &self.shot) else { return Vec::new() };
        crew.fires(&shot.volley, shot.now, shot.gone)
    }
}

/// The first of *rows* that the picture has whole, and the zoom for it: it moves away a little
/// where it has none.
fn in_sight(rows: &[[Archer; MANY]], tall: f64, camera: &mut Camera) -> ([Archer; MANY], f64) {
    let before = camera.zoom;
    let (mut best, mut zoom) = ((0, rows[0], before), before);
    while zoom >= before * FARTHER[1] && best.0 < MANY {
        camera.zoom = zoom;
        let (projection, view) = camera.matrices();
        let whole = times(&projection, &view);
        // Not quite at its edge.
        let sees = |[x, y, z]: Way| {
            let [a, b, w] = [0, 1, 3].map(|row| {
                whole[row] * x + whole[4 + row] * y + whole[8 + row] * z + whole[12 + row]
            });
            w > 0.0 && a.abs() < 0.95 * w && b.abs() < 0.95 * w
        };
        for row in rows {
            let is_seen = |own: &&Archer| {
                let [x, y, z] = own.place;
                sees([x, y, z]) && sees([x, y + tall, z])
            };
            let seen = row.iter().filter(is_seen).count();
            if seen > best.0 {
                best = (seen, *row, zoom);
            }
        }
        zoom *= FARTHER[0];
    }
    camera.zoom = before;
    (best.1, best.2)
}
