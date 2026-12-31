//! The state of the open file, its sections and Binary Ninja's settings.
use crate::core::*;
use crate::job::{Answer, Ask};
use crate::view::{take, text};
use std::collections::BTreeMap;
use std::ptr::null_mut;

#[repr(C)]
#[derive(Default)]
struct Memory {
    size: u32,
    load: u32,
    /// Memory in all, free, reserve in all, free reserve, addresses in all, free, a field that is always 0.
    bytes: [u64; 7],
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn GlobalMemoryStatusEx(memory: *mut Memory) -> i32;
}

/// (free memory, what all programs together can still reserve) in GB.
pub fn memory() -> (f64, f64) {
    let mut memory = Memory { size: size_of::<Memory>() as u32, ..Memory::default() };
    // SAFETY: `memory` has the layout that Windows writes, and `size` tells its length.
    unsafe { GlobalMemoryStatusEx(&mut memory) };
    let gigabytes = |bytes: u64| bytes as f64 / f64::from(1 << 30);
    (gigabytes(memory.bytes[1]), gigabytes(memory.bytes[3]))
}

pub fn status(ask: &Ask) -> Answer {
    const STATES: [&str; 7] = [
        "not begun",
        "held",
        "done",
        "looks for functions",
        "reads code",
        "analyses",
        "analyses more",
    ];
    let (progress, (free, reserve)) = (ask.exe.progress(), memory());
    Ok(format!(
        "{}\ngame {}, {:#x}-{:#x}, {}\nanalysis: {} {} of {}\n{} functions\nunsaved changes: {}\n\
         memory: {free:.1} GB free, {reserve:.1} GB can still be reserved",
        ask.exe.path(),
        ask.exe.game(),
        ask.exe.start(),
        ask.exe.end(),
        if ask.exe.is_database() { "a database" } else { "not saved as a database yet" },
        STATES.get(usize::from(progress.state)).unwrap_or(&"?"),
        progress.count,
        progress.total,
        ask.exe.functions().len(),
        if ask.exe.modified() { "yes" } else { "no" },
    ))
}

const SEMANTICS: [&str; 5] =
    ["none", "code", "constant data", "data that can be written", "external"];

pub fn sections(ask: &Ask) -> Answer {
    let segments = ask.exe.segments();
    let mut lines = vec!["section\tstart\tend\tlabel\tsegment".to_string()];
    for one in ask.exe.sections() {
        let flags = segments
            .iter()
            .find(|(start, end, _)| (*start..*end).contains(&one.start))
            .map_or(0, |found| found.2);
        let rights: String = [(4, 'r'), (2, 'w'), (1, 'x')]
            .iter()
            .map(|&(bit, letter)| if flags & bit != 0 { letter } else { '-' })
            .collect();
        // Written globals under such a label are read as the exe's own bytes, and the branches behind them go.
        let wrong = flags & 2 != 0 && matches!(one.semantics, 1 | 2);
        lines.push(format!(
            "{}\t{:#x}\t{:#x}\t{}\t{rights}{}",
            one.name,
            one.start,
            one.end,
            SEMANTICS.get(usize::from(one.semantics)).unwrap_or(&"?"),
            if wrong { "\tWRONG LABEL: can be written" } else { "" }
        ));
    }
    Ok(lines.join("\n"))
}

pub fn skipped(ask: &Ask) -> Answer {
    let (mut reasons, mut lines) = (BTreeMap::new(), Vec::new());
    for one in ask.exe.functions() {
        if let Some(reason) = one.skipped() {
            *reasons.entry(reason).or_insert(0) += 1;
            lines.push(format!("{:#x}\t{}\t{}\t{reason}", one.start(), one.name(), one.bytes()));
        }
    }
    Ok(format!("{} left out: {reasons:?}\n{}", lines.len(), lines.join("\n")))
}

pub fn count(ask: &Ask) -> Answer {
    let (mut kinds, functions) = (BTreeMap::new(), ask.exe.functions());
    let sections = ask.exe.sections();
    let mut places = BTreeMap::new();
    for one in &functions {
        let name = one.name();
        let kind = if name.starts_with("sub_") {
            "without a name"
        } else if name.starts_with("j_") {
            "only a jump"
        } else {
            "named"
        };
        *kinds.entry(kind).or_insert(0) += 1;
        let at = one.start();
        let place = sections
            .iter()
            .find(|one| (one.start..one.end).contains(&at))
            .map_or("?", |one| one.name.as_str());
        *places.entry(place).or_insert(0) += 1;
    }
    Ok(format!("{} functions\n{kinds:?}\nby section {places:?}", functions.len()))
}

pub fn show(ask: &Ask) -> Answer {
    let at = ask.address(ask.first("ADDRESS")?)?;
    if ask.exe.show(at) {
        Ok(format!("shown: {at:#x}"))
    } else {
        Err(format!("{at:#x} cannot be shown"))
    }
}

pub fn settings(ask: &Ask) -> Answer {
    let part = ask.plain.first().map_or("", String::as_str);
    // SAFETY: nothing of ours is handed over but a text that ends with a 0, if any; the answer is
    // freed below.
    let settings = unsafe { BNCreateSettings(c"default".as_ptr()) };
    let mut count = 0;
    // SAFETY: the settings were made above; Binary Ninja writes the length of the list into
    // `count`.
    let list = unsafe { BNSettingsKeysList(settings, &mut count) };
    let mut lines = Vec::new();
    for at in 0..count as usize {
        // SAFETY: `at` is below the length that was told with the list, and each entry is a text
        // that ends with a 0.
        let key = unsafe { std::ffi::CStr::from_ptr(*list.add(at)) }.to_string_lossy().into_owned();
        if key.contains(part) {
            // SAFETY: the settings were made above and are freed only below.
            lines.push(format!("{key}\t{}", unsafe { setting(settings, ask, &key) }));
        }
    }
    // SAFETY: both are ours to free, and only here; every key that was read is a copy.
    unsafe {
        BNFreeStringList(list, count);
        BNFreeSettings(settings);
    }
    lines.sort();
    Ok(lines.join("\n"))
}

/// What *key* is set to.
///
/// # Safety
/// *settings* came from `BNCreateSettings` and was not freed yet.
pub unsafe fn setting(settings: *mut Options, ask: &Ask, key: &str) -> String {
    // SAFETY: the settings live (the caller's word), so does the open view; the text of the key lives to the end of the
    // line; the answer is ours to free, which `take` does.
    unsafe {
        take(BNSettingsGetJson(settings, text(key).as_ptr(), ask.exe.raw, null_mut(), null_mut()))
    }
}
