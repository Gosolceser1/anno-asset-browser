//! Where all pieces of a building that is taken apart are at a moment: app/disassembly.py.
use std::sync::Arc;

use crate::falling::Heap;
use crate::ground::{Ground, Moved};
use crate::home::{WayHome, left, nearer};
use crate::leaving::Leaving;
use crate::scene::Scene;
use crate::shape::{Block, HOME, Pose, Way};
use crate::staggers::Staggers;
use crate::sweep::Sweep;

const HEAPS: f64 = 2.2; // of the size of the model: how wide the ground is where it can lie

/// One piece at home: which way it goes, None for the ground and for people, whether it is part of
/// the ground, and what carries it when it is somebody.
pub struct Piece {
    pub block: Block,
    pub way: Option<usize>,
    pub uncut: bool,
    pub rides: Option<usize>,
}

pub struct Flight {
    pub sweep: Sweep,
    /// The hits that throw some of them before that, and all that shakes them.
    pub throws: Vec<Sweep>,
    pub staggers: Staggers,
    pub scene: Arc<Scene>,
    pub ways: Vec<Box<dyn Leaving>>,
    pub pieces: Vec<Piece>,
    pub ground: Ground,
    home: WayHome,
}

impl Flight {
    pub fn new(
        scene: Arc<Scene>,
        mut ways: Vec<Box<dyn Leaving>>,
        pieces: Vec<Piece>,
        ground: Ground,
    ) -> Self {
        settle(&scene, &mut ways);
        let weights: Vec<f64> = ways.iter().map(|way| way.core().weight).collect();
        let own = pieces.iter().filter_map(|piece| Some((piece.way?, piece.block)));
        let ends = ways.iter().map(|way| way.core().ends).fold(0.0, f64::max);
        let unseen = ways.iter().map(|way| way.at(ends + 1.0).faded >= 1.0).collect();
        let home = WayHome::new(&weights, unseen, own);
        let (sweep, throws, staggers) = (Sweep::Nobody, Vec::new(), Staggers::default());
        Self { sweep, throws, staggers, scene, ways, pieces, ground, home }
    }

    /// What hits in it shakes those who stand near; again once other pieces hit.
    pub fn shakes(&mut self) {
        self.staggers = Staggers::new(self.ways.iter().flat_map(|way| &way.core().strikes));
    }

    /// How far that *piece* is on its way back after the share *gone* of all of it.
    pub fn home(&self, piece: usize, gone: f64) -> Option<f64> {
        let way = self.pieces.get(piece)?.way;
        Some(if gone > 0.0 { self.home.share(way, gone) } else { 0.0 })
    }

    /// The same for the ground and all that stands on it.
    pub fn ground_home(&self, gone: f64) -> f64 {
        self.home.share(None, gone)
    }

    /// The Pose of each piece at the second *then* of the show; *gone*: the share of the way back
    /// that is over.
    pub fn at(&self, then: f64, gone: f64, found: &mut Vec<Pose>) {
        let moved = self.ground_at(then);
        found.clear();
        found.extend(self.pieces.iter().map(|piece| {
            let pose = self.pose(piece, then, moved.as_ref());
            if gone > 0.0 {
                left(
                    &nearer(pose, self.scene.size, piece.block.high[1] - self.scene.ground),
                    self.home.share(piece.way, gone),
                )
            } else {
                pose
            }
        }));
        ride(&self.pieces, found);
    }

    /// Where somebody with their *feet* there is, None when they are not moved; *first*: where
    /// they stood when the model was cut.
    pub fn push(&self, then: f64, gone: f64, feet: Way, first: Way) -> Option<Pose> {
        // The one that comes to them first; from then on they lie.
        let own = std::iter::once(&self.sweep).chain(&self.throws);
        let comes = own.filter_map(|own| Some((own.comes_to(&self.scene, feet)?, own)));
        let sweep = comes.min_by(|a, b| a.0.total_cmp(&b.0)).map_or(&self.sweep, |own| own.1);
        let pose = sweep.push_one(&self.scene, then, feet, first);
        let pose = self.staggers.with(pose, self.scene.size, then, feet)?;
        let from = nearer(pose, self.scene.size, feet[1] - self.scene.ground);
        Some(if gone > 0.0 { left(&from, self.home.share(None, gone)) } else { pose })
    }

    fn ground_at(&self, then: f64) -> Option<Moved> {
        if !self.pieces.iter().any(|piece| piece.uncut) {
            return None;
        }
        self.ground.at(&self.scene, then, |way| self.ways[way].sunk(then))
    }

    fn pose(&self, piece: &Piece, then: f64, moved: Option<&Moved>) -> Pose {
        let middle = piece.block.middle();
        let Some(way) = piece.way.map(|number| &self.ways[number]) else {
            return match moved {
                Some(moved) if piece.uncut => {
                    Pose { faded: moved.faded, ..moved.carries(HOME, middle, 1.0) }
                }
                _ => HOME,
            };
        };
        let mut pose = way.at(then);
        if let Some(moved) = moved {
            let held = way.core().held(then);
            if held > 0.0 {
                pose = moved.carries(pose, middle, held);
            }
        }
        if pose.angle != 0.0 && pose.spin.is_none() {
            pose.spin = way.core().spin;
        }
        pose
    }
}

/// Whom something carries is where that is.
pub fn ride(pieces: &[Piece], found: &mut [Pose]) {
    for (number, piece) in pieces.iter().enumerate() {
        if let Some(&pose) = piece.rides.and_then(|carrier| found.get(carrier)) {
            found[number] = pose;
        }
    }
}

/// What comes down lies on what came down before it, not in the air.
fn settle(scene: &Scene, ways: &mut [Box<dyn Leaving>]) {
    let middle = scene.whole.middle();
    let mut heap = Heap::new([middle[0], middle[2]], HEAPS * scene.size, scene.ground);
    let mut order: Vec<usize> =
        (0..ways.len()).filter(|&number| ways[number].core().stays).collect();
    order.sort_by(|&a, &b| ways[a].core().ends.total_cmp(&ways[b].core().ends));
    for number in order {
        ways[number].settles(&mut heap);
    }
}
