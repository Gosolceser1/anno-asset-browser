//! The pieces of a node that no single piece fits (kind 9 of 0x1423cfcd0): slanted crossings, sharp corners, streets two
//! tiles wide. Each gap between two neighbouring links gets a piece of its own by its angle, `_corner_45` to
//! `_corner_360`, which takes a part of each of the two links (0x1423d2ad0, asked once for each gap; the table of endings
//! at 0x145586c10, the widths at 0x145586c20). A link gives up the wider of the two parts at its sides (0x1423d5830), and
//! on the narrower side half a strip fills what is left (0x1423d4700).
//!
//! A piece lies to the right of the link that it looks along (x above 0 in its mesh), and the game goes round a node that
//! way: it has the links of a node by falling angle, as its rule for `_t` shows (0x1423d4023 to 0x1423d408d: a half turn from
//! a link back to the one before it). Our links are by rising angle, so that *next* here is the one before in our list.
//!
//! Beside a small triangle, or a sharp corner that ends in one, other pieces lie: 0x1423d2ad0 hands fourteen of them, each
//! with its condition, to a function in protected code. INFERRED: what the
//! conditions mean, from their numbers alone (0: is, 2: over, 3: at least, 5: at most, 6: any); that the first one that
//! holds counts; that it also holds with the two links exchanged, and then the piece is turned over. With this reading every
//! shape of `the_pieces_of_a_street_close` closes. Our program lays the streets of scenes and farms with it.
use super::{Knot, Numbers, SAME};

/// How long the slanted way across one tile is.
const SLANTED: f64 = std::f64::consts::SQRT_2;

/// Places in the list of endings.
pub const OUTER: usize = 1;
pub const INNER: usize = 2;
const SHARP: usize = 4;
const LITTLE: usize = 11;
const MIDDLE: usize = 12;
const LONG: usize = 13;
const INNER_RIGHT: usize = 14;
const TO_RIGHT: usize = 15;
const TO_END: usize = 16;

/// The link after *at* of so *many*, in the order of the game.
pub fn next(at: usize, many: usize) -> usize {
    (at + many - 1) % many
}

pub fn before(at: usize, many: usize) -> usize {
    (at + 1) % many
}

/// What fills the gap from a link to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gap {
    /// None: nothing does, or the piece of another node.
    pub ending: Option<usize>,
    /// How much of the link and of the next one it takes.
    pub takes: [f64; 2],
    /// It looks along the next link, the other way round.
    pub is_turned: bool,
    /// Half a strip may fill what is left beside it.
    pub is_filled: bool,
}

/// What a rule asks of a length or of an angle.
#[derive(Clone, Copy)]
enum Asks {
    Any,
    Is(f64),
    Over(f64),
    Least(f64),
    Most(f64),
}
use Asks::{Any, Is, Least, Most, Over};

impl Asks {
    fn holds(self, own: f64) -> bool {
        match self {
            Any => true,
            Is(of) => (own - of).abs() < SAME,
            Over(of) => own > of + SAME,
            Least(of) => own > of - SAME,
            Most(of) => own < of + SAME,
        }
    }
}

/// A rule of 0x1423d2ad0.
struct Rule {
    /// The gap in eighths less one, the length of the link and of the next, and the gaps at their far ends on this side.
    asks: [Asks; 5],
    /// None: by the table of endings, for a gap one eighth smaller.
    ending: Option<usize>,
    takes: [f64; 2],
    is_turned: bool,
    is_filled: bool,
}

const fn rule(asks: [Asks; 5], ending: usize, takes: [f64; 2], marks: [bool; 2]) -> Rule {
    Rule { asks, ending: Some(ending), takes, is_turned: marks[0], is_filled: marks[1] }
}

const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;
const ZERO: Asks = Is(0.0);
/// No piece: what lies there belongs to the sharp corner at the other end.
const NOTHING: usize = 27;

/// In the order of the calls, from 0x1423d2ef9 to 0x1423d37ba.
const RULES: [Rule; 15] = [
    rule([ZERO, Is(1.0), Any, Is(2.0), Any], LONG, [1.0, HALF], [false, true]),
    rule([ZERO, Least(SLANTED), Is(SLANTED), Any, Is(2.0)], TO_END, [SLANTED; 2], [false; 2]),
    rule([ZERO, Is(1.0), Any, Least(4.0), Any], TO_RIGHT, [1.0, SLANTED], [true, true]),
    rule([ZERO, Most(SLANTED), Over(SLANTED), Is(3.0), Any], SHARP, [SLANTED; 2], [false, true]),
    rule([ZERO, Most(SLANTED), Most(SLANTED), Is(3.0), Is(3.0)], SHARP, [SLANTED; 2], [false; 2]),
    rule([ZERO, Is(HALF), Is(1.0), Any, Any], LITTLE, [0.5, HALF], [false; 2]),
    rule([ZERO, Most(1.0), Most(SLANTED), Any, Any], MIDDLE, [1.0, HALF], [false; 2]),
    rule([ZERO, Is(2.0), Is(SLANTED), Any, Is(1.0)], LONG, [1.0, SLANTED], [false; 2]),
    rule([ZERO, Least(SLANTED), Least(SLANTED), Any, Any], SHARP, [SLANTED; 2], [false, true]),
    rule([Is(2.0), Is(1.0), Any, ZERO, Any], NOTHING, [0.0; 2], [false, true]),
    rule([Is(2.0), Is(SLANTED), Any, ZERO, Any], LONG, [0.0; 2], [false, true]),
    rule([Is(3.0), Is(1.0), Any, ZERO, Any], NOTHING, [0.0; 2], [false, true]),
    rule([Is(1.0), Is(1.0), Is(1.0), ZERO, ZERO], NOTHING, [0.0; 2], [false; 2]),
    rule([Is(1.0), Is(SLANTED), Is(SLANTED), ZERO, ZERO], NOTHING, [0.0; 2], [false; 2]),
    Rule {
        asks: [Least(4.0), Any, Is(1.0), Any, ZERO],
        ending: None,
        takes: [0.0; 2],
        is_turned: true,
        is_filled: false,
    },
];

impl Numbers {
    /// From the link *at* to the next one, as eighths less one; a whole turn is 7.
    fn eighths_at(&self, own: &Knot, at: usize) -> usize {
        (self.gaps(own)[next(at, own.arms.len())] + 7) % 8
    }

    /// The gap from the link *at* of a node to the next.
    pub fn gap(&self, all: &[Knot], own: &Knot, at: usize) -> Gap {
        let after = next(at, own.arms.len());
        let (one, two) = (&own.arms[at], &own.arms[after]);
        let beside = |link: usize, far: usize, is_before: bool| {
            let far = &all[far];
            let many = far.arms.len();
            let here = far.arms.iter().position(|own| own.link == link).unwrap_or(0);
            self.eighths_at(far, if is_before { before(here, many) } else { here })
        };
        let here = self.eighths_at(own, at);
        let (first, last) = (beside(one.link, one.far, true), beside(two.link, two.far, false));
        let known = |own: usize| self.widths.get(own).map(|_| own);
        if here == 0 || first == 0 || last == 0 {
            let [here, first, last] = [here, first, last].map(|own| own as f64);
            let plain = [here, one.long, two.long, first, last];
            let other = [here, two.long, one.long, last, first];
            for rule in &RULES {
                let holds = |known: [f64; 5]| rule.asks.iter().zip(known).all(|(a, b)| a.holds(b));
                let is_other = !holds(plain);
                if is_other && !holds(other) {
                    continue;
                }
                let [a, b] = rule.takes;
                let ending = rule
                    .ending
                    .or_else(|| self.corners.get((here as usize).checked_sub(1)?).copied());
                return Gap {
                    ending: ending.and_then(known),
                    takes: if is_other { [b, a] } else { [a, b] },
                    is_turned: rule.is_turned != is_other,
                    is_filled: rule.is_filled,
                };
            }
        }
        let ending = if here == 1 && self.is_square(all, own, after) {
            INNER_RIGHT
        } else {
            self.corners[here]
        };
        let wide = self.widths.get(ending).copied().unwrap_or(0.0);
        Gap { ending: known(ending), takes: [wide; 2], is_turned: false, is_filled: true }
    }
}

/// Half a strip on the side of a link that the piece there leaves free.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Half {
    pub ending: usize,
    /// From where to where on the link.
    pub from: f64,
    pub to: f64,
    /// It is on the side before the link, turned by half a turn.
    pub is_back: bool,
}

impl Numbers {
    pub fn all_gaps(&self, all: &[Knot], own: &Knot) -> Vec<Gap> {
        (0..own.arms.len()).map(|at| self.gap(all, own, at)).collect()
    }

    /// Whether what lies between the link *at* and the next one is a filled square.
    pub fn is_inside(&self, all: &[Knot], own: &Knot, at: usize) -> bool {
        let after = next(at, own.arms.len());
        own.arms.len() > 1 && self.gaps(own)[after] == 2 && self.is_square(all, own, after)
    }

    /// 0x1423d4700: *far*: how much of the link the node at its other end takes.
    pub fn half_beside(
        &self,
        all: &[Knot],
        own: &Knot,
        (gaps, at): (&[Gap], usize),
        far: f64,
    ) -> Option<Half> {
        let before = before(at, gaps.len());
        let (after, until) = (gaps[at].takes[0], gaps[before].takes[1]);
        let is_back = after > until;
        let side = if is_back { before } else { at };
        let to = after.max(until).min(own.arms[at].long - far);
        let from = after.min(until);
        let ending = if self.is_inside(all, own, side) { INNER } else { OUTER };
        (gaps[side].is_filled && to - from > SAME).then_some(Half { ending, from, to, is_back })
    }
}
