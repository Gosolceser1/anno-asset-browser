//! The names beside the open model with their lines, and what is under the mouse: `PartLabels` of
//! app/exploded_labels.py. crowd's labels.rs finds the places.
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use anno_crowd::boxes::Ends;
use anno_crowd::cutting::room::around as room_around;
use anno_crowd::cutting::split::{self, Split};
use anno_crowd::labels::{Frame, Labels, Nameable};
use anno_crowd::motion::alone::Place;
use anno_crowd::motion::named::{Key, Opened};
use anno_crowd::opening::plan::Plan;
use anno_crowd::opening::spread::at;
use anno_crowd::surface::Surface;
use anno_files::game::Which;
use anno_render::gl::Gl;
use anno_render::matrix::{Matrix, moved, times};

use super::called::{Called, Object};
use super::clicked::{About, Click, Clues, Piece};
use super::rows::{Row, Rows, key_of, numbers, triangles};
use super::tags::{Tag, Tags};
use super::{Look, Told, told};
use crate::desk::look::THEMES;
use crate::ifo_lines::Colored;
use crate::model::Model;
use crate::pieces::Pieces;
use crate::slicing::Shape;

/// From where a part was to where it is: these lines stay behind.
const WAY: [f32; 3] = [0.24, 0.35, 0.49];
/// The lines to the names, unlike those between the parts.
const NAME: [f32; 3] = [0.62, 0.64, 0.66];
/// Pixels between the model and the names, and between those and the edge of the picture.
const AWAY: i32 = 28;
const EDGE: i32 = 8;
/// Pixels between a small thing and its name above it.
const ABOVE: f64 = 6.0;

/// What the names depend on until something moves.
#[derive(PartialEq)]
struct Depends {
    keys: Vec<Key>,
    thing: Option<usize>,
    marked: [Option<Key>; 2],
    changes: u32,
    plan: *const Plan,
}

pub struct Beside {
    called: Called,
    /// The numbers of the materials, by triangle.
    materials: Materials,
    pub clues: Clues,
    path: String,
    which: Option<Which>,
    reaches: Vec<Ends>,
    labels: Labels,
    tags: Option<Tags>,
    told: Option<Arc<Told>>,
    /// How often the names or their look were told anew.
    changes: u32,
    plan: Option<Rc<Plan>>,
    group: u32,
    /// The titles of that plan.
    titles: HashMap<Key, String>,
    depends: Option<Depends>,
    items: Vec<(Key, String)>,
    /// The part or floor that was clicked.
    pub marked: Option<Key>,
    /// The one that the mouse is over.
    pub under: Option<Key>,
    /// Which of the items are named in this picture, and where.
    now: Vec<(usize, [f64; 2])>,
    /// The small things that are named right above them, and of which material each is there;
    /// None: what most of it is of.
    pub small: Vec<(usize, Option<usize>)>,
    near: Vec<(String, [f64; 2])>,
    lines: Vec<Colored>,
    /// The names are on their way to another place.
    pub moves: bool,
}

/// Whether the name of *key* is that of *other*, or of what it is in.
fn is_same(key: Key, other: Key) -> bool {
    key.0 == other.0 && (key.1 == other.1 || key.1.is_none() || other.1.is_none())
}

/// The number of the material of each of these triangles.
type Materials = Vec<(Range<usize>, u32)>;

/// What the pieces are covered with. That looks at every triangle.
pub fn covers(model: &Model, pieces: &Pieces) -> (Materials, Surface, Clues) {
    let materials: Materials = model
        .blocks
        .iter()
        .filter(|own| !own.corners.is_empty()) // `material_at` needs them in their order
        .map(|own| {
            (own.corners.start as usize / 3..own.corners.end as usize / 3, own.material as u32)
        })
        .collect();
    let (numbers, each) =
        if model.rest.is_empty() { (&model.numbers, model.each) } else { (&model.rest, 3) };
    let cut = split::Model {
        numbers,
        each,
        corners: &model.first_like,
        runs: &model.runs,
        crowd: &[],
        cutouts: &[],
    };
    let whole = room_around(&pieces.split.boxes).unwrap_or_default();
    let surface = Surface::of(&cut, &pieces.split, &materials, &whole);
    let clues = Clues::new(model, &pieces.split, &materials);
    (materials, surface, clues)
}

impl Beside {
    pub fn new(
        model: &Model,
        pieces: &Pieces,
        (materials, surface, clues): (Materials, Surface, Clues),
    ) -> Self {
        let object = Object::new(&model.path, "", &[]);
        let mut called = Called::new(&model.looks, &model.files, surface, object);
        called.index_meshes(model, &pieces.split);
        let path = model.path.replace('\\', "/").to_lowercase();
        // What is no building has no ground under it.
        called.on_land = !path.contains("/graphics/") || path.contains("/buildings/");
        Self {
            called,
            materials,
            clues,
            path: model.path.clone(),
            which: model.which,
            reaches: pieces.split.reaches(),
            labels: Labels::default(),
            tags: None,
            told: None,
            changes: 0,
            plan: None,
            group: 0,
            titles: HashMap::new(),
            depends: None,
            items: Vec::new(),
            marked: None,
            under: None,
            now: Vec::new(),
            small: Vec::new(),
            near: Vec::new(),
            lines: Vec::new(),
            moves: false,
        }
    }

    /// Take what the window told since the last picture; false: it told nothing yet.
    fn hears(&mut self) -> bool {
        let told = told();
        let is_new = match (&told, &self.told) {
            (Some(now), Some(before)) => !Arc::ptr_eq(now, before),
            (now, before) => now.is_some() != before.is_some(),
        };
        if let Some(own) = told.as_ref().filter(|_| is_new) {
            let (is_own, look) = (own.file == self.path, own.look);
            let was_own = self.told.as_ref().map(|own| (own.name.as_str(), own.others.as_slice()));
            let is_named = is_own && was_own != Some((own.name.as_str(), own.others.as_slice()));
            if is_named {
                self.called.object = Object::new(&self.path, &own.name, &own.others);
                self.titles.clear();
            }
            let has_look = self.tags.as_ref().is_some_and(|own| own.look() == look);
            if !has_look {
                self.tags = Some(Tags::new(look));
            }
            self.changes += u32::from(is_named || !has_look);
        }
        if self.called.people.is_none()
            && let Some(people) = self.which.and_then(super::homes)
        {
            self.called.people = Some(people);
            self.titles.clear();
            self.changes += 1;
        }
        self.told = told;
        self.tags.is_some()
    }

    /// The material that most of the triangles of a small *thing* have.
    fn material_of(&self, split: &Split, thing: usize) -> Option<usize> {
        let own = split.things.get(thing.checked_sub(split.boxes.len())?)?;
        let mut found: Vec<(u32, usize)> = Vec::new();
        for &triangle in triangles(split, own) {
            let block = self.materials.iter().find(|own| own.0.contains(&(triangle as usize)))?;
            match found.iter_mut().find(|own| own.0 == block.1) {
                Some(own) => own.1 += 1,
                None => found.push((block.1, 1)),
            }
        }
        let most = found.iter().map(|own| own.1).max()?;
        found.iter().find(|own| own.1 == most).map(|own| own.0 as usize)
    }

    /// The materials of what has one of those *numbers*, those of pieces or small things.
    pub fn materials_with(&self, split: &Split, numbers: &HashSet<usize>) -> Vec<usize> {
        let is_one = |at: usize| numbers.contains(&(split.numbers[at] as usize));
        let own = self.materials.iter().filter(|own| own.0.clone().any(is_one));
        let mut found: Vec<usize> = own.map(|own| own.1 as usize).collect();
        found.sort_unstable();
        found.dedup();
        found
    }

    /// What the part or unit *key*, or the *thing* that is alone, is called.
    fn title(&mut self, opened: &Opened, key: Key, thing: Option<usize>) -> String {
        if let Some(thing) = thing {
            let material = self.material_of(opened.split, thing);
            let pieces = opened.plan.pieces_of((key.0, None));
            return material
                .map(|own| self.called.title_on(own, &pieces, thing, opened.split))
                .unwrap_or_default();
        }
        let called = &self.called;
        let title = || called.title(opened.split, opened.plan, key);
        self.titles.entry(key).or_insert_with(title).clone()
    }

    fn goes_along(&mut self, plan: &Rc<Plan>) {
        if !self.plan.as_ref().is_some_and(|own| Rc::ptr_eq(own, plan)) {
            self.plan = Some(plan.clone());
            self.group += 1;
            self.titles.clear();
            (self.marked, self.under) = (None, None);
        }
    }

    /// What is alone in the *opened* model is called so.
    pub fn alone(&mut self, opened: &Opened, plan: &Rc<Plan>) -> Option<String> {
        self.goes_along(plan);
        self.hears();
        let own = opened.alone.now?;
        if own.thing.is_none()
            && let Some(piece) = own.piece
        {
            return Some(
                self.called.title_of_piece(piece, &opened.plan.pieces_of((own.part, own.unit))),
            );
        }
        Some(self.title(opened, (own.part, own.unit), own.thing))
    }

    /// What the card is about: what was clicked, else what is alone. None: the whole object.
    pub fn piece(
        &mut self,
        opened: &Opened,
        plan: &Rc<Plan>,
        click: Option<(Key, Click)>,
        row: Option<Place>,
    ) -> Option<Piece> {
        self.goes_along(plan);
        self.hears();
        let click = match row.and_then(|own| Some((own, own.thing?))) {
            Some((own, number)) => {
                let material = self.material_of(opened.split, number)?;
                Some(((own.part, own.unit), Click { number, material, point: None }))
            }
            None => click.filter(|_| row.is_none()),
        };
        let (key, piece) = match (click, row.or(opened.alone.now)) {
            (Some((key, own)), _) => {
                let is_piece = own.number < opened.split.boxes.len();
                let own = opened.motion.afloat(opened.split, own.number);
                (key, own.filter(|_| is_piece))
            }
            (None, own) => own.map(|own| ((own.part, own.unit), own.piece))?,
        };
        let (called, clues, materials) = (&self.called, &self.clues, self.materials.as_slice());
        let own = About { called, clues, materials, opened };
        let title = |key| called.title(opened.split, opened.plan, key);
        Some(own.tells(key, piece, click.map(|own| own.1), title))
    }

    /// All rows of the parts tree.
    pub fn rows(&mut self, split: &Split, plan: &Rc<Plan>) -> Vec<Row> {
        self.goes_along(plan);
        self.hears();
        let material_of = &|own| self.material_of(split, own);
        Rows { called: &self.called, split, plan, material_of }.all()
    }

    /// The material that most of *place* is of.
    pub fn material_in(&self, split: &Split, plan: &Plan, place: Place) -> Option<usize> {
        match place.thing {
            Some(own) => self.material_of(split, own),
            None => self.called.surfaces(&numbers(plan, place)).first().copied(),
        }
    }

    /// All materials of that *place*, what covers the most first.
    pub fn materials_in(&self, split: &Split, plan: &Plan, place: Place) -> Vec<usize> {
        match place.thing {
            Some(own) => self.material_of(split, own).into_iter().collect(),
            None => self.called.surfaces(&numbers(plan, place)),
        }
    }

    /// How often what it says of the names has changed.
    pub fn changes(&self) -> u32 {
        self.changes
    }

    /// Of each item the four boxes that `Labels::arranges` asks for, where they do not follow from
    /// the pieces alone: a thing is by itself, or something is cut away.
    fn boxes(
        &self,
        opened: &Opened,
        goal: &[[f64; 3]],
        thing: Option<usize>,
        cut: Option<&Shape>,
    ) -> Vec<[Option<Ends>; 4]> {
        if thing.is_none() && cut.is_none() {
            return Vec::new();
        }
        let left = |own: Option<Ends>| cut.map_or(own, |cut| cut.box_left(own?));
        let boxes = |&(key, _): &(Key, String)| {
            if let Some(thing) = thing {
                let own = opened.thing_box(thing);
                return [left(own), left(own), own, own];
            }
            let lies = opened.box_of(key, goal);
            let pieces = opened.plan.staying(&opened.plan.pieces_of(key));
            let reach: Vec<Ends> =
                pieces.iter().map(|&own| at(&self.reaches[own], goal[own])).collect();
            let now = opened.box_of(key, &opened.motion.offsets);
            [left(now), left(lies), lies, room_around(&reach)]
        };
        self.items.iter().map(boxes).collect()
    }

    /// Find the names of the next picture and their places. What is *cut* away has none.
    pub fn arranges(
        &mut self,
        opened: &Opened,
        plan: &Rc<Plan>,
        (projection, view): ([f64; 16], [f64; 16]),
        (size, now): ([f64; 2], f64),
        cut: Option<&Shape>,
    ) {
        self.goes_along(plan);
        if !self.hears() {
            return self.leaves();
        }
        let thing = opened.alone.now.and_then(|own| own.thing);
        let depends = Depends {
            keys: opened.keys(),
            thing,
            marked: [self.under, self.marked],
            changes: self.changes,
            plan: Rc::as_ptr(plan),
        };
        if self.depends.as_ref() != Some(&depends) {
            self.finds(opened, &depends);
            self.depends = Some(depends);
        }
        let taken = self.told.as_ref().map_or([0; 2], |own| own.taken).map(f64::from);
        let frame = Frame { projection, view, size, taken, now };
        let goal = opened.motion.goal();
        let ways = (opened.motion.offsets.as_slice(), goal.as_slice());
        let boxes = self.boxes(opened, &goal, thing, cut);
        self.near.clear();
        if thing.is_none() {
            self.names_near(opened, &times(&projection, &view), size);
        }
        let Some((names, moves)) = self.labels.arranges(&frame, ways, (&boxes, thing.is_some()))
        else {
            return self.leaves();
        };
        self.moves = moves;
        self.now = names.iter().map(|own| (own.item as usize, own.place)).collect();
        let point = |own: [f64; 3]| own.map(|own| own as f32);
        let ends = names.iter().flat_map(|own| [point(own.from), point(own.to)]).collect();
        let mut named: Vec<Key> = self.now.iter().map(|own| self.items[own.0].0).collect();
        named.extend([self.under, self.marked].into_iter().flatten());
        let ways = opened.guides(&named).into_iter().flatten().map(point).collect();
        self.lines = vec![(WAY, ways), (NAME, ends)];
    }

    /// The names of the `small` things go right above them.
    fn names_near(&mut self, opened: &Opened, seen: &Matrix, [width, height]: [f64; 2]) {
        for (thing, material) in self.small.clone() {
            let Some(room) = opened.thing_box(thing) else { continue };
            let Some(Place { part, .. }) = key_of(opened.split, opened.plan, thing) else {
                continue;
            };
            let Some(own) = material.or_else(|| self.material_of(opened.split, thing)) else {
                continue;
            };
            let text = self.called.title_on(
                own,
                &opened.plan.pieces_of((part, None)),
                thing,
                opened.split,
            );
            let Some(tags) = self.tags.as_ref().filter(|_| !text.is_empty()) else { continue };
            let place = |point| {
                let [x, y, _, w] = moved(seen, point);
                (w > 0.0).then_some([0.5 * (1.0 + x / w) * width, 0.5 * (1.0 - y / w) * height])
            };
            let corner = |at: usize| [0, 1, 2].map(|axis| room[axis + 3 * (at >> axis & 1)]);
            let corners: Option<Vec<_>> = (0..8).map(|at| place(corner(at))).collect();
            let middle = place([0, 1, 2].map(|axis| 0.5 * (room[axis] + room[axis + 3])));
            let (Some(corners), Some([across, _])) = (corners, middle) else { continue };
            let top = corners.iter().map(|own| own[1]).fold(f64::INFINITY, f64::min);
            let [wide, high] = tags.size(&text).map(f64::from);
            let left = (across - 0.5 * wide).min(width - wide).max(0.0).round();
            let above = (top - high - ABOVE).min(height - high).max(0.0).round();
            self.near.push((text, [left, above]));
        }
    }

    /// What can have a name, told to the layout.
    fn finds(&mut self, opened: &Opened, depends: &Depends) {
        self.items.clear();
        let (mut numbers, mut told) = (HashMap::new(), Vec::new());
        for &key in &depends.keys {
            let text = self.title(opened, key, depends.thing);
            let next = numbers.len() as u32;
            let number = (!text.is_empty()).then(|| *numbers.entry(text.clone()).or_insert(next));
            let size = self.tags.as_ref().map_or([0; 2], |own| own.size(&text));
            told.push(Nameable {
                key,
                size: size.map(f64::from),
                text: number,
                land: self.called.land_of(opened.split, opened.plan, key.0),
                is_first: depends.marked.contains(&Some(key)),
                always: depends.marked.iter().flatten().any(|&own| is_same(key, own)),
            });
            self.items.push((key, text));
        }
        let places = (self.reaches.as_slice(), self.called.surface.places.as_slice());
        self.labels.tells(opened, &told, places, self.group);
    }

    /// The model is closed, or nobody wants names.
    pub fn leaves(&mut self) {
        self.now.clear();
        self.near.clear();
        self.lines.clear();
        self.moves = false;
    }

    /// The part or floor whose name is at that place of the picture.
    pub fn at(&self, [x, y]: [i32; 2]) -> Option<Key> {
        let tags = self.tags.as_ref()?;
        let is_there = |own: &&(usize, [f64; 2])| {
            let ([left, top], size) = (own.1, tags.size(&self.items[own.0].1).map(f64::from));
            let (x, y) = (f64::from(x), f64::from(y));
            left <= x && x < left + size[0] && top <= y && y < top + size[1]
        };
        self.now.iter().find(is_there).map(|own| self.items[own.0].0)
    }

    /// How many pixels the card takes on the left, and the names on the right.
    pub fn room(&self) -> [f64; 2] {
        let Some(tags) = &self.tags else { return [0.0; 2] };
        let named = self.items.iter().filter(|own| !own.1.is_empty());
        let widest = named.map(|own| tags.size(&own.1)[0]).max().unwrap_or(0);
        let taken = self.told.as_ref().map_or(0, |own| own.taken[0]);
        [taken, AWAY + EDGE + widest].map(f64::from)
    }

    pub fn lines(&self) -> &[Colored] {
        &self.lines
    }

    pub fn draw(&mut self, gl: &Gl, size: [i32; 2]) -> Result<(), String> {
        let Some(tags) =
            self.tags.as_mut().filter(|_| !(self.now.is_empty() && self.near.is_empty()))
        else {
            return Ok(());
        };
        let marked = [self.under, self.marked];
        let tag = |&(item, place): &(usize, [f64; 2])| {
            let (key, text) = &self.items[item];
            let is_marked = marked.iter().flatten().any(|&own| is_same(*key, own));
            Tag { text, place, is_marked }
        };
        let near = self.near.iter().map(|own| Tag { text: &own.0, place: own.1, is_marked: true });
        let own: Vec<Tag> = self.now.iter().map(tag).chain(near).collect();
        tags.draw(gl, &own, size)
    }

    /// For a check without a window: what that would tell of an object called so.
    pub fn plain(&self, name: String) -> Told {
        let own = &THEMES[0];
        let (usual, marked) = ([own.soft, own.bar], [own.text, own.back]);
        let look = Look { dpi: 96, is_larger: false, usual, marked };
        Told { file: self.path.clone(), name, others: Vec::new(), look, taken: [0; 2] }
    }

    /// For the same: each name with its place.
    pub fn said(&self) -> impl Iterator<Item = (Key, &str, [f64; 2])> {
        self.now
            .iter()
            .map(|&(item, place)| (self.items[item].0, self.items[item].1.as_str(), place))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "needs both installed games in ANNO_GAMES"]
    fn portrait_mesh_names_in_tree() {
        let mut seen = [false; 2];
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = crate::shelf::Shelf::read(folder.as_ref()).unwrap();
            let file = match shelf.game.which {
                Which::Anno1800 => {
                    seen[0] = true;
                    "data/graphics/portraits/narrative/advisor_01/advisor_01.cfg"
                }
                Which::Anno117 => {
                    seen[1] = true;
                    concat!(
                        "data/base/graphics/portrait/narrative/advisor_ben_baalion/",
                        "advisor_ben_baalion_sick_01.cfg"
                    )
                }
            };
            let mut model = shelf.model(file, Default::default()).unwrap();
            let pieces = Pieces::new(&mut model).unwrap();
            assert_eq!(model.records.len(), model.record_names.len());
            let mut beside = Beside::new(&model, &pieces, covers(&model, &pieces));
            let plan = Rc::new(Plan::new(
                &pieces.split,
                anno_crowd::opening::spread::Direction::Outward,
                [1., 0., 0.],
            ));
            let rows = beside.rows(&pieces.split, &plan);
            let motion = anno_crowd::motion::Motion::closed(&pieces.split);
            let alone = anno_crowd::motion::alone::Alone::default();
            let opened =
                Opened { split: &pieces.split, plan: &plan, motion: &motion, alone: &alone };
            let mut unique = HashSet::new();
            for row in &rows {
                println!("{file} {:?} {}", row.key, row.text);
                assert!(unique.insert(&row.text));
                let card = beside.piece(&opened, &plan, None, Some(row.key)).unwrap();
                assert_eq!(card.title, row.text);
                if shelf.game.which == Which::Anno117 {
                    let raw = &model.record_names[row.key.part];
                    assert!(
                        card.measures
                            .iter()
                            .any(|fact| fact.label == "Mesh" && fact.copies == *raw)
                    );
                }
                if row.key.thing.is_some() {
                    assert!(row.text.starts_with("Detail "));
                }
            }
            if shelf.game.which == Which::Anno117 {
                assert_eq!(rows.len(), 14);
                assert!(rows.iter().any(|row| row.text == "Head 01"));
                for (at, raw) in model.record_names.iter().enumerate() {
                    assert_eq!(beside.called.mesh(&[at]), Some(raw.as_str()));
                }
            }
        }
        assert_eq!(seen, [true, true]);
    }
}
