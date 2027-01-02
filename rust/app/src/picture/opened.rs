//! The open model: what is alone, clicked and chosen, and what the tree and the card are told of
//! it.

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anno_crowd::motion::alone::Place as Alone;
use anno_crowd::motion::named::Key;
use anno_crowd::opening::plan::Plan;
use anno_render::renderer::Spot;

use crate::Event;
use crate::choice::Part;
use crate::desk::tree::Listed;
use crate::framing::Framing;
use crate::limit::Without;
use crate::naming::clicked::Click;
use crate::naming::rows::{self, is_in, key_of};
use crate::opening::{Kept, Opens};
use crate::same_piece::{Mark, NOT_HERE};

use super::{HOME, Scene};

const HIDDEN: &str = "Hidden. Alt+H brings everything back.";
/// A click this soon after one on a name belongs to that one.
const DOUBLE: Duration = Duration::from_millis(500);

fn repeats_label(last: Option<(Instant, Key)>, key: Key, when: Instant) -> bool {
    last.is_some_and(|(then, previous)| key == previous && when.duration_since(then) < DOUBLE)
}

/// What was open alone and what was clicked, for the next view of the same object.
#[derive(Clone, Default)]
pub(super) struct Same {
    alone: Option<Mark>,
    pub(super) clicked: Option<Mark>,
}

/// What is alone, what was clicked and which row was chosen.
pub(super) type Holds = (Option<Alone>, Option<(Key, Click)>, Option<Alone>);

impl Scene {
    /// The second of a double click was there. True: one part is open alone now, or all are again.
    pub(super) fn opens_alone(&mut self, at: [i32; 2]) -> bool {
        if self.show.is_some() {
            return false;
        }
        let (projection, view) = self.camera.matrices();
        let spot = Spot { size: self.camera.size.map(|own| own as i32), at };
        let Ok(found) = self.model.pick(&mut self.marks, (&projection, &view), spot) else {
            return false;
        };
        let before = self.opening.alone();
        let number = found.and_then(|_| self.marks.piece.checked_sub(1)); // they count from 1
        self.hint = self.opens(Opens::Alone(number));
        let is_other = self.opening.alone() != before;
        if is_other {
            self.choice.clicks(None);
            self.told = Some(self.choice.told(None));
        }
        is_other
    }

    /// Whether the click was on the name of a part, which is then open alone. The second one of a
    /// double click would go back out of what the first one opened.
    pub(super) fn clicks_name(&mut self, at: [i32; 2], when: Instant) -> bool {
        let Some(key) = self.names.at(at) else { return false };
        if !repeats_label(self.named, key, when) {
            self.named = Some((when, key));
            self.hint = self.opens(Opens::Named(key));
            self.choice.clicks(None);
            self.told = Some(self.choice.told(None));
        }
        true
    }

    /// How far a piece or small thing is from its place.
    pub(super) fn way_of(&self, number: usize) -> Option<[f64; 3]> {
        let split = &self.pieces.split;
        let (opened, _) = self.opening.named(split)?;
        if number < split.boxes.len() {
            return opened.motion.offsets.get(number).copied();
        }
        let (now, home) = (opened.thing_box(number)?, opened.motion.room_of(split, number)?);
        Some([0, 1, 2].map(|at| now[at] - home[at]))
    }

    /// Tell the window what the card is about when that is something else now.
    fn tells_piece(&mut self) {
        let Some((opened, plan)) = self.opening.named(&self.pieces.split) else {
            (self.clicked_piece, self.row) = (None, None);
            self.names.marked = None;
            if self.about.take().is_some() {
                self.piece = Some(None);
            }
            return;
        };
        if self.choice.chosen.is_none() {
            (self.clicked_piece, self.row) = (None, None);
            self.names.marked = None;
        }
        let plan_at = Rc::as_ptr(plan) as usize;
        let own = ((self.clicked_piece, self.row), opened.alone.now, self.names.changes(), plan_at);
        if self.about != Some(own) {
            let had = self.about.replace(own);
            let piece = self.names.piece(&opened, plan, self.clicked_piece, self.row);
            if piece.is_some() || had.is_some_and(|own| own.0 != (None, None) || own.1.is_some()) {
                self.piece = Some(piece.map(Box::new));
            }
        }
    }

    fn holds(&self) -> Holds {
        (self.opening.alone(), self.clicked_piece, self.row)
    }

    /// What is open alone and what was clicked, for the next view of the same object.
    pub(super) fn marks_same(&self) -> Same {
        if let Some((own, _)) = self.sought.as_ref().filter(|own| own.1 == self.holds()) {
            return own.clone();
        }
        let Some((plan, _)) = self.opening.listed() else { return Same::default() };
        let mark = |own, at, of| self.origins.mark(&self.pieces.split, plan, own, at, of);
        let point = self.clicked_piece.and_then(|own| own.1.point);
        let material = self.clicked_piece.map(|own| own.1.material);
        Same {
            alone: self.opening.alone().and_then(|own| mark(own, None, None)),
            clicked: self.chosen_place().and_then(|own| mark(own, point, material)),
        }
    }

    /// Open as it was *kept*, with the same alone and the same clicked.
    pub(super) fn holds_again(&mut self, kept: Kept, same: Same) {
        let (split, yaw) = (&self.pieces.split, self.camera.yaw);
        let find = |plan: &Plan, own: &Option<Mark>| {
            own.as_ref().and_then(|own| self.origins.find(split, plan, own))
        };
        self.opening.takes_back(split, yaw, kept, |plan| Some(find(plan, &same.alone)?.0));
        if same.alone.is_none() && same.clicked.is_none() {
            return;
        }
        let Some((plan, _)) = self.opening.listed() else { return };
        let found = find(plan, &same.clicked);
        let is_gone = (same.alone.is_some() && self.opening.alone().is_none())
            || (same.clicked.is_some() && found.is_none());
        if let Some(mark) = &same.clicked {
            let place = found.map(|own| own.0);
            // Of the same name as there, if that is on it.
            let named = self.choice.chosen;
            let material = place.and_then(|own| {
                let all = self.names.materials_in(split, plan, own);
                named.filter(|own| all.contains(own)).or(all.first().copied())
            });
            match (found, material, mark.point) {
                (Some((own, number)), Some(material), Some(_)) => {
                    let key = (own.part, own.unit);
                    let click = Click { number, material, point: mark.point };
                    self.clicked_piece = Some((key, click));
                    self.names.marked = Some(key);
                }
                (Some((own, _)), Some(_), None) => {
                    self.row = Some(own);
                    self.names.marked = Some((own.part, own.unit));
                }
                _ => {}
            }
            self.choice.chosen = material;
            self.told = Some(self.choice.told(None));
        }
        if is_gone {
            self.says = Some(NOT_HERE);
        }
        self.sought = Some((same, self.holds()));
    }

    /// What the user has chosen, as the parts tree has it; None: nothing, or what is alone.
    pub(super) fn chosen_place(&self) -> Option<Alone> {
        let (split, (plan, _)) = (&self.pieces.split, self.opening.listed()?);
        if self.row.is_some() {
            return self.row;
        }
        let ((part, unit), own) = self.clicked_piece?;
        let afloat = || self.opening.named(split)?.0.motion.afloat(split, own.number);
        let is_piece = own.number < split.boxes.len();
        let number = if is_piece { afloat() } else { Some(own.number) };
        let whole = Alone { part, unit, piece: None, thing: None };
        number.map_or(Some(whole), |own| key_of(split, plan, own))
    }

    /// The pieces and small things of what is chosen in the open model; none: it is not open.
    pub(super) fn chosen_numbers(&self) -> Vec<usize> {
        let Some((own, (plan, _))) = self.chosen_place().zip(self.opening.listed()) else {
            return Vec::new();
        };
        let mut found = rows::numbers(plan, own);
        let split = &self.pieces.split;
        let pieces: HashSet<usize> = found.iter().copied().collect();
        // What stands on the pieces goes with them.
        let on = split.things.iter().enumerate().filter(|own| pieces.contains(&own.1.piece));
        found.extend(on.map(|own| split.boxes.len() + own.0));
        found
    }

    /// Tell the window what the parts tree shows when that is something else now.
    fn tells_tree(&mut self) {
        let chosen = self.chosen_place();
        let split = &self.pieces.split;
        let Some((plan, off)) = self.opening.listed().filter(|_| self.wishes.tree) else {
            if self.tree_of.take().is_some() {
                (self.rows, self.tree) = (None, Some(None));
            }
            return;
        };
        let (alone, at) = (self.opening.alone(), Rc::as_ptr(plan) as usize);
        let chosen = chosen.or(alone);
        let own = (at, self.names.changes(), [chosen, alone], self.opening.hides, off);
        if self.tree_of == Some(own) {
            return;
        }
        let is_same = self.tree_of.is_some_and(|had| (had.0, had.1) == (own.0, own.1));
        let rows = match self.rows.take().filter(|_| is_same) {
            Some(rows) => rows,
            None => Arc::new(self.names.rows(split, plan)),
        };
        // Asking for the rows may have told of new names.
        self.tree_of = Some((at, self.names.changes(), own.2, own.3, own.4));
        let hidden = rows.iter().map(|own| self.opening.is_hidden(split, own.key)).collect();
        self.rows = Some(rows.clone());
        self.tree = Some(Some(Box::new(Listed { rows, plan: at, chosen, alone, hidden })));
    }

    /// The user chose that row of the parts tree: like a click on all of it. Where something else
    /// is open alone, this is instead.
    pub fn chooses(&mut self, own: Alone) -> Option<String> {
        if self.opening.alone().is_some_and(|alone| !is_in(own, alone)) {
            return self.opens(Opens::Place(own));
        }
        let (plan, _) = self.opening.listed()?;
        let material = self.names.material_in(&self.pieces.split, plan, own)?;
        (self.row, self.clicked_piece) = (Some(own), None);
        self.names.marked = Some((own.part, own.unit));
        self.choice.chosen = Some(material);
        self.told = Some(self.choice.told(None));
        None
    }

    /// Hide exactly what was clicked in the open model, or see only that; false: there is no such
    /// thing (app/exploded_focus.py).
    fn does_opened(&mut self, part: Part) -> bool {
        if part == Part::All {
            self.opens(Opens::Unhides);
            return false; // the materials come back too
        }
        let Some(own) = self.chosen_place() else { return false };
        match part {
            Part::Hide => {
                self.opens(Opens::Hides(own, true));
                self.lets_go(); // it is not there to be clicked any more (hide_clicked)
                self.says = Some(HIDDEN);
            }
            Part::Alone => self.hint = self.opens(Opens::Place(own)),
            Part::Zoom => return self.goes_to(own),
            Part::All => return false,
        }
        self.told = Some(self.choice.told(None));
        true
    }

    /// The camera goes to that place of the open model.
    fn goes_to(&mut self, own: Alone) -> bool {
        let opened = self.opening.named(&self.pieces.split);
        let Some(room) = opened.and_then(|opened| self.box_around(&opened.0, own)) else {
            return false;
        };
        let corners: [[f32; 3]; 8] = std::array::from_fn(|corner| {
            [0, 1, 2].map(|axis| room[if corner >> axis & 1 == 0 { axis } else { axis + 3 }] as f32)
        });
        let framing = Framing::new(corners.iter(), [self.camera.yaw, self.camera.pitch]);
        let Some(framing) = framing else { return false };
        self.film.leave(&mut self.camera.eye());
        self.opening.looks_elsewhere();
        framing.fills(&mut self.camera);
        self.camera.moves();
        true
    }

    /// The names of the open model for the next picture; whether they are still on their way.
    pub fn names(&mut self, now: f64) -> bool {
        self.tells_piece();
        self.tells_tree();
        let is_wanted = self.wishes.names && self.show.is_none() && !self.films;
        let room = if is_wanted { self.names.room() } else { [self.names.room()[0], 0.0] };
        let mut moves = self.opening.makes_room(room, now, &mut self.camera);
        let clicked = self.clicked_piece.map(|own| (own.1.number, Some(own.1.material)));
        let clicked = clicked.filter(|own| own.0 >= self.pieces.split.boxes.len());
        let under = self.hover.over.and_then(|own| own.thing).map(|own| (own, self.hover.material));
        self.names.small = under.into_iter().chain(clicked).collect();
        self.names.small.dedup_by_key(|own| own.0);
        let is_wanted = is_wanted && self.model.without != Some(Without::Names);
        let cut = self.cut();
        match self.opening.named(&self.pieces.split).filter(|_| is_wanted) {
            Some((opened, plan)) => {
                let camera = self.camera.matrices();
                let place = (self.camera.size, now);
                self.names.arranges(&opened, plan, camera, place, cut.as_ref());
                moves |= self.names.moves;
            }
            None => self.names.leaves(),
        }
        moves
    }

    /// All of the model fills the picture from where the camera looks now.
    pub fn fills_anew(&mut self) {
        self.whole = self.choice.whole(&self.camera);
        self.frames();
    }

    /// Let the camera see all of the model.
    pub(super) fn frames(&mut self) {
        if self.whole.as_ref().is_some_and(|own| own.fills(&mut self.camera)) {
            self.opening.framed(&mut self.camera);
        }
    }

    /// Hide, show or go to parts.
    pub fn does(&mut self, part: Part) {
        if self.does_opened(part) {
            return;
        }
        if part == Part::Zoom && self.choice.chosen.is_none() {
            self.takes(Event::Key(HOME)); // as frame_selected in app/mesh_viewer.py
            return;
        }
        if part == Part::Zoom {
            self.film.leave(&mut self.camera.eye());
            self.opening.looks_elsewhere();
        }
        if self.choice.does(part, &mut self.camera) {
            self.model.hides(&self.choice.hidden);
        }
        self.told = Some(self.choice.told(None));
    }

    /// Nothing is clicked any more.
    fn lets_go(&mut self) {
        self.choice.clicks(None);
        (self.names.marked, self.row, self.clicked_piece) = (None, None, None);
        self.told = Some(self.choice.told(None));
    }

    /// Take the model apart as the user wants it. What there is to say about it.
    pub fn opens(&mut self, own: Opens) -> Option<String> {
        if own == Opens::Back && self.opening.alone().is_none() && self.clicked_piece.is_some() {
            // One step back is to let go of what was clicked (go_back in app/exploded_tool.py).
            self.lets_go();
            return None;
        }
        // With nothing open alone Esc skips what plays, as the button for it says.
        if own == Opens::Back && self.opening.alone().is_none() && self.skips() {
            return None;
        }
        // The floors of one direction are not the other's (turn and put_together, there too).
        if matches!(own, Opens::Toward(_) | Opens::Together) && self.chosen_place().is_some() {
            self.lets_go();
        }
        let wants_more = match own {
            Opens::To(amount) => amount != 0.0,
            Opens::View(is_on) => is_on,
            Opens::Toward(_) => true,
            Opens::Floors(more) => {
                if let Some(reason) =
                    self.opening.floor_block(&self.pieces.split, self.camera.yaw, more)
                {
                    return Some(reason.into());
                }
                more > 0
            }
            Opens::Turntable(_) | Opens::Together | Opens::Back => false,
            Opens::Alone(_) | Opens::Named(_) | Opens::Place(_) => false,
            Opens::Hides(..) | Opens::Unhides => false,
            Opens::Beside(_) if self.show.is_some() => return None,
            Opens::Beside(_) => false,
        };
        if wants_more && self.show.is_some() {
            if self.opening.is_home() {
                let thrown = self.show.iter().flat_map(|own| &own.thrown);
                self.opening.begins_at(&self.pieces.split, &self.poses, thrown);
            }
            self.explosions.leave();
            self.ends();
        }
        if own == Opens::View(false) {
            self.build_up = None;
            self.model.ends_plan();
        }
        // Shut during a show, that plays to its end with its film: only a hologram ends.
        let plays_on = own == Opens::View(false) && self.show.is_some();
        if matches!(own, Opens::View(_) | Opens::To(_) | Opens::Together) && !plays_on {
            self.film.go_home();
        }
        let was_alone = self.opening.alone();
        let said = self.opening.does(&self.pieces.split, self.camera.yaw, own);
        if self.opening.alone() != was_alone {
            // What was clicked before counts no more (_opened_inside and _step, there too).
            self.lets_go();
            self.film.go_home();
        }
        if !matches!(own, Opens::Beside(_)) {
            return said;
        }
        let (opened, plan) = self.opening.named(&self.pieces.split)?;
        let name = self.names.alone(&opened, plan).unwrap_or_default();
        said.map(|own| if name.is_empty() { own } else { format!("{own}: {name}") })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_repeats_require_the_same_part_and_unit_within_the_interval() {
        let key = (6, Some(1));
        let start = Instant::now();
        let last = Some((start, key));
        let next = start + Duration::from_millis(20);
        assert!(!repeats_label(None, key, next));
        assert!(repeats_label(last, key, next));
        assert!(!repeats_label(last, key, start + DOUBLE));
        assert!(!repeats_label(last, (6, Some(2)), next));
        assert!(!repeats_label(last, (7, Some(1)), next));
    }
}
