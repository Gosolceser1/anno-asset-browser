//! Boxes and points as they are in the picture (`on_screen` and `seen` of
//! app/exploded_labels.py).
pub type Point = [f64; 3];
/// In pixels, from the upper left.
pub type Spot = [f64; 2];

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub low: Point,
    pub high: Point,
}

impl Bounds {
    const NOTHING: Bounds = Bounds { low: [f64::INFINITY; 3], high: [f64::NEG_INFINITY; 3] };

    pub fn of(own: &[f64; 6]) -> Bounds {
        let [a, b, c, d, e, f] = *own;
        Bounds { low: [a, b, c], high: [d, e, f] }
    }

    pub fn at(&self, way: Point) -> Bounds {
        let moved = |point: Point| std::array::from_fn(|axis| point[axis] + way[axis]);
        Bounds { low: moved(self.low), high: moved(self.high) }
    }

    pub fn around(boxes: impl Iterator<Item = Bounds>) -> Option<Bounds> {
        let whole = boxes.fold(Bounds::NOTHING, |whole, own| Bounds {
            low: std::array::from_fn(|axis| whole.low[axis].min(own.low[axis])),
            high: std::array::from_fn(|axis| whole.high[axis].max(own.high[axis])),
        });
        (whole != Bounds::NOTHING).then_some(whole)
    }

    pub fn middle(&self) -> Point {
        std::array::from_fn(|axis| (self.low[axis] + self.high[axis]) * 0.5)
    }

    pub fn diagonal(&self) -> f64 {
        distance(self.low, self.high)
    }

    /// The middles of the four upright sides.
    pub fn sides(&self) -> [Point; 4] {
        let ([x, y, z], low, high) = (self.middle(), self.low, self.high);
        [[low[0], y, z], [high[0], y, z], [x, y, low[2]], [x, y, high[2]]]
    }

    fn corners(&self) -> [Point; 8] {
        std::array::from_fn(|number| {
            std::array::from_fn(|axis| match number >> (2 - axis) & 1 {
                0 => self.low[axis],
                _ => self.high[axis],
            })
        })
    }
}

pub fn distance(one: Point, two: Point) -> f64 {
    one.iter().zip(two).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt()
}

/// The sum as Python has it, with what the rounding of each step lost.
fn sum(values: impl Iterator<Item = f64>) -> f64 {
    let (whole, lost) = values.fold((0.0_f64, 0.0), |(whole, lost), value| {
        let next = whole + value;
        let rest =
            if whole.abs() >= value.abs() { whole - next + value } else { value - next + whole };
        (next, lost + rest)
    });
    whole + lost
}

/// The camera of one picture; both matrices column by column.
#[derive(Clone, Copy)]
pub struct Camera {
    projection: [f64; 16],
    view: [f64; 16],
    /// The first, second and fourth row of both together.
    rows: [[f64; 4]; 3],
    wide: f64,
    high: f64,
}

impl Camera {
    pub fn new(projection: [f64; 16], view: [f64; 16], wide: f64, high: f64) -> Camera {
        let at = |axis: usize, column: usize| match (axis, column) {
            (3, 3) => 1.0,
            (3, _) => 0.0,
            _ => view[axis + 4 * column],
        };
        let rows = [0, 1, 3].map(|row| {
            std::array::from_fn(|column| {
                sum((0..4).map(|axis| projection[row + 4 * axis] * at(axis, column)))
            })
        });
        Camera { projection, view, rows, wide, high }
    }

    /// Where *point* is in the picture, None behind the camera.
    fn spot(&self, point: Point) -> Option<Spot> {
        let [x, y, z] = point;
        let [across, down, size] = self.rows.map(|[a, b, c, d]| a * x + b * y + c * z + d);
        let spot = [(0.5 + 0.5 * across / size) * self.wide, (0.5 - 0.5 * down / size) * self.high];
        (size > 0.0).then_some(spot)
    }

    /// *point* moved so far that it is *way* pixels further right and down in the picture.
    pub fn moved(&self, point: Point, way: Spot) -> Point {
        let (projection, view) = (&self.projection, &self.view);
        let depth = sum((0..3).map(|axis| view[2 + 4 * axis] * point[axis])) + view[14];
        // The fourth of the projected values: the depth, or 1 without perspective.
        let size = projection[11] * depth + projection[15];
        let pixel = 2.0 * size / (projection[5] * self.high);
        std::array::from_fn(|axis| {
            point[axis] + (view[4 * axis] * way[0] - view[1 + 4 * axis] * way[1]) * pixel
        })
    }

    /// None when some of *own* is behind the camera.
    pub fn seen(&self, own: &Bounds) -> Option<Seen> {
        let mut corners = [[0.0; 2]; 8];
        for (spot, corner) in corners.iter_mut().zip(own.corners()) {
            *spot = self.spot(corner)?;
        }
        let mut sides = [([0.0; 2], 0); 4];
        for ((number, side), spot) in own.sides().into_iter().enumerate().zip(&mut sides) {
            *spot = (self.spot(side)?, number);
        }
        sides.sort_by(|one, two| before(one.0, two.0));
        let ends = |axis: usize| {
            corners.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], spot| {
                [low.min(spot[axis]), high.max(spot[axis])]
            })
        };
        let first = |(spot, _): ([f64; 2], usize)| {
            let same = sides.iter().filter(|own| own.0 == spot).map(|own| own.1);
            (spot, same.min().unwrap_or(0))
        };
        Some(Seen {
            middle: self.spot(own.middle())?,
            left: first(sides[0]),
            right: first(sides[3]),
            across: ends(0),
            down: ends(1),
            corners,
        })
    }
}

pub fn before(one: Spot, two: Spot) -> std::cmp::Ordering {
    one[0].total_cmp(&two[0]).then(one[1].total_cmp(&two[1]))
}

/// A box in the picture.
#[derive(Clone, Copy)]
pub struct Seen {
    pub middle: Spot,
    /// The outermost of its upright sides, and which of `Bounds::sides` that is.
    pub left: (Spot, usize),
    pub right: (Spot, usize),
    pub across: [f64; 2],
    pub down: [f64; 2],
    pub corners: [Spot; 8],
}
