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
//! Beside a small triangle, or a sharp corner that ends in one, other pieces lie: 0x1423d2ad0 hands fifteen of them, each
//! with its condition, to a function in protected code (`fan_rules.rs` reads them from the program). The first that holds
//! counts. It also holds with the two links exchanged, and then the piece is turned over (+9 of the gap, read at 0x1423d4309)
//! and its shares and marks change sides. With it every shape of `the_pieces_of_a_street_close` closes. Our program lays the
//! streets of scenes and farms with it.
use super::fan_rules::Asks;
use super::{Knot, Numbers, SAME};

/// Places in the list of endings.
pub const OUTER: usize = 1;
pub const INNER: usize = 2;
const INNER_RIGHT: usize = 14;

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
    /// Half a strip may fill what is left at the side of the link, and of the next one (+0xA and +0xB of the gap).
    pub fills: [bool; 2],
}

impl Asks {
    pub fn holds(self, own: f64) -> bool {
        match self {
            Self::Any => true,
            Self::Is(of) => (own - of).abs() < SAME,
            Self::Over(of) => own > of + SAME,
            Self::Least(of) => own > of - SAME,
            Self::Most(of) => own < of + SAME,
        }
    }
}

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
            for rule in &self.rules {
                let holds = |known: [f64; 5]| rule.asks.iter().zip(known).all(|(a, b)| a.holds(b));
                let is_other = !holds(plain);
                if is_other && !holds(other) {
                    continue;
                }
                let (mut takes, mut fills) = (rule.takes, rule.fills);
                if is_other {
                    takes.reverse();
                    fills.reverse();
                }
                let ending = rule
                    .ending
                    .or_else(|| self.corners.get((here as usize).checked_sub(1)?).copied());
                return Gap { ending: ending.and_then(known), takes, is_turned: is_other, fills };
            }
        }
        let ending = if here == 1 && self.is_square(all, own, after) {
            INNER_RIGHT
        } else {
            self.corners[here]
        };
        let wide = self.widths.get(ending).copied().unwrap_or(0.0);
        Gap { ending: known(ending), takes: [wide; 2], is_turned: false, fills: [true; 2] }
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

    /// 0x1423d4700, the mark at 0x1423d486c: that of the side where something is left. *far*: how much of the link the node at its other end takes.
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
        (gaps[side].fills[usize::from(is_back)] && to - from > SAME).then_some(Half {
            ending,
            from,
            to,
            is_back,
        })
    }
}
