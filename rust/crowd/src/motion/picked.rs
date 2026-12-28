//! What was clicked of a model that hangs in the air in pieces comes out of the others, stands
//! upright and turns its broad side to the camera: `lift` of app/exploded_motion.py, app/picked_up.py.
use std::f64::consts::{PI, TAU};

use super::{Motion, STILL, moved, scaled};
use crate::cutting::room::{Ends, around};
use crate::cutting::split::Split;
use crate::turning::{Lift, Point, Quaternion, long};

const THIN: f64 = 0.5; // of its longer side on the ground: less deep, and it has a front

impl Motion {
    /// Take what flies with *number* out towards the *eye* of the camera, or that way *toward* a
    /// camera without perspective; None: nothing. What was out before floats back.
    pub fn lift(
        &mut self,
        split: &Split,
        number: Option<usize>,
        toward: Point,
        eye: Option<Point>,
    ) {
        if number.is_none() && self.lifts.is_empty() {
            return;
        }
        let number = number.and_then(|own| self.afloat(split, own));
        let mut is_there = false;
        for own in &mut self.lifts {
            own.out = number.is_some_and(|number| own.numbers.contains(&(number as u32)));
            is_there |= own.out;
        }
        let Some(number) = number.filter(|_| !is_there) else { return };
        let Some((room, piece)) = self.home_of(split, number) else { return };
        let middle = middle_of(&room);
        let away = moved(self.offsets[piece], self.things[number].unwrap_or(STILL));
        let toward = eye.map_or(toward, |eye| way_to(eye, moved(middle, away)));
        let whole = around(&split.boxes).map_or(middle, |own| middle_of(&own));
        self.lifts.push(Lift {
            place: 0,
            numbers: self.flies_with(number).into_iter().map(|own| own as u32).collect(),
            toward,
            front: front(&room, whole, toward),
            share: 0.0,
            out: true,
        });
    }

    /// The lowest number of what is out.
    pub fn lifted(&self) -> Option<usize> {
        let out = self.lifts.iter().filter(|own| own.out).flat_map(|own| &own.numbers);
        out.min().map(|&own| own as usize)
    }

    /// The box of a piece or small thing while the model is together, and the piece it is on.
    fn home_of(&self, split: &Split, number: usize) -> Option<(Ends, usize)> {
        if let Some(&own) = split.boxes.get(number) {
            return Some((own, number));
        }
        let own = split.things.get(number.checked_sub(split.boxes.len())?)?;
        Some((own.room, own.piece))
    }
}

fn middle_of(own: &Ends) -> Point {
    std::array::from_fn(|axis| 0.5 * (own[axis] + own[axis + 3]))
}

/// The unit way from *point* to the *eye*.
fn way_to(eye: Point, point: Point) -> Point {
    let way = moved(eye, scaled(point, -1.0));
    let far = long(&way);
    scaled(way, 1.0 / if far > 0.0 { far } else { 1.0 })
}

/// The turn that brings the broad outer side of what is in *room*, of a building around *middle*,
/// *toward* the camera; what has none is only set upright.
fn front(room: &Ends, middle: Point, toward: Point) -> Quaternion {
    let [wide, deep] = [0, 2].map(|axis| room[axis + 3] - room[axis]);
    if wide.min(deep) > THIN * wide.max(deep) {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let thin = if wide < deep { 0 } else { 2 };
    let mut normal = [0.0; 3];
    normal[thin] = if middle_of(room)[thin] >= middle[thin] { 1.0 } else { -1.0 };
    let turn = toward[0].atan2(toward[2]) - f64::atan2(normal[0], normal[2]);
    let turn = (turn + PI).rem_euclid(TAU) - PI;
    [0.0, (0.5 * turn).sin(), 0.0, (0.5 * turn).cos()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wall_turns_its_outer_side_to_the_camera() {
        // Thin in x and left of the middle: it faces -x. The camera is at +z.
        let wall = [-5.0, 0.0, -3.0, -4.8, 4.0, 3.0];
        let [_, y, _, w] = front(&wall, [0.0; 3], [0.0, 0.0, 1.0]);
        assert!((2.0 * y.atan2(w) - 0.5 * PI).abs() < 1e-9);
        let block = [0.0, 0.0, 0.0, 2.0, 2.0, 2.0];
        assert_eq!(front(&block, [0.0; 3], [1.0, 0.0, 0.0]), [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(way_to([0.0, 0.0, 5.0], [0.0; 3]), [0.0, 0.0, 1.0]);
    }
}
