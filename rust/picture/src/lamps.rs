//! How the lamps of a picture shine: the twin of app/scene_markers.py (light_color_at,
//! light_position_at, light_spot), and which of them light a smoke of Anno 117
//! (app/particle_lamps_117.py, strongest).
use std::f64::consts::{PI, TAU};

/// Place, reach, colour, falloff, where it shines to, and the cone (cos_outer, delta).
pub const ROW: usize = 13;
/// What changes from picture to picture: its number, place, aim, reach, opacity.
pub const NOW: usize = 9;

/// How a game turns what the file says into light.
#[derive(Clone, Copy)]
pub enum Game {
    /// Anno 117: the lamp's own gain.
    Anno117,
    /// Anno 1800: lamp_rules_1800 (power, factor of the surfaces, the darkest).
    Anno1800([f64; 3]),
    Other,
}

pub struct Lamp {
    pub diffuse: [f64; 3],
    pub intensity: f64,
    pub gain: f64,
    pub falloff: f64,
    pub shines: bool, // on surfaces
    pub cone: [f64; 2],
    pub duration: f64,
    pub graph: Vec<[f64; 4]>,           // when, and the colour
    pub swing: Option<([f64; 3], f64)>, // how far, how fast
}

/// *value* % *by* as Python has it.
fn rest(value: f64, by: f64) -> f64 {
    let left = value % by;
    if left != 0.0 && (left < 0.0) != (by < 0.0) { left + by } else { left }
}

impl Lamp {
    fn graph_at(&self, seconds: f64) -> Option<[f64; 3]> {
        if self.graph.len() < 2 || self.duration <= 0.0 {
            return None;
        }
        let t = rest(seconds, self.duration) / self.duration;
        let pair = self.graph.windows(2).find(|pair| pair[0][0] <= t && t < pair[1][0])?;
        let ([t0, a @ ..], [t1, b @ ..]) = (pair[0], pair[1]);
        let share = if t1 > t0 { (t - t0) / (t1 - t0) } else { 0.0 };
        Some(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * share))
    }

    fn color(&self, game: Game, seconds: f64, opacity: f64) -> [f64; 3] {
        let own = self.graph_at(seconds);
        if let Game::Anno1800([power, surface, darkest]) = game {
            let strength = self.intensity * opacity;
            let tone = own.unwrap_or(self.diffuse).map(|value| value * strength);
            if !self.shines || tone.iter().sum::<f64>() <= darkest {
                return [0.0; 3];
            }
            return tone.map(|value| value.abs().powf(power) * surface);
        }
        if opacity <= 0.0 {
            return [0.0; 3];
        }
        let (base, gain) = match game {
            Game::Anno117 => (self.diffuse.map(|value| value * self.intensity), self.gain),
            _ => (self.diffuse, 1.0),
        };
        own.unwrap_or(base).map(|value| value.max(0.0).powf(2.2) * self.intensity * opacity * gain)
    }

    fn place(&self, mut place: [f64; 3], seconds: f64) -> [f64; 3] {
        if let Some((far, speed)) = self.swing {
            let phase = rest(seconds * speed, TAU);
            for (axis, ahead) in [0.0, PI / 2.0, PI].into_iter().enumerate() {
                place[axis] += far[axis] * (phase + ahead).sin();
            }
        }
        place
    }

    /// The lamp's row; *now*: place, aim, reach and opacity.
    pub fn row(&self, game: Game, seconds: f64, now: &[f64]) -> [f64; ROW] {
        let place = self.place([now[0], now[1], now[2]], seconds);
        let color = self.color(game, seconds, now[7]);
        let mut row = [0.0; ROW];
        row[..3].copy_from_slice(&place);
        row[3] = now[6];
        row[4..7].copy_from_slice(&color);
        row[7] = self.falloff;
        row[8..11].copy_from_slice(&now[3..6]);
        row[11..].copy_from_slice(&self.cone);
        row
    }
}

/// functions_light.fxh GetPointLightAttenuation.
fn attenuation(reach: f64, radius: f64, distance: f64) -> f64 {
    let (r2, d2) = (radius * radius, distance * distance);
    let left = (1.0 - d2 / (reach * reach)).clamp(0.0, 1.0);
    2.0 / (r2 + d2 + distance * (d2 + r2).sqrt()) * left
}

/// The numbers of the *found.len()* rows that are strongest at *place*, the strongest first,
/// among equals the first; how many there are. Only point lights (without a cone) count.
pub fn strongest(rows: &[[f64; ROW]], share: f64, place: [f64; 3], found: &mut [u32]) -> usize {
    let mut best = vec![0.0; found.len()];
    let mut many = 0;
    for (number, row) in (0..).zip(rows) {
        let reach = row[3];
        let away: [f64; 3] = std::array::from_fn(|axis| row[axis] - place[axis]);
        // The cone's delta is never 0 (light_spot).
        if row[12] != 0.0 || away[0].abs() >= reach || away[2].abs() >= reach {
            continue;
        }
        let distance = away.iter().map(|value| value * value).sum::<f64>().sqrt();
        if distance >= reach {
            continue;
        }
        let strength = attenuation(reach, share * reach, distance.max(1e-6));
        let at = best[..many].iter().position(|&other| strength > other).unwrap_or(many);
        if at < found.len() {
            many = (many + 1).min(found.len());
            best[at..many].rotate_right(1);
            found[at..many].rotate_right(1);
            (best[at], found[at]) = (strength, number);
        }
    }
    many
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f64, reach: f64) -> [f64; ROW] {
        let mut row = [0.0; ROW];
        (row[0], row[3]) = (x, reach);
        row
    }

    #[test]
    fn the_two_nearest_of_equal_lamps_are_found() {
        let mut spot = point(0.1, 9.0);
        spot[12] = 1.0;
        let rows = [point(4.0, 9.0), spot, point(1.0, 9.0), point(2.0, 9.0), point(30.0, 9.0)];
        let mut found = [0; 2];
        assert_eq!(strongest(&rows, 0.1, [0.0; 3], &mut found), 2);
        assert_eq!(found, [2, 3]);
        assert_eq!(strongest(&rows, 0.1, [30.0, 0.0, 0.0], &mut found), 1);
        assert_eq!(found[0], 4);
    }

    #[test]
    fn python_and_rust_have_the_same_rest() {
        assert_eq!(rest(-1.0, 4.0), 3.0);
        assert_eq!(rest(9.0, 4.0), 1.0);
    }
}
