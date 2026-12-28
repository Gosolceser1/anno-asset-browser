//! What holds the pictures up.

use crate::limit::{Finder, Without};
use crate::trace::Trace;

use super::Scene;

impl Scene {
    /// Try what the picture would gain without each thing that it has.
    pub(super) fn finds_limit(&mut self, goal: f64) -> Result<(), String> {
        let (is_plain, is_game) = (self.wishes.is_plain(), self.model.light.game.is_some());
        let has = |own: &Without| match own {
            Without::Pixels | Without::Slower => true,
            Without::Moving => self.model.lives(),
            Without::People => self.model.has_people(),
            Without::SunShadow => !is_plain,
            Without::LampShadows => !is_plain && self.model.has_lamp_shadows(),
            Without::Cloth => self.model.has_cloth(),
            Without::Names => self.points_at_things(),
            Without::Corners => !is_plain && is_game,
            Without::Dust => !self.clouds.is_empty() || self.battery.now().is_some(),
            Without::SmoothEdges => self.wishes.smooth && self.samples > 0,
        };
        self.finder = Some(Finder::new(goal, has));
        self.trace = Some(Trace::new(goal)?);
        Ok(())
    }
}
