//! What of a model moves for itself: people, animals, sails, and all that hangs on a joint. It is
//! put into the model as corners on bones, so that the shows move it like any other piece. What
//! stands still is on the first bone, which never moves.
use anno_files::daylight::Hour;
use anno_files::turning::View;
use std::collections::{BTreeSet, HashMap};
use std::ops::Range;
use std::sync::Arc;

use anno_crowd::cutting::people::Figures;
use anno_crowd::cutting::room::{Ends, middle};
use anno_crowd::cutting::split::Split;
use anno_crowd::cutting::split::{PART_SHARE, Run};
use anno_effects::pushed::{Stage, Stander};
use anno_effects::shape::{Block as Space, Pose, length};
use anno_render::matrix::{Matrix, Point, moved};
use anno_render::poses::{Blend, Orders};
use anno_render::scene::{Block, Simpler, Stream};

use crate::figure::hook::{Hook, Where};
use crate::figure::orders::OnCard;
use crate::figure::{EACH, Figure, MORE, UNMOVED, held, sized};
use crate::joined::row;
use crate::model::Model;
use crate::pieces::block;
use crate::places::{self, Place};
use crate::simpler::Finest;
use crate::swept;

const MOST: f64 = 0.5; // a joint moves a corner that follows it by more than this
pub const STILL: usize = 1; // the bones before those of the figure
pub const ON_BONES: usize = 8; // the numbers of a corner before its joints and weights

const STEP: f64 = 0.15; // of somebody's height: so far over the ground they still stand on it
const STAGE: f64 = 0.6; // of it: so high at the most is a stage that one is thrown off
const CROWD: usize = 24; // people: more are a crowd (app/spectators.py)
// Of a person's height: from so far off the ground somebody is in the air, and so far, in
// radians, the ground may lean (app/held_people.py).
const LIFTED: f64 = 0.1;
const TILTED: f64 = 0.05;
/// The second in which a model is cut and shown first. For its first millisecond everybody of a .fc
/// is in the middle of the object, before the script puts them at their places.
pub const FIRST: f64 = 0.01;

/// One of the people: who is in the air stands still and goes on from there afterwards.
struct Walker {
    /// The part of the figure, and its first triangle in the model.
    root: usize,
    triangle: usize,
    /// The piece that it is or goes with, its own number (that of the piece, or of a small thing
    /// on it), and the box around it when the model was cut.
    piece: usize,
    number: usize,
    block: Space,
    /// How far behind the others it is, and at which of its own seconds it is held.
    lag: f64,
    held: Option<f64>,
    /// The low stage under them.
    stage: Option<Arc<Stage>>,
    /// The number of each copy and its piece; empty: it is there once.
    copies: Vec<(usize, usize)>,
}

pub struct Living {
    figure: Figure,
    walkers: Vec<Walker>,
    /// What lies or stands at many places and is nobody: stones of a pavement, posts.
    laid: Vec<Walker>,
    /// Whose the parts of the figure are, by their numbers in `walkers`.
    walker_of: HashMap<usize, usize>,
    /// The materials that the people wear.
    pub worn: BTreeSet<usize>,
    /// The first block of the figure in the model.
    first_block: usize,
    /// And its first triangle.
    first_triangle: u32,
    /// Where the camera stands in the picture.
    camera_at: Point,
    /// --still people: nobody goes because the camera is far away.
    pub all_stay: bool,
}

fn part_of(own: &Walker, model: &Model) -> Option<u32> {
    let is_in = |run: &&Run| run.triangles.contains(&(own.triangle as u32));
    Some(model.runs.iter().find(is_in)?.part)
}

/// The box around those *corners* of the *model* when it begins.
fn around(model: &Model, corners: Range<usize>) -> Space {
    let mut found = Space { low: [f64::INFINITY; 3], high: [f64::NEG_INFINITY; 3] };
    for &corner in &model.first_like[corners] {
        for axis in 0..3 {
            let at = f64::from(model.rest[corner as usize * 3 + axis]);
            found.low[axis] = found.low[axis].min(at);
            found.high[axis] = found.high[axis].max(at);
        }
    }
    found
}

/// The box around what is in *block*, at that *place*.
fn there(place: &Place, block: &Space) -> Space {
    let mut found = Space { low: [f64::INFINITY; 3], high: [f64::NEG_INFINITY; 3] };
    for corner in 0..8 {
        let own = |axis| if corner >> axis & 1 == 0 { block.low[axis] } else { block.high[axis] };
        let own = places::at(place, std::array::from_fn(own));
        for axis in 0..3 {
            found.low[axis] = found.low[axis].min(own[axis]);
            found.high[axis] = found.high[axis].max(own[axis]);
        }
    }
    found
}

/// What *all* say of that *bone*; they are in the order of the bones.
fn of_bone<T>(all: &[(Range<usize>, T)], bone: usize) -> Option<&(Range<usize>, T)> {
    all.get(all.partition_point(|own| own.0.end <= bone)).filter(|own| own.0.contains(&bone))
}

impl Living {
    /// The corners of a *model* that had none when `join` came get the layout that it wants.
    pub fn widens(model: &mut Model) {
        let numbers = std::mem::take(&mut model.numbers);
        for own in numbers.as_chunks::<ON_BONES>().0 {
            let from = model.numbers.len();
            model.numbers.extend_from_slice(own);
            model.numbers.resize(from + EACH, 0.0);
            model.numbers[from + ON_BONES + 4] = 1.0; // all on the first bone
        }
        model.rest =
            numbers.as_chunks::<ON_BONES>().0.iter().flat_map(|own| own[..3].to_vec()).collect();
        if !model.more.is_empty() {
            model.more.resize(model.numbers.len() / EACH * MORE, 0.0);
        }
    }

    /// Put the *figure* into the *model*, as it is when it begins. None: nothing of it is drawn.
    pub fn join(model: &mut Model, mut figure: Figure) -> Option<Self> {
        // A lamp can turn while nothing else moves.
        let has_hooks = figure.lamps.iter().chain(&figure.effects).any(Option::is_some);
        if figure.first_like.is_empty() && !has_hooks && !figure.changes_size() {
            return None;
        }
        let numbers = std::mem::take(&mut model.numbers);
        let still = numbers.len() / ON_BONES * EACH;
        model.numbers = Vec::with_capacity(still + figure.numbers.len());
        model.numbers.resize(still, 0.0);
        let into = model.numbers.as_chunks_mut::<EACH>().0;
        for (corner, own) in into.iter_mut().zip(numbers.as_chunks::<ON_BONES>().0) {
            corner[..ON_BONES].copy_from_slice(own);
            corner[ON_BONES + 4] = 1.0; // all on the first bone
        }
        drop(numbers);
        model.each = EACH;
        let (corners, begins) = ((model.numbers.len() / EACH) as u32, model.first_like.len());
        for own in std::mem::take(&mut figure.numbers).as_chunks::<EACH>().0 {
            model.numbers.extend_from_slice(own);
            let joints = model.numbers.len() - EACH + ON_BONES;
            model.numbers[joints..][..4].iter_mut().for_each(|own| *own += STILL as f32);
        }
        if !figure.more.is_empty() {
            let mut more = std::mem::take(&mut figure.more);
            more.resize(model.numbers.len() / EACH * MORE - corners as usize * MORE, 0.0);
            for own in more.as_chunks_mut::<8>().0 {
                own[..4].iter_mut().for_each(|own| *own += STILL as f32);
            }
            model.more = vec![0.0; corners as usize * MORE];
            model.more.append(&mut more);
        }
        model.first_like.extend(figure.first_like.iter().map(|own| own + corners));
        let looks = model.looks.len();
        model.looks.append(&mut figure.looks);
        let only = figure.only_simpler.drain(..);
        let shifted = |own: Range<usize>| own.start + looks..own.end + looks;
        model.only_simpler.extend(only.map(|(own, finest)| (own + looks, shifted(finest))));
        model.files.append(&mut figure.files);
        model.objects.append(&mut figure.objects);
        let first_block = model.blocks.len();
        let (walkers, laid, walker_of, worn) = Default::default();
        let camera_at = Point::default();
        let first_triangle = begins as u32 / 3;
        model.record_names.append(&mut figure.record_names);
        model.records.extend(
            std::mem::take(&mut figure.records)
                .into_iter()
                .map(|record| first_triangle + record.start..first_triangle + record.end),
        );
        let all_stay = false;
        let mut own = Self {
            figure,
            walkers,
            laid,
            walker_of,
            worn,
            first_block,
            first_triangle,
            camera_at,
            all_stay,
        };
        model.rest = own.rest(model);
        for (at, place) in model.rest.iter().enumerate().skip(3 * corners as usize) {
            let place = f64::from(*place);
            model.low[at % 3] = model.low[at % 3].min(place);
            model.high[at % 3] = model.high[at % 3].max(place);
        }
        let mut middle = [0.0; 3]; // of one without a corner: that of the one before
        for block in &own.figure.blocks {
            let range = begins as u32 + block.corners.start..begins as u32 + block.corners.end;
            let (mut low, mut high) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
            for &number in &model.first_like[range.start as usize..range.end as usize] {
                for axis in 0..3 {
                    let at = model.rest[number as usize * 3 + axis];
                    (low[axis], high[axis]) = (low[axis].min(at), high[axis].max(at));
                }
            }
            if !range.is_empty() {
                middle = std::array::from_fn(|axis| 0.5 * f64::from(low[axis] + high[axis]));
            }
            model.blocks.push(Block {
                material: block.material + looks,
                corners: range,
                copies: block.copies.clone(),
                middle,
            });
        }
        let (first, triangle) = (model.runs.len() as u32, begins as u32 / 3);
        let sways = |own: &&Block| model.looks[own.material].sway.is_some();
        let plants = model.blocks[first_block..].iter().filter(sways);
        let mut plants: Vec<[u32; 2]> =
            plants.map(|own| [own.corners.start / 3, own.corners.len() as u32 / 3]).collect();
        plants.sort_unstable();
        for (triangles, number, host) in own.figure.runs() {
            if !triangles.is_empty() {
                let triangles = triangle + triangles.start..triangle + triangles.end;
                let from = plants.partition_point(|own| own[0] < triangles.start);
                let theirs = plants[from..].iter().take_while(|own| own[0] < triangles.end);
                let swaying = theirs.map(|own| own[1]).sum();
                model.runs.push(Run {
                    triangles,
                    part: first + host as u32,
                    placement: first + number as u32,
                    swaying,
                    copied: own.figure.is_body(number),
                    paving: false,
                });
            }
        }
        let triangle = triangle as usize;
        own.walkers = own.people(model, triangle, |one| own.figure.is_person(one));
        let of_root: HashMap<usize, usize> =
            own.walkers.iter().enumerate().map(|(at, own)| (own.root, at)).collect();
        let whose = |(_, number, root)| Some((number, *of_root.get(&root)?));
        own.walker_of = own.figure.runs().filter_map(whose).collect();
        let theirs = own.figure.runs().filter(|run| own.walker_of.contains_key(&run.1));
        let mut theirs: Vec<_> = theirs.map(|run| (run.0.start, run.0.end)).collect();
        theirs.sort_unstable();
        let is_worn = |block: &&Block| {
            let at = block.corners.start / 3 - triangle as u32;
            let before = theirs.partition_point(|run| run.0 <= at);
            before > 0 && at < theirs[before - 1].1
        };
        let worn = model.blocks[first_block..].iter().filter(is_worn);
        own.worn = worn.map(|own| own.material).collect();
        let is_laid = |one| !own.figure.is_person(one) && !own.figure.copies(one).is_empty();
        own.laid = own.people(model, triangle, is_laid);
        model.swept = own.swept(model, triangle);
        let rooms =
            own.walkers.iter().chain(&own.laid).flat_map(|one| own.rooms(one.root, &one.block));
        for room in rooms {
            for axis in 0..3 {
                model.low[axis] = model.low[axis].min(room.low[axis]);
                model.high[axis] = model.high[axis].max(room.high[axis]);
            }
        }
        Some(own)
    }

    /// The simpler meshes of those who have some, for the card. *more*: the further streams of the
    /// *model*.
    pub fn simpler(
        &mut self,
        (first_like, blocks): (&[u32], &[Block]),
        more: &[Stream],
    ) -> Simpler {
        let Some(mut crowd) = self.figure.crowd.take() else { return Simpler::default() };
        let mut all: Vec<Finest> = self.figure.far().collect();
        all.retain_mut(|own| {
            own.blocks.iter_mut().for_each(|own| own.0 += self.first_block);
            let corners = own.blocks.iter().filter_map(|own| blocks.get(own.0));
            let mut corners = corners
                .flat_map(|own| &first_like[own.corners.start as usize..own.corners.end as usize]);
            let Some(&corner) = corners.next() else { return false };
            own.bone += STILL;
            own.more = more.iter().map(|own| row(own, corner)).collect();
            // Somebody in several pieces, or with more bones than four, keeps the finest mesh.
            let is_one =
                |&at: &u32| more.iter().zip(&own.more).all(|(of, own)| row(of, at) == *own);
            own.more.iter().all(|own| !own.is_empty()) && corners.all(is_one)
        });
        let found = crowd.takes(all, &more.iter().map(Stream::each).collect::<Vec<_>>());
        self.figure.crowd = Some(crowd);
        found
    }

    /// Choose the meshes for a camera at that second: *change* gets a block, its level and that of its shadow.
    pub fn looks(
        &mut self,
        camera: (&Matrix, &Matrix),
        seconds: f64,
        change: impl FnMut(usize, [usize; 2]),
    ) {
        let Some(mut crowd) = self.figure.crowd.take() else { return };
        let stands = |member: usize| {
            let now = self.own_time(member, seconds);
            let place = self.figure.stands_at(&self.figure.drawn_at(member, now)?);
            Some((place, self.figure.far_away(member, now)))
        };
        crowd.looks((camera.0, camera.1, self.camera_at), seconds, stands, change);
        self.figure.crowd = Some(crowd);
    }

    /// The own second of a member of the figure: who walks may be behind, or held.
    fn own_time(&self, member: usize, seconds: f64) -> f64 {
        let walker = self.walker_of.get(&member).map(|&own| &self.walkers[own]);
        walker.map_or(seconds, |own| own.held.unwrap_or(seconds - own.lag))
    }

    /// Where that *part* of the object is drawn, in the space of the game. None: it is not seen, or does not move.
    pub fn stands(&self, part: usize, seconds: f64) -> Option<Matrix> {
        let member = self.figure.member_of(part)?;
        self.figure.drawn_at(member, self.own_time(member, seconds))
    }

    /// How far away whoever has that *part* is, squared, as the game measures it, and how many times as large as their
    /// model they are drawn. None: nobody has it.
    pub fn seen_so(&self, part: usize, seconds: f64) -> Option<(f64, f64)> {
        let member = self.figure.member_of(part)?;
        let now = self.own_time(member, seconds);
        self.figure.far_away(member, now).zip(self.figure.grown(member, now))
    }

    /// `Figure::whole_size`: as large the object that is open is drawn now.
    pub fn grown(&self) -> f64 {
        self.figure.whole_size()
    }

    /// Where those of an audience are.
    pub fn places(&self) -> &[Place] {
        &self.figure.places
    }

    /// The number of the piece or small thing that each of them goes with. *of*: that of each
    /// triangle, and of the parts whose copies go with several.
    pub fn numbers(&self, runs: &[Run], (each, of): (&[u32], &[(u32, Vec<usize>)])) -> Vec<usize> {
        let mut found = vec![0; self.figure.places.len()];
        for own in self.walkers.iter().chain(&self.laid) {
            let Range { start, end } = self.figure.copies(own.root);
            let into = &mut found[start as usize..end as usize];
            into.fill(each[own.triangle] as usize);
            let run = runs.iter().find(|run| run.triangles.contains(&(own.triangle as u32)));
            let copies = of.iter().find(|own| run.is_some_and(|run| run.part == own.0));
            if let Some((_, own)) = copies.filter(|own| own.1.len() == into.len()) {
                into.copy_from_slice(own);
            }
        }
        found
    }

    /// How many people there are, each copy counted.
    pub fn heads(&self) -> usize {
        self.walkers.iter().map(|own| self.figure.copies(own.root).len().max(1)).sum()
    }

    /// The boxes of all that are drawn with that *block*, the box of one of them.
    fn rooms(&self, root: usize, block: &Space) -> Vec<Space> {
        let copies = self.figure.copies(root);
        if copies.is_empty() {
            return vec![*block];
        }
        let own = &self.figure.places[copies.start as usize..copies.end as usize];
        own.iter().map(|place| there(place, block)).collect()
    }

    /// Where each corner of the *model* is when it begins.
    fn rest(&self, model: &Model) -> Vec<f32> {
        let bones = self.matrices(FIRST, false);
        let (numbers, more) = (&model.numbers, &model.more);
        let corners = numbers.len() / EACH;
        let mut found = vec![0.0; corners * 3];
        // No corner needs another one: all cores share them.
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let each = corners.div_ceil(cores).max(1 << 14);
        std::thread::scope(|all| {
            for (part, into) in found.chunks_mut(each * 3).enumerate() {
                let bones = &bones;
                all.spawn(move || {
                    for (at, into) in into.as_chunks_mut::<3>().0.iter_mut().enumerate() {
                        let corner = part * each + at;
                        let own = &numbers[corner * EACH..][..EACH];
                        let place = [0, 1, 2].map(|axis| f64::from(own[axis]));
                        let mut sum = [0.0; 3];
                        for (joint, weight) in held(&own[ON_BONES..], more, corner) {
                            let at = moved(&bones[joint], place);
                            (0..3).for_each(|axis| sum[axis] += at[axis] * weight);
                        }
                        into.copy_from_slice(&sum.map(|own| own as f32));
                    }
                });
            }
        });
        found
    }

    /// Where the outermost corners of what moves come in its loop, but for people and animals. *first*:
    /// the first triangle of the figure in the *model*.
    fn swept(&self, model: &Model, first: usize) -> Vec<[f32; 3]> {
        let Some(whole) = self.figure.loops() else { return Vec::new() };
        let poses = swept::MOMENTS.map(|share| self.matrices(share * whole.length, false));
        let bones =
            |at: usize| held(&model.numbers[at * EACH + ON_BONES..], &model.more, at).collect();
        let of = |flies: bool| {
            let is_wanted = move |own: &(Range<u32>, usize, usize)| {
                !self.figure.is_person(own.2)
                    && self.figure.copies(own.1).is_empty()
                    && self.figure.has_flight(own.2) == flies
            };
            let corners = self.figure.runs().filter(is_wanted).flat_map(|(own, ..)| {
                let [from, to] = [own.start, own.end].map(|own| 3 * (first + own as usize));
                &model.first_like[from..to]
            });
            let corners: Vec<u32> = corners.copied().collect();
            let lowest = corners.iter().map(|&own| model.numbers[own as usize * EACH + 1]);
            let ground = lowest.fold(f32::INFINITY, f32::min);
            let all = swept::swept(&model.numbers, corners.into_iter(), bones, &poses);
            (all, ground)
        };
        let (mut found, _) = of(false);
        let (flown, ground) = of(true);
        // What falls through the ground is out of sight in the game.
        found.extend(flown.into_iter().filter(|own| own[1] >= ground));
        found
    }

    /// *first*: the first triangle of the figure in the *model*.
    /// *is_one*: whether the part with that number is wanted.
    fn people(&self, model: &Model, first: usize, is_one: impl Fn(usize) -> bool) -> Vec<Walker> {
        let own = self.figure.runs().filter(|(triangles, number, root)| {
            number == root && !triangles.is_empty() && is_one(*number)
        });
        let walker = |(triangles, root, _): (Range<u32>, usize, usize)| {
            let corners =
                first * 3 + 3 * triangles.start as usize..first * 3 + 3 * triangles.end as usize;
            let block = around(model, corners);
            let triangle = first + triangles.start as usize;
            Walker {
                root,
                triangle,
                piece: 0,
                number: 0,
                block,
                lag: 0.0,
                held: None,
                stage: None,
                copies: Vec::new(),
            }
        };
        own.map(walker).collect()
    }

    /// The people of the *model* if they are a crowd: then each goes as one with what is under
    /// their feet, and not with the nearest piece.
    pub fn crowd(&self, model: &Model) -> Vec<Figures> {
        let size = length(std::array::from_fn(|axis| model.high[axis] - model.low[axis]));
        let is_small = |own: &Walker| {
            let own = &own.block;
            length(std::array::from_fn(|axis| own.high[axis] - own.low[axis])) < PART_SHARE * size
        };
        if self.heads() <= CROWD && !self.walkers.iter().any(is_small) {
            return Vec::new();
        }
        let figure = |own: &Walker| {
            let part = part_of(own, model)?;
            let room = |own: Space| {
                let [[a, b, c], [d, e, f]] = [own.low, own.high];
                [a, b, c, d, e, f]
            };
            let mut block = own.block;
            if let Some(way) = self.figure.stands_later(own.root, FIRST) {
                for (axis, way) in way.into_iter().enumerate() {
                    block.low[axis] += way;
                    block.high[axis] += way;
                }
            }
            let rooms = self.rooms(own.root, &block).into_iter().map(room).collect();
            Some(Figures { part, rooms })
        };
        self.walkers.iter().filter_map(figure).collect()
    }

    /// The parts of the *model* that are somebody.
    pub fn parts(&self, model: &Model) -> Vec<u32> {
        self.walkers.iter().filter_map(|own| part_of(own, model)).collect()
    }

    /// The boards with that *base* among the things, one beside the other and with their tops as
    /// high, give or take a *step*: each may be a thing of its own.
    fn boards(split: &Split, base: Ends, step: f64) -> Vec<Space> {
        let level = |own: &&Ends| (own[4] - base[4]).abs() <= step;
        let mut left: Vec<Ends> =
            split.things.iter().map(|own| &own.room).filter(level).copied().collect();
        let mut found = vec![base];
        let mut at = 0;
        while let Some(&board) = found.get(at) {
            let touches = |own: &mut Ends| {
                [0, 2].iter().all(|&axis| {
                    own[axis] <= board[axis + 3] + step && board[axis] <= own[axis + 3] + step
                })
            };
            found.extend(left.extract_if(.., touches));
            at += 1;
        }
        found.iter().map(block).collect()
    }

    /// Whoever has their feet on the ground goes with it, also on a bench that is one with a wall:
    /// what goes over the ground takes them too. A figure with copies stays where those are.
    pub fn on_ground(&mut self, split: &mut Split) {
        let pieces = split.boxes.len();
        let figure = &self.figure;
        for own in self.walkers.iter_mut().filter(|own| figure.copies(own.root).is_empty()) {
            let number = split.numbers[own.triangle] as usize;
            let Some(thing) = number.checked_sub(pieces).and_then(|at| split.things.get_mut(at))
            else {
                continue;
            };
            let is_there = split.ground[thing.piece].then_some(thing.piece);
            let ([x, _, z], [_, foot, _, _, head, _]) = (middle(&thing.room), thing.room);
            let reach = STEP * (head - foot);
            // It carries them: on a stage they may be higher, but not on a roof.
            let base = thing.base;
            let is_stage = base != thing.room && (base[4] - foot).abs() <= reach;
            let up = if is_stage { STAGE * (head - foot) } else { reach };
            let under = (0..pieces).filter(|&piece| split.ground[piece]).find(|&piece| {
                let at = split.boxes[piece];
                (at[0]..=at[3]).contains(&x)
                    && (at[2]..=at[5]).contains(&z)
                    && (at[1] - reach..=at[4] + up).contains(&foot)
            });
            let Some(piece) = is_there.or(under) else { continue };
            thing.piece = piece;
            let high = foot - split.boxes[piece][4];
            for &triangle in &thing.triangles {
                split.piece_of[triangle as usize] = piece as u32;
            }
            if is_stage && high > 0.0 {
                own.stage = Some(Arc::new((Self::boards(split, base, reach), high)));
            }
        }
    }

    /// The model was cut: *piece_of* each triangle. The pieces that are somebody or an animal.
    pub fn cut(&mut self, piece_of: &[u32], numbers: &[u32], pieces: usize) -> BTreeSet<usize> {
        for own in &mut self.walkers {
            own.piece = piece_of[own.triangle] as usize;
            own.number = numbers[own.triangle] as usize;
        }
        let own = self.walkers.iter().map(|own| own.number);
        own.filter(|&own| own < pieces).collect()
    }

    /// Who is a piece, and how far each has walked by the second *now* since the model was cut.
    pub fn standers(&self, now: f64) -> Vec<Stander> {
        let stander = |own: &Walker| {
            let now = own.held.unwrap_or(now - own.lag);
            let gone = self.figure.gone(own.root, [FIRST, now]).unwrap_or_default();
            let host = (own.number != own.piece).then_some(own.piece);
            Stander {
                number: own.number,
                host,
                block: own.block,
                gone,
                stage: own.stage.clone(),
                is_solid: false,
            }
        };
        self.walkers.iter().map(stander).collect()
    }

    /// The number of each copy and the piece that it is on, *on* of a number: those of one figure
    /// have one pose, so when one is in the air all of them stand still.
    pub fn copied(&mut self, numbers: &[usize], on: impl Fn(usize) -> usize) {
        for own in &mut self.walkers {
            let Range { start, end } = self.figure.copies(own.root);
            let of = &numbers[start as usize..end as usize];
            own.copies = of.iter().map(|&number| (number, on(number))).collect();
            own.copies.sort_unstable();
            own.copies.dedup();
        }
    }

    /// Who is in the air stands still from the second *now* on: the pieces have those *poses*,
    /// *thrown* are small things beside their piece, and *broken* are in chunks;
    /// *stops*: those who would walk where the floor is gone.
    pub fn hold(
        &mut self,
        now: f64,
        poses: &[Pose],
        thrown: &[(usize, Pose)],
        broken: impl Fn(usize) -> bool,
        stops: &[usize],
    ) {
        let thrown: HashMap<usize, &Pose> = thrown.iter().map(|own| (own.0, &own.1)).collect();
        for own in &mut self.walkers {
            let high = own.block.high[1] - own.block.low[1];
            let is_up = |pose: &Pose| {
                length(pose.way) > LIFTED * high || pose.spin.is_some() && pose.angle.abs() > TILTED
            };
            let flies = |&(number, piece): &(usize, usize)| {
                let own = poses.get(piece).into_iter().chain(thrown.get(&number).copied());
                own.into_iter().any(is_up) || broken(piece)
            };
            let one = [(own.number, own.piece)];
            let all = if own.copies.is_empty() { &one[..] } else { &own.copies };
            let stops = stops.contains(&own.number);
            match (stops || all.iter().any(flies), own.held) {
                (true, None) => own.held = Some(now - own.lag),
                (false, Some(at)) => (own.lag, own.held) = (now - at, None),
                _ => {}
            }
        }
    }

    /// *hides*: who is out of sight is not drawn.
    fn matrices(&self, seconds: f64, hides: bool) -> Vec<Matrix> {
        // On the first bone is all that stands still; it only grows with the distance.
        let mut found = vec![sized(&UNMOVED, self.figure.whole_size())];
        let own = self.times(seconds);
        self.figure.pose_each(|root| own.get(&root).copied().unwrap_or(seconds), hides, &mut found);
        for own in &mut found[STILL..] {
            *own = self.figure.stands_at(own);
        }
        found
    }

    /// The lines from joint to joint, *seconds* after it began to move.
    pub fn lines(&self, seconds: f64) -> Vec<[f32; 3]> {
        self.figure.lines(&self.matrices(seconds, true)[STILL..])
    }

    /// The camera stands there in the picture.
    pub fn looked_at(&mut self, place: Point, angle: f64) {
        self.camera_at = place;
        self.figure.looked_at(place, angle);
    }

    /// Whether everybody is wanted now, however far away the camera is.
    pub fn sees_all(&mut self, all: bool) {
        self.figure.sees_all = all || self.all_stay;
    }

    /// What the parts look at that turn towards something.
    pub fn sees(&mut self, view: View) {
        self.figure.view = view;
    }

    /// It is that *hour* from now on.
    pub fn takes(&mut self, hour: Hour) {
        self.figure.hour = Some(hour);
        self.tells_homes();
    }

    /// Those who are at home are not heard, and who is too far away begins no sound.
    pub fn tells_homes(&self) {
        crate::heard::has_at_home([self.figure.homes(), self.figure.unseen()]);
    }

    /// When a picture of it begins (`Figure::opens_at`).
    pub fn opens_at(&self) -> f64 {
        self.figure.opens_at().max(FIRST)
    }

    /// What to tell the user about those who are at home (`Figure::at_home`).
    pub fn at_home(&self) -> Option<String> {
        self.figure.at_home()
    }

    /// What each lamp of `Parts::lamps` goes with; None: with nothing that moves here.
    pub fn lamps(&self) -> &[Option<Hook>] {
        &self.figure.lamps
    }

    /// The same for each of `Parts::effects`.
    pub fn effects(&self) -> &[Option<Hook>] {
        &self.figure.effects
    }

    /// The piece or small thing that the joint of each of these *hooks* moves most triangles of;
    /// None: it is on no joint, or that moves nothing (app/joint_carriers.py). *numbers*: of each
    /// triangle what it is of.
    pub fn carriers(
        &self,
        hooks: &[Option<Hook>],
        model: &Model,
        numbers: &[u32],
    ) -> Vec<Option<usize>> {
        let bone = |own: &Option<Hook>| Some(STILL + self.figure.bone_of(own.as_ref()?)?);
        let bones: Vec<Option<usize>> = hooks.iter().map(bone).collect();
        let mut moved: HashMap<usize, HashMap<u32, usize>> =
            bones.iter().flatten().map(|&own| (own, HashMap::new())).collect();
        if moved.is_empty() {
            return bones;
        }
        for (triangle, &number) in model.first_like.as_chunks::<3>().0.iter().zip(numbers) {
            let corner = triangle[0] as usize;
            let own = &model.numbers[corner * EACH..][ON_BONES..EACH];
            for (joint, _) in held(own, &model.more, corner).filter(|own| own.1 > MOST) {
                if let Some(count) = moved.get_mut(&joint) {
                    *count.entry(number).or_default() += 1;
                }
            }
        }
        let most = |own: usize| {
            let all = moved[&own].iter().max_by_key(|own| (*own.1, std::cmp::Reverse(*own.0)));
            all.map(|own| *own.0 as usize)
        };
        bones.into_iter().map(|own| own.and_then(most)).collect()
    }

    /// Where the *hook* is in the game's own space, for the *bones* that `bones` gave for these
    /// *seconds*. None: what has it is not seen.
    pub fn where_is(&self, hook: &Hook, seconds: f64, bones: &[[f32; 16]]) -> Option<Where> {
        let root = self.figure.root_of(hook);
        let walker = self.walkers.iter().find(|own| Some(own.root) == root);
        let own = walker.map_or(seconds, |own| own.held.unwrap_or(seconds - own.lag));
        // Mirrored twice it is the game's again.
        let bone = |at: usize| self.figure.stands_at(&bones[STILL + at].map(f64::from));
        let share = self.figure.share_of(hook, own);
        let matrix = self.figure.where_is(hook, own, bone).filter(|_| share > 0.0)?;
        Some(Where { matrix, now: own, share, there: self.figure.there_for(hook, own) })
    }

    /// The bones as the card gets them, so many *seconds* after it began to move.
    pub fn bones(&self, seconds: f64) -> Vec<[f32; 16]> {
        self.matrices(seconds, true).iter().map(|own| own.map(|part| part as f32)).collect()
    }

    /// What the card needs to pose it (Anno 117); None: the processor has to.
    pub fn on_card(&self) -> Option<OnCard> {
        OnCard::of(&self.figure)
    }

    /// How many bones `bones` has.
    pub fn count(&self) -> usize {
        STILL + self.figure.bones
    }

    /// The orders for the card, and the bones as `bones` has them, but only of the parts that something else asks for.
    pub fn orders(&self, card: &OnCard, seconds: f64) -> (Orders, Vec<[f32; 16]>) {
        let own = self.times(seconds);
        let of = |root: usize| own.get(&root).copied().unwrap_or(seconds);
        let (found, kept) = self.figure.orders(card, of, STILL);
        let still = sized(&UNMOVED, self.figure.whole_size()).map(|own| own as f32);
        let mut orders = Orders::default();
        orders.blends.push(Blend::default());
        orders.worlds.push(still);
        orders.joins(found);
        let mut bones = vec![[0.0; 16]; self.count()];
        bones[0] = still;
        for (bone, own) in kept {
            bones[STILL + bone] = own.map(|part| part as f32);
        }
        let faded = self.faded(seconds);
        let colored = self.colored();
        // The fourth numbers, as `Shown::live` puts them into the bones.
        for own in &orders.blends {
            let (bone, world) =
                (own.first_result as usize, &mut orders.worlds[own.object as usize]);
            if let Some((_, gone)) = of_bone(&faded, bone) {
                world[3] = *gone;
            }
            if let Some((_, [one, two])) = of_bone(&colored, bone) {
                (world[7], world[11]) = (*one, *two);
            }
        }
        (orders, bones)
    }

    /// `Figure::comes`.
    pub fn comes(&mut self, now: f64, seconds: f64) {
        let own = self.times(seconds);
        if self.figure.comes(now, |root| own.get(&root).copied().unwrap_or(seconds)) {
            self.tells_homes();
        }
    }

    /// `Figure::shown_of`.
    pub fn shown_of(&self, part: usize) -> Option<f64> {
        self.figure.shown_of(part)
    }

    /// The own time of each that walks.
    fn times(&self, seconds: f64) -> HashMap<usize, f64> {
        let own = self.walkers.iter();
        own.map(|own| (own.root, own.held.unwrap_or(seconds - own.lag))).collect()
    }

    /// The bones of those who are half there, and how much of them is not.
    pub fn faded(&self, seconds: f64) -> Vec<(Range<usize>, f32)> {
        let own = self.times(seconds);
        let mut found = self.figure.faded(|root| own.get(&root).copied().unwrap_or(seconds));
        for (bones, _) in &mut found {
            *bones = bones.start + STILL..bones.end + STILL;
        }
        found
    }

    /// `Figure::colored`, in the numbers of `bones`.
    pub fn colored(&self) -> Vec<(Range<usize>, [f32; 2])> {
        let mut found = self.figure.colored();
        for (bones, _) in &mut found {
            *bones = bones.start + STILL..bones.end + STILL;
        }
        found
    }

    /// `Figure::mixed`, by the triangles of the model.
    pub fn mixed(&self, seconds: f64) -> Vec<Range<u32>> {
        let own = self.times(seconds);
        let mut found = self.figure.mixed(|root| own.get(&root).copied().unwrap_or(seconds));
        for own in &mut found {
            *own = own.start + self.first_triangle..own.end + self.first_triangle;
        }
        found
    }

    /// `Figure::mixes`.
    pub fn mixes(&self) -> bool {
        self.figure.mixes
    }

    /// `Figure::dither`.
    pub fn dither(&self) -> Option<[f32; 2]> {
        self.figure.dither
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever lives is one piece or one thing, also one who is made of loose shells, and no show
    /// cuts them into the stories of a house.
    #[test]
    #[ignore = "needs the installed games: ANNO_GAMES"]
    fn nobody_is_cut_up() {
        let games = std::env::var("ANNO_GAMES").unwrap();
        let folders: Vec<&str> = games.split(';').collect();
        for (at, file) in [
            (0, "data/dlc06/graphics/vehicle/animal_handler/animal_handler_colony_02_03_back.cfg"),
            (1, "data/dlc02/graphics/roman/units/vehicles/quadriga/quadriga_front_01.cfg"),
            (1, "data/base/graphics/roman/units/army/slinger_lean_m_01/slinger_lean_m_01.cfg"),
        ] {
            let shelf = crate::shelf::Shelf::read(folders[at].as_ref()).unwrap();
            let mut model = shelf.model(file, Default::default()).unwrap();
            let pieces = crate::pieces::Pieces::new(&mut model).unwrap();
            let living = model.living.as_ref().unwrap();
            println!("WHO {file}: {} pieces, bodies {:?}", pieces.blocks.len(), pieces.bodies);
            assert!(!pieces.bodies.is_empty(), "{file}");
            let cut = pieces.split.stories.keys().filter(|own| pieces.bodies.contains(own));
            assert_eq!(cut.count(), 0, "{file}");
            for (own, number, root) in living.figure.runs() {
                let first = (living.first_triangle + own.start) as usize;
                let own = first..first + own.len();
                let of = |all: &[u32]| all[own.clone()].iter().copied().collect::<BTreeSet<_>>();
                let (piece, thing) = (of(&pieces.split.piece_of), of(&pieces.split.numbers));
                let is_body = living.figure.is_body(number);
                println!(
                    "WHO   part {number} of {root}, {} triangles: body {is_body}, person {}, \
                     walker {:?}, pieces {piece:?}, things {thing:?}",
                    own.len(),
                    living.figure.is_person(number),
                    living.walker_of.get(&number),
                );
                assert!(!living.walker_of.contains_key(&number) || thing.len() == 1, "{file}");
            }
        }
    }
}
