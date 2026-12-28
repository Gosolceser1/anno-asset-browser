//! What hangs in the air at the end of a show, found by the program itself (`--views hunt`): all
//! triangles are put where the picture has them, into a grid; what does not hold together with
//! the ground there, and did in the whole model, is told. Not in it: people who walk, and cloth.
use std::collections::{HashMap, HashSet};

use anno_crowd::cutting::split::Split;
use anno_effects::chunks::turned;
use anno_effects::shape::{HOME, Way, minus, plus};

use crate::carried::{Moved, Stand};
use crate::model::Model;
use crate::pieces::Pieces;

const CELL: f64 = 0.004; // of the size of the model: the side of a cell of the grid
const FINEST: usize = 256; // points along a side of one triangle, at most
const LEAST: usize = 4; // cells: what is smaller is dust to the eye

type Cell = [i32; 3];

struct Triangle {
    corners: [Way; 3],
    /// The small thing or the piece that it is of, and that piece.
    number: usize,
    piece: usize,
    look: usize,
}

pub struct Hanging {
    triangles: Vec<Triangle>,
    looks: Vec<String>,
    middles: Vec<Way>,
    size: f64,
    /// Numbers that hang in the whole model already, like birds.
    always: HashSet<usize>,
}

pub struct Found {
    pub name: String,
    pub middle: Way,
    /// Half its longest side.
    pub half: f64,
    pub cells: usize,
}

impl Hanging {
    pub fn new(model: &Model, pieces: &Pieces) -> Self {
        let split = &pieces.split;
        let (from, each) =
            if model.rest.is_empty() { (&model.numbers, model.each) } else { (&model.rest, 3) };
        // Where people are, the card alone knows.
        let living = model.living.as_ref();
        let living = living.map(|own| own.numbers(&model.runs, (&split.numbers, &split.copies)));
        let mut living: HashSet<usize> = living.unwrap_or_default().into_iter().collect();
        living.extend(split.people.iter().chain(&pieces.people));
        let mut triangles = Vec::new();
        for block in &model.blocks {
            for own in block.corners.start as usize / 3..block.corners.end as usize / 3 {
                let corners = [0, 1, 2].map(|corner| {
                    let at = model.first_like[3 * own + corner] as usize * each;
                    [0, 1, 2].map(|axis| f64::from(from[at + axis]))
                });
                let number = split.numbers[own] as usize;
                let piece = split.piece_of[own] as usize;
                if living.contains(&number) {
                    continue;
                }
                triangles.push(Triangle { corners, number, piece, look: block.material });
            }
        }
        let looks = model.looks.iter().map(|own| {
            let name = own.diffuse.as_deref().unwrap_or("no picture");
            name.rsplit('/').next().unwrap_or_default().to_owned()
        });
        let whole = pieces.whole();
        let mut own = Self {
            triangles,
            looks: looks.collect(),
            middles: split.things.iter().map(|own| middle(&own.base)).collect(),
            size: whole.diagonal(),
            always: HashSet::new(),
        };
        let poses = vec![HOME; split.boxes.len()];
        let still = Moved { poses: &poses, thrown: &[], ruins: None, floor: None };
        // What most of it holds together with stands, also a ship in the water.
        let mut all = own.groups(split, &still, f64::NEG_INFINITY);
        all.sort_by_key(|own| std::cmp::Reverse(own.cells));
        own.always = all.into_iter().skip(1).flat_map(|own| own.numbers).collect();
        own
    }

    /// What hangs now, the largest first.
    pub fn found(&self, split: &Split, moved: &Moved, ground: f64) -> Vec<Found> {
        let mut found: Vec<Found> = self
            .groups(split, moved, ground)
            .into_iter()
            .filter(|own| own.cells >= LEAST && !own.numbers.is_subset(&self.always))
            .map(|own| own.told(self, split))
            .collect();
        found.sort_by_key(|own| std::cmp::Reverse(own.cells));
        found
    }

    fn groups(&self, split: &Split, moved: &Moved, ground: f64) -> Vec<Group> {
        let side = CELL * self.size;
        // Which triangles are in each cell.
        let mut grid: HashMap<Cell, Vec<u32>> = HashMap::new();
        let mut things = HashMap::new();
        for (at, own) in self.triangles.iter().enumerate() {
            // A small thing goes as a whole, with what its middle goes with.
            let thing = own.number.checked_sub(split.boxes.len());
            let whole = thing.map(|thing| {
                *things.entry(own.number).or_insert_with(|| {
                    let point = self.middles[thing];
                    let stand = Stand::on(point, own.piece, Some(own.number));
                    (point, stand.now(moved))
                })
            });
            let place = |point: Way| match whole {
                Some((middle, now)) => plus(now.place, turned(minus(point, middle), now.turn)),
                None => Stand::on(point, story(split, own.piece, point), None).now(moved).place,
            };
            let [a, b, c] = own.corners;
            let long = [minus(b, a), minus(c, a), minus(c, b)].map(length);
            let long = long.into_iter().fold(0.0, f64::max);
            let many = ((long / side).ceil() as usize).clamp(1, FINEST);
            for i in 0..=many {
                for j in 0..=many - i {
                    let [u, v] = [i, j].map(|own| own as f64 / many as f64);
                    let point = std::array::from_fn(|axis| {
                        a[axis] + u * (b[axis] - a[axis]) + v * (c[axis] - a[axis])
                    });
                    let cell = place(point).map(|own| (own / side).floor() as i32);
                    let within = grid.entry(cell).or_default();
                    if within.last() != Some(&(at as u32)) {
                        within.push(at as u32);
                    }
                }
            }
        }
        // From each cell to all around it; what comes to the ground stands.
        let low = (ground / side).floor() as i32;
        let low = low.saturating_add(1);
        let (mut seen, mut found) = (HashSet::new(), Vec::new());
        for &start in grid.keys() {
            if !seen.insert(start) {
                continue;
            }
            let (mut all, mut next, mut stands) = (Vec::new(), vec![start], false);
            while let Some(cell) = next.pop() {
                stands |= cell[1] <= low;
                all.push(cell);
                for number in 0..27 {
                    let to = [number % 3, number / 3 % 3, number / 9];
                    let to = std::array::from_fn(|axis| cell[axis] + to[axis] - 1);
                    if grid.contains_key(&to) && seen.insert(to) {
                        next.push(to);
                    }
                }
            }
            if !stands {
                found.push(Group::new(self, &all, &grid, side));
            }
        }
        found
    }
}

struct Group {
    numbers: HashSet<usize>,
    looks: HashSet<usize>,
    low: Way,
    high: Way,
    cells: usize,
}

impl Group {
    fn new(own: &Hanging, all: &[Cell], grid: &HashMap<Cell, Vec<u32>>, side: f64) -> Self {
        let within = || all.iter().flat_map(|cell| &grid[cell]);
        let triangle = |at: &u32| &own.triangles[*at as usize];
        let end = |axis: usize, pick: fn(i32, i32) -> i32| {
            all.iter().map(|cell| cell[axis]).reduce(pick).unwrap_or(0)
        };
        Self {
            numbers: within().map(|at| triangle(at).number).collect(),
            looks: within().map(|at| triangle(at).look).collect(),
            low: std::array::from_fn(|axis| f64::from(end(axis, i32::min)) * side),
            high: std::array::from_fn(|axis| f64::from(end(axis, i32::max) + 1) * side),
            cells: all.len(),
        }
    }

    fn told(self, own: &Hanging, split: &Split) -> Found {
        let named = |number: &usize| match number.checked_sub(split.boxes.len()) {
            Some(thing) => format!("thing {thing} on {}", split.things[thing].piece),
            None => format!("piece {number}"),
        };
        let mut names: Vec<_> = self.numbers.iter().map(named).collect();
        let mut looks: Vec<_> = self.looks.iter().map(|&at| own.looks[at].as_str()).collect();
        names.sort();
        looks.sort_unstable();
        names.truncate(6);
        looks.truncate(4);
        Found {
            name: format!("{}: {}", names.join(", "), looks.join(", ")),
            middle: std::array::from_fn(|axis| 0.5 * (self.low[axis] + self.high[axis])),
            half: 0.5 * minus(self.high, self.low).into_iter().fold(0.0, f64::max),
            cells: self.cells,
        }
    }
}

fn middle(room: &[f64; 6]) -> Way {
    std::array::from_fn(|axis| 0.5 * (room[axis] + room[axis + 3]))
}

fn length(way: Way) -> f64 {
    way.iter().map(|own| own * own).sum::<f64>().sqrt()
}

/// The story of a cut piece that has what is at that height.
fn story(split: &Split, piece: usize, point: Way) -> usize {
    let own = split.stories.get(&piece);
    let own = own.and_then(|own| own.pieces.get(own.cuts.partition_point(|&at| at <= point[1])));
    own.copied().unwrap_or(piece)
}
