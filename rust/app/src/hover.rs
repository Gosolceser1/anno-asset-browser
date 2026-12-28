//! What the mouse is over in the open model: a thin frame shows what a click would tell about,
//! before it is clicked (app/exploded_hover.py). A row of the parts tree does the same.
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use anno_crowd::boxes::Ends;
use anno_crowd::motion::alone::Place;

use crate::Event;

/// The mouse rests this long before the picture looks under it.
const REST: Duration = Duration::from_millis(40);
/// Around what the mouse is over.
pub const COLOR: [f32; 3] = [0.78, 0.8, 0.84];

/// The pointer is a hand: a name can be clicked.
pub static ON_NAME: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
pub struct Hover {
    rests: Option<(Instant, [i32; 2])>,
    pub over: Option<Place>,
    /// The material there, if it was looked up.
    pub material: Option<usize>,
}

impl Hover {
    /// How long until the picture has to look; None: it does not.
    pub fn waits(&self) -> Option<Duration> {
        self.rests.map(|own| REST.saturating_sub(own.0.elapsed()))
    }

    /// Where the mouse rests now, once.
    pub fn looks(&mut self) -> Option<[i32; 2]> {
        let is_due = self.waits().is_some_and(|own| own.is_zero());
        is_due.then(|| self.rests.take()).flatten().map(|own| own.1)
    }

    /// That is under the mouse now; whether it is something else.
    pub fn points_at(&mut self, own: Option<Place>) -> bool {
        (self.rests, self.material) = (None, None);
        std::mem::replace(&mut self.over, own) != own
    }

    /// The mouse did that over the picture. *named*: what the name there tells of; None, when
    /// nothing there can be pointed at. Whether another thing is under it.
    pub fn takes(
        &mut self,
        event: Event,
        named: impl Fn([i32; 2]) -> Option<Option<Place>>,
    ) -> bool {
        let at = match event {
            Event::Move { x, y } => [x, y],
            Event::Leaves => {
                ON_NAME.store(false, Ordering::Relaxed);
                return self.points_at(None);
            }
            Event::Press { .. } => {
                self.rests = None;
                return false;
            }
            _ => return false,
        };
        let found = named(at);
        ON_NAME.store(matches!(found, Some(Some(_))), Ordering::Relaxed);
        match found {
            None => self.points_at(None),
            Some(Some(name)) => self.points_at(Some(name)),
            Some(None) => {
                self.rests = Some((Instant::now(), at));
                false
            }
        }
    }
}

/// The ends of the twelve edges of a box.
pub fn edges([left, low, back, right, high, front]: Ends) -> Vec<[f32; 3]> {
    let corner = |at: usize| {
        let pick = |axis: usize, ends: [f64; 2]| ends[at >> axis & 1] as f32;
        [pick(0, [left, right]), pick(1, [low, high]), pick(2, [back, front])]
    };
    let pairs = (0..8).flat_map(|one| [1, 2, 4].map(|axis| (one, one | axis)));
    pairs.filter(|own| own.0 != own.1).flat_map(|own| [corner(own.0), corner(own.1)]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_waits_until_the_mouse_rests() {
        let place = Place { part: 1, unit: None, piece: None, thing: None };
        let mut own = Hover::default();
        assert!(own.takes(Event::Move { x: 1, y: 2 }, |_| Some(Some(place))));
        assert!(!own.takes(Event::Move { x: 3, y: 2 }, |_| Some(None)));
        assert!(own.over == Some(place) && own.looks().is_none());
        own.rests = own.rests.map(|(then, at)| (then - REST, at));
        assert_eq!(own.looks(), Some([3, 2]));
        assert!(own.waits().is_none() && own.takes(Event::Leaves, |_| None));
        assert!(own.over.is_none());
    }

    #[test]
    fn a_box_has_twelve_edges() {
        let own = edges([0.0, 0.0, 0.0, 1.0, 2.0, 3.0]);
        assert_eq!(own.len(), 24);
        let long = |axis: usize| own.chunks(2).filter(|own| own[0][axis] != own[1][axis]).count();
        assert_eq!([long(0), long(1), long(2)], [4, 4, 4]);
    }
}
