//! What a building that comes down leaves on the ground: cracks where the hardest pieces hit, a
//! dent under the hardest, and the pale dust that comes to rest on all of it.
//! app/ground_marks.py. The pictures are the open game's; when, where and how large is the
//! viewer's, and so is the dust that lies.
use std::f64::consts::TAU;

use crate::falling::Landing;
use crate::home::soft;
use crate::raised::Chance;
use crate::shape::Block;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Dent,
    Crack,
}

/// A hit from so *hard* on, as a share of the show's hardest, leaves at most so *many* of these,
/// none within *near* of another. Each *reaches* so many times as wide as what hit, at most
/// *large*; both of the model's diagonal.
struct Rule {
    kind: Kind,
    hard: f64,
    many: usize,
    near: f64,
    reaches: f64,
    large: f64,
}

const RULES: [Rule; 2] = [
    Rule { kind: Kind::Dent, hard: 0.9, many: 1, near: 1.0, reaches: 0.7, large: 0.16 },
    Rule { kind: Kind::Crack, hard: 0.45, many: 5, near: 0.2, reaches: 1.5, large: 0.24 },
];
const OPENS: f64 = 0.3; // seconds in which a mark opens,
const SCORCHED: f64 = 0.5; // so much a burnt one covers: its rim is pale, it would look like a plate
const FROM: f64 = 0.55; // from this share of its width on
/// Of the way home, or seconds when something else begins: then all has gone.
pub const GOES: f64 = 0.6;
const SETTLES: f64 = 1.2; // seconds after the first push the dust begins to settle,
const TAKES: f64 = 5.0; // so long it takes,
const COVERS: f64 = 0.5; // so much of it covers what looks up,
const WIDE: f64 = 1.45; // and it reaches so many times as far as the building
const BRIGHT: f64 = 0.42; // how much light it gives back

const MOST: usize = 6; // the shader has room for so many (scars.frag)

struct Mark {
    kind: Kind,
    place: [f64; 2], // x and z
    room: f64,       // to each side
    turn: f64,
    strong: f64, // 0 to 1: so much it covers
    starts: f64,
}

/// A mark as it is drawn; *shown*: 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Drawn {
    pub kind: Kind,
    pub place: [f64; 2],
    pub room: f64,
    pub turn: f64,
    pub shown: f64,
}

/// All that lies in one picture, on the height *ground*.
#[derive(Clone, Debug)]
pub struct Lies {
    pub marks: Vec<Drawn>,
    pub ground: f64,
    /// The dust: x and z of its middle, half its width and depth, how high it lies on things.
    pub middle: [f64; 2],
    pub half: [f64; 2],
    pub high: f64,
    pub shown: f64,
    pub color: [f64; 3],
}

/// The marks of one show, and the dust that lies there after it.
pub struct Marks {
    marks: Vec<Mark>,
    settles: f64,
    ends: f64,
    /// The most of the way home that was over.
    gone: f64,
}

impl Default for Marks {
    fn default() -> Self {
        Self { marks: Vec::new(), settles: f64::INFINITY, ends: f64::INFINITY, gone: 0.0 }
    }
}

impl Marks {
    /// *hit* reached the ground; *has*: whether the game has a picture of that kind.
    pub fn hit(
        &mut self,
        hit: &Landing,
        strongest: f64,
        diagonal: f64,
        clock: f64,
        chance: Chance,
        has: impl Fn(Kind) -> bool,
    ) {
        self.settles = self.settles.min(clock + SETTLES);
        let hard = if strongest == 0.0 { 0.0 } else { hit.hard / strongest };
        let place = [hit.place[0], hit.place[2]];
        for rule in RULES.iter().filter(|rule| hard >= rule.hard && has(rule.kind)) {
            let far = |own: &Mark| (own.place[0] - place[0]).hypot(own.place[1] - place[1]);
            let there = self.marks.iter().filter(|own| own.kind == rule.kind);
            if there.clone().count() < rule.many
                && there.clone().all(|own| far(own) >= rule.near * diagonal)
            {
                let wide = rule.reaches * hit.half[0].max(hit.half[1]);
                let room = (rule.large * diagonal).min(wide);
                let turn = TAU * chance();
                self.marks.push(Mark {
                    kind: rule.kind,
                    place,
                    room,
                    turn,
                    strong: 1.0,
                    starts: clock,
                });
            }
        }
    }

    /// A burning rock has hit the ground at *place* (x and z): its mark, to each side so wide a
    /// *room*. Only the first few, as many as there is room for in a picture.
    pub fn burns(&mut self, place: [f64; 2], room: f64, clock: f64, chance: Chance) {
        if self.marks.len() < MOST {
            let turn = TAU * chance();
            let (kind, strong) = (Kind::Dent, SCORCHED);
            self.marks.push(Mark { kind, place, room, turn, strong, starts: clock });
        }
    }

    /// Something else begins: all this fades.
    pub fn end(&mut self, clock: f64) {
        self.ends = self.ends.min(clock);
    }

    /// What lies there after the share *gone* of the way home, round a building in *block* whose
    /// dust has that *color*, on the height *ground*: its foundation goes deeper. What went away
    /// stays away: once the building is home, nothing tells any more how far it is.
    pub fn now(
        &mut self,
        clock: f64,
        gone: f64,
        (block, ground): (&Block, f64),
        color: [f64; 3],
    ) -> Option<Lies> {
        self.gone = self.gone.max(gone);
        let left = 1.0 - soft(self.gone.max(clock - self.ends) / GOES);
        if left <= 0.0 {
            return None;
        }
        let drawn = |own: &Mark| {
            let opens = soft((clock - own.starts) / OPENS);
            let room = own.room * (FROM + (1.0 - FROM) * opens);
            let shown = opens * left * own.strong;
            (opens > 0.0).then_some(Drawn {
                kind: own.kind,
                place: own.place,
                room,
                turn: own.turn,
                shown,
            })
        };
        let marks: Vec<Drawn> = self.marks.iter().filter_map(drawn).collect();
        let shown = COVERS * left * soft((clock - self.settles) / TAKES);
        if marks.is_empty() && shown <= 0.0 {
            return None;
        }
        let ([x, _, z], [wide, high, deep]) =
            (block.middle(), std::array::from_fn(|axis| block.high[axis] - block.low[axis]));
        let high = high.min(block.high[1] - ground);
        let most = color.into_iter().fold(0.0, f64::max);
        let most = if most == 0.0 { 1.0 } else { most };
        Some(Lies {
            marks,
            ground,
            middle: [x, z],
            half: [wide, deep].map(|own| 0.5 * WIDE * own),
            high,
            shown,
            color: color.map(|part| BRIGHT * part / most),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_open_once_and_what_went_away_stays_away() {
        let block = Block { low: [-5.0, 0.0, -5.0], high: [5.0, 8.0, 5.0] };
        let hit = Landing {
            contact: None,
            at: 0.0,
            hard: 1.0,
            place: [0.0; 3],
            half: [2.0, 1.0],
            dusty: 1.0,
            way: None,
        };
        let (mut marks, mut chance) = (Marks::default(), || 0.5);
        assert!(marks.now(0.0, 0.0, (&block, 2.0), [1.0; 3]).is_none());
        for _twice in 0..2 {
            marks.hit(&hit, 1.0, 16.0, 1.0, &mut chance, |_| true);
        }
        let lies = marks.now(9.0, 0.0, (&block, 2.0), [1.0; 3]).unwrap();
        assert_eq!((lies.marks.len(), lies.ground, lies.high), (2, 2.0, 6.0));
        assert!(marks.now(9.0, 1.0, (&block, 2.0), [1.0; 3]).is_none());
        assert!(marks.now(9.1, 0.0, (&block, 2.0), [1.0; 3]).is_none());
    }
}
