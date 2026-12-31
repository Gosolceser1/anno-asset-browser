//! What the mouse holds over the tiles of the game: a module of the open building (`plot`), or a
//! building for the ground of the scene (`town`). The picture asks both the same.
use anno_files::scene::Stand;
use anno_sound::happens::What;

use super::acts::Cue;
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
    /// Put down, and not yet given to the picture: their model is not there.
    downs: Vec<Stand>,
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

    /// It was taken away again before the picture had its model.
    pub fn takes_back(&mut self, gone: &Stand) {
        // Not by its farm: that goes with the building of the farm, also while this one waits.
        let at = |own: &Stand| (own.x, own.z, own.turn);
        self.downs.retain(|own| own.cfg != gone.cfg || at(own) != at(gone));
    }

    /// The file whose model has to come next: of the first one that was put down and waits for it,
    /// else of what is *held*. Anno 117 takes another look into the hand after each click, and a
    /// second click can be quicker than its model.
    pub fn next<'a>(&'a self, held: Option<&'a String>) -> Option<&'a String> {
        self.downs.first().map(|own| &own.cfg).or(held)
    }

    /// The same, when the picture has another one or none.
    pub fn wants(&self, held: Option<&String>) -> Option<String> {
        self.next(held).filter(|own| self.cfg.as_ref() != Some(own)).cloned()
    }

    /// What was put down and is of the model that the picture has; the others wait for theirs.
    pub fn sets_down(&mut self) -> Vec<Stand> {
        if !self.is_drawn() {
            return Vec::new();
        }
        let all = std::mem::take(&mut self.downs);
        let (own, others) = all.into_iter().partition(|own| self.cfg.as_ref() == Some(&own.cfg));
        self.downs = others;
        own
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

    /// The mouse is at that point of the picture.
    pub fn is_at(&mut self, at: [i32; 2]) {
        if let Self::Town(own) = self {
            own.at = Some(at);
        }
    }

    /// The point of the picture where it matters which building is drawn; None: it does not.
    pub fn looks_at(&self) -> Option<[i32; 2]> {
        match self {
            Self::Town(own) if own.is_empty_hand() => own.at,
            _ => None,
        }
    }

    /// That one is drawn there.
    pub fn sees_stand(&mut self, own: Option<Stand>) {
        if let Self::Town(town) = self {
            town.seen = own;
        }
    }

    /// Put down what is held.
    pub fn lays(&mut self) {
        match self {
            Self::Modules(own) => own.lays(),
            Self::Town(own) => own.lays(),
        };
    }

    /// Take away what lies under the mouse; the buildings that this was.
    pub fn takes(&mut self, with_shift: bool) -> Vec<Stand> {
        match self {
            Self::Modules(own) => {
                own.takes();
                Vec::new()
            }
            Self::Town(own) => own.takes(with_shift),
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

    /// The file whose model has to come next.
    fn cfg(&self) -> Option<String> {
        match self {
            Self::Modules(own) => own.carried.next(own.cfg()).cloned(),
            Self::Town(own) => own.carried.next(own.cfg()).cloned(),
        }
    }

    /// The model of that file was read; whether it is the one that has to come.
    pub fn brings(&mut self, cfg: &str) -> bool {
        let is_it = self.cfg().is_some_and(|own| own == cfg);
        if is_it {
            self.carried().brings(cfg);
        }
        is_it
    }

    /// Whether the model on the mouse is not the one that is needed any more; it is forgotten then.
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

    /// What was done with it since the last call and is to be heard.
    pub fn heard(&mut self) -> Vec<Cue> {
        match self {
            Self::Modules(_) => Vec::new(),
            Self::Town(own) => own.heard(),
        }
    }

    /// With what is heard of them.
    pub fn sets_down(&mut self) -> (Vec<Stand>, What) {
        let all = self.carried().sets_down();
        let mut what = What::Built;
        if !all.is_empty() {
            if let Self::Town(own) = self {
                what = own.set_down();
            }
            // Another model is needed now: the window has to hear of it.
            match self {
                Self::Modules(own) => own.is_new = true,
                Self::Town(own) => own.is_new = true,
            }
        }
        (all, what)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_quicker_than_its_model_gets_it_before_the_next_look() {
        let stand = |cfg: &str, x| Stand { cfg: cfg.into(), x, ..Stand::default() };
        let (one, two, held) = (stand("one", 1.0), stand("two", 2.0), "three".to_string());
        let mut own = Carried::default();
        own.puts([one.clone(), two.clone()]);
        assert!(own.sets_down().is_empty(), "no model yet");
        assert_eq!(own.wants(Some(&held)).as_deref(), Some("one"));
        own.brings("one");
        own.sees(true);
        assert_eq!(own.sets_down(), [one]);
        assert_eq!(own.wants(Some(&held)).as_deref(), Some("two"));
        own.takes_back(&two);
        assert_eq!(own.wants(Some(&held)), Some(held.clone()));
        own.brings("three");
        assert_eq!(own.wants(Some(&held)), None);
    }
}
