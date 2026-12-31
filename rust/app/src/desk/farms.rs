//! Whether the game ships a building with its fields and modules, and whether it has ground that it
//! works on, for the two switches in the View menu; and that building with them (`crate::fields`,
//! `crate::areas`). The first answer for Anno 117 takes seconds (its cities are read), so all of it
//! is asked for in threads.
use std::sync::Arc;
use std::sync::mpsc::Receiver;

use anno_files::layouts::Layout;
use anno_files::scene::{SCENE, Stand};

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

/// Which file is asked about, and of which game; of a scene with what stands in it.
pub type Asked = (Arc<Shelf>, String, Vec<Stand>);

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
    /// The same, and none of them can be laid by hand either: the game draws their borders.
    NoTiles,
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
            Self::NoLayout => "the game ships no layout: use Lay out its modules below",
            Self::NoTiles => "the game ships no layout",
            Self::NoModules => "it has none",
            Self::OnlyBorders => "the game ships only its border",
            Self::Unread => "cannot be read, see the log",
        })
    }

    fn of(shelf: &Shelf, cfg: &str) -> Self {
        // What cannot be read is told there, once.
        let Ok(owners) = shelf.modules() else { return Self::Unread };
        let Some(owner) = owners.of(cfg) else { return Self::NoModules };
        let has_tiles = owner.modules.iter().any(|own| !own.is_added && !own.looks.is_empty());
        match layouts(shelf, cfg) {
            Err(_) => Self::Unread,
            Ok(own) if own.is_empty() && has_tiles => Self::NoLayout,
            Ok(own) if own.is_empty() => Self::NoTiles,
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
    /// It has some.
    There,
    HasNone,
    Unread,
}

impl Ground {
    pub fn why_not(self) -> Option<&'static str> {
        Some(match self {
            Self::There => return None,
            Self::Nothing => "",
            Self::Asked => "reading…",
            Self::HasNone => "it has none",
            Self::Unread => "cannot be read, see the log",
        })
    }

    fn of(shelf: &Arc<Shelf>, cfg: &str) -> Self {
        match shelf.areas() {
            Ok(own) if own.of(cfg).is_some() => Self::There,
            Ok(_) => Self::HasNone,
            Err(why) => {
                journal::tells(&format!("the work areas cannot be read: {why}"));
                Self::Unread
            }
        }
    }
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

/// What stands there then, for a file of it. None: nothing beside the object that is one itself;
/// the trees of a work area are none.
pub fn stands(shelf: &Shelf, cfg: &str, with: With) -> Option<Vec<Stand>> {
    let owners = shelf.modules().ok()?;
    let all = match with {
        With::Laid => plot::laid_for(shelf, owners, cfg),
        With::Modules if Known::of(shelf, cfg) == Known::Shipped => {
            Farm::of(&shelf.game, owners, &shelf.layouts, cfg)?.stands
        }
        _ => return None,
    };
    (all.len() > 1).then_some(all)
}

/// Answers one after the other. Of all that were asked for meanwhile only the last one counts.
pub fn reads(asked: &Receiver<Asked>, reporter: &Reporter) {
    while let Ok(first) = asked.recv() {
        let (shelf, file, stands) = asked.try_iter().last().unwrap_or(first);
        if file == SCENE {
            let is_there = areas::has_any(&shelf, &stands);
            let ground = if is_there { Ground::There } else { Ground::HasNone };
            reporter.tell(News::Farm(file, Known::Nothing, ground));
            continue;
        }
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
            let all = &shelf.areas().unwrap().all;
            println!("{:?}: read in {:.2} s", shelf.which(), clock.elapsed().as_secs_f64());
            println!("  {} areas", all.len());
            all.iter().for_each(|own| println!("  {} {}", own.name, own.files[0]));
            assert!(!all.is_empty());
            assert!(all.iter().all(|own| Ground::of(&shelf, &own.files[0]) == Ground::There));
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
            let drawn = many(Known::NoTiles);
            println!("  {drawn} of them can not be laid by hand either");
            println!("{:?}: {shipped}, {bare} only borders, {without} without", shelf.which());
            println!("  {:.1} s", clock.elapsed().as_secs_f64());
            told.iter().for_each(|own| println!("  {own:?}"));
            assert!(shipped > 0 && without > 0 && shipped + bare + without + drawn == told.len());
            let resident = shelf.catalogue.things.iter().flat_map(|own| &own.files);
            let other = resident.into_iter().find(|own| shelf.modules().unwrap().of(own).is_none());
            assert_eq!(Known::of(&shelf, other.unwrap()), Known::NoModules);
        }
    }
}
