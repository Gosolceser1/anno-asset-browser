//! Which way a pulled street of Anno 117 takes while only right angles are allowed: the game's own
//! mode, `BuildMode:ToggleAllowedRotations` (Ctrl+Comma), number 1 at +0x880 of its build mode.
//!
//! Read in its exe on 2026-12-30 (jobs 169 and 228, each place read again before this was written):
//! - Direction: while the mouse is nearer to the middle of the first tile than
//!   `DirectionPrediction/Radius` * `Right::share` (0x143545790), the street begins along z when it
//!   is farther off along z, else along x (0x143542b90). Farther off that stays as it was.
//! - One way with one bend is wished for (0x143542260): along that direction first, then the rest.
//!   The search stays in the box of both ends and `BoundingRectBorder` tiles around it. Slantwise
//!   steps are not taken (0x1404e7219).
//! - A step costs A + v (0x1404e77e0), A = `LengthPriorityFactor` * `Right::length`; v is 0 for a
//!   step that begins on the wished way and goes along it (0x1404e7a60, either leg, also past its
//!   end), else `FollowPriorityFactor` * `Right::follow`. The cheapest way is taken (0x1404e6b30).
//! - `NoBuildingTouchedPenalty` comes to each step that has no building beside it (0x143577ec0).
//! - No way: it is looked for once more without asking what stands there (0x143560119), which gives
//!   the wished one; what may not be laid is then left out, tile by tile.
//!
//! NOT here: which tiles count as beside a step (0x14356e2a0), so the last penalty comes to every
//! step, and of two ways around a building with the same cost the game may take the other one; the
//! end that is drawn to a street nearby (0x1435616b0); `ProximityPriorityFactor` and
//! `LateDiversionPriorityFactor`, which no shipped file sets: with one of them this is NOT FOUND.
//! And the way that also goes slantwise, the mode the game begins with: no slanted piece is there
//! to lay yet.
use std::cmp::Reverse;
use std::collections::BinaryHeap;

use anno_files::cfg::Node;
use anno_files::program::Program;

use super::street_way::{Ground, STEPS, Tile, bent};

/// The numbers of the tool, from properties.xml and the exe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Right {
    border: i32,
    /// What a step on the wished way costs, and one beside it.
    on: u64,
    beside: u64,
    /// So near to the first tile the mouse says how it begins.
    radius: f64,
}

/// Multiplies `LengthPriorityFactor` (0x143542260).
const LENGTH: (u64, &str) = (0x1_4354_230E, "45 69 78 68 ?? ?? ?? ?? ff c0 03 c2 8b d3");
/// Multiplies `FollowPriorityFactor` (the same function).
const FOLLOW: (u64, &str) = (0x1_4354_231F, "41 6b 40 64 ?? f7 da 44 89 7d c0");
/// Multiplies the radius (0x143545790).
const SHARE: (u64, &str) =
    (0x1_4354_57D0, "c5 fa 10 40 78 c5 fa 59 35 ?? ?? ?? ?? c5 fa 10 0f c5 f8 57 c0");

impl Right {
    /// *tool*: `MeshGraphStyle/ConnectionTool` with the defaults of the game.
    pub fn read(program: &Program, tool: &Node) -> Option<Self> {
        let number = |name: &str| tool.number(name);
        if ["proximitypriorityfactor", "latediversionpriorityfactor"]
            .iter()
            .any(|own| number(own).is_some_and(|own| own != 0.0))
        {
            return None;
        }
        let whole = |own: f64| (own >= 0.0).then_some(own as u64);
        let length = program.located(LENGTH.0, LENGTH.1)?.1;
        let length = u32::from_le_bytes(length.get(4..8)?.try_into().ok()?);
        let follow = *program.located(FOLLOW.0, FOLLOW.1)?.1.get(4)?;
        let (at, code) = program.located(SHARE.0, SHARE.1)?;
        let far = i32::from_le_bytes(code.get(9..13)?.try_into().ok()?);
        let share = program.exactly::<4>((at + 13).checked_add_signed(far.into())?)?;
        let alone = whole(number("nobuildingtouchedpenalty")?)?;
        let on = whole(number("lengthpriorityfactor")?)? * u64::from(length) + alone;
        let beside = whole(number("followpriorityfactor")?)? * u64::from(follow);
        let radius = tool.child("directionprediction")?.number("radius")?;
        Some(Self {
            border: number("boundingrectborder")? as i32,
            on,
            beside: on + beside,
            radius: radius * f64::from(f32::from_le_bytes(share)),
        })
    }

    /// Whether it begins along z, with the mouse at *to*; None: too far off to change that.
    pub fn begins_along_z(&self, from: Tile, to: [f64; 2]) -> Option<bool> {
        let [x, z] = [0, 1].map(|axis| to[axis] - (f64::from(from[axis]) + 0.5));
        (x * x + z * z < self.radius * self.radius).then_some(z.abs() > x.abs())
    }

    /// The tiles from the one to the other, both with it.
    pub fn goes(
        &self,
        (from, to): (Tile, Tile),
        is_z_first: bool,
        ground: impl Fn(Tile) -> Ground,
    ) -> Vec<Tile> {
        self.route((from, to), is_z_first, ground).unwrap_or_else(|| bent(from, to, is_z_first))
    }

    fn route(
        &self,
        (from, to): (Tile, Tile),
        is_z_first: bool,
        ground: impl Fn(Tile) -> Ground,
    ) -> Option<Vec<Tile>> {
        let least = [0, 1].map(|axis| from[axis].min(to[axis]) - self.border);
        let size = [0, 1].map(|axis| (from[axis] - to[axis]).abs() + 2 * self.border + 1);
        let place = |own: Tile| {
            let [x, z] = [0, 1].map(|axis| own[axis] - least[axis]);
            let is_in = (0..size[0]).contains(&x) && (0..size[1]).contains(&z);
            is_in.then(|| (z * size[0] + x) as usize)
        };
        let (one, two) = if is_z_first { (1, 0) } else { (0, 1) };
        let mut bend = from;
        bend[one] = to[one];
        // A leg goes on for ever; one without a length goes as the exe has it, to the smaller side.
        let legs = [(one, from), (two, bend)].map(|(axis, begins)| {
            let way = if to[axis] > from[axis] { 1 } else { -1 };
            (axis, way, begins)
        });
        let is_on = |at: Tile, step: Tile| {
            legs.iter().any(|&(axis, way, begins)| {
                step[axis] == way
                    && (at[axis] - begins[axis]) * way >= 0
                    && at[1 - axis] == begins[1 - axis]
            })
        };
        let mut costs: Vec<Option<(u64, Tile)>> = vec![None; (size[0] * size[1]) as usize];
        costs[place(from)?] = Some((0, from));
        let mut open = BinaryHeap::from([Reverse((0_u64, 0_u32, from))]);
        let mut many = 0;
        while let Some(Reverse((cost, _, at))) = open.pop() {
            if at == to {
                let (mut all, mut at) = (vec![to], to);
                while at != from {
                    at = costs[place(at)?]?.1;
                    all.push(at);
                }
                all.reverse();
                return Some(all);
            }
            if costs[place(at)?].is_some_and(|own| own.0 < cost) {
                continue; // a cheaper way to it was found since
            }
            for step in STEPS {
                let next = [at[0] + step[0], at[1] + step[1]];
                let Some(own) = place(next).filter(|_| ground(next) != Ground::Blocked) else {
                    continue;
                };
                let cost = cost + if is_on(at, step) { self.on } else { self.beside };
                if costs[own].is_none_or(|own| cost < own.0) {
                    costs[own] = Some((cost, at));
                    many += 1;
                    open.push(Reverse((cost, many, next)));
                }
            }
        }
        None
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// As Anno 117 has them: 100 * 379 + 1000, and 50 * 100 more beside the way; 6 * 0.5.
    pub const RIGHT: Right = Right { border: 8, on: 38_900, beside: 43_900, radius: 3.0 };

    #[test]
    fn it_bends_once_and_goes_around_a_building() {
        let free = |_| Ground::Free;
        for to in [[9, 6], [-9, 6], [9, -6], [-4, -7], [5, 0], [0, -5], [0, 0]] {
            for is_z_first in [false, true] {
                let own = RIGHT.goes(([0, 0], to), is_z_first, free);
                assert_eq!(own, bent([0, 0], to, is_z_first), "{to:?} {is_z_first}");
            }
        }
        let wall = |own: Tile| {
            if own[0] == 4 && (-3..=3).contains(&own[1]) { Ground::Blocked } else { Ground::Free }
        };
        let own = RIGHT.goes(([0, 0], [8, 0]), false, wall);
        assert_eq!(own.len(), 9 + 8, "the shortest way around it");
        assert!(own.iter().all(|own| wall(*own) == Ground::Free));
        // A wall wider than the box: over it, and what may not be laid is left out later.
        let shut = |own: Tile| if own[0] == 4 { Ground::Blocked } else { Ground::Free };
        assert_eq!(RIGHT.goes(([0, 0], [8, 0]), false, shut), bent([0, 0], [8, 0], false));
    }

    #[test]
    fn near_to_its_first_tile_the_mouse_says_how_it_begins() {
        assert_eq!(RIGHT.begins_along_z([0, 0], [0.7, 2.0]), Some(true));
        assert_eq!(RIGHT.begins_along_z([0, 0], [2.0, 0.7]), Some(false));
        assert_eq!(RIGHT.begins_along_z([0, 0], [0.5, 3.5]), None);
    }
}
