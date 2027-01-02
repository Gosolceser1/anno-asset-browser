//! The ground of a region under the area that a building works on (user, 2026-12-28: "terrain only for the radius ...
//! same style like the building"): a flat piece of a shipped island (`anno_files::land`), painted here as both games
//! bake theirs, and laid down as a picture on the ground, below all others.
//!
//! The way of the games, terrain_baking.fx and terrain.fxh of each: from the lowest material to the topmost
//! - its share c of the place, from the texels of the material map around it (`LandRules::coverage`);
//! - a = saturate(s (d - 1) + (s + 1) c), d the alpha of its picture and s its AlphaSharpness; Anno 117 smooths that by
//!   3 a a - 2 a a a; one that needs a slope is taken times saturate(1 - |direction - 1| + threshold)^16;
//! - colour, gloss, height and normal are mixed over what is there by a.
//!
//! Then colour = light(stored) * tint, and back. The slope b along the picture and down it comes from the heights: that
//! of the next pixel less this one, by the width of a pixel (Anno 117), or that of the next less the one before, by two
//! of them (Anno 1800). Normal = unit(-b, 1); Anno 1800 mixes that with the normal n of the materials: unit(-b' + n.xy,
//! b'z n.z), b' being unit(b, 1).
//!
//! The viewer's own: the edge, as in neither game the ground of an island ends. It is to look as that of a building's own
//! plate (user, 2026-12-29), and that ends in two ways at once: soft, as `FadeDecalBorder` and the painted alpha of
//! the plates do, and torn by the picture of the ground, as one material ends on another. So c falls from 1 to 0 across the
//! border of the tiles, along a line that is rounded where the tiles make steps, by SmoothStep; the alpha is half of
//! that and half of a(d, s, c) as above. A tree on the outermost tile still stands on ground.
//! Left out, by name: BlendTerrainGrit and the cliffs, that lie on slopes; parallax, the shadow of the ground on
//! itself and its normal pages, which are flat here; vegetation, slush and arctic ice, whose numbers come from the
//! session; and the decals and props of the island.
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use anno_files::cfg::{Node, Place};
use anno_files::game::{Game, Which};
use anno_files::island_grass;
use anno_files::land::{Land, Paint};
use anno_files::land_rules::LandRules;
use anno_files::material::{self, Alpha, Material};
use anno_files::mounts::Mount;
use anno_files::rdm;
use anno_files::small_plants::{Around, Plant, SmallPlants, Tree};
use anno_files::work_area::Tile;
use anno_files::zeros::Zeros;
use anno_render::ground::Cover;
use anno_render::unpacked::{Pixels, as_file};

use crate::nothing::own_box;

mod chain;

/// View menu preference for this session. Each ground takes one snapshot for all its caches.
static OTHER_ISLAND: AtomicBool = AtomicBool::new(false);

pub fn other_island() -> bool {
    OTHER_ISLAND.load(Relaxed)
}

pub fn switch_island() {
    OTHER_ISLAND.fetch_xor(true, Relaxed);
}

/// Not finer than the games bake it: 512 pixels for the 4 metres of the smallest piece that they draw.
const FINEST: usize = 128;
/// No picture of it is wider.
const WIDEST: usize = 4096;
/// How it ends round the tiles.
#[derive(Clone, Copy, Debug)]
pub struct Rim {
    /// So many metres round the tiles still count as theirs.
    grown: f64,
    /// The line along which it ends is the mean of the tiles over so many metres to each side, taken `ROUNDS` times; so
    /// steps vanish.
    half: f64,
}

/// Round the area that a building works on.
pub const OF_AREA: Rim = Rim { grown: 0.0, half: 0.5 };
/// Round the plot of a building alone: that ends a few tiles beyond it (user, 2026-12-30).
pub const OF_PLOT: Rim = Rim { grown: 2.0, half: 1.0 };
const ROUNDS: usize = 3;

/// What the ground is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose<'a> {
    /// One building and what belongs to it.
    Own,
    /// All that stand in a scene: the ground under them stays the same while more are built.
    Scene,
    /// An automatic Anno 1800 preview, with each ordinary footprint in scene tiles.
    Chain(&'a [Vec<[i32; 2]>]),
}

/// How wide the piece of a region is that is kept for single buildings, and that for a scene, in metres. A scene that
/// grows past it gets one of twice the width.
const KEPT: f64 = 20.0;
const OF_SCENE: f64 = 64.0;

impl Rim {
    /// So many metres past the tiles nothing is left of it.
    fn beyond(&self) -> f64 {
        self.grown + ROUNDS as f64 * self.half
    }
}
/// It ends between these two of such means: one half is the border of the tiles.
const ENDS: [f32; 2] = [0.03, 0.6];
/// Steps of the tables between stored colours and light, and how far the first one goes: a tint is up to twice what is
/// stored and more.
const LIGHTS: usize = 4096;
const BRIGHTEST: usize = 6;
/// So many rows of it are painted by one core at a time.
const ROWS: usize = 32;
/// The quarters of a tile are told apart in so many steps a metre.
const STEPS: usize = 8;
const COLOR: &str = "ground of the region, colour";
const SHAPE: &str = "ground of the region, shape";

/// What a model gets of it.
#[derive(Clone)]
pub struct Laid {
    pub place: Place,
    pub material: Material,
    /// Where it lies on the grid, x and z as the game has them.
    pub cover: Cover,
    /// By the names that the material has.
    pub pictures: Vec<(String, Vec<u8>)>,
    /// The island that it was taken from, and where on it the middle of the model lies.
    island: (Arc<Result<Land, String>>, [f64; 2]),
    /// The grass and small plants on it, in the space of the game.
    pub plants: Vec<Mount>,
    /// Anno 1800 street cells in the same space as the plant mounts.
    pub streets: Vec<[f64; 2]>,
}

/// It is painted while the model is read, and sent when it is done; nothing is sent when it was NOT FOUND.
pub type Coming = std::sync::mpsc::Receiver<Laid>;

/// The four pictures of a material, as large as they are needed.
struct Own<'a> {
    paint: &'a Paint,
    pictures: [Option<Pixels>; 4],
}

/// How much of the ground is left at a place: 1 well inside the area, 0 from `Rim::beyond` its tiles on.
struct Inside {
    start: [f64; 2],
    side: usize,
    shares: Vec<f32>,
}

impl Inside {
    fn of(tiles: &[Tile], rim: Rim, start: [f64; 2], wide: f64) -> Self {
        let side = (wide * STEPS as f64).ceil() as usize;
        let mut is_in = vec![0.0_f32; side * side];
        if rim.grown > 0.0 {
            let round = (rim.grown * STEPS as f64) as i64;
            for tile in tiles {
                let middle = [0, 1].map(|axis| (tile.middle[axis] - start[axis]) * STEPS as f64);
                let half = STEPS as i64 / 2 + round;
                for at in 0..4 * half * half {
                    let step = [at % (2 * half) - half, at / (2 * half) - half];
                    let past =
                        step.map(|own| ((own as f64 + 0.5).abs() - STEPS as f64 / 2.0).max(0.0));
                    let [x, z] = [0, 1].map(|axis| middle[axis].round() as i64 + step[axis]);
                    let fits = |own: i64| (0..side as i64).contains(&own);
                    if past[0].hypot(past[1]) <= round as f64 && fits(x) && fits(z) {
                        is_in[z as usize * side + x as usize] = 1.0;
                    }
                }
            }
        }
        for tile in tiles {
            let begins = [0, 1].map(|axis| (tile.middle[axis] - 0.5 - start[axis]) * STEPS as f64);
            for at in 0..STEPS * STEPS {
                let step = [at % STEPS, at / STEPS];
                let [x, z] = step.map(|own| (own as f64 + 0.5) / STEPS as f64 - 0.5);
                let quarter = match (x.abs() > z.abs(), if x.abs() > z.abs() { x } else { z } > 0.0)
                {
                    (true, true) => 0,
                    (false, true) => 1,
                    (true, false) => 2,
                    (false, false) => 3,
                };
                let [x, z] = [0, 1].map(|axis| begins[axis].round() as i64 + step[axis] as i64);
                let fits = |own: i64| (0..side as i64).contains(&own);
                if tile.quarters[quarter] && fits(x) && fits(z) {
                    is_in[z as usize * side + x as usize] = 1.0;
                }
            }
        }
        let half = (rim.half * STEPS as f64) as i64;
        let along = |from: &[f32], step: usize| -> Vec<f32> {
            let mean = |at: usize| {
                let own = if step == 1 { at % side } else { at / side } as i64;
                let near = (own - half).max(0)..=(own + half).min(side as i64 - 1);
                let sum: f32 =
                    near.map(|one| from[(at as i64 + (one - own) * step as i64) as usize]).sum();
                sum / (2 * half + 1) as f32
            };
            (0..from.len()).map(mean).collect()
        };
        let means = (0..ROUNDS).fold(is_in, |own, _| along(&along(&own, 1), side));
        let soft = |mean: &f32| {
            let own = ((mean - ENDS[0]) / (ENDS[1] - ENDS[0])).clamp(0.0, 1.0);
            // Even to the eye: half as bright a light looks nearly as bright, and a ground that keeps its light until
            // shortly before its end has an edge that looks lit.
            (own * own * (3.0 - 2.0 * own)).powi(2)
        };
        let shares = means.iter().map(soft).collect();
        Self { start, side, shares }
    }

    fn at(&self, place: [f64; 2]) -> f64 {
        let own = [0, 1].map(|axis| (place[axis] - self.start[axis]) * STEPS as f64 - 0.5);
        let (first, away) = (own.map(f64::floor), own.map(|own| own - own.floor()));
        let of = |x: f64, z: f64| {
            let on = |own: f64| own.clamp(0.0, self.side as f64 - 1.0) as usize;
            f64::from(self.shares[on(first[1] + z) * self.side + on(first[0] + x)])
        };
        let row = |z: f64| of(0.0, z) * (1.0 - away[0]) + of(1.0, z) * away[0];
        row(0.0) * (1.0 - away[1]) + row(1.0) * away[1]
    }
}

/// Where a piece begins on its island, x and z, and how wide it is, in metres.
#[derive(Clone, Copy, Debug)]
struct Square {
    start: [f64; 2],
    wide: f64,
}

impl Square {
    /// The materials of that *land* that can be on it, a bit each by their numbers.
    fn materials(&self, land: &Land) -> u32 {
        let many = (self.wide * STEPS as f64) as usize;
        let at = |own: usize, axis: usize| self.start[axis] + own as f64 / STEPS as f64;
        (0..=many)
            .flat_map(|z| (0..=many).map(move |x| [x, z]))
            .fold(0, |all, [x, z]| all | land.may_be([at(x, 0), at(z, 1)]))
    }
}

/// What is painted at one place.
#[derive(Clone, Copy, Default)]
struct Painted {
    /// As light, tinted.
    color: [f64; 3],
    gloss: f64,
    /// In metres.
    height: f64,
    slopes: [f64; 2],
    /// The alpha of the pictures there, and how sharply they end.
    ends: [f64; 2],
}

struct Baker<'a> {
    land: &'a Land,
    /// The piece of it that is painted.
    square: Square,
    sharpest: f64,
    rules: LandRules,
    all: Vec<Own<'a>>,
    tints: Vec<([f64; 2], Pixels)>,
    /// What a stored colour of 0 to `BRIGHTEST` is as light, and back, in `LIGHTS` steps a unit.
    lights: Vec<f64>,
}

/// The entry of a table with `LIGHTS` steps a unit, between two of them.
fn of_table(table: &[f64], at: f64) -> f64 {
    let at = (at.max(0.0) * LIGHTS as f64).min(table.len() as f64 - 1.001);
    let first = at as usize;
    table[first] + (table[first + 1] - table[first]) * (at - first as f64)
}

impl<'a> Baker<'a> {
    fn new(game: &'a Game, land: &'a Land, square: Square, fine: f64) -> Result<Self, String> {
        let there = square.materials(land);
        let paints = || land.paints.iter().filter(|own| there >> own.number & 1 == 1);
        let rules = LandRules::read(game)?;
        let picture = |name: &Option<String>, most: u32| {
            let Some(name) = name else { return Ok(None) };
            let own = Pixels::read_all(&game.bytes(name)?, most);
            own.map(Some).ok_or_else(|| format!("the pixels of {name}"))
        };
        let of = |paint: &'a Paint| {
            // Of its sizes the first that has not more pixels than are painted.
            let most = ((paint.repeats * fine).ceil() as u32).next_power_of_two();
            let names = [&paint.diffuse, &paint.height, &paint.gloss, &paint.normal];
            let [diffuse, height, gloss, normal] = names.map(|own| picture(own, most));
            let pictures = [diffuse?, height?, gloss?, normal?];
            match &pictures[0] {
                Some(_) => Ok(Own { paint, pictures }),
                None => Err(format!("the picture of material {} of the ground", paint.number)),
            }
        };
        let all = std::thread::scope(|scope| {
            let own: Vec<_> = paints().map(|own| scope.spawn(move || of(own))).collect();
            let done = own
                .into_iter()
                .map(|own| own.join().map_err(|_| "a picture of the ground".to_string())?);
            done.collect::<Result<Vec<_>, String>>()
        })?;
        // Those that the piece lies on.
        let is_under = |own: &&anno_files::land::Page| {
            let on = |axis: usize| {
                own.at[axis] <= square.start[axis] + square.wide
                    && own.at[axis] + land.page_wide >= square.start[axis]
            };
            on(0) && on(1)
        };
        let tint =
            |own: &anno_files::land::Page| Some((own.at, Pixels::read(&own.file, u32::MAX)?));
        let tints = land.pages.iter().filter(is_under).filter_map(tint).collect();
        let shaders = game.shaders();
        let light = |own: usize| shaders.linear([own as f64 / LIGHTS as f64; 3])[0];
        let lights = (0..=BRIGHTEST * LIGHTS).map(light).collect();
        let sharpest = paints().map(|own| own.sharpness).fold(1.0, f64::max);
        Ok(Self { land, square, sharpest, rules, all, tints, lights })
    }

    /// A stored colour as light.
    fn light(&self, own: f64) -> f64 {
        of_table(&self.lights, own)
    }

    /// The colour that the island has there; None: it has no page there.
    fn tint(&self, place: [f64; 2]) -> Option<[f64; 3]> {
        let wide = self.land.page_wide;
        let inside = |at: &[f64; 2]| [0, 1].map(|axis| (place[axis] - at[axis]) / wide);
        let (at, page) = self
            .tints
            .iter()
            .find(|own| inside(&own.0).iter().all(|own| (0.0..1.0).contains(own)))?;
        // A page ends at its edge: what is beyond is another one.
        let half = 0.5 / page.across as f64;
        let [u, v] = inside(at).map(|own| own.clamp(half, 1.0 - half));
        let [red, green, blue, _] = page.between(u, v);
        Some(self.rules.tint([red, green, blue], |own| self.light(own)))
    }

    /// At that *place* of the island, in metres.
    fn paints(&self, place: [f64; 2]) -> Painted {
        let base = self.rules.base.unwrap_or(0.0);
        let mut own = Painted { color: [base; 3], ends: [1.0, 1.0], ..Painted::default() };
        let mix = |from: &mut f64, to: f64, share: f64| *from += (to - *from) * share;
        let there = self.land.may_be(place);
        let weights = self.rules.weights(self.land.away(place));
        for Own { paint, pictures } in
            self.all.iter().filter(|own| there >> own.paint.number & 1 == 1)
        {
            let coverage = self.rules.coverage(&weights, self.land.around(paint.number, place));
            if coverage < self.rules.least {
                continue;
            }
            // Seen from above the pictures run with x and against z.
            let [u, v] = [place[0] / paint.repeats, -place[1] / paint.repeats];
            let of =
                |number: usize| pictures[number].as_ref().map(|own: &Pixels| own.between(u, v));
            let [red, green, blue, alpha] = of(0).unwrap_or_default();
            let grit = paint.grit.map_or(1.0, |[direction, threshold]| {
                let own = 1.0 - (direction - 1.0).abs().clamp(0.0, 1.0);
                (own + threshold).clamp(0.0, 1.0).powf(self.rules.grit)
            });
            let share = self.rules.blend(alpha, coverage, paint.sharpness) * grit;
            [red, green, blue]
                .iter()
                .zip(&mut own.color)
                .for_each(|(to, from)| mix(from, *to, share));
            mix(&mut own.gloss, of(2).map_or(0.0, |own| own[0]), share);
            mix(&mut own.ends[0], alpha, share);
            mix(&mut own.ends[1], paint.sharpness, share);
            let height = of(1).map_or(0.0, |own| own[0]);
            let height = match self.rules.height {
                Some(high) => high * height,
                None => paint.heights[0] + (paint.heights[1] - paint.heights[0]) * height,
            };
            if paint.adds {
                own.height += height * share;
            } else {
                mix(&mut own.height, height, share);
            }
            if self.rules.which == Which::Anno1800 {
                let [x, y, ..] = of(3).unwrap_or([0.5; 4]);
                own.slopes
                    .iter_mut()
                    .zip([x, y])
                    .for_each(|(from, to)| mix(from, to * 2.0 - 1.0, share));
            }
        }
        let light = own.color.map(|own| self.light(own));
        let tint = self.tint(place).unwrap_or([1.0; 3]);
        own.color = [0, 1, 2].map(|at| (light[at] * tint[at]).clamp(0.0, 1.0));
        own
    }
}

fn unit([x, y]: [f64; 2], up: f64) -> [f64; 2] {
    let long = (x * x + y * y + up * up).sqrt().max(1e-9);
    [x / long, y / long]
}

/// The *side* times *side* pixels of the picture of the colours, with the alpha of the ground there, and of that of the
/// shape: normals in red and green, the gloss in the alpha, and in blue how sharply it ends, as a share of
/// `Baker::sharpest`. *inside*: only that part is needed.
fn baked(baker: &Baker, inside: Option<&Inside>, side: usize) -> [Vec<u8>; 2] {
    let Baker { sharpest, square: Square { start, wide }, .. } = *baker;
    let pixel = wide / side as f64;
    // Light is a power of what is stored: the table back holds the bytes over the root, as dark colours lie close.
    let gamma = baker.light(0.5).log(0.5);
    let stored: Vec<f64> =
        (0..=LIGHTS).map(|own| (own as f64 / LIGHTS as f64).powf(2.0 / gamma)).collect();
    let byte = |own: f64| (own.clamp(0.0, 1.0) * 255.0).round() as u8;
    // The rows of a picture on the ground go against z.
    let place =
        |x: i64, row: i64| [(x as f64 + 0.5) * pixel, (side as f64 - row as f64 - 0.5) * pixel];
    let paints = |x: i64, row: i64| {
        let [x, z] = place(x, row);
        baker.paints([start[0] + x, start[1] + z])
    };
    let row_of = |row: usize,
                  three: &mut VecDeque<Vec<Painted>>,
                  colors: &mut [u8],
                  shapes: &mut [u8]| {
        let is_in = |x: i64, row: i64| {
            let own = place(x, row);
            inside
                .map_or(1.0, |inside| inside.at([0, 1].map(|axis| own[axis] + inside.start[axis])))
        };
        let any = |own: i64| (0..side as i64).any(|x| is_in(x, own) > 0.0);
        if !any(row as i64) {
            shapes.as_chunks_mut::<4>().0.iter_mut().for_each(|own| *own = [128, 128, 0, 0]);
            three.clear();
            return;
        }
        // What nobody sees is not painted, but what lies beside a seen pixel is: its height gives the slope there.
        let of = |row: i64| -> Vec<Painted> {
            let seen =
                |x: i64| (-1..=1).any(|by| is_in(x + by, row) > 0.0 || is_in(x, row + by) > 0.0);
            let one = |x: i64| if seen(x) { paints(x, row) } else { Painted::default() };
            (-1..=side as i64).map(one).collect()
        };
        // The row before, this one and the next: two of them are those of the row above.
        if three.is_empty() {
            three.extend([of(row as i64 - 1), of(row as i64)]);
        } else {
            three.pop_front();
        }
        three.push_back(of(row as i64 + 1));
        let [before, mine, next] = [&three[0], &three[1], &three[2]];
        for x in 0..side {
            let own = &mine[x + 1];
            let [red, green, blue] = own.color.map(|own| byte(of_table(&stored, own.sqrt())));
            colors[4 * x..][..4].copy_from_slice(&[red, green, blue, byte(own.ends[0])]);
            // The normal leans away from what rises, along the rows and down them, as the shipped ones do (the test).
            let further = [mine[x + 2].height, next[x + 1].height];
            let [a, b] = match baker.rules.which {
                Which::Anno117 => unit(further.map(|to| (own.height - to) / pixel), 1.0),
                Which::Anno1800 => {
                    let back = [mine[x].height, before[x + 1].height];
                    let bump = [0, 1].map(|axis| (back[axis] - further[axis]) / (2.0 * pixel));
                    let ([a, b], [x, y]) = (unit(bump, 1.0), own.slopes);
                    let up = |[x, y]: [f64; 2]| (1.0 - x * x - y * y).max(0.0).sqrt();
                    unit([a + x, b + y], up([a, b]) * up([x, y]))
                }
            };
            let [a, b] = [a, b].map(|own| byte(own * 0.5 + 0.5));
            shapes[4 * x..][..4].copy_from_slice(&[
                a,
                b,
                byte(own.ends[1] / sharpest),
                byte(own.gloss),
            ]);
        }
    };
    let mut found = [vec![0; side * side * 4], vec![0; side * side * 4]];
    let [colors, shapes] = &mut found;
    let band = side * 4 * ROWS;
    let next =
        std::sync::Mutex::new(colors.chunks_mut(band).zip(shapes.chunks_mut(band)).enumerate());
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..cores {
            scope.spawn(|| {
                loop {
                    let own = next.lock().unwrap_or_else(|own| own.into_inner()).next();
                    let Some((band, (colors, shapes))) = own else { break };
                    let rows = colors.chunks_mut(side * 4).zip(shapes.chunks_mut(side * 4));
                    let mut three = VecDeque::new();
                    for (row, (colors, shapes)) in rows.enumerate() {
                        row_of(band * ROWS + row, &mut three, colors, shapes);
                    }
                }
            });
        }
    });
    found
}

/// The material of a picture that the games paint into the ground, with these two.
fn painted(game: &Game) -> Result<Material, String> {
    let entry = Node::read("<Config><Type>Terrain-Baked</Type></Config>");
    let entry = entry.children.first().ok_or("a picture on the ground")?;
    let own =
        material::of_decal(entry, "", game).ok_or("how the game draws a picture on the ground")?;
    let mut own = Material {
        name: COLOR.into(),
        diffuse: Some(COLOR.into()),
        normal: Some(SHAPE.into()),
        missing: Vec::new(),
        zeros: Zeros::default(),
        alpha: Alpha::Blend,
        is_plain: false,
        ..own
    };
    own.origin.is_ground = true;
    Ok(own)
}

/// A square of the ground of a region, painted whole.
pub struct Piece {
    land: Arc<Result<Land, String>>,
    /// Where it begins on the island.
    start: [f64; 2],
    rules: LandRules,
    wide: f64,
    side: usize,
    sharpest: f64,
    /// As `baked` makes them.
    colors: Vec<u8>,
    shapes: Vec<u8>,
}

impl Piece {
    /// The middle of that *land*, *wide* metres. *inside*: only that part is needed.
    fn of(
        game: &Game,
        (region, own): (&str, &Arc<Result<Land, String>>),
        wide: f64,
        inside: Option<&Inside>,
    ) -> Result<Self, String> {
        let begins = std::time::Instant::now();
        let land = Result::as_ref(own)?;
        // As `Land::of` lays a piece into the middle of a broad one.
        let start = land.start.map(|own| own + ((land.wide - wide) / 2.0).floor());
        let side = ((wide * FINEST as f64) as usize).min(WIDEST);
        let baker = Baker::new(game, land, Square { start, wide }, side as f64 / wide)?;
        let opened = begins.elapsed().as_millis();
        let [colors, shapes] = baked(&baker, inside, side);
        crate::journal::tells(&format!(
            "the ground of {region}: {wide} m of {} from {:?} on, {} materials, {side} pixels, {opened} ms for its pictures, {} in all",
            land.island,
            start,
            baker.all.len(),
            begins.elapsed().as_millis()
        ));
        Ok(Self {
            land: Arc::clone(own),
            start,
            rules: baker.rules,
            wide,
            side,
            sharpest: baker.sharpest,
            colors,
            shapes,
        })
    }

    /// The square that *inside* covers, *wide* metres, ending as that says. *from*: where that begins in the piece, in
    /// metres, x and z.
    fn cut(&self, game: &Game, inside: &Inside, wide: f64, from: [f64; 2]) -> Result<Laid, String> {
        let fine = self.side as f64 / self.wide;
        let side = ((wide * fine).round() as usize).min(self.side);
        let across = side * 4;
        let [left, low] = from.map(|own| ((own * fine).round() as usize).min(self.side - side));
        let above = self.side - side - low; // its rows go against z
        let mut found = [&self.colors, &self.shapes].map(|own| {
            let row = |row: usize| ((above + row) * self.side + left) * 4;
            (0..side)
                .flat_map(|own_row| &own[row(own_row)..][..across])
                .copied()
                .collect::<Vec<u8>>()
        });
        let [colors, shapes] = &mut found;
        let pixel = wide / side as f64;
        let ends = |at: usize, color: &mut [u8; 4], shape: &mut [u8; 4]| {
            // The rows of a picture on the ground go against z.
            let place = [at % side, side - 1 - at / side].map(|own| (own as f64 + 0.5) * pixel);
            let left = inside.at([0, 1].map(|axis| place[axis] + inside.start[axis]));
            let [alpha, sharp] = [color[3], shape[2]].map(|own| f64::from(own) / 255.0);
            let ends = (left + self.rules.blend(alpha, left, sharp * self.sharpest)) / 2.0;
            color[3] = if left > 0.0 { (ends.clamp(0.0, 1.0) * 255.0).round() as u8 } else { 0 };
            shape[2] = 0; // no glow
        };
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let part = (side * side).div_ceil(cores).max(1);
        let (colors, shapes) = (colors.as_chunks_mut::<4>().0, shapes.as_chunks_mut::<4>().0);
        std::thread::scope(|scope| {
            for (number, own) in colors.chunks_mut(part).zip(shapes.chunks_mut(part)).enumerate() {
                let ends = &ends;
                scope.spawn(move || {
                    for (at, (color, shape)) in own.0.iter_mut().zip(own.1).enumerate() {
                        ends(number * part + at, color, shape);
                    }
                });
            }
        });
        let half = wide / 2.0;
        let place = Place {
            position: [inside.start[0] + half, 0.0, inside.start[1] + half],
            scale: [half, 1.0, half],
            ..Place::default()
        };
        let pictures = [COLOR, SHAPE].map(str::to_owned).into_iter();
        let pictures =
            pictures.zip(found.map(|own| as_file(side as u32, side as u32, &own))).collect();
        // The lines end over a tile before it begins.
        let near = |[x, z]: [f64; 2]| {
            (-1..=1).flat_map(move |a| {
                (-1..=1).map(move |b| [x + f64::from(a) / 2.0, z + f64::from(b) / 2.0])
            })
        };
        let is_there =
            |place: [f64; 2]| f64::from(u8::from(near(place).any(|own| inside.at(own) > 0.02)));
        let low = inside.start.map(|own| own.floor() - 1.0);
        let cover = Cover::of(low, [wide.ceil() + 3.0; 2], is_there);
        let middle = [0, 1].map(|axis| self.start[axis] + from[axis] - inside.start[axis]);
        let island = (Arc::clone(&self.land), middle);
        Ok(Laid {
            place,
            material: painted(game)?,
            cover,
            pictures,
            island,
            plants: Vec::new(),
            streets: Vec::new(),
        })
    }
}

/// What was made last: the same ground is there at once when it is wanted again.
#[derive(Default)]
pub struct Pieces {
    candidates: Kept<String, Vec<String>, REGIONS>,
    areas: Kept<String, anno_files::build_area_1800::Areas>,
    moved: Kept<(String, [u64; 2], u64), Piece>,
    /// By their regions, and how wide they were asked for. Err: no island there has so much, which is not looked for
    /// again either.
    lands: Kept<(String, bool, u64), Result<Land, String>, REGIONS>,
    /// By the same.
    whole: Kept<(String, bool, u64), Piece>,
    /// The grounds of single buildings, by the region, the tiles and the rim.
    laid: Kept<(String, bool, Vec<u64>), Laid>,
}

/// So many of each are kept: 52 MB for a piece of `KEPT`, 134 MB for one of a scene, about 47 MB for a ground of 19
/// metres.
const MOST: usize = 2;
/// Of the lands: one for each region of a game, looked for before the first object of it is opened.
const REGIONS: usize = 6;

/// The last `MANY` of something, the newest first.
struct Kept<K, T, const MANY: usize = MOST>(Mutex<Newest<K, T>>);

/// Each with its key.
type Newest<K, T> = VecDeque<(K, Making<T>)>;

/// What is being made, or is: who wants the same waits for it, and who wants another does not.
type Making<T> = Arc<OnceLock<Result<Arc<T>, String>>>;

impl<K, T, const MANY: usize> Default for Kept<K, T, MANY> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<K: PartialEq, T, const MANY: usize> Kept<K, T, MANY> {
    /// The one with that *key*, made if it is not there. Who wants the same meanwhile waits for it.
    fn get(&self, key: K, make: impl FnOnce() -> Result<T, String>) -> Result<Arc<T>, String> {
        let making = {
            let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            let own = all.iter().position(|own| own.0 == key).and_then(|at| all.remove(at));
            let own = own.unwrap_or_else(|| (key, Making::default()));
            let making = Arc::clone(&own.1);
            all.push_front(own);
            all.truncate(MANY);
            making
        };
        making.get_or_init(|| make().map(Arc::new)).clone()
    }
}

fn report_tint_gaps(region: &str, own: &Result<Land, String>) {
    if let Some((count, first)) = own.as_ref().ok().and_then(|land| land.tint_errors.as_ref()) {
        crate::journal::tells(&format!(
            "NOT FOUND: {count} terrain tint pages for {region}, first {first}"
        ));
    }
}

impl Pieces {
    /// Get the ground of that *region* ready before an object is opened: its land and, for the `MOST` that come
    /// first, *number* by number, the painted piece too. Those are the two long parts of making it.
    pub fn gets_ready(
        &self,
        game: &Game,
        (number, region): (usize, &str),
        is_of: impl Fn(&str) -> bool,
    ) {
        // What is not there is told with the first object that wants it.
        let choice = (region, other_island());
        if number < MOST {
            let _ = self.piece(game, choice, KEPT, is_of);
        } else {
            let _ = self.land(game, choice, KEPT, is_of);
        }
    }

    /// The painted piece of *wide* metres of that *region*.
    fn piece(
        &self,
        game: &Game,
        (region, other): (&str, bool),
        wide: f64,
        is_of: impl Fn(&str) -> bool,
    ) -> Result<Arc<Piece>, String> {
        self.whole.get((region.to_owned(), other, wide.to_bits()), || {
            let land = self.land(game, (region, other), wide, is_of)?;
            Piece::of(game, (region, &land), wide, None)
        })
    }

    /// The land from whose middle a piece of *wide* metres is painted: for all that fit into it the same one, so that
    /// the islands of the region are looked through once.
    fn land(
        &self,
        game: &Game,
        (region, other): (&str, bool),
        wide: f64,
        is_of: impl Fn(&str) -> bool,
    ) -> Result<Arc<Result<Land, String>>, String> {
        let get = |wide: f64| {
            let begins = std::time::Instant::now();
            self.lands.get((region.to_owned(), other, wide.to_bits()), || {
                let own = Land::selected(game, region, wide, &is_of, usize::from(other));
                report_tint_gaps(region, &own);
                let island = own.as_ref().map_or_else(String::as_str, |own| &own.island);
                let took = begins.elapsed().as_millis();
                crate::journal::tells(&format!(
                    "the land of {region}, {wide} m: {island}, looked for in {took} ms"
                ));
                Ok(own)
            })
        };
        let broad = get(wide.max(OF_SCENE))?;
        // No island of the region may have dry land that broad.
        if broad.is_err() && wide < OF_SCENE { get(wide) } else { Ok(broad) }
    }
}

/// The ground under these *tiles* in a *region*, with that *rim*. *is_of*: whether the path of a map names it.
/// Err: what was NOT FOUND.
pub fn laid(
    game: &Game,
    pieces: &Pieces,
    region: &str,
    under: (&[Tile], Rim),
    whose: Whose,
    is_of: impl Fn(&str) -> bool,
) -> Result<Laid, String> {
    let other = other_island();
    let choice = if other { "alternate" } else { "default" };
    let laid = laid_for(game, pieces, (region, other), under, whose, is_of)
        .map_err(|why| format!("{choice} ground of {region}: {why}"))?;
    let land = Result::as_ref(&laid.island.0)?;
    crate::journal::tells(&format!(
        "{choice} ground of {region}: {} from {:?}, {} m, model centre {:?}",
        land.island, land.start, land.wide, laid.island.1
    ));
    Ok(laid)
}

fn laid_for(
    game: &Game,
    pieces: &Pieces,
    (region, other): (&str, bool),
    (tiles, rim): (&[Tile], Rim),
    whose: Whose,
    is_of: impl Fn(&str) -> bool,
) -> Result<Laid, String> {
    let end = |axis: usize, pick: fn(f64, f64) -> f64| {
        tiles.iter().map(|own| own.middle[axis]).reduce(pick)
    };
    let ends = [0, 1].map(|axis| Some([end(axis, f64::min)? - 0.5, end(axis, f64::max)? + 0.5]));
    let [Some(across), Some(along)] = ends else { return Err("the tiles of the area".into()) };
    let beyond = rim.beyond();
    let wide = (across[1] - across[0]).max(along[1] - along[0]) + 2.0 * beyond;
    let start = [across[0] - beyond, along[0] - beyond];
    let inside = Inside::of(tiles, rim, start, wide);
    // The middle of a piece lies where the middle of the building or of the scene does.
    let far = start.iter().map(|own| own.abs().max((own + wide).abs())).fold(0.0, f64::max);
    let of_kept = |mut whole: f64| {
        while 2.0 * far > whole {
            whole *= 2.0;
        }
        if let Whose::Chain(plots) = whose {
            let source = pieces.land(game, (region, other), whole, &is_of)?;
            let square = Square { start, wide };
            let moved = match source.as_ref() {
                Ok(land) => chain::translated(game, pieces, land, square, plots)?
                    .map(|at| (land.island.clone(), at)),
                Err(why) => {
                    crate::journal::tells(&format!(
                        "NOT FOUND: {why}; checking the actual chain crop"
                    ));
                    let first = if other {
                        Some(pieces.land(game, (region, false), whole, &is_of)?)
                    } else {
                        None
                    };
                    let primary = first
                        .as_deref()
                        .and_then(|own| own.as_ref().ok())
                        .map(|own| own.island.as_str());
                    Some(chain::without_square(
                        game, pieces, region, other, primary, square, plots,
                    )?)
                }
            };
            if let Some((island, at)) = moved {
                let key = (island.clone(), at.map(f64::to_bits), wide.to_bits());
                let piece = pieces.moved.get(key, || {
                    let moved = Arc::new(Land::island_1800(game, &island, at, wide));
                    report_tint_gaps(region, &moved);
                    Piece::of(game, (region, &moved), wide, None)
                })?;
                return piece.cut(game, &inside, wide, [0.0; 2]);
            }
        }
        let from = start.map(|own| own + whole / 2.0);
        pieces.piece(game, (region, other), whole, &is_of)?.cut(game, &inside, wide, from)
    };
    if whose != Whose::Own {
        return of_kept(OF_SCENE);
    }
    let bits = |own: &Tile| {
        let quarters = own.quarters.iter().fold(0, |all, own| all << 1 | u64::from(*own));
        [own.middle[0].to_bits(), own.middle[1].to_bits(), quarters]
    };
    let rim = [rim.grown, rim.half].map(f64::to_bits);
    let key = rim.into_iter().chain(tiles.iter().flat_map(bits)).collect();
    let own = pieces.laid.get((region.to_owned(), other, key), || {
        if 2.0 * far <= KEPT {
            return of_kept(KEPT);
        }
        let land = pieces.land(game, (region, other), wide, &is_of)?;
        Piece::of(game, (region, &land), wide, Some(&inside))?.cut(game, &inside, wide, [0.0; 2])
    })?;
    Ok(Laid::clone(&own))
}

/// Where no small plants are.
#[derive(Clone, Copy)]
pub struct Bare<'a> {
    /// Something stands there.
    pub is_built: &'a dyn Fn([f64; 2]) -> bool,
    /// A building keeps them off its surroundings (`Area::hides_grass`). Who reaches in from beside it stays, as far as the
    /// share of its tiles that is free allows.
    pub is_hidden: &'a dyn Fn([f64; 2]) -> bool,
}

impl Laid {
    #[cfg(test)]
    pub(crate) fn sample(&self) -> (&Land, [f64; 2]) {
        (self.island.0.as_ref().as_ref().unwrap(), self.island.1)
    }

    /// Strew its small plants, as `plants` says.
    pub fn grows(&mut self, game: &Game, under: (&[Tile], Rim), trees: &[Mount], bare: Bare) {
        self.plants = plants(game, self, under, trees, bare)
            .inspect_err(|why| {
                crate::journal::tells(&format!("NOT FOUND, no small plants: {why}"));
            })
            .unwrap_or_default();
    }
}

/// How far a file of the game reaches to each side of its middle, x, y and z; nothing where that is not known. A .cfg says it
/// itself, of a .prp the corners of its mesh do.
fn half(game: &Game, file: &str) -> [f64; 3] {
    let of_mesh = || {
        let root = Node::read(&String::from_utf8_lossy(&game.bytes(file).ok()?));
        let mesh = root.find("meshfilename")?.text.replace('\\', "/").to_lowercase();
        let mesh = rdm::read(&game.bytes(&mesh).ok()?, false).ok()?;
        let corners = || mesh.meshes.iter().flat_map(|own| &own.positions);
        Some([f32::min, f32::max].map(|pick| {
            [0, 1, 2].map(|axis| corners().map(|own| own[axis]).reduce(pick).unwrap_or(0.0).into())
        }))
    };
    let own = if file.ends_with(".prp") { of_mesh() } else { own_box(game, file) };
    let [low, high] = own.unwrap_or_default();
    [0, 1, 2].map(|axis: usize| (high[axis] - low[axis]) / 2.0)
}

/// What the game strews over that ground: on these *tiles* and as far round them as the *rim* says, beside these *trees*
/// and not where something is built. The rules: `anno_files::small_plants`.
/// OURS: the island begins at 0 of the map, for the grid of the plants goes by the places on that.
fn plants(
    game: &Game,
    laid: &Laid,
    (tiles, rim): (&[Tile], Rim),
    trees: &[Mount],
    Bare { is_built, is_hidden }: Bare,
) -> Result<Vec<Mount>, String> {
    let begins = std::time::Instant::now();
    let (land, middle) = &laid.island;
    let land = Result::as_ref(land)?;
    let name = land.plants.as_ref().ok_or("the set of small plants of the island")?;
    let own = SmallPlants::read(game, name)?;
    let here = |at: [f64; 2]| [at[0] - middle[0], at[1] - middle[1]];
    let halves = RefCell::new(HashMap::new());
    let half = |file: &str| {
        *halves.borrow_mut().entry(file.to_owned()).or_insert_with(|| half(game, file))
    };
    let tree = |one: &Mount| {
        let ([x, y, z], [_, turn, _, whole]) = (half(&one.cfg), one.place.rotation);
        let (sin, cos) = (2.0 * turn * whole, whole * whole - turn * turn);
        let ([a, high, b], [px, _, pz]) = (one.place.scale, one.place.position);
        let (x, z) = (x * a, z * b);
        let wide = (x * cos.abs() + z * sin.abs()).max(x * sin.abs() + z * cos.abs());
        let is_tall = y * high >= own.least_tree;
        is_tall.then_some(Tree { at: [px + middle[0], pz + middle[1]], wide })
    };
    let trees: Vec<Tree> = trees.iter().filter_map(tree).collect();
    // The tiles are found by their corner.
    let there: HashSet<[i64; 2]> =
        tiles.iter().map(|own| own.middle.map(|own| (own * 2.0).round() as i64)).collect();
    let round = rim.grown.ceil() as i64;
    let odd = tiles
        .first()
        .map_or([0; 2], |own| own.middle.map(|own| ((own * 2.0).round() as i64).rem_euclid(2)));
    let is_there = |at: [f64; 2]| {
        let tile = [0, 1].map(|axis| {
            let half = odd[axis] as f64 / 2.0;
            2 * (at[axis] - half).round() as i64 + odd[axis]
        });
        let near = (-round..=round).flat_map(|x| (-round..=round).map(move |z| [x, z]));
        near.filter(|[x, z]| ((x * x + z * z) as f64).sqrt() <= rim.grown.max(0.5))
            .any(|[x, z]| there.contains(&[tile[0] + 2 * x, tile[1] + 2 * z]))
    };
    let ground = |at: [f64; 2]| {
        let place = here(at);
        (is_there(place) && !is_built(place)).then(|| land.ground(at))
    };
    let is_free = |tile: [i32; 2]| {
        let place = here(tile.map(|own| f64::from(own) + 0.5));
        !is_built(place) && !is_hidden(place)
    };
    let reaches = |file: &str| half(file).iter().map(|own| own * own).sum::<f64>().sqrt();
    let end = |axis: usize, pick: fn(f64, f64) -> f64| {
        tiles.iter().map(|own| own.middle[axis]).reduce(pick).unwrap_or_default() + middle[axis]
    };
    let beyond = rim.grown + 0.5;
    let low = [0, 1].map(|axis| end(axis, f64::min) - beyond);
    let high = [0, 1].map(|axis| end(axis, f64::max) + beyond);
    let around = Around { trees: &trees, ground: &ground, is_free: &is_free, reaches: &reaches };
    let found = own.strewn(low, high, &around);
    let mount = |own: &Plant| {
        let mut place = own.place;
        place.position[0] -= middle[0];
        place.position[2] -= middle[1];
        Mount { cfg: own.file.to_owned(), place, joint: None, label: "small plants".into() }
    };
    let mut kinds = BTreeMap::new();
    for own in tiles {
        let at = [0, 1].map(|axis| own.middle[axis] + middle[axis]);
        *kinds.entry(land.ground(at)).or_insert(0) += 1;
    }
    crate::journal::tells(&format!(
        "{}; {} of them beside {} trees, in {} ms; tiles by their GroundType: {kinds:?}",
        own.told(),
        found.len(),
        trees.len(),
        begins.elapsed().as_millis()
    ));
    let mut found: Vec<Mount> = found.iter().map(mount).collect();
    if game.which == Which::Anno1800 {
        let is_there = |at: [f64; 2]| ground(at).is_some() && !is_hidden(here(at));
        match of_the_island(game, land, *middle, is_there) {
            Ok(own) => found.extend(own),
            Err(why) => crate::journal::tells(&format!("NOT FOUND: {why}")),
        }
    }
    Ok(found)
}

/// The grass that the island has in its own files (Anno 1800, `island_grass`). The game leaves out what stands on a tile
/// that is built on or kept free (0x141ddf8f1 to 0x141ddf9c7: three grids with a bit for each tile): *is_there*.
fn of_the_island(
    game: &Game,
    land: &Land,
    middle: [f64; 2],
    is_there: impl Fn([f64; 2]) -> bool,
) -> Result<Vec<Mount>, String> {
    let begins = std::time::Instant::now();
    let mut found = Vec::new();
    for kind in island_grass::of(game, &land.island, land.start, land.wide)? {
        for own in kind.plants.iter().filter(|own| is_there(own.at)) {
            let (sin, cos) = (own.turn / 2.0).sin_cos();
            let place = Place {
                position: [own.at[0] - middle[0], 0.0, own.at[1] - middle[1]],
                rotation: [0.0, sin, 0.0, cos],
                scale: [1.0, own.height, 1.0],
            };
            let label = "plants of the island".into();
            found.push(Mount { cfg: kind.file.clone(), place, joint: None, label });
        }
    }
    let took = begins.elapsed().as_millis();
    let many = found.len();
    crate::journal::tells(&format!("{many} plants of the island's own files, in {took} ms"));
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn surface(tris: &[anno_files::land::mesh::Triangle], [x, _, z]: [f64; 3]) -> Vec<f64> {
        let mut heights = Vec::new();
        for tri in tris {
            let [a, b, c] = tri.corners.map(|v| v.position);
            let cross =
                |p: [f64; 3], q: [f64; 3]| (p[0] - x) * (q[2] - z) - (p[2] - z) * (q[0] - x);
            let weights = [cross(b, c), cross(c, a), cross(a, b)];
            let sum = weights.iter().sum::<f64>();
            if sum != 0. && weights.iter().all(|w| w / sum >= 0.) {
                let y = (weights[0] * a[1] + weights[1] * b[1] + weights[2] * c[1]) / sum;
                heights.push(y);
            }
        }
        heights
    }

    /// Compare authored control points, without assigning ore or snapping a live building.
    #[test]
    #[ignore = "reads two installed islands: ANNO_1800"]
    fn installed_gallery_paths_and_terrain() {
        use anno_files::island_slots_1800::{self, Site, WorkAreas};
        use anno_files::{cfg, land::mesh, markers::Markers, modules};

        let game = Game::open(std::env::var("ANNO_1800").unwrap().as_ref()).unwrap();
        let work = WorkAreas::read(&game).unwrap();
        let dummy = |guid, key: &str| {
            let looks = modules::pieces(&game, guid).unwrap();
            let mut positions = looks[0].files.iter().map(|name| {
                let marks = Markers::read(name, &game);
                marks.boxes.iter().find(|b| b.name == key).unwrap().place
            });
            let at = positions.next().unwrap();
            assert!(positions.all(|other| other == at));
            at
        };
        let world = |site: &Site, local| {
            let rotation = cfg::unit(site.orientation.unwrap().map(f64::from));
            let delta = cfg::rotated(rotation, local);
            [0, 1, 2].map(|i| f64::from(site.position[i]) + delta[i])
        };
        let gap = |a: [f64; 3], b: [f32; 3]| {
            (0..3).map(|i| (a[i] - f64::from(b[i])).powi(2)).sum::<f64>().sqrt()
        };
        let ground = dummy(1000029, "mining_ground");
        let pairs = [(1010304, 1010542), (1010305, 1010543)].map(|(building, gallery)| {
            (building, dummy(building, "mining_ground"), dummy(gallery, "mining_mountain"))
        });
        for (name, group, start, pages, counts) in [
            ("moderate_l_08", "New Group 1", [160., 192.], &[1][..], [17, 16]),
            ("moderate_l_11", "MS01", [112., 176.], &[0, 1][..], [12, 12]),
        ] {
            let island = format!("data/sessions/islands/pool/moderate/{name}/{name}.a7m");
            let map = island_slots_1800::read(&game, &island).unwrap();
            let group = map.groups.iter().find(|g| g.name == group.as_bytes()).unwrap();
            let mut tris = Vec::new();
            for &x in pages {
                let page = mesh::Page::read_1800(&game, &island, 2, [x, 1]).unwrap();
                tris.extend(page.crop(start, start.map(|v| v + 32.)).unwrap());
            }
            let land = Land::island_1800(&game, &island, start, 32.).unwrap();
            for ((building, mine, gallery), expected) in pairs.into_iter().zip(counts) {
                let mut count = 0;
                let mut selected = 0;
                let mut worst = [0.0_f64; 3];
                for dep in map.sites.iter().filter(|s| s.guid == 1000029) {
                    let Some(site) = work.candidate(&map, dep.id, building).unwrap() else {
                        continue;
                    };
                    let curve = &site.path.as_ref().unwrap().curve;
                    let end = curve.last().unwrap().p;
                    let errors = [
                        gap(world(site, gallery), curve[0].p),
                        gap(world(dep, ground), end),
                        gap(world(dep, mine), end),
                    ];
                    worst = [0, 1, 2].map(|i| worst[i].max(errors[i]));
                    // Compare at the precision of saved single-precision island coordinates.
                    let scale = dep.position.into_iter().chain(site.position).fold(0., f32::max);
                    let precision = f64::from(f32::EPSILON) * f64::from(scale);
                    assert!(errors[0] <= precision && errors[1] <= precision);
                    assert_eq!(errors[2] <= precision, mine == ground);
                    count += 1;
                    if !group.ids.contains(&dep.id) {
                        continue;
                    }
                    selected += 1;
                    println!("{name} {building} {} triangles, {} knots", tris.len(), curve.len());
                    for p in
                        [dep.position, site.position].into_iter().chain(curve.iter().map(|k| k.p))
                    {
                        let at = p.map(f64::from);
                        let heights = surface(&tris, at);
                        assert!(!heights.is_empty() && land.may_be([at[0], at[2]]) != 0);
                        println!("{p:?} surface {heights:?}");
                    }
                }
                assert_eq!((count, selected), (expected, 1));
                println!("{name} {building} {count} max gallery, deposit, building {worst:?}");
            }
        }
    }

    /// Test an explicit crop and node, independent of the level a live session selects.
    /// Marker models are inspected separately, never inserted as occupied buildings.
    #[test]
    #[ignore = "needs the game: ANNO_1800"]
    fn installed_mine_inputs_share_the_same_island_frame() {
        use crate::model::Model;
        use anno_files::{cfg, holes, island_slots_1800, land::mesh, modules};

        let folder = std::env::var("ANNO_1800").unwrap();
        let game = Game::open(folder.as_ref()).unwrap();
        let island = "data/sessions/islands/pool/moderate/moderate_l_08/moderate_l_08.a7m";
        let saved = island_slots_1800::read(&game, island).unwrap();
        let group = saved.groups.iter().find(|g| g.name == b"New Group 1").unwrap();
        let sites: Vec<_> =
            group.ids.iter().map(|id| saved.sites.iter().find(|s| s.id == *id).unwrap()).collect();
        assert_eq!(sites.len(), 3);
        let mine = sites.iter().find(|s| s.guid == 1000029).unwrap();
        assert!(mine.variation.is_none());
        let origin = mine.position.map(f64::from);
        let local = |p: [f64; 3]| [0, 1, 2].map(|i| p[i] - origin[i]);
        let start = [160., 192.];
        let wide = 32.;
        let end = start.map(|x| x + wide);
        let land = Land::island_1800(&game, island, start, wide).unwrap();
        let square = Square { start, wide };
        let baker = Baker::new(&game, &land, square, FINEST as f64).unwrap();
        let page = mesh::Page::read_1800(&game, island, 2, [1, 1]).unwrap();
        let tris = page.crop(start, end).unwrap();
        let grass = island_grass::of(&game, island, start, wide).unwrap();
        assert_eq!(grass.iter().map(|kind| kind.plants.len()).sum::<usize>(), 15);
        let mut colors = HashSet::new();
        for corner in tris.iter().flat_map(|t| t.corners) {
            let [x, _, z] = corner.position;
            let at = [x, z];
            assert!(land.may_be(at) != 0 && baker.tint(at).is_some());
            let paint = baker.paints(at);
            assert!(paint.color.iter().all(|v| v.is_finite()) && paint.height.is_finite());
            colors.insert(paint.color.map(f64::to_bits));
        }
        assert!(colors.len() > 1);
        println!(
            "{} triangles, {} paints, {} vertex colours",
            tris.len(),
            baker.all.len(),
            colors.len()
        );
        let mut cuts = Vec::new();
        for site in sites {
            let offset = local(site.position.map(f64::from));
            let rotation = cfg::unit(site.orientation.unwrap().map(f64::from));
            let direction = f64::from(site.direction.unwrap());
            let [dx, _, dz] = cfg::rotated(rotation, [1., 0., 0.]);
            assert!((dx - direction.cos()).abs() < 1e-6);
            assert!((dz - direction.sin()).abs() < 1e-6);
            // A rigid coordinate frame only. No inferred scale or variation for the hidden markers.
            assert!(site.scale.is_none());
            let frame = Place { position: offset, rotation, ..Place::default() };
            let heights = surface(&tris, site.position.map(f64::from));
            assert!(!heights.is_empty());
            println!("{} local {offset:?}, page surface y {heights:?}", site.guid);
            let assets = modules::pieces(&game, site.guid).unwrap();
            for cfg in &assets[0].files {
                let model = Model::of(&game, cfg, &Default::default()).unwrap();
                assert!(!model.runs.is_empty());
                println!("{cfg} runs {} cuts {}", model.runs.len(), model.holes.len());
                cuts.push((site.guid, model.holes.len()));
                if model.holes.is_empty() {
                    continue;
                }
                // Model::cuts already mirrored X. Undo it before applying the saved frame.
                let projected: Vec<_> = model
                    .holes
                    .iter()
                    .map(|tri| {
                        tri.map(|[x, z]| {
                            let mut point = frame;
                            point.then(Place { position: [-x, 0., z], ..Place::default() });
                            let [x, _, z] = point.position;
                            [x, z]
                        })
                    })
                    .collect();
                let half = wide / 2.;
                let patch = Place {
                    position: local([start[0] + half, origin[1], start[1] + half]),
                    scale: [half, 1., half],
                    ..Place::default()
                };
                let left = holes::left_of(&patch.matrix(), 1., &projected);
                if site.guid == 1000253 {
                    // The two mountain triangles stand vertically. Each loses a dimension
                    // in the flat ground projection, so neither can cut this square.
                    assert!(projected.iter().all(|&[a, b, c]| a == b || b == c || a == c));
                    assert!(left.is_none());
                } else {
                    assert!(left.is_some());
                }
            }
        }
        cuts.sort_unstable();
        assert_eq!(cuts, [(100419, 825), (1000029, 0), (1000029, 0), (1000029, 0), (1000253, 2)]);
    }

    #[test]
    #[ignore = "reads the games: ANNO_GAMES"]
    fn ground_choice_survives_edits_and_switches_back() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let region = match game.which {
                Which::Anno1800 => "Moderate",
                Which::Anno117 => "Roman",
            };
            let pieces = Pieces::default();
            let ground = |other, whose, x| {
                let tile = Tile { middle: [x, 0.5], quarters: [true; 4] };
                let laid =
                    laid_for(&game, &pieces, (region, other), (&[tile], OF_PLOT), whose, |_| false)
                        .unwrap();
                let (selected, centre) = laid.island;
                let land = Result::as_ref(&selected).unwrap();
                println!("{region} {other} {whose:?} {} at {centre:?}", land.island);
                (land.island.clone(), centre)
            };
            let first = ground(false, Whose::Own, 0.5);
            let other = ground(true, Whose::Own, 0.5);
            assert_ne!(first.0, other.0);
            assert_eq!(other, ground(true, Whose::Scene, 0.5));
            assert_eq!(other, ground(true, Whose::Scene, -4.5));
            assert_eq!(first, ground(false, Whose::Scene, -4.5));
            assert_eq!(first, ground(false, Whose::Own, 0.5));
        }
    }

    /// Who opens an object while the land of another region is looked for does not wait for that.
    #[test]
    fn who_wants_another_does_not_wait() {
        let kept: Kept<u8, u8> = Kept::default();
        let (begun, told) = std::sync::mpsc::channel();
        let (go, goes) = std::sync::mpsc::channel::<()>();
        std::thread::scope(|scope| {
            let slow = scope.spawn(|| {
                let make = move || {
                    begun.send(()).unwrap();
                    goes.recv().unwrap();
                    Ok(1)
                };
                *kept.get(1, make).unwrap()
            });
            told.recv().unwrap();
            assert_eq!(*kept.get(2, || Ok(2)).unwrap(), 2);
            go.send(()).unwrap();
            assert_eq!(slow.join().unwrap(), 1);
        });
        assert_eq!(*kept.get(1, || Err("made twice".into())).unwrap(), 1);
    }

    /// The normal maps lean away from what rises in the heights beside them: red along a row, green down the rows. So
    /// the slopes that are taken from heights here lean the same way.
    #[test]
    #[ignore = "reads the games: ANNO_GAMES"]
    fn slopes_lean_as_the_normal_maps_do() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let regions = if game.which == Which::Anno1800 {
                ["Moderate", "Colony01"]
            } else {
                ["Roman", "Celtic"]
            };
            for region in regions {
                let land = Land::of(&game, region, 32.0, |_| false).unwrap();
                println!(
                    "{region}: {}, {:?}, {} materials",
                    land.island,
                    land.start,
                    land.paints.len()
                );
                let square = Square { start: land.start, wide: land.wide };
                let baker = Baker::new(&game, &land, square, 128.0).unwrap();
                println!("  the middle: {:?}", baker.tint(land.start.map(|own| own + 16.0)));
                let mut means = Vec::new();
                for own in &baker.all {
                    let [_, Some(height), _, Some(normal)] = &own.pictures else { continue };
                    let mut sums = [[0.0; 3]; 2];
                    let step = 1.0 / height.across as f64;
                    for at in 0..128 * 128 {
                        let [u, v] = [at % 128, at / 128].map(|own| (f64::from(own) + 0.5) / 128.0);
                        let of = |u, v| height.between(u, v)[0];
                        let rises =
                            [of(u + step, v) - of(u - step, v), of(u, v + step) - of(u, v - step)];
                        let lean = normal.between(u, v);
                        for axis in 0..2 {
                            let lean = lean[axis] - 0.5;
                            let own = [rises[axis] * lean, rises[axis] * rises[axis], lean * lean];
                            sums[axis].iter_mut().zip(own).for_each(|(sum, own)| *sum += own);
                        }
                    }
                    let alike = sums.map(|[both, a, b]: [f64; 3]| both / (a * b).sqrt().max(1e-12));
                    println!("  {:?}: {alike:.2?}", own.paint.normal);
                    means.push(alike);
                }
                let mean = [0, 1].map(|axis| {
                    means.iter().map(|own| own[axis]).sum::<f64>() / means.len() as f64
                });
                assert!(mean.iter().all(|own| *own < -0.4), "{region}: {mean:?}");
            }
        }
    }

    #[test]
    fn what_was_made_last_is_not_made_again() {
        let (kept, made) = (Kept::<_, _>::default(), std::cell::Cell::new(0));
        let get = |key: i32| {
            let make = || {
                made.set(made.get() + 1);
                if key < 0 { Err("NOT FOUND".to_string()) } else { Ok(key * 10) }
            };
            kept.get(key, make).map(|own| *own)
        };
        assert_eq!([get(1), get(2), get(1), get(2)], [Ok(10), Ok(20), Ok(10), Ok(20)]);
        assert_eq!(made.get(), 2);
        // The one that was wanted longest ago goes.
        assert_eq!([get(3), get(2), get(1)], [Ok(30), Ok(20), Ok(10)]);
        assert_eq!(made.get(), 4);
        assert!(get(-1).is_err() && get(1) == Ok(10));
    }

    #[test]
    fn the_ground_ends_at_the_edge_of_the_area() {
        let one = |x: i32, z: i32| Tile {
            middle: [f64::from(x) + 0.5, f64::from(z) + 0.5],
            quarters: [true; 4],
        };
        let tiles: Vec<Tile> = (0..64).map(|at| one(at % 8, at / 8)).collect();
        let own = Inside::of(&tiles, OF_AREA, [-2.0, -2.0], 12.0);
        assert!((own.at([4.0, 4.0]) - 1.0).abs() < 1e-6 && own.at([0.5, 4.0]) > 0.95);
        assert!(own.at([-1.6, 4.0]) == 0.0 && own.at([9.6, 4.0]) == 0.0);
        let along = [-1.0, -0.5, 0.0, 0.5].map(|x| own.at([x, 4.0]));
        assert!(along.is_sorted() && along[0] < 0.05 && along[2] > 0.5, "{along:?}");
        // A corner is rounded.
        assert!(own.at([0.0, 0.0]) < own.at([0.0, 4.0]) / 2.0);
        // Under a building alone it goes on past the plot, and is gone at the border of its picture.
        let wide = 1.0 + 2.0 * OF_PLOT.beyond();
        let own = Inside::of(&[one(0, 0)], OF_PLOT, [-OF_PLOT.beyond(); 2], wide);
        assert!(own.at([0.5, 0.5]) > 0.95 && own.at([-1.0, 0.5]) > 0.5);
        assert!(own.shares.iter().take(own.side).all(|own| *own == 0.0));
        // Of a tile with one quarter only that one counts.
        let half = Tile { quarters: [true, false, false, false], ..one(0, 0) };
        let own = Inside::of(&[half], OF_AREA, [-1.0, -1.0], 3.0);
        assert!(own.at([0.9, 0.5]) > 2.0 * own.at([0.1, 0.5]));
    }
}
