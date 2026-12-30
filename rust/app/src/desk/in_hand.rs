//! What the mouse holds over the tiles of the game: a module of the open building (`plot`), or a
//! building for the ground of the scene (`town`). The picture asks both the same.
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

    pub fn lines(&self, side: f64, level: f64) -> Vec<Colored> {
        match self {
            Self::Modules(own) => own.lines(side, level),
            Self::Town(own) => own.lines(side, level),
        }
    }
}
