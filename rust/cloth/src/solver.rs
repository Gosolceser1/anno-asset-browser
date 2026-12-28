//! One cloth and its step, as both games do it (Anno1800.exe 0x141c850e0, the analysed Anno117.exe
//! 0x14230fae0): Verlet with gravity and the wind along the normal (0x141c830a0, 0x14230dc40), a tether
//! to the nearest pin, some passes over the edges (0x141cf0d80 and 0x141c83590, 0x14a2d7480), pins back
//! to rest, out of what it hangs on. What is a game's own comes in (`moving`).
use anno_files::cloth::Tears;

pub type Point = [f64; 3];

/// What a cloth is made of; it never changes.
#[derive(Clone)]
pub struct Mesh {
    pub rest: Vec<Point>,
    pub edges: Vec<[u32; 2]>,
    /// The square of the length each edge has at rest.
    pub squares: Vec<f64>,
    pub faces: Vec<[u32; 3]>,
    pub pinned: Vec<u32>,
    /// The damage that each of these stands; empty: none tears.
    pub tears: Vec<u8>,
    /// Per particle its nearest pin, and how long the way there is (infinite without one).
    pub anchors: Vec<u32>,
    pub paths: Vec<f64>,
    pub colliders: Vec<Collider>,
    /// How many vertices are drawn, which the residual is shared by.
    pub vertices: f64,
    pub half: f64,
    pub slack: f64,
}

/// How something is carried off, in the space of the particles: where the three axes go, and by how much it is moved.
pub type Carry = [Point; 4];

/// What a cloth hangs on (cloth_colliders.Collider).
#[derive(Clone)]
pub struct Collider {
    pub(crate) form: Form,
    pub(crate) radius: f64,
    pub(crate) clear: f64,
}

#[derive(Clone)]
pub(crate) enum Form {
    Plane { up: Point, height: f64 },
    Sphere { centre: Point },
    Cylinder { start: Point, way: Point, whole: f64 },
    Box { centre: Point, axes: [Point; 3], reaches: Point },
}

/// Numbers of a collider: its kind, radius and clear, and what the kind needs.
pub const ROW: usize = 18;

/// What one step is given.
#[repr(C)]
pub struct Step {
    /// What gravity adds in this step, and the wind.
    pub fall: Point,
    pub wind: Point,
    pub seconds: f64,
    /// The share of a correction that is taken.
    pub weight: f64,
    pub passes: u32,
}

/// Where a cloth is shown: a 4x4 column by column, and the rows that turn its normals.
#[repr(C)]
pub struct Place {
    matrix: [f64; 16],
    normals: [Point; 3],
}

#[derive(Clone)]
pub struct Cloth {
    mesh: Mesh,
    pub now: Vec<Point>,
    before: Vec<Point>,
    pub normals: Vec<Point>,
    free: Vec<f64>,
    moves: Vec<Point>,
    shown: Vec<[f32; 6]>,
    pub residual: f64,
    /// `Mesh::colliders` where they are now, once they are elsewhere.
    away: Vec<Collider>,
}

pub(crate) fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn times(a: Point, share: f64) -> Point {
    [a[0] * share, a[1] * share, a[2] * share]
}

pub(crate) fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: Point, b: Point) -> Point {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

impl Collider {
    pub fn of(row: &[f64; ROW]) -> Option<Self> {
        let [kind, radius, clear, ref own @ ..] = *row;
        let point = |at: usize| [own[at], own[at + 1], own[at + 2]];
        let form = match kind as u32 {
            0 => Form::Plane { up: point(0), height: own[3] },
            1 => Form::Sphere { centre: point(0) },
            2 => Form::Cylinder { start: point(0), way: point(3), whole: own[6] },
            3 => Form::Box {
                centre: point(0),
                axes: [point(3), point(6), point(9)],
                reaches: point(12),
            },
            _ => return None,
        };
        Some(Self { form, radius, clear })
    }

    /// Its middle; None: a plane, which is everywhere.
    pub(crate) fn middle(&self) -> Option<Point> {
        match &self.form {
            Form::Plane { .. } => None,
            Form::Sphere { centre } | Form::Box { centre, .. } => Some(*centre),
            Form::Cylinder { start, way, .. } => Some(add(*start, times(*way, 0.5))),
        }
    }

    /// The same, carried off like that.
    fn carried(&self, carry: &Carry) -> Self {
        let turned = |[x, y, z]: Point| {
            add(add(times(carry[0], x), times(carry[1], y)), times(carry[2], z))
        };
        let goes = |own: Point| add(turned(own), carry[3]);
        let form = match &self.form {
            Form::Plane { up, height } => {
                let to = turned(*up);
                Form::Plane { up: to, height: dot(to, goes(times(*up, *height))) }
            }
            Form::Sphere { centre } => Form::Sphere { centre: goes(*centre) },
            Form::Cylinder { start, way, whole } => {
                Form::Cylinder { start: goes(*start), way: turned(*way), whole: *whole }
            }
            Form::Box { centre, axes, reaches } => {
                Form::Box { centre: goes(*centre), axes: axes.map(turned), reaches: *reaches }
            }
        };
        Self { form, ..*self }
    }

    /// Where a particle at *p* goes; None when it may stay.
    fn pushed(&self, p: Point) -> Option<Point> {
        let nearest = match &self.form {
            Form::Plane { up, height } => {
                let above = dot(p, *up);
                return (above < *height).then(|| add(p, times(*up, height - above - self.clear)));
            }
            Form::Sphere { centre } => *centre,
            Form::Cylinder { start, way, whole } => {
                let share = dot(sub(p, *start), *way);
                let share = if share <= 0.0 {
                    0.0
                } else if share >= *whole {
                    1.0
                } else {
                    share / whole
                };
                add(*start, times(*way, share))
            }
            Form::Box { centre, axes, reaches } => {
                let away = sub(p, *centre);
                axes.iter().zip(reaches).fold(*centre, |at, (axis, &reach)| {
                    let share = dot(away, *axis);
                    // As Python's min and max: what is no number counts as the reach.
                    let share = if share < reach { share } else { reach };
                    add(at, times(*axis, if share > -reach { share } else { -reach }))
                })
            }
        };
        let away = sub(p, nearest);
        let square = dot(away, away);
        // The viewer's: what is inside a box has a distance of nothing and stays. The games divide by it (1800:
        // 0x141c86752) and begin a cloth without numbers anew (0x141c852db); their rounding seldom gives nothing.
        (square > 0.0 && square < self.radius * self.radius)
            .then(|| add(nearest, times(away, self.radius / square.sqrt() + self.clear)))
    }
}

impl Cloth {
    /// None when the lists do not fit together.
    pub fn of(mesh: Mesh) -> Option<Self> {
        let count = mesh.rest.len();
        let there = |&number: &u32| (number as usize) < count;
        let fits = mesh.edges.len() == mesh.squares.len()
            && mesh.anchors.len() == count
            && mesh.paths.len() == count
            && mesh.edges.as_flattened().iter().all(there)
            && mesh.faces.as_flattened().iter().all(there)
            && mesh.pinned.iter().all(there)
            && mesh.anchors.iter().all(there);
        if !fits {
            return None;
        }
        let mut free = vec![1.0; count];
        for &index in &mesh.pinned {
            free[index as usize] = 0.0;
        }
        let mut made = Self {
            now: Vec::new(),
            before: Vec::new(),
            normals: vec![[0.0; 3]; count],
            free,
            moves: vec![[0.0; 3]; count],
            shown: Vec::new(),
            residual: 0.0,
            away: Vec::new(),
            mesh,
        };
        made.reset();
        Some(made)
    }

    pub fn reset(&mut self) {
        self.now.clone_from(&self.mesh.rest);
        self.before.clone_from(&self.mesh.rest);
        self.residual = 0.0;
        self.face();
    }

    /// Go on from where *other* is, the same cloth with fewer or more particles, of which these are the first or more.
    /// More of them have been put halfway in *now*, and stand still for the moment (0x141c85190, 0x142310cd4).
    pub(crate) fn takes_over(&mut self, other: &Self, now: &[Point], normals: &[Point]) {
        let count = self.now.len();
        self.now.copy_from_slice(&now[..count]);
        self.before.copy_from_slice(&now[..count]);
        let known = count.min(other.before.len());
        self.before[..known].copy_from_slice(&other.before[..known]);
        self.normals.copy_from_slice(&normals[..count]);
        self.residual = other.residual;
        for &index in self.mesh.pinned.iter().filter(|own| (**own as usize) < known) {
            self.free[index as usize] = other.free[index as usize];
        }
    }

    /// Go so large a *share* of the way back to how it was made: the viewer's, for what has landed.
    pub fn settles(&mut self, share: f64) {
        for ((p, q), rest) in self.now.iter_mut().zip(&mut self.before).zip(&self.mesh.rest) {
            *p = add(*p, times(sub(*rest, *p), share));
            *q = *p;
        }
        self.clears();
    }

    /// That *share* of what is left of its way home is over: the pins that were torn off hold again by
    /// as much, or it would fall once more.
    pub fn mends(&mut self, share: f64) {
        for &index in &self.mesh.pinned {
            self.free[index as usize] *= 1.0 - share;
        }
        self.settles(share);
    }

    /// What it hangs on is carried off so, each in its order, as seen from the cloth; None: it is at its place.
    pub fn carries(&mut self, all: &[Option<Carry>]) {
        self.away.clear();
        if all.iter().any(Option::is_some) {
            let each = self.mesh.colliders.iter().enumerate();
            let each = each.map(|(at, own)| match all.get(at).and_then(Option::as_ref) {
                Some(carry) => own.carried(carry),
                None => own.clone(),
            });
            self.away.extend(each);
        }
    }

    /// The middle of each shape that it hangs on, at rest.
    pub fn hangs_on(&self) -> Vec<Option<Point>> {
        self.mesh.colliders.iter().map(Collider::middle).collect()
    }

    /// Out of what it hangs on.
    fn clears(&mut self) {
        let all = if self.away.is_empty() { &self.mesh.colliders } else { &self.away };
        for collider in all {
            for (p, q) in self.now.iter_mut().zip(&mut self.before) {
                if let Some(to) = collider.pushed(*p) {
                    (*p, *q) = (to, to);
                }
            }
        }
    }

    /// Free the pins that do not stand that *damage*; the others hold a little more again.
    pub fn torn(&mut self, damage: u8, rule: &Tears) {
        for (&index, &stands) in self.mesh.pinned.iter().zip(&self.mesh.tears) {
            let free = &mut self.free[index as usize];
            let holds = (1.0 - *free) * rule.grows + rule.adds;
            *free = if damage > stands { 1.0 } else { 1.0 - holds.min(1.0) };
        }
    }

    pub fn step(&mut self, step: &Step) {
        self.swing(step);
        self.tether();
        self.relax(step);
        for &index in &self.mesh.pinned {
            let (rest, p) = (self.mesh.rest[index as usize], &mut self.now[index as usize]);
            *p = add(*p, times(sub(rest, *p), 1.0 - self.free[index as usize]));
        }
        self.clears();
        self.face();
    }

    fn swing(&mut self, step: &Step) {
        let bodies = self.now.iter_mut().zip(&mut self.before);
        for ((p, q), (n, free)) in bodies.zip(self.normals.iter().zip(&self.free)) {
            let push = dot(*n, step.wind) * step.seconds;
            let forces = times(add(step.fall, times(*n, push)), *free);
            let to = add(add(*p, sub(*p, *q)), forces);
            *q = *p;
            *p = to;
        }
    }

    fn tether(&mut self) {
        let ways = self.mesh.anchors.iter().zip(&self.mesh.paths);
        for (index, (&anchor, &path)) in ways.enumerate() {
            if path == f64::INFINITY {
                continue;
            }
            let p = self.now[index];
            let way = sub(self.now[anchor as usize], p);
            let length = dot(way, way).sqrt();
            let over = length - self.mesh.slack * path;
            if over > 0.0 && length > 0.0 {
                self.now[index] = add(p, times(way, over / length));
            }
        }
    }

    fn relax(&mut self, step: &Step) {
        if self.mesh.edges.is_empty() {
            return;
        }
        let half = self.mesh.half;
        let mut squares = 0.0;
        for _ in 0..step.passes {
            self.moves.fill([0.0; 3]);
            squares = 0.0;
            for (&[a, b], &rest) in self.mesh.edges.iter().zip(&self.mesh.squares) {
                let (a, b) = (a as usize, b as usize);
                let way = sub(self.now[b], self.now[a]);
                let share = (half - rest / (dot(way, way) + rest)) * half;
                squares += share * share;
                let way = times(way, share);
                self.moves[a] = add(self.moves[a], way);
                self.moves[b] = sub(self.moves[b], way);
            }
            for (p, d) in self.now.iter_mut().zip(&self.moves) {
                *p = add(*p, times(*d, step.weight));
            }
        }
        self.residual = (squares / self.mesh.vertices).sqrt();
    }

    /// The normals of the faces summed per particle, each of length one.
    fn face(&mut self) {
        self.normals.fill([0.0; 3]);
        for face in &self.mesh.faces {
            let [a, b, c] = face.map(|index| self.now[index as usize]);
            let n = cross(sub(b, a), sub(c, a));
            let length = dot(n, n).sqrt();
            // A length that is no number is not left out: it spreads, and the step is noticed.
            if length <= 0.0 {
                continue;
            }
            let n = n.map(|value| value / length);
            for &index in face {
                let sum = &mut self.normals[index as usize];
                *sum = add(*sum, n);
            }
        }
        for n in &mut self.normals {
            let length = dot(*n, *n).sqrt();
            *n = if length > 0.0 { n.map(|value| value / length) } else { [0.0; 3] };
        }
    }

    /// Write the position and the normal of each of *corners* into *data*, in which a corner
    /// has *stride* numbers: the position first, the normal behind it and the two of its uv. A
    /// corner is the number of a particle, or that and all particles for its normal turned
    /// round. None when something does not fit.
    pub fn show(
        &mut self,
        place: Option<&Place>,
        corners: &[u32],
        stride: usize,
        data: &mut [f32],
    ) -> Option<()> {
        if stride < 8 || data.len() < corners.len().checked_mul(stride)? {
            return None;
        }
        self.shown.clear();
        self.shown.extend(self.now.iter().zip(&self.normals).map(|(p, n)| {
            let (p, n) = place.map_or((*p, *n), |place| place.of(*p, *n));
            [p[0], p[1], p[2], n[0], n[1], n[2]].map(|value| value as f32)
        }));
        let count = self.shown.len();
        for (&corner, own) in corners.iter().zip(data.chunks_exact_mut(stride)) {
            let corner = corner as usize;
            let turned = corner >= count;
            let from = self.shown.get(if turned { corner - count } else { corner })?;
            own[..3].copy_from_slice(&from[..3]);
            for (to, value) in own[5..8].iter_mut().zip(&from[3..]) {
                *to = if turned { -value } else { *value };
            }
        }
        Some(())
    }
}

impl Place {
    /// The normals are turned by its cofactors, so that uneven sizes are right too.
    pub fn new(matrix: &[f64; 16]) -> Self {
        let [a, b, c] = [0, 4, 8].map(|at| [matrix[at], matrix[at + 1], matrix[at + 2]]);
        let normals = [cross(b, c), cross(c, a), cross(a, b)];
        let side = if dot(a, normals[0]) < 0.0 { -1.0 } else { 1.0 };
        Self { matrix: *matrix, normals: normals.map(|own| times(own, side)) }
    }

    fn of(&self, p: Point, n: Point) -> (Point, Point) {
        let m = &self.matrix;
        let at = [0, 1, 2]
            .map(|axis| p[0] * m[axis] + p[1] * m[4 + axis] + p[2] * m[8 + axis] + m[12 + axis]);
        let [a, b, c] = &self.normals;
        let turned = [0, 1, 2].map(|axis| n[0] * a[axis] + n[1] * b[axis] + n[2] * c[axis]);
        let length = dot(turned, turned).sqrt();
        let length = if length > 0.0 { length } else { 1.0 };
        (at, turned.map(|value| value / length))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two pins and what hangs one below their middle.
    fn flag() -> Mesh {
        Mesh {
            rest: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.5, -1.0, 0.0]],
            edges: vec![[0, 1], [0, 2], [1, 2]],
            squares: vec![1.0, 1.25, 1.25],
            faces: vec![[0, 1, 2]],
            pinned: vec![0, 1],
            tears: vec![100, 255],
            anchors: vec![0, 1, 0],
            paths: vec![0.0, 0.0, 1.25f64.sqrt()],
            colliders: Vec::new(),
            vertices: 3.0,
            half: 0.5,
            slack: 1.2,
        }
    }

    const FALLS: Step =
        Step { fall: [0.0, -0.01, 0.0], wind: [0.0; 3], seconds: 0.02, weight: 0.7, passes: 2 };

    #[test]
    fn a_pin_gives_way_to_damage_and_heals() {
        let rule = Tears { grows: 1.01, adds: 0.001, most: 257 };
        let mut own = Cloth::of(flag()).unwrap();
        own.torn(100, &rule);
        assert_eq!(own.free[..2], [0.0, 0.0]);
        own.torn(101, &rule);
        assert_eq!(own.free[..2], [1.0, 0.0]);
        own.torn(0, &rule);
        assert!((own.free[0] - 0.999).abs() < 1e-12);
        (0..600).for_each(|_| own.torn(0, &rule));
        assert_eq!(own.free[0], 0.0);
    }

    #[test]
    fn it_hangs_from_its_pins() {
        let mut cloth = Cloth::of(flag()).unwrap();
        for _ in 0..50 {
            cloth.step(&FALLS);
        }
        assert_eq!(cloth.now[..2], flag().rest[..2]);
        assert!(cloth.now[2][1] < -1.0 && cloth.residual.is_finite());
    }

    #[test]
    fn a_number_of_no_particle_is_refused() {
        assert!(Cloth::of(Mesh { edges: vec![[0, 3], [0, 2], [1, 2]], ..flag() }).is_none());
        assert!(Cloth::of(Mesh { paths: Vec::new(), ..flag() }).is_none());
        let mut cloth = Cloth::of(flag()).unwrap();
        assert!(cloth.show(None, &[0, 5], 8, &mut [0.0; 16]).is_some());
        assert!(cloth.show(None, &[0, 6], 8, &mut [0.0; 16]).is_none());
        assert!(cloth.show(None, &[0, 1], 8, &mut [0.0; 15]).is_none());
    }

    #[test]
    fn what_is_in_the_middle_of_a_box_has_no_way_out() {
        let mut row = [0.0; ROW];
        row[..3].copy_from_slice(&[3.0, 0.1, 0.0]);
        (row[6], row[10], row[14]) = (1.0, 1.0, 1.0);
        row[15..].copy_from_slice(&[0.5; 3]);
        let inside = Collider::of(&row).unwrap();
        assert_eq!(inside.pushed([0.0; 3]), None);
        assert_eq!(inside.pushed([2.0, 0.0, 0.0]), None);
        assert!((inside.pushed([0.55, 0.0, 0.0]).unwrap()[0] - 0.6).abs() < 1e-12);
    }
}
