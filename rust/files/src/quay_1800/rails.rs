//! The pictures of laid rails of Anno 1800. They do not follow a `DecalMapping` as streets do: the game jumps over it for a
//! street that is `IsRenderedExternally` (0x140c6821f), and its railway picks the picture by what stands in the program.
//! Read there on 2026-12-31:
//!
//! - **Shapes** (0x140f4f8b0). Each has a name and a square of 3 x 3 in which the sides with a rail are marked, counted row by
//!   row: none, Straight, End, TurnLeft, TurnRight, T and Cross. 0x140f50560 puts each in four times, each time turned by a
//!   quarter: what was in row r and column c goes to row c and column 2 - r. Of two alike the first one stays, so that
//!   TurnRight is never used.
//! - **Crossings** (0x140f501c0). Crossing, FastCrossing, PipeCrossing and QuayCrossing: the same square for a straight one, for
//!   one side, a bend and a T, each with the number of its kind. Which kind a tile is tell the tags of its street
//!   (0x14f6d53a0): a road (`IsLogicRoad`) of `Quality` 1, of 2, one with `IsHarbour`, else one with `IsIrrigationPipe`.
//! - **Sides** (0x140f72250): which number of the square a rail to each of the four neighbours has.
//! - **Cells** (0x140f4b020). Three rows of names, in the order of the CRC32 of what the rows are called: Default, Deadend,
//!   RoundedCurve. The picture is row * most names of a row + place in the row (0x140f4f647, 0x140f4f7e2).
//!
//! A tile with a rail beside it is of the row Default (0x140f81040: one rail that is no dead end is enough, and both that
//! make a rail write that it is none, 0x1407f5506 and 0x1408313b3). A single one is as the tool for rails shows it before
//! one pulls: Unconnected of the row Deadend (0x1407c4830). The row RoundedCurve is made and never asked for: only four
//! functions have the rows, none of them looks for that name, and its number stands nowhere. So no curve is drawn.
//!
//! **Ours:** two rails side by side are joined. The game joins only what was laid in one pull, and our tiles do not say
//! that.
use std::collections::HashMap;

use super::Tile;
use crate::extract::crc32;
use crate::program::Program;

/// The begin of what makes the shapes, and how long it is.
const SHAPES: (u64, &str, usize) = (
    0x1_40F4_F8B0,
    "48 89 5c 24 18 48 89 7c 24 20 55 48 8d 6c 24 a9 48 81 ec b0 00 00 00 33 ff 89 7d c7",
    0x90b,
);
/// The begin of what puts one shape in.
const PUTS: (u64, &str) = (
    0x1_40F5_0560,
    "48 8b c4 48 89 58 08 4c 89 40 18 55 56 57 41 54 41 55 41 56 41 57 48 8d 68 a1 48 81 ec b0 00 00 00 0f 29 70 b8 4d 8b f0",
);
/// The begin of what makes the rows, and how long it is.
const ROWS: (u64, &str, usize) = (
    0x1_40F4_B020,
    "48 89 4c 24 08 55 53 56 57 41 56 48 8d ac 24 30 fb ff ff 48 81 ec d0 05 00 00 48 8b f1 45 33 f6",
    0xb00,
);
/// The numbers of the sides: for a rail along z to the lower and to the higher one, and the same along x.
const SIDES: (u64, &str) = (
    0x1_40F7_22B5,
    "41 b9 ?? 00 00 00 45 8d 51 ?? eb ?? 39 41 0c 75 ?? 41 b9 ?? 00 00 00 45 8d 51 ??",
);
/// The begin of what puts one crossing in, and how long it is.
const CROSSES: (u64, &str, usize) = (
    0x1_40F5_01C0,
    "48 89 5c 24 08 48 89 74 24 10 48 89 7c 24 18 55 41 54 41 55 41 56 41 57 48 8b ec 48 83 ec 70 4d 63 f0 4c 8b e2",
    0x39e,
);
/// Which crossing it is by the street of the tile. The flags of a street are what its tags say, `IsLogicRoad` in bit 0,
/// `IsRailway` in 1, `IsHarbour` in 3 and `IsIrrigationPipe` in 6 (0x140c68465).
const KINDS: [(u64, &str); 3] = [
    (
        0x1_4F6D_53B3,
        "41 f6 c2 01 74 ?? 41 0f b6 41 20 3c ?? 75 1f 48 8b 84 24 90 00 00 00 83 08 ??",
    ),
    (0x1_4F6D_53E1, "3c ?? 75 1f 48 8b 84 24 90 00 00 00 83 08 ?? 48 8b 84 24 88 00 00 00 89 10"),
    (
        0x1_4F6D_5404,
        "41 0f b6 c2 24 09 3c 09 75 1f 48 8b 84 24 90 00 00 00 83 08 ?? 48 8b 84 24 88 00 00 00 89 10",
    ),
];
/// What is no crossing.
const PLAIN: u8 = u8::MAX;
/// The row of a rail that leads on.
const LEADS_ON: &str = "Default";
/// What the rows are called in the program.
const CALLED: [&str; 3] = [LEADS_ON, ALONE.0, "RoundedCurve"];
/// The row and the name of a rail without another beside it.
const ALONE: (&str, &str) = ("Deadend", "Unconnected");

/// How many rows and columns the picture has, and what lies on a tile by its sides.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Rails {
    pub rows: usize,
    pub columns: usize,
    sides: [(Tile, u8); 4],
    /// By the marks of the square and the number of the crossing: the picture and its turn.
    shapes: HashMap<(u16, u8), (u8, u32)>,
    alone: u8,
    /// The `Quality` of a road and the number of its crossing.
    roads: [(u8, u8); 2],
    harbour: u8,
    pipe: u8,
}

/// What the tags of a street say of a crossing with rails.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Kind {
    pub is_road: bool,
    pub quality: u8,
    pub is_harbour: bool,
    pub is_pipe: bool,
}

/// What a piece of code names, in its order: a text or a function that it calls.
enum Says {
    Text(String),
    Calls(u64),
    Marks(u8),
}

/// The names, the calls and the marks of the squares in *code*, which begins at *start*.
fn says(program: &Program, start: u64, code: &[u8]) -> Vec<Says> {
    /// What loads from a place beside the instruction, or takes its address; the place is the last four bytes.
    const LOADS: [&[u8]; 5] = [
        &[0xf2, 0x0f, 0x10, 0x05],
        &[0x48, 0x8b, 0x05],
        &[0x0f, 0xb7, 0x05],
        &[0x0f, 0xb6, 0x05],
        &[0x48, 0x8d, 0x15],
    ];
    let way = |at: usize| {
        let own = i32::from_le_bytes(code.get(at..at + 4)?.try_into().ok()?);
        (start + at as u64 + 4).checked_add_signed(own.into())
    };
    let is_name = |own: &String| {
        // The rest of a name that is loaded in pieces begins with a small letter.
        let is_first =
            own.starts_with(|own: char| own.is_ascii_uppercase() || own.is_ascii_digit());
        is_first && own.chars().all(|own| own.is_ascii_alphanumeric())
    };
    let mut found = Vec::new();
    for at in 0..code.len() {
        let own = &code[at..];
        if let Some(load) = LOADS.iter().find(|load| own.starts_with(load)) {
            let name = way(at + load.len()).and_then(|own| program.text(own)).filter(is_name);
            found.extend(name.map(Says::Text));
        } else if own[0] == 0xe8 {
            found.extend(way(at + 1).map(Says::Calls));
        } else if let [0xc6, 0x40 | 0x42, place @ 0..9, 1, ..] = own {
            // mov byte ptr [rax or rdx + place], 1.
            found.push(Says::Marks(*place));
        }
    }
    found
}

/// Turned by a quarter.
fn turned(marks: u16) -> u16 {
    let goes = |own: u16| 3 * (own % 3) + 2 - own / 3;
    (0..9).filter(|own| marks >> own & 1 != 0).fold(0, |all, own| all | 1 << goes(own))
}

impl Rails {
    pub fn read(program: &Program) -> Option<Self> {
        let (at, _) = program.located(ROWS.0, ROWS.1)?;
        let mut rows = Vec::<(String, Vec<String>)>::new();
        let mut names = Vec::new();
        for own in says(program, at, &program.read(at, ROWS.2)?) {
            let Says::Text(own) = own else { continue };
            match CALLED.contains(&own.as_str()) {
                true => rows.push((own, std::mem::take(&mut names))),
                false => names.push(own),
            }
        }
        if rows.len() != CALLED.len() {
            return None;
        }
        rows.sort_by_key(|own| crc32(own.0.as_bytes()));
        let columns = rows.iter().map(|own| own.1.len()).max()?;
        let cell = |row: &str, name: &str| {
            let row = rows.iter().position(|own| own.0 == row)?;
            let place = rows[row].1.iter().position(|own| own == name)?;
            u8::try_from(row * columns + place).ok()
        };

        let (puts, _) = program.located(PUTS.0, PUTS.1)?;
        let (crosses, _) = program.located(CROSSES.0, CROSSES.1)?;
        // The squares of a crossing.
        let (mut squares, mut marks) = (Vec::new(), 0);
        for own in says(program, crosses, &program.read(crosses, CROSSES.2)?) {
            match own {
                Says::Marks(own) => marks |= 1 << own,
                Says::Calls(own) if own == puts => squares.push(std::mem::take(&mut marks)),
                _ => {}
            }
        }
        let (at, _) = program.located(SHAPES.0, SHAPES.1)?;
        let (mut name, mut marks, mut crossing) = (None::<String>, 0, 0);
        let mut shapes = HashMap::new();
        let mut put = |mut marks: u16, crossing: u8, picture: u8| {
            for turn in 0..4 {
                shapes.entry((marks, crossing)).or_insert((picture, turn));
                marks = turned(marks);
            }
        };
        for own in says(program, at, &program.read(at, SHAPES.2)?) {
            match own {
                Says::Text(own) => name = name.or(Some(own)),
                Says::Marks(own) => marks |= 1 << own,
                Says::Calls(own) if own == puts => {
                    put(std::mem::take(&mut marks), PLAIN, cell(LEADS_ON, &name.take()?)?);
                }
                // They are called in the order of their numbers, from 0 on.
                Says::Calls(own) if own == crosses => {
                    let picture = cell(LEADS_ON, &name.take()?)?;
                    squares.iter().for_each(|own| put(*own, crossing, picture));
                    crossing += 1;
                }
                Says::Calls(_) => {}
            }
        }
        let (_, own) = program.located(SIDES.0, SIDES.1)?;
        let (z, x) = (own[2], own[19]);
        let sides = [
            ((0, -1), z),
            ((0, 1), z.wrapping_add(own[9])),
            ((-1, 0), x),
            ((1, 0), x.wrapping_add(own[26])),
        ];
        let kinds = KINDS.map(|(at, pattern)| program.located(at, pattern).map(|own| own.1));
        let [Some(slow), Some(fast), Some(harbour)] = kinds else { return None };
        // What is set is the bit of that number.
        let bit = |own: u8| own.is_power_of_two().then(|| own.trailing_zeros() as u8);
        let roads = [(slow[12], bit(slow[25])?), (fast[1], bit(fast[14])?)];
        let harbour = bit(harbour[20])?;
        // The two that are left are pipes, and have the same cell (0x14f6d54f6).
        let pipe =
            (0..crossing).find(|own| *own != harbour && roads.iter().all(|road| road.1 != *own))?;
        let alone = cell(ALONE.0, ALONE.1)?;
        let is_whole = !squares.is_empty() && sides.iter().all(|own| own.1 < 9);
        is_whole.then_some(Self {
            rows: rows.len(),
            columns,
            sides,
            shapes,
            alone,
            roads,
            harbour,
            pipe,
        })
    }

    fn crossing(&self, kind: Kind) -> u8 {
        let road = self.roads.iter().find(|own| kind.is_road && own.0 == kind.quality);
        match road {
            Some(own) => own.1,
            None if kind.is_road && kind.is_harbour => self.harbour,
            None if kind.is_pipe => self.pipe,
            None => PLAIN,
        }
    }

    /// The picture and the turn of a tile of that *kind*; *is_rail*: whether a rail lies so far from it. None: the game
    /// has none for it, like a crossing with rails on all sides or on none.
    pub fn of(&self, kind: Kind, is_rail: impl Fn(Tile) -> bool) -> Option<(u8, u32)> {
        let marks =
            self.sides.iter().filter(|own| is_rail(own.0)).fold(0, |all, own| all | 1 << own.1);
        match self.crossing(kind) {
            PLAIN if marks == 0 => Some((self.alone, 0)),
            crossing => self.shapes.get(&(marks, crossing)).copied(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_turns_by_quarters() {
        // Middle left and right, then middle top and bottom; and a corner, which is back after four.
        assert_eq!((turned(40), turned(130)), (130, 40));
        let all = std::iter::successors(Some(34), |own| Some(turned(*own)));
        assert_eq!(all.take(5).collect::<Vec<_>>(), [34, 160, 136, 10, 34]);
    }

    /// ANNO_1800. What the program says, against what was read in it by hand.
    #[test]
    #[ignore = "needs the installed game: ANNO_1800"]
    fn the_rails_are_in_the_program() {
        let game = std::env::var("ANNO_1800").unwrap();
        let game = crate::game::Game::open(game.as_ref()).unwrap();
        let own = super::super::rails(&game).expect("NOT FOUND");
        println!("{own:?}");
        assert_eq!((own.rows, own.columns), (3, 11));
        assert_eq!(own.sides, [((0, -1), 5), ((0, 1), 3), ((-1, 0), 1), ((1, 0), 7)]);
        let rail = Kind::default();
        let at = |all: &'static [Tile]| own.of(rail, |own| all.contains(&own));
        assert_eq!(at(&[]), Some((11, 0)));
        // Along z, along x, and an end.
        assert_eq!((at(&[(0, 1), (0, -1)]), at(&[(1, 0), (-1, 0)])), (Some((1, 0)), Some((1, 1))));
        assert_eq!(at(&[(0, -1)]), Some((2, 0)));
        // A bend is always the one to the left, a T and a cross.
        let bends = [[(-1, 0), (0, -1)], [(0, -1), (1, 0)], [(1, 0), (0, 1)], [(0, 1), (-1, 0)]];
        let bends = bends.map(|all| own.of(rail, |own| all.contains(&own)));
        assert_eq!(bends, [0, 1, 2, 3].map(|turn| Some((3, turn))));
        assert_eq!(at(&[(-1, 0), (0, -1), (1, 0)]), Some((5, 0)));
        assert_eq!(at(&[(-1, 0), (0, -1), (1, 0), (0, 1)]), Some((6, 0)));
        // A dirt road, a stone one, a quay and a pipe over rails along x; nothing for a rail on all sides or on none.
        let road = |quality| Kind { is_road: true, quality, ..rail };
        let quay = Kind { is_harbour: true, ..road(3) };
        let pipe = Kind { is_pipe: true, quality: 2, ..rail };
        for (kind, picture) in [(road(1), 7), (road(2), 8), (quay, 9), (pipe, 10)] {
            assert_eq!(own.of(kind, |own| own.1 == 0), Some((picture, 1)));
            assert_eq!(own.of(kind, |own| own.0 == 0), Some((picture, 0)));
            assert_eq!((own.of(kind, |_| true), own.of(kind, |_| false)), (None, None));
        }
    }
}
