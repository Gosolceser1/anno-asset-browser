//! The camera of an open model: it goes further away and aside so that all pieces are in the
//! picture (`_frame_camera` of app/exploded_tool.py). The model stays where the user moved it.
use anno_crowd::boxes::Ends;

use crate::camera::{ACROSS, Camera, DISTANCE, MIN_NEAR, NEAR_SHARE};

type Point = [f64; 3];

const FILLS: f64 = 0.88; // of the picture's height: the open model
const FILLS_ACROSS: f64 = 0.94; // of its width
const NEAREST_SHARE: f64 = 0.1; // of the camera's distance: what is nearer counts as this near
const SAME_SHARE: f64 = 1e-9; // of the camera's distance: that near to an edge is at it
const MOST_STEPS: usize = 20; // to the middle of the picture: a few do

/// How far a corner is to the right, up and nearer to the camera, from a middle.
type Seen = [f64; 3];

/// The framing only. Orbit and other camera input remain the user's.
#[derive(Clone, Copy, Debug, PartialEq)]
struct View {
    center: Point,
    radius: f64,
    zoom: f64,
    pan: [f64; 2],
}

impl View {
    fn of(camera: &Camera) -> Self {
        Self { center: camera.center, radius: camera.radius, zoom: camera.zoom, pan: camera.pan }
    }

    fn set(self, camera: &mut Camera) {
        camera.center = self.center;
        camera.radius = self.radius;
        camera.zoom = self.zoom;
        camera.pan = self.pan;
    }

    fn toward(self, to: Self, share: f64) -> Self {
        if share >= 1.0 {
            return to;
        }
        let mix = |a: f64, b: f64| a + (b - a) * share;
        let zoom = mix(self.zoom, to.zoom);
        Self {
            center: std::array::from_fn(|i| mix(self.center[i], to.center[i])),
            radius: zoom * mix(self.radius / self.zoom, to.radius / to.zoom),
            zoom,
            pan: std::array::from_fn(|i| mix(self.pan[i], to.pan[i])),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Focus {
    before: View,
    from: View,
    fitted: Option<View>,
}

/// What the open model did to the camera, and how that saw the closed one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpenedFrame {
    /// How far it stood from the closed model that it framed.
    away: f64,
    shift: Point,
    grown: f64,
    /// Pixels to the right, for what stands beside the model.
    aside: f64,
    focus: Option<Focus>,
}

impl OpenedFrame {
    /// The *camera* was set to the closed model.
    pub fn new(camera: &Camera) -> Self {
        Self {
            away: camera.radius * DISTANCE / camera.zoom,
            shift: [0.0; 3],
            grown: 1.0,
            aside: 0.0,
            focus: None,
        }
    }

    /// Start from the current picture even if a previous transition was interrupted.
    pub fn retarget(&mut self, camera: &Camera) {
        let from = View::of(camera);
        let before = self.focus.map_or(from, |own| own.before);
        self.focus = Some(Focus { before, from, fitted: None });
    }

    pub fn back(&mut self, camera: &mut Camera, share: f64) -> bool {
        let Some(focus) = self.focus else { return false };
        focus.from.toward(focus.before, share).set(camera);
        if share >= 1.0 {
            self.focus = None;
        }
        true
    }

    /// Fit the selected corners where the renderer puts them this frame. The camera for
    /// the entire layout is left untouched until the user leaves the selection.
    pub fn isolate(&mut self, camera: &mut Camera, boxes: &[Ends], share: f64, taken: [f64; 2]) {
        let Some(room) = anno_crowd::cutting::room::around(boxes) else { return };
        if self.focus.is_none() {
            self.retarget(camera);
        }
        let Some(focus) = &mut self.focus else { return };
        let look = Looks::of(camera, taken);
        let pan = [0.5 * (taken[0] - taken[1]), 0.0];
        let center = anno_crowd::cutting::room::middle(&room);
        let mut goal = View { center, radius: 0.0, pan, zoom: 1.0 };
        goal.radius = look.fitting_radius(camera, boxes, center);
        if let Some(last) = focus.fitted {
            // When a moving child or the labels move, preserve zoom and pan applied
            // since arrival instead of reapplying the automatic view.
            for i in 0..3 {
                camera.center[i] += goal.center[i] - last.center[i];
            }
            camera.pan[0] += goal.pan[0] - last.pan[0];
            camera.radius *= goal.radius / last.radius;
        } else {
            let mut from = focus.from;
            // Express the previous pan as a shift of the point we orbit. This gives the
            // same projection at the start and prevents an old pan magnifying on approach.
            let height = camera.size[1].max(1.0);
            let unit = from.radius / from.zoom;
            let pixel = if camera.is_parallel {
                (from.radius * ACROSS + 1e-9) / (height.min(camera.size[0]).max(1.0) * from.zoom)
            } else {
                2.0 * DISTANCE * unit * (0.5 * camera.field).tan() / height
            };
            let offset =
                look.in_model([(pan[0] - from.pan[0]) * pixel * look.square, from.pan[1] * pixel]);
            from.center = std::array::from_fn(|i| from.center[i] + offset[i]);
            from.pan = pan;
            let mut view = from.toward(goal, share);
            if share < 1.0 {
                let required = look.fitting_radius(camera, boxes, view.center);
                view.radius = view.radius.max(required * view.zoom);
            }
            view.set(camera);
        }
        if share >= 1.0 {
            focus.fitted = Some(goal);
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
    /// At unit zoom. Perspective also needs clearance for the near plane, particularly
    /// when the detail itself is smaller than its minimum distance.
    fn fitting_radius(&self, camera: &Camera, boxes: &[Ends], center: Point) -> f64 {
        let corners = self.seen(boxes, center);
        if camera.is_parallel {
            let [w, h] = camera.size.map(|v| v.max(1.0));
            let extent = corners.iter().map(|p| p[0].abs().max(p[1].abs())).fold(0.0, f64::max);
            return (2.0 * extent * w.min(h) / (h * FILLS * ACROSS)).max(f64::EPSILON);
        }
        let depth = corners.iter().map(|p| p[2]).fold(0.0, f64::max);
        let near = (depth + MIN_NEAR / FILLS).max(depth / (1.0 - NEAR_SHARE / FILLS));
        distance_for(&corners, FILLS * (0.5 * camera.field).tan()).max(near) / DISTANCE
    }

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
    fn focus_handles_zoom_pan_reselection_and_side_panels() {
        for parallel in [false, true] {
            for size in [[420., 900.], [3840., 2400.]] {
                let mut cam = Camera::new([8., 2., -4.], 6.);
                cam.is_parallel = parallel;
                cam.size = size;
                cam.pan = [100., -72.];
                cam.zoom = 5.;
                let before = View::of(&cam);
                let mut frame = OpenedFrame::new(&cam);
                let [w, h] = size;
                let taken = [0.2 * w, 0.05 * w];
                for scale in [4., 0.0001, 500.] {
                    frame.retarget(&cam);
                    let until = if scale == 4. { 5 } else { 10 };
                    for step in 0..=until {
                        let share = f64::from(step) / 10.;
                        let room = [-scale, -scale, share, scale, scale, share + scale];
                        frame.isolate(&mut cam, &[room], share, taken);
                        let (projection, view) = cam.matrices();
                        let both = times(&projection, &view);
                        for corner in 0..8 {
                            let row = |i: usize| {
                                both[12 + i]
                                    + (0..3)
                                        .map(|j| {
                                            both[4 * j + i] * room[j + 3 * ((corner >> j) & 1)]
                                        })
                                        .sum::<f64>()
                            };
                            assert!(row(3) > row(2).abs());
                            let x = (1. + row(0) / row(3)) * w / 2.;
                            let y = (1. - row(1) / row(3)) * h / 2.;
                            assert!(
                                (taken[0]..=w - taken[1]).contains(&x) && (0.0..=h).contains(&y),
                                "{x} {y} {size:?} {parallel} {scale}"
                            );
                        }
                    }
                }
                frame.retarget(&cam);
                assert!(frame.back(&mut cam, 1.));
                assert_eq!(before, View::of(&cam));
            }
        }
    }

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
