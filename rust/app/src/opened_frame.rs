//! The camera of an open model: it goes further away and aside so that all pieces are in the
//! picture (`_frame_camera` of app/exploded_tool.py). The model stays where the user moved it.
use anno_crowd::boxes::Ends;

use crate::camera::{Camera, DISTANCE};

type Point = [f64; 3];

const FILLS: f64 = 0.88; // of the picture's height: the open model
const FILLS_ACROSS: f64 = 0.94; // of its width
const NEAREST_SHARE: f64 = 0.1; // of the camera's distance: what is nearer counts as this near
const SAME_SHARE: f64 = 1e-9; // of the camera's distance: that near to an edge is at it
const MOST_STEPS: usize = 20; // to the middle of the picture: a few do

/// How far a corner is to the right, up and nearer to the camera, from a middle.
type Seen = [f64; 3];

/// What the open model did to the camera, and how that saw the closed one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpenedFrame {
    /// How far it stood from the closed model that it framed.
    away: f64,
    shift: Point,
    grown: f64,
    /// Pixels to the right, for what stands beside the model.
    aside: f64,
}

impl OpenedFrame {
    /// The *camera* was set to the closed model.
    pub fn new(camera: &Camera) -> Self {
        Self {
            away: camera.radius * DISTANCE / camera.zoom,
            shift: [0.0; 3],
            grown: 1.0,
            aside: 0.0,
        }
    }

    /// Let the *camera* see the boxes that are *open* by that *part* of the way; those of the
    /// *closed* model are around *home*. *close*: how far it has come near to what is alone.
    /// *taken*: the pixels on the left and right that the model leaves free.
    pub fn frames(
        &mut self,
        camera: &mut Camera,
        (closed, home): (&[Ends], &Ends),
        open: &[Ends],
        (part, close): (f64, f64),
        taken: [f64; 2],
    ) {
        let Some(now) = anno_crowd::cutting::room::around(open) else { return };
        let stands: Point = std::array::from_fn(|axis| camera.center[axis] - self.shift[axis]);
        let mut shift: Point = std::array::from_fn(|axis| {
            // The closed model need not stand around the camera's centre: nobody sees that until
            // the camera is close to one thing.
            let middle = 0.5 * (home[axis] + home[axis + 3]);
            0.5 * (now[axis] - home[axis] + now[axis + 3] - home[axis + 3])
                + close * (middle - stands[axis])
        });
        let looks = Looks::of(camera, taken);
        let size = picture_size(&looks.seen(closed, stands), self.away);
        let mut grown = 1.0;
        if size != 0.0 && part != 0.0 {
            let middle = std::array::from_fn(|axis| stands[axis] + shift[axis]);
            let size = size + (FILLS * (0.5 * camera.field).tan() - size) * part.min(1.0);
            let mut open = looks.seen(open, middle);
            let aside = picture_middle(&open, size).map(|value| part.min(1.0) * value);
            for own in &mut open {
                (own[0], own[1]) = (own[0] - aside[0], own[1] - aside[1]);
            }
            grown = distance_for(&open, size) / self.away;
            let more = looks.in_model(aside);
            shift = std::array::from_fn(|axis| shift[axis] + more[axis]);
        }
        camera.center = std::array::from_fn(|axis| stands[axis] + shift[axis]);
        camera.radius *= grown / self.grown;
        let aside = 0.5 * (taken[0] - taken[1]);
        camera.pan[0] += aside - self.aside;
        (self.shift, self.grown, self.aside) = (shift, grown, aside);
    }
}

/// Which way the camera looks, and what makes the picture as wide as it is high.
struct Looks {
    spin: (f64, f64),
    tilt: (f64, f64),
    square: f64,
    /// How far the camera steps aside, as a share of its distance: what is nearer goes further
    /// across the picture by that.
    aside: f64,
}

impl Looks {
    fn of(camera: &Camera, [left, right]: [f64; 2]) -> Self {
        let [wide, high] = camera.size.map(|own| own.max(1.0));
        let square = high / (wide - left - right).max(1.0) * FILLS / FILLS_ACROSS;
        let aside = if camera.is_parallel {
            0.0
        } else {
            (left - right) * (0.5 * camera.field).tan() / high
        };
        Self {
            spin: camera.yaw.sin_cos(),
            tilt: camera.pitch.sin_cos(),
            square,
            aside: aside * square,
        }
    }

    /// The corners of *boxes* from *around*, *across* as if the picture were a square.
    fn seen(&self, boxes: &[Ends], around: Point) -> Vec<Seen> {
        let ((spin, turn), (tilt, lean)) = (self.spin, self.tilt);
        let mut found = Vec::with_capacity(8 * boxes.len());
        for own in boxes {
            let end = |axis: usize, at: usize| own[axis + 3 * at] - around[axis];
            for corner in 0..8 {
                let (x, z) = (end(0, corner >> 2), end(2, corner >> 1 & 1));
                let y = end(1, corner & 1);
                let depth = x * spin + z * turn;
                let across = (x * turn - z * spin) * self.square;
                let nearer = y * tilt + depth * lean;
                found.push([across + self.aside * nearer, y * lean - depth * tilt, nearer]);
            }
        }
        found
    }

    /// The way in the model that is seen as so far across and up.
    fn in_model(&self, [across, up]: [f64; 2]) -> Point {
        let ((spin, turn), (tilt, lean)) = (self.spin, self.tilt);
        let across = across / self.square;
        [across * turn - up * tilt * spin, up * lean, -across * spin - up * tilt * turn]
    }
}

/// The larger share of the picture's two sides that the corners take from *away*; what stands
/// beside the camera counts as very near.
fn picture_size(seen: &[Seen], away: f64) -> f64 {
    let share = |[across, up, nearer]: &Seen| {
        across.abs().max(up.abs()) / (NEAREST_SHARE * away).max(away - nearer)
    };
    seen.iter().map(share).fold(0.0, f64::max)
}

/// From how far away the corners take the share *size*.
fn distance_for(seen: &[Seen], size: f64) -> f64 {
    let far = |[across, up, nearer]: &Seen| across.abs().max(up.abs()) / size + nearer;
    seen.iter().map(far).fold(f64::NEG_INFINITY, f64::max)
}

/// What is in the middle of the picture when the corners take the share *size* of it and are as
/// far from its left as from its right, from above as from below.
fn picture_middle(seen: &[Seen], size: f64) -> [f64; 2] {
    let wide = [0, 1].map(|side| {
        let (high, low) = at_the_edges(seen, side, size);
        high.0 - low.0
    });
    let away = wide[0].max(wide[1]) / (2.0 * size);
    [0, 1].map(|side| middle_from(seen, away, side, size))
}

/// What reaches furthest to the two edges on that *side*, and how much more for each more of the
/// *share*: the larger that is, the more so what is near.
fn at_the_edges(seen: &[Seen], side: usize, share: f64) -> ((f64, f64), (f64, f64)) {
    let mut high = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut low = (f64::INFINITY, f64::INFINITY);
    for own in seen {
        let (at, nearer) = (own[side], own[2]);
        let (up, down) = ((at + share * nearer, nearer), (at - share * nearer, -nearer));
        if up > high {
            high = up;
        }
        if down < low {
            low = down;
        }
    }
    (high, low)
}

/// The middle of that *side* from *away*, where it takes the *share* at most. What is near looks
/// larger, so its own share is looked for, along straight lines.
fn middle_from(seen: &[Seen], away: f64, side: usize, mut share: f64) -> f64 {
    let mut ends = (0.0, 0.0);
    for _ in 0..MOST_STEPS {
        let ((high, rise), (low, fall)) = at_the_edges(seen, side, share);
        ends = (high, low);
        let over = high - low - 2.0 * share * away;
        if over.abs() <= SAME_SHARE * away {
            break;
        }
        share -= over / (rise - fall - 2.0 * away);
    }
    0.5 * (ends.0 + ends.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::times;
    use crate::{Event, picture};
    use anno_effects::shape::Block;

    #[test]
    fn the_open_model_fills_the_picture_and_the_closed_one_stands_as_before() {
        let closed: [Ends; 2] =
            [[-4.0, 0.0, -4.0, 4.0, 3.0, 4.0], [-4.0, 3.0, -4.0, 4.0, 9.0, 4.0]];
        let home = [-4.0, 0.0, -4.0, 4.0, 9.0, 4.0];
        let block = Block { low: [-4.0, 0.0, -4.0], high: [4.0, 9.0, 4.0] };
        let mut camera = picture::first_look(&block, crate::camera::USUAL, None);
        camera.takes(Event::Size { wide: 1600, high: 900 });
        let before = (camera.center, camera.radius);
        let mut own = OpenedFrame::new(&camera);
        let open: [Ends; 2] = [closed[0], [-4.0, 23.0, -4.0, 4.0, 29.0, 4.0]];
        own.frames(&mut camera, (&closed, &home), &open, (1.0, 0.0), [0.0; 2]);
        let (projection, view) = camera.matrices();
        let both = times(&projection, &view);
        let mut most = [0.0_f64; 2];
        for room in open {
            for corner in 0..8 {
                let at = [
                    room[3 * (corner & 1)],
                    room[1 + 3 * (corner >> 1 & 1)],
                    room[2 + 3 * (corner >> 2)],
                ];
                let row = |own: usize| {
                    both[own] * at[0]
                        + both[4 + own] * at[1]
                        + both[8 + own] * at[2]
                        + both[12 + own]
                };
                most = [0, 1].map(|side| most[side].max((row(side) / row(3)).abs()));
            }
        }
        assert!((most[1] - FILLS).abs() < 1e-6 && most[0] < FILLS_ACROSS, "{most:?}");
        own.frames(&mut camera, (&closed, &home), &closed, (0.0, 0.0), [0.0; 2]);
        assert!((camera.radius - before.1).abs() < 1e-9);
        assert!((0..3).all(|axis| (camera.center[axis] - before.0[axis]).abs() < 1e-9));
    }
}
