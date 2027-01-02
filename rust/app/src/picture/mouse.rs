//! Clicks, double clicks, pulling and hovering.

use std::time::Instant;

use anno_crowd::boxes::Ends;
use anno_crowd::motion::alone::Place as Alone;
use anno_crowd::motion::named::Key;
use anno_files::scene::Stand;
use anno_render::renderer::Spot;

use crate::desk::in_hand::{Plot, Plots};
use crate::desk::{CONTROL, SHIFT};
use crate::hand::Hand;
use crate::model::Model;
use crate::naming::clicked::Click;
use crate::planned::Hold;
use crate::pulling::{Pulling, ground_at};
use crate::slice_tool::{self};
use crate::system::GetAsyncKeyState;
use crate::window::double_click;
use crate::{Button, Event};

use super::{HOME, HOME_KEY, Scene, first_look};

/// The buttons of the mouse, as GetAsyncKeyState knows them.
const BUTTONS: [i32; 3] = [1, 2, 4];
const NEAR: u32 = 2; // pixels: a second click so near is a double click
const PUSH_IT: &str = "Shift+drag pushes a piece aside · Esc puts this one back";

// Both times are from the window. A slow pick must neither split a double click
// nor turn two single clicks that waited in the queue into a double click.
fn click_number(
    last: Option<(Instant, [i32; 2], u32)>,
    at: [i32; 2],
    when: Instant,
    limit: u32,
) -> u32 {
    let near = |own: [i32; 2]| (0..2).all(|axis| own[axis].abs_diff(at[axis]) <= NEAR);
    let prior = last.filter(|&(then, own, _)| {
        near(own) && when.duration_since(then).as_millis() <= u128::from(limit)
    });
    prior.map_or(1, |own| own.2 + 1)
}

impl Scene {
    /// Do what the user wants; whether the picture is another one then.
    pub fn takes(&mut self, event: Event) -> bool {
        if matches!(event, Event::Key(HOME | HOME_KEY)) {
            self.film.leave(&mut self.camera.eye());
            let (size, is_parallel) = (self.camera.size, self.camera.is_parallel);
            self.camera = first_look(&self.framed, self.front, self.seen_as_in_game());
            (self.camera.size, self.camera.is_parallel) = (size, is_parallel);
            self.frames();
            return true;
        }
        let mut changed = self.camera.takes(event);
        if matches!(event, Event::Size { .. }) && self.camera.is_framed() {
            self.frames();
        }
        if std::mem::take(&mut self.camera.lost) {
            self.says = Some("Press F to bring the object back");
            changed = true;
        }
        if let Event::Release(_, when) = event
            && let Some((button, x, y)) = self.camera.clicked.take()
            && button != Button::Middle
        {
            let at = [x, y];
            if self.lays(button, at) {
                return true;
            }
            if button == Button::Right || !self.is_taken(at, when) {
                self.clicks(button, at);
            }
            changed = true;
        }
        changed
    }

    /// Whether a click with the left button there does something else than choose a part: that
    /// on a name, that which places the hole, and the second of a double click (`_release` and
    /// `_press_more` in app/mesh_viewer.py).
    fn is_taken(&mut self, at: [i32; 2], when: Instant) -> bool {
        if self.clicks_name(at, when) {
            self.clicked = None;
            return true;
        }
        self.named = None;
        let number = click_number(self.clicked, at, when, double_click());
        self.clicked = Some((when, at, number));
        // The third and all after it would close and open again what the second one opened.
        let is_open = self.opening.listed().is_some() && self.show.is_none();
        number > 2 && is_open
            || self.places_hole(at, number == 2)
            || number == 2 && self.opens_alone(at)
    }

    /// Whether the click says where the hole is, instead of choosing a part. *is_second*: of a
    /// double click, whose first one may have said it.
    fn places_hole(&mut self, at: [i32; 2], is_second: bool) -> bool {
        if std::mem::take(&mut self.has_placed) && is_second {
            return true;
        }
        let with_ctrl = GetAsyncKeyState(CONTROL) < 0;
        if !self.slice.takes_click(with_ctrl) {
            return false;
        }
        let Some(place) = self.place_at(at) else {
            self.says = Some(slice_tool::MISSED);
            return true;
        };
        self.has_placed = true;
        self.slice.opens_at(place);
        self.archers.dismiss();
        if GetAsyncKeyState(SHIFT) < 0 {
            self.calls_archers();
        }
        true
    }

    /// Whether that click lays a module of the building, or takes one away.
    fn lays(&mut self, button: Button, at: [i32; 2]) -> bool {
        self.goes_over_plot(at);
        self.sees_stand();
        let Some(plot) = &mut self.laying else { return false };
        if button == Button::Right {
            // It comes down in this scene; the next one is without it.
            let gone = plot.takes(GetAsyncKeyState(SHIFT) < 0);
            if !gone.is_empty() {
                self.takes_away(&gone);
            }
        } else {
            plot.lays();
        }
        true
    }

    /// With nothing in hand the building is meant that is drawn under the mouse, also by its roof,
    /// and not the one whose tiles lie behind it there.
    fn sees_stand(&mut self) {
        let Some(at) = self.laying.as_ref().and_then(Plot::looks_at) else { return };
        let (projection, view) = self.camera.matrices();
        let spot = Spot { size: self.camera.size.map(|own| own as i32), at };
        let found = self.model.pick(&mut self.marks, (&projection, &view), spot).ok().flatten();
        let own = found.and_then(|own| self.choice.stand(own));
        let own = own.and_then(|own| self.all_stands().get(own)).cloned();
        if let Some(plot) = &mut self.laying {
            plot.sees_stand(own);
        }
    }

    /// The mouse is there, over the tiles; whether the picture changes.
    fn goes_over_plot(&mut self, at: [i32; 2]) -> bool {
        if let Some(plot) = &mut self.laying {
            plot.is_at(at);
        }
        let to = self.ground_at(at).map(|[x, z]| [self.side * x, z]);
        self.laying.as_mut().is_some_and(|own| own.goes(to))
    }

    /// The grid of the game for what is laid now.
    pub(super) fn lays_tiles(&mut self) {
        if let Some(plot) = &mut self.laying {
            plot.sees(self.held.is_some());
            let cues = plot.heard();
            cues.into_iter().for_each(|own| own.sounds(self.ground));
            // Before `holds_building`: Anno 117 takes another look into the hand after each.
            let (all, what) = plot.sets_down();
            for own in all {
                self.sets_down_as(&own, what);
            }
        }
        if let Some(own) = self.laying.as_mut().and_then(|own| own.grid(self.side)) {
            self.builds_on(Some(own));
        }
        self.holds_building();
    }

    /// The building or the module in hand stands where the mouse is, and looks as it may stand there.
    fn holds_building(&mut self) {
        let Some(plot) = &mut self.laying else { return };
        if plot.leaves() {
            self.hangs_up(None);
        } else if let Some((stand, may)) = plot.hand() {
            // The state of what may not stand there is 0 in both games: Anno 1800 0x140b33f20,
            // Anno 117 0x1435043d3 to 0x14350449a, from the reasons against
            // it (confirmed 2026-12-30, job 210).
            self.moves_hand(&stand, if may { Hold::Free } else { Hold::State(0) });
        } else {
            self.hides_hand();
        }
    }

    /// Whether the scene with those comes too early: more was built or taken away since it was asked
    /// for, and what was set down meanwhile would be gone until the next one.
    pub(super) fn is_ahead_of(&self, stands: &[Stand]) -> bool {
        matches!(&self.laying, Some(Plot::Town(town)) if !town.is_built(stands))
    }

    fn hangs_up(&mut self, own: Option<Model>) {
        if let Err(why) = self.takes_in_hand(own) {
            crate::journal::tells(&format!("NOT DRAWN in the hand: {why}"));
        }
    }

    /// What the window wants of the tiles.
    pub(super) fn plots(&mut self, own: Plots) {
        match own {
            Plots::Shown(mut own) => {
                // Read anew because something was undone: the user stays where they are.
                let is_first = self.laying.is_none();
                if let (Some(own), Some(before)) = (&mut own, &self.laying) {
                    own.goes_on(before);
                }
                self.laying = own.map(|own| *own);
                if self.laying.is_none() {
                    self.hangs_up(None);
                }
                self.builds_on(None); // `lays_tiles` goes on
                if let Some(plot) = self.laying.as_ref().filter(|_| is_first) {
                    let most = self.camera.radius / plot.room();
                    // As with the wheel: else it is framed anew when the row under it comes.
                    let [x, y] = self.camera.size.map(|own| own as i32 / 2);
                    for _ in 0..60 {
                        if self.camera.zoom > most {
                            self.camera.takes(Event::Wheel { notches: -1.0, x, y });
                        }
                    }
                }
            }
            Plots::Hand(cfg, model) => {
                if self.laying.as_mut().is_some_and(|own| own.brings(&cfg)) {
                    self.hangs_up(Some(*model));
                }
            }
            own => {
                self.sees_stand();
                if let Some(plot) = &mut self.laying {
                    plot.does(own);
                }
            }
        }
    }

    fn ground_at(&self, at: [i32; 2]) -> Option<[f64; 2]> {
        let (projection, view) = self.camera.matrices();
        ground_at((&projection, &view), self.camera.size, at, self.level())
    }

    /// The user takes the part of the open model there, or the object of the scene; whether there
    /// is one.
    pub(super) fn pulls(&mut self, at: [i32; 2]) -> bool {
        self.goes_over_plot(at);
        if let Some(plot) = &mut self.laying {
            plot.lays_on(true);
            plot.lays();
            return true;
        }
        if self.grabs(at) {
            return true;
        }
        let (projection, view) = self.camera.matrices();
        let spot = Spot { size: self.camera.size.map(|own| own as i32), at };
        let found = self.model.pick(&mut self.marks, (&projection, &view), spot).ok().flatten();
        let stand = found.and_then(|own| self.choice.stand(own));
        let own = stand.zip(self.ground_at(at));
        self.pulling =
            own.and_then(|(own, from)| Pulling::new(own, from, self.choice.corners_of(own)));
        self.pulling.is_some()
    }

    fn grabs(&mut self, at: [i32; 2]) -> bool {
        if self.show.is_some() {
            return false;
        }
        let (projection, view) = self.camera.matrices();
        let spot = Spot { size: self.camera.size.map(|own| own as i32), at };
        let place = self.model.place(&mut self.marks, (&projection, &view), spot);
        let number = self.marks.piece.checked_sub(1);
        let split = &self.pieces.split;
        // Beside the model it takes the piece that was taken out.
        let taken_out = || {
            let number = self.opening.lifted()?;
            let room = self.box_of(number)?;
            Some((std::array::from_fn(|axis| 0.5 * (room[axis] + room[axis + 3])), number))
        };
        let found = place.ok().flatten().zip(number).or_else(taken_out);
        self.hand = found.and_then(|(point, number)| {
            let pieces = self.opening.held(split, number);
            // A small thing that was clicked goes without the piece that it is on.
            let is_thing =
                |own: &(Key, Click)| own.1.number == number && number >= split.boxes.len();
            let is_alone = !pieces.is_empty() && self.clicked_piece.as_ref().is_some_and(is_thing);
            let pieces = if is_alone { vec![number] } else { pieces };
            (!pieces.is_empty()).then(|| Hand::new(pieces, point, at))
        });
        self.hand.is_some()
    }

    /// The box of a piece or a small thing of the open model where it is now.
    pub(super) fn box_of(&self, number: usize) -> Option<Ends> {
        let split = &self.pieces.split;
        let (opened, _) = self.opening.named(split)?;
        let Some(home) = split.boxes.get(number) else { return opened.thing_box(number) };
        let way = opened.motion.offsets.get(number)?;
        Some(std::array::from_fn(|at| home[at] + way[at % 3]))
    }

    /// Whether *event* belongs to the hand on a part of the open model.
    fn is_held(&mut self, event: Event) -> bool {
        let Some(hand) = &mut self.hand else { return false };
        match event {
            Event::Move { x, y } => {
                let (projection, view) = self.camera.matrices();
                let way = hand.goes([x, y], (&projection, &view), self.camera.size[1]);
                self.opening.pulls(&hand.pieces, way);
            }
            Event::Release(Button::Left, _) => {
                if let Some(speed) = hand.throws() {
                    self.opening.pushes(&hand.pieces, speed);
                }
                self.hand = None;
            }
            _ => return false,
        }
        true
    }

    /// Whether *event* belongs to the object that is pulled, and which one went how far then.
    pub(super) fn pulled(&mut self, event: Event) -> (bool, Option<(usize, [f64; 2])>) {
        if self.is_held(event) {
            return (true, None);
        }
        if let Some(plot) = self.laying.as_mut().filter(|own| own.is_laying()) {
            match event {
                Event::Release(Button::Left, _) => plot.lays_on(false),
                Event::Move { x, y } => return (self.goes_over_plot([x, y]), None),
                _ => return (false, None),
            }
            return (true, None);
        }
        match event {
            Event::Move { x, y } if self.pulling.is_some() => {
                let to = self.ground_at([x, y]);
                if let (Some(own), Some(to)) = (&mut self.pulling, to) {
                    own.goes(to);
                }
                (true, None)
            }
            Event::Release(Button::Left, _) => match self.pulling.take() {
                Some(own) => (true, own.ended().map(|way| (own.stand, way))),
                None => (false, None),
            },
            _ => (false, None),
        }
    }

    /// The user clicked there: a part is chosen, or none any more.
    fn clicks(&mut self, button: Button, at: [i32; 2]) {
        let (projection, view) = self.camera.matrices();
        let spot = Spot { size: self.camera.size.map(|own| own as i32), at };
        match self.model.pick(&mut self.marks, (&projection, &view), spot) {
            Ok(found) => {
                let number = found.and_then(|_| self.marks.piece.checked_sub(1));
                let key = number.and_then(|own| self.opening.key_of(&self.pieces.split, own));
                if self.is_again(found, key.zip(number)) {
                    self.choice.chosen = None;
                } else {
                    self.choice.chosen = found;
                }
                let material = self.choice.chosen; // none, if it was clicked twice
                let number = number.filter(|_| material.is_some());
                let key = key.filter(|_| material.is_some());
                let split = &self.pieces.split;
                let is_afloat = |own| self.opening.named(split)?.0.motion.afloat(split, own);
                if number.and_then(is_afloat).is_some() {
                    self.says = Some(PUSH_IT);
                }
                self.names.marked = key;
                self.row = None;
                if key.is_some() {
                    self.names.clues.stands(&self.model.stand(self.lived));
                }
                self.clicked_piece = key.zip(number.zip(material)).map(|(key, own)| {
                    let number = own.0;
                    let place = self.model.place(&mut self.marks, (&projection, &view), spot);
                    let point = place.ok().flatten().zip(self.way_of(number));
                    let point = point.map(|(own, way)| [0, 1, 2].map(|at| own[at] - way[at]));
                    (key, Click { number, material: own.1, point })
                });
            }
            Err(why) => crate::journal::tells(&format!("nothing can be clicked: {why}")),
        }
        self.told = Some(self.choice.told((button == Button::Right).then_some(at)));
    }

    /// Whether the click on the material *found* lets go of what was clicked before. In the open
    /// model, where it was on *own*, the same material on another piece is another thing; and all
    /// of a small thing is one, and so is a wall in the air (`clicked` in app/exploded_tool.py).
    fn is_again(&self, found: Option<usize>, own: Option<(Key, usize)>) -> bool {
        let is_same = found == self.choice.chosen;
        let split = &self.pieces.split;
        let one = |(key, number): (Key, usize)| {
            let afloat = || self.opening.named(split)?.0.motion.afloat(split, number);
            (key, if number < split.boxes.len() { afloat() } else { Some(number) })
        };
        let Some(now) = own.map(one) else { return is_same };
        let before = self.clicked_piece.map(|own| one((own.0, own.1.number)));
        before == Some(now) && (is_same || now.1.is_some())
    }

    /// What is under the mouse in the open model, if anything there can be pointed at: the name of
    /// a part; Some(None): what is drawn there is not looked up yet.
    pub(super) fn hovers(&mut self, event: Event) -> bool {
        if self.laying.is_some() {
            return matches!(event, Event::Move { x, y } if self.goes_over_plot([x, y]));
        }
        let is_open = self.points_at_things();
        let names = &self.names;
        let named = |at| {
            let is_held = BUTTONS.iter().any(|&own| GetAsyncKeyState(own) < 0);
            let whole = |(part, unit)| Alone { part, unit, piece: None, thing: None };
            (is_open && !is_held).then(|| names.at(at).map(whole))
        };
        let changed = self.hover.takes(event, named);
        changed && self.marks_under()
    }

    /// The model is open and its names are wanted, and no film or show plays.
    pub(super) fn points_at_things(&self) -> bool {
        let is_open = self.opening.named(&self.pieces.split).is_some();
        is_open && self.wishes.names && self.show.is_none() && !self.films
    }

    /// The mouse is over that row of the parts tree.
    pub(super) fn under(&mut self, own: Option<Alone>) -> bool {
        let own = own.filter(|_| self.points_at_things());
        self.hover.points_at(own) && self.marks_under()
    }

    fn marks_under(&mut self) -> bool {
        self.names.under = self.hover.over.map(|own| (own.part, own.unit));
        true
    }

    /// Look at what is drawn where the mouse rests, once it does.
    pub(super) fn looks_under(&mut self) -> bool {
        let Some(at) = self.hover.looks().filter(|_| self.points_at_things()) else {
            return false;
        };
        let (projection, view) = self.camera.matrices();
        let spot = Spot { size: self.camera.size.map(|own| own as i32), at };
        let found = self.model.pick(&mut self.marks, (&projection, &view), spot).ok().flatten();
        let number = found.and_then(|_| self.marks.piece.checked_sub(1));
        let split = &self.pieces.split;
        let own = number.and_then(|number| {
            let (part, unit) = self.opening.key_of(split, number)?;
            let thing = (number >= split.boxes.len()).then_some(number);
            Some(Alone { part, unit, piece: None, thing })
        });
        let changed = self.hover.points_at(own);
        self.hover.material = found;
        changed && self.marks_under()
    }

    /// The place on the whole model at that point of the picture.
    fn place_at(&mut self, at: [i32; 2]) -> Option<[f64; 3]> {
        let (projection, view) = self.camera.matrices();
        let spot = Spot { size: self.camera.size.map(|own| own as i32), at };
        let found = self.model.place_uncut(&mut self.marks, (&projection, &view), spot);
        found.map_err(|why| crate::journal::tells(&format!("no place is found: {why}"))).ok()?
    }

    /// The place on the model nearest to the middle of the picture: under the cloth of a tent,
    /// say, there is nothing in the middle itself.
    pub(super) fn near_middle(&mut self) -> Option<[f64; 3]> {
        let [wide, high] = self.camera.size;
        slice_tool::around_middle()
            .find_map(|[x, y]| self.place_at([(wide * x) as i32, (high * y) as i32]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn queued_releases_preserve_the_click_interval_and_target() {
        let at = [1056, 275];
        let first = Instant::now() - Duration::from_secs(2);
        let pair = |place, gap, n| {
            click_number(Some((first, at, n)), place, first + Duration::from_millis(gap), 500)
        };
        assert_eq!(click_number(None, at, first, 500), 1);
        assert_eq!(pair(at, 15, 1), 2);
        assert_eq!(pair([1058, 273], 500, 1), 2);
        assert_eq!(pair(at, 501, 1), 1);
        assert_eq!(pair([1059, 275], 15, 1), 1);
        assert_eq!(pair([1056, 272], 15, 1), 1);
        assert_eq!(pair(at, 15, 2), 3);
    }
}
