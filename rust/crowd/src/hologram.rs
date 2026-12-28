//! The hologram build-ups: the model goes, a glowing scan of it appears and becomes the real one
//! (app/hologram.py, which says what each number is for; the looks are on the graphics card).
use crate::turning::{Point, ease};

const LEAVE: f64 = 0.8;
const RISE: f64 = 1.6;
const HOLD: f64 = 1.2;
const TURN: f64 = 2.6;
const BAND: f64 = 0.022;
const MARGIN: f64 = 0.03;
const CELL_SHIFT: f64 = 64.37;
const BALL_FOOT: f64 = 0.3;

/// The way its front runs.
#[derive(Clone, Copy, PartialEq)]
pub enum Runs {
    Up,
    Down,
    Aside,
    Ball,
}

pub struct Style {
    pub name: &'static str,
    pub runs: Runs,
    /// The size of its cells, and how much sooner or later they come, both of the length of
    /// that way.
    cells: [f64; 2],
    pub rise: f64,
    pub hold: f64,
    pub turn: f64,
}

const fn style(
    name: &'static str,
    runs: Runs,
    cells: [f64; 2],
    [rise, hold, turn]: [f64; 3],
) -> Style {
    Style { name, runs, cells, rise, hold, turn }
}

const EVEN: [f64; 2] = [0.0, 0.0];
/// Their place here is the number of their look.
pub const STYLES: [Style; 8] = [
    style("Hologram build-up", Runs::Up, EVEN, [RISE, HOLD, TURN]),
    style("Blueprint from side to side", Runs::Aside, EVEN, [RISE, HOLD, TURN]),
    style("Glass cubes", Runs::Up, [0.05, 0.45], [1.8, 1.3, 2.8]),
    style("Energy shield from the middle", Runs::Ball, EVEN, [1.3, 1.3, 2.4]),
    style("Falling code from the top down", Runs::Down, EVEN, [RISE, HOLD, TURN]),
    style("Faulty signal", Runs::Up, EVEN, [1.2, 1.4, 2.2]),
    style("Forged from glowing metal", Runs::Up, EVEN, [1.8, 1.3, 3.2]),
    style("Beamed in as golden dust", Runs::Up, [0.007, 0.6], [1.9, 1.2, 2.4]),
];

impl Style {
    pub fn seconds(&self) -> f64 {
        LEAVE + self.rise + self.hold + self.turn
    }

    fn way(&self, low: Point, high: Point) -> Way {
        let middle = |axis: usize| (low[axis] + high[axis]) * 0.5;
        match self.runs {
            Runs::Up => Way::Along([0.0, 1.0, 0.0]),
            Runs::Down => Way::Along([0.0, -1.0, 0.0]),
            Runs::Aside if high[0] - low[0] >= high[2] - low[2] => Way::Along([1.0, 0.0, 0.0]),
            Runs::Aside => Way::Along([0.0, 0.0, 1.0]),
            Runs::Ball => {
                Way::From([middle(0), low[1] + BALL_FOOT * (high[1] - low[1]), middle(2)])
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    Along(Point),
    /// Outwards as a ball around this.
    From(Point),
}

impl Way {
    fn along(&self, point: Point) -> f64 {
        match self {
            Way::Along(way) => way.iter().zip(point).map(|(a, b)| a * b).sum(),
            Way::From(middle) => {
                middle.iter().zip(point).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt()
            }
        }
    }
}

/// One moment of it. The numbers are places along its way: past `top` nothing is drawn yet,
/// between `real` and `top` is the scan, before `real` the model as the game has it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Scan {
    pub real: f64,
    pub top: f64,
    /// How wide the line of light is.
    pub band: f64,
    pub clock: f64,
    pub way: Way,
    pub look: usize,
    pub cell: f64,
    pub uneven: f64,
    /// 0 to 1 while the scan stands.
    pub beat: f64,
}

impl Scan {
    /// What the shaders read: `u_scan`, `u_scan_way` and `u_scan_look`.
    pub fn uniforms(&self) -> [[f32; 4]; 3] {
        let way = match self.way {
            Way::Along([x, y, z]) => [x, y, z, 0.0],
            Way::From([x, y, z]) => [x, y, z, 1.0],
        };
        let look = [self.look as f64, self.cell, self.uneven, self.beat];
        [[self.real, self.top, self.band, self.clock], way, look]
            .map(|own| own.map(|value| value as f32))
    }

    /// How far along the way *point* is.
    pub fn along(&self, point: Point) -> f64 {
        if self.cell == 0.0 {
            return self.way.along(point);
        }
        let own = point.map(|value| (value / self.cell + CELL_SHIFT).floor());
        let later = (chance(own.map(|value| value as i64)) - 0.5) * self.uneven;
        later + self.way.along(own.map(|value| (value + 0.5 - CELL_SHIFT) * self.cell))
    }

    /// Above 0 where the model is real already: there are smoke and lamps too.
    pub fn left(&self, point: Point) -> f64 {
        self.real - self.along(point)
    }
}

/// 0 to 1, the same as on the graphics card (burn_edge.hash_of).
fn chance([x, y, z]: [i64; 3]) -> f64 {
    let mixed =
        x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663) ^ z.wrapping_mul(83_492_791);
    let h = mixed as u32;
    let h = (h ^ (h >> 13)).wrapping_mul(1_540_483_477);
    f64::from((h ^ (h >> 15)) & 0xff_ffff) / 16_777_216.0
}

/// A build-up that plays.
pub struct BuildUp {
    look: usize,
    seconds: f64,
    low: Point,
    high: Point,
}

impl BuildUp {
    /// The one of `STYLES` with that *name*, of a model between those corners.
    pub fn new(name: &str, low: Point, high: Point) -> Option<BuildUp> {
        let look = STYLES.iter().position(|own| own.name == name)?;
        Some(BuildUp { look, seconds: 0.0, low, high })
    }

    pub fn style(&self) -> &'static Style {
        &STYLES[self.look]
    }

    /// Go on by so many *seconds*. None once the model is all real.
    pub fn step(&mut self, seconds: f64) -> Option<Scan> {
        self.seconds += seconds;
        self.scan()
    }

    pub fn scan(&self) -> Option<Scan> {
        self.at(self.seconds)
    }

    /// How it is so many *seconds* after it began.
    pub fn at(&self, seconds: f64) -> Option<Scan> {
        let (style, low, high) = (self.style(), self.low, self.high);
        if !(0.0..style.seconds()).contains(&seconds) {
            return None;
        }
        let way = style.way(low, high);
        let ends = (0..8).map(|corner| {
            let end = |axis: usize| if corner >> axis & 1 == 0 { low[axis] } else { high[axis] };
            way.along(std::array::from_fn(end))
        });
        let (least, last) = ends.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), end| {
            (low.min(end), high.max(end))
        });
        let first = if style.runs == Runs::Ball { 0.0 } else { least };
        let length = (last - first).max(1e-6);
        let size = length.max(0.4 * (high[0] - low[0]).max(high[2] - low[2]));
        let [cell, uneven] = style.cells.map(|share| share * size);
        let past = MARGIN * size + 0.5 * uneven + cell;
        let (foot, whole) = (first - past, length + 2.0 * past);
        let stands = seconds - LEAVE - style.rise;
        let part = |share: f64| ease(share.clamp(0.0, 1.0));
        let (real, top) = if seconds < LEAVE {
            let left = 1.0 - part(seconds / LEAVE);
            (left, left)
        } else {
            (part((stands - style.hold) / style.turn), part((seconds - LEAVE) / style.rise))
        };
        Some(Scan {
            real: foot + whole * real,
            top: foot + whole * top,
            band: BAND * size,
            clock: seconds,
            way,
            look: self.look,
            cell,
            uneven,
            beat: (stands / style.hold).clamp(0.0, 1.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOW: Point = [-4.0, 0.0, -3.0];
    const HIGH: Point = [4.0, 10.0, 3.0];

    #[test]
    fn each_goes_stands_as_a_scan_and_is_real_at_the_end() {
        for style in &STYLES {
            let mut own = BuildUp::new(style.name, LOW, HIGH).unwrap();
            let corners = [LOW, HIGH, [-4.0, 10.0, 3.0], [0.0, 3.0, 0.0]];
            let begins = own.step(0.0).unwrap();
            assert!(corners.iter().all(|&at| begins.left(at) > 0.0), "{}", style.name);
            let gone = own.step(LEAVE).unwrap();
            assert!(corners.iter().all(|&at| gone.along(at) > gone.top), "{}", style.name);
            let stands = own.step(style.rise + 0.5 * style.hold).unwrap();
            let is_scan = |at: Point| (stands.real..stands.top).contains(&stands.along(at));
            assert!(corners.iter().all(|&at| is_scan(at)), "{}", style.name);
            assert!((stands.beat - 0.5).abs() < 1e-9);
            assert!(own.step(style.seconds()).is_none());
        }
    }

    #[test]
    fn an_unknown_one_is_none() {
        assert!(BuildUp::new("nothing", LOW, HIGH).is_none());
    }

    /// The look, the second, then real, top, band, beat and how far along a point is, as
    /// app/hologram.py works them out.
    const PYTHON: [[f64; 7]; 32] = [
        [0.0, 0.3, 6.94609375, 6.94609375, 0.21999999999999997, 0.0, 4.2],
        [0.0, 1.9, -0.3, 7.841503906249998, 0.21999999999999997, 0.0, 4.2],
        [0.0, 3.3, -0.3, 10.299999999999999, 0.21999999999999997, 0.75, 4.2],
        [0.0, 4.4, 2.0930814747382818, 10.299999999999999, 0.21999999999999997, 1.0, 4.2],
        [1.0, 0.3, 1.5568749999999998, 1.5568749999999998, 0.176, 0.0, 1.3],
        [1.0, 1.9, -4.24, 2.2732031249999993, 0.176, 0.0, 1.3],
        [1.0, 3.3, -4.24, 4.24, 0.176, 0.75, 1.3],
        [1.0, 4.4, -2.325534820209375, 4.24, 0.176, 1.0, 1.3],
        [
            2.0,
            0.3,
            7.955859375000002,
            7.955859375000002,
            0.21999999999999997,
            0.0,
            2.946110608577726,
        ],
        [2.0, 1.9, -3.05, 7.639163237311386, 0.21999999999999997, 0.0, 2.946110608577726],
        [2.0, 3.3, -3.05, 13.05, 0.21999999999999997, 0.5384615384615384, 2.946110608577726],
        [2.0, 4.4, -1.6931760204081605, 13.05, 0.21999999999999997, 1.0, 2.946110608577726],
        [
            3.0,
            0.3,
            5.975255777287187,
            5.975255777287187,
            0.18925115587493777,
            0.0,
            1.9026297590440449,
        ],
        [
            3.0,
            1.9,
            -0.2580697580112788,
            8.279336732095722,
            0.18925115587493777,
            0.0,
            1.9026297590440449,
        ],
        [
            3.0,
            3.3,
            -0.2580697580112788,
            8.860395025053904,
            0.18925115587493777,
            0.923076923076923,
            1.9026297590440449,
        ],
        [
            3.0,
            4.4,
            3.171908314322272,
            8.860395025053904,
            0.18925115587493777,
            1.0,
            1.9026297590440449,
        ],
        [4.0, 0.3, -3.0539062500000007, -3.0539062500000007, 0.21999999999999997, 0.0, -4.2],
        [4.0, 1.9, -10.3, -2.158496093750003, 0.21999999999999997, 0.0, -4.2],
        [4.0, 3.3, -10.3, 0.29999999999999893, 0.21999999999999997, 0.75, -4.2],
        [4.0, 4.4, -7.90691852526172, 0.29999999999999893, 0.21999999999999997, 1.0, -4.2],
        [5.0, 0.3, 6.94609375, 6.94609375, 0.21999999999999997, 0.0, 4.2],
        [5.0, 1.9, -0.3, 10.091435185185183, 0.21999999999999997, 0.0, 4.2],
        [5.0, 3.3, -0.3, 10.299999999999999, 0.21999999999999997, 0.9285714285714287, 4.2],
        [5.0, 4.4, 4.279263711495119, 10.299999999999999, 0.21999999999999997, 1.0, 4.2],
        [6.0, 0.3, 6.94609375, 6.94609375, 0.21999999999999997, 0.0, 4.2],
        [6.0, 1.9, -0.3, 6.737585733882029, 0.21999999999999997, 0.0, 4.2],
        [6.0, 3.3, -0.3, 10.299999999999999, 0.21999999999999997, 0.5384615384615384, 4.2],
        [6.0, 4.4, 0.3954956054687511, 10.299999999999999, 0.21999999999999997, 1.0, 4.2],
        [
            7.0,
            0.3,
            8.073359374999999,
            8.073359374999999,
            0.21999999999999997,
            0.0,
            6.65467273387909,
        ],
        [
            7.0,
            1.9,
            -3.3699999999999997,
            6.965894445254408,
            0.21999999999999997,
            0.0,
            6.65467273387909,
        ],
        [
            7.0,
            3.3,
            -3.3699999999999997,
            13.37,
            0.21999999999999997,
            0.5000000000000001,
            6.65467273387909,
        ],
        [7.0, 4.4, -1.4930468749999952, 13.37, 0.21999999999999997, 1.0, 6.65467273387909],
    ];

    #[test]
    fn it_is_the_same_as_in_python() {
        for [look, seconds, rest @ ..] in PYTHON {
            let own = BuildUp { look: look as usize, seconds, low: LOW, high: HIGH };
            let scan = own.scan().unwrap();
            let found = [scan.real, scan.top, scan.band, scan.beat, scan.along([1.3, 4.2, -0.7])];
            for (a, b) in found.iter().zip(rest) {
                assert!((a - b).abs() < 1e-12, "{look} {seconds}: {a} {b}");
            }
        }
    }
}
