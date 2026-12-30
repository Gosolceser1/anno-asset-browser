//! The games' own build grid under a model: its colours and its size, from what the game and the
//! building say.
use std::sync::Arc;

use std::collections::BTreeSet;

use anno_files::build_grid::{Around, Rules, Said};
use anno_files::game::Which;
use anno_render::build_grid::{Laid, Tiles};
use anno_render::ground::{Cover, Outline};

use crate::journal::tells;

/// What of it does not hang on the ground.
#[derive(Clone)]
pub struct Own {
    pub which: Which,
    pub rules: Arc<Rules>,
    pub said: Said,
    /// Where the building stands.
    pub region: Option<String>,
}

/// What one builds on now, for the grid of the game while one builds.
#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    /// The middle of the grid and the size of what lies there, in tiles and in the shown model.
    pub middle: [f64; 2],
    pub size: [f64; 2],
    /// Where a tile begins.
    pub start: [f64; 2],
    /// `Around::Owner`: modules are placed.
    pub around: Around,
    /// Tiles where one cannot build, counted from *start*.
    pub taken: BTreeSet<[i32; 2]>,
    /// Anno 117: the slanted grid.
    pub slanted: bool,
}

/// The grid of that *site*. None: not known, and the journal says why.
pub fn of_site(own: &Own, site: Site) -> Option<Laid> {
    let grid = own.rules.grid(&own.said, own.region.as_deref(), Some(site.size), site.around);
    let grid = grid.map_err(|why| tells(&format!("the game's grid, NOT FOUND: {why}"))).ok()?;
    let tiles = Tiles::of(own.which, site.slanted);
    Some(Laid { grid, tiles, start: site.start, middle: site.middle, taken: site.taken, cover: Cover::default() })
}

/// The grid around a building with that *plot*; *area*: the radius of the ground that it works on,
/// when that is shown. None: not known, and the journal says why.
pub fn laid(own: &Own, plot: &[Outline], area: Option<f64>) -> Option<Laid> {
    let end = |axis: usize, pick: fn(f64, f64) -> f64| {
        plot.iter().flatten().map(|own| own[axis]).reduce(pick)
    };
    let ends = [0, 1].map(|axis| end(axis, f64::min).zip(end(axis, f64::max)));
    let [size, start, middle] = match ends {
        [Some((left, right)), Some((near, far))] => {
            let middle = [(left + right) / 2.0, (near + far) / 2.0];
            [Some([right - left, far - near]), Some([left, near]), Some(middle)]
        }
        _ => [None; 3],
    };
    let around = area.map_or(Around::Building, Around::Area);
    let grid = own.rules.grid(&own.said, own.region.as_deref(), size, around);
    let grid = grid.map_err(|why| tells(&format!("the game's grid, NOT FOUND: {why}"))).ok()?;
    let tiles = Tiles::of(own.which, false);
    let [start, middle] = [start, middle].map(Option::unwrap_or_default);
    Some(Laid { grid, tiles, start, middle, taken: BTreeSet::new(), cover: Cover::default() })
}
