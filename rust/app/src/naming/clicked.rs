//! What is known of the piece, small thing or part that the card is about: `_about_place` of
//! app/exploded_tool.py, app/part_facts.py, and what app/clicked_facts.py finds in the model. What
//! only the files say, desk/piece.rs adds.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;
use std::path::Path;

use anno_crowd::boxes::Ends;
use anno_crowd::cutting::ground::rise;
use anno_crowd::cutting::room::around;
use anno_crowd::cutting::split::{Run, Split};
use anno_crowd::motion::named::{Key, Opened};
use anno_files::ground::Follow;
use anno_files::material::{Dye, Material};
use anno_files::parts::Kind;
use anno_render::dds::Dds;
use anno_render::matrix::{Matrix, back, moved};

use super::called::Called;
use super::words;
use crate::burn::loose::nearest;
use crate::desk::thousands;
use crate::figure::EACH;
use crate::living::ON_BONES;
use crate::model::{Model, Placed};
use crate::same_piece::place;
use crate::titles;

const MOST_NAMES: usize = 2; // of materials and textures; of more, only the largest is named
const ON_THE_GROUND: f64 = 0.05; // units: what starts lower stands there
const NEAR: f64 = 0.05; // units from the clicked point: beyond it, it is another part
const SAME: f64 = 1e-4; // as near as the nearest: figures share the place they are made at

/// A line of the card. *copies*: what a click on it copies, in full.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fact {
    pub label: &'static str,
    pub text: String,
    pub copies: String,
}

impl Fact {
    pub fn new(label: &'static str, text: String) -> Self {
        Self { label, copies: text.clone(), text }
    }

    /// Of a file: its name, and its whole path to copy.
    pub fn file(label: &'static str, path: &str) -> Self {
        Self { label, text: base(path).into(), copies: path.into() }
    }
}

pub fn base(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn stem_of(path: &str) -> String {
    Path::new(path).file_stem().map(|own| own.to_string_lossy().into_owned()).unwrap_or_default()
}

/// The surface that was clicked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Surface {
    /// Its model file; "": a square on the ground.
    pub path: String,
    /// The entry that places it; None: several do, or it is not known.
    pub placed: Option<Placed>,
    /// How often the object places that model.
    pub times: usize,
    pub triangles: String,
    pub material: String,
    pub shader: String,
    /// The path of the effect.
    pub effect: String,
    /// Of its texture, and how many pixels of it one tile has.
    pub pixels: Option<[u32; 2]>,
    pub sharp: Option<f64>,
    pub is_on_ground: bool,
    /// How its vertices follow the ground.
    pub follow: Option<Follow>,
}

/// What the card says of a part of the model.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Piece {
    pub title: String,
    /// What it is a part of.
    pub within: String,
    /// The model file of a part whose materials are all meant.
    pub file: String,
    /// Its size, and whether its walls were cut.
    pub measures: Vec<Fact>,
    /// Of a part whose materials are all meant.
    pub facts: Vec<Fact>,
    /// None: all materials are meant.
    pub clicked: Option<Surface>,
    pub textures: Vec<String>,
}

/// What of a model is needed to say that.
pub struct Clues {
    runs: Vec<Run>,
    /// The entry that places each run, by its placement.
    placed: Vec<Option<Placed>>,
    looks: Vec<Look>,
    files: Vec<String>,
    /// The triangles on a wall that is cut, in turn, each with the story it is on.
    stories: Vec<(u32, u32)>,
    /// Where the triangles of each run are; empty: what is drawn there is of one entry alone.
    shapes: Vec<Vec<Shape>>,
    /// The way back of each joint where it stood when something was clicked; None: it has none.
    ways_back: Vec<Option<Matrix>>,
}

/// A triangle where the file has it, and the strongest joint of its first corner; 0: none.
#[derive(Clone, Copy)]
struct Shape {
    corners: [[f32; 3]; 3],
    joint: usize,
}

#[derive(Default)]
struct Look {
    name: String,
    shader: String,
    effect: String,
    textures: Vec<String>,
    kinds: Vec<&'static str>,
    pixels: Option<[u32; 2]>,
    /// How much of the texture and of the space its first stretch covers.
    covered: Option<[f64; 2]>,
    is_on_ground: bool,
    follow: Option<Follow>,
}

/// What was clicked: a piece or small thing, its material, and where it is in the closed model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Click {
    pub number: usize,
    pub material: usize,
    pub point: Option<[f64; 3]>,
}

/// The number of the triangles with which the piece or small thing *number* is drawn: for one
/// story of a wall that is cut, those of the whole wall.
fn drawn_with(split: &Split, number: usize) -> usize {
    let own = split.stories.iter().find(|own| own.1.pieces.contains(&number));
    own.map_or(number, |own| *own.0)
}

/// The texture files that the material names, without the games' own neutral ones.
fn textures(own: &Material) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mask = match &own.dye {
        Dye::None => &None,
        Dye::Owner { mask } | Dye::Palette { mask, .. } => mask,
    };
    let layers = &own.layers;
    let mut named: Vec<&String> = Vec::new();
    named.extend([&own.diffuse, &own.metallic, &own.normal, &layers.height].into_iter().flatten());
    named.extend([&own.gloss, &own.night_glow, &own.occlusion, mask].into_iter().flatten());
    named.extend(own.logo.as_ref().map(|own| &own.picture));
    named.extend(layers.fade.as_ref().map(|own| &own.alpha));
    if let Some(own) = &layers.splat {
        named.push(&own.map);
        for own in own.layers.iter().flatten() {
            named.push(&own.diffuse);
            named.extend(&own.normal);
        }
    }
    if let Some(own) = &layers.second {
        named.extend([&own.diffuse, &own.normal].into_iter().flatten());
    }
    named.extend(layers.ripples.as_ref().and_then(|own| own.texture.as_ref()));
    if let Some(own) = &layers.water {
        named.extend(&own.flow);
        named.extend(own.detail.iter().flatten().flatten());
    }
    for path in named.into_iter().chain(&own.missing) {
        let path = path.replace('\\', "/");
        let is_neutral = path.contains("/engine/") || base(&path).starts_with("default_");
        if !is_neutral && !found.contains(&path) {
            found.push(path);
        }
    }
    found
}

fn look(own: &Material, model: &Model) -> Look {
    let effect = own.effect.replace('\\', "/");
    let shader = match (stem_of(&effect), own.shader) {
        (name, None) => name,
        (name, Some(number)) if name.is_empty() => format!("ShaderID {number}"),
        (name, Some(number)) => format!("{name} (ShaderID {number})"),
    };
    let bytes = own.diffuse.as_ref().and_then(|own| model.pictures.get(&own.to_lowercase()));
    let level = bytes.and_then(|own| Dds::read(own)?.levels.first().map(|own| [own.0, own.1]));
    let says = [
        (effect.to_lowercase().contains("cloth"), "cloth in the wind"),
        (own.sway.is_some(), "sways in the wind"),
        (own.origin.is_ground, "lies on the ground"),
    ];
    Look {
        name: titles::unescaped(&own.name),
        shader,
        effect,
        textures: textures(own),
        kinds: says.into_iter().filter(|own| own.0).map(|own| own.1).collect(),
        pixels: level,
        covered: None,
        is_on_ground: own.origin.is_ground,
        follow: own.follow,
    }
}

/// How much of the texture and of the space these *triangles* cover.
fn covered(model: &Model, triangles: Range<u32>) -> [f64; 2] {
    let mut found = [0.0; 2];
    for triangle in triangles {
        let corner = |at: u32| {
            let own = model.first_like[(3 * triangle + at) as usize] as usize;
            let from = own * model.each;
            let place = if model.rest.is_empty() {
                &model.numbers[from..from + 3]
            } else {
                &model.rest[3 * own..3 * own + 3]
            };
            let flat = &model.numbers[from + 3..from + 5];
            let of = |own: &[f32], at: usize| own.get(at).copied().map_or(0.0, f64::from);
            [[of(flat, 0), of(flat, 1), 0.0], [0, 1, 2].map(|at| of(place, at))]
        };
        let [a, b, c] = [corner(0), corner(1), corner(2)];
        for which in 0..2 {
            let [u, v] = [b, c].map(|own| [0, 1, 2].map(|at| own[which][at] - a[which][at]));
            let out =
                [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            found[which] += 0.5 * out.iter().map(|own| own * own).sum::<f64>().sqrt();
        }
    }
    found
}

impl Clues {
    /// *materials*: by triangle.
    pub fn new(model: &Model, split: &Split, materials: &[(Range<usize>, u32)]) -> Self {
        let mut looks: Vec<Look> = model.looks.iter().map(|own| look(own, model)).collect();
        // Of each material the first stretch, as in Python: another one can lie on it elsewise.
        for (triangles, material) in materials {
            let look = &mut looks[*material as usize];
            if look.pixels.is_some() && look.covered.is_none() {
                look.covered = Some(covered(model, triangles.start as u32..triangles.end as u32));
            }
        }
        let last = model.runs.iter().map(|own| own.placement + 1).max().unwrap_or(0);
        let placed = (0..last).map(|own| model.placed(own).cloned()).collect();
        let cut = split.piece_of.iter().enumerate();
        let cut = cut.filter_map(|(triangle, piece)| {
            let own = split.stories.get(&(*piece as usize))?;
            let high = |at| place(model, model.first_like[3 * triangle + at])[1];
            Some((triangle as u32, own.at((high(0) + high(1) + high(2)) / 3.0) as u32))
        });
        let stories = cut.collect();
        let shapes = shapes(model, split, materials);
        let (runs, files) = (model.runs.clone(), model.files.clone());
        Self { stories, shapes, ways_back: Vec::new(), runs, placed, looks, files }
    }

    /// Where the joints stand now that something is clicked: a sail or a man is somewhere else in
    /// every picture.
    pub fn stands(&mut self, bones: &[[f32; 16]]) {
        // Most joints of a building stand still.
        let mut last: Option<([f32; 16], Option<Matrix>)> = None;
        let way = |own: &[f32; 16]| match last {
            Some((before, way)) if before == *own => way,
            _ => last.insert((*own, back(&own.map(f64::from)))).1,
        };
        self.ways_back = bones.iter().map(way).collect();
    }

    /// Where the *point* on a triangle that goes with *joint* is before that moves it.
    fn at_rest(&self, point: [f64; 3], joint: usize) -> Option<[f64; 3]> {
        match self.ways_back.get(joint) {
            Some(way) => {
                let [x, y, z, _] = moved(way.as_ref()?, point);
                Some([x, y, z])
            }
            None => (joint == 0).then_some(point),
        }
    }

    fn textures(&self, material: usize) -> &[String] {
        &self.looks[material].textures
    }

    /// How often the object places the model *path*, and its triangles.
    fn uses(&self, path: &str, materials: &[(Range<usize>, u32)]) -> (usize, usize) {
        let mut found: BTreeMap<u32, usize> = BTreeMap::new();
        for run in self.runs.iter().filter(|_| !path.is_empty()) {
            let own = material_at(materials, run.triangles.start as usize);
            if own.is_some_and(|own| self.files[own] == path) {
                *found.entry(run.placement).or_default() += run.triangles.len();
            }
        }
        (found.len(), found.into_values().max().unwrap_or(0))
    }

    /// The runs that the *triangles* are of, each with how many.
    fn runs_of(&self, triangles: &[usize]) -> Vec<(usize, usize)> {
        let mut found: Vec<(usize, usize)> = Vec::new();
        for &own in triangles {
            let at = self.runs.partition_point(|run| run.triangles.end as usize <= own);
            match found.last_mut() {
                Some(last) if last.0 == at => last.1 += 1,
                _ if self.runs.get(at).is_some_and(|run| run.triangles.start as usize <= own) => {
                    found.push((at, 1));
                }
                _ => {}
            }
        }
        found
    }

    /// The entry that places what was clicked, one of these *triangles*; None: that is not sure.
    /// Of several it is the one whose triangle is nearest to *point*.
    fn entry(&self, triangles: &[usize], point: Option<[f64; 3]>) -> Option<&Placed> {
        let mut runs: Vec<usize> = self.runs_of(triangles).into_iter().map(|own| own.0).collect();
        if let Some(point) = point.filter(|_| runs.len() > 1) {
            runs = self.nearest(triangles, point);
        }
        let mut found =
            runs.into_iter().map(|own| self.placed[self.runs[own].placement as usize].as_ref());
        let first = found.next()??;
        found.all(|own| own == Some(first)).then_some(first)
    }

    /// The runs of these *triangles* that come nearest to *point*, if any is near. One without a
    /// shape is of the same entry as all the others here.
    fn nearest(&self, triangles: &[usize], point: [f64; 3]) -> Vec<usize> {
        let (mut found, mut most): (Vec<(f64, usize)>, _) = (Vec::new(), NEAR);
        for &own in triangles {
            let at = self.runs.partition_point(|run| run.triangles.end as usize <= own);
            let begins = self.runs.get(at).map(|run| run.triangles.start as usize);
            let Some(inside) = begins.and_then(|begins| own.checked_sub(begins)) else { continue };
            let shape = self.shapes[at].get(inside);
            let far = shape.map_or(0.0, |own| {
                let corners = own.corners.map(|corner| corner.map(f64::from));
                // What has no size now cannot have been clicked.
                self.at_rest(point, own.joint).map_or(f64::MAX, |point| nearest(point, corners).0)
            });
            if far <= most + SAME {
                most = most.min(far);
                found.push((far, at));
            }
        }
        found.retain(|own| own.0 <= most + SAME);
        found.into_iter().map(|own| own.1).collect()
    }
}

/// The joint that moves a corner most; 0, which never moves: the model has none.
fn strongest(model: &Model, corner: u32) -> usize {
    if model.each != EACH {
        return 0;
    }
    let own = &model.numbers[corner as usize * EACH..][ON_BONES..ON_BONES + 8];
    let (joints, weights) = own.split_at(4);
    let most = (0..4).max_by(|&a, &b| weights[a].total_cmp(&weights[b])).unwrap_or(0);
    joints[most] as usize
}

/// `Clues::shapes`: of the runs with a triangle whose number and material several entries share.
fn shapes(model: &Model, split: &Split, materials: &[(Range<usize>, u32)]) -> Vec<Vec<Shape>> {
    let material = |run: &Run| material_at(materials, run.triangles.start as usize);
    let inside = |run: &Run| run.triangles.start as usize..run.triangles.end as usize;
    // The first placement of each, and whether another entry has some of it too.
    let mut shared: HashMap<(u32, Option<usize>), (u32, bool)> = HashMap::new();
    for run in &model.runs {
        let mut before = None; // most triangles are of the same as the one before
        for triangle in inside(run) {
            let number = split.numbers[triangle];
            if before.replace(number) == Some(number) {
                continue;
            }
            let key = (number, material(run));
            let own = shared.entry(key).or_insert((run.placement, false));
            own.1 |= own.0 != run.placement && model.placed(own.0) != model.placed(run.placement);
        }
    }
    let shape = |run: &Run| {
        let is_shared = |own| shared[&(split.numbers[own], material(run))].1;
        if !inside(run).any(is_shared) {
            return Vec::new();
        }
        // As the file has it, not as it stands when its movement begins (`Model::rest`).
        let corner = |own: usize| -> [f32; 3] {
            let own = &model.numbers[model.first_like[own] as usize * model.each..];
            [own[0], own[1], own[2]]
        };
        let shape = |own| Shape {
            corners: [0, 1, 2].map(|at| corner(3 * own + at)),
            joint: strongest(model, model.first_like[3 * own]),
        };
        inside(run).map(shape).collect()
    };
    model.runs.iter().map(shape).collect()
}

fn material_at(materials: &[(Range<usize>, u32)], triangle: usize) -> Option<usize> {
    let at = materials.partition_point(|own| own.0.end <= triangle);
    materials.get(at).filter(|own| own.0.start <= triangle).map(|own| own.1 as usize)
}

/// *names*, each once, for one line, and all of them to copy.
fn first(label: &'static str, names: impl Iterator<Item = String>) -> Fact {
    let mut known: Vec<String> = Vec::new();
    for name in names.filter(|own| !own.is_empty()) {
        if !known.contains(&name) {
            known.push(name);
        }
    }
    let text = if known.len() <= MOST_NAMES {
        known.join(", ")
    } else {
        format!("{}, mostly {}", known.len(), known[0])
    };
    Fact { label, text, copies: known.join("\n") }
}

/// The line of how large that box is.
fn size(own: &Ends, digits: usize) -> Fact {
    let [wide, high, deep] = [0, 1, 2].map(|at| format!("{:.digits$}", own[at + 3] - own[at]));
    let is_flat = high.parse() == Ok(0.0);
    let high = if is_flat { "flat".into() } else { format!("{high} high") };
    Fact::new("Size", format!("{wide} × {deep}, {high}"))
}

/// All that the card can be about, and who says it.
pub struct About<'a> {
    pub called: &'a Called,
    pub clues: &'a Clues,
    pub materials: &'a [(Range<usize>, u32)],
    pub opened: &'a Opened<'a>,
}

impl About<'_> {
    fn boxed(&self, pieces: &[usize]) -> Option<Ends> {
        around(pieces.iter().map(|&own| &self.opened.split.boxes[own]))
    }

    fn triangles_of(&self, pieces: &[usize]) -> usize {
        pieces.iter().map(|&own| self.called.surface.triangles[own]).sum()
    }

    /// The materials of *pieces*, the one with the most surface first; what only people have on
    /// comes last.
    fn materials(&self, pieces: &[usize]) -> Vec<usize> {
        let is_person = |own: &usize| {
            let areas = &self.called.surface.areas[*own];
            let most = areas.iter().max_by(|one, two| one.1.total_cmp(&two.1));
            most.is_some_and(|own| self.called.is_of_people(own.0 as usize))
        };
        let (people, others): (Vec<usize>, Vec<usize>) =
            pieces.iter().partition(|own| is_person(own));
        let mut found = self.called.surfaces(&others);
        found.extend(self.called.surfaces(&people));
        let mut seen = HashSet::new();
        found.retain(|own| seen.insert(*own));
        found
    }

    /// The lines about a part as a whole.
    fn facts(&self, pieces: &[usize]) -> Vec<Fact> {
        let split = self.opened.split;
        let numbers = self.called.surfaces(pieces);
        let looks = || numbers.iter().map(|&own| &self.clues.looks[own]);
        let mut found = Vec::new();
        if let (Some(own), Some(whole)) = (self.boxed(pieces), around(&split.boxes)) {
            found.push(size(&own, 1));
            let bottom = own[1] - (whole[4] - rise(&whole)); // not from a deep foundation
            if bottom > ON_THE_GROUND {
                found.push(Fact::new("Starts at", format!("{bottom:.1} above the ground")));
            }
        }
        let triangles = thousands(self.triangles_of(pieces));
        let many =
            if pieces.len() > 1 { format!(" in {} pieces", pieces.len()) } else { "".into() };
        found.push(Fact::new("Triangles", triangles + &many));
        found.push(first(
            "Materials",
            numbers.iter().map(|&own| {
                let raw = &self.clues.looks[own].name;
                if raw.is_empty() { self.called.name(own).to_owned() } else { raw.clone() }
            }),
        ));
        found.push(first(
            "Textures",
            looks().map(|own| own.textures.first().map(|own| stem_of(own)).unwrap_or_default()),
        ));
        let mut also: Vec<&str> = looks().flat_map(|own| own.kinds.iter().copied()).collect();
        let mut seen = HashSet::new();
        also.retain(|own| seen.insert(*own));
        found.push(Fact::new("Also", also.join(", ")));
        found.retain(|own| !own.text.is_empty());
        found
    }

    /// Tells a floor of the game's own meshes from one that only this view made.
    fn origin(&self, pieces: &[usize]) -> Fact {
        let mut made = self.opened.split.stories.values().flat_map(|own| &own.pieces);
        let is_cut = made.any(|own| pieces.contains(own));
        let own = if is_cut {
            "cut by this view, one mesh in the game"
        } else {
            "as in the game, not cut"
        };
        Fact::new("Walls", own.into())
    }

    /// The triangles that a piece or small thing with *material* is drawn with; None: of all.
    fn drawn(&self, number: usize, material: Option<usize>) -> Vec<usize> {
        let split: &Split = self.opened.split;
        let own = drawn_with(split, number);
        let numbers = split.numbers.iter().enumerate().filter(|one| *one.1 as usize == own);
        let has = |own: &usize| {
            material.is_none_or(|own_one| material_at(self.materials, *own) == Some(own_one))
        };
        numbers.map(|own| own.0).filter(has).collect()
    }

    /// How many triangles of *material* a mesh has on *pieces*, which it may be placed on more
    /// than once.
    fn triangles_with(&self, material: usize, pieces: &[usize]) -> usize {
        let wanted: HashSet<usize> = pieces.iter().copied().collect();
        let split = self.opened.split;
        let own = split.piece_of.iter().enumerate();
        let stories = &self.clues.stories;
        let own = own.filter(|(triangle, piece)| {
            let story = split
                .stories
                .get(&(**piece as usize))
                .and_then(|_| stories.binary_search_by_key(&(*triangle as u32), |own| own.0).ok());
            wanted.contains(&story.map_or(**piece as usize, |own| stories[own].1 as usize))
        });
        let own = own.map(|own| own.0);
        let own: Vec<usize> =
            own.filter(|&own| material_at(self.materials, own) == Some(material)).collect();
        let mut found: BTreeMap<u32, usize> = BTreeMap::new();
        for (run, count) in self.clues.runs_of(&own) {
            *found.entry(self.clues.runs[run].placement).or_default() += count;
        }
        found.into_values().max().unwrap_or(0)
    }

    /// What the card says about the part or unit *key*. *piece*: the one of its pieces that is
    /// meant. *title*: what a key is called.
    pub fn tells(
        &self,
        key: Key,
        piece: Option<usize>,
        click: Option<Click>,
        mut title: impl FnMut(Key) -> String,
    ) -> Piece {
        let plan = self.opened.plan;
        let floor = plan.pieces_of(key);
        let pieces = piece.map_or_else(|| floor.clone(), |own| vec![own]);
        let has_walls = key.1.is_some() && plan.is_by_floor();
        let walls = has_walls.then(|| self.origin(&pieces));
        let is_inside = key.1.is_some() && plan.group.units.len() > 1;
        let own = title(key);
        let within = if is_inside { title((key.0, None)) } else { String::new() };
        let places = [own.clone(), within.clone()];
        let on = |own: &str, places: &[&str]| words::on(own, places);
        let both = [places[0].as_str(), places[1].as_str()];
        let mut found = Piece { title: own, within, ..Piece::default() };
        if let Some(piece) = piece {
            found.title = self.called.title_of_piece(piece, &floor);
            found.within = on(&found.title, &both);
        }
        let Some(click) = click else {
            found.file = self.called.file_of(&pieces).into();
            found.measures = walls.into_iter().collect();
            if let Some(raw) = self.called.mesh(&pieces) {
                found.measures.push(Fact::new("Mesh", raw.to_owned()));
            }
            found.facts = self.facts(&pieces);
            for material in self.materials(&pieces) {
                let own = self.clues.textures(material).first();
                found.textures.extend(own.filter(|own| !found.textures.contains(own)).cloned());
            }
            return self.whose(found);
        };
        self.tells_clicked(&mut found, click, (&pieces, &both), walls);
        self.whose(found)
    }

    /// The very thing under the mouse: a barrel, or one surface of a floor.
    fn tells_clicked(
        &self,
        found: &mut Piece,
        click: Click,
        (pieces, places): (&[usize], &[&str]),
        mut walls: Option<Fact>,
    ) {
        let (called, material) = (self.called, click.material);
        let split = self.opened.split;
        let is_alone = !called.several_files(pieces);
        let mut here = if is_alone { self.triangles_of(pieces) } else { 0 };
        let mut own = if here > 0 { self.boxed(pieces) } else { None };
        let file = called.file(material);
        let thing =
            click.number.checked_sub(split.boxes.len()).and_then(|own| split.things.get(own));
        if let Some(thing) = thing {
            let floor = [thing.piece];
            found.title = called.title_on(material, &floor, click.number, split);
            found.within = words::on(&found.title, places);
            (walls, here, own) = (None, thing.triangles.len(), Some(thing.room));
        } else {
            if let Some(title) = called.mesh_title(&[click.number]) {
                found.title = title.to_owned();
                found.within = words::on(&found.title, places);
            } else if !file.is_empty() && file != called.file_of(pieces) {
                found.title = called.title_of_file(file);
                found.within = words::on(&found.title, places);
            }
            let surface = called.title_of_surface(material, pieces, &found.title);
            if !surface.is_empty() && called.mesh_title(&[click.number]).is_none() {
                (here, own) = (self.triangles_with(material, pieces), None);
                let mut all = places.to_vec();
                if !called.is_object(&found.title) {
                    all.insert(0, &found.title);
                }
                found.within = words::on("", &all);
                found.title = surface;
            }
        }
        found.measures.extend(own.map(|own| size(&own, 2)));
        found.measures.extend(walls);
        if let Some(raw) = called.mesh(&[thing.map_or(click.number, |own| own.piece)]) {
            found.measures.push(Fact::new("Mesh", raw.to_owned()));
        }
        let look = &self.clues.looks[material];
        found.textures.clone_from(&look.textures);
        let path = self.clues.files[material].clone();
        let (times, triangles) = self.clues.uses(&path, self.materials);
        let count = match triangles {
            0 => String::new(),
            all if 0 < here && here < all => {
                format!("{} of the model's {}", thousands(here), thousands(all))
            }
            all => thousands(all),
        };
        let drawn = self.drawn(click.number, Some(material));
        let sharp = look.pixels.zip(look.covered).and_then(|([wide, high], [flat, space])| {
            let pixels = f64::from(wide) * f64::from(high);
            (flat > 1e-12 && space > 1e-12).then(|| (flat * pixels / space).sqrt())
        });
        found.clicked = Some(Surface {
            placed: self.clues.entry(&drawn, click.point).cloned(),
            path,
            times,
            triangles: count,
            material: look.name.clone(),
            shader: look.shader.clone(),
            effect: look.effect.clone(),
            pixels: look.pixels,
            sharp,
            is_on_ground: look.is_on_ground,
            follow: look.follow,
        });
    }

    /// What it is part of, or the object where that says no more than the title does: "heavy_06"
    /// alone tells little.
    fn whose(&self, mut own: Piece) -> Piece {
        let name = self.called.object.name();
        let says_nothing = own.within.is_empty() || own.title.contains(&own.within);
        if !name.is_empty() && name != own.title && says_nothing {
            own.within = format!("part of {name}");
        }
        own
    }
}

/// How the .cfg calls the list and the kind of such an entry.
pub fn section(kind: Kind, is_contained: bool) -> (&'static str, &'static str) {
    match kind {
        Kind::Model => ("models", "MODEL"),
        Kind::Cloth => ("clothes", "CLOTH"),
        Kind::Decal => ("decals", "DECAL"),
        Kind::Prop if is_contained => ("props", "PROP"),
        Kind::Prop => ("files", "FILE"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_names_are_one_line() {
        let names = |own: &[&str]| own.iter().map(|own| (*own).to_string()).collect::<Vec<_>>();
        let own = first("Materials", names(&["wall", "", "roof", "wall"]).into_iter());
        assert_eq!((own.text.as_str(), own.copies.as_str()), ("wall, roof", "wall\nroof"));
        let own = first("Materials", names(&["wall", "roof", "door"]).into_iter());
        assert_eq!(own.text, "3, mostly wall");
        assert_eq!(size(&[0.0, 0.0, 0.0, 2.0, 0.01, 3.0], 1).text, "2.0 × 3.0, flat");
        assert_eq!(size(&[0.0, 0.0, 0.0, 2.0, 0.01, 3.0], 2).text, "2.00 × 3.00, 0.01 high");
    }

    #[test]
    fn of_two_entries_the_nearer_one_is_meant() {
        let run = |own: u32| Run {
            triangles: own..own + 1,
            part: 0,
            placement: own,
            swaying: 0,
            copied: false,
            paving: false,
        };
        let on = |x: f32, joint| {
            let corners = [[x, 0.0, 0.0], [x + 1.0, 0.0, 0.0], [x, 1.0, 0.0]];
            vec![Shape { corners, joint }]
        };
        let at = |x: f32| on(x, 0);
        let mut clues = Clues {
            runs: vec![run(0), run(1)],
            placed: Vec::new(),
            looks: Vec::new(),
            files: Vec::new(),
            stories: Vec::new(),
            shapes: vec![at(0.0), at(5.0)],
            ways_back: Vec::new(),
        };
        assert_eq!(clues.nearest(&[0, 1], [5.1, 0.1, 0.0]), [1]);
        assert_eq!(clues.nearest(&[0, 1], [3.0, 0.1, 0.0]), [] as [usize; 0]);
        // Two that lie on each other: both.
        clues.shapes[1] = at(0.0);
        assert_eq!(clues.nearest(&[0, 1], [0.1, 0.1, 0.0]), [0, 1]);
        // The second one goes with a joint that has moved it away, and then with one that hides it.
        let mut bone = [0.0_f32; 16];
        (bone[0], bone[5], bone[10], bone[15]) = (1.0, 1.0, 1.0, 1.0);
        let still = bone;
        bone[12] = 7.0;
        clues.shapes[1] = on(0.0, 1);
        clues.stands(&[still, bone]);
        assert_eq!(clues.nearest(&[0, 1], [0.1, 0.1, 0.0]), [0]);
        assert_eq!(clues.nearest(&[0, 1], [7.1, 0.1, 0.0]), [1]);
        clues.stands(&[still, [0.0; 16]]);
        assert_eq!(clues.nearest(&[0, 1], [0.1, 0.1, 0.0]), [0]);
    }

    /// ANNO_CLICKED: a line for each object, the folder of the game, a tab, the .cfg. Points on moving
    /// triangles that several entries share, where the card draws them at some time: is it the right
    /// entry that the card names?
    #[test]
    #[ignore]
    fn a_moving_part_is_told_from_its_twins() {
        let list = std::fs::read_to_string(std::env::var("ANNO_CLICKED").unwrap()).unwrap();
        let mut shelf = None;
        for (folder, file) in list.lines().filter_map(|own| own.split_once('\t')) {
            if shelf.as_ref().is_none_or(|own: &(&str, _)| own.0 != folder) {
                shelf = Some((folder, crate::shelf::Shelf::read(Path::new(folder)).unwrap()));
            }
            let Ok(mut model) = shelf.as_ref().unwrap().1.model(file, Default::default()) else {
                println!("{file}: it cannot be opened");
                continue;
            };
            let split = crate::pieces::Pieces::new(&mut model).unwrap();
            let (materials, _, mut clues) = super::super::beside::covers(&model, &split);
            let split = &split.split;
            let Some(living) = &model.living else {
                println!("{file}: nothing moves");
                continue;
            };
            // Where the card draws the middle of a triangle.
            let drawn = |triangle: usize, bones: &[[f32; 16]]| {
                let mut middle = [0.0; 3];
                for at in 0..3 {
                    let own = model.first_like[3 * triangle + at] as usize * model.each;
                    let own = &model.numbers[own..][..model.each];
                    let (joints, weights) = own[ON_BONES..ON_BONES + 8].split_at(4);
                    for (joint, weight) in joints.iter().zip(weights) {
                        let point = [own[0], own[1], own[2]].map(f64::from);
                        let there = moved(&bones[*joint as usize].map(f64::from), point);
                        for (sum, own) in middle.iter_mut().zip(there) {
                            *sum += own * f64::from(*weight) / 3.0;
                        }
                    }
                }
                middle
            };
            let mut shared = Vec::new();
            for (run, shape) in clues.runs.iter().zip(&clues.shapes) {
                let first = run.triangles.start as usize;
                let moving = shape.iter().enumerate().filter(|own| own.1.joint > 0);
                shared.extend(moving.map(|own| (first + own.0, run.placement)));
            }
            let (mut right, mut none, mut wrong, mut hidden) = (0, 0, 0, 0);
            let mut by_key: HashMap<(u32, Option<usize>), Vec<usize>> = HashMap::new();
            for (own, &number) in split.numbers.iter().enumerate() {
                let key = (number, material_at(&materials, own));
                by_key.entry(key).or_default().push(own);
            }
            for (at, &(triangle, placement)) in
                shared.iter().step_by((shared.len() / 600).max(1)).enumerate()
            {
                let bones = living.bones(0.37 * at as f64);
                let at = clues.runs.partition_point(|own| own.triangles.end as usize <= triangle);
                let bone =
                    clues.shapes[at][triangle - clues.runs[at].triangles.start as usize].joint;
                if bones[bone][..11].iter().all(|own| *own == 0.0) {
                    hidden += 1; // what has no size now cannot be clicked
                    continue;
                }
                clues.stands(&bones);
                let key = (split.numbers[triangle], material_at(&materials, triangle));
                let found = clues.entry(&by_key[&key], Some(drawn(triangle, &bones)));
                match (found, model.placed(placement)) {
                    (Some(own), Some(meant)) if own == meant => right += 1,
                    (None, _) => none += 1,
                    _ => wrong += 1,
                }
            }
            println!(
                "{file}: {} such triangles; of the points {right} right, {none} without an entry, \
                 {wrong} wrong, {hidden} not to be seen then",
                shared.len()
            );
        }
    }
}
