//! Tables of functions and the classes that they belong to, by the names that the compiler left in the exe.
use crate::job::{Answer, Ask, number};
use crate::medium::{Medium, op};
use crate::view::{Exe, Func};
use std::collections::BTreeSet;

/// (name of the class, offset of the part of the object that the table is for), from the description that the
/// compiler puts before a table: version 1, offset, ..., the class at +12 and its own address at +20.
pub fn class_of(exe: &Exe, table: u64) -> Option<(String, u64)> {
    let described = exe.number(table.checked_sub(8)?, 8).filter(|&at| exe.holds(at))?;
    let (version, own) = (exe.number(described, 4)?, exe.number(described + 20, 4)?);
    if version != 1 || exe.start() + own != described {
        return None;
    }
    let class = exe.start() + exe.number(described + 12, 4)?;
    let name = exe.read(class + 16, 400);
    let end = name.iter().position(|&byte| byte == 0)?;
    Some((String::from_utf8_lossy(&name[..end]).into_owned(), exe.number(described + 4, 4)?))
}

fn is_named(exe: &Exe, at: u64) -> bool {
    !exe.code_to(at).is_empty()
}

/// The first place of the table that *at* lies in: the word before does not lead to a function, or code names the
/// place itself.
pub fn beginning(exe: &Exe, mut at: u64) -> u64 {
    while !is_named(exe, at)
        && exe.number(at - 8, 8).is_some_and(|before| exe.starting(before).is_some())
    {
        at -= 8;
    }
    at
}

pub fn slots(exe: &Exe, table: u64) -> Vec<(u64, Func)> {
    let (mut found, mut at) = (Vec::new(), table);
    while let Some(function) = exe.number(at, 8).and_then(|to| exe.starting(to)) {
        if at != table && is_named(exe, at) {
            break;
        }
        found.push((at, function));
        at += 8;
    }
    found
}

pub fn title(exe: &Exe, table: u64) -> String {
    match class_of(exe, table) {
        Some((name, 0)) => name,
        Some((name, part)) => format!("{name} (part at +{part:#x})"),
        None => exe.name_at(table),
    }
}

pub fn table(ask: &Ask) -> Answer {
    let mut told = Vec::new();
    for words in ask.each("ADDRESS")? {
        let start = beginning(&ask.exe, number(words)?);
        let found = slots(&ask.exe, start);
        told.push(format!("{start:#x} {}: {} functions", title(&ask.exe, start), found.len()));
        for (from, function) in ask.exe.code_to(start) {
            told.push(format!("  used at {from:#x} in {}", crate::code::owner(function.as_ref())));
        }
        for (at, function) in found {
            told.push(format!(
                "  +{:#x}\t{}\t{}",
                at - start,
                function.label(),
                function.declared()
            ));
        }
    }
    Ok(told.join("\n"))
}

pub fn tables(ask: &Ask) -> Answer {
    let mut told = Vec::new();
    for words in ask.each("ADDRESS")? {
        let function = ask.function(words)?;
        told.push(function.label());
        for at in ask.exe.data_to(function.start()) {
            if ask.exe.number(at, 8) == Some(function.start()) {
                let start = beginning(&ask.exe, at);
                told.push(format!("  +{:#x} of {start:#x} {}", at - start, title(&ask.exe, start)));
            }
        }
    }
    Ok(told.join("\n"))
}

/// Every table with a class: (table, class, part of the object). Read from the bytes alone.
pub fn all(ask: &Ask) -> Result<Vec<(u64, String, u64)>, String> {
    let mut found = Vec::new();
    for section in ask.exe.sections().iter().filter(|one| one.semantics != 1) {
        ask.tell(&format!("classes in {}", section.name))?;
        let data = ask.exe.read(section.start, (section.end - section.start) as usize);
        let words: Vec<u64> = data
            .chunks_exact(8)
            .map(|word| u64::from_le_bytes(word.try_into().unwrap_or_default()))
            .collect();
        for (at, pair) in words.windows(2).enumerate() {
            let table = section.start + 8 * (at as u64 + 1);
            if ask.exe.holds(pair[0])
                && ask.exe.holds(pair[1])
                && let Some((name, part)) = class_of(&ask.exe, table)
            {
                found.push((table, name, part));
            }
        }
    }
    Ok(found)
}

pub fn classes(ask: &Ask) -> Answer {
    let words = ask.first("WORDS")?;
    let found: Vec<String> = all(ask)?
        .into_iter()
        .filter(|(_, name, _)| name.contains(words))
        .map(|(table, name, part)| format!("{table:#x}\t+{part:#x}\t{name}"))
        .collect();
    Ok(if found.is_empty() { "NOT FOUND".to_string() } else { found.join("\n") })
}

pub fn through(ask: &Ask) -> Answer {
    let mut told = Vec::new();
    for words in ask.each("TABLE")? {
        let start = beginning(&ask.exe, number(words)?);
        told.push(format!("{start:#x} {}", title(&ask.exe, start)));
        let found = slots(&ask.exe, start);
        for (at, function) in &found {
            let tables: BTreeSet<u64> = ask.exe.data_to(function.start()).into_iter().collect();
            let shared = if tables.len() > 1 {
                format!(", in {} tables", tables.len())
            } else {
                String::new()
            };
            told.push(format!("  +{:#x}\t{}{shared}", at - start, function.label()));
            let Some(medium) = Medium::of(function) else {
                told.push("      the analysis has no such form".to_string());
                continue;
            };
            for (_, one) in medium.instructions() {
                let Some((to, _)) = medium.call(one) else { continue };
                // [[object] + slot]: the slot is read from a table that is read from the object.
                let Some((table, slot)) = medium.place(medium.settled(to)) else { continue };
                let Some((object, 0)) = medium.place(table) else { continue };
                if matches!(table.is.operation, op::LOAD | op::LOAD_FIELD)
                    && medium.parameter(object) == Some(0)
                {
                    let target = found.iter().find(|(place, _)| (place - start) as i64 == slot);
                    let name =
                        target.map_or("beyond the table".to_string(), |(_, one)| one.label());
                    told.push(format!("      {:#x} calls +{slot:#x} {name}", one.is.address));
                }
            }
        }
    }
    Ok(told.join("\n"))
}
