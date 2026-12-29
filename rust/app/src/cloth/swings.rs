//! Steps the cloth in a thread of its own. The picture asks for the next step and takes the one
//! before it: a picture late, which nobody sees, and no picture waits. While a step takes longer
//! than a picture, the next one covers the time of both, as the games do with a slow picture.
//!
//! In slow motion, which is ours, it still goes on by the time of whole pictures, and what is seen
//! glides from one step to the next (`Glides`): the games push a particle once in a step but
//! straighten its edges as often in a short step as in a long one, so that sails in many tiny steps
//! hang flat. The time of a step in Anno 1800: that of the picture, whole milliseconds, at most 66
//! (0x141d864af).
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use anno_cloth::moving::{Felt, Moving, carry};
use anno_cloth::solver::{Carry, Place};
use anno_cloth::strips::{Look, strip};
use anno_files::cloth::Rules;
use anno_files::cloth::furling::Furling;
use anno_files::cloth::ropes::Ropes;
use anno_render::matrix::{Matrix, back, moved, times};
use anno_render::renderer::Renderer;

use super::{Laid, Woven};
use crate::model::UNMOVED;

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
    /// The bone that moves it, and what brings the view into the space of its corners now.
    pub bone: Option<usize>,
    pub back: Matrix,
    /// That is another one than when its ropes were turned to the camera.
    pub turned: bool,
    /// The middle of its corners in the view, when it begins.
    pub home: [f64; 3],
    /// The middle of each shape that it hangs on, in the view.
    pub shapes: Vec<Option<[f64; 3]>>,
    rules: Option<Ropes>,
    again: Vec<(u32, u32)>,
}

/// One mesh as the thread knows it.
struct Shown {
    /// Which of the simulations it shows.
    shows: usize,
    /// Where it stands in the game now.
    stands: Carry,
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
    /// It is a sail that is being taken in or let out.
    furls: Option<Furling>,
}

/// What goes into the thread.
pub struct Stepped {
    cloths: Vec<Moving>,
    /// The first piece that shows each simulation: what that feels in a show it feels, and the shapes that this one
    /// hangs on push it. And the last one: on that the wind blows.
    of: Vec<[usize; 2]>,
    shown: Vec<Shown>,
    rules: Rules,
    /// `Cloths::side`.
    side: f64,
    /// The steps so far.
    count: usize,
    /// How damaged the object was at the last one.
    damage: u8,
}

struct Wanted {
    seconds: f64,
    wind: [f64; 2],
    /// `Cloths::seen`.
    seen: Option<([f64; 3], f64)>,
    felt: Vec<Option<Felt>>,
    /// Where each piece stands in the game now; None: where it stood before.
    stands: Vec<Option<Carry>>,
    /// Of each cloth how its shapes are carried off in the view, as seen from it.
    carries: Vec<Vec<Option<Matrix>>>,
    damage: u8,
}

/// *own*, which is of the view, in the space of what stands there as *view* says.
fn inside(own: &Matrix, view: &Matrix) -> Option<Carry> {
    let all = times(&back(view)?, &times(own, view));
    Some(std::array::from_fn(|at| [all[4 * at], all[4 * at + 1], all[4 * at + 2]]))
}

/// Where what is on that *bone* of the view stands in the game; None: it is not seen.
pub(super) fn on_bone(bone: &[f32; 16], side: f64) -> Option<Carry> {
    let row = |at: usize| {
        let [x, y, z] = [bone[at], bone[at + 1], bone[at + 2]].map(f64::from);
        [side * x, y, z]
    };
    (bone[15] != 0.0).then(|| [0, 4, 8, 12].map(row))
}

/// What stands so in the game, in the view that sees it from that *side*.
pub(super) fn seen(&[a, b, c, place]: &Carry, side: f64) -> Matrix {
    let row = |[x, y, z]: [f64; 3], last: f64| [side * x, y, z, last];
    let all = [row(a, 0.0), row(b, 0.0), row(c, 0.0), row(place, 1.0)];
    std::array::from_fn(|at| all[at / 4][at % 4])
}

type Ready = Vec<(Vec<f32>, Vec<[[f64; 3]; 2]>)>;

/// The two sides of the *woven* cloth, whose corners are *laid* in the model. *side*: `Cloths::side`.
pub(super) fn laid(woven: Woven, laid: &Laid, side: f64) -> Option<(Vec<Drawn>, Stepped)> {
    let Woven { rules, ropes, pieces, .. } = woven;
    let each = laid.each;
    let mut own = Stepped {
        cloths: Vec::new(),
        of: Vec::new(),
        shown: Vec::new(),
        rules,
        side,
        count: 0,
        damage: 0,
    };
    let mut simulations = std::collections::HashMap::new();
    let mut drawn = Vec::new();
    for (number, piece) in pieces.iter().enumerate() {
        let stands = carry(&piece.stands);
        let shows = match simulations.get(&piece.shows) {
            Some(&known) if piece.shows != number => known,
            _ => {
                let is_shared = pieces[number + 1..].iter().any(|other| other.shows == number);
                let made = Moving::of(&piece.sheet, &piece.says, &stands, &rules, is_shared);
                let Some(made) = made else { continue };
                own.cloths.push(made);
                own.of.push([drawn.len(); 2]);
                simulations.insert(number, own.cloths.len() - 1);
                own.cloths.len() - 1
            }
        };
        own.of[shows][1] = drawn.len();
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
        // Its first corner says which bone moves it; its corners are in its own space then.
        let bone = now.get(8).filter(|_| each > 8).map(|own| *own as usize);
        let bone = bone.filter(|own| *own >= laid.still);
        let in_view = seen(&stands, side);
        let to_view = |from: &Matrix, own: [f64; 3]| {
            let [x, y, z, _] = moved(from, own);
            [x, y, z]
        };
        let home = middle(&now, each);
        let home = if bone.is_some() { to_view(&in_view, home) } else { home };
        let shapes = own.cloths[shows].hangs_on().into_iter();
        let shapes = shapes.map(|own| own.map(|own| to_view(&in_view, own))).collect();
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
            bone,
            back: bone.and_then(|_| back(&in_view)).unwrap_or(UNMOVED),
            turned: false,
            home,
            shapes,
            rules: ropes,
            again: again.map(|&(from, new)| (from - piece.first, new)).collect(),
        });
        let now = rest;
        own.shown.push(Shown {
            shows,
            stands,
            place,
            view: piece.view,
            corners,
            each,
            now,
            ends,
            lowered,
            ends_lowered,
            furls: piece.says.furls,
        });
    }
    (!drawn.is_empty()).then_some((drawn, own))
}

/// The middle of the corners in *now*, of which *each* has so many numbers.
fn middle(now: &[f32], each: usize) -> [f64; 3] {
    let share = each as f64 / now.len().max(1) as f64;
    now.chunks_exact(each).fold([0.0; 3], |sum, own| {
        std::array::from_fn(|axis| sum[axis] + share * f64::from(own[axis]))
    })
}

impl Shown {
    /// What brings its corners into the view: a sail that is not all out is folded before.
    fn view(&self) -> Option<Matrix> {
        let [a, b, c] = self.furls.as_ref()?.folds()?;
        let row = |[x, y, z]: [f64; 3]| [x, y, z, 0.0];
        let all = [row(a), row(b), row(c), [0.0, 0.0, 0.0, 1.0]];
        Some(times(&self.view, &std::array::from_fn(|at| all[at / 4][at % 4])))
    }

    fn ends(&self, cloth: &Moving, view: &Matrix) -> Vec<[[f64; 3]; 2]> {
        let at = |own: u32| {
            let [x, y, z, _] = moved(view, cloth.particles()[own as usize]);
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
            let away = |at: usize| (eye[at] - own.stands[3][at]).powi(2);
            let far = (0..3).map(away).sum::<f64>().sqrt();
            wants[own.shows] = self.rules.level(far, scale).max(wants[own.shows]);
        }
        for (own, cloth) in wants.iter_mut().zip(&self.cloths) {
            *own = (*own).min(cloth.finest());
        }
        let levels: Vec<usize> = self.cloths.iter().map(Moving::level).collect();
        let cost = |at: usize, level: usize| self.cloths[at].costs(level);
        let found = next(
            &levels,
            &wants,
            self.count.is_multiple_of(self.rules.seldom),
            self.rules.most,
            cost,
        );
        self.cloths.iter_mut().zip(found).for_each(|(own, level)| own.goes_to(level));
        self.count += 1;
    }

    /// A show takes the object apart: from now on each piece moves by itself, also those that showed one simulation
    /// together, and goes on from there. They stay so when it is whole again, so that nothing leaps.
    fn parts(&mut self) {
        let shared = std::mem::take(&mut self.cloths);
        for own in &mut self.shown {
            let [first, last] = self.of[own.shows];
            let is_alone = first == last;
            let cloth = &shared[own.shows];
            self.cloths.push(if is_alone { cloth.clone() } else { cloth.alone(&own.stands) });
            own.shows = self.cloths.len() - 1;
        }
        self.of = (0..self.shown.len()).map(|own| [own; 2]).collect();
    }

    fn step(&mut self, wanted: &Wanted) -> Ready {
        if let Some(seen) = wanted.seen {
            self.chooses(seen);
        }
        for (own, now) in self.shown.iter_mut().zip(&wanted.stands) {
            own.stands = now.unwrap_or(own.stands);
        }
        if self.shown.len() > self.cloths.len() && wanted.felt.iter().any(Option::is_some) {
            self.parts();
        }
        // Only a show mends it, on the way home: by that share of what was left.
        let before = f64::from(std::mem::replace(&mut self.damage, wanted.damage));
        let mended =
            (f64::from(wanted.damage) < before).then(|| 1.0 - f64::from(wanted.damage) / before);
        for (cloth, &[of, last]) in self.cloths.iter_mut().zip(&self.of) {
            let felt = wanted.felt.get(of).and_then(Option::as_ref);
            // What lies there goes flat again.
            cloth.damaged(if felt.is_some_and(|own| own.lies) { 0 } else { wanted.damage });
            let view = &seen(&self.shown[of].stands, self.side);
            let carries = wanted.carries.get(of).into_iter().flatten();
            let carries = carries.map(|own| own.as_ref().and_then(|own| inside(own, view)));
            cloth.carries(&carries.collect::<Vec<_>>());
            cloth.stands(&self.shown[last].stands);
            mended.into_iter().for_each(|share| cloth.mends(share));
            if wanted.seconds > 0.0 {
                cloth.step(wanted.seconds, wanted.wind, felt);
            }
        }
        let cloths = &mut self.cloths;
        let shown = self.shown.iter_mut().map(|own| {
            own.furls.iter_mut().for_each(|own| own.step(wanted.seconds));
            let folded = own.view();
            let place = folded.as_ref().map(Place::new);
            // What does not fit was refused when it was laid.
            let _ = cloths[own.shows].show(
                place.as_ref().unwrap_or(&own.place),
                &own.corners,
                own.each,
                &mut own.now,
            );
            for (corner, low) in own.now.chunks_exact_mut(own.each).zip(&own.lowered) {
                corner[1] -= low;
            }
            (own.now.clone(), own.ends(&cloths[own.shows], &folded.unwrap_or(own.view)))
        });
        shown.collect()
    }
}

impl Drawn {
    pub fn has_ropes(&self) -> bool {
        !self.ends.is_empty() && self.rules.is_some()
    }

    /// Turn its ropes to the camera.
    pub fn faces(&mut self, look: Option<&Look>) {
        let (Some(look), Some(rules)) = (look, &self.rules) else { return };
        let [x, y, z, _] = moved(&self.back, look.eye);
        let look = &Look { eye: [x, y, z], ..*look };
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

/// From what was seen to the last step, in slow motion.
#[derive(Default)]
struct Glides {
    from: Ready,
    to: Ready,
    /// How long that step was; 0: time runs as always, and the last one is seen as it is.
    long: f64,
    /// The share of the way that is seen.
    share: f64,
}

/// Those numbers of a corner are mixed: its place and its normal. Others can be packed.
const MIXED: [std::ops::Range<usize>; 2] = [0..3, 5..8];

impl Glides {
    /// What is seen at that *share* of the way, 0 to 1.
    fn at(&self, share: f64, drawn: &mut [Drawn]) {
        let mix = |a: f64, b: f64| a + (b - a) * share;
        let ways = self.from.iter().zip(&self.to);
        for (own, ((from, starts), (to, ends))) in drawn.iter_mut().zip(ways) {
            let each = own.each;
            let corners = own.now.chunks_exact_mut(each);
            let ways = from.chunks_exact(each).zip(to.chunks_exact(each));
            for (now, (from, to)) in corners.zip(ways) {
                now.copy_from_slice(to);
                for at in MIXED.into_iter().flatten().filter(|&at| at < each) {
                    now[at] = mix(from[at].into(), to[at].into()) as f32;
                }
            }
            own.points.clone_from(ends);
            for (now, from) in own.points.iter_mut().zip(starts) {
                for (now, from) in now.iter_mut().flatten().zip(from.iter().flatten()) {
                    *now = mix(*from, *now);
                }
            }
        }
    }
}

pub struct Swings {
    asks: Sender<Wanted>,
    ready: Receiver<Ready>,
    glides: Glides,
    /// It has not answered yet, and so many seconds wait since.
    works: bool,
    waits: f64,
    /// A check waits for every step, so that it is the same each time.
    is_check: bool,
    /// A sail begins folded: in its file it is all out, so the first picture waits for a step.
    pub is_folded: bool,
}

impl Swings {
    pub fn new(mut stepped: Stepped) -> Self {
        let is_folded = stepped.shown.iter().any(|own| own.view().is_some());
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
        let glides = Glides::default();
        Self { asks, ready, glides, works: false, waits: 0.0, is_check, is_folded }
    }

    pub fn go(
        &mut self,
        [seconds, whole]: [f64; 2],
        wind: [f64; 2],
        seen: Option<([f64; 3], f64)>,
        (stands, felt): (Vec<Option<Carry>>, Vec<Option<Felt>>),
        carries: Vec<Vec<Option<Matrix>>>,
        damage: u8,
    ) {
        self.waits += seconds;
        let is_slow = seconds < whole;
        if !self.works && (!is_slow || self.waits >= whole) {
            let seconds = std::mem::take(&mut self.waits);
            self.glides.long = if is_slow { seconds } else { 0.0 };
            let wanted = Wanted { seconds, wind, seen, felt, stands, carries, damage };
            self.works = self.asks.send(wanted).is_ok();
        }
    }

    /// Whether *drawn* have a new step now.
    pub fn fetch(&mut self, drawn: &mut [Drawn]) -> bool {
        let waits = self.is_check || std::mem::take(&mut self.is_folded);
        let ready =
            if waits && self.works { self.ready.recv().ok() } else { self.ready.try_recv().ok() };
        let is_slow = self.glides.long > 0.0;
        if let (true, Some(to)) = (is_slow, &ready) {
            let seen = |(own, (now, _)): (&Drawn, &(Vec<f32>, _))| {
                (own.now[..now.len()].to_vec(), own.points.clone())
            };
            self.glides.from = drawn.iter().zip(to).map(seen).collect();
        }
        self.works &= ready.is_none();
        if is_slow {
            let is_new = ready.is_some();
            self.glides.to = ready.unwrap_or(std::mem::take(&mut self.glides.to));
            // While the next step is on its way, the last one is over.
            let share = if self.works { 1.0 } else { self.waits / self.glides.long };
            let share = share.min(1.0);
            // A show that is paused brings nothing to the card.
            if std::mem::replace(&mut self.glides.share, share) == share && !is_new {
                return false;
            }
            self.glides.at(share, drawn);
            return true;
        }
        let Some(ready) = ready else { return false };
        self.glides = Glides::default();
        for (own, (now, points)) in drawn.iter_mut().zip(ready) {
            own.now[..now.len()].copy_from_slice(&now);
            own.points = points;
        }
        true
    }
}

#[cfg(test)]
#[path = "in_wind.rs"]
mod in_wind;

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
