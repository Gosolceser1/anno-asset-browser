//! The streets of Anno 117 as a player lays them: from the way to the pieces along it. A street has no picture for each
//! tile, as in Anno 1800: it is a net of nodes and links, and each node picks its piece by how many links it has and by
//! the angles between them. The pieces are .cfg files in one folder, known by their endings.
//!
//! Which piece a node gets (0x1423cfcd0, F = 1/8 of a turn, counted from link to link in the order of their directions):
//! one link: an end; two links straight on, one of them short: two half pieces; two links at a right angle, one of them
//! short: `_c`; two longer links at any angle but 1 F: a row of straight pieces across the corner; three links with
//! 2 F, 2 F and 4 F: `_t`, with 2 F, 3 F and 3 F: `_y`; four with 2 F each: `_x`; none: `_1x1`. Everything else is a fan
//! of pieces, which protected code puts together: NOT FOUND, and told. The links still reach the middle of such a node.
//!
//! A piece stands in its node and looks along one of the links (0x1423d5b90): yaw = direction - a quarter, turned by
//! (0, -sin(yaw / 2), 0, cos(yaw / 2)), so that its own +z lies along the link.
//!
//! What lies between two nodes (0x14248cf00, 0x14248bc10): from where the piece of the one ends to where that of the
//! other begins, always the longest straight piece that still fits; what is left over in the end gets the shortest one
//! when it is longer than half of it (0x1423d6690). Then all of them are stretched to fill the link (`Stretch`).
//!
//! The row across a corner lies on a curve: `street_bend`.
//! Not known, and told where it counts: which of two different streets gives the piece of the node where they meet.
use std::collections::{HashMap, HashSet};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI, TAU};

use crate::cfg::{Node, Place, resolved};
use crate::game::Game;
use crate::inherited::{self, Assets};
use crate::program::Program;
use crate::street_bend::{Bend, Lengths, Stretch};

mod fan_rules;
mod fans;
mod nets;
mod wedges;

use fan_rules::Rule;
use fans::{INNER, OUTER};
use nets::{Gate, Net};

/// The function that makes the list of the endings, from its first instruction on, and how long it is.
const ENDINGS: (u64, &str, usize) = (
    0x1_4034_4590,
    "48 83 ec 28 41 b8 0d 00 00 00 48 8d 15 ?? ?? ?? ?? 48 8d 0d ?? ?? ?? ?? e8 ?? ?? ?? ?? 90 c5 f9 ef c0 \
     c5 f8 11 05 ?? ?? ?? ?? c5 f1 ef c9 c5 fa 7f 0d ?? ?? ?? ?? 41 b8 18 00 00 00 48 8d 15 ?? ?? ?? ?? \
     48 8d 0d ?? ?? ?? ?? e8 ?? ?? ?? ?? 90 c5 f9 ef c0 c5 f8 11 05 ?? ?? ?? ?? c5 f1 ef c9 \
     c5 fa 7f 0d ?? ?? ?? ?? 41 b8 18 00 00 00",
    1296,
);
/// The function that says how many eighths of a turn an angle is, and how long it is.
const EIGHTHS: (u64, &str, usize) = (
    0x1_4248_A790,
    "c5 fa 5e 0d ?? ?? ?? ?? c5 fa 10 05 ?? ?? ?? ?? c5 f8 2f c1 73 78 c5 fa 10 05 ?? ?? ?? ?? \
     c5 f8 2f c1 72 03 32 c0 c3",
    145,
);
/// Says which ending the piece of each kind has, and takes the two tables from which its width comes; they are numbers
/// from the beginning of the program on.
const PIECES: (u64, &str) = (
    0x1_423D_5FD1,
    "c7 45 67 ?? ?? ?? ?? c7 45 6b ?? ?? ?? ?? 0f b6 4c 0d 67 c4 c1 7a 10 84 c7 ?? ?? ?? ?? \
     66 c7 45 c0 00 00 c6 45 c2 00 c4 c1 7a 59 8c 8f ?? ?? ?? ??",
);
/// Takes how much farther out than its width a row across a corner begins.
const FARTHER: (u64, &str) =
    (0x1_423D_4B94, "c5 7a 10 15 ?? ?? ?? ?? c4 41 7a 58 da c5 fa 10 8e b8 00 00 00 c5 a2 59 c6");
/// Takes the least width of such a row.
const LEAST: (u64, &str) = (
    0x1_423D_6484,
    "c5 fa 10 05 ?? ?? ?? ?? c5 78 28 54 24 60 c5 78 28 4c 24 70 c5 78 28 84 24 80",
);
/// Takes the part of a link that such a row may use, when the other end has a piece too.
const PART: (u64, &str) =
    (0x1_423D_60A6, "c5 7a 10 15 ?? ?? ?? ?? c5 7a 10 05 ?? ?? ?? ?? d1 e8 a8 01");
/// Takes what is kept free of a link whose far end has another link an eighth of a turn beside it.
const KEPT: (u64, &str) = (0x1_423D_6287, "c5 7a 10 0d ?? ?? ?? ??");
/// Takes how long the unit is in which the names of the straight pieces tell their lengths.
const UNIT: (u64, &str) = (0x1_4248_90BC, "c5 fa 10 3d ?? ?? ?? ?? 41 83 fc 1a 0f 8d");
/// Takes how much of the shortest piece has to be free for it.
const SHORTEST: (u64, &str) =
    (0x1_423D_67B1, "c5 fa 10 41 08 c5 fa 59 05 ?? ?? ?? ?? c5 f8 2f e8 77 07 80 7c 24 78 00");
/// Takes how long the sides of a little square of streets are at most, all of whose corners are filled.
const SQUARE: (u64, &str) = (
    0x1_423D_1CCF,
    "41 80 ff 02 73 14 c5 fa 10 05 ?? ?? ?? ?? c5 f8 2f c7 72 06 c5 f8 2f c6 73 09",
);
/// Takes the table that has the ending of the piece for each angle between two links of a node that no piece fits.
const CORNERS: (u64, &str) = (
    0x1_423D_3850,
    "4c 8d 05 ?? ?? ?? ?? 43 0f b6 8c 07 ?? ?? ?? ?? b8 08 00 00 00 49 8b d6 88 0c 02",
);
/// Takes how long the two half pieces are.
const HALF: (u64, &str) =
    (0x1_423D_423E, "c5 fa 10 35 ?? ?? ?? ?? 44 88 7c 24 30 48 8b cb c5 fa 11 74 24 28 4d 8b 00");

/// The places in the list of endings that the rules ask for by number.
const STRAIGHT: usize = 0;
/// `_o`: a set of pieces that has it uses it for 3 eighths. No street of the game does.
const WIDE_BEND: usize = 18;
const ALONE: usize = 22;
/// The `MeshGraphType` of what alone lies above the ground.
const AQUEDUCT: &str = "Aqueduct";
fn float(program: &Program, at: u64, code: &[u8], place: usize) -> Option<f64> {
    let way = i32::from_le_bytes(code.get(place..place + 4)?.try_into().ok()?);
    let from = (at + place as u64 + 4).checked_add_signed(way.into())?;
    Some(f32::from_le_bytes(program.exactly(from)?).into())
}

/// What stands only in the program.
#[derive(Clone, Debug, PartialEq)]
struct Numbers {
    endings: Vec<String>,
    /// Up to which part of a turn an angle still is none, one, two .. eighths.
    eighths: [f64; 8],
    /// The ending of the piece of each kind, and how wide each ending is.
    kinds: [u8; 8],
    widths: Vec<f64>,
    /// The nets that each ending is loaded for, a bit each, and the row of this one.
    masks: Vec<u8>,
    net: Net,
    /// How far a length may be from whole steps.
    loose: f64,
    /// The ending of the piece in a gap of one eighth, of two .. eight; past the endings: none.
    corners: [usize; 8],
    /// The special cases beside a small triangle.
    rules: Vec<Rule>,
    farther: f64,
    least: f64,
    part: f64,
    kept: f64,
    unit: f64,
    shortest: f64,
    half: f64,
    square: f64,
}

impl Numbers {
    /// Those of each net of the game, with its name.
    fn read(game: &Game) -> Option<Vec<(String, Self)>> {
        let program = Program::open(&game.exe()).ok()?;
        let one = |(at, pattern): (u64, &str), place: usize| {
            let (at, code) = program.located(at, pattern)?;
            float(&program, at, &code, place)
        };
        let at = program.located(ENDINGS.0, ENDINGS.1)?.0;
        let code = program.read(at, ENDINGS.2)?;
        let texts =
            code.windows(7).enumerate().filter(|own| own.1.starts_with(&[0x48, 0x8D, 0x15]));
        let text = |(place, own): (usize, &[u8])| {
            let way = i32::from_le_bytes(own[3..7].try_into().ok()?);
            program.wide_text((at + place as u64 + 7).checked_add_signed(way.into())?)
        };
        let endings: Vec<String> = texts.map(text).collect::<Option<_>>()?;
        let is_one = |own: &String| own.starts_with('_') && own.ends_with(".cfg");
        if endings.len() <= ALONE || !endings.iter().all(is_one) {
            return None;
        }
        let at = program.located(EIGHTHS.0, EIGHTHS.1)?.0;
        let code = program.read(at, EIGHTHS.2)?;
        let takes = code.windows(4).enumerate().filter(|own| own.1 == [0xC5, 0xFA, 0x10, 0x05]);
        let eighths: Option<Vec<f64>> =
            takes.map(|own| float(&program, at, &code, own.0 + 4)).collect();
        let code = program.located(PIECES.0, PIECES.1)?.1;
        let table = |place: usize| -> Option<u64> {
            let own = u32::from_le_bytes(code.get(place..place + 4)?.try_into().ok()?);
            Some(program.base + u64::from(own))
        };
        let (scales, widths) = (table(25)?, table(45)?);
        let number = |at: u64| Some(f64::from(f32::from_le_bytes(program.exactly(at)?)));
        let widths = (0..endings.len() as u64).map(|own| number(widths + 4 * own));
        let corners = program.located(CORNERS.0, CORNERS.1)?.1;
        let corners = u32::from_le_bytes(corners.get(12..16)?.try_into().ok()?);
        let corners: [u8; 8] = program.exactly(program.base + u64::from(corners))?;
        let mut kinds = [0; 8];
        kinds[..4].copy_from_slice(&code[3..7]);
        kinds[4..].copy_from_slice(&code[10..14]);
        let (masks, loose) = nets::loads(&program, endings.len())?;
        // The width is the third number of a row.
        let nets = nets::read(&program, game, scales - 8)?;
        let all = Self {
            endings,
            masks,
            loose,
            net: Net::default(),
            eighths: eighths?.try_into().ok()?,
            kinds,
            corners: corners.map(usize::from),
            rules: fan_rules::read(&program)?,
            widths: widths.collect::<Option<_>>()?,
            farther: one(FARTHER, 4)?,
            least: one(LEAST, 4)?,
            part: one(PART, 12)?,
            kept: one(KEPT, 4)?,
            unit: one(UNIT, 4)?,
            shortest: one(SHORTEST, 9)?,
            half: one(HALF, 4)?,
            square: one(SQUARE, 10)?,
        };
        let of = |(name, net): (String, Net)| {
            let widths = all.widths.iter().map(|own| own * net.scale).collect();
            (name, Self { net, widths, ..all.clone() })
        };
        Some(nets.into_iter().map(of).collect())
    }

    /// How many eighths of a turn an *angle* is; 0 and 8 are the same.
    fn eighth(&self, angle: f64) -> usize {
        let part = angle / TAU;
        self.eighths.iter().position(|most| part <= *most).unwrap_or(0)
    }
}

/// The pieces of one folder.
#[derive(Clone, Debug, Default, PartialEq)]
struct Set {
    /// For each ending its files, with how long they are, the shortest first.
    all: Vec<Vec<(f64, String)>>,
}

impl Set {
    fn read(folder: &str, numbers: &Numbers, game: &Game) -> Self {
        let mut all = vec![Vec::new(); numbers.endings.len()];
        let folder = format!("{}/", folder.trim_end_matches('/'));
        for name in game.names() {
            let Some(rest) = name.strip_prefix(&folder).filter(|own| !own.contains('/')) else {
                continue;
            };
            let end = |own: &String| rest.strip_suffix(own.as_str());
            let Some((place, before)) =
                numbers.endings.iter().enumerate().find_map(|own| Some((own.0, end(own.1)?)))
            else {
                continue;
            };
            if !numbers.loads(place) {
                continue;
            }
            let digits = before.get(before.len().saturating_sub(2)..).unwrap_or_default();
            let length = digits.parse::<u32>().map_or(0.0, |own| f64::from(own) * numbers.unit);
            all[place].push((length, name.to_owned()));
        }
        for own in &mut all {
            own.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        }
        Self { all }
    }

    fn first(&self, ending: usize) -> Option<&str> {
        self.all.get(ending)?.first().map(|own| own.1.as_str())
    }

    /// The straight piece with that *ending* for a way of which so much is *free*. *must*: one has to be there, however short the way is.
    /// *goes*: whether a length may be used at all.
    fn fits(
        &self,
        ending: usize,
        free: f64,
        (must, shortest): (bool, f64),
        goes: impl Fn(f64) -> bool,
    ) -> Option<&(f64, String)> {
        let all = self.all.get(ending)?;
        // Lengths are sums of the game's small numbers, which are a little off.
        let long = all.iter().rev().find(|own| own.0 <= free + 1e-5 && goes(own.0));
        long.or_else(|| all.first().filter(|own| must || free > own.0 * shortest))
            .filter(|own| own.0 > 0.0)
    }
}

/// What the settings say of one street, wall, hedge ..
#[derive(Clone, Debug, Default, PartialEq)]
struct Street {
    /// The skins, 0 for none, and the folder with the pieces of each.
    sets: Vec<(i64, String)>,
    /// The place of its net in `Streets::nets`.
    net: usize,
    gate: Option<Gate>,
    /// What the game shows of it on the mouse, before it is pulled.
    preview: String,
    /// What lies between it and a house where it runs slanted.
    wedges: Option<wedges::Files>,
    /// How high above flat ground an aqueduct lies: `MinimumHeight` of its `AqueductHeightLimits` (reader 0x142a62200), which the
    /// program adds to the height of the ground (0x142ec3f5b, 0x142ec4034). What it adds for a slope is 0 there.
    high: Option<f64>,
    /// What of its own kind takes its place where a street goes through it: `CrossingReplacements/Street/Style` (reader
    /// 0x1426f2540).
    at_street: Option<i64>,
}

/// A piece, with where it stands; x and z in tiles.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub street: i64,
    pub cfg: String,
    pub place: Place,
    /// The curve that its mesh is laid along instead of standing there.
    pub bend: Option<Bend>,
}

/// One straight part of a way. A street on one tile alone begins and ends in the same place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub street: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Way {
    pub pieces: Vec<Piece>,
    pub notes: Vec<String>,
}

/// All streets of the game, and its other nets: walls, hedges, aqueducts ..
#[derive(Default)]
pub struct Streets {
    /// By their names. None: NOT FOUND in the program, and nothing is laid.
    nets: Vec<(String, Numbers)>,
    /// None: NOT FOUND in the shader, and the pieces across a corner stand on a straight line.
    lengths: Option<Lengths>,
    /// None: NOT FOUND in the program, and no wedge is laid.
    wedges: Option<wedges::Numbers>,
    all: HashMap<i64, (Street, Set)>,
}

/// What a node is, with the link that its piece looks along.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// The number of the kind in the game, 1 to 6.
    Piece(usize, usize),
    Halves,
    Row,
    Alone,
    Fan,
    Nothing,
}

struct Arm {
    link: usize,
    /// The direction away from the node, from 0 to a whole turn.
    way: f64,
    far: usize,
    long: f64,
}

struct Knot {
    at: [f64; 2],
    arms: Vec<Arm>,
}

/// So close together two places are one.
const SAME: f64 = 1e-4;

fn apart(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Where a piece stands that looks along *way*.
fn stands([x, z]: [f64; 2], way: f64) -> Place {
    let half = (way - FRAC_PI_2) / 2.0;
    Place {
        position: [x, 0.0, z],
        rotation: [0.0, -half.sin(), 0.0, half.cos()],
        ..Place::default()
    }
}

/// A half strip there: *is_back*: turned by half a turn, it lies on the other side of the way.
fn half_stands(at: [f64; 2], way: f64, is_back: bool) -> Place {
    stands(at, if is_back { way + PI } else { way })
}

/// Whether a way goes from corner to corner of the tiles: on it a strip inside a filled square is narrower
/// (`SCALE_WIDTH_FLAG` of functions_spline.fxh).
fn is_slanted(way: f64) -> bool {
    (way / TAU * 8.0).round().rem_euclid(2.0) == 1.0
}

/// The links cut where another one ends on them or crosses them, each once.
fn cut(all: &[Link]) -> Vec<Link> {
    let mut found: Vec<Link> = Vec::new();
    for own in all {
        let long = apart(own.from, own.to);
        let way = [own.to[0] - own.from[0], own.to[1] - own.from[1]];
        let mut cuts = vec![0.0, 1.0];
        for other in all.iter().filter(|_| long > SAME) {
            for end in [other.from, other.to] {
                let far = [end[0] - own.from[0], end[1] - own.from[1]];
                let part = (far[0] * way[0] + far[1] * way[1]) / (long * long);
                let there = [own.from[0] + part * way[0], own.from[1] + part * way[1]];
                if (0.0..=1.0).contains(&part) && apart(there, end) < SAME {
                    cuts.push(part);
                }
            }
            let else_way = [other.to[0] - other.from[0], other.to[1] - other.from[1]];
            let turned = way[0] * else_way[1] - way[1] * else_way[0];
            if turned.abs() > SAME {
                let far = [other.from[0] - own.from[0], other.from[1] - own.from[1]];
                let here = (far[0] * else_way[1] - far[1] * else_way[0]) / turned;
                let there = (far[0] * way[1] - far[1] * way[0]) / turned;
                if (0.0..=1.0).contains(&here) && (0.0..=1.0).contains(&there) {
                    cuts.push(here);
                }
            }
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup_by(|a, b| (*a - *b).abs() * long < SAME);
        let at = |part: f64| [own.from[0] + part * way[0], own.from[1] + part * way[1]];
        let parts: Vec<Link> = if long > SAME {
            cuts.windows(2).map(|two| Link { from: at(two[0]), to: at(two[1]), ..*own }).collect()
        } else {
            vec![*own]
        };
        for one in parts {
            let is_known = |other: &Link| {
                apart(other.from, one.from) + apart(other.to, one.to) < SAME
                    || apart(other.from, one.to) + apart(other.to, one.from) < SAME
            };
            if !found.iter().any(is_known) {
                found.push(one);
            }
        }
    }
    found
}

fn knots(links: &[Link]) -> (Vec<Knot>, Vec<[usize; 2]>) {
    let mut found: Vec<Knot> = Vec::new();
    let mut ends = Vec::new();
    for own in links {
        ends.push([own.from, own.to].map(|at| {
            found.iter().position(|own| apart(own.at, at) < SAME).unwrap_or_else(|| {
                found.push(Knot { at, arms: Vec::new() });
                found.len() - 1
            })
        }));
    }
    for (link, [from, to]) in ends.iter().copied().enumerate().filter(|own| own.1[0] != own.1[1]) {
        for (own, far) in [(from, to), (to, from)] {
            let (a, b) = (found[own].at, found[far].at);
            let way = (b[1] - a[1]).atan2(b[0] - a[0]).rem_euclid(TAU);
            found[own].arms.push(Arm { link, way, far, long: apart(a, b) });
        }
    }
    found.iter_mut().for_each(|own| own.arms.sort_by(|a, b| a.way.total_cmp(&b.way)));
    (found, ends)
}

impl Numbers {
    /// From each link of a node to the next, how many eighths.
    fn gaps(&self, own: &Knot) -> Vec<usize> {
        let many = own.arms.len();
        let one = |at: usize| (own.arms[(at + 1) % many].way - own.arms[at].way).rem_euclid(TAU);
        (0..many).map(|at| self.eighth(one(at))).collect()
    }

    /// Whether the right angle from the link *at* to the next is the corner of a little square: 0x1423d1a20.
    fn is_square(&self, all: &[Knot], own: &Knot, at: usize) -> bool {
        let (a, b) = (&own.arms[at], &own.arms[(at + 1) % own.arms.len()]);
        let turns = |arm: &Arm, is_before: bool| {
            let gaps = self.gaps(&all[arm.far]);
            let here = all[arm.far].arms.iter().position(|own| own.link == arm.link).unwrap_or(0);
            let here = if is_before { here + gaps.len() - 1 } else { here };
            (1..=2).contains(&gaps[here % gaps.len()])
        };
        a.long <= self.square + SAME
            && b.long <= self.square + SAME
            && turns(a, true)
            && turns(b, false)
    }

    /// What a node becomes: 0x1423cfcd0, for a street.
    fn kind(&self, all: &[Knot], own: &Knot, (has_wide_bend, is_gate): (bool, bool)) -> Kind {
        if !self.loads(self.corners[0]) {
            return self.kind_of_net(all, own, (has_wide_bend, is_gate));
        }
        let gaps = self.gaps(own);
        let is_filled = (0..gaps.len()).any(|at| gaps[at] == 2 && self.is_square(all, own, at));
        // The game counts from 0 for one eighth and has 7 for none.
        let many = |eighths: usize| gaps.iter().filter(|own| **own == eighths).count();
        let place = |eighths: usize| gaps.iter().position(|own| *own == eighths).unwrap_or(0);
        match gaps.len() {
            0 => Kind::Alone,
            1 => Kind::Piece(6, 0),
            2 => {
                let is_short = own.arms.iter().any(|own| self.net.long > 0.5 * own.long);
                let is_wide = has_wide_bend && many(3) == 1;
                match gaps[0] {
                    _ if is_wide && !is_filled => Kind::Piece(2, 1 - place(3)),
                    0 | 1 | 7 => Kind::Fan,
                    _ if !is_short => Kind::Row,
                    4 => Kind::Halves,
                    _ if is_filled => Kind::Fan,
                    2 | 6 => Kind::Piece(1, 1 - place(2)),
                    _ => Kind::Fan,
                }
            }
            _ if is_filled => Kind::Fan,
            3 if many(2) == 2 && many(4) == 1 => Kind::Piece(3, place(4)),
            3 if many(2) == 1 && many(3) == 2 => Kind::Piece(5, (place(2) + 2) % 3),
            4 if many(2) == 4 => Kind::Piece(4, 0),
            _ => Kind::Fan,
        }
    }

    /// How far each of its links is taken by a node, in whole steps where its net goes by them.
    fn takes(&self, all: &[Knot], own: usize, kind: Kind) -> Vec<f64> {
        let found = self.covers(all, own, kind).into_iter().zip(&all[own].arms);
        found.map(|(own, arm)| self.stepped(own, arm.way)).collect()
    }

    /// How far the piece of a node itself reaches on each of its links (0x1423d5f50, 0x1423d5830).
    fn covers(&self, all: &[Knot], own: usize, kind: Kind) -> Vec<f64> {
        let arms = &all[own].arms;
        match kind {
            Kind::Piece(kind, _) => {
                let ending = usize::from(self.kinds[kind]);
                vec![self.widths.get(ending).copied().unwrap_or(0.0); arms.len()]
            }
            Kind::Halves => vec![self.widths[STRAIGHT]; arms.len()],
            Kind::Alone | Kind::Nothing => vec![0.0; arms.len()],
            Kind::Fan => {
                let gaps = self.all_gaps(all, &all[own]);
                let before = |at: usize| gaps[fans::before(at, gaps.len())].takes[1];
                gaps.iter().enumerate().map(|(at, own)| own.takes[0].max(before(at))).collect()
            }
            Kind::Row => {
                let one = |arm: &Arm| {
                    let far = &all[arm.far];
                    let gaps = self.gaps(far);
                    let at = far.arms.iter().position(|own| own.link == arm.link).unwrap_or(0);
                    let is_near = far.arms.len() > 1
                        && (gaps[at] == 1 || gaps[(at + gaps.len() - 1) % gaps.len()] == 1);
                    let own = arm.long * self.part;
                    let own = if is_near { own.min(arm.long - self.kept) } else { own };
                    let own = own.min(self.net.longest);
                    match self.step(arm.way) {
                        0.0 => own,
                        step => (own / step).floor() * step,
                    }
                };
                let found: Vec<f64> = arms.iter().map(one).collect();
                let is_little = found.iter().any(|own| *own <= self.least);
                if is_little { vec![self.least; arms.len()] } else { found }
            }
        }
    }
}

impl Streets {
    /// From assets.xml, the *text*. None: not readable.
    pub fn read(text: &[u8], game: &Game) -> Option<Self> {
        const NAME: &str = "meshgraphstyle";
        const DUCT: &str = "aqueductsegment";
        let usual = inherited::usual(game, &[NAME])?;
        let streets = inherited::usual(game, &["street"])?;
        let ducts = inherited::usual(game, &[DUCT])?;
        let rest = inherited::defaults(game)?;
        let rest = inherited::default(&rest, "defaultvalues", NAME);
        let mut assets = Assets::read(text, b"<TileSetCfgFolder>")?;
        assets.with_templates(&usual, |_| true);
        let mut found = Self { nets: Numbers::read(game).unwrap_or_default(), ..Self::default() };
        found.lengths = Lengths::read(game);
        found.wedges = Program::open(&game.exe()).ok().and_then(|own| wedges::numbers(&own));
        for line in assets.with_tag() {
            let Some(own) = assets.whole(&line, &[NAME], &usual) else { continue };
            let kind = Some(own.value("meshgraphtype")).filter(|own| !own.is_empty());
            let kind = kind.or_else(|| rest.map(|own| own.value("meshgraphtype")));
            let Some(net) = found.nets.iter().position(|own| Some(own.0.as_str()) == kind) else {
                continue;
            };
            let one = |own: &Node| {
                let folder = own.value("tilesetcfgfolder");
                let skin = own.value("skinguid").trim().parse().unwrap_or(0);
                (!folder.is_empty()).then(|| (skin, resolved("", folder)))
            };
            let skins = || own.child("perskinconfig").into_iter().flat_map(|own| &own.children);
            let preview = skins().map(|own| own.value("filepath1x1preview"));
            let preview = preview.into_iter().find(|own| !own.is_empty());
            let preview = preview.map(|own| resolved("", own)).unwrap_or_default();
            let sets: Vec<(i64, String)> = skins().filter_map(one).collect();
            let street = assets.whole(&line, &["street"], &streets);
            let street = street.as_ref().and_then(|own| own.child("perskinconfig"));
            let wedges = street.into_iter().flat_map(|own| &own.children).find_map(wedges::files);
            let Some((_, folder)) = sets.first() else { continue };
            let set = Set::read(folder, &found.nets[net].1, game);
            let high = assets.whole(&line, &[DUCT], &ducts);
            let high = high.as_ref().and_then(|own| own.child("aqueductheightlimits"));
            let high = high.and_then(|own| own.value("minimumheight").trim().parse().ok());
            let gate = Gate::of(&own);
            let crossed = own.child("crossingreplacements").and_then(|own| own.child("street"));
            let at_street = crossed.and_then(|own| own.value("style").trim().parse().ok());
            let at_street = at_street.filter(|own| *own != 0);
            found.all.insert(
                line[0],
                (Street { sets, net, gate, preview, wedges, high, at_street }, set),
            );
        }
        Some(found)
    }

    /// Every street that has pieces, by its number.
    pub fn all(&self) -> Vec<i64> {
        let mut all: Vec<i64> = self.all.keys().copied().collect();
        all.sort_unstable();
        all
    }

    /// The skins of a street, 0 for none, with the folder of each. `lay` takes the first one.
    pub fn skins(&self, street: i64) -> &[(i64, String)] {
        self.all.get(&street).map_or(&[], |own| &own.0.sets)
    }

    /// The number of the net that a street is of: only links of one net meet.
    pub fn net(&self, street: i64) -> Option<usize> {
        Some(self.all.get(&street)?.0.net)
    }

    /// The gate that the settings name for a wall or hedge where a street goes through it. Nothing puts one in by itself: when
    /// the game does was NOT FOUND yet (jobs 299 and 301).
    pub fn gate_for(&self, wall: i64) -> Option<i64> {
        self.all.get(&wall)?.0.at_street.filter(|own| self.is_gate(*own))
    }

    /// Whether a gate stands on its links instead of straight pieces.
    pub fn is_gate(&self, street: i64) -> bool {
        self.all.get(&street).is_some_and(|own| own.0.gate.is_some())
    }

    /// The pieces along *links*. Those that touch have to be asked for together.
    pub fn lay(&self, links: &[Link]) -> Way {
        let mut found = Way::default();
        let mut notes = HashSet::new();
        if self.nets.is_empty() {
            found.notes.push("how a street of Anno 117 is laid is NOT FOUND in its program".into());
            return found;
        }
        let is_known = |own: &&Link| self.all.contains_key(&own.street);
        for own in links.iter().filter(|own| !is_known(own)) {
            notes.insert(format!("the street {} has no pieces in the settings", own.street));
        }
        for (net, (_, numbers)) in self.nets.iter().enumerate() {
            let its = |own: &&Link| self.net(own.street) == Some(net);
            let links: Vec<Link> = links.iter().filter(its).copied().collect();
            if !links.is_empty() {
                self.lay_net(numbers, &links, &mut found, &mut notes);
            }
        }
        for own in &mut found.pieces {
            let street = &self.all[&own.street].0;
            let Some(high) = street.high else {
                if self.nets[street.net].0 == AQUEDUCT {
                    let why = "NOT FOUND in the settings, it lies on the ground";
                    notes.insert(format!("how high the aqueduct {} lies is {why}", own.street));
                }
                continue;
            };
            own.place.position[1] += high;
            own.bend.iter_mut().for_each(|own| own.high = high);
        }
        found.notes = notes.into_iter().collect();
        found.notes.sort();
        found
    }

    /// The wedges between slanted *links* and the tiles that are *built* on, by the corner of each with the lowest x and z.
    /// The links as for `lay`.
    pub fn beside(&self, links: &[Link], built: &HashSet<[i64; 2]>) -> Way {
        let mut found = Way::default();
        let files = |street: i64| self.all.get(&street)?.0.wedges.as_ref();
        let links: Vec<Link> =
            links.iter().filter(|own| files(own.street).is_some()).copied().collect();
        if links.is_empty() || built.is_empty() {
            return found;
        }
        let Some(numbers) = &self.wedges else {
            found.notes.push(
                "how the ground between a slanted street and a house lies is NOT FOUND".into(),
            );
            return found;
        };
        let piece = |(street, cfg, place)| Piece { street, cfg, place, bend: None };
        found.pieces.extend(wedges::laid(&links, built, numbers, files).into_iter().map(piece));
        found
    }

    /// The gate on a link, when it is long enough for it.
    fn gate(&self, own: &Link) -> Option<&Gate> {
        let gate = self.all[&own.street].0.gate.as_ref()?;
        let long = apart(own.from, own.to);
        (long > SAME && gate.long.is_none_or(|own| own <= long + SAME)).then_some(gate)
    }

    fn lay_net(
        &self,
        numbers: &Numbers,
        links: &[Link],
        found: &mut Way,
        notes: &mut HashSet<String>,
    ) {
        let links = cut(links);
        let (knots, ends) = knots(&links);
        let set = |street: i64| &self.all[&street].1;
        // The street of each node, what it is, and how much of its links its piece takes.
        let mut own_streets = vec![0; knots.len()];
        let folder = |street: i64| self.all[&street].0.sets.first().map(|own| &own.1);
        // INFERRED: beside a gate the piece is that of the wall that the gate is set into.
        let (gates, rest): (Vec<_>, Vec<_>) =
            links.iter().zip(&ends).rev().partition(|own| self.gate(own.0).is_some());
        for (own, ends) in gates.into_iter().chain(rest) {
            for end in ends {
                let before = std::mem::replace(&mut own_streets[*end], own.street);
                let is_set_in = self.is_gate(before) != self.is_gate(own.street);
                if before != 0 && !is_set_in && folder(before) != folder(own.street) {
                    notes.insert(
                        "two streets meet: which one gives the piece there is not known".into(),
                    );
                }
            }
        }
        let kinds: Vec<Kind> = knots
            .iter()
            .zip(&own_streets)
            .map(|(own, street)| {
                let is_gate = own.arms.iter().any(|own| self.gate(&links[own.link]).is_some());
                numbers.kind(&knots, own, (set(*street).first(WIDE_BEND).is_some(), is_gate))
            })
            .collect();
        if self.lengths.is_none() && kinds.contains(&Kind::Row) {
            let why = "how a bend is laid is NOT FOUND in the shader: its pieces stand straight";
            notes.insert(why.into());
        }
        let taken: Vec<Vec<f64>> =
            (0..knots.len()).map(|own| numbers.takes(&knots, own, kinds[own])).collect();
        for (at, own) in knots.iter().enumerate() {
            let (street, set) = (own_streets[at], set(own_streets[at]));
            for (cfg, place) in numbers.up_to_steps(&knots, at, kinds[at], set) {
                found.pieces.push(Piece { street, cfg, place, bend: None });
            }
            let mut puts = |ending: usize, cfg: Option<&str>, place: Place| match cfg {
                Some(cfg) => {
                    found.pieces.push(Piece { street, cfg: cfg.into(), place, bend: None });
                }
                None => {
                    let ending = &numbers.endings[ending];
                    notes.insert(format!("the street {street} has no piece *{ending}"));
                }
            };
            match kinds[at] {
                Kind::Nothing => {}
                // Only streets and canals have a piece for that. INFERRED for the others: what hangs on
                // the mouse stays there; of a gate the gate itself, for its picture is a bush.
                Kind::Alone => {
                    let of = &self.all[&street].0;
                    let shown = of.gate.as_ref().map(|own| own.cfg(0.0));
                    let shown = shown.or(Some(of.preview.as_str()).filter(|own| !own.is_empty()));
                    puts(
                        ALONE,
                        set.first(ALONE).or(shown.filter(|_| !numbers.loads(numbers.corners[0]))),
                        Place { position: [own.at[0], 0.0, own.at[1]], ..Place::default() },
                    );
                }
                Kind::Piece(kind, arm) => {
                    let ending = usize::from(numbers.kinds[kind]);
                    puts(ending, set.first(ending), stands(own.at, own.arms[arm].way));
                }
                Kind::Halves => {
                    let is_it = |own: &&(f64, String)| (own.0 - numbers.half).abs() < SAME;
                    let cfg = set.all[STRAIGHT].iter().find(is_it).map(|own| own.1.as_str());
                    own.arms.iter().for_each(|arm| puts(STRAIGHT, cfg, stands(own.at, arm.way)));
                }
                Kind::Row => {
                    let end = |arm: usize| {
                        let (way, far) = (own.arms[arm].way, taken[at][arm] + numbers.farther);
                        [own.at[0] + far * way.cos(), own.at[1] + far * way.sin()]
                    };
                    let (from, to) = (end(0), end(1));
                    let long = self.lengths.as_ref().map(|all| all.long(from, own.at, to));
                    let last = long.unwrap_or_else(|| apart(from, to));
                    let row = Row { from, to, first: 0.0, last };
                    let mut all = Vec::new();
                    let whole =
                        row.fills((set, STRAIGHT), (numbers, 0.0), true, |cfg, place, begins| {
                            all.push((cfg.to_owned(), place, begins));
                        });
                    if whole <= 0.0 {
                        puts(STRAIGHT, None, Place::default());
                    }
                    for (cfg, place, begins) in all {
                        let bend = self.lengths.as_ref().map(|all| Bend {
                            start: from,
                            knot: own.at,
                            end: to,
                            begins: all.step(begins),
                            whole,
                            high: 0.0,
                        });
                        found.pieces.push(Piece { street, cfg, place, bend });
                    }
                }
                Kind::Fan => {
                    let gaps = numbers.all_gaps(&knots, own);
                    for (arm, gap) in gaps.iter().enumerate() {
                        let Some(ending) = gap.ending else { continue };
                        let next = fans::next(arm, gaps.len());
                        let looks = own.arms[if gap.is_turned { next } else { arm }].way;
                        let mut place = stands(own.at, looks);
                        if gap.is_turned {
                            place.scale[0] = -place.scale[0];
                        }
                        puts(ending, set.first(ending), place);
                    }
                    for arm in 0..gaps.len() {
                        let of = &own.arms[arm];
                        let far = knots[of.far].arms.iter().position(|own| own.link == of.link);
                        let far = far.map_or(0.0, |own| taken[of.far][own]);
                        let Some(half) = numbers.half_beside(&knots, own, (&gaps, arm), far) else {
                            continue;
                        };
                        let free = half.to - half.from;
                        let Some((size, cfg)) = set.fits(half.ending, free, (true, 0.0), |_| true)
                        else {
                            continue;
                        };
                        let from = if half.is_back { half.to } else { half.from };
                        let there =
                            [own.at[0] + from * of.way.cos(), own.at[1] + from * of.way.sin()];
                        let mut place = half_stands(there, of.way, half.is_back);
                        place.scale[2] = free / size;
                        if half.ending == INNER && is_slanted(of.way) {
                            place.scale[0] = FRAC_1_SQRT_2;
                        }
                        puts(half.ending, Some(cfg), place);
                    }
                }
            }
        }
        for (link, (own, [from, to])) in links.iter().zip(&ends).enumerate() {
            let way = (own.to[1] - own.from[1]).atan2(own.to[0] - own.from[0]);
            if let Some(gate) = self.gate(own) {
                let there =
                    [0, 1].map(|at| own.from[at] + (own.to[at] - own.from[at]) * gate.place);
                let (street, cfg) = (own.street, gate.cfg(way).into());
                found.pieces.push(Piece { street, cfg, place: stands(there, way), bend: None });
                continue;
            }
            let take = |knot: usize| {
                let arm = knots[knot].arms.iter().position(|own| own.link == link)?;
                let own = taken[knot][arm];
                // The least width is none (0x14248bd28).
                let is_least = own == numbers.least;
                Some((if is_least { 0.0 } else { own }, is_least))
            };
            let (Some(first), Some(last)) = (take(*from), take(*to)) else { continue };
            let are_least = [first.1, last.1];
            let (first, last) = (first.0, last.0);
            let last = apart(own.from, own.to) - last;
            let row = Row { from: own.from, to: own.to, first, last };
            let long = apart(own.from, own.to);
            // A side with a filled square beside it has no border: then each side is a strip of its own.
            let inner = [*from, *to].map(|knot| {
                let own = &knots[knot];
                let arm = own.arms.iter().position(|own| own.link == link);
                arm.is_some_and(|arm| numbers.loads(INNER) && numbers.is_inside(&knots, own, arm))
            });
            let sides = match inner {
                [false, false] => vec![(STRAIGHT, false)],
                both => [false, true]
                    .iter()
                    .zip(both)
                    .map(|(is_back, own)| (if own { INNER } else { OUTER }, *is_back))
                    .collect(),
            };
            for (ending, is_back) in sides {
                let mut all = Vec::new();
                let end = row.fills(
                    (set(own.street), ending),
                    (numbers, numbers.step(way)),
                    false,
                    |cfg, place, at| {
                        all.push((cfg.to_owned(), place, at));
                    },
                );
                let size = |at: usize| -> f64 {
                    all.get(at + 1).map_or(end, |own: &(String, Place, f64)| own.2) - all[at].2
                };
                let sizes: Vec<f64> = (0..all.len()).map(size).collect();
                let lengths = self.lengths.as_ref().filter(|_| end > first);
                let least = (are_least, numbers.least);
                let stretch = lengths.map(|all| (all, Stretch::of(all, [first, last], end, least)));
                for ((cfg, mut place, at), size) in all.into_iter().zip(sizes) {
                    let at = if is_back { at + size } else { at };
                    if ending != STRAIGHT {
                        let part = at / long;
                        let there =
                            [0, 1].map(|at| own.from[at] + (own.to[at] - own.from[at]) * part);
                        place = half_stands(there, way, is_back);
                        if ending == INNER && is_slanted(way) {
                            place.scale[0] = FRAC_1_SQRT_2;
                        }
                    }
                    if let Some((lengths, own_stretch)) = &stretch {
                        let part = own_stretch.at(lengths, at) / long;
                        let there =
                            [0, 1].map(|at| own.from[at] + (own.to[at] - own.from[at]) * part);
                        place.position = [there[0], 0.0, there[1]];
                        place.scale[2] = own_stretch.scale;
                    }
                    found.pieces.push(Piece { street: own.street, cfg, place, bend: None });
                }
            }
        }
    }
}

/// Straight pieces one behind the other on the line between two places, from *first* to *last* on it.
struct Row {
    from: [f64; 2],
    to: [f64; 2],
    first: f64,
    last: f64,
}

impl Row {
    /// *must*: each part of it gets a piece. What is put has with it where it begins. Where the last one ends.
    fn fills(
        &self,
        (set, ending): (&Set, usize),
        (numbers, step): (&Numbers, f64),
        must: bool,
        mut puts: impl FnMut(&str, Place, f64),
    ) -> f64 {
        let long = apart(self.from, self.to);
        let way = [(self.to[0] - self.from[0]) / long, (self.to[1] - self.from[1]) / long];
        let mut at = self.first;
        while self.last - at > SAME {
            let must = must || at == self.first;
            let free = self.last - at;
            let goes = |long: f64| numbers.goes_with(long, step);
            let Some((size, cfg)) = set.fits(ending, free, (must, numbers.shortest), goes) else {
                break;
            };
            let there = [self.from[0] + at * way[0], self.from[1] + at * way[1]];
            puts(cfg, stands(there, way[1].atan2(way[0])), at);
            at += size;
        }
        at
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue;
    use crate::game::Which;
    use std::collections::BTreeMap;
    use std::path::Path;

    fn numbers() -> Numbers {
        let mut widths = vec![0.5; ALONE + 1];
        widths[10] = 0.0;
        Numbers {
            endings: vec![String::new(); ALONE + 1],
            eighths: [0.05, 0.175, 0.3, 0.425, 0.55, 0.675, 0.8, 0.925],
            kinds: [27, 17, 18, 19, 20, 21, 10, 0],
            corners: [11, 5, 6, 27, 7, 8, 9, 10],
            rules: rules(),
            widths,
            masks: vec![1; ALONE + 1],
            net: Net { longest: 1.5, long: 1.0, scale: 1.0, marks: 0, bit: 1 },
            loose: 0.05,
            farther: 0.02,
            least: 0.1,
            part: 0.5,
            kept: std::f64::consts::SQRT_2,
            unit: 0.1,
            shortest: 0.5,
            half: 0.5,
            square: 1.0,
        }
    }

    /// What 0x1423d2ad0 asks, read by hand on 2026-12-31: only to compare with what the program reads there itself.
    fn rules() -> Vec<Rule> {
        use fan_rules::Asks::{Any, Is, Least, Most, Over};
        const LONG: f64 = std::f32::consts::SQRT_2 as f64;
        const HALF: f64 = std::f32::consts::FRAC_1_SQRT_2 as f64;
        const ZERO: fan_rules::Asks = Is(0.0);
        let rule = |asks, ending, takes, fills: [bool; 2]| Rule {
            asks,
            ending: Some(ending),
            takes,
            fills,
        };
        vec![
            rule([ZERO, Is(1.0), Any, Is(2.0), Any], 13, [1.0, HALF], [false, true]),
            rule([ZERO, Least(LONG), Is(LONG), Any, Is(2.0)], 16, [LONG; 2], [false; 2]),
            rule([ZERO, Is(1.0), Any, Least(4.0), Any], 15, [1.0, LONG], [true, true]),
            rule([ZERO, Most(LONG), Over(LONG), Is(3.0), Any], 4, [LONG; 2], [false, true]),
            rule([ZERO, Most(LONG), Most(LONG), Is(3.0), Is(3.0)], 4, [LONG; 2], [false; 2]),
            rule([ZERO, Is(HALF), Is(1.0), Any, Any], 11, [0.5, HALF], [false; 2]),
            rule([ZERO, Most(1.0), Most(LONG), Any, Any], 12, [1.0, HALF], [false; 2]),
            rule([ZERO, Is(2.0), Is(LONG), Any, Is(1.0)], 13, [1.0, LONG], [false; 2]),
            rule([ZERO, Least(LONG), Least(LONG), Any, Any], 4, [LONG; 2], [true, true]),
            rule([Is(2.0), Is(1.0), Any, ZERO, Any], 27, [0.0; 2], [false, true]),
            rule([Is(2.0), Is(LONG), Any, ZERO, Any], 13, [0.0; 2], [false, true]),
            rule([Is(3.0), Is(1.0), Any, ZERO, Any], 27, [0.0; 2], [false, true]),
            rule([Is(1.0), Is(1.0), Is(1.0), ZERO, ZERO], 27, [0.0; 2], [false; 2]),
            rule([Is(1.0), Is(LONG), Is(LONG), ZERO, ZERO], 27, [0.0; 2], [false; 2]),
            Rule {
                asks: [Least(4.0), Any, Is(1.0), Any, ZERO],
                ending: None,
                takes: [0.0; 2],
                fills: [true, false],
            },
        ]
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn the_rules_of_a_fan_stand_in_the_program() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(Path::new(folder)).unwrap();
            if game.which != Which::Anno117 {
                continue;
            }
            let found = Numbers::read(&game).expect("NOT FOUND").swap_remove(0).1.rules;
            for (at, (own, by_hand)) in found.iter().zip(rules()).enumerate() {
                println!("{at}: {own:?}");
                assert_eq!(*own, by_hand, "rule {at}");
            }
            assert_eq!(found.len(), rules().len());
        }
    }

    /// The shapes that a player lays: the corners of each line.
    fn shapes() -> Vec<(&'static str, Vec<Vec<[f64; 2]>>)> {
        let o = [0.0, 0.0];
        vec![
            ("one tile", vec![vec![o, o]]),
            ("straight", vec![vec![o, [7.0, 0.0]]]),
            ("slanted", vec![vec![o, [5.0, 5.0]]]),
            ("short straight on", vec![vec![o, [1.0, 0.0], [2.0, 0.0]]]),
            ("long straight on", vec![vec![o, [4.0, 0.0], [8.0, 0.0]]]),
            ("bend", vec![vec![o, [5.0, 0.0], [5.0, 5.0]]]),
            ("short bend", vec![vec![o, [1.0, 0.0], [1.0, 1.0]]]),
            ("half bend", vec![vec![o, [5.0, 0.0], [9.0, 4.0]]]),
            ("T", vec![vec![o, [8.0, 0.0]], vec![[4.0, 0.0], [4.0, 4.0]]]),
            ("X", vec![vec![o, [8.0, 0.0]], vec![[4.0, -4.0], [4.0, 4.0]]]),
            ("Y", vec![vec![o, [4.0, 0.0], [4.0, -4.0]], vec![[4.0, 0.0], [8.0, 4.0]]]),
            ("slanted X", vec![vec![o, [8.0, 0.0]], vec![[2.0, -2.0], [6.0, 2.0]]]),
            ("slanted side", vec![vec![o, [8.0, 0.0]], vec![[4.0, 0.0], [7.0, 3.0]]]),
            ("sharp bend", vec![vec![o, [4.0, 0.0], [1.0, 3.0]]]),
            ("short sharp bend", vec![vec![o, [1.0, 0.0], [0.0, 1.0]]]),
            ("triangle", vec![vec![o, [1.0, 0.0], [0.0, 1.0], o]]),
            ("wide triangle", vec![vec![o, [2.0, 0.0], [0.0, 2.0], o]]),
            ("zigzag", vec![vec![o, [2.0, 0.0], [3.0, 1.0], [5.0, 1.0], [6.0, 2.0]]]),
            ("slanted end", vec![vec![o, [1.0, 1.0], [4.0, 1.0]]]),
            ("slanted short bend", vec![vec![o, [1.0, 1.0], [2.0, 0.0]]]),
            ("square", grid(1, 1)),
            ("two wide", grid(5, 1)),
            ("three wide", grid(5, 2)),
            ("two wide with a side", {
                let mut all = grid(6, 1);
                all.push(vec![[3.0, 1.0], [3.0, 4.0]]);
                all
            }),
            (
                "all eight",
                vec![
                    vec![o, [6.0, 6.0]],
                    vec![[0.0, 6.0], [6.0, 0.0]],
                    vec![[3.0, 0.0], [3.0, 6.0]],
                    vec![[0.0, 3.0], [6.0, 3.0]],
                ],
            ),
        ]
    }

    /// A street on so many tiles by so many, and one more each way.
    fn grid(long: i32, deep: i32) -> Vec<Vec<[f64; 2]>> {
        let [x, z] = [long, deep].map(f64::from);
        let along = (0..=deep).map(|own| vec![[0.0, own.into()], [x, own.into()]]);
        along.chain((0..=long).map(|own| vec![[own.into(), 0.0], [own.into(), z]])).collect()
    }

    fn links(lines: &[Vec<[f64; 2]>], street: i64) -> Vec<Link> {
        let one = |own: &Vec<[f64; 2]>| {
            own.windows(2).map(|two| Link { from: two[0], to: two[1], street }).collect::<Vec<_>>()
        };
        lines.iter().flat_map(one).collect()
    }

    fn kinds(name: &str) -> Vec<Kind> {
        let all = shapes();
        let own = &all.iter().find(|own| own.0 == name).unwrap().1;
        let knots = knots(&cut(&links(own, 1))).0;
        knots.iter().map(|own| numbers().kind(&knots, own, (false, false))).collect()
    }

    #[test]
    fn a_node_picks_its_piece_by_its_links() {
        let end = Kind::Piece(6, 0);
        assert_eq!(kinds("one tile"), [Kind::Alone]);
        assert_eq!(kinds("straight"), [end, end]);
        assert_eq!(kinds("short straight on"), [end, Kind::Halves, end]);
        assert_eq!(kinds("long straight on"), [end, Kind::Row, end]);
        assert_eq!(kinds("bend"), [end, Kind::Row, end]);
        // Along the way back: the other link is then on the side where the piece has it.
        assert_eq!(kinds("short bend"), [end, Kind::Piece(1, 1), end]);
        // Along the way that goes straight on.
        assert_eq!(kinds("T"), [end, Kind::Piece(3, 2), end, end]);
        assert_eq!(kinds("X"), [end, Kind::Piece(4, 0), end, end, end]);
        assert_eq!(kinds("slanted X")[1], Kind::Fan);
        assert_eq!(kinds("Y")[1], Kind::Piece(5, 0));
    }

    #[test]
    fn a_way_is_filled_with_the_longest_pieces() {
        let mut set = Set { all: vec![Vec::new(); ALONE + 1] };
        set.all[STRAIGHT] = [0.2, 0.5, 1.0, 4.0].map(|own| (own, format!("{own}"))).to_vec();
        let row = |first: f64, last: f64| {
            let mut found = Vec::new();
            let row = Row { from: [0.0, 0.0], to: [0.0, 9.0], first, last };
            row.fills((&set, STRAIGHT), (&numbers(), 0.0), false, |cfg, place, _| {
                found.push((cfg.into(), place.position[2]));
            });
            found
        };
        let is = |own: Vec<(String, f64)>, wanted: &[(&str, f64)]| {
            assert_eq!(own.len(), wanted.len(), "{own:?}");
            for (own, wanted) in own.iter().zip(wanted) {
                assert!(own.0 == wanted.0 && (own.1 - wanted.1).abs() < 1e-9, "{own:?}");
            }
        };
        is(row(0.0, 6.5), &[("4", 0.0), ("1", 4.0), ("1", 5.0), ("0.5", 6.0)]);
        // What is left over is nearer to nothing than to the shortest piece.
        is(row(1.0, 2.05), &[("1", 1.0)]);
        is(row(1.0, 2.15), &[("1", 1.0), ("0.2", 2.0)]);
        is(row(1.0, 1.05), &[("0.2", 1.0)]);
    }

    #[test]
    fn a_piece_looks_along_its_link() {
        let is = |way: f64, wanted: [f64; 4]| {
            let own = stands([0.0, 0.0], way).rotation;
            assert!(own.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-12), "{own:?}");
        };
        is(FRAC_PI_2, [0.0, 0.0, 0.0, 1.0]);
        let half = std::f64::consts::FRAC_1_SQRT_2;
        is(0.0, [0.0, half, 0.0, half]);
    }

    /// The triangles of a piece from above, in tiles, before it stands anywhere.
    fn from_above(cfg: &str, game: &Game) -> Vec<[[f64; 2]; 3]> {
        let root = Node::read(&String::from_utf8_lossy(&game.bytes(cfg).unwrap()));
        let mut found = Vec::new();
        for own in root.entries("models", "MODEL") {
            let file = game.pick(&resolved("", own.value("filename"))).unwrap();
            let raw = game.bytes(&file).unwrap();
            let model = crate::rdm::read(&raw, false).unwrap();
            let mut moved = Place::default();
            own.steps().for_each(|step| moved.turn(step));
            let moved = moved.matrix();
            for mesh in &model.meshes {
                let there = |at: &u32| {
                    let own = mesh.positions[*at as usize].map(f64::from);
                    [0, 2].map(|axis| {
                        (0..3).map(|of| moved[4 * of + axis] * own[of]).sum::<f64>()
                            + moved[12 + axis]
                    })
                };
                found.extend(
                    mesh.indices
                        .as_chunks::<3>()
                        .0
                        .iter()
                        .map(|own| [0, 1, 2].map(|at| there(&own[at]))),
                );
            }
        }
        found
    }

    /// Every street and every shape: no bare spot larger than a slit is enclosed by the pieces. With ANNO_STREET that street is drawn as well,
    /// from above and as letters: how many pieces lie over each spot.
    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn the_pieces_of_a_street_close() {
        const FINE: f64 = 20.0;
        let drawn: Option<i64> = std::env::var("ANNO_STREET").ok().map(|own| own.parse().unwrap());
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(Path::new(folder)).unwrap();
            if game.which != Which::Anno117 {
                continue;
            }
            let text = game.bytes(catalogue::sources(game.which).assets).unwrap();
            let all = Streets::read(&text, &game).unwrap();
            let mut known = HashMap::<String, Vec<[[f64; 2]; 3]>>::new();
            let mut bare = Vec::new();
            for street in all.all().into_iter().filter(|own| all.net(*own) == Some(0)) {
                for (name, lines) in shapes() {
                    let way = all.lay(&links(&lines, street));
                    let over = covered(&way, &game, &mut known, FINE);
                    let holes = enclosed(&over);
                    if !holes.is_empty() {
                        bare.push((street, name, holes.len() as f64 / (FINE * FINE)));
                    }
                    if drawn == Some(street) {
                        println!("== {name} {:?}", way.notes);
                        draw(&over);
                    }
                }
            }
            println!("{} streets, {} shapes each", all.all().len(), shapes().len());
            assert!(!all.all().is_empty(), "no street is laid: what does the log say?");
            bare.iter().for_each(|own| println!("  bare: {own:?} tiles"));
            // What the shipped meshes leave open between them: most have slits of their own.
            // A bridge ships straight pieces and an end, and none for a crossing.
            let has_crossing = |street: i64| {
                let (own, set) = &all.all[&street];
                let endings = &all.nets[own.net].1.endings;
                let at = endings.iter().position(|own| own.starts_with("_x")).unwrap();
                set.first(at).is_some()
            };
            let is_shipped = |own: &(i64, &str, f64)| {
                ["X", "all eight"].contains(&own.1) && !has_crossing(own.0)
            };
            let wide = bare.iter().filter(|own| own.2 > 0.3 && !is_shipped(own));
            let wide = wide.collect::<Vec<_>>();
            assert!(wide.is_empty(), "{wide:?}");
        }
    }

    /// Every wall, hedge, aqueduct and canal in every shape: what is laid hangs together and reaches every end, unless the log
    /// says which piece is missing or a gate leaves its opening. Along the links it prints how much is bare: a row cuts the
    /// corner there. With ANNO_STREET that one is drawn as letters.
    #[test]
    #[ignore = "needs the game: ANNO_117"]
    fn walls_and_hedges_close() {
        const FINE: f64 = 20.0;
        // Of a tile: what a loose stone covers at most.
        const LOOSE: f64 = 0.15;
        let drawn: Option<i64> = std::env::var("ANNO_STREET").ok().map(|own| own.parse().unwrap());
        let game = Game::open(std::env::var("ANNO_117").unwrap().as_ref()).unwrap();
        let text = game.bytes(catalogue::sources(game.which).assets).unwrap();
        let all = Streets::read(&text, &game).unwrap();
        for (name, own) in &all.nets {
            println!("NET {name}: {:?}", own.net);
        }
        let mut known = HashMap::<String, Vec<[[f64; 2]; 3]>>::new();
        let (mut open, mut asked, mut largest) = (Vec::new(), 0, 0);
        for street in all.all().into_iter().filter(|own| all.net(*own) != Some(0)) {
            let (own, _) = &all.all[&street];
            let net = &all.nets[own.net].0;
            println!("== {street} {net} {} gate {:?}", own.sets[0].1, own.gate);
            if let Some(gate) = &own.gate {
                for cfg in [Some(&gate.cfg(0.0).to_owned()), None].into_iter().flatten() {
                    let own = from_above(cfg, &game);
                    let ends = |axis: usize| {
                        let all = || own.iter().flatten().map(move |own| own[axis]);
                        [all().fold(9.0, f64::min), all().fold(-9.0, f64::max)]
                    };
                    println!("   the gate is {:.2?} by {:.2?}", ends(0), ends(1));
                }
            }
            for (name, lines) in shapes() {
                let links = links(&lines, street);
                let way = all.lay(&links);
                let over = covered(&way, &game, &mut known, FINE);
                if way.notes.is_empty() && own.gate.is_none() {
                    asked += 1;
                    // The wall itself is one part, and leads to every end. What lies beside it are loose stones.
                    let apart = parts(&over);
                    let ends = ends(&links);
                    let wall = &apart[0];
                    let lacks = ends.iter().filter(|own| !is_near(wall, **own, FINE)).count();
                    let loose = apart[1..].iter().map(Over::len).max().unwrap_or(0);
                    largest = largest.max(loose);
                    if lacks > 0 || loose as f64 > LOOSE * FINE * FINE {
                        open.push((street, name, wall.len(), loose, lacks));
                    }
                }
                let (mut bare, mut many) = (0, 0);
                for own in cut(&links) {
                    let long = apart(own.from, own.to);
                    for step in 0..=(long * 10.0) as i32 {
                        let part = if long > 0.0 { f64::from(step) / 10.0 / long } else { 0.0 };
                        let at = [0, 1].map(|at| own.from[at] + (own.to[at] - own.from[at]) * part);
                        let [x, z] = at.map(|own| (own * FINE).floor() as i32);
                        let is_there =
                            (-2..=2).any(|a| (-2..=2).any(|b| over.contains_key(&[x + a, z + b])));
                        many += 1;
                        bare += usize::from(!is_there);
                    }
                }
                println!(
                    "   {name}: {} pieces, bare {bare} of {many} {:?}",
                    way.pieces.len(),
                    way.notes
                );
                if drawn == Some(street) {
                    for own in &way.pieces {
                        println!(
                            "      {} {:?}",
                            own.cfg.rsplit('/').next().unwrap(),
                            own.place.position
                        );
                    }
                    draw(&over);
                }
            }
        }
        println!("{asked} asked, open: {}, largest loose part {largest}", open.len());
        open.iter().for_each(|own| println!("  open: {own:?}"));
        assert!(asked > 0 && open.is_empty(), "{} of {asked}", open.len());
    }

    /// Every aqueduct lies as high as its settings say, bends too, and nothing else is raised; and which wall names a gate.
    #[test]
    #[ignore = "needs the game: ANNO_117"]
    fn aqueducts_lie_high_and_walls_have_gates() {
        let game = Game::open(std::env::var("ANNO_117").unwrap().as_ref()).unwrap();
        let text = game.bytes(catalogue::sources(game.which).assets).unwrap();
        let all = Streets::read(&text, &game).unwrap();
        let mut found = BTreeMap::new();
        for street in all.all() {
            let (own, _) = &all.all[&street];
            let is_duct = all.nets[own.net].0 == AQUEDUCT;
            assert_eq!(own.high.is_some(), is_duct, "{street}");
            let high = own.high.unwrap_or(0.0);
            for (name, lines) in shapes() {
                for own in all.lay(&links(&lines, street)).pieces {
                    assert_eq!(own.place.position[1], high, "{street} {name}");
                    assert!(own.bend.is_none_or(|own| own.high == high), "{street} {name}");
                }
            }
            if is_duct {
                found.insert(street, high);
            }
        }
        println!("aqueducts: {found:?}");
        // A wall of stone names the gate of stone, and no street or gate has one.
        let gates: BTreeMap<_, _> =
            all.all().into_iter().filter_map(|own| Some((own, all.gate_for(own)?))).collect();
        println!("gates where a street goes through: {gates:?}");
        assert_eq!(gates.get(&27889), Some(&27888));
        assert!(gates.keys().all(|own| all.net(*own) != Some(0) && !all.is_gate(*own)));
        assert!(found.len() > 1 && found.values().all(|own| *own > 1.0));
    }

    /// The ground between a slanted street and a house: what the settings name is shipped, and lies in the empty triangle.
    #[test]
    #[ignore = "needs the game: ANNO_117"]
    fn wedges_lie_beside_slanted_streets() {
        let game = Game::open(std::env::var("ANNO_117").unwrap().as_ref()).unwrap();
        let text = game.bytes(catalogue::sources(game.which).assets).unwrap();
        let all = Streets::read(&text, &game).unwrap();
        println!("{:?}", all.wedges);
        let have: Vec<i64> =
            all.all().into_iter().filter(|own| all.all[own].0.wedges.is_some()).collect();
        println!("{} with wedges: {have:?}", have.len());
        assert!(!have.is_empty());
        let built: HashSet<[i64; 2]> = (1..6).map(|x| [x, x + 2]).collect();
        for street in have {
            let files = all.all[&street].0.wedges.as_ref().unwrap();
            assert!(files.iter().all(|own| game.has(own)), "{street}: {files:?}");
            let way = all.beside(&links(&[vec![[0.0, 0.0], [7.0, 7.0]]], street), &built);
            assert!(way.notes.is_empty() && way.pieces.len() > 4, "{street}: {way:?}");
            for own in &way.pieces {
                // Its middle lies between the street and the houses above it.
                let [x, _, z] = own.place.position;
                assert!(z - x > 0.3 && z - x < 1.7, "{street}: {own:?}");
            }
        }
    }

    /// Where only one link comes to.
    fn ends(links: &[Link]) -> Vec<[f64; 2]> {
        let all =
            || links.iter().filter(|own| own.from != own.to).flat_map(|own| [own.from, own.to]);
        all().filter(|at| all().filter(|own| own == at).count() == 1).collect()
    }

    /// A tenth of a tile is no gap: the spots are a twentieth.
    fn around([x, z]: [i32; 2]) -> impl Iterator<Item = [i32; 2]> {
        (-2..=2).flat_map(move |a| (-2..=2).map(move |b| [x + a, z + b]))
    }

    fn is_near(over: &Over, at: [f64; 2], fine: f64) -> bool {
        around(at.map(|own| (own * fine).floor() as i32)).any(|own| over.contains_key(&own))
    }

    /// The parts it falls into, the largest first.
    fn parts(over: &Over) -> Vec<Over> {
        let (mut seen, mut all) = (HashSet::new(), Vec::new());
        for first in over.keys() {
            let (mut next, mut part) = (vec![*first], Over::new());
            while let Some(own) = next.pop() {
                if let Some(many) = over.get(&own).filter(|_| seen.insert(own)) {
                    part.insert(own, *many);
                    next.extend(around(own));
                }
            }
            if !part.is_empty() {
                all.push(part);
            }
        }
        all.sort_by_key(|own| std::cmp::Reverse(own.len()));
        all
    }

    type Over = BTreeMap<[i32; 2], usize>;

    /// How many pieces lie over each spot, *fine* of them along a tile.
    fn covered(
        way: &Way,
        game: &Game,
        known: &mut HashMap<String, Vec<[[f64; 2]; 3]>>,
        fine: f64,
    ) -> Over {
        let mut found = Over::new();
        for piece in &way.pieces {
            let all =
                known.entry(piece.cfg.clone()).or_insert_with(|| from_above(&piece.cfg, game));
            let matrix = piece.place.matrix();
            let there = |[x, z]: [f64; 2]| {
                let own = [0, 1, 2].map(|at| matrix[at] * x + matrix[8 + at] * z + matrix[12 + at]);
                let [x, _, z] = piece.bend.as_ref().map_or(own, |bend| bend.place([x, 0.0, z]));
                [x * fine, z * fine]
            };
            let mut spots = HashSet::new();
            for own in all.iter() {
                let [a, b, c] = own.map(there);
                let least = |at: usize| a[at].min(b[at]).min(c[at]).floor() as i32;
                let most = |at: usize| a[at].max(b[at]).max(c[at]).ceil() as i32;
                for (x, z) in
                    (least(0)..most(0)).flat_map(|x| (least(1)..most(1)).map(move |z| (x, z)))
                {
                    // Not quite the middle, which lies on the edges of many pieces.
                    let [at_x, at_z] = [f64::from(x) + 0.47, f64::from(z) + 0.53];
                    let side = |p: [f64; 2], q: [f64; 2]| {
                        (q[0] - p[0]) * (at_z - p[1]) - (q[1] - p[1]) * (at_x - p[0])
                    };
                    let all = [side(a, b), side(b, c), side(c, a)];
                    if all.iter().all(|own| *own >= 0.0) || all.iter().all(|own| *own <= 0.0) {
                        spots.insert([x, z]);
                    }
                }
            }
            spots.into_iter().for_each(|own| *found.entry(own).or_default() += 1);
        }
        found
    }

    fn reach(over: &Over) -> [[i32; 2]; 2] {
        [0, 1].map(|axis| {
            let all = || over.keys().map(|own| own[axis]);
            [all().min().unwrap_or(0) - 1, all().max().unwrap_or(0) + 1]
        })
    }

    /// The bare spots from which no way leads out.
    fn enclosed(over: &Over) -> Vec<[i32; 2]> {
        let [wide, deep] = reach(over);
        let (mut outside, mut next) = (HashSet::new(), vec![[wide[0], deep[0]]]);
        while let Some([x, z]) = next.pop() {
            let is_in = (wide[0]..=wide[1]).contains(&x) && (deep[0]..=deep[1]).contains(&z);
            if is_in && !over.contains_key(&[x, z]) && outside.insert([x, z]) {
                next.extend([[x + 1, z], [x - 1, z], [x, z + 1], [x, z - 1]]);
            }
        }
        (wide[0]..=wide[1])
            .flat_map(|x| (deep[0]..=deep[1]).map(move |z| [x, z]))
            .filter(|own| !over.contains_key(own) && !outside.contains(own))
            .collect()
    }

    fn draw(over: &Over) {
        let [wide, deep] = reach(over);
        for z in (deep[0]..=deep[1]).rev().step_by(2) {
            let line = (wide[0]..=wide[1]).step_by(2).map(|x| match over.get(&[x, z]) {
                None => '.',
                Some(1) => '#',
                Some(many) => char::from_digit(*many as u32, 10).unwrap_or('9'),
            });
            println!("  {}", line.collect::<String>());
        }
    }
}
