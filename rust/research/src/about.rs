//! One question for everything: what the settings files of the games, their exes, our notes and our code say of a name,
//! of an asset by its number, or of an address in an exe.
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::thread;

use crate::asset;
use crate::exe::Exe;
use crate::map;
use crate::meant;
use crate::name_tables;
use crate::property;
use crate::said::{self, Line};
use crate::settings::{self, Found, Place};
use crate::shown;
use crate::takers::{self, Taker};
use crate::unpacked::Shipped;
use crate::word::{Is, Word};

/// A game that is asked: its number, the folder that Steam installed, and its exe.
pub struct Asked {
    pub number: String,
    pub folder: PathBuf,
    pub exe: PathBuf,
}

/// How much is told.
pub struct How {
    /// Also the files of all objects, and the texts that only hold the word.
    pub is_all: bool,
    /// A few lines without samples.
    pub is_brief: bool,
    pub limit: usize,
}

/// Lists that `names` writes. They repeat what the exe says, and are looked through by themselves.
pub const LISTS: [&str; 1] = ["names"];
const CODE: [&str; 5] = [".rs", ".frag", ".vert", ".comp", ".glsl"];
/// What is no code of the viewer.
pub const NOT_OURS: [&str; 5] = ["target", "research", "binja", "binja-host", ".git"];
const COUNTS: usize = 8; // values that are told with how often they are there
const INSIDE: usize = 24; // elements inside of it whose readers are looked for
const SAME: usize = 6; // files that say the same are named
const TAKERS: usize = 3; // lines on the exe in a short answer
const SMALL: i64 = 0x400; // such numbers are everywhere in the code

fn counts(of: &HashMap<String, usize>) -> String {
    let mut all: Vec<_> = of.iter().collect();
    all.sort_by(|one, other| other.1.cmp(one.1).then(one.0.cmp(other.0)));
    let name = |own: &str| if own.is_empty() { "(nothing)".into() } else { own.to_owned() };
    let told: Vec<String> =
        all.iter().take(COUNTS).map(|(own, times)| format!("{} ({times})", name(own))).collect();
    let rest = all.len().saturating_sub(COUNTS);
    let rest = if rest > 0 { format!(" and {rest} others") } else { String::new() };
    told.join(", ") + &rest
}

/// The first *most* of the names, and how many more there are.
fn listed(names: &[&str], most: usize) -> String {
    let own = names.iter().take(most).copied().collect::<Vec<_>>().join(", ");
    match names.len().saturating_sub(most) {
        0 => own,
        more => format!("{own} and {more} more"),
    }
}

fn times(count: usize) -> String {
    if count == 1 { "once".into() } else { format!("{count} times") }
}

fn place(own: &Place, told: &mut String, is_named: bool) {
    let file = if is_named { format!("{} ", own.file) } else { String::new() };
    let _ = write!(told, "      {file}line {}", own.line);
    if let Some(asset) = &own.asset {
        let _ = write!(told, ", asset {} \"{}\" ({})", asset.guid, asset.name, asset.template);
    }
    if !own.within.is_empty() {
        let _ = write!(told, ", in {}", own.within.join(" > "));
    }
    told.push_str(":\n");
    own.text.iter().for_each(|line| *told += &format!("          {line}\n"));
    if own.left > 0 {
        let _ = writeln!(told, "          ({} more lines)", own.left);
    }
}

/// What a file says, or all files with one ending. *same*: those that say just the same.
fn in_files(own: &Found, same: &[&str], told: &mut String) {
    let short = own.short();
    let files = if own.files > 1 { format!(", {} files", own.files) } else { String::new() };
    let files = match same {
        [] => files,
        all => format!(" and just so in {}", listed(all, SAME)),
    };
    if own.elements > 0 {
        let _ = writeln!(told, "  {short}{files}: {} as an element", times(own.elements));
        if own.elements > 1 {
            let _ = writeln!(told, "      says: {}", counts(&own.values));
        }
    }
    if own.said > 0 {
        let _ = writeln!(
            told,
            "  {short}{files}: said {}, by {}",
            times(own.said),
            counts(&own.sayers)
        );
    }
    if own.templates.len() > 1 {
        let _ = writeln!(told, "      assets of the kinds: {}", counts(&own.templates));
    }
    own.places.iter().for_each(|one| place(one, told, own.files > 1));
}

/// Functions that take the name, or several of the elements inside of it.
fn takers(
    exe: &Exe,
    is_117: bool,
    names: &[String],
    inside: &[String],
    told: &mut String,
) -> HashMap<String, Vec<u64>> {
    let wanted: Vec<String> = names.iter().chain(inside).cloned().collect();
    let (found, places) = takers::of_names(exe, is_117, &wanted);
    let mut by_function: BTreeMap<u64, Vec<&Taker>> = BTreeMap::new();
    found.iter().for_each(|one| by_function.entry(one.function).or_default().push(one));
    let is_own = |one: &&Taker| names.contains(&one.tag);
    let most = |all: &[&Taker]| {
        let mut own: Vec<&str> = all.iter().map(|one| one.tag.as_str()).collect();
        own.sort_unstable();
        own.dedup();
        own.len()
    };
    let mut good: Vec<(u64, Vec<&Taker>)> = by_function
        .into_iter()
        .filter(|(_, all)| all.iter().any(&is_own) || most(all) >= inside.len().clamp(2, 3))
        .collect();
    good.sort_by_key(|(function, all)| {
        (!all.iter().any(&is_own), std::cmp::Reverse(most(all)), *function)
    });
    for name in names.iter().filter(|name| found.iter().all(|one| one.tag != **name)) {
        let _ = match places.get(name) {
            Some(all) => {
                let all: Vec<String> = all.iter().map(|own| format!("{own:#x}")).collect();
                writeln!(
                    told,
                    "  exe: {name} stands at {}, no code takes it by itself",
                    all.join(", ")
                )
            }
            None => writeln!(told, "  exe: no {name}"),
        };
    }
    for &(function, ref all) in good.iter().take(COUNTS) {
        let own: Vec<String> = all
            .iter()
            .map(|one| {
                let field = one.reader.as_ref().and_then(|own| own.field.as_deref());
                let call = one.reader.as_ref().and_then(|own| own.call);
                let map = map::loaded().filter(|_| !is_117);
                let field = map
                    .and_then(|map| map.said(function, &one.tag))
                    .or_else(|| field.map(|own| format!("-> [{own}]")))
                    .map_or(String::new(), |own| format!(" {own}"));
                let call = call.map_or(String::new(), |own| format!(" by {own:#x}"));
                format!("{}{call}{field}", one.tag)
            })
            .collect();
        let _ = writeln!(told, "  exe: {function:#x} takes {}", own.join("\n      "));
    }
    if good.len() > COUNTS {
        let _ = writeln!(
            told,
            "  exe: and {} more functions: tag {}",
            good.len() - COUNTS,
            names.join(" ")
        );
    }
    places
}

fn number(exe: &Exe, number: i64, told: &mut String) {
    if number.abs() < SMALL {
        let _ = writeln!(told, "  exe: not looked for, a number so small is everywhere");
        return;
    }
    let found = takers::of_number(exe, number, None);
    for (at, function, done) in found.iter().take(2 * COUNTS) {
        let _ = writeln!(told, "  exe: {done} at {at:#x} in {function:#x}");
    }
    if found.len() > 2 * COUNTS {
        let _ = writeln!(told, "  exe: and {} more places", found.len() - 2 * COUNTS);
    }
    if found.is_empty() {
        let _ = writeln!(told, "  exe: no instruction has the number (some are stored scrambled)");
    }
}

fn address(exe: &Exe, path: &Path, address: u64, told: &mut String) {
    let Some(section) = exe.section(address) else {
        let _ = writeln!(told, "  exe: no such address");
        return;
    };
    if exe.in_code(address) && !exe.whole_function(address).is_empty() {
        for line in shown::head(exe, exe.owner(address)).lines() {
            let _ = writeln!(told, "  exe: {line}");
        }
    } else {
        let uses = crate::code::code_refs(exe, address);
        // Each game has its own list, and this question may ask both in one run.
        let hidden = crate::carried::of_exe(path, address).into_iter().map(|own| own.0);
        let scanned = |at: &u64| uses.iter().any(|own| own.0 == *at);
        let hidden: BTreeSet<u64> = hidden.filter(|at| !scanned(at)).collect();
        let carried = match hidden.len() {
            0 => String::new(),
            more => {
                format!(", and at {more} more that only Binary Ninja's database knows (`refs`)")
            }
        };
        let places = uses.len();
        let _ = writeln!(told, "  exe: data in {}, used at {places} places{carried}", section.name);
        for (at, _) in uses.iter().take(COUNTS) {
            let _ = writeln!(told, "  exe: used at {at:#x} in {:#x}", exe.owner(*at));
        }
    }
}

/// What the asset or the text with that number is.
fn head(folder: &Path, guid: i64) -> Result<String, String> {
    let files = asset::Files::read(&Shipped::open(folder)?)?;
    let how = asset::How { only: None, is_changed: false, is_brief: true };
    Ok(asset::Known::of(&files)?.told(guid, &how))
}

/// The same told in a few lines: no samples, and the first of what the exe does with it.
fn brief(told: &str) -> String {
    let (mut short, mut of_exe) = (String::new(), 0);
    for line in told.lines().filter(|own| !own.starts_with("      ")) {
        of_exe += usize::from(line.starts_with("  exe: "));
        if !line.starts_with("  exe: ") || of_exe <= TAKERS {
            short += line;
            short.push('\n');
        }
    }
    if of_exe > TAKERS {
        let _ = writeln!(short, "  exe: {} more lines without --brief", of_exe - TAKERS);
    }
    short
}

fn of_game(game: &Asked, word: &Word, how: &How, most: usize) -> Result<String, String> {
    let is_all = how.is_all;
    let mut told = format!("Anno {}\n", game.number);
    let read = |is_rest| settings::found(&game.folder, word, is_rest, most);
    let is_file = !matches!(word.is, Is::Address(_));
    let (exe, meant, found) = thread::scope(|scope| {
        let exe = scope.spawn(|| Exe::open(&game.exe));
        let is_name = word.is == Is::Name;
        let meant = || meant::told(&game.folder, game.number == "117", word);
        let meant = is_name.then(|| scope.spawn(meant));
        let head = match word.is {
            Is::Number(own) => Some(scope.spawn(move || head(&game.folder, own))),
            _ => None,
        };
        let found = if is_file { read(false) } else { Ok(Default::default()) };
        let meant = meant.or(head).map(|own| own.join().expect("the definitions or the asset"));
        (exe.join().expect("the exe"), meant, found)
    });
    told += &meant.transpose()?.unwrap_or_default();
    let (exe, (mut found, mut unread)) = (exe?, found?);
    // Of a whole property its tags come first; `property` tells all of them.
    let whole = format!("  is: {}: a property", word.typed());
    if told.lines().any(|own| {
        own.len() >= whole.len()
            && own.is_char_boundary(whole.len())
            && own[..whole.len()].eq_ignore_ascii_case(&whole)
    }) {
        let how = property::How { field: None, is_brief: true };
        let none = HashMap::new();
        told += &property::told(&Shipped::open(&game.folder)?, &exe, &none, word.typed(), &how)?;
    }
    // A word that the settings files hold only inside a text is no element there: the other
    // files (prop files, object files) are asked then too.
    let is_plain = found.iter().all(|own| own.elements == 0);
    if is_file && (is_all || is_plain) {
        let (more, not) = read(true)?;
        if found.is_empty() {
            told += "  not in the settings files; in all others:\n";
        } else if !is_all {
            told += "  no element of the settings files, only a word in them; so all others too:\n";
        }
        found.extend(more);
        unread.extend(not);
    }
    // A name that only stands inside of a sentence of the game says nothing of the tag.
    if word.is == Is::Name && !is_all {
        let is_talk = |own: &Found| own.elements == 0 && own.short().starts_with("texts_");
        let talk: usize = found.iter().filter(|own| is_talk(own)).map(|own| own.said).sum();
        if talk > 0 {
            let _ = writeln!(
                told,
                "  ({} in the sentences of the game: --all shows them)",
                times(talk)
            );
        }
        found.retain(|own| !is_talk(own));
    }
    for (index, own) in found.iter().enumerate() {
        if !found[..index].iter().any(|one| one.is_like(own)) {
            let same = found[index + 1..].iter().filter(|one| own.is_like(one));
            in_files(own, &same.map(Found::short).collect::<Vec<_>>(), &mut told);
        }
    }
    if is_file && found.is_empty() {
        told += "  in no text file as a tag or a value\n";
    }
    unread.iter().for_each(|why| told += &format!("  NOT READ {why}\n"));
    match word.is {
        Is::Name => {
            let mut names: Vec<String> =
                found.iter().flat_map(|own| own.spelt.keys().cloned()).collect();
            if names.is_empty() {
                names.push(word.typed().into());
            }
            names.sort();
            names.dedup();
            let mut inside: Vec<String> = Vec::new();
            for own in found.iter().flat_map(|own| &own.children) {
                if inside.len() < INSIDE && !inside.contains(own) && !names.contains(own) {
                    inside.push(own.clone());
                }
            }
            let places = takers(&exe, game.number == "117", &names, &inside, &mut told);
            let sets = meant::sets(&game.folder, game.number == "117");
            for (name, places) in names.iter().filter_map(|own| places.get_key_value(own)) {
                told += &name_tables::told(&exe, name, places, sets.as_ref());
            }
        }
        Is::Number(own) => number(&exe, own, &mut told),
        Is::Address(own) => address(&exe, &game.exe, own, &mut told),
    }
    Ok(if how.is_brief { brief(&told) } else { told })
}

/// The first *most* of the lines, and where the others are.
fn lines(what: &str, all: &[Line], most: usize) -> String {
    if all.is_empty() {
        return format!("{what}: nothing\n");
    }
    let mut told = format!("{what}: {} lines, the newest file first\n", all.len());
    for own in all.iter().take(most) {
        let _ = writeln!(told, "  {}:{}  {}", own.file, own.number, own.text);
    }
    let mut rest: BTreeMap<&str, usize> = BTreeMap::new();
    all.iter().skip(most).for_each(|own| *rest.entry(&own.file).or_default() += 1);
    if !rest.is_empty() {
        let rest: Vec<String> =
            rest.iter().map(|(file, count)| format!("{file} ({count})")).collect();
        let _ = writeln!(told, "  more in {}", rest.join(", "));
    }
    told
}

/// *project*: the folder with docs and rust in it.
pub fn told(question: &str, games: &[Asked], project: &Path, how: &How) -> Result<String, String> {
    let word = Word::of(question);
    if word.is_empty() {
        return Err("wanted: a name, the number of an asset or an address".into());
    }
    let limit = how.limit;
    let places = if how.is_brief { 0 } else { (limit / 20).max(1) };
    let (notes, code) = (project.join("docs"), project.join("rust"));
    let (parts, notes, code) = thread::scope(|scope| {
        let word = &word;
        let running: Vec<_> = games
            .iter()
            .map(|game| scope.spawn(move || of_game(game, word, how, places)))
            .collect();
        let notes = scope.spawn(|| said::lines(&notes, &[".md"], &LISTS, word));
        let code = said::lines(&code, &CODE, &NOT_OURS, word);
        let parts: Vec<_> = running.into_iter().map(|own| own.join().expect("a game")).collect();
        (parts, notes.join().expect("the notes"), code)
    });
    let mut told = format!("== {question}\n");
    if matches!(word.is, Is::Address(_)) && games.len() > 1 {
        told += "(two programs: what stands there in one says nothing of the other)\n";
    }
    for part in parts {
        told += &part?;
    }
    told += &lines("Our notes (docs)", &notes, limit / 5);
    told += &lines("Our code (rust)", &code, limit / 5);
    Ok(told)
}
