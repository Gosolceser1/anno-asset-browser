//! The simpler meshes of what stands still, chosen by the rule of its game (`simpler::Rules`): Anno 117 for each mesh
//! by how much of the picture it covers and how far away it is (0x1424b60c0), Anno 1800 one level for the whole object
//! by its distance (0x141cc1f90), of which its props count another part (`prop_distance_1800`).
//!
//! --still simpler: all keep the finest, to compare. --still covers: they have the materials of the
//! finest. Each object of an Anno 1800 scene goes by its own distance: 0x141cc1f90 climbs from the
//! part to the first object of kind 0xB and takes its +0x68. --still props: they count as far away
//! as their object.
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use anno_files::cfg::Node;
use anno_files::game::{Game, Which};
use anno_files::ground::Stands;
use anno_files::level_materials::Covers;
use anno_files::material::Material;
use anno_files::parts::{Kind, Part};
use anno_files::plant_shadows_117::PlantShadows;
use anno_files::prop_distance_1800::PropDistance;
use anno_files::rdm;
use anno_files::sequence::Sequences;
use anno_render::cores::each_of;
use anno_render::matrix::{Matrix, Point};
use anno_render::scene::{Block, Simpler, Stream};

use crate::joined::{Joined, Room, repeats, row};
use crate::model::{COLORED, EACH};
use crate::putting::Putting;
use crate::simpler::{LEVELS, Meshes, Rules, length};
use crate::swaying::{self, Swaying};
use crate::unit_scale::{Size, Table};

const WEIGHT: usize = EACH + 4; // of the first bone in the numbers of a corner that has bones

/// What covers the simpler meshes of a *part*; --still covers: the same as its finest one, to
/// compare.
pub fn covers(part: &Part) -> Option<&Covers> {
    let is_same = crate::stays("covers");
    part.covers.as_deref().filter(|_| !is_same)
}

/// One simpler mesh, made as the finest one is.
#[derive(Default)]
pub struct Cut {
    pub numbers: Vec<f32>,
    pub first_like: Vec<u32>,
    pub blocks: Vec<Block>,
    pub colors: Vec<f32>,
    pub sways: Swaying,
    /// As `Model::tinted`, with the corners of this one.
    pub tinted: Vec<Tinted>,
}

impl Cut {
    /// Its corners in the order that the *blocks* of the finest mesh want: which they are, and how many go with each. All
    /// of a material goes with the first block that has it.
    fn listed(&self, blocks: &[Block]) -> (Vec<Range<usize>>, Vec<(usize, usize)>) {
        let is_first = |own: &(usize, &Block)| {
            blocks[..own.0].iter().all(|other| other.material != own.1.material)
        };
        let (mut list, mut sizes) = (Vec::new(), Vec::new());
        for (to, block) in blocks.iter().enumerate().filter(is_first) {
            let own = self.blocks.iter().filter(|own| own.material == block.material).map(of);
            let before = list.len();
            list.extend(own);
            sizes.push((to, list[before..].iter().map(Range::len).sum()));
        }
        (list, sizes)
    }

    /// Into its *room*, where a corner has *each* numbers. *rows*: what the streams *more* say of the first corner of the
    /// finest mesh.
    fn fills(
        self,
        mut room: Room,
        (more, rows): (&[Stream], &[&[f32]]),
        list: &[Range<usize>],
        each: usize,
    ) {
        let Self { numbers, first_like, colors, sways, .. } = self;
        let corners = numbers.len() / EACH;
        for (into, own) in room.numbers.chunks_exact_mut(each).zip(numbers.as_chunks::<EACH>().0) {
            into[..EACH].copy_from_slice(own);
            if each > WEIGHT {
                into[WEIGHT] = 1.0; // all on the first bone
            }
        }
        let mut sways = Some(sways);
        for ((into, of), row) in room.more.iter_mut().zip(more).zip(rows) {
            if of.attributes == COLORED {
                into.iter_mut().zip(&colors).for_each(|(into, own)| *into = *own);
            } else if of.attributes == swaying::OWN {
                into.copy_from_slice(&sways.take().unwrap_or_default().apart(corners, &colors));
            } else {
                repeats(into, row);
            }
        }
        let list = list.iter().flat_map(|own| &first_like[own.clone()]);
        room.first_like.iter_mut().zip(list).for_each(|(into, own)| *into = room.before + own);
    }
}

/// Where the corners of a block are in its list.
fn of(own: &Block) -> Range<usize> {
    own.corners.start as usize..own.corners.end as usize
}

/// The look of a plant that a map colours, and its corners with where these stand on the island.
pub type Tinted = (usize, Vec<(usize, [f64; 2])>);

/// Which simpler meshes the file of a mesh has, and those by their level.
pub type Read = Arc<(Meshes, Vec<(usize, rdm::Model)>)>;

/// What the simpler meshes of a part are made of, until all are made at once.
pub struct Waits {
    pub read: Read,
    /// Its looks.
    pub worn: Range<usize>,
    pub stands: Stands,
}

struct Kept {
    /// None: they are made.
    waits: Option<(Waits, Matrix)>,
    blocks: Range<usize>,
    /// How many of them the finest mesh has: they come first.
    finest: usize,
    meshes: Meshes,
    /// The ball around it, in the picture's space.
    middle: Point,
    radius: f64,
    levels: [Option<Cut>; LEVELS],
    level: Option<usize>,
    /// How much coarser its shadow is.
    step: usize,
    /// Which object of a scene it is on, and by how much its squared distance is multiplied.
    object: usize,
    farther: f64,
}

pub struct Stills {
    rules: Rules,
    table: Table,
    /// Anno 1800: the objects that are open, and where each stands.
    objects: Vec<Option<(Size, Matrix)>>,
    is_1800: bool,
    plants: Option<PlantShadows>,
    props: Option<PropDistance>,
    all: Vec<Kept>,
    /// How many times as large the object that is open is drawn now, about its own place. Anno 117 looks at a mesh as it
    /// is drawn: a part has the scale of the object in its own, with what makes a ship larger from afar (0x1424adf33
    /// writes it into the values that 0x1424ca3e0 and 0x1424af320 hand to the parts; 0x1424bd290 takes them).
    pub grown: f64,
    /// For --times: how many parts take part.
    pub said: String,
}

/// What the file of an object says, and what it plays.
type Root = Rc<(Node, Sequences)>;

impl Stills {
    /// *roots*: what the file of each object says, and where it stands. None is given when a value
    /// is NOT FOUND, which is told.
    pub fn read(game: &Game, roots: &[Option<(Root, Matrix)>]) -> Option<Self> {
        let rules = Rules::read(game)?;
        let table = Table::read(game).inspect_err(|why| crate::journal::tells(why)).ok()?;
        let of = |own: &(Root, Matrix)| Some((table.measured(&own.0.0)?, own.1));
        let objects = roots.iter().map(|own| own.as_ref().and_then(of)).collect();
        let is_1800 = game.which == Which::Anno1800;
        let plants = PlantShadows::read(game)
            .and_then(|own| own.inspect_err(|why| crate::journal::tells(why)).ok());
        let props = PropDistance::read(game).filter(|_| !crate::stays("props"));
        let props = props.and_then(|own| own.inspect_err(|why| crate::journal::tells(why)).ok());
        Some(Self {
            rules,
            table,
            objects,
            is_1800,
            plants,
            props,
            all: Vec::new(),
            grown: 1.0,
            said: String::new(),
        })
    }

    /// The simpler meshes that a *part* with the mesh *finest* has. Reading them takes long: keep
    /// them for the next part.
    pub fn of(&self, game: &Game, part: &Part, finest: &rdm::Model) -> Option<Read> {
        let first = part.level.filter(|_| part.kind != Kind::Cloth && !finest.is_skinned)?;
        Some(Arc::new(Meshes::still(game, (&part.mesh, first, finest), covers(part), &self.rules)))
    }

    /// The colours of the map on all of them: *puts* gets a look, its corners and what takes the
    /// colours.
    pub fn tints(&mut self, mut puts: impl FnMut(&Tinted, &mut Swaying)) {
        for cut in self.all.iter_mut().flat_map(|own| &mut own.levels).flatten() {
            let all = std::mem::take(&mut cut.tinted);
            all.iter().for_each(|own| puts(own, &mut cut.sways));
        }
    }

    /// How much coarser the shadow of a *part* is. Its own file counts, not the one around it.
    fn step(&self, part: &Part) -> usize {
        let own = if part.prop.is_empty() { &part.cfg } else { &part.prop };
        self.plants.as_ref().map_or(0, |plants| plants.step(own))
    }

    /// Those *blocks* are that *part*, the first of them, so many, of its *finest* mesh; its
    /// simpler ones wait for `makes`.
    pub fn add(
        &mut self,
        blocks: Range<usize>,
        finest: usize,
        (game, part, side): (&Game, &Part, f64),
        waits: Waits,
    ) {
        if waits.read.1.is_empty() || blocks.is_empty() {
            return;
        }
        let meshes = waits.read.0.clone();
        let matrix = part.place.matrix();
        let size = |axis: usize| length(std::array::from_fn(|row| matrix[4 * axis + row]));
        let radius = length(std::array::from_fn(|axis| meshes.half[axis] * size(axis)));
        let middle = [side * matrix[12], matrix[13], matrix[14]];
        let step = self.step(part);
        let farther =
            self.props.as_ref().and_then(|own| own.of(game, part)).map_or(1.0, |own| own.by);
        let object = part.object;
        self.all.push(Kept {
            waits: Some((waits, matrix)),
            blocks,
            finest,
            meshes,
            middle,
            radius,
            levels: Default::default(),
            level: None,
            step,
            object,
            farther,
        });
    }

    /// Make all that wait, by all cores: each reads the *looks* and nothing of another.
    pub fn makes(&mut self, looks: &[Material], which: Which, blocks: &mut [Block]) {
        let jobs: Vec<_> = (self.all.iter().enumerate())
            .filter_map(|(at, own)| Some((at, own.waits.as_ref()?)))
            .flat_map(|(at, (own, matrix))| {
                let stands = (own.stands, which);
                let all = own.read.1.iter();
                all.map(move |(level, mesh)| (at, *level, mesh, &own.worn, matrix, stands))
            })
            .collect();
        let meshes = jobs.iter().flat_map(|own| &own.2.meshes);
        let corners = meshes.map(|own| own.positions.len()).sum();
        let made = each_of(jobs.len(), corners, || {
            |at| {
                let (_, _, mesh, worn, matrix, stands) = jobs[at];
                let mut own = Putting::of(looks);
                own.puts((mesh, worn), matrix, stands, false);
                let cut = Cut {
                    numbers: own.numbers,
                    first_like: own.first_like,
                    blocks: own.blocks,
                    colors: own.colors,
                    sways: own.swaying,
                    tinted: own.tinted,
                };
                (cut, own.told)
            }
        });
        let places: Vec<_> = jobs.iter().map(|own| (own.0, own.1)).collect();
        for ((at, level), (cut, told)) in places.into_iter().zip(made) {
            told.iter().for_each(|own| crate::journal::tells(own));
            self.all[at].levels[level - 1] = Some(cut);
        }
        for own in &mut self.all {
            if own.waits.take().is_none() {
                continue;
            }
            // What only a simpler mesh has is where the first of them has it.
            for block in &mut blocks[own.blocks.clone()][own.finest..] {
                let mut all = own.levels.iter().flatten().flat_map(|own| &own.blocks);
                let first = all.find(|own| own.material == block.material);
                block.middle = first.map_or(block.middle, |own| own.middle);
            }
        }
    }

    /// Put them behind those that *into* has. *more*: the further streams of the model, the first says to which piece a
    /// corner belongs; *each*: how many numbers a corner has there.
    pub fn joins(
        &mut self,
        into: &mut Simpler,
        (first_like, blocks): (&[u32], &[Block]),
        more: &[Stream],
        each: usize,
    ) {
        let count = self.all.len();
        let mut joined = Joined::behind(into);
        self.all.retain_mut(|own| {
            let all = blocks.get(own.blocks.clone()).unwrap_or_default();
            let corners = || all.iter().flat_map(|own| &first_like[of(own)]);
            let Some(&corner) = corners().next() else { return false };
            let rows: Vec<&[f32]> = more.iter().map(|own| row(own, corner)).collect();
            // While they are taken it is whole: the piece does not matter then.
            let others = || more.iter().zip(&rows).skip(1).filter(|own| !is_made(own.0));
            if rows.iter().any(|own| own.is_empty())
                || !others().all(|(of, first)| corners().all(|&own| row(of, own) == *first))
            {
                return false;
            }
            let mut found: Vec<_> =
                own.blocks.clone().map(|at| (at, std::array::from_fn(|_| 0..0))).collect();
            for (level, cut) in own.levels.iter_mut().enumerate() {
                let Some(cut) = cut.take() else { continue };
                let (list, sizes) = cut.listed(all);
                let (corners, rows) = (cut.numbers.len() / EACH, rows.clone());
                let many = sizes.iter().map(|own| own.1).sum();
                let fills = move |room: Room| cut.fills(room, (more, &rows), &list, each);
                let mut begins = joined.add(corners, many, fills).start;
                for (to, many) in sizes.into_iter().filter(|own| own.1 > 0) {
                    let ends = begins + many as u32;
                    found[to].1[level] = begins..ends;
                    begins = ends;
                }
            }
            into.levels.append(&mut found);
            true
        });
        joined.puts(into, each, &more.iter().map(Stream::each).collect::<Vec<_>>());
        self.said =
            format!("{} of {count} parts that stand still have simpler meshes", self.all.len());
    }

    /// How many parts have each level now, the finest first.
    pub fn taken(&self) -> [usize; LEVELS + 1] {
        std::array::from_fn(|at| self.all.iter().filter(|own| own.level == Some(at)).count())
    }

    pub fn is_there(&self) -> bool {
        !self.all.is_empty()
    }

    /// Choose for a camera that stands at that *place* in the picture, with that angle from top to
    /// bottom, as if all were so many times *farther* away. *finest*: all are wanted so now.
    /// *change* gets a block, its level and that of its shadow.
    pub fn looks(
        &mut self,
        (projection, view): (&Matrix, &Matrix),
        (place, angle, side, farther): (Point, f64, f64, f64),
        finest: bool,
        mut change: impl FnMut(usize, [usize; 2]),
    ) {
        let own = [side * place[0], place[1], place[2]].map(|own| own * farther);
        let eye = self.table.eye(own, angle);
        let far =
            |own: &Option<(Size, Matrix)>| own.as_ref().map(|own| own.0.measured_by(&eye, &own.1));
        let objects: Vec<Option<f64>> =
            self.objects.iter().filter(|_| self.is_1800).map(far).collect();
        let has_eye = projection[15] == 0.0;
        for own in &mut self.all {
            let at = own.middle.map(|own| own * self.grown);
            let [x, y, z] = at;
            let way = || std::array::from_fn(|axis| at[axis] - place[axis]);
            let middle = std::array::from_fn(|axis| {
                let own = view[axis] * x + view[axis + 4] * y + view[axis + 8] * z;
                (own + view[axis + 12]) * farther
            });
            let level = match (finest, self.is_1800) {
                (true, _) => 0,
                (_, true) => {
                    let far = objects.get(own.object).copied().flatten();
                    far.map_or(0, |far| self.rules.by_distance(&own.meshes, far * own.farther))
                }
                _ => {
                    let flat = (!has_eye).then(|| length(way()) * farther);
                    let radius = own.radius * self.grown;
                    self.rules.level(&own.meshes, (middle, radius), projection, flat)
                }
            };
            if own.level.replace(level) != Some(level) {
                let casts = if finest { 0 } else { Rules::coarser(&own.meshes, level, own.step) };
                own.blocks.clone().for_each(|block| change(block, [level, casts]));
            }
        }
    }
}

/// Whether each simpler mesh has numbers of its own for that stream.
fn is_made(own: &Stream) -> bool {
    own.attributes == COLORED || own.attributes == swaying::OWN
}
