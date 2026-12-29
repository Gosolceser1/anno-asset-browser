//! The pieces of a model, from its triangles (`split` in app/model_parts.py). A part is what the
//! game's object file places by itself. A piece is what is joined corner to corner inside a part;
//! small ones stay with the nearest large one, and walls that go through several stories are cut.
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::ground::{ground_in, ground_of};
use super::parts::{AT_WALL, BURIED, PIECE_SHARE, SHEET, STORIES_SHARE, cuts_of};
use super::parts::{Bit, Making, Part};
use super::people::{Cutout, Figures, on_each, under};
use super::room::{Ends, around, diagonal, first_most, gap, height, middle, sort_by_size};
use super::strips;
use super::things::{Thing, is_room, numbered, pole_of, poles, settle};
use crate::boxes;
use crate::faces::Faces;
use crate::joined::{self, Mesh};

/// Of the model's diagonal: a smaller part goes where the one next to it goes.
/// Of the model's diagonal: a smaller part goes with the one next to it.
pub const PART_SHARE: f64 = 0.05;
/// Of the model's diagonal: a smaller part is never taken into pieces.
const SPLIT_SHARE: f64 = 0.20;

/// Triangles that follow each other and are placed together.
#[derive(Clone, Debug)]
pub struct Run {
    pub triangles: Range<u32>,
    /// What the object file places by itself: things on its joints have the same.
    pub part: u32,
    /// Its own entry in the object file.
    pub placement: u32,
    /// How many of its triangles have a material that sways like a plant.
    pub swaying: u32,
    /// Whether it only moves as a whole: a mesh that the card draws several times, or a body.
    pub copied: bool,
    /// Whether it is paving that a building lays on the ground.
    pub paving: bool,
}

/// A model as the card gets it.
#[derive(Clone, Copy)]
pub struct Model<'a> {
    /// Of every corner *each* numbers, its place first.
    pub numbers: &'a [f32],
    pub each: usize,
    /// Three corners of every triangle.
    pub corners: &'a [u32],
    pub runs: &'a [Run],
    /// The people, where they are a crowd.
    pub crowd: &'a [Figures],
    /// Where the ground is cut away.
    pub cutouts: &'a [Cutout],
}

/// A place on the model, and the piece it goes with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub room: Ends,
    pub piece: usize,
    pub placement: Option<u32>,
}

/// Where a piece is cut, and the numbers of what lies between the cuts: the lowest is the piece.
#[derive(Clone, Debug, PartialEq)]
pub struct Stories {
    pub cuts: Vec<f64>,
    pub pieces: Vec<usize>,
}

pub struct Split {
    /// The piece of each triangle. One that is cut keeps its triangles whole: the card draws it
    /// once for each story.
    pub piece_of: Vec<u32>,
    /// The same, but the number of the small thing that a triangle is of.
    pub numbers: Vec<u32>,
    /// The numbers of the pieces of each part.
    pub parts: Vec<Vec<usize>>,
    /// The box of each piece's own large bit.
    pub boxes: Vec<Ends>,
    pub spots: Vec<Spot>,
    pub stories: BTreeMap<usize, Stories>,
    /// Which of the parts are trees and bushes.
    pub plants: Vec<bool>,
    /// The small things, numbered after the pieces.
    pub things: Vec<Thing>,
    /// Which pieces are the ground of the model.
    pub ground: Vec<bool>,
    /// The numbers of the things that are people in a crowd.
    pub people: BTreeSet<usize>,
    /// The parts of people who are on several pieces, and the number of each of them.
    pub copies: Vec<(u32, Vec<usize>)>,
}

impl Split {
    /// The box of each piece with all the small things that go with it: the rocks of a floor may
    /// lie far from the only large one there.
    pub fn reaches(&self) -> Vec<Ends> {
        let mut found = self.boxes.clone();
        for thing in &self.things {
            let own = &mut found[thing.piece];
            *own = around([&*own, &thing.room]).unwrap_or(*own);
        }
        found
    }
}

/// The pieces of *model*; None when it has no triangles or its numbers do not fit together.
pub fn split(model: &Model) -> Option<Split> {
    split_on(model, None, &[])
}

/// The same, on the ground that its game lays under it, the part *laid*: that is one piece, and
/// all else is measured and cut as if it were not there. The parts *wholes* are people, animals and
/// cloth: however tall they are among small things, they have no stories.
pub fn split_on(model: &Model, laid: Option<u32>, wholes: &[u32]) -> Option<Split> {
    let mut parts: Vec<Whole> = groups(model)
        .into_iter()
        .map(|runs| Gathered::of(model, &runs)?.measured(runs))
        .collect::<Option<_>>()?;
    let is_laid = |part: &Whole| laid == Some(part.runs[0].part);
    // Where there is nothing else it is a part like any other.
    let at = parts.iter().position(is_laid).filter(|_| parts.len() > 1);
    let laid = at.map(|own| parts.remove(own));
    let size = diagonal(&around(parts.iter().map(|part| &part.room))?);
    let large = large_ones(&parts, size);
    let own: Vec<&Whole> = parts.iter().zip(&large).filter(|(_, is)| **is).map(own_part).collect();
    let is_among = |part: &Whole| model.crowd.iter().any(|own| own.part == part.runs[0].part);
    // Without anything to stand on they are parts like any other.
    let stands = own.iter().any(|part| !part.is_plant() && !is_among(part));
    let people = if stands { model.crowd } else { &[] };
    let figures = |part: &Whole| people.iter().find(|own| own.part == part.runs[0].part);
    let is_crowd = |part: &Whole| figures(part).is_some();
    let many = own.iter().filter(|part| !is_crowd(part)).count();
    let mut making = Making::new(model.corners.len() / 3);
    let mut plants = Vec::new();
    let mut carry = Vec::new(); // the parts that one can stand on
    for &part in own.iter().filter(|part| !is_crowd(part)) {
        let plant = part.is_plant();
        plants.push(plant);
        if !plant {
            carry.push((part, making.parts.len()));
        }
        // A bush among others is one thing; its leaves would only be a cloud.
        let apart = !(many > 1 && plant) && diagonal(&part.room) >= SPLIT_SHARE * size;
        let is_house = !wholes.contains(&part.runs[0].part);
        part.cut_into(&mut making, size, [apart, is_house])?;
    }
    let mut lies = None;
    if let Some(own) = &laid {
        let rooms: Vec<Ends> =
            own.runs.iter().map(|run| own.own.room_of(run)).collect::<Option<_>>()?;
        plants.push(false);
        carry.push((own, making.parts.len()));
        lies = Some(making.lay(&own.runs, &rooms, own.room));
    }
    let spots = making.spots.clone();
    let mut crowd = Crowd::look_down(people, model.cutouts, &making, &carry)?;
    let mut hung = Vec::new();
    for (part, is_large) in parts.iter().zip(&large) {
        if let Some(own) = figures(part) {
            crowd.stand(&mut making, part, own)?;
        } else if !is_large {
            let piece = making.beside(&spots, &part.room)?;
            let own = making.ride(&part.runs, part.room, piece);
            hung.push(own);
        }
    }
    hang(&mut making, hung, size);
    take_off_the_ground(&mut making);
    let mut found = numbered_all(making, plants, lies);
    crowd.number(&mut found);
    Some(found)
}

/// Which parts are not so small that they go with the one next to them; at least one is.
fn large_ones(parts: &[Whole], size: f64) -> Vec<bool> {
    let large: Vec<bool> =
        parts.iter().map(|part| diagonal(&part.room) >= PART_SHARE * size).collect();
    if large.contains(&true) {
        return large;
    }
    let largest = first_most(0..parts.len(), |&number| diagonal(&parts[number].room));
    (0..parts.len()).map(|number| Some(number) == largest).collect()
}

/// All pieces have their numbers: the small things get theirs after them.
/// *lies*: the piece that the game lays under it, the last one.
fn numbered_all(making: Making, plants: Vec<bool>, lies: Option<usize>) -> Split {
    let Making { piece_of, parts, boxes, spots, stories, small, tiny, people } = making;
    let heads = people.len();
    let mut things = numbered(people, small, boxes.len());
    // Not of what is laid under it, neither for its size nor for what else is ground.
    let own = lies.unwrap_or(boxes.len());
    let size = around(&boxes[..own]).map_or(0.0, |own| diagonal(&own));
    settle(&mut things, tiny, heads, size);
    let mut numbers = piece_of.clone();
    for (own, number) in things.iter().zip(boxes.len() as u32..) {
        own.triangles.iter().for_each(|&triangle| numbers[triangle as usize] = number);
    }
    let parts_of_it = parts.len() - usize::from(lies.is_some());
    let mut ground = ground_in(&boxes[..own], &parts[..parts_of_it]);
    ground.resize(boxes.len(), true);
    Split {
        ground,
        piece_of,
        numbers,
        parts,
        boxes,
        spots,
        stories,
        plants,
        things,
        people: BTreeSet::new(),
        copies: Vec::new(),
    }
}

fn own_part<'a>((part, _): (&'a Whole, &bool)) -> &'a Whole {
    part
}

/// A part of people on its pieces.
struct There {
    part: u32,
    first_triangle: u32,
    /// The piece with the most of them first, each with the box around those.
    on: Vec<(usize, Ends)>,
}

/// The people of a crowd and what is under them.
struct Crowd {
    /// Of each part the piece of each of its people.
    under: Vec<(u32, Vec<usize>)>,
    there: Vec<There>,
}

impl Crowd {
    /// *carry*: the parts to stand on, and their numbers among those with pieces.
    fn look_down(
        people: &[Figures],
        cutouts: &[Cutout],
        making: &Making,
        carry: &[(&Whole, usize)],
    ) -> Option<Self> {
        let mut found = Self { under: Vec::new(), there: Vec::new() };
        if people.is_empty() {
            return Some(found);
        }
        let meshes = |paving: bool| {
            let runs =
                carry.iter().flat_map(|(part, _)| part.runs.iter().map(move |run| (part, run)));
            let own = runs.filter(move |(_, run)| run.paving == paving);
            own.filter_map(|(part, run)| part.own.mesh_of(run)).collect::<Vec<_>>()
        };
        let pieces = carry.iter().flat_map(|&(_, number)| &making.parts[number]);
        let pieces: BTreeSet<usize> = pieces.copied().collect();
        let solid: Vec<Spot> =
            making.spots.iter().filter(|spot| pieces.contains(&spot.piece)).copied().collect();
        let (walls, paving) = (meshes(false), meshes(true));
        // All at once: it takes a look at every triangle.
        let rooms: Vec<Ends> = people.iter().flat_map(|own| own.rooms.iter().copied()).collect();
        let mut hits = under(&rooms, &walls, &paving, cutouts)?.into_iter();
        for own in people {
            let on = own.rooms.iter().zip(hits.by_ref()).map(|(room, hit)| match hit {
                Some((triangle, height)) => {
                    let piece = making.piece_of[triangle as usize] as usize;
                    Some(making.story_at(piece, height))
                }
                None => making.beside(&solid, room),
            });
            found.under.push((own.part, on.collect::<Option<_>>()?));
        }
        Some(found)
    }

    /// Put a *part* of people on their pieces; the mesh itself goes with the first.
    fn stand(&mut self, making: &mut Making, part: &Whole, own: &Figures) -> Option<()> {
        let (_, under) = self.under.iter().find(|(other, _)| *other == own.part)?;
        let there = on_each(&own.rooms, under)?;
        let &(piece, room) = there.first()?;
        let thing = making.ride(&part.runs, room, piece);
        making.people.push(thing);
        let placement = part.runs.first().map(|run| run.placement);
        let others = there[1..].iter().map(|&(piece, room)| Spot { room, piece, placement });
        making.spots.extend(others);
        let first_triangle = part.runs.first()?.triangles.start;
        self.there.push(There { part: own.part, first_triangle, on: there });
        Some(())
    }

    /// Give each part a number on every piece that some of it are on.
    fn number(self, split: &mut Split) {
        let pieces = split.boxes.len();
        for There { part, first_triangle, on } in self.there {
            let number = split.numbers[first_triangle as usize] as usize;
            let host = split.things.get(number.wrapping_sub(pieces)).map(|own| own.piece);
            let mut own = BTreeMap::new();
            for (piece, room) in on {
                let next = pieces + split.things.len();
                // That of the piece where there is none left.
                let mut its = piece;
                if host.unwrap_or(number) == piece {
                    its = number;
                } else if host.is_some() && is_room(next) {
                    its = next;
                    let triangles = Vec::new();
                    split.things.push(Thing {
                        room,
                        triangles,
                        piece,
                        like: Some(number),
                        base: room,
                    });
                }
                own.insert(piece, its);
            }
            split.people.extend(own.values().filter(|&&own| own >= pieces));
            let under = self.under.iter().find(|(other, _)| *other == part);
            if let (true, Some((_, under))) = (own.len() > 1, under) {
                split.copies.push((part, under.iter().map(|piece| own[piece]).collect()));
            }
        }
    }
}

/// The runs of each part, in the order in which the parts begin.
fn groups(model: &Model) -> Vec<Vec<Run>> {
    let mut found: Vec<Vec<Run>> = Vec::new();
    let mut places = BTreeMap::new();
    for run in model.runs.iter().filter(|run| !run.triangles.is_empty()) {
        let place = *places.entry(run.part).or_insert_with(|| {
            found.push(Vec::new());
            found.len() - 1
        });
        found[place].push(run.clone());
    }
    found
}

/// The places of the corners of some runs, numbered among themselves.
struct Gathered {
    axes: [Vec<f32>; 3],
    corners: Vec<u32>,
    /// The first triangle of each run, and where its corners are in the list.
    starts: Vec<(u32, Range<usize>)>,
}

/// A part with the box around all of it.
struct Whole {
    runs: Vec<Run>,
    own: Gathered,
    room: Ends,
}

impl Gathered {
    fn of(model: &Model, runs: &[Run]) -> Option<Self> {
        let mut found = Self { axes: Default::default(), corners: Vec::new(), starts: Vec::new() };
        for run in runs {
            let own = 3 * run.triangles.start as usize..3 * run.triangles.end as usize;
            let start = found.corners.len();
            found.corners.extend(model.corners.get(own)?);
            found.starts.push((run.triangles.start, start..found.corners.len()));
        }
        found.starts.sort_by_key(|(first, _)| *first);
        let (low, high) = (*found.corners.iter().min()?, *found.corners.iter().max()?);
        found.corners.iter_mut().for_each(|corner| *corner -= low);
        let used = model.each * low as usize..model.each * (high as usize + 1);
        for corner in model.numbers.get(used)?.chunks_exact(model.each) {
            for (axis, &value) in found.axes.iter_mut().zip(corner) {
                axis.push(value);
            }
        }
        Some(found)
    }

    /// As its runs lie in the model, the first triangle first.
    fn meshes(&self) -> Vec<Mesh<'_>> {
        self.starts.iter().map(|(first, own)| self.mesh(*first, own.clone())).collect()
    }

    fn mesh(&self, first: u32, own: Range<usize>) -> Mesh<'_> {
        let [x, y, z] = &self.axes;
        Mesh { x, y, z, corners: &self.corners[own], first }
    }

    fn mesh_of(&self, run: &Run) -> Option<Mesh<'_>> {
        let place = self.starts.binary_search_by_key(&run.triangles.start, |(first, _)| *first);
        let (first, own) = self.starts.get(place.ok()?)?;
        Some(self.mesh(*first, own.clone()))
    }

    fn room_of(&self, run: &Run) -> Option<Ends> {
        let mut found = [[0.0; 6]];
        boxes::measure(&[self.mesh_of(run)?], None, &mut found)?;
        Some(found[0])
    }

    fn measured(self, runs: Vec<Run>) -> Option<Whole> {
        let rooms: Vec<Ends> = runs.iter().map(|run| self.room_of(run)).collect::<Option<_>>()?;
        // Not what is put away in one point, unless all is.
        let there = around(rooms.iter().filter(|room| diagonal(room) > 0.0));
        let room = there.or_else(|| around(&rooms))?;
        Some(Whole { runs, own: self, room })
    }
}

impl Whole {
    /// Whether most of its triangles have a material that sways like a plant.
    fn is_plant(&self) -> bool {
        let count = |own: fn(&Run) -> u64| self.runs.iter().map(own).sum::<u64>();
        2 * count(|run| run.swaying.into()) > count(|run| run.triangles.len() as u64)
    }

    /// Number its pieces; *whole*: the size of the model; *apart*: whether it may be taken into
    /// some.
    /// *apart*: into what is joined, *cuts*: and into stories.
    fn cut_into(&self, making: &mut Making, whole: f64, [apart, cuts]: [bool; 2]) -> Option<()> {
        let size = diagonal(&self.room);
        let (mut bits, triangles) = if apart { self.bits()? } else { Default::default() };
        sort_by_size(&mut bits, |bit| diagonal(&bit.room));
        let rooms: Vec<Ends> = bits.iter().map(|bit| bit.room).collect();
        // Its triangles bit after bit, to look at any number of them.
        let mut ends = Vec::with_capacity(bits.len());
        let mut in_turn = Vec::with_capacity(triangles.len());
        for bit in &bits {
            in_turn.extend(&triangles[bit.triangles.clone()]);
            ends.push(in_turn.len() as f64);
        }
        let meshes = self.own.meshes();
        let faces = Faces::of(&meshes, &in_turn)?;
        let part = Part {
            thin: strips::find(&rooms, &faces.areas(&ends)?, PIECE_SHARE * size),
            room: self.room,
            size,
            bits,
            triangles,
            meshes,
        };
        let large = cuts && !part.bits.is_empty() && size >= STORIES_SHARE * whole;
        let cuts = if large { cuts_of(&faces, &part) } else { Vec::new() };
        making.add_part(&self.runs, &part, &cuts)
    }

    /// What is joined corner to corner, and the meshes that move only as a whole; their
    /// triangles are places in the second list.
    fn bits(&self) -> Option<(Vec<Bit>, Vec<u32>)> {
        let starts = |copied: bool| {
            let runs = self.runs.iter().filter(move |run| run.copied == copied);
            runs.map(|run| run.triangles.start).collect::<Vec<_>>()
        };
        let single = starts(false);
        if single.is_empty() {
            return Some(Default::default());
        }
        let own = self.own.starts.iter().filter(|(first, _)| single.contains(first));
        let meshes: Vec<_> =
            own.map(|(first, corners)| self.own.mesh(*first, corners.clone())).collect();
        let found = joined::find(&meshes, None)?;
        let mut triangles = found.triangles;
        let begins = std::iter::once(0).chain(found.ends.iter().copied());
        let groups = begins.zip(&found.ends).map(|(start, &end)| start as usize..end as usize);
        let mut bits: Vec<Bit> =
            groups.zip(found.boxes).map(|(triangles, room)| Bit { room, triangles }).collect();
        sort_by_size(&mut bits, |bit| diagonal(&bit.room));
        for run in self.runs.iter().filter(|run| run.copied) {
            let start = triangles.len();
            triangles.extend(run.triangles.clone());
            let room = self.own.room_of(run)?;
            bits.push(Bit { room, triangles: start..triangles.len() });
        }
        Some((bits, triangles))
    }
}

/// Put the small parts *hung* with the rest: a flag goes with the piece of its pole, not with the
/// building behind it.
fn hang(making: &mut Making, hung: Vec<Thing>, size: f64) {
    let first = making.small.len();
    making.small.extend(hung);
    let poles = poles(&making.small);
    for number in first..making.small.len() {
        let Some(pole) = pole_of(number, &making.small, &poles, size) else { continue };
        let piece = making.small[pole].piece;
        let own = &mut making.small[number];
        own.piece = piece;
        for &triangle in &own.triangles {
            making.piece_of[triangle as usize] = piece as u32;
        }
    }
}

/// Give the building its sheets that stand in the ground beside a wall, like the leaves of a
/// door: they reach as deep into it as they are high over it, which no fence, lamp or plant does.
fn take_off_the_ground(making: &mut Making) {
    let boxes = &making.boxes;
    let ground = ground_of(boxes);
    let tops = boxes.iter().zip(&ground).filter(|(_, is)| **is).map(|(own, _)| own[4]);
    let Some(top) = tops.reduce(f64::max) else { return };
    let is_wall = |&piece: &usize| !ground[piece] && middle(&boxes[piece])[1] > top;
    let walls: Vec<usize> = (0..boxes.len()).filter(is_wall).collect();
    for thing in making.small.iter_mut().filter(|thing| ground[thing.piece]) {
        let (own, high) = (thing.room, height(&thing.room));
        let thin = (own[3] - own[0]).min(own[5] - own[2]);
        if thin > SHEET * high || boxes[thing.piece][1] - own[1] < BURIED * high {
            continue;
        }
        // That beside most of its height, not the floor that lies on it.
        let beside = walls.iter().filter(|&&wall| gap(&boxes[wall], &own) <= AT_WALL * high);
        let along = |wall: &&usize| boxes[**wall][4].min(own[4]) - boxes[**wall][1].max(own[1]);
        if let Some(&wall) = first_most(beside, along) {
            thing.piece = wall;
            for &triangle in &thing.triangles {
                making.piece_of[triangle as usize] = wall as u32;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The corners of a closed box, and its triangles.
    fn add(numbers: &mut Vec<f32>, corners: &mut Vec<u32>, low: [f32; 3], high: [f32; 3]) {
        const SIDES: [[u32; 4]; 6] =
            [[0, 1, 3, 2], [4, 5, 7, 6], [0, 1, 5, 4], [2, 3, 7, 6], [0, 2, 6, 4], [1, 3, 7, 5]];
        let before = numbers.len() as u32 / 3;
        for corner in 0..8 {
            numbers.extend(
                [0, 1, 2].map(|axis| if corner >> axis & 1 == 0 { low[axis] } else { high[axis] }),
            );
        }
        for [a, b, c, d] in SIDES {
            corners.extend([a, b, c, a, c, d].map(|own| before + own));
        }
    }

    fn run(first: u32, part: u32) -> Run {
        let triangles = 12 * first..12 * first + 12;
        Run { triangles, part, placement: part, swaying: 0, copied: false, paving: false }
    }

    #[test]
    fn a_house_with_a_lamp_and_people_on_both_floors() {
        let (mut numbers, mut corners) = (Vec::new(), Vec::new());
        add(&mut numbers, &mut corners, [0.0, 0.0, 0.0], [20.0, 4.0, 10.0]);
        add(&mut numbers, &mut corners, [0.0, 4.5, 0.0], [10.0, 9.0, 10.0]);
        add(&mut numbers, &mut corners, [19.0, 4.1, 5.0], [19.2, 4.3, 5.2]);
        add(&mut numbers, &mut corners, [1.0, 9.0, 1.0], [1.3, 9.5, 1.3]);
        let runs = [run(0, 0), run(1, 0), run(2, 1), run(3, 2)];
        let at = |x: f64, y: f64| [x, y, 1.0, x + 0.3, y + 0.5, 1.3];
        let crowd = [Figures { part: 2, rooms: vec![at(1.0, 9.0), at(15.0, 4.0), at(3.0, 9.0)] }];
        let (numbers, corners) = (&numbers[..], &corners[..]);
        let model = Model { numbers, each: 3, corners, runs: &runs, crowd: &crowd, cutouts: &[] };
        let found = split(&model).unwrap();
        let on = |triangle: usize| found.piece_of[triangle] as usize;
        assert_ne!(on(0), on(12));
        assert_eq!(on(24), on(0)); // the lamp
        assert_eq!(on(36), on(12)); // most people
        let [(2, own)] = &found.copies[..] else { panic!("{:?}", found.copies) };
        assert_eq!(own[0], own[2]);
        let host = |number: usize| found.things[number - found.boxes.len()].piece;
        assert_eq!([host(own[0]), host(own[1])], [on(12), on(0)]);
        assert_eq!(found.people.len(), 2);
        assert_eq!(found.reaches()[on(0)][4], 4.5); // who stands on it
    }

    #[test]
    fn the_quay_is_one_piece_of_ground_and_cuts_nothing_else() {
        let (mut numbers, mut corners) = (Vec::new(), Vec::new());
        add(&mut numbers, &mut corners, [0.0, 0.0, 0.0], [20.0, 9.0, 10.0]);
        add(&mut numbers, &mut corners, [19.0, 9.1, 5.0], [19.2, 9.3, 5.2]);
        for x in 0..3 {
            let x = 20.0 + x as f32;
            add(&mut numbers, &mut corners, [x, -4.0, 0.0], [x + 1.0, 0.1, 1.0]);
        }
        add(&mut numbers, &mut corners, [22.4, 0.1, 0.4], [22.6, 0.5, 0.6]);
        let tile = |first| Run { placement: first, ..run(first, 2) };
        let runs = [run(0, 0), run(1, 1), tile(2), tile(3), tile(4), run(5, 5)];
        let (numbers, corners) = (&numbers[..], &corners[..]);
        let model = Model { numbers, each: 3, corners, runs: &runs, crowd: &[], cutouts: &[] };
        let on = |found: &Split, run: usize| found.piece_of[12 * run] as usize;
        let found = split_on(&model, Some(2), &[]).unwrap();
        let quay = on(&found, 2);
        assert_eq!([on(&found, 3), on(&found, 4), on(&found, 5)], [quay; 3]); // with the bollard
        assert!(found.ground[quay] && !found.ground[on(&found, 0)]);
        assert_eq!(found.ground.iter().filter(|own| **own).count(), 1);
        assert_eq!(found.boxes[quay], [20.0, -4.0, 0.0, 23.0, 0.0, 1.0]); // not to its edge
        let bare = split(&Model { runs: &runs[..2], ..model }).unwrap();
        assert_eq!(found.boxes[..quay], bare.boxes);
        assert_eq!(found.piece_of[..24], bare.piece_of[..24]);
        let alone = split_on(&Model { runs: &runs[2..5], ..model }, Some(2), &[]).unwrap();
        assert!(!alone.boxes.is_empty());
    }

    #[test]
    fn a_house_has_stories_and_somebody_as_tall_has_none() {
        let (mut numbers, mut corners) = (Vec::new(), Vec::new());
        // Walls through all of it, and a ledge round them under each upper floor.
        for x in [0.0, 6.0] {
            add(&mut numbers, &mut corners, [x, 0.0, 0.0], [x + 4.0, 9.0, 4.0]);
            for y in [3.0, 6.0] {
                let ends = [[x - 0.4, y - 0.2, -0.4], [x + 4.4, y, 4.4]];
                add(&mut numbers, &mut corners, ends[0], ends[1]);
            }
        }
        let runs = [run(0, 0), run(1, 0), run(2, 0), run(3, 1), run(4, 1), run(5, 1)];
        let (numbers, corners) = (&numbers[..], &corners[..]);
        let model = Model { numbers, each: 3, corners, runs: &runs, crowd: &[], cutouts: &[] };
        let cut = |bodies: &[u32]| -> Vec<bool> {
            let found = split_on(&model, None, bodies).unwrap();
            let is_cut = |own: &Vec<usize>| own.iter().any(|at| found.stories.contains_key(at));
            found.parts.iter().map(is_cut).collect()
        };
        assert_eq!(cut(&[]), [true, true]);
        assert_eq!(cut(&[1]), [true, false]);
    }

    #[test]
    fn what_does_not_fit_together_is_refused() {
        let runs = [run(0, 0)];
        let model = Model {
            numbers: &[],
            each: 3,
            corners: &[0; 36],
            runs: &runs,
            crowd: &[],
            cutouts: &[],
        };
        assert!(split(&model).is_none());
        assert!(split(&Model { corners: &[], ..model }).is_none());
        assert!(split(&Model { runs: &[], ..model }).is_none());
    }
}
