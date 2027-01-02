//! Where everything of a show is that breaks or falls onto the others: whole pieces, chunks, and
//! who stands on them: Shards.place of app/shards.py, `_broken` of app/exploded_motion.py.
use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;

use crate::apart::Apart;
use crate::breaks::{Breaks, Broken};
use crate::chunks::{Row, turned};
use crate::collisions::{Collisions, Suspect};
use crate::film::Film;
use crate::flight::Piece;
use crate::home::left;
use crate::pushed::{Stander, lies_on};
use crate::scene::smooth;
use crate::shape::{Block, HOME, Pose, STILL, Spin, UNTURNED, Way, about, minus, plus, then};
use crate::sweep::by_chance;
use crate::together::Together;

const FALLEN: f64 = FRAC_PI_2; // who has fallen lies flat on their floor
const TOPPLES: f64 = 0.5; // seconds after their floor was let go: within so many they lose hold
const TOPPLING: f64 = 0.75; // and in so many they are down
const UNSEEN: f64 = 1e-9; // radians: a turn that nobody sees
const SEEN: f64 = 0.005; // of all: as short as this a crack begins

/// The way, the quaternion and the pivot of a chunk, as the card gets them.
pub type Chunk = [f64; 10];

/// A piece that is in chunks now.
#[derive(Clone, Debug, PartialEq)]
pub struct InChunks {
    pub piece: usize,
    pub chunks: Vec<Chunk>,
    /// How far cracks run over it, 0 to 1, while its chunks still hold together; else 0.
    pub cracked: f64,
}

/// What hits what, and the film of it once the card has worked it out.
struct Hits {
    collisions: Collisions,
    film: Vec<f32>,
    bodies: usize,
}

pub struct Ruins {
    pub breaks: Breaks,
    /// The middles of the chunks of each piece that breaks.
    homes: Vec<Vec<Way>>,
    hits: Option<Hits>,
    /// How they lie when the way home begins.
    lay: Option<Vec<InChunks>>,
    /// What is in chunks now.
    pub now: Vec<InChunks>,
    /// The small things that fall on their own now, and what each does beside its piece
    /// (`outlying`).
    pub beside: Vec<(usize, Pose)>,
    /// The pieces and small things whose part under the ground goes, too (a building taken away), and how far it
    /// has faded, 1: gone. That of all others stays.
    pub leaves: BTreeMap<u32, f64>,
    /// How much is seen of the lamps, smoke and cloth on such a piece, 1: all. They stay where they
    /// are, whatever becomes of the piece.
    pub carries: BTreeMap<usize, f64>,
}

/// Its row for `Shards::at`.
pub(crate) fn row(pose: &Pose) -> Row {
    let ([x, y, z], Spin { axis: [a, b, c], pivot: [d, e, f] }) =
        (pose.way, pose.spin.unwrap_or(Spin { axis: STILL, pivot: STILL }));
    let angle = if pose.spin.is_some() { pose.angle } else { 0.0 };
    [x, y, z, pose.faded, angle, a, b, c, d, e, f]
}

fn chunk([x, y, z, a, b, c, d]: [f64; 7], [e, f, g]: Way) -> Chunk {
    [x, y, z, a, b, c, d, e, f, g]
}

/// The pose of a chunk as that of a piece.
fn pose_of(&[x, y, z, a, b, c, d, e, f, g]: &Chunk) -> Pose {
    Pose::turned([x, y, z], [a, b, c, d], [e, f, g])
}

/// What is left of it after that *share* of the way home.
fn homeward(own: &Chunk, share: f64) -> Chunk {
    let pose = left(&pose_of(own), share);
    let [a, b, c, d] = pose.spin.map_or(UNTURNED, |spin| about(spin.axis, pose.angle));
    let [x, y, z] = pose.way;
    [x, y, z, a, b, c, d, own[7], own[8], own[9]]
}

/// Where somebody with their *feet* there is, who stands on that chunk.
fn on_it(own: &Chunk, feet: Way, faded: f64) -> Pose {
    let (way, turn) = ([own[0], own[1], own[2]], [own[3], own[4], own[5], own[6]]);
    let arm = minus(feet, [own[7], own[8], own[9]]);
    Pose { faded, ..Pose::turned(plus(way, minus(turned(arm, turn), arm)), turn, feet) }
}

/// How far over somebody is so many seconds after they lost hold, when that share of the way
/// *home* is over: 1, and they stand again.
fn fallen(since: f64, home: f64) -> f64 {
    FALLEN * smooth(since / TOPPLING) * (1.0 - home)
}

/// Somebody with that *pose*, who tips over so far about their *feet*, *toward* that place of
/// their floor: they lie on it, however it has turned. *block*: theirs at home.
fn tipped(pose: &Pose, block: &Block, feet: Way, toward: Way, angle: f64) -> Pose {
    let [x, _, z] = minus(toward, feet);
    let far = x.hypot(z);
    let (x, z) = if far > 1e-6 { (x / far, z / far) } else { (1.0, 0.0) };
    let (turn, shift) = match pose.spin.filter(|_| pose.angle != 0.0) {
        Some(spin) => (about(spin.axis, pose.angle), spin.shift(pose.angle, feet)),
        None => (UNTURNED, STILL),
    };
    let spin = Spin { axis: [z, 0.0, -x], pivot: feet };
    let up = [0.0, lies_on(block, &Pose { angle, spin: Some(spin), ..HOME }), 0.0];
    let up = match pose.spin.filter(|_| pose.angle != 0.0) {
        Some(own) => plus(up, own.shift(pose.angle, plus(own.pivot, up))),
        None => up,
    };
    let turn = then(about(spin.axis, angle), turn);
    let way = plus(plus(pose.way, shift), up);
    Pose { faded: pose.faded, ..Pose::turned(way, turn, feet) }
}

impl Ruins {
    pub fn new(breaks: Breaks) -> Self {
        let middles = |own: &Broken| {
            (0..own.cells.many()).map(|chunk| own.cells.block(chunk).middle()).collect()
        };
        let homes = breaks.pieces.iter().map(middles).collect();
        let (now, beside, leaves) = Default::default();
        Self { breaks, homes, hits: None, lay: None, now, beside, leaves, carries: BTreeMap::new() }
    }

    /// The card has worked out how they hit each other: the numbers of the *film*, for that many
    /// *bodies* (`rigid_bodies::Job`). False when these do not fit.
    pub fn filmed(
        &mut self,
        show: &mut Apart,
        mut collisions: Collisions,
        film: crate::rigid_bodies::Recording,
        bodies: usize,
    ) -> bool {
        let Some(own) = Film::new(film.poses(), bodies).filter(|_| collisions.bodies() == bodies)
        else {
            return false;
        };
        collisions.ready(show, &own, &film);
        let film = film.into_poses();
        self.hits = Some(Hits { collisions, film, bodies });
        true
    }

    /// The place in the scene that `lies` writes as *at*; None: nothing falls.
    pub fn place_of(&self, at: Way) -> Option<Way> {
        self.hits.as_ref().map(|own| own.collisions.place_of(at))
    }

    /// `Collisions::suspects`; empty: nothing fell.
    pub fn suspects(&self) -> Vec<Suspect> {
        let own = self.hits.as_ref();
        let film = own.and_then(|own| Some((own, Film::new(&own.film, own.bodies)?)));
        film.map_or(Vec::new(), |(own, film)| own.collisions.suspects(&film))
    }

    /// `Collisions::lies`; empty: nothing fell.
    pub fn lies(&self) -> Vec<String> {
        let own = self.hits.as_ref();
        let film = own.and_then(|own| Some((own, Film::new(&own.film, own.bodies)?)));
        film.map_or(Vec::new(), |(own, film)| own.collisions.lies(&film))
    }

    /// Of a show that takes it apart: put into *poses*, where `Apart::at` has all pieces after so
    /// many real *seconds*, what falls onto the others, and into `now` what is in chunks.
    pub fn at_apart(&mut self, show: &Apart, seconds: f64, poses: &mut [Pose]) {
        self.now.clear();
        self.beside.clear();
        let Some((now, gone)) = show.times.at(seconds) else { return };
        let home = |piece: usize| show.flight.home(piece, gone).unwrap_or(1.0);
        let beside = self.hits.as_ref().and_then(|own| {
            Some(own.collisions.beside(&Film::new(&own.film, own.bodies)?, now, poses))
        });
        self.fall(now, &home, &show.flight.pieces, poses);
        for (piece, things, pose) in beside.into_iter().flatten() {
            let mut pose = left(&pose, home(piece));
            pose.way = minus(pose.way, poses[piece].way);
            // Without a turn of its own it would have that of its piece.
            pose.spin = pose.spin.or(Some(Spin { axis: [0.0, 1.0, 0.0], pivot: STILL }));
            pose.angle = if pose.angle == 0.0 { UNSEEN } else { pose.angle };
            self.beside.extend(things.iter().map(|&number| (number, pose)));
        }
        if gone > 0.0 {
            if self.lay.is_none() {
                // As they were in the last picture before that, or they would jump.
                let last = show.times.clock.played(show.times.returns);
                let mut there = vec![HOME; poses.len()];
                show.flight.at(last, 0.0, &mut there);
                let mut lay = self.chunks(last, &there);
                lay.retain(|own| own.cracked == 0.0);
                self.lay = Some(lay);
            }
            for own in self.lay.iter().flatten() {
                let share = home(own.piece);
                if share < 1.0 {
                    let chunks = own.chunks.iter().map(|own| homeward(own, share)).collect();
                    self.now.push(InChunks { piece: own.piece, chunks, cracked: 0.0 });
                }
            }
        } else {
            self.now = self.chunks(now, poses);
        }
        self.ride(&show.flight.pieces, poses);
    }

    /// The same of a show that puts it together.
    pub fn at_together(&mut self, show: &Together, seconds: f64, poses: &mut [Pose]) {
        self.now.clear();
        if !show.is_home(seconds) {
            self.now = self.chunks(show.clock.played(seconds), poses);
            self.ride(&show.rise.pieces, poses);
        }
    }

    /// Who does not break, but falls onto the others.
    fn fall(&self, now: f64, home: &impl Fn(usize) -> f64, pieces: &[Piece], poses: &mut [Pose]) {
        let Some(hits) = &self.hits else { return };
        let Some(film) = Film::new(&hits.film, hits.bodies) else { return };
        for piece in 0..poses.len() {
            if self.breaks.cells(piece).is_some() {
                continue;
            }
            let before = poses[piece];
            let Some(found) = hits.collisions.poses(&film, piece, now, &before) else { continue };
            let Some(&[x, y, z, a, b, c, d]) = found.first() else { continue };
            let middle = pieces[piece].block.middle();
            let pose = left(&Pose::turned([x, y, z], [a, b, c, d], middle), home(piece));
            poses[piece] = Pose { faded: before.faded, ..pose };
            for (person, own) in pieces.iter().enumerate() {
                if own.rides == Some(piece) {
                    poses[person] = poses[piece];
                }
            }
        }
    }

    /// Who stands on a chunk goes with that.
    fn ride(&self, pieces: &[Piece], poses: &mut [Pose]) {
        for own in &self.now {
            for (person, piece) in pieces.iter().enumerate() {
                if piece.rides != Some(own.piece) {
                    continue;
                }
                let middle = piece.block.middle();
                let feet = [middle[0], piece.block.low[1], middle[2]];
                let on = self.breaks.chunk_at(own.piece, feet);
                if let Some(on) = on.and_then(|on| own.chunks.get(on)) {
                    poses[person] = on_it(on, feet, poses[person].faded);
                }
            }
        }
    }

    /// Whose floor was let go does not stand on it as if nothing had happened: they fall over,
    /// towards its middle, and get up again on the way home. After `at_apart`, which has put the
    /// floors into *poses*; *standers*: all who are there, pieces alone or small things on one.
    pub fn topple(&mut self, show: &Apart, seconds: f64, standers: &[Stander], poses: &mut [Pose]) {
        let (Some(hits), Some((now, gone))) = (&self.hits, show.times.at(seconds)) else { return };
        let pieces = &show.flight.pieces;
        for own in standers.iter().filter(|own| !own.is_solid) {
            let rides = || pieces.get(own.number).and_then(|piece| piece.rides);
            let Some(floor) = own.host.or_else(rides) else { continue };
            let Some(falls) = hits.collisions.falls(floor) else { continue };
            // Who falls on their own already does so.
            if self.beside.iter().any(|other| other.0 == own.number) {
                continue;
            }
            let middle = own.block.middle();
            let first = [middle[0], own.block.low[1], middle[2]];
            let feet = plus(first, own.gone);
            let since = now - falls - TOPPLES * by_chance(first);
            let home = show.flight.home(floor, gone).unwrap_or(1.0);
            let angle = fallen(since, home);
            if angle <= 0.0 {
                continue;
            }
            let chunk = self.breaks.chunk_at(floor, middle);
            let cells = chunk.zip(self.breaks.cells(floor));
            let under = cells.map_or(pieces[floor].block, |(chunk, cells)| cells.block(chunk));
            let toward = under.middle();
            if own.host.is_none() {
                poses[own.number] = tipped(&poses[own.number], &own.block, feet, toward, angle);
                continue;
            }
            let there = self.now.iter().find(|own| own.piece == floor);
            let there = there.zip(chunk).and_then(|(own, chunk)| own.chunks.get(chunk));
            let pose = there.map_or(poses[floor], |own| on_it(own, feet, poses[floor].faded));
            let mut pose = tipped(&pose, &own.block, feet, toward, angle);
            pose.way = minus(pose.way, poses[floor].way);
            // Without a turn of its own it would have that of its piece.
            pose.spin = pose.spin.or(Some(Spin { axis: [0.0, 1.0, 0.0], pivot: STILL }));
            self.beside.push((own.number, pose));
        }
    }

    /// What is in chunks at the second *now* of the show, when that has its pieces there.
    fn chunks(&self, now: f64, poses: &[Pose]) -> Vec<InChunks> {
        let pieces = || self.breaks.pieces.iter().zip(&self.homes);
        let film = self.hits.as_ref().and_then(|hits| {
            Film::new(&hits.film, hits.bodies).map(|film| (&hits.collisions, film))
        });
        let all = |found: &[[f64; 7]], homes: &[Way]| {
            found.iter().zip(homes).map(|(&own, &home)| chunk(own, home)).collect()
        };
        let is_apart = |own: &Broken| match own.when.closed {
            Some(closed) => now < closed,
            None => own.when.opens_at().is_some_and(|opens| now > opens),
        };
        // They stay until it is in chunks, also while it falls in one.
        let cracked = |own: &Broken| {
            let [begins, goes] = own.cracks.filter(|own| own[0] < now)?;
            let is_whole = film.is_some() || !is_apart(own);
            is_whole.then(|| smooth((now - begins) / (goes - begins)).max(SEEN))
        };
        let is_seen = |own: &Broken| cracked(own).is_some() || film.is_none() && is_apart(own);
        let mut found = vec![[0.0; 7]; self.homes.iter().map(Vec::len).sum()];
        if self.breaks.pieces.iter().any(is_seen) {
            let rows: Vec<Row> = pieces().map(|(own, _)| row(&poses[own.piece])).collect();
            if self.breaks.shards.at(now, &rows, &mut found).is_none() {
                return Vec::new();
            }
        }
        let mut rest = &found[..];
        let mut apart = Vec::new();
        for (number, (own, homes)) in pieces().enumerate() {
            let (found, more) = rest.split_at(homes.len());
            rest = more;
            let fallen = film.as_ref().and_then(|(collisions, film)| {
                collisions.poses(film, own.piece, now, &poses[own.piece])
            });
            if let Some(fallen) = fallen {
                apart.push(InChunks {
                    piece: own.piece,
                    chunks: all(&fallen, homes),
                    cracked: 0.0,
                });
            } else if let Some(cracked) = cracked(own) {
                let held = self.breaks.shards.held(number, &row(&poses[own.piece]));
                apart.push(InChunks { piece: own.piece, chunks: all(&held, homes), cracked });
            } else if is_seen(own) {
                let chunks = all(found, homes);
                apart.push(InChunks { piece: own.piece, chunks, cracked: 0.0 });
            }
        }
        apart
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::breaks::Whole;
    use crate::chunks::When;
    use std::collections::BTreeSet;

    #[test]
    fn a_piece_cracks_where_it_stands_and_then_breaks() {
        let block = Block { low: [0.0; 3], high: [8.0, 8.0, 0.4] };
        let blocks = [block];
        let whole = Whole {
            blocks: &blocks,
            triangles: 100,
            storeys: 1,
            spared: &BTreeSet::new(),
            size: 10.0,
        };
        let when = When { opens: Some(3.0), ..When::default() };
        let mut breaks = Breaks::new(&whole, &crate::stone::OF_117, |_| false, |_| Some(when));
        breaks.pieces[0].cracks = Some([2.0, 3.0]);
        let own = Ruins::new(breaks);
        let at = |now: f64| own.chunks(now, &[HOME]).first().map(|own| own.cracked);
        assert_eq!([at(1.9), at(3.1)], [None, Some(0.0)]);
        assert!(at(2.2).unwrap() < at(2.8).unwrap() && at(3.0) == Some(1.0));
        let there = &own.chunks(2.5, &[HOME])[0].chunks;
        assert!(there.iter().all(|own| own[..6].iter().all(|own| own.abs() < 1e-12)));
    }

    #[test]
    fn one_falls_with_the_floor_and_stands_again_at_home() {
        assert_eq!([fallen(-1.0, 0.0), fallen(0.0, 0.0)], [0.0, 0.0], "not before");
        assert!(fallen(0.4, 0.0) > 0.5 && fallen(0.4, 0.0) < FALLEN);
        assert_eq!([fallen(9.0, 0.0), fallen(9.0, 1.0)], [FALLEN, 0.0]);
        assert!(fallen(9.0, 0.5) < FALLEN && fallen(9.0, 0.5) > 0.0);
    }

    #[test]
    fn who_loses_their_floor_lies_on_it_however_it_has_turned() {
        let (feet, head) = ([3.0, 1.0, 0.0], [3.0, 2.8, 0.0]);
        // 0.4 from front to back: with their back on the floor, their middle is 0.2 over it.
        let body = Block { low: [2.8, 1.0, -0.3], high: [3.2, 2.8, 0.3] };
        let there = |pose: &Pose, point: Way| {
            let shift = pose.spin.map_or(STILL, |own| own.shift(pose.angle, point));
            plus(plus(point, pose.way), shift)
        };
        let is_near = |a: Way, b: Way| minus(a, b).iter().all(|own| own.abs() < 1e-9);
        // The floor has only come down: they lie with the head towards its middle.
        let level = Pose { way: [0.0, -1.0, 0.0], faded: 0.25, ..HOME };
        let lies = tipped(&level, &body, feet, [0.0, 1.0, 0.0], FALLEN);
        assert!(is_near(there(&lies, feet), [3.0, 0.2, 0.0]) && lies.faded == 0.25);
        assert!(is_near(there(&lies, head), [1.2, 0.2, 0.0]));
        // It has turned too: they are where that place of the floor is now.
        let turn = about([0.0, 0.0, 1.0], 0.7);
        let steep = Pose::turned([0.5, 2.0, 0.0], turn, [0.0, 1.0, 0.0]);
        let lies = tipped(&steep, &body, feet, [0.0, 1.0, 0.0], FALLEN);
        assert!(is_near(there(&lies, feet), there(&steep, [3.0, 1.2, 0.0])));
        assert!(is_near(there(&lies, head), there(&steep, [1.2, 1.2, 0.0])));
        // Not yet begun: as they stood.
        let stands = tipped(&steep, &body, feet, [0.0, 1.0, 0.0], 0.0);
        assert!(is_near(there(&stands, head), there(&steep, head)));
    }

    #[test]
    fn a_chunk_comes_home_and_takes_along_who_stands_on_it() {
        let turn = about([0.0, 0.0, 1.0], 1.0);
        let own = [2.0, 0.0, 0.0, turn[0], turn[1], turn[2], turn[3], 5.0, 1.0, 0.0];
        let there = homeward(&own, 1.0);
        assert!(there[..6].iter().all(|value| value.abs() < 1e-12) && there[7..] == own[7..]);
        let half = homeward(&own, 0.5);
        assert!((half[0] - 1.0).abs() < 1e-12 && (half[6] - 0.25_f64.cos()).abs() < 1e-12);
        let pose = on_it(&own, [6.0, 1.0, 0.0], 0.0);
        assert!((pose.way[0] - (2.0 + 1.0_f64.cos() - 1.0)).abs() < 1e-12);
        assert!((pose.way[1] - 1.0_f64.sin()).abs() < 1e-12);
    }
}
