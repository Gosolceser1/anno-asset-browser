//! The nets of Anno 117 that are no streets: walls, hedges, aqueducts, canals, sewers. All of them go through the code of the
//! streets (0x142488460 and below, nothing there asks for the `MeshGraphType`); what is different stands in three tables of
//! the program, read again on 2026-12-31:
//! - one row of 16 bytes for each net (0x145586ba0): how far a row of pieces across a corner may reach, how long a link has
//!   to be for one, how wide the pieces are, and marks: 2: a right angle gets one piece and no row (0x1423d0097), 4: so does
//!   straight on, where the links are filled up to the node and it gets nothing (0x1423d00a7), 8: what a node takes of a
//!   link, and the pieces on it, go by whole steps of a tile, or of its diagonal on a slanted link (0x1423d59fe, 0x14248c021);
//!   from the end of the node's own piece to that step stands one straight piece, drawn out to fit (0x1423d43df).
//!   Two more are read by the game and not used here (read 2026-12-31 by drawing,
//!   Opus 5.6, Medium). 1 (aqueduct, canal, sewer): how far along a link the value at +0xC0 of
//!   its two nodes stays above 0, from 0 to 1, goes to +0xC of its pieces (0x14248ab60, 0x1423d2110 for a node of kind 8);
//!   INFERRED: how far the water has come. 16 (wall): each piece of a node takes the number at +0x98 of its own link, and not
//!   that of the node (0x1423d1fc8), to +0xF4 of what is drawn; UNKNOWN what it says there. The byte at +0xF (1 for the
//!   aqueduct alone): its nodes are told apart by their height too, int(10 * y + 0.5), where all others count 0 (0x14248765f,
//!   asked again at 0x142487770 and 0x1424898eb), so two of them may share a place;
//! - which endings are loaded for which net (0x145588520, asked at 0x1424890d9): an aqueduct has straight pieces alone;
//! - the piece of each kind of node, as for the streets.
//!
//! Which row is whose: each tool hands its number over as it is written in it (0x142facf00: 0, 0x142fade60: 1, 0x142fabb90: 2,
//! 0x142faac20: 3, 0x142fa98b0: 4, 0x142f4a3c0: 5), and the tools are made by the `ConstructionMode` (0x14314e9c0) with the same
//! numbers in that order. So the rows are the names of that list which are a `MeshGraphType` too, in their order.
//!
//! A node of these nets is one piece or a row, never a fan (0x1423d0554): four links that are no cross get nothing, and the
//! links still reach the middle.
//!
//! A gate (`MeshGraphStyle/AdditionalConfigs`) stands on its link at `Position` from end to end and looks along it
//! (0x14248d460); such a link gets no straight pieces (0x14248cf37). On a slanted link `OptionalDiagonalConfigFile` is taken
//! where there is one (0x142ef2662).
//!
//! INFERRED: a node where a gate begins gets nothing when it goes straight on. By the rule above a hedge would have a row
//! there that runs into the gate; the marks of the node that could forbid it (+0xD8) are written in protected code.
//! NOT here: `_transition` between two different sets, and the bridges over rivers and canals (`CrossingReplacements`).
use super::{Arm, Kind, Knot, Numbers, SAME, STRAIGHT, Set, is_slanted, stands};
use crate::cfg::{Node, Place};
use crate::game::Game;
use crate::program::Program;

const DATASETS: &str = "data/base/config/game/datasets.xml";
/// Asks whether an ending is loaded for a net; has the table of it, from the beginning of the program on.
const LOADS: (u64, &str) = (
    0x1_4248_90D9,
    "0f b6 84 18 ?? ?? ?? ?? 84 84 24 88 01 00 00 75 21 48 8b 84 24 b0 00 00 00 80 38 00",
);
/// Takes how far a length may be from whole steps.
const LOOSE: (u64, &str) = (0x1_423D_6742, "c5 7a 10 0d ?? ?? ?? ?? 49 8b c1 49 8d 51 f8");
/// The marks of a row.
const TURNS: u8 = 2;
const GOES_ON: u8 = 4;
const STEPS: u8 = 8;

/// What the table says of one net.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Net {
    pub longest: f64,
    pub long: f64,
    pub scale: f64,
    pub marks: u8,
    pub bit: u8,
}

/// The names of a list of datasets.xml.
fn names<'a>(text: &'a str, set: &str) -> Vec<&'a str> {
    let own = text.split_once(&format!("<Name>{set}</Name>")).map_or("", |own| own.1);
    let own = own.split_once("</Items>").map_or("", |own| own.0);
    own.split("<Name>").skip(1).filter_map(|own| own.split_once('<')).map(|own| own.0).collect()
}

/// The nets by their rows, in small letters.
fn rows(text: &str) -> Vec<String> {
    let types = names(text, "MeshGraphType");
    let all = names(text, "ConstructionMode").into_iter().filter(|own| types.contains(own));
    all.map(str::to_owned).collect()
}

/// Each net with its name; *first*: where the table begins.
pub fn read(program: &Program, game: &Game, first: u64) -> Option<Vec<(String, Net)>> {
    let text = game.bytes(DATASETS).ok()?;
    let one = |(row, name): (usize, String)| {
        let at = first + 16 * row as u64;
        let number = |at: u64| Some(f64::from(f32::from_le_bytes(program.exactly(at)?)));
        let [marks, bit] = program.exactly(at + 12)?;
        let (longest, long, scale) = (number(at)?, number(at + 4)?, number(at + 8)?);
        Some((name, Net { longest, long, scale, marks, bit }))
    };
    rows(&String::from_utf8_lossy(&text)).into_iter().enumerate().map(one).collect()
}

/// For each of so *many* endings the nets that have it, and how far a length may be from whole steps.
pub fn loads(program: &Program, many: usize) -> Option<(Vec<u8>, f64)> {
    let code = program.located(LOADS.0, LOADS.1)?.1;
    let table = u32::from_le_bytes(code.get(4..8)?.try_into().ok()?);
    let (at, code) = program.located(LOOSE.0, LOOSE.1)?;
    Some((
        program.read(program.base + u64::from(table), many)?,
        super::float(program, at, &code, 4)?,
    ))
}

/// What stands on a link instead of the straight pieces.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gate {
    cfg: String,
    slanted: Option<String>,
    /// Where it stands, 0 to 1 from the one end of its link to the other.
    pub place: f64,
    /// How long its link is; none: nothing says it.
    pub long: Option<f64>,
}

impl Gate {
    /// The first of a `MeshGraphStyle`.
    pub fn of(style: &Node) -> Option<Self> {
        let own =
            style.child("additionalconfigs")?.children.iter().find(|own| own.name == "item")?;
        let file = |name: &str| {
            Some(own.value(name))
                .filter(|own| !own.is_empty())
                .map(|own| crate::cfg::resolved("", own))
        };
        Some(Self {
            cfg: file("configfile")?,
            slanted: file("optionaldiagonalconfigfile"),
            place: own.number("position")?,
            long: own.number("length").filter(|own| *own > 0.0),
        })
    }

    pub fn cfg(&self, way: f64) -> &str {
        self.slanted.as_ref().filter(|_| is_slanted(way)).unwrap_or(&self.cfg)
    }
}

impl Numbers {
    /// Whether the pieces with that ending are loaded for this net.
    pub fn loads(&self, ending: usize) -> bool {
        self.masks.get(ending).is_some_and(|own| own & self.net.bit != 0)
    }

    /// What a node becomes that is none of a street. *is_gate*: one of its links has a gate.
    pub fn kind_of_net(
        &self,
        all: &[Knot],
        own: &Knot,
        (has_wide_bend, is_gate): (bool, bool),
    ) -> Kind {
        let gaps = self.gaps(own);
        let is_filled = (0..gaps.len()).any(|at| gaps[at] == 2 && self.is_square(all, own, at));
        let many = |eighths: usize| gaps.iter().filter(|own| **own == eighths).count();
        let place = |eighths: usize| gaps.iter().position(|own| *own == eighths).unwrap_or(0);
        let piece = |kind: usize, arm: usize| match self.loads(self.kinds[kind].into()) {
            true => Kind::Piece(kind, arm),
            false => Kind::Nothing,
        };
        match gaps.len() {
            0 => Kind::Alone,
            1 => piece(6, 0),
            2 => {
                let is_row = match gaps[0] {
                    0 => return Kind::Nothing,
                    2 | 6 => self.net.marks & TURNS == 0,
                    4 => self.net.marks & GOES_ON == 0 && !is_gate,
                    3 | 5 => !has_wide_bend,
                    _ => true,
                };
                match gaps[0] {
                    _ if is_row => Kind::Row,
                    _ if is_filled => Kind::Nothing,
                    2 | 6 => piece(1, 1 - place(2)),
                    3 | 5 => piece(2, 1 - place(3)),
                    _ => Kind::Nothing,
                }
            }
            _ if is_filled => Kind::Nothing,
            3 if many(2) == 2 && many(4) == 1 => piece(3, place(4)),
            3 if many(2) == 1 && many(3) == 2 => piece(5, (place(2) + 2) % 3),
            4 if many(2) == 4 => piece(4, 0),
            _ => Kind::Nothing,
        }
    }

    /// The step that lengths on a link go by, 0 for none. The diagonal of a tile is the number that is kept free of a link
    /// too (both take 0x146323d9c).
    pub fn step(&self, way: f64) -> f64 {
        match self.net.marks & STEPS != 0 {
            false => 0.0,
            true if is_slanted(way) => self.kept,
            true => 1.0,
        }
    }

    /// A length rounded up to whole steps (0x1423d5a55).
    pub fn stepped(&self, long: f64, way: f64) -> f64 {
        match self.step(way) {
            0.0 => long,
            step => (long / step).ceil() * step,
        }
    }

    /// The straight pieces from where the piece of a node ends to where the next whole step does, one for each link, drawn out to
    /// fit (0x1423d447b to 0x1423d45f8). A row across a corner has none.
    pub fn up_to_steps(
        &self,
        all: &[Knot],
        at: usize,
        kind: Kind,
        set: &Set,
    ) -> Vec<(String, Place)> {
        if self.net.marks & STEPS == 0 || kind == Kind::Row {
            return Vec::new();
        }
        let own = &all[at];
        let one = |(from, arm): (f64, &Arm)| {
            let to = self.stepped(from, arm.way).min(arm.long);
            let free = Some(to - from).filter(|own| *own > SAME)?;
            let (size, cfg) = set.fits(STRAIGHT, free, (false, self.shortest), |_| true)?;
            let there = [own.at[0] + from * arm.way.cos(), own.at[1] + from * arm.way.sin()];
            let mut place = stands(there, arm.way);
            place.scale[2] = free / size;
            Some((cfg.clone(), place))
        };
        self.covers(all, at, kind).into_iter().zip(&own.arms).filter_map(one).collect()
    }

    /// Whether a piece of that length goes with the *step*: shorter than one, or nearly so many whole ones.
    pub fn goes_with(&self, long: f64, step: f64) -> bool {
        let rest = (long / step).fract();
        step == 0.0 || step > long || rest.min(1.0 - rest) <= self.loose
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_are_the_nets_by_their_tools() {
        let set = |name: &str, all: &[&str]| {
            let all: String = all
                .iter()
                .map(|own| format!("<Item><Name>{own}</Name><Id>7</Id></Item>"))
                .collect();
            format!("<DataSet><Name>{name}</Name><Id>1</Id><Items>{all}</Items></DataSet>")
        };
        let text = set("ConstructionMode", &["Default", "Street", "Aqueduct", "Wall", "Hedge"])
            + &set("MeshGraphType", &["Street", "Wall", "Aqueduct", "Hedge"]);
        assert_eq!(rows(&text), ["Street", "Aqueduct", "Wall", "Hedge"]);
    }

    #[test]
    fn a_gate_says_where_it_stands() {
        let text = "<AdditionalConfigs><Item><ConfigFile>data/a.cfg</ConfigFile><Position>0.5</Position>\
                    <OptionalDiagonalConfigFile>data/b.cfg</OptionalDiagonalConfigFile></Item></AdditionalConfigs>";
        let own = Gate::of(&Node::read(text)).unwrap();
        assert_eq!((own.place, own.long), (0.5, None));
        let eighth = std::f64::consts::FRAC_PI_4;
        assert_eq!([own.cfg(0.0), own.cfg(eighth)], ["data/a.cfg", "data/b.cfg"]);
    }
}
