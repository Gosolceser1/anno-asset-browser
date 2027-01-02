//! What a building breaks into, out of the game's own files, all kinds of it as one model: the
//! readers of app/debris.py, app/rubble_1800.py, app/rubble_117.py and app/single_things.py.
//!
//! Anno 1800 has no folder of them: its effects/debris are nearly black scraps of machines. Here
//! its ruins and stacks of building material fall into single things, by what is joined corner to
//! corner. Anno 117 has some of its own, whole grids of beams, which fly as single beams; tiles
//! and splinters lie about its ruins. Which files and how many of each is the viewer's choice.
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use anno_effects::chips::Kind;
use anno_effects::shards;
use anno_files::game::{Game, Which};
use anno_files::material::Material;
use anno_files::parts::{self, Wish, with_mounts};
use anno_files::sequence::Play;
use anno_render::matrix::{moved, times};
use anno_render::scene::Block;

use crate::figure::{EACH, Figure, Reads};

/// The debris of Anno 117 itself: those of the folder that are called so.
const OWN: &str = "data/base/graphics/engine/debris/debris";
const STONES: [&str; 2] = [
    "data/eoy21/graphics/buildings/storytelling/ruins/ruins_rubble_01.cfg",
    "data/graphics/buildings/3rd_party/3rd_party_03_kontor/3rd_party_03_wall_debris_01.cfg",
];
const PLANKS: &str = "data/graphics/props/storage/wooden_beams_staple_01.cfg";
const GIRDERS: &str = "data/graphics/props/storage/steel_beams_01.cfg";
const TILES: &str = "data/base/graphics/library/modular_level_kits/generic/\
                     generic_roman_ruins/roman_ruin_02.cfg";
const SPLINTERS: &str = "data/base/graphics/library/modular_level_kits/generic/\
                         generic_celtic_ruins/ruin_11.cfg";
/// The game's decals of a crack and of a dent. Anno 117 has no crater, only burnt ones of its
/// volcano: they lie where its rocks hit (`Marks::burns`), else the earth only cracks.
const SCARS_1800: [Option<&str>; 2] = [
    Some("data/graphics/landscape/terrain/decals/cracks/crack_decal_01.cfg"),
    Some("data/graphics/effects/decals/damage_decals/crater_01_terrain.cfg"),
];
const SCARS_117: [Option<&str>; 2] = [
    Some("data/base/graphics/library/environment/props/decals/cracks/crack_decal_01.cfg"),
    Some("data/dlc01/graphics/library/effects/impact/impact_ground_big_01.cfg"),
];
/// Of its length: what is thicker is a beam of the stack's inside, which has no ends.
const THIN: f64 = 0.12;
const GLASS: [f64; 3] = [0.62, 0.74, 0.78]; // linear: pale, as what breaks the light
const SHINES: f64 = 0.9; // the gloss of that glass
const ROUNDED: f64 = 1e4; // corners this near are one

/// What breaks off what: all, all that is no ship, or only a piece with a texture whose name has
/// one of these words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Off {
    All,
    Land,
    Tiles,
    Splinters,
    /// Only out of panes (`Debris::bursts`).
    Glass,
    /// Cut out of the model's own walls (`own_bits`): with that number of the material.
    Own(usize),
}

impl Off {
    pub fn words(self) -> &'static [&'static str] {
        match self {
            Self::All | Self::Land | Self::Glass | Self::Own(_) => &[],
            Self::Tiles => &["terracotta_shingles"],
            Self::Splinters => &["wood", "beam", "plank", "thatch"],
        }
    }
}

/// One file and what is taken out of it.
struct Source {
    cfg: String,
    off: Off,
    /// Only what has this in the name of its texture.
    texture: &'static str,
    most: usize,
    is_thin: bool,
}

impl Source {
    fn new(cfg: impl Into<String>, off: Off, texture: &'static str, most: usize) -> Self {
        Self { cfg: cfg.into(), off, texture, most, is_thin: false }
    }

    fn all(game: &Game) -> Vec<Self> {
        let new = |cfg: &str, most| Self::new(cfg, Off::All, "", most);
        if game.which == Which::Anno1800 {
            let land = |cfg: &str, most| Self { off: Off::Land, ..new(cfg, most) };
            let stacks = [new(PLANKS, 3), land(GIRDERS, 1)];
            let stacks = stacks.into_iter().map(|own| Self { is_thin: true, ..own });
            return STONES.map(|cfg| land(cfg, 4)).into_iter().chain(stacks).collect();
        }
        let is_own = |name: &&str| {
            name.starts_with(OWN) && name.ends_with(".cfg") && !name[OWN.len()..].contains('/')
        };
        let mut own: Vec<&str> = game.names().filter(is_own).collect();
        own.sort_unstable();
        let mut found: Vec<Self> = own.into_iter().map(|cfg| new(cfg, 3)).collect();
        found.push(Self::new(TILES, Off::Tiles, "terracotta_shingles", 3));
        found.push(Self::new(SPLINTERS, Off::Splinters, "wood", 6));
        found
    }
}

#[derive(Clone, Default)]
pub struct Rubble {
    pub surface: Option<Arc<anno_files::surface_shader::SurfaceShader>>,
    /// As those of a `Figure`; all hangs on bone 0.
    pub numbers: Vec<f32>,
    pub first_like: Vec<u32>,
    /// Each with the number of its kind.
    pub blocks: Vec<(usize, Block)>,
    pub looks: Vec<Material>,
    /// Shared: each scene has the rubble for itself, and these are most of it.
    pub pictures: HashMap<String, Arc<Vec<u8>>>,
    pub kinds: Vec<Kind>,
    pub offs: Vec<Off>,
    /// The pictures of a crack and of a dent.
    pub scars: [Option<Arc<Vec<u8>>>; 2],
}

impl Rubble {
    /// That of the game in *folder*; the log says what is NOT FOUND.
    pub fn read(folder: &Path) -> Result<Self, String> {
        let game = Game::shared(folder)?;
        let mut reads = Reads::new(&game)?;
        let scars = if game.which == Which::Anno1800 { SCARS_1800 } else { SCARS_117 };
        let scars = scars.map(|cfg| {
            let found = picture(cfg?, &game).map(Arc::new);
            found.map_err(|why| crate::window::say(&format!("NOT FOUND, a mark: {why}"))).ok()
        });
        let mut own = Self { scars, ..Self::default() };
        for source in Source::all(&game) {
            let before = own.kinds.len();
            let read = Figure::read(&mut reads, &source.cfg, &[], None);
            let done = read.map(|figure| own.takes(&source, figure));
            let why = match done {
                Err(why) => why,
                Ok(()) if own.kinds.len() == before => "nothing of that kind is in it".into(),
                Ok(()) => continue,
            };
            crate::window::say(&format!("NOT FOUND, debris: {}: {why}", source.cfg));
        }
        // The game has no broken glass: these are the viewer's own.
        if game.which == Which::Anno1800 {
            own.glass();
        }
        Ok(own)
    }

    fn glass(&mut self) {
        let mut look = crate::model::plain(GLASS);
        let surface = &mut look.surface;
        (surface.gloss_factor, surface.bare_gloss) = (Some(1.0), SHINES);
        surface.has_highlights = true;
        self.looks.push(look);
        for shape in shards::shapes() {
            let begins = self.first_like.len() as u32;
            for triangle in &shape {
                let looks = shards::looks(triangle).map(|own| own as f32);
                for place in triangle {
                    self.first_like.push((self.numbers.len() / EACH) as u32);
                    self.numbers.extend(place.map(|own| own as f32));
                    self.numbers.extend([0.0; 2]);
                    self.numbers.extend(looks);
                    self.numbers.extend([0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
                }
            }
            let corners = begins..self.first_like.len() as u32;
            let material = self.looks.len() - 1;
            let block = Block { material, corners, copies: None, middle: [0.0; 3] };
            self.blocks.push((self.kinds.len(), block));
            self.kinds.push(Kind { long: 1.0, middle: [0.0; 3], is_tile: false });
            self.offs.push(Off::Glass);
        }
    }

    /// The single things of the *figure*, as it stands there.
    fn takes(&mut self, source: &Source, figure: Figure) {
        self.surface.clone_from(&figure.surface);
        let mut bones = Vec::new();
        figure.pose(0.0, &mut bones);
        let whole = figure.stands(&crate::figure::UNMOVED);
        let bones: Vec<_> = bones.iter().map(|own| times(&whole, own)).collect();
        let places: Vec<[f64; 3]> = figure.corners(&bones).collect();
        let is_of = |own: &&Block| {
            let name = figure.looks[own.material].diffuse.as_deref().unwrap_or_default();
            let name = name.rsplit('/').next().unwrap_or_default().to_lowercase();
            source.texture.is_empty() || name.contains(source.texture)
        };
        let blocks = figure.blocks.iter().filter(is_of);
        let triangles: Vec<(usize, usize)> = blocks
            .flat_map(|own| {
                let own_look = own.material;
                (own.corners.start as usize..own.corners.end as usize)
                    .step_by(3)
                    .map(move |at| (at, own_look))
            })
            .collect();
        let mut things = joined(&triangles, |corner| places[corner]);
        if source.is_thin {
            things.retain(|own| {
                let corners = own.iter().flat_map(|own| places[own.0..own.0 + 3].iter());
                thickness(corners.copied()) <= THIN
            });
        }
        things.sort_by_key(|own| std::cmp::Reverse(own.len()));
        let step = (things.len() / source.most).max(1);
        let first = self.looks.len();
        for mut thing in things.into_iter().step_by(step).take(source.most) {
            thing.sort_by_key(|own| own.1);
            let around = |corners: &mut dyn Iterator<Item = [f64; 3]>| bounds(corners);
            let mut corners = thing.iter().flat_map(|own| places[own.0..own.0 + 3].iter().copied());
            let [low, high] = around(&mut corners);
            let long = (0..3).map(|axis| (high[axis] - low[axis]).powi(2)).sum::<f64>().sqrt();
            if long == 0.0 {
                continue;
            }
            let kind = self.kinds.len();
            for own in thing.chunk_by(|one, other| one.1 == other.1) {
                let begins = self.first_like.len() as u32;
                for corner in own.iter().flat_map(|own| own.0..own.0 + 3) {
                    self.first_like.push((self.numbers.len() / EACH) as u32);
                    let from = &figure.numbers[figure.first_like[corner] as usize * EACH..][..EACH];
                    self.numbers.extend(places[corner].map(|own| own as f32));
                    self.numbers.extend(&from[3..5]);
                    let bone = &bones[from[8] as usize];
                    let normal = [5, 6, 7].map(|at| f64::from(from[at]));
                    let [x, y, z, _] = moved(bone, normal);
                    let turned = [x - bone[12], y - bone[13], z - bone[14]];
                    self.numbers.extend(turned.map(|own| own as f32));
                    self.numbers.extend([0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
                }
                let corners = begins..self.first_like.len() as u32;
                let material = first + own[0].1;
                self.blocks
                    .push((kind, Block { material, corners, copies: None, middle: [0.0; 3] }));
            }
            let middle = std::array::from_fn(|axis| 0.5 * (low[axis] + high[axis]));
            self.kinds.push(Kind { long, middle, is_tile: source.off == Off::Tiles });
            self.offs.push(source.off);
        }
        self.looks.extend(figure.looks);
        let pictures = figure.pictures.into_iter().map(|(name, own)| (name, Arc::new(own)));
        self.pictures.extend(pictures);
    }
}

/// The bytes of the picture of the first decal of that *cfg*.
fn picture(cfg: &str, game: &Game) -> Result<Vec<u8>, String> {
    let wish = Wish { play: Play::default(), variant: 0, ground: 0.0, random: &|| 0 };
    let found = with_mounts(cfg, &[], &wish, game);
    let decals = found.all.iter().filter(|own| own.kind == parts::Kind::Decal);
    let name = decals.flat_map(|own| own.materials.iter()).find_map(|own| own.diffuse.clone());
    game.bytes(&name.ok_or_else(|| format!("{cfg}: no picture"))?)
}

/// The *triangles*, each the number of its first corner and what is on it, that are joined corner
/// to corner, a list for each thing. *place*: that of a corner.
fn joined(
    triangles: &[(usize, usize)],
    place: impl Fn(usize) -> [f64; 3],
) -> Vec<Vec<(usize, usize)>> {
    fn root(of: &mut [usize], mut own: usize) -> usize {
        while of[own] != own {
            of[own] = of[of[own]];
            own = of[own];
        }
        own
    }
    let mut of: Vec<usize> = (0..triangles.len()).collect();
    let mut at: HashMap<[i64; 3], usize> = HashMap::new();
    for (number, &(first, _)) in triangles.iter().enumerate() {
        for corner in first..first + 3 {
            let key = place(corner).map(|own| (own * ROUNDED).round() as i64);
            let other = *at.entry(key).or_insert(number);
            let (one, other) = (root(&mut of, number), root(&mut of, other));
            of[one.max(other)] = one.min(other);
        }
    }
    let mut found: Vec<Vec<(usize, usize)>> = vec![Vec::new(); triangles.len()];
    for (number, own) in triangles.iter().enumerate() {
        let root = root(&mut of, number);
        found[root].push(*own);
    }
    found.retain(|own| !own.is_empty());
    found
}

fn bounds(corners: &mut dyn Iterator<Item = [f64; 3]>) -> [[f64; 3]; 2] {
    corners.fold([[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]], |[low, high], own| {
        [
            std::array::from_fn(|axis| low[axis].min(own[axis])),
            std::array::from_fn(|axis| high[axis].max(own[axis])),
        ]
    })
}

/// How thick a thing is in its middle side, as a share of its length.
fn thickness(mut corners: impl Iterator<Item = [f64; 3]>) -> f64 {
    let [low, high] = bounds(&mut corners);
    let mut sides: [f64; 3] = std::array::from_fn(|axis| high[axis] - low[axis]);
    sides.sort_by(f64::total_cmp);
    if sides[2] > 0.0 { sides[1] / sides[2] } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_shares_a_corner_is_one_thing() {
        let line = [0.0, 1.0, 2.0, 5.0, 6.0, 7.0, 2.0, 3.0, 4.0, 7.0, 8.0, 9.0];
        let own = joined(&[(0, 0), (3, 0), (6, 1), (9, 0)], |at| [line[at], 0.0, 0.0]);
        assert_eq!(own, [vec![(0, 0), (6, 1)], vec![(3, 0), (9, 0)]]);
        let beam = [[0.0; 3], [10.0, 1.0, 0.5]];
        assert_eq!(thickness(beam.into_iter()), 0.1);
    }
}
