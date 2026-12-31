//! How a building that was taken apart is there again: app/way_home.py.
use crate::shape::{Block, Pose, STILL, Way, shorter};

pub const LASTS: f64 = 0.45; // of the way back: so long each piece is on its way,
const GROUND: f64 = 0.5; // and the ground with all that stands on it, which goes first
const ARC: f64 = 0.12; // of how far it goes over the ground: so high it is lifted over the others
const SEEN: f64 = 0.35; // of its way: until then all of what had faded is there
const FROM: f64 = 0.3; // sizes: what had vanished up in the sky comes back from no higher,
const UNDER: f64 = 0.03; // and in the ground with its top no deeper than that,
const AHEAD: f64 = 0.15; // and nobody sees how it sets off: so much of its time is over then

/// 0 to 1 without any jerk.
pub fn soft(share: f64) -> f64 {
    let share = share.clamp(0.0, 1.0);
    share.powi(3) * (share * (6.0 * share - 15.0) + 10.0)
}

/// When each way begins to go home, a share of the time that all of it takes.
pub struct WayHome {
    begins: Vec<f64>,
    /// Which of them nobody sees when it begins.
    unseen: Vec<bool>,
}

impl WayHome {
    /// *weights*: of each way; *pieces*: (the way, the box) of each piece that has one.
    pub fn new(
        weights: &[f64],
        unseen: Vec<bool>,
        pieces: impl Iterator<Item = (usize, Block)>,
    ) -> Self {
        let mut low = vec![f64::INFINITY; weights.len()];
        let mut large = vec![0.0_f64; weights.len()];
        let mut own = Vec::new();
        for (way, block) in pieces {
            if low[way] == f64::INFINITY {
                own.push(way);
            }
            low[way] = low[way].min(block.low[1]);
            large[way] = large[way].max(block.diagonal());
        }
        // (+ 0.0: a little under the ground is -0.0, which would be sorted before 0.0.)
        let floor = |way: usize| (low[way] * 100.0).round_ties_even() + 0.0;
        own.sort_by(|&a, &b| {
            floor(a).total_cmp(&floor(b)).then((-weights[a]).total_cmp(&-weights[b]))
        });
        // Each waits for as much as it is large itself: else the hundreds of small things at
        // the foot would take up the time, and the walls would all come at the end.
        let waited = &own[..own.len().saturating_sub(1)];
        let until: f64 = waited.iter().map(|&way| large[way]).sum();
        let until = if until == 0.0 { 1.0 } else { until };
        let (mut begins, mut before) = (vec![0.0; weights.len()], 0.0);
        for way in own {
            begins[way] = (1.0 - LASTS) * before / until;
            before += large[way];
        }
        Self { begins, unseen }
    }

    /// How far a piece with that way is home after the share *gone*; None: with the ground.
    pub fn share(&self, way: Option<usize>, gone: f64) -> f64 {
        let Some(way) = way else { return soft(gone / GROUND) };
        let share = (gone - self.begins[way]) / LASTS;
        soft(if self.unseen[way] && share > 0.0 { AHEAD + (1.0 - AHEAD) * share } else { share })
    }
}

/// The *pose* of something from which it comes back. Once it had faded nobody saw how far away it
/// went, so it need not come back from there: one would look at an empty place meanwhile. *top*:
/// how high it reaches over the ground where it belongs.
pub fn nearer(pose: Pose, size: f64, top: f64) -> Pose {
    let high = pose.way[1];
    let most = if high > 0.0 { FROM * size } else { top.max(0.0) + UNDER * size };
    if pose.faded < 1.0 || high.abs() <= most {
        return pose;
    }
    Pose { way: pose.way.map(|own| own * most / high.abs()), ..pose }
}

/// What is left of the *pose* in which something lay after that *share* of its way.
pub fn left(pose: &Pose, share: f64) -> Pose {
    if share >= 1.0 {
        let faded = pose.faded * (1.0 - soft(share / SEEN));
        return Pose { way: STILL, angle: 0.0, faded, spin: None };
    }
    let (left, [x, y, z]) = (1.0 - share, pose.way);
    let way: Way = if pose.way == STILL {
        STILL
    } else {
        let lifted = ARC * x.hypot(z) * (std::f64::consts::PI * share).sin();
        [x * left, y * left + lifted, z * left]
    };
    let faded = pose.faded * (1.0 - soft(share / SEEN));
    Pose { way, angle: shorter(pose.angle) * left, faded, spin: pose.spin }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::HOME;

    #[test]
    fn all_are_home_at_the_end_and_none_before_it_begins() {
        let block = |low: f64| Block { low: [0.0, low, 0.0], high: [1.0, low + 1.0, 1.0] };
        let pieces = [(0, block(3.0)), (1, block(0.0)), (1, block(0.5))];
        let home = WayHome::new(&[0.5, 0.2], vec![false; 2], pieces.into_iter());
        for way in [None, Some(0), Some(1)] {
            assert_eq!(home.share(way, 0.0), 0.0);
            assert!((home.share(way, 1.0) - 1.0).abs() < 1e-12);
        }
        assert!(home.share(Some(1), 0.5) > home.share(Some(0), 0.5)); // the lowest first
        // What nobody sees sets off at once, and is not seen more than a little by that.
        let unseen = WayHome::new(&[0.5, 0.2], vec![true; 2], pieces.into_iter());
        let first = unseen.share(Some(1), 1e-9);
        assert!(first > 0.02 && soft(first / SEEN) < 0.01, "{first}");
        assert!((unseen.share(Some(1), 1.0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn what_comes_home_is_lifted_over_the_others_and_ends_there() {
        let pose = Pose { way: [4.0, -1.0, 3.0], angle: 6.0, faded: 0.0, spin: None };
        assert_eq!(left(&pose, 1.0).way, STILL);
        assert!(left(&pose, 0.5).way[1] > 0.0);
        assert!(left(&pose, 0.0).angle.abs() < 1.0); // the shorter way round
    }

    #[test]
    fn only_what_had_vanished_comes_back_from_nearer() {
        let pose = |high: f64, faded: f64| Pose { way: [4.0, high, 0.0], faded, ..HOME };
        assert_eq!(nearer(pose(20.0, 1.0), 10.0, 2.0).way, [0.6, 3.0, 0.0]);
        for own in [pose(20.0, 0.9), pose(2.0, 1.0), pose(-20.0, 0.9), pose(-2.0, 1.0)] {
            assert_eq!(nearer(own, 10.0, 2.0), own);
        }
        // Its top is just under the ground.
        let deep = nearer(pose(-20.0, 1.0), 10.0, 2.0).way[1];
        assert!((deep + 2.3).abs() < 1e-9, "{deep}");
    }
}
