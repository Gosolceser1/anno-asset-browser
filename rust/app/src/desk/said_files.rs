//! A double click on a line of the messages opens the file that the line names. Under a file in the
//! report of "Compare its style with the game's" the lines are about that file: they open it too,
//! with the colours of the view that shows what the line says (judging.rs).
use anno_files::style_looks::MEASURES;
use anno_files::style_marks::JudgedBy;

use super::does::{Does, Page};
use super::fields::Field;
use super::list::Chosen;
use super::{State, leads};
use crate::wishes::Sees;

/// So the report names what the view "Sharpness of its pictures" shows.
const SHARPNESS: &str = "pixels on a tile of surface";

/// The first word with a path of the game in that line, as the game writes it.
fn path(line: &str) -> Option<&str> {
    let from = line.find("data/")?;
    let ends = |own: char| own.is_whitespace() || "\",;:()'".contains(own);
    let own = line[from..].split(ends).next()?.trim_end_matches('.');
    own.rsplit('/').next().is_some_and(|name| name.contains('.')).then_some(own)
}

/// Which file line *at* of the *lines* means, and which view shows what it says.
fn meant<'a>(lines: &[&'a str], at: usize) -> Option<(&'a str, Option<JudgedBy>)> {
    let line = *lines.get(at)?;
    if let Some(own) = path(line) {
        return Some((own, None));
    }
    if !line.starts_with("    ") {
        return None;
    }
    let over = lines[..at].iter().rev().find(|own| !own.starts_with(' '))?;
    let own = path(over).filter(|own| own.len() == over.trim_end().len())?;
    let by = if line.contains(SHARPNESS) {
        Some(JudgedBy::Sharpness)
    } else {
        // "wall_diff.dds: brightness 12.0, …", the first of the measures.
        line.contains(&format!(": {} ", MEASURES[0])).then_some(JudgedBy::Brightness)
    };
    Some((own, by))
}

impl State {
    /// Open what the line of the messages names in which the mouse was pressed; whether it was.
    pub(super) fn opens_said(&self) -> bool {
        let Some(at) = self.entries.line_of_mark(Field::Messages) else { return false };
        let text = self.entries.text(Field::Messages);
        let lines: Vec<&str> = text.lines().collect();
        let Some((file, by)) = meant(&lines, at) else { return false };
        let Some(shelf) = self.shelf().filter(|own| own.game.has(file)) else {
            self.say(format!("The game that is open has no {file}"));
            return true;
        };
        self.page.set(Page::Assets);
        let lead = leads::of(&shelf, file);
        self.shows(Some(Chosen { lead, file: file.into() }));
        if by.is_some() {
            self.does(Does::Sees(Sees::Judges(by)));
        }
        self.lay_out();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPORT: [&str; 8] = [
        "data/mod/house.cfg",
        "    compared with 12 buildings",
        "  STANDS OUT: 2",
        "    wall_diff.dds, on 45 % of its surface: brightness 12.0, theirs 80.0 to 120.0. The \
         nearest of the game, to use or to compare: villa_diff.dds.",
        "    wall_diff.dds: pixels on a tile of surface: 40 (usual 200 to 400)",
        "",
        "3 files",
        "    read",
    ];

    #[test]
    fn a_line_of_the_report_means_its_building() {
        let own = |at| meant(&REPORT, at);
        let house = "data/mod/house.cfg";
        assert_eq!(own(0), Some((house, None)));
        assert_eq!(own(1), Some((house, None)));
        assert_eq!(own(3), Some((house, Some(JudgedBy::Brightness))));
        assert_eq!(own(4), Some((house, Some(JudgedBy::Sharpness))));
        // A title of a group, an empty line, and what stands under no file.
        assert_eq!([own(2), own(5), own(6), own(7), own(8)], [None; 5]);
    }

    #[test]
    fn a_path_is_found_in_a_sentence() {
        let own = path("  missing: data/graphics/a.dds (named by data/b.cfg)");
        assert_eq!(own, Some("data/graphics/a.dds"));
        assert_eq!([path("data/graphics"), path("nothing here")], [None; 2]);
        assert_eq!(path("see data/a/b.cfg."), Some("data/a/b.cfg"));
    }
}
