//! The airship that flies over a building of Anno 1800, its bombs and how they burst. That it
//! comes is a look of the viewer (`anno_effects::raid`); the ship with its turning screws, the
//! bomb, its size and its explosion are the game's.
use anno_effects::raid::{self, Falling};
use anno_effects::shape::{Block, Way};
use anno_files::daylight::Hour;
use anno_render::matrix::Matrix;
use anno_render::particles::{Particles, Stands};
use anno_render::renderer::{Frame, Renderer};
use anno_render::scene::Settings;
use anno_render::sun_shadow::SunShadow;

use crate::artillery::{Assets, around, missing, placed};
use crate::explosions::Kind;
use crate::figure::{Figure, GONE, Reads};
use crate::guns::{posed, renderer_of};
use crate::named;

// Which ones they are is the viewer's choice: an armed airship, neither tiny over a large building
// nor so long that a house vanishes below it, and what the game itself calls "Bombs" among the
// things that airships drop.
pub const SHIP: &str =
    "data/dlc11/graphics/vehicle/airships/airship_agile_medium/airship_agile_medium_attack.cfg";
pub const BOMB: &str = "data/graphics/effects/military/projectiles/projectile_bomb_01.cfg";
/// Its name in `<SequenceIDs>`: how the ship moves.
const FLIES: &str = "walk01";
const COMES: f64 = 2.0; // seconds until all of it is seen,
const GOES: f64 = 4.0; // and it is gone after one part in so many of the way home

/// Read beside the drawing.
pub struct Files {
    ship: Figure,
    bomb: Figure,
    /// How a bomb goes off on land and on water.
    bursts: Vec<Kind>,
    /// Around the middle of each, and where that is in its file.
    pub own: raid::Airship,
    middles: [Way; 2],
}

fn block_of(figure: &Figure) -> (Block, Way) {
    let mut block = around(&placed(figure, 0.0));
    let middle = block.middle();
    for axis in 0..3 {
        block.low[axis] -= middle[axis];
        block.high[axis] -= middle[axis];
    }
    (block, middle)
}

/// The box of the ship, whose nose is at the low end of x, with the nose along z.
fn nose_ahead(own: &Block) -> Block {
    let ([left, low, back], [right, high, front]) = (own.low, own.high);
    Block { low: [back, low, -right], high: [front, high, -left] }
}

impl Files {
    pub fn read(reads: &mut Reads, assets: &Assets) -> Result<Self, String> {
        let game = reads.game;
        let numbers = named::of_1800(assets.text());
        let number = |name: &str| numbers.get(name).copied().ok_or_else(|| missing(name));
        let ship = Figure::read(reads, SHIP, &[], Some(number(FLIES)?))?;
        let bomb = Figure::read(reads, BOMB, &[], None)?;
        for figure in [&ship, &bomb] {
            figure.left_out.iter().for_each(|why| crate::window::say(&format!("airship: {why}")));
        }
        let tells = |why: &String| crate::window::say(&format!("NOT DRAWN: a hit: {why}"));
        let bursts = Kind::misses(BOMB, game, &numbers).inspect_err(tells).unwrap_or_default();
        let ((of_ship, first), (of_bomb, second)) = (block_of(&ship), block_of(&bomb));
        let own = raid::Airship { ship: nose_ahead(&of_ship), bomb: of_bomb };
        Ok(Self { ship, bomb, bursts, own, middles: [first, second] })
    }
}

/// What the show says of them in one picture.
pub struct Now {
    /// Where the middle of the ship is, and the level unit way (x, z) in which it flies.
    pub place: Way,
    pub way: [f64; 2],
    pub falling: Vec<Falling>,
    /// The place of each bomb that has hit, how much larger it is, and the second of the hit.
    pub hits: Vec<(Way, f64, f64)>,
    /// The second of the show, those since it was first seen, and the share of the way home that
    /// is over.
    pub played: f64,
    pub flies: f64,
    pub gone_home: f64,
}

impl Now {
    /// How much of the ship is seen, 0 to 1.
    pub fn shown(&self) -> f64 {
        (self.flies / COMES).clamp(0.0, 1.0) * (1.0 - GOES * self.gone_home).max(0.0)
    }
}

/// On the card.
pub struct Airship {
    files: Files,
    renderer: Renderer,
    /// Of the last picture: the bombs that have hit, and the second of the show.
    hit: (Vec<(Way, f64, f64)>, f64),
    drawn: Vec<Vec<[f32; 16]>>,
    /// The first of these is the ship, and the last picture had its shadow.
    has_ship: bool,
    had_shadow: bool,
}

impl Airship {
    /// In the thread of a Card. Its effects go *to* the others.
    pub fn new(mut files: Files, to: Option<&mut Particles>) -> Result<Self, String> {
        let renderer = renderer_of(&[&files.ship, &files.bomb], "the airship")?;
        if let Some(to) = to {
            files.bursts.iter_mut().for_each(|own| own.smoke.add(renderer.gl(), to));
        }
        Ok(Self {
            files,
            renderer,
            hit: Default::default(),
            drawn: Vec::new(),
            has_ship: false,
            had_shadow: false,
        })
    }

    pub fn own(&self) -> raid::Airship {
        self.files.own
    }

    pub fn leave(&mut self) {
        self.drawn.clear();
        self.has_ship = false;
        self.hit.0.clear();
    }

    pub fn step(&mut self, now: &Now) {
        self.leave();
        let figures = [&self.files.ship, &self.files.bomb];
        let shown = now.shown();
        if shown > 0.0 {
            let stands = flown(now.place, now.way, self.files.middles[0]);
            self.drawn.push(posed(&figures, 0, now.flies, &stands, shown));
            self.has_ship = true;
        }
        for own in &now.falling {
            let ([x, y, z], [_, middle, _]) = (own.place, self.files.middles[1]);
            let foot = middle + self.files.own.bomb.low[1];
            let [aside, _, deep] = self.files.middles[1].map(|at| at * own.larger);
            let (size, at) = (own.larger, [x - aside, y - foot * own.larger, z - deep]);
            // It hangs as it is, however it falls: the game says ArcStaticRotation.
            let stands = crate::shipped::placed(at, size, 0.0, 1.0);
            self.drawn.push(posed(&figures, 1, 0.0, &stands, 1.0));
        }
        if now.gone_home <= 0.0 {
            self.hit.0.extend_from_slice(&now.hits);
        }
        self.hit.1 = now.played;
    }

    /// What is seen of the bombs that have hit; *wet*: water.
    pub fn bursts(
        &mut self,
        hour: &Hour,
        wind: Option<([f64; 2], f64, f64)>,
        wet: bool,
    ) -> Vec<Stands> {
        let (hit, played) = &self.hit;
        let Some(kind) = self.files.bursts.get_mut(usize::from(wet)) else { return Vec::new() };
        let all = hit.iter().flat_map(|(place, larger, at)| {
            let matrix = crate::shipped::placed(*place, *larger, 0.0, 1.0);
            kind.struck((hour, wind), &matrix, played - at)
        });
        all.collect()
    }

    /// The ship where it is in this picture, for its shadow, and whether that is another than
    /// before. None: there is none.
    pub fn casts(&mut self) -> Option<(&mut Renderer, bool)> {
        let had = std::mem::replace(&mut self.had_shadow, self.has_ship);
        if !self.has_ship && !had {
            return None;
        }
        match self.drawn.first().filter(|_| self.has_ship) {
            Some(bones) => self.renderer.pose(bones),
            None => {
                let figures = [&self.files.ship, &self.files.bomb];
                let many = figures.iter().map(|own| own.bones).sum();
                self.renderer.pose(&vec![GONE.map(|own| own as f32); many]);
            }
        }
        Some((&mut self.renderer, true))
    }

    /// Draw them, with what *settings* says of camera and light. *sun*: the shadow of the building.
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
            self.renderer.draw_blended(
                &frame,
                view,
                |own| own.middle,
                |_| Settings::new(),
                None,
            )?;
        }
        Ok(())
    }
}

/// What stands around *middle* in its own file, at *place* with its nose on its *way*. The nose is
/// at the low end of x, as the viewer sees Anno 1800; in the file it is at the high one, like the
/// muzzle of a gun.
fn flown(place: Way, way: [f64; 2], middle: Way) -> Matrix {
    let mut own = crate::shipped::placed(place, 1.0, way[1].atan2(-way[0]), 1.0);
    for axis in 0..3 {
        own[12 + axis] -= (0..3).map(|column| own[4 * column + axis] * middle[column]).sum::<f64>();
    }
    own
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nose_of_the_ship_goes_first() {
        let own = flown([5.0, 9.0, 1.0], [0.6, 0.8], [0.0, 2.0, 1.0]);
        let at = |point: Way| -> Way {
            std::array::from_fn(|axis| {
                own[12 + axis] + (0..3).map(|own_| own[4 * own_ + axis] * point[own_]).sum::<f64>()
            })
        };
        let (middle, nose) = (at([0.0, 2.0, 1.0]), at([-1.0, 2.0, 1.0]));
        let near = |a: Way, b: Way| (0..3).all(|axis| (a[axis] - b[axis]).abs() < 1e-12);
        assert!(
            near(middle, [5.0, 9.0, 1.0]) && near(nose, [5.6, 9.0, 1.8]),
            "{middle:?} {nose:?}"
        );
    }

    #[test]
    #[ignore = "reads the game"]
    fn how_large_each_airship_is() {
        let games = std::env::var("ANNO_GAMES").expect("ANNO_GAMES");
        let folder = std::path::Path::new(games.split(';').next().unwrap());
        let game = anno_files::game::Game::open(folder).unwrap();
        let mut reads = Reads::new(&game).unwrap();
        let assets = Assets::read(&game, "data/config/export/main/asset/assets.xml", "<TurretCfg");
        let flies = named::of_1800(assets.unwrap().text()).get(FLIES).copied();
        for name in [
            "agile_small/airship_agile_small_attack",
            "agile_medium/airship_agile_medium_attack",
            "transport_small/airship_transport_small",
            "transport_medium/airship_transport_medium",
            "transport_big/airship_transport_big",
        ] {
            let began = std::time::Instant::now();
            let cfg = format!("data/dlc11/graphics/vehicle/airships/airship_{name}.cfg");
            let own = Figure::read(&mut reads, &cfg, &[], flies).unwrap();
            let took = began.elapsed().as_secs_f64();
            let (box_, _) = block_of(&own);
            let [long, tall, wide] = [0, 1, 2].map(|axis| box_.high[axis] - box_.low[axis]);
            let pictures: usize = own.pictures.values().map(Vec::len).sum();
            println!(
                "AIRSHIP {name}: {long:.1} long, {tall:.1} high, {wide:.1} wide; {:.0} ms, {} \
                 numbers, {:.1} MB of pictures; {:?}",
                1000.0 * took,
                own.numbers.len(),
                pictures as f64 / 1e6,
                own.left_out
            );
        }
        let bomb = Figure::read(&mut reads, BOMB, &[], None).unwrap();
        println!("AIRSHIP the bomb: {:?}", block_of(&bomb).0);
    }
}
