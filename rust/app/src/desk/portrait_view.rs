//! How the game itself has a portrait seen: the camera of its files, right before the face.
//!
//! Both games ship small binary files (`anno_files::filedb`) with `FoV` and, in `ViewDescription`,
//! `From`, `At`, `Up` and `Direction`. Which one a screen takes stands in assets.xml, by the name of
//! the screen; an entry that names none has the one that properties.xml gives to each new entry.
//! That one is taken here, as a portrait alone belongs to no screen.
//!
//! Read in the exes on 2026-12-31; FoV goes from the top to the bottom of the picture, in radians:
//! - Anno 1800: 0x141e01fe0 (finds the words `FoV`, `From`, `At`) puts it at +4 of a projection;
//!   0x141c6d430 makes the picture of one: c = cos(FoV / 2) / sin(FoV / 2), [0][0] = c / (wide /
//!   high), [1][1] = c.
//! - Anno 117: 0x14a8b5e80 (`ViewDescription`; protected part) and 0x142308050, with
//!   the same formula.
//!
//! INFERRED in both: that the one of a portrait goes there; the fields are the same.
use anno_files::catalogue::sources;
use anno_files::cfg::Node;
use anno_files::filedb;
use anno_files::game::{Game, Which};

use crate::camera::SeenAs;
use crate::journal::notes;
use crate::shelf::Shelf;

/// The template of both games.
const TEMPLATE: &str = "Portrait";

/// Where properties.xml has the file for a new entry.
fn place(which: Which) -> [&'static str; 3] {
    match which {
        Which::Anno1800 => ["portrait", "portraitcameraambientconfig", "camfile"],
        Which::Anno117 => ["portraitconfig", "cameraambientconfig", "camerafile"],
    }
}

/// What the defaults for new entries say there.
fn usual(node: &Node, path: &[&str; 3]) -> Option<String> {
    let [outer, inner, name] = *path;
    let own = || {
        let own = node.child("defaultcontainervalues")?.child(outer)?.child(inner)?;
        Some(own.value(name).trim().to_owned()).filter(|own| !own.is_empty())
    };
    own().or_else(|| node.children.iter().find_map(|own| usual(own, path)))
}

fn numbers<const MANY: usize>(all: &[filedb::Entry], name: &str) -> Option<[f64; MANY]> {
    let own = filedb::bytes(all, name)?;
    if own.len() < 4 * MANY {
        return None;
    }
    let all = own.as_chunks::<4>().0;
    let found = std::array::from_fn(|at| f64::from(f32::from_le_bytes(all[at])));
    found.iter().all(|own: &f64| own.is_finite()).then_some(found)
}

fn of_file(data: &[u8]) -> Option<SeenAs> {
    let all = filedb::read(data)?;
    let view = filedb::child(&all, "ViewDescription")?;
    let [field] = numbers(&all, "FoV")?;
    Some(SeenAs { from: numbers(view, "From")?, at: numbers(view, "At")?, field })
}

/// For a portrait: how its game has the object *file* seen. What is missing stands in the journal.
pub fn of(shelf: &Shelf, file: &str) -> Option<SeenAs> {
    if shelf.catalogue.template_of(file) != Some(TEMPLATE) {
        return None;
    }
    let read = read(&shelf.game);
    read.map_err(|why| notes(&format!("the camera of a portrait: NOT FOUND: {why}"))).ok()
}

/// Err: what was NOT FOUND.
fn read(game: &Game) -> Result<SeenAs, String> {
    let text = game.bytes(sources(game.which).properties)?;
    let root = Node::read(&String::from_utf8_lossy(&text));
    let path = place(game.which);
    let file = usual(&root, &path).ok_or_else(|| format!("{} of a portrait", path[2]))?;
    of_file(&game.bytes(&file)?).ok_or_else(|| format!("{file}: not readable"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn both_games_look_a_portrait_in_the_face() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let game = Game::open(folder.as_ref()).unwrap();
            let own = read(&game).unwrap();
            println!("{:?}: {own:?}", game.which);
            let way: [f64; 3] = std::array::from_fn(|axis| own.at[axis] - own.from[axis]);
            // From before the face, which looks along -z, and hardly from the side.
            assert!(way[2] > 0.0 && (way[0] / way[2]).abs() < 0.1, "{way:?}");
            assert!(own.field > 0.1 && own.field < 0.4, "{}", own.field);
        }
    }
}
