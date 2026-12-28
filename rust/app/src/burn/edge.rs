//! The edge of the burning hole: ragged, charred, glowing. The twin of app/burn_edge.py; how it
//! looks is in scene.frag (u_burn, u_glow).

use anno_effects::shape::Way;

const SCORCH: f64 = 0.8; // seconds in which the wall only darkens, before it opens
/// Until the hole has burned open.
pub const SECONDS: f64 = 4.4;
const FIRST_SHARE: f64 = 0.01; // of its size: how it starts
/// From the last flame until the embers are dull.
pub const COOLING: f64 = 2.5;
const DULL: f64 = 0.3; // how hot they stay: the edge can still be told from the wall
// Of the model's diagonal.
const RAGGED: f64 = 0.036;
const CELL: f64 = 0.05;
const CHARRED: f64 = 0.07;
const LIT: f64 = 0.22;
const RAGGED_OF_HOLE: f64 = 0.3; // at most: a small hole keeps its shape
/// The last flame is out so long after it was lit: 0.4 s after it is open they begin to die down.
pub const OUT: f64 = SECONDS + 0.4 + 1.1;

/// In the model's units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burn {
    /// How far the edge goes in and out.
    pub ragged: f64,
    /// How large its bays are.
    pub cell: f64,
    /// How far from the edge the walls are charred.
    pub charred: f64,
}

impl Burn {
    /// *radius*: of the open hole; *opened*: the share it has now. The char runs ahead of the
    /// hole, so it is there before the wall opens.
    pub fn of(diagonal: f64, radius: f64, opened: f64) -> Self {
        let ahead = (0.35 + opened).min(1.0);
        Self {
            ragged: (RAGGED * diagonal).min(RAGGED_OF_HOLE * radius * opened),
            cell: CELL * diagonal,
            charred: (CHARRED * diagonal).min(radius) * ahead,
        }
    }
}

/// The share of its size that a hole has *seconds* after it was lit: it catches slowly, spreads,
/// and dies away at its edge.
pub fn opened(seconds: f64) -> f64 {
    let way = ((seconds - SCORCH) / (SECONDS - SCORCH)).clamp(0.0, 1.0);
    FIRST_SHARE + (1.0 - FIRST_SHARE) * way * way * (3.0 - 2.0 * way)
}

/// The seconds after which a hole has *share* of its size (`opened`, backwards).
pub fn reaches(share: f64) -> f64 {
    let share = ((share - FIRST_SHARE) / (1.0 - FIRST_SHARE)).clamp(0.0, 1.0);
    SCORCH + (SECONDS - SCORCH) * (0.5 - ((1.0 - 2.0 * share).asin() / 3.0).sin())
}

/// How large the hole is when its edge comes to a point *away* from its centre where the edge is
/// ragged by *wave* (-1 to 1); *burn*: of the open hole.
pub fn radius_at(away: f64, wave: f64, burn: &Burn) -> f64 {
    let small = away / (1.0 - RAGGED_OF_HOLE * wave);
    if small * RAGGED_OF_HOLE <= burn.ragged { small } else { away + wave * burn.ragged }
}

/// The waves of the edge, large to small: how much finer each is, and its share.
const WAVES: [(f64, f64); 4] = [(0.45, 0.42), (1.1, 0.30), (2.9, 0.18), (7.7, 0.10)];

/// The same noise as burn_hash in scene.frag, for what is found without the card.
fn hash_of([x, y, z]: [i64; 3]) -> f64 {
    let own = x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663) ^ z.wrapping_mul(83_492_791);
    let own = own as u32;
    let own = (own ^ (own >> 13)).wrapping_mul(1_540_483_477);
    f64::from((own ^ (own >> 15)) & 0xFF_FFFF) / 16_777_216.0
}

fn noise(at: Way) -> f64 {
    let cell = at.map(f64::floor);
    let [u, v, w] = [0, 1, 2].map(|axis| {
        let part = at[axis] - cell[axis];
        part * part * (3.0 - 2.0 * part)
    });
    let [i, j, k] = cell.map(|own| own as i64);
    let mut found = 0.0;
    for (dz, share_z) in [(0, 1.0 - w), (1, w)] {
        for (dy, share_y) in [(0, 1.0 - v), (1, v)] {
            let near = hash_of([i, j + dy, k + dz]);
            let far = hash_of([i + 1, j + dy, k + dz]);
            found += share_z * share_y * (near + (far - near) * u);
        }
    }
    found
}

/// -1 to 1: burn_ragged of scene.frag.
pub fn ragged(point: Way, cell: f64) -> f64 {
    let at = point.map(|own| own / cell + 64.0);
    let one = |(fine, share): (f64, f64)| noise(at.map(|own| own * fine)) * share;
    WAVES.into_iter().map(one).sum::<f64>() * 2.0 - 1.0
}

/// How the fire shines *seconds* after the hole was lit: the heat of the embers and the light on
/// the walls around, 0 to 1, how far that reaches, and the seconds the fire has played.
pub fn glow(seconds: f64, diagonal: f64, clock: f64) -> [f64; 4] {
    let starts = (seconds.max(0.0) / SCORCH).min(1.0);
    let cooled = ((seconds - SECONDS).max(0.0) / (OUT + COOLING - SECONDS)).min(1.0);
    let light = starts * ((OUT - seconds).max(0.0) / (OUT - SECONDS)).min(1.0);
    [starts * (1.0 - (1.0 - DULL) * cooled), light, LIT * diagonal, clock]
}

#[cfg(test)]
mod tests {
    use super::*;

    // What app/burn_edge.py finds.
    const WAVE: f64 = -0.39279495236583584;
    const LATER: f64 = 3.0844224416211015;

    #[test]
    fn it_catches_slowly_and_its_embers_stay_dull() {
        assert_eq!([opened(0.0), opened(SCORCH), opened(SECONDS)], [0.01, 0.01, 1.0]);
        assert_eq!(glow(0.0, 10.0, 0.0), [0.0, 0.0, LIT * 10.0, 0.0]);
        let [heat, light, ..] = glow(OUT + COOLING, 10.0, 3.0);
        assert!((heat - DULL).abs() < 1e-12 && light == 0.0);
    }

    #[test]
    fn the_noise_is_that_of_python() {
        assert!((ragged([1.3, 2.7, -4.1], 0.9) - WAVE).abs() < 1e-12);
        assert!((reaches(opened(2.0)) - 2.0).abs() < 1e-9);
        assert!((reaches(0.7) - LATER).abs() < 1e-12);
    }

    #[test]
    fn a_small_hole_keeps_its_shape_and_the_char_runs_ahead() {
        let own = Burn::of(100.0, 2.0, 0.5);
        assert!((own.ragged - 0.3).abs() < 1e-12 && own.cell == 5.0);
        assert!((own.charred - 1.7).abs() < 1e-12);
    }
}
