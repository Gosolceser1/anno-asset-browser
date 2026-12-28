//! How the clouds of dust go that something heavy raises: the moving part of app/billows.py.
use crate::scene::smooth;

const LEAST: f64 = 0.6; // of its size: no cloud begins smaller
pub const COMES: f64 = 0.3; // seconds in which a cloud comes at least
const GOES: f64 = 0.35; // share of its time in which it goes
const COMES_DOWN: f64 = 0.45; // of the height that it has climbed to
const CLIMBS: f64 = 0.4; // of its time a cloud needs to get up there
const SPREADS: f64 = 0.7; // so much wider a cloud is at its end
const HIGH: f64 = 0.85; // as high as it is wide, when it begins
const LOW: f64 = 0.5; // and at its end
const SETTLES: f64 = 0.4; // of its size it comes down again in the second half of its time
const DRIFTS: f64 = 1.6; // of its size the wind has taken it by its end
const SPINS: f64 = 0.5; // radians that a cloud turns in its time, at most
pub const CLEARS: f64 = 0.5; // seconds until it is gone when something else begins

/// How the dust of a game's effect goes at evenly spread moments: (out, up, size, thick).
pub struct Course(pub Vec<[f64; 4]>);

impl Course {
    /// After that *share* of its time, along a cubic B-spline: no jerks from moment to moment.
    pub fn at(&self, share: f64) -> [f64; 4] {
        let last = self.0.len() - 1;
        let place = share.clamp(0.0, 1.0) * last as f64;
        let one = (place as usize).min(last - 1);
        let rest = place - one as f64;
        let left = 1.0 - rest;
        let shares = [
            left.powi(3),
            4.0 - 6.0 * rest * rest + 3.0 * rest.powi(3),
            4.0 - 6.0 * left * left + 3.0 * left.powi(3),
            rest.powi(3),
        ];
        let mut found = [0.0; 4];
        for (number, part) in shares.into_iter().enumerate() {
            let near = self.beyond(one, number);
            for (at, value) in found.iter_mut().zip(near) {
                *at += part * value / 6.0;
            }
        }
        found
    }

    /// The moment *one* - 1 + *number*; they go straight on before the first and after the last.
    fn beyond(&self, one: usize, number: usize) -> [f64; 4] {
        let (own, last) = (&self.0, self.0.len() - 1);
        let at = one + number;
        let mirrored =
            |end: [f64; 4], other: [f64; 4]| std::array::from_fn(|of| 2.0 * end[of] - other[of]);
        match at.checked_sub(1) {
            None => mirrored(own[0], own[1]),
            Some(at) if at > last => mirrored(own[last], own[2 * last - at]),
            Some(at) => own[at],
        }
    }
}

/// One cloud: see billows.Billow; *course*: the number of its Course.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Billow {
    pub place: [f64; 3],
    pub out: [f64; 2],
    pub size: f64,
    pub starts: f64,
    pub lasts: f64,
    pub thick: f64,
    pub turn: f64,
    pub sinks: f64,
    pub mounts: f64,
    pub climbs: f64,
    pub goes: f64,
    pub course: f64,
}

/// (where it is, half of its width, how thick it is, its turn, how high as a share of its
/// width), None before it begins and after it is over; *wind*: the way it blows, x and z.
pub fn now(billow: &Billow, course: &Course, clock: f64, wind: [f64; 2]) -> Option<[f64; 7]> {
    let since = clock - billow.starts;
    let share = since / billow.lasts;
    if !(0.0..1.0).contains(&share) || course.0.len() < 2 {
        return None;
    }
    let [out, up, size, thick] = course.at(share);
    let thick = thick * (1.0 - smooth((clock - billow.goes) / CLEARS));
    // It goes round the building with the wind, never back to it.
    let ([mut blown_x, mut blown_z], way) = (wind, billow.out[0].hypot(billow.out[1]));
    if way > 0.0 {
        let along = blown_x * billow.out[0] + blown_z * billow.out[1];
        let against = (along / (way * way)).min(0.0);
        (blown_x, blown_z) = (blown_x - against * billow.out[0], blown_z - against * billow.out[1]);
    }
    let drifts = DRIFTS * billow.size * share * share;
    let rises = 2.0 * up * billow.climbs - SETTLES * smooth(2.0 * share - 1.0);
    let climbed = billow.mounts
        * smooth(share / CLIMBS)
        * (1.0 - COMES_DOWN * smooth((share - CLIMBS) / (1.0 - CLIMBS)));
    let [x, y, z] = billow.place;
    Some([
        x + out * billow.out[0] + drifts * blown_x,
        y + rises * billow.size - billow.sinks * smooth(share) + climbed,
        z + out * billow.out[1] + drifts * blown_z,
        billow.size * (LEAST + (1.0 - LEAST) * size) * (1.0 + SPREADS * share),
        billow.thick * thick * smooth(since / COMES) * smooth((1.0 - share) / GOES),
        billow.turn + SPINS * share * (2.0 - share) * billow.turn.sin(),
        HIGH + (LOW - HIGH) * smooth(share),
    ])
}

#[cfg(test)]
mod tests {
    use std::f64::consts::FRAC_PI_2;

    use super::*;

    const CLOUD: Billow = Billow {
        place: [0.0; 3],
        out: [2.0, 0.0],
        size: 1.0,
        starts: 1.0,
        lasts: 4.0,
        thick: 1.0,
        turn: FRAC_PI_2,
        sinks: 0.0,
        mounts: 0.0,
        climbs: 1.0,
        goes: f64::INFINITY,
        course: 0.0,
    };

    #[test]
    fn a_course_keeps_its_two_ends() {
        let course = Course(vec![[0.0, 1.0, 0.2, 0.0], [0.7, 2.0, 0.9, 1.0], [1.0, 5.0, 1.0, 0.0]]);
        for (share, own) in [(0.0, course.0[0]), (1.0, course.0[2])] {
            assert!(course.at(share).iter().zip(own).all(|(a, b)| (a - b).abs() < 1e-12));
        }
    }

    #[test]
    fn a_cloud_is_there_only_in_its_time_and_never_blown_back() {
        let course = Course(vec![[0.0, 0.0, 1.0, 1.0], [1.0, 0.0, 1.0, 1.0]]);
        assert!(now(&CLOUD, &course, 0.9, [0.0; 2]).is_none());
        assert!(now(&CLOUD, &course, 5.0, [0.0; 2]).is_none());
        let still = now(&CLOUD, &course, 3.0, [0.0; 2]).unwrap();
        let against = now(&CLOUD, &course, 3.0, [-1.0, 0.0]).unwrap();
        assert!((still[0] - against[0]).abs() < 1e-12);
    }
}
