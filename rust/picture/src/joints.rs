//! Single joints of a posed skeleton: the twin of app/joint_pose.py and of the parts of rdm_skin
//! and rdm_animation it asks (sample_track, _mix, trs_matrix), which say where the rules come from.
use crate::clips::Layer;
use crate::matrix::{IDENTITY, Matrix, product};
use crate::motion::matrix_of;

/// A key: rotation (x, y, z, w), translation, second. Neighbours lie on one side already
/// (pose_tables._keys_of).
pub type Key = [f32; 8];

#[derive(Default)]
pub struct Skeleton {
    pub parents: Vec<Option<usize>>,
    pub roots: Vec<usize>, // which of the figure's roots each joint hangs on
    pub rest: Vec<Matrix>,
    pub inverse_bind: Vec<Matrix>,
}

#[derive(Default)]
pub struct Tracks {
    pub keys: Vec<Key>,
    pub rows: Vec<[i32; 4]>, // per clip and joint: first key, how many
}

type Turn = [f64; 4];
type Place = [f64; 3];

impl Tracks {
    /// rdm_animation.sample_track of the track in *row*; None without one.
    fn at(&self, row: usize, seconds: f64) -> Option<(Turn, Place)> {
        let &[first, count, ..] = self.rows.get(row)?;
        if count <= 0 {
            return None;
        }
        let keys = self.keys.get(first as usize..(first + count) as usize)?;
        let last = keys.len() - 1;
        let time = |at: usize| keys[at][7] as f64;
        let (from, to) = if last == 0 {
            (0, 0)
        } else if seconds <= time(0) {
            (0, 1)
        } else if seconds >= time(last) {
            (last - 1, last)
        } else {
            let from = keys.partition_point(|key| key[7] as f64 <= seconds) - 1;
            (from, from + 1)
        };
        let span = time(to) - time(from);
        let share = if span <= 0.0 { 0.0 } else { ((seconds - time(from)) / span).clamp(0.0, 1.0) };
        let mixed = |axis: usize, sign: f64| {
            let (a, b) = (sign * keys[from][axis] as f64, sign * keys[to][axis] as f64);
            a + (b - a) * share
        };
        let turn = [mixed(0, 1.0), mixed(1, 1.0), mixed(2, 1.0), mixed(3, -1.0)];
        let place = [mixed(4, 1.0), mixed(5, 1.0), mixed(6, 1.0)];
        let length = turn.iter().map(|value| value * value).sum::<f64>().sqrt();
        if length <= 0.0 {
            return Some(([0.0, 0.0, 0.0, 1.0], place));
        }
        Some((turn.map(|value| value / length), place))
    }

    /// The own transform of *joint* while *layers* play (their clips by first row): the first one
    /// decides whether it has one at all.
    fn local(&self, joint: usize, layers: &[Layer]) -> Option<Matrix> {
        let (&(row, seconds, own), others) = layers.split_first()?;
        let (turn, place) = self.at(row as usize + joint, seconds)?;
        if others.is_empty() {
            return Some(standing(turn, place));
        }
        let (mut total, mut moved, mut turned) =
            (own, place.map(|value| value * own), turn.map(|value| value * own));
        for &(row, seconds, share) in others {
            let Some((then, to)) = self.at(row as usize + joint, seconds) else { continue };
            let side = turn.iter().zip(then).map(|(a, b)| a * b).sum::<f64>();
            let sign = if side < 0.0 { -1.0 } else { 1.0 };
            moved.iter_mut().zip(to).for_each(|(a, b)| *a += b * share);
            turned.iter_mut().zip(then).for_each(|(a, b)| *a += b * sign * share);
            total += share;
        }
        if total <= 0.0 {
            return Some(standing(turn, place));
        }
        let length = turned.iter().map(|value| value * value).sum::<f64>().sqrt();
        let length = if length == 0.0 { 1.0 } else { length };
        Some(standing(turned.map(|value| value / length), moved.map(|value| value / total)))
    }
}

/// rdm_skin.trs_matrix without a scale.
fn standing(turn: Turn, place: Place) -> Matrix {
    let mut made = matrix_of(turn);
    made[12..15].copy_from_slice(&place);
    made
}

impl Skeleton {
    /// The skinning matrix of *joint* without the figure's own place. *live*: how joints combine
    /// that a clip does not name (SkinRig.sample).
    pub fn joint(
        &self,
        joint: usize,
        tracks: &Tracks,
        layers: &[Layer],
        live: bool,
    ) -> Option<Matrix> {
        let inverse = self.inverse_bind.get(joint)?;
        let world = if layers.is_empty() {
            Some(self.live(joint, |at| self.rest[at])?)
        } else if live {
            Some(self.live(joint, |at| tracks.local(at, layers).unwrap_or(IDENTITY))?)
        } else {
            self.baked(joint, tracks, layers)
        };
        Some(world.map_or(IDENTITY, |matrix| product(&matrix, inverse)))
    }

    fn live(&self, joint: usize, local: impl Fn(usize) -> Matrix) -> Option<Matrix> {
        let mut above = vec![joint];
        while let Some(parent) = self.parents[*above.last()?] {
            above.push(parent);
            if above.len() > self.parents.len() {
                return None;
            }
        }
        let root = local(above.pop()?);
        Some(above.into_iter().rev().fold(root, |world, at| product(&world, &local(at))))
    }

    /// Joints are composed in the order of their numbers, with what their parent holds by then.
    fn baked(&self, joint: usize, tracks: &Tracks, layers: &[Layer]) -> Option<Matrix> {
        let own = tracks.local(joint, layers)?;
        let carrier = match self.parents[joint] {
            Some(parent) if parent < joint => self.baked(parent, tracks, layers),
            Some(parent) => tracks.local(parent, layers),
            None => None,
        };
        Some(carrier.map_or(own, |matrix| product(&matrix, &own)))
    }
}
