//! What hangs on a building, like a lamp or a sign on its chain, while an effect moves what it
//! hangs on and the wind blows (Swinging of app/loose_things.py). All sizes are the viewer's.
use crate::lists::List;
use crate::turning::{Point, Turn, axis_angle, long, quaternion, shift, then};

/// Metres a second and second.
const FALLS: f64 = 9.81;
/// How fast a wind of one metre a second turns something that hangs, for one a metre high.
const BLOWN: f64 = 0.9;
const LIGHT: f64 = 0.25;
/// Of what would stop it at once.
const DAMPED: f64 = 0.12;
/// Radians: the furthest, and what counts as still.
const MOST_TURNED: f64 = 1.25;
const LEAST: f64 = 0.002;
/// Seconds: a step, the most of a picture, the least to work out a speed with.
const STEP: f64 = 1.0 / 90.0;
const SWINGS_ON: f64 = 0.1;
const SHORTEST: f64 = 1e-3;
/// Metres a second.
const FASTEST: f64 = 12.0;

/// The point it hangs on, and how far it reaches down from there.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lamp {
    point: Point,
    long: f64,
}

/// What a lamp hangs on is elsewhere: `turned` tells whether the turn counts.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Host {
    way: Point,
    turn: Turn,
    wind: [f64; 2],
    turned: u32,
}

impl Host {
    pub fn new(way: Point, turn: Option<Turn>, wind: [f64; 2]) -> Host {
        let still = Turn { axis: [0.0, 1.0, 0.0], angle: 0.0, pivot: [0.0; 3] };
        Host { way, turn: turn.unwrap_or(still), wind, turned: turn.is_some().into() }
    }
}

impl Lamp {
    /// It hangs on that *point* and is so *long*.
    pub fn new(point: Point, long: f64) -> Self {
        Self { point, long: long.max(SHORTEST) }
    }

    /// Where the wind is asked for.
    pub fn place(&self) -> [f64; 2] {
        [self.point[0], self.point[2]]
    }
}

#[repr(C)]
pub struct Moment {
    /// Of each lamp in their order.
    hosts: List<Host>,
    /// Since the last picture; 0 or less: only where they are is asked.
    seconds: f64,
}

/// How much further a lamp goes than what it hangs on, and its whole turn.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Swung {
    way: Point,
    turn: Turn,
    /// 0: it hangs still.
    swings: u32,
}

#[derive(Clone, Copy)]
struct Pendulum {
    point: Point,
    pulls: f64,
    arm: f64,
    slows: f64,
    light: f64,
    /// How far it hangs to x and z, and how fast that changes.
    lean: [f64; 2],
    fast: [f64; 2],
    /// Where the point was in the last picture, and its speed.
    was: Option<Point>,
    speed: Option<Point>,
}

impl Pendulum {
    fn new(lamp: &Lamp) -> Pendulum {
        // Half of its length down is its weight. A short one is quick, a long one slow.
        let arm = 0.5 * lamp.long;
        let pulls = FALLS / arm;
        Pendulum {
            point: lamp.point,
            pulls,
            arm,
            slows: 2.0 * DAMPED * pulls.sqrt(),
            light: BLOWN / (1.0 + lamp.long / LIGHT),
            lean: [0.0; 2],
            fast: [0.0; 2],
            was: None,
            speed: None,
        }
    }

    fn step(&mut self, seconds: f64, host: &Host) {
        let way = match host.turned {
            0 => host.way,
            _ => {
                let turned = shift(&host.turn, self.point);
                std::array::from_fn(|axis| host.way[axis] + turned[axis])
            }
        };
        let was = self.was.replace(way).unwrap_or(way);
        let gone: Point =
            std::array::from_fn(|axis| (way[axis] - was[axis]) / seconds.max(SHORTEST));
        let speed = gone.map(|value| value / (long(&gone) / FASTEST).max(1.0));
        let before = self.speed.replace(speed).unwrap_or(speed);
        let seconds = seconds.min(SWINGS_ON);
        let steps = (seconds / STEP).ceil().max(1.0);
        let step = seconds / steps;
        for (axis, way) in [(0, 0), (1, 2)] {
            // It stays behind when that sets off, and swings on when it stops.
            let (mut lean, mut fast) = (self.lean[axis], self.fast[axis]);
            fast -= (speed[way] - before[way]) / self.arm;
            for _step in 0..steps as usize {
                let blown = self.light * host.wind[axis];
                fast += step * (blown - self.pulls * lean.sin() - self.slows * fast);
                lean += step * fast;
            }
            if lean.abs() > MOST_TURNED {
                (lean, fast) = (MOST_TURNED.copysign(lean), fast * -0.3);
            }
            (self.lean[axis], self.fast[axis]) = (lean, fast);
        }
    }

    fn turn(&self) -> Option<Turn> {
        let ([x, z], angle) = (self.lean, long(&self.lean));
        if angle == 0.0 || angle < LEAST && long(&self.fast) < LEAST {
            return None;
        }
        // To x it goes about minus z: what is below the point goes the way it leans.
        let axis = [-z / angle, 0.0, x / angle];
        Some(Turn { axis, angle: angle.min(MOST_TURNED), pivot: self.point })
    }

    fn swung(&self, host: &Host) -> Swung {
        let (mut way, still) = ([0.0; 3], Turn { axis: [0.0; 3], angle: 0.0, pivot: self.point });
        let Some(mut turn) = self.turn() else { return Swung { way, turn: still, swings: 0 } };
        if host.turned != 0 {
            // Turned with its piece, and by itself as well.
            way = shift(&host.turn, self.point);
            let own = quaternion(turn.axis, turn.angle);
            let all = then(own, quaternion(host.turn.axis, host.turn.angle));
            (turn.axis, turn.angle) = axis_angle(all);
        }
        Swung { way, turn, swings: 1 }
    }
}

pub struct Sway {
    lamps: Vec<Pendulum>,
}

impl Sway {
    pub fn new(lamps: &[Lamp]) -> Sway {
        Sway { lamps: lamps.iter().map(Pendulum::new).collect() }
    }

    /// Go on by *seconds* (0: only ask); of each lamp how much further than its host it goes and
    /// its whole turn, None where it hangs still.
    pub fn go_on(&mut self, seconds: f64, hosts: &[Host]) -> Option<Vec<Option<(Point, Turn)>>> {
        let still = Turn { axis: [0.0; 3], angle: 0.0, pivot: [0.0; 3] };
        let mut found = vec![Swung { way: [0.0; 3], turn: still, swings: 0 }; hosts.len()];
        self.step_all(seconds, hosts, &mut found)?;
        let own = |own: Swung| (own.swings != 0).then_some((own.way, own.turn));
        Some(found.into_iter().map(own).collect())
    }

    /// Go on to the *moment*; *found* gets where each lamp is.
    ///
    /// # Safety
    /// The list is as long as it says and stays unchanged during the call.
    pub unsafe fn step(&mut self, moment: &Moment, found: &mut [Swung]) -> Option<()> {
        // SAFETY: the caller promises that the list is as long as it says and unchanged during the
        // call.
        self.step_all(moment.seconds, unsafe { moment.hosts.read() }?, found)
    }

    fn step_all(&mut self, seconds: f64, hosts: &[Host], found: &mut [Swung]) -> Option<()> {
        if hosts.len() != self.lamps.len() || found.len() != hosts.len() {
            return None;
        }
        for ((lamp, host), found) in self.lamps.iter_mut().zip(hosts).zip(found) {
            if seconds > 0.0 {
                lamp.step(seconds, host);
            }
            *found = lamp.swung(host);
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REST: Host = Host {
        way: [0.0; 3],
        turn: Turn { axis: [0.0, 1.0, 0.0], angle: 0.0, pivot: [0.0; 3] },
        wind: [0.0; 2],
        turned: 0,
    };

    #[test]
    fn it_stays_behind_swings_on_and_comes_to_rest() {
        let mut lamp = Pendulum::new(&Lamp { point: [0.0, 3.0, 0.0], long: 0.5 });
        lamp.step(0.02, &REST);
        assert_eq!(lamp.swung(&REST).swings, 0);
        let gone = Host { way: [0.1, 0.0, 0.0], ..REST };
        lamp.step(0.02, &gone);
        assert!(lamp.lean[0] < 0.0 && lamp.lean[1] == 0.0);
        for _picture in 0..2000 {
            lamp.step(0.02, &gone);
        }
        assert_eq!(lamp.swung(&gone).swings, 0);
    }

    #[test]
    fn the_wind_never_blows_it_over_the_top() {
        let mut lamp = Pendulum::new(&Lamp { point: [0.0, 3.0, 0.0], long: 0.2 });
        for _picture in 0..200 {
            lamp.step(0.05, &Host { wind: [400.0, 0.0], ..REST });
            assert!(lamp.lean[0].abs() <= MOST_TURNED);
        }
    }
}
