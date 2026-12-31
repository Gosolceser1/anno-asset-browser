//! Ground decals leave out what a model cuts out of the ground (CUT_OUT_TERRAIN: pools, pits,
//! docks). The games paint such a decal on the terrain, and there is none in the hole; here it is
//! a flat square that would hide the pool. `terrain_cutout_mask` in app/gl_viewer.py does it with
//! a picture of the holes; here the square itself is cut, without a grid.

/// A triangle of a hole, by x and z in the world.
pub type Cutout = [[f64; 2]; 3];

const LEAST: f64 = 1e-9; // of the square: a smaller piece is nothing

type Point = [f64; 2];

/// Twice the area to the left of the way from *a* over *b* to *c*.
fn left(a: Point, b: Point, c: Point) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn area(own: &[Point]) -> f64 {
    let fans = own.windows(2).skip(1).map(|side| left(own[0], side[0], side[1]));
    0.5 * fans.sum::<f64>()
}

/// What of a convex *shape* is to the left of the line from *a* to *b* (*side* 1), or to the
/// right of it (-1).
fn part(shape: &[Point], [a, b]: [Point; 2], side: f64) -> Vec<Point> {
    let mut found = Vec::with_capacity(shape.len() + 1);
    for (at, &own) in shape.iter().enumerate() {
        let next = shape[(at + 1) % shape.len()];
        let (here, there) = (side * left(a, b, own), side * left(a, b, next));
        if here >= 0.0 {
            found.push(own);
        }
        if here * there < 0.0 {
            let share = here / (here - there);
            found.push([0, 1].map(|axis| own[axis] + share * (next[axis] - own[axis])));
        }
    }
    found
}

/// The *shapes*, each convex and turned to the left, without that triangle.
fn without(shapes: Vec<Vec<Point>>, hole: [Point; 3]) -> Vec<Vec<Point>> {
    let [a, b, c] = hole;
    let turned = left(a, b, c);
    if turned.abs() < LEAST {
        return shapes; // it stands upright, or is nothing
    }
    let hole = if turned > 0.0 { hole } else { [a, c, b] };
    let sides = [[hole[0], hole[1]], [hole[1], hole[2]], [hole[2], hole[0]]];
    let mut found = Vec::with_capacity(shapes.len() + 3);
    for shape in shapes {
        let (mut rest, mut kept) = (shape.clone(), Vec::new());
        for side in sides {
            // What is on the wrong side of one side of the triangle is out of it.
            let own = part(&rest, side, -1.0);
            if area(&own) > LEAST {
                kept.push(own);
            }
            rest = part(&rest, side, 1.0);
        }
        if area(&rest) > LEAST { found.extend(kept) } else { found.push(shape) }
    }
    found
}

/// The triangles that are left of the square from -1 to 1 along x and z, which *matrix* puts into
/// the world, when the *holes* are cut out of it; None: none of them touches it. *side*: -1 where
/// the holes have x turned round.
pub fn left_of(matrix: &[f64; 16], side: f64, holes: &[Cutout]) -> Option<Vec<[Point; 3]>> {
    let seat = Seat::of(matrix, side).filter(|_| !holes.is_empty())?;
    let whole = vec![WHOLE.to_vec()];
    let cut = |own: &Cutout| own.map(|at| seat.inside(at));
    let found = holes.iter().fold(whole.clone(), |found, own| without(found, cut(own)));
    if found == whole {
        return None;
    }
    Some(found.iter().flat_map(|own| fan(own)).collect())
}

/// The triangles of the same square that belong into the *holes*: `left_of` has taken them out. What lies in *others* too
/// is left to those.
pub fn inside(
    matrix: &[f64; 16],
    side: f64,
    holes: &[Cutout],
    others: &[Cutout],
) -> Vec<[Point; 3]> {
    let Some(own) = Seat::of(matrix, side) else { return Vec::new() };
    let mut found = Vec::new();
    for hole in holes {
        let [a, b, c] = hole.map(|at| own.inside(at));
        let turned = left(a, b, c);
        if turned.abs() < LEAST {
            continue; // it stands upright, or is nothing
        }
        let mut shape = if turned > 0.0 { vec![a, b, c] } else { vec![a, c, b] };
        for at in 0..WHOLE.len() {
            shape = part(&shape, [WHOLE[at], WHOLE[(at + 1) % WHOLE.len()]], 1.0);
        }
        if shape.len() > 2 && area(&shape) > LEAST {
            let cut = |other: &Cutout| other.map(|at| own.inside(at));
            let rest = others.iter().fold(vec![shape], |found, other| without(found, cut(other)));
            found.extend(rest.iter().flat_map(|own| fan(own)));
        }
    }
    found
}

fn fan(own: &[Point]) -> Vec<[Point; 3]> {
    own.windows(2).skip(1).map(|side| [own[0], side[0], side[1]]).collect()
}

const WHOLE: [Point; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

/// Where the square lies.
struct Seat<'a> {
    matrix: &'a [f64; 16],
    side: f64,
    size: f64,
}

impl<'a> Seat<'a> {
    fn of(matrix: &'a [f64; 16], side: f64) -> Option<Self> {
        let size = matrix[0] * matrix[10] - matrix[2] * matrix[8];
        (size.abs() >= LEAST).then_some(Self { matrix, side, size })
    }

    /// A place of the world in the square.
    fn inside(&self, [x, z]: Point) -> Point {
        let own = self.matrix;
        let (x, z) = (self.side * x - own[12], z - own[14]);
        [(x * own[10] - z * own[8]) / self.size, (z * own[0] - x * own[2]) / self.size]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: [f64; 16] =
        [2.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 10.0, 0.0, 0.0, 1.0];

    fn size(own: &[[Point; 3]]) -> f64 {
        own.iter().map(|own| area(own)).sum()
    }

    #[test]
    fn a_pool_leaves_a_hole() {
        // A square of 2 x 2 in the middle of one of 4 x 4, as two triangles; x is turned round.
        let corners = [[-9.0, -1.0], [-11.0, -1.0], [-11.0, 1.0], [-9.0, 1.0]];
        let holes = [[corners[0], corners[1], corners[2]], [corners[0], corners[3], corners[2]]];
        let own = left_of(&HERE, -1.0, &holes).unwrap();
        assert!((size(&own) - 3.0).abs() < 1e-9);
        let middle = own.iter().map(|own| [0, 1].map(|at| own.iter().map(|p| p[at]).sum::<f64>()));
        assert!(middle.into_iter().all(|own| own.iter().any(|own| own.abs() / 3.0 > 0.5)));
        assert!((size(&inside(&HERE, -1.0, &holes, &[])) - 1.0).abs() < 1e-9); // the rest of the 4
        assert!(left_of(&HERE, 1.0, &holes).is_none()); // they are somewhere else
        assert!(inside(&HERE, 1.0, &holes, &[]).is_empty());
        assert!(left_of(&HERE, 1.0, &[]).is_none());
    }

    #[test]
    fn what_two_holes_share_belongs_to_one() {
        let square = |x: f64| {
            let corners = [[x, -1.0], [x + 2.0, -1.0], [x + 2.0, 1.0], [x, 1.0]];
            [[corners[0], corners[1], corners[2]], [corners[0], corners[2], corners[3]]]
        };
        // Each is a quarter of the whole; they share half of that.
        let (own, other) = (square(9.0), square(10.0));
        assert!((size(&inside(&HERE, 1.0, &own, &[])) - 1.0).abs() < 1e-9);
        assert!((size(&inside(&HERE, 1.0, &own, &other)) - 0.5).abs() < 1e-9);
        assert!(inside(&HERE, 1.0, &own, &own).is_empty());
    }

    #[test]
    fn nothing_is_left_under_a_large_hole() {
        let hole = [[-90.0, -90.0], [90.0, -90.0], [10.0, 90.0]];
        assert_eq!(left_of(&HERE, 1.0, &[hole]), Some(Vec::new()));
    }
}
