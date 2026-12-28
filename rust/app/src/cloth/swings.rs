//! Steps the cloth in a thread of its own. The picture asks for the next step and takes the one
//! before it: a picture late, which nobody sees, and no picture waits. While a step takes longer
//! than a picture, the next one covers the time of both, as the games do with a slow picture.
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use anno_cloth::moving::{Felt, Moving};
use anno_cloth::solver::{Carry, Place};
use anno_cloth::strips::{Look, strip};
use anno_files::cloth::Rules;
use anno_files::cloth::ropes::Ropes;
use anno_render::matrix::{Matrix, back, moved, times};
use anno_render::renderer::Renderer;

use super::{Laid, Woven};

/// Metres: such a step is only rounding.
const LITTLE: f32 = 1e-3;

/// The corners of one mesh on the card.
pub struct Drawn {
    first: usize,
    each: usize,
    /// All that its corners have, as they are now.
    now: Vec<f32>,
    /// The first corner of its ropes, and the two particles of each piece.
    ropes: usize,
    ends: Vec<[u32; 2]>,
    /// Where the ends are.
    points: Vec<[[f64; 3]; 2]>,
    /// The middle of each shape that it hangs on, in the view; empty: another one steps for it.
    pub shapes: Vec<Option<[f64; 3]>>,
    rules: Option<Ropes>,
    again: Vec<(u32, u32)>,
}

/// One mesh as the thread knows it.
struct Shown {
    /// Which of the simulations it shows.
    shows: usize,
    /// Where it stands in the game.
    stands: [f64; 3],
    place: Place,
    view: Matrix,
    /// The particle of each corner, or that and all particles where its normal is turned round.
    corners: Vec<u32>,
    each: usize,
    now: Vec<f32>,
    ends: Vec<[u32; 2]>,
    /// How much lower the ground has each corner, and each end of its ropes; empty: none.
    lowered: Vec<f32>,
    ends_lowered: Vec<[f32; 2]>,
}

/// What goes into the thread.
pub struct Stepped {
    cloths: Vec<Moving>,
    /// The piece that each simulation is of: what that feels it feels.
    of: Vec<usize>,
    shown: Vec<Shown>,
    rules: Rules,
    /// The steps so far.
    count: usize,
}

struct Wanted {
    seconds: f64,
    wind: [f64; 2],
    /// `Cloths::seen`.
    seen: Option<([f64; 3], f64)>,
    felt: Vec<Option<Felt>>,
    /// Of each cloth how its shapes are carried off in the view, as seen from it.
    carries: Vec<Vec<Option<Matrix>>>,
    damage: u8,
}

/// *own*, which is of the view, in the space of what stands there as *view* says.
fn inside(own: &Matrix, view: &Matrix) -> Option<Carry> {
    let all = times(&back(view)?, &times(own, view));
    Some(std::array::from_fn(|at| [all[4 * at], all[4 * at + 1], all[4 * at + 2]]))
}

type Ready = Vec<(Vec<f32>, Vec<[[f64; 3]; 2]>)>;

/// The two sides of the *woven* cloth, whose corners are *laid* in the model.
pub(super) fn laid(woven: Woven, laid: &Laid) -> Option<(Vec<Drawn>, Stepped)> {
    let Woven { rules, ropes, pieces, .. } = woven;
    let each = laid.each;
    let mut own =
        Stepped { cloths: Vec::new(), of: Vec::new(), shown: Vec::new(), rules, count: 0 };
    let mut simulations = std::collections::HashMap::new();
    let mut drawn = Vec::new();
    for (number, piece) in pieces.iter().enumerate() {
        let shows = match simulations.get(&piece.shows) {
            Some(&known) if piece.shows != number => known,
            _ => {
                let is_shared = pieces[number + 1..].iter().any(|other| other.shows == number);
                let sheet = &piece.sheet;
                let made = Moving::of(sheet, &piece.says, &piece.stands, &rules, is_shared);
                let Some(made) = made else { continue };
                own.cloths.push(made);
                own.of.push(drawn.len());
                simulations.insert(number, own.cloths.len() - 1);
                own.cloths.len() - 1
            }
        };
        let first = piece.first as usize;
        let ropes_at = piece.sheet.particle.len();
        let all = ropes_at + 4 * piece.sheet.ropes.len();
        let now = laid.numbers.get(first * each..(first + all) * each)?.to_vec();
        let place = Place::new(&piece.view);
        // The faces wind as in the .rdm; where the normal of its file lies against that, it stays so.
        let mut rest = now[..ropes_at * each].to_vec();
        let cloth = &mut own.cloths[shows];
        let count = cloth.particles().len() as u32;
        cloth.show(&place, &piece.sheet.particle, each, &mut rest)?;
        let is_against = |(own, rest): (&[f32], &[f32])| {
            own[5..8].iter().zip(&rest[5..8]).map(|(a, b)| a * b).sum::<f32>() < 0.0
        };
        let against = now.chunks_exact(each).zip(rest.chunks_exact(each)).map(is_against);
        let low = |(own, rest): (&[f32], &[f32])| rest[1] - own[1];
        let mut lowered: Vec<f32> =
            now.chunks_exact(each).zip(rest.chunks_exact(each)).map(low).collect();
        if lowered.iter().all(|own| own.abs() < LITTLE) {
            lowered.clear();
        }
        let of_end = |at: u32| lowered.get(at as usize).copied().unwrap_or(0.0);
        let ends_lowered = piece.sheet.ropes.iter().map(|own| own.0.map(of_end)).collect();
        let corners = piece.sheet.particle.iter().zip(against);
        let corners = corners.map(|(&at, turns)| at + if turns { count } else { 0 }).collect();
        let steps = own.of.get(shows) == Some(&drawn.len());
        let seen = |own: [f64; 3]| {
            let [x, y, z, _] = moved(&piece.view, own);
            [x, y, z]
        };
        let shapes = own.cloths[shows].hangs_on().into_iter().map(|own| own.map(seen));
        let shapes = shapes.filter(|_| steps).collect();
        let on = |at: u32| piece.sheet.particle[at as usize];
        let ends: Vec<_> = piece.sheet.ropes.iter().map(|own| own.0.map(on)).collect();
        let range = piece.first..piece.first + all as u32;
        let again = laid.again.iter().filter(|own| range.contains(&own.0));
        drawn.push(Drawn {
            first,
            each,
            now: now.clone(),
            ropes: ropes_at,
            ends: ends.clone(),
            points: Vec::new(),
            shapes,
            rules: ropes,
            again: again.map(|&(from, new)| (from - piece.first, new)).collect(),
        });
        let now = rest;
        own.shown.push(Shown {
            shows,
            stands: piece.stands.position,
            place,
            view: piece.view,
            corners,
            each,
            now,
            ends,
            lowered,
            ends_lowered,
        });
    }
    (!drawn.is_empty()).then_some((drawn, own))
}

impl Shown {
    fn ends(&self, cloth: &Moving) -> Vec<[[f64; 3]; 2]> {
        let at = |own: u32| {
            let [x, y, z, _] = moved(&self.view, cloth.particles()[own as usize]);
            [x, y, z]
        };
        let lowered = |(own, low): (&[u32; 2], &[f32; 2])| {
            let mut found = own.map(at);
            (0..2).for_each(|end| found[end][1] -= f64::from(low[end]));
            found
        };
        self.ends.iter().zip(&self.ends_lowered).map(lowered).collect()
    }
}

/// The level that each is stepped on next, as both games choose it (1800: 0x141d88637 to 0x141d88683 and 0x141d865a5,
/// 117: 0x14acf748b and 0x14acd6350): one nearer to the one that it *wants* when it is *time*; and while all of them
/// *cost* more than *most*, each one lower.
fn next(
    levels: &[usize],
    wants: &[usize],
    time: bool,
    most: usize,
    cost: impl Fn(usize, usize) -> usize,
) -> Vec<usize> {
    let one = |(&own, &wants): (&usize, &usize)| match own.cmp(&wants) {
        std::cmp::Ordering::Less if time => own + 1,
        std::cmp::Ordering::Greater if time => own - 1,
        _ => own,
    };
    let mut found: Vec<usize> = levels.iter().zip(wants).map(one).collect();
    if found.iter().enumerate().map(|(at, &level)| cost(at, level)).sum::<usize>() > most {
        found.iter_mut().for_each(|own| *own = own.saturating_sub(1));
    }
    found
}

impl Stepped {
    /// Each as fine as its distance wants it; pieces that show one simulation take the finest of theirs.
    fn chooses(&mut self, (eye, scale): ([f64; 3], f64)) {
        let mut wants = vec![0; self.cloths.len()];
        for own in &self.shown {
            let far = (0..3).map(|at| (eye[at] - own.stands[at]).powi(2)).sum::<f64>().sqrt();
            wants[own.shows] = self.rules.level(far, scale).max(wants[own.shows]);
        }
        for (own, cloth) in wants.iter_mut().zip(&self.cloths) {
            *own = (*own).min(cloth.finest());
        }
        let levels: Vec<usize> = self.cloths.iter().map(Moving::level).collect();
        let cost = |at: usize, level: usize| self.cloths[at].costs(level);
        let found = next(&levels, &wants, self.count.is_multiple_of(self.rules.seldom), self.rules.most, cost);
        self.cloths.iter_mut().zip(found).for_each(|(own, level)| own.goes_to(level));
        self.count += 1;
    }

    fn step(&mut self, wanted: &Wanted) -> Ready {
        if let Some(seen) = wanted.seen {
            self.chooses(seen);
        }
        for (cloth, &of) in self.cloths.iter_mut().zip(&self.of) {
            let felt = wanted.felt.get(of).and_then(Option::as_ref);
            // What lies there goes flat again.
            cloth.damaged(if felt.is_some_and(|own| own.lies) { 0 } else { wanted.damage });
            let view = &self.shown[of].view;
            let carries = wanted.carries.get(of).into_iter().flatten();
            let carries = carries.map(|own| own.as_ref().and_then(|own| inside(own, view)));
            cloth.carries(&carries.collect::<Vec<_>>());
            cloth.step(wanted.seconds, wanted.wind, felt);
        }
        let cloths = &mut self.cloths;
        let shown = self.shown.iter_mut().map(|own| {
            // What does not fit was refused when it was laid.
            let _ = cloths[own.shows].show(&own.place, &own.corners, own.each, &mut own.now);
            for (corner, low) in own.now.chunks_exact_mut(own.each).zip(&own.lowered) {
                corner[1] -= low;
            }
            (own.now.clone(), own.ends(&cloths[own.shows]))
        });
        shown.collect()
    }
}

impl Drawn {
    /// The middle of its corners.
    pub fn middle(&self) -> [f64; 3] {
        let all = self.now.chunks_exact(self.each);
        let share = 1.0 / all.len().max(1) as f64;
        all.fold([0.0; 3], |sum, own| {
            std::array::from_fn(|axis| sum[axis] + share * f64::from(own[axis]))
        })
    }

    pub fn has_ropes(&self) -> bool {
        !self.ends.is_empty() && self.rules.is_some()
    }

    /// Turn its ropes to the camera.
    pub fn faces(&mut self, look: Option<&Look>) {
        let (Some(look), Some(rules)) = (look, &self.rules) else { return };
        let corners = self.now[self.ropes * self.each..].chunks_exact_mut(self.each);
        let strips = self.points.iter().flat_map(|&[a, b]| strip(a, b, look, rules));
        for (corner, (at, normal)) in corners.zip(strips) {
            corner[..3].copy_from_slice(&at.map(|own| own as f32));
            corner[5..8].copy_from_slice(&normal.map(|own| own as f32));
        }
    }

    /// To the card with it. *turned*: only its ropes are others.
    /// *casts*: the shadows are to be drawn anew.
    pub fn brings(&self, card: &mut Renderer, turned: bool, casts: bool) {
        let (first, each) = (if turned { self.ropes } else { 0 }, self.each);
        card.moves_corners(self.first + first, &self.now[first * each..], casts);
        for &(from, new) in self.again.iter().filter(|own| own.0 as usize >= first) {
            let own = from as usize * each;
            card.moves_corners(new as usize, &self.now[own..own + each], false);
        }
    }
}

pub struct Swings {
    asks: Sender<Wanted>,
    ready: Receiver<Ready>,
    /// It has not answered yet, and so many seconds wait since.
    works: bool,
    waits: f64,
    /// A check waits for every step, so that it is the same each time.
    is_check: bool,
}

impl Swings {
    pub fn new(mut stepped: Stepped) -> Self {
        let (asks, asked) = channel::<Wanted>();
        let (gives, ready) = channel();
        // It ends when the model that asks is gone.
        thread::spawn(move || {
            for wanted in asked {
                if gives.send(stepped.step(&wanted)).is_err() {
                    return;
                }
            }
        });
        // But not one of the times: that has to be as in the window.
        let has = |word: &str| std::env::args().any(|own| own == word);
        let is_check = has("--check") && !has("--times");
        Self { asks, ready, works: false, waits: 0.0, is_check }
    }

    pub fn go(
        &mut self,
        seconds: f64,
        wind: [f64; 2],
        seen: Option<([f64; 3], f64)>,
        (felt, carries): (Vec<Option<Felt>>, Vec<Vec<Option<Matrix>>>),
        damage: u8,
    ) {
        self.waits += seconds;
        if !self.works {
            let seconds = std::mem::take(&mut self.waits);
            self.works =
                self.asks.send(Wanted { seconds, wind, seen, felt, carries, damage }).is_ok();
        }
    }

    /// Whether *drawn* have a new step now.
    pub fn fetch(&mut self, drawn: &mut [Drawn]) -> bool {
        let ready = if self.is_check && self.works {
            self.ready.recv().ok()
        } else {
            self.ready.try_recv().ok()
        };
        let Some(ready) = ready else { return false };
        self.works = false;
        for (own, (now, points)) in drawn.iter_mut().zip(ready) {
            own.now[..now.len()].copy_from_slice(&now);
            own.points = points;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_go_one_by_one_and_together_down() {
        let cost = |_: usize, level: usize| 10 * level;
        assert_eq!(next(&[7, 0, 3], &[2, 5, 3], true, 1000, cost), [6, 1, 3]);
        assert_eq!(next(&[7, 0, 3], &[2, 5, 3], false, 1000, cost), [7, 0, 3]);
        assert_eq!(next(&[7, 0, 3], &[7, 0, 3], false, 99, cost), [6, 0, 2]);
    }
}
