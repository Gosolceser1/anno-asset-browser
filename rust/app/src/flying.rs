//! The broken pieces of Anno 117 on bones: each piece of the two pictures of movement is one
//! (functions_vat2.fxh, rigid; app/vertex_animation_117.py says how that was proven). The shader blends the corners of two key
//! frames; the blend of the two matrices gives the same places.
//!
//! Without a sequence the flight begins again together with its dust (`Smoke::repeats`). OPEN: the
//! camera is not framed on the flight.
//!
//! In each of the five files under `library/effects/earth` all pieces end at one place, 2 units under the hit: there
//! the ground of the game hides them. Here nothing does, so a piece is not there any more from then on.
use std::collections::HashMap;

use anno_files::game::Game;
use anno_files::layers::Pieces as Flying;
use anno_files::parts::Part;
use anno_files::rdm::{self, half};
use anno_files::skeleton::{Matrix, product};

use crate::figure::{GONE, UNMOVED};

const EVEN: f64 = 1e-3; // of a key frame, for what is rounded
const ALIKE: f64 = 2e-3; // of how far a file lets its pieces go: so near, two places are the same
const BACK: f64 = 4.0; // key frames between the three that say how a piece falls on

/// A picture of movement: four numbers a texel.
pub struct Movement {
    pub wide: usize,
    pub high: usize,
    texels: Vec<[f32; 4]>,
}

impl Movement {
    /// From a DDS of half floats without smaller levels; None: another file.
    pub fn read(dds: &[u8]) -> Option<Self> {
        let long =
            |at: usize| Some(u32::from_le_bytes(dds.get(at..at + 4)?.try_into().ok()?) as usize);
        const HALF_FLOATS: usize = 113; // D3DFMT_A16B16G16R16F
        if !dds.starts_with(b"DDS ") || long(84)? != HALF_FLOATS {
            return None;
        }
        let (high, wide) = (long(12)?, long(16)?);
        let size = wide.checked_mul(high)?.checked_mul(8)?;
        let raw = dds.get(128..128usize.checked_add(size)?).filter(|own| !own.is_empty())?;
        let texel = |raw: &[u8; 8]| {
            std::array::from_fn(|at| half(u16::from_le_bytes([raw[2 * at], raw[2 * at + 1]])))
        };
        Some(Self { wide, high, texels: raw.as_chunks().0.iter().map(texel).collect() })
    }

    /// That of a column and a row, both of which it has.
    pub fn texel(&self, column: usize, row: usize) -> [f64; 4] {
        self.texels[row * self.wide + column].map(f64::from)
    }

    /// The texel at that part of its width and height; outside it is that at the edge.
    pub fn at(&self, u: f64, v: f64) -> [f64; 4] {
        let place = |part: f64, size: usize| ((part * size as f64).max(0.0) as usize).min(size - 1);
        self.texels[place(v, self.high) * self.wide + place(u, self.wide)].map(f64::from)
    }
}

struct Kind {
    flying: Flying,
    places: Movement,
    turns: Movement,
}

/// A piece: its material, its column, where that begins, and its middle.
#[derive(Clone)]
struct Piece {
    kind: usize,
    u: f64,
    v: f64,
    pivot: [f64; 3],
    /// Half of the diagonal of its box, in the space of its mesh.
    half: f64,
    /// The last key frame before the file puts it away; None: it is there until the end.
    ends: Option<f64>,
}

pub struct Flight {
    kinds: Vec<Kind>,
    pieces: Vec<Piece>,
    /// The bone of each corner of each mesh; 0: it does not fly.
    pub corners: Vec<Vec<usize>>,
    pub flips_z: bool,
    /// No sequence says when it begins: it is shown again and again.
    is_again: bool,
    /// So many seconds after it began; 0: at once when it is over.
    pub again: f64,
    /// What the file puts away falls on, as if there were no ground: a look of the viewer.
    pub falls_on: bool,
}

/// Whether something of the *part* may fly.
pub fn may(part: &Part) -> bool {
    part.materials.iter().any(|own| own.layers.pieces.is_some())
}

impl Flight {
    /// That of the *part* with its mesh, which has to be read again for it.
    pub fn of(game: &Game, part: &Part) -> Result<Option<(Self, rdm::Model)>, String> {
        if !may(part) {
            return Ok(None);
        }
        let (mut kinds, mut of_material) = (Vec::new(), Vec::new());
        for own in part.materials.iter() {
            let found = own.layers.pieces.clone();
            of_material.push(found.as_ref().map(|_| kinds.len()));
            if let Some(flying) = found {
                let read = |name: &str| {
                    let found = Movement::read(&game.bytes(name)?);
                    found.ok_or(format!("{name}: not a picture of movement"))
                };
                let (places, turns) = (read(&flying.position)?, read(&flying.rotation)?);
                kinds.push(Kind { flying, places, turns });
            }
        }
        if kinds.is_empty() {
            return Ok(None);
        }
        let mesh = rdm::read(&game.bytes(&part.mesh)?, true)
            .map_err(|why| format!("{}: {why:?}", part.mesh))?;
        let (mut pieces, mut known) = (Vec::new(), HashMap::new());
        let mut corners = Vec::new();
        let mut boxes: Vec<[[f64; 3]; 2]> = Vec::new();
        for own in &mesh.meshes {
            let mut bones = vec![0; own.positions.len()];
            for group in &own.groups {
                let Some(&Some(kind)) = of_material.get(group.material as usize) else { continue };
                let flying: &Flying = &kinds[kind].flying;
                let indices = own.indices.iter().skip(group.first as usize);
                for &corner in indices.take(group.count as usize) {
                    let at = corner as usize;
                    let (Some(&[u, v]), Some(&pivot)) =
                        (own.second_uvs.get(at), own.pivots.get(at))
                    else {
                        return Err(format!("{}: its pieces are not marked", part.mesh));
                    };
                    let key = (kind, [u, v].map(f32::to_bits), pivot.map(f32::to_bits));
                    let next = pieces.len() + 1;
                    let bone = *known.entry(key).or_insert(next);
                    if bone == next {
                        let ([low, high], signs) = (flying.pivots, signs(flying)[0]);
                        let middle =
                            |at: usize| (f64::from(pivot[at]) * (high - low) + low) * signs[at];
                        let v = f64::from(v);
                        pieces.push(Piece {
                            kind,
                            u: u.into(),
                            v: if flying.is_v_flipped { 1.0 - v } else { v },
                            pivot: [0, 1, 2].map(middle),
                            half: 0.0,
                            ends: None,
                        });
                        boxes.push([[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]]);
                    }
                    bones[at] = bone;
                    let [low, high] = &mut boxes[bone - 1];
                    for (axis, &own) in own.positions[at].iter().enumerate() {
                        low[axis] = low[axis].min(own.into());
                        high[axis] = high[axis].max(own.into());
                    }
                }
            }
            corners.push(bones);
        }
        for (piece, [low, high]) in pieces.iter_mut().zip(&boxes) {
            let wide = low.iter().zip(high).map(|(low, high)| (high - low).powi(2)).sum::<f64>();
            piece.half = 0.5 * wide.sqrt();
        }
        let flips_z = kinds[0].flying.is_z_flipped;
        if kinds.iter().any(|own: &Kind| own.flying.is_z_flipped != flips_z) {
            return Err(format!("{}: only some of its pieces are mirrored", part.cfg));
        }
        put_away(&kinds, &mut pieces);
        let is_again = part.sequence.is_none();
        let own = Self { kinds, pieces, corners, flips_z, is_again, again: 0.0, falls_on: false };
        Ok(Some((own, mesh)))
    }

    pub fn bones(&self) -> usize {
        self.pieces.len() + 1
    }

    /// The middle of the piece that has that *bone*, before it flies.
    pub fn middle(&self, bone: usize) -> [f64; 3] {
        self.pieces[bone - 1].pivot
    }

    /// Half of the diagonal of the box around that piece.
    pub fn half(&self, bone: usize) -> f64 {
        self.pieces[bone - 1].half
    }

    /// Whether no sequence says when it begins.
    pub fn repeats(&self) -> bool {
        self.is_again
    }

    /// How long the longest movement takes.
    pub fn seconds(&self) -> f64 {
        self.kinds.iter().map(|own| 1.0 / own.flying.speed).fold(0.0, f64::max)
    }

    /// Where each bone is after so many *seconds*, in the space of the mesh.
    pub fn pose(&self, seconds: f64) -> Vec<Matrix> {
        let seconds = seconds.max(0.0);
        let seconds = match (self.is_again, self.again > 0.0) {
            (false, _) => seconds,
            (true, true) => seconds % self.again,
            (true, false) => seconds % self.seconds(),
        };
        let stands = |own: &Piece| {
            let kind = &self.kinds[own.kind];
            let now = kind.flying.speed * seconds * kind.flying.frames;
            match own.ends.filter(|&ends| now > ends) {
                None => kind.stand(own, seconds),
                Some(ends) if self.falls_on => kind.falls(own, ends, now - ends),
                Some(_) => GONE,
            }
        };
        std::iter::once(UNMOVED).chain(self.pieces.iter().map(stands)).collect()
    }
}

/// FixCoordinateSystem: what is turned around of a vector, and of the first three numbers of a
/// turn.
fn signs(own: &Flying) -> [[f64; 3]; 2] {
    match own.axis {
        0 => [[-1.0, 1.0, -1.0], [-1.0, 1.0, -1.0]],
        1 => [[-1.0, 1.0, 1.0], [1.0, -1.0, -1.0]],
        _ => [[1.0; 3]; 2],
    }
}

/// The two key frames around that second, as parts of the height, and how far from the first to
/// the second it is.
fn frames(own: &Flying, seconds: f64) -> ([f64; 2], f64) {
    let one = 1.0 / own.frames;
    let now = own.speed * seconds;
    let [now, next] = [now, now + one].map(|at| {
        let at = if own.is_looped { at.rem_euclid(1.0) } else { at.min(1.0 - one) };
        at * own.frames
    });
    let [first, second] = [now, next].map(|at| (at + EVEN).floor());
    let between = if own.is_smooth { (now - first).max(0.0) } else { 0.0 };
    ([first / own.frames, second / own.frames], between)
}

/// Find out which *pieces* the files put away, and when: several end at one place.
fn put_away(kinds: &[Kind], pieces: &mut [Piece]) {
    for (number, kind) in kinds.iter().enumerate().filter(|own| !own.1.flying.is_looped) {
        let ([low, high], last) = (kind.flying.positions, kind.flying.frames - 1.0);
        let near = ALIKE * (high - low).abs();
        let alike = |a: [f64; 3], b: [f64; 3]| (0..3).all(|at| (a[at] - b[at]).abs() < near);
        let place = |own: &Piece, frame: f64| kind.place(own, own.v + frame / kind.flying.frames);
        let of_kind = pieces.iter().enumerate().filter(|own| own.1.kind == number);
        let ends: Vec<_> = of_kind.map(|(at, own)| (at, own.u, place(own, last))).collect();
        for &(at, column, end) in &ends {
            if !ends.iter().any(|own| own.1 != column && alike(own.2, end)) {
                continue;
            }
            let mut frame = last;
            while frame >= 0.0 && alike(place(&pieces[at], frame), end) {
                frame -= 1.0;
            }
            pieces[at].ends = Some(frame);
        }
    }
}

/// One turn after the other, *first* first: x, y, z and w of each.
fn together(first: [f64; 4], then: [f64; 4]) -> [f64; 4] {
    let ([a, b, c, d], [x, y, z, w]) = (then, first);
    [
        d * x + a * w + b * z - c * y,
        d * y - a * z + b * w + c * x,
        d * z + a * y - b * x + c * w,
        d * w - a * x - b * y - c * z,
    ]
}

/// What was turned like *was* and is like *now* after one step, so many *steps* later.
fn turned_on(was: [f64; 4], now: [f64; 4], steps: f64) -> [f64; 4] {
    let [x, y, z, w] = together([-was[0], -was[1], -was[2], was[3]], now);
    let side = if w < 0.0 { -1.0 } else { 1.0 }; // the short way round
    let sin = (x * x + y * y + z * z).sqrt();
    if sin < 1e-6 {
        return now;
    }
    let (about, over) = (sin.atan2(side * w) * steps).sin_cos();
    let axis = side * about / sin;
    together(now, [x * axis, y * axis, z * axis, over])
}

/// A piece around *pivot* that stands at *place*, turned by that x, y, z and w.
fn stood(place: [f64; 3], [x, y, z, w]: [f64; 4], pivot: [f64; 3]) -> Matrix {
    let turned: Matrix = [
        1.0 - 2.0 * (y * y + z * z),
        2.0 * (x * y + z * w),
        2.0 * (x * z - y * w),
        0.0,
        2.0 * (x * y - z * w),
        1.0 - 2.0 * (x * x + z * z),
        2.0 * (y * z + x * w),
        0.0,
        2.0 * (x * z + y * w),
        2.0 * (y * z - x * w),
        1.0 - 2.0 * (x * x + y * y),
        0.0,
        place[0],
        place[1],
        place[2],
        1.0,
    ];
    let mut out = UNMOVED;
    (0..3).for_each(|at| out[12 + at] = -pivot[at]);
    product(&turned, &out)
}

impl Kind {
    fn stand(&self, piece: &Piece, seconds: f64) -> Matrix {
        let ([now, next], between) = frames(&self.flying, seconds);
        let one = self.at(piece, now);
        if between == 0.0 {
            return one;
        }
        let other = self.at(piece, next);
        std::array::from_fn(|at| one[at] + (other[at] - one[at]) * between)
    }

    fn at(&self, piece: &Piece, frame: f64) -> Matrix {
        let v = piece.v + frame;
        stood(self.place(piece, v), self.turn(piece, v), piece.pivot)
    }

    /// Where the middle of it is in that part of the height, and how it is turned: x, y, z, w.
    fn place(&self, piece: &Piece, v: f64) -> [f64; 3] {
        let ([low, high], [signs, _]) = (self.flying.positions, signs(&self.flying));
        let place = self.places.at(piece.u, v);
        [0, 1, 2].map(|at| (place[at] * (high - low) + low) * signs[at])
    }

    fn turn(&self, piece: &Piece, v: f64) -> [f64; 4] {
        let turn = self.turns.at(piece.u, v).map(|one| one * 2.0 - 1.0);
        let [_, [a, b, c]] = signs(&self.flying);
        [turn[0] * a, turn[1] * b, turn[2] * c, turn[3]]
    }

    /// So many key frames *over* the last one that it has, where it would be then: it goes on, is
    /// pulled down and turns as it did.
    fn falls(&self, piece: &Piece, ends: f64, over: f64) -> Matrix {
        let row = |back: f64| piece.v + (ends - back).max(0.0) / self.flying.frames;
        let [here, before, first] =
            [0.0, BACK, 2.0 * BACK].map(|back| self.place(piece, row(back)));
        let mut place = here;
        for axis in 0..3 {
            // Only down: aside it would be nothing but what the file has rounded.
            let pull = here[axis] - 2.0 * before[axis] + first[axis];
            let pull = if axis == 1 { pull / (BACK * BACK) } else { 0.0 };
            let way = (here[axis] - before[axis]) / BACK + 0.5 * BACK * pull;
            place[axis] += over * (way + 0.5 * over * pull);
        }
        let turn = turned_on(self.turn(piece, row(1.0)), self.turn(piece, row(0.0)), over);
        stood(place, turn, piece.pivot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_at_its_end_or_begins_again() {
        let mut own = Flying {
            position: String::new(),
            rotation: String::new(),
            positions: [0.0, 1.0],
            pivots: [0.0, 1.0],
            frames: 4.0,
            speed: 0.5,
            axis: 2,
            is_z_flipped: false,
            is_v_flipped: false,
            is_looped: false,
            is_smooth: true,
        };
        assert_eq!(frames(&own, 0.25), ([0.0, 0.25], 0.5));
        assert_eq!(frames(&own, 9.0).0, [0.75, 0.75]);
        own.is_looped = true;
        assert_eq!(frames(&own, 1.75), ([0.75, 0.0], 0.5));
    }

    /// Two pieces that fall and turn for ten key frames, and are put away for the last two.
    fn falling() -> Flight {
        let flying = Flying {
            position: String::new(),
            rotation: String::new(),
            positions: [-2.0, 2.0],
            pivots: [0.0, 1.0],
            frames: 12.0,
            speed: 1.0,
            axis: 2,
            is_z_flipped: false,
            is_v_flipped: false,
            is_looped: false,
            is_smooth: true,
        };
        let numbers = |of: &dyn Fn(f64, f64) -> [f64; 4]| {
            let rows = (0..12).flat_map(|row| [(row, 0), (row, 1)]);
            let texels = rows.map(|(row, column)| of(f64::from(row), f64::from(column)));
            Movement {
                wide: 2,
                high: 12,
                texels: texels.map(|own| own.map(|at| at as f32)).collect(),
            }
        };
        let places = numbers(&|row, column| {
            let own = [0.1 * row + column, fallen(row), 0.0];
            let [x, y, z] = if row < 10.0 { own } else { [0.0, -2.0, 0.0] };
            [x, y, z, 1.0].map(|at| (at + 2.0) / 4.0)
        });
        let turns = numbers(&|row, _| {
            let (sin, cos) = (0.05 * row).sin_cos(); // half of a tenth for each key frame
            [0.0, sin, 0.0, cos].map(|at| 0.5 * (at + 1.0))
        });
        let piece = |column: f64| Piece {
            kind: 0,
            u: (column + 0.5) / 2.0,
            v: 0.5 / 12.0,
            pivot: [0.0; 3],
            half: 0.0,
            ends: None,
        };
        let (kinds, mut pieces) =
            (vec![Kind { flying, places, turns }], [0.0, 1.0].map(piece).to_vec());
        put_away(&kinds, &mut pieces);
        let corners = Vec::new();
        Flight {
            kinds,
            pieces,
            corners,
            flips_z: false,
            is_again: false,
            again: 0.0,
            falls_on: false,
        }
    }

    fn fallen(row: f64) -> f64 {
        1.0 - 0.02 * row * row
    }

    #[test]
    fn what_a_file_puts_away_is_gone_or_falls_on() {
        let mut own = falling();
        assert!(own.pieces.iter().all(|own| own.ends == Some(9.0)));
        let height = |own: &Flight, row: f64| own.pose(row / 12.0)[1][13];
        assert!((height(&own, 9.0) - fallen(9.0)).abs() < 1e-5);
        assert_eq!(own.pose(9.5 / 12.0)[1..], [GONE; 2]);
        assert_eq!(own.pose(99.0)[1..], [GONE; 2]);
        own.falls_on = true;
        for row in [9.0, 9.5, 11.0, 20.0, 40.0] {
            assert!((height(&own, row) - fallen(row)).abs() < 1e-3 * row, "{row}");
            let pose = own.pose(row / 12.0)[2];
            assert!((pose[12] - 0.1 * row - 1.0).abs() < 1e-3, "{row}: {pose:?}");
            assert!((pose[0] - (0.1 * row).cos()).abs() < 1e-3, "{row}: {pose:?}");
            assert!((pose[8] - (0.1 * row).sin()).abs() < 1e-3, "{row}: {pose:?}");
        }
    }

    #[test]
    fn a_piece_that_lies_at_its_end_stays() {
        let mut own = falling();
        own.kinds[0].places.texels[22][0] = 0.9; // the last place of the first one is its own
        own.pieces.iter_mut().for_each(|own| own.ends = None);
        put_away(&own.kinds, &mut own.pieces);
        assert!(own.pieces.iter().all(|own| own.ends.is_none()));
    }

    #[test]
    fn a_picture_of_movement_is_read() {
        let mut dds = vec![0; 128];
        dds[..4].copy_from_slice(b"DDS ");
        (dds[12], dds[16], dds[84]) = (1, 2, 113);
        assert!(Movement::read(&dds).is_none());
        for one in [0x3c00_u16, 0, 0, 0, 0x4000, 0, 0, 0x3800] {
            dds.extend(one.to_le_bytes());
        }
        let own = Movement::read(&dds).unwrap();
        assert_eq!(
            [own.at(0.1, 0.0), own.at(9.0, 3.0)],
            [[1.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.5]]
        );
    }
}
