//! The simpler meshes of people who are far away in Anno 117 (app/crowd_levels_117.py, which names
//! the code of the game, and app/gl_place_levels.py). Each of somebody's meshes is chosen by how
//! much of the picture the ball around them covers and by how far away they are; an audience has
//! one for all its places, by the place of the figure itself.
//!
//! Anno 1800 chooses one level for the whole object, by nothing but the distance (0x141cc1f90): the
//! first of the five `LODDistances` that is larger. It is the squared distance of the object, +0x68,
//! that also says how large people are drawn (0x141ca6478), without the angle of the camera. Beyond
//! the last one the game draws nobody; here they have the simplest mesh. Where a file lacks a level,
//! the next finer one is taken (0x141cabbd0).
//!
//! Who hangs on something, like a rider, follows the same rule: in Anno 117 by where they are on it,
//! in Anno 1800 with the object that they belong to (0x141ca6577).
use std::collections::HashMap;

use anno_files::game::{Game, Which};
use anno_files::level_materials::Covers;
use anno_files::mesh_levels::{self, LEVELS as FILES};
use anno_files::quality::Reach;
use anno_files::rdm;
use anno_render::matrix::Matrix;
use anno_render::scene::{Level, Simpler};

use crate::figure::EACH;
use crate::in_turn::InTurn;
use crate::joined::{Joined, Room, repeats};
use crate::living::ON_BONES;

pub const LEVELS: usize = FILES; // beside the finest

/// When which mesh is taken: `LODAreas`, `LODMinDistances` and `LODBias` of the engine settings.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    areas: [f64; 5],
    distances: [f64; 5],
    bias: f64,
    /// Anno 1800: `LODDistances`, and nothing of the others.
    limits: Option<[f64; 5]>,
    /// How many levels coarser than the picture's the mesh of a shadow is: Anno 117 enters an object twice
    /// (0x142628ee0), Anno 1800 has one level for all passes (0x141cab718).
    /// Only plants have the step, by words in the path of their file (`plant_shadows_117`); these are the rules of all
    /// others: 0.
    shadow: usize,
}

impl Rules {
    /// None: the game has another rule, or it was told what is NOT FOUND.
    pub fn read(game: &Game) -> Option<Self> {
        let own = Reach::of(game).and_then(|own| {
            if game.which == Which::Anno1800 {
                let limits = Some(own.now(game.which)?.details);
                return Some(Self {
                    areas: [0.0; 5],
                    distances: [0.0; 5],
                    bias: 1.0,
                    limits,
                    shadow: 0,
                });
            }
            let (areas, distances) = (own.detail_areas?, own.least_details?);
            let bias = own.now(game.which)?.detail_bias?;
            Some(Self { areas, distances, bias, limits: None, shadow: 0 })
        });
        if own.is_none() {
            crate::journal::tells(
                "NOT FOUND, when people get simpler meshes: they keep the finest",
            );
        }
        own
    }

    /// The level that casts the shadow of *who*, seen at that *level*; never beyond the coarsest there is.
    pub fn casts(&self, who: &Meshes, level: usize) -> usize {
        Self::coarser(who, level, self.shadow)
    }

    /// The level that is so many *steps* coarser; never beyond the coarsest there is.
    pub fn coarser(who: &Meshes, level: usize, steps: usize) -> usize {
        who.from(level + steps)
    }

    /// The same for one that stands still.
    pub fn by_distance(&self, who: &Meshes, far: f64) -> usize {
        self.limits.as_ref().map_or(0, |limits| Self::level_by(limits, who, far))
    }

    /// The level of Anno 1800 for *who*, who is so *far* away, squared.
    fn level_by(limits: &[f64; 5], who: &Meshes, far: f64) -> usize {
        let wanted = limits.iter().position(|own| own * own > far).unwrap_or(LEVELS);
        (1..=wanted).rfind(|&own| who.has[own - 1]).unwrap_or(0)
    }

    /// The level of *who*, whose ball has its *middle* there before the camera.
    /// *flat*: how far away a camera without perspective counts.
    pub fn level(
        &self,
        who: &Meshes,
        (middle, radius): ([f64; 3], f64),
        projection: &Matrix,
        flat: Option<f64>,
    ) -> usize {
        let area = area(middle, radius, projection, flat.is_some()) * self.bias; // 0x1424bcc48
        let far = flat.unwrap_or_else(|| length(middle));
        let fits = |own: &usize| who.areas[*own] > area && far > self.distances[*own] * self.bias;
        (0..LEVELS).rfind(fits).map_or(0, |finer| who.from(finer + 1))
    }
}

pub fn length(own: [f64; 3]) -> f64 {
    own.iter().map(|at| at * at).sum::<f64>().sqrt()
}

/// How much of the picture, of which 4 is all, the rectangle around a ball covers (0x14242d150).
pub fn area([x, y, z]: [f64; 3], radius: f64, projection: &Matrix, is_flat: bool) -> f64 {
    let whole = 4.0 * radius * radius * projection[0] * projection[5];
    if is_flat {
        return whole; // the game has no such camera: the viewer's own
    }
    let room = z * z - radius * radius;
    if room <= 0.0 {
        return f64::INFINITY; // it reaches the eye
    }
    whole * ((x * x + room) * (y * y + room)).sqrt() / (room * room)
}

/// The simpler meshes of one file.
#[derive(Clone)]
pub struct Meshes {
    /// The corners of each level, their joints numbered as in the finest mesh.
    levels: [Vec<f32>; LEVELS],
    /// Of each level the corners of its triangles, by the number of the material.
    lists: [Lists; LEVELS],
    has: [bool; LEVELS],
    /// Which level the finest one is: more than 0 where that is not shipped, and it stands for all
    /// before it too.
    first: usize,
    /// Half the size of the box around the finest one.
    pub half: [f64; 3],
    areas: [f64; 5],
}

impl Meshes {
    /// The first of its meshes from the *wanted* level on, else its coarsest; 0 is the finest that
    /// it has.
    fn from(&self, wanted: usize) -> usize {
        let is_there = |own: &usize| *own <= self.first || self.has[*own - 1];
        let found = (wanted..=LEVELS).find(is_there).or_else(|| (0..=LEVELS).rfind(is_there));
        found.filter(|own| *own > self.first).unwrap_or(0)
    }

    /// Of the file *name*, the level *first*, that stands still: which there are, and those by
    /// their level. It has no corners of its own. *covers*: what covers them, None: the materials
    /// of the finest one.
    pub fn still(
        game: &Game,
        (name, first, finest): (&str, usize, &rdm::Model),
        covers: Option<&Covers>,
        rules: &Rules,
    ) -> (Self, Vec<(usize, rdm::Model)>) {
        let (levels, lists) = Default::default();
        let mut has = [false; LEVELS];
        let (mut areas, mut found) = (rules.areas, Vec::new());
        let known = slots(finest);
        for at in first + 1..=LEVELS {
            let path = mesh_levels::beside(name, first, at);
            let Ok(bytes) = game.bytes(&path) else { continue };
            let Some(mesh) = covered(&bytes, (&path, at), covers, &known) else { continue };
            has[at - 1] = true;
            found.push((at, mesh));
            if rules.limits.is_none() {
                // The file has areas of its own for the first levels: those of the last one count.
                areas = rules.areas;
                let own = rdm::own_areas(&bytes).unwrap_or_default();
                areas.iter_mut().zip(own).for_each(|(into, own)| *into = f64::from(own));
            }
        }
        (Self { levels, lists, has, first, half: half(finest), areas }, found)
    }

    /// Of the file *name*, the level *first*, whose mesh is *finest*. None: it has none that fit.
    /// *covers*: as above.
    pub fn read(
        game: &Game,
        (name, first, finest): (&str, usize, &rdm::Model),
        covers: Option<&Covers>,
        rules: &Rules,
    ) -> Option<Self> {
        if finest.skeleton.is_empty() {
            return None;
        }
        let bones: HashMap<&str, usize> =
            finest.skeleton.iter().enumerate().map(|(at, own)| (&*own.name, at)).collect();
        let known = slots(finest);
        let mut own = Self {
            levels: Default::default(),
            lists: Default::default(),
            has: [false; LEVELS],
            first,
            half: half(finest),
            areas: rules.areas,
        };
        for at in first..LEVELS {
            let path = mesh_levels::beside(name, first, at + 1);
            let Ok(bytes) = game.bytes(&path) else { continue };
            let Some(mesh) = covered(&bytes, (&path, at + 1), covers, &known) else { continue };
            let Some((corners, lists)) = corners(&mesh, &bones, rules.limits.is_some()) else {
                crate::journal::tells(&format!("NOT DRAWN, it does not fit the finest: {path}"));
                continue;
            };
            (own.levels[at], own.lists[at], own.has[at]) = (corners, lists, true);
            // The file has areas of its own for the first levels: those of the last one count.
            own.areas = rules.areas;
            if rules.limits.is_some() {
                continue;
            }
            let areas = rdm::own_areas(&bytes).unwrap_or_else(|why| {
                let told = "NOT FOUND, its own areas; those of the game are taken";
                crate::journal::tells(&format!("{told}: {path}: {why:?}"));
                Vec::new()
            });
            for (into, area) in own.areas.iter_mut().zip(areas) {
                *into = f64::from(area);
            }
        }
        own.has.contains(&true).then_some(own)
    }
}

/// The numbers of the materials of its parts, as the file has them.
fn slots(own: &rdm::Model) -> Vec<u32> {
    own.meshes.iter().flat_map(|own| &own.groups).map(|own| own.material).collect()
}

/// The simpler mesh in *bytes*, its parts numbered by the materials that they have (`Covers`): what
/// has none is left out, as in the game. None: it is not drawn, which is told. *known*: the
/// materials of the finest one, all there are where nothing *covers* it.
fn covered(
    bytes: &[u8],
    (path, level): (&str, usize),
    covers: Option<&Covers>,
    known: &[u32],
) -> Option<rdm::Model> {
    let tells = |why: &str| crate::journal::tells(&format!("NOT DRAWN, {why}: {path}"));
    let Ok(mut mesh) = rdm::read(bytes, false) else {
        tells("it cannot be read");
        return None;
    };
    let Some(covers) = covers else {
        let fits = slots(&mesh).iter().all(|own| known.contains(own));
        if !fits {
            tells("it has other materials");
        }
        return fits.then_some(mesh);
    };
    let before = slots(&mesh).len();
    for own in &mut mesh.meshes {
        own.groups.retain_mut(|own| {
            let found = covers.of(level, own.material);
            own.material = found.unwrap_or_default();
            found.is_some()
        });
    }
    let left = before - slots(&mesh).len();
    if left > 0 {
        crate::journal::tells(&format!(
            "{left} of {before} parts have no material, as in the game: {path}"
        ));
    }
    Some(mesh)
}

/// Half the size of the box around it; below 0: it has no corner.
pub fn half(own: &rdm::Model) -> [f64; 3] {
    let [low, high] = bounds(own);
    std::array::from_fn(|axis| (high[axis] - low[axis]) / 2.0)
}

/// The least and the greatest corner of the box around it.
pub fn bounds(own: &rdm::Model) -> [[f64; 3]; 2] {
    let all = |axis: usize| {
        own.meshes.iter().flat_map(|own| &own.positions).map(move |own| f64::from(own[axis]))
    };
    let low = std::array::from_fn(|axis| all(axis).fold(f64::INFINITY, f64::min));
    [low, std::array::from_fn(|axis| all(axis).fold(f64::NEG_INFINITY, f64::max))]
}

/// The triangles of each material, as the numbers of their corners.
type Lists = HashMap<u32, Vec<u32>>;

/// The corners of a *mesh* as `Figure` has them, and which its triangles are. None: it has other
/// *bones*, or something that people have is not in it. *has_own*: as in Anno 1800 the simpler
/// ones may have helpers of their own ("Dummy_LOD1"): they fit as long as no corner is on one.
fn corners(
    mesh: &rdm::Model,
    bones: &HashMap<&str, usize>,
    has_own: bool,
) -> Option<(Vec<f32>, Lists)> {
    if !has_own && mesh.skeleton.len() != bones.len() {
        return None;
    }
    let known = |own: &rdm::Joint| bones.get(&*own.name).copied();
    let number: Vec<Option<usize>> = mesh.skeleton.iter().map(known).collect();
    if !has_own && number.contains(&None) {
        return None;
    }
    let (mut found, mut lists) = (Vec::new(), HashMap::<u32, Vec<u32>>::new());
    for own in &mesh.meshes {
        let [held] = own.influences.as_slice() else { return None };
        let before = (found.len() / EACH) as u32;
        for (at, place) in own.positions.iter().enumerate() {
            let (joints, weights) = (held.joints.get(at)?, held.weights.get(at)?);
            let sum = weights.iter().map(|&own| f32::from(own)).sum::<f32>().max(1.0);
            found.extend(place);
            found.extend(own.uvs.get(at)?);
            found.extend(own.normals.get(at)?);
            for (&joint, &weight) in joints.iter().zip(weights) {
                let own = if weight > 0 { (*number.get(usize::from(joint))?)? } else { 0 };
                found.push(own as f32);
            }
            found.extend(weights.map(|own| f32::from(own) / sum));
        }
        for group in &own.groups {
            let all = own.indices.get(group.first as usize..)?.get(..group.count as usize)?;
            lists.entry(group.material).or_default().extend(all.iter().map(|own| before + own));
        }
    }
    Some((found, lists))
}

/// One simpler mesh into its *room*: its *corners* on the bones from *bone* on, each with the *rows* of the further streams,
/// and the *lists* of its materials one after the other, their triangles *turned* over.
fn fills(
    mut room: Room,
    corners: &[f32],
    rows: &[&[f32]],
    (bone, turned, lists): (usize, bool, &[(&u32, &Vec<u32>)]),
) {
    room.numbers.copy_from_slice(corners);
    for own in room.numbers.as_chunks_mut::<EACH>().0 {
        own[ON_BONES..][..4].iter_mut().for_each(|at| *at += bone as f32);
    }
    room.more.iter_mut().zip(rows).for_each(|(into, row)| repeats(into, row));
    let list = lists.iter().flat_map(|own| own.1);
    room.first_like.iter_mut().zip(list).for_each(|(into, own)| *into = room.before + own);
    if turned {
        // Each list has whole triangles.
        room.first_like.as_chunks_mut::<3>().0.iter_mut().for_each(|own| own.swap(1, 2));
    }
}

/// Somebody, or a figure of an audience.
struct Who {
    /// The number of the part in the figure.
    member: usize,
    /// Its number in `Crowd::meshes`.
    mesh: usize,
    /// Half the size of the box that counts.
    half: [f64; 3],
    /// Its blocks in the model.
    blocks: Vec<usize>,
    level: Option<usize>,
}

/// All who have simpler meshes.
pub struct Crowd {
    rules: Rules,
    meshes: Vec<Meshes>,
    all: Vec<Who>,
    turn: InTurn,
}

/// One who might have simpler meshes.
pub struct Finest<'a> {
    pub member: usize,
    pub mesh: usize,
    /// `places::half`.
    pub around: Option<[f64; 3]>,
    /// Its first bone, and whether its triangles are turned over.
    pub bone: usize,
    pub turned: bool,
    /// Its blocks in the model with the numbers of their materials in the file.
    pub blocks: Vec<(usize, u32)>,
    /// What each further stream of the model says of its first corner.
    pub more: Vec<&'a [f32]>,
}

impl Crowd {
    pub fn new(rules: Rules, meshes: Vec<Meshes>) -> Self {
        Self { rules, meshes, all: Vec::new(), turn: InTurn::default() }
    }

    /// These are drawn simpler from now on: their simpler meshes for the card. *more*: how many numbers a corner has in
    /// each further stream.
    pub fn takes(&mut self, wanted: Vec<Finest>, more: &[usize]) -> Simpler {
        let (mut found, mut joined) = (Simpler::default(), Joined::default());
        for own in wanted {
            let meshes = &self.meshes[own.mesh];
            let mut levels: Vec<Level> =
                own.blocks.iter().map(|own| (own.0, std::array::from_fn(|_| 0..0))).collect();
            for (at, (corners, lists)) in meshes.levels.iter().zip(&meshes.lists).enumerate() {
                let lists: Vec<(&u32, &Vec<u32>)> = lists.iter().collect();
                let many = lists.iter().map(|own| own.1.len()).sum();
                let (rows, all) = (own.more.clone(), lists.clone());
                let fills =
                    move |room: Room| fills(room, corners, &rows, (own.bone, own.turned, &all));
                let mut begins = joined.add(corners.len() / EACH, many, fills).start;
                for (slot, list) in lists {
                    let ends = begins + list.len() as u32;
                    // All of a material goes with the first block that has it.
                    if let Some(into) = own.blocks.iter().position(|own| own.1 == *slot) {
                        levels[into].1[at] = begins..ends;
                    }
                    begins = ends;
                }
            }
            found.levels.append(&mut levels);
            let blocks = own.blocks.iter().map(|own| own.0).collect();
            let (member, mesh, half) = (own.member, own.mesh, own.around.unwrap_or(meshes.half));
            self.all.push(Who { member, mesh, half, blocks, level: None });
        }
        joined.puts(&mut found, EACH, more);
        found
    }

    /// Those that are drawn with another mesh from this picture on: *change* gets the block and the
    /// level. *stands*: the matrix of a part of the figure, and how far away whoever has it is,
    /// squared; None: it is not seen. *eye*: where the camera stands; without perspective where the
    /// one with it would. *second*: that of the picture (`InTurn`).
    pub fn looks(
        &mut self,
        (projection, view, eye): (&Matrix, &Matrix, [f64; 3]),
        second: f64,
        stands: impl Fn(usize) -> Option<(Matrix, Option<f64>)>,
        mut change: impl FnMut(usize, [usize; 2]),
    ) {
        let has_eye = projection[15] == 0.0;
        for number in self.turn.takes(self.all.len(), second) {
            let own = &mut self.all[number];
            let meshes = &self.meshes[own.mesh];
            let Some((world, far)) = stands(own.member) else { continue };
            // Anno 117: the ball stands where the mesh does (0x142597921), and reaches from the middle of its box to a
            // corner (0x1425979d8), both as it is drawn now (0x1424bd290).
            let [x, y, z] = [world[12], world[13], world[14]];
            let flat = (!has_eye).then(|| length([x - eye[0], y - eye[1], z - eye[2]]));
            let middle = std::array::from_fn(|axis| {
                view[axis] * x + view[axis + 4] * y + view[axis + 8] * z + view[axis + 12]
            });
            let size =
                |axis: usize| length([world[4 * axis], world[4 * axis + 1], world[4 * axis + 2]]);
            let radius = length(std::array::from_fn(|axis| own.half[axis] * size(axis)));
            let level = match &self.rules.limits {
                Some(limits) => far.map_or(0, |far| Rules::level_by(limits, meshes, far)),
                None => self.rules.level(meshes, (middle, radius), projection, flat),
            };
            if Some(level) != own.level {
                own.level = Some(level);
                let casts = self.rules.casts(meshes, level);
                own.blocks.iter().for_each(|&block| change(block, [level, casts]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[rustfmt::skip]
    const EYE: Matrix =
        [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, -1.0, -1.0, 0.0, 0.0, -1.0, 0.0];

    fn meshes(has: [bool; LEVELS]) -> Meshes {
        let (levels, lists, first) = Default::default();
        let areas = [0.25, 0.06, 0.02, 0.004, 0.0];
        Meshes { levels, lists, first, has, half: [0.5; 3], areas }
    }

    #[test]
    fn who_is_farther_away_has_a_simpler_mesh() {
        let distances = [0.0, 5.0, 10.0, 15.0, 20.0];
        let rules = Rules { areas: [1.0; 5], distances, bias: 1.0, limits: None, shadow: 1 };
        let at = |has, z| rules.level(&meshes(has), ([0.0, 0.0, z], 0.5), &EYE, None);
        // The ball covers 1 / z² at a distance of z, nearly.
        assert_eq!([-1.5, -3.0, -6.0, -12.0, -20.0].map(|z| at([true; 4], z)), [0, 1, 2, 3, 4]);
        assert_eq!(at([true, false, false, true], -6.0), 4);
        assert_eq!(at([true, false, false, false], -20.0), 1);
        assert_eq!(at([true; 4], -0.4), 0);
        // Without perspective only the size in the picture and the distance count, not the place.
        let mut flat = EYE;
        (flat[0], flat[5]) = (0.1, 0.1); // a ball covers 0.01
        let at = |x, far| rules.level(&meshes([true; 4]), ([x, 0.0, 0.0], 0.5), &flat, Some(far));
        assert_eq!([at(0.0, 30.0), at(9.0, 30.0), at(0.0, 7.0)], [3, 3, 2]);
    }

    #[test]
    fn in_anno_1800_only_the_distance_counts() {
        let limits = [30.0, 60.0, 100.0, 200.0, 600.0];
        let at = |has, far: f64| Rules::level_by(&limits, &meshes(has), far * far);
        assert_eq!([29.0, 30.0, 99.0, 150.0, 900.0].map(|far| at([true; 4], far)), [0, 1, 2, 3, 4]);
        let two = [true, true, false, false];
        assert_eq!([59.0, 70.0, 500.0].map(|far| at(two, far)), [1, 2, 2]);
        assert_eq!(at([false; 4], 500.0), 0);
    }

    #[test]
    fn somebody_counts_by_their_own_place_and_size() {
        let distances = [0.0, 5.0, 10.0, 15.0, 20.0];
        let rules = Rules { areas: [1.0; 5], distances, bias: 1.0, limits: None, shadow: 0 };
        let mut own = Crowd::new(rules, vec![meshes([true; 4])]);
        own.all.push(Who { member: 7, mesh: 0, half: [0.5; 3], blocks: vec![3], level: None });
        let mut second = 0.0;
        let mut level = |z: f64, large: f64| {
            let mut world = crate::figure::UNMOVED;
            [0, 5, 10].into_iter().for_each(|at| world[at] = large);
            world[14] = z;
            (second, own.all[0].level) = (second + 1.0, None);
            let mut found = Vec::new();
            let stands = |member| (member == 7).then_some((world, None));
            let camera = (&EYE, &crate::figure::UNMOVED, [0.0; 3]);
            own.looks(camera, second, stands, |block, levels| found.push((block, levels)));
            found
        };
        // A ball of 0.87 m covers 3 / z² of the picture, nearly; one ten times as large is much nearer to it.
        assert_eq!(level(-6.0, 1.0), [(3, [1, 1])]);
        assert_eq!(level(-20.0, 1.0), [(3, [3, 3])]);
        assert_eq!(level(-20.0, 10.0), [(3, [0, 0])]);
    }
}
