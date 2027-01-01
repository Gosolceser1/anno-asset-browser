//! Corners of the walls around a ground of Anno 117 whose folder has files for them (`Polygon/FencePath`: `c045` to
//! `c315` of a quay; the fences of fields have none). 0x14263d850 goes through all tiles and all points between tiles
//! and sets, by which parts around are covered, a corner in the middle of a tile (0x14263da70) or at the point
//! (0x14263e310). Read 2026-12-31: `docs/shared/fixes/assets-and-packages.md`.
use anno_files::program::Program;

use super::fences::{Grid, named};
use super::pieces::{Piece, Rules};

/// Takes the table with the names of the lists, 16 bytes each, that begins with an empty one.
const NAMES: (u64, &str) = (0x142641882, "48 8d 35 ?? ?? ?? ?? 48 8b 4f 10 48 83 f9 0b");
const NAME: u64 = 16;
/// Asks for the posts between two pieces of a run: their list is the byte before the end.
const POSTS: (u64, &str) =
    (0x142639d7b, "48 8d 45 e0 48 89 44 24 28 c7 44 24 20 01 00 00 00 45 33 c9 41 b0 ?? 8b 56 18");
/// Writes the two rows for the middle of a tile: what must be covered, of which parts, and the list.
const WITHIN: (u64, &str) = (
    0x14263daf0,
    "c7 45 88 ?? ?? ?? ?? c7 45 8c ?? ?? ?? ?? c6 45 90 ?? 33 c0 66 89 45 91 88 45 93 \
     c7 45 94 ?? ?? ?? ?? c7 45 98 ?? ?? ?? ?? c6 45 9c ??",
);
/// Its turn is so many quarters of a circle, and the number that the second instruction takes.
const TURNS: (u64, &str) = (0x14263e073, "c5 f2 59 15 ?? ?? ?? ?? c5 ea 58 1d ?? ?? ?? ??");
/// Writes the seven rows for a point between tiles; those also have the turn they begin with, in eighths.
const BETWEEN: (u64, &str) = (
    0x14263e38d,
    "c7 45 c0 ?? ?? ?? ?? c7 45 c4 ?? ?? ?? ?? c7 45 c8 ?? ?? ?? ?? c6 45 cc ?? 33 c0 66 89 45 cd 88 45 cf \
     c7 45 d0 ?? ?? ?? ?? c7 45 d4 ?? ?? ?? ?? c7 45 d8 ?? ?? ?? ?? c6 45 dc ?? 66 89 45 dd 88 45 df \
     c7 45 e0 ?? ?? ?? ?? c7 45 e4 ?? ?? ?? ?? c7 45 e8 ?? ?? ?? ?? c6 45 ec ?? 66 89 45 ed 88 45 ef \
     c7 45 f0 ?? ?? ?? ?? c7 45 f4 ?? ?? ?? ?? c7 45 f8 ?? ?? ?? ?? c6 45 fc ?? 66 89 45 fd 88 45 ff \
     c7 45 00 ?? ?? ?? ?? c7 45 04 ?? ?? ?? ?? c7 45 08 ?? ?? ?? ?? c6 45 0c ?? 66 89 45 0d 88 45 0f \
     c7 45 10 ?? ?? ?? ?? c7 45 14 ?? ?? ?? ?? c7 45 18 ?? ?? ?? ?? c6 45 1c ?? 66 89 45 1d 88 45 1f \
     41 ba ?? ?? ?? ?? 44 89 55 20 c7 45 24 ?? ?? ?? ?? c7 45 28 ?? ?? ?? ?? c6 45 2c ??",
);
/// Asks which of those rows is only for where several grounds meet: a run has its posts already.
const SHARED: (u64, &str) = (0x14263ec99, "41 83 ff ?? 75 ?? 41 8b c2 41 23 c1 0f b6 c0");

/// The parts around a point between tiles, from the first bit on: the tile beside it, and its part.
const AROUND: [([i32; 2], usize); 8] = [
    ([0, -1], 2),
    ([0, -1], 1),
    ([0, 0], 3),
    ([0, 0], 2),
    ([-1, 0], 0),
    ([-1, 0], 3),
    ([-1, -1], 1),
    ([-1, -1], 0),
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Row {
    wanted: u32,
    mask: u32,
    list: usize,
    /// In eighths of a circle, for a pattern that fits as it is.
    turn: u32,
}

impl Row {
    fn fits(&self, pattern: u32) -> bool {
        pattern & self.mask == self.wanted
    }
}

/// What the exe says of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// What the files of each list are called, `c090`.
    names: Vec<String>,
    posts: usize,
    within: Vec<Row>,
    between: Vec<Row>,
    shared: usize,
}

impl Table {
    pub fn read(exe: &Program) -> Result<Self, String> {
        let missing = || "NOT FOUND in Anno117.exe: how the corners of a wall are laid".to_owned();
        Self::found(exe).ok_or_else(missing)
    }

    fn found(exe: &Program) -> Option<Self> {
        let number =
            |own: &[u8], at: usize| Some(u32::from_le_bytes(own.get(at..at + 4)?.try_into().ok()?));
        let leads = |at: u64, own: &[u8], to: usize| {
            Some((at + to as u64 + 4).wrapping_add_signed(number(own, to)? as i32 as i64))
        };
        let (_, own) = exe.located(BETWEEN.0, BETWEEN.1)?;
        let mut between = Vec::new();
        let mut begins = 0;
        for row in 0..7 {
            // The last one takes what must be covered by way of a register, the first one clears one behind its list.
            let is_last = row == 6;
            let wanted = number(&own, begins + if is_last { 2 } else { 3 })?;
            let rest = begins + if is_last { 10 } else { 7 };
            let [mask, turn] = [number(&own, rest + 3)?, number(&own, rest + 10)?];
            between.push(Row { wanted, mask, turn, list: usize::from(*own.get(rest + 17)?) });
            begins = rest + 18 + if row == 0 { 9 } else { 7 };
        }
        let (at, own) = exe.located(TURNS.0, TURNS.1)?;
        let turn = f32::from_le_bytes(exe.exactly::<4>(leads(at, &own, 12)?)?);
        let turn = (turn / std::f32::consts::FRAC_PI_4).round() as u32;
        let (_, own) = exe.located(WITHIN.0, WITHIN.1)?;
        let row = |wanted: usize, mask, list| {
            let list = usize::from(own[list]);
            Some(Row { wanted: number(&own, wanted)?, mask: number(&own, mask)?, list, turn })
        };
        let within = vec![row(3, 10, 17)?, row(30, 37, 44)?];
        let (_, own) = exe.located(POSTS.0, POSTS.1)?;
        let posts = usize::from(own[22]);
        let (_, own) = exe.located(SHARED.0, SHARED.1)?;
        let shared = usize::from(own[3]);
        let (at, own) = exe.located(NAMES.0, NAMES.1)?;
        let table = leads(at, &own, 3)?;
        let lists = between.iter().chain(&within).map(|own| own.list).chain([posts]);
        let name = |list: u64| exe.text(u64::from_le_bytes(exe.exactly(table + NAME * list)?));
        let names = (0..=lists.max()? as u64).map(|list| name(list).unwrap_or_default()).collect();
        Some(Self { names, posts, within, between, shared })
    }
}

/// Those that the *files* of a folder have.
pub struct Corners<'a> {
    rules: &'a Rules,
    table: &'a Table,
    /// The files of each list.
    lists: Vec<Vec<usize>>,
}

impl<'a> Corners<'a> {
    pub fn new(rules: &'a Rules, table: &'a Table, files: &[String]) -> Self {
        let is_called = |file: &String, name: &String| {
            named(file).is_some_and(|(letter, long)| *name == format!("{letter}{long:03}"))
        };
        let of = |name| {
            let own = files.iter().enumerate().filter(|(_, file)| is_called(file, name));
            own.map(|own| own.0).collect()
        };
        Self { rules, table, lists: table.names.iter().map(of).collect() }
    }

    /// The files that can stand between two pieces of a run.
    pub fn posts(&self) -> Vec<usize> {
        self.lists[self.table.posts].clone()
    }

    /// How many files it can set at all.
    pub fn many(&self) -> usize {
        self.lists.iter().map(Vec::len).sum()
    }

    /// Those around *own*, where the *others* belong to the same owner.
    pub fn around(&self, own: &Grid, others: &[Grid]) -> Vec<Piece> {
        let mut found = Vec::new();
        let [wide, rows] = own.tiles();
        let all = |parts: &dyn Fn(&Grid) -> u32| {
            let first = parts(own);
            (first, others.iter().fold(first, |all, other| all | parts(other)))
        };
        let island = |x: i32, z: i32| [own.corner[0] + x, own.corner[1] + z];
        for x in 0..wide {
            for z in 0..rows {
                let tile = island(x, z);
                let parts =
                    |grid: &Grid| (0..4).map(|part| u32::from(grid.has(tile, part)) << part).sum();
                let (_, all) = all(&parts);
                for turned in 0..4 {
                    let pattern = (all >> turned | all << (4 - turned)) & 0xf;
                    for row in self.table.within.iter().filter(|own| own.fits(pattern)) {
                        let place = [x as f32 + 0.5, z as f32 + 0.5];
                        found.extend(self.one(row, row.turn + 2 * turned, place, tile));
                    }
                }
            }
        }
        for x in 0..=wide {
            for z in 0..=rows {
                let tile = island(x, z);
                let parts = |grid: &Grid| {
                    let has = |([right, down], part): ([i32; 2], usize)| {
                        grid.has([tile[0] + right, tile[1] + down], part)
                    };
                    let own = AROUND.into_iter().enumerate();
                    own.map(|(bit, own)| u32::from(has(own)) << bit).sum()
                };
                let (alone, all) = all(&parts);
                for turned in 0..8 {
                    let pattern = |own: u32| (own >> turned | own << (8 - turned)) & 0xff;
                    for (number, row) in self.table.between.iter().enumerate() {
                        let has_post = number == self.table.shared && row.fits(pattern(alone));
                        if row.fits(pattern(all)) && !has_post {
                            let place = [x as f32, z as f32];
                            found.extend(self.one(row, row.turn + turned, place, tile));
                        }
                    }
                }
            }
        }
        found
    }

    /// Of several files the number of the tile chooses, each as often.
    fn one(&self, row: &Row, turn: u32, place: [f32; 2], [x, z]: [i32; 2]) -> Option<Piece> {
        let files = &self.lists[row.list];
        let at = (self.rules.fine_share(x, z) * files.len() as f32) as usize;
        let file = *files.get(at.min(files.len().checked_sub(1)?))?;
        Some(Piece { file, place, eighths: (turn & 7) as u8 })
    }
}

#[cfg(test)]
mod tests {
    use super::super::pieces::tests::rules;
    use super::*;

    fn table() -> Table {
        let row = |(wanted, mask, turn, list)| Row { wanted, mask, turn, list };
        let between = [
            (5, 7, 4, 8),
            (9, 15, 5, 7),
            (17, 31, 6, 6),
            (33, 63, 3, 5),
            (65, 127, 3, 4),
            (129, 255, 3, 3),
            (128, 255, 2, 2),
        ];
        let names = ["", "cxxx", "c045", "c090", "c135", "c180", "c225", "c270", "c315"];
        Table {
            names: names.map(str::to_owned).into(),
            posts: 5,
            within: [(5, 7, 7, 7), (2, 15, 7, 3)].map(row).into(),
            between: between.map(row).into(),
            shared: 3,
        }
    }

    fn files() -> Vec<String> {
        let own = ["c045", "c090", "c135", "c180", "c225", "c270", "c315", "s001"];
        own.map(|own| format!("data/quay_{own}.cfg")).into()
    }

    #[test]
    #[ignore = "needs Anno 117 (ANNO_GAMES)"]
    fn the_table_of_today_is_found() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = anno_files::game::Game::open(folder.as_ref()).unwrap();
            if game.which == anno_files::game::Which::Anno117 {
                assert_eq!(Table::read(&Program::open(&game.exe()).unwrap()).unwrap(), table());
            }
        }
    }

    #[test]
    fn a_square_has_four_corners() {
        let (rules, table) = (rules(), table());
        let own = Corners::new(&rules, &table, &files());
        assert_eq!((own.many(), own.posts()), (7, vec![3]));
        let found = own.around(&Grid { covers: &[true; 24], wide: 12, corner: [0; 2] }, &[]);
        let mut places: Vec<_> = found.iter().map(|own| (own.place, own.file)).collect();
        places.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(places, [[0.0, 0.0], [0.0, 2.0], [3.0, 0.0], [3.0, 2.0]].map(|own| (own, 1)));
        let mut turns: Vec<_> = found.iter().map(|own| own.eighths).collect();
        turns.sort_unstable();
        assert_eq!(turns, [0, 2, 4, 6]);
    }

    #[test]
    fn where_two_grounds_meet_in_a_line_there_is_a_post() {
        let (rules, table) = (rules(), table());
        let own = Corners::new(&rules, &table, &files());
        let beside = Grid { covers: &[true; 4], wide: 4, corner: [1, 0] };
        let found = own.around(&Grid { covers: &[true; 4], wide: 4, corner: [0; 2] }, &[beside]);
        let posts: Vec<_> = found.iter().filter(|own| own.file == 3).map(|own| own.place).collect();
        assert_eq!(posts, [[1.0, 0.0], [1.0, 1.0]]);
        assert_eq!(found.len(), 4);
    }
}
