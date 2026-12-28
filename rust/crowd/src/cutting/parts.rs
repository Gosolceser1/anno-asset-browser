//! The pieces of one part, as they get their numbers (_Numbers and _Floors in
//! app/model_parts.py).
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

use super::floors_of_part::{apart, floor_lines};
use super::ground::rise;
use super::room::{Ends, around, between_middles, diagonal, distance, first_least, length};
use super::room::{middle, rounded, shared};
use super::split::{Run, Spot, Stories};
use super::story_cuts::heights;
use super::things::{self, Thing, joined};
use crate::faces::Faces;
use crate::joined::Mesh;

/// Of its part's diagonal: a smaller piece stays with the one next to it.
pub const PIECE_SHARE: f64 = 0.22;
/// Of the model's diagonal: a smaller part is not cut into stories.
pub const STORIES_SHARE: f64 = 0.30;
/// Of its height: a thing that is no thicker, and reaches at least the second share of its
/// height into the ground, belongs to the building when that is no further than the third.
pub const SHEET: f64 = 0.1;
pub const BURIED: f64 = 0.35;
pub const AT_WALL: f64 = 0.1;
/// Of one part.
const MOST_PIECES: usize = 24;
/// Bits this small in the same cell of this size go together.
const CELL_SHARE: f64 = 0.01;
/// Of a story: a bit that reaches less far past a cut stays whole.
const STORY_BIT: f64 = 0.2;
/// Of the part's diagonal: a smaller bit is not looked at for what stands on a base.
const STANDS_SIZE: f64 = 0.03;
/// Pieces that share this much of their boxes are one.
const SAME_BOX: f64 = 0.75;

/// Triangles that are joined, as places in the list of their part.
pub struct Bit {
    pub room: Ends,
    pub triangles: Range<usize>,
}

/// A part that gets its pieces.
pub struct Part<'a> {
    pub room: Ends,
    pub size: f64,
    /// Largest first.
    pub bits: Vec<Bit>,
    pub triangles: Vec<u32>,
    pub meshes: Vec<Mesh<'a>>,
    /// The bits that go with another one.
    pub thin: BTreeMap<usize, usize>,
}

impl Part<'_> {
    fn of(&self, bit: &Bit) -> &[u32] {
        &self.triangles[bit.triangles.clone()]
    }

    /// The boxes of its pieces: its large bits, those in the same place (a wall and its windows)
    /// as one.
    fn large(&self) -> Vec<Ends> {
        let mut found: Vec<Ends> = Vec::new();
        for (number, bit) in self.bits.iter().enumerate() {
            if self.thin.contains_key(&number) {
                continue;
            }
            if diagonal(&bit.room) < PIECE_SHARE * self.size || found.len() == MOST_PIECES {
                break;
            }
            match found.iter_mut().find(|piece| shared(&bit.room, piece) >= SAME_BOX) {
                Some(piece) => *piece = around([&*piece, &bit.room]).unwrap_or(*piece),
                None => found.push(bit.room),
            }
        }
        found
    }

    /// Whether a bit comes off the wall as it is, so that no cut goes through it.
    fn flies(&self, number: usize) -> bool {
        self.thin.contains_key(&number)
            || diagonal(&self.bits[number].room) < PIECE_SHARE * self.size
    }
}

/// The spot that a box belongs to: the smallest around its middle, or the nearest one.
pub fn nearest<'a>(spots: impl IntoIterator<Item = &'a Spot>, own: &Ends) -> Option<&'a Spot> {
    let at = middle(own);
    first_least(spots, |spot| (rounded(distance(&spot.room, at)), between_middles(&spot.room, own)))
}

/// The heights at which to cut a part; none when it does not stand where its *faces* are.
pub fn cuts_of(faces: &Faces, part: &Part) -> Vec<f64> {
    let (Some(still), room) = (faces.around(), &part.room) else { return Vec::new() };
    let corner = |at: usize| length(std::array::from_fn(|axis| still[at + axis] - room[at + axis]));
    if corner(0).max(corner(3)) > CELL_SHARE * part.size {
        return Vec::new();
    }
    let mut large = part.large();
    if large.is_empty() {
        large.push(part.room);
    }
    let (mut edges, eaves) = floor_lines(&large);
    // Also what goes through a line where a floor or the roof starts anyway: it would hang down
    // from the upper floor.
    edges.extend(eaves);
    let high = rise(room);
    let cuts = heights(faces, room, &edges, room[4] - high);
    edges.extend(cuts);
    edges.sort_by(f64::total_cmp);
    edges.dedup();
    apart(&edges, high)
}

/// How far a bit of the part *whole* has to reach over one of *cuts* to be cut.
fn far(whole: &Ends, cuts: &[f64]) -> f64 {
    let mut levels = [&[whole[1], whole[4]], cuts].concat();
    levels.sort_by(f64::total_cmp);
    // A floor often starts right where the part does: that is no story.
    let least = CELL_SHARE * diagonal(whole);
    let stories = levels.windows(2).map(|own| own[1] - own[0]).filter(|&high| high > least);
    STORY_BIT * stories.fold(f64::INFINITY, f64::min)
}

fn crosses(own: &Ends, cut: f64, least: f64) -> bool {
    cut - own[1] > least && own[4] - cut > least
}

/// The number of the floor that *at* is on.
fn floor_at(cuts: &[f64], at: f64) -> usize {
    cuts.partition_point(|&cut| cut <= at)
}

/// A bit that no cut goes through, and its piece.
struct Uncut {
    bit: usize,
    piece: usize,
    thin: bool,
}

/// Numbers the pieces while the parts are looked through.
pub struct Making {
    pub piece_of: Vec<u32>,
    pub parts: Vec<Vec<usize>>,
    pub boxes: Vec<Ends>,
    pub spots: Vec<Spot>,
    pub stories: BTreeMap<usize, Stories>,
    pub small: Vec<Thing>,
    /// Those that are too small for a number of their own.
    pub tiny: Vec<Thing>,
    /// The same of those in a crowd.
    pub people: Vec<Thing>,
}

impl Making {
    pub fn new(triangles: usize) -> Self {
        Self {
            piece_of: vec![0; triangles],
            parts: Vec::new(),
            boxes: Vec::new(),
            spots: Vec::new(),
            stories: BTreeMap::new(),
            small: Vec::new(),
            tiny: Vec::new(),
            people: Vec::new(),
        }
    }

    pub fn story_at(&self, piece: usize, height: f64) -> usize {
        let own = self.stories.get(&piece);
        own.map_or(piece, |own| own.pieces[floor_at(&own.cuts, height)])
    }

    /// The piece that a small part is next to, of those of *spots*.
    pub fn beside(&self, spots: &[Spot], room: &Ends) -> Option<usize> {
        Some(self.story_at(nearest(spots, room)?.piece, middle(room)[1]))
    }

    pub fn add_part(&mut self, runs: &[Run], part: &Part, cuts: &[f64]) -> Option<()> {
        let first = self.boxes.len();
        let placement = runs.first().map(|run| run.placement);
        let mut pieces = part.large();
        if pieces.len() < 2 && cuts.is_empty() {
            self.parts.push(vec![first]);
            self.boxes.push(part.room);
            self.mark(runs, first);
            self.spots.push(Spot { room: part.room, piece: first, placement });
            let all = (0..part.bits.len()).map(|bit| {
                let thin = part.thin.contains_key(&bit);
                Uncut { bit, piece: first, thin }
            });
            return self.keep_small(part, all.collect());
        }
        if pieces.is_empty() {
            pieces.push(part.room); // nothing but small bits: one piece, cut into stories
        }
        self.parts.push((first..first + pieces.len()).collect());
        self.boxes.extend(&pieces);
        let large: Vec<Spot> = pieces
            .iter()
            .zip(first..)
            .map(|(&room, piece)| Spot { room, piece, placement })
            .collect();
        self.spots.extend(&large);
        let far = far(&part.room, cuts);
        let all: Vec<usize> = (0..part.bits.len()).collect();
        if !cuts.is_empty() {
            self.cut(part, &all, &large, cuts, false)?;
        }
        let mut floors = Floors::new(self, large.clone(), cuts);
        if !cuts.is_empty() {
            let stay: Vec<usize> =
                all.iter().copied().filter(|&number| !part.flies(number)).collect();
            let posts = self.cut_alike(part, &stay, cuts)?;
            floors.know(self, posts);
            let whole = part.bits.iter().map(|bit| bit.room);
            floors.fill(
                self,
                whole.filter(|own| !cuts.iter().any(|&cut| crosses(own, cut, far))),
                far,
            );
        }
        let mut uncut = self.place_bits(part, &large, &floors, far)?;
        for (number, base) in on_a_base(part, &uncut, cuts, far) {
            uncut[number].piece = uncut[base].piece;
            self.mark_bit(part, uncut[number].bit, uncut[number].piece);
        }
        self.keep_small(part, uncut)
    }

    /// Give each bit its piece; those that no cut goes through come back.
    fn place_bits(
        &mut self,
        part: &Part,
        large: &[Spot],
        floors: &Floors,
        far: f64,
    ) -> Option<Vec<Uncut>> {
        let (cuts, cell) = (floors.cuts, CELL_SHARE * part.size);
        let mut whole = Vec::new();
        let mut known = HashMap::new(); // cell -> the piece of a bit in it
        let mut went = vec![0; part.bits.len()];
        // A strip goes with what it lies on, wherever that went, so it comes after it.
        let solid = (0..part.bits.len()).filter(|number| !part.thin.contains_key(number));
        for number in solid.chain(part.thin.keys().copied()) {
            let own = &part.bits[number].room;
            let carrier = part.thin.get(&number).copied();
            let mut piece = match carrier {
                Some(carrier) => went[carrier],
                None => {
                    let place = middle(own).map(|value| (value / cell).floor() as i64);
                    match known.get(&place) {
                        Some(&piece) if diagonal(own) <= cell => piece,
                        _ => {
                            let piece = nearest(large, own)?.piece;
                            known.insert(place, piece);
                            piece
                        }
                    }
                }
            };
            let through: Vec<f64> = if part.flies(number) {
                Vec::new()
            } else {
                cuts.iter().copied().filter(|&cut| crosses(own, cut, far)).collect()
            };
            if !through.is_empty() {
                piece = floors.cut_too(self, piece, own, &through);
                went[number] = piece;
            } else {
                went[number] = piece;
                piece = self.story_at(piece, middle(own)[1]);
                // Beams reach their wall through others, and may lie high above it.
                if carrier.is_none_or(|other| is_apart(own, &part.bits[other].room, far)) {
                    piece = floors.beside(piece, own);
                    went[number] = piece;
                }
                whole.push(Uncut { bit: number, piece, thin: carrier.is_some() });
            }
            self.mark_bit(part, number, piece);
        }
        Some(whole)
    }

    /// Keep the small ones of the bits, and the strips, as things of their own.
    fn keep_small(&mut self, part: &Part, bits: Vec<Uncut>) -> Option<()> {
        let mut on_piece: Vec<(usize, Vec<Thing>)> = Vec::new();
        let mut places = HashMap::new();
        for own in bits {
            let bit = &part.bits[own.bit];
            let share = diagonal(&bit.room) / part.size;
            let thing = |triangles| Thing {
                room: bit.room,
                triangles,
                piece: own.piece,
                like: None,
                base: bit.room,
            };
            if !own.thin && !(things::LEAST..PIECE_SHARE).contains(&share) {
                if share < things::LEAST {
                    self.tiny.push(thing(part.of(bit).to_vec()));
                }
                continue;
            }
            let place = *places.entry(own.piece).or_insert_with(|| {
                on_piece.push((own.piece, Vec::new()));
                on_piece.len() - 1
            });
            on_piece[place].1.push(thing(part.of(bit).to_vec()));
        }
        for (piece, own) in on_piece {
            let (alone, woven): (Vec<Thing>, _) =
                own.into_iter().partition(|own| diagonal(&own.room) >= things::WOVEN * part.size);
            self.small.extend(alone);
            self.small.extend(joined(woven, piece)?);
        }
        Some(())
    }

    /// Make stories of the pieces *large* that go through *cuts*, from those of *bits* that make
    /// up each, or *every* one.
    fn cut(
        &mut self,
        part: &Part,
        bits: &[usize],
        large: &[Spot],
        cuts: &[f64],
        every: bool,
    ) -> Option<()> {
        let far = far(&part.room, cuts);
        for spot in large {
            let own: Vec<f64> =
                cuts.iter().copied().filter(|&cut| crosses(&spot.room, cut, far)).collect();
            if own.is_empty() {
                continue;
            }
            let is_of = |bit: &&Bit| {
                every || spot.room == part.room || shared(&bit.room, &spot.room) >= SAME_BOX
            };
            let bits = bits.iter().map(|&number| &part.bits[number]).filter(is_of);
            let triangles: Vec<u32> = bits.flat_map(|bit| part.of(bit)).copied().collect();
            let faces = Faces::of(&part.meshes, &triangles)?;
            let Some(found) = story_boxes(&faces, &spot.room, &own) else { continue };
            let next = self.boxes.len();
            let new = next..next + found.len() - 1;
            self.boxes[spot.piece] = found[0];
            self.boxes.extend(&found[1..]);
            self.parts.last_mut()?.extend(new.clone());
            let pieces = std::iter::once(spot.piece).chain(new).collect();
            self.stories.insert(spot.piece, Stories { cuts: own, pieces });
        }
        Some(())
    }

    /// Pieces of their own for small *bits*, like the posts of a front, that go through lines at
    /// which no piece is cut together: one for all with the same.
    fn cut_alike(&mut self, part: &Part, bits: &[usize], cuts: &[f64]) -> Option<Vec<Spot>> {
        let far = far(&part.room, cuts);
        let mut alike: Vec<(Vec<f64>, Vec<usize>)> = Vec::new();
        for &number in bits {
            let own = &part.bits[number].room;
            let through: Vec<f64> =
                cuts.iter().copied().filter(|&cut| crosses(own, cut, far)).collect();
            if through.is_empty() || self.stories.values().any(|own| holds(own, &through)) {
                continue;
            }
            match alike.iter_mut().find(|(lines, _)| *lines == through) {
                Some((_, own)) => own.push(number),
                None => alike.push((through, vec![number])),
            }
        }
        let mut made = Vec::new();
        for (_, own) in alike {
            let room = around(own.iter().map(|&number| &part.bits[number].room))?;
            let spot = Spot { room, piece: self.boxes.len(), placement: None };
            self.boxes.push(room);
            self.parts.last_mut()?.push(spot.piece);
            self.cut(part, &own, &[spot], cuts, true)?;
            if self.stories.contains_key(&spot.piece) {
                made.push(spot);
            } else {
                self.boxes.pop(); // nothing to cut in one of the stories
                self.parts.last_mut()?.pop();
            }
        }
        Some(made)
    }

    /// A small part that goes with *piece* of another one; it is a thing from then on.
    pub fn ride(&mut self, runs: &[Run], room: Ends, piece: usize) -> Thing {
        self.mark(runs, piece);
        let placement = runs.first().map(|run| run.placement);
        self.spots.push(Spot { room, piece, placement });
        let triangles = runs.iter().flat_map(|run| run.triangles.clone()).collect();
        Thing { room, triangles, piece, like: None, base: room }
    }

    /// Put down *runs* with their *rooms* as one piece that is never cut, however small each is;
    /// what is small goes with it only where one of them is the nearest.
    /// Its box ends at the height 0, on which the game builds, not at the top of a railing.
    pub fn lay(&mut self, runs: &[Run], rooms: &[Ends], mut room: Ends) -> usize {
        room[4] = room[4].min(0.0).max(room[1]);
        let piece = self.boxes.len();
        self.parts.push(vec![piece]);
        self.boxes.push(room);
        self.mark(runs, piece);
        let spot =
            |(run, &room): (&Run, &Ends)| Spot { room, piece, placement: Some(run.placement) };
        self.spots.extend(runs.iter().zip(rooms).map(spot));
        piece
    }

    fn mark(&mut self, runs: &[Run], piece: usize) {
        for run in runs {
            let own = run.triangles.start as usize..run.triangles.end as usize;
            self.piece_of[own].fill(piece as u32);
        }
    }

    fn mark_bit(&mut self, part: &Part, number: usize, piece: usize) {
        for &triangle in part.of(&part.bits[number]) {
            self.piece_of[triangle as usize] = piece as u32;
        }
    }
}

/// Whether what is cut like *own* is cut at all *lines*.
fn holds(own: &Stories, lines: &[f64]) -> bool {
    lines.iter().all(|line| own.cuts.contains(line))
}

/// Whether *own* lies more than *least* above or below the *other*.
fn is_apart(own: &Ends, other: &Ends, least: f64) -> bool {
    own[1] - other[4] > least || other[1] - own[4] > least
}

/// The boxes of what lies between *cuts*; None when there is nothing in one of the stories.
fn story_boxes(faces: &Faces, room: &Ends, cuts: &[f64]) -> Option<Vec<Ends>> {
    let levels = [&[room[1]], cuts, &[room[4]]].concat();
    let own = levels.windows(2).map(|own| {
        let (low, high) = (own[0], own[1]);
        let mut found = faces.between(low, high)?;
        (found[1], found[4]) = (found[1].max(low), found[4].min(high));
        Some(found)
    });
    own.collect()
}

/// Those of the bits that stand free on a small one just below one of *cuts*, like a statue, and
/// their base: they belong to its floor and touch nothing on their own.
fn on_a_base(part: &Part, bits: &[Uncut], cuts: &[f64], least: f64) -> Vec<(usize, usize)> {
    if cuts.is_empty() {
        return Vec::new();
    }
    let size = part.size;
    let rooms = bits.iter().map(|own| part.bits[own.bit].room).enumerate();
    let seen: Vec<(usize, Ends)> =
        rooms.filter(|(_, own)| diagonal(own) >= STANDS_SIZE * size).collect();
    let touch = CELL_SHARE * size;
    let touches = |one: &Ends, two: &Ends| {
        (0..3).all(|axis| two[axis] <= one[axis + 3] + touch && two[axis + 3] >= one[axis] - touch)
    };
    let mut found = Vec::new();
    for (number, own) in &seen {
        let floor = floor_at(cuts, middle(own)[1]);
        if floor == 0 || own[1] - cuts[floor - 1] > least || diagonal(own) >= PIECE_SHARE * size {
            continue;
        }
        let mut near = seen.iter().filter(|(other, its)| other != number && touches(own, its));
        let is_base = |its: &Ends| {
            floor_at(cuts, middle(its)[1]) < floor && diagonal(its) < PIECE_SHARE * size
        };
        if let Some((base, its)) = near.next()
            && is_base(its)
            && near.all(|(_, its)| is_base(its))
        {
            found.push((*number, *base));
        }
    }
    found
}

/// Finds a piece on the same floor for a bit of a part that is cut: one that goes with the floor
/// above would hang down from it.
struct Floors<'a> {
    cuts: &'a [f64],
    large: Vec<Spot>,
    /// The pieces on each floor.
    own: BTreeMap<usize, Vec<Spot>>,
    floor_of: HashMap<usize, usize>,
}

impl<'a> Floors<'a> {
    fn new(making: &Making, large: Vec<Spot>, cuts: &'a [f64]) -> Self {
        let mut found = Self { cuts, large, own: BTreeMap::new(), floor_of: HashMap::new() };
        if let (false, Some(pieces)) = (cuts.is_empty(), making.parts.last()) {
            found.take(making, pieces);
        }
        found
    }

    /// The *pieces* carry what is on the floors that have none yet.
    fn take(&mut self, making: &Making, pieces: &[usize]) {
        let mut found: BTreeMap<usize, Vec<Spot>> = BTreeMap::new();
        for &piece in pieces {
            let room = making.boxes[piece];
            let floor = self.floor(&room);
            if !self.own.contains_key(&floor) {
                found.entry(floor).or_default().push(Spot { room, piece, placement: None });
                self.floor_of.insert(piece, floor);
            }
        }
        self.own.extend(found);
    }

    /// The *pieces* are cut too, but only what has no other piece on its floor goes with them:
    /// they can be all around the building.
    fn know(&mut self, making: &Making, pieces: Vec<Spot>) {
        let cut = pieces.iter().filter_map(|spot| making.stories.get(&spot.piece));
        let all: Vec<usize> = cut.flat_map(|own| own.pieces.iter().copied()).collect();
        self.large.extend(pieces);
        self.take(making, &all);
    }

    /// A piece of its own for the *bits* on each floor without one, like the many posts and beams
    /// of a roof, when they reach higher than *least*.
    fn fill(&mut self, making: &mut Making, bits: impl Iterator<Item = Ends>, least: f64) {
        let mut lost: BTreeMap<usize, Vec<Ends>> = BTreeMap::new();
        for own in bits {
            let floor = self.floor(&own);
            if !self.own.contains_key(&floor) {
                lost.entry(floor).or_default().push(own);
            }
        }
        for (floor, own) in lost {
            let Some(room) = around(&own).filter(|room| room[4] - room[1] > least) else {
                continue;
            };
            let piece = making.boxes.len();
            making.boxes.push(room);
            making.parts.last_mut().into_iter().for_each(|part| part.push(piece));
            self.own.insert(floor, vec![Spot { room, piece, placement: None }]);
            self.floor_of.insert(piece, floor);
        }
    }

    fn floor(&self, own: &Ends) -> usize {
        floor_at(self.cuts, middle(own)[1])
    }

    /// *piece*, or the nearest one on the floor that a bit is on.
    fn beside(&self, piece: usize, bit: &Ends) -> usize {
        let floor = self.floor(bit);
        if self.cuts.is_empty() || self.floor_of.get(&piece) == Some(&floor) {
            return piece;
        }
        let there = self.own.get(&floor).and_then(|own| nearest(own, bit));
        there.map_or(piece, |spot| spot.piece)
    }

    /// *piece*, or the nearest one that is cut wherever a bit goes *through* a line.
    fn cut_too(&self, making: &Making, piece: usize, bit: &Ends, through: &[f64]) -> usize {
        let fits = |piece: usize| making.stories.get(&piece).is_some_and(|own| holds(own, through));
        if fits(piece) {
            return piece;
        }
        let found = nearest(self.large.iter().filter(|spot| fits(spot.piece)), bit);
        found.map_or(piece, |spot| spot.piece)
    }
}
