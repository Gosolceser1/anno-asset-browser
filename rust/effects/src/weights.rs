//! What the pieces of a building weigh, what each of them stands on, and in which storey it is:
//! app/piece_weights.py. A piece is taken for a hollow box of stone; all of it is the viewer's.
use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap, HashMap};

use crate::dust::around;
use crate::shape::Block;

const NEAR: f64 = 0.01; // of the building's diagonal: what is nearer than this touches
const UNDER: f64 = 0.15; // of the narrower one's width: so much lies over the other at least
const FIELDS: f64 = 32.0; // the ground is looked through in so many squares each way
const LARGE: f64 = 0.12; // of the outside of the largest piece: smaller ones make no storey,
const CROSSES: f64 = 0.06; // of the building's height: so far one may reach into the next one,
const THICK: f64 = 0.12; // and so high it is at least
const CARRIES: f64 = 0.1; // of the outside of something: what is smaller does not carry that

/// The outside of a block.
pub fn surface(block: &Block) -> f64 {
    let [wide, high, deep]: [f64; 3] =
        std::array::from_fn(|axis| block.high[axis] - block.low[axis]);
    2.0 * (wide * high + high * deep + deep * wide)
}

/// 0 to 1: how heavy it is beside the building in *whole*. The pieces are hollow, so their walls
/// count and not the room in them.
pub fn weight(block: &Block, whole: &Block) -> f64 {
    (surface(block) / surface(whole).max(1e-12)).sqrt().min(1.0)
}

/// For each of the *blocks* the numbers of those that carry it: all that is under it and, where
/// nothing there reaches up to its foot, the heavier ones that it hangs on. None begins higher
/// up than what it carries, so there are no circles.
pub fn carriers(blocks: &[Block]) -> Vec<Vec<usize>> {
    let Some(whole) = around(blocks) else { return Vec::new() };
    let near = NEAR * whole.diagonal();
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    order.sort_by(|&a, &b| {
        let (one, other) = (&blocks[a], &blocks[b]);
        in_turn(&[one.low[1], -surface(one)], &[other.low[1], -surface(other)])
    });
    let mut found = vec![Vec::new(); blocks.len()];
    let mut beside = Beside::new(&whole, near);
    for (place, &number) in order.iter().enumerate() {
        let block = &blocks[number];
        let before: Vec<usize> =
            beside.then(place, block).into_iter().map(|own| order[own]).collect();
        let is_under = |other: &usize| {
            let below = &blocks[*other];
            below.middle()[1] < block.middle()[1] && overlaps(block, below)
        };
        let mut under: Vec<usize> = before.iter().copied().filter(is_under).collect();
        let stands = block.low[1] < whole.low[1] + near
            || under.iter().any(|&other| blocks[other].high[1] > block.low[1] - near);
        if !stands {
            let outside = surface(block);
            let hangs = |other: &usize| {
                let beside = &blocks[*other];
                surface(beside) > outside && touches(block, beside, near)
            };
            let more: Vec<usize> =
                before.into_iter().filter(|own| !under.contains(own) && hangs(own)).collect();
            under.extend(more);
        }
        found[number] = under;
    }
    found
}

/// Of what each of the *blocks* is *held* by only what it cannot do without. What stands on the
/// *ground* itself reaches with its box over the bushes under the eaves, but they do not carry it.
pub fn needed(held: &[Vec<usize>], blocks: &[Block], ground: f64) -> Vec<Vec<usize>> {
    let near = around(blocks).map_or(0.0, |whole| NEAR * whole.diagonal());
    let all = held.iter().zip(blocks).map(|(own, block)| {
        let stands = block.low[1] < ground + near;
        let least = if stands { CARRIES * surface(block) } else { 0.0 };
        own.iter().copied().filter(|&other| surface(&blocks[other]) >= least).collect()
    });
    all.collect()
}

/// Which blocks are over the same squares of the ground: what is not is nowhere near each
/// other, and a model can have thousands of pieces.
struct Beside {
    near: f64,
    low: [f64; 2],
    step: f64,
    there: HashMap<[i64; 2], Vec<usize>>,
}

impl Beside {
    fn new(whole: &Block, near: f64) -> Self {
        let long = |axis: usize| whole.high[axis] - whole.low[axis] + 2.0 * near;
        let step = long(0).max(long(2)) / FIELDS;
        Self {
            near,
            low: [whole.low[0] - near, whole.low[2] - near],
            step: if step == 0.0 { 1.0 } else { step },
            there: HashMap::new(),
        }
    }

    /// The places, in turn, of those asked for before that are beside *block*, whose own *place*
    /// is known from now on.
    fn then(&mut self, place: usize, block: &Block) -> BTreeSet<usize> {
        let square = |at: f64, side: usize| ((at - self.low[side]) / self.step) as i64;
        let near = self.near;
        let along = |axis: usize, side: usize| {
            square(block.low[axis] - near, side)..=square(block.high[axis] + near, side)
        };
        let (columns, rows) = (along(0, 0), along(2, 1));
        let mut found = BTreeSet::new();
        for column in columns {
            for row in rows.clone() {
                let there = self.there.entry([column, row]).or_default();
                found.extend(there.iter().copied());
                there.push(place);
            }
        }
        found
    }
}

/// Whether one of them is over the other, seen from above.
fn overlaps(block: &Block, other: &Block) -> bool {
    [0, 2].into_iter().all(|axis| {
        let own = block.high[axis] - block.low[axis];
        let least = own.min(other.high[axis] - other.low[axis]);
        let both = block.high[axis].min(other.high[axis]) - block.low[axis].max(other.low[axis]);
        both >= UNDER * least && both >= 0.0
    })
}

fn touches(block: &Block, other: &Block, near: f64) -> bool {
    (0..3).all(|axis| {
        block.low[axis] < other.high[axis] + near && other.low[axis] < block.high[axis] + near
    })
}

/// The other way round: for each number those that it carries.
pub fn turned_over(held: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut found = vec![Vec::new(); held.len()];
    for (number, own) in held.iter().enumerate() {
        for &other in own {
            found[other].push(number);
        }
    }
    found
}

/// What something is sorted by: the first number, and of equal ones the second.
pub type Key = [f64; 2];

/// Which of two keys is the smaller one; 0 and -0 are the same.
pub fn in_turn(one: &Key, other: &Key) -> std::cmp::Ordering {
    let by = |at: usize| (one[at] + 0.0).total_cmp(&(other[at] + 0.0));
    by(0).then(by(1))
}

/// A number with its key: the smallest first.
struct Ready(Key, usize);

impl PartialEq for Ready {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Ready {}

impl PartialOrd for Ready {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Ready {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        in_turn(&self.0, &other.0).then(self.1.cmp(&other.1))
    }
}

/// The numbers, the smallest of the *keys* first, but each after all that it is *held* by.
pub fn in_order(held: &[Vec<usize>], keys: &[Key]) -> Vec<usize> {
    let carried = turned_over(held);
    let mut waits: Vec<usize> = held.iter().map(Vec::len).collect();
    let free = (0..held.len()).filter(|&number| waits[number] == 0);
    let mut ready: BinaryHeap<Reverse<Ready>> =
        free.map(|number| Reverse(Ready(keys[number], number))).collect();
    let mut order = Vec::with_capacity(held.len());
    while let Some(Reverse(Ready(_, number))) = ready.pop() {
        order.push(number);
        for &above in &carried[number] {
            waits[above] -= 1;
            if waits[above] == 0 {
                ready.push(Reverse(Ready(keys[above], above)));
            }
        }
    }
    order
}

/// The numbers in groups of what stands on each other, the largest group first.
pub fn stacks(held: &[Vec<usize>]) -> Vec<Vec<usize>> {
    fn first(group: &mut [usize], mut number: usize) -> usize {
        while group[number] != number {
            group[number] = group[group[number]];
            number = group[number];
        }
        number
    }
    let mut group: Vec<usize> = (0..held.len()).collect();
    for (number, own) in held.iter().enumerate() {
        for &other in own {
            let (from, to) = (first(&mut group, other), first(&mut group, number));
            group[from] = to;
        }
    }
    let (mut found, mut places) = (Vec::<Vec<usize>>::new(), HashMap::new());
    for number in 0..held.len() {
        let place = *places.entry(first(&mut group, number)).or_insert(found.len());
        if place == found.len() {
            found.push(Vec::new());
        }
        found[place].push(number);
    }
    found.sort_by_key(|own| Reverse(own.len()));
    found
}

/// How high the foot of each storey over the *ground* is, and the numbers of those of the
/// *blocks* that are in it, the lowest first, cut where nothing large goes through: the floors
/// of a house, its roof, the top of its tower.
pub fn storeys(blocks: &[Block], ground: f64) -> Vec<(f64, Vec<usize>)> {
    let Some(whole) = around(blocks) else { return Vec::new() };
    let largest = blocks.iter().map(surface).fold(0.0, f64::max);
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    order.sort_by(|&a, &b| in_turn(&[blocks[a].low[1], 0.0], &[blocks[b].low[1], 0.0]));
    let mut begins = vec![ground]; // what reaches into it is no storey of its own
    let (high, mut reached) = (whole.high[1] - ground, ground);
    for &number in &order {
        let block = &blocks[number];
        if surface(block) < LARGE * largest {
            continue;
        }
        let last = begins[begins.len() - 1];
        if block.low[1] > (reached - CROSSES * high).max(last + THICK * high) {
            begins.push(block.low[1]);
        }
        reached = reached.max(block.high[1]);
    }
    let mut found: Vec<(f64, Vec<usize>)> = begins.iter().map(|&foot| (foot, Vec::new())).collect();
    for number in order {
        let middle = blocks[number].middle()[1];
        let place = begins.partition_point(|&foot| foot <= middle).saturating_sub(1);
        found[place].1.push(number);
    }
    found.retain(|own| !own.1.is_empty());
    found
}

pub const FLOOR: f64 = 0.02; // of the model's size: so far may the floor be from somebody's feet

/// The nearest of *all* to those *feet*, for who stands up there on a ladder, a rope or a beam that
/// is no floor. None: nothing is nearer than they are tall, so that they fly.
pub fn beside<'a>(
    all: impl Iterator<Item = (usize, &'a Block)>,
    own: &Block,
    feet: [f64; 3],
) -> Option<usize> {
    let far = all.map(|(number, block)| (block.far(feet), number));
    let near = far.filter(|&(far, _)| far <= own.high[1] - own.low[1]);
    near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|own| own.1)
}

/// The piece that each of the *people*, who are pieces of their own, goes with while an effect
/// plays: the floor under their feet, or what they are in. app/riders.py. *size*: of the model.
/// Who has the *ground* under their feet goes only with what stays, the *uncut*: when the walls
/// around them come down, or the planks they are on, they are hit like everybody outside.
pub fn riders(
    blocks: &[Block],
    people: &BTreeSet<usize>,
    size: f64,
    ground: f64,
    uncut: &BTreeSet<usize>,
) -> HashMap<usize, usize> {
    let near = FLOOR * size;
    let rides = |person: usize| {
        let ([x, _, z], feet) = (blocks.get(person)?.middle(), blocks[person].low[1]);
        let is_up = feet > ground + near;
        let around = || {
            blocks.iter().enumerate().filter(move |(number, own)| {
                !people.contains(number)
                    && (is_up || uncut.contains(number))
                    && (own.low[0]..=own.high[0]).contains(&x)
                    && (own.low[2]..=own.high[2]).contains(&z)
                    && own.low[1] <= feet + near
            })
        };
        // Of equal ones the first: max_by would take the last.
        let floors = around().filter(|own| (own.1.high[1] - feet).abs() <= near);
        let inside = around().filter(|own| own.1.high[1] > feet + near);
        floors
            .min_by(|a, b| b.1.high[1].total_cmp(&a.1.high[1]))
            .or_else(|| inside.min_by(|a, b| a.1.diagonal().total_cmp(&b.1.diagonal())))
            .map(|(number, _)| number)
            .or_else(|| {
                let all = blocks.iter().enumerate().filter(|own| !people.contains(&own.0));
                beside(all.filter(|_| is_up), &blocks[person], [x, feet, z])
            })
            .map(|number| (person, number))
    };
    people.iter().filter_map(|&person| rides(person)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(low: [f64; 3], high: [f64; 3]) -> Block {
        Block { low, high }
    }

    /// Two floors and a roof, a balcony on the upper floor, and somebody who stands on it.
    fn house() -> Vec<Block> {
        vec![
            block([0.0, 0.0, 0.0], [10.0, 4.0, 10.0]),
            block([0.0, 4.0, 0.0], [10.0, 8.0, 10.0]),
            block([0.0, 8.0, 0.0], [10.0, 12.0, 10.0]),
            block([10.0, 5.0, 4.0], [12.0, 5.5, 6.0]),
            block([10.8, 5.5, 4.8], [11.2, 7.2, 5.2]),
        ]
    }

    #[test]
    fn floors_carry_each_other_and_a_balcony_hangs_on_its_wall() {
        let held = carriers(&house()[..4]);
        assert_eq!(held, [vec![], vec![0], vec![0, 1], vec![1]]);
        let order = in_order(&held, &[0.0, 3.0, 1.0, 2.0].map(|key| [key, 0.0]));
        assert_eq!(order, [0, 1, 2, 3]);
        assert_eq!(stacks(&held), [[0, 1, 2, 3]]);
    }

    #[test]
    fn a_house_has_its_storeys_and_who_is_on_a_balcony_goes_with_it() {
        let house = house();
        let feet: Vec<f64> = storeys(&house[..3], 0.0).iter().map(|own| own.0).collect();
        assert_eq!(feet, [0.0, 4.0, 8.0]);
        let found = riders(&house, &BTreeSet::from([4]), 17.0, 0.0, &BTreeSet::new());
        assert_eq!(found, HashMap::from([(4, 3)]));
    }

    #[test]
    fn who_hangs_on_a_wall_goes_with_it_and_a_bird_does_not() {
        let mut house = house();
        house.push(block([10.1, 1.0, 1.0], [10.5, 2.8, 1.4])); // on a ladder at the lowest floor
        house.push(block([14.0, 6.0, 1.0], [14.4, 6.4, 1.4]));
        let found = riders(&house, &BTreeSet::from([5, 6]), 17.0, 0.0, &BTreeSet::new());
        assert_eq!(found, HashMap::from([(5, 0)]));
    }

    #[test]
    fn who_stands_on_the_ground_between_walls_does_not_go_with_them() {
        let mut house = house();
        house.push(block([4.8, 0.1, 4.8], [5.2, 1.8, 5.2]));
        house.push(block([2.8, 1.5, 2.8], [3.2, 3.2, 3.2]));
        house.push(block([4.0, 0.0, 4.0], [6.0, 0.1, 6.0])); // planks under the first
        let people = BTreeSet::from([5, 6]);
        let found = |uncut| riders(&house, &people, 17.0, 0.0, &uncut);
        // The other is on a floor that is no piece of its own.
        assert_eq!(found(BTreeSet::new()), HashMap::from([(6, 0)]));
        assert_eq!(found(BTreeSet::from([7])), HashMap::from([(5, 7), (6, 0)]));
    }
}
