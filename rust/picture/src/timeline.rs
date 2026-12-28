//! Where a feedback actor is at a moment: the twin of app/feedback_timeline.py
//! (EngineTimeline.moment), which says where its rules come from. The sums stay in Python's
//! order, so that both give the same numbers to the last digit.
use std::f64::consts::PI;

/// Numbers per piece of a way: from, base, kind, ms, start, end, yaw, turn, v0, v1.
pub const PIECE: usize = 14;
const TURN: f64 = 0.0;
const RAMP: f64 = 2.0;
const SECOND: f64 = 1000.0;

/// How somebody stands: as placed, moved by the matrix, or not to be seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stand {
    Placed,
    Moved([f64; 16]),
    Hidden,
}

struct Piece {
    from: f64,
    base: f64,
    kind: f64,
    ms: f64,
    start: [f64; 3],
    end: [f64; 3],
    yaw: f64,
    turn: f64,
    v0: f64,
    v1: f64,
}

impl Piece {
    fn at(&self, ms: f64) -> ([f64; 3], f64) {
        let share = (ms / self.ms).clamp(0.0, 1.0);
        let (mut way, mut turned) = (share, share);
        if self.kind == TURN {
            turned = 0.5 * (1.0 - (PI * share).cos());
        } else if self.kind == RAMP && self.v0 + self.v1 > 0.0 {
            way = share * (2.0 * self.v0 + (self.v1 - self.v0) * share) / (self.v0 + self.v1);
        }
        let (a, b) = (self.start, self.end);
        let place = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * way);
        (place, self.yaw + self.turn * turned)
    }
}

pub struct Timeline {
    motion: Vec<Piece>,
    clips: Vec<f64>, // when another sequence begins
    opacity: Vec<[f64; 2]>,
    scales: Vec<[f64; 2]>,
    lead: f64,
    length: f64,
    origin: [f64; 3],
    origin_yaw: f64,
    scale: f64,
}

/// state_clock.loop_clock.
pub fn clock(at: f64, length: f64, lead: f64) -> f64 {
    if at < length || length <= lead { at } else { lead + (at - lead) % (length - lead) }
}

fn step_value(marks: &[[f64; 2]], ms: f64) -> f64 {
    marks.iter().take_while(|mark| mark[0] <= ms).last().unwrap_or(&marks[0])[1]
}

fn pairs(numbers: &[f64]) -> Option<Vec<[f64; 2]>> {
    let (found, rest) = numbers.as_chunks::<2>();
    (rest.is_empty() && !found.is_empty()).then(|| found.to_vec())
}

impl Timeline {
    /// None when the numbers are no timeline.
    pub fn new(
        motion: &[f64],
        clips: &[f64],
        opacity: &[f64],
        scales: &[f64],
        lead: f64,
        length: f64,
    ) -> Option<Self> {
        let (rows, rest) = motion.as_chunks::<PIECE>();
        if rows.is_empty() || !rest.is_empty() || rows.iter().any(|row| row[3] <= 0.0) {
            return None;
        }
        let motion: Vec<Piece> = rows
            .iter()
            .map(|r| Piece {
                from: r[0],
                base: r[1],
                kind: r[2],
                ms: r[3],
                start: [r[4], r[5], r[6]],
                end: [r[7], r[8], r[9]],
                yaw: r[10],
                turn: r[11],
                v0: r[12],
                v1: r[13],
            })
            .collect();
        let (opacity, scales) = (pairs(opacity)?, pairs(scales)?);
        let (origin, origin_yaw) = motion[0].at(motion[0].from - motion[0].base);
        let scale = step_value(&scales, lead);
        let clips = clips.to_vec();
        Some(Self { motion, clips, opacity, scales, lead, length, origin, origin_yaw, scale })
    }

    fn clock(&self, seconds: f64) -> f64 {
        clock(seconds.max(0.0) * SECOND, self.length, self.lead)
    }

    /// EngineTimeline.straight_until.
    pub fn straight_until(&self, seconds: f64) -> f64 {
        let ms = self.clock(seconds);
        let number = self.motion.partition_point(|piece| piece.from <= ms).saturating_sub(1);
        let piece = &self.motion[number];
        if piece.turn != 0.0 || (piece.kind == RAMP && piece.start != piece.end) {
            return seconds;
        }
        let mut ends = self.length;
        if let Some(next) = self.motion.get(number + 1) {
            ends = ends.min(next.from);
        }
        if let Some(&next) = self.clips.get(self.clips.partition_point(|&mark| mark <= ms)) {
            ends = ends.min(next);
        }
        for marks in [&self.opacity, &self.scales] {
            if let Some(next) = marks.get(marks.partition_point(|mark| mark[0] <= ms)) {
                ends = ends.min(next[0]);
            }
        }
        seconds + (ends - ms) / SECOND
    }

    fn opacity(&self, ms: f64) -> f64 {
        let following = self.opacity.partition_point(|mark| mark[0] <= ms);
        let [at, value] = self.opacity[following.saturating_sub(1)];
        if following == 0 || following == self.opacity.len() {
            return value;
        }
        let [then, next] = self.opacity[following];
        value + (next - value) * (ms - at) / (then - at)
    }

    /// How opaque it is, 0 to 1, and how it stands *seconds* into playback.
    pub fn moment(&self, seconds: f64) -> (f64, Stand) {
        let ms = self.clock(seconds);
        let opacity = self.opacity(ms);
        if opacity <= 0.0 {
            return (opacity, Stand::Hidden);
        }
        let number = self.motion.partition_point(|piece| piece.from <= ms).saturating_sub(1);
        let piece = &self.motion[number];
        let (place, yaw) = piece.at(ms - piece.base);
        let ratio = step_value(&self.scales, ms) / self.scale;
        if place == self.origin && yaw == self.origin_yaw && ratio == 1.0 {
            return (opacity, Stand::Placed);
        }
        (opacity, Stand::Moved(self.moved(place, yaw, ratio)))
    }

    /// feedback_actors.placement_delta: T(place) * Ry(-yaw) * S(scale) * T(-origin).
    fn moved(&self, [x, y, z]: [f64; 3], yaw: f64, scale: f64) -> [f64; 16] {
        let angle = -(yaw - self.origin_yaw);
        let (cos, sin) = (angle.cos() * scale, angle.sin() * scale);
        let [ox, oy, oz] = self.origin;
        [
            cos,
            0.0,
            -sin,
            0.0,
            0.0,
            scale,
            0.0,
            0.0,
            sin,
            0.0,
            cos,
            0.0,
            x - (cos * ox + sin * oz),
            y - scale * oy,
            z - (-sin * ox + cos * oz),
            1.0,
        ]
    }
}
