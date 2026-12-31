//! Which of the arrangements that the games ship for a farm (`anno_files::layouts`) stands there, in
//! a chain and when it is opened alone. The arrangements are the game's; WHICH ONE is OURS: Anno 117 ships up to 102 of a farm,
//! in the three cities of its benchmark, drawn around whatever stood there. Until 2026-12-31 the
//! first one was taken, however ragged: notches, tails and a gap beside the farm.
//!
//! Now: of those with the most modules the one whose drawn field is as large as the asset of the
//! farm says (its limit; the cities have half as large ones again, by their boosts) and has the
//! shortest outline together with the farm. A gap between the two makes it longer, as a notch does.
use std::collections::HashSet;

use anno_files::layouts::{Drawn, Layout};
use anno_files::modules::Owners;

/// The parts of a tile that a drawn field can cover each for itself.
const PARTS: usize = 4;

type Tile = [i32; 2];

/// The tiles that the *field* lies on, also in part, seen from the building, as in a scene.
fn tiles<'a>(own: &'a Layout, field: &'a Drawn) -> impl Iterator<Item = Tile> + 'a {
    let covered = field.covers.chunks(PARTS).enumerate().filter(|own| own.1.contains(&true));
    covered.map(|(at, _)| {
        let wide = field.size[0] / PARTS;
        let [right, down] = [(at % wide) as f32 + 0.5, (at / wide) as f32 + 0.5];
        let [x, _, z] = own.seen([field.corner[0] + right, 0.0, field.corner[1] + down]);
        // The picture is mirrored (`Stand::place`).
        [-x, z].map(|own| own.floor() as i32)
    })
}

/// How many sides of these *tiles* have none of them beside.
fn outline(tiles: &HashSet<Tile>) -> usize {
    let sides = [[1, 0], [-1, 0], [0, 1], [0, -1]];
    let open =
        |[x, z]: &Tile| sides.iter().filter(|by| !tiles.contains(&[x + by[0], z + by[1]])).count();
    tiles.iter().map(open).sum()
}

/// How many tiles the fields of that arrangement are too small, or too large by more than one: a
/// border that goes slantwise never comes out even. *limit*: what the asset says.
fn beside(own: &Layout, limit: Option<u32>) -> u32 {
    let fields = own.drawn.iter().filter(|own| !own.is_fence);
    let parts: usize = fields.map(|own| own.covers.iter().filter(|own| **own).count()).sum();
    let Some(limit) = limit.filter(|_| parts > 0) else { return 0 };
    let tiles = parts as f64 / PARTS as f64;
    let off = tiles - f64::from(limit);
    if (0.0..=1.0).contains(&off) { 0 } else { off.abs().ceil() as u32 }
}

/// The way around the modules that stand there, from middle to middle, with the building.
fn around(own: &Layout) -> f32 {
    let mut ends = [[0.0_f32; 2]; 2];
    for one in &own.placed {
        let [x, _, z] = own.seen(one.place);
        for (end, at) in ends.iter_mut().zip([x, z]) {
            *end = [end[0].min(at), end[1].max(at)];
        }
    }
    2.0 * ends.iter().map(|own| own[1] - own[0]).sum::<f32>()
}

/// Of *all* that are shipped for a farm the one for a chain. *ground*: that of the farm alone,
/// x and z.
pub fn chosen<'a>(
    all: &[&'a Layout],
    owners: &Owners,
    ground: [[f64; 2]; 2],
) -> Option<&'a Layout> {
    let many = |own: &Layout| own.placed.len() + own.drawn.len();
    let most = all.iter().map(|own| many(own)).max()?;
    let [x, z] = ground.map(|own| own[0].round() as i32..own[1].round() as i32);
    let worth = |own: &Layout| {
        let mut taken: HashSet<Tile> =
            x.clone().flat_map(|x| z.clone().map(move |z| [x, z])).collect();
        let fields = own.drawn.iter().filter(|own| !own.is_fence);
        let kind = fields.clone().next().and_then(|field| {
            let owner = owners.numbered(own.owner)?;
            let module = owner.modules.iter().find(|own| own.guid == field.guid)?;
            owner.limits.get(&module.kind).copied()
        });
        fields.for_each(|field| taken.extend(tiles(own, field)));
        (beside(own, kind), outline(&taken) as f32 + around(own))
    };
    let same = all.iter().filter(|own| many(own) == most).map(|own| (worth(own), *own));
    // The first of those that are alike.
    same.min_by(|(one, _), (next, _)| one.0.cmp(&next.0).then(one.1.total_cmp(&next.1)))
        .map(|own| own.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A field of whole tiles, *wide* in a row; those that are named are not covered.
    fn field(corner: [f32; 2], [wide, deep]: [usize; 2], without: &[usize]) -> Layout {
        let covers = (0..wide * deep * PARTS).map(|at| !without.contains(&(at / PARTS))).collect();
        let own = Drawn { corner, size: [wide * PARTS, deep], covers, ..Drawn::default() };
        Layout { drawn: vec![own], ..Layout::default() }
    }

    #[test]
    fn the_field_without_notches_and_gaps_is_taken() {
        // The farm has 2 x 2 tiles about the middle.
        let ground = [[-1.0, 1.0]; 2];
        let close = field([-1.0, 1.0], [3, 3], &[]);
        let far = field([-1.0, 3.0], [3, 3], &[]);
        let notched = field([-1.0, 1.0], [3, 4], &[1, 5, 9]);
        let owners = Owners::default();
        let is_close =
            |all: &[&Layout]| std::ptr::eq(chosen(all, &owners, ground).unwrap(), &close);
        assert!(is_close(&[&far, &notched, &close]) && is_close(&[&close, &notched, &far]));
        assert!(chosen(&[], &owners, ground).is_none());
    }

    #[test]
    fn a_field_as_large_as_its_asset_says_has_nothing_beside() {
        let own = field([0.0; 2], [3, 3], &[]);
        assert_eq!([9, 8, 7, 12].map(|own_limit| beside(&own, Some(own_limit))), [0, 0, 2, 3]);
        assert_eq!(beside(&own, None), 0);
    }

    #[test]
    fn a_turned_farm_sees_its_field_where_the_scene_has_it() {
        // A quarter: the sides stay as long.
        let mut own = field([1.0, -2.0], [2, 5], &[]);
        let long = |own: &Layout| outline(&tiles(own, &own.drawn[0]).collect());
        assert_eq!(long(&own), 14);
        own.turn = std::f32::consts::FRAC_PI_2;
        assert_eq!(long(&own), 14);
    }
}
