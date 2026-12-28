//! Signs in the picture for what has no body of its own: a ball at each lamp, an arrow at each
//! effect, one ball for the sun, and a camera. `_build_overlays` in app/gl_viewer.py, and what
//! app/viewer_menu.py says of them (markers_note). Their looks are the viewer's own.
use std::f32::consts::TAU;

use anno_files::parts::Parts;

use crate::carried::Now;
use crate::desk::thousands;
use crate::ifo_lines::Colored;

const LAMP: [f32; 3] = [0.95, 0.72, 0.28];
const EFFECT: [f32; 3] = [0.42, 0.78, 0.92];
const SUN: [f32; 3] = [0.90, 0.88, 0.70];
const CAMERA: [f32; 3] = [0.72, 0.76, 0.84];

/// Where they are, as the files have it, and how far each lamp reaches or how large each effect is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Signs {
    pub lamps: Vec<([f64; 3], f64)>,
    pub effects: Vec<([f64; 3], f64)>,
}

/// Lines while they are put together.
#[derive(Default)]
struct Lines(Vec<[f32; 3]>);

type Spot = [f32; 3];

fn along(from: Spot, way: Spot, far: f32) -> Spot {
    std::array::from_fn(|axis| from[axis] + way[axis] * far)
}

fn of_length_1(own: Spot) -> Spot {
    let long = own.iter().map(|own| own * own).sum::<f32>().sqrt() + 1e-12;
    own.map(|own| own / long)
}

impl Lines {
    fn line(&mut self, from: Spot, to: Spot) {
        self.0.extend([from, to]);
    }

    /// Around *middle* in the plane of these two axes.
    fn circle(&mut self, middle: Spot, radius: f32, [one, two]: [usize; 2], steps: usize) {
        let at = |step: usize| {
            let turn = TAU * step as f32 / steps as f32;
            let mut spot = middle;
            spot[one] += turn.cos() * radius;
            spot[two] += turn.sin() * radius;
            spot
        };
        (0..steps).for_each(|step| self.line(at(step), at(step + 1)));
    }

    fn ball(&mut self, middle: Spot, radius: f32) {
        [[0, 2], [0, 1], [1, 2]].into_iter().for_each(|own| self.circle(middle, radius, own, 20));
    }

    fn arrow_up(&mut self, from @ [x, y, z]: Spot, high: f32) {
        let (top, tip, wide) = ([x, y + high, z], y + high * 0.72, high * 0.16);
        self.line(from, top);
        let around =
            [[x + wide, tip, z], [x, tip, z + wide], [x - wide, tip, z], [x, tip, z - wide]];
        for (number, &corner) in around.iter().enumerate() {
            self.line(top, corner);
            self.line(corner, around[(number + 1) % 4]);
        }
    }

    /// The pyramid that Blender shows for a camera.
    fn camera(&mut self, middle: Spot, radius: f32) {
        let far = (radius * 2.0).max(1.0);
        let eye = along(middle, [0.65, 0.55, 0.75], far);
        let ahead = of_length_1(std::array::from_fn(|axis| middle[axis] - eye[axis]));
        let right = of_length_1([-ahead[2], 0.0, ahead[0]]);
        let up = [
            right[1] * ahead[2] - right[2] * ahead[1],
            right[2] * ahead[0] - right[0] * ahead[2],
            right[0] * ahead[1] - right[1] * ahead[0],
        ];
        let size = (radius * 0.18).max(0.12);
        let face = along(eye, ahead, size * 1.1);
        let (wide, high) = (size * 0.8, size * 0.5);
        let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
            .map(|[x, y]| along(along(face, right, wide * x), up, high * y));
        for (number, &corner) in corners.iter().enumerate() {
            self.line(eye, corner);
            self.line(corner, corners[(number + 1) % 4]);
        }
        let tip = along(face, up, high * 1.9);
        self.line(corners[2], tip);
        self.line(corners[3], tip);
    }
}

impl Signs {
    pub fn of(found: &Parts) -> Self {
        let size = |scale: [f64; 3]| scale.into_iter().map(f64::abs).fold(0.0, f64::max);
        let effects = found.effects.iter().map(|own| (own.place.position, size(own.place.scale)));
        Self {
            lamps: found.lamps.iter().map(|own| (own.place.position, own.range)).collect(),
            effects: effects.collect(),
        }
    }

    /// Where all are in the view while the object stands whole, the effects after the lamps, and
    /// whether each rises.
    pub fn points(&self, side: f64) -> impl Iterator<Item = ([f64; 3], bool)> + '_ {
        let lamps = self.lamps.iter().map(|own| (own.0, false));
        let all = lamps.chain(self.effects.iter().map(|own| (own.0, true)));
        all.map(move |([x, y, z], rises)| ([side * x, y, z], rises))
    }

    /// Those that are seen, where they are *now*, in the order of `points`.
    pub fn moved(&self, side: f64, mut now: impl Iterator<Item = Now>) -> Self {
        let mut goes = |all: &[([f64; 3], f64)]| {
            let all = all.iter().zip(now.by_ref()).filter(|(_, now)| now.share > 0.0);
            all.map(|(own, Now { place: [x, y, z], .. })| ([side * x, y, z], own.1)).collect()
        };
        Self { lamps: goes(&self.lamps), effects: goes(&self.effects) }
    }

    /// *side*: -1 when the view shows the x of the game mirrored; *middle* and *radius* of the
    /// object, and where the sun is seen from it.
    pub fn lines(&self, side: f64, middle: Spot, radius: f32, sun: Spot) -> Vec<Colored> {
        let at = |[x, y, z]: [f64; 3]| [(side * x) as f32, y as f32, z as f32];
        let (mut lamps, mut effects) = (Lines::default(), Lines::default());
        for &(place, range) in &self.lamps {
            let place = at(place);
            let ball = (range as f32 * 0.35).max(radius * 0.06).min(radius * 0.45);
            lamps.ball(place, ball);
            lamps.ball(place, ball * 0.18);
            lamps.line(place, [place[0], place[1].min(middle[1] - radius * 0.5), place[2]]);
        }
        let high = (radius * 0.28).max(0.25);
        for &(place, scale) in &self.effects {
            let (place, scale) = (at(place), (scale as f32).clamp(0.3, 2.0));
            effects.arrow_up(place, high * (0.6 + 0.4 * scale));
            effects.circle(place, high * 0.22 * scale, [0, 2], 14);
        }
        let mut light = Lines::default();
        let place = along(middle, of_length_1(sun), (radius * 2.15).max(1.0));
        light.ball(place, (radius * 0.08).max(0.08));
        light.line(place, [place[0], middle[1] - radius * 0.4, place[2]]);
        let mut camera = Lines::default();
        camera.camera(middle, radius);
        vec![(LAMP, lamps.0), (EFFECT, effects.0), (SUN, light.0), (CAMERA, camera.0)]
    }

    pub fn told(&self) -> String {
        let counted = |many: usize, one: &str, more: &str| {
            format!("{} {}", thousands(many), if many == 1 { one } else { more })
        };
        let lamps = counted(self.lamps.len(), "light", "lights");
        let several = "smoke, fire and other effects";
        let effects = counted(self.effects.len(), "smoke, fire or other effect", several);
        format!("Yellow: {lamps}. Blue: {effects}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lamp_and_effect_has_its_sign_on_its_side() {
        let own = Signs { lamps: vec![([2.0, 1.0, 0.0], 1.0)], effects: Vec::new() };
        assert_eq!(own.told(), "Yellow: 1 light. Blue: 0 smoke, fire and other effects");
        let lines = own.lines(-1.0, [0.0; 3], 4.0, [0.0, 1.0, 0.0]);
        let (color, lamps) = &lines[0];
        assert_eq!((*color, lamps.len()), (LAMP, 2 * (2 * 3 * 20 + 1)));
        assert_eq!(lamps[lamps.len() - 2], [-2.0, 1.0, 0.0]);
        assert!(lines[1].1.is_empty());
        assert!(lines[2].1.iter().any(|own| own[1] > 8.6));
    }
}
