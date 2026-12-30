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
use std::collections::VecDeque;

use anno_files::cfg::{Node, Place};
use anno_files::game::{Game, Which};
use anno_files::land::{Land, Paint};
use anno_files::land_rules::LandRules;
use anno_files::material::{self, Alpha, Material};
use anno_files::work_area::Tile;
use anno_files::zeros::Zeros;
use anno_render::unpacked::{Pixels, as_file};

/// Not finer than the games bake it: 512 pixels for the 4 metres of the smallest piece that they draw.
const FINEST: usize = 128;
/// No picture of it is wider.
const WIDEST: usize = 4096;
/// So many metres past the tiles nothing is left of it.
const BEYOND: f64 = 1.5;
/// The line along which it ends is the mean of the tiles over so many metres, taken `ROUNDS` times; so steps vanish.
const EDGE: f64 = 0.5;
const ROUNDS: usize = 3;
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
    /// By the names that the material has.
    pub pictures: Vec<(String, Vec<u8>)>,
}

/// It is painted while the model is read, and sent when it is done; nothing is sent when it was NOT FOUND.
pub type Coming = std::sync::mpsc::Receiver<Laid>;

/// The four pictures of a material, as large as they are needed.
struct Own<'a> {
    paint: &'a Paint,
    pictures: [Option<Pixels>; 4],
}

/// How much of the ground is left at a place: 1 well inside the area, 0 from `BEYOND` its tiles on.
struct Inside {
    start: [f64; 2],
    side: usize,
    shares: Vec<f32>,
}

impl Inside {
    fn of(tiles: &[Tile], start: [f64; 2], wide: f64) -> Self {
        let side = (wide * STEPS as f64).ceil() as usize;
        let mut is_in = vec![0.0_f32; side * side];
        for tile in tiles {
            let begins = [0, 1].map(|axis| (tile.middle[axis] - 0.5 - start[axis]) * STEPS as f64);
            for at in 0..STEPS * STEPS {
                let step = [at % STEPS, at / STEPS];
                let [x, z] = step.map(|own| (own as f64 + 0.5) / STEPS as f64 - 0.5);
                let quarter = match (x.abs() > z.abs(), if x.abs() > z.abs() { x } else { z } > 0.0) {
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
        let half = (EDGE * STEPS as f64) as i64;
        let along = |from: &[f32], step: usize| -> Vec<f32> {
            let mean = |at: usize| {
                let own = if step == 1 { at % side } else { at / side } as i64;
                let near = (own - half).max(0)..=(own + half).min(side as i64 - 1);
                let sum: f32 = near.map(|one| from[(at as i64 + (one - own) * step as i64) as usize]).sum();
                sum / (2 * half + 1) as f32
            };
            (0..from.len()).map(mean).collect()
        };
        let means = (0..ROUNDS).fold(is_in, |own, _| along(&along(&own, 1), side));
        let soft = |mean: &f32| {
            let own = ((mean - ENDS[0]) / (ENDS[1] - ENDS[0])).clamp(0.0, 1.0);
            own * own * (3.0 - 2.0 * own)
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
    fn new(game: &'a Game, land: &'a Land, fine: f64) -> Result<Self, String> {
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
            let own: Vec<_> = land.paints.iter().map(|own| scope.spawn(move || of(own))).collect();
            let done = own.into_iter().map(|own| own.join().map_err(|_| "a picture of the ground".to_string())?);
            done.collect::<Result<Vec<_>, String>>()
        })?;
        let tint = |own: &anno_files::land::Page| Some((own.at, Pixels::read(&own.file, u32::MAX)?));
        let tints = land.pages.iter().filter_map(tint).collect();
        let shaders = game.shaders();
        let light = |own: usize| shaders.linear([own as f64 / LIGHTS as f64; 3])[0];
        let lights = (0..=BRIGHTEST * LIGHTS).map(light).collect();
        Ok(Self { land, rules, all, tints, lights })
    }

    /// A stored colour as light.
    fn light(&self, own: f64) -> f64 {
        of_table(&self.lights, own)
    }

    /// The colour that the island has there; None: it has no page there.
    fn tint(&self, place: [f64; 2]) -> Option<[f64; 3]> {
        let wide = self.land.page_wide;
        let inside = |at: &[f64; 2]| [0, 1].map(|axis| (place[axis] - at[axis]) / wide);
        let (at, page) = self.tints.iter().find(|own| inside(&own.0).iter().all(|own| (0.0..1.0).contains(own)))?;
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
        for Own { paint, pictures } in self.all.iter().filter(|own| there >> own.paint.number & 1 == 1) {
            let coverage = self.rules.coverage(&weights, self.land.around(paint.number, place));
            if coverage < self.rules.least {
                continue;
            }
            // Seen from above the pictures run with x and against z.
            let [u, v] = [place[0] / paint.repeats, -place[1] / paint.repeats];
            let of = |number: usize| pictures[number].as_ref().map(|own: &Pixels| own.between(u, v));
            let [red, green, blue, alpha] = of(0).unwrap_or_default();
            let grit = paint.grit.map_or(1.0, |[direction, threshold]| {
                let own = 1.0 - (direction - 1.0).abs().clamp(0.0, 1.0);
                (own + threshold).clamp(0.0, 1.0).powf(self.rules.grit)
            });
            let share = self.rules.blend(alpha, coverage, paint.sharpness) * grit;
            [red, green, blue].iter().zip(&mut own.color).for_each(|(to, from)| mix(from, *to, share));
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
                own.slopes.iter_mut().zip([x, y]).for_each(|(from, to)| mix(from, to * 2.0 - 1.0, share));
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

/// The *side* times *side* pixels of the picture of the colours and of that of the shape: normals in red and green, no
/// glow, the gloss in the alpha.
fn baked(baker: &Baker, inside: &Inside, side: usize) -> [Vec<u8>; 2] {
    let pixel = baker.land.wide / side as f64;
    // Light is a power of what is stored: the table back holds the bytes over the root, as dark colours lie close.
    let gamma = baker.light(0.5).log(0.5);
    let stored: Vec<f64> = (0..=LIGHTS).map(|own| (own as f64 / LIGHTS as f64).powf(2.0 / gamma)).collect();
    let byte = |own: f64| (own.clamp(0.0, 1.0) * 255.0).round() as u8;
    // The rows of a picture on the ground go against z.
    let place = |x: i64, row: i64| [(x as f64 + 0.5) * pixel, (side as f64 - row as f64 - 0.5) * pixel];
    let paints = |x: i64, row: i64| {
        let [x, z] = place(x, row);
        baker.paints([baker.land.start[0] + x, baker.land.start[1] + z])
    };
    let row_of = |row: usize, three: &mut VecDeque<Vec<Painted>>, colors: &mut [u8], shapes: &mut [u8]| {
        let is_in = |x: i64, row: i64| {
            let own = place(x, row);
            inside.at([0, 1].map(|axis| own[axis] + inside.start[axis]))
        };
        let any = |own: i64| (0..side as i64).any(|x| is_in(x, own) > 0.0);
        if !any(row as i64) {
            shapes.as_chunks_mut::<4>().0.iter_mut().for_each(|own| *own = [128, 128, 0, 0]);
            three.clear();
            return;
        }
        // What nobody sees is not painted, but what lies beside a seen pixel is: its height gives the slope there.
        let of = |row: i64| -> Vec<Painted> {
            let seen = |x: i64| (-1..=1).any(|by| is_in(x + by, row) > 0.0 || is_in(x, row + by) > 0.0);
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
            let left = is_in(x as i64, row as i64);
            let ends = (left + baker.rules.blend(own.ends[0], left, own.ends[1])) / 2.0;
            let [red, green, blue] = own.color.map(|own| byte(of_table(&stored, own.sqrt())));
            colors[4 * x..][..4].copy_from_slice(&[red, green, blue, byte(ends)]);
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
            shapes[4 * x..][..4].copy_from_slice(&[a, b, 0, byte(own.gloss)]);
        }
    };
    let mut found = [vec![0; side * side * 4], vec![0; side * side * 4]];
    let [colors, shapes] = &mut found;
    let band = side * 4 * ROWS;
    let next = std::sync::Mutex::new(colors.chunks_mut(band).zip(shapes.chunks_mut(band)).enumerate());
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
    let own = material::of_decal(entry, "", game).ok_or("how the game draws a picture on the ground")?;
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

/// The ground under these *tiles* of an area, in a *region*. *is_of*: whether the path of a map names it.
/// Err: what was NOT FOUND.
pub fn laid(game: &Game, region: &str, tiles: &[Tile], is_of: impl Fn(&str) -> bool) -> Result<Laid, String> {
    let end = |axis: usize, pick: fn(f64, f64) -> f64| tiles.iter().map(|own| own.middle[axis]).reduce(pick);
    let ends = [0, 1].map(|axis| Some([end(axis, f64::min)? - 0.5, end(axis, f64::max)? + 0.5]));
    let [Some(across), Some(along)] = ends else { return Err("the tiles of the area".into()) };
    let wide = (across[1] - across[0]).max(along[1] - along[0]) + 2.0 * BEYOND;
    let start = [across[0] - BEYOND, along[0] - BEYOND];
    let begins = std::time::Instant::now();
    let land = Land::of(game, region, wide, is_of)?;
    let read = begins.elapsed().as_millis();
    let side = ((wide * FINEST as f64) as usize).min(WIDEST);
    let baker = Baker::new(game, &land, side as f64 / wide)?;
    let opened = begins.elapsed().as_millis();
    let own = baked(&baker, &Inside::of(tiles, start, wide), side);
    crate::journal::tells(&format!(
        "the ground of {region}: {wide} m of {} from {:?} on, {} materials, {side} pixels, {read} ms to find, {opened} with its pictures, {} in all",
        land.island,
        land.start,
        land.paints.len(),
        begins.elapsed().as_millis()
    ));
    let half = wide / 2.0;
    let place = Place {
        position: [start[0] + half, 0.0, start[1] + half],
        scale: [half, 1.0, half],
        ..Place::default()
    };
    let pictures = [COLOR, SHAPE].map(str::to_owned).into_iter();
    let pictures = pictures.zip(own.map(|own| as_file(side as u32, side as u32, &own))).collect();
    Ok(Laid { place, material: painted(game)?, pictures })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The normal maps lean away from what rises in the heights beside them: red along a row, green down the rows. So
    /// the slopes that are taken from heights here lean the same way.
    #[test]
    #[ignore = "reads the games: ANNO_GAMES"]
    fn slopes_lean_as_the_normal_maps_do() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let regions = if game.which == Which::Anno1800 { ["Moderate", "Colony01"] } else { ["Roman", "Celtic"] };
            for region in regions {
                let land = Land::of(&game, region, 32.0, |_| false).unwrap();
                println!("{region}: {}, {:?}, {} materials", land.island, land.start, land.paints.len());
                let baker = Baker::new(&game, &land, 128.0).unwrap();
                println!("  the middle: {:?}", baker.tint(land.start.map(|own| own + 16.0)));
                let mut means = Vec::new();
                for own in &baker.all {
                    let [_, Some(height), _, Some(normal)] = &own.pictures else { continue };
                    let mut sums = [[0.0; 3]; 2];
                    let step = 1.0 / height.across as f64;
                    for at in 0..128 * 128 {
                        let [u, v] = [at % 128, at / 128].map(|own| (f64::from(own) + 0.5) / 128.0);
                        let of = |u, v| height.between(u, v)[0];
                        let rises = [of(u + step, v) - of(u - step, v), of(u, v + step) - of(u, v - step)];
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
                let mean = [0, 1].map(|axis| means.iter().map(|own| own[axis]).sum::<f64>() / means.len() as f64);
                assert!(mean.iter().all(|own| *own < -0.4), "{region}: {mean:?}");
            }
        }
    }

    #[test]
    fn the_ground_ends_at_the_edge_of_the_area() {
        let one = |x: i32, z: i32| Tile { middle: [f64::from(x) + 0.5, f64::from(z) + 0.5], quarters: [true; 4] };
        let tiles: Vec<Tile> = (0..64).map(|at| one(at % 8, at / 8)).collect();
        let own = Inside::of(&tiles, [-2.0, -2.0], 12.0);
        assert!((own.at([4.0, 4.0]) - 1.0).abs() < 1e-6 && own.at([0.5, 4.0]) > 0.95);
        assert!(own.at([-BEYOND - 0.1, 4.0]) == 0.0 && own.at([8.0 + BEYOND + 0.1, 4.0]) == 0.0);
        let along = [-1.0, -0.5, 0.0, 0.5].map(|x| own.at([x, 4.0]));
        assert!(along.is_sorted() && along[0] < 0.05 && along[2] > 0.5, "{along:?}");
        // A corner is rounded.
        assert!(own.at([0.0, 0.0]) < own.at([0.0, 4.0]) / 2.0);
        // Of a tile with one quarter only that one counts.
        let half = Tile { quarters: [true, false, false, false], ..one(0, 0) };
        let own = Inside::of(&[half], [-1.0, -1.0], 3.0);
        assert!(own.at([0.9, 0.5]) > 2.0 * own.at([0.1, 0.5]));
    }
}
