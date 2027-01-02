//! The keyboard goes from button to button with Tab: a frame shows where it is, only when a key
//! moved it there (app/focus_ring.py). And what the keys do on a slider (app/scrub_bar.py).
use std::cell::Cell;

use super::does::Does;
use super::part::{Brush, Kind, Part};
use crate::system::Rect;

const THICK: i32 = 2;
const GAP: i32 = 1; // between the control and the frame

/// Where the keyboard is: the number of the part, and what it does. And the card that it left:
/// Tab comes back to that one (app/picture_grid.py).
#[derive(Default)]
pub struct Ring(Cell<Option<(usize, Does)>>, Cell<Option<Does>>);

fn is_card(part: &Part) -> bool {
    matches!(part.kind, Kind::Card)
}

/// Rows have keys of their own; of the cards the arrows go from one to the next.
fn is_stop(part: &Part) -> bool {
    let is_own = matches!(part.does, Some(Does::Tree(_) | Does::Row(_)));
    part.is_used() && !is_own && part.does != Some(Does::Time)
}

impl Ring {
    pub fn hides(&self) -> bool {
        self.1.set(None);
        self.0.take().is_some()
    }

    /// Esc from an enlarged image returns focus to its card. The next Esc must
    /// clear that focus and continue to the gallery's usual Back action.
    pub fn consumes_escape(&self) -> bool {
        let image = matches!(self.0.get(), Some((_, Does::Image(_))));
        self.hides() && !image
    }

    pub fn stands_at(&self, does: Does) {
        self.0.set(Some((usize::MAX, does)));
    }

    /// The part that has the keyboard. The bars are laid out anew all the time.
    pub fn part(&self, parts: &[Part]) -> Option<usize> {
        let (at, does) = self.0.get()?;
        let is_it = |own: &Part| own.does == Some(does);
        if parts.get(at).is_some_and(is_it) { Some(at) } else { parts.iter().position(is_it) }
    }

    pub fn goes_on(&self, parts: &[Part], is_back: bool) {
        let many = parts.len();
        let from = self.part(parts);
        let next = (1..=many).map(|by| match (from, is_back) {
            (Some(at), false) => (at + by) % many,
            (Some(at), true) => (at + many - by) % many,
            (None, false) => by - 1,
            (None, true) => many - by,
        });
        let is_in = from.is_some_and(|at| is_card(&parts[at]));
        if let Some(at) = from.filter(|_| is_in) {
            self.1.set(parts[at].does);
        }
        let left = self.1.get();
        let own = parts.iter().position(|own| is_card(own) && left.is_some() && own.does == left);
        let first = own.or_else(|| parts.iter().position(is_card));
        let is_next = |&at: &usize| {
            is_stop(&parts[at]) && (!is_card(&parts[at]) || (!is_in && first == Some(at)))
        };
        let to = next.into_iter().find(is_next);
        self.0.set(to.and_then(|at| Some((at, parts[at].does?))));
    }

    pub fn draw(&self, on: &Brush, parts: &[Part]) {
        let Some(at) = self.part(parts) else { return };
        let Rect { left, top, right, bottom } = parts[at].place;
        for by in GAP + 1..=GAP + THICK {
            let place =
                Rect { left: left - by, top: top - by, right: right + by, bottom: bottom + by };
            on.edge(place, on.theme.accent_near);
        }
    }
}

const PAGE_UP: usize = 0x21;
const PAGE_DOWN: usize = 0x22;
const END: usize = 0x23;
const HOME: usize = 0x24;
const LEFT: usize = 0x25;
const RIGHT: usize = 0x27;

/// Where a key moves a slider that stands at *value* and ends at *to*: a second (a twentieth of a
/// short one), a tenth of the whole, or an end. None: another key.
pub fn step(key: usize, value: f64, to: f64) -> Option<f64> {
    let small = (to / 20.0).min(1.0);
    let own = match key {
        LEFT => value - small,
        RIGHT => value + small,
        PAGE_UP => value - to / 10.0,
        PAGE_DOWN => value + to / 10.0,
        HOME => 0.0,
        END => to,
        _ => return None,
    };
    Some(own.clamp(0.0, to))
}

/// The value of a slider, 0 to 1.
pub fn share(kind: Kind) -> Option<f32> {
    match kind {
        Kind::Position(own) | Kind::Slider(own) => Some(own),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_round_over_what_can_be_used() {
        let part = |does| Part::new(Rect::default(), Kind::Button, "", does);
        let parts =
            [None, Some(Does::Menu), Some(Does::NotNow), Some(Does::Info), Some(Does::Time)];
        let parts = parts.map(part);
        let ring = Ring::default();
        let goes = |is_back| {
            ring.goes_on(&parts, is_back);
            ring.part(&parts)
        };
        assert_eq!([goes(false), goes(false), goes(false)], [Some(1), Some(3), Some(1)]);
        assert_eq!(goes(true), Some(3));
        assert!(ring.hides() && ring.part(&parts).is_none());
        assert_eq!(goes(true), Some(3));
    }

    #[test]
    fn the_cards_are_one_stop() {
        let part = |kind, does| Part::new(Rect::default(), kind, "", Some(does));
        let card = |own| part(Kind::Card, Does::Image(own));
        let [first, last] = [Does::Menu, Does::Info].map(|own| part(Kind::Button, own));
        let parts = [first, card(0), card(1), last];
        let ring = Ring::default();
        let goes = |is_back| {
            ring.goes_on(&parts, is_back);
            ring.part(&parts)
        };
        assert_eq!([goes(false), goes(false), goes(false)], [Some(0), Some(1), Some(3)]);
        assert_eq!(goes(true), Some(1));
        ring.stands_at(Does::Image(1));
        assert_eq!(ring.part(&parts), Some(2));
        assert_eq!([goes(false), goes(true)], [Some(3), Some(2)]);
        ring.hides();
        assert_eq!([goes(false), goes(false)], [Some(0), Some(1)]);
    }

    #[test]
    fn escape_from_the_returned_image_card_also_reaches_gallery_navigation() {
        let ring = Ring::default();
        let cards =
            [0, 1].map(|at| Part::new(Rect::default(), Kind::Card, "", Some(Does::Image(at))));
        // Open the first image, go right, then Esc restores the second card.
        ring.stands_at(Does::Image(1));
        assert_eq!(ring.part(&cards), Some(1));
        assert!(!ring.consumes_escape());
        assert_eq!(ring.part(&cards), None);
        // The Images toolbar button is a normal tab stop.
        ring.stands_at(Does::Images);
        assert!(ring.consumes_escape());
        assert!(!ring.consumes_escape());
    }

    #[test]
    fn keys_move_a_slider() {
        assert_eq!(step(RIGHT, 5.0, 120.0), Some(6.0));
        assert_eq!(step(LEFT, 1.0, 4.0), Some(0.8));
        assert_eq!(step(PAGE_DOWN, 115.0, 120.0), Some(120.0));
        assert_eq!([step(HOME, 9.0, 20.0), step(END, 9.0, 20.0)], [Some(0.0), Some(20.0)]);
        assert_eq!(step(0x41, 9.0, 20.0), None);
    }
}
