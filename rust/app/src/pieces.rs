//! The model in pieces: what the shows move (anno_crowd::cutting), and for the card the number of
//! the piece of each corner.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Range;
use std::sync::Arc;

use anno_crowd::cutting::split::{self, Run, Split};
use anno_crowd::cutting::things;
use anno_crowd::joined;
use anno_effects::groups;
use anno_effects::outlying::{Outlying, Thing};
use anno_effects::shape::{Block, Way};
use anno_effects::targets;
use anno_effects::through;
use anno_files::game::Which;
use anno_render::scene::Stream;

use crate::figure::MORE;
use crate::model::{EACH, Model, Placed};

/// The numbers of a corner in scene.vert: shift of the bones, share of the ground, piece from 1.
pub const OWN: [(u32, u8); 1] = [(9, 3)];

pub struct Pieces {
    pub portrait: bool,
    pub split: Split,
    pub blocks: Vec<Block>,
    /// With all the small things that go with each.
    reaches: Vec<Block>,
    whole: Block,
    together: Vec<Vec<usize>>,
    ground: BTreeSet<usize>,
    /// Those that are somebody or an animal: they do not break.
    pub bodies: BTreeSet<usize>,
    /// The same, but none when there is nothing else: then they are what a show is about.
    pub people: BTreeSet<usize>,
    /// The small things that are somebody, a row of the audience as one of them.
    pub crowd: BTreeSet<usize>,
    /// Those that are cloth, like a sail.
    pub soft: BTreeSet<usize>,
    /// Of each piece, and after them of each small thing, which object of a scene it belongs to;
    /// None: several have a share in it. Empty where there is only one object.
    pub owners: Vec<Option<usize>>,
    /// Of the same which of `entries` has the most of its triangles. None: it has none. Empty
    /// where there is only one object.
    pub placements: Vec<Option<usize>>,
    pub entries: Vec<Placed>,
    /// What a shot can meet: points on the walls of each.
    pub points: Vec<Vec<Way>>,
    /// The same of each piece without its small things, and after the pieces of each small thing.
    of_each: Vec<Vec<Way>>,
    /// Some of the triangles as they rest, at most `through::MOST`, and the piece of each: what
    /// the film camera looks at for its way between the pieces.
    pub hanging: Arc<(Vec<[Way; 3]>, Vec<u32>)>,
    /// Those of each corner.
    pub corners: Vec<f32>,
    /// The corners that are there once more because they are on two: from, new.
    pub again: Vec<(u32, u32)>,
    /// Of each block that is drawn the pieces it is of, and their shares.
    shares: Vec<Vec<(usize, f64)>>,
}

pub fn block(own: &[f64; 6]) -> Block {
    let [a, b, c, d, e, f] = *own;
    Block { low: [a, b, c], high: [d, e, f] }
}

fn with(one: Block, other: &Block) -> Block {
    Block {
        low: std::array::from_fn(|axis| one.low[axis].min(other.low[axis])),
        high: std::array::from_fn(|axis| one.high[axis].max(other.high[axis])),
    }
}

/// The corners of each cloth of the *model*, from the first one of all.
fn cloths(model: &Model) -> Vec<(u32, u32)> {
    let cloths = model.cloths.iter().flat_map(|own| &own.pieces);
    let mut ranges: Vec<(u32, u32)> =
        cloths.map(|own| (own.first, own.first + own.sheet.particle.len() as u32)).collect();
    ranges.sort_unstable();
    ranges
}

fn is_in(ranges: &[(u32, u32)], corner: u32) -> bool {
    let before = ranges.partition_point(|own| own.0 <= corner);
    before > 0 && corner < ranges[before - 1].1
}

/// The parts of the *model* that are cloth and nothing else.
fn of_cloth(model: &Model) -> Vec<u32> {
    let ranges = cloths(model);
    let mut found: BTreeMap<u32, bool> = BTreeMap::new();
    for run in model.runs.iter().filter(|own| !own.triangles.is_empty()) {
        let first = model.first_like[3 * run.triangles.start as usize];
        *found.entry(run.part).or_insert(true) &= is_in(&ranges, first);
    }
    found.into_iter().filter_map(|(part, is_cloth)| is_cloth.then_some(part)).collect()
}

/// `Pieces::owners`.
fn owners(model: &Model, split: &Split) -> Vec<Option<usize>> {
    let many = split.boxes.len() + split.things.len();
    if model.plays.stands.len() < 2 {
        return Vec::new();
    }
    let objects = model.runs.iter().map(|run| {
        let object = model.placed(run.placement).map(|own| own.object);
        (run.triangles.start as usize..run.triangles.end as usize, object)
    });
    owned(objects, &split.numbers, many, |number| like(split, number))
}

/// Whose triangles a piece or small thing has that has none of its own: the card cuts high walls
/// into storeys, and their triangles bear the number of the lowest.
fn like(split: &Split, number: usize) -> Option<usize> {
    let mut stories = split.stories.iter();
    let first = stories.find(|own| own.1.pieces.contains(&number)).map(|own| *own.0);
    first.or_else(|| split.things.get(number.checked_sub(split.boxes.len())?)?.like)
}

/// Which object each of so *many* numbers belongs to, when all of its triangles are of that one;
/// *numbers*: that of each triangle; *like*: the number that has the triangles of one without.
fn owned(
    runs: impl Iterator<Item = (Range<usize>, Option<usize>)>,
    numbers: &[u32],
    many: usize,
    like: impl Fn(usize) -> Option<usize>,
) -> Vec<Option<usize>> {
    let mut found: Vec<Option<Option<usize>>> = vec![None; many];
    for (triangles, object) in runs {
        for &number in numbers.get(triangles).into_iter().flatten() {
            let Some(own) = found.get_mut(number as usize) else { continue };
            *own = Some(own.map_or(object, |before| before.filter(|_| before == object)));
        }
    }
    let of = |number: usize| found[number].or_else(|| *found.get(like(number)?)?).flatten();
    (0..many).map(of).collect()
}

/// `Pieces::placements`.
fn placements(model: &Model, split: &Split) -> (Vec<Option<usize>>, Vec<Placed>) {
    if model.plays.stands.len() < 2 {
        return Default::default();
    }
    let runs = model.runs.iter().map(|own| (own.triangles.clone(), own.placement));
    let many = split.boxes.len() + split.things.len();
    let mut found = most(runs, &split.numbers, many);
    for number in 0..many {
        found[number] = found[number].or_else(|| *found.get(like(split, number)?)?);
    }
    let (mut entries, mut known) = (Vec::new(), HashMap::new());
    let places = found.into_iter().map(|own| {
        let placement = own?;
        if let Some(at) = known.get(&placement) {
            return Some(*at);
        }
        entries.push(model.placed(placement)?.clone());
        known.insert(placement, entries.len() - 1);
        Some(entries.len() - 1)
    });
    (places.collect(), entries)
}

/// Which of the *runs* (triangles and a name) has the most of each of so *many* numbers.
fn most(
    runs: impl Iterator<Item = (Range<u32>, u32)>,
    numbers: &[u32],
    many: usize,
) -> Vec<Option<u32>> {
    let mut counts: HashMap<(u32, u32), usize> = HashMap::new();
    for (triangles, name) in runs {
        let own = numbers.get(triangles.start as usize..triangles.end as usize);
        for alike in own.into_iter().flat_map(|own| own.chunk_by(|a, b| a == b)) {
            *counts.entry((alike[0], name)).or_default() += alike.len();
        }
    }
    let mut found: Vec<Option<(usize, u32)>> = vec![None; many];
    for ((number, name), count) in counts {
        let Some(own) = found.get_mut(number as usize) else { continue };
        // Of two with as many the first, whatever the order of the map is.
        let is_more = own.is_none_or(|(most, first)| count > most || count == most && name < first);
        if is_more {
            *own = Some((count, name));
        }
    }
    found.into_iter().map(|own| Some(own?.1)).collect()
}

/// The pieces of which the most is cloth; *of*: the piece of each triangle, there are so *many*.
fn soft(model: &Model, of: &[usize], many: usize) -> BTreeSet<usize> {
    let ranges = cloths(model);
    let mut counts = vec![[0_usize; 2]; if ranges.is_empty() { 0 } else { many }];
    for (corners, &piece) in model.first_like.as_chunks::<3>().0.iter().zip(of) {
        let Some(count) = counts.get_mut(piece) else { continue };
        count[usize::from(is_in(&ranges, corners[0]))] += 1;
    }
    (0..counts.len()).filter(|&piece| counts[piece][1] > counts[piece][0]).collect()
}

/// Whether the *run* is a prop that Anno 1800 puts under a building, a tile of the quay or the
/// fence of a field: no .cfg of the object places that, so its entry names the prop itself.
fn is_mounted_prop(model: &Model, run: &Run) -> bool {
    let entry = model.drawn.get(run.placement as usize).and_then(|&own| model.entries.get(own));
    model.which == Some(Which::Anno1800) && entry.is_some_and(|own| own.cfg.ends_with(".prp"))
}

/// So high above it a mesh is still flat: the shows' own measure, no number of the game.
const FLAT: f64 = 0.02;

/// Whether what reaches from *low* to *high* is ground: a tile of the quay is flat or goes deeper
/// than it is high, with its railing; a fence only stands on it (both are built on the height 0).
fn lies([low, high]: [f64; 2]) -> bool {
    high <= FLAT - low
}

/// The *runs* with all that *lies* as the tiles of one part, and the number of that; None:
/// nothing does.
fn on_quay(runs: &[Run], lies: impl Fn(&Run) -> bool) -> (Vec<Run>, Option<u32>) {
    let mut laid = None;
    let mut found = runs.to_vec();
    for run in found.iter_mut().filter(|run| lies(run)) {
        run.part = *laid.get_or_insert(run.part);
    }
    (found, laid)
}

/// Tiles: paving that reaches higher than that is no ground. The shows' own measure as well.
const STEP: f64 = 0.5;

/// Which of so *many* pieces are only paving, like the soil of a field. In a scene each tile of it
/// is small beside the whole, and the rule for one building would have the storm carry it away.
/// *numbers*: of each triangle its piece or small thing.
fn paved(runs: &[Run], numbers: &[u32], many: usize) -> Vec<bool> {
    let mut found = vec![None; many];
    for run in runs {
        let own = run.triangles.start as usize..run.triangles.end as usize;
        for &number in numbers.get(own).into_iter().flatten() {
            if let Some(is) = found.get_mut(number as usize) {
                *is = Some(is.unwrap_or(true) && run.paving);
            }
        }
    }
    found.into_iter().map(|own| own == Some(true)).collect()
}

/// Every triangle of the *model* as it rests: for a check that has to look at all of them.
pub fn at_rest(model: &Model) -> Vec<[Way; 3]> {
    let (rest, each) =
        if model.rest.is_empty() { (&model.numbers, EACH) } else { (&model.rest, 3) };
    let corner = |number: usize| -> Way {
        let at = model.first_like[number] as usize * each;
        [0, 1, 2].map(|axis| f64::from(rest[at + axis]))
    };
    let count = model.first_like.len() / 3;
    (0..count).map(|number| [0, 1, 2].map(|own| corner(3 * number + own))).collect()
}

/// Viewer disassembly. Keep material ranges of one portrait mesh together, with its
/// disconnected details available for picking. Join equal positions inside each record
/// before animation (including across UV seams), but measure bounds in the resting pose.
fn portrait_split(
    cut: &split::Model<'_>,
    records: &[Range<u32>],
    raw: &[f32],
    stride: usize,
) -> Option<Split> {
    let count = records.len();
    if count == 0 || !cut.corners.len().is_multiple_of(3) || !things::is_room(count - 1) {
        return None;
    }
    let bounds = |triangles: &[u32]| {
        let mut ends = [
            f64::INFINITY,
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ];
        for &index in triangles {
            let point = cut.numbers.get(index as usize * cut.each..)?.get(..3)?;
            for axis in 0..3 {
                let value = f64::from(point[axis]);
                ends[axis] = ends[axis].min(value);
                ends[3 + axis] = ends[3 + axis].max(value);
            }
        }
        Some(ends)
    };
    let [x, y, z] =
        [0, 1, 2].map(|axis| raw.chunks_exact(stride).map(|p| p[axis]).collect::<Vec<_>>());
    let mut boxes = Vec::with_capacity(count);
    let mut spots = Vec::with_capacity(count);
    let mut things = Vec::new();
    let mut piece_of = Vec::with_capacity(cut.corners.len() / 3);
    let mut numbers = Vec::with_capacity(cut.corners.len() / 3);
    for (piece, record) in records.iter().enumerate() {
        if record.start as usize != piece_of.len() || record.is_empty() {
            return None;
        }
        let corners = cut.corners.get(3 * record.start as usize..3 * record.end as usize)?;
        let room = bounds(corners)?;
        boxes.push(room);
        spots.push(split::Spot { room, piece, placement: None });
        piece_of.resize(record.end as usize, piece as u32);
        numbers.resize(record.end as usize, piece as u32);
        let mesh = joined::Mesh { x: &x, y: &y, z: &z, corners, first: record.start };
        let groups = joined::find(&[mesh], None)?;
        let ranges = std::iter::once(0)
            .chain(groups.ends.iter().copied())
            .zip(groups.ends.iter().copied())
            .map(|(start, end)| start as usize..end as usize);
        let main = ranges.clone().max_by_key(|own| own.len())?;
        for group in ranges.filter(|own| *own != main) {
            let number = count + things.len();
            if !things::is_room(number) {
                return None;
            }
            let triangles = groups.triangles[group].to_vec();
            let mut indices = Vec::with_capacity(triangles.len() * 3);
            for &triangle in &triangles {
                numbers[triangle as usize] = number as u32;
                let start = triangle as usize * 3;
                indices.extend_from_slice(&cut.corners[start..start + 3]);
            }
            let room = bounds(&indices)?;
            things.push(things::Thing { piece, triangles, room, base: room, like: None });
        }
    }
    if piece_of.len() * 3 != cut.corners.len() {
        return None;
    }
    Some(Split {
        piece_of,
        numbers,
        boxes,
        spots,
        things,
        parts: (0..count).map(|piece| vec![piece]).collect(),
        plants: vec![false; count],
        ground: vec![false; count],
        people: BTreeSet::new(),
        stories: BTreeMap::new(),
        copies: Vec::new(),
    })
}

impl Pieces {
    /// Those of the *model*, whose corners on two pieces it doubles; None: it has none.
    pub fn new(model: &mut Model) -> Option<Self> {
        let all = [Run {
            triangles: 0..model.first_like.len() as u32 / 3,
            part: 0,
            placement: 0,
            swaying: 0,
            copied: false,
            paving: false,
        }];
        let (rest, each) =
            if model.rest.is_empty() { (&model.numbers, EACH) } else { (&model.rest, 3) };
        let heights = |run: &Run| {
            let own = 3 * run.triangles.start as usize..3 * run.triangles.end as usize;
            let high = |&corner: &u32| f64::from(rest[corner as usize * each + 1]);
            let ends = |[low, top]: [f64; 2], own| [low.min(own), top.max(own)];
            model.first_like[own].iter().map(high).fold([f64::INFINITY, -f64::INFINITY], ends)
        };
        let crowd = model.living.as_ref().map(|own| own.crowd(model)).unwrap_or_default();
        let bodies = model.living.as_ref().map(|own| own.parts(model)).unwrap_or_default();
        let wholes = [bodies, of_cloth(model)].concat();
        let runs = if model.runs.is_empty() { &all[..] } else { &model.runs };
        let (runs, laid) = on_quay(runs, |run| {
            // The plants of the ground stay with it.
            model.grown.contains(&run.placement)
                || is_mounted_prop(model, run) && lies(heights(run))
        });
        let cut = split::Model {
            numbers: rest,
            each,
            corners: &model.first_like,
            runs: &runs,
            crowd: &crowd,
            cutouts: &model.holes,
        };
        let portrait = model.plays.portrait;
        let mut split = if portrait {
            let complete = model.blocks.iter().all(|block| {
                block.corners.is_empty()
                    || block.corners.start.is_multiple_of(3) && block.corners.end.is_multiple_of(3)
            });
            (complete && model.records.len() > 1)
                .then(|| portrait_split(&cut, &model.records, &model.numbers, model.each))
                .flatten()
                .or_else(|| {
                    // With one authored mesh, separate existing connected sections instead.
                    // Use the same path if the record metadata is absent or incomplete.
                    if !complete || model.records.len() != 1 {
                        crate::window::say(concat!(
                            "NOT FOUND: complete portrait mesh records for Explode. ",
                            "Using the original parts without floor cuts."
                        ));
                    }
                    let uncut = runs.iter().map(|run| run.part).collect::<Vec<_>>();
                    split::split_on(&cut, laid, &uncut)
                })?
        } else {
            split::split_on(&cut, laid, &wholes)?
        };
        if model.plays.stands.len() > 1 {
            let paved = paved(&model.runs, &split.numbers, split.boxes.len());
            let low = split.boxes.iter().map(|own| own[4] <= STEP);
            let is = paved.iter().zip(low).map(|(paved, low)| *paved && low);
            split.ground.iter_mut().zip(is).for_each(|(own, is)| *own |= is);
        }
        if let Some(living) = &mut model.living {
            living.on_ground(&mut split);
        }
        let blocks: Vec<Block> = split.boxes.iter().map(block).collect();
        let whole = blocks.iter().copied().reduce(|one, other| with(one, &other))?;
        let mut reaches = blocks.clone();
        for thing in &split.things {
            reaches[thing.piece] = with(reaches[thing.piece], &block(&thing.room));
        }
        let ground = (0..blocks.len()).filter(|&piece| split.ground[piece]).collect();
        let of: Vec<usize> = split.piece_of.iter().map(|&piece| piece as usize).collect();
        // Who is there is left to chance: the walls must not have other points for that.
        let is_somebody = |run: &&Run| crowd.iter().any(|own| own.part == run.part);
        let mut walls = of.clone();
        let mut somebody = BTreeSet::new();
        for run in model.runs.iter().filter(is_somebody) {
            let own = run.triangles.start as usize..run.triangles.end as usize;
            let numbers = split.numbers.get(own.clone()).into_iter().flatten();
            somebody.extend(numbers.map(|&number| number as usize));
            walls.get_mut(own).into_iter().flatten().for_each(|piece| *piece = usize::MAX);
        }
        somebody.retain(|&number| number >= blocks.len());
        let triangle = |number: usize| -> [Way; 3] {
            [0, 1, 2].map(|corner| {
                let at = model.first_like[3 * number + corner] as usize * each;
                [0, 1, 2].map(|axis| f64::from(rest[at + axis]))
            })
        };
        let points = targets::on_walls(blocks.len(), &walls, triangle);
        // Somebody of the crowd is on no wall here either.
        let numbers = walls.iter().zip(&split.numbers);
        let numbers: Vec<usize> = numbers
            .map(|(&piece, &own)| if piece == usize::MAX { piece } else { own as usize })
            .collect();
        let many = blocks.len() + split.things.len();
        let of_each = targets::on_each(many, &numbers, triangle);
        let some = (0..split.piece_of.len()).step_by(through::each(split.piece_of.len()));
        let hanging = some.map(|number| (triangle(number), split.piece_of[number])).unzip();
        let bodies =
            model.living.as_mut().map(|own| own.cut(&split.piece_of, &split.numbers, blocks.len()));
        if let Some(living) = &mut model.living {
            let numbers = living.numbers(&model.runs, (&split.numbers, &split.copies));
            let thing = |number: usize| split.things.get(number.checked_sub(blocks.len())?);
            living.copied(&numbers, |number| thing(number).map_or(number, |own| own.piece));
        }
        let bodies = bodies.unwrap_or_default();
        let people = if bodies.len() == blocks.len() { BTreeSet::new() } else { bodies.clone() };
        let soft = soft(model, &of, blocks.len());
        let owners = owners(model, &split);
        let (placements, entries) = placements(model, &split);
        let (corners, again) = corners(model, &split.numbers);
        let shares = model.blocks.iter().map(|own| {
            let mut count: HashMap<usize, f64> = HashMap::new();
            // One without a corner goes with the piece that it begins in.
            let first = own.corners.start as usize / 3;
            let own = first..(own.corners.end as usize / 3).max(first + 1);
            let each = 1.0 / own.len().max(1) as f64;
            for &piece in split.piece_of.get(own).into_iter().flatten() {
                *count.entry(piece as usize).or_default() += each;
            }
            count.into_iter().collect()
        });
        Some(Self {
            portrait,
            shares: shares.collect(),
            bodies,
            people,
            crowd: somebody,
            soft,
            owners,
            placements,
            entries,
            points,
            of_each,
            hanging: Arc::new(hanging),
            together: (0..blocks.len()).map(|piece| vec![piece]).collect(),
            blocks,
            reaches,
            whole,
            ground,
            corners,
            again,
            split,
        })
    }

    /// How large all of it is, and of how many triangles, in words: part_facts.py.
    pub fn measures(&self) -> [String; 2] {
        let [wide, high, deep] = [0, 1, 2].map(|axis| self.whole.high[axis] - self.whole.low[axis]);
        let high = format!("{high:.1}");
        let high = if high == "0.0" { "flat".into() } else { format!("{high} high") };
        let number = self.split.piece_of.len().to_string();
        let mut triangles = String::new();
        for (at, own) in number.chars().enumerate() {
            if at > 0 && (number.len() - at).is_multiple_of(3) {
                triangles.push(',');
            }
            triangles.push(own);
        }
        if self.blocks.len() > 1 {
            triangles += &format!(" in {} pieces", self.blocks.len());
        }
        [format!("{wide:.1} × {deep:.1}, {high}"), triangles]
    }

    pub fn ground(&self) -> &BTreeSet<usize> {
        &self.ground
    }

    /// The box around all of it.
    pub fn whole(&self) -> Block {
        self.whole
    }

    /// The boxes of the pieces that make a heap when all falls: not the ground, and what is lower
    /// than the *share* of the highest.
    pub fn high(&self, share: f64) -> Vec<Block> {
        let all = || self.blocks.iter().enumerate().filter(|own| !self.ground.contains(&own.0));
        let highest = all().map(|own| own.1.high[1]).fold(0.0, f64::max);
        all().map(|own| *own.1).filter(|own| own.high[1] >= share * highest).collect()
    }

    /// The box around all of it, with the small things.
    pub fn reach(&self) -> Block {
        self.reaches.iter().fold(self.whole, with)
    }

    pub fn stream(&self) -> Stream<'_> {
        Stream { numbers: &self.corners, attributes: &OWN }
    }

    /// For the plan of a show; *toward*: the unit way (x, z) to the camera.
    pub fn model(&self, toward: [f64; 2]) -> groups::Model<'_> {
        groups::Model {
            blocks: &self.blocks,
            reaches: &self.reaches,
            whole: self.whole,
            together: &self.together,
            ground: &self.ground,
            people: &self.people,
            size: None,
            toward,
            points: &self.points,
        }
    }

    /// Points on the walls of the *piece* itself, without its small things.
    fn bare_points(&self, piece: usize) -> &[Way] {
        self.of_each.get(piece).map_or(&[], Vec::as_slice)
    }

    /// The points of each piece when the small things of *gone* have left it.
    pub fn points_without(&self, gone: &[Outlying]) -> Vec<Vec<Way>> {
        let mut found = self.points.clone();
        for piece in gone.iter().map(|own| own.host).collect::<BTreeSet<_>>() {
            let left = |thing: &Thing| {
                thing.host == piece && !gone.iter().any(|own| own.things.contains(&thing.number))
            };
            let things = self.things().filter(left);
            let things = things.filter_map(|own| self.of_each.get(own.number)).flatten();
            let own = self.bare_points(piece).iter().chain(things).copied().collect();
            if let Some(points) = found.get_mut(piece) {
                *points = own;
            }
        }
        found
    }

    /// The small things, people too, with the piece that each goes with.
    pub fn things(&self) -> impl Iterator<Item = Thing> + '_ {
        let all = (self.blocks.len()..).zip(&self.split.things);
        all.map(|(number, own)| Thing {
            number,
            host: own.piece,
            block: block(&own.room),
            base: block(&own.base),
        })
    }

    /// How far the middle of each block that is drawn is from its place, when its pieces went
    /// those *ways*.
    pub fn moved(&self, ways: impl Fn(usize) -> Way) -> Vec<Way> {
        let of_block = |shares: &Vec<(usize, f64)>| {
            shares.iter().fold([0.0; 3], |sum, &(piece, share)| {
                let way = ways(piece);
                std::array::from_fn(|axis| sum[axis] + share * way[axis])
            })
        };
        self.shares.iter().map(of_block).collect()
    }
}

/// The numbers of each corner; *numbers*: that of each triangle. A corner of two of them is there
/// twice from now on: from, new.
fn corners(model: &mut Model, numbers: &[u32]) -> (Vec<f32>, Vec<(u32, u32)>) {
    let mut own: Vec<Option<u32>> = vec![None; model.numbers.len() / model.each];
    let mut again: HashMap<(u32, u32), u32> = HashMap::new();
    for (triangle, &number) in model.first_like.as_chunks_mut::<3>().0.iter_mut().zip(numbers) {
        for corner in triangle {
            match own[*corner as usize] {
                None => own[*corner as usize] = Some(number),
                Some(other) if other == number => {}
                Some(_) => {
                    let from = *corner as usize * model.each;
                    *corner = *again.entry((*corner, number)).or_insert_with(|| {
                        model.numbers.extend_from_within(from..from + model.each);
                        if !model.more.is_empty() {
                            let from = from / model.each * MORE;
                            model.more.extend_from_within(from..from + MORE);
                        }
                        own.push(Some(number));
                        own.len() as u32 - 1
                    });
                }
            }
        }
    }
    let number = |own: Option<u32>| own.map_or(0.0, |own| own as f32 + 1.0);
    let mut again: Vec<_> = again.into_iter().map(|((from, _), new)| (from, new)).collect();
    again.sort_unstable();
    (own.into_iter().flat_map(|own| [0.0, 0.0, number(own)]).collect(), again)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portrait_records_keep_seams_and_separate_coincident_meshes() {
        let mut raw = Vec::new();
        for x in [0., 1., 2., 2., 3., 4., 6., 7., 8.] {
            raw.push(x);
            raw.resize(raw.len() + EACH - 1, 0.);
        }
        let cut = split::Model {
            numbers: &raw,
            each: EACH,
            corners: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 0, 1, 2],
            runs: &[],
            crowd: &[],
            cutouts: &[],
        };
        let split = portrait_split(&cut, &[0..3, 3..4], &raw, EACH).unwrap();
        assert_eq!(split.piece_of, [0, 0, 0, 1]);
        assert_eq!(split.numbers, [0, 0, 2, 1]);
        assert_eq!(split.things[0].piece, 0);
        assert!(split.stories.is_empty());
        for bad in [&[0..2, 3..4], &[0..3, 2..4], &[0..2, 2..3], &[0..3, 3..5]] {
            assert!(portrait_split(&cut, bad, &raw, EACH).is_none());
        }
    }

    #[test]
    #[ignore = "needs both installed games: ANNO_GAMES"]
    fn portrait_records_open_and_move_in_both_games() {
        use anno_crowd::opening::{plan::Plan, spread::Direction};
        use anno_effects::{manner::Manner, stone};
        let games = std::env::var("ANNO_GAMES").unwrap();
        let mut checked = [false; 2];
        for folder in games.split(';') {
            let shelf = crate::shelf::Shelf::read(folder.as_ref()).unwrap();
            let (file, stone) = match shelf.game.which {
                Which::Anno1800 => {
                    checked[0] = true;
                    ("data/graphics/portraits/narrative/advisor_01/advisor_01.cfg", stone::OF_1800)
                }
                Which::Anno117 => {
                    checked[1] = true;
                    let file = concat!(
                        "data/base/graphics/portrait/narrative/advisor_ben_baalion/",
                        "advisor_ben_baalion_sick_01.cfg"
                    );
                    (file, stone::OF_117)
                }
            };
            let mut model = shelf.model(file, Default::default()).unwrap();
            println!(
                "PORTRAIT {file} template {:?}, {} records, {} triangles",
                shelf.catalogue.template_of(file),
                model.records.len(),
                model.first_like.len() / 3
            );
            let original = model.first_like.clone();
            let pieces = Pieces::new(&mut model).unwrap();
            let split = &pieces.split;
            println!(
                "{} pieces + {} details; stories {}",
                pieces.blocks.len(),
                split.things.len(),
                split.stories.len()
            );
            assert!(pieces.portrait);
            assert_eq!(original, model.first_like);
            assert!(pieces.blocks.len() > 1);
            assert!(split.stories.is_empty());
            if shelf.game.which == Which::Anno117 {
                assert_eq!(pieces.blocks.len(), model.records.len());
                assert_eq!((pieces.blocks.len(), split.things.len()), (8, 6));
            }
            let plan = Plan::new(split, Direction::Outward, [1., 0., 0.]);
            assert!(plan.parts_move || plan.pieces_move);
            let mut motion = anno_crowd::motion::Motion::closed(split);
            let mut alone = anno_crowd::motion::alone::Alone::default();
            assert!(motion.is_home());
            motion.goes_along(split, &plan);
            motion.open_to(1., None, true);
            assert!(!motion.is_home());
            let first = alone.next(&motion, split, &plan, Some(0)).unwrap();
            alone.opens(&mut motion, split, &plan, Some(first));
            assert_eq!(alone.now, Some(first));
            alone.opens(&mut motion, split, &plan, None);
            if !split.things.is_empty() {
                let detail = pieces.blocks.len();
                let pick = alone.next(&motion, split, &plan, Some(detail)).unwrap();
                assert_eq!(pick.thing, Some(detail));
            }
            motion.open_to(0., None, true);
            assert_eq!(motion.amount(), 0.);
            let crate::thrown::Thrown { throws, floor_by_floor } = model.thrown;
            let manner = match shelf.game.which {
                Which::Anno1800 => Manner::of_1800(throws, floor_by_floor),
                Which::Anno117 => Manner::of_117(throws),
            };
            let mut show = crate::show::Show::new(
                "Blown up",
                &pieces,
                [0.6, 0.8],
                &manner,
                &stone,
                Default::default(),
            )
            .unwrap();
            assert!(show.ruins.breaks.pieces.is_empty());
            let mut poses = Vec::new();
            let mut moved = 0;
            for tick in 0..300 {
                show.at(f64::from(tick) / 30., &[], &mut poses);
                assert!(show.ruins.beside.is_empty());
                moved = moved.max(poses.iter().filter(|own| own.way != [0.; 3]).count());
            }
            println!("Blown up moved {moved}");
            assert_eq!(moved, pieces.blocks.len());
        }
        assert_eq!(checked, [true, true]);
    }

    /// What is cloth is known as that, and no show cuts it into the stories of a house.
    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn cloth_is_known() {
        let games = std::env::var("ANNO_GAMES").unwrap();
        let shelf = crate::shelf::Shelf::read(games.split(';').next().unwrap().as_ref()).unwrap();
        for file in [
            "data/graphics/props/flags/flag_police.cfg",
            "data/dlc06/graphics/quest/quest_storyislands/storyisland_02/market_canopies_01.cfg",
            "data/graphics/campaign/vehicle/prologue_tourism_ship/prologue_tourism_ship.cfg",
        ] {
            let mut model = shelf.model(file, Default::default()).unwrap();
            let pieces = Pieces::new(&mut model).unwrap();
            println!("CLOTH {file}: soft {:?}, {:?}", pieces.soft, pieces.split.stories);
            assert!(!pieces.soft.is_empty(), "{file}");
            let cut = pieces.split.stories.keys().filter(|own| pieces.soft.contains(own));
            assert_eq!(cut.count(), 0, "{file}");
        }
    }

    #[test]
    fn the_quay_lies_and_a_fence_stands() {
        assert!(lies([0.0, 0.0]) && lies([-3.5, 0.35]) && lies([0.0, 0.01]));
        assert!(!lies([0.0, 0.25]) && !lies([-0.05, 0.25]));
    }

    #[test]
    fn only_what_is_all_paving_is_ground_of_a_scene() {
        let run = |triangles: std::ops::Range<u32>, paving| Run {
            triangles,
            part: 0,
            placement: 0,
            swaying: 0,
            copied: false,
            paving,
        };
        let runs = [run(0..2, true), run(2..4, false), run(4..6, true)];
        // Piece 1 has of both, piece 2 no triangle of its own; 3 is a small thing.
        assert_eq!(paved(&runs, &[0, 0, 1, 3, 1, 0], 3), [true, false, false]);
    }

    #[test]
    fn all_tiles_are_one_part_and_nothing_else_is() {
        let run = |part: u32| Run {
            triangles: part..part + 1,
            part,
            placement: part,
            swaying: 0,
            copied: false,
            paving: false,
        };
        let runs = [0, 1, 2, 3].map(run);
        let (found, laid) = on_quay(&runs, |own| own.part % 2 == 1);
        assert_eq!(laid, Some(1));
        assert_eq!(found.iter().map(|own| own.part).collect::<Vec<_>>(), [0, 1, 2, 1]);
        assert_eq!(found[3].placement, 3); // it still knows its own entry
        assert_eq!(on_quay(&runs, |_| false).1, None);
    }

    #[test]
    fn a_piece_belongs_to_the_object_that_all_of_it_is_of() {
        let runs = [(0..2, Some(0)), (2..5, Some(1)), (5..6, None)];
        // 0 is of the first, 1 of both, 2 of the second; 3 is another storey of 2, 4 of nobody.
        let like = |number| (number == 3).then_some(2);
        let found = owned(runs.into_iter(), &[0, 1, 1, 2, 2, 4], 6, like);
        assert_eq!(found, [Some(0), None, Some(1), Some(1), None, None]);
    }
}
