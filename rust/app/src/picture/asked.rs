//! What only the checks ask.

use anno_effects::pushed::Stander;
use anno_effects::shape::{Block, Pose, plus};

use crate::carried::Moved;
use crate::hanging::Found;

use super::Scene;

impl Scene {
    /// It lost that share of its hit points.
    #[cfg(test)]
    pub fn hurts(&mut self, lost: f64) {
        self.model.wear = lost;
    }

    #[cfg(test)]
    pub fn tries_all(&self) -> (usize, Vec<String>) {
        self.model.tries_all()
    }

    /// `Shown::poses_differ`.
    pub fn poses_differ(&mut self, now: f64) -> Option<String> {
        self.model.poses_differ(now)
    }

    /// `Shown::levels`.
    pub fn levels(&self) -> Option<String> {
        self.model.levels()
    }

    /// The place that `lies.txt` calls *at*; None while no show lets something fall.
    pub fn place_of(&self, at: [f64; 3]) -> Option<[f64; 3]> {
        if let Some(show) = &self.show {
            return show.ruins.place_of(at);
        }
        let whole = self.pieces.whole();
        let ([x, y, z], size) = (whole.middle(), whole.diagonal());
        let zero = [x, y.min(whole.low[1]), z];
        Some(std::array::from_fn(|axis| at[axis] * size + zero[axis]))
    }

    /// What hangs in the air now, and the size of the model.
    pub fn hangs(&self) -> Option<(Vec<Found>, f64)> {
        let (own, show) = (self.hanging.as_ref()?, self.show.as_ref()?);
        let (poses, thrown) = (&self.poses[..], &show.thrown[..]);
        let moved = Moved { poses, thrown, ruins: Some(&show.ruins), floor: None };
        let ground = show.ruins.place_of([0.0; 3])?[1];
        Some((own.found(&self.pieces.split, &moved, ground), self.pieces.whole().diagonal()))
    }

    /// Where the people are now.
    pub fn people(&self) -> Vec<Block> {
        let now = |own: Stander| Block {
            low: plus(own.block.low, own.gone),
            high: plus(own.block.high, own.gone),
        };
        self.model.standers(self.lived).into_iter().map(now).collect()
    }

    /// The first gun of the show: its middle, half its size, and the yaw in which it fires.
    pub fn gun(&mut self) -> Option<([f64; 3], f64, f64)> {
        let (own, show) = (self.battery.now()?.cannon, self.show.as_ref()?);
        let row = show.guns(0.0)?;
        let middle = own.middle_at(*row.places.first()?, row.away);
        Some((middle, 0.5 * own.size(), row.away[0].atan2(row.away[1])))
    }

    /// Go on for so *many* pictures and draw each, *pace* of them in a second.
    pub fn draws_on(&mut self, many: u32, pace: f64) -> Result<(), String> {
        let from = self.last.unwrap_or(0.0);
        for picture in 1..=many {
            self.step(from + f64::from(picture) / pace)?;
            self.draw()?;
        }
        Ok(())
    }

    /// Where the pieces are now, after the first show.
    pub fn poses(&self) -> &[Pose] {
        &self.poses
    }

    /// Whether the film camera has the picture.
    pub fn is_filmed(&self) -> bool {
        self.film.plays()
    }

    /// The clock of what moves for itself.
    pub fn lived(&self) -> f64 {
        self.lived
    }

    /// What moves for itself is where it was at that second of its own, for two pictures that are
    /// compared (strips.rs).
    pub fn lives_at(&mut self, lived: f64, now: f64) -> Result<(), String> {
        (self.lived, self.last) = (lived, Some(now));
        self.step(now).map(drop)
    }

    /// What the camera sees from another place now: people grow with the distance, and who is too far away has gone.
    pub fn looks_again(&mut self) {
        self.lives_on();
        std::thread::sleep(crate::views::GOES);
        self.lives_on();
    }

    /// For a comparison: as `Shown::draws_all`.
    #[cfg(test)]
    pub fn draws_all(&mut self, are: [bool; 2]) {
        self.model.draws_all(are);
    }

    /// For a measurement: as `Shown::sun_costs`.
    #[cfg(test)]
    pub fn sun_costs(&mut self, own: anno_render::sun_sort::Costs) {
        self.model.sun_costs(own);
    }
}
