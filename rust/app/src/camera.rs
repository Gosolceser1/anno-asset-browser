//! The camera that goes round a model: as in app/mesh_viewer.py and gl_viewer.perspective_camera.
use std::f64::consts::PI;

use anno_effects::film_camera::Eye;
use anno_render::matrix;

use crate::{Button, Event};

/// Of a key: Ctrl is held too.
pub const OPPOSITE: u32 = 0x100;

pub type Matrix = [f64; 16];

/// Radians from straight before a side to where one sees the next one too.
pub const BESIDE: f64 = 0.65;
/// The yaw and the pitch of the camera when nothing else is known.
pub const USUAL: f64 = BESIDE + PI;
pub const PITCH: f64 = 0.38;

/// How much one sees from the top to the bottom of the picture, where no file of the game says it.
pub const FIELD: f64 = PI / 4.0;
const TURNS: f64 = 0.012; // radians for each pixel that the mouse goes
const STEEPEST: f64 = PI / 2.0; // from right above, or below
const NEAREST: f64 = 150.0; // the zoom at most,
const FURTHEST: f64 = 0.01; // and at least
const CLOSER: f64 = 1.12; // times as large for each notch of the wheel,
const AWAY: f64 = 0.89; // and the other way
pub const DISTANCE: f64 = 3.1; // radii of the model from it at a zoom of 1,
const CLOSEST: f64 = 0.02; // and at least
pub(crate) const ACROSS: f64 = 2.6; // radii of the model across a picture without perspective
pub(crate) const NEAR_SHARE: f64 = 0.02;
pub(crate) const MIN_NEAR: f64 = 0.01;
const SLOP: i32 = 4; // pixels that a click may move before it is a drag
const STEP: f64 = PI / 12.0; // of the keys of the number pad
const NARROWS: f64 = 0.4; // seconds in which most of the way back to the angle of a view is made
const NARROWED: f64 = 0.001; // radians that nobody sees
const BEYOND: f64 = 500.0; // particles go further than the model

/// How a file of the game has something seen, in the places of the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeenAs {
    pub from: [f64; 3],
    /// Only the way there counts: it need not lie in the model.
    pub at: [f64; 3],
    /// Radians from the top to the bottom of the picture.
    pub field: f64,
}

pub struct Camera {
    pub yaw: f64,
    pub pitch: f64,
    pub zoom: f64,
    pub pan: [f64; 2],
    pub center: [f64; 3],
    pub radius: f64,
    /// Radians from the top to the bottom of the picture.
    pub field: f64,
    /// That of this view, to which it comes back after a film.
    pub own_field: f64,
    /// The size of the picture.
    pub size: [f64; 2],
    /// Without perspective: what is further away is as large.
    pub is_parallel: bool,
    /// How far a shake turns it where it stands, up and then to the left, in radians. Without
    /// perspective it stands nowhere: it is not turned then.
    pub turned: [f64; 2],
    drag: Option<(Button, i32, i32)>,
    /// Whether the mouse has moved since that was pressed.
    dragging: bool,
    /// A button that was pressed and let go at one place, until somebody takes it.
    pub clicked: Option<(Button, i32, i32)>,
    /// The model was just pulled out of the picture, until somebody takes it.
    pub lost: bool,
    /// How often the user has pressed something.
    touched: u64,
    /// Whether the user has moved it since the model was framed.
    moved: bool,
}

impl Camera {
    /// Before a model with that middle and so large.
    pub fn new(center: [f64; 3], radius: f64) -> Self {
        Self {
            yaw: USUAL,
            pitch: PITCH,
            zoom: 1.15,
            pan: [0.0; 2],
            center,
            radius,
            field: FIELD,
            own_field: FIELD,
            size: [1.0; 2],
            is_parallel: false,
            turned: [0.0; 2],
            drag: None,
            dragging: false,
            clicked: None,
            lost: false,
            touched: 0,
            moved: false,
        }
    }

    fn distance(&self, zoom: f64) -> f64 {
        self.radius * (DISTANCE / zoom).max(CLOSEST)
    }

    /// Look as the game does, and from then on go round the point on that line which is the nearest
    /// to where the model has its middle. *is_mirrored*: the model is seen from the other side than
    /// in the game. false: that looks away from the model or nowhere, and nothing is changed.
    pub fn looks(&mut self, seen: &SeenAs, is_mirrored: bool) -> bool {
        let side = |[x, y, z]: [f64; 3]| [if is_mirrored { -x } else { x }, y, z];
        let (from, at) = (side(seen.from), side(seen.at));
        let back: [f64; 3] = std::array::from_fn(|axis| from[axis] - at[axis]);
        let long = back.iter().map(|own| own * own).sum::<f64>().sqrt();
        let back = back.map(|own| own / long);
        let away: f64 = (0..3).map(|axis| (from[axis] - self.center[axis]) * back[axis]).sum();
        let is_field = seen.field > 0.0 && seen.field < PI;
        if !(long > 0.0 && long.is_finite() && away > 0.0 && away.is_finite() && is_field) {
            return false;
        }
        self.center = std::array::from_fn(|axis| from[axis] - back[axis] * away);
        self.yaw = back[0].atan2(back[2]);
        self.pitch = back[1].clamp(-1.0, 1.0).asin();
        self.zoom = DISTANCE * self.radius / away;
        (self.pan, self.field, self.own_field) = ([0.0; 2], seen.field, seen.field);
        true
    }

    /// See as much at once as the film camera reckons with. What it goes round stays as large.
    pub fn widens(&mut self) {
        self.sees(FIELD);
    }

    /// After a film, in so many *seconds* more: back to the angle of this view. What it goes round
    /// stays as large. Whether it still changes.
    pub fn narrows(&mut self, seconds: f64) -> bool {
        let left = self.own_field - self.field;
        if left == 0.0 {
            return false;
        }
        let is_there = left.abs() < NARROWED;
        let share = if is_there { 1.0 } else { 1.0 - (-seconds.max(0.0) / NARROWS).exp() };
        self.sees(if is_there { self.own_field } else { self.field + left * share });
        true
    }

    fn sees(&mut self, field: f64) {
        self.zoom *= (0.5 * field).tan() / (0.5 * self.field).tan();
        self.field = field;
    }

    /// What the film camera has to know of it.
    pub fn eye(&self) -> Eye {
        let [wide, high] = self.size;
        Eye {
            yaw: self.yaw,
            pitch: self.pitch,
            zoom: self.zoom,
            pan: self.pan,
            center: self.center,
            wide,
            high,
            away: self.distance(self.zoom),
            held: self.drag.is_some() && self.dragging,
            framed: !self.moved,
            touched: self.touched,
        }
    }

    /// Be where the film camera wants it.
    pub fn follows(&mut self, eye: &Eye) {
        (self.yaw, self.pitch, self.zoom) = (eye.yaw, eye.pitch, eye.zoom);
        (self.pan, self.center) = (eye.pan, eye.center);
    }

    /// Do what the user wants; whether the picture is another one then.
    pub fn takes(&mut self, event: Event) -> bool {
        if matches!(event, Event::Press { .. } | Event::Key(_) | Event::Wheel { .. }) {
            self.touched += 1;
        }
        match event {
            Event::Size { wide, high } => {
                self.size = [f64::from(wide), f64::from(high)];
                true
            }
            Event::Press { button, x, y } => {
                (self.drag, self.dragging) = (Some((button, x, y)), false);
                false
            }
            Event::Release(button, _) => {
                self.lost = self.dragging && button != Button::Left && self.is_out_of_view();
                self.clicked = self.drag.take().filter(|_| !self.dragging);
                false
            }
            Event::Move { x, y } => self.drags(x, y),
            Event::Wheel { notches, x, y } => {
                let factor = if notches > 0.0 { CLOSER } else { AWAY };
                self.zooms(factor.powf(notches.abs()), [f64::from(x), f64::from(y)]);
                true
            }
            Event::Key(key) => self.turns(key),
            Event::Leaves | Event::Close => false,
        }
    }

    /// Whether that key moves it: the list of the window leaves these to the picture.
    pub fn knows(key: u32) -> bool {
        matches!(key, 0x31..=0x38 | 0x61..=0x68 | 0x6B | 0x6D | 0xBB | 0xBD)
    }

    fn drags(&mut self, x: i32, y: i32) -> bool {
        let Some((button, from_x, from_y)) = self.drag else { return false };
        if !self.dragging && (x - from_x).abs() < SLOP && (y - from_y).abs() < SLOP {
            return false; // a hand that clicks is never quite still
        }
        let (right, down) = (f64::from(x - from_x), f64::from(y - from_y));
        (self.moved, self.dragging) = (true, true);
        if button == Button::Left {
            self.yaw -= right * TURNS;
            self.pitch = (self.pitch + down * TURNS).clamp(-STEEPEST, STEEPEST);
        } else {
            self.pan = [self.pan[0] + right, self.pan[1] + down];
        }
        self.drag = Some((button, x, y));
        true
    }

    /// The model was moved past the edge of the picture.
    fn is_out_of_view(&self) -> bool {
        let seen = self.size[1] / (0.5 * self.field).tan() * self.radius / self.distance(self.zoom);
        self.pan.iter().zip(self.size).any(|(own, size)| own.abs() > 0.5 * (size + seen))
    }

    /// It is no longer where the model was framed.
    pub fn moves(&mut self) {
        self.moved = true;
    }

    /// Whether it still stands where the model was framed.
    pub fn is_framed(&self) -> bool {
        !self.moved
    }

    /// The keys of the number pad, as in Blender (_numpad_key in app/mesh_viewer.py), and closer
    /// or away.
    fn turns(&mut self, key: u32) -> bool {
        let middle = self.size.map(|own| 0.5 * own);
        let is_opposite = key & OPPOSITE != 0;
        let key = key & !OPPOSITE;
        // The numbers above the letters do the same.
        let key = if (0x31..=0x38).contains(&key) { key + 0x30 } else { key };
        match key {
            0x61 => (self.yaw, self.pitch) = (if is_opposite { 0.0 } else { PI }, 0.0),
            0x63 => (self.yaw, self.pitch) = (if is_opposite { 0.5 } else { 1.5 } * PI, 0.0),
            0x67 => {
                (self.yaw, self.pitch) = (PI, if is_opposite { -STEEPEST } else { STEEPEST });
            }
            0x64 => self.yaw += STEP,
            0x66 => self.yaw -= STEP,
            0x62 => self.pitch = (self.pitch + STEP).min(STEEPEST),
            0x68 => self.pitch = (self.pitch - STEP).max(-STEEPEST),
            0x6B | 0xBB => self.zooms(CLOSER, middle),
            0x6D | 0xBD => self.zooms(AWAY, middle),
            _ => return false,
        }
        self.moved = true;
        true
    }

    /// Closer by that *factor*; what is under the mouse *at* that place stays there.
    fn zooms(&mut self, factor: f64, at: [f64; 2]) {
        self.moved = true;
        let (old, before) = (self.zoom, self.distance(self.zoom));
        self.zoom = (self.zoom * factor).clamp(FURTHEST, NEAREST);
        let ratio =
            if self.is_parallel { self.zoom / old } else { before / self.distance(self.zoom) };
        self.pan = std::array::from_fn(|axis| {
            let off = at[axis] - 0.5 * self.size[axis];
            off - (off - self.pan[axis]) * ratio
        });
    }

    /// (projection, view), each column by column.
    pub fn matrices(&self) -> (Matrix, Matrix) {
        self.matrices_of(self.is_parallel)
    }

    /// How far the picture goes to the right and down, in pixels, when the camera itself goes so
    /// far *away*; what stands around `center` is meant.
    pub fn sways(&self, away: matrix::Point) -> [f64; 2] {
        let view = self.matrices().1;
        let along = |row: usize| (0..3).map(|axis| view[4 * axis + row] * away[axis]).sum::<f64>();
        let [wide, high] = self.size.map(|side| side.max(1.0));
        let pixel = if self.is_parallel {
            (self.radius * ACROSS + 1e-9) / (wide.min(high) * self.zoom)
        } else {
            2.0 * self.distance(self.zoom) * (0.5 * self.field).tan() / high
        };
        [-along(0) / pixel, along(1) / pixel]
    }

    /// How far it stands from what it looks at; without perspective, where one with it would.
    pub fn way_off(&self) -> f64 {
        self.distance(self.zoom)
    }

    /// Where it stands, and its angle from top to bottom. Without perspective: where the one with
    /// perspective would stand.
    pub fn stands(&self) -> Option<(matrix::Point, f64)> {
        let own = matrix::back(&self.matrices_of(false).1)?;
        Some(([own[12], own[13], own[14]], self.field))
    }

    fn matrices_of(&self, is_parallel: bool) -> (Matrix, Matrix) {
        let [wide, high] = self.size.map(|side| side.max(1.0));
        let distance = self.distance(self.zoom);
        let half = (0.5 * self.field).tan();
        let near = (distance * NEAR_SHARE).max(MIN_NEAR);
        let far = distance * 4.0 + self.radius * 4.0 + BEYOND;
        let mut projection = [0.0; 16];
        projection[0] = high / (half * wide);
        projection[5] = 1.0 / half;
        projection[10] = (far + near) / (near - far);
        projection[11] = -1.0;
        projection[14] = 2.0 * far * near / (near - far);
        let pixel = 2.0 * distance * half / high;
        let mut from = shift([self.pan[0] * pixel, -self.pan[1] * pixel, -distance]);
        if is_parallel {
            let scale = wide.min(high) / (self.radius * ACROSS + 1e-9) * self.zoom;
            let [side, up] = [wide, high].map(|own| 0.5 * own / scale);
            let reach = self.radius * 3.0 + BEYOND;
            projection = matrix::parallel([-side, side], [-up, up], [-reach, reach]);
            from = shift([self.pan[0] / scale, -self.pan[1] / scale, 0.0]);
        } else if self.turned != [0.0; 2] {
            from = times(&turn(self.turned), &from);
        }
        let ((spin, turn), (tilt, lean)) = (self.yaw.sin_cos(), self.pitch.sin_cos());
        #[rustfmt::skip]
        let about_x = [
            1.0, 0.0, 0.0, 0.0,
            0.0, lean, tilt, 0.0,
            0.0, -tilt, lean, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ];
        #[rustfmt::skip]
        let about_y = [
            turn, 0.0, spin, 0.0,
            0.0, 1.0, 0.0, 0.0,
            -spin, 0.0, turn, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ];
        let model = shift(self.center.map(|value| -value));
        (projection, times(&from, &times(&about_x, &times(&about_y, &model))))
    }
}

/// What a camera sees that looks *up* and then to the *left*, in the space of the one that does not.
fn turn([up, left]: [f64; 2]) -> Matrix {
    let ((rise, along), (side, ahead)) = (up.sin_cos(), left.sin_cos());
    #[rustfmt::skip]
    let found = [
        ahead, rise * side, along * side, 0.0,
        0.0, along, -rise, 0.0,
        -side, rise * ahead, along * ahead, 0.0,
        0.0, 0.0, 0.0, 1.0,
    ];
    found
}

fn shift([x, y, z]: [f64; 3]) -> Matrix {
    #[rustfmt::skip]
    let found = [
        1.0, 0.0, 0.0, 0.0,
        0.0, 1.0, 0.0, 0.0,
        0.0, 0.0, 1.0, 0.0,
        x, y, z, 1.0,
    ];
    found
}

/// First *second*, then *first*.
pub fn times(first: &Matrix, second: &Matrix) -> Matrix {
    std::array::from_fn(|at| {
        let (column, row) = (at / 4, at % 4);
        (0..4).map(|k| first[4 * k + row] * second[4 * column + k]).sum()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where a point is in the picture, in pixels.
    fn seen(camera: &Camera, [x, y, z]: [f64; 3]) -> [f64; 2] {
        let (projection, view) = camera.matrices();
        let both = times(&projection, &view);
        let at =
            |row: usize| both[row] * x + both[4 + row] * y + both[8 + row] * z + both[12 + row];
        [(at(0) / at(3) + 1.0) * 0.5 * camera.size[0], (1.0 - at(1) / at(3)) * 0.5 * camera.size[1]]
    }

    fn camera() -> Camera {
        let mut camera = Camera::new([1.0, 2.0, 3.0], 5.0);
        camera.takes(Event::Size { wide: 800, high: 600 });
        camera
    }

    #[test]
    fn it_looks_as_the_game_does_and_a_film_begins_with_as_much() {
        let seen_by = SeenAs { from: [-3.0, 4.0, -20.0], at: [-2.9, 3.95, -19.0], field: 0.2 };
        for is_mirrored in [false, true] {
            let mut camera = camera();
            assert!(camera.looks(&seen_by, is_mirrored));
            let side = if is_mirrored { -1.0 } else { 1.0 };
            let turned = |[x, y, z]: [f64; 3]| [side * x, y, z];
            let (place, field) = camera.stands().unwrap();
            let from = turned(seen_by.from);
            assert!((0..3).all(|axis| (place[axis] - from[axis]).abs() < 1e-9), "{place:?}");
            assert_eq!(field, 0.2);
            // What it looks at is in the middle, and so is what it goes round.
            for at in [turned(seen_by.at), camera.center] {
                let [x, y] = seen(&camera, at);
                assert!((x - 400.0).abs() < 1e-6 && (y - 300.0).abs() < 1e-6, "{x} {y}");
            }
            let above = camera.center;
            let above = [above[0], above[1] + 0.01, above[2]];
            let before = seen(&camera, above);
            camera.widens();
            let then = seen(&camera, above);
            assert_eq!(camera.field, FIELD);
            assert!((then[1] - before[1]).abs() < 0.01, "{before:?} {then:?}");
            // After the film it comes back to the angle of the game, as large all the way.
            assert!(camera.narrows(0.1) && camera.field < FIELD && camera.field > 0.2);
            assert!((seen(&camera, above)[1] - before[1]).abs() < 0.01);
            for _ in 0..100 {
                camera.narrows(0.1);
            }
            assert!(camera.field == 0.2 && !camera.narrows(0.1));
            let (place, _) = camera.stands().unwrap();
            assert!((0..3).all(|axis| (place[axis] - from[axis]).abs() < 1e-6), "{place:?}");
            // Nothing is changed by one that looks away from the model.
            let (from, at) = (seen_by.at, seen_by.from);
            assert!(!camera.looks(&SeenAs { from, at, ..seen_by }, is_mirrored));
            assert_eq!(camera.field, 0.2);
        }
    }

    #[test]
    fn it_turns_where_it_stands() {
        let mut camera = camera();
        let middle = camera.center;
        let (place, _) = camera.stands().unwrap();
        let [x, y] = seen(&camera, middle);
        camera.turned = [0.01, 0.0];
        let up = seen(&camera, middle);
        camera.turned = [0.0, 0.01];
        let left = seen(&camera, middle);
        // What it looks at goes down when it looks up, and to the right when it looks left.
        let pixels = 0.01_f64.tan() * 0.5 * 600.0 / (0.5 * FIELD).tan();
        assert!((up[0] - x).abs() < 1e-6 && (up[1] - y - pixels).abs() < 1e-6, "{up:?}");
        assert!((left[0] - x - pixels).abs() < 1e-6 && (left[1] - y).abs() < 1e-6, "{left:?}");
        let (still, _) = camera.stands().unwrap();
        assert!((0..3).all(|axis| (still[axis] - place[axis]).abs() < 1e-9));
    }

    #[test]
    fn a_release_finishes_one_press_and_a_drag_is_not_a_click() {
        let mut camera = camera();
        let press = Event::Press { button: Button::Left, x: 30, y: 45 };
        let up = Event::Release(Button::Left, std::time::Instant::now());
        camera.takes(press);
        camera.takes(up);
        assert_eq!(camera.clicked.take(), Some((Button::Left, 30, 45)));
        camera.takes(up);
        assert_eq!(camera.clicked, None);
        camera.takes(press);
        camera.takes(Event::Move { x: 140, y: 110 });
        camera.takes(up);
        assert_eq!(camera.clicked, None);
    }

    #[test]
    fn a_model_pulled_out_of_the_picture_is_lost() {
        let mut camera = camera();
        let mut pulls = |x| {
            camera.takes(Event::Press { button: Button::Right, x: 0, y: 0 });
            camera.takes(Event::Move { x, y: 0 });
            camera.takes(Event::Release(Button::Right, std::time::Instant::now()));
            camera.lost
        };
        assert!(!pulls(200));
        assert!(pulls(2000));
    }

    #[test]
    fn the_middle_of_the_model_is_in_the_middle_and_goes_with_the_mouse() {
        let mut camera = camera();
        let near = |camera: &Camera, x: f64, y: f64| {
            let [a, b] = seen(camera, camera.center);
            assert!((a - x).abs() < 1e-6 && (b - y).abs() < 1e-6, "{a} {b}");
        };
        near(&camera, 400.0, 300.0);
        camera.takes(Event::Press { button: Button::Right, x: 10, y: 10 });
        assert!(camera.takes(Event::Move { x: 35, y: 3 }));
        near(&camera, 425.0, 293.0);
        camera.takes(Event::Release(Button::Right, std::time::Instant::now()));
        assert!(!camera.takes(Event::Move { x: 0, y: 0 }));
    }

    #[test]
    fn what_is_under_the_mouse_stays_there_when_one_goes_closer() {
        let mut camera = camera();
        camera.pan = [60.0, -40.0];
        let [x, y] = seen(&camera, camera.center);
        camera.takes(Event::Wheel { notches: 3.0, x: x as i32, y: y as i32 });
        let [a, b] = seen(&camera, camera.center);
        assert!((a - x).abs() < 1.0 && (b - y).abs() < 1.0);
        assert!((camera.zoom - 1.15 * CLOSER.powi(3)).abs() < 1e-12);
    }

    #[test]
    fn it_never_goes_over_the_top() {
        let mut camera = camera();
        camera.takes(Event::Press { button: Button::Left, x: 0, y: 0 });
        camera.takes(Event::Move { x: 0, y: 9000 });
        assert_eq!(camera.pitch, STEEPEST);
    }
}
