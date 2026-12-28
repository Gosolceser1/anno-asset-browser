//! The outline of the open model that the names beside it follow (app/name_outline.py).
use crate::seen_box::{Spot, before};

pub struct Outline {
    /// The corners of the convex outline, in order.
    corners: Vec<Spot>,
}

fn turn(a: Spot, b: Spot, c: Spot) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

impl Outline {
    pub fn around(points: &[Spot]) -> Outline {
        let mut points = points.to_vec();
        points.sort_unstable_by(|&one, &two| before(one, two));
        points.dedup();
        if points.len() < 3 {
            return Outline { corners: points };
        }
        let mut corners = Vec::new();
        for _way in 0..2 {
            let first = corners.len();
            for &point in &points {
                while corners.len() > first + 1
                    && turn(corners[corners.len() - 2], corners[corners.len() - 1], point) <= 0.0
                {
                    corners.pop();
                }
                corners.push(point);
            }
            corners.pop();
            points.reverse();
        }
        Outline { corners }
    }

    /// The left and the right end between two heights, or where it is nearest to them.
    pub fn reach(&self, top: f64, bottom: f64) -> [f64; 2] {
        let heights = || self.corners.iter().map(|spot| spot[1]);
        let (first, last) =
            (heights().fold(f64::INFINITY, f64::min), heights().fold(f64::NEG_INFINITY, f64::max));
        let (top, bottom) = (top.max(first).min(last), bottom.max(first).min(last));
        let mut found = [f64::INFINITY, f64::NEG_INFINITY];
        let mut take = |x: f64| found = [found[0].min(x), found[1].max(x)];
        for (number, &[x, y]) in self.corners.iter().enumerate() {
            if top <= y && y <= bottom {
                take(x);
            }
            let [u, v] = self.corners[(number + 1) % self.corners.len()];
            for at in [top, bottom] {
                if y.min(v) <= at && at <= y.max(v) && y != v {
                    take(x + (u - x) * (at - y) / (v - y));
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_as_wide_as_what_is_at_that_height() {
        let roof = [[0.0, 10.0], [10.0, 10.0], [5.0, 0.0], [5.0, 8.0], [0.0, 10.0]];
        let outline = Outline::around(&roof);
        assert_eq!(outline.corners.len(), 3);
        assert_eq!(outline.reach(5.0, 5.0), [2.5, 7.5]);
        assert_eq!(outline.reach(-9.0, -3.0), [5.0, 5.0]);
        assert_eq!(outline.reach(5.0, 40.0), [0.0, 10.0]);
    }
}
