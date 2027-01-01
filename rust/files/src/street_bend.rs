//! The bend of a street of Anno 117: straight pieces that the graphics card lays along a curve. The rules are the game's own
//! shader, `SplineWorldMatrix` of data/shaders/include/functions_spline.fxh, read on 2026-12-31:
//! - the curve goes from S to E with the node C between them: at t, 0 to 1, p1 = S + (C - S) t, p2 = C + (E - C) t and the
//!   place is p1 + (p2 - p1) t; the piece looks along p2 - p1;
//! - its length L = (|S - C| + |E - C|) k, where k goes by the cosine c of the angle between S - C and E - C: `SplineLength` and
//!   `BezierCurveLengthAdjustmentFactor`. The numbers are read from the file;
//! - a corner of the mesh with the place z along its piece lies at t = (n u + z) / L * (L / s), where the piece begins n
//!   steps of u metres from S (SPLINE_SMALLEST_UNIT) and s is where the last piece ends. So the row ends exactly in E.
//!
//! The program chooses the pieces for the same L (0x1423d4da9 multiplies |S - C| + |E - C| with a factor by the angle) and
//! hands n over for each (0x1423d5358). INFERRED: its factor, which protected code gives, is the k of the shader. With another
//! one the row would not end at the end of the curve.
//! NOT here: the arch of a bridge, for a street of a scene lies flat.
use crate::game::Game;

const FILE: &str = "data/shaders/include/functions_spline.fxh";
const LENGTHS: &str = "float BezierCurveLengthAdjustmentFactor";
const UNIT: &str = "#define SPLINE_SMALLEST_UNIT";

/// What the shader says of the length of a curve.
#[derive(Clone, Debug, PartialEq)]
pub struct Lengths {
    /// How far the cosine may be from that of a straight line, and from that of a right angle.
    straight: f64,
    right: f64,
    /// The factors: straight on, a right angle, wider than one, narrower.
    factors: [f64; 4],
    unit: f64,
}

/// The first number in a text.
fn number(text: &str) -> Option<f64> {
    let from = text.find(|own: char| own.is_ascii_digit())?;
    let own = &text[from..];
    own[..own.find(|own: char| !own.is_ascii_digit() && own != '.').unwrap_or(own.len())]
        .parse()
        .ok()
}

impl Lengths {
    pub fn read(game: &Game) -> Option<Self> {
        Self::of(&String::from_utf8_lossy(&game.bytes(FILE).ok()?))
    }

    fn of(text: &str) -> Option<Self> {
        let unit = number(&text[text.find(UNIT)? + UNIT.len()..])?;
        let own = &text[text.find(LENGTHS)?..];
        let own = &own[..own.find("\n}")?];
        let factors: Option<Vec<f64>> = own.split("return").skip(1).map(number).collect();
        let after = |mark: &str| number(&own[own.find(mark)? + mark.len()..]);
        Some(Self {
            straight: after(">= 1.0 -")?,
            right: after("abs(angle) <=")?,
            factors: factors?.try_into().ok()?,
            unit,
        })
    }

    /// How long the game takes the curve from *start* over *knot* to *end* to be.
    pub fn long(&self, start: [f64; 2], knot: [f64; 2], end: [f64; 2]) -> f64 {
        let arm = |to: [f64; 2]| [to[0] - knot[0], to[1] - knot[1]];
        let (a, b) = (arm(start), arm(end));
        let (long, other) = (a[0].hypot(a[1]), b[0].hypot(b[1]));
        let cosine = (a[0] * b[0] + a[1] * b[1]) / (long * other);
        let factor = if cosine.abs() >= 1.0 - self.straight {
            self.factors[0]
        } else if cosine.abs() <= self.right {
            self.factors[1]
        } else if cosine < 0.0 {
            self.factors[2]
        } else {
            self.factors[3]
        };
        (long + other) * factor
    }

    /// So many metres in whole steps towards none, as the program cuts what it moves a row by.
    fn cut(&self, metres: f64) -> f64 {
        (metres / self.unit).trunc() * self.unit
    }

    /// Where a piece begins that comes after so many metres.
    pub fn step(&self, metres: f64) -> f64 {
        // Sums of the game's small numbers are a little off.
        (metres / self.unit + 1e-4).floor() * self.unit
    }
}

/// The pieces between two nodes fill their link to the end (the end of 0x14248bc10, read 2026-12-31). The program lays them
/// on a curve too, a straight one, and writes its scale at 0x14248c3cd and 0x14248c404. L: from node to node; a and b: what
/// the pieces of the two nodes take, 0 for one with the least width w; e: where the last piece ends; n: how many of the two
/// have the least width:
/// - scale = (L - a - b) / (e - a), and with n > 0 times (L - a - b) / (n w + L - a - b);
/// - each piece begins at its place + (w if the first node has the least width) + (a / scale - a), in whole steps
///   (0x14248c463), and the shader takes all of it times the scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stretch {
    pub scale: f64,
    more: f64,
}

impl Stretch {
    /// *free*: from a to L - b. *are_least*: whether the first and the second node have the least width.
    pub fn of(
        lengths: &Lengths,
        [first, last]: [f64; 2],
        end: f64,
        (are_least, least): ([bool; 2], f64),
    ) -> Self {
        let free = last - first;
        let many = f64::from(u8::from(are_least[0]) + u8::from(are_least[1]));
        let scale = free / (end - first) * (free / (many * least + free));
        let begins = if are_least[0] { least } else { 0.0 };
        Self { scale, more: begins + lengths.cut(first / scale - first) }
    }

    /// How far from the first node the piece begins that was put at *at*.
    pub fn at(&self, lengths: &Lengths, at: f64) -> f64 {
        (lengths.step(at) + self.more) * self.scale
    }
}

/// The curve that the mesh of one piece is laid along; x and z in tiles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bend {
    pub start: [f64; 2],
    pub knot: [f64; 2],
    pub end: [f64; 2],
    /// Where the piece begins, in metres from the start.
    pub begins: f64,
    /// Where the last piece of the row ends, in the same.
    pub whole: f64,
    /// How high above the ground all of it lies.
    pub high: f64,
}

impl Bend {
    /// The same curve, moved.
    pub fn moved(&self, [x, z]: [f64; 2]) -> Self {
        let to = |own: [f64; 2]| [own[0] + x, own[1] + z];
        Self { start: to(self.start), knot: to(self.knot), end: to(self.end), ..*self }
    }

    /// The place on the curve that lies *z* metres along the piece, and the direction there, of length 1.
    fn at(&self, z: f64) -> ([f64; 2], [f64; 2]) {
        let t = (self.begins + z) / self.whole;
        let between = |a: [f64; 2], b: [f64; 2]| [0, 1].map(|own| a[own] + (b[own] - a[own]) * t);
        let (first, second) = (between(self.start, self.knot), between(self.knot, self.end));
        let way = [second[0] - first[0], second[1] - first[1]];
        let long = way[0].hypot(way[1]);
        (between(first, second), way.map(|own| own / long))
    }

    /// Where a place of the piece lies.
    pub fn place(&self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let (at, way) = self.at(z);
        [at[0] + x * way[1], y + self.high, at[1] - x * way[0]]
    }

    /// The direction that one of the piece has at the place *z* along it.
    pub fn turned(&self, [x, y, z]: [f64; 3], along: f64) -> [f64; 3] {
        let way = self.at(along).1;
        [x * way[1] + z * way[0], y, z * way[1] - x * way[0]]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "#define SPLINE_SMALLEST_UNIT 0.01f\r
float BezierCurveLengthAdjustmentFactor(float3 a, uint curveType)\r
{\r
	const float angle = dot(vS, vE);\r
	// if angle is 0deg / 180deg\r
	if (abs(angle) >= 1.0 - 0.0001)\r
	{\r
		return 1.0;\r
	}\r
	else if (abs(angle) <= 0.001)\r
	{\r
		return 0.8;\r
	}\r
	else if (angle < 0.0)\r
	{\r
		return 0.94;\r
	}\r
	else\r
	{\r
		return 0.625;\r
	}\r
}\r
float Other() { return 7.0; }";

    fn near(a: &[f64], b: &[f64]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9)
    }

    #[test]
    fn a_curve_is_as_long_as_the_shader_says() {
        let own = Lengths::of(TEXT).unwrap();
        assert_eq!((own.straight, own.right, own.unit), (0.0001, 0.001, 0.01));
        let long = |end: [f64; 2]| own.long([-1.0, 0.0], [0.0, 0.0], end);
        assert_eq!([long([1.0, 0.0]), long([0.0, 1.0])], [2.0, 1.6]);
        assert!(near(
            &[long([3.0, 3.0]), long([-3.0, 3.0])],
            &[(1.0 + 18.0_f64.sqrt()) * 0.94, (1.0 + 18.0_f64.sqrt()) * 0.625,]
        ));
        assert!(near(&[own.step(0.57), own.step(0.578)], &[0.57, 0.57]));
    }

    #[test]
    fn a_link_is_filled_to_its_end() {
        let all = Lengths::of(TEXT).unwrap();
        // Pieces of 1.4 on a link from 0.5 to 1.96: the last one ends where the next node begins, up to a step.
        let own = Stretch::of(&all, [0.5, 1.96], 1.9, ([false; 2], 0.1));
        assert!(near(&[own.scale], &[1.46 / 1.4]));
        assert!((own.at(&all, 0.5) - 0.5).abs() < 0.011);
        assert!((own.at(&all, 1.9) - 1.96).abs() < 0.011);
        // Two nodes with the least width: the same is kept free at both ends, a little less of it.
        let own = Stretch::of(&all, [0.0, 2.0], 2.0, ([true; 2], 0.1));
        assert!(near(&[own.scale, own.at(&all, 0.0)], &[2.0 / 2.2, 0.2 / 2.2]));
        assert!(near(&[own.at(&all, 2.0)], &[2.0 - 0.2 / 2.2]));
    }

    #[test]
    fn a_row_begins_and_ends_on_its_links() {
        let own = Bend {
            start: [-1.0, 0.0],
            knot: [0.0, 0.0],
            end: [0.0, 1.0],
            begins: 0.0,
            whole: 1.5,
            high: 0.0,
        };
        // Half a tile to each side, square to the link that it comes from and to the one that it goes to.
        assert!(near(&own.place([0.5, 0.0, 0.0]), &[-1.0, 0.0, -0.5]));
        assert!(near(&own.place([-0.5, 0.2, 0.0]), &[-1.0, 0.2, 0.5]));
        let last = Bend { begins: 1.0, ..own };
        assert!(near(&last.place([0.5, 0.0, 0.5]), &[0.5, 0.0, 1.0]));
        assert!(near(&last.turned([0.0, 0.0, 1.0], 0.5), &[0.0, 0.0, 1.0]));
        assert!(near(&last.turned([1.0, 0.0, 0.0], 0.5), &[1.0, 0.0, 0.0]));
        // The next piece begins where the one before ends.
        assert!(near(&own.place([0.3, 0.0, 1.0]), &last.place([0.3, 0.0, 0.0])));
    }
}
