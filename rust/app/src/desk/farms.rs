//! Whether the game ships a building with its fields and modules, for the switch in the View menu.
//! The first answer for Anno 117 takes seconds (its cities are read), so it comes from a thread.
use std::sync::Arc;
use std::sync::mpsc::Receiver;

use anno_files::layouts::Layout;

use super::{News, Reporter};
use crate::shelf::Shelf;

/// How the game ships the building *cfg* with its modules; none: it does not. The first time it takes
/// seconds: never on the thread of the window or of the picture.
pub fn layouts<'a>(shelf: &'a Shelf, cfg: &str) -> Result<Vec<&'a Layout>, &'a str> {
    Ok(shelf.layouts.of(&shelf.game, shelf.modules()?, cfg))
}

/// Which file is asked about, and of which game.
pub type Asked = (Arc<Shelf>, String);

/// What is known of the object on show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Known {
    /// No building of a game is open.
    #[default]
    Nothing,
    Asked,
    /// The game has a layout of it.
    Shipped,
    /// It has modules, but stands with them in no file of the game.
    NoLayout,
    NoModules,
    /// The files that say it cannot be read; the log says why.
    Unread,
}

impl Known {
    /// Why the switch is grey; None: it can be used.
    pub fn why_not(self) -> Option<&'static str> {
        Some(match self {
            Self::Shipped => return None,
            Self::Nothing => "",
            Self::Asked => "reading…",
            Self::NoLayout => "the game ships no layout",
            Self::NoModules => "it has none",
            Self::Unread => "cannot be read, see the log",
        })
    }

    fn of(shelf: &Shelf, cfg: &str) -> Self {
        // What cannot be read is told there, once.
        let Ok(owners) = shelf.modules() else { return Self::Unread };
        if owners.of(cfg).is_none() {
            return Self::NoModules;
        }
        match layouts(shelf, cfg) {
            Err(_) => Self::Unread,
            Ok(own) if own.is_empty() => Self::NoLayout,
            Ok(_) => Self::Shipped,
        }
    }
}

/// Answers one after the other. Of all that were asked for meanwhile only the last one counts.
pub fn reads(asked: &Receiver<Asked>, reporter: &Reporter) {
    while let Ok(first) = asked.recv() {
        let (shelf, file) = asked.try_iter().last().unwrap_or(first);
        let own = Known::of(&shelf, &file);
        reporter.tell(News::Farm(file, own));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn each_building_with_modules_has_its_answer() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(std::path::Path::new(folder)).unwrap();
            let clock = std::time::Instant::now();
            let all = &shelf.modules().unwrap().all;
            let files = all.iter().filter_map(|own| Some((own.files.first()?, &own.name)));
            let told: Vec<_> = files.map(|own| (Known::of(&shelf, own.0), own)).collect();
            let many = |what| told.iter().filter(|own| own.0 == what).count();
            let (shipped, without) = (many(Known::Shipped), many(Known::NoLayout));
            println!("{:?}: {shipped} with a layout, {without} without", shelf.which());
            println!("  {:.1} s", clock.elapsed().as_secs_f64());
            told.iter().for_each(|own| println!("  {own:?}"));
            assert!(shipped > 0 && without > 0 && shipped + without == told.len());
            let resident = shelf.catalogue.things.iter().flat_map(|own| &own.files);
            let other = resident.into_iter().find(|own| shelf.modules().unwrap().of(own).is_none());
            assert_eq!(Known::of(&shelf, other.unwrap()), Known::NoModules);
        }
    }
}
