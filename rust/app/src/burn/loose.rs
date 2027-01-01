//! What the burning hole leaves hanging in the air, so that it burns too: the twin of
//! app/burn_loose.py. A statue whose feet have burned away does not keep its spear up. The rest
//! of the model is split into the pieces that still hold together; a small one that reaches
//! neither the ground nor another piece, but did before, is loose.
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use anno_effects::shape::Way;
use anno_render::matrix::{cross, dot};

use super::edge::SECONDS;
use super::hole::{Hole, distance, minus};
use super::points::Triangle;

/// Pieces; scene.frag has room for no more (u_loose).
pub const MOST: usize = 12;
// Of the hole's radius:
/// How far around it is looked.
pub const REACH: f64 = 1.7;
const LARGEST: f64 = 0.9; // half a piece's length: a larger one holds itself
const SMALLEST: f64 = 0.015; // a smaller one is not seen
const TOUCHES: f64 = 0.04; // what is this near holds it
const WELD: f64 = 0.002; // corners this near are one
const CELL: f64 = 0.15; // of the squares by which neighbours are found
const MOST_ENDS: usize = 40; // of a piece's corners that are looked at for what holds it
const ROPE: f64 = 0.03; // of its length: half as wide is a rope, unless it is upright
const LEANS: f64 = 0.3; // of its length: how far to the side a rope goes at least
const TOGETHER: f64 = 0.09; // of the hole's radius: pieces this near side by side burn as one
const WIDER: f64 = 1.25; // the fire around it than the piece itself
/// Seconds until it is gone.
pub const LASTS: f64 = 1.4;

/// The capsule around a loose piece: from *low*, where it catches fire, to *high*.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loose {
    pub low: Way,
    pub high: Way,
    pub radius: f64,
    /// Seconds after the hole was lit.
    pub starts: f64,
}

fn along(low: Way, high: Way, share: f64) -> Way {
    [0, 1, 2].map(|axis| low[axis] + (high[axis] - low[axis]) * share)
}

impl Loose {
    /// The share of its way at which it is nearest to *point*, and how far that is.
    fn beside(&self, point: Way) -> (f64, f64) {
        let way = minus(self.high, self.low);
        let long = dot(way, way);
        let share = if long > 0.0 {
            (dot(minus(point, self.low), way) / long).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (share, distance(point, along(self.low, self.high, share)))
    }

    /// How far it has burned *seconds* after the hole was lit; None: it does not yet.
    pub fn now(&self, seconds: f64) -> Option<Self> {
        let share = ((seconds - self.starts) / LASTS).min(1.0);
        (share > 0.0).then(|| Self {
            high: along(self.low, self.high, share),
            radius: self.radius * (4.0 * share).min(1.0),
            ..*self
        })
    }

    pub fn at(&self, share: f64) -> Way {
        along(self.low, self.high, share)
    }
}

/// The second at which the fire has reached *place* in one of the *pieces*; endless where none
/// of them is.
pub fn gone_at(pieces: &[Loose], place: Way) -> f64 {
    pieces.iter().fold(f64::INFINITY, |first, own| {
        let (share, far) = own.beside(place);
        if far <= own.radius { first.min(own.starts + share * LASTS) } else { first }
    })
}

/// Corners joined to pieces (union-find).
struct Pieces(Vec<usize>);

impl Pieces {
    fn root(&mut self, corner: usize) -> usize {
        while self.0.len() <= corner {
            self.0.push(self.0.len());
        }
        let mut above = corner;
        while above != self.0[above] {
            self.0[above] = self.0[self.0[above]];
            above = self.0[above];
        }
        above
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        self.0[a] = b;
    }
}

/// Whether the fire leaves the edge from *a* to *b* in one piece; both ends stay.
fn is_whole(a: Way, b: Way, hole: &Hole) -> bool {
    distance(a, hole.centre) >= hole.radius + distance(a, b) // too far away to reach the hole
        || hole.crossings(a, b).len() < 2
}

/// From *point* to the nearest place on a triangle, and that place.
pub fn nearest(point: Way, [a, b, c]: [Way; 3]) -> (f64, Way) {
    let (ab, ac, ap) = (minus(b, a), minus(c, a), minus(point, a));
    let normal = cross(ab, ac);
    let area = dot(normal, normal);
    if area > 1e-24 {
        let second = dot(normal, cross(ap, ac)) / area;
        let third = dot(normal, cross(ab, ap)) / area;
        if second >= 0.0 && third >= 0.0 && second + third <= 1.0 {
            let at = [0, 1, 2].map(|own| a[own] + ab[own] * second + ac[own] * third);
            return (distance(point, at), at);
        }
    }
    let of = |(low, high): (Way, Way)| {
        let line = Loose { low, high, radius: 0.0, starts: 0.0 };
        let (share, far) = line.beside(point);
        (far, line.at(share))
    };
    let all = [(a, b), (b, c), (c, a)].map(of);
    all.into_iter().fold(all[0], |best, own| if own.0 < best.0 { own } else { best })
}

fn ends_of<'a>(points: impl Iterator<Item = &'a Way>) -> (Way, Way) {
    points.fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(low, high), own| {
        ([0, 1, 2].map(|at| low[at].min(own[at])), [0, 1, 2].map(|at| high[at].max(own[at])))
    })
}

/// The first of *points* that is farthest from *from*.
fn farthest(points: &[Way], from: Way) -> Way {
    let more = |best: Way, own: &Way| {
        if distance(*own, from) > distance(best, from) { *own } else { best }
    };
    points.iter().fold(points[0], more)
}

/// The capsule around *points*, its low end first.
fn around(points: &[Way]) -> Loose {
    let (low, high) = ends_of(points.iter());
    let one = farthest(points, along(low, high, 0.5));
    let other = farthest(points, one);
    let (low, high) = if other[1] < one[1] { (other, one) } else { (one, other) };
    let own = Loose { low, high, radius: 0.0, starts: 0.7 * SECONDS };
    let radius = points.iter().map(|&point| own.beside(point).1).fold(0.0, f64::max);
    Loose { radius, ..own }
}

/// Whether the piece with these corners is a rope: it holds nothing up.
fn is_rope(points: &[Way]) -> bool {
    let own = around(points);
    let way = minus(own.high, own.low);
    let long = dot(way, way).sqrt();
    own.radius < ROPE * long && way[0].hypot(way[2]) > LEANS * long
}

/// *pieces*, the largest first, without those that lie beside a larger one, no farther than
/// *apart*: that one grows instead. A beam has many small parts.
fn joined(pieces: Vec<Loose>, apart: f64) -> Vec<Loose> {
    let mut found: Vec<Loose> = Vec::new();
    for own in pieces {
        let wide =
            |large: &Loose| large.beside(own.low).1.max(large.beside(own.high).1) + own.radius;
        match found.iter_mut().find(|large| wide(large) <= apart.max(large.radius)) {
            Some(large) => large.radius = large.radius.max(wide(large)),
            None => found.push(own),
        }
    }
    found
}

/// The squares of the ground, *side* wide, that a box covers.
fn squares(low: Way, high: Way, side: f64) -> impl Iterator<Item = [i64; 2]> {
    let [left, near, right, far] =
        [low[0], low[2], high[0], high[2]].map(|own| (own / side).floor() as i64);
    (left..=right).flat_map(move |x| (near..=far).map(move |z| [x, z]))
}

/// The corners near the hole, each once.
#[derive(Default)]
struct Corners {
    numbers: HashMap<[i64; 3], usize>,
    places: Vec<Way>,
    stays: Vec<bool>,
}

impl Corners {
    fn number(&mut self, corner: Way, hole: &Hole) -> usize {
        let weld = WELD * hole.radius;
        let key = corner.map(|own| (own / weld).round_ties_even() as i64);
        *self.numbers.entry(key).or_insert_with(|| {
            self.places.push(corner);
            self.stays.push(!hole.is_gone(corner));
            self.places.len() - 1
        })
    }
}

/// What *triangles* (`Solid::near`, REACH around the hole) leave in the air, the largest first.
/// *ground*: the height on which the model stands.
pub fn left_hanging(triangles: &[Triangle], hole: &Hole, ground: f64) -> Vec<Loose> {
    let radius = hole.radius;
    let side = (REACH + 2.0 * TOUCHES) * radius;
    let is_beside = |own: &Triangle| {
        (0..3).any(|axis| {
            let own = own.corners.map(|own| own[axis] - hole.centre[axis]);
            own.iter().all(|&own| own < -side) || own.iter().all(|&own| own > side)
        })
    };
    let near: Vec<&Triangle> = triangles.iter().filter(|own| !is_beside(own)).collect();
    let mut all = Corners::default();
    let (mut after, mut torn) = (Pieces(Vec::new()), Vec::new());
    // Where the fire ends the edges that go from a corner.
    let mut cut: HashMap<usize, Vec<Way>> = HashMap::new();
    let mut numbers = Vec::with_capacity(near.len());
    for own in &near {
        let three = own.corners.map(|corner| all.number(corner, hole));
        numbers.push(three);
        let [one, two, last] = three;
        for (a, b) in [(one, two), (two, last), (last, one)] {
            let ([p, q], [here, there]) =
                ([a, b].map(|own| all.places[own]), [a, b].map(|own| all.stays[own]));
            if here && there && is_whole(p, q, hole) {
                after.join(a, b);
                continue;
            }
            torn.push((a, b));
            for (stay, from, to, stays) in [(a, p, q, here), (b, q, p, there)] {
                let first = hole.crossings(from, to).into_iter().reduce(f64::min);
                if let Some(share) = first.filter(|_| stays) {
                    cut.entry(stay).or_default().push(along(from, to, share));
                }
            }
        }
    }
    let mut before = Pieces(Vec::new()); // of the pieces that are left, and what is gone
    for (a, b) in torn {
        let (a, b) = (after.root(a), after.root(b));
        before.join(a, b);
    }
    let (mut hurt, mut groups) = (HashSet::new(), BTreeMap::<usize, Vec<usize>>::new());
    for (number, &stays) in all.stays.iter().enumerate() {
        let root = after.root(number);
        if stays {
            groups.entry(root).or_default().push(number);
        } else {
            hurt.insert(before.root(root));
        }
    }
    let (mut small, mut tiny) = (BTreeMap::<usize, Vec<Way>>::new(), BTreeSet::new());
    for (&root, own) in &groups {
        let mut points: Vec<Way> = own.iter().map(|&at| all.places[at]).collect();
        points.extend(own.iter().filter_map(|at| cut.get(at)).flatten());
        let (low, high) = ends_of(points.iter());
        let half = distance(low, high) / 2.0;
        let is_outside = [low, high]
            .iter()
            .any(|own| (0..3).any(|at| (own[at] - hole.centre[at]).abs() > REACH * radius));
        if half <= SMALLEST * radius {
            tiny.insert(root); // not seen, and holds nothing
        } else if half < LARGEST * radius && !is_outside && low[1] > ground + 0.1 * radius {
            small.insert(root, points);
        }
    }
    let held = Held::of(&near, &numbers, &all, &mut after, &small, &tiny, hole, |root| {
        hurt.contains(&before.root(root))
    });
    let mut pieces: Vec<Loose> =
        held.loose(&small).iter().map(|root| around(&small[root])).collect();
    let long = |own: &Loose| distance(own.low, own.high);
    pieces.sort_by(|one, other| long(other).total_cmp(&long(one)));
    let mut found = joined(pieces, TOGETHER * radius);
    found.truncate(MOST);
    found.iter_mut().for_each(|own| own.radius = own.radius * WIDER + 0.02 * radius);
    found
}

/// What holds each small piece.
struct Held {
    /// The pieces that touch it. ANYTHING: something of which nothing stays, but not where it
    /// touches.
    by: BTreeMap<usize, BTreeSet<usize>>,
    /// What it stood on is gone, or it was hurt itself.
    burned: BTreeSet<usize>,
    ropes: BTreeSet<usize>,
}

const ANYTHING: usize = usize::MAX;

/// The lower one first, then by all three. A place that is no number (the mesh of a mod) has its
/// order too. Plus 0 makes -0 to 0: both are the same place.
fn by_height(a: &Way, b: &Way) -> Ordering {
    let along = |axis: usize| (a[axis] + 0.0).total_cmp(&(b[axis] + 0.0));
    a[1].total_cmp(&b[1]).then_with(|| along(0)).then_with(|| along(1)).then_with(|| along(2))
}

impl Held {
    #[allow(clippy::too_many_arguments)] // all of it is what `left_hanging` found
    fn of(
        near: &[&Triangle],
        numbers: &[[usize; 3]],
        all: &Corners,
        after: &mut Pieces,
        small: &BTreeMap<usize, Vec<Way>>,
        tiny: &BTreeSet<usize>,
        hole: &Hole,
        mut is_hurt: impl FnMut(usize) -> bool,
    ) -> Self {
        let (touch, side) = (TOUCHES * hole.radius, CELL * hole.radius);
        let mut own = Self {
            by: small.keys().map(|&root| (root, BTreeSet::new())).collect(),
            burned: small.keys().copied().filter(|&root| is_hurt(root)).collect(),
            ropes: small.iter().filter(|own| is_rope(own.1)).map(|own| *own.0).collect(),
        };
        // A flag hangs by its side: any corner may hold a piece.
        let mut boxes = HashMap::new();
        let mut at: HashMap<[i64; 2], Vec<usize>> = HashMap::new();
        for (&root, points) in small {
            let mut points = points.clone();
            points.sort_by(by_height);
            points.dedup();
            let each = points.len().div_ceil(MOST_ENDS);
            let ends: Vec<Way> = points.into_iter().step_by(each).collect();
            let (low, high) = ends_of(ends.iter());
            let (low, high) = (low.map(|own| own - touch), high.map(|own| own + touch));
            squares(low, high, side).for_each(|own| at.entry(own).or_default().push(root));
            boxes.insert(root, (low, high, ends));
        }
        let mut firm = BTreeSet::new();
        for (triangle, three) in near.iter().zip(numbers) {
            let (bottom, top) = ends_of(triangle.corners.iter());
            let close: BTreeSet<usize> = squares(bottom, top, side)
                .filter_map(|own| at.get(&own))
                .flatten()
                .copied()
                .collect();
            for root in close {
                if firm.contains(&root) {
                    continue;
                }
                let (low, high, ends) = &boxes[&root];
                if (0..3).any(|axis| bottom[axis] > high[axis] || top[axis] < low[axis]) {
                    continue;
                }
                let stay = three.iter().filter(|&&own| all.stays[own]);
                let others: BTreeSet<usize> = stay.map(|&own| after.root(own)).collect();
                if others.contains(&root) {
                    continue;
                }
                let is_whole = others.len() == 1 && three.iter().all(|&own| all.stays[own]);
                let holds: BTreeSet<usize> = if others.is_empty() {
                    [ANYTHING].into()
                } else {
                    others.difference(tiny).copied().collect()
                };
                let by = own.by.get_mut(&root).expect("each small piece has its set");
                if holds.is_subset(by) && (own.burned.contains(&root) || is_whole) {
                    continue; // nothing new to find out here
                }
                for &end in ends {
                    if (0..3).any(|at| end[at] < bottom[at] - touch || end[at] > top[at] + touch) {
                        continue;
                    }
                    let (far, place) = nearest(end, triangle.corners);
                    if far > touch {
                        continue;
                    }
                    if hole.is_gone(place) {
                        own.burned.insert(root); // what it stood on is gone
                        continue;
                    }
                    by.extend(&holds);
                    let stands = |other| !small.contains_key(other) || firm.contains(other);
                    if !own.ropes.contains(&root) && by.iter().any(stands) {
                        firm.insert(root); // it stands: nothing more to find out about it
                        break;
                    }
                }
            }
        }
        own
    }

    fn loose(&self, small: &BTreeMap<usize, Vec<Way>>) -> BTreeSet<usize> {
        // On something large, or on one that stands itself and is no rope, until nothing new does.
        let large = |by: &BTreeSet<usize>| by.iter().any(|own| !small.contains_key(own));
        let of = self.by.iter().filter(|own| large(own.1));
        let mut stands: BTreeSet<usize> = of.map(|own| *own.0).collect();
        loop {
            let is_held = |own: &usize| stands.contains(own) && !self.ropes.contains(own);
            let more = self
                .by
                .iter()
                .filter(|(root, by)| !stands.contains(root) && by.iter().any(is_held));
            let more: Vec<usize> = more.map(|own| *own.0).collect();
            if more.is_empty() {
                break;
            }
            stands.extend(more);
        }
        let is_loose = |own: &usize| !stands.contains(own) && !self.ropes.contains(own);
        let loose: BTreeSet<usize> = self.burned.iter().copied().filter(is_loose).collect();
        // A rope hangs from both its ends: it goes with what it was tied to.
        let is_tied = |rope: &usize| {
            !self.by[rope].is_disjoint(&loose)
                || loose.iter().any(|own| self.by[own].contains(rope))
        };
        let ropes: Vec<usize> = self.ropes.iter().copied().filter(is_tied).collect();
        loose.into_iter().chain(ropes).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::edge::Burn;
    use super::*;

    const TOP: f64 = 6.0; // of the hole

    fn hole() -> Hole {
        let burn = Burn { ragged: 0.0, cell: 1.0, charred: 0.1 };
        Hole { centre: [0.0, 5.0, 0.0], radius: 1.0, burn }
    }

    #[test]
    fn a_place_that_is_no_number_does_not_stop_it() {
        let some = [-1.0, -0.0, 0.0, 2.0];
        let all = || some.iter().flat_map(move |&x| some.map(move |y| [x, y]));
        let all: Vec<Way> = all().flat_map(|[x, y]| some.map(|z| [x, y, z])).collect();
        // Among numbers it is the order that it was before.
        let before = |a: &Way, b: &Way| a[1].total_cmp(&b[1]).then(a.partial_cmp(b).unwrap());
        for a in &all {
            assert!(all.iter().all(|b| by_height(a, b) == before(a, b)), "{a:?}");
        }
        let mut broken = [[f64::NAN, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, f64::NAN, 0.0]];
        broken.sort_by(by_height);
        assert_eq!(broken[0], [0.0, 1.0, 0.0]);
    }

    fn triangle(corners: [Way; 3]) -> Triangle {
        Triangle { corners, uvs: [[0.0; 2]; 3], material: 0, moved: false }
    }

    /// A thin upright strip of triangles, its corners shared.
    fn post(low: f64, high: f64, x: f64, parts: usize) -> Vec<Triangle> {
        let level = |part: usize| low + (high - low) * part as f64 / parts as f64;
        let two = |part: usize| {
            let (bottom, top) = (level(part), level(part + 1));
            let [a, b] = [x - 0.05, x + 0.05].map(|x| [x, bottom, 0.0]);
            let [c, d] = [x - 0.05, x + 0.05].map(|x| [x, top, 0.0]);
            [triangle([a, b, c]), triangle([b, d, c])]
        };
        (0..parts).flat_map(two).collect()
    }

    fn found(all: &[Vec<Triangle>]) -> Vec<Loose> {
        left_hanging(&all.concat(), &hole(), 0.0)
    }

    #[test]
    fn what_lost_its_foot_is_loose() {
        let own = found(&[post(5.0, TOP + 0.4, 0.0, 30)]);
        assert_eq!(own.len(), 1);
        assert!(own[0].low[1] > 5.7 && (own[0].high[1] - TOP - 0.4).abs() < 1e-9);
        assert_eq!(own[0].now(0.0), None);
        assert!(gone_at(&own, [0.0, TOP + 0.2, 0.0]).is_finite());
        // Corners at both ends only, the lower ones burned away.
        let long = found(&[post(5.0, TOP + 0.3, 0.0, 1)]);
        assert_eq!(long.len(), 1);
        assert!(long[0].low[1] < TOP + 0.05 && (long[0].high[1] - TOP - 0.3).abs() < 1e-9);
    }

    #[test]
    fn what_stands_or_never_touched_the_hole_stays() {
        assert_eq!(found(&[post(0.0, 5.0, 0.0, 30)]), []);
        assert_eq!(found(&[post(TOP + 0.3, TOP + 0.6, 0.0, 8)]), []);
        let shelf = TOP + 0.1;
        assert_eq!(found(&[post(0.0, shelf, 1.2, 30), post(shelf, shelf + 0.3, 1.2, 8)]), []);
    }

    #[test]
    fn a_piece_falls_with_what_it_stood_on() {
        let height = 5.6;
        let plate = triangle([[-0.4, height, -0.4], [0.4, height, -0.4], [0.0, height, 0.4]]);
        assert_eq!(found(&[vec![plate], post(height, TOP + 0.4, 0.0, 30)]).len(), 1);
    }

    #[test]
    fn a_rope_holds_no_beam_up_and_falls_with_it() {
        let (top, thin) = (TOP + 0.4, 0.004);
        let far = [1.22, top - 0.5, 0.0];
        let all = |more: Vec<Triangle>| {
            found(&[post(5.0, top, 0.0, 30), post(0.0, far[1], far[0], 30), more])
        };
        let rope = vec![
            triangle([[0.0, top, thin], [0.0, top, -thin], [far[0], far[1], thin]]),
            triangle([[0.0, top, -thin], [far[0], far[1], -thin], [far[0], far[1], thin]]),
        ];
        assert_eq!(all(rope).len(), 2);
        // A beam as long and as slanted does hold it.
        assert_eq!(all(vec![triangle([[0.0, top, 0.12], [0.0, top, -0.12], far])]), []);
    }
}
