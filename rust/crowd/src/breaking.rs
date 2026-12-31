//! What breaks in an effect, and what its pieces hit: they go their own ways then, whole or in
//! chunks, with who stands on them (exploded_motion._broken, shards.Shards.place and
//! collisions.Collisions.poses).
use std::cmp::Ordering;

use crate::effect_calls::{BreakCalls, Breaks, Chunk, Leaves, Row, Show, parts, turned};
use crate::lists::List;
use crate::turning::{Point, axis_angle};

const NOWHERE: u32 = u32::MAX;
/// Of how far it goes over the ground: so high a chunk is lifted on its way home (way_home.ARC).
const ARC: f64 = 0.12;

/// A piece that breaks or falls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Piece {
    /// It is in chunks after this second of the show, or before this one; no number: neither.
    opens: f64,
    closes: f64,
    /// From this second on it is on its own in the film.
    falls: f64,
    number: u32,
    /// Its first body in the film, and in how many chunks it breaks, 1 for a whole one.
    body: u32,
    count: u32,
}

/// Somebody who stands on such a piece, on that chunk of it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rider {
    feet: Point,
    person: u32,
    piece: u32,
    /// `NOWHERE` when the piece stays whole.
    chunk: u32,
}

#[repr(C)]
pub struct Told {
    calls: BreakCalls,
    /// Pictures a second in the film, in how many seconds it takes over, the size of the model
    /// and where its middle is on the ground.
    frames: f64,
    blends: f64,
    size: f64,
    zero: Point,
    /// First those that break, in the order of the chunks, then the whole ones.
    pieces: List<Piece>,
    /// The middles of all chunks, and of the whole pieces.
    homes: List<Point>,
    riders: List<Rider>,
    breaks: usize,
    /// What is in chunks now, and how that lay as the way home began.
    now: ApartTold,
    lay: ApartTold,
}

/// The numbers of pieces and the poses of all their chunks.
#[repr(C)]
pub struct ApartTold {
    pub numbers: List<u32>,
    pub poses: List<Pose>,
}

impl ApartTold {
    pub fn of(own: Option<&Apart>) -> Self {
        ApartTold {
            numbers: List::of(own.map_or(&[], |own| &own.numbers)),
            poses: List::of(own.map_or(&[], |own| &own.poses)),
        }
    }

    /// # Safety
    /// The lists are as long as they say and stay unchanged during the call.
    unsafe fn read(&self, pieces: &[Piece]) -> Option<Apart> {
        // SAFETY: the caller promises that both lists are as long as they say and unchanged during
        // the call; what is kept is copied.
        let (numbers, mut poses) = unsafe { (self.numbers.read()?, self.poses.read()?) };
        let mut found = Apart::default();
        for &number in numbers {
            let count = pieces.iter().find(|own| own.number == number)?.count as usize;
            let (own, rest) = poses.split_at_checked(count)?;
            found.add(number, own.iter().copied());
            poses = rest;
        }
        poses.is_empty().then_some(found)
    }
}

/// The way, the quaternion and the pivot of a chunk.
pub type Pose = [f64; 10];

/// Those that are in chunks, and the poses of these one piece after the other.
#[derive(Clone, Default, PartialEq)]
pub struct Apart {
    pub numbers: Vec<u32>,
    pub poses: Vec<Pose>,
    counts: Vec<usize>,
}

impl Apart {
    fn add(&mut self, number: u32, poses: impl Iterator<Item = Pose>) {
        let before = self.poses.len();
        self.poses.extend(poses);
        self.numbers.push(number);
        self.counts.push(self.poses.len() - before);
    }

    fn each(&self) -> impl Iterator<Item = (u32, &[Pose])> {
        let mut rest = &self.poses[..];
        self.numbers.iter().zip(&self.counts).map(move |(&number, &count)| {
            let (own, more) = rest.split_at(count);
            rest = more;
            (number, own)
        })
    }
}

pub struct Broken<B> {
    calls: B,
    frames: f64,
    blends: f64,
    size: f64,
    zero: Point,
    pieces: Vec<Piece>,
    numbers: Vec<u32>,
    homes: Vec<Point>,
    riders: Vec<Rider>,
    breaks: usize,
    pub now: Apart,
    /// How they lay as the way home began.
    pub lay: Option<Apart>,
}

fn pose(chunk: &Chunk, home: Point) -> Pose {
    let [x, y, z, a, b, c, d] = *chunk;
    [x, y, z, a, b, c, d, home[0], home[1], home[2]]
}

/// What is left of *pose* after that *share* of the way home (way_home.pose_of).
fn homeward(pose: &Pose, share: f64) -> Pose {
    let [x, y, z, a, b, c, d, home @ ..] = *pose;
    let left = 1.0 - share;
    let way = if share >= 1.0 {
        [0.0; 3]
    } else {
        let lifted = ARC * x.hypot(z) * (std::f64::consts::PI * share).sin();
        [x * left, y * left + lifted, z * left]
    };
    let turn = if d < 0.0 { [-a, -b, -c, -d] } else { [a, b, c, d] };
    let half = turn[3].min(1.0).acos();
    let sine = half.sin();
    let turn = if sine < 1e-6 {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        let much = (half * left).sin() / sine;
        [turn[0] * much, turn[1] * much, turn[2] * much, (half * left).cos()]
    };
    let [a, b, c, d] = turn;
    [way[0], way[1], way[2], a, b, c, d, home[0], home[1], home[2]]
}

/// Its row, with the share that is not drawn as it was.
fn place(row: &mut Row, way: Point, (axis, angle): (Point, f64), pivot: Point) {
    row[..3].copy_from_slice(&way);
    row[4] = angle;
    row[5..8].copy_from_slice(&axis);
    row[8..].copy_from_slice(&pivot);
}

fn first3(pose: &Pose, at: usize) -> Point {
    [pose[at], pose[at + 1], pose[at + 2]]
}

fn turn_of(pose: &Pose) -> [f64; 4] {
    [pose[3], pose[4], pose[5], pose[6]]
}

impl Broken<BreakCalls> {
    /// # Safety
    /// The lists are as long as they say and stay unchanged during the call.
    pub unsafe fn new(told: &Told, count: usize) -> Option<Self> {
        // SAFETY: the caller of this function promises that the lists of *told* are as long as they
        // say and stay unchanged during the call; `Broken` keeps copies.
        let (pieces, homes) = unsafe { (told.pieces.read()?, told.homes.read()?) };
        // SAFETY: as above; the numbers in it are checked below before anything is looked up by
        // them.
        let riders = unsafe { told.riders.read() }?;
        let known = |number: u32| pieces.iter().find(|own| own.number == number);
        let many: usize = pieces.iter().map(|own| own.count as usize).sum();
        let fits = many == homes.len()
            && told.breaks <= pieces.len()
            && pieces.iter().all(|own| (own.number as usize) < count)
            && pieces[told.breaks..].iter().all(|own| own.count == 1)
            && riders.iter().all(|own| {
                (own.person as usize) < count
                    && known(own.piece)
                        .is_some_and(|piece| own.chunk == NOWHERE || own.chunk < piece.count)
            });
        // SAFETY: as above: that promise is for the lists within these two as well.
        let (now, lay) = unsafe { (told.now.read(pieces)?, told.lay.read(pieces)?) };
        fits.then(|| Broken {
            calls: told.calls,
            frames: told.frames,
            blends: told.blends,
            size: told.size,
            zero: told.zero,
            pieces: pieces.to_vec(),
            numbers: pieces.iter().map(|own| own.number).collect(),
            homes: homes.to_vec(),
            riders: riders.to_vec(),
            breaks: told.breaks,
            now,
            lay: (!lay.numbers.is_empty()).then_some(lay),
        })
    }
}

impl<B: Breaks> Broken<B> {
    /// Put all of it where it is after so many real *seconds*: whole pieces and people into
    /// *rows*, where the *show* itself has them, the chunks into `now`. Whether those are
    /// elsewhere than before.
    pub fn step(&mut self, show: &impl Show, seconds: f64, rows: &mut [Row]) -> Option<bool> {
        let mut homes = vec![0.0; self.numbers.len()];
        let (now, gone) = show.moment(seconds, &self.numbers, &mut homes)?;
        self.whole(now, &homes, rows)?;
        let apart = if gone > 0.0 {
            let before = &self.now;
            let lay = self.lay.get_or_insert_with(|| before.clone());
            let mut found = Apart::default();
            for (number, poses) in lay.each() {
                let at = self.numbers.iter().position(|&own| own == number)?;
                if homes[at] < 1.0 {
                    found.add(number, poses.iter().map(|own| homeward(own, homes[at])));
                }
            }
            found
        } else if self.calls.has_film() {
            self.filmed(now, rows)?
        } else {
            self.chunks(now, rows)?
        };
        self.ride(&apart, rows);
        let changed = apart != self.now;
        self.now = apart;
        Some(changed)
    }

    /// The poses of a piece in the film, whose chunks begin at the home *first*; None in it: it
    /// still stands.
    fn in_film(&self, own: &Piece, first: usize, now: f64, row: &Row) -> Option<Option<Vec<Pose>>> {
        // No number, or not yet: both are no "later".
        if now.partial_cmp(&own.falls) != Some(Ordering::Greater) {
            return Some(None);
        }
        let homes = &self.homes[first..first + own.count as usize];
        let (offset, turn) = parts(row);
        let leaves = Leaves {
            at: own.falls,
            blends: self.blends,
            frames: self.frames,
            size: self.size,
            zero: self.zero,
            offset,
            axis: turn.axis,
            pivot: turn.pivot,
            angle: turn.angle,
            turns: f64::from(u8::from(turn.angle != 0.0)),
        };
        let mut found = vec![[0.0; 7]; homes.len()];
        self.calls.filmed(now, own.body as usize, homes, &leaves, &mut found)?;
        Some(Some(found.iter().zip(homes).map(|(own, &home)| pose(own, home)).collect()))
    }

    /// Who does not break, but falls onto the others.
    fn whole(&self, now: f64, homes: &[f64], rows: &mut [Row]) -> Option<()> {
        if !self.calls.has_film() {
            return Some(());
        }
        let first: usize = self.pieces[..self.breaks].iter().map(|own| own.count as usize).sum();
        for (at, own) in self.pieces.iter().enumerate().skip(self.breaks) {
            let number = own.number as usize;
            let Some(found) = self.in_film(own, first + at - self.breaks, now, &rows[number])?
            else {
                continue;
            };
            let pose = if homes[at] > 0.0 { homeward(&found[0], homes[at]) } else { found[0] };
            place(
                &mut rows[number],
                first3(&pose, 0),
                axis_angle(turn_of(&pose)),
                first3(&pose, 7),
            );
            let (way, turn) = parts(&rows[number]);
            for rider in self.riders.iter().filter(|rider| rider.piece == own.number) {
                place(&mut rows[rider.person as usize], way, (turn.axis, turn.angle), turn.pivot);
            }
        }
        Some(())
    }

    fn filmed(&self, now: f64, rows: &[Row]) -> Option<Apart> {
        let (mut found, mut first) = (Apart::default(), 0);
        for own in &self.pieces[..self.breaks] {
            if let Some(poses) = self.in_film(own, first, now, &rows[own.number as usize])? {
                found.add(own.number, poses.into_iter());
            }
            first += own.count as usize;
        }
        Some(found)
    }

    fn chunks(&self, now: f64, rows: &[Row]) -> Option<Apart> {
        let broken = &self.pieces[..self.breaks];
        let is_apart =
            |own: &Piece| if own.closes.is_nan() { now > own.opens } else { now < own.closes };
        let mut found = Apart::default();
        if !broken.iter().any(is_apart) {
            return Some(found);
        }
        let own: Vec<Row> = broken.iter().map(|own| rows[own.number as usize]).collect();
        let many = broken.iter().map(|own| own.count as usize).sum();
        let mut all: Vec<Chunk> = vec![[0.0; 7]; many];
        self.calls.chunks(now, &own, &mut all)?;
        let mut first = 0;
        for own in broken {
            let until = first + own.count as usize;
            if is_apart(own) {
                let chunks = all[first..until].iter().zip(&self.homes[first..until]);
                found.add(own.number, chunks.map(|(own, &home)| pose(own, home)));
            }
            first = until;
        }
        Some(found)
    }

    /// Who stands on a chunk goes with that.
    fn ride(&self, apart: &Apart, rows: &mut [Row]) {
        for (number, poses) in apart.each() {
            for rider in self.riders.iter().filter(|rider| rider.piece == number) {
                let Some(pose) = poses.get(rider.chunk as usize) else { continue };
                let (way, turn, pivot) = (first3(pose, 0), turn_of(pose), first3(pose, 7));
                let arm: Point = std::array::from_fn(|axis| rider.feet[axis] - pivot[axis]);
                let after = turned(arm, turn);
                let way = std::array::from_fn(|axis| way[axis] + after[axis] - arm[axis]);
                place(&mut rows[rider.person as usize], way, axis_angle(turn), rider.feet);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Falls {
        film: bool,
    }

    impl Show for Falls {
        fn shown(&self, _: f64, _: &mut [Row]) -> Option<()> {
            Some(())
        }
        fn pushes(&self, _: f64, _: &[Point], _: &mut [Row]) -> Option<()> {
            Some(())
        }
        fn blows(&self, _: f64, _: &[[f64; 2]], _: &mut [[f64; 2]]) -> Option<f64> {
            Some(1.0)
        }
        /// Goes home from the fourth second to the sixth.
        fn moment(&self, seconds: f64, _: &[u32], homes: &mut [f64]) -> Option<(f64, f64)> {
            let gone = ((seconds - 4.0) / 2.0).clamp(0.0, 1.0);
            homes.fill(gone);
            Some((seconds.min(4.0), gone))
        }
    }

    impl Breaks for Falls {
        fn chunks(&self, now: f64, _: &[Row], found: &mut [Chunk]) -> Option<()> {
            found.fill([0.0, -now, 0.0, 0.0, 0.0, 0.0, 1.0]);
            Some(())
        }
        fn has_film(&self) -> bool {
            self.film
        }
        fn filmed(
            &self,
            now: f64,
            _: usize,
            _: &[Point],
            _: &Leaves,
            found: &mut [Chunk],
        ) -> Option<()> {
            found.fill([now, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
            Some(())
        }
    }

    fn broken(film: bool) -> Broken<Falls> {
        let piece = |number, count| Piece {
            opens: 1.0,
            closes: f64::NAN,
            falls: 1.0,
            number,
            body: 0,
            count,
        };
        Broken {
            calls: Falls { film },
            frames: 60.0,
            blends: 0.2,
            size: 1.0,
            zero: [0.0; 3],
            pieces: vec![piece(0, 2), piece(1, 1)],
            numbers: vec![0, 1],
            homes: vec![[0.0; 3]; 3],
            riders: vec![
                Rider { feet: [1.0, 0.0, 0.0], person: 2, piece: 0, chunk: 1 },
                Rider { feet: [1.0, 0.0, 0.0], person: 3, piece: 1, chunk: NOWHERE },
            ],
            breaks: 1,
            now: Apart::default(),
            lay: None,
        }
    }

    #[test]
    fn who_stands_on_a_chunk_goes_with_it_and_comes_home() {
        let (mut own, mut rows) = (broken(false), [[0.0; 11]; 4]);
        assert_eq!(own.step(&Falls { film: false }, 0.5, &mut rows), Some(false));
        assert!(own.now.numbers.is_empty());
        assert_eq!(own.step(&Falls { film: false }, 3.0, &mut rows), Some(true));
        assert_eq!((own.now.numbers.as_slice(), rows[2][1]), (&[0][..], -3.0));
        own.step(&Falls { film: false }, 5.0, &mut rows).unwrap();
        assert!(own.now.poses.iter().all(|pose| (pose[1] + 1.5).abs() < 1e-12));
        own.step(&Falls { film: false }, 6.0, &mut rows).unwrap();
        assert!(own.now.numbers.is_empty());
    }

    #[test]
    fn a_whole_piece_in_the_film_takes_its_people_along() {
        let (mut own, mut rows) = (broken(true), [[0.0; 11]; 4]);
        own.step(&Falls { film: true }, 2.0, &mut rows).unwrap();
        assert_eq!((rows[1][0], rows[3][0], rows[2][0]), (2.0, 2.0, 2.0));
    }
}
