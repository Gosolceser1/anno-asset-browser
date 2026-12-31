//! The fence that Anno 117 sets around a drawn field or the pastures of a building (its asset names
//! a folder of pieces, `Polygon/FencePath`), as 0x14b000250 goes (read 2026-12-29).
//!
//! Of a tile the four parts are the triangles towards +x, +z, -x and -z (part 0 to 3). Wherever one
//! of them is covered and the one that touches it is not, there is a stretch of fence: along the
//! tiles' borders (0x142639540, 0x14263a5a0) or on a slant through a tile (0x14263b5e0, 0x14263c710).
//! Stretches in a row on the same side are one run. It is filled from its beginning, each time with
//! the longest piece that has room (0x1426422e0); all pieces turn the same side out.
use super::pieces::{Piece, Rules};

/// One file of the folder, by its name (0x142641700): `fence_s004_v2.cfg` is straight and four
/// tiles long, `fence_d002.cfg` goes on a slant, two halves of a tile.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Kind {
    file: usize,
    long: usize,
    is_slanted: bool,
}

/// The letter and the three digits before `_v1.cfg`, or before `.cfg`.
pub fn named(path: &str) -> Option<(char, usize)> {
    let own = path.strip_suffix(".cfg")?;
    let own = match own.len().checked_sub(3).and_then(|at| own.split_at_checked(at)) {
        Some((own, ending)) if ending.starts_with("_v") => own,
        _ => own,
    };
    let (own, digits) = own.split_at_checked(own.len().checked_sub(3)?)?;
    Some((own.chars().last()?, digits.parse().ok()?))
}

pub struct Fences<'a> {
    rules: &'a Rules,
    kinds: Vec<Kind>,
    /// What stands between two pieces of a run, where the folder has corners (list 5 at 0x142639d9c); empty: nothing.
    pub posts: Vec<usize>,
    /// Files for corners (`c`) or with other names: not laid.
    pub others: usize,
}

/// A grid of parts, beside others of the same kind.
pub struct Grid<'a> {
    pub covers: &'a [bool],
    /// Parts in a row.
    pub wide: usize,
    /// The tile of the island that it begins with.
    pub corner: [i32; 2],
}

impl Grid<'_> {
    pub fn tiles(&self) -> [i32; 2] {
        let rows = self.covers.len().checked_div(self.wide).unwrap_or(0);
        [(self.wide / 4) as i32, rows as i32]
    }

    /// Whether it covers that part of a tile of the island.
    pub fn has(&self, [x, z]: [i32; 2], part: usize) -> bool {
        let [x, z] = [x - self.corner[0], z - self.corner[1]];
        let [wide, rows] = self.tiles();
        let is_inside = (0..wide).contains(&x) && (0..rows).contains(&z);
        is_inside && self.covers[z as usize * self.wide + 4 * x as usize + part]
    }
}

/// A place that a fence can stand at: the tile and the part on each side of it.
struct Border {
    sides: [([i32; 2], usize); 2],
    /// Of the tile of the island that chooses among pieces that are alike, when a run ends there.
    tile: [i32; 2],
}

/// Such places in a row.
struct Line {
    borders: Vec<Border>,
    /// Where it begins, in tiles from the corner, and the way of one border.
    begins: [f32; 2],
    way: [f32; 2],
    /// In eighths of a circle, for a run with the first side covered; half around for the other.
    turn: u8,
    is_slanted: bool,
}

/// All of them on a grid of so many tiles, from that *corner* of the island.
fn lines([wide, rows]: [i32; 2], corner: [i32; 2]) -> Vec<Line> {
    let on = |x: i32, z: i32| [corner[0] + x, corner[1] + z];
    let mut found = Vec::new();
    for z in 0..=rows {
        // Below the one tile and above the other.
        let border = |x| Border { sides: [(on(x, z - 1), 1), (on(x, z), 3)], tile: on(x, z) };
        let borders = (0..wide).map(border).collect();
        let begins = [0.0, z as f32];
        found.push(Line { borders, begins, way: [1.0, 0.0], turn: 4, is_slanted: false });
    }
    for x in 0..=wide {
        let border = |z| Border { sides: [(on(x - 1, z), 0), (on(x, z), 2)], tile: on(x, z) };
        let borders = (0..rows).map(border).collect();
        let begins = [x as f32, 0.0];
        found.push(Line { borders, begins, way: [0.0, 1.0], turn: 2, is_slanted: false });
    }
    // From the right end of each slant to its left end, two halves in each tile.
    for line in 0..wide + rows - 1 {
        let (first, last) = ((line - wide + 1).max(0), line.min(rows - 1));
        let half = |[x, z]: [i32; 2], one, other| {
            let own = on(x, z);
            Border { sides: [(own, one), (own, other)], tile: own }
        };
        let down = (first..=last).flat_map(|own| {
            let tile = [line - own, own];
            [half(tile, 3, 0), half(tile, 2, 1)]
        });
        let begins = [(line - first + 1) as f32, first as f32];
        let borders = down.collect();
        found.push(Line { borders, begins, way: [-0.5, 0.5], turn: 3, is_slanted: true });
        let up = (first..=last).flat_map(|own| {
            let tile = [line - own, rows - 1 - own];
            [half(tile, 1, 0), half(tile, 2, 3)]
        });
        let begins = [(line - first + 1) as f32, (rows - first) as f32];
        let borders = up.collect();
        found.push(Line { borders, begins, way: [-0.5, -0.5], turn: 1, is_slanted: true });
    }
    found
}

impl<'a> Fences<'a> {
    pub fn new(rules: &'a Rules, files: &[String]) -> Self {
        let kinds = files.iter().enumerate().filter_map(|(file, own)| {
            let (letter, long) = named(own)?;
            let is_slanted = letter == 'd';
            (long > 0 && (is_slanted || letter == 's')).then_some(Kind { file, long, is_slanted })
        });
        let kinds: Vec<_> = kinds.collect();
        Self { rules, others: files.len() - kinds.len(), kinds, posts: Vec::new() }
    }

    /// The fence around *own*, none where one of the *others* goes on. Also how many stretches stay
    /// open because no piece is short enough.
    pub fn around(&self, own: &Grid, others: &[Grid]) -> (Vec<Piece>, usize) {
        let (mut found, mut open) = (Vec::new(), 0);
        for line in lines(own.tiles(), own.corner) {
            let covered = |border: &Border| {
                let has = |grid: &Grid| border.sides.map(|(tile, part)| grid.has(tile, part));
                let own = has(own);
                if own == [true; 2] {
                    return None;
                }
                let all = others.iter().map(has).fold(own, |a, b| [a[0] | b[0], a[1] | b[1]]);
                (all[0] != all[1]).then_some(usize::from(all[1]))
            };
            let sides: Vec<_> = line.borders.iter().map(covered).collect();
            let mut at = 0;
            for run in sides.chunk_by(|a, b| a == b) {
                let (begins, ends) = (at, at + run.len());
                at = ends;
                if let Some(side) = run[0] {
                    open += self.filled(&line, [begins, ends], side, &mut found);
                }
            }
        }
        (found, open)
    }

    /// Fills one run, and says how much of it stays open.
    fn filled(&self, line: &Line, run: [usize; 2], side: usize, found: &mut Vec<Piece>) -> usize {
        let [mut at, ends] = run;
        // The first border behind it says which of several alike; on a straight line it can be the
        // border of the grid itself.
        let last = &line.borders[line.borders.len() - 1];
        let step = |own: usize| if line.is_slanted { 0 } else { line.way[own] as i32 };
        let behind = [last.tile[0] + step(0), last.tile[1] + step(1)];
        let [x, z] = line.borders.get(ends).map_or(behind, |own| own.tile);
        let share = self.rules.fine_share(x, z);
        while at < ends {
            let fits = |own: &&Kind| own.is_slanted == line.is_slanted && own.long <= ends - at;
            let Some(long) = self.kinds.iter().filter(fits).map(|own| own.long).max() else {
                break;
            };
            let alike = self.kinds.iter().filter(fits).filter(|own| own.long == long);
            let Some(own) = self.rules.one(alike, share) else { break };
            let middle = at as f32 + 0.5 * long as f32;
            let place = [0, 1].map(|own| line.begins[own] + middle * line.way[own]);
            let eighths = (line.turn + 4 * side as u8) & 7;
            found.push(Piece { file: own.file, place, eighths });
            at += long;
            if at < ends && !self.posts.is_empty() {
                // Every folder that is shipped has one; how the number of the tile goes on here was not followed.
                let place = [0, 1].map(|own| line.begins[own] + at as f32 * line.way[own]);
                let one = ((share * self.posts.len() as f32) as usize).min(self.posts.len() - 1);
                found.push(Piece { file: self.posts[one], place, eighths });
            }
        }
        ends - at
    }
}

#[cfg(test)]
mod tests {
    use super::super::pieces::tests::rules;
    use super::*;

    fn files() -> Vec<String> {
        let own = ["d001", "d002_v1", "s001", "s001_v1", "s004_v2", "c090"];
        own.map(|own| format!("data/fence_{own}.cfg")).into()
    }

    fn grid(covers: &[bool], wide: usize) -> Grid<'_> {
        Grid { covers, wide, corner: [0; 2] }
    }

    #[test]
    fn a_name_says_which_piece_of_a_fence_it_is() {
        let own: Vec<_> = files().iter().map(|own| named(own).unwrap()).collect();
        let known = [('d', 1), ('d', 2), ('s', 1), ('s', 1), ('s', 4), ('c', 90)];
        assert_eq!(own, known);
        assert_eq!(named("a/boulder_wall_s004_v1.cfg"), Some(('s', 4)));
        assert_eq!(named("a/quay.cfg"), None);
    }

    #[test]
    fn a_field_has_its_fence_on_all_sides() {
        let (rules, files) = (rules(), files());
        let own = Fences::new(&rules, &files);
        assert_eq!(own.others, 1);
        // Five tiles across, two down: a long piece and a short one above and below, four beside.
        let (found, open) = own.around(&grid(&[true; 40], 20), &[]);
        assert_eq!((found.len(), open), (8, 0));
        let long: Vec<_> = found.iter().filter(|own| own.file == 4).collect();
        assert_eq!(long[0], &Piece { file: 4, place: [2.0, 0.0], eighths: 0 });
        assert_eq!(long[1], &Piece { file: 4, place: [2.0, 2.0], eighths: 4 });
    }

    #[test]
    fn a_slant_has_slanted_pieces() {
        let (rules, files) = (rules(), files());
        let own = Fences::new(&rules, &files);
        // The half of one tile towards -x and -z.
        let (found, open) = own.around(&grid(&[false, false, true, true], 4), &[]);
        assert_eq!((found.len(), open), (3, 0));
        assert_eq!(found[2], Piece { file: 1, place: [0.5, 0.5], eighths: 3 });
    }

    #[test]
    fn between_two_fields_there_is_none() {
        let (rules, files) = (rules(), files());
        let own = Fences::new(&rules, &files);
        let beside = Grid { covers: &[true; 4], wide: 4, corner: [1, 0] };
        assert_eq!(own.around(&grid(&[true; 4], 4), &[beside]).0.len(), 3);
    }
}
