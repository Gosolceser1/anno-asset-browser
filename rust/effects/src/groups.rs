//! What of a model moves in one, in which order it goes, and when it is its turn: the first half
//! of app/assembly.py.
use std::collections::{BTreeSet, HashMap};

use crate::dust::around;
use crate::flight::Piece;
use crate::manner::Manner;
use crate::scene::{Scene, chance};
use crate::shape::{Block, Way, length, minus};
use crate::weights::{self, Key, surface};

const FLOOR_GAP: f64 = 0.05; // of the height: what begins so much higher is another floor,
const FLOOR_HIGH: f64 = 0.2; // and so is what begins this far over the lowest of a floor
const BURIED: f64 = 0.003; // of the diagonal: what stands out of the ground less is part of it
const STANDS_OUT: f64 = 0.02; // and a foundation may stand out so far
const DEEP_IN: f64 = 0.04; // that is so deep in it
const QUICK: f64 = 0.45; // times that after the lightest piece,
const SLOW: f64 = 2.0; // and after the heaviest
const SMALL: f64 = 0.04; // of the outside of all that stands there: a bush, a barrel, a fence

/// A model as it stands there, in pieces.
pub struct Model<'a> {
    pub blocks: &'a [Block],
    /// The box around all that goes with each piece: a beam that leans on a small piece can be as
    /// high as the house.
    pub reaches: &'a [Block],
    pub whole: Block,
    /// The numbers of the pieces that move in one.
    pub together: &'a [Vec<usize>],
    pub ground: &'a BTreeSet<usize>,
    /// Those that are somebody: they go with what they stand on.
    pub people: &'a BTreeSet<usize>,
    /// How large the motions are, None for the diagonal of the model.
    pub size: Option<f64>,
    /// The unit way (x, z) to the camera.
    pub toward: [f64; 2],
    /// Points on the walls of each piece; empty: not known, then its box counts.
    pub points: &'a [Vec<Way>],
}

/// Several pieces that move in one: the *number* of the largest of them, and the boxes around them
/// and around all that goes with them.
#[derive(Clone, Debug)]
pub struct Group {
    pub pieces: Vec<usize>,
    pub number: usize,
    pub weight: f64,
    pub block: Block,
    pub reach: Block,
}

/// The first one of those with the largest *key*.
pub fn largest<T>(all: impl IntoIterator<Item = T>, key: impl Fn(&T) -> f64) -> Option<T> {
    all.into_iter().reduce(|best, own| if key(&own) > key(&best) { own } else { best })
}

/// The Scene of a model, all that is its ground, and the box around the rest.
pub struct Site {
    pub scene: Scene,
    pub uncut: BTreeSet<usize>,
    pub stands: Block,
}

impl Site {
    /// The ground is what the *model* says, and what lies in it like the foundation of a house,
    /// which neither falls from the sky nor is thrown up through the paving by a blast.
    pub fn new(model: &Model, manner: &Manner) -> Self {
        let (blocks, whole) = (model.blocks, model.whole);
        let (mut uncut, size, mut level) = (model.ground.clone(), whole.diagonal(), whole.low[1]);
        let own = uncut.iter().filter_map(|&piece| blocks.get(piece));
        if let Some(largest) = largest(own, |own| own.diagonal()) {
            level = largest.high[1];
            let in_it = |own: &Block| {
                own.high[1] < level + BURIED * size
                    || own.high[1] <= level + STANDS_OUT * size
                        && own.low[1] < level - DEEP_IN * size
            };
            uncut.extend((0..blocks.len()).filter(|&piece| in_it(&blocks[piece])));
        }
        let stands = blocks.iter().enumerate().filter(|(piece, _)| !uncut.contains(piece));
        let stands = around(stands.map(|own| own.1)).unwrap_or(whole);
        let (size, throws) = (model.size.unwrap_or(size).max(1e-6), manner.throws.clone());
        let scene = Scene { whole, ground: level, size, toward: model.toward, throws };
        Self { scene, uncut, stands }
    }

    /// The Group of these *pieces*, None without any.
    pub fn group(&self, model: &Model, pieces: Vec<usize>) -> Option<Group> {
        let number = largest(pieces.iter().copied(), |&own| model.blocks[own].diagonal())?;
        let block = around(pieces.iter().map(|&own| &model.blocks[own]))?;
        let reach = around(pieces.iter().map(|&own| &model.reaches[own]))?;
        Some(Group { number, weight: weights::weight(&block, &self.stands), block, reach, pieces })
    }

    /// All that moves: neither the ground nor people alone.
    pub fn groups(&self, model: &Model) -> Vec<Group> {
        let all_in = |own: &[usize], of: &BTreeSet<usize>| own.iter().all(|own| of.contains(own));
        let moves = |own: &&Vec<usize>| !all_in(own, &self.uncut) && !all_in(own, model.people);
        let moving = model.together.iter().filter(moves);
        moving.filter_map(|own| self.group(model, own.clone())).collect()
    }

    /// Those of *found* with these *numbers* as one.
    pub fn joined(&self, found: &[Group], numbers: &[usize]) -> Option<Group> {
        let own = || numbers.iter().map(|&number| &found[number]);
        let block = around(own().map(|own| &own.block))?;
        Some(Group {
            pieces: own().flat_map(|own| own.pieces.iter().copied()).collect(),
            number: largest(own(), |own| own.block.diagonal())?.number,
            weight: weights::weight(&block, &self.stands),
            block,
            reach: around(own().map(|own| &own.reach))?,
        })
    }

    /// (how high its foot is, all of it as one) of each storey of *found*, the lowest first.
    pub fn storeys(&self, found: &[Group]) -> Vec<(f64, Group)> {
        let blocks: Vec<Block> = found.iter().map(|own| own.block).collect();
        let storeys = weights::storeys(&blocks, self.scene.ground);
        storeys.into_iter().filter_map(|own| Some((own.0, self.joined(found, &own.1)?))).collect()
    }

    /// *found* joined to what moves in one in a show.
    pub fn in_one(&self, found: Vec<Group>, as_one: AsOne) -> Vec<Group> {
        let blocks: Vec<Block> = found.iter().map(|own| own.block).collect();
        let groups = match as_one {
            AsOne::Alone => return found,
            AsOne::Floors => floors(&blocks),
            AsOne::Stacks => weights::stacks(&weights::carriers(&blocks)),
            AsOne::Storeys => {
                let storeys = weights::storeys(&blocks, self.scene.ground);
                storeys.into_iter().map(|own| own.1).collect()
            }
        };
        groups.iter().filter_map(|own| self.joined(&found, own)).collect()
    }

    /// The pieces of the *model*, each with the way of its group in *ways*.
    pub fn pieces<'a>(
        &self,
        model: &Model,
        ways: impl IntoIterator<Item = &'a Group>,
    ) -> Vec<Piece> {
        let ways = ways.into_iter().enumerate();
        let own: HashMap<usize, usize> =
            ways.flat_map(|(way, group)| group.pieces.iter().map(move |&own| (own, way))).collect();
        let people = model.people - &self.uncut;
        let Scene { size, ground, .. } = self.scene;
        let rides = weights::riders(model.blocks, &people, size, ground, &self.uncut);
        let all = model.blocks.iter().enumerate();
        all.map(|(piece, &block)| Piece {
            block,
            way: own.get(&piece).copied(),
            uncut: self.uncut.contains(&piece),
            rides: rides.get(&piece).copied(),
        })
        .collect()
    }
}

/// What moves in one in a show, besides what always does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AsOne {
    Alone,
    Floors,
    Stacks,
    Storeys,
}

/// The numbers of *blocks* in groups of what begins at about the same height.
fn floors(blocks: &[Block]) -> Vec<Vec<usize>> {
    let Some(whole) = around(blocks) else { return Vec::new() };
    let low = |number: usize| blocks[number].low[1];
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    order.sort_by(|&a, &b| weights::in_turn(&[low(a), 0.0], &[low(b), 0.0]));
    let high = whole.high[1] - whole.low[1];
    let (mut found, mut before): (Vec<Vec<usize>>, f64) = (Vec::new(), 0.0);
    for number in order {
        let foot = low(number);
        match found.last_mut() {
            Some(own)
                if foot - before <= FLOOR_GAP * high && foot - low(own[0]) <= FLOOR_HIGH * high =>
            {
                own.push(number);
            }
            _ => found.push(vec![number]),
        }
        before = foot;
    }
    found
}

/// What the groups of a show are sorted by, the smallest first.
#[derive(Clone, Copy, Debug)]
pub enum Order {
    /// It grows from its foot.
    Far,
    NearLast,
    Low,
    LowAlone,
    /// From the top down, and before that the small things that stand around.
    HighFirst,
    LargeFirst,
    SmallFirst,
    Along,
    /// Mixed, but on the whole from the bottom to the top.
    ByChance,
    /// A blast goes out from the middle of the ground.
    FromTheBlast,
    /// What is light and high up.
    LightFirst,
}

impl Order {
    pub fn key(self, group: &Group, site: &Site) -> Key {
        let (block, scene, number) = (&group.block, &site.scene, group.number as f64);
        let (own, middle, whole) = (block.middle(), scene.whole.middle(), scene.whole);
        let from = |high: f64| {
            let foot: Way = [middle[0], high, middle[2]];
            length(minus(own, foot))
        };
        match self {
            Self::Far => [from(whole.low[1]), 0.0],
            Self::NearLast => [-from(whole.low[1]), 0.0],
            Self::Low => [block.low[1], from(whole.low[1])],
            Self::LowAlone => [block.low[1], 0.0],
            Self::HighFirst => {
                let is_small = surface(block) < SMALL * surface(&site.stands);
                [if is_small { f64::NEG_INFINITY } else { -block.high[1] }, -block.high[1]]
            }
            Self::LargeFirst => [-surface(block), 0.0],
            Self::SmallFirst => [surface(block), 0.0],
            Self::Along => {
                let deep = whole.high[2] - whole.low[2];
                [own[if whole.high[0] - whole.low[0] >= deep { 0 } else { 2 }], 0.0]
            }
            Self::ByChance => {
                [(block.low[1] - whole.low[1]) / scene.height() + chance(number, 4.0), 0.0]
            }
            Self::FromTheBlast => [from(scene.ground), 0.0],
            Self::LightFirst => {
                let light = weights::weight(block, &site.stands) + 0.3 * chance(number, 4.0);
                [light - (block.high[1] - scene.ground) / scene.height(), 0.0]
            }
        }
    }
}

/// How the turns follow each other: the seconds *apart*, and at most from the first to the last,
/// with the time of the *flight* of one in it.
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    pub apart: f64,
    pub spread: f64,
    pub flight: f64,
}

/// Of each of *found* the seconds after the first that it is its turn, in that *order*: after a
/// heavy one the next one waits longer.
pub fn turns(found: &[Group], order: &[usize], beat: Beat) -> Vec<f64> {
    let heaviest = found.iter().map(|own| own.weight).fold(0.0, f64::max);
    let heaviest = if heaviest == 0.0 { 1.0 } else { heaviest };
    let pause =
        |&number: &usize| beat.apart * (QUICK + (SLOW - QUICK) * found[number].weight / heaviest);
    let all: f64 = order[..order.len().saturating_sub(1)].iter().map(pause).sum();
    let squeezed = ((beat.spread - beat.flight).max(0.0) / all.max(1e-6)).min(1.0);
    let (mut turns, mut at) = (vec![0.0; found.len()], 0.0);
    for number in order {
        turns[*number] = at;
        at += pause(number) * squeezed;
    }
    turns
}
