//! The tool "Slicing plane and round hole" of the View menu: what the user does with it. The twin
//! of app/slice_tool.py. The desk and the picture each have one and tell it the same, so that the
//! bar shows what the picture has. The archers who light the burning hole: burn/crew.rs.
use crate::burn::edge;
use crate::slicing::{Cut, Direction, FIRST_HOLE};

pub const TIP: &str = "Cuts the model open so you can look inside. The orange line is where the \
                       cut meets a wall. C switches it on and off.";
pub const DIRECTION_TIP: &str = "Where the cut comes from. \"Facing you\" takes the camera's \
                                 direction now and stays there when you turn; choose it again \
                                 for a new one. \"Round hole\" opens the model where you click, \
                                 \"Burning hole\" does it with fire.";
pub const FLIP_TIP: &str = "Show the other side of the cut, or only what is in the hole";
pub const HOW_TO_PLACE: &str = "Click where the hole should be. Ctrl+click moves it later.";
pub const MISSED: &str = "There is nothing to open there. Click on the model.";

/// The lines around the plane (GUIDE_COLOR in app/gl_viewer.py).
pub const GUIDE: [f32; 3] = [0.45, 0.62, 0.82];

/// What cuts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum With {
    Plane(Direction),
    Hole,
    Burning,
}

impl With {
    /// In the order of the list.
    pub fn all() -> impl Iterator<Item = Self> {
        Direction::ALL.into_iter().map(Self::Plane).chain([Self::Hole, Self::Burning])
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Plane(own) => own.name(),
            Self::Hole => "Round hole",
            Self::Burning => "Burning hole",
        }
    }

    pub fn is_hole(self) -> bool {
        matches!(self, Self::Hole | Self::Burning)
    }
}

/// What the user does with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slices {
    Shown(bool),
    To(f64),
    Flip,
    With(With),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliceTool {
    pub is_on: bool,
    pub cut: Cut,
    pub with: With,
    /// The next click says where the hole is.
    pub places: bool,
    /// A burning hole is to be lit; then the second at which it was, until nothing changes more.
    is_to_light: bool,
    /// It is not lit yet: the archers who do it are on their way.
    is_held: bool,
    lit: Option<f64>,
    /// The seconds since then, and those that the fire has played.
    burnt: f64,
    clock: f64,
}

/// Seconds until nothing changes any more.
const COLD: f64 = edge::OUT + edge::COOLING;
const LONGEST_STEP: f64 = 0.1;

impl Default for SliceTool {
    fn default() -> Self {
        let with = With::Plane(Direction::Above);
        Self {
            is_on: false,
            cut: Cut::default(),
            with,
            places: false,
            is_to_light: false,
            is_held: false,
            lit: None,
            burnt: COLD,
            clock: 0.0,
        }
    }
}

impl SliceTool {
    /// *to_eye*: the unit way from the model to the camera; *middle*: gives the place on the
    /// model that is in the middle of the picture. The desk knows neither, and needs neither.
    pub fn takes(&mut self, own: Slices, to_eye: [f64; 3], middle: impl FnOnce() -> [f64; 3]) {
        match own {
            Slices::Shown(is_on) => {
                self.is_on = is_on;
                self.places &= is_on;
            }
            Slices::To(amount) => self.cut = self.cut.resized(amount),
            Slices::Flip => self.cut = self.cut.flipped(),
            Slices::With(with) => {
                (self.with, self.places) = (with, with.is_hole());
                let burns = with == With::Burning;
                match (with, self.cut) {
                    (With::Plane(direction), cut) => self.cut = cut.turned(direction, to_eye),
                    (_, Cut::Hole { centre, amount, only, .. }) => {
                        self.cut = Cut::Hole { centre, amount, only, burns };
                    }
                    (_, Cut::Plane { .. }) => {
                        // One to see at once.
                        let centre = middle();
                        self.cut = Cut::Hole { centre, amount: FIRST_HOLE, only: false, burns };
                    }
                }
                self.lights();
            }
        }
    }

    /// Whether a click says where the hole is, instead of choosing a part.
    pub fn takes_click(&self, with_ctrl: bool) -> bool {
        self.is_on && matches!(self.cut, Cut::Hole { .. }) && (self.places || with_ctrl)
    }

    /// The hole is there from now on.
    pub fn opens_at(&mut self, place: [f64; 3]) {
        if let Cut::Hole { centre, .. } = &mut self.cut {
            *centre = place;
            self.places = false;
            self.lights();
        }
    }

    /// One that burns starts small.
    fn lights(&mut self) {
        (self.lit, self.is_held) = (None, false);
        self.is_to_light = matches!(self.cut, Cut::Hole { burns: true, .. });
        self.burnt = if self.is_to_light { 0.0 } else { COLD };
    }

    /// Whether a burning hole is shown.
    pub fn burns(&self) -> bool {
        self.is_on && matches!(self.cut, Cut::Hole { burns: true, amount, .. } if amount > 0.0)
    }

    /// Whether one that is to be lit has to wait for the archers: until then nothing is cut.
    pub fn holds(&mut self, is_held: bool) {
        self.is_held = is_held && self.is_to_light;
    }

    pub fn is_held(&self) -> bool {
        self.is_held
    }

    /// Let the fire go on to that second; whether it burns. *lasts*: at least so many seconds.
    pub fn step(&mut self, now: f64, lasts: f64) -> bool {
        if self.is_held {
            return self.is_on;
        }
        if std::mem::take(&mut self.is_to_light) {
            self.lit = Some(now);
        }
        let Some(lit) = self.lit else { return false };
        let before = std::mem::replace(&mut self.burnt, now - lit);
        self.clock += (self.burnt - before).clamp(0.0, LONGEST_STEP);
        if self.burnt >= lasts.max(COLD) {
            (self.lit, self.burnt) = (None, COLD);
        }
        self.is_on
    }

    /// The seconds since a burning hole was lit and those that its fire has played; None: nothing
    /// burns.
    pub fn burning(&self) -> Option<(f64, f64)> {
        self.lit.filter(|_| self.burns()).map(|_| (self.burnt, self.clock))
    }

    /// The share of its size that a hole has now.
    pub fn opened(&self) -> f64 {
        if self.burnt >= COLD { 1.0 } else { edge::opened(self.burnt) }
    }

    /// How its edge shines on a model with that *diagonal*.
    pub fn glow(&self, diagonal: f64) -> [f64; 4] {
        edge::glow(self.burnt, diagonal, self.clock)
    }
}

/// Places in the picture, in shares of it: its middle and rings around that, up first: what
/// stands above a gap.
pub fn around_middle() -> impl Iterator<Item = [f64; 2]> {
    let ring = |ring: u32| {
        let way = 0.07 * f64::from(ring);
        (0..if ring == 0 { 1 } else { 8 }).map(move |turn| {
            let (sin, cos) = (f64::from(turn) * std::f64::consts::FRAC_PI_4).sin_cos();
            [0.5 + way * sin, 0.5 - way * cos]
        })
    };
    (0..6).flat_map(ring)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::slicing::FIRST_AMOUNT;

    const EYE: [f64; 3] = [0.0, 0.0, 1.0];

    fn after(all: &[Slices]) -> SliceTool {
        let mut own = SliceTool::default();
        all.iter().for_each(|&one| own.takes(one, EYE, || [1.0, 2.0, 3.0]));
        own
    }

    #[test]
    fn a_hole_begins_small_and_a_plane_after_it_anew() {
        let hole = [Slices::Shown(true), Slices::To(0.9), Slices::With(With::Hole)];
        let own = after(&hole);
        assert_eq!(
            own.cut,
            Cut::Hole { centre: [1.0, 2.0, 3.0], amount: FIRST_HOLE, only: false, burns: false }
        );
        assert!(own.takes_click(false));
        let plane = Slices::With(With::Plane(Direction::Front));
        let own = after(&[&hole[..], &[plane]].concat());
        assert_eq!(own.cut, Cut::Plane { away: EYE, amount: FIRST_AMOUNT });
        assert!(!own.takes_click(true));
    }

    #[test]
    fn the_first_click_places_the_hole_and_later_only_one_with_ctrl() {
        let mut own = after(&[Slices::Shown(true), Slices::With(With::Hole)]);
        own.opens_at([4.0, 5.0, 6.0]);
        assert!(matches!(own.cut, Cut::Hole { centre: [4.0, 5.0, 6.0], .. }));
        assert!(!own.takes_click(false) && own.takes_click(true));
        own.takes(Slices::Shown(false), EYE, || [0.0; 3]);
        assert!(!own.takes_click(true));
    }

    #[test]
    fn a_burning_hole_opens_and_a_click_lights_it_anew() {
        let mut own = after(&[Slices::Shown(true), Slices::With(With::Burning)]);
        assert!(own.step(5.0, 0.0) && own.opened() < 0.02);
        assert!(own.step(5.0 + edge::SECONDS, 0.0) && own.opened() == 1.0);
        assert!(own.step(5.0 + COLD, 0.0) && !own.step(6.0 + COLD, 0.0));
        own.opens_at([4.0, 5.0, 6.0]);
        assert!(own.step(50.0, 0.0) && own.opened() < 0.02);
        own.takes(Slices::With(With::Hole), EYE, || [0.0; 3]);
        assert!(!own.step(51.0, 0.0) && own.opened() == 1.0);
    }

    #[test]
    fn a_hole_waits_for_the_archers() {
        let mut own = after(&[Slices::Shown(true), Slices::With(With::Burning)]);
        own.holds(true);
        assert!(own.step(5.0, 0.0) && own.is_held() && own.burning().is_none());
        own.holds(false);
        assert!(own.step(7.0, 0.0) && own.burning() == Some((0.0, 0.0)));
        own.holds(true);
        assert!(!own.is_held()); // it burns already
    }

    #[test]
    fn the_search_begins_in_the_middle_and_goes_up_first() {
        let all: Vec<_> = around_middle().collect();
        assert_eq!((all.len(), all[0], all[1]), (41, [0.5, 0.5], [0.5, 0.43]));
    }

    #[test]
    fn the_desk_shows_the_amount_that_the_picture_has() {
        let own = [Slices::To(0.3), Slices::Flip, Slices::With(With::Plane(Direction::Side))];
        let mut desk = SliceTool::default();
        own.iter().for_each(|&one| desk.takes(one, [0.0; 3], || [0.0; 3]));
        assert_eq!(desk.cut.amount(), after(&own).cut.amount());
        assert_eq!(desk.with.name(), "Side to side");
    }
}
