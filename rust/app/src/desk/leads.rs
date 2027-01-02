//! What the list can show: the things of a game that answer to the search, and which files each
//! has.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use anno_files::catalogue::{Query, Thing};
use anno_files::extract::is_like;
use anno_files::game::{Game, Which};
use anno_files::names::{self, Words};
use anno_files::touched::Touched;

use super::find::{Entry, Runs};
use super::listen::is_sound;
use super::title;
use crate::shelf::Shelf;

/// Where the files stand that the data of the game does not name.
pub const OTHERS: &str = "Other files";
/// Where the maps of the islands stand: each island a row, its tiles under it. A section of the
/// window's own, as `OTHERS` is.
pub const ISLANDS: &str = "Island maps";
/// The folder in which a game keeps what it worked out for an island: the folder below it has
/// the name of the island. This is how the window orders its list, no rule of an engine.
const OF_ISLAND: &str = "/_gamedata/";

/// The kinds of files that can be listed, with their endings; none: every file.
pub const KINDS: [(&str, &[&str]); 7] = [
    ("Common asset files", &["dds", "png", "tga", "cfg", "prp", "rdm", "ifo", "fc", "xml"]),
    ("Object definitions (.cfg)", &["cfg"]),
    ("3D models (.rdm)", &["rdm"]),
    ("Textures (.dds, .png…)", &["dds", "png", "tga", "bmp", "jpg"]),
    ("Props (.prp)", &["prp"]),
    ("Configuration and text", &["cfg", "xml", "json", "txt", "ifo", "fc"]),
    ("All files (*)", &[]),
];

/// A thing of the game with its files, or a file for itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lead {
    pub name: String,
    pub section: String,
    /// At least one; the first is the one that opens.
    pub files: Vec<String>,
    /// As assets.xml names it.
    pub icon: String,
    pub guid: Option<i64>,
    /// For a file without a name in the game: the folder that tells it from others of its name.
    pub label: String,
    /// So many of its first files are looks that the data of the game gives it; the others were
    /// put to it by their names and folders.
    pub looks: usize,
}

fn of_thing(own: &Thing) -> Option<Lead> {
    own.files.first()?; // things that have no model are not in the list
    Some(Lead {
        name: own.name.clone(),
        section: own.group.clone(),
        files: own.files.clone(),
        icon: own.icon.clone(),
        guid: own.guids.first().copied(),
        label: String::new(),
        looks: own.files.len(),
    })
}

fn of_file(own: &str) -> Lead {
    let name = own.rsplit_once('/').map_or(own, |own| own.1);
    let name = name.strip_suffix(".cfg").unwrap_or(name);
    let (section, files) = (OTHERS.into(), vec![own.into()]);
    Lead { name: name.into(), section, files, ..Lead::default() }
}

/// What the filters leave of the files; all in lower case, and empty: no limit.
#[derive(PartialEq)]
pub struct Limits {
    pub endings: Vec<String>,
    /// That folder with all below it, or a part of the names of folders.
    pub folder: String,
    /// `*` is any text in it, `?` any letter.
    pub archive: String,
    /// Without the simpler copies of the models.
    pub hides_low: bool,
}

fn is_of(file: &str, endings: &[String]) -> bool {
    let own = file.rsplit_once('.').map_or("", |own| own.1);
    endings.is_empty() || endings.iter().any(|one| one == own)
}

/// Keep of each lead the files that are *wanted*, and the leads that have one.
fn thin(leads: &[Lead], wanted: impl Fn(&str) -> bool) -> Vec<Lead> {
    let own = leads.iter().filter_map(|own| {
        let files: Vec<String> = own.files.iter().filter(|own| wanted(own)).cloned().collect();
        let looks = own.files.iter().take(own.looks).filter(|own| wanted(own)).count();
        (!files.is_empty()).then(|| Lead { files, looks, ..own.clone() })
    });
    own.collect()
}

fn in_folder(leads: Vec<Lead>, folder: &str) -> Vec<Lead> {
    if folder.is_empty() {
        return leads;
    }
    let below = format!("{folder}/");
    let own = thin(&leads, |own| own.starts_with(&below));
    if !own.is_empty() {
        return own;
    }
    thin(&leads, |own| own.rsplit_once('/').is_some_and(|own| own.0.contains(folder)))
}

/// A simpler copy of a model, for when it is far away: _lod1 to _lod4 before its ending.
fn is_low(file: &str) -> bool {
    let name = file.rsplit_once('/').map_or(file, |own| own.1);
    let stem = name.rsplit_once('.').map_or(name, |own| own.0);
    ["_lod1", "_lod2", "_lod3", "_lod4"].iter().any(|own| stem.ends_with(own))
}

/// Folders and words that belong to the parts of an object, and which of its files leads it.
const PARTS: [&str; 12] = [
    "rdm", "maps", "anim", "anims", "textures", "tex", "fc", "ifo", "physics", "lod", "lods",
    "cutout",
];
const ENDINGS: [&str; 12] = [
    "cutout", "diff", "norm", "metal", "rga", "mask", "height", "dye", "ao", "spec", "gloss",
    "emissive",
];
const LEADING: [&str; 6] = ["cfg", "rdm", "fc", "ifo", "prp", "xml"];
/// So many things can have a name that is asked for, and all of their files are listed.
const MOST_WITH_FILES: usize = 2000;

fn parts() -> Words<'static> {
    Words { folders: PARTS.into(), endings: ENDINGS.into(), kinds: LEADING.into() }
}

/// The folder of the island that *file* is a map of, and the name of the island.
fn island(file: &str) -> Option<(&str, &str)> {
    let at = file.find(OF_ISLAND)? + OF_ISLAND.len();
    let long = file[at..].find('/')?;
    Some((&file[..at + long], &file[at..at + long]))
}

/// The maps of the islands among the *plain* files, an island a row, and the other files. They
/// are sorted, so the files of one folder follow each other. Every island has thousands of
/// tiles that are named alike: as rows of their own they were two thirds of the list.
fn islands<'a>(plain: &[&'a str], which: Which) -> (Vec<Lead>, Vec<&'a str>) {
    let (mut found, mut rest) = (Vec::<(&str, Lead)>::new(), Vec::new());
    for &file in plain {
        let Some((folder, name)) = island(file) else {
            rest.push(file);
            continue;
        };
        match found.last_mut().filter(|own| own.0 == folder) {
            Some(own) => own.1.files.push(file.into()),
            None => {
                let (name, section) = (title::readable(name, which), ISLANDS.into());
                let lead = Lead { name, section, files: vec![file.into()], ..Lead::default() };
                found.push((folder, lead));
            }
        }
    }
    (found.into_iter().map(|own| own.1).collect(), rest)
}

/// What the list writes for that row.
fn written(own: &Lead, which: Which) -> String {
    if own.section == OTHERS {
        title::row(&own.files[0], which, &own.label)
    } else {
        own.name.clone()
    }
}

/// What the makers called that *file*, if it is a sound: others do not wait for the list of them.
fn recorded<'a>(shelf: &'a Shelf, file: &str) -> Option<&'a str> {
    if is_sound(file) { shelf.sound_name(file) } else { None }
}

/// The row of the list for a file of the section `OTHERS`, or for one that belongs to a thing.
pub fn row(shelf: &Shelf, file: &str, label: &str) -> String {
    recorded(shelf, file).map_or_else(
        || title::row(file, shelf.which(), label),
        |name| title::sound_row(file, shelf.which(), label, name),
    )
}

/// The name of a file that no thing of the game has.
pub fn called(shelf: &Shelf, file: &str) -> String {
    let plain = || title::readable(file, shelf.which());
    recorded(shelf, file).map_or_else(plain, |own| title::recording(own).into())
}

/// What the rows are called when each has to tell itself from the others, by their files.
type Way<'a> = &'a dyn Fn(&[&str]) -> Vec<String>;

/// No two rows of a section read the same: those that would get what tells them apart, first
/// the folders in which they differ, then the name of the file as it is, at last its whole path.
fn tells_apart(all: &mut [Lead], which: Which) {
    let ways: [Way; 3] = [
        &title::apart,
        &|own| {
            own.iter().map(|own| own.rsplit_once('/').map_or(*own, |own| own.1).into()).collect()
        },
        &|own| own.iter().map(|own| own.to_string()).collect(),
    ];
    for way in ways {
        let mut same = HashMap::<(String, String), Vec<usize>>::new();
        for (at, own) in all.iter().enumerate() {
            same.entry((own.section.clone(), written(own, which))).or_default().push(at);
        }
        let alike: Vec<Vec<usize>> = same.into_values().filter(|own| own.len() > 1).collect();
        if alike.is_empty() {
            return;
        }
        for rows in alike {
            let labels = {
                let files: Vec<&str> = rows.iter().map(|&at| all[at].files[0].as_str()).collect();
                way(&files)
            };
            for (at, label) in rows.into_iter().zip(labels) {
                let own = &mut all[at];
                if own.section == OTHERS {
                    own.label = label;
                } else if !label.is_empty() {
                    // The name is all that is written of such a row.
                    let name = own.name.split(" · ").next().unwrap_or_default();
                    own.name = format!("{name} · {label}");
                }
            }
        }
    }
}

/// The looks of the object that a file belongs to by what the .cfg files name (`Shelf::whose`).
type Whose<'a> = &'a dyn Fn(&str) -> Option<&'a [String]>;

/// The *plain* files under the objects that they belong to (`_populate` of
/// app/anno_asset_browser.py); those without one are together with the files of their name, and
/// the maps of an island under the island.
fn grouped(found: Vec<Lead>, plain: &[&str], which: Which, whose: Whose) -> Vec<Lead> {
    let (islands, plain) = islands(plain, which);
    let mut all = joined(found, &plain, whose);
    all.extend(islands);
    tells_apart(&mut all, which);
    all
}

/// *path* without its ending.
fn bare(path: &str) -> &str {
    path.rsplit_once('.').map_or(path, |own| own.0)
}

fn joined(found: Vec<Lead>, plain: &[&str], whose: Whose) -> Vec<Lead> {
    let (mut paths, mut owners) = (Vec::new(), Vec::new());
    for (at, own) in found.iter().enumerate() {
        paths.extend(own.files.iter().map(String::as_str));
        owners.resize(paths.len(), (own.section != OTHERS).then_some(at));
    }
    let objects = paths.len();
    paths.extend(plain);
    owners.resize(paths.len(), None);
    let Some(groups) = names::groups(&paths, &parts()) else {
        let plain: Vec<Lead> = plain.iter().map(|own| of_file(own)).collect();
        return found.into_iter().chain(plain).collect();
    };
    let (mut more, mut rows) = (HashMap::<usize, Vec<usize>>::new(), Vec::new());
    // Of two that have one look, the first.
    let looks: HashMap<&str, usize> = (0..objects).rev().map(|own| (paths[own], own)).collect();
    let its = |file: usize| whose(paths[file])?.iter().find_map(|own| looks.get(own.as_str()));
    // The files of the .cfg that no thing has, where a folder has several objects.
    let mut others = BTreeMap::<usize, Vec<usize>>::new();
    let mut begins = 0;
    for size in groups.sizes {
        let own = &groups.order[begins..begins + size as usize];
        begins += size as usize;
        let own: Vec<usize> = own.iter().map(|&own| own as usize).collect();
        let free: Vec<usize> = own.iter().copied().filter(|&own| owners[own].is_none()).collect();
        let Some(&first) = free.iter().min() else { continue };
        let things: HashSet<usize> = own.iter().filter_map(|&own| owners[own]).collect();
        let Some(&thing) = things.iter().min() else {
            rows.push((first, free));
            continue;
        };
        if things.len() == 1 && free.iter().all(|&own| own >= objects) {
            more.entry(thing).or_default().extend(free);
            continue;
        }
        // A folder of several objects: a file goes to the one that names it, one that nothing
        // names to the one that has its name or, without what stands at its end, the same, and
        // else it stands for itself.
        let (of_things, loose): (Vec<usize>, Vec<usize>) =
            own.iter().filter(|own| **own < objects).partition(|own| owners[**own].is_some());
        let (mut exact, mut near) = (HashMap::<&str, usize>::new(), HashMap::<&str, usize>::new());
        for own in of_things.into_iter().chain(loose) {
            let object = its(own).copied().unwrap_or(own);
            exact.entry(bare(paths[own])).or_insert(object);
            near.entry(&groups.keys[own]).or_insert(object);
        }
        let mut alone = BTreeMap::<&str, Vec<usize>>::new();
        for file in free {
            let key = groups.keys[file].as_str();
            let object = its(file).or_else(|| exact.get(bare(paths[file])));
            match object.or_else(|| near.get(key)).map(|&own| (own, owners[own])) {
                Some((_, Some(thing))) => more.entry(thing).or_default().push(file),
                Some((object, None)) => others.entry(object).or_default().push(file),
                None => alone.entry(key).or_default().push(file),
            }
        }
        rows.extend(alone.into_values().filter_map(|own| Some((*own.iter().min()?, own))));
    }
    let rows_of = |(at, own): (usize, &(usize, Vec<usize>))| {
        own.1.iter().filter(|own| **own < objects).map(|&own| (own, at)).collect::<Vec<_>>()
    };
    let known: HashMap<usize, usize> = rows.iter().enumerate().flat_map(rows_of).collect();
    for (object, mut files) in others {
        if let Some(&at) = known.get(&object) {
            rows[at].1.extend(files);
            continue;
        }
        files.sort_by_key(|&own| own != object); // it opens, not what it hangs into itself
        rows.push((files.iter().copied().min().unwrap_or(object), files));
    }
    // Which files without a name in the game would read the same.
    let mut same = HashMap::<(&str, &str), Vec<usize>>::new();
    for (at, (_, files)) in rows.iter().enumerate() {
        let (path, key) = (paths[files[0]], groups.keys[files[0]].as_str());
        let name = key.rsplit_once('/').map_or(key, |own| own.1);
        same.entry((name, path.rsplit_once('.').map_or("", |own| own.1))).or_default().push(at);
    }
    let mut labels = vec![String::new(); rows.len()];
    for own in same.into_values().filter(|own| own.len() > 1) {
        let files: Vec<&str> = own.iter().map(|&at| paths[rows[at].1[0]]).collect();
        for (at, label) in own.into_iter().zip(title::labels(&files).unwrap_or_default()) {
            labels[at] = label;
        }
    }
    let mut all = Vec::with_capacity(found.len());
    for ((first, files), label) in rows.into_iter().zip(labels) {
        let files: Vec<String> = files.into_iter().map(|own| paths[own].into()).collect();
        all.push((first, Lead { label, files: files.clone(), ..of_file(&files[0]) }));
    }
    let mut first = 0;
    for (at, own) in found.iter().enumerate() {
        if own.section != OTHERS {
            let mut own = own.clone();
            let files = more.remove(&at).unwrap_or_default();
            own.files.extend(files.into_iter().map(|own| paths[own].to_owned()));
            all.push((first, own));
        }
        first += own.files.len();
    }
    all.sort_by_key(|own| own.0);
    all.into_iter().map(|own| own.1).collect()
}

/// The things that were found by their names or numbers and not by a path: the files that belong
/// to one by their own name are listed too (`_files_of_named_assets`).
#[derive(Default)]
struct Named {
    /// Where they are, so that only few files have to be asked for their key.
    folders: HashSet<String>,
    keys: HashSet<String>,
}

/// Anno 117 has a baked copy of data/ in shared/; `names::key` takes both for one.
fn source(file: &str) -> &str {
    file.strip_prefix("shared/").or_else(|| file.strip_prefix("data/")).unwrap_or(file)
}

impl Named {
    fn new(found: &[Lead], query: &Query) -> Self {
        let things = found.iter().filter(|own| own.section != OTHERS);
        let files = things.flat_map(|own| &own.files).filter(|own| !query.has(own));
        let files: HashSet<&String> = files.collect();
        if files.len() > MOST_WITH_FILES {
            return Self::default();
        }
        let words = parts();
        let folder = |own: &&String| Some(source(own).rsplit_once('/')?.0.to_owned());
        Self {
            folders: files.iter().filter_map(folder).collect(),
            keys: files.iter().map(|own| names::key(own, &words)).collect(),
        }
    }

    fn has(&self, file: &str, words: &Words) -> bool {
        let own = source(file);
        let mut above = own.match_indices('/').rev().map(|at| &own[..at.0]);
        !self.folders.is_empty()
            && above.any(|own| self.folders.contains(own))
            && self.keys.contains(&names::key(file, words))
    }
}

/// `all`, or the list that is there already.
pub fn answers(shelf: &Shelf, asked: &str, limits: &Limits) -> Arc<Vec<Lead>> {
    let ready = shelf.whole.get().filter(|own| asked.trim().is_empty() && own.0 == *limits);
    ready.map_or_else(|| Arc::new(all(shelf, asked, limits)), |own| Arc::clone(&own.1))
}

/// The numbers of the `KINDS` that the game has files of.
pub fn kinds(shelf: &Shelf) -> Vec<usize> {
    let ending = |own: &'_ str| own.rsplit_once('.').map(|own| own.1.to_string());
    let has: HashSet<String> = shelf.game.names().filter_map(ending).collect();
    let is_there = |own: &[&str]| own.is_empty() || own.iter().any(|own| has.contains(*own));
    (0..KINDS.len()).filter(|&own| is_there(KINDS[own].1)).collect()
}

/// The mounted files and the existing models that changed assets use. Keep the
/// latter keyed by GUID: an unrelated asset can borrow the same model.
pub struct Scope {
    files: HashSet<String>,
    changed: HashMap<i64, HashSet<String>>,
}

impl Scope {
    pub fn read(game: &Game, touched: &[Touched]) -> Self {
        let files = game
            .archives()
            .iter()
            .filter(|own| !own.loose.is_empty())
            .flat_map(|own| &own.entries)
            .filter(|own| game.is_modded(&own.name))
            .map(|own| own.name.clone())
            .collect();
        let mut changed = HashMap::<i64, HashSet<String>>::new();
        for own in touched {
            changed.entry(own.guid).or_default().extend(own.files.iter().cloned());
        }
        Self { files, changed }
    }

    /// The catalogue merges assets with the same name. Only take the looks
    /// supplied by mods or named by the changed GUIDs in this particular row.
    pub fn lead(&self, own: &Thing) -> Option<Lead> {
        let mut changed = HashMap::new();
        for id in &own.guids {
            if let Some(paths) = self.changed.get(id) {
                for path in paths {
                    changed.entry(path.as_str()).or_insert(*id);
                }
            }
        }
        let files: Vec<_> = own
            .files
            .iter()
            .filter(|file| self.files.contains(*file) || changed.contains_key(file.as_str()))
            .cloned()
            .collect();
        let guid = changed.get(files.first()?.as_str()).or(own.guids.first()).copied();
        Some(Lead {
            name: own.name.clone(),
            section: own.group.clone(),
            icon: own.icon.clone(),
            looks: files.len(),
            files,
            guid,
            ..Lead::default()
        })
    }
}

pub fn all_in(shelf: &Shelf, asked: &str, limits: &Limits, scope: &Scope) -> Vec<Lead> {
    listed(shelf, asked, limits, Some(scope))
}

/// What answers to the search within the *limits*, the best first.
pub fn all(shelf: &Shelf, asked: &str, limits: &Limits) -> Vec<Lead> {
    listed(shelf, asked, limits, None)
}

fn listed(shelf: &Shelf, asked: &str, limits: &Limits, scope: Option<&Scope>) -> Vec<Lead> {
    let Limits { endings, folder, archive, hides_low } = limits;
    let game = &shelf.game;
    let archives: HashSet<&str> =
        game.archive_names().filter(|own| is_like(&own.to_lowercase(), archive)).collect();
    let is_packed = |own: &str| {
        archive.is_empty() || game.archive_of(own).is_some_and(|own| archives.contains(own))
    };
    let mut found = Vec::new();
    if is_of(".cfg", endings) {
        let own = shelf.catalogue.search(asked);
        let things = own.things.into_iter().filter_map(|item| match scope {
            Some(scope) => scope.lead(item),
            None => of_thing(item),
        });
        let others = own
            .others
            .into_iter()
            .filter(|path| scope.is_none_or(|scope| scope.files.contains(*path)))
            .map(of_file);
        if own.is_other_better {
            found.extend(others.chain(things));
        } else {
            found.extend(things.chain(others));
        }
        if !archive.is_empty() {
            found = thin(&found, is_packed);
        }
    }
    let (query, words) = (Query::of(asked), parts());
    let named = query.as_ref().map_or_else(Named::default, |own| Named::new(&found, own));
    // The path of a sound has only its number.
    let is_called = |query: &Query, own: &str| {
        recorded(shelf, own).is_some_and(|name| query.has(&name.to_lowercase()))
    };
    let is_plain = |own: &&str| {
        !own.ends_with(".cfg")
            && is_of(own, endings)
            && !(*hides_low && is_low(own))
            && is_packed(own)
            && (query.as_ref().is_none_or(|query| query.has(own) || is_called(query, own))
                || named.has(own, &words))
    };
    let mut plain: Vec<&str> = match scope {
        Some(scope) => scope.files.iter().map(String::as_str).filter(is_plain).collect(),
        None => shelf.game.names().filter(is_plain).collect(),
    };
    plain.sort_unstable();
    in_folder(grouped(found, &plain, shelf.which(), &|own| shelf.whose(own)), folder)
}

/// The objects that the data of the game names, for the box of Ctrl+K.
pub fn named(shelf: &Shelf) -> Vec<Entry> {
    entries(shelf, of_thing)
}

pub fn named_in(shelf: &Shelf, scope: &Scope) -> Vec<Entry> {
    entries(shelf, |own| scope.lead(own))
}

fn entries(shelf: &Shelf, lead: impl Fn(&Thing) -> Option<Lead>) -> Vec<Entry> {
    let own = shelf.catalogue.things.iter().filter_map(lead).map(|own| {
        let Lead { name, section, mut files, icon, .. } = own;
        let runs = Runs::Opens(files.swap_remove(0));
        Entry { name, place: section.replace('_', " "), key: "", runs, icon }
    });
    own.collect()
}

/// The thing or the file that this one is. Of several that have it, the one that a player has most
/// to do with: "Simple Well" borrows the model of the Grain Farm and stands before it.
pub fn of(shelf: &Shelf, file: &str) -> Lead {
    let all = shelf.catalogue.things.iter();
    let own = all.filter(|own| own.files.iter().any(|own| own == file)).min_by_key(|own| own.rank);
    own.and_then(of_thing).unwrap_or_else(|| {
        let name = called(shelf, file);
        Lead { name, ..of_file(file) }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOBODY: Whose<'static> = &|_| None;

    #[test]
    #[ignore = "reads both installed games in ANNO_GAMES"]
    fn mod_scope_keeps_only_affected_looks_and_loose_files() {
        let mut games = Vec::new();
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            games.push(shelf.which());
            let item = shelf
                .catalogue
                .things
                .iter()
                .find(|own| own.guids.len() > 1 && own.files.len() > 1)
                .unwrap();
            let guid = item.guids[1];
            let path = item.files[1].clone();
            let touch = Touched {
                guid,
                files: vec![path.clone()],
                name: item.name.clone(),
                template: String::new(),
                is_new: false,
                whose: String::new(),
            };
            let mut scope = Scope::read(&shelf.game, &[]);
            let limits = Limits {
                endings: Vec::new(),
                folder: String::new(),
                archive: String::new(),
                hides_low: false,
            };
            assert!(all_in(&shelf, "", &limits, &scope).is_empty());
            scope = Scope::read(&shelf.game, &[touch]);
            let lead = scope.lead(item).unwrap();
            assert_eq!(lead.guid, Some(guid));
            assert_eq!(lead.files, std::slice::from_ref(&path));
            assert_eq!(lead.looks, 1);
            let mut other = item.clone();
            other.guids.retain(|id| *id != guid);
            assert!(scope.lead(&other).is_none());
            let loose = &shelf.catalogue.others[0];
            let texture = shelf.game.names().find(|name| name.ends_with(".dds")).unwrap();
            scope.files.extend([loose.clone(), texture.into(), item.files[0].clone()]);
            let rows = all_in(&shelf, "", &limits, &scope);
            let seen: HashSet<_> = rows.iter().flat_map(|own| &own.files).cloned().collect();
            assert_eq!(seen, scope.files.union(&[path].into()).cloned().collect());
            assert!(!named_in(&shelf, &scope).is_empty());
            println!("{:?} {} GUID {guid}, {} rows", shelf.which(), item.name, rows.len());
        }
        assert!(games.contains(&Which::Anno1800) && games.contains(&Which::Anno117));
    }

    #[test]
    #[ignore = "needs the games: ANNO_GAMES"]
    fn a_file_is_called_as_what_a_player_builds() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let things = &shelf.catalogue.things;
            let mut first = std::collections::HashMap::new();
            for (own, file) in things.iter().flat_map(|own| own.files.iter().map(move |f| (own, f)))
            {
                first.entry(file).or_insert(&own.name);
            }
            let mut others = 0;
            for (file, before) in &first {
                let name = of(&shelf, file).name;
                if name != **before {
                    others += 1;
                    println!("  {file}: {name}, before {before}");
                }
            }
            println!("{:?}: {others} of {} have another name", shelf.which(), first.len());
            if shelf.which() == anno_files::game::Which::Anno1800 {
                let farm = "data/graphics/buildings/production/agriculture_01/agriculture_01.cfg";
                assert_eq!(of(&shelf, farm).name, "Grain Farm");
            }
        }
    }

    #[test]
    fn in_a_folder_of_several_a_file_is_under_the_one_that_names_it() {
        let thing = |name: &str, looks: &[&str]| Lead {
            name: name.into(),
            section: "Monument".into(),
            files: looks.iter().map(|own| format!("data/g/play/{own}.cfg")).collect(),
            looks: looks.len(),
            ..Lead::default()
        };
        let loose = |own: &str| of_file(&format!("data/g/play/{own}.cfg"));
        let found = vec![
            thing("Arena", &["stage_2"]),
            thing("Theatre", &["play", "play_big"]),
            loose("crowd"),
            loose("stage_0"),
        ];
        let plain = [
            "data/g/play/maps/bricks_diff_0.dds",
            "data/g/play/maps/crowd_diff_0.dds",
            "data/g/play/maps/old_diff_0.dds",
            "data/g/play/maps/old_norm_0.dds",
            "data/g/play/rdm/one_lod0.rdm",
            "data/g/play/rdm/two_lod0.rdm",
            "data/g/play/stage_0.ifo",
        ];
        let [two, big, crowd, zero] = ["stage_2", "play_big", "crowd", "stage_0"]
            .map(|own| vec!["not here".into(), format!("data/g/play/{own}.cfg")]);
        let whose = |file: &str| match file.rsplit('/').next().unwrap() {
            "one_lod0.rdm" => Some(&big[..]),
            "two_lod0.rdm" => Some(&two[..]),
            "crowd.cfg" => Some(&crowd[..]),
            "stage_0.cfg" | "bricks_diff_0.dds" => Some(&zero[..]),
            _ => None,
        };
        let own = grouped(found, &plain, Which::Anno117, &whose);
        let of = |name: &str| {
            let own = own.iter().find(|own| own.name == name).unwrap();
            own.files.iter().map(|own| own.rsplit('/').next().unwrap()).collect::<Vec<_>>()
        };
        assert_eq!(of("Arena"), ["stage_2.cfg", "two_lod0.rdm"]);
        assert_eq!(of("Theatre"), ["play.cfg", "play_big.cfg", "one_lod0.rdm"]);
        // What only has its name goes with it too, and what nobody has is a row for itself.
        assert_eq!(of("crowd"), ["crowd.cfg", "crowd_diff_0.dds"]);
        assert_eq!(of("stage_0"), ["stage_0.cfg", "stage_0.ifo", "bricks_diff_0.dds"]);
        assert_eq!(of("old_diff_0.dds"), ["old_diff_0.dds", "old_norm_0.dds"]);
        assert_eq!(own.len(), 5);
    }

    #[test]
    fn a_file_is_named_without_its_folder() {
        let lead = of_file("data/graphics/ships/clipper.cfg");
        assert_eq!([lead.name.as_str(), &lead.section], ["clipper", OTHERS]);
        assert_eq!(of_file("data/a/wall_0.dds").name, "wall_0.dds");
    }

    #[test]
    fn files_are_under_what_they_belong_to() {
        let mill = "data/g/mill/mill.cfg";
        let thing = Lead {
            name: "Mill".into(),
            section: "Food".into(),
            files: vec![mill.into()],
            ..Lead::default()
        };
        let plain = [
            "data/a/wall_diff_0.dds",
            "data/b/wall_diff_0.dds",
            "data/g/mill/maps/mill_diff_0.dds",
        ];
        let own = grouped(vec![thing, of_file("data/a/wall.cfg")], &plain, Which::Anno1800, NOBODY);
        let files: Vec<usize> = own.iter().map(|own| own.files.len()).collect();
        assert_eq!((own.len(), files), (3, vec![2, 2, 1]));
        assert_eq!([own[0].files[1].as_str(), &own[1].files[1]], [plain[2], plain[0]]);
        assert_eq!(own[1].name, "wall");
    }

    #[test]
    fn the_maps_of_an_island_stand_under_it() {
        let folder = "data/p/islands/pool/roman_island_01/_gamedata/roman_island_01";
        let plain = [
            "data/a/wall_diff_0.dds".to_owned(),
            format!("{folder}/mapimage.png"),
            format!("{folder}/tintmaps/0/1x1.dds"),
            format!("{folder}/tintmaps/1/1x1.dds"),
            "data/p/islands/pool/roman_island_02/_gamedata/roman_island_02/tintmaps/0/1x1.dds"
                .into(),
        ];
        let plain: Vec<&str> = plain.iter().map(String::as_str).collect();
        let own = grouped(Vec::new(), &plain, Which::Anno117, NOBODY);
        let rows: Vec<_> = own.iter().map(|own| (own.section.as_str(), own.files.len())).collect();
        assert_eq!(rows, [(OTHERS, 1), (ISLANDS, 3), (ISLANDS, 1)]);
        assert_eq!([own[1].name.as_str(), &own[2].name], ["Roman island 01", "Roman island 02"]);
        assert_eq!(own[1].files[0], plain[1]); // a picture of the whole island opens
        assert_eq!(island("data/a/_gamedata/x.dds"), None); // no folder of an island below it
    }

    #[test]
    fn rows_that_would_read_the_same_are_told_apart() {
        let plain = [
            "data/base/graphics/roman/units/ships/flagship_01/modules/back_m_01.rdm",
            "data/base/graphics/skins/skin_01_caeso/roman/units/ships/flagship_01/modules/back_m_01.rdm",
            "data/base/graphics/skins/skin_02_gold/roman/units/ships/flagship_01/modules/back_m_01.rdm",
            "data/base/graphics/x/wall-01.rdm",
            "data/base/graphics/x/wall_01.rdm",
        ];
        let own = grouped(Vec::new(), &plain, Which::Anno117, NOBODY);
        let rows: HashSet<String> = own.iter().map(|own| written(own, Which::Anno117)).collect();
        assert_eq!((own.len(), rows.len()), (5, 5), "{rows:?}");
        let labels: Vec<&str> = own.iter().map(|own| own.label.as_str()).collect();
        assert_eq!(labels[..3], ["Roman", "Skin 01 caeso", "Skin 02 gold"]);
        assert_eq!(labels[3..], ["wall-01.rdm", "wall_01.rdm"]); // no folder tells these apart
        // Two islands of one name, in two additions to the game.
        let plain = ["data/dlc01/a/_gamedata/isle/1.dds", "data/dlc02/a/_gamedata/isle/1.dds"];
        let own = grouped(Vec::new(), &plain, Which::Anno1800, NOBODY);
        assert_eq!([own[0].name.as_str(), &own[1].name], ["Isle · DLC 1", "Isle · DLC 2"]);
    }

    #[test]
    fn only_the_looks_of_the_game_are_looks() {
        let thing = Lead {
            name: "Celtic banner".into(),
            section: "Prop".into(),
            files: vec!["data/g/cloth/celtic_banner_01.cfg".into()],
            looks: 1,
            ..Lead::default()
        };
        let loose =
            [of_file("data/g/cloth/banderole_01.cfg"), of_file("data/g/cloth/curtain_04.cfg")];
        let found: Vec<Lead> = [thing].into_iter().chain(loose).collect();
        let own = grouped(
            found,
            &["data/g/cloth/maps/celtic_banner_01_diff_0.dds"],
            Which::Anno117,
            NOBODY,
        );
        let banner = own.iter().find(|own| own.section == "Prop").unwrap();
        assert_eq!(banner.looks, 1);
        // Of two looks one is left by a filter: the other files do not count for it.
        let two = Lead {
            files: vec!["a/x.cfg".into(), "b/y.cfg".into(), "b/z.cfg".into()],
            looks: 2,
            ..Lead::default()
        };
        assert_eq!(thin(&[two], |own| own.starts_with("b/"))[0].looks, 1);
    }

    /// ANNO_GAMES: folders, `;` between them. ANNO_LIST: where the whole list of each game is
    /// written, a row a line: section, what is written, label, number of the asset, its files.
    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn no_two_rows_of_a_section_read_the_same() {
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            let endings = KINDS[0].1.iter().map(|own| own.to_string()).collect();
            let limits =
                Limits { endings, folder: String::new(), archive: String::new(), hides_low: true };
            let began = std::time::Instant::now();
            let leads = all(&shelf, "", &limits);
            let took = began.elapsed();
            let which = shelf.which();
            if let Ok(to) = std::env::var("ANNO_LIST") {
                let line = |own: &Lead| {
                    let guid = own.guid.map_or(String::new(), |own| own.to_string());
                    let (shown, files) = (written(own, which), own.files.join("|"));
                    format!(
                        "{}\t{shown}\t{}\t{guid}\t{}\t{files}",
                        own.section, own.label, own.looks
                    )
                };
                let lines: Vec<String> = leads.iter().map(line).collect();
                std::fs::write(format!("{to}_{which:?}.tsv"), lines.join("\n")).unwrap();
            }
            let mut rows = HashMap::<(&str, String), usize>::new();
            for own in leads.iter() {
                *rows.entry((&own.section, written(own, which))).or_default() += 1;
            }
            let twice: usize = rows.values().filter(|&&own| own > 1).sum();
            let marked = leads.iter().filter(|own| own.section != OTHERS && own.looks > 1).count();
            let islands = leads.iter().filter(|own| own.section == ISLANDS).count();
            println!(
                "{folder}: {} rows in {took:.1?}, {islands} islands, {marked} things with several \
                 looks, {twice} rows read like another",
                leads.len()
            );
            assert_eq!(twice, 0, "{folder}");
            // The Arena of the campaign has its folder together with the Colosseum.
            if which == Which::Anno117 {
                let arena = leads.iter().find(|own| own.guid == Some(97849)).unwrap();
                let is_other = |own: &&String| {
                    ["crowd", "naumachia", "coliseum_stage_0", "no_event"]
                        .iter()
                        .any(|one| own.contains(one))
                };
                assert_eq!(arena.files.iter().find(is_other), None);
                // Without the simpler models and what else this list hides.
                assert!(arena.files.len() > 10, "{}", arena.files.len());
            }
        }
    }

    #[test]
    #[ignore = "reads the installed games of ANNO_GAMES"]
    fn no_two_rows_read_the_same_whatever_is_listed() {
        let mut alike = 0;
        for folder in std::env::var("ANNO_GAMES").unwrap().split(';') {
            let shelf = Shelf::read(folder.as_ref()).unwrap();
            for ((name, endings), hides_low) in
                KINDS.iter().flat_map(|own| [(own, true), (own, false)])
            {
                let endings = endings.iter().map(|own| own.to_string()).collect();
                let limits =
                    Limits { endings, folder: String::new(), archive: String::new(), hides_low };
                let leads = all(&shelf, "", &limits);
                let mut rows = HashMap::<(&str, String), Vec<&Lead>>::new();
                for own in &leads {
                    let shown = if own.section == OTHERS {
                        row(&shelf, &own.files[0], &own.label)
                    } else {
                        own.name.clone()
                    };
                    rows.entry((&own.section, shown)).or_default().push(own);
                }
                let twice: Vec<_> = rows.iter().filter(|own| own.1.len() > 1).collect();
                let many: usize = twice.iter().map(|own| own.1.len()).sum();
                println!(
                    "{:?}, {name}, simpler copies {}: {} rows, {many} read like another",
                    shelf.which(),
                    if hides_low { "hidden" } else { "shown" },
                    leads.len()
                );
                for ((section, shown), own) in twice.iter().take(3) {
                    println!("  {section}: {shown}: {} and {}", own[0].files[0], own[1].files[0]);
                }
                alike += many;
            }
        }
        assert_eq!(alike, 0);
    }

    #[test]
    fn a_loose_file_is_found_by_what_its_row_shows() {
        let file = "data/dlc01/graphics/roman/institution_01/maps/institution_01_lod2_diff_0.dds";
        let has = |asked: &str| Query::of(asked).unwrap().has(file);
        for which in [Which::Anno1800, Which::Anno117] {
            let row = title::row(file, which, "");
            let shown = row.split_once("  ").unwrap().1.split("  · ").next().unwrap();
            assert!(has(shown), "{row}");
        }
        assert!(has("Institution 01 (diff) [LOD2]") && has("diff-institution"));
        assert!(!has("Institution 01 (norm) [LOD2]"));
    }

    #[test]
    fn a_loose_file_answers_to_a_pattern_or_a_path() {
        let has = |asked: &str, file: &str| Query::of(asked).unwrap().has(file);
        assert!(has("*_diff_0.dds", "data/a/maps/barn_diff_0.dds"));
        // The words alone are there, in another order.
        assert!(!has("*_diff_0.dds", "data/diff_0/maps/barn.dds"));
        assert!(has("barn?diff", "data/a/barn_diff_0.dds") && !has("barn?diff", "a/barn_x_diff"));
        // A path begins at a folder, wherever that is, and not within the name of one.
        assert!(has("roman/maps", "data/roman/maps/a.dds"));
        assert!(has("Roman\\maps", "data/roman/maps/a.dds"));
        assert!(!has("roman/maps", "data/old_roman/maps/a.dds"));
    }

    #[test]
    fn a_thing_brings_what_belongs_to_it_by_name() {
        let thing = |file: &str| Lead {
            name: "Stage Theater".into(),
            section: "Culture".into(),
            files: vec![file.into()],
            ..Lead::default()
        };
        let query = Query::of("vista").unwrap(); // a word of its name that no path has
        let own = Named::new(&[thing("data/g/play/play.cfg"), of_file("data/g/x/x.cfg")], &query);
        let has = |file: &str| own.has(file, &parts());
        assert!(has("data/g/play/maps/play_diff_0.dds") && has("shared/g/play/rdm/play_lod1.rdm"));
        assert!(!has("data/g/play/maps/tree_diff_0.dds") && !has("data/g/play/bench/bench.rdm"));
        assert!(!has("data/g/x/x_diff_0.dds")); // no thing: it was found by its path
        // Found by its path, its files answer by theirs.
        let own = Named::new(&[thing("data/g/vista/play.cfg")], &query);
        assert!(own.keys.is_empty() && own.folders.is_empty());
    }

    #[test]
    fn simpler_copies_are_told_by_their_name() {
        assert!(is_low("a/barn_lod3.rdm") && is_low("a/barn_lod1"));
        assert!(!is_low("a/barn_lod0.rdm") && !is_low("a/barn_lod1_old.rdm"));
    }

    #[test]
    fn kinds_are_told_by_their_ending() {
        let own = |kind: usize| KINDS[kind].1.iter().map(|&own| own.into()).collect::<Vec<_>>();
        assert!(is_of("a/b.dds", &own(3)) && !is_of("a/b.cfg", &own(3)));
        assert!(is_of("a/b", &own(6)) && !is_of("a/b", &own(0)));
    }

    #[test]
    fn a_folder_is_whole_or_a_part_of_a_name() {
        let all = || vec![of_file("data/roman/a.cfg"), of_file("data/romantic/b.cfg")];
        assert_eq!(in_folder(all(), "data/roman").len(), 1);
        assert_eq!(in_folder(all(), "roma").len(), 2);
        assert_eq!(in_folder(all(), "celtic").len(), 0);
        assert_eq!(in_folder(all(), "").len(), 2);
    }
}
