//! The way of the camera between pieces that hang in the air: app/flown_through.Way.
use crate::shape::Way;
use crate::space::apart;
use crate::through::Found;

const SLOW: f64 = 1.6; // times as long for the same way

/// It goes slower where it is near the middle of the place that it goes through.
pub struct Flown {
    points: Vec<Way>,
    times: Vec<f64>,
    pub near: f64,
    /// Where most of the pieces are.
    pub heart: Way,
    /// The share of the time after which it is in the middle.
    pub inside: f64,
}

impl Flown {
    pub fn new(found: &Found) -> Self {
        let mut times = vec![0.0];
        for pair in found.points.windows(2) {
            let slow = if apart(pair[0], found.middle) < found.near { SLOW } else { 1.0 };
            times.push(times[times.len() - 1] + slow * apart(pair[0], pair[1]));
        }
        let far = found.points.map(|point| apart(point, found.middle));
        let nearest = (0..far.len()).min_by(|&a, &b| far[a].total_cmp(&far[b])).unwrap_or(0);
        let inside = times[nearest] / times[times.len() - 1];
        let (near, heart) = (found.near, found.heart);
        Self { points: found.points.to_vec(), times, near, heart, inside }
    }

    /// Where it is after that *share* of the time, 0 to 1.
    pub fn at(&self, share: f64) -> Way {
        let last = self.times.len() - 1;
        let time = share * self.times[last];
        let next = self.times.partition_point(|&own| own <= time).clamp(1, last);
        let (low, high) = (self.times[next - 1], self.times[next]);
        let part = ((time - low) / (high - low).max(1e-9)).clamp(0.0, 1.0);
        let (a, b) = (self.points[next - 1], self.points[next]);
        std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * part)
    }
}
