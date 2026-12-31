//! Plants, grass and what else sways: what each of its corners has to know, for the vertex shaders (`plant_wind`), which
//! follow functions.fxh and functions_prop.fxh of Anno 1800, functions_wind.fxh and functions_vegetation.fxh of Anno 117.
//! The twin of app/plant_wind_1800.py and app/plant_wind_117.py.
//!
//! The wind of Anno 117 fades out with the distance from the camera (`Fades`; not that of river plants).
use std::collections::HashMap;
use std::f64::consts::TAU;

use anno_files::game::Game;
use anno_files::layers::RippleKind;
use anno_files::plants::Sway;
use anno_files::rdm::Mesh;
use anno_files::wind::Wind;
use anno_files::wind_pictures::{self, WindPictures};
use anno_render::gl::{Gl, TEXTURE_2D, TEXTURE0};
use anno_render::matrix::{Point, moved};
use anno_render::scene::{Settings, Stream, Value};
use anno_render::textures::Textures;
use anno_render::usual;

use crate::hanging_sheets::Sheet;
use crate::model::COLORED_EACH;
use crate::unit_scale;

/// Of a corner.
const EACH: usize = 16;
/// a_wind0 to a_wind3.
pub const OWN: [(u32, u8); 4] = [(5, 4), (6, 4), (7, 4), (8, 4)];

/// The modes of the shaders (a_wind1.y). Where each corner has its own.
const MODE: usize = 5;
const PLANT: f32 = 1.0;
const GRASS: f32 = 2.0;
const FIELD: f32 = 3.0;
const WIND_117: f32 = 4.0;
const RIVER_117: f32 = 5.0;
/// Stands still, but knows where it is: for the ripples (app/cloth_ripples.py, note_c4b_triangles).
const RIPPLES: f32 = 6.0;

/// Of all corners; empty: nothing sways.
#[derive(Default)]
pub struct Swaying(Vec<f32>);

/// One mesh that stands there.
pub struct Planted<'a> {
    pub mesh: &'a Mesh,
    pub matrix: &'a [f64; 16],
    /// -1: the view sees the game from the other side.
    pub side: f64,
    /// Its first corner in the model.
    pub first: usize,
}

impl Planted<'_> {
    /// Of a corner, where it stands in the game.
    pub fn place(&self, number: usize) -> [f64; 3] {
        let own = self.mesh.positions.get(number).copied().unwrap_or_default();
        let [x, y, z, _] = moved(self.matrix, own.map(f64::from));
        [x, y, z]
    }
}

fn share(own: u8) -> f32 {
    f32::from(own) / 255.0
}

impl Swaying {
    /// The corners *numbers* of that mesh, by their places in it, have a material that moves like *sway*.
    pub fn add(&mut self, sway: &Sway, own: &Planted, numbers: impl Iterator<Item = u32>) {
        let matrix = own.matrix;
        let long = |at: usize| matrix[at..at + 3].iter().map(|own| own * own).sum::<f64>().sqrt();
        let high = long(4) as f32;
        let centre = [matrix[12] as f32, matrix[14] as f32];
        let side = own.side as f32;
        let mode = match *sway {
            Sway::Prop { field: Some(_), .. } => FIELD,
            Sway::Prop { is_grass: true, .. } => GRASS,
            Sway::Prop { .. } => PLANT,
            Sway::Plant { .. } => WIND_117,
            Sway::River { .. } => RIVER_117,
        };
        // The way of a river plant is that of its placement (functions_vegetation.fxh).
        let [along, out] = [matrix[0], matrix[2]];
        let river = along.hypot(out).max(f64::MIN_POSITIVE);
        for number in numbers.map(|own| own as usize) {
            let place = own.mesh.positions.get(number).copied().unwrap_or_default();
            let color = own.mesh.colors.get(number);
            let [red, alpha] =
                color.map_or([None, None], |own| [Some(share(own[0])), Some(share(own[3]))]);
            let [x, z] = centre;
            let found: [f32; EACH] = match *sway {
                Sway::Prop { trunk, leaf, is_grass, field } => {
                    // prop_terrain_object.fxh colours grass whole; prop_plant.fx only what is leaf.
                    let share = if is_grass { 1.0 } else { red.unwrap_or(0.0) };
                    let boost = field.unwrap_or(0.0) as f32;
                    let [far, tremble] = [trunk, leaf].map(|own| own as f32);
                    [
                        x, z, place[1], share, high, mode, side, boost, 1., 1., 1., 0., far,
                        tremble, 0., 0.,
                    ]
                }
                Sway::River { frequency, amount } => {
                    let mask = place.iter().map(|own| own * own).sum::<f32>().sqrt().min(1.0);
                    let river = [along / river, out / river].map(|own| own as f32);
                    let [often, far] = [frequency as f32, amount as f32];
                    let last = [0., 0., 1., alpha.unwrap_or(0.0)];
                    let [a, b, c, d] = last;
                    [
                        river[0], river[1], mask, 0., 0., mode, side, 0., often, far, 0., 0., a, b,
                        c, d,
                    ]
                }
                Sway::Plant {
                    height_exponent,
                    distance,
                    frequency,
                    adherence,
                    branch_distance,
                    ripple_frequency,
                    ripple_distance,
                    color_boost,
                    has_leaf_mask,
                } => {
                    let leaf = red.filter(|_| has_leaf_mask).unwrap_or(1.0);
                    let says = [
                        height_exponent,
                        color_boost,
                        distance,
                        frequency,
                        adherence,
                        branch_distance,
                    ];
                    let [power, boost, distance, often, adheres, branch] =
                        says.map(|own| own as f32);
                    let ripples = [ripple_frequency, ripple_distance].map(|own| own as f32);
                    let last = alpha.unwrap_or(0.0);
                    [
                        x,
                        z,
                        place[1] * high,
                        leaf,
                        power,
                        mode,
                        side,
                        boost,
                        distance,
                        often,
                        adheres,
                        branch,
                        ripples[0],
                        ripples[1],
                        leaf,
                        last,
                    ]
                }
            };
            let at = (own.first + number) * EACH;
            if self.0.len() < at + EACH {
                self.0.resize(at + EACH, 0.0);
            }
            self.0[at..at + EACH].copy_from_slice(&found);
        }
    }

    /// Give that corner of a plant of Anno 1800 a *color*, which its texture is multiplied by.
    /// *whole*: also what is no leaf (`v_wind_tint` of the shaders).
    pub fn colors(&mut self, corner: usize, color: [f32; 3], whole: bool) {
        let Some(own) = self.0.get_mut(corner * EACH..(corner + 1) * EACH) else { return };
        own[8..11].copy_from_slice(&color);
        if whole {
            own[3] = 1.0;
        }
    }

    /// The same for corners that only have ripples in their surface.
    pub fn add_ripples(
        &mut self,
        kind: RippleKind,
        own: &Planted,
        numbers: impl Iterator<Item = u32>,
        sheets: &HashMap<u32, Sheet>,
    ) {
        let matrix = own.matrix;
        let high = matrix[4..7].iter().map(|own| own * own).sum::<f64>().sqrt() as f32;
        let side = own.side as f32;
        for number in numbers.map(|own| own as usize) {
            let color = own.mesh.colors.get(number);
            let [leaf, alpha] = color.map_or([1.0, 0.0], |own| [share(own[0]), share(own[3])]);
            let found: [f32; EACH] = match kind {
                RippleKind::Cloth { .. } => {
                    let [x, z] = [matrix[12] as f32, matrix[14] as f32];
                    [x, z, 0., leaf, 1., RIPPLES, side, 0., 1., 1., 1., 0., 0., 0., leaf, alpha]
                }
                RippleKind::Model { mesh_intensity, .. } => {
                    let y = own.mesh.positions.get(number).map_or(0.0, |own| own[1]);
                    let (mut place, mut walled, mut hangs) = ([0.0; 2], 0.0, [1., 1., 1., 0.]);
                    let sheet = sheets.get(&(number as u32)).filter(|_| mesh_intensity != 0.0);
                    if let Some(sheet) = sheet {
                        let down = sheet.share(own.place(number)[1]);
                        place = sheet.place.map(|own| own as f32);
                        walled = f32::from(u8::from(sheet.walled));
                        hangs =
                            [sheet.way[0], sheet.way[1], sheet.long, down].map(|own| own as f32);
                    }
                    let ([x, z], [a, b, c, d]) = (place, hangs);
                    [x, z, y, leaf, high, RIPPLES, side, walled, a, b, c, d, 0., 0., leaf, alpha]
                }
            };
            let at = (own.first + number) * EACH;
            if self.0.len() < at + EACH {
                self.0.resize(at + EACH, 0.0);
            }
            self.0[at..at + EACH].copy_from_slice(&found);
        }
    }

    pub fn is_there(&self) -> bool {
        !self.0.is_empty()
    }

    /// The model has so many corners now, and some of them are there once more: from, new.
    pub fn ends(&mut self, corners: usize, again: &[(u32, u32)]) {
        if self.is_there() {
            self.0.resize(corners * EACH, 0.0);
            for &(from, new) in again {
                let from = from as usize * EACH;
                self.0.copy_within(from..from + EACH, new as usize * EACH);
            }
        }
    }

    /// The *colors* of all corners (`model::COLORED`) go into the same attributes: the corners that no wind moves take
    /// them. Those of plants have their own already.
    pub fn takes(&mut self, colors: &[f32]) {
        for (own, color) in self.0.as_chunks_mut::<EACH>().0.iter_mut().zip(colors.as_chunks().0) {
            let [leaf, mode, last @ ..]: [f32; COLORED_EACH] = *color;
            if own[MODE] == 0.0 {
                (own[MODE - 1], own[MODE]) = (leaf, mode);
                own[12..].copy_from_slice(&last);
            } else if own[MODE] == RIPPLES && mode != 0.0 {
                own[12..14].copy_from_slice(&last[..2]); // the place on a logo
            }
        }
    }

    /// What a stream of `stream` has of corners that are not in the model: so many, with those *colors*.
    pub fn apart(mut self, corners: usize, colors: &[f32]) -> Vec<f32> {
        self.0.resize(corners * EACH, 0.0);
        self.takes(colors);
        self.0
    }

    pub fn stream(&self) -> Option<Stream<'_>> {
        self.is_there().then_some(Stream { numbers: &self.0, attributes: &OWN })
    }
}

/// How the wind of the plants of Anno 117 fades out: GetWindDistanceFactor of functions_wind.fxh. Its FOV.w
/// (+0x4c of a camera in constants.fxh) is the camera's +0x694 (0x1423077c4): 0x14252e498 reads it, 0x14252e59c writes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fades {
    /// None from that distance on, whole up to that.
    between: [f64; 2],
    camera: [f64; 2],
}

impl Fades {
    /// Err: what was NOT FOUND.
    pub fn read(game: &Game) -> Result<Self, String> {
        let between = wind_pictures::fades_between(game)?;
        Ok(Self { between, camera: unit_scale::camera(game)? })
    }
}

/// What the wind of a picture is, for the shaders of the model and of its shadow.
pub struct Blowing {
    /// The pictures and the units that they are read from.
    pictures: Vec<(u32, u32)>,
    now: [f32; 6],
    fades: Option<Fades>,
    /// Where the camera stands in the game, and its `unit_scale::scale`.
    eye: [f32; 4],
    /// How much of the wind is that of a show.
    gale: f32,
}

impl Blowing {
    /// None: a picture is in no known form.
    pub fn new(gl: &Gl, own: &WindPictures, fades: Option<Fades>) -> Option<Self> {
        let mut textures = Textures::new(gl, None);
        let mut pictures = vec![(usual::unit("u_wind_noise")?, textures.shipped(gl, &own.noise)?)];
        if let Some(gust) = &own.gust {
            let [across, down] = gust.size.map(|own| own as u32);
            let pixels: Vec<u8> =
                gust.texels.iter().flat_map(|&own| [own, own, own, 255]).collect();
            let texture = textures.picture(gl, across, down, &pixels)?;
            pictures.push((usual::unit("u_wind_gust")?, texture));
        }
        Some(Self { pictures, now: [0.0; 6], fades, eye: [0.0; 4], gale: 0.0 })
    }

    /// The camera stands there in the game, with that angle from top to bottom.
    pub fn looked_at(&mut self, [x, y, z]: Point, angle: f64) {
        let Some(own) = self.fades else { return };
        self.eye = [x, y, z, unit_scale::scale(own.camera, angle)].map(|own| own as f32);
    }

    /// Go on to that second.
    pub fn step(&mut self, wind: &mut Wind, seconds: f64, gale: Option<Gale>) {
        let blows = wind.at(seconds);
        let ([x, z], strong) = gale.map_or(blows, |own| own.over(blows));
        self.gale = gale.map_or(0.0, |own| own.share as f32);
        let [far, out] = wind.blown(seconds);
        self.now = [seconds, x, z, strong, far, out].map(|own| own as f32);
    }

    pub fn settings(&self, gl: &Gl) -> Settings {
        for &(unit, texture) in &self.pictures {
            unsafe {
                (gl.glActiveTexture)(TEXTURE0 + unit);
                (gl.glBindTexture)(TEXTURE_2D, texture);
                (gl.glActiveTexture)(TEXTURE0);
            }
        }
        let [seconds, x, z, strong, far, out] = self.now;
        let [none, whole] = self.fades.map_or([0.0; 2], |own| own.between.map(|own| own as f32));
        let on = |name: &str, own: bool| (name.to_owned(), Value::Ints(1, vec![own.into()]));
        vec![
            on("u_wind_on", true),
            on("u_wind_has_noise", true),
            on("u_wind_has_gust", self.pictures.len() > 1),
            ("u_wind_time".into(), Value::Floats(1, vec![seconds])),
            ("u_wind".into(), Value::Floats(3, vec![x, z, strong])),
            ("u_wind_way".into(), Value::Floats(2, vec![far, out])),
            ("u_wind_eye".into(), Value::Floats(4, self.eye.to_vec())),
            ("u_wind_fade".into(), Value::Floats(3, vec![none, whole, self.gale])),
        ]
    }
}

/// How much stronger a show makes the wind, how many rounds a second it turns, and in how many seconds it comes and goes.
/// A look of the viewer, not something of the games (app/effect_wind.py).
const RISES: f64 = 1.4;
const DIES: f64 = 0.8;

/// The wind that a show makes, over that of the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gale {
    /// x and z of the game, one long.
    pub way: [f64; 2],
    pub times: f64,
    /// 0 to 1: how much of it blows by now.
    pub share: f64,
}

/// Those that blow: times the wind of the game, and rounds a second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blower {
    Storm,
    Whirlwind,
    /// The one that brings the pieces turns the other way round (`Show::draws` of `together.rs`).
    WhirlwindBack,
    Hole,
}

impl Blower {
    /// That of the show with this name; None: it makes no wind.
    pub fn of(show: &str) -> Option<Self> {
        match show {
            "Torn away by a storm" => Some(Self::Storm),
            "Carried off by a whirlwind" => Some(Self::Whirlwind),
            "Whirlwind" => Some(Self::WhirlwindBack),
            "Into a black hole" => Some(Self::Hole),
            _ => None,
        }
    }
}

fn smooth(share: f64) -> f64 {
    let own = share.clamp(0.0, 1.0);
    own * own * (3.0 - 2.0 * own)
}

impl Gale {
    /// *seconds* after it began; *calm*: when all lies still; *toward*: the level way to the camera; *side*: -1 where the
    /// view sees the game from the other side. None: it does not blow.
    pub fn of(own: Blower, seconds: f64, calm: f64, toward: [f64; 2], side: f64) -> Option<Self> {
        let (times, rounds) = match own {
            Blower::Storm => (6.0, 0.0),
            Blower::Whirlwind => (5.0, 0.55),
            Blower::WhirlwindBack => (5.0, -0.55),
            Blower::Hole => (3.5, 0.35),
        };
        let share = smooth(seconds / RISES) * smooth((calm + DIES - seconds) / DIES);
        // From the left to the right of the picture, or from all sides in turn.
        let (sine, cosine) = (TAU * rounds * seconds).sin_cos();
        let [x, z] = [toward[1], -toward[0]];
        let way = [side * (x * cosine - z * sine), x * sine + z * cosine];
        (share > 0.0).then_some(Self { way, times, share })
    }

    /// The wind of the game with this over it.
    pub fn over(&self, ([x, z], strong): ([f64; 2], f64)) -> ([f64; 2], f64) {
        let mixed = [x + (self.way[0] - x) * self.share, z + (self.way[1] - z) * self.share];
        let long = mixed[0].hypot(mixed[1]);
        let way = if long > 1e-6 { mixed.map(|own| own / long) } else { self.way };
        (way, strong * (1.0 + (self.times - 1.0) * self.share))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gale_comes_and_goes() {
        let own = |seconds| Gale::of(Blower::Storm, seconds, 10.0, [0.0, 1.0], -1.0);
        assert_eq!((own(0.0), own(11.0)), (None, None));
        let full = own(5.0).unwrap();
        assert_eq!((full.way, full.over(([0.0, 1.0], 0.5))), ([-1.0, 0.0], ([-1.0, 0.0], 3.0)));
    }

    /// Both whirlwinds blow, each round its own way.
    #[test]
    fn the_wind_turns_with_its_whirlwind() {
        let own = |show| Gale::of(Blower::of(show)?, 3.0, 10.0, [0.0, 1.0], 1.0);
        let off = own("Carried off by a whirlwind").unwrap();
        let back = own("Whirlwind").unwrap();
        assert_eq!((off.times, off.share), (back.times, back.share));
        assert!((off.way[0] - back.way[0]).abs() < 1e-12);
        assert!((off.way[1] + back.way[1]).abs() < 1e-12 && off.way[1].abs() > 0.1);
    }

    #[test]
    fn doubled_corners_sway_too() {
        let mesh = Mesh { positions: vec![[0.0, 2.0, 0.0]; 2], ..Mesh::default() };
        let mut matrix = [0.0; 16];
        (matrix[0], matrix[5], matrix[10], matrix[12]) = (1.0, 2.0, 1.0, 7.0);
        let stands = Planted { mesh: &mesh, matrix: &matrix, side: -1.0, first: 1 };
        let mut own = Swaying::default();
        let sway = Sway::Prop { trunk: 0.5, leaf: 0.25, is_grass: false, field: None };
        own.add(&sway, &stands, 1..2);
        own.ends(4, &[(2, 3)]);
        assert_eq!(own.0[2 * EACH..2 * EACH + 7], [7.0, 0.0, 2.0, 0.0, 2.0, PLANT, -1.0]);
        assert_eq!(own.0[2 * EACH + 12..][..2], [0.5, 0.25]);
        assert_eq!(own.0[2 * EACH..3 * EACH], own.0[3 * EACH..]);
    }

    /// prop_terrain_object.fxh:423 has no mask for leaves, prop_plant.fx:578 has one.
    #[test]
    fn a_field_of_grass_is_coloured_whole() {
        let mesh = Mesh { positions: vec![[0.0; 3]], ..Mesh::default() };
        let stands = Planted { mesh: &mesh, matrix: &[0.0; 16], side: -1.0, first: 0 };
        let leaf = |is_grass| {
            let mut own = Swaying::default();
            let sway = Sway::Prop { trunk: 0.5, leaf: 0.25, is_grass, field: Some(0.0) };
            own.add(&sway, &stands, 0..1);
            (own.0[3], own.0[MODE])
        };
        assert_eq!((leaf(true), leaf(false)), ((1.0, FIELD), (0.0, FIELD)));
    }

    #[test]
    fn colours_go_where_no_wind_is() {
        let mut own = Swaying(vec![0.0; 2 * EACH]);
        own.0[MODE] = PLANT;
        own.takes(&[1.0, 8.0, 0.0, 0.0, 0.5, 0.25].repeat(2));
        assert_eq!(own.0[..EACH].iter().sum::<f32>(), PLANT);
        assert_eq!(own.0[EACH + 4..EACH + 6], [1.0, 8.0]);
        assert_eq!(own.0[EACH + 12..], [0.0, 0.0, 0.5, 0.25]);
    }

    /// Prints of the objects in ANNO_HUNG that move and have plants how many of their corners go with
    /// a joint, and how many corners only have colours. A line of it: the folder of the game, a tab, the .cfg.
    #[test]
    #[ignore]
    fn colours_beside_plants() {
        let list = std::fs::read_to_string(std::env::var("ANNO_HUNG").unwrap()).unwrap();
        let mut last: Option<(String, crate::shelf::Shelf)> = None;
        for (folder, file) in list.lines().filter_map(|own| own.split_once('\t')) {
            if last.as_ref().is_none_or(|own| own.0 != folder) {
                let shelf = crate::shelf::Shelf::read(std::path::Path::new(folder)).unwrap();
                last = Some((folder.into(), shelf));
            }
            let Some((_, shelf)) = &last else { continue };
            let Ok(mut model) = shelf.model(file, Default::default()) else { continue };
            let is_plant = |own: &&[f32; EACH]| own[MODE] != 0.0;
            let plants = model.swaying.0.as_chunks::<EACH>().0.iter().filter(is_plant).count();
            if model.living.is_none() {
                continue;
            }
            let is_moved = |own: &&u32| model.numbers[**own as usize * model.each + 8] != 0.0;
            let count = |wanted: &dyn Fn(&anno_files::material::Material) -> bool| {
                let own = model.blocks.iter().filter(|own| wanted(&model.looks[own.material]));
                let own = own.flat_map(|own| {
                    &model.first_like[own.corners.start as usize..own.corners.end as usize]
                });
                own.filter(is_moved).count()
            };
            let moved = count(&|own| own.sway.is_some());
            let asks = count(&|own| anno_render::layered::asks_for_colors(own));
            model.swaying.ends(model.numbers.len() / model.each, &[]);
            model.swaying.takes(&model.colors);
            let colored =
                model.swaying.0.as_chunks::<EACH>().0.iter().filter(|own| own[MODE] == 8.0);
            println!(
                "{moved} moved, {asks} ask, {} coloured, {plants} of plants: {file}",
                colored.count()
            );
        }
    }
}
