//! What the mouse holds over the tiles of the game: a module of the open building (`plot`), or a
//! building for the ground of the scene (`town`). The picture asks both the same.
use anno_files::scene::Stand;

use super::{plot, town};
use crate::ifo_lines::Colored;
use crate::laid_grid;
use crate::model::Model;

pub enum Plot {
    Modules(Box<plot::Fields>),
    Town(Box<town::Town>),
}

/// What the window is told.
#[derive(Clone, Debug)]
pub enum Shown {
    Modules(plot::Shown),
    Town(town::Shown),
}

/// What the window wants of it.
pub enum Plots {
    Shown(Option<Box<Plot>>),
    Modules(plot::Order),
    Town(town::Order),
    /// The model of that file, to hang on the mouse.
    Hand(String, Box<Model>),
}

/// What hangs on the mouse in the picture, and what was put down since it was last told.
#[derive(Default)]
pub struct Carried {
    /// The file whose model it is.
    cfg: Option<String>,
    /// The picture has that model and draws it; until then a frame shows where it goes.
    is_seen: bool,
    downs: Vec<Stand>,
    /// They were put down before the picture had the model.
    are_late: bool,
}

impl Carried {
    pub fn cfg(&self) -> Option<&String> {
        self.cfg.as_ref()
    }

    /// Whether the picture draws it.
    pub fn is_drawn(&self) -> bool {
        self.cfg.is_some() && self.is_seen
    }

    /// The model of that file was read, which is what is in hand.
    pub fn brings(&mut self, cfg: &str) {
        self.cfg = Some(cfg.into());
    }

    /// Whether it is not the model of what is in hand *now* any more; it is forgotten then.
    pub fn leaves(&mut self, now: Option<&String>) -> bool {
        let is_other = self.cfg.is_some() && self.cfg.as_ref() != now;
        if is_other {
            self.cfg = None;
        }
        is_other
    }

    /// Whether the picture has it by now; and whether that is new.
    pub fn sees(&mut self, is_there: bool) -> bool {
        std::mem::replace(&mut self.is_seen, is_there) != is_there
    }

    pub fn puts(&mut self, all: impl IntoIterator<Item = Stand>) {
        self.downs.extend(all);
    }

    /// What was put down since this was last asked, once there is a model for it in the picture.
    /// One that had to wait for that is left to the next scene when another look has come.
    pub fn sets_down(&mut self) -> Vec<Stand> {
        if !self.is_seen {
            self.are_late |= !self.downs.is_empty();
            return Vec::new();
        }
        let mut all = std::mem::take(&mut self.downs);
        if std::mem::take(&mut self.are_late) {
            all.retain(|own| self.cfg.as_ref() == Some(&own.cfg));
        }
        all
    }

    /// The scene is another one: the model went with the one before, and what was put down stands
    /// in this one.
    pub fn stands_anew(&mut self) {
        self.cfg = None;
        self.downs.clear();
    }

    /// What was read anew holds the same one.
    pub fn goes_on(&mut self, before: &Self) {
        self.cfg.clone_from(&before.cfg);
    }
}

impl Plot {
    /// How far from the middle it has to be seen.
    pub fn room(&self) -> f64 {
        match self {
            Self::Modules(own) => own.room(),
            Self::Town(own) => own.room(),
        }
    }

    /// The mouse is over that place, in the directions of the map; whether the picture changes.
    pub fn goes(&mut self, to: Option<[f64; 2]>) -> bool {
        match self {
            Self::Modules(own) => own.goes(to),
            Self::Town(own) => own.goes(to),
        }
    }

    /// Put down what is held.
    pub fn lays(&mut self) {
        match self {
            Self::Modules(own) => own.lays(),
            Self::Town(own) => own.lays(),
        };
    }

    /// Take away what lies under the mouse.
    pub fn takes(&mut self) {
        match self {
            Self::Modules(own) => own.takes(),
            Self::Town(own) => own.takes(),
        }
    }

    /// Whether all on the way of the mouse is laid.
    pub fn is_laying(&self) -> bool {
        match self {
            Self::Modules(own) => own.is_laying(),
            Self::Town(own) => own.is_laying,
        }
    }

    pub fn lays_on(&mut self, is_on: bool) {
        match self {
            Self::Modules(own) => own.lays_on(is_on),
            Self::Town(own) => own.lays_on(is_on),
        }
    }

    /// The ground was read anew: what the one *before* held stays in hand.
    pub fn goes_on(&mut self, before: &Self) {
        if let (Self::Town(own), Self::Town(before)) = (self, before) {
            own.goes_on(before);
        }
    }

    pub fn does(&mut self, own: Plots) {
        match (self, own) {
            (Self::Modules(its), Plots::Modules(own)) => its.does(own),
            (Self::Town(its), Plots::Town(own)) => its.does(own),
            _ => {} // meant for the one before
        }
    }

    /// The scene is another one: it has no grid yet.
    pub fn stands_anew(&mut self) {
        match self {
            Self::Modules(own) => own.stands_anew(),
            Self::Town(own) => own.stands_anew(),
        }
    }

    /// The grid of the game, when it has to be laid anew.
    pub fn grid(&mut self, side: f64) -> Option<laid_grid::Site> {
        match self {
            Self::Modules(own) => own.grid(side),
            Self::Town(own) => own.grid(side),
        }
    }

    /// What the window has to know, if that is something else than before.
    pub fn news(&mut self) -> Option<Shown> {
        match self {
            Self::Modules(own) => own.news().map(Shown::Modules),
            Self::Town(own) => own.news().map(Shown::Town),
        }
    }

    fn carried(&mut self) -> &mut Carried {
        match self {
            Self::Modules(own) => &mut own.carried,
            Self::Town(own) => &mut own.carried,
        }
    }

    /// The file of what is in hand.
    fn cfg(&self) -> Option<String> {
        match self {
            Self::Modules(own) => own.cfg().cloned(),
            Self::Town(own) => own.cfg().cloned(),
        }
    }

    /// The model of that file was read; whether it is what is in hand.
    pub fn brings(&mut self, cfg: &str) -> bool {
        let is_it = self.cfg().is_some_and(|own| own == cfg);
        if is_it {
            self.carried().brings(cfg);
        }
        is_it
    }

    /// Whether the model on the mouse is not what is in hand any more; it is forgotten then.
    pub fn leaves(&mut self) -> bool {
        let now = self.cfg();
        self.carried().leaves(now.as_ref())
    }

    /// Whether the picture has the model for the mouse by now.
    pub fn sees(&mut self, is_there: bool) {
        match self {
            Self::Modules(own) => {
                own.carried.sees(is_there);
            }
            Self::Town(own) => own.sees(is_there),
        }
    }

    pub fn sets_down(&mut self) -> Vec<Stand> {
        self.carried().sets_down()
    }

    /// Where the model on the mouse stands, and whether it may stand there.
    pub fn hand(&self) -> Option<(Stand, bool)> {
        match self {
            Self::Modules(own) => own.hand(),
            Self::Town(own) => own.hand(),
        }
    }

    pub fn lines(&self, side: f64, level: f64) -> Vec<Colored> {
        match self {
            Self::Modules(own) => own.lines(side, level),
            Self::Town(own) => own.lines(side, level),
        }
    }
}
