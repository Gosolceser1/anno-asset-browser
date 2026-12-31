//! What Anno 117 lays on a field with a drawn border (its assets name a folder of pieces,
//! `Polygon/Path`): twice through all tiles of the field, as 0x142637630 goes (read 2026-12-29).
//! A tile has four parts; the grid says which of them the field covers.
//! 1. Along a slanted border (0x1426389d0): so many tiles cut in half on one slant, with whole ones
//!    behind them, are one large triangle (`tri04`, `tri02`), the largest that has room.
//! 2. Tile by tile (0x142637820): whole ones are joined to the largest rectangle that has room
//!    (0x142637e40: `04x04`, `02x02`, `01x01`); one with less than four parts takes the piece of its
//!    pattern (`x000`...), turned as a table in the exe says.
//!
//! Which of several alike it is comes from the number of the tile, the same each time (`Mix`).
use anno_files::program::Program;

/// The two tables, a row of 32 bytes for each pattern of parts, 0 to 15, and two for triangles:
/// which list its pieces are in, its name, and its turn in degrees.
const TABLES: [(u64, &str); 2] = [
    (0x142637acd, "48 8d 0d ?? ?? ?? ?? 8b 57 18 41 f7 df 4d 1b ff"),
    (0x142637b0a, "48 8d 05 ?? ?? ?? ??"),
];
const ROW: usize = 32;
const ROWS: usize = 18;
/// The numbers with which the number of a tile is mixed, and by how much is divided then.
const MIXES: (u64, &str) = (
    0x142641ffe,
    "c1 e0 04 41 ff c4 2d ?? ?? ?? ?? c1 ea 05 81 ea ?? ?? ?? ?? 45 8b dc 33 d0 41 8d 87 ?? ?? ?? ?? \
     33 d0 41 03 d5 44 8b c2 8b c2 c1 e0 04 2d ?? ?? ?? ?? 41 c1 e8 05 41 81 c0 ?? ?? ?? ??",
);
const SHARES: (u64, &str) = (0x142641fa8, "c5 fa 10 1d ?? ?? ?? ?? c5 fa 10 25 ?? ?? ?? ??");
/// The list of the whole tiles.
const WHOLE: usize = 4;
/// Four parts in a row are one tile.
const PARTS: usize = 4;
const ALL: usize = 15;
/// Rows of the triangles that lie one way, and the other.
const TRIANGLES: [usize; 2] = [16, 17];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Row {
    list: usize,
    /// In degrees.
    turn: i32,
}

/// 0x142641f70: four times each of two numbers is changed by the other.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Mix {
    first: [u32; 2],
    second: [u32; 2],
    step: u32,
}

impl Mix {
    /// a += (16 b + first0) ^ (b + step) ^ (b / 32 + first1), then the same for b with the second
    /// pair; four times; it is b. It begins with the tile: a = x, b = z.
    fn of(&self, x: i32, z: i32) -> u32 {
        let (mut a, mut b) = (x as u32, z as u32);
        let turned = |own: u32, [large, small]: [u32; 2]| {
            (own << 4).wrapping_add(large)
                ^ own.wrapping_add(self.step)
                ^ (own >> 5).wrapping_add(small)
        };
        for _ in 0..4 {
            a = a.wrapping_add(turned(b, self.first));
            b = b.wrapping_add(turned(a, self.second));
        }
        b
    }
}

/// What the exe says of it.
#[derive(Clone, Debug)]
pub struct Rules {
    /// Without a direction, and with one.
    tables: [Vec<Row>; 2],
    mix: Mix,
    /// So many steps are there between 0 and 1: 1000.
    steps: u32,
}

impl Rules {
    pub fn read(exe: &Program) -> Result<Self, String> {
        let missing = || "NOT FOUND in Anno117.exe: how a drawn field is laid".to_owned();
        Self::found(exe).ok_or_else(missing)
    }

    fn found(exe: &Program) -> Option<Self> {
        let number =
            |own: &[u8], at: usize| Some(u32::from_le_bytes(own.get(at..at + 4)?.try_into().ok()?));
        // Both are taken within one function, the second 0x3d behind the first.
        let (first, code) = exe.located(TABLES[0].0, TABLES[0].1)?;
        let behind = TABLES[1].0 - TABLES[0].0;
        let (second, other) = exe.located(first + behind, TABLES[1].1)?;
        let leads =
            |at: u64, own: &[u8]| Some((at + 7).wrapping_add_signed(number(own, 3)? as i32 as i64));
        let table = |at: u64| {
            let own = exe.read(at, ROWS * ROW).filter(|own| own.len() == ROWS * ROW)?;
            let row = |(at, own): (usize, &[u8; ROW])| {
                let name = u64::from_le_bytes(own[8..16].try_into().ok()?);
                // The name says which parts are there, so an exe with another table is noticed.
                let name = exe.text(name)?;
                let pattern = |at: usize| {
                    (0..4).map(move |part| if at >> (3 - part) & 1 == 1 { 'x' } else { '0' })
                };
                let fits =
                    if at <= ALL { name.chars().eq(pattern(at)) } else { name.starts_with("tr") };
                let turn = number(own, 24)? as i32;
                fits.then_some(Row { list: number(own, 0)? as usize, turn })
            };
            own.as_chunks::<ROW>().0.iter().enumerate().map(row).collect::<Option<Vec<_>>>()
        };
        let tables = [table(leads(first, &code)?)?, table(leads(second, &other)?)?];
        let (_, own) = exe.located(MIXES.0, MIXES.1)?;
        // The instructions take the first three away and add the rest.
        let less = |at| Some(number(&own, at)?.wrapping_neg());
        let mix = Mix {
            first: [less(7)?, less(16)?],
            second: [less(46)?, number(&own, 57)?],
            step: number(&own, 28)?,
        };
        let (at, own) = exe.located(SHARES.0, SHARES.1)?;
        let steps =
            exe.exactly::<4>((at + 8).wrapping_add_signed(number(&own, 4)? as i32 as i64))?;
        let steps = f32::from_le_bytes(steps) as u32;
        (steps > 0).then_some(Self { tables, mix, steps })
    }

    /// Between 0 and 1.
    fn share(&self, x: i32, z: i32) -> f32 {
        (self.mix.of(x, z) % self.steps) as f32 / self.steps as f32
    }

    /// The same from the lower half of the number, for triangles and fences.
    pub fn fine_share(&self, x: i32, z: i32) -> f32 {
        f32::from(self.mix.of(x, z) as u16) / f32::from(u16::MAX)
    }

    /// One of those that are alike. The game goes through them and takes the next one if a number
    /// between 0 and 1 is not above 1 / (how many there were), which is the same for all of them:
    /// so not each comes equally often.
    pub fn one<T>(&self, alike: impl Iterator<Item = T>, share: f32) -> Option<T> {
        let taken = |(at, _): &(usize, T)| 1.0 / (at + 1) as f32 >= share;
        alike.enumerate().filter(taken).last().map(|own| own.1)
    }
}

/// One file of the folder.
#[derive(Clone, Debug, PartialEq)]
struct Kind {
    /// Its place among the files.
    file: usize,
    /// How many tiles along x and z; a triangle has the first alone.
    size: [usize; 2],
    turn: i32,
}

impl Kind {
    /// Larger ones come first (0x1426411a3).
    fn worth(&self) -> usize {
        let [wide, deep] = self.size;
        (2 * wide - 1) * deep - wide
    }
}

/// The pieces of one folder, as their names say what they are (0x142640ba0).
#[derive(Clone, Debug)]
pub struct Folder<'a> {
    rules: &'a Rules,
    has_direction: bool,
    lists: Vec<Vec<Kind>>,
}

/// What lies somewhere on a field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    /// Its place among the files.
    pub file: usize,
    /// From the first corner of the grid, x and z, in tiles.
    pub place: [f32; 2],
    /// In eighths of a circle; a fence alone has odd ones.
    pub eighths: u8,
}

/// The five letters before `_v1.cfg`, or before `.cfg`, and which row of the table they are.
fn named(path: &str) -> Option<(usize, [usize; 2])> {
    let own = path.strip_suffix(".cfg")?;
    let ending = own.len().checked_sub(3).and_then(|at| own.get(at..));
    let own = ending.filter(|own| own.starts_with("_v")).map_or(own, |_| &own[..own.len() - 3]);
    let own: [u8; 5] = own.as_bytes().get(own.len().checked_sub(5)?..)?.try_into().ok()?;
    let number = |own: &[u8]| std::str::from_utf8(own).ok()?.parse().ok().filter(|own| *own > 0);
    if own[1..].iter().all(|own| b"0xX".contains(own)) {
        let row = own[1..].iter().fold(0, |row, own| 2 * row + usize::from(*own != b'0'));
        return Some((row, [1, 1]));
    }
    if own[2] == b'x' {
        return Some((ALL, [number(&own[..2])?, number(&own[3..])?]));
    }
    let size = own.starts_with(b"tr").then(|| number(&own[3..])).flatten()?;
    let lies = usize::from(own[2].eq_ignore_ascii_case(&b'v'));
    Some((TRIANGLES[lies], [size, size]))
}

/// The ground under the piece with that file as it lies unturned, from its place: what `Folder`
/// takes of the field for it, told by its name alone. None: it is no such piece.
pub fn covered(file: &str) -> Option<Vec<[[f64; 2]; 3]>> {
    let (row, [wide, deep]) = named(file)?;
    let [x, z] = [wide, deep].map(|own| own as f64);
    if TRIANGLES.contains(&row) {
        return Some(vec![[[0.0, 0.0], [x, 0.0], [0.0, z]]]);
    }
    let [x, z] = [x / 2.0, z / 2.0];
    let corners = [[-x, -z], [x, -z], [x, z], [-x, z]];
    // The first part of a tile lies between its second corner and the third.
    let part = |at: usize| [corners[(at + 1) % 4], corners[(at + 2) % 4], [0.0, 0.0]];
    Some((0..PARTS).filter(|at| row >> at & 1 == 1).map(part).collect())
}

impl<'a> Folder<'a> {
    pub fn new(rules: &'a Rules, has_direction: bool, files: &[String]) -> Self {
        let table = &rules.tables[usize::from(has_direction)];
        let many = table.iter().map(|own| own.list + 1).max().unwrap_or(0);
        let mut lists = vec![Vec::new(); many.max(WHOLE + 1)];
        for (file, own) in files.iter().enumerate() {
            if let Some((row, size)) = named(own) {
                let Row { list, turn } = table[row];
                lists[list].push(Kind { file, size, turn });
            }
        }
        Self { rules, has_direction, lists }
    }

    fn table(&self) -> &[Row] {
        &self.rules.tables[usize::from(self.has_direction)]
    }

    /// What lies on the field that covers those parts, *wide* of them in a row. *corner*: the tile
    /// of the island that the grid begins with. Also how many tiles stay without a piece.
    pub fn laid(&self, covers: &[bool], wide: usize, corner: [i32; 2]) -> (Vec<Piece>, usize) {
        let mut field = Field::new(covers, wide);
        let (across, rows) = (field.wide, field.rows);
        let mut found = Vec::new();
        for (x, z) in (0..rows).flat_map(|z| (0..across).map(move |x| (x, z))) {
            found.extend(self.slanted(&mut field, x, z));
        }
        for (x, z) in (0..across).flat_map(|x| (0..rows).map(move |z| (x, z))) {
            found.extend(match field.at(x as i32, z as i32) {
                0 => None,
                ALL => self.whole(&mut field, x, z, corner),
                pattern => self.single(&mut field, x, z, pattern),
            });
        }
        (found, field.tiles.iter().filter(|own| **own != 0).count())
    }

    /// 0x142637820.
    fn single(&self, field: &mut Field, x: usize, z: usize, pattern: usize) -> Option<Piece> {
        let Row { list, turn } = self.table()[pattern];
        let list = &self.lists[list];
        let mixed = self.rules.mix.of(x as i32, z as i32) as usize;
        let own = &list[mixed.checked_rem(list.len())?];
        field.clears(x as i32, z as i32);
        let quarters = ((turn - own.turn).rem_euclid(360) / 90) as u8;
        Some(Piece {
            file: own.file,
            place: [x as f32 + 0.5, z as f32 + 0.5],
            eighths: 2 * quarters,
        })
    }

    /// 0x142637e40.
    fn whole(&self, field: &mut Field, x: usize, z: usize, corner: [i32; 2]) -> Option<Piece> {
        let list = &self.lists[WHOLE];
        let most = list.iter().map(|own| own.size[1]).max()?;
        // How many whole tiles lie in a row along z, in this column and in all before it.
        let (mut deep, mut room) = (Vec::new(), most.min(field.rows - z));
        for x in x..field.wide.min(x + most) {
            let is_whole = |own: &usize| field.at(x as i32, (z + own) as i32) == ALL;
            room = (0..room).take_while(is_whole).count();
            deep.push(room);
        }
        let has_room =
            |[wide, high]: [usize; 2]| deep.get(wide - 1).is_some_and(|own| *own >= high);
        let mut best: Option<(&Kind, bool)> = None;
        for own in list {
            if best.is_some_and(|(best, _)| best.worth() >= own.worth()) {
                continue;
            }
            let [wide, high] = own.size;
            if has_room(own.size) {
                best = Some((own, false));
            } else if has_room([high, wide]) && !self.has_direction {
                best = Some((own, true));
            }
        }
        let (own, is_turned) = best?;
        let alike = list.iter().filter(|one| one.size == own.size);
        let share = self.rules.share(corner[0] + x as i32, corner[1] + z as i32);
        let file = self.rules.one(alike, share)?.file;
        let [mut wide, mut high] = own.size;
        // Any quarter for a square, else half turns: both sides stay as long as they are.
        let share = self.rules.share(x as i32 + 1, z as i32);
        let quarters = if wide == high && !self.has_direction {
            (share * 4.0) as u8
        } else {
            (share * 2.0) as u8 * 2
        };
        if is_turned {
            (wide, high) = (high, wide);
        }
        for (x, z) in (0..wide).flat_map(|own| (0..high).map(move |one| (x + own, z + one))) {
            field.clears(x as i32, z as i32);
        }
        let place = [x as f32 + 0.5 * wide as f32, z as f32 + 0.5 * high as f32];
        Some(Piece { file, place, eighths: 2 * ((quarters + u8::from(is_turned)) & 3) })
    }

    /// 0x1426389d0.
    fn slanted(&self, field: &mut Field, x: usize, z: usize) -> Option<Piece> {
        let (x, z) = (x as i32, z as i32);
        let half = field.at(x, z);
        // Each half has its two neighbouring parts. From it to the next one of the slant (always
        // one down), to the whole tiles behind it, and its turn in quarters.
        let (next, [right, down], quarters) = match half {
            3 => (-1, [1, 0], 2),
            6 => (1, [-1, 0], 3),
            9 => (1, [0, -1], 1),
            12 => (-1, [0, -1], 0),
            _ => return None,
        };
        let list =
            if self.has_direction && quarters & 1 == 1 { TRIANGLES[1] } else { TRIANGLES[0] };
        let list = &self.lists[self.table()[list].list];
        let most = list.iter().map(|own| own.size[0]).max()? as i32;
        let goes_on = |own: &i32| {
            let (x, z) = (x + own * next, z + own);
            let behind = |own: i32| field.at(x + own * right, z + own * down) == ALL;
            field.at(x, z) == half && (1..=*own).all(behind)
        };
        let room = 1 + (1..most).take_while(goes_on).count();
        let size = list.iter().map(|own| own.size[0]).filter(|own| *own <= room).max()?;
        let alike = list.iter().filter(|own| own.size[0] == size);
        let file = self.rules.one(alike, self.rules.fine_share(x, z))?.file;
        let size = size as i32;
        for line in 0..size {
            for own in 0..=line {
                field.clears(x + line * next + own * right, z + line + own * down);
            }
        }
        let place = [
            (x + (size - 1) * next + right * size + i32::from(quarters & 1 == 1)) as f32,
            (z + down * size + size) as f32,
        ];
        Some(Piece { file, place, eighths: 2 * quarters })
    }
}

/// The tiles that nothing lies on yet: of each the parts, the first as 1, the last as 8.
struct Field {
    wide: usize,
    rows: usize,
    tiles: Vec<usize>,
}

impl Field {
    fn new(covers: &[bool], wide: usize) -> Self {
        let wide = wide / PARTS;
        let bits =
            |own: &[bool; PARTS]| own.iter().rev().fold(0, |sum, own| 2 * sum + usize::from(*own));
        let tiles: Vec<usize> = covers.as_chunks().0.iter().map(bits).collect();
        Self { wide, rows: tiles.len().checked_div(wide).unwrap_or(0), tiles }
    }

    fn place(&self, x: i32, z: i32) -> Option<usize> {
        let inside = |own: i32, most: usize| usize::try_from(own).ok().filter(|own| *own < most);
        Some(inside(z, self.rows)? * self.wide + inside(x, self.wide)?)
    }

    /// 0 outside of it.
    fn at(&self, x: i32, z: i32) -> usize {
        self.place(x, z).map_or(0, |at| self.tiles[at])
    }

    fn clears(&mut self, x: i32, z: i32) {
        if let Some(at) = self.place(x, z) {
            self.tiles[at] = 0;
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use anno_files::game::Game;

    pub fn rules() -> Rules {
        let list = |list, turn| Row { list, turn };
        let rows = [
            (11, 0),
            (0, 90),
            (0, 180),
            (2, 270),
            (0, 270),
            (1, 0),
            (2, 0),
            (3, 0),
            (0, 0),
            (2, 180),
            (1, 90),
            (3, 270),
            (2, 90),
            (3, 180),
            (3, 90),
            (4, 0),
            (5, 0),
            (5, 0),
        ];
        let rows: Vec<_> = rows.map(|(own, turn)| list(own, turn)).into();
        let mix = Mix {
            first: [0xa341_316c, 0xc801_3ea4],
            second: [0xad90_777d, 0x7e95_761e],
            step: 0x9e37_79b9,
        };
        Rules { tables: [rows.clone(), rows], mix, steps: 1000 }
    }

    fn files() -> Vec<String> {
        let own = ["01x01_v1", "02x02_v1", "02x02_v2", "tri02_v1", "x000_v1", "x00x", "x0xx_v2"];
        own.map(|own| format!("data/barley_ground_{own}.cfg")).into()
    }

    #[test]
    fn a_piece_tells_the_ground_under_it() {
        let of = |own: &str| covered(&format!("data/barley_ground_{own}.cfg"));
        let size = |own: &str| of(own).map(|own| own.len());
        // Of one tile the last part, at its upper side; and a whole one has four, however large.
        assert_eq!(of("x000_v1"), Some(vec![[[-0.5, -0.5], [0.5, -0.5], [0.0, 0.0]]]));
        assert_eq!([size("x00x"), size("x0xx_v2"), size("02x04_v1")], [Some(2), Some(3), Some(4)]);
        assert_eq!(of("tri02_v1"), Some(vec![[[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]]]));
        assert_eq!(of("fence"), None);
    }

    /// The numbers are what the game's own function gave (`anno_research 117 run 0x142641f70`).
    #[test]
    fn a_tile_has_the_piece_that_the_game_chooses() {
        let mix = rules().mix;
        assert_eq!([5, 0, 513, -3].map(|x| mix.of(x, 7) % 4), [3, 0, 1, 1]);
    }

    #[test]
    fn a_name_says_what_a_piece_is() {
        let own = files().iter().map(|own| named(own)).collect::<Option<Vec<_>>>().unwrap();
        let square = |own| (ALL, [own, own]);
        let one = |own| (own, [1, 1]);
        assert_eq!(own[..3], [square(1), square(2), square(2)]);
        assert_eq!(own[3..], [(16, [2, 2]), one(8), one(9), one(11)]);
        assert_eq!(named("a/x_trV04.cfg"), Some((17, [4, 4])));
        assert_eq!(named("a/small.cfg"), None);
    }

    #[test]
    fn whole_tiles_are_joined_and_every_part_is_covered_once() {
        let (rules, files) = (rules(), files());
        let folder = Folder::new(&rules, false, &files);
        // Five tiles across and four down.
        let (found, left) = folder.laid(&[true; 80], 20, [40, 60]);
        assert_eq!(left, 0);
        let many = |file: &[usize]| found.iter().filter(|own| file.contains(&own.file)).count();
        assert_eq!((many(&[1, 2]), many(&[0])), (4, 4));
        assert_eq!(found[0].place, [1.0, 1.0]);
    }

    #[test]
    fn a_slanted_border_has_one_triangle() {
        let (rules, files) = (rules(), files());
        let folder = Folder::new(&rules, false, &files);
        // The upper left half of two tiles by two: 12 is the half towards 0, -1.
        let half = |own: usize| (0..4).map(move |part| own >> part & 1 == 1);
        let covers: Vec<bool> = [15, 12, 12, 0].into_iter().flat_map(half).collect();
        let (found, left) = folder.laid(&covers, 8, [0; 2]);
        assert_eq!((found.len(), left), (1, 0));
        assert_eq!(found[0], Piece { file: 3, place: [0.0, 0.0], eighths: 0 });
    }

    #[test]
    #[ignore = "needs the installed game: ANNO_117"]
    fn the_exe_says_how_a_field_is_laid() {
        let game = Game::open(std::env::var("ANNO_117").unwrap().as_ref()).unwrap();
        let own = Rules::read(&Program::open(&game.exe()).unwrap()).unwrap();
        let known = rules();
        assert_eq!((own.mix, own.steps), (known.mix, known.steps));
        assert_eq!(own.tables[0], known.tables[0]);
        println!("{:?}", own.tables[1]);
    }
}
