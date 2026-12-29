//! Where all pieces of a building that is assembled are at a moment: app/assembly.py.
use std::sync::Arc;

use crate::coming::{Coming, Site};
use crate::flight::{Piece, ride};
use crate::gives::GivesWay;
use crate::ground::Ground;
use crate::scene::Scene;
use crate::shape::{HOME, Pose, Way, plus};
use crate::staggers::Staggers;

pub struct Rise {
    site: Arc<Site>,
    pub ways: Vec<Box<dyn Coming>>,
    pub pieces: Vec<Piece>,
    ground: Ground,
    gives: GivesWay,
    /// What lands shakes those who stand there.
    staggers: Staggers,
    /// So many of the ways come after the ground; that itself does not rattle.
    light: usize,
}

impl Rise {
    /// *held*: of each of the first *ways* those that carry it; the others hit nothing.
    pub fn new(
        site: Arc<Site>,
        ways: Vec<Box<dyn Coming>>,
        held: &[Vec<usize>],
        pieces: Vec<Piece>,
        ground: Ground,
    ) -> Self {
        let gives = GivesWay::new(&ways, held, site.scene.ground, site.scene.size);
        let hits: Vec<_> = ways.iter().flat_map(|way| way.strikes()).collect();
        let staggers = Staggers::new(&hits);
        Self { site, ways, pieces, ground, gives, staggers, light: held.len() }
    }

    /// A whirlwind brings the pieces, until the second *ends* of the show.
    pub fn whirls(&mut self, ends: f64) {
        let [x, _, z] = self.site.scene.whole.middle();
        self.staggers = std::mem::take(&mut self.staggers).in_gale([x, z], ends);
    }

    pub fn scene(&self) -> &Scene {
        &self.site.scene
    }

    /// Where somebody who stands on the ground with their *feet* there is; None: not moved.
    pub fn push(&self, then: f64, feet: Way) -> Option<Pose> {
        self.staggers.with(None, self.site.scene.size, then, feet)
    }

    /// That *share* of what will come has gone from its place, with all who stand on it, before the
    /// first of it sets off.
    pub fn leaves(&self, share: f64, found: &mut Vec<Pose>) {
        let goes = |way| way < self.light || self.light == 0;
        let faded = |piece: &Piece| if piece.way.is_some_and(goes) { share } else { 0.0 };
        found.clear();
        found.extend(self.pieces.iter().map(|piece| Pose { faded: faded(piece), ..HOME }));
        ride(&self.pieces, found);
    }

    /// The Pose of each piece at the second *then* of the show.
    pub fn at(&self, then: f64, found: &mut Vec<Pose>) {
        let grounded = self.pieces.iter().any(|piece| piece.uncut);
        let moved = grounded.then(|| self.ground.at(&self.site.scene, then, |_| 0.0)).flatten();
        let felt = self.gives.now(then);
        let poses: Vec<Pose> = self.ways.iter().map(|way| way.at(then)).collect();
        found.clear();
        found.extend(self.pieces.iter().enumerate().map(|(number, piece)| {
            let Some(own) = piece.way else { return HOME }; // somebody
            let (mut pose, core) = (poses[own], self.ways[own].core());
            if then >= core.hits {
                let middle = piece.block.middle();
                if let Some(moved) = &moved {
                    pose = moved.carries(pose, middle, 1.0);
                }
                if !felt.is_empty() {
                    let light = if own < self.light { core.light } else { 0.0 };
                    let gives = self.gives.moved(number, own, middle[1], light, &felt);
                    pose.way = plus(pose.way, gives);
                }
            }
            if pose.angle != 0.0 && pose.spin.is_none() {
                pose.spin = core.spin;
            }
            pose
        }));
        ride(&self.pieces, found);
    }
}
