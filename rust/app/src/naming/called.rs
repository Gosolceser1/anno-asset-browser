//! The names of the parts, floors, pieces and small things of a model: `Names` and the texts of
//! app/exploded_labels.py, and `each_its_own` of app/floor_order.py.
use std::sync::Arc;

use anno_crowd::cutting::split::Split;
use anno_crowd::motion::named::Key;
use anno_crowd::opening::plan::Plan;
use anno_crowd::surface::Surface;
use anno_files::material::Material;

use super::people::People;
use super::words::{self, PEOPLE};
use crate::titles;

const ROOF: &str = "roof"; // in a material's name
const LONGEST: usize = 48; // characters
/// Between the number of a floor and its name.
const NUMBERED: &str = " · ";
/// Of what most of a floor is of: so much makes another one its name.
const ALIKE: f64 = 0.5;
/// What a building stands on, and what stays around it (app/floor_order.py).
const GROUND: u32 = 0;
const YARD: u32 = 1;
/// Kinds of shader, at the start of a material's name.
const HEADS: [&str; 7] = ["pbr", "prlx", "ut", "glw", "wrpl", "dcl", "grss"];

/// What a material is called.
#[derive(Clone, Debug, Default)]
struct Said {
    /// The path of the model file that it is on, and the name of that.
    path: String,
    file: String,
    name: String,
    /// As the files have it.
    exact: String,
    is_plant: bool,
}

/// How the object is called.
#[derive(Clone, Debug, Default)]
pub struct Object {
    /// Its file without its folder, its name in the game, and its own names in plain words.
    file: String,
    name: String,
    own_names: Vec<String>,
    /// Words of the folder of its region.
    region: Vec<String>,
}

impl Object {
    pub fn name(&self) -> &str {
        &self.name
    }

    /// *path*: that of its .cfg; *others*: how it is called elsewhere in its data.
    pub fn new(path: &str, name: &str, others: &[String]) -> Self {
        let file = stem(path);
        let low = path.replace('\\', "/").to_lowercase();
        let inside = low.rsplit_once("/graphics/").map(|own| own.1);
        let folder = inside.and_then(|own| own.split('/').next()).unwrap_or_default();
        let mut region: Vec<String> = Vec::new();
        for own in folder.split('_').filter(|_| inside.is_some()) {
            if !region.iter().any(|known| known == own) {
                region.push(own.to_owned());
            }
        }
        let all = [file.as_str(), name].into_iter();
        let all = all.chain(others.iter().chain(&region).map(String::as_str));
        let own_names = all.filter(|own| !own.is_empty()).map(titles::words).collect();
        Self { file, name: name.to_owned(), own_names, region }
    }
}

/// The names in one model.
pub struct Called {
    said: Vec<Said>,
    meshes: Vec<MeshLabel>,
    piece_count: usize,
    pub surface: Surface,
    pub object: Object,
    pub people: Option<Arc<People>>,
    /// Whether a flat part under it is its ground.
    pub on_land: bool,
}

#[derive(Default)]
struct MeshLabel {
    raw: String,
    title: String,
}

// Keep identifiers (including numeric suffixes) intact. Never infer anatomy from
// texture, material, position or the order of disconnected components.
fn readable_mesh(raw: &str) -> String {
    let name = raw.replace('_', " ").split_whitespace().collect::<Vec<_>>().join(" ");
    let descriptive = name.split_whitespace().any(|word| {
        let stem =
            word.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.').to_ascii_lowercase();
        stem.chars().any(char::is_alphabetic)
            && !words::fits_anything(&stem)
            && !matches!(
                stem.as_str(),
                "mesh"
                    | "object"
                    | "poly"
                    | "model"
                    | "shape"
                    | "default"
                    | "geometry"
                    | "lod"
                    | "unnamed"
            )
    });
    if !descriptive {
        return String::new();
    }
    let mut chars = name.chars();
    chars.next().map(|first| first.to_uppercase().to_string() + chars.as_str()).unwrap_or_default()
}

fn labels(
    names: &[String],
    records: &[std::ops::Range<u32>],
    pieces: &[u32],
    count: usize,
    portrait: bool,
) -> Vec<MeshLabel> {
    if records.len() != names.len() {
        return vec![];
    }
    // Hide a shared textual model suffix only when every portrait record still
    // has its own descriptive stem. The card retains the complete source name.
    let suffix = names
        .first()
        .filter(|_| portrait && names.len() > 1)
        .and_then(|first| {
            first.match_indices('_').map(|(i, _)| &first[i..]).find(|suffix| {
                suffix.chars().any(char::is_alphabetic)
                    && names.iter().all(|name| {
                        name.strip_suffix(*suffix)
                            .is_some_and(|stem| !readable_mesh(stem).is_empty())
                    })
            })
        })
        .unwrap_or("");
    let mut titles: Vec<_> = (0..count).map(|_| MeshLabel::default()).collect();
    let mut owners = vec![None; count];
    let mut end = 0;
    for (at, record) in records.iter().enumerate() {
        if record.start != end || record.is_empty() {
            return vec![];
        }
        end = record.end;
        let Some(ids) = pieces.get(record.start as usize..end as usize) else { return vec![] };
        let full = ids.iter().all(|id| *id == ids[0]);
        for &id in ids {
            let Some(owner) = owners.get_mut(id as usize) else { return vec![] };
            if *owner == Some(at) {
                continue;
            }
            let mixed = owner.replace(at).is_some();
            let label = &mut titles[id as usize];
            if mixed {
                *label = MeshLabel::default();
                continue;
            }
            label.raw = names[at].clone();
            let name = readable_mesh(label.raw.strip_suffix(suffix).unwrap_or(&label.raw));
            if full && !name.is_empty() {
                label.title = short(&name);
            } else if portrait {
                label.title = format!("Part {}", id + 1);
                if !name.is_empty() {
                    label.title += &format!(" · {}", short(&name));
                }
            }
        }
    }
    if end as usize != pieces.len() {
        return vec![];
    }
    let mut counts = std::collections::HashMap::new();
    for label in &titles {
        *counts.entry(label.title.clone()).or_insert(0usize) += 1;
    }
    for (i, label) in titles.iter_mut().enumerate() {
        if !label.title.is_empty() && counts[&label.title] > 1 {
            label.title.push_str(&format!(" · {}", i + 1));
        }
    }
    titles
}

fn stem(path: &str) -> String {
    let base = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let own = base.rfind('.').filter(|&at| at > 0).map_or(base, |at| &base[..at]);
    own.to_owned()
}

fn short(name: &str) -> String {
    if name.chars().count() <= LONGEST {
        return name.to_owned();
    }
    name.chars().take(LONGEST - 1).chain(['…']).collect()
}

/// Without what says nothing at the end of a name: a file's detail level, and the number that the
/// package gives a material. That is hexadecimal without zeros in front: of 117's, one in twenty
/// is shorter.
fn without_tail(name: &str) -> &str {
    let own = name.trim_end_matches(|own: char| own.is_ascii_digit());
    let end = own.len().saturating_sub(4);
    if own.len() == name.len() {
        return name;
    }
    if own.get(end..).is_some_and(|own| own.eq_ignore_ascii_case("_lod")) {
        return &own[..end];
    }
    let Some((before, number)) = own.strip_suffix('_').and_then(|own| own.rsplit_once('_')) else {
        return name;
    };
    let is_hex = number.bytes().all(|own| own.is_ascii_hexdigit());
    let has_digit = number.bytes().any(|own| own.is_ascii_digit());
    let is_number = is_hex && (number.len() == 8 || matches!(number.len(), 6 | 7) && has_digit);
    if is_number { before.trim_end_matches('_') } else { name }
}

/// A material's name without its kind of shader and its number.
fn readable(name: &str) -> String {
    let mut own = without_tail(name);
    while let Some((head, rest)) = own.split_once('_') {
        if !words::is_number(head) && !HEADS.iter().any(|own| own.eq_ignore_ascii_case(head)) {
            break;
        }
        own = rest;
    }
    own.replace('_', " ").trim().to_owned()
}

fn said(own: &Material, path: &str) -> Said {
    let (texture, name) =
        (stem(own.diffuse.as_deref().unwrap_or("")), titles::unescaped(&own.name));
    Said {
        path: path.to_owned(),
        file: short(without_tail(&stem(path))),
        name: words::surface(&readable(&name), &texture),
        exact: words::as_in_the_file(without_tail(&name), &texture),
        is_plant: own.sway.is_some(),
    }
}

/// How much there is by that name, the first one's first.
#[derive(Default)]
struct Counted<'a>(Vec<(&'a str, f64)>);

impl<'a> Counted<'a> {
    fn add(&mut self, name: &'a str, size: f64) {
        match self.0.iter_mut().find(|own| own.0 == name) {
            Some(own) => own.1 += size,
            None => self.0.push((name, size)),
        }
    }

    /// The name of the most; "" of nothing.
    fn most(&self) -> &'a str {
        let largest = self.0.iter().map(|own| own.1).fold(f64::NEG_INFINITY, f64::max);
        self.0.iter().find(|own| own.1 == largest).map_or("", |own| own.0)
    }
}

/// The first of the *names* of each floor. Where floors share that one, the first that no other
/// floor has at all, "" without one.
fn each_its_own(names: &[Vec<String>]) -> Vec<String> {
    let first: Vec<&str> = names.iter().map(|own| own.first().map_or("", String::as_str)).collect();
    let is_alone =
        |name: &str| names.iter().filter(|own| own.iter().any(|own| own == name)).count() == 1;
    let own = |(name, all): (&&str, &Vec<String>)| {
        if first.iter().filter(|own| *own == name).count() == 1 {
            return (*name).to_owned();
        }
        all.iter().find(|own| is_alone(own)).cloned().unwrap_or_default()
    };
    first.iter().zip(names).map(own).collect()
}

impl Called {
    /// *looks*: the materials, each on the model file in *files*.
    pub fn new(looks: &[Material], files: &[String], surface: Surface, object: Object) -> Self {
        let none = String::new();
        let path = |at: usize| files.get(at).unwrap_or(&none);
        let said = looks.iter().enumerate().map(|(at, own)| said(own, path(at))).collect();
        Self {
            said,
            surface,
            object,
            people: None,
            on_land: true,
            meshes: Vec::new(),
            piece_count: 0,
        }
    }

    /// Build once per opened model. A piece may span several records, and one
    /// record can split into multiple pieces. Only a unique source can name it.
    pub fn index_meshes(&mut self, model: &crate::model::Model, split: &Split) {
        self.piece_count = split.boxes.len();
        self.meshes = labels(
            &model.record_names,
            &model.records,
            &split.piece_of,
            self.piece_count,
            model.plays.portrait,
        );
    }

    pub fn mesh(&self, pieces: &[usize]) -> Option<&str> {
        let [piece] = pieces else { return None };
        let raw = &self.meshes.get(*piece)?.raw;
        (!raw.is_empty()).then_some(raw.as_str())
    }

    pub fn mesh_title(&self, pieces: &[usize]) -> Option<&str> {
        let [piece] = pieces else { return None };
        let name = &self.meshes.get(*piece)?.title;
        (!name.is_empty()).then_some(name.as_str())
    }

    fn most_by<'a>(&'a self, pieces: &[usize], name: impl Fn(&'a Said) -> &'a str) -> &'a str {
        let mut found = Counted::default();
        for &piece in pieces {
            for &(material, size) in &self.surface.areas[piece] {
                found.add(name(&self.said[material as usize]), size);
            }
        }
        found.most()
    }

    pub fn file_of(&self, pieces: &[usize]) -> &str {
        self.most_by(pieces, |own| &own.file)
    }

    pub fn several_files(&self, pieces: &[usize]) -> bool {
        let mut files = pieces.iter().flat_map(|&piece| &self.surface.areas[piece]);
        let first = files.next().map(|own| &self.said[own.0 as usize].file);
        files.any(|own| Some(&self.said[own.0 as usize].file) != first)
    }

    /// The names of what one sees most of *pieces* from outside, the most first, and of what is
    /// nearly as much; of most of their surface when nothing shows. Bushes do not name the floor
    /// they are on, unless there is nothing else, and neither does the roof of a hut the *lowest*
    /// floor.
    fn materials_of(&self, pieces: &[usize], lowest: bool) -> Vec<&str> {
        let (mut shown, mut plants) = (Counted::default(), Counted::default());
        for &piece in pieces {
            for &(material, cells) in &self.surface.shown[piece] {
                let own = &self.said[material as usize];
                if !own.name.is_empty() {
                    (if own.is_plant { &mut plants } else { &mut shown }).add(&own.name, cells);
                }
            }
        }
        let is_roof = |own: &str| own.to_lowercase().split_whitespace().any(|own| own == ROOF);
        if lowest && shown.0.iter().any(|own| !is_roof(own.0)) {
            shown.0.retain(|own| !is_roof(own.0));
        }
        let mut found = if shown.0.is_empty() { plants.0 } else { shown.0 };
        found.sort_by(|one, two| two.1.total_cmp(&one.1));
        match found.first() {
            None => vec![self.most_by(pieces, |own| &own.name)],
            Some(&(_, most)) => {
                found.iter().filter(|own| own.1 >= ALIKE * most).map(|own| own.0).collect()
            }
        }
    }

    fn material_of(&self, pieces: &[usize], lowest: bool) -> &str {
        self.materials_of(pieces, lowest).first().copied().unwrap_or("")
    }

    /// The name in the file of the material that covers most of *pieces*.
    fn exact_of(&self, pieces: &[usize]) -> &str {
        let mut found = Counted::default();
        for &(material, size) in pieces.iter().flat_map(|&piece| &self.surface.areas[piece]) {
            found.add(&self.said[material as usize].exact, size);
        }
        found.0.retain(|own| !own.0.is_empty());
        found.most()
    }

    /// What the part of the model *file* is called; a person after who it is.
    pub fn title_of_file(&self, file: &str) -> String {
        let said = self.said_by_file(file);
        if said.is_empty() { file.to_owned() } else { said }
    }

    /// The same, "" where the file's name says nothing of the part.
    fn said_by_file(&self, file: &str) -> String {
        let own = &self.object;
        // The last one, as in Python, where files of one name are in several folders.
        let path = self.said.iter().rfind(|own| own.file == file && !own.path.is_empty());
        let path = path.map_or("", |own| own.path.as_str());
        let people = self.people.as_ref().filter(|_| !path.is_empty());
        let person = people.map(|own| own.title(path)).unwrap_or_default();
        if !person.is_empty() {
            return person;
        }
        let title = words::title(file, &own.file, &own.name);
        if title == own.name {
            return title;
        }
        let house = people.map(|own| own.house(path)).unwrap_or_default();
        if !house.is_empty() {
            return house;
        }
        let said = words::without_object(&title, &own.own_names);
        if words::fits_anything(&said) {
            // "post office main", "decal detail"
            return match () {
                () if said.is_empty() && !own.name.is_empty() => own.name.clone(),
                () if own.file.is_empty() => title,
                () => String::new(),
            };
        }
        // "Farm 2" is not the "2".
        let said = if said.starts_with(char::is_alphabetic) { said } else { title };
        let said = words::without_region(&said, &own.region);
        self.without_land(&words::out_of_kit(&words::without_folder(&said, path)))
    }

    /// Anno 1800 has its lands in the names of files; Anno 117 in the folders.
    fn without_land(&self, title: &str) -> String {
        if self.object.region == ["buildings"] {
            words::without_land(title)
        } else {
            title.to_owned()
        }
    }

    /// After the name of its *material*, else that as the file has it, else after the model
    /// *file* it is in.
    fn part_of(&self, material: &str, file: &str, exact: &str) -> String {
        let is_said = |own: &String| !own.is_empty();
        let said = Some(self.in_words(material)).filter(is_said);
        let said = said.or_else(|| Some(exact.to_owned()).filter(is_said));
        let said = said.or_else(|| Some(self.title_of_file(file)).filter(is_said));
        short(&said.unwrap_or_else(|| self.object.file.clone()))
    }

    /// What the name of a *material* says of it in this object, "" for nothing.
    fn in_words(&self, material: &str) -> String {
        let said = words::without_object(material, &self.object.own_names);
        if words::fits_anything(&said) || words::nearly(&said, &self.object.own_names) {
            return String::new();
        }
        words::out_of_kit(&self.without_land(&said))
    }

    /// The name of a *material* without the words that those of all *pieces* start with.
    fn without_shared(&self, material: &str, pieces: &[usize]) -> String {
        let names: Vec<String> =
            pieces.iter().map(|&own| self.material_of(&[own], false).to_owned()).collect();
        let shared = words::shared_start(&names);
        material.strip_prefix(shared.as_str()).unwrap_or(material).trim().to_owned()
    }

    /// What the materials of each of the *floors* call it alone, "" for nothing.
    fn floor_names(&self, floors: &[Vec<usize>]) -> Vec<String> {
        let mut names: Vec<Vec<String>> = Vec::new();
        for (number, pieces) in floors.iter().enumerate() {
            let own = self.materials_of(pieces, number == 0 && floors.len() > 1);
            let plain = |own: &&str| words::without_object(own, &self.object.own_names);
            names.push(own.iter().map(plain).collect());
        }
        let first: Vec<String> = names.iter().filter_map(|own| own.first().cloned()).collect();
        let shared = words::shared_start(&first);
        for (number, own) in names.iter_mut().enumerate() {
            for name in own.iter_mut() {
                *name = name.strip_prefix(shared.as_str()).unwrap_or(name).trim().to_owned();
            }
            own.retain(|own| words::suits_floor(own, number));
        }
        each_its_own(&names)
    }

    /// What the part or unit *key* of the *plan* is called.
    pub fn title(&self, split: &Split, plan: &Plan, key: Key) -> String {
        let pieces = plan.pieces_of(key);
        let (part, unit) = key;
        if !(unit.is_some() && plan.is_by_floor())
            && let Some(title) = self.mesh_title(&pieces)
        {
            return title.to_owned();
        }
        let Some(unit) = unit else {
            let file = self.file_of(&pieces);
            let title = self.said_by_file(file);
            // The house, and not what it is on.
            let is_ground = title == self.object.name && self.land_of(split, plan, part).is_some();
            if title.is_empty() || is_ground {
                let material = self.material_of(&pieces, false);
                return self.part_of(material, file, self.exact_of(&pieces));
            }
            return title;
        };
        let units = &plan.group.units[part];
        if !plan.is_by_floor() {
            let whole = units.concat();
            let material = self.without_shared(self.material_of(&pieces, false), &whole);
            return self.part_of(&material, self.file_of(&whole), self.exact_of(&pieces));
        }
        // Floors are counted from the ground up, as the files have no names for them; behind the
        // number stands what most of the floor is made of.
        let mut said = self.floor_names(units).swap_remove(unit);
        if said.is_empty() {
            let material = self.material_of(&pieces, unit == 0);
            said = self.part_of(material, self.file_of(&pieces), self.exact_of(&pieces));
        }
        short(&format!("{}{NUMBERED}{said}", unit + 1))
    }

    /// The rank of a *part* that a building stands on or that stays around it.
    pub fn land_of(&self, split: &Split, plan: &Plan, part: usize) -> Option<u32> {
        if self.on_land && plan.is_ground(split, part) {
            return Some(GROUND);
        }
        let is_yard = plan.group.ground[part] && self.several_files(&plan.pieces_of((part, None)));
        is_yard.then_some(YARD)
    }

    /// What a small thing of *material* on *pieces* is called: a man, a tree or a barrel after
    /// its own file, a bit of them after what it is made of.
    pub fn title_on(
        &self,
        material: usize,
        pieces: &[usize],
        number: usize,
        split: &Split,
    ) -> String {
        if let Some(index) = number.checked_sub(self.piece_count)
            && let Some(thing) = split.things.get(index)
            && let Some(title) = self.mesh_title(&[thing.piece])
        {
            return format!("Detail {} · {title}", index + 1);
        }
        let own = &self.said[material];
        let file = self.file_of(pieces);
        if !own.file.is_empty() && own.file != file {
            return self.title_of_file(&own.file);
        }
        self.part_of(&self.without_shared(&own.name, pieces), file, &own.exact)
    }

    /// What one *piece* of the floor or part *pieces* is called: after its own file or its
    /// material.
    pub fn title_of_piece(&self, piece: usize, pieces: &[usize]) -> String {
        if let Some(title) = self.mesh_title(&[piece]) {
            return title.to_owned();
        }
        let file = self.file_of(&[piece]);
        if file != self.file_of(pieces) {
            return self.title_of_file(file);
        }
        let material = self.without_shared(self.material_of(&[piece], false), pieces);
        self.part_of(&material, file, self.exact_of(&[piece]))
    }

    pub fn name(&self, material: usize) -> &str {
        &self.said[material].name
    }

    /// The name of its model file.
    pub fn file(&self, material: usize) -> &str {
        &self.said[material].file
    }

    /// The materials of *pieces*, the one with the most surface first.
    pub fn surfaces(&self, pieces: &[usize]) -> Vec<usize> {
        let mut found: Vec<(usize, f64)> = Vec::new();
        for &(material, size) in pieces.iter().flat_map(|&own| &self.surface.areas[own]) {
            match found.iter_mut().find(|own| own.0 == material as usize) {
                Some(own) => own.1 += size,
                None => found.push((material as usize, size)),
            }
        }
        found.sort_by(|one, two| two.1.total_cmp(&one.1));
        found.into_iter().map(|own| own.0).collect()
    }

    /// Whether *title* is that of the whole object.
    pub fn is_object(&self, title: &str) -> bool {
        let own = &self.object;
        title == own.name || title == words::title(&own.file, &own.file, &own.name)
    }

    /// What the surface of *material* on *pieces* is called; "" where their *title* is its name.
    /// The name of a file says more of a man than what he wears, of a cage than what most of it
    /// is made of, and of a broom than "prop_atlas_4k".
    pub fn title_of_surface(&self, material: usize, pieces: &[usize], title: &str) -> String {
        // Where a wall is cut, a surface can show on a floor that none of its triangles count for.
        let mut surfaces = self.surfaces(pieces);
        if !surfaces.contains(&material) {
            surfaces.push(material);
        }
        if surfaces.len() < 2 || self.named_by(title, &surfaces).contains(&material) {
            return String::new();
        }
        let own = &self.said[material];
        let said = self.in_words(&self.without_shared(&own.name, pieces));
        if title == self.title_of_file(&own.file) {
            let most = surfaces.iter().find(|&&each| self.said[each].path == own.path);
            let says_more = !said.is_empty() && self.is_object(title);
            if self.is_of_people(material)
                || words::fits_anything(&own.name)
                || most == Some(&material) && !says_more
            {
                return String::new();
            }
        }
        short(if said.is_empty() { &own.exact } else { &said })
    }

    /// Those of *surfaces* that *title* names: by all of their name, or by its end when the names
    /// of all floors start alike.
    fn named_by(&self, title: &str, surfaces: &[usize]) -> Vec<usize> {
        let alike = |own: &str| own.to_lowercase().replace('_', " ");
        let name = alike(title.rsplit_once(NUMBERED).map_or(title, |own| own.1));
        let names = |each: &usize| {
            let own = &self.said[*each];
            [alike(&own.name), alike(&self.in_words(&own.name)), alike(&own.exact)]
        };
        let own = |is: &dyn Fn(&String) -> bool| -> Vec<usize> {
            surfaces.iter().copied().filter(|each| names(each).iter().any(is)).collect()
        };
        let whole = own(&|own| *own == name);
        if whole.is_empty() { own(&|own| own.ends_with(&format!(" {name}"))) } else { whole }
    }

    /// Whether the model file of that *material* is that of a man.
    pub fn is_of_people(&self, material: usize) -> bool {
        self.said[material].path.replace('\\', "/").to_lowercase().contains(PEOPLE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesh_names_follow_only_proven_records() {
        let names = ["head_01_actor_001", "eyes_02", "eyes_02", "Mesh.005", ""].map(String::from);
        let ranges = [0..2, 2..3, 3..4, 4..5, 5..6];
        let ids = [0, 0, 1, 2, 3, 4];
        let own = labels(&names, &ranges, &ids, 5, true);
        assert_eq!(own[0].raw, names[0]);
        assert_eq!(own[0].title, "Head 01 actor 001");
        let distinct = labels(
            &["eyes_02_actor_001".into(), "head_01_actor_001".into()],
            &[0..1, 1..2],
            &[0, 1],
            2,
            true,
        );
        assert_eq!(distinct[1].title, "Head 01");
        assert_eq!(distinct[1].raw, "head_01_actor_001");
        assert_eq!(own[1].title, "Eyes 02 · 2");
        assert_eq!(own[2].title, "Eyes 02 · 3");
        assert_eq!(own[3].title, "Part 4");
        assert_eq!(own[4].title, "Part 5");
        assert!(labels(&names, &ranges, &ids, 5, false)[3].title.is_empty());
        assert!(labels(&names, &ranges, &ids[..5], 5, true).is_empty());
        assert!(labels(&names, &ranges[..4], &ids, 5, true).is_empty());
    }

    #[test]
    fn partial_mesh_is_a_section_and_mixed_sources_do_not_get_a_false_name() {
        let names = ["wheel_04", "axle"].map(String::from);
        let own = labels(&names, &[0..3, 3..4], &[0, 1, 2, 2], 3, true);
        assert_eq!(own[0].title, "Part 1 · Wheel 04");
        assert_eq!(own[1].title, "Part 2 · Wheel 04");
        assert!(own[2].title.is_empty() && own[2].raw.is_empty());
    }

    #[test]
    fn a_name_is_without_its_shader_and_its_number() {
        assert_eq!(readable("pbr_ut_walls_248b7a7e_5"), "walls");
        assert_eq!(without_tail("house_lod2"), "house");
        assert_eq!(without_tail("roof_abcdef_2"), "roof_abcdef_2");
        assert_eq!(without_tail("roof__1bcdef_2"), "roof");
        let own = |own: &[&str]| own.iter().map(|own| (*own).to_owned()).collect::<Vec<_>>();
        let floors = [own(&["wall", "door"]), own(&["wall"]), own(&["roof"])];
        assert_eq!(each_its_own(&floors), ["door", "", "roof"]);
    }
}
