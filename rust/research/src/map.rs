//! The map of an exe: every group of settings with its number, its class, the functions that give it out, its fields and
//! who uses each. Built once for a build of the game and kept beside the exe (`<exe>.map`), never in the repository. With
//! it `short` and `code` can say `Walking.LeaningMaxAngle` where they said `+0x5c`.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread;

use crate::blocks::Read;
use crate::calls::Calls;
use crate::consumers::{self, Lost};
use crate::exe::{Exe, number};
use crate::formula::{Id, Node};
use crate::groups::Groups;
use crate::lift::{Event, Target};

const FORM: &str = "1"; // of the file; another one is made anew
const FIRST: usize = 3; // functions that are named
const ANY: &str = "Building"; // a group that the list of names has in it

static MAP: OnceLock<Map> = OnceLock::new();

/// A group as the map has it.
#[derive(Default)]
pub struct Group {
    pub name: String,
    reader: u64,
    /// By field: its tags, and the functions that use it.
    pub fields: BTreeMap<i64, (String, Vec<u64>)>,
}

#[derive(Default)]
pub struct Map {
    groups: HashMap<usize, Group>,
    /// What gives a group out, and which.
    getters: HashMap<u64, usize>,
}

/// Where the map of the exe at *path* lies: beside it, or in *tools* when the exe is that of the installed game.
pub fn file(path: &Path, tools: Option<&Path>) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let folder = tools.or(path.parent()).unwrap_or(Path::new("."));
    folder.join(format!("{name}.map"))
}

/// What tells one build from another: its size and when it was linked.
pub fn build(exe: &Exe) -> String {
    let at = number(&exe.data, 0x3C).map_or(0, |own| u32::from_le_bytes(own) as usize);
    let when = number(&exe.data, at + 8).map_or(0, u32::from_le_bytes);
    format!("{FORM} {} {when:x}", exe.data.len())
}

fn listed(all: impl IntoIterator<Item = u64>) -> String {
    all.into_iter().map(|own| format!("{own:x}")).collect::<Vec<_>>().join(" ")
}

/// Writes the map of *exe*, and says what is in it and what was lost.
pub fn write(exe: &Exe, to: &Path) -> Result<String, String> {
    let calls = Calls::of(exe);
    let groups = Groups::of(exe, ANY)?;
    let count = groups.names.len();
    let (factory, classes) =
        groups.classes(exe, &calls).ok_or("no factory that makes a class for each number")?;
    let getters = groups.all_getters(exe, &calls);
    let next = AtomicUsize::new(0);
    let parts: Mutex<BTreeMap<usize, String>> = Mutex::default();
    let sums: Mutex<[usize; 6]> = Mutex::default();
    let losses: Mutex<BTreeMap<Lost, usize>> = Mutex::default();
    let one = |at: usize| {
        let class = classes[at];
        let reader = class.and_then(|own| own.reader(exe));
        let none = (Vec::new(), Vec::new());
        let (own, inside) = getters.get(&at).unwrap_or(&none);
        let found = consumers::of(exe, &calls, own);
        let (names, without) =
            reader.map_or_else(Default::default, |own| consumers::names(exe, own));
        let mut text = format!(
            "group\t{at}\t{}\t{}\t{:x}\t{:x}\t{}\t{}\n",
            groups.names[at],
            class.map_or(0, |own| own.size),
            class.and_then(|own| own.table).unwrap_or(0),
            reader.unwrap_or(0),
            listed(own.iter().copied()),
            listed(inside.iter().copied()),
        );
        let fields: BTreeSet<i64> =
            names.keys().copied().chain(found.uses.iter().map(|own| own.field)).collect();
        for field in &fields {
            let name = names.get(field).map_or(String::new(), |own| own.join(","));
            let functions: BTreeSet<u64> =
                found.at(*field, 1).iter().map(|own| own.function).collect();
            let _ = writeln!(text, "field\t{at}\t{field:x}\t{name}\t{}", listed(functions));
        }
        if !without.is_empty() {
            let _ = writeln!(text, "nowhere\t{at}\t{}", without.join(","));
        }
        let mut lost: BTreeMap<Lost, usize> = BTreeMap::new();
        found.lost.iter().for_each(|own| *lost.entry(own.0).or_default() += 1);
        for (why, count) in &lost {
            let _ = writeln!(text, "lost\t{at}\t{}\t{count}", why.said());
        }
        let mut sums = sums.lock().expect("the sums");
        for (sum, more) in sums.iter_mut().zip([
            usize::from(reader.is_some()),
            usize::from(!own.is_empty()),
            names.values().map(Vec::len).sum(),
            without.len(),
            names.keys().filter(|own| !found.at(**own, 1).is_empty()).count(),
            usize::from(!inside.is_empty()),
        ]) {
            *sum += more;
        }
        let mut losses = losses.lock().expect("the losses");
        lost.into_iter().for_each(|own| *losses.entry(own.0).or_default() += own.1);
        parts.lock().expect("the parts").insert(at, text);
    };
    let cores = thread::available_parallelism().map_or(1, |own| own.get());
    thread::scope(|scope| {
        for _ in 0..cores.div_ceil(2) {
            scope.spawn(|| {
                while let Some(at) =
                    Some(next.fetch_add(1, Ordering::Relaxed)).filter(|own| *own < count)
                {
                    one(at);
                }
            });
        }
    });
    let text: String = parts.into_inner().expect("the parts").into_values().collect();
    // Two that ask at the same time both write, each a file of its own, and the last one stays.
    let own = to.with_extension(format!("map{}", std::process::id()));
    std::fs::write(&own, format!("map\t{}\n{text}", build(exe)))
        .and_then(|()| std::fs::rename(&own, to))
        .map_err(|why| format!("{}: {why}", to.display()))?;
    let [readers, given, named, nowhere, used, inside] = sums.into_inner().expect("the sums");
    let mut told = format!(
        "{count} groups of settings, made by {factory:#x}, looked up by {:#x}\n  {readers} have a class with a reader; \
         {given} are given out by a function of their own, {inside} are also looked up in the middle of another\n  \
         {named} tags with their field, {nowhere} whose field the reader does not show\n  {used} of the named fields are \
         used by at least one function that was followed\n",
        groups.lookup
    );
    for (why, count) in losses.into_inner().expect("the losses") {
        let _ = writeln!(told, "  not followed, {}: {count} places", why.said());
    }
    let _ = writeln!(told, "written: {}", to.display());
    Ok(told)
}

/// Is *tag* one of the *names* that share a field?
fn is_tag(names: &str, tag: &str) -> bool {
    names.split(',').any(|own| own.eq_ignore_ascii_case(tag))
}

impl Map {
    fn read(text: &str, build: &str) -> Option<Self> {
        let mut lines = text.lines();
        lines.next().filter(|own| own.strip_prefix("map\t") == Some(build))?;
        let mut found = Self::default();
        let addresses = |own: &str| -> Vec<u64> {
            own.split(' ').filter_map(|own| u64::from_str_radix(own, 16).ok()).collect()
        };
        for line in lines {
            let own: Vec<&str> = line.split('\t').collect();
            match own[..] {
                ["group", at, name, _, _, reader, getters, _] => {
                    let at = at.parse().ok()?;
                    let reader = u64::from_str_radix(reader, 16).ok()?;
                    let own = Group { name: name.into(), reader, ..Group::default() };
                    found.groups.insert(at, own);
                    found.getters.extend(addresses(getters).into_iter().map(|own| (own, at)));
                }
                ["field", at, field, name, functions] => {
                    let field = i64::from_str_radix(field, 16).ok()?;
                    let own = found.groups.get_mut(&at.parse().ok()?)?;
                    own.fields.insert(field, (name.into(), addresses(functions)));
                }
                _ => {}
            }
        }
        Some(found)
    }

    /// The group that the function at *address* gives out.
    pub fn given(&self, address: u64) -> Option<&Group> {
        self.groups.get(self.getters.get(&address)?)
    }

    /// What *reader* does with a tag: where it goes, and who uses it then: `-> [+0x5c] Walking; used in 3 functions: ...`.
    /// None: the map does not know that reader, or not that field.
    pub fn said(&self, reader: u64, tag: &str) -> Option<String> {
        let own = self.groups.values().find(|own| own.reader == reader)?;
        let (field, (_, uses)) = own.fields.iter().find(|own| is_tag(&own.1.0, tag))?;
        let first: Vec<String> = uses.iter().take(FIRST).map(|own| format!("{own:#x}")).collect();
        let first = if first.is_empty() { String::new() } else { format!(": {}", first.join(" ")) };
        let used = consumers::how_many(uses.len());
        Some(format!("-> [+{field:#x}] {}; {used}{first}", own.name))
    }
}

/// In one function: the calls that give out a group, by their place.
#[derive(Default)]
pub struct Given(HashMap<u64, &'static Group>);

impl Given {
    pub fn of(exe: &Exe, read: &Read) -> Self {
        let Some(map) = MAP.get().filter(|own| !own.getters.is_empty()) else {
            return Self::default();
        };
        let events = read.blocks.values().flat_map(|own| &own.events);
        let own = events.filter_map(|own| match own {
            Event::Call { at, target: Target::Known(target), .. } => {
                Some((*at, map.given(exe.jump(*target).unwrap_or(*target))?))
            }
            _ => None,
        });
        Self(own.collect())
    }

    /// The group that the call at *at* gives back.
    pub fn at(&self, at: u64) -> Option<&'static str> {
        self.0.get(&at).map(|own| &*own.name)
    }

    /// `Walking.LeaningMaxAngle`, where *address* counts straight from what a getter gave back. What comes by several
    /// ways gets no name.
    pub fn named(&self, read: &Read, address: Id) -> Option<String> {
        if self.0.is_empty() {
            return None;
        }
        let pool = &read.lifter.pool;
        let (mut own, more) = pool.split(address);
        while let Node::Kept(inside, _) = pool.node(own) {
            own = inside;
        }
        let Node::Back(at, 0) = pool.node(own) else { return None };
        let group = self.0.get(&at)?;
        let name = &group.fields.get(&more).filter(|own| !own.0.is_empty())?.0;
        Some(format!("{}.{name}", group.name))
    }
}

/// The map of *exe* in *file*. When there is none of this build, it is made now; that takes some seconds, once.
pub fn load(exe: &Exe, file: &Path) {
    let read = || Map::read(&std::fs::read_to_string(file).ok()?, &build(exe));
    let read = read().or_else(|| {
        match write(exe, file) {
            Ok(_) => eprintln!("the map of the settings was made: {}", file.display()),
            Err(why) => eprintln!("no names of settings: {why}"),
        }
        read()
    });
    let _ = MAP.set(read.unwrap_or_default());
}

pub fn loaded() -> Option<&'static Map> {
    MAP.get()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_map_is_read_as_it_was_written() {
        let text = "map\t1 2 3\ngroup\t7\tWalking\ta8\t10\t20\t30 31\t\nfield\t7\t5c\tLeaningMaxAngle\t40 41\n\
                    field\t7\t60\t\t\nlost\t7\tgiven back to the caller\t3\n";
        assert!(Map::read(text, "1 2 4").is_none());
        let own = Map::read(text, "1 2 3").unwrap();
        assert_eq!(own.given(0x31).unwrap().fields[&0x5C].0, "LeaningMaxAngle");
        assert!(own.given(0x40).is_none());
        let said = "-> [+0x5c] Walking; used in 2 functions: 0x40 0x41";
        assert_eq!(own.said(0x20, "LeaningMaxAngle").as_deref(), Some(said));
        assert_eq!(own.said(0x20, "Other"), None);
    }
}
