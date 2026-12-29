//! Whether the game ships a building with its fields and modules, and whether it has ground that it
//! works on, for the two switches in the View menu; and that building with them (`crate::fields`,
//! `crate::areas`). The first answer for Anno 117 takes seconds (its cities are read), so all of it
//! is asked for in threads.
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use anno_files::game::Which;
use anno_files::layouts::Layout;
use anno_files::work_area::Areas;

use super::{News, Reporter, plot};
use crate::fields::Farm;
use crate::model::Model;
use crate::plays::Picks;
use crate::shelf::Shelf;
use crate::wishes::Wishes;
use crate::{areas, fields, journal};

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
    /// All that its layouts have are borders of fields, and nothing that stands in them.
    OnlyBorders,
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
            Self::OnlyBorders => "the game ships only its border",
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
            // The first one that stands there is the building itself.
            Ok(_) => match Farm::of(&shelf.game, owners, &shelf.layouts, cfg) {
                Some(own) if own.stands.len() > 1 => Self::Shipped,
                _ => Self::OnlyBorders,
            },
        }
    }
}

/// What is known of the ground that it works on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ground {
    #[default]
    Nothing,
    Asked,
    /// It has some, and what grows there can be drawn, or nothing does.
    There,
    /// The tiles can be marked; how this game plants its trees is not decoded.
    Bare,
    HasNone,
    Unread,
}

impl Ground {
    pub fn why_not(self) -> Option<&'static str> {
        Some(match self {
            Self::There | Self::Bare => return None,
            Self::Nothing => "",
            Self::Asked => "reading…",
            Self::HasNone => "it has none",
            Self::Unread => "cannot be read, see the log",
        })
    }

    /// What the menu says beside the switch while it can be used.
    pub fn lacks(self) -> &'static str {
        if self == Self::Bare { "its trees are not decoded yet" } else { "" }
    }

    fn of(shelf: &Arc<Shelf>, cfg: &str) -> Self {
        let own = grounds(shelf);
        let Ok(own) = own.as_ref() else { return Self::Unread };
        let Some(area) = own.of(cfg) else { return Self::HasNone };
        let grows = area.trees.iter().any(|own| !own.objects.is_empty());
        match shelf.which() {
            Which::Anno117 if grows => Self::Bare,
            _ => Self::There,
        }
    }
}

/// The work areas of one game, as long as it is not read anew.
type OfGame = (Weak<Shelf>, Arc<Result<Areas, String>>);

/// The work areas of that game; they are read once. Never on the thread of the window.
pub(super) fn grounds(shelf: &Arc<Shelf>) -> Arc<Result<Areas, String>> {
    static KNOWN: Mutex<Vec<OfGame>> = Mutex::new(Vec::new());
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    known.retain(|own| own.0.strong_count() > 0);
    if let Some(own) = known.iter().find(|own| own.0.as_ptr() == Arc::as_ptr(shelf)) {
        return own.1.clone();
    }
    let read = Areas::read(&shelf.game);
    if let Err(why) = &read {
        journal::tells(&format!("the work areas cannot be read: {why}"));
    }
    let own = Arc::new(read);
    known.push((Arc::downgrade(shelf), own.clone()));
    own
}

/// What a building stands with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum With {
    #[default]
    Nothing,
    Modules,
    Area,
    /// The modules that the user laid.
    Laid,
}

impl With {
    pub fn of(wishes: &Wishes) -> Self {
        match (wishes.modules, wishes.area, wishes.laid) {
            (true, ..) => Self::Modules,
            (_, true, _) => Self::Area,
            (.., true) => Self::Laid,
            _ => Self::Nothing,
        }
    }
}

/// The object *cfg* with what the user wants beside it, or alone where it has none.
pub fn opened(shelf: &Arc<Shelf>, cfg: &str, picks: Picks, with: With) -> Result<Model, String> {
    let is_there = match with {
        With::Nothing => false,
        With::Laid => true,
        With::Modules => Known::of(shelf, cfg) == Known::Shipped,
        With::Area => Ground::of(shelf, cfg).why_not().is_none(),
    };
    let own = match with {
        With::Modules if is_there => fields::opened(shelf, cfg, picks),
        With::Laid => plot::opened(shelf, cfg, picks),
        With::Area if is_there => areas::opened(shelf, cfg, picks),
        _ => return shelf.model(cfg, picks),
    };
    own.or_else(|why| {
        // Better alone than not at all.
        journal::tells(&format!("NOT DRAWN: what belongs to {cfg}: {why}"));
        shelf.model(cfg, picks)
    })
}

/// Answers one after the other. Of all that were asked for meanwhile only the last one counts.
pub fn reads(asked: &Receiver<Asked>, reporter: &Reporter) {
    while let Ok(first) = asked.recv() {
        let (shelf, file) = asked.try_iter().last().unwrap_or(first);
        let ground = Ground::of(&shelf, &file); // the quick one first
        reporter.tell(News::Farm(file.clone(), Known::Asked, ground));
        let own = Known::of(&shelf, &file);
        reporter.tell(News::Farm(file, own, ground));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wishes::Sees;

    #[test]
    fn one_of_the_two_at_a_time() {
        let mut own = Wishes::default();
        assert_eq!(With::of(&own), With::Nothing);
        let steps = [
            (Sees::Modules(true), With::Modules),
            (Sees::Area(true), With::Area),
            (Sees::Modules(false), With::Area),
            (Sees::Modules(true), With::Modules),
            (Sees::Area(false), With::Modules),
            (Sees::Modules(false), With::Nothing),
            (Sees::Laid(true), With::Laid),
            (Sees::Area(true), With::Area),
            (Sees::Laid(true), With::Laid),
            (Sees::Laid(false), With::Nothing),
        ];
        for (step, with) in steps {
            own.take(step);
            assert_eq!(With::of(&own), with);
        }
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn each_work_area_has_its_answer() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Arc::new(Shelf::read(std::path::Path::new(folder)).unwrap());
            let clock = std::time::Instant::now();
            let all = grounds(&shelf);
            println!("{:?}: read in {:.2} s", shelf.which(), clock.elapsed().as_secs_f64());
            let all = &all.as_ref().as_ref().unwrap().all;
            let bare = all.iter().filter(|own| Ground::of(&shelf, &own.files[0]) == Ground::Bare);
            let bare = bare.count();
            println!("  {} areas, {bare} of them without their trees", all.len());
            all.iter().for_each(|own| println!("  {} {}", own.name, own.files[0]));
            assert!(!all.is_empty() && (bare > 0) == (shelf.which() == Which::Anno117));
            let other = shelf.catalogue.things.iter().flat_map(|own| &own.files);
            let has_none = |own: &&String| Ground::of(&shelf, own) == Ground::HasNone;
            assert!(other.into_iter().any(|own| has_none(&own)));
        }
    }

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
            let bare = many(Known::OnlyBorders);
            println!("{:?}: {shipped}, {bare} only borders, {without} without", shelf.which());
            println!("  {:.1} s", clock.elapsed().as_secs_f64());
            told.iter().for_each(|own| println!("  {own:?}"));
            assert!(shipped > 0 && without > 0 && shipped + bare + without == told.len());
            let resident = shelf.catalogue.things.iter().flat_map(|own| &own.files);
            let other = resident.into_iter().find(|own| shelf.modules().unwrap().of(own).is_none());
            assert_eq!(Known::of(&shelf, other.unwrap()), Known::NoModules);
        }
    }
}
