//! What changes a database or a setting. Each says what it would do, and does it only with `apply`.
use crate::classes;
use crate::core::*;
use crate::job::{Answer, Ask, number};
use crate::state::{self, memory};
use crate::view::text;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::c_void;
use std::time::Instant;

/// Stop where a change would be mixed with somebody else's.
fn alone(ask: &Ask) -> Result<(), String> {
    if ask.apply && ask.exe.modified() {
        return Err("there are unsaved changes: another one may be at work. Save first".to_string());
    }
    Ok(())
}

struct Watch {
    least: f64,
    lowest: f64,
    calls: u64,
}

/// Called by Binary Ninja while it saves: false ends the saving, and nothing is written.
unsafe extern "C" fn goes_on(watch: *mut c_void, _now: u64, _all: u64) -> bool {
    // SAFETY: Binary Ninja hands back the pointer that `save` gave it: its own `Watch`, which
    // outlives the saving and which nobody else touches meanwhile.
    let watch = unsafe { &mut *(watch as *mut Watch) };
    let reserve = memory().1;
    watch.lowest = watch.lowest.min(reserve);
    watch.calls += 1;
    reserve > watch.least
}

/// Save, but give up while there is still memory: a save of a whole exe has reserved more than 100 GB.
pub fn save(ask: &Ask) -> Answer {
    let progress = ask.exe.progress();
    if progress.state != 2 {
        return Err(format!("the analysis is not done: {} of {}", progress.count, progress.total));
    }
    let begun = Instant::now();
    let mut watch = Watch { least: ask.count("least", 18)? as f64, lowest: memory().1, calls: 0 };
    let own = &raw mut watch as *mut c_void;
    let path = ask.exe.path();
    // SAFETY: the view is alive as long as the job (`Exe::raw`); the settings are freed on every
    // way out; `own` points to `watch`, which outlives the saving; the text of the path lives to
    // the end of its call.
    let (path, saved) = unsafe {
        let settings = BNCreateSaveSettings();
        let said = if ask.exe.is_database() {
            let saved = BNSaveAutoSnapshotWithProgress(ask.exe.raw, own, goes_on, settings);
            (path, saved)
        } else {
            let path = format!("{path}.bndb");
            if std::path::Path::new(&path).exists() {
                BNFreeSaveSettings(settings);
                return Err(format!("{path} exists already; open it instead"));
            }
            let saved = BNCreateDatabaseWithProgress(
                ask.exe.raw,
                text(&path).as_ptr(),
                own,
                goes_on,
                settings,
            );
            (path, saved)
        };
        BNFreeSaveSettings(settings);
        said
    };
    let size = std::fs::metadata(&path).map_or(0.0, |file| file.len() as f64 / f64::from(1 << 30));
    let words = format!(
        "{path}, {size:.2} GB, {:.0} s, asked {} times, at the lowest {:.1} GB could be reserved",
        begun.elapsed().as_secs_f64(),
        watch.calls,
        watch.lowest
    );
    if saved { Ok(format!("saved: {words}")) } else { Err(format!("NOT SAVED: {words}")) }
}

/// Name functions that have no name yet. A name that is taken, or that several want, is left out and said.
fn give(ask: &Ask, wanted: Vec<(u64, String)>) -> Answer {
    alone(ask)?;
    let mut often: HashMap<&str, usize> = HashMap::new();
    for (_, name) in &wanted {
        *often.entry(name).or_default() += 1;
    }
    let taken: BTreeSet<String> = ask.exe.names().into_iter().map(|(_, _, name)| name).collect();
    let (mut names, mut told) = (Vec::new(), Vec::new());
    for (at, name) in &wanted {
        let why = match ask.exe.starting(*at).map(|one| one.name()) {
            None => "no function starts there".to_string(),
            Some(old) if old == *name => continue,
            Some(old) if !old.starts_with("sub_") => format!("is already {old}"),
            _ if often[name.as_str()] > 1 => "several functions want this name".to_string(),
            _ if taken.contains(name) => "the name is taken".to_string(),
            _ => {
                names.push((*at, name.clone()));
                told.push(format!("{at:#x}\t{name}"));
                continue;
            }
        };
        told.push(format!("{at:#x}\t{name}\tLEFT OUT: {why}"));
    }
    let count = names.len();
    if ask.apply {
        ask.exe.change(|| {
            ask.exe.name_functions(&names);
            Ok(())
        })?;
        // SAFETY: the view is alive as long as the job (`Exe::raw`).
        unsafe { BNUpdateAnalysisAndWait(ask.exe.raw) };
        let kept = names
            .iter()
            .filter(|(at, name)| ask.exe.starting(*at).is_some_and(|one| one.name() == *name))
            .count();
        told.insert(0, format!("named {kept} of {count}; not saved yet"));
    } else {
        told.insert(0, format!("would name {count} of {}", wanted.len()));
    }
    Ok(told.join("\n"))
}

/// The rows of a table: address, name, and whatever else stands behind them.
fn rows(words: &str) -> Result<Vec<(u64, String)>, String> {
    let mut found = Vec::new();
    for line in words.lines().filter(|line| line.starts_with("0x")) {
        let mut cells = line.split('\t');
        match (cells.next(), cells.next()) {
            (Some(at), Some(name)) if !name.trim().is_empty() => {
                found.push((number(at)?, name.trim().to_string()))
            }
            _ => return Err(format!("no name in the line {line:?}")),
        }
    }
    Ok(found)
}

pub fn name(ask: &Ask) -> Answer {
    let path = ask.first("FILE")?;
    give(ask, rows(&std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?)?)
}

/// Whether a text is a function's own name, as the compiler writes it: `space::Class::Function`. A last part such as
/// `CScenarioPanel` is a class, which a function only registers.
fn own_name(words: &str) -> bool {
    let word = |part: &str| {
        let part = part.strip_prefix('~').unwrap_or(part);
        part.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')
            && part.chars().all(|letter| letter.is_ascii_alphanumeric() || letter == '_')
    };
    let parts: Vec<&str> = words.split("::").collect();
    let last = parts.last().map_or(&[][..], |last| last.as_bytes());
    let class = last.first() == Some(&b'C') && last.get(1).is_some_and(u8::is_ascii_uppercase);
    parts.len() > 1 && parts.iter().all(|part| word(part)) && !class
}

pub fn name_from_texts(ask: &Ask) -> Answer {
    let mut users: BTreeMap<u64, BTreeSet<String>> = BTreeMap::new();
    for (at, _, words) in ask.exe.texts().into_iter().filter(|(_, _, words)| own_name(words)) {
        for (_, function) in ask.exe.code_to(at) {
            if let Some(function) = function {
                users.entry(function.start()).or_default().insert(words.clone());
            }
        }
    }
    // Several names in one function are those of others that the compiler put into it.
    let several = users.values().filter(|names| names.len() > 1).count();
    let single = users.into_iter().filter(|(_, names)| names.len() == 1);
    let wanted =
        single.filter_map(|(at, names)| names.into_iter().next().map(|name| (at, name))).collect();
    Ok(format!(
        "{several} functions use more than one such name and stay as they are\n{}",
        give(ask, wanted)?
    ))
}

/// `.?AVCScenarioPanel@rdui@@` as `rdui::CScenarioPanel`. Names with templates stay as they are.
fn plain(name: &str) -> String {
    let short = name.strip_prefix(".?AV").or_else(|| name.strip_prefix(".?AU")).unwrap_or(name);
    match short.strip_suffix("@@") {
        Some(inner) if !inner.contains(['?', '$']) => {
            inner.rsplit('@').collect::<Vec<_>>().join("::")
        }
        _ => short.to_string(),
    }
}

pub fn name_from_classes(ask: &Ask) -> Answer {
    // A function in the tables of several classes belongs to the one that they come from: not known here.
    let mut places: BTreeMap<u64, BTreeSet<String>> = BTreeMap::new();
    for (table, class, part) in classes::all(ask)? {
        let part = if part == 0 { String::new() } else { format!("_part{part:x}") };
        for (at, function) in classes::slots(&ask.exe, table) {
            let name = format!("{}{part}::vfunc{}", plain(&class), (at - table) / 8);
            places.entry(function.start()).or_default().insert(name);
        }
    }
    let shared = places.values().filter(|names| names.len() > 1).count();
    let single = places.into_iter().filter(|(_, names)| names.len() == 1);
    let wanted =
        single.filter_map(|(at, names)| names.into_iter().next().map(|name| (at, name))).collect();
    Ok(format!(
        "{shared} functions are in several tables and stay as they are\n{}",
        give(ask, wanted)?
    ))
}

pub fn comment(ask: &Ask) -> Answer {
    alone(ask)?;
    let at = ask.address(ask.first("ADDRESS")?)?;
    let words = ask.plain[1..].join(" ");
    let function = ask.exe.holding(at).ok_or_else(|| format!("no function has {at:#x}"))?;
    if ask.apply {
        ask.exe.change(|| {
            if at == function.start() {
                function.comment(&words)
            } else {
                function.comment_at(at, &words)
            }
            Ok(())
        })?;
    }
    Ok(format!(
        "{} at {at:#x} in {}: {words}",
        if ask.apply { "written" } else { "would write" },
        function.label()
    ))
}

/// Mark a section that the game writes to as data. Under a label as code or constant data, Binary Ninja reads its
/// globals as the bytes of the exe, and drops the branches that those bytes never take.
pub fn label(ask: &Ask) -> Answer {
    alone(ask)?;
    let name = ask.first("SECTION")?;
    let sections = ask.exe.sections();
    let one = sections
        .iter()
        .find(|one| one.name == name)
        .ok_or_else(|| format!("{name}: no such section"))?;
    let flags =
        ask.exe.segments().into_iter().find(|(start, end, _)| (*start..*end).contains(&one.start));
    if flags.is_none_or(|(_, _, flags)| flags & 2 == 0) {
        return Err(format!("{name} cannot be written: its label is right"));
    }
    if one.semantics == 3 {
        return Ok(format!("{name} is already marked as data"));
    }
    if !ask.apply {
        return Ok(format!(
            "would mark {name} {:#x}-{:#x} as data that can be written",
            one.start, one.end
        ));
    }
    // Held, so that not everything is analysed again before somebody has looked at the free memory.
    // SAFETY: the view is alive as long as the job (`Exe::raw`); texts end with a 0 and outlive the
    // call.
    unsafe {
        BNSetAnalysisHold(ask.exe.raw, true);
        BNAddUserSection(
            ask.exe.raw,
            text(name).as_ptr(),
            one.start,
            one.end - one.start,
            3,
            c"".as_ptr(),
            1,
            1,
            c"".as_ptr(),
            c"".as_ptr(),
            0,
        );
    }
    Ok(format!("{name} is marked as data. The analysis is held: `continue apply` lets it go on"))
}

pub fn go_on(ask: &Ask) -> Answer {
    if !ask.apply {
        return Ok("would let the analysis go on".to_string());
    }
    // SAFETY: the view is alive as long as the job (`Exe::raw`); texts end with a 0 and outlive the
    // call.
    unsafe {
        BNSetAnalysisHold(ask.exe.raw, false);
        BNUpdateAnalysis(ask.exe.raw);
    }
    state::status(ask)
}

pub fn set(ask: &Ask) -> Answer {
    let [key, value] = ask.plain.as_slice() else {
        return Err("KEY and JSON are needed".to_string());
    };
    // SAFETY: nothing of ours is handed over but a text that ends with a 0, if any; the answer is
    // freed below.
    let settings = unsafe { BNCreateSettings(c"default".as_ptr()) };
    // SAFETY: the settings were made above and are freed only below.
    let before = unsafe { state::setting(settings, ask, key) };
    let done = !ask.apply
        // 4: for this user, in every file.
        // SAFETY: the settings are freed only below; no view and no function are meant by the
        // nulls; both texts outlive the call.
        || unsafe {
            let (view, function) = (std::ptr::null_mut(), std::ptr::null_mut());
            BNSettingsSetJson(settings, view, function, 4, text(key).as_ptr(), text(value).as_ptr())
        };
    // SAFETY: the settings were made above and are freed only below.
    let after = unsafe { state::setting(settings, ask, key) };
    // SAFETY: handed to us to free, freed only here, and what was read of it is a copy.
    unsafe { BNFreeSettings(settings) };
    match (done, ask.apply) {
        (false, _) => Err(format!("{key}: Binary Ninja refused {value}")),
        (true, true) => Ok(format!("{key}: {before} -> {after}")),
        (true, false) => Ok(format!("{key}: would change {before} to {value}")),
    }
}

#[cfg(test)]
mod tests {
    use super::{own_name, plain, rows};

    #[test]
    fn only_the_names_of_functions_are_taken() {
        assert!(own_name("rdsdk::CInOut::ProcessWarningLevel"));
        assert!(own_name("CThing::~CThing2::Close"));
        assert!(!own_name("rdui::CScenarioPanelObject"));
        assert!(!own_name("ProcessWarningLevel"));
        assert!(!own_name("a :: b"));
        assert!(!own_name("::"));
    }

    #[test]
    fn a_class_is_written_from_the_outside_in() {
        assert_eq!(plain(".?AVCScenarioPanel@rdui@@"), "rdui::CScenarioPanel");
        assert_eq!(plain(".?AUThing@@"), "Thing");
        assert_eq!(plain(".?AV?$list@H@std@@"), "?$list@H@std@@");
    }

    #[test]
    fn rows_need_a_name() {
        assert_eq!(rows("address\tname\n0x10\tone\tmore").unwrap(), [(0x10, "one".to_string())]);
        assert!(rows("0x10\t").is_err());
    }
}
