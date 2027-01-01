//! How the player of Anno 117 draws a field: he pulls a rectangle, and the game keeps of it what
//! may be a field. Read on 2026-12-29 in today's exe; the tool is `CBuildModePolygon`, whose name
//! finds it again:
//!
//! 1. `pulled`: the tiles from where he began to the mouse (0x142fcad60).
//! 2. A part of a tile on which something stands is left out, the others stay (0x14350ff80).
//! 3. `hanging`: what is not joined to the building, itself or over other fields of it, is left out
//!    (0x142c78570).
//! 4. `trimmed`: what is more than the building may still have goes, from the side that is farthest
//!    from where he began (0x142c77e30); then 3 once more (0x142c77930).
//!
//! NOT here: the slanted rectangle (0x142fcb007), the ground (water, slopes, fertile or not:
//! 0x14352e250), and the click without pulling, which fills a gap by itself (0x143530e60).
use std::collections::BTreeSet;

use anno_files::catalogue::sources;
use anno_files::cfg::Node;
use anno_files::game::{Game, Which};
use anno_files::layouts::Drawn;
use anno_files::plot::Quarter;

pub type Parts = BTreeSet<Quarter>;

/// The least tile, and the first one behind.
pub type Rect = [[i64; 2]; 2];

/// Four parts are a tile: +X, +Z, -X, -Z.
const PARTS: [u8; 4] = [0, 1, 2, 3];

/// So many parts more than are left the game lets stand in a field on the straight grid: less than
/// a tile (0x142c77ebe).
const SPARE: usize = 3;

pub fn whole([x, z]: [i64; 2]) -> [Quarter; 4] {
    PARTS.map(|part| ([x, z], part))
}

/// The part on the other side of the border of the tile.
fn across(([x, z], part): Quarter) -> Quarter {
    match part {
        0 => ([x + 1, z], 2),
        1 => ([x, z + 1], 3),
        2 => ([x - 1, z], 0),
        _ => ([x, z - 1], 1),
    }
}

/// The three parts that have a border with it.
fn beside(own: Quarter) -> [Quarter; 3] {
    let (tile, part) = own;
    [across(own), (tile, (part + 1) % 4), (tile, (part + 3) % 4)]
}

/// The tiles from the place where the mouse was pressed to where it is, no side longer than *most*
/// (`BuildModeFeature/MultiMove/MaxRectSize`, 0x142a845c1): with a = the less and b = the greater
/// of the two, floor(a) up to ceil(b). A side that is longer begins at the first tile.
pub fn pulled(from: [f64; 2], to: [f64; 2], most: i64) -> Rect {
    let side = |axis: usize| {
        let (one, other) = (from[axis], to[axis]);
        let (least, behind) = (one.min(other).floor() as i64, one.max(other).ceil() as i64);
        let first = one.floor() as i64;
        match behind - least > most {
            false => [least, behind],
            true if other < one => [first + 1 - most, first + 1],
            true => [first, first + most],
        }
    };
    let [x, z] = [side(0), side(1)];
    [[x[0], z[0]], [x[1], z[1]]]
}

/// Of the *parts* those that are joined to the *house* by borders, over each other or over *others*
/// that are fields of it already. A corner joins nothing.
pub fn hanging(parts: &Parts, others: &Parts, house: &Parts) -> Parts {
    let is_field = |own: &Quarter| parts.contains(own) || others.contains(own);
    let mut open: Vec<_> = house.iter().map(|own| across(*own)).filter(is_field).collect();
    let mut found = Parts::new();
    while let Some(own) = open.pop() {
        if found.insert(own) {
            open.extend(beside(own).into_iter().filter(is_field));
        }
    }
    found.intersection(parts).copied().collect()
}

/// Of the *parts*, which lie in *rect*, at most *left* and `SPARE`. Tile by tile goes, line by line,
/// from the far side: with c = (least + behind) / 2 without the rest and d = c - *from* on each
/// axis, the lines are those across the axis with the greater |d|, and on each axis it begins at the
/// greatest tile for d > 0, else at the least.
fn trimmed(mut parts: Parts, [least, behind]: Rect, from: [f64; 2], left: usize) -> Parts {
    let most = left + SPARE;
    let away = [0, 1].map(|axis| ((least[axis] + behind[axis]) / 2) as f64 - from[axis]);
    let along = |axis: usize| {
        let all: Vec<_> = (least[axis]..behind[axis]).collect();
        if away[axis] > 0.0 { all.into_iter().rev().collect() } else { all }
    };
    let is_by_x = away[0].abs() > away[1].abs();
    let (lines, each) = if is_by_x { (along(0), along(1)) } else { (along(1), along(0)) };
    let tiles = lines.iter().flat_map(|line| each.iter().map(move |own| (*line, *own)));
    for (line, own) in tiles {
        if parts.len() <= most {
            break;
        }
        for part in whole(if is_by_x { [line, own] } else { [own, line] }) {
            parts.remove(&part);
        }
    }
    parts
}

/// What of a pulled *rect* becomes a field. *taken*: where something stands, the *house* too.
/// *others*: the fields that the building has. *left*: so many parts it may still have. None: no
/// limit is asked.
pub fn drawn(
    rect: Rect,
    from: [f64; 2],
    [taken, others, house]: [&Parts; 3],
    left: Option<usize>,
) -> Parts {
    let [least, behind] = rect;
    let tiles = (least[1]..behind[1]).flat_map(|z| (least[0]..behind[0]).map(move |x| [x, z]));
    let is_free = |own: &Quarter| !taken.contains(own) && !others.contains(own);
    let free: Parts = tiles.flat_map(whole).filter(is_free).collect();
    // The game goes on with the tiles around what is free, not with what was pulled (0x14350f6fa).
    let ends = |axis: usize| {
        let all = free.iter().map(|own| own.0[axis]);
        Some([all.clone().min()?, all.max()? + 1])
    };
    let Some((x, z)) = ends(0).zip(ends(1)) else { return free };
    let own = hanging(&free, others, house);
    let Some(left) = left.filter(|left| own.len() > left + SPARE) else { return own };
    let own = trimmed(own, [[x[0], z[0]], [x[1], z[1]]], from, left);
    hanging(&own, others, house)
}

/// What the game says of things that are done to many at once, `BuildModeFeature/MultiMove` of
/// assets.xml.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Many {
    /// `MaxRectSize`: how many tiles a pulled frame may have on a side.
    pub most: i64,
    /// `DestroyInvalidMoves`: what is moved and cannot stand at its new place goes.
    pub destroys: bool,
    /// None: NOT FOUND.
    pub colors: Option<ManyColors>,
}

/// What the move tool of the game paints with, `ColorConfig/MultiMoveColors` of assets.xml (asset
/// 140577). Our lines cover wholly; how far the game's let the ground through is not drawn.
///
/// Anno 1800, 0x140285cd0 draws the tool: the frame has `ValidRect` (0x1402868c0), what was chosen
/// has `MoveBorderColor` around it (0x1402863b1). Nothing there asks for `EmptyRect`. Anno 117, by
/// mouse: 0x142fe2514 and 0x142fe26f0. Each of its colours stands once for each kind of sight, and
/// a new game has `None`. Found again from the readers of these tags.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ManyColors {
    pub frame: [f32; 3],
    pub around: [f32; 3],
}

fn many_colors(own: &Node, which: Which) -> Option<ManyColors> {
    let one = |tag: &str| {
        let own = own.find(tag)?;
        let text = if which == Which::Anno117 { own.value("none") } else { &own.text };
        let whole = text.trim().parse::<i32>().ok()? as u32;
        Some([16, 8, 0].map(|by| f32::from((whole >> by) as u8) / 255.0))
    };
    Some(ManyColors { frame: one("validrect")?, around: one("movebordercolor")? })
}

/// That element stands once. None: NOT FOUND.
pub fn many(game: &Game) -> Option<Many> {
    let text = game.bytes(sources(game.which).assets).ok()?;
    let find = |from: usize, what: &[u8]| {
        let at = text[from..].windows(what.len()).position(|own| own == what)?;
        Some(from + at)
    };
    let block = |tag: &str| {
        let from = find(0, format!("<{tag}>").as_bytes())?;
        let to = find(from, format!("</{tag}>").as_bytes())?;
        Some(Node::read(&String::from_utf8_lossy(&text[from..to])))
    };
    let own = block("BuildModeFeature")?;
    let colors = block("MultiMoveColors").and_then(|own| many_colors(&own, game.which));
    if colors.is_none() {
        crate::journal::tells("NOT FOUND: MultiMoveColors, the colours of the move tool");
    }
    let own = own.find("multimove")?;
    let most = own.value("maxrectsize").trim().parse().ok()?;
    let destroys = own.value("destroyinvalidmoves").trim() == "1";
    (most > 0).then_some(Many { most, destroys, colors })
}

/// The tiles that are taken whole.
pub fn tiles(own: &Parts) -> BTreeSet<[i64; 2]> {
    let first = own.iter().filter(|own| own.1 == 0).map(|own| own.0);
    first.filter(|tile| whole(*tile).iter().all(|part| own.contains(part))).collect()
}

/// Where the parts of a field lie on the map, whose building *stands* there: four in a row are a
/// tile, and a row is one tile high.
pub fn parts(own: &Drawn, stands: [f64; 2]) -> Parts {
    let first = [0, 1].map(|axis| (stands[axis] + f64::from(own.corner[axis])).round() as i64);
    let place = |at: usize| {
        let (row, column) = (at / own.size[0], at % own.size[0]);
        ([first[0] + (column / 4) as i64, first[1] + row as i64], (column % 4) as u8)
    };
    own.covers.iter().enumerate().filter(|own| *own.1).map(|own| place(own.0)).collect()
}

/// The other way round. None: it has no parts.
pub fn made(guid: i64, parts: &Parts, stands: [f64; 2]) -> Option<Drawn> {
    let each = |axis: usize| parts.iter().map(move |own| own.0[axis]);
    let first = [each(0).min()?, each(1).min()?];
    let size = [each(0).max()? + 1 - first[0], each(1).max()? + 1 - first[1]];
    let (wide, rows) = (4 * size[0] as usize, size[1] as usize);
    let mut covers = vec![false; wide * rows];
    for ([x, z], part) in parts {
        let [column, row] = [x - first[0], z - first[1]].map(|own| own as usize);
        covers[row * wide + 4 * column + usize::from(*part)] = true;
    }
    let corner = [0, 1].map(|axis| (first[axis] as f64 - stands[axis]) as f32);
    let size = [wide, rows];
    Some(Drawn { guid, corner, size, covers, is_fence: false, is_diagonal: false })
}

/// Of a file line: the word, number, corner, size, and the parts as 0 and 1.
const FIELD: &str = "field";
/// A field of the game has far fewer; a broken file shall not take all memory.
const SIDE: usize = 4096;

pub fn written(own: &Drawn) -> String {
    let ([x, z], [wide, rows]) = (own.corner, own.size);
    let covers: String = own.covers.iter().map(|own| if *own { '1' } else { '0' }).collect();
    format!("{FIELD} {} {x} {z} {wide} {rows} {covers}\n", own.guid)
}

/// None: the line is no field.
pub fn read(line: &str) -> Option<Drawn> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let [FIELD, guid, x, z, wide, rows, covers] = words[..] else { return None };
    let place = |own: &str| own.parse::<f32>().ok().filter(|own| own.is_finite());
    let side = |own: &str| own.parse::<usize>().ok().filter(|own| (1..=SIDE).contains(own));
    let size = [side(wide)?, side(rows)?];
    let is_whole = size[0] % 4 == 0 && covers.len() == size[0] * size[1];
    let is_known = is_whole && covers.contains('1') && covers.chars().all(|own| "01".contains(own));
    is_known.then_some(Drawn {
        guid: guid.parse().ok()?,
        corner: [place(x)?, place(z)?],
        size,
        covers: covers.chars().map(|own| own == '1').collect(),
        is_fence: false,
        is_diagonal: false,
    })
}

/// A place of the map in the picture: seen from the building, with x *side* times that of the map.
fn seen([x, z]: [f64; 2], stands: [f64; 2], side: f64, high: f32) -> [f32; 3] {
    [(side * (x - stands[0])) as f32, high, (z - stands[1]) as f32]
}

/// The line around it, as pairs of ends.
pub fn border(own: &Parts, stands: [f64; 2], side: f64, high: f32) -> Vec<[f32; 3]> {
    let is_end = |part: &&Quarter| !own.contains(&across(**part));
    let line = |([x, z], part): &Quarter| {
        let (x, z) = (*x as f64, *z as f64);
        let ends = match part {
            0 => [[x + 1.0, z], [x + 1.0, z + 1.0]],
            1 => [[x, z + 1.0], [x + 1.0, z + 1.0]],
            2 => [[x, z], [x, z + 1.0]],
            _ => [[x, z], [x + 1.0, z]],
        };
        ends.map(|own| seen(own, stands, side, high))
    };
    own.iter().filter(is_end).flat_map(line).collect()
}

/// A cross in each tile.
pub fn crosses(own: &Parts, stands: [f64; 2], side: f64, high: f32) -> Vec<[f32; 3]> {
    let cross = |[x, z]: [i64; 2]| {
        let ends = [[0.1, 0.1], [0.9, 0.9], [0.9, 0.1], [0.1, 0.9]];
        ends.map(|[a, b]| seen([x as f64 + a, z as f64 + b], stands, side, high))
    };
    tiles(own).into_iter().flat_map(cross).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_of(all: &[[i64; 2]]) -> Parts {
        all.iter().flat_map(|own| whole(*own)).collect()
    }

    /// The whole tiles of it, and that it has nothing else.
    fn told(own: &Parts) -> Vec<[i64; 2]> {
        let all: BTreeSet<_> = own.iter().map(|own| own.0).collect();
        let all: Vec<_> = all.into_iter().collect();
        assert_eq!(all_of(&all), *own);
        all
    }

    #[test]
    fn it_goes_from_the_first_tile_to_the_mouse() {
        assert_eq!(pulled([0.5, 0.5], [2.2, 1.1], 80), [[0, 0], [3, 2]]);
        assert_eq!(pulled([2.2, 1.1], [0.5, 0.5], 80), [[0, 0], [3, 2]]);
        assert_eq!(pulled([0.5, 0.5], [0.6, 0.6], 80), [[0, 0], [1, 1]]);
        assert_eq!(pulled([0.5, 0.5], [9.5, -9.5], 4), [[0, -3], [4, 1]]);
    }

    #[test]
    fn each_game_has_its_word_for_a_colour() {
        let own = Node::read(
            "<A><ValidRect>1677775360</ValidRect><MoveBorderColor>-1</MoveBorderColor></A>",
        );
        let found = many_colors(&own, Which::Anno1800).unwrap();
        assert_eq!((found.frame, found.around), ([0.0, 210.0 / 255.0, 0.0], [1.0; 3]));
        assert_eq!(many_colors(&own, Which::Anno117), None);
        let own = own_117("<None>1677775360</None><Tritanopia>5</Tritanopia>");
        assert_eq!(many_colors(&own, Which::Anno117).unwrap().around, found.frame);
    }

    fn own_117(text: &str) -> Node {
        let each = ["ValidRect", "MoveBorderColor"].map(|own| format!("<{own}>{text}</{own}>"));
        Node::read(&format!("<A>{}</A>", each.concat()))
    }

    /// Run by hand, with the folders of the games in ANNO_GAMES.
    #[test]
    #[ignore = "needs the games (ANNO_GAMES)"]
    fn both_games_say_how_their_move_tool_looks() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let own = many(&game).expect("the rules for many");
            println!("MOVES {:?}: {own:?}", game.which);
            assert!(own.most > 0 && own.colors.is_some());
        }
    }

    #[test]
    fn a_field_is_written_and_read() {
        let own = all_of(&[[-2, 3], [-1, 3], [-1, 4]]);
        let drawn = made(7, &own, [0.5, 0.0]).unwrap();
        assert_eq!((drawn.corner, drawn.size), ([-2.5, 3.0], [8, 2]));
        assert_eq!(parts(&drawn, [0.5, 0.0]), own);
        assert_eq!(read(&written(&drawn)), Some(drawn));
        for line in ["field 7 0 0 4 1 111", "field 7 0 0 4 1 0000", "field 7 0 0 4 1 1121", "x"] {
            assert_eq!(read(line), None);
        }
        assert_eq!(made(7, &Parts::new(), [0.0; 2]), None);
        // Three tiles in a corner: eight sides lie outside.
        assert_eq!(border(&own, [0.0; 2], 1.0, 0.0).len(), 2 * 8);
        assert_eq!(crosses(&own, [0.0; 2], 1.0, 0.0).len(), 4 * 3);
    }

    /// The house stands at 0, 0; the first tile lies beside it.
    #[test]
    fn what_is_taken_or_joined_to_nothing_is_left_out() {
        let (house, none) = (all_of(&[[0, 0]]), Parts::new());
        let own = drawn([[0, 0], [4, 1]], [1.5, 0.5], [&house, &none, &house], None);
        assert_eq!(told(&own), [[1, 0], [2, 0], [3, 0]]);
        // Something stands on the way: what lies behind it hangs on nothing.
        let taken = all_of(&[[0, 0], [2, 0]]);
        let own = drawn([[0, 0], [4, 1]], [1.5, 0.5], [&taken, &none, &house], None);
        assert_eq!(told(&own), [[1, 0]]);
        // A corner is no border.
        let own = drawn([[1, 1], [2, 2]], [1.5, 1.5], [&house, &none, &house], None);
        assert!(own.is_empty());
        // Over a field that is there already.
        let field = all_of(&[[1, 0]]);
        let own = drawn([[1, 0], [3, 1]], [1.5, 0.5], [&house, &field, &house], None);
        assert_eq!(told(&own), [[2, 0]]);
    }

    #[test]
    fn what_is_too_much_goes_from_the_far_side() {
        let (house, none) = (all_of(&[[0, 0]]), Parts::new());
        let of = |rect, from, left| told(&drawn(rect, from, [&house, &none, &house], Some(left)));
        assert_eq!(of([[1, 0], [6, 1]], [1.5, 0.5], 8), [[1, 0], [2, 0]]);
        // The last line goes tile by tile, the farthest one first.
        assert_eq!(of([[1, 0], [4, 2]], [1.5, 0.5], 20), [[1, 0], [1, 1], [2, 0], [2, 1], [3, 0]]);
        // Less than a tile too much stays.
        assert_eq!(of([[1, 0], [4, 1]], [1.5, 0.5], 9), [[1, 0], [2, 0], [3, 0]]);
        // To the other side: the house would be at the end of it.
        let house = all_of(&[[5, 0]]);
        let own = drawn([[0, 0], [5, 1]], [4.5, 0.5], [&house, &none, &house], Some(8));
        assert_eq!(told(&own), [[3, 0], [4, 0]]);
    }
}
