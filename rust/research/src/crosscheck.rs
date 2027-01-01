//! Our Rust code beside the shipped files and the exe of each game (tools/audits/audit_crosscheck.py and
//! audit_readers.py). Every row is a place to look at, not a proven fault. The exe addresses in our code have a
//! question of their own (proof.rs), classes and their tables are in Binary Ninja (rust/binja), and the names that end
//! in Manager stand in docs/<game>/engine/names.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use anno_files::game::{Game, Which};

use crate::exe::Exe;
use crate::kinds::{self, ASSETS, Kinds};
use crate::serializers::{self, Shipped, Took};
use crate::sources::{self, Literal};
use crate::tags;

/// These name what they look for in an exe.
const LOOKS_UP: [&str; 3] = ["research", "binja", "binja-host"];
/// Our readers that take only whole numbers (cfg.rs).
const WHOLE: [&str; 1] = ["bits"];
const KINDS: [&str; 5] = ["path-missing", "name-unknown", "value-kind", "ignored", "unread"];
const LISTED: usize = 12; // names in one row

struct Side {
    number: &'static str,
    files: HashSet<String>,
    folders: HashSet<String>,
    kinds: Kinds,
    unread: Vec<String>,
    exe: Exe,
    /// Where each shipped tag stands in the exe, and the functions that take it.
    names: HashMap<String, Vec<u64>>,
    takers: BTreeMap<String, BTreeSet<u64>>,
    /// Pointers to a tag in the data.
    listed: HashSet<String>,
}

impl Side {
    fn open(folder: &Path, exe: impl Fn(&str) -> Result<Exe, String>) -> Result<Self, String> {
        let game = Game::open(folder)?;
        let number = match game.which {
            Which::Anno1800 => "1800",
            Which::Anno117 => "117",
        };
        let files: HashSet<String> = game.names().map(str::to_lowercase).collect();
        let mut folders = HashSet::new();
        for file in &files {
            let mut own = file.as_str();
            while let Some((folder, _)) = own.rsplit_once('/') {
                if !folders.insert(folder.to_owned()) {
                    break;
                }
                own = folder;
            }
        }
        let (mut kinds, mut unread) = (Kinds::default(), Vec::new());
        for (name, bytes) in game.all(kinds::is_read) {
            match bytes {
                Ok(bytes) => kinds.join(Kinds::of(&name, &bytes)),
                Err(why) => unread.push(format!("{name}: {why}")),
            }
        }
        let exe = exe(number)?;
        let all: Vec<String> = kinds.tags.keys().cloned().collect();
        let names = tags::names(&exe, &all);
        let sites = tags::sites(&exe, &names);
        let mut takers: BTreeMap<String, BTreeSet<u64>> = BTreeMap::new();
        for (name, places) in &names {
            for site in places.iter().filter_map(|own| sites.get(own)).flatten() {
                takers.entry(name.clone()).or_default().insert(exe.owner(site.address));
            }
        }
        let shipped: Shipped = kinds
            .tags
            .iter()
            .map(|own| (own.0.clone(), own.1.kinds.keys().cloned().collect()))
            .collect();
        let (tables, _) = serializers::tables(&exe, &shipped);
        let listed = tables.into_iter().flat_map(|own| own.entries).map(|own| own.1).collect();
        Ok(Self { number, files, folders, kinds, unread, exe, names, takers, listed })
    }

    fn has_path(&self, text: &str) -> bool {
        let plain = text.trim_end_matches('/');
        let (stem, ending) = plain.rsplit_once('.').unwrap_or((plain, ""));
        let made = |own: &str| self.files.contains(&format!("{stem}{own}"));
        self.files.contains(plain)
            || self.folders.contains(plain)
            || !ending.is_empty() && ["_0.dds", ".dds", ".rdm", ".fxo"].into_iter().any(made)
            || ending.is_empty()
                && self.files.iter().chain(&self.folders).any(|own| own.starts_with(plain))
    }

    /// Which of these names in lower case stand in the exe, whatever letters are large there.
    fn holds(&self, wanted: &HashSet<String>) -> HashSet<String> {
        let words = self.exe.data.split(|own| !(0x21..0x7F).contains(own));
        let own = words.filter(|own| own.len() > 1 && own.len() < 80);
        own.filter_map(|own| std::str::from_utf8(own).ok())
            .map(str::to_lowercase)
            .filter(|own| wanted.contains(own))
            .collect()
    }
}

type Row = (&'static str, String, String, String);

/// The names in a text that our code can mean: `node.child` and `a/b` are several.
fn named(text: &str) -> Vec<String> {
    if text.contains([' ', '\\']) || text.to_lowercase().starts_with("data/") {
        return Vec::new();
    }
    let is_name = |own: &&str| {
        own.starts_with(|own: char| own.is_ascii_alphabetic() || own == '_')
            && own.chars().all(|own| own.is_ascii_alphanumeric() || "_-".contains(own))
    };
    let mut all: Vec<String> = Vec::new();
    all.extend(text.split(['/', '.', '[', ']', '@']).filter(is_name).map(str::to_lowercase));
    all.push(text.to_lowercase());
    all.dedup();
    all
}

/// `Rotation.x` counts as named by `Rotation`.
fn is_named(ours: &HashSet<String>, tag: &str) -> bool {
    let tag = tag.to_lowercase();
    ours.contains(&tag) || ours.contains(tag.split('.').next().unwrap_or(""))
}

fn missing_paths(code: &[Literal], sides: &[Side], rows: &mut Vec<Row>) {
    for own in code {
        let text = own.text.to_lowercase().replace('\\', "/");
        let is_path = (text.starts_with("data/") || text.starts_with("shared/"))
            && text.chars().all(|own| own.is_ascii_alphanumeric() || "_./- ".contains(own));
        if is_path && !sides.iter().any(|side| side.has_path(&text)) {
            let about = format!("in no archive of these games (handed to {})", own.call);
            rows.push(("path-missing", own.place.clone(), own.text.clone(), about));
        }
    }
}

/// Names that no file and no exe has. A function reads tags when most of the names that it is handed are tags.
fn unknown_names(code: &[Literal], sides: &[Side], rows: &mut Vec<Row>) {
    let lower = |own: &String| own.to_lowercase();
    let shipped: HashSet<String> =
        sides.iter().flat_map(|side| side.kinds.tags.keys().map(lower)).collect();
    let others: HashSet<String> =
        sides.iter().flat_map(|side| side.kinds.names.iter().map(lower)).collect();
    let file = |own: &Literal| own.place.split(':').next().unwrap_or("").to_owned();
    let mut handed: HashMap<(String, &str), HashSet<String>> = HashMap::new();
    for own in code.iter().filter(|own| !own.call.is_empty()) {
        handed.entry((file(own), &own.call)).or_default().extend(named(&own.text));
    }
    let is_reader = |own: &Literal| {
        let all = handed.get(&(file(own), own.call.as_str()));
        all.is_some_and(|all| {
            all.len() >= 3
                && all.iter().filter(|own| shipped.contains(*own)).count() * 2 > all.len()
        })
    };
    let mut open: Vec<(String, &Literal)> = Vec::new();
    for own in code.iter().filter(|own| is_reader(own)) {
        let names = named(&own.text);
        let is_known = |own: &String| shipped.contains(own) || others.contains(own);
        // One of its parts can be known by itself.
        if !names.iter().any(is_known) {
            open.extend(names.into_iter().next().map(|name| (name, own)));
        }
    }
    let wanted: HashSet<String> = open.iter().map(|own| own.0.clone()).collect();
    let held: HashSet<String> = sides.iter().flat_map(|side| side.holds(&wanted)).collect();
    for (name, own) in open.into_iter().filter(|own| !held.contains(&own.0)) {
        let about = format!("not in the files or the exe of these games (handed to {})", own.call);
        rows.push(("name-unknown", own.place.clone(), name, about));
    }
}

fn fractions(code: &[Literal], sides: &[Side], rows: &mut Vec<Row>) {
    for own in code.iter().filter(|own| WHOLE.contains(&own.call.as_str())) {
        let name = own.text.to_lowercase();
        let mut found = Vec::new();
        for side in sides {
            for (tag, about) in side.kinds.tags.iter().filter(|own| own.0.to_lowercase() == name) {
                for (ending, kinds) in &about.kinds {
                    if let Some(count) = kinds.get("float") {
                        let all: usize = kinds.values().sum();
                        found
                            .push(format!("Anno {} {ending} {tag}: {count} of {all}", side.number));
                    }
                }
            }
        }
        if !found.is_empty() {
            let about = format!("{}() but files hold fractions: {}", own.call, found.join("; "));
            rows.push(("value-kind", own.place.clone(), name, about));
        }
    }
}

/// Tags that the exe knows, that are switched on in the files of what is drawn, and that our code never names.
fn ignored(side: &Side, ours: &HashSet<String>, rows: &mut Vec<Row>) {
    for (name, tag) in &side.kinds.tags {
        let held: Vec<String> =
            ASSETS.iter().filter_map(|&own| Some(format!("{} {own}", tag.set.get(own)?))).collect();
        let is_taken = side.takers.contains_key(name) || side.listed.contains(name);
        if !held.is_empty() && is_taken && !is_named(ours, name) {
            let about = format!("{}; e.g. {}", held.join(", "), tag.example.0);
            rows.push(("ignored", format!("Anno {}", side.number), name.clone(), about));
        }
    }
}

/// The functions of the exe that take tags which our code mostly names, with those that it does not.
fn unread(side: &Side, ours: &HashSet<String>, rows: &mut Vec<Row>) {
    let mut by_function: BTreeMap<u64, Vec<&String>> = BTreeMap::new();
    for (tag, functions) in &side.takers {
        functions.iter().for_each(|&own| by_function.entry(own).or_default().push(tag));
    }
    for (function, all) in by_function.iter().filter(|own| own.1.len() >= 4) {
        let files = |tag: &String| side.kinds.tags[tag].files;
        let mut open: Vec<&String> =
            all.iter().copied().filter(|own| !is_named(ours, own)).collect();
        if open.is_empty() || (all.len() - open.len()) * 2 < all.len() {
            continue;
        }
        open.sort_by_key(|own| std::cmp::Reverse(files(own)));
        let names: Vec<String> =
            open.iter().take(LISTED).map(|own| format!("{own} ({} files)", files(own))).collect();
        let place = format!("Anno {} {function:#x}", side.number);
        let what = format!("{} of {} tags", open.len(), all.len());
        rows.push(("unread", place, what, names.join(", ")));
    }
}

fn hexes<'a>(all: impl IntoIterator<Item = &'a u64>, most: usize) -> String {
    all.into_iter().take(most).map(|own| format!("{own:#x}")).collect::<Vec<_>>().join(" ")
}

/// Where our code names each tag, in lower case.
fn uses(code: &[Literal]) -> HashMap<String, Vec<&str>> {
    let mut found: HashMap<String, Vec<&str>> = HashMap::new();
    for own in code {
        named(&own.text)
            .into_iter()
            .for_each(|name| found.entry(name).or_default().push(&own.place));
    }
    found
}

fn tags_of(side: &Side, uses: &HashMap<String, Vec<&str>>) -> String {
    let mut text = String::from(
        "tag\tfiles\ttimes\tkinds\texample_file\texample\tin_exe\tfunctions\tour_code\n",
    );
    let mut all: Vec<_> = side.kinds.tags.iter().collect();
    all.sort_by_key(|own| std::cmp::Reverse(own.1.files));
    for (name, tag) in all {
        let is = match (side.takers.contains_key(name), side.listed.contains(name)) {
            (true, _) => "taken",
            (_, true) => "in a table",
            _ if side.names.contains_key(name) => "there",
            _ => "no",
        };
        let own = uses
            .get(&name.to_lowercase())
            .map_or(String::new(), |all| all.iter().take(6).copied().collect::<Vec<_>>().join(" "));
        let _ = writeln!(
            text,
            "{name}\t{}\t{}\t{}\t{}\t{}\t{is}\t{}\t{own}",
            tag.files,
            tag.times,
            tag.told(),
            tag.example.0,
            tag.example.1.replace(['\t', '\n', '\r'], " "),
            hexes(side.takers.get(name).into_iter().flatten(), 8),
        );
    }
    text
}

/// What every function of the exe reads by name, and which functions read the values of each kind.
fn readers_of(side: &Side, ours: &HashSet<String>) -> (String, String) {
    let functions: BTreeSet<u64> = side.takers.values().flatten().copied().collect();
    let took = serializers::took(&side.exe, &functions, side.number == "117");
    let mut text = String::from("function\tname\tfield\tcall\tkind\tfiles\tour_code\n");
    let mut typed: BTreeMap<u64, (usize, BTreeMap<&str, usize>)> = BTreeMap::new();
    for Took { function, name, call, field, .. } in took {
        let Some(tag) = side.kinds.tags.get(&name) else { continue };
        let kind = tag.main_kind();
        if let Some(call) = call {
            let own = typed.entry(call).or_default();
            own.0 += 1;
            *own.1.entry(kind).or_default() += 1;
        }
        let _ = writeln!(
            text,
            "{function:#x}\t{name}\t{}\t{}\t{kind}\t{}\t{}",
            field.unwrap_or_default(),
            call.map_or(String::new(), |own| format!("{own:#x}")),
            tag.files,
            if is_named(ours, &name) { "yes" } else { "" }
        );
    }
    let mut all: Vec<_> = typed.into_iter().collect();
    all.sort_by_key(|own| std::cmp::Reverse(own.1.0));
    let mut calls = String::from("function\tnames\tkinds\n");
    for (call, (count, kinds)) in all {
        let kinds: Vec<_> = kinds.iter().map(|own| format!("{}:{}", own.0, own.1)).collect();
        let _ = writeln!(calls, "{call:#x}\t{count}\t{}", kinds.join(" "));
    }
    (text, calls)
}

/// One name in the files, the exe and our code.
fn where_is(name: &str, sides: &[Side], uses: &HashMap<String, Vec<&str>>) -> String {
    let mut text = format!("== {name}\n");
    let lower = name.to_lowercase();
    for side in sides {
        let known: Vec<_> =
            side.kinds.tags.iter().filter(|own| own.0.to_lowercase() == lower).collect();
        if known.is_empty() {
            let _ = writeln!(text, "Anno {}: no such tag", side.number);
        }
        for (tag, about) in known {
            let _ = writeln!(
                text,
                "Anno {} {tag}: {} files, {} times, {}, e.g. {} = {:?}\n    exe: at {}; taken in {}{}",
                side.number,
                about.files,
                about.times,
                about.told(),
                about.example.0,
                about.example.1,
                hexes(side.names.get(tag).into_iter().flatten(), 6),
                hexes(side.takers.get(tag).into_iter().flatten(), 12),
                if side.listed.contains(tag) { "; in a table of names" } else { "" }
            );
        }
    }
    let own = uses.get(&lower).map_or("never named".into(), |own| own.join(", "));
    text + &format!("our code: {own}\n")
}

/// *wanted*: names to tell about; none: the lists are written into the folder *out*.
pub fn told(
    rust: &Path,
    out: &Path,
    games: &[&Path],
    wanted: &[String],
    exe: impl Fn(&str) -> Result<Exe, String>,
) -> Result<String, String> {
    let code = sources::all(rust, &LOOKS_UP)?;
    let sides = games.iter().map(|own| Side::open(own, &exe)).collect::<Result<Vec<_>, _>>()?;
    let uses = uses(&code);
    if !wanted.is_empty() {
        return Ok(wanted.iter().map(|own| where_is(own, &sides, &uses)).collect());
    }
    let ours: HashSet<String> = uses.keys().cloned().collect();
    let mut rows = Vec::new();
    missing_paths(&code, &sides, &mut rows);
    unknown_names(&code, &sides, &mut rows);
    fractions(&code, &sides, &mut rows);
    for side in &sides {
        ignored(side, &ours, &mut rows);
        unread(side, &ours, &mut rows);
    }
    rows.sort_by_key(|own| KINDS.iter().position(|kind| *kind == own.0));
    let save = |name: String, text: &str| {
        let path = out.join(name);
        std::fs::write(&path, text).map_err(|why| format!("{}: {why}", path.display()))
    };
    std::fs::create_dir_all(out).map_err(|why| format!("{}: {why}", out.display()))?;
    let mut text = String::from("kind\tplace\tsubject\tabout\n");
    for (kind, place, what, about) in &rows {
        let _ = writeln!(text, "{kind}\t{place}\t{what}\t{about}");
    }
    save("findings.tsv".into(), &text)?;
    let mut told = format!("{} texts in our code\n", code.len());
    for side in &sides {
        save(format!("tags-{}.tsv", side.number), &tags_of(side, &uses))?;
        let (reads, typed) = readers_of(side, &ours);
        save(format!("reads-{}.tsv", side.number), &reads)?;
        save(format!("typed-{}.tsv", side.number), &typed)?;
        side.unread.iter().for_each(|own| told += &format!("NOT READ {own}\n"));
        let _ = writeln!(
            told,
            "Anno {}: {} tags, {} in the exe, {} of them taken by code, {} only in tables",
            side.number,
            side.kinds.tags.len(),
            side.names.len(),
            side.takers.len(),
            side.listed.iter().filter(|own| !side.takers.contains_key(*own)).count()
        );
    }
    for kind in KINDS {
        let _ = writeln!(told, "  {kind}: {}", rows.iter().filter(|own| own.0 == kind).count());
    }
    let _ = writeln!(told, "-> {}", out.display());
    Ok(told)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_in_a_text() {
        assert_eq!(named("Rotation.x"), ["rotation", "x", "rotation.x"]);
        assert_eq!(named("cGlow"), ["cglow"]);
        assert!(named("two words").is_empty() && named("data/a/b.cfg").is_empty());
        let ours = HashSet::from(["rotation".to_owned()]);
        assert!(is_named(&ours, "Rotation.y") && !is_named(&ours, "Scale"));
    }
}
