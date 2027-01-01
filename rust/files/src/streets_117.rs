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

use fan_rules::Rule;
use fans::{INNER, OUTER};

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
/// The type of a net that is a street; the others have more rules, which are not read here.
const STREET: &str = "Street";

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
    /// The ending of the piece in a gap of one eighth, of two .. eight; past the endings: none.
    corners: [usize; 8],
    /// The special cases beside a small triangle.
    rules: Vec<Rule>,
    /// How far a row across a corner may reach, and how long a link has to be for one.
    longest: f64,
    long: f64,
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
    fn read(game: &Game) -> Option<Self> {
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
        // The first of a row of the table of nets is that of the streets: longest, long, scale.
        let scale = number(scales)?;
        let widths = (0..endings.len() as u64).map(|own| Some(number(widths + 4 * own)? * scale));
        let corners = program.located(CORNERS.0, CORNERS.1)?.1;
        let corners = u32::from_le_bytes(corners.get(12..16)?.try_into().ok()?);
        let corners: [u8; 8] = program.exactly(program.base + u64::from(corners))?;
        let mut kinds = [0; 8];
        kinds[..4].copy_from_slice(&code[3..7]);
        kinds[4..].copy_from_slice(&code[10..14]);
        Some(Self {
            endings,
            eighths: eighths?.try_into().ok()?,
            kinds,
            corners: corners.map(usize::from),
            rules: fan_rules::read(&program)?,
            widths: widths.collect::<Option<_>>()?,
            longest: number(scales - 8)?,
            long: number(scales - 4)?,
            farther: one(FARTHER, 4)?,
            least: one(LEAST, 4)?,
            part: one(PART, 12)?,
            kept: one(KEPT, 4)?,
            unit: one(UNIT, 4)?,
            shortest: one(SHORTEST, 9)?,
            half: one(HALF, 4)?,
            square: one(SQUARE, 10)?,
        })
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
    fn fits(&self, ending: usize, free: f64, must: bool, shortest: f64) -> Option<&(f64, String)> {
        let all = self.all.get(ending)?;
        // Lengths are sums of the game's small numbers, which are a little off.
        let long = all.iter().rev().find(|own| own.0 <= free + 1e-5);
        long.or_else(|| all.first().filter(|own| must || free > own.0 * shortest))
            .filter(|own| own.0 > 0.0)
    }
}

/// What the settings say of one street.
#[derive(Clone, Debug, Default, PartialEq)]
struct Street {
    /// The skins, 0 for none, and the folder with the pieces of each.
    sets: Vec<(i64, String)>,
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

/// All streets of the game.
#[derive(Default)]
pub struct Streets {
    /// None: NOT FOUND in the program, and nothing is laid.
    numbers: Option<Numbers>,
    /// None: NOT FOUND in the shader, and the pieces across a corner stand on a straight line.
    lengths: Option<Lengths>,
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
    fn kind(&self, all: &[Knot], own: &Knot, has_wide_bend: bool) -> Kind {
        let gaps = self.gaps(own);
        let is_filled = (0..gaps.len()).any(|at| gaps[at] == 2 && self.is_square(all, own, at));
        // The game counts from 0 for one eighth and has 7 for none.
        let many = |eighths: usize| gaps.iter().filter(|own| **own == eighths).count();
        let place = |eighths: usize| gaps.iter().position(|own| *own == eighths).unwrap_or(0);
        match gaps.len() {
            0 => Kind::Alone,
            1 => Kind::Piece(6, 0),
            2 => {
                let is_short = own.arms.iter().any(|own| self.long > 0.5 * own.long);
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

    /// How far each of its links is taken by the piece of a node (0x1423d5f50, 0x1423d5830).
    fn takes(&self, all: &[Knot], own: usize, kind: Kind) -> Vec<f64> {
        let arms = &all[own].arms;
        match kind {
            Kind::Piece(kind, _) => {
                let ending = usize::from(self.kinds[kind]);
                vec![self.widths.get(ending).copied().unwrap_or(0.0); arms.len()]
            }
            Kind::Halves => vec![self.widths[STRAIGHT]; arms.len()],
            Kind::Alone => vec![0.0; arms.len()],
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
                    own.min(self.longest)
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
        let usual = inherited::usual(game, &[NAME])?;
        let rest = inherited::defaults(game)?;
        let rest = inherited::default(&rest, "defaultvalues", NAME);
        let mut assets = Assets::read(text, b"<TileSetCfgFolder>")?;
        assets.with_templates(&usual, |_| true);
        let mut found =
            Self { numbers: Numbers::read(game), lengths: Lengths::read(game), ..Self::default() };
        let Some(numbers) = &found.numbers else { return Some(found) };
        for line in assets.with_tag() {
            let Some(own) = assets.whole(&line, &[NAME], &usual) else { continue };
            let kind = Some(own.value("meshgraphtype")).filter(|own| !own.is_empty());
            let kind = kind.or_else(|| rest.map(|own| own.value("meshgraphtype")));
            if kind != Some(STREET) {
                continue;
            }
            let one = |own: &Node| {
                let folder = own.value("tilesetcfgfolder");
                let skin = own.value("skinguid").trim().parse().unwrap_or(0);
                (!folder.is_empty()).then(|| (skin, resolved("", folder)))
            };
            let skins = own.child("perskinconfig").into_iter().flat_map(|own| &own.children);
            let sets: Vec<(i64, String)> = skins.filter_map(one).collect();
            let Some((_, folder)) = sets.first() else { continue };
            let set = Set::read(folder, numbers, game);
            found.all.insert(line[0], (Street { sets }, set));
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

    /// The pieces along *links*. Those that touch have to be asked for together.
    pub fn lay(&self, links: &[Link]) -> Way {
        let mut found = Way::default();
        let mut notes = HashSet::new();
        let Some(numbers) = &self.numbers else {
            found.notes.push("how a street of Anno 117 is laid is NOT FOUND in its program".into());
            return found;
        };
        let is_known = |own: &&Link| self.all.contains_key(&own.street);
        for own in links.iter().filter(|own| !is_known(own)) {
            notes.insert(format!("the street {} has no pieces in the settings", own.street));
        }
        let links = cut(&links.iter().filter(is_known).copied().collect::<Vec<_>>());
        let (knots, ends) = knots(&links);
        let set = |street: i64| &self.all[&street].1;
        // The street of each node, what it is, and how much of its links its piece takes.
        let mut own_streets = vec![0; knots.len()];
        for (own, ends) in links.iter().zip(&ends).rev() {
            for end in ends {
                let before = std::mem::replace(&mut own_streets[*end], own.street);
                if before != 0 && before != own.street {
                    notes.insert(
                        "two streets meet: which one gives the piece there is not known".into(),
                    );
                }
            }
        }
        let kinds: Vec<Kind> = knots
            .iter()
            .zip(&own_streets)
            .map(|(own, street)| numbers.kind(&knots, own, set(*street).first(WIDE_BEND).is_some()))
            .collect();
        if self.lengths.is_none() && kinds.contains(&Kind::Row) {
            let why = "how a bend is laid is NOT FOUND in the shader: its pieces stand straight";
            notes.insert(why.into());
        }
        let taken: Vec<Vec<f64>> =
            (0..knots.len()).map(|own| numbers.takes(&knots, own, kinds[own])).collect();
        for (at, own) in knots.iter().enumerate() {
            let (street, set) = (own_streets[at], set(own_streets[at]));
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
                Kind::Alone => puts(
                    ALONE,
                    set.first(ALONE),
                    Place { position: [own.at[0], 0.0, own.at[1]], ..Place::default() },
                ),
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
                        row.fills((set, STRAIGHT), numbers.shortest, true, |cfg, place, begins| {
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
                        let Some((size, cfg)) = set.fits(half.ending, free, true, 0.0) else {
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
                arm.is_some_and(|arm| numbers.is_inside(&knots, own, arm))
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
                    numbers.shortest,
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
                    let way = (own.to[1] - own.from[1]).atan2(own.to[0] - own.from[0]);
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
        found.notes = notes.into_iter().collect();
        found.notes.sort();
        found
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
        shortest: f64,
        must: bool,
        mut puts: impl FnMut(&str, Place, f64),
    ) -> f64 {
        let long = apart(self.from, self.to);
        let way = [(self.to[0] - self.from[0]) / long, (self.to[1] - self.from[1]) / long];
        let mut at = self.first;
        while self.last - at > SAME {
            let must = must || at == self.first;
            let Some((size, cfg)) = set.fits(ending, self.last - at, must, shortest) else { break };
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
            longest: 1.5,
            long: 1.0,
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
            let found = Numbers::read(&game).expect("NOT FOUND").rules;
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
        knots.iter().map(|own| numbers().kind(&knots, own, false)).collect()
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
            row.fills((&set, STRAIGHT), 0.5, false, |cfg, place, _| {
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
            for street in all.all() {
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
            // The crossing of some quays ships without its middle, the `_t` of the same set has one.
            let is_shipped = |own: &str| ["X", "all eight"].contains(&own);
            let wide =
                bare.iter().filter(|own| own.2 > 0.3 && !is_shipped(own.1)).collect::<Vec<_>>();
            assert!(wide.is_empty(), "{wide:?}");
        }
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
