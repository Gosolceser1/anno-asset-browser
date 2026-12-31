//! The land that a building of a chain needs for itself (`anno_files::work_area`): a timber yard
//! its trees, a hunter his game. Anno 1800 makes it work at full pace only from a share of free
//! tiles on (`NeededAreaPercent` of its asset, 0x140d5df00). So in the scene no two circles share
//! a tile, and the others come only as near as that share allows.
//!
//! How two circles that do overlap divide a tile is not asked here: none do. OURS, the safe side: a
//! tile on which a cart drives counts as taken. The game asks the kind of ground that is painted on
//! a tile whether it may (0x140d5d31a); which kinds of street may is not read. Anno 117: NOT
//! COUNTED, how it counts what stands beside each other is not read to its end.
use std::collections::HashMap;

use anno_files::game::Which;
use anno_files::markers::{BUILDS, Markers};
use anno_files::scene::Stand;
use anno_files::work_area::{Areas, Near, on_lines};

use crate::areas::is_built;
use crate::shelf::Shelf;

/// Half a tile: from its middle to its side.
const SIDE: f64 = 0.5;

/// The circle of one building.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Land {
    /// Its number in `Areas::all`.
    pub area: usize,
    lines: [bool; 2],
    /// From its middle to the far side of its last tile.
    pub reach: f64,
}

impl Land {
    /// That of the building with this *guid* and *look*. None: it needs none, or the game is one
    /// whose count is not known.
    pub fn of(shelf: &Shelf, guid: i64, look: &str) -> Option<Self> {
        if shelf.game.which != Which::Anno1800 {
            return None;
        }
        let areas = shelf.areas().ok()?;
        let area = areas.all.iter().position(|own| own.guid == guid)?;
        areas.all[area].needed?;
        let lines = on_lines(&Markers::read(look, &shelf.game), shelf.game.which)?;
        let tiles = areas.tiles(&areas.all[area], lines);
        let far = tiles.iter().flat_map(|own| own.middle).map(f64::abs).fold(0.0, f64::max);
        Some(Self { area, lines, reach: far + SIDE })
    }
}

/// How much of the land of one building is free.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Free {
    pub area: usize,
    /// Of 1, and so much is needed.
    pub share: f64,
    pub needed: f64,
    /// Tiles of its circle that are in the circle of another one, too.
    pub shared: usize,
}

impl Free {
    pub fn is_enough(&self) -> bool {
        self.shared == 0 && self.share >= self.needed
    }
}

/// The ground on which each file is built, as the picture has it.
type Known = HashMap<String, Vec<Vec<[f64; 2]>>>;

/// The outlines of the *stand* where it stands.
fn outlines(stand: &Stand, known: &mut Known, shelf: &Shelf) -> Vec<Vec<[f64; 2]>> {
    let own = known.entry(stand.cfg.clone()).or_insert_with(|| {
        Markers::read(&stand.cfg, &shelf.game).of_kind(BUILDS).cloned().collect()
    });
    let (sin, cos) = stand.turn.to_radians().sin_cos();
    let put = |&[x, z]: &[f64; 2]| {
        let x = -x; // the picture is mirrored (`Stand::place`)
        [stand.x + x * cos + z * sin, stand.z - x * sin + z * cos]
    };
    own.iter().map(|own| own.iter().map(put).collect()).collect()
}

/// How it stands with the *lands*, each with the middle of its building, among *all* that is built
/// there. *ways*: where carts drive.
pub fn counted(
    shelf: &Shelf,
    areas: &Areas,
    lands: &[(Land, [f64; 2])],
    all: &[&Stand],
    ways: &[Vec<[f64; 2]>],
) -> Vec<Free> {
    if lands.is_empty() {
        return Vec::new();
    }
    let mut known = Known::new();
    let built: Vec<_> = all.iter().flat_map(|own| outlines(own, &mut known, shelf)).collect();
    // A point on each half of a tile.
    let points: Vec<[f64; 2]> = ways
        .iter()
        .flat_map(|own| own.windows(2))
        .flat_map(|two| {
            let way = [0, 1].map(|axis| two[1][axis] - two[0][axis]);
            let parts = (way[0].hypot(way[1]) / SIDE).ceil().max(1.0) as usize;
            let at = move |part: usize| part as f64 / parts as f64;
            (0..=parts).map(move |own| [0, 1].map(|axis| two[0][axis] + way[axis] * at(own)))
        })
        .collect();
    let free = |(number, (land, middle)): (usize, &(Land, [f64; 2]))| {
        let area = &areas.all[land.area];
        let is_near = |at: &[f64; 2]| (0..2).all(|own| (at[own] - middle[own]).abs() <= land.reach);
        let meets = |own: &&Vec<[f64; 2]>| {
            (0..2).all(|axis| {
                let along = own.iter().map(|own| own[axis] - middle[axis]);
                let low = along.clone().fold(f64::INFINITY, f64::min);
                low <= land.reach && along.fold(f64::NEG_INFINITY, f64::max) >= -land.reach
            })
        };
        let built: Vec<_> = built.iter().filter(meets).collect();
        let points: Vec<_> = points.iter().filter(|own| is_near(own)).collect();
        let is_taken = |[x, z]: [f64; 2]| {
            let at = [middle[0] + x, middle[1] + z];
            let drives = |own: &&[f64; 2]| (0..2).all(|axis| (own[axis] - at[axis]).abs() < SIDE);
            is_built(&built, at) || points.iter().any(drives)
        };
        let others = lands.iter().enumerate().filter(|own| own.0 != number).map(|own| own.1);
        let near: Vec<Near> = others
            .clone()
            .map(|(land, at)| Near {
                middle: [0, 1].map(|axis| at[axis] - middle[axis]),
                area: land.area,
            })
            .collect();
        let tiles_of = |land: &Land, [x, z]: [f64; 2]| -> Vec<[f64; 2]> {
            let tiles = areas.tiles(&areas.all[land.area], land.lines);
            tiles.iter().map(|own| [own.middle[0] + x, own.middle[1] + z]).collect()
        };
        let beside = |own: &&(Land, [f64; 2])| {
            (0..2).all(|axis| (own.1[axis] - middle[axis]).abs() < own.0.reach + land.reach)
        };
        let theirs: Vec<_> =
            others.filter(beside).flat_map(|own| tiles_of(&own.0, own.1)).collect();
        let is_shared = |own: &&[f64; 2]| {
            theirs.iter().any(|at| (0..2).all(|axis| (own[axis] - at[axis]).abs() < SIDE))
        };
        let shared = tiles_of(land, *middle).iter().filter(is_shared).count();
        let own = areas.counted(area, land.lines, is_taken, &near)?;
        Some(Free {
            area: land.area,
            share: own.free / own.all,
            needed: own.needed / own.all,
            shared,
        })
    };
    lands.iter().enumerate().filter_map(free).collect()
}
